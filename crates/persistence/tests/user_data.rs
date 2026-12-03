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
            "collection_members",
            "collections",
            "saved_accessory_loadout_slots",
            "saved_accessory_loadouts",
            "saved_equipment_loadout_slots",
            "saved_equipment_loadouts",
            "saved_formation_accessory_slots",
            "saved_formation_equipment_slots",
            "saved_formation_members",
            "saved_formations",
            "saved_ninja_build_accessory_slots",
            "saved_ninja_build_equipment_slots",
            "saved_ninja_builds",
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
        version, 9,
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
            raw.execute("INSERT INTO user_migrations VALUES (10,'future')", [])?;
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

// ---- Saved Ninja Builds (M6.1) ---------------------------------------------------------------

fn profile(ninja: &str, nature: &str, stage: &str) -> ProfileNinja {
    serde_json::from_value(json!({
        "character_id": format!("ninja:{ninja}"), "nature": nature, "awakening_stage": stage
    }))
    .unwrap()
}
fn ninja_build(
    ninja: &str,
    nature: &str,
    stage: &str,
    equipment: ManualEquipmentLoadout,
    accessories: ManualAccessoryLoadout,
) -> ManualNinjaBuild {
    ManualNinjaBuild {
        pvp: None,
        profile: profile(ninja, nature, stage),
        equipment,
        accessories,
    }
}
fn full_build() -> ManualNinjaBuild {
    ninja_build("natsu_dragneel", "FIRE", "AW2", six(), eight())
}
fn builds(db: &SqliteUserData) -> Vec<SavedNinjaBuild> {
    db.list_builds().unwrap()
}

