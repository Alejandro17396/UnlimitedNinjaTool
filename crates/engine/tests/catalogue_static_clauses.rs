//! Static clauses structured before Strategic Profiles (in-battle auras, "Born with", team
//! Ignore Defense, Defense Shield resistance, main character, Hashirama-Madara, lowest-HP ally),
//! evaluated from the real package through the static engine, the Formation and the filters.
use domain::*;
use engine::{
    formation::*,
    ninja_build::*,
    ninja_filter::*,
    semantic_filter::{Comparator, MatchMode},
    *,
};

fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/intake/package/stats.json")).unwrap()
}
fn ninja(name: &str) -> NinjaDefinition {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package/content");
    for file in std::fs::read_dir(root).unwrap() {
        let content: Content =
            serde_json::from_slice(&std::fs::read(file.unwrap().path()).unwrap()).unwrap();
        if let Content::NinjaDefinition(n) = content
            && n.name == name
        {
            return n;
        }
    }
    panic!("{name}")
}
fn profile(n: &NinjaDefinition, stage: &str) -> ProfileNinja {
    ProfileNinja {
        character_id: n.id.clone(),
        awakening_stage: Stage(stage.into()),
        nature: Nature::Water,
        opponent: None,
    }
}
fn actor(name: &str, id: &str) -> Actor {
    let d = ninja(name);
    let mut a = ninja_actor(&d, &profile(&d, "BASE"));
    a.actor_id = id.into();
    a
}
/// `source` at `stage` is the only source; `others` are its allies (or enemies by team).
fn evaluate(source: &NinjaDefinition, stage: &str, others: &[Actor]) -> (Actor, EvaluationResult) {
    let own = ninja_actor(source, &profile(source, stage));
    let mut actors = vec![own.clone()];
    actors.extend_from_slice(others);
    let stage = Stage(stage.into());
    let out = evaluate_static(&EvaluationContext {
        actors: &actors,
        ninjas: &[NinjaSource {
            definition: source,
            actor_id: &own.actor_id,
            stage: &stage,
        }],
        equipment: &[],
        accessories: &[],
        stats: &stats(),
    })
    .unwrap();
    (own, out)
}
fn total(out: &EvaluationResult, actor: &Actor, stat: &str) -> f64 {
    out.ledger
        .iter()
        .filter(|e| e.actor_id == actor.actor_id && e.stat_id.0 == stat)
        .map(|e| e.value)
        .sum()
}
/// What the Ninja filter calculates for one scope and stat at one stage.
fn filtered(n: &NinjaDefinition, stage: &str, target: TargetScope, stat: &str) -> Option<f64> {
    let query = NinjaSemanticQuery {
        stage: Some(Stage(stage.into())),
        match_mode: MatchMode::All,
        attributes: vec![],
        immunities: vec![],
        effects: vec![EffectCriterion {
            target,
            stat_id: stat.into(),
            kind: None,
            comparator: Comparator::Gte,
            value: 0.0,
        }],
    };
    semantic_filter_ninjas(&query, &[n], &stats()).unwrap()[0].stages[0].effects[0].calculated
}
fn awakening_effects(n: &NinjaDefinition, stage: &str) -> Vec<Effect> {
    n.talent_awakenings
        .iter()
        .filter(|a| a.stage.0 == stage)
        .flat_map(|a| &a.operations)
        .flat_map(|o| match o {
            AwakeningOperation::AddEffectGroup { effects, .. } => effects.clone(),
            _ => vec![],
        })
        .collect()
}

#[test]
fn in_battle_auras_reach_every_ally_while_the_ninja_is_active() {
    let ally = actor("Mitsuki", "actor:ally");
    let (own, out) = evaluate(&ninja("Kurotsuchi"), "BASE", std::slice::from_ref(&ally));
    for (stat, value) in [
        ("stat:speed", 116.0),
        ("stat:hp", 30.0),
        ("stat:avoid_injury", 40.0),
        ("stat:physical_defense", 40.0),
        ("stat:strategy_defense", 40.0),
    ] {
        assert_eq!(total(&out, &ally, stat), value, "{stat}");
    }
    // The aura includes Kurotsuchi herself, on top of her own talent.
    assert_eq!(total(&out, &own, "stat:speed"), 92.0 + 116.0);
    assert_eq!(total(&out, &own, "stat:avoid_injury"), 70.0 + 40.0);
    // While the source is inactive nothing is projected.
    let mut actors = vec![own.clone(), ally.clone()];
    actors[0].active = false;
    let kurotsuchi = ninja("Kurotsuchi");
    let base = Stage("BASE".into());
    let inactive = evaluate_static(&EvaluationContext {
        actors: &actors,
        ninjas: &[NinjaSource {
            definition: &kurotsuchi,
            actor_id: &own.actor_id,
            stage: &base,
        }],
        equipment: &[],
        accessories: &[],
        stats: &stats(),
    })
    .unwrap();
    assert_eq!(total(&inactive, &ally, "stat:speed"), 0.0);

    let (_, out) = evaluate(
        &ninja("Urashiki Ōtsutsuki"),
        "BASE",
        std::slice::from_ref(&ally),
    );
    assert_eq!(total(&out, &ally, "stat:speed"), 112.0);
    assert_eq!(total(&out, &ally, "stat:damage_rate"), 30.0);
    // The filters see them as ALL ALLIES contributions.
    assert_eq!(
        filtered(
            &ninja("Kurotsuchi"),
            "BASE",
            TargetScope::ALLIES,
            "stat:avoid_injury"
        ),
        Some(40.0)
    );
    assert_eq!(
        filtered(
            &ninja("Urashiki Ōtsutsuki"),
            "BASE",
            TargetScope::ALLIES,
            "stat:damage_rate"
        ),
        Some(30.0)
    );
}

