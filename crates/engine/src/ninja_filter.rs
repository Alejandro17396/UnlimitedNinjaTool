//! Static filtering of Ninjas (M7). It answers "which Ninjas have property X?" for information
//! that is fixed by the catalogue: the Ninja's own registered attributes and the static effects of
//! its talent, resolved for an awakening. Nothing here simulates anything: effects that need a
//! trigger, a turn, an attack, a chance, a state or a ranking are not counted, exactly as
//! `evaluate_static` does not count them (`static_blocker` is the one shared rule).
//!
//! Unlike Equipment and Accessories, a Ninja's static effect has a *target*: itself, all its
//! allies (optionally only allies of some Nature) or all enemies. A criterion therefore names the
//! target, and contributions to different targets are never added together. A target that the
//! catalogue can express but this filter cannot (a Role, a specific Ninja, a ranking, a quantity)
//! never matches a broader target: it is counted in `unexpressed_effects` instead.
//!
//! Each Ninja is evaluated on its own and nothing here combines Ninjas: it is not an optimizer.
use super::equipment_build::summarize_entries;
use super::semantic_filter::{
    Comparator, ContributionKind, Kinds, MatchMode, aggregable, counts_toward, resolve_kind,
};
use super::*;
use serde::Deserialize;

/// Who receives an effect, reduced to what the static Ninja effects of the catalogue use.
/// `nature` only qualifies allies: "allies of this Nature".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetScope {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<Gender>,
    pub side: Side,
    #[serde(default)]
    pub nature: Option<Nature>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponent: Option<OpponentScope>,
}
impl TargetScope {
    pub const SELF: Self = Self {
        gender: None,
        side: Side::Self_,
        nature: None,
        opponent: None,
    };
    pub const ALLIES: Self = Self {
        gender: None,
        side: Side::Ally,
        nature: None,
        opponent: None,
    };
    pub const ENEMIES: Self = Self {
        gender: None,
        side: Side::Enemy,
        nature: None,
        opponent: None,
    };
    pub fn allies_of(nature: Nature) -> Self {
        Self {
            gender: None,
            side: Side::Ally,
            nature: Some(nature),
            opponent: None,
        }
    }
    /// Stable identifier (`SELF`, `ALLY`, `ALLY:FIRE`, `ENEMY`), also the sort key.
    pub fn id(&self) -> String {
        let side = match self.side {
            Side::Self_ => "SELF",
            Side::Ally => "ALLY",
            Side::Enemy => "ENEMY",
        };
        let id = match self.nature {
            Some(nature) => format!("{side}:{}", nature_text(nature)),
            None => side.to_string(),
        };
        let id = match self.gender {
            Some(gender) => format!("{id}:{gender:?}").to_uppercase(),
            None => id,
        };
        match self.opponent {
            Some(o) => format!(
                "{id}:VS:{}:{}{}",
                o.role
                    .map(|r| format!("{r:?}").to_uppercase())
                    .unwrap_or("ANY".into()),
                o.nature.map(nature_text).unwrap_or("ANY".into()),
                o.gender
                    .map(|g| format!(":{g:?}").to_uppercase())
                    .unwrap_or_default()
            ),
            None => id,
        }
    }
    fn valid(&self) -> bool {
        (self.nature.is_none() || self.side == Side::Ally)
            && (self.opponent.is_none() || self.side != Side::Enemy)
    }
}
fn nature_text(nature: Nature) -> String {
    format!("{nature:?}").to_uppercase()
}

