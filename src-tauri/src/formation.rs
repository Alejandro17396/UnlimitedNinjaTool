//! Formation Builder over IPC (M11): thin wrappers over `application::formation` and
//! `application::saved_formations`. Nothing here decides a rule. Every command works on the shared
//! catalogue snapshot (one coherent catalogue per call, no catalogue lock while it computes) and
//! holds no Generator gate, so editing a Formation never waits behind a heavy search. Only the
//! saved-Formation commands touch user data, each write being one explicit action and one
//! transaction; evaluating and composing never write.
use crate::{ApiError, DesktopState, UserDataState, snapshot::SharedSnapshot};
use application::{
    AppResult,
    catalogue::CatalogueSnapshot,
    formation::{self, ChangeOutcomeDto, FormationError, FormationEvaluationDto, MemberSource},
    saved_formations::{self, SavedFormationDto},
    user_data::now_utc,
};
use domain::{FormationMemberId, ManualFormation, SavedFormationId};
use persistence::SqliteUserData;
use std::sync::Arc;

impl ApiError {
    /// Formation failures the user can act on keep their own code; saved-Formation failures keep
    /// the user-data codes; anything else is a storage or data problem.
    pub(crate) fn from_formation(error: Box<dyn std::error::Error + Send + Sync>) -> Self {
        match error.downcast_ref::<FormationError>() {
            Some(e) => Self {
                code: e.code,
                message: e.message.clone(),
            },
            None => Self::from_saved(error),
        }
    }
}

/// Runs a pure Formation computation on a blocking thread over one shared snapshot.
async fn compute<T: Send + 'static>(
    catalogue: &DesktopState,
    snapshots: &SharedSnapshot,
    work: impl FnOnce(&CatalogueSnapshot) -> AppResult<T> + Send + 'static,
) -> Result<T, ApiError> {
    let snapshot = snapshots.get(catalogue)?;
    tauri::async_runtime::spawn_blocking(move || {
        work(snapshot.as_ref()).map_err(ApiError::from_formation)
    })
    .await
    .map_err(ApiError::unavailable)?
}
/// Saved-Formation work: one shared snapshot to validate against and the user-data connection.
async fn saved<T: Send + 'static>(
    catalogue: &DesktopState,
    snapshots: &SharedSnapshot,
    user: &UserDataState,
    work: impl FnOnce(&CatalogueSnapshot, &mut SqliteUserData) -> AppResult<T> + Send + 'static,
) -> Result<T, ApiError> {
    let snapshot: Arc<CatalogueSnapshot> = snapshots.get(catalogue)?;
    let user = user.clone();
    tauri::async_runtime::spawn_blocking(move || {
        user.with(|u| work(snapshot.as_ref(), u).map_err(ApiError::from_formation))
    })
    .await
    .map_err(ApiError::unavailable)?
}

