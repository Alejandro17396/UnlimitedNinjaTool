//! Extraction: one entity at one stage -> its `SignalAtom`s and the text it does not evaluate.
//! Stage resolution is never re-implemented: Ninjas go through `resolve_ninja` (ADD / REPLACE /
//! REMOVE, stages never summed), Equipment through `choose_bonus` (2/4/6 cumulative), Accessories
//! through `select_pair_bonus` / `select_full_bonus`. Availability reuses `static_blocker`, and the
//! carrier lens of a Ninja reuses `target_candidates`.
use super::classify::*;
use super::model::*;
use crate::accessory_build::{accessory_progression, select_full_bonus, select_pair_bonus};
use crate::equipment_build::{EQUIPMENT_THRESHOLDS, available_stages};
use crate::ninja_build::ninja_actor;
use crate::*;

/// The stages a Ninja can be evaluated at (`BASE`, then each talent awakening).
pub fn ninja_stages(definition: &NinjaDefinition) -> Result<Vec<Stage>> {
    available_awakening_stages(definition)
}
pub fn equipment_stages(definition: &EquipmentSetDefinition) -> Result<Vec<Stage>> {
    available_stages(definition)
}
pub fn accessory_stages(definition: &AccessorySetDefinition) -> Result<Vec<Stage>> {
    Ok(accessory_progression(definition)?.stages)
}

/// Who can be the carrier of a signal.
enum Carrier<'a> {
    /// The Ninja itself: decided by the engine's own selector rule for every Nature the build can
    /// assign (the Nature is a build choice).
    Ninja(&'a NinjaDefinition),
    /// An unknown wearer: only selectors that name the wearer (self, or allies including self).
    Wearer,
}
impl Carrier<'_> {
    fn reach(&self, target: &TargetSelector, scope: &ScopeKey) -> CarrierReach {
        match self {
            _ if target.side == Side::Enemy => CarrierReach::No,
            Self::Wearer if target.side != Side::Self_ && !target.include_self => CarrierReach::No,
            Self::Wearer if scope.qualifiers.is_empty() => CarrierReach::Always,
            Self::Wearer => CarrierReach::DependsOnWearer,
            Self::Ninja(definition) => {
                let natures: Vec<Nature> = Nature::ALL
                    .iter()
                    .copied()
                    .filter(|nature| {
                        let actor = ninja_actor(
                            definition,
                            &ProfileNinja {
                                character_id: definition.id.clone(),
                                nature: *nature,
                                awakening_stage: Stage::default(),
                                opponent: None,
                            },
                        );
                        !target_candidates(target, &actor, std::slice::from_ref(&actor)).is_empty()
                    })
                    .collect();
                if natures.is_empty() {
                    CarrierReach::No
                } else if natures.len() == Nature::ALL.len() {
                    CarrierReach::Always
                } else {
                    CarrierReach::Natures { natures }
                }
            }
        }
    }
}

/// The scope of a selector. Every field of `TargetSelector` is read, so a qualifier is never lost
/// (the destructuring fails to compile when a field is added).
pub fn scope_key(target: &TargetSelector) -> ScopeKey {
    let TargetSelector {
        genders,
        side,
        selection,
        include_self,
        roles,
        natures,
        combat_types,
        character_ids,
        character_group_ids,
        is_main_character,
        quantity,
        ranking_key,
        extra,
    } = target;
    let mut qualifiers = vec![];
    for (present, qualifier) in [
        (!roles.is_empty(), Qualifier::Role),
        (!natures.is_empty(), Qualifier::Nature),
        (!genders.is_empty(), Qualifier::Gender),
        (!combat_types.is_empty(), Qualifier::CombatType),
        (!character_ids.is_empty(), Qualifier::Character),
        (!character_group_ids.is_empty(), Qualifier::Group),
        (is_main_character.is_some(), Qualifier::MainCharacter),
        (!extra.is_empty(), Qualifier::Extension),
    ] {
        if present {
            qualifiers.push(qualifier);
        }
    }
    let selected = *selection != Selection::All || quantity.is_some() || ranking_key.is_some();
    let class = match side {
        Side::Self_ => ScopeClass::SelfOnly,
        Side::Ally if selected => ScopeClass::AllySelected,
        Side::Ally if !qualifiers.is_empty() => ScopeClass::TeamQualified,
        Side::Ally if *include_self => ScopeClass::Team,
        Side::Ally => ScopeClass::TeamExceptSelf,
        Side::Enemy if selected => ScopeClass::EnemySelected,
        Side::Enemy if !qualifiers.is_empty() => ScopeClass::EnemyQualified,
        Side::Enemy => ScopeClass::EnemyTeam,
    };
    ScopeKey { class, qualifiers }
}

