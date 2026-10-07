//! Phase A: nominal impact of one Ninja's kit on one recipient and one opponent context.
//!
//! This API reuses SignalAtoms and the engine's selectors/defensive equivalences. It never
//! normalizes, emits bands, changes the legacy scorer, chooses opponents, or searches formations.
//! Best-compatible Nature returns separate coherent contexts; metric maxima cannot be added.
mod model;
mod project;
pub use model::*;
pub use project::NinjaImpactProjector;
