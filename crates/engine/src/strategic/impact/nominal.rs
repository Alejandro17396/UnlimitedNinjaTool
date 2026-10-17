//! Certified signed layer mapping, shared by Impact and contextual Comparison.
//! `value` is the stat change (REDUCE already negated); CC needs separate certification.
use super::{ImpactComponent, ImpactMetric};

pub fn nominal_components(
    stat: &str,
    enemy: bool,
    value: f64,
    certified_cc: Option<f64>,
) -> Option<(ImpactComponent, f64, ImpactMetric)> {
    use ImpactComponent::*;
    use ImpactMetric::*;
    Some(match (stat, enemy) {
        ("stat:avoid_injury", false) => (ReceivedAir, value, DrAirDefensive),
        ("stat:damage_rate", true) => (EnemyDrSuppression, -value, DrAirDefensive),
        ("stat:damage_rate", false) => (ReceivedDr, value, DrAirOffensive),
        ("stat:avoid_injury", true) => (EnemyAirSuppression, -value, DrAirOffensive),
        ("stat:final_damage_reduction", false) => (ReceivedFdr, value, FinalDamageDefensive),
        ("stat:final_damage", true) => (EnemyFdSuppression, -value, FinalDamageDefensive),
        ("stat:final_damage", false) => (ReceivedFd, value, FinalDamageOffensive),
        ("stat:final_damage_reduction", true) => {
            (EnemyFdrSuppression, -value, FinalDamageOffensive)
        }
        ("stat:control_resistance", false) => (ReceivedCcResistance, value, AntiControl),
        ("stat:control_rate", true) if value < 0.0 => {
            (CertifiedEnemyControlSuppression, certified_cc?, AntiControl)
        }
        ("stat:hp", false) => (ReceivedHp, value, HpSurvivability),
        _ => return None,
    })
}

/// Nominal evidence only; callers never clamp without a baseline.
pub fn nominal_restrictions(
    stat_id: &domain::StatId,
    enemy: bool,
    stat_change: f64,
    policy: Option<domain::CapPolicy>,
    normal_cap: Option<f64>,
    metric: ImpactMetric,
) -> Vec<super::NominalRestriction> {
    use super::NominalRestriction::*;
    let mut out = vec![];
    if matches!(stat_id.0.as_str(), "stat:damage_rate" | "stat:avoid_injury")
        || (stat_id.0 == "stat:final_damage_reduction" && enemy && stat_change < 0.0)
    {
        out.push(StatFloorZero {
            stat_id: stat_id.clone(),
            enemy,
        });
    }
    if let Some(normal_cap) = normal_cap {
        out.push(CatalogueCap {
            stat_id: stat_id.clone(),
            enemy,
            normal_cap,
            policy,
        });
    }
    if metric == ImpactMetric::AntiControl {
        out.push(CcSuccessFormulaUnresolved);
    }
    out
}
