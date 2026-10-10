//! Migration 004 and the runtime write of the catalogue (Game Data Manager Apply): one
//! transaction with an optimistic lock, the definitions' local state (archived), labelled
//! backups, their retention and Restore. `user-data.sqlite` is never touched.
use application::{AppResult, catalogue::*, desktop::reference_catalogue};
use persistence::{RuntimeWriteError, SqliteCatalogue, SqliteUserData, backups};
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path};

const NATSU: &str = "ninja:natsu_dragneel";
fn seed() -> ValidatedCatalogue {
    reference_catalogue().unwrap()
}
fn digest(path: &Path) -> String {
    format!("{:x}", Sha256::digest(std::fs::read(path).unwrap()))
}
fn archived(ids: &[&str]) -> BTreeMap<String, ContentState> {
    ids.iter()
        .map(|id| {
            (
                (*id).to_owned(),
                ContentState {
                    archived: true,
                    archived_at: Some("2026-10-06T00:00:00Z".into()),
                    modified_at: None,
                },
            )
        })
        .collect()
}
/// The seed with Natsu renamed.
fn renamed(name: &str) -> ValidatedCatalogue {
    let seed = seed();
    let documents = seed
        .documents()
        .iter()
        .map(|d| {
            if d.contains(&format!("\"id\": \"{NATSU}\""))
                || d.contains(&format!("\"id\":\"{NATSU}\""))
            {
                let mut v: serde_json::Value = serde_json::from_str(d).unwrap();
                v["name"] = serde_json::json!(name);
                serde_json::to_string_pretty(&v).unwrap()
            } else {
                d.clone()
            }
        })
        .collect();
    ValidatedCatalogue::new(
        seed.info().clone(),
        documents,
        seed.stats_json().into(),
        seed.snapshot().assets.clone(),
    )
    .unwrap()
}
fn fresh(dir: &Path) -> SqliteCatalogue {
    let mut repo = SqliteCatalogue::open(&dir.join("catalogue.sqlite")).unwrap();
    import_catalogue(&mut repo, &seed()).unwrap();
    repo
}
fn natsu_name(repo: &SqliteCatalogue) -> String {
    repo.get_content(&domain::ContentId(NATSU.into()))
        .unwrap()
        .map(|c| entry(&c).name)
        .unwrap()
}

#[test]
fn migration_004_adds_the_state_table_and_changes_nothing_else() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    drop(fresh(dir.path()));
    // A profile as the previous version left it: migrations 001-003, revision 1.
    let connection = Connection::open(&path)?;
    connection.execute_batch(
        "DROP TABLE catalogue_package_receipts; DROP TABLE catalogue_content_state; DELETE FROM catalogue_migrations WHERE version >= 4;",
    )?;
    let documents: Vec<String> = {
        let mut stmt =
            connection.prepare("SELECT document FROM catalogue_content ORDER BY position")?;
        stmt.query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?
    };
    drop(connection);
    let repo = SqliteCatalogue::open(&path)?;
    assert_eq!(
        repo.catalogue_revision()?,
        1,
        "the migration is not a new revision"
    );
    let stored = repo.stored_catalogue()?.unwrap();
    assert_eq!(stored.documents, documents);
    assert!(stored.states.is_empty());
    assert!(repo.snapshot()?.unwrap().archived.is_empty());
    let versions: i64 = Connection::open(&path)?.query_row(
        "SELECT MAX(version) FROM catalogue_migrations",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(versions, 5);
    Ok(())
}

