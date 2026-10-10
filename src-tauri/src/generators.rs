//! Equipment and Accessory Generators over IPC (M8, M9, M9.2): read-only, nothing is stored. The
//! candidate pool is the whole catalogue. A search is a temporary session kept in Rust: Generate
//! ranks the Structural Combinations once and answers with page 1; every other page is expanded from
//! that ranking. Heavy work never holds the catalogue's lock (`DesktopState`): one snapshot of the
//! catalogue is read once and shared until the catalogue changes (`write_catalogue`, which also
//! invalidates every session), and the rankings run behind their own gate, one at a time, so that
//! Builders, details and images keep answering and two rankings never add their memory peaks.
use crate::{ApiError, DesktopState, UserDataState, snapshot::SharedSnapshot};
use application::{
    AppResult, accessory_generator as accessory,
    candidate_source::{CandidateSource, describe_frozen},
    catalogue::CatalogueSnapshot,
    equipment_generator as equipment,
    search_session::ComputeGate,
    user_data::{CollectionRepository, InMemoryUserData},
};
use domain::CollectionDomain;
use std::sync::Arc;

/// The Generators' shared state: the catalogue snapshot and at most one search session each.
#[derive(Clone)]
pub struct GeneratorState(Arc<Inner>);
struct Inner {
    gate: Arc<ComputeGate>,
    snapshot: SharedSnapshot,
    equipment: equipment::EquipmentSearches,
    accessory: accessory::AccessorySearches,
    ninja: application::ninja_generator::NinjaSearches,
}
impl GeneratorState {
    pub fn new(snapshot: SharedSnapshot) -> Self {
        // Share the compute gate across all Generator searches and Ninja lazy recovery.
        let gate = Arc::new(ComputeGate::default());
        Self(Arc::new(Inner {
            gate: gate.clone(),
            snapshot,
            equipment: equipment::EquipmentSearches::new("equipment", gate.clone()),
            accessory: accessory::AccessorySearches::new("accessory", gate.clone()),
            ninja: application::ninja_generator::NinjaSearches::new("ninja", gate),
        }))
    }
    /// The catalogue as the Generators read it: the shared snapshot without archived definitions
    /// (archived content is never a candidate; a Collection member that names one is reported).
    pub(crate) fn snapshot(
        &self,
        catalogue: &DesktopState,
    ) -> Result<Arc<CatalogueSnapshot>, ApiError> {
        self.0.snapshot.get_active(catalogue)
    }
    /// The catalogue is now at `revision`: every Generator drops its session, abandons the
    /// rankings still running and never serves a session of an older revision again.
    pub(crate) fn invalidate(&self, revision: u64) {
        self.0.equipment.invalidate(revision);
        self.0.accessory.invalidate(revision);
        self.0.ninja.invalidate(revision);
    }
    /// The one runtime write of the catalogue (the Game Data Manager's Apply, Archive, Delete and
    /// Restore): the write, the shared snapshot and every search session are changed in one step,
    /// under the snapshot's lock, so no feature works with a snapshot or a session of the previous
    /// revision afterwards.
    pub(crate) fn write_catalogue<T>(
        &self,
        catalogue: &DesktopState,
        work: impl FnOnce(&mut persistence::SqliteCatalogue) -> Result<T, ApiError>,
    ) -> Result<T, ApiError> {
        self.0
            .snapshot
            .write(catalogue, work, |revision| self.invalidate(revision))
    }
}

