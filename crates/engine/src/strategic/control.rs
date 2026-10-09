//! Declarative Control discovery. No success probabilities, combat execution, or final Speed.
use super::*;
use crate::{ninja_build::ninja_actor, target_candidates};
use domain::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ControlFunctionFilter {
    #[default]
    All,
    Dealer,
    Support,
    Both,
}
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ControlOrder {
    #[default]
    Name,
    PersistentGlobal,
    Coverage,
    OpeningRole,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ControlModeFilter {
    RateBased,
    Direct,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ControlQuery {
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub function: ControlFunctionFilter,
    #[serde(default)]
    pub order: ControlOrder,
    /// Potential pairing, never an assumed member of the player's formation.
    #[serde(default)]
    pub dealer_id: Option<ContentId>,
    #[serde(default)]
    pub nature: Option<Nature>,
    #[serde(default)]
    pub state_function: Option<CcFunction>,
    #[serde(default)]
    pub application: Option<ControlModeFilter>,
    #[serde(default)]
    pub persistent_only: bool,
    #[serde(default)]
    pub global_only: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ControlApplication {
    pub ability_name: Option<String>,
    pub status_id: String,
    pub status_name: String,
    pub function: Option<CcFunction>,
    pub removal_policy: Option<RemovalPolicy>,
    pub attempt: CcAttempt,
    pub choice_group: Option<CcChoiceGroup>,
    pub target: TargetSelector,
    pub duration_rounds: u32,
    pub atom: SignalAtom,
    pub mechanics: Vec<StatusMechanic>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ControlUnit {
    pub unit: String,
    pub ability_name: Option<String>,
    /// Counts selected attempts per activation, not successes or number of enemies.
    pub attempts_without_proc: usize,
    pub possible_attempts: usize,
    pub global_attempts: usize,
    pub persistent_global_attempts: usize,
    pub choice_groups: usize,
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ControlCompatibility {
    Potential,
    Applicable,
    Conditional,
    Incompatible,
    DirectOnly,
}
#[derive(Debug, Clone, Serialize)]
pub struct ControlContribution {
    pub atom: SignalAtom,
    pub compatibility: ControlCompatibility,
    /// Guaranteed eligibility from this kit before its ability, never final initiative.
    pub opening: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct ControlReport {
    pub dealer: bool,
    /// Includes self enablement; recipient selectors distinguish ally support.
    pub support: bool,
    pub applications: Vec<ControlApplication>,
    pub units: Vec<ControlUnit>,
    pub contributions: Vec<ControlContribution>,
    pub opening_modifiers: Vec<ControlContribution>,
    pub paired_opening_modifiers: Vec<ControlContribution>,
    pub role: Option<NinjaRole>,
    pub supporter_speed_advantage: bool,
    pub agility: Option<CatalogueAttribute>,
    pub paired_dealer: Option<EntityRef>,
    pub nature: Option<Nature>,
    /// Catalogue protection capabilities, not assumptions about an equipped opponent.
    pub protections: Vec<SignalAtom>,
    pub counters: BTreeMap<String, Vec<ControlCounter>>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ControlCounter {
    pub entity: EntityRef,
    pub stage: Stage,
    pub kind: String,
    pub atom: SignalAtom,
}
impl ControlReport {
    pub fn admits(&self, function: ControlFunctionFilter) -> bool {
        match function {
            ControlFunctionFilter::All => self.dealer || self.support,
            ControlFunctionFilter::Dealer => self.dealer,
            ControlFunctionFilter::Support => self.support,
            ControlFunctionFilter::Both => self.dealer && self.support,
        }
    }
    pub fn matches_query(&self, q: &ControlQuery) -> bool {
        if !self.admits(q.function) {
            return false;
        }
        if q.state_function.is_none()
            && q.application.is_none()
            && !q.persistent_only
            && !q.global_only
        {
            return true;
        }
        self.applications.iter().any(|a| {
            q.state_function.is_none_or(|f| a.function == Some(f))
                && q.application.is_none_or(|m| {
                    matches!(
                        (m, &a.attempt.application),
                        (
                            ControlModeFilter::RateBased,
                            CcApplicationMode::RateBased { .. }
                        ) | (ControlModeFilter::Direct, CcApplicationMode::Direct)
                    )
                })
                && (!q.persistent_only || a.removal_policy == Some(RemovalPolicy::Uncleansable))
                && (!q.global_only || global(&a.target))
        })
    }
    pub fn order_component(&self, order: ControlOrder) -> usize {
        match order {
            ControlOrder::Name => 0,
            ControlOrder::OpeningRole => usize::from(self.dealer && self.supporter_speed_advantage),
            ControlOrder::Coverage => self
                .units
                .iter()
                .map(|u| u.global_attempts)
                .max()
                .unwrap_or(0),
            ControlOrder::PersistentGlobal => self
                .units
                .iter()
                .map(|u| u.persistent_global_attempts)
                .max()
                .unwrap_or(0),
        }
    }
}

fn applications(signals: &EntitySignals, stats: &StatCatalogue) -> Vec<ControlApplication> {
    let mut seen = BTreeSet::new();
    signals
        .atoms
        .iter()
        .filter_map(|atom| {
            if atom.axis != Axis::CcApplication
                || atom.recipients.selector.side != Side::Enemy
                || !seen.insert((
                    atom.unit.instance(),
                    atom.provenance.effect_id.clone(),
                    atom.provenance.action_index,
                ))
            {
                return None;
            }
            let Signal::Status {
                status_id,
                duration_rounds,
                removal_policy,
                control_function,
                cc_attempt,
                cc_choice_group,
                ..
            } = &atom.signal
            else {
                return None;
            };
            Some(ControlApplication {
                ability_name: None,
                status_id: status_id.clone(),
                status_name: stats
                    .statuses
                    .iter()
                    .find(|s| s.id == *status_id)
                    .map(|s| s.display_name.clone())
                    .unwrap_or_else(|| status_id.clone()),
                function: *control_function,
                removal_policy: *removal_policy,
                attempt: cc_attempt
                    .as_deref()
                    .cloned()
                    .unwrap_or_else(CcAttempt::legacy_unknown),
                choice_group: cc_choice_group.clone(),
                target: atom.recipients.selector.clone(),
                duration_rounds: *duration_rounds,
                atom: atom.clone(),
                mechanics: stats
                    .status(status_id)
                    .map(|s| s.mechanics.clone())
                    .unwrap_or_default(),
            })
        })
        .collect()
}
fn global(t: &TargetSelector) -> bool {
    t.side == Side::Enemy
        && t.selection == Selection::All
        && t.quantity.is_none()
        && t.roles.is_empty()
        && t.natures.is_empty()
        && t.genders.is_empty()
        && t.combat_types.is_empty()
        && t.character_ids.is_empty()
        && t.character_group_ids.is_empty()
        && t.is_main_character.is_none()
        && t.extra.is_empty()
}
fn units(apps: &[ControlApplication]) -> Vec<ControlUnit> {
    let mut by_unit: BTreeMap<String, Vec<&ControlApplication>> = BTreeMap::new();
    for a in apps {
        by_unit.entry(a.atom.unit.instance()).or_default().push(a);
    }
    by_unit
        .into_iter()
        .map(|(unit, apps)| {
            let ability_name = apps.first().and_then(|a| a.ability_name.clone());
            // Each OR group contributes one selected branch. A component is certain only if every
            // branch has that property; unknown legacy groups are not promoted to independent AND.
            let mut groups: BTreeMap<String, Vec<&ControlApplication>> = BTreeMap::new();
            for a in apps {
                groups
                    .entry(
                        a.attempt
                            .choice
                            .as_ref()
                            .map(|c| format!("OR:{}", c.group_id))
                            .unwrap_or_else(|| {
                                format!(
                                    "AND:{}:{}",
                                    a.atom.provenance.effect_id, a.atom.provenance.action_index
                                )
                            }),
                    )
                    .or_default()
                    .push(a);
            }
            let certain = |g: &[&ControlApplication]| {
                g.iter().all(|a| {
                    !matches!(a.attempt.application, CcApplicationMode::Unknown { .. })
                        && a.atom.availability.chance.is_none_or(|p| p >= 100.0)
                        && a.atom.availability.conditions.is_empty()
                })
            };
            ControlUnit {
                unit,
                ability_name,
                attempts_without_proc: groups.values().filter(|g| certain(g)).count(),
                possible_attempts: groups.len(),
                global_attempts: groups
                    .values()
                    .filter(|g| certain(g) && g.iter().all(|a| global(&a.target)))
                    .count(),
                persistent_global_attempts: groups
                    .values()
                    .filter(|g| {
                        certain(g)
                            && g.iter().all(|a| {
                                global(&a.target)
                                    && a.removal_policy == Some(RemovalPolicy::Uncleansable)
                            })
                    })
                    .count(),
                choice_groups: groups.keys().filter(|k| k.starts_with("OR:")).count(),
            }
        })
        .collect()
}
fn actor(n: &NinjaDefinition, stage: &Stage, nature: Nature) -> Actor {
    ninja_actor(
        n,
        &ProfileNinja {
            character_id: n.id.clone(),
            nature,
            awakening_stage: stage.clone(),
            opponent: None,
        },
    )
}
fn eligible(atom: &SignalAtom, source: &Actor, recipient: &Actor, nature: Option<Nature>) -> bool {
    let natures = nature
        .map(|n| vec![n])
        .unwrap_or_else(|| Nature::ALL.to_vec());
    natures.into_iter().any(|n| {
        let mut candidate = recipient.clone();
        candidate.nature = n;
        !target_candidates(&atom.recipients.selector, source, &[candidate]).is_empty()
    })
}
fn prior(atom: &SignalAtom) -> bool {
    atom.unit.class() == UnitClass::NinjaTalent
        && matches!(
            atom.availability.level,
            AvailabilityLevel::Static | AvailabilityLevel::Formation
        )
        && atom.availability.trigger == "ALWAYS"
        && atom.availability.resolution_timing == "IMMEDIATE"
        && atom.unscored_reason.is_none()
}
fn opening_contribution(
    atom: &SignalAtom,
    source: Option<&Actor>,
    recipient: Option<&Actor>,
    nature: Option<Nature>,
) -> ControlContribution {
    let reaches = source
        .zip(recipient)
        .is_some_and(|(s, r)| eligible(atom, s, r, nature));
    let guaranteed = reaches && (nature.is_some() || atom.recipients.selector.natures.is_empty());
    ControlContribution {
        atom: atom.clone(),
        compatibility: if !reaches {
            ControlCompatibility::Incompatible
        } else if !prior(atom) {
            ControlCompatibility::Conditional
        } else if !guaranteed {
            ControlCompatibility::Potential
        } else {
            ControlCompatibility::Applicable
        },
        opening: guaranteed && prior(atom),
    }
}
fn compatibility(
    atom: &SignalAtom,
    source: Option<&Actor>,
    recipient: Option<&Actor>,
    apps: &[ControlApplication],
    nature: Option<Nature>,
) -> ControlCompatibility {
    use ControlCompatibility::*;
    if recipient.is_none() {
        return Potential;
    }
    if !apps
        .iter()
        .any(|a| matches!(a.attempt.application, CcApplicationMode::RateBased { .. }))
    {
        return if apps.is_empty() {
            Incompatible
        } else if apps
            .iter()
            .all(|a| matches!(a.attempt.application, CcApplicationMode::Direct))
        {
            DirectOnly
        } else {
            Potential
        };
    }
    let t = &atom.recipients.selector;
    if t.side == Side::Enemy {
        // No enemy formation is invented. Restricted/ranked resistance reductions stay potential.
        return if global(t)
            && apps
                .iter()
                .filter(|a| matches!(a.attempt.application, CcApplicationMode::RateBased { .. }))
                .any(
                    |a| match atom.signal.stat().map(|s| canonical_stat_id(&s.0)) {
                        Some("stat:seal_resistance") => a.status_id == "status:seal",
                        // No documented identity mapping for this legacy generic "disable" stat.
                        Some("stat:disable_resistance") => false,
                        _ => true,
                    },
                )
        {
            if prior(atom) { Applicable } else { Conditional }
        } else {
            Potential
        };
    }
    let (Some(source), Some(recipient)) = (source, recipient) else {
        return Potential;
    };
    if !eligible(atom, source, recipient, nature) {
        return Incompatible;
    }
    if !prior(atom) || t.selection != Selection::All || t.quantity.is_some() || !t.extra.is_empty()
    {
        return Conditional;
    }
    if nature.is_none() && !t.natures.is_empty() {
        return Potential;
    }
    // Applicable means recipient-compatible if used in this pair, never already in formation.
    Applicable
}

pub fn control_report(
    signals: &EntitySignals,
    definition: Option<&NinjaDefinition>,
    stats: &StatCatalogue,
    pair: Option<(&NinjaDefinition, &EntitySignals)>,
    nature: Option<Nature>,
) -> ControlReport {
    let mut apps = applications(signals, stats);
    if let Some(n) = definition {
        for a in &mut apps {
            a.ability_name = match &a.atom.unit {
                SignalUnit::Ninja {
                    ability: crate::NinjaAbility::Skill { skill_id },
                } => n
                    .skills
                    .iter()
                    .find(|s| s.id == *skill_id)
                    .map(|s| s.name.clone()),
                SignalUnit::Ninja {
                    ability: crate::NinjaAbility::NormalAttack { .. },
                } => n.normal_attack.as_ref().map(|s| s.name.clone()),
                _ => None,
            };
        }
    }
    let source = definition.map(|n| actor(n, &signals.stage, nature.unwrap_or(Nature::None)));
    let paired_dealer = pair.map(|(_, s)| s.entity.clone());
    let pair_apps = pair.map(|(_, s)| applications(s, stats));
    let recipient = pair
        .map(|(n, s)| actor(n, &s.stage, nature.unwrap_or(Nature::None)))
        .or_else(|| source.clone());
    let considered = pair_apps.as_deref().unwrap_or(&apps);
    let recipient_for_support = if pair.is_none() && apps.is_empty() {
        None
    } else {
        recipient.as_ref()
    };
    let contributions: Vec<_> = signals
        .atoms
        .iter()
        .filter(|a| {
            matches!(a.axis, Axis::CcRate | Axis::EnemyCcResDown)
                && a.direction == Direction::Benefit
        })
        .map(|a| ControlContribution {
            atom: a.clone(),
            compatibility: compatibility(
                a,
                source.as_ref(),
                recipient_for_support,
                considered,
                nature,
            ),
            opening: prior(a),
        })
        .collect();
    let opening_modifiers = signals
        .atoms
        .iter()
        .filter(|a| {
            a.signal
                .stat()
                .is_some_and(|s| matches!(canonical_stat_id(&s.0), "stat:speed" | "stat:agility"))
                && a.recipients.selector.side != Side::Enemy
                && a.direction == Direction::Benefit
        })
        .map(|a| {
            let own_nature = if pair.is_some_and(|(n, _)| n.id != signals.entity.id) {
                None
            } else {
                nature
            };
            let reaches = source
                .as_ref()
                .is_some_and(|s| eligible(a, s, s, own_nature));
            let guaranteed =
                reaches && (own_nature.is_some() || a.recipients.selector.natures.is_empty());
            ControlContribution {
                atom: a.clone(),
                compatibility: if !reaches {
                    ControlCompatibility::Incompatible
                } else if !prior(a) {
                    ControlCompatibility::Conditional
                } else if !guaranteed {
                    ControlCompatibility::Potential
                } else {
                    ControlCompatibility::Applicable
                },
                opening: guaranteed && prior(a),
            }
        })
        .collect();
    ControlReport {
        dealer: !apps.is_empty(),
        support: !contributions.is_empty(),
        units: units(&apps),
        applications: apps,
        contributions,
        opening_modifiers,
        paired_opening_modifiers: if pair.is_some() {
            signals
                .atoms
                .iter()
                .filter(|a| {
                    a.signal.stat().is_some_and(|s| {
                        matches!(canonical_stat_id(&s.0), "stat:speed" | "stat:agility")
                    }) && a.recipients.selector.side != Side::Enemy
                        && a.direction == Direction::Benefit
                })
                .map(|a| opening_contribution(a, source.as_ref(), recipient.as_ref(), nature))
                .filter(|c| c.compatibility != ControlCompatibility::Incompatible)
                .collect()
        } else {
            vec![]
        },
        role: definition.map(|n| n.role),
        supporter_speed_advantage: definition.is_some_and(|n| n.role == NinjaRole::Support),
        agility: definition.and_then(|n| n.base_attributes.as_ref().map(|a| a.agility.clone())),
        paired_dealer,
        nature,
        protections: signals
            .atoms
            .iter()
            .filter(|a| {
                matches!(
                    a.axis,
                    Axis::CcImmunity | Axis::CcResSpecific | Axis::CcFreeGrant
                )
            })
            .cloned()
            .collect(),
        counters: BTreeMap::new(),
    }
}

/// Documented counter evidence only. An entry is not a claim that an opposing team has it active.
pub fn control_counters(
    report: &mut ControlReport,
    sources: &[EntitySignals],
    stats: &StatCatalogue,
) {
    for status_id in report
        .applications
        .iter()
        .map(|a| &a.status_id)
        .collect::<BTreeSet<_>>()
    {
        let cleansable = report.applications.iter().any(|a| {
            a.status_id == *status_id && a.removal_policy == Some(RemovalPolicy::Cleansable)
        });
        let mut counters = Vec::new();
        for source in sources {
            let mut seen = BTreeSet::new();
            for a in &source.atoms {
                let kind = match &a.signal {
                    Signal::Immunity {mechanic_id} if status_of(stats,mechanic_id).is_some_and(|s| s.id == *status_id) => Some("IMMUNITY"),
                    Signal::Status {status_id: applied, ..} if stats.status(applied).is_some_and(|s| s.mechanics.iter().any(|m| matches!(m, StatusMechanic::Immunity {mechanic} if mechanic == "ALL_CC"))) => Some("CC_PROTECTION"),
                    Signal::Stat {stat_id,..} if a.axis == Axis::CcResSpecific && (canonical_stat_id(&stat_id.0) == "stat:seal_resistance" && status_id.as_str() == "status:seal") => Some("SPECIFIC_RESISTANCE"),
                    Signal::Cleanse if cleansable => Some("CLEANSE_COMPATIBILITY_UNCONFIRMED"),
                    _ => None,
                };
                if let Some(kind) = kind.filter(|_| {
                    seen.insert((
                        a.unit.instance(),
                        a.provenance.effect_id.clone(),
                        a.provenance.action_index,
                    ))
                }) {
                    counters.push(ControlCounter {
                        entity: source.entity.clone(),
                        stage: source.stage.clone(),
                        kind: kind.into(),
                        atom: a.clone(),
                    });
                }
            }
        }
        report.counters.insert(status_id.clone(), counters);
    }
}
