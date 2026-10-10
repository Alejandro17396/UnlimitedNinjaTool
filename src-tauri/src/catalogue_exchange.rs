//! Native offline exchange: select -> verify -> preview -> confirm -> backup -> transactional merge.
use crate::{
    ApiError, DesktopState,
    game_data::{DataPaths, WriteOutcome},
    generators::GeneratorState,
    media::MediaRoot,
};
use application::{
    catalogue::StoredCatalogue,
    catalogue_apply::Operation,
    catalogue_update::{self, UpdateReport},
};
use persistence::{
    BackupLabel, RuntimeWriteError,
    catalogue_transfer::{self, PreparedPackage},
};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

#[derive(Clone, Default)]
pub struct ExchangeState(Arc<Mutex<Option<Arc<PreparedPackage>>>>);
#[derive(Serialize)]
pub struct Change {
    id: String,
    name: String,
    area: String,
}
#[derive(Serialize)]
pub struct Preview {
    token: String,
    file_name: String,
    base_revision: u64,
    added: Vec<Change>,
    updated: Vec<Change>,
    conflicts: Vec<Change>,
    unchanged: usize,
    has_changes: bool,
    already_applied: bool,
}
#[derive(Serialize)]
pub struct ExportResult {
    path: String,
    definitions: usize,
    images: usize,
}

fn stored(repo: &persistence::SqliteCatalogue) -> Result<StoredCatalogue, ApiError> {
    repo.stored_catalogue()
        .map_err(ApiError::from_read)?
        .ok_or_else(|| ApiError::unavailable("Catalogue unavailable"))
}
fn baseline(
    repo: &persistence::SqliteCatalogue,
    incoming: &PreparedPackage,
) -> Result<Option<Value>, ApiError> {
    if let Some(value) = repo
        .package_baseline(&incoming.catalogue.info().id)
        .map_err(ApiError::from_read)?
    {
        return Ok(Some(value));
    }
    // A new installation already has the embedded seed. It is its original, not a local edit.
    let seed = application::desktop::reference_catalogue().map_err(ApiError::from_read)?;
    Ok(Some(
        serde_json::to_value(seed.snapshot()).map_err(ApiError::unavailable)?,
    ))
}
fn preview(
    repo: &persistence::SqliteCatalogue,
    package: &PreparedPackage,
) -> Result<Preview, ApiError> {
    let current = stored(repo)?;
    if repo
        .package_received(&package.token)
        .map_err(ApiError::from_read)?
    {
        return Ok(Preview {
            token: package.token.clone(),
            file_name: package.file_name.clone(),
            base_revision: current.revision,
            added: Vec::new(),
            updated: Vec::new(),
            conflicts: Vec::new(),
            unchanged: current.documents.len(),
            has_changes: false,
            already_applied: true,
        });
    }
    let baseline = baseline(repo, package)?;
    let (_, report) = catalogue_update::plan_update(
        Some(current.validate().map_err(ApiError::from_read)?.snapshot()),
        &package.catalogue,
        baseline.as_ref(),
    )
    .map_err(ApiError::from_read)?;
    let mut names = BTreeMap::new();
    for snapshot in [
        current.validate().map_err(ApiError::from_read)?.snapshot(),
        package.catalogue.snapshot(),
    ] {
        for content in &snapshot.contents {
            let entry = application::catalogue::entry(content);
            names.insert(entry.id.0, entry.name);
            let value = serde_json::to_value(content).map_err(ApiError::unavailable)?;
            if let Some(pieces) = value["pieces"].as_array() {
                for piece in pieces {
                    if let (Some(id), Some(name)) = (piece["id"].as_str(), piece["name"].as_str()) {
                        names.insert(id.into(), name.into());
                    }
                }
            }
        }
        for stat in &snapshot.stats.stats {
            names.insert(stat.id.0.clone(), stat.display_name.clone());
        }
        for status in &snapshot.stats.statuses {
            names.insert(status.id.clone(), status.display_name.clone());
        }
    }
    let changes = |ids: Vec<String>| {
        ids.into_iter()
            .map(|label| {
                let (area, id) = label.split_once(':').unwrap_or(("content", label.as_str()));
                let lookup = id.split('|').next().unwrap_or(id).trim_matches('"');
                Change {
                    name: names.get(lookup).cloned().unwrap_or_else(|| id.to_owned()),
                    id: id.into(),
                    area: area.into(),
                }
            })
            .collect()
    };
    let has_changes = !report.added.is_empty() || !report.updated.is_empty();
    Ok(Preview {
        token: package.token.clone(),
        file_name: package.file_name.clone(),
        base_revision: current.revision,
        added: changes(report.added),
        updated: changes(report.updated),
        conflicts: changes(report.conflicts),
        unchanged: report.unchanged.len(),
        has_changes,
        already_applied: false,
    })
}
fn selected(
    app: &tauri::AppHandle,
    save: bool,
    spanish: bool,
) -> Result<Option<PathBuf>, ApiError> {
    #[cfg(debug_assertions)]
    if let Some(answer) = std::env::var_os(if save {
        "UNLIMITED_NINJA_TEST_EXPORT_PACKAGE"
    } else {
        "UNLIMITED_NINJA_TEST_IMPORT_PACKAGE"
    }) {
        let path = std::fs::read_to_string(answer).map_err(ApiError::unavailable)?;
        return Ok(if path.trim().is_empty() {
            None
        } else {
            Some(PathBuf::from(path.trim()))
        });
    }
    let mut dialog = app
        .dialog()
        .file()
        .add_filter("Unlimited Ninja catalogue", &["uncatalogue"])
        .set_title(match (save, spanish) {
            (true, true) => "Exportar catálogo",
            (false, true) => "Importar actualización",
            (true, false) => "Export catalogue",
            (false, false) => "Import update",
        });
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    if save {
        dialog = dialog.set_file_name("UnlimitedNinja.uncatalogue");
    }
    let chosen = if save {
        dialog.blocking_save_file()
    } else {
        dialog.blocking_pick_file()
    };
    chosen
        .map(|f| f.into_path().map_err(ApiError::invalid))
        .transpose()
}

