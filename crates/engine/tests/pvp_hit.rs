use domain::*;
use engine::{
    hit::{self, HitContext},
    opening::OpeningMember,
};
use std::collections::BTreeMap;

const KAKASHI: &str = include_str!(
    "../../../data/intake/2026-11-13-update/package/content/ninja_source_1494300025134518292.json"
);
const NATSU: &str = include_str!(
    "../../../data/intake/2026-11-13-update/package/content/ninja_natsu_dragneel.json"
);
#[test]
fn documented_hyuga_pierce_uses_the_wearers_entry_attack_and_three_targets() {
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    let set: EquipmentSetDefinition = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/content/equipment_set_hyuga.json"
    ))
    .unwrap();
    let ninja: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    let mut attacker = member(&ninja);
    attacker.build.pvp.as_mut().unwrap().strategy_attack = Some(1000);
    let mut slots = serde_json::json!({});
    for piece in set
        .pieces
        .iter()
        .filter(|p| p.weapon_kind.is_none_or(|k| k == WeaponKind::Scroll))
    {
        slots[format!("{:?}", piece.slot).to_lowercase()] =
            serde_json::json!({"set_id":set.id,"piece_id":piece.id,"stage":"BASE"});
    }
    attacker.build.equipment = serde_json::from_value(slots).unwrap();
    let defender = member(&ninja);
    let members = [
        OpeningMember {
            member: &attacker,
            ninja: &ninja,
            rival: false,
        },
        OpeningMember {
            member: &defender,
            ninja: &ninja,
            rival: true,
        },
    ];
    let sets = [&set];
    let ctx = HitContext {
        members: &members,
        equipment: &sets,
        accessories: &[],
        stats: &stats,
    };
    let report = hit::preview(&ctx, attacker.member_id, false, None, &BTreeMap::new()).unwrap();
    let hits: Vec<_> = report.skills[0]
        .components
        .iter()
        .filter(|c| c.kind == hit::HitKind::Pierce)
        .collect();
    assert_eq!(hits.len(), 1);
    assert_eq!((hits[0].quantity, hits[0].coefficient), (Some(3), 40.));
    let target = &hits[0].targets[0];
    assert_eq!(target.damage, Some(target.attack.unwrap() * 0.4));
}
fn member(ninja: &NinjaDefinition) -> FormationMember {
    FormationMember {
        member_id: FormationMemberId(1),
        build: ManualNinjaBuild {
            profile: ProfileNinja {
                character_id: ninja.id.clone(),
                nature: Nature::None,
                awakening_stage: Stage::default(),
                opponent: None,
            },
            pvp: Some(Box::new(PvpStats {
                physical_attack: Some(1000),
                physical_defense: Some(200),
                strategy_defense: Some(300),
                damage_rate_bps: Some(35000),
                avoid_injury_bps: Some(15000),
                initial_fury: Some(120),
                hp: Some(8000),
                ..Default::default()
            })),
            equipment: Default::default(),
            accessories: Default::default(),
        },
    }
}
#[test]
fn position_interchange_protects_only_the_designated_side_and_target_from_skill_damage() {
    let mut ninja: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    ninja.talent.effects.clear();
    let mut normal = ninja.skills[0].clone();
    normal.name = "Normal attack".into();
    normal.awakenings.clear();
    ninja.normal_attack = Some(Box::new(normal));
    let mut attacker = member(&ninja);
    attacker.build.pvp.as_mut().unwrap().strategy_attack = Some(1000);
    let wearer = attacker.clone();
    let mut ally = wearer.clone();
    ally.member_id = FormationMemberId(2);
    let members = [
        OpeningMember {
            member: &attacker,
            ninja: &ninja,
            rival: false,
        },
        OpeningMember {
            member: &wearer,
            ninja: &ninja,
            rival: true,
        },
        OpeningMember {
            member: &ally,
            ninja: &ninja,
            rival: true,
        },
    ];
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    let ctx = HitContext {
        members: &members,
        equipment: &[],
        accessories: &[],
        stats: &stats,
    };
    let mut options: hit::BattleOptions = serde_json::from_value(serde_json::json!({
        "position_interchange":["rival-1"],"current_hp":{"rival-1":4}
    }))
    .unwrap();
    let preview = |rival, options: &hit::BattleOptions| {
        hit::preview_with_options(
            &ctx,
            FormationMemberId(1),
            rival,
            None,
            &BTreeMap::new(),
            Some(options),
        )
        .unwrap()
    };
    for mode in [false, true] {
        options.allow_negative_defense = mode;
        let report = preview(false, &options);
        let targets = &report.skills[0].components[0].targets;
        let protected = targets.iter().find(|r| r.id == 1).unwrap();
        assert_eq!(protected.critical.as_ref().unwrap().damage, Some(5.));
        assert_eq!(
            (protected.damage, protected.hp_after),
            (Some(5.0), Some(0.0))
        );
        assert!(targets.iter().find(|r| r.id == 2).unwrap().damage.unwrap() > 5.0);
        let normal = &report
            .skills
            .iter()
            .find(|s| s.name == "Normal attack")
            .unwrap()
            .components[0]
            .targets;
        assert!(normal.iter().find(|r| r.id == 1).unwrap().damage.unwrap() > 5.0);
        assert!(
            preview(true, &options).skills[0].components[0].targets[0]
                .damage
                .unwrap()
                > 5.0
        );
    }
}
#[test]
fn direct_crit_is_per_recipient_before_shield_and_after_battle_auras() {
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    )).unwrap();
    let mut dealer: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    dealer.talent.effects.clear();
    let mut deidara: NinjaDefinition = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/content/ninja_source_1351944766249500713.json"
    )).unwrap();
    deidara.talent.effects.retain(|e| e.actions.iter().any(|a|
        matches!(a, EffectAction::ModifyStat { stat_id, .. } if stat_id.0 == "stat:crit_rate")
    ));
    let mut ally = member(&deidara);
    ally.member_id = FormationMemberId(2);
    let mut defender = member(&dealer);
    let p = defender.build.pvp.as_mut().unwrap();
    p.counter_rate_bps = Some(9000);
    p.physical_defense = Some(200_000_000);
    p.avoid_injury_bps = Some(10_000);
    let mut other = defender.clone();
    other.member_id = FormationMemberId(2);
    let options = serde_json::from_value(serde_json::json!({"effects":{
        "own-1":[{"stat":"crit_rate","points":10,"source":"ordinary"}],
        "rival-1":[{"stat":"physical_defense_shield","points":60,"source":"shield"},
                   {"stat":"counter_rate","points":-30,"source":"Shikamaru"}]
    }})).unwrap();
    for (nature, reading, expected) in [
        (Nature::Earth, Some(9000), Some(110.)),
        (Nature::Fire, Some(8500), Some(90.)),
        (Nature::Fire, Some(13050), Some(130.5)),
        (Nature::Fire, None, None),
    ] {
        let mut attacker = member(&dealer);
        attacker.build.profile.nature = nature;
        let p = attacker.build.pvp.as_mut().unwrap();
        p.crit_rate_bps = reading;
        p.initial_fury = Some(100);
        p.physical_attack = Some(300_000_000);
        p.damage_rate_bps = Some(20_000);
        let members = [
            OpeningMember { ninja: &dealer, member: &attacker, rival: false },
            OpeningMember { ninja: &deidara, member: &ally, rival: false },
            OpeningMember { ninja: &dealer, member: &defender, rival: true },
            OpeningMember { ninja: &dealer, member: &other, rival: true },
        ];
        let ctx = HitContext { members: &members, equipment: &[], accessories: &[], stats: &stats };
        let report = hit::preview_with_options(&ctx, attacker.member_id, false, Some(hit::TrialHit {
            basis: DamageBasis::PhysicalAttack, coefficient: 100.,
        }), &BTreeMap::new(), Some(&options)).unwrap();
        let sheet = report.battle.as_ref().unwrap().members.iter().find(|m| m.key == "own-1").unwrap();
        assert_eq!(sheet.stats["crit_rate_bps"], expected);
        let targets = &report.skills.last().unwrap().components[0].targets;
        assert_eq!(targets.len(), 2);
        for target in targets {
            let crit = target.critical.as_ref().unwrap();
            let counter = if target.id == 1 { 60. } else { 90. };
            assert_eq!(crit.crit_rate, expected);
            assert_eq!(crit.counter_rate, Some(counter));
            assert_eq!(crit.chance, expected.map(|v| (v-counter).clamp(0.,100.)));
            assert_eq!(crit.before_shield, Some(150_000_000.));
            if target.id == 1 {
                assert_eq!((target.damage, crit.damage), (Some(5.), Some(30_000_000.)));
            } else {
                assert_eq!((target.damage, crit.damage), (Some(100_000_000.), Some(150_000_000.)));
            }
        }
    }
}

