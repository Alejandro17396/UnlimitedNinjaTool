//! Game Data Manager, third milestone: what Apply, Archive, Delete and Restore original would
//! store, decided purely (`catalogue_apply`). The Draft is validated again inside Apply, the
//! optimistic lock refuses a moved catalogue, images change with the definition, archived content
//! leaves listings and pools but keeps resolving by ID, and only unreferenced custom content can
//! be deleted. Nothing here writes; the store's transaction is tested in `persistence`.
use application::catalogue_apply::Operation;
use application::{
    candidate_source::{CandidateSource, describe_source},
    catalogue::*,
    catalogue_apply::*,
    catalogue_audit::{MediaFiles, MediaProbe},
    collections,
    desktop::{list_catalogue, reference_catalogue},
    draft::*,
    issue::Severity,
    ninja_build::ninja_options,
    provenance::ContentOrigin,
    user_data::InMemoryUserData,
};
use domain::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const NOW: &str = "2026-10-06T12:00:00Z";
const NATSU: &str = "ninja:natsu_dragneel";
fn sha(n: u8) -> String {
    format!("{n:02x}").repeat(32)
}

fn seed() -> ValidatedCatalogue {
    reference_catalogue().unwrap()
}
fn stored() -> StoredCatalogue {
    StoredCatalogue::from(&seed().at_revision(1))
}
/// Every registered file present with the header of its type, plus the `extra` staged files.
struct Files(BTreeMap<String, Vec<u8>>);
impl Files {
    fn of(stored: &StoredCatalogue, extra: &[&str]) -> Self {
        let header = |media_type: &str| match media_type {
            "image/png" => b"\x89PNG\r\n\x1a\n".to_vec(),
            "image/gif" => b"GIF89a".to_vec(),
            "image/webp" => b"RIFF\0\0\0\0WEBP".to_vec(),
            _ => vec![0xFF, 0xD8, 0xFF, 0xE0],
        };
        let mut files: BTreeMap<String, Vec<u8>> = stored
            .assets
            .assets
            .iter()
            .map(|a| (a.relative_path.as_str().to_owned(), header(&a.media_type)))
            .collect();
        for path in extra {
            let media_type = if path.ends_with(".gif") {
                "image/gif"
            } else {
                "image/png"
            };
            files.insert((*path).to_owned(), header(media_type));
        }
        Self(files)
    }
}
impl MediaFiles for Files {
    fn probe(&self, path: &AssetRelativePath) -> MediaProbe {
        match self.0.get(path.as_str()) {
            Some(header) => MediaProbe::Found {
                root: 0,
                header: header.clone(),
            },
            None => MediaProbe::Missing,
        }
    }
    fn installed_files(&self) -> Option<Vec<String>> {
        None
    }
}
fn apply_with(
    stored: &StoredCatalogue,
    draft: &Draft,
    files: &Files,
    confirm: bool,
) -> Result<WritePlan, WriteRefusal> {
    let seed = seed();
    plan_apply(
        draft,
        &DraftEnvironment {
            stored,
            baseline: None,
            seed: Some(seed.snapshot()),
            media: files,
            impact: DraftImpact::default(),
        },
        confirm,
        NOW,
    )
}
fn apply(
    stored: &StoredCatalogue,
    draft: &Draft,
    confirm: bool,
) -> Result<WritePlan, WriteRefusal> {
    apply_with(stored, draft, &Files::of(stored, &[]), confirm)
}
fn evaluate_on(stored: &StoredCatalogue, draft: &Draft, files: &Files) -> DraftEvaluation {
    let seed = seed();
    evaluate(
        draft,
        &DraftEnvironment {
            stored,
            baseline: None,
            seed: Some(seed.snapshot()),
            media: files,
            impact: DraftImpact::default(),
        },
    )
}
fn edited(draft: &Draft, change: impl FnOnce(&mut Value)) -> Draft {
    let mut value: Value = serde_json::from_str(&draft.document).unwrap();
    change(&mut value);
    Draft {
        document: serde_json::to_string_pretty(&value).unwrap(),
        ..draft.clone()
    }
}
fn ids(catalogue: &ValidatedCatalogue) -> Vec<String> {
    catalogue
        .snapshot()
        .contents
        .iter()
        .map(|c| entry(c).id.0)
        .collect()
}
/// The stored catalogue a plan would leave (what the store writes).
fn after(plan: &WritePlan, revision: u64) -> StoredCatalogue {
    let mut next = StoredCatalogue::from(&plan.catalogue);
    next.revision = revision;
    next.states = plan.states.clone();
    next
}
fn staged(n: u8) -> MediaSource {
    MediaSource::Staged {
        sha256: sha(n),
        media_type: "image/png".into(),
        extension: "png".into(),
        size: 10,
        file_name: Some("portrait.png".into()),
    }
}

