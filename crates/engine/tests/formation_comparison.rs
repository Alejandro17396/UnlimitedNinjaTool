use domain::*;
use engine::{
    comparison::{formation::*, *},
    formation::{FormationInput, FormationMemberInput, evaluate_formation},
};
use serde_json::{Value, json};

fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap()
}
fn action(stat: &str, value: f64) -> Value {
    json!({"type":"MODIFY_STAT","stat_id":format!("stat:{stat}"),"operation":"ADD_PERCENT_POINTS","value":value,"stacking_rule":"ADDITIVE"})
}
fn effect(target: Value, actions: Vec<Value>) -> Value {
    json!({"id":"shared_effect_id","trigger":"ALWAYS","resolution_timing":"IMMEDIATE","lifetime":{"type":"WHILE_SOURCE_ACTIVE"},"target":target,"conditions":[],"chance":null,"actions":actions,"calculation_support":"FULL"})
}
fn ally(natures: &[&str]) -> Value {
    json!({"side":"ALLY","selection":"ALL","include_self":true,"natures":natures})
}
fn enemy(natures: &[&str]) -> Value {
    json!({"side":"ENEMY","selection":"ALL","natures":natures})
}
fn ninja(id: usize, effects: Vec<Value>) -> NinjaDefinition {
    let mut v: Value = serde_json::from_str(include_str!(
        "../../../data/examples/ninjas/natsu_dragneel.json"
    ))
    .unwrap();
    v["id"] = json!(format!("ninja:{id}"));
    v["name"] = json!(format!("Ninja {id}"));
    v["role"] = json!(if id == 3 { "VANGUARD" } else { "SUPPORT" });
    v["gender"] = json!("MALE");
    v["talent"]["effects"] = json!(effects);
    v["talent_awakenings"] = json!([]);
    v["skills"] = json!([]);
    v.as_object_mut().unwrap().remove("normal_attack");
    let Content::NinjaDefinition(n) = serde_json::from_value(v).unwrap() else {
        panic!()
    };
    n
}
fn evaluate(defs: &[NinjaDefinition], natures: &[Nature]) -> FormationContext {
    let mut f = ManualFormation::default();
    for (i, n) in defs.iter().enumerate() {
        f.members[i] = Some(FormationMember {
            member_id: FormationMemberId((i + 1) as u64),
            build: ManualNinjaBuild {
                pvp: None,
                profile: ProfileNinja {
                    character_id: n.id.clone(),
                    nature: natures[i],
                    awakening_stage: Stage::default(),
                    opponent: None,
                },
                equipment: Default::default(),
                accessories: Default::default(),
            },
        });
    }
    f.next_member_id = 5;
    let inputs: Vec<_> = f
        .members_in_order()
        .map(|(i, m)| FormationMemberInput {
            member_id: m.member_id,
            ninja: &defs[i],
            profile: &m.build.profile,
            equipment: Some(&m.build.equipment),
            accessories: Some(&m.build.accessories),
        })
        .collect();
    let stats = stats();
    let raw = evaluate_formation(&FormationInput {
        members: &inputs,
        equipment_sets: &[],
        accessory_sets: &[],
        stats: &stats,
    })
    .unwrap();
    normalize_formation(&raw, &f, &stats)
}
fn value(f: &Facts, id: &str) -> f64 {
    f.numeric
        .iter()
        .filter(|r| r.key.stat_id.0 == id)
        .map(|r| r.value.unwrap())
        .sum()
}
fn package(c: &FormationContext, nature: Nature) -> &PackageProfile {
    c.package
        .iter()
        .find(|p| p.query.nature == Some(nature))
        .unwrap()
}
fn cc_matrix() -> Vec<NinjaDefinition> {
    vec![
        ninja(
            0,
            vec![effect(
                ally(&["FIRE", "EARTH", "THUNDER"]),
                vec![action("control_resistance", 30.)],
            )],
        ),
        ninja(
            1,
            vec![effect(
                ally(&["FIRE", "WATER", "THUNDER"]),
                vec![action("control_resistance", 40.)],
            )],
        ),
        ninja(
            2,
            vec![effect(ally(&[]), vec![action("control_resistance", 20.)])],
        ),
    ]
}

