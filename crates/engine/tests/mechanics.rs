use domain::*;
use engine::*;
use serde_json::json;

fn actor(id: &str, team: &str, nature: Nature) -> Actor {
    Actor {
        gender: None,
        actor_id: id.into(),
        team: team.into(),
        character_id: "ninja:test".into(),
        role: NinjaRole::Support,
        combat_type: Some(CombatType::Genjutsu),
        nature,
        character_group_ids: vec![],
        is_main_character: false,
        active: true,
        alive: true,
    }
}
fn effect() -> Effect {
    serde_json::from_value(json!({"id":"effect:test", "trigger":"ALWAYS", "resolution_timing":"IMMEDIATE", "lifetime":{"type":"WHILE_SOURCE_ACTIVE"},
        "target":{"side":"ALLY","selection":"ALL","include_self":true}, "conditions":[],
        "actions":[{"type":"MODIFY_STAT","stat_id":"stat:speed","operation":"ADD_PERCENT_POINTS","value":30,"stacking_rule":"ADDITIVE"}], "calculation_support":"FULL"})).unwrap()
}
fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap()
}

#[test]
fn self_and_allies_except_self_select_the_correct_actors() {
    let actors = [
        actor("owner", "A", Nature::None),
        actor("ally", "A", Nature::None),
        actor("enemy", "B", Nature::None),
    ];
    for (side, expected) in [
        (Side::Self_, "owner"),
        (Side::Ally, "ally"),
        (Side::Enemy, "enemy"),
    ] {
        let mut e = effect();
        e.target.side = side;
        e.target.include_self = false;
        let result = evaluate(vec![e], &actors);
        assert_eq!(result.ledger.len(), 1);
        assert_eq!(result.ledger[0].actor_id.0, expected);
    }
}