#[test]
fn a_saved_ninja_build_round_trips_exactly_and_survives_reopening() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let partial = ninja_build(
        "shodai_hokage",
        "NONE",
        "BASE",
        equipment(&[("armor", "izanami", "R1")]),
        Default::default(),
    );
    let (full, bare, small) = {
        let mut db = SqliteUserData::open(&path)?;
        (
            db.create_build("Full", &full_build(), T0)?,
            db.create_build(
                "Ninja only",
                &ninja_build(
                    "otsutsuki_jigen",
                    "THUNDER",
                    "BASE",
                    Default::default(),
                    Default::default(),
                ),
                T1,
            )?,
            db.create_build("Partial", &partial, T2)?,
        )
    };
    assert_eq!(
        full.build,
        full_build(),
        "six, eight, nature and awakening by value"
    );
    assert_eq!(small.build, partial);
    for _ in 0..2 {
        let db = SqliteUserData::open(&path)?;
        assert_eq!(db.get_build(full.id)?.unwrap(), full);
        assert_eq!(
            builds(&db),
            [small.clone(), bare.clone(), full.clone()],
            "newest update first"
        );
        assert_eq!(
            (full.created_at.as_str(), full.updated_at.as_str()),
            (T0, T0)
        );
    }
    Ok(())
}
#[test]
fn every_nature_is_stored_and_read_back() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    for nature in ["NONE", "FIRE", "WATER", "EARTH", "WIND", "THUNDER"] {
        let draft = ninja_build(
            "natsu_dragneel",
            nature,
            "AW1",
            Default::default(),
            Default::default(),
        );
        let saved = db.create_build("n", &draft, T0)?;
        assert_eq!(db.get_build(saved.id)?.unwrap().build, draft);
    }
    Ok(())
}
#[test]
fn rename_replace_duplicate_and_delete_keep_the_loadout_rules_and_are_atomic() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let mut db = SqliteUserData::open(&path)?;
    let a = db.create_build("A", &full_build(), T0)?;
    let renamed = db.rename_build(a.id, "  A2 ", T1)?;
    assert_eq!(
        (
            renamed.name.as_str(),
            renamed.created_at.as_str(),
            renamed.updated_at.as_str()
        ),
        ("A2", T0, T1)
    );
    assert_eq!(renamed.build, full_build());

    // Replace swaps the profile and every selection, removing slots that became empty.
    let other = ninja_build(
        "shodai_hokage",
        "EARTH",
        "BASE",
        equipment(&[("weapon", "izanami", "R2")]),
        accessory(&[("ring", "guren", "BASE")]),
    );
    let replaced = db.replace_build(a.id, &other, T2)?;
    assert_eq!(replaced.build, other);
    assert_eq!(
        (
            replaced.name.as_str(),
            replaced.created_at.as_str(),
            replaced.updated_at.as_str()
        ),
        ("A2", T0, T2)
    );
    let raw = Connection::open(&path)?;
    assert_eq!(count(&raw, "saved_ninja_build_equipment_slots"), 1);
    assert_eq!(count(&raw, "saved_ninja_build_accessory_slots"), 1);

    let copy = db.duplicate_build(a.id, "Copy", T2)?;
    assert_ne!(copy.id, a.id);
    assert_eq!(copy.build, other);
    db.replace_build(a.id, &full_build(), T2)?;
    assert_eq!(
        db.get_build(copy.id)?.unwrap().build,
        other,
        "no link to the original"
    );

    // Deleting removes the head and its slots only.
    db.delete_build(a.id)?;
    assert_eq!(builds(&db), std::slice::from_ref(&copy));
    assert_eq!(count(&raw, "saved_ninja_builds"), 1);
    assert_eq!(count(&raw, "saved_ninja_build_equipment_slots"), 1);
    assert_eq!(count(&raw, "saved_ninja_build_accessory_slots"), 1);
    let gone = SavedNinjaBuildId(a.id.0);
    assert!(matches!(
        error_of(db.delete_build(gone)),
        UserDataError::BuildNotFound(_)
    ));
    assert!(matches!(
        error_of(db.rename_build(gone, "x", T2)),
        UserDataError::BuildNotFound(_)
    ));
    assert!(matches!(
        error_of(db.replace_build(gone, &other, T2)),
        UserDataError::BuildNotFound(_)
    ));
    assert!(matches!(
        error_of(db.duplicate_build(gone, "x", T2)),
        UserDataError::BuildNotFound(_)
    ));
    assert!(db.get_build(gone)?.is_none());
    let next = db.create_build("Next", &other, T2)?;
    assert!(
        next.id > copy.id && next.id.0 > a.id.0,
        "identities are never reused"
    );
    Ok(())
}
#[test]
fn names_follow_the_loadout_rules_on_every_ninja_build_write() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let ok = db.create_build(&"x".repeat(80), &full_build(), T0)?;
    for bad in ["", "   ", &"x".repeat(81)] {
        assert!(matches!(
            error_of(db.create_build(bad, &full_build(), T1)),
            UserDataError::InvalidName(_)
        ));
        assert!(matches!(
            error_of(db.rename_build(ok.id, bad, T1)),
            UserDataError::InvalidName(_)
        ));
        assert!(matches!(
            error_of(db.duplicate_build(ok.id, bad, T1)),
            UserDataError::InvalidName(_)
        ));
    }
    assert_eq!(builds(&db), std::slice::from_ref(&ok), "nothing changed");
    let twin = db.create_build(&ok.name, &full_build(), T1)?;
    assert_ne!(twin.id, ok.id, "names may repeat");
    Ok(())
}
#[test]
fn a_failed_ninja_build_write_rolls_back_completely() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let mut db = SqliteUserData::open(&path)?;
    let keep = db.create_build(
        "Keep",
        &ninja_build(
            "natsu_dragneel",
            "FIRE",
            "BASE",
            equipment(&[("armor", "izanami", "BASE")]),
            Default::default(),
        ),
        T0,
    )?;
    let raw = Connection::open(&path)?;
    raw.execute_batch(
        "CREATE TRIGGER fail_ring BEFORE INSERT ON saved_ninja_build_accessory_slots
         WHEN NEW.slot = 'ring' BEGIN SELECT RAISE(ABORT, 'injected failure'); END;",
    )?;
    // The accessory insert fails after the head and the equipment rows were written.
    assert!(db.create_build("Broken", &full_build(), T1).is_err());
    assert_eq!(count(&raw, "saved_ninja_builds"), 1);
    assert_eq!(count(&raw, "saved_ninja_build_equipment_slots"), 1);
    assert!(db.replace_build(keep.id, &full_build(), T2).is_err());
    assert_eq!(
        db.get_build(keep.id)?.unwrap(),
        keep,
        "profile, slots and timestamps intact"
    );
    Ok(())
}
#[test]
fn storage_enforces_the_ninja_build_invariants_and_keeps_no_reference_out() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    drop(SqliteUserData::open(&path)?);
    let raw = Connection::open(&path)?;
    raw.pragma_update(None, "foreign_keys", true)?;
    let head = |name: &str, nature: &str, stage: &str| {
        raw.execute(
            "INSERT INTO saved_ninja_builds(name,created_at,updated_at,character_id,nature,awakening_stage)
             VALUES (?1,'a','a','ninja:x',?2,?3)",
            [name, nature, stage],
        )
    };
    assert!(head("", "NONE", "BASE").is_err());
    assert!(head(" padded ", "NONE", "BASE").is_err());
    assert!(
        head("ok", "PLASMA", "BASE").is_err(),
        "only the six Natures"
    );
    assert!(head("ok", "NONE", "").is_err());
    assert!(head("ok", "FIRE", "BASE").is_ok());
    assert!(
        raw.execute(
            "INSERT INTO saved_ninja_build_equipment_slots VALUES (1,'necklace','s','p','BASE')",
            []
        )
        .is_err(),
        "an accessory slot is not an equipment slot"
    );
    assert!(
        raw.execute(
            "INSERT INTO saved_ninja_build_accessory_slots VALUES (1,'weapon','s','p','BASE')",
            []
        )
        .is_err()
    );
    assert!(
        raw.execute(
            "INSERT INTO saved_ninja_build_equipment_slots VALUES (99,'belt','s','p','BASE')",
            []
        )
        .is_err(),
        "no orphan slots"
    );
    // The only foreign keys are slot -> its own build: nothing leaves toward the catalogue or
    // toward the Saved Loadouts, so a build is a copy.
    let targets = |table: &str| -> Vec<String> {
        raw.prepare(&format!(
            "SELECT \"table\" FROM pragma_foreign_key_list('{table}')"
        ))
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
    };
    assert!(targets("saved_ninja_builds").is_empty());
    assert_eq!(
        targets("saved_ninja_build_equipment_slots"),
        ["saved_ninja_builds"]
    );
    assert_eq!(
        targets("saved_ninja_build_accessory_slots"),
        ["saved_ninja_builds"]
    );
    Ok(())
}
#[test]
fn migration_002_upgrades_an_existing_m5e_database_without_touching_its_loadouts() -> AppResult<()>
{
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    // A database exactly as M5E left it: migration 001 only, with a saved loadout.
    let migration_one = include_str!("../migrations/user/001_saved_loadouts.sql");
    {
        let raw = Connection::open(&path)?;
        raw.execute_batch(
            "CREATE TABLE user_migrations (version INTEGER PRIMARY KEY, sql TEXT NOT NULL)",
        )?;
        raw.execute_batch(migration_one)?;
        raw.execute(
            "INSERT INTO user_migrations VALUES (1, ?1)",
            [migration_one],
        )?;
        raw.execute("INSERT INTO saved_equipment_loadouts(name,created_at,updated_at) VALUES ('Old','a','a')", [])?;
        raw.execute("INSERT INTO saved_equipment_loadout_slots VALUES (1,'armor','equipment_set:izanami','equipment_piece:izanami_armor','R1')", [])?;
    }
    let mut db = SqliteUserData::open(&path)?;
    let old = SavedLoadoutRepository::<ManualEquipmentLoadout>::list(&db)?;
    assert_eq!(old.len(), 1);
    assert_eq!(old[0].name, "Old");
    assert!(old[0].loadout.armor.is_some());
    assert!(builds(&db).is_empty());
    db.create_build("New", &full_build(), T0)?;
    drop(db);
    let raw = Connection::open(&path)?;
    let history: Vec<i64> = raw
        .prepare("SELECT version FROM user_migrations ORDER BY version")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    assert_eq!(history, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    assert_eq!(count(&raw, "saved_equipment_loadouts"), 1);
    // Reopening applies nothing twice.
    drop(SqliteUserData::open(&path)?);
    assert_eq!(count(&raw, "user_migrations"), 9);
    Ok(())
}
#[test]
fn ninja_builds_and_saved_loadouts_do_not_interfere() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let loadout = create_equipment(&mut db, "Six", &six(), T0);
    let saved = db.create_build("Build", &full_build(), T0)?;
    assert_eq!(equipment_list(&db).len(), 1);
    assert!(accessory_list(&db).is_empty());
    // Editing or deleting the loadout leaves the build as it was, and the other way round.
    SavedLoadoutRepository::<ManualEquipmentLoadout>::replace_selections(
        &mut db,
        loadout.id,
        &equipment(&[("belt", "izanami", "BASE")]),
        T1,
    )?;
    SavedLoadoutRepository::<ManualEquipmentLoadout>::delete(&mut db, loadout.id)?;
    assert_eq!(db.get_build(saved.id)?.unwrap().build, full_build());
    let again = create_equipment(&mut db, "Again", &six(), T1);
    db.delete_build(saved.id)?;
    assert_eq!(equipment_list(&db), [again]);
    Ok(())
}
#[test]
fn ninja_build_contract_matches_the_in_memory_reference_implementation() -> AppResult<()> {
    fn script<R: SavedNinjaBuildRepository>(repo: &mut R) -> Vec<serde_json::Value> {
        let a = repo.create_build("A", &full_build(), T0).unwrap();
        let b = repo
            .create_build(
                "B",
                &ninja_build("shodai_hokage", "WIND", "BASE", Default::default(), eight()),
                T1,
            )
            .unwrap();
        repo.rename_build(a.id, "A2", T2).unwrap();
        repo.replace_build(
            b.id,
            &ninja_build("shodai_hokage", "EARTH", "BASE", six(), Default::default()),
            T2,
        )
        .unwrap();
        let c = repo.duplicate_build(a.id, "C", T2).unwrap();
        repo.delete_build(b.id).unwrap();
        vec![
            serde_json::to_value(repo.list_builds().unwrap()).unwrap(),
            serde_json::to_value(repo.get_build(c.id).unwrap()).unwrap(),
            serde_json::to_value(repo.get_build(b.id).unwrap()).unwrap(),
        ]
    }
    assert_eq!(
        script(&mut InMemoryUserData::default()),
        script(&mut SqliteUserData::in_memory()?)
    );
    Ok(())
}