#[test]
fn an_edit_is_validated_again_and_replaces_the_definition_in_place() {
    let stored = stored();
    let draft = edited(&edit_draft(NATSU, &stored).unwrap(), |v| {
        v["name"] = json!("Natsu (edited)")
    });
    let plan = apply(&stored, &draft, true).unwrap();
    assert_eq!(plan.operation, Operation::Edit);
    assert_eq!(plan.expected_revision, 1);
    assert_eq!(ids(&plan.catalogue), ids(&seed()), "same order, same IDs");
    let position = ids(&seed()).iter().position(|id| id == NATSU).unwrap();
    assert_eq!(plan.catalogue.documents()[position], draft.document);
    assert_eq!(plan.states[NATSU].modified_at.as_deref(), Some(NOW));
    assert!(!plan.states[NATSU].archived);
    // Everything else is stored exactly as it was.
    for (i, doc) in stored.documents.iter().enumerate() {
        if i != position {
            assert_eq!(&plan.catalogue.documents()[i], doc);
        }
    }
    assert!(plan.staged.is_empty());
}

#[test]
fn apply_refuses_a_stale_an_invalid_or_an_unchanged_draft() {
    let stored = stored();
    let draft = edited(&edit_draft(NATSU, &stored).unwrap(), |v| {
        v["name"] = json!("X")
    });
    // Optimistic lock: the catalogue moved since the Draft was made.
    let mut moved = stored.clone();
    moved.revision = 2;
    let refusal = apply(&moved, &draft, true).unwrap_err();
    assert_eq!(refusal.code, "STALE_REVISION");
    assert_eq!(refusal.message, STALE_MESSAGE);
    // Validation failure: errors come back as structured issues.
    let invalid = edited(&draft, |v| v["role"] = json!("NOT_A_ROLE"));
    let refusal = apply(&stored, &invalid, true).unwrap_err();
    assert_eq!(refusal.code, "INVALID");
    assert!(refusal.issues.iter().all(|i| i.severity == Severity::Error));
    assert!(refusal.issues.iter().any(|i| i.code == "CONTENT_SCHEMA"));
    // An identity change in an Edit is an error too (validated again, not trusted).
    let renamed = edited(&draft, |v| v["id"] = json!("ninja:custom:other"));
    assert_eq!(apply(&stored, &renamed, true).unwrap_err().code, "INVALID");
    // No change: an Edit that means what is stored (even reformatted) never writes.
    let untouched = edit_draft(NATSU, &stored).unwrap();
    assert_eq!(
        apply(&stored, &untouched, true).unwrap_err().code,
        "NO_CHANGES"
    );
    let reformatted = edited(&untouched, |_| {});
    assert_ne!(reformatted.document, untouched.document);
    assert_eq!(
        apply(&stored, &reformatted, true).unwrap_err().code,
        "NO_CHANGES"
    );
}

