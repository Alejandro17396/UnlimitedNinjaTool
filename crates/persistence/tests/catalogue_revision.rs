//! Migration 003: the effective catalogue's monotonic revision, the unvalidated stored read the
//! Audit uses, and the reasoned backup every catalogue write will take first. None of it touches
//! the user's data file.
use application::{AppResult, catalogue::*, desktop::reference_catalogue};
use domain::AssetManifest;
use persistence::{SqliteCatalogue, SqliteUserData};
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn seed() -> ValidatedCatalogue {
    reference_catalogue().unwrap()
}
/// The seed reduced to its first `n` definitions (a different catalogue of the same pack).
fn reduced(n: usize) -> ValidatedCatalogue {
    let seed = seed();
    ValidatedCatalogue::new(
        seed.info().clone(),
        seed.documents()[..n].to_vec(),
        seed.stats_json().into(),
        AssetManifest::default(),
    )
    .unwrap()
}
fn revision(path: &Path) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row("SELECT revision FROM catalogue_revision", [], |r| r.get(0))
        .unwrap()
}
fn digest(path: &Path) -> String {
    format!("{:x}", Sha256::digest(std::fs::read(path).unwrap()))
}
/// A database exactly as migrations 001 and 002 left it, with a catalogue stored in it (later
/// migrations, 003 and 004, removed).
fn legacy_database(path: &Path, catalogue: &ValidatedCatalogue) {
    {
        let mut repo = SqliteCatalogue::open(path).unwrap();
        import_catalogue(&mut repo, catalogue).unwrap();
    }
    let connection = Connection::open(path).unwrap();
    connection
        .execute_batch(
            "DROP TABLE catalogue_package_receipts; DROP TABLE catalogue_content_state; DROP TABLE catalogue_revision; DELETE FROM catalogue_migrations WHERE version >= 3;",
        )
        .unwrap();
}

#[test]
fn a_new_catalogue_starts_at_zero_and_each_change_is_the_next_revision() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = SqliteCatalogue::open(&path)?;
    assert_eq!(repo.catalogue_revision()?, 0, "nothing stored yet");
    assert!(repo.snapshot()?.is_none());
    import_catalogue(&mut repo, &seed())?;
    assert_eq!(repo.catalogue_revision()?, 1);
    let first = repo.snapshot()?.unwrap();
    assert_eq!(first.revision, 1);
    // Writing the very same catalogue again is not a change.
    import_catalogue(&mut repo, &seed())?;
    assert_eq!(repo.catalogue_revision()?, 1);
    // Every real change is exactly the next revision; it never goes back, even when the content
    // returns to an earlier state.
    let mut seen = vec![1];
    for next in [reduced(3), seed(), reduced(3), reduced(5)] {
        import_catalogue(&mut repo, &next)?;
        seen.push(repo.catalogue_revision()?);
    }
    assert_eq!(seen, [1, 2, 3, 4, 5]);
    let again = repo.snapshot()?.unwrap();
    assert_eq!(again.revision, 5);
    // Same base pack and version, another revision: another catalogue identity.
    assert_eq!(again.identity().pack_version, first.identity().pack_version);
    assert_ne!(again.identity(), first.identity());
    assert_eq!(
        again.identity().to_string(),
        "unlimited-ninja-reference@0.6.0+r5"
    );
    // The stored history knows migration 003.
    let migrations: i64 = Connection::open(&path)?.query_row(
        "SELECT count(*) FROM catalogue_migrations",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(migrations, 5);
    Ok(())
}

#[test]
fn the_store_refuses_to_lower_remove_or_duplicate_the_revision() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = SqliteCatalogue::open(&path)?;
    import_catalogue(&mut repo, &seed())?;
    import_catalogue(&mut repo, &reduced(2))?;
    let connection = Connection::open(&path)?;
    for sql in [
        "UPDATE catalogue_revision SET revision = 1",
        "UPDATE catalogue_revision SET revision = 2",
        "DELETE FROM catalogue_revision",
        "INSERT INTO catalogue_revision(singleton, revision) VALUES (2, 9)",
        "INSERT INTO catalogue_revision(singleton, revision) VALUES (1, 9)",
    ] {
        assert!(connection.execute(sql, []).is_err(), "{sql}");
    }
    assert_eq!(revision(&path), 2);
    Ok(())
}

#[test]
fn a_failed_write_keeps_both_the_catalogue_and_its_revision() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = SqliteCatalogue::open(&path)?;
    import_catalogue(&mut repo, &seed())?;
    let connection = Connection::open(&path)?;
    connection.execute_batch("CREATE TRIGGER fail_write BEFORE INSERT ON catalogue_entities BEGIN SELECT RAISE(ABORT, 'injected'); END;")?;
    assert!(import_catalogue(&mut repo, &reduced(4)).is_err());
    assert_eq!(repo.catalogue_revision()?, 1);
    assert_eq!(repo.list()?.len(), 11);
    Ok(())
}