#[test]
fn born_with_values_are_the_ninjas_own() {
    let ally = actor("Mitsuki", "actor:ally");
    let (own, out) = evaluate(&ninja("Uzumaki Menma"), "BASE", std::slice::from_ref(&ally));
    // The opening talent grants Power. The team aura and Born with each grant 30 HP.
    assert_eq!(total(&out, &own, "stat:power"), 60.0);
    assert_eq!(total(&out, &own, "stat:hp"), 60.0);
    assert_eq!(total(&out, &own, "stat:physical_defense"), 30.0);
    assert_eq!(total(&out, &own, "stat:strategy_defense"), 30.0);
    assert_eq!(total(&out, &ally, "stat:hp"), 30.0);
    assert_eq!(total(&out, &ally, "stat:physical_defense"), 0.0);
    assert_eq!(
        filtered(
            &ninja("Uzumaki Menma"),
            "BASE",
            TargetScope::SELF,
            "stat:physical_defense"
        ),
        Some(30.0)
    );
    assert_eq!(
        filtered(
            &ninja("Uzumaki Menma"),
            "BASE",
            TargetScope::ALLIES,
            "stat:physical_defense"
        ),
        None
    );
    for (name, stat, value) in [
        ("Hiruko Sasori", "stat:crit_rate", 30.0),
        ("Hokage Candidate Danzo", "stat:crit_rate", 40.0),
        ("Sai (Errant Knight)", "stat:block_rate", 50.0),
    ] {
        let n = ninja(name);
        let (own, out) = evaluate(&n, "BASE", std::slice::from_ref(&ally));
        assert_eq!(total(&out, &own, stat), value, "{name}");
        assert_eq!(total(&out, &ally, stat), 0.0, "{name}");
        // The cap permission is kept on the action, not invented as a new rule.
        let born = n
            .talent
            .effects
            .iter()
            .find(|e| {
                e.source_text
                    .as_deref()
                    .is_some_and(|s| s.starts_with("Born with"))
            })
            .unwrap();
        assert!(born.actions.iter().all(|a| matches!(
            a,
            EffectAction::ModifyStat {
                cap_policy: Some(CapPolicy::CanExceedCap),
                ..
            }
        )));
    }
}

#[test]
fn human_path_pain_awakening_gives_every_ally_ignore_defense_only_from_aw1() {
    let pain = ninja("Human Path Pain");
    let ally = actor("Mitsuki", "actor:ally");
    let (own, base) = evaluate(&pain, "BASE", std::slice::from_ref(&ally));
    assert_eq!(total(&base, &ally, "stat:ignore_defense"), 0.0);
    let (_, aw1) = evaluate(&pain, "AW1", std::slice::from_ref(&ally));
    assert_eq!(total(&aw1, &ally, "stat:ignore_defense"), 40.0);
    assert_eq!(total(&aw1, &own, "stat:ignore_defense"), 40.0);
    assert_eq!(
        filtered(&pain, "AW1", TargetScope::ALLIES, "stat:ignore_defense"),
        Some(40.0)
    );
    assert_eq!(
        filtered(&pain, "BASE", TargetScope::ALLIES, "stat:ignore_defense"),
        None
    );
}

#[test]
fn defense_shield_resistance_is_the_bearers_own_stat_from_aw1() {
    let ally = actor("Mitsuki", "actor:ally");
    for name in ["7-tail Fuu", "Hayate&Yugao"] {
        let n = ninja(name);
        let (own, base) = evaluate(&n, "BASE", std::slice::from_ref(&ally));
        assert_eq!(total(&base, &own, "stat:defense_shield_resistance"), 0.0);
        let (own, aw1) = evaluate(&n, "AW1", std::slice::from_ref(&ally));
        assert_eq!(total(&aw1, &own, "stat:defense_shield_resistance"), 25.0);
        assert_eq!(total(&aw1, &ally, "stat:defense_shield_resistance"), 0.0);
    }
    let rule = stats()
        .combat_rules
        .into_iter()
        .find(|r| r.id == "mechanic:defense_shield_resistance")
        .unwrap();
    // User-confirmed: points subtracted from the coefficient, sources add up, no floor at 0.
    for confirmed in [
        "SUBTRACTS_PERCENTAGE_POINTS_NOT_MULTIPLICATIVE",
        "SOURCES_STACK_ADDITIVELY",
        "NO_FLOOR_EFFECTIVE_COEFFICIENT_CAN_BE_NEGATIVE",
    ] {
        assert!(rule.rules.iter().any(|r| r == confirmed), "{confirmed}");
    }
    assert!(rule.rules.iter().all(|r| !r.contains("UNSPECIFIED")));
}