fn availability(effect: &Effect, scope: &ScopeKey) -> Availability {
    let blocker = if effect.trigger != "ALWAYS" {
        None
    } else if let Some(reason) = static_blocker(effect) {
        Some(reason.to_string())
    } else if effect.target.quantity.is_some() {
        // `apply_effect_with` keeps a limited quantity pending too (QUANTITY_SELECTION).
        Some("QUANTITY_SELECTION".to_string())
    } else {
        None
    };
    let level = if effect.trigger != "ALWAYS" {
        AvailabilityLevel::Event
    } else if blocker.is_some() {
        AvailabilityLevel::Conditional
    } else if !scope.qualifiers.is_empty() {
        AvailabilityLevel::Formation
    } else {
        AvailabilityLevel::Static
    };
    Availability {
        level,
        trigger: effect.trigger.clone(),
        blocker,
        chance: effect.chance,
        chance_scope: effect.chance_scope,
        lifetime: effect.lifetime.clone(),
        resolution_timing: effect.resolution_timing.clone(),
        conditions: effect.conditions.clone(),
        calculation_support: effect.calculation_support,
    }
}

fn payload_number(payload: &Extensions, keys: &[&str]) -> Option<f64> {
    keys.iter()
        .find_map(|k| payload.get(*k).and_then(|v| v.as_f64()))
}

