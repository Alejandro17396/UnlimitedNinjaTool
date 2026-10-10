use application::{AppResult, catalogue::*, desktop::reference_catalogue};
use persistence::{RuntimeWriteError, SqliteCatalogue, catalogue_transfer};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn media_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

#[test]
fn multiple_asset_ids_with_equal_bytes_install_once_and_export_as_a_distribution() -> AppResult<()>
{
    let temp = tempfile::tempdir()?;
    let seed = reference_catalogue()?;
    let mut source = StoredCatalogue::from(&seed);
    let mut duplicate = source.assets.assets[0].clone();
    duplicate.id = "asset:custom:shared_bytes".to_owned().try_into()?;
    source.assets.assets.push(duplicate);
    let archive = temp.path().join("duplicate.uncatalogue");
    catalogue_transfer::export(&source, &[media_root()], &archive)?;
    let prepared = catalogue_transfer::read(&archive)?;
    let destination = temp.path().join("installed");
    assert_eq!(
        prepared.install_media(&destination)?,
        seed.snapshot().assets.assets.len()
    );
    assert_eq!(prepared.install_media(&destination)?, 0);
    let bundle = temp.path().join("bundle");
    catalogue_transfer::export_distribution(&source, &[media_root()], &bundle)?;
    let loaded = persistence::package::load(&bundle, &bundle.join("bundled-catalogue.json"))?;
    assert_eq!(
        loaded.snapshot().assets.assets.len(),
        source.assets.assets.len()
    );
    assert!(!bundle.join("source.uncatalogue").exists());
    assert!(loaded.snapshot().archived.is_empty());
    Ok(())
}
fn edited(source: &ValidatedCatalogue, name: &str, extra: bool) -> AppResult<ValidatedCatalogue> {
    let mut documents = source.documents().to_vec();
    let mut document: serde_json::Value = serde_json::from_str(&documents[0])?;
    document["name"] = json!(name);
    documents[0] = document.to_string();
    if extra {
        document["id"] = json!("ninja:custom:exchange_example");
        document["name"] = json!("New shared Ninja");
        documents.push(document.to_string());
    }
    ValidatedCatalogue::new(
        source.info().clone(),
        documents,
        source.stats_json().into(),
        source.snapshot().assets.clone(),
    )
}

#[test]
fn exchange_roundtrip_keeps_definitions_registry_and_images_excludes_local_state() -> AppResult<()>
{
    let temp = tempfile::tempdir()?;
    let seed = reference_catalogue()?;
    let mut source = StoredCatalogue::from(&seed);
    source.states.insert(
        "ninja:natsu_dragneel".into(),
        ContentState {
            archived: true,
            ..Default::default()
        },
    );
    let file = temp.path().join("catalogue.uncatalogue");
    catalogue_transfer::export(&source, &[media_root()], &file)?;
    let prepared = catalogue_transfer::read(&file)?;
    assert_eq!(prepared.catalogue.documents().len(), seed.documents().len());
    assert!(prepared.catalogue.snapshot().archived.is_empty());
    assert_eq!(
        serde_json::to_value(&prepared.catalogue.snapshot().stats)?,
        serde_json::to_value(&seed.snapshot().stats)?
    );
    for (original, exported) in seed
        .snapshot()
        .assets
        .assets
        .iter()
        .zip(&prepared.catalogue.snapshot().assets.assets)
    {
        assert_eq!(original.id, exported.id);
        assert_eq!(
            fs::read(media_root().join(original.relative_path.as_str()))?,
            fs::read(prepared.root().join(exported.relative_path.as_str()))?
        );
    }
    let again = temp.path().join("again.uncatalogue");
    catalogue_transfer::export(
        &StoredCatalogue::from(&prepared.catalogue),
        &[prepared.root().into()],
        &again,
    )?;
    assert_eq!(
        fs::read(&file)?,
        fs::read(&again)?,
        "Re-export has a stable identity and bytes"
    );
    Ok(())
}

