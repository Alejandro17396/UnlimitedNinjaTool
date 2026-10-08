//! Own static search session; the immutable snapshot also retains all effect provenance.
use crate::{
    AppResult,
    candidate_source::{
        CandidateSource, PoolError, SourceInfoDto, expand_accessory, expand_equipment, ninja_in,
        resolve_accessory_pool, resolve_equipment_pool, resolve_ninjas,
    },
    catalogue::{CatalogueEntry, CatalogueRepository, CatalogueSnapshot},
    search_session::{SearchEntry, SearchSlot},
    semantic_filter::{SemanticStatDto, amount, stat_rows},
    sort_options::{
        ORDER_TOO_LARGE, OrderDto, SortOptionsDto, SortValueDto, sort_labels, sort_options,
    },
    user_data::CollectionRepository,
};
use domain::*;
pub use engine::ninja_generator::*;
use engine::sort_order::SortKey;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

pub(crate) fn catalogue(
    s: &CatalogueSnapshot,
) -> (
    Vec<&NinjaDefinition>,
    Vec<&EquipmentSetDefinition>,
    Vec<&AccessorySetDefinition>,
) {
    let mut n = vec![];
    let mut e = vec![];
    let mut a = vec![];
    for c in &s.contents {
        match c {
            Content::NinjaDefinition(d) => n.push(d),
            Content::EquipmentSetDefinition(d) => e.push(d),
            Content::AccessorySetDefinition(d) => a.push(d),
        }
    }
    (n, e, a)
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaOption {
    pub id: ContentId,
    pub name: String,
    pub portrait_id: Option<String>,
    pub role: NinjaRole,
    pub combat_type: Option<CombatType>,
    pub awakenings: Vec<Stage>,
}
#[derive(Serialize)]
pub struct Options {
    pub ninjas: Vec<NinjaOption>,
    pub stats: Vec<SemanticStatDto>,
    pub equipment: engine::equipment_pool::EquipmentPool,
    pub accessories: engine::accessory_pool::AccessoryPool,
    pub compositions: Vec<Vec<usize>>,
    pub natures: Vec<Nature>,
    pub equipment_sets: BTreeMap<ContentId, String>,
    pub accessory_sets: BTreeMap<ContentId, String>,
    /// What an order may name (Order Results): the stats on offer and the Highest/Lowest of the
    /// catalogue's display groups.
    pub sort: SortOptionsDto,
}
pub fn options(s: &CatalogueSnapshot) -> AppResult<Options> {
    let (n, e, a) = catalogue(s);
    let c = SearchCatalogue {
        ninjas: &n,
        equipment: &e,
        accessories: &a,
        stats: &s.stats,
    };
    let kinds = contribution_kinds(&c);
    let rows = stat_rows(kinds, &s.stats);
    let sort = sort_options(&rows, &s.stats);
    let mut ninjas = vec![];
    for d in n {
        ninjas.push(NinjaOption {
            id: d.id.clone(),
            name: d.name.clone(),
            portrait_id: crate::ninja_build::portrait_of(s, &d.id),
            role: d.role,
            combat_type: d.combat_type,
            awakenings: engine::available_awakening_stages(d)?,
        })
    }
    ninjas.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(Options {
        ninjas,
        stats: rows,
        equipment: engine::equipment_pool::EquipmentPool {
            candidates: engine::equipment_pool::catalogue_pool(&e)?,
        },
        accessories: engine::accessory_pool::AccessoryPool {
            candidates: engine::accessory_pool::catalogue_pool(&a)?,
        },
        compositions: engine::equipment_generator::possible_compositions(e.len()),
        natures: Nature::ALL.to_vec(),
        equipment_sets: e.iter().map(|d| (d.id.clone(), d.name.clone())).collect(),
        accessory_sets: a.iter().map(|d| (d.id.clone(), d.name.clone())).collect(),
        sort,
    })
}
/// Which Ninjas may take part: a Candidate Source, narrowed by Role and by a manual selection.
/// The three restrictions are INTERSECTED (`Source ∩ Role ∩ Manual`): none of them widens another,
/// and a manual identity outside the source or the role never gets in. Awakenings and Natures are
/// search context, not part of any Collection.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NinjaSelection {
    #[serde(default)]
    pub source: CandidateSource,
    /// Empty: every role. Otherwise only Ninjas of one of these roles.
    #[serde(default)]
    pub roles: Vec<NinjaRole>,
    /// `None`: the manual selection is off and restricts nothing. `Some`: only these identities,
    /// among those the source and the roles allow; `Some([])` selects nobody and cannot be searched.
    #[serde(default)]
    pub manual: Option<Vec<ContentId>>,
    pub awakenings: Vec<Stage>,
    pub natures: Vec<Nature>,
}
/// The query of a Ninja search with each pool given as a Candidate Source. `resolve_query` turns
/// it into the engine's explicit query before anything combinatorial is prepared.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcedQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponent: Option<OpponentScope>,
    pub ninjas: NinjaSelection,
    #[serde(default)]
    pub equipment_candidates: CandidateSource,
    #[serde(default)]
    pub accessory_candidates: CandidateSource,
    pub compositions: Vec<Vec<usize>>,
    pub accessory_scope: AccessorySearchScope,
    pub accessory_source: engine::accessory_generator::ContributionSource,
    pub accessory_relevance: engine::accessory_generator::Relevance,
    pub match_mode: engine::semantic_filter::MatchMode,
    pub criteria: Vec<engine::semantic_filter::Criterion>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcedStartRequest {
    pub query: SourcedQuery,
    /// The order of the results (Order Results). Empty is the default order. It never changes which
    /// builds are valid, only how identities and Families are listed.
    #[serde(default)]
    pub sort: Vec<SortKey>,
}
/// What each side of a search resolved to.
#[derive(Debug, Clone, Serialize)]
pub struct SourcesDto {
    /// The Ninja source before Role and Manual narrow it.
    pub ninja_source: SourceInfoDto,
    /// The Ninjas that remain: `Source ∩ Role ∩ Manual`.
    pub ninja_ids: Vec<ContentId>,
    /// Manual identities that the source or the roles do not allow (ignored, never added).
    pub manual_outside: Vec<ContentId>,
    pub equipment: SourceInfoDto,
    pub accessories: SourceInfoDto,
}
/// The explicit query the engine receives, with where it came from.
#[derive(Debug, Clone)]
pub struct ResolvedQuery {
    pub query: NinjaGeneratorQuery,
    pub sources: SourcesDto,
}
/// Resolves every Candidate Source and restriction into explicit pools: the Collections are read
/// here and nowhere else, before the engine prepares anything combinatorial. A side with no
/// candidate fails with `POOL_EMPTY`; a source is never replaced by `All`.
pub fn resolve_query(
    snapshot: &CatalogueSnapshot,
    collections: &(impl CollectionRepository + ?Sized),
    query: &SourcedQuery,
) -> AppResult<ResolvedQuery> {
    let selection = &query.ninjas;
    let allowed = resolve_ninjas(snapshot, collections, &selection.source)?;
    let mut ids: Vec<ContentId> = allowed
        .ids
        .iter()
        .filter(|id| {
            selection.roles.is_empty()
                || ninja_in(snapshot, id).is_some_and(|n| selection.roles.contains(&n.role))
        })
        .cloned()
        .collect();
    let mut manual_outside = vec![];
    if let Some(manual) = &selection.manual {
        if manual.is_empty() {
            return Err(PoolError::empty(
                "The manual Ninja selection is on but nothing is selected, so there is nothing to search",
            )
            .into());
        }
        let wanted: std::collections::BTreeSet<&ContentId> = manual.iter().collect();
        manual_outside = wanted
            .iter()
            .filter(|id| !ids.contains(id))
            .map(|id| (*id).clone())
            .collect();
        ids.retain(|id| wanted.contains(id));
    }
    if ids.is_empty() {
        return Err(PoolError::empty(
            "No Ninja satisfies the source, the role and the manual selection together",
        )
        .into());
    }
    let equipment = resolve_equipment_pool(snapshot, collections, &query.equipment_candidates)?;
    let accessories = resolve_accessory_pool(snapshot, collections, &query.accessory_candidates)?;
    let explicit = NinjaGeneratorQuery {
        opponent: query.opponent,
        ninjas: NinjaPool {
            ninja_ids: ids.clone(),
            awakenings: selection.awakenings.clone(),
            natures: selection.natures.clone(),
        },
        equipment: engine::equipment_pool::EquipmentPool {
            candidates: expand_equipment(snapshot, &equipment.frozen)?,
        },
        accessories: engine::accessory_pool::AccessoryPool {
            candidates: expand_accessory(snapshot, &accessories.frozen)?,
        },
        compositions: query.compositions.clone(),
        accessory_scope: query.accessory_scope,
        accessory_source: query.accessory_source,
        accessory_relevance: query.accessory_relevance,
        match_mode: query.match_mode,
        criteria: query.criteria.clone(),
    };
    Ok(ResolvedQuery {
        query: explicit,
        sources: SourcesDto {
            ninja_source: allowed.info,
            ninja_ids: ids,
            manual_outside,
            equipment: equipment.info,
            accessories: accessories.info,
        },
    })
}
pub struct Session {
    snapshot: Arc<CatalogueSnapshot>,
    sources: Option<SourcesDto>,
    labels: Vec<String>,
    search: Mutex<NinjaSearch>,
    profiles: Mutex<BTreeMap<(usize, usize, usize), ProfilePage>>,
    concrete: Mutex<BTreeMap<(usize, usize, String, usize), ConcretePageDto>>,
    task: Mutex<Option<SearchTask>>,
    cancellation: SearchCancellation,
    status: Mutex<ExecutionStatus>,
    batches: AtomicU64,
    reason: Mutex<Option<String>>,
}
pub type NinjaSearches = SearchSlot<Session>;
impl crate::search_session::CatalogueBound for Session {
    fn catalogue_revision(&self) -> u64 {
        self.snapshot.revision
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct SearchDto {
    pub session_id: String,
    /// Where each side's candidates came from, when the search started from Candidate Sources
    /// (`start_resolved`). Provenance for presentation: the search runs over the explicit pools it
    /// froze and depends on no Collection.
    pub sources: Option<SourcesDto>,
    pub ninjas: Vec<NinjaResult>,
    pub preflight: Vec<PreflightContext>,
    pub dimensions: Vec<Dimension>,
    pub work: Work,
    pub progress: SearchProgress,
    pub reason: Option<String>,
    /// How the requested order was applied (Order Results).
    pub order: NinjaOrderDto,
    /// What each identity is ordered by, with an applied order; an identity without an entry is
    /// listed in the default order.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub ranks: BTreeMap<ContentId, RankDto>,
}
/// The order a Ninja search was asked to apply and what happened to it.
#[derive(Debug, Clone, Serialize)]
pub struct NinjaOrderDto {
    #[serde(flatten)]
    pub state: OrderDto,
    /// The keys the results are ordered by (empty: the default order).
    pub applied_sort: Vec<SortKey>,
    /// What each key reads, in the order of the keys.
    pub labels: Vec<String>,
    /// Identities with no exact ranking (listed after every ranked one).
    pub uncertified_ninjas: usize,
    /// Work of the ranking, separate from the work that decides validity.
    pub work: SortWork,
}
/// The value an identity or a Family is ordered by: the best vector one valid build reaches.
#[derive(Debug, Clone, Serialize)]
pub struct RankDto {
    /// `false`: there is no exact ranking for it (`values` is then empty).
    pub exact: bool,
    pub values: Vec<SortValueDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct BuildFamilyDto {
    #[serde(flatten)]
    pub family: BuildFamily,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<RankDto>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartRequest {
    pub query: NinjaGeneratorQuery,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageRequest {
    pub session_id: String,
    pub ninja_id: ContentId,
    pub offset: usize,
    pub limit: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileRequest {
    pub session_id: String,
    pub family_id: usize,
    pub offset: usize,
    pub limit: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConcreteRequest {
    pub session_id: String,
    pub family_id: usize,
    pub profile_id: usize,
    pub offset: BigCount,
    pub limit: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InspectRequest {
    pub session_id: String,
    pub family_id: usize,
    pub profile_id: usize,
    pub offset: BigCount,
}
/// Presentation only: the same described slots and bound previews used by Ninja Builder.
#[derive(Debug, Clone, Serialize)]
pub struct ConcretePieceDto {
    #[serde(flatten)]
    pub slot: crate::saved_loadouts::SlotDto,
    pub asset_id: Option<String>,
    /// Canonical Accessory slot family; Equipment has none. Independent of display labels.
    pub pair_family: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ConcreteGearDto {
    pub slots: Vec<ConcretePieceDto>,
    pub previews: Vec<crate::preview::PiecePreviewDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ConcreteBuildPresentationDto {
    pub equipment: ConcreteGearDto,
    pub accessories: ConcreteGearDto,
    pub pairs: Vec<crate::accessory_build::BonusStatusDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ConcretePageDto {
    pub offset: BigCount,
    pub items: Vec<ManualNinjaBuild>,
    pub count: CertifiedCount,
    pub has_more: bool,
    pub work: Work,
    /// One presentation per exact item, in the same canonical order. Never used for acceptance.
    pub presentation: Vec<ConcreteBuildPresentationDto>,
}
fn concrete_slots(
    snapshot: &CatalogueSnapshot,
    slots: Vec<crate::saved_loadouts::SlotDto>,
    accessories: bool,
) -> Vec<ConcretePieceDto> {
    slots
        .into_iter()
        .map(|slot| {
            let asset_id = slot.selection.as_ref().and_then(|selection| {
                snapshot
                    .assets
                    .entity_assets
                    .iter()
                    .find(|asset| {
                        asset.entity_id.0 == selection.piece_id
                            && asset.role == AssetRole::ItemImage
                    })
                    .map(|asset| asset.asset_id.as_str().to_owned())
            });
            let pair_family = accessories
                .then(|| {
                    ACCESSORY_PAIRS
                        .iter()
                        .find(|(_, slots)| {
                            slots
                                .iter()
                                .any(|s| crate::equipment_build::enum_text(s) == slot.slot)
                        })
                        .map(|(family, _)| crate::equipment_build::enum_text(family))
                })
                .flatten();
            ConcretePieceDto {
                slot,
                asset_id,
                pair_family,
            }
        })
        .collect()
}
/// Starts a search from an explicit query: the contract of the engine, with the three pools given.
pub fn start(
    slot: &NinjaSearches,
    s: Arc<CatalogueSnapshot>,
    request: StartRequest,
) -> AppResult<SearchDto> {
    start_with(slot, s, request.query, None, vec![])
}
/// The same, with the results listed in the order of `sort` (Order Results).
pub fn start_sorted(
    slot: &NinjaSearches,
    s: Arc<CatalogueSnapshot>,
    query: NinjaGeneratorQuery,
    sort: Vec<SortKey>,
) -> AppResult<SearchDto> {
    start_with(slot, s, query, None, sort)
}
/// Starts a search from a query whose sides were resolved from Candidate Sources
/// (`resolve_query`). The explicit query is what the search freezes.
pub fn start_resolved(
    slot: &NinjaSearches,
    s: Arc<CatalogueSnapshot>,
    resolved: ResolvedQuery,
) -> AppResult<SearchDto> {
    start_with(slot, s, resolved.query, Some(resolved.sources), vec![])
}
/// The same, with the results listed in the order of `sort` (Order Results).
pub fn start_resolved_sorted(
    slot: &NinjaSearches,
    s: Arc<CatalogueSnapshot>,
    resolved: ResolvedQuery,
    sort: Vec<SortKey>,
) -> AppResult<SearchDto> {
    start_with(slot, s, resolved.query, Some(resolved.sources), sort)
}
/// Identifies what a session answers: the explicit query and, when an order is applied, the order.
/// Without keys it is exactly the key a search always had, so another order is another session and
/// the pages of one order are never served for another.
pub fn session_key(query: &NinjaGeneratorQuery, sort: &[SortKey]) -> AppResult<String> {
    let mut key = serde_json::to_string(query)?;
    if !sort.is_empty() {
        key.push_str(&format!("|sort:{}", serde_json::to_string(sort)?));
    }
    Ok(key)
}
const PRECISION_NOT_EXACT: &str = "A value this order reads is not exact in the Ninja engine's numeric contract (binary fractions of 1/64), so the results keep the default order.";
fn start_with(
    slot: &NinjaSearches,
    s: Arc<CatalogueSnapshot>,
    query: NinjaGeneratorQuery,
    sources: Option<SourcesDto>,
    sort: Vec<SortKey>,
) -> AppResult<SearchDto> {
    // The session answers the order the results REALLY have: an order that could not be applied
    // leaves the default one, which is what the first answer reports.
    let entry = slot.start_keyed(move || {
        let (n, e, a) = catalogue(&s);
        let c = SearchCatalogue {
            ninjas: &n,
            equipment: &e,
            accessories: &a,
            stats: &s.stats,
        };
        let search = NinjaSearch::build_sorted(
            &c,
            query.clone(),
            &sort,
            SearchLimits::default(),
            SortLimits::default(),
        )?;
        let applied: &[SortKey] = if search.order.applied { &sort } else { &[] };
        // Ninja sessions are found by their id, never by key: the catalogue revision they belong
        // to is enforced by the slot (`CatalogueBound`), so the key keeps its ADR-039 contract.
        let key = session_key(&query, applied)?;
        let labels = sort_labels(&search.order.keys, &s.stats);
        let status = if search.preflight.iter().any(|p| p.issue.is_some()) {
            ExecutionStatus::Incomplete
        } else {
            ExecutionStatus::Complete
        };
        Ok((
            key,
            Session {
                snapshot: s,
                sources,
                labels,
                search: Mutex::new(search),
                profiles: Mutex::new(BTreeMap::new()),
                concrete: Mutex::new(BTreeMap::new()),
                task: Mutex::new(None),
                cancellation: SearchCancellation::default(),
                status: Mutex::new(status),
                batches: AtomicU64::new(0),
                reason: Mutex::new(None),
            },
        ))
    })?;
    let search = entry.value.search.lock().unwrap();
    Ok(search_dto(&entry.id, &entry.value, &search))
}
/// Publish the frozen session immediately. Its worker stays parked between explicit batch requests.
pub fn start_progressive(
    slot: &NinjaSearches,
    snapshot: Arc<CatalogueSnapshot>,
    resolved: ResolvedQuery,
    sort: Vec<SortKey>,
) -> AppResult<SearchDto> {
    start_progressive_with(slot, snapshot, resolved.query, Some(resolved.sources), sort)
}
pub fn start_progressive_explicit(
    slot: &NinjaSearches,
    snapshot: Arc<CatalogueSnapshot>,
    query: NinjaGeneratorQuery,
    sort: Vec<SortKey>,
) -> AppResult<SearchDto> {
    start_progressive_with(slot, snapshot, query, None, sort)
}
fn start_progressive_with(
    slot: &NinjaSearches,
    snapshot: Arc<CatalogueSnapshot>,
    query: NinjaGeneratorQuery,
    sources: Option<SourcesDto>,
    sort: Vec<SortKey>,
) -> AppResult<SearchDto> {
    let entry = slot.start_keyed(move || {
        let worker_snapshot = snapshot.clone();
        let worker_query = query.clone();
        let worker_sort = sort.clone();
        let mut task = SearchTask::spawn(move |execution| {
            let (n, e, a) = catalogue(&worker_snapshot);
            NinjaSearch::build_progressive(
                &SearchCatalogue {
                    ninjas: &n,
                    equipment: &e,
                    accessories: &a,
                    stats: &worker_snapshot.stats,
                },
                worker_query,
                &worker_sort,
                SortLimits::default(),
                execution,
            )
        });
        let cancellation = task.cancellation();
        let mut search = NinjaSearch::pending(query.clone(), &sort);
        let initial = task.receive()?;
        // A failure before preflight flushes no metadata, then its terminal error. Preserve
        // immediate request validation rather than publishing an empty running session.
        let initial = match initial {
            BatchEvent::Progress { update: None, .. } => task.receive()?,
            event => event,
        };
        match initial {
            BatchEvent::Progress {
                update,
                work,
                peak_live_units,
                ..
            } => {
                if let Some(update) = update {
                    search.apply_update(update, work, peak_live_units);
                }
            }
            BatchEvent::Finished(result) => {
                search = *result?;
            }
        }
        let labels = sort_labels(&sort, &snapshot.stats);
        Ok((
            session_key(&query, &sort)?,
            Session {
                snapshot,
                sources,
                labels,
                search: Mutex::new(search),
                profiles: Mutex::new(BTreeMap::new()),
                concrete: Mutex::new(BTreeMap::new()),
                task: Mutex::new(Some(task)),
                cancellation,
                status: Mutex::new(ExecutionStatus::Running),
                batches: AtomicU64::new(0),
                reason: Mutex::new(None),
            },
        ))
    })?;
    let search = entry.value.search.lock().unwrap();
    Ok(search_dto(&entry.id, &entry.value, &search))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BatchRequest {
    pub session_id: String,
    #[serde(default)]
    pub resume: bool,
    #[serde(default = "default_batch")]
    pub operations: u64,
}
fn default_batch() -> u64 {
    DEFAULT_BATCH_OPERATIONS
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CancelRequest {
    pub session_id: String,
}

pub fn advance(slot: &NinjaSearches, r: BatchRequest) -> AppResult<SearchDto> {
    if r.operations == 0 || r.operations > 2_000_000 {
        return Err(NinjaGeneratorError {
            code: "INVALID_BATCH",
            message: "A batch must grant 1..2000000 operations".into(),
        }
        .into());
    }
    let s = session(slot, &r.session_id)?;
    slot.compute_batch(|| -> AppResult<()> {
        let mut task = s.value.task.lock().unwrap();
        let mut status = s.value.status.lock().unwrap();
        if matches!(*status, ExecutionStatus::Cancelled) && !r.resume {
            return Ok(());
        }
        let Some(worker) = task.as_mut() else {
            return Ok(());
        };
        if r.resume {
            worker.resume();
            *status = ExecutionStatus::Running;
        }
        drop(status);
        let event = worker.advance(r.operations);
        let mut search = s.value.search.lock().unwrap();
        match event {
            Ok(BatchEvent::Progress {
                update,
                work,
                batches,
                peak_live_units,
            }) => {
                if let Some(update) = update {
                    search.apply_update(update, work, peak_live_units);
                } else {
                    search.work = work;
                    search.statistics.peak_live_units = peak_live_units;
                }
                s.value.batches.store(batches, Ordering::Relaxed);
            }
            Ok(BatchEvent::Finished(Ok(completed))) => {
                search.adopt_completed(*completed);
                let reason = search.preflight.iter().find_map(|p| p.issue.clone());
                *s.value.status.lock().unwrap() = if reason.is_some() {
                    ExecutionStatus::Incomplete
                } else {
                    ExecutionStatus::Complete
                };
                *s.value.reason.lock().unwrap() = reason;
                s.value.batches.fetch_add(1, Ordering::Relaxed);
                *task = None;
            }
            Ok(BatchEvent::Finished(Err(error))) | Err(error) => {
                search.fail_remaining(&error.message);
                *s.value.reason.lock().unwrap() = Some(error.message);
                *s.value.status.lock().unwrap() = ExecutionStatus::Incomplete;
                *task = None;
            }
        }
        Ok(())
    })?;
    // Replacement or catalogue invalidation during a batch may never publish its answer.
    session(slot, &r.session_id)?;
    let search = s.value.search.lock().unwrap();
    Ok(search_dto(&s.id, &s.value, &search))
}
pub fn cancel(slot: &NinjaSearches, r: CancelRequest) -> AppResult<SearchDto> {
    let s = session(slot, &r.session_id)?;
    {
        let mut status = s.value.status.lock().unwrap();
        if matches!(*status, ExecutionStatus::Running) {
            *status = ExecutionStatus::Cancelled;
            s.value.cancellation.cancel();
        }
    }
    // The cancellation token is set before waiting for the current batch's acknowledgement.
    let _task = s.value.task.lock().unwrap();
    session(slot, &r.session_id)?;
    let search = s.value.search.lock().unwrap();
    Ok(search_dto(&s.id, &s.value, &search))
}
pub fn apply_order_progressive(slot: &NinjaSearches, r: ApplyOrderRequest) -> AppResult<SearchDto> {
    let s = session(slot, &r.session_id)?;
    let query = s.value.search.lock().unwrap().query.clone();
    start_progressive_with(
        slot,
        s.value.snapshot.clone(),
        query,
        s.value.sources.clone(),
        r.sort,
    )
}

fn rank_dto(rank: &Rank, order: &OrderOutcome, labels: &[String]) -> RankDto {
    RankDto {
        exact: rank.exact,
        values: rank
            .values
            .iter()
            .zip(order.kinds.iter().zip(labels))
            .map(|(units, (kind, label))| SortValueDto {
                label: label.clone(),
                text: units.map(|u| amount(kind.as_ref(), u as f64 / 1_000_000.0, true)),
            })
            .collect(),
    }
}
fn order_dto(search: &NinjaSearch, labels: &[String]) -> NinjaOrderDto {
    let order = &search.order;
    let state = if !order.requested() {
        OrderDto::default_order()
    } else if order.applied {
        OrderDto::applied()
    } else if order.code == Some("SORT_WORK_LIMIT") {
        OrderDto::not_applied(ORDER_TOO_LARGE)
    } else {
        OrderDto::not_applied(PRECISION_NOT_EXACT)
    };
    NinjaOrderDto {
        state,
        applied_sort: if order.applied {
            order.keys.clone()
        } else {
            vec![]
        },
        labels: labels.to_vec(),
        uncertified_ninjas: search
            .ninjas
            .iter()
            .filter(|n| n.rank.as_ref().is_some_and(|r| !r.exact))
            .count(),
        work: order.work.clone(),
    }
}
fn search_dto(id: &str, session: &Session, search: &NinjaSearch) -> SearchDto {
    SearchDto {
        sources: session.sources.clone(),
        session_id: id.to_string(),
        ninjas: search.ninjas.clone(),
        preflight: search.preflight.clone(),
        dimensions: search.dimensions.clone(),
        work: search.work.clone(),
        progress: search.progress(
            session.status.lock().unwrap().clone(),
            session.batches.load(Ordering::Relaxed),
        ),
        reason: session.reason.lock().unwrap().clone(),
        order: order_dto(search, &session.labels),
        ranks: search
            .ninjas
            .iter()
            .filter_map(|n| {
                Some((
                    n.ninja_id.clone(),
                    rank_dto(n.rank.as_ref()?, &search.order, &session.labels),
                ))
            })
            .collect(),
    }
}
/// Apply order: the results of the CURRENT Generate, in another order. Searches again over the
/// explicit query and the frozen pools the session holds (no Collection is read again and nothing
/// the form says now is used), over the catalogue snapshot the session was built from.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyOrderRequest {
    pub session_id: String,
    #[serde(default)]
    pub sort: Vec<SortKey>,
}
pub fn apply_order(slot: &NinjaSearches, r: ApplyOrderRequest) -> AppResult<SearchDto> {
    let current = session(slot, &r.session_id)?;
    let query = current.value.search.lock().unwrap().query.clone();
    start_with(
        slot,
        current.value.snapshot.clone(),
        query,
        current.value.sources.clone(),
        r.sort,
    )
}
fn session(slot: &NinjaSearches, id: &str) -> AppResult<Arc<SearchEntry<Session>>> {
    slot.current().filter(|s| s.id == id).ok_or_else(|| {
        NinjaGeneratorError {
            code: "SESSION_EXPIRED",
            message: "This Ninja Generator session has been replaced".into(),
        }
        .into()
    })
}
pub fn families(slot: &NinjaSearches, r: PageRequest) -> AppResult<Vec<BuildFamily>> {
    let s = session(slot, &r.session_id)?;
    let search = s.value.search.lock().unwrap();
    Ok(search.families(&r.ninja_id, r.offset, r.limit)?)
}
/// The Families of an identity as the screen lists them: in the order of the search, each with the
/// value it is ordered by when an order is applied.
pub fn families_ranked(slot: &NinjaSearches, r: PageRequest) -> AppResult<Vec<BuildFamilyDto>> {
    let s = session(slot, &r.session_id)?;
    let search = s.value.search.lock().unwrap();
    Ok(search
        .families(&r.ninja_id, r.offset, r.limit)?
        .into_iter()
        .map(|family| BuildFamilyDto {
            rank: family
                .rank
                .as_ref()
                .map(|rank| rank_dto(rank, &search.order, &s.value.labels)),
            family,
        })
        .collect())
}
pub fn profiles(slot: &NinjaSearches, r: ProfileRequest) -> AppResult<ProfilePage> {
    let s = session(slot, &r.session_id)?;
    let key = (r.family_id, r.offset, r.limit);
    let mut cache = s.value.profiles.lock().unwrap();
    if let Some(p) = cache.get(&key) {
        let mut p = p.clone();
        p.count = s.value.search.lock().unwrap().profile_count(r.family_id)?;
        if let Some(total) = &p.count.value {
            p.has_more = BigCount::from_usize(r.offset + p.items.len()) < *total;
        }
        return Ok(p);
    }
    let p = s.value.search.lock().unwrap().profiles(
        r.family_id,
        r.offset,
        r.limit,
        SearchLimits::default(),
    )?;
    if p.issue.is_none() {
        if cache.len() >= 256 {
            cache.pop_first();
        }
        cache.insert(key, p.clone());
    }
    Ok(p)
}
pub fn concrete(slot: &NinjaSearches, r: ConcreteRequest) -> AppResult<ConcretePageDto> {
    let s = session(slot, &r.session_id)?;
    let key = (r.family_id, r.profile_id, r.offset.decimal(), r.limit);
    let mut cache = s.value.concrete.lock().unwrap();
    if let Some(p) = cache.get(&key) {
        return Ok(p.clone());
    }
    let p = s.value.search.lock().unwrap().concrete(
        r.family_id,
        r.profile_id,
        r.offset,
        r.limit,
        SearchLimits::default(),
    )?;
    // The canonical evaluator is bound to each item's real Ninja/Awakening/Nature context.
    // Only the read model is added; membership, counts and unranking stay engine-owned.
    let repository = SnapshotRepository(s.value.snapshot.clone());
    let presentation = p
        .items
        .iter()
        .map(|build| {
            let read = crate::ninja_build::evaluate_build(&repository, build)?;
            Ok(ConcreteBuildPresentationDto {
                equipment: ConcreteGearDto {
                    slots: concrete_slots(&s.value.snapshot, read.equipment.slots, false),
                    previews: read.equipment.previews,
                },
                accessories: ConcreteGearDto {
                    slots: concrete_slots(&s.value.snapshot, read.accessories.slots, true),
                    previews: read.accessories.previews,
                },
                pairs: read.accessories.pairs,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    let p = ConcretePageDto {
        offset: p.offset,
        items: p.items,
        count: p.count,
        has_more: p.has_more,
        work: p.work,
        presentation,
    };
    if cache.len() >= 256 {
        cache.pop_first();
    }
    cache.insert(key, p.clone());
    Ok(p)
}
pub(crate) struct SnapshotRepository(pub(crate) Arc<CatalogueSnapshot>);
impl CatalogueRepository for SnapshotRepository {
    fn list(&self) -> AppResult<Vec<CatalogueEntry>> {
        Ok(self
            .0
            .contents
            .iter()
            .map(crate::catalogue::entry)
            .collect())
    }
    fn get_content(&self, id: &ContentId) -> AppResult<Option<Content>> {
        Ok(self
            .0
            .contents
            .iter()
            .find(|c| crate::catalogue::entry(c).id == *id)
            .cloned())
    }
    fn snapshot(&self) -> AppResult<Option<CatalogueSnapshot>> {
        Ok(Some((*self.0).clone()))
    }
}
/// Resolve the indexed variant server-side, rather than trusting an arbitrary client build.
pub fn inspect(
    slot: &NinjaSearches,
    r: InspectRequest,
) -> AppResult<crate::ninja_build::NinjaBuildDto> {
    let s = session(slot, &r.session_id)?;
    let page = concrete(
        slot,
        ConcreteRequest {
            session_id: r.session_id,
            family_id: r.family_id,
            profile_id: r.profile_id,
            offset: r.offset,
            limit: 1,
        },
    )?;
    crate::ninja_build::evaluate_build(
        &SnapshotRepository(s.value.snapshot.clone()),
        &page.items[0],
    )
}