struct Emitter<'a> {
    kind: EntityKind,
    entity: &'a ContentId,
    stage: &'a Stage,
    stats: &'a StatCatalogue,
    carrier: Carrier<'a>,
    atoms: Vec<SignalAtom>,
    choice_groups: Vec<CcChoiceGroup>,
}
impl Emitter<'_> {
    fn effect(&mut self, effect: &Effect, unit: &SignalUnit) {
        let scope = scope_key(&effect.target);
        let carrier = self.carrier.reach(&effect.target, &scope);
        let mut lenses = vec![];
        if carrier != CarrierReach::No {
            lenses.push(Lens::Carrier);
        }
        match effect.target.side {
            Side::Ally => lenses.push(Lens::Enabler),
            Side::Enemy => lenses.push(Lens::Suppressor),
            Side::Self_ => {}
        }
        let recipients = Recipients {
            selector: effect.target.clone(),
            scope: scope.clone(),
            lenses,
            carrier,
        };
        let availability = availability(effect, &scope);
        let enemy = effect.target.side == Side::Enemy;
        let support_none = (effect.calculation_support == CalculationSupport::None)
            .then(|| "CALCULATION_SUPPORT_NONE".to_string());
        for (index, action) in effect.actions.iter().enumerate() {
            let provenance = Provenance {
                effect_id: effect.id.clone(),
                action_index: index,
                source_text: effect.source_text.clone(),
                via_status: None,
            };
            let mut push = |signal: Signal,
                            (axis, direction): (Axis, Direction),
                            value: Option<f64>,
                            unscored: Option<String>,
                            provenance: Provenance| {
                self.atoms.push(SignalAtom {
                    entity_kind: self.kind,
                    entity_id: self.entity.clone(),
                    unit: unit.clone(),
                    stage: self.stage.clone(),
                    signal,
                    family: axis.family(),
                    axis,
                    role: axis.role(),
                    direction,
                    value,
                    magnitude: value.map(f64::abs),
                    recipients: recipients.clone(),
                    availability: availability.clone(),
                    channels: axis.channels(),
                    unscored_reason: unscored.or_else(|| support_none.clone()),
                    provenance,
                });
            };
            match action {
                EffectAction::ModifyStat {
                    stat_id,
                    operation,
                    value,
                    stacking_rule,
                    cap_policy,
                    extra,
                } => {
                    let signed = match operation {
                        Operation::ReducePercentPoints => -value,
                        _ => *value,
                    };
                    let unscored = if *operation == Operation::MultiplyCurrent {
                        Some("MULTIPLY_CURRENT")
                    } else if stacking_rule.as_deref().is_some_and(|s| s != "ADDITIVE") {
                        Some("UNSUPPORTED_STACKING")
                    } else if !crate::defensive::supported_stat_metadata(stat_id, extra) {
                        Some("UNSUPPORTED_STAT_METADATA")
                    } else if signed == 0.0 {
                        Some("ZERO_VALUE")
                    } else {
                        None
                    };
                    push(
                        Signal::Stat {
                            stat_id: canonical_stat_id(&stat_id.0).into(),
                            operation: *operation,
                            cap_policy: *cap_policy,
                            metadata: extra.clone(),
                        },
                        classify_stat(&stat_id.0, enemy, signed > 0.0),
                        Some(signed),
                        unscored.map(String::from),
                        provenance,
                    );
                }
                EffectAction::AddImmunity {
                    mechanic_id, value, ..
                } => push(
                    Signal::Immunity {
                        mechanic_id: mechanic_id.clone(),
                    },
                    (
                        classify_immunity(mechanic_id, self.stats),
                        Direction::Benefit,
                    ),
                    *value,
                    // A categorical immunity has no magnitude to compare.
                    Some("CATEGORICAL".into()),
                    provenance,
                ),
                EffectAction::ApplyStatus { payload } => {
                    let status = self.stats.status(&payload.status_id);
                    push(
                        Signal::Status {
                            status_id: payload.status_id.clone(),
                            duration_rounds: payload.duration_rounds,
                            magnitude: payload.magnitude,
                            removal_policy: payload
                                .removal_policy
                                .or_else(|| status.and_then(|s| s.removal_policy)),
                            control_function: status.and_then(|s| s.control_function),
                            cc_attempt: effect
                                .cc_attempt
                                .clone()
                                .or_else(|| {
                                    status
                                        .filter(|s| s.is_cc())
                                        .map(|_| CcAttempt::legacy_unknown())
                                })
                                .map(Box::new),
                            cc_choice_group: effect
                                .cc_attempt
                                .as_ref()
                                .and_then(|c| c.choice.as_ref())
                                .and_then(|c| {
                                    self.choice_groups.iter().find(|g| g.id == c.group_id)
                                })
                                .cloned(),
                        },
                        classify_status(status, enemy),
                        None,
                        None,
                        provenance.clone(),
                    );
                    // The stats a status carries, at the application's (or default) magnitude.
                    for mechanic in status.map(|s| s.mechanics.as_slice()).unwrap_or_default() {
                        let StatusMechanic::ModifyStat { stat_id, scale, .. } = mechanic else {
                            continue;
                        };
                        let Some(magnitude) = status.and_then(|s| s.magnitude(payload.magnitude))
                        else {
                            continue;
                        };
                        let signed = magnitude * scale;
                        push(
                            Signal::StatusStat {
                                status_id: payload.status_id.clone(),
                                stat_id: canonical_stat_id(&stat_id.0).into(),
                                scale: *scale,
                            },
                            classify_stat(&stat_id.0, enemy, signed > 0.0),
                            Some(signed),
                            (signed == 0.0).then(|| "ZERO_VALUE".to_string()),
                            Provenance {
                                via_status: Some(payload.status_id.clone()),
                                ..provenance.clone()
                            },
                        );
                    }
                }
                EffectAction::DealDamage { payload } => push(
                    Signal::Damage {
                        damage_type: payload.damage_type,
                        basis: payload.basis,
                    },
                    (
                        match payload.damage_type {
                            DamageType::Normal => Axis::DirectHit,
                            DamageType::Pierce => Axis::PierceHit,
                        },
                        Direction::Benefit,
                    ),
                    Some(payload.coefficient),
                    None,
                    provenance,
                ),
                EffectAction::Heal { payload } => push(
                    Signal::Heal,
                    (Axis::Heal, Direction::Benefit),
                    payload_number(payload, &["rate", "coefficient"]),
                    None,
                    provenance,
                ),
                EffectAction::CleanseDebuffs { .. } => push(
                    Signal::Cleanse,
                    (
                        if enemy {
                            Axis::Unclassified
                        } else {
                            Axis::Cleanse
                        },
                        Direction::Benefit,
                    ),
                    None,
                    None,
                    provenance,
                ),
                EffectAction::DispelBuffs { .. } => push(
                    Signal::Dispel,
                    (
                        if enemy {
                            Axis::Dispel
                        } else {
                            Axis::Unclassified
                        },
                        Direction::Benefit,
                    ),
                    None,
                    None,
                    provenance,
                ),
                EffectAction::RestoreFury { payload } => push(
                    Signal::RestoreFury,
                    (
                        if enemy {
                            Axis::Unclassified
                        } else {
                            Axis::Fury
                        },
                        Direction::Benefit,
                    ),
                    payload_number(payload, &["value"]),
                    None,
                    provenance,
                ),
                EffectAction::LoseHp { payload } => push(
                    Signal::LoseHp,
                    (Axis::Cost, Direction::Penalty),
                    payload_number(payload, &["value", "rate", "percent"]),
                    None,
                    provenance,
                ),
            }
        }
    }
}

