//! Order Results of the Ninja Generator: an exact ranking of Ninja identities and Build Families.
//!
//! Generate decides WHICH builds are valid; the sort keys only decide the order in which the valid
//! ones are listed. Nothing here is ever read by the search that decides validity: the keys travel
//! as a separate payload (`Cand`) attached to the gear atoms, the validity machinery keeps its own
//! vectors, and every failure of this module (work budget, unsupported precision) only means "the
//! order could not be certified". A listing is never ordered by a partial or approximate value.
//!
//! The value of a Family (or of an identity) is the lexicographically best sort vector that ONE
//! valid build reaches. Because the sort vector of a build is the SUM of the contributions of its
//! baseline, its Equipment and its Accessories, and lexicographic order on integer vectors is
//! translation invariant, a dynamic program over the gear sets that keeps one best vector per
//! state is exact (the principle of optimality holds). Two things break that and are handled
//! explicitly:
//!
//! * Presence (absent values go last whatever the direction) is an OR, not a sum. The presence
//!   flags of the payload travel with each candidate, and candidates only dominate each other when
//!   their flags are equal, so absence is never confused with zero.
//! * `Highest`/`Lowest` aggregates are not additive. A state keeps the Pareto frontier of its
//!   candidates instead of a single one (`RankPlan::dominates` explains the exact dominance
//!   relation: the leading run of stat keys is a plain lexicographic chain, the rest is compared
//!   component by component in the direction each key wants, and the trailing run of stat keys is
//!   a chain again).
use super::{
    domain::{DomainData, State},
    projection::Dimension,
    *,
};
use crate::{
    equipment_generator::Resolved,
    semantic_filter::{Criterion, Kinds},
    sort_order::{MAX_SORT_DIMS, MAX_SORT_KEYS, PlanKey, SortKey, SortPlan, Source},
};
use ::domain::*;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// The payload of a (partial) build: the totals of the dimensions the sort keys read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Cand {
    /// Bit `d` is set when something contributes to payload dimension `d`.
    pub flags: u8,
    pub p: [i64; MAX_SORT_DIMS],
}
impl Cand {
    pub const ZERO: Cand = Cand {
        flags: 0,
        p: [0; MAX_SORT_DIMS],
    };
    fn add(&self, o: &Cand) -> Result<Cand> {
        let mut p = [0i64; MAX_SORT_DIMS];
        for (slot, (a, b)) in p.iter_mut().zip(self.p.iter().zip(&o.p)) {
            *slot = a
                .checked_add(*b)
                .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Sort total overflow"))?;
        }
        Ok(Cand {
            flags: self.flags | o.flags,
            p,
        })
    }
}

/// Work the ranking may do, separate from the work that decides validity.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct SortLimits {
    /// States the ranking programs keep (per gear side and table).
    pub states: u64,
    /// Transitions of those programs (a state taking one atom).
    pub transitions: u64,
    /// Candidate combinations (payload vectors added).
    pub candidates: u64,
    /// Dominance comparisons between candidates. This is what a large Pareto frontier costs (each
    /// insertion compares against the whole frontier), so it bounds the time the candidate count
    /// alone does not.
    pub comparisons: u64,
}
impl Default for SortLimits {
    fn default() -> Self {
        Self {
            states: 2_000_000,
            transitions: 20_000_000,
            candidates: 40_000_000,
            comparisons: COMPARISONS_LIMIT,
        }
    }
}
/// See docs/37 (Measurements). Orders that need one candidate per presence pattern, or a small
/// frontier, need under ~2e8 comparisons even over every Awakening and Nature; an order that asks the
/// same Defense members in opposite directions keeps the whole (Physical, Strategy) frontier and needs
/// 1.2e9 on a requirement of Generate and more than 3e9 without one (a 5000-entry frontier, 76 times
/// the cost of Generate). The limit admits the former with margin and stops the latter after about
/// ten seconds.
pub const COMPARISONS_LIMIT: u64 = 2_000_000_000;
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SortWork {
    pub states: u64,
    pub transitions: u64,
    pub candidates: u64,
    pub comparisons: u64,
    /// The largest Pareto frontier any state held.
    pub largest_frontier: u64,
}
pub(crate) struct SortBudget {
    limits: SortLimits,
    pub work: SortWork,
    pub(super) execution: Option<Execution>,
}
impl SortBudget {
    fn exhausted() -> NinjaGeneratorError {
        error(
            "SORT_WORK_LIMIT",
            "The order needs more work than the ranking may do",
        )
    }
    /// Charges the dominance comparisons the plan has counted since the last charge.
    fn charge(&mut self, plan: &RankPlan) -> Result<()> {
        self.work.comparisons += plan.comparisons.replace(0);
        if self.work.comparisons > self.limits.comparisons {
            return Err(Self::exhausted());
        }
        Ok(())
    }
    fn state(&mut self) -> Result<()> {
        if let Some(e) = &self.execution {
            e.step(None)?;
        }
        self.work.states += 1;
        if self.work.states > self.limits.states {
            return Err(Self::exhausted());
        }
        Ok(())
    }
    fn transition(&mut self) -> Result<()> {
        if let Some(e) = &self.execution {
            e.step(None)?;
        }
        self.work.transitions += 1;
        if self.work.transitions > self.limits.transitions {
            return Err(Self::exhausted());
        }
        Ok(())
    }
    fn candidate(&mut self, plan: &RankPlan) -> Result<()> {
        if let Some(e) = &self.execution {
            e.step(None)?;
        }
        self.work.candidates += 1;
        if self.work.candidates > self.limits.candidates {
            return Err(Self::exhausted());
        }
        // The comparisons of a long loop are charged as it goes, not only when it ends.
        if self.work.candidates.is_multiple_of(2048) {
            self.charge(plan)?;
        }
        Ok(())
    }
}

