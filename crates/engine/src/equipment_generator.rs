//! Equipment Combination Generator (M8): an exact constraint solver. It answers "which complete
//! six-piece Equipment loadouts satisfy these static criteria?", never "which is best": there is no
//! score, weight, ranking or heuristic, and nothing valid is ever discarded.
//!
//! `criteria + candidate pool -> solver -> loadouts`. The pool is an explicit input (a list of
//! `EquipmentSelection`); the solver never reads a catalogue or a repository and does not know how
//! the pool was obtained (see `equipment_pool` for one producer).
//!
//! Rules are not re-implemented. A loadout's contributions are exactly the manual builder's:
//! piece stats (`piece_stats`), the bonuses of each set chosen by `select_set_bonuses` (the very
//! function `evaluate_equipment_build_for` calls) and each bonus's static effects through
//! `grant_effects` in the standalone/unbound context. The fast path only *pre-computes* those
//! primitives once per candidate and per bonus and then adds numbers, and every loadout it accepts
//! is re-evaluated by `evaluate_equipment_build_for` before it is returned: the canonical
//! evaluator stays the oracle.
//!
//! The search is a depth-first walk over the six slots (weapon, armor, headband, cloak, boots,
//! belt) whose candidates are sorted by `(set, piece, stage)`. That order is the canonical,
//! deterministic result order and the cursor is simply the next full loadout in it, so continuing
//! never repeats or skips a result. Pruning is only ever a safe bound (see `feasible`).
//!
//! Results have three levels. A **Structural Combination** is only which sets take part and how
//! many pieces each gives (`Iron Will ×2 + Izanami ×2 + Yin-Yang ×2`); BASE/R1/R2 are not part of
//! it. Inside it, a **Stage Profile** is a mechanically different result that stages produce: the
//! bonuses that are really active at their effective stage (`select_set_bonuses`) and what the
//! query's criteria add up to. Below that, every **Concrete Variant** is an exact loadout (piece
//! and stage per slot). Profiles and counts come from one numeric scan of a combination; variants
//! are listed on demand by `variants_window`. Nothing is scored and nothing is dropped as dominated.
//!
//! **Listing order.** Every level is listed in the order the query asks for, and each level may only
//! use what belongs to it (none of it is a score, a weight or a verdict):
//!
//! ```text
//! Structural Combination   best reachable query vector -> canonical structural key
//! Stage Profile            query vector -> effective-stage progression -> canonical profile key
//! Concrete Variant         query vector -> piece-stage progression -> canonical variant key
//! ```
//!
//! The *query vector* holds one entry per criterion in the order they were defined: a `>=`/`>`
//! criterion prefers the larger total, `<=`/`<` the smaller, `=` states no preference, and a
//! criterion nothing contributed to comes last. Vectors compare lexicographically. A combination's
//! vector is the best one any of its satisfying loadouts (hence any of its profiles) reaches; when
//! two combinations reach the same best vector they really are tied for the query, so the only
//! tie-break is their canonical key (set ids and piece counts): stages and reincarnations are not
//! part of a combination and never order it.
use super::equipment_build::{
    BuildContribution, BuildSource, EQUIPMENT_THRESHOLDS, EquipmentBuildResult, SelectionIssue,
    Wearer, available_stages, check_equipment_selection, equipment_stage_rank,
    evaluate_equipment_build_for, grant_effects, select_set_bonuses, unbound_wearer,
};
use super::semantic_filter::{
    Comparator, ContributionKind, ContributionPart, Criterion, CriterionOutcome, Kinds, MatchMode,
    aggregable, collect_entry_kinds, equipment_contribution_kinds, resolve_kind, validate,
};
use super::*;
use serde::Deserialize;
use std::collections::HashMap;

/// Criteria a query may combine (they index a `u32` mask).
pub const MAX_CRITERIA: usize = 12;
const DEPTH: usize = 6;
const SLOTS: [EquipmentSlot; DEPTH] = [
    EquipmentSlot::Weapon,
    EquipmentSlot::Armor,
    EquipmentSlot::Headband,
    EquipmentSlot::Cloak,
    EquipmentSlot::Boots,
    EquipmentSlot::Belt,
];

/// The static criteria a loadout must satisfy, combined with ALL or ANY (`semantic_filter`'s own
/// vocabulary). Each criterion is checked against the WHOLE loadout's aggregate for its stat and
/// contribution type, never against one piece or one set.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeneratorQuery {
    pub match_mode: MatchMode,
    pub criteria: Vec<Criterion>,
    /// Composition signatures to keep (`[2, 2, 2]`, `[4, 2]`, `[6]`...: pieces per set, largest
    /// first). Empty means every composition. It is part of the search, so pages and cursors only
    /// ever hold loadouts of these compositions.
    #[serde(default)]
    pub compositions: Vec<Vec<usize>>,
}

/// Why a request cannot be answered. Each variant has a stable code for the transport layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeneratorError {
    InvalidCriteria(String),
    /// A pool entry the shared selection check refuses (`index` is its position in the input).
    InvalidPool {
        index: usize,
        issue: SelectionIssue,
    },
    InvalidCursor(String),
    InvalidLimit(String),
    /// A page number that cannot exist (pages start at 1).
    InvalidPage(String),
    /// A Stage Profile key that does not describe a profile of this pool and query.
    InvalidProfile(String),
    /// A catalogue rule failed (malformed progression, unsupported threshold...).
    Evaluation(String),
}
impl GeneratorError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidCriteria(_) => "INVALID_CRITERIA",
            Self::InvalidPool { .. } => "INVALID_POOL",
            Self::InvalidCursor(_) => "INVALID_CURSOR",
            Self::InvalidLimit(_) => "INVALID_LIMIT",
            Self::InvalidPage(_) => "INVALID_PAGE",
            Self::InvalidProfile(_) => "INVALID_PROFILE",
            Self::Evaluation(_) => "EVALUATION_FAILED",
        }
    }
}
impl std::fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCriteria(m)
            | Self::InvalidCursor(m)
            | Self::InvalidLimit(m)
            | Self::InvalidPage(m)
            | Self::InvalidProfile(m)
            | Self::Evaluation(m) => m.fmt(f),
            Self::InvalidPool { index, issue } => {
                write!(f, "Candidate {index} is not a valid selection: {issue:?}")
            }
        }
    }
}
impl std::error::Error for GeneratorError {}
impl From<EvaluationError> for GeneratorError {
    fn from(error: EvaluationError) -> Self {
        Self::Evaluation(error.0)
    }
}
type Solved<T> = std::result::Result<T, GeneratorError>;

