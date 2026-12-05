//! M5E: user data (`user-data.sqlite`) versus the reference catalogue (`catalogue.sqlite`). These
//! tests run the real desktop open/repair path and the catalogue replacement the pack updates use,
//! and prove that neither can reach the user's loadouts. Temporary directories only.
use super::*;
use application::{
    desktop::reference_catalogue,
    saved_formations,
    saved_loadouts::{self, SavedLoadoutDto},
    saved_ninja_builds,
    user_data::{SavedFormationRepository, SavedLoadoutRepository, SavedNinjaBuildRepository},
};
use domain::{
    FormationMember, FormationMemberId, ManualAccessoryLoadout, ManualEquipmentLoadout,
    ManualFormation, ManualNinjaBuild, SavedFormationId, SavedNinjaBuildId,
};
use serde_json::json;

const T0: &str = "2026-09-30T10:00:00Z";

fn equipment(set: &str, stage: &str) -> ManualEquipmentLoadout {
    let mut v = json!({});
    for slot in ["armor", "headband", "cloak", "boots", "belt"] {
        v[slot] = json!({"set_id": format!("equipment_set:{set}"),
            "piece_id": format!("equipment_piece:{set}_{slot}"), "stage": stage});
    }
    serde_json::from_value(v).unwrap()
}
fn accessory(set: &str, stage: &str) -> ManualAccessoryLoadout {
    let mut v = json!({});
    for slot in ["headband", "necklace", "pendant", "amulet"] {
        v[slot] = json!({"set_id": format!("accessory_set:{set}"),
            "piece_id": format!("accessory_piece:{set}_{slot}"), "stage": stage});
    }
    serde_json::from_value(v).unwrap()
}
/// Creates a user-data file with one loadout per set/kind and closes it again.
fn seed_user_data(path: &Path) {
    let mut db = open_user_data(path).unwrap();
    for (name, set, stage) in [
        ("Izanami", "izanami", "R1"),
        ("Yin-Yang", "yin_yang", "BASE"),
    ] {
        SavedLoadoutRepository::<ManualEquipmentLoadout>::create(
            &mut db,
            name,
            &equipment(set, stage),
            T0,
        )
        .unwrap();
    }
    SavedLoadoutRepository::<ManualAccessoryLoadout>::create(
        &mut db,
        "Guren",
        &accessory("guren", "BASE"),
        T0,
    )
    .unwrap();
}
fn statuses(user: &SqliteUserData, catalogue: &SqliteCatalogue) -> Vec<(String, &'static str)> {
    let mut all: Vec<SavedLoadoutDto> =
        saved_loadouts::list::<ManualEquipmentLoadout>(user, catalogue, None).unwrap();
    all.extend(saved_loadouts::list::<ManualAccessoryLoadout>(user, catalogue, None).unwrap());
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all.into_iter().map(|d| (d.name, d.status)).collect()
}
fn table_names(path: &Path) -> Vec<String> {
    let connection = rusqlite::Connection::open(path).unwrap();
    let mut stmt = connection
        .prepare("SELECT name FROM sqlite_master WHERE type='table'")
        .unwrap();
    stmt.query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}
fn frozen_05_pack() -> ValidatedCatalogue {
    let frozen: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/reference-0.5.0.json")).unwrap();
    ValidatedCatalogue::new(
        PackInfo {
            id: "unlimited-ninja-reference".into(),
            version: "0.5.0".into(),
        },
        frozen["documents"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.to_string())
            .collect(),
        frozen["stats"].to_string(),
        parse_assets(&frozen["assets"].to_string()).unwrap(),
    )
    .unwrap()
}

