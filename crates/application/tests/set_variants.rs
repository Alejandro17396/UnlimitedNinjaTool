use application::{AppResult, desktop::reference_catalogue, parse_content, presentation::player};
use serde_json::{Value, json};

#[test]
fn variants_project_stats_originals_and_effects_together() -> AppResult<()> {
    let pack = reference_catalogue()?;
    let d = player(&pack.snapshot().contents[3], &pack.snapshot().stats)?;
    assert_eq!(
        d.variants
            .iter()
            .map(|v| v.stage.as_str())
            .collect::<Vec<_>>(),
        ["BASE", "R2"]
    );
    for (v, value, damage, final_damage) in [
        (&d.variants[0], "78500", "+20%", "+10%"),
        (&d.variants[1], "86500", "+30%", "+20%"),
    ] {
        assert_eq!(v.pieces.len(), 8);
        assert_eq!(v.pieces[0].stats[0].value, value);
        assert_eq!(v.bonuses.len(), 3);
        assert!(
            v.bonuses[0]
                .source_text
                .as_ref()
                .unwrap()
                .contains(&format!("Damage rate {damage}"))
        );
        assert!(
            v.bonuses[1]
                .source_text
                .as_ref()
                .unwrap()
                .contains(&format!("Final DMG {final_damage}"))
        );
        assert_eq!(v.bonuses[0].rows[2].value, damage);
        assert_eq!(v.bonuses[1].rows[1].value, final_damage);
        assert!(v.effects.iter().any(|r| r.target == "Self"));
        assert!(
            v.effects
                .iter()
                .any(|r| r.target == "All allies except self")
        );
        assert!(v.effects.iter().any(|r| r.target == "3 random enemies"));
    }
    let senju = player(&pack.snapshot().contents[4], &pack.snapshot().stats)?;
    assert!(senju.variants.is_empty());
    assert!(
        senju
            .bonuses
            .iter()
            .all(|b| b.source_text.is_some() && b.stage.is_empty())
    );
    assert_eq!(
        senju.bonuses[1].piece_ids,
        [
            "accessory_piece:senju_pendant",
            "accessory_piece:senju_amulet"
        ]
    );
    assert!(senju.effects.iter().all(|r| r.target == "Self"));
    Ok(())
}

