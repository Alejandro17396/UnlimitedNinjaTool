//! Collections / Generation Pools in SQLite: the adapter against temporary databases only (the
//! user's real files are never opened) and against the in-memory reference implementation.
use application::{AppResult, user_data::*};
use domain::*;
use persistence::SqliteUserData;
use rusqlite::Connection;

const T0: &str = "2026-10-05T10:00:00Z";
const T1: &str = "2026-10-05T11:00:00Z";
const T2: &str = "2026-10-05T12:00:00Z";

fn set(id: &str, policy: StagePolicy) -> CollectionMember {
    CollectionMember {
        content_id: ContentId(id.into()),
        stage_policy: Some(policy),
    }
}
fn exact(id: &str, stage: &str) -> CollectionMember {
    set(
        id,
        StagePolicy::ExactStage {
            stage: Stage(stage.into()),
        },
    )
}
fn all(id: &str) -> CollectionMember {
    set(id, StagePolicy::AllRegisteredStages)
}
fn ninja(id: &str) -> CollectionMember {
    CollectionMember {
        content_id: ContentId(id.into()),
        stage_policy: None,
    }
}
fn count(raw: &Connection, table: &str) -> i64 {
    raw.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

#[test]
fn collections_survive_reopening_with_members_policies_and_order() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    let (equipment, ninjas) = {
        let mut db = SqliteUserData::open(&path)?;
        let equipment = db.create_collection(CollectionDomain::Equipment, "Current", T0)?;
        db.put_member(equipment.id, &exact("equipment_set:izanami", "R1"), T1)?;
        db.put_member(equipment.id, &all("equipment_set:iron_will"), T1)?;
        // UNSPECIFIED is a real stage label, stored and read back as written.
        db.put_member(
            equipment.id,
            &exact("equipment_set:senju", "UNSPECIFIED"),
            T1,
        )?;
        let ninjas = db.create_collection(CollectionDomain::Ninja, "Tank", T0)?;
        db.put_member(ninjas.id, &ninja("ninja:natsu_dragneel"), T1)?;
        (equipment.id, ninjas.id)
    };
    let db = SqliteUserData::open(&path)?;
    let equipment = db.get_collection(equipment)?.unwrap();
    assert_eq!(equipment.domain, CollectionDomain::Equipment);
    assert_eq!(equipment.name, "Current");
    assert_eq!(
        equipment.members,
        [
            exact("equipment_set:izanami", "R1"),
            all("equipment_set:iron_will"),
            exact("equipment_set:senju", "UNSPECIFIED"),
        ],
        "members come back in the order they were added with their exact policy"
    );
    assert_eq!(equipment.updated_at, T1);
    let ninjas = db.get_collection(ninjas)?.unwrap();
    assert_eq!(ninjas.members, [ninja("ninja:natsu_dragneel")]);
    assert_eq!(db.list_collections(None)?.len(), 2);
    assert_eq!(
        db.list_collections(Some(CollectionDomain::Ninja))?[0].name,
        "Tank"
    );
    Ok(())
}

#[test]
fn names_are_unique_per_domain_ignoring_case_and_unicode_form() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let owned = db.create_collection(CollectionDomain::Ninja, "  Owned ", T0)?;
    assert_eq!(owned.name, "Owned", "trimmed, capitalization kept");
    // The same name in another domain is a different Collection.
    db.create_collection(CollectionDomain::Equipment, "Owned", T0)?;
    db.create_collection(CollectionDomain::Accessory, "owned", T0)?;
    for same in ["owned", "OWNED", " Owned"] {
        let error = db
            .create_collection(CollectionDomain::Ninja, same, T1)
            .unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<UserDataError>(),
                Some(UserDataError::DuplicateCollectionName(_))
            ),
            "{same}: {error}"
        );
    }
    // Accents are significant; composed and decomposed forms are one name.
    db.create_collection(CollectionDomain::Ninja, "Da\u{f1}o", T1)?;
    db.create_collection(CollectionDomain::Ninja, "Dano", T1)?;
    let accent = db.create_collection(CollectionDomain::Ninja, "Caf\u{e9}", T1)?;
    assert!(
        db.create_collection(CollectionDomain::Ninja, "Cafe\u{301}", T1)
            .is_err()
    );
    // Renaming keeps the identity and may only change the capitalization of the own name.
    let renamed = db.rename_collection(accent.id, "CAF\u{c9}", T2)?;
    assert_eq!(renamed.id, accent.id);
    assert_eq!(renamed.name, "CAF\u{c9}");
    assert!(db.rename_collection(accent.id, "owned", T2).is_err());
    assert_eq!(db.get_collection(accent.id)?.unwrap().name, "CAF\u{c9}");
    Ok(())
}

