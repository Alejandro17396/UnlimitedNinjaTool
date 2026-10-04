//! Maximum presentation is a read-only use case over a snapshot and an explicit candidate pool.
//! All is the initial UI producer; there is no inventory or search-session dependency.
use crate::{AppResult, accessory_build, catalogue::CatalogueSnapshot, equipment_build};
use domain::*;
use engine::{
    accessory_maximum::*, accessory_pool::AccessoryPool, equipment_maximum::*,
    equipment_pool::EquipmentPool, stat_maximum::*,
};
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MaximumPoolRequest {
    All,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquipmentMaximumRequest {
    pub objective: SingleStatObjective,
    pub pool: MaximumPoolRequest,
    pub scope: EquipmentMaximumScope,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessoryMaximumRequest {
    pub objective: SingleStatObjective,
    pub pool: MaximumPoolRequest,
    pub scope: AccessoryMaximumScope,
}
#[derive(Debug, Serialize)]
pub struct MaximumWitnessDto<L, B> {
    pub loadout: L,
    pub evaluation: B,
}
#[derive(Debug, Serialize)]
pub struct MaximumContributionDto {
    pub label: String,
    pub value: String,
    pub stat: String,
    pub raw: MaximumContributionPart,
}
#[derive(Debug, Serialize)]
pub struct PoolDto {
    pub label: String,
    pub identity: String,
    pub candidate_count: usize,
    pub catalogue_revision: String,
}
#[derive(Debug, Serialize)]
pub struct MaximumDto<L, B, S> {
    pub status: MaximumStatus,
    pub objective: SingleStatObjective,
    pub stat_label: String,
    pub resolved_kind: Option<engine::semantic_filter::ContributionKind>,
    pub kind_label: Option<String>,
    pub maximum: Option<ExactAmount>,
    pub scale: i64,
    pub maximum_text: Option<String>,
    pub witness: Option<MaximumWitnessDto<L, B>>,
    pub contributions: Vec<MaximumContributionDto>,
    pub pool: PoolDto,
    pub scope: S,
    pub scope_label: String,
    pub reason: Option<String>,
    pub work: MaximumWork,
    pub elapsed_ms: u64,
}
pub type EquipmentMaximumDto =
    MaximumDto<ManualEquipmentLoadout, equipment_build::EquipmentBuildDto, EquipmentMaximumScope>;
pub type AccessoryMaximumDto =
    MaximumDto<ManualAccessoryLoadout, accessory_build::AccessoryBuildDto, AccessoryMaximumScope>;

pub fn equipment_maximum(
    snapshot: &CatalogueSnapshot,
    request: &EquipmentMaximumRequest,
) -> AppResult<EquipmentMaximumDto> {
    match request.pool {
        MaximumPoolRequest::All => {}
    }
    let definitions = equipment_build::equipment_sets(snapshot);
    let pool = EquipmentPool {
        candidates: engine::equipment_pool::catalogue_pool(&definitions)?,
    };
    equipment_maximum_from_pool(
        snapshot,
        &request.objective,
        &request.scope,
        &pool,
        "All Equipment",
    )
}
pub fn accessory_maximum(
    snapshot: &CatalogueSnapshot,
    request: &AccessoryMaximumRequest,
) -> AppResult<AccessoryMaximumDto> {
    match request.pool {
        MaximumPoolRequest::All => {}
    }
    let definitions = accessory_build::sets(snapshot);
    let pool = AccessoryPool {
        candidates: engine::accessory_pool::catalogue_pool(&definitions)?,
    };
    accessory_maximum_from_pool(
        snapshot,
        &request.objective,
        &request.scope,
        &pool,
        "All Accessories",
    )
}
pub fn equipment_maximum_from_pool(
    snapshot: &CatalogueSnapshot,
    objective: &SingleStatObjective,
    scope: &EquipmentMaximumScope,
    pool: &EquipmentPool,
    label: &str,
) -> AppResult<EquipmentMaximumDto> {
    let start = Instant::now();
    let definitions = equipment_build::equipment_sets(snapshot);
    let normalized = normalize_scope(scope)?;
    let standard = vec![vec![2, 2, 2], vec![4, 2], vec![6]];
    let scope_label = if normalized.compositions.is_empty() {
        "All compositions".into()
    } else if normalized.compositions == standard {
        "Standard compositions".into()
    } else {
        format!(
            "Selected compositions: {}",
            normalized
                .compositions
                .iter()
                .map(|c| c
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(" + "))
                .collect::<Vec<_>>()
                .join(" / ")
        )
    };
    let raw = maximize_equipment(objective, pool, &normalized, &definitions, &snapshot.stats)?;
    let witness = raw
        .witness
        .as_ref()
        .map(|w| -> AppResult<_> {
            Ok(MaximumWitnessDto {
                loadout: w.loadout.clone(),
                evaluation: equipment_build::build_dto(snapshot, &w.loadout, w.result.clone())?,
            })
        })
        .transpose()?;
    present(
        snapshot,
        raw,
        witness,
        normalized,
        scope_label,
        label,
        start,
    )
}
pub fn accessory_maximum_from_pool(
    snapshot: &CatalogueSnapshot,
    objective: &SingleStatObjective,
    scope: &AccessoryMaximumScope,
    pool: &AccessoryPool,
    label: &str,
) -> AppResult<AccessoryMaximumDto> {
    let start = Instant::now();
    let definitions = accessory_build::sets(snapshot);
    let raw = maximize_accessories(objective, pool, scope, &definitions, &snapshot.stats)?;
    let witness = raw
        .witness
        .as_ref()
        .map(|w| -> AppResult<_> {
            Ok(MaximumWitnessDto {
                loadout: w.loadout.clone(),
                evaluation: accessory_build::build_dto(snapshot, &w.loadout, w.result.clone())?,
            })
        })
        .transpose()?;
    let scope_label = format!(
        "Active Pairs · {} · {}",
        match scope.source {
            engine::accessory_generator::ContributionSource::SetBonuses => "Set bonuses",
            engine::accessory_generator::ContributionSource::TotalAccessory => "Total Accessories",
        },
        match scope.relevance {
            engine::accessory_generator::Relevance::AnyValid => "Any valid combination",
            engine::accessory_generator::Relevance::EverySetContributes =>
                "Every set contributes to the selected criteria",
        }
    );
    present(
        snapshot,
        raw,
        witness,
        scope.clone(),
        scope_label,
        label,
        start,
    )
}
fn normalize_scope(scope: &EquipmentMaximumScope) -> AppResult<EquipmentMaximumScope> {
    let mut compositions = scope.compositions.clone();
    for c in &mut compositions {
        c.sort_unstable_by(|a, b| b.cmp(a));
    }
    compositions.sort();
    compositions.dedup();
    Ok(EquipmentMaximumScope { compositions })
}
fn present<L, B, S, W>(
    snapshot: &CatalogueSnapshot,
    raw: MaximumResult<W>,
    witness: Option<MaximumWitnessDto<L, B>>,
    scope: S,
    scope_label: String,
    label: &str,
    start: Instant,
) -> AppResult<MaximumDto<L, B, S>> {
    let stat_label = equipment_build::stat_name(
        &StatId(canonical_stat_id(&raw.objective.stat_id.0).into()),
        &snapshot.stats,
    );
    let kind_label = raw
        .resolved_kind
        .as_ref()
        .map(crate::semantic_filter::kind_label);
    let format = |amount: ExactAmount| {
        let suffix = if raw.resolved_kind.as_ref().is_some_and(|k| {
            matches!(
                k.operation,
                Operation::AddPercentPoints | Operation::ReducePercentPoints
            )
        }) {
            "%"
        } else {
            ""
        };
        format!("{}{suffix}", amount.decimal())
    };
    let contributions = raw
        .witness
        .as_ref()
        .map(|_| &raw.contribution_parts)
        .into_iter()
        .flatten()
        .map(|p| {
            let set = snapshot
                .contents
                .iter()
                .find_map(|c| match c {
                    Content::EquipmentSetDefinition(d) if d.id == p.source.set_id => {
                        Some(d.name.clone())
                    }
                    Content::AccessorySetDefinition(d) if d.id == p.source.set_id => {
                        Some(d.name.clone())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| p.source.set_id.0.clone());
            let part = p
                .source
                .piece_id
                .as_ref()
                .map(|id| {
                    snapshot
                        .contents
                        .iter()
                        .find_map(|content| match content {
                            Content::EquipmentSetDefinition(d) if d.id == p.source.set_id => {
                                d.pieces.iter().find(|piece| piece.id == *id).map(|piece| {
                                    crate::presentation::label(
                                        &piece
                                            .weapon_kind
                                            .as_ref()
                                            .map(equipment_build::enum_text)
                                            .unwrap_or_else(|| {
                                                equipment_build::enum_text(&piece.slot)
                                            }),
                                    )
                                })
                            }
                            Content::AccessorySetDefinition(d) if d.id == p.source.set_id => d
                                .pieces
                                .iter()
                                .find(|piece| piece.id == *id)
                                .map(|piece| piece.name.clone()),
                            _ => None,
                        })
                        .unwrap_or_else(|| id.0.clone())
                })
                .unwrap_or_else(|| {
                    p.source
                        .pair
                        .map(|f| {
                            format!(
                                "{} pair",
                                crate::presentation::label(&equipment_build::enum_text(&f))
                            )
                        })
                        .unwrap_or_else(|| {
                            format!("{}-piece bonus", p.source.threshold.unwrap_or(0))
                        })
                });
            let decimal = p.amount.decimal();
            let signed = if p.amount.units >= 0 {
                format!("+{decimal}")
            } else {
                decimal
            };
            let value = match p.kind.operation {
                Operation::AddPercentPoints => format!("{signed}%"),
                Operation::ReducePercentPoints => format!("Reduce {}%", p.amount.decimal()),
                _ => signed,
            };
            MaximumContributionDto {
                label: format!(
                    "{set} {} {part}",
                    crate::preview::stage_label(&p.source.stage)
                ),
                value,
                stat: equipment_build::stat_name(&p.stat_id, &snapshot.stats),
                raw: p.clone(),
            }
        })
        .collect();
    let maximum_text = raw.maximum.map(format);
    Ok(MaximumDto {
        status: raw.status,
        objective: raw.objective,
        stat_label,
        resolved_kind: raw.resolved_kind,
        kind_label,
        maximum: raw.maximum,
        scale: ExactAmount::SCALE,
        maximum_text,
        witness,
        contributions,
        pool: PoolDto {
            label: label.into(),
            identity: raw.pool.identity,
            candidate_count: raw.pool.candidate_count,
            catalogue_revision: format!("{}@{}", snapshot.info.id, snapshot.info.version),
        },
        scope,
        scope_label,
        reason: raw.reason,
        work: raw.work,
        elapsed_ms: start.elapsed().as_millis() as u64,
    })
}
