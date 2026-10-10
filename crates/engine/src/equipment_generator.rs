//! Equipment Combination Generator: an exact constraint solver. It answers "which complete
//! six-piece Equipment loadouts satisfy these static criteria?", never "which is best": there is no
//! score, weight, ranking or heuristic, and nothing valid is ever discarded.
//!
//! `criteria + candidate pool -> solver -> combinations`. The pool is an explicit input (a list of
//! `EquipmentSelection`); the solver never reads a catalogue or a repository and does not know how
//! the pool was obtained (see `equipment_pool` for one producer).
//!
//! Rules are not re-implemented. A loadout's contributions are exactly the manual builder's: piece
//! stats (`piece_stats`), the bonuses of each set chosen by `select_set_bonuses` (the very function
//! `evaluate_equipment_build_for` calls) and each bonus's static effects through `grant_effects` in
//! the standalone/unbound context. The solver only *pre-computes* those primitives once per
//! candidate and per bonus and then adds numbers; every loadout that is presented is re-evaluated by
//! `evaluate_equipment_build_for`, which stays the oracle.
//!
//! # M8.1: state aggregation instead of placement enumeration
//!
//! M8 walked every concrete placement of the six slots and derived Stage Profiles and Structural
//! Combinations at the leaves, so its work grew with `3 * N^6` (N = set/stage cells). M8.1 keeps the
//! same results and the same order but gets them from a dynamic program over the six slots:
//!
//! * The **state** after `d` slots is the multiset of the `(set, stage)` cells of the pieces placed
//!   so far (which fixes every set's stage histogram, hence its bonuses) plus the running sums of
//!   the criteria that piece stats contribute to (and their touched mask). Which slot holds which
//!   piece is not part of it: the future only depends on the depth and on this state.
//! * Every state carries an exact **multiplicity** (how many concrete placements collapse into it)
//!   and the canonically first path that reaches it. Candidates that behave identically for the
//!   state (same cell, same relevant piece values) are folded into one class with a multiplicity;
//!   they remain distinct Concrete Variants (different piece ids) for counting and unranking.
//! * A criterion no candidate contributes to ([`CriterionClass::BonusOnly`]) needs no sum in the
//!   state: its total comes from the set bonuses of the histogram. Direct-piece and hybrid
//!   criteria carry their running sum (`f64`, compared by bits, added in the very order M8 added
//!   them, so merging two paths never changes what M8 would have computed for either).
//! * Final states are grouped into Stage Profiles by the same key M8 used (`PKey`), counted, and
//!   aggregated per Structural Combination (canonical first loadout and best query vector), so the
//!   ranking no longer needs to see any concrete loadout.
//! * The Concrete Variants of ONE Stage Profile are indexed backwards: counts of completions per
//!   state and per listing group give the total and let a window be *unranked* (whole branches are
//!   skipped by their counts) instead of walked.
//! * The representative (dominant variant) is an exact witness search on the same graph.
//!
//! Safe bounds prune states that can no longer satisfy the query; nothing is approximated, and a
//! state that cannot be discarded provably is kept. Reaching a work cap is reported honestly
//! (`order_complete`, `complete`); production never falls back to the M8 solver (it survives only as
//! the test oracle `equipment_generator_reference`).
//!
//! # Listing order
//!
//! Every level is listed in the order the query asks for, and each level may only use what belongs
//! to it (none of it is a score, a weight or a verdict):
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
    aggregable, collect_entry_kinds, counts_toward, equipment_contribution_kinds, resolve_kind,
    validate,
};
use super::sort_order::{MAX_DIMS, ORDER_WIDTH, SortKey, SortPlan, SortValue};
use super::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

pub mod progressive;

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
    /// A sort key the definitions cannot resolve, or too many of them.
    InvalidSort(String),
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
            Self::InvalidSort(_) => "INVALID_SORT",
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
            | Self::InvalidSort(m)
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
    /// The value each sort key reads from this loadout, in the order of the keys (`None`: nothing
    /// contributes to it). Empty without sort keys. Display only: the order uses the search's own
    /// fixed-point totals.
    pub sort_values: Vec<SortValue>,
}

/// What a call did, in the units of the state-aggregation solver (M8 counted placements).
#[derive(Debug, Clone, Default, Serialize)]
pub struct SearchStats {
    /// Distinct valid candidates the solver received.
    pub pool_size: usize,
    /// Product of the candidates per slot: how many loadouts exist before any aggregation.
    pub search_space: f64,
    /// Distinct aggregate states created across all the slots of the walks this call made.
    pub states_processed: u64,
    /// Ways of extending a state by one slot's candidate class that were considered.
    pub transitions_considered: u64,
    /// Transitions discarded because no completion could satisfy the query (or, in a walk fixed to
    /// one structure, that structure): a safe bound, never a guess. Classes the wanted compositions
    /// do not admit are not enumerated, so they are not counted here nor in the transitions.
    pub states_pruned: u64,
    /// Matches the canonical evaluator did not confirm. Always zero unless the two disagree on a
    /// floating-point tolerance boundary; such a result is never returned.
    pub oracle_rejections: u64,
    /// Slots without any candidate: no complete loadout exists while this is not empty.
    pub empty_slots: Vec<EquipmentSlot>,
}
impl SearchStats {
    fn absorb(&mut self, other: &SearchStats) {
        self.states_processed += other.states_processed;
        self.transitions_considered += other.transitions_considered;
        self.states_pruned += other.states_pruned;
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
    pub criteria: [i64; ORDER_WIDTH],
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
    criteria: [i64; ORDER_WIDTH],
    progression: [u8; MAX_ACTIVE],
    canonical: [(u16, u8, u8); MAX_ACTIVE],
    totals: [i64; MAX_DIMS],
}
/// The listing order of the Structural Combinations of a query (ascending): the best query vector
/// any of its loadouts reaches, then the canonical structural key. Nothing else takes part: not
/// stages, not reincarnated pieces, not the number of profiles or variants.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CombinationOrder {
    criteria: [i64; ORDER_WIDTH],
    structure: SKey,
}
/// A window of the Concrete Variants of one Stage Profile in their listing order.
#[derive(Debug, Clone, Serialize)]
pub struct VariantsWindow {
    /// Variants of the profile; exact when `complete`, otherwise at least this many.
    pub total: u64,
    /// The profile's state graph was examined completely (no work cap was reached).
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
    /// Every variant of the combination was accounted for (no work cap was reached).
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
    /// Every profile and variant was accounted for; otherwise counts and profiles are "at least".
    pub complete: bool,
    /// Concrete variants of all the profiles (exact when `complete`).
    pub variant_count: u64,
}
/// One page of Structural Combinations in their listing order (the best query vector each reaches,
/// then the canonical structural key).
#[derive(Debug, Clone, Serialize)]
pub struct CombinationPage {
    pub combinations: Vec<GeneratedCombination>,
    /// Structural Combinations in the ranking this page was taken from; exact when
    /// `order_complete`, otherwise those the ranking walk examined before its work cap.
    pub total_combinations: usize,
    /// Where to continue (inclusive): the canonical first loadout of the next combination in the
    /// listing order. `None` means every combination has been listed.
    pub next_cursor: Option<ManualEquipmentLoadout>,
    /// The ranking examined the whole query, so the order covers every combination. Otherwise it
    /// reached its work cap: combinations may be MISSING and the order shown is partial, not
    /// proven (a listed combination may still reach a better vector in the part not examined).
    pub order_complete: bool,
    pub stats: SearchStats,
}
impl CombinationPage {
    pub fn has_more(&self) -> bool {
        self.next_cursor.is_some()
    }
}

/// Work one walk may do before it reports an incomplete result: a cap on the distinct states it
/// creates (memory) and on the transitions it considers (time). The unit is the state-aggregation
/// solver's own, not M8's placements.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WorkCap {
    pub(crate) states: u64,
    pub(crate) transitions: u64,
}
/// The ranking walk covers the whole query. The whole catalogue needs a few thousand states;
/// reaching the cap makes the order cover only what was examined and says so (`order_complete`).
pub(crate) const RANK_CAP: WorkCap = WorkCap {
    states: 8_000_000,
    transitions: 80_000_000,
};
/// The walk of ONE structural combination (its profiles, their counts and dominance) or of ONE
/// profile (its window of variants). Far above what any structure needs; reaching it makes the
/// counts "at least" and says so.
pub(crate) const PROFILE_CAP: WorkCap = WorkCap {
    states: 4_000_000,
    transitions: 40_000_000,
};
/// Active bonuses a loadout can carry in a key: the array is larger than what six pieces can
/// activate in practice (at most one per threshold per set) to stay a plain bound.
const MAX_ACTIVE: usize = 6;
/// Active bonuses the evaluation of a single loadout can list (six sets, three thresholds).
const MAX_EVAL_ACTIVE: usize = 18;
pub(crate) const FIXED: f64 = 1e6;

pub(crate) struct Resolved {
    pub(crate) criterion: Criterion,
    /// The canonical stat id contributions carry.
    pub(crate) stat: StatId,
    /// `None`: the content has no such static contribution, so the criterion never matches.
    pub(crate) kind: Option<ContributionKind>,
}
/// Contributions of one candidate or one bonus to each criterion, and which criteria received any
/// contribution at all (a criterion nobody contributes to never matches).
pub(crate) struct Tally {
    pub(crate) values: Vec<f64>,
    pub(crate) mask: u32,
    /// Every aggregable (stat, kind) of the definitions, for telling variants apart.
    pub(crate) full: Vec<f64>,
}
pub(crate) type FullIndex = BTreeMap<(StatId, ContributionKind), usize>;
/// The per-criterion sums of aggregable entries of the criterion's stat and contribution type: the
/// Static Summary grouping rule, read over bare entries.
pub(crate) fn tally<'e>(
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
            if counts_toward(&e.stat_id, &kind, &c.stat, c.kind.as_ref()) {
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
    /// `tally.full` in fixed point (six decimals), for the exact dominance witness.
    full_fixed: Vec<i64>,
}
struct BonusData<'a> {
    bonus: &'a SetBonus,
    /// Where the bonus's stage sits in the progression (`progression_level`).
    level: u8,
    tally: Tally,
}
struct SetData<'a> {
    definition: &'a EquipmentSetDefinition,
    /// The set's stages in progression order (`available_stages`).
    stages: Vec<Stage>,
    /// Every bonus of the set at every stage, in the order `select_set_bonuses` iterates them.
    bonuses: Vec<BonusData<'a>>,
}
/// Bonuses one criterion can still gain from a set, per threshold: `up` is the best a threshold can
/// add (0 when it stays inactive) and `down` the worst; `ucum[k]` / `dcum[k]` add the thresholds
/// reached with `k` pieces.
struct SetBound {
    set: usize,
    ucum: [f64; DEPTH + 1],
    dcum: [f64; DEPTH + 1],
}
/// How a criterion's total is formed in THIS pool, derived from what the candidates and the bonuses
/// actually contribute to it (never from stat names).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CriterionClass {
    /// Nothing contributes to it: it can never match.
    None,
    /// Only set bonuses contribute: the total is decided by the stage histograms alone.
    BonusOnly,
    /// Only piece stats contribute: the total depends on which pieces fill the slots.
    DirectPiece,
    /// Piece stats and set bonuses both contribute.
    Hybrid,
}