#[test]
fn rejects_invalid_variant_snapshots_and_blank_originals() -> AppResult<()> {
    let pack = reference_catalogue()?;
    let original: Value = serde_json::from_str(&pack.documents()[3])?;
    for (pointer, bad) in [
        ("/variants/0/stage", json!("R2")),
        ("/variants/0/stage", json!("UNSPECIFIED")),
        ("/variants/0/piece_stats/0/piece_id", json!("piece:missing")),
        ("/variants/0/piece_stats/0/stats/0/value", json!(-1)),
        ("/variants/0/set_bonuses/0/stage", json!("R1")),
        ("/variants/0/set_bonuses/0/source_text", json!("  ")),
        (
            "/variants/0/set_bonuses/0/effects/0/target/side",
            json!("INVALID"),
        ),
    ] {
        let mut d = original.clone();
        *d.pointer_mut(pointer).unwrap() = bad;
        assert!(parse_content(&d.to_string()).is_err(), "{pointer}");
    }
    let mut d = original.clone();
    d["variants"][0]["piece_stats"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert!(parse_content(&d.to_string()).is_err());
    let mut d = original;
    let duplicate = d["variants"][0].clone();
    d["variants"].as_array_mut().unwrap().push(duplicate);
    assert!(parse_content(&d.to_string()).is_err());
    Ok(())
}

#[test]
fn future_r1_and_accessory_variants_use_the_same_contract_without_fallback() -> AppResult<()> {
    let pack = reference_catalogue()?;
    // Synthetic data only: proves extensibility, never adds R1 to shipped content.
    let mut d: Value = serde_json::from_str(&pack.documents()[3])?;
    d["variants"][0]["stage"] = json!("R1");
    for b in d["variants"][0]["set_bonuses"].as_array_mut().unwrap() {
        b["stage"] = json!("R1");
    }
    let content = parse_content(&d.to_string())?;
    let dto = player(&content, &pack.snapshot().stats)?;
    assert_eq!(dto.variants[0].stage, "R1");
    let mut a: Value = serde_json::from_str(&pack.documents()[4])?;
    let mut pairs = a["pair_bonuses"].clone();
    for p in pairs.as_array_mut().unwrap() {
        p["stage"] = json!("R1");
    }
    let mut full = a["full_set_bonus"].clone();
    full["stage"] = json!("R1");
    a["variants"] = json!([{"stage":"R1", "piece_stats":a["pieces"].as_array().unwrap().iter().map(|p| json!({"piece_id":p["id"],"stats":p["stats"]})).collect::<Vec<_>>(), "pair_bonuses":pairs,"full_set_bonus":full}]);
    let dto = player(&parse_content(&a.to_string())?, &pack.snapshot().stats)?;
    assert_eq!(dto.variants[0].stage, "R1");
    assert_eq!(dto.variants[0].bonuses.len(), 5);
    Ok(())
}

#[test]
fn target_labels_preserve_filters_without_inventing_selection() -> AppResult<()> {
    let pack = reference_catalogue()?;
    let mut doc: Value = serde_json::from_str(&pack.documents()[0])?;
    for (target, expected) in [
        (
            json!({"side":"SELF","selection":"ALL","quantity":1}),
            "Self",
        ),
        (json!({"side":"ENEMY","selection":"ALL"}), "All enemies"),
        (
            json!({"side":"ENEMY","selection":"ALL","genders":["FEMALE"]}),
            "All enemies; Genders: Female",
        ),
        (
            json!({"side":"ALLY","selection":"ALL","include_self":false}),
            "All allies except self",
        ),
        (
            json!({"side":"ENEMY","selection":"RANDOM","quantity":3}),
            "3 random enemies",
        ),
        (
            json!({"side":"ENEMY","selection":"ALL","roles":["ASSAULTER"]}),
            "All enemies; Roles: Assaulter",
        ),
    ] {
        doc["talent"]["effects"][0]["target"] = target;
        let dto = player(&parse_content(&doc.to_string())?, &pack.snapshot().stats)?;
        assert_eq!(dto.effects[0].target, expected);
    }
    Ok(())
}

#[test]
fn immunity_to_super_dodge_is_presented_as_offensive_bypass_not_granted_protection() -> AppResult<()>
{
    let pack = reference_catalogue()?;
    let mut doc: Value = serde_json::from_str(&pack.documents()[0])?;
    for (mechanic, expected) in [
        (
            "mechanic:super_dodge",
            "Immunity · Bypass enemy Super Dodge",
        ),
        (
            "mechanic:s_super_dodge",
            "Immunity · Bypass enemy S-Super Dodge",
        ),
        ("mechanic:freeze", "Immunity · Freeze"),
    ] {
        doc["talent"]["effects"][0]["actions"] =
            json!([{"type":"ADD_IMMUNITY","mechanic_id":mechanic}]);
        let dto = player(&parse_content(&doc.to_string())?, &pack.snapshot().stats)?;
        assert_eq!(dto.effects[0].effect, expected);
        assert!(dto.effects[0].status_help.is_none());
    }
    Ok(())
}

#[test]
fn source_text_is_literal_optional_and_has_no_evaluation_semantics() -> AppResult<()> {
    let pack = reference_catalogue()?;
    let mut doc: Value = serde_json::from_str(&pack.documents()[3])?;
    let case = application::parse_case(include_str!(
        "../../../data/tests/static/yin_yang_full_set_genjutsu.json"
    ))?;
    let baseline = application::evaluate_content_case(
        &parse_content(&doc.to_string())?,
        &pack.snapshot().stats,
        &case,
    )?;
    doc["set_bonuses"][0]["source_text"] = json!("Literal <b>text</b>; never rules.");
    doc["set_bonuses"][1]
        .as_object_mut()
        .unwrap()
        .remove("source_text");
    let content = parse_content(&doc.to_string())?;
    let changed = application::evaluate_content_case(&content, &pack.snapshot().stats, &case)?;
    assert_eq!(
        serde_json::to_value(baseline)?,
        serde_json::to_value(changed)?
    );
    let dto = player(&content, &pack.snapshot().stats)?;
    assert_eq!(
        dto.bonuses[0].source_text.as_deref(),
        Some("Literal <b>text</b>; never rules.")
    );
    assert!(dto.bonuses[1].source_text.is_none());
    Ok(())
}