#[test]
fn a_runtime_write_is_one_locked_transaction_and_exactly_the_next_revision() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let mut repo = fresh(dir.path());
    let user_path = dir.path().join("user-data.sqlite");
    drop(SqliteUserData::open(&user_path)?);
    let user_before = digest(&user_path);
    assert_eq!(repo.catalogue_revision()?, 1);
    // Prepared on revision 0: refused, nothing written.
    let error = repo
        .write_runtime(0, &renamed("Stale"), &BTreeMap::new())
        .unwrap_err();
    assert_eq!(
        error.downcast_ref::<RuntimeWriteError>(),
        Some(&RuntimeWriteError::Stale {
            expected: 0,
            current: 1
        })
    );
    assert_eq!(repo.catalogue_revision()?, 1);
    assert_ne!(natsu_name(&repo), "Stale");
    // Nothing would change: refused, no revision.
    let error = repo
        .write_runtime(1, &seed(), &BTreeMap::new())
        .unwrap_err();
    assert_eq!(
        error.downcast_ref::<RuntimeWriteError>(),
        Some(&RuntimeWriteError::Unchanged)
    );
    assert_eq!(repo.catalogue_revision()?, 1);
    // A real change: exactly the next revision, read back as stored.
    assert_eq!(
        repo.write_runtime(1, &renamed("Natsu II"), &BTreeMap::new())?,
        2
    );
    assert_eq!(repo.catalogue_revision()?, 2);
    assert_eq!(natsu_name(&repo), "Natsu II");
    assert_eq!(repo.snapshot()?.unwrap().revision, 2);
    // Archiving alone is a change of the effective catalogue (revision 3); a timestamp alone is not.
    assert_eq!(
        repo.write_runtime(2, &renamed("Natsu II"), &archived(&[NATSU]))?,
        3
    );
    let snapshot = repo.snapshot()?.unwrap();
    assert!(snapshot.archived.contains(NATSU));
    assert!(
        snapshot.contents.iter().any(|c| entry(c).id.0 == NATSU),
        "still stored"
    );
    let mut touched = archived(&[NATSU]);
    touched.get_mut(NATSU).unwrap().modified_at = Some("2026-10-07T00:00:00Z".into());
    let error = repo
        .write_runtime(3, &renamed("Natsu II"), &touched)
        .unwrap_err();
    assert_eq!(
        error.downcast_ref::<RuntimeWriteError>(),
        Some(&RuntimeWriteError::Unchanged)
    );
    // Unarchive: revision 4. Monotonic: 1, 2, 3, 4.
    assert_eq!(
        repo.write_runtime(3, &renamed("Natsu II"), &BTreeMap::new())?,
        4
    );
    assert!(repo.snapshot()?.unwrap().archived.is_empty());
    assert_eq!(digest(&user_path), user_before, "user data untouched");
    Ok(())
}

#[test]
fn a_failing_write_rolls_back_everything() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = fresh(dir.path());
    let before = repo.stored_catalogue()?.unwrap();
    // The store fails halfway (after the content rows were replaced).
    let side = Connection::open(&path)?;
    side.execute_batch("CREATE TRIGGER fail_state BEFORE INSERT ON catalogue_content_state BEGIN SELECT RAISE(ABORT, 'injected state failure'); END;")?;
    let error = repo
        .write_runtime(1, &renamed("Never"), &archived(&[NATSU]))
        .unwrap_err();
    assert!(error.to_string().contains("injected state failure"));
    let after = repo.stored_catalogue()?.unwrap();
    assert_eq!(after.revision, 1);
    assert_eq!(after.documents, before.documents);
    assert_eq!(after.assets, before.assets);
    assert!(after.states.is_empty());
    side.execute_batch("DROP TRIGGER fail_state")?;
    Ok(())
}

#[test]
fn archive_state_survives_package_updates_and_goes_with_its_definition() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let mut repo = fresh(dir.path());
    repo.write_runtime(1, &seed(), &archived(&[NATSU]))?;
    // A package update rewrites every row: the state of the IDs that remain is kept.
    repo.apply_package(&renamed("From package"))?;
    assert!(repo.snapshot()?.unwrap().archived.contains(NATSU));
    // A catalogue without the definition drops its state in the same transaction.
    let seed = seed();
    let without = ValidatedCatalogue::new(
        seed.info().clone(),
        seed.documents()
            .iter()
            .filter(|d| !d.contains(NATSU))
            .cloned()
            .collect(),
        seed.stats_json().into(),
        domain::AssetManifest::default(),
    )?;
    import_catalogue(&mut repo, &without)?;
    assert!(repo.stored_catalogue()?.unwrap().states.is_empty());
    Ok(())
}

