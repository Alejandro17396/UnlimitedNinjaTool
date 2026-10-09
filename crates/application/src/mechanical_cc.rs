//! Declarative Mechanical Impact evidence; versioned classification lives in mechanical_cc_policy.
use crate::{AppResult, strategic_discovery::*};
use domain::*;
use engine::strategic::*;
use serde::Serialize;
use std::collections::BTreeSet;

pub const CC_POLICY: &str = "cc-mechanical-application-B-v6-boost-B-v8";
#[derive(Debug, Clone, Serialize)]
pub struct NominalCcRate {
    pub effect_id: String,
    pub action_index: usize,
    pub status_id: String,
    pub base_points: f64,
    pub own_points: f64,
    pub nominal_points: f64,
    pub contributions: Vec<ControlContribution>,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalCcContext {
    pub application_assessment: Option<crate::mechanical_cc_policy::CcAssessment>,
    pub boost_assessment: Option<crate::mechanical_cc_policy::CcAssessment>,
    pub boost_feasibility: Option<crate::mechanical_cc_policy::CcFeasibility>,
    pub policy: String,
    pub source_nature: Nature,
    pub application: ControlReport,
    pub own_rates: Vec<NominalCcRate>,
    pub boost: Option<ControlReport>,
    pub recipient_applications: Vec<ControlApplication>,
    pub receiver_stage: Option<Stage>,
    pub boost_points: Option<f64>,
    pub boost_present: bool,
    pub opening_comparison: Option<OpeningComparison>,
    pub documented_boosts: Vec<DocumentedCcBoost>,
}
/// Confirmed normalized documentation that lacks an Effect. Evidence only: it is never a
/// universal shift or a generated catalogue patch. Positive ally resistance is not CC Boost.
#[derive(Debug, Clone, Serialize)]
pub struct DocumentedCcBoost {
    pub stat_id: String,
    pub points: f64,
    pub target: TargetSelector,
    pub source_text: String,
    pub source_locator: String,
    pub message_link: Option<String>,
    pub stage_origin: Stage,
    pub tie_policy: String,
}

fn documented_boosts(n: &NinjaDefinition, signals: &EntitySignals) -> Vec<DocumentedCcBoost> {
    let Some(raw) = n
        .talent
        .extra
        .get("documented_mechanics_json")
        .and_then(|v| v.as_str())
    else {
        return vec![];
    };
    let Ok(rows) = serde_json::from_str::<Vec<serde_json::Value>>(raw) else {
        return vec![];
    };
    let mut result = vec![];
    let mut seen = BTreeSet::new();
    for (row_index, row) in rows.iter().enumerate() {
        if row["section"] != "TALENT"
            || row["trigger"] != "SOURCE_ACTIVE_TALENT"
            || row["normalized_evidence"]["knowledge"] != "ACCUMULATED_CONFIRMED"
            || row["conditions"].as_array().is_none_or(|a| !a.is_empty())
            || row["probabilities"]
                .as_array()
                .is_none_or(|a| !a.is_empty())
            || row["review_items"].as_array().is_none_or(|a| !a.is_empty())
        {
            continue;
        }
        let ranked = &row["targets"]["ranked_selectors"];
        if !ranked.as_array().is_some_and(|a| {
            a.len() == 1 && a[0]["ranking_metric"] == "CC_RESISTANCE" && a[0]["direction"] == "MAX"
        }) {
            continue;
        }
        if ["roles", "nature_union"]
            .iter()
            .any(|k| row["targets"][k].as_array().is_some_and(|a| !a.is_empty()))
        {
            continue;
        }
        let Some(mechanics) = row["normalized_mechanics"].as_array() else {
            continue;
        };
        for (mechanic_index, m) in mechanics.iter().enumerate() {
            if m["kind"] != "STAT_MODIFIERS" {
                continue;
            }
            let Some(modifiers) = m["modifiers"].as_array() else {
                continue;
            };
            for (modifier_index, modifier) in modifiers.iter().enumerate() {
                if modifier["operation"] != "DECREASE"
                    || modifier["unit"] != "SOURCE_PERCENT"
                    || !modifier["concepts"]
                        .as_array()
                        .is_some_and(|c| c.len() == 1 && c[0] == "CC Resistance")
                {
                    continue;
                }
                let Some(segment) = modifier["raw_segment"].as_str() else {
                    continue;
                };
                // This guard associates the already normalized modifier with the enemy clause,
                // rather than interpreting the ENEMY_AND_ALLY union as a universal modifier.
                if !segment.to_ascii_lowercase().contains("enemy") {
                    continue;
                }
                let Some(points) = modifier["source_percent"]
                    .as_f64()
                    .filter(|p| p.is_finite() && *p > 0.)
                else {
                    continue;
                };
                let text = row["raw_English"].as_str().unwrap_or(segment);
                if signals.atoms.iter().any(|a| {
                    a.axis == Axis::EnemyCcResDown
                        && a.provenance
                            .source_text
                            .as_deref()
                            .is_some_and(|s| s == text || s.contains(segment))
                }) {
                    continue;
                }
                if !seen.insert((text.to_string(), points.to_bits())) {
                    continue;
                }
                let target:TargetSelector=serde_json::from_value(serde_json::json!({"side":"ENEMY","selection":"HIGHEST","quantity":1,"ranking_key":"stat:control_resistance"})).expect("fixed documented selector");
                result.push(DocumentedCcBoost {stat_id:"stat:control_resistance".into(),points,target,source_text:text.into(),source_locator:format!("talent.documented_mechanics_json/{row_index}/normalized_mechanics/{mechanic_index}/modifiers/{modifier_index}"),message_link:row["message_link"].as_str().map(str::to_string),stage_origin:Stage("BASE".into()),tie_policy:"UNKNOWN".into()});
            }
        }
    }
    result
}
#[derive(Debug, Clone, Serialize)]
pub struct RelativeAttribute {
    pub value: f64,
    pub dealer_peers: usize,
    pub dealer_median: f64,
    pub dealer_percentile: f64,
    pub role_peers: usize,
    pub role_median: f64,
    pub role_percentile: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct OpeningComparison {
    pub reference: String,
    pub agility: RelativeAttribute,
    pub growth: RelativeAttribute,
}
fn opening_comparison(index: &DiscoveryIndex, n: &NinjaDefinition) -> Option<OpeningComparison> {
    let own = n.base_attributes.as_ref()?;
    let peers: Vec<_> = index
        .snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(n)
                if index
                    .engine()
                    .signals(&n.id)
                    .is_some_and(|s| s.atoms.iter().any(|a| a.axis == Axis::CcApplication)) =>
            {
                n.base_attributes
                    .as_ref()
                    .map(|a| (n.role, a.agility.value, a.agility.growth))
            }
            _ => None,
        })
        .collect();
    let relative = |value: f64, growth: bool| {
        let mut all: Vec<_> = peers
            .iter()
            .map(|p| if growth { p.2 } else { p.1 })
            .collect();
        let mut role: Vec<_> = peers
            .iter()
            .filter(|p| p.0 == n.role)
            .map(|p| if growth { p.2 } else { p.1 })
            .collect();
        all.sort_by(f64::total_cmp);
        role.sort_by(f64::total_cmp);
        RelativeAttribute {
            value,
            dealer_peers: all.len(),
            dealer_median: quantile(&all, 0.5),
            dealer_percentile: mid_rank(value, &all),
            role_peers: role.len(),
            role_median: quantile(&role, 0.5),
            role_percentile: mid_rank(value, &role),
        }
    };
    Some(OpeningComparison {
        reference:
            "Active MAX CC dealers; same-role subgroup. Agility and growth only, never final Speed."
                .into(),
        agility: relative(own.agility.value, false),
        growth: relative(own.agility.growth, true),
    })
}

