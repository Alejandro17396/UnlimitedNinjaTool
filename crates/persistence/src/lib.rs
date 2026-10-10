//! SQLite adapter. No game rules and no media bytes.
use application::catalogue::*;
use application::{AppResult, parse_content};
// The catalogue adapter never touches user data: see `user_data` for the separate database.
use domain::*;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};

pub mod catalogue_transfer;
pub mod package;
pub mod user_data;
pub use user_data::SqliteUserData;

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_catalogue.sql"),
    include_str!("../migrations/002_package_baselines.sql"),
    include_str!("../migrations/003_catalogue_revision.sql"),
    include_str!("../migrations/004_content_state.sql"),
    include_str!("../migrations/005_package_receipts.sql"),
];

pub mod backups;
pub use backups::{BackupInfo, BackupLabel};

pub struct SqliteCatalogue {
    connection: Connection,
}
/// Why a runtime write of the catalogue was refused; nothing was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeWriteError {
    /// The stored revision is not the one the change was prepared on (optimistic lock).
    Stale { expected: u64, current: u64 },
    /// The change would store exactly what is stored: not a new revision.
    Unchanged,
}
impl std::fmt::Display for RuntimeWriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stale { expected, current } => write!(
                f,
                "Catalogue changed since this change was prepared (revision {expected}, now {current}). Revalidate before applying."
            ),
            Self::Unchanged => write!(f, "Nothing would change in the catalogue"),
        }
    }
}
impl std::error::Error for RuntimeWriteError {}

