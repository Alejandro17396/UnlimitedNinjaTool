use crate::{
    accessory_generator::{ContributionSource, Relevance},
    accessory_pool::AccessoryPool,
    equipment_pool::EquipmentPool,
    semantic_filter::{Criterion, MatchMode},
};
use ::domain::*;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NinjaPool {
    pub ninja_ids: Vec<ContentId>,
    pub awakenings: Vec<Stage>,
    pub natures: Vec<Nature>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccessorySearchScope {
    ActivePairs,
    AllComplete,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NinjaGeneratorQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponent: Option<OpponentScope>,
    pub ninjas: NinjaPool,
    pub equipment: EquipmentPool,
    pub accessories: AccessoryPool,
    pub compositions: Vec<Vec<usize>>,
    pub accessory_scope: AccessorySearchScope,
    pub accessory_source: ContributionSource,
    pub accessory_relevance: Relevance,
    pub match_mode: MatchMode,
    pub criteria: Vec<Criterion>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectionValue {
    /// Exact decimal units at scale 10^6; absence is distinct from present zero.
    #[serde(serialize_with = "units", deserialize_with = "read_units")]
    pub units: i64,
    pub present: bool,
}
fn units<S: serde::Serializer>(n: &i64, s: S) -> std::result::Result<S::Ok, S::Error> {
    s.serialize_str(&n.to_string())
}
fn read_units<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<i64, D::Error> {
    String::deserialize(d)?
        .parse()
        .map_err(serde::de::Error::custom)
}
pub type ContributionVector = Vec<ProjectionValue>;
pub(crate) fn zero(width: usize) -> ContributionVector {
    vec![
        ProjectionValue {
            units: 0,
            present: false
        };
        width
    ]
}
pub(crate) fn add(
    a: &ContributionVector,
    b: &ContributionVector,
) -> super::Result<ContributionVector> {
    a.iter()
        .zip(b)
        .map(|(a, b)| {
            Ok(ProjectionValue {
                units: a.units.checked_add(b.units).ok_or_else(|| {
                    super::error("UNSUPPORTED_PRECISION", "Projected sum overflow")
                })?,
                present: a.present || b.present,
            })
        })
        .collect()
}
