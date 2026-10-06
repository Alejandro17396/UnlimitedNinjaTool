//! Collections / Generation Pools over IPC: thin wrappers over `application::collections` and
//! `application::candidate_source`. Nothing here decides a rule. Every command works on the
//! shared catalogue snapshot (no catalogue lock) and the user-data connection; each write is one
//! explicit user action and one transaction, and only touches `user-data.sqlite`.
//! `describe_candidate_source` reads a Collection only when the source names one, so `All` keeps
//! working when user data is unavailable.
use crate::{ApiError, DesktopState, UserDataState, snapshot::SharedSnapshot};
use application::{
    AppResult,
    candidate_source::{CandidateSource, SourceInfoDto, describe_source},
    catalogue::CatalogueSnapshot,
    collections::{self, CandidateEntityDto, CollectionDto},
};
use domain::{CollectionDomain, CollectionId, CollectionMember, ContentId, StagePolicy};
use persistence::SqliteUserData;
use std::sync::Arc;

/// Collection work: one shared snapshot to resolve members against and the user-data connection.
async fn with_user<T: Send + 'static>(
    catalogue: &DesktopState,
    snapshots: &SharedSnapshot,
    user: &UserDataState,
    work: impl FnOnce(&CatalogueSnapshot, &mut SqliteUserData) -> AppResult<T> + Send + 'static,
) -> Result<T, ApiError> {
    let snapshot: Arc<CatalogueSnapshot> = snapshots.get_active(catalogue)?;
    let user = user.clone();
    tauri::async_runtime::spawn_blocking(move || {
        user.with(|u| work(snapshot.as_ref(), u).map_err(ApiError::from_generator))
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn list_collections(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    domain: Option<CollectionDomain>,
) -> Result<Vec<CollectionDto>, ApiError> {
    with_user(&catalogue, &snapshots, &user, move |s, u| {
        collections::list(s, &*u, domain)
    })
    .await
}
#[tauri::command]
pub async fn get_collection(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: CollectionId,
) -> Result<CollectionDto, ApiError> {
    with_user(&catalogue, &snapshots, &user, move |s, u| {
        collections::get(s, &*u, id)
    })
    .await
}
#[tauri::command]
pub async fn create_collection(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    domain: CollectionDomain,
    name: String,
) -> Result<CollectionDto, ApiError> {
    with_user(&catalogue, &snapshots, &user, move |s, u| {
        collections::create(s, u, domain, &name)
    })
    .await
}
#[tauri::command]
pub async fn rename_collection(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: CollectionId,
    name: String,
) -> Result<CollectionDto, ApiError> {
    with_user(&catalogue, &snapshots, &user, move |s, u| {
        collections::rename(s, u, id, &name)
    })
    .await
}
#[tauri::command]
pub async fn delete_collection(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: CollectionId,
) -> Result<(), ApiError> {
    with_user(&catalogue, &snapshots, &user, move |_, u| {
        collections::delete(u, id)
    })
    .await
}
/// Adds a Ninja, or an Equipment/Accessory set with its stage policy. Adding what is there changes
/// nothing.
#[tauri::command]
pub async fn add_collection_member(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: CollectionId,
    member: CollectionMember,
) -> Result<CollectionDto, ApiError> {
    with_user(&catalogue, &snapshots, &user, move |s, u| {
        collections::add_member(s, u, id, &member)
    })
    .await
}
#[tauri::command]
pub async fn set_collection_member_policy(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: CollectionId,
    content_id: ContentId,
    stage_policy: StagePolicy,
) -> Result<CollectionDto, ApiError> {
    with_user(&catalogue, &snapshots, &user, move |s, u| {
        collections::set_member_policy(s, u, id, &content_id, stage_policy)
    })
    .await
}
#[tauri::command]
pub async fn remove_collection_member(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: CollectionId,
    content_id: ContentId,
) -> Result<CollectionDto, ApiError> {
    with_user(&catalogue, &snapshots, &user, move |s, u| {
        collections::remove_member(s, u, id, &content_id)
    })
    .await
}
/// What a Collection of the domain can contain today (Ninjas, or sets with their stages).
#[tauri::command]
pub async fn list_collection_candidates(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    domain: CollectionDomain,
) -> Result<Vec<CandidateEntityDto>, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    collections::catalogue_entities(&snapshot, domain).map_err(ApiError::from_generator)
}
/// What a Candidate Source resolves to (counts, usable and unusable members, the entities that
/// take part), for the forms of the Generators. `All` never reads user data.
#[tauri::command]
pub async fn describe_candidate_source(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    domain: CollectionDomain,
    source: CandidateSource,
) -> Result<SourceInfoDto, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    crate::generators::with_collections(&user, &source, |repository| {
        describe_source(&snapshot, repository, domain, &source)
    })
}