impl SqliteCatalogue {
    /// Consistent SQLite backup, including committed WAL pages; media remains external.
    pub fn backup_to(&self, path: &Path) -> AppResult<()> {
        self.connection.backup(rusqlite::MAIN_DB, path, None)?;
        Ok(())
    }
    /// The backup a catalogue write takes before it writes: a consistent copy in `directory`,
    /// named `catalogue-before-<reason>-r<revision>-<UTC time>-<unique>.sqlite` after why it was
    /// taken, the revision it preserves and when. The file is kept even if the write that follows
    /// fails; if the backup itself fails nothing is kept and the caller must not write. Media and
    /// user data are never part of it. `reason` is a short lowercase slug (`package`, `m4-1`, ...).
    pub fn backup_with_reason(&self, directory: &Path, reason: &str) -> AppResult<PathBuf> {
        self.backup_labelled(directory, reason, None)
    }
    /// `backup_with_reason` plus a metadata sidecar (`<backup>.json`: reason, revision, time,
    /// operation and the definition concerned) that the Backups list shows. If the sidecar cannot
    /// be written the backup is removed and the call fails: the caller must not write.
    pub fn backup_labelled(
        &self,
        directory: &Path,
        reason: &str,
        label: Option<&BackupLabel>,
    ) -> AppResult<PathBuf> {
        if reason.is_empty()
            || !reason
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(format!("Invalid backup reason {reason:?}").into());
        }
        let revision = self.catalogue_revision()?;
        let created_at = application::user_data::now_utc();
        let stamp: String = created_at
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == 'T')
            .collect();
        let file = tempfile::Builder::new()
            .prefix(&format!("catalogue-before-{reason}-r{revision}-{stamp}-"))
            .suffix(".sqlite")
            .tempfile_in(directory)?;
        self.backup_to(file.path())?;
        if let Some(label) = label {
            let info = self.read_info()?;
            let meta = backups::BackupMeta {
                reason: reason.to_owned(),
                revision,
                created_at,
                pack_id: info.as_ref().map(|i| i.id.clone()),
                pack_version: info.map(|i| i.version),
                operation: label.operation.clone(),
                content_id: label.content_id.clone(),
                content_name: label.content_name.clone(),
            };
            std::fs::write(
                backups::sidecar(file.path()),
                serde_json::to_vec_pretty(&meta)?,
            )?;
        }
        let (_, path) = file.keep()?;
        Ok(path)
    }
    fn read_info(&self) -> AppResult<Option<PackInfo>> {
        Ok(self
            .connection
            .query_row(
                "SELECT pack_id, pack_version FROM catalogue_info WHERE singleton = 1",
                [],
                |r| {
                    Ok(PackInfo {
                        id: r.get(0)?,
                        version: r.get(1)?,
                    })
                },
            )
            .optional()?)
    }
    /// The one runtime write of the catalogue (Game Data Manager Apply, Archive, Delete): in ONE
    /// immediate transaction it checks that the stored revision is still `expected_revision`
    /// (optimistic lock), replaces the catalogue with `catalogue` (already validated as a whole) and
    /// the definitions' local state with `states`, and makes it the next revision. Refused, with
    /// nothing written, when the revision moved (`Stale`) or nothing would change (`Unchanged`);
    /// any SQL failure rolls the whole transaction back. Returns the new revision.
    pub fn write_runtime(
        &mut self,
        expected_revision: u64,
        catalogue: &ValidatedCatalogue,
        states: &BTreeMap<String, ContentState>,
    ) -> AppResult<u64> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = read_revision(&tx)?
            .ok_or("Catalogue revision unavailable: database predates migration 003")?;
        if current != expected_revision {
            return Err(Box::new(RuntimeWriteError::Stale {
                expected: expected_revision,
                current,
            }));
        }
        if !write_catalogue(&tx, catalogue, Some(states))? {
            return Err(Box::new(RuntimeWriteError::Unchanged));
        }
        let revision = read_revision(&tx)?.unwrap_or(current);
        tx.commit()?;
        Ok(revision)
    }
    /// Replaces the stored catalogue with the catalogue of the backup `source` (Restore backup).
    /// The backup is never modified: it is copied to a temporary file next to the catalogue,
    /// migrated there to the current schema, and its revision is raised past the current one (a
    /// restored catalogue is a new state; the revision never goes back). Then the copy is read
    /// and validated, and only then is it copied into this database with SQLite's backup API (all
    /// pages, atomically). User data is a separate file and is never touched. Returns the new
    /// revision.
    pub fn restore_from(&mut self, source: &Path, scratch: &Path) -> AppResult<u64> {
        let current = self.catalogue_revision()?;
        let staged = tempfile::Builder::new()
            .prefix("catalogue-restoring-")
            .suffix(".sqlite")
            .tempfile_in(scratch)?;
        {
            let original =
                Connection::open_with_flags(source, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            original.backup(rusqlite::MAIN_DB, staged.path(), None)?;
        }
        {
            let prepared = SqliteCatalogue::open(staged.path())?;
            let stored = prepared
                .stored_catalogue()?
                .ok_or("The backup holds no catalogue")?;
            stored
                .validate()
                .map_err(|e| format!("The backup's catalogue does not validate: {e}"))?;
            let next = current.max(stored.revision) + 1;
            prepared.connection.execute(
                "UPDATE catalogue_revision SET revision = ?1 WHERE singleton = 1",
                params![i64::try_from(next)?],
            )?;
        }
        self.connection.restore(
            rusqlite::MAIN_DB,
            staged.path(),
            None::<fn(rusqlite::backup::Progress)>,
        )?;
        // The restored pages may predate a migration of this version: bring them up to date.
        migrate(
            &mut self.connection,
            "catalogue_migrations",
            "catalogue",
            MIGRATIONS,
        )?;
        self.catalogue_revision()
    }
    /// The stored catalogue's current revision (migration 003).
    pub fn catalogue_revision(&self) -> AppResult<u64> {
        read_revision(&self.connection)?
            .ok_or_else(|| "Catalogue revision unavailable: database predates migration 003".into())
    }
    /// The stored catalogue exactly as it is, without validating it (the Audit's input).
    pub fn stored_catalogue(&self) -> AppResult<Option<StoredCatalogue>> {
        let tx = self.connection.unchecked_transaction()?;
        let stored = read_stored(&tx)?;
        tx.commit()?;
        Ok(stored)
    }
    /// The upstream snapshot of the last applied version of `package_id`, if any.
    pub fn package_baseline(&self, package_id: &str) -> AppResult<Option<serde_json::Value>> {
        read_baseline(&self.connection, package_id)
    }
    pub fn open(path: &Path) -> AppResult<Self> {
        Self::from_connection(Connection::open(path)?)
    }
    pub fn in_memory() -> AppResult<Self> {
        Self::from_connection(Connection::open_in_memory()?)
    }
    fn from_connection(mut connection: Connection) -> AppResult<Self> {
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        migrate(
            &mut connection,
            "catalogue_migrations",
            "catalogue",
            MIGRATIONS,
        )?;
        Ok(Self { connection })
    }
}
/// Applies the pending migrations of one database inside a single transaction. Each database
/// keeps its own history table: the reference catalogue and the user data are versioned
/// independently and never share a sequence. A modified or newer history is refused untouched.
pub(crate) fn migrate(
    connection: &mut Connection,
    table: &str,
    what: &str,
    migrations: &[&str],
) -> AppResult<()> {
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS {table} (version INTEGER PRIMARY KEY, sql TEXT NOT NULL)"
    ))?;
    let history = {
        let mut stmt = tx.prepare(&format!(
            "SELECT version, sql FROM {table} ORDER BY version"
        ))?;
        stmt.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (index, (version, sql)) in history.iter().enumerate() {
        if *version != (index + 1) as i64 || migrations.get(index).copied() != Some(sql.as_str()) {
            return Err(format!("Unsupported or inconsistent {what} migration history").into());
        }
    }
    for (index, sql) in migrations.iter().enumerate().skip(history.len()) {
        tx.execute_batch(sql)?;
        tx.execute(
            &format!("INSERT INTO {table}(version, sql) VALUES (?1, ?2)"),
            params![(index + 1) as i64, sql],
        )?;
    }
    tx.commit()?;
    Ok(())
}
fn enum_text(value: &impl Serialize) -> AppResult<String> {
    serde_json::to_value(value)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "Expected string enum".into())
}
fn parse_enum<T: DeserializeOwned>(value: String) -> AppResult<T> {
    Ok(serde_json::from_value(serde_json::Value::String(value))?)
}

