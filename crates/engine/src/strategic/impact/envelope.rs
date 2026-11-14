//! Exact selector equivalence classes, not a sample of catalogue enemies or a meta weighting.
use super::*;
use crate::{EvaluationError, Result, target_candidates};
use domain::*;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
pub struct OpponentUniverse {
    pub policy: String,
    pub dimensions: Vec<String>,
    pub logical_contexts: usize,
    pub equivalence_classes: usize,
    pub note: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct EnvelopeValue {
    pub metric: ImpactMetric,
    pub general_floor: f64,
    pub matchup_max: f64,
    pub floor_scenarios: Vec<usize>,
    pub maximum_scenarios: Vec<usize>,
    /// Logical coverage is a set size, never a probability or frequency weight.
    pub positive_classes: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct OpponentClass {
    pub selectors_matched: Vec<TargetSelector>,
    pub members: usize,
    pub impact: ContextImpact,
}
#[derive(Debug, Clone, Serialize)]
pub struct GeneralOpponentEnvelope {
    pub universe: OpponentUniverse,
    pub recipient: Actor,
    pub values: Vec<EnvelopeValue>,
    /// Complete simultaneous breakdown for each class. Different classes are alternatives.
    pub scenarios: Vec<OpponentClass>,
}

/// Enumerate only dimensions mentioned by the supplied selectors, under the shared proof budget.
pub(crate) fn logical_recipients(
    selectors: &[TargetSelector],
) -> Result<(Vec<Actor>, Vec<String>)> {
    let mut dimensions = vec![];
    let mut actors = vec![Actor {
        actor_id: "impact:logical-enemy".into(),
        team: "impact:enemy".into(),
        character_id: ContentId("impact:other-enemy".into()),
        role: NinjaRole::Vanguard,
        gender: None,
        combat_type: None,
        nature: Nature::None,
        character_group_ids: vec![],
        is_main_character: false,
        active: true,
        alive: true,
    }];
    macro_rules! expand {
        ($needed:expr, $name:expr, $values:expr, $field:ident) => {
            if $needed {
                dimensions.push($name.to_string());
                let values = $values;
                if actors.len().saturating_mul(values.len()) > 32768 {
                    return Err(EvaluationError(
                        "Opponent coverage exceeds exact proof budget; no general value certified"
                            .into(),
                    ));
                }
                actors = actors
                    .into_iter()
                    .flat_map(|actor| {
                        values.iter().map(move |value| {
                            let mut a = actor.clone();
                            a.$field = value.clone();
                            a
                        })
                    })
                    .collect();
            }
        };
    }
    expand!(
        selectors.iter().any(|s| !s.roles.is_empty()),
        "role: Vanguard / Assaulter / Support",
        NinjaRole::ALL.to_vec(),
        role
    );
    expand!(
        selectors.iter().any(|s| !s.natures.is_empty()),
        "Nature: None / Fire / Water / Earth / Wind / Thunder",
        Nature::ALL.to_vec(),
        nature
    );
    expand!(
        selectors.iter().any(|s| !s.genders.is_empty()),
        "gender: unspecified / Male / Female",
        [None, Some(Gender::Male), Some(Gender::Female)],
        gender
    );
    expand!(
        selectors.iter().any(|s| !s.combat_types.is_empty()),
        "combat type: unspecified / Taijutsu / Ninjutsu / Genjutsu",
        [
            None,
            Some(CombatType::Taijutsu),
            Some(CombatType::Ninjutsu),
            Some(CombatType::Genjutsu)
        ],
        combat_type
    );
    expand!(
        selectors.iter().any(|s| s.is_main_character.is_some()),
        "main character: false / true",
        [false, true],
        is_main_character
    );
    let mut ids: Vec<_> = selectors
        .iter()
        .flat_map(|s| s.character_ids.clone())
        .collect();
    ids.sort();
    ids.dedup();
    if !ids.is_empty() {
        let mut other = ContentId("impact:other-enemy".into());
        while ids.contains(&other) {
            other.0.push('_');
        }
        ids.push(other);
        expand!(
            true,
            "identity: each named ID plus other",
            ids,
            character_id
        );
    }
    let mut groups: Vec<_> = selectors
        .iter()
        .flat_map(|s| s.character_group_ids.clone())
        .collect();
    groups.sort();
    groups.dedup();
    if groups.len() > 15 {
        return Err(EvaluationError(
            "Too many independent group predicates to certify coverage".into(),
        ));
    }
    if !groups.is_empty() {
        let memberships: Vec<Vec<_>> = (0..(1usize << groups.len()))
            .map(|mask| {
                groups
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, g)| g.clone())
                    .collect()
            })
            .collect();
        expand!(
            true,
            "groups: all membership combinations, including none",
            memberships,
            character_group_ids
        );
    }
    Ok((actors, dimensions))
}