#[test]
fn shared_updates_preserve_local_changes_and_user_database_and_repeat_without_changes()
-> AppResult<()> {
    let temp = tempfile::tempdir()?;
    let seed = reference_catalogue()?;
    let source = edited(&seed, "Upstream Natsu", true)?;
    let file = temp.path().join("catalogue.uncatalogue");
    catalogue_transfer::export(&StoredCatalogue::from(&source), &[media_root()], &file)?;
    let prepared = catalogue_transfer::read(&file)?;
    let mut target = SqliteCatalogue::open(&temp.path().join("catalogue.sqlite"))?;
    target.apply_package(&seed)?;
    let local = edited(&seed, "My Natsu", false)?;
    target.replace_catalogue(&local)?;
    let user = temp.path().join("user-data.sqlite");
    fs::write(&user, b"private builds and collections")?;
    let revision = target.catalogue_revision()?;
    let before = fs::read(temp.path().join("catalogue.sqlite"))?;
    let plan = target.plan_package(&prepared.catalogue)?;
    assert_eq!(
        fs::read(temp.path().join("catalogue.sqlite"))?,
        before,
        "Planning writes nothing"
    );
    assert!(
        plan.conflicts
            .contains(&"content:ninja:natsu_dragneel".into())
    );
    assert!(
        plan.added
            .contains(&"content:ninja:custom:exchange_example".into())
    );
    prepared.install_media(&temp.path().join("assets"))?;
    target.apply_package_checked(&prepared.catalogue, Some(revision), None)?;
    assert_eq!(target.catalogue_revision()?, revision + 1);
    assert_eq!(
        entry(&target.get_content(&"ninja:natsu_dragneel".into())?.unwrap()).name,
        "My Natsu"
    );
    assert!(
        target
            .get_content(&"ninja:custom:exchange_example".into())?
            .is_some()
    );
    assert_eq!(fs::read(user)?, b"private builds and collections");
    let repeat = target.plan_package(&prepared.catalogue)?;
    assert!(repeat.added.is_empty() && repeat.updated.is_empty());
    assert_eq!(prepared.install_media(&temp.path().join("assets"))?, 0);
    let stale = target
        .apply_package_checked(&prepared.catalogue, Some(revision), None)
        .unwrap_err();
    assert!(matches!(
        stale.downcast_ref::<RuntimeWriteError>(),
        Some(RuntimeWriteError::Stale { .. })
    ));
    Ok(())
}

#[test]
fn corrupt_truncated_extra_data_and_missing_source_media_are_rejected_atomically() -> AppResult<()>
{
    let temp = tempfile::tempdir()?;
    let seed = StoredCatalogue::from(&reference_catalogue()?);
    let file = temp.path().join("catalogue.uncatalogue");
    catalogue_transfer::export(&seed, &[media_root()], &file)?;
    let original = fs::read(&file)?;
    for mut invalid in [
        original[..20].to_vec(),
        original[..original.len() - 1].to_vec(),
        original.clone(),
        original.clone(),
    ] {
        if invalid.len() == original.len() {
            *invalid.last_mut().unwrap() ^= 1;
        }
        fs::write(&file, &invalid)?;
        assert!(catalogue_transfer::read(&file).is_err());
    }
    let mut extra = original.clone();
    extra.push(1);
    fs::write(&file, extra)?;
    assert!(catalogue_transfer::read(&file).is_err());
    fs::write(&file, &original)?;
    assert!(catalogue_transfer::export(&seed, &[temp.path().join("absent")], &file).is_err());
    assert_eq!(
        fs::read(file)?,
        original,
        "Failed export does not replace a previous file"
    );
    Ok(())
}

