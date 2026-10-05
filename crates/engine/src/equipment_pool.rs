//! Candidate pools for the Equipment generator (M8). The generator never asks where its pool comes
//! from: it receives `EquipmentSelection`s. This module is one way of producing them (everything the
//! current definitions can reproduce). A future inventory would be another producer; nothing in the
//! solver would change.
use super::equipment_build::{available_stages, check_equipment_selection};
use super::*;

/// Explicit eligibility, independent of catalogue/inventory provenance. Stages are candidates,
/// not an assumed upgrade range. Duplicate selections are normalized by consumers.
#[derive(Debug, Clone, Default, Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquipmentPool {
    pub candidates: Vec<EquipmentSelection>,
}

/// The stages currently registered for a set, in progression order.
pub fn registered_stages(definition: &EquipmentSetDefinition) -> Result<Vec<Stage>> {
    available_stages(definition)
}

/// Every piece of ONE set at ONE stage that `check_equipment_selection` accepts: the unit every
/// pool is made of. A producer that restricts a pool to some sets and stages (the whole catalogue
/// is just every set at every registered stage) builds it from these.
pub fn set_stage_pool(
    definition: &EquipmentSetDefinition,
    stage: &Stage,
    definitions: &[&EquipmentSetDefinition],
) -> Vec<EquipmentSelection> {
    definition
        .pieces
        .iter()
        .map(|piece| (piece.slot, piece))
        .filter_map(|(slot, piece)| {
            let selection = EquipmentSelection {
                set_id: definition.id.clone(),
                piece_id: piece.id.clone(),
                stage: stage.clone(),
            };
            check_equipment_selection(slot, &selection, definitions)
                .is_ok()
                .then_some(selection)
        })
        .collect()
}

/// Every piece of every set at every registered stage that `check_equipment_selection` accepts.
/// Validity is never re-derived here: a combination the shared check refuses (an unrecorded
/// stage, a piece without stats at that stage) is simply not a candidate.
pub fn catalogue_pool(definitions: &[&EquipmentSetDefinition]) -> Result<Vec<EquipmentSelection>> {
    let mut pool = vec![];
    for d in definitions {
        for stage in available_stages(d)? {
            pool.extend(set_stage_pool(d, &stage, definitions));
        }
    }
    Ok(pool)
}
