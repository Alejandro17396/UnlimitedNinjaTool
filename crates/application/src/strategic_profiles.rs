//! Strategic Profiles (Strategic Signals Engine v1; docs/42, ADR-044): read-only use cases over a
//! catalogue snapshot, ready for Guided Discovery. Extraction, normalization and aggregation live
//! in `engine::strategic`; this module only chooses what the index is built from (the active
//! catalogue: archived definitions are not discovered) and at which stage. Nothing is stored: the
//! index is rebuilt from the snapshot, so new content changes populations and bands by itself.
use crate::{AppResult, catalogue::CatalogueSnapshot};
use domain::*;
use engine::strategic::*;

pub use engine::strategic::{
    DiscoveryStage, EntityProfile, ProfileQuery, ProfileRequest, QueryMatch, StrategicConfig,
    StrategicIndex,
};

/// The active (non-archived) catalogue as the engine reads it.
fn active(snapshot: &CatalogueSnapshot) -> StrategicCatalogue<'_> {
    let mut catalogue = StrategicCatalogue {
        ninjas: vec![],
        equipment: vec![],
        accessories: vec![],
        stats: &snapshot.stats,
    };
    for content in &snapshot.contents {
        match content {
            Content::NinjaDefinition(d) if !snapshot.is_archived(&d.id) => catalogue.ninjas.push(d),
            Content::EquipmentSetDefinition(d) if !snapshot.is_archived(&d.id) => {
                catalogue.equipment.push(d)
            }
            Content::AccessorySetDefinition(d) if !snapshot.is_archived(&d.id) => {
                catalogue.accessories.push(d)
            }
            _ => {}
        }
    }
    catalogue
}

/// The discovery index: every active entity at `stage` (Guided Discovery uses `Max`).
pub fn strategic_index(
    snapshot: &CatalogueSnapshot,
    stage: DiscoveryStage,
    config: StrategicConfig,
) -> StrategicIndex {
    StrategicIndex::build(&active(snapshot), stage, config)
}

/// The profile of one entity at its maximum stage, with everything needed to explain it.
pub fn strategic_profile(
    snapshot: &CatalogueSnapshot,
    id: &ContentId,
    request: &ProfileRequest,
) -> AppResult<EntityProfile> {
    let index = strategic_index(snapshot, DiscoveryStage::Max, StrategicConfig::default());
    Ok(index.profile(id, request)?)
}

/// The profile of one entity at a stage of the caller's choice (a future `Base | Current | Max`
/// switch), compared with the discovery populations (every entity at its maximum stage).
pub fn strategic_profile_at(
    snapshot: &CatalogueSnapshot,
    id: &ContentId,
    stage: &Stage,
    request: &ProfileRequest,
) -> AppResult<EntityProfile> {
    let index = strategic_index(snapshot, DiscoveryStage::Max, StrategicConfig::default());
    let content = snapshot
        .contents
        .iter()
        .find(|c| match c {
            Content::NinjaDefinition(d) => &d.id == id,
            Content::EquipmentSetDefinition(d) => &d.id == id,
            Content::AccessorySetDefinition(d) => &d.id == id,
        })
        .ok_or_else(|| format!("Unknown catalogue entry {id}"))?;
    let signals = match content {
        Content::NinjaDefinition(d) => ninja_signals(d, stage, &snapshot.stats)?,
        Content::EquipmentSetDefinition(d) => equipment_signals(d, stage, &snapshot.stats)?,
        Content::AccessorySetDefinition(d) => accessory_signals(d, stage, &snapshot.stats)?,
    };
    Ok(index.evaluate(&signals, request))
}

/// Entities whose selected profiles all reach the query's minimum band, best first.
pub fn strategic_query(
    snapshot: &CatalogueSnapshot,
    query: &ProfileQuery,
) -> AppResult<Vec<QueryMatch>> {
    let index = strategic_index(snapshot, DiscoveryStage::Max, StrategicConfig::default());
    Ok(index.query(query)?)
}