#[test]
fn sakura_power_pair_reduces_the_recipients_outgoing_damage() {
    let mut ninja: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    ninja.talent.effects.clear();
    let unit = member(&ninja);
    let members = [false, true].map(|rival| OpeningMember {
        member: &unit,
        ninja: &ninja,
        rival,
    });
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    let ctx = HitContext {
        members: &members,
        equipment: &[],
        accessories: &[],
        stats: &stats,
    };
    let run = |rival, sakura_points| {
        let options: hit::BattleOptions =
            serde_json::from_value(serde_json::json!({"effects":{"own-1":[
                {"source":"Defense buff","stat":"final_damage_reduction","points":40},
                {"source":"Sakura","stat":"final_damage","points":sakura_points}
            ]}}))
            .unwrap();
        let report = hit::preview_with_options(
            &ctx,
            FormationMemberId(1),
            rival,
            Some(hit::TrialHit {
                basis: DamageBasis::PhysicalAttack,
                coefficient: 100.0,
            }),
            &BTreeMap::new(),
            Some(&options),
        )
        .unwrap();
        report.skills.last().unwrap().components[0].targets[0]
            .damage
            .unwrap()
    };
    assert!(run(false, 0) > 5.0);
    assert_eq!(run(false, -25), run(false, 0) * 0.75);
    assert_eq!(run(true, -25), run(true, 0));
}
#[test]
fn negative_defense_mode_applies_only_to_excess_net_ignore_per_target() {
    let mut ninja: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    ninja.talent.effects.clear();
    let mut attacker = member(&ninja);
    attacker.build.pvp.as_mut().unwrap().strategy_attack = Some(1000);
    let defenders: Vec<_> = (1..=4)
        .map(|id| {
            let mut unit = member(&ninja);
            unit.member_id = FormationMemberId(id);
            unit
        })
        .collect();
    let mut members = vec![OpeningMember {
        member: &attacker,
        ninja: &ninja,
        rival: false,
    }];
    members.extend(defenders.iter().map(|member| OpeningMember {
        member,
        ninja: &ninja,
        rival: true,
    }));
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    let ctx = HitContext {
        members: &members,
        equipment: &[],
        accessories: &[],
        stats: &stats,
    };
    let mut options: hit::BattleOptions = serde_json::from_value(serde_json::json!({
        "effects":{
            "own-1":[{"source":"Attacker","stat":"ignore_defense","points":145}],
            "rival-1":[{"source":"Defender","stat":"resistance_to_ignore_defense","points":200}],
            "rival-2":[{"source":"Defender","stat":"resistance_to_ignore_defense","points":110}],
            "rival-3":[{"source":"Defender","stat":"resistance_to_ignore_defense","points":45}],
            "rival-4":[{"source":"Defender","stat":"resistance_to_ignore_defense","points":20}]
        }
    }))
    .unwrap();
    for (basis, base_defense) in [
        (DamageBasis::PhysicalAttack, 200.0),
        (DamageBasis::StrategyAttack, 300.0),
    ] {
        for allow in [false, true] {
            options.allow_negative_defense = allow;
            let report = hit::preview_with_options(
                &ctx,
                attacker.member_id,
                false,
                Some(hit::TrialHit {
                    basis,
                    coefficient: 100.0,
                }),
                &BTreeMap::new(),
                Some(&options),
            )
            .unwrap();
            let hits = &report.skills.last().unwrap().components[0].targets;
            assert_eq!(hits.len(), 4);
            for h in hits {
                let ignored = match h.id {
                    1 => 0.0,
                    2 => 35.0,
                    3 => 100.0,
                    4 if allow => 125.0,
                    4 => 100.0,
                    _ => unreachable!(),
                };
                let defense = base_defense * (1.0 - ignored / 100.0);
                assert_eq!(h.applied_ignore, Some(ignored));
                assert_eq!(h.defense, Some(defense));
                assert_eq!(h.attack, Some(1000.0));
                let damage = (1000.0 - defense) * 2.0 * 1.05;
                assert!((h.damage.unwrap() - damage).abs() < 0.00001);
                assert!((h.hp_after.unwrap() - (8000.0 - damage)).abs() < 0.00001);
            }
        }
    }
}
#[test]
fn fury_before_hit_uses_the_same_resource_for_stats_and_direct_damage() {
    let mut ninja: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    ninja.talent.effects.clear();
    let mut attacker = member(&ninja);
    attacker.build.pvp.as_mut().unwrap().initial_fury = Some(110);
    let defender = member(&ninja);
    let members = [
        OpeningMember { member: &attacker, ninja: &ninja, rival: false },
        OpeningMember { member: &defender, ninja: &ninja, rival: true },
    ];
    let stats = serde_json::from_str(include_str!("../../../data/intake/2026-11-13-update/package/stats.json")).unwrap();
    let ctx = HitContext { members: &members, equipment: &[], accessories: &[], stats: &stats };
    for delta in [0, 30, 60, -30] {
        let options: hit::BattleOptions = serde_json::from_value(serde_json::json!({"fury_changes":{"own-1":delta}})).unwrap();
        let trial = hit::TrialHit { basis: DamageBasis::PhysicalAttack, coefficient: 100. };
        let report = hit::preview_with_options(&ctx, attacker.member_id, false, Some(trial), &BTreeMap::new(), Some(&options)).unwrap();
        let battle = report.battle.unwrap();
        let current = 110. + delta as f64;
        assert_eq!(battle.members[0].stats["initial_fury"], Some(current));
        assert_eq!(battle.members[1].stats["initial_fury"], Some(120.));
        let h = &report.skills.last().unwrap().components[0].targets[0];
        let factor = 1. + (current - 100.).max(0.) / 400.;
        assert_eq!(h.fury, Some(factor));
        assert!((h.damage.unwrap() - 1600. * factor).abs() < 0.00001);
    }
}

