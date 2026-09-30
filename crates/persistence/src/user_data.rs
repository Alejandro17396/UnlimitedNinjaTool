//! SQLite adapter for user data (M5E). It owns its own database file, its own migrations and its own
//! connection: it can neither read nor write the reference catalogue, and the catalogue's import,
//! repair and backup can never reach it. No game rules and no catalogue data are stored.
use crate::migrate;
use application::{AppResult, user_data::*};
use domain::*;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::{collections::HashMap, path::Path, time::Duration};

const MIGRATIONS: &[&str] = &[include_str!("../migrations/user/001_saved_loadouts.sql")];

pub struct SqliteUserData {
    connection: Connection,
}
impl SqliteUserData {
    pub fn open(path: &Path) -> AppResult<Self> {
        Self::from_connection(Connection::open(path)?)
    }
    pub fn in_memory() -> AppResult<Self> {
        Self::from_connection(Connection::open_in_memory()?)
    }
    fn from_connection(mut connection: Connection) -> AppResult<Self> {
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        migrate(&mut connection, "user_migrations", "user data", MIGRATIONS)?;
        Ok(Self { connection })
    }
}

fn tables<L: SavedLoadoutKind>() -> (String, String) {
    (
        format!("saved_{}_loadouts", L::KIND),
        format!("saved_{}_loadout_slots", L::KIND),
    )
}
/// `(slot, set_id, piece_id, stage)` of each occupied slot. The slot names are the field names of
/// the loadout; the table's CHECK constraint rejects anything else.
fn selection_rows<L: SavedLoadoutKind>(loadout: &L) -> AppResult<Vec<[String; 4]>> {
    let value = serde_json::to_value(loadout)?;
    let object = value
        .as_object()
        .ok_or("A loadout serializes to an object")?;
    let mut rows = vec![];
    for (slot, selection) in object {
        if selection.is_null() {
            continue;
        }
        let field = |name: &str| -> AppResult<String> {
            Ok(selection[name]
                .as_str()
                .ok_or_else(|| format!("Selection of {slot} has no {name}"))?
                .to_owned())
        };
        rows.push([
            slot.clone(),
            field("set_id")?,
            field("piece_id")?,
            field("stage")?,
        ]);
    }
    Ok(rows)
}
fn to_loadout<L: SavedLoadoutKind>(
    slots: serde_json::Map<String, serde_json::Value>,
) -> AppResult<L> {
    Ok(serde_json::from_value(serde_json::Value::Object(slots))?)
}
fn insert_slots<L: SavedLoadoutKind>(tx: &Transaction, id: i64, loadout: &L) -> AppResult<()> {
    let (_, slots) = tables::<L>();
    for [slot, set_id, piece_id, stage] in selection_rows(loadout)? {
        tx.execute(
            &format!(
                "INSERT INTO {slots}(loadout_id, slot, set_id, piece_id, stage) VALUES (?1,?2,?3,?4,?5)"
            ),
            params![id, slot, set_id, piece_id, stage],
        )?;
    }
    Ok(())
}
fn read_one<L: SavedLoadoutKind>(
    connection: &Connection,
    id: SavedLoadoutId,
) -> AppResult<Option<SavedLoadout<L>>> {
    let (loadouts, slots) = tables::<L>();
    let head: Option<(String, String, String)> = connection
        .query_row(
            &format!("SELECT name, created_at, updated_at FROM {loadouts} WHERE id = ?1"),
            [id.0],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((name, created_at, updated_at)) = head else {
        return Ok(None);
    };
    let mut stmt = connection.prepare(&format!(
        "SELECT slot, set_id, piece_id, stage FROM {slots} WHERE loadout_id = ?1"
    ))?;
    let mut map = serde_json::Map::new();
    for row in stmt.query_map([id.0], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
        ))
    })? {
        let (slot, set_id, piece_id, stage) = row?;
        map.insert(
            slot,
            serde_json::json!({"set_id": set_id, "piece_id": piece_id, "stage": stage}),
        );
    }
    Ok(Some(SavedLoadout {
        id,
        name,
        created_at,
        updated_at,
        loadout: to_loadout(map)?,
    }))
}
fn required<L: SavedLoadoutKind>(
    connection: &Connection,
    id: SavedLoadoutId,
) -> AppResult<SavedLoadout<L>> {
    Ok(read_one(connection, id)?.ok_or(UserDataError::NotFound(id))?)
}