/// How the order was applied to a search.
#[derive(Debug, Clone, Default)]
pub struct OrderOutcome {
    pub keys: Vec<SortKey>,
    /// The contribution type each key reads (to present its values).
    pub kinds: Vec<Option<crate::semantic_filter::ContributionKind>>,
    /// The listing follows the keys (always true when none was requested).
    pub applied: bool,
    /// Why the keys were not applied: `SORT_WORK_LIMIT` or `UNSUPPORTED_PRECISION`.
    pub code: Option<&'static str>,
    pub message: Option<String>,
    pub work: SortWork,
}
impl OrderOutcome {
    pub fn requested(&self) -> bool {
        !self.keys.is_empty()
    }
}

/// The value an identity or a Family is ordered by: the best sort vector one valid build reaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rank {
    /// `false`: the value could not be certified, so there is no exact ranking for it.
    pub exact: bool,
    /// What each key reads from the winning build, as exact units (`None`: absent).
    pub values: Vec<Option<i64>>,
    /// The key vector the listing compares, smaller first (absent last, `DESC` negated).
    pub(crate) order: [i64; MAX_SORT_KEYS],
}
impl Rank {
    pub(crate) fn uncertified() -> Self {
        Self {
            exact: false,
            values: vec![],
            order: [0; MAX_SORT_KEYS],
        }
    }
}

