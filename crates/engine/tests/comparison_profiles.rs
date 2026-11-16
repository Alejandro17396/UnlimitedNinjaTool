use domain::*;
use engine::comparison::*;
use serde_json::{Value, json};

fn target(selection: &str, rank: Option<&str>, natures: &[&str]) -> Value {
    json!({"side":"ALLY","selection":selection,"include_self":true,"roles":[],"natures":natures,"combat_types":[],"character_ids":[],"character_group_ids":[],"is_main_character":null,"quantity":rank.map(|_|1),"ranking_key":rank})
}
fn effect(value: f64, selector: Value) -> Effect {
    serde_json::from_value(json!({"id":"e","trigger":"ALWAYS","resolution_timing":"IMMEDIATE","lifetime":{"type":"WHILE_SOURCE_ACTIVE"},"target":selector,"conditions":[],"chance":null,"calculation_support":"FULL","actions":[{"type":"MODIFY_STAT","stat_id":"stat:avoid_injury","operation":"ADD_PERCENT_POINTS","value":value,"stacking_rule":"ADDITIVE","cap_policy":null}]})).unwrap()
}
fn add(f: &mut Facts, mut e: Effect, name: &str) {
    e.id = name.into();
    f.effect(
        name.into(),
        name.into(),
        &e,
        json!({"origin":"NINJA","ninja_id":name}),
        vec!["FORMATION_CONTEXT_REQUIRED".into()],
    );
}
fn one(value: f64, selector: Value) -> Facts {
    let mut f = Facts::new(Domain::Ninja);
    add(&mut f, effect(value, selector), "source");
    f
}
fn compare(a: &Facts, b: &Facts) -> Vec<NumericDifference> {
    diff(a, b).unwrap().profiles
}
fn selected<'a>(rows: &'a [NumericDifference], rank: &str) -> &'a NumericDifference {
    rows.iter()
        .find(|r| {
            r.projection
                .as_ref()
                .unwrap()
                .included
                .iter()
                .any(|s| s["ranking_key"] == rank)
        })
        .unwrap()
}
#[test]
fn unrestricted_vs_nature_restricted_is_a_known_magnitude() {
    let a = one(20., target("ALL", None, &[]));
    let b = one(45., target("ALL", None, &["FIRE", "THUNDER"]));
    let rows = compare(&a, &b);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].a.value, rows[0].b.value, rows[0].delta),
        (Some(20.), Some(45.), Some(25.))
    );
    let p = rows[0].projection.as_ref().unwrap();
    assert_eq!(p.status, Comparability::DifferentCoverage);
    assert!(p.coverage.axes[0].a_unrestricted);
    assert_eq!(
        p.coverage.axes[0].shared,
        vec![json!("FIRE"), json!("THUNDER")]
    );
}