/// Candidates of one slot that behave identically for the aggregate state: same cell and same
/// contribution to the criteria pieces feed. They stay distinct Concrete Variants; the class only
/// carries how many there are.
struct Class {
    cell: u16,
    set: u16,
    /// Contribution to the piece-fed criteria (`piece_criteria` order).
    values: Vec<f64>,
    mask: u32,
    /// How many candidates the class holds.
    mult: u64,
    /// The canonically first of them (candidate index in the slot).
    first: usize,
    /// Identity across all slots.
    gid: u32,
}

/// One way to extend a state by a slot: class index, how many candidates the class holds and the
/// canonically first of them.
type Transition = (usize, u64, usize);

/// The solver, prepared for one query over one candidate pool.
pub struct EquipmentSolver<'a> {
    definitions: &'a [&'a EquipmentSetDefinition],
    stats: &'a StatCatalogue,
    mode: MatchMode,
    /// The dimensions of the solver: the query's criteria (the first `filters`) and then the extra
    /// ones the sort keys read. Only the criteria take part in satisfaction and pruning.
    criteria: Vec<Resolved>,
    filters: usize,
    sort: SortPlan,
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
    /// `bound_at[c][set]`: index into `set_bounds[c]`, `u32::MAX` if the set cannot move it.
    bound_at: Vec<Vec<u32>>,
    /// Best and worst bonus gain `r` pieces on sets not yet placed can reach, per criterion.
    fresh_hi: Vec<[f64; DEPTH + 1]>,
    fresh_lo: Vec<[f64; DEPTH + 1]>,
    /// Global id of the first cell (set, stage) of each set: cell = `cell_base[set] + stage`.
    cell_base: Vec<usize>,
    cell_set: Vec<u16>,
    cell_stage: Vec<u16>,
    cell_rank: Vec<u8>,
    /// Criteria at least one candidate contributes to, in criterion order.
    piece_criteria: Vec<usize>,
    classes: [Vec<Class>; DEPTH],
    /// `by_set[depth][set]`: the classes of that set in the slot as transitions (class index,
    /// multiplicity, canonically first candidate), in class order.
    by_set: [Vec<Vec<Transition>>; DEPTH],
    /// The sets with at least one class in the slot, ascending.
    class_sets: [Vec<u16>; DEPTH],
    /// Candidate index -> class index, per slot.
    cand_class: [Vec<u32>; DEPTH],
    criterion_class: Vec<CriterionClass>,
    /// Every candidate's static contributions lie on the six-decimal grid, so the dominance
    /// witness can use exact integers. Otherwise dominance is reported unknown.
    witness_exact: bool,
    rank_cap: WorkCap,
    profile_cap: WorkCap,
    /// Ranking walks this solver ran (tests prove a page is expanded without another one).
    #[cfg(feature = "reference")]
    rank_calls: std::sync::atomic::AtomicU64,
    /// What the solver was built from, to rebuild the M8 reference in tests.
    #[cfg_attr(not(feature = "reference"), allow(dead_code))]
    origin: (GeneratorQuery, Vec<EquipmentSelection>),
    run: Option<progressive::Run>,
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

pub(crate) fn slack(a: f64, b: f64) -> f64 {
    1e-7 * (1.0 + a.abs() + b.abs())
}
/// The fixed-point value (six decimals) of a total: the identity of Stage Profiles.
pub(crate) fn fixed(v: f64) -> i64 {
    (v * FIXED).round() as i64
}
/// Whether `v` lies on the six-decimal grid (so its fixed-point image is exact).
pub(crate) fn on_grid(v: f64) -> bool {
    let scaled = v * FIXED;
    scaled.is_finite()
        && scaled.abs() < 1e15
        && (scaled - scaled.round()).abs() <= 1e-9 + 1e-15 * scaled.abs()
}

// -- Aggregate states ---------------------------------------------------------------------------

#[derive(Default, Clone, Copy)]
pub(crate) struct Fx(u64);
impl Fx {
    #[inline]
    fn add(&mut self, w: u64) {
        self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}
impl Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.add(u64::from(*b));
        }
    }
    fn write_u8(&mut self, i: u8) {
        self.add(u64::from(i));
    }
    fn write_u16(&mut self, i: u16) {
        self.add(u64::from(i));
    }
    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
}
pub(crate) type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

/// The state after some slots: the sorted multiset of the cells (set, stage) of the pieces placed
/// (padded with `u16::MAX`) and the interned sums of the piece-fed criteria.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct DpKey {
    cells: [u16; DEPTH],
    sums: u32,
}
const NO_CELL: u16 = u16::MAX;
/// What the walk knows about a state: how many concrete placements collapse into it and the
/// canonically first of them (as candidate indices; slots not yet placed hold 0).
#[derive(Clone, Copy)]
struct Payload {
    count: u64,
    first: [u16; DEPTH],
}
type Layer = FxMap<DpKey, Payload>;

fn add_cell(cells: &[u16; DEPTH], id: u16) -> [u16; DEPTH] {
    let mut out = *cells;
    let mut at = 0;
    while at < DEPTH && out[at] < id {
        at += 1;
    }
    let mut j = DEPTH - 1;
    while j > at {
        out[j] = out[j - 1];
        j -= 1;
    }
    out[at] = id;
    out
}

/// Interned running sums of the piece-fed criteria (`f64`, compared by bits) with their touched
/// mask. Adding a candidate's values is memoized per (sums, class).
struct Sums {
    width: usize,
    ids: FxMap<Vec<u64>, u32>,
    entries: Vec<(Vec<f64>, u32)>,
    next: FxMap<(u32, u32), u32>,
}
impl Sums {
    fn new(width: usize) -> Self {
        let mut sums = Self {
            width,
            ids: FxMap::default(),
            entries: vec![],
            next: FxMap::default(),
        };
        sums.intern(vec![0.0; width], 0);
        sums
    }
    fn intern(&mut self, values: Vec<f64>, mask: u32) -> u32 {
        let mut key = Vec::with_capacity(values.len() + 1);
        key.push(u64::from(mask));
        key.extend(values.iter().map(|v| v.to_bits()));
        if let Some(id) = self.ids.get(&key) {
            return *id;
        }
        let id = self.entries.len() as u32;
        self.entries.push((values, mask));
        self.ids.insert(key, id);
        id
    }
    /// The sums after one more piece, added in slot order exactly as M8 added them.
    fn after(&mut self, id: u32, class: &Class) -> u32 {
        if self.width == 0 {
            return id;
        }
        if let Some(next) = self.next.get(&(id, class.gid)) {
            return *next;
        }
        let (values, mask) = &self.entries[id as usize];
        let added: Vec<f64> = values
            .iter()
            .zip(&class.values)
            .map(|(a, b)| a + b)
            .collect();
        let mask = mask | class.mask;
        let next = self.intern(added, mask);
        self.next.insert((id, class.gid), next);
        next
    }
}

/// `select_set_bonuses` memoized per set and stage histogram: the bonuses a set grants for the
/// stages of its pieces. The choice itself is always `select_set_bonuses` (the rule of the builder,
/// the Ninja Build and the generator); this only avoids repeating it.
struct SetMemo {
    index: Vec<FxMap<u64, usize>>,
    store: Vec<Vec<Vec<usize>>>,
}
impl SetMemo {
    fn new(sets: usize) -> Self {
        Self {
            index: (0..sets).map(|_| FxMap::default()).collect(),
            store: vec![vec![]; sets],
        }
    }
    /// The slot in `store[set]` holding the bonuses (indices into the set's `bonuses`) for pieces at
    /// the given stage positions (sorted).
    fn resolve(
        &mut self,
        solver: &EquipmentSolver<'_>,
        set: usize,
        positions: &[u16],
    ) -> Solved<usize> {
        let key = positions.iter().try_fold(0u64, |k, p| {
            (*p < 255).then(|| (k << 8) | (u64::from(*p) + 1))
        });
        if let Some(slot) = key.and_then(|k| self.index[set].get(&k).copied()) {
            return Ok(slot);
        }
        let data = &solver.sets[set];
        let stages: Vec<Stage> = positions
            .iter()
            .map(|p| data.stages[*p as usize].clone())
            .collect();
        let picked = select_set_bonuses(data.definition, &stages)?
            .into_iter()
            .map(|b| {
                data.bonuses
                    .iter()
                    .position(|x| std::ptr::eq(x.bonus, b))
                    .ok_or_else(|| GeneratorError::Evaluation("Unknown selected bonus".into()))
            })
            .collect::<Solved<Vec<_>>>()?;
        self.store[set].push(picked);
        let slot = self.store[set].len() - 1;
        if let Some(k) = key {
            self.index[set].insert(k, slot);
        }
        Ok(slot)
    }
}

