//! Thin desktop composition and IPC; game rules remain in application/engine.
use application::{
    AppResult,
    catalogue::*,
    desktop::*,
    saved_loadouts,
    saved_loadouts::SavedLoadoutDto,
    saved_ninja_builds::{self, SavedNinjaBuildDto},
    user_data::{UserDataError, now_utc},
};
use domain::{ManualNinjaBuild, SavedLoadoutId, SavedNinjaBuildId};
use persistence::{SqliteCatalogue, SqliteUserData};
use serde::Serialize;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
use tauri::Manager;
mod assets_staging;
mod catalogue_exchange;
mod catalogue_install;
mod collections;
mod comparison;
mod formation;
mod game_data;
mod generators;
#[cfg(test)]
mod integrity;
mod library_filters;
mod media;
mod repair;
mod snapshot;
mod stat_maximum;
mod strategic;
#[cfg(test)]
mod user_data_tests;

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
    /// Equipment Generator failures the user can act on (bad criteria, page size or cursor) keep
    /// their own code; anything else is a storage or data problem.
    fn from_generator(error: Box<dyn std::error::Error + Send + Sync>) -> Self {
        if let Some(e) = error.downcast_ref::<application::ninja_generator::NinjaGeneratorError>() {
            return Self {
                code: e.code,
                message: e.message.clone(),
            };
        }
        if let Some(e) = error.downcast_ref::<application::search_session::SearchSuperseded>() {
            return Self {
                code: e.code(),
                message: e.to_string(),
            };
        }
        if let Some(e) = error.downcast_ref::<application::search_session::CatalogueChanged>() {
            return Self {
                code: e.code(),
                message: e.to_string(),
            };
        }
        if let Some(e) = error.downcast_ref::<application::candidate_source::PoolError>() {
            return Self {
                code: e.code,
                message: e.message.clone(),
            };
        }
        match error.downcast_ref::<application::equipment_generator::GeneratorError>() {
            Some(e) => Self {
                code: e.code(),
                message: e.to_string(),
            },
            // A Collection that no longer exists, or a name clash, keeps its own code.
            None => Self::from_saved(error),
        }
    }
    /// Saved Loadout failures the user can act on keep their own code; anything else is a
    /// storage or data problem.
    fn from_saved(error: Box<dyn std::error::Error + Send + Sync>) -> Self {
        let code = match error.downcast_ref::<UserDataError>() {
            Some(UserDataError::NotFound(_)) => "NOT_FOUND",
            Some(UserDataError::InvalidName(_)) => "INVALID_NAME",
            Some(UserDataError::EmptyLoadout) => "EMPTY_LOADOUT",
            Some(UserDataError::InvalidLoadout(_)) => "INVALID_LOADOUT",
            Some(UserDataError::NeedsAttention(_)) => "NEEDS_ATTENTION",
            Some(UserDataError::BuildNotFound(_)) => "NOT_FOUND",
            Some(UserDataError::InvalidBuild(_)) => "INVALID_BUILD",
            Some(UserDataError::BuildNeedsAttention(_)) => "NEEDS_ATTENTION",
            Some(UserDataError::FormationNotFound(_)) => "NOT_FOUND",
            Some(UserDataError::InvalidFormation(_)) => "INVALID_FORMATION",
            Some(UserDataError::FormationNeedsAttention(_)) => "NEEDS_ATTENTION",
            Some(UserDataError::CollectionNotFound(_)) => "NOT_FOUND",
            Some(UserDataError::CollectionMemberNotFound(..)) => "NOT_FOUND",
            Some(UserDataError::DuplicateCollectionName(_)) => "DUPLICATE_NAME",
            Some(UserDataError::InvalidCollection(_)) => "INVALID_COLLECTION",
            None => return Self::from_read(error),
        };
        Self {
            code,
            message: error.to_string(),
        }
    }
}

/// User data lives in its own file beside the catalogue and is never seeded, repaired, replaced
/// or backed up with it. A failure here leaves the catalogue fully usable.
fn open_user_data(path: &Path) -> Result<SqliteUserData, ApiError> {
    let parent = path
        .parent()
        .ok_or_else(|| ApiError::unavailable("Missing data directory"))?;
    std::fs::create_dir_all(parent).map_err(ApiError::unavailable)?;
    SqliteUserData::open(path).map_err(ApiError::from_read)
}

/// Publish a complete first-run catalogue atomically; never overwrite existing data.
#[cfg(test)]
fn open_catalogue(path: &Path) -> Result<SqliteCatalogue, ApiError> {
    open_catalogue_with_bundle(path, None, false)
}