// ---- Saved Formations (M11, migration 003).

fn member(id: u64, build: ManualNinjaBuild) -> FormationMember {
    FormationMember {
        member_id: FormationMemberId(id),
        build,
    }
}
/// Two members with gaps (positions 1 and 3), partial gear and a full build.
fn formation() -> ManualFormation {
    let mut f = ManualFormation::default();
    f.members[1] = Some(member(4, full_build()));
    f.members[3] = Some(member(
        2,
        ninja_build("shodai_hokage", "EARTH", "AW1", six(), Default::default()),
    ));
    f.next_member_id = 5;
    f
}
fn saved_formations(db: &SqliteUserData) -> Vec<SavedFormation> {
    db.list_formations().unwrap()
}

#[test]
fn pvp_readings_follow_build_and_formation_copies_across_reopen() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("pvp.sqlite");
    let mut team = formation();
    let build = &mut team.members[1].as_mut().unwrap().build;
    let mut db = SqliteUserData::open(&path)?;
    let old = db.create_build("No readings", build, T0)?;
    build.pvp = Some(Box::new(PvpStats {
        speed: Some(61_393_136),
        aid_rate_bps: Some(10_710),
        counter_rate_bps: Some(9_000),
        crit_rate_bps: Some(13_050),
        punch_rate_bps: Some(6_210),
        control_resistance_bps: Some(2_500),
        hp: Some(0),
        ..Default::default()
    }));
    let saved = db.replace_build(old.id, build, T1)?;
    let copy = db.duplicate_build(saved.id, "Copy", T2)?;
    let team_id = db.create_formation("Opening", &team, T2)?.id;
    drop(db);
    let db = SqliteUserData::open(&path)?;
    assert_eq!(db.get_build(copy.id)?.unwrap().build, saved.build);
    assert_eq!(db.get_formation(team_id)?.unwrap().formation, team);
    assert!(team.members[3].as_ref().unwrap().build.pvp.is_none());
    Ok(())
}