/// What the solver knows about a complete loadout: exact totals and the bonuses it activates.
struct Final {
    totals: [f64; MAX_DIMS],
    mask: u32,
    /// Active bonuses as (set index, bonus index).
    active: [(u16, u16); MAX_EVAL_ACTIVE],
    active_len: usize,
}
impl Final {
    fn active(&self) -> &[(u16, u16)] {
        &self.active[..self.active_len]
    }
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
    /// One per dimension: the criteria, then the extra ones the sort keys read (fixed point, six
    /// decimals); `NO_TOTAL` when nothing contributed.
    totals: [i64; MAX_DIMS],
}
/// Pieces per set a structural combination asks for, indexed by set.
fn target_of(structure: &SKey, sets: usize) -> Vec<u8> {
    let mut target = vec![0u8; sets];
    for (set, pieces) in structure.iter().filter(|(set, _)| *set != u16::MAX) {
        target[*set as usize] = *pieces;
    }
    target
}

/// The Structural Combinations of a query in listing order, from one ranking walk.
struct Ranking {
    order: Vec<(CombinationOrder, [usize; DEPTH])>,
    /// The walk examined the whole query (it did not reach its cap).
    complete: bool,
    stats: SearchStats,
}

/// One Structural Combination of a ranking, reduced to what a page needs: its structure (to expand
/// it) and its canonical first loadout (as candidate indices, to confirm it and to name the cursor).
/// The query vector only decided the position in the listing order, which the position in the
/// ranking already carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RankedStructure {
    structure: SKey,
    first: [u16; DEPTH],
}
impl RankedStructure {
    fn path(&self) -> [usize; DEPTH] {
        self.first.map(usize::from)
    }
}
/// The Structural Combinations of a query in listing order, as one ranking walk found them, kept
/// compactly so that any page can be expanded from it without walking again. It is plain data
/// (never mutated after `EquipmentSolver::rank`) and only means something to a solver built from
/// the same query, pool and definitions, which `combinations_slice` checks.
#[derive(Debug, Clone)]
pub struct StructuralRanking {
    entries: Vec<RankedStructure>,
    complete: bool,
    stats: SearchStats,
    /// Candidates per slot of the solver that ranked: the indices in `entries` are into them.
    shape: [usize; DEPTH],
}
impl StructuralRanking {
    /// How many Structural Combinations the ranking holds (all of the query's when `is_complete`,
    /// otherwise those the walk examined before its work cap).
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// The walk examined the whole query: the order covers every combination.
    pub fn is_complete(&self) -> bool {
        self.complete
    }
    /// The work the ranking walk did (states, transitions, pool and empty slots).
    pub fn stats(&self) -> &SearchStats {
        &self.stats
    }
    /// Bytes kept per Structural Combination.
    pub const fn bytes_per_entry() -> usize {
        std::mem::size_of::<RankedStructure>()
    }
}
/// A run of consecutive Structural Combinations of a ranking, expanded.
#[derive(Debug, Clone)]
pub struct CombinationSlice {
    /// In listing order; a structure whose profiles the canonical evaluator confirms none of (in
    /// practice never) is left out.
    pub combinations: Vec<GeneratedCombination>,
    /// Only the work of expanding this slice.
    pub stats: SearchStats,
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
        Self::new_sorted(query, &[], pool, definitions, stats)
    }
    /// The same, listing the results in the order of `sort` (see `sort_order`). The sort never
    /// changes which loadouts satisfy the query, only how they are listed; with no keys it is
    /// exactly `new`.
    pub fn new_sorted(
        query: &GeneratorQuery,
        sort: &[SortKey],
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
        let mut criteria = query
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
        let filters = criteria.len();
        let sort_plan = SortPlan::resolve(sort, &mut criteria, &kinds, stats)?;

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
                    tally: tally(&criteria, &full_index, ledger.iter().map(|c| &c.entry)),
                });
            }
            sets.push(SetData {
                definition,
                stages: available_stages(definition)?,
                bonuses,
            });
        }
        if sets.len() >= NO_CELL as usize {
            return Err(GeneratorError::Evaluation("Too many equipment sets".into()));
        }

        let mut cell_base = vec![];
        let (mut cell_set, mut cell_stage, mut cell_rank) = (vec![], vec![], vec![]);
        for (set, data) in sets.iter().enumerate() {
            cell_base.push(cell_set.len());
            for (stage, label) in data.stages.iter().enumerate() {
                cell_set.push(set as u16);
                cell_stage.push(stage as u16);
                cell_rank.push(equipment_stage_rank(label)?.min(u32::from(u8::MAX)) as u8);
            }
        }
        if cell_set.len() >= NO_CELL as usize {
            return Err(GeneratorError::Evaluation("Too many set stages".into()));
        }

        let mut slots: [Vec<Candidate>; DEPTH] = std::array::from_fn(|_| vec![]);
        let mut witness_exact = true;
        for ((set_id, piece_id, _), (slot, selection)) in &unique {
            let set = set_ids.iter().position(|id| *id == set_id).unwrap();
            let definition = sets[set].definition;
            let values = definition
                .piece_stats_at(piece_id, &selection.stage)
                .ok_or_else(|| GeneratorError::Evaluation("Piece stats unavailable".into()))?;
            let mut out = EvaluationResult::default();
            piece_stats(&definition.id, &owner, piece_id, values, &mut out);
            let stage = sets[set]
                .stages
                .iter()
                .position(|s| *s == selection.stage)
                .ok_or_else(|| GeneratorError::Evaluation("Stage unavailable".into()))?;
            let depth = SLOTS.iter().position(|s| s == slot).unwrap();
            let t = tally(&criteria, &full_index, out.ledger.iter());
            witness_exact &= t.full.iter().all(|v| on_grid(*v));
            let full_fixed = t.full.iter().map(|v| fixed(*v)).collect();
            slots[depth].push(Candidate {
                selection: selection.clone(),
                set,
                stage,
                rank: equipment_stage_rank(&selection.stage)?.min(u32::from(u8::MAX)) as u8,
                tally: t,
                full_fixed,
            });
        }
        if slots.iter().any(|s| s.len() >= NO_CELL as usize) {
            return Err(GeneratorError::Evaluation(
                "Too many candidates in a slot".into(),
            ));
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
        let mut set_bounds: Vec<Vec<SetBound>> = vec![];
        let mut bound_at: Vec<Vec<u32>> = vec![];
        let mut fresh_hi = vec![];
        let mut fresh_lo = vec![];
        // The sort dimensions are exempt from the pruning bounds: they never decide validity.
        for c in 0..filters {
            let mut bounds = vec![];
            for (set, data) in sets.iter().enumerate() {
                let (mut up, mut down) = ([0.0f64; 3], [0.0f64; 3]);
                for b in &data.bonuses {
                    if let Some(t) = EQUIPMENT_THRESHOLDS
                        .iter()
                        .position(|t| *t == b.bonus.required_pieces)
                    {
                        up[t] = up[t].max(b.tally.values[c]);
                        down[t] = down[t].min(b.tally.values[c]);
                    }
                }
                if up != [0.0; 3] || down != [0.0; 3] {
                    let (mut ucum, mut dcum) = ([0.0; DEPTH + 1], [0.0; DEPTH + 1]);
                    for k in 0..=DEPTH {
                        for (t, threshold) in EQUIPMENT_THRESHOLDS.iter().enumerate() {
                            if *threshold <= k {
                                ucum[k] += up[t];
                                dcum[k] += down[t];
                            }
                        }
                    }
                    bounds.push(SetBound { set, ucum, dcum });
                }
            }
            // The best a group of pieces can gain on a set not placed yet, and partitions of the
            // remaining pieces into such groups (unbounded reuse of the best set: a relaxation).
            let (mut g_hi, mut g_lo) = ([0.0f64; DEPTH + 1], [0.0f64; DEPTH + 1]);
            for j in 1..=DEPTH {
                g_hi[j] = bounds.iter().map(|b| b.ucum[j]).fold(0.0, f64::max);
                g_lo[j] = bounds.iter().map(|b| b.dcum[j]).fold(0.0, f64::min);
            }
            let (mut f_hi, mut f_lo) = ([0.0f64; DEPTH + 1], [0.0f64; DEPTH + 1]);
            for r in 1..=DEPTH {
                for j in 1..=r {
                    f_hi[r] = f_hi[r].max(g_hi[j] + f_hi[r - j]);
                    f_lo[r] = f_lo[r].min(g_lo[j] + f_lo[r - j]);
                }
            }
            let mut at = vec![u32::MAX; sets.len()];
            for (i, b) in bounds.iter().enumerate() {
                at[b.set] = i as u32;
            }
            set_bounds.push(bounds);
            bound_at.push(at);
            fresh_hi.push(f_hi);
            fresh_lo.push(f_lo);
        }

        // Criteria classes from what really contributes.
        let piece_mask = slots
            .iter()
            .flatten()
            .fold(0u32, |mask, cand| mask | cand.tally.mask);
        let bonus_mask = sets
            .iter()
            .flat_map(|s| &s.bonuses)
            .fold(0u32, |mask, b| mask | b.tally.mask);
        let criterion_class: Vec<CriterionClass> = (0..n)
            .map(
                |c| match (piece_mask & (1 << c) != 0, bonus_mask & (1 << c) != 0) {
                    (false, false) => CriterionClass::None,
                    (false, true) => CriterionClass::BonusOnly,
                    (true, false) => CriterionClass::DirectPiece,
                    (true, true) => CriterionClass::Hybrid,
                },
            )
            .collect();
        let piece_criteria: Vec<usize> = (0..n).filter(|c| piece_mask & (1 << c) != 0).collect();

        // Fold the candidates of each slot into classes.
        let mut classes: [Vec<Class>; DEPTH] = std::array::from_fn(|_| vec![]);
        let mut cand_class: [Vec<u32>; DEPTH] = std::array::from_fn(|_| vec![]);
        let mut gid = 0u32;
        for depth in 0..DEPTH {
            let mut seen: HashMap<(u16, u32, Vec<u64>), usize> = HashMap::new();
            for (index, cand) in slots[depth].iter().enumerate() {
                let cell = (cell_base[cand.set] + cand.stage) as u16;
                let values: Vec<f64> = piece_criteria
                    .iter()
                    .map(|c| cand.tally.values[*c])
                    .collect();
                let key = (
                    cell,
                    cand.tally.mask,
                    values.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                );
                let class = *seen.entry(key).or_insert_with(|| {
                    classes[depth].push(Class {
                        cell,
                        set: cand.set as u16,
                        values,
                        mask: cand.tally.mask,
                        mult: 0,
                        first: index,
                        gid,
                    });
                    gid += 1;
                    classes[depth].len() - 1
                });
                classes[depth][class].mult += 1;
                cand_class[depth].push(class as u32);
            }
        }

        let mut by_set: [Vec<Vec<Transition>>; DEPTH] =
            std::array::from_fn(|_| vec![vec![]; sets.len()]);
        let mut class_sets: [Vec<u16>; DEPTH] = std::array::from_fn(|_| vec![]);
        for depth in 0..DEPTH {
            for (index, class) in classes[depth].iter().enumerate() {
                by_set[depth][usize::from(class.set)].push((index, class.mult, class.first));
            }
            class_sets[depth] = (0..sets.len())
                .filter(|set| !by_set[depth][*set].is_empty())
                .map(|set| set as u16)
                .collect();
        }

        Ok(Self {
            definitions,
            stats,
            mode: query.match_mode,
            criteria,
            filters,
            sort: sort_plan,
            compositions,
            sets,
            pool_size: unique.len(),
            slots,
            suffix_max,
            suffix_min,
            set_bounds,
            bound_at,
            fresh_hi,
            fresh_lo,
            cell_base,
            cell_set,
            cell_stage,
            cell_rank,
            piece_criteria,
            classes,
            by_set,
            class_sets,
            cand_class,
            criterion_class,
            witness_exact,
            rank_cap: RANK_CAP,
            profile_cap: PROFILE_CAP,
            #[cfg(feature = "reference")]
            rank_calls: std::sync::atomic::AtomicU64::new(0),
            origin: (query.clone(), pool.to_vec()),
            run: None,
        })
    }

    /// Lowers the work the ranking walk of the combinations may do (distinct states created and
    /// transitions considered); the order then covers only what was examined and `order_complete`
    /// is false. For tests; the default already exceeds anything the catalogue needs.
    pub fn with_rank_caps(mut self, states: u64, transitions: u64) -> Self {
        self.rank_cap = WorkCap {
            states: states.max(1),
            transitions: transitions.max(1),
        };
        self
    }
    /// Lowers the work the walk of one combination or one profile may do; the profiles, counts and
    /// windows of a structure that needs more are then reported as "at least". For tests.
    pub fn with_profile_caps(mut self, states: u64, transitions: u64) -> Self {
        self.profile_cap = WorkCap {
            states: states.max(1),
            transitions: transitions.max(1),
        };
        self
    }
    pub fn pool_size(&self) -> usize {
        self.pool_size
    }
    /// How many distinct sets have candidates in the pool.
    pub fn set_count(&self) -> usize {
        self.sets.len()
    }
    /// How many complete loadouts the pool can form, before any aggregation.
    pub fn search_space(&self) -> f64 {
        self.slots.iter().map(|s| s.len() as f64).product()
    }
    /// How each criterion's total is formed in this pool, in query order.
    pub fn criterion_classes(&self) -> &[CriterionClass] {
        &self.criterion_class[..self.filters]
    }
    /// The sets (by id, in solver order) whose classes the DP would try for slot `depth` (0 the
    /// weapon, 5 the belt) from a state that holds `present` pieces per set: only the sets the
    /// wanted compositions still admit and that have a candidate in that slot. For tests.
    #[doc(hidden)]
    pub fn admissible_sets(&self, depth: usize, present: &[(&str, u8)]) -> Vec<String> {
        let at = |id: &str| {
            self.sets
                .iter()
                .position(|s| s.definition.id.to_string() == id)
                .unwrap_or_else(|| panic!("set {id} is not in the pool"))
        };
        let placed: Vec<(u16, u8)> = present.iter().map(|(id, n)| (at(id) as u16, *n)).collect();
        let mut classes = vec![];
        if self.compositions.is_empty() {
            for set in &self.class_sets[depth] {
                classes.extend_from_slice(&self.by_set[depth][usize::from(*set)]);
            }
        } else {
            self.admissible(depth, &placed, &mut classes);
        }
        let mut sets: Vec<usize> = classes
            .iter()
            .map(|(class, _, _)| usize::from(self.classes[depth][*class].set))
            .collect();
        sets.sort_unstable();
        sets.dedup();
        sets.into_iter()
            .map(|set| self.sets[set].definition.id.to_string())
            .collect()
    }
    /// The M8 placement-first solver over the same query and pool: the test oracle.
    #[cfg(feature = "reference")]
    pub fn reference(&self) -> Solved<super::equipment_generator_reference::ReferenceSolver<'a>> {
        super::equipment_generator_reference::ReferenceSolver::new(
            &self.origin.0,
            &self.origin.1,
            self.definitions,
            self.stats,
        )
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

    /// The Structural Combinations of the query in their listing order, `limit` of them from
    /// `cursor` (inclusive), each with all its Stage Profiles in their own listing order.
    ///
    /// The order needs every combination's best query vector, so one aggregation over the six slots
    /// first finds each structure (by its canonical first loadout) and the best vector any of its
    /// loadouts reaches (`rank_structures`); no concrete loadout is visited. Combinations sort by
    /// that vector and then by their canonical key. The cursor is a complete loadout, the canonical
    /// first one of the next combination, so continuing never repeats or skips one, however the
    /// pages are cut. Only the combinations of the page are expanded into their profiles and counts.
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
        let ranking = self.rank()?;
        let mut stats = ranking.stats.clone();
        let mut at = match cursor {
            None => 0,
            Some(cursor) => {
                let path = self
                    .path_of(cursor)
                    .map_err(GeneratorError::InvalidCursor)?;
                let structure = self.skey(&path);
                ranking
                    .entries
                    .iter()
                    .position(|entry| entry.structure == structure)
                    .ok_or_else(|| {
                        GeneratorError::InvalidCursor(
                            "The cursor does not belong to a combination of this query".into(),
                        )
                    })?
            }
        };
        let mut combinations = vec![];
        while at < ranking.entries.len() && combinations.len() < limit {
            let (combination, rejected, work) =
                self.build_combination(&ranking.entries[at].structure)?;
            stats.oracle_rejections += rejected;
            stats.absorb(&work);
            combinations.extend(combination);
            at += 1;
        }
        // The next combination that has a result the canonical evaluator confirms.
        let mut next_cursor = None;
        while let Some(entry) = ranking.entries.get(at) {
            let first = entry.path();
            if self.confirm(&first)?.is_some() {
                next_cursor = Some(self.loadout_of(&first));
                break;
            }
            stats.oracle_rejections += 1;
            at += 1;
        }
        Ok(CombinationPage {
            total_combinations: ranking.entries.len(),
            combinations,
            next_cursor,
            order_complete: ranking.complete,
            stats,
        })
    }

    /// The ranking walk of the query, kept compactly (`StructuralRanking`). This is the whole cost
    /// of finding and ordering the Structural Combinations: pages are then expanded from it by
    /// `combinations_slice` without walking again. The walk, its work cap and its order are the
    /// ones `combinations_page` always used.
    /// The same ranking, but only when the whole query fit in the work cap: `None` when it did not,
    /// instead of the partial one `rank` would keep. A sorted listing uses it so that an order that
    /// needs more work than the cap allows is reported rather than silently dropping combinations
    /// (an order must never change which results are listed).
    pub fn rank_exact(&self) -> Solved<Option<StructuralRanking>> {
        let raw = self.rank_structures(true)?;
        if !raw.complete {
            return Ok(None);
        }
        Ok(Some(self.compact(raw)))
    }
    pub fn rank(&self) -> Solved<StructuralRanking> {
        let raw = self.rank_structures(false)?;
        Ok(self.compact(raw))
    }
    fn compact(&self, raw: Ranking) -> StructuralRanking {
        let mut entries: Vec<RankedStructure> = raw
            .order
            .iter()
            .map(|(order, first)| RankedStructure {
                structure: order.structure,
                first: first.map(|candidate| candidate as u16),
            })
            .collect();
        entries.shrink_to_fit();
        StructuralRanking {
            entries,
            complete: raw.complete,
            stats: raw.stats,
            shape: self.shape(),
        }
    }

    /// The Structural Combinations at positions `start..end` of a ranking made by `rank`, each with
    /// all its Stage Profiles in their own listing order. It never ranks again.
    pub fn combinations_slice(
        &self,
        ranking: &StructuralRanking,
        start: usize,
        end: usize,
    ) -> Solved<CombinationSlice> {
        if ranking.shape != self.shape() {
            return Err(GeneratorError::InvalidCursor(
                "The ranking belongs to another query or pool".into(),
            ));
        }
        let end = end.min(ranking.entries.len());
        let mut stats = SearchStats::default();
        let mut combinations = vec![];
        for entry in ranking.entries.get(start..end).unwrap_or(&[]) {
            let (combination, rejected, work) = self.build_combination(&entry.structure)?;
            stats.oracle_rejections += rejected;
            stats.absorb(&work);
            combinations.extend(combination);
        }
        Ok(CombinationSlice {
            combinations,
            stats,
        })
    }

    /// Candidates per slot: what the candidate indices of a ranking refer to.
    fn shape(&self) -> [usize; DEPTH] {
        std::array::from_fn(|depth| self.slots[depth].len())
    }

    /// Ranking walks this solver ran. For tests.
    #[cfg(feature = "reference")]
    pub fn rank_calls(&self) -> u64 {
        self.rank_calls.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// One aggregation over every loadout of the query: the Structural Combinations it finds, each
    /// with its canonical first loadout and the best query vector any of its loadouts reaches, in
    /// listing order. When the work cap is reached the walk continues slot-candidate by
    /// slot-candidate (canonical order) and keeps only what it completed: `complete` is false.
    fn rank_structures(&self, exact_only: bool) -> Solved<Ranking> {
        #[cfg(feature = "reference")]
        self.rank_calls
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stats = self.initial_stats();
        if !stats.empty_slots.is_empty() {
            return Ok(Ranking {
                order: vec![],
                complete: true,
                stats,
            });
        }
        let mut dp = Dp::new(self, self.rank_cap, stats);
        let mut ranked: FxMap<SKey, ([u16; DEPTH], [i64; ORDER_WIDTH])> = FxMap::default();
        let whole = dp.forward(None, None, false)?;
        let complete = if whole.complete {
            dp.collect_ranked(&whole.finals, &mut ranked)?;
            true
        } else if exact_only {
            false
        } else {
            dp.restart_budget();
            for candidate in 0..self.slots[0].len() {
                let part = dp.forward(None, Some(candidate), false)?;
                if !part.complete {
                    break;
                }
                dp.collect_ranked(&part.finals, &mut ranked)?;
            }
            false
        };
        let mut order: Vec<(CombinationOrder, [usize; DEPTH])> = ranked
            .into_iter()
            .map(|(structure, (first, criteria))| {
                (
                    CombinationOrder {
                        criteria,
                        structure,
                    },
                    first.map(usize::from),
                )
            })
            .collect();
        order.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        Ok(Ranking {
            order,
            complete,
            stats: dp.stats,
        })
    }

    /// A window of the Concrete Variants of one Stage Profile in their listing order
    /// (`VariantOrder`, then the canonical key): `limit` variants from position `offset`.
    ///
    /// Nothing is enumerated to reach it. The profile's state graph (a few states per slot) is
    /// indexed backwards: for every state, how many completions end in the profile, per listing
    /// group (the distinct `VariantOrder`s: criteria totals are equal inside a profile and stage
    /// advancement has few distinct values). That gives the total, and the window is unranked by
    /// descending the graph in canonical order and skipping whole branches by their counts. Only the
    /// window's loadouts (at most `limit`) are evaluated by the canonical evaluator. Nothing is
    /// deduplicated or ranked by anything the query did not ask for.
    pub fn variants_window(
        &self,
        profile: &StageProfileKey,
        offset: usize,
        limit: usize,
    ) -> Solved<VariantsWindow> {
        if limit == 0 {
            return Err(GeneratorError::InvalidLimit(
                "A page needs at least one result".into(),
            ));
        }
        let key = self.profile_ikey(profile)?;
        let stats = self.initial_stats();
        let empty = |stats: SearchStats| VariantsWindow {
            total: 0,
            complete: true,
            offset,
            solutions: vec![],
            stats,
        };
        if !stats.empty_slots.is_empty() {
            return Ok(empty(stats));
        }
        let target = target_of(&key.structure, self.sets.len());
        let mut dp = Dp::new(self, self.profile_cap, stats);
        // The graphs examined: the whole structure, or (cap reached) the completed leading parts.
        let mut graphs: Vec<Graph> = vec![];
        let whole = dp.forward(Some(&target), None, true)?;
        let complete = if whole.complete {
            graphs.push(Graph::new(whole.layers, None));
            true
        } else {
            dp.restart_budget();
            for candidate in 0..self.slots[0].len() {
                let part = dp.forward(Some(&target), Some(candidate), true)?;
                if !part.complete {
                    break;
                }
                graphs.push(Graph::new(part.layers, Some(candidate)));
            }
            false
        };
        // Which final states are the profile's, and their listing group.
        let mut groups: BTreeMap<[u8; DEPTH], usize> = BTreeMap::new();
        for graph in &graphs {
            for fkey in graph.layers[DEPTH].keys() {
                if dp.belongs(fkey, &key)? {
                    groups.entry(self.group_of(&fkey.cells)).or_insert(0);
                }
            }
        }
        for (index, (_, slot)) in groups.iter_mut().enumerate() {
            *slot = index;
        }
        let group_count = groups.len();
        if group_count == 0 {
            return Ok(VariantsWindow {
                total: 0,
                complete,
                offset,
                solutions: vec![],
                stats: dp.stats,
            });
        }
        let mut totals = vec![0u64; group_count];
        for graph in &mut graphs {
            dp.index_graph(graph, &key, &groups, &mut totals)?;
        }
        let total: u64 = totals.iter().sum();
        // Which part of each group lies in [offset, offset + limit).
        let (from, to) = (offset as u64, (offset as u64).saturating_add(limit as u64));
        let mut picked: Vec<[usize; DEPTH]> = vec![];
        let mut before = 0u64;
        for (group, n) in totals.iter().enumerate() {
            let (start, end) = (before, before + n);
            before = end;
            let (lo, hi) = (from.max(start), to.min(end));
            if lo >= hi {
                continue;
            }
            let (mut skip, mut take) = (lo - start, (hi - lo) as usize);
            for graph in &graphs {
                if take == 0 {
                    break;
                }
                let here = graph.root(group);
                if skip >= here {
                    skip -= here;
                    continue;
                }
                dp.extract(graph, group, &mut skip, &mut take, &mut picked)?;
                skip = 0;
            }
        }
        let mut stats = dp.stats;
        let mut solutions = vec![];
        for path in picked {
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
        let mut memo = SetMemo::new(self.sets.len());
        let mut key = |loadout: &ManualEquipmentLoadout| -> Solved<(VariantOrder, [usize; DEPTH])> {
            let path = self
                .path_of(loadout)
                .map_err(GeneratorError::InvalidCursor)?;
            let eval = self.path_eval(&mut memo, &path)?;
            Ok((self.order_of(&path, &eval), path))
        };
        Ok(key(a)?.cmp(&key(b)?))
    }
    /// The query vector of totals (fixed point, six decimals; `None`: nothing contributed): one
    /// entry per criterion in the order defined, smaller is listed first. `>=`/`>` prefer the larger
    /// total (negated), `<=`/`<` the smaller, `=` states no preference (0) and a criterion nothing
    /// contributed to comes last. Match ALL and ANY decide which loadouts exist at all; they never
    /// weight a criterion.
    fn query_vector(&self, total: impl Fn(usize) -> Option<i64>) -> [i64; ORDER_WIDTH] {
        let mut vector = [0i64; ORDER_WIDTH];
        // The sort keys first, then the criteria exactly as they always ordered the listing.
        let keys = self.sort.len();
        self.sort.fill(&mut vector[..keys], &total);
        for (i, resolved) in self.criteria[..self.filters].iter().enumerate() {
            let i_at = keys + i;
            vector[i_at] = match total(i) {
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
    fn eval_vector(&self, eval: &Final) -> [i64; ORDER_WIDTH] {
        self.query_vector(|i| (eval.mask & (1 << i) != 0).then(|| fixed(eval.totals[i])))
    }
    /// The `VariantOrder` of a complete loadout.
    fn order_of(&self, path: &[usize; DEPTH], eval: &Final) -> VariantOrder {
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
    /// The listing group (`VariantOrder::stages`) of a state's cells.
    fn group_of(&self, cells: &[u16; DEPTH]) -> [u8; DEPTH] {
        let mut stages = [0u8; DEPTH];
        for (stage, cell) in stages.iter_mut().zip(cells) {
            *stage = u8::MAX - self.cell_rank[*cell as usize];
        }
        stages.sort_unstable();
        stages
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
        let mut memo = SetMemo::new(self.sets.len());
        let eval = self.path_eval(&mut memo, &path)?;
        Ok((0..self.filters)
            .map(|i| (eval.mask & (1 << i) != 0).then_some(eval.totals[i]))
            .collect())
    }
    /// The Stage Profile a loadout of this pool belongs to for this query (whether or not it
    /// satisfies the query). Public so tests can check the identity rules directly.
    pub fn profile_of(&self, loadout: &ManualEquipmentLoadout) -> Solved<StageProfileKey> {
        let path = self
            .path_of(loadout)
            .map_err(GeneratorError::InvalidCursor)?;
        let mut memo = SetMemo::new(self.sets.len());
        let eval = self.path_eval(&mut memo, &path)?;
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
    /// The cells of a concrete path.
    fn cells_of(&self, path: &[usize; DEPTH]) -> [u16; DEPTH] {
        let mut cells = [NO_CELL; DEPTH];
        for (slot, index) in self.slots.iter().zip(path) {
            let cand = &slot[*index];
            cells = add_cell(&cells, (self.cell_base[cand.set] + cand.stage) as u16);
        }
        cells
    }

    /// Exact totals of a complete loadout given as a path: piece sums added in slot order, then
    /// the bonuses `select_set_bonuses` grants for the stage histogram of each set.
    fn path_eval(&self, memo: &mut SetMemo, path: &[usize; DEPTH]) -> Solved<Final> {
        let n = self.criteria.len();
        let mut piece = [0.0f64; MAX_DIMS];
        let mut mask = 0;
        for (slot, index) in self.slots.iter().zip(path) {
            let cand = &slot[*index];
            for (total, v) in piece[..n].iter_mut().zip(&cand.tally.values) {
                *total += v;
            }
            mask |= cand.tally.mask;
        }
        self.finish(memo, &self.cells_of(path), &piece, mask)
    }
    /// Totals, mask and active bonuses of a complete state: its piece sums plus, set by set in set
    /// order, the bonuses of each stage histogram (bonus by bonus, each added to every criterion).
    fn finish(
        &self,
        memo: &mut SetMemo,
        cells: &[u16; DEPTH],
        piece: &[f64; MAX_DIMS],
        pmask: u32,
    ) -> Solved<Final> {
        let n = self.criteria.len();
        let mut done = Final {
            totals: *piece,
            mask: pmask,
            active: [(0, 0); MAX_EVAL_ACTIVE],
            active_len: 0,
        };
        let mut start = 0;
        while start < DEPTH && cells[start] != NO_CELL {
            let set = self.cell_set[cells[start] as usize] as usize;
            let mut end = start;
            let mut positions = [0u16; DEPTH];
            while end < DEPTH
                && cells[end] != NO_CELL
                && self.cell_set[cells[end] as usize] as usize == set
            {
                positions[end - start] = self.cell_stage[cells[end] as usize];
                end += 1;
            }
            let slot = memo.resolve(self, set, &positions[..end - start])?;
            for &b in &memo.store[set][slot] {
                let t = &self.sets[set].bonuses[b].tally;
                for (total, v) in done.totals[..n].iter_mut().zip(&t.values) {
                    *total += v;
                }
                done.mask |= t.mask;
                if done.active_len < MAX_EVAL_ACTIVE {
                    done.active[done.active_len] = (set as u16, b as u16);
                }
                done.active_len += 1;
            }
            start = end;
        }
        if done.active_len > MAX_EVAL_ACTIVE {
            return Err(GeneratorError::Evaluation(
                "A loadout activates more bonuses than the sets can grant".into(),
            ));
        }
        Ok(done)
    }
    /// The structural combination of a complete loadout in set indices: the sets it uses and the
    /// pieces of each, by set index (sets are indexed by id, so this is canonical whatever order
    /// the sets or slots were visited in).
    fn skey(&self, path: &[usize; DEPTH]) -> SKey {
        self.skey_of_cells(&self.cells_of(path))
    }
    fn skey_of_cells(&self, cells: &[u16; DEPTH]) -> SKey {
        let mut key: SKey = [(u16::MAX, 0); DEPTH];
        let mut used = 0;
        for cell in cells.iter().take_while(|c| **c != NO_CELL) {
            let set = self.cell_set[*cell as usize];
            if used > 0 && key[used - 1].0 == set {
                key[used - 1].1 += 1;
            } else {
                key[used] = (set, 1);
                used += 1;
            }
        }
        key
    }
    /// The Stage Profile of a complete loadout in set and bonus indices (no strings, no heap: it
    /// is hashed once per final state).
    fn pkey(&self, structure: SKey, eval: &Final) -> Solved<PKey> {
        if eval.active_len > MAX_ACTIVE {
            return Err(GeneratorError::Evaluation(
                "A loadout activates more bonuses than the sets can grant".into(),
            ));
        }
        let mut active = [(u16::MAX, u16::MAX); MAX_ACTIVE];
        active[..eval.active_len].copy_from_slice(eval.active());
        active[..eval.active_len].sort_by_key(|(set, b)| {
            (
                *set,
                self.sets[*set as usize].bonuses[*b as usize]
                    .bonus
                    .required_pieces,
            )
        });
        let mut totals = [NO_TOTAL; MAX_DIMS];
        for (i, v) in eval.totals[..self.criteria.len()].iter().enumerate() {
            if eval.mask & (1 << i) != 0 {
                totals[i] = fixed(*v);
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
        let mut totals = [NO_TOTAL; MAX_DIMS];
        for (slot, total) in totals.iter_mut().zip(&key.totals) {
            *slot = total.unwrap_or(NO_TOTAL);
        }
        Ok(PKey {
            structure,
            active,
            totals,
        })
    }

    /// One Structural Combination with its Stage Profiles, from one aggregation restricted to its
    /// structure. The second value counts profiles the canonical evaluator did not confirm (always
    /// zero unless it disagrees on a floating-point tolerance boundary; such a profile is not
    /// returned); the third is the work the walk did.
    fn build_combination(
        &self,
        structure: &SKey,
    ) -> Solved<(Option<GeneratedCombination>, u64, SearchStats)> {
        let target = target_of(structure, self.sets.len());
        let mut dp = Dp::new(self, self.profile_cap, SearchStats::default());
        let mut profiles: FxMap<PKey, ProfileAcc> = FxMap::default();
        let whole = dp.forward(Some(&target), None, true)?;
        let (complete, seen) = if whole.complete {
            dp.collect_profiles(&whole.finals, &mut profiles)?;
            (true, Some(whole))
        } else {
            dp.restart_budget();
            for candidate in 0..self.slots[0].len() {
                let part = dp.forward(Some(&target), Some(candidate), false)?;
                if !part.complete {
                    break;
                }
                dp.collect_profiles(&part.finals, &mut profiles)?;
            }
            (false, None)
        };
        let mut ordered: Vec<(PKey, ProfileAcc)> = profiles.into_iter().collect();
        ordered.sort_by_cached_key(|(key, _)| self.profile_order(key));
        let (mut out, mut rejected, mut variant_count) = (vec![], 0, 0);
        for (key, acc) in ordered {
            // Dominance is only known when every variant was accounted for and the contributions
            // can be compared exactly.
            let known = complete && self.witness_exact;
            let dominant = match (&seen, known) {
                (Some(whole), true) => dp.witness(&whole.layers, &acc.finals)?,
                _ => None,
            };
            let Some(representative) =
                self.confirm(&dominant.unwrap_or(acc.first.map(usize::from)))?
            else {
                rejected += 1;
                continue;
            };
            variant_count += acc.count;
            out.push(GeneratedProfile {
                key: self.profile_key(&key),
                representative,
                variants: VariantsSummary {
                    count: acc.count,
                    complete,
                    has_tradeoffs: known && dominant.is_none(),
                    representative_is_dominant: dominant.is_some(),
                },
            });
        }
        let combination = (!out.is_empty()).then(|| GeneratedCombination {
            sets: self.combination_sets(structure),
            profiles: out,
            complete,
            variant_count,
        });
        Ok((combination, rejected, dp.stats))
    }

    /// The query's ALL/ANY over exact totals.
    fn satisfied(&self, totals: &[f64], mask: u32) -> bool {
        let holds = |i: usize| {
            let c = &self.criteria[i].criterion;
            mask & (1 << i) != 0 && c.comparator.holds(totals[i], c.value)
        };
        match self.mode {
            MatchMode::All => (0..self.filters).all(holds),
            MatchMode::Any => (0..self.filters).any(holds),
        }
    }
    /// Pieces per set, largest first.
    fn signature(counts: impl Iterator<Item = u8>) -> ([u8; DEPTH], usize) {
        let mut sig = [0u8; DEPTH];
        let mut len = 0;
        for c in counts.filter(|c| *c > 0) {
            sig[len] = c;
            len += 1;
        }
        sig[..len].sort_unstable_by(|a, b| b.cmp(a));
        (sig, len)
    }
    /// Whether the wanted compositions still allow a partial loadout with these pieces per set:
    /// some wanted signature must have a part at least as large for each set already placed.
    fn composition_allows(&self, present: &[(u16, u8)]) -> bool {
        if self.compositions.is_empty() {
            return true;
        }
        let (placed, len) = Self::signature(present.iter().map(|(_, c)| *c));
        self.compositions.iter().any(|s| {
            len <= s.len()
                && placed[..len]
                    .iter()
                    .zip(s)
                    .all(|(c, p)| usize::from(*c) <= *p)
        })
    }
    /// Appends the classes of slot `depth` that the wanted compositions still allow after one more
    /// piece, given the pieces per set already placed: the classes of a set already placed when one
    /// more piece of it still fits a wanted composition, and the classes of every set not placed
    /// yet when starting a new part still does. Purely structural: it never looks at the query's
    /// criteria and it yields exactly the classes for which `composition_allows` would hold after
    /// placing them (that test depends on the pieces per set only, so all the sets not placed yet
    /// answer alike). Needs wanted compositions.
    fn admissible(&self, depth: usize, present: &[(u16, u8)], out: &mut Vec<Transition>) {
        debug_assert!(!self.compositions.is_empty());
        let mut probe = [(0u16, 0u8); DEPTH + 1];
        probe[..present.len()].copy_from_slice(present);
        for (i, (set, _)) in present.iter().enumerate() {
            probe[i].1 += 1;
            if self.composition_allows(&probe[..present.len()]) {
                out.extend_from_slice(&self.by_set[depth][usize::from(*set)]);
            }
            probe[i].1 -= 1;
        }
        probe[present.len()] = (u16::MAX, 1);
        if self.composition_allows(&probe[..=present.len()]) {
            for set in &self.class_sets[depth] {
                if present.iter().all(|(placed, _)| placed != set) {
                    out.extend_from_slice(&self.by_set[depth][usize::from(*set)]);
                }
            }
        }
    }
    /// Whether a complete loadout's composition is one of the wanted ones.
    fn composition_holds(&self, structure: &SKey) -> bool {
        if self.compositions.is_empty() {
            return true;
        }
        let (sig, len) = Self::signature(structure.iter().map(|(_, c)| *c));
        self.compositions
            .iter()
            .any(|c| c.len() == len && c.iter().zip(&sig).all(|(a, b)| *a == usize::from(*b)))
    }

    /// The most the bonuses can still add to (and the least they can add to) criterion `c`, given
    /// the pieces per set already placed and how many slots remain: every present set may take
    /// some of them, and the rest may open new sets (best set each, reused without limit).
    fn bonus_bounds(&self, c: usize, present: &[(u16, u8)], remaining: usize) -> (f64, f64) {
        if self.set_bounds[c].is_empty() {
            return (0.0, 0.0);
        }
        let mut hi = self.fresh_hi[c];
        let mut lo = self.fresh_lo[c];
        for (set, count) in present {
            let at = self.bound_at[c][*set as usize];
            if at == u32::MAX {
                continue;
            }
            let bound = &self.set_bounds[c][at as usize];
            let count = usize::from(*count);
            let (mut next_hi, mut next_lo) = ([f64::MIN; DEPTH + 1], [f64::MAX; DEPTH + 1]);
            for x in 0..=remaining {
                for j in 0..=x {
                    next_hi[x] = next_hi[x].max(bound.ucum[count + j] + hi[x - j]);
                    next_lo[x] = next_lo[x].min(bound.dcum[count + j] + lo[x - j]);
                }
            }
            hi = next_hi;
            lo = next_lo;
        }
        (hi[remaining], lo[remaining])
    }
    /// Whether some completion of a state (`filled` slots placed, `acc` their piece sums, `present`
    /// their pieces per set) could still satisfy the query. It only says "no" when that is certain:
    /// each criterion's total is bounded above by the placed sum, the best piece of every remaining
    /// slot and the bonuses the remaining pieces could still reach at their best stage (a threshold
    /// may also stay inactive, contributing nothing), and below by the mirror image. Anything
    /// uncertain answers "yes".
    fn feasible(&self, filled: usize, acc: &[f64; MAX_DIMS], present: &[(u16, u8)]) -> bool {
        let n = self.criteria.len();
        let remaining = DEPTH - filled;
        let mut any = false;
        for (c, resolved) in self.criteria[..self.filters].iter().enumerate() {
            let Criterion {
                comparator, value, ..
            } = resolved.criterion;
            let possible = if resolved.kind.is_none() {
                // No contribution of that type exists anywhere: it can never match.
                false
            } else {
                let (bonus_hi, bonus_lo) = self.bonus_bounds(c, present, remaining);
                let hi = acc[c] + self.suffix_max[filled * n + c] + bonus_hi;
                let lo = acc[c] + self.suffix_min[filled * n + c] + bonus_lo;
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
        let sort_values = self.sort.values(&self.criteria, &result.ledger, &|_| true);
        Ok(matched.then_some(GeneratedLoadout {
            loadout,
            result,
            outcomes,
            sort_values,
        }))
    }
    /// Criterion outcomes from the canonical ledger, in ledger order.
    pub fn outcomes(&self, ledger: &[BuildContribution]) -> Vec<CriterionOutcome> {
        self.criteria[..self.filters]
            .iter()
            .map(|c| {
                let parts: Vec<ContributionPart> = ledger
                    .iter()
                    .filter(|b| {
                        aggregable(&b.entry)
                            && counts_toward(
                                &b.entry.stat_id,
                                &ContributionKind::of(&b.entry),
                                &c.stat,
                                c.kind.as_ref(),
                            )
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

/// What one aggregation of the final states of a structure knows about one Stage Profile.
struct ProfileAcc {
    /// The canonically first variant of the profile.
    first: [u16; DEPTH],
    count: u64,
    /// The final states that make the profile (the witness search starts from them).
    finals: Vec<DpKey>,
}

/// The result of one forward walk over the slots.
struct Forward {
    /// Every layer (`0..=DEPTH`) when the walk was asked to keep them; the last is the finals.
    layers: Vec<Layer>,
    finals: Layer,
    /// The walk was not interrupted by its work cap.
    complete: bool,
}

/// The state graph of one walk, indexed backwards for one Stage Profile.
struct Graph {
    layers: Vec<Layer>,
    /// A part of the walk fixed to one first-slot candidate (cap fallback), else the whole space.
    only_first: Option<usize>,
    /// `suffix[d][state][group]`: completions from the state that end in the profile's group.
    suffix: Vec<FxMap<DpKey, Vec<u64>>>,
}
impl Graph {
    fn new(layers: Vec<Layer>, only_first: Option<usize>) -> Self {
        Self {
            layers,
            only_first,
            suffix: vec![],
        }
    }
    /// How many of the profile's variants of `group` this graph holds.
    fn root(&self, group: usize) -> u64 {
        self.suffix
            .first()
            .and_then(|layer| layer.values().next())
            .map_or(0, |counts| counts[group])
    }
}

/// One walk over the six slots: the work it may still do, what it did, the interned sums and the
/// memoized bonus resolution.
struct Dp<'s, 'a> {
    s: &'s EquipmentSolver<'a>,
    sums: Sums,
    memo: SetMemo,
    cap: WorkCap,
    used_states: u64,
    used_transitions: u64,
    stats: SearchStats,
}
impl<'s, 'a> Dp<'s, 'a> {
    fn new(s: &'s EquipmentSolver<'a>, cap: WorkCap, stats: SearchStats) -> Self {
        Self {
            sums: Sums::new(s.piece_criteria.len()),
            memo: SetMemo::new(s.sets.len()),
            s,
            cap,
            used_states: 0,
            used_transitions: 0,
            stats,
        }
    }
    /// A fresh budget for the next phase (the cap fallback); what was done stays in `stats`.
    fn restart_budget(&mut self) {
        self.used_states = 0;
        self.used_transitions = 0;
    }
    fn start(&self) -> DpKey {
        DpKey {
            cells: [NO_CELL; DEPTH],
            sums: 0,
        }
    }
    /// The classes a slot extends a state with; a part of the walk fixed to one first-slot
    /// candidate extends slot 0 only with that candidate.
    fn transitions(&self, depth: usize, only_first: Option<usize>) -> Vec<Transition> {
        match (depth, only_first) {
            (0, Some(candidate)) => {
                vec![(self.s.cand_class[0][candidate] as usize, 1, candidate)]
            }
            _ => self.s.classes[depth]
                .iter()
                .enumerate()
                .map(|(i, c)| (i, c.mult, c.first))
                .collect(),
        }
    }

    /// Walks the six slots: from the empty state, every state is extended by every class of the
    /// slot (of the sets the wanted compositions still admit), states that coincide are merged (multiplicities add up, the canonically first path is
    /// kept) and states that cannot satisfy the query are cut by a safe bound. `target` restricts
    /// the walk to one structure; `only_first` to the placements whose first slot holds one
    /// candidate.
    fn forward(
        &mut self,
        target: Option<&[u8]>,
        only_first: Option<usize>,
        keep: bool,
    ) -> Solved<Forward> {
        let s = self.s;
        let mut layers = vec![];
        let mut current: Layer = Layer::default();
        current.insert(
            self.start(),
            Payload {
                count: 1,
                first: [0; DEPTH],
            },
        );
        self.stats.states_processed += 1;
        for depth in 0..DEPTH {
            let progressive_target = s.run.is_some() && target.is_some();
            let transitions = if progressive_target {
                target
                    .unwrap()
                    .iter()
                    .enumerate()
                    .filter(|(_, count)| **count > 0)
                    .flat_map(|(set, _)| s.by_set[depth][set].iter().copied())
                    .collect()
            } else {
                self.transitions(depth, only_first)
            };
            // With wanted compositions every state is extended only by the classes of the sets
            // the composition still admits; the fixed first-slot candidate of a part is not
            // filtered (its composition is checked after placing, as before).
            let filtered = !progressive_target
                && !s.compositions.is_empty()
                && !(depth == 0 && only_first.is_some());
            let mut admitted: Vec<Transition> = vec![];
            let mut next: Layer = Layer::default();
            for (key, payload) in &current {
                let (present, present_len) = self.present(&key.cells);
                if filtered {
                    admitted.clear();
                    s.admissible(depth, &present[..present_len], &mut admitted);
                }
                let list: &[Transition] = if filtered { &admitted } else { &transitions };
                for &(class_index, mult, first) in list {
                    if let Some(run) = &s.run {
                        run.step(Some(&self.stats))?;
                    }
                    self.used_transitions += 1;
                    self.stats.transitions_considered += 1;
                    if self.used_transitions > self.cap.transitions {
                        return Ok(Forward {
                            layers: vec![],
                            finals: Layer::default(),
                            complete: false,
                        });
                    }
                    let class = &s.classes[depth][class_index];
                    let mut placed = present;
                    let mut placed_len = present_len;
                    match placed[..placed_len]
                        .iter_mut()
                        .find(|(set, _)| *set == class.set)
                    {
                        Some((_, count)) => *count += 1,
                        None => {
                            placed[placed_len] = (class.set, 1);
                            placed_len += 1;
                        }
                    }
                    let placed = &placed[..placed_len];
                    if let Some(target) = target
                        && placed
                            .iter()
                            .any(|(set, count)| *count > target[*set as usize])
                    {
                        self.stats.states_pruned += 1;
                        continue;
                    }
                    let sums = self.sums.after(key.sums, class);
                    // Also on the last slot: there `composition_allows` is exactly `composition_holds`
                    // (a complete signature) and `feasible` has nothing left to place, so the state
                    // dropped here is one `wanted` would reject at the end.
                    if filtered {
                        debug_assert!(s.composition_allows(placed));
                    } else if !s.composition_allows(placed) {
                        self.stats.states_pruned += 1;
                        continue;
                    }
                    let mut acc = [0.0f64; MAX_DIMS];
                    for (j, c) in s.piece_criteria.iter().enumerate() {
                        acc[*c] = self.sums.entries[sums as usize].0[j];
                    }
                    if !s.feasible(depth + 1, &acc, placed) {
                        self.stats.states_pruned += 1;
                        continue;
                    }
                    let to = DpKey {
                        cells: add_cell(&key.cells, class.cell),
                        sums,
                    };
                    let count = payload.count.checked_mul(mult).ok_or_else(|| {
                        GeneratorError::Evaluation("Variant count overflow".into())
                    })?;
                    let mut path = payload.first;
                    path[depth] = first as u16;
                    match next.entry(to) {
                        std::collections::hash_map::Entry::Occupied(mut found) => {
                            let slot = found.get_mut();
                            slot.count = slot.count.checked_add(count).ok_or_else(|| {
                                GeneratorError::Evaluation("Variant count overflow".into())
                            })?;
                            if path < slot.first {
                                slot.first = path;
                            }
                        }
                        std::collections::hash_map::Entry::Vacant(slot) => {
                            self.used_states += 1;
                            self.stats.states_processed += 1;
                            if self.used_states > self.cap.states {
                                return Ok(Forward {
                                    layers: vec![],
                                    finals: Layer::default(),
                                    complete: false,
                                });
                            }
                            slot.insert(Payload { count, first: path });
                        }
                    }
                }
            }
            if keep {
                layers.push(current);
            }
            current = next;
        }
        if keep {
            layers.push(current.clone());
        }
        Ok(Forward {
            layers,
            finals: current,
            complete: true,
        })
    }

    /// Pieces per set of a state, from its sorted cells.
    fn present(&self, cells: &[u16; DEPTH]) -> ([(u16, u8); DEPTH + 1], usize) {
        let mut present = [(u16::MAX, 0u8); DEPTH + 1];
        let mut len = 0;
        for cell in cells.iter().take_while(|c| **c != NO_CELL) {
            let set = self.s.cell_set[*cell as usize];
            if len > 0 && present[len - 1].0 == set {
                present[len - 1].1 += 1;
            } else {
                present[len] = (set, 1);
                len += 1;
            }
        }
        (present, len)
    }
    /// The totals of a final state.
    fn finish(&mut self, key: &DpKey) -> Solved<Final> {
        let s = self.s;
        let mut piece = [0.0f64; MAX_DIMS];
        let (values, mask) = &self.sums.entries[key.sums as usize];
        for (j, c) in s.piece_criteria.iter().enumerate() {
            piece[*c] = values[j];
        }
        let mask = *mask;
        s.finish(&mut self.memo, &key.cells, &piece, mask)
    }
    /// Whether a final state is a satisfying loadout of the wanted compositions.
    fn wanted(&self, eval: &Final, structure: &SKey) -> bool {
        self.s.satisfied(&eval.totals, eval.mask) && self.s.composition_holds(structure)
    }
    /// Whether a final state is one of the query's loadouts and belongs to the profile.
    fn belongs(&mut self, key: &DpKey, profile: &PKey) -> Solved<bool> {
        let eval = self.finish(key)?;
        let structure = self.s.skey_of_cells(&key.cells);
        if !self.wanted(&eval, &structure) {
            return Ok(false);
        }
        Ok(self.s.pkey(structure, &eval)? == *profile)
    }

    /// Per Structural Combination of the satisfying final states: its canonical first loadout and
    /// the best query vector any of them reaches.
    fn collect_ranked(
        &mut self,
        finals: &Layer,
        ranked: &mut FxMap<SKey, ([u16; DEPTH], [i64; ORDER_WIDTH])>,
    ) -> Solved<()> {
        for (key, payload) in finals {
            if let Some(run) = &self.s.run {
                run.step(Some(&self.stats))?;
            }
            let eval = self.finish(key)?;
            let structure = self.s.skey_of_cells(&key.cells);
            if !self.wanted(&eval, &structure) {
                continue;
            }
            let vector = self.s.eval_vector(&eval);
            match ranked.entry(structure) {
                std::collections::hash_map::Entry::Occupied(mut found) => {
                    let (first, best) = found.get_mut();
                    if payload.first < *first {
                        *first = payload.first;
                    }
                    if vector < *best {
                        *best = vector;
                    }
                }
                std::collections::hash_map::Entry::Vacant(slot) => {
                    slot.insert((payload.first, vector));
                }
            }
        }
        Ok(())
    }
    /// Groups the satisfying final states of one structure into Stage Profiles.
    fn collect_profiles(
        &mut self,
        finals: &Layer,
        profiles: &mut FxMap<PKey, ProfileAcc>,
    ) -> Solved<()> {
        for (key, payload) in finals {
            let eval = self.finish(key)?;
            let structure = self.s.skey_of_cells(&key.cells);
            if !self.wanted(&eval, &structure) {
                continue;
            }
            let pkey = self.s.pkey(structure, &eval)?;
            match profiles.entry(pkey) {
                std::collections::hash_map::Entry::Occupied(mut found) => {
                    let acc = found.get_mut();
                    acc.count = acc.count.checked_add(payload.count).ok_or_else(|| {
                        GeneratorError::Evaluation("Variant count overflow".into())
                    })?;
                    if payload.first < acc.first {
                        acc.first = payload.first;
                    }
                    acc.finals.push(*key);
                }
                std::collections::hash_map::Entry::Vacant(slot) => {
                    slot.insert(ProfileAcc {
                        first: payload.first,
                        count: payload.count,
                        finals: vec![*key],
                    });
                }
            }
        }
        Ok(())
    }

    /// The state reached by one more candidate class (no pruning: membership in the next layer of
    /// the graph decides whether it exists).
    fn step(&mut self, depth: usize, key: &DpKey, class_index: usize) -> DpKey {
        let class = &self.s.classes[depth][class_index];
        DpKey {
            cells: add_cell(&key.cells, class.cell),
            sums: self.sums.after(key.sums, class),
        }
    }

    /// Indexes a graph backwards for one profile: for every state and every listing group, how many
    /// completions end in a final state of the profile in that group (weighted by multiplicity).
    /// Adds the graph's counts per group to `totals`.
    fn index_graph(
        &mut self,
        graph: &mut Graph,
        profile: &PKey,
        groups: &BTreeMap<[u8; DEPTH], usize>,
        totals: &mut [u64],
    ) -> Solved<()> {
        let width = groups.len();
        let mut suffix: Vec<FxMap<DpKey, Vec<u64>>> =
            (0..=DEPTH).map(|_| FxMap::default()).collect();
        let finals: Vec<DpKey> = graph.layers[DEPTH].keys().copied().collect();
        for fkey in finals {
            if self.belongs(&fkey, profile)? {
                let group = groups[&self.s.group_of(&fkey.cells)];
                let mut counts = vec![0u64; width];
                counts[group] = 1;
                suffix[DEPTH].insert(fkey, counts);
            }
        }
        for depth in (0..DEPTH).rev() {
            let transitions = self.transitions(depth, graph.only_first);
            let keys: Vec<DpKey> = graph.layers[depth].keys().copied().collect();
            for key in keys {
                let mut counts = vec![0u64; width];
                let mut any = false;
                for &(class_index, mult, _) in &transitions {
                    let to = self.step(depth, &key, class_index);
                    if let Some(below) = suffix[depth + 1].get(&to) {
                        for (sum, n) in counts.iter_mut().zip(below) {
                            *sum = sum
                                .checked_add(n.checked_mul(mult).ok_or_else(|| {
                                    GeneratorError::Evaluation("Variant count overflow".into())
                                })?)
                                .ok_or_else(|| {
                                    GeneratorError::Evaluation("Variant count overflow".into())
                                })?;
                        }
                        any = true;
                    }
                }
                if any {
                    suffix[depth].insert(key, counts);
                }
            }
        }
        if let Some(root) = suffix[0].get(&self.start()) {
            for (total, n) in totals.iter_mut().zip(root) {
                *total += n;
            }
        }
        graph.suffix = suffix;
        Ok(())
    }
    /// The variants of `group` from position `skip` of this graph, in canonical order, `take` of
    /// them (fewer when the graph holds fewer): whole branches are skipped by their counts.
    fn extract(
        &mut self,
        graph: &Graph,
        group: usize,
        skip: &mut u64,
        take: &mut usize,
        out: &mut Vec<[usize; DEPTH]>,
    ) -> Solved<()> {
        let mut path = [0usize; DEPTH];
        self.descend(graph, 0, self.start(), group, skip, take, &mut path, out);
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn descend(
        &mut self,
        graph: &Graph,
        depth: usize,
        key: DpKey,
        group: usize,
        skip: &mut u64,
        take: &mut usize,
        path: &mut [usize; DEPTH],
        out: &mut Vec<[usize; DEPTH]>,
    ) {
        if depth == DEPTH {
            out.push(*path);
            *take -= 1;
            return;
        }
        let s = self.s;
        let only = match (depth, graph.only_first) {
            (0, Some(candidate)) => Some(candidate),
            _ => None,
        };
        for index in 0..s.slots[depth].len() {
            if let Some(candidate) = only
                && candidate != index
            {
                continue;
            }
            let class_index = s.cand_class[depth][index] as usize;
            let to = self.step(depth, &key, class_index);
            let Some(below) = graph.suffix[depth + 1].get(&to) else {
                continue;
            };
            let here = below[group];
            if here == 0 {
                continue;
            }
            if *skip >= here {
                *skip -= here;
                continue;
            }
            path[depth] = index;
            self.descend(graph, depth + 1, to, group, skip, take, path, out);
            if *take == 0 {
                return;
            }
        }
    }

    /// The canonically first variant of a profile that is at least as good as every other in every
    /// static contribution (all the stats and contribution types of the definitions), if one
    /// exists. Exact, on the graph: per contribution, the best sum any completion of a state can
    /// reach; an edge is tight when it keeps a state's best for EVERY contribution at once; the
    /// first path in canonical order made only of such edges (failed states are remembered) is the
    /// witness. Contributions are compared in fixed point, as M8 compared them.
    fn witness(&mut self, layers: &[Layer], finals: &[DpKey]) -> Solved<Option<[usize; DEPTH]>> {
        let s = self.s;
        let kinds = s.slots[0].first().map_or(0, |c| c.full_fixed.len());
        let mut best: Vec<FxMap<DpKey, Vec<i64>>> = (0..=DEPTH).map(|_| FxMap::default()).collect();
        for fkey in finals {
            best[DEPTH].insert(*fkey, vec![0; kinds]);
        }
        for depth in (0..DEPTH).rev() {
            let keys: Vec<DpKey> = layers[depth].keys().copied().collect();
            for key in keys {
                let mut top: Option<Vec<i64>> = None;
                for index in 0..s.slots[depth].len() {
                    let to = self.step(depth, &key, s.cand_class[depth][index] as usize);
                    let Some(below) = best[depth + 1].get(&to) else {
                        continue;
                    };
                    let values = &s.slots[depth][index].full_fixed;
                    match &mut top {
                        None => top = Some(values.iter().zip(below).map(|(a, b)| a + b).collect()),
                        Some(top) => {
                            for ((t, a), b) in top.iter_mut().zip(values).zip(below) {
                                *t = (*t).max(a + b);
                            }
                        }
                    }
                }
                if let Some(top) = top {
                    best[depth].insert(key, top);
                }
            }
        }
        if !best[0].contains_key(&self.start()) {
            return Ok(None);
        }
        let mut failed: FxMap<(usize, DpKey), Option<Vec<usize>>> = FxMap::default();
        let found = self.tight_path(0, self.start(), &best, &mut failed);
        Ok(found.map(|suffix| {
            let mut path = [0usize; DEPTH];
            path.copy_from_slice(&suffix);
            path
        }))
    }
    fn tight_path(
        &mut self,
        depth: usize,
        key: DpKey,
        best: &[FxMap<DpKey, Vec<i64>>],
        memo: &mut FxMap<(usize, DpKey), Option<Vec<usize>>>,
    ) -> Option<Vec<usize>> {
        if depth == DEPTH {
            return Some(vec![]);
        }
        if let Some(known) = memo.get(&(depth, key)) {
            return known.clone();
        }
        let s = self.s;
        let here = best[depth][&key].clone();
        let mut found = None;
        for index in 0..s.slots[depth].len() {
            let to = self.step(depth, &key, s.cand_class[depth][index] as usize);
            let Some(below) = best[depth + 1].get(&to) else {
                continue;
            };
            let values = &s.slots[depth][index].full_fixed;
            if values
                .iter()
                .zip(below)
                .zip(&here)
                .all(|((a, b), top)| a + b == *top)
                && let Some(mut rest) = self.tight_path(depth + 1, to, best, memo)
            {
                rest.insert(0, index);
                found = Some(rest);
                break;
            }
        }
        memo.insert((depth, key), found.clone());
        found
    }
}