#[test]
fn exhaustive_role_exclusions_require_a_real_recipient() {
    let enemy = |roles: &[&str]| json!({"side":"ENEMY","selection":"ALL","roles":roles});
    let mut a = one(-30., enemy(&["VANGUARD", "ASSAULTER"]));
    add(&mut a, effect(-40., enemy(&["SUPPORT"])), "support");
    let b = one(-30., enemy(&[]));
    let rows = compare(&a, &b);
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .any(|r| r.a.value == Some(-30.) && r.delta == Some(0.))
    );
    assert!(
        rows.iter()
            .any(|r| r.a.value == Some(-40.) && r.delta == Some(10.))
    );
    // A qualified Support rule still leaves non-Fire Supports outside both policies.
    let mut a = one(-30., enemy(&["VANGUARD", "ASSAULTER"]));
    let mut qualified = enemy(&["SUPPORT"]);
    qualified["natures"] = json!(["FIRE"]);
    add(&mut a, effect(-40., qualified), "qualified");
    assert!(compare(&a, &b).iter().any(|r| r.a.state == State::Absent));
}
#[test]
fn equal_nature_sets_ignore_order_and_duplicates() {
    let a = one(40., target("ALL", None, &["FIRE", "WATER", "FIRE"]));
    let b = one(50., target("ALL", None, &["WATER", "FIRE"]));
    let r = compare(&a, &b).remove(0);
    assert_eq!(r.delta, Some(10.));
    assert_eq!(r.projection.unwrap().status, Comparability::Comparable);
}
#[test]
fn partial_nature_overlap_and_disjoint_coverage_do_not_erase_known_amounts() {
    let a = one(40., target("ALL", None, &["FIRE", "THUNDER", "WATER"]));
    let b = one(50., target("ALL", None, &["FIRE", "THUNDER", "EARTH"]));
    let r = compare(&a, &b).remove(0);
    let p = r.projection.unwrap();
    assert_eq!(r.delta, Some(10.));
    assert_eq!(
        p.coverage.axes[0].shared,
        vec![json!("FIRE"), json!("THUNDER")]
    );
    assert_eq!(p.coverage.axes[0].a_only, vec![json!("WATER")]);
    assert_eq!(p.coverage.axes[0].b_only, vec![json!("EARTH")]);
    let b = one(50., target("ALL", None, &["EARTH"]));
    let r = compare(&a, &b).remove(0);
    assert_eq!(r.delta, Some(10.));
    assert!(r.projection.unwrap().coverage.disjoint);
}
#[test]
fn all_vs_highest_hp_and_attack_project_selected_and_other_recipients() {
    for rank in ["HP", "ATTACK"] {
        let a = one(50., target("HIGHEST", Some(rank), &[]));
        let b = one(40., target("ALL", None, &[]));
        let rows = compare(&a, &b);
        assert_eq!(rows.len(), 2);
        let r = selected(&rows, rank);
        assert_eq!(
            (r.a.value, r.b.value, r.delta),
            (Some(50.), Some(40.), Some(-10.))
        );
        assert_eq!(
            r.projection.as_ref().unwrap().status,
            Comparability::DifferentDistribution
        );
        let other = rows
            .iter()
            .find(|r| !r.projection.as_ref().unwrap().excluded.is_empty())
            .unwrap();
        assert_eq!(
            (other.a.value, other.b.value, other.delta),
            (Some(0.), Some(40.), Some(40.))
        );
    }
}
#[test]
fn all_plus_selected_accumulates_compatible_sources_with_breakdown() {
    let mut a = one(20., target("ALL", None, &[]));
    add(
        &mut a,
        effect(15., target("HIGHEST", Some("ATTACK"), &[])),
        "extra",
    );
    let b = one(30., target("ALL", None, &[]));
    let rows = compare(&a, &b);
    let r = selected(&rows, "ATTACK");
    assert_eq!(
        (r.a.value, r.b.value, r.delta),
        (Some(35.), Some(30.), Some(-5.))
    );
    assert_eq!(r.a.parts.len(), 2);
    assert_eq!(
        r.a.parts.iter().map(|p| p.value).collect::<Vec<_>>(),
        vec![Some(20.), Some(15.)]
    );
    let other = rows
        .iter()
        .find(|r| !r.projection.as_ref().unwrap().excluded.is_empty())
        .unwrap();
    assert_eq!(other.delta, Some(10.));
    let reverse = compare(&b, &a);
    assert_eq!(selected(&reverse, "ATTACK").delta, Some(5.));
    assert!(
        compare(&a, &a)
            .iter()
            .all(|r| r.change == Change::Unchanged)
    );
}
#[test]
fn highest_hp_vs_attack_keeps_possible_intersections_as_scenarios() {
    let a = one(50., target("HIGHEST", Some("HP"), &[]));
    let b = one(40., target("HIGHEST", Some("ATTACK"), &[]));
    let rows = compare(&a, &b);
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .all(|r| r.projection.as_ref().unwrap().status == Comparability::ScenarioDependent)
    );
    let shared = rows
        .iter()
        .find(|r| r.projection.as_ref().unwrap().included.len() == 2)
        .unwrap();
    assert_eq!(shared.delta, Some(-10.));
    assert!(
        rows.iter()
            .any(|r| r.a.value == Some(50.) && r.b.value == Some(0.))
    );
    assert!(
        rows.iter()
            .any(|r| r.a.value == Some(0.) && r.b.value == Some(40.))
    );
}
#[test]
fn multiple_compatible_sources_sum_but_operations_caps_and_stacking_never_merge() {
    let mut a = one(20., target("ALL", None, &[]));
    add(&mut a, effect(15., target("ALL", None, &[])), "another");
    let b = one(30., target("ALL", None, &[]));
    assert_eq!(compare(&a, &b)[0].a.value, Some(35.));
    for (field, value) in [
        ("operation", json!("ADD_FLAT")),
        ("cap_policy", json!("CAN_EXCEED_CAP")),
        ("stacking_rule", json!("MAX_ONLY")),
    ] {
        let mut raw = json!(effect(99., target("ALL", None, &[])));
        raw["actions"][0][field] = value;
        let mut side = a.clone();
        add(&mut side, serde_json::from_value(raw).unwrap(), "different");
        let rows = compare(&side, &b);
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|r| r.a.value == Some(35.)));
        assert!(!rows.iter().any(|r| r.a.value == Some(134.)));
        if field == "stacking_rule" {
            assert!(rows.iter().any(|r| r.delta.is_none()));
        }
    }
}
#[test]
fn dynamic_activation_never_becomes_a_profile_even_with_an_opaque_extension() {
    for mutation in [
        json!({"trigger":"AFTER_SKILL"}),
        json!({"chance":40,"chance_scope":"PER_ACTIVATION"}),
        json!({"conditions":[{"type":"HP_BELOW","value":50}]}),
        json!({"lifetime":{"type":"TIMED","duration_rounds":2}}),
        json!({"resolution_timing":"AFTER_ACTION"}),
    ] {
        let mut raw = json!(effect(50., target("ALL", None, &[])));
        for (k, v) in mutation.as_object().unwrap() {
            raw[k] = v.clone();
        }
        raw["opaque_extension"] = json!(true);
        let mut f = Facts::new(Domain::Ninja);
        add(&mut f, serde_json::from_value(raw).unwrap(), "dynamic");
        assert!(f.profile_contributions.is_empty());
        assert!(compare(&f, &f).is_empty());
        assert_eq!(f.effects.len(), 1);
    }
}
#[test]
fn overlapping_coverage_inside_one_side_is_partitioned_before_summing() {
    let mut a = one(20., target("ALL", None, &[]));
    add(&mut a, effect(15., target("ALL", None, &["FIRE"])), "fire");
    let b = one(30., target("ALL", None, &[]));
    let rows = compare(&a, &b);
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .any(|r| r.a.value == Some(35.) && r.delta == Some(-5.))
    );
    assert!(
        rows.iter()
            .any(|r| r.a.value == Some(20.) && r.delta == Some(10.))
    );
}
#[test]
fn broken_references_and_unknown_mechanics_do_not_become_zero() {
    let a = one(20., target("ALL", None, &[]));
    let mut b = Facts::new(Domain::Ninja);
    b.evaluable = false;
    let r = compare(&a, &b).remove(0);
    assert_eq!(r.b.state, State::Unavailable);
    assert_eq!(r.b.value, None);
    assert_eq!(r.delta, None);
    let mut raw = json!(effect(50., target("ALL", None, &[])));
    raw["actions"][0]["opaque"] = json!(true);
    let mut b = Facts::new(Domain::Ninja);
    add(&mut b, serde_json::from_value(raw).unwrap(), "unsupported");
    let rows = compare(&b, &b);
    assert_eq!(
        rows[0].projection.as_ref().unwrap().status,
        Comparability::NotComparable
    );
    assert_eq!(rows[0].a.value, Some(50.));
    assert_eq!(rows[0].delta, None);
}