/// A loadout that satisfies the query, evaluated by the canonical evaluator.
#[derive(Debug, Clone, Serialize)]
pub struct GeneratedLoadout {
    /// Exactly one selection per slot; also the loadout's canonical key.
    pub loadout: ManualEquipmentLoadout,
    /// `evaluate_equipment_build_for` on this loadout (standalone, unbound).
    pub result: EquipmentBuildResult,
    /// One per criterion, in query order, computed from `result.ledger`.
    pub outcomes: Vec<CriterionOutcome>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SearchStats {
    /// Distinct valid candidates the solver received.
    pub pool_size: usize,
    /// Product of the candidates per slot: how many loadouts exist before any pruning.
    pub search_space: f64,
    /// Candidate placements made by this call (the unit of the step budget).
    pub steps: u64,
    /// Complete loadouts reached and scored by the fast path.
    pub evaluated: u64,
    /// Partial loadouts abandoned because no completion could satisfy the query.
    pub pruned: u64,
    /// Fast-path matches the canonical evaluator did not confirm. Always zero unless the two
    /// disagree on a floating-point tolerance boundary; such a loadout is never returned.
    pub oracle_rejections: u64,
    /// Slots without any candidate: no complete loadout exists while this is not empty.
    pub empty_slots: Vec<EquipmentSlot>,
}

/// One page of results in canonical order.
#[derive(Debug, Clone, Serialize)]
pub struct GeneratorPage {
    pub solutions: Vec<GeneratedLoadout>,
    /// Where to continue (inclusive): the first loadout this call did not settle. `None` means
    /// the whole space has been examined and nothing else exists.
    pub next_cursor: Option<ManualEquipmentLoadout>,
    /// The call stopped on its step budget, not because the page was full: the page may hold
    /// fewer than `limit` results (even none) while more may exist. Continue with `next_cursor`.
    pub budget_exhausted: bool,
    pub stats: SearchStats,
}
impl GeneratorPage {
    /// A page that ended because it was full never lies: `next_cursor` is an actual further
    /// result. After a budget stop it only marks where the search resumes.
    pub fn has_more(&self) -> bool {
        self.next_cursor.is_some()
    }
}

/// The listing order of the Concrete Variants of a Stage Profile (ascending: the smallest is
/// listed first). It is a query-priority order, not a score: nothing is weighted or summed.
///
/// 1. `criteria`: the query's criteria in the order they were defined. A criterion with a `>=` or
///    `>` comparator lists larger totals first, `<=` or `<` smaller totals first, `=` states no
///    preference; a criterion nothing contributed to lists last. Stats the query did not ask for
///    never take part.
/// 2. `stages`: stage advancement, used only after every criterion ties. The domain's rank of each
///    of the six pieces' stages (`equipment_stage_rank`: BASE 0, R1 1, R2 2...) sorted from the
///    most advanced piece down, compared lexicographically: the variant whose most advanced piece
///    is more advanced lists first, then the one whose second most advanced is, and so on, which is
///    the same as "more pieces at higher stages first". Each entry holds `u8::MAX - rank`, so the
///    derived ascending order is this order.
///
/// A third, final tie-break is the canonical key of the six selections (slots, set ids, piece ids,
/// stage ranks), which every listing adds so the same query always lists the same sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VariantOrder {
    pub criteria: [i64; MAX_CRITERIA],
    pub stages: [u8; DEPTH],
}
/// Where a stage sits in the progression, for ordering only: the domain's rank
/// (`equipment_stage_rank`: BASE 0, R1 1, R2 2...) plus one, so `BASE` is 1, `R1` 2, `R2` 3... A
/// label outside the BASE/Rn family (`UNSPECIFIED`) has no place in the progression: it is 0, never
/// equal to BASE, and lists after every ranked stage. Levels are only ever compared one by one
/// (lexicographically) and never added, so one `R2` is not declared equal to two `R1`.
pub fn progression_level(stage: &Stage) -> u8 {
    match equipment_stage_rank(stage) {
        Ok(rank) => rank.min(253) as u8 + 1,
        Err(_) => 0,
    }
}
/// The listing order of the Stage Profiles of ONE Structural Combination (ascending: the smallest is
/// listed first). Not a score: nothing is weighted or summed.
///
/// 1. `criteria`: the query vector of the profile (see the module docs), from its totals.
/// 2. `progression`: effective-stage progression, used only after every criterion ties. The levels
///    (`progression_level`) of the profile's active bonuses at the stage the engine's rule gives
///    them, sorted from the most advanced down and compared lexicographically (each entry holds
///    `u8::MAX - level`). That is the same as "how many bonuses at the highest stage, then how many
///    at the next, ...": inside one combination every profile has the same bonus slots.
/// 3. `canonical`: the active bonuses by (set id order, threshold, level) and, last, the raw
///    totals: a fixed key so the same query always lists the same sequence.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ProfileOrder {
    criteria: [i64; MAX_CRITERIA],
    progression: [u8; MAX_ACTIVE],
    canonical: [(u16, u8, u8); MAX_ACTIVE],
    totals: [i64; MAX_CRITERIA],
}
/// The listing order of the Structural Combinations of a query (ascending): the best query vector
/// any of its loadouts reaches, then the canonical structural key. Nothing else takes part: not
/// stages, not reincarnated pieces, not the number of profiles or variants.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CombinationOrder {
    criteria: [i64; MAX_CRITERIA],
    structure: SKey,
}
/// A window of the Concrete Variants of one Stage Profile in their listing order.
#[derive(Debug, Clone, Serialize)]
pub struct VariantsWindow {
    /// Variants of the profile; exact when `complete`, otherwise at least this many.
    pub total: u64,
    /// The scan of the profile did not reach its step cap.
    pub complete: bool,
    /// Position (zero based) of the first variant asked for.
    pub offset: usize,
    /// At most `limit` variants from `offset`, in listing order; fewer (or none) past the end.
    pub solutions: Vec<GeneratedLoadout>,
    pub stats: SearchStats,
}
/// How many pieces of one set a structural combination uses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CombinationSet {
    pub set_id: ContentId,
    pub pieces: usize,
}
/// A set bonus that is really active, at the stage the engine's rule gives it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProfileBonus {
    pub set_id: ContentId,
    pub threshold: usize,
    pub stage: String,
}
/// What makes two loadouts the same Stage Profile for THIS query. The sets and the pieces of each
/// are the Structural Combination the profile belongs to (by set id, so the order in which sets
/// were discovered never matters). Then come the set bonuses that are really active at the stage
/// the engine's rule gives them (`select_set_bonuses`: the N-th highest piece stage), and what
/// each criterion adds up to (fixed point, six decimals; `None` when nothing contributed), which
/// includes the piece stats and every bonus the criterion reads. Which slot holds which set, and
/// any piece stage that changes neither a bonus nor a criterion total, is deliberately not part of
/// it: those are Concrete Variants.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StageProfileKey {
    /// The structural combination, by set id.
    pub sets: Vec<CombinationSet>,
    /// By set id, then threshold.
    pub bonuses: Vec<ProfileBonus>,
    /// One per criterion, in query order; `None` when nothing contributed to it.
    pub totals: Vec<Option<i64>>,
}
impl StageProfileKey {
    /// The structural signature: pieces per set, largest first (`[2, 2, 2]`, `[4, 1, 1]`...).
    pub fn signature(&self) -> Vec<usize> {
        let mut signature: Vec<usize> = self.sets.iter().map(|s| s.pieces).collect();
        signature.sort_by(|a, b| b.cmp(a));
        signature
    }
}
/// Every way the six slots can be divided between at most `max_sets` sets, largest parts first:
/// `[6]`, `[5, 1]`, `[4, 2]`, `[4, 1, 1]`, `[3, 3]`... Derived, never a fixed list.
pub fn possible_compositions(max_sets: usize) -> Vec<Vec<usize>> {
    fn split(rest: usize, largest: usize, parts: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if rest == 0 {
            out.push(parts.clone());
            return;
        }
        for part in (1..=rest.min(largest)).rev() {
            parts.push(part);
            split(rest - part, part, parts, out);
            parts.pop();
        }
    }
    let mut all = vec![];
    split(DEPTH, DEPTH, &mut vec![], &mut all);
    all.retain(|c| c.len() <= max_sets);
    all
}
/// What is known about the concrete variants of a Stage Profile.
#[derive(Debug, Clone, Serialize)]
pub struct VariantsSummary {
    /// Variants found; exact when `complete`, otherwise at least this many.
    pub count: u64,
    /// Every variant of the combination was examined (the scan did not reach its step cap).
    pub complete: bool,
    /// Variants differ in a way that no single one is at least as good in every static
    /// contribution: there is no dominant one and nothing is ranked.
    pub has_tradeoffs: bool,
    /// The representative is a variant that is at least as good as every other in every static
    /// contribution; otherwise it is simply the first in canonical order.
    pub representative_is_dominant: bool,
}
/// A Stage Profile of a Structural Combination and the concrete loadout that stands for it. The
/// other variants are kept and listed by `EquipmentSolver::variants_window`.
#[derive(Debug, Clone, Serialize)]
pub struct GeneratedProfile {
    pub key: StageProfileKey,
    pub representative: GeneratedLoadout,
    pub variants: VariantsSummary,
}
/// A Structural Combination that satisfies the query: which sets take part and how many pieces
/// each gives, and nothing else. Its Stage Profiles are the mechanically different results that
/// stages and reincarnations produce inside it; each profile stands for its Concrete Variants.
#[derive(Debug, Clone, Serialize)]
pub struct GeneratedCombination {
    /// By set id.
    pub sets: Vec<CombinationSet>,
    /// In the profile listing order (query vector, effective-stage progression, canonical key).
    /// Nothing is dropped as dominated.
    pub profiles: Vec<GeneratedProfile>,
    /// Every profile and variant was examined; otherwise counts and profiles are "at least".
    pub complete: bool,
    /// Concrete variants of all the profiles (exact when `complete`).
    pub variant_count: u64,
}
/// One page of Structural Combinations in their listing order (the best query vector each reaches,
/// then the canonical structural key).
#[derive(Debug, Clone, Serialize)]
pub struct CombinationPage {
    pub combinations: Vec<GeneratedCombination>,
    /// Where to continue (inclusive): the canonical first loadout of the next combination in the
    /// listing order. `None` means every combination has been listed.
    pub next_cursor: Option<ManualEquipmentLoadout>,
    /// The ranking walk examined every loadout of the query, so the order covers every combination.
    /// Otherwise it reached its cap: the combinations listed are the ones found and are ordered
    /// among themselves, and others may exist.
    pub order_complete: bool,
    pub stats: SearchStats,
}
impl CombinationPage {
    pub fn has_more(&self) -> bool {
        self.next_cursor.is_some()
    }
}
/// Placements one combination may be scanned for (its profiles, their variant counts and each
/// profile's dominant variant). The whole catalogue today needs fewer than half this for any
/// combination; reaching it makes the counts "at least" and says so.
const COMBINATION_SCAN_STEP_CAP: u64 = 1_000_000;
/// Placements the ranking walk may make: one pass over every loadout of the query that finds the
/// Structural Combinations and the best query vector each reaches, so they can be listed in order.
/// The whole catalogue needs a few hundred thousand; reaching the cap makes the order cover only the
/// combinations found so far and says so (`order_complete`).
const COMBINATION_RANK_STEP_CAP: u64 = 20_000_000;
/// Active bonuses a loadout can carry: at most one per threshold per set, and the thresholds need
/// 2, 4 and 6 pieces out of six slots, so three; the array is larger to stay a plain bound.
const MAX_ACTIVE: usize = 6;