fn open_catalogue_with_bundle(
    path: &Path,
    bundle: Option<&Path>,
    require_bundled_catalogue: bool,
) -> Result<SqliteCatalogue, ApiError> {
    if !path.exists() {
        let parent = path
            .parent()
            .ok_or_else(|| ApiError::unavailable("Missing data directory"))?;
        std::fs::create_dir_all(parent).map_err(ApiError::unavailable)?;
        let temporary = tempfile::NamedTempFile::new_in(parent).map_err(ApiError::unavailable)?;
        {
            let mut repository =
                SqliteCatalogue::open(temporary.path()).map_err(ApiError::from_read)?;
            let bundled_catalogue = bundle
                .map(|root| (root, root.join("bundled-catalogue.json")))
                .filter(|(_, manifest)| manifest.exists());
            if let Some((root, manifest)) = bundled_catalogue {
                let catalogue =
                    persistence::package::load(root, &manifest).map_err(ApiError::from_read)?;
                // A clean catalogue and upstream baseline are committed together. No local archive
                // decisions, user database or preferences are distributed.
                repository
                    .apply_package(&catalogue)
                    .map_err(ApiError::from_read)?;
            } else {
                if require_bundled_catalogue {
                    return Err(ApiError::unavailable(
                        "The application is missing its bundled catalogue. Reinstall from a complete disk image.",
                    ));
                }
                let seed = reference_catalogue().map_err(ApiError::from_read)?;
                import_catalogue(&mut repository, &seed).map_err(ApiError::from_read)?;
            }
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
/// The user-data connection: independent of `DesktopState`, so one can fail without the other.
#[derive(Clone)]
pub struct UserDataState(Arc<Mutex<Result<SqliteUserData, ApiError>>>);
impl UserDataState {
    fn new(repository: Result<SqliteUserData, ApiError>) -> Self {
        Self(Arc::new(Mutex::new(repository)))
    }
    fn with<T>(
        &self,
        work: impl FnOnce(&mut SqliteUserData) -> Result<T, ApiError>,
    ) -> Result<T, ApiError> {
        let mut guard = self.0.lock().map_err(|_| {
            ApiError::unavailable("User data connection is unavailable; restart the application")
        })?;
        work(guard.as_mut().map_err(|e| e.clone())?)
    }
}
#[derive(Clone, Serialize)]
struct RuntimePaths {
    database: String,
    asset_root: String,
    user_data: String,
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
    /// The catalogue connection for a write. Only `SharedSnapshot::write` may call it: a write
    /// must invalidate the shared snapshot and the sessions built from it in the same step.
    fn with_mut<T>(
        &self,
        work: impl FnOnce(&mut SqliteCatalogue) -> Result<T, ApiError>,
    ) -> Result<T, ApiError> {
        let mut guard = self.0.lock().map_err(|_| {
            ApiError::unavailable("Catalogue connection is unavailable; restart the application")
        })?;
        work(guard.as_mut().map_err(|e| e.clone())?)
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
/// The Library lists: archived definitions are not listed (they still open by ID: `detail`).
#[cfg(test)]
fn list(repository: &SqliteCatalogue, kind: ContentKind) -> Result<Vec<SummaryDto>, ApiError> {
    list_catalogue(&ActiveCatalogue(repository), kind).map_err(ApiError::from_read)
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
        async fn $list(
            state: tauri::State<'_, DesktopState>,
            snapshots: tauri::State<'_, snapshot::SharedSnapshot>,
        ) -> Result<Vec<SummaryDto>, ApiError> {
            let state = state.inner().clone();
            let snapshots = snapshots.inner().clone();
            tauri::async_runtime::spawn_blocking(move || {
                let snapshot = snapshots.get_active(&state)?;
                Ok(list_catalogue_snapshot(&snapshot, ContentKind::$kind))
            })
            .await
            .map_err(ApiError::unavailable)?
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
        application::equipment_build::equipment_options(&ActiveCatalogue(r))
            .map_err(ApiError::from_read)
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
        application::accessory_build::accessory_options(&ActiveCatalogue(r))
            .map_err(ApiError::from_read)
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
/// Ninja Builder (M6): read-only like the other builder commands. The Ninja Build itself is a
/// session draft held by the frontend; nothing here persists it.
#[tauri::command]
async fn get_ninja_options(
    state: tauri::State<'_, DesktopState>,
    character_id: String,
) -> Result<application::ninja_build::NinjaOptionsDto, ApiError> {
    blocking(state.inner().clone(), move |r| {
        application::ninja_build::ninja_options(r, &domain::ContentId(character_id))
            .map_err(ApiError::from_read)
    })
    .await
}
#[tauri::command]
async fn get_resolved_ninja(
    state: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, snapshot::SharedSnapshot>,
    character_id: String,
    awakening_stage: String,
    expected_revision: Option<u64>,
) -> Result<application::ninja_build::ResolvedNinjaDto, ApiError> {
    let state = state.inner().clone();
    let snapshots = snapshots.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = snapshots.get(&state)?;
        if expected_revision.is_some_and(|revision| revision != snapshot.revision) {
            return Err(ApiError {
                code: "CATALOGUE_CHANGED",
                message: "Catalogue changed since this comparison was evaluated".into(),
            });
        }
        application::ninja_build::resolved_ninja_in(
            &snapshot,
            &domain::ContentId(character_id),
            &domain::Stage(awakening_stage),
        )
        .map_err(ApiError::from_read)
    })
    .await
    .map_err(ApiError::unavailable)?
}
#[tauri::command]
async fn evaluate_ninja_build(
    state: tauri::State<'_, DesktopState>,
    build: domain::ManualNinjaBuild,
) -> Result<application::ninja_build::NinjaBuildDto, ApiError> {
    blocking(state.inner().clone(), move |r| {
        application::ninja_build::evaluate_build(r, &build).map_err(ApiError::from_read)
    })
    .await
}
// The Equipment and Accessory Generator options, with their searches, live in `generators`.

/// Work that reads the catalogue (to validate references) and reads or writes user data. The lock
/// order is always catalogue first, user data second; the catalogue is only ever read.
async fn saved<T: Send + 'static>(
    catalogue: DesktopState,
    user: UserDataState,
    work: impl FnOnce(&SqliteCatalogue, &mut SqliteUserData) -> AppResult<T> + Send + 'static,
) -> Result<T, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        catalogue.with(|c| user.with(|u| work(c, u).map_err(ApiError::from_saved)))
    })
    .await
    .map_err(ApiError::unavailable)?
}
async fn saved_only<T: Send + 'static>(
    user: UserDataState,
    work: impl FnOnce(&mut SqliteUserData) -> AppResult<T> + Send + 'static,
) -> Result<T, ApiError> {
    tauri::async_runtime::spawn_blocking(move || {
        user.with(|u| work(u).map_err(ApiError::from_saved))
    })
    .await
    .map_err(ApiError::unavailable)?
}
/// The eight Saved Loadout commands of one kind. Each write is one explicit user action and one
/// transaction; nothing is written by reading, listing or applying.
macro_rules! saved_loadout_commands {
    ($ty:ty, $list:ident, $get:ident, $create:ident, $rename:ident, $update:ident,
     $duplicate:ident, $delete:ident, $apply:ident) => {
        #[tauri::command]
        async fn $list(
            catalogue: tauri::State<'_, DesktopState>,
            user: tauri::State<'_, UserDataState>,
            query: Option<String>,
        ) -> Result<Vec<SavedLoadoutDto>, ApiError> {
            saved(
                catalogue.inner().clone(),
                user.inner().clone(),
                move |c, u| saved_loadouts::list::<$ty>(&*u, c, query.as_deref()),
            )
            .await
        }
        #[tauri::command]
        async fn $get(
            catalogue: tauri::State<'_, DesktopState>,
            user: tauri::State<'_, UserDataState>,
            id: SavedLoadoutId,
        ) -> Result<SavedLoadoutDto, ApiError> {
            saved(
                catalogue.inner().clone(),
                user.inner().clone(),
                move |c, u| saved_loadouts::get::<$ty>(&*u, c, id),
            )
            .await
        }
        /// "Save current": always a new saved loadout.
        #[tauri::command]
        async fn $create(
            catalogue: tauri::State<'_, DesktopState>,
            user: tauri::State<'_, UserDataState>,
            name: String,
            loadout: $ty,
        ) -> Result<SavedLoadoutDto, ApiError> {
            saved(
                catalogue.inner().clone(),
                user.inner().clone(),
                move |c, u| saved_loadouts::create::<$ty>(u, c, &name, &loadout, &now_utc()),
            )
            .await
        }
        #[tauri::command]
        async fn $rename(
            catalogue: tauri::State<'_, DesktopState>,
            user: tauri::State<'_, UserDataState>,
            id: SavedLoadoutId,
            name: String,
        ) -> Result<SavedLoadoutDto, ApiError> {
            saved(
                catalogue.inner().clone(),
                user.inner().clone(),
                move |c, u| saved_loadouts::rename::<$ty>(u, c, id, &name, &now_utc()),
            )
            .await
        }
        /// "Update from current": explicitly replaces the stored selections.
        #[tauri::command]
        async fn $update(
            catalogue: tauri::State<'_, DesktopState>,
            user: tauri::State<'_, UserDataState>,
            id: SavedLoadoutId,
            loadout: $ty,
        ) -> Result<SavedLoadoutDto, ApiError> {
            saved(
                catalogue.inner().clone(),
                user.inner().clone(),
                move |c, u| {
                    saved_loadouts::update_from_current::<$ty>(u, c, id, &loadout, &now_utc())
                },
            )
            .await
        }
        #[tauri::command]
        async fn $duplicate(
            catalogue: tauri::State<'_, DesktopState>,
            user: tauri::State<'_, UserDataState>,
            id: SavedLoadoutId,
            name: Option<String>,
        ) -> Result<SavedLoadoutDto, ApiError> {
            saved(
                catalogue.inner().clone(),
                user.inner().clone(),
                move |c, u| saved_loadouts::duplicate::<$ty>(u, c, id, name.as_deref(), &now_utc()),
            )
            .await
        }
        #[tauri::command]
        async fn $delete(
            user: tauri::State<'_, UserDataState>,
            id: SavedLoadoutId,
        ) -> Result<(), ApiError> {
            saved_only(user.inner().clone(), move |u| {
                saved_loadouts::delete::<$ty>(u, id)
            })
            .await
        }
        /// The stored selections to copy into a draft, or `NEEDS_ATTENTION`. Never writes.
        #[tauri::command]
        async fn $apply(
            catalogue: tauri::State<'_, DesktopState>,
            user: tauri::State<'_, UserDataState>,
            id: SavedLoadoutId,
        ) -> Result<$ty, ApiError> {
            saved(
                catalogue.inner().clone(),
                user.inner().clone(),
                move |c, u| saved_loadouts::apply::<$ty>(&*u, c, id),
            )
            .await
        }
    };
}
saved_loadout_commands!(
    domain::ManualEquipmentLoadout,
    list_saved_equipment_loadouts,
    get_saved_equipment_loadout,
    create_saved_equipment_loadout,
    rename_saved_equipment_loadout,
    update_saved_equipment_loadout,
    duplicate_saved_equipment_loadout,
    delete_saved_equipment_loadout,
    apply_saved_equipment_loadout
);
saved_loadout_commands!(
    domain::ManualAccessoryLoadout,
    list_saved_accessory_loadouts,
    get_saved_accessory_loadout,
    create_saved_accessory_loadout,
    rename_saved_accessory_loadout,
    update_saved_accessory_loadout,
    duplicate_saved_accessory_loadout,
    delete_saved_accessory_loadout,
    apply_saved_accessory_loadout
);