#[test]
fn canonical_default_additive_stacking_and_received_ledger_are_not_double_counted() {
    let mut a = one(20., target("ALL", None, &[]));
    let mut extra = effect(15., target("ALL", None, &[]));
    if let EffectAction::ModifyStat { stacking_rule, .. } = &mut extra.actions[0] {
        *stacking_rule = None;
    }
    add(&mut a, extra, "extra");
    let b = one(35., target("ALL", None, &[]));
    let rows = compare(&a, &b);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].a.value, Some(35.));
    assert_eq!(rows[0].change, Change::Unchanged);
    // Base piece entries share a source and must all survive; only literal effect ledger
    // occurrences are replaced by their complete recipient policy.
    let mut gear = Facts::new(Domain::Equipment);
    for value in [20., 15.] {
        gear.contribute(
            &engine::LedgerEntry {
                source_id: "set".into(),
                source_actor_id: "source".into(),
                actor_id: "wearer".into(),
                source_effect_id: None,
                source_piece_id: Some("piece".into()),
                stat_id: "stat:avoid_injury".into(),
                operation: Operation::AddPercentPoints,
                value,
                stacking_rule: None,
                cap_policy: None,
            },
            json!({"origin":"EQUIPMENT","build_source":{"piece_id":"piece"}}),
            json!({}),
        );
    }
    assert_eq!(compare(&gear, &gear)[0].a.value, Some(35.));
}

