//! Opening hits and their conditional normal criticals. PvP readings include visible self and gear stats.
use super::{equipment_build::BuildContribution, opening::OpeningMember, *};
use serde::Deserialize;
mod battle;
pub(crate) mod gear;
mod mitigation;
pub use battle::{BattleOptions, BattleState};
use mitigation::{BurnTick, ShieldLayer, apply_shields, effective_attack, secondary_hit};

#[derive(Debug, Deserialize)]
pub struct TrialHit {
    pub basis: DamageBasis,
    pub coefficient: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Bonus {
    pub source: String,
    pub stat: String,
    pub points: Option<f64>,
    #[serde(skip)]
    can_exceed_cap: bool,
    #[serde(skip)]
    ranked: Option<(String, f64)>,
}
#[derive(Default, Clone)]
struct Modifiers(Vec<Bonus>);
fn hidden(stat: &str) -> bool {
    matches!(
        stat,
        "physical_defense_shield"
            | "strategy_defense_shield"
            | "defense_shield_resistance"
            | "final_damage"
            | "final_damage_reduction"
            | "ignore_defense"
            | "resistance_to_ignore_defense"
            | "weaken_enemy_attack"
            | "attack_reduction_resistance"
            | "crit_damage"
            | "crit_damage_resistance"
    )
}
fn relevant(stat: &str) -> bool {
    hidden(stat)
        || matches!(
            stat,
            "speed"
                | "hp"
                | "attack"
                | "physical_attack"
                | "strategy_attack"
                | "physical_defense"
                | "strategy_defense"
                | "damage_rate"
                | "avoid_injury"
                | "aid_rate"
                | "counter_rate"
                | "crit_rate"
                | "punch_rate"
                | "control_resistance"
                | "fury"
        )
}
impl Modifiers {
    fn push(&mut self, source: &str, stat: &StatId, in_card: bool, points: Option<f64>) {
        self.push_with_cap(source, stat, in_card, points, false);
    }
    fn push_with_cap(&mut self, source: &str, stat: &StatId, in_card: bool, points: Option<f64>, can_exceed_cap: bool) {
        let key = match stat.0.trim_start_matches("stat:") {
            "crit_resistance" => "counter_rate",
            key => key,
        };
        if relevant(key) && (!in_card || hidden(key)) {
            self.0.push(Bonus {
                source: source.into(),
                stat: key.into(),
                points,
                can_exceed_cap,
                ranked: None,
            });
        }
    }
    fn capped_rate(&self, base: Option<u64>, stat: &str) -> Option<f64> {
        let reading = base? as f64 / 100.0;
        let mut capped_bonus = 0.0;
        let mut adjustment = 0.0;
        for bonus in self.0.iter().filter(|b| b.stat == stat) {
            let points = bonus.points?;
            if points > 0.0 && !bonus.can_exceed_cap {
                capped_bonus += points;
            } else {
                adjustment += points;
            }
        }
        // The card already includes any personal cap breaks. Only ordinary new bonuses use its headroom.
        Some((reading + capped_bonus.min((90.0 - reading).max(0.0)) + adjustment).max(0.0))
    }
    fn sum(&self, key: &str) -> Option<f64> {
        self.0
            .iter()
            .filter(|b| b.stat == key)
            .map(|b| b.points)
            .sum()
    }
    fn talent_factor(&self, keys: &[&str]) -> Option<f64> {
        self.0
            .iter()
            .filter(|b| keys.contains(&b.stat.as_str()))
            .map(|b| b.points.map(|v| (1.0 + v / 100.0).max(0.0)))
            .product()
    }
}
fn points(op: Operation, value: f64) -> Option<f64> {
    match op {
        Operation::AddPercentPoints => Some(value),
        Operation::ReducePercentPoints => Some(-value.abs()),
        _ => None,
    }
}

#[derive(Serialize)]
pub struct HitReport {
    pub battle: Option<BattleState>,
    pub incoming_burn: Option<BurnTick>,
    pub periodic: Vec<BurnTick>,
    pub skills: Vec<HitSkill>,
    pub attacker_bonuses: Vec<Bonus>,
    pub defenders: Vec<Defender>,
}
#[derive(Serialize)]
pub struct Defender {
    pub id: FormationMemberId,
    pub name: String,
    pub bonuses: Vec<Bonus>,
    pub pvp_hp: Option<u64>,
}
#[derive(Serialize)]
pub struct HitSkill {
    pub name: String,
    pub description: String,
    pub components: Vec<Component>,
}
#[derive(Serialize)]
pub struct Component {
    pub kind: HitKind,
    pub source: String,
    pub basis: DamageBasis,
    pub coefficient: f64,
    pub selection: String,
    pub quantity: Option<usize>,
    pub ranking: Option<String>,
    pub targets: Vec<TargetHit>,
}
#[derive(Default, Serialize)]
pub struct TargetHit {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical: Option<CriticalHit>,
    pub damage_cases: Option<[f64; 2]>,
    pub before_shield: Option<f64>,
    pub before_shield_cases: Option<[f64; 2]>,
    pub shields: Vec<ShieldLayer>,
    pub id: u64,
    pub attack: Option<f64>,
    pub defense: Option<f64>,
    pub ignore_defense: Option<f64>,
    pub ignore_resistance: Option<f64>,
    pub applied_ignore: Option<f64>,
    pub dr: Option<f64>,
    pub air: Option<f64>,
    pub fury: Option<f64>,
    pub final_factor: Option<f64>,
    pub damage: Option<f64>,
    pub hp_before: Option<f64>,
    pub hp_after: Option<f64>,
    pub missing: Vec<&'static str>,
}
#[derive(Default, Serialize)]
pub struct CriticalHit {
    pub crit_rate: Option<f64>,
    pub counter_rate: Option<f64>,
    pub chance: Option<f64>,
    pub multiplier: Option<f64>,
    pub before_shield: Option<f64>,
    pub damage: Option<f64>,
    pub damage_cases: Option<[f64; 2]>,
    pub before_shield_cases: Option<[f64; 2]>,
}

pub struct HitContext<'a> {
    pub members: &'a [OpeningMember<'a>],
    pub equipment: &'a [&'a EquipmentSetDefinition],
    pub accessories: &'a [&'a AccessorySetDefinition],
    pub stats: &'a StatCatalogue,
}
fn collect_gear(
    rows: &[BuildContribution],
    actors: &[Actor],
    mods: &mut [Modifiers],
    name: &str,
    set_names: &BTreeMap<&ContentId, &str>,
) {
    for row in rows {
        let e = &row.entry;
        if let Some(i) = actors.iter().position(|a| a.actor_id == e.actor_id) {
            let set = set_names
                .get(&row.source.set_id)
                .copied()
                .unwrap_or(&row.source.set_id.0);
            mods[i].push_with_cap(
                &format!("{name} · {set}"),
                &e.stat_id,
                !row.shared_scope && e.actor_id == e.source_actor_id,
                points(e.operation, e.value),
                e.cap_policy == Some(CapPolicy::CanExceedCap),
            );
        }
    }
}
fn modifiers(
    ctx: &HitContext<'_>,
    actors: &[Actor],
    attacker: usize,
    gear_hits: &mut Vec<Strike>,
) -> Result<Vec<Modifiers>> {
    let mut mods: Vec<_> = actors.iter().map(|_| Modifiers::default()).collect();
    let sets: BTreeMap<&ContentId, &str> = ctx
        .equipment
        .iter()
        .map(|s| (&s.id, s.name.as_str()))
        .chain(ctx.accessories.iter().map(|s| (&s.id, s.name.as_str())))
        .collect();
    for (i, (m, actor)) in ctx.members.iter().zip(actors).enumerate() {
        let build = &m.member.build;
        let resolved = resolve_ninja(m.ninja, &build.profile.awakening_stage)?;
        for e in resolved.effects.iter().filter(|e| e.trigger == "ALWAYS") {
            let recipients = target_candidates(&e.target, actor, actors);
            let applicable = static_blocker(e).is_none()
                && e.target.quantity.is_none_or(|n| n >= recipients.len());
            for (i, recipient) in actors
                .iter()
                .enumerate()
                .filter(|(_, r)| recipients.iter().any(|a| a.actor_id == r.actor_id))
            {
                for action in &e.actions {
                    if let EffectAction::ModifyStat {
                        stat_id,
                        operation,
                        value,
                        extra,
                        stacking_rule,
                        cap_policy,
                        ..
                    } = action
                    {
                        let amount = points(*operation, *value).filter(|_| {
                            applicable
                                && extra.is_empty()
                                && stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE")
                        });
                        mods[i].push_with_cap(
                            &m.ninja.name,
                            stat_id,
                            e.target.side == Side::Self_ && recipient.actor_id == actor.actor_id,
                            amount,
                            *cap_policy == Some(CapPolicy::CanExceedCap),
                        );
                        // Keep the unresolved entry's identity so the combat workspace can
                        // assign this aura after it has calculated every candidate's current HP.
                        if stat_id.0 == "stat:avoid_injury"
                            && e.target.side == Side::Ally
                            && e.target.selection == Selection::Lowest
                            && e.target.quantity == Some(1)
                            && e.target.ranking_key.as_deref() == Some("CURRENT_HP")
                            && static_blocker(e) == Some("RANKING_SELECTOR")
                            && extra.is_empty()
                            && stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE")
                            && let Some(value) = points(*operation, *value)
                        {
                            mods[i].0.last_mut().unwrap().ranked =
                                Some((format!("{}:{}", actor.actor_id, e.id), value));
                        }
                    }
                }
            }
        }
        let eq = equipment_build::evaluate_equipment_build_in(
            &build.equipment,
            ctx.equipment,
            ctx.stats,
            Some(actor),
            Some(actors),
        )?;
        let ac = accessory_build::evaluate_accessory_build_in(
            &build.accessories,
            ctx.accessories,
            ctx.stats,
            Some(actor),
            Some(actors),
        )?;
        if i == attacker {
            let mut add_gear = |id: &ContentId, effects: &[Effect], extra: &Extensions| {
                let name = sets.get(id).copied().unwrap_or(&id.0);
                gear_hits.extend(gear::strikes(name, effects, extra));
            };
            for bonus in &eq.active_bonuses {
                add_gear(&bonus.set_id, &bonus.bonus.effects, &bonus.bonus.extra);
            }
            for pair in &ac.pairs {
                if let (Some(id), Some(bonus)) = (&pair.set_id, &pair.bonus) {
                    add_gear(id, &bonus.effects, &bonus.extra);
                }
            }
            if let (Some(id), Some(bonus)) = (&ac.full_set.set_id, &ac.full_set.bonus) {
                add_gear(id, &bonus.effects, &bonus.extra);
            }
        }
        collect_gear(&eq.ledger, actors, &mut mods, &m.ninja.name, &sets);
        collect_gear(&ac.ledger, actors, &mut mods, &m.ninja.name, &sets);
        for pending in eq
            .conditional_effects
            .iter()
            .chain(&ac.conditional_effects)
            .filter(|g| g.effect.trigger == "ALWAYS")
        {
            let e = &pending.effect;
            if pending.reason == "NO_TARGETS" {
                continue;
            }
            for r in target_candidates(&e.target, actor, actors) {
                let i = actors
                    .iter()
                    .position(|a| a.actor_id == r.actor_id)
                    .unwrap();
                for a in &e.actions {
                    if let EffectAction::ModifyStat { stat_id, .. } = a {
                        mods[i].push(&m.ninja.name, stat_id, e.target.side == Side::Self_, None);
                    }
                }
            }
        }
    }
    Ok(mods)
}

