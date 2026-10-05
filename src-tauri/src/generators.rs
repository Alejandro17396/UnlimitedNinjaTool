//! Equipment and Accessory Generators over IPC (M8, M9, M9.2): read-only, nothing is stored. The
//! candidate pool is the whole catalogue. A search is a temporary session kept in Rust: Generate
//! ranks the Structural Combinations once and answers with page 1; every other page is expanded from
//! that ranking. Heavy work never holds the catalogue's lock (`DesktopState`): the catalogue is
//! immutable while the application runs, so one snapshot of it is read once and shared, and the
//! rankings run behind their own gate, one at a time, so that Builders, details and images keep
//! answering and two rankings never add their memory peaks.
use crate::{ApiError, DesktopState};
use application::{
    accessory_generator as accessory,
    catalogue::{CatalogueRepository, CatalogueSnapshot},
    equipment_generator as equipment,
    search_session::ComputeGate,
};
use std::sync::{Arc, Mutex};

/// The Generators' shared state: the catalogue snapshot and at most one search session each.
#[derive(Clone)]
pub struct GeneratorState(Arc<Inner>);
struct Inner {
    gate: Arc<ComputeGate>,
    snapshot: Mutex<Option<Arc<CatalogueSnapshot>>>,
    equipment: equipment::EquipmentSearches,
    accessory: accessory::AccessorySearches,
    ninja: application::ninja_generator::NinjaSearches,
}
impl GeneratorState {
    pub fn new() -> Self {
        // Share the compute gate across all Generator searches and Ninja lazy recovery.
        let gate = Arc::new(ComputeGate::default());
        Self(Arc::new(Inner {
            gate: gate.clone(),
            snapshot: Mutex::new(None),
            equipment: equipment::EquipmentSearches::new("equipment", gate.clone()),
            accessory: accessory::AccessorySearches::new("accessory", gate.clone()),
            ninja: application::ninja_generator::NinjaSearches::new("ninja", gate),
        }))
    }
    /// The catalogue as the Generators read it: read once, under the catalogue's lock for as long
    /// as that read takes, and shared afterwards. The catalogue is only replaced when the
    /// application starts, before any command runs.
    pub(crate) fn snapshot(
        &self,
        catalogue: &DesktopState,
    ) -> Result<Arc<CatalogueSnapshot>, ApiError> {
        let mut cached = self
            .0
            .snapshot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(snapshot) = cached.as_ref() {
            return Ok(snapshot.clone());
        }
        let snapshot = catalogue.with(|repository| {
            repository
                .snapshot()
                .map_err(ApiError::from_read)?
                .ok_or_else(|| ApiError::unavailable("Catalogue has not been imported"))
        })?;
        let snapshot = Arc::new(snapshot);
        *cached = Some(snapshot.clone());
        Ok(snapshot)
    }
}

/// Runs a Generator job on a blocking thread without taking the catalogue's lock for its duration.
async fn heavy<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn get_ninja_generator_options(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
) -> Result<application::ninja_generator::Options, ApiError> {
    let (c, g) = (catalogue.inner().clone(), generators.inner().clone());
    heavy(move || {
        application::ninja_generator::options(g.snapshot(&c)?.as_ref())
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn start_ninja_search(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    request: application::ninja_generator::StartRequest,
) -> Result<application::ninja_generator::SearchDto, ApiError> {
    let (c, g) = (catalogue.inner().clone(), generators.inner().clone());
    heavy(move || {
        application::ninja_generator::start(&g.0.ninja, g.snapshot(&c)?, request)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn get_ninja_families(
    generators: tauri::State<'_, GeneratorState>,
    request: application::ninja_generator::PageRequest,
) -> Result<Vec<application::ninja_generator::BuildFamily>, ApiError> {
    let g = generators.inner().clone();
    heavy(move || {
        application::ninja_generator::families(&g.0.ninja, request)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn get_ninja_profiles(
    generators: tauri::State<'_, GeneratorState>,
    request: application::ninja_generator::ProfileRequest,
) -> Result<application::ninja_generator::ProfilePage, ApiError> {
    let g = generators.inner().clone();
    heavy(move || {
        let _gate = g.0.gate.acquire();
        application::ninja_generator::profiles(&g.0.ninja, request)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn get_ninja_concrete_builds(
    generators: tauri::State<'_, GeneratorState>,
    request: application::ninja_generator::ConcreteRequest,
) -> Result<application::ninja_generator::ConcretePageDto, ApiError> {
    let g = generators.inner().clone();
    heavy(move || {
        let _gate = g.0.gate.acquire();
        application::ninja_generator::concrete(&g.0.ninja, request)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn inspect_generated_ninja_build(
    generators: tauri::State<'_, GeneratorState>,
    request: application::ninja_generator::InspectRequest,
) -> Result<application::ninja_build::NinjaBuildDto, ApiError> {
    let g = generators.inner().clone();
    heavy(move || {
        let _gate = g.0.gate.acquire();
        application::ninja_generator::inspect(&g.0.ninja, request).map_err(ApiError::from_generator)
    })
    .await
}

#[tauri::command]
pub async fn start_equipment_search(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    request: equipment::SearchRequest,
) -> Result<equipment::SearchPageDto, ApiError> {
    let (catalogue, generators) = (catalogue.inner().clone(), generators.inner().clone());
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        equipment::start_search(&generators.0.equipment, &snapshot, &request)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn get_equipment_search_page(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    request: equipment::SearchPageRequest,
) -> Result<equipment::SearchPageDto, ApiError> {
    let (catalogue, generators) = (catalogue.inner().clone(), generators.inner().clone());
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        equipment::search_page(&generators.0.equipment, &snapshot, &request)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn list_equipment_profile_variants(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    request: equipment::VariantsRequest,
) -> Result<equipment::VariantsPageDto, ApiError> {
    let (catalogue, generators) = (catalogue.inner().clone(), generators.inner().clone());
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        equipment::variants_for_snapshot(&snapshot, &request).map_err(ApiError::from_generator)
    })
    .await
}

#[tauri::command]
pub async fn start_accessory_search(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    request: accessory::SearchRequest,
) -> Result<accessory::SearchPageDto, ApiError> {
    let (catalogue, generators) = (catalogue.inner().clone(), generators.inner().clone());
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        accessory::start_search(&generators.0.accessory, &snapshot, &request)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn get_accessory_search_page(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    request: accessory::SearchPageRequest,
) -> Result<accessory::SearchPageDto, ApiError> {
    let (catalogue, generators) = (catalogue.inner().clone(), generators.inner().clone());
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        accessory::search_page(&generators.0.accessory, &snapshot, &request)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn list_accessory_profile_variants(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    request: accessory::VariantsRequest,
) -> Result<accessory::VariantsPageDto, ApiError> {
    let (catalogue, generators) = (catalogue.inner().clone(), generators.inner().clone());
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        accessory::variants_for_snapshot(&snapshot, &request).map_err(ApiError::from_generator)
    })
    .await
}
