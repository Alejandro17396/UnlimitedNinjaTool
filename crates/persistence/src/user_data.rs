//! SQLite adapter for user data (M5E). It owns its own database file, its own migrations and its own
//! connection: it can neither read nor write the reference catalogue, and the catalogue's import,
//! repair and backup can never reach it. No game rules and no catalogue data are stored.
use crate::migrate;
use application::{AppResult, user_data::*};
use domain::*;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::{collections::HashMap, path::Path, time::Duration};

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/user/001_saved_loadouts.sql"),
    include_str!("../migrations/user/002_saved_ninja_builds.sql"),
    include_str!("../migrations/user/003_saved_formations.sql"),
    include_str!("../migrations/user/004_formation_member_counter.sql"),
    include_str!("../migrations/user/005_collections.sql"),
    include_str!("../migrations/user/006_formation_opponent.sql"),
    include_str!("../migrations/user/007_pvp_readings.sql"),
    include_str!("../migrations/user/008_formation_main.sql"),
    include_str!("../migrations/user/009_formation_chakra_levels.sql"),
];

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

// ---- Saved Ninja Builds (M6.1): one head row plus the two loadouts' selections, all by value.
const BUILD_EQUIPMENT_SLOTS: &str = "saved_ninja_build_equipment_slots";
const BUILD_ACCESSORY_SLOTS: &str = "saved_ninja_build_accessory_slots";

