//! Parser outputs exercised through the actual static engines, not regex-only expectations.
use domain::*;
use engine::{
    defensive::opponent_is_covered,
    formation::*,
    ninja_build::*,
    ninja_filter::*,
    semantic_filter::{Comparator, MatchMode},
    *,
};
use serde_json::json;

fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/intake/package/stats.json")).unwrap()
}
fn catalogue() -> Vec<NinjaDefinition> {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package/content");
    let mut definitions = Vec::new();
    for file in std::fs::read_dir(root).unwrap() {
        let content: Content =
            serde_json::from_slice(&std::fs::read(file.unwrap().path()).unwrap()).unwrap();
        if let Content::NinjaDefinition(n) = content {
            definitions.push(n);
        }
    }
    definitions
}
fn ninja(name: &str) -> NinjaDefinition {
    catalogue().into_iter().find(|n| n.name == name).unwrap()
}
fn profile(n: &NinjaDefinition, opponent: Option<OpponentScope>) -> ProfileNinja {
    ProfileNinja {
        character_id: n.id.clone(),
        awakening_stage: Stage("BASE".into()),
        nature: Nature::Water,
        opponent,
    }
}
fn sum(out: &NinjaEvaluation, stat: &str) -> f64 {
    out.ledger
        .iter()
        .filter(|c| c.entry.stat_id.0 == stat)
        .map(|c| c.entry.value)
        .sum()
}
fn isolated(n: &NinjaDefinition, id: &str) -> NinjaDefinition {
    let mut copy = n.clone();
    copy.id = id.into();
    copy.role = NinjaRole::Support;
    copy.talent.effects.retain(|e| {
        e.actions
            .iter()
            .any(|a| engine::defensive::control_rate_reduction(e, a).is_some())
    });
    copy.talent_awakenings.clear();
    copy.skills.clear();
    copy.normal_attack = None;
    copy
}

#[test]
fn general_enemy_control_rate_is_defensive_without_instantiating_an_enemy_and_never_doubled() {
    for (name, value) in [
        ("Kashin Koji", 25.0),
        ("Orochimaru (Akatsuki)", 25.0),
        ("Hyūga Neji", 30.0),
    ] {
        let n = isolated(&ninja(name), "ninja:isolated");
        for opponent in [
            None,
            Some(OpponentScope {
                gender: None,
                role: Some(NinjaRole::Support),
                nature: Some(Nature::Fire),
            }),
        ] {
            let p = profile(&n, opponent);
            let out = evaluate_ninja(&n, &p, &stats()).unwrap();
            assert_eq!(sum(&out, "stat:control_resistance"), value, "{name}");
            assert_eq!(out.evaluation.defensive_equivalences.len(), 1);
            assert!(out.evaluation.defensive_equivalences[0].universal);
            assert!(out.resolved.effects.iter().any(|e| e.actions.iter().any(|a| matches!(a, EffectAction::ModifyStat {stat_id,value: v,..} if stat_id.0 == "stat:control_rate" && *v == -value))));
            assert_eq!(out.ledger.len(), 1);
        }
    }
}

#[test]
fn restricted_control_reduction_preserves_opponent_role_and_nature_in_builds_and_filters() {
    for (name, hit, miss, value) in [
        (
            "Kurotsuchi",
            OpponentScope {
                gender: None,
                role: Some(NinjaRole::Support),
                nature: None,
            },
            OpponentScope {
                gender: None,
                role: Some(NinjaRole::Assaulter),
                nature: None,
            },
            20.0,
        ),
        (
            "Sakon Ukon",
            OpponentScope {
                gender: None,
                role: None,
                nature: Some(Nature::Wind),
            },
            OpponentScope {
                gender: None,
                role: None,
                nature: Some(Nature::Fire),
            },
            30.0,
        ),
    ] {
        let n = isolated(&ninja(name), "ninja:isolated");
        for (opponent, expected) in [(None, 0.0), (Some(miss), 0.0), (Some(hit), value)] {
            let out = evaluate_ninja(&n, &profile(&n, opponent), &stats()).unwrap();
            assert_eq!(sum(&out, "stat:control_resistance"), expected);
            let evidence = &out.evaluation.defensive_equivalences[0];
            assert!(!evidence.universal);
            assert_eq!(
                opponent_is_covered(&evidence.enemy_target, opponent),
                expected > 0.0
            );
            let query = NinjaSemanticQuery {
                stage: Some(Stage("BASE".into())),
                match_mode: MatchMode::All,
                attributes: vec![],
                immunities: vec![],
                effects: vec![EffectCriterion {
                    target: TargetScope {
                        gender: None,
                        side: Side::Self_,
                        nature: None,
                        opponent,
                    },
                    stat_id: "stat:control_resistance".into(),
                    kind: None,
                    comparator: Comparator::Gte,
                    value,
                }],
            };
            assert_eq!(
                semantic_filter_ninjas(&query, &[&n], &stats()).unwrap()[0].matched,
                expected > 0.0
            );
        }
    }
}