#[test]
fn formation_opponent_survives_every_write_path_and_reopen() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("opponent.sqlite");
    let mut original = formation();
    original.chakra_levels = serde_json::from_value(json!({"THUNDER": 12, "FIRE": 15}))?;
    original.members[1].as_mut().unwrap().build.profile.opponent = Some(serde_json::from_value(
        json!({"nature":"WATER", "role":"SUPPORT", "gender":"FEMALE"}),
    )?);
    let mut db = SqliteUserData::open(&path)?;
    let saved = db.create_formation("Context", &original, T0)?;
    assert_eq!(saved.formation, original);
    let replaced = db.replace_formation(saved.id, &original, T1)?;
    assert_eq!(replaced.formation, original);
    assert_eq!(
        db.rename_formation(saved.id, "Renamed", T2)?.formation,
        original
    );
    let copy = db.duplicate_formation(saved.id, "Copy", T2)?;
    assert_eq!(copy.formation, original);
    drop(db);
    let db = SqliteUserData::open(&path)?;
    assert_eq!(db.get_formation(saved.id)?.unwrap().formation, original);
    assert_eq!(db.get_formation(copy.id)?.unwrap().formation, original);
    assert!(
        db.list_formations()?
            .iter()
            .all(|s| s.formation == original)
    );
    Ok(())
}

