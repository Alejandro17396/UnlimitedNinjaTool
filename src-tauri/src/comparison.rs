//! Read-only comparison IPC. Each response uses one coherent shared catalogue; no compute gate
//! or mutation of catalogue/user data is involved.
use crate::{ApiError, DesktopState, UserDataState, snapshot::SharedSnapshot};
use application::{
    comparison::{self, Request, Response, SelectionSnapshot, Source},
    user_data::{InMemoryUserData, now_utc},
};

// The comparison picker only needs selectable pieces. Builder previews and semantic
// filter indices are not part of this list.
#[tauri::command]
pub async fn list_comparison_pieces(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    domain: PieceDomain,
) -> Result<PieceOptions, ApiError> {
    let catalogue = catalogue.inner().clone();
    let snapshots = snapshots.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = snapshots.get_active(&catalogue)?;
        match domain {
            PieceDomain::Equipment => {
                application::equipment_build::options(&snapshot).map(PieceOptions::Equipment)
            }
            PieceDomain::Accessory => {
                application::accessory_build::options(&snapshot).map(PieceOptions::Accessory)
            }
        }
        .map_err(ApiError::from_read)
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PieceDomain {
    Equipment,
    Accessory,
}
#[derive(serde::Serialize)]
#[serde(untagged)]
pub enum PieceOptions {
    Equipment(Vec<application::equipment_build::EquipmentOptionDto>),
    Accessory(Vec<application::accessory_build::AccessoryOptionDto>),
}
#[tauri::command]
pub async fn capture_comparison(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    source: Source,
) -> Result<SelectionSnapshot, ApiError> {
    let snapshot = snapshots.get(&catalogue)?;
    let user = user.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let at = now_utc();
        if matches!(source, Source::Saved { .. }) {
            user.with(|u| {
                comparison::capture(&snapshot, source, u, &at).map_err(ApiError::from_saved)
            })
        } else {
            comparison::capture(&snapshot, source, &InMemoryUserData::default(), &at)
                .map_err(ApiError::from_read)
        }
    })
    .await
    .map_err(ApiError::unavailable)?
}
#[tauri::command]
pub async fn evaluate_comparison(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    request: Request,
    formation_query: Option<application::formation_comparison::PackageQuery>,
) -> Result<Response, ApiError> {
    let snapshot = snapshots.get(&catalogue)?;
    tauri::async_runtime::spawn_blocking(move || {
        comparison::compare_with_query(&snapshot, &request, formation_query)
            .map_err(ApiError::from_read)
    })
    .await
    .map_err(ApiError::unavailable)?
}
