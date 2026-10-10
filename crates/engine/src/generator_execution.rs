//! Cooperative workers for exact generators. Pausing retains the Rust stack and DP tables.
use crate::equipment_generator::GeneratorError;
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
pub const MAX_BATCH_OPERATIONS: u64 = 2_000_000;
type Result<T> = std::result::Result<T, GeneratorError>;

fn closed() -> GeneratorError {
    GeneratorError::Evaluation("The search session was replaced or closed".into())
}
pub enum BatchEvent<P, R> {
    Progress { update: P, batches: u64 },
    Finished(Result<R>),
}
#[derive(Clone, Default)]
pub struct Cancellation(Arc<AtomicBool>);
impl Cancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
    pub fn resume(&self) {
        self.0.store(false, Ordering::Release);
    }
}
pub struct SearchTask<P, R> {
    permits: Option<mpsc::Sender<u64>>,
    events: Option<mpsc::Receiver<BatchEvent<P, R>>>,
    cancellation: Cancellation,
    abandoned: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
}
impl<P: Send + 'static, R: Send + 'static> SearchTask<P, R> {
    pub fn spawn(build: impl FnOnce(Execution<P, R>) -> Result<R> + Send + 'static) -> Self {
        let (permits, incoming) = mpsc::channel();
        let (outgoing, events) = mpsc::sync_channel(1);
        let cancellation = Cancellation::default();
        let abandoned = Arc::new(AtomicBool::new(false));
        let (paused, stopped) = (cancellation.clone(), abandoned.clone());
        let worker = thread::spawn(move || {
            let execution = Execution(Rc::new(RefCell::new(Executor {
                remaining: 0,
                batches: 0,
                incoming,
                outgoing: outgoing.clone(),
                cancellation: paused,
                abandoned: stopped,
            })));
            let _ = outgoing.send(BatchEvent::Finished(build(execution)));
        });
        Self {
            permits: Some(permits),
            events: Some(events),
            cancellation,
            abandoned,
            worker: Some(worker),
        }
    }
    pub fn cancellation(&self) -> Cancellation {
        self.cancellation.clone()
    }
    pub fn receive(&mut self) -> Result<BatchEvent<P, R>> {
        self.events.as_ref().unwrap().recv().map_err(|_| closed())
    }
    pub fn advance(&mut self, operations: u64) -> Result<BatchEvent<P, R>> {
        if operations == 0 || operations > MAX_BATCH_OPERATIONS {
            return Err(GeneratorError::InvalidLimit(
                "A batch must grant 1..2000000 operations".into(),
            ));
        }
        if let Ok(event) = self.events.as_ref().unwrap().try_recv() {
            return Ok(event);
        }
        self.permits
            .as_ref()
            .unwrap()
            .send(operations)
            .map_err(|_| closed())?;
        self.receive()
    }
}
impl<P, R> Drop for SearchTask<P, R> {
    fn drop(&mut self) {
        self.abandoned.store(true, Ordering::Release);
        self.permits.take();
        self.events.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
pub struct Execution<P, R>(Rc<RefCell<Executor<P, R>>>);
impl<P, R> Clone for Execution<P, R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
struct Executor<P, R> {
    remaining: u64,
    batches: u64,
    incoming: mpsc::Receiver<u64>,
    outgoing: mpsc::SyncSender<BatchEvent<P, R>>,
    cancellation: Cancellation,
    abandoned: Arc<AtomicBool>,
}
impl<P, R> Execution<P, R> {
    pub fn flush(&self, update: P) -> Result<()> {
        let e = self.0.borrow();
        e.outgoing
            .send(BatchEvent::Progress {
                update,
                batches: e.batches,
            })
            .map_err(|_| closed())
    }
    /// The snapshot closure runs only at a pause, never once per operation.
    pub fn step(&self, snapshot: impl FnOnce() -> P) -> Result<()> {
        let mut e = self.0.borrow_mut();
        if e.abandoned.load(Ordering::Acquire) {
            return Err(closed());
        }
        if e.remaining == 0 || e.cancellation.0.load(Ordering::Acquire) {
            e.outgoing
                .send(BatchEvent::Progress {
                    update: snapshot(),
                    batches: e.batches,
                })
                .map_err(|_| closed())?;
            e.remaining = e.incoming.recv().map_err(|_| closed())?;
            e.batches += 1;
        }
        e.remaining -= 1;
        Ok(())
    }
}