/// The Saved Ninja Build commands (M6.1): the same eight actions as a Saved Loadout, for the
/// Ninja Builder's whole draft. Each write is one explicit user action and one transaction;
/// listing, getting and loading never write, and none of them touches the catalogue.
#[tauri::command]
async fn list_saved_ninja_builds(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    query: Option<String>,
) -> Result<Vec<SavedNinjaBuildDto>, ApiError> {
    saved(
        catalogue.inner().clone(),
        user.inner().clone(),
        move |c, u| saved_ninja_builds::list(&*u, c, query.as_deref()),
    )
    .await
}
#[tauri::command]
async fn get_saved_ninja_build(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    id: SavedNinjaBuildId,
) -> Result<SavedNinjaBuildDto, ApiError> {
    saved(
        catalogue.inner().clone(),
        user.inner().clone(),
        move |c, u| saved_ninja_builds::get(&*u, c, id),
    )
    .await
}
/// "Save Ninja": always a new saved build.
#[tauri::command]
async fn create_saved_ninja_build(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    name: String,
    build: ManualNinjaBuild,
) -> Result<SavedNinjaBuildDto, ApiError> {
    saved(
        catalogue.inner().clone(),
        user.inner().clone(),
        move |c, u| saved_ninja_builds::create(u, c, &name, &build, &now_utc()),
    )
    .await
}
#[tauri::command]
async fn rename_saved_ninja_build(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    id: SavedNinjaBuildId,
    name: String,
) -> Result<SavedNinjaBuildDto, ApiError> {
    saved(
        catalogue.inner().clone(),
        user.inner().clone(),
        move |c, u| saved_ninja_builds::rename(u, c, id, &name, &now_utc()),
    )
    .await
}
/// "Update from current": replaces the stored build with the draft.
#[tauri::command]
async fn update_saved_ninja_build(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    id: SavedNinjaBuildId,
    build: ManualNinjaBuild,
) -> Result<SavedNinjaBuildDto, ApiError> {
    saved(
        catalogue.inner().clone(),
        user.inner().clone(),
        move |c, u| saved_ninja_builds::update_from_current(u, c, id, &build, &now_utc()),
    )
    .await
}
#[tauri::command]
async fn duplicate_saved_ninja_build(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    id: SavedNinjaBuildId,
    name: Option<String>,
) -> Result<SavedNinjaBuildDto, ApiError> {
    saved(
        catalogue.inner().clone(),
        user.inner().clone(),
        move |c, u| saved_ninja_builds::duplicate(u, c, id, name.as_deref(), &now_utc()),
    )
    .await
}
#[tauri::command]
async fn delete_saved_ninja_build(
    user: tauri::State<'_, UserDataState>,
    id: SavedNinjaBuildId,
) -> Result<(), ApiError> {
    saved_only(user.inner().clone(), move |u| {
        saved_ninja_builds::delete(u, id)
    })
    .await
}
/// The stored build to copy into the Ninja Builder's draft, or `NEEDS_ATTENTION`. Never writes.
#[tauri::command]
async fn load_saved_ninja_build(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    id: SavedNinjaBuildId,
) -> Result<ManualNinjaBuild, ApiError> {
    saved(
        catalogue.inner().clone(),
        user.inner().clone(),
        move |c, u| saved_ninja_builds::load(&*u, c, id),
    )
    .await
}

