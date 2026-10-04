//! The exhaustive reference of the Accessory generator (M9): a TEST ORACLE, not a production path.
//!
//! It enumerates every complete loadout of a pool (one candidate per slot) and asks the canonical
//! evaluator, `evaluate_accessory_build_for`, about each of them: its pairs, its full set, its
//! ledger. Nothing about pair units, classes, states, bounds or counting-by-multiplicity is used;
//! a loadout counts when the evaluator says all four pairs are active, the criteria hold over the
//! ledger and, if asked, every set used contributes. Structural Combinations, Stage Profiles and
//! Concrete Variants are then grouped and ordered by the documented rules with plain sorting. It
//! exists only with the Cargo feature `reference`, which only the engine crate's own tests switch
//! on; no production crate enables it and nothing calls it at run time (there is no fallback from
//! the production solver to it).
//!
//! It is slow on purpose (one canonical evaluation per physical loadout whose pairs are of one
//! set; pairs of two sets are skipped before evaluating because they can never be active). The
//! evaluations depend on the pool only, so a [`ReferenceEvaluations`] can be reused by any number
//! of queries over the same pool.
use super::accessory_build::{
    BonusState, check_accessory_selection, check_canonical_pair_bonuses,
    evaluate_accessory_build_for,
};
use super::accessory_generator::{
    AccessoryGeneratorQuery, AccessoryProfileKey, ContributionSource, PairSet, ProfileFull,
    ProfilePair, Relevance, accessory_generator_kinds,
};
use super::equipment_build::SelectionIssue;
use super::equipment_generator::{GeneratorError, MAX_CRITERIA, progression_level};
use super::semantic_filter::{
    Comparator, ContributionKind, Criterion, MatchMode, aggregable, counts_toward, resolve_kind,
    validate,
};
use super::*;

type Solved<T> = std::result::Result<T, GeneratorError>;
const DEPTH: usize = 8;

struct RefCriterion {
    criterion: Criterion,
    stat: StatId,
    kind: Option<ContributionKind>,
}

/// One contribution of the canonical ledger, as the reference reads it.
#[derive(Debug, Clone)]
struct Leg {
    set: ContentId,
    piece: Option<PieceId>,
    pair: Option<AttributeFamily>,
    stat: StatId,
    kind: ContributionKind,
    value: f64,
    additive: bool,
}
/// A loadout whose four pairs the evaluator reports active.
struct Evaluated {
    path: [usize; DEPTH],
    loadout: ManualAccessoryLoadout,
    pairs: Vec<ProfilePair>,
    full: Option<ProfileFull>,
    legs: Vec<Leg>,
}
/// The canonical evaluation of every loadout of active pairs of a pool: independent of the query.
pub struct ReferenceEvaluations {
    slots: [Vec<AccessorySelection>; DEPTH],
    loadouts: Vec<Evaluated>,
    /// Loadouts examined by the canonical evaluator.
    pub evaluated: u64,
}

/// One loadout that satisfies the query, with everything the listing rules read.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Candidate index per slot (canonical order).
    pub path: [usize; DEPTH],
    pub loadout: ManualAccessoryLoadout,
    pub key: AccessoryProfileKey,
    /// The query vector (smaller is listed first).
    pub vector: [i64; MAX_CRITERIA],
    /// `u8::MAX - level` of each of the eight pieces, ascending.
    pub stages: [u8; DEPTH],
    /// Piece contributions per (stat, kind id), in fixed point.
    pub contributions: BTreeMap<(String, String), i64>,
}
/// A Stage Profile of the reference.
#[derive(Debug, Clone)]
pub struct RefProfile {
    pub key: AccessoryProfileKey,
    /// Indices into `ReferenceSolver::entries()`, in the Concrete Variant listing order.
    pub variants: Vec<usize>,
    /// The canonically first variant, or the dominant one when there is one.
    pub representative: usize,
    pub has_tradeoffs: bool,
    pub representative_is_dominant: bool,
}
/// A Structural Combination of the reference, with its profiles in listing order.
#[derive(Debug, Clone)]
pub struct RefCombination {
    pub sets: Vec<PairSet>,
    pub profiles: Vec<RefProfile>,
    pub variant_count: u64,
    /// The canonical first loadout of the combination (the cursor that points at it).
    pub first_loadout: ManualAccessoryLoadout,
}

