//! Single-Ninja Build evaluation (M6): one real `Actor` built from a Ninja definition and its
//! profile, the Ninja's resolved talent evaluated by `evaluate_static`, and the Equipment and
//! Accessory loadouts evaluated by the manual builders' own evaluators with that Ninja as the
//! wearer. Nothing here re-implements stages, thresholds, pairs or effect eligibility: it only
//! composes their results and keeps the provenance of every contribution.
//!
//! The result is a provenance ledger, never a set of final stats: attribute-to-combat-stat
//! formulas, growth and cross-source cap/stacking rules are unknown and are not invented.
use super::accessory_build::{AccessoryBuildResult, evaluate_accessory_build_for};
use super::equipment_build::{
    BuildContribution, BuildSource, BuildSummary, EquipmentBuildResult, GrantedEffect,
    check_equipment_selection, evaluate_equipment_build_for, summarize_entries,
};
use super::*;

/// The Actor of a Ninja Build: the single authoritative construction from a definition and the
/// user's profile. Gender and curated group membership come from the definition;
/// allies, enemies and a main-character flag are not invented for an individual build.
pub fn ninja_actor(definition: &NinjaDefinition, profile: &ProfileNinja) -> Actor {
    ninja_actor_with_id(
        definition,
        profile,
        format!("ninja-build:{}", definition.id).as_str().into(),
    )
}
/// The same construction under an identity chosen by the context (a Formation member).
pub(crate) fn ninja_actor_with_id(
    definition: &NinjaDefinition,
    profile: &ProfileNinja,
    actor_id: ActorId,
) -> Actor {
    Actor {
        actor_id,
        team: "player".into(),
        character_id: definition.id.clone(),
        role: definition.role,
        gender: definition.gender,
        combat_type: definition.combat_type,
        nature: profile.nature,
        character_group_ids: definition.character_group_ids.clone(),
        is_main_character: false,
        active: true,
        alive: true,
    }
}

