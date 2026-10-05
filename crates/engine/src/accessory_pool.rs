//! Candidate pools for the Accessory generator (M9). The generator never asks where its pool comes
//! from: it receives `AccessorySelection`s. This module is one way of producing them (everything the
//! current definitions can reproduce); a future inventory or custom selection would be another
//! producer and the solver would not change.
use super::accessory_build::{accessory_progression, check_accessory_selection};
use super::*;

/// Explicit eligibility, independent of catalogue/inventory provenance.
#[derive(Debug, Clone, Default, Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessoryPool {
    pub candidates: Vec<AccessorySelection>,
}

/// The stages currently registered for a set. A stage label (`UNSPECIFIED` included) is a real
/// stage of the set, never reinterpreted.
pub fn registered_stages(definition: &AccessorySetDefinition) -> Result<Vec<Stage>> {
    Ok(accessory_progression(definition)?.stages)
}

/// Every piece of ONE set at ONE stage that `check_accessory_selection` accepts: the unit every
/// pool is made of (see `equipment_pool::set_stage_pool`).
pub fn set_stage_pool(
    definition: &AccessorySetDefinition,
    stage: &Stage,
    definitions: &[&AccessorySetDefinition],
) -> Vec<AccessorySelection> {
    definition
        .pieces
        .iter()
        .filter_map(|piece| {
            let selection = AccessorySelection {
                set_id: definition.id.clone(),
                piece_id: piece.id.clone(),
                stage: stage.clone(),
            };
            check_accessory_selection(piece.slot, &selection, definitions)
                .is_ok()
                .then_some(selection)
        })
        .collect()
}

/// Every piece of every set at every registered stage that `check_accessory_selection` accepts.
/// Validity is never re-derived here: a combination the shared check refuses (an unrecorded stage,
/// a piece without stats at that stage) is simply not a candidate.
pub fn catalogue_pool(definitions: &[&AccessorySetDefinition]) -> Result<Vec<AccessorySelection>> {
    let mut pool = vec![];
    for d in definitions {
        for stage in accessory_progression(d)?.stages {
            pool.extend(set_stage_pool(d, &stage, definitions));
        }
    }
    Ok(pool)
}