#[test]
fn formation_projects_each_source_once_and_each_recipients_opponent_independently() {
    let source = isolated(&ninja("Kurotsuchi"), "ninja:source");
    let mut ally = isolated(&ninja("Kashin Koji"), "ninja:ally");
    ally.talent.effects.clear();
    let p = profile(
        &source,
        Some(OpponentScope {
            gender: None,
            role: Some(NinjaRole::Support),
            nature: None,
        }),
    );
    let mut q = profile(
        &ally,
        Some(OpponentScope {
            gender: None,
            role: Some(NinjaRole::Assaulter),
            nature: None,
        }),
    );
    for (opponent, expected) in [(q.opponent, 0.0), (p.opponent, 20.0)] {
        q.opponent = opponent;
        let members = [
            FormationMemberInput {
                member_id: FormationMemberId(1),
                ninja: &source,
                profile: &p,
                equipment: None,
                accessories: None,
            },
            FormationMemberInput {
                member_id: FormationMemberId(2),
                ninja: &ally,
                profile: &q,
                equipment: None,
                accessories: None,
            },
        ];
        let out = evaluate_formation(&FormationInput {
            members: &members,
            equipment_sets: &[],
            accessory_sets: &[],
            stats: &stats(),
        })
        .unwrap();
        assert_eq!(out.defensive_equivalences.len(), 1);
        for (member, expected) in [(1, 20.0), (2, expected)] {
            let rows: Vec<_> = out
                .ledger
                .iter()
                .filter(|c| {
                    c.recipient_member_id == FormationMemberId(member)
                        && c.entry.stat_id.0 == "stat:control_resistance"
                })
                .collect();
            assert_eq!(rows.iter().map(|c| c.entry.value).sum::<f64>(), expected);
            assert_eq!(rows.len(), usize::from(expected > 0.0));
        }
    }
}

#[test]
fn shields_add_points_dot_types_are_supported_and_categorical_immunity_is_not_cc_100() {
    let mut n = ninja("Kashin Koji");
    n.talent_awakenings.clear();
    n.skills.clear();
    n.normal_attack = None;
    n.talent.effects = serde_json::from_value(json!([{
        "id":"effect:test", "trigger":"ALWAYS", "resolution_timing":"IMMEDIATE", "lifetime":{"type":"WHILE_SOURCE_ACTIVE"}, "target":{"side":"SELF","selection":"ALL"}, "conditions":[], "actions":[
            {"type":"MODIFY_STAT","stat_id":"stat:physical_defense_shield","operation":"ADD_PERCENT_POINTS","value":200,"stacking_rule":"ADDITIVE"},
            {"type":"MODIFY_STAT","stat_id":"stat:physical_defense_shield","operation":"ADD_PERCENT_POINTS","value":30,"stacking_rule":"ADDITIVE"},
            {"type":"MODIFY_STAT","stat_id":"stat:strategy_defense_shield","operation":"ADD_PERCENT_POINTS","value":40,"stacking_rule":"ADDITIVE"},
            {"type":"MODIFY_STAT","stat_id":"stat:dot_damage","operation":"ADD_PERCENT_POINTS","value":-30,"stacking_rule":"ADDITIVE","dot_types":["status:poison","status:ignite"]},
            {"type":"ADD_IMMUNITY","mechanic_id":"mechanic:charm"}
        ], "calculation_support":"FULL"
    }])).unwrap();
    let out = evaluate_ninja(&n, &profile(&n, None), &stats()).unwrap();
    assert_eq!(sum(&out, "stat:physical_defense_shield"), 230.0);
    assert_eq!(sum(&out, "stat:strategy_defense_shield"), 40.0);
    assert_eq!(sum(&out, "stat:physical_defense"), 0.0);
    assert_eq!(sum(&out, "stat:dot_damage"), -30.0);
    assert_eq!(sum(&out, "stat:control_resistance"), 0.0);
    assert_eq!(out.immunities.len(), 1);
    assert!(
        categorical_immunities(&n, &Stage("BASE".into()))
            .unwrap()
            .contains("mechanic:charm")
    );
    let query = NinjaSemanticQuery {
        stage: None,
        match_mode: MatchMode::All,
        attributes: vec![],
        effects: vec![],
        immunities: vec!["mechanic:charm".into()],
    };
    assert!(semantic_filter_ninjas(&query, &[&n], &stats()).unwrap()[0].matched);
}

