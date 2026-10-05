//! Accessory Combination Generator use cases (M9) and their presentation DTOs. Which complete
//! eight-piece loadouts satisfy a query, how they group into Structural Combinations, Stage Profiles
//! and Concrete Variants, in which order and with which totals and counts is decided by
//! `engine::accessory_generator`; this module reads the catalogue, builds the candidate pool, calls
//! the solver and formats the answer. Candidate sources resolve to explicit pools in application;
//! the solver knows nothing about Collections. A variant uses the Builder's presentation of the same
//! loadout (pair and full-set status, active bonuses, contextual previews), so the two views read
//! the same engine result the same way.
pub use crate::candidate_source::resolve_accessory_pool as resolve_source;
use crate::{
    AppResult,
    accessory_build::{
        AccessoryOptionDto, ActiveAccessoryBonusDto, BonusStatusDto, build_dto, sets,
    },
    candidate_source::{
        CandidateSource, FrozenPool, ResolvedPoolDto, SourceInfoDto, all_accessory_pool,
        describe_frozen, expand_accessory,
    },
    catalogue::*,
    equipment_build::{enum_text, stat_name},
    equipment_generator::{PageCountsDto, VariantsSummaryDto},
    presentation,
    preview::{PiecePreviewDto, stage_label},
    search_session::{SearchEntry, SearchSlot, page_count},
    semantic_filter::{
        ContributionPartDto, CriterionResultDto, SemanticStatDto, amount, kind_label, stat_rows,
    },
};
use domain::*;
pub use engine::accessory_generator::{
    AccessoryGeneratorQuery, AccessoryProfileKey, ContributionSource, Relevance,
};
pub use engine::equipment_generator::GeneratorError;
use engine::{
    accessory_generator::{
        AccessoryCombination, AccessoryProfile, AccessorySolver, GeneratedLoadout, PairSet,
        StructuralRanking, accessory_generator_kinds,
    },
    accessory_pool::catalogue_pool,
    equipment_generator::MAX_CRITERIA,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Results a page holds when the request does not say, and the most it may ask for.
pub const PAGE_SIZE: usize = 20;
pub const MAX_PAGE_SIZE: usize = 50;
/// Concrete Variants per page when the request does not say.
pub const VARIANTS_PAGE_SIZE: usize = 6;

/// What the generator's form may offer and what the search covers, all read from the catalogue.
#[derive(Debug, Serialize)]
pub struct GeneratorOptionsDto {
    /// Stats a criterion can name when the criteria measure the set bonuses (Pair and Full Set).
    pub bonus_stats: Vec<SemanticStatDto>,
    /// Stats a criterion can name when the criteria measure the total accessory contribution (the
    /// pieces' own stats as well).
    pub total_stats: Vec<SemanticStatDto>,
    /// Which candidates the search covers: `CATALOGUE` (the whole catalogue) or `COLLECTION`.
    pub pool_scope: &'static str,
    /// The Candidate Source the options describe: its label, how many saved members the current
    /// catalogue can use, which cannot and why, and the sets that take part.
    pub source: SourceInfoDto,
    pub pool_identity: String,
    pub pool_size: usize,
    /// Distinct Accessory Sets with candidates.
    pub set_count: usize,
    /// Complete loadouts the pool can form, before any restriction.
    pub search_space: f64,
    pub max_criteria: usize,
    pub page_size: usize,
    pub max_page_size: usize,
    /// Concrete Variants shown per page.
    pub variants_page_size: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerateRequest {
    pub query: AccessoryGeneratorQuery,
    /// Where to continue: the `next_cursor` of the previous answer, unchanged (the canonical first
    /// loadout of the next combination in the listing order).
    #[serde(default)]
    pub cursor: Option<ManualAccessoryLoadout>,
    /// Structural Combinations wanted in this page (1 to `MAX_PAGE_SIZE`).
    #[serde(default)]
    pub limit: Option<usize>,
}
/// The Concrete Variants of one Stage Profile of a query.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantsRequest {
    pub query: AccessoryGeneratorQuery,
    /// The `key` of a Stage Profile of that query, unchanged.
    pub profile: AccessoryProfileKey,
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

/// The set of one pair.
#[derive(Debug, Serialize)]
pub struct PairSetDto {
    /// `FORCE`, `CHAKRA`, `AGILITY`, `POWER`.
    pub family: String,
    pub family_label: String,
    /// The two slots of the pair, in game order.
    pub slots: Vec<String>,
    pub set_id: ContentId,
    pub set_name: String,
}
/// A pair bonus that is really active, at the stage the engine's rule gives it.
#[derive(Debug, Serialize)]
pub struct ProfilePairDto {
    pub family: String,
    pub family_label: String,
    pub set_id: ContentId,
    pub set_name: String,
    pub stage: String,
    pub stage_label: String,
}
#[derive(Debug, Serialize)]
pub struct ProfileFullDto {
    pub set_id: ContentId,
    pub set_name: String,
    pub stage: String,
    pub stage_label: String,
}
/// One concrete loadout.
#[derive(Debug, Serialize)]
pub struct GeneratedLoadoutDto {
    /// The complete loadout, exactly one selection per slot. Copying it elsewhere (the Accessory
    /// Builder, a Saved Loadout) copies exactly this.
    pub loadout: ManualAccessoryLoadout,
    /// Stable identity of the eight selections, for lists.
    pub key: String,
    pub slots: Vec<AccessoryOptionDto>,
    /// Force, Chakra, Agility and Power, as the Accessory Builder presents them.
    pub pairs: Vec<BonusStatusDto>,
    pub full_set: BonusStatusDto,
    pub bonuses: Vec<ActiveAccessoryBonusDto>,
    /// One per criterion, in the order asked, with the calculated total and its contributions.
    pub criteria: Vec<CriterionResultDto>,
    /// The Accessory Builder's contextual preview of each of the eight pieces for THIS loadout (the
    /// same engine result and the same presentation), one per slot. Only the Concrete Variants of a
    /// variants page and representatives of confirmed single-variant profiles carry it.
    pub previews: Vec<PiecePreviewDto>,
}
/// A Stage Profile: a mechanically different result of a Structural Combination. The pair bonuses
/// (and the full-set bonus) that are really active with their stage, and the totals of the
/// criteria, are the same for all its Concrete Variants; the representative stands for it.
#[derive(Debug, Serialize)]
pub struct StageProfileDto {
    /// Stable identity of the profile, for lists.
    pub id: String,
    /// Send it back (with the same query) to list the profile's Concrete Variants.
    pub key: AccessoryProfileKey,
    pub pairs: Vec<ProfilePairDto>,
    pub full_set: Option<ProfileFullDto>,
    pub variants: VariantsSummaryDto,
    pub representative: GeneratedLoadoutDto,
}
/// A Structural Combination: only the set of each of the four pairs. Stages are not part of it;
/// they make its Stage Profiles.
#[derive(Debug, Serialize)]
pub struct CombinationDto {
    /// Stable identity of the combination, for lists.
    pub id: String,
    /// Force, Chakra, Agility and Power, in that order.
    pub sets: Vec<PairSetDto>,
    /// All four pairs belong to one set, so the full-set bonus can be active.
    pub single_set: bool,
    /// Some profile of the combination has an active full-set bonus.
    pub has_full_set: bool,
    pub profiles: Vec<StageProfileDto>,
    /// Stage Profiles found; exact when `complete`, otherwise at least this many.
    pub profile_count: usize,
    /// Concrete Variants of all the profiles; exact when `complete`, otherwise at least this many.
    pub variant_count: u64,
    pub complete: bool,
}
#[derive(Debug, Serialize)]
pub struct SearchStatsDto {
    pub pool_size: usize,
    pub search_space: f64,
    /// Distinct aggregate states the solver created (it counts states, not loadouts).
    pub states_processed: u64,
    /// Ways of extending a state by one class of physical pairs that were considered.
    pub transitions_considered: u64,
    /// Transitions cut because no completion could satisfy the query (a safe bound).
    pub states_pruned: u64,
    /// Slots without any candidate; no loadout exists while this is not empty.
    pub empty_slots: Vec<String>,
    /// Pairs the pool cannot activate (two pieces of one set with a recorded bonus); no loadout
    /// exists while this is not empty.
    pub empty_pairs: Vec<String>,
    pub elapsed_ms: u64,
}
#[derive(Debug, Serialize)]
pub struct GeneratorPageDto {
    pub combinations: Vec<CombinationDto>,
    /// Global structures found by the ranking; exact only when `order_complete`.
    pub total_combinations: usize,
    pub counts: PageCountsDto,
    /// Send it back as `cursor` to continue. Absent when every combination has been listed.
    pub next_cursor: Option<ManualAccessoryLoadout>,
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
    generator_options_for(&snapshot, &all_accessory_pool(&snapshot)?)
}
/// The options of the form for a resolved Candidate Source. Statistics and criteria keep the
/// meaning the whole catalogue gives them (the definitions are never restricted); only what
/// depends on the candidates (pool size, set count, search space, identity) is derived from it.
pub fn generator_options_for(
    snapshot: &CatalogueSnapshot,
    resolved: &ResolvedPoolDto,
) -> AppResult<GeneratorOptionsDto> {
    let definitions = sets(snapshot);
    let pool = expand_accessory(snapshot, &resolved.frozen)?;
    let mut space = 1.0;
    for slot in ACCESSORY_PAIRS.iter().flat_map(|(_, slots)| slots.iter()) {
        let candidates = pool
            .iter()
            .filter(|s| {
                definitions
                    .iter()
                    .find(|d| d.id == s.set_id)
                    .and_then(|d| d.pieces.iter().find(|p| p.id == s.piece_id))
                    .is_some_and(|p| p.slot == *slot)
            })
            .count();
        space *= candidates as f64;
    }
    let set_count = definitions
        .iter()
        .filter(|d| pool.iter().any(|s| s.set_id == d.id))
        .count();
    Ok(GeneratorOptionsDto {
        bonus_stats: stat_rows(
            accessory_generator_kinds(&definitions, ContributionSource::SetBonuses)?,
            &snapshot.stats,
        ),
        total_stats: stat_rows(
            accessory_generator_kinds(&definitions, ContributionSource::TotalAccessory)?,
            &snapshot.stats,
        ),
        pool_scope: if resolved.info.kind == "ALL" {
            "CATALOGUE"
        } else {
            "COLLECTION"
        },
        source: resolved.info.clone(),
        pool_identity: engine::stat_maximum::describe_pool(&pool).identity,
        pool_size: pool.len(),
        set_count,
        search_space: space,
        max_criteria: MAX_CRITERIA,
        page_size: PAGE_SIZE,
        max_page_size: MAX_PAGE_SIZE,
        variants_page_size: VARIANTS_PAGE_SIZE,
    })
}

/// One page of the Structural Combinations of the WHOLE catalogue that satisfy the query, in the
/// listing order of `engine::accessory_generator` (the best query vector each reaches, then a
/// canonical key), each with its Stage Profiles in their own listing order.
pub fn generate(
    repository: &impl CatalogueRepository,
    request: &GenerateRequest,
) -> AppResult<GeneratorPageDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let definitions = sets(&snapshot);
    let pool = catalogue_pool(&definitions)?;
    generate_from_pool(&snapshot, &definitions, &pool, request)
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
    let definitions = sets(snapshot);
    // The pool of the search the variants belong to, never the whole catalogue by default.
    let pool = expand_accessory(snapshot, &request.pool)?;
    variants_from_pool(snapshot, &definitions, &pool, request)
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
fn slot_label(slot: &AccessorySlot) -> String {
    presentation::label(&enum_text(slot))
}
fn family_label(family: &AttributeFamily) -> String {
    presentation::label(&enum_text(family))
}
fn stats_dto(
    stats: &engine::accessory_generator::AccessorySearchStats,
    started: std::time::Instant,
) -> SearchStatsDto {
    SearchStatsDto {
        pool_size: stats.pool_size,
        search_space: stats.search_space,
        states_processed: stats.states_processed,
        transitions_considered: stats.transitions_considered,
        states_pruned: stats.states_pruned,
        empty_slots: stats.empty_slots.iter().map(slot_label).collect(),
        empty_pairs: stats.empty_pairs.iter().map(family_label).collect(),
        elapsed_ms: started.elapsed().as_millis() as u64,
    }
}

/// The same use case over any candidate pool: presenting a page does not depend on how the pool
/// was chosen.
pub(crate) fn generate_from_pool(
    snapshot: &CatalogueSnapshot,
    definitions: &[&AccessorySetDefinition],
    pool: &[AccessorySelection],
    request: &GenerateRequest,
) -> AppResult<GeneratorPageDto> {
    let started = std::time::Instant::now();
    let limit = checked_limit(request.limit)?;
    let solver = AccessorySolver::new(&request.query, pool, definitions, &snapshot.stats)?;
    let page = solver.combinations_page(request.cursor.as_ref(), limit)?;
    let set_name = set_namer(definitions);
    let combinations = page
        .combinations
        .iter()
        .map(|c| present_combination(c, snapshot, &set_name))
        .collect::<AppResult<Vec<_>>>()?;
    let counts = PageCountsDto {
        combinations: combinations.len(),
        profiles: combinations.iter().map(|c| c.profile_count).sum(),
        variants: combinations.iter().map(|c| c.variant_count).sum(),
        complete: combinations.iter().all(|c| c.complete),
    };
    Ok(GeneratorPageDto {
        total_combinations: page.total_combinations,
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
    pub query: AccessoryGeneratorQuery,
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
    pub query: AccessoryGeneratorQuery,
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
/// The Accessory Generator's session slot: at most one search at a time.
pub type AccessorySearches = SearchSlot<AccessorySearch>;

/// What one Accessory search keeps: the ranking of the query over the whole catalogue and the owned
/// inputs a page needs to be expanded from it (the solver borrows them, so it is rebuilt for each
/// page; that costs a few milliseconds and never ranks).
pub struct AccessorySearch {
    snapshot: Arc<CatalogueSnapshot>,
    query: AccessoryGeneratorQuery,
    /// The explicit candidates the search was ranked over, frozen when it started.
    pool: Vec<AccessorySelection>,
    resolved: ResolvedPoolDto,
    ranking: StructuralRanking,
}
impl AccessorySearch {
    /// Ranks the query over the whole catalogue: the one expensive step of a search.
    pub fn build(
        snapshot: Arc<CatalogueSnapshot>,
        query: AccessoryGeneratorQuery,
    ) -> AppResult<Self> {
        let all = all_accessory_pool(&snapshot)?;
        Self::build_in(snapshot, query, all)
    }
    /// Ranks the query over the frozen pool of a resolved Candidate Source.
    pub fn build_in(
        snapshot: Arc<CatalogueSnapshot>,
        query: AccessoryGeneratorQuery,
        resolved: ResolvedPoolDto,
    ) -> AppResult<Self> {
        Self::build_with(snapshot, query, resolved, |solver| solver)
    }
    /// The same under a lowered work cap of the ranking walk, so that a partial ranking can be
    /// provoked on a small catalogue. For tests.
    pub fn build_capped(
        snapshot: Arc<CatalogueSnapshot>,
        query: AccessoryGeneratorQuery,
        states: u64,
        transitions: u64,
    ) -> AppResult<Self> {
        let all = all_accessory_pool(&snapshot)?;
        Self::build_with(snapshot, query, all, |solver| {
            solver.with_rank_caps(states, transitions)
        })
    }
    fn build_with(
        snapshot: Arc<CatalogueSnapshot>,
        query: AccessoryGeneratorQuery,
        resolved: ResolvedPoolDto,
        configure: impl for<'a> FnOnce(AccessorySolver<'a>) -> AccessorySolver<'a>,
    ) -> AppResult<Self> {
        let (ranking, pool) = {
            let definitions = sets(&snapshot);
            // The explicit pool the engine receives; the full definitions stay available to it.
            let pool = expand_accessory(&snapshot, &resolved.frozen)?;
            let solver = configure(AccessorySolver::new(
                &query,
                &pool,
                &definitions,
                &snapshot.stats,
            )?);
            (solver.rank()?, pool)
        };
        Ok(Self {
            snapshot,
            query,
            pool,
            resolved,
            ranking,
        })
    }
    /// The pool this search froze.
    pub fn pool(&self) -> &ResolvedPoolDto {
        &self.resolved
    }
    /// Structural Combinations in the ranking.
    pub fn total_combinations(&self) -> usize {
        self.ranking.len()
    }
    pub fn order_complete(&self) -> bool {
        self.ranking.is_complete()
    }
    /// Bytes the ranking keeps (the part of a session that grows with the query).
    pub fn retained_bytes(&self) -> usize {
        self.ranking.len() * StructuralRanking::bytes_per_entry()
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
        let total = self.ranking.len();
        let pages = page_count(total, limit);
        if page == 0 || (page > pages && page > 1) {
            return Err(GeneratorError::InvalidPage(format!(
                "Page {page} does not exist: the search has {pages} pages"
            ))
            .into());
        }
        let start = (page - 1) * limit;
        let definitions = sets(&self.snapshot);
        let solver =
            AccessorySolver::new(&self.query, &self.pool, &definitions, &self.snapshot.stats)?;
        let slice = solver.combinations_slice(&self.ranking, start, start + limit)?;
        let set_name = set_namer(&definitions);
        let combinations = slice
            .combinations
            .iter()
            .map(|c| present_combination(c, &self.snapshot, &set_name))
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
        stats.empty_slots = ranking.empty_slots.iter().map(slot_label).collect();
        stats.empty_pairs = ranking.empty_pairs.iter().map(family_label).collect();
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
            combinations,
            counts,
            stats,
            pool: self.resolved.clone(),
        })
    }
}
/// Identifies the query, the frozen pool and the catalogue a session answers: another pool is
/// another search.
fn search_key(
    snapshot: &CatalogueSnapshot,
    query: &AccessoryGeneratorQuery,
    pool: &FrozenPool,
) -> AppResult<String> {
    Ok(format!(
        "{}@{}#{}|{}|{}",
        snapshot.info.id,
        snapshot.info.version,
        snapshot.contents.len(),
        serde_json::to_string(query)?,
        serde_json::to_string(&pool.canonical())?
    ))
}
/// Generate: ranks the query once over the pool the Candidate Source resolved to (`pool`, see
/// `resolve_source`), keeps the ranking as the Generator's session (replacing the previous one) and
/// answers with its first page. The pool is frozen with the session.
pub fn start_search(
    slot: &AccessorySearches,
    snapshot: &Arc<CatalogueSnapshot>,
    pool: ResolvedPoolDto,
    request: &SearchRequest,
) -> AppResult<SearchPageDto> {
    let started = std::time::Instant::now();
    let limit = checked_limit(request.limit)?;
    let key = search_key(snapshot, &request.query, &pool.frozen)?;
    let entry = slot.start(key, || {
        AccessorySearch::build_in(snapshot.clone(), request.query.clone(), pool)
    })?;
    entry.value.page(&entry.id, 1, limit, true, started)
}
/// Next, Previous or any page of a search: expands it from the session without ranking again. If
/// the session no longer exists, the ranking is rebuilt for the query the request carries.
pub fn search_page(
    slot: &AccessorySearches,
    snapshot: &Arc<CatalogueSnapshot>,
    request: &SearchPageRequest,
) -> AppResult<SearchPageDto> {
    let started = std::time::Instant::now();
    let limit = checked_limit(request.limit)?;
    let key = search_key(snapshot, &request.query, &request.pool)?;
    let entry: Arc<SearchEntry<AccessorySearch>> =
        slot.find_or_rebuild(&request.session, &key, || {
            // Rebuilt from the pool the request carries (the one the search froze), never from a
            // Collection as it is now.
            let pool = describe_frozen(snapshot, &request.pool, CollectionDomain::Accessory)?;
            AccessorySearch::build_in(snapshot.clone(), request.query.clone(), pool)
        })?;
    entry
        .value
        .page(&entry.id, request.page, limit, false, started)
}

pub(crate) fn variants_from_pool(
    snapshot: &CatalogueSnapshot,
    definitions: &[&AccessorySetDefinition],
    pool: &[AccessorySelection],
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
    let solver = AccessorySolver::new(&request.query, pool, definitions, &snapshot.stats)?;
    let window = solver.variants_window(&request.profile, offset, limit)?;
    let set_name = set_namer(definitions);
    let variants = window
        .solutions
        .iter()
        .map(|g| present(g, snapshot, &set_name, true))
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
fn set_namer<'a>(
    definitions: &'a [&'a AccessorySetDefinition],
) -> impl Fn(&ContentId) -> String + 'a {
    move |id| {
        definitions
            .iter()
            .find(|d| d.id == *id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| id.0.clone())
    }
}
fn pair_set_dto(pair: &PairSet, name: &dyn Fn(&ContentId) -> String) -> PairSetDto {
    let slots = ACCESSORY_PAIRS
        .iter()
        .find(|(family, _)| *family == pair.family)
        .map(|(_, slots)| slots.iter().map(slot_label).collect())
        .unwrap_or_default();
    PairSetDto {
        family: enum_text(&pair.family),
        family_label: family_label(&pair.family),
        slots,
        set_id: pair.set_id.clone(),
        set_name: name(&pair.set_id),
    }
}
fn present_combination(
    combination: &AccessoryCombination,
    snapshot: &CatalogueSnapshot,
    name: &dyn Fn(&ContentId) -> String,
) -> AppResult<CombinationDto> {
    let sets: Vec<PairSetDto> = combination
        .sets
        .iter()
        .map(|s| pair_set_dto(s, name))
        .collect();
    let profiles = combination
        .profiles
        .iter()
        .map(|p| present_profile(p, snapshot, name))
        .collect::<AppResult<Vec<_>>>()?;
    Ok(CombinationDto {
        id: serde_json::to_string(&combination.sets)?,
        single_set: combination
            .sets
            .iter()
            .all(|s| s.set_id == combination.sets[0].set_id),
        has_full_set: profiles.iter().any(|p| p.full_set.is_some()),
        sets,
        profile_count: profiles.len(),
        profiles,
        variant_count: combination.variant_count,
        complete: combination.complete,
    })
}
fn present_profile(
    profile: &AccessoryProfile,
    snapshot: &CatalogueSnapshot,
    name: &dyn Fn(&ContentId) -> String,
) -> AppResult<StageProfileDto> {
    Ok(StageProfileDto {
        id: serde_json::to_string(&profile.key)?,
        key: profile.key.clone(),
        pairs: profile
            .key
            .pairs
            .iter()
            .map(|p| ProfilePairDto {
                family: enum_text(&p.family),
                family_label: family_label(&p.family),
                set_id: p.set_id.clone(),
                set_name: name(&p.set_id),
                stage: p.stage.clone(),
                stage_label: stage_label(&Stage(p.stage.clone())),
            })
            .collect(),
        full_set: profile.key.full_set.as_ref().map(|f| ProfileFullDto {
            set_id: f.set_id.clone(),
            set_name: name(&f.set_id),
            stage: f.stage.clone(),
            stage_label: stage_label(&Stage(f.stage.clone())),
        }),
        variants: VariantsSummaryDto {
            count: profile.variants.count,
            complete: profile.variants.complete,
            has_tradeoffs: profile.variants.has_tradeoffs,
            representative_is_dominant: profile.variants.representative_is_dominant,
        },
        representative: present(
            &profile.representative,
            snapshot,
            name,
            profile.variants.complete && profile.variants.count == 1,
        )?,
    })
}

