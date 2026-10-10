//! Accessory Combination Generator (M9): an exact constraint solver. It answers "which COMPLETE
//! eight-piece Accessory loadouts satisfy these static criteria?", never "which is best": there is no
//! score, weight, ranking or heuristic, and nothing valid is ever discarded.
//!
//! `criteria + candidate pool -> solver -> combinations`. The pool is an explicit input (a list of
//! `AccessorySelection`); the solver never reads a catalogue and does not know how the pool was
//! made (see `accessory_pool` for one producer).
//!
//! Rules are not re-implemented. Which pair bonus a pair grants is `select_pair_bonus` and which
//! full-set bonus eight pieces grant is `select_full_bonus` (the functions
//! `evaluate_accessory_build_for` itself calls); the static contributions of a bonus are
//! `grant_effects` in the standalone/unbound context. The solver only pre-computes those primitives
//! once per candidate and per bonus and then adds numbers; every loadout that is presented is
//! re-evaluated by `evaluate_accessory_build_for`, which stays the oracle.
//!
//! # The problem is four pairs, not eight slots
//!
//! The eight slots form four canonical pairs (Force, Chakra, Agility, Power). A pair bonus depends
//! on the two pieces of ITS pair only, so the four pairs are independent except for three things:
//! the criteria add up across them, the full-set bonus needs all eight pieces from one set, and the
//! listing order compares the eight pieces together. The solver therefore works on four *pair
//! units*, not on eight slots:
//!
//! * M9 searches ACTIVE pairs only: both pieces of a unit are of the same set and a pair bonus is
//!   really recorded for their stages. Pairs of two sets, or of one set without a recorded bonus,
//!   are valid in the domain (and in the Accessory Builder) but outside this search space.
//! * Every physical pair of candidates that activates a bonus is a *member* of its unit. Members
//!   that behave identically for the aggregate state fold into a *class* with an exact
//!   multiplicity (the same set, the same pair bonus, the same piece contributions to the criteria
//!   the pieces feed, and what the full set needs to know of their stages).
//! * A *state* after some units is the pair bonus chosen for each unit, the running sums of the
//!   piece-fed criteria, and, only while every unit so far belongs to one set that records a full
//!   bonus, the sorted stage positions of its pieces: exactly what `select_full_bonus` consumes.
//!   The full set is not a structural type: `[A, A, A, A]` is simply the structure in which the
//!   eight pieces belong to A, and its full bonus is resolved from those eight stages, never from
//!   the effective stages of the four pairs.
//! * A criterion nobody feeds through the pieces needs no running sum: its total is decided by the
//!   chosen bonuses alone ([`CriterionClass::BonusOnly`]).
//! * The Concrete Variants of ONE Stage Profile are indexed backwards on the profile's own small
//!   state graph (members as edges): counts per state and per listing group give the total and let
//!   a window be *unranked*, skipping whole branches, instead of walked.
//!
//! Safe bounds prune states that can no longer satisfy the query; nothing is approximated, and a
//! state that cannot be discarded provably is kept. Reaching a work cap is reported honestly
//! (`order_complete`, `complete`).
//!
//! # Identities
//!
//! ```text
//! Structural Combination   the set of each of the four pairs (Force, Chakra, Agility, Power)
//! Stage Profile            + the stage of each pair bonus + the full-set bonus stage (if any)
//!                          + what each criterion adds up to
//! Concrete Variant         the exact ManualAccessoryLoadout (set, piece and stage per slot)
//! ```
//!
//! # Listing order
//!
//! ```text
//! Structural Combination   best reachable query vector -> canonical structural key
//! Stage Profile            query vector -> effective-stage progression -> canonical profile key
//! Concrete Variant         query vector -> piece-stage progression -> canonical variant key
//! ```
//!
//! The *query vector* holds one entry per criterion in the order they were defined: a `>=`/`>`
//! criterion prefers the larger total, `<=`/`<` the smaller, `=` states no preference, and a
//! criterion nothing contributed to comes last. Nothing is a score, a weight or a verdict.
use super::accessory_build::{
    AccessoryBuildResult, BonusState, accessory_progression, check_accessory_selection,
    check_canonical_pair_bonuses, evaluate_accessory_build_for, select_full_bonus,
    select_pair_bonus,
};
use super::equipment_build::{
    BuildContribution, BuildSource, SelectionIssue, Wearer, grant_effects, unbound_wearer,
};
use super::equipment_generator::{
    CriterionClass, FullIndex, FxMap, GeneratorError, MAX_CRITERIA, PROFILE_CAP, RANK_CAP,
    Resolved, Tally, VariantsSummary, WorkCap, fixed, on_grid, progression_level, slack, tally,
};
use super::semantic_filter::{
    Comparator, ContributionKind, ContributionPart, Criterion, CriterionOutcome, Kinds, MatchMode,
    accessory_contribution_kinds, aggregable, collect_entry_kinds, counts_toward, resolve_kind,
    validate,
};
use super::sort_order::{MAX_DIMS, ORDER_WIDTH, SortKey, SortPlan, SortValue};
use super::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::{cell::RefCell, rc::Rc};

pub mod progressive;

/// Pair units and slots of a loadout.
const UNITS: usize = ACCESSORY_PAIRS.len();
const DEPTH: usize = 2 * UNITS;
/// "No bonus" in an outcome, and no tracker in a state.
const NONE: u32 = u32::MAX;
const NO_TRACK: [u8; DEPTH] = [u8::MAX; DEPTH];
const NO_TOTAL: i64 = i64::MIN;
/// Slots in canonical order: the two slots of each pair, pair after pair.
const SLOTS: [AccessorySlot; DEPTH] = [
    ACCESSORY_PAIRS[0].1[0],
    ACCESSORY_PAIRS[0].1[1],
    ACCESSORY_PAIRS[1].1[0],
    ACCESSORY_PAIRS[1].1[1],
    ACCESSORY_PAIRS[2].1[0],
    ACCESSORY_PAIRS[2].1[1],
    ACCESSORY_PAIRS[3].1[0],
    ACCESSORY_PAIRS[3].1[1],
];

/// What the criteria are measured on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContributionSource {
    /// The active Pair bonuses and the active Full Set bonus. The direct stats of the eight pieces
    /// do not take part in satisfaction, the query vector or the totals.
    #[default]
    SetBonuses,
    /// The direct stats of the eight pieces plus the active Pair bonuses plus the active Full Set
    /// bonus, added with the Static Summary rule.
    TotalAccessory,
}
/// Which combinations the search covers. This changes the result space on purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Relevance {
    /// Every complete loadout of active pairs that satisfies the criteria.
    #[default]
    AnyValid,
    /// Only loadouts in which every DISTINCT set used contributes, through an active effect and in
    /// the direction the comparator asks for, to at least one requested criterion. A set does not
    /// have to satisfy any threshold on its own.
    EverySetContributes,
}

/// The static criteria a loadout must satisfy, combined with ALL or ANY (`semantic_filter`'s own
/// vocabulary). Each criterion is checked against the WHOLE loadout's aggregate of the chosen
/// contribution source, never against one piece, pair or set.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessoryGeneratorQuery {
    pub match_mode: MatchMode,
    pub criteria: Vec<Criterion>,
    #[serde(default)]
    pub source: ContributionSource,
    #[serde(default)]
    pub relevance: Relevance,
}

/// Every stat and contribution type a loadout can carry under a source, from the definitions alone
/// (never the pool), so a criterion means the same thing whichever candidates are searched.
pub fn accessory_generator_kinds(
    definitions: &[&AccessorySetDefinition],
    source: ContributionSource,
) -> std::result::Result<Kinds, EvaluationError> {
    let mut kinds = accessory_contribution_kinds(definitions)?;
    if source == ContributionSource::TotalAccessory {
        let owner = unbound_wearer("accessory");
        for d in definitions {
            for stage in accessory_progression(d)?.stages {
                for piece in &d.pieces {
                    if let Some(values) = d.piece_stats_at(&piece.id, &stage) {
                        let mut out = EvaluationResult::default();
                        piece_stats(&d.id, &owner, &piece.id, values, &mut out);
                        collect_entry_kinds(&mut kinds, out.ledger.iter());
                    }
                }
            }
        }
    }
    Ok(kinds)
}

type Solved<T> = std::result::Result<T, GeneratorError>;

/// A loadout that satisfies the query, evaluated by the canonical evaluator.
#[derive(Debug, Clone, Serialize)]
pub struct GeneratedLoadout {
    /// Exactly one selection per slot; also the loadout's canonical key.
    pub loadout: ManualAccessoryLoadout,
    /// `evaluate_accessory_build_for` on this loadout (standalone, unbound).
    pub result: AccessoryBuildResult,
    /// One per criterion, in query order, computed from `result.ledger` and the contribution source.
    pub outcomes: Vec<CriterionOutcome>,
    /// The value each sort key reads from this loadout, in the order of the keys (`None`: nothing
    /// contributes to it under the chosen source). Empty without sort keys. Display only.
    pub sort_values: Vec<SortValue>,
}

/// What a call did, in the units of the pair-unit aggregation.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AccessorySearchStats {
    /// Distinct valid candidates the solver received.
    pub pool_size: usize,
    /// Product of the candidates per slot: how many loadouts exist before any aggregation.
    pub search_space: f64,
    /// Distinct aggregate states created across all the pair units of the walks this call made.
    pub states_processed: u64,
    /// Ways of extending a state by one class of physical pairs that were considered.
    pub transitions_considered: u64,
    /// Transitions discarded because no completion could satisfy the query (or, in a walk fixed to
    /// one structure or profile, that one): a safe bound, never a guess.
    pub states_pruned: u64,
    /// Matches the canonical evaluator did not confirm. Always zero unless the two disagree on a
    /// floating-point tolerance boundary; such a result is never returned.
    pub oracle_rejections: u64,
    /// Slots without any candidate: no complete loadout exists while this is not empty.
    pub empty_slots: Vec<AccessorySlot>,
    /// Pairs for which the pool has no ACTIVE pair (two pieces of one set with a recorded bonus):
    /// no complete loadout exists while this is not empty.
    pub empty_pairs: Vec<AttributeFamily>,
}
impl AccessorySearchStats {
    fn absorb(&mut self, other: &AccessorySearchStats) {
        self.states_processed += other.states_processed;
        self.transitions_considered += other.transitions_considered;
        self.states_pruned += other.states_pruned;
    }
}

