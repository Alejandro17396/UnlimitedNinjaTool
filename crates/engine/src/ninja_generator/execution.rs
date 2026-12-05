//! Cooperative exact execution. A parked worker keeps its stack, DP tables and cursors; a
//! new batch grants more operations rather than replaying a failed calculation.
use super::*;
use std::{
    cell::RefCell,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

pub const DEFAULT_BATCH_OPERATIONS: u64 = 100_000;
pub const DEFAULT_LIVE_UNITS: usize = 2_000_000;

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SearchStatistics {
    pub projected_bound_rejections: u64,
    pub avoided_bound_transitions: u64,
    pub relation_evaluations: u64,
    pub relation_cache_hits: u64,
    pub avoided_transitions: u64,
    pub peak_live_units: usize,
}
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExecutionStatus {
    Running,
    Cancelled,
    Complete,
    Incomplete,
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct SearchProgress {
    pub status: ExecutionStatus,
    pub total_contexts: usize,
    pub pending_contexts: usize,
    pub partial_contexts: usize,
    pub completed_contexts: usize,
    pub solved_contexts: usize,
    pub unresolved_contexts: usize,
    pub batches: u64,
    pub statistics: SearchStatistics,
}
impl NinjaSearch {
    pub fn progress(&self, status: ExecutionStatus, batches: u64) -> SearchProgress {
        let pending_contexts = self
            .preflight
            .iter()
            .filter(|p| p.status == "PENDING")
            .count();
        let partial_contexts = self
            .preflight
            .iter()
            .filter(|p| p.status == "PARTIAL")
            .count();
        let unresolved_contexts = self
            .preflight
            .iter()
            .filter(|p| p.status == "NOT_CERTIFIED")
            .count();
        SearchProgress {
            status,
            total_contexts: self.preflight.len(),
            pending_contexts,
            partial_contexts,
            completed_contexts: self.preflight.len()
                - pending_contexts
                - partial_contexts
                - unresolved_contexts,
            solved_contexts: self
                .preflight
                .iter()
                .filter(|p| p.status == "EXACT" || p.status == "UNIVERSAL")
                .count(),
            unresolved_contexts,
            batches,
            statistics: self.statistics.clone(),
        }
    }
}

/// Metadata plus only newly certified families. Consumers preserve their existing lazy indices.
pub struct SearchUpdate {
    pub(crate) ninjas: Vec<NinjaResult>,
    pub(crate) preflight: Vec<PreflightContext>,
    pub(crate) dimensions: Vec<Dimension>,
    pub(super) families: Vec<super::search::Family>,
    pub(crate) statistics: SearchStatistics,
}
pub enum BatchEvent {
    Progress {
        update: Option<SearchUpdate>,
        work: Work,
        batches: u64,
        peak_live_units: usize,
    },
    Finished(Result<Box<NinjaSearch>>),
}
#[derive(Clone, Default)]
pub struct SearchCancellation(Arc<AtomicBool>);
impl SearchCancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
    fn resume(&self) {
        self.0.store(false, Ordering::Release);
    }
}
pub struct SearchTask {
    permits: Option<mpsc::Sender<u64>>,
    events: Option<mpsc::Receiver<BatchEvent>>,
    cancellation: SearchCancellation,
    abandoned: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
}
impl SearchTask {
    pub fn spawn(build: impl FnOnce(Execution) -> Result<NinjaSearch> + Send + 'static) -> Self {
        Self::with_memory_limit(DEFAULT_LIVE_UNITS, build)
    }
    pub fn with_memory_limit(
        max_live_units: usize,
        build: impl FnOnce(Execution) -> Result<NinjaSearch> + Send + 'static,
    ) -> Self {
        let (permits, incoming) = mpsc::channel();
        let (outgoing, events) = mpsc::sync_channel(1);
        let cancellation = SearchCancellation::default();
        let abandoned = Arc::new(AtomicBool::new(false));
        let stopped = abandoned.clone();
        let paused = cancellation.clone();
        let worker = thread::spawn(move || {
            let execution = Execution(Rc::new(RefCell::new(Executor {
                remaining: 0,
                batches: 0,
                sent_families: 0,
                pending: None,
                work: Work::default(),
                max_live_units,
                peak_live_units: 0,
                incoming,
                outgoing: outgoing.clone(),
                cancellation: paused,
                abandoned: stopped,
            })));
            let retained = execution.clone();
            let result = build(execution);
            if result.is_err() {
                retained.flush();
            }
            let _ = outgoing.send(BatchEvent::Finished(result.map(Box::new)));
        });
        Self {
            permits: Some(permits),
            events: Some(events),
            cancellation,
            abandoned,
            worker: Some(worker),
        }
    }
    pub fn cancellation(&self) -> SearchCancellation {
        self.cancellation.clone()
    }
    pub fn resume(&self) {
        self.cancellation.resume();
    }
    pub fn receive(&mut self) -> Result<BatchEvent> {
        self.events.as_ref().unwrap().recv().map_err(|_| {
            error(
                "SEARCH_WORKER_FAILED",
                "The search worker stopped unexpectedly",
            )
        })
    }
    pub fn advance(&mut self, operations: u64) -> Result<BatchEvent> {
        if operations == 0 || operations > 2_000_000 {
            return Err(error(
                "INVALID_BATCH",
                "A batch must grant 1..2000000 operations",
            ));
        }
        // A terminal error can already be queued after flushing the last certified delta.
        if let Ok(event) = self.events.as_ref().unwrap().try_recv() {
            return Ok(event);
        }
        let _ = self.permits.as_ref().unwrap().send(operations);
        self.receive()
    }
}
impl Drop for SearchTask {
    fn drop(&mut self) {
        self.abandoned.store(true, Ordering::Release);
        self.permits.take();
        self.events.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Constructed and used only inside the worker. RefCell avoids a mutex per counted operation.
#[derive(Clone)]
pub struct Execution(Rc<RefCell<Executor>>);
struct Executor {
    remaining: u64,
    batches: u64,
    sent_families: usize,
    pending: Option<SearchUpdate>,
    work: Work,
    max_live_units: usize,
    peak_live_units: usize,
    incoming: mpsc::Receiver<u64>,
    outgoing: mpsc::SyncSender<BatchEvent>,
    cancellation: SearchCancellation,
    abandoned: Arc<AtomicBool>,
}
impl Execution {
    fn flush(&self) {
        let mut e = self.0.borrow_mut();
        let event = BatchEvent::Progress {
            update: e.pending.take(),
            work: e.work.clone(),
            batches: e.batches,
            peak_live_units: e.peak_live_units,
        };
        let _ = e.outgoing.send(event);
    }
    pub(crate) fn record(&self, search: &NinjaSearch) {
        let mut e = self.0.borrow_mut();
        let mut families = e.pending.take().map(|p| p.families).unwrap_or_default();
        families.extend(search.families[e.sent_families..].iter().cloned());
        e.sent_families = search.families.len();
        e.pending = Some(SearchUpdate {
            ninjas: search.ninjas.clone(),
            preflight: search.preflight.clone(),
            dimensions: search.dimensions.clone(),
            families,
            statistics: search.statistics.clone(),
        });
    }
    /// Deliver the first family of a newly matched identity even when a cache hit
    /// leaves enough operations in this batch to finish the rest of the search.
    pub(crate) fn publish_discovery(&self, work: &Work) -> Result<()> {
        self.0.borrow_mut().remaining = 0;
        self.step(Some(work))
    }

    pub(crate) fn step(&self, work: Option<&Work>) -> Result<()> {
        let mut e = self.0.borrow_mut();
        if let Some(work) = work {
            e.work = work.clone();
        }
        if e.abandoned.load(Ordering::Acquire) {
            return Err(error(
                "SEARCH_DROPPED",
                "The search session was replaced or closed",
            ));
        }
        if e.remaining == 0 || e.cancellation.is_cancelled() {
            let event = BatchEvent::Progress {
                update: e.pending.take(),
                work: e.work.clone(),
                batches: e.batches,
                peak_live_units: e.peak_live_units,
            };
            e.outgoing
                .send(event)
                .map_err(|_| error("SEARCH_DROPPED", "The search session was closed"))?;
            e.remaining = e
                .incoming
                .recv()
                .map_err(|_| error("SEARCH_DROPPED", "The search session was closed"))?;
            e.batches += 1;
        }
        e.remaining -= 1;
        Ok(())
    }
    pub(crate) fn memory(&self, live_units: usize) -> Result<()> {
        let mut e = self.0.borrow_mut();
        e.peak_live_units = e.peak_live_units.max(live_units);
        if live_units > e.max_live_units {
            return Err(error(
                "MEMORY_LIMIT",
                "The search reached its retained-state memory limit; the remaining results are not certified",
            ));
        }
        Ok(())
    }
    pub(crate) fn peak(&self) -> usize {
        self.0.borrow().peak_live_units
    }
}
