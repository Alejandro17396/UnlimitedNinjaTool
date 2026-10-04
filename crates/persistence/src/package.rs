//! Portable content packages. Verify required file hashes before installing immutable media.
use crate::SqliteCatalogue;
use application::{AppResult, catalogue::*};
use domain::AssetRelativePath;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Deserialize)]
struct Integrity {
    files: BTreeMap<String, String>,
}

pub fn load(root: &Path, manifest: &Path) -> AppResult<ValidatedCatalogue> {
    let catalogue = load_catalogue(root, manifest)?;
    let integrity: Integrity =
        serde_json::from_str(&fs::read_to_string(root.join("integrity.json"))?)?;
    let manifest_json: serde_json::Value = serde_json::from_str(&fs::read_to_string(manifest)?)?;
    let mut required = vec![
        manifest
            .strip_prefix(root)?
            .to_string_lossy()
            .replace('\\', "/"),
    ];
    for key in ["stats_file", "assets_file"] {
        required.push(
            manifest_json[key]
                .as_str()
                .ok_or("Missing package file")?
                .into(),
        );
    }
    for file in manifest_json["content_files"]
        .as_array()
        .ok_or("Missing content files")?
    {
        required.push(file.as_str().ok_or("Invalid content path")?.into());
    }
    for asset in &catalogue.snapshot().assets.assets {
        required.push(format!("assets/{}", asset.relative_path.as_str()));
    }
    let canonical_root = root.canonicalize()?;
    for file in required {
        let _: AssetRelativePath = file.clone().try_into()?;
        let path = root.join(&file).canonicalize()?;
        if !path.starts_with(&canonical_root) {
            return Err("Package file outside root".into());
        }
        let expected = integrity
            .files
            .get(&file)
            .ok_or_else(|| format!("No checksum for {file}"))?;
        let data = fs::read(path)?;
        if format!("{:x}", Sha256::digest(&data)) != *expected {
            return Err(format!("Checksum mismatch: {file}").into());
        }
    }
    Ok(catalogue)
}

pub fn apply(
    database: &Path,
    root: &Path,
    manifest: &Path,
) -> AppResult<application::catalogue_update::UpdateReport> {
    let incoming = load(root, manifest)?;
    let directory = database
        .parent()
        .ok_or("Database needs a parent directory")?;
    fs::create_dir_all(directory)?;
    let mut repository = SqliteCatalogue::open(database)?;
    let plan = repository.plan_package(&incoming)?;
    // Rerunning an unchanged package performs no catalogue write or backup.
    if plan.added.is_empty()
        && plan.updated.is_empty()
        && repository.package_is_current(&incoming)?
    {
        return Ok(plan);
    }
    let backup = tempfile::Builder::new()
        .prefix("catalogue-before-package-")
        .suffix(".sqlite")
        .tempfile_in(directory)?;
    repository.backup_to(backup.path())?;
    backup.keep()?;
    for asset in &incoming.snapshot().assets.assets {
        let source = root.join("assets").join(asset.relative_path.as_str());
        let destination = directory.join("assets").join(asset.relative_path.as_str());
        let bytes = fs::read(source)?;
        if destination.exists() {
            if fs::read(&destination)? != bytes {
                return Err(format!("Existing media differs: {}", destination.display()).into());
            }
        } else {
            fs::create_dir_all(destination.parent().ok_or("Asset parent missing")?)?;
            let mut staged = tempfile::NamedTempFile::new_in(destination.parent().unwrap())?;
            use std::io::Write;
            staged.write_all(&bytes)?;
            staged.persist_noclobber(destination)?;
        }
    }
    repository.apply_package(&incoming)
}