/// How the keys compare candidates.
pub(crate) struct RankPlan {
    plan: SortPlan,
    /// Leading run of stat keys: a plain lexicographic chain of (dimension, +1 DESC / -1 ASC).
    lead: Vec<(usize, i8)>,
    /// Everything between the chains: compared component by component.
    rest: Vec<(usize, i8)>,
    /// Trailing run of stat keys (after the last aggregate): a chain again.
    tail: Vec<(usize, i8)>,
    /// Dominance comparisons made since the budget last charged them.
    comparisons: std::cell::Cell<u64>,
}
fn better(a: i64, b: i64, orient: i8) -> Ordering {
    if orient > 0 { a.cmp(&b) } else { b.cmp(&a) }
}
impl RankPlan {
    fn new(plan: SortPlan) -> Self {
        let keys = plan.keys();
        let orient = |k: &PlanKey| if k.descending { 1i8 } else { -1i8 };
        let coords = |k: &PlanKey| -> Vec<usize> {
            match &k.source {
                Source::Dim(d) => vec![*d],
                Source::Highest(m) | Source::Lowest(m) => m.clone(),
            }
        };
        let is_dim = |k: &PlanKey| matches!(k.source, Source::Dim(_));
        let lead_len = keys.iter().take_while(|k| is_dim(k)).count();
        let tail_len = keys[lead_len..]
            .iter()
            .rev()
            .take_while(|k| is_dim(k))
            .count();
        let middle_end = keys.len() - tail_len;
        let chain = |range: std::ops::Range<usize>| -> Vec<(usize, i8)> {
            keys[range]
                .iter()
                .flat_map(|k| coords(k).into_iter().map(move |d| (d, orient(k))))
                .collect()
        };
        Self {
            lead: chain(0..lead_len),
            rest: chain(lead_len..middle_end),
            tail: chain(middle_end..keys.len()),
            comparisons: std::cell::Cell::new(0),
            plan,
        }
    }
    /// Whether `x` is at least as good as `y` for EVERY continuation (same presence flags are
    /// required by the caller). Sound because each key is monotone in the direction it wants:
    /// a stat key in its own coordinate, an aggregate in every member. The leading chain decides
    /// as soon as it differs (the translation invariance of lexicographic order keeps that
    /// difference whatever is added); the aggregates and the stat keys between them need every
    /// component at least as good; the trailing chain needs the lexicographic order.
    fn dominates(&self, x: &Cand, y: &Cand) -> bool {
        self.comparisons.set(self.comparisons.get() + 1);
        for &(d, o) in &self.lead {
            match better(x.p[d], y.p[d], o) {
                Ordering::Greater => return true,
                Ordering::Less => return false,
                Ordering::Equal => {}
            }
        }
        for &(d, o) in &self.rest {
            if better(x.p[d], y.p[d], o) == Ordering::Less {
                return false;
            }
        }
        for &(d, o) in &self.tail {
            match better(x.p[d], y.p[d], o) {
                Ordering::Greater => return true,
                Ordering::Less => return false,
                Ordering::Equal => {}
            }
        }
        true
    }
    /// Adds `c` to a frontier unless something already there dominates it (an equal candidate
    /// counts); removes what `c` dominates. Returns whether the frontier changed.
    fn insert(&self, front: &mut Vec<Cand>, c: Cand) -> bool {
        if front
            .iter()
            .any(|y| y.flags == c.flags && self.dominates(y, &c))
        {
            return false;
        }
        front.retain(|y| !(y.flags == c.flags && self.dominates(&c, y)));
        front.push(c);
        true
    }
    pub(crate) fn merge(&self, front: &mut Vec<Cand>, other: &[Cand]) {
        for c in other {
            self.insert(front, *c);
        }
    }
    pub(crate) fn kinds(&self) -> Vec<Option<crate::semantic_filter::ContributionKind>> {
        self.plan.keys().iter().map(|k| k.kind.clone()).collect()
    }
    /// The key vector of a complete build whose payload totals are `c`.
    pub(crate) fn score(&self, c: &Cand) -> Rank {
        let mut values = [None; MAX_SORT_KEYS];
        let total = |d: usize| ((c.flags >> d) & 1 == 1).then_some(c.p[d]);
        self.plan.key_values(&mut values[..self.plan.len()], &total);
        let mut order = [0i64; MAX_SORT_KEYS];
        for (k, (slot, key)) in order.iter_mut().zip(self.plan.keys()).enumerate() {
            *slot = match values[k] {
                None => i64::MAX,
                Some(v) if key.descending => v.checked_neg().unwrap_or(i64::MAX - 1),
                Some(v) => v,
            };
        }
        Rank {
            exact: true,
            values: values[..self.plan.len()].to_vec(),
            order,
        }
    }
}