#[test]
fn combat_uses_battle_hp_to_assign_avoid_and_keeps_side_local_scenarios() {
    let orochimaru: NinjaDefinition=serde_json::from_str(include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1535242673688944792.json")).unwrap();
    let kyo: NinjaDefinition=serde_json::from_str(include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1351945358875557960.json")).unwrap();
    let hayate: NinjaDefinition=serde_json::from_str(include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1351945614606205018.json")).unwrap();
    let mut support = member(&orochimaru);
    support.build.profile.nature = Nature::Water;
    let mut second_water = member(&hayate);
    second_water.member_id = FormationMemberId(2);
    second_water.build.profile.nature = Nature::Water;
    let mut target = member(&kyo);
    target.member_id = FormationMemberId(3);
    target.build.profile.nature = Nature::Thunder;
    let mut attacker = member(&kyo);
    attacker.build.profile.nature = Nature::Fire;
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    let members = [
        OpeningMember {
            member: &attacker,
            ninja: &kyo,
            rival: false,
        },
        OpeningMember {
            member: &support,
            ninja: &orochimaru,
            rival: true,
        },
        OpeningMember {
            member: &second_water,
            ninja: &hayate,
            rival: true,
        },
        OpeningMember {
            member: &target,
            ninja: &kyo,
            rival: true,
        },
    ];
    let ctx = HitContext {
        members: &members,
        equipment: &[],
        accessories: &[],
        stats: &stats,
    };
    let mut opts = hit::BattleOptions::default();
    opts.current_hp.insert("rival-2".into(), 123);
    let calc = |opts: &hit::BattleOptions, id, rival| {
        hit::preview_with_options(
            &ctx,
            FormationMemberId(id),
            rival,
            None,
            &BTreeMap::new(),
            Some(opts),
        )
        .unwrap()
    };
    let report = calc(&opts, 1, false);
    assert_eq!(report.skills[0].components[0].selection, "ALL");
    let targets = &report.skills[0].components[0].targets;
    assert_eq!(targets.len(), 3);
    assert_eq!(targets[1].hp_before, Some(123.0));
    let battle = report.battle.unwrap();
    let aura = &battle.auras[0];
    assert_eq!(aura.automatic.as_deref(), Some("rival-2"));
    let hp = battle.members[3].hp.unwrap();
    let damage_rate = targets[0].dr.unwrap();
    opts.levels[1].insert(Nature::Water, 15);
    let max = calc(&opts, 1, false);
    let from = &battle.members[3].stats;
    let to = &max.battle.as_ref().unwrap().members[3].stats;
    for stat in ["physical_attack", "strategy_attack"] {
        if let Some(base) = from[stat] {
            assert!((to[stat].unwrap() / base - (1.15_f64 / 1.01).powi(2)).abs() < 0.000001);
        }
    }
    assert!((max.battle.unwrap().members[3].hp.unwrap() / hp - (1.25_f64 / 1.11).powi(2)).abs() < 0.0001);
    assert_eq!(
        max.skills[0].components[0].targets[0].dr.unwrap(),
        damage_rate - 30.0
    );
    opts.recipients.insert(aura.key.clone(), "both".into());
    let both = calc(&opts, 1, false);
    assert!(
        both.skills[0].components[0]
            .targets
            .iter()
            .all(|t| t.damage_cases.is_some())
    );
    opts.recipients.insert(aura.key.clone(), "rival-3".into());
    let manual = calc(&opts, 1, false);
    assert_eq!(
        manual.battle.unwrap().auras[0].recipient.as_deref(),
        Some("rival-3")
    );
    assert_eq!(
        calc(&opts, 2, true).skills[0].components[0].selection,
        "ALL"
    );
}
#[test]
fn swap_defender_keep_strike_and_allow_missing_support_readings() {
    let natsu: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    let danzo:NinjaDefinition=serde_json::from_str(include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1394654274012840076.json")).unwrap();
    let kakashi: NinjaDefinition = serde_json::from_str(KAKASHI).unwrap();
    let mut attacker = member(&natsu);
    attacker.build.pvp.as_mut().unwrap().strategy_attack = Some(5000);
    attacker.build.pvp.as_mut().unwrap().initial_fury = Some(80);
    let sup:NinjaDefinition=serde_json::from_str(include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1459202198096580812.json")).unwrap();
    let mut support = member(&sup);
    support.member_id = FormationMemberId(2);
    support.build.pvp = None;
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    let trial = |ninja: &NinjaDefinition, defense: u64| {
        let mut defender = member(ninja);
        defender.build.pvp.as_mut().unwrap().strategy_defense = Some(defense);
        let members = [
            OpeningMember {
                member: &attacker,
                ninja: &natsu,
                rival: true,
            },
            OpeningMember {
                member: &support,
                ninja: &sup,
                rival: true,
            },
            OpeningMember {
                member: &defender,
                ninja,
                rival: false,
            },
        ];
        let ctx = HitContext {
            members: &members,
            equipment: &[],
            accessories: &[],
            stats: &stats,
        };
        hit::preview(
            &ctx,
            attacker.member_id,
            true,
            None,
            &BTreeMap::from([(defender.member_id, 10000)]),
        )
        .unwrap()
    };
    let first = trial(&danzo, 100);
    let second = trial(&kakashi, 20000);
    let d = &first.skills[0].components[0].targets[0];
    let k = &second.skills[0].components[0].targets[0];
    assert_eq!(d.fury, Some(1.0));
    assert!(d.damage.unwrap() > k.damage.unwrap());
    assert_eq!(k.damage, Some(5.0));
    assert_eq!(k.hp_after, Some(9995.0));
}
#[test]
fn same_member_ids_on_opposite_sides_and_exact_sheet_factors() {
    let mut kakashi: NinjaDefinition = serde_json::from_str(KAKASHI).unwrap();
    let mut natsu: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    kakashi.talent.effects.clear();
    natsu.talent.effects.clear();
    let mut own = member(&kakashi);
    let enemy = member(&natsu);
    let piece = |s: &str| {
        Some(EquipmentSelection {
            set_id: "equipment_set:legendary".into(),
            piece_id: format!("equipment_piece:legendary_{s}").as_str().into(),
            stage: Stage("R2".into()),
        })
    };
    own.build.equipment = ManualEquipmentLoadout {
        weapon: piece("kunai"),
        armor: piece("armor"),
        cloak: piece("cloak"),
        boots: piece("boots"),
        ..Default::default()
    };
    let set: EquipmentSetDefinition = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/content/equipment_set_legendary.json"
    ))
    .unwrap();
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    let members = [
        OpeningMember {
            member: &own,
            ninja: &kakashi,
            rival: false,
        },
        OpeningMember {
            member: &enemy,
            ninja: &natsu,
            rival: true,
        },
    ];
    let ctx = HitContext {
        members: &members,
        equipment: &[&set],
        accessories: &[],
        stats: &stats,
    };
    let report = hit::preview(&ctx, own.member_id, false, None, &BTreeMap::new()).unwrap();
    let parts = &report.skills[0].components;
    assert_eq!(parts.len(), 2);
    let hit = &parts[0].targets[0];
    assert_eq!(hit.attack, Some(1000.0)); // The visible Legendary ATK is already in the reading.
    assert_eq!(hit.final_factor, Some(1.2));
    let active: hit::BattleOptions = serde_json::from_value(serde_json::json!({
        "effects": {
            "own-1": [{"source":"Summoning","stat":"damage_rate","points":-25}],
            "rival-1": [
                {"source":"Armor Break","stat":"physical_defense","points":-30},
                {"source":"Shadow Fang","stat":"physical_defense","points":-30}
            ]
        }
    }))
    .unwrap();
    let with_states = hit::preview_with_options(
        &ctx,
        own.member_id,
        false,
        None,
        &BTreeMap::new(),
        Some(&active),
    )
    .unwrap();
    let adjusted = &with_states.skills[0].components[0].targets[0];
    assert!((adjusted.defense.unwrap() - 98.0).abs() < 0.00001);
    assert_eq!(adjusted.dr, hit.dr.map(|value| value - 25.0));
    assert_ne!(adjusted.damage, hit.damage);
    assert!((hit.damage.unwrap() - (1000.0 - 200.0) * 3.0 * 2.0 * 1.05 * 1.2).abs() < 0.00001);
    assert_eq!(hit.hp_after, Some(8000.0 - hit.damage.unwrap()));
    assert_eq!(parts[1].basis, DamageBasis::StrategyAttack);
    assert_eq!(parts[1].coefficient, 150.0);
    assert!(parts[1].targets[0].missing.contains(&"strategy_attack"));
    assert!(parts[1].targets[0].damage.is_none());
    let reverse = hit::preview(
        &ctx,
        enemy.member_id,
        true,
        None,
        &BTreeMap::from([(own.member_id, 12345)]),
    )
    .unwrap();
    assert_eq!(reverse.skills[0].components[0].coefficient, 330.0);
    assert_eq!(reverse.skills[1].components[0].coefficient, 550.0);
    assert_eq!(reverse.skills[1].components[0].selection, "RANDOM");
    assert_eq!(
        reverse.skills[1].components[0].targets[0].hp_before,
        Some(12345.0)
    );
}

#[test]
fn shield_uses_recipient_role_and_live_defense_before_ignore_and_wearer_resistance() {
    let mut defender: NinjaDefinition = serde_json::from_str(include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1351943486869344297.json")).unwrap();
    defender.talent.effects.retain(|e| e.actions.iter().any(|a|matches!(a,EffectAction::ModifyStat{stat_id,..} if stat_id.0.ends_with("defense_shield"))));
    let mut hayate: NinjaDefinition = serde_json::from_str(include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1351945614606205018.json")).unwrap();
    hayate.talent.effects.clear();
    let mut support: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    support.talent.effects.clear();
    let mut assaulter = member(&defender);
    assaulter.build.pvp.as_mut().unwrap().physical_defense = Some(20_000_000);
    let mut rear = member(&support);
    rear.member_id = FormationMemberId(2);
    rear.build.pvp.as_mut().unwrap().strategy_defense = Some(40_000_000);
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    for (stage, resistance) in [("BASE", 0.), ("AW1", 25.)] {
        let mut dealer = member(&hayate);
        dealer.build.profile.awakening_stage = Stage(stage.into());
        dealer.build.pvp.as_mut().unwrap().physical_attack = Some(200_000_000);
        let members = [
            OpeningMember {
                member: &dealer,
                ninja: &hayate,
                rival: false,
            },
            OpeningMember {
                member: &assaulter,
                ninja: &defender,
                rival: true,
            },
            OpeningMember {
                member: &rear,
                ninja: &support,
                rival: true,
            },
        ];
        let ctx = HitContext {
            members: &members,
            equipment: &[],
            accessories: &[],
            stats: &stats,
        };
        let options =
            serde_json::from_value(serde_json::json!({"allow_negative_defense":true,"effects":{
                "own-1":[{"stat":"ignore_defense","points":150,"source":"test"}],
                "rival-1":[{"stat":"physical_defense","points":-50,"source":"test"}]
            }}))
            .unwrap();
        let report = hit::preview_with_options(
            &ctx,
            FormationMemberId(1),
            false,
            Some(hit::TrialHit {
                basis: DamageBasis::PhysicalAttack,
                coefficient: 100.,
            }),
            &BTreeMap::new(),
            Some(&options),
        )
        .unwrap();
        for (r, base) in report.skills.last().unwrap().components[0]
            .targets
            .iter()
            .zip([10_000_000., 40_000_000.])
        {
            assert_eq!(r.shields.len(), 1);
            let shield = &r.shields[0];
            assert_eq!(
                (shield.percent, shield.resistance, shield.defense),
                (Some(60.), Some(resistance), Some(base))
            );
            assert_eq!(
                r.damage,
                r.before_shield
                    .map(|raw| raw - base * (60. - resistance) / 100.)
            );
            assert!(r.defense.unwrap() < 0.);
        }
    }
}

#[test]
fn izanami_pierces_on_skill_with_six_pieces_and_only_uses_entry_attack() {
    let stats: StatCatalogue = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    let set: EquipmentSetDefinition = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/content/equipment_set_izanami.json"
    ))
    .unwrap();
    let mut ninja: NinjaDefinition = serde_json::from_str(NATSU).unwrap();
    ninja.talent.effects.clear();
    ninja.normal_attack = Some(Box::new(ninja.skills[0].clone()));
    let mut attacker = member(&ninja);
    attacker.build.pvp.as_mut().unwrap().needs_review = true;
    let defender = attacker.clone();
    let mut enemy = ninja.clone();
    let mut ally_aura: Effect = serde_json::from_value(serde_json::json!({
        "id":"aura:attack","trigger":"ALWAYS","resolution_timing":"IMMEDIATE","lifetime":{"type":"WHILE_SOURCE_ACTIVE"},
        "target":{"side":"ALLY","selection":"ALL","include_self":true},"conditions":[],
        "actions":[{"type":"MODIFY_STAT","stat_id":"stat:attack","operation":"ADD_PERCENT_POINTS","value":30}],
        "calculation_support":"FULL"
    })).unwrap();
    ninja.talent.effects.push(ally_aura.clone());
    ally_aura.target.side = Side::Enemy;
    ally_aura.actions = vec![serde_json::from_value(serde_json::json!({
        "type":"MODIFY_STAT","stat_id":"stat:attack","operation":"REDUCE_PERCENT_POINTS","value":30
    })).unwrap()];
    enemy.talent.effects.push(ally_aura);
    let mut load = serde_json::json!({});
    for (i, (slot, piece)) in [
        ("weapon", "scroll"),
        ("headband", "headband"),
        ("armor", "armor"),
        ("cloak", "cloak"),
        ("belt", "belt"),
        ("boots", "boots"),
    ]
    .into_iter()
    .enumerate()
    {
        load[slot] = serde_json::json!({"set_id":"equipment_set:izanami","piece_id":format!("equipment_piece:izanami_{piece}"),"stage":"BASE"});
        attacker.build.equipment = serde_json::from_value(load.clone()).unwrap();
        let members = [
            OpeningMember {
                member: &attacker,
                ninja: &ninja,
                rival: false,
            },
            OpeningMember {
                member: &defender,
                ninja: &enemy,
                rival: true,
            },
        ];
        let sets = [&set];
        let ctx = HitContext {
            members: &members,
            equipment: &sets,
            accessories: &[],
            stats: &stats,
        };
        let options=serde_json::from_value(serde_json::json!({"position_interchange":["rival-1"],"effects":{"own-1":[{"source":"test","stat":"attack","points":100}],"rival-1":[{"source":"test","stat":"physical_defense_shield","points":60}]}})).unwrap();
        let report = hit::preview_with_options(
            &ctx,
            FormationMemberId(1),
            false,
            None,
            &BTreeMap::new(),
            Some(&options),
        )
        .unwrap();
        let pierce: Vec<_> = report.skills[0]
            .components
            .iter()
            .filter(|e| e.kind == hit::HitKind::Pierce)
            .collect();
        if i < 5 {
            assert!(pierce.is_empty());
        } else {
            assert_eq!(pierce.len(), 1);
            let impact = &pierce[0].targets[0];
            // Both recorded auras apply at entry. The later +100% changes only the live attack.
            assert!((impact.attack.unwrap() - 910.).abs() < 1e-8);
            assert!((impact.damage.unwrap() - 455.).abs() < 1e-8);
            let live = &report.battle.as_ref().unwrap().members[0];
            assert!((live.stats["physical_attack"].unwrap() - 1820.).abs() < 1e-8);
            assert_eq!(live.current_hp, Some(8000.));
            assert!(impact.shields.is_empty());
            assert!(
                report
                    .skills
                    .last()
                    .unwrap()
                    .components
                    .iter()
                    .all(|e| e.kind != hit::HitKind::Pierce)
            );
        }
    }
}

#[test]
fn main_burn_uses_primary_attack_at_tick_and_full_absorption_leaves_five() {
    let mut ninja = main_definition(&"main:none".into()).unwrap().clone();
    ninja
        .skills
        .push(main_skill("s-ability-dragon-flame").unwrap().clone());
    let mut caster = member(&ninja);
    caster.member_id = MAIN_MEMBER_ID;
    let mut target = member(&ninja);
    target.build.pvp.as_mut().unwrap().physical_defense = Some(5000);
    let members = [
        OpeningMember {
            member: &caster,
            ninja: &ninja,
            rival: false,
        },
        OpeningMember {
            member: &target,
            ninja: &ninja,
            rival: true,
        },
    ];
    let stats = serde_json::from_str(include_str!(
        "../../../data/intake/2026-11-13-update/package/stats.json"
    ))
    .unwrap();
    let ctx = HitContext {
        members: &members,
        equipment: &[],
        accessories: &[],
        stats: &stats,
    };
    let options=serde_json::from_value(serde_json::json!({"main_attack_basis":["PHYSICAL_ATTACK",null],"burn_from":"own-0","effects":{"own-0":[{"source":"test","stat":"attack","points":50}],"rival-1":[{"source":"test","stat":"physical_defense_shield","points":60}]}})).unwrap();
    let report = hit::preview_with_options(
        &ctx,
        FormationMemberId(1),
        true,
        None,
        &BTreeMap::new(),
        Some(&options),
    )
    .unwrap();
    let tick = report.incoming_burn.unwrap().target;
    assert_eq!(
        (tick.attack, tick.before_shield, tick.damage, tick.hp_after),
        (Some(1500.), Some(2100.), Some(5.), Some(7995.))
    );
    let options = serde_json::from_value(serde_json::json!({
        "main_attack_basis": ["PHYSICAL_ATTACK", null],
        "position_interchange": ["rival-1"],
        "periodic": [{"caster":"own-0","label":"Sakura · Incinerate","basis":"PRIMARY_ATTACK","coefficient":120}]
    })).unwrap();
    let report = hit::preview_with_options(
        &ctx,
        FormationMemberId(1),
        true,
        None,
        &BTreeMap::new(),
        Some(&options),
    )
    .unwrap();
    assert!(report.incoming_burn.is_none());
    assert_eq!(report.periodic.len(), 1);
    assert_eq!(report.periodic[0].target.damage, Some(1200.));
}
