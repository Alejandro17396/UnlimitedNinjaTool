//! Equipment Combination Generator use cases (M8) and their presentation DTOs. Which loadouts
//! satisfy a query, how they group into Structural Combinations, Stage Profiles and Concrete
//! Variants, in which order and with which totals and counts is decided by
//! `engine::equipment_generator`; this module reads the catalogue, builds the candidate pool,
//! calls the solver and formats the answer. Candidate sources resolve in application before the
//! solver receives the explicit pool; the solver knows nothing about Collections.
pub use crate::candidate_source::resolve_equipment_pool as resolve_source;
use crate::{
    AppResult,
    candidate_source::{
        CandidateSource, FrozenPool, ResolvedPoolDto, SourceInfoDto, all_equipment_pool,
        describe_frozen, expand_equipment,
    },
    catalogue::*,
    equipment_build::{
        ActiveBonusDto, EquipmentOptionDto, active_bonus_dtos, enum_text, equipment_sets, options,
        piece_previews, stat_name,
    },
    presentation,
    preview::{PiecePreviewDto, stage_label},
    search_session::{SearchEntry, SearchSlot, page_count},
    semantic_filter::{
        ContributionPartDto, CriterionResultDto, SemanticStatDto, amount, kind_label, stat_rows,
    },
    sort_options::{
        ORDER_TOO_LARGE, OrderDto, SortOptionsDto, SortValueDto, sort_labels, sort_options,
        sort_value_dtos,
    },
};
use domain::*;
pub use engine::equipment_generator::{GeneratorError, GeneratorQuery, StageProfileKey};
use engine::{
    equipment_generator::{
        EquipmentSolver, GeneratedCombination, GeneratedLoadout, GeneratedProfile, MAX_CRITERIA,
        StructuralRanking, generator_contribution_kinds, possible_compositions,
    },
    equipment_pool::catalogue_pool,
    sort_order::SortKey,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
mod progressive;
pub use progressive::{
    BatchRequest, CancelRequest, advance, cancel, progressive_page, start_progressive,
};

/// Results a page holds when the request does not say, and the most it may ask for.
pub const PAGE_SIZE: usize = 20;
pub const MAX_PAGE_SIZE: usize = 50;
/// Concrete Variants per page when the request does not say.
pub const VARIANTS_PAGE_SIZE: usize = 6;

/// A way to divide the six slots between sets that some loadout of the pool can have.
#[derive(Debug, Serialize)]
pub struct CompositionOptionDto {
    /// Pieces per set, largest first: what a query sends back.
    pub parts: Vec<usize>,
    /// `4 + 2`
    pub label: String,
}
/// What the generator's form may offer and what the search covers, all read from the catalogue.
#[derive(Debug, Serialize)]
pub struct GeneratorOptionsDto {
    /// Stats a criterion can name (piece stats and set bonuses), with their contribution types.
    pub stats: Vec<SemanticStatDto>,
    /// The compositions the pool allows (derived from its number of sets, never a fixed list).
    pub compositions: Vec<CompositionOptionDto>,
    /// Which candidates the search covers: `CATALOGUE` (the whole catalogue) or `COLLECTION`.
    pub pool_scope: &'static str,
    /// The Candidate Source the options describe: its label, how many saved members the current
    /// catalogue can use, which cannot and why, and the sets that take part.
    pub source: SourceInfoDto,
    pub pool_identity: String,
    pub pool_size: usize,
    /// Complete loadouts the pool can form, before any pruning.
    pub search_space: f64,
    pub max_criteria: usize,
    /// What an order may name: the stats above and the aggregates of the catalogue's groups.
    pub sort: SortOptionsDto,
    pub page_size: usize,
    pub max_page_size: usize,
    /// Concrete Variants shown per page.
    pub variants_page_size: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerateRequest {
    pub query: GeneratorQuery,
    /// Where to continue: the `next_cursor` of the previous answer, unchanged (the canonical first
    /// loadout of the next combination in the listing order).
    #[serde(default)]
    pub cursor: Option<ManualEquipmentLoadout>,
    /// Structural Combinations wanted in this page (1 to `MAX_PAGE_SIZE`).
    #[serde(default)]
    pub limit: Option<usize>,
}
/// The Concrete Variants of one Stage Profile of a query.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantsRequest {
    pub query: GeneratorQuery,
    /// The order the search was ranked by (the profile key carries the totals of its keys).
    #[serde(default)]
    pub sort: Vec<SortKey>,
    /// The `key` of a Stage Profile of that query, unchanged.
    pub profile: StageProfileKey,
    /// The pool the search froze (`pool.frozen` of its pages). Variants never leave it: absent
    /// means the whole catalogue, which is only right for a search that started from `All`.
    #[serde(default)]
    pub pool: FrozenPool,
    /// Page of the profile's Concrete Variants, counted from 1 (the first when absent).
    #[serde(default)]
    pub page: Option<usize>,
    /// Variants per page (1 to `MAX_PAGE_SIZE`, `VARIANTS_PAGE_SIZE` when absent).
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct SetCountDto {
    pub set_id: ContentId,
    pub set_name: String,
    pub pieces: usize,
}
/// One concrete loadout.
#[derive(Debug, Serialize)]
pub struct GeneratedLoadoutDto {
    /// The complete loadout, exactly one selection per slot. Copying it elsewhere (the Equipment
    /// Builder, a Saved Loadout) copies exactly this.
    pub loadout: ManualEquipmentLoadout,
    /// Stable identity of the six selections, for lists.
    pub key: String,
    pub slots: Vec<EquipmentOptionDto>,
    /// Pieces per set, most first.
    pub composition: Vec<SetCountDto>,
    /// `4 + 2`, `2 + 2 + 2`, `6`...
    pub composition_label: String,
    pub bonuses: Vec<ActiveBonusDto>,
    /// One per criterion, in the order asked, with the calculated total and its contributions.
    pub criteria: Vec<CriterionResultDto>,
    /// What each sort key of the order reads from this loadout, in the order of the keys.
    pub sort_values: Vec<SortValueDto>,
    /// The Equipment Builder's contextual preview of each of the six pieces for THIS loadout
    /// (the same engine result and the same presentation), one per slot. Only the Concrete
    /// Variants of a variants page carry it, as do confirmed single-variant representatives.
    pub previews: Vec<PiecePreviewDto>,
}
#[derive(Debug, Serialize)]
pub struct VariantsSummaryDto {
    /// Concrete Variants of the profile; exact when `complete`, otherwise at least this many.
    pub count: u64,
    pub complete: bool,
    /// No single variant is at least as good as every other in every static contribution. Nothing
    /// is ranked: every variant stays available.
    pub has_tradeoffs: bool,
    /// The representative is at least as good as every other variant in every static
    /// contribution; otherwise it is just the first in canonical order.
    ///
    /// There is no separate "unknown": when `complete` is false, or the contributions cannot be
    /// compared exactly (a value off the six-decimal grid), BOTH booleans are false; when the
    /// answer is known (complete and exact) exactly one of them is true.
    pub representative_is_dominant: bool,
}
/// A Stage Profile: a mechanically different result of a Structural Combination. The bonuses that
/// are really active (with the stage the engine's rule gives each) and the totals of the criteria
/// are the same for all its Concrete Variants; the representative stands for it.
#[derive(Debug, Serialize)]
pub struct StageProfileDto {
    /// Stable identity of the profile, for lists.
    pub id: String,
    /// Send it back (with the same query) to list the profile's Concrete Variants.
    pub key: StageProfileKey,
    pub variants: VariantsSummaryDto,
    pub representative: GeneratedLoadoutDto,
}
/// A Structural Combination: only which sets take part and how many pieces each gives. Stages and
/// reincarnations are not part of it; they make its Stage Profiles.
#[derive(Debug, Serialize)]
pub struct CombinationDto {
    /// Stable identity of the combination, for lists.
    pub id: String,
    /// Pieces per set, most first.
    pub sets: Vec<SetCountDto>,
    /// `4 + 2`, `2 + 2 + 2`, `6`...
    pub composition_label: String,
    pub profiles: Vec<StageProfileDto>,
    /// Stage Profiles found; exact when `complete`, otherwise at least this many.
    pub profile_count: usize,
    /// Concrete Variants of all the profiles; exact when `complete`, otherwise at least this many.
    pub variant_count: u64,
    pub complete: bool,
}
/// How many of each level this page holds (what the application answered, not a recount).
#[derive(Debug, Serialize)]
pub struct PageCountsDto {
    pub combinations: usize,
    pub profiles: usize,
    pub variants: u64,
    /// Every number is exact; otherwise profiles and variants are "at least".
    pub complete: bool,
}
#[derive(Debug, Serialize)]
pub struct SearchStatsDto {
    pub pool_size: usize,
    pub search_space: f64,
    /// Distinct aggregate states the solver created (M8.1 counts states, not loadouts).
    pub states_processed: u64,
    /// Ways of extending a state by one slot that were considered.
    pub transitions_considered: u64,
    /// Transitions cut because no completion could satisfy the query (a safe bound).
    pub states_pruned: u64,
    /// Slots without any candidate; no loadout exists while this is not empty.
    pub empty_slots: Vec<String>,
    pub elapsed_ms: u64,
}
#[derive(Debug, Serialize)]
pub struct GeneratorPageDto {
    pub combinations: Vec<CombinationDto>,
    pub counts: PageCountsDto,
    /// Send it back as `cursor` to continue. Absent when every combination has been listed.
    pub next_cursor: Option<ManualEquipmentLoadout>,
    pub has_more: bool,
    /// The search examined the whole query, so the listing order covers every combination. When
    /// false the search reached its work limit: combinations may be MISSING and the order shown is
    /// partial, not proven.
    pub order_complete: bool,
    pub stats: SearchStatsDto,
}
/// One page of the Concrete Variants of a Stage Profile, in their listing order (the query's
/// criteria in the order asked, then stage advancement, then the canonical key).
#[derive(Debug, Serialize)]
pub struct VariantsPageDto {
    pub variants: Vec<GeneratedLoadoutDto>,
    /// Concrete Variants of the profile; exact when `complete`, otherwise at least this many.
    pub total: u64,
    pub complete: bool,
    /// The page returned, counted from 1.
    pub page: usize,
    pub page_size: usize,
    /// Pages the total makes (0 when there is no variant). A page beyond it is answered with no
    /// variants and the same totals.
    pub page_count: usize,
    /// Position (from 1) of the first and last variant of this page in the whole listing; both 0
    /// when the page holds none.
    pub from: u64,
    pub to: u64,
    pub stats: SearchStatsDto,
}

pub fn generator_options(repository: &impl CatalogueRepository) -> AppResult<GeneratorOptionsDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    generator_options_for(&snapshot, &all_equipment_pool(&snapshot)?)
}
/// The options of the form for a resolved Candidate Source. Statistics and criteria keep the
/// meaning the whole catalogue gives them (the definitions are never restricted); only what
/// depends on the candidates (compositions, pool size, search space, identity) is derived from the
/// pool.
pub fn generator_options_for(
    snapshot: &CatalogueSnapshot,
    resolved: &ResolvedPoolDto,
) -> AppResult<GeneratorOptionsDto> {
    let sets = equipment_sets(snapshot);
    let stats = stat_rows(generator_contribution_kinds(&sets)?, &snapshot.stats);
    let pool = expand_equipment(snapshot, &resolved.frozen)?;
    let mut space = 1.0;
    for slot in EquipmentSlot::ALL {
        let candidates = pool
            .iter()
            .filter(|s| {
                sets.iter()
                    .find(|d| d.id == s.set_id)
                    .and_then(|d| d.pieces.iter().find(|p| p.id == s.piece_id))
                    .is_some_and(|p| p.slot == *slot)
            })
            .count();
        space *= candidates as f64;
    }
    let set_count = sets
        .iter()
        .filter(|d| pool.iter().any(|s| s.set_id == d.id))
        .count();
    Ok(GeneratorOptionsDto {
        stats: stats.clone(),
        sort: sort_options(&stats, &snapshot.stats),
        compositions: possible_compositions(set_count)
            .into_iter()
            .map(|parts| CompositionOptionDto {
                label: composition_label(&parts),
                parts,
            })
            .collect(),
        pool_scope: if resolved.info.kind == "ALL" {
            "CATALOGUE"
        } else {
            "COLLECTION"
        },
        source: resolved.info.clone(),
        pool_identity: engine::stat_maximum::describe_pool(&pool).identity,
        pool_size: pool.len(),
        search_space: space,
        max_criteria: MAX_CRITERIA,
        page_size: PAGE_SIZE,
        max_page_size: MAX_PAGE_SIZE,
        variants_page_size: VARIANTS_PAGE_SIZE,
    })
}
fn composition_label(parts: &[usize]) -> String {
    parts
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(" + ")
}

/// One page of the Structural Combinations of the WHOLE catalogue that satisfy the query, in the
/// listing order of `engine::equipment_generator` (the best query vector each reaches, then a
/// canonical key), each with its Stage Profiles in their own listing order.
pub fn generate(
    repository: &impl CatalogueRepository,
    request: &GenerateRequest,
) -> AppResult<GeneratorPageDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let sets = equipment_sets(&snapshot);
    let pool = catalogue_pool(&sets)?;
    generate_from_pool(&snapshot, &sets, &pool, request)
}
/// One page of the Concrete Variants of a Stage Profile of the whole catalogue.
pub fn variants(
    repository: &impl CatalogueRepository,
    request: &VariantsRequest,
) -> AppResult<VariantsPageDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    variants_for_snapshot(&snapshot, request)
}
/// The same page of Concrete Variants from a catalogue snapshot the caller already holds.
pub fn variants_for_snapshot(
    snapshot: &CatalogueSnapshot,
    request: &VariantsRequest,
) -> AppResult<VariantsPageDto> {
    let sets = equipment_sets(snapshot);
    // The pool of the search the variants belong to, never the whole catalogue by default.
    let pool = expand_equipment(snapshot, &request.pool)?;
    variants_from_pool(snapshot, &sets, &pool, request)
}