#[test]
fn labelled_backups_are_listed_located_and_retained() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let repo = fresh(dir.path());
    let runtime = dir.path().join("backups");
    std::fs::create_dir_all(&runtime)?;
    let label = persistence::BackupLabel {
        operation: "EDIT".into(),
        content_id: Some(NATSU.into()),
        content_name: Some("Natsu Dragneel".into()),
    };
    let backup = repo.backup_labelled(&runtime, "edit", Some(&label))?;
    let name = backup.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with("catalogue-before-edit-r1-"), "{name}");
    // The backup is a consistent catalogue at the revision it names.
    let copy = SqliteCatalogue::open(&backup)?;
    assert_eq!(copy.catalogue_revision()?, 1);
    drop(copy);
    // An unlabelled backup in the data folder (packages, repairs) is listed too, as legacy.
    let legacy = repo.backup_with_reason(dir.path(), "package")?;
    let list = backups::list(&runtime, dir.path())?;
    assert_eq!(list.len(), 2);
    let listed = list.iter().find(|b| b.file_name == name).unwrap();
    assert_eq!(listed.reason, "edit");
    assert_eq!(listed.revision, Some(1));
    assert_eq!(listed.operation.as_deref(), Some("EDIT"));
    assert_eq!(listed.content_id.as_deref(), Some(NATSU));
    assert!(!listed.legacy && listed.size > 0);
    assert!(listed.created_at.starts_with("20") && listed.created_at.ends_with('Z'));
    assert!(list.iter().any(|b| b.legacy && b.reason == "package"));
    // Only a backup's plain file name locates a backup.
    assert_eq!(backups::locate(&runtime, dir.path(), &name)?, backup);
    assert!(
        backups::locate(
            &runtime,
            dir.path(),
            legacy.file_name().unwrap().to_str().unwrap()
        )
        .is_ok()
    );
    for bad in [
        "../catalogue.sqlite",
        "catalogue.sqlite",
        "user-data.sqlite",
        "..\\x.sqlite",
    ] {
        assert!(backups::locate(&runtime, dir.path(), bad).is_err(), "{bad}");
    }
    // Retention: the newest backups are kept, protected ones are never removed, legacy ones are
    // never touched.
    for n in 0..14 {
        let file = runtime.join(format!(
            "catalogue-before-edit-r{n}-20200101T0000{n:02}-x.sqlite"
        ));
        std::fs::write(&file, b"old")?;
    }
    let protected = runtime.join("catalogue-before-edit-r0-20200101T000000-x.sqlite");
    let removed = backups::prune(&runtime, std::slice::from_ref(&protected))?;
    let left = backups::list(&runtime, Path::new("missing"))?;
    assert_eq!(
        left.len(),
        backups::KEEP_RECENT + 1,
        "the ten newest plus the protected one"
    );
    assert!(
        left.iter().any(|b| b.file_name == name),
        "the newest is kept"
    );
    assert!(protected.exists());
    assert_eq!(removed.len(), 15 - left.len());
    assert!(legacy.exists());
    Ok(())
}