#[test]
fn sarada_awakening_reaches_only_the_main_character() {
    let sarada = ninja("Uchiha Sarada");
    let ally = actor("Mitsuki", "actor:ally");
    let mut main = actor("Mitsuki", "actor:main");
    main.character_id = "test:main_character".into();
    main.is_main_character = true;
    let (own, aw1) = evaluate(&sarada, "AW1", &[ally.clone(), main.clone()]);
    // +40 from the talent's all-allies aura; the awakening adds +40 to the main character only.
    assert_eq!(
        total(&aw1, &ally, "stat:resistance_to_ignore_defense"),
        40.0
    );
    assert_eq!(total(&aw1, &own, "stat:resistance_to_ignore_defense"), 40.0);
    assert_eq!(
        total(&aw1, &main, "stat:resistance_to_ignore_defense"),
        80.0
    );
    // Without a main character in the battle the awakening reaches nobody.
    let (_, alone) = evaluate(&sarada, "AW1", std::slice::from_ref(&ally));
    assert_eq!(
        total(&alone, &ally, "stat:resistance_to_ignore_defense"),
        40.0
    );
    let effects = awakening_effects(&sarada, "AW1");
    assert_eq!(effects.len(), 1);
    let effect = &effects[0];
    assert_eq!(effect.target.is_main_character, Some(true));
    assert!(static_target_scopes(&effect.target).is_none());
    // The filter's ALL ALLIES total is the talent's 40, never 80.
    assert_eq!(
        filtered(
            &sarada,
            "AW1",
            TargetScope::ALLIES,
            "stat:resistance_to_ignore_defense"
        ),
        Some(40.0)
    );
}

#[test]
fn jigen_awakening_reaches_the_real_hashirama_madara_in_a_formation() {
    let jigen = ninja("Otsutsuki Jigen");
    let hm = ninja("Hashirama-Madara");
    // A Support, so the Formation keeps its composition (at most two Assaulters).
    let other = ninja("Mitsuki");
    for (stage, expected) in [("BASE", 0.0), ("AW1", 20.0)] {
        let profiles = [
            profile(&jigen, stage),
            profile(&hm, "BASE"),
            profile(&other, "BASE"),
        ];
        let members = [&jigen, &hm, &other]
            .into_iter()
            .zip(&profiles)
            .enumerate()
            .map(|(i, (n, p))| FormationMemberInput {
                member_id: FormationMemberId(i as u64 + 1),
                ninja: n,
                profile: p,
                equipment: None,
                accessories: None,
            })
            .collect::<Vec<_>>();
        let out = evaluate_formation(&FormationInput {
            members: &members,
            equipment_sets: &[],
            accessory_sets: &[],
            stats: &stats(),
        })
        .unwrap();
        let from_jigen = |recipient: u64| -> f64 {
            out.ledger
                .iter()
                .filter(|c| {
                    c.source_member_id == FormationMemberId(1)
                        && c.recipient_member_id == FormationMemberId(recipient)
                        && c.entry.stat_id.0 == "stat:avoid_injury"
                        && c.entry
                            .source_effect_id
                            .as_ref()
                            .is_some_and(|id| id.0 == "effect:jigen:aw1:hashirama_madara")
                })
                .map(|c| c.entry.value)
                .sum()
        };
        assert_eq!(from_jigen(2), expected, "{stage}");
        assert_eq!(from_jigen(1), 0.0);
        assert_eq!(from_jigen(3), 0.0);
    }
}

#[test]
fn orochimaru_lowest_hp_ally_is_a_single_ranked_target_never_a_team_aura() {
    let oro = ninja("Orochimaru (Akatsuki)");
    let ally = actor("Mitsuki", "actor:ally");
    let (own, out) = evaluate(&oro, "BASE", std::slice::from_ref(&ally));
    let ranked = oro
        .talent
        .effects
        .iter()
        .find(|e| e.target.selection == Selection::Lowest)
        .unwrap();
    assert_eq!(ranked.target.quantity, Some(1));
    assert_eq!(ranked.target.ranking_key.as_deref(), Some("CURRENT_HP"));
    // Static totals never spread or divide it: it stays pending as a ranked selection.
    assert_eq!(total(&out, &ally, "stat:avoid_injury"), 0.0);
    assert_eq!(total(&out, &own, "stat:avoid_injury"), 75.0);
    assert!(
        out.unresolved_effects
            .iter()
            .any(|r| r.effect.id == ranked.id && r.reason == "RANKING_SELECTOR")
    );
    assert!(static_target_scopes(&ranked.target).is_none());
    assert_eq!(
        filtered(&oro, "BASE", TargetScope::ALLIES, "stat:avoid_injury"),
        None
    );
}