fn checked_limit(limit: Option<usize>) -> AppResult<usize> {
    let limit = limit.unwrap_or(PAGE_SIZE);
    if limit == 0 || limit > MAX_PAGE_SIZE {
        return Err(GeneratorError::InvalidLimit(format!(
            "A page holds between 1 and {MAX_PAGE_SIZE} results"
        ))
        .into());
    }
    Ok(limit)
}
fn stats_dto(
    stats: &engine::equipment_generator::SearchStats,
    started: std::time::Instant,
) -> SearchStatsDto {
    SearchStatsDto {
        pool_size: stats.pool_size,
        search_space: stats.search_space,
        states_processed: stats.states_processed,
        transitions_considered: stats.transitions_considered,
        states_pruned: stats.states_pruned,
        empty_slots: stats
            .empty_slots
            .iter()
            .map(|s| presentation::label(&enum_text(s)))
            .collect(),
        elapsed_ms: started.elapsed().as_millis() as u64,
    }
}

/// The same use case over any candidate pool: presenting a page does not depend on how the pool
/// was chosen.
pub(crate) fn generate_from_pool(
    snapshot: &CatalogueSnapshot,
    sets: &[&EquipmentSetDefinition],
    pool: &[EquipmentSelection],
    request: &GenerateRequest,
) -> AppResult<GeneratorPageDto> {
    let started = std::time::Instant::now();
    let limit = checked_limit(request.limit)?;
    let solver = EquipmentSolver::new(&request.query, pool, sets, &snapshot.stats)?;
    let page = solver.combinations_page(request.cursor.as_ref(), limit)?;
    let available = options(snapshot)?;
    let set_name = set_namer(sets);
    let combinations = page
        .combinations
        .iter()
        .map(|c| present_combination(c, &available, &set_name, &snapshot.stats, &[]))
        .collect::<AppResult<Vec<_>>>()?;
    let counts = PageCountsDto {
        combinations: combinations.len(),
        profiles: combinations.iter().map(|c| c.profile_count).sum(),
        variants: combinations.iter().map(|c| c.variant_count).sum(),
        complete: combinations.iter().all(|c| c.complete),
    };
    Ok(GeneratorPageDto {
        has_more: page.has_more(),
        combinations,
        counts,
        next_cursor: page.next_cursor,
        order_complete: page.order_complete,
        stats: stats_dto(&page.stats, started),
    })
}
// -- Search sessions (M9.2) -----------------------------------------------------------------------

