//! Read-only use cases of the Ninja selector's Advanced Filters (M7) and their presentation DTOs.
//! Which Ninjas match, at which awakening and which contributions add up is decided by
//! `engine::ninja_filter`; this module reads the catalogue, calls it and formats the audit trail.
//! Only static information takes part: registered attributes and static talent effects, each with
//! the target it reaches. Nothing is simulated.
use crate::{
    AppResult,
    catalogue::*,
    equipment_build::{enum_text, stat_name},
    ninja_build::{CodeDto, StageDto, ability_label, awakening_label, code_of},
    presentation,
    semantic_filter::{SemanticStatDto, amount, kind_label, stat_rows},
};
use domain::*;
use engine::ninja_filter::{self as core, *};
use engine::semantic_filter::Comparator;
use serde::Serialize;

pub use engine::ninja_filter::NinjaSemanticQuery;

/// A selectable target of an effect criterion, with the stats some Ninja gives it statically.
#[derive(Debug, Clone, Serialize)]
pub struct FilterTargetDto {
    pub gender: Option<Gender>,
    pub opponent: Option<OpponentScope>,
    /// `SELF`, `ALLY`, `ALLY:FIRE`, `ENEMY`.
    pub id: String,
    pub side: Side,
    /// Set for `Allies of <Nature>` only.
    pub nature: Option<Nature>,
    /// `Self`, `All allies`, `Allies · Fire`, `All enemies`.
    pub label: String,
    pub stat_ids: Vec<String>,
}
/// What the Advanced Filters of the Ninja selector may offer, all of it read from the catalogue.
#[derive(Debug, Clone, Serialize)]
pub struct NinjaFilterOptionsDto {
    pub immunities: Vec<CodeDto>,
    /// The registered attributes a criterion can compare.
    pub attributes: Vec<CodeDto>,
    pub targets: Vec<FilterTargetDto>,
    /// Awakening stages of at least one Ninja, `BASE` first.
    pub stages: Vec<StageDto>,
    /// Stats (and contribution types) that at least one Ninja gives statically.
    pub stats: Vec<SemanticStatDto>,
}

fn target_label(scope: &TargetScope) -> String {
    let label: String = match (scope.side, scope.nature) {
        (Side::Self_, _) => "Self".into(),
        (Side::Ally, None) => "All allies".into(),
        (Side::Ally, Some(nature)) => {
            format!("Allies · {}", presentation::label(&enum_text(&nature)))
        }
        (Side::Enemy, _) => "All enemies".into(),
    };
    let label = scope
        .gender
        .map(|g| format!("{label} · {g:?}"))
        .unwrap_or(label);
    if let Some(o) = scope.opponent {
        let qualifiers: Vec<_> = o
            .role
            .map(|r| presentation::label(&enum_text(&r)))
            .into_iter()
            .chain(o.nature.map(|n| presentation::label(&enum_text(&n))))
            .chain(o.gender.map(|g| presentation::label(&enum_text(&g))))
            .collect();
        format!("{label} · CC vs enemies · {}", qualifiers.join(" / "))
    } else {
        label
    }
}
fn ninjas(snapshot: &CatalogueSnapshot) -> Vec<&NinjaDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(n) => Some(n),
            _ => None,
        })
        .collect()
}

