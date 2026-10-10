//! Temporary search sessions of the Generators (M9.2). Ranking the Structural Combinations of a
//! query is almost the whole cost of a page; expanding one page from a ranking that already exists
//! takes milliseconds. A session keeps what one search computed (the ranking and what is needed to
//! expand pages from it) for as long as the application runs, so that Next and Previous do not
//! rank again.
//!
//! This module holds the part that does not depend on which Generator it serves: the slot that
//! keeps at most one session per Generator, the rule that the latest request wins, the gate that
//! stops two rankings from running at once (each can need gigabytes for a moment), the opaque
//! session identifiers and the page DTO both Generators answer with. Nothing here is persisted,
//! cached between runs or kept as history. Legacy synchronous pages may rebuild a lost ranking.
//! A progressive continuation requires its live session: a lost worker cannot be silently
//! reconstructed as if it still had the same progress.
//!
//! A session belongs to the catalogue revision it was built from (`CatalogueBound`). When the
//! catalogue changes, `invalidate` drops the session, abandons the builds still running and
//! refuses, from then on, to publish or serve any session of an older revision: results of one
//! catalogue are never served as results of another.
use crate::{
    AppResult, candidate_source::ResolvedPoolDto, equipment_generator::PageCountsDto,
    sort_options::OrderDto,
};
use serde::Serialize;
use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicU64, Ordering},
};

/// A request that was replaced by a newer one before it could be answered. The newer request owns
/// the Generator's session: nothing of this one is published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchSuperseded;
impl SearchSuperseded {
    pub fn code(&self) -> &'static str {
        "SUPERSEDED"
    }
}
impl std::fmt::Display for SearchSuperseded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("A newer search replaced this one")
    }
}
impl std::error::Error for SearchSuperseded {}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic while holding the lock leaves plain data behind: carry on rather than poison the app.
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A session that was built from a catalogue revision older than the slot's: the catalogue changed
/// while it was being built. Nothing of it is published; the request has to be made again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueChanged;
impl CatalogueChanged {
    pub fn code(&self) -> &'static str {
        "CATALOGUE_CHANGED"
    }
}
impl std::fmt::Display for CatalogueChanged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("The game data changed while this search was running; run it again")
    }
}
impl std::error::Error for CatalogueChanged {}

/// What a session was computed from: the catalogue revision of its snapshot.
pub trait CatalogueBound {
    fn catalogue_revision(&self) -> u64;
}

/// Lets one ranking be built at a time across every Generator. It is not the catalogue's lock:
/// nothing else in the application waits for it.
#[derive(Default)]
pub struct ComputeGate(Mutex<()>);
impl ComputeGate {
    pub fn acquire(&self) -> MutexGuard<'_, ()> {
        locked(&self.0)
    }
}

/// What a Generator keeps for one search: its identifier, the key of the query and catalogue it
/// belongs to, and the Generator's own data.
pub struct SearchEntry<S> {
    /// Opaque to the frontend; sent back with every page request.
    pub id: String,
    /// Query and catalogue the session answers; a request with another key is another search.
    pub key: String,
    pub value: S,
}

struct SlotState<S> {
    /// Searches started so far; a start is current only while it is the latest.
    latest: u64,
    serial: u64,
    current: Option<Arc<SearchEntry<S>>>,
    /// The oldest catalogue revision a session may belong to (raised by `invalidate`).
    floor: u64,
}

