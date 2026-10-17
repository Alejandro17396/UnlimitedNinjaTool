//! Phase A: nominal impact of one Ninja's kit on one recipient and one opponent context.
//!
//! This API reuses SignalAtoms and the engine's selectors/defensive equivalences. It never
//! normalizes, emits bands, changes the legacy scorer, chooses opponents, or searches formations.
//! Best-compatible Nature returns separate coherent contexts; metric maxima cannot be added.
//! The review milestone adds an optional exact general-opponent envelope over fixed player
//! contexts. It remains unbanded; application discovery builds its own homogeneous populations.
mod envelope;
mod model;
mod project;
pub use envelope::*;
pub use model::*;
pub use project::NinjaImpactProjector;

mod nominal;
pub use nominal::*;