/// A new search: the query to rank and how many Structural Combinations a page holds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchRequest {
    pub query: GeneratorQuery,
    /// The order of the listing (Sort Results). Empty is the default order. It is never a filter:
    /// it changes how the same valid loadouts are listed, never which ones are.
    #[serde(default)]
    pub sort: Vec<SortKey>,
    /// Search exactly this pool (the one a search froze) instead of resolving `source`: the same
    /// results in another order.
    #[serde(default)]
    pub pool: Option<FrozenPool>,
    /// Where the candidates come from. The transport layer resolves it (`resolve_source`) and hands
    /// the result to `start_search`; the search then freezes that pool.
    #[serde(default)]
    pub source: CandidateSource,
    /// Structural Combinations per page (1 to `MAX_PAGE_SIZE`, `PAGE_SIZE` when absent).
    #[serde(default)]
    pub limit: Option<usize>,
}
/// A page of a search that was started before. The query travels with it so that a session that no
/// longer exists can be rebuilt; `session` is opaque.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchPageRequest {
    pub query: GeneratorQuery,
    /// The order the search was ranked by (the one its first answer reported as applied).
    #[serde(default)]
    pub sort: Vec<SortKey>,
    /// The pool the search froze (`pool.frozen` of its first answer), so that a session that no
    /// longer exists is rebuilt from the ORIGINAL pool and never from a Collection as it is now.
    /// Absent means the whole catalogue.
    #[serde(default)]
    pub pool: FrozenPool,
    pub session: String,
    /// Counted from 1.
    pub page: usize,
    #[serde(default)]
    pub limit: Option<usize>,
}
pub type SearchPageDto = crate::search_session::SearchPageDto<CombinationDto, SearchStatsDto>;
/// The Equipment Generator's session slot: at most one search at a time.
pub type EquipmentSearches = SearchSlot<EquipmentSearch>;
impl crate::search_session::CatalogueBound for EquipmentSearch {
    fn catalogue_revision(&self) -> u64 {
        self.snapshot.revision
    }
}