/// At most one session of one Generator.
pub struct SearchSlot<S> {
    kind: &'static str,
    nonce: u64,
    gate: Arc<ComputeGate>,
    state: Mutex<SlotState<S>>,
    builds: AtomicU64,
}
impl<S: CatalogueBound> SearchSlot<S> {
    /// One cooperative batch, sharing the same gate as other Generator work.
    pub fn compute_batch<T>(&self, work: impl FnOnce() -> T) -> T {
        let _gate = self.gate.acquire();
        work()
    }
    pub fn new(kind: &'static str, gate: Arc<ComputeGate>) -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        Self {
            kind,
            nonce,
            gate,
            state: Mutex::new(SlotState {
                latest: 0,
                serial: 0,
                current: None,
                floor: 0,
            }),
            builds: AtomicU64::new(0),
        }
    }

    /// How many rankings this slot has built (a page served from a session builds none).
    pub fn builds(&self) -> u64 {
        self.builds.load(Ordering::Relaxed)
    }
    pub fn current(&self) -> Option<Arc<SearchEntry<S>>> {
        locked(&self.state).current.clone()
    }
    /// Drops the session, if any.
    pub fn clear(&self) {
        locked(&self.state).current = None;
    }
    /// The catalogue is now at `revision`: drops the session, abandons every build that is still
    /// running (it publishes nothing, `SearchSuperseded`), and from now on refuses to publish or
    /// serve a session built from an older revision (`CatalogueChanged`). A lower revision than
    /// one already seen never lowers the floor.
    pub fn invalidate(&self, revision: u64) {
        let mut state = locked(&self.state);
        state.current = None;
        state.latest += 1;
        state.floor = state.floor.max(revision);
    }
    /// The oldest catalogue revision this slot still accepts.
    pub fn revision_floor(&self) -> u64 {
        locked(&self.state).floor
    }

    fn publish(&self, state: &mut SlotState<S>, key: String, value: S) -> Arc<SearchEntry<S>> {
        state.serial += 1;
        Arc::new(SearchEntry {
            id: format!("{}-{:x}-{}", self.kind, self.nonce, state.serial),
            key,
            value,
        })
    }

    /// A new search (Generate): builds the session and makes it the Generator's only one, replacing
    /// the previous. The latest request wins: if another start arrives while this one waits for the
    /// gate or builds, this one is abandoned (`SearchSuperseded`) and publishes nothing; a start that
    /// was replaced before it reached the gate never builds at all.
    pub fn start(
        &self,
        key: String,
        build: impl FnOnce() -> AppResult<S>,
    ) -> AppResult<Arc<SearchEntry<S>>> {
        self.start_keyed(|| Ok((key, build()?)))
    }
    /// The same, for a search whose key is only known once it is built: an order that could not be
    /// applied leaves a session of the DEFAULT order, which later page requests (that name the order
    /// the first answer reported) must find under that order's key.
    pub fn start_keyed(
        &self,
        build: impl FnOnce() -> AppResult<(String, S)>,
    ) -> AppResult<Arc<SearchEntry<S>>> {
        let ticket = {
            let mut state = locked(&self.state);
            state.latest += 1;
            state.latest
        };
        let _gate = self.gate.acquire();
        if locked(&self.state).latest != ticket {
            return Err(SearchSuperseded.into());
        }
        self.builds.fetch_add(1, Ordering::Relaxed);
        let (key, value) = build()?;
        let mut state = locked(&self.state);
        if state.latest != ticket {
            return Err(SearchSuperseded.into());
        }
        if value.catalogue_revision() < state.floor {
            return Err(CatalogueChanged.into());
        }
        let entry = self.publish(&mut state, key, value);
        state.current = Some(entry.clone());
        Ok(entry)
    }

    /// The session a page request names, if it is still the current one for that query and
    /// catalogue. Cheap: never ranks.
    pub fn find(&self, id: &str, key: &str) -> Option<Arc<SearchEntry<S>>> {
        let state = locked(&self.state);
        state
            .current
            .as_ref()
            .filter(|entry| entry.id == id && entry.key == key)
            .filter(|entry| entry.value.catalogue_revision() >= state.floor)
            .cloned()
    }

    /// The session for a page request: the one it names, or (when that session no longer exists)
    /// the result of ranking again, transparently. A recovered session becomes the Generator's only
    /// one only if there is none: a late request of an older search must never displace a newer
    /// one, so in that case its ranking just serves this request.
    pub fn find_or_rebuild(
        &self,
        id: &str,
        key: &str,
        build: impl FnOnce() -> AppResult<S>,
    ) -> AppResult<Arc<SearchEntry<S>>> {
        if let Some(entry) = self.find(id, key) {
            return Ok(entry);
        }
        let _gate = self.gate.acquire();
        // Another request may have built the very same ranking while this one waited.
        {
            let state = locked(&self.state);
            if let Some(entry) = state
                .current
                .as_ref()
                .filter(|entry| entry.key == key)
                .filter(|entry| entry.value.catalogue_revision() >= state.floor)
            {
                return Ok(entry.clone());
            }
        }
        self.builds.fetch_add(1, Ordering::Relaxed);
        let value = build()?;
        let mut state = locked(&self.state);
        if value.catalogue_revision() < state.floor {
            return Err(CatalogueChanged.into());
        }
        let entry = self.publish(&mut state, key.to_string(), value);
        if state.current.is_none() {
            state.current = Some(entry.clone());
        }
        Ok(entry)
    }
}

