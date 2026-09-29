use application::{catalogue::*, desktop::reference_catalogue, mechanics, parse_content};
use domain::*;
use serde_json::{Value, json};

fn document(id: &str) -> Value {
    let pack = reference_catalogue().unwrap();
    pack.documents()
        .iter()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .find(|v| v["id"] == id)
        .unwrap()
}

#[test]
fn four_sets_have_only_recorded_stages_and_complete_piece_snapshots() {
    let pack = reference_catalogue().unwrap();
    assert_eq!(pack.snapshot().contents.len(), 11);
    for (id, expected) in [
        ("equipment_set:izanami", vec!["R1", "R2"]),
        ("equipment_set:iron_will", vec!["R2"]),
    ] {
        let d = document(id);
        assert_eq!(d["pieces"].as_array().unwrap().len(), 8);
        assert_eq!(d["progression_stage_of_source"], "BASE");
        let variants = d["variants"].as_array().unwrap();
        assert_eq!(
            variants
                .iter()
                .map(|v| v["stage"].as_str().unwrap())
                .collect::<Vec<_>>(),
            expected
        );
        for v in variants {
            assert_eq!(v["piece_stats"].as_array().unwrap().len(), 8);
        }
    }
    for id in ["accessory_set:radiance", "accessory_set:guren"] {
        let d = document(id);
        assert_eq!(d["progression_stage_of_source"], "BASE");
        assert_eq!(d["pieces"].as_array().unwrap().len(), 8);
        assert_eq!(d["pair_bonuses"].as_array().unwrap().len(), 4);
        assert!(
            d.get("variants")
                .is_none_or(|v| v.as_array().unwrap().is_empty())
        );
    }
}

