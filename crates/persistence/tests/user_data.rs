//! M5E: the SQLite adapter of user data. Temporary databases only; the user's real files are
//! never opened.
use application::{AppResult, user_data::*};
use domain::*;
use persistence::SqliteUserData;
use rusqlite::Connection;
use serde_json::json;

const T0: &str = "2026-09-30T10:00:00Z";
const T1: &str = "2026-09-30T11:00:00Z";
const T2: &str = "2026-09-30T12:00:00Z";

fn equipment(entries: &[(&str, &str, &str)]) -> ManualEquipmentLoadout {
    let mut v = json!({});
    for (slot, set, stage) in entries {
        v[slot] = json!({"set_id": format!("equipment_set:{set}"),
            "piece_id": format!("equipment_piece:{set}_{slot}"), "stage": stage});
    }
    serde_json::from_value(v).unwrap()
}
fn accessory(entries: &[(&str, &str, &str)]) -> ManualAccessoryLoadout {
    let mut v = json!({});
    for (slot, set, stage) in entries {
        v[slot] = json!({"set_id": format!("accessory_set:{set}"),
            "piece_id": format!("accessory_piece:{set}_{slot}"), "stage": stage});
    }
    serde_json::from_value(v).unwrap()
}
fn six() -> ManualEquipmentLoadout {
    equipment(&[
        ("weapon", "izanami", "R2"),
        ("armor", "izanami", "R1"),
        ("headband", "iron_will", "BASE"),
        ("cloak", "yin_yang", "BASE"),
        ("boots", "iron_will", "R2"),
        ("belt", "izanami", "BASE"),
    ])
}
fn eight() -> ManualAccessoryLoadout {
    accessory(&[
        ("headband", "izanami", "R1"),
        ("necklace", "izanami", "BASE"),
        ("pendant", "senju", "UNSPECIFIED"),
        ("amulet", "guren", "BASE"),
        ("bangle", "radiance", "BASE"),
        ("bracelet", "izanami", "R1"),
        ("gloves", "senju", "UNSPECIFIED"),
        ("ring", "guren", "BASE"),
    ])
}
fn create_equipment(
    db: &mut SqliteUserData,
    name: &str,
    l: &ManualEquipmentLoadout,
    at: &str,
) -> SavedEquipmentLoadout {
    SavedLoadoutRepository::<ManualEquipmentLoadout>::create(db, name, l, at).unwrap()
}
fn create_accessory(
    db: &mut SqliteUserData,
    name: &str,
    l: &ManualAccessoryLoadout,
    at: &str,
) -> SavedAccessoryLoadout {
    SavedLoadoutRepository::<ManualAccessoryLoadout>::create(db, name, l, at).unwrap()
}
fn equipment_list(db: &SqliteUserData) -> Vec<SavedEquipmentLoadout> {
    SavedLoadoutRepository::<ManualEquipmentLoadout>::list(db).unwrap()
}
fn accessory_list(db: &SqliteUserData) -> Vec<SavedAccessoryLoadout> {
    SavedLoadoutRepository::<ManualAccessoryLoadout>::list(db).unwrap()
}
fn count(connection: &Connection, table: &str) -> i64 {
    connection
        .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}
