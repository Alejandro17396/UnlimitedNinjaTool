//! Presentation of Sort Results: what an order may name (the stats of the criteria on offer and
//! the Highest/Lowest of the catalogue's display groups), the labels of an order's keys and the
//! values a loadout reads for them. The order itself, and every value it compares, is decided by
//! `engine::sort_order`; nothing here orders anything.
use crate::{
    equipment_build::stat_name,
    semantic_filter::{SemanticKindDto, SemanticStatDto, amount},
};
use domain::*;
use engine::sort_order::{AggregateFunction, MAX_SORT_KEYS, SortKey, SortTarget, SortValue};
use serde::Serialize;

/// A display group of the catalogue (`Defense`) an order can aggregate: its Highest or Lowest
/// member. Only groups whose members all have values on offer, with the types they share.
#[derive(Debug, Clone, Serialize)]
pub struct SortGroupDto {
    pub group_id: String,
    pub label: String,
    pub stat_ids: Vec<String>,
    /// The contribution types every member has.
    pub kinds: Vec<SemanticKindDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SortOptionsDto {
    /// Most keys one order may have.
    pub max_keys: usize,
    pub groups: Vec<SortGroupDto>,
}
/// What an order may name when the criteria on offer are `rows`.
pub fn sort_options(rows: &[SemanticStatDto], stats: &StatCatalogue) -> SortOptionsDto {
    let groups = stats
        .display_groups
        .iter()
        .filter_map(|group| {
            let members: Vec<&SemanticStatDto> = group
                .stat_ids
                .iter()
                .map(|id| rows.iter().find(|r| r.stat_id == id.0))
                .collect::<Option<_>>()?;
            let first = members.first()?;
            let kinds: Vec<SemanticKindDto> = first
                .kinds
                .iter()
                .filter(|k| {
                    members
                        .iter()
                        .all(|m| m.kinds.iter().any(|other| other.id == k.id))
                })
                .cloned()
                .collect();
            (!kinds.is_empty()).then(|| SortGroupDto {
                group_id: group.id.clone(),
                label: group.display_name.clone(),
                stat_ids: group.stat_ids.iter().map(|s| s.0.clone()).collect(),
                kinds,
            })
        })
        .collect();
    SortOptionsDto {
        max_keys: MAX_SORT_KEYS,
        groups,
    }
}
/// `Physical Defense`, `Defense Lowest`: what a key reads, for the screen.
pub fn sort_labels(keys: &[SortKey], stats: &StatCatalogue) -> Vec<String> {
    keys.iter()
        .map(|key| match &key.target {
            SortTarget::Stat { stat_id, .. } => {
                stat_name(&StatId(canonical_stat_id(&stat_id.0).to_string()), stats)
            }
            SortTarget::Aggregate {
                group_id, function, ..
            } => format!(
                "{} {}",
                stats
                    .display_groups
                    .iter()
                    .find(|g| g.id == *group_id)
                    .map_or(group_id.clone(), |g| g.display_name.clone()),
                match function {
                    AggregateFunction::Highest => "Highest",
                    AggregateFunction::Lowest => "Lowest",
                }
            ),
        })
        .collect()
}
/// The value one key read from one loadout.
#[derive(Debug, Clone, Serialize)]
pub struct SortValueDto {
    pub label: String,
    /// `None`: nothing contributes to it.
    pub text: Option<String>,
}
pub fn sort_value_dtos(values: &[SortValue], labels: &[String]) -> Vec<SortValueDto> {
    values
        .iter()
        .zip(labels)
        .map(|(v, label)| SortValueDto {
            label: label.clone(),
            text: v.value.map(|x| amount(v.kind.as_ref(), x, true)),
        })
        .collect()
}
/// Whether the order asked for is the one the listing has. A sort that needs more work than the
/// ranking's cap allows is never applied partially: the results keep the default order (the order
/// must not change which loadouts are listed) and `reason` says so.
#[derive(Debug, Clone, Serialize)]
pub struct OrderDto {
    /// The request carried at least one sort key.
    pub requested: bool,
    /// The listing is ordered by the requested keys (true too when none was requested).
    pub applied: bool,
    pub reason: Option<String>,
}
impl OrderDto {
    pub fn default_order() -> Self {
        Self {
            requested: false,
            applied: true,
            reason: None,
        }
    }
    pub fn applied() -> Self {
        Self {
            requested: true,
            applied: true,
            reason: None,
        }
    }
    pub fn not_applied(reason: &str) -> Self {
        Self {
            requested: true,
            applied: false,
            reason: Some(reason.to_string()),
        }
    }
}
pub const ORDER_TOO_LARGE: &str = "This order needs more work than a search may do over these candidates, so the results keep the default order. Try fewer or simpler values (percentages cost far less than flat piece stats).";