#[test]
fn selected_populations_keep_their_coverage_and_missing_rank_is_not_invented() {
    let a = one(20., target("HIGHEST", Some("HP"), &["FIRE"]));
    let b = one(40., target("HIGHEST", Some("HP"), &["WATER"]));
    let rows = compare(&a, &b);
    assert!(!rows.is_empty());
    assert!(
        rows.iter()
            .all(|r| r.a.value == Some(0.) || r.b.value == Some(0.))
    );
    let a = one(20., target("HIGHEST", None, &[]));
    let r = compare(&a, &a).remove(0);
    assert_eq!(r.a.value, Some(20.));
    assert_eq!(r.delta, None);
    assert_eq!(r.projection.unwrap().status, Comparability::NotComparable);
}

#[test]
fn derived_defensive_equivalence_keeps_self_and_unknown_opponent_context() {
    let mut a = Facts::new(Domain::Ninja);
    a.opponent = Some(OpponentScope {
        gender: None,
        role: None,
        nature: Some(Nature::Fire),
    });
    a.contribute(&engine::LedgerEntry{source_id:"n".into(),source_actor_id:"n".into(),actor_id:"n".into(),source_effect_id:Some("defensive".into()),source_piece_id:None,stat_id:"stat:control_resistance".into(),operation:Operation::AddPercentPoints,value:20.,stacking_rule:None,cap_policy:None},json!({"origin":"NINJA","effect_id":"defensive"}),json!({"target":target("ALL",None,&[]),"defensive_equivalence":{"side":"ENEMY"},"opponent":a.opponent}));
    let b = Facts::new(Domain::Ninja);
    let row = compare(&a, &b).remove(0);
    assert_eq!(row.key.recipient, "FRIENDLY");
    assert_eq!(row.b.state, State::Unknown);
    assert_eq!(row.b.value, None);
    assert_eq!(row.delta, None);
}

#[test]
fn independent_one_ally_and_random_choices_do_not_assume_the_same_recipient() {
    for selection in ["ALL", "RANDOM"] {
        let mut selector = target(selection, None, &[]);
        selector["quantity"] = json!(1);
        let mut a = one(20., selector.clone());
        add(&mut a, effect(15., selector.clone()), "independent");
        let b = one(30., target("ALL", None, &[]));
        let rows = compare(&a, &b);
        assert!(
            rows.iter()
                .all(|r| r.projection.as_ref().unwrap().status == Comparability::ScenarioDependent)
        );
        assert!(rows.iter().any(|r| r.a.value == Some(35.))); // only under the shared-choice assumption
        assert!(rows.iter().any(|r| r.a.value == Some(20.)));
        assert!(rows.iter().any(|r| r.a.value == Some(15.)));
        assert!(
            compare(&a, &a)
                .iter()
                .all(|r| r.change == Change::Unchanged)
        );
    }
}

fn with_actor(mut f: Facts) -> Facts {
    f.self_actor=Some(serde_json::from_value(json!({"actor_id":"self","team":"friendly","character_id":"ninja:test","role":"SUPPORT","combat_type":"GENJUTSU","nature":"NONE","active":true,"alive":true})).unwrap());
    f
}

