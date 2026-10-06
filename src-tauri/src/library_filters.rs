//! Filter commands of the Library and the Collection candidate pickers: read-only wrappers over
//! the semantic filters of `application`, evaluated on the shared catalogue snapshot (read once,
//! no catalogue lock, no repeated validation) so that filtering stays interactive.
//! They decide nothing: Rust's filters answer which entities match; the callers only intersect
//! that answer with their own lists.
use crate::{ApiError, DesktopState, snapshot::SharedSnapshot};
use application::{
    ninja_filter::{
        NinjaFilterOptionsDto, NinjaFilterResultDto, NinjaSemanticQuery, ninja_filter_options_in,
        query_ninjas_in,
    },
    semantic_filter::{
        AccessorySemanticQuery, AccessorySemanticResultDto, EquipmentSemanticQuery,
        SemanticOptionsDto, SemanticResultDto, accessory_semantic_options,
        equipment_semantic_options, query_accessory_sets_in, query_equipment_sets_in,
    },
};

/// Runs a pure read on a blocking thread over one shared snapshot.
async fn compute<T: Send + 'static>(
    catalogue: &DesktopState,
    snapshots: &SharedSnapshot,
    work: impl FnOnce(&application::catalogue::CatalogueSnapshot) -> application::AppResult<T>
    + Send
    + 'static,
) -> Result<T, ApiError> {
    let snapshot = snapshots.get_active(catalogue)?;
    tauri::async_runtime::spawn_blocking(move || {
        work(snapshot.as_ref()).map_err(ApiError::from_read)
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn get_equipment_semantic_options(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
) -> Result<SemanticOptionsDto, ApiError> {
    compute(&catalogue, &snapshots, equipment_semantic_options).await
}
#[tauri::command]
pub async fn get_accessory_semantic_options(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
) -> Result<SemanticOptionsDto, ApiError> {
    compute(&catalogue, &snapshots, accessory_semantic_options).await
}
#[tauri::command]
pub async fn filter_equipment_sets(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    query: EquipmentSemanticQuery,
) -> Result<SemanticResultDto, ApiError> {
    compute(&catalogue, &snapshots, move |s| {
        query_equipment_sets_in(s, &query)
    })
    .await
}
#[tauri::command]
pub async fn filter_accessory_sets(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    query: AccessorySemanticQuery,
) -> Result<AccessorySemanticResultDto, ApiError> {
    compute(&catalogue, &snapshots, move |s| {
        query_accessory_sets_in(s, &query)
    })
    .await
}
/// Advanced Filters of the Ninja selector (M7) and of the Library: read-only, static information.
#[tauri::command]
pub async fn get_ninja_filter_options(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
) -> Result<NinjaFilterOptionsDto, ApiError> {
    compute(&catalogue, &snapshots, ninja_filter_options_in).await
}
#[tauri::command]
pub async fn filter_ninjas(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    query: NinjaSemanticQuery,
) -> Result<NinjaFilterResultDto, ApiError> {
    compute(&catalogue, &snapshots, move |s| query_ninjas_in(s, &query)).await
}