#[test]
fn exact_nature_matrix_is_one_receiver_not_a_sum_of_receptions() {
    let c = evaluate(&cc_matrix(), &[Nature::Fire, Nature::Fire, Nature::Water]);
    for (n, v) in [
        (Nature::Fire, 90.),
        (Nature::Earth, 50.),
        (Nature::Thunder, 90.),
        (Nature::Water, 60.),
        (Nature::Wind, 20.),
        (Nature::None, 20.),
    ] {
        assert_eq!(value(&package(&c, n).facts, "basis:CONTROL_DEFENSE"), v);
    }
    assert_eq!(value(&c.applied[0].facts, "basis:CONTROL_DEFENSE"), 90.);
    assert_eq!(value(&c.applied[1].facts, "basis:CONTROL_DEFENSE"), 90.);
    assert_eq!(c.source_registry.len(), 3);
    assert_eq!(package(&c, Nature::Fire).facts.numeric[0].parts.len(), 3);
}
#[test]
fn real_nature_and_same_receiver_accumulate_without_cross_member_totals() {
    let mut restricted = ally(&["FIRE"]);
    restricted["roles"] = json!(["VANGUARD"]);
    let c = evaluate(
        &[
            ninja(
                0,
                vec![
                    effect(ally(&[]), vec![action("attack", 20.)]),
                    effect(restricted, vec![action("attack", 15.)]),
                ],
            ),
            ninja(3, vec![]),
        ],
        &[Nature::Water, Nature::Fire],
    );
    assert_eq!(value(&c.applied[0].facts, "stat:attack"), 20.);
    assert_eq!(value(&c.applied[1].facts, "stat:attack"), 35.);
    assert!(c.applied.iter().all(|m| {
        m.facts
            .numeric
            .iter()
            .all(|r| r.key.recipient == "SELECTED_MEMBER")
    }));
}
#[test]
fn nature_only_changes_applied_while_transferable_package_stays_the_same() {
    let a = evaluate(&cc_matrix(), &[Nature::Fire, Nature::Fire, Nature::Water]);
    let b = evaluate(&cc_matrix(), &[Nature::Water, Nature::Fire, Nature::Water]);
    assert_eq!(value(&a.applied[0].facts, "basis:CONTROL_DEFENSE"), 90.);
    assert_eq!(value(&b.applied[0].facts, "basis:CONTROL_DEFENSE"), 60.);
    for n in NATURES {
        assert!(
            package_diff(package(&a, n), package(&b, n))
                .unwrap()
                .numeric
                .iter()
                .all(|r| r.delta == Some(0.))
        );
    }
}
#[test]
fn self_and_exclude_self_remain_source_relations() {
    let mut exclude = ally(&[]);
    exclude["include_self"] = json!(false);
    let defs = vec![
        ninja(
            0,
            vec![
                effect(
                    json!({"side":"SELF","selection":"ALL"}),
                    vec![action("attack", 30.)],
                ),
                effect(exclude, vec![action("attack", 7.)]),
            ],
        ),
        ninja(
            1,
            vec![effect(
                json!({"side":"SELF","selection":"ALL"}),
                vec![action("attack", 40.)],
            )],
        ),
    ];
    let c = evaluate(&defs, &[Nature::Fire, Nature::Fire]);
    let p = package(&c, Nature::Fire);
    assert!(p.facts.numeric.is_empty());
    assert_eq!(p.residual_terms.len(), 3);
    assert_eq!(value(&c.applied[0].facts, "stat:attack"), 30.);
    assert_eq!(value(&c.applied[1].facts, "stat:attack"), 47.);
    let q = query_package(
        &c.source_registry,
        PackageQuery {
            nature: Some(Nature::Fire),
            character_id: Some(defs[1].id.clone()),
            ..Default::default()
        },
        true,
    );
    assert_eq!(value(&q.facts, "stat:attack"), 47.);
}
#[test]
fn trait_dimensions_are_and_sets_are_or_and_residuals_are_not_guaranteed_totals() {
    let mut target = ally(&["FIRE", "WATER"]);
    target["roles"] = json!(["SUPPORT"]);
    target["genders"] = json!(["MALE"]);
    target["character_group_ids"] = json!(["group:a", "group:b"]);
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(ally(&[]), vec![action("attack", 20.)]),
                effect(target, vec![action("attack", 40.)]),
            ],
        )],
        &[Nature::Fire],
    );
    let p = package(&c, Nature::Fire);
    assert_eq!(value(&p.facts, "stat:attack"), 20.);
    assert_eq!(p.residual_terms.len(), 1);
    let q = query_package(
        &c.source_registry,
        PackageQuery {
            nature: Some(Nature::Fire),
            role: Some(NinjaRole::Support),
            gender: Some(Gender::Male),
            character_group_ids: Some(vec!["group:b".into(), "group:c".into()]),
            ..Default::default()
        },
        true,
    );
    assert_eq!(value(&q.facts, "stat:attack"), 60.);
    assert!(q.residual_terms.is_empty());
    let d = package_diff(p, &q).unwrap();
    assert_eq!(d.numeric[0].delta, None);
}
#[test]
fn five_certified_bases_compare_direct_and_enemy_equivalent_with_signed_operations() {
    for (direct, enemy_stat, id) in [
        ("avoid_injury", "damage_rate", "DAMAGE_AVOID_DEFENSE"),
        ("damage_rate", "avoid_injury", "DAMAGE_AVOID_OFFENSE"),
        (
            "final_damage",
            "final_damage_reduction",
            "FINAL_DAMAGE_OFFENSE",
        ),
        (
            "final_damage_reduction",
            "final_damage",
            "FINAL_DAMAGE_DEFENSE",
        ),
        ("control_resistance", "control_rate", "CONTROL_DEFENSE"),
    ] {
        let a = evaluate(
            &[ninja(0, vec![effect(ally(&[]), vec![action(direct, 40.)])])],
            &[Nature::Fire],
        );
        for reduce in [false, true] {
            let mut raw = action(enemy_stat, if reduce { 35. } else { -35. });
            if reduce {
                raw["operation"] = json!("REDUCE_PERCENT_POINTS");
            }
            let b = evaluate(
                &[ninja(0, vec![effect(enemy(&[]), vec![raw])])],
                &[Nature::Fire],
            );
            let d = package_diff(package(&a, Nature::Fire), package(&b, Nature::Fire)).unwrap();
            assert_eq!(d.numeric.len(), 1, "{id}");
            assert_eq!(d.numeric[0].key.stat_id.0, format!("basis:{id}"));
            assert_eq!(d.numeric[0].delta, Some(-5.));
            assert_eq!(value(&b.applied[0].facts, &format!("basis:{id}")), 35.);
            assert_eq!(b.applied[0].facts.numeric[0].parts.len(), 1);
            assert_eq!(
                b.source_registry[0].terms[0]
                    .projection
                    .as_ref()
                    .unwrap()
                    .mechanism,
                "CERTIFIED_EQUIVALENT"
            );
            let backwards = diff(&b.applied[0].facts, &a.applied[0].facts).unwrap();
            assert!(backwards.profiles.is_empty());
            assert_eq!(backwards.numeric[0].delta, Some(5.));
        }
    }
}
#[test]
fn basis_debits_are_not_absolute_values() {
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(ally(&[]), vec![action("avoid_injury", -40.)]),
                effect(enemy(&[]), vec![action("damage_rate", 35.)]),
            ],
        )],
        &[Nature::Fire],
    );
    assert_eq!(
        value(
            &package(&c, Nature::Fire).facts,
            "basis:DAMAGE_AVOID_DEFENSE"
        ),
        -75.
    );
    assert_eq!(
        value(&c.applied[0].facts, "basis:DAMAGE_AVOID_DEFENSE"),
        -75.
    );
}
#[test]
fn cc_raw_projection_and_existing_equivalent_ledger_count_once_per_action_and_source() {
    let c = evaluate(
        &[
            ninja(
                0,
                vec![effect(
                    enemy(&[]),
                    vec![action("control_rate", -35.), action("control_rate", -35.)],
                )],
            ),
            ninja(
                1,
                vec![effect(enemy(&[]), vec![action("control_rate", -35.)])],
            ),
        ],
        &[Nature::Fire, Nature::Fire],
    );
    assert_eq!(c.source_registry.len(), 2);
    assert_eq!(value(&c.applied[0].facts, "basis:CONTROL_DEFENSE"), 105.);
    assert_eq!(c.applied[0].facts.numeric[0].parts.len(), 3);
    assert_eq!(c.applied[0].direct_received_ledger.len(), 3);
    let refs: std::collections::BTreeSet<_> = c.applied[0].facts.numeric[0]
        .parts
        .iter()
        .map(|p| p.source["contribution_ref"].to_string())
        .collect();
    assert_eq!(refs.len(), 3);
}
#[test]
fn enemy_coverage_does_not_use_ally_nature_or_merge_disjoint_opponents() {
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(enemy(&["FIRE"]), vec![action("damage_rate", -30.)]),
                effect(enemy(&["WATER"]), vec![action("damage_rate", -40.)]),
            ],
        )],
        &[Nature::Fire],
    );
    let p = package(&c, Nature::Fire);
    assert!(p.facts.numeric.is_empty());
    assert_eq!(p.residual_terms.len(), 2);
    assert!(c.applied[0].facts.numeric.is_empty());
    let q = query_package(
        &c.source_registry,
        PackageQuery {
            nature: Some(Nature::Water),
            opponent: Some(OpponentScope {
                nature: Some(Nature::Fire),
                role: None,
                gender: None,
            }),
            ..Default::default()
        },
        true,
    );
    assert_eq!(value(&q.facts, "basis:DAMAGE_AVOID_DEFENSE"), 30.);
}
#[test]
fn atk_def_channels_ignore_final_received_immunity_and_control_offense_stay_separate() {
    let mut actions = vec![];
    for stat in [
        "attack",
        "physical_defense",
        "strategy_defense",
        "ignore_defense",
        "resistance_to_ignore_defense",
        "final_damage_received",
        "control_rate",
    ] {
        actions.push(action(stat, 20.));
    }
    actions.push(json!({"type":"ADD_IMMUNITY","mechanic_id":"status:stun"}));
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(ally(&[]), actions),
                effect(
                    enemy(&[]),
                    vec![
                        action("physical_defense", -20.),
                        action("control_resistance", -20.),
                    ],
                ),
            ],
        )],
        &[Nature::Fire],
    );
    assert!(
        package(&c, Nature::Fire).facts.numeric.iter().all(|r| !r
            .key
            .stat_id
            .0
            .starts_with("basis:"))
    );
    assert_eq!(package(&c, Nature::Fire).facts.immunities.len(), 1);
    assert_eq!(c.applied[0].facts.immunities.len(), 1);
    assert!(package(&c, Nature::Fire).residual_terms.len() >= 2);
}
#[test]
fn dynamic_ranked_quantity_chance_timing_and_conditions_stay_out_of_static_package() {
    for (path, value) in [
        ("/trigger", json!("ON_SKILL")),
        ("/chance", json!(50)),
        ("/target/selection", json!("HIGHEST")),
        ("/target/selection", json!("RANDOM")),
        ("/target/quantity", json!(1)),
        ("/conditions", json!([{"type":"HP_BELOW","value":50}])),
        ("/lifetime", json!({"type":"TIMED","duration_rounds":2})),
        ("/resolution_timing", json!("AFTER_SKILL")),
    ] {
        let mut e = effect(ally(&[]), vec![action("avoid_injury", 40.)]);
        if path == "/target/quantity" {
            e["target"]["quantity"] = value;
        } else if path == "/target/selection" {
            e["target"]["selection"] = value;
            e["target"]["ranking_key"] = json!("HP");
        } else {
            *e.pointer_mut(path).unwrap() = value;
        }
        let c = evaluate(&[ninja(0, vec![e])], &[Nature::Fire]);
        assert!(package(&c, Nature::Fire).facts.numeric.is_empty(), "{path}");
        assert_eq!(
            package(&c, Nature::Fire).residual_terms[0].known_value,
            Some(40.)
        );
        assert!(c.applied[0].facts.numeric.is_empty(), "{path}");
    }
}
#[test]
fn incompatible_caps_and_operations_are_not_merged_and_floors_do_not_clamp() {
    let mut capped = action("avoid_injury", 400.);
    capped["cap_policy"] = json!("CAN_EXCEED_CAP");
    let c = evaluate(
        &[ninja(
            0,
            vec![effect(
                ally(&[]),
                vec![action("avoid_injury", 400.), capped],
            )],
        )],
        &[Nature::Fire],
    );
    assert_eq!(package(&c, Nature::Fire).facts.numeric.len(), 2);
    assert!(
        package(&c, Nature::Fire)
            .facts
            .numeric
            .iter()
            .all(|r| r.value == Some(400.))
    );
    assert!(
        c.source_registry[0].terms[0]
            .projection
            .as_ref()
            .unwrap()
            .restrictions
            .iter()
            .any(|r| matches!(
                r,
                engine::strategic::impact::NominalRestriction::StatFloorZero { .. }
            ))
    );
}
#[test]
fn main_is_never_a_profile_and_empty_or_partial_formations_are_valid() {
    let c = evaluate(&[], &[]);
    assert!(c.applied.is_empty());
    assert_eq!(c.package.len(), 6);
    let c = evaluate(
        &[ninja(
            0,
            vec![effect(ally(&[]), vec![action("attack", 20.)])],
        )],
        &[Nature::None],
    );
    assert_eq!(c.applied.len(), 1);
    assert!(!c.applied[0].actor.is_main_character);
    assert_eq!(value(&package(&c, Nature::None).facts, "stat:attack"), 20.);
}