#[test]
fn all_81_catalogue_ninjas_and_their_awakening_nature_contexts_evaluate() {
    let ninjas = catalogue();
    assert_eq!(ninjas.len(), 81);
    for n in &ninjas {
        for stage in available_awakening_stages(n).unwrap() {
            for nature in [
                Nature::None,
                Nature::Fire,
                Nature::Water,
                Nature::Earth,
                Nature::Wind,
                Nature::Thunder,
            ] {
                let mut p = profile(n, None);
                p.awakening_stage = stage.clone();
                p.nature = nature;
                let out = evaluate_ninja(n, &p, &stats()).unwrap();
                assert!(
                    out.evaluation.ledger.iter().all(|e| e.value.is_finite()),
                    "{}",
                    n.name
                );
                assert!(
                    out.evaluation
                        .immunities
                        .iter()
                        .all(|i| i.value.is_none_or(f64::is_finite))
                );
            }
        }
    }
}

#[test]
fn real_enemy_targets_keep_literal_control_rate_none_and_dot_damage() {
    for (name, nature, stat, value) in [
        ("Kashin Koji", Nature::Fire, "stat:control_rate", -25.0),
        (
            "Hyakki Sasori",
            Nature::None,
            "stat:control_resistance",
            -20.0,
        ),
        ("Hyakki Sasori", Nature::Fire, "stat:dot_damage", -30.0),
        ("Hyakki Sasori", Nature::Water, "stat:dot_damage", 0.0),
        ("Urashiki Ōtsutsuki", Nature::None, "stat:speed", -5.0),
        ("Urashiki Ōtsutsuki", Nature::Earth, "stat:speed", -5.0),
    ] {
        let n = ninja(name);
        let p = profile(&n, None);
        let own = ninja_actor(&n, &p);
        let mut enemy = own.clone();
        enemy.actor_id = "actor:enemy".into();
        enemy.team = "enemy".into();
        enemy.nature = nature;
        let actors = [own.clone(), enemy];
        let source = [NinjaSource {
            definition: &n,
            actor_id: &own.actor_id,
            stage: &p.awakening_stage,
        }];
        let out = evaluate_static(&EvaluationContext {
            actors: &actors,
            ninjas: &source,
            equipment: &[],
            accessories: &[],
            stats: &stats(),
        })
        .unwrap();
        assert_eq!(
            out.ledger
                .iter()
                .filter(|c| c.actor_id.0 == "actor:enemy" && c.stat_id.0 == stat)
                .map(|c| c.value)
                .sum::<f64>(),
            value,
            "{name} / {nature:?}"
        );
        if name == "Kashin Koji" {
            assert_eq!(
                out.ledger
                    .iter()
                    .filter(
                        |c| c.actor_id == own.actor_id && c.stat_id.0 == "stat:control_resistance"
                    )
                    .map(|c| c.value)
                    .sum::<f64>(),
                25.0
            );
        }
    }
}

fn selected_effects(mut n: NinjaDefinition, keep: impl Fn(&Effect) -> bool) -> NinjaDefinition {
    let stage = available_awakening_stages(&n).unwrap().pop().unwrap();
    n.talent.effects = resolve_ninja(&n, &stage)
        .unwrap()
        .effects
        .into_iter()
        .filter(keep)
        .collect();
    n.talent_awakenings.clear();
    n
}
fn with_recipients(n: &NinjaDefinition, recipients: &[Actor]) -> EvaluationResult {
    let own = ninja_actor(n, &profile(n, None));
    let mut actors = vec![own.clone()];
    actors.extend_from_slice(recipients);
    let stage = Stage("BASE".into());
    evaluate_static(&EvaluationContext {
        actors: &actors,
        ninjas: &[NinjaSource {
            definition: n,
            actor_id: &own.actor_id,
            stage: &stage,
        }],
        equipment: &[],
        accessories: &[],
        stats: &stats(),
    })
    .unwrap()
}
fn recipient_sum(out: &EvaluationResult, actor: &Actor, stat: &str) -> f64 {
    out.ledger
        .iter()
        .filter(|e| e.actor_id == actor.actor_id && e.stat_id.0 == stat)
        .map(|e| e.value)
        .sum()
}

