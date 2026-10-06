//! Catalogue backups as the Game Data Manager lists, restores and retains them. A backup is a
//! consistent SQLite copy of `catalogue.sqlite` (never of `user-data.sqlite`, never media) named
//! `catalogue-before-<reason>-r<revision>-<UTC time>-<unique>.sqlite`, with an optional metadata
//! sidecar `<backup>.json` written by `SqliteCatalogue::backup_labelled`.
//!
//! Retention (docs/41): only runtime backups (the `backups` folder) are ever removed, and only by
//! `prune`: it keeps the `KEEP_RECENT` newest, plus the newest backup of each of the
//! `KEEP_DAYS` most recent days that have one, plus whatever the caller protects (the backup just
//! taken, the pre-restore backup of a restore in progress). The newest backup is never removed.
//! Backups in the data folder itself (package installations, repairs, older versions) are listed
//! and restorable, never removed automatically.
use application::{AppResult, user_data::format_rfc3339};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

pub const KEEP_RECENT: usize = 10;
pub const KEEP_DAYS: usize = 7;
const PREFIX: &str = "catalogue-before-";

/// What a labelled backup is for: shown in the Backups list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupLabel {
    /// `CREATE`, `EDIT`, `DUPLICATE`, `ARCHIVE`, `UNARCHIVE`, `DELETE`, `RESTORE_ORIGINAL`,
    /// `RESTORE_BACKUP`.
    pub operation: String,
    pub content_id: Option<String>,
    pub content_name: Option<String>,
}
/// The sidecar of a labelled backup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupMeta {
    pub reason: String,
    pub revision: u64,
    pub created_at: String,
    pub pack_id: Option<String>,
    pub pack_version: Option<String>,
    pub operation: String,
    pub content_id: Option<String>,
    pub content_name: Option<String>,
}
pub(crate) fn sidecar(backup: &Path) -> PathBuf {
    let mut name = backup.as_os_str().to_owned();
    name.push(".json");
    PathBuf::from(name)
}

/// One backup, as the Backups list shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BackupInfo {
    /// The file name: the backup's identity for Restore (never a path from the frontend).
    pub file_name: String,
    pub reason: String,
    /// The revision the backup preserves, when its name or sidecar says it.
    pub revision: Option<u64>,
    /// UTC, RFC 3339: from the sidecar, the name, or the file's modification time.
    pub created_at: String,
    pub size: u64,
    pub operation: Option<String>,
    pub content_id: Option<String>,
    pub content_name: Option<String>,
    pub pack_id: Option<String>,
    pub pack_version: Option<String>,
    /// In the data folder itself (package installation, repair, older versions): listed and
    /// restorable, never removed automatically.
    pub legacy: bool,
}

/// `YYYYMMDDTHHMMSS` -> `YYYY-MM-DDTHH:MM:SSZ`.
fn stamp_time(stamp: &str) -> Option<String> {
    let b = stamp.as_bytes();
    (b.len() == 15 && b[8] == b'T' && stamp.chars().filter(char::is_ascii_digit).count() == 14)
        .then(|| {
            format!(
                "{}-{}-{}T{}:{}:{}Z",
                &stamp[0..4],
                &stamp[4..6],
                &stamp[6..8],
                &stamp[9..11],
                &stamp[11..13],
                &stamp[13..15]
            )
        })
}
/// Reason, revision and time from a backup's name (`None` when the name is not a backup's).
fn parse_name(name: &str) -> Option<(String, Option<u64>, Option<String>)> {
    let rest = name.strip_prefix(PREFIX)?.strip_suffix(".sqlite")?;
    let parts: Vec<&str> = rest.split('-').collect();
    let at = parts.iter().position(|p| {
        p.len() > 1 && p.starts_with('r') && p[1..].chars().all(|c| c.is_ascii_digit())
    });
    match at {
        Some(at) if at > 0 => {
            let reason = parts[..at].join("-");
            let revision = parts[at][1..].parse().ok();
            let time = parts.get(at + 1).and_then(|s| stamp_time(s));
            Some((reason, revision, time))
        }
        _ => Some((rest.to_owned(), None, None)),
    }
}
fn modified(path: &Path) -> String {
    let seconds = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    format_rfc3339(seconds)
}