/// Provenance of one Ninja contribution: the ability and the effect that produced it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NinjaProvenance {
    pub ninja_id: ContentId,
    pub ability: NinjaAbility,
    pub effect_id: EffectId,
}
/// Where a composed contribution comes from. Equipment and Accessory keep the builders' own
/// `BuildSource` unchanged.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "origin", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContributionSource {
    Ninja(NinjaProvenance),
    Equipment(BuildSource),
    Accessory(BuildSource),
}
#[derive(Debug, Clone, Serialize)]
pub struct ComposedContribution {
    pub source: ContributionSource,
    pub entry: LedgerEntry,
    /// The effect also aims at recipients other than this Ninja; only this Ninja's part is here.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shared_scope: bool,
}
/// An effect that was not (or not entirely) applied statically, with every reason the engine
/// gave. Reasons are the engine's own codes; `FORMATION_CONTEXT_REQUIRED` says that the effect
/// needs allies, enemies or a formation that a single-Ninja build does not have.
#[derive(Debug, Clone, Serialize)]
pub struct ComposedConditional {
    pub source: ContributionSource,
    pub effect: Effect,
    pub reasons: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaImmunity {
    pub provenance: NinjaProvenance,
    pub mechanic_id: String,
    pub value: Option<f64>,
    /// The actor that receives it (the Ninja itself in a single-Ninja build).
    pub recipient: ActorId,
}

/// The Ninja on its own: resolved for the selected awakening and evaluated statically.
#[derive(Debug, Clone, Serialize)]
pub struct NinjaEvaluation {
    pub resolved: ResolvedNinja,
    pub evaluation: EvaluationResult,
    pub ledger: Vec<ComposedContribution>,
    pub conditional: Vec<ComposedConditional>,
    pub immunities: Vec<NinjaImmunity>,
    /// Resolved talent effects that select targets by Nature. Nature changes the result only
    /// through them; with none, the chosen Nature has no effect on this Ninja.
    pub nature_selector_effects: usize,
}

/// Every effect the Ninja can carry, with where it comes from, in resolution order: the resolved
/// talent (Base and awakening groups), then the Normal Attack and the Skills.
pub(crate) fn indexed_effects(resolved: &ResolvedNinja) -> Vec<(&Effect, NinjaAbility)> {
    let mut all: Vec<(&Effect, NinjaAbility)> = resolved
        .effects
        .iter()
        .zip(resolved.effect_origins.iter().cloned())
        .collect();
    for skill in resolved.normal_attack.iter() {
        all.extend(skill.effects.iter().map(|e| {
            (
                e,
                NinjaAbility::NormalAttack {
                    skill_id: skill.id.clone(),
                },
            )
        }));
    }
    for skill in &resolved.skills {
        all.extend(skill.effects.iter().map(|e| {
            (
                e,
                NinjaAbility::Skill {
                    skill_id: skill.id.clone(),
                },
            )
        }));
    }
    all
}

/// Resolves the selected awakening and evaluates the Ninja alone with `evaluate_static`. A
/// contribution's provenance is found through its effect id, which must identify one effect of
/// the Ninja (the first one wins, and a duplicate id is reported as a warning).
pub fn evaluate_ninja(
    definition: &NinjaDefinition,
    profile: &ProfileNinja,
    stats: &StatCatalogue,
) -> Result<NinjaEvaluation> {
    let actor = ninja_actor(definition, profile);
    let opponents = profile
        .opponent
        .map(|o| (actor.actor_id.clone(), o))
        .into_iter()
        .collect();
    evaluate_ninja_as(
        definition,
        profile,
        &actor,
        std::slice::from_ref(&actor),
        stats,
        false,
        &opponents,
    )
}
/// The Ninja evaluated as `actor` among `actors`. A single-Ninja build passes itself alone; a
/// Formation passes every member (`formation`), so that the Ninja's static effects reach the
/// allies its selectors choose. The ledger holds the contributions to every recipient.
pub(crate) fn evaluate_ninja_as(
    definition: &NinjaDefinition,
    profile: &ProfileNinja,
    actor: &Actor,
    actors: &[Actor],
    stats: &StatCatalogue,
    formation: bool,
    opponents: &BTreeMap<ActorId, OpponentScope>,
) -> Result<NinjaEvaluation> {
    if definition.id != profile.character_id {
        return Err(invalid("Profile does not refer to this Ninja definition"));
    }
    let resolved = resolve_ninja(definition, &profile.awakening_stage)?;
    let mut evaluation = evaluate_static_with(
        &EvaluationContext {
            actors,
            ninjas: &[NinjaSource {
                definition,
                actor_id: &actor.actor_id,
                stage: &profile.awakening_stage,
            }],
            equipment: &[],
            accessories: &[],
            stats,
        },
        TargetPolicy { formation },
    )?;
    crate::defensive::apply_opponent_context(&mut evaluation, opponents);
    for records in [
        &mut evaluation.inactive_effects,
        &mut evaluation.unresolved_effects,
    ] {
        if formation {
            relabel_enemy_context(records);
        } else {
            relabel_formation_context(records);
        }
    }

    let index = indexed_effects(&resolved);
    let mut seen = BTreeSet::new();
    for (effect, _) in &index {
        if !seen.insert(&effect.id) {
            evaluation.warnings.push(format!(
                "Duplicate effect id {} in {}",
                effect.id, definition.id
            ));
        }
    }
    let find = |id: &EffectId| index.iter().find(|(e, _)| &e.id == id);
    let provenance = |id: &EffectId| -> Result<NinjaProvenance> {
        let (_, ability) = find(id)
            .ok_or_else(|| invalid(format!("Ninja contribution of unknown effect {id}")))?;
        Ok(NinjaProvenance {
            ninja_id: definition.id.clone(),
            ability: ability.clone(),
            effect_id: id.clone(),
        })
    };

    let ledger = evaluation
        .ledger
        .iter()
        .map(|entry| {
            let id = entry
                .source_effect_id
                .as_ref()
                .ok_or_else(|| invalid("Ninja contribution without an effect"))?;
            let provenance = provenance(id)?;
            let shared_scope =
                find(id).is_some_and(|(effect, _)| effect.target.side != Side::Self_);
            Ok(ComposedContribution {
                source: ContributionSource::Ninja(provenance),
                entry: entry.clone(),
                shared_scope,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    // One entry per effect with all its reasons, inactive effects first, in engine order.
    let mut conditional: Vec<ComposedConditional> = vec![];
    for record in evaluation
        .inactive_effects
        .iter()
        .chain(&evaluation.unresolved_effects)
    {
        let source = ContributionSource::Ninja(provenance(&record.effect.id)?);
        match conditional.iter_mut().find(|c| match &c.source {
            ContributionSource::Ninja(p) => p.effect_id == record.effect.id,
            _ => false,
        }) {
            Some(existing) => {
                if !existing.reasons.contains(&record.reason) {
                    existing.reasons.push(record.reason.clone());
                }
            }
            None => conditional.push(ComposedConditional {
                source,
                effect: record.effect.clone(),
                reasons: vec![record.reason.clone()],
            }),
        }
    }
    let immunities = evaluation
        .immunities
        .iter()
        .map(|i| {
            Ok(NinjaImmunity {
                provenance: provenance(&i.source_effect_id)?,
                mechanic_id: i.mechanic_id.clone(),
                value: i.value,
                recipient: i.actor_id.clone(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let nature_selector_effects = resolved
        .effects
        .iter()
        .filter(|e| !e.target.natures.is_empty())
        .count();
    Ok(NinjaEvaluation {
        resolved,
        evaluation,
        ledger,
        conditional,
        immunities,
        nature_selector_effects,
    })
}

/// A weapon the Ninja cannot use. The selection is kept exactly as chosen; this is only reported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WeaponMismatch {
    pub set_id: ContentId,
    pub piece_id: PieceId,
    pub stage: Stage,
    pub weapon_kind: WeaponKind,
    pub combat_type: CombatType,
}
/// Problems that only exist because a Ninja is present. Stale catalogue references in a loadout
/// are found earlier, by `check_*_selection`, before a loadout is handed to the evaluator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BuildIssue {
    AwakeningUnavailable { stage: Stage },
    IncompatibleWeapon(WeaponMismatch),
}

/// What the one weapon rule says about the weapon of a loadout for a combat type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeaponCheck {
    /// Compatible, or no weapon equipped.
    Compatible,
    Incompatible(WeaponMismatch),
    /// The Ninja has no recorded combat type, so nothing can be said.
    Unresolved,
}
/// The weapon is judged by `weapon_compatibility` and never replaced. The weapon selection must
/// already be reproducible (`check_equipment_selection`), which callers ensure first.
pub fn check_weapon(
    combat_type: Option<CombatType>,
    equipment: &ManualEquipmentLoadout,
    sets: &[&EquipmentSetDefinition],
) -> Result<WeaponCheck> {
    let Some(weapon) = equipment.weapon.as_ref() else {
        return Ok(WeaponCheck::Compatible);
    };
    let (_, piece) = check_equipment_selection(EquipmentSlot::Weapon, weapon, sets)
        .map_err(|_| invalid("Weapon selection cannot be reproduced"))?;
    let Some(kind) = piece.weapon_kind else {
        return Ok(WeaponCheck::Compatible);
    };
    Ok(
        match (weapon_compatibility(combat_type, kind), combat_type) {
            (WeaponCompatibility::Incompatible, Some(combat_type)) => {
                WeaponCheck::Incompatible(WeaponMismatch {
                    set_id: weapon.set_id.clone(),
                    piece_id: weapon.piece_id.clone(),
                    stage: weapon.stage.clone(),
                    weapon_kind: kind,
                    combat_type,
                })
            }
            (WeaponCompatibility::Unknown, _) => WeaponCheck::Unresolved,
            _ => WeaponCheck::Compatible,
        },
    )
}

pub struct NinjaBuildInput<'a> {
    pub ninja: &'a NinjaDefinition,
    pub profile: &'a ProfileNinja,
    /// `None` when the loadout cannot be reproduced against the catalogue (the caller has already
    /// reported why); it is then left out of the evaluation, never coerced.
    pub equipment: Option<&'a ManualEquipmentLoadout>,
    pub accessories: Option<&'a ManualAccessoryLoadout>,
    pub equipment_sets: &'a [&'a EquipmentSetDefinition],
    pub accessory_sets: &'a [&'a AccessorySetDefinition],
    pub stats: &'a StatCatalogue,
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaBuildResult {
    pub actor: Actor,
    /// Absent only when the selected awakening stage is not available for the Ninja.
    pub ninja: Option<NinjaEvaluation>,
    pub equipment: Option<EquipmentBuildResult>,
    pub accessories: Option<AccessoryBuildResult>,
    pub issues: Vec<BuildIssue>,
    /// Ninja, then Equipment, then Accessory contributions, each with its own provenance.
    pub ledger: Vec<ComposedContribution>,
    /// The Static Summary rule over the composed ledger; `ledger_indices` index `ledger`.
    pub summary: Vec<BuildSummary>,
    pub conditional: Vec<ComposedConditional>,
    pub immunities: Vec<NinjaImmunity>,
    /// Totals, unresolved final stats and caps of the composed ledger. Final stats stay
    /// unresolved (`value: None`): no formula is applied.
    pub evaluation: EvaluationResult,
}

pub(crate) fn from_builder(
    origin: fn(BuildSource) -> ContributionSource,
) -> impl Fn(&BuildContribution) -> ComposedContribution {
    move |c| ComposedContribution {
        source: origin(c.source.clone()),
        entry: c.entry.clone(),
        shared_scope: c.shared_scope,
    }
}
pub(crate) fn from_granted(
    origin: fn(BuildSource) -> ContributionSource,
) -> impl Fn(&GrantedEffect) -> ComposedConditional {
    move |g| ComposedConditional {
        source: origin(g.source.clone()),
        effect: g.effect.clone(),
        reasons: g.reason.split(", ").map(str::to_owned).collect(),
    }
}

pub fn evaluate_ninja_build(input: &NinjaBuildInput<'_>) -> Result<NinjaBuildResult> {
    let actor = ninja_actor(input.ninja, input.profile);
    let mut issues = vec![];
    let mut warnings = vec![];

    let ninja =
        match available_awakening_stages(input.ninja)?.contains(&input.profile.awakening_stage) {
            true => Some(evaluate_ninja(input.ninja, input.profile, input.stats)?),
            false => {
                issues.push(BuildIssue::AwakeningUnavailable {
                    stage: input.profile.awakening_stage.clone(),
                });
                None
            }
        };
    let equipment = input
        .equipment
        .map(|loadout| {
            evaluate_equipment_build_for(loadout, input.equipment_sets, input.stats, Some(&actor))
        })
        .transpose()?;
    let accessories = input
        .accessories
        .map(|loadout| {
            evaluate_accessory_build_for(loadout, input.accessory_sets, input.stats, Some(&actor))
        })
        .transpose()?;

    // The weapon is checked with the one compatibility rule; it is reported, never replaced.
    if let Some(equipment) = input.equipment {
        match check_weapon(actor.combat_type, equipment, input.equipment_sets)? {
            WeaponCheck::Incompatible(mismatch) => {
                issues.push(BuildIssue::IncompatibleWeapon(mismatch))
            }
            WeaponCheck::Unresolved => {
                warnings.push("Weapon compatibility unresolved: combat type unknown".into())
            }
            WeaponCheck::Compatible => {}
        }
    }

    let mut ledger: Vec<ComposedContribution> = vec![];
    let mut conditional: Vec<ComposedConditional> = vec![];
    let mut immunities = vec![];
    let mut merged_warnings = warnings;
    if let Some(n) = &ninja {
        ledger.extend(n.ledger.iter().cloned());
        conditional.extend(n.conditional.iter().cloned());
        immunities.extend(n.immunities.iter().cloned());
        merged_warnings.extend(n.evaluation.warnings.iter().cloned());
    }
    if let Some(e) = &equipment {
        ledger.extend(
            e.ledger
                .iter()
                .map(from_builder(ContributionSource::Equipment)),
        );
        conditional.extend(
            e.conditional_effects
                .iter()
                .map(from_granted(ContributionSource::Equipment)),
        );
        merged_warnings.extend(e.evaluation.warnings.iter().cloned());
    }
    if let Some(a) = &accessories {
        ledger.extend(
            a.ledger
                .iter()
                .map(from_builder(ContributionSource::Accessory)),
        );
        conditional.extend(
            a.conditional_effects
                .iter()
                .map(from_granted(ContributionSource::Accessory)),
        );
        merged_warnings.extend(a.evaluation.warnings.iter().cloned());
    }

    let mut evaluation = EvaluationResult::default();
    for c in &ledger {
        evaluation.contribute(c.entry.clone());
    }
    evaluation.immunities = ninja
        .iter()
        .flat_map(|n| n.evaluation.immunities.iter().cloned())
        .collect();
    evaluation.defensive_equivalences = ninja
        .iter()
        .flat_map(|n| n.evaluation.defensive_equivalences.iter().cloned())
        .collect();
    evaluation.warnings = merged_warnings;
    finish(&mut evaluation, input.stats)?;
    let summary = summarize_entries(ledger.iter().map(|c| &c.entry));
    Ok(NinjaBuildResult {
        actor,
        ninja,
        equipment,
        accessories,
        issues,
        ledger,
        summary,
        conditional,
        immunities,
        evaluation,
    })
}
