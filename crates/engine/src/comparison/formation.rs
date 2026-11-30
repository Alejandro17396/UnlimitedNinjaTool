//! One contextual adapter: resolved talent occurrences feed Package and Applied. Members only
//! selects Applied profiles. There is intentionally no scalar Formation stat accumulator.
use super::*;
use crate::formation::{FormationContribution, FormationEvaluation};
use crate::strategic::impact::{ImpactMetric, NominalRestriction, nominal_components};

pub const NATURES: [Nature; 6] = [
    Nature::Fire,
    Nature::Water,
    Nature::Earth,
    Nature::Wind,
    Nature::Thunder,
    Nature::None,
];

#[derive(Debug, Clone, Default, Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PackageQuery {
    pub nature: Option<Nature>,
    pub role: Option<NinjaRole>,
    pub gender: Option<Gender>,
    pub combat_type: Option<CombatType>,
    pub character_id: Option<ContentId>,
    pub character_group_ids: Option<Vec<GroupId>>,
    pub opponent: Option<OpponentScope>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NominalBasis {
    DamageAvoidOffense,
    DamageAvoidDefense,
    FinalDamageOffense,
    FinalDamageDefense,
    ControlDefense,
}
impl NominalBasis {
    pub fn id(self) -> &'static str {
        match self {
            Self::DamageAvoidOffense => "DAMAGE_AVOID_OFFENSE",
            Self::DamageAvoidDefense => "DAMAGE_AVOID_DEFENSE",
            Self::FinalDamageOffense => "FINAL_DAMAGE_OFFENSE",
            Self::FinalDamageDefense => "FINAL_DAMAGE_DEFENSE",
            Self::ControlDefense => "CONTROL_DEFENSE",
        }
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct BasisProjection {
    pub basis_id: NominalBasis,
    pub rule_id: &'static str,
    pub rule_version: u8,
    pub mechanism: &'static str,
    pub signed_nominal_points: f64,
    pub unit: &'static str,
    pub channel: &'static str,
    pub restrictions: Vec<NominalRestriction>,
}
#[derive(Debug, Clone, Serialize)]
pub struct PackageTerm {
    pub canonical_stat: Option<StatId>,
    /// Related layer retained even when this action's points cannot be certified.
    pub related_basis: Option<NominalBasis>,
    pub contribution_ref: String,
    pub action_index: usize,
    pub raw_action: EffectAction,
    pub projection: Option<BasisProjection>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SourceOccurrence {
    pub occurrence_ref: String,
    pub source_member_id: FormationMemberId,
    pub source_actor: Actor,
    pub ability: crate::NinjaAbility,
    pub effect: Effect,
    pub reasons: Vec<String>,
    pub applied_recipients: Vec<FormationMemberId>,
    pub basis_recipients: Vec<FormationMemberId>,
    pub eligible_candidates: Vec<FormationMemberId>,
    pub terms: Vec<PackageTerm>,
}
#[derive(Debug, Clone, Serialize)]
pub struct QualifiedTerm {
    pub contribution_ref: String,
    pub source: Value,
    pub key: Option<NumericComparisonKey>,
    pub known_value: Option<f64>,
    pub restrictions: Vec<String>,
    pub availability: &'static str,
    /// Unknown numeric information on the determined branch. Known extra trait
    /// branches and explicitly non-stat actions do not invalidate a Nature baseline.
    pub blocks_nature_baseline: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct PackageProfile {
    pub query: PackageQuery,
    pub facts: Facts,
    pub residual_terms: Vec<QualifiedTerm>,
    pub complete: bool,
    pub valid: bool,
}
/// A Nature baseline compares only the determined branch. A logical-profile query
/// additionally reports whether that branch is the complete static profile total.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PackageScope {
    NatureBaseline,
    LogicalProfile,
}
#[derive(Debug, Clone, Serialize)]
pub struct MemberProfile {
    pub member_id: FormationMemberId,
    pub actor: Actor,
    pub facts: Facts,
    pub direct_received_ledger: Vec<FormationContribution>,
    pub pending_refs: Vec<String>,
    pub qualified_terms: Vec<QualifiedTerm>,
    pub complete: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct FormationContext {
    pub scope: &'static str,
    pub source_registry: Vec<SourceOccurrence>,
    pub package: Vec<PackageProfile>,
    pub applied: Vec<MemberProfile>,
    pub complete: bool,
}

fn basis(
    effect: &Effect,
    action: &EffectAction,
    stats: &StatCatalogue,
) -> Option<(NominalBasis, Option<BasisProjection>)> {
    let EffectAction::ModifyStat {
        stat_id,
        operation,
        value,
        stacking_rule,
        cap_policy,
        extra,
    } = action
    else {
        return None;
    };
    if !value.is_finite() {
        return None;
    }
    let change = match operation {
        Operation::AddPercentPoints => *value,
        Operation::ReducePercentPoints => -*value,
        _ => return None,
    };
    let enemy = effect.target.side == Side::Enemy;
    let (_, points, metric) = nominal_components(
        canonical_stat_id(&stat_id.0),
        enemy,
        change,
        crate::defensive::control_rate_reduction(effect, action),
    )?;
    let id = match metric {
        ImpactMetric::DrAirDefensive => NominalBasis::DamageAvoidDefense,
        ImpactMetric::DrAirOffensive => NominalBasis::DamageAvoidOffense,
        ImpactMetric::FinalDamageDefensive => NominalBasis::FinalDamageDefense,
        ImpactMetric::FinalDamageOffensive => NominalBasis::FinalDamageOffense,
        ImpactMetric::AntiControl => NominalBasis::ControlDefense,
        ImpactMetric::HpSurvivability => return None,
    };
    if !extra.is_empty() || !stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE") {
        return Some((id, None));
    }
    let restrictions = crate::strategic::impact::nominal_restrictions(
        stat_id,
        enemy,
        change,
        *cap_policy,
        stats
            .stats
            .iter()
            .find(|s| s.id == *stat_id)
            .and_then(|s| s.normal_cap),
        metric,
    );
    Some((
        id,
        Some(BasisProjection {
            basis_id: id,
            rule_id: "strategic::impact/nominal_components",
            rule_version: 1,
            mechanism: if enemy {
                "CERTIFIED_EQUIVALENT"
            } else {
                "DIRECT"
            },
            signed_nominal_points: points,
            unit: "NOMINAL_PERCENTAGE_POINTS",
            channel: if metric == ImpactMetric::AntiControl {
                "CONTROL"
            } else {
                "DIRECT"
            },
            restrictions,
        }),
    ))
}
fn key_value(term: &PackageTerm, recipient: &str) -> Option<(NumericComparisonKey, f64)> {
    let EffectAction::ModifyStat {
        stat_id,
        operation,
        value,
        stacking_rule,
        cap_policy,
        extra,
    } = &term.raw_action
    else {
        return None;
    };
    Some(if let Some(p) = &term.projection {
        (
            NumericComparisonKey {
                recipient: recipient.into(),
                stat_id: format!("basis:{}", p.basis_id.id()).as_str().into(),
                operation: Operation::AddPercentPoints,
                stacking_rule: Some("ADDITIVE".into()),
                cap_policy: *cap_policy,
                qualifiers: json!({"basis":p.basis_id,"unit":p.unit,"channel":p.channel}),
            },
            p.signed_nominal_points,
        )
    } else {
        (
            NumericComparisonKey {
                recipient: recipient.into(),
                stat_id: canonical_stat_id(&stat_id.0).into(),
                operation: *operation,
                stacking_rule: stacking_rule.clone(),
                cap_policy: *cap_policy,
                qualifiers: json!({"action_metadata":extra}),
            },
            *value,
        )
    })
}
fn provenance(o: &SourceOccurrence, t: &PackageTerm, receiver: Option<FormationMemberId>) -> Value {
    json!({"origin":"NINJA","ninja_id":o.source_actor.character_id,"source_member_id":o.source_member_id,"recipient_member_id":receiver,"own":receiver.map(|r|r==o.source_member_id),"ability":o.ability,"effect_id":o.effect.id,"occurrence_ref":o.occurrence_ref,"contribution_ref":t.contribution_ref,"action_index":t.action_index,"original_action":t.raw_action,"target":o.effect.target,"activation":activation(o).map(|(state,_)|state).unwrap_or("STATIC"),"effect_context":{"trigger":o.effect.trigger,"conditions":o.effect.conditions,"chance":o.effect.chance,"lifetime":o.effect.lifetime,"resolution_timing":o.effect.resolution_timing,"calculation_support":o.effect.calculation_support,"extra":o.effect.extra},"projection":t.projection,"comparison_basis":t.projection.as_ref().map(|p|p.mechanism).unwrap_or("RAW"),"description":o.source_actor.character_id})
}
fn contribute(f: &mut Facts, key: NumericComparisonKey, value: f64, source: Value) {
    let e = LedgerEntry {
        source_id: "comparison".into(),
        source_actor_id: "comparison".into(),
        source_effect_id: None,
        source_piece_id: None,
        actor_id: "comparison".into(),
        stat_id: key.stat_id,
        operation: key.operation,
        value,
        stacking_rule: key.stacking_rule,
        cap_policy: key.cap_policy,
    };
    f.contribute_to(&key.recipient, &e, source, key.qualifiers);
}
// Partial profiles never acquire default traits. OR within sets; AND between dimensions.
pub fn receiver_coverage(
    o: &SourceOccurrence,
    q: &PackageQuery,
    enemy: bool,
) -> (bool, Vec<String>) {
    let t = &o.effect.target;
    let mut residual = vec![];
    macro_rules! dimension {
        ($set:expr,$actual:expr,$label:expr) => {
            if !$set.is_empty() {
                match $actual {
                    Some(v) if !$set.contains(&v) => return (false, vec![]),
                    None => residual.push($label.into()),
                    _ => {}
                }
            }
        };
    }
    if enemy {
        dimension!(
            t.natures,
            q.opponent.and_then(|x| x.nature),
            "opponent Nature"
        );
        dimension!(t.roles, q.opponent.and_then(|x| x.role), "opponent role");
        dimension!(
            t.genders,
            q.opponent.and_then(|x| x.gender),
            "opponent gender"
        );
        if !t.combat_types.is_empty() {
            residual.push("opponent combat type".into());
        }
        if !t.character_ids.is_empty() {
            residual.push("opponent identity".into());
        }
        if !t.character_group_ids.is_empty() {
            residual.push("opponent groups".into());
        }
        if t.is_main_character.is_some() {
            residual.push("opponent Main predicate".into());
        }
    } else {
        if t.side == Side::Self_ && q.nature.is_some_and(|n| n != o.source_actor.nature) {
            return (false, vec![]);
        }
        dimension!(t.natures, q.nature, "Nature");
        dimension!(t.roles, q.role, "role");
        dimension!(t.genders, q.gender, "gender");
        dimension!(t.combat_types, q.combat_type, "combat type");
        dimension!(t.character_ids, q.character_id.clone(), "identity");
        if !t.character_group_ids.is_empty() {
            match &q.character_group_ids {
                Some(groups) if !groups.iter().any(|g| t.character_group_ids.contains(g)) => {
                    return (false, vec![]);
                }
                None => residual.push("groups".into()),
                _ => {}
            }
        }
        if t.is_main_character == Some(true) {
            if q.character_id.is_some() {
                return (false, vec![]);
            }
            residual.push("Main receiver not evaluated".into());
        }
        if t.side == Side::Self_ || t.side == Side::Ally && !t.include_self {
            match &q.character_id {
                Some(id) if (id == &o.source_actor.character_id) != (t.side == Side::Self_) => {
                    return (false, vec![]);
                }
                None => residual.push(if t.side == Side::Self_ {
                    format!("Self: {}", o.source_actor.character_id)
                } else {
                    format!("excluding self: {}", o.source_actor.character_id)
                }),
                _ => {}
            }
        }
    }
    if !t.extra.is_empty() {
        residual.push("unsupported selector".into());
    }
    (true, residual)
}
fn activation(o: &SourceOccurrence) -> Option<(&'static str, String)> {
    if o.effect.trigger != "ALWAYS" {
        return Some(("DYNAMIC_ACTIVATION", o.effect.trigger.clone()));
    }
    if let Some(r) = crate::static_blocker(&o.effect) {
        return Some((
            if matches!(r, "RANKING_SELECTOR" | "RANDOM_SELECTOR") {
                "PENDING_SELECTION"
            } else if matches!(r, "UNSUPPORTED_EXTENSION" | "CALCULATION_SUPPORT_NONE") {
                "UNKNOWN"
            } else {
                "DYNAMIC_ACTIVATION"
            },
            r.into(),
        ));
    }
    let target = &o.effect.target;
    // A bounded ALL selection covering the entire allied pool is already certified
    // by Formation. The opponent roster has no known size in a Package query.
    if target.quantity.is_some()
        && (target.side == Side::Enemy
            || (crate::TargetPolicy { formation: true }).quantity_is_partial(target, 1))
    {
        return Some(("PENDING_SELECTION", "QUANTITY_SELECTION".into()));
    }
    None
}
pub const RAW_ENEMY_POLICY: &str = "raw enemy target; no certified allied basis";
pub fn query_package(
    registry: &[SourceOccurrence],
    query: PackageQuery,
    complete: bool,
) -> PackageProfile {
    let mut facts = Facts::new(Domain::Formation);
    facts.evaluable = complete;
    facts.opponent = query.opponent;
    let mut residual_terms = vec![];
    for o in registry {
        for term in &o.terms {
            let enemy = o.effect.target.side == Side::Enemy;
            let (eligible, mut restrictions) = receiver_coverage(o, &query, enemy);
            if !eligible {
                continue;
            }
            let extra_profile_branch = restrictions.iter().any(|r| {
                matches!(
                    r.as_str(),
                    "Nature"
                        | "role"
                        | "gender"
                        | "combat type"
                        | "identity"
                        | "groups"
                        | "Main receiver not evaluated"
                ) || r.starts_with("Self:")
                    || r.starts_with("excluding self:")
                    || r.starts_with("opponent ")
            });
            let kv = key_value(
                term,
                if enemy && term.projection.is_none() {
                    "ENEMY_POLICY"
                } else {
                    "PACKAGE_RECEIVER"
                },
            )
            .map(|(mut key, value)| {
                if term.projection.is_some() {
                    key.qualifiers["opponent"] = json!(query.opponent);
                }
                (key, value)
            });
            let mut availability = "QUALIFIED";
            if enemy && term.projection.is_none() {
                restrictions.push(RAW_ENEMY_POLICY.into());
            }
            if let Some((state, reason)) = activation(o) {
                availability = state;
                restrictions.push(reason);
            }
            let supported_kind = match &term.raw_action {
                EffectAction::ModifyStat { .. } => true,
                EffectAction::AddImmunity { extra, .. } => extra.is_empty(),
                _ => false,
            };
            if !supported_kind {
                restrictions.push("ACTION_NOT_EVALUATED_STATICALLY".into());
                if activation(o).is_none() {
                    availability = "UNKNOWN";
                }
            }
            if let EffectAction::ModifyStat {
                stat_id,
                extra,
                stacking_rule,
                operation,
                ..
            } = &term.raw_action
                && (!crate::defensive::supported_stat_metadata(stat_id, extra)
                    || !stacking_rule.as_deref().is_none_or(|s| {
                        s == "ADDITIVE"
                            || s == "MULTIPLY_CURRENT" && *operation == Operation::MultiplyCurrent
                    }))
            {
                availability = "UNKNOWN";
                restrictions.push("UNSUPPORTED_STAT_ACTION".into());
            }
            if !restrictions.is_empty() {
                residual_terms.push(QualifiedTerm {
                    contribution_ref: term.contribution_ref.clone(),
                    source: provenance(o, term, None),
                    key: kv.as_ref().map(|x| x.0.clone()),
                    known_value: kv.map(|x| x.1),
                    restrictions,
                    availability,
                    blocks_nature_baseline: availability == "UNKNOWN"
                        && !activation(o).is_some_and(|(state, _)| {
                            matches!(state, "PENDING_SELECTION" | "DYNAMIC_ACTIVATION")
                        })
                        && !extra_profile_branch
                        && matches!(term.raw_action, EffectAction::ModifyStat { .. }),
                });
            } else if let Some((key, value)) = kv {
                contribute(&mut facts, key, value, provenance(o, term, None));
            } else if let EffectAction::AddImmunity {
                mechanic_id,
                value,
                extra,
            } = &term.raw_action
                && extra.is_empty()
            {
                facts.immunities.push(SemanticFact {lineage:term.contribution_ref.clone(),label:mechanic_id.clone(),semantics:json!({"mechanic_id":mechanic_id,"value":value,"provider":o.source_actor.character_id,"target":o.effect.target}),source:provenance(o,term,None),reasons:vec![]});
            }
        }
    }
    PackageProfile {
        query,
        facts,
        residual_terms,
        complete,
        valid: true,
    }
}

/// Consumes one canonical Talents-only evaluation. Never calls a single-Ninja normalizer.
pub fn normalize_formation(
    raw: &FormationEvaluation,
    formation: &ManualFormation,
    stats: &StatCatalogue,
) -> FormationContext {
    let complete = raw.members.iter().all(|m| m.ninja.is_some());
    let mut registry = vec![];
    for m in &raw.members {
        let Some(n) = &m.ninja else {
            continue;
        };
        for (index, (effect, ability)) in n
            .resolved
            .effects
            .iter()
            .zip(&n.resolved.effect_origins)
            .enumerate()
        {
            let reference = format!("member:{}/talent/{index}", m.member_id);
            let mut applied_recipients:Vec<_> = raw.ledger.iter().filter(|c|c.source_member_id==m.member_id && c.entry.source_effect_id.as_ref()==Some(&effect.id)).map(|c|c.recipient_member_id).chain(raw.immunities.iter().filter(|i|i.source_member_id==m.member_id && matches!(&i.source,crate::ninja_build::ContributionSource::Ninja(p) if p.effect_id==effect.id)).map(|i|i.recipient_member_id)).collect();
            applied_recipients.sort();
            applied_recipients.dedup();
            let actors: Vec<_> = raw.members.iter().map(|r| r.actor.clone()).collect();
            let eligible_candidates = crate::target_candidates(&effect.target, &m.actor, &actors)
                .iter()
                .filter_map(|a| {
                    raw.members
                        .iter()
                        .find(|r| r.actor.actor_id == a.actor_id)
                        .map(|r| r.member_id)
                })
                .collect();
            let reasons = raw
                .conditional
                .iter()
                .filter(|c| c.source_member_id == m.member_id && c.effect.id == effect.id)
                .flat_map(|c| c.reasons.clone())
                .collect();
            let terms = effect
                .actions
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    let (related_basis, projection) =
                        basis(effect, a, stats).map_or((None, None), |(id, p)| (Some(id), p));
                    PackageTerm {
                        related_basis,
                        projection,
                        canonical_stat: match a {
                            EffectAction::ModifyStat { stat_id, .. } => {
                                Some(canonical_stat_id(&stat_id.0).into())
                            }
                            _ => None,
                        },
                        contribution_ref: format!("{reference}/action:{i}"),
                        action_index: i,
                        raw_action: a.clone(),
                    }
                })
                .collect();
            registry.push(SourceOccurrence {
                occurrence_ref: reference,
                source_member_id: m.member_id,
                source_actor: m.actor.clone(),
                ability: ability.clone(),
                effect: effect.clone(),
                reasons,
                applied_recipients: if effect.target.side == Side::Enemy {
                    vec![]
                } else {
                    applied_recipients
                },
                basis_recipients: vec![],
                eligible_candidates,
                terms,
            });
        }
    }
    let mut applied = vec![];
    for m in &raw.members {
        let p = &formation
            .member(m.member_id)
            .expect("evaluated member captured")
            .build
            .profile;
        let query = PackageQuery {
            nature: Some(m.actor.nature),
            role: Some(m.actor.role),
            gender: m.actor.gender,
            combat_type: m.actor.combat_type,
            character_id: Some(m.actor.character_id.clone()),
            character_group_ids: Some(m.actor.character_group_ids.clone()),
            opponent: p.opponent,
        };
        let queried = query_package(&registry, query, complete);
        let mut facts = Facts::new(Domain::Formation);
        facts.evaluable = complete;
        facts.opponent = p.opponent;
        // Preserve the canonical ledger exactly. Raw projected stats and the existing CC
        // equivalent are read here for evidence but never added again to the nominal basis.
        let received: Vec<_> = m.received.iter().map(|i| raw.ledger[*i].clone()).collect();
        let mut consumed = std::collections::BTreeSet::new();
        for c in &received {
            let candidates: Vec<_> = registry
                .iter()
                .filter(|o| {
                    o.source_member_id == c.source_member_id
                        && Some(&o.effect.id) == c.entry.source_effect_id.as_ref()
                        && o.effect.trigger == "ALWAYS"
                        && crate::static_blocker(&o.effect).is_none()
                })
                .flat_map(|o| o.terms.iter().map(move |t| (o, t)))
                .collect();
            // Existing CC equivalents are evidence for the same enemy action, not a raw allied
            // action. All other ledger entries bind to one original action occurrence.
            if c.entry.stat_id.0 == "stat:control_resistance"
                && c.entry.operation == Operation::AddPercentPoints
                && c.entry.cap_policy.is_none()
                && candidates.iter().any(|(o, t)| {
                    o.effect.target.side == Side::Enemy
                        && t.projection
                            .as_ref()
                            .is_some_and(|p| p.basis_id == NominalBasis::ControlDefense)
                })
            {
                continue;
            }
            let matched = candidates.iter().find(|(o, t)| {
                !consumed.contains(&t.contribution_ref)
                    && raw_matches(&t.raw_action, &c.entry)
                    && !crate::target_candidates(
                        &o.effect.target,
                        &o.source_actor,
                        std::slice::from_ref(&m.actor),
                    )
                    .is_empty()
            });
            if let Some((o, t)) = matched {
                consumed.insert(t.contribution_ref.clone());
                if t.projection.is_some() {
                    continue;
                }
                let metadata = match &t.raw_action {
                    EffectAction::ModifyStat { extra, .. } => json!(extra),
                    _ => json!({}),
                };
                facts.contribute_to(
                    "SELECTED_MEMBER",
                    &c.entry,
                    provenance(o, t, Some(m.member_id)),
                    json!({"action_metadata":metadata}),
                );
            } else {
                // Unbound evidence is retained conservatively, never stripped of ambiguity.
                let mut source = json!(c.source);
                source["source_member_id"] = json!(c.source_member_id);
                source["recipient_member_id"] = json!(m.member_id);
                source["own"] = json!(c.source_member_id == m.member_id);
                facts.contribute_to(
                    "SELECTED_MEMBER",
                    &c.entry,
                    source,
                    json!({"action_metadata":{"ambiguous_action_metadata":true}}),
                );
            }
        }
        // Nominal projections are references to the common raw registry, once per action.
        for o in &registry {
            let enemy = o.effect.target.side == Side::Enemy;
            let (eligible, residual) = receiver_coverage(o, &queried.query, enemy);
            if !eligible || !residual.is_empty() {
                continue;
            }
            for t in &o.terms {
                if t.projection.is_none() {
                    continue;
                }
                let allowed = if enemy {
                    activation(o).is_none()
                        && (t
                            .projection
                            .as_ref()
                            .is_none_or(|p| p.basis_id != NominalBasis::ControlDefense)
                            || crate::defensive::opponent_is_covered(&o.effect.target, p.opponent))
                } else {
                    o.effect.trigger == "ALWAYS"
                        && crate::static_blocker(&o.effect).is_none()
                        && received.iter().any(|c| {
                            c.source_member_id == o.source_member_id
                                && Some(&o.effect.id) == c.entry.source_effect_id.as_ref()
                                && raw_matches(&t.raw_action, &c.entry)
                        })
                };
                if allowed && let Some((mut key, value)) = key_value(t, "SELECTED_MEMBER") {
                    key.qualifiers["opponent"] = json!(p.opponent);
                    contribute(&mut facts, key, value, provenance(o, t, Some(m.member_id)));
                }
            }
        }
        for i in m.received_immunities.iter().map(|i| &raw.immunities[*i]) {
            let provider = json!(i.source);
            facts.immunities.push(SemanticFact {
                lineage: format!("{:?}/{}", i.source, i.mechanic_id),
                label: i.mechanic_id.clone(),
                semantics: json!({"mechanic_id":i.mechanic_id,"value":i.value,"provider":provider["ninja_id"],"own":i.source_member_id==m.member_id}),
                source: json!({"source_member_id":i.source_member_id,"recipient_member_id":m.member_id,"own":i.source_member_id==m.member_id,"source":provider}),
                reasons: vec![],
            });
        }
        let pending_refs = registry
            .iter()
            .filter(|o| {
                (o.eligible_candidates.contains(&m.member_id)
                    || o.source_member_id == m.member_id
                    || o.effect.target.side == Side::Enemy)
                    && (activation(o).is_some() || !o.reasons.is_empty())
            })
            .map(|o| o.occurrence_ref.clone())
            .collect();
        applied.push(MemberProfile {
            member_id: m.member_id,
            actor: m.actor.clone(),
            facts,
            direct_received_ledger: received,
            pending_refs,
            qualified_terms: queried.residual_terms,
            complete,
        });
    }
    for o in &mut registry {
        o.basis_recipients = applied
            .iter()
            .filter(|m| {
                m.facts.numeric.iter().flat_map(|r| &r.parts).any(|p| {
                    p.source["occurrence_ref"] == o.occurrence_ref
                        && p.source["projection"].is_object()
                })
            })
            .map(|m| m.member_id)
            .collect();
    }
    let package = NATURES
        .iter()
        .map(|n| {
            query_package(
                &registry,
                PackageQuery {
                    nature: Some(*n),
                    ..Default::default()
                },
                complete,
            )
        })
        .collect();
    FormationContext {
        scope: "TALENTS_ONLY",
        source_registry: registry,
        package,
        applied,
        complete,
    }
}