#[test]
fn player_potential_has_independent_witnesses_and_one_enemy_per_layer() {
    use engine::comparison::player::{self, Audience};
    let mut a = with_actor(one(40., target("ALL", None, &["FIRE"])));
    add(
        &mut a,
        effect(35., target("ALL", None, &["EARTH"])),
        "exclusive",
    );
    let b = with_actor(one(50., target("ALL", None, &["WATER"])));
    let p = player::compare(&a, &b);
    let r = p
        .impact_potential
        .iter()
        .find(|r| r.audience == Audience::Own)
        .unwrap();
    assert_eq!((r.a.value, r.b.value), (Some(40.), Some(50.)));
    assert_eq!(r.a.natures, vec![Nature::Fire]);
    assert_eq!(r.b.natures, vec![Nature::Water]);
    let captured = p
        .captured
        .iter()
        .find(|r| r.audience == Audience::Own)
        .unwrap();
    assert_eq!((captured.a.value, captured.b.value), (Some(0.), Some(0.)));
    for (role, points) in [("SUPPORT", 20.), ("ASSAULTER", 30.)] {
        let mut suppress = effect(
            points,
            json!({"side":"ENEMY","selection":"ALL","roles":[role]}),
        );
        if let EffectAction::ModifyStat {
            stat_id, operation, ..
        } = &mut suppress.actions[0]
        {
            *stat_id = "stat:damage_rate".into();
            *operation = Operation::ReducePercentPoints;
        }
        add(&mut a, suppress, role);
    }
    let mut random = effect(99., target("RANDOM", None, &[]));
    random.target.quantity = Some(1);
    add(&mut a, random, "random");
    let p = player::compare(&a, &b);
    let mut amounts = p
        .impact_potential
        .iter()
        .filter(|r| r.audience == Audience::Own)
        .map(|r| r.a.value.unwrap() as i32)
        .collect::<Vec<_>>();
    amounts.sort();
    assert_eq!(amounts, vec![40, 60, 70]);
    assert!(p.a.iter().any(|t| t.conditional && t.value == Some(99.)));
    assert!(
        p.individual
            .iter()
            .any(|r| r.a.value == Some(-30.) && r.audience == Audience::Enemies)
    );
}
#[test]
fn player_final_damage_keeps_both_directions_and_activation_separate() {
    use engine::comparison::player::{self, Audience};
    let mut a = with_actor(one(75., target("ALL", None, &[])));
    let b = with_actor(Facts::new(Domain::Ninja));
    for (side, stat, value, trigger, op) in [
        (
            "SELF",
            "stat:final_damage",
            12.,
            "ALWAYS",
            Operation::AddPercentPoints,
        ),
        (
            "ENEMY",
            "stat:final_damage_reduction",
            8.,
            "ALWAYS",
            Operation::ReducePercentPoints,
        ),
        (
            "SELF",
            "stat:final_damage_reduction",
            22.,
            "ALWAYS",
            Operation::AddPercentPoints,
        ),
        (
            "ENEMY",
            "stat:final_damage",
            4.,
            "ALWAYS",
            Operation::ReducePercentPoints,
        ),
        (
            "SELF",
            "stat:final_damage",
            100.,
            "AFTER_SKILL",
            Operation::AddPercentPoints,
        ),
        (
            "SELF",
            "stat:final_damage",
            1.3,
            "ALWAYS",
            Operation::MultiplyCurrent,
        ),
        (
            "SELF",
            "stat:final_damage_received",
            9.,
            "ALWAYS",
            Operation::AddPercentPoints,
        ),
    ] {
        let mut e = effect(value, json!({"side":side,"selection":"ALL"}));
        e.trigger = trigger.into();
        if let EffectAction::ModifyStat {
            stat_id,
            operation,
            stacking_rule,
            ..
        } = &mut e.actions[0]
        {
            *stat_id = stat.into();
            *operation = op;
            if op == Operation::MultiplyCurrent {
                *stacking_rule = Some("MULTIPLY_CURRENT".into());
            }
        }
        add(&mut a, e, &format!("{trigger}-{side}-{stat}-{value}"));
    }
    let views = player::compare(&a, &b);
    let own: Vec<_> = views
        .impact_captured
        .iter()
        .filter(|r| r.audience == Audience::Own)
        .collect();
    assert_eq!(own.len(), 3);
    for (basis, total, parts) in [
        ("basis:FINAL_DAMAGE_OFFENSE", 20., 2),
        ("basis:FINAL_DAMAGE_DEFENSE", 26., 2),
        ("basis:DAMAGE_AVOID_DEFENSE", 75., 1),
    ] {
        let r = own.iter().find(|r| r.stat == basis).unwrap();
        assert_eq!((r.a.value, r.a.parts.len()), (Some(total), parts));
        assert_eq!(r.outcome, "A");
    }
    assert!(
        views
            .a
            .iter()
            .any(|t| t.conditional && t.value == Some(100.))
    );
    assert!(
        views
            .a
            .iter()
            .any(|t| t.operation == Operation::MultiplyCurrent)
    );
}