/// The catalogue repair, its backup and the full-catalogue import never touch the user file.
#[test]
fn user_data_survives_the_real_catalogue_repair_and_the_backup_excludes_it() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let catalogue_path = dir.path().join("catalogue.sqlite");
    let user_path = dir.path().join("user-data.sqlite");
    let mut old = SqliteCatalogue::open(&catalogue_path)?;
    import_catalogue(&mut old, &frozen_05_pack())?;
    drop(old);
    seed_user_data(&user_path);
    let before = std::fs::read(&user_path)?;
    // Startup upgrades 0.5.0 -> 0.6.0 with a backup, exactly as on the user's machine.
    let catalogue = open_catalogue(&catalogue_path).unwrap();
    assert_eq!(catalogue.snapshot()?.unwrap().info.version, "0.6.0");
    assert_eq!(
        std::fs::read(&user_path)?,
        before,
        "the upgrade never opens or rewrites user-data.sqlite"
    );
    // The backup is a catalogue backup only: no user table, no copy of the loadouts.
    let backups: Vec<_> = std::fs::read_dir(dir.path())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("catalogue-before-")
        })
        .collect();
    assert_eq!(backups.len(), 1);
    for file in [&backups[0], &catalogue_path] {
        let names = table_names(file);
        assert!(
            names
                .iter()
                .all(|n| !n.starts_with("saved_") && !n.starts_with("user_")),
            "{file:?}: {names:?}"
        );
    }
    // The loadouts are all still there and resolve against the upgraded catalogue.
    let user = open_user_data(&user_path).unwrap();
    assert_eq!(
        statuses(&user, &catalogue),
        [
            ("Guren".to_string(), "READY"),
            ("Izanami".to_string(), "READY"),
            ("Yin-Yang".to_string(), "READY")
        ]
    );
    Ok(())
}
/// A future pack (0.6 -> 0.7) replaces the whole catalogue transactionally. Loadouts that lose
/// their references are kept and flagged; nothing is deleted or rewritten, and they recover when
/// the references come back.
#[test]
fn a_replaced_catalogue_flags_stale_loadouts_but_never_deletes_or_rewrites_them() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let user_path = dir.path().join("user-data.sqlite");
    let mut catalogue = SqliteCatalogue::in_memory()?;
    let reference = reference_catalogue()?;
    import_catalogue(&mut catalogue, &reference)?;
    seed_user_data(&user_path);
    let before = std::fs::read(&user_path)?;
    let user = open_user_data(&user_path).unwrap();
    // 0.7.0 without Yin-Yang (document 3) and with a different pack version.
    let mut documents = reference.documents().to_vec();
    documents.remove(3);
    let next = ValidatedCatalogue::new(
        PackInfo {
            id: "unlimited-ninja-reference".into(),
            version: "0.7.0".into(),
        },
        documents,
        reference.stats_json().into(),
        Default::default(),
    )?;
    import_catalogue(&mut catalogue, &next)?;
    assert_eq!(catalogue.snapshot()?.unwrap().info.version, "0.7.0");
    assert_eq!(
        statuses(&user, &catalogue),
        [
            ("Guren".to_string(), "READY"),
            ("Izanami".to_string(), "READY"),
            ("Yin-Yang".to_string(), "NEEDS_ATTENTION")
        ]
    );
    let stale = &saved_loadouts::list::<ManualEquipmentLoadout>(&user, &catalogue, Some("yin"))?[0];
    assert!(!stale.can_apply);
    assert_eq!(stale.equipped, 5, "still inspectable exactly as saved");
    assert_eq!(stale.slots[1].issue.as_ref().unwrap().code, "UNKNOWN_SET");
    // Rebuilding the user file from listing did not rewrite anything.
    drop(user);
    assert_eq!(std::fs::read(&user_path)?, before);
    // A custom pack with another identity behaves the same way, then everything recovers.
    let custom = ValidatedCatalogue::new(
        PackInfo {
            id: "custom".into(),
            version: "1".into(),
        },
        reference.documents()[..1].to_vec(),
        reference.stats_json().into(),
        Default::default(),
    )?;
    import_catalogue(&mut catalogue, &custom)?;
    let user = open_user_data(&user_path).unwrap();
    assert!(
        statuses(&user, &catalogue)
            .iter()
            .all(|(_, s)| *s == "NEEDS_ATTENTION")
    );
    import_catalogue(&mut catalogue, &reference)?;
    assert!(
        statuses(&user, &catalogue)
            .iter()
            .all(|(_, s)| *s == "READY")
    );
    drop(user);
    assert_eq!(std::fs::read(&user_path)?, before);
    Ok(())
}
#[test]
fn opening_the_catalogue_never_creates_or_reads_user_data() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let catalogue_path = dir.path().join("catalogue.sqlite");
    drop(open_catalogue(&catalogue_path).unwrap());
    assert!(!dir.path().join("user-data.sqlite").exists());
    // And user data opens on its own, creating only its own file.
    drop(open_user_data(&dir.path().join("user-data.sqlite")).unwrap());
    assert!(dir.path().join("user-data.sqlite").exists());
    Ok(())
}
#[test]
fn user_data_failure_is_isolated_reported_and_never_overwritten() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let user_path = dir.path().join("user-data.sqlite");
    std::fs::write(&user_path, b"invalid SQLite")?;
    assert_eq!(
        open_user_data(&user_path).err().unwrap().code,
        "INVALID_DATA"
    );
    assert_eq!(std::fs::read(&user_path)?, b"invalid SQLite");
    // The catalogue is unaffected by it.
    assert_eq!(
        open_catalogue(&dir.path().join("catalogue.sqlite"))
            .unwrap()
            .list()?
            .len(),
        11
    );
    // A failed user-data state crosses the command boundary as a renderable error.
    let state = UserDataState::new(Err(ApiError::unavailable("offline")));
    let catalogue = DesktopState::new(Ok(
        open_catalogue(&dir.path().join("catalogue.sqlite")).unwrap()
    ));
    let result = tauri::async_runtime::block_on(saved(catalogue, state, |c, u| {
        saved_loadouts::list::<ManualEquipmentLoadout>(&*u, c, None)
    }));
    assert_eq!(result.unwrap_err().code, "DATABASE_UNAVAILABLE");
    Ok(())
}
#[test]
fn saved_loadout_failures_keep_their_own_codes_across_the_command_boundary() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let catalogue = DesktopState::new(Ok(
        open_catalogue(&dir.path().join("catalogue.sqlite")).unwrap()
    ));
    let user = UserDataState::new(Ok(
        open_user_data(&dir.path().join("user-data.sqlite")).unwrap()
    ));
    let run = |work: fn(&SqliteCatalogue, &mut SqliteUserData) -> AppResult<()>| {
        tauri::async_runtime::block_on(saved(catalogue.clone(), user.clone(), work))
            .unwrap_err()
            .code
    };
    assert_eq!(
        run(|c, u| saved_loadouts::create::<ManualEquipmentLoadout>(
            u,
            c,
            "x",
            &ManualEquipmentLoadout::default(),
            T0
        )
        .map(|_| ())),
        "EMPTY_LOADOUT"
    );
    assert_eq!(
        run(|c, u| saved_loadouts::create::<ManualEquipmentLoadout>(
            u,
            c,
            "  ",
            &equipment("izanami", "BASE"),
            T0
        )
        .map(|_| ())),
        "INVALID_NAME"
    );
    assert_eq!(
        run(|c, u| saved_loadouts::create::<ManualEquipmentLoadout>(
            u,
            c,
            "Stale",
            &equipment("iron_will", "R1"),
            T0
        )
        .map(|_| ())),
        "INVALID_LOADOUT"
    );
    assert_eq!(
        run(
            |c, u| saved_loadouts::get::<ManualEquipmentLoadout>(u, c, SavedLoadoutId(7))
                .map(|_| ())
        ),
        "NOT_FOUND"
    );
    // A stale stored loadout reports NEEDS_ATTENTION when applied.
    let id = tauri::async_runtime::block_on(saved(catalogue.clone(), user.clone(), |_, u| {
        SavedLoadoutRepository::<ManualEquipmentLoadout>::create(
            u,
            "Stale",
            &equipment("iron_will", "R1"),
            T0,
        )
    }))
    .unwrap()
    .id;
    let code =
        tauri::async_runtime::block_on(saved(catalogue.clone(), user.clone(), move |c, u| {
            saved_loadouts::apply::<ManualEquipmentLoadout>(&*u, c, id).map(|_| ())
        }))
        .unwrap_err();
    assert_eq!(code.code, "NEEDS_ATTENTION");
    Ok(())
}