/// What one Equipment search keeps: the ranking of the query over the whole catalogue and the owned
/// inputs a page needs to be expanded from it (the solver borrows them, so it is rebuilt for each
/// page; that costs a few milliseconds and never ranks).
pub struct EquipmentSearch {
    snapshot: Arc<CatalogueSnapshot>,
    query: GeneratorQuery,
    /// The order the listing really has: the requested one, or none when it could not be applied.
    sort: Vec<SortKey>,
    order: OrderDto,
    /// The explicit candidates the search was ranked over, frozen when it started.
    pool: Vec<EquipmentSelection>,
    resolved: ResolvedPoolDto,
    ranking: StructuralRanking,
    runtime: Option<Mutex<progressive::Runtime>>,
    cancellation: Option<engine::generator_execution::Cancellation>,
}
impl EquipmentSearch {
    /// Ranks the query over the whole catalogue: the one expensive step of a search.
    pub fn build(snapshot: Arc<CatalogueSnapshot>, query: GeneratorQuery) -> AppResult<Self> {
        let all = all_equipment_pool(&snapshot)?;
        Self::build_in(snapshot, query, all)
    }
    /// Ranks the query over the frozen pool of a resolved Candidate Source.
    pub fn build_in(
        snapshot: Arc<CatalogueSnapshot>,
        query: GeneratorQuery,
        resolved: ResolvedPoolDto,
    ) -> AppResult<Self> {
        Self::build_sorted(snapshot, query, vec![], resolved)
    }
    /// The same, listed in the order of `sort`. An order the ranking's work cap cannot finish is
    /// not applied: the listing keeps the default order and says so (`order`).
    pub fn build_sorted(
        snapshot: Arc<CatalogueSnapshot>,
        query: GeneratorQuery,
        sort: Vec<SortKey>,
        resolved: ResolvedPoolDto,
    ) -> AppResult<Self> {
        Self::build_with(snapshot, query, sort, resolved, |solver| solver)
    }
    /// The same under a lowered work cap of the ranking walk, so that a partial ranking can be
    /// provoked on a small catalogue. For tests.
    pub fn build_capped(
        snapshot: Arc<CatalogueSnapshot>,
        query: GeneratorQuery,
        states: u64,
        transitions: u64,
    ) -> AppResult<Self> {
        let all = all_equipment_pool(&snapshot)?;
        Self::build_with(snapshot, query, vec![], all, |solver| {
            solver.with_rank_caps(states, transitions)
        })
    }
    /// The same under a lowered work cap, in the order of `sort`. For tests.
    pub fn build_sorted_capped(
        snapshot: Arc<CatalogueSnapshot>,
        query: GeneratorQuery,
        sort: Vec<SortKey>,
        states: u64,
        transitions: u64,
    ) -> AppResult<Self> {
        let all = all_equipment_pool(&snapshot)?;
        Self::build_with(snapshot, query, sort, all, |solver| {
            solver.with_rank_caps(states, transitions)
        })
    }
    fn build_with(
        snapshot: Arc<CatalogueSnapshot>,
        query: GeneratorQuery,
        sort: Vec<SortKey>,
        resolved: ResolvedPoolDto,
        configure: impl for<'a> Fn(EquipmentSolver<'a>) -> EquipmentSolver<'a>,
    ) -> AppResult<Self> {
        let (ranking, pool, sort, order) = {
            let sets = equipment_sets(&snapshot);
            // The explicit pool the engine receives; the full definitions stay available to it.
            let pool = expand_equipment(&snapshot, &resolved.frozen)?;
            let default = || -> AppResult<StructuralRanking> {
                Ok(
                    configure(EquipmentSolver::new(&query, &pool, &sets, &snapshot.stats)?)
                        .rank()?,
                )
            };
            if sort.is_empty() {
                (default()?, pool.clone(), sort, OrderDto::default_order())
            } else {
                let solver = configure(EquipmentSolver::new_sorted(
                    &query,
                    &sort,
                    &pool,
                    &sets,
                    &snapshot.stats,
                )?);
                match solver.rank_exact()? {
                    Some(ranking) => (ranking, pool.clone(), sort, OrderDto::applied()),
                    // The order needs more work than the cap allows: never list a partial set
                    // because of an order, so the results keep the default one.
                    None => (
                        default()?,
                        pool.clone(),
                        vec![],
                        OrderDto::not_applied(ORDER_TOO_LARGE),
                    ),
                }
            }
        };
        Ok(Self {
            snapshot,
            query,
            sort,
            order,
            pool,
            resolved,
            ranking,
            runtime: None,
            cancellation: None,
        })
    }
    /// The order the listing has (empty: the default one).
    pub fn sort(&self) -> &[SortKey] {
        &self.sort
    }
    pub fn order(&self) -> &OrderDto {
        &self.order
    }
    /// The pool this search froze.
    pub fn pool(&self) -> &ResolvedPoolDto {
        &self.resolved
    }
    /// Structural Combinations in the ranking.
    pub fn total_combinations(&self) -> usize {
        self.runtime
            .as_ref()
            .map_or_else(|| self.ranking.len(), |r| r.lock().unwrap().ranking.len())
    }
    pub fn order_complete(&self) -> bool {
        self.runtime.as_ref().map_or_else(
            || self.ranking.is_complete(),
            |r| r.lock().unwrap().ranking.is_complete(),
        )
    }
    /// Bytes the ranking keeps (the part of a session that grows with the query).
    pub fn retained_bytes(&self) -> usize {
        self.total_combinations() * StructuralRanking::bytes_per_entry()
    }
    /// Expands one page from the ranking; `with_ranking_work` adds what the ranking cost to the
    /// stats (the first answer of a search).
    pub fn page(
        &self,
        session: &str,
        page: usize,
        limit: usize,
        with_ranking_work: bool,
        started: std::time::Instant,
    ) -> AppResult<SearchPageDto> {
        if let Some(runtime) = &self.runtime {
            return progressive::page(
                self,
                &mut runtime.lock().unwrap(),
                session,
                page,
                limit,
                started,
            );
        }
        let total = self.ranking.len();
        let pages = page_count(total, limit);
        if page == 0 || (page > pages && page > 1) {
            return Err(GeneratorError::InvalidPage(format!(
                "Page {page} does not exist: the search has {pages} pages"
            ))
            .into());
        }
        let start = (page - 1) * limit;
        let sets = equipment_sets(&self.snapshot);
        let solver = EquipmentSolver::new_sorted(
            &self.query,
            &self.sort,
            &self.pool,
            &sets,
            &self.snapshot.stats,
        )?;
        let slice = solver.combinations_slice(&self.ranking, start, start + limit)?;
        let available = options(&self.snapshot)?;
        let set_name = set_namer(&sets);
        let labels = sort_labels(&self.sort, &self.snapshot.stats);
        let combinations = slice
            .combinations
            .iter()
            .map(|c| present_combination(c, &available, &set_name, &self.snapshot.stats, &labels))
            .collect::<AppResult<Vec<_>>>()?;
        let counts = PageCountsDto {
            combinations: combinations.len(),
            profiles: combinations.iter().map(|c| c.profile_count).sum(),
            variants: combinations.iter().map(|c| c.variant_count).sum(),
            complete: combinations.iter().all(|c| c.complete),
        };
        let ranking = self.ranking.stats();
        let mut stats = stats_dto(&slice.stats, started);
        stats.pool_size = ranking.pool_size;
        stats.search_space = ranking.search_space;
        stats.empty_slots = ranking
            .empty_slots
            .iter()
            .map(|s| presentation::label(&enum_text(s)))
            .collect();
        if with_ranking_work {
            stats.states_processed += ranking.states_processed;
            stats.transitions_considered += ranking.transitions_considered;
            stats.states_pruned += ranking.states_pruned;
        }
        Ok(SearchPageDto {
            session: session.to_string(),
            page,
            page_size: limit,
            page_count: pages,
            total_combinations: total,
            order_complete: self.ranking.is_complete(),
            progress: None,
            order: self.order.clone(),
            combinations,
            counts,
            stats,
            pool: self.resolved.clone(),
        })
    }
}
/// Identifies the query, the frozen pool and the catalogue a session answers: another pool is
/// another search, and so is another catalogue identity (base pack, version AND revision).
fn search_key(
    snapshot: &CatalogueSnapshot,
    query: &GeneratorQuery,
    sort: &[SortKey],
    pool: &FrozenPool,
) -> AppResult<String> {
    let mut key = format!(
        "{}#{}|{}|{}",
        snapshot.identity(),
        snapshot.contents.len(),
        serde_json::to_string(query)?,
        serde_json::to_string(&pool.canonical())?
    );
    // The order is part of what a session answers: a page of one order is never served for
    // another. Without keys the key is exactly the one searches always had.
    if !sort.is_empty() {
        key.push_str(&format!("|sort:{}", serde_json::to_string(sort)?));
    }
    Ok(key)
}
/// Generate: ranks the query once over the pool the Candidate Source resolved to (`pool`, see
/// `resolve_source`), keeps the ranking as the Generator's session (replacing the previous one) and
/// answers with its first page. The pool is frozen with the session.
pub fn start_search(
    slot: &EquipmentSearches,
    snapshot: &Arc<CatalogueSnapshot>,
    pool: ResolvedPoolDto,
    request: &SearchRequest,
) -> AppResult<SearchPageDto> {
    let started = std::time::Instant::now();
    let limit = checked_limit(request.limit)?;
    let frozen = pool.frozen.clone();
    // The session answers the order the listing REALLY has: an order that could not be applied leaves
    // the default one, which is what the first answer reports and later pages ask for.
    let entry = slot.start_keyed(|| {
        let search = EquipmentSearch::build_sorted(
            snapshot.clone(),
            request.query.clone(),
            request.sort.clone(),
            pool,
        )?;
        let key = search_key(snapshot, &request.query, search.sort(), &frozen)?;
        Ok((key, search))
    })?;
    entry.value.page(&entry.id, 1, limit, true, started)
}
/// Next, Previous or any page of a search: expands it from the session without ranking again. If
/// the session no longer exists, the ranking is rebuilt for the query the request carries.
pub fn search_page(
    slot: &EquipmentSearches,
    snapshot: &Arc<CatalogueSnapshot>,
    request: &SearchPageRequest,
) -> AppResult<SearchPageDto> {
    let started = std::time::Instant::now();
    let limit = checked_limit(request.limit)?;
    let key = search_key(snapshot, &request.query, &request.sort, &request.pool)?;
    let entry: Arc<SearchEntry<EquipmentSearch>> =
        slot.find_or_rebuild(&request.session, &key, || {
            // Rebuilt from the pool the request carries (the one the search froze), never from a
            // Collection as it is now.
            let pool = describe_frozen(snapshot, &request.pool, CollectionDomain::Equipment)?;
            EquipmentSearch::build_sorted(
                snapshot.clone(),
                request.query.clone(),
                request.sort.clone(),
                pool,
            )
        })?;
    entry
        .value
        .page(&entry.id, request.page, limit, false, started)
}