#[test]
fn mixed_layers_require_evaluable_cells_and_keep_distinct_policies_and_witnesses() {
    use engine::comparison::player::{self, Audience};
    let mut a = with_actor(one(40., target("ALL", None, &["FIRE"])));
    let b = with_actor(Facts::new(Domain::Ninja));
    let mut extra = effect(35., target("ALL", None, &["EARTH"]));
    if let EffectAction::ModifyStat { cap_policy, .. } = &mut extra.actions[0] {
        *cap_policy = Some(CapPolicy::CanExceedCap);
    }
    add(&mut a, extra, "separate cap");
    let v = player::compare(&a, &b);
    let own: Vec<_> = v
        .potential_links
        .iter()
        .filter(|l| l.audience == Audience::Own)
        .collect();
    assert_eq!(own.len(), 2);
    assert!(own.iter().all(|l| !l.complete && l.cases.len() == 1));
    assert_eq!(v.impact_potential[own[0].cases[0][1]].a.value, Some(40.));
    assert!(
        own.iter()
            .any(|l| v.potential[l.cases[0][0]].a.natures == [Nature::Earth])
    );
    let mut unavailable = b;
    unavailable.evaluable = false;
    let v = player::compare(&a, &unavailable);
    assert!(v.captured_links.iter().all(|l| !l.complete));
}