/// The set of one pair of a Structural Combination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairSet {
    pub family: AttributeFamily,
    pub set_id: ContentId,
}
/// A pair bonus that is really active, at the stage the engine's rule gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfilePair {
    pub family: AttributeFamily,
    pub set_id: ContentId,
    pub stage: String,
}
/// The full-set bonus, when the eight pieces belong to one set that records one they reach.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileFull {
    pub set_id: ContentId,
    pub stage: String,
}
/// What makes two loadouts the same Stage Profile for THIS query. The set of each pair is the
/// Structural Combination the profile belongs to. Then come the stage of each pair bonus and of the
/// full-set bonus (the stages the shared selectors give them: the highest recorded stage the pieces
/// reach, which is not necessarily the lowest piece's label) and what each criterion adds up to
/// (fixed point, six decimals; `None` when nothing contributed). Which piece holds which stage, and
/// any stage that changes neither a bonus nor a criterion total, is not part of it: those are
/// Concrete Variants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessoryProfileKey {
    /// Force, Chakra, Agility and Power, in that order.
    pub pairs: Vec<ProfilePair>,
    pub full_set: Option<ProfileFull>,
    /// One per criterion, in query order; `None` when nothing contributed to it.
    pub totals: Vec<Option<i64>>,
}
impl AccessoryProfileKey {
    /// The Structural Combination: the set of each pair.
    pub fn sets(&self) -> Vec<PairSet> {
        self.pairs
            .iter()
            .map(|p| PairSet {
                family: p.family,
                set_id: p.set_id.clone(),
            })
            .collect()
    }
}
/// A Stage Profile of a Structural Combination and the concrete loadout that stands for it. The
/// other variants are kept and listed by `AccessorySolver::variants_window`.
#[derive(Debug, Clone, Serialize)]
pub struct AccessoryProfile {
    pub key: AccessoryProfileKey,
    pub representative: GeneratedLoadout,
    pub variants: VariantsSummary,
}
/// A Structural Combination that satisfies the query: the set of each of the four pairs, and
/// nothing else. Its Stage Profiles are the mechanically different results that stages produce
/// inside it.
#[derive(Debug, Clone, Serialize)]
pub struct AccessoryCombination {
    /// Force, Chakra, Agility and Power, in that order.
    pub sets: Vec<PairSet>,
    /// In the profile listing order (query vector, effective-stage progression, canonical key).
    /// Nothing is dropped as dominated.
    pub profiles: Vec<AccessoryProfile>,
    /// Every profile and variant was accounted for; otherwise counts and profiles are "at least".
    pub complete: bool,
    /// Concrete variants of all the profiles (exact when `complete`).
    pub variant_count: u64,
}
/// One page of Structural Combinations in their listing order.
#[derive(Debug, Clone, Serialize)]
pub struct AccessoryCombinationPage {
    pub combinations: Vec<AccessoryCombination>,
    /// Structures found by the existing ranking walk; exact when `order_complete`, otherwise a
    /// lower bound. Independent of how many structures this page materializes.
    pub total_combinations: usize,
    /// Where to continue (inclusive): the canonical first loadout of the next combination in the
    /// listing order. `None` means every combination has been listed.
    pub next_cursor: Option<ManualAccessoryLoadout>,
    /// The ranking examined the whole query, so the order covers every combination. Otherwise it
    /// reached its work cap: combinations may be MISSING and the order shown is partial, not
    /// proven.
    pub order_complete: bool,
    pub stats: AccessorySearchStats,
}
impl AccessoryCombinationPage {
    pub fn has_more(&self) -> bool {
        self.next_cursor.is_some()
    }
}
/// A window of the Concrete Variants of one Stage Profile in their listing order.
#[derive(Debug, Clone, Serialize)]
pub struct AccessoryVariantsWindow {
    /// Variants of the profile; exact when `complete`, otherwise at least this many.
    pub total: u64,
    /// The profile's state graph was examined completely (no work cap was reached).
    pub complete: bool,
    /// Position (zero based) of the first variant asked for.
    pub offset: usize,
    /// At most `limit` variants from `offset`, in listing order; fewer (or none) past the end.
    pub solutions: Vec<GeneratedLoadout>,
    pub stats: AccessorySearchStats,
}

/// The listing order of the Concrete Variants of a Stage Profile (ascending: the smallest is
/// listed first). A query-priority order, not a score: nothing is weighted or summed.
///
/// 1. `criteria`: the query vector of the variant.
/// 2. `stages`: stage advancement, used only after every criterion ties. The `progression_level`
///    of each of the eight pieces' stages sorted from the most advanced piece down and compared
///    lexicographically (more pieces at higher stages first, never summed). Each entry holds
///    `u8::MAX - level`, so the derived ascending order is this order; `UNSPECIFIED` is level 0,
///    never BASE.
///
/// A third, final tie-break is the canonical key of the eight selections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccessoryVariantOrder {
    pub criteria: [i64; ORDER_WIDTH],
    pub stages: [u8; DEPTH],
}
/// The listing order of the Stage Profiles of ONE Structural Combination (ascending).
///
/// 1. `criteria`: the query vector of the profile.
/// 2. `progression`: the levels of the active bonuses (the four pairs and the full set when
///    active) sorted from the most advanced down: no family is favoured over another.
/// 3. `canonical`: the levels in family order, then the raw totals: a fixed key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ProfileOrder {
    criteria: [i64; ORDER_WIDTH],
    progression: [u16; UNITS + 1],
    canonical: [u16; UNITS + 1],
    totals: [i64; MAX_DIMS],
}
/// The listing order of the Structural Combinations of a query (ascending): the best query vector
/// any of its loadouts reaches, then the canonical structural key (the set ids of Force, Chakra,
/// Agility and Power). Stages never order combinations.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CombinationOrder {
    criteria: [i64; ORDER_WIDTH],
    structure: [u16; UNITS],
}

/// A bonus data with its contribution to the criteria.
struct PairBonusData<'a> {
    bonus: &'a PairBonus,
    family: usize,
    level: u8,
    tally: Tally,
    /// Moves some criterion in the direction its comparator asks for.
    favorable: bool,
}
struct FullBonusData<'a> {
    bonus: &'a SetBonus,
    level: u8,
    tally: Tally,
    favorable: bool,
}
struct SetData<'a> {
    definition: &'a AccessorySetDefinition,
    /// The set's stages in progression order (`accessory_progression`).
    stages: Vec<Stage>,
    /// Every pair bonus of the set at every stage, in the order the selectors iterate them.
    pairs: Vec<PairBonusData<'a>>,
    fulls: Vec<FullBonusData<'a>>,
    /// Global id of the first pair bonus / full bonus of the set.
    pair_base: u32,
    full_base: u32,
}
struct Candidate {
    selection: AccessorySelection,
    set: usize,
    /// Position of its stage in the set's progression order.
    stage: usize,
    /// `progression_level` of its stage.
    level: u8,
    /// Contribution to the criteria under the chosen source (zero under `SetBonuses`).
    tally: Tally,
    /// Every aggregable (stat, kind) in fixed point, for the exact dominance witness.
    full_fixed: Vec<i64>,
    favorable: bool,
}

/// One physical pair (two candidates of one set that activate a recorded pair bonus) or a class of
/// them that behave identically for the aggregate state.
struct Class {
    set: u16,
    /// Global id of the pair bonus it activates.
    out: u32,
    /// Contribution of the two pieces to the piece-fed criteria (`piece_criteria` order), added one
    /// after the other in slot order.
    values_a: Vec<f64>,
    values_b: Vec<f64>,
    mask: u32,
    /// A piece of the pair moves some criterion in the direction asked for.
    favorable: bool,
    /// Sorted stage positions of the two pieces; `[u8::MAX; 2]` when the set records no full bonus.
    track: [u8; 2],
    /// `progression_level + 1` of the two pieces, descending (members only).
    levels: [u8; 2],
    mult: u64,
    /// The canonically first physical pair (candidate indices of its two slots).
    first: (u16, u16),
    gid: u32,
    /// Piece contributions of the two pieces in fixed point (members only).
    full: Vec<i64>,
}

/// The solver, prepared for one query over one candidate pool.
pub struct AccessorySolver<'a> {
    definitions: &'a [&'a AccessorySetDefinition],
    stats: &'a StatCatalogue,
    query: AccessoryGeneratorQuery,
    /// The dimensions of the solver: the query's criteria (the first `filters`) and then the extra
    /// ones the sort keys read. Only the criteria take part in satisfaction, relevance and pruning.
    criteria: Vec<Resolved>,
    filters: usize,
    sort: SortPlan,
    sets: Vec<SetData<'a>>,
    /// Candidates per slot in canonical order.
    slots: [Vec<Candidate>; DEPTH],
    pool_size: usize,
    /// Global bonus id -> (set, bonus index).
    out_set: Vec<u16>,
    out_bonus: Vec<u32>,
    full_set: Vec<u16>,
    full_bonus: Vec<u32>,
    /// Criteria at least one candidate contributes to, in criterion order.
    piece_criteria: Vec<usize>,
    criterion_class: Vec<CriterionClass>,
    /// Every physical active pair of each unit, in canonical order (`first` is its own pair).
    members: [Vec<Class>; UNITS],
    /// The same pairs folded into classes.
    classes: [Vec<Class>; UNITS],
    /// Indices into `members` / `classes`.
    members_by_set: [Vec<Vec<u32>>; UNITS],
    members_by_out: [FxMap<u32, Vec<u32>>; UNITS],
    classes_by_set: [Vec<Vec<u32>>; UNITS],
    /// `suffix_hi[unit * n + c]`: the most units `unit..` can add to criterion `c` (pieces and
    /// bonus together); `full_hi/lo[set][c]`: what that set's full-set bonus could still add.
    suffix_hi: Vec<f64>,
    suffix_lo: Vec<f64>,
    full_hi: Vec<Vec<f64>>,
    full_lo: Vec<Vec<f64>>,
    witness_exact: bool,
    rank_cap: WorkCap,
    run: Option<progressive::Run>,
    profile_cap: WorkCap,
    empty_slots: Vec<AccessorySlot>,
    empty_pairs: Vec<AttributeFamily>,
    /// Ranking walks this solver ran (tests prove a page is expanded without another one).
    #[cfg(feature = "reference")]
    rank_calls: std::sync::atomic::AtomicU64,
    #[cfg_attr(not(feature = "reference"), allow(dead_code))]
    origin: (AccessoryGeneratorQuery, Vec<AccessorySelection>),
}

/// `progression_level + 1`, so a placed piece is never the zero filler.
fn level_code(level: u8) -> u8 {
    level.saturating_add(1)
}

// -- Aggregate states ---------------------------------------------------------------------------

/// The state after some pair units. `levels` is only filled by the walks of ONE profile (they need
/// the stage advancement of the pieces to order the variants); the walks over the whole query
/// leave it zero so that states merge.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct DpKey {
    outs: [u32; UNITS],
    sums: u32,
    track: [u8; DEPTH],
    levels: [u8; DEPTH],
    pf: u8,
}
#[derive(Clone, Copy)]
struct Payload {
    count: u64,
    first: [u16; DEPTH],
}
type Layer = FxMap<DpKey, Payload>;