/// The scopes the target of a static effect reaches, or `None` when the target is one this filter
/// does not express (Role, Combat Type, a specific Ninja or group, the Main Character, a ranked or
/// limited selection, enemies or self restricted by Nature, "allies except self"). One effect can
/// reach several scopes: allies of Water, Fire and Earth are three.
pub fn static_target_scopes(target: &TargetSelector) -> Option<Vec<TargetScope>> {
    let plain = target.selection == Selection::All
        && target.quantity.is_none()
        && target.ranking_key.is_none()
        && target.roles.is_empty()
        && target.combat_types.is_empty()
        && target.character_ids.is_empty()
        && target.character_group_ids.is_empty()
        && target.is_main_character.is_none()
        && target.extra.is_empty();
    if !plain {
        return None;
    }
    let scopes = match target.side {
        Side::Self_ if target.natures.is_empty() => Some(vec![TargetScope::SELF]),
        Side::Enemy if target.natures.is_empty() => Some(vec![TargetScope::ENEMIES]),
        Side::Ally if target.include_self => {
            if target.natures.is_empty() {
                Some(vec![TargetScope::ALLIES])
            } else {
                let mut natures = target.natures.clone();
                natures.sort();
                natures.dedup();
                Some(natures.into_iter().map(TargetScope::allies_of).collect())
            }
        }
        _ => None,
    }?;
    Some(
        scopes
            .into_iter()
            .flat_map(|scope| {
                if target.genders.is_empty() {
                    vec![scope]
                } else {
                    target
                        .genders
                        .iter()
                        .map(|g| TargetScope {
                            gender: Some(*g),
                            ..scope
                        })
                        .collect()
                }
            })
            .collect(),
    )
}

/// Whether the effect is one of the plain static effects of a Ninja: it always applies while its
/// source is active and needs no scenario. Whether its target can be expressed is separate.
pub fn is_static(effect: &Effect) -> bool {
    effect.trigger == "ALWAYS" && static_blocker(effect).is_none()
}