struct Resolved {
    criterion: Criterion,
    /// The canonical stat id contributions carry.
    stat: StatId,
    /// `None`: the content has no such static contribution, so the criterion never matches.
    kind: Option<ContributionKind>,
}
/// Contributions of one candidate or one bonus to each criterion, and which criteria received any
/// contribution at all (a criterion nobody contributes to never matches).
struct Tally {
    values: Vec<f64>,
    mask: u32,
    /// Every aggregable (stat, kind) of the definitions, for telling variants apart.
    full: Vec<f64>,
}
type FullIndex = BTreeMap<(StatId, ContributionKind), usize>;
/// The per-criterion sums of aggregable entries of the criterion's stat and contribution type: the
/// Static Summary grouping rule, read over bare entries.
fn tally<'e>(
    criteria: &[Resolved],
    index: &FullIndex,
    entries: impl Iterator<Item = &'e LedgerEntry>,
) -> Tally {
    let mut t = Tally {
        values: vec![0.0; criteria.len()],
        mask: 0,
        full: vec![0.0; index.len()],
    };
    for e in entries.filter(|e| aggregable(e)) {
        let kind = ContributionKind::of(e);
        if let Some(i) = index.get(&(e.stat_id.clone(), kind.clone())) {
            t.full[*i] += e.value;
        }
        for (i, c) in criteria.iter().enumerate() {
            if c.stat == e.stat_id && c.kind.as_ref() == Some(&kind) {
                t.values[i] += e.value;
                t.mask |= 1 << i;
            }
        }
    }
    t
}

struct Candidate {
    selection: EquipmentSelection,
    /// Index into `sets`.
    set: usize,
    /// Position of its stage in the set's progression order.
    stage: usize,
    /// The domain's rank of its stage (`equipment_stage_rank`: BASE 0, R1 1, R2 2...), the unit of
    /// the stage-advancement tie-break of the variants listing.
    rank: u8,
    tally: Tally,
}
struct BonusData<'a> {
    bonus: &'a SetBonus,
    /// Where the bonus's stage sits in the progression (`progression_level`).
    level: u8,
    /// Index into `EQUIPMENT_THRESHOLDS`, if the threshold is one the builder supports.
    threshold: Option<usize>,
    tally: Tally,
}
struct SetData<'a> {
    definition: &'a EquipmentSetDefinition,
    /// Every bonus of the set at every stage, in the order `select_set_bonuses` iterates them.
    bonuses: Vec<BonusData<'a>>,
}
/// Bonuses one criterion can still gain from a set, per threshold: `up` is the best a threshold can
/// add (0 when it stays inactive) and `down` the worst.
struct SetBound {
    set: usize,
    up: [f64; 3],
    down: [f64; 3],
}

/// The solver, prepared for one query over one candidate pool.
pub struct EquipmentSolver<'a> {
    definitions: &'a [&'a EquipmentSetDefinition],
    stats: &'a StatCatalogue,
    mode: MatchMode,
    criteria: Vec<Resolved>,
    /// Normalized composition signatures to keep; empty means all.
    compositions: Vec<Vec<usize>>,
    sets: Vec<SetData<'a>>,
    /// Candidates per slot in canonical order.
    slots: [Vec<Candidate>; DEPTH],
    pool_size: usize,
    /// `suffix_max[d * n + c]`: the most slots `d..` can add to criterion `c` through piece stats.
    suffix_max: Vec<f64>,
    suffix_min: Vec<f64>,
    /// Per criterion, the sets whose bonuses can move it.
    set_bounds: Vec<Vec<SetBound>>,
    /// Placements one combination may be scanned for.
    scan_cap: u64,
    /// Placements the ranking walk of the combinations may make.
    rank_cap: u64,
}

/// Every stat and contribution type a loadout can carry: piece stats and set bonuses of every
/// definition, at every stage. It depends on the definitions alone, never on the pool, so a
/// criterion means the same thing whichever candidates are searched.
pub fn generator_contribution_kinds(
    definitions: &[&EquipmentSetDefinition],
) -> std::result::Result<Kinds, EvaluationError> {
    let mut kinds = equipment_contribution_kinds(definitions)?;
    let owner = unbound_wearer("equipment");
    for d in definitions {
        for stage in available_stages(d)? {
            for piece in &d.pieces {
                if let Some(values) = d.piece_stats_at(&piece.id, &stage) {
                    let mut out = EvaluationResult::default();
                    piece_stats(&d.id, &owner, &piece.id, values, &mut out);
                    collect_entry_kinds(&mut kinds, out.ledger.iter());
                }
            }
        }
    }
    Ok(kinds)
}

fn slack(a: f64, b: f64) -> f64 {
    1e-7 * (1.0 + a.abs() + b.abs())
}

