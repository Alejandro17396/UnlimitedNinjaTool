//! Game Data Manager over IPC: the Audit (first milestone), the Drafts (second milestone: New,
//! Edit, Duplicate, Import JSON, Validate, Preview) and, since the third milestone, the runtime
//! writes: Apply, Archive/Unarchive, Delete (custom content), Restore original, Restore backup,
//! plus image staging and the Backups list (docs/41).
//!
//! Every write goes through `run_write`: under `GeneratorState::write_catalogue` (snapshot lock,
//! then catalogue lock) it reads the stored catalogue, plans the write purely
//! (`application::catalogue_apply`, which re-checks the revision and re-validates), installs the
//! staged images it needs, takes the mandatory labelled backup, and stores the plan in one
//! transaction that checks the revision again. Any refusal or failure leaves the catalogue, the
//! revision and every cache as they were. `user-data.sqlite` is only read (references).
use crate::{
    ApiError, DesktopState, UserDataState,
    assets_staging::{StagedImage, StagingArea},
    generators::GeneratorState,
    media::MediaRoot,
};
use application::{
    catalogue::{ContentKind, InMemoryCatalogue, StoredCatalogue, import_catalogue},
    catalogue_apply::{
        GameDataEntry, Operation, WritePlan, WriteRefusal, definition_ids, game_data_entries,
        plan_apply, plan_archive, plan_delete,
    },
    catalogue_audit::{
        AuditInput, AuditReport, MediaFiles, MediaProbe, MediaRoots, UserDataAudit, audit,
        audit_user_data,
    },
    desktop::reference_catalogue,
    draft::{
        Draft, DraftEnvironment, DraftEvaluation, DraftImpact, DraftVocabulary, draft_vocabulary,
        duplicate_draft, edit_draft, evaluate, import_draft, new_draft, rebase_draft,
        reference_ids, restore_original_draft, user_data_references,
    },
    issue::ValidationIssue,
    user_data::now_utc,
};
use domain::AssetRelativePath;
use persistence::{
    BackupInfo, BackupLabel, RuntimeWriteError, SqliteCatalogue,
    backups::{self},
};
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;

/// The data folder and where catalogue backups go (`<data>/backups`).
pub struct DataPaths {
    data: Option<PathBuf>,
}
impl DataPaths {
    pub fn new(data: Option<&PathBuf>) -> Self {
        Self {
            data: data.cloned(),
        }
    }
    pub(crate) fn data(&self) -> Result<PathBuf, ApiError> {
        self.data
            .clone()
            .ok_or_else(|| ApiError::unavailable("The data folder is unavailable"))
    }
    pub(crate) fn backups(&self) -> Result<PathBuf, ApiError> {
        let backups = self.data()?.join("backups");
        std::fs::create_dir_all(&backups).map_err(ApiError::unavailable)?;
        Ok(backups)
    }
}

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

/// Runs `work` with the media roots as a Draft sees them: the installed and bundled roots, plus
/// the staging folder for images chosen but not applied yet.
fn with_media<T>(
    roots: &MediaRoot,
    staging: &StagingArea,
    work: impl FnOnce(&dyn MediaFiles) -> T,
) -> T {
    match &roots.0 {
        Ok(list) => {
            let roots = MediaRoots::new(list.clone(), roots.1);
            work(&staging.with_roots(&roots))
        }
        Err(e) => work(&NoRoots(e.clone())),
    }
}

/// Validate + Preview: the Draft against the catalogue as stored now (overlay in memory), its
/// media (header bytes only) and what saved data refers to it. Writes nothing.
pub(crate) fn run_evaluation(
    catalogue: &DesktopState,
    user: &UserDataState,
    roots: &MediaRoot,
    staging: &StagingArea,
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
    Ok(with_media(roots, staging, run))
}
#[tauri::command]
pub async fn evaluate_game_data_draft(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    roots: tauri::State<'_, MediaRoot>,
    staging: tauri::State<'_, StagingArea>,
    draft: Draft,
) -> Result<DraftEvaluation, ApiError> {
    let (catalogue, user) = (catalogue.inner().clone(), user.inner().clone());
    let roots = MediaRoot(roots.0.clone(), roots.1);
    let staging = staging.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        run_evaluation(&catalogue, &user, &roots, &staging, &draft)
    })
    .await
    .map_err(ApiError::unavailable)?
}