/// Where a static contribution of a Ninja comes from.
#[derive(Debug, Clone, Serialize)]
pub struct EffectPart {
    pub effect_id: EffectId,
    pub ability: NinjaAbility,
    pub value: f64,
}
struct Group {
    scope: TargetScope,
    stat: StatId,
    kind: ContributionKind,
    value: f64,
    parts: Vec<EffectPart>,
}
/// The static contributions of one Ninja at one awakening, grouped by target, stat and
/// contribution type (the Static Summary rule), plus how many static effects were left out
/// because their target is not expressible.
struct StaticProfile {
    groups: Vec<Group>,
    unexpressed_effects: usize,
}
fn static_profile(definition: &NinjaDefinition, stage: &Stage) -> Result<StaticProfile> {
    let resolved = resolve_ninja(definition, stage)?;
    let mut by_scope: BTreeMap<String, (TargetScope, Vec<LedgerEntry>, Vec<EffectPart>)> =
        BTreeMap::new();
    let mut unexpressed_effects = 0;
    // Only the talent (Base and awakening groups) is static; the Normal Attack and the Skills
    // fire on events.
    for (effect, ability) in resolved.effects.iter().zip(&resolved.effect_origins) {
        if !is_static(effect) {
            continue;
        }
        // A literal enemy reduction is also a defensive capability. Its opponent
        // qualification belongs to the coverage, never to the allied recipient.
        for action in &effect.actions {
            let Some(value) = crate::defensive::control_rate_reduction(effect, action) else {
                continue;
            };
            let t = &effect.target;
            let roles: Vec<_> = if t.roles.is_empty() {
                vec![None]
            } else {
                t.roles.iter().copied().map(Some).collect()
            };
            let natures: Vec<_> = if t.natures.is_empty() {
                vec![None]
            } else {
                t.natures.iter().copied().map(Some).collect()
            };
            for role in &roles {
                for nature in &natures {
                    let genders: Vec<_> = if t.genders.is_empty() {
                        vec![None]
                    } else {
                        t.genders.iter().copied().map(Some).collect()
                    };
                    for gender in genders {
                        let opponent = OpponentScope {
                            gender,
                            role: *role,
                            nature: *nature,
                        };
                        if !crate::defensive::opponent_is_covered(t, Some(opponent)) {
                            continue;
                        }
                        for mut scope in [TargetScope::SELF, TargetScope::ALLIES] {
                            if role.is_some() || nature.is_some() || gender.is_some() {
                                scope.opponent = Some(opponent);
                            }
                            let slot = by_scope
                                .entry(scope.id())
                                .or_insert_with(|| (scope, vec![], vec![]));
                            slot.1.push(LedgerEntry {
                                source_id: definition.id.clone(),
                                source_actor_id: format!("ninja-filter:{}", definition.id)
                                    .as_str()
                                    .into(),
                                source_effect_id: Some(effect.id.clone()),
                                source_piece_id: None,
                                actor_id: scope.id().as_str().into(),
                                stat_id: "stat:control_resistance".into(),
                                operation: Operation::AddPercentPoints,
                                value,
                                stacking_rule: Some("ADDITIVE".into()),
                                cap_policy: None,
                            });
                            slot.2.push(EffectPart {
                                effect_id: effect.id.clone(),
                                ability: ability.clone(),
                                value,
                            });
                        }
                    }
                }
            }
        }
        let stat_actions: Vec<_> = effect
            .actions
            .iter()
            .filter_map(|a| match a {
                EffectAction::ModifyStat {
                    stat_id,
                    operation,
                    value,
                    stacking_rule,
                    cap_policy,
                    extra,
                } if crate::defensive::supported_stat_metadata(stat_id, extra) => {
                    Some((stat_id, *operation, *value, stacking_rule, *cap_policy))
                }
                _ => None,
            })
            .collect();
        if stat_actions.is_empty() {
            continue;
        }
        let Some(scopes) = static_target_scopes(&effect.target) else {
            unexpressed_effects += 1;
            continue;
        };
        for scope in scopes {
            let slot = by_scope
                .entry(scope.id())
                .or_insert_with(|| (scope, vec![], vec![]));
            for (stat_id, operation, value, stacking_rule, cap_policy) in &stat_actions {
                slot.1.push(LedgerEntry {
                    source_id: definition.id.clone(),
                    source_actor_id: format!("ninja-filter:{}", definition.id).as_str().into(),
                    source_effect_id: Some(effect.id.clone()),
                    source_piece_id: None,
                    actor_id: scope.id().as_str().into(),
                    stat_id: canonical_stat_id(&stat_id.0).into(),
                    operation: *operation,
                    value: *value,
                    stacking_rule: (*stacking_rule).clone(),
                    cap_policy: *cap_policy,
                });
                slot.2.push(EffectPart {
                    effect_id: effect.id.clone(),
                    ability: ability.clone(),
                    value: *value,
                });
            }
        }
    }
    let mut groups = vec![];
    for (scope, entries, parts) in by_scope.into_values() {
        // Multipliers and unknown stacking are never summed, so they are not queryable.
        let queryable: Vec<usize> = (0..entries.len())
            .filter(|i| aggregable(&entries[*i]))
            .collect();
        let summaries = summarize_entries(queryable.iter().map(|i| &entries[*i]));
        for summary in summaries {
            groups.push(Group {
                scope,
                stat: summary.stat_id.clone(),
                kind: ContributionKind {
                    operation: summary.operation,
                    stacking_rule: summary.stacking_rule.clone(),
                    cap_policy: summary.cap_policy,
                },
                value: summary.value,
                parts: summary
                    .ledger_indices
                    .iter()
                    .map(|i| {
                        let part = &parts[queryable[*i]];
                        EffectPart {
                            effect_id: part.effect_id.clone(),
                            ability: part.ability.clone(),
                            value: part.value,
                        }
                    })
                    .collect(),
            });
        }
    }
    Ok(StaticProfile {
        groups,
        unexpressed_effects,
    })
}

