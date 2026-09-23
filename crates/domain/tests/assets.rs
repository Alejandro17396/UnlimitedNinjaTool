use domain::*;
use serde_json::{Value, json};

fn manifest() -> Value {
    json!({"schema_version":"0.1", "assets":[
        {"id":"asset:p", "relative_path":"unrelated/a.png", "media_type":"image/png"},
        {"id":"asset:s", "relative_path":"cards/stats.webp", "media_type":"image/webp"},
        {"id":"asset:g", "relative_path":"clips/a.gif", "media_type":"image/gif"},
        {"id":"asset:v", "relative_path":"clips/b.webm", "media_type":"video/webm"}
    ], "entity_assets":[
        {"entity_id":"ninja:natsu_dragneel", "role":"PORTRAIT", "asset_id":"asset:p"},
        {"entity_id":"ninja:natsu_dragneel", "role":"STATS_CARD", "asset_id":"asset:s"},
        {"entity_id":"ninja:natsu_dragneel", "role":"SKILL_PREVIEW", "asset_id":"asset:g"},
        {"entity_id":"ninja:natsu_dragneel", "role":"SKILL_PREVIEW", "asset_id":"asset:v"},
        {"entity_id":"equipment_piece:yin_yang_scroll", "role":"ITEM_IMAGE", "asset_id":"asset:p"},
        {"entity_id":"accessory_piece:senju_ring", "role":"ITEM_IMAGE", "asset_id":"asset:p"}
    ]})
}
fn validator() -> jsonschema::Validator {
    jsonschema::validator_for(
        &serde_json::from_str(include_str!("../../../schemas/assets.schema.json")).unwrap(),
    )
    .unwrap()
}
#[test]
fn generic_media_multiple_roles_and_shared_assets_round_trip() {
    let value = manifest();
    assert!(validator().is_valid(&value));
    let parsed: AssetManifest = serde_json::from_value(value.clone()).unwrap();
    parsed.validate().unwrap();
    assert_eq!(serde_json::to_value(parsed).unwrap(), value);
}
#[test]
fn unsafe_nonportable_paths_fail_schema_and_serde() {
    for path in [
        "",
        "/a.png",
        "C:/a.png",
        "C:a.png",
        "../a",
        "a/../b",
        "./a",
        "a//b",
        "a/",
        "a\\b",
        "https://x/a",
        "a?b",
        "CON.png",
        "dir/Lpt1.gif",
        "a.",
        "a /b",
    ] {
        let mut value = manifest();
        value["assets"][0]["relative_path"] = path.into();
        assert!(!validator().is_valid(&value), "schema allowed {path}");
        assert!(
            serde_json::from_value::<AssetManifest>(value).is_err(),
            "serde allowed {path}"
        );
    }
}
#[test]
fn duplicate_ids_references_and_dangling_assets_fail_validation() {
    let original: AssetManifest = serde_json::from_value(manifest()).unwrap();
    let mut duplicate = original.clone();
    duplicate.assets.push(duplicate.assets[0].clone());
    assert!(
        duplicate
            .validate()
            .unwrap_err()
            .contains("Duplicate asset")
    );
    let mut duplicate = original.clone();
    duplicate
        .entity_assets
        .push(duplicate.entity_assets[0].clone());
    assert!(
        duplicate
            .validate()
            .unwrap_err()
            .contains("Duplicate entity")
    );
    let mut missing = original;
    missing.assets.pop();
    assert!(missing.validate().unwrap_err().contains("Unknown asset"));
}
#[test]
fn schema_rejects_invalid_metadata_and_unknown_roles() {
    for (field, replacement) in [
        ("id", json!("asset:")),
        ("media_type", json!("gif")),
        ("media_type", json!("")),
    ] {
        let mut value = manifest();
        value["assets"][0][field] = replacement;
        assert!(!validator().is_valid(&value));
    }
    let mut value = manifest();
    value["entity_assets"][0]["role"] = "THUMBNAIL".into();
    assert!(!validator().is_valid(&value));
    assert!(serde_json::from_value::<AssetManifest>(value).is_err());
    let empty = AssetManifest::default();
    empty.validate().unwrap();
    assert!(validator().is_valid(&serde_json::to_value(empty).unwrap()));
}
#[test]
fn changing_path_does_not_change_explicit_identity_or_relationships() {
    let mut value: AssetManifest = serde_json::from_value(manifest()).unwrap();
    let refs = value.entity_assets.clone();
    let id = value.assets[0].id.clone();
    value.assets[0].relative_path = "renamed/file.png".to_owned().try_into().unwrap();
    value.validate().unwrap();
    assert_eq!(value.assets[0].id, id);
    assert_eq!(value.entity_assets, refs);
}