#[test]
fn changed_image_bytes_use_new_paths_without_overwriting_old_files() -> AppResult<()> {
    let temp = tempfile::tempdir()?;
    let mut seed = StoredCatalogue::from(&reference_catalogue()?);
    // A single source image is enough to exercise immutable path generation.
    let first_asset = seed.assets.assets[0].clone();
    seed.assets
        .entity_assets
        .retain(|r| r.asset_id == first_asset.id);
    seed.assets.assets = vec![first_asset.clone()];
    let roots = temp.path().join("source");
    let image = roots.join(first_asset.relative_path.as_str());
    fs::create_dir_all(image.parent().unwrap())?;
    fs::write(
        &image,
        fs::read(media_root().join(first_asset.relative_path.as_str()))?,
    )?;
    let package = temp.path().join("image.uncatalogue");
    catalogue_transfer::export(&seed, std::slice::from_ref(&roots), &package)?;
    let first = catalogue_transfer::read(&package)?;
    let installed = temp.path().join("installed");
    first.install_media(&installed)?;
    let old_path = first.catalogue.snapshot().assets.assets[0]
        .relative_path
        .as_str();
    let old_bytes = fs::read(installed.join(old_path))?;
    let mut new_bytes = old_bytes.clone();
    new_bytes.push(0);
    fs::write(&image, &new_bytes)?;
    catalogue_transfer::export(&seed, &[roots], &package)?;
    let second = catalogue_transfer::read(&package)?;
    assert_ne!(
        old_path,
        second.catalogue.snapshot().assets.assets[0]
            .relative_path
            .as_str()
    );
    second.install_media(&installed)?;
    assert_eq!(fs::read(installed.join(old_path))?, old_bytes);
    // An existing destination with different bytes refuses the whole installation.
    let destination = installed.join(
        second.catalogue.snapshot().assets.assets[0]
            .relative_path
            .as_str(),
    );
    fs::write(destination, b"corrupt")?;
    assert!(second.install_media(&installed).is_err());
    Ok(())
}

#[test]
fn real_profile_can_be_exported_readonly_and_loaded_completely() -> AppResult<()> {
    let Some(path) = std::env::var_os("UNLIMITED_NINJA_TRANSFER_SOURCE_DATABASE") else {
        return Ok(());
    };
    let path = PathBuf::from(path).canonicalize()?;
    let temp = tempfile::tempdir()?;
    let repo = SqliteCatalogue::open_readonly(&path)?;
    let source = repo.stored_catalogue()?.ok_or("Missing source catalogue")?;
    let output = temp.path().join("full.uncatalogue");
    catalogue_transfer::export(
        &source,
        &[path.parent().unwrap().join("assets"), media_root()],
        &output,
    )?;
    let prepared = catalogue_transfer::read(&output)?;
    assert_eq!(prepared.catalogue.documents().len(), source.documents.len());
    assert_eq!(
        prepared.catalogue.snapshot().assets.assets.len(),
        source.assets.assets.len()
    );
    println!(
        "Full real profile: {} definitions, {} assets, {} bytes",
        source.documents.len(),
        source.assets.assets.len(),
        fs::metadata(output)?.len()
    );
    Ok(())
}

#[test]
fn previously_received_package_cannot_revert_a_later_update() -> AppResult<()> {
    let temp = tempfile::tempdir()?;
    let original = reference_catalogue()?;
    let first = edited(&original, "First published name", false)?;
    let second = edited(&original, "Later published name", false)?;
    let token1 = "a".repeat(64);
    let token2 = "b".repeat(64);
    let mut repo = SqliteCatalogue::open(&temp.path().join("catalogue.sqlite"))?;
    repo.apply_package(&original)?;
    repo.apply_shared_package(&first, repo.catalogue_revision()?, None, &token1)?;
    repo.apply_shared_package(&second, repo.catalogue_revision()?, None, &token2)?;
    assert!(repo.package_received(&token1)?);
    let before = fs::read(temp.path().join("catalogue.sqlite"))?;
    let repeat = repo
        .apply_shared_package(&first, repo.catalogue_revision()?, None, &token1)
        .unwrap_err();
    assert!(matches!(
        repeat.downcast_ref::<RuntimeWriteError>(),
        Some(RuntimeWriteError::Unchanged)
    ));
    assert_eq!(fs::read(temp.path().join("catalogue.sqlite"))?, before);
    assert_eq!(
        entry(&repo.get_content(&"ninja:natsu_dragneel".into())?.unwrap()).name,
        "Later published name"
    );
    Ok(())
}
