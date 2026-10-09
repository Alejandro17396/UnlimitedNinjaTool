//! Strategic Signals Engine (Strategic Profiles v1; docs/42, ADR-044).
//!
//! Derives four strategic profiles — Tanking, Damage, Control (CC Support / Enablement only) and
//! Anti-Control — for Ninjas, Equipment and Accessories from the structured catalogue alone. No
//! membership is stored: profiles are recomputed from `SignalAtom`s whenever the catalogue changes,
//! against catalogue-relative populations.
//!
//! Layers:
//! * [`extract`]: entity + stage -> `SignalAtom`s (reusing `resolve_ninja`, `static_blocker`,
//!   `target_candidates` and the builders' bonus selection) and not-evaluated text.
//! * [`classify`]: vocabulary -> family / axis / role / direction / channels.
//! * [`normalize`]: population statistics -> band (mid-rank ECDF, shrinkage, ratio guard,
//!   templates, rare capabilities).
//! * [`profile`]: contributions -> axes -> profiles (peak-dominated, breadth lifts at most one
//!   band), counters with coverage, channels, hybrids; everything kept for "Why?".
//! * [`carrier`]: what the unit itself receives from its own simultaneous signals, totalled per
//!   stat after normalization (the Carrier lens as effective values; populations untouched).
//! * [`query`]: multi-profile AND queries.
//! * [`impact`]: parallel, unbanded mechanical impact on a concrete recipient/context; no change
//!   to the profiles above (Phase A, docs/44).
//!
//! Nothing here simulates combat or applies open mechanical questions (docs/42 §Limits).
pub mod carrier;
pub mod classify;
pub mod control;
pub mod extract;
pub mod impact;
pub mod model;
pub mod normalize;
pub mod profile;
pub mod query;
pub use carrier::*;
pub use classify::*;
pub use control::*;
pub use extract::*;
pub use impact::*;
pub use model::*;
pub use normalize::*;
pub use profile::*;
pub use query::*;
