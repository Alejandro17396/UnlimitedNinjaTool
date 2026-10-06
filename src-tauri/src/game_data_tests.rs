//! The Game Data Manager's runtime writes through the command paths, on an isolated profile
//! (a temporary data folder; the real profile is never opened): Apply with a staged image, the
//! optimistic lock, validation and storage failures that change nothing, Archive (out of lists,
//! still resolvable), Restore backup, Delete of custom content, and the invalidation of the shared
//! snapshot and Generator sessions only when the revision moved.
use super::*;
use crate::snapshot::SharedSnapshot;
use application::{draft::DraftMediaChange, draft::MediaSource};
use domain::AssetRole;
use std::{path::Path, sync::Arc};

const NATSU: &str = "ninja:natsu_dragneel";
struct Profile {
    dir: tempfile::TempDir,
    catalogue: DesktopState,
    user: UserDataState,
    generators: GeneratorState,
    paths: DataPaths,
    staging: StagingArea,
    roots: MediaRoot,
}
impl Profile {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let catalogue = DesktopState::new(Ok(crate::open_catalogue(
            &data.join("catalogue.sqlite"),
        )
        .unwrap()));
        let user = UserDataState::new(Ok(
            crate::open_user_data(&data.join("user-data.sqlite")).unwrap()
        ));
        let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
        Self {
            catalogue,
            user,
            generators: GeneratorState::new(SharedSnapshot::new()),
            paths: DataPaths::new(Some(&data)),
            staging: StagingArea::new(Some(&data)),
            roots: MediaRoot(Ok(vec![data.join("assets"), bundled]), Some(0)),
            dir,
        }
    }
    fn path(&self, name: &str) -> std::path::PathBuf {
        self.dir.path().join(name)
    }
    fn revision(&self) -> u64 {
        self.catalogue
            .with(|r| r.catalogue_revision().map_err(ApiError::from_read))
            .unwrap()
    }
    fn stored(&self) -> StoredCatalogue {
        read_stored(&self.catalogue, false).unwrap().0
    }
    fn apply(&self, draft: &Draft) -> WriteResponse {
        run_apply(
            &self.catalogue,
            &self.generators,
            &self.paths,
            &self.roots,
            &self.staging,
            draft,
            true,
        )
        .unwrap()
    }
    fn listed(&self) -> Vec<String> {
        self.catalogue
            .with(|r| crate::list(r, ContentKind::NinjaDefinition))
            .unwrap()
            .into_iter()
            .map(|s| s.id)
            .collect()
    }
    fn backups(&self) -> Vec<BackupInfo> {
        backups::list(&self.path("backups"), self.dir.path()).unwrap()
    }
}
fn png() -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/images/ninjas/natsu-face.png"),
    )
    .unwrap()
}
fn renamed(draft: &Draft, name: &str) -> Draft {
    let mut value: Value = serde_json::from_str(&draft.document).unwrap();
    value["name"] = serde_json::json!(name);
    Draft {
        document: serde_json::to_string_pretty(&value).unwrap(),
        ..draft.clone()
    }
}
fn digest(path: &Path) -> Vec<u8> {
    use sha2::Digest;
    sha2::Sha256::digest(std::fs::read(path).unwrap()).to_vec()
}