impl<'a> EquipmentSolver<'a> {
    /// Prepares a search. Every pool entry must be reproducible by the definitions
    /// (`check_equipment_selection`); duplicates are ignored.
    pub fn new(
        query: &GeneratorQuery,
        pool: &[EquipmentSelection],
        definitions: &'a [&'a EquipmentSetDefinition],
        stats: &'a StatCatalogue,
    ) -> Solved<Self> {
        validate(&query.criteria).map_err(|e| GeneratorError::InvalidCriteria(e.0))?;
        if query.criteria.len() > MAX_CRITERIA {
            return Err(GeneratorError::InvalidCriteria(format!(
                "A search takes at most {MAX_CRITERIA} criteria"
            )));
        }
        let mut compositions: Vec<Vec<usize>> = vec![];
        for composition in &query.compositions {
            let mut signature = composition.clone();
            signature.sort_by(|a, b| b.cmp(a));
            if signature.is_empty()
                || signature.contains(&0)
                || signature.iter().sum::<usize>() != DEPTH
            {
                return Err(GeneratorError::InvalidCriteria(format!(
                    "A composition divides the {DEPTH} slots between sets: {composition:?}"
                )));
            }
            if !compositions.contains(&signature) {
                compositions.push(signature);
            }
        }
        let kinds = generator_contribution_kinds(definitions)?;
        let mut full_index = FullIndex::new();
        for (stat, list) in &kinds {
            for kind in list {
                let next = full_index.len();
                full_index.insert((stat.clone(), kind.clone()), next);
            }
        }
        let criteria = query
            .criteria
            .iter()
            .map(|c| {
                Ok(Resolved {
                    kind: resolve_kind(&kinds, c, stats)
                        .map_err(|e| GeneratorError::InvalidCriteria(e.0))?,
                    stat: StatId(canonical_stat_id(&c.stat_id.0).to_string()),
                    criterion: c.clone(),
                })
            })
            .collect::<Solved<Vec<_>>>()?;

        // Validity is the shared check's; sorting and de-duplicating give the canonical order.
        let mut unique: BTreeMap<(ContentId, PieceId, u32), (EquipmentSlot, EquipmentSelection)> =
            BTreeMap::new();
        for (index, selection) in pool.iter().enumerate() {
            let piece = definitions
                .iter()
                .copied()
                .find(|d| d.id == selection.set_id)
                .ok_or(GeneratorError::InvalidPool {
                    index,
                    issue: SelectionIssue::UnknownSet,
                })?
                .pieces
                .iter()
                .find(|p| p.id == selection.piece_id)
                .ok_or(GeneratorError::InvalidPool {
                    index,
                    issue: SelectionIssue::UnknownPiece,
                })?;
            check_equipment_selection(piece.slot, selection, definitions)
                .map_err(|issue| GeneratorError::InvalidPool { index, issue })?;
            unique
                .entry((
                    selection.set_id.clone(),
                    selection.piece_id.clone(),
                    equipment_stage_rank(&selection.stage)?,
                ))
                .or_insert((piece.slot, selection.clone()));
        }

        let owner = unbound_wearer("equipment");
        let mut set_ids: Vec<&ContentId> = unique.keys().map(|k| &k.0).collect();
        set_ids.dedup();
        let mut sets = vec![];
        for id in &set_ids {
            let definition = definitions
                .iter()
                .copied()
                .find(|d| d.id == **id)
                .ok_or_else(|| GeneratorError::Evaluation(format!("Unknown equipment set {id}")))?;
            let mut bonuses = vec![];
            for bonus in definition
                .set_bonuses
                .iter()
                .chain(definition.variants.iter().flat_map(|v| &v.set_bonuses))
            {
                let mut out = EvaluationResult::default();
                let (mut ledger, mut granted) = (vec![], vec![]);
                let source = BuildSource {
                    set_id: definition.id.clone(),
                    stage: bonus.stage.clone(),
                    piece_id: None,
                    threshold: Some(bonus.required_pieces),
                    pair: None,
                };
                grant_effects(
                    &definition.id,
                    Wearer::unbound(&owner),
                    &bonus.effects,
                    &source,
                    &mut out,
                    &mut ledger,
                    &mut granted,
                );
                bonuses.push(BonusData {
                    bonus,
                    level: progression_level(&bonus.stage),
                    threshold: EQUIPMENT_THRESHOLDS
                        .iter()
                        .position(|t| *t == bonus.required_pieces),
                    tally: tally(&criteria, &full_index, ledger.iter().map(|c| &c.entry)),
                });
            }
            sets.push(SetData {
                definition,
                bonuses,
            });
        }

        let mut slots: [Vec<Candidate>; DEPTH] = std::array::from_fn(|_| vec![]);
        for ((set_id, piece_id, _), (slot, selection)) in &unique {
            let set = set_ids.iter().position(|id| *id == set_id).unwrap();
            let definition = sets[set].definition;
            let values = definition
                .piece_stats_at(piece_id, &selection.stage)
                .ok_or_else(|| GeneratorError::Evaluation("Piece stats unavailable".into()))?;
            let mut out = EvaluationResult::default();
            piece_stats(&definition.id, &owner, piece_id, values, &mut out);
            let stage = available_stages(definition)?
                .iter()
                .position(|s| *s == selection.stage)
                .ok_or_else(|| GeneratorError::Evaluation("Stage unavailable".into()))?;
            let depth = SLOTS.iter().position(|s| s == slot).unwrap();
            slots[depth].push(Candidate {
                selection: selection.clone(),
                set,
                stage,
                rank: equipment_stage_rank(&selection.stage)?.min(u32::from(u8::MAX)) as u8,
                tally: tally(&criteria, &full_index, out.ledger.iter()),
            });
        }

        // Safe bounds: the extremes any completion can reach, piece stats and set bonuses apart.
        let n = criteria.len();
        let mut suffix_max = vec![0.0; (DEPTH + 1) * n];
        let mut suffix_min = vec![0.0; (DEPTH + 1) * n];
        for depth in (0..DEPTH).rev() {
            for c in 0..n {
                let (hi, lo) = slots[depth].iter().fold((None, None), |(hi, lo), cand| {
                    let v = cand.tally.values[c];
                    (
                        Some(hi.map_or(v, |h: f64| h.max(v))),
                        Some(lo.map_or(v, |l: f64| l.min(v))),
                    )
                });
                suffix_max[depth * n + c] = suffix_max[(depth + 1) * n + c] + hi.unwrap_or(0.0);
                suffix_min[depth * n + c] = suffix_min[(depth + 1) * n + c] + lo.unwrap_or(0.0);
            }
        }
        let set_bounds = (0..n)
            .map(|c| {
                sets.iter()
                    .enumerate()
                    .filter_map(|(set, data)| {
                        let (mut up, mut down) = ([0.0f64; 3], [0.0f64; 3]);
                        for b in &data.bonuses {
                            if let Some(t) = b.threshold {
                                up[t] = up[t].max(b.tally.values[c]);
                                down[t] = down[t].min(b.tally.values[c]);
                            }
                        }
                        (up != [0.0; 3] || down != [0.0; 3]).then_some(SetBound { set, up, down })
                    })
                    .collect()
            })
            .collect();

        Ok(Self {
            definitions,
            stats,
            mode: query.match_mode,
            criteria,
            compositions,
            sets,
            pool_size: unique.len(),
            slots,
            suffix_max,
            suffix_min,
            set_bounds,
            scan_cap: COMBINATION_SCAN_STEP_CAP,
            rank_cap: COMBINATION_RANK_STEP_CAP,
        })
    }

    /// Lowers the placements one combination may be scanned for (the profiles and counts of a
    /// combination that needs more are then reported as "at least"). For tests; the default
    /// already exceeds anything the catalogue needs.
    pub fn with_scan_cap(mut self, placements: u64) -> Self {
        self.scan_cap = placements.max(1);
        self
    }
    /// Lowers the placements the ranking walk of the combinations may make (the order then covers
    /// only the combinations found within it and `order_complete` is false). For tests.
    pub fn with_rank_cap(mut self, placements: u64) -> Self {
        self.rank_cap = placements.max(1);
        self
    }
    pub fn pool_size(&self) -> usize {
        self.pool_size
    }
    /// How many distinct sets have candidates in the pool.
    pub fn set_count(&self) -> usize {
        self.sets.len()
    }
    /// How many complete loadouts the pool can form, before any pruning.
    pub fn search_space(&self) -> f64 {
        self.slots.iter().map(|s| s.len() as f64).product()
    }

    fn initial_stats(&self) -> SearchStats {
        SearchStats {
            pool_size: self.pool_size,
            search_space: self.search_space(),
            empty_slots: SLOTS
                .iter()
                .zip(&self.slots)
                .filter(|(_, c)| c.is_empty())
                .map(|(s, _)| *s)
                .collect(),
            ..SearchStats::default()
        }
    }
    /// Prepares one walk. `Err(stats)` means the pool has a slot without candidates: no complete
    /// loadout exists, so there is nothing to search and nothing to resume.
    fn begin<'s, 'k>(
        &'s self,
        mode: Mode<'k>,
        cursor: Option<&ManualEquipmentLoadout>,
        limit: usize,
        step_budget: u64,
    ) -> Solved<std::result::Result<Run<'s, 'a, 'k>, SearchStats>> {
        if limit == 0 {
            return Err(GeneratorError::InvalidLimit(
                "A page needs at least one result".into(),
            ));
        }
        if step_budget == 0 {
            return Err(GeneratorError::InvalidLimit(
                "The step budget must be positive".into(),
            ));
        }
        let start = match cursor {
            Some(c) => self.path_of(c).map_err(GeneratorError::InvalidCursor)?,
            None => [0; DEPTH],
        };
        let target = match mode {
            Mode::Histogram(key) | Mode::Window(key) => {
                Some(target_of(&key.structure, self.sets.len()))
            }
            Mode::Scan(structure) => Some(target_of(structure, self.sets.len())),
            Mode::Loadouts | Mode::Rank => None,
        };
        let stats = self.initial_stats();
        if !stats.empty_slots.is_empty() {
            return Ok(Err(stats));
        }
        Ok(Ok(Run {
            solver: self,
            mode,
            target,
            start,
            limit,
            steps_left: step_budget,
            path: [0; DEPTH],
            acc: vec![0.0; (DEPTH + 1) * self.criteria.len()],
            counts: vec![0; self.sets.len()],
            cache: Cache {
                index: vec![HashMap::new(); self.sets.len()],
                store: vec![vec![]; self.sets.len()],
            },
            solutions: vec![],
            ranked: HashMap::new(),
            scan: ScanAcc::default(),
            full_sum: vec![],
            full_fixed: vec![],
            hist: HashMap::new(),
            needed: HashMap::new(),
            open_groups: 0,
            picked: vec![],
            next: None,
            stats,
        }))
    }

    /// The next `limit` loadouts (at most) that satisfy the query, from `cursor` (inclusive) in
    /// canonical order, within `step_budget` candidate placements. `limit + 1` results are looked
    /// for, so a full page reports exactly whether another result exists. Every concrete loadout
    /// is a result here; `combinations_page` groups them.
    pub fn page(
        &self,
        cursor: Option<&ManualEquipmentLoadout>,
        limit: usize,
        step_budget: u64,
    ) -> Solved<GeneratorPage> {
        let mut run = match self.begin(Mode::Loadouts, cursor, limit, step_budget)? {
            Ok(run) => run,
            Err(stats) => {
                return Ok(GeneratorPage {
                    solutions: vec![],
                    next_cursor: None,
                    budget_exhausted: false,
                    stats,
                });
            }
        };
        let flow = run.dfs(0, cursor.is_some())?;
        Ok(GeneratorPage {
            solutions: run.solutions,
            next_cursor: run.next.map(|p| self.loadout_of(&p)),
            budget_exhausted: flow == Flow::Paused,
            stats: run.stats,
        })
    }

    /// The Structural Combinations of the query in their listing order, `limit` of them from
    /// `cursor` (inclusive), each with all its Stage Profiles in their own listing order.
    ///
    /// The order needs every combination's best query vector, so one walk over the loadouts that
    /// satisfy the query first finds each structure (by its canonical first loadout) and the best
    /// vector any of its loadouts reaches (`rank_structures`); nothing else is kept per loadout.
    /// Combinations sort by that vector and then by their canonical key. The cursor is a complete
    /// loadout, the canonical first one of the next combination, so continuing never repeats or
    /// skips one, however the pages are cut. Only the combinations of the page are scanned for
    /// their profiles and counts: one numeric scan each, no variant is materialized.
    pub fn combinations_page(
        &self,
        cursor: Option<&ManualEquipmentLoadout>,
        limit: usize,
    ) -> Solved<CombinationPage> {
        if limit == 0 {
            return Err(GeneratorError::InvalidLimit(
                "A page needs at least one result".into(),
            ));
        }
        let ranking = self.rank_structures()?;
        let mut stats = ranking.stats;
        let mut at = match cursor {
            None => 0,
            Some(cursor) => {
                let path = self
                    .path_of(cursor)
                    .map_err(GeneratorError::InvalidCursor)?;
                let structure = self.skey(&path);
                ranking
                    .order
                    .iter()
                    .position(|(order, _)| order.structure == structure)
                    .ok_or_else(|| {
                        GeneratorError::InvalidCursor(
                            "The cursor does not belong to a combination of this query".into(),
                        )
                    })?
            }
        };
        let mut combinations = vec![];
        while at < ranking.order.len() && combinations.len() < limit {
            let (order, first) = &ranking.order[at];
            let (combination, rejected) = self.build_combination(&order.structure, first)?;
            stats.oracle_rejections += rejected;
            combinations.extend(combination);
            at += 1;
        }
        // The next combination that has a result the canonical evaluator confirms.
        let mut next_cursor = None;
        while let Some((_, first)) = ranking.order.get(at) {
            if self.confirm(first)?.is_some() {
                next_cursor = Some(self.loadout_of(first));
                break;
            }
            stats.oracle_rejections += 1;
            at += 1;
        }
        Ok(CombinationPage {
            combinations,
            next_cursor,
            order_complete: ranking.complete,
            stats,
        })
    }
    /// One walk over every loadout that satisfies the query: the Structural Combinations it finds,
    /// each with its canonical first loadout and the best query vector any of its loadouts reaches,
    /// in listing order. Stops at `rank_cap` placements (`complete` is then false).
    fn rank_structures(&self) -> Solved<Ranking> {
        let mut run = match self.begin(Mode::Rank, None, 1, self.rank_cap)? {
            Ok(run) => run,
            Err(stats) => {
                return Ok(Ranking {
                    order: vec![],
                    complete: true,
                    stats,
                });
            }
        };
        let complete = run.dfs(0, false)? != Flow::Paused;
        let stats = run.stats.clone();
        let mut order: Vec<(CombinationOrder, [usize; DEPTH])> = run
            .ranked
            .into_iter()
            .map(|(structure, (first, criteria))| {
                (
                    CombinationOrder {
                        criteria,
                        structure,
                    },
                    first,
                )
            })
            .collect();
        order.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        Ok(Ranking {
            order,
            complete,
            stats,
        })
    }

    /// A window of the Concrete Variants of one Stage Profile in their listing order
    /// (`VariantOrder`, then the canonical key): `limit` variants from position `offset`. Nothing
    /// is materialized to reach it. A first walk over the profile's loadouts only counts them per
    /// distinct `VariantOrder` (a handful: criteria totals are equal inside a profile and stage
    /// advancement has few distinct values), which gives the total and says which groups cover the
    /// window; a second walk, in canonical order, collects only the loadouts of those groups that
    /// fall in the window. Only those (at most `limit`) are evaluated by the canonical evaluator.
    /// Nothing is deduplicated or ranked by anything the query did not ask for.
    pub fn variants_window(
        &self,
        profile: &StageProfileKey,
        offset: usize,
        limit: usize,
    ) -> Solved<VariantsWindow> {
        let key = self.profile_ikey(profile)?;
        let empty = |stats: SearchStats| VariantsWindow {
            total: 0,
            complete: true,
            offset,
            solutions: vec![],
            stats,
        };
        let mut count_run = match self.begin(Mode::Histogram(&key), None, limit, self.scan_cap)? {
            Ok(run) => run,
            Err(stats) => return Ok(empty(stats)),
        };
        let complete = count_run.dfs(0, false)? != Flow::Paused;
        let mut stats = count_run.stats.clone();
        let mut groups: Vec<(VariantOrder, u64)> = count_run.hist.into_iter().collect();
        groups.sort_unstable_by_key(|(order, _)| *order);
        let total: u64 = groups.iter().map(|(_, n)| n).sum();
        // Which part of each group lies in [offset, offset + limit).
        let (from, to) = (offset as u64, (offset as u64).saturating_add(limit as u64));
        let mut needed: HashMap<VariantOrder, Need> = HashMap::new();
        let mut before = 0u64;
        for (order, n) in groups {
            let (start, end) = (before, before + n);
            before = end;
            let (lo, hi) = (from.max(start), to.min(end));
            if lo < hi {
                needed.insert(
                    order,
                    Need {
                        skip: lo - start,
                        take: hi - lo,
                        seen: 0,
                        got: 0,
                    },
                );
            }
        }
        if needed.is_empty() {
            return Ok(VariantsWindow {
                total,
                complete,
                offset,
                solutions: vec![],
                stats,
            });
        }
        let Ok(mut pick_run) = self.begin(Mode::Window(&key), None, limit, self.scan_cap)? else {
            return Ok(empty(stats));
        };
        pick_run.open_groups = needed.len();
        pick_run.needed = needed;
        pick_run.dfs(0, false)?;
        stats.steps += pick_run.stats.steps;
        stats.evaluated += pick_run.stats.evaluated;
        let mut picked = pick_run.picked;
        // Groups in listing order; inside a group the walk already met them in canonical order.
        picked.sort_by_key(|(order, path)| (*order, *path));
        let mut solutions = vec![];
        for (_, path) in picked {
            match self.confirm(&path)? {
                Some(found) => solutions.push(found),
                None => stats.oracle_rejections += 1,
            }
        }
        Ok(VariantsWindow {
            total,
            complete,
            offset,
            solutions,
            stats,
        })
    }
    /// How two loadouts of this pool are listed relative to each other for this query: the
    /// `VariantOrder` of each, then the canonical key of the six selections. Public so tests can
    /// check the order rules directly.
    pub fn compare_variants(
        &self,
        a: &ManualEquipmentLoadout,
        b: &ManualEquipmentLoadout,
    ) -> Solved<std::cmp::Ordering> {
        let mut cache = Cache {
            index: vec![HashMap::new(); self.sets.len()],
            store: vec![vec![]; self.sets.len()],
        };
        let mut key = |loadout: &ManualEquipmentLoadout| -> Solved<(VariantOrder, [usize; DEPTH])> {
            let path = self
                .path_of(loadout)
                .map_err(GeneratorError::InvalidCursor)?;
            let eval = self.leaf_eval(&mut cache, &path)?;
            Ok((self.order_of(&path, &eval), path))
        };
        Ok(key(a)?.cmp(&key(b)?))
    }
    /// The query vector of totals (fixed point, six decimals; `None`: nothing contributed): one
    /// entry per criterion in the order defined, smaller is listed first. `>=`/`>` prefer the larger
    /// total (negated), `<=`/`<` the smaller, `=` states no preference (0) and a criterion nothing
    /// contributed to comes last. Match ALL and ANY decide which loadouts exist at all; they never
    /// weight a criterion.
    fn query_vector(&self, total: impl Fn(usize) -> Option<i64>) -> [i64; MAX_CRITERIA] {
        let mut vector = [0i64; MAX_CRITERIA];
        for (i, resolved) in self.criteria.iter().enumerate() {
            vector[i] = match total(i) {
                None => i64::MAX,
                Some(value) => match resolved.criterion.comparator {
                    Comparator::Gte | Comparator::Gt => -value,
                    Comparator::Lte | Comparator::Lt => value,
                    Comparator::Eq => 0,
                },
            };
        }
        vector
    }
    /// The query vector of a complete loadout, from the very totals the search compares.
    fn eval_vector(&self, eval: &LeafEval) -> [i64; MAX_CRITERIA] {
        self.query_vector(|i| {
            (eval.mask & (1 << i) != 0).then(|| (eval.totals[i] * 1e6).round() as i64)
        })
    }
    /// The `VariantOrder` of a complete loadout.
    fn order_of(&self, path: &[usize; DEPTH], eval: &LeafEval) -> VariantOrder {
        let mut stages = [0u8; DEPTH];
        for (stage, (slot, index)) in stages.iter_mut().zip(self.slots.iter().zip(path)) {
            *stage = u8::MAX - slot[*index].rank;
        }
        stages.sort_unstable();
        VariantOrder {
            criteria: self.eval_vector(eval),
            stages,
        }
    }
    /// The listing order of a Stage Profile inside its combination (`ProfileOrder`).
    fn profile_order(&self, key: &PKey) -> ProfileOrder {
        let mut progression = [u8::MAX; MAX_ACTIVE];
        let mut canonical = [(u16::MAX, u8::MAX, u8::MAX); MAX_ACTIVE];
        for (i, (set, bonus)) in key
            .active
            .iter()
            .enumerate()
            .filter(|(_, (set, _))| *set != u16::MAX)
        {
            let data = &self.sets[*set as usize].bonuses[*bonus as usize];
            progression[i] = u8::MAX - data.level;
            canonical[i] = (*set, data.bonus.required_pieces as u8, data.level);
        }
        progression.sort_unstable();
        ProfileOrder {
            criteria: self.query_vector(|i| (key.totals[i] != NO_TOTAL).then_some(key.totals[i])),
            progression,
            canonical,
            totals: key.totals,
        }
    }

    /// The fast path's total for each criterion for one loadout (`None`: nothing contributed to
    /// it). Public so tests can prove it equals the canonical evaluator's.
    pub fn fast_totals(&self, loadout: &ManualEquipmentLoadout) -> Solved<Vec<Option<f64>>> {
        let path = self
            .path_of(loadout)
            .map_err(GeneratorError::InvalidCursor)?;
        let mut cache = Cache {
            index: vec![HashMap::new(); self.sets.len()],
            store: vec![vec![]; self.sets.len()],
        };
        let eval = self.leaf_eval(&mut cache, &path)?;
        Ok(eval
            .totals
            .into_iter()
            .enumerate()
            .map(|(i, v)| (eval.mask & (1 << i) != 0).then_some(v))
            .collect())
    }
    /// The Stage Profile a loadout of this pool belongs to for this query (whether or not it
    /// satisfies the query). Public so tests can check the identity rules directly.
    pub fn profile_of(&self, loadout: &ManualEquipmentLoadout) -> Solved<StageProfileKey> {
        let path = self
            .path_of(loadout)
            .map_err(GeneratorError::InvalidCursor)?;
        let mut cache = Cache {
            index: vec![HashMap::new(); self.sets.len()],
            store: vec![vec![]; self.sets.len()],
        };
        let eval = self.leaf_eval(&mut cache, &path)?;
        Ok(self.profile_key(&self.pkey(self.skey(&path), &eval)?))
    }

    fn path_of(
        &self,
        loadout: &ManualEquipmentLoadout,
    ) -> std::result::Result<[usize; DEPTH], String> {
        let mut path = [0; DEPTH];
        for (depth, (slot, selection)) in loadout.slots().into_iter().enumerate() {
            let selection = selection.ok_or_else(|| format!("The {slot:?} slot is empty"))?;
            path[depth] = self.slots[depth]
                .iter()
                .position(|c| c.selection == *selection)
                .ok_or_else(|| {
                    format!(
                        "{} is not a candidate of the {slot:?} slot",
                        selection.piece_id
                    )
                })?;
        }
        Ok(path)
    }
    fn loadout_of(&self, path: &[usize; DEPTH]) -> ManualEquipmentLoadout {
        let pick = |d: usize| Some(self.slots[d][path[d]].selection.clone());
        ManualEquipmentLoadout {
            weapon: pick(0),
            armor: pick(1),
            headband: pick(2),
            cloak: pick(3),
            boots: pick(4),
            belt: pick(5),
        }
    }

    /// Exact totals of a complete loadout: piece sums plus the bonuses `select_set_bonuses`
    /// grants for the stages of each set's pieces.
    fn leaf_eval(&self, cache: &mut Cache, path: &[usize; DEPTH]) -> Solved<LeafEval> {
        let n = self.criteria.len();
        let chosen: [&Candidate; DEPTH] = std::array::from_fn(|d| &self.slots[d][path[d]]);
        let mut totals = vec![0.0; n];
        let mut mask = 0;
        let mut active = vec![];
        for c in chosen {
            for (total, v) in totals.iter_mut().zip(&c.tally.values) {
                *total += v;
            }
            mask |= c.tally.mask;
        }
        let mut done = [usize::MAX; DEPTH];
        for d in 0..DEPTH {
            let set = chosen[d].set;
            if done[..d].contains(&set) {
                continue;
            }
            done[d] = set;
            let members = || chosen.iter().filter(|c| c.set == set);
            // One bit-field per stage (3 bits: at most six pieces), independent of piece order.
            let key = members().try_fold(0u64, |k, c| {
                (c.stage < 21).then(|| k + (1u64 << (3 * c.stage)))
            });
            let picked: Vec<usize>;
            let list: &[usize] = match key.and_then(|k| cache.index[set].get(&k).copied()) {
                Some(slot) => &cache.store[set][slot],
                None => {
                    let stages: Vec<Stage> = members().map(|c| c.selection.stage.clone()).collect();
                    let data = &self.sets[set];
                    picked = select_set_bonuses(data.definition, &stages)?
                        .into_iter()
                        .map(|b| {
                            data.bonuses
                                .iter()
                                .position(|x| std::ptr::eq(x.bonus, b))
                                .ok_or_else(|| {
                                    GeneratorError::Evaluation("Unknown selected bonus".into())
                                })
                        })
                        .collect::<Solved<Vec<_>>>()?;
                    if let Some(k) = key {
                        cache.store[set].push(picked.clone());
                        cache.index[set].insert(k, cache.store[set].len() - 1);
                    }
                    &picked
                }
            };
            for &b in list {
                let t = &self.sets[set].bonuses[b].tally;
                for (total, v) in totals.iter_mut().zip(&t.values) {
                    *total += v;
                }
                mask |= t.mask;
                active.push((set, b));
            }
        }
        Ok(LeafEval {
            totals,
            mask,
            active,
        })
    }
    /// Every static contribution of a loadout (all stats and contribution types) in fixed point,
    /// to tell its variants apart. `sum` and `out` are scratch buffers the caller reuses.
    fn leaf_full(
        &self,
        path: &[usize; DEPTH],
        eval: &LeafEval,
        sum: &mut Vec<f64>,
        out: &mut Vec<i64>,
    ) {
        sum.clear();
        sum.extend_from_slice(&self.slots[0][path[0]].tally.full);
        for (slot, index) in self.slots.iter().zip(path).skip(1) {
            for (total, v) in sum.iter_mut().zip(&slot[*index].tally.full) {
                *total += v;
            }
        }
        for (set, b) in &eval.active {
            for (total, v) in sum.iter_mut().zip(&self.sets[*set].bonuses[*b].tally.full) {
                *total += v;
            }
        }
        out.clear();
        out.extend(sum.iter().map(|v| (v * 1e6).round() as i64));
    }
    /// The structural combination of a complete loadout in set indices: the sets it uses and the
    /// pieces of each, by set index (sets are indexed by id, so this is canonical whatever order
    /// the sets or slots were visited in).
    fn skey(&self, path: &[usize; DEPTH]) -> SKey {
        let mut key: SKey = [(u16::MAX, 0); DEPTH];
        let mut used = 0;
        for (slot, index) in self.slots.iter().zip(path) {
            let set = slot[*index].set as u16;
            match key[..used].iter_mut().find(|(s, _)| *s == set) {
                Some((_, pieces)) => *pieces += 1,
                None => {
                    key[used] = (set, 1);
                    used += 1;
                }
            }
        }
        key[..used].sort_unstable();
        key
    }
    /// The Stage Profile of a complete loadout in set and bonus indices (no strings, no heap: it
    /// is hashed once per loadout of a scan).
    fn pkey(&self, structure: SKey, eval: &LeafEval) -> Solved<PKey> {
        if eval.active.len() > MAX_ACTIVE {
            return Err(GeneratorError::Evaluation(
                "A loadout activates more bonuses than the sets can grant".into(),
            ));
        }
        let mut active = [(u16::MAX, u16::MAX); MAX_ACTIVE];
        for (slot, (set, b)) in active.iter_mut().zip(&eval.active) {
            *slot = (*set as u16, *b as u16);
        }
        active[..eval.active.len()].sort_by_key(|(set, b)| {
            (
                *set,
                self.sets[*set as usize].bonuses[*b as usize]
                    .bonus
                    .required_pieces,
            )
        });
        let mut totals = [NO_TOTAL; MAX_CRITERIA];
        for (i, v) in eval.totals.iter().enumerate() {
            if eval.mask & (1 << i) != 0 {
                totals[i] = (v * 1e6).round() as i64;
            }
        }
        Ok(PKey {
            structure,
            active,
            totals,
        })
    }
    fn combination_sets(&self, structure: &SKey) -> Vec<CombinationSet> {
        structure
            .iter()
            .filter(|(set, _)| *set != u16::MAX)
            .map(|(set, pieces)| CombinationSet {
                set_id: self.sets[*set as usize].definition.id.clone(),
                pieces: *pieces as usize,
            })
            .collect()
    }
    fn profile_key(&self, key: &PKey) -> StageProfileKey {
        StageProfileKey {
            sets: self.combination_sets(&key.structure),
            bonuses: key
                .active
                .iter()
                .filter(|(set, _)| *set != u16::MAX)
                .map(|(set, b)| {
                    let set = *set as usize;
                    let bonus = self.sets[set].bonuses[*b as usize].bonus;
                    ProfileBonus {
                        set_id: self.sets[set].definition.id.clone(),
                        threshold: bonus.required_pieces,
                        stage: bonus.stage.0.clone(),
                    }
                })
                .collect(),
            totals: key.totals[..self.criteria.len()]
                .iter()
                .map(|t| (*t != NO_TOTAL).then_some(*t))
                .collect(),
        }
    }
    /// A public Stage Profile key read back into indices, checking that it describes a profile of
    /// this pool and query.
    fn profile_ikey(&self, key: &StageProfileKey) -> Solved<PKey> {
        let bad = |why: &str| GeneratorError::InvalidProfile(why.to_string());
        if key.totals.len() != self.criteria.len() {
            return Err(bad("The profile does not match the criteria of the query"));
        }
        if key.sets.iter().map(|s| s.pieces).sum::<usize>() != DEPTH {
            return Err(bad("A profile uses exactly six pieces"));
        }
        let set_index = |id: &ContentId| {
            self.sets
                .iter()
                .position(|d| d.definition.id == *id)
                .ok_or_else(|| bad("The profile uses a set that is not in the pool"))
        };
        let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
        for s in &key.sets {
            if s.pieces == 0 || counts.insert(set_index(&s.set_id)?, s.pieces).is_some() {
                return Err(bad("A profile lists each of its sets once"));
            }
        }
        let mut structure: SKey = [(u16::MAX, 0); DEPTH];
        for (slot, (set, pieces)) in structure.iter_mut().zip(counts) {
            *slot = (set as u16, pieces as u8);
        }
        if key.bonuses.len() > MAX_ACTIVE {
            return Err(bad(
                "The profile names more bonuses than a loadout can carry",
            ));
        }
        let mut active = [(u16::MAX, u16::MAX); MAX_ACTIVE];
        for (slot, b) in active.iter_mut().zip(&key.bonuses) {
            let set = set_index(&b.set_id)?;
            let index = self.sets[set]
                .bonuses
                .iter()
                .position(|d| d.bonus.required_pieces == b.threshold && d.bonus.stage.0 == b.stage)
                .ok_or_else(|| bad("The profile names a bonus that the set does not record"))?;
            *slot = (set as u16, index as u16);
        }
        active[..key.bonuses.len()].sort_by_key(|(set, b)| {
            (
                *set,
                self.sets[*set as usize].bonuses[*b as usize]
                    .bonus
                    .required_pieces,
            )
        });
        let mut totals = [NO_TOTAL; MAX_CRITERIA];
        for (slot, total) in totals.iter_mut().zip(&key.totals) {
            *slot = total.unwrap_or(NO_TOTAL);
        }
        Ok(PKey {
            structure,
            active,
            totals,
        })
    }
    /// Walks every loadout of one structural combination that satisfies the query (from its first
    /// one, up to `COMBINATION_SCAN_STEP_CAP` placements), grouping them into Stage Profiles by
    /// their identity. Each loadout only adds a number to its profile's counter and updates the
    /// profile's best-so-far vector; nothing per loadout is kept.
    fn scan_combination(&self, structure: &SKey, first: &[usize; DEPTH]) -> Solved<Scan> {
        let cursor = self.loadout_of(first);
        let Ok(mut run) = self.begin(Mode::Scan(structure), Some(&cursor), 1, self.scan_cap)?
        else {
            return Ok(Scan::default());
        };
        let flow = run.dfs(0, true)?;
        Ok(Scan {
            profiles: run.scan.profiles,
            complete: flow != Flow::Paused,
        })
    }
    /// One Structural Combination with its Stage Profiles. The second value counts profiles the
    /// canonical evaluator did not confirm (always zero unless it disagrees on a floating-point
    /// tolerance boundary; such a profile is not returned).
    fn build_combination(
        &self,
        structure: &SKey,
        first: &[usize; DEPTH],
    ) -> Solved<(Option<GeneratedCombination>, u64)> {
        let mut scan = self.scan_combination(structure, first)?;
        scan.profiles
            .sort_by_cached_key(|(key, _)| self.profile_order(key));
        let (mut profiles, mut rejected, mut variant_count) = (vec![], 0, 0);
        for (key, acc) in scan.profiles {
            let dominant = acc.dominant.filter(|_| scan.complete);
            let Some(representative) = self.confirm(&dominant.unwrap_or(acc.first))? else {
                rejected += 1;
                continue;
            };
            variant_count += acc.count;
            profiles.push(GeneratedProfile {
                key: self.profile_key(&key),
                representative,
                variants: VariantsSummary {
                    count: acc.count,
                    complete: scan.complete,
                    has_tradeoffs: scan.complete && dominant.is_none(),
                    representative_is_dominant: dominant.is_some(),
                },
            });
        }
        let combination = (!profiles.is_empty()).then(|| GeneratedCombination {
            sets: self.combination_sets(structure),
            profiles,
            complete: scan.complete,
            variant_count,
        });
        Ok((combination, rejected))
    }

    /// The query's ALL/ANY over exact totals.
    fn satisfied(&self, totals: &[f64], mask: u32) -> bool {
        let holds = |i: usize| {
            let c = &self.criteria[i].criterion;
            mask & (1 << i) != 0 && c.comparator.holds(totals[i], c.value)
        };
        match self.mode {
            MatchMode::All => (0..totals.len()).all(holds),
            MatchMode::Any => (0..totals.len()).any(holds),
        }
    }
    /// Pieces per set of a partial or complete loadout, largest first.
    fn placed_signature(counts: &[u8]) -> Vec<usize> {
        let mut placed: Vec<usize> = counts
            .iter()
            .filter(|c| **c > 0)
            .map(|c| *c as usize)
            .collect();
        placed.sort_by(|a, b| b.cmp(a));
        placed
    }
    /// Whether the wanted compositions still allow a partial loadout with these pieces per set:
    /// some wanted signature must have a part at least as large for each set already placed.
    fn composition_allows(&self, placed: &[usize]) -> bool {
        self.compositions.is_empty()
            || self
                .compositions
                .iter()
                .any(|s| placed.len() <= s.len() && placed.iter().zip(s).all(|(c, p)| c <= p))
    }
    /// Whether a complete loadout's composition is one of the wanted ones.
    fn composition_holds(&self, signature: &[usize]) -> bool {
        self.compositions.is_empty() || self.compositions.iter().any(|c| c == signature)
    }

    /// Whether some completion of a partial loadout (`filled` slots placed, `acc` their piece
    /// sums, `counts` their pieces per set) could still satisfy the query. It only says "no" when
    /// that is certain: each criterion's total is bounded above by the placed sum, the best
    /// piece of every remaining slot and every bonus threshold the pieces left could still reach
    /// at its best stage (a threshold may also stay inactive, contributing nothing), and below by
    /// the mirror image. Anything uncertain answers "yes".
    fn feasible(&self, filled: usize, acc: &[f64], counts: &[u8]) -> bool {
        let n = self.criteria.len();
        let remaining = DEPTH - filled;
        let mut any = false;
        for (c, resolved) in self.criteria.iter().enumerate() {
            let Criterion {
                comparator, value, ..
            } = resolved.criterion;
            let possible = if resolved.kind.is_none() {
                // No contribution of that type exists anywhere: it can never match.
                false
            } else {
                let mut hi = acc[filled * n + c] + self.suffix_max[filled * n + c];
                let mut lo = acc[filled * n + c] + self.suffix_min[filled * n + c];
                for b in &self.set_bounds[c] {
                    let reach = counts[b.set] as usize + remaining;
                    for (t, threshold) in EQUIPMENT_THRESHOLDS.iter().enumerate() {
                        if *threshold <= reach {
                            hi += b.up[t];
                            lo += b.down[t];
                        }
                    }
                }
                let above = hi + slack(hi, value) >= value;
                let below = lo - slack(lo, value) <= value;
                match comparator {
                    Comparator::Gte | Comparator::Gt => above,
                    Comparator::Lte | Comparator::Lt => below,
                    Comparator::Eq => above && below,
                }
            };
            match self.mode {
                MatchMode::All if !possible => return false,
                MatchMode::Any if possible => any = true,
                _ => {}
            }
        }
        self.mode == MatchMode::All || any
    }

    /// The canonical evaluator's verdict on a loadout the fast path accepted.
    fn confirm(&self, path: &[usize; DEPTH]) -> Solved<Option<GeneratedLoadout>> {
        let loadout = self.loadout_of(path);
        let result = evaluate_equipment_build_for(&loadout, self.definitions, self.stats, None)?;
        let outcomes = self.outcomes(&result.ledger);
        let matched = match self.mode {
            MatchMode::All => outcomes.iter().all(|o| o.matched),
            MatchMode::Any => outcomes.iter().any(|o| o.matched),
        };
        Ok(matched.then_some(GeneratedLoadout {
            loadout,
            result,
            outcomes,
        }))
    }
    /// Criterion outcomes from the canonical ledger, in ledger order.
    pub fn outcomes(&self, ledger: &[BuildContribution]) -> Vec<CriterionOutcome> {
        self.criteria
            .iter()
            .map(|c| {
                let parts: Vec<ContributionPart> = ledger
                    .iter()
                    .filter(|b| {
                        aggregable(&b.entry)
                            && b.entry.stat_id == c.stat
                            && c.kind.as_ref() == Some(&ContributionKind::of(&b.entry))
                    })
                    .map(|b| ContributionPart {
                        source: b.source.clone(),
                        effect_id: b.entry.source_effect_id.clone(),
                        value: b.entry.value,
                    })
                    .collect();
                let calculated = (!parts.is_empty()).then(|| parts.iter().map(|p| p.value).sum());
                CriterionOutcome {
                    criterion: c.criterion.clone(),
                    kind: c.kind.clone(),
                    matched: calculated
                        .is_some_and(|v| c.criterion.comparator.holds(v, c.criterion.value)),
                    calculated,
                    parts,
                }
            })
            .collect()
    }
}