#[tauri::command]
pub async fn export_catalogue_package(
    app: tauri::AppHandle,
    catalogue: tauri::State<'_, DesktopState>,
    roots: tauri::State<'_, MediaRoot>,
    paths: tauri::State<'_, DataPaths>,
    spanish: bool,
) -> Result<Option<ExportResult>, ApiError> {
    let catalogue = catalogue.inner().clone();
    let roots = roots.0.clone().map_err(ApiError::unavailable)?;
    let data = paths.data()?;
    tauri::async_runtime::spawn_blocking(move || {
        let Some(mut target) = selected(&app, true, spanish)? else {
            return Ok(None);
        };
        if target.extension().and_then(|x| x.to_str()) != Some("uncatalogue") {
            target.set_extension("uncatalogue");
        }
        let parent = target
            .parent()
            .ok_or_else(|| ApiError::invalid("Export folder missing"))?
            .canonicalize()
            .map_err(ApiError::unavailable)?;
        if parent.starts_with(data.canonicalize().map_err(ApiError::unavailable)?)
            || roots
                .iter()
                .filter_map(|r| r.canonicalize().ok())
                .any(|r| parent.starts_with(r))
        {
            return Err(ApiError::invalid(
                "Choose an export folder outside the application's catalogue and media folders",
            ));
        }
        let source = catalogue.with(stored)?;
        catalogue_transfer::export(&source, &roots, &target).map_err(ApiError::from_read)?;
        Ok(Some(ExportResult {
            path: target.display().to_string(),
            definitions: source.documents.len(),
            images: source.assets.assets.len(),
        }))
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn preview_catalogue_package(
    app: tauri::AppHandle,
    catalogue: tauri::State<'_, DesktopState>,
    exchange: tauri::State<'_, ExchangeState>,
    spanish: bool,
) -> Result<Option<Preview>, ApiError> {
    let (catalogue, exchange) = (catalogue.inner().clone(), exchange.inner().clone());
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = selected(&app, false, spanish)? else {
            return Ok(None);
        };
        // A failed replacement cannot leave an older package available to Apply.
        *exchange.0.lock().map_err(ApiError::unavailable)? = None;
        let prepared = Arc::new(catalogue_transfer::read(&path).map_err(ApiError::from_read)?);
        let result = catalogue.with(|repo| preview(repo, &prepared))?;
        *exchange.0.lock().map_err(ApiError::unavailable)? = Some(prepared);
        Ok(Some(result))
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn apply_catalogue_package(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    exchange: tauri::State<'_, ExchangeState>,
    paths: tauri::State<'_, DataPaths>,
    token: String,
    expected_revision: u64,
) -> Result<WriteOutcome, ApiError> {
    let (catalogue, generators, exchange) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        exchange.inner().clone(),
    );
    let (data, backups) = (paths.data()?, paths.backups()?);
    tauri::async_runtime::spawn_blocking(move || {
        let package = exchange
            .0
            .lock()
            .map_err(ApiError::unavailable)?
            .clone()
            .filter(|p| p.token == token)
            .ok_or_else(|| ApiError::invalid("Select and preview the catalogue package again"))?;
        run_apply(
            &catalogue,
            &generators,
            &package,
            &data,
            &backups,
            expected_revision,
        )
    })
    .await
    .map_err(ApiError::unavailable)?
}

fn run_apply(
    catalogue: &DesktopState,
    generators: &GeneratorState,
    package: &PreparedPackage,
    data: &Path,
    backups: &Path,
    expected_revision: u64,
) -> Result<WriteOutcome, ApiError> {
    generators.write_catalogue(catalogue, |repo| {
            let plan = preview(repo, package)?;
            if plan.base_revision != expected_revision { return Err(ApiError { code: "STALE_REVISION", message: "Catalogue changed since the comparison. Select the package again to compare it.".into() }); }
            if !plan.has_changes { return Err(ApiError { code: "NO_CHANGES", message: "This package has no pending changes.".into() }); }
            let fallback = baseline(repo, package)?;
            // Check all destination bytes before any copy or SQL write.
            let installed_images = package.install_media(&data.join("assets")).map_err(ApiError::from_read)?;
            let backup = repo.backup_labelled(backups, "package", Some(&BackupLabel { operation: "IMPORT_PACKAGE".into(), content_id: None, content_name: Some(package.file_name.clone()) })).map_err(|e| ApiError { code: "BACKUP_FAILED", message: e.to_string() })?;
            let report: UpdateReport = repo.apply_shared_package(&package.catalogue, expected_revision, fallback.as_ref(), &package.token).map_err(|e| {
                if matches!(e.downcast_ref::<RuntimeWriteError>(), Some(RuntimeWriteError::Stale { .. })) { ApiError { code: "STALE_REVISION", message: e.to_string() } } else { ApiError::from_read(e) }
            })?;
            let current = stored(repo)?;
            let _ = persistence::backups::prune(backups, std::slice::from_ref(&backup));
            Ok(WriteOutcome { operation: Operation::ImportPackage, content_id: None, content_name: Some(package.file_name.clone()), previous_revision: expected_revision, revision: current.revision,
                identity: format!("{}@{}+r{}", current.info.id, current.info.version, current.revision), backup: backup.file_name().unwrap_or_default().to_string_lossy().into_owned(), installed_images, warnings: report.conflicts.len() })
        })
}

#[tauri::command]
pub fn discard_catalogue_package(
    exchange: tauri::State<'_, ExchangeState>,
) -> Result<(), ApiError> {
    *exchange.0.lock().map_err(ApiError::unavailable)? = None;
    Ok(())
}

#[tauri::command]
pub async fn export_catalogue_ai_guide(
    app: tauri::AppHandle,
    catalogue: tauri::State<'_, DesktopState>,
    spanish: bool,
) -> Result<Option<String>, ApiError> {
    let catalogue = catalogue.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(debug_assertions)]
        let test = std::env::var_os("UNLIMITED_NINJA_TEST_EXPORT_GUIDE")
            .map(std::fs::read_to_string)
            .transpose()
            .map_err(ApiError::unavailable)?;
        #[cfg(not(debug_assertions))]
        let test: Option<String> = None;
        let folder = if let Some(test) = test {
            if test.trim().is_empty() {
                return Ok(None);
            }
            PathBuf::from(test.trim())
        } else {
            let mut dialog = app.dialog().file().set_title(if spanish {
                "Elegir carpeta para la guía de IA"
            } else {
                "Choose a folder for the AI guide"
            });
            if let Some(window) = app.get_webview_window("main") {
                dialog = dialog.set_parent(&window);
            }
            let Some(picked) = dialog.blocking_pick_folder() else {
                return Ok(None);
            };
            picked.into_path().map_err(ApiError::invalid)?
        };
        let source = catalogue.with(stored)?;
        let folder_name = if spanish {
            "UnlimitedNinja-Guia-IA"
        } else {
            "UnlimitedNinja-AI-Guide"
        };
        let mut target = folder.join(folder_name);
        let mut number = 2;
        while target.exists() {
            target = folder.join(format!("{folder_name}-{number}"));
            number += 1;
        }
        export_guide(&source, &target, spanish).map_err(ApiError::from_read)?;
        Ok(Some(target.display().to_string()))
    })
    .await
    .map_err(ApiError::unavailable)?
}
fn export_guide(
    stored: &StoredCatalogue,
    target: &Path,
    spanish: bool,
) -> application::AppResult<()> {
    // Publish only a complete guide; a failed export leaves no partial output.
    if target.exists() {
        return Err("Guide folder already exists".into());
    }
    let staged = tempfile::tempdir_in(target.parent().ok_or("Guide folder missing")?)?;
    for (name, text) in [
        (
            if spanish { "LEEME.md" } else { "README.md" },
            if spanish {
                include_str!("../../docs/catalogue-ai-guide/LEEME.md")
            } else {
                include_str!("../../docs/catalogue-ai-guide/README.md")
            },
        ),
        (
            "content.schema.json",
            include_str!("../../schemas/content.schema.json"),
        ),
        (
            if spanish {
                "ejemplo-ninja.json"
            } else {
                "example-ninja.json"
            },
            include_str!("../../docs/catalogue-ai-guide/ejemplo-ninja.json"),
        ),
        (
            if spanish {
                "ejemplo-equipo.json"
            } else {
                "example-equipment.json"
            },
            include_str!("../../docs/catalogue-ai-guide/ejemplo-equipo.json"),
        ),
        (
            if spanish {
                "ejemplo-accesorios.json"
            } else {
                "example-accessories.json"
            },
            include_str!("../../docs/catalogue-ai-guide/ejemplo-accesorios.json"),
        ),
    ] {
        std::fs::write(staged.path().join(name), text)?;
    }
    std::fs::write(
        staged.path().join(if spanish {
            "vocabulario.json"
        } else {
            "vocabulary.json"
        }),
        serde_json::to_vec_pretty(&application::draft::draft_vocabulary(stored)?)?,
    )?;
    std::fs::write(
        staged.path().join(if spanish {
            "registro.json"
        } else {
            "registry.json"
        }),
        &stored.stats_json,
    )?;
    std::fs::rename(staged.path(), target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::SharedSnapshot;
    use application::{
        AppResult,
        catalogue::{ContentState, StoredCatalogue, import_catalogue},
    };
    use std::fs;

    #[test]
    fn runtime_exchange_checks_revision_backup_refresh_and_true_repeat_noop() -> AppResult<()> {
        let temp = tempfile::tempdir()?;
        let data = temp.path().join("profile");
        fs::create_dir(&data)?;
        let mut repo = persistence::SqliteCatalogue::open(&data.join("catalogue.sqlite"))?;
        let seed = application::desktop::reference_catalogue()?;
        import_catalogue(&mut repo, &seed)?;
        let mut source = StoredCatalogue::from(&seed);
        let mut document: Value = serde_json::from_str(&source.documents[0])?;
        document["name"] = serde_json::json!("New shared name");
        source.documents[0] = document.to_string();
        let file = temp.path().join("test.uncatalogue");
        catalogue_transfer::export(
            &source,
            &[Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets")],
            &file,
        )?;
        let package = catalogue_transfer::read(&file)?;
        let revision = repo.catalogue_revision()?;
        let mut states = BTreeMap::new();
        states.insert(
            "ninja:natsu_dragneel".into(),
            ContentState {
                archived: true,
                ..Default::default()
            },
        );
        repo.write_runtime(revision, &seed, &states)?;
        let catalogue = DesktopState::new(Ok(repo));
        let snapshots = SharedSnapshot::new();
        let generators = GeneratorState::new(snapshots.clone());
        let old = snapshots.get(&catalogue).unwrap();
        let user = data.join("user-data.sqlite");
        fs::write(&user, b"private saved data")?;
        let comparison = catalogue.with(|repo| preview(repo, &package)).unwrap();
        assert!(
            comparison
                .updated
                .iter()
                .any(|c| c.id == "ninja:natsu_dragneel")
        );
        let before = fs::read(data.join("catalogue.sqlite"))?;
        let error = run_apply(
            &catalogue,
            &generators,
            &package,
            &data,
            &data.join("backups"),
            comparison.base_revision - 1,
        )
        .unwrap_err();
        assert_eq!(error.code, "STALE_REVISION");
        assert_eq!(fs::read(data.join("catalogue.sqlite"))?, before);
        let blocked = temp.path().join("blocked");
        fs::write(&blocked, b"not a directory")?;
        assert_eq!(
            run_apply(
                &catalogue,
                &generators,
                &package,
                &data,
                &blocked,
                comparison.base_revision
            )
            .unwrap_err()
            .code,
            "BACKUP_FAILED"
        );
        assert_eq!(fs::read(data.join("catalogue.sqlite"))?, before);
        let backups = data.join("backups");
        fs::create_dir(&backups)?;
        let outcome = run_apply(
            &catalogue,
            &generators,
            &package,
            &data,
            &backups,
            comparison.base_revision,
        )
        .unwrap();
        assert_eq!(outcome.revision, old.revision + 1);
        assert!(backups.join(&outcome.backup).is_file());
        let new = snapshots.get(&catalogue).unwrap();
        assert_eq!(new.revision, outcome.revision);
        assert!(
            new.archived.contains("ninja:natsu_dragneel"),
            "Recipient archive choice remains local"
        );
        assert_eq!(fs::read(user)?, b"private saved data");
        let before = fs::read(data.join("catalogue.sqlite"))?;
        let count = fs::read_dir(&backups)?.count();
        assert!(
            !catalogue
                .with(|repo| preview(repo, &package))
                .unwrap()
                .has_changes
        );
        assert_eq!(
            run_apply(
                &catalogue,
                &generators,
                &package,
                &data,
                &backups,
                outcome.revision
            )
            .unwrap_err()
            .code,
            "NO_CHANGES"
        );
        assert_eq!(fs::read(data.join("catalogue.sqlite"))?, before);
        assert_eq!(fs::read_dir(backups)?.count(), count);
        Ok(())
    }

    #[test]
    fn ai_guide_is_self_contained_valid_and_uses_current_registry() -> AppResult<()> {
        let temp = tempfile::tempdir()?;
        let source = StoredCatalogue::from(&application::desktop::reference_catalogue()?);
        for spanish in [false, true] {
            let target = temp.path().join(if spanish { "es" } else { "en" });
            export_guide(&source, &target, spanish)?;
            let (readme, examples, vocabulary_name, registry_name) = if spanish {
                (
                    "LEEME.md",
                    [
                        "ejemplo-ninja.json",
                        "ejemplo-equipo.json",
                        "ejemplo-accesorios.json",
                    ],
                    "vocabulario.json",
                    "registro.json",
                )
            } else {
                (
                    "README.md",
                    [
                        "example-ninja.json",
                        "example-equipment.json",
                        "example-accessories.json",
                    ],
                    "vocabulary.json",
                    "registry.json",
                )
            };
            let instructions = fs::read_to_string(target.join(readme))?;
            assert!(instructions.starts_with(if spanish {
                "# Crear contenido"
            } else {
                "# Create Unlimited Ninja content"
            }));
            for name in examples {
                assert!(
                    instructions.contains(name),
                    "The guide must name its exported example"
                );
                application::parse_content(&fs::read_to_string(target.join(name))?)?;
            }
            assert!(instructions.contains(vocabulary_name));
            assert!(instructions.contains(registry_name));
            assert!(target.join("content.schema.json").is_file());
            let vocabulary: Value =
                serde_json::from_slice(&fs::read(target.join(vocabulary_name))?)?;
            assert!(
                vocabulary["stats"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|s| s["id"] == "stat:speed")
            );
            assert_eq!(
                fs::read_to_string(target.join(registry_name))?,
                source.stats_json
            );
            assert!(
                export_guide(&source, &target, spanish).is_err(),
                "An existing guide is never overwritten"
            );
        }
        Ok(())
    }
}