// ---- Runtime writes (third milestone).

/// What a successful write did.
#[derive(Debug, Clone, Serialize)]
pub struct WriteOutcome {
    pub operation: Operation,
    pub content_id: Option<String>,
    pub content_name: Option<String>,
    pub previous_revision: u64,
    /// The catalogue's new revision (exactly `previous_revision + 1`).
    pub revision: u64,
    /// `pack@version+rN` of the new catalogue.
    pub identity: String,
    /// The backup taken before the write (its file name in the Backups list).
    pub backup: String,
    /// Images installed into the media folder for this write.
    pub installed_images: usize,
    /// Warnings the user confirmed.
    pub warnings: usize,
}
/// A write either happened (`outcome`) or was refused with its reasons (`refusal`); a storage
/// failure is an `ApiError`. In both non-success cases nothing was written.
#[derive(Debug, Clone, Serialize)]
pub struct WriteResponse {
    pub outcome: Option<WriteOutcome>,
    pub refusal: Option<WriteRefusal>,
}
fn refused(refusal: WriteRefusal) -> WriteResponse {
    WriteResponse {
        outcome: None,
        refusal: Some(refusal),
    }
}
fn stored_and_baseline(
    repository: &SqliteCatalogue,
) -> Result<(StoredCatalogue, Option<Value>), ApiError> {
    let stored = repository
        .stored_catalogue()
        .map_err(ApiError::from_read)?
        .ok_or_else(|| ApiError::unavailable("Catalogue has not been imported"))?;
    let baseline = repository
        .package_baseline(&stored.info.id)
        .map_err(ApiError::from_read)?;
    Ok((stored, baseline))
}
fn seed() -> Result<application::catalogue::ValidatedCatalogue, ApiError> {
    reference_catalogue().map_err(ApiError::from_read)
}