#[test]
fn a_saved_formation_round_trips_gaps_order_identities_and_partial_gear() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let original = formation();
    let id = {
        let mut db = SqliteUserData::open(&path)?;
        let saved = db.create_formation("  Team ", &original, T0)?;
        assert_eq!(
            (saved.name.as_str(), saved.created_at.as_str()),
            ("Team", T0)
        );
        saved.id
    };
    // Durable across reopening, exactly as written.
    let db = SqliteUserData::open(&path)?;
    let read = db.get_formation(id)?.unwrap();
    assert_eq!(read.formation.members, original.members);
    assert_eq!(read.formation.members[0], None);
    assert_eq!(read.formation.members[2], None);
    assert_eq!(
        read.formation.members[1].as_ref().unwrap().member_id,
        FormationMemberId(4)
    );
    assert_eq!(
        read.formation.members[3]
            .as_ref()
            .unwrap()
            .build
            .equipment
            .occupied(),
        6
    );
    // The counter is not stored; it stays above every identity present.
    assert_eq!(read.formation.next_member_id, 5);
    Ok(())
}
#[test]
fn the_empty_workspace_and_a_single_member_are_stored() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let empty = db.create_formation("Empty", &ManualFormation::default(), T0)?;
    assert_eq!(empty.formation.occupied(), 0);
    let mut one = ManualFormation::default();
    one.members[0] = Some(member(
        1,
        ninja_build(
            "natsu_dragneel",
            "NONE",
            "BASE",
            Default::default(),
            Default::default(),
        ),
    ));
    one.next_member_id = 2;
    let saved = db.create_formation("One", &one, T1)?;
    assert_eq!(saved.formation.members, one.members);
    Ok(())
}
#[test]
fn save_save_as_rename_duplicate_and_delete_are_localized_and_atomic() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let a = db.create_formation("A", &formation(), T0)?;
    let ninja = db.create_build("Ninja", &full_build(), T0)?;
    let loadout = create_equipment(&mut db, "Six", &six(), T0);
    // Save of a loaded document updates that identity only.
    let mut changed = formation();
    changed.main.skill = Some("fire-will".into());
    changed.main.name = "Indra".into();
    changed.main.talent = Some("six-paths-power".into());
    changed.main.equipment = full_build().equipment;
    changed.main.accessories = full_build().accessories;
    changed.main.pvp = Some(Box::new(PvpStats {
        speed: Some(72505696),
        ..Default::default()
    }));
    changed.members[1].as_mut().unwrap().build.profile.nature =
        serde_json::from_value(json!("WATER"))?;
    let updated = db.replace_formation(a.id, &changed, T1)?;
    assert_eq!(
        (updated.created_at.as_str(), updated.updated_at.as_str()),
        (T0, T1)
    );
    assert_eq!(updated.formation.members, changed.members);
    // Save As: another identity, the original untouched.
    let b = db.create_formation("B", &formation(), T1)?;
    assert_ne!(a.id, b.id);
    assert_eq!(
        db.get_formation(a.id)?.unwrap().formation.members,
        changed.members
    );
    let renamed = db.rename_formation(b.id, "B2", T2)?;
    assert_eq!(
        (
            renamed.name.as_str(),
            renamed.created_at.as_str(),
            renamed.updated_at.as_str()
        ),
        ("B2", T1, T2)
    );
    let copy = db.duplicate_formation(a.id, "A copy", T2)?;
    assert_eq!(copy.formation.members, changed.members);
    assert_eq!(copy.formation.main, changed.main);
    assert_eq!(
        db.get_formation(a.id)?.unwrap().formation.main,
        changed.main
    );
    assert_eq!(saved_formations(&db).len(), 3);
    // Deleting a Formation touches no Saved Ninja Build and no Saved Loadout, and leaves no orphan rows.
    db.delete_formation(a.id)?;
    assert_eq!(saved_formations(&db).len(), 2);
    assert_eq!(db.get_build(ninja.id)?.unwrap().build, full_build());
    assert_eq!(equipment_list(&db).len(), 1);
    assert_eq!(loadout.id, equipment_list(&db)[0].id);
    // Identities are never reused.
    let c = db.create_formation("C", &formation(), T2)?;
    assert!(c.id.0 > copy.id.0);
    Ok(())
}
#[test]
fn deleting_a_formation_leaves_no_orphan_rows() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let mut db = SqliteUserData::open(&path)?;
    let a = db.create_formation("A", &formation(), T0)?;
    db.create_formation("B", &formation(), T0)?;
    let raw = Connection::open(&path)?;
    assert_eq!(count(&raw, "saved_formation_members"), 4);
    assert_eq!(count(&raw, "saved_formation_equipment_slots"), 24);
    db.delete_formation(a.id)?;
    assert_eq!(count(&raw, "saved_formation_members"), 2);
    assert_eq!(count(&raw, "saved_formation_equipment_slots"), 12);
    // Replacing with fewer members removes the rows of the ones that left.
    let b = db.list_formations()?[0].id;
    db.replace_formation(b, &ManualFormation::default(), T1)?;
    assert_eq!(count(&raw, "saved_formation_members"), 0);
    assert_eq!(count(&raw, "saved_formation_equipment_slots"), 0);
    assert_eq!(count(&raw, "saved_formation_accessory_slots"), 0);
    Ok(())
}
#[test]
fn errors_are_structured_names_follow_the_other_kinds_and_a_failed_write_rolls_back()
-> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let a = db.create_formation("A", &formation(), T0)?;
    assert!(matches!(
        error_of(db.create_formation("  ", &formation(), T1)),
        UserDataError::InvalidName(_)
    ));
    assert!(matches!(
        error_of(db.create_formation(&"x".repeat(MAX_NAME_CHARS + 1), &formation(), T1)),
        UserDataError::InvalidName(_)
    ));
    let missing = SavedFormationId(999);
    assert!(db.get_formation(missing)?.is_none());
    assert!(matches!(
        error_of(db.rename_formation(missing, "x", T1)),
        UserDataError::FormationNotFound(_)
    ));
    assert!(matches!(
        error_of(db.replace_formation(missing, &formation(), T1)),
        UserDataError::FormationNotFound(_)
    ));
    assert!(matches!(
        error_of(db.duplicate_formation(missing, "x", T1)),
        UserDataError::FormationNotFound(_)
    ));
    assert!(matches!(
        error_of(db.delete_formation(missing)),
        UserDataError::FormationNotFound(_)
    ));
    // The same Ninja twice and a member identity never issued are refused before any write.
    let mut twice = formation();
    twice.members[0] = Some(member(3, full_build()));
    assert!(matches!(
        error_of(db.create_formation("Twice", &twice, T1)),
        UserDataError::InvalidFormation(_)
    ));
    let mut unissued = formation();
    unissued.next_member_id = 3;
    assert!(matches!(
        error_of(db.replace_formation(a.id, &unissued, T1)),
        UserDataError::InvalidFormation(_)
    ));
    // Nothing changed.
    assert_eq!(saved_formations(&db).len(), 1);
    assert_eq!(
        db.get_formation(a.id)?.unwrap().formation.members,
        formation().members
    );
    assert_eq!(db.get_formation(a.id)?.unwrap().updated_at, T0);
    Ok(())
}
#[test]
fn storage_enforces_the_formation_invariants_and_keeps_no_reference_out() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let mut db = SqliteUserData::open(&path)?;
    let a = db.create_formation("A", &formation(), T0)?;
    let raw = Connection::open(&path)?;
    raw.pragma_update(None, "foreign_keys", true)?;
    let attempt = |sql: &str| raw.execute(sql, []).is_err();
    let head = a.id.0;
    // The same Ninja twice, the same position twice, a fifth position and a non-positive identity.
    assert!(
        attempt(&format!(
            "INSERT INTO saved_formation_members VALUES ({head}, 9, 0, 'ninja:natsu_dragneel', 'NONE', 'BASE')"
        )),
        "same character"
    );
    assert!(
        attempt(&format!(
            "INSERT INTO saved_formation_members VALUES ({head}, 9, 1, 'ninja:other', 'NONE', 'BASE')"
        )),
        "same position"
    );
    assert!(
        attempt(&format!(
            "INSERT INTO saved_formation_members VALUES ({head}, 9, 4, 'ninja:other', 'NONE', 'BASE')"
        )),
        "fifth position"
    );
    assert!(
        attempt(&format!(
            "INSERT INTO saved_formation_members VALUES ({head}, 0, 0, 'ninja:other', 'NONE', 'BASE')"
        )),
        "identity"
    );
    assert!(
        attempt(&format!(
            "INSERT INTO saved_formation_members VALUES ({head}, 9, 0, 'ninja:other', 'LAVA', 'BASE')"
        )),
        "nature"
    );
    // A slot cannot exist without a member of THAT Formation, nor with a name that is not a slot.
    assert!(
        attempt(&format!(
            "INSERT INTO saved_formation_equipment_slots VALUES ({head}, 77, 'armor', 's', 'p', 'BASE')"
        )),
        "orphan slot"
    );
    assert!(
        attempt(&format!(
            "INSERT INTO saved_formation_equipment_slots VALUES ({head}, 4, 'necklace', 's', 'p', 'BASE')"
        )),
        "slot name"
    );
    assert!(
        attempt(&format!(
            "INSERT INTO saved_formation_accessory_slots VALUES ({head}, 4, 'weapon', 's', 'p', 'BASE')"
        )),
        "slot name"
    );
    // No foreign key leaves the Formation's own tables: not to the catalogue, Saved Ninja Builds or loadouts.
    for table in [
        "saved_formations",
        "saved_formation_members",
        "saved_formation_equipment_slots",
        "saved_formation_accessory_slots",
    ] {
        let targets: Vec<String> = raw
            .prepare(&format!(
                "SELECT \"table\" FROM pragma_foreign_key_list('{table}')"
            ))?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        assert!(
            targets.iter().all(|t| t.starts_with("saved_formation")),
            "{table} -> {targets:?}"
        );
    }
    // Neither roles, names nor results are columns anywhere.
    let columns: Vec<String> = raw
        .prepare("SELECT m.name FROM sqlite_master t, pragma_table_info(t.name) m WHERE t.name LIKE 'saved_formation%'")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    assert!(!columns.iter().any(|c| {
        ["role", "portrait", "result", "ledger"]
            .iter()
            .any(|w| c.contains(w))
    }));
    Ok(())
}
#[test]
fn migration_003_upgrades_an_existing_m6_database_without_touching_what_is_saved() -> AppResult<()>
{
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    // A database exactly as the Ninja Builder left it: migrations 001 and 002 with a saved
    // loadout and a saved Ninja Build.
    {
        let raw = Connection::open(&path)?;
        raw.execute_batch(
            "CREATE TABLE user_migrations (version INTEGER PRIMARY KEY, sql TEXT NOT NULL)",
        )?;
        for (version, sql) in [
            (1, include_str!("../migrations/user/001_saved_loadouts.sql")),
            (
                2,
                include_str!("../migrations/user/002_saved_ninja_builds.sql"),
            ),
        ] {
            raw.execute_batch(sql)?;
            raw.execute(
                "INSERT INTO user_migrations VALUES (?1, ?2)",
                rusqlite::params![version, sql],
            )?;
        }
        raw.execute("INSERT INTO saved_equipment_loadouts(name,created_at,updated_at) VALUES ('Old','a','a')", [])?;
        raw.execute("INSERT INTO saved_equipment_loadout_slots VALUES (1,'armor','equipment_set:izanami','equipment_piece:izanami_armor','R1')", [])?;
        raw.execute("INSERT INTO saved_ninja_builds(name,created_at,updated_at,character_id,nature,awakening_stage) VALUES ('Ninja','a','a','ninja:natsu_dragneel','FIRE','AW2')", [])?;
    }
    let mut db = SqliteUserData::open(&path)?;
    assert_eq!(equipment_list(&db).len(), 1);
    assert_eq!(builds(&db).len(), 1);
    assert!(saved_formations(&db).is_empty());
    db.create_formation("New", &formation(), T0)?;
    drop(db);
    let raw = Connection::open(&path)?;
    let history: Vec<i64> = raw
        .prepare("SELECT version FROM user_migrations ORDER BY version")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    assert_eq!(history, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    assert_eq!(count(&raw, "saved_ninja_builds"), 1);
    assert_eq!(count(&raw, "saved_equipment_loadouts"), 1);
    drop(SqliteUserData::open(&path)?);
    assert_eq!(count(&raw, "user_migrations"), 9);
    Ok(())
}
#[test]
fn formation_contract_matches_the_in_memory_reference_implementation() -> AppResult<()> {
    fn script<R: SavedFormationRepository>(repo: &mut R) -> Vec<serde_json::Value> {
        let a = repo.create_formation("A", &formation(), T0).unwrap();
        let mut other = ManualFormation::default();
        other.members[2] = Some(member(
            1,
            ninja_build("shodai_hokage", "WIND", "BASE", Default::default(), eight()),
        ));
        other.next_member_id = 2;
        let b = repo.create_formation("B", &other, T1).unwrap();
        repo.rename_formation(a.id, "A2", T2).unwrap();
        repo.replace_formation(b.id, &formation(), T2).unwrap();
        let c = repo.duplicate_formation(a.id, "C", T2).unwrap();
        repo.delete_formation(b.id).unwrap();
        vec![
            serde_json::to_value(repo.list_formations().unwrap()).unwrap(),
            serde_json::to_value(repo.get_formation(c.id).unwrap()).unwrap(),
            serde_json::to_value(repo.get_formation(b.id).unwrap()).unwrap(),
        ]
    }
    assert_eq!(
        script(&mut InMemoryUserData::default()),
        script(&mut SqliteUserData::in_memory()?)
    );
    Ok(())
}

#[test]
fn a_retired_member_identity_stays_retired_after_saving_and_loading() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let id = {
        let mut db = SqliteUserData::open(&path)?;
        let mut f = ManualFormation::default();
        f.members[0] = Some(member(1, full_build()));
        // Identities 2 and 3 were issued before the save; 3 belonged to a member that has left.
        f.next_member_id = 4;
        let saved = db.create_formation("Team", &f, T0)?;
        assert_eq!(saved.formation.next_member_id, 4);
        // Saving an older counter never lowers it (a document cannot un-issue an identity).
        let mut older = f.clone();
        older.next_member_id = 2;
        assert_eq!(
            db.replace_formation(saved.id, &older, T1)?
                .formation
                .next_member_id,
            4
        );
        // Duplicating keeps it too.
        assert_eq!(
            db.duplicate_formation(saved.id, "Copy", T1)?
                .formation
                .next_member_id,
            4
        );
        saved.id
    };
    let db = SqliteUserData::open(&path)?;
    assert_eq!(
        db.get_formation(id)?.unwrap().formation.next_member_id,
        4,
        "above everything ever issued, not only above what is present"
    );
    Ok(())
}
#[test]
fn migration_004_upgrades_a_formation_written_before_the_counter_existed() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    {
        let raw = Connection::open(&path)?;
        raw.execute_batch(
            "CREATE TABLE user_migrations (version INTEGER PRIMARY KEY, sql TEXT NOT NULL)",
        )?;
        for (version, sql) in [
            (1, include_str!("../migrations/user/001_saved_loadouts.sql")),
            (
                2,
                include_str!("../migrations/user/002_saved_ninja_builds.sql"),
            ),
            (
                3,
                include_str!("../migrations/user/003_saved_formations.sql"),
            ),
        ] {
            raw.execute_batch(sql)?;
            raw.execute(
                "INSERT INTO user_migrations VALUES (?1, ?2)",
                rusqlite::params![version, sql],
            )?;
        }
        raw.execute(
            "INSERT INTO saved_formations(name,created_at,updated_at) VALUES ('Old','a','a')",
            [],
        )?;
        raw.execute("INSERT INTO saved_formation_members VALUES (1, 6, 2, 'ninja:natsu_dragneel', 'NONE', 'BASE')", [])?;
    }
    let db = SqliteUserData::open(&path)?;
    let old = &saved_formations(&db)[0];
    // Nothing else is known about it: the counter goes above every identity present.
    assert_eq!(old.formation.main, MainBuild::default());
    assert_eq!(old.formation.next_member_id, 7);
    assert_eq!(
        old.formation.members[2].as_ref().unwrap().member_id,
        FormationMemberId(6)
    );
    Ok(())
}
