//! The catalogue as the features share it: read once, shared until the catalogue changes.
//!
//! One snapshot is read under the catalogue lock for as long as that read takes and then shared by
//! every feature that only reads it (the Generators, Single-Stat Maximum, Formation). A feature
//! that holds this does not queue behind the catalogue lock, and one evaluation sees one coherent
//! catalogue. It deliberately knows nothing about any feature, and holds no compute gate.
//!
//! The catalogue is still only replaced when the application starts; no command writes it yet.
//! For the writes to come, `write` is the one way to change it at runtime: it holds the snapshot's
//! lock across the write, so no feature can read a snapshot while the catalogue is being written
//! or keep reading the previous one afterwards, and it drops the snapshot so the next read takes
//! the catalogue as it is now stored. Each snapshot carries the revision it was read at, so two
//! consumers can always tell whether they hold the same catalogue (`CatalogueSnapshot::identity`).
use crate::{ApiError, DesktopState};
use application::catalogue::{CatalogueRepository, CatalogueSnapshot};
use persistence::SqliteCatalogue;
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone, Default)]
pub struct SharedSnapshot(Arc<Mutex<Option<Arc<CatalogueSnapshot>>>>);
impl SharedSnapshot {
    pub fn new() -> Self {
        Self::default()
    }
    fn cached(&self) -> MutexGuard<'_, Option<Arc<CatalogueSnapshot>>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
    pub(crate) fn get(&self, catalogue: &DesktopState) -> Result<Arc<CatalogueSnapshot>, ApiError> {
        let mut cached = self.cached();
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
    /// Drops the shared snapshot: the next `get` reads the catalogue as it is stored now. Readers
    /// that already hold a snapshot keep their own, coherent one (it carries its revision).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn invalidate(&self) {
        *self.cached() = None;
    }
    /// Changes the runtime catalogue: runs `work` with the catalogue connection while holding the
    /// snapshot's lock (the same lock order as `get`: snapshot first, catalogue second), drops the
    /// snapshot whatever the outcome (a failed write rolled back, so the next read sees the same
    /// catalogue), and then lets `after` invalidate what depends on the catalogue, still under
    /// the lock, with the revision now stored. Returns what `work` returned.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn write<T>(
        &self,
        catalogue: &DesktopState,
        work: impl FnOnce(&mut SqliteCatalogue) -> Result<T, ApiError>,
        after: impl FnOnce(u64),
    ) -> Result<T, ApiError> {
        let mut cached = self.cached();
        let (result, revision) = catalogue.with_mut(|repository| {
            let result = work(repository);
            let revision = repository
                .catalogue_revision()
                .map_err(ApiError::from_read)?;
            Ok((result, revision))
        })?;
        *cached = None;
        after(revision);
        result
    }
}