#[test]
fn restricted_direct_against_universal_equivalent_has_profile_specific_deltas() {
    let a = evaluate(
        &[ninja(
            0,
            vec![effect(enemy(&[]), vec![action("damage_rate", -35.)])],
        )],
        &[Nature::Fire],
    );
    let b = evaluate(
        &[ninja(
            0,
            vec![effect(
                ally(&["FIRE", "EARTH"]),
                vec![action("avoid_injury", 40.)],
            )],
        )],
        &[Nature::Fire],
    );
    for (nature, delta) in [
        (Nature::Fire, 5.),
        (Nature::Earth, 5.),
        (Nature::Water, -35.),
        (Nature::Wind, -35.),
        (Nature::None, -35.),
    ] {
        assert_eq!(
            package_diff(package(&a, nature), package(&b, nature))
                .unwrap()
                .numeric[0]
                .delta,
            Some(delta)
        );
    }
    assert_eq!(
        diff(&a.applied[0].facts, &b.applied[0].facts)
            .unwrap()
            .numeric[0]
            .delta,
        Some(5.)
    );
}
#[test]
fn projected_pp_does_not_erase_flat_actions_on_the_same_raw_stat() {
    let mut flat = action("avoid_injury", 8.);
    flat["operation"] = json!("ADD_FLAT");
    let c = evaluate(
        &[ninja(
            0,
            vec![effect(ally(&[]), vec![action("avoid_injury", 40.), flat])],
        )],
        &[Nature::Fire],
    );
    assert_eq!(
        value(&c.applied[0].facts, "basis:DAMAGE_AVOID_DEFENSE"),
        40.
    );
    assert_eq!(value(&c.applied[0].facts, "stat:avoid_injury"), 8.);
    assert!(
        c.applied[0]
            .facts
            .numeric
            .iter()
            .flat_map(|r| &r.parts)
            .all(|p| p.source.get("action_index").is_some())
    );
}

