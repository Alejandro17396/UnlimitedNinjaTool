//! Images chosen in the Game Data Manager (docs/41 §7). Choosing a file never makes it an asset:
//!
//! `Select (native picker) -> Stage -> Preview -> Draft -> Apply`
//!
//! - **Stage** reads the chosen regular file (links refused, at most `MAX_IMAGE_BYTES`), detects
//!   its type from its first bytes (never from its name or extension), accepts only the types the
//!   media protocol serves (PNG, JPEG, GIF, WebP), hashes it (SHA-256) and copies it to
//!   `<data>/staging/<sha256>.<ext>`. Nothing is registered: the Draft only names the hash.
//! - **Apply** installs the staged files the plan needs into `<data>/assets/user/<sha256>.<ext>`
//!   BEFORE the catalogue transaction (content-addressed and never overwritten: the same name is
//!   always the same bytes, checked). If the transaction then fails, an installed file is an
//!   unreferenced orphan (harmless); a catalogue never points to a file that does not exist.
//! - **Discard** removes staged files (a Draft closed or an image replaced before Apply). The
//!   staging folder is emptied when the application starts: Drafts live in memory only, so no
//!   staged file can be needed after a restart.
use crate::ApiError;
use application::{
    catalogue_apply::StagedFile,
    catalogue_audit::{MediaFiles, MediaProbe, MediaRoots, sniff_media_type},
    draft::{STAGED_MEDIA_TYPES, USER_ASSET_DIR},
};
use domain::AssetRelativePath;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
};

/// The largest image accepted. The largest real image today is a 24.9 MB Skill Preview GIF (the
/// installed package: 1069 files, 926 MB); 64 MiB leaves room for longer animations without
/// letting an arbitrary file be loaded into memory.
pub const MAX_IMAGE_BYTES: u64 = 64 * 1024 * 1024;

/// A staged image, as the Draft and the UI see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StagedImage {
    pub sha256: String,
    pub media_type: String,
    pub extension: String,
    pub size: u64,
    /// The chosen file's name, for display only.
    pub file_name: Option<String>,
    /// `<sha256>.<ext>`: the staged preview's name (`catalogue-asset://staged/<name>`).
    pub staged_file: String,
}