struct Fighter<'a> {
    actor: &'a Actor,
    member: &'a OpeningMember<'a>,
    mods: &'a Modifiers,
}
fn calculate(
    att: &Fighter<'_>,
    def: &Fighter<'_>,
    basis: DamageBasis,
    coef: f64,
    hp: Option<f64>,
    has_nature_boost: bool,
    options: Option<&BattleOptions>,
) -> TargetHit {
    let mut r = TargetHit {
        id: def.member.member.member_id.0,
        ..Default::default()
    };
    let a = att.member.member.build.pvp.as_deref();
    let d = def.member.member.build.pvp.as_deref();
    let strategy = match basis {
        DamageBasis::PhysicalAttack => Some(false),
        DamageBasis::StrategyAttack => Some(true),
        DamageBasis::PrimaryAttack => att.actor.combat_type.map(|t| t == CombatType::Genjutsu),
    };
    let am = att.mods;
    let dm = def.mods;
    r.ignore_defense = am.sum("ignore_defense");
    r.ignore_resistance = dm.sum("resistance_to_ignore_defense");
    r.applied_ignore = r
        .ignore_defense
        .zip(r.ignore_resistance)
        .map(|(ignore, resistance)| {
            let net = (ignore - resistance).max(0.0);
            if options.is_some_and(|o| o.allow_negative_defense) {
                net
            } else {
                net.min(100.0)
            }
        });
    if let Some(strategy) = strategy {
        let (atk, defense, ak, dk) = if strategy {
            (
                a.and_then(|p| p.strategy_attack),
                d.and_then(|p| p.strategy_defense),
                "strategy_attack",
                "strategy_defense",
            )
        } else {
            (
                a.and_then(|p| p.physical_attack),
                d.and_then(|p| p.physical_defense),
                "physical_attack",
                "physical_defense",
            )
        };
        if atk.is_none() {
            r.missing.push(ak)
        }
        if defense.is_none() {
            r.missing.push(dk)
        }
        r.attack = (|| {
            Some(
                atk? as f64
                    * am.talent_factor(&["attack", ak])?
                    * (1.0
                        - (dm.sum("weaken_enemy_attack")?
                            - am.sum("attack_reduction_resistance")?)
                        .max(0.0)
                            / 100.0)
                        .max(0.0),
            )
        })();
        r.defense = (|| {
            Some(defense? as f64 * dm.talent_factor(&[dk])? * (1.0 - r.applied_ignore? / 100.0))
        })();
    } else {
        r.missing.push("combat_type")
    }
    let dr = a.and_then(|p| p.damage_rate_bps);
    let air = d.and_then(|p| p.avoid_injury_bps);
    if dr.is_none() {
        r.missing.push("damage_rate")
    }
    if air.is_none() {
        r.missing.push("avoid_injury")
    }
    let nature_rate = options.map_or(0.0, |o| o.counter(att.member, def.member));
    r.dr = (|| Some((dr? as f64 / 100.0 + am.sum("damage_rate")? + nature_rate).max(0.0)))();
    r.air = (|| Some((air? as f64 / 100.0 + dm.sum("avoid_injury")?).max(0.0)))();
    let fury = a.and_then(|p| p.initial_fury);
    if fury.is_none() {
        r.missing.push("initial_fury")
    }
    r.fury = fury.and_then(|v| Some(1.0 + (v as f64 + am.sum("fury")? - 100.0).max(0.0) / 400.0));
    r.final_factor = (|| {
        Some(
            (1.0 + (am.sum("final_damage")? - dm.sum("final_damage_reduction")?.max(0.0)) / 100.0)
                .max(0.0),
        )
    })();
    r.hp_before = hp.or_else(|| {
        (!has_nature_boost && !dm.0.iter().any(|b| b.stat == "hp"))
            .then(|| d?.hp.map(|v| v as f64))
            .flatten()
    });
    if r.missing.is_empty() {
        r.damage = (|| {
            let value = (r.attack? - r.defense?).max(0.0) * coef / 100.0
                * (r.dr? - r.air?).max(0.0)
                / 100.0
                * r.fury?
                * r.final_factor?;
            Some(value)
        })();
        if r.damage.is_none() {
            r.missing.push("unresolved")
        }
    }
    let crit_rate = am.capped_rate(a.and_then(|p| p.crit_rate_bps), "crit_rate");
    let counter_rate = dm.capped_rate(d.and_then(|p| p.counter_rate_bps), "counter_rate");
    let multiplier = am.sum("crit_damage").zip(dm.sum("crit_damage_resistance"))
        .map(|(bonus, resistance)| (1.5 + (bonus - resistance) / 100.0).max(0.0));
    r.critical = Some(CriticalHit {
        crit_rate,
        counter_rate,
        chance: crit_rate.zip(counter_rate).map(|(c, resist)| (c - resist).clamp(0.0, 100.0)),
        multiplier,
        before_shield: r.damage.zip(multiplier).map(|(base, factor)| base * factor),
        ..Default::default()
    });
    apply_shields(&mut r, att, def);
    r.hp_after = r
        .hp_before
        .zip(r.damage)
        .map(|(hp, hit)| (hp - hit).max(0.0));
    r
}

