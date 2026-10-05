//! The catalogue as the read-only features share it: read once, immutable afterwards.
//!
//! The catalogue is only replaced when the application starts, before any command runs, so one
//! snapshot is read under the catalogue lock for as long as that read takes and then shared by
//! every feature that only reads it (the Generators, Single-Stat Maximum, Formation). A feature
//! that holds this does not queue behind the catalogue lock, and one evaluation sees one coherent
//! catalogue. It deliberately knows nothing about any feature, and holds no compute gate.
use crate::{ApiError, DesktopState};
use application::catalogue::{CatalogueRepository, CatalogueSnapshot};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct SharedSnapshot(Arc<Mutex<Option<Arc<CatalogueSnapshot>>>>);
impl SharedSnapshot {
    pub fn new() -> Self {
        Self::default()
    }
    pub(crate) fn get(&self, catalogue: &DesktopState) -> Result<Arc<CatalogueSnapshot>, ApiError> {
        let mut cached = self
            .0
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
