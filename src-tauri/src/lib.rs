//! Thin desktop composition and IPC; game rules remain in application/engine.
use application::{catalogue::*, desktop::*};
use persistence::SqliteCatalogue;
use serde::Serialize;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
use tauri::Manager;
#[cfg(test)]
mod integrity;
mod media;
mod repair;

#[derive(Debug, Clone, Serialize)]
pub struct ApiError {
    pub code: &'static str,
    pub message: String,
}
impl ApiError {
    fn unavailable(message: impl ToString) -> Self {
        Self {
            code: "DATABASE_UNAVAILABLE",
            message: message.to_string(),
        }
    }
    fn invalid(message: impl ToString) -> Self {
        Self {
            code: "INVALID_DATA",
            message: message.to_string(),
        }
    }
    fn from_read(error: Box<dyn std::error::Error + Send + Sync>) -> Self {
        if let Some(rusqlite::Error::SqliteFailure(e, _)) = error.downcast_ref::<rusqlite::Error>()
        {
            use rusqlite::ErrorCode::*;
            if matches!(
                e.code,
                CannotOpen
                    | PermissionDenied
                    | DatabaseBusy
                    | DatabaseLocked
                    | SystemIoFailure
                    | ReadOnly
            ) {
                return Self::unavailable(error);
            }
        }
        Self::invalid(error)
    }
}

/// Publish a complete first-run catalogue atomically; never overwrite existing data.
fn open_catalogue(path: &Path) -> Result<SqliteCatalogue, ApiError> {
    if !path.exists() {
        let parent = path
            .parent()
            .ok_or_else(|| ApiError::unavailable("Missing data directory"))?;
        std::fs::create_dir_all(parent).map_err(ApiError::unavailable)?;
        let temporary = tempfile::NamedTempFile::new_in(parent).map_err(ApiError::unavailable)?;
        {
            let mut repository =
                SqliteCatalogue::open(temporary.path()).map_err(ApiError::from_read)?;
            let seed = reference_catalogue().map_err(ApiError::from_read)?;
            import_catalogue(&mut repository, &seed).map_err(ApiError::from_read)?;
        }
        if let Err(error) = temporary.persist_noclobber(path) {
            // Another instance may have won first-run initialization.
            if error.error.kind() != std::io::ErrorKind::AlreadyExists {
                return Err(ApiError::unavailable(error.error));
            }
        }
    }
    let mut repository = SqliteCatalogue::open(path).map_err(ApiError::from_read)?;
    repair::repair_known_legacy(&mut repository, path.parent().unwrap_or(Path::new(".")))
        .map_err(ApiError::from_read)?;
    repository
        .snapshot()
        .map_err(ApiError::from_read)?
        .ok_or_else(|| ApiError::invalid("Catalogue has not been imported"))?;
    Ok(repository)
}
#[derive(Clone)]
pub struct DesktopState(Arc<Mutex<Result<SqliteCatalogue, ApiError>>>);
#[derive(Clone, Serialize)]
struct RuntimePaths {
    database: String,
    asset_root: String,
}
#[tauri::command]
fn get_runtime_paths(paths: tauri::State<'_, RuntimePaths>) -> RuntimePaths {
    paths.inner().clone()
}
impl DesktopState {
    fn new(repository: Result<SqliteCatalogue, ApiError>) -> Self {
        Self(Arc::new(Mutex::new(repository)))
    }
    fn with<T>(
        &self,
        work: impl FnOnce(&SqliteCatalogue) -> Result<T, ApiError>,
    ) -> Result<T, ApiError> {
        let guard = self.0.lock().map_err(|_| {
            ApiError::unavailable("Catalogue connection is unavailable; restart the application")
        })?;
        work(guard.as_ref().map_err(Clone::clone)?)
    }
}
async fn blocking<T: Send + 'static>(
    state: DesktopState,
    work: impl FnOnce(&SqliteCatalogue) -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    tauri::async_runtime::spawn_blocking(move || state.with(work))
        .await
        .map_err(ApiError::unavailable)?
}
fn list(repository: &SqliteCatalogue, kind: ContentKind) -> Result<Vec<SummaryDto>, ApiError> {
    list_catalogue(repository, kind).map_err(ApiError::from_read)
}
fn detail(
    repository: &SqliteCatalogue,
    kind: ContentKind,
    id: &str,
) -> Result<DetailDto, ApiError> {
    catalogue_detail(repository, kind, id)
        .map_err(ApiError::from_read)?
        .ok_or_else(|| ApiError {
            code: "NOT_FOUND",
            message: format!("Entity not found: {id}"),
        })
}
macro_rules! catalogue_commands {
    ($list:ident, $get:ident, $kind:ident) => {
        #[tauri::command]
        async fn $list(state: tauri::State<'_, DesktopState>) -> Result<Vec<SummaryDto>, ApiError> {
            blocking(state.inner().clone(), |r| list(r, ContentKind::$kind)).await
        }
        #[tauri::command]
        async fn $get(
            state: tauri::State<'_, DesktopState>,
            id: String,
        ) -> Result<DetailDto, ApiError> {
            blocking(state.inner().clone(), move |r| {
                detail(r, ContentKind::$kind, &id)
            })
            .await
        }
    };
}
catalogue_commands!(list_ninjas, get_ninja, NinjaDefinition);
catalogue_commands!(
    list_equipment_sets,
    get_equipment_set,
    EquipmentSetDefinition
);
catalogue_commands!(
    list_accessory_sets,
    get_accessory_set,
    AccessorySetDefinition
);
#[tauri::command]
async fn evaluate_demo(state: tauri::State<'_, DesktopState>) -> Result<EvaluationDto, ApiError> {
    blocking(state.inner().clone(), |r| {
        evaluate_demonstration(r).map_err(ApiError::from_read)
    })
    .await
}

