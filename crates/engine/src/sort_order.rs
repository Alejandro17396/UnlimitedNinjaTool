//! Sort keys of the Equipment and Accessory Generators (Sort Results).
//!
//! Generate decides WHICH loadouts are valid; a sort only decides the ORDER in which the valid
//! ones are listed. A sort key is therefore never a filter: it is a value read from a complete
//! loadout, and the listing is ordered by the keys one after another (lexicographically), then by
//! the order the Generator always had (the query vector of its criteria in the order they were
//! defined) and finally by the canonical keys it already used. With no sort key the listing is
//! exactly the one the Generator always produced.
//!
//! What a key reads:
//!
//! * `Stat`: the loadout's total of one stat and contribution type, summed exactly as a criterion
//!   would (`counts_toward`: generic Attack counts toward Physical/Strategy Attack).
//! * `Aggregate`: `Highest` or `Lowest` of the totals of the stats of a display group of the
//!   catalogue (`group:defense` = Physical and Strategy Defense). It is only a value used to order;
//!   it is not a stat of the game and nothing adds the members up. A member nothing contributes to
//!   counts as 0 inside the aggregate; the aggregate is absent only when no member has any
//!   contribution.
//!
//! `DESC` lists the larger value first and `ASC` the smaller one. A loadout the key has no value
//! for (nothing contributes to it) is listed last whichever the direction is, so absence never
//! beats a value.
//!
//! The values a key needs are extra *dimensions* of the solver: they take part in the totals that
//! tell Stage Profiles apart (so a sort can split a profile, never change which loadouts exist or
//! how many there are) and are exempt from the satisfaction test and from the pruning bounds.
use super::equipment_build::BuildContribution;
use super::equipment_generator::{GeneratorError, Resolved};
use super::semantic_filter::{
    Comparator, ContributionKind, Criterion, Kinds, aggregable, counts_toward, resolve_kind,
};
use super::*;
use serde::Deserialize;