/// Interned running sums of the piece-fed criteria (`f64`, compared by bits) with their touched
/// mask. A pair adds its first piece and then its second, exactly as the canonical ledger does.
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
            .zip(&class.values_a)
            .zip(&class.values_b)
            .map(|((v, a), b)| (v + a) + b)
            .collect();
        let mask = mask | class.mask;
        let next = self.intern(added, mask);
        self.next.insert((id, class.gid), next);
        next
    }
}

/// What the solver knows about a complete loadout of active pairs.
struct Final {
    totals: [f64; MAX_DIMS],
    mask: u32,
    /// Global id of the full-set bonus, `NONE` when it is not active.
    full: u32,
}
/// A Stage Profile in bonus ids: the same identity as `AccessoryProfileKey`, cheap to hash.
#[derive(Clone, PartialEq, Eq, Hash)]
struct PKey {
    outs: [u32; UNITS],
    full: u32,
    totals: [i64; MAX_DIMS],
}

/// Which part of the space a walk covers.
#[derive(Clone, Copy)]
enum Restrict {
    Nothing,
    /// Disjoint ranking partitions: every stage of the first pair's set.
    FirstSet(u16),
    /// One Structural Combination: the set of each unit.
    Sets([u16; UNITS]),
    /// One set of pair bonuses (what a Stage Profile fixes).
    Outcomes([u32; UNITS]),
}

struct Ranking {
    order: Vec<(CombinationOrder, [usize; DEPTH])>,
    complete: bool,
    stats: AccessorySearchStats,
}