#[derive(Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HitKind {
    Direct,
    Pierce,
    Burn,
}

#[derive(Clone)]
struct Strike {
    kind: HitKind,
    source: String,
    basis: DamageBasis,
    coefficient: f64,
    selector: TargetSelector,
    conditional_target: bool,
}
fn enemy_selector(selection: Selection, quantity: Option<usize>) -> TargetSelector {
    TargetSelector {
        side: Side::Enemy,
        selection,
        quantity,
        roles: vec![],
        genders: vec![],
        natures: vec![],
        combat_types: vec![],
        character_ids: vec![],
        character_group_ids: vec![],
        include_self: false,
        is_main_character: None,
        ranking_key: None,
        extra: Default::default(),
    }
}
// Older catalogue imports keep reviewed attack components under normalized_mechanics.
fn documented(skill: &Skill) -> Vec<Strike> {
    let rows: Vec<serde_json::Value> = skill
        .extra
        .get("documented_mechanics_json")
        .and_then(|v| v.as_str())
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();
    let mut hits = vec![];
    for row in rows {
        if row["conditions"].as_array().is_some_and(|c| !c.is_empty())
            || row["probabilities"]
                .as_array()
                .is_some_and(|v| !v.is_empty())
        {
            continue;
        }
        for m in row["normalized_mechanics"].as_array().into_iter().flatten() {
            if !matches!(
                m["kind"].as_str(),
                Some("DIRECT_DAMAGE" | "DISTINCT_SEQUENTIAL_SECOND_HIT")
            ) {
                continue;
            }
            let Some(basis) = m
                .get("basis")
                .and_then(|b| serde_json::from_value(b.clone()).ok())
            else {
                continue;
            };
            let Some(coefficient) = m["coefficient_percent"].as_f64().filter(|v| *v > 0.0) else {
                continue;
            };
            let target = m["target"].as_str().or(m["target_selector"].as_str());
            let restrictions = &m["targets"];
            if ["roles", "nature_union", "ranked_selectors"]
                .iter()
                .any(|k| restrictions[k].as_array().is_some_and(|a| !a.is_empty()))
            {
                continue;
            }
            let (selector, conditional_target) = match target {
                Some("ALL_ENEMIES") => (enemy_selector(Selection::All, None), false),
                Some("ONE_RANDOM_ENEMY") => (enemy_selector(Selection::Random, Some(1)), false),
                None | Some("SOURCE_ENEMIES") if restrictions["source_target_side"] == "ENEMY" => {
                    // Confirmed scope for the ambiguous wording in the imported
                    // Orochanagi and Hayate & Yugao skill records.
                    let all = crate::scenario::CORRECTIONS
                        .all_enemy_skills
                        .contains(&skill.id);
                    (enemy_selector(Selection::All, None), !all)
                }
                _ => continue,
            };
            hits.push(Strike {
                kind: HitKind::Direct,
                source: String::new(),
                basis,
                coefficient,
                selector,
                conditional_target,
            });
        }
    }
    hits
}
fn explicit_hits(effects: &[Effect]) -> Vec<Strike> {
    effects
        .iter()
        .filter(|e| {
            e.target.side == Side::Enemy
                && matches!(
                    e.trigger.as_str(),
                    "ON_SKILL" | "ON_NORMAL_ATTACK" | "ON_ATTACK"
                )
                && e.conditions.is_empty()
                && e.chance.is_none_or(|c| c >= 100.0)
                && e.target.extra.is_empty()
                && e.extra.is_empty()
                && matches!(e.resolution_timing.as_str(), "IMMEDIATE" | "AFTER_SKILL")
        })
        .flat_map(|e| {
            e.actions.iter().filter_map(|a| match a {
                EffectAction::DealDamage { payload }
                    if payload.coefficient > 0.0
                        && matches!(
                            payload.damage_type,
                            DamageType::Pierce | DamageType::Normal
                        ) =>
                {
                    Some(Strike {
                        kind: if payload.damage_type == DamageType::Pierce {
                            HitKind::Pierce
                        } else {
                            HitKind::Direct
                        },
                        source: String::new(),
                        basis: payload.basis,
                        coefficient: payload.coefficient,
                        selector: e.target.clone(),
                        conditional_target: false,
                    })
                }
                EffectAction::ApplyStatus { payload }
                    if payload.status_id == "status:burn" && payload.duration_rounds == 1 =>
                {
                    Some(Strike {
                        kind: HitKind::Burn,
                        source: String::new(),
                        basis: DamageBasis::PrimaryAttack,
                        coefficient: payload.magnitude?,
                        selector: e.target.clone(),
                        conditional_target: false,
                    })
                }
                _ => None,
            })
        })
        .collect()
}
fn skill_versions(skill: &Skill, normal: bool) -> Vec<(String, String, Vec<Strike>)> {
    let desc = skill
        .original_text
        .as_ref()
        .map(|t| t.text.clone())
        .unwrap_or_default();
    let mut base = explicit_hits(&skill.effects);
    if !skill.effects.iter().any(|e| {
        e.actions
            .iter()
            .any(|a| matches!(a, EffectAction::DealDamage { payload } if payload.damage_type == DamageType::Normal))
    }) {
        let mut direct = documented(skill);
        if direct.is_empty() {
            for (role, all, conditional_target, coefficient) in crate::scenario::skill_section(&desc,normal)
                .lines().flat_map(|line|line.split(". ")).flat_map(crate::scenario::original_strike) {
                let mut selector=if all { enemy_selector(Selection::All,None) }else{ enemy_selector(Selection::Random,Some(1)) };
                selector.roles.extend(role);
                direct.push(Strike{kind:HitKind::Direct, source:String::new(),basis:DamageBasis::PrimaryAttack,coefficient, selector,conditional_target});
            }
        }
        direct.append(&mut base);
        base = direct
    }
    let mut versions = vec![(skill.name.clone(), desc.clone(), base)];
    let mut effects = skill.effects.clone();
    for awake in &skill.awakenings {
        let supported = awake.operations.iter().all(|op| {
            let AwakeningOperation::PatchSkill { payload } = op else {
                return false;
            };
            let Some(patch) = payload.get("patch") else {
                return false;
            };
            let Some(e) = effects
                .iter_mut()
                .find(|e| Some(e.id.0.as_str()) == patch["effect_id"].as_str())
            else {
                return false;
            };
            let Ok(action @ EffectAction::DealDamage { .. }) =
                serde_json::from_value(patch["action_patch"].clone())
            else {
                return false;
            };
            let Ok(target) = serde_json::from_value(patch["target"].clone()) else {
                return false;
            };
            if e.actions.len() != 1 || !matches!(e.actions[0], EffectAction::DealDamage { .. }) {
                return false;
            }
            e.actions = vec![action];
            e.target = target;
            true
        });
        let name = format!("{} · {}", skill.name, awake.stage.0);
        let text = awake
            .original_text
            .as_ref()
            .map(|t| t.text.clone())
            .unwrap_or_else(|| desc.clone());
        versions.push((
            name,
            text,
            if supported {
                explicit_hits(&effects)
            } else {
                vec![]
            },
        ));
        if !supported {
            break;
        }
    }
    versions
}

