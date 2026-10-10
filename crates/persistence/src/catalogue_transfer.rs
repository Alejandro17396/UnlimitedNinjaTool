//! Single-file offline catalogue exchange. Streams media; never includes a database or user data.
//! Version 1: magic, LE metadata length, SHA-256(metadata), JSON metadata, then media in order.
use application::{AppResult, catalogue::*, catalogue_update::canonical_document};
use domain::{AssetManifest, AssetRelativePath};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const MAGIC: &[u8] = b"UNLIMITED-NINJA-CATALOGUE\n";
const MAX_HEADER: u64 = 64 * 1024 * 1024;
const MAX_MEDIA: u64 = 128 * 1024 * 1024;
const MAX_TOTAL: u64 = 4 * 1024 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    format: String,
    version: u32,
    info: PackInfo,
    documents: Vec<String>,
    stats_json: String,
    assets: AssetManifest,
    media: Vec<Media>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Media {
    path: String,
    size: u64,
    sha256: String,
}

pub struct PreparedPackage {
    pub catalogue: ValidatedCatalogue,
    pub token: String,
    pub file_name: String,
    root: tempfile::TempDir,
}
impl PreparedPackage {
    pub fn root(&self) -> &Path {
        self.root.path()
    }
    /// Check every destination before copying any. Existing media are immutable.
    pub fn install_media(&self, destination: &Path) -> AppResult<usize> {
        let mut missing = Vec::new();
        let mut planned = BTreeSet::new();
        fs::create_dir_all(destination)?;
        let root = destination.canonicalize()?;
        for asset in &self.catalogue.snapshot().assets.assets {
            let relative = asset.relative_path.as_str();
            let source = self.root().join(relative);
            let target = destination.join(relative);
            // Resolve existing ancestors too: do not write through a directory symlink.
            let mut ancestor = target.as_path();
            while !ancestor.exists() {
                ancestor = ancestor.parent().ok_or("Missing media parent")?;
            }
            if !ancestor.canonicalize()?.starts_with(&root) {
                return Err("Media destination outside catalogue folder".into());
            }
            if target.exists() {
                if !target.is_file() || hash_file(&target)?.0 != hash_file(&source)?.0 {
                    return Err(format!("Existing media differs: {relative}").into());
                }
            } else if planned.insert(target.clone()) {
                missing.push((source, target));
            }
        }
        for (source, target) in &missing {
            let parent = target.parent().ok_or("Missing media parent")?;
            fs::create_dir_all(parent)?;
            if !parent.canonicalize()?.starts_with(&root) {
                return Err("Media destination outside catalogue folder".into());
            }
            let mut file = tempfile::NamedTempFile::new_in(parent)?;
            std::io::copy(&mut fs::File::open(source)?, &mut file)?;
            file.persist_noclobber(target)?;
        }
        Ok(missing.len())
    }
}

fn copy_hashed(
    input: &mut impl Read,
    output: &mut impl Write,
    limit: u64,
) -> AppResult<(String, u64)> {
    let mut digest = Sha256::new();
    let mut size = 0;
    let mut buffer = [0_u8; 128 * 1024];
    loop {
        let count = input.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        size += count as u64;
        if size > limit {
            return Err("Catalogue media exceeds the supported size".into());
        }
        digest.update(&buffer[..count]);
        output.write_all(&buffer[..count])?;
    }
    Ok((format!("{:x}", digest.finalize()), size))
}
fn hash_file(path: &Path) -> AppResult<(String, u64)> {
    copy_hashed(&mut fs::File::open(path)?, &mut std::io::sink(), MAX_MEDIA)
}
fn resolve_media(roots: &[PathBuf], path: &AssetRelativePath) -> AppResult<PathBuf> {
    for root in roots {
        if !root.exists() {
            continue;
        }
        let root = root.canonicalize()?;
        let candidate = root.join(path.as_str());
        if !candidate.exists() {
            continue;
        }
        let resolved = candidate.canonicalize()?;
        if !resolved.starts_with(root) || !resolved.is_file() {
            return Err(format!(
                "Media outside configured folder: {} (resolved as {})",
                path.as_str(),
                resolved.display()
            )
            .into());
        }
        return Ok(resolved);
    }
    Err(format!("Missing registered image: {}", path.as_str()).into())
}