/// The common diff of the determined Nature branch, never a total for arbitrary extra traits.
pub fn package_diff(
    a: &PackageProfile,
    b: &PackageProfile,
) -> Result<Differences, crate::EvaluationError> {
    package_diff_for(a, b, PackageScope::NatureBaseline)
}

pub fn package_diff_for(
    a: &PackageProfile,
    b: &PackageProfile,
    scope: PackageScope,
) -> Result<Differences, crate::EvaluationError> {
    let mut d = diff(&a.facts, &b.facts)?;
    for r in &mut d.numeric {
        let blocked = |profile: &PackageProfile| {
            profile.residual_terms.iter().any(|t| {
                (if scope == PackageScope::NatureBaseline {
                    t.blocks_nature_baseline
                } else {
                    matches!(t.availability, "QUALIFIED" | "UNKNOWN")
                }) && t.key.as_ref().map_or_else(
                    || t.availability == "UNKNOWN" && t.source["target"]["side"] != "ENEMY",
                    |k| k == &r.key,
                )
            })
        };
        let blocked_a = blocked(a);
        let blocked_b = blocked(b);
        if !a.valid || !b.valid || json!(a.query) != json!(b.query) || blocked_a || blocked_b {
            r.delta = None;
            r.reason = Some("KNOWN_SUBTOTAL_BUT_INCOMPLETE".into());
        }
        for (cell, profile, uncertain) in [(&mut r.a, a, blocked_a), (&mut r.b, b, blocked_b)] {
            if profile.valid && !profile.complete && !cell.parts.is_empty() {
                cell.value = cell.parts.iter().map(|p| p.value).sum();
                cell.state = State::Unknown;
            }
            if profile.valid
                && profile.complete
                && scope == PackageScope::NatureBaseline
                && uncertain
            {
                cell.state = State::Unknown;
                // A known partial contribution may be retained, but an unknown absence
                // is never displayed as zero.
                if cell.parts.is_empty() {
                    cell.value = None;
                }
            }
        }
        // Equal totals can still change providers, coverage or direct/equivalent mechanism.
        if r.change == Change::Unchanged
            && (parts_signature(&r.a.parts) != parts_signature(&r.b.parts)
                || residual_signature(a, &r.key) != residual_signature(b, &r.key))
        {
            r.change = Change::Modified;
        }
    }
    Ok(d)
}

