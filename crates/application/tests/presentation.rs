use application::{AppResult, catalogue::*, desktop::*, parse_content};
use domain::*;
use serde_json::json;

#[test]
fn status_help_keeps_source_identity_strength_and_removal_out_of_display_text() -> AppResult<()> {
    let seed = reference_catalogue()?;
    let mut doc: serde_json::Value = serde_json::from_str(&seed.documents()[0])?;
    for magnitude in [0, 70] {
        doc["talent"]["effects"][0]["actions"][0] = json!({
            "type": "APPLY_STATUS", "status_id": "status:heal_forbid",
            "duration_rounds": 2, "magnitude": magnitude, "removal_policy": "UNCLEANSABLE"
        });
        let content = parse_content(&doc.to_string())?;
        let player = application::presentation::player(&content, &seed.snapshot().stats)?;
        let row = &player.effects[0];
        let help = row.status_help.as_ref().unwrap();
        assert_eq!(help.status_id, "status:heal_forbid");
        assert_eq!(help.magnitude, Some(magnitude as f64));
        assert_eq!(help.removal_policy.as_deref(), Some("UNCLEANSABLE"));
        assert!(!row.effect.contains("70") && !row.effect.contains("UNCLEANSABLE"));
    }
    let original = parse_content(&seed.documents()[0])?;
    let player = application::presentation::player(&original, &seed.snapshot().stats)?;
    let value = serde_json::to_value(&player.effects[0])?;
    assert!(value.get("status_help").is_none());
    Ok(())
}

#[test]
fn release_date_is_typed_optional_validated_and_visible_without_changing_identity() -> AppResult<()>
{
    let mut document: serde_json::Value = serde_json::from_str(include_str!(
        "../../../data/examples/ninjas/natsu_dragneel.json"
    ))?;
    let Content::NinjaDefinition(ninja) = parse_content(&document.to_string())? else {
        panic!()
    };
    assert_eq!(ninja.release_year, Some(2025));
    assert_eq!(ninja.release_month, Some(11));
    let seed = reference_catalogue()?;
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &seed)?;
    let summary = list_catalogue(&repo, ContentKind::NinjaDefinition)?;
    let natsu = summary
        .iter()
        .find(|n| n.id == "ninja:natsu_dragneel")
        .unwrap();
    assert_eq!(natsu.release_year, Some(2025));
    let detail = catalogue_detail(&repo, ContentKind::NinjaDefinition, &natsu.id)?.unwrap();
    assert!(
        detail
            .player
            .facts
            .iter()
            .any(|f| f.label == "Release Year" && f.value == "2025")
    );
    for (field, bad) in [
        ("release_year", json!("2025")),
        ("release_year", json!(0)),
        ("release_year", json!(10000)),
        ("release_month", json!(13)),
        ("release_month", json!(0)),
    ] {
        let mut invalid = document.clone();
        invalid[field] = bad;
        assert!(parse_content(&invalid.to_string()).is_err());
    }
    document.as_object_mut().unwrap().remove("release_year");
    document.as_object_mut().unwrap().remove("release_month");
    let Content::NinjaDefinition(legacy) = parse_content(&document.to_string())? else {
        panic!()
    };
    assert_eq!(legacy.release_year, None);
    assert_eq!(legacy.id, ninja.id);
    Ok(())
}

