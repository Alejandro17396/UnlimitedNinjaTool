//! Confirmed local formulas, separate from the static contribution ledger.
//! These primitives do not schedule turns, roll chances or simulate a battle.
use domain::{ActorId, StatusDefinition, StatusMechanic};
use std::collections::BTreeMap;

/// A percentage resistance scales the component received; it never subtracts
/// points from the attacker's coefficient. Negative resistance is vulnerability.
pub fn resisted_component(component: f64, resistance: f64) -> f64 {
    component * (1.0 - resistance / 100.0).max(0.0)
}

/// Bearer-local immunity. The attacker's stored Attack is not modified.
pub fn enemy_attack_against(attack: f64, bearer_immunity: f64) -> f64 {
    resisted_component(attack, bearer_immunity)
}

/// `attack` is the effective primary Attack after Attack Reduction. Normal
/// Physical/Strategy Defense is deliberately not an input to penetration.
pub fn penetration_damage(attack: f64, coefficient: f64, resistance: f64) -> f64 {
    resisted_component(attack * coefficient / 100.0, resistance)
}

/// Raw periodic damage, before the appropriate DoT-specific mitigation. The
/// caller schedules it before the affected actor's action, not immediately.
pub fn dot_damage(attack: f64, coefficient: f64) -> f64 {
    attack * coefficient / 100.0
}

pub fn effective_crit_rate(
    crit: f64,
    counter: f64,
    crit_exceeds_cap: bool,
    counter_exceeds_cap: bool,
) -> f64 {
    let capped = |value: f64, exceeds: bool| {
        if exceeds {
            value.max(0.0)
        } else {
            value.clamp(0.0, 90.0)
        }
    };
    (capped(crit, crit_exceeds_cap) - capped(counter, counter_exceeds_cap)).clamp(0.0, 100.0)
}

#[derive(Debug, PartialEq, Eq)]
pub enum AidError {
    InvalidInput,
    NoEligibleHelper,
    HighestHpTie,
}
pub const AID_TARGET_SHARE: f64 = 0.25;
pub const AID_HELPER_SHARE: f64 = 0.25;

/// Distribution AFTER Aid activated. Eligible allies include the target. HP is
/// absolute HP, not a percentage. A highest-HP tie has no confirmed winner and
/// is returned explicitly instead of choosing an arbitrary actor.
pub fn aid_distribution(
    damage: f64,
    target: &ActorId,
    allies: &[(ActorId, f64)],
) -> Result<BTreeMap<ActorId, f64>, AidError> {
    if !damage.is_finite()
        || damage < 0.0
        || allies.iter().any(|(_, hp)| !hp.is_finite() || *hp < 0.0)
    {
        return Err(AidError::InvalidInput);
    }
    let highest = allies
        .iter()
        .map(|(_, hp)| *hp)
        .max_by(f64::total_cmp)
        .ok_or(AidError::NoEligibleHelper)?;
    let mut helpers = allies.iter().filter(|(_, hp)| *hp == highest);
    let helper = &helpers.next().ok_or(AidError::NoEligibleHelper)?.0;
    if helpers.next().is_some() {
        return Err(AidError::HighestHpTie);
    }
    let mut split = BTreeMap::new();
    *split.entry(target.clone()).or_default() += damage * AID_TARGET_SHARE;
    *split.entry(helper.clone()).or_default() += damage * AID_HELPER_SHARE;
    Ok(split)
}

/// Offensive immunity to Super Dodge bypasses protection; it does not grant
/// Super Dodge to its bearer. Other categorical immunities resist their state.
pub fn bypassed_protection(immunity: &str) -> Option<&'static str> {
    match immunity {
        "mechanic:super_dodge" => Some("status:super_dodge"),
        "mechanic:s_super_dodge" => Some("status:s_super_dodge"),
        _ => None,
    }
}

pub fn status_protects(
    status: &StatusDefinition,
    incoming: &str,
    attacker_immunities: &[String],
) -> bool {
    if attacker_immunities
        .iter()
        .any(|i| bypassed_protection(i) == Some(status.id.as_str()))
    {
        return false;
    }
    status.mechanics.iter().any(|m| match m {
        StatusMechanic::Protection {
            protects_from,
            excludes,
            ..
        } => {
            !excludes.iter().any(|e| e == incoming)
                && protects_from.iter().any(|p| {
                    p == incoming
                        || (p == "INCOMING_DAMAGE"
                            && matches!(
                                incoming,
                                "DIRECT_ENEMY_SKILL_DAMAGE"
                                    | "NORMAL_DAMAGE"
                                    | "S_CRIT"
                                    | "S_BLOCK"
                            ))
                })
        }
        _ => false,
    })
}

/// A state immunity is absolute and independent of the attacker's Control Rate.
pub fn immune_to_status(immunities: &[String], status_id: &str) -> bool {
    let expected = status_id.replacen("status:", "mechanic:", 1);
    bypassed_protection(&expected).is_none() && immunities.contains(&expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formulas_preserve_components_and_bearer_scope() {
        assert_eq!(enemy_attack_against(100.0, 10.0), 90.0);
        assert_eq!(enemy_attack_against(100.0, 0.0), 100.0);
        assert_eq!(penetration_damage(100.0, 50.0, 20.0), 40.0);
        assert_eq!(penetration_damage(80.0, 50.0, 20.0), 32.0);
        assert_eq!(dot_damage(80.0, 50.0), 40.0);
        assert_eq!(effective_crit_rate(90.0, 90.0, false, false), 0.0);
        assert_eq!(effective_crit_rate(120.0, 30.0, false, false), 60.0);
        assert_eq!(effective_crit_rate(120.0, 30.0, true, false), 90.0);
    }
    #[test]
    fn aid_uses_absolute_hp_and_allows_self_aid() {
        let target = ActorId::from("actor:target");
        let helper = ActorId::from("actor:helper");
        let split = aid_distribution(
            100.0,
            &target,
            &[(target.clone(), 400.0), (helper.clone(), 900.0)],
        )
        .unwrap();
        assert_eq!(split[&target], 25.0);
        assert_eq!(split[&helper], 25.0);
        let split = aid_distribution(
            100.0,
            &target,
            &[(target.clone(), 900.0), (helper.clone(), 400.0)],
        )
        .unwrap();
        assert_eq!(split.len(), 1);
        assert_eq!(split[&target], 50.0);
        assert_eq!(
            aid_distribution(100.0, &target, &[(target.clone(), 900.0), (helper, 900.0)]),
            Err(AidError::HighestHpTie)
        );
    }
}