fn residual_signature(profile: &PackageProfile, key: &NumericComparisonKey) -> Vec<String> {
    let mut result: Vec<_> = profile
        .residual_terms
        .iter()
        .filter(|t| t.key.as_ref() == Some(key))
        .map(|t| {
            let parts = parts_signature(&[Part {
                value: Some(t.known_value.unwrap_or(0.)),
                source: t.source.clone(),
            }]);
            json!({"source":parts,"availability":t.availability,"restrictions":t.restrictions})
                .to_string()
        })
        .collect();
    result.sort();
    result
}

/// Raw offensive-control policies, compared with the common engine. This is NOT a
/// nominal axis or an allied equivalent: every enemy selector remains its own key.
/// Dynamic/unsupported actions remain residuals and never acquire a static value.
pub fn control_offense_facts(profile: &PackageProfile) -> Facts {
    let mut facts = Facts::new(Domain::Formation);
    facts.evaluable = profile.complete && profile.valid;
    facts.opponent = profile.query.opponent;
    for row in &profile.facts.numeric {
        if row.key.stat_id.0 == "stat:control_rate" {
            facts.numeric.push(row.clone());
        }
    }
    for term in &profile.residual_terms {
        let (Some(key), Some(value)) = (&term.key, term.known_value) else {
            continue;
        };
        if key.stat_id.0 != "stat:control_resistance"
            || key.recipient != "ENEMY_POLICY"
            || term.availability != "QUALIFIED"
        {
            continue;
        }
        let signed = match key.operation {
            Operation::AddPercentPoints => value,
            Operation::ReducePercentPoints => -value,
            _ => continue,
        };
        if signed >= 0. {
            continue;
        }
        let mut key = key.clone();
        key.operation = Operation::AddPercentPoints;
        let mut target = term.source["target"].clone();
        canonical_sets(&mut target);
        key.qualifiers["enemy_coverage"] = target;
        // Magnitude of the offered raw policy, not a claim that this enemy exists.
        key.qualifiers["comparison"] = json!("RAW_ENEMY_POLICY");
        contribute(&mut facts, key, signed, term.source.clone());
    }
    facts
}