impl CatalogueWriter for SqliteCatalogue {
    fn replace_catalogue(&mut self, catalogue: &ValidatedCatalogue) -> AppResult<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        write_catalogue(&tx, catalogue, None)?;
        tx.commit()?;
        Ok(())
    }
}
/// Every catalogue write goes through here: it replaces the stored catalogue (and, when `states`
/// is given, the definitions' local state; otherwise the state of the IDs that remain is kept and
/// the state of removed IDs is deleted) and, when what is stored afterwards differs from what was
/// stored before, makes it the next revision in the same transaction. Rewriting an identical
/// catalogue keeps the revision. Returns whether it changed.
fn write_catalogue(
    tx: &rusqlite::Transaction<'_>,
    catalogue: &ValidatedCatalogue,
    states: Option<&BTreeMap<String, ContentState>>,
) -> AppResult<bool> {
    let before = stored_fingerprint(tx)?;
    replace_rows(tx, catalogue)?;
    if let Some(states) = states {
        tx.execute("DELETE FROM catalogue_content_state", [])?;
        for (id, state) in states.iter().filter(|(_, s)| !s.is_default()) {
            tx.execute(
                "INSERT INTO catalogue_content_state(content_id, archived, archived_at, modified_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, state.archived, state.archived_at, state.modified_at],
            )?;
        }
    }
    tx.execute(
        "DELETE FROM catalogue_content_state WHERE content_id NOT IN (SELECT id FROM catalogue_content)",
        [],
    )?;
    let changed = stored_fingerprint(tx)? != before;
    if changed {
        tx.execute(
            "UPDATE catalogue_revision SET revision = revision + 1 WHERE singleton = 1",
            [],
        )?;
    }
    Ok(changed)
}
/// A digest of every stored catalogue row, in storage order.
fn stored_fingerprint(connection: &Connection) -> AppResult<Vec<u8>> {
    let mut digest = Sha256::new();
    for sql in [
        "SELECT pack_id || char(31) || pack_version || char(31) || asset_schema_version || char(31) || stats_document FROM catalogue_info",
        "SELECT position || char(31) || document FROM catalogue_content ORDER BY position",
        "SELECT position || char(31) || id || char(31) || relative_path || char(31) || media_type FROM catalogue_assets ORDER BY position",
        "SELECT position || char(31) || entity_id || char(31) || role || char(31) || asset_id FROM catalogue_entity_assets ORDER BY position",
        // Archiving is a change of the effective catalogue; timestamps alone are not.
        "SELECT content_id FROM catalogue_content_state WHERE archived = 1 ORDER BY content_id",
    ] {
        let mut stmt = connection.prepare(sql)?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            digest.update(row.get::<_, String>(0)?.as_bytes());
            digest.update([30u8]);
        }
        digest.update([29u8]);
    }
    Ok(digest.finalize().to_vec())
}
fn replace_rows(tx: &rusqlite::Transaction<'_>, catalogue: &ValidatedCatalogue) -> AppResult<()> {
    tx.execute_batch("DELETE FROM catalogue_entity_assets; DELETE FROM catalogue_entities; DELETE FROM catalogue_assets; DELETE FROM catalogue_content; DELETE FROM catalogue_info;")?;
    for (position, (content, document)) in catalogue
        .snapshot()
        .contents
        .iter()
        .zip(catalogue.documents())
        .enumerate()
    {
        let summary = entry(content);
        tx.execute(
            "INSERT INTO catalogue_content(id,kind,name,position,document) VALUES (?1,?2,?3,?4,?5)",
            params![
                summary.id.0,
                enum_text(&summary.kind)?,
                summary.name,
                position as i64,
                document
            ],
        )?;
    }
    for entity in catalogue.entities() {
        tx.execute(
            "INSERT INTO catalogue_entities(id,owner_id,kind) VALUES (?1,?2,?3)",
            params![entity.id.0, entity.owner_id.0, enum_text(&entity.kind)?],
        )?;
    }
    for (position, asset) in catalogue.snapshot().assets.assets.iter().enumerate() {
        tx.execute("INSERT INTO catalogue_assets(id,relative_path,media_type,position) VALUES (?1,?2,?3,?4)",
                params![asset.id.as_str(), asset.relative_path.as_str(), asset.media_type, position as i64])?;
    }
    for (position, reference) in catalogue.snapshot().assets.entity_assets.iter().enumerate() {
        tx.execute("INSERT INTO catalogue_entity_assets(position,entity_id,role,asset_id) VALUES (?1,?2,?3,?4)",
                params![position as i64, reference.entity_id.0, enum_text(&reference.role)?, reference.asset_id.as_str()])?;
    }
    tx.execute("INSERT INTO catalogue_info(singleton,pack_id,pack_version,asset_schema_version,stats_document) VALUES (1,?1,?2,?3,?4)",
            params![catalogue.info().id, catalogue.info().version, catalogue.snapshot().assets.schema_version, catalogue.stats_json()])?;
    Ok(())
}