#[test]
fn warnings_need_confirmation_and_a_new_definition_goes_last() {
    let stored = stored();
    let draft = new_draft(ContentKind::NinjaDefinition, &stored);
    // A new Ninja has no portrait yet: a warning, never an error.
    let refusal = apply(&stored, &draft, false).unwrap_err();
    assert_eq!(refusal.code, "WARNINGS_NOT_CONFIRMED");
    assert!(
        refusal
            .issues
            .iter()
            .all(|i| i.severity == Severity::Warning)
    );
    let plan = apply(&stored, &draft, true).unwrap();
    assert_eq!(plan.operation, Operation::Create);
    assert_eq!(plan.content_id, "ninja:custom:new_ninja");
    let stored_ids = ids(&plan.catalogue);
    assert_eq!(stored_ids.last().unwrap(), "ninja:custom:new_ninja");
    assert_eq!(&stored_ids[..stored_ids.len() - 1], ids(&seed()).as_slice());
    assert!(!plan.warnings.is_empty());
    // Applied: it is custom content (LOCAL), neither modified nor archived.
    let next = after(&plan, 2);
    let entry = game_data_entries(&next, None, Some(&seed()))
        .into_iter()
        .find(|e| e.id == "ninja:custom:new_ninja")
        .unwrap();
    assert_eq!(entry.origin, ContentOrigin::Local);
    assert!(entry.deletable && !entry.restorable && !entry.archived);
    assert_eq!(entry.modified_at.as_deref(), Some(NOW));
}

#[test]
fn a_duplicate_applies_as_a_new_definition_with_new_identities() {
    let stored = stored();
    for id in ["equipment_set:izanami", "accessory_set:senju", NATSU] {
        let draft = duplicate_draft(id, &stored).unwrap();
        let plan = apply(&stored, &draft, true).unwrap();
        assert_eq!(plan.operation, Operation::Duplicate);
        assert_ne!(plan.content_id, id);
        assert!(plan.content_id.contains(":custom:"));
        // The source is untouched; the copy's entities never collide (the catalogue validates).
        assert_eq!(plan.catalogue.documents().len(), stored.documents.len() + 1);
        assert!(
            plan.catalogue.documents().contains(
                stored
                    .documents
                    .iter()
                    .find(|d| d.contains(&format!("\"{id}\"")))
                    .unwrap()
            )
        );
        // No media link is copied.
        let new_entities: BTreeSet<String> = plan
            .catalogue
            .entities()
            .iter()
            .filter(|e| e.owner_id.0 == plan.content_id)
            .map(|e| e.id.0.clone())
            .collect();
        assert!(
            plan.catalogue
                .snapshot()
                .assets
                .entity_assets
                .iter()
                .all(|l| !new_entities.contains(&l.entity_id.0))
        );
    }
}