/// Runs `work` with the user's Collections only when `needed` (some source names one). `All` never
/// touches user data, so a user-data failure cannot stop a search from the whole catalogue. The
/// user-data connection is held only while `work` resolves sources, never while a search runs.
pub(crate) fn with_collections_if<T>(
    user: &UserDataState,
    needed: bool,
    work: impl FnOnce(&dyn CollectionRepository) -> AppResult<T>,
) -> Result<T, ApiError> {
    if !needed {
        return work(&InMemoryUserData::default()).map_err(ApiError::from_generator);
    }
    user.with(|u| work(&*u).map_err(ApiError::from_generator))
}
pub(crate) fn with_collections<T>(
    user: &UserDataState,
    source: &CandidateSource,
    work: impl FnOnce(&dyn CollectionRepository) -> AppResult<T>,
) -> Result<T, ApiError> {
    with_collections_if(user, !matches!(source, CandidateSource::All), work)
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
/// Starts a Ninja search from Candidate Sources. The Collections are read once, here, to build the
/// explicit pools; the search then freezes them and depends on no Collection.
#[tauri::command]
pub async fn start_ninja_search(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    user: tauri::State<'_, UserDataState>,
    request: application::ninja_generator::SourcedStartRequest,
) -> Result<application::ninja_generator::SearchDto, ApiError> {
    let (c, g, u) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        user.inner().clone(),
    );
    heavy(move || {
        let snapshot = g.snapshot(&c)?;
        let q = &request.query;
        let needs_collections = [
            &q.ninjas.source,
            &q.equipment_candidates,
            &q.accessory_candidates,
        ]
        .iter()
        .any(|s| !matches!(s, CandidateSource::All));
        let resolved = with_collections_if(&u, needs_collections, |repository| {
            application::ninja_generator::resolve_query(&snapshot, repository, q)
        })?;
        application::ninja_generator::start_progressive(
            &g.0.ninja,
            snapshot,
            resolved,
            request.sort.clone(),
        )
        .map_err(ApiError::from_generator)
    })
    .await
}
/// Apply order: the results of the current Ninja search, in another order. It searches again over
/// the explicit query and the frozen pools the session holds, so no Collection is read again and
/// nothing the form says now is used. It does the work of a Generate, so it takes the same gate.
#[tauri::command]
pub async fn apply_ninja_order(
    generators: tauri::State<'_, GeneratorState>,
    request: application::ninja_generator::ApplyOrderRequest,
) -> Result<application::ninja_generator::SearchDto, ApiError> {
    let g = generators.inner().clone();
    heavy(move || {
        application::ninja_generator::apply_order_progressive(&g.0.ninja, request)
            .map_err(ApiError::from_generator)
    })
    .await
}
/// Continue a frozen search for one bounded batch on the shared compute gate.
#[tauri::command]
pub async fn advance_ninja_search(
    generators: tauri::State<'_, GeneratorState>,
    request: application::ninja_generator::BatchRequest,
) -> Result<application::ninja_generator::SearchDto, ApiError> {
    let g = generators.inner().clone();
    heavy(move || {
        application::ninja_generator::advance(&g.0.ninja, request).map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn cancel_ninja_search(
    generators: tauri::State<'_, GeneratorState>,
    request: application::ninja_generator::CancelRequest,
) -> Result<application::ninja_generator::SearchDto, ApiError> {
    let g = generators.inner().clone();
    heavy(move || {
        application::ninja_generator::cancel(&g.0.ninja, request).map_err(ApiError::from_generator)
    })
    .await
}
/// The exact maximum of one stat over the universe a Ninja Generator query selects, without its
/// requirements (Ninja Maximum). A Collection named by a source is read once, here; the calculation
/// then runs over explicit pools. It can prepare as much as a Ninja search does, so it takes the
/// same compute gate (never two heavy calculations at once) and never touches a search session.
#[tauri::command]
pub async fn maximize_ninja_stat(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    user: tauri::State<'_, UserDataState>,
    request: application::ninja_maximum::NinjaMaximumRequest,
) -> Result<application::ninja_maximum::NinjaMaximumDto, ApiError> {
    let (c, g, u) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        user.inner().clone(),
    );
    heavy(move || {
        let snapshot = g.snapshot(&c)?;
        let scope = &request.scope;
        let needs_collections = [
            &scope.ninjas.source,
            &scope.equipment_candidates,
            &scope.accessory_candidates,
        ]
        .iter()
        .any(|s| !matches!(s, CandidateSource::All));
        let resolved = with_collections_if(&u, needs_collections, |repository| {
            application::ninja_maximum::resolve_scope(&snapshot, repository, scope)
        })?;
        let _gate = g.0.gate.acquire();
        application::ninja_maximum::maximize(&snapshot, &request.objective, &resolved)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn get_ninja_families(
    generators: tauri::State<'_, GeneratorState>,
    request: application::ninja_generator::PageRequest,
) -> Result<Vec<application::ninja_generator::BuildFamilyDto>, ApiError> {
    let g = generators.inner().clone();
    heavy(move || {
        application::ninja_generator::families_ranked(&g.0.ninja, request)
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

/// Equipment Generator options for a Candidate Source (`All` when absent).
#[tauri::command]
pub async fn get_equipment_generator_options(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    user: tauri::State<'_, UserDataState>,
    source: Option<CandidateSource>,
) -> Result<equipment::GeneratorOptionsDto, ApiError> {
    let (catalogue, generators, user) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        user.inner().clone(),
    );
    let source = source.unwrap_or_default();
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        let pool = with_collections(&user, &source, |repository| {
            equipment::resolve_source(&snapshot, repository, &source)
        })?;
        equipment::generator_options_for(&snapshot, &pool).map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn start_equipment_search(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    user: tauri::State<'_, UserDataState>,
    request: equipment::SearchRequest,
) -> Result<equipment::SearchPageDto, ApiError> {
    let (catalogue, generators, user) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        user.inner().clone(),
    );
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        // The Collection is read here, once; the search then freezes the explicit pool. A request
        // that names a frozen pool (the same results in another order) never reads a Collection.
        let pool = match &request.pool {
            Some(frozen) => describe_frozen(&snapshot, frozen, CollectionDomain::Equipment)
                .map_err(ApiError::from_generator)?,
            None => with_collections(&user, &request.source, |repository| {
                equipment::resolve_source(&snapshot, repository, &request.source)
            })?,
        };
        equipment::start_progressive(&generators.0.equipment, &snapshot, pool, &request)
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
        equipment::progressive_page(&generators.0.equipment, &snapshot, &request)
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

/// Accessory Generator options for a Candidate Source (`All` when absent).
#[tauri::command]
pub async fn get_accessory_generator_options(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    user: tauri::State<'_, UserDataState>,
    source: Option<CandidateSource>,
) -> Result<accessory::GeneratorOptionsDto, ApiError> {
    let (catalogue, generators, user) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        user.inner().clone(),
    );
    let source = source.unwrap_or_default();
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        let pool = with_collections(&user, &source, |repository| {
            accessory::resolve_source(&snapshot, repository, &source)
        })?;
        accessory::generator_options_for(&snapshot, &pool).map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn start_accessory_search(
    catalogue: tauri::State<'_, DesktopState>,
    generators: tauri::State<'_, GeneratorState>,
    user: tauri::State<'_, UserDataState>,
    request: accessory::SearchRequest,
) -> Result<accessory::SearchPageDto, ApiError> {
    let (catalogue, generators, user) = (
        catalogue.inner().clone(),
        generators.inner().clone(),
        user.inner().clone(),
    );
    heavy(move || {
        let snapshot = generators.snapshot(&catalogue)?;
        let pool = match &request.pool {
            Some(frozen) => describe_frozen(&snapshot, frozen, CollectionDomain::Accessory)
                .map_err(ApiError::from_generator)?,
            None => with_collections(&user, &request.source, |repository| {
                accessory::resolve_source(&snapshot, repository, &request.source)
            })?,
        };
        accessory::start_progressive(&generators.0.accessory, &snapshot, pool, &request)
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
        accessory::progressive_page(&generators.0.accessory, &snapshot, &request)
            .map_err(ApiError::from_generator)
    })
    .await
}
#[tauri::command]
pub async fn advance_equipment_search(
    generators: tauri::State<'_, GeneratorState>,
    request: equipment::BatchRequest,
) -> Result<equipment::SearchPageDto, ApiError> {
    let g = generators.inner().clone();
    heavy(move || equipment::advance(&g.0.equipment, request).map_err(ApiError::from_generator))
        .await
}
#[tauri::command]
pub async fn cancel_equipment_search(
    generators: tauri::State<'_, GeneratorState>,
    request: equipment::CancelRequest,
) -> Result<equipment::SearchPageDto, ApiError> {
    let g = generators.inner().clone();
    heavy(move || equipment::cancel(&g.0.equipment, request).map_err(ApiError::from_generator))
        .await
}
#[tauri::command]
pub async fn advance_accessory_search(
    generators: tauri::State<'_, GeneratorState>,
    request: accessory::BatchRequest,
) -> Result<accessory::SearchPageDto, ApiError> {
    let g = generators.inner().clone();
    heavy(move || accessory::advance(&g.0.accessory, request).map_err(ApiError::from_generator))
        .await
}
#[tauri::command]
pub async fn cancel_accessory_search(
    generators: tauri::State<'_, GeneratorState>,
    request: accessory::CancelRequest,
) -> Result<accessory::SearchPageDto, ApiError> {
    let g = generators.inner().clone();
    heavy(move || accessory::cancel(&g.0.accessory, request).map_err(ApiError::from_generator))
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

#[cfg(test)]
#[path = "generators_tests.rs"]
mod tests;
