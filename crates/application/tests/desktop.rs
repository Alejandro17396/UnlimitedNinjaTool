use application::{AppResult, catalogue::*, desktop::*};
use domain::*;
use std::path::Path;

#[test]
fn embedded_bootstrap_matches_manifest_exactly() -> AppResult<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let from_disk = load_catalogue(&root, &root.join("data/catalogue.json"))?;
    assert_eq!(
        serde_json::to_value(from_disk.snapshot())?,
        serde_json::to_value(reference_catalogue()?.snapshot())?
    );
    Ok(())
}

#[test]
fn presentation_keeps_explicit_media_refs_for_ninjas_and_pieces() -> AppResult<()> {
    let seed = reference_catalogue()?;
    let assets = parse_assets(
        r#"{
      "schema_version":"0.1",
      "assets":[
        {"id":"asset:unrelated-name","relative_path":"clips/preview.webm","media_type":"video/webm"},
        {"id":"asset:item","relative_path":"pictures/item.png","media_type":"image/png"}
      ],
      "entity_assets":[
        {"entity_id":"ninja:natsu_dragneel","role":"SKILL_PREVIEW","asset_id":"asset:unrelated-name"}
      ]
    }"#,
    )?;
    // Take a real piece ID from the fixture, never derive it from a filename.
    let Content::EquipmentSetDefinition(equipment) = &seed.snapshot().contents[3] else {
        panic!("equipment fixture")
    };
    let mut assets = assets;
    assets.entity_assets.push(EntityAssetRef {
        entity_id: EntityId(equipment.pieces[0].id.0.clone()),
        role: AssetRole::ItemImage,
        asset_id: AssetId::try_from("asset:item".to_owned())?,
    });
    let validated = ValidatedCatalogue::new(
        seed.info().clone(),
        seed.documents().to_vec(),
        seed.stats_json().into(),
        assets,
    )?;
    let mut repository = InMemoryCatalogue::default();
    import_catalogue(&mut repository, &validated)?;
    let ninja = catalogue_detail(
        &repository,
        ContentKind::NinjaDefinition,
        "ninja:natsu_dragneel",
    )?
    .unwrap();
    assert_eq!(ninja.assets[0].asset_id, "asset:unrelated-name");
    assert_eq!(ninja.assets[0].role, "SKILL_PREVIEW");
    assert_eq!(ninja.assets[0].media_type, "video/webm");
    let set = catalogue_detail(
        &repository,
        ContentKind::EquipmentSetDefinition,
        &equipment.id.0,
    )?
    .unwrap();
    assert_eq!(set.assets[0].entity_id, equipment.pieces[0].id.0);
    assert_eq!(set.assets[0].role, "ITEM_IMAGE");
    Ok(())
}