/// The one runtime write sequence (module documentation): plan (refusals return as such), install
/// the staged images, mandatory backup, one transaction with the optimistic lock, retention.
pub(crate) fn run_write(
    catalogue: &DesktopState,
    generators: &GeneratorState,
    paths: &DataPaths,
    staging: &StagingArea,
    plan: impl FnOnce(
        &StoredCatalogue,
        Option<&Value>,
    ) -> Result<Result<WritePlan, WriteRefusal>, ApiError>,
) -> Result<WriteResponse, ApiError> {
    let backups = paths.backups()?;
    generators.write_catalogue(catalogue, |repository| {
        let (stored, baseline) = stored_and_baseline(repository)?;
        let plan = match plan(&stored, baseline.as_ref())? {
            Ok(plan) => plan,
            Err(refusal) => return Ok(refused(refusal)),
        };
        // 1. Media first: outside SQL, content-addressed; an orphan after a failure is harmless.
        let installed = staging.install(&plan.staged)?;
        // 2. The mandatory backup: if it fails, nothing is written.
        let label = BackupLabel {
            operation: plan.operation.code().into(),
            content_id: Some(plan.content_id.clone()),
            content_name: Some(plan.content_name.clone()),
        };
        let backup = repository
            .backup_labelled(&backups, plan.operation.reason(), Some(&label))
            .map_err(|e| ApiError {
                code: "BACKUP_FAILED",
                message: format!("The backup could not be taken, so nothing was changed: {e}"),
            })?;
        // 3. One transaction: revision checked again, catalogue + state + revision + 1.
        let revision =
            match repository.write_runtime(plan.expected_revision, &plan.catalogue, &plan.states) {
                Ok(revision) => revision,
                Err(error) => {
                    return match error.downcast_ref::<RuntimeWriteError>() {
                        Some(RuntimeWriteError::Stale { .. }) => Ok(refused(WriteRefusal {
                            code: "STALE_REVISION",
                            message: application::catalogue_apply::STALE_MESSAGE.into(),
                            issues: Vec::new(),
                        })),
                        Some(RuntimeWriteError::Unchanged) => Ok(refused(WriteRefusal {
                            code: "NO_CHANGES",
                            message: error.to_string(),
                            issues: Vec::new(),
                        })),
                        None => Err(ApiError {
                            code: "WRITE_FAILED",
                            message: format!(
                                "The catalogue was not changed (rolled back): {error}"
                            ),
                        }),
                    };
                }
            };
        // 4. Retention, never touching the backup just taken.
        let _ = backups::prune(&backups, std::slice::from_ref(&backup));
        // Staged files now installed are no longer needed in the staging area.
        staging.discard(
            &plan
                .staged
                .iter()
                .map(|f| f.file_name.clone())
                .collect::<Vec<_>>(),
        );
        Ok(WriteResponse {
            outcome: Some(WriteOutcome {
                operation: plan.operation,
                content_id: Some(plan.content_id),
                content_name: Some(plan.content_name),
                previous_revision: plan.expected_revision,
                revision,
                identity: format!("{}@{}+r{revision}", stored.info.id, stored.info.version),
                backup: file_name(&backup),
                installed_images: installed.len(),
                warnings: plan.warnings.len(),
            }),
            refusal: None,
        })
    })
}
fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[tauri::command]
pub async fn list_game_data_statuses(
    catalogue: tauri::State<'_, DesktopState>,
) -> Result<Vec<application::status_management::StatusEntry>, ApiError> {
    let catalogue = catalogue.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (stored, _) = read_stored(&catalogue, false)?;
        application::status_management::list(&stored).map_err(ApiError::from_read)
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn validate_game_data_status(
    catalogue: tauri::State<'_, DesktopState>,
    draft: application::status_management::StatusDraft,
) -> Result<Option<WriteRefusal>, ApiError> {
    let catalogue = catalogue.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (stored, _) = read_stored(&catalogue, false)?;
        Ok(application::status_management::plan_save(&draft, &stored).err())
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn save_game_data_status(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    paths: tauri::State<'_, DataPaths>,
    staging: tauri::State<'_, StagingArea>,
    draft: application::status_management::StatusDraft,
) -> Result<WriteResponse, ApiError> {
    let (catalogue, generators, staging) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        staging.inner().clone(),
    );
    let paths = DataPaths::new(paths.data.as_ref());
    tauri::async_runtime::spawn_blocking(move || {
        run_write(&catalogue, &generators, &paths, &staging, |stored, _| {
            Ok(application::status_management::plan_save(&draft, stored))
        })
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn game_data_status_references(
    catalogue: tauri::State<'_, DesktopState>,
    id: String,
) -> Result<Vec<application::status_management::StatusReferenceEntry>, ApiError> {
    let catalogue = catalogue.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (stored, _) = read_stored(&catalogue, false)?;
        application::status_management::references(&stored, &id).map_err(ApiError::from_read)
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn delete_game_data_status(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    paths: tauri::State<'_, DataPaths>,
    staging: tauri::State<'_, StagingArea>,
    id: String,
    expected_revision: u64,
) -> Result<WriteResponse, ApiError> {
    let (catalogue, generators, staging) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        staging.inner().clone(),
    );
    let paths = DataPaths::new(paths.data.as_ref());
    tauri::async_runtime::spawn_blocking(move || {
        run_write(&catalogue, &generators, &paths, &staging, |stored, _| {
            Ok(application::status_management::plan_delete(
                stored,
                &id,
                expected_revision,
            ))
        })
    })
    .await
    .map_err(ApiError::unavailable)?
}

/// Every stored definition with its provenance and local state (archived ones included).
#[tauri::command]
pub async fn list_game_data_entries(
    catalogue: tauri::State<'_, DesktopState>,
    kind: Option<ContentKind>,
) -> Result<Vec<GameDataEntry>, ApiError> {
    let catalogue = catalogue.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (stored, baseline) = read_stored(&catalogue, true)?;
        let seed = seed()?;
        let mut entries = game_data_entries(&stored, baseline.as_ref(), Some(&seed));
        if let Some(kind) = kind {
            entries.retain(|e| e.kind == kind);
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        Ok(entries)
    })
    .await
    .map_err(ApiError::unavailable)?
}
/// A Draft that restores the original (package or seed) version of `id`, to preview and apply.
#[tauri::command]
pub async fn restore_original_game_data_draft(
    catalogue: tauri::State<'_, DesktopState>,
    id: String,
) -> Result<Draft, ApiError> {
    let catalogue = catalogue.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (stored, baseline) = read_stored(&catalogue, true)?;
        restore_original_draft(&id, &stored, baseline.as_ref(), Some(&seed()?)).map_err(not_found)
    })
    .await
    .map_err(ApiError::unavailable)?
}

/// Apply a Draft (Create, Edit, Duplicate, Restore original). `confirm_warnings`: the user
/// confirmed the Draft's warnings.
pub(crate) fn run_apply(
    catalogue: &DesktopState,
    generators: &GeneratorState,
    paths: &DataPaths,
    roots: &MediaRoot,
    staging: &StagingArea,
    draft: &Draft,
    confirm_warnings: bool,
) -> Result<WriteResponse, ApiError> {
    let seed = seed()?;
    let now = now_utc();
    run_write(catalogue, generators, paths, staging, |stored, baseline| {
        Ok(with_media(roots, staging, |media| {
            plan_apply(
                draft,
                &DraftEnvironment {
                    stored,
                    baseline,
                    seed: Some(seed.snapshot()),
                    media,
                    impact: DraftImpact::default(),
                },
                confirm_warnings,
                &now,
            )
        }))
    })
}
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn apply_game_data_draft(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    paths: tauri::State<'_, DataPaths>,
    roots: tauri::State<'_, MediaRoot>,
    staging: tauri::State<'_, StagingArea>,
    draft: Draft,
    confirm_warnings: bool,
) -> Result<WriteResponse, ApiError> {
    let (catalogue, generators) = (catalogue.inner().clone(), generators.inner().clone());
    let paths = DataPaths::new(paths.data.as_ref());
    let roots = MediaRoot(roots.0.clone(), roots.1);
    let staging = staging.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        run_apply(
            &catalogue,
            &generators,
            &paths,
            &roots,
            &staging,
            &draft,
            confirm_warnings,
        )
    })
    .await
    .map_err(ApiError::unavailable)?
}

