//! Small read-only calculations use the shared immutable snapshot, not the ranking/session gate.
//! A Collection named by the pool is read once, to resolve the explicit pool; the calculation then
//! runs over that pool only, with user data released. `All` and a frozen pool never touch user
//! data.
use crate::{
    ApiError, DesktopState, UserDataState, generators::with_collections_if,
    snapshot::SharedSnapshot,
};
use application::stat_maximum::*;
#[tauri::command]
pub async fn maximize_equipment_stat(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    request: EquipmentMaximumRequest,
) -> Result<EquipmentMaximumDto, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    let user = user.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let named = matches!(request.pool, MaximumPoolRequest::Collection { .. });
        let resolved = with_collections_if(&user, named, |repository| {
            resolve_equipment_request(&snapshot, repository, &request.pool)
        })?;
        equipment_maximum_resolved(&snapshot, &request.objective, &request.scope, &resolved)
            .map_err(ApiError::from_generator)
    })
    .await
    .map_err(ApiError::unavailable)?
}
#[tauri::command]
pub async fn maximize_accessory_stat(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    request: AccessoryMaximumRequest,
) -> Result<AccessoryMaximumDto, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    let user = user.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let named = matches!(request.pool, MaximumPoolRequest::Collection { .. });
        let resolved = with_collections_if(&user, named, |repository| {
            resolve_accessory_request(&snapshot, repository, &request.pool)
        })?;
        accessory_maximum_resolved(&snapshot, &request.objective, &request.scope, &resolved)
            .map_err(ApiError::from_generator)
    })
    .await
    .map_err(ApiError::unavailable)?
}