/// The dimensions the sort keys read (all of them payload, even those that are also criteria: the
/// payload never shares a vector with the validity machinery) and how the keys compare them.
pub(crate) struct SortDims {
    pub dims: Vec<Dimension>,
    pub plan: RankPlan,
}
impl SortDims {
    pub fn resolve(sort: &[SortKey], kinds: &Kinds, stats: &StatCatalogue) -> Result<Self> {
        let mut resolved: Vec<Resolved> = vec![];
        let plan = SortPlan::resolve(sort, &mut resolved, kinds, stats)
            .map_err(|e| error("INVALID_SORT", e.to_string()))?;
        let dims = resolved
            .into_iter()
            .map(|r| {
                let kind = r.kind.ok_or_else(|| {
                    error(
                        "INVALID_SORT",
                        format!("No static contribution type is registered for {}", r.stat),
                    )
                })?;
                Ok(Dimension {
                    criterion: Criterion {
                        stat_id: r.stat,
                        ..r.criterion
                    },
                    kind,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            dims,
            plan: RankPlan::new(plan),
        })
    }
    /// The payload of some contributions (a gear atom or a Ninja baseline).
    pub fn project<'a>(
        &self,
        entries: impl Iterator<Item = &'a crate::LedgerEntry>,
    ) -> Result<Cand> {
        let (vector, _) = super::projection::project_bounded(&self.dims, entries)?;
        let mut c = Cand::ZERO;
        for (d, v) in vector.iter().enumerate() {
            c.p[d] = v.units;
            c.flags |= u8::from(v.present) << d;
        }
        Ok(c)
    }
}

type Table = BTreeMap<ContributionVector, Vec<Cand>>;
/// For each final vector of the criteria projection (`keyed`) or for the whole side (`!keyed`: one
/// zero vector), the frontier of payloads of the complete loadouts that reach it.
fn build_table(
    data: &DomainData,
    plan: &RankPlan,
    keyed: bool,
    budget: &mut SortBudget,
) -> Result<Table> {
    let mut dp: HashMap<State, Vec<Cand>> = HashMap::from([(data.initial(), vec![Cand::ZERO])]);
    for atoms in &data.sets {
        let mut coarse: BTreeMap<(u8, ContributionVector), Vec<Cand>> = BTreeMap::new();
        for a in atoms {
            let key = (
                a.mask,
                if keyed {
                    a.vector.clone()
                } else {
                    zero(data.width)
                },
            );
            plan.merge(coarse.entry(key).or_default(), &a.sort);
        }
        budget.charge(plan)?;
        let mut next: HashMap<State, Vec<Cand>> = HashMap::new();
        for (state, cands) in dp {
            for ((mask, vector), options) in &coarse {
                let Some(after) = data.after_parts(&state, *mask, vector)? else {
                    continue;
                };
                budget.transition()?;
                if !next.contains_key(&after) {
                    budget.state()?;
                }
                let front = next.entry(after).or_default();
                for c in &cands {
                    for o in options {
                        budget.candidate(plan)?;
                        plan.insert(front, c.add(o)?);
                    }
                }
                budget.work.largest_frontier = budget.work.largest_frontier.max(front.len() as u64);
            }
            // The set takes no piece.
            if !next.contains_key(&state) {
                budget.state()?;
            }
            plan.merge(next.entry(state).or_default(), &cands);
            budget.charge(plan)?;
        }
        dp = next;
    }
    let mut table = Table::new();
    for (state, cands) in dp {
        if data.final_state(&state) {
            let vector = if keyed {
                state.vector
            } else {
                zero(data.width)
            };
            plan.merge(table.entry(vector).or_default(), &cands);
        }
    }
    budget.charge(plan)?;
    Ok(table)
}

/// Which complete loadouts of each side a Family holds.
pub(crate) enum FamilyKeys<'a> {
    /// Every complete loadout of both sides.
    Universal,
    /// The final criteria vectors of the Equipment and of the Accessory side.
    Sets(&'a [ContributionVector], &'a [ContributionVector]),
}
/// Tables per gear fingerprint, the ranking's running state and its first failure. Once the run has
/// failed nothing else is computed and every listing keeps its default order.
pub(crate) struct SortRun {
    pub dims: SortDims,
    pub budget: SortBudget,
    pub failed: Option<(&'static str, String)>,
    keyed: BTreeMap<(String, bool), Arc<Table>>,
    whole: BTreeMap<(String, bool), Arc<Vec<Cand>>>,
}
impl SortRun {
    pub fn clear_cached_tables(&mut self) {
        self.keyed.clear();
        self.whole.clear();
    }