/// Archive or unarchive a definition, made on `expected_revision`.
#[tauri::command]
pub async fn archive_game_data_entry(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    paths: tauri::State<'_, DataPaths>,
    staging: tauri::State<'_, StagingArea>,
    id: String,
    archived: bool,
    expected_revision: u64,
) -> Result<WriteResponse, ApiError> {
    let (catalogue, generators) = (catalogue.inner().clone(), generators.inner().clone());
    let paths = DataPaths::new(paths.data.as_ref());
    let staging = staging.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let now = now_utc();
        run_write(&catalogue, &generators, &paths, &staging, |stored, _| {
            Ok(plan_archive(stored, &id, archived, expected_revision, &now))
        })
    })
    .await
    .map_err(ApiError::unavailable)?
}

/// What refers to a definition (saved data and other definitions): shown before Delete.
#[derive(Debug, Clone, Serialize)]
pub struct DeleteImpact {
    pub impact: DraftImpact,
    pub deletable: bool,
    pub refusal: Option<WriteRefusal>,
}
fn user_references(user: &UserDataState, ids: Vec<String>) -> DraftImpact {
    match user.with(|u| user_data_references(&*u, &ids).map_err(ApiError::from_read)) {
        Ok(impact) => impact,
        Err(e) => DraftImpact {
            ids,
            user_data_message: Some(e.message),
            ..Default::default()
        },
    }
}
#[tauri::command]
pub async fn game_data_delete_impact(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    id: String,
) -> Result<DeleteImpact, ApiError> {
    let (catalogue, user) = (catalogue.inner().clone(), user.inner().clone());
    tauri::async_runtime::spawn_blocking(move || {
        let (stored, baseline) = read_stored(&catalogue, true)?;
        let mut impact = user_references(&user, definition_ids(&stored, &id));
        let plan = plan_delete(
            &stored,
            &id,
            stored.revision,
            baseline.as_ref(),
            Some(&seed()?),
            &impact,
        );
        impact
            .definitions
            .extend(application::draft::definitions_referencing(
                &stored,
                &impact.ids.clone(),
            ));
        Ok(DeleteImpact {
            impact,
            deletable: plan.is_ok(),
            refusal: plan.err(),
        })
    })
    .await
    .map_err(ApiError::unavailable)?
}
/// Delete a custom definition for good (refused for package/seed content and when referenced).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn delete_game_data_entry(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    user: tauri::State<'_, UserDataState>,
    paths: tauri::State<'_, DataPaths>,
    staging: tauri::State<'_, StagingArea>,
    id: String,
    expected_revision: u64,
) -> Result<WriteResponse, ApiError> {
    let (catalogue, generators, user) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        user.inner().clone(),
    );
    let paths = DataPaths::new(paths.data.as_ref());
    let staging = staging.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let seed = seed()?;
        run_write(
            &catalogue,
            &generators,
            &paths,
            &staging,
            |stored, baseline| {
                // Lock order: catalogue (held by the write), then user data.
                let impact = user_references(&user, definition_ids(stored, &id));
                Ok(plan_delete(
                    stored,
                    &id,
                    expected_revision,
                    baseline,
                    Some(&seed),
                    &impact,
                ))
            },
        )
    })
    .await
    .map_err(ApiError::unavailable)?
}