#[test]
fn izanami_preserves_source_errors_but_displays_and_models_validated_values() {
    let d = document("equipment_set:izanami");
    for (bonus, source, corrected) in [
        (&d["set_bonuses"][2], 22, 21),
        (&d["variants"][0]["set_bonuses"][2], 21, 22),
        (&d["variants"][1]["set_bonuses"][2], 22, 22),
    ] {
        assert!(
            bonus["source_text"]
                .as_str()
                .unwrap()
                .contains(&format!("Attack +{source}%"))
        );
        assert!(
            bonus["display_text"]
                .as_str()
                .unwrap()
                .contains(&format!("Attack +{corrected}%"))
        );
        assert_eq!(
            bonus["effects"][0]["actions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["stat_id"] == "stat:attack")
                .unwrap()["value"],
            corrected
        );
        assert!(!bonus["editorial_notes"].as_array().unwrap().is_empty());
    }
    assert_eq!(
        d["variants"][0]["piece_stats"],
        d["variants"][1]["piece_stats"]
    );
    assert_eq!(
        d["variants"][1]["set_bonuses"][0]["effects"][0]["actions"][3]["value"],
        30
    );
    assert_eq!(
        d["variants"][1]["set_bonuses"][1]["effects"][0]["actions"][4]["value"],
        33
    );
}

#[test]
fn damage_contracts_capture_basis_category_and_absolute_hp_ranking() {
    let iz = document("equipment_set:izanami");
    let e = &iz["set_bonuses"][2]["effects"][1];
    assert_eq!(e["resolution_timing"], "AFTER_SKILL");
    assert_eq!(e["actions"][0]["basis"], "PHYSICAL_ATTACK");
    assert_eq!(e["actions"][0]["coefficient"], 50);
    assert_eq!(e["actions"][0]["damage_type"], "PIERCE");
    let r = document("accessory_set:radiance");
    let e = &r["full_set_bonus"]["effects"][1];
    assert_eq!(e["target"]["ranking_key"], "CURRENT_HP");
    assert_eq!(e["target"]["selection"], "LOWEST");
    assert_eq!(e["target"]["quantity"], 1);
    assert_eq!(e["actions"][0]["basis"], "STRATEGY_ATTACK");
    assert_eq!(e["actions"][0]["coefficient"], 240);
    assert_eq!(e["actions"][0]["damage_type"], "NORMAL");
    for (field, value) in [
        ("coefficient", json!(-1)),
        ("basis", json!("GUESS")),
        ("damage_type", json!("DOT")),
    ] {
        let mut invalid = r.clone();
        invalid["full_set_bonus"]["effects"][1]["actions"][0][field] = value;
        assert!(parse_content(&invalid.to_string()).is_err());
    }
}

#[test]
fn status_registry_resolves_aliases_defaults_overrides_and_removal() {
    let pack = reference_catalogue().unwrap();
    let stats = &pack.snapshot().stats;
    let mut invalid = serde_json::to_value(stats).unwrap();
    invalid["statuses"][1]["aliases"] = json!(["Wind Escape"]);
    assert!(mechanics::parse_stats(&invalid.to_string()).is_err());
    let mut invalid = serde_json::to_value(stats).unwrap();
    invalid["statuses"][0]["default_magnitude"] = json!(-10);
    assert!(mechanics::parse_stats(&invalid.to_string()).is_err());
    let mut invalid = serde_json::to_value(stats).unwrap();
    invalid["statuses"][0]["removal_policy"] = json!("UNKNOWN_POLICY");
    assert!(mechanics::parse_stats(&invalid.to_string()).is_err());
    for (alias, id) in [
        ("Amenotejikara", "status:position_interchange"),
        ("Shielding State", "status:position_interchange"),
        ("Breaking Wind", "status:shatter_storm"),
        ("Burn", "status:incinerate"),
        ("Immune Control State", "status:cc_free"),
    ] {
        assert_eq!(stats.status(alias).unwrap().id, id);
    }
    let wind = stats.status("Wind Escape").unwrap();
    assert_eq!(wind.modifiers(Some(8.0))[0].1, 8.0);
    assert_eq!(wind.modifiers(Some(10.0))[0].1, 10.0);
    assert_eq!(wind.modifiers(Some(0.0))[0].1, 0.0);
    assert_eq!(wind.removal_policy, Some(RemovalPolicy::Uncleansable));
    let bond = stats.status("status:bond").unwrap();
    assert_eq!(
        bond.modifiers(None).iter().map(|m| m.1).collect::<Vec<_>>(),
        vec![35.0; 3]
    );
    assert_eq!(
        bond.modifiers(Some(20.0))
            .iter()
            .map(|m| m.1)
            .collect::<Vec<_>>(),
        vec![20.0; 3]
    );
    assert_eq!(bond.modifiers(None)[1].2, Some(CapPolicy::CanExceedCap));
    assert_eq!(
        stats.status("status:upwind").unwrap().modifiers(None)[0].1,
        -30.0
    );
    assert_eq!(
        stats
            .status("status:strong")
            .unwrap()
            .modifiers(Some(20.0))
            .len(),
        2
    );
    assert!(
        stats
            .status("status:strong")
            .unwrap()
            .magnitude(None)
            .is_none()
    );
    assert_eq!(
        stats.status("status:fury_shield").unwrap().removal_policy,
        Some(RemovalPolicy::Cleansable)
    );
    assert!(matches!(
        stats.status("status:cc_free").unwrap().mechanics[0],
        StatusMechanic::Immunity { .. }
    ));
}

#[test]
fn guren_group_chance_water_filters_survival_and_buffs_are_explicit() {
    let d = document("accessory_set:guren");
    for pair in d["pair_bonuses"].as_array().unwrap() {
        for e in pair["effects"].as_array().unwrap().iter().skip(1) {
            if !e["chance"].is_null() {
                assert_eq!(e["chance_scope"], "PER_ACTIVATION");
            }
            if e["target"]["side"] == "ALLY" {
                assert_eq!(e["target"]["natures"], json!(["WATER"]));
                assert_eq!(e["target"]["include_self"], true);
                assert_eq!(e["target"]["selection"], "ALL");
            }
            if e["trigger"] == "ON_ATTACKED" {
                assert_eq!(e["resolution_timing"], "AFTER_ATTACK_ACTION");
                assert_eq!(e["requires_source_alive"], true);
                assert_eq!(e["activation_scope"], "PER_ATTACK_ACTION");
            }
        }
    }
    assert_eq!(
        d["pair_bonuses"][2]["effects"][2]["actions"][0]["removal_policy"],
        "CLEANSABLE"
    );
    assert_eq!(
        d["pair_bonuses"][2]["effects"][2]["actions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        d["pair_bonuses"][3]["effects"][2]["actions"][0]["removal_policy"],
        "CLEANSABLE"
    );
    let mut invalid = d.clone();
    invalid["pair_bonuses"][0]["effects"][2]["requires_source_alive"] = json!(false);
    assert!(parse_content(&invalid.to_string()).is_err());
}

#[test]
fn legacy_stat_ids_migrate_without_touching_prose_or_adding_a_second_stat() {
    let mut d = document("accessory_set:guren");
    d["pair_bonuses"][0]["effects"][0]["actions"][0]["stat_id"] = json!("stat:cc_resistance");
    d["pair_bonuses"][0]["source_text"] = json!("stat:cc_resistance is literal source evidence");
    let migrated = serde_json::to_value(parse_content(&d.to_string()).unwrap()).unwrap();
    assert_eq!(
        migrated["pair_bonuses"][0]["effects"][0]["actions"][0]["stat_id"],
        "stat:control_resistance"
    );
    assert_eq!(
        migrated["pair_bonuses"][0]["source_text"],
        d["pair_bonuses"][0]["source_text"]
    );
    let stats=mechanics::parse_stats(r#"{"stats":[{"id":"stat:cc_resistance","display_name":"CC Resistance","kind":"RATE_STAT"},{"id":"stat:control_resistance","display_name":"Control Resistance","kind":"RATE_STAT"}],"relationships":[]}"#).unwrap();
    assert_eq!(stats.stats.len(), 1);
    assert_eq!(stats.stats[0].id.0, "stat:control_resistance");
    let pack = reference_catalogue().unwrap();
    for id in ["ignore_defense", "crit_damage", "healing_rate"] {
        assert!(
            pack.snapshot()
                .stats
                .stats
                .iter()
                .any(|s| s.id.0 == format!("stat:{id}"))
        );
    }
}

#[test]
fn player_dto_keeps_normalized_original_and_editorial_evidence_separate() {
    let pack = reference_catalogue().unwrap();
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &pack).unwrap();
    let detail = application::desktop::catalogue_detail(
        &repo,
        ContentKind::EquipmentSetDefinition,
        "equipment_set:izanami",
    )
    .unwrap()
    .unwrap();
    let b = &detail.player.variants[0].bonuses[2];
    assert!(b.source_text.as_ref().unwrap().contains("Attack +22%"));
    assert!(b.display_text.as_ref().unwrap().contains("Attack +21%"));
    assert!(!b.editorial_notes.is_empty());
}
