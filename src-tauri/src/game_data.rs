//! Game Data Manager over IPC. Everything here READS: the Audit (first milestone) and the Drafts
//! (second milestone: New, Edit, Duplicate, Import JSON, Validate, Preview). A Draft lives in the
//! frontend's memory and travels to these commands to be evaluated; no command of this module (or
//! of any other) applies, archives, restores or deletes catalogue content, stages media or touches
//! the stats registry. The runtime write path (`GeneratorState::write_catalogue`) is prepared but
//! not exposed.
use crate::{ApiError, DesktopState, UserDataState, media::MediaRoot};
use application::{
    catalogue::{ContentKind, InMemoryCatalogue, StoredCatalogue, import_catalogue},
    catalogue_audit::{
        AuditInput, AuditReport, MediaFiles, MediaProbe, MediaRoots, UserDataAudit, audit,
        audit_user_data,
    },
    desktop::reference_catalogue,
    draft::{
        Draft, DraftEnvironment, DraftEvaluation, DraftImpact, DraftVocabulary, draft_vocabulary,
        duplicate_draft, edit_draft, evaluate, import_draft, new_draft, rebase_draft,
        reference_ids, user_data_references,
    },
    issue::ValidationIssue,
};
use domain::AssetRelativePath;
use serde::Serialize;
use serde_json::Value;

/// Media roots that could not be resolved: every registered file is reported as unusable.
struct NoRoots(String);
impl MediaFiles for NoRoots {
    fn probe(&self, _: &AssetRelativePath) -> MediaProbe {
        MediaProbe::Unreadable(format!("media roots unavailable: {}", self.0))
    }
    fn installed_files(&self) -> Option<Vec<String>> {
        None
    }
}

/// The catalogue as it is stored now (read without validating it) and, when asked, the baseline
/// of its installed package.
fn read_stored(
    catalogue: &DesktopState,
    with_baseline: bool,
) -> Result<(StoredCatalogue, Option<Value>), ApiError> {
    catalogue.with(|repository| {
        let stored = repository
            .stored_catalogue()
            .map_err(ApiError::from_read)?
            .ok_or_else(|| ApiError::unavailable("Catalogue has not been imported"))?;
        let baseline = if with_baseline {
            repository
                .package_baseline(&stored.info.id)
                .map_err(ApiError::from_read)?
        } else {
            None
        };
        Ok((stored, baseline))
    })
}

/// The Audit of the catalogue as it is stored now. Reads the catalogue (unvalidated, so a catalogue
/// that no longer validates is still reported), the package baseline, the media roots (header
/// bytes only) and the user data (only to describe what no longer resolves). Writes nothing.
pub(crate) fn run_audit(
    catalogue: &DesktopState,
    user: &UserDataState,
    roots: &MediaRoot,
) -> Result<AuditReport, ApiError> {
    let (stored, baseline) = read_stored(catalogue, true)?;
    let seed = reference_catalogue()
        .map_err(ApiError::from_read)?
        .snapshot()
        .clone();
    // Saved user data is described against the stored catalogue (when it validates), without
    // holding the catalogue's lock.
    let user_data = match stored.validate() {
        Ok(validated) => {
            let mut current = InMemoryCatalogue::default();
            import_catalogue(&mut current, &validated).map_err(ApiError::from_read)?;
            match user.with(|u| audit_user_data(&current, &*u).map_err(ApiError::from_read)) {
                Ok(issues) => UserDataAudit::Checked(issues),
                Err(e) => UserDataAudit::Unavailable(e.message),
            }
        }
        Err(_) => UserDataAudit::Unavailable(
            "the stored catalogue does not validate (see its errors)".into(),
        ),
    };
    let report = |media: &dyn MediaFiles| {
        audit(&AuditInput {
            stored: &stored,
            baseline: baseline.as_ref(),
            seed: Some(&seed),
            media,
            user_data: &user_data,
        })
    };
    Ok(match &roots.0 {
        Ok(list) => report(&MediaRoots::new(list.clone(), roots.1)),
        Err(e) => report(&NoRoots(e.clone())),
    })
}