impl CatalogueRepository for SqliteCatalogue {
    fn list(&self) -> AppResult<Vec<CatalogueEntry>> {
        let mut stmt = self
            .connection
            .prepare("SELECT id,kind,name FROM catalogue_content ORDER BY id")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        rows.map(|row| {
            let (id, kind, name) = row?;
            Ok(CatalogueEntry {
                id: ContentId(id),
                kind: parse_enum(kind)?,
                name,
            })
        })
        .collect()
    }
    fn get_content(&self, id: &ContentId) -> AppResult<Option<Content>> {
        let document: Option<String> = self
            .connection
            .query_row(
                "SELECT document FROM catalogue_content WHERE id=?1",
                [&id.0],
                |r| r.get(0),
            )
            .optional()?;
        document.map(|text| parse_content(&text)).transpose()
    }
    /// The snapshot carries the revision it was read at, from the same read transaction.
    fn snapshot(&self) -> AppResult<Option<CatalogueSnapshot>> {
        let tx = self.connection.unchecked_transaction()?;
        let pack = read_catalogue(&tx)?;
        tx.commit()?;
        Ok(pack.map(|p| p.snapshot().clone()))
    }
}
/// `None` when the revision table does not exist: a read-only view of a database that was never
/// migrated past 002 (planning never migrates).
fn read_revision(connection: &Connection) -> AppResult<Option<u64>> {
    let exists: bool = connection.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='catalogue_revision')", [], |r| r.get(0))?;
    if !exists {
        return Ok(None);
    }
    let revision: i64 = connection.query_row(
        "SELECT revision FROM catalogue_revision WHERE singleton=1",
        [],
        |r| r.get(0),
    )?;
    Ok(Some(u64::try_from(revision)?))
}
fn read_catalogue(connection: &Connection) -> AppResult<Option<ValidatedCatalogue>> {
    read_stored(connection)?
        .map(|stored| stored.validate())
        .transpose()
}
fn read_stored(connection: &Connection) -> AppResult<Option<StoredCatalogue>> {
    let metadata: Option<(String,String,String,String)> = connection.query_row("SELECT pack_id,pack_version,asset_schema_version,stats_document FROM catalogue_info WHERE singleton=1", [],
            |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional()?;
    let Some((id, version, schema_version, stats_json)) = metadata else {
        return Ok(None);
    };
    let documents = {
        let mut stmt =
            connection.prepare("SELECT document FROM catalogue_content ORDER BY position")?;
        stmt.query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    let assets = {
        let mut stmt = connection.prepare(
            "SELECT id,relative_path,media_type FROM catalogue_assets ORDER BY position",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        rows.map(|r| {
            let (id, path, media_type) = r?;
            Ok(AssetDefinition {
                id: id.try_into()?,
                relative_path: path.try_into()?,
                media_type,
            })
        })
        .collect::<AppResult<Vec<_>>>()?
    };
    let entity_assets = {
        let mut stmt = connection.prepare(
            "SELECT entity_id,role,asset_id FROM catalogue_entity_assets ORDER BY position",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        rows.map(|r| {
            let (entity_id, role, asset_id) = r?;
            Ok(EntityAssetRef {
                entity_id: EntityId(entity_id),
                role: parse_enum(role)?,
                asset_id: asset_id.try_into()?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?
    };
    Ok(Some(StoredCatalogue {
        info: PackInfo { id, version },
        revision: read_revision(connection)?.unwrap_or(0),
        documents,
        stats_json,
        assets: AssetManifest {
            schema_version,
            assets,
            entity_assets,
        },
        states: read_states(connection)?,
    }))
}
/// The definitions' local state (migration 004); empty for a database that predates it.
fn read_states(connection: &Connection) -> AppResult<BTreeMap<String, ContentState>> {
    let exists: bool = connection.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='catalogue_content_state')", [], |r| r.get(0))?;
    if !exists {
        return Ok(BTreeMap::new());
    }
    let mut stmt = connection.prepare(
        "SELECT content_id, archived, archived_at, modified_at FROM catalogue_content_state ORDER BY content_id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            ContentState {
                archived: r.get(1)?,
                archived_at: r.get(2)?,
                modified_at: r.get(3)?,
            },
        ))
    })?;
    Ok(rows.collect::<rusqlite::Result<BTreeMap<_, _>>>()?)
}

impl SqliteCatalogue {
    /// Planning never creates a database or runs migrations.
    pub fn open_readonly(path: &Path) -> AppResult<Self> {
        let connection =
            Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        Ok(Self { connection })
    }
    pub fn plan_package(
        &self,
        incoming: &ValidatedCatalogue,
    ) -> AppResult<application::catalogue_update::UpdateReport> {
        let current = self.snapshot()?;
        let baseline = read_baseline(&self.connection, &incoming.info().id)?;
        Ok(application::catalogue_update::plan_update(
            current.as_ref(),
            incoming,
            baseline.as_ref(),
        )?
        .1)
    }
    pub fn package_is_current(&self, incoming: &ValidatedCatalogue) -> AppResult<bool> {
        Ok(
            read_baseline(&self.connection, &incoming.info().id)?.as_ref()
                == Some(&serde_json::to_value(incoming.snapshot())?),
        )
    }
    /// Catalogue, conservative merge and upstream baseline commit together. User DB untouched.
    pub fn apply_package(
        &mut self,
        incoming: &ValidatedCatalogue,
    ) -> AppResult<application::catalogue_update::UpdateReport> {
        self.apply_package_checked(incoming, None, None)
    }
    /// Runtime package writes check the preview revision inside the same SQL transaction.
    /// A fallback is used only before a package has an installed upstream baseline (the seed).
    pub fn apply_package_checked(
        &mut self,
        incoming: &ValidatedCatalogue,
        expected_revision: Option<u64>,
        fallback: Option<&serde_json::Value>,
    ) -> AppResult<application::catalogue_update::UpdateReport> {
        self.apply_package_transaction(incoming, expected_revision, fallback, None)
    }
    pub fn package_received(&self, token: &str) -> AppResult<bool> {
        let exists: bool = self.connection.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='catalogue_package_receipts')", [], |r| r.get(0))?;
        if !exists {
            return Ok(false);
        }
        Ok(self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM catalogue_package_receipts WHERE token=?1)",
            [token],
            |r| r.get(0),
        )?)
    }
    pub fn apply_shared_package(
        &mut self,
        incoming: &ValidatedCatalogue,
        expected_revision: u64,
        fallback: Option<&serde_json::Value>,
        token: &str,
    ) -> AppResult<application::catalogue_update::UpdateReport> {
        self.apply_package_transaction(incoming, Some(expected_revision), fallback, Some(token))
    }
    fn apply_package_transaction(
        &mut self,
        incoming: &ValidatedCatalogue,
        expected_revision: Option<u64>,
        fallback: Option<&serde_json::Value>,
        receipt: Option<&str>,
    ) -> AppResult<application::catalogue_update::UpdateReport> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(expected) = expected_revision {
            let current = read_revision(&tx)?.ok_or("Catalogue revision unavailable")?;
            if expected != current {
                return Err(Box::new(RuntimeWriteError::Stale { expected, current }));
            }
        }
        let current = read_catalogue(&tx)?;
        if let Some(token) = receipt {
            let received: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM catalogue_package_receipts WHERE token=?1)",
                [token],
                |r| r.get(0),
            )?;
            if received {
                return Err(Box::new(RuntimeWriteError::Unchanged));
            }
        }
        let baseline = read_baseline(&tx, &incoming.info().id)?;
        let (merged, report) = application::catalogue_update::plan_update(
            current.as_ref().map(|p| p.snapshot()),
            incoming,
            baseline.as_ref().or(fallback),
        )?;
        write_catalogue(&tx, &merged, None)?;
        tx.execute("INSERT INTO catalogue_package_baselines(package_id,upstream_snapshot) VALUES (?1,?2) ON CONFLICT(package_id) DO UPDATE SET upstream_snapshot=excluded.upstream_snapshot", params![incoming.info().id, serde_json::to_string(incoming.snapshot())?])?;
        if let Some(token) = receipt {
            tx.execute("INSERT INTO catalogue_package_receipts(token,package_id,package_version) VALUES (?1,?2,?3)", params![token, incoming.info().id, incoming.info().version])?;
        }
        tx.commit()?;
        Ok(report)
    }
}
fn read_baseline(connection: &Connection, id: &str) -> AppResult<Option<serde_json::Value>> {
    let exists: bool = connection.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='catalogue_package_baselines')", [], |r| r.get(0))?;
    if !exists {
        return Ok(None);
    }
    let text: Option<String> = connection
        .query_row(
            "SELECT upstream_snapshot FROM catalogue_package_baselines WHERE package_id=?1",
            [id],
            |r| r.get(0),
        )
        .optional()?;
    text.map(|s| serde_json::from_str(&s).map_err(Into::into))
        .transpose()
}
