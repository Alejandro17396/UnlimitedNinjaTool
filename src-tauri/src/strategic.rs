//! Guided Discovery commands (docs/43, ADR-045): read-only wrappers over
//! `application::strategic_discovery`, which presents the Strategic Signals Engine (docs/42).
//!
//! The discovery index (every entity's signals and the catalogue populations) is built once per
//! catalogue identity (`pack@version+rN`) from the shared active snapshot and reused by every
//! query and "Why?" until the catalogue changes: the Game Data Manager's writes drop the shared
//! snapshot, the next read carries the new revision, and the index is rebuilt for it. Changing a
//! chip, the minimum band, the lens, the tier, the stage or the kind never rebuilds it.
//!
//! `Current` reads the user's Saved Ninja Builds at the moment of the query (user data is never
//! cached here and never written).
use crate::{ApiError, DesktopState, UserDataState, snapshot::SharedSnapshot};
use application::{
    catalogue::CatalogueSnapshot,
    strategic_discovery::{
        CurrentStages, DiscoveryIndex, DiscoveryOptions, DiscoveryRequest, DiscoveryResponse,
        ExplainRequest, Explanation, StageChoice, options,
    },
    user_data::SavedNinjaBuildRepository,
};
use std::sync::{Arc, Mutex};

/// The cached discovery index, keyed by the catalogue identity it was built from.
#[derive(Clone, Default)]
pub struct StrategicState(Arc<Mutex<Option<Arc<DiscoveryIndex>>>>);
impl StrategicState {
    pub fn new() -> Self {
        Self::default()
    }
    /// The index of `snapshot`'s catalogue: the cached one when the identity is the same, a new one
    /// otherwise (the previous index is dropped). Concurrent callers wait for one build.
    pub(crate) fn index_for(&self, snapshot: Arc<CatalogueSnapshot>) -> Arc<DiscoveryIndex> {
        let mut cached = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(index) = cached.as_ref()
            && *index.identity() == snapshot.identity()
        {
            return index.clone();
        }
        let index = Arc::new(DiscoveryIndex::build(snapshot));
        *cached = Some(index.clone());
        index
    }
    /// The identity of the cached index, if any (tests).
    #[cfg(test)]
    pub(crate) fn cached_identity(&self) -> Option<String> {
        self.0
            .lock()
            .unwrap()
            .as_ref()
            .map(|i| i.identity().to_string())
    }
}

fn current_stages(user: &UserDataState) -> Result<CurrentStages, ApiError> {
    user.with(|u| {
        u.list_builds()
            .map(|builds| CurrentStages::from_saved_builds(&builds))
            .map_err(ApiError::from_saved)
    })
}

/// The query and its answer on a blocking thread, from the cached index.
pub(crate) fn discover_in(
    state: &StrategicState,
    snapshot: Arc<CatalogueSnapshot>,
    request: &DiscoveryRequest,
    current: &CurrentStages,
) -> Result<DiscoveryResponse, ApiError> {
    state
        .index_for(snapshot)
        .discover(request, current)
        .map_err(|e| ApiError::invalid(e.to_string()))
}

#[tauri::command]
pub fn get_strategic_discovery_options() -> DiscoveryOptions {
    options()
}