fn describe(path: &Path, legacy: bool) -> Option<BackupInfo> {
    let file_name = path.file_name()?.to_str()?.to_owned();
    let (reason, revision, time) = parse_name(&file_name)?;
    let metadata = std::fs::symlink_metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let meta: Option<BackupMeta> = std::fs::read(sidecar(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    Some(BackupInfo {
        reason: meta.as_ref().map_or(reason, |m| m.reason.clone()),
        revision: meta.as_ref().map(|m| m.revision).or(revision),
        created_at: meta
            .as_ref()
            .map(|m| m.created_at.clone())
            .or(time)
            .unwrap_or_else(|| modified(path)),
        size: metadata.len(),
        operation: meta.as_ref().map(|m| m.operation.clone()),
        content_id: meta.as_ref().and_then(|m| m.content_id.clone()),
        content_name: meta.as_ref().and_then(|m| m.content_name.clone()),
        pack_id: meta.as_ref().and_then(|m| m.pack_id.clone()),
        pack_version: meta.and_then(|m| m.pack_version),
        legacy,
        file_name,
    })
}

/// Every backup in `runtime` (the `backups` folder) and in `legacy` (the data folder), newest
/// first. Files that are not backups (and links) are ignored.
pub fn list(runtime: &Path, legacy: &Path) -> AppResult<Vec<BackupInfo>> {
    let mut found = Vec::new();
    for (directory, is_legacy) in [(runtime, false), (legacy, true)] {
        let Ok(entries) = std::fs::read_dir(directory) else {
            continue;
        };
        for entry in entries {
            if let Some(info) = describe(&entry?.path(), is_legacy) {
                found.push(info);
            }
        }
    }
    found.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then(b.revision.cmp(&a.revision))
            .then(b.file_name.cmp(&a.file_name))
    });
    Ok(found)
}

/// The backup named `file_name` in one of the two folders. Only a plain backup file name is
/// accepted (no separators, no other files): the frontend never names a path.
pub fn locate(runtime: &Path, legacy: &Path, file_name: &str) -> AppResult<PathBuf> {
    if file_name.contains(['/', '\\', ':']) || parse_name(file_name).is_none() {
        return Err(format!("Not a catalogue backup: {file_name}").into());
    }
    for directory in [runtime, legacy] {
        let path = directory.join(file_name);
        if std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
            return Ok(path);
        }
    }
    Err(format!("Backup not found: {file_name}").into())
}

/// Applies the retention policy to the runtime `backups` folder (module documentation). Never
/// removes the newest backup nor any of `protect`. Returns the removed files.
pub fn prune(runtime: &Path, protect: &[PathBuf]) -> AppResult<Vec<PathBuf>> {
    let backups: Vec<BackupInfo> = list(runtime, Path::new(""))?
        .into_iter()
        .filter(|b| !b.legacy)
        .collect();
    let protected: BTreeSet<String> = protect
        .iter()
        .filter_map(|p| p.file_name()?.to_str().map(str::to_owned))
        .collect();
    let mut keep: BTreeSet<&str> = backups
        .iter()
        .take(KEEP_RECENT.max(1))
        .map(|b| b.file_name.as_str())
        .collect();
    let mut days = Vec::new();
    for backup in &backups {
        let day = backup.created_at.get(..10).unwrap_or_default();
        if !days.contains(&day) {
            if days.len() == KEEP_DAYS {
                break;
            }
            days.push(day);
            keep.insert(&backup.file_name);
        }
    }
    let mut removed = Vec::new();
    for backup in &backups {
        if keep.contains(backup.file_name.as_str()) || protected.contains(&backup.file_name) {
            continue;
        }
        let path = runtime.join(&backup.file_name);
        std::fs::remove_file(&path)?;
        let _ = std::fs::remove_file(sidecar(&path));
        removed.push(path);
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_parsed_with_and_without_time() {
        assert_eq!(
            parse_name("catalogue-before-apply-r12-20261006T101500-ab12.sqlite"),
            Some((
                "apply".into(),
                Some(12),
                Some("2026-10-06T10:15:00Z".into())
            ))
        );
        assert_eq!(
            parse_name("catalogue-before-pre-restore-r3-x9Yz.sqlite"),
            Some(("pre-restore".into(), Some(3), None))
        );
        assert_eq!(
            parse_name("catalogue-before-display-text-20261004.sqlite"),
            Some(("display-text-20261004".into(), None, None))
        );
        assert_eq!(parse_name("catalogue.sqlite"), None);
        assert_eq!(parse_name("catalogue-before-x.json"), None);
    }
}