fn cc_reduction(value: f64, op: Operation) -> Effect {
    let mut e = effect(value, target("ALL", None, &[]));
    e.target.side = Side::Enemy;
    if let EffectAction::ModifyStat {
        stat_id, operation, ..
    } = &mut e.actions[0]
    {
        *stat_id = "stat:control_rate".into();
        *operation = op;
    }
    e
}
fn cc_buff(value: f64, natures: &[&str]) -> Effect {
    let mut e = effect(value, target("ALL", None, natures));
    if let EffectAction::ModifyStat { stat_id, .. } = &mut e.actions[0] {
        *stat_id = "stat:control_resistance".into();
    }
    e
}
#[test]
fn certified_enemy_control_reduction_shares_the_cc_dimension_once() {
    for (value, op) in [
        (25., Operation::ReducePercentPoints),
        (-25., Operation::AddPercentPoints),
    ] {
        let mut a = with_actor(Facts::new(Domain::Ninja));
        add(&mut a, cc_reduction(value, op), "reduction");
        // The canonical received equivalence is NOT an extra contribution in the profile.
        a.contribute(
            &engine::LedgerEntry {
                source_id: "n".into(),
                source_actor_id: "self".into(),
                actor_id: "self".into(),
                source_effect_id: Some("reduction".into()),
                source_piece_id: None,
                stat_id: "stat:control_resistance".into(),
                operation: Operation::AddPercentPoints,
                value: 25.,
                stacking_rule: Some("ADDITIVE".into()),
                cap_policy: None,
            },
            json!({"origin":"NINJA","ninja_id":"reduction","effect_id":"reduction"}),
            json!({"defensive_equivalence":{"side":"ENEMY"}}),
        );
        // Even when an enemy actor made the literal action appear in a ledger, it remains
        // source evidence for this dimension, never a second comparable advantage.
        a.contribute(
            &engine::LedgerEntry {
                source_id: "n".into(),
                source_actor_id: "self".into(),
                actor_id: "enemy".into(),
                source_effect_id: Some("reduction".into()),
                source_piece_id: None,
                stat_id: "stat:control_rate".into(),
                operation: op,
                value,
                stacking_rule: Some("ADDITIVE".into()),
                cap_policy: None,
            },
            json!({"origin":"NINJA","ninja_id":"reduction","effect_id":"reduction"}),
            json!({}),
        );
        let mut b = with_actor(Facts::new(Domain::Ninja));
        add(&mut b, cc_buff(25., &["FIRE", "WATER"]), "buff");
        let rows = compare(&a, &b);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.key.stat_id.0, "stat:control_resistance");
        assert_eq!(
            (row.a.value, row.b.value, row.delta),
            (Some(25.), Some(25.), Some(0.))
        );
        assert_eq!(row.a.parts.len(), 1);
        assert_eq!(
            row.a.parts[0].source["original_action"]["stat_id"],
            "stat:control_rate"
        );
        let p = row.projection.as_ref().unwrap();
        assert!(p.has_defensive_equivalent);
        assert!(p.coverage.different);
        assert_eq!(
            p.self_a.as_ref().unwrap().state,
            SelfEligibilityState::Guaranteed
        );
        assert_eq!(
            p.self_b.as_ref().unwrap().state,
            SelfEligibilityState::Configurable
        );
        assert_eq!(
            p.self_b.as_ref().unwrap().natures,
            vec![Nature::Fire, Nature::Water]
        );
        assert!(!p.self_b.as_ref().unwrap().current_eligible);
        assert_eq!(a.effects[0].semantics["target"]["side"], "ENEMY");
    }
}
#[test]
fn self_nature_options_use_one_assignment_across_all_sources_and_stats() {
    let mut a = with_actor(Facts::new(Domain::Ninja));
    add(&mut a, cc_buff(25., &["FIRE"]), "cc");
    add(
        &mut a,
        effect(30., target("ALL", None, &["WATER"])),
        "avoid",
    );
    add(&mut a, cc_buff(15., &["WATER"]), "other_cc");
    let options = self_nature_options(&a);
    assert_eq!(options.len(), Nature::ALL.len());
    for option in &options {
        let ids: Vec<_> = option
            .contributions
            .iter()
            .map(|c| c.source["effect_id"].as_str().unwrap())
            .collect();
        assert!(!(ids.contains(&"cc") && ids.contains(&"avoid")));
    }
    assert_eq!(
        options
            .iter()
            .find(|o| o.nature == Nature::Fire)
            .unwrap()
            .contributions
            .len(),
        1
    );
    assert_eq!(
        options
            .iter()
            .find(|o| o.nature == Nature::Water)
            .unwrap()
            .contributions
            .len(),
        2
    );
    let rows = compare(&a, &a);
    assert!(
        !rows
            .iter()
            .any(|r| r.key.stat_id.0 == "stat:control_resistance" && r.a.value == Some(40.))
    );
    assert!(
        rows.iter()
            .filter_map(|r| r.projection.as_ref())
            .filter_map(|p| p.self_a.as_ref())
            .all(|s| s.state == SelfEligibilityState::Impossible || !s.natures.is_empty())
    );
}
#[test]
fn lowest_hp_self_is_a_condition_on_the_baseline_not_an_extra_stat() {
    let mut selector = target("ALL", None, &[]);
    selector["side"] = json!("SELF");
    let mut a = with_actor(one(75., selector.clone()));
    add(
        &mut a,
        effect(50., target("LOWEST", Some("CURRENT_HP"), &[])),
        "lowest",
    );
    let b = with_actor(one(80., selector));
    let rows = compare(&a, &b);
    let self_rows: Vec<_> = rows
        .iter()
        .filter(|r| r.projection.as_ref().unwrap().audience == Audience::SelfOnly)
        .collect();
    assert_eq!(self_rows.len(), 2);
    let baseline = self_rows.iter().find(|r| r.a.value == Some(75.)).unwrap();
    let selected = self_rows.iter().find(|r| r.a.value == Some(125.)).unwrap();
    assert_eq!(baseline.b.value, Some(80.));
    assert_eq!(baseline.delta, Some(5.));
    assert_eq!(selected.b.value, Some(80.));
    assert_eq!(selected.delta, Some(-45.));
    assert!(
        !baseline
            .projection
            .as_ref()
            .unwrap()
            .self_a
            .as_ref()
            .unwrap()
            .conditions[0]
            .selected
    );
    assert!(
        selected
            .projection
            .as_ref()
            .unwrap()
            .self_a
            .as_ref()
            .unwrap()
            .conditions[0]
            .selected
    );
    assert!(self_rows.iter().all(|r| {
        r.projection
            .as_ref()
            .unwrap()
            .self_a
            .as_ref()
            .unwrap()
            .state
            == SelfEligibilityState::ScenarioDependent
    }));
    assert_eq!(
        rows.iter()
            .filter(|r| r.projection.as_ref().unwrap().audience == Audience::OtherRecipients)
            .count(),
        1
    );
}