#[test]
fn raw_enemy_attack_policy_never_qualifies_or_cancels_allied_attack_points() {
    let a = evaluate(
        &[ninja(
            0,
            vec![
                effect(ally(&[]), vec![action("attack", 20.)]),
                effect(enemy(&[]), vec![action("attack", -90.)]),
            ],
        )],
        &[Nature::Fire],
    );
    let b = evaluate(
        &[ninja(
            0,
            vec![effect(ally(&[]), vec![action("attack", 40.)])],
        )],
        &[Nature::Fire],
    );
    let d = package_diff(package(&a, Nature::Fire), package(&b, Nature::Fire)).unwrap();
    assert_eq!(d.numeric.len(), 1);
    assert_eq!(d.numeric[0].delta, Some(20.));
    assert_eq!(
        package(&a, Nature::Fire).residual_terms[0]
            .key
            .as_ref()
            .unwrap()
            .recipient,
        "ENEMY_POLICY"
    );
}
#[test]
fn equal_magnitude_with_a_different_provider_is_a_semantic_package_difference() {
    let buff = effect(ally(&[]), vec![action("avoid_injury", 40.)]);
    let a = evaluate(
        &[ninja(0, vec![buff.clone()]), ninja(1, vec![])],
        &[Nature::Fire, Nature::Fire],
    );
    let b = evaluate(
        &[ninja(0, vec![]), ninja(1, vec![buff])],
        &[Nature::Fire, Nature::Fire],
    );
    let d = package_diff(package(&a, Nature::Fire), package(&b, Nature::Fire)).unwrap();
    assert_eq!(d.numeric[0].delta, Some(0.));
    assert_eq!(d.numeric[0].change, Change::Modified);
}
#[test]
fn additional_status_does_not_block_numeric_baseline_but_logical_total_remains_unknown() {
    let a = evaluate(
        &[ninja(
            0,
            vec![effect(
                ally(&[]),
                vec![
                    action("attack", 20.),
                    json!({"type":"APPLY_STATUS","status_id":"status:stun","duration_rounds":2}),
                ],
            )],
        )],
        &[Nature::Fire],
    );
    let b = evaluate(
        &[ninja(
            0,
            vec![effect(ally(&[]), vec![action("attack", 30.)])],
        )],
        &[Nature::Fire],
    );
    let d = package_diff(package(&a, Nature::Fire), package(&b, Nature::Fire)).unwrap();
    assert_eq!(d.numeric[0].a.value, Some(20.));
    assert_eq!(d.numeric[0].delta, Some(10.));
    let full = package_diff_for(
        package(&a, Nature::Fire),
        package(&b, Nature::Fire),
        PackageScope::LogicalProfile,
    )
    .unwrap();
    assert_eq!(full.numeric[0].delta, None);
    assert_eq!(
        full.numeric[0].reason.as_deref(),
        Some("KNOWN_SUBTOTAL_BUT_INCOMPLETE")
    );
}
#[test]
fn main_only_policy_stays_symbolic_without_creating_a_main_profile() {
    let mut target = ally(&[]);
    target["is_main_character"] = json!(true);
    let c = evaluate(
        &[ninja(0, vec![effect(target, vec![action("attack", 20.)])])],
        &[Nature::Fire],
    );
    assert_eq!(c.applied.len(), 1);
    assert!(c.applied[0].facts.numeric.is_empty());
    assert_eq!(package(&c, Nature::Fire).residual_terms.len(), 1);
    assert!(
        package(&c, Nature::Fire).residual_terms[0]
            .restrictions
            .iter()
            .any(|r| r.contains("Main"))
    );
}

