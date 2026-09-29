use application::{catalogue::*, load_case};
use domain::*;
use serde_json::json;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn pack() -> ValidatedCatalogue {
    load_catalogue(&root(), &root().join("data/catalogue.json")).unwrap()
}
fn rebuild(
    base: &ValidatedCatalogue,
    documents: Vec<String>,
    assets: AssetManifest,
) -> application::AppResult<ValidatedCatalogue> {
    ValidatedCatalogue::new(
        base.info().clone(),
        documents,
        base.stats_json().into(),
        assets,
    )
}
#[test]
fn memory_repository_supports_import_list_read_and_evaluation_without_sqlite() {
    let mut repo = InMemoryCatalogue::default();
    assert!(repo.list().unwrap().is_empty());
    assert!(repo.snapshot().unwrap().is_none());
    let pack = pack();
    import_catalogue(&mut repo, &pack).unwrap();
    assert_eq!(repo.list().unwrap().len(), 11);
    assert!(repo.get_content(&"missing".into()).unwrap().is_none());
    let mut case = load_case(&root().join("data/tests/static/natsu_aw2_replacement.json")).unwrap();
    case.definition = "not/read/from/disk.json".into();
    let result = evaluate_repository_case(&repo, &"ninja:natsu_dragneel".into(), &case).unwrap();
    assert!(case.failures(&result).is_empty());
    import_catalogue(&mut repo, &pack).unwrap();
    assert_eq!(repo.list().unwrap().len(), 11);
}
#[test]
fn duplicate_content_and_piece_ids_are_rejected() {
    let base = pack();
    let mut documents = base.documents().to_vec();
    documents.push(documents[0].clone());
    assert!(
        rebuild(&base, documents, AssetManifest::default())
            .unwrap_err()
            .to_string()
            .contains("duplicate content")
    );
    let mut documents = base.documents().to_vec();
    let mut equipment: serde_json::Value = serde_json::from_str(&documents[3]).unwrap();
    equipment["pieces"][1]["id"] = equipment["pieces"][0]["id"].clone();
    documents[3] = equipment.to_string();
    assert!(
        rebuild(&base, documents, AssetManifest::default())
            .unwrap_err()
            .to_string()
            .contains("duplicate entity")
    );
}
#[test]
fn unknown_stats_and_relationship_endpoints_are_rejected() {
    let base = pack();
    let mut documents = base.documents().to_vec();
    let mut ninja: serde_json::Value = serde_json::from_str(&documents[0]).unwrap();
    ninja["talent"]["effects"][0]["actions"][0]["stat_id"] = "stat:unknown".into();
    documents[0] = ninja.to_string();
    assert!(
        rebuild(&base, documents, AssetManifest::default())
            .unwrap_err()
            .to_string()
            .contains("Unknown stat reference")
    );
    let mut stats: serde_json::Value = serde_json::from_str(base.stats_json()).unwrap();
    stats["relationships"][0]["to"] = "stat:missing".into();
    assert!(
        ValidatedCatalogue::new(
            base.info().clone(),
            base.documents().to_vec(),
            stats.to_string(),
            AssetManifest::default()
        )
        .is_err()
    );
    let mut stats: serde_json::Value = serde_json::from_str(base.stats_json()).unwrap();
    stats["stats"][1]["id"] = stats["stats"][0]["id"].clone();
    assert!(
        ValidatedCatalogue::new(
            base.info().clone(),
            base.documents().to_vec(),
            stats.to_string(),
            AssetManifest::default()
        )
        .is_err()
    );
}
#[test]
fn asset_entities_and_role_compatibility_are_explicitly_validated() {
    let base = pack();
    for (entity, role, valid) in [
        ("ninja:natsu_dragneel", "SKILL_PREVIEW", true),
        ("equipment_piece:yin_yang_scroll", "ITEM_IMAGE", true),
        ("accessory_piece:senju_ring", "ITEM_IMAGE", true),
        ("ninja:absent", "PORTRAIT", false),
        ("ninja:natsu_dragneel", "ITEM_IMAGE", false),
        ("equipment_piece:yin_yang_scroll", "PORTRAIT", false),
        ("equipment_set:yin_yang", "ITEM_IMAGE", false),
    ] {
        let assets = parse_assets(&json!({"schema_version":"0.1","assets":[{"id":"asset:a","relative_path":"unrelated/file.gif","media_type":"image/gif"}],
            "entity_assets":[{"entity_id":entity,"role":role,"asset_id":"asset:a"}]}).to_string()).unwrap();
        assert_eq!(
            rebuild(&base, base.documents().to_vec(), assets).is_ok(),
            valid,
            "{entity} {role}"
        );
    }
}
#[test]
fn invalid_asset_schema_and_dangling_ids_fail_before_storage() {
    for assets in [
        json!({"schema_version":"0.2","assets":[],"entity_assets":[]}),
        json!({"schema_version":"0.1","assets":[],"entity_assets":[{"entity_id":"ninja:natsu_dragneel","role":"PORTRAIT","asset_id":"asset:missing"}]}),
    ] {
        assert!(parse_assets(&assets.to_string()).is_err());
    }
}