fn insert_build_slots<L: SavedLoadoutKind>(
    tx: &Transaction,
    table: &str,
    id: i64,
    loadout: &L,
) -> AppResult<()> {
    for [slot, set_id, piece_id, stage] in selection_rows(loadout)? {
        tx.execute(
            &format!(
                "INSERT INTO {table}(build_id, slot, set_id, piece_id, stage) VALUES (?1,?2,?3,?4,?5)"
            ),
            params![id, slot, set_id, piece_id, stage],
        )?;
    }
    Ok(())
}
fn insert_build_parts(tx: &Transaction, id: i64, build: &ManualNinjaBuild) -> AppResult<()> {
    insert_build_slots(tx, BUILD_EQUIPMENT_SLOTS, id, &build.equipment)?;
    insert_build_slots(tx, BUILD_ACCESSORY_SLOTS, id, &build.accessories)
}
fn build_slots(
    connection: &Connection,
    table: &str,
    id: i64,
) -> AppResult<serde_json::Map<String, serde_json::Value>> {
    let mut stmt = connection.prepare(&format!(
        "SELECT slot, set_id, piece_id, stage FROM {table} WHERE build_id = ?1"
    ))?;
    let mut map = serde_json::Map::new();
    for row in stmt.query_map([id], |r| {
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
    Ok(map)
}
fn read_build(
    connection: &Connection,
    id: SavedNinjaBuildId,
) -> AppResult<Option<SavedNinjaBuild>> {
    let head: Option<(
        String,
        String,
        String,
        String,
        String,
        String,
        Option<String>,
    )> = connection
        .query_row(
            "SELECT name, created_at, updated_at, character_id, nature, awakening_stage, pvp_json
             FROM saved_ninja_builds WHERE id = ?1",
            [id.0],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            },
        )
        .optional()?;
    let Some((name, created_at, updated_at, character_id, nature, awakening_stage, pvp)) = head
    else {
        return Ok(None);
    };
    let build = serde_json::from_value(serde_json::json!({
        "profile": {
            "character_id": character_id,
            "nature": nature,
            "awakening_stage": awakening_stage,
        },
        "pvp": pvp.map(|v| serde_json::from_str::<PvpStats>(&v)).transpose()?,
        "equipment": build_slots(connection, BUILD_EQUIPMENT_SLOTS, id.0)?,
        "accessories": build_slots(connection, BUILD_ACCESSORY_SLOTS, id.0)?,
    }))?;
    Ok(Some(SavedNinjaBuild {
        id,
        name,
        created_at,
        updated_at,
        build,
    }))
}
fn required_build(connection: &Connection, id: SavedNinjaBuildId) -> AppResult<SavedNinjaBuild> {
    Ok(read_build(connection, id)?.ok_or(UserDataError::BuildNotFound(id))?)
}
fn nature_text(nature: &Nature) -> AppResult<String> {
    crate::enum_text(nature)
}
fn insert_build_head(
    tx: &Transaction,
    name: &str,
    build: &ManualNinjaBuild,
    at: &str,
) -> AppResult<i64> {
    tx.execute(
        "INSERT INTO saved_ninja_builds(name, created_at, updated_at, character_id, nature, awakening_stage, pvp_json)
         VALUES (?1,?2,?2,?3,?4,?5,?6)",
        params![
            name,
            at,
            build.profile.character_id.0,
            nature_text(&build.profile.nature)?,
            build.profile.awakening_stage.0,
            build.pvp.as_ref().map(serde_json::to_string).transpose()?
        ],
    )?;
    Ok(tx.last_insert_rowid())
}

impl SavedNinjaBuildRepository for SqliteUserData {
    fn create_build(
        &mut self,
        name: &str,
        build: &ManualNinjaBuild,
        at: &str,
    ) -> AppResult<SavedNinjaBuild> {
        let name = normalize_name(name)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let id = insert_build_head(&tx, &name, build, at)?;
        insert_build_parts(&tx, id, build)?;
        let saved = required_build(&tx, SavedNinjaBuildId(id))?;
        tx.commit()?;
        Ok(saved)
    }
    fn list_builds(&self) -> AppResult<Vec<SavedNinjaBuild>> {
        // One read transaction: every build comes from the same state.
        let tx = self.connection.unchecked_transaction()?;
        let ids = {
            let mut stmt =
                tx.prepare("SELECT id FROM saved_ninja_builds ORDER BY updated_at DESC, id DESC")?;
            stmt.query_map([], |r| r.get::<_, i64>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        let builds = ids
            .into_iter()
            .map(|id| required_build(&tx, SavedNinjaBuildId(id)))
            .collect::<AppResult<Vec<_>>>()?;
        tx.commit()?;
        Ok(builds)
    }
    fn get_build(&self, id: SavedNinjaBuildId) -> AppResult<Option<SavedNinjaBuild>> {
        let tx = self.connection.unchecked_transaction()?;
        let saved = read_build(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn rename_build(
        &mut self,
        id: SavedNinjaBuildId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedNinjaBuild> {
        let name = normalize_name(name)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            "UPDATE saved_ninja_builds SET name = ?1, updated_at = ?2 WHERE id = ?3",
            params![name, at, id.0],
        )?;
        if changed == 0 {
            return Err(UserDataError::BuildNotFound(id).into());
        }
        let saved = required_build(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn replace_build(
        &mut self,
        id: SavedNinjaBuildId,
        build: &ManualNinjaBuild,
        at: &str,
    ) -> AppResult<SavedNinjaBuild> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            "UPDATE saved_ninja_builds
             SET updated_at = ?1, character_id = ?2, nature = ?3, awakening_stage = ?4, pvp_json = ?6
             WHERE id = ?5",
            params![
                at,
                build.profile.character_id.0,
                nature_text(&build.profile.nature)?,
                build.profile.awakening_stage.0,
                id.0,
                build.pvp.as_ref().map(serde_json::to_string).transpose()?
            ],
        )?;
        if changed == 0 {
            return Err(UserDataError::BuildNotFound(id).into());
        }
        for table in [BUILD_EQUIPMENT_SLOTS, BUILD_ACCESSORY_SLOTS] {
            tx.execute(&format!("DELETE FROM {table} WHERE build_id = ?1"), [id.0])?;
        }
        insert_build_parts(&tx, id.0, build)?;
        let saved = required_build(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn duplicate_build(
        &mut self,
        id: SavedNinjaBuildId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedNinjaBuild> {
        let name = normalize_name(name)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let source = required_build(&tx, id)?;
        let copy = insert_build_head(&tx, &name, &source.build, at)?;
        insert_build_parts(&tx, copy, &source.build)?;
        let saved = required_build(&tx, SavedNinjaBuildId(copy))?;
        tx.commit()?;
        Ok(saved)
    }
    fn delete_build(&mut self, id: SavedNinjaBuildId) -> AppResult<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for table in [BUILD_EQUIPMENT_SLOTS, BUILD_ACCESSORY_SLOTS] {
            tx.execute(&format!("DELETE FROM {table} WHERE build_id = ?1"), [id.0])?;
        }
        let changed = tx.execute("DELETE FROM saved_ninja_builds WHERE id = ?1", [id.0])?;
        if changed == 0 {
            return Err(UserDataError::BuildNotFound(id).into());
        }
        tx.commit()?;
        Ok(())
    }
}

// ---- Saved Formations (M11): a head row, one row per member and the selections of both of each
// member's loadouts, all by value and written in one transaction.
const FORMATION_EQUIPMENT_SLOTS: &str = "saved_formation_equipment_slots";
const FORMATION_ACCESSORY_SLOTS: &str = "saved_formation_accessory_slots";

fn insert_member_slots<L: SavedLoadoutKind>(
    tx: &Transaction,
    table: &str,
    formation_id: i64,
    member_id: u64,
    loadout: &L,
) -> AppResult<()> {
    for [slot, set_id, piece_id, stage] in selection_rows(loadout)? {
        tx.execute(
            &format!(
                "INSERT INTO {table}(formation_id, member_id, slot, set_id, piece_id, stage)
                 VALUES (?1,?2,?3,?4,?5,?6)"
            ),
            params![
                formation_id,
                member_id as i64,
                slot,
                set_id,
                piece_id,
                stage
            ],
        )?;
    }
    Ok(())
}
fn insert_formation_members(
    tx: &Transaction,
    id: i64,
    formation: &ManualFormation,
) -> AppResult<()> {
    tx.execute(
        "UPDATE saved_formations SET main_json=?1, chakra_levels_json=?2 WHERE id=?3",
        params![serde_json::to_string(&formation.main)?, serde_json::to_string(&formation.chakra_levels)?, id],
    )?;
    for (position, member) in formation.members_in_order() {
        let profile = &member.build.profile;
        tx.execute(
            "INSERT INTO saved_formation_members
                 (formation_id, member_id, display_slot, character_id, nature, awakening_stage, opponent_json, pvp_json)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                id,
                member.member_id.0 as i64,
                position as i64,
                profile.character_id.0,
                nature_text(&profile.nature)?,
                profile.awakening_stage.0,
                profile.opponent.map(|o| serde_json::to_string(&o)).transpose()?,
                member.build.pvp.as_ref().map(serde_json::to_string).transpose()?
            ],
        )?;
        insert_member_slots(
            tx,
            FORMATION_EQUIPMENT_SLOTS,
            id,
            member.member_id.0,
            &member.build.equipment,
        )?;
        insert_member_slots(
            tx,
            FORMATION_ACCESSORY_SLOTS,
            id,
            member.member_id.0,
            &member.build.accessories,
        )?;
    }
    Ok(())
}
fn member_slots(
    connection: &Connection,
    table: &str,
    formation_id: i64,
    member_id: i64,
) -> AppResult<serde_json::Map<String, serde_json::Value>> {
    let mut stmt = connection.prepare(&format!(
        "SELECT slot, set_id, piece_id, stage FROM {table}
         WHERE formation_id = ?1 AND member_id = ?2"
    ))?;
    let mut map = serde_json::Map::new();
    for row in stmt.query_map([formation_id, member_id], |r| {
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
    Ok(map)
}
fn read_formation(
    connection: &Connection,
    id: SavedFormationId,
) -> AppResult<Option<SavedFormation>> {
    let head: Option<(String, String, String, i64)> = connection
        .query_row(
            "SELECT name, created_at, updated_at, next_member_id FROM saved_formations WHERE id = ?1",
            [id.0],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((name, created_at, updated_at, next_member_id)) = head else {
        return Ok(None);
    };
    let rows = {
        let mut stmt = connection.prepare(
            "SELECT member_id, display_slot, character_id, nature, awakening_stage, opponent_json, pvp_json
             FROM saved_formation_members WHERE formation_id = ?1 ORDER BY display_slot",
        )?;
        stmt.query_map([id.0], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?
    };
    let mut formation = ManualFormation::default();
    let (main, levels): (Option<String>, String) = connection.query_row(
        "SELECT main_json, chakra_levels_json FROM saved_formations WHERE id=?1",
        [id.0],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    formation.chakra_levels = serde_json::from_str(&levels)?;
    if let Some(main) = main {
        formation.main = serde_json::from_str(&main)?;
    }
    for (member_id, slot, character_id, nature, awakening_stage, opponent, pvp) in rows {
        let build: ManualNinjaBuild = serde_json::from_value(serde_json::json!({
            "profile": {
                "character_id": character_id,
                "nature": nature,
                "awakening_stage": awakening_stage,
                "opponent": opponent.map(|o| serde_json::from_str::<OpponentScope>(&o)).transpose()?,
            },
            "pvp": pvp.map(|v| serde_json::from_str::<PvpStats>(&v)).transpose()?,
            "equipment": member_slots(connection, FORMATION_EQUIPMENT_SLOTS, id.0, member_id)?,
            "accessories": member_slots(connection, FORMATION_ACCESSORY_SLOTS, id.0, member_id)?,
        }))?;
        let position = usize::try_from(slot).map_err(|_| "A member has a negative position")?;
        formation.members[position] = Some(FormationMember {
            member_id: FormationMemberId(member_id as u64),
            build,
        });
    }
    // The stored counter keeps every identity ever issued retired; for a row written before it
    // existed it can only be placed above every identity present.
    formation.next_member_id = u64::try_from(next_member_id).unwrap_or(1);
    Ok(Some(SavedFormation {
        id,
        name,
        created_at,
        updated_at,
        formation: formation.with_counter_after_members(),
    }))
}
fn required_formation(connection: &Connection, id: SavedFormationId) -> AppResult<SavedFormation> {
    Ok(read_formation(connection, id)?.ok_or(UserDataError::FormationNotFound(id))?)
}
fn delete_formation_members(tx: &Transaction, id: i64) -> AppResult<()> {
    for table in [
        FORMATION_EQUIPMENT_SLOTS,
        FORMATION_ACCESSORY_SLOTS,
        "saved_formation_members",
    ] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE formation_id = ?1"),
            [id],
        )?;
    }
    Ok(())
}

impl SavedFormationRepository for SqliteUserData {
    fn create_formation(
        &mut self,
        name: &str,
        formation: &ManualFormation,
        at: &str,
    ) -> AppResult<SavedFormation> {
        let name = normalize_name(name)?;
        ensure_storable(formation)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO saved_formations(name, created_at, updated_at, next_member_id)
             VALUES (?1,?2,?2,?3)",
            params![name, at, formation.next_member_id as i64],
        )?;
        let id = tx.last_insert_rowid();
        insert_formation_members(&tx, id, formation)?;
        let saved = required_formation(&tx, SavedFormationId(id))?;
        tx.commit()?;
        Ok(saved)
    }
    fn list_formations(&self) -> AppResult<Vec<SavedFormation>> {
        // One read transaction: every Formation comes from the same state.
        let tx = self.connection.unchecked_transaction()?;
        let ids = {
            let mut stmt =
                tx.prepare("SELECT id FROM saved_formations ORDER BY updated_at DESC, id DESC")?;
            stmt.query_map([], |r| r.get::<_, i64>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        let formations = ids
            .into_iter()
            .map(|id| required_formation(&tx, SavedFormationId(id)))
            .collect::<AppResult<Vec<_>>>()?;
        tx.commit()?;
        Ok(formations)
    }
    fn get_formation(&self, id: SavedFormationId) -> AppResult<Option<SavedFormation>> {
        let tx = self.connection.unchecked_transaction()?;
        let saved = read_formation(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn rename_formation(
        &mut self,
        id: SavedFormationId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedFormation> {
        let name = normalize_name(name)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            "UPDATE saved_formations SET name = ?1, updated_at = ?2 WHERE id = ?3",
            params![name, at, id.0],
        )?;
        if changed == 0 {
            return Err(UserDataError::FormationNotFound(id).into());
        }
        let saved = required_formation(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn replace_formation(
        &mut self,
        id: SavedFormationId,
        formation: &ManualFormation,
        at: &str,
    ) -> AppResult<SavedFormation> {
        ensure_storable(formation)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            "UPDATE saved_formations
             SET updated_at = ?1, next_member_id = max(next_member_id, ?3) WHERE id = ?2",
            params![at, id.0, formation.next_member_id as i64],
        )?;
        if changed == 0 {
            return Err(UserDataError::FormationNotFound(id).into());
        }
        delete_formation_members(&tx, id.0)?;
        insert_formation_members(&tx, id.0, formation)?;
        let saved = required_formation(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn duplicate_formation(
        &mut self,
        id: SavedFormationId,
        name: &str,
        at: &str,
    ) -> AppResult<SavedFormation> {
        let name = normalize_name(name)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let source = required_formation(&tx, id)?;
        tx.execute(
            "INSERT INTO saved_formations(name, created_at, updated_at, next_member_id)
             VALUES (?1,?2,?2,?3)",
            params![name, at, source.formation.next_member_id as i64],
        )?;
        let copy = tx.last_insert_rowid();
        insert_formation_members(&tx, copy, &source.formation)?;
        let saved = required_formation(&tx, SavedFormationId(copy))?;
        tx.commit()?;
        Ok(saved)
    }
    fn delete_formation(&mut self, id: SavedFormationId) -> AppResult<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        delete_formation_members(&tx, id.0)?;
        let changed = tx.execute("DELETE FROM saved_formations WHERE id = ?1", [id.0])?;
        if changed == 0 {
            return Err(UserDataError::FormationNotFound(id).into());
        }
        tx.commit()?;
        Ok(())
    }
}

// ---- Collections / Generation Pools: a head row and one row per member. A member keeps only the
// identity of its Ninja or set and its stage policy; nothing of the catalogue is stored.
fn policy_columns(member: &CollectionMember) -> (&'static str, Option<String>) {
    match &member.stage_policy {
        None => ("NONE", None),
        Some(StagePolicy::AllRegisteredStages) => ("ALL_REGISTERED_STAGES", None),
        Some(StagePolicy::ExactStage { stage }) => ("EXACT_STAGE", Some(stage.0.clone())),
    }
}
fn member_from_columns(
    content_id: String,
    policy: &str,
    stage: Option<String>,
) -> AppResult<CollectionMember> {
    let stage_policy = match (policy, stage) {
        ("NONE", None) => None,
        ("ALL_REGISTERED_STAGES", None) => Some(StagePolicy::AllRegisteredStages),
        ("EXACT_STAGE", Some(stage)) => Some(StagePolicy::ExactStage {
            stage: Stage(stage),
        }),
        _ => return Err("A stored Collection member has an inconsistent stage policy".into()),
    };
    Ok(CollectionMember {
        content_id: ContentId(content_id),
        stage_policy,
    })
}
fn read_collection(connection: &Connection, id: CollectionId) -> AppResult<Option<Collection>> {
    let head: Option<(String, String, String, String)> = connection
        .query_row(
            "SELECT domain, name, created_at, updated_at FROM collections WHERE id = ?1",
            [id.0],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((domain, name, created_at, updated_at)) = head else {
        return Ok(None);
    };
    let domain =
        CollectionDomain::from_code(&domain).ok_or("A stored Collection has an unknown domain")?;
    let mut stmt = connection.prepare(
        "SELECT content_id, stage_policy, stage FROM collection_members
         WHERE collection_id = ?1 ORDER BY position",
    )?;
    let rows = stmt
        .query_map([id.0], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let members = rows
        .into_iter()
        .map(|(content, policy, stage)| member_from_columns(content, &policy, stage))
        .collect::<AppResult<Vec<_>>>()?;
    Ok(Some(Collection {
        id,
        domain,
        name,
        created_at,
        updated_at,
        members,
    }))
}
fn required_collection(connection: &Connection, id: CollectionId) -> AppResult<Collection> {
    Ok(read_collection(connection, id)?.ok_or(UserDataError::CollectionNotFound(id))?)
}
/// Another Collection of the same domain with the same name key (ignoring `except`).
fn name_taken(
    connection: &Connection,
    domain: CollectionDomain,
    key: &str,
    except: Option<CollectionId>,
) -> AppResult<bool> {
    Ok(connection
        .query_row(
            "SELECT 1 FROM collections WHERE domain = ?1 AND name_key = ?2 AND id != ?3",
            params![domain.code(), key, except.map_or(-1, |id| id.0)],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

impl CollectionRepository for SqliteUserData {
    fn create_collection(
        &mut self,
        domain: CollectionDomain,
        name: &str,
        at: &str,
    ) -> AppResult<Collection> {
        let name = normalize_name(name)?;
        let key = collection_name_key(&name);
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if name_taken(&tx, domain, &key, None)? {
            return Err(UserDataError::DuplicateCollectionName(name).into());
        }
        tx.execute(
            "INSERT INTO collections(domain, name, name_key, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?4)",
            params![domain.code(), name, key, at],
        )?;
        let saved = required_collection(&tx, CollectionId(tx.last_insert_rowid()))?;
        tx.commit()?;
        Ok(saved)
    }
    fn list_collections(&self, domain: Option<CollectionDomain>) -> AppResult<Vec<Collection>> {
        // One read transaction: every Collection comes from the same state.
        let tx = self.connection.unchecked_transaction()?;
        let ids = {
            let mut stmt = tx.prepare(
                "SELECT id FROM collections WHERE (?1 IS NULL OR domain = ?1)
                 ORDER BY updated_at DESC, id DESC",
            )?;
            stmt.query_map([domain.map(|d| d.code())], |r| r.get::<_, i64>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        let all = ids
            .into_iter()
            .map(|id| required_collection(&tx, CollectionId(id)))
            .collect::<AppResult<Vec<_>>>()?;
        tx.commit()?;
        Ok(all)
    }
    fn get_collection(&self, id: CollectionId) -> AppResult<Option<Collection>> {
        read_collection(&self.connection, id)
    }
    fn rename_collection(
        &mut self,
        id: CollectionId,
        name: &str,
        at: &str,
    ) -> AppResult<Collection> {
        let name = normalize_name(name)?;
        let key = collection_name_key(&name);
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = required_collection(&tx, id)?;
        if name_taken(&tx, current.domain, &key, Some(id))? {
            return Err(UserDataError::DuplicateCollectionName(name).into());
        }
        tx.execute(
            "UPDATE collections SET name = ?2, name_key = ?3, updated_at = ?4 WHERE id = ?1",
            params![id.0, name, key, at],
        )?;
        let saved = required_collection(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn delete_collection(&mut self, id: CollectionId) -> AppResult<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        // The members go with it (ON DELETE CASCADE); nothing else refers to a Collection.
        if tx.execute("DELETE FROM collections WHERE id = ?1", [id.0])? == 0 {
            return Err(UserDataError::CollectionNotFound(id).into());
        }
        tx.commit()?;
        Ok(())
    }
    fn put_member(
        &mut self,
        id: CollectionId,
        member: &CollectionMember,
        at: &str,
    ) -> AppResult<Collection> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = required_collection(&tx, id)?;
        ensure_member_shape(current.domain, member)?;
        let (policy, stage) = policy_columns(member);
        match current
            .members
            .iter()
            .find(|m| m.content_id == member.content_id)
        {
            // Writing exactly what is stored changes nothing.
            Some(existing) if existing == member => return Ok(current),
            Some(_) => {
                tx.execute(
                    "UPDATE collection_members SET stage_policy = ?3, stage = ?4
                     WHERE collection_id = ?1 AND content_id = ?2",
                    params![id.0, member.content_id.0, policy, stage],
                )?;
            }
            None => {
                tx.execute(
                    "INSERT INTO collection_members(collection_id, content_id, stage_policy, stage, position)
                     VALUES (?1, ?2, ?3, ?4,
                             (SELECT COALESCE(MAX(position) + 1, 0) FROM collection_members
                              WHERE collection_id = ?1))",
                    params![id.0, member.content_id.0, policy, stage],
                )?;
            }
        }
        tx.execute(
            "UPDATE collections SET updated_at = ?2 WHERE id = ?1",
            params![id.0, at],
        )?;
        let saved = required_collection(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
    fn remove_member(
        &mut self,
        id: CollectionId,
        content_id: &ContentId,
        at: &str,
    ) -> AppResult<Collection> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        required_collection(&tx, id)?;
        let removed = tx.execute(
            "DELETE FROM collection_members WHERE collection_id = ?1 AND content_id = ?2",
            params![id.0, content_id.0],
        )?;
        if removed == 0 {
            return Err(UserDataError::CollectionMemberNotFound(id, content_id.clone()).into());
        }
        tx.execute(
            "UPDATE collections SET updated_at = ?2 WHERE id = ?1",
            params![id.0, at],
        )?;
        let saved = required_collection(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    }
}