#[test]
fn restore_brings_back_a_backup_as_the_next_revision_and_leaves_the_backup_and_user_data()
-> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let mut repo = fresh(dir.path());
    let user_path = dir.path().join("user-data.sqlite");
    drop(SqliteUserData::open(&user_path)?);
    let user_before = digest(&user_path);
    let runtime = dir.path().join("backups");
    std::fs::create_dir_all(&runtime)?;
    let original = repo.stored_catalogue()?.unwrap();
    let backup = repo.backup_with_reason(&runtime, "edit")?;
    let backup_digest = digest(&backup);
    repo.write_runtime(1, &renamed("Changed"), &archived(&[NATSU]))?;
    assert_eq!(repo.catalogue_revision()?, 2);
    // Restore: revision 3 (never back to 1), the content of revision 1, no archived state.
    assert_eq!(repo.restore_from(&backup, dir.path())?, 3);
    let restored = repo.stored_catalogue()?.unwrap();
    assert_eq!(restored.revision, 3);
    assert_eq!(restored.documents, original.documents);
    assert_eq!(restored.assets, original.assets);
    assert!(restored.states.is_empty());
    assert_eq!(natsu_name(&repo), "Natsu Dragneel");
    assert_eq!(
        digest(&backup),
        backup_digest,
        "the backup itself is never modified"
    );
    assert_eq!(digest(&user_path), user_before, "user data untouched");
    // A backup from before migrations 003/004 (an older version's backup) restores and is migrated.
    let old = dir.path().join("catalogue-before-package-old.sqlite");
    {
        let mut legacy = SqliteCatalogue::open(&old)?;
        import_catalogue(&mut legacy, &renamed("Legacy"))?;
    }
    Connection::open(&old)?.execute_batch(
        "DROP TABLE catalogue_package_receipts; DROP TABLE catalogue_content_state; DROP TABLE catalogue_revision; DELETE FROM catalogue_migrations WHERE version >= 3;",
    )?;
    assert_eq!(repo.restore_from(&old, dir.path())?, 4);
    assert_eq!(natsu_name(&repo), "Legacy");
    // A file that is not a valid catalogue is refused and changes nothing.
    let junk = dir.path().join("catalogue-before-junk.sqlite");
    std::fs::write(&junk, b"not sqlite")?;
    assert!(repo.restore_from(&junk, dir.path()).is_err());
    assert_eq!(repo.catalogue_revision()?, 4);
    assert_eq!(natsu_name(&repo), "Legacy");
    // No temporary copy is left behind.
    assert!(std::fs::read_dir(dir.path())?.flatten().all(|e| {
        !e.file_name()
            .to_string_lossy()
            .starts_with("catalogue-restoring-")
    }));
    Ok(())
}

/// Migration 004, a runtime write and a Restore on a COPY of a real profile (run by hand with
/// `UNLIMITED_NINJA_REAL_PROFILE_COPY` pointing at a copied profile folder; the real profile
/// itself is never opened by any test).
#[test]
#[ignore = "needs UNLIMITED_NINJA_REAL_PROFILE_COPY: a copied profile, never the real one"]
fn a_copy_of_a_real_profile_migrates_and_takes_a_write_and_a_restore() -> AppResult<()> {
    let source = std::path::PathBuf::from(
        std::env::var_os("UNLIMITED_NINJA_REAL_PROFILE_COPY")
            .expect("UNLIMITED_NINJA_REAL_PROFILE_COPY"),
    );
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        assert!(
            !source.starts_with(std::path::Path::new(&local).join("com.unlimitedninja.catalogue")),
            "point the variable at a copy, never at the real profile"
        );
    }
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    std::fs::copy(source.join("catalogue.sqlite"), &path)?;
    let user = dir.path().join("user-data.sqlite");
    std::fs::copy(source.join("user-data.sqlite"), &user)?;
    let user_before = digest(&user);
    let before = SqliteCatalogue::open_readonly(&path)?
        .stored_catalogue()?
        .unwrap();
    let mut repo = SqliteCatalogue::open(&path)?;
    let migrated = repo.stored_catalogue()?.unwrap();
    assert_eq!(
        migrated.revision, before.revision,
        "migrating is not a write"
    );
    assert_eq!(migrated.documents, before.documents);
    assert_eq!(migrated.assets, before.assets);
    assert!(migrated.states.is_empty());
    // A runtime write (archive one definition) and a restore of the backup taken before it.
    let first = entry(&migrated.validate()?.snapshot().contents[0]).id.0;
    let backups = dir.path().join("backups");
    std::fs::create_dir_all(&backups)?;
    let backup = repo.backup_with_reason(&backups, "archive")?;
    let next = repo.write_runtime(
        migrated.revision,
        &migrated.validate()?,
        &archived(&[&first]),
    )?;
    assert_eq!(next, migrated.revision + 1);
    assert!(repo.snapshot()?.unwrap().archived.contains(&first));
    assert_eq!(repo.restore_from(&backup, dir.path())?, next + 1);
    let restored = repo.stored_catalogue()?.unwrap();
    assert_eq!(restored.documents, before.documents);
    assert!(restored.states.is_empty());
    assert_eq!(digest(&user), user_before);
    println!(
        "real copy: {} definitions, r{} -> archive r{} -> restore r{}",
        before.documents.len(),
        before.revision,
        next,
        next + 1
    );
    Ok(())
}
