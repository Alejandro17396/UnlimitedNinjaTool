use super::*;

/// Session inputs are scoped to a side: saved formation member IDs are only local IDs.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct BattleOptions {
    /// Net resource changes from actions resolved before the pinned hit, per combatant.
    pub fury_changes: BTreeMap<String, i64>,
    pub solo: bool,
    pub burn_from: Option<String>,
    pub periodic: Vec<PeriodicEvent>,
    pub main_attack_basis: [Option<DamageBasis>; 2],
    pub super_dodge: BTreeSet<String>,
    pub position_interchange: BTreeSet<String>,
    pub allow_negative_defense: bool,
    pub levels: [BTreeMap<Nature, u8>; 2],
    pub current_hp: BTreeMap<String, u64>,
    /// Omitted = automatic, "both" = compare receiving and missing the aura.
    pub recipients: BTreeMap<String, String>,
    /// States active immediately before the pinned hit, keyed by side and member.
    pub effects: BTreeMap<String, Vec<HitEffect>>,
}
#[derive(Deserialize)]
pub struct PeriodicEvent {
    pub caster: String,
    pub label: String,
    pub coefficient: f64,
    pub basis: DamageBasis,
}

#[derive(Deserialize)]
pub struct HitEffect {
    source: String,
    stat: String,
    points: f64,
    #[serde(default)]
    can_exceed_cap: bool,
}

fn boosts(source: Nature, target: Nature) -> bool {
    use Nature::*;
    matches!(
        (source, target),
        (Water, Thunder) | (Thunder, Fire) | (Fire, Earth) | (Earth, Wind) | (Wind, Water)
    )
}
fn counters(source: Nature, target: Nature) -> bool {
    use Nature::*;
    matches!(
        (source, target),
        (Water, Fire) | (Fire, Wind) | (Wind, Thunder) | (Thunder, Earth) | (Earth, Water)
    )
}
impl BattleOptions {
    pub(super) fn dodges_hit(&self, defender: &OpeningMember<'_>) -> bool {
        self.super_dodge.contains(&key(defender))
    }
    pub(super) fn protects_from_skill(&self, defender: &OpeningMember<'_>) -> bool {
        self.position_interchange.contains(&key(defender))
    }
    fn level(&self, m: &OpeningMember<'_>) -> u8 {
        *self.levels[usize::from(m.rival)]
            .get(&m.member.build.profile.nature)
            .unwrap_or(&1)
    }
    pub(super) fn counter(
        &self,
        attacker: &OpeningMember<'_>,
        defender: &OpeningMember<'_>,
    ) -> f64 {
        let a = attacker.member.build.profile.nature;
        let d = defender.member.build.profile.nature;
        let (strong, weak, sign) = if counters(a, d) {
            (attacker, defender, 1.0)
        } else if counters(d, a) {
            (defender, attacker, -1.0)
        } else {
            return 0.0;
        };
        let (s, w) = (self.level(strong), self.level(weak));
        let table = if s >= w {
            [25, 27, 29, 31, 33, 36, 39, 42, 45, 50, 51, 52, 53, 54, 55]
        } else {
            [25, 23, 21, 19, 17, 15, 13, 11, 9, 7, 6, 5, 4, 3, 2]
        };
        sign * f64::from(table[usize::from(s.abs_diff(w))])
    }
}

#[derive(Serialize)]
pub struct BattleState {
    pub members: Vec<BattleMember>,
    pub auras: Vec<RankedAura>,
    pub aid: AidRule,
}
#[derive(Serialize)]
pub struct AidRule {
    pub target_share: f64,
    pub helper_share: f64,
}
#[derive(Serialize)]
pub struct BattleMember {
    pub key: String,
    #[serde(skip)]
    entry_attacks: [Option<f64>; 2],
    pub hp: Option<f64>,
    pub current_hp: Option<f64>,
    pub stats: BTreeMap<&'static str, Option<f64>>,
}
#[derive(Serialize)]
pub struct RankedAura {
    pub key: String,
    pub source: String,
    pub points: f64,
    pub candidates: Vec<String>,
    pub automatic: Option<String>,
    pub recipient: Option<String>,
}
impl BattleMember {
    pub(super) fn entry_attack(&self, fighter: &Fighter<'_>, basis: DamageBasis) -> Option<f64> {
        match basis {
            DamageBasis::PhysicalAttack => self.entry_attacks[0],
            DamageBasis::StrategyAttack => self.entry_attacks[1],
            DamageBasis::PrimaryAttack => {
                self.entry_attacks[usize::from(fighter.actor.combat_type? == CombatType::Genjutsu)]
            }
        }
    }
}
pub(super) fn key(m: &OpeningMember<'_>) -> String {
    format!(
        "{}-{}",
        if m.rival { "rival" } else { "own" },
        m.member.member_id
    )
}