pub fn control_offense_diff(
    a: &PackageProfile,
    b: &PackageProfile,
    package: &Differences,
) -> Result<Differences, crate::EvaluationError> {
    let mut result = diff(&control_offense_facts(a), &control_offense_facts(b))?;
    for row in &mut result.numeric {
        if row.key.recipient != "ENEMY_POLICY" {
            // Received Control Rate keeps the Package scope/availability semantics.
            if let Some(original) = package.numeric.iter().find(|r| r.key == row.key) {
                *row = original.clone();
            }
            continue;
        }
        for (profile, cell) in [(a, &mut row.a), (b, &mut row.b)] {
            let uncertain = profile.residual_terms.iter().any(|term| {
                let mut target = term.source["target"].clone();
                canonical_sets(&mut target);
                term.availability == "UNKNOWN"
                    && !matches!(
                        term.source["activation"].as_str(),
                        Some("PENDING_SELECTION" | "DYNAMIC_ACTIVATION")
                    )
                    && term.key.as_ref().is_some_and(|key| {
                        key.recipient == "ENEMY_POLICY" && key.stat_id == row.key.stat_id
                    })
                    && target == row.key.qualifiers["enemy_coverage"]
            });
            if uncertain {
                cell.state = State::Unknown;
                if cell.parts.is_empty() {
                    cell.value = None;
                }
                row.delta = None;
                row.reason = Some("KNOWN_SUBTOTAL_BUT_INCOMPLETE".into());
            }
        }
        if row.change == Change::Unchanged
            && parts_signature(&row.a.parts) != parts_signature(&row.b.parts)
        {
            row.change = Change::Modified;
        }
    }
    Ok(result)
}

/// Semantic provider/coverage identity excludes capture-local IDs and presentation labels.
pub fn parts_signature(parts: &[Part]) -> Vec<String> {
    let mut out: Vec<_> = parts
        .iter()
        .map(|p| {
            let mut source = p.source.clone();
            canonical_sets(&mut source);
            if let Some(o) = source.as_object_mut() {
                for k in [
                    "source_member_id",
                    "recipient_member_id",
                    "occurrence_ref",
                    "contribution_ref",
                    "description",
                    "effect_id",
                ] {
                    o.remove(k);
                }
            }
            json!({"value":p.value,"source":source}).to_string()
        })
        .collect();
    out.sort();
    out
}

fn raw_matches(action: &EffectAction, e: &LedgerEntry) -> bool {
    matches!(action,EffectAction::ModifyStat {stat_id,operation,value,stacking_rule,cap_policy,..} if *stat_id==e.stat_id && *operation==e.operation && *value==e.value && *stacking_rule==e.stacking_rule && *cap_policy==e.cap_policy)
}