#[test]
fn equipment_stage_stats_and_bonuses_are_resolved_without_inventing_r1() {
    let Content::EquipmentSetDefinition(d) = serde_json::from_str(include_str!(
        "../../../data/examples/equipment/yin_yang.json"
    ))
    .unwrap() else {
        panic!()
    };
    let owner = actor("owner", "A", Nature::None);
    let order = [Stage("BASE".into()), Stage("R1".into()), Stage("R2".into())];
    for (stage, attack, damage, final_damage) in
        [("BASE", 78500.0, 35.0, 10.0), ("R2", 86500.0, 50.0, 20.0)]
    {
        let pieces = d.pieces[2..]
            .iter()
            .map(|p| EquippedPiece {
                piece_id: p.id.clone(),
                stage: Stage(stage.into()),
            })
            .collect::<Vec<_>>();
        let out = evaluate_static(&EvaluationContext {
            actors: std::slice::from_ref(&owner),
            ninjas: &[],
            accessories: &[],
            stats: &stats(),
            equipment: &[EquipmentLoadout {
                definition: &d,
                owner: &owner.actor_id,
                pieces: &pieces,
                stage_order: &order,
            }],
        })
        .unwrap();
        assert_eq!(
            out.total(
                &owner.actor_id,
                &"stat:strategy_attack".into(),
                Operation::AddFlat
            ),
            attack
        );
        assert_eq!(
            out.total(
                &owner.actor_id,
                &"stat:damage_rate".into(),
                Operation::AddPercentPoints
            ),
            damage
        );
        assert_eq!(
            out.total(
                &owner.actor_id,
                &"stat:final_damage".into(),
                Operation::AddPercentPoints
            ),
            final_damage
        );
    }
    assert!(
        d.piece_stats_at(&d.pieces[0].id, &Stage("R1".into()))
            .is_none()
    );
    let pieces = [EquippedPiece {
        piece_id: d.pieces[2].id.clone(),
        stage: Stage("R1".into()),
    }];
    assert!(
        evaluate_static(&EvaluationContext {
            actors: std::slice::from_ref(&owner),
            ninjas: &[],
            accessories: &[],
            stats: &stats(),
            equipment: &[EquipmentLoadout {
                definition: &d,
                owner: &owner.actor_id,
                pieces: &pieces,
                stage_order: &order
            }],
        })
        .is_err()
    );
}
fn ninja(effects: Vec<Effect>) -> NinjaDefinition {
    NinjaDefinition {
        gender: None,
        character_group_ids: vec![],
        schema_version: "0.3".into(),
        id: "ninja:test".into(),
        name: "Test".into(),
        role: NinjaRole::Support,
        combat_type: Some(CombatType::Genjutsu),
        talent: Talent {
            unquantified_self_attributes: vec![],
            name: "Talent".into(),
            original_text: None,
            effects,
            extra: Extensions::new(),
        },
        talent_awakenings: vec![],
        base_attributes: None,
        rating: None,
        catalog_source: None,
        release_year: None,
        release_month: None,
        normal_attack: None,
        skills: vec![],
        extra: Extensions::new(),
    }
}
fn evaluate(effects: Vec<Effect>, actors: &[Actor]) -> EvaluationResult {
    evaluate_static(&EvaluationContext {
        actors,
        ninjas: &[NinjaSource {
            definition: &ninja(effects),
            actor_id: &actors[0].actor_id,
            stage: &Stage::default(),
        }],
        equipment: &[],
        accessories: &[],
        stats: &stats(),
    })
    .unwrap()
}
#[test]
fn filters_combine_none_groups_character_combat_role_and_false_main_character() {
    let mut target = effect().target;
    target.natures = vec![Nature::None];
    target.character_group_ids = vec!["group:test".into()];
    target.combat_types = vec![CombatType::Genjutsu];
    target.roles = vec![NinjaRole::Support];
    target.character_ids = vec!["ninja:test".into()];
    target.is_main_character = Some(false);
    let mut eligible = actor("eligible", "A", Nature::None);
    eligible.character_group_ids.push("group:test".into());
    let mut main = eligible.clone();
    main.actor_id = "main".into();
    main.is_main_character = true;
    let mut fire = eligible.clone();
    fire.actor_id = "fire".into();
    fire.nature = Nature::Fire;
    let mut enemy = eligible.clone();
    enemy.actor_id = "enemy".into();
    enemy.team = "B".into();
    let actors = [eligible, main, fire, enemy];
    assert_eq!(
        target_candidates(&target, &actors[0], &actors)
            .iter()
            .map(|a| &a.actor_id)
            .collect::<Vec<_>>(),
        vec![&actors[0].actor_id]
    );
    target.include_self = false;
    assert!(target_candidates(&target, &actors[0], &actors).is_empty());
}
#[test]
fn dead_or_inactive_source_does_not_emit_aura() {
    for dead in [true, false] {
        let mut source = actor("source", "A", Nature::None);
        if dead {
            source.alive = false;
        } else {
            source.active = false;
        }
        let out = evaluate(vec![effect()], &[source, actor("ally", "A", Nature::Fire)]);
        assert!(out.ledger.is_empty());
        assert_eq!(out.inactive_effects[0].reason, "SOURCE_INACTIVE");
    }
}
#[test]
fn event_rank_random_condition_chance_and_unsupported_are_preserved() {
    for (change, reason) in [
        (json!({"trigger":"ON_ATTACKED"}), "SCENARIO_TRIGGER"),
        (
            json!({"target":{"side":"ALLY","selection":"RANDOM"}}),
            "RANDOM_SELECTOR",
        ),
        (
            json!({"target":{"side":"ALLY","selection":"HIGHEST"}}),
            "RANKING_SELECTOR",
        ),
        (
            json!({"conditions":[{"type":"HP_LOST","value":50}]}),
            "SCENARIO_OR_UNSUPPORTED_CONDITION",
        ),
        (json!({"chance":50}), "CHANCE"),
        (
            json!({"calculation_support":"NONE"}),
            "CALCULATION_SUPPORT_NONE",
        ),
        (json!({"future_rule":42}), "UNSUPPORTED_EXTENSION"),
    ] {
        let mut raw = serde_json::to_value(effect()).unwrap();
        for (key, value) in change.as_object().unwrap() {
            raw[key] = value.clone();
        }
        let out = evaluate(
            vec![serde_json::from_value(raw).unwrap()],
            &[actor("source", "A", Nature::None)],
        );
        assert!(out.ledger.is_empty());
        assert!(
            out.inactive_effects
                .iter()
                .chain(&out.unresolved_effects)
                .any(|r| r.reason == reason)
        );
    }
}
#[test]
fn operations_caps_and_unknown_formulas_are_not_collapsed() {
    let mut e = effect();
    e.actions = serde_json::from_value(json!([
        {"type":"MODIFY_STAT","stat_id":"stat:speed","operation":"ADD_FLAT","value":86500},
        {"type":"MODIFY_STAT","stat_id":"stat:speed","operation":"ADD_PERCENT_POINTS","value":118},
        {"type":"MODIFY_STAT","stat_id":"stat:speed","operation":"MULTIPLY_CURRENT","value":1.2},
        {"type":"MODIFY_STAT","stat_id":"stat:speed","operation":"MULTIPLY_CURRENT","value":0.5},
        {"type":"MODIFY_STAT","stat_id":"stat:crit_rate","operation":"ADD_PERCENT_POINTS","value":80,"cap_policy":"NORMAL_CAP"},
        {"type":"MODIFY_STAT","stat_id":"stat:crit_rate","operation":"ADD_PERCENT_POINTS","value":50,"cap_policy":"CAN_EXCEED_CAP"}
    ])).unwrap();
    let out = evaluate(vec![e], &[actor("source", "A", Nature::None)]);
    assert_eq!(
        out.total(&"source".into(), &"stat:speed".into(), Operation::AddFlat),
        86500.0
    );
    assert_eq!(
        out.total(
            &"source".into(),
            &"stat:speed".into(),
            Operation::AddPercentPoints
        ),
        118.0
    );
    assert!(
        !out.totals
            .iter()
            .any(|t| t.operation == Operation::MultiplyCurrent)
    );
    assert_eq!(
        out.ledger
            .iter()
            .filter(|l| l.operation == Operation::MultiplyCurrent)
            .map(|l| l.value)
            .collect::<Vec<_>>(),
        vec![1.2, 0.5]
    );
    assert_eq!(
        out.cap_bypass_total(&"source".into(), &"stat:crit_rate".into()),
        50.0
    );
    assert_eq!(out.normal_caps[&StatId::from("stat:crit_rate")], 90.0);
    assert!(
        out.final_stats
            .iter()
            .any(|s| s.stat_id == StatId::from("stat:speed")
                && s.reason == "UNRESOLVED_FORMULA"
                && s.value.is_none())
    );
}
#[test]
fn mixed_piece_thresholds_use_explicit_order_and_do_not_treat_unspecified_as_base() {
    let order = [Stage("BASE".into()), Stage("R1".into()), Stage("R2".into())];
    let pieces = [
        order[2].clone(),
        order[2].clone(),
        order[1].clone(),
        order[1].clone(),
        order[0].clone(),
        order[0].clone(),
    ];
    assert_eq!(
        effective_stage(&pieces, 2, &order).unwrap(),
        Some(&order[2])
    );
    assert_eq!(
        effective_stage(&pieces, 4, &order).unwrap(),
        Some(&order[1])
    );
    assert_eq!(
        effective_stage(&pieces, 6, &order).unwrap(),
        Some(&order[0])
    );
    assert_eq!(effective_stage(&pieces, 8, &order).unwrap(), None);
    assert!(effective_stage(&[Stage("UNSPECIFIED".into())], 1, &order).is_err());
    assert!(effective_stage(&pieces, 0, &order).is_err());
}
#[test]
fn invalid_awakening_and_missing_group_are_errors() {
    let mut d = ninja(vec![effect()]);
    assert!(resolve_ninja(&d, &Stage("typo".into())).is_err());
    assert!(resolve_ninja(&d, &Stage("AW2".into())).is_err());
    d.talent_awakenings.push(Awakening {
        stage: Stage("AW1".into()),
        original_text: None,
        operations: vec![AwakeningOperation::ReplaceEffectGroup {
            group_id: "missing".into(),
            effects: vec![],
        }],
        extra: Extensions::new(),
    });
    assert!(resolve_ninja(&d, &Stage("AW1".into())).is_err());
}
fn accessories() -> AccessorySetDefinition {
    let Content::AccessorySetDefinition(d) = serde_json::from_str(include_str!(
        "../../../data/examples/accessories/senju.json"
    ))
    .unwrap() else {
        panic!()
    };
    d
}
#[test]
fn accessory_pairs_require_both_named_slots_of_same_set() {
    let d = accessories();
    let owner = actor("owner", "A", Nature::None);
    let piece = |i: usize| EquippedPiece {
        piece_id: d.pieces[i].id.clone(),
        stage: d.progression_stage_of_source.clone(),
    };
    for (pieces, expected) in [
        (vec![piece(0)], 0.0),
        (vec![piece(0), piece(2)], 0.0),
        (vec![piece(0), piece(1)], 25.0),
    ] {
        let out = evaluate_static(&EvaluationContext {
            actors: std::slice::from_ref(&owner),
            ninjas: &[],
            equipment: &[],
            accessories: &[AccessoryLoadout {
                definition: &d,
                owner: &owner.actor_id,
                pieces: &pieces,
                stage_order: &[],
            }],
            stats: &stats(),
        })
        .unwrap();
        assert_eq!(
            out.total(
                &owner.actor_id,
                &"stat:block_rate".into(),
                Operation::AddPercentPoints
            ),
            expected
        );
        assert_eq!(
            out.total(
                &owner.actor_id,
                &"stat:damage_rate".into(),
                Operation::AddPercentPoints
            ),
            0.0
        );
    }
    let mut other = d.clone();
    other.id = "accessory_set:other".into();
    let first = [piece(0)];
    let second = [piece(1)];
    let out = evaluate_static(&EvaluationContext {
        actors: std::slice::from_ref(&owner),
        ninjas: &[],
        equipment: &[],
        accessories: &[
            AccessoryLoadout {
                definition: &d,
                owner: &owner.actor_id,
                pieces: &first,
                stage_order: &[],
            },
            AccessoryLoadout {
                definition: &other,
                owner: &owner.actor_id,
                pieces: &second,
                stage_order: &[],
            },
        ],
        stats: &stats(),
    })
    .unwrap();
    assert_eq!(
        out.total(
            &owner.actor_id,
            &"stat:block_rate".into(),
            Operation::AddPercentPoints
        ),
        0.0
    );
}
#[test]
fn duplicate_accessory_slots_and_unknown_piece_ids_are_rejected() {
    let d = accessories();
    let owner = actor("owner", "A", Nature::None);
    let known = EquippedPiece {
        piece_id: d.pieces[0].id.clone(),
        stage: d.progression_stage_of_source.clone(),
    };
    let unknown = EquippedPiece {
        piece_id: "piece:missing".into(),
        stage: d.progression_stage_of_source.clone(),
    };
    for pieces in [vec![known.clone(), known], vec![unknown]] {
        assert!(
            evaluate_static(&EvaluationContext {
                actors: std::slice::from_ref(&owner),
                ninjas: &[],
                equipment: &[],
                accessories: &[AccessoryLoadout {
                    definition: &d,
                    owner: &owner.actor_id,
                    pieces: &pieces,
                    stage_order: &[]
                }],
                stats: &stats()
            })
            .is_err()
        );
    }
}
#[test]
fn weapon_compatibility_and_single_weapon_slot_are_enforced() {
    let Content::EquipmentSetDefinition(d) = serde_json::from_str(include_str!(
        "../../../data/examples/equipment/yin_yang.json"
    ))
    .unwrap() else {
        panic!()
    };
    let owner = actor("owner", "A", Nature::None);
    for (indices, valid) in [(vec![2], true), (vec![0], false), (vec![2, 2], false)] {
        let pieces = indices
            .into_iter()
            .map(|i| EquippedPiece {
                piece_id: d.pieces[i].id.clone(),
                stage: d.progression_stage_of_source.clone(),
            })
            .collect::<Vec<_>>();
        let out = evaluate_static(&EvaluationContext {
            actors: std::slice::from_ref(&owner),
            ninjas: &[],
            accessories: &[],
            equipment: &[EquipmentLoadout {
                definition: &d,
                owner: &owner.actor_id,
                pieces: &pieces,
                stage_order: &[],
            }],
            stats: &stats(),
        });
        assert_eq!(out.is_ok(), valid);
    }
}