fn normalized_text(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
/// Lines of a talent/awakening text that no effect names as its `source_text`. The first line is
/// skipped when it is the ability's name or an awakening header. When the effects name no line at
/// all, coverage cannot be checked and a single `CoverageUnverified` record is returned instead.
fn text_coverage(
    text: &str,
    name: Option<&str>,
    effects: &[&Effect],
    location: &str,
) -> Vec<NotEvaluated> {
    let mut lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if let Some(first) = lines.first() {
        let line = normalized_text(first);
        let header = line.starts_with("talent awakening") || line.starts_with("skill awakening");
        let named = name.is_some_and(|n| !n.trim().is_empty() && line == normalized_text(n));
        // A title: no number, no percentage, no closing period.
        let title = !line.chars().any(|c| c.is_ascii_digit()) && !line.ends_with('.');
        if header || named || title {
            lines.remove(0);
        }
    }
    let sources: Vec<String> = effects
        .iter()
        .filter_map(|e| e.source_text.as_deref())
        .map(normalized_text)
        .filter(|s| !s.is_empty())
        .collect();
    let covers = |line: &str| {
        let line = normalized_text(line);
        sources
            .iter()
            .any(|s| line == *s || line.contains(s.as_str()) || s.contains(line.as_str()))
    };
    let record = |reason, text: &str| NotEvaluated {
        availability: AvailabilityLevel::TextOnly,
        reason,
        location: location.to_string(),
        text: text.to_string(),
    };
    if !effects.is_empty() && !lines.iter().any(|l| covers(l)) {
        return vec![record(NotEvaluatedReason::CoverageUnverified, text)];
    }
    lines
        .into_iter()
        .filter(|l| !covers(l))
        .map(|l| record(NotEvaluatedReason::UncoveredSourceText, l))
        .collect()
}
fn ninja_text_only(
    definition: &NinjaDefinition,
    stage: &Stage,
    resolved: &ResolvedNinja,
) -> Result<Vec<NotEvaluated>> {
    let mut out = vec![];
    let talent: Vec<&Effect> = definition.talent.effects.iter().collect();
    if let Some(text) = &definition.talent.original_text {
        out.extend(text_coverage(
            &text.text,
            Some(&definition.talent.name),
            &talent,
            "TALENT",
        ));
    }
    let limit = awakening_rank(stage)?;
    let in_force: Vec<&Awakening> = definition
        .talent_awakenings
        .iter()
        .filter(|a| awakening_rank(&a.stage).is_ok_and(|r| r <= limit))
        .collect();
    for awakening in &in_force {
        let rank = awakening_rank(&awakening.stage)?;
        let groups: Vec<&GroupId> = awakening
            .operations
            .iter()
            .filter_map(|op| match op {
                AwakeningOperation::AddEffectGroup { group_id, .. }
                | AwakeningOperation::ReplaceEffectGroup { group_id, .. } => Some(group_id),
                _ => None,
            })
            .collect();
        // The text of an awakening whose every group a later awakening (up to `stage`) replaced or
        // removed describes nothing in force.
        let superseded = |group: &GroupId| {
            in_force.iter().any(|later| {
                awakening_rank(&later.stage).is_ok_and(|r| r > rank)
                    && later.operations.iter().any(|op| match op {
                        AwakeningOperation::ReplaceEffectGroup { group_id, .. }
                        | AwakeningOperation::RemoveEffectGroup { group_id } => group_id == group,
                        _ => false,
                    })
            })
        };
        if !groups.is_empty() && groups.iter().all(|g| superseded(g)) {
            continue;
        }
        let effects: Vec<&Effect> = awakening
            .operations
            .iter()
            .flat_map(|op| match op {
                AwakeningOperation::AddEffectGroup { effects, .. }
                | AwakeningOperation::ReplaceEffectGroup { effects, .. } => effects.iter(),
                _ => [].iter(),
            })
            .collect();
        if let Some(text) = &awakening.original_text {
            let name = awakening.extra.get("name").and_then(|v| v.as_str());
            out.extend(text_coverage(
                &text.text,
                name,
                &effects,
                &awakening.stage.0,
            ));
        }
    }
    let abilities = definition
        .normal_attack
        .iter()
        .map(|a| (format!("NORMAL_ATTACK:{}", a.id), a.as_ref()))
        .chain(
            definition
                .skills
                .iter()
                .map(|s| (format!("SKILL:{}", s.id), s)),
        );
    for (location, skill) in abilities {
        if skill.effects.is_empty() {
            out.push(NotEvaluated {
                availability: AvailabilityLevel::TextOnly,
                reason: NotEvaluatedReason::SkillTextOnly,
                location,
                text: skill
                    .original_text
                    .as_ref()
                    .map(|t| t.text.clone())
                    .unwrap_or_else(|| skill.name.clone()),
            });
        }
    }
    for patch in &resolved.pending_skill_patches {
        out.push(NotEvaluated {
            availability: AvailabilityLevel::TextOnly,
            reason: NotEvaluatedReason::PendingSkillAwakening,
            location: "SKILL_AWAKENING".into(),
            text: serde_json::to_string(patch).unwrap_or_default(),
        });
    }
    if let Some(notes) = definition
        .extra
        .get("editorial_notes")
        .and_then(|v| v.as_array())
    {
        for note in notes {
            out.push(NotEvaluated {
                availability: AvailabilityLevel::TextOnly,
                reason: NotEvaluatedReason::EditorialNote,
                location: "DEFINITION".into(),
                text: note
                    .get("note")
                    .and_then(|n| n.as_str())
                    .map(String::from)
                    .unwrap_or_else(|| note.to_string()),
            });
        }
    }
    Ok(out)
}

/// Every signal of a Ninja at `stage` (talent and awakening groups in force, normal attack and
/// skills as events) and the text it does not evaluate.
pub fn ninja_signals(
    definition: &NinjaDefinition,
    stage: &Stage,
    stats: &StatCatalogue,
) -> Result<EntitySignals> {
    let resolved = resolve_ninja(definition, stage)?;
    let mut emitter = Emitter {
        kind: EntityKind::Ninja,
        entity: &definition.id,
        stage,
        stats,
        carrier: Carrier::Ninja(definition),
        atoms: vec![],
        choice_groups: vec![],
    };
    for (effect, ability) in resolved.effects.iter().zip(&resolved.effect_origins) {
        emitter.effect(
            effect,
            &SignalUnit::Ninja {
                ability: ability.clone(),
            },
        );
    }
    if let Some(attack) = &resolved.normal_attack {
        emitter.choice_groups = attack.cc_choice_groups.clone();
        let unit = SignalUnit::Ninja {
            ability: NinjaAbility::NormalAttack {
                skill_id: attack.id.clone(),
            },
        };
        for effect in &attack.effects {
            emitter.effect(effect, &unit);
        }
    }
    for skill in &resolved.skills {
        emitter.choice_groups = skill.cc_choice_groups.clone();
        let unit = SignalUnit::Ninja {
            ability: NinjaAbility::Skill {
                skill_id: skill.id.clone(),
            },
        };
        for effect in &skill.effects {
            emitter.effect(effect, &unit);
        }
    }
    let atoms = emitter.atoms;
    Ok(EntitySignals {
        entity: EntityRef {
            kind: EntityKind::Ninja,
            id: definition.id.clone(),
            name: definition.name.clone(),
        },
        stage: stage.clone(),
        available_stages: ninja_stages(definition)?,
        atoms,
        not_evaluated: ninja_text_only(definition, stage, &resolved)?,
    })
}

fn bonus_text_only(
    location: String,
    notes: &[EditorialNote],
    effects: &[Effect],
    text: Option<&str>,
    out: &mut Vec<NotEvaluated>,
) {
    for note in notes {
        out.push(NotEvaluated {
            availability: AvailabilityLevel::TextOnly,
            reason: NotEvaluatedReason::EditorialNote,
            location: location.clone(),
            text: note.note.clone(),
        });
    }
    if effects.is_empty()
        && notes.is_empty()
        && let Some(text) = text.filter(|t| !t.trim().is_empty())
    {
        out.push(NotEvaluated {
            availability: AvailabilityLevel::TextOnly,
            reason: NotEvaluatedReason::UncoveredSourceText,
            location,
            text: text.to_string(),
        });
    }
}

/// Every signal of an Equipment set with all its pieces at `stage`: the bonuses active with 2, 4
/// and 6 pieces (cumulative units), chosen by the same rule as the builders.
pub fn equipment_signals(
    definition: &EquipmentSetDefinition,
    stage: &Stage,
    stats: &StatCatalogue,
) -> Result<EntitySignals> {
    let order = available_stages(definition)?;
    if !order.contains(stage) {
        return Err(invalid(format!(
            "Stage {} absent from {}",
            stage.0, definition.id
        )));
    }
    let mut emitter = Emitter {
        kind: EntityKind::Equipment,
        entity: &definition.id,
        stage,
        stats,
        carrier: Carrier::Wearer,
        atoms: vec![],
        choice_groups: vec![],
    };
    let mut not_evaluated = vec![];
    let bonuses = || {
        definition
            .set_bonuses
            .iter()
            .chain(definition.variants.iter().flat_map(|v| &v.set_bonuses))
    };
    for pieces in EQUIPMENT_THRESHOLDS {
        let stages = vec![stage.clone(); pieces];
        for bonus in choose_bonus(bonuses(), &stages, &order)? {
            let unit = SignalUnit::EquipmentSet {
                pieces,
                bonus_threshold: bonus.required_pieces,
                bonus_stage: bonus.stage.clone(),
            };
            for effect in &bonus.effects {
                emitter.effect(effect, &unit);
            }
            // Recorded once, in the unit where the bonus first becomes active.
            if bonus.required_pieces == pieces {
                bonus_text_only(
                    format!("SET_{}@{}", bonus.required_pieces, bonus.stage.0),
                    &bonus.editorial_notes,
                    &bonus.effects,
                    bonus.source_text.as_deref(),
                    &mut not_evaluated,
                );
            }
        }
    }
    Ok(EntitySignals {
        entity: EntityRef {
            kind: EntityKind::Equipment,
            id: definition.id.clone(),
            name: definition.name.clone(),
        },
        stage: stage.clone(),
        available_stages: order,
        atoms: emitter.atoms,
        not_evaluated,
    })
}

/// Every signal of an Accessory set with all its pieces at `stage`: each canonical pair bonus and
/// the 8-piece bonus, chosen by the same rule as the builders.
pub fn accessory_signals(
    definition: &AccessorySetDefinition,
    stage: &Stage,
    stats: &StatCatalogue,
) -> Result<EntitySignals> {
    let progression = accessory_progression(definition)?;
    if !progression.stages.contains(stage) {
        return Err(invalid(format!(
            "Stage {} absent from {}",
            stage.0, definition.id
        )));
    }
    let mut emitter = Emitter {
        kind: EntityKind::Accessory,
        entity: &definition.id,
        stage,
        stats,
        carrier: Carrier::Wearer,
        atoms: vec![],
        choice_groups: vec![],
    };
    let mut not_evaluated = vec![];
    for (family, slots) in ACCESSORY_PAIRS {
        let Some(bonus) = select_pair_bonus(definition, slots, &[stage.clone(), stage.clone()])?
        else {
            continue;
        };
        let unit = SignalUnit::AccessoryPair {
            family,
            slots,
            bonus_stage: bonus.stage.clone(),
        };
        for effect in &bonus.effects {
            emitter.effect(effect, &unit);
        }
        bonus_text_only(
            format!("{}@{}", unit.instance(), bonus.stage.0),
            &bonus.editorial_notes,
            &bonus.effects,
            bonus.source_text.as_deref(),
            &mut not_evaluated,
        );
    }
    if let Some(bonus) =
        select_full_bonus(definition, &vec![stage.clone(); ACCESSORY_FULL_SET_PIECES])?
    {
        let unit = SignalUnit::AccessoryFullSet {
            bonus_stage: bonus.stage.clone(),
        };
        for effect in &bonus.effects {
            emitter.effect(effect, &unit);
        }
        bonus_text_only(
            format!("FULL_SET@{}", bonus.stage.0),
            &bonus.editorial_notes,
            &bonus.effects,
            bonus.source_text.as_deref(),
            &mut not_evaluated,
        );
    }
    Ok(EntitySignals {
        entity: EntityRef {
            kind: EntityKind::Accessory,
            id: definition.id.clone(),
            name: definition.name.clone(),
        },
        stage: stage.clone(),
        available_stages: progression.stages,
        atoms: emitter.atoms,
        not_evaluated,
    })
}