pub fn preview(
    ctx: &HitContext<'_>,
    attacker: FormationMemberId,
    rival: bool,
    trial: Option<TrialHit>,
    hp: &BTreeMap<FormationMemberId, u64>,
) -> Result<HitReport> {
    preview_with_options(ctx, attacker, rival, trial, hp, None)
}

pub fn preview_with_options(
    ctx: &HitContext<'_>,
    attacker: FormationMemberId,
    rival: bool,
    trial: Option<TrialHit>,
    hp: &BTreeMap<FormationMemberId, u64>,
    options: Option<&BattleOptions>,
) -> Result<HitReport> {
    let actors: Vec<_> = ctx.members.iter().map(OpeningMember::actor).collect();
    let index = ctx
        .members
        .iter()
        .position(|m| m.rival == rival && m.member.member_id == attacker)
        .ok_or_else(|| invalid("Unknown attacker"))?;
    let mut gear_hits = Vec::new();
    let mut mods = modifiers(ctx, &actors, index, &mut gear_hits)?;
    let entry_mods = mods[index].clone();
    let battle = options
        .map(|settings| battle::prepare(ctx, &actors, &mut mods, settings))
        .transpose()?;
    if options.is_none() && !ctx.members.iter().any(|m| m.rival != rival) {
        return Err(invalid("An opposing member is required"));
    }
    let fighter = |i: usize| Fighter {
        member: &ctx.members[i],
        actor: &actors[i],
        mods: &mods[i],
    };
    let att = fighter(index);
    let ninja = att.member.ninja;
    let mut choices: Vec<_> = ninja
        .skills
        .iter()
        .map(|skill| (skill, true))
        .chain(ninja.normal_attack.as_deref().map(|normal| (normal, false)))
        .flat_map(|(skill, is_skill)| {
            skill_versions(skill, !is_skill)
                .into_iter()
                .map(move |version| (version, is_skill))
        })
        .collect();
    if let Some(trial) = trial {
        if !trial.coefficient.is_finite()
            || !(0.0..=1_000_000.0).contains(&trial.coefficient)
            || trial.coefficient == 0.0
        {
            return Err(invalid("Invalid hit coefficient"));
        }
        choices.push((
            (
                String::new(),
                String::new(),
                vec![Strike {
                    kind: HitKind::Direct,
                    source: String::new(),
                    basis: trial.basis,
                    coefficient: trial.coefficient,
                    selector: enemy_selector(Selection::All, None),
                    conditional_target: true,
                }],
            ),
            true,
        ));
    }
    let skills = choices
        .into_iter()
        .map(|((name, description, mut strikes), is_skill)| {
            if is_skill && !name.is_empty() {
                strikes.extend(gear_hits.iter().cloned());
            }
            let components = strikes
                .into_iter()
                .map(|mut s| {
                    if attacker == MAIN_MEMBER_ID
                        && !name.is_empty()
                        && s.basis == DamageBasis::PrimaryAttack
                    {
                        if let Some(basis) =
                            options.and_then(|o| o.main_attack_basis[usize::from(rival)])
                        {
                            s.basis = basis;
                        }
                    }
                    let candidates = target_candidates(&s.selector, att.actor, &actors);
                    let mut targets: Vec<_> = actors
                        .iter()
                        .enumerate()
                        .filter(|(_, actor)| {
                            candidates.iter().any(|c| c.actor_id == actor.actor_id)
                        })
                        .map(|(i, actor)| {
                            let def = fighter(i);
                            let nature_boost = actors.iter().any(|p| {
                                p.team == actor.team
                                    && matches!(
                                        (p.nature, actor.nature),
                                        (Nature::Water, Nature::Thunder)
                                            | (Nature::Thunder, Nature::Fire)
                                            | (Nature::Fire, Nature::Earth)
                                            | (Nature::Earth, Nature::Wind)
                                            | (Nature::Wind, Nature::Water)
                                    )
                            });
                            let health = battle
                                .as_ref()
                                .and_then(|b| b.members[i].current_hp)
                                .or_else(|| {
                                    hp.get(&def.member.member.member_id).map(|h| *h as f64)
                                });
                            let calc = |d: &Fighter<'_>| {
                                calculate(
                                    &att,
                                    d,
                                    s.basis,
                                    s.coefficient,
                                    health,
                                    battle.is_some() || nature_boost,
                                    options,
                                )
                            };
                            if s.kind != HitKind::Direct {
                                let attack = if s.kind == HitKind::Pierce {
                                    battle
                                        .as_ref()
                                        .and_then(|b| b.members[index].entry_attack(&att, s.basis))
                                        .or_else(|| {
                                            if battle.is_none() {
                                                effective_attack(&att, &entry_mods, s.basis)
                                            } else {
                                                None
                                            }
                                        })
                                } else {
                                    effective_attack(&att, att.mods, s.basis)
                                };
                                return secondary_hit(
                                    &s,
                                    &att,
                                    &def,
                                    attack,
                                    health.or_else(|| {
                                        if battle.is_none() {
                                            def.member
                                                .member
                                                .build
                                                .pvp
                                                .as_deref()?
                                                .hp
                                                .map(|v| v as f64)
                                        } else {
                                            None
                                        }
                                    }),
                                );
                            }
                            let mut hit = calc(&def);
                            // These protections apply only to the direct component.
                            if options.is_some_and(|o| o.dodges_hit(def.member)) {
                                hit.before_shield = None;
                                hit.shields.clear();
                                hit.damage = Some(0.0);
                                if let Some(c) = &mut hit.critical {
                                    c.before_shield = None;
                                    c.damage = Some(0.0);
                                }
                                hit.hp_after = hit.hp_before;
                                hit.missing.clear();
                            } else if is_skill
                                && options.is_some_and(|o| o.protects_from_skill(def.member))
                            {
                                hit.before_shield = None;
                                hit.shields.clear();
                                hit.damage = Some(5.0);
                                if let Some(c) = &mut hit.critical {
                                    c.before_shield = None;
                                    c.damage = Some(5.0);
                                }
                                hit.hp_after = hit.hp_before.map(|hp| (hp - 5.0).max(0.0));
                                hit.missing.clear();
                            } else if battle.is_some() && hit.missing == ["unresolved"] {
                                let mut unresolved = def
                                    .mods
                                    .0
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, b)| b.ranked.is_some() && b.points.is_none());
                                if let Some((slot, b)) = unresolved.next()
                                    && unresolved.next().is_none()
                                {
                                    let mut alternative = def.mods.clone();
                                    let cases = [0.0, b.ranked.as_ref().unwrap().1].map(|v| {
                                        alternative.0[slot].points = Some(v);
                                        calc(&Fighter {
                                            mods: &alternative,
                                            ..def
                                        })
                                    });
                                    if let [Some(a), Some(b)] =
                                        cases.each_ref().map(|h| h.before_shield)
                                    {
                                        hit.before_shield_cases = Some([a, b]);
                                    }
                                    if let Some(c) = &mut hit.critical {
                                        if let [Some(a), Some(b)] = cases.each_ref().map(|h| h.critical.as_ref()?.damage) {
                                            c.damage_cases = Some([a, b]);
                                        }
                                        if let [Some(a), Some(b)] = cases.each_ref().map(|h| h.critical.as_ref()?.before_shield) {
                                            c.before_shield_cases = Some([a, b]);
                                        }
                                    }
                                    if let [Some(a), Some(b)] = cases.map(|h| h.damage) {
                                        hit.damage_cases = Some([a, b]);
                                    }
                                }
                            }
                            hit
                        })
                        .collect();
                    // For a known current-HP ranking retain ties at the cut-off as alternatives.
                    if s.selector.ranking_key.as_deref() == Some("CURRENT_HP")
                        && matches!(s.selector.selection, Selection::Highest | Selection::Lowest)
                        && let Some(n) = s.selector.quantity.filter(|&n| n > 0 && n < targets.len())
                        && let Some(mut health) = targets
                            .iter()
                            .map(|t| t.hp_before)
                            .collect::<Option<Vec<_>>>()
                    {
                        health.sort_by(f64::total_cmp);
                        let highest = s.selector.selection == Selection::Highest;
                        let cutoff = health[if highest { health.len() - n } else { n - 1 }];
                        targets.retain(|t| {
                            t.hp_before
                                .is_some_and(|v| if highest { v >= cutoff } else { v <= cutoff })
                        });
                    }
                    Component {
                        kind: s.kind,
                        source: if s.source.is_empty() {
                            name.clone()
                        } else {
                            s.source
                        },
                        basis: s.basis,
                        coefficient: s.coefficient,
                        selection: if s.conditional_target {
                            "IF_TARGET".into()
                        } else {
                            format!("{:?}", s.selector.selection).to_uppercase()
                        },
                        quantity: s.selector.quantity,
                        ranking: s.selector.ranking_key,
                        targets,
                    }
                })
                .collect();
            HitSkill {
                name,
                description,
                components,
            }
        })
        .collect();
    let incoming_burn = options.and_then(|o| {
        let caster_key = o.burn_from.as_deref()?;
        let caster = ctx
            .members
            .iter()
            .position(|m| m.rival != rival && battle::key(m) == caster_key)?;
        let source = fighter(caster);
        let burn = source
            .member
            .ninja
            .skills
            .iter()
            .flat_map(|skill| explicit_hits(&skill.effects))
            .find(|s| s.kind == HitKind::Burn)?;
        let basis = o.main_attack_basis[usize::from(!rival)].unwrap_or(burn.basis);
        let attack = effective_attack(&source, source.mods, basis);
        let target = secondary_hit(
            &burn,
            &source,
            &att,
            attack,
            battle.as_ref()?.members[index].current_hp,
        );
        Some(BurnTick {
            coefficient: burn.coefficient,
            source: source.member.ninja.name.clone(),
            target,
        })
    });
    let mut periodic = Vec::new();
    if let (Some(o), Some(live)) = (options, battle.as_ref()) {
        for event in &o.periodic {
            if !event.coefficient.is_finite() || event.coefficient < 0. {
                return Err(invalid("Invalid periodic coefficient"));
            }
            let Some(i) = ctx
                .members
                .iter()
                .position(|m| battle::key(m) == event.caster)
            else {
                continue;
            };
            let caster = fighter(i);
            let basis = if caster.member.member.member_id == MAIN_MEMBER_ID {
                o.main_attack_basis[usize::from(caster.member.rival)].unwrap_or(event.basis)
            } else {
                event.basis
            };
            let strike = Strike {
                kind: HitKind::Burn,
                source: event.label.clone(),
                basis,
                coefficient: event.coefficient,
                selector: enemy_selector(Selection::All, None),
                conditional_target: false,
            };
            periodic.push(BurnTick {
                source: event.label.clone(),
                coefficient: event.coefficient,
                target: secondary_hit(
                    &strike,
                    &caster,
                    &att,
                    effective_attack(&caster, caster.mods, basis),
                    live.members[index].current_hp,
                ),
            });
        }
    }
    let defenders = ctx
        .members
        .iter()
        .enumerate()
        .filter(|(_, m)| m.rival != rival)
        .map(|(i, m)| Defender {
            id: m.member.member_id,
            name: m.ninja.name.clone(),
            bonuses: std::mem::take(&mut mods[i].0),
            pvp_hp: m.member.build.pvp.as_ref().and_then(|p| p.hp),
        })
        .collect();
    Ok(HitReport {
        battle,
        incoming_burn,
        periodic,
        skills,
        attacker_bonuses: std::mem::take(&mut mods[index].0),
        defenders,
    })
}