#[tauri::command]
pub async fn audit_catalogue(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    roots: tauri::State<'_, MediaRoot>,
) -> Result<AuditReport, ApiError> {
    let (catalogue, user) = (catalogue.inner().clone(), user.inner().clone());
    let roots = MediaRoot(roots.0.clone(), roots.1);
    tauri::async_runtime::spawn_blocking(move || run_audit(&catalogue, &user, &roots))
        .await
        .map_err(ApiError::unavailable)?
}

// ---- Drafts (second milestone). Every command below reads; none writes.

async fn on_stored<T: Send + 'static>(
    catalogue: &DesktopState,
    work: impl FnOnce(&StoredCatalogue) -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    let catalogue = catalogue.clone();
    tauri::async_runtime::spawn_blocking(move || work(&read_stored(&catalogue, false)?.0))
        .await
        .map_err(ApiError::unavailable)?
}
fn not_found(e: impl ToString) -> ApiError {
    ApiError {
        code: "NOT_FOUND",
        message: e.to_string(),
    }
}

/// A new Draft of `kind` (a proposal with a free custom ID), made on the current revision.
#[tauri::command]
pub async fn new_game_data_draft(
    catalogue: tauri::State<'_, DesktopState>,
    kind: ContentKind,
) -> Result<Draft, ApiError> {
    on_stored(catalogue.inner(), move |stored| Ok(new_draft(kind, stored))).await
}
/// A Draft of the stored definition `id`, starting from its stored text.
#[tauri::command]
pub async fn edit_game_data_draft(
    catalogue: tauri::State<'_, DesktopState>,
    id: String,
) -> Result<Draft, ApiError> {
    on_stored(catalogue.inner(), move |stored| {
        edit_draft(&id, stored).map_err(not_found)
    })
    .await
}
/// A Draft of a copy of the stored definition `id`, with new identities.
#[tauri::command]
pub async fn duplicate_game_data_draft(
    catalogue: tauri::State<'_, DesktopState>,
    id: String,
) -> Result<Draft, ApiError> {
    on_stored(catalogue.inner(), move |stored| {
        duplicate_draft(&id, stored).map_err(not_found)
    })
    .await
}
#[derive(Serialize)]
pub struct ImportOutcome {
    /// The Draft the text became; absent when the text was refused.
    pub draft: Option<Draft>,
    /// Why it was refused.
    pub issues: Vec<ValidationIssue>,
}
/// Import JSON -> Draft (never -> catalogue). `text` is what was pasted or the content of the
/// file the user chose (read by the frontend); `label` is that file's name.
#[tauri::command]
pub async fn import_game_data_draft(
    catalogue: tauri::State<'_, DesktopState>,
    text: String,
    label: Option<String>,
    as_edit: bool,
) -> Result<ImportOutcome, ApiError> {
    on_stored(catalogue.inner(), move |stored| {
        Ok(match import_draft(&text, label, as_edit, stored) {
            Ok(draft) => ImportOutcome {
                draft: Some(draft),
                issues: Vec::new(),
            },
            Err(issues) => ImportOutcome {
                draft: None,
                issues,
            },
        })
    })
    .await
}
/// The same Draft on the current revision (its document kept), to be validated again.
#[tauri::command]
pub async fn rebase_game_data_draft(
    catalogue: tauri::State<'_, DesktopState>,
    draft: Draft,
) -> Result<Draft, ApiError> {
    on_stored(catalogue.inner(), move |stored| {
        Ok(rebase_draft(draft, stored))
    })
    .await
}
/// The closed vocabularies of the Draft form.
#[tauri::command]
pub async fn get_game_data_vocabulary(
    catalogue: tauri::State<'_, DesktopState>,
) -> Result<DraftVocabulary, ApiError> {
    on_stored(catalogue.inner(), |stored| {
        draft_vocabulary(stored).map_err(ApiError::from_read)
    })
    .await
}