/// The catalogue backups (runtime ones and those in the data folder), newest first.
#[tauri::command]
pub async fn list_catalogue_backups(
    paths: tauri::State<'_, DataPaths>,
) -> Result<Vec<BackupInfo>, ApiError> {
    let paths = DataPaths::new(paths.data.as_ref());
    tauri::async_runtime::spawn_blocking(move || {
        backups::list(&paths.backups()?, &paths.data()?).map_err(ApiError::from_read)
    })
    .await
    .map_err(ApiError::unavailable)?
}
/// Restore the catalogue of a backup: backup of the current state first (`pre-restore`), then the
/// backup's catalogue becomes the next revision; snapshot and sessions are invalidated. User data
/// and media are not touched (media are additive: the restored catalogue just links what it
/// linked then).
pub(crate) fn run_restore_backup(
    catalogue: &DesktopState,
    generators: &GeneratorState,
    paths: &DataPaths,
    file: &str,
    expected_revision: u64,
) -> Result<WriteResponse, ApiError> {
    let (backups_dir, data) = (paths.backups()?, paths.data()?);
    let source = backups::locate(&backups_dir, &data, file).map_err(not_found)?;
    generators.write_catalogue(catalogue, |repository| {
        let current = repository
            .catalogue_revision()
            .map_err(ApiError::from_read)?;
        if current != expected_revision {
            return Ok(refused(WriteRefusal {
                code: "STALE_REVISION",
                message: "Catalogue changed since the Backups list was read. Refresh it before restoring.".into(),
                issues: Vec::new(),
            }));
        }
        let info = stored_and_baseline(repository)?.0.info;
        let label = BackupLabel {
            operation: Operation::RestoreBackup.code().into(),
            content_id: None,
            content_name: Some(file.to_owned()),
        };
        let pre = repository
            .backup_labelled(&backups_dir, Operation::RestoreBackup.reason(), Some(&label))
            .map_err(|e| ApiError {
                code: "BACKUP_FAILED",
                message: format!("The pre-restore backup could not be taken, so nothing was restored: {e}"),
            })?;
        let revision = repository.restore_from(&source, &data).map_err(|e| ApiError {
            code: "RESTORE_FAILED",
            message: format!("The backup was not restored; the catalogue is unchanged: {e}"),
        })?;
        let _ = backups::prune(&backups_dir, &[pre.clone(), source.clone()]);
        let identity = stored_and_baseline(repository)
            .map(|(s, _)| format!("{}@{}+r{revision}", s.info.id, s.info.version))
            .unwrap_or_else(|_| format!("{}@{}+r{revision}", info.id, info.version));
        Ok(WriteResponse {
            outcome: Some(WriteOutcome {
                operation: Operation::RestoreBackup,
                content_id: None,
                content_name: Some(file.to_owned()),
                previous_revision: current,
                revision,
                identity,
                backup: file_name(&pre),
                installed_images: 0,
                warnings: 0,
            }),
            refusal: None,
        })
    })
}
#[tauri::command]
pub async fn restore_catalogue_backup(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    paths: tauri::State<'_, DataPaths>,
    file_name: String,
    expected_revision: u64,
) -> Result<WriteResponse, ApiError> {
    let (catalogue, generators) = (catalogue.inner().clone(), generators.inner().clone());
    let paths = DataPaths::new(paths.data.as_ref());
    tauri::async_runtime::spawn_blocking(move || {
        run_restore_backup(
            &catalogue,
            &generators,
            &paths,
            &file_name,
            expected_revision,
        )
    })
    .await
    .map_err(ApiError::unavailable)?
}