pub(crate) fn variants_from_pool(
    snapshot: &CatalogueSnapshot,
    sets: &[&EquipmentSetDefinition],
    pool: &[EquipmentSelection],
    request: &VariantsRequest,
) -> AppResult<VariantsPageDto> {
    let started = std::time::Instant::now();
    let limit = match request.limit {
        None => VARIANTS_PAGE_SIZE,
        Some(_) => checked_limit(request.limit)?,
    };
    let page = request.page.unwrap_or(1);
    let offset = page
        .checked_sub(1)
        .and_then(|before| before.checked_mul(limit))
        .ok_or_else(|| GeneratorError::InvalidPage("Pages are counted from 1".into()))?;
    let solver =
        EquipmentSolver::new_sorted(&request.query, &request.sort, pool, sets, &snapshot.stats)?;
    let window = solver.variants_window(&request.profile, offset, limit)?;
    let available = options(snapshot)?;
    let set_name = set_namer(sets);
    let labels = sort_labels(&request.sort, &snapshot.stats);
    let variants = window
        .solutions
        .iter()
        .map(|g| present(g, &available, &set_name, &snapshot.stats, &labels, true))
        .collect::<AppResult<Vec<_>>>()?;
    let shown = variants.len() as u64;
    Ok(VariantsPageDto {
        from: if shown == 0 { 0 } else { offset as u64 + 1 },
        to: if shown == 0 { 0 } else { offset as u64 + shown },
        variants,
        total: window.total,
        complete: window.complete,
        page,
        page_size: limit,
        page_count: window.total.div_ceil(limit as u64) as usize,
        stats: stats_dto(&window.stats, started),
    })
}
fn set_namer<'a>(sets: &'a [&'a EquipmentSetDefinition]) -> impl Fn(&ContentId) -> String + 'a {
    move |id| {
        sets.iter()
            .find(|d| d.id == *id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| id.0.clone())
    }
}
fn present_combination(
    combination: &GeneratedCombination,
    available: &[EquipmentOptionDto],
    set_name: &dyn Fn(&ContentId) -> String,
    stats: &StatCatalogue,
    sort_labels: &[String],
) -> AppResult<CombinationDto> {
    let mut sets: Vec<SetCountDto> = combination
        .sets
        .iter()
        .map(|s| SetCountDto {
            set_id: s.set_id.clone(),
            set_name: set_name(&s.set_id),
            pieces: s.pieces,
        })
        .collect();
    sets.sort_by(|a, b| {
        b.pieces
            .cmp(&a.pieces)
            .then_with(|| a.set_name.cmp(&b.set_name))
    });
    let composition_label = composition_label(&sets.iter().map(|s| s.pieces).collect::<Vec<_>>());
    let profiles = combination
        .profiles
        .iter()
        .map(|p| present_profile(p, available, set_name, stats, sort_labels))
        .collect::<AppResult<Vec<_>>>()?;
    Ok(CombinationDto {
        id: serde_json::to_string(&combination.sets)?,
        sets,
        composition_label,
        profile_count: profiles.len(),
        profiles,
        variant_count: combination.variant_count,
        complete: combination.complete,
    })
}
fn present_profile(
    profile: &GeneratedProfile,
    available: &[EquipmentOptionDto],
    set_name: &dyn Fn(&ContentId) -> String,
    stats: &StatCatalogue,
    sort_labels: &[String],
) -> AppResult<StageProfileDto> {
    Ok(StageProfileDto {
        id: serde_json::to_string(&profile.key)?,
        key: profile.key.clone(),
        variants: VariantsSummaryDto {
            count: profile.variants.count,
            complete: profile.variants.complete,
            has_tradeoffs: profile.variants.has_tradeoffs,
            representative_is_dominant: profile.variants.representative_is_dominant,
        },
        representative: present(
            &profile.representative,
            available,
            set_name,
            stats,
            sort_labels,
            profile.variants.complete && profile.variants.count == 1,
        )?,
    })
}

fn present(
    generated: &GeneratedLoadout,
    available: &[EquipmentOptionDto],
    set_name: &dyn Fn(&ContentId) -> String,
    stats: &StatCatalogue,
    sort_labels: &[String],
    with_previews: bool,
) -> AppResult<GeneratedLoadoutDto> {
    let piece = |set: &ContentId, id: &PieceId, stage: &Stage| {
        available
            .iter()
            .find(|o| o.set_id == *set && o.piece_id == *id && o.stage == *stage)
    };
    let mut slots = vec![];
    let mut counts: BTreeMap<&ContentId, usize> = BTreeMap::new();
    let mut key = vec![];
    for (_, selection) in generated.loadout.slots() {
        let s = selection.ok_or("A generated loadout has an empty slot")?;
        slots.push(
            piece(&s.set_id, &s.piece_id, &s.stage)
                .ok_or("Equipment selection unavailable")?
                .clone(),
        );
        *counts.entry(&s.set_id).or_default() += 1;
        key.push(format!("{}|{}|{}", s.set_id, s.piece_id, s.stage.0));
    }
    let mut composition: Vec<SetCountDto> = counts
        .into_iter()
        .map(|(id, pieces)| SetCountDto {
            set_id: id.clone(),
            set_name: set_name(id),
            pieces,
        })
        .collect();
    composition.sort_by(|a, b| {
        b.pieces
            .cmp(&a.pieces)
            .then_with(|| a.set_name.cmp(&b.set_name))
    });
    let composition_label = composition
        .iter()
        .map(|c| c.pieces.to_string())
        .collect::<Vec<_>>()
        .join(" + ");
    let bonuses = active_bonus_dtos(&generated.result.active_bonuses, set_name, stats)?;
    let previews = if with_previews {
        piece_previews(&generated.result, set_name, &slots, stats)?
    } else {
        vec![]
    };
    let criteria = generated
        .outcomes
        .iter()
        .map(|c| {
            let kind = c.kind.as_ref();
            CriterionResultDto {
                stat_id: c.criterion.stat_id.0.clone(),
                stat_label: stat_name(&c.criterion.stat_id, stats),
                kind_id: kind.map(|k| k.id()),
                kind_label: kind.map(kind_label),
                comparator: c.criterion.comparator,
                comparator_symbol: c.criterion.comparator.symbol(),
                required: c.criterion.value,
                required_text: amount(kind, c.criterion.value, false),
                calculated: c.calculated,
                calculated_text: c.calculated.map(|v| amount(kind, v, true)),
                matched: c.matched,
                contributions: c
                    .parts
                    .iter()
                    .map(|p| {
                        let set = set_name(&p.source.set_id);
                        let what = match (&p.source.piece_id, p.source.threshold) {
                            (Some(id), _) => piece(&p.source.set_id, id, &p.source.stage)
                                .map(|o| o.name.clone())
                                .unwrap_or_else(|| id.0.clone()),
                            (None, Some(threshold)) => format!("{threshold}-piece bonus"),
                            (None, None) => "bonus".into(),
                        };
                        ContributionPartDto {
                            label: format!("{set} {what}"),
                            stage: p.source.stage.0.clone(),
                            stage_label: stage_label(&p.source.stage),
                            value: amount(kind, p.value, true),
                        }
                    })
                    .collect(),
            }
        })
        .collect();
    Ok(GeneratedLoadoutDto {
        loadout: generated.loadout.clone(),
        key: key.join(";"),
        slots,
        composition,
        composition_label,
        bonuses,
        criteria,
        sort_values: sort_value_dtos(&generated.sort_values, sort_labels),
        previews,
    })
}

#[cfg(test)]
mod ux_tests {
    use super::*;
    use crate::catalogue::{CatalogueRepository, InMemoryCatalogue, import_catalogue};
    use crate::desktop::reference_catalogue;
    use crate::equipment_build::evaluate_build;
    use serde_json::json;

    #[test]
    fn a_confirmed_single_variant_reuses_its_exact_representative_and_builder_previews() {
        let mut repo = InMemoryCatalogue::default();
        import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
        let request: GenerateRequest = serde_json::from_value(json!({
            "query": {"match_mode": "ALL", "criteria": [
                {"stat_id": "stat:attack", "comparator": "GTE", "value": 50}
            ]}
        }))
        .unwrap();
        let first = generate(&repo, &request).unwrap();
        let loadout = &first.combinations[0].profiles[0].representative.loadout;
        // A supported explicit pool with exactly one candidate for each slot.
        let pool: Vec<_> = loadout
            .slots()
            .into_iter()
            .map(|(_, selection)| selection.unwrap().clone())
            .collect();
        let snapshot = repo.snapshot().unwrap().unwrap();
        let sets = equipment_sets(&snapshot);
        let generated = generate_from_pool(&snapshot, &sets, &pool, &request).unwrap();
        let profile = &generated.combinations[0].profiles[0];
        assert_eq!(profile.variants.count, 1);
        assert!(profile.variants.complete);
        assert_eq!(profile.representative.previews.len(), 6);
        let window = variants_from_pool(
            &snapshot,
            &sets,
            &pool,
            &VariantsRequest {
                sort: vec![],
                pool: Default::default(),
                query: request.query,
                profile: profile.key.clone(),
                page: Some(1),
                limit: Some(4),
            },
        )
        .unwrap();
        assert_eq!(window.total, 1);
        assert_eq!(
            serde_json::to_value(&profile.representative).unwrap(),
            serde_json::to_value(&window.variants[0]).unwrap()
        );
        let builder = evaluate_build(&repo, &profile.representative.loadout).unwrap();
        assert_eq!(
            serde_json::to_value(&profile.representative.previews).unwrap(),
            serde_json::to_value(&builder.previews).unwrap()
        );
        assert!(
            first.combinations[0].profiles[0]
                .representative
                .previews
                .is_empty()
        );
    }
}
