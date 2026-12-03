use super::*;

#[derive(Serialize)]
pub struct ShieldLayer {
    pub sources: Vec<String>,
    pub stat: &'static str,
    pub defense: Option<f64>,
    pub percent: Option<f64>,
    pub resistance: Option<f64>,
    pub amount: Option<f64>,
}

#[derive(Serialize)]
pub struct BurnTick {
    pub coefficient: f64,
    pub source: String,
    pub target: TargetHit,
}

pub(super) fn effective_attack(
    fighter: &Fighter<'_>,
    mods: &Modifiers,
    basis: DamageBasis,
) -> Option<f64> {
    let p = fighter.member.member.build.pvp.as_deref()?;
    let strategy = match basis {
        DamageBasis::PhysicalAttack => false,
        DamageBasis::StrategyAttack => true,
        DamageBasis::PrimaryAttack => fighter.actor.combat_type? == CombatType::Genjutsu,
    };
    let (value, key) = if strategy {
        (p.strategy_attack, "strategy_attack")
    } else {
        (p.physical_attack, "physical_attack")
    };
    Some(value? as f64 * mods.talent_factor(&["attack", key])?)
}

pub(super) fn apply_shields(hit: &mut TargetHit, attacker: &Fighter<'_>, defender: &Fighter<'_>) {
    hit.before_shield = hit.damage;
    let p = defender.member.member.build.pvp.as_deref();
    for (shield, stat, base) in [
        (
            "physical_defense_shield",
            "physical_defense",
            p.and_then(|p| p.physical_defense),
        ),
        (
            "strategy_defense_shield",
            "strategy_defense",
            p.and_then(|p| p.strategy_defense),
        ),
    ] {
        let sources: Vec<_> = defender
            .mods
            .0
            .iter()
            .filter(|b| b.stat == shield && b.points != Some(0.0))
            .map(|b| b.source.clone())
            .collect();
        if sources.is_empty() {
            continue;
        }
        let defense = base
            .zip(defender.mods.talent_factor(&[stat]))
            .map(|(d, f)| d as f64 * f);
        let percent = defender.mods.sum(shield);
        let resistance = attacker.mods.sum("defense_shield_resistance");
        let amount = percent.zip(resistance).and_then(|(p, r)| {
            if p == r {
                Some(0.0)
            } else {
                defense.map(|d| d * (p - r) / 100.0)
            }
        });
        if amount.is_none() && !hit.missing.contains(&stat) {
            hit.missing
                .push(if base.is_none() { stat } else { "unresolved" });
        }
        hit.shields.push(ShieldLayer {
            sources,
            stat,
            defense,
            percent,
            resistance,
            amount,
        });
    }
    // The documented resistance subtracts points only against an existing shield.
    // The catalogue has no rule for combining two different talent shield bases.
    let amount = match hit.shields.as_slice() {
        [] => Some(0.0),
        [shield] => shield.amount,
        _ => {
            hit.missing.push("unresolved");
            None
        }
    };
    let after_shield = |raw: Option<f64>| raw.zip(amount).map(|(raw, absorption)| {
        let remaining = raw - absorption;
        if remaining <= 0.0 { 5.0 } else { remaining }
    });
    hit.damage = after_shield(hit.before_shield);
    if let Some(crit) = &mut hit.critical {
        crit.damage = after_shield(crit.before_shield);
    }
}

pub(super) fn secondary_hit(
    strike: &Strike,
    attacker: &Fighter<'_>,
    defender: &Fighter<'_>,
    attack: Option<f64>,
    hp: Option<f64>,
) -> TargetHit {
    let mut hit = TargetHit {
        id: defender.member.member.member_id.0,
        attack,
        hp_before: hp,
        damage: attack.map(|n| n * strike.coefficient / 100.0),
        ..Default::default()
    };
    if attack.is_none() {
        hit.missing.push(match strike.basis {
            DamageBasis::PhysicalAttack => "physical_attack",
            DamageBasis::StrategyAttack => "strategy_attack",
            DamageBasis::PrimaryAttack => "combat_type",
        });
    }
    if strike.kind == HitKind::Burn {
        apply_shields(&mut hit, attacker, defender);
    }
    hit.hp_after = hp
        .zip(hit.damage)
        .map(|(hp, damage)| (hp - damage).max(0.0));
    hit
}