#[test]
fn migrating_an_existing_catalogue_makes_it_revision_one_and_changes_nothing_else() -> AppResult<()>
{
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    legacy_database(&path, &seed());
    // Reading the legacy file without migrating it (planning) still works, without a revision.
    let before = {
        let readonly = SqliteCatalogue::open_readonly(&path)?;
        assert!(readonly.catalogue_revision().is_err());
        let snapshot = readonly.snapshot()?.unwrap();
        assert_eq!(snapshot.revision, 0);
        serde_json::to_value(snapshot)?
    };
    let repo = SqliteCatalogue::open(&path)?;
    assert_eq!(repo.catalogue_revision()?, 1);
    let migrated = repo.snapshot()?.unwrap();
    assert_eq!(migrated.revision, 1);
    assert_eq!(serde_json::to_value(&migrated)?, before);
    // Opening it again does not migrate or count again.
    drop(repo);
    assert_eq!(SqliteCatalogue::open(&path)?.catalogue_revision()?, 1);
    // An empty legacy database migrates to revision 0.
    let empty = dir.path().join("empty.sqlite");
    {
        SqliteCatalogue::open(&empty)?;
    }
    Connection::open(&empty)?.execute_batch(
        "DROP TABLE catalogue_package_receipts; DROP TABLE catalogue_content_state; DROP TABLE catalogue_revision; DELETE FROM catalogue_migrations WHERE version >= 3;",
    )?;
    assert_eq!(SqliteCatalogue::open(&empty)?.catalogue_revision()?, 0);
    Ok(())
}

#[test]
fn applying_a_package_is_a_revision_and_reapplying_it_is_not() -> AppResult<()> {
    let mut repo = SqliteCatalogue::in_memory()?;
    import_catalogue(&mut repo, &seed())?;
    let incoming = ValidatedCatalogue::new(
        PackInfo {
            id: "unlimited-ninja-test".into(),
            version: "1".into(),
        },
        seed().documents()[..2].to_vec(),
        seed().stats_json().into(),
        AssetManifest::default(),
    )?;
    // The first application only records the baseline (nothing to add or update): the stored
    // catalogue's pack metadata changes, so it is a new revision.
    repo.apply_package(&incoming)?;
    let after_first = repo.catalogue_revision()?;
    assert_eq!(after_first, 2);
    assert_eq!(repo.snapshot()?.unwrap().info.id, "unlimited-ninja-test");
    repo.apply_package(&incoming)?;
    assert_eq!(repo.catalogue_revision()?, after_first);
    // The baseline is readable as it was applied.
    let baseline = repo.package_baseline("unlimited-ninja-test")?.unwrap();
    assert_eq!(baseline["contents"].as_array().unwrap().len(), 2);
    assert!(repo.package_baseline("unknown")?.is_none());
    Ok(())
}

#[test]
fn the_stored_catalogue_is_read_without_validation() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = SqliteCatalogue::open(&path)?;
    assert!(repo.stored_catalogue()?.is_none());
    import_catalogue(&mut repo, &seed())?;
    let stored = repo.stored_catalogue()?.unwrap();
    assert_eq!(stored.revision, 1);
    assert_eq!(stored.documents, seed().documents());
    assert_eq!(stored.assets, seed().snapshot().assets);
    Connection::open(&path)?.execute(
        "UPDATE catalogue_content SET document = json_set(document, '$.role', 'INVALID') WHERE id = 'ninja:natsu_dragneel'",
        [],
    )?;
    // A stored catalogue that no longer validates can still be read as it is (for the Audit),
    // while the validated read refuses it.
    assert!(repo.snapshot().is_err());
    let stored = repo.stored_catalogue()?.unwrap();
    assert!(stored.documents.iter().any(|d| d.contains("INVALID")));
    assert!(stored.validate().is_err());
    Ok(())
}

fn backups(directory: &Path) -> Vec<PathBuf> {
    let mut found: Vec<_> = std::fs::read_dir(directory)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("catalogue-before-")
        })
        .collect();
    found.sort();
    found
}

#[test]
fn a_reasoned_backup_is_a_consistent_copy_named_after_its_reason_and_revision() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = SqliteCatalogue::open(&path)?;
    import_catalogue(&mut repo, &seed())?;
    import_catalogue(&mut repo, &reduced(4))?;
    let backup = repo.backup_with_reason(dir.path(), "apply")?;
    let name = backup.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with("catalogue-before-apply-r2-"), "{name}");
    assert!(name.ends_with(".sqlite"));
    assert_eq!(backup.parent().unwrap(), dir.path());
    // The copy is the catalogue as it was, at the same revision.
    let copy = SqliteCatalogue::open(&backup)?;
    assert_eq!(copy.catalogue_revision()?, 2);
    assert_eq!(
        serde_json::to_value(copy.snapshot()?.unwrap())?,
        serde_json::to_value(repo.snapshot()?.unwrap())?
    );
    // Two backups never share a file; an invalid reason writes nothing.
    let second = repo.backup_with_reason(dir.path(), "apply")?;
    assert_ne!(second, backup);
    for reason in ["", "Apply", "../x", "a b", "a_b"] {
        assert!(
            repo.backup_with_reason(dir.path(), reason).is_err(),
            "{reason}"
        );
    }
    assert_eq!(backups(dir.path()).len(), 2);
    // A backup into a directory that cannot hold it fails without leaving anything behind.
    assert!(
        repo.backup_with_reason(&dir.path().join("missing"), "apply")
            .is_err()
    );
    Ok(())
}

