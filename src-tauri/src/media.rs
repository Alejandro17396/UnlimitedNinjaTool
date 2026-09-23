//! Resolve registered IDs only; no filename inference or arbitrary file API.
use application::catalogue::CatalogueRepository;
use domain::AssetId;
use std::path::{Path, PathBuf};

pub struct MediaRoot(pub Result<PathBuf, String>);

pub fn read(
    repository: &impl CatalogueRepository,
    root: &Path,
    id: &str,
) -> Result<(Vec<u8>, &'static str), String> {
    let id = AssetId::try_from(id.to_owned())?;
    let snapshot = repository
        .snapshot()
        .map_err(|e| e.to_string())?
        .ok_or("Catalogue unavailable")?;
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
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let path = root
        .join(asset.relative_path.as_str())
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !path.starts_with(&root) || !path.is_file() {
        return Err("Asset outside configured root".into());
    }
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    Ok((data, mime))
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
}