pub fn run() {
    let install = catalogue_install::Request::from_args(std::env::args_os().skip(1))
        .expect("Invalid catalogue installation arguments");
    tauri::Builder::default()
        // Native file picker, used from Rust only (`pick_game_data_image`): no dialog permission
        // is granted to the webview, which never sees or sends a file path.
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("catalogue-asset", |ctx, request, responder| {
            let state = ctx.app_handle().state::<DesktopState>().inner().clone();
            let snapshots = ctx
                .app_handle()
                .state::<snapshot::SharedSnapshot>()
                .inner()
                .clone();
            let root = ctx.app_handle().state::<media::MediaRoot>().0.clone();
            let staging = ctx
                .app_handle()
                .state::<assets_staging::StagingArea>()
                .inner()
                .clone();
            let id =
                percent_encoding::percent_decode_str(request.uri().path().trim_start_matches('/'))
                    .decode_utf8()
                    .map(|s| s.into_owned());
            tauri::async_runtime::spawn_blocking(move || {
                let result = match id.as_deref().ok().and_then(|id| id.strip_prefix("staged/")) {
                    // A file staged in this session (not a catalogue asset yet), by its hash name.
                    Some(name) => staging.read_staged(name),
                    None => root.and_then(|root| {
                        id.map_err(|e| e.to_string()).and_then(|id| {
                            let snapshot = snapshots.get(&state).map_err(|e| e.message)?;
                            media::read_from_snapshot(&snapshot, &root, &id)
                        })
                    }),
                };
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
        .setup(move |app| {
            let bundled_root = app.path().resource_dir().ok();
            let require_bundled_catalogue = cfg!(all(target_os = "macos", not(debug_assertions)));
            let asset_root = app
                .path()
                .resource_dir()
                .map(|p| p.join("assets"))
                .map_err(|e| e.to_string());
            let directory = app
                .path()
                .app_local_data_dir()
                .map_err(ApiError::unavailable);
            // Test builds can isolate data; release builds always use the application directory.
            #[cfg(debug_assertions)]
            let directory = std::env::var_os("UNLIMITED_NINJA_TEST_DATA_DIR")
                .map(|path| Ok(std::path::PathBuf::from(path)))
                .unwrap_or(directory);
            let path = directory.clone().map(|p| p.join("catalogue.sqlite"));
            if let Some(request) = &install {
                let database = path.as_ref().map_err(Clone::clone).map_err(|e| e.message)?;
                // Resolve the target in this application's launch context, not in a parent CLI
                // that Windows may redirect into a packaged application's private AppData.
                let _ = open_catalogue_with_bundle(
                    database,
                    bundled_root.as_deref(),
                    require_bundled_catalogue,
                )
                .map_err(|e| e.message)?;
                catalogue_install::apply(request, database).map_err(|e| e.to_string())?;
            }
            let user_path = directory.clone().map(|p| p.join("user-data.sqlite"));
            let repository = path.as_ref().map_err(Clone::clone).and_then(|p| {
                open_catalogue_with_bundle(p, bundled_root.as_deref(), require_bundled_catalogue)
            });
            // A packaged launcher can redirect individual AppData files while the nominal parent
            // directory still resolves outside its cache. Media and backups belong to the same
            // physical profile as the opened catalogue, never a different nominal parent.
            let data_directory = path
                .as_ref()
                .ok()
                .and_then(|p| p.canonicalize().ok())
                .and_then(|p| p.parent().map(Path::to_path_buf))
                .or_else(|| directory.as_ref().ok().cloned());
            let media_roots = asset_root.clone().map(|bundled| {
                let mut roots = Vec::new();
                if let Some(directory) = &data_directory {
                    roots.push(directory.join("assets"));
                }
                roots.push(bundled);
                roots
            });
            app.manage(media::MediaRoot(
                media_roots,
                data_directory.as_ref().map(|_| 0),
            ));
            let staging = assets_staging::StagingArea::new(data_directory.as_ref());
            staging.clear();
            app.manage(staging);
            app.manage(game_data::DataPaths::new(data_directory.as_ref()));
            app.manage(catalogue_exchange::ExchangeState::default());
            let user_data = user_path
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|p| open_user_data(p));
            // canonicalize reports the physical path, including Windows package redirection.
            let physical = |path: Result<std::path::PathBuf, ApiError>| {
                path.map(|p| p.canonicalize().unwrap_or(p).display().to_string())
                    .unwrap_or_else(|e| e.message)
            };
            app.manage(RuntimePaths {
                database: physical(path),
                asset_root: asset_root
                    .map(|p| p.canonicalize().unwrap_or(p).display().to_string())
                    .unwrap_or_else(|e| e),
                user_data: physical(user_path),
            });
            app.manage(DesktopState::new(repository));
            app.manage(UserDataState::new(user_data));
            let snapshots = snapshot::SharedSnapshot::new();
            app.manage(snapshots.clone());
            app.manage(generators::GeneratorState::new(snapshots));
            // Guided Discovery: the strategic index, rebuilt when the catalogue identity changes.
            app.manage(strategic::StrategicState::new());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comparison::capture_comparison,
            comparison::list_comparison_pieces,
            comparison::evaluate_comparison,
            formation::pvp_opening_order,
            formation::pvp_hit,
            formation::evaluate_formation,
            formation::inspect_formation_member,
            formation::add_formation_member,
            formation::replace_formation_member,
            formation::remove_formation_member,
            formation::move_formation_member,
            formation::list_saved_formations,
            formation::get_saved_formation,
            formation::create_saved_formation,
            formation::rename_saved_formation,
            formation::update_saved_formation,
            formation::duplicate_saved_formation,
            formation::delete_saved_formation,
            formation::load_saved_formation,
            collections::list_collections,
            collections::get_collection,
            collections::create_collection,
            collections::rename_collection,
            collections::delete_collection,
            collections::add_collection_member,
            collections::set_collection_member_policy,
            collections::remove_collection_member,
            collections::list_collection_candidates,
            collections::describe_candidate_source,
            game_data::audit_catalogue,
            catalogue_exchange::export_catalogue_package,
            catalogue_exchange::preview_catalogue_package,
            catalogue_exchange::apply_catalogue_package,
            catalogue_exchange::discard_catalogue_package,
            catalogue_exchange::export_catalogue_ai_guide,
            game_data::new_game_data_draft,
            game_data::edit_game_data_draft,
            game_data::duplicate_game_data_draft,
            game_data::import_game_data_draft,
            game_data::rebase_game_data_draft,
            game_data::get_game_data_vocabulary,
            game_data::evaluate_game_data_draft,
            game_data::list_game_data_entries,
            game_data::list_game_data_statuses,
            game_data::validate_game_data_status,
            game_data::save_game_data_status,
            game_data::game_data_status_references,
            game_data::delete_game_data_status,
            game_data::restore_original_game_data_draft,
            game_data::apply_game_data_draft,
            game_data::archive_game_data_entry,
            game_data::game_data_delete_impact,
            game_data::delete_game_data_entry,
            game_data::list_catalogue_backups,
            game_data::restore_catalogue_backup,
            game_data::get_catalogue_revision,
            game_data::pick_game_data_image,
            game_data::discard_staged_images,
            generators::get_ninja_generator_options,
            generators::start_ninja_search,
            generators::advance_ninja_search,
            generators::cancel_ninja_search,
            generators::apply_ninja_order,
            generators::get_ninja_families,
            generators::get_ninja_profiles,
            generators::get_ninja_concrete_builds,
            generators::inspect_generated_ninja_build,
            strategic::get_strategic_discovery_options,
            strategic::discover_strategic_profiles,
            strategic::explain_strategic_profile,
            strategic::discover_mechanical_impact,
            strategic::discover_complete_sets,
            strategic::explain_complete_set,
            strategic::explain_mechanical_impact,
            strategic::get_mechanical_populations,
            stat_maximum::maximize_equipment_stat,
            stat_maximum::maximize_accessory_stat,
            get_equipment_builder_options,
            evaluate_equipment_build,
            get_accessory_builder_options,
            evaluate_accessory_build,
            library_filters::get_equipment_semantic_options,
            library_filters::get_accessory_semantic_options,
            library_filters::filter_equipment_sets,
            library_filters::filter_accessory_sets,
            generators::get_equipment_generator_options,
            generators::maximize_ninja_stat,
            generators::start_equipment_search,
            generators::advance_equipment_search,
            generators::cancel_equipment_search,
            generators::get_equipment_search_page,
            generators::list_equipment_profile_variants,
            generators::get_accessory_generator_options,
            generators::start_accessory_search,
            generators::get_accessory_search_page,
            generators::advance_accessory_search,
            generators::cancel_accessory_search,
            generators::list_accessory_profile_variants,
            library_filters::get_ninja_filter_options,
            library_filters::filter_ninjas,
            get_ninja_options,
            get_resolved_ninja,
            evaluate_ninja_build,
            list_saved_equipment_loadouts,
            get_saved_equipment_loadout,
            create_saved_equipment_loadout,
            rename_saved_equipment_loadout,
            update_saved_equipment_loadout,
            duplicate_saved_equipment_loadout,
            delete_saved_equipment_loadout,
            apply_saved_equipment_loadout,
            list_saved_accessory_loadouts,
            get_saved_accessory_loadout,
            create_saved_accessory_loadout,
            rename_saved_accessory_loadout,
            update_saved_accessory_loadout,
            duplicate_saved_accessory_loadout,
            delete_saved_accessory_loadout,
            apply_saved_accessory_loadout,
            list_saved_ninja_builds,
            get_saved_ninja_build,
            create_saved_ninja_build,
            rename_saved_ninja_build,
            update_saved_ninja_build,
            duplicate_saved_ninja_build,
            delete_saved_ninja_build,
            load_saved_ninja_build,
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
    fn bundled_catalogue_seeds_only_new_profiles_and_fails_closed() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let bundle = dir.path().join("bundle");
        let seed = reference_catalogue()?;
        let mut source = StoredCatalogue::from(&seed);
        let mut value: serde_json::Value = serde_json::from_str(&source.documents[0])?;
        value["name"] = serde_json::json!("Distributed Natsu");
        source.documents[0] = value.to_string();
        source.states.insert(
            "ninja:natsu_dragneel".into(),
            ContentState {
                archived: true,
                ..Default::default()
            },
        );
        persistence::catalogue_transfer::export_distribution(
            &source,
            &[Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets")],
            &bundle,
        )?;
        let data = dir.path().join("fresh");
        let path = data.join("catalogue.sqlite");
        let repo = open_catalogue_with_bundle(&path, Some(&bundle), true).unwrap();
        assert_eq!(repo.list()?.len(), 11);
        assert!(repo.snapshot()?.unwrap().archived.is_empty());
        let content = repo
            .get_content(&domain::ContentId("ninja:natsu_dragneel".into()))?
            .unwrap();
        assert_eq!(
            application::catalogue::entry(&content).name,
            "Distributed Natsu"
        );
        let pack = persistence::package::load(&bundle, &bundle.join("bundled-catalogue.json"))?;
        assert!(repo.package_is_current(&pack)?);
        assert!(!data.join("user-data.sqlite").exists());
        drop(repo);
        let existing = dir.path().join("existing/catalogue.sqlite");
        drop(open_catalogue(&existing).unwrap());
        let before = std::fs::read(&existing)?;
        let personal = existing.with_file_name("user-data.sqlite");
        std::fs::write(&personal, b"personal data")?;
        // Even a broken distribution must never replace or block an existing profile.
        std::fs::write(bundle.join("catalogue-content/0000.json"), "damaged")?;
        drop(open_catalogue_with_bundle(&existing, Some(&bundle), true).unwrap());
        assert_eq!(std::fs::read(&existing)?, before);
        assert_eq!(std::fs::read(personal)?, b"personal data");
        let invalid = dir.path().join("invalid/catalogue.sqlite");
        assert!(open_catalogue_with_bundle(&invalid, Some(&bundle), true).is_err());
        assert!(
            !invalid.exists(),
            "Failed initialization must not publish a partial profile"
        );
        std::fs::remove_file(bundle.join("bundled-catalogue.json"))?;
        for root in [Some(bundle.as_path()), None] {
            let error = open_catalogue_with_bundle(&invalid, root, true)
                .err()
                .unwrap();
            assert!(error.message.contains("missing its bundled catalogue"));
            assert!(!invalid.exists());
        }
        drop(open_catalogue_with_bundle(&path, Some(&bundle), true).unwrap());
        Ok(())
    }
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
    fn ninja_builder_reads_the_catalogue_and_creates_nothing() -> AppResult<()> {
        use application::ninja_build::{evaluate_build, ninja_options, resolved_ninja};
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let repo = open_catalogue(&path).unwrap();
        let before = std::fs::read(&path)?;
        let natsu = domain::ContentId("ninja:natsu_dragneel".into());
        let options = ninja_options(&repo, &natsu)?;
        assert_eq!(options.role.code, "SUPPORT");
        assert_eq!(options.awakening_stages.len(), 3);
        let resolved = resolved_ninja(&repo, &natsu, &domain::Stage("AW2".into()))?;
        assert_eq!(resolved.stage, "AW2");
        let build: domain::ManualNinjaBuild = serde_json::from_value(serde_json::json!({
            "profile": {
                "character_id": "ninja:natsu_dragneel", "nature": "FIRE", "awakening_stage": "AW2"
            },
            "equipment": {"weapon": {
                "set_id": "equipment_set:izanami",
                "piece_id": "equipment_piece:izanami_kunai", "stage": "R2"
            }}
        }))?;
        let dto = evaluate_build(&repo, &build)?;
        // A Kunai for a Genjutsu Ninja is reported through the same boundary, not refused.
        assert_eq!(dto.status, "NEEDS_ATTENTION");
        assert_eq!(dto.issues[0].code, "INCOMPATIBLE_WEAPON");
        // Reading never writes: the catalogue is unchanged and no user data file appears.
        assert_eq!(std::fs::read(&path)?, before);
        assert!(!dir.path().join("user-data.sqlite").exists());
        // An unknown Ninja is a renderable error, not a crash.
        let missing = domain::ContentId("ninja:missing".into());
        let error = ninja_options(&repo, &missing).unwrap_err();
        assert_eq!(ApiError::from_read(error).code, "INVALID_DATA");
        Ok(())
    }
    #[test]
    fn equipment_generator_reads_the_catalogue_and_keeps_its_error_codes() -> AppResult<()> {
        use application::equipment_generator::{GenerateRequest, generate, generator_options};
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let repo = open_catalogue(&path).unwrap();
        let before = std::fs::read(&path)?;
        let request = |value: serde_json::Value| -> GenerateRequest {
            serde_json::from_value(value).unwrap()
        };
        let ask = |criteria: serde_json::Value, limit: usize| {
            request(serde_json::json!({
                "query": {"match_mode": "ALL", "criteria": criteria}, "limit": limit
            }))
        };
        let attack = serde_json::json!([
            {"stat_id": "stat:attack", "comparator": "GTE", "value": 40},
            {"stat_id": "stat:damage_rate", "comparator": "GTE", "value": 30}
        ]);
        assert_eq!(generator_options(&repo)?.pool_size, 56);
        let page = generate(&repo, &ask(attack.clone(), 3))?;
        assert_eq!(page.combinations.len(), 3);
        assert_eq!(page.counts.combinations, 3);
        assert!(page.counts.profiles > 3 && page.counts.variants > 100);
        assert!(page.has_more);
        // Reading never writes, and no user data file appears.
        assert_eq!(std::fs::read(&path)?, before);
        assert!(!dir.path().join("user-data.sqlite").exists());
        // Failures the user can act on keep their code across the boundary.
        let failure = |criteria, limit| {
            let error = generate(&repo, &ask(criteria, limit)).unwrap_err();
            ApiError::from_generator(error).code
        };
        assert_eq!(failure(serde_json::json!([]), 3), "INVALID_CRITERIA");
        assert_eq!(failure(attack.clone(), 0), "INVALID_LIMIT");
        let mut stale = ask(attack, 3);
        let mut cursor = page.combinations[0].profiles[0]
            .representative
            .loadout
            .clone();
        cursor.belt.as_mut().unwrap().stage = domain::Stage("R9".into());
        stale.cursor = Some(cursor);
        assert_eq!(
            ApiError::from_generator(generate(&repo, &stale).unwrap_err()).code,
            "INVALID_CURSOR"
        );
        // Anything that is not a generator failure stays a data or storage problem.
        let unrelated: Box<dyn std::error::Error + Send + Sync> =
            "Catalogue has not been imported".into();
        assert_eq!(ApiError::from_generator(unrelated).code, "INVALID_DATA");
        Ok(())
    }
    #[test]
    fn accessory_generator_reads_the_catalogue_and_keeps_its_error_codes() -> AppResult<()> {
        use application::accessory_generator::{GenerateRequest, generate, generator_options};
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let repo = open_catalogue(&path).unwrap();
        let before = std::fs::read(&path)?;
        let ask = |criteria: serde_json::Value, limit: usize| -> GenerateRequest {
            serde_json::from_value(serde_json::json!({
                "query": {"match_mode": "ALL", "criteria": criteria}, "limit": limit
            }))
            .unwrap()
        };
        let attack = serde_json::json!([
            {"stat_id": "stat:attack", "comparator": "GTE", "value": 30}
        ]);
        let options = generator_options(&repo)?;
        assert_eq!((options.pool_size, options.set_count), (40, 4));
        assert!(
            options
                .bonus_stats
                .iter()
                .all(|s| s.stat_id != "stat:force")
        );
        assert!(
            options
                .total_stats
                .iter()
                .any(|s| s.stat_id == "stat:force")
        );
        let page = generate(&repo, &ask(attack.clone(), 3))?;
        assert_eq!(page.combinations.len(), 3);
        assert!(page.counts.profiles >= 3 && page.counts.variants >= 3);
        assert!(page.has_more && page.order_complete);
        // Reading never writes, and no user data file appears.
        assert_eq!(std::fs::read(&path)?, before);
        assert!(!dir.path().join("user-data.sqlite").exists());
        // Failures the user can act on keep their code across the boundary.
        let failure = |criteria, limit| {
            let error = generate(&repo, &ask(criteria, limit)).unwrap_err();
            ApiError::from_generator(error).code
        };
        assert_eq!(failure(serde_json::json!([]), 3), "INVALID_CRITERIA");
        assert_eq!(failure(attack.clone(), 0), "INVALID_LIMIT");
        let mut stale = ask(attack, 3);
        let mut cursor = page.combinations[0].profiles[0]
            .representative
            .loadout
            .clone();
        cursor.ring.as_mut().unwrap().stage = domain::Stage("R9".into());
        stale.cursor = Some(cursor);
        assert_eq!(
            ApiError::from_generator(generate(&repo, &stale).unwrap_err()).code,
            "INVALID_CURSOR"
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
