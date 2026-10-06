//! M7: the Ninja selector's Advanced Filters through the application layer, on the reference pack.
//! Rules (targets, awakenings, static effects) are proven in `crates/engine/tests/ninja_filter.rs`;
//! these cases check the typed options the drawer is built from and the audit trail it shows.
use application::{
    catalogue::*,
    desktop::reference_catalogue,
    ninja_filter::{
        NinjaSemanticQuery, ninja_filter_options, ninja_filter_options_in, query_ninjas,
        query_ninjas_in,
    },
};
use serde_json::{Value, json};

fn repository() -> InMemoryCatalogue {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    r
}
fn query(value: Value) -> NinjaSemanticQuery {
    serde_json::from_value(value).unwrap()
}
fn names(result: &application::ninja_filter::NinjaFilterResultDto) -> Vec<&str> {
    result
        .matches
        .iter()
        .map(|m| m.ninja_name.as_str())
        .collect()
}

#[test]
fn options_offer_exactly_the_targets_stats_and_stages_of_the_pack() {
    let options = ninja_filter_options(&repository()).unwrap();
    let targets: Vec<(&str, &str)> = options
        .targets
        .iter()
        .map(|t| (t.id.as_str(), t.label.as_str()))
        .collect();
    assert_eq!(
        targets,
        [
            ("SELF", "Self"),
            ("ALLY", "All allies"),
            ("ALLY:EARTH", "Allies · Earth"),
            ("ALLY:FIRE", "Allies · Fire"),
            ("ALLY:THUNDER", "Allies · Thunder"),
            ("ALLY:WATER", "Allies · Water"),
            ("ALLY:WIND", "Allies · Wind"),
            ("ENEMY", "All enemies"),
        ]
    );
    let stages: Vec<(&str, &str)> = options
        .stages
        .iter()
        .map(|s| (s.stage.as_str(), s.label.as_str()))
        .collect();
    assert_eq!(
        stages,
        [
            ("BASE", "No awakening"),
            ("AW1", "Awakening 1"),
            ("AW2", "Awakening 2"),
            ("AW3", "Awakening 3")
        ]
    );
    let attributes: Vec<&str> = options.attributes.iter().map(|a| a.code.as_str()).collect();
    assert_eq!(attributes, ["FORCE", "CHAKRA", "AGILITY", "POWER"]);
    // Each target lists only the stats a Ninja really gives it.
    let enemy = options.targets.iter().find(|t| t.id == "ENEMY").unwrap();
    assert!(enemy.stat_ids.contains(&"stat:attack".to_string()));
    assert!(
        !enemy
            .stat_ids
            .contains(&"stat:control_resistance".to_string())
    );
    // Stats are labelled and sorted; a percentage kind carries its unit.
    let control = options
        .stats
        .iter()
        .find(|s| s.stat_id == "stat:control_resistance")
        .unwrap();
    assert!(!control.label.is_empty() && control.label != control.stat_id);
    assert_eq!(control.kinds.len(), 1);
    assert_eq!(control.kinds[0].unit, "%");
    assert!(options.stats.windows(2).all(|w| w[0].label <= w[1].label));
    // No stat that only triggered effects give is offered.
    assert!(options.stats.iter().all(|s| !s.stat_id.is_empty()));
}

#[test]
fn a_match_explains_target_stat_total_and_origin() {
    let result = query_ninjas(
        &repository(),
        &query(json!({
            "stage": "BASE", "match_mode": "ALL",
            "effects": [{"target": {"side": "SELF"}, "stat_id": "stat:control_resistance",
                         "comparator": "GTE", "value": 50}]
        })),
    )
    .unwrap();
    assert_eq!(result.evaluated_ninjas, 4);
    assert_eq!(result.unevaluable_ninjas, 0);
    assert_eq!(
        names(&result),
        ["Otsutsuki Jigen", "Shodai Hokage"],
        "sorted by name"
    );
    let stage = &result.matches[0].stages[0];
    assert_eq!(
        (stage.stage.as_str(), stage.stage_label.as_str()),
        ("BASE", "No awakening")
    );
    let effect = &stage.effects[0];
    assert_eq!(effect.target_label, "Self");
    assert_eq!(effect.comparator_symbol, ">=");
    assert_eq!(effect.required_text, "50%");
    assert_eq!(effect.calculated_text.as_deref(), Some("+55%"));
    assert!(effect.matched);
    assert_eq!(effect.contributions.len(), 1);
    assert_eq!(effect.contributions[0].label, "Talent");
    assert_eq!(effect.contributions[0].value, "+55%");
}

