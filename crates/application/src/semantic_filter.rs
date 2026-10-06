//! Read-only semantic filter use cases (M5D) and their presentation DTOs. Which sets match, at
//! which stage, and which contributions add up is decided by `engine::semantic_filter`; this
//! module only reads the catalogue, calls it and formats the audit trail.
use crate::{
    AppResult,
    catalogue::*,
    equipment_build::{enum_text, stat_name},
    presentation,
    preview::stage_label,
};
use domain::*;
pub use engine::semantic_filter::{AccessorySemanticQuery, EquipmentSemanticQuery};
use engine::{
    accessory_build::accessory_progression,
    equipment_build::{BuildSource, available_stages, equipment_stage_rank},
    semantic_filter::*,
};
use serde::Serialize;
use std::collections::BTreeSet;

/// A contribution type the user can name in a criterion (only offered when a stat has several).
#[derive(Debug, Clone, Serialize)]
pub struct SemanticKindDto {
    pub id: String,
    pub label: String,
    /// `%` for percentage-point kinds, empty for flat ones.
    pub unit: &'static str,
}
#[derive(Debug, Clone, Serialize)]
pub struct SemanticStatDto {
    pub stat_id: String,
    pub label: String,
    pub kinds: Vec<SemanticKindDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SemanticStageDto {
    pub stage: String,
    pub label: String,
}
/// One selectable scope. `aggregation` tells whether BONUS ONLY / CUMULATIVE differ for it.
#[derive(Debug, Clone, Serialize)]
pub struct SemanticScopeDto {
    pub id: String,
    pub label: String,
    /// Short name for chips and tags (`Force`, `Full Set`, `6-piece`).
    pub short_label: String,
    /// What one match is: `set`, `pair` or `full set`.
    pub unit: String,
    pub aggregation: bool,
    /// Whether the user may choose which pieces a match projects (pair scopes only).
    pub projection: bool,
}
/// What the Advanced Filters drawer may offer, all of it read from the catalogue by Rust.
#[derive(Debug, Clone, Serialize)]
pub struct SemanticOptionsDto {
    pub scopes: Vec<SemanticScopeDto>,
    pub stages: Vec<SemanticStageDto>,
    pub stats: Vec<SemanticStatDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ContributionPartDto {
    /// `2-piece bonus`, `Force pair`, `8-piece bonus`.
    pub label: String,
    pub stage: String,
    pub stage_label: String,
    pub value: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct CriterionResultDto {
    pub stat_id: String,
    pub stat_label: String,
    pub kind_id: Option<String>,
    pub kind_label: Option<String>,
    pub comparator: Comparator,
    pub comparator_symbol: &'static str,
    pub required: f64,
    pub required_text: String,
    pub calculated: Option<f64>,
    pub calculated_text: Option<String>,
    pub matched: bool,
    pub contributions: Vec<ContributionPartDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct StageMatchDto {
    pub stage: String,
    pub stage_label: String,
    pub criteria: Vec<CriterionResultDto>,
    /// Effects of the scope that are not static and therefore were not counted.
    pub ignored_effects: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct SetMatchDto {
    pub set_id: String,
    pub set_name: String,
    /// Only the stages that satisfy the whole query on their own.
    pub stages: Vec<StageMatchDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SemanticResultDto {
    /// The scope that was queried (`6-piece`, `Force pair`, `Full Set / 8-piece`).
    pub scope: String,
    /// The aggregation actually applied: a scope with a single bonus is always `BONUS_ONLY`.
    pub aggregation: Aggregation,
    pub evaluated_sets: usize,
    pub matches: Vec<SetMatchDto>,
}

pub(crate) fn kind_unit(kind: &ContributionKind) -> &'static str {
    match kind.operation {
        Operation::AddPercentPoints | Operation::ReducePercentPoints => "%",
        Operation::AddFlat | Operation::MultiplyCurrent => "",
    }
}
pub(crate) fn kind_label(kind: &ContributionKind) -> String {
    let mut label = match kind.operation {
        Operation::AddFlat => "Flat",
        Operation::AddPercentPoints => "Percentage points",
        Operation::ReducePercentPoints => "Percentage points reduction",
        Operation::MultiplyCurrent => "Multiplier",
    }
    .to_string();
    if let Some(cap) = kind.cap_policy {
        label.push_str(&format!(" · {}", presentation::label(&enum_text(&cap))));
    }
    match kind.stacking_rule.as_deref() {
        None => label.push_str(" · stacking not specified"),
        Some("ADDITIVE") => {}
        Some(other) => label.push_str(&format!(" · {}", presentation::label(other))),
    }
    label
}
/// The same notation the builders' ledger uses; `signed` is for contribution values.
pub(crate) fn amount(kind: Option<&ContributionKind>, value: f64, signed: bool) -> String {
    match (kind.map(|k| k.operation), signed) {
        (Some(Operation::AddPercentPoints), true) => format!("{value:+}%"),
        (Some(Operation::AddPercentPoints), false) => format!("{value}%"),
        (Some(Operation::ReducePercentPoints), true) => format!("Reduce {value}%"),
        (Some(Operation::ReducePercentPoints), false) => format!("{value}%"),
        (_, true) => format!("{value:+}"),
        (_, false) => format!("{value}"),
    }
}
fn source_label(source: &BuildSource) -> String {
    match (source.pair, source.threshold) {
        (Some(family), _) => format!("{} pair", presentation::label(&enum_text(&family))),
        (None, Some(threshold)) => format!("{threshold}-piece bonus"),
        (None, None) => "bonus".into(),
    }
}
/// The stats a criterion can name, with their contribution types, sorted by label. A generic stat
/// also lends its types to the stats it counts toward (`requirement_kinds`), so Physical and
/// Strategy Attack offer what a generic Attack contributes.
pub(crate) fn stat_rows(
    kinds: std::collections::BTreeMap<StatId, BTreeSet<ContributionKind>>,
    stats: &StatCatalogue,
) -> Vec<SemanticStatDto> {
    let mut stat_rows: Vec<SemanticStatDto> = requirement_kinds(&kinds)
        .into_iter()
        .map(|(stat, kinds)| SemanticStatDto {
            label: stat_name(&stat, stats),
            stat_id: stat.0,
            kinds: kinds
                .iter()
                .map(|k| SemanticKindDto {
                    id: k.id(),
                    label: kind_label(k),
                    unit: kind_unit(k),
                })
                .collect(),
        })
        .collect();
    stat_rows.sort_by(|a, b| a.label.cmp(&b.label));
    stat_rows
}
fn options_from(
    kinds: std::collections::BTreeMap<StatId, BTreeSet<ContributionKind>>,
    stages: BTreeSet<Stage>,
    scopes: Vec<SemanticScopeDto>,
    stats: &StatCatalogue,
) -> SemanticOptionsDto {
    let stat_rows = stat_rows(kinds, stats);
    // BASE < R1 < R2 ... first; a stage outside that family (UNSPECIFIED) follows, unranked.
    let mut stages: Vec<Stage> = stages.into_iter().collect();
    stages.sort_by_key(|s| (equipment_stage_rank(s).unwrap_or(u32::MAX), s.0.clone()));
    SemanticOptionsDto {
        scopes,
        stages: stages
            .iter()
            .map(|s| SemanticStageDto {
                stage: s.0.clone(),
                label: stage_label(s),
            })
            .collect(),
        stats: stat_rows,
    }
}
fn equipment_sets(snapshot: &CatalogueSnapshot) -> Vec<&EquipmentSetDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::EquipmentSetDefinition(d) => Some(d),
            _ => None,
        })
        .collect()
}
fn accessory_sets(snapshot: &CatalogueSnapshot) -> Vec<&AccessorySetDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::AccessorySetDefinition(d) => Some(d),
            _ => None,
        })
        .collect()
}
pub fn equipment_semantic_options(snapshot: &CatalogueSnapshot) -> AppResult<SemanticOptionsDto> {
    let sets = equipment_sets(snapshot);
    let mut stages = BTreeSet::new();
    for d in &sets {
        stages.extend(available_stages(d)?);
    }
    Ok(options_from(
        equipment_contribution_kinds(&sets)?,
        stages,
        [2usize, 4, 6]
            .into_iter()
            .map(|t| SemanticScopeDto {
                id: t.to_string(),
                label: format!("{t}-piece"),
                short_label: format!("{t}-piece"),
                unit: "set".into(),
                // The 2-piece bonus is the first one: bonus only and cumulative coincide.
                aggregation: t > 2,
                projection: false,
            })
            .collect(),
        &snapshot.stats,
    ))
}
pub fn accessory_semantic_options(snapshot: &CatalogueSnapshot) -> AppResult<SemanticOptionsDto> {
    let sets = accessory_sets(snapshot);
    let mut stages = BTreeSet::new();
    for d in &sets {
        stages.extend(accessory_progression(d)?.stages);
    }
    let mut scopes: Vec<SemanticScopeDto> = ACCESSORY_PAIRS
        .iter()
        .map(|(family, _)| SemanticScopeDto {
            id: enum_text(family),
            label: format!("{} pair", presentation::label(&enum_text(family))),
            short_label: presentation::label(&enum_text(family)),
            unit: "pair".into(),
            aggregation: false,
            projection: true,
        })
        .collect();
    scopes.push(SemanticScopeDto {
        id: "FULL_SET".into(),
        label: "Full Set / 8-piece".into(),
        short_label: "Full Set".into(),
        unit: "full set".into(),
        aggregation: true,
        projection: false,
    });
    Ok(options_from(
        accessory_contribution_kinds(&sets)?,
        stages,
        scopes,
        &snapshot.stats,
    ))
}