#[test]
fn scoped_equivalence_requires_the_canonical_opponent_qualification() {
    let mut e = cc_reduction(-25., Operation::AddPercentPoints);
    e.target.natures = vec![Nature::Fire];
    let mut a = with_actor(Facts::new(Domain::Ninja));
    add(&mut a, e.clone(), "scoped");
    let b = with_actor(one(25., target("ALL", None, &[])));
    let rows = compare(&a, &b);
    let cc = rows
        .iter()
        .find(|r| r.key.stat_id.0 == "stat:control_resistance")
        .unwrap();
    assert_eq!(cc.a.state, State::Unknown);
    assert_eq!(cc.delta, None);
    assert_eq!(
        cc.projection
            .as_ref()
            .unwrap()
            .self_a
            .as_ref()
            .unwrap()
            .state,
        SelfEligibilityState::Unknown
    );
    assert!(
        self_nature_options(&a)
            .iter()
            .all(|o| o.contributions.is_empty())
    );
    a.profile_contributions.clear();
    a.opponent = Some(OpponentScope {
        gender: None,
        role: None,
        nature: Some(Nature::Fire),
    });
    add(&mut a, e, "scoped");
    let rows = compare(&a, &a);
    assert_eq!(rows[0].a.value, Some(25.));
    assert_eq!(
        rows[0]
            .projection
            .as_ref()
            .unwrap()
            .self_a
            .as_ref()
            .unwrap()
            .state,
        SelfEligibilityState::Guaranteed
    );
    assert!(rows[0].key.qualifiers.get("enemy_qualification").is_some());
}

#[test]
fn self_exclusion_and_missing_traits_are_not_configurable_nature_guarantees() {
    let mut excluded = target("ALL", None, &["FIRE"]);
    excluded["include_self"] = json!(false);
    let a = with_actor(one(25., excluded));
    assert_eq!(
        compare(&a, &a)[0]
            .projection
            .as_ref()
            .unwrap()
            .self_a
            .as_ref()
            .unwrap()
            .state,
        SelfEligibilityState::Impossible
    );
    assert!(
        self_nature_options(&a)
            .iter()
            .all(|o| o.contributions.is_empty())
    );
    let mut e = cc_buff(25., &["FIRE"]);
    e.target.genders = vec![Gender::Female];
    let mut a = with_actor(Facts::new(Domain::Ninja));
    add(&mut a, e, "gender");
    assert_eq!(
        compare(&a, &a)[0]
            .projection
            .as_ref()
            .unwrap()
            .self_a
            .as_ref()
            .unwrap()
            .state,
        SelfEligibilityState::Unknown
    );
    assert!(
        self_nature_options(&a)
            .iter()
            .all(|o| o.contributions.is_empty())
    );
}
