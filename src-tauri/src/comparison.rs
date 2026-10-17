//! Read-only comparison IPC. Each response uses one coherent shared catalogue; no compute gate
//! or mutation of catalogue/user data is involved.
use crate::{ApiError, DesktopState, UserDataState, snapshot::SharedSnapshot};
use application::{
    comparison::{self, Request, Response, SelectionSnapshot, Source},
    user_data::{InMemoryUserData, now_utc},
};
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