/// What the fast path knows about a complete loadout.
struct LeafEval {
    totals: Vec<f64>,
    mask: u32,
    /// Active bonuses as (set index, bonus index).
    active: Vec<(usize, usize)>,
}
/// The Structural Combinations of a query in listing order, from one ranking walk.
struct Ranking {
    order: Vec<(CombinationOrder, [usize; DEPTH])>,
    /// The walk examined every loadout (it did not reach its cap).
    complete: bool,
    stats: SearchStats,
}
/// What one scan of a structural combination found.
#[derive(Default)]
struct Scan {
    /// Stage Profiles in the canonical order of their first variant (listing order is applied
    /// afterwards).
    profiles: Vec<(PKey, ProfileAcc)>,
    /// The scan did not reach its step cap: every profile and variant was seen.
    complete: bool,
}
/// Everything a scan keeps about one Stage Profile: a counter and a running bound, never the
/// variants themselves.
struct ProfileAcc {
    /// The first variant in canonical order.
    first: [usize; DEPTH],
    count: u64,
    /// The best value of every static contribution among the variants seen so far.
    best: Vec<i64>,
    /// A variant at least as good as every other in every static contribution, if one exists (its
    /// contributions equal `best`); `None` when the variants trade off.
    dominant: Option<[usize; DEPTH]>,
}
impl ProfileAcc {
    fn new(path: [usize; DEPTH], full: &[i64]) -> Self {
        Self {
            first: path,
            count: 1,
            best: full.to_vec(),
            dominant: Some(path),
        }
    }
    fn add(&mut self, path: [usize; DEPTH], full: &[i64]) {
        self.count += 1;
        let mut raised = false;
        for (best, v) in self.best.iter_mut().zip(full) {
            if *v > *best {
                *best = *v;
                raised = true;
            }
        }
        let equals = self.best.iter().zip(full).all(|(b, v)| b == v);
        if raised {
            // Only this variant can still be at least as good as all the others.
            self.dominant = equals.then_some(path);
        } else if self.dominant.is_none() && equals {
            self.dominant = Some(path);
        }
    }
}
#[derive(Default)]
struct ScanAcc {
    index: HashMap<PKey, usize>,
    profiles: Vec<(PKey, ProfileAcc)>,
}
impl ScanAcc {
    fn add(&mut self, key: PKey, path: [usize; DEPTH], full: &[i64]) {
        match self.index.get(&key) {
            Some(i) => self.profiles[*i].1.add(path, full),
            None => {
                self.index.insert(key.clone(), self.profiles.len());
                self.profiles.push((key, ProfileAcc::new(path, full)));
            }
        }
    }
}
/// Bonus lists already chosen per set and stage histogram; the choice itself is always
/// `select_set_bonuses`, this only avoids repeating it.
struct Cache {
    index: Vec<HashMap<u64, usize>>,
    store: Vec<Vec<Vec<usize>>>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    Continue,
    /// The page holds `limit` results and `next` is the one after them.
    Full,
    /// The step budget ran out; `next` is where the search resumes.
    Paused,
}
/// A Structural Combination in set indices: (set index, pieces) by set index, padded with
/// `(u16::MAX, 0)`. Sets are indexed by id, so it is canonical whatever order they were found in.
type SKey = [(u16, u8); DEPTH];
const NO_TOTAL: i64 = i64::MIN;
/// A Stage Profile in set and bonus indices: the same identity as `StageProfileKey`, cheap to
/// build and hash.
#[derive(Clone, PartialEq, Eq, Hash)]
struct PKey {
    structure: SKey,
    /// (set index, bonus index), by set then threshold, padded with `(u16::MAX, u16::MAX)`.
    active: [(u16, u16); MAX_ACTIVE],
    /// One per criterion (fixed point, six decimals); `NO_TOTAL` when nothing contributed.
    totals: [i64; MAX_CRITERIA],
}
/// Pieces per set a structural combination asks for, indexed by set.
fn target_of(structure: &SKey, sets: usize) -> Vec<u8> {
    let mut target = vec![0u8; sets];
    for (set, pieces) in structure.iter().filter(|(set, _)| *set != u16::MAX) {
        target[*set as usize] = *pieces;
    }
    target
}
/// What a walk is for.
#[derive(Clone, Copy)]
enum Mode<'k> {
    /// Every concrete loadout that satisfies the query.
    Loadouts,
    /// Find every Structural Combination that has a loadout satisfying the query: its canonical
    /// first loadout and the best query vector any of its loadouts reaches.
    Rank,
    /// Count the loadouts of one Stage Profile per distinct `VariantOrder`.
    Histogram(&'k PKey),
    /// Collect the loadouts of one Stage Profile that fall in a window of its listing order.
    Window(&'k PKey),
    /// Group the loadouts of one structural combination that satisfy the query into profiles.
    Scan(&'k SKey),
}
struct Run<'s, 'a, 'k> {
    solver: &'s EquipmentSolver<'a>,
    mode: Mode<'k>,
    /// Pieces per set a combination or profile asks for, in the structure modes.
    target: Option<Vec<u8>>,
    /// Inclusive lower bound of the walk (the cursor), as candidate indices.
    start: [usize; DEPTH],
    limit: usize,
    steps_left: u64,
    path: [usize; DEPTH],
    /// Piece sums of the placed prefix, `acc[depth * n + c]`.
    acc: Vec<f64>,
    counts: Vec<u8>,
    cache: Cache,
    solutions: Vec<GeneratedLoadout>,
    /// Per Structural Combination met: its canonical first loadout and best query vector
    /// (`Mode::Rank`).
    ranked: HashMap<SKey, ([usize; DEPTH], [i64; MAX_CRITERIA])>,
    scan: ScanAcc,
    /// Scratch for a loadout's static contributions, reused by every leaf of a scan.
    full_sum: Vec<f64>,
    full_fixed: Vec<i64>,
    /// Loadouts of the profile per distinct listing order (`Mode::Histogram`).
    hist: HashMap<VariantOrder, u64>,
    /// The groups of the window and the part of each to collect (`Mode::Window`).
    needed: HashMap<VariantOrder, Need>,
    /// Groups of `needed` that still miss loadouts.
    open_groups: usize,
    picked: Vec<(VariantOrder, [usize; DEPTH])>,
    next: Option<[usize; DEPTH]>,
    stats: SearchStats,
}
/// The part of one `VariantOrder` group a window covers: skip `skip` of its loadouts (in canonical
/// order), take the next `take`.
struct Need {
    skip: u64,
    take: u64,
    seen: u64,
    got: u64,
}
impl Run<'_, '_, '_> {
    fn dfs(&mut self, depth: usize, on_boundary: bool) -> Solved<Flow> {
        let solver = self.solver;
        if depth == DEPTH {
            return self.leaf();
        }
        let n = solver.criteria.len();
        let first = if on_boundary { self.start[depth] } else { 0 };
        for index in first..solver.slots[depth].len() {
            if self.steps_left == 0 {
                // Resume at this candidate with the smallest choice in every later slot.
                let mut resume = [0; DEPTH];
                resume[..depth].copy_from_slice(&self.path[..depth]);
                resume[depth] = index;
                self.next = Some(resume);
                return Ok(Flow::Paused);
            }
            self.steps_left -= 1;
            self.stats.steps += 1;
            let candidate = &solver.slots[depth][index];
            self.path[depth] = index;
            for c in 0..n {
                self.acc[(depth + 1) * n + c] = self.acc[depth * n + c] + candidate.tally.values[c];
            }
            self.counts[candidate.set] += 1;
            let over = self
                .target
                .as_ref()
                .is_some_and(|t| self.counts[candidate.set] > t[candidate.set]);
            let viable = !over
                && (depth + 1 == DEPTH
                    || (solver
                        .composition_allows(&EquipmentSolver::placed_signature(&self.counts))
                        && solver.feasible(depth + 1, &self.acc, &self.counts)));
            let flow = if viable {
                self.dfs(depth + 1, on_boundary && index == first)?
            } else {
                self.stats.pruned += 1;
                Flow::Continue
            };
            if flow != Flow::Continue {
                return Ok(flow);
            }
            self.counts[candidate.set] -= 1;
        }
        Ok(Flow::Continue)
    }
    fn leaf(&mut self) -> Solved<Flow> {
        let solver = self.solver;
        self.stats.evaluated += 1;
        let eval = solver.leaf_eval(&mut self.cache, &self.path)?;
        let signature = EquipmentSolver::placed_signature(&self.counts);
        let wanted =
            solver.satisfied(&eval.totals, eval.mask) && solver.composition_holds(&signature);
        match self.mode {
            Mode::Loadouts => {
                if !wanted {
                    return Ok(Flow::Continue);
                }
                self.accept_loadout()
            }
            Mode::Rank => {
                if !wanted {
                    return Ok(Flow::Continue);
                }
                let vector = solver.eval_vector(&eval);
                match self.ranked.entry(solver.skey(&self.path)) {
                    std::collections::hash_map::Entry::Occupied(mut found) => {
                        if vector < found.get().1 {
                            found.get_mut().1 = vector;
                        }
                    }
                    std::collections::hash_map::Entry::Vacant(slot) => {
                        slot.insert((self.path, vector));
                    }
                }
                Ok(Flow::Continue)
            }
            Mode::Histogram(key) => {
                if !wanted || solver.pkey(solver.skey(&self.path), &eval)? != *key {
                    return Ok(Flow::Continue);
                }
                *self
                    .hist
                    .entry(solver.order_of(&self.path, &eval))
                    .or_default() += 1;
                Ok(Flow::Continue)
            }
            Mode::Window(key) => {
                if !wanted || solver.pkey(solver.skey(&self.path), &eval)? != *key {
                    return Ok(Flow::Continue);
                }
                let order = solver.order_of(&self.path, &eval);
                let Some(need) = self.needed.get_mut(&order) else {
                    return Ok(Flow::Continue);
                };
                if need.seen >= need.skip && need.got < need.take {
                    need.got += 1;
                    self.picked.push((order, self.path));
                    if need.got == need.take {
                        self.open_groups -= 1;
                        if self.open_groups == 0 {
                            return Ok(Flow::Full);
                        }
                    }
                }
                need.seen += 1;
                Ok(Flow::Continue)
            }
            Mode::Scan(structure) => {
                if !wanted {
                    return Ok(Flow::Continue);
                }
                solver.leaf_full(&self.path, &eval, &mut self.full_sum, &mut self.full_fixed);
                let key = solver.pkey(*structure, &eval)?;
                self.scan.add(key, self.path, &self.full_fixed);
                Ok(Flow::Continue)
            }
        }
    }
    /// A loadout of the query (or of one profile): confirmed by the canonical evaluator and added
    /// to the page; the one after a full page becomes the cursor.
    fn accept_loadout(&mut self) -> Solved<Flow> {
        let Some(found) = self.solver.confirm(&self.path)? else {
            self.stats.oracle_rejections += 1;
            return Ok(Flow::Continue);
        };
        if self.solutions.len() == self.limit {
            self.next = Some(self.path);
            return Ok(Flow::Full);
        }
        self.solutions.push(found);
        Ok(Flow::Continue)
    }
}

/// One call: prepare the solver and fetch a page of concrete loadouts.
pub fn generate_equipment_page(
    query: &GeneratorQuery,
    pool: &[EquipmentSelection],
    definitions: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
    cursor: Option<&ManualEquipmentLoadout>,
    limit: usize,
    step_budget: u64,
) -> Solved<GeneratorPage> {
    EquipmentSolver::new(query, pool, definitions, stats)?.page(cursor, limit, step_budget)
}