/// Validate + Preview: the Draft against the catalogue as stored now (overlay in memory), its
/// media (header bytes only) and what saved data refers to it. Writes nothing.
pub(crate) fn run_evaluation(
    catalogue: &DesktopState,
    user: &UserDataState,
    roots: &MediaRoot,
    draft: &Draft,
) -> Result<DraftEvaluation, ApiError> {
    let (stored, baseline) = read_stored(catalogue, true)?;
    let seed = reference_catalogue()
        .map_err(ApiError::from_read)?
        .snapshot()
        .clone();
    let ids = reference_ids(draft, &stored);
    let impact = match user.with(|u| user_data_references(&*u, &ids).map_err(ApiError::from_read)) {
        Ok(impact) => impact,
        Err(e) => DraftImpact {
            ids,
            user_data_message: Some(e.message),
            ..Default::default()
        },
    };
    let run = |media: &dyn MediaFiles| {
        evaluate(
            draft,
            &DraftEnvironment {
                stored: &stored,
                baseline: baseline.as_ref(),
                seed: Some(&seed),
                media,
                impact: impact.clone(),
            },
        )
    };
    Ok(match &roots.0 {
        Ok(list) => run(&MediaRoots::new(list.clone(), roots.1)),
        Err(e) => run(&NoRoots(e.clone())),
    })
}
#[tauri::command]
pub async fn evaluate_game_data_draft(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    roots: tauri::State<'_, MediaRoot>,
    draft: Draft,
) -> Result<DraftEvaluation, ApiError> {
    let (catalogue, user) = (catalogue.inner().clone(), user.inner().clone());
    let roots = MediaRoot(roots.0.clone(), roots.1);
    tauri::async_runtime::spawn_blocking(move || run_evaluation(&catalogue, &user, &roots, &draft))
        .await
        .map_err(ApiError::unavailable)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::issue::Severity;
    use std::path::Path;

    fn bundled() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets")
    }

    /// A first-run profile audits without errors through the command path, and the Audit leaves
    /// the catalogue, the user data and the media folder exactly as they were.
    #[test]
    fn the_audit_of_a_fresh_profile_has_no_errors_and_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let catalogue_path = dir.path().join("catalogue.sqlite");
        let user_path = dir.path().join("user-data.sqlite");
        let catalogue = DesktopState::new(Ok(crate::open_catalogue(&catalogue_path).unwrap()));
        let user = UserDataState::new(Ok(crate::open_user_data(&user_path).unwrap()));
        let before = (
            std::fs::read(&catalogue_path).unwrap(),
            std::fs::read(&user_path).unwrap(),
        );
        let roots = MediaRoot(Ok(vec![dir.path().join("assets"), bundled()]), Some(0));
        let report = run_audit(&catalogue, &user, &roots).unwrap();
        let errors: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(report.catalogue.revision, 1);
        assert_eq!(
            report.catalogue.identity,
            "unlimited-ninja-reference@0.6.0+r1"
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.code == "USER_DATA_SUMMARY")
        );
        assert_eq!(
            (
                std::fs::read(&catalogue_path).unwrap(),
                std::fs::read(&user_path).unwrap()
            ),
            before
        );
        assert!(!dir.path().join("assets").exists());
    }

    #[test]
    fn audit_failures_cross_the_command_boundary_as_renderable_errors() {
        let dir = tempfile::tempdir().unwrap();
        let user = UserDataState::new(Err(ApiError::unavailable("no user data")));
        let roots = MediaRoot(Ok(vec![bundled()]), None);
        let offline = DesktopState::new(Err(ApiError::unavailable("offline")));
        assert_eq!(
            run_audit(&offline, &user, &roots).unwrap_err().code,
            "DATABASE_UNAVAILABLE"
        );
        // Without user data or media roots the Audit still runs and says what it could not check.
        let catalogue = DesktopState::new(Ok(crate::open_catalogue(
            &dir.path().join("catalogue.sqlite"),
        )
        .unwrap()));
        let report = run_audit(&catalogue, &user, &MediaRoot(Err("gone".into()), None)).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.code == "USER_DATA_UNAVAILABLE")
        );
        assert!(
            report
                .findings
                .iter()
                .filter(|f| f.code == "ASSET_FILE_UNREADABLE")
                .all(|f| f.message.contains("media roots unavailable: gone"))
        );
    }

    /// Persistence safety of the second milestone: making, editing, validating, previewing,
    /// duplicating, importing, re-basing and dropping Drafts through the command paths changes no
    /// byte of the catalogue or the user data, no revision, and creates no media.
    #[test]
    fn drafts_never_write_the_catalogue_the_user_data_or_the_media() {
        use application::draft::{DraftMode, DraftStatus};
        let dir = tempfile::tempdir().unwrap();
        let catalogue_path = dir.path().join("catalogue.sqlite");
        let user_path = dir.path().join("user-data.sqlite");
        let catalogue = DesktopState::new(Ok(crate::open_catalogue(&catalogue_path).unwrap()));
        let user = UserDataState::new(Ok(crate::open_user_data(&user_path).unwrap()));
        let roots = MediaRoot(Ok(vec![dir.path().join("assets"), bundled()]), Some(0));
        let files = || {
            let mut names: Vec<_> = std::fs::read_dir(dir.path())
                .unwrap()
                .map(|e| e.unwrap().file_name())
                .collect();
            names.sort();
            (
                names,
                std::fs::read(&catalogue_path).unwrap(),
                std::fs::read(&user_path).unwrap(),
            )
        };
        let revision = || catalogue.with(|r| r.catalogue_revision().map_err(ApiError::from_read));
        let before = files();
        assert_eq!(revision().unwrap(), 1);
        let (stored, _) = read_stored(&catalogue, false).unwrap();
        let evaluate = |draft: &Draft| run_evaluation(&catalogue, &user, &roots, draft).unwrap();

        // Import an AI-made Ninja, change a value as the form would, validate, preview, drop it.
        let mut value: Value = serde_json::from_str(
            stored
                .documents
                .iter()
                .find(|d| d.contains("\"ninja:natsu_dragneel\""))
                .unwrap(),
        )
        .unwrap();
        value["id"] = serde_json::json!("ninja:custom:ai_natsu");
        let text = serde_json::to_string_pretty(&value).unwrap();
        let imported = import_draft(&text, Some("ai.json".into()), false, &stored).unwrap();
        let first = evaluate(&imported);
        assert!(first.preview.is_some());
        value["rating"] = serde_json::json!("UR");
        let edited = Draft {
            document: serde_json::to_string_pretty(&value).unwrap(),
            ..imported
        };
        assert_ne!(evaluate(&edited).status, DraftStatus::Invalid);
        // Edit, Duplicate and New of every kind, evaluated; a stale one re-based.
        for id in [
            "ninja:natsu_dragneel",
            "equipment_set:izanami",
            "accessory_set:senju",
        ] {
            let draft = edit_draft(id, &stored).unwrap();
            assert_eq!(evaluate(&draft).status, DraftStatus::NoChanges, "{id}");
            let copy = duplicate_draft(id, &stored).unwrap();
            assert_eq!(copy.mode, DraftMode::Duplicate);
            evaluate(&copy);
        }
        for kind in [
            ContentKind::NinjaDefinition,
            ContentKind::EquipmentSetDefinition,
            ContentKind::AccessorySetDefinition,
        ] {
            evaluate(&new_draft(kind, &stored));
        }
        let mut stale = edit_draft("ninja:natsu_dragneel", &stored).unwrap();
        stale.base_revision = 0;
        assert_eq!(evaluate(&stale).status, DraftStatus::StaleRevision);
        assert_eq!(rebase_draft(stale, &stored).base_revision, 1);
        drop(edited);

        assert_eq!(revision().unwrap(), 1);
        assert_eq!(files(), before);
        assert!(!dir.path().join("assets").exists());
    }
}