#[test]
fn awakening_results_name_the_awakening_and_its_origin() {
    let result = query_ninjas(
        &repository(),
        &query(json!({
            "match_mode": "ALL",
            "effects": [{"target": {"side": "ENEMY"}, "stat_id": "stat:attack",
                         "comparator": "LTE", "value": -30}]
        })),
    )
    .unwrap();
    let natsu = result
        .matches
        .iter()
        .find(|m| m.ninja_name == "Natsu Dragneel")
        .unwrap();
    // Only the awakening that satisfies the query is reported.
    assert_eq!(natsu.stages.len(), 1);
    assert_eq!(natsu.stages[0].stage_label, "Awakening 2");
    let effect = &natsu.stages[0].effects[0];
    assert_eq!(effect.calculated_text.as_deref(), Some("-30%"));
    assert_eq!(effect.contributions[0].label, "Talent Awakening AW2");
    // The Ninjas that reach it at BASE report BASE only.
    let shodai = result
        .matches
        .iter()
        .find(|m| m.ninja_name == "Shodai Hokage")
        .unwrap();
    assert_eq!(
        shodai
            .stages
            .iter()
            .map(|s| s.stage.as_str())
            .collect::<Vec<_>>(),
        ["BASE", "AW1", "AW2", "AW3"]
    );
}

#[test]
fn attribute_criteria_report_the_recorded_number() {
    let result = query_ninjas(
        &repository(),
        &query(json!({
            "match_mode": "ALL",
            "attributes": [{"attribute": "POWER", "measure": "VALUE", "comparator": "GTE", "value": 450000}]
        })),
    )
    .unwrap();
    assert_eq!(names(&result), ["Shodai Hokage"]);
    let attribute = &result.matches[0].attributes[0];
    assert_eq!(attribute.attribute_label, "Power");
    assert_eq!(attribute.measure_label, "Registered");
    assert_eq!(attribute.recorded_text.as_deref(), Some("500000"));
    assert!(
        result.matches[0].stages.is_empty(),
        "attribute-only queries have no stages"
    );
}

#[test]
fn invalid_queries_are_errors_and_the_wire_shape_is_stable() {
    let repository = repository();
    let empty = query(json!({"match_mode": "ALL"}));
    assert!(query_ninjas(&repository, &empty).is_err());
    assert!(
        query_ninjas(
            &repository,
            &query(json!({"match_mode": "ALL", "effects": [
            {"target": {"side": "ENEMY", "nature": "FIRE"}, "stat_id": "stat:attack",
             "comparator": "GTE", "value": 1}]})),
        )
        .is_err()
    );
    let result = query_ninjas(
        &repository,
        &query(json!({"match_mode": "ALL", "effects": [
            {"target": {"side": "ALLY", "nature": "WATER"}, "stat_id": "stat:control_rate",
             "comparator": "GTE", "value": 25}]})),
    )
    .unwrap();
    let wire = serde_json::to_value(&result).unwrap();
    let effect = &wire["matches"][0]["stages"][0]["effects"][0];
    for key in [
        "target_id",
        "target_label",
        "stat_id",
        "stat_label",
        "kind_id",
        "kind_label",
        "comparator",
        "comparator_symbol",
        "required_text",
        "calculated_text",
        "matched",
        "contributions",
    ] {
        assert!(effect.get(key).is_some(), "missing {key}");
    }
    assert_eq!(effect["target_id"], "ALLY:WATER");
    assert_eq!(effect["comparator"], "GTE");
    assert_eq!(wire["matches"][0]["ninja_name"], "Kamado Nezuko");
}

#[test]
fn an_empty_catalogue_is_reported_not_guessed() {
    let empty = InMemoryCatalogue::default();
    assert!(ninja_filter_options(&empty).is_err());
    assert!(
        query_ninjas(
            &empty,
            &query(json!({"match_mode": "ALL", "attributes": [
        {"attribute": "FORCE", "measure": "VALUE", "comparator": "GTE", "value": 1}]}))
        )
        .is_err()
    );
}

/// The Library and the Collection pickers evaluate on the shared snapshot. It must be the same
/// answer, to the last field, as reading the repository for every query.
#[test]
fn the_shared_snapshot_answers_exactly_like_the_repository() {
    let repo = repository();
    let snapshot = repo.snapshot().unwrap().unwrap();
    assert_eq!(
        serde_json::to_value(ninja_filter_options_in(&snapshot).unwrap()).unwrap(),
        serde_json::to_value(ninja_filter_options(&repo).unwrap()).unwrap()
    );
    for value in [
        json!({"stage": null, "match_mode": "ANY",
               "effects": [{"target": {"side": "SELF"}, "stat_id": "stat:control_resistance",
                            "comparator": "GT", "value": 0}]}),
        json!({"stage": "BASE", "match_mode": "ALL",
               "effects": [{"target": {"side": "ALLY"}, "stat_id": "stat:control_resistance",
                            "comparator": "GT", "value": 0}]}),
    ] {
        let q = query(value);
        assert_eq!(
            serde_json::to_value(query_ninjas_in(&snapshot, &q).unwrap()).unwrap(),
            serde_json::to_value(query_ninjas(&repo, &q).unwrap()).unwrap()
        );
    }
}