#[tauri::command]
async fn get_equipment_builder_options(
    state: tauri::State<'_, DesktopState>,
) -> Result<application::equipment_build::EquipmentOptionsDto, ApiError> {
    blocking(state.inner().clone(), |r| {
        application::equipment_build::equipment_options(r).map_err(ApiError::from_read)
    })
    .await
}
#[tauri::command]
async fn evaluate_equipment_build(
    state: tauri::State<'_, DesktopState>,
    loadout: domain::ManualEquipmentLoadout,
) -> Result<application::equipment_build::EquipmentBuildDto, ApiError> {
    blocking(state.inner().clone(), move |r| {
        application::equipment_build::evaluate_build(r, &loadout).map_err(ApiError::from_read)
    })
    .await
}
#[tauri::command]
async fn get_accessory_builder_options(
    state: tauri::State<'_, DesktopState>,
) -> Result<application::accessory_build::AccessoryOptionsDto, ApiError> {
    blocking(state.inner().clone(), |r| {
        application::accessory_build::accessory_options(r).map_err(ApiError::from_read)
    })
    .await
}
#[tauri::command]
async fn evaluate_accessory_build(
    state: tauri::State<'_, DesktopState>,
    loadout: domain::ManualAccessoryLoadout,
) -> Result<application::accessory_build::AccessoryBuildDto, ApiError> {
    blocking(state.inner().clone(), move |r| {
        application::accessory_build::evaluate_build(r, &loadout).map_err(ApiError::from_read)
    })
    .await
}
#[tauri::command]
async fn filter_equipment_sets(
    state: tauri::State<'_, DesktopState>,
    query: application::semantic_filter::EquipmentSemanticQuery,
) -> Result<application::semantic_filter::SemanticResultDto, ApiError> {
    blocking(state.inner().clone(), move |r| {
        application::semantic_filter::query_equipment_sets(r, &query).map_err(ApiError::from_read)
    })
    .await
}
#[tauri::command]
async fn filter_accessory_sets(
    state: tauri::State<'_, DesktopState>,
    query: application::semantic_filter::AccessorySemanticQuery,
) -> Result<application::semantic_filter::AccessorySemanticResultDto, ApiError> {
    blocking(state.inner().clone(), move |r| {
        application::semantic_filter::query_accessory_sets(r, &query).map_err(ApiError::from_read)
    })
    .await
}