#[test]
fn apply_archive_restore_and_delete_through_the_command_path() {
    let p = Profile::new();
    // A saved build of Natsu, made before anything changes.
    let build: domain::ManualNinjaBuild = serde_json::from_value(serde_json::json!({
        "profile": {"character_id": NATSU, "nature": "FIRE", "awakening_stage": "BASE"}
    }))
    .unwrap();
    let saved = p
        .catalogue
        .with(|c| {
            p.user.with(|u| {
                application::saved_ninja_builds::create(
                    u,
                    c,
                    "Natsu",
                    &build,
                    "2026-10-06T00:00:00Z",
                )
                .map_err(ApiError::from_saved)
            })
        })
        .unwrap();
    let user_before = digest(&p.path("user-data.sqlite"));
    let first = p.generators.snapshot(&p.catalogue).unwrap();
    assert_eq!(first.revision, 1);

    // 1. Create a Ninja with a portrait chosen and staged (not an asset yet).
    let staged = p
        .staging
        .stage_bytes(&png(), Some("face.png".into()))
        .unwrap();
    let mut draft = new_draft(ContentKind::NinjaDefinition, &p.stored());
    let id = "ninja:custom:new_ninja";
    draft.media = vec![DraftMediaChange {
        entity_id: id.into(),
        role: AssetRole::Portrait,
        source: Some(MediaSource::Staged {
            sha256: staged.sha256.clone(),
            media_type: staged.media_type.clone(),
            extension: staged.extension.clone(),
            size: staged.size,
            file_name: staged.file_name.clone(),
        }),
    }];
    assert!(!p.path("assets").exists(), "staging registers nothing");
    // Unconfirmed warnings (the same Ninja without a portrait): refused, nothing written.
    let without_portrait = Draft {
        media: Vec::new(),
        ..draft.clone()
    };
    let refused = run_apply(
        &p.catalogue,
        &p.generators,
        &p.paths,
        &p.roots,
        &p.staging,
        &without_portrait,
        false,
    )
    .unwrap();
    assert_eq!(refused.refusal.unwrap().code, "WARNINGS_NOT_CONFIRMED");
    assert_eq!(p.revision(), 1);
    assert!(Arc::ptr_eq(
        &first,
        &p.generators.snapshot(&p.catalogue).unwrap()
    ));
    let response = p.apply(&draft);
    let outcome = response
        .outcome
        .unwrap_or_else(|| panic!("{:?}", response.refusal));
    assert_eq!((outcome.previous_revision, outcome.revision), (1, 2));
    assert_eq!(outcome.operation, Operation::Create);
    assert_eq!(outcome.installed_images, 1);
    assert_eq!(outcome.identity, "unlimited-ninja-reference@0.6.0+r2");
    // Backup of the previous state, named for it; the image installed by its hash.
    let backup = p.path("backups").join(&outcome.backup);
    assert!(outcome.backup.starts_with("catalogue-before-create-r1-"));
    assert_eq!(
        SqliteCatalogue::open(&backup)
            .unwrap()
            .catalogue_revision()
            .unwrap(),
        1
    );
    let installed = p.path("assets").join("user").join(&staged.staged_file);
    assert_eq!(std::fs::read(&installed).unwrap(), png());
    assert!(!p.path("staging").join(&staged.staged_file).exists());
    // Seen at once, in the same run: Library list, Generators' snapshot, media protocol.
    assert!(p.listed().contains(&id.to_owned()));
    let second = p.generators.snapshot(&p.catalogue).unwrap();
    assert_eq!(second.revision, 2);
    assert!(
        second
            .contents
            .iter()
            .any(|c| application::catalogue::entry(c).id.0 == id)
    );
    let asset = format!("asset:user:{}", staged.sha256);
    let served = p
        .catalogue
        .with(|r| {
            crate::media::read_from_roots(r, p.roots.0.as_ref().unwrap(), &asset)
                .map_err(ApiError::invalid)
        })
        .unwrap();
    assert_eq!(served, (png(), "image/png"));

    // 2. The optimistic lock: a Draft of revision 1 is refused and invalidates nothing.
    let stale = renamed(&edit_draft(NATSU, &p.stored()).unwrap(), "Stale");
    let stale = Draft {
        base_revision: 1,
        ..stale
    };
    let refusal = p.apply(&stale).refusal.unwrap();
    assert_eq!(refusal.code, "STALE_REVISION");
    assert!(
        refusal
            .message
            .starts_with("Catalogue changed since this Draft was created")
    );
    assert_eq!(p.revision(), 2);
    assert!(Arc::ptr_eq(
        &second,
        &p.generators.snapshot(&p.catalogue).unwrap()
    ));
    // Validation failure: nothing written, no backup taken.
    let backups = p.backups().len();
    let mut invalid = edit_draft(NATSU, &p.stored()).unwrap();
    invalid.document = invalid.document.replace("\"SUPPORT\"", "\"NOT_A_ROLE\"");
    assert_eq!(p.apply(&invalid).refusal.unwrap().code, "INVALID");
    assert_eq!((p.revision(), p.backups().len()), (2, backups));

    // 3. Archive Natsu: out of the Library list and the pools, still resolvable by ID.
    let archive = |archived: bool, expected: u64| {
        run_write(
            &p.catalogue,
            &p.generators,
            &p.paths,
            &p.staging,
            |stored, _| {
                Ok(plan_archive(
                    stored,
                    NATSU,
                    archived,
                    expected,
                    "2026-10-06T00:00:00Z",
                ))
            },
        )
        .unwrap()
    };
    let outcome = archive(true, 2).outcome.unwrap();
    assert_eq!(outcome.revision, 3);
    assert!(!p.listed().contains(&NATSU.to_owned()));
    let active = p.generators.snapshot(&p.catalogue).unwrap();
    assert!(
        active
            .contents
            .iter()
            .all(|c| application::catalogue::entry(c).id.0 != NATSU)
    );
    let loaded = p
        .catalogue
        .with(|c| {
            p.user.with(|u| {
                application::saved_ninja_builds::load(&*u, c, domain::SavedNinjaBuildId(saved.id))
                    .map_err(ApiError::from_saved)
            })
        })
        .unwrap();
    assert_eq!(
        loaded.profile.character_id.0, NATSU,
        "a saved build of it still loads"
    );
    assert!(
        p.catalogue
            .with(|r| crate::detail(r, ContentKind::NinjaDefinition, NATSU))
            .is_ok(),
        "its detail still opens by ID"
    );
    // Archive again: no change, refused.
    assert_eq!(archive(true, 3).refusal.unwrap().code, "NO_CHANGES");

    // 4. Restore the backup taken before the archive: Natsu is back, as the next revision.
    let before_archive = outcome.backup.clone();
    let restored = run_restore_backup(&p.catalogue, &p.generators, &p.paths, &before_archive, 3)
        .unwrap()
        .outcome
        .unwrap();
    assert_eq!(restored.revision, 4);
    assert!(
        restored
            .backup
            .starts_with("catalogue-before-pre-restore-r3-")
    );
    assert!(p.listed().contains(&NATSU.to_owned()));
    assert!(
        p.listed().contains(&id.to_owned()),
        "restored to the state after the Create"
    );
    assert_eq!(p.generators.snapshot(&p.catalogue).unwrap().revision, 4);
    // A restore prepared on an older revision is refused.
    assert_eq!(
        run_restore_backup(&p.catalogue, &p.generators, &p.paths, &before_archive, 3)
            .unwrap()
            .refusal
            .unwrap()
            .code,
        "STALE_REVISION"
    );

    // 5. Delete: package/seed content never; unreferenced custom content yes.
    let delete = |target: &str, expected: u64| {
        let user = &p.user;
        run_write(
            &p.catalogue,
            &p.generators,
            &p.paths,
            &p.staging,
            |stored, baseline| {
                let impact = user_references(user, definition_ids(stored, target));
                Ok(plan_delete(
                    stored,
                    target,
                    expected,
                    baseline,
                    Some(&seed()?),
                    &impact,
                ))
            },
        )
        .unwrap()
    };
    assert_eq!(delete(NATSU, 4).refusal.unwrap().code, "DELETE_NOT_CUSTOM");
    let deleted = delete(id, 4).outcome.unwrap();
    assert_eq!(deleted.revision, 5);
    assert!(!p.listed().contains(&id.to_owned()));
    // The image file stays (media are additive; GC is out of scope).
    assert!(installed.exists());
    // Every effective write took exactly one backup; user data never changed.
    assert_eq!(
        p.backups().iter().filter(|b| !b.legacy).count(),
        4,
        "create, archive, pre-restore, delete"
    );
    assert_eq!(digest(&p.path("user-data.sqlite")), user_before);
}