#[test]
fn qualified_speed_does_not_block_nature_baseline_but_refined_profile_incorporates_it() {
    let mut support = ally(&["FIRE"]);
    support["roles"] = json!(["SUPPORT"]);
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(
                    ally(&[]),
                    vec![
                        action("speed", 468.),
                        action("hp", 165.),
                        action("final_damage_reduction", 25.),
                    ],
                ),
                effect(support, vec![action("speed", 40.)]),
            ],
        )],
        &[Nature::Fire],
    );
    let p = package(&c, Nature::Fire);
    assert_eq!(p.residual_terms.len(), 1);
    assert_eq!(p.residual_terms[0].restrictions, ["role"]);
    assert_eq!(p.residual_terms[0].availability, "QUALIFIED");
    let d = package_diff(p, p).unwrap();
    for row in d.numeric {
        assert_eq!(row.delta, Some(0.));
    }
    // Resolving the same profile on BOTH sides makes the full static delta certifiable.
    let q = query_package(
        &c.source_registry,
        PackageQuery {
            nature: Some(Nature::Fire),
            role: Some(NinjaRole::Support),
            ..Default::default()
        },
        true,
    );
    assert_eq!(value(&q.facts, "stat:speed"), 508.);
    assert!(
        package_diff(&q, &q)
            .unwrap()
            .numeric
            .iter()
            .all(|r| r.delta == Some(0.))
    );
}