    pub fn new(dims: SortDims, limits: SortLimits) -> Self {
        Self {
            dims,
            budget: SortBudget {
                limits,
                work: SortWork::default(),
                execution: None,
            },
            failed: None,
            keyed: BTreeMap::new(),
            whole: BTreeMap::new(),
        }
    }
    /// The payload of a Ninja's baseline; `None` when it cannot be projected exactly.
    pub fn baseline<'a>(
        &self,
        entries: impl Iterator<Item = &'a crate::LedgerEntry>,
    ) -> Option<Cand> {
        self.dims.project(entries).ok()
    }
    fn keyed_table(&mut self, fp: &str, equipment: bool, data: &DomainData) -> Result<Arc<Table>> {
        let key = (fp.to_string(), equipment);
        if let Some(t) = self.keyed.get(&key) {
            return Ok(t.clone());
        }
        let t = Arc::new(build_table(data, &self.dims.plan, true, &mut self.budget)?);
        self.keyed.insert(key, t.clone());
        Ok(t)
    }
    /// The frontier of every complete loadout of a side.
    fn whole_frontier(
        &mut self,
        fp: &str,
        equipment: bool,
        data: &DomainData,
    ) -> Result<Arc<Vec<Cand>>> {
        let key = (fp.to_string(), equipment);
        if let Some(f) = self.whole.get(&key) {
            return Ok(f.clone());
        }
        let mut front = vec![];
        if let Some(t) = self.keyed.get(&key) {
            for cands in t.values() {
                self.dims.plan.merge(&mut front, cands);
            }
        } else {
            let t = build_table(data, &self.dims.plan, false, &mut self.budget)?;
            for cands in t.values() {
                self.dims.plan.merge(&mut front, cands);
            }
        }
        self.budget.charge(&self.dims.plan)?;
        let front = Arc::new(front);
        self.whole.insert(key, front.clone());
        Ok(front)
    }
    fn side(
        &mut self,
        fp: &str,
        equipment: bool,
        data: &DomainData,
        keys: Option<&[ContributionVector]>,
    ) -> Result<Vec<Cand>> {
        let Some(keys) = keys else {
            return Ok(self.whole_frontier(fp, equipment, data)?.to_vec());
        };
        let table = self.keyed_table(fp, equipment, data)?;
        let mut front = vec![];
        for k in keys {
            let cands = table.get(k).ok_or_else(|| {
                error(
                    "INDEX_INVARIANT",
                    "A Family key is missing from the ranking table",
                )
            })?;
            self.budget.candidate(&self.dims.plan)?;
            self.dims.plan.merge(&mut front, cands);
        }
        self.budget.charge(&self.dims.plan)?;
        Ok(front)
    }
    /// The rank of one Family: the best sort vector over the rectangle `equipment x accessories`
    /// (every pair of it is valid), on top of the context's baseline. Dominated candidates never
    /// win, so combining the two frontiers is exact.
    pub fn family(
        &mut self,
        fp: &str,
        e: &DomainData,
        a: &DomainData,
        baseline: Option<&Cand>,
        keys: FamilyKeys<'_>,
    ) -> Rank {
        if self.failed.is_some() {
            return Rank::uncertified();
        }
        let Some(baseline) = baseline else {
            // This context's baseline cannot be projected exactly: only its own order is lost.
            return Rank::uncertified();
        };
        match self.family_inner(fp, e, a, baseline, keys) {
            Ok(rank) => rank,
            Err(e) => {
                self.failed = Some((
                    if e.code == "SORT_WORK_LIMIT" {
                        "SORT_WORK_LIMIT"
                    } else {
                        "UNSUPPORTED_PRECISION"
                    },
                    e.message,
                ));
                Rank::uncertified()
            }
        }
    }
    fn family_inner(
        &mut self,
        fp: &str,
        e: &DomainData,
        a: &DomainData,
        baseline: &Cand,
        keys: FamilyKeys<'_>,
    ) -> Result<Rank> {
        if let Some(why) = e.sort_error.as_ref().or(a.sort_error.as_ref()) {
            return Err(error("UNSUPPORTED_PRECISION", why.clone()));
        }
        let (ek, ak) = match keys {
            FamilyKeys::Universal => (None, None),
            FamilyKeys::Sets(ev, av) => (Some(ev), Some(av)),
        };
        let es = self.side(fp, true, e, ek)?;
        let acc = self.side(fp, false, a, ak)?;
        let mut best: Option<Rank> = None;
        for ce in &es {
            let with_equipment = baseline.add(ce)?;
            for ca in &acc {
                self.budget.candidate(&self.dims.plan)?;
                let rank = self.dims.plan.score(&with_equipment.add(ca)?);
                if best.as_ref().is_none_or(|b| rank.order < b.order) {
                    best = Some(rank);
                }
            }
        }
        self.budget.charge(&self.dims.plan)?;
        best.ok_or_else(|| error("INDEX_INVARIANT", "A Family has no complete loadout"))
    }
}