/// One page of Structural Combinations of a search session, in the ranking's listing order. The
/// page number, size and count come from the ranking. Progressive discovery rankings grow until
/// completion, when global ordering replaces the provisional listing.
#[derive(Debug, Serialize)]
pub struct SearchPageDto<C, S> {
    /// Opaque identifier of the session this page was taken from; send it back with page requests.
    pub session: String,
    /// The page returned, counted from 1.
    pub page: usize,
    pub page_size: usize,
    /// Pages the ranking makes (0 when it holds no combination).
    pub page_count: usize,
    /// Structural Combinations in the ranking. Exact when `order_complete`; otherwise only those the
    /// search has certified so far, and others may be missing.
    pub total_combinations: usize,
    /// The ranking examined the whole query, so the listing order covers every combination. When
    /// false the search is pending or incomplete: combinations may be MISSING and the listing
    /// uses provisional discovery order. `progress` distinguishes the states.
    pub order_complete: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<GeneratorProgressDto>,
    /// Whether the listing has the order the request asked for (see `OrderDto`).
    pub order: OrderDto,
    pub combinations: Vec<C>,
    pub counts: PageCountsDto,
    pub stats: S,
    /// The pool this search froze when it started (Candidate Source resolved to explicit sets and
    /// stages). Every later request of the search sends `pool.frozen` back, so pages, variants and a
    /// rebuilt session never resolve a Collection again.
    pub pool: ResolvedPoolDto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GeneratorStatus {
    Running,
    Cancelled,
    Complete,
    Incomplete,
}

#[derive(Debug, Clone, Serialize)]
pub struct GeneratorProgressDto {
    pub status: GeneratorStatus,
    pub phase: &'static str,
    pub batches: u64,
    pub completed_partitions: usize,
    pub total_partitions: usize,
    pub found_combinations: usize,
    pub reason: Option<String>,
}

/// Pages of `page_size` that `total` entries make.
pub fn page_count(total: usize, page_size: usize) -> usize {
    total.div_ceil(page_size.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    impl CatalogueBound for u32 {
        fn catalogue_revision(&self) -> u64 {
            0
        }
    }
    /// A session value that knows the revision it was built from.
    #[derive(Debug, PartialEq)]
    struct AtRevision(u64);
    impl CatalogueBound for AtRevision {
        fn catalogue_revision(&self) -> u64 {
            self.0
        }
    }

    #[allow(clippy::borrowed_box)]
    fn superseded(error: &Box<dyn std::error::Error + Send + Sync>) -> bool {
        error.downcast_ref::<SearchSuperseded>().is_some()
    }
    #[allow(clippy::borrowed_box)]
    fn changed(error: &Box<dyn std::error::Error + Send + Sync>) -> bool {
        error.downcast_ref::<CatalogueChanged>().is_some()
    }

    /// Invalidation drops the session; the old id no longer answers and an older revision is
    /// neither published nor served again.
    #[test]
    fn invalidation_drops_the_session_and_refuses_older_revisions() {
        let slot = SearchSlot::<AtRevision>::new("t", Arc::new(ComputeGate::default()));
        let first = slot.start("q".into(), || Ok(AtRevision(1))).unwrap();
        assert!(slot.find(&first.id, "q").is_some());
        slot.invalidate(2);
        assert!(slot.current().is_none());
        assert!(slot.find(&first.id, "q").is_none());
        assert_eq!(slot.revision_floor(), 2);
        // A build that still used the old catalogue publishes nothing.
        let stale = slot.start("q".into(), || Ok(AtRevision(1)));
        assert!(changed(&stale.err().unwrap()));
        assert!(slot.current().is_none());
        let stale = slot.find_or_rebuild("gone", "q", || Ok(AtRevision(1)));
        assert!(changed(&stale.err().unwrap()));
        assert!(slot.current().is_none());
        // The current revision is accepted, and a lower invalidation never lowers the floor.
        let fresh = slot.start("q".into(), || Ok(AtRevision(2))).unwrap();
        assert_eq!(slot.current().unwrap().id, fresh.id);
        slot.invalidate(1);
        assert_eq!(slot.revision_floor(), 2);
        assert!(slot.current().is_none());
        // Invalidating at the same revision is deterministic: same floor, no session.
        slot.invalidate(2);
        assert_eq!(slot.revision_floor(), 2);
    }

    /// A build that is running when the catalogue changes is abandoned: it publishes nothing.
    #[test]
    fn a_build_running_while_the_catalogue_changes_publishes_nothing() {
        let slot = Arc::new(SearchSlot::<AtRevision>::new(
            "t",
            Arc::new(ComputeGate::default()),
        ));
        let (building, wait_building) = mpsc::channel::<()>();
        let (release, released) = mpsc::channel::<()>();
        let running = {
            let slot = slot.clone();
            thread::spawn(move || {
                slot.start("q".into(), || {
                    building.send(()).unwrap();
                    released.recv().unwrap();
                    Ok(AtRevision(1))
                })
            })
        };
        wait_building.recv().unwrap();
        slot.invalidate(2);
        release.send(()).unwrap();
        assert!(superseded(&running.join().unwrap().err().unwrap()));
        assert!(slot.current().is_none());
    }

    /// A start that is replaced while it builds publishes nothing; the one that replaced it does.
    #[test]
    fn the_latest_start_wins_and_a_replaced_one_publishes_nothing() {
        let slot = Arc::new(SearchSlot::<u32>::new(
            "t",
            Arc::new(ComputeGate::default()),
        ));
        let (building, wait_building) = mpsc::channel::<()>();
        let (release, released) = mpsc::channel::<()>();
        let first = {
            let slot = slot.clone();
            thread::spawn(move || {
                slot.start("a".into(), || {
                    building.send(()).unwrap();
                    released.recv().unwrap();
                    Ok(1)
                })
            })
        };
        wait_building.recv().unwrap();
        let second = {
            let slot = slot.clone();
            thread::spawn(move || slot.start("b".into(), || Ok(2)))
        };
        // The second start is queued behind the gate while the first one builds.
        thread::sleep(Duration::from_millis(100));
        release.send(()).unwrap();
        let first = first.join().unwrap();
        let second = second.join().unwrap().unwrap();
        assert!(
            superseded(&first.err().unwrap()),
            "the older build is abandoned"
        );
        assert_eq!(second.value, 2);
        assert_eq!(slot.current().unwrap().id, second.id);
        assert_eq!(slot.current().unwrap().value, 2);
        assert_eq!(slot.builds(), 2);
    }

    /// Of several starts queued behind a running one, only the latest ever builds.
    #[test]
    fn starts_replaced_before_they_reach_the_gate_never_build() {
        let slot = Arc::new(SearchSlot::<u32>::new(
            "t",
            Arc::new(ComputeGate::default()),
        ));
        let (building, wait_building) = mpsc::channel::<()>();
        let (release, released) = mpsc::channel::<()>();
        let running = {
            let slot = slot.clone();
            thread::spawn(move || {
                slot.start("a".into(), || {
                    building.send(()).unwrap();
                    released.recv().unwrap();
                    Ok(1)
                })
            })
        };
        wait_building.recv().unwrap();
        let queued: Vec<_> = (2..=4u32)
            .map(|n| {
                let slot = slot.clone();
                let handle = thread::spawn(move || slot.start(format!("{n}"), || Ok(n)));
                // Each one arrives after the previous: 4 is the latest.
                thread::sleep(Duration::from_millis(60));
                handle
            })
            .collect();
        release.send(()).unwrap();
        assert!(superseded(&running.join().unwrap().err().unwrap()));
        let outcomes: Vec<_> = queued.into_iter().map(|h| h.join().unwrap()).collect();
        assert!(superseded(outcomes[0].as_ref().err().unwrap()));
        assert!(superseded(outcomes[1].as_ref().err().unwrap()));
        assert_eq!(outcomes[2].as_ref().unwrap().value, 4);
        // The running one and the latest built; the two replaced in between did not.
        assert_eq!(slot.builds(), 2);
        assert_eq!(slot.current().unwrap().value, 4);
    }

    /// Two Generators sharing the gate never rank at the same time.
    #[test]
    fn rankings_of_different_generators_never_run_concurrently() {
        let gate = Arc::new(ComputeGate::default());
        let first = Arc::new(SearchSlot::<u32>::new("a", gate.clone()));
        let second = Arc::new(SearchSlot::<u32>::new("b", gate));
        let running = Arc::new(AtomicU64::new(0));
        let peak = Arc::new(AtomicU64::new(0));
        let work = |running: Arc<AtomicU64>, peak: Arc<AtomicU64>| {
            move || {
                let now = running.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(now, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(80));
                running.fetch_sub(1, Ordering::SeqCst);
                Ok(0u32)
            }
        };
        let handles: Vec<_> = (0..2)
            .map(|i| {
                let slot = if i == 0 {
                    first.clone()
                } else {
                    second.clone()
                };
                let job = work(running.clone(), peak.clone());
                thread::spawn(move || slot.start("k".into(), job))
            })
            .collect();
        for h in handles {
            h.join().unwrap().unwrap();
        }
        assert_eq!(peak.load(Ordering::SeqCst), 1);
        assert!(first.current().is_some() && second.current().is_some());
    }

    #[test]
    fn a_page_request_uses_its_session_and_rebuilds_only_when_there_is_none() {
        let slot = SearchSlot::<u32>::new("t", Arc::new(ComputeGate::default()));
        let made = slot.start("q".into(), || Ok(7)).unwrap();
        assert!(slot.find(&made.id, "q").is_some());
        assert!(slot.find(&made.id, "other query").is_none());
        assert!(slot.find("another id", "q").is_none());
        let found = slot
            .find_or_rebuild(&made.id, "q", || panic!("must not rank"))
            .unwrap();
        assert_eq!(found.id, made.id);
        assert_eq!(slot.builds(), 1);
        // Another query does not displace the session it found: it is answered and forgotten.
        let other = slot.find_or_rebuild("x", "other", || Ok(9)).unwrap();
        assert_eq!(other.value, 9);
        assert_eq!(slot.current().unwrap().id, made.id);
        // With no session at all, the rebuilt one is kept.
        slot.clear();
        let rebuilt = slot.find_or_rebuild("x", "q", || Ok(7)).unwrap();
        assert_eq!(slot.current().unwrap().id, rebuilt.id);
        assert_eq!(slot.builds(), 3);
    }

    #[test]
    fn a_session_can_take_its_key_from_what_was_built() {
        let slot = SearchSlot::<u32>::new("t", Arc::new(ComputeGate::default()));
        // Asked for key "asked", the build decided the session answers key "effective".
        let entry = slot
            .start_keyed(|| Ok(("effective".to_string(), 5)))
            .unwrap();
        assert!(slot.find(&entry.id, "effective").is_some());
        assert!(slot.find(&entry.id, "asked").is_none());
    }

    #[test]
    fn identifiers_are_opaque_unique_and_a_failed_build_leaves_the_previous_session() {
        let slot = SearchSlot::<u32>::new("kind", Arc::new(ComputeGate::default()));
        let a = slot.start("q".into(), || Ok(1)).unwrap();
        let b = slot.start("q".into(), || Ok(1)).unwrap();
        assert_ne!(a.id, b.id);
        assert!(a.id.starts_with("kind-"));
        let failed = slot.start("z".into(), || Err("boom".into()));
        assert!(failed.is_err());
        assert_eq!(slot.current().unwrap().id, b.id);
    }
}