/// What the Advanced Filters of the Ninja selector can offer, read from the catalogue.
#[derive(Debug, Clone)]
pub struct NinjaFilterCatalogue {
    /// Stats and contribution types that at least one Ninja contributes statically.
    pub kinds: Kinds,
    /// Every target that at least one static effect reaches, with the stats it receives.
    pub targets: Vec<(TargetScope, BTreeSet<StatId>)>,
    /// Every awakening stage of at least one Ninja, in awakening order (`BASE` first).
    pub stages: Vec<Stage>,
}
pub fn ninja_filter_catalogue(definitions: &[&NinjaDefinition]) -> NinjaFilterCatalogue {
    let mut kinds = Kinds::new();
    let mut targets: BTreeMap<String, (TargetScope, BTreeSet<StatId>)> = BTreeMap::new();
    let mut stages = BTreeSet::new();
    for definition in definitions {
        // A Ninja whose awakening labels the engine does not know offers nothing here; it is
        // listed and reported elsewhere when it is selected.
        let Ok(available) = available_awakening_stages(definition) else {
            continue;
        };
        for stage in available {
            let Ok(profile) = static_profile(definition, &stage) else {
                continue;
            };
            stages.insert((awakening_rank(&stage).unwrap_or(u32::MAX), stage));
            for group in profile.groups {
                kinds
                    .entry(group.stat.clone())
                    .or_default()
                    .insert(group.kind);
                targets
                    .entry(group.scope.id())
                    .or_insert_with(|| (group.scope, BTreeSet::new()))
                    .1
                    .insert(group.stat);
            }
        }
    }
    NinjaFilterCatalogue {
        kinds,
        targets: targets.into_values().collect(),
        stages: stages.into_iter().map(|(_, stage)| stage).collect(),
    }
}

