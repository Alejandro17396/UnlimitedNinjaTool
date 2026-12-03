//! Ninja Maximum: the exact maximum of ONE stat (one contribution type) over the universe of
//! complete static Ninja builds a Ninja Generator query selects, and one witness that reaches it.
//!
//! It answers "how much of this stat is possible here?", so it is the Generate query WITHOUT its
//! requirements: the thresholds, ALL/ANY and every other criterion neither limit nor order it
//! (the whole point is to learn a range before choosing thresholds). What defines the candidates
//! still limits it: the Ninjas, Awakenings and Natures (and the opponent they are evaluated
//! against), the Equipment and Accessory pools, the Equipment compositions, and the Accessory
//! scope, contribution source and relevance rule.
//!
//! Relevance (`EVERY_SET_CONTRIBUTES`) reads the directions of the criteria the caller names
//! (`relevance_criteria`, thresholds ignored), as the Equipment and Accessory Maximum do. When it
//! names none, the objective itself is read with the maximizing direction, so the rule always has
//! something to ask a set about; `relevance_basis` says which one was used.
//!
//! The engine is the Generator's own: the same local gear enumeration and projections per
//! Ninja context, the same exact distributions of what each side can contribute, and the same
//! checked integer arithmetic. The numeric contract is therefore the Ninja engine's, NOT the
//! Equipment/Accessory Maximum's: every projected primitive must sit on its binary grid (multiples
//! of 1/64), and a primitive off that grid is reported as an unsupported objective, never rounded.
//! Nothing here counts or recovers builds: for one dimension the best total of a context is its
//! baseline plus the best of each side, found on the distributions, and the witness is read from
//! the canonical first path of the two winning states.
//!
//! A maximum is certified (`Exact`) only when every context of the universe was examined within
//! its work budget and precision contract, and the witness, evaluated by the canonical Ninja
//! evaluator, adds up to exactly that value. Anything else is a typed status and no value.
use super::{
    domain::{
        AccessoryDomainScope, DomainData, distribution, prepare_accessories, prepare_equipment,
    },
    projection::{self, Dimension},
    search::{SearchCatalogue, contribution_kinds, fingerprint},
    *,
};
use crate::{
    accessory_generator::{ContributionSource, Relevance},
    accessory_maximum::RelevanceCriterion,
    accessory_pool::AccessoryPool,
    equipment_pool::EquipmentPool,
    ninja_build::{
        ContributionSource as Origin, NinjaBuildInput, NinjaBuildResult, evaluate_ninja,
        evaluate_ninja_build, ninja_actor,
    },
    semantic_filter::{Comparator, ContributionKind, Criterion, aggregable, counts_toward},
    stat_maximum::{ExactAmount, MaximumStatus, MaximumWork, SingleStatObjective},
};
use ::domain::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// The candidate universe of a Ninja Maximum: what a Ninja Generator query selects, without its
/// requirements.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NinjaMaximumScope {
    pub ninjas: NinjaPool,
    pub equipment: EquipmentPool,
    pub accessories: AccessoryPool,
    /// Explicit, like the Generator's: an empty selection is refused rather than read as All.
    pub compositions: Vec<Vec<usize>>,
    pub accessory_scope: AccessorySearchScope,
    pub accessory_source: ContributionSource,
    pub accessory_relevance: Relevance,
    /// Direction and type only (thresholds never constrain a Maximum). Read for
    /// `EVERY_SET_CONTRIBUTES` only; empty means the objective itself.
    #[serde(default)]
    pub relevance_criteria: Vec<RelevanceCriterion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponent: Option<OpponentScope>,
}
/// What the relevance rule read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RelevanceBasis {
    /// `ANY_VALID`: every complete loadout counts.
    NotApplicable,
    /// The directions of the criteria the caller named.
    Criteria,
    /// No criteria were named: the objective, maximizing.
    Objective,
}
/// How many Ninjas and contexts (identity, Awakening, Nature) the universe holds, and how many of
/// them were examined (all of them when the maximum is certified).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct NinjaUniverse {
    pub ninjas: usize,
    pub contexts: usize,
    pub examined: usize,
}
/// The maximum split by where it comes from, exactly as the canonical evaluator adds it.
#[derive(Debug, Clone, Serialize)]
pub struct NinjaBreakdown {
    pub ninja: ExactAmount,
    pub equipment: ExactAmount,
    pub accessories: ExactAmount,
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaMaximumPart {
    pub source: Origin,
    pub effect_id: Option<EffectId>,
    pub stat_id: StatId,
    pub kind: ContributionKind,
    pub amount: ExactAmount,
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaMaximumWitness {
    /// The exact, reproducible build: Ninja, Awakening, Nature, opponent and both loadouts.
    pub build: ManualNinjaBuild,
    /// The canonical evaluation of that build.
    pub result: NinjaBuildResult,
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaMaximumResult {
    pub status: MaximumStatus,
    pub objective: SingleStatObjective,
    pub resolved_kind: Option<ContributionKind>,
    /// Only with `Exact`.
    pub maximum: Option<ExactAmount>,
    pub witness: Option<NinjaMaximumWitness>,
    pub breakdown: Option<NinjaBreakdown>,
    pub contribution_parts: Vec<NinjaMaximumPart>,
    pub relevance_basis: RelevanceBasis,
    pub universe: NinjaUniverse,
    pub work: MaximumWork,
    pub reason: Option<String>,
}

fn criterion_of(stat: &StatId, kind: &Option<String>, comparator: Comparator) -> Criterion {
    Criterion {
        stat_id: stat.clone(),
        kind: kind.clone(),
        comparator,
        value: 0.0,
    }
}
fn work_of(work: &Work) -> MaximumWork {
    MaximumWork {
        preparation_steps: work.preparation,
        local_states: work.states,
        cover_transitions: work.transitions,
    }
}
/// The state path of a distribution entry as the choices `DomainData::materialize` reads: the
/// canonical first atom of each set (0: the set takes no piece) and its first member.
fn choices(first: &[usize]) -> Vec<(usize, usize)> {
    first
        .iter()
        .map(|atom| {
            if *atom == 0 {
                (usize::MAX, 0)
            } else {
                (*atom - 1, 0)
            }
        })
        .collect()
}

struct Prepared {
    equipment: Arc<DomainData>,
    accessories: Arc<DomainData>,
    equipment_states: BTreeMap<ContributionVector, Vec<usize>>,
    accessory_states: BTreeMap<ContributionVector, Vec<usize>>,
}
struct Best {
    units: i64,
    context: ProfileNinja,
    equipment: Arc<DomainData>,
    accessories: Arc<DomainData>,
    equipment_first: Vec<usize>,
    accessories_first: Vec<usize>,
    parts: (i64, i64, i64),
}

/// The maximum of `objective` over the universe `scope` selects. Typed errors are for requests
/// the catalogue cannot even describe (an unknown Ninja, an invalid pool or scope, a canonical
/// evaluation that fails); every domain outcome is a `MaximumStatus`.
pub fn maximize_ninja(
    objective: &SingleStatObjective,
    scope: &NinjaMaximumScope,
    c: &SearchCatalogue<'_>,
    limits: SearchLimits,
) -> Result<NinjaMaximumResult> {
    let mut result = NinjaMaximumResult {
        status: MaximumStatus::UnsupportedObjective,
        objective: objective.clone(),
        resolved_kind: None,
        maximum: None,
        witness: None,
        breakdown: None,
        contribution_parts: vec![],
        relevance_basis: if scope.accessory_relevance == Relevance::EverySetContributes {
            if scope.relevance_criteria.is_empty() {
                RelevanceBasis::Objective
            } else {
                RelevanceBasis::Criteria
            }
        } else {
            RelevanceBasis::NotApplicable
        },
        universe: NinjaUniverse::default(),
        work: MaximumWork::default(),
        reason: None,
    };
    let kinds = contribution_kinds(c);
    let objective_criterion = criterion_of(
        &objective.stat_id,
        &Some(objective.kind_id.clone()),
        Comparator::Gte,
    );
    let dims =
        match projection::resolve(std::slice::from_ref(&objective_criterion), &kinds, c.stats) {
            Ok(dims) => dims,
            Err(e) => {
                result.reason = Some(e.message);
                return Ok(result);
            }
        };
    result.resolved_kind = Some(dims[0].kind.clone());
    let relevance_dims: Option<Vec<Dimension>> = (scope.accessory_relevance
        == Relevance::EverySetContributes)
        .then(|| {
            let named: Vec<Criterion> = scope
                .relevance_criteria
                .iter()
                .map(|r| criterion_of(&r.stat_id, &r.kind, r.comparator))
                .collect();
            if named.is_empty() {
                Ok(dims.clone())
            } else {
                projection::resolve(&named, &kinds, c.stats)
            }
        })
        .transpose()
        .map_err(|e| error("INVALID_SCOPE", e.message))?;
    let compositions = crate::stat_maximum::normalize_compositions(&scope.compositions)
        .map_err(|e| error("INVALID_SCOPE", e.to_string()))?;
    if compositions.is_empty() {
        return Err(error(
            "INVALID_SCOPE",
            "Select explicit Equipment compositions",
        ));
    }

    let mut budget = Budget::new(limits);
    let outcome = search(
        &dims,
        relevance_dims,
        scope,
        &compositions,
        c,
        &mut budget,
        &mut result,
    );
    result.work = work_of(&budget.work);
    let best = match outcome {
        Ok(best) => best,
        Err(e) => {
            return match e.code {
                // The universe was not examined completely: no value is certified.
                "WORK_LIMIT_EXCEEDED" => {
                    result.status = MaximumStatus::WorkLimitExceeded;
                    result.reason = Some(format!(
                        "The work budget ran out after {} of {} contexts (the work to prepare each context's gear grows with the contexts that differ in role, nature or identity effects). Narrow the Ninjas, Awakenings or Natures.",
                        result.universe.examined, result.universe.contexts
                    ));
                    Ok(result)
                }
                "UNSUPPORTED_PRECISION" | "COMPATIBILITY_NOT_CERTIFIED" | "UNSUPPORTED_KIND" => {
                    result.status = MaximumStatus::UnsupportedObjective;
                    result.reason = Some(e.message);
                    Ok(result)
                }
                _ => Err(e),
            };
        }
    };
    let Some(best) = best else {
        // Nothing was valid, or valid builds had no compatible contribution.
        return Ok(result);
    };

    // The witness: the canonical first state of each winning side, evaluated by the canonical Ninja
    // evaluator. A disagreement is an error, never a certified maximum.
    let equipment = best
        .equipment
        .materialize(&choices(&best.equipment_first))?
        .0;
    let accessories = best
        .accessories
        .materialize(&choices(&best.accessories_first))?
        .1;
    let build = ManualNinjaBuild {
        pvp: None,
        profile: best.context.clone(),
        equipment,
        accessories,
    };
    let ninja = c
        .ninjas
        .iter()
        .find(|n| n.id == build.profile.character_id)
        .ok_or_else(|| error("INVALID_POOL", "Unknown Ninja identity"))?;
    let evaluated = evaluate_ninja_build(&NinjaBuildInput {
        ninja,
        profile: &build.profile,
        equipment: Some(&build.equipment),
        accessories: Some(&build.accessories),
        equipment_sets: c.equipment,
        accessory_sets: c.accessories,
        stats: c.stats,
    })?;
    let mismatch = |why: &str| {
        error(
            "EVALUATION_FAILED",
            format!("The witness disagrees with the exact search: {why}"),
        )
    };
    if !evaluated.issues.is_empty() {
        return Err(mismatch(
            "the canonical evaluator reports issues in the build",
        ));
    }
    let mut signature: Vec<usize> = {
        let mut per_set: BTreeMap<&ContentId, usize> = BTreeMap::new();
        for (_, selection) in build.equipment.slots() {
            let selection = selection.ok_or_else(|| mismatch("an empty Equipment slot"))?;
            *per_set.entry(&selection.set_id).or_default() += 1;
        }
        per_set.into_values().collect()
    };
    signature.sort_unstable_by(|a, b| b.cmp(a));
    let covers_all = crate::equipment_generator::possible_compositions(c.equipment.len())
        .iter()
        .all(|k| compositions.contains(k));
    if !covers_all && !compositions.contains(&signature) {
        return Err(mismatch("the Equipment composition is outside the scope"));
    }
    let counted = |c: &crate::ninja_build::ComposedContribution| match &c.source {
        Origin::Accessory(b) => {
            scope.accessory_source == ContributionSource::TotalAccessory || b.piece_id.is_none()
        }
        _ => true,
    };
    let (total, _) = projection::project_bounded(
        &dims,
        evaluated
            .ledger
            .iter()
            .filter(|l| counted(l))
            .map(|l| &l.entry),
    )?;
    if !total[0].present || total[0].units != best.units {
        return Err(mismatch("the canonical total is not the exact maximum"));
    }
    let objective_stat = &dims[0].criterion.stat_id;
    let mut parts = vec![];
    for l in evaluated.ledger.iter().filter(|l| counted(l)) {
        if aggregable(&l.entry)
            && counts_toward(
                &l.entry.stat_id,
                &ContributionKind::of(&l.entry),
                objective_stat,
                Some(&dims[0].kind),
            )
        {
            parts.push(NinjaMaximumPart {
                source: l.source.clone(),
                effect_id: l.entry.source_effect_id.clone(),
                stat_id: l.entry.stat_id.clone(),
                kind: ContributionKind::of(&l.entry),
                amount: ExactAmount::primitive(l.entry.value).map_err(|_| {
                    error(
                        "UNSUPPORTED_PRECISION",
                        "A contribution is off the exact decimal contract",
                    )
                })?,
            });
        }
    }
    result.status = MaximumStatus::Exact;
    result.maximum = Some(ExactAmount { units: best.units });
    result.breakdown = Some(NinjaBreakdown {
        ninja: ExactAmount {
            units: best.parts.0,
        },
        equipment: ExactAmount {
            units: best.parts.1,
        },
        accessories: ExactAmount {
            units: best.parts.2,
        },
    });
    result.contribution_parts = parts;
    result.witness = Some(NinjaMaximumWitness {
        build,
        result: evaluated,
    });
    Ok(result)
}

/// Every context of the universe, in canonical order (Ninja identity, Awakening in the Ninja's
/// own order, Nature in the domain's order); the first context to reach the best total keeps it.
fn search(
    dims: &[Dimension],
    relevance_dims: Option<Vec<Dimension>>,
    scope: &NinjaMaximumScope,
    compositions: &[Vec<usize>],
    c: &SearchCatalogue<'_>,
    budget: &mut Budget,
    result: &mut NinjaMaximumResult,
) -> Result<Option<Best>> {
    let ids: BTreeSet<_> = scope.ninjas.ninja_ids.iter().cloned().collect();
    let natures: BTreeSet<_> = scope.ninjas.natures.iter().copied().collect();
    let stages: BTreeSet<_> = scope.ninjas.awakenings.iter().cloned().collect();
    result.universe.ninjas = ids.len();
    // The contexts the universe holds, counted before anything is prepared.
    for id in &ids {
        let ninja = c
            .ninjas
            .iter()
            .find(|n| n.id == *id)
            .ok_or_else(|| error("INVALID_POOL", "Unknown Ninja identity"))?;
        result.universe.contexts += crate::available_awakening_stages(ninja)?
            .into_iter()
            .filter(|s| stages.contains(s))
            .count()
            * natures.len();
    }
    let mut cached: BTreeMap<String, Prepared> = BTreeMap::new();
    let mut best: Option<Best> = None;
    // Complete builds exist (some context can wear a full loadout on both sides).
    let mut valid = false;
    for id in ids {
        let ninja = c
            .ninjas
            .iter()
            .find(|n| n.id == id)
            .ok_or_else(|| error("INVALID_POOL", "Unknown Ninja identity"))?;
        for stage in crate::available_awakening_stages(ninja)?
            .into_iter()
            .filter(|s| stages.contains(s))
        {
            for nature in &natures {
                let context = ProfileNinja {
                    opponent: scope.opponent,
                    character_id: id.clone(),
                    awakening_stage: stage.clone(),
                    nature: *nature,
                };
                let evaluation = evaluate_ninja(ninja, &context, c.stats)?;
                let (baseline, baseline_magnitude) =
                    projection::project_bounded(dims, evaluation.ledger.iter().map(|b| &b.entry))?;
                let owner = ninja_actor(ninja, &context);
                if owner.combat_type.is_none()
                    && scope.equipment.candidates.iter().any(|s| {
                        c.equipment
                            .iter()
                            .find(|d| d.id == s.set_id)
                            .and_then(|d| d.pieces.iter().find(|p| p.id == s.piece_id))
                            .is_some_and(|p| {
                                p.slot == EquipmentSlot::Weapon && p.weapon_kind.is_some()
                            })
                    })
                {
                    return Err(error(
                        "COMPATIBILITY_NOT_CERTIFIED",
                        "This Ninja has no registered combat type; weapon compatibility cannot be certified",
                    ));
                }
                let key = fingerprint(c, &owner);
                if !cached.contains_key(&key) {
                    let mut equipment = c.equipment.to_vec();
                    equipment.sort_by_key(|d| &d.id);
                    let mut accessories = c.accessories.to_vec();
                    accessories.sort_by_key(|d| &d.id);
                    let e = prepare_equipment(
                        &scope.equipment,
                        compositions,
                        &equipment,
                        c.stats,
                        &owner,
                        dims,
                        budget,
                        None,
                    )?;
                    let a = prepare_accessories(
                        &scope.accessories,
                        AccessoryDomainScope {
                            scope: scope.accessory_scope,
                            source: scope.accessory_source,
                            relevance: scope.accessory_relevance,
                            relevance_dims: relevance_dims.clone(),
                        },
                        &accessories,
                        c.stats,
                        &owner,
                        dims,
                        budget,
                        None,
                    )?;
                    let equipment_states = distribution(&e, budget)?
                        .into_iter()
                        .map(|(v, entry)| (v, entry.first))
                        .collect();
                    let accessory_states = distribution(&a, budget)?
                        .into_iter()
                        .map(|(v, entry)| (v, entry.first))
                        .collect();
                    cached.insert(
                        key.clone(),
                        Prepared {
                            equipment: e,
                            accessories: a,
                            equipment_states,
                            accessory_states,
                        },
                    );
                }
                let p = &cached[&key];
                for (i, n) in baseline_magnitude.iter().enumerate() {
                    n.checked_add(p.equipment.magnitude[i])
                        .and_then(|n| n.checked_add(p.accessories.magnitude[i]))
                        .ok_or_else(|| {
                            error(
                                "UNSUPPORTED_PRECISION",
                                "Canonical accumulation cannot be certified within its exact magnitude envelope",
                            )
                        })?;
                }
                if p.equipment_states.is_empty() || p.accessory_states.is_empty() {
                    continue;
                }
                valid = true;
                result.universe.examined += 1;
                for (ev, ef) in &p.equipment_states {
                    for (av, af) in &p.accessory_states {
                        budget.step(2)?;
                        let total = add(&add(&baseline, ev)?, av)?;
                        if !total[0].present {
                            continue;
                        }
                        let better = match &best {
                            None => true,
                            Some(b) if total[0].units > b.units => true,
                            // Inside one context, the canonically first pair of states wins a tie;
                            // across contexts the earlier one keeps it.
                            Some(b) => {
                                total[0].units == b.units
                                    && b.context == context
                                    && (ef, af) < (&b.equipment_first, &b.accessories_first)
                            }
                        };
                        if better {
                            best = Some(Best {
                                units: total[0].units,
                                context: context.clone(),
                                equipment: p.equipment.clone(),
                                accessories: p.accessories.clone(),
                                equipment_first: ef.clone(),
                                accessories_first: af.clone(),
                                parts: (baseline[0].units, ev[0].units, av[0].units),
                            });
                        }
                    }
                }
            }
        }
    }
    if best.is_none() {
        result.status = if valid {
            MaximumStatus::NoCompatibleContribution
        } else {
            MaximumStatus::NoValidLoadout
        };
        result.reason = Some(
            if result.universe.contexts == 0 {
                "No Ninja context is eligible: the Awakening or Nature selection has nothing to evaluate"
            } else if valid {
                "Complete builds exist, but none has a compatible contribution to this objective"
            } else {
                "No complete build exists in this universe: some Equipment or Accessory side cannot be filled"
            }
            .into(),
        );
    }
    Ok(best)
}