#[test]
fn self_and_exclude_self_are_qualified_until_receiver_identity_is_known() {
    for target in [
        json!({"side":"SELF","selection":"ALL"}),
        json!({"side":"ALLY","selection":"ALL","include_self":false}),
    ] {
        let c = evaluate(
            &[ninja(
                0,
                vec![
                    effect(ally(&[]), vec![action("hp", 165.)]),
                    effect(target, vec![action("hp", 40.)]),
                ],
            )],
            &[Nature::Fire],
        );
        let p = package(&c, Nature::Fire);
        assert_eq!(value(&p.facts, "stat:hp"), 165.);
        assert_eq!(p.residual_terms.len(), 1);
        assert!(p.residual_terms[0].restrictions[0].contains("ninja:0"));
        assert_eq!(package_diff(p, p).unwrap().numeric[0].delta, Some(0.));
        assert_eq!(
            package_diff_for(p, p, PackageScope::LogicalProfile)
                .unwrap()
                .numeric[0]
                .delta,
            None
        );
        // A different Nature excludes the Self branch entirely.
        if c.source_registry[1].effect.target.side == Side::Self_ {
            let water = package(&c, Nature::Water);
            assert!(water.residual_terms.is_empty());
            assert_eq!(
                package_diff(water, water).unwrap().numeric[0].delta,
                Some(0.)
            );
        }
    }
}

#[test]
fn enemy_nature_residual_is_additional_to_the_certified_defensive_baseline() {
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(
                    ally(&[]),
                    vec![
                        action("avoid_injury", 127.),
                        action("final_damage_reduction", 25.),
                    ],
                ),
                effect(enemy(&["WATER"]), vec![action("damage_rate", -35.)]),
            ],
        )],
        &[Nature::Fire],
    );
    let p = package(&c, Nature::Fire);
    assert_eq!(p.residual_terms[0].restrictions, ["opponent Nature"]);
    let d = package_diff(p, p).unwrap();
    assert_eq!(
        d.numeric
            .iter()
            .find(|r| r.key.stat_id.0 == "basis:DAMAGE_AVOID_DEFENSE")
            .unwrap()
            .delta,
        Some(0.)
    );
    assert_eq!(
        d.numeric
            .iter()
            .find(|r| r.key.stat_id.0 == "basis:FINAL_DAMAGE_DEFENSE")
            .unwrap()
            .delta,
        Some(0.)
    );
}

#[test]
fn dynamic_and_ranked_residuals_do_not_taint_the_confirmed_static_delta() {
    let mut ranked = effect(ally(&[]), vec![action("speed", 40.)]);
    ranked["target"]["selection"] = json!("HIGHEST");
    ranked["target"]["ranking_key"] = json!("HP");
    let mut dynamic = effect(ally(&[]), vec![action("speed", 50.)]);
    dynamic["trigger"] = json!("AFTER_ACTION");
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(ally(&[]), vec![action("speed", 468.)]),
                ranked,
                dynamic,
            ],
        )],
        &[Nature::Fire],
    );
    let p = package(&c, Nature::Fire);
    assert_eq!(p.residual_terms.len(), 2);
    assert!(
        p.residual_terms
            .iter()
            .any(|t| t.availability == "PENDING_SELECTION")
    );
    assert!(
        p.residual_terms
            .iter()
            .any(|t| t.availability == "DYNAMIC_ACTIVATION")
    );
    assert_eq!(value(&p.facts, "stat:speed"), 468.);
    assert_eq!(package_diff(p, p).unwrap().numeric[0].delta, Some(0.));
}

#[test]
fn untyped_status_is_additional_to_baseline_while_full_profile_keeps_the_broad_guard() {
    for (target, expected) in [(ally(&[]), None), (enemy(&[]), Some(0.))] {
        let c = evaluate(
            &[ninja(
                0,
                vec![
                    effect(ally(&[]), vec![action("speed", 468.), action("hp", 165.)]),
                    effect(
                        target,
                        vec![
                            json!({"type":"APPLY_STATUS","status_id":"status:stun","duration_rounds":2}),
                        ],
                    ),
                ],
            )],
            &[Nature::Fire],
        );
        let p = package(&c, Nature::Fire);
        assert!(p.residual_terms[0].key.is_none());
        assert_eq!(p.residual_terms[0].availability, "UNKNOWN");
        assert!(
            p.residual_terms[0]
                .restrictions
                .iter()
                .any(|r| r == "ACTION_NOT_EVALUATED_STATICALLY")
        );
        assert!(
            package_diff(p, p)
                .unwrap()
                .numeric
                .iter()
                .all(|r| r.delta == Some(0.))
        );
        assert!(
            package_diff_for(p, p, PackageScope::LogicalProfile)
                .unwrap()
                .numeric
                .iter()
                .all(|r| r.delta == expected)
        );
    }
}

