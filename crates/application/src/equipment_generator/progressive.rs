//! Equipment continuation: one parked worker per frozen session, shared compute gate per batch.
use super::*;
use crate::search_session::{GeneratorProgressDto, GeneratorStatus};
use engine::{
    equipment_generator::progressive::{RankingTask, ResourceLimits},
    generator_execution::{
        BatchEvent, Cancellation, DEFAULT_BATCH_OPERATIONS, MAX_BATCH_OPERATIONS,
    },
};
use std::time::Instant;

pub(super) struct Runtime {
    task: Option<RankingTask>,
    pub(super) ranking: StructuralRanking,
    status: GeneratorStatus,
    batches: u64,
    completed: usize,
    total: usize,
    phase: &'static str,
    reason: Option<String>,
    cancellation: Cancellation,
    page_size: usize,
    preview: Option<(
        usize,
        usize,
        Vec<engine::equipment_generator::GeneratedCombination>,
    )>,
}
impl Runtime {
    fn adopt(
        &mut self,
        event: BatchEvent<
            engine::equipment_generator::progressive::RankingUpdate,
            StructuralRanking,
        >,
    ) {
        match event {
            BatchEvent::Progress { update, batches } => {
                self.ranking.append_progress(update.delta);
                self.batches = batches;
                self.completed = update.completed_partitions;
                self.total = update.total_partitions;
                self.phase = update.phase;
            }
            BatchEvent::Finished(Ok(ranking)) => {
                self.preview = None; // Final global order replaces the discovery-order sample.
                self.ranking = ranking;
                self.status = GeneratorStatus::Complete;
                self.completed = self.total;
                self.phase = "COMPLETE";
                self.task = None;
            }
            BatchEvent::Finished(Err(error)) => {
                self.status = GeneratorStatus::Incomplete;
                self.reason = Some(error.to_string());
                self.task = None;
            }
        }
    }
    fn progress(&self) -> GeneratorProgressDto {
        GeneratorProgressDto {
            status: self.status,
            phase: self.phase,
            batches: self.batches,
            completed_partitions: self.completed,
            total_partitions: self.total,
            found_combinations: self.ranking.len(),
            reason: self.reason.clone(),
        }
    }
}
impl EquipmentSearch {
    /// Validation happens before replacing a session. Inputs are owned by both the session and
    /// worker; the Collection is never read again and solver preparation survives every pause.
    pub fn build_progressive(
        snapshot: Arc<CatalogueSnapshot>,
        query: GeneratorQuery,
        sort: Vec<SortKey>,
        resolved: ResolvedPoolDto,
        page_size: usize,
        limits: ResourceLimits,
    ) -> AppResult<Self> {
        let pool = expand_equipment(&snapshot, &resolved.frozen)?;
        let ranking = EquipmentSolver::new_sorted(
            &query,
            &sort,
            &pool,
            &equipment_sets(&snapshot),
            &snapshot.stats,
        )?
        .empty_ranking();
        let (owned_snapshot, owned_query, owned_sort, owned_pool) =
            (snapshot.clone(), query.clone(), sort.clone(), pool.clone());
        let mut task = RankingTask::spawn(move |execution| {
            let definitions = equipment_sets(&owned_snapshot);
            EquipmentSolver::new_sorted(
                &owned_query,
                &owned_sort,
                &owned_pool,
                &definitions,
                &owned_snapshot.stats,
            )?
            .rank_progressive(execution, limits)
        });
        let first = task.receive()?;
        let cancellation = task.cancellation();
        let mut runtime = Runtime {
            task: Some(task),
            ranking: ranking.clone(),
            status: GeneratorStatus::Running,
            batches: 0,
            completed: 0,
            total: 0,
            phase: "SEARCHING",
            reason: None,
            cancellation,
            page_size,
            preview: None,
        };
        runtime.adopt(first);
        let order = if sort.is_empty() {
            OrderDto::default_order()
        } else {
            OrderDto::applied()
        };
        let cancellation = Some(runtime.cancellation.clone());
        Ok(Self {
            snapshot,
            query,
            sort,
            order,
            pool,
            resolved,
            ranking,
            runtime: Some(Mutex::new(runtime)),
            cancellation,
        })
    }
}