/// A clean, checked catalogue beside a distributed executable. No SQLite or local state.
/// Uses the same normalized content/media as a shared package, with the existing folder format.
pub fn export_distribution(
    stored: &StoredCatalogue,
    roots: &[PathBuf],
    output: &Path,
) -> AppResult<()> {
    if output.exists() {
        return Err("Distribution catalogue destination already exists".into());
    }
    let staged = tempfile::tempdir_in(output.parent().ok_or("Missing output parent")?)?;
    let archive = staged.path().join("source.uncatalogue");
    export(stored, roots, &archive)?;
    let prepared = read(&archive)?;
    prepared.install_media(&staged.path().join("assets"))?;
    fs::remove_file(archive)?;
    fs::create_dir(staged.path().join("catalogue-content"))?;
    let mut files = BTreeSet::new();
    let mut content_files = Vec::new();
    for (index, document) in prepared.catalogue.documents().iter().enumerate() {
        let file = format!("catalogue-content/{index:04}.json");
        fs::write(staged.path().join(&file), document)?;
        files.insert(file.clone());
        content_files.push(file);
    }
    for (file, text) in [
        (
            "catalogue-registry.json",
            prepared.catalogue.stats_json().to_owned(),
        ),
        (
            "catalogue-assets.json",
            serde_json::to_string_pretty(&prepared.catalogue.snapshot().assets)?,
        ),
        (
            "bundled-catalogue.json",
            serde_json::to_string_pretty(&serde_json::json!({
                "schema_version": "0.1",
                "pack_id": prepared.catalogue.info().id,
                "pack_version": prepared.catalogue.info().version,
                "content_files": content_files,
                "stats_file": "catalogue-registry.json",
                "assets_file": "catalogue-assets.json"
            }))?,
        ),
    ] {
        fs::write(staged.path().join(file), text)?;
        files.insert(file.to_owned());
    }
    for asset in &prepared.catalogue.snapshot().assets.assets {
        files.insert(format!("assets/{}", asset.relative_path.as_str()));
    }
    let hashes = files
        .into_iter()
        .map(|file| Ok((file.clone(), hash_file(&staged.path().join(file))?.0)))
        .collect::<AppResult<BTreeMap<_, _>>>()?;
    fs::write(
        staged.path().join("integrity.json"),
        serde_json::to_vec_pretty(&serde_json::json!({"files": hashes}))?,
    )?;
    // Validate the public folder contract before publishing it.
    crate::package::load(staged.path(), &staged.path().join("bundled-catalogue.json"))?;
    fs::rename(staged.path(), output)?;
    Ok(())
}

/// Normalize media names by their bytes so future packages never overwrite old image bytes.
/// Write atomically: an error leaves an existing export untouched.
pub fn export(stored: &StoredCatalogue, roots: &[PathBuf], output: &Path) -> AppResult<()> {
    let catalogue = stored.validate()?;
    let documents = catalogue
        .snapshot()
        .contents
        .iter()
        .map(|c| canonical_document(c).map(|v| v.to_string()))
        .collect::<AppResult<Vec<_>>>()?;
    let stats_json = serde_json::to_string(&catalogue.snapshot().stats)?;
    let mut assets = catalogue.snapshot().assets.clone();
    let mut sources = Vec::new();
    let mut media = Vec::new();
    let mut paths = BTreeSet::new();
    let mut total = 0;
    for asset in &mut assets.assets {
        let source = resolve_media(roots, &asset.relative_path)?;
        let mut signature = [0_u8; 12];
        let count = fs::File::open(&source)?.read(&mut signature)?;
        if application::catalogue_audit::sniff_media_type(&signature[..count])
            != Some(asset.media_type.as_str())
        {
            return Err(format!(
                "Invalid registered image type: {}",
                asset.relative_path.as_str()
            )
            .into());
        }
        let (sha256, size) = hash_file(&source)?;
        if size == 0 {
            return Err("Empty registered image".into());
        }
        let extension = match asset.media_type.as_str() {
            "image/png" => "png",
            "image/jpeg" => "jpg",
            "image/webp" => "webp",
            "image/gif" => "gif",
            _ => return Err("Unsupported catalogue media type".into()),
        };
        let path = format!("shared/{sha256}.{extension}");
        asset.relative_path = path.clone().try_into()?;
        if paths.insert(path.clone()) {
            total += size;
            if total > MAX_TOTAL {
                return Err("Catalogue package exceeds 4 GiB".into());
            }
            media.push(Media { path, size, sha256 });
            sources.push(source);
        }
    }
    let identity = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(&documents, &stats_json, &assets))?)
    );
    let header = Header {
        format: "unlimited-ninja/catalogue".into(),
        version: 1,
        info: PackInfo {
            id: stored.info.id.clone(),
            version: format!("shared-{}", &identity[..24]),
        },
        documents,
        stats_json,
        assets,
        media,
    };
    let bytes = serde_json::to_vec(&header)?;
    if bytes.len() as u64 > MAX_HEADER {
        return Err("Catalogue metadata exceeds 64 MiB".into());
    }
    let parent = output.parent().ok_or("Choose an export folder")?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(MAGIC)?;
    file.write_all(&(bytes.len() as u64).to_le_bytes())?;
    file.write_all(&Sha256::digest(&bytes))?;
    file.write_all(&bytes)?;
    for (source, item) in sources.iter().zip(&header.media) {
        let (hash, size) = copy_hashed(&mut fs::File::open(source)?, &mut file, MAX_MEDIA)?;
        if hash != item.sha256 || size != item.size {
            return Err("An image changed while exporting; retry the export".into());
        }
    }
    file.as_file().sync_all()?;
    file.persist(output)?;
    Ok(())
}