#[test]
fn earth_baseline_compares_468_and_165_without_cancelling_qualified_branches() {
    for extra in [40., 93.] {
        let build = |hp, qualified| {
            let mut target = ally(&["EARTH"]);
            target["roles"] = json!(["SUPPORT"]);
            evaluate(
                &[ninja(
                    0,
                    vec![
                        effect(ally(&[]), vec![action("speed", 468.), action("hp", hp)]),
                        effect(target, vec![action("speed", qualified)]),
                    ],
                )],
                &[Nature::Earth],
            )
        };
        let a = build(165., 40.);
        let b = build(155., extra);
        let pa = package(&a, Nature::Earth);
        let pb = package(&b, Nature::Earth);
        assert_eq!(pa.residual_terms[0].known_value, Some(40.));
        assert_eq!(pb.residual_terms[0].known_value, Some(extra));
        let d = package_diff(pa, pb).unwrap();
        let speed = d
            .numeric
            .iter()
            .find(|r| r.key.stat_id.0 == "stat:speed")
            .unwrap();
        assert_eq!(
            (speed.a.value, speed.b.value, speed.delta),
            (Some(468.), Some(468.), Some(0.))
        );
        assert_eq!(
            speed.change,
            if extra == 40. {
                Change::Unchanged
            } else {
                Change::Modified
            }
        );
        assert_eq!(
            d.numeric
                .iter()
                .find(|r| r.key.stat_id.0 == "stat:hp")
                .unwrap()
                .delta,
            Some(-10.)
        );
        // No cancellation inference: an unresolved logical profile total stays incomplete
        // even when the qualified branches happen to be identical.
        assert_eq!(
            package_diff_for(pa, pb, PackageScope::LogicalProfile)
                .unwrap()
                .numeric
                .iter()
                .find(|r| r.key.stat_id.0 == "stat:speed")
                .unwrap()
                .delta,
            None
        );
    }
}

#[test]
fn self_is_additional_to_nature_baseline_but_is_received_by_the_actual_member() {
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(ally(&[]), vec![action("speed", 468.)]),
                effect(
                    json!({"side":"SELF","selection":"ALL"}),
                    vec![action("speed", 93.)],
                ),
            ],
        )],
        &[Nature::Earth],
    );
    let p = package(&c, Nature::Earth);
    assert_eq!(value(&p.facts, "stat:speed"), 468.);
    assert_eq!(value(&c.applied[0].facts, "stat:speed"), 561.);
    assert_eq!(p.residual_terms[0].known_value, Some(93.));
    assert_eq!(package_diff(p, p).unwrap().numeric[0].delta, Some(0.));
}

#[test]
fn true_unknown_numeric_and_opaque_untyped_actions_still_block_baseline() {
    let mut unknown = effect(ally(&[]), vec![action("speed", 40.)]);
    unknown["calculation_support"] = json!("NONE");
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(ally(&[]), vec![action("speed", 468.), action("hp", 165.)]),
                unknown,
            ],
        )],
        &[Nature::Earth],
    );
    let p = package(&c, Nature::Earth);
    assert_eq!(p.residual_terms[0].availability, "UNKNOWN");
    let d = package_diff(p, p).unwrap();
    assert_eq!(
        d.numeric
            .iter()
            .find(|r| r.key.stat_id.0 == "stat:speed")
            .unwrap()
            .delta,
        None
    );
    assert_eq!(
        d.numeric
            .iter()
            .find(|r| r.key.stat_id.0 == "stat:hp")
            .unwrap()
            .delta,
        Some(0.)
    );
    let mut registry = c.source_registry.clone();
    registry[1].effect.target.roles = vec![NinjaRole::Support];
    let additional = query_package(&registry, p.query.clone(), true);
    assert_eq!(additional.residual_terms[0].availability, "UNKNOWN");
    assert!(!additional.residual_terms[0].blocks_nature_baseline);
    assert!(
        package_diff(&additional, &additional)
            .unwrap()
            .numeric
            .iter()
            .all(|r| r.delta == Some(0.))
    );
    let mut opaque = p.clone();
    opaque.residual_terms[0].key = None;
    opaque.residual_terms[0].source["original_action"] = Value::Null;
    assert!(
        package_diff(&opaque, p)
            .unwrap()
            .numeric
            .iter()
            .all(|r| r.delta.is_none())
    );
    let incomplete = query_package(&c.source_registry, p.query.clone(), false);
    assert!(
        package_diff(&incomplete, p)
            .unwrap()
            .numeric
            .iter()
            .all(|r| r.delta.is_none())
    );
}