#[test]
fn curated_jinchuriki_reaches_exactly_five_ids_not_excluded_versions() {
    let n = selected_effects(ninja("5-tail Han"), |e| {
        !e.target.character_group_ids.is_empty()
    });
    let names = [
        "1-Tail Gaara",
        "4-Tail Roshi",
        "5-tail Han",
        "Utakata",
        "Kyūbi Minato",
        "7-tail Fuu",
        "Naruto (6-tails mode)",
    ];
    let actors: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let d = ninja(name);
            let mut a = ninja_actor(&d, &profile(&d, None));
            a.actor_id = format!("actor:jinchuriki:{i}").as_str().into();
            a
        })
        .collect();
    let out = with_recipients(&n, &actors);
    for (i, a) in actors.iter().enumerate() {
        assert_eq!(
            recipient_sum(&out, a, "stat:control_resistance"),
            if i < 5 { 20.0 } else { 0.0 },
            "{}",
            names[i]
        );
        assert_eq!(
            recipient_sum(&out, a, "stat:physical_defense"),
            if i < 5 { 40.0 } else { 0.0 }
        );
    }
}

#[test]
fn named_pronouns_keep_exact_target_and_empty_pending_groups_match_nobody() {
    let n = selected_effects(ninja("Awakened Kawaki"), |e| {
        !e.target.character_group_ids.is_empty()
    });
    let mitsuki = ninja("Awakened Mitsuki");
    let a = ninja_actor(&mitsuki, &profile(&mitsuki, None));
    let ordinary = ninja("Mitsuki");
    let b = ninja_actor(&ordinary, &profile(&ordinary, None));
    let out = with_recipients(&n, &[a.clone(), b.clone()]);
    assert_eq!(recipient_sum(&out, &a, "stat:control_resistance"), 10.0);
    assert_eq!(recipient_sum(&out, &a, "stat:damage_rate"), -20.0);
    assert_eq!(recipient_sum(&out, &b, "stat:damage_rate"), 0.0);
    let pending = selected_effects(ninja("Uzumaki Kushina (Summer)"), |e| {
        !e.target.character_group_ids.is_empty()
    });
    let naruto = ninja("Baryon Naruto");
    let target = ninja_actor(&naruto, &profile(&naruto, None));
    assert_eq!(
        recipient_sum(
            &with_recipients(&pending, std::slice::from_ref(&target)),
            &target,
            "stat:control_resistance"
        ),
        0.0
    );
}

#[test]
fn gender_is_structured_and_never_broadened_in_builds_or_filters() {
    let n = selected_effects(ninja("Armored Jiraiya"), |e| !e.target.genders.is_empty());
    let male = ninja("Kashin Koji");
    let a = ninja_actor(&male, &profile(&male, None));
    let female = ninja("Snow Sakura");
    let b = ninja_actor(&female, &profile(&female, None));
    let mut unknown = b.clone();
    unknown.actor_id = "actor:unclassified".into();
    unknown.gender = None;
    let out = with_recipients(&n, &[a.clone(), b.clone(), unknown.clone()]);
    assert_eq!(recipient_sum(&out, &a, "stat:attack"), 25.0);
    assert_eq!(recipient_sum(&out, &b, "stat:attack"), 0.0);
    assert_eq!(recipient_sum(&out, &unknown, "stat:attack"), 0.0);
    let mut query = NinjaSemanticQuery {
        stage: None,
        match_mode: MatchMode::All,
        attributes: vec![],
        immunities: vec![],
        effects: vec![EffectCriterion {
            target: TargetScope {
                gender: Some(Gender::Male),
                ..TargetScope::ALLIES
            },
            stat_id: "stat:attack".into(),
            kind: None,
            comparator: Comparator::Gte,
            value: 25.0,
        }],
    };
    assert!(semantic_filter_ninjas(&query, &[&n], &stats()).unwrap()[0].matched);
    query.effects[0].target = TargetScope::ALLIES;
    assert!(!semantic_filter_ninjas(&query, &[&n], &stats()).unwrap()[0].matched);
    let naruko = selected_effects(ninja("Uzumaki Naruko"), |e| {
        e.source_text
            .as_deref()
            .is_some_and(|s| s.contains("female enemies' speed"))
    });
    let mut enemy = b;
    enemy.team = "enemy".into();
    let out = with_recipients(&naruko, &[enemy.clone()]);
    assert_eq!(recipient_sum(&out, &enemy, "stat:speed"), -5.0);
    assert_eq!(recipient_sum(&out, &enemy, "stat:physical_defense"), 20.0);
}

