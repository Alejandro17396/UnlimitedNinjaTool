//! The catalogue as the features share it: read once, shared until the catalogue changes.
//!
//! One snapshot is read under the catalogue lock for as long as that read takes and then shared by
//! every feature that only reads it (the Generators, Single-Stat Maximum, Formation). A feature
//! that holds this does not queue behind the catalogue lock, and one evaluation sees one coherent
//! catalogue. It deliberately knows nothing about any feature, and holds no compute gate.
//!
//! The Game Data Manager writes it at runtime (Apply, Archive, Delete, Restore), and `write` is the
//! one way to do so: it holds the snapshot's lock across the write, so no feature can read a
//! snapshot while the catalogue is being written or keep reading the previous one afterwards, and
//! it drops the snapshot so the next read takes the catalogue as it is now stored. Each snapshot
//! carries the revision it was read at, so two consumers can always tell whether they hold the
//! same catalogue (`CatalogueSnapshot::identity`).
//!
//! Two views are shared: `get` is the whole catalogue (resolution by ID: Formations, saved data),
//! `get_active` leaves archived definitions out (listings, filters, candidate pools, Generators).
use crate::{ApiError, DesktopState};
use application::catalogue::{CatalogueRepository, CatalogueSnapshot};
use persistence::SqliteCatalogue;
use std::sync::{Arc, Mutex, MutexGuard};

type Views = (Arc<CatalogueSnapshot>, Arc<CatalogueSnapshot>);
#[derive(Clone, Default)]
pub struct SharedSnapshot(Arc<Mutex<Option<Views>>>);
impl SharedSnapshot {
    pub fn new() -> Self {
        Self::default()
    }
    fn cached(&self) -> MutexGuard<'_, Option<Views>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
    fn views(&self, catalogue: &DesktopState) -> Result<Views, ApiError> {
        let mut cached = self.cached();
        if let Some(views) = cached.as_ref() {
            return Ok(views.clone());
        }
        let snapshot = catalogue.with(|repository| {
            repository
                .snapshot()
                .map_err(ApiError::from_read)?
                .ok_or_else(|| ApiError::unavailable("Catalogue has not been imported"))
        })?;
        let views = (Arc::new(snapshot.active()), Arc::new(snapshot));
        *cached = Some(views.clone());
        Ok(views)
    }
    /// The whole catalogue, archived definitions included (resolution by ID).
    pub(crate) fn get(&self, catalogue: &DesktopState) -> Result<Arc<CatalogueSnapshot>, ApiError> {
        Ok(self.views(catalogue)?.1)
    }
    /// The catalogue without its archived definitions (listings and candidate pools).
    pub(crate) fn get_active(
        &self,
        catalogue: &DesktopState,
    ) -> Result<Arc<CatalogueSnapshot>, ApiError> {
        Ok(self.views(catalogue)?.0)
    }
    /// Drops the shared snapshot: the next `get` reads the catalogue as it is stored now. Readers
    /// that already hold a snapshot keep their own, coherent one (it carries its revision).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn invalidate(&self) {
        *self.cached() = None;
    }
    /// Changes the runtime catalogue: runs `work` with the catalogue connection while holding the
    /// snapshot's lock (the same lock order as `get`: snapshot first, catalogue second). When the
    /// stored revision changed, it drops the snapshot and lets `after` invalidate what depends on
    /// the catalogue, still under the lock, with the revision now stored. A write that was refused
    /// or rolled back leaves the revision as it was, and then nothing is invalidated: the shared
    /// snapshot and every session stay valid. Returns what `work` returned.
    pub(crate) fn write<T>(
        &self,
        catalogue: &DesktopState,
        work: impl FnOnce(&mut SqliteCatalogue) -> Result<T, ApiError>,
        after: impl FnOnce(u64),
    ) -> Result<T, ApiError> {
        let mut cached = self.cached();
        let (result, before, revision) = catalogue.with_mut(|repository| {
            let before = repository
                .catalogue_revision()
                .map_err(ApiError::from_read)?;
            let result = work(repository);
            let revision = repository
                .catalogue_revision()
                .map_err(ApiError::from_read)?;
            Ok((result, before, revision))
        })?;
        if revision != before {
            *cached = None;
            after(revision);
        }
        result
    }
}