fn definition<'a>(index: &'a DiscoveryIndex, id: &ContentId) -> Option<&'a NinjaDefinition> {
    index.snapshot.contents.iter().find_map(|c| match c {
        Content::NinjaDefinition(n) if n.id == *id => Some(n),
        _ => None,
    })
}
fn points(contributions: &[ControlContribution], status: &str) -> (f64, Vec<ControlContribution>) {
    let mut seen = BTreeSet::new();
    let selected: Vec<_> = contributions
        .iter()
        .filter(|c| {
            if c.compatibility != ControlCompatibility::Applicable || !c.opening {
                return false;
            }
            let Signal::Stat {
                stat_id,
                operation,
                metadata,
                ..
            } = &c.atom.signal
            else {
                return false;
            };
            if !matches!(
                operation,
                Operation::AddPercentPoints | Operation::ReducePercentPoints
            ) || !metadata.is_empty()
                || !c.atom.value.is_some_and(f64::is_finite)
            {
                return false;
            }
            if canonical_stat_id(&stat_id.0) == "stat:seal_resistance" && status != "status:seal" {
                return false;
            }
            seen.insert((
                c.atom.unit.instance(),
                c.atom.provenance.effect_id.clone(),
                c.atom.provenance.action_index,
            ))
        })
        .cloned()
        .collect();
    (
        selected.iter().map(|c| c.atom.value.unwrap().abs()).sum(),
        selected,
    )
}