pub(super) fn prepare(
    ctx: &HitContext<'_>,
    actors: &[Actor],
    mods: &mut [Modifiers],
    options: &BattleOptions,
) -> Result<BattleState> {
    if options
        .levels
        .iter()
        .flat_map(|m| m.values())
        .any(|l| !(1..=15).contains(l))
    {
        return Err(invalid("Chakra nature levels must be between 1 and 15"));
    }
    let mut members = Vec::new();
    for (i, m) in ctx.members.iter().enumerate() {
        let mut hp_factor = 1.0;
        for (j, other) in ctx.members.iter().enumerate() {
            if other.rival == m.rival && boosts(actors[j].nature, actors[i].nature) {
                let level = f64::from(options.level(other));
                hp_factor *= 1.0 + (10.0 + level) / 100.0;
                // Attack factors multiply per source for the live stats, hits and entry snapshot.
                mods[i].push(&format!("Chakra · {}", other.ninja.name), &"stat:attack".into(), false, Some(level));
            }
        }
        let pvp = m.member.build.pvp.as_deref();
        let hp = (|| {
            Some(
                (pvp?.hp? as f64
                    * (1.0 + mods[i].sum("hp")? / 100.0).max(0.0)
                    * hp_factor)
                    .round(),
            )
        })();
        let id = key(m);
        members.push(BattleMember {
            current_hp: options.current_hp.get(&id).map(|h| *h as f64).or(hp),
            key: id,
            entry_attacks: [DamageBasis::PhysicalAttack, DamageBasis::StrategyAttack].map(
                |basis| {
                    effective_attack(
                        &Fighter {
                            actor: &actors[i],
                            member: m,
                            mods: &mods[i],
                        },
                        &mods[i],
                        basis,
                    )
                },
            ),
            hp,
            stats: BTreeMap::new(),
        });
    }
    for (i, m) in ctx.members.iter().enumerate() {
        let Some(rule) = main_hp_loss(&m.ninja.id) else {
            continue;
        };
        let (Some(hp), Some(current)) = (members[i].hp, members[i].current_hp) else {
            continue;
        };
        if hp <= 0.0 {
            continue;
        }
        let steps = ((hp - current).clamp(0.0, hp) * 100.0 / (hp * f64::from(rule.step))).floor();
        for (j, other) in ctx.members.iter().enumerate() {
            if i == j || (rule.allies && other.rival == m.rival) {
                for stat in &rule.stats {
                    mods[j].push(
                        &m.ninja.talent.name,
                        &stat.as_str().into(),
                        false,
                        Some(steps * f64::from(rule.points)),
                    );
                }
            }
        }
    }
    let mut groups = BTreeMap::<String, Vec<(usize, usize)>>::new();
    for (i, values) in mods.iter().enumerate() {
        for (j, b) in values.0.iter().enumerate() {
            if let Some((id, _)) = &b.ranked {
                groups.entry(id.clone()).or_default().push((i, j));
            }
        }
    }
    let mut auras = Vec::new();
    for (id, slots) in groups {
        let (i, j) = slots[0];
        let b = &mods[i].0[j];
        let value = b.ranked.as_ref().unwrap().1;
        let source = b.source.clone();
        let candidates: Vec<_> = slots.iter().map(|(i, _)| members[*i].key.clone()).collect();
        let health: Option<Vec<_>> = slots.iter().map(|(i, _)| members[*i].current_hp).collect();
        let automatic = if candidates.len() == 1 {
            Some(candidates[0].clone())
        } else {
            health.and_then(|hp| {
                let min = hp.iter().copied().reduce(f64::min)?;
                let mut minima = hp.iter().enumerate().filter(|(_, v)| **v == min);
                let (index, _) = minima.next()?;
                minima.next().is_none().then(|| candidates[index].clone())
            })
        };
        let recipient = match options.recipients.get(&id) {
            None => automatic.clone(),
            Some(pick) if pick == "both" => None,
            Some(pick) if candidates.contains(pick) => Some(pick.clone()),
            Some(_) => return Err(invalid("Invalid aura recipient")),
        };
        for (i, j) in slots {
            mods[i].0[j].points = recipient
                .as_ref()
                .map(|r| if r == &members[i].key { value } else { 0.0 });
        }
        auras.push(RankedAura {
            key: id,
            source,
            points: value,
            candidates,
            automatic,
            recipient,
        });
    }
    for (actor, member) in mods.iter_mut().zip(&members) {
        if let Some(delta) = options.fury_changes.get(&member.key) {
            actor.push("Fury before hit", &"stat:fury".into(), false, Some(*delta as f64));
        }
        if let Some(effects) = options.effects.get(&member.key) {
            for effect in effects {
                if !effect.points.is_finite() {
                    return Err(invalid("Invalid hit effect"));
                }
                actor.push_with_cap(
                    &effect.source,
                    &effect.stat.as_str().into(),
                    false,
                    Some(effect.points),
                    effect.can_exceed_cap,
                );
            }
        }
    }
    for ((m, actor), mstats) in ctx.members.iter().zip(mods.iter()).zip(&mut members) {
        let p = m.member.build.pvp.as_deref();
        let scaled =
            |base: Option<u64>, keys: &[&str]| Some(base? as f64 * actor.talent_factor(keys)?);
        let rate =
            |base: Option<u64>, k: &str| Some((base? as f64 / 100.0 + actor.sum(k)?).max(0.0));
        mstats.stats = BTreeMap::from([
            (
                "speed_effect_points",
                Some(
                    options
                        .effects
                        .get(&mstats.key)
                        .into_iter()
                        .flatten()
                        .filter(|e| e.stat == "speed")
                        .map(|e| e.points)
                        .sum(),
                ),
            ),
            (
                "physical_attack",
                scaled(
                    p.and_then(|p| p.physical_attack),
                    &["attack", "physical_attack"],
                ),
            ),
            (
                "strategy_attack",
                scaled(
                    p.and_then(|p| p.strategy_attack),
                    &["attack", "strategy_attack"],
                ),
            ),
            (
                "physical_defense",
                scaled(p.and_then(|p| p.physical_defense), &["physical_defense"]),
            ),
            (
                "strategy_defense",
                scaled(p.and_then(|p| p.strategy_defense), &["strategy_defense"]),
            ),
            (
                "damage_rate_bps",
                rate(p.and_then(|p| p.damage_rate_bps), "damage_rate"),
            ),
            (
                "avoid_injury_bps",
                rate(p.and_then(|p| p.avoid_injury_bps), "avoid_injury"),
            ),
            (
                "aid_rate_bps",
                rate(p.and_then(|p| p.aid_rate_bps), "aid_rate"),
            ),
            (
                "counter_rate_bps",
                actor.capped_rate(p.and_then(|p| p.counter_rate_bps), "counter_rate"),
            ),
            ("crit_rate_bps", actor.capped_rate(p.and_then(|p| p.crit_rate_bps), "crit_rate")),
            (
                "punch_rate_bps",
                rate(p.and_then(|p| p.punch_rate_bps), "punch_rate"),
            ),
            (
                "control_resistance_bps",
                rate(
                    p.and_then(|p| p.control_resistance_bps),
                    "control_resistance",
                ),
            ),
            (
                "initial_fury",
                p.and_then(|p| p.initial_fury)
                    .and_then(|v| Some(v as f64 + actor.sum("fury")?)),
            ),
        ]);
    }
    Ok(BattleState { members, auras, aid: AidRule {
        target_share: crate::combat_mechanics::AID_TARGET_SHARE,
        helper_share: crate::combat_mechanics::AID_HELPER_SHARE,
    } })
}
