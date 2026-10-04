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
    snapshot: Mutex<Option<Arc<CatalogueSnapshot>>>,
    equipment: equipment::EquipmentSearches,
    accessory: accessory::AccessorySearches,
}
impl GeneratorState {
    pub fn new() -> Self {
        // One gate for both: two huge rankings must not run together.
        let gate = Arc::new(ComputeGate::default());
        Self(Arc::new(Inner {
            snapshot: Mutex::new(None),
            equipment: equipment::EquipmentSearches::new("equipment", gate.clone()),
            accessory: accessory::AccessorySearches::new("accessory", gate),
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