fn ninja_build(ninja: &str, stage: &str, equipment: ManualEquipmentLoadout) -> ManualNinjaBuild {
    ManualNinjaBuild {
        pvp: None,
        profile: serde_json::from_value(json!({
            "character_id": format!("ninja:{ninja}"), "nature": "FIRE", "awakening_stage": stage
        }))
        .unwrap(),
        equipment,
        accessories: accessory("guren", "BASE"),
    }
}
fn good() -> ManualNinjaBuild {
    ninja_build("shodai_hokage", "BASE", equipment("izanami", "BASE"))
}
/// Saved Ninja Builds (M6.1) cross the command boundary with their own actionable codes, and the
/// catalogue replacement and the real repair never reach them (same guarantee as the loadouts).
#[test]
fn saved_ninja_build_failures_keep_their_own_codes_across_the_command_boundary() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let catalogue = DesktopState::new(Ok(
        open_catalogue(&dir.path().join("catalogue.sqlite")).unwrap()
    ));
    let user = UserDataState::new(Ok(
        open_user_data(&dir.path().join("user-data.sqlite")).unwrap()
    ));
    let run = |work: fn(&SqliteCatalogue, &mut SqliteUserData) -> AppResult<()>| {
        tauri::async_runtime::block_on(saved(catalogue.clone(), user.clone(), work))
            .unwrap_err()
            .code
    };
    assert_eq!(
        run(|c, u| saved_ninja_builds::create(u, c, "  ", &good(), T0).map(|_| ())),
        "INVALID_NAME"
    );
    assert_eq!(
        run(|c, u| saved_ninja_builds::create(
            u,
            c,
            "Gone",
            &ninja_build("nobody", "BASE", Default::default()),
            T0
        )
        .map(|_| ())),
        "INVALID_BUILD"
    );
    assert_eq!(
        run(|c, u| saved_ninja_builds::create(
            u,
            c,
            "Stale",
            &ninja_build("shodai_hokage", "AW9", Default::default()),
            T0
        )
        .map(|_| ())),
        "INVALID_BUILD"
    );
    assert_eq!(
        run(|c, u| saved_ninja_builds::get(u, c, SavedNinjaBuildId(7)).map(|_| ())),
        "NOT_FOUND"
    );
    // A stored build that references a missing Ninja reports NEEDS_ATTENTION when loaded.
    let id = tauri::async_runtime::block_on(saved(catalogue.clone(), user.clone(), |_, u| {
        u.create_build(
            "Stale",
            &ninja_build("nobody", "BASE", Default::default()),
            T0,
        )
    }))
    .unwrap()
    .id;
    let error =
        tauri::async_runtime::block_on(saved(catalogue.clone(), user.clone(), move |c, u| {
            saved_ninja_builds::load(&*u, c, id).map(|_| ())
        }))
        .unwrap_err();
    assert_eq!(error.code, "NEEDS_ATTENTION");
    Ok(())
}
#[test]
fn saved_ninja_builds_survive_the_real_repair_and_a_replaced_catalogue() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let catalogue_path = dir.path().join("catalogue.sqlite");
    let user_path = dir.path().join("user-data.sqlite");
    let mut old = SqliteCatalogue::open(&catalogue_path)?;
    import_catalogue(&mut old, &frozen_05_pack())?;
    drop(old);
    {
        let mut db = open_user_data(&user_path).unwrap();
        db.create_build(
            "Shodai",
            &ninja_build("shodai_hokage", "BASE", equipment("izanami", "R1")),
            T0,
        )?;
    }
    let before = std::fs::read(&user_path)?;
    // The 0.5.0 -> 0.6.0 upgrade with its backup never opens the user file.
    let catalogue = open_catalogue(&catalogue_path).unwrap();
    assert_eq!(std::fs::read(&user_path)?, before);
    let user = open_user_data(&user_path).unwrap();
    let listed = saved_ninja_builds::list(&user, &catalogue, None)?;
    assert_eq!((listed.len(), listed[0].status), (1, "READY"));
    // A catalogue without that Ninja keeps the build, flagged, and it recovers with the pack.
    let mut replaced = SqliteCatalogue::in_memory()?;
    let reference = reference_catalogue()?;
    import_catalogue(&mut replaced, &reference)?;
    let custom = ValidatedCatalogue::new(
        PackInfo {
            id: "custom".into(),
            version: "1".into(),
        },
        reference.documents()[..1].to_vec(),
        reference.stats_json().into(),
        Default::default(),
    )?;
    import_catalogue(&mut replaced, &custom)?;
    let flagged = saved_ninja_builds::list(&user, &replaced, None)?;
    assert_eq!(
        (flagged[0].status, flagged[0].can_apply),
        ("NEEDS_ATTENTION", false)
    );
    import_catalogue(&mut replaced, &reference)?;
    assert_eq!(
        saved_ninja_builds::list(&user, &replaced, None)?[0].status,
        "READY"
    );
    drop(user);
    assert_eq!(std::fs::read(&user_path)?, before, "listing never rewrites");
    Ok(())
}