fn present(
    generated: &GeneratedLoadout,
    snapshot: &CatalogueSnapshot,
    set_name: &dyn Fn(&ContentId) -> String,
    with_previews: bool,
) -> AppResult<GeneratedLoadoutDto> {
    // The Accessory Builder's own presentation of this exact loadout.
    let build = build_dto(snapshot, &generated.loadout, generated.result.clone())?;
    let slots = build.equipped.clone();
    let key = generated
        .loadout
        .slots()
        .iter()
        .map(|(_, s)| {
            s.map(|s| format!("{}|{}|{}", s.set_id, s.piece_id, s.stage.0))
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(";");
    let stats = &snapshot.stats;
    let piece_name = |piece: &PieceId| {
        slots
            .iter()
            .find(|o| &o.piece_id == piece)
            .map(|o| o.name.clone())
            .unwrap_or_else(|| piece.0.clone())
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
                        let what = match (&p.source.piece_id, p.source.pair, p.source.threshold) {
                            (Some(id), _, _) => piece_name(id),
                            (None, Some(family), _) => format!("{} pair", family_label(&family)),
                            (None, None, Some(threshold)) => format!("{threshold}-piece bonus"),
                            (None, None, None) => "bonus".into(),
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
        key,
        slots,
        pairs: build.pairs,
        full_set: build.full_set,
        bonuses: build.active_bonuses,
        criteria,
        previews: if with_previews {
            build.previews
        } else {
            vec![]
        },
    })
}