#[test]
fn images_change_with_the_definition_and_are_content_addressed() {
    let stored = stored();
    let path = format!("user/{}.png", sha(1));
    let files = Files::of(&stored, &[&path]);
    let mut draft = edit_draft(NATSU, &stored).unwrap();
    draft.media = vec![
        DraftMediaChange {
            entity_id: NATSU.into(),
            role: AssetRole::Portrait,
            source: Some(staged(1)),
        },
        DraftMediaChange {
            entity_id: NATSU.into(),
            role: AssetRole::StatsCard,
            source: None,
        },
    ];
    // Only images change: it is still a change, shown in the Preview.
    let evaluation = evaluate_on(&stored, &draft, &files);
    assert_ne!(evaluation.status, DraftStatus::NoChanges);
    let portrait = evaluation
        .change
        .media
        .iter()
        .find(|m| m.role == "PORTRAIT")
        .unwrap();
    assert_eq!(portrait.change, DiffChange::Changed);
    assert!(portrait.staged);
    assert_eq!(portrait.before.as_deref(), Some("asset:natsu:portrait"));
    let shown = evaluation
        .media
        .iter()
        .find(|m| m.role == "PORTRAIT")
        .unwrap();
    assert_eq!(shown.staged_file, Some(format!("{}.png", sha(1))));
    assert_eq!(shown.state, MediaState::Present);
    let plan = apply_with(&stored, &draft, &files, true).unwrap();
    let assets = &plan.catalogue.snapshot().assets;
    let new_id = format!("asset:user:{}", sha(1));
    assert!(assets.assets.iter().any(|a| a.id.as_str() == new_id
        && a.relative_path.as_str() == path
        && a.media_type == "image/png"));
    let links: Vec<_> = assets
        .entity_assets
        .iter()
        .filter(|l| l.entity_id.0 == NATSU)
        .collect();
    assert!(
        links
            .iter()
            .any(|l| l.role == AssetRole::Portrait && l.asset_id.as_str() == new_id)
    );
    assert!(links.iter().all(|l| l.role != AssetRole::StatsCard));
    // The replaced and removed assets are no longer declared (their files stay on disk).
    assert!(
        assets
            .assets
            .iter()
            .all(|a| a.id.as_str() != "asset:natsu:portrait")
    );
    assert!(
        assets
            .assets
            .iter()
            .all(|a| a.id.as_str() != "asset:natsu:stats_card")
    );
    assert_eq!(
        plan.staged,
        vec![StagedFile {
            relative_path: path.clone(),
            file_name: format!("{}.png", sha(1)),
            sha256: sha(1),
        }]
    );
    // Replacing it again: a new asset, the previous one dropped; never the same bytes rewritten.
    let next = after(&plan, 2);
    let mut again = edit_draft(NATSU, &next).unwrap();
    again.media = vec![DraftMediaChange {
        entity_id: NATSU.into(),
        role: AssetRole::Portrait,
        source: Some(staged(2)),
    }];
    let files = Files::of(&next, &[&format!("user/{}.png", sha(2))]);
    let plan = apply_with(&next, &again, &files, true).unwrap();
    let assets = &plan.catalogue.snapshot().assets;
    assert!(assets.assets.iter().all(|a| a.id.as_str() != new_id));
    assert!(
        assets
            .assets
            .iter()
            .any(|a| a.id.as_str() == format!("asset:user:{}", sha(2)))
    );
    // The same bytes for two pieces are one asset.
    let set = "equipment_set:izanami";
    let mut pieces = edit_draft(set, &stored).unwrap();
    let value: Value = serde_json::from_str(&pieces.document).unwrap();
    let piece_ids: Vec<String> = value["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap().to_owned())
        .take(2)
        .collect();
    pieces.media = piece_ids
        .iter()
        .map(|id| DraftMediaChange {
            entity_id: id.clone(),
            role: AssetRole::ItemImage,
            source: Some(staged(1)),
        })
        .collect();
    let plan = apply_with(&stored, &pieces, &Files::of(&stored, &[&path]), true).unwrap();
    let user_assets: Vec<_> = plan
        .catalogue
        .snapshot()
        .assets
        .assets
        .iter()
        .filter(|a| a.id.as_str().starts_with("asset:user:"))
        .collect();
    assert_eq!(user_assets.len(), 1);
    assert_eq!(plan.staged.len(), 1);
}

#[test]
fn invalid_image_changes_block_apply() {
    let stored = stored();
    let base = edit_draft(NATSU, &stored).unwrap();
    let with = |change: DraftMediaChange| Draft {
        media: vec![change],
        ..base.clone()
    };
    let cases = [
        (
            with(DraftMediaChange {
                entity_id: "equipment_piece:izanami_kunai".into(),
                role: AssetRole::ItemImage,
                source: Some(staged(1)),
            }),
            "DRAFT_MEDIA_ENTITY_UNKNOWN",
        ),
        (
            with(DraftMediaChange {
                entity_id: NATSU.into(),
                role: AssetRole::ItemImage,
                source: Some(staged(1)),
            }),
            "DRAFT_MEDIA_ROLE_INCOMPATIBLE",
        ),
        (
            with(DraftMediaChange {
                entity_id: NATSU.into(),
                role: AssetRole::Portrait,
                source: Some(MediaSource::Staged {
                    sha256: "../../catalogue".into(),
                    media_type: "image/png".into(),
                    extension: "png".into(),
                    size: 1,
                    file_name: None,
                }),
            }),
            "DRAFT_MEDIA_INVALID",
        ),
        (
            with(DraftMediaChange {
                entity_id: NATSU.into(),
                role: AssetRole::Portrait,
                source: Some(MediaSource::Staged {
                    sha256: sha(3),
                    media_type: "image/bmp".into(),
                    extension: "bmp".into(),
                    size: 1,
                    file_name: None,
                }),
            }),
            "DRAFT_MEDIA_INVALID",
        ),
        // The staged file is not there (discarded, or never staged).
        (
            with(DraftMediaChange {
                entity_id: NATSU.into(),
                role: AssetRole::Portrait,
                source: Some(staged(4)),
            }),
            "ASSET_FILE_MISSING",
        ),
        (
            with(DraftMediaChange {
                entity_id: NATSU.into(),
                role: AssetRole::Portrait,
                source: Some(MediaSource::Registered {
                    asset: AssetDefinition {
                        id: "asset:invented".to_owned().try_into().unwrap(),
                        relative_path: "x/y.png".to_owned().try_into().unwrap(),
                        media_type: "image/png".into(),
                    },
                }),
            }),
            "DRAFT_MEDIA_ASSET_UNKNOWN",
        ),
    ];
    for (draft, code) in cases {
        let refusal = apply(&stored, &draft, true).unwrap_err();
        assert_eq!(refusal.code, "INVALID", "{code}");
        assert!(
            refusal.issues.iter().any(|i| i.code == code),
            "{code}: {:?}",
            refusal.issues
        );
    }
    // A staged file whose content is not what its type says.
    let path = format!("user/{}.png", sha(5));
    let mut files = Files::of(&stored, &[]);
    files.0.insert(path, b"GIF89a".to_vec());
    let draft = with(DraftMediaChange {
        entity_id: NATSU.into(),
        role: AssetRole::Portrait,
        source: Some(staged(5)),
    });
    let refusal = apply_with(&stored, &draft, &files, true).unwrap_err();
    assert!(
        refusal
            .issues
            .iter()
            .any(|i| i.code == "ASSET_SIGNATURE_MISMATCH")
    );
}

#[test]
fn archived_content_leaves_listings_and_pools_but_keeps_resolving() {
    let stored = stored();
    let plan = plan_archive(&stored, NATSU, true, 1, NOW).unwrap();
    assert_eq!(plan.operation, Operation::Archive);
    assert!(plan.states[NATSU].archived);
    assert_eq!(plan.states[NATSU].archived_at.as_deref(), Some(NOW));
    // Archive changes no document.
    assert_eq!(plan.catalogue.documents(), stored.documents.as_slice());
    assert_eq!(
        plan_archive(&stored, NATSU, false, 1, NOW)
            .unwrap_err()
            .code,
        "NO_CHANGES"
    );
    assert_eq!(
        plan_archive(&stored, NATSU, true, 0, NOW).unwrap_err().code,
        "STALE_REVISION"
    );
    assert_eq!(
        plan_archive(&stored, "ninja:missing", true, 1, NOW)
            .unwrap_err()
            .code,
        "NOT_FOUND"
    );

    let archived = after(&plan, 2);
    let validated = archived.validate().unwrap();
    let mut repository = InMemoryCatalogue::default();
    import_catalogue(&mut repository, &validated).unwrap();
    let snapshot = repository.snapshot().unwrap().unwrap();
    assert!(snapshot.is_archived(&ContentId(NATSU.into())));
    // Still resolvable by ID (saved builds, the Ninja Builder, details)...
    assert!(snapshot.contents.iter().any(|c| entry(c).id.0 == NATSU));
    assert_eq!(
        ninja_options(&repository, &ContentId(NATSU.into()))
            .unwrap()
            .awakening_stages
            .len(),
        3
    );
    // ...but not listed nor a candidate.
    let listed =
        list_catalogue(&ActiveCatalogue(&repository), ContentKind::NinjaDefinition).unwrap();
    assert!(listed.iter().all(|row| row.id != NATSU));
    assert_eq!(listed.len(), 3);
    assert!(
        snapshot
            .active()
            .contents
            .iter()
            .all(|c| entry(c).id.0 != NATSU)
    );
    let all = describe_source(
        &snapshot.active(),
        &InMemoryUserData::default(),
        CollectionDomain::Ninja,
        &CandidateSource::All,
    )
    .unwrap();
    assert_eq!(all.members_usable, 3);
    // A Collection that names it keeps the member and reports it ARCHIVED (never a candidate).
    let mut user = InMemoryUserData::default();
    let full = stored.validate().unwrap().snapshot().clone();
    let collection =
        collections::create(&full, &mut user, CollectionDomain::Ninja, "Team").unwrap();
    collections::add_member(
        &full,
        &mut user,
        collection.id,
        &CollectionMember {
            content_id: ContentId(NATSU.into()),
            stage_policy: None,
        },
    )
    .unwrap();
    let dto = collections::get(&snapshot.active(), &user, collection.id).unwrap();
    assert_eq!(dto.members[0].status, "ARCHIVED");
    assert_eq!(dto.usable_count, 0);
    // Unarchive brings it back; Edit of an archived definition keeps it archived.
    let edit = edited(&edit_draft(NATSU, &archived).unwrap(), |v| {
        v["name"] = json!("N")
    });
    let plan = apply(&archived, &edit, true).unwrap();
    assert!(plan.states[NATSU].archived);
    let back = plan_archive(&archived, NATSU, false, 2, NOW).unwrap();
    assert!(!back.states.get(NATSU).is_some_and(|s| s.archived));
}

#[test]
fn only_unreferenced_custom_content_can_be_deleted() {
    let stored = stored();
    let none = DraftImpact {
        user_data_checked: true,
        ..Default::default()
    };
    // Package or seed content is archived, never deleted.
    assert_eq!(
        plan_delete(&stored, NATSU, 1, None, Some(&seed()), &none)
            .unwrap_err()
            .code,
        "DELETE_NOT_CUSTOM"
    );
    // A custom copy with an image.
    let path = format!("user/{}.png", sha(1));
    let mut copy = duplicate_draft(NATSU, &stored).unwrap();
    let copy_id = serde_json::from_str::<Value>(&copy.document).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    copy.media = vec![DraftMediaChange {
        entity_id: copy_id.clone(),
        role: AssetRole::Portrait,
        source: Some(staged(1)),
    }];
    let created = after(
        &apply_with(&stored, &copy, &Files::of(&stored, &[&path]), true).unwrap(),
        2,
    );
    // Referenced by saved data: refused, with every reference listed.
    let referenced = DraftImpact {
        user_data_checked: true,
        collections: vec![ImpactRecord {
            id: "1".into(),
            name: "Team".into(),
        }],
        ..Default::default()
    };
    let refusal = plan_delete(&created, &copy_id, 2, None, Some(&seed()), &referenced).unwrap_err();
    assert_eq!(refusal.code, "DELETE_REFERENCED");
    assert!(refusal.issues[0].message.contains("Team"));
    // Saved data that cannot be read: refused (unknown references are not "none").
    let unknown = DraftImpact::default();
    assert_eq!(
        plan_delete(&created, &copy_id, 2, None, Some(&seed()), &unknown)
            .unwrap_err()
            .code,
        "DELETE_REFERENCED"
    );
    // Unreferenced: the definition, its links and its now unused asset go; everything else stays.
    let plan = plan_delete(&created, &copy_id, 2, None, Some(&seed()), &none).unwrap();
    assert_eq!(plan.operation, Operation::Delete);
    assert_eq!(plan.catalogue.documents(), stored.documents.as_slice());
    assert_eq!(plan.catalogue.snapshot().assets, stored.assets);
    assert!(!plan.states.contains_key(&copy_id));
    assert_eq!(
        plan_delete(&created, &copy_id, 1, None, Some(&seed()), &none)
            .unwrap_err()
            .code,
        "STALE_REVISION"
    );
}

#[test]
fn restore_original_brings_back_the_package_or_seed_version_and_its_images() {
    let original = stored();
    // A locally modified seed definition whose portrait was replaced.
    let path = format!("user/{}.png", sha(1));
    let mut draft = edited(&edit_draft(NATSU, &original).unwrap(), |v| {
        v["name"] = json!("Locally renamed")
    });
    draft.media = vec![DraftMediaChange {
        entity_id: NATSU.into(),
        role: AssetRole::Portrait,
        source: Some(staged(1)),
    }];
    let modified = after(
        &apply_with(&original, &draft, &Files::of(&original, &[&path]), true).unwrap(),
        2,
    );
    let entry = game_data_entries(&modified, None, Some(&seed()))
        .into_iter()
        .find(|e| e.id == NATSU)
        .unwrap();
    assert_eq!(entry.origin, ContentOrigin::Seed);
    assert!(entry.locally_modified && entry.media_modified && entry.restorable && !entry.deletable);
    // From the seed: its exact text and its original portrait link.
    let restore = restore_original_draft(NATSU, &modified, None, Some(&seed())).unwrap();
    assert_eq!(restore.origin, DraftOrigin::RestoreOriginal);
    assert_eq!(restore.mode, DraftMode::Edit);
    assert_eq!(restore.base_revision, 2);
    assert_eq!(
        &restore.document,
        original
            .documents
            .iter()
            .find(|d| d.contains(NATSU))
            .unwrap()
    );
    assert!(matches!(
        &restore.media[..],
        [DraftMediaChange { role: AssetRole::Portrait, source: Some(MediaSource::Registered { asset }), .. }]
            if asset.id.as_str() == "asset:natsu:portrait"
    ));
    let files = Files::of(&modified, &["images/ninjas/natsu-face.png"]);
    let evaluation = evaluate_on(&modified, &restore, &files);
    assert!(evaluation.change.entries.iter().any(|e| e.path == "/name"));
    let plan = apply_with(&modified, &restore, &files, true).unwrap();
    assert_eq!(plan.operation, Operation::RestoreOriginal);
    let restored = after(&plan, 3);
    let entry = game_data_entries(&restored, None, Some(&seed()))
        .into_iter()
        .find(|e| e.id == NATSU)
        .unwrap();
    assert!(!entry.locally_modified && !entry.media_modified && !entry.restorable);
    // From a package baseline (the upstream snapshot the store keeps): its canonical document.
    let baseline = serde_json::to_value(seed().snapshot()).unwrap();
    let from_package = restore_original_draft(NATSU, &modified, Some(&baseline), None).unwrap();
    assert!(from_package.origin_label.unwrap().starts_with("package "));
    let entry = game_data_entries(&modified, Some(&baseline), None)
        .into_iter()
        .find(|e| e.id == NATSU)
        .unwrap();
    assert_eq!(entry.origin, ContentOrigin::Package);
    // Custom content has no original: never invented.
    let custom = after(
        &apply(
            &original,
            &new_draft(ContentKind::NinjaDefinition, &original),
            true,
        )
        .unwrap(),
        2,
    );
    assert!(
        restore_original_draft(
            "ninja:custom:new_ninja",
            &custom,
            Some(&baseline),
            Some(&seed())
        )
        .is_err()
    );
}

#[test]
fn drafts_made_before_this_milestone_still_deserialize() {
    // A Draft without `media` (memory of an older frontend) is a Draft without image changes.
    let draft: Draft = serde_json::from_value(json!({
        "kind": "ninja_definition", "mode": "EDIT", "target_id": NATSU, "base_revision": 1,
        "document": "{}", "origin": "MANUAL"
    }))
    .unwrap();
    assert!(draft.media.is_empty());
}