/// Extract only declared media into an owned temporary directory; verify all bytes before preview.
pub fn read(path: &Path) -> AppResult<PreparedPackage> {
    if fs::metadata(path)?.len() > MAX_TOTAL + MAX_HEADER + 128 {
        return Err("Catalogue package exceeds the supported size".into());
    }
    let mut file = fs::File::open(path)?;
    let mut magic = vec![0_u8; MAGIC.len()];
    file.read_exact(&mut magic)?;
    if magic != MAGIC {
        return Err("This is not an Unlimited Ninja catalogue package (.uncatalogue)".into());
    }
    let mut length = [0_u8; 8];
    file.read_exact(&mut length)?;
    let length = u64::from_le_bytes(length);
    if length == 0 || length > MAX_HEADER {
        return Err("Invalid catalogue metadata size".into());
    }
    let mut expected = [0_u8; 32];
    file.read_exact(&mut expected)?;
    let mut bytes = vec![0_u8; length as usize];
    file.read_exact(&mut bytes)?;
    if Sha256::digest(&bytes)[..] != expected {
        return Err("Catalogue metadata checksum mismatch".into());
    }
    let header: Header = serde_json::from_slice(&bytes)?;
    if header.format != "unlimited-ninja/catalogue" || header.version != 1 {
        return Err("Unsupported catalogue package version; update the application".into());
    }
    if header.media.len() > 20_000 {
        return Err("Too many media files in catalogue package".into());
    }
    let catalogue = ValidatedCatalogue::new(
        header.info,
        header.documents,
        header.stats_json,
        header.assets,
    )?;
    let declared: BTreeSet<_> = catalogue
        .snapshot()
        .assets
        .assets
        .iter()
        .map(|a| a.relative_path.as_str().to_owned())
        .collect();
    let mut paths = BTreeSet::new();
    let root = tempfile::tempdir()?;
    let mut total = 0;
    for media in header.media {
        let relative: AssetRelativePath = media.path.clone().try_into()?;
        if !declared.contains(relative.as_str())
            || !paths.insert(media.path.clone())
            || media.size == 0
            || media.size > MAX_MEDIA
        {
            return Err("Invalid or duplicate catalogue media declaration".into());
        }
        let asset = catalogue
            .snapshot()
            .assets
            .assets
            .iter()
            .find(|a| a.relative_path.as_str() == relative.as_str())
            .ok_or("Missing media definition")?;
        let extension = match asset.media_type.as_str() {
            "image/png" => "png",
            "image/jpeg" => "jpg",
            "image/gif" => "gif",
            "image/webp" => "webp",
            _ => return Err("Unsupported catalogue media type".into()),
        };
        if media.sha256.len() != 64
            || !media
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || media.path != format!("shared/{}.{}", media.sha256, extension)
        {
            return Err("Invalid content-addressed image path".into());
        }
        total += media.size;
        if total > MAX_TOTAL {
            return Err("Catalogue package exceeds 4 GiB".into());
        }
        let target = root.path().join(relative.as_str());
        fs::create_dir_all(target.parent().ok_or("Invalid media path")?)?;
        let (hash, size) = copy_hashed(
            &mut Read::by_ref(&mut file).take(media.size),
            &mut fs::File::create(&target)?,
            MAX_MEDIA,
        )?;
        if size != media.size || hash != media.sha256 {
            return Err(format!("Image checksum mismatch: {}", media.path).into());
        }
        let mut signature = [0_u8; 12];
        let count = fs::File::open(&target)?.read(&mut signature)?;
        if application::catalogue_audit::sniff_media_type(&signature[..count])
            != Some(asset.media_type.as_str())
        {
            return Err("Invalid catalogue image signature".into());
        }
    }
    if paths != declared {
        return Err("Catalogue package is missing registered media".into());
    }
    let mut extra = [0_u8; 1];
    if file.read(&mut extra)? != 0 {
        return Err("Unexpected trailing data in catalogue package".into());
    }
    Ok(PreparedPackage {
        catalogue,
        root,
        token: format!("{:x}", Sha256::digest(&bytes)),
        file_name: path
            .file_name()
            .ok_or("Package filename missing")?
            .to_string_lossy()
            .into_owned(),
    })
}
