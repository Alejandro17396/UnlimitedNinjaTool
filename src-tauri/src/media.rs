//! Resolve registered IDs only; no filename inference or arbitrary file API.
#[cfg(test)]
use application::catalogue::CatalogueRepository;
use application::catalogue::CatalogueSnapshot;
use domain::AssetId;
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;

/// The media roots in resolution order, and which of them packages install into (the user data
/// directory's `assets`), when there is one.
pub struct MediaRoot(pub Result<Vec<PathBuf>, String>, pub Option<usize>);

#[cfg(test)]
pub fn read(
    repository: &impl CatalogueRepository,
    root: &Path,
    id: &str,
) -> Result<(Vec<u8>, &'static str), String> {
    read_from_roots(repository, &[root.to_owned()], id)
}

#[cfg(test)]
pub fn read_from_roots(
    repository: &impl CatalogueRepository,
    roots: &[PathBuf],
    id: &str,
) -> Result<(Vec<u8>, &'static str), String> {
    let snapshot = repository
        .snapshot()
        .map_err(|e| e.to_string())?
        .ok_or("Catalogue unavailable")?;
    read_from_snapshot(&snapshot, roots, id)
}

pub fn read_from_snapshot(
    snapshot: &CatalogueSnapshot,
    roots: &[PathBuf],
    id: &str,
) -> Result<(Vec<u8>, &'static str), String> {
    let id = AssetId::try_from(id.to_owned())?;
    let asset = snapshot
        .assets
        .assets
        .iter()
        .find(|a| a.id == id)
        .ok_or("Unknown asset")?;
    let mime = match asset.media_type.as_str() {
        "image/png" => "image/png",
        "image/jpeg" => "image/jpeg",
        "image/gif" => "image/gif",
        "image/webp" => "image/webp",
        _ => return Err("Unsupported media type".into()),
    };
    for root in roots {
        if !root.exists() {
            continue;
        }
        let root = root.canonicalize().map_err(|e| e.to_string())?;
        let candidate = root.join(asset.relative_path.as_str());
        if !candidate.exists() {
            continue;
        }
        let path = candidate.canonicalize().map_err(|e| e.to_string())?;
        if !path.starts_with(&root) || !path.is_file() {
            return Err("Asset outside configured root".into());
        }
        return Ok((std::fs::read(path).map_err(|e| e.to_string())?, mime));
    }
    Err("Registered media file unavailable".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::{AppResult, catalogue::*, desktop::reference_catalogue};
    #[test]
    fn serves_only_registered_existing_media() -> AppResult<()> {
        let mut repo = InMemoryCatalogue::default();
        import_catalogue(&mut repo, &reference_catalogue()?)?;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
        let (png, mime) = read(&repo, &root, "asset:natsu:portrait")?;
        assert_eq!(mime, "image/png");
        assert!(png.starts_with(b"\x89PNG"));
        let (gif, mime) = read(&repo, &root, "asset:natsu:skill_preview")?;
        assert_eq!(mime, "image/gif");
        assert!(gif.starts_with(b"GIF"));
        for id in ["../../Cargo.toml", "asset:missing", "C:/file"] {
            assert!(read(&repo, &root, id).is_err());
        }
        assert!(read(&repo, &root.join("missing"), "asset:natsu:portrait").is_err());
        Ok(())
    }
    #[test]
    fn rejects_unsupported_media() -> AppResult<()> {
        let seed = reference_catalogue()?;
        let mut assets = seed.snapshot().assets.clone();
        assets.assets[0].media_type = "text/html".into();
        let pack = ValidatedCatalogue::new(
            seed.info().clone(),
            seed.documents().to_vec(),
            seed.stats_json().into(),
            assets,
        )?;
        let mut repo = InMemoryCatalogue::default();
        import_catalogue(&mut repo, &pack)?;
        assert!(read(&repo, Path::new("."), "asset:natsu:portrait").is_err());
        Ok(())
    }
    #[test]
    fn installed_package_media_precedes_bundled_media_with_fallback() -> AppResult<()> {
        let mut repo = InMemoryCatalogue::default();
        import_catalogue(&mut repo, &reference_catalogue()?)?;
        let overlay = tempfile::tempdir()?;
        let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
        let asset = repo
            .snapshot()?
            .unwrap()
            .assets
            .assets
            .into_iter()
            .find(|a| a.id.as_str() == "asset:natsu:portrait")
            .unwrap();
        let roots = [overlay.path().to_owned(), bundled.clone()];
        let original = read_from_roots(&repo, &roots, "asset:natsu:portrait")?.0;
        let path = overlay.path().join(asset.relative_path.as_str());
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(&path, &original)?;
        assert_eq!(
            read_from_roots(&repo, &roots, "asset:natsu:portrait")?.0,
            original
        );
        assert!(
            read_from_roots(
                &repo,
                &[overlay.path().to_owned()],
                "asset:natsu:skill_preview"
            )
            .is_err()
        );
        assert!(read_from_roots(&repo, &roots, "asset:natsu:skill_preview").is_ok());
        Ok(())
    }
}
