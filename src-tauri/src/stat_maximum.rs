//! Small read-only calculations use the shared immutable snapshot, not the ranking/session gate.
use crate::{ApiError, DesktopState, snapshot::SharedSnapshot};
use application::stat_maximum::*;
#[tauri::command]
pub async fn maximize_equipment_stat(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    request: EquipmentMaximumRequest,
) -> Result<EquipmentMaximumDto, ApiError> {
    let snapshot = snapshots.get(&catalogue)?;
    tauri::async_runtime::spawn_blocking(move || {
        equipment_maximum(&snapshot, &request).map_err(ApiError::from_read)
    })
    .await
    .map_err(ApiError::unavailable)?
}
#[tauri::command]
pub async fn maximize_accessory_stat(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    request: AccessoryMaximumRequest,
) -> Result<AccessoryMaximumDto, ApiError> {
    let snapshot = snapshots.get(&catalogue)?;
    tauri::async_runtime::spawn_blocking(move || {
        accessory_maximum(&snapshot, &request).map_err(ApiError::from_read)
    })
    .await
    .map_err(ApiError::unavailable)?
}