/// Which side of an attribute a criterion reads: the registered value or its Growth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AttributeMeasure {
    Value,
    Growth,
}
/// A registered attribute of the Ninja itself (Force, Chakra, Agility, Power). Registered values
/// are not final stats and are compared as recorded.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttributeCriterion {
    pub attribute: AttributeFamily,
    pub measure: AttributeMeasure,
    pub comparator: Comparator,
    pub value: f64,
}
/// A static effect: `target | stat | comparator | value` on the summed compatible contributions
/// that reach that target. `kind` is required only when the stat has several contribution types.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectCriterion {
    pub target: TargetScope,
    pub stat_id: StatId,
    #[serde(default)]
    pub kind: Option<String>,
    pub comparator: Comparator,
    pub value: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NinjaSemanticQuery {
    /// Categorical own immunities; never converted to a numeric CC requirement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub immunities: Vec<String>,
    /// Exact awakening stage the effects are resolved at; absent means every stage of each Ninja,
    /// each evaluated on its own. Only effect criteria depend on it.
    #[serde(default)]
    pub stage: Option<Stage>,
    pub match_mode: MatchMode,
    #[serde(default)]
    pub attributes: Vec<AttributeCriterion>,
    #[serde(default)]
    pub effects: Vec<EffectCriterion>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttributeOutcome {
    pub criterion: AttributeCriterion,
    /// The recorded number; absent when the Ninja has no registered attributes (never matches).
    pub recorded: Option<f64>,
    pub matched: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct EffectOutcome {
    pub criterion: EffectCriterion,
    /// Resolved contribution type; absent when no Ninja contributes that stat statically.
    pub kind: Option<ContributionKind>,
    /// Sum of the compatible contributions to that target; absent when there is none.
    pub calculated: Option<f64>,
    pub matched: bool,
    pub parts: Vec<EffectPart>,
}
#[derive(Debug, Clone, Serialize)]
pub struct StageOutcome {
    pub stage: Stage,
    pub matched: bool,
    pub effects: Vec<EffectOutcome>,
    /// Static effects of this stage whose target this filter cannot express (never counted).
    pub unexpressed_effects: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaOutcome {
    pub ninja_id: ContentId,
    /// False when the Ninja's stages cannot be resolved; it then never matches an effect query.
    pub evaluable: bool,
    pub attributes: Vec<AttributeOutcome>,
    /// One per evaluated stage; empty when the query has no effect criteria.
    pub stages: Vec<StageOutcome>,
    pub matched: bool,
}
impl NinjaOutcome {
    pub fn matched_stages(&self) -> impl Iterator<Item = &StageOutcome> {
        self.stages.iter().filter(|s| s.matched)
    }
}

fn combine(mode: MatchMode, results: impl Iterator<Item = bool>) -> bool {
    let results: Vec<bool> = results.collect();
    match mode {
        MatchMode::All => results.iter().all(|m| *m),
        MatchMode::Any => results.iter().any(|m| *m),
    }
}
fn recorded(definition: &NinjaDefinition, criterion: &AttributeCriterion) -> Option<f64> {
    let attributes = definition.base_attributes.as_ref()?;
    let attribute = match criterion.attribute {
        AttributeFamily::Force => &attributes.force,
        AttributeFamily::Chakra => &attributes.chakra,
        AttributeFamily::Agility => &attributes.agility,
        AttributeFamily::Power => &attributes.power,
    };
    Some(match criterion.measure {
        AttributeMeasure::Value => attribute.value,
        AttributeMeasure::Growth => attribute.growth,
    })
}
fn validate(query: &NinjaSemanticQuery) -> Result<()> {
    if query.attributes.is_empty() && query.effects.is_empty() && query.immunities.is_empty() {
        return Err(invalid("A Ninja query needs at least one criterion"));
    }
    if query
        .immunities
        .iter()
        .any(|id| !id.starts_with("mechanic:") || id.len() <= "mechanic:".len())
    {
        return Err(invalid(
            "Categorical immunities require a mechanic identity",
        ));
    }
    if query.attributes.iter().any(|c| !c.value.is_finite())
        || query.effects.iter().any(|c| !c.value.is_finite())
    {
        return Err(invalid("Criterion values must be finite numbers"));
    }
    if query.effects.iter().any(|c| !c.target.valid()) {
        return Err(invalid("Only allies can be restricted to a Nature"));
    }
    if let Some(stage) = &query.stage {
        awakening_rank(stage)?;
    }
    Ok(())
}

/// Evaluates every Ninja on its own. Effects are resolved for the awakening (`resolve_ninja`), so
/// a replaced or removed group is never counted twice, and only static effects with an
/// expressible target take part.
pub fn semantic_filter_ninjas(
    query: &NinjaSemanticQuery,
    definitions: &[&NinjaDefinition],
    stats: &StatCatalogue,
) -> Result<Vec<NinjaOutcome>> {
    validate(query)?;
    let kinds = ninja_filter_catalogue(definitions).kinds;
    let criteria: Vec<(EffectCriterion, Option<ContributionKind>)> = query
        .effects
        .iter()
        .map(|c| {
            let probe = super::semantic_filter::Criterion {
                stat_id: c.stat_id.clone(),
                kind: c.kind.clone(),
                comparator: c.comparator,
                value: c.value,
            };
            Ok((c.clone(), resolve_kind(&kinds, &probe, stats)?))
        })
        .collect::<Result<_>>()?;
    let mut result = vec![];
    for definition in definitions {
        let attributes: Vec<AttributeOutcome> = query
            .attributes
            .iter()
            .map(|criterion| {
                let recorded = recorded(definition, criterion);
                AttributeOutcome {
                    criterion: criterion.clone(),
                    recorded,
                    matched: recorded
                        .is_some_and(|v| criterion.comparator.holds(v, criterion.value)),
                }
            })
            .collect();
        if criteria.is_empty() && query.immunities.is_empty() {
            let matched = combine(query.match_mode, attributes.iter().map(|a| a.matched));
            result.push(NinjaOutcome {
                ninja_id: definition.id.clone(),
                evaluable: true,
                attributes,
                stages: vec![],
                matched,
            });
            continue;
        }
        let Ok(available) = available_awakening_stages(definition) else {
            result.push(NinjaOutcome {
                ninja_id: definition.id.clone(),
                evaluable: false,
                attributes,
                stages: vec![],
                matched: false,
            });
            continue;
        };
        let mut stages = vec![];
        for stage in available {
            if query.stage.as_ref().is_some_and(|wanted| *wanted != stage) {
                continue;
            }
            let profile = static_profile(definition, &stage)?;
            let effects: Vec<EffectOutcome> = criteria
                .iter()
                .map(|(criterion, kind)| {
                    let stat = canonical_stat_id(&criterion.stat_id.0);
                    // Groups of the target whose stat counts toward the requirement are added
                    // (generic Attack also serves Physical / Strategy Attack); nothing is consumed.
                    let mut value = 0.0;
                    let mut parts: Vec<EffectPart> = vec![];
                    let mut any = false;
                    for g in profile.groups.iter().filter(|g| {
                        g.scope.side == criterion.target.side
                            && g.scope.nature == criterion.target.nature
                            && g.scope.gender == criterion.target.gender
                            && match (g.scope.opponent, criterion.target.opponent) {
                                (None, _) => true,
                                (Some(g), Some(w)) => {
                                    g.role.is_none_or(|r| Some(r) == w.role)
                                        && g.nature.is_none_or(|n| Some(n) == w.nature)
                                        && g.gender.is_none_or(|gender| Some(gender) == w.gender)
                                }
                                _ => false,
                            }
                            && counts_toward(
                                &g.stat,
                                &g.kind,
                                &StatId(stat.to_string()),
                                kind.as_ref(),
                            )
                    }) {
                        any = true;
                        value += g.value;
                        parts.extend(g.parts.iter().cloned());
                    }
                    EffectOutcome {
                        criterion: criterion.clone(),
                        kind: kind.clone(),
                        calculated: any.then_some(value),
                        matched: any && criterion.comparator.holds(value, criterion.value),
                        parts,
                    }
                })
                .collect();
            let immunities = categorical_immunities(definition, &stage)?;
            let immunity_matches = query
                .immunities
                .iter()
                .map(|wanted| immunities.contains(wanted));
            let matched = combine(
                query.match_mode,
                attributes
                    .iter()
                    .map(|a| a.matched)
                    .chain(effects.iter().map(|e| e.matched))
                    .chain(immunity_matches),
            );
            stages.push(StageOutcome {
                stage,
                matched,
                effects,
                unexpressed_effects: profile.unexpressed_effects,
            });
        }
        let matched = stages.iter().any(|s| s.matched);
        result.push(NinjaOutcome {
            ninja_id: definition.id.clone(),
            evaluable: true,
            attributes,
            stages,
            matched,
        });
    }
    Ok(result)
}

/// Recorded categorical own immunities at one awakening, with no invented numeric CC value.
pub fn categorical_immunities(
    definition: &NinjaDefinition,
    stage: &Stage,
) -> Result<BTreeSet<String>> {
    let resolved = resolve_ninja(definition, stage)?;
    Ok(resolved
        .effects
        .iter()
        .filter(|e| {
            is_static(e)
                && e.target.side == Side::Self_
                && e.target.selection == Selection::All
                && e.target.roles.is_empty()
                && e.target.natures.is_empty()
                && e.target.genders.is_empty()
                && e.target.character_ids.is_empty()
                && e.target.character_group_ids.is_empty()
                && e.target.combat_types.is_empty()
                && e.target.is_main_character.is_none()
                && e.target.extra.is_empty()
        })
        .flat_map(|e| {
            e.actions.iter().filter_map(|a| match a {
                EffectAction::AddImmunity {
                    mechanic_id,
                    value: None,
                    extra,
                } if extra.is_empty() => Some(mechanic_id.clone()),
                _ => None,
            })
        })
        .collect())
}