pub fn start_progressive(
    slot: &EquipmentSearches,
    snapshot: &Arc<CatalogueSnapshot>,
    pool: ResolvedPoolDto,
    request: &SearchRequest,
) -> AppResult<SearchPageDto> {
    let started = Instant::now();
    let limit = checked_limit(request.limit)?;
    let key = search_key(snapshot, &request.query, &request.sort, &pool.frozen)?;
    let entry = slot.start(key, || {
        EquipmentSearch::build_progressive(
            snapshot.clone(),
            request.query.clone(),
            request.sort.clone(),
            pool,
            limit,
            ResourceLimits::default(),
        )
    })?;
    entry.value.page(&entry.id, 1, limit, true, started)
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BatchRequest {
    pub session: String,
    #[serde(default = "default_operations")]
    pub operations: u64,
    #[serde(default)]
    pub resume: bool,
}
fn default_operations() -> u64 {
    DEFAULT_BATCH_OPERATIONS
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CancelRequest {
    pub session: String,
}
fn session(slot: &EquipmentSearches, id: &str) -> AppResult<Arc<SearchEntry<EquipmentSearch>>> {
    slot.current()
        .filter(|s| s.id == id && s.value.snapshot.revision >= slot.revision_floor())
        .ok_or_else(|| {
            GeneratorError::InvalidCursor("This equipment search expired; generate again".into())
                .into()
        })
}
pub fn advance(slot: &EquipmentSearches, request: BatchRequest) -> AppResult<SearchPageDto> {
    if request.operations == 0 || request.operations > MAX_BATCH_OPERATIONS {
        return Err(GeneratorError::InvalidLimit(
            "A batch must grant 1..2000000 operations".into(),
        )
        .into());
    }
    let started = Instant::now();
    let entry = session(slot, &request.session)?;
    slot.compute_batch(|| -> AppResult<()> {
        let mut runtime = entry
            .value
            .runtime
            .as_ref()
            .ok_or_else(|| GeneratorError::InvalidCursor("This search has no continuation".into()))?
            .lock()
            .unwrap();
        if runtime.status == GeneratorStatus::Cancelled && !request.resume {
            return Ok(());
        }
        if request.resume && runtime.task.is_some() {
            runtime.cancellation.resume();
            runtime.status = GeneratorStatus::Running;
        }
        if let Some(task) = runtime.task.as_mut() {
            match task.advance(request.operations) {
                Ok(event) => runtime.adopt(event),
                Err(error) => {
                    runtime.status = GeneratorStatus::Incomplete;
                    runtime.reason = Some(error.to_string());
                    runtime.task = None;
                }
            }
        }
        Ok(())
    })?;
    session(slot, &request.session)?; // No replaced/invalidated batch may publish.
    let limit = entry
        .value
        .runtime
        .as_ref()
        .unwrap()
        .lock()
        .unwrap()
        .page_size;
    entry.value.page(&entry.id, 1, limit, false, started)
}
pub fn cancel(slot: &EquipmentSearches, request: CancelRequest) -> AppResult<SearchPageDto> {
    let started = Instant::now();
    let entry = session(slot, &request.session)?;
    // The cancellation token is independent of the runtime lock held by an active batch.
    // Its clone is kept on the search, below, to signal before waiting for that batch.
    entry
        .value
        .cancellation
        .as_ref()
        .ok_or_else(|| GeneratorError::InvalidCursor("This search has no continuation".into()))?
        .cancel();
    let limit = {
        let mut runtime = entry.value.runtime.as_ref().unwrap().lock().unwrap();
        if runtime.status == GeneratorStatus::Running {
            runtime.status = GeneratorStatus::Cancelled;
        }
        runtime.page_size
    };
    session(slot, &request.session)?;
    entry.value.page(&entry.id, 1, limit, false, started)
}
/// A continuation cannot be silently recreated from a lost session. Its controls and pages must
/// refer to that live frozen session; the UI offers Generate again when it expires.
pub fn progressive_page(
    slot: &EquipmentSearches,
    snapshot: &Arc<CatalogueSnapshot>,
    request: &SearchPageRequest,
) -> AppResult<SearchPageDto> {
    let key = search_key(snapshot, &request.query, &request.sort, &request.pool)?;
    let entry = slot.find(&request.session, &key).ok_or_else(|| {
        GeneratorError::InvalidCursor("This equipment search expired; generate again".into())
    })?;
    entry.value.page(
        &entry.id,
        request.page,
        checked_limit(request.limit)?,
        false,
        Instant::now(),
    )
}
pub(super) fn page(
    search: &EquipmentSearch,
    runtime: &mut Runtime,
    session: &str,
    page: usize,
    limit: usize,
    started: Instant,
) -> AppResult<SearchPageDto> {
    let ranking = &runtime.ranking;
    let total = ranking.len();
    let pages = page_count(total, limit);
    if page == 0 || (page > pages && page > 1) {
        return Err(GeneratorError::InvalidPage(
            "The requested equipment page does not exist".into(),
        )
        .into());
    }
    let start = (page - 1) * limit;
    let definitions = equipment_sets(&search.snapshot);
    let sample_size = total.min(limit);
    let cached = runtime
        .preview
        .as_ref()
        .filter(|(size, len, _)| page == 1 && *size == limit && *len == sample_size);
    let expanded = if let Some((_, _, combinations)) = cached {
        combinations.clone()
    } else {
        let solver = EquipmentSolver::new_sorted(
            &search.query,
            &search.sort,
            &search.pool,
            &definitions,
            &search.snapshot.stats,
        )?;
        let slice = solver.combinations_slice(ranking, start, start + limit)?;
        if page == 1 {
            runtime.preview = Some((limit, sample_size, slice.combinations.clone()));
        }
        slice.combinations
    };
    let available = options(&search.snapshot)?;
    let set_name = set_namer(&definitions);
    let labels = sort_labels(&search.sort, &search.snapshot.stats);
    let combinations = expanded
        .iter()
        .map(|c| present_combination(c, &available, &set_name, &search.snapshot.stats, &labels))
        .collect::<AppResult<Vec<_>>>()?;
    let counts = PageCountsDto {
        combinations: combinations.len(),
        profiles: combinations.iter().map(|c| c.profile_count).sum(),
        variants: combinations.iter().map(|c| c.variant_count).sum(),
        complete: combinations.iter().all(|c| c.complete),
    };
    Ok(SearchPageDto {
        session: session.into(),
        page,
        page_size: limit,
        page_count: pages,
        total_combinations: total,
        order_complete: ranking.is_complete(),
        progress: Some(runtime.progress()),
        order: OrderDto {
            requested: !search.sort.is_empty(),
            applied: ranking.is_complete(),
            reason: None,
        },
        combinations,
        counts,
        stats: stats_dto(ranking.stats(), started),
        pool: search.resolved.clone(),
    })
}