impl NinjaImpactProjector {
    /// Fixed player context first; minimize over enemies second. Optimizing the player's Nature
    /// belongs outside this method. In particular max(player) min(enemy) is not min max.
    pub fn general_envelope(&self, request: &ImpactRequest) -> Result<GeneralOpponentEnvelope> {
        if !matches!(request.nature, ImpactNaturePolicy::Fixed { .. }) || request.opponent.is_some()
        {
            return Err(EvaluationError(
                "General envelope requires fixed player Nature and no selected enemy".into(),
            ));
        }
        let baseline = self.project(request)?.contexts.remove(0);
        let source = self.source_actor();
        let selectors = self.enemy_selectors(request.tier);
        let (actors, dimensions) = logical_recipients(&selectors)?;
        let logical_contexts = actors.len();
        let mut classes: BTreeMap<Vec<bool>, (Actor, usize)> = BTreeMap::new();
        for actor in actors {
            let mask = selectors
                .iter()
                .map(|s| !target_candidates(s, &source, std::slice::from_ref(&actor)).is_empty())
                .collect();
            let entry = classes.entry(mask).or_insert((actor, 0));
            entry.1 += 1;
        }
        let mut scenarios = vec![];
        for (mask, (opponent, members)) in classes {
            let impact = self
                .project(&ImpactRequest {
                    opponent: Some(opponent),
                    ..request.clone()
                })?
                .contexts
                .remove(0);
            scenarios.push(OpponentClass {
                selectors_matched: selectors
                    .iter()
                    .zip(mask)
                    .filter(|(_, m)| *m)
                    .map(|(s, _)| s.clone())
                    .collect(),
                members,
                impact,
            });
        }
        let values = ImpactMetric::ALL
            .into_iter()
            .map(|metric| {
                let numbers: Vec<_> = scenarios
                    .iter()
                    .map(|s| s.impact.metric(metric).value)
                    .collect();
                let general_floor = *numbers.iter().min_by(|a, b| a.total_cmp(b)).unwrap();
                let matchup_max = *numbers.iter().max_by(|a, b| a.total_cmp(b)).unwrap();
                EnvelopeValue {
                    metric,
                    general_floor,
                    matchup_max,
                    floor_scenarios: numbers
                        .iter()
                        .enumerate()
                        .filter(|(_, v)| (**v - general_floor).abs() < 1e-9)
                        .map(|(i, _)| i)
                        .collect(),
                    maximum_scenarios: numbers
                        .iter()
                        .enumerate()
                        .filter(|(_, v)| (**v - matchup_max).abs() < 1e-9)
                        .map(|(i, _)| i)
                        .collect(),
                    positive_classes: numbers.iter().filter(|v| **v > 0.0).count(),
                }
            })
            .collect();
        Ok(GeneralOpponentEnvelope { universe: OpponentUniverse {
            policy: "GENERAL_EXACT_SELECTOR_ENVELOPE_V1".into(), dimensions,
            logical_contexts, equivalence_classes: scenarios.len(),
            note: "All active/alive logical enemy metadata combinations; None/unspecified and other identities/groups included. Class sizes are not probabilities. Unused dimensions cannot change applicability. Player context remains fixed; scenario atoms are never unioned.".into(),
        }, recipient: baseline.context.recipient, values, scenarios })
    }
}