#[test]
fn rename_keeps_identity_and_members_and_delete_removes_only_that_collection() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let a = db.create_collection(CollectionDomain::Equipment, "A", T0)?;
    let b = db.create_collection(CollectionDomain::Equipment, "B", T0)?;
    // One set may belong to several Collections, each with its own policy.
    db.put_member(a.id, &all("equipment_set:izanami"), T1)?;
    db.put_member(b.id, &exact("equipment_set:izanami", "R2"), T1)?;
    let renamed = db.rename_collection(a.id, "Alpha", T2)?;
    assert_eq!((renamed.id, renamed.members.len()), (a.id, 1));
    db.delete_collection(a.id)?;
    assert!(db.get_collection(a.id)?.is_none());
    assert_eq!(
        db.get_collection(b.id)?.unwrap().members,
        [exact("equipment_set:izanami", "R2")]
    );
    assert!(matches!(
        db.delete_collection(a.id)
            .unwrap_err()
            .downcast_ref::<UserDataError>(),
        Some(UserDataError::CollectionNotFound(_))
    ));
    Ok(())
}

#[test]
fn adding_is_idempotent_and_changing_a_policy_replaces_it() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let c = db.create_collection(CollectionDomain::Accessory, "CC", T0)?;
    let first = db.put_member(c.id, &all("accessory_set:guren"), T1)?;
    assert_eq!((first.members.len(), first.updated_at.as_str()), (1, T1));
    let again = db.put_member(c.id, &all("accessory_set:guren"), T2)?;
    assert_eq!(again.members.len(), 1);
    assert_eq!(
        again.updated_at, T1,
        "writing what is stored changes nothing"
    );
    let changed = db.put_member(c.id, &exact("accessory_set:guren", "R1"), T2)?;
    assert_eq!(changed.members, [exact("accessory_set:guren", "R1")]);
    assert_eq!(changed.updated_at, T2);
    let removed = db.remove_member(c.id, &ContentId("accessory_set:guren".into()), T2)?;
    assert!(removed.members.is_empty());
    assert!(matches!(
        db.remove_member(c.id, &ContentId("accessory_set:guren".into()), T2)
            .unwrap_err()
            .downcast_ref::<UserDataError>(),
        Some(UserDataError::CollectionMemberNotFound(..))
    ));
    Ok(())
}

#[test]
fn a_member_must_have_the_shape_of_its_domain() -> AppResult<()> {
    let mut db = SqliteUserData::in_memory()?;
    let ninjas = db.create_collection(CollectionDomain::Ninja, "N", T0)?;
    let sets = db.create_collection(CollectionDomain::Equipment, "E", T0)?;
    for (id, member) in [
        (ninjas.id, all("ninja:natsu_dragneel")),
        (sets.id, ninja("equipment_set:izanami")),
        (sets.id, exact("equipment_set:izanami", "  ")),
    ] {
        let error = db.put_member(id, &member, T1).unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<UserDataError>(),
                Some(UserDataError::InvalidCollection(_))
            ),
            "{error}"
        );
    }
    assert!(db.get_collection(ninjas.id)?.unwrap().members.is_empty());
    assert!(db.get_collection(sets.id)?.unwrap().members.is_empty());
    // A member the catalogue may not know is stored all the same: storage never drops it.
    db.put_member(sets.id, &all("equipment_set:not_in_any_catalogue"), T1)?;
    assert_eq!(db.get_collection(sets.id)?.unwrap().members.len(), 1);
    Ok(())
}

#[test]
fn collections_hold_no_reference_to_the_catalogue() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    drop(SqliteUserData::open(&path)?);
    let raw = Connection::open(&path)?;
    assert_eq!(count(&raw, "pragma_foreign_key_list('collections')"), 0);
    let targets: Vec<String> = raw
        .prepare("SELECT \"table\" FROM pragma_foreign_key_list('collection_members')")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    assert_eq!(targets, ["collections"]);
    Ok(())
}

