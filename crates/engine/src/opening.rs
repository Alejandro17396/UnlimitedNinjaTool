//! Opening initiative uses the observed PvP speed and the resolved battle auras of both teams.
use super::{Result, formation::formation_actor, resolve_ninja, static_blocker, target_candidates};
use domain::*;
use serde::Serialize;

pub struct OpeningMember<'a> {
    pub member: &'a FormationMember,
    pub ninja: &'a NinjaDefinition,
    pub rival: bool,
}
impl OpeningMember<'_> {
    pub(crate) fn actor(&self) -> Actor {
        let mut actor = formation_actor(
            self.member.member_id,
            self.ninja,
            &self.member.build.profile,
        );
        if self.rival {
            actor.team = "rival".into();
            actor.actor_id = format!("rival:{}", self.member.member_id).as_str().into();
        }
        actor
    }
}

#[derive(Debug, Serialize)]
pub struct SpeedBonus {
    pub source: String,
    pub rival: bool,
    pub effect: EffectId,
    /// Absent if the magnitude or recipient cannot be established at opening.
    pub points: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct OpeningSpeed {
    pub member_id: FormationMemberId,
    pub name: String,
    pub rival: bool,
    pub pvp_speed: Option<u64>,
    pub needs_review: bool,
    pub bonuses: Vec<SpeedBonus>,
    pub speed: Option<f64>,
}

pub fn opening_order(members: &[OpeningMember<'_>]) -> Result<Vec<OpeningSpeed>> {
    let actors: Vec<_> = members.iter().map(OpeningMember::actor).collect();
    let mut rows: Vec<_> = members
        .iter()
        .map(|m| {
            let pvp = m.member.build.pvp.as_ref();
            OpeningSpeed {
                member_id: m.member.member_id,
                name: m.ninja.name.clone(),
                rival: m.rival,
                pvp_speed: pvp.and_then(|p| p.speed),
                needs_review: pvp.is_some_and(|p| p.needs_review),
                bonuses: vec![],
                speed: None,
            }
        })
        .collect();
    for (actor, m) in actors.iter().zip(members) {
        let talent = resolve_ninja(m.ninja, &m.member.build.profile.awakening_stage)?;
        for effect in talent.effects {
            if effect.trigger != "ALWAYS" || effect.target.side == Side::Self_ {
                continue;
            }
            let targets = target_candidates(&effect.target, actor, &actors);
            for action in &effect.actions {
                let EffectAction::ModifyStat {
                    stat_id,
                    operation,
                    value,
                    extra,
                    stacking_rule,
                    cap_policy,
                } = action
                else {
                    continue;
                };
                if stat_id.0 != "stat:speed" {
                    continue;
                }
                let deterministic = static_blocker(&effect).is_none()
                    && extra.is_empty()
                    && cap_policy.is_none()
                    && stacking_rule
                        .as_deref()
                        .is_none_or(|rule| rule == "ADDITIVE")
                    && effect.target.quantity.is_none_or(|n| n >= targets.len());
                let points = match operation {
                    Operation::AddPercentPoints if deterministic => Some(*value),
                    Operation::ReducePercentPoints if deterministic => Some(-value.abs()),
                    _ => None,
                };
                for (row, recipient) in rows.iter_mut().zip(&actors) {
                    if targets.iter().any(|t| t.actor_id == recipient.actor_id) {
                        row.bonuses.push(SpeedBonus {
                            source: m.ninja.name.clone(),
                            rival: m.rival,
                            effect: effect.id.clone(),
                            points,
                        });
                    }
                }
            }
        }
    }
    for row in &mut rows {
        let total: Option<f64> = row.bonuses.iter().map(|b| b.points).sum();
        row.speed = row
            .pvp_speed
            .zip(total)
            .map(|(speed, points)| speed as f64 * (100.0 + points) / 100.0);
    }
    rows.sort_by(|a, b| {
        b.speed
            .partial_cmp(&a.speed)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(rows)
}