// ---- Formation Builder (M11).

fn formation_of(members: &[(&str, &str)]) -> ManualFormation {
    let mut formation = ManualFormation::default();
    for (slot, (ninja, stage)) in members.iter().enumerate() {
        formation.members[slot] = Some(FormationMember {
            member_id: FormationMemberId(slot as u64 + 1),
            build: ninja_build(ninja, stage, equipment("izanami", "BASE")),
        });
    }
    formation.next_member_id = members.len() as u64 + 1;
    formation
}
/// Saved Formations cross the command boundary with their own actionable codes.
#[test]
fn saved_formation_failures_keep_their_own_codes_across_the_command_boundary() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let catalogue = DesktopState::new(Ok(
        open_catalogue(&dir.path().join("catalogue.sqlite")).unwrap()
    ));
    let snapshots = snapshot::SharedSnapshot::new();
    let user = UserDataState::new(Ok(
        open_user_data(&dir.path().join("user-data.sqlite")).unwrap()
    ));
    let snapshot = snapshots.get(&catalogue).unwrap();
    let run = |work: fn(
        &application::catalogue::CatalogueSnapshot,
        &mut SqliteUserData,
    ) -> AppResult<()>| {
        let snapshot = snapshot.clone();
        user.with(|u| work(&snapshot, u).map_err(ApiError::from_formation))
            .unwrap_err()
            .code
    };
    fn good() -> ManualFormation {
        formation_of(&[("shodai_hokage", "BASE"), ("natsu_dragneel", "AW2")])
    }
    assert_eq!(
        run(
            |s, u| saved_formations::create(u, s, "  ", &ManualFormation::default(), T0)
                .map(|_| ())
        ),
        "INVALID_NAME"
    );
    assert_eq!(
        run(|s, u| saved_formations::create(
            u,
            s,
            "Ghost",
            &formation_of(&[("nobody", "BASE")]),
            T0
        )
        .map(|_| ())),
        "INVALID_FORMATION"
    );
    assert_eq!(
        run(|s, u| saved_formations::create(
            u,
            s,
            "Twice",
            &formation_of(&[("shodai_hokage", "BASE"), ("shodai_hokage", "AW1")]),
            T0
        )
        .map(|_| ())),
        "INVALID_FORMATION"
    );
    assert_eq!(
        run(|s, u| saved_formations::get(u, s, SavedFormationId(7)).map(|_| ())),
        "NOT_FOUND"
    );
    assert_eq!(
        run(|s, u| {
            saved_formations::update(u, s, SavedFormationId(7), &good(), T0).map(|_| ())
        }),
        "NOT_FOUND",
        "Save of a deleted document never creates it again"
    );
    // A stored Formation that names a missing Ninja is kept and reports NEEDS_ATTENTION on load.
    let id = user
        .with(|u| {
            u.create_formation("Stale", &formation_of(&[("nobody", "BASE")]), T0)
                .map_err(ApiError::from_formation)
        })
        .unwrap()
        .id;
    let error = user
        .with(|u| saved_formations::load(&*u, &snapshot, id).map_err(ApiError::from_formation))
        .unwrap_err();
    assert_eq!(error.code, "NEEDS_ATTENTION");
    // The composition errors carry the Formation codes.
    let too_many = application::formation::evaluate(
        &snapshot,
        &formation_of(&[
            ("shodai_hokage", "BASE"),
            ("otsutsuki_jigen", "BASE"),
            ("nobody", "BASE"),
        ]),
    )
    .map_err(ApiError::from_formation)
    .unwrap_err();
    assert_eq!(too_many.code, "INVALID_FORMATION");
    let missing = application::formation::remove_member(&good(), FormationMemberId(99))
        .map_err(ApiError::from_formation)
        .unwrap_err();
    assert_eq!(missing.code, "MEMBER_NOT_FOUND");
    Ok(())
}
/// One catalogue snapshot is shared by every read-only feature, and Formation depends on no
/// Generator state.
#[test]
fn the_catalogue_snapshot_is_read_once_and_shared() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let catalogue = DesktopState::new(Ok(
        open_catalogue(&dir.path().join("catalogue.sqlite")).unwrap()
    ));
    let snapshots = snapshot::SharedSnapshot::new();
    let first = snapshots.get(&catalogue).unwrap();
    let second = snapshots.get(&catalogue).unwrap();
    assert!(std::sync::Arc::ptr_eq(&first, &second));
    // The Generators read the very same one (its active view: no archived definition).
    let generators = generators::GeneratorState::new(snapshots.clone());
    assert!(std::sync::Arc::ptr_eq(
        &snapshots.get_active(&catalogue).unwrap(),
        &generators.snapshot(&catalogue).unwrap()
    ));
    // Evaluating a Formation uses it and never needs a Generator.
    let formation = formation_of(&[("shodai_hokage", "BASE"), ("natsu_dragneel", "AW2")]);
    let evaluation = application::formation::evaluate(&first, &formation)?;
    assert_eq!(evaluation.status, "VALID");
    let expected_members = std::iter::once(formation.main.member().member_id.0)
        .chain(
            formation
                .members_in_order()
                .map(|(_, member)| member.member_id.0),
        )
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(evaluation.members.len(), expected_members.len());
    assert_eq!(
        evaluation
            .members
            .iter()
            .map(|member| member.member_id)
            .collect::<std::collections::BTreeSet<_>>(),
        expected_members,
    );
    Ok(())
}
#[test]
fn saved_formations_survive_the_real_repair_and_a_replaced_catalogue() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let catalogue_path = dir.path().join("catalogue.sqlite");
    let user_path = dir.path().join("user-data.sqlite");
    let mut old = SqliteCatalogue::open(&catalogue_path)?;
    import_catalogue(&mut old, &frozen_05_pack())?;
    drop(old);
    {
        let mut db = open_user_data(&user_path).unwrap();
        db.create_formation(
            "Team",
            &formation_of(&[("shodai_hokage", "BASE"), ("natsu_dragneel", "AW2")]),
            T0,
        )?;
    }
    let before = std::fs::read(&user_path)?;
    // The 0.5.0 -> 0.6.0 upgrade with its backup never opens the user file.
    let catalogue = open_catalogue(&catalogue_path).unwrap();
    assert_eq!(std::fs::read(&user_path)?, before);
    let user = open_user_data(&user_path).unwrap();
    let snapshot = catalogue.snapshot()?.unwrap();
    let listed = saved_formations::list(&user, &snapshot, None)?;
    assert_eq!((listed.len(), listed[0].status), (1, "READY"));
    // A catalogue without those Ninjas keeps the Formation, flagged, and it recovers with the pack.
    let mut replaced = SqliteCatalogue::in_memory()?;
    let reference = reference_catalogue()?;
    import_catalogue(&mut replaced, &reference)?;
    let custom = ValidatedCatalogue::new(
        PackInfo {
            id: "custom".into(),
            version: "1".into(),
        },
        reference.documents()[..1].to_vec(),
        reference.stats_json().into(),
        Default::default(),
    )?;
    import_catalogue(&mut replaced, &custom)?;
    let flagged = saved_formations::list(&user, &replaced.snapshot()?.unwrap(), None)?;
    assert_eq!(
        (flagged[0].status, flagged[0].can_apply),
        ("NEEDS_ATTENTION", false)
    );
    import_catalogue(&mut replaced, &reference)?;
    assert_eq!(
        saved_formations::list(&user, &replaced.snapshot()?.unwrap(), None)?[0].status,
        "READY"
    );
    drop(user);
    assert_eq!(std::fs::read(&user_path)?, before, "listing never rewrites");
    Ok(())
}