#[test]
fn migration_005_leaves_saved_loadouts_ninja_builds_and_formations_untouched() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("user-data.sqlite");
    {
        // A database exactly as Saved Formations left it: migrations 001 to 004 with saved data.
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
            (
                4,
                include_str!("../migrations/user/004_formation_member_counter.sql"),
            ),
        ] {
            raw.execute_batch(sql)?;
            raw.execute(
                "INSERT INTO user_migrations VALUES (?1, ?2)",
                rusqlite::params![version, sql],
            )?;
        }
        raw.execute(
            "INSERT INTO saved_equipment_loadouts(name,created_at,updated_at) VALUES ('Old','a','a')",
            [],
        )?;
        raw.execute(
            "INSERT INTO saved_equipment_loadout_slots VALUES (1,'armor','equipment_set:izanami','equipment_piece:izanami_armor','R1')",
            [],
        )?;
        raw.execute(
            "INSERT INTO saved_ninja_builds(name,created_at,updated_at,character_id,nature,awakening_stage)
             VALUES ('Build','a','a','ninja:natsu_dragneel','NONE','BASE')",
            [],
        )?;
        raw.execute(
            "INSERT INTO saved_formations(name,created_at,updated_at) VALUES ('Formation','a','a')",
            [],
        )?;
    }
    let mut db = SqliteUserData::open(&path)?;
    let saved: Vec<SavedEquipmentLoadout> = SavedLoadoutRepository::list(&db)?;
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].name, "Old");
    assert_eq!(db.list_builds()?.len(), 1);
    assert_eq!(db.list_formations()?.len(), 1);
    assert!(db.list_collections(None)?.is_empty());
    db.create_collection(CollectionDomain::Ninja, "Owned", T0)?;
    drop(db);
    let raw = Connection::open(&path)?;
    let history: Vec<i64> = raw
        .prepare("SELECT version FROM user_migrations ORDER BY version")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    assert_eq!(history, [1, 2, 3, 4, 5, 6, 7]);
    // Reopening applies nothing twice and keeps everything.
    drop(SqliteUserData::open(&path)?);
    assert_eq!(count(&raw, "user_migrations"), 7);
    assert_eq!(count(&raw, "collections"), 1);
    assert_eq!(count(&raw, "saved_equipment_loadouts"), 1);
    assert_eq!(count(&raw, "saved_ninja_builds"), 1);
    assert_eq!(count(&raw, "saved_formations"), 1);
    Ok(())
}

/// The same script against both adapters: the in-memory implementation is the reference the
/// application tests rely on, so the two must agree on every observable result.
#[test]
fn contract_matches_the_in_memory_reference_implementation() -> AppResult<()> {
    fn script<R: CollectionRepository>(repo: &mut R) -> Vec<String> {
        let mut log = vec![];
        let mut note = |label: &str, result: AppResult<Collection>| {
            log.push(match result {
                Ok(c) => format!(
                    "{label}: {} {:?} {} {} {:?}",
                    c.id, c.domain, c.name, c.updated_at, c.members
                ),
                Err(e) => format!("{label}: ERROR {e}"),
            })
        };
        let a = repo.create_collection(CollectionDomain::Equipment, "Alpha", T0);
        let id = a.as_ref().unwrap().id;
        note("create", a);
        note(
            "dup",
            repo.create_collection(CollectionDomain::Equipment, "ALPHA", T0),
        );
        note(
            "other domain",
            repo.create_collection(CollectionDomain::Accessory, "alpha", T0),
        );
        note(
            "add",
            repo.put_member(id, &all("equipment_set:izanami"), T1),
        );
        note(
            "again",
            repo.put_member(id, &all("equipment_set:izanami"), T2),
        );
        note(
            "policy",
            repo.put_member(id, &exact("equipment_set:izanami", "R1"), T2),
        );
        note("bad shape", repo.put_member(id, &ninja("x"), T2));
        note(
            "remove",
            repo.remove_member(id, &ContentId("equipment_set:izanami".into()), T2),
        );
        note(
            "remove missing",
            repo.remove_member(id, &ContentId("equipment_set:izanami".into()), T2),
        );
        note("rename", repo.rename_collection(id, "Beta", T2));
        note(
            "missing collection",
            repo.put_member(CollectionId(99), &all("equipment_set:izanami"), T2),
        );
        log.push(format!("list: {:?}", repo.list_collections(None).unwrap()));
        repo.delete_collection(id).unwrap();
        log.push(format!(
            "after delete: {:?}",
            repo.list_collections(Some(CollectionDomain::Equipment))
                .unwrap()
        ));
        log
    }
    let mut sqlite = SqliteUserData::in_memory()?;
    let mut memory = InMemoryUserData::default();
    assert_eq!(script(&mut sqlite), script(&mut memory));
    Ok(())
}