/// Evaluates every member of the Formation together; nothing is written or stored.
#[tauri::command]
pub async fn evaluate_formation(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    formation: ManualFormation,
) -> Result<FormationEvaluationDto, ApiError> {
    compute(&catalogue, &snapshots, move |s| {
        formation::evaluate(s, &formation)
    })
    .await
}
#[tauri::command]
pub async fn pvp_opening_order(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    formation: ManualFormation,
    opponent: Option<ManualFormation>,
) -> Result<Vec<formation::OpeningSpeed>, ApiError> {
    compute(&catalogue, &snapshots, move |s| {
        formation::opening_order(s, &formation, opponent.as_ref())
    })
    .await
}
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn pvp_hit(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    formation: ManualFormation,
    opponent: ManualFormation,
    attacker: FormationMemberId,
    rival: bool,
    trial: Option<formation::TrialHit>,
    hp: std::collections::BTreeMap<FormationMemberId, u64>,
    battle: Option<formation::BattleOptions>,
) -> Result<formation::HitReport, ApiError> {
    compute(&catalogue, &snapshots, move |s| {
        formation::preview_hit(s, &formation, &opponent, attacker, rival, trial, hp, battle)
    })
    .await
}
/// The engine's own result for one member, for the Technical view; evaluated again, never cached.
#[tauri::command]
pub async fn inspect_formation_member(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    formation: ManualFormation,
    member_id: FormationMemberId,
) -> Result<serde_json::Value, ApiError> {
    compute(&catalogue, &snapshots, move |s| {
        formation::inspect(s, &formation, member_id)
    })
    .await
}
/// Adds a member in the first free position, or says why it cannot and who could leave.
#[tauri::command]
pub async fn add_formation_member(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    formation: ManualFormation,
    source: MemberSource,
) -> Result<ChangeOutcomeDto, ApiError> {
    compute(&catalogue, &snapshots, move |s| {
        formation::add_member(s, &formation, &source)
    })
    .await
}
/// Replaces a member's whole build with a new instance, validated as the Formation without the
/// retired member plus the new one.
#[tauri::command]
pub async fn replace_formation_member(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    formation: ManualFormation,
    member_id: FormationMemberId,
    source: MemberSource,
) -> Result<ChangeOutcomeDto, ApiError> {
    compute(&catalogue, &snapshots, move |s| {
        formation::replace_member(s, &formation, member_id, &source)
    })
    .await
}
#[tauri::command]
pub async fn remove_formation_member(
    formation: ManualFormation,
    member_id: FormationMemberId,
) -> Result<ChangeOutcomeDto, ApiError> {
    formation::remove_member(&formation, member_id).map_err(ApiError::from_formation)
}
#[tauri::command]
pub async fn move_formation_member(
    formation: ManualFormation,
    member_id: FormationMemberId,
    to: usize,
) -> Result<ChangeOutcomeDto, ApiError> {
    formation::move_member(&formation, member_id, to).map_err(ApiError::from_formation)
}

#[tauri::command]
pub async fn list_saved_formations(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    query: Option<String>,
) -> Result<Vec<SavedFormationDto>, ApiError> {
    saved(&catalogue, &snapshots, &user, move |s, u| {
        saved_formations::list(&*u, s, query.as_deref())
    })
    .await
}
#[tauri::command]
pub async fn get_saved_formation(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: SavedFormationId,
) -> Result<SavedFormationDto, ApiError> {
    saved(&catalogue, &snapshots, &user, move |s, u| {
        saved_formations::get(&*u, s, id)
    })
    .await
}
/// "Save" of a new document and "Save As": always a new saved Formation.
#[tauri::command]
pub async fn create_saved_formation(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    name: String,
    formation: ManualFormation,
) -> Result<SavedFormationDto, ApiError> {
    saved(&catalogue, &snapshots, &user, move |s, u| {
        saved_formations::create(u, s, &name, &formation, &now_utc())
    })
    .await
}
#[tauri::command]
pub async fn rename_saved_formation(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: SavedFormationId,
    name: String,
) -> Result<SavedFormationDto, ApiError> {
    saved(&catalogue, &snapshots, &user, move |s, u| {
        saved_formations::rename(u, s, id, &name, &now_utc())
    })
    .await
}
/// "Save" of a loaded document: replaces the stored Formation of that identity.
#[tauri::command]
pub async fn update_saved_formation(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: SavedFormationId,
    formation: ManualFormation,
) -> Result<SavedFormationDto, ApiError> {
    saved(&catalogue, &snapshots, &user, move |s, u| {
        saved_formations::update(u, s, id, &formation, &now_utc())
    })
    .await
}
#[tauri::command]
pub async fn duplicate_saved_formation(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: SavedFormationId,
    name: Option<String>,
) -> Result<SavedFormationDto, ApiError> {
    saved(&catalogue, &snapshots, &user, move |s, u| {
        saved_formations::duplicate(u, s, id, name.as_deref(), &now_utc())
    })
    .await
}
#[tauri::command]
pub async fn delete_saved_formation(
    user: tauri::State<'_, UserDataState>,
    id: SavedFormationId,
) -> Result<(), ApiError> {
    let user = user.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        user.with(|u| saved_formations::delete(u, id).map_err(ApiError::from_formation))
    })
    .await
    .map_err(ApiError::unavailable)?
}
/// The stored Formation to copy into the workspace, or `NEEDS_ATTENTION`. Never writes.
#[tauri::command]
pub async fn load_saved_formation(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    id: SavedFormationId,
) -> Result<ManualFormation, ApiError> {
    saved(&catalogue, &snapshots, &user, move |s, u| {
        saved_formations::load(&*u, s, id)
    })
    .await
}