#[test]
fn a_failed_backup_or_store_leaves_everything_as_it_was() {
    let p = Profile::new();
    let catalogue_file = p.path("catalogue.sqlite");
    let draft = renamed(&edit_draft(NATSU, &p.stored()).unwrap(), "Natsu (edited)");
    let first = p.generators.snapshot(&p.catalogue).unwrap();

    // The backup cannot be taken (its folder is a file): nothing is applied.
    std::fs::write(p.path("backups"), b"occupied").unwrap();
    let before = digest(&catalogue_file);
    let error = p.apply_result(&draft).unwrap_err();
    assert_eq!(error.code, "DATABASE_UNAVAILABLE");
    assert_eq!(p.revision(), 1);
    assert_eq!(digest(&catalogue_file), before);
    std::fs::remove_file(p.path("backups")).unwrap();

    // The store fails inside the transaction: rolled back, revision kept, caches kept.
    let side = rusqlite::Connection::open(&catalogue_file).unwrap();
    side.execute_batch("CREATE TRIGGER fail_state BEFORE INSERT ON catalogue_content_state BEGIN SELECT RAISE(ABORT, 'injected failure'); END;").unwrap();
    let error = p.apply_result(&draft).unwrap_err();
    assert_eq!(error.code, "WRITE_FAILED");
    assert!(error.message.contains("injected failure"));
    assert_eq!(p.revision(), 1);
    assert!(
        p.stored()
            .documents
            .iter()
            .all(|d| !d.contains("Natsu (edited)"))
    );
    assert!(Arc::ptr_eq(
        &first,
        &p.generators.snapshot(&p.catalogue).unwrap()
    ));
    side.execute_batch("DROP TRIGGER fail_state").unwrap();

    // A staged image that is gone: refused before the backup, nothing written.
    let backups = p.backups().len();
    let staged = p.staging.stage_bytes(&png(), None).unwrap();
    let mut with_image = draft.clone();
    with_image.media = vec![DraftMediaChange {
        entity_id: NATSU.into(),
        role: AssetRole::Portrait,
        source: Some(MediaSource::Staged {
            sha256: staged.sha256.clone(),
            media_type: staged.media_type.clone(),
            extension: staged.extension.clone(),
            size: staged.size,
            file_name: None,
        }),
    }];
    p.staging.discard(std::slice::from_ref(&staged.staged_file));
    let refusal = p.apply(&with_image).refusal.unwrap();
    assert_eq!(refusal.code, "INVALID");
    assert!(
        refusal
            .issues
            .iter()
            .any(|i| i.code == "ASSET_FILE_MISSING")
    );
    assert_eq!((p.revision(), p.backups().len()), (1, backups));

    // And the same Draft applies once nothing is in the way.
    let outcome = p.apply(&draft).outcome.unwrap();
    assert_eq!(outcome.revision, 2);
    assert!(!Arc::ptr_eq(
        &first,
        &p.generators.snapshot(&p.catalogue).unwrap()
    ));
}

impl Profile {
    fn apply_result(&self, draft: &Draft) -> Result<WriteResponse, ApiError> {
        run_apply(
            &self.catalogue,
            &self.generators,
            &self.paths,
            &self.roots,
            &self.staging,
            draft,
            true,
        )
    }
}