/// (best query vector, set ids of the four pairs): the order of Structural Combinations.
type CombinationKey = ([i64; MAX_CRITERIA], Vec<ContentId>);

pub struct ReferenceSolver<'a> {
    definitions: &'a [&'a AccessorySetDefinition],
    query: AccessoryGeneratorQuery,
    criteria: Vec<RefCriterion>,
    slots: [Vec<AccessorySelection>; DEPTH],
    entries: Vec<Entry>,
    /// Loadouts examined by the canonical evaluator to build the evaluations this answer reads.
    pub evaluated: u64,
}

fn favorable(comparator: Comparator, value: f64) -> bool {
    match comparator {
        Comparator::Gte | Comparator::Gt => value > 0.0,
        Comparator::Lte | Comparator::Lt => value < 0.0,
        Comparator::Eq => value != 0.0,
    }
}
fn resolve_criteria(
    query: &AccessoryGeneratorQuery,
    definitions: &[&AccessorySetDefinition],
    stats: &StatCatalogue,
) -> Solved<Vec<RefCriterion>> {
    validate(&query.criteria).map_err(|e| GeneratorError::InvalidCriteria(e.0))?;
    if query.criteria.len() > MAX_CRITERIA {
        return Err(GeneratorError::InvalidCriteria(format!(
            "A search takes at most {MAX_CRITERIA} criteria"
        )));
    }
    let kinds = accessory_generator_kinds(definitions, query.source)?;
    query
        .criteria
        .iter()
        .map(|c| {
            Ok(RefCriterion {
                kind: resolve_kind(&kinds, c, stats)
                    .map_err(|e| GeneratorError::InvalidCriteria(e.0))?,
                stat: StatId(canonical_stat_id(&c.stat_id.0).to_string()),
                criterion: c.clone(),
            })
        })
        .collect()
}

impl ReferenceEvaluations {
    pub fn new(
        pool: &[AccessorySelection],
        definitions: &[&AccessorySetDefinition],
        stats: &StatCatalogue,
    ) -> Solved<Self> {
        // Candidates per slot in canonical order: (set id, piece id, stage level).
        let mut unique: BTreeMap<(ContentId, PieceId, u8), (usize, AccessorySelection)> =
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
            let slot = ACCESSORY_PAIRS
                .iter()
                .flat_map(|(_, slots)| slots.iter())
                .position(|s| *s == piece.slot)
                .unwrap();
            unique
                .entry((
                    selection.set_id.clone(),
                    selection.piece_id.clone(),
                    progression_level(&selection.stage),
                ))
                .or_insert((slot, selection.clone()));
        }
        let mut used: Vec<&ContentId> = unique.keys().map(|k| &k.0).collect();
        used.dedup();
        for id in used {
            let definition = definitions.iter().copied().find(|d| d.id == *id).unwrap();
            check_canonical_pair_bonuses(definition)?;
        }
        let mut slots: [Vec<AccessorySelection>; DEPTH] = std::array::from_fn(|_| vec![]);
        for (slot, selection) in unique.values() {
            slots[*slot].push(selection.clone());
        }
        let mut this = Self {
            slots,
            loadouts: vec![],
            evaluated: 0,
        };
        this.enumerate(definitions, stats)?;
        Ok(this)
    }

    fn loadout_of(&self, path: &[usize; DEPTH]) -> ManualAccessoryLoadout {
        let pick = |d: usize| Some(self.slots[d][path[d]].clone());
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

    fn enumerate(
        &mut self,
        definitions: &[&AccessorySetDefinition],
        stats: &StatCatalogue,
    ) -> Solved<()> {
        // Pairs of two sets can never be active: they are skipped before the (slow) evaluation, so
        // the odometer runs over the physical pairs of one set of each of the four units.
        let pairs: Vec<Vec<(usize, usize)>> = (0..4)
            .map(|u| {
                let mut list = vec![];
                for (ia, a) in self.slots[2 * u].iter().enumerate() {
                    for (ib, b) in self.slots[2 * u + 1].iter().enumerate() {
                        if a.set_id == b.set_id {
                            list.push((ia, ib));
                        }
                    }
                }
                list
            })
            .collect();
        if pairs.iter().any(|p| p.is_empty()) {
            return Ok(());
        }
        let mut at = [0usize; 4];
        loop {
            let mut path = [0usize; DEPTH];
            for u in 0..4 {
                (path[2 * u], path[2 * u + 1]) = pairs[u][at[u]];
            }
            self.visit(&path, definitions, stats)?;
            // Odometer, last unit fastest.
            let mut unit = 4;
            loop {
                if unit == 0 {
                    return Ok(());
                }
                unit -= 1;
                at[unit] += 1;
                if at[unit] < pairs[unit].len() {
                    break;
                }
                at[unit] = 0;
            }
        }
    }
    fn visit(
        &mut self,
        path: &[usize; DEPTH],
        definitions: &[&AccessorySetDefinition],
        stats: &StatCatalogue,
    ) -> Solved<()> {
        let loadout = self.loadout_of(path);
        let result = evaluate_accessory_build_for(&loadout, definitions, stats, None)?;
        self.evaluated += 1;
        if !result
            .pairs
            .iter()
            .all(|p| matches!(p.state, BonusState::Active))
        {
            return Ok(());
        }
        self.loadouts.push(Evaluated {
            path: *path,
            pairs: result
                .pairs
                .iter()
                .map(|p| ProfilePair {
                    family: p.category,
                    set_id: p.set_id.clone().unwrap(),
                    stage: p.stage.clone().unwrap().0,
                })
                .collect(),
            full: match (
                &result.full_set.state,
                &result.full_set.set_id,
                &result.full_set.stage,
            ) {
                (BonusState::Active, Some(set), Some(stage)) => Some(ProfileFull {
                    set_id: set.clone(),
                    stage: stage.0.clone(),
                }),
                _ => None,
            },
            legs: result
                .ledger
                .iter()
                .map(|b| Leg {
                    set: b.source.set_id.clone(),
                    piece: b.source.piece_id.clone(),
                    pair: b.source.pair,
                    stat: b.entry.stat_id.clone(),
                    kind: ContributionKind::of(&b.entry),
                    value: b.entry.value,
                    additive: aggregable(&b.entry),
                })
                .collect(),
            loadout,
        });
        Ok(())
    }
}