/// The stored catalogue's revision and identity (the frontend's refresh check).
#[derive(Debug, Clone, Serialize)]
pub struct RevisionDto {
    pub revision: u64,
    pub identity: String,
}
#[tauri::command]
pub async fn get_catalogue_revision(
    catalogue: tauri::State<'_, DesktopState>,
) -> Result<RevisionDto, ApiError> {
    let catalogue = catalogue.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        catalogue.with(|repository| {
            let stored = repository
                .stored_catalogue()
                .map_err(ApiError::from_read)?
                .ok_or_else(|| ApiError::unavailable("Catalogue has not been imported"))?;
            Ok(RevisionDto {
                revision: stored.revision,
                identity: format!(
                    "{}@{}+r{}",
                    stored.info.id, stored.info.version, stored.revision
                ),
            })
        })
    })
    .await
    .map_err(ApiError::unavailable)?
}

/// Native file picker -> staged image (`None` when the user cancels). The path never leaves Rust.
/// Debug builds used by the desktop smokes can answer from `UNLIMITED_NINJA_TEST_PICK_FILE`: a
/// text file holding the path to "choose" (the dialog cannot be driven by a test).
#[tauri::command]
pub async fn pick_game_data_image(
    app: tauri::AppHandle,
    staging: tauri::State<'_, StagingArea>,
) -> Result<Option<StagedImage>, ApiError> {
    let staging = staging.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(debug_assertions)]
        if let Some(answer) = std::env::var_os("UNLIMITED_NINJA_TEST_PICK_FILE") {
            let chosen = std::fs::read_to_string(answer).map_err(ApiError::unavailable)?;
            let chosen = chosen.trim();
            return if chosen.is_empty() {
                Ok(None)
            } else {
                staging.stage_path(std::path::Path::new(chosen)).map(Some)
            };
        }
        use tauri::Manager;
        use tauri_plugin_dialog::DialogExt;
        let mut dialog = app
            .dialog()
            .file()
            .set_title("Choose an image")
            .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp"])
            .add_filter("All files", &["*"]);
        // Owned by the application's window: it opens in front of it and is modal to it.
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        let Some(picked) = dialog.blocking_pick_file() else {
            return Ok(None);
        };
        let path = picked
            .into_path()
            .map_err(|e| ApiError::invalid(format!("The chosen file cannot be read: {e}")))?;
        staging.stage_path(&path).map(Some)
    })
    .await
    .map_err(ApiError::unavailable)?
}
/// Removes staged images no Draft needs any more (a Draft closed, an image replaced or removed).
#[tauri::command]
pub async fn discard_staged_images(
    staging: tauri::State<'_, StagingArea>,
    files: Vec<String>,
) -> Result<(), ApiError> {
    staging.discard(&files);
    Ok(())
}

#[cfg(test)]
#[path = "game_data_tests.rs"]
mod write_tests;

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
        let staging = StagingArea::new(Some(&dir.path().to_path_buf()));
        let evaluate =
            |draft: &Draft| run_evaluation(&catalogue, &user, &roots, &staging, draft).unwrap();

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