#[test]
fn the_user_data_file_is_never_touched_by_catalogue_migrations_writes_or_backups() -> AppResult<()>
{
    let dir = tempfile::tempdir()?;
    let catalogue = dir.path().join("catalogue.sqlite");
    let user = dir.path().join("user-data.sqlite");
    drop(SqliteUserData::open(&user)?);
    let user_before = digest(&user);
    legacy_database(&catalogue, &seed());
    let mut repo = SqliteCatalogue::open(&catalogue)?;
    import_catalogue(&mut repo, &reduced(6))?;
    repo.backup_with_reason(dir.path(), "apply")?;
    let _ = repo.stored_catalogue()?;
    drop(repo);
    assert_eq!(digest(&user), user_before);
    Ok(())
}

/// A COPY of a real profile, prepared by hand into `UNLIMITED_NINJA_REAL_PROFILE_COPY` (a folder
/// holding `catalogue.sqlite` and optionally `user-data.sqlite`): migration 003 over it. The
/// real profile itself is never opened by any test.
#[test]
#[ignore = "needs UNLIMITED_NINJA_REAL_PROFILE_COPY: a copied profile, never the real one"]
fn migrating_a_copy_of_a_real_profile() -> AppResult<()> {
    let source = PathBuf::from(
        std::env::var_os("UNLIMITED_NINJA_REAL_PROFILE_COPY")
            .expect("UNLIMITED_NINJA_REAL_PROFILE_COPY"),
    );
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    if let Some(local) = local {
        assert!(
            !source.starts_with(local.join("com.unlimitedninja.catalogue")),
            "point the variable at a copy, never at the real profile"
        );
    }
    // Work on a second, private copy so the prepared one can be reused.
    let dir = tempfile::tempdir()?;
    let catalogue = dir.path().join("catalogue.sqlite");
    std::fs::copy(source.join("catalogue.sqlite"), &catalogue)?;
    let user = dir.path().join("user-data.sqlite");
    let user_before = if source.join("user-data.sqlite").exists() {
        std::fs::copy(source.join("user-data.sqlite"), &user)?;
        Some(digest(&user))
    } else {
        None
    };
    let before = serde_json::to_value(
        SqliteCatalogue::open_readonly(&catalogue)?
            .snapshot()?
            .unwrap(),
    )?;
    let repo = SqliteCatalogue::open(&catalogue)?;
    let revision = repo.catalogue_revision()?;
    let after = repo.snapshot()?.unwrap();
    println!(
        "real copy: {} definitions, identity {}",
        after.contents.len(),
        after.identity()
    );
    assert!(revision >= 1);
    assert_eq!(serde_json::to_value(&after)?, before);
    // The Audit of the migrated copy. Media headers are read (only read) from the folder named by
    // UNLIMITED_NINJA_REAL_ASSETS, when given, and from the repository's bundled assets.
    {
        use application::catalogue_audit::*;
        let mut roots = Vec::new();
        let installed = std::env::var_os("UNLIMITED_NINJA_REAL_ASSETS").map(|path| {
            roots.push(PathBuf::from(path));
            0
        });
        roots.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets"));
        let stored = repo.stored_catalogue()?.unwrap();
        let baseline = repo.package_baseline(&stored.info.id)?;
        let seed = reference_catalogue()?.snapshot().clone();
        let user_data = if user.exists() {
            let mut current = InMemoryCatalogue::default();
            import_catalogue(&mut current, &stored.validate()?)?;
            UserDataAudit::Checked(audit_user_data(&current, &SqliteUserData::open(&user)?)?)
        } else {
            UserDataAudit::NotChecked
        };
        let report = audit(&AuditInput {
            stored: &stored,
            baseline: baseline.as_ref(),
            seed: Some(&seed),
            media: &MediaRoots::new(roots, installed),
            user_data: &user_data,
        });
        let mut by_code = std::collections::BTreeMap::<(String, String), usize>::new();
        for finding in &report.findings {
            *by_code
                .entry((format!("{:?}", finding.severity), finding.code.clone()))
                .or_default() += 1;
        }
        println!("real copy audit: {:?}", report.summary);
        for ((severity, code), n) in &by_code {
            println!("  {severity} {code}: {n}");
        }
        for finding in report
            .findings
            .iter()
            .filter(|f| f.code != "EDITORIAL_NOTES_PENDING")
            .take(40)
        {
            println!(
                "  - {:?} {} {} {} | {}",
                finding.severity,
                finding.code,
                finding.entity_id.as_deref().unwrap_or("-"),
                finding.path.as_deref().unwrap_or("-"),
                finding.message.chars().take(160).collect::<String>()
            );
        }
    }
    drop(repo);
    // Migrating, auditing and describing the user data never wrote the user data file.
    if let Some(user_before) = user_before {
        assert_eq!(digest(&user), user_before);
    }
    Ok(())
}