/// Where staged images wait and where Apply installs them; absent without a data folder.
#[derive(Clone)]
pub struct StagingArea {
    staging: Option<PathBuf>,
    installed: Option<PathBuf>,
}
fn staged_name_ok(name: &str) -> bool {
    let Some((hash, extension)) = name.split_once('.') else {
        return false;
    };
    hash.len() == 64
        && hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && STAGED_MEDIA_TYPES.iter().any(|(_, e)| *e == extension)
}
fn unavailable() -> ApiError {
    ApiError::unavailable("The data folder is unavailable: images cannot be staged")
}
fn invalid_image(message: impl ToString) -> ApiError {
    ApiError {
        code: "INVALID_IMAGE",
        message: message.to_string(),
    }
}
fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
/// Reads a regular file (never through a link), refusing it past `limit` bytes.
fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>, ApiError> {
    let metadata = std::fs::symlink_metadata(path).map_err(invalid_image)?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(invalid_image(
            "Only a regular image file can be used (not a link or a folder)",
        ));
    }
    if metadata.len() > limit {
        return Err(invalid_image(format!(
            "The image is {:.1} MB; the limit is {} MB",
            metadata.len() as f64 / 1_048_576.0,
            limit / 1_048_576
        )));
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut bytes))
        .map_err(invalid_image)?;
    if bytes.len() as u64 > limit {
        return Err(invalid_image(
            "The image grew past the limit while it was read",
        ));
    }
    Ok(bytes)
}
/// Writes `bytes` as `directory/name` unless a file of that name exists (content-addressed: the
/// name is the hash, so an existing file must hold the same bytes; it is checked, never replaced).
fn write_once(directory: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, ApiError> {
    std::fs::create_dir_all(directory).map_err(ApiError::unavailable)?;
    let destination = directory.join(name);
    if std::fs::symlink_metadata(&destination).is_ok() {
        let existing = read_limited(&destination, MAX_IMAGE_BYTES)?;
        if existing != bytes {
            return Err(ApiError::invalid(format!(
                "Existing media differs: {}",
                destination.display()
            )));
        }
        return Ok(destination);
    }
    let mut file = tempfile::NamedTempFile::new_in(directory).map_err(ApiError::unavailable)?;
    file.write_all(bytes).map_err(ApiError::unavailable)?;
    file.as_file().sync_all().map_err(ApiError::unavailable)?;
    match file.persist_noclobber(&destination) {
        Ok(_) => Ok(destination),
        // Written meanwhile by another call: the same name is the same bytes, checked above next time.
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => Ok(destination),
        Err(e) => Err(ApiError::unavailable(e.error)),
    }
}

impl StagingArea {
    pub fn new(data: Option<&PathBuf>) -> Self {
        Self {
            staging: data.map(|d| d.join("staging")),
            installed: data.map(|d| d.join("assets").join(USER_ASSET_DIR)),
        }
    }
    /// Empties the staging folder (start-up). Errors are ignored: a leftover file is harmless.
    pub fn clear(&self) {
        if let Some(staging) = &self.staging
            && let Ok(entries) = std::fs::read_dir(staging)
        {
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|t| t.is_file()) {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
    }
    /// Stages the bytes of a chosen file (see the module documentation).
    pub fn stage_bytes(
        &self,
        bytes: &[u8],
        file_name: Option<String>,
    ) -> Result<StagedImage, ApiError> {
        let staging = self.staging.as_ref().ok_or_else(unavailable)?;
        if bytes.len() as u64 > MAX_IMAGE_BYTES {
            return Err(invalid_image(format!(
                "The image is larger than {} MB",
                MAX_IMAGE_BYTES / 1_048_576
            )));
        }
        let media_type = sniff_media_type(bytes).ok_or_else(|| {
            invalid_image("Not a supported image: the file is not PNG, JPEG, GIF or WebP (checked from its content, not its name)")
        })?;
        let extension = STAGED_MEDIA_TYPES
            .iter()
            .find(|(t, _)| *t == media_type)
            .map(|(_, e)| *e)
            .ok_or_else(|| invalid_image(format!("{media_type} is not supported")))?;
        let sha256 = sha256_hex(bytes);
        let staged_file = format!("{sha256}.{extension}");
        write_once(staging, &staged_file, bytes)?;
        Ok(StagedImage {
            sha256,
            media_type: media_type.to_owned(),
            extension: extension.to_owned(),
            size: bytes.len() as u64,
            file_name,
            staged_file,
        })
    }
    /// Stages the file the user chose in the native picker.
    pub fn stage_path(&self, path: &Path) -> Result<StagedImage, ApiError> {
        let bytes = read_limited(path, MAX_IMAGE_BYTES)?;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        self.stage_bytes(&bytes, name)
    }
    /// Removes staged files by name; names that are not staged images are ignored.
    pub fn discard(&self, names: &[String]) {
        let Some(staging) = &self.staging else { return };
        for name in names.iter().filter(|n| staged_name_ok(n)) {
            let _ = std::fs::remove_file(staging.join(name));
        }
    }
    /// A staged image's bytes for its preview: from the staging folder, or from the installed
    /// user media when it was applied meanwhile.
    pub fn read_staged(&self, name: &str) -> Result<(Vec<u8>, &'static str), String> {
        if !staged_name_ok(name) {
            return Err("Not a staged image".into());
        }
        for folder in [&self.staging, &self.installed].into_iter().flatten() {
            let path = folder.join(name);
            if std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
                let bytes = read_limited(&path, MAX_IMAGE_BYTES).map_err(|e| e.message)?;
                let mime = sniff_media_type(&bytes).ok_or("Not an image")?;
                return Ok((bytes, mime));
            }
        }
        Err("Staged image unavailable".into())
    }
    /// Installs the staged files a write needs (before its transaction). Each file must be in the
    /// staging folder with the bytes its name promises, or already installed with them.
    pub fn install(&self, files: &[StagedFile]) -> Result<Vec<PathBuf>, ApiError> {
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let (staging, installed) = self
            .staging
            .as_ref()
            .zip(self.installed.as_ref())
            .ok_or_else(unavailable)?;
        let mut done = Vec::new();
        for file in files {
            if !staged_name_ok(&file.file_name)
                || file.relative_path != format!("{USER_ASSET_DIR}/{}", file.file_name)
            {
                return Err(invalid_image(format!(
                    "Not a staged image: {}",
                    file.relative_path
                )));
            }
            let source = [staging, installed]
                .into_iter()
                .map(|folder| folder.join(&file.file_name))
                .find(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file()))
                .ok_or_else(|| {
                    invalid_image(format!(
                        "The chosen image {} is no longer staged: choose it again",
                        file.file_name
                    ))
                })?;
            let bytes = read_limited(&source, MAX_IMAGE_BYTES)?;
            if sha256_hex(&bytes) != file.sha256 {
                return Err(invalid_image(format!(
                    "The staged image {} changed since it was chosen: choose it again",
                    file.file_name
                )));
            }
            done.push(write_once(installed, &file.file_name, &bytes)?);
        }
        Ok(done)
    }
    /// The media roots plus the staging folder, for validating a Draft whose images are staged:
    /// a `user/<name>` path not installed yet is probed in the staging folder.
    pub fn with_roots<'a>(&'a self, roots: &'a MediaRoots) -> WithStaging<'a> {
        WithStaging {
            roots,
            staging: self.staging.as_deref(),
        }
    }
}