#[test]
fn original_sections_and_natsu_metadata_are_independent_of_mechanics() -> AppResult<()> {
    let seed = reference_catalogue()?;
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &seed)?;
    let detail =
        catalogue_detail(&repo, ContentKind::NinjaDefinition, "ninja:natsu_dragneel")?.unwrap();
    assert_eq!(detail.player.prose.len(), 5);
    assert!(detail.player.prose.iter().all(|p| {
        p.original
            .as_ref()
            .is_some_and(|o| o.language == "en" && !o.provenance.is_empty())
    }));
    assert!(
        detail.player.prose[2]
            .original
            .as_ref()
            .unwrap()
            .text
            .contains("replace those of Talent Awakening 1")
    );
    assert_eq!(
        detail
            .player
            .facts
            .iter()
            .find(|f| f.label == "Force")
            .unwrap()
            .growth,
        Some(24.5)
    );
    assert_eq!(
        detail
            .player
            .facts
            .iter()
            .find(|f| f.label == "Catalog Source")
            .unwrap()
            .value,
        "Other"
    );
    assert!(
        detail
            .player
            .effects
            .iter()
            .any(|r| r.source.contains("AW1") && r.source.contains("Added"))
    );
    assert!(
        detail
            .player
            .effects
            .iter()
            .any(|r| r.source.contains("AW2") && r.source.contains("Replacement"))
    );
    assert!(
        detail
            .player
            .effects
            .iter()
            .all(|r| !r.effect.starts_with("stat:") && !r.operation.contains("ADD_"))
    );
    // Changing editorial prose must never change the engine ledger or totals.
    let baseline = evaluate_demonstration(&repo)?;
    let mut doc: serde_json::Value = serde_json::from_str(&seed.documents()[0])?;
    doc["talent"]["original_text"]["text"] = json!("An independently preserved quotation.");
    let mut documents = seed.documents().to_vec();
    documents[0] = doc.to_string();
    let changed = ValidatedCatalogue::new(
        seed.info().clone(),
        documents,
        seed.stats_json().into(),
        seed.snapshot().assets.clone(),
    )?;
    import_catalogue(&mut repo, &changed)?;
    assert_eq!(
        serde_json::to_value(baseline.ledger)?,
        serde_json::to_value(evaluate_demonstration(&repo)?.ledger)?
    );
    Ok(())
}
#[test]
fn source_schema_rejects_bad_text_and_attributes_but_allows_missing_originals() -> AppResult<()> {
    let seed = reference_catalogue()?;
    let original: serde_json::Value = serde_json::from_str(&seed.documents()[0])?;
    for (pointer, bad) in [
        ("/talent/original_text/text", json!("   ")),
        ("/skills/0/original_text/language", json!("")),
        ("/talent_awakenings/0/original_text/provenance", json!(7)),
        ("/base_attributes/force/growth", json!(-1)),
    ] {
        let mut d = original.clone();
        *d.pointer_mut(pointer).unwrap() = bad;
        assert!(parse_content(&d.to_string()).is_err(), "{pointer}");
    }
    let mut d = original;
    d["talent"].as_object_mut().unwrap().remove("original_text");
    let Content::NinjaDefinition(n) = parse_content(&d.to_string())? else {
        panic!()
    };
    assert!(n.talent.original_text.is_none());
    Ok(())
}
#[test]
fn three_ninjas_and_sets_have_complete_player_projection_and_correct_assets() -> AppResult<()> {
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue()?)?;
    let ninjas = list_catalogue(&repo, ContentKind::NinjaDefinition)?;
    assert_eq!(ninjas.iter().filter(|n| n.portrait_id.is_some()).count(), 4);
    for n in ninjas {
        let d = catalogue_detail(&repo, ContentKind::NinjaDefinition, &n.id)?.unwrap();
        assert!(d.player.prose.iter().all(|p| p.original.is_some()));
    }
    let senju = catalogue_detail(
        &repo,
        ContentKind::AccessorySetDefinition,
        "accessory_set:senju",
    )?
    .unwrap();
    assert_eq!(senju.player.pieces.len(), 8);
    assert_eq!(senju.player.bonuses.len(), 5);
    for p in &senju.player.pieces {
        assert!(
            senju
                .assets
                .iter()
                .any(|a| a.entity_id == p.id && a.role == "ITEM_IMAGE")
        );
    }
    let eq = catalogue_detail(
        &repo,
        ContentKind::EquipmentSetDefinition,
        "equipment_set:yin_yang",
    )?
    .unwrap();
    assert_eq!(eq.player.pieces.len(), 8);
    // Pack 0.6.0 registers one stable piece image per piece (shared across BASE/R1/R2).
    assert_eq!(eq.assets.len(), 8);
    for p in &eq.player.pieces {
        assert_eq!(
            eq.assets
                .iter()
                .filter(|a| a.entity_id == p.id && a.role == "ITEM_IMAGE")
                .count(),
            1
        );
    }
    for name in [
        "Kunai", "Shuriken", "Scroll", "Armor", "Boots", "Headband", "Cloak", "Belt",
    ] {
        assert!(eq.player.pieces.iter().any(|p| p.name == name));
    }
    Ok(())
}

#[test]
fn structured_values_preserve_operation_units_and_signs() -> AppResult<()> {
    let seed = reference_catalogue()?;
    let mut doc: serde_json::Value = serde_json::from_str(&seed.documents()[0])?;
    for (operation, value, expected) in [
        ("ADD_PERCENT_POINTS", -20.0, "-20%"),
        ("ADD_PERCENT_POINTS", 20.0, "+20%"),
        ("REDUCE_PERCENT_POINTS", 20.0, "Reduce 20%"),
        ("ADD_FLAT", 400.0, "+400"),
        ("MULTIPLY_CURRENT", 1.5, "×1.5"),
    ] {
        doc["talent"]["effects"][0]["actions"][0]["operation"] = json!(operation);
        doc["talent"]["effects"][0]["actions"][0]["value"] = json!(value);
        let content = parse_content(&doc.to_string())?;
        let player = application::presentation::player(&content, &seed.snapshot().stats)?;
        assert_eq!(player.effects[0].value, expected);
    }
    Ok(())
}