/// One Structural Combination of a ranking, reduced to what a page needs: its structure (to expand
/// it) and its canonical first loadout (as candidate indices, to confirm it and to name the cursor).
/// The query vector only decided the position in the listing order, which the position in the
/// ranking already carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RankedStructure {
    structure: [u16; UNITS],
    first: [u16; DEPTH],
}
impl RankedStructure {
    fn path(&self) -> [usize; DEPTH] {
        self.first.map(usize::from)
    }
}
/// The Structural Combinations of a query in listing order, as one ranking walk found them, kept
/// compactly so that any page can be expanded from it without walking again. It is plain data
/// (never mutated after `AccessorySolver::rank`) and only means something to a solver built from
/// the same query, pool and definitions, which `combinations_slice` checks.
#[derive(Debug, Clone)]
pub struct StructuralRanking {
    entries: Vec<RankedStructure>,
    complete: bool,
    stats: AccessorySearchStats,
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
    /// The work the ranking walk did (states, transitions, pool, empty slots and pairs).
    pub fn stats(&self) -> &AccessorySearchStats {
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
    pub combinations: Vec<AccessoryCombination>,
    /// Only the work of expanding this slice.
    pub stats: AccessorySearchStats,
}
struct ProfileAcc {
    first: [u16; DEPTH],
    count: u64,
}
struct Forward {
    layers: Vec<Layer>,
    finals: Layer,
    complete: bool,
}
struct Graph {
    layers: Vec<Layer>,
    only_first: Option<usize>,
    suffix: Vec<FxMap<DpKey, Vec<u64>>>,
}
impl Graph {
    fn root(&self, group: usize) -> u64 {
        self.suffix
            .first()
            .and_then(|layer| layer.values().next())
            .map_or(0, |counts| counts[group])
    }
}

impl<'a> AccessorySolver<'a> {
    /// Prepares a search. Every pool entry must be reproducible by the definitions
    /// (`check_accessory_selection`); duplicates are ignored.
    pub fn new(
        query: &AccessoryGeneratorQuery,
        pool: &[AccessorySelection],
        definitions: &'a [&'a AccessorySetDefinition],
        stats: &'a StatCatalogue,
    ) -> Solved<Self> {
        Self::new_sorted(query, &[], pool, definitions, stats)
    }
    /// The same, listing the results in the order of `sort` (see `sort_order`). The sort never
    /// changes which loadouts satisfy the query, only how they are listed; with no keys it is
    /// exactly `new`.
    pub fn new_sorted(
        query: &AccessoryGeneratorQuery,
        sort: &[SortKey],
        pool: &[AccessorySelection],
        definitions: &'a [&'a AccessorySetDefinition],
        stats: &'a StatCatalogue,
    ) -> Solved<Self> {
        validate(&query.criteria).map_err(|e| GeneratorError::InvalidCriteria(e.0))?;
        if query.criteria.len() > MAX_CRITERIA {
            return Err(GeneratorError::InvalidCriteria(format!(
                "A search takes at most {MAX_CRITERIA} criteria"
            )));
        }
        let kinds_all = accessory_generator_kinds(definitions, ContributionSource::TotalAccessory)?;
        let kinds_query = match query.source {
            ContributionSource::SetBonuses => accessory_contribution_kinds(definitions)?,
            ContributionSource::TotalAccessory => kinds_all.clone(),
        };
        let mut full_index = FullIndex::new();
        for (stat, list) in &kinds_all {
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
                    kind: resolve_kind(&kinds_query, c, stats)
                        .map_err(|e| GeneratorError::InvalidCriteria(e.0))?,
                    stat: StatId(canonical_stat_id(&c.stat_id.0).to_string()),
                    criterion: c.clone(),
                })
            })
            .collect::<Solved<Vec<_>>>()?;
        let filters = criteria.len();
        let sort_plan = SortPlan::resolve(sort, &mut criteria, &kinds_query, stats)?;
        let n = criteria.len();
        // Relevance reads the query's criteria only: a sort dimension never makes a set relevant.
        let favorable_of = |t: &Tally| {
            criteria[..filters].iter().enumerate().any(|(i, c)| {
                t.mask & (1 << i) != 0 && moves_favorably(c.criterion.comparator, t.values[i])
            })
        };

        // Validity is the shared check's; sorting and de-duplicating give the canonical order.
        let mut unique: BTreeMap<(ContentId, PieceId, u8), (AccessorySlot, AccessorySelection)> =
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
            check_accessory_selection(piece.slot, selection, definitions)
                .map_err(|issue| GeneratorError::InvalidPool { index, issue })?;
            unique
                .entry((
                    selection.set_id.clone(),
                    selection.piece_id.clone(),
                    progression_level(&selection.stage),
                ))
                .or_insert((piece.slot, selection.clone()));
        }

        let owner = unbound_wearer("accessory");
        let mut set_ids: Vec<&ContentId> = unique.keys().map(|k| &k.0).collect();
        set_ids.dedup();
        let (mut sets, mut pair_total, mut full_total) = (vec![], 0u32, 0u32);
        for id in &set_ids {
            let definition = definitions
                .iter()
                .copied()
                .find(|d| d.id == **id)
                .ok_or_else(|| GeneratorError::Evaluation(format!("Unknown accessory set {id}")))?;
            check_canonical_pair_bonuses(definition)?;
            let stages = accessory_progression(definition)?.stages;
            if stages.len() >= usize::from(u8::MAX) {
                return Err(GeneratorError::Evaluation("Too many set stages".into()));
            }
            let mut pairs = vec![];
            for bonus in definition
                .pair_bonuses
                .iter()
                .chain(definition.variants.iter().flat_map(|v| &v.pair_bonuses))
            {
                let mut key = bonus.required_slots;
                key.sort();
                let family = ACCESSORY_PAIRS
                    .iter()
                    .position(|(_, slots)| *slots == key)
                    .ok_or_else(|| {
                        GeneratorError::Evaluation(format!(
                            "Pair bonus of {} does not use a canonical accessory pair",
                            definition.id
                        ))
                    })?;
                let source = BuildSource {
                    set_id: definition.id.clone(),
                    stage: bonus.stage.clone(),
                    piece_id: None,
                    threshold: Some(2),
                    pair: Some(ACCESSORY_PAIRS[family].0),
                };
                let t = bonus_tally(
                    &definition.id,
                    &owner,
                    &bonus.effects,
                    &source,
                    &criteria,
                    &full_index,
                );
                pairs.push(PairBonusData {
                    bonus,
                    family,
                    level: progression_level(&bonus.stage),
                    favorable: favorable_of(&t),
                    tally: t,
                });
            }
            let mut fulls = vec![];
            for bonus in definition.full_set_bonus.iter().chain(
                definition
                    .variants
                    .iter()
                    .filter_map(|v| v.full_set_bonus.as_ref()),
            ) {
                let source = BuildSource {
                    set_id: definition.id.clone(),
                    stage: bonus.stage.clone(),
                    piece_id: None,
                    threshold: Some(bonus.required_pieces),
                    pair: None,
                };
                let t = bonus_tally(
                    &definition.id,
                    &owner,
                    &bonus.effects,
                    &source,
                    &criteria,
                    &full_index,
                );
                fulls.push(FullBonusData {
                    bonus,
                    level: progression_level(&bonus.stage),
                    favorable: favorable_of(&t),
                    tally: t,
                });
            }
            let (pair_base, full_base) = (pair_total, full_total);
            pair_total += pairs.len() as u32;
            full_total += fulls.len() as u32;
            sets.push(SetData {
                definition,
                stages,
                pairs,
                fulls,
                pair_base,
                full_base,
            });
        }
        if sets.len() >= usize::from(u16::MAX) {
            return Err(GeneratorError::Evaluation("Too many accessory sets".into()));
        }
        let (mut out_set, mut out_bonus, mut full_set, mut full_bonus) =
            (vec![], vec![], vec![], vec![]);
        for (set, data) in sets.iter().enumerate() {
            for b in 0..data.pairs.len() {
                out_set.push(set as u16);
                out_bonus.push(b as u32);
            }
            for b in 0..data.fulls.len() {
                full_set.push(set as u16);
                full_bonus.push(b as u32);
            }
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
            // Under `SetBonuses` the pieces do not take part in the criteria; they still differ in
            // everything else (the representative and the trade-offs read `full_fixed`).
            let t = match query.source {
                ContributionSource::SetBonuses => Tally {
                    values: vec![0.0; n],
                    mask: 0,
                    full: t.full,
                },
                ContributionSource::TotalAccessory => t,
            };
            slots[depth].push(Candidate {
                selection: selection.clone(),
                set,
                stage,
                level: progression_level(&selection.stage),
                favorable: favorable_of(&t),
                tally: t,
                full_fixed,
            });
        }
        if slots.iter().any(|s| s.len() >= usize::from(u16::MAX)) {
            return Err(GeneratorError::Evaluation(
                "Too many candidates in a slot".into(),
            ));
        }

        // Criteria classes from what really contributes.
        let piece_mask = slots
            .iter()
            .flatten()
            .fold(0u32, |mask, cand| mask | cand.tally.mask);
        let bonus_mask = sets.iter().fold(0u32, |mask, s| {
            let pairs = s.pairs.iter().fold(0u32, |m, b| m | b.tally.mask);
            let fulls = s.fulls.iter().fold(0u32, |m, b| m | b.tally.mask);
            mask | pairs | fulls
        });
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

        // Pair units: every physical pair of one set that activates a recorded bonus.
        let mut members: [Vec<Class>; UNITS] = std::array::from_fn(|_| vec![]);
        let mut classes: [Vec<Class>; UNITS] = std::array::from_fn(|_| vec![]);
        let mut gid = 0u32;
        for unit in 0..UNITS {
            let mut chosen: HashMap<(usize, usize, usize), Option<u32>> = HashMap::new();
            let mut folded: HashMap<FoldKey, usize> = HashMap::new();
            for (ia, a) in slots[2 * unit].iter().enumerate() {
                for (ib, b) in slots[2 * unit + 1].iter().enumerate() {
                    if a.set != b.set {
                        continue;
                    }
                    let bonus = match chosen.get(&(a.set, a.stage, b.stage)) {
                        Some(known) => *known,
                        None => {
                            let found = select_pair_bonus(
                                sets[a.set].definition,
                                ACCESSORY_PAIRS[unit].1,
                                &[
                                    sets[a.set].stages[a.stage].clone(),
                                    sets[a.set].stages[b.stage].clone(),
                                ],
                            )?
                            .map(|picked| {
                                sets[a.set]
                                    .pairs
                                    .iter()
                                    .position(|p| std::ptr::eq(p.bonus, picked))
                                    .map(|p| p as u32)
                                    .ok_or_else(|| {
                                        GeneratorError::Evaluation("Unknown selected bonus".into())
                                    })
                            })
                            .transpose()?;
                            chosen.insert((a.set, a.stage, b.stage), found);
                            found
                        }
                    };
                    // Active pairs only: a pair without a recorded bonus is outside this search.
                    let Some(bonus) = bonus else { continue };
                    debug_assert_eq!(sets[a.set].pairs[bonus as usize].family, unit);
                    let mut positions = [a.stage as u8, b.stage as u8];
                    positions.sort_unstable();
                    let track = if sets[a.set].fulls.is_empty() {
                        [u8::MAX; 2]
                    } else {
                        positions
                    };
                    let mut levels = [level_code(a.level), level_code(b.level)];
                    levels.sort_unstable_by(|x, y| y.cmp(x));
                    let values_a: Vec<f64> =
                        piece_criteria.iter().map(|c| a.tally.values[*c]).collect();
                    let values_b: Vec<f64> =
                        piece_criteria.iter().map(|c| b.tally.values[*c]).collect();
                    let out = sets[a.set].pair_base + bonus;
                    let mask = a.tally.mask | b.tally.mask;
                    // Only the Relevance rule reads it; otherwise it must not split states.
                    let favorable = query.relevance == Relevance::EverySetContributes
                        && (a.favorable || b.favorable);
                    let key = (
                        a.set as u16,
                        out,
                        values_a.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                        values_b.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                        mask,
                        favorable,
                        track,
                    );
                    let first = (ia as u16, ib as u16);
                    let full: Vec<i64> = a
                        .full_fixed
                        .iter()
                        .zip(&b.full_fixed)
                        .map(|(x, y)| x + y)
                        .collect();
                    let class = *folded.entry(key).or_insert_with(|| {
                        classes[unit].push(Class {
                            set: a.set as u16,
                            out,
                            values_a: values_a.clone(),
                            values_b: values_b.clone(),
                            mask,
                            favorable,
                            track,
                            levels,
                            mult: 0,
                            first,
                            gid,
                            full: vec![],
                        });
                        gid += 1;
                        classes[unit].len() - 1
                    });
                    classes[unit][class].mult += 1;
                    members[unit].push(Class {
                        set: a.set as u16,
                        out,
                        values_a,
                        values_b,
                        mask,
                        favorable,
                        track,
                        levels,
                        mult: 1,
                        first,
                        gid,
                        full,
                    });
                    gid += 1;
                }
            }
        }
        let mut members_by_set: [Vec<Vec<u32>>; UNITS] =
            std::array::from_fn(|_| vec![vec![]; sets.len()]);
        let mut members_by_out: [FxMap<u32, Vec<u32>>; UNITS] =
            std::array::from_fn(|_| FxMap::default());
        let mut classes_by_set: [Vec<Vec<u32>>; UNITS] =
            std::array::from_fn(|_| vec![vec![]; sets.len()]);
        for unit in 0..UNITS {
            for (index, m) in members[unit].iter().enumerate() {
                members_by_set[unit][usize::from(m.set)].push(index as u32);
                members_by_out[unit]
                    .entry(m.out)
                    .or_default()
                    .push(index as u32);
            }
            for (index, c) in classes[unit].iter().enumerate() {
                classes_by_set[unit][usize::from(c.set)].push(index as u32);
            }
        }

        // Safe bounds: the extremes any completion can reach, piece stats and bonuses together.
        let combined = |class: &Class, c: usize| {
            let mut v = out_value(&sets, &out_set, &out_bonus, class.out, c);
            if let Some(j) = piece_criteria.iter().position(|p| *p == c) {
                v += class.values_a[j] + class.values_b[j];
            }
            v
        };
        let mut suffix_hi = vec![0.0; (UNITS + 1) * n];
        let mut suffix_lo = vec![0.0; (UNITS + 1) * n];
        for unit in (0..UNITS).rev() {
            for c in 0..n {
                let (hi, lo) = classes[unit].iter().fold((None, None), |(hi, lo), class| {
                    let v = combined(class, c);
                    (
                        Some(hi.map_or(v, |h: f64| h.max(v))),
                        Some(lo.map_or(v, |l: f64| l.min(v))),
                    )
                });
                suffix_hi[unit * n + c] = suffix_hi[(unit + 1) * n + c] + hi.unwrap_or(0.0);
                suffix_lo[unit * n + c] = suffix_lo[(unit + 1) * n + c] + lo.unwrap_or(0.0);
            }
        }
        // What the full-set bonus of each set could still add (or stay inactive, adding nothing).
        let mut full_hi = vec![vec![0.0f64; n]; sets.len()];
        let mut full_lo = vec![vec![0.0f64; n]; sets.len()];
        for (set, data) in sets.iter().enumerate() {
            for f in &data.fulls {
                for c in 0..n {
                    full_hi[set][c] = full_hi[set][c].max(f.tally.values[c]);
                    full_lo[set][c] = full_lo[set][c].min(f.tally.values[c]);
                }
            }
        }

        let empty_slots = SLOTS
            .iter()
            .zip(&slots)
            .filter(|(_, c)| c.is_empty())
            .map(|(s, _)| *s)
            .collect();
        let empty_pairs = (0..UNITS)
            .filter(|u| members[*u].is_empty())
            .map(|u| ACCESSORY_PAIRS[u].0)
            .collect();
        Ok(Self {
            definitions,
            stats,
            query: query.clone(),
            criteria,
            filters,
            sort: sort_plan,
            sets,
            pool_size: unique.len(),
            slots,
            out_set,
            out_bonus,
            full_set,
            full_bonus,
            piece_criteria,
            criterion_class,
            members,
            classes,
            members_by_set,
            members_by_out,
            classes_by_set,
            suffix_hi,
            suffix_lo,
            full_hi,
            full_lo,
            witness_exact,
            rank_cap: RANK_CAP,
            run: None,
            profile_cap: PROFILE_CAP,
            empty_slots,
            empty_pairs,
            #[cfg(feature = "reference")]
            rank_calls: std::sync::atomic::AtomicU64::new(0),
            origin: (query.clone(), pool.to_vec()),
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
    /// How many complete loadouts the pool can form, before any restriction or aggregation.
    pub fn search_space(&self) -> f64 {
        self.slots.iter().map(|s| s.len() as f64).product()
    }
    /// How each criterion's total is formed in this pool and source, in query order.
    pub fn criterion_classes(&self) -> &[CriterionClass] {
        &self.criterion_class[..self.filters]
    }
    /// Physical active pairs of each unit (Force, Chakra, Agility, Power) and the classes they fold
    /// into. For tests and statistics.
    pub fn unit_sizes(&self) -> [(usize, usize); UNITS] {
        std::array::from_fn(|u| (self.members[u].len(), self.classes[u].len()))
    }
    /// The M9 exhaustive solver over the same query and pool: the test oracle.
    #[cfg(feature = "reference")]
    pub fn reference(&self) -> Solved<super::accessory_generator_reference::ReferenceSolver<'a>> {
        super::accessory_generator_reference::ReferenceSolver::new(
            &self.origin.0,
            &self.origin.1,
            self.definitions,
            self.stats,
        )
    }

    fn initial_stats(&self) -> AccessorySearchStats {
        AccessorySearchStats {
            pool_size: self.pool_size,
            search_space: self.search_space(),
            empty_slots: self.empty_slots.clone(),
            empty_pairs: self.empty_pairs.clone(),
            ..AccessorySearchStats::default()
        }
    }
    fn no_complete_loadout(&self) -> bool {
        !self.empty_slots.is_empty() || !self.empty_pairs.is_empty()
    }

    // -- Public searches ------------------------------------------------------------------------

    /// The Structural Combinations of the query in their listing order, `limit` of them from
    /// `cursor` (inclusive), each with all its Stage Profiles in their own listing order.
    ///
    /// The order needs every combination's best query vector, so one aggregation over the four
    /// pair units first finds each structure (by its canonical first loadout) and the best vector
    /// any of its loadouts reaches; no concrete loadout is visited. Combinations sort by that
    /// vector and then by their canonical key. The cursor is a complete loadout, the canonical
    /// first one of the next combination, so continuing never repeats or skips one, however the
    /// pages are cut. Only the combinations of the page are expanded into their profiles and
    /// counts.
    pub fn combinations_page(
        &self,
        cursor: Option<&ManualAccessoryLoadout>,
        limit: usize,
    ) -> Solved<AccessoryCombinationPage> {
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
                let structure = self
                    .structure_of_path(&path)
                    .map_err(GeneratorError::InvalidCursor)?;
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
        Ok(AccessoryCombinationPage {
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
        let mut stats = AccessorySearchStats::default();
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

    /// A window of the Concrete Variants of one Stage Profile in their listing order
    /// (`AccessoryVariantOrder`, then the canonical key): `limit` variants from position `offset`.
    ///
    /// Nothing is enumerated to reach it. The profile's state graph (a few states per unit) is
    /// indexed backwards: for every state, how many completions end in the profile, per listing
    /// group (the distinct stage-advancement vectors of the eight pieces; the criteria totals are
    /// equal inside a profile). That gives the total, and the window is unranked by descending the
    /// graph in canonical order and skipping whole branches by their counts. Only the window's
    /// loadouts (at most `limit`) are evaluated by the canonical evaluator.
    pub fn variants_window(
        &self,
        profile: &AccessoryProfileKey,
        offset: usize,
        limit: usize,
    ) -> Solved<AccessoryVariantsWindow> {
        if limit == 0 {
            return Err(GeneratorError::InvalidLimit(
                "A page needs at least one result".into(),
            ));
        }
        let key = self.profile_ikey(profile)?;
        let stats = self.initial_stats();
        let empty = |stats: AccessorySearchStats| AccessoryVariantsWindow {
            total: 0,
            complete: true,
            offset,
            solutions: vec![],
            stats,
        };
        if self.no_complete_loadout() {
            return Ok(empty(stats));
        }
        let mut dp = Dp::new(self, self.profile_cap, stats);
        let (graphs, complete) = dp.profile_graphs(&key)?;
        let mut groups: BTreeMap<[u8; DEPTH], usize> = BTreeMap::new();
        for graph in &graphs {
            for fkey in graph.layers[UNITS].keys() {
                if dp.belongs(fkey, &key)? {
                    groups.entry(group_of(&fkey.levels)).or_insert(0);
                }
            }
        }
        for (index, (_, slot)) in groups.iter_mut().enumerate() {
            *slot = index;
        }
        let group_count = groups.len();
        if group_count == 0 {
            return Ok(AccessoryVariantsWindow {
                total: 0,
                complete,
                offset,
                solutions: vec![],
                stats: dp.stats,
            });
        }
        let mut graphs = graphs;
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
                dp.extract(graph, &key, group, &mut skip, &mut take, &mut picked);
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
        Ok(AccessoryVariantsWindow {
            total,
            complete,
            offset,
            solutions,
            stats,
        })
    }

    /// How two loadouts of this pool are listed relative to each other for this query: the
    /// `AccessoryVariantOrder` of each, then the canonical key of the eight selections. Public so
    /// tests can check the order rules directly.
    pub fn compare_variants(
        &self,
        a: &ManualAccessoryLoadout,
        b: &ManualAccessoryLoadout,
    ) -> Solved<std::cmp::Ordering> {
        let key =
            |loadout: &ManualAccessoryLoadout| -> Solved<(AccessoryVariantOrder, [usize; DEPTH])> {
                let path = self
                    .path_of(loadout)
                    .map_err(GeneratorError::InvalidCursor)?;
                let mut dp = Dp::new(self, self.profile_cap, AccessorySearchStats::default());
                let state = dp.state_of_path(&path)?;
                let eval = dp.finish(&state)?;
                Ok((
                    AccessoryVariantOrder {
                        criteria: self.eval_vector(&eval),
                        stages: group_of(&state.levels),
                    },
                    path,
                ))
            };
        Ok(key(a)?.cmp(&key(b)?))
    }
    /// The fast path's total for each criterion for one loadout (`None`: nothing contributed to
    /// it). Public so tests can prove it equals the canonical evaluator's.
    pub fn fast_totals(&self, loadout: &ManualAccessoryLoadout) -> Solved<Vec<Option<f64>>> {
        let path = self
            .path_of(loadout)
            .map_err(GeneratorError::InvalidCursor)?;
        let mut dp = Dp::new(self, self.profile_cap, AccessorySearchStats::default());
        let state = dp.state_of_path(&path)?;
        let eval = dp.finish(&state)?;
        Ok((0..self.filters)
            .map(|i| (eval.mask & (1 << i) != 0).then_some(eval.totals[i]))
            .collect())
    }
    /// The Stage Profile a loadout of this pool belongs to for this query (whether or not it
    /// satisfies the query). Public so tests can check the identity rules directly.
    pub fn profile_of(&self, loadout: &ManualAccessoryLoadout) -> Solved<AccessoryProfileKey> {
        let path = self
            .path_of(loadout)
            .map_err(GeneratorError::InvalidCursor)?;
        let mut dp = Dp::new(self, self.profile_cap, AccessorySearchStats::default());
        let state = dp.state_of_path(&path)?;
        let eval = dp.finish(&state)?;
        Ok(self.profile_key(&self.pkey(&state, &eval)))
    }

    // -- Keys and conversions ---------------------------------------------------------------------

    fn path_of(
        &self,
        loadout: &ManualAccessoryLoadout,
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
    fn loadout_of(&self, path: &[usize; DEPTH]) -> ManualAccessoryLoadout {
        let pick = |d: usize| Some(self.slots[d][path[d]].selection.clone());
        ManualAccessoryLoadout {
            headband: pick(0),
            necklace: pick(1),
            pendant: pick(2),
            amulet: pick(3),
            bangle: pick(4),
            bracelet: pick(5),
            gloves: pick(6),
            ring: pick(7),
        }
    }
    /// The set of each pair of a concrete path; the two pieces of a pair must be of one set.
    fn structure_of_path(
        &self,
        path: &[usize; DEPTH],
    ) -> std::result::Result<[u16; UNITS], String> {
        let mut structure = [0u16; UNITS];
        for (unit, slot) in structure.iter_mut().enumerate() {
            let (a, b) = (
                &self.slots[2 * unit][path[2 * unit]],
                &self.slots[2 * unit + 1][path[2 * unit + 1]],
            );
            if a.set != b.set {
                return Err(format!(
                    "The pieces of the {:?} pair belong to two sets",
                    ACCESSORY_PAIRS[unit].0
                ));
            }
            *slot = a.set as u16;
        }
        Ok(structure)
    }
    fn pkey(&self, state: &DpKey, eval: &Final) -> PKey {
        let mut totals = [NO_TOTAL; MAX_DIMS];
        for (i, v) in eval.totals[..self.criteria.len()].iter().enumerate() {
            if eval.mask & (1 << i) != 0 {
                totals[i] = fixed(*v);
            }
        }
        PKey {
            outs: state.outs,
            full: eval.full,
            totals,
        }
    }
    fn structure_of(&self, outs: &[u32; UNITS]) -> [u16; UNITS] {
        std::array::from_fn(|u| self.out_set[outs[u] as usize])
    }
    fn pair_data(&self, out: u32) -> &PairBonusData<'a> {
        &self.sets[usize::from(self.out_set[out as usize])].pairs
            [self.out_bonus[out as usize] as usize]
    }
    fn full_data(&self, full: u32) -> &FullBonusData<'a> {
        &self.sets[usize::from(self.full_set[full as usize])].fulls
            [self.full_bonus[full as usize] as usize]
    }
    fn set_pairs(&self, structure: &[u16; UNITS]) -> Vec<PairSet> {
        structure
            .iter()
            .enumerate()
            .map(|(u, set)| PairSet {
                family: ACCESSORY_PAIRS[u].0,
                set_id: self.sets[usize::from(*set)].definition.id.clone(),
            })
            .collect()
    }
    fn profile_key(&self, key: &PKey) -> AccessoryProfileKey {
        AccessoryProfileKey {
            pairs: key
                .outs
                .iter()
                .enumerate()
                .map(|(u, out)| {
                    let set = usize::from(self.out_set[*out as usize]);
                    ProfilePair {
                        family: ACCESSORY_PAIRS[u].0,
                        set_id: self.sets[set].definition.id.clone(),
                        stage: self.pair_data(*out).bonus.stage.0.clone(),
                    }
                })
                .collect(),
            full_set: (key.full != NONE).then(|| {
                let set = usize::from(self.full_set[key.full as usize]);
                ProfileFull {
                    set_id: self.sets[set].definition.id.clone(),
                    stage: self.full_data(key.full).bonus.stage.0.clone(),
                }
            }),
            totals: key.totals[..self.criteria.len()]
                .iter()
                .map(|t| (*t != NO_TOTAL).then_some(*t))
                .collect(),
        }
    }
    /// A public Stage Profile key read back into bonus ids, checking that it describes a profile of
    /// this pool and query.
    fn profile_ikey(&self, key: &AccessoryProfileKey) -> Solved<PKey> {
        let bad = |why: &str| GeneratorError::InvalidProfile(why.to_string());
        if key.totals.len() != self.criteria.len() {
            return Err(bad("The profile does not match the criteria of the query"));
        }
        if key.pairs.len() != UNITS {
            return Err(bad("A profile names the bonus of each of the four pairs"));
        }
        let set_index = |id: &ContentId| {
            self.sets
                .iter()
                .position(|d| d.definition.id == *id)
                .ok_or_else(|| bad("The profile uses a set that is not in the pool"))
        };
        let mut outs = [NONE; UNITS];
        for (u, pair) in key.pairs.iter().enumerate() {
            if pair.family != ACCESSORY_PAIRS[u].0 {
                return Err(bad(
                    "The pairs of a profile come in the order Force, Chakra, Agility, Power",
                ));
            }
            let set = set_index(&pair.set_id)?;
            let bonus = self.sets[set]
                .pairs
                .iter()
                .position(|b| b.family == u && b.bonus.stage.0 == pair.stage)
                .ok_or_else(|| {
                    bad("The profile names a pair bonus that the set does not record")
                })?;
            outs[u] = self.sets[set].pair_base + bonus as u32;
        }
        let full = match &key.full_set {
            None => NONE,
            Some(full) => {
                let set = set_index(&full.set_id)?;
                if self
                    .structure_of(&outs)
                    .iter()
                    .any(|s| usize::from(*s) != set)
                {
                    return Err(bad("A full-set bonus needs all four pairs from its set"));
                }
                let bonus = self.sets[set]
                    .fulls
                    .iter()
                    .position(|b| b.bonus.stage.0 == full.stage)
                    .ok_or_else(|| {
                        bad("The profile names a full-set bonus that the set does not record")
                    })?;
                self.sets[set].full_base + bonus as u32
            }
        };
        let mut totals = [NO_TOTAL; MAX_DIMS];
        for (slot, total) in totals.iter_mut().zip(&key.totals) {
            *slot = total.unwrap_or(NO_TOTAL);
        }
        Ok(PKey { outs, full, totals })
    }

    // -- Ordering ---------------------------------------------------------------------------------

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
            let at = keys + i;
            vector[at] = match total(i) {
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
    fn eval_vector(&self, eval: &Final) -> [i64; ORDER_WIDTH] {
        self.query_vector(|i| (eval.mask & (1 << i) != 0).then(|| fixed(eval.totals[i])))
    }
    fn profile_order(&self, key: &PKey) -> ProfileOrder {
        let mut progression = [256u16; UNITS + 1];
        let mut canonical = [256u16; UNITS + 1];
        for (i, out) in key.outs.iter().enumerate() {
            let level = self.pair_data(*out).level;
            progression[i] = 255 - u16::from(level);
            canonical[i] = u16::from(level);
        }
        if key.full != NONE {
            let level = self.full_data(key.full).level;
            progression[UNITS] = 255 - u16::from(level);
            canonical[UNITS] = u16::from(level);
        }
        progression.sort_unstable();
        ProfileOrder {
            criteria: self.query_vector(|i| (key.totals[i] != NO_TOTAL).then_some(key.totals[i])),
            progression,
            canonical,
            totals: key.totals,
        }
    }

    // -- Query -------------------------------------------------------------------------------------

    /// The query's ALL/ANY over exact totals.
    fn satisfied(&self, totals: &[f64], mask: u32) -> bool {
        let holds = |i: usize| {
            let c = &self.criteria[i].criterion;
            mask & (1 << i) != 0 && c.comparator.holds(totals[i], c.value)
        };
        match self.query.match_mode {
            MatchMode::All => (0..self.filters).all(holds),
            MatchMode::Any => (0..self.filters).any(holds),
        }
    }
    /// Whether every distinct set of a loadout of active pairs contributes, through an active
    /// effect, in the direction the comparators ask for. `pf` marks the pairs whose pieces do.
    fn relevant(&self, state: &DpKey, full: u32) -> bool {
        if self.query.relevance == Relevance::AnyValid {
            return true;
        }
        let structure = self.structure_of(&state.outs);
        (0..UNITS).all(|unit| {
            let set = structure[unit];
            if structure[..unit].contains(&set) {
                return true;
            }
            (0..UNITS).any(|u| {
                structure[u] == set
                    && (self.pair_data(state.outs[u]).favorable || state.pf & (1 << u) != 0)
            }) || (full != NONE
                && self.full_set[full as usize] == set
                && self.full_data(full).favorable)
        })
    }

    // -- Bounds ------------------------------------------------------------------------------------

    /// Whether some completion of a state (`done` units placed) could still satisfy the query. It
    /// only says "no" when that is certain: each criterion's total is bounded above by what is
    /// placed (piece sums and chosen bonuses), the best class of every remaining unit and the best
    /// full-set bonus (which may also stay inactive), and below by the mirror image. The full-set
    /// bonus can only be added while every pair placed so far belongs to one set that records one
    /// (`full_of` names that set): once two sets are mixed it is out of reach. Anything uncertain
    /// answers "yes".
    fn feasible(&self, done: usize, acc: &[f64; MAX_DIMS], full_of: Option<usize>) -> bool {
        let n = self.criteria.len();
        let mut any = false;
        for (c, resolved) in self.criteria[..self.filters].iter().enumerate() {
            let Criterion {
                comparator, value, ..
            } = resolved.criterion;
            let possible = if resolved.kind.is_none() {
                false
            } else {
                let (full_hi, full_lo) = full_of.map_or((0.0, 0.0), |set| {
                    (self.full_hi[set][c], self.full_lo[set][c])
                });
                let hi = acc[c] + self.suffix_hi[done * n + c] + full_hi;
                let lo = acc[c] + self.suffix_lo[done * n + c] + full_lo;
                let above = hi + slack(hi, value) >= value;
                let below = lo - slack(lo, value) <= value;
                match comparator {
                    Comparator::Gte | Comparator::Gt => above,
                    Comparator::Lte | Comparator::Lt => below,
                    Comparator::Eq => above && below,
                }
            };
            match self.query.match_mode {
                MatchMode::All if !possible => return false,
                MatchMode::Any if possible => any = true,
                _ => {}
            }
        }
        self.query.match_mode == MatchMode::All || any
    }

    // -- Ranking and combinations -------------------------------------------------------------------

    /// One aggregation over every loadout of the query: the Structural Combinations it finds, each
    /// with its canonical first loadout and the best query vector any of its loadouts reaches, in
    /// listing order. When the work cap is reached the walk continues first-candidate by
    /// first-candidate (canonical order) and keeps only what it completed: `complete` is false.
    fn rank_structures(&self, exact_only: bool) -> Solved<Ranking> {
        #[cfg(feature = "reference")]
        self.rank_calls
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stats = self.initial_stats();
        if self.no_complete_loadout() {
            return Ok(Ranking {
                order: vec![],
                complete: true,
                stats,
            });
        }
        let mut dp = Dp::new(self, self.rank_cap, stats);
        let mut ranked: FxMap<[u16; UNITS], ([u16; DEPTH], [i64; ORDER_WIDTH])> = FxMap::default();
        let whole = dp.forward(Restrict::Nothing, None, false, false)?;
        let complete = if whole.complete {
            dp.collect_ranked(&whole.finals, &mut ranked)?;
            true
        } else if exact_only {
            false
        } else {
            dp.restart_budget();
            for candidate in 0..self.slots[0].len() {
                let part = dp.forward(Restrict::Nothing, Some(candidate), false, false)?;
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

    /// One Structural Combination with its Stage Profiles, from one aggregation restricted to its
    /// structure. The second value counts profiles the canonical evaluator did not confirm (always
    /// zero unless it disagrees on a floating-point tolerance boundary; such a profile is not
    /// returned); the third is the work the walks did.
    fn build_combination(
        &self,
        structure: &[u16; UNITS],
    ) -> Solved<(Option<AccessoryCombination>, u64, AccessorySearchStats)> {
        let mut dp = Dp::new(self, self.profile_cap, AccessorySearchStats::default());
        let mut profiles: FxMap<PKey, ProfileAcc> = FxMap::default();
        let restrict = Restrict::Sets(*structure);
        let whole = dp.forward(restrict, None, false, false)?;
        let complete = if whole.complete {
            dp.collect_profiles(&whole.finals, &mut profiles)?;
            true
        } else {
            dp.restart_budget();
            for candidate in 0..self.slots[0].len() {
                let part = dp.forward(restrict, Some(candidate), false, false)?;
                if !part.complete {
                    break;
                }
                dp.collect_profiles(&part.finals, &mut profiles)?;
            }
            false
        };
        let mut stats = std::mem::take(&mut dp.stats);
        let mut ordered: Vec<(PKey, ProfileAcc)> = profiles.into_iter().collect();
        ordered.sort_by_cached_key(|(key, _)| self.profile_order(key));
        let (mut out, mut rejected, mut variant_count) = (vec![], 0, 0);
        for (key, acc) in ordered {
            // Dominance is only known when every variant was accounted for and the contributions
            // can be compared exactly.
            let known = complete && self.witness_exact;
            let dominant = if known {
                let mut walk = Dp::new(self, self.profile_cap, AccessorySearchStats::default());
                let found = walk.witness(&key)?;
                stats.absorb(&walk.stats);
                found
            } else {
                None
            };
            let Some(representative) =
                self.confirm(&dominant.unwrap_or(acc.first.map(usize::from)))?
            else {
                rejected += 1;
                continue;
            };
            variant_count += acc.count;
            out.push(AccessoryProfile {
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
        let combination = (!out.is_empty()).then(|| AccessoryCombination {
            sets: self.set_pairs(structure),
            profiles: out,
            complete,
            variant_count,
        });
        Ok((combination, rejected, stats))
    }

    // -- The canonical evaluator -----------------------------------------------------------------

    /// The canonical evaluator's verdict on a loadout the fast path accepted.
    fn confirm(&self, path: &[usize; DEPTH]) -> Solved<Option<GeneratedLoadout>> {
        let loadout = self.loadout_of(path);
        let result = evaluate_accessory_build_for(&loadout, self.definitions, self.stats, None)?;
        if !result
            .pairs
            .iter()
            .all(|p| matches!(p.state, BonusState::Active))
        {
            return Ok(None);
        }
        let outcomes = self.outcomes(&result.ledger);
        let matched = match self.query.match_mode {
            MatchMode::All => outcomes.iter().all(|o| o.matched),
            MatchMode::Any => outcomes.iter().any(|o| o.matched),
        };
        if !matched || !self.canonical_relevance(&result.ledger) {
            return Ok(None);
        }
        let sort_values = self
            .sort
            .values(&self.criteria, &result.ledger, &|b| self.counts(b));
        Ok(Some(GeneratedLoadout {
            loadout,
            result,
            outcomes,
            sort_values,
        }))
    }
    /// Whether a ledger entry takes part in the criteria under the chosen source.
    fn counts(&self, b: &BuildContribution) -> bool {
        self.query.source == ContributionSource::TotalAccessory || b.source.piece_id.is_none()
    }
    /// Criterion outcomes from the canonical ledger, in ledger order.
    pub fn outcomes(&self, ledger: &[BuildContribution]) -> Vec<CriterionOutcome> {
        self.criteria[..self.filters]
            .iter()
            .map(|c| {
                let parts: Vec<ContributionPart> = ledger
                    .iter()
                    .filter(|b| {
                        self.counts(b)
                            && aggregable(&b.entry)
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
    /// The Relevance rule read from the canonical ledger: per set, per element (one piece, one
    /// pair bonus, the full-set bonus), the element's net contribution to each criterion; the set
    /// contributes when some element moves some criterion in the direction its comparator asks.
    pub(crate) fn canonical_relevance(&self, ledger: &[BuildContribution]) -> bool {
        if self.query.relevance == Relevance::AnyValid {
            return true;
        }
        type Element = (ContentId, Option<PieceId>, Option<usize>, bool);
        let mut nets: BTreeMap<Element, Vec<f64>> = BTreeMap::new();
        let mut used: BTreeSet<ContentId> = BTreeSet::new();
        for b in ledger {
            used.insert(b.source.set_id.clone());
            if !self.counts(b) || !aggregable(&b.entry) {
                continue;
            }
            let pair = b
                .source
                .pair
                .and_then(|f| ACCESSORY_PAIRS.iter().position(|(family, _)| *family == f));
            let element = (
                b.source.set_id.clone(),
                b.source.piece_id.clone(),
                pair,
                b.source.piece_id.is_none() && pair.is_none(),
            );
            for (i, c) in self.criteria[..self.filters].iter().enumerate() {
                if counts_toward(
                    &b.entry.stat_id,
                    &ContributionKind::of(&b.entry),
                    &c.stat,
                    c.kind.as_ref(),
                ) {
                    nets.entry(element.clone())
                        .or_insert_with(|| vec![0.0; self.filters])[i] += b.entry.value;
                }
            }
        }
        used.iter().all(|set| {
            nets.iter().any(|((owner, ..), values)| {
                owner == set
                    && self.criteria[..self.filters]
                        .iter()
                        .zip(values)
                        .any(|(c, v)| moves_favorably(c.criterion.comparator, *v))
            })
        })
    }
}

/// Whether a net contribution moves a criterion in the direction its comparator asks for: larger
/// for `>=`/`>`, smaller for `<=`/`<`, and for `=` (no monotonic direction) any change.
fn moves_favorably(comparator: Comparator, value: f64) -> bool {
    match comparator {
        Comparator::Gte | Comparator::Gt => value > 0.0,
        Comparator::Lte | Comparator::Lt => value < 0.0,
        Comparator::Eq => value != 0.0,
    }
}
/// Failed and found tight suffixes of the dominance witness, per (unit, state).
type TightMemo = FxMap<(usize, DpKey), Option<Vec<(u16, u16)>>>;
type FoldKey = (u16, u32, Vec<u64>, Vec<u64>, u32, bool, [u8; 2]);
fn bonus_tally(
    set: &ContentId,
    owner: &Actor,
    effects: &[Effect],
    source: &BuildSource,
    criteria: &[Resolved],
    index: &FullIndex,
) -> Tally {
    let mut out = EvaluationResult::default();
    let (mut ledger, mut granted) = (vec![], vec![]);
    grant_effects(
        set,
        Wearer::unbound(owner),
        effects,
        source,
        &mut out,
        &mut ledger,
        &mut granted,
    );
    tally(criteria, index, ledger.iter().map(|c| &c.entry))
}
fn out_value(
    sets: &[SetData<'_>],
    out_set: &[u16],
    out_bonus: &[u32],
    out: u32,
    criterion: usize,
) -> f64 {
    sets[usize::from(out_set[out as usize])].pairs[out_bonus[out as usize] as usize]
        .tally
        .values[criterion]
}
/// The listing group of a profile's variant: the stage-advancement vector of its eight pieces,
/// ascending `u8::MAX - level` so that the most advanced listing comes first.
fn group_of(levels: &[u8; DEPTH]) -> [u8; DEPTH] {
    std::array::from_fn(|i| u8::MAX - levels[i].saturating_sub(1))
}

// -- The walks ------------------------------------------------------------------------------------

/// One walk over the pair units: the work it may still do, what it did, the interned sums and the
/// memoized full-set resolution.
struct Dp<'s, 'a> {
    s: &'s AccessorySolver<'a>,
    sums: Sums,
    full_memo: FxMap<(u16, [u8; DEPTH]), u32>,
    cap: WorkCap,
    used_states: u64,
    used_transitions: u64,
    stats: AccessorySearchStats,
}
impl<'s, 'a> Dp<'s, 'a> {
    fn new(s: &'s AccessorySolver<'a>, cap: WorkCap, stats: AccessorySearchStats) -> Self {
        Self {
            sums: Sums::new(s.piece_criteria.len()),
            full_memo: FxMap::default(),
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
            outs: [NONE; UNITS],
            sums: 0,
            track: NO_TRACK,
            levels: [0; DEPTH],
            pf: 0,
        }
    }
    /// The classes (or, for a walk of one profile or fixed to a first candidate, the single
    /// physical pairs) a unit extends a state with.
    fn transitions(
        &self,
        unit: usize,
        restrict: Restrict,
        only_first: Option<usize>,
        fine: bool,
    ) -> Vec<&'s Class> {
        let s = self.s;
        let by_candidate = unit == 0 && only_first.is_some();
        if fine || by_candidate {
            let list: Vec<u32> = match restrict {
                Restrict::Nothing => (0..s.members[unit].len() as u32).collect(),
                Restrict::FirstSet(set) if unit == 0 => {
                    s.members_by_set[unit][usize::from(set)].clone()
                }
                Restrict::FirstSet(_) => (0..s.members[unit].len() as u32).collect(),
                Restrict::Sets(sets) => s.members_by_set[unit][usize::from(sets[unit])].clone(),
                Restrict::Outcomes(outs) => s.members_by_out[unit]
                    .get(&outs[unit])
                    .cloned()
                    .unwrap_or_default(),
            };
            list.into_iter()
                .map(|i| &s.members[unit][i as usize])
                .filter(|m| only_first.is_none_or(|c| usize::from(m.first.0) == c) || unit != 0)
                .collect()
        } else {
            match restrict {
                Restrict::Nothing => s.classes[unit].iter().collect(),
                Restrict::FirstSet(set) if unit == 0 => s.classes_by_set[unit][usize::from(set)]
                    .iter()
                    .map(|i| &s.classes[unit][*i as usize])
                    .collect(),
                Restrict::FirstSet(_) => s.classes[unit].iter().collect(),
                Restrict::Sets(sets) => s.classes_by_set[unit][usize::from(sets[unit])]
                    .iter()
                    .map(|i| &s.classes[unit][*i as usize])
                    .collect(),
                Restrict::Outcomes(outs) => s.classes[unit]
                    .iter()
                    .filter(|c| c.out == outs[unit])
                    .collect(),
            }
        }
    }

    /// The state reached by one more class (no pruning: membership in the next layer of a graph
    /// decides whether it exists).
    fn apply(&mut self, unit: usize, key: &DpKey, class: &Class, fine: bool) -> DpKey {
        let s = self.s;
        let sums = self.sums.after(key.sums, class);
        let mut outs = key.outs;
        outs[unit] = class.out;
        let track = if class.track[0] == u8::MAX {
            NO_TRACK
        } else if unit == 0 {
            merge_track(&NO_TRACK, 0, class.track)
        } else if key.track[0] != u8::MAX && s.out_set[key.outs[unit - 1] as usize] == class.set {
            merge_track(&key.track, 2 * unit, class.track)
        } else {
            NO_TRACK
        };
        let mut levels = key.levels;
        if fine {
            levels[2 * unit] = class.levels[0];
            levels[2 * unit + 1] = class.levels[1];
            levels[..2 * unit + 2].sort_unstable_by(|a, b| b.cmp(a));
        }
        DpKey {
            outs,
            sums,
            track,
            levels,
            pf: key.pf | (u8::from(class.favorable) << unit),
        }
    }
    /// Piece sums and the bonuses chosen so far, per criterion (for the safe bound).
    fn partial(&self, key: &DpKey, done: usize) -> [f64; MAX_DIMS] {
        let s = self.s;
        let mut acc = [0.0f64; MAX_DIMS];
        let (values, _) = &self.sums.entries[key.sums as usize];
        for (j, c) in s.piece_criteria.iter().enumerate() {
            acc[*c] = values[j];
        }
        for out in &key.outs[..done] {
            for (a, v) in acc.iter_mut().zip(&s.pair_data(*out).tally.values) {
                *a += v;
            }
        }
        acc
    }

    /// Walks the pair units: from the empty state, every state is extended by every class of the
    /// unit, states that coincide are merged (multiplicities add up, the canonically first path is
    /// kept) and states that cannot satisfy the query are cut by a safe bound. `restrict` limits the
    /// walk to one structure or to one set of pair bonuses; `only_first` to the placements whose
    /// first slot holds one candidate; `fine` records the stage advancement of the pieces (the walks
    /// of one profile).
    fn forward(
        &mut self,
        restrict: Restrict,
        only_first: Option<usize>,
        fine: bool,
        keep: bool,
    ) -> Solved<Forward> {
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
        for unit in 0..UNITS {
            let transitions = self.transitions(unit, restrict, only_first, fine);
            let mut next: Layer = Layer::default();
            for (key, payload) in &current {
                for &class in &transitions {
                    if let Some(run) = &self.s.run {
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
                    let to = self.apply(unit, key, class, fine);
                    let acc = self.partial(&to, unit + 1);
                    let full_of = (to.track[0] != u8::MAX)
                        .then(|| usize::from(self.s.out_set[to.outs[0] as usize]));
                    if !self.s.feasible(unit + 1, &acc, full_of) {
                        self.stats.states_pruned += 1;
                        continue;
                    }
                    let count = payload.count.checked_mul(class.mult).ok_or_else(|| {
                        GeneratorError::Evaluation("Variant count overflow".into())
                    })?;
                    let mut path = payload.first;
                    path[2 * unit] = class.first.0;
                    path[2 * unit + 1] = class.first.1;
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

    /// The full-set bonus eight pieces grant, through `select_full_bonus` (memoized per set and
    /// stage positions): `NONE` when the set records none they reach.
    fn full_of(&mut self, set: u16, track: &[u8; DEPTH]) -> Solved<u32> {
        if let Some(known) = self.full_memo.get(&(set, *track)) {
            return Ok(*known);
        }
        let data = &self.s.sets[usize::from(set)];
        let stages: Vec<Stage> = track
            .iter()
            .filter(|p| **p != u8::MAX)
            .map(|p| data.stages[usize::from(*p)].clone())
            .collect();
        let found = match select_full_bonus(data.definition, &stages)? {
            None => NONE,
            Some(picked) => data
                .fulls
                .iter()
                .position(|f| std::ptr::eq(f.bonus, picked))
                .map(|f| data.full_base + f as u32)
                .ok_or_else(|| GeneratorError::Evaluation("Unknown selected bonus".into()))?,
        };
        self.full_memo.insert((set, *track), found);
        Ok(found)
    }
    /// The totals of a final state: its piece sums plus, unit by unit, the chosen pair bonuses and
    /// then the full-set bonus (each added to every criterion), as the canonical ledger orders them.
    fn finish(&mut self, key: &DpKey) -> Solved<Final> {
        let s = self.s;
        let n = s.criteria.len();
        let mut done = Final {
            totals: [0.0; MAX_DIMS],
            mask: 0,
            full: NONE,
        };
        let (values, mask) = &self.sums.entries[key.sums as usize];
        for (j, c) in s.piece_criteria.iter().enumerate() {
            done.totals[*c] = values[j];
        }
        done.mask = *mask;
        for out in &key.outs {
            let t = &s.pair_data(*out).tally;
            for (total, v) in done.totals[..n].iter_mut().zip(&t.values) {
                *total += v;
            }
            done.mask |= t.mask;
        }
        if key.track[0] != u8::MAX {
            let set = s.out_set[key.outs[0] as usize];
            done.full = self.full_of(set, &key.track)?;
            if done.full != NONE {
                let t = &s.full_data(done.full).tally;
                for (total, v) in done.totals[..n].iter_mut().zip(&t.values) {
                    *total += v;
                }
                done.mask |= t.mask;
            }
        }
        Ok(done)
    }
    /// The totals of a final state if it is a satisfying (and, when asked, relevant) loadout.
    fn evaluate(&mut self, key: &DpKey) -> Solved<Option<Final>> {
        let eval = self.finish(key)?;
        let s = self.s;
        Ok((s.satisfied(&eval.totals, eval.mask) && s.relevant(key, eval.full)).then_some(eval))
    }
    /// Whether a final state is one of the query's loadouts and belongs to the profile.
    fn belongs(&mut self, key: &DpKey, profile: &PKey) -> Solved<bool> {
        Ok(match self.evaluate(key)? {
            Some(eval) => self.s.pkey(key, &eval) == *profile,
            None => false,
        })
    }

    /// Per Structural Combination of the satisfying final states: its canonical first loadout and
    /// the best query vector any of them reaches.
    fn collect_ranked(
        &mut self,
        finals: &Layer,
        ranked: &mut FxMap<[u16; UNITS], ([u16; DEPTH], [i64; ORDER_WIDTH])>,
    ) -> Solved<()> {
        for (key, payload) in finals {
            if let Some(run) = &self.s.run {
                run.step(Some(&self.stats))?;
            }
            let Some(eval) = self.evaluate(key)? else {
                continue;
            };
            let structure = self.s.structure_of(&key.outs);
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
            let Some(eval) = self.evaluate(key)? else {
                continue;
            };
            let pkey = self.s.pkey(key, &eval);
            match profiles.entry(pkey) {
                std::collections::hash_map::Entry::Occupied(mut found) => {
                    let acc = found.get_mut();
                    acc.count = acc.count.checked_add(payload.count).ok_or_else(|| {
                        GeneratorError::Evaluation("Variant count overflow".into())
                    })?;
                    if payload.first < acc.first {
                        acc.first = payload.first;
                    }
                }
                std::collections::hash_map::Entry::Vacant(slot) => {
                    slot.insert(ProfileAcc {
                        first: payload.first,
                        count: payload.count,
                    });
                }
            }
        }
        Ok(())
    }

    /// The state of a concrete loadout (its pairs must be active members), with the stage
    /// advancement of its pieces.
    fn state_of_path(&mut self, path: &[usize; DEPTH]) -> Solved<DpKey> {
        let s = self.s;
        let mut key = self.start();
        for unit in 0..UNITS {
            let wanted = (path[2 * unit] as u16, path[2 * unit + 1] as u16);
            let at = s.members[unit]
                .binary_search_by(|m| m.first.cmp(&wanted))
                .map_err(|_| {
                    GeneratorError::InvalidCursor(format!(
                        "The {:?} pair of the loadout is not an active pair of this pool",
                        ACCESSORY_PAIRS[unit].0
                    ))
                })?;
            key = self.apply(unit, &key, &s.members[unit][at], true);
        }
        Ok(key)
    }

    // -- Counting and unranking the variants of one profile ------------------------------------------

    /// The state graphs of one profile: the whole walk restricted to its pair bonuses or, when the
    /// work cap is reached, the leading parts (one first candidate each) that completed.
    fn profile_graphs(&mut self, profile: &PKey) -> Solved<(Vec<Graph>, bool)> {
        let restrict = Restrict::Outcomes(profile.outs);
        let whole = self.forward(restrict, None, true, true)?;
        if whole.complete {
            return Ok((
                vec![Graph {
                    layers: whole.layers,
                    only_first: None,
                    suffix: vec![],
                }],
                true,
            ));
        }
        self.restart_budget();
        let mut graphs = vec![];
        for candidate in 0..self.s.slots[0].len() {
            let part = self.forward(restrict, Some(candidate), true, true)?;
            if !part.complete {
                break;
            }
            graphs.push(Graph {
                layers: part.layers,
                only_first: Some(candidate),
                suffix: vec![],
            });
        }
        Ok((graphs, false))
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
        let restrict = Restrict::Outcomes(profile.outs);
        let mut suffix: Vec<FxMap<DpKey, Vec<u64>>> =
            (0..=UNITS).map(|_| FxMap::default()).collect();
        let finals: Vec<DpKey> = graph.layers[UNITS].keys().copied().collect();
        for fkey in finals {
            if self.belongs(&fkey, profile)? {
                let group = groups[&group_of(&fkey.levels)];
                let mut counts = vec![0u64; width];
                counts[group] = 1;
                suffix[UNITS].insert(fkey, counts);
            }
        }
        for unit in (0..UNITS).rev() {
            let transitions = self.transitions(unit, restrict, graph.only_first, true);
            let keys: Vec<DpKey> = graph.layers[unit].keys().copied().collect();
            for key in keys {
                let mut counts = vec![0u64; width];
                let mut any = false;
                for &class in &transitions {
                    let to = self.apply(unit, &key, class, true);
                    if let Some(below) = suffix[unit + 1].get(&to) {
                        for (sum, n) in counts.iter_mut().zip(below) {
                            *sum = sum
                                .checked_add(n.checked_mul(class.mult).ok_or_else(|| {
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
                    suffix[unit].insert(key, counts);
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
        profile: &PKey,
        group: usize,
        skip: &mut u64,
        take: &mut usize,
        out: &mut Vec<[usize; DEPTH]>,
    ) {
        let mut path = [0usize; DEPTH];
        let restrict = Restrict::Outcomes(profile.outs);
        self.descend(
            graph,
            restrict,
            0,
            self.start(),
            group,
            skip,
            take,
            &mut path,
            out,
        );
    }
    #[allow(clippy::too_many_arguments)]
    fn descend(
        &mut self,
        graph: &Graph,
        restrict: Restrict,
        unit: usize,
        key: DpKey,
        group: usize,
        skip: &mut u64,
        take: &mut usize,
        path: &mut [usize; DEPTH],
        out: &mut Vec<[usize; DEPTH]>,
    ) {
        if unit == UNITS {
            out.push(*path);
            *take -= 1;
            return;
        }
        for class in self.transitions(unit, restrict, graph.only_first, true) {
            let to = self.apply(unit, &key, class, true);
            let Some(below) = graph.suffix[unit + 1].get(&to) else {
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
            path[2 * unit] = usize::from(class.first.0);
            path[2 * unit + 1] = usize::from(class.first.1);
            self.descend(graph, restrict, unit + 1, to, group, skip, take, path, out);
            if *take == 0 {
                return;
            }
        }
    }

    // -- Dominance -------------------------------------------------------------------------------------

    /// The canonically first variant of a profile that is at least as good as every other in every
    /// static contribution (all the stats and contribution types of the definitions), if one
    /// exists. Exact, on the profile's graph: per contribution, the best sum any completion of a
    /// state can reach; an edge is tight when it keeps a state's best for EVERY contribution at
    /// once; the first path in canonical order made only of such edges (failed states are
    /// remembered) is the witness. Contributions are compared in fixed point.
    fn witness(&mut self, profile: &PKey) -> Solved<Option<[usize; DEPTH]>> {
        let restrict = Restrict::Outcomes(profile.outs);
        let (graphs, complete) = self.profile_graphs(profile)?;
        if !complete || graphs.len() != 1 {
            return Ok(None);
        }
        let layers = &graphs[0].layers;
        let kinds = self.s.members[0].first().map_or(0, |m| m.full.len());
        let mut best: Vec<FxMap<DpKey, Vec<i64>>> = (0..=UNITS).map(|_| FxMap::default()).collect();
        let finals: Vec<DpKey> = layers[UNITS].keys().copied().collect();
        for fkey in finals {
            if self.belongs(&fkey, profile)? {
                best[UNITS].insert(fkey, vec![0; kinds]);
            }
        }
        for unit in (0..UNITS).rev() {
            let transitions = self.transitions(unit, restrict, None, true);
            let keys: Vec<DpKey> = layers[unit].keys().copied().collect();
            for key in keys {
                let mut top: Option<Vec<i64>> = None;
                for &class in &transitions {
                    let to = self.apply(unit, &key, class, true);
                    let Some(below) = best[unit + 1].get(&to) else {
                        continue;
                    };
                    match &mut top {
                        None => {
                            top = Some(class.full.iter().zip(below).map(|(a, b)| a + b).collect())
                        }
                        Some(top) => {
                            for ((t, a), b) in top.iter_mut().zip(&class.full).zip(below) {
                                *t = (*t).max(a + b);
                            }
                        }
                    }
                }
                if let Some(top) = top {
                    best[unit].insert(key, top);
                }
            }
        }
        if !best[0].contains_key(&self.start()) {
            return Ok(None);
        }
        let mut failed = TightMemo::default();
        let found = self.tight_path(restrict, 0, self.start(), &best, &mut failed);
        Ok(found.map(|suffix| {
            let mut path = [0usize; DEPTH];
            for (unit, (a, b)) in suffix.iter().enumerate() {
                path[2 * unit] = usize::from(*a);
                path[2 * unit + 1] = usize::from(*b);
            }
            path
        }))
    }
    fn tight_path(
        &mut self,
        restrict: Restrict,
        unit: usize,
        key: DpKey,
        best: &[FxMap<DpKey, Vec<i64>>],
        memo: &mut TightMemo,
    ) -> Option<Vec<(u16, u16)>> {
        if unit == UNITS {
            return Some(vec![]);
        }
        if let Some(known) = memo.get(&(unit, key)) {
            return known.clone();
        }
        let here = best[unit][&key].clone();
        let mut found = None;
        for class in self.transitions(unit, restrict, None, true) {
            let to = self.apply(unit, &key, class, true);
            let Some(below) = best[unit + 1].get(&to) else {
                continue;
            };
            if class
                .full
                .iter()
                .zip(below)
                .zip(&here)
                .all(|((a, b), top)| a + b == *top)
                && let Some(mut rest) = self.tight_path(restrict, unit + 1, to, best, memo)
            {
                rest.insert(0, class.first);
                found = Some(rest);
                break;
            }
        }
        memo.insert((unit, key), found.clone());
        found
    }
}

/// The sorted stage positions of the pieces placed so far (`placed` of them) plus a pair's two.
fn merge_track(track: &[u8; DEPTH], placed: usize, add: [u8; 2]) -> [u8; DEPTH] {
    let mut out = NO_TRACK;
    out[..placed].copy_from_slice(&track[..placed]);
    out[placed] = add[0];
    out[placed + 1] = add[1];
    out[..placed + 2].sort_unstable();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessory_pool::catalogue_pool;

    fn izanami() -> AccessorySetDefinition {
        serde_json::from_str(include_str!(
            "../../../data/examples/accessories/izanami.json"
        ))
        .unwrap()
    }
    fn stats() -> StatCatalogue {
        serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap()
    }

    /// Multiplicities are exact `u64`s: a count that does not fit is an error, never a wrong
    /// number. (Reaching it with real candidates takes thousands of pieces per slot, so the
    /// classes' multiplicities are raised directly.)
    #[test]
    fn a_multiplicity_that_overflows_is_an_error_and_not_a_wrong_count() {
        let d = izanami();
        let defs = vec![&d];
        let pool = catalogue_pool(&defs).unwrap();
        let q = AccessoryGeneratorQuery {
            match_mode: MatchMode::All,
            criteria: vec![Criterion {
                stat_id: "stat:control_resistance".into(),
                kind: None,
                comparator: Comparator::Gte,
                value: 0.0,
            }],
            source: ContributionSource::SetBonuses,
            relevance: Relevance::AnyValid,
        };
        let stats = stats();
        let mut solver = AccessorySolver::new(&q, &pool, &defs, &stats).unwrap();
        for unit in 0..UNITS {
            for class in &mut solver.classes[unit] {
                class.mult = u64::MAX / 3;
            }
        }
        match solver.combinations_page(None, 5) {
            Err(GeneratorError::Evaluation(message)) => assert!(message.contains("overflow")),
            other => panic!("expected an overflow error, got {other:?}"),
        }
    }
}
