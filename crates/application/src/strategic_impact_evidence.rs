//! B1/B2: on-demand, unbanded evidence for one Ninja. No impact query or formation search.
use crate::{
    AppResult,
    catalogue::CatalogueSnapshot,
    presentation::target,
    strategic_discovery::{AtomView, Presenter},
    strategic_impact::RoleImpactPosition,
};
use domain::*;
use engine::{ninja_build::ninja_actor, strategic::*, target_candidates};
use serde::Serialize;
use std::{collections::BTreeMap, time::Instant};

pub const MODEL_VERSION: &str = "ninja-impact-evidence-v1";

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceState {
    Nominal,
    ZeroCounted,
    NoCompatibleRecipient,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceRecipientMode {
    SelfOnly,
    Allies,
    SelfAndAlly,
}

/// Provisional B1/B2 main context. Qualified opponents remain separate explanation scenarios.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceOpponentPolicy {
    Unspecified,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvidenceAtom {
    pub atom: SignalAtom,
    pub display: AtomView,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvidencePart {
    pub atom: usize,
    pub component: ImpactComponent,
    pub signed_shift: f64,
    pub restrictions: Vec<NominalRestriction>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvidenceValue {
    pub metric: ImpactMetric,
    pub value: f64,
    pub basis: ImpactValueBasis,
    pub channel: Option<DamageChannel>,
    pub state: EvidenceState,
    pub reason: String,
    pub parts: Vec<EvidencePart>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvidenceVectorPart {
    pub component: AttackDefenseComponent,
    pub atom: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvidenceCounter {
    pub association: RobustnessAssociation,
    pub atom: usize,
    pub coverage: Option<CounterCoverage>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvidenceExclusion {
    pub atom: usize,
    pub reason: ImpactExclusionReason,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvidenceRequirement {
    pub atom: usize,
    pub description: String,
}

/// All values in one witness coexist. Equivalent receivers have identical admitted/excluded
/// atoms, not merely identical totals. Each retains its complete real catalogue metadata.
#[derive(Debug, Clone, Serialize)]
pub struct EvidenceWitness {
    pub context: ImpactContext,
    pub equivalent_recipients: Vec<Actor>,
    pub requirements: Vec<EvidenceRequirement>,
    pub metrics: Vec<EvidenceValue>,
    pub attack_defense: Vec<EvidenceVectorPart>,
    pub robustness: Vec<EvidenceCounter>,
    pub excluded: Vec<EvidenceExclusion>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvidenceMaximum {
    pub metric: ImpactMetric,
    pub value: f64,
    pub witness_indices: Vec<usize>,
    pub natures: Vec<Nature>,
    pub nature_independent_value: Option<f64>,
    pub within_role: Option<RoleImpactPosition>,
    pub rank_omission_reason: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct RecipientEvidence {
    pub mode: EvidenceRecipientMode,
    pub state: EvidenceState,
    pub reason: String,
    pub witnesses: Vec<EvidenceWitness>,
    /// Independent metric maxima; never a jointly realizable multi-objective result.
    pub maxima: Vec<EvidenceMaximum>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvidencePair {
    pub mode: EvidenceRecipientMode,
    pub metric: ImpactMetric,
    pub self_witness: usize,
    pub ally_witness: usize,
    pub reason: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct OpponentScenario {
    pub requirements: Vec<String>,
    pub opponent: Actor,
    pub equivalent_opponents: Vec<Actor>,
    pub self_evidence: RecipientEvidence,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvidenceDiagnostics {
    pub elapsed_ms: f64,
    pub ally_resolution_ms: f64,
    pub catalogue_recipients: usize,
    pub compatible_recipients: usize,
    pub recipient_contexts_examined: usize,
    pub recipient_contexts_projected: usize,
    pub ally_context_groups: usize,
    pub opponent_contexts_examined: usize,
    pub opponent_scenario_groups: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalImpactEvidence {
    pub model_version: String,
    pub catalogue: String,
    pub source: EntityRef,
    pub catalogue_names: BTreeMap<String, String>,
    pub stage: Stage,
    pub nature_policy: ImpactNaturePolicy,
    pub opponent_policy: EvidenceOpponentPolicy,
    pub opponent_policy_provisional: bool,
    pub contribution_tier: Tier,
    pub counted_contribution: String,
    pub scope_note: String,
    pub atoms: Vec<EvidenceAtom>,
    pub self_evidence: RecipientEvidence,
    pub ally_evidence: RecipientEvidence,
    pub pairs: Vec<EvidencePair>,
    pub opponent_scenarios: Vec<OpponentScenario>,
    pub not_evaluated: Vec<NotEvaluated>,
    pub diagnostics: EvidenceDiagnostics,
}

fn actor(n: &NinjaDefinition, nature: Nature) -> Actor {
    ninja_actor(
        n,
        &ProfileNinja {
            character_id: n.id.clone(),
            nature,
            awakening_stage: Stage::default(),
            opponent: None,
        },
    )
}
/// Validate only the two named actors; do not complete or enumerate a formation.
pub fn compatible_pair(source: &Actor, receiver: &Actor) -> bool {
    source.character_id != receiver.character_id
        && source.actor_id != receiver.actor_id
        && source.team == receiver.team
        && source.active
        && source.alive
        && receiver.active
        && receiver.alive
        && (source.role != receiver.role || formation_role_capacity(source.role) >= 2)
}
fn request(recipient: ImpactRecipient, tier: Tier, opponent: Option<Actor>) -> ImpactRequest {
    ImpactRequest {
        recipient,
        tier,
        opponent,
        nature: ImpactNaturePolicy::BestCompatible,
    }
}
fn atom_key(a: &SignalAtom) -> String {
    // Full atom identity preserves source unit, selectors, sign, operation and provenance.
    serde_json::to_string(a).expect("signal atom serializes")
}
struct Registry {
    indices: BTreeMap<String, usize>,
    atoms: Vec<EvidenceAtom>,
}
impl Registry {
    fn new(signals: &EntitySignals, stats: &StatCatalogue) -> Self {
        let presenter = Presenter { stats };
        let mut out = Self {
            indices: BTreeMap::new(),
            atoms: vec![],
        };
        for atom in &signals.atoms {
            let key = atom_key(atom);
            if !out.indices.contains_key(&key) {
                out.indices.insert(key, out.atoms.len());
                out.atoms.push(EvidenceAtom {
                    atom: atom.clone(),
                    display: presenter.atom(atom),
                });
            }
        }
        out
    }
    fn id(&self, atom: &SignalAtom) -> usize {
        self.indices[&atom_key(atom)]
    }
    fn witness(&self, c: &ContextImpact) -> EvidenceWitness {
        let metrics = ImpactMetric::ALL.iter().map(|metric| {
            let v = c.metric(*metric);
            EvidenceValue { metric: *metric, value: v.value, basis: v.basis, channel: v.channel,
                state: if v.parts.is_empty() { EvidenceState::ZeroCounted } else { EvidenceState::Nominal },
                reason: if v.parts.is_empty() { "No certified contribution counted in this context; inspect exclusions, not an assertion of no capability." } else { "Nominal kit contribution, not realized battle outcome." }.into(),
                parts: v.parts.iter().map(|p| EvidencePart { atom: self.id(&p.atom), component: p.component,
                    signed_shift: p.signed_shift, restrictions: p.restrictions.clone() }).collect() }
        }).collect();
        let attack_defense: Vec<_> = c
            .attack_defense
            .components
            .iter()
            .map(|p| EvidenceVectorPart {
                component: p.component,
                atom: self.id(&p.atom),
            })
            .collect();
        let robustness: Vec<_> = c
            .robustness
            .iter()
            .map(|p| EvidenceCounter {
                association: p.association,
                atom: self.id(&p.atom),
                coverage: p.coverage.clone(),
            })
            .collect();
        let mut counted: Vec<_> = ImpactMetric::ALL
            .iter()
            .flat_map(|m| c.metric(*m).parts.iter().map(|p| self.id(&p.atom)))
            .chain(attack_defense.iter().map(|p| p.atom))
            .chain(robustness.iter().map(|p| p.atom))
            .collect();
        counted.sort_unstable();
        counted.dedup();
        let requirements = counted
            .into_iter()
            .filter(|i| !self.atoms[*i].atom.recipients.scope.qualifiers.is_empty())
            .map(|i| EvidenceRequirement {
                atom: i,
                description: target(&self.atoms[i].atom.recipients.selector),
            })
            .collect();
        EvidenceWitness {
            context: c.context.clone(),
            equivalent_recipients: vec![c.context.recipient.clone()],
            requirements,
            metrics,
            attack_defense,
            robustness,
            excluded: c
                .excluded
                .iter()
                .map(|e| EvidenceExclusion {
                    atom: self.id(&e.atom),
                    reason: e.reason,
                })
                .collect(),
        }
    }
}
fn equivalent_key(w: &EvidenceWitness) -> String {
    serde_json::to_string(&(&w.metrics, &w.attack_defense, &w.robustness, &w.excluded)).unwrap()
}
fn insert_witness(
    out: &mut Vec<EvidenceWitness>,
    keys: &mut BTreeMap<String, usize>,
    w: EvidenceWitness,
) -> usize {
    let key = equivalent_key(&w);
    if let Some(i) = keys.get(&key) {
        out[*i]
            .equivalent_recipients
            .extend(w.equivalent_recipients);
        *i
    } else {
        let i = out.len();
        keys.insert(key, i);
        out.push(w);
        i
    }
}
fn summarize(mode: EvidenceRecipientMode, witnesses: Vec<EvidenceWitness>) -> RecipientEvidence {
    let maxima = ImpactMetric::ALL
        .iter()
        .filter_map(|metric| {
            let value = witnesses
                .iter()
                .map(|w| {
                    w.metrics
                        .iter()
                        .find(|m| m.metric == *metric)
                        .unwrap()
                        .value
                })
                .max_by(f64::total_cmp)?;
            let witness_indices: Vec<_> = witnesses
                .iter()
                .enumerate()
                .filter(|(_, w)| {
                    (w.metrics
                        .iter()
                        .find(|m| m.metric == *metric)
                        .unwrap()
                        .value
                        - value)
                        .abs()
                        < 1e-9
                })
                .map(|(i, _)| i)
                .collect();
            let mut natures: Vec<_> = witness_indices
                .iter()
                .flat_map(|i| witnesses[*i].equivalent_recipients.iter().map(|a| a.nature))
                .collect();
            natures.sort_by_key(|n| Nature::ALL.iter().position(|x| x == n));
            natures.dedup();
            // Shared signed parts for this fixed identity, not its minimum total. A Nature-specific
            // debit could lower that minimum without being a Nature-independent contribution.
            // Across different allies this baseline is deliberately absent.
            let nature_independent_value =
                matches!(mode, EvidenceRecipientMode::SelfOnly).then(|| {
                    witnesses[0]
                        .metrics
                        .iter()
                        .find(|m| m.metric == *metric)
                        .unwrap()
                        .parts
                        .iter()
                        .filter(|part| {
                            let key = serde_json::to_string(part).unwrap();
                            witnesses.iter().all(|w| {
                                w.metrics
                                    .iter()
                                    .find(|m| m.metric == *metric)
                                    .unwrap()
                                    .parts
                                    .iter()
                                    .any(|p| serde_json::to_string(p).unwrap() == key)
                            })
                        })
                        .map(|part| part.signed_shift)
                        .sum()
                });
            Some(EvidenceMaximum {
                metric: *metric,
                value,
                witness_indices,
                natures,
                nature_independent_value,
                within_role: None,
                rank_omission_reason: Some(
                    "No comparable role reference for this context; metric maxima are independent."
                        .into(),
                ),
            })
        })
        .collect();
    RecipientEvidence { mode, state: if witnesses.is_empty() { EvidenceState::NoCompatibleRecipient } else { EvidenceState::Nominal },
        reason: "Independent metric maxima with complete witnesses; not a multi-objective match, band or team coverage.".into(), witnesses, maxima }
}

pub fn mechanical_evidence(
    snapshot: &CatalogueSnapshot,
    scorer: &StrategicIndex,
    signals: &EntitySignals,
    tier: Tier,
    max_reference: bool,
) -> AppResult<MechanicalImpactEvidence> {
    let started = Instant::now();
    let ninjas: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(n) if !snapshot.is_archived(&n.id) => Some(n),
            _ => None,
        })
        .collect();
    let source = ninjas
        .iter()
        .find(|n| n.id == signals.entity.id)
        .ok_or("Impact source is not an active Ninja")?;
    let source_actor = actor(source, Nature::None);
    let projector = NinjaImpactProjector::new(source, signals, &snapshot.stats)?;
    let registry = Registry::new(signals, &snapshot.stats);
    let self_projection =
        projector.project_with_coverage(&request(ImpactRecipient::SelfOnly, tier, None), scorer)?;
    let mut self_witnesses = vec![];
    let mut self_keys = BTreeMap::new();
    let self_ids: Vec<_> = self_projection
        .contexts
        .iter()
        .map(|c| insert_witness(&mut self_witnesses, &mut self_keys, registry.witness(c)))
        .collect();
    let mut self_evidence = summarize(EvidenceRecipientMode::SelfOnly, self_witnesses);
    if max_reference
        && scorer
            .signals(&signals.entity.id)
            .is_some_and(|s| s.stage == signals.stage)
    {
        let cohort: Vec<_> = ninjas
            .iter()
            .filter(|n| n.role == source.role)
            .filter_map(|n| {
                let s = scorer.signals(&n.id)?;
                NinjaImpactProjector::new(n, s, &snapshot.stats)
                    .ok()?
                    .project(&request(ImpactRecipient::SelfOnly, tier, None))
                    .ok()
            })
            .collect();
        for m in &mut self_evidence.maxima {
            let values: Vec<_> = cohort.iter().map(|p| p.best_for(m.metric).value).collect();
            let above = values.iter().filter(|v| **v > m.value + 1e-9).count();
            let tied = values
                .iter()
                .filter(|v| (**v - m.value).abs() < 1e-9)
                .count();
            if tied > 0 {
                m.within_role = Some(RoleImpactPosition {
                    metric: m.metric,
                    role: source.role,
                    value: m.value,
                    rank_first: above + 1,
                    rank_last: above + tied,
                    total_candidates: values.len(),
                    raw_midrank_percentile: (values.len() as f64 - above as f64 - tied as f64 / 2.)
                        / values.len() as f64,
                });
                m.rank_omission_reason = None;
            }
        }
    } else {
        for m in &mut self_evidence.maxima {
            m.rank_omission_reason = Some("Role rank omitted: Base/Current or an unspecified stage reference is not the MAX cohort.".into());
        }
    }
    let ally_started = Instant::now();
    let mut allies = vec![];
    let mut ally_keys = BTreeMap::new();
    let mut pairs = vec![];
    let mut compatible_recipients = 0;
    let mut receiver_groups: BTreeMap<Vec<(usize, usize)>, Vec<Actor>> = BTreeMap::new();
    for n in &ninjas {
        let receiver = actor(n, Nature::None);
        if !compatible_pair(&source_actor, &receiver) {
            continue;
        }
        compatible_recipients += 1;
        // Exact selector applicability across all six Natures, including excluded atoms. A
        // representative can stand for the whole group without inventing any actor metadata.
        let mut key = vec![];
        for (ni, nature) in Nature::ALL.iter().enumerate() {
            let mut a = receiver.clone();
            a.nature = *nature;
            for (i, atom) in signals
                .atoms
                .iter()
                .enumerate()
                .filter(|(_, atom)| atom.recipients.selector.side != Side::Enemy)
            {
                if !target_candidates(
                    &atom.recipients.selector,
                    &source_actor,
                    std::slice::from_ref(&a),
                )
                .is_empty()
                {
                    key.push((ni, i));
                }
            }
        }
        receiver_groups.entry(key).or_default().push(receiver);
    }
    let recipient_contexts_projected = receiver_groups.len() * Nature::ALL.len();
    for receivers in receiver_groups.values() {
        let receiver = receivers[0].clone();
        let p = projector.project_with_coverage(
            &request(ImpactRecipient::Ally { actor: receiver }, tier, None),
            scorer,
        )?;
        let ally_ids: Vec<_> = p
            .contexts
            .iter()
            .map(|c| {
                let mut w = registry.witness(c);
                w.equivalent_recipients = receivers
                    .iter()
                    .map(|a| {
                        let mut a = a.clone();
                        a.nature = c.context.recipient.nature;
                        a
                    })
                    .collect();
                insert_witness(&mut allies, &mut ally_keys, w)
            })
            .collect();
        // Per-metric best pairs only. There are no thresholds or invented conjunction bands.
        for metric in ImpactMetric::ALL {
            let sb = self_projection.best_for(metric).value;
            let ab = p.best_for(metric).value;
            for (si, ai) in self_projection.self_and_allies(
                &p,
                |c| (c.metric(metric).value - sb).abs() < 1e-9,
                |c| (c.metric(metric).value - ab).abs() < 1e-9,
            ) {
                pairs.push((metric, self_ids[si], ally_ids[ai]));
            }
        }
    }
    let ally_resolution_ms = ally_started.elapsed().as_secs_f64() * 1000.;
    let ally_evidence = summarize(EvidenceRecipientMode::Allies, allies);
    let mut pair_views = vec![];
    for m in &ally_evidence.maxima {
        for (_, si, ai) in pairs
            .iter()
            .filter(|(metric, _, ai)| *metric == m.metric && m.witness_indices.contains(ai))
        {
            if !pair_views.iter().any(|p: &EvidencePair| {
                p.metric == m.metric && p.self_witness == *si && p.ally_witness == *ai
            }) {
                pair_views.push(EvidencePair { mode: EvidenceRecipientMode::SelfAndAlly, metric: m.metric,
                    self_witness: *si, ally_witness: *ai,
                    reason: "Independent per-metric maxima coexist with the same unspecified opponent. Distinct recipients may use different Natures; no multi-objective match or joint band.".into() });
            }
        }
    }
    // Catalogue opponent examples grouped by exact qualified selector applicability. These are
    // separate Self scenarios; never admitted to the main unspecified-opponent result.
    let qualified: Vec<_> = signals
        .atoms
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            a.recipients.selector.side == Side::Enemy
                && !a.recipients.scope.qualifiers.is_empty()
                && tier.admits(a.availability.level)
                && matches!(
                    a.availability.level,
                    AvailabilityLevel::Static | AvailabilityLevel::Formation
                )
        })
        .collect();
    let mut enemy_groups: BTreeMap<Vec<usize>, Vec<Actor>> = BTreeMap::new();
    if !qualified.is_empty() {
        for n in &ninjas {
            for nature in Nature::ALL {
                let mut enemy = actor(n, *nature);
                enemy.team = "enemy".into();
                enemy.actor_id = format!("impact-enemy:{}", n.id).as_str().into();
                let key: Vec<_> = qualified
                    .iter()
                    .filter(|(_, a)| {
                        !target_candidates(
                            &a.recipients.selector,
                            &source_actor,
                            std::slice::from_ref(&enemy),
                        )
                        .is_empty()
                    })
                    .map(|(i, _)| *i)
                    .collect();
                if !key.is_empty() {
                    enemy_groups.entry(key).or_default().push(enemy);
                }
            }
        }
    }
    let opponent_contexts_examined = if qualified.is_empty() {
        0
    } else {
        ninjas.len() * Nature::ALL.len()
    };
    let mut opponent_scenarios = vec![];
    for (key, opponents) in enemy_groups {
        let opponent = opponents[0].clone();
        let p = projector.project_with_coverage(
            &request(ImpactRecipient::SelfOnly, tier, Some(opponent.clone())),
            scorer,
        )?;
        let mut witnesses = vec![];
        let mut keys = BTreeMap::new();
        for c in &p.contexts {
            insert_witness(&mut witnesses, &mut keys, registry.witness(c));
        }
        opponent_scenarios.push(OpponentScenario {
            requirements: key
                .iter()
                .map(|i| target(&signals.atoms[*i].recipients.selector))
                .collect(),
            opponent,
            equivalent_opponents: opponents,
            self_evidence: summarize(EvidenceRecipientMode::SelfOnly, witnesses),
        });
    }
    let diagnostics = EvidenceDiagnostics {
        elapsed_ms: started.elapsed().as_secs_f64() * 1000.,
        ally_resolution_ms,
        catalogue_recipients: ninjas.len().saturating_sub(1),
        compatible_recipients,
        recipient_contexts_examined: compatible_recipients * Nature::ALL.len(),
        recipient_contexts_projected,
        ally_context_groups: ally_evidence.witnesses.len(),
        opponent_contexts_examined,
        opponent_scenario_groups: opponent_scenarios.len(),
    };
    Ok(MechanicalImpactEvidence { model_version: MODEL_VERSION.into(), catalogue: snapshot.identity().to_string(),
        source: signals.entity.clone(), catalogue_names: ninjas.iter().map(|n| (n.id.0.clone(), n.name.clone())).collect(), stage: signals.stage.clone(), nature_policy: ImpactNaturePolicy::BestCompatible,
        opponent_policy: EvidenceOpponentPolicy::Unspecified, opponent_policy_provisional: true, contribution_tier: tier,
        counted_contribution: "Only admitted simultaneous STATIC/FORMATION Ninja talent atoms; Conditional/Event are excluded even in Potential.".into(),
        scope_note: "Kit only, independent of legacy lenses. A compatible ally is one real catalogue recipient, not whole-team coverage. Current Profiles still uses legacy search; choose Mechanical Impact for recipient-based discovery with general opponent coverage. This evidence block retains the B1/B2 unspecified-opponent projection.".into(),
        atoms: registry.atoms, self_evidence, ally_evidence, pairs: pair_views, opponent_scenarios,
        not_evaluated: signals.not_evaluated.clone(), diagnostics })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nature_specific_debit_is_not_mislabeled_as_nature_independent() {
        let witness = |nature, extra: f64| EvidenceWitness {
            context: ImpactContext {
                recipient: Actor {
                    actor_id: "source".into(),
                    character_id: "source".into(),
                    team: "player".into(),
                    role: NinjaRole::Support,
                    gender: None,
                    combat_type: None,
                    nature,
                    character_group_ids: vec![],
                    is_main_character: false,
                    active: true,
                    alive: true,
                },
                opponent: None,
            },
            equivalent_recipients: vec![],
            requirements: vec![],
            metrics: ImpactMetric::ALL
                .iter()
                .map(|m| EvidenceValue {
                    metric: *m,
                    value: if *m == ImpactMetric::AntiControl {
                        50. + extra
                    } else {
                        0.
                    },
                    basis: if *m == ImpactMetric::HpSurvivability {
                        ImpactValueBasis::KitHpPercentPoints
                    } else {
                        ImpactValueBasis::NominalApplicableSegmentPoints
                    },
                    channel: None,
                    state: EvidenceState::Nominal,
                    reason: "test".into(),
                    parts: if *m == ImpactMetric::AntiControl {
                        vec![
                            EvidencePart {
                                atom: 0,
                                component: ImpactComponent::ReceivedCcResistance,
                                signed_shift: 50.,
                                restrictions: vec![],
                            },
                            EvidencePart {
                                atom: if extra > 0. { 1 } else { 2 },
                                component: ImpactComponent::ReceivedCcResistance,
                                signed_shift: extra,
                                restrictions: vec![],
                            },
                        ]
                    } else {
                        vec![]
                    },
                })
                .collect(),
            attack_defense: vec![],
            robustness: vec![],
            excluded: vec![],
        };
        let result = summarize(
            EvidenceRecipientMode::SelfOnly,
            vec![witness(Nature::Fire, 25.), witness(Nature::Wind, -15.)],
        );
        let cc = result
            .maxima
            .iter()
            .find(|m| m.metric == ImpactMetric::AntiControl)
            .unwrap();
        assert_eq!(cc.value, 75.);
        assert_eq!(cc.nature_independent_value, Some(50.)); // not the Wind total of 35
    }
}
