//! SQLite adapter. No game rules and no media bytes.
use application::catalogue::*;
use application::{AppResult, parse_content};
// The catalogue adapter never touches user data: see `user_data` for the separate database.
use domain::*;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Serialize, de::DeserializeOwned};
use std::{path::Path, time::Duration};

pub mod package;
pub mod user_data;
pub use user_data::SqliteUserData;

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_catalogue.sql"),
    include_str!("../migrations/002_package_baselines.sql"),
];

pub struct SqliteCatalogue {
    connection: Connection,
}
impl SqliteCatalogue {
    /// Consistent SQLite backup, including committed WAL pages; media remains external.
    pub fn backup_to(&self, path: &Path) -> AppResult<()> {
        self.connection.backup(rusqlite::MAIN_DB, path, None)?;
        Ok(())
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
        write_catalogue(&tx, catalogue)?;
        tx.commit()?;
        Ok(())
    }
}
fn write_catalogue(
    tx: &rusqlite::Transaction<'_>,
    catalogue: &ValidatedCatalogue,
) -> AppResult<()> {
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
    fn snapshot(&self) -> AppResult<Option<CatalogueSnapshot>> {
        let tx = self.connection.unchecked_transaction()?;
        let pack = read_catalogue(&tx)?;
        tx.commit()?;
        Ok(pack.map(|p| p.snapshot().clone()))
    }
}
fn read_catalogue(connection: &Connection) -> AppResult<Option<ValidatedCatalogue>> {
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
    let pack = ValidatedCatalogue::new(
        PackInfo { id, version },
        documents,
        stats_json,
        AssetManifest {
            schema_version,
            assets,
            entity_assets,
        },
    )?;
    Ok(Some(pack))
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
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = read_catalogue(&tx)?;
        let baseline = read_baseline(&tx, &incoming.info().id)?;
        let (merged, report) = application::catalogue_update::plan_update(
            current.as_ref().map(|p| p.snapshot()),
            incoming,
            baseline.as_ref(),
        )?;
        write_catalogue(&tx, &merged)?;
        tx.execute("INSERT INTO catalogue_package_baselines(package_id,upstream_snapshot) VALUES (?1,?2) ON CONFLICT(package_id) DO UPDATE SET upstream_snapshot=excluded.upstream_snapshot", params![incoming.info().id, serde_json::to_string(incoming.snapshot())?])?;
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