impl<L: SavedLoadoutKind> SavedLoadoutRepository<L> for SqliteUserData {
    fn create(&mut self, name: &str, loadout: &L, at: &str) -> AppResult<SavedLoadout<L>> {
        let name = normalize_name(name)?;
        ensure_not_empty(loadout)?;
        let (loadouts, _) = tables::<L>();
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            &format!("INSERT INTO {loadouts}(name, created_at, updated_at) VALUES (?1,?2,?2)"),
            params![name, at],
        )?;
        let id = tx.last_insert_rowid();
        insert_slots(&tx, id, loadout)?;
        let saved = required(&tx, SavedLoadoutId(id))?;
        tx.commit()?;
        Ok(saved)
    }
    fn list(&self) -> AppResult<Vec<SavedLoadout<L>>> {
        let (loadouts, slots) = tables::<L>();
        // One read transaction: heads and slots come from the same state.
        let tx = self.connection.unchecked_transaction()?;
        let mut by_id: HashMap<i64, serde_json::Map<String, serde_json::Value>> = HashMap::new();
        {
            let mut stmt = tx.prepare(&format!(
                "SELECT loadout_id, slot, set_id, piece_id, stage FROM {slots}"
            ))?;
            for row in stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })? {
                let (id, slot, set_id, piece_id, stage) = row?;
                by_id.entry(id).or_default().insert(
                    slot,
                    serde_json::json!({"set_id": set_id, "piece_id": piece_id, "stage": stage}),
                );
            }
        }
        let heads = {
            let mut stmt = tx.prepare(&format!(
                "SELECT id, name, created_at, updated_at FROM {loadouts} ORDER BY updated_at DESC, id DESC"
            ))?;
            stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
        };
        tx.commit()?;
        heads
            .into_iter()
            .map(|(id, name, created_at, updated_at)| {
                Ok(SavedLoadout {
                    id: SavedLoadoutId(id),
                    name,
                    created_at,
                    updated_at,
                    loadout: to_loadout(by_id.remove(&id).unwrap_or_default())?,
                })
            })
            .collect()
    }
    fn get(&self, id: SavedLoadoutId) -> AppResult<Option<SavedLoadout<L>>> {
        let tx = self.connection.unchecked_transaction()?;
        let saved = read_one(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn rename(&mut self, id: SavedLoadoutId, name: &str, at: &str) -> AppResult<SavedLoadout<L>> {
        let name = normalize_name(name)?;
        let (loadouts, _) = tables::<L>();
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            &format!("UPDATE {loadouts} SET name = ?1, updated_at = ?2 WHERE id = ?3"),
            params![name, at, id.0],
        )?;
        if changed == 0 {
            return Err(UserDataError::NotFound(id).into());
        }
        let saved = required(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn replace_selections(
        &mut self,
        id: SavedLoadoutId,
        loadout: &L,
        at: &str,
    ) -> AppResult<SavedLoadout<L>> {
        ensure_not_empty(loadout)?;
        let (loadouts, slots) = tables::<L>();
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            &format!("UPDATE {loadouts} SET updated_at = ?1 WHERE id = ?2"),
            params![at, id.0],
        )?;
        if changed == 0 {
            return Err(UserDataError::NotFound(id).into());
        }
        tx.execute(
            &format!("DELETE FROM {slots} WHERE loadout_id = ?1"),
            [id.0],
        )?;
        insert_slots(&tx, id.0, loadout)?;
        let saved = required(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn duplicate(
        &mut self,
        id: SavedLoadoutId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedLoadout<L>> {
        let name = normalize_name(name)?;
        let (loadouts, _) = tables::<L>();
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let source: SavedLoadout<L> = required(&tx, id)?;
        tx.execute(
            &format!("INSERT INTO {loadouts}(name, created_at, updated_at) VALUES (?1,?2,?2)"),
            params![name, at],
        )?;
        let copy = tx.last_insert_rowid();
        insert_slots(&tx, copy, &source.loadout)?;
        let saved = required(&tx, SavedLoadoutId(copy))?;
        tx.commit()?;
        Ok(saved)
    }
    fn delete(&mut self, id: SavedLoadoutId) -> AppResult<()> {
        let (loadouts, slots) = tables::<L>();
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            &format!("DELETE FROM {slots} WHERE loadout_id = ?1"),
            [id.0],
        )?;
        let changed = tx.execute(&format!("DELETE FROM {loadouts} WHERE id = ?1"), [id.0])?;
        if changed == 0 {
            return Err(UserDataError::NotFound(id).into());
        }
        tx.commit()?;
        Ok(())
    }
}