#[test]
fn permanent_immunity_is_not_chance_gated_by_attacked_event() {
    for (name, state, chance) in [
        ("Kurotsuchi", "mechanic:imprison", 50.0),
        ("Uzumaki Menma", "mechanic:freeze", 30.0),
    ] {
        let n = ninja(name);
        let mut p = profile(&n, None);
        p.awakening_stage = Stage("AW1".into());
        let out = evaluate_ninja(&n, &p, &stats()).unwrap();
        assert!(
            categorical_immunities(&n, &p.awakening_stage)
                .unwrap()
                .contains(state)
        );
        let event = out
            .resolved
            .effects
            .iter()
            .find(|e| e.trigger == "ON_BEING_ATTACKED")
            .unwrap();
        assert_eq!(event.chance, Some(chance));
        assert!(matches!(event.lifetime, Lifetime::Instant));
        assert!(
            event
                .actions
                .iter()
                .all(|a| matches!(a, EffectAction::CleanseDebuffs { .. }))
        );
        assert!(
            !out.evaluation
                .ledger
                .iter()
                .any(|e| e.source_effect_id.as_ref() == Some(&event.id))
        );
        if name == "Uzumaki Menma" {
            assert_eq!(event.target.selection, Selection::Random);
            assert_eq!(event.target.quantity, Some(2));
        }
    }
}

#[test]
fn enemy_attack_immunity_is_bearer_local_and_distinct_from_attack_reduction_resistance() {
    let n = selected_effects(ninja("Kashin Koji"), |e| {
        e.actions.iter().any(|a| matches!(a,EffectAction::ModifyStat{stat_id,..} if stat_id.0=="stat:weaken_enemy_attack"))
    });
    let out = evaluate_ninja(&n, &profile(&n, None), &stats()).unwrap();
    let resistance = sum(&out, "stat:weaken_enemy_attack");
    assert_eq!(resistance, 12.0);
    assert_eq!(sum(&out, "stat:attack_reduction_resistance"), 0.0);
    assert_eq!(
        engine::combat_mechanics::enemy_attack_against(100.0, resistance),
        88.0
    );
    let own = ninja_actor(&n, &profile(&n, None));
    assert!(out.ledger.iter().all(|e| e.entry.actor_id == own.actor_id));
    let taka = ninja("Sasuke (Taka)");
    assert_eq!(
        sum(
            &evaluate_ninja(&taka, &profile(&taka, None), &stats()).unwrap(),
            "stat:attack_reduction_resistance"
        ),
        10.0
    );
}

#[test]
fn protection_bypass_and_absolute_immunity_use_confirmed_status_model() {
    use engine::combat_mechanics::*;
    let s = stats();
    for id in ["status:super_dodge", "status:s_super_dodge"] {
        let status = s.status(id).unwrap();
        for incoming in [
            "DIRECT_ENEMY_SKILL_DAMAGE",
            "DEBUFFS",
            "DOT",
            "PIERCE",
            "FURY_REDUCTION",
        ] {
            assert!(status_protects(status, incoming, &[]));
            assert!(!status_protects(
                status,
                incoming,
                &[id.replacen("status:", "mechanic:", 1)]
            ));
        }
        assert!(!immune_to_status(
            &[id.replacen("status:", "mechanic:", 1)],
            id
        ));
    }
    assert!(immune_to_status(
        &["mechanic:freeze".into()],
        "status:freeze"
    ));
    let position = s.status("Amenotejikara").unwrap();
    assert!(status_protects(position, "DIRECT_ENEMY_SKILL_DAMAGE", &[]));
    for damage in ["S_CRIT", "S_BLOCK", "PIERCE", "DOT", "POISONOUS_WIND"] {
        assert!(!status_protects(position, damage, &[]));
    }
    let sticky = s.status("Sticky Acid").unwrap();
    assert!(sticky.mechanics.iter().any(|m|matches!(m,StatusMechanic::DamageOverTime{basis:Some(DamageBasis::PrimaryAttack),timing:Some(DotTiming::BeforeAffectedAction),bypasses} if bypasses.contains(&"DEFENSE_SHIELDS".into()) && bypasses.contains(&"DOT_REDUCTION_BLOODLINES".into()))));
    assert!(!s.combat_rules.is_empty());
}
