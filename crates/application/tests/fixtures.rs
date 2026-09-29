use application::*;
use domain::*;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn check(path: &str) {
    let case = load_case(&root().join(path)).unwrap();
    let result = evaluate_case(&root(), &case).unwrap();
    assert!(
        case.failures(&result).is_empty(),
        "{:?}",
        case.failures(&result)
    );
}
#[test]
fn natsu_aw2_replaces_aw1() {
    check("data/tests/static/natsu_aw2_replacement.json");
}
#[test]
fn nezuko_nature_targeting() {
    check("data/tests/static/nezuko_nature_targeting.json");
}
#[test]
fn senju_full_set() {
    check("data/tests/static/senju_full_set.json");
}
#[test]
fn yin_yang_static_separates_skill_events() {
    check("data/tests/static/yin_yang_full_set_genjutsu.json");
}
#[test]
fn shodai_aw3_cancels_only_aw2() {
    check("data/tests/resolution/shodai_aw3_cancels_aw2.json");
}

#[test]
fn five_content_fixtures_round_trip_without_losing_source_data() {
    for path in [
        "ninjas/natsu_dragneel.json",
        "ninjas/kamado_nezuko.json",
        "ninjas/shodai_hokage.json",
        "equipment/yin_yang.json",
        "accessories/senju.json",
    ] {
        let raw: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(root().join("data/examples").join(path)).unwrap(),
        )
        .unwrap();
        let parsed = parse_content(&raw.to_string()).unwrap();
        let serialized = serde_json::to_value(parsed).unwrap();
        assert_subset(&raw, &serialized);
    }
}
fn assert_subset(original: &serde_json::Value, output: &serde_json::Value) {
    match original {
        serde_json::Value::Object(fields) => {
            for (key, value) in fields {
                assert_subset(value, &output[key]);
            }
        }
        serde_json::Value::Array(values) => {
            assert_eq!(values.len(), output.as_array().unwrap().len());
            for (i, value) in values.iter().enumerate() {
                assert_subset(value, &output[i]);
            }
        }
        serde_json::Value::Number(n) => assert_eq!(n.as_f64(), output.as_f64()),
        _ => assert_eq!(original, output),
    }
}
#[test]
fn malformed_content_is_rejected_before_evaluation() {
    let mut value: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("data/examples/ninjas/natsu_dragneel.json")).unwrap(),
    )
    .unwrap();
    value["talent"]["effects"][0]["chance"] = 101.into();
    assert!(
        parse_content(&value.to_string())
            .unwrap_err()
            .to_string()
            .contains("chance")
    );
    value["talent"]["effects"][0]["chance"] = 100.into();
    value["talent"]["effects"][0]["actions"][0]
        .as_object_mut()
        .unwrap()
        .remove("stat_id");
    assert!(parse_content(&value.to_string()).is_err());
}
#[test]
fn unknown_combat_type_and_none_nature_remain_distinct() {
    let Content::NinjaDefinition(d) =
        load_content(&root().join("data/examples/ninjas/shodai_hokage.json")).unwrap()
    else {
        panic!()
    };
    // Shodai's combat type is recorded from the Stats Card; an unrecorded one must stay `None`.
    assert_eq!(d.combat_type, Some(domain::CombatType::Taijutsu));
    let mut unrecorded: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("data/examples/ninjas/shodai_hokage.json")).unwrap(),
    )
    .unwrap();
    unrecorded["combat_type"] = serde_json::Value::Null;
    let Content::NinjaDefinition(unrecorded) = parse_content(&unrecorded.to_string()).unwrap()
    else {
        panic!()
    };
    assert_eq!(unrecorded.combat_type, None);
    let case = load_case(&root().join("data/tests/static/nezuko_nature_targeting.json")).unwrap();
    assert_eq!(case.actors[0].nature, Nature::None);
}

#[test]
fn nested_awakening_effects_use_the_existing_effect_schema() {
    let mut value: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("data/examples/ninjas/natsu_dragneel.json")).unwrap(),
    )
    .unwrap();
    value["talent_awakenings"][0]["operations"][0]["effects"][0]["chance"] = 101.into();
    assert!(
        parse_content(&value.to_string())
            .unwrap_err()
            .to_string()
            .contains("talent_awakenings/0/operations/0/effects/0")
    );
}

#[test]
fn all_reference_totals_and_ledger_contributions_match_python_report() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "../../../data/tests/reference-test-report.json"
    ))
    .unwrap();
    for reference in report["tests"].as_array().unwrap() {
        let case = load_case(&root().join(reference["path"].as_str().unwrap())).unwrap();
        let actual = evaluate_case(&root(), &case).unwrap();
        let expected = &reference["result"];
        assert_eq!(
            actual.totals.len(),
            expected["totals"].as_array().unwrap().len(),
            "{}",
            case.id
        );
        for total in expected["totals"].as_array().unwrap() {
            let operation: Operation = serde_json::from_value(total["operation"].clone()).unwrap();
            assert_eq!(
                actual.total(
                    &total["actor_id"].as_str().unwrap().into(),
                    &total["stat_id"].as_str().unwrap().into(),
                    operation
                ),
                total["value"].as_f64().unwrap(),
                "{}: {total}",
                case.id
            );
        }
        assert_eq!(
            actual.active_effect_ids,
            serde_json::from_value(expected["active_effect_ids"].clone()).unwrap()
        );
        assert_eq!(
            actual.excluded_triggers,
            serde_json::from_value(expected["excluded_triggers"].clone()).unwrap()
        );
        assert_eq!(
            actual.immunities.len(),
            expected["immunities"].as_array().unwrap().len()
        );
        // Piece iteration in Python used a set, so compare contribution multisets.
        let fields = [
            "actor_id",
            "stat_id",
            "operation",
            "value",
            "source_effect_id",
            "source_piece_id",
            "stacking_rule",
            "cap_policy",
        ];
        let signature = |entry: &serde_json::Value| {
            fields
                .iter()
                .map(|key| {
                    if *key == "value" {
                        entry[*key].as_f64().unwrap().to_string()
                    } else {
                        entry[*key].to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("|")
        };
        let actual_json = serde_json::to_value(&actual.ledger).unwrap();
        let mut actual_entries = actual_json
            .as_array()
            .unwrap()
            .iter()
            .map(&signature)
            .collect::<Vec<_>>();
        let mut expected_entries = expected["ledger"]
            .as_array()
            .unwrap()
            .iter()
            .map(&signature)
            .collect::<Vec<_>>();
        actual_entries.sort();
        expected_entries.sort();
        assert_eq!(actual_entries, expected_entries, "{}", case.id);
    }
}