impl<'a> ReferenceSolver<'a> {
    pub fn new(
        query: &AccessoryGeneratorQuery,
        pool: &[AccessorySelection],
        definitions: &'a [&'a AccessorySetDefinition],
        stats: &'a StatCatalogue,
    ) -> Solved<Self> {
        // The same order of checks as the production solver: the query, then the pool.
        resolve_criteria(query, definitions, stats)?;
        let evaluations = ReferenceEvaluations::new(pool, definitions, stats)?;
        Self::over(query, &evaluations, definitions, stats)
    }
    /// The answer to a query over evaluations that were already made.
    pub fn over(
        query: &AccessoryGeneratorQuery,
        evaluations: &ReferenceEvaluations,
        definitions: &'a [&'a AccessorySetDefinition],
        stats: &StatCatalogue,
    ) -> Solved<Self> {
        let criteria = resolve_criteria(query, definitions, stats)?;
        let mut solver = Self {
            definitions,
            query: query.clone(),
            criteria,
            slots: evaluations.slots.clone(),
            entries: vec![],
            evaluated: evaluations.evaluated,
        };
        for evaluated in &evaluations.loadouts {
            solver.filter(evaluated);
        }
        Ok(solver)
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    fn loadout_of(&self, path: &[usize; DEPTH]) -> ManualAccessoryLoadout {
        let pick = |d: usize| Some(self.slots[d][path[d]].clone());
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
    /// Whether a ledger entry takes part in the criteria under the chosen source.
    fn counts(&self, leg: &Leg) -> bool {
        self.query.source == ContributionSource::TotalAccessory || leg.piece.is_none()
    }
    fn is_part(&self, leg: &Leg, c: &RefCriterion) -> bool {
        self.counts(leg)
            && leg.additive
            && counts_toward(&leg.stat, &leg.kind, &c.stat, c.kind.as_ref())
    }

    fn filter(&mut self, e: &Evaluated) {
        // Totals from the canonical ledger.
        let mut totals: Vec<Option<f64>> = vec![];
        let mut holds = vec![];
        for c in &self.criteria {
            let parts: Vec<f64> = e
                .legs
                .iter()
                .filter(|l| self.is_part(l, c))
                .map(|l| l.value)
                .collect();
            let total = (!parts.is_empty()).then(|| parts.iter().sum::<f64>());
            holds.push(total.is_some_and(|v| c.criterion.comparator.holds(v, c.criterion.value)));
            totals.push(total);
        }
        let matched = match self.query.match_mode {
            MatchMode::All => holds.iter().all(|h| *h),
            MatchMode::Any => holds.iter().any(|h| *h),
        };
        if !matched || !self.every_set_contributes(e) {
            return;
        }
        let fixed_totals: Vec<Option<i64>> = totals
            .iter()
            .map(|t| t.map(|v| (v * 1e6).round() as i64))
            .collect();
        let mut vector = [0i64; MAX_CRITERIA];
        for (i, c) in self.criteria.iter().enumerate() {
            vector[i] = match fixed_totals[i] {
                None => i64::MAX,
                Some(v) => match c.criterion.comparator {
                    Comparator::Gte | Comparator::Gt => -v,
                    Comparator::Lte | Comparator::Lt => v,
                    Comparator::Eq => 0,
                },
            };
        }
        let mut stages = [0u8; DEPTH];
        for (stage, (_, selection)) in stages.iter_mut().zip(e.loadout.slots()) {
            *stage = u8::MAX - progression_level(&selection.unwrap().stage);
        }
        stages.sort_unstable();
        // Piece contributions, piece by piece, each rounded to the grid and then added.
        let mut contributions: BTreeMap<(String, String), i64> = BTreeMap::new();
        let mut per_piece: BTreeMap<(PieceId, String, String), f64> = BTreeMap::new();
        for l in &e.legs {
            if let (Some(piece), true) = (&l.piece, l.additive) {
                *per_piece
                    .entry((piece.clone(), l.stat.0.clone(), l.kind.id()))
                    .or_default() += l.value;
            }
        }
        for ((_, stat, kind), v) in per_piece {
            *contributions.entry((stat, kind)).or_default() += (v * 1e6).round() as i64;
        }
        self.entries.push(Entry {
            path: e.path,
            loadout: e.loadout.clone(),
            key: AccessoryProfileKey {
                pairs: e.pairs.clone(),
                full_set: e.full.clone(),
                totals: fixed_totals,
            },
            vector,
            stages,
            contributions,
        });
    }

    /// Relevance read set by set from the ledger of the evaluator.
    fn every_set_contributes(&self, e: &Evaluated) -> bool {
        if self.query.relevance == Relevance::AnyValid {
            return true;
        }
        let sets: BTreeSet<&ContentId> = e.pairs.iter().map(|p| &p.set_id).collect();
        sets.iter().all(|set| {
            // Elements of this set: each active pair bonus, the full-set bonus, each piece.
            let mut elements: Vec<Vec<&Leg>> = vec![];
            for p in &e.pairs {
                if &p.set_id == *set {
                    elements.push(
                        e.legs
                            .iter()
                            .filter(|l| l.set == **set && l.pair == Some(p.family))
                            .collect(),
                    );
                }
            }
            if e.full.as_ref().is_some_and(|f| &f.set_id == *set) {
                elements.push(
                    e.legs
                        .iter()
                        .filter(|l| l.set == **set && l.pair.is_none() && l.piece.is_none())
                        .collect(),
                );
            }
            for (_, selection) in e.loadout.slots() {
                let selection = selection.unwrap();
                if selection.set_id == **set {
                    elements.push(
                        e.legs
                            .iter()
                            .filter(|l| l.piece.as_ref() == Some(&selection.piece_id))
                            .collect(),
                    );
                }
            }
            elements.iter().any(|element| {
                self.criteria.iter().any(|c| {
                    let net: f64 = element
                        .iter()
                        .filter(|l| self.is_part(l, c))
                        .map(|l| l.value)
                        .sum();
                    favorable(c.criterion.comparator, net)
                })
            })
        })
    }

    /// The Structural Combinations in their listing order, each with its profiles in theirs.
    pub fn combinations(&self) -> Vec<RefCombination> {
        let mut by_structure: BTreeMap<Vec<ContentId>, Vec<usize>> = BTreeMap::new();
        for (i, e) in self.entries.iter().enumerate() {
            by_structure
                .entry(e.key.pairs.iter().map(|p| p.set_id.clone()).collect())
                .or_default()
                .push(i);
        }
        let mut combos: Vec<(CombinationKey, RefCombination)> = vec![];
        for (structure, members) in by_structure {
            let best = members
                .iter()
                .map(|i| self.entries[*i].vector)
                .min()
                .unwrap();
            let first = members.iter().map(|i| self.entries[*i].path).min().unwrap();
            let mut by_profile: Vec<(AccessoryProfileKey, Vec<usize>)> = vec![];
            for i in &members {
                match by_profile
                    .iter_mut()
                    .find(|(k, _)| *k == self.entries[*i].key)
                {
                    Some((_, list)) => list.push(*i),
                    None => by_profile.push((self.entries[*i].key.clone(), vec![*i])),
                }
            }
            let mut profiles: Vec<RefProfile> = by_profile
                .into_iter()
                .map(|(key, mut variants)| {
                    variants.sort_by(|a, b| {
                        let (a, b) = (&self.entries[*a], &self.entries[*b]);
                        (a.vector, a.stages, a.path).cmp(&(b.vector, b.stages, b.path))
                    });
                    let names: BTreeSet<(String, String)> = variants
                        .iter()
                        .flat_map(|i| self.entries[*i].contributions.keys().cloned())
                        .collect();
                    let value = |i: usize, name: &(String, String)| {
                        self.entries[i]
                            .contributions
                            .get(name)
                            .copied()
                            .unwrap_or(0)
                    };
                    let maxima: Vec<i64> = names
                        .iter()
                        .map(|name| variants.iter().map(|i| value(*i, name)).max().unwrap())
                        .collect();
                    let dominant = variants
                        .iter()
                        .copied()
                        .filter(|i| {
                            names
                                .iter()
                                .zip(&maxima)
                                .all(|(name, m)| value(*i, name) == *m)
                        })
                        .min_by_key(|i| self.entries[*i].path);
                    let first_variant = variants
                        .iter()
                        .copied()
                        .min_by_key(|i| self.entries[*i].path)
                        .unwrap();
                    RefProfile {
                        key,
                        representative: dominant.unwrap_or(first_variant),
                        has_tradeoffs: dominant.is_none(),
                        representative_is_dominant: dominant.is_some(),
                        variants,
                    }
                })
                .collect();
            profiles.sort_by_cached_key(|p| self.profile_order(p));
            let variant_count = profiles.iter().map(|p| p.variants.len() as u64).sum();
            combos.push((
                (best, structure.clone()),
                RefCombination {
                    sets: profiles[0].key.sets(),
                    profiles,
                    variant_count,
                    first_loadout: self.loadout_of(&first),
                },
            ));
        }
        combos.sort_by(|a, b| a.0.cmp(&b.0));
        combos.into_iter().map(|(_, c)| c).collect()
    }
    fn profile_order(&self, p: &RefProfile) -> ([i64; MAX_CRITERIA], [u16; 5], [u16; 5], Vec<i64>) {
        let mut vector = [0i64; MAX_CRITERIA];
        for (i, c) in self.criteria.iter().enumerate() {
            vector[i] = match p.key.totals[i] {
                None => i64::MAX,
                Some(v) => match c.criterion.comparator {
                    Comparator::Gte | Comparator::Gt => -v,
                    Comparator::Lte | Comparator::Lt => v,
                    Comparator::Eq => 0,
                },
            };
        }
        let level = |stage: &str, set: &ContentId, full: bool| -> u16 {
            let d = self.definitions.iter().find(|d| d.id == *set).unwrap();
            let found = if full {
                d.full_set_bonus
                    .iter()
                    .chain(d.variants.iter().filter_map(|v| v.full_set_bonus.as_ref()))
                    .find(|b| b.stage.0 == stage)
                    .map(|b| progression_level(&b.stage))
            } else {
                d.pair_bonuses
                    .iter()
                    .chain(d.variants.iter().flat_map(|v| &v.pair_bonuses))
                    .find(|b| b.stage.0 == stage)
                    .map(|b| progression_level(&b.stage))
            };
            u16::from(found.unwrap())
        };
        let mut canonical = [256u16; 5];
        for (i, pair) in p.key.pairs.iter().enumerate() {
            canonical[i] = level(&pair.stage, &pair.set_id, false);
        }
        if let Some(full) = &p.key.full_set {
            canonical[4] = level(&full.stage, &full.set_id, true);
        }
        let mut progression = canonical.map(|l| if l == 256 { 256 } else { 255 - l });
        progression.sort_unstable();
        let totals: Vec<i64> = p.key.totals.iter().map(|t| t.unwrap_or(i64::MIN)).collect();
        (vector, progression, canonical, totals)
    }
}