pub struct WithStaging<'a> {
    roots: &'a MediaRoots,
    staging: Option<&'a Path>,
}
impl MediaFiles for WithStaging<'_> {
    fn probe(&self, path: &AssetRelativePath) -> MediaProbe {
        match self.roots.probe(path) {
            MediaProbe::Missing => {}
            found => return found,
        }
        let (Some(staging), Some(name)) = (
            self.staging,
            path.as_str().strip_prefix(&format!("{USER_ASSET_DIR}/")),
        ) else {
            return MediaProbe::Missing;
        };
        if !staged_name_ok(name) {
            return MediaProbe::Missing;
        }
        let file = staging.join(name);
        match std::fs::symlink_metadata(&file) {
            Ok(m) if m.is_file() => {}
            Ok(_) => return MediaProbe::Unreadable("not a regular file".into()),
            Err(_) => return MediaProbe::Missing,
        }
        let mut header = Vec::new();
        match std::fs::File::open(&file).and_then(|f| f.take(16).read_to_end(&mut header)) {
            // Root 0 is the installed root: where Apply will put it.
            Ok(_) => MediaProbe::Found { root: 0, header },
            Err(e) => MediaProbe::Unreadable(e.to_string()),
        }
    }
    fn installed_files(&self) -> Option<Vec<String>> {
        self.roots.installed_files()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png() -> Vec<u8> {
        std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/images/ninjas/natsu-face.png"),
        )
        .unwrap()
    }
    fn area() -> (tempfile::TempDir, StagingArea) {
        let dir = tempfile::tempdir().unwrap();
        let area = StagingArea::new(Some(&dir.path().to_path_buf()));
        (dir, area)
    }

    #[test]
    fn staging_detects_the_type_by_signature_and_names_by_hash() {
        let (dir, area) = area();
        let bytes = png();
        // The name and the extension the user gave are never trusted.
        let path = dir.path().join("portrait.gif");
        std::fs::write(&path, &bytes).unwrap();
        let staged = area.stage_path(&path).unwrap();
        assert_eq!(staged.media_type, "image/png");
        assert_eq!(staged.extension, "png");
        assert_eq!(staged.sha256, sha256_hex(&bytes));
        assert_eq!(staged.staged_file, format!("{}.png", staged.sha256));
        assert_eq!(staged.file_name.as_deref(), Some("portrait.gif"));
        assert_eq!(
            std::fs::read(dir.path().join("staging").join(&staged.staged_file)).unwrap(),
            bytes
        );
        // Not in the media folder: staging is not registering.
        assert!(!dir.path().join("assets").exists());
        // The same bytes again are the same staged file.
        assert_eq!(
            area.stage_bytes(&bytes, None).unwrap().staged_file,
            staged.staged_file
        );
        // Every supported signature.
        for (header, media_type) in [
            (&b"\xFF\xD8\xFF\xE0rest"[..], "image/jpeg"),
            (&b"GIF89a....."[..], "image/gif"),
            (&b"RIFF\x10\0\0\0WEBPVP8 "[..], "image/webp"),
        ] {
            assert_eq!(
                area.stage_bytes(header, None).unwrap().media_type,
                media_type
            );
        }
    }

    #[test]
    fn staging_refuses_what_is_not_a_supported_image() {
        let (dir, area) = area();
        // A wrong signature behind an image extension.
        let fake = dir.path().join("fake.png");
        std::fs::write(&fake, b"<html>not an image</html>").unwrap();
        assert_eq!(area.stage_path(&fake).unwrap_err().code, "INVALID_IMAGE");
        // An unsupported real type (BMP, TIFF).
        assert!(area.stage_bytes(b"BM\x36\0\0\0\0\0", None).is_err());
        assert!(area.stage_bytes(b"II*\0\x08\0\0\0", None).is_err());
        // A folder, a missing file.
        assert!(area.stage_path(dir.path()).is_err());
        assert!(area.stage_path(&dir.path().join("missing.png")).is_err());
        // Over the size limit (checked before reading).
        assert!(read_limited(&fake, 4).is_err());
        let big = vec![0u8; (MAX_IMAGE_BYTES + 1) as usize];
        assert!(area.stage_bytes(&big, None).is_err());
        assert!(
            !dir.path().join("staging").exists()
                || std::fs::read_dir(dir.path().join("staging"))
                    .unwrap()
                    .count()
                    == 0
        );
    }

    #[test]
    fn install_copies_once_checks_bytes_and_discard_cleans_staging() {
        let (dir, area) = area();
        let staged = area.stage_bytes(&png(), None).unwrap();
        let file = StagedFile {
            relative_path: format!("user/{}", staged.staged_file),
            file_name: staged.staged_file.clone(),
            sha256: staged.sha256.clone(),
        };
        let installed = area.install(std::slice::from_ref(&file)).unwrap();
        assert_eq!(std::fs::read(&installed[0]).unwrap(), png());
        // Installing again is a no-op (same bytes); a staged file that changed is refused.
        area.install(std::slice::from_ref(&file)).unwrap();
        std::fs::write(
            dir.path().join("staging").join(&file.file_name),
            b"\x89PNG\r\n\x1a\nother",
        )
        .unwrap();
        std::fs::remove_file(&installed[0]).unwrap();
        assert_eq!(
            area.install(std::slice::from_ref(&file)).unwrap_err().code,
            "INVALID_IMAGE"
        );
        // Discard: staged files go, anything else named is ignored.
        area.discard(&[file.file_name.clone(), "../catalogue.sqlite".into()]);
        assert!(!dir.path().join("staging").join(&file.file_name).exists());
        // A staged file that is gone cannot be installed.
        assert_eq!(area.install(&[file]).unwrap_err().code, "INVALID_IMAGE");
        // Names that are not hash names are never served.
        assert!(area.read_staged("../catalogue.sqlite").is_err());
    }

    #[test]
    fn the_staging_folder_is_cleared_at_start() {
        let (dir, area) = area();
        let staged = area.stage_bytes(&png(), None).unwrap();
        area.clear();
        assert!(!dir.path().join("staging").join(staged.staged_file).exists());
    }
}