#[tauri::command]
pub async fn discover_strategic_profiles(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    strategic: tauri::State<'_, StrategicState>,
    request: DiscoveryRequest,
) -> Result<DiscoveryResponse, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    let state = strategic.inner().clone();
    let user = user.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let current = if request.stage == StageChoice::Current {
            current_stages(&user)?
        } else {
            CurrentStages::default()
        };
        discover_in(&state, snapshot, &request, &current)
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn explain_strategic_profile(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    strategic: tauri::State<'_, StrategicState>,
    request: ExplainRequest,
) -> Result<Explanation, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    let state = strategic.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        state
            .index_for(snapshot)
            .explain(&request)
            .map_err(|e| ApiError::invalid(e.to_string()))
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn discover_mechanical_impact(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    strategic: tauri::State<'_, StrategicState>,
    request: application::mechanical_discovery::MechanicalRequest,
) -> Result<application::mechanical_discovery::MechanicalResponse, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    let state = strategic.inner().clone();
    let user = user.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let current = if request.stage == StageChoice::Current {
            current_stages(&user)?
        } else {
            CurrentStages::default()
        };
        state
            .index_for(snapshot)
            .discover_mechanical(&request, &current)
            .map_err(|e| ApiError::invalid(e.to_string()))
    })
    .await
    .map_err(ApiError::unavailable)?
}
#[tauri::command]
pub async fn explain_mechanical_impact(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    user: tauri::State<'_, UserDataState>,
    strategic: tauri::State<'_, StrategicState>,
    id: domain::ContentId,
    stage: domain::Stage,
    request: application::mechanical_discovery::MechanicalRequest,
) -> Result<serde_json::Value, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    let state = strategic.inner().clone();
    let user = user.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let current = if request.stage == StageChoice::Current {
            current_stages(&user)?
        } else {
            CurrentStages::default()
        };
        state
            .index_for(snapshot)
            .explain_mechanical_with_current(&id, &stage, &request, &current)
            .and_then(|e| application::mechanical_discovery::compact_explanation(&e))
            .map_err(|e| ApiError::invalid(e.to_string()))
    })
    .await
    .map_err(ApiError::unavailable)?
}
#[tauri::command]
pub async fn get_mechanical_populations(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    strategic: tauri::State<'_, StrategicState>,
    request: Option<application::mechanical_discovery::MechanicalRequest>,
) -> Result<Vec<application::mechanical_discovery::MechanicalPopulation>, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    let state = strategic.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let index = state.index_for(snapshot);
        request
            .as_ref()
            .map_or_else(
                || index.mechanical_populations(),
                |q| index.mechanical_populations_for(q),
            )
            .map_err(|e| ApiError::invalid(e.to_string()))
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn discover_complete_sets(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    strategic: tauri::State<'_, StrategicState>,
    request: application::gear_discovery::GearRequest,
) -> Result<application::gear_discovery::GearResponse, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    let state = strategic.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        state
            .index_for(snapshot)
            .discover_gear(&request)
            .map_err(|e| ApiError::invalid(e.to_string()))
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[tauri::command]
pub async fn explain_complete_set(
    catalogue: tauri::State<'_, DesktopState>,
    snapshots: tauri::State<'_, SharedSnapshot>,
    strategic: tauri::State<'_, StrategicState>,
    id: domain::ContentId,
    request: application::gear_discovery::GearRequest,
) -> Result<application::gear_discovery::GearExplanation, ApiError> {
    let snapshot = snapshots.get_active(&catalogue)?;
    let state = strategic.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        state
            .index_for(snapshot)
            .explain_gear(&id, &request)
            .map_err(|e| ApiError::invalid(e.to_string()))
    })
    .await
    .map_err(ApiError::unavailable)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::{
        catalogue::{ValidatedCatalogue, import_catalogue},
        desktop::reference_catalogue,
        strategic_discovery::{EntityKind, ExplainRequest, StrategicProfile, Tier},
    };

    fn state() -> (tempfile::TempDir, DesktopState) {
        let dir = tempfile::tempdir().unwrap();
        let catalogue = DesktopState::new(Ok(crate::open_catalogue(
            &dir.path().join("catalogue.sqlite"),
        )
        .unwrap()));
        (dir, catalogue)
    }
    /// The seed without one Ninja: a catalogue change (the next revision).
    fn changed() -> ValidatedCatalogue {
        let seed = reference_catalogue().unwrap();
        let documents: Vec<String> = seed
            .documents()
            .iter()
            .filter(|d| !d.contains("\"ninja:kamado_nezuko\""))
            .cloned()
            .collect();
        let mut assets = seed.snapshot().assets.clone();
        assets
            .entity_assets
            .retain(|a| a.entity_id.0 != "ninja:kamado_nezuko");
        let used: Vec<_> = assets
            .entity_assets
            .iter()
            .map(|a| a.asset_id.clone())
            .collect();
        assets.assets.retain(|a| used.contains(&a.id));
        ValidatedCatalogue::new(
            seed.info().clone(),
            documents,
            seed.stats_json().into(),
            assets,
        )
        .unwrap()
    }
    fn request(kind: EntityKind) -> DiscoveryRequest {
        serde_json::from_value(serde_json::json!({
            "profiles": ["TANKING"], "min_band": "MINOR", "kind": kind
        }))
        .unwrap()
    }

    #[test]
    fn the_index_is_cached_per_catalogue_identity_and_rebuilt_when_it_changes() {
        let (_dir, catalogue) = state();
        let snapshots = SharedSnapshot::new();
        let strategic = StrategicState::new();
        let first = snapshots.get_active(&catalogue).unwrap();
        let a = strategic.index_for(first.clone());
        // Any interaction with the same catalogue reuses the same index.
        for kind in [
            EntityKind::Ninja,
            EntityKind::Equipment,
            EntityKind::Accessory,
        ] {
            discover_in(
                &strategic,
                snapshots.get_active(&catalogue).unwrap(),
                &request(kind),
                &CurrentStages::default(),
            )
            .unwrap();
        }
        let b = strategic.index_for(snapshots.get_active(&catalogue).unwrap());
        assert!(Arc::ptr_eq(&a, &b));
        // A runtime catalogue write moves the revision: the next read rebuilds the index.
        let before = strategic.cached_identity().unwrap();
        snapshots
            .write(
                &catalogue,
                |repository| {
                    import_catalogue(repository, &changed()).map_err(ApiError::from_read)?;
                    Ok(())
                },
                |_| {},
            )
            .unwrap();
        let after = snapshots.get_active(&catalogue).unwrap();
        assert_ne!(after.identity(), first.identity());
        let c = strategic.index_for(after.clone());
        assert!(!Arc::ptr_eq(&a, &c));
        assert_eq!(*c.identity(), after.identity());
        assert_ne!(strategic.cached_identity().unwrap(), before);
        // The new index no longer knows the removed Ninja.
        assert!(
            a.engine()
                .entities()
                .iter()
                .any(|e| e.entity.id.0 == "ninja:kamado_nezuko")
        );
        assert!(
            c.engine()
                .entities()
                .iter()
                .all(|e| e.entity.id.0 != "ninja:kamado_nezuko")
        );
    }

    #[test]
    fn queries_and_explanations_cross_the_command_boundary() {
        let (_dir, catalogue) = state();
        let snapshots = SharedSnapshot::new();
        let strategic = StrategicState::new();
        let snapshot = snapshots.get_active(&catalogue).unwrap();
        let response = discover_in(
            &strategic,
            snapshot.clone(),
            &request(EntityKind::Ninja),
            &CurrentStages::default(),
        )
        .unwrap();
        assert_eq!(response.catalogue, snapshot.identity().to_string());
        assert!(
            response
                .results
                .iter()
                .all(|c| c.entity.kind == EntityKind::Ninja)
        );
        let json = serde_json::to_value(&response).unwrap();
        assert_eq!(json["kind"], "NINJA");
        assert_eq!(json["stage"], "MAX");
        if let Some(card) = response.results.first() {
            let e = strategic
                .index_for(snapshot)
                .explain(&ExplainRequest {
                    id: card.entity.id.clone(),
                    stage: Some(card.stage.clone()),
                    tier: Tier::Base,
                    lens: None,
                    reference_stage: None,
                })
                .unwrap();
            assert_eq!(e.profiles.len(), 4);
            assert_eq!(e.profiles[0].profile, StrategicProfile::Tanking);
        }
        // An empty profile list is a renderable error, never a list of everything.
        let empty: DiscoveryRequest =
            serde_json::from_value(serde_json::json!({"profiles": [], "kind": "NINJA"})).unwrap();
        let error = discover_in(
            &strategic,
            snapshots.get_active(&catalogue).unwrap(),
            &empty,
            &CurrentStages::default(),
        )
        .unwrap_err();
        assert!(!error.message.is_empty());
    }
}