/// Sort keys a request may carry (Sort Results are limited apart from the criteria of Generate).
///
/// Measured on the production catalogue (docs/36, `application/tests/sort_measurements.rs`): a key
/// that reads a value fed by set bonuses only (every percentage stat) costs nothing, because the
/// states the ranking tells apart do not change; a key that reads a value the pieces carry (flat
/// stats) multiplies those states, and several of them together can exceed the ranking's work cap.
/// How many keys that takes depends on the data (two flat Defense dimensions already do on a broad
/// Equipment query), not on how many keys there are, so the number of keys is not what protects
/// the search: a sort whose ranking exceeds the cap is never applied partially (the application
/// keeps the default order and says so). Four keys cover every order a person composes in practice
/// and keep the worst admitted request within one extra ranking.
pub const MAX_SORT_KEYS: usize = 4;
/// Extra dimensions the keys of one request may add (after reusing those of the criteria). An
/// aggregate adds one per member of its group (Defense: two).
pub const MAX_SORT_DIMS: usize = 6;
/// Dimensions of a solver: the criteria and the extra ones the sort keys need.
pub const MAX_DIMS: usize = super::equipment_generator::MAX_CRITERIA + MAX_SORT_DIMS;
/// Entries of an order vector: the sort keys, then the criteria.
pub const ORDER_WIDTH: usize = super::equipment_generator::MAX_CRITERIA + MAX_SORT_KEYS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SortDirection {
    Asc,
    Desc,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AggregateFunction {
    Highest,
    Lowest,
}
/// What a sort key reads from a loadout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum SortTarget {
    /// The total of one stat (and contribution type, required only when the stat has several).
    Stat {
        stat_id: StatId,
        #[serde(default)]
        kind: Option<String>,
    },
    /// `Highest`/`Lowest` of the totals of the stats of a display group (`group:defense`).
    Aggregate {
        group_id: String,
        function: AggregateFunction,
        #[serde(default)]
        kind: Option<String>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SortKey {
    pub target: SortTarget,
    pub direction: SortDirection,
}

pub(crate) enum Source {
    Dim(usize),
    Highest(Vec<usize>),
    Lowest(Vec<usize>),
}
pub(crate) struct PlanKey {
    pub(crate) source: Source,
    pub(crate) descending: bool,
    /// The contribution type the key reads (the first member's for an aggregate), to present it.
    pub(crate) kind: Option<ContributionKind>,
}
/// The value a sort key reads from one loadout, with the contribution type to present it with.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SortValue {
    /// `None`: nothing contributes to it.
    pub value: Option<f64>,
    pub kind: Option<ContributionKind>,
}
/// The sort keys resolved against the definitions: which dimensions each one reads.
pub(crate) struct SortPlan {
    keys: Vec<PlanKey>,
}
fn bad_sort(why: impl Into<String>) -> GeneratorError {
    GeneratorError::InvalidSort(why.into())
}
impl SortPlan {
    pub(crate) fn len(&self) -> usize {
        self.keys.len()
    }
    pub(crate) fn keys(&self) -> &[PlanKey] {
        &self.keys
    }
    /// The raw value each key reads (`None`: nothing contributes to it), before direction and
    /// the absent-last convention are applied. `total(d)` is the fixed-point total of dimension
    /// `d`. The Ninja ranking reads its values through this one function.
    pub(crate) fn key_values(
        &self,
        out: &mut [Option<i64>],
        total: &impl Fn(usize) -> Option<i64>,
    ) {
        for (slot, key) in out.iter_mut().zip(&self.keys) {
            *slot = match &key.source {
                Source::Dim(d) => total(*d),
                Source::Highest(members) | Source::Lowest(members) => {
                    if members.iter().all(|d| total(*d).is_none()) {
                        None
                    } else {
                        let values = members.iter().map(|d| total(*d).unwrap_or(0));
                        if matches!(key.source, Source::Highest(_)) {
                            values.max()
                        } else {
                            values.min()
                        }
                    }
                }
            };
        }
    }
    /// Resolves `sort`, appending to `dims` the dimensions the keys need that the criteria (the
    /// first `filters` dimensions) or an earlier key did not already provide.
    pub(crate) fn resolve(
        sort: &[SortKey],
        dims: &mut Vec<Resolved>,
        kinds: &Kinds,
        stats: &StatCatalogue,
    ) -> std::result::Result<Self, GeneratorError> {
        if sort.len() > MAX_SORT_KEYS {
            return Err(bad_sort(format!(
                "An order takes at most {MAX_SORT_KEYS} sort keys"
            )));
        }
        let filters = dims.len();
        let mut seen: Vec<&SortTarget> = vec![];
        let mut keys = vec![];
        for key in sort {
            if seen.contains(&&key.target) {
                return Err(bad_sort("Each sort key must name a different value"));
            }
            seen.push(&key.target);
            let mut dim_of = |stat: &StatId,
                              kind: &Option<String>|
             -> std::result::Result<usize, GeneratorError> {
                let criterion = Criterion {
                    stat_id: stat.clone(),
                    kind: kind.clone(),
                    comparator: Comparator::Gte,
                    value: 0.0,
                };
                let resolved_kind =
                    resolve_kind(kinds, &criterion, stats).map_err(|e| bad_sort(e.0))?;
                let canonical = StatId(canonical_stat_id(&stat.0).to_string());
                if let Some(at) = dims
                    .iter()
                    .position(|d| d.stat == canonical && d.kind == resolved_kind)
                {
                    return Ok(at);
                }
                dims.push(Resolved {
                    criterion,
                    stat: canonical,
                    kind: resolved_kind,
                });
                Ok(dims.len() - 1)
            };
            let source = match &key.target {
                SortTarget::Stat { stat_id, kind } => Source::Dim(dim_of(stat_id, kind)?),
                SortTarget::Aggregate {
                    group_id,
                    function,
                    kind,
                } => {
                    let group = stats
                        .display_groups
                        .iter()
                        .find(|g| g.id == *group_id)
                        .ok_or_else(|| bad_sort(format!("Unknown stat group {group_id}")))?;
                    let mut members = vec![];
                    for stat in &group.stat_ids {
                        let at = dim_of(stat, kind)?;
                        if !members.contains(&at) {
                            members.push(at);
                        }
                    }
                    match function {
                        AggregateFunction::Highest => Source::Highest(members),
                        AggregateFunction::Lowest => Source::Lowest(members),
                    }
                }
            };
            let first = match &source {
                Source::Dim(d) => *d,
                Source::Highest(members) | Source::Lowest(members) => members[0],
            };
            keys.push(PlanKey {
                kind: dims[first].kind.clone(),
                source,
                descending: key.direction == SortDirection::Desc,
            });
        }
        if dims.len() - filters > MAX_SORT_DIMS {
            return Err(bad_sort(format!(
                "These sort keys need more than {MAX_SORT_DIMS} extra values"
            )));
        }
        Ok(Self { keys })
    }
    /// The entries a sort key contributes to an order vector, smaller listing first. `total(d)` is
    /// the fixed-point total of dimension `d` (`None`: nothing contributed to it).
    pub(crate) fn fill(&self, out: &mut [i64], total: &impl Fn(usize) -> Option<i64>) {
        for (slot, key) in out.iter_mut().zip(&self.keys) {
            let value = match &key.source {
                Source::Dim(d) => total(*d),
                Source::Highest(members) | Source::Lowest(members) => {
                    if members.iter().all(|d| total(*d).is_none()) {
                        None
                    } else {
                        let values = members.iter().map(|d| total(*d).unwrap_or(0));
                        if matches!(key.source, Source::Highest(_)) {
                            values.max()
                        } else {
                            values.min()
                        }
                    }
                }
            };
            *slot = match value {
                None => i64::MAX,
                Some(v) if key.descending => -v,
                Some(v) => v,
            };
        }
    }
    /// The value each key reads from a canonical ledger (display only: the order uses the
    /// fixed-point totals of the search), `None` when nothing contributes to it.
    pub(crate) fn values(
        &self,
        dims: &[Resolved],
        ledger: &[BuildContribution],
        counts: &dyn Fn(&BuildContribution) -> bool,
    ) -> Vec<SortValue> {
        let totals: Vec<Option<f64>> = dims
            .iter()
            .map(|d| {
                let parts: Vec<f64> = ledger
                    .iter()
                    .filter(|b| {
                        counts(b)
                            && aggregable(&b.entry)
                            && counts_toward(
                                &b.entry.stat_id,
                                &ContributionKind::of(&b.entry),
                                &d.stat,
                                d.kind.as_ref(),
                            )
                    })
                    .map(|b| b.entry.value)
                    .collect();
                (!parts.is_empty()).then(|| parts.iter().sum())
            })
            .collect();
        self.keys
            .iter()
            .map(|key| SortValue {
                kind: key.kind.clone(),
                value: match &key.source {
                    Source::Dim(d) => totals[*d],
                    Source::Highest(members) | Source::Lowest(members) => {
                        if members.iter().all(|d| totals[*d].is_none()) {
                            None
                        } else {
                            let values = members.iter().map(|d| totals[*d].unwrap_or(0.0));
                            Some(if matches!(key.source, Source::Highest(_)) {
                                values.fold(f64::MIN, f64::max)
                            } else {
                                values.fold(f64::MAX, f64::min)
                            })
                        }
                    }
                },
            })
            .collect()
    }
}
