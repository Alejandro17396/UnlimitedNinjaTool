use super::*;
use super::{
    domain::{
        DistributionEntry, DomainData, distribution_with_spill, prepare_accessories,
        prepare_equipment,
    },
    index::{FamilyIndex, RecoveryDomains},
    projection::matches,
    rank::{FamilyKeys, SortDims, SortRun},
};
use crate::semantic_filter::{ContributionKind, Kinds};
use crate::sort_order::SortKey;
use ::domain::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub struct SearchCatalogue<'a> {
    pub ninjas: &'a [&'a NinjaDefinition],
    pub equipment: &'a [&'a EquipmentSetDefinition],
    pub accessories: &'a [&'a AccessorySetDefinition],
    pub stats: &'a StatCatalogue,
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct PreflightContext {
    pub context: ProfileNinja,
    pub baseline: ContributionVector,
    pub baseline_satisfies: bool,
    pub residuals: Vec<f64>,
    pub status: String,
    pub equipment_states: Option<usize>,
    pub accessory_states: Option<usize>,
    pub issue: Option<String>,
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct NinjaResult {
    pub ninja_id: ContentId,
    pub role: NinjaRole,
    pub combat_type: Option<CombatType>,
    pub families: CertifiedCount,
    pub concrete_builds: CertifiedCount,
    pub eligible_contexts: usize,
    pub baseline_satisfied_contexts: usize,
    /// Certified lower bounds, even while other contexts of this identity are still pending.
    pub found_families: BigCount,
    pub found_concrete_builds: BigCount,
    /// The value the identity is ordered by (Order Results only; the application presents it).
    #[serde(skip)]
    pub rank: Option<Rank>,
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct BuildFamily {
    pub id: usize,
    pub context: ProfileNinja,
    pub equipment: String,
    pub accessories: String,
    pub concrete_builds: CertifiedCount,
    pub combined_profiles: CertifiedCount,
    pub universal: bool,
    /// The value the Family is ordered by (Order Results only).
    #[serde(skip)]
    pub rank: Option<Rank>,
}
#[derive(Clone)]
pub(super) struct Family {
    dto: BuildFamily,
    baseline: ContributionVector,
    index: FamilyIndex,
}
pub struct NinjaSearch {
    pub query: NinjaGeneratorQuery,
    pub dimensions: Vec<Dimension>,
    pub ninjas: Vec<NinjaResult>,
    pub preflight: Vec<PreflightContext>,
    pub work: Work,
    pub statistics: SearchStatistics,
    /// How the requested order (if any) was applied. Never changes what is valid.
    pub order: OrderOutcome,
    pub(super) families: Vec<Family>,
    /// With an applied order: the Families of each identity, best first. Their ids are unchanged.
    family_order: Option<BTreeMap<ContentId, Vec<usize>>>,
}

/// Registered static types include absent contexts, so absence remains a search outcome.
pub fn contribution_kinds(c: &SearchCatalogue<'_>) -> Kinds {
    let mut kinds = Kinds::new();
    let mut effects = vec![];
    for n in c.ninjas {
        effects.extend(n.talent.effects.iter());
        for a in &n.talent_awakenings {
            for op in &a.operations {
                match op {
                    AwakeningOperation::AddEffectGroup { effects: e, .. }
                    | AwakeningOperation::ReplaceEffectGroup { effects: e, .. } => {
                        effects.extend(e)
                    }
                    _ => (),
                }
            }
        }
    }
    for e in c.equipment {
        for b in e
            .set_bonuses
            .iter()
            .chain(e.variants.iter().flat_map(|v| v.set_bonuses.iter()))
        {
            effects.extend(&b.effects)
        }
        for p in e.pieces.iter().flat_map(|p| p.stats.iter()).chain(
            e.variants
                .iter()
                .flat_map(|v| v.piece_stats.iter().flat_map(|p| p.stats.iter())),
        ) {
            kinds
                .entry(p.stat_id.clone())
                .or_default()
                .insert(ContributionKind {
                    operation: Operation::AddFlat,
                    stacking_rule: Some("ADDITIVE".into()),
                    cap_policy: None,
                });
        }
    }
    for a in c.accessories {
        for b in a
            .pair_bonuses
            .iter()
            .chain(a.variants.iter().flat_map(|v| v.pair_bonuses.iter()))
        {
            effects.extend(&b.effects)
        }
        for b in a
            .full_set_bonus
            .iter()
            .chain(a.variants.iter().filter_map(|v| v.full_set_bonus.as_ref()))
        {
            effects.extend(&b.effects)
        }
        for p in a.pieces.iter().flat_map(|p| p.stats.iter()).chain(
            a.variants
                .iter()
                .flat_map(|v| v.piece_stats.iter().flat_map(|p| p.stats.iter())),
        ) {
            kinds
                .entry(p.stat_id.clone())
                .or_default()
                .insert(ContributionKind {
                    operation: Operation::AddFlat,
                    stacking_rule: Some("ADDITIVE".into()),
                    cap_policy: None,
                });
        }
    }
    for e in effects {
        if crate::static_blocker(e).is_some() {
            continue;
        }
        for action in &e.actions {
            if crate::defensive::control_rate_reduction(e, action).is_some() {
                kinds
                    .entry("stat:control_resistance".into())
                    .or_default()
                    .insert(ContributionKind {
                        operation: Operation::AddPercentPoints,
                        stacking_rule: Some("ADDITIVE".into()),
                        cap_policy: None,
                    });
            }
            if let EffectAction::ModifyStat {
                stat_id,
                operation,
                stacking_rule,
                cap_policy,
                ..
            } = action
                && *operation != Operation::MultiplyCurrent
                && stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE")
            {
                kinds
                    .entry(stat_id.clone())
                    .or_default()
                    .insert(ContributionKind {
                        operation: *operation,
                        stacking_rule: stacking_rule.clone(),
                        cap_policy: *cap_policy,
                    });
            }
        }
    }
    kinds
}
pub(super) fn fingerprint(c: &SearchCatalogue<'_>, owner: &Actor) -> String {
    // Reuse across identities only when every wearer-dependent selector agrees.
    let effects = c
        .equipment
        .iter()
        .flat_map(|d| {
            d.set_bonuses
                .iter()
                .chain(d.variants.iter().flat_map(|v| &v.set_bonuses))
        })
        .flat_map(|b| &b.effects)
        .chain(
            c.accessories
                .iter()
                .flat_map(|d| {
                    d.pair_bonuses
                        .iter()
                        .chain(d.variants.iter().flat_map(|v| &v.pair_bonuses))
                })
                .flat_map(|b| &b.effects),
        )
        .chain(
            c.accessories
                .iter()
                .flat_map(|d| {
                    d.full_set_bonus
                        .iter()
                        .chain(d.variants.iter().filter_map(|v| v.full_set_bonus.as_ref()))
                })
                .flat_map(|b| &b.effects),
        );
    // Gear is evaluated with the wearer as the only actor. Two different profiles can
    // share both coverage graphs if they equip the same weapons and receive exactly
    // the same effects. Comparing raw identities or natures retains duplicate graphs.
    let mut key = String::new();
    for kind in [WeaponKind::Kunai, WeaponKind::Shuriken, WeaponKind::Scroll] {
        key.push(
            if crate::weapon_compatibility(owner.combat_type, kind)
                == crate::WeaponCompatibility::Compatible
            {
                '1'
            } else {
                '0'
            },
        );
    }
    for effect in effects {
        let t = &effect.target;
        if effect.trigger != "ALWAYS"
            || crate::static_blocker(effect).is_some()
            || t.side == Side::Enemy
            || (t.side == Side::Ally && !t.include_self)
            || (t.roles.is_empty()
                && t.natures.is_empty()
                && t.genders.is_empty()
                && t.combat_types.is_empty()
                && t.character_ids.is_empty()
                && t.character_group_ids.is_empty()
                && t.is_main_character.is_none())
        {
            continue;
        }
        let receives = !crate::target_candidates(t, owner, std::slice::from_ref(owner)).is_empty();
        key.push(if receives { '1' } else { '0' });
    }
    key
}
type Distribution = BTreeMap<ContributionVector, DistributionEntry>;
struct Prepared {
    recovery: Arc<RecoveryDomains>,
    e: Arc<DomainData>,
    a: Arc<DomainData>,
    ec: BigCount,
    ac: BigCount,
    ed: Option<Distribution>,
    ad: Option<Distribution>,
    relations: BTreeMap<ContributionVector, Arc<Vec<RelationGroup>>>,
    envelopes: Option<(ContributionEnvelope, ContributionEnvelope)>,
}
impl Prepared {
    fn retained_units(&self) -> usize {
        self.e.retained_units()
            + self.a.retained_units()
            + self.ed.as_ref().map_or(0, BTreeMap::len)
            + self.ad.as_ref().map_or(0, BTreeMap::len)
            + self
                .relations
                .values()
                .flat_map(|r| r.iter())
                .map(|g| 2 * (g.av.len() + g.ev.len()))
                .sum::<usize>()
    }
}
struct RelationGroup {
    av: Vec<ContributionVector>,
    ev: Vec<ContributionVector>,
    equipment_count: BigCount,
    accessory_count: BigCount,
    ev_set: Arc<BTreeSet<ContributionVector>>,
    av_set: Arc<BTreeSet<ContributionVector>>,
}
struct ContributionEnvelope {
    low: Vec<i64>,
    high: Vec<i64>,
    present: Vec<bool>,
}
impl ContributionEnvelope {
    fn of(distribution: &Distribution, width: usize, budget: &mut Budget) -> Result<Self> {
        let mut out = Self {
            low: vec![i64::MAX; width],
            high: vec![i64::MIN; width],
            present: vec![false; width],
        };
        for vector in distribution.keys() {
            budget.step(2)?;
            for (i, v) in vector.iter().enumerate() {
                out.low[i] = out.low[i].min(v.units);
                out.high[i] = out.high[i].max(v.units);
                out.present[i] |= v.present;
            }
        }
        Ok(out)
    }
}
/// Exact complete-loadout extrema are used only to prove impossibility, never feasibility.
fn impossible_projected(
    dimensions: &[Dimension],
    mode: crate::semantic_filter::MatchMode,
    baseline: &ContributionVector,
    e: &ContributionEnvelope,
    a: &ContributionEnvelope,
) -> Result<bool> {
    use crate::semantic_filter::{Comparator, MatchMode};
    let mut failed = Vec::with_capacity(dimensions.len());
    for (i, d) in dimensions.iter().enumerate() {
        let low = baseline[i]
            .units
            .checked_add(e.low[i])
            .and_then(|n| n.checked_add(a.low[i]))
            .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Combined envelope overflow"))?;
        let high = baseline[i]
            .units
            .checked_add(e.high[i])
            .and_then(|n| n.checked_add(a.high[i]))
            .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Combined envelope overflow"))?;
        let absent = !baseline[i].present && !e.present[i] && !a.present[i];
        let lo = super::projection::amount(low);
        let hi = super::projection::amount(high);
        let c = &d.criterion;
        let impossible = match c.comparator {
            Comparator::Gte | Comparator::Gt => !c.comparator.holds(hi, c.value),
            Comparator::Lte | Comparator::Lt => !c.comparator.holds(lo, c.value),
            Comparator::Eq => {
                !Comparator::Gte.holds(hi, c.value) || !Comparator::Lte.holds(lo, c.value)
            }
        };
        failed.push(absent || impossible);
    }
    Ok(!dimensions.is_empty()
        && match mode {
            MatchMode::All => failed.iter().any(|f| *f),
            MatchMode::Any => failed.iter().all(|f| *f),
        })
}
fn universal(
    dims: &[Dimension],
    mode: crate::semantic_filter::MatchMode,
    b: &ContributionVector,
    e: &DomainData,
    a: &DomainData,
) -> bool {
    if dims.is_empty() {
        return true;
    }
    let guaranteed = |i: usize| {
        if !b[i].present {
            return false;
        }
        let low = b[i].units + e.suffix_min[0][i] + a.suffix_min[0][i];
        let high = b[i].units + e.suffix_max[0][i] + a.suffix_max[0][i];
        let c = &dims[i].criterion;
        c.comparator.holds(super::projection::amount(low), c.value)
            && c.comparator.holds(super::projection::amount(high), c.value)
    };
    match mode {
        crate::semantic_filter::MatchMode::All => (0..dims.len()).all(guaranteed),
        crate::semantic_filter::MatchMode::Any => (0..dims.len()).any(guaranteed),
    }
}
fn coverage_count(data: &DomainData, budget: &mut Budget) -> Result<BigCount> {
    // No projection is needed to count a universal product. Mechanical distinctions stay lazy.
    let mut dp = BTreeMap::<(u8, Vec<usize>), BigCount>::from([((0, vec![]), BigCount::one())]);
    for atoms in &data.sets {
        let mut local = BTreeMap::<u8, BigCount>::new();
        for atom in atoms {
            local
                .entry(atom.mask)
                .or_default()
                .add(&BigCount::from_usize(atom.members.len()));
        }
        let mut next = dp.clone();
        for ((mask, sig), n) in &dp {
            for (am, count) in &local {
                if mask & am != 0 {
                    continue;
                }
                let state = super::domain::State {
                    mask: *mask,
                    signature: sig.clone(),
                    vector: zero(data.width),
                };
                let atom = super::domain::Atom {
                    magnitude: vec![],
                    mask: *am,
                    vector: zero(data.width),
                    mechanical: atoms[0].mechanical.clone(),
                    members: vec![],
                    sort: vec![],
                };
                let Some(s) = data.after(&state, &atom)? else {
                    continue;
                };
                budget.step(2)?;
                budget.memory(dp.len().saturating_add(next.len() + 1))?;
                let key = (s.mask, s.signature);
                if !next.contains_key(&key) {
                    budget.step(1)?
                }
                next.entry(key).or_default().add(&n.product(count));
            }
        }
        dp = next;
    }
    let mut n = BigCount::zero();
    for ((mask, signature), count) in dp {
        if data.final_state(&super::domain::State {
            mask,
            signature,
            vector: zero(data.width),
        }) {
            n.add(&count)
        }
    }
    Ok(n)
}
fn impossible_bounds(
    dims: &[Dimension],
    mode: crate::semantic_filter::MatchMode,
    b: &ContributionVector,
    e: &DomainData,
    a: &DomainData,
) -> Result<bool> {
    use crate::semantic_filter::Comparator;
    let mut impossible = vec![];
    for (i, d) in dims.iter().enumerate() {
        let low = b[i]
            .units
            .checked_add(e.suffix_min[0][i])
            .and_then(|v| v.checked_add(a.suffix_min[0][i]))
            .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Combined envelope overflow"))?;
        let high = b[i]
            .units
            .checked_add(e.suffix_max[0][i])
            .and_then(|v| v.checked_add(a.suffix_max[0][i]))
            .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Combined envelope overflow"))?;
        let present = b[i].present
            || e.sets
                .iter()
                .chain(a.sets.iter())
                .flatten()
                .any(|atom| atom.vector[i].present);
        let lo = super::projection::amount(low);
        let hi = super::projection::amount(high);
        let c = &d.criterion;
        let impossible_numeric = match c.comparator {
            Comparator::Gte | Comparator::Gt => !c.comparator.holds(hi, c.value),
            Comparator::Lte | Comparator::Lt => !c.comparator.holds(lo, c.value),
            Comparator::Eq => {
                !Comparator::Gte.holds(hi, c.value) || !Comparator::Lte.holds(lo, c.value)
            }
        };
        impossible.push(!present || impossible_numeric);
    }
    Ok(!dims.is_empty()
        && match mode {
            crate::semantic_filter::MatchMode::All => impossible.iter().any(|v| *v),
            crate::semantic_filter::MatchMode::Any => impossible.iter().all(|v| *v),
        })
}
impl NinjaSearch {
    /// Generate with the default order: exactly the search without any sort key.
    pub fn build(
        c: &SearchCatalogue<'_>,
        query: NinjaGeneratorQuery,
        limits: SearchLimits,
    ) -> Result<Self> {
        Self::build_sorted(c, query, &[], limits, SortLimits::default())
    }
    /// Generate, and rank its identities and Families by `sort` (Order Results). The keys never
    /// take part in what is valid, how many builds there are or how it is certified: the ranking
    /// has its own work budget and its own failures, and when it cannot be certified the listing
    /// simply keeps the default order (`order.applied == false`).
    pub fn build_sorted(
        c: &SearchCatalogue<'_>,
        query: NinjaGeneratorQuery,
        sort: &[SortKey],
        limits: SearchLimits,
        sort_limits: SortLimits,
    ) -> Result<Self> {
        Self::build_inner(c, query, sort, limits, sort_limits, None)
    }
    /// Exact execution which parks at batch boundaries, retaining every in-flight calculation.
    pub fn build_progressive(
        c: &SearchCatalogue<'_>,
        query: NinjaGeneratorQuery,
        sort: &[SortKey],
        sort_limits: SortLimits,
        execution: Execution,
    ) -> Result<Self> {
        Self::build_inner(
            c,
            query,
            sort,
            SearchLimits::default(),
            sort_limits,
            Some(execution),
        )
    }
    fn build_inner(
        c: &SearchCatalogue<'_>,
        query: NinjaGeneratorQuery,
        sort: &[SortKey],
        limits: SearchLimits,
        sort_limits: SortLimits,
        execution: Option<Execution>,
    ) -> Result<Self> {
        let kinds = contribution_kinds(c);
        let dimensions = super::projection::resolve(&query.criteria, &kinds, c.stats)?;
        let mut run = if sort.is_empty() {
            None
        } else {
            Some(SortRun::new(
                SortDims::resolve(sort, &kinds, c.stats)?,
                sort_limits,
            ))
        };
        if let Some(run) = &mut run {
            run.budget.execution = execution.clone();
        }
        crate::stat_maximum::normalize_compositions(&query.compositions)
            .map_err(|e| error("INVALID_SCOPE", e.to_string()))?;
        if query.compositions.is_empty() {
            return Err(error(
                "INVALID_SCOPE",
                "Select explicit Equipment compositions",
            ));
        }
        let mut search = Self {
            query,
            dimensions,
            ninjas: vec![],
            preflight: vec![],
            work: Work::default(),
            statistics: SearchStatistics::default(),
            order: OrderOutcome {
                keys: sort.to_vec(),
                kinds: vec![],
                applied: sort.is_empty(),
                code: None,
                message: None,
                work: SortWork::default(),
            },
            families: vec![],
            family_order: None,
        };
        let mut budget = Budget::new(limits);
        budget.execution = execution.clone();
        let mut cached = BTreeMap::<String, Prepared>::new();
        let mut archived = BTreeMap::<String, std::sync::Weak<RecoveryDomains>>::new();
        let ids: BTreeSet<_> = search.query.ninjas.ninja_ids.iter().cloned().collect();
        let natures: BTreeSet<_> = search.query.ninjas.natures.iter().copied().collect();
        let stages: BTreeSet<_> = search.query.ninjas.awakenings.iter().cloned().collect();
        for id in &ids {
            let ninja = c
                .ninjas
                .iter()
                .find(|n| n.id == *id)
                .ok_or_else(|| error("INVALID_POOL", "Unknown Ninja identity"))?;
            let first = search.preflight.len();
            for stage in crate::available_awakening_stages(ninja)?
                .into_iter()
                .filter(|s| stages.contains(s))
            {
                for nature in &natures {
                    search.preflight.push(PreflightContext {
                        context: ProfileNinja {
                            opponent: search.query.opponent,
                            character_id: id.clone(),
                            awakening_stage: stage.clone(),
                            nature: *nature,
                        },
                        baseline: zero(search.dimensions.len()),
                        baseline_satisfies: false,
                        residuals: search
                            .dimensions
                            .iter()
                            .map(|d| d.criterion.value)
                            .collect(),
                        status: "PENDING".into(),
                        equipment_states: None,
                        accessory_states: None,
                        issue: None,
                    });
                }
            }
            search.ninjas.push(NinjaResult {
                ninja_id: id.clone(),
                role: ninja.role,
                combat_type: ninja.combat_type,
                families: CertifiedCount::pending(),
                concrete_builds: CertifiedCount::pending(),
                eligible_contexts: search.preflight.len() - first,
                baseline_satisfied_contexts: 0,
                found_families: BigCount::zero(),
                found_concrete_builds: BigCount::zero(),
                rank: None,
            });
        }
        search.refresh_counts();
        if let Some(execution) = &execution {
            execution.record(&search);
            execution.step(Some(&budget.work))?;
        }
        let mut context_index = 0;
        for id in ids {
            let ninja = c
                .ninjas
                .iter()
                .find(|n| n.id == id)
                .ok_or_else(|| error("INVALID_POOL", "Unknown Ninja identity"))?;
            let mut eligible = 0;
            let mut satisfied = 0;
            let first = search.families.len();
            let mut certified = true;
            let mut published_identity = false;
            for stage in crate::available_awakening_stages(ninja)?
                .into_iter()
                .filter(|s| stages.contains(s))
            {
                for nature in &natures {
                    let context = ProfileNinja {
                        opponent: search.query.opponent,
                        character_id: id.clone(),
                        awakening_stage: stage.clone(),
                        nature: *nature,
                    };
                    eligible += 1;
                    let evaluation = crate::ninja_build::evaluate_ninja(ninja, &context, c.stats)?;
                    let (baseline, baseline_magnitude) = super::projection::project_bounded(
                        &search.dimensions,
                        evaluation.ledger.iter().map(|b| &b.entry),
                    )?;
                    // `None`: this baseline cannot be projected exactly for the order, which only
                    // costs this context its ranking.
                    let base_sort = run
                        .as_ref()
                        .and_then(|r| r.baseline(evaluation.ledger.iter().map(|b| &b.entry)));
                    let baseline_satisfies =
                        matches(&search.dimensions, search.query.match_mode, &baseline);
                    satisfied += usize::from(baseline_satisfies);
                    let mut preflight = PreflightContext {
                        context: context.clone(),
                        baseline: baseline.clone(),
                        baseline_satisfies,
                        residuals: search
                            .dimensions
                            .iter()
                            .zip(&baseline)
                            .map(|(d, n)| d.criterion.value - super::projection::amount(n.units))
                            .collect(),
                        status: "PARTIAL".into(),
                        equipment_states: None,
                        accessory_states: None,
                        issue: None,
                    };
                    search.preflight[context_index] = preflight.clone();
                    search.refresh_counts();
                    if let Some(execution) = &execution {
                        execution.record(&search);
                        // Cached and proven-impossible contexts still yield and accept cancellation.
                        execution.step(Some(&budget.work))?;
                    }
                    let owner = crate::ninja_build::ninja_actor(ninja, &context);
                    let key = fingerprint(c, &owner);
                    let mut retried = false;
                    let attempt = loop {
                        let attempt = (|| -> Result<()> {
                            if owner.combat_type.is_none()
                                && search.query.equipment.candidates.iter().any(|s| {
                                    c.equipment
                                        .iter()
                                        .find(|d| d.id == s.set_id)
                                        .and_then(|d| d.pieces.iter().find(|p| p.id == s.piece_id))
                                        .is_some_and(|p| {
                                            p.slot == EquipmentSlot::Weapon
                                                && p.weapon_kind.is_some()
                                        })
                                })
                            {
                                return Err(error(
                                    "COMPATIBILITY_NOT_CERTIFIED",
                                    "This Ninja has no registered combat type; weapon compatibility cannot be certified",
                                ));
                            }

                            if !cached.contains_key(&key) {
                                let (e, a, recovery) = if let Some(recovery) =
                                    archived.get(&key).and_then(std::sync::Weak::upgrade)
                                {
                                    let (e, a) = recovery.load()?;
                                    (e, a, recovery)
                                } else {
                                    let mut equipment = c.equipment.to_vec();
                                    equipment.sort_by_key(|d| &d.id);
                                    let mut accessories = c.accessories.to_vec();
                                    accessories.sort_by_key(|d| &d.id);
                                    let e = prepare_equipment(
                                        &search.query.equipment,
                                        &search.query.compositions,
                                        &equipment,
                                        c.stats,
                                        &owner,
                                        &search.dimensions,
                                        &mut budget,
                                        run.as_ref().map(|r| &r.dims),
                                    )?;
                                    let a = prepare_accessories(
                                        &search.query.accessories,
                                        super::domain::AccessoryDomainScope {
                                            scope: search.query.accessory_scope,
                                            source: search.query.accessory_source,
                                            relevance: search.query.accessory_relevance,
                                            relevance_dims: None,
                                        },
                                        &accessories,
                                        c.stats,
                                        &owner,
                                        &search.dimensions,
                                        &mut budget,
                                        run.as_ref().map(|r| &r.dims),
                                    )?;
                                    let recovery =
                                        Arc::new(RecoveryDomains::new(e.clone(), a.clone()));
                                    (e, a, recovery)
                                };
                                let ec = coverage_count(&e, &mut budget)?;
                                let ac = coverage_count(&a, &mut budget)?;
                                cached.insert(
                                    key.clone(),
                                    Prepared {
                                        recovery,
                                        e,
                                        a,
                                        ec,
                                        ac,
                                        ed: None,
                                        ad: None,
                                        relations: BTreeMap::new(),
                                        envelopes: None,
                                    },
                                );
                            }
                            budget.retained = cached.values().map(Prepared::retained_units).sum();
                            budget.memory(search.preflight.len() + search.families.len())?;
                            let p = cached.get_mut(&key).unwrap();
                            for (i, n) in baseline_magnitude.iter().enumerate() {
                                n.checked_add(p.e.magnitude[i]).and_then(|n|n.checked_add(p.a.magnitude[i])).ok_or_else(||error("UNSUPPORTED_PRECISION","Canonical accumulation cannot be certified within its exact magnitude envelope"))?;
                            }
                            if p.ec.is_zero() || p.ac.is_zero() {
                                preflight.status = "IMPOSSIBLE_COVERAGE_OR_CONTRIBUTION".into();
                                return Ok(());
                            }
                            if impossible_bounds(
                                &search.dimensions,
                                search.query.match_mode,
                                &baseline,
                                &p.e,
                                &p.a,
                            )? {
                                preflight.status = "IMPOSSIBLE_BOUNDS".into();
                                return Ok(());
                            }
                            if universal(
                                &search.dimensions,
                                search.query.match_mode,
                                &baseline,
                                &p.e,
                                &p.a,
                            ) {
                                let rank = run.as_mut().map(|r| {
                                    r.family(
                                        &key,
                                        &p.e,
                                        &p.a,
                                        base_sort.as_ref(),
                                        FamilyKeys::Universal,
                                    )
                                });
                                let dto = BuildFamily {
                                    id: search.families.len(),
                                    context: context.clone(),
                                    equipment: "Any compatible loadout".into(),
                                    accessories: "Any valid loadout".into(),
                                    concrete_builds: CertifiedCount::exact(p.ec.product(&p.ac)),
                                    combined_profiles: CertifiedCount::pending(),
                                    universal: true,
                                    rank,
                                };
                                search.families.push(Family {
                                    dto,
                                    baseline: baseline.clone(),
                                    index: FamilyIndex::new(p.recovery.clone(), None, None),
                                });
                                preflight.status = "UNIVERSAL".into();
                                return Ok(());
                            }
                            if p.ed.is_none() {
                                p.ed = Some(distribution_with_spill(&p.e, &mut budget, retried)?);
                                budget.retained += p.ed.as_ref().unwrap().len();
                            }
                            if p.ad.is_none() {
                                p.ad = Some(distribution_with_spill(&p.a, &mut budget, retried)?);
                                budget.retained += p.ad.as_ref().unwrap().len();
                            }
                            let ed = p.ed.as_ref().unwrap();
                            let ad = p.ad.as_ref().unwrap();
                            preflight.equipment_states = Some(ed.len());
                            preflight.accessory_states = Some(ad.len());
                            if p.envelopes.is_none() {
                                p.envelopes = Some((
                                    ContributionEnvelope::of(
                                        ed,
                                        search.dimensions.len(),
                                        &mut budget,
                                    )?,
                                    ContributionEnvelope::of(
                                        ad,
                                        search.dimensions.len(),
                                        &mut budget,
                                    )?,
                                ));
                            }
                            let (ee, ae) = p.envelopes.as_ref().unwrap();
                            if impossible_projected(
                                &search.dimensions,
                                search.query.match_mode,
                                &baseline,
                                ee,
                                ae,
                            )? {
                                preflight.status = "IMPOSSIBLE_BOUNDS".into();
                                search.statistics.projected_bound_rejections += 1;
                                search.statistics.avoided_bound_transitions +=
                                    (ed.len() as u64).saturating_mul(ad.len() as u64);
                                return Ok(());
                            }
                            let groups = if let Some(groups) = p.relations.get(&baseline) {
                                search.statistics.relation_cache_hits += 1;
                                search.statistics.avoided_transitions +=
                                    (ed.len() as u64).saturating_mul(ad.len() as u64);
                                groups.clone()
                            } else {
                                search.statistics.relation_evaluations += 1;
                                let mut rectangles = BTreeMap::<
                                    Vec<ContributionVector>,
                                    Vec<ContributionVector>,
                                >::new();
                                let mut relation_units = 0usize;
                                for ev in ed.keys() {
                                    let mut allowed = vec![];
                                    for av in ad.keys() {
                                        budget.step(2)?;
                                        if matches(
                                            &search.dimensions,
                                            search.query.match_mode,
                                            &add(&add(&baseline, ev)?, av)?,
                                        ) {
                                            allowed.push(av.clone());
                                            budget.memory(relation_units + allowed.len())?;
                                        }
                                    }
                                    if !allowed.is_empty() {
                                        // Equal accessory lists occupy one key even if many
                                        // equipment vectors match that same list.
                                        let entry = rectangles.entry(allowed);
                                        relation_units += 1;
                                        if let std::collections::btree_map::Entry::Vacant(v) =
                                            &entry
                                        {
                                            relation_units += v.key().len();
                                        }
                                        budget.memory(relation_units)?;
                                        entry.or_default().push(ev.clone())
                                    }
                                }
                                let mut groups: Vec<_> = rectangles.into_iter().collect();
                                groups.sort_by_key(|(a, e)| {
                                    (
                                        e.iter().map(|v| ed[v].first.clone()).min(),
                                        a.iter().map(|v| ad[v].first.clone()).min(),
                                    )
                                });
                                let groups = Arc::new(
                                    groups
                                        .into_iter()
                                        .map(|(av, ev)| {
                                            let mut equipment_count = BigCount::zero();
                                            for v in &ev {
                                                equipment_count.add(&ed[v].count);
                                            }
                                            let mut accessory_count = BigCount::zero();
                                            for v in &av {
                                                accessory_count.add(&ad[v].count);
                                            }
                                            let ev_set = Arc::new(ev.iter().cloned().collect());
                                            let av_set = Arc::new(av.iter().cloned().collect());
                                            RelationGroup {
                                                av,
                                                ev,
                                                equipment_count,
                                                accessory_count,
                                                ev_set,
                                                av_set,
                                            }
                                        })
                                        .collect::<Vec<_>>(),
                                );
                                p.relations.insert(baseline.clone(), groups.clone());
                                groups
                            };
                            preflight.status = if groups.is_empty() {
                                "IMPOSSIBLE"
                            } else {
                                "EXACT"
                            }
                            .into();
                            for group in groups.iter() {
                                let (av, ev) = (&group.av, &group.ev);
                                let rank = run.as_mut().map(|r| {
                                    r.family(
                                        &key,
                                        &p.e,
                                        &p.a,
                                        base_sort.as_ref(),
                                        FamilyKeys::Sets(ev, av),
                                    )
                                });
                                let dto = BuildFamily {
                                    id: search.families.len(),
                                    context: context.clone(),
                                    equipment: if ev.len() == ed.len() {
                                        "Any compatible loadout"
                                    } else {
                                        "Compatible loadout family; refine to view structures"
                                    }
                                    .into(),
                                    accessories: if av.len() == ad.len() {
                                        "Any valid loadout"
                                    } else {
                                        "Valid accessory family; refine to view structures"
                                    }
                                    .into(),
                                    concrete_builds: CertifiedCount::exact(
                                        group.equipment_count.product(&group.accessory_count),
                                    ),
                                    combined_profiles: CertifiedCount::pending(),
                                    universal: false,
                                    rank,
                                };
                                search.families.push(Family {
                                    dto,
                                    baseline: baseline.clone(),
                                    index: FamilyIndex::new(
                                        p.recovery.clone(),
                                        Some(group.ev_set.clone()),
                                        Some(group.av_set.clone()),
                                    ),
                                });
                            }
                            Ok(())
                        })();
                        // The context publishes families only after all fallible validity
                        // work. Retrying here cannot duplicate a result or change its id.
                        if !retried
                            && attempt.as_ref().is_err_and(|e| e.code == "MEMORY_LIMIT")
                            && !cached.is_empty()
                        {
                            for (old_key, p) in std::mem::take(&mut cached) {
                                if Arc::strong_count(&p.recovery) > 1 {
                                    p.recovery.archive()?;
                                    archived.insert(old_key, Arc::downgrade(&p.recovery));
                                }
                            }
                            if let Some(run) = &mut run {
                                run.clear_cached_tables();
                            }
                            budget.retained = 0;
                            retried = true;
                            continue;
                        }
                        break attempt;
                    };
                    if let Err(e) = attempt {
                        if e.code == "WORK_LIMIT_EXCEEDED"
                            || e.code == "UNSUPPORTED_PRECISION"
                            || e.code == "COMPATIBILITY_NOT_CERTIFIED"
                            || e.code == "MEMORY_LIMIT"
                        {
                            certified = false;
                            preflight.status = "NOT_CERTIFIED".into();
                            preflight.issue = Some(e.message)
                        } else {
                            return Err(e);
                        }
                    }
                    search.preflight[context_index] = preflight;
                    context_index += 1;
                    search.refresh_counts();
                    if let Some(execution) = &execution {
                        execution.record(&search);
                        if !published_identity
                            && search.families.len() > first
                            && context_index < search.preflight.len()
                        {
                            published_identity = true;
                            execution.publish_discovery(&budget.work)?;
                        }
                    }
                }
            }
            let mut concrete = BigCount::zero();
            for f in &search.families[first..] {
                concrete.add(f.dto.concrete_builds.value.as_ref().unwrap())
            }
            // The identity's value is the best of its Families (their union is every valid build
            // of every context). One context Generate could not certify, or one Family the order
            // could not rank, leaves the identity without an exact ranking.
            let rank = run.as_ref().and_then(|_| {
                let mut best: Option<Rank> = None;
                let mut exact = certified;
                for family in &search.families[first..] {
                    match &family.dto.rank {
                        Some(r) if r.exact => {
                            if best.as_ref().is_none_or(|b| r.order < b.order) {
                                best = Some(r.clone())
                            }
                        }
                        _ => exact = false,
                    }
                }
                if exact {
                    best
                } else {
                    Some(Rank::uncertified())
                }
            });
            let result_index = search.ninjas.iter().position(|n| n.ninja_id == id).unwrap();
            search.ninjas[result_index] = NinjaResult {
                ninja_id: id,
                role: ninja.role,
                combat_type: ninja.combat_type,
                families: if certified {
                    CertifiedCount::exact(BigCount::from_usize(search.families.len() - first))
                } else {
                    CertifiedCount::uncertified()
                },
                concrete_builds: if certified {
                    CertifiedCount::exact(concrete.clone())
                } else {
                    CertifiedCount::uncertified()
                },
                eligible_contexts: eligible,
                baseline_satisfied_contexts: satisfied,
                found_families: BigCount::from_usize(search.families.len() - first),
                found_concrete_builds: concrete.clone(),
                rank,
            };
        }
        search.work = budget.work;
        if let Some(execution) = &execution {
            search.statistics.peak_live_units = execution.peak();
        }
        if let Some(run) = run {
            search.apply_order(sort, run);
        }
        Ok(search)
    }
    fn refresh_counts(&mut self) {
        for n in &mut self.ninjas {
            let contexts: Vec<_> = self
                .preflight
                .iter()
                .filter(|p| p.context.character_id == n.ninja_id)
                .collect();
            n.baseline_satisfied_contexts =
                contexts.iter().filter(|p| p.baseline_satisfies).count();
            let ongoing = contexts
                .iter()
                .any(|p| p.status == "PENDING" || p.status == "PARTIAL");
            let uncertified = contexts.iter().any(|p| p.status == "NOT_CERTIFIED");
            let families: Vec<_> = self
                .families
                .iter()
                .filter(|f| f.dto.context.character_id == n.ninja_id)
                .collect();
            n.found_families = BigCount::from_usize(families.len());
            n.found_concrete_builds = BigCount::zero();
            for f in families {
                n.found_concrete_builds
                    .add(f.dto.concrete_builds.value.as_ref().unwrap());
            }
            n.families = if ongoing {
                CertifiedCount::pending()
            } else if uncertified {
                CertifiedCount::uncertified()
            } else {
                CertifiedCount::exact(n.found_families.clone())
            };
            n.concrete_builds = if ongoing {
                CertifiedCount::pending()
            } else if uncertified {
                CertifiedCount::uncertified()
            } else {
                CertifiedCount::exact(n.found_concrete_builds.clone())
            };
        }
    }
    /// Apply a worker delta without discarding indices already expanded by the consumer.
    pub fn apply_update(&mut self, update: SearchUpdate, work: Work, peak_live_units: usize) {
        self.ninjas = update.ninjas;
        self.preflight = update.preflight;
        self.dimensions = update.dimensions;
        self.families.extend(update.families);
        self.statistics = update.statistics;
        self.statistics.peak_live_units = peak_live_units;
        self.work = work;
    }
    pub fn adopt_completed(&mut self, mut completed: Self) {
        for (old, new) in std::mem::take(&mut self.families)
            .into_iter()
            .zip(&mut completed.families)
        {
            new.index = old.index;
            new.dto.combined_profiles = old.dto.combined_profiles;
        }
        *self = completed;
    }
    pub fn pending(query: NinjaGeneratorQuery, sort: &[SortKey]) -> Self {
        Self {
            query,
            dimensions: vec![],
            ninjas: vec![],
            preflight: vec![],
            work: Work::default(),
            statistics: SearchStatistics::default(),
            order: OrderOutcome {
                keys: sort.to_vec(),
                applied: sort.is_empty(),
                ..OrderOutcome::default()
            },
            families: vec![],
            family_order: None,
        }
    }
    pub fn fail_remaining(&mut self, reason: &str) {
        for p in &mut self.preflight {
            if p.status == "PENDING" || p.status == "PARTIAL" {
                p.status = "NOT_CERTIFIED".into();
                p.issue = Some(reason.to_string());
            }
        }
        self.refresh_counts();
    }
    /// Orders the identities and the Families of each identity by their rank, or leaves every
    /// listing in the default order when the ranking failed. Exact ranks first (best first, ties
    /// in the default order), then identities without builds, then those with no exact rank.
    fn apply_order(&mut self, sort: &[SortKey], run: SortRun) {
        self.order = OrderOutcome {
            keys: sort.to_vec(),
            kinds: run.dims.plan.kinds(),
            applied: run.failed.is_none(),
            code: run.failed.as_ref().map(|(code, _)| *code),
            message: run.failed.as_ref().map(|(_, message)| message.clone()),
            work: run.budget.work.clone(),
        };
        if run.failed.is_some() {
            for n in &mut self.ninjas {
                n.rank = None
            }
            for f in &mut self.families {
                f.dto.rank = None
            }
            return;
        }
        fn class(rank: &Option<Rank>) -> u8 {
            match rank {
                Some(r) if r.exact => 0,
                None => 1,
                Some(_) => 2,
            }
        }
        fn compare(a: &Option<Rank>, b: &Option<Rank>) -> std::cmp::Ordering {
            class(a).cmp(&class(b)).then_with(|| match (a, b) {
                (Some(a), Some(b)) if a.exact && b.exact => a.order.cmp(&b.order),
                _ => std::cmp::Ordering::Equal,
            })
        }
        // `sort_by` is stable: ties keep the default (canonical) order.
        self.ninjas.sort_by(|a, b| compare(&a.rank, &b.rank));
        let mut order = BTreeMap::new();
        for n in &self.ninjas {
            let mut ids: Vec<usize> = (0..self.families.len())
                .filter(|i| self.families[*i].dto.context.character_id == n.ninja_id)
                .collect();
            ids.sort_by(|a, b| compare(&self.families[*a].dto.rank, &self.families[*b].dto.rank));
            order.insert(n.ninja_id.clone(), ids);
        }
        self.family_order = Some(order);
    }
    pub fn families(
        &self,
        id: &ContentId,
        offset: usize,
        limit: usize,
    ) -> Result<Vec<BuildFamily>> {
        if limit == 0 || limit > 25 {
            return Err(error("INVALID_PAGE", "Family pages support 1..25 items"));
        }
        if let Some(order) = &self.family_order {
            return Ok(order
                .get(id)
                .into_iter()
                .flatten()
                .skip(offset)
                .take(limit)
                .map(|i| self.families[*i].dto.clone())
                .collect());
        }
        Ok(self
            .families
            .iter()
            .filter(|f| &f.dto.context.character_id == id)
            .skip(offset)
            .take(limit)
            .map(|f| f.dto.clone())
            .collect())
    }
    pub fn profiles(
        &mut self,
        family: usize,
        offset: usize,
        limit: usize,
        mut limits: SearchLimits,
    ) -> Result<ProfilePage> {
        let retained = self
            .families
            .iter()
            .map(|f| f.index.retained_states())
            .sum::<usize>();
        limits.states = limits
            .states
            .min(2_000_000usize.saturating_sub(retained) as u64);
        let f = self
            .families
            .get_mut(family)
            .ok_or_else(|| error("INVALID_FAMILY", "Unknown family"))?;
        let page = f
            .index
            .open()?
            .page(&f.dto.context, &f.baseline, offset, limit, limits)?;
        f.dto.combined_profiles = page.count.clone();
        Ok(page)
    }
    pub fn profile_count(&self, family: usize) -> Result<CertifiedCount> {
        Ok(self
            .families
            .get(family)
            .ok_or_else(|| error("INVALID_FAMILY", "Unknown family"))?
            .dto
            .combined_profiles
            .clone())
    }
    pub fn concrete(
        &mut self,
        family: usize,
        profile: usize,
        offset: BigCount,
        limit: usize,
        mut limits: SearchLimits,
    ) -> Result<ConcretePage> {
        let retained = self
            .families
            .iter()
            .map(|f| f.index.retained_states())
            .sum::<usize>();
        limits.states = limits
            .states
            .min(2_000_000usize.saturating_sub(retained) as u64);
        let f = self
            .families
            .get_mut(family)
            .ok_or_else(|| error("INVALID_FAMILY", "Unknown family"))?;
        f.index
            .open()?
            .concrete(&f.dto.context, profile, offset, limit, limits)
    }
}