pub fn ninja_filter_options(
    repository: &impl CatalogueRepository,
) -> AppResult<NinjaFilterOptionsDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    ninja_filter_options_in(&snapshot)
}
/// The options over a snapshot the caller already holds (no catalogue read).
pub fn ninja_filter_options_in(snapshot: &CatalogueSnapshot) -> AppResult<NinjaFilterOptionsDto> {
    let catalogue = ninja_filter_catalogue(&ninjas(snapshot));
    let mut targets: Vec<FilterTargetDto> = catalogue
        .targets
        .iter()
        .map(|(scope, stats)| FilterTargetDto {
            gender: scope.gender,
            opponent: scope.opponent,
            id: scope.id(),
            side: scope.side,
            nature: scope.nature,
            label: target_label(scope),
            stat_ids: stats.iter().map(|s| s.0.clone()).collect(),
        })
        .collect();
    // Self, allies (all, then by Nature), enemies.
    targets.sort_by_key(|t| {
        (
            match t.side {
                Side::Self_ => 0,
                Side::Ally => 1,
                Side::Enemy => 2,
            },
            t.nature.is_some(),
            t.id.clone(),
        )
    });
    Ok(NinjaFilterOptionsDto {
        immunities: ninjas(snapshot)
            .iter()
            .flat_map(|n| {
                engine::available_awakening_stages(n)
                    .unwrap_or_default()
                    .into_iter()
                    .flat_map(|stage| categorical_immunities(n, &stage).unwrap_or_default())
            })
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .map(|id| CodeDto {
                label: presentation::label(
                    id.trim_start_matches("mechanic:").to_uppercase().as_str(),
                ),
                code: id,
            })
            .collect(),
        attributes: AttributeFamily::ALL.iter().map(code_of).collect(),
        targets,
        stages: catalogue
            .stages
            .iter()
            .map(|s| StageDto {
                stage: s.0.clone(),
                label: awakening_label(s),
            })
            .collect(),
        stats: stat_rows(catalogue.kinds, &snapshot.stats),
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct AttributeResultDto {
    pub attribute: String,
    pub attribute_label: String,
    /// `VALUE` or `GROWTH`.
    pub measure: AttributeMeasure,
    pub measure_label: &'static str,
    pub comparator: Comparator,
    pub comparator_symbol: &'static str,
    pub required_text: String,
    /// The recorded number; absent when the Ninja has no registered attributes.
    pub recorded_text: Option<String>,
    pub matched: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct EffectPartDto {
    /// `Talent`, `Talent Awakening AW2`.
    pub label: String,
    pub value: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct EffectResultDto {
    pub target_id: String,
    pub target_label: String,
    pub stat_id: String,
    pub stat_label: String,
    pub kind_id: Option<String>,
    pub kind_label: Option<String>,
    pub comparator: Comparator,
    pub comparator_symbol: &'static str,
    pub required_text: String,
    pub calculated_text: Option<String>,
    pub matched: bool,
    pub contributions: Vec<EffectPartDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaStageMatchDto {
    pub stage: String,
    pub stage_label: String,
    pub effects: Vec<EffectResultDto>,
    /// Static effects of this awakening whose target the filter cannot express; never counted.
    pub unexpressed_effects: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaMatchDto {
    pub ninja_id: String,
    pub ninja_name: String,
    pub attributes: Vec<AttributeResultDto>,
    /// Only the awakenings that satisfy the whole query on their own; empty for a query without
    /// effect criteria.
    pub stages: Vec<NinjaStageMatchDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaFilterResultDto {
    pub evaluated_ninjas: usize,
    /// Ninjas whose awakenings the engine cannot resolve; they never match an effect criterion.
    pub unevaluable_ninjas: usize,
    pub matches: Vec<NinjaMatchDto>,
}

fn attribute_result(outcome: &AttributeOutcome) -> AttributeResultDto {
    let c = &outcome.criterion;
    AttributeResultDto {
        attribute: enum_text(&c.attribute),
        attribute_label: presentation::label(&enum_text(&c.attribute)),
        measure: c.measure,
        measure_label: match c.measure {
            AttributeMeasure::Value => "Registered",
            AttributeMeasure::Growth => "Growth",
        },
        comparator: c.comparator,
        comparator_symbol: c.comparator.symbol(),
        required_text: format!("{}", c.value),
        recorded_text: outcome.recorded.map(|v| format!("{v}")),
        matched: outcome.matched,
    }
}
fn effect_result(
    outcome: &EffectOutcome,
    ninja: &NinjaDefinition,
    stats: &StatCatalogue,
) -> EffectResultDto {
    let c = &outcome.criterion;
    let kind = outcome.kind.as_ref();
    EffectResultDto {
        target_id: c.target.id(),
        target_label: target_label(&c.target),
        stat_id: c.stat_id.0.clone(),
        stat_label: stat_name(&c.stat_id, stats),
        kind_id: kind.map(|k| k.id()),
        kind_label: kind.map(kind_label),
        comparator: c.comparator,
        comparator_symbol: c.comparator.symbol(),
        required_text: amount(kind, c.value, false),
        calculated_text: outcome.calculated.map(|v| amount(kind, v, true)),
        matched: outcome.matched,
        contributions: outcome
            .parts
            .iter()
            .map(|p| EffectPartDto {
                label: ability_label(&p.ability, ninja),
                value: amount(kind, p.value, true),
            })
            .collect(),
    }
}

pub fn query_ninjas(
    repository: &impl CatalogueRepository,
    query: &NinjaSemanticQuery,
) -> AppResult<NinjaFilterResultDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    query_ninjas_in(&snapshot, query)
}
/// The same query over a snapshot the caller already holds (no catalogue read).
pub fn query_ninjas_in(
    snapshot: &CatalogueSnapshot,
    query: &NinjaSemanticQuery,
) -> AppResult<NinjaFilterResultDto> {
    let definitions = ninjas(snapshot);
    let outcomes = core::semantic_filter_ninjas(query, &definitions, &snapshot.stats)?;
    let by_id = |id: &ContentId| definitions.iter().find(|n| n.id == *id).copied();
    let mut matches: Vec<NinjaMatchDto> = outcomes
        .iter()
        .filter(|o| o.matched)
        .filter_map(|o| {
            let ninja = by_id(&o.ninja_id)?;
            Some(NinjaMatchDto {
                ninja_id: ninja.id.0.clone(),
                ninja_name: ninja.name.clone(),
                attributes: o.attributes.iter().map(attribute_result).collect(),
                stages: o
                    .matched_stages()
                    .map(|s| NinjaStageMatchDto {
                        stage: s.stage.0.clone(),
                        stage_label: awakening_label(&s.stage),
                        effects: s
                            .effects
                            .iter()
                            .map(|e| effect_result(e, ninja, &snapshot.stats))
                            .collect(),
                        unexpressed_effects: s.unexpressed_effects,
                    })
                    .collect(),
            })
        })
        .collect();
    matches.sort_by(|a, b| {
        a.ninja_name
            .cmp(&b.ninja_name)
            .then(a.ninja_id.cmp(&b.ninja_id))
    });
    Ok(NinjaFilterResultDto {
        evaluated_ninjas: outcomes.len(),
        unevaluable_ninjas: outcomes.iter().filter(|o| !o.evaluable).count(),
        matches,
    })
}