fn intersects<T: PartialEq>(left: &[T], right: &[T]) -> bool {
    left.is_empty() || right.is_empty() || left.iter().any(|v| right.contains(v))
}
/// Confirm only a possible overlap. Ranked/random selection and unknown enemy context still
/// remain Potential; membership in different groups is not assumed mutually exclusive.
fn can_favour_rate(c: &ControlContribution, apps: &[ControlApplication]) -> bool {
    let stat = c.atom.signal.stat().map(|s| canonical_stat_id(&s.0));
    apps.iter().any(|a| {
        if !matches!(a.attempt.application, CcApplicationMode::RateBased { .. }) {
            return false;
        }
        if stat == Some("stat:disable_resistance") {
            return false;
        } // no confirmed CC identity mapping
        if stat == Some("stat:seal_resistance") && a.status_id != "status:seal" {
            return false;
        }
        let t = &c.atom.recipients.selector;
        t.side != domain::Side::Enemy
            || (intersects(&t.roles, &a.target.roles)
                && intersects(&t.genders, &a.target.genders)
                && intersects(&t.natures, &a.target.natures)
                && intersects(&t.combat_types, &a.target.combat_types)
                && intersects(&t.character_ids, &a.target.character_ids))
    })
}

pub fn context(
    index: &DiscoveryIndex,
    source_id: &ContentId,
    stage: &Stage,
    source_nature: Nature,
    receiver: Option<(&Actor, &Stage)>,
) -> AppResult<MechanicalCcContext> {
    let n = definition(index, source_id).ok_or("CC source must be a Ninja")?;
    let signals = index.signals_at(source_id, stage)?;
    let documented_boosts = documented_boosts(n, &signals);
    let application = control_report(
        &signals,
        Some(n),
        &index.snapshot.stats,
        None,
        Some(source_nature),
    );
    let own_rates = application
        .applications
        .iter()
        .filter_map(|a| {
            let CcApplicationMode::RateBased { base_points } = a.attempt.application else {
                return None;
            };
            let (own_points, contributions) = points(&application.contributions, &a.status_id);
            Some(NominalCcRate {
                effect_id: a.atom.provenance.effect_id.0.clone(),
                action_index: a.atom.provenance.action_index,
                status_id: a.status_id.clone(),
                base_points,
                own_points,
                nominal_points: base_points + own_points,
                contributions,
            })
        })
        .collect();
    let mut boost = None;
    let mut recipient_applications = vec![];
    let mut boost_points = None;
    let mut boost_present = false;
    if let Some((actor, receiver_stage)) = receiver {
        let r = definition(index, &actor.character_id).ok_or("CC receiver must be a Ninja")?;
        let rs = index.signals_at(&r.id, receiver_stage)?;
        let recipient = control_report(
            &rs,
            Some(r),
            &index.snapshot.stats,
            None,
            Some(actor.nature),
        );
        let mut report = control_report(
            &signals,
            Some(n),
            &index.snapshot.stats,
            Some((r, &rs)),
            Some(actor.nature),
        );
        for contribution in &mut report.contributions {
            if contribution.compatibility != ControlCompatibility::DirectOnly
                && !can_favour_rate(contribution, &recipient.applications)
            {
                contribution.compatibility = ControlCompatibility::Incompatible;
            }
        }
        boost_present = (!documented_boosts.is_empty()
            || report.contributions.iter().any(|c| {
                matches!(
                    c.compatibility,
                    ControlCompatibility::Applicable
                        | ControlCompatibility::Conditional
                        | ControlCompatibility::Potential
                )
            }))
            && recipient
                .applications
                .iter()
                .any(|a| matches!(a.attempt.application, CcApplicationMode::RateBased { .. }));
        boost_points = recipient
            .applications
            .iter()
            .filter(|a| matches!(a.attempt.application, CcApplicationMode::RateBased { .. }))
            .map(|a| points(&report.contributions, &a.status_id).0)
            .max_by(f64::total_cmp);
        recipient_applications = recipient.applications;
        boost = Some(report);
    }
    let opening_comparison = if application.dealer {
        opening_comparison(index, n)
    } else {
        None
    };
    Ok(MechanicalCcContext {
        application_assessment: None,
        boost_assessment: None,
        boost_feasibility: None,
        policy: CC_POLICY.into(),
        source_nature,
        application,
        own_rates,
        boost,
        recipient_applications,
        receiver_stage: receiver.map(|(_, stage)| stage.clone()),
        boost_points,
        boost_present,
        opening_comparison,
        documented_boosts,
    })
}

pub(crate) fn receiver_stage(
    index: &DiscoveryIndex,
    id: &ContentId,
    choice: StageChoice,
    current: &CurrentStages,
) -> Option<Stage> {
    let signals = index.engine().signals(id)?;
    match choice {
        StageChoice::Base => signals.available_stages.first().cloned(),
        StageChoice::Max => Some(signals.stage.clone()),
        StageChoice::Current => match current.get(id) {
            Some(CurrentStage::Saved { stage, .. }) if signals.available_stages.contains(stage) => {
                Some(stage.clone())
            }
            _ => None,
        },
    }
}