pub fn run() {
    tauri::Builder::default()
        .register_asynchronous_uri_scheme_protocol("catalogue-asset", |ctx, request, responder| {
            let state = ctx.app_handle().state::<DesktopState>().inner().clone();
            let root = ctx.app_handle().state::<media::MediaRoot>().0.clone();
            let id =
                percent_encoding::percent_decode_str(request.uri().path().trim_start_matches('/'))
                    .decode_utf8()
                    .map(|s| s.into_owned());
            tauri::async_runtime::spawn_blocking(move || {
                let result = root.and_then(|root| {
                    id.map_err(|e| e.to_string()).and_then(|id| {
                        state
                            .with(|repo| media::read(repo, &root, &id).map_err(ApiError::invalid))
                            .map_err(|e| e.message)
                    })
                });
                let mut response = match result {
                    Ok((bytes, mime)) => {
                        let mut r = tauri::http::Response::new(bytes);
                        r.headers_mut()
                            .insert("Content-Type", tauri::http::HeaderValue::from_static(mime));
                        r
                    }
                    Err(_) => {
                        let mut r = tauri::http::Response::new(Vec::new());
                        *r.status_mut() = tauri::http::StatusCode::NOT_FOUND;
                        r
                    }
                };
                response.headers_mut().insert(
                    "Cache-Control",
                    tauri::http::HeaderValue::from_static("no-store"),
                );
                response.headers_mut().insert(
                    "X-Content-Type-Options",
                    tauri::http::HeaderValue::from_static("nosniff"),
                );
                responder.respond(response);
            });
        })
        .setup(|app| {
            let asset_root = app
                .path()
                .resource_dir()
                .map(|p| p.join("assets"))
                .map_err(|e| e.to_string());
            app.manage(media::MediaRoot(asset_root.clone()));
            let directory = app
                .path()
                .app_local_data_dir()
                .map_err(ApiError::unavailable);
            // Test builds can isolate data; release builds always use the application directory.
            #[cfg(debug_assertions)]
            let directory = std::env::var_os("UNLIMITED_NINJA_TEST_DATA_DIR")
                .map(|path| Ok(std::path::PathBuf::from(path)))
                .unwrap_or(directory);
            let path = directory.map(|p| p.join("catalogue.sqlite"));
            let repository = path
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|p| open_catalogue(p));
            // canonicalize reports the physical path, including Windows package redirection.
            app.manage(RuntimePaths {
                database: path
                    .map(|p| p.canonicalize().unwrap_or(p).display().to_string())
                    .unwrap_or_else(|e| e.message),
                asset_root: asset_root
                    .map(|p| p.canonicalize().unwrap_or(p).display().to_string())
                    .unwrap_or_else(|e| e),
            });
            app.manage(DesktopState::new(repository));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_equipment_builder_options,
            evaluate_equipment_build,
            get_accessory_builder_options,
            evaluate_accessory_build,
            filter_equipment_sets,
            filter_accessory_sets,
            list_ninjas,
            get_ninja,
            list_equipment_sets,
            get_equipment_set,
            list_accessory_sets,
            get_accessory_set,
            evaluate_demo,
            get_runtime_paths
        ])
        .run(tauri::generate_context!())
        .expect("Could not launch the desktop runtime");
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::AppResult;
    #[test]
    fn first_run_and_reopen_preserve_catalogue_and_ledger() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let first = open_catalogue(&path).unwrap();
        assert_eq!(first.list()?.len(), 11);
        let ledger = serde_json::to_value(evaluate_demonstration(&first)?)?;
        drop(first);
        let reopened = open_catalogue(&path).unwrap();
        assert_eq!(
            ledger,
            serde_json::to_value(evaluate_demonstration(&reopened)?)?
        );
        Ok(())
    }
    #[test]
    fn existing_catalogue_is_never_reseeded() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let mut repo = open_catalogue(&path).unwrap();
        let seed = reference_catalogue()?;
        let replacement = ValidatedCatalogue::new(
            PackInfo {
                id: "custom".into(),
                version: "2".into(),
            },
            seed.documents()[..1].to_vec(),
            seed.stats_json().into(),
            Default::default(),
        )?;
        import_catalogue(&mut repo, &replacement)?;
        drop(repo);
        let reopened = open_catalogue(&path).unwrap();
        assert_eq!(reopened.list()?.len(), 1);
        assert_eq!(reopened.snapshot()?.unwrap().info.id, "custom");
        Ok(())
    }
    #[test]
    fn corruption_is_reported_and_not_overwritten() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        std::fs::write(&path, b"invalid SQLite")?;
        assert_eq!(open_catalogue(&path).err().unwrap().code, "INVALID_DATA");
        assert_eq!(std::fs::read(&path)?, b"invalid SQLite");
        Ok(())
    }
    #[test]
    fn unavailable_directory_is_renderable_error() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("file");
        std::fs::write(&file, b"occupied")?;
        assert_eq!(
            open_catalogue(&file.join("catalogue.sqlite"))
                .err()
                .unwrap()
                .code,
            "DATABASE_UNAVAILABLE"
        );
        Ok(())
    }
    #[test]
    fn queries_cover_all_kinds_and_not_found() -> AppResult<()> {
        let mut repo = SqliteCatalogue::in_memory()?;
        import_catalogue(&mut repo, &reference_catalogue()?)?;
        for (kind, count) in [
            (ContentKind::NinjaDefinition, 4),
            (ContentKind::EquipmentSetDefinition, 3),
            (ContentKind::AccessorySetDefinition, 4),
        ] {
            let rows = list(&repo, kind.clone()).unwrap();
            assert_eq!(rows.len(), count);
            for row in rows {
                assert_eq!(detail(&repo, kind.clone(), &row.id).unwrap().name, row.name);
            }
            assert_eq!(
                detail(&repo, kind, "missing").unwrap_err().code,
                "NOT_FOUND"
            );
        }
        assert_eq!(
            detail(
                &repo,
                ContentKind::EquipmentSetDefinition,
                "ninja:natsu_dragneel"
            )
            .unwrap_err()
            .code,
            "NOT_FOUND"
        );
        Ok(())
    }
    #[test]
    fn transport_ledger_equals_core_json_ledger() -> AppResult<()> {
        let mut repo = SqliteCatalogue::in_memory()?;
        import_catalogue(&mut repo, &reference_catalogue()?)?;
        let core = application::evaluate_case(
            Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap(),
            &demonstration_case()?,
        )?;
        let dto = evaluate_demonstration(&repo)?;
        assert!(dto.assertion_failures.is_empty());
        assert_eq!(
            serde_json::to_value(core.ledger)?,
            serde_json::to_value(dto.ledger)?
        );
        Ok(())
    }
    #[test]
    fn invalid_stored_content_returns_invalid_data() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let repo = open_catalogue(&path).unwrap();
        let connection = rusqlite::Connection::open(&path)?;
        connection.execute("UPDATE catalogue_content SET document = json_set(document, '$.role', 'INVALID') WHERE id = 'ninja:natsu_dragneel'",[])?;
        assert_eq!(
            list(&repo, ContentKind::NinjaDefinition).unwrap_err().code,
            "INVALID_DATA"
        );
        Ok(())
    }
    #[test]
    fn initialization_failure_crosses_command_boundary() {
        let state = DesktopState::new(Err(ApiError::unavailable("offline")));
        let result = tauri::async_runtime::block_on(blocking(state, |r| {
            list(r, ContentKind::NinjaDefinition)
        }));
        let payload = serde_json::to_value(result.unwrap_err()).unwrap();
        assert_eq!(payload["code"], "DATABASE_UNAVAILABLE");
    }
}