fn map_matches(
    outcomes: &[SetOutcome],
    name: &dyn Fn(&ContentId) -> String,
    stats: &StatCatalogue,
) -> Vec<SetMatchDto> {
    let mut matches: Vec<SetMatchDto> = outcomes
        .iter()
        .filter(|o| o.matches())
        .map(|o| SetMatchDto {
            set_id: o.set_id.0.clone(),
            set_name: name(&o.set_id),
            stages: o
                .matched_stages()
                .map(|s| StageMatchDto {
                    stage: s.stage.0.clone(),
                    stage_label: stage_label(&s.stage),
                    ignored_effects: s.ignored_effects,
                    criteria: s
                        .criteria
                        .iter()
                        .map(|c| {
                            let kind = c.kind.as_ref();
                            CriterionResultDto {
                                stat_id: c.criterion.stat_id.0.clone(),
                                stat_label: stat_name(&c.criterion.stat_id, stats),
                                kind_id: kind.map(|k| k.id()),
                                kind_label: kind.map(kind_label),
                                comparator: c.criterion.comparator,
                                comparator_symbol: c.criterion.comparator.symbol(),
                                required: c.criterion.value,
                                required_text: amount(kind, c.criterion.value, false),
                                calculated: c.calculated,
                                calculated_text: c.calculated.map(|v| amount(kind, v, true)),
                                matched: c.matched,
                                contributions: c
                                    .parts
                                    .iter()
                                    .map(|p| ContributionPartDto {
                                        label: source_label(&p.source),
                                        stage: p.source.stage.0.clone(),
                                        stage_label: stage_label(&p.source.stage),
                                        value: amount(kind, p.value, true),
                                    })
                                    .collect(),
                            }
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    matches.sort_by(|a, b| a.set_name.cmp(&b.set_name));
    matches
}
fn map_result(
    scope: String,
    aggregation: Aggregation,
    outcomes: Vec<SetOutcome>,
    name: &dyn Fn(&ContentId) -> String,
    stats: &StatCatalogue,
) -> SemanticResultDto {
    let evaluated_sets = outcomes.len();
    let matches = map_matches(&outcomes, name, stats);
    SemanticResultDto {
        scope,
        aggregation,
        evaluated_sets,
        matches,
    }
}
pub fn query_equipment_sets(
    repository: &impl CatalogueRepository,
    query: &EquipmentSemanticQuery,
) -> AppResult<SemanticResultDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    query_equipment_sets_in(&snapshot, query)
}
/// The same query over a snapshot the caller already holds (no catalogue read).
pub fn query_equipment_sets_in(
    snapshot: &CatalogueSnapshot,
    query: &EquipmentSemanticQuery,
) -> AppResult<SemanticResultDto> {
    let sets = equipment_sets(snapshot);
    let outcomes = semantic_filter_equipment(query, &sets, &snapshot.stats)?;
    let name = |id: &ContentId| {
        sets.iter()
            .find(|d| d.id == *id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| id.0.clone())
    };
    let aggregation = if query.threshold == 2 {
        Aggregation::BonusOnly
    } else {
        query.aggregation
    };
    Ok(map_result(
        format!("{}-piece", query.threshold),
        aggregation,
        outcomes,
        &name,
        &snapshot.stats,
    ))
}
/// A matching set of an Accessory group with the pieces it projects into the Library.
#[derive(Debug, Clone, Serialize)]
pub struct GroupMatchDto {
    #[serde(flatten)]
    pub set: SetMatchDto,
    pub piece_ids: Vec<String>,
}
/// One filter group's answer: its semantic matches (independent of what the Library shows).
#[derive(Debug, Clone, Serialize)]
pub struct AccessoryGroupResultDto {
    /// `FORCE`, `CHAKRA`, `AGILITY`, `POWER` or `FULL_SET`: the identity of the group.
    pub scope: String,
    pub scope_label: String,
    pub short_label: String,
    /// `pair` or `full set`: what one match is.
    pub unit: String,
    pub aggregation: Aggregation,
    /// The projection actually applied (a full set always projects the whole set).
    pub projection: Projection,
    pub evaluated_sets: usize,
    pub matches: Vec<GroupMatchDto>,
}
/// Why a piece is a candidate: the group that projects it and the stages that matched.
#[derive(Debug, Clone, Serialize)]
pub struct PieceReasonDto {
    pub scope: String,
    /// `FORCE MATCH`, `FULL SET MATCH`...
    pub tag: String,
    pub stages: Vec<SemanticStageDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CandidatePieceDto {
    pub set_id: String,
    pub piece_id: String,
    pub reasons: Vec<PieceReasonDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct AccessorySemanticResultDto {
    pub groups: Vec<AccessoryGroupResultDto>,
    /// The union of every group's projected pieces; each piece appears once.
    pub candidates: Vec<CandidatePieceDto>,
}
fn scope_id(scope: AccessoryScope) -> String {
    match scope {
        AccessoryScope::Force => "FORCE",
        AccessoryScope::Chakra => "CHAKRA",
        AccessoryScope::Agility => "AGILITY",
        AccessoryScope::Power => "POWER",
        AccessoryScope::FullSet => "FULL_SET",
    }
    .into()
}
fn scope_texts(scope: AccessoryScope) -> (String, String, &'static str) {
    match scope {
        AccessoryScope::FullSet => ("Full Set / 8-piece".into(), "Full Set".into(), "full set"),
        pair => {
            let short = presentation::label(&scope_id(pair));
            (format!("{short} pair"), short, "pair")
        }
    }
}
pub fn query_accessory_sets(
    repository: &impl CatalogueRepository,
    query: &AccessorySemanticQuery,
) -> AppResult<AccessorySemanticResultDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    query_accessory_sets_in(&snapshot, query)
}
/// The same query over a snapshot the caller already holds (no catalogue read).
pub fn query_accessory_sets_in(
    snapshot: &CatalogueSnapshot,
    query: &AccessorySemanticQuery,
) -> AppResult<AccessorySemanticResultDto> {
    let sets = accessory_sets(snapshot);
    let outcomes = semantic_filter_accessories(query, &sets, &snapshot.stats)?;
    let name = |id: &ContentId| {
        sets.iter()
            .find(|d| d.id == *id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| id.0.clone())
    };
    let groups = outcomes
        .iter()
        .map(|g| {
            let (scope_label, short_label, unit) = scope_texts(g.scope);
            let matches = map_matches(&g.sets, &name, &snapshot.stats)
                .into_iter()
                .map(|set| GroupMatchDto {
                    piece_ids: g
                        .pieces
                        .get(&ContentId(set.set_id.clone()))
                        .map(|ids| ids.iter().map(|id| id.0.clone()).collect())
                        .unwrap_or_default(),
                    set,
                })
                .collect();
            AccessoryGroupResultDto {
                scope: scope_id(g.scope),
                scope_label,
                short_label,
                unit: unit.into(),
                aggregation: g.aggregation,
                projection: g.projection,
                evaluated_sets: g.sets.len(),
                matches,
            }
        })
        .collect();
    let candidates = candidate_pieces(&outcomes)
        .into_iter()
        .map(|c| CandidatePieceDto {
            set_id: c.set_id.0,
            piece_id: c.piece_id.0,
            reasons: c
                .reasons
                .into_iter()
                .map(|r| PieceReasonDto {
                    tag: format!("{} MATCH", scope_texts(r.scope).1.to_uppercase()),
                    scope: scope_id(r.scope),
                    stages: r
                        .stages
                        .iter()
                        .map(|s| SemanticStageDto {
                            stage: s.0.clone(),
                            label: stage_label(s),
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    Ok(AccessorySemanticResultDto { groups, candidates })
}