fn error_of<T: std::fmt::Debug>(result: AppResult<T>) -> UserDataError {
    result
        .unwrap_err()
        .downcast_ref::<UserDataError>()
        .expect("a user data error")
        .clone()
}
fn tables(connection: &Connection) -> Vec<String> {
    let mut stmt = connection
        .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .unwrap();
    stmt.query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn loadouts_survive_reopening_the_repository() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let (e, a) = {
        let mut db = SqliteUserData::open(&path)?;
        (
            create_equipment(&mut db, "Six", &six(), T0),
            create_accessory(&mut db, "Eight", &eight(), T1),
        )
    };
    for _ in 0..2 {
        let db = SqliteUserData::open(&path)?;
        assert_eq!(equipment_list(&db), std::slice::from_ref(&e));
        assert_eq!(accessory_list(&db), std::slice::from_ref(&a));
        let again = SavedLoadoutRepository::<ManualEquipmentLoadout>::get(&db, e.id)?.unwrap();
        assert_eq!(again, e);
        assert_eq!(
            (again.created_at.as_str(), again.updated_at.as_str()),
            (T0, T0)
        );
    }
    Ok(())
}
#[test]
fn six_and_eight_slots_round_trip_exactly_including_stages_and_unspecified() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let e = create_equipment(&mut db, "Six", &six(), T0);
    let a = create_accessory(&mut db, "Eight", &eight(), T0);
    assert_eq!(
        serde_json::to_value(&e.loadout)?,
        serde_json::to_value(six())?
    );
    assert_eq!(
        serde_json::to_value(&a.loadout)?,
        serde_json::to_value(eight())?
    );
    assert_eq!(a.loadout.pendant.unwrap().stage.0, "UNSPECIFIED");
    // A partial loadout keeps its empty slots empty (no row, no default).
    let partial = create_equipment(
        &mut db,
        "Two",
        &equipment(&[("armor", "izanami", "R1"), ("belt", "izanami", "R1")]),
        T0,
    );
    assert_eq!(partial.loadout.occupied(), 2);
    assert!(partial.loadout.weapon.is_none());
    Ok(())
}
#[test]
fn several_loadouts_per_kind_and_kinds_never_collide() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let e1 = create_equipment(&mut db, "Same", &six(), T0);
    let e2 = create_equipment(
        &mut db,
        "Same",
        &equipment(&[("armor", "izanami", "R1")]),
        T1,
    );
    let e3 = create_equipment(&mut db, "Third", &six(), T2);
    let a1 = create_accessory(&mut db, "Same", &eight(), T0);
    let a2 = create_accessory(
        &mut db,
        "Other",
        &accessory(&[("ring", "guren", "BASE")]),
        T1,
    );
    assert_eq!(
        equipment_list(&db).iter().map(|s| s.id).collect::<Vec<_>>(),
        [e3.id, e2.id, e1.id]
    );
    assert_eq!(
        accessory_list(&db).iter().map(|s| s.id).collect::<Vec<_>>(),
        [a2.id, a1.id]
    );
    assert_eq!(e1.id, a1.id, "each kind numbers its own loadouts");
    // Deleting in one kind never reaches the other, even with the same numeric id.
    SavedLoadoutRepository::<ManualEquipmentLoadout>::delete(&mut db, e1.id)?;
    assert_eq!(accessory_list(&db).len(), 2);
    assert!(SavedLoadoutRepository::<ManualAccessoryLoadout>::get(&db, a1.id)?.is_some());
    assert!(SavedLoadoutRepository::<ManualEquipmentLoadout>::get(&db, e1.id)?.is_none());
    Ok(())
}
#[test]
fn timestamp_and_identity_rules() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let saved = create_equipment(&mut db, "Jigen Speed Test", &six(), T0);
    let renamed = SavedLoadoutRepository::<ManualEquipmentLoadout>::rename(
        &mut db,
        saved.id,
        "  Speed  ",
        T1,
    )?;
    assert_eq!((renamed.id, renamed.name.as_str()), (saved.id, "Speed"));
    assert_eq!(
        (renamed.created_at.as_str(), renamed.updated_at.as_str()),
        (T0, T1)
    );
    assert_eq!(renamed.loadout, saved.loadout);
    let replacement = equipment(&[("weapon", "iron_will", "BASE")]);
    let updated = SavedLoadoutRepository::<ManualEquipmentLoadout>::replace_selections(
        &mut db,
        saved.id,
        &replacement,
        T2,
    )?;
    assert_eq!(
        (
            updated.name.as_str(),
            updated.created_at.as_str(),
            updated.updated_at.as_str()
        ),
        ("Speed", T0, T2)
    );
    assert_eq!(updated.loadout.occupied(), 1, "the previous slots are gone");
    assert!(updated.loadout.armor.is_none());
    let copy = SavedLoadoutRepository::<ManualEquipmentLoadout>::duplicate(
        &mut db, saved.id, "Speed 2", T2,
    )?;
    assert_ne!(copy.id, saved.id);
    assert_eq!(
        (copy.created_at.as_str(), copy.updated_at.as_str()),
        (T2, T2)
    );
    assert_eq!(copy.loadout, updated.loadout);
    // Reads never touch anything.
    let before = equipment_list(&db);
    let _ = SavedLoadoutRepository::<ManualEquipmentLoadout>::get(&db, saved.id)?;
    assert_eq!(equipment_list(&db), before);
    Ok(())
}
/// Every write path enforces the same name rule: trimmed, non-empty, at most 80 characters
/// (counted as characters, not bytes), repeatable.
#[test]
fn names_are_limited_to_eighty_characters_on_every_write() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let limit = "ñ".repeat(MAX_NAME_CHARS); // 160 bytes, 80 characters
    let too_long = "ñ".repeat(MAX_NAME_CHARS + 1);
    assert_eq!(MAX_NAME_CHARS, 80);
    let saved = create_equipment(&mut db, &limit, &six(), T0);
    assert_eq!(saved.name.chars().count(), 80);
    let invalid =
        |r: AppResult<SavedEquipmentLoadout>| matches!(error_of(r), UserDataError::InvalidName(_));
    assert!(invalid(
        SavedLoadoutRepository::<ManualEquipmentLoadout>::create(&mut db, &too_long, &six(), T1)
    ));
    assert!(invalid(
        SavedLoadoutRepository::<ManualEquipmentLoadout>::rename(&mut db, saved.id, &too_long, T1)
    ));
    assert!(invalid(
        SavedLoadoutRepository::<ManualEquipmentLoadout>::duplicate(
            &mut db, saved.id, &too_long, T1
        )
    ));
    assert_eq!(equipment_list(&db), std::slice::from_ref(&saved));
    // The same rule for Accessories, and a repeated name is allowed.
    assert!(matches!(
        error_of(SavedLoadoutRepository::<ManualAccessoryLoadout>::create(
            &mut db,
            &too_long,
            &eight(),
            T1
        )),
        UserDataError::InvalidName(_)
    ));
    create_accessory(&mut db, &limit, &eight(), T1);
    create_accessory(&mut db, &limit, &eight(), T1);
    assert_eq!(accessory_list(&db).len(), 2);
    Ok(())
}
#[test]
fn errors_are_structured_and_change_nothing() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let saved = create_equipment(&mut db, "Keep", &six(), T0);
    let missing = SavedLoadoutId(404);
    assert_eq!(
        error_of(SavedLoadoutRepository::<ManualEquipmentLoadout>::rename(
            &mut db, missing, "x", T1
        )),
        UserDataError::NotFound(missing)
    );
    assert_eq!(
        error_of(
            SavedLoadoutRepository::<ManualEquipmentLoadout>::replace_selections(
                &mut db,
                missing,
                &six(),
                T1
            )
        ),
        UserDataError::NotFound(missing)
    );
    assert_eq!(
        error_of(SavedLoadoutRepository::<ManualEquipmentLoadout>::duplicate(
            &mut db, missing, "x", T1
        )),
        UserDataError::NotFound(missing)
    );
    assert_eq!(
        error_of(SavedLoadoutRepository::<ManualEquipmentLoadout>::delete(
            &mut db, missing
        )),
        UserDataError::NotFound(missing)
    );
    assert_eq!(
        error_of(SavedLoadoutRepository::<ManualEquipmentLoadout>::create(
            &mut db,
            "Empty",
            &ManualEquipmentLoadout::default(),
            T1
        )),
        UserDataError::EmptyLoadout
    );
    assert_eq!(
        error_of(
            SavedLoadoutRepository::<ManualEquipmentLoadout>::replace_selections(
                &mut db,
                saved.id,
                &ManualEquipmentLoadout::default(),
                T1
            )
        ),
        UserDataError::EmptyLoadout
    );
    assert!(matches!(
        error_of(SavedLoadoutRepository::<ManualEquipmentLoadout>::create(
            &mut db,
            "   ",
            &six(),
            T1
        )),
        UserDataError::InvalidName(_)
    ));
    assert!(matches!(
        error_of(SavedLoadoutRepository::<ManualEquipmentLoadout>::rename(
            &mut db, saved.id, "", T1
        )),
        UserDataError::InvalidName(_)
    ));
    assert_eq!(equipment_list(&db), [saved]);
    Ok(())
}
#[test]
fn deletion_is_durable_and_leaves_no_orphan_slots() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let mut db = SqliteUserData::open(&path)?;
    let keep = create_equipment(&mut db, "Keep", &six(), T0);
    let gone = create_equipment(&mut db, "Gone", &six(), T1);
    let accessories = create_accessory(&mut db, "Eight", &eight(), T1);
    SavedLoadoutRepository::<ManualEquipmentLoadout>::delete(&mut db, gone.id)?;
    drop(db);
    let raw = Connection::open(&path)?;
    assert_eq!(count(&raw, "saved_equipment_loadouts"), 1);
    assert_eq!(
        count(&raw, "saved_equipment_loadout_slots"),
        6,
        "only the survivor's slots remain"
    );
    assert_eq!(count(&raw, "saved_accessory_loadout_slots"), 8);
    let db = SqliteUserData::open(&path)?;
    assert_eq!(equipment_list(&db), [keep]);
    assert_eq!(accessory_list(&db), [accessories]);
    Ok(())
}
#[test]
fn deleted_identities_are_never_reused() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let first = create_equipment(&mut db, "First", &six(), T0);
    SavedLoadoutRepository::<ManualEquipmentLoadout>::delete(&mut db, first.id)?;
    let second = create_equipment(&mut db, "Second", &six(), T1);
    assert!(second.id > first.id);
    Ok(())
}
#[test]
fn a_failed_write_rolls_back_completely() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let mut db = SqliteUserData::open(&path)?;
    let keep = create_equipment(
        &mut db,
        "Keep",
        &equipment(&[("armor", "izanami", "BASE")]),
        T0,
    );
    // Fail the insert of one particular slot from another connection.
    let raw = Connection::open(&path)?;
    raw.execute_batch(
        "CREATE TRIGGER fail_belt BEFORE INSERT ON saved_equipment_loadout_slots
         WHEN NEW.slot = 'belt' BEGIN SELECT RAISE(ABORT, 'injected failure'); END;",
    )?;
    let with_belt = equipment(&[("armor", "izanami", "R1"), ("belt", "izanami", "R1")]);
    // Create: no head row and no slot rows survive.
    assert!(
        SavedLoadoutRepository::<ManualEquipmentLoadout>::create(&mut db, "Broken", &with_belt, T1)
            .is_err()
    );
    assert_eq!(count(&raw, "saved_equipment_loadouts"), 1);
    assert_eq!(count(&raw, "saved_equipment_loadout_slots"), 1);
    // Update: the previous selections and timestamps are intact.
    assert!(
        SavedLoadoutRepository::<ManualEquipmentLoadout>::replace_selections(
            &mut db, keep.id, &with_belt, T2
        )
        .is_err()
    );
    assert_eq!(equipment_list(&db), std::slice::from_ref(&keep));
    // Duplicate: no half-copied loadout.
    raw.execute_batch("DROP TRIGGER fail_belt")?;
    let with_belt_saved = create_equipment(&mut db, "Belted", &with_belt, T1);
    raw.execute_batch(
        "CREATE TRIGGER fail_any BEFORE INSERT ON saved_equipment_loadout_slots
         BEGIN SELECT RAISE(ABORT, 'injected failure'); END;",
    )?;
    assert!(
        SavedLoadoutRepository::<ManualEquipmentLoadout>::duplicate(
            &mut db,
            with_belt_saved.id,
            "Copy",
            T2
        )
        .is_err()
    );
    assert_eq!(count(&raw, "saved_equipment_loadouts"), 2);
    assert_eq!(count(&raw, "saved_equipment_loadout_slots"), 3);
    Ok(())
}
#[test]
fn storage_enforces_its_own_invariants() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    drop(SqliteUserData::open(&path)?);
    let raw = Connection::open(&path)?;
    raw.pragma_update(None, "foreign_keys", true)?;
    for bad in ["''", "' padded '"] {
        assert!(raw.execute(&format!("INSERT INTO saved_equipment_loadouts(name,created_at,updated_at) VALUES ({bad},'a','a')"), []).is_err());
    }
    raw.execute(
        "INSERT INTO saved_equipment_loadouts(name,created_at,updated_at) VALUES ('ok','a','a')",
        [],
    )?;
    let insert = |slot: &str| {
        raw.execute(
            "INSERT INTO saved_equipment_loadout_slots VALUES (1, ?1, 's', 'p', 'BASE')",
            [slot],
        )
    };
    assert!(
        insert("necklace").is_err(),
        "an accessory slot is not an equipment slot"
    );
    assert!(insert("weapon").is_ok());
    assert!(insert("weapon").is_err(), "one piece per slot");
    assert!(
        raw.execute(
            "INSERT INTO saved_equipment_loadout_slots VALUES (99, 'belt', 's', 'p', 'BASE')",
            []
        )
        .is_err(),
        "no orphan slots"
    );
    Ok(())
}
#[test]
fn user_database_is_independent_of_the_catalogue() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    drop(SqliteUserData::open(&path)?);
    let raw = Connection::open(&path)?;
    assert_eq!(
        tables(&raw),
        [
            "saved_accessory_loadout_slots",
            "saved_accessory_loadouts",
            "saved_equipment_loadout_slots",
            "saved_equipment_loadouts",
            "user_migrations",
        ],
        "no catalogue table and no catalogue migration history"
    );
    // No foreign key leaves the user tables except the slot -> own loadout link.
    for table in ["saved_equipment_loadouts", "saved_accessory_loadouts"] {
        assert_eq!(
            count(&raw, &format!("pragma_foreign_key_list('{table}')")),
            0
        );
    }
    for table in [
        "saved_equipment_loadout_slots",
        "saved_accessory_loadout_slots",
    ] {
        let targets: Vec<String> = raw
            .prepare(&format!(
                "SELECT \"table\" FROM pragma_foreign_key_list('{table}')"
            ))?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        assert_eq!(
            targets,
            [table
                .replace("_slots", "s")
                .replace("loadout_s", "loadouts")]
        );
    }
    let version: i64 =
        raw.query_row("SELECT max(version) FROM user_migrations", [], |r| r.get(0))?;
    assert_eq!(
        version, 1,
        "user data has its own schema version, unrelated to the pack version"
    );
    Ok(())
}
#[test]
fn modified_or_newer_migration_history_is_rejected_without_writing() -> AppResult<()> {
    for newer in [true, false] {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("user-data.sqlite");
        {
            let mut db = SqliteUserData::open(&path)?;
            create_equipment(&mut db, "Keep", &six(), T0);
        }
        let raw = Connection::open(&path)?;
        if newer {
            raw.execute("INSERT INTO user_migrations VALUES (2,'future')", [])?;
        } else {
            raw.execute(
                "UPDATE user_migrations SET sql='modified' WHERE version=1",
                [],
            )?;
        }
        assert!(SqliteUserData::open(&path).is_err());
        assert_eq!(count(&raw, "saved_equipment_loadouts"), 1);
    }
    Ok(())
}
#[test]
fn contract_matches_the_in_memory_reference_implementation() -> AppResult<()> {
    fn script<R: SavedLoadoutRepository<ManualAccessoryLoadout>>(
        repo: &mut R,
    ) -> Vec<serde_json::Value> {
        let mut seen = vec![];
        let a = repo.create("A", &eight(), T0).unwrap();
        let b = repo
            .create("B", &accessory(&[("ring", "guren", "BASE")]), T1)
            .unwrap();
        repo.rename(a.id, "A2", T2).unwrap();
        repo.replace_selections(b.id, &accessory(&[("gloves", "guren", "BASE")]), T2)
            .unwrap();
        let c = repo.duplicate(a.id, "C", T2).unwrap();
        repo.delete(b.id).unwrap();
        seen.push(serde_json::to_value(repo.list().unwrap()).unwrap());
        seen.push(serde_json::to_value(repo.get(c.id).unwrap()).unwrap());
        seen.push(serde_json::to_value(repo.get(b.id).unwrap()).unwrap());
        seen
    }
    assert_eq!(
        script(&mut InMemoryUserData::default()),
        script(&mut SqliteUserData::in_memory()?)
    );
    Ok(())
}