#[test]
fn offensive_control_components_compare_separately_and_keep_enemy_selectors() {
    let build = |rate, resistance| {
        evaluate(
            &[ninja(
                0,
                vec![
                    effect(ally(&[]), vec![action("control_rate", rate)]),
                    effect(enemy(&[]), vec![action("control_resistance", resistance)]),
                ],
            )],
            &[Nature::Earth],
        )
    };
    let a = build(40., -20.);
    let mut reduction = action("control_resistance", 35.);
    reduction["operation"] = json!("REDUCE_PERCENT_POINTS");
    let b = evaluate(
        &[ninja(
            0,
            vec![
                effect(ally(&[]), vec![action("control_rate", 25.)]),
                effect(enemy(&[]), vec![reduction]),
            ],
        )],
        &[Nature::Earth],
    );
    let fa = control_offense_facts(package(&a, Nature::Earth));
    let fb = control_offense_facts(package(&b, Nature::Earth));
    let d = diff(&fa, &fb).unwrap();
    assert_eq!(d.numeric.len(), 2);
    for row in &d.numeric {
        assert_eq!(row.delta, Some(-15.));
    }
    assert!(
        d.numeric
            .iter()
            .all(|r| !r.key.stat_id.0.starts_with("basis:"))
    );
    assert_eq!(value(&fa, "stat:control_rate"), 40.);
    assert_eq!(value(&fa, "stat:control_resistance"), -20.);
    assert!(
        a.source_registry
            .iter()
            .flat_map(|o| &o.terms)
            .all(|t| t.projection.is_none())
    );
    let c = evaluate(
        &[ninja(
            0,
            vec![
                effect(enemy(&["FIRE"]), vec![action("control_resistance", -20.)]),
                effect(enemy(&["WATER"]), vec![action("control_resistance", -35.)]),
            ],
        )],
        &[Nature::Earth],
    );
    let f = control_offense_facts(package(&c, Nature::Earth));
    assert_eq!(f.numeric.len(), 2);
    assert_ne!(f.numeric[0].key.qualifiers, f.numeric[1].key.qualifiers);
    // Ranked/dynamic policies keep known magnitudes but never enter static component totals.
    let mut ranked = effect(enemy(&[]), vec![action("control_resistance", -50.)]);
    ranked["target"]["selection"] = json!("RANDOM");
    let c = evaluate(&[ninja(0, vec![ranked])], &[Nature::Earth]);
    assert!(
        control_offense_facts(package(&c, Nature::Earth))
            .numeric
            .is_empty()
    );
}

#[test]
fn control_offense_unknown_enemy_policy_never_becomes_known_absence_or_a_full_delta() {
    let known = effect(enemy(&[]), vec![action("control_resistance", -20.)]);
    let mut unknown = effect(enemy(&[]), vec![action("control_resistance", -40.)]);
    unknown["calculation_support"] = json!("NONE");
    for has_known in [true, false] {
        let c = evaluate(
            &[ninja(
                0,
                if has_known {
                    vec![known.clone(), unknown.clone()]
                } else {
                    vec![unknown.clone()]
                },
            )],
            &[Nature::Earth],
        );
        let b = evaluate(&[ninja(0, vec![known.clone()])], &[Nature::Earth]);
        let pa = package(&c, Nature::Earth);
        let pb = package(&b, Nature::Earth);
        let package = package_diff(pa, pb).unwrap();
        let d = control_offense_diff(pa, pb, &package).unwrap();
        assert_eq!(d.numeric.len(), 1);
        assert_eq!(d.numeric[0].a.state, State::Unknown);
        assert_eq!(
            d.numeric[0].a.value,
            if has_known { Some(-20.) } else { None }
        );
        assert_eq!(d.numeric[0].delta, None);
    }
}

#[test]
fn unsupported_dynamic_enemy_control_policy_cannot_taint_static_policy_delta() {
    let known = effect(enemy(&[]), vec![action("control_resistance", -20.)]);
    let mut dynamic = effect(enemy(&[]), vec![action("control_resistance", -40.)]);
    dynamic["trigger"] = json!("AFTER_ACTION");
    dynamic["actions"][0]["unrecognized_metadata"] = json!(true);
    let c = evaluate(&[ninja(0, vec![known, dynamic])], &[Nature::Earth]);
    let p = package(&c, Nature::Earth);
    assert!(
        p.residual_terms
            .iter()
            .any(|t| t.availability == "UNKNOWN" && t.source["activation"] == "DYNAMIC_ACTIVATION")
    );
    let d = control_offense_diff(p, p, &package_diff(p, p).unwrap()).unwrap();
    assert_eq!(d.numeric.len(), 1);
    assert_eq!(d.numeric[0].delta, Some(0.));
}

#[test]
fn unknown_baseline_without_a_known_contribution_is_not_zero() {
    let mut unknown = effect(ally(&[]), vec![action("speed", 40.)]);
    unknown["calculation_support"] = json!("NONE");
    let a = evaluate(&[ninja(0, vec![unknown])], &[Nature::Earth]);
    let b = evaluate(
        &[ninja(
            0,
            vec![effect(ally(&[]), vec![action("speed", 468.)])],
        )],
        &[Nature::Earth],
    );
    let d = package_diff(package(&a, Nature::Earth), package(&b, Nature::Earth)).unwrap();
    assert_eq!(d.numeric[0].a.state, State::Unknown);
    assert_eq!(d.numeric[0].a.value, None);
    assert_eq!(d.numeric[0].b.value, Some(468.));
    assert_eq!(d.numeric[0].delta, None);
}
