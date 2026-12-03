//! Read-only catalogue-backed manual builder use cases and presentation DTOs.
use crate::{
    AppResult,
    catalogue::*,
    presentation::{self, BonusDto, EffectRowDto, FactDto},
    preview::*,
};
use domain::*;
use engine::equipment_build::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct EquipmentOptionDto {
    pub set_id: ContentId,
    pub set_name: String,
    pub piece_id: PieceId,
    pub slot: EquipmentSlot,
    pub weapon_kind: Option<WeaponKind>,
    pub name: String,
    pub stage: Stage,
    pub stats: Vec<FactDto>,
    pub asset_id: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct EquipmentOptionsDto {
    pub pieces: Vec<EquipmentOptionDto>,
    /// Recorded bonuses per set and stage for the Library preview (independent of any build).
    pub sets: Vec<SetPreviewDto>,
    /// Scopes, stages and stats the Advanced Filters drawer may offer.
    pub semantic: crate::semantic_filter::SemanticOptionsDto,
}
#[derive(Debug, Serialize)]
pub struct ActiveBonusDto {
    pub set_id: ContentId,
    pub set_name: String,
    pub threshold: usize,
    pub support: CalculationSupport,
    pub text: BonusDto,
}
#[derive(Debug, Clone, Serialize)]
pub struct ContributionDto {
    pub id: String,
    pub stat: String,
    pub value: String,
    pub operation: String,
    pub cap: String,
    pub stacking: String,
    pub source: String,
}
#[derive(Debug, Serialize)]
pub struct ConditionalDto {
    pub id: String,
    pub source: String,
    pub support: CalculationSupport,
    pub timing: String,
    pub reason: String,
    pub rows: Vec<EffectRowDto>,
}
#[derive(Debug, Serialize)]
pub struct EquipmentBuildDto {
    pub equipped: Vec<EquipmentOptionDto>,
    pub complete: bool,
    pub active_bonuses: Vec<ActiveBonusDto>,
    pub summary: Vec<ContributionDto>,
    pub ledger: Vec<ContributionDto>,
    pub conditional_effects: Vec<ConditionalDto>,
    /// Contextual preview of each equipped piece, resolved by the engine.
    pub previews: Vec<PiecePreviewDto>,
    pub raw: EquipmentBuildResult,
}
pub(crate) fn enum_text(v: &impl Serialize) -> String {
    serde_json::to_value(v).unwrap().as_str().unwrap().into()
}
pub(crate) fn stat_name(id: &StatId, stats: &StatCatalogue) -> String {
    stats
        .stats
        .iter()
        .find(|s| s.id == *id)
        .map(|s| s.display_name.clone())
        .unwrap_or_else(|| id.0.clone())
}
pub fn options(snapshot: &CatalogueSnapshot) -> AppResult<Vec<EquipmentOptionDto>> {
    options_for(snapshot, None)
}
pub(crate) fn selected_options(
    snapshot: &CatalogueSnapshot,
    loadout: &ManualEquipmentLoadout,
) -> AppResult<Vec<EquipmentOptionDto>> {
    options_for(snapshot, Some(loadout))
}
fn options_for(
    snapshot: &CatalogueSnapshot,
    loadout: Option<&ManualEquipmentLoadout>,
) -> AppResult<Vec<EquipmentOptionDto>> {
    let mut result = vec![];
    for d in snapshot.contents.iter().filter_map(|c| {
        if let Content::EquipmentSetDefinition(d) = c {
            Some(d)
        } else {
            None
        }
    }) {
        if loadout.is_some_and(|l| {
            !l.slots()
                .iter()
                .any(|(_, s)| s.as_ref().is_some_and(|s| s.set_id == d.id))
        }) {
            continue;
        }
        for stage in available_stages(d)? {
            for p in &d.pieces {
                if loadout.is_some_and(|loadout| {
                    !loadout.slots().iter().any(|(_, selection)| {
                        selection.as_ref().is_some_and(|s| {
                            s.set_id == d.id && s.piece_id == p.id && s.stage == stage
                        })
                    })
                }) {
                    continue;
                }
                let name = presentation::label(
                    &p.weapon_kind
                        .as_ref()
                        .map(enum_text)
                        .unwrap_or_else(|| enum_text(&p.slot)),
                );
                let values = d
                    .piece_stats_at(&p.id, &stage)
                    .ok_or("Piece stats unavailable")?;
                result.push(EquipmentOptionDto {
                    set_id: d.id.clone(),
                    set_name: d.name.clone(),
                    piece_id: p.id.clone(),
                    slot: p.slot,
                    weapon_kind: p.weapon_kind,
                    name,
                    stage: stage.clone(),
                    stats: values
                        .iter()
                        .map(|s| FactDto {
                            label: stat_name(&s.stat_id, &snapshot.stats),
                            value: s.value.to_string(),
                            growth: None,
                        })
                        .collect(),
                    asset_id: asset_for(snapshot, &p.id.0, AssetRole::ItemImage),
                });
            }
        }
    }
    result.sort_by(|a, b| {
        (&a.set_name, a.slot, &a.piece_id).cmp(&(&b.set_name, b.slot, &b.piece_id))
    });
    Ok(result)
}
fn set_previews(snapshot: &CatalogueSnapshot) -> AppResult<Vec<SetPreviewDto>> {
    let mut result = vec![];
    for d in snapshot.contents.iter().filter_map(|c| {
        if let Content::EquipmentSetDefinition(d) = c {
            Some(d)
        } else {
            None
        }
    }) {
        let mut stages = vec![];
        for stage in available_stages(d)? {
            let mut bonuses = vec![];
            for threshold in EQUIPMENT_THRESHOLDS {
                if let Some(b) = recorded_set_bonus(d, threshold, &stage) {
                    bonuses.push(catalogue_bonus(
                        b.into(),
                        format!("{threshold}-piece bonus"),
                        None,
                        Some(threshold),
                        &format!("{} {} {threshold}-piece", d.name, stage.0),
                        vec![],
                        &snapshot.stats,
                    )?);
                }
            }
            stages.push(StagePreviewDto {
                stage: stage.0.clone(),
                stage_label: stage_label(&stage),
                bonuses,
            });
        }
        result.push(SetPreviewDto {
            set_id: d.id.0.clone(),
            set_name: d.name.clone(),
            stages,
        });
    }
    Ok(result)
}
/// Contextual previews: engine-resolved progress and state of the inspected piece's own set.
pub(crate) fn piece_previews(
    raw: &EquipmentBuildResult,
    name: &dyn Fn(&ContentId) -> String,
    equipped: &[EquipmentOptionDto],
    stats: &StatCatalogue,
) -> AppResult<Vec<PiecePreviewDto>> {
    raw.piece_previews
        .iter()
        .map(|p| {
            let set_name = name(&p.set_id);
            let option = equipped
                .iter()
                .find(|o| o.set_id == p.set_id && o.piece_id == p.piece_id && o.stage == p.stage)
                .ok_or("Equipment selection unavailable")?;
            let bonuses = p
                .thresholds
                .iter()
                .map(|t| {
                    let label = format!("{}-piece bonus", t.threshold);
                    let origin = |stage: &Stage, suffix: &str| {
                        format!(
                            "{set_name} {} {}-piece{suffix}",
                            origin_stage(stage),
                            t.threshold
                        )
                    };
                    let (reason, note) = match t.state {
                        PreviewState::Incomplete => (
                            Some(format!(
                                "Needs {}",
                                plural(
                                    t.threshold - p.set_equipped,
                                    &format!("more {set_name} piece")
                                )
                            )),
                            t.potential.is_none().then(|| {
                                format!("No {label} is recorded at {}", stage_label(&p.stage))
                            }),
                        ),
                        PreviewState::Unavailable => (
                            Some(format!(
                                "No {}-piece bonus is recorded for this stage combination",
                                t.threshold
                            )),
                            None,
                        ),
                        _ => (None, None),
                    };
                    Ok(BonusProgressDto {
                        kind: "THRESHOLD",
                        label: label.clone(),
                        threshold: Some(t.threshold),
                        current: t.current,
                        required: t.threshold,
                        state: preview_state_code(t.state),
                        reason,
                        note,
                        effective_stage: t.effective_stage.as_ref().map(|s| s.0.clone()),
                        effective_stage_label: t.effective_stage.as_ref().map(stage_label),
                        support: t.active.as_ref().map(|b| support_of(&b.effects)),
                        active: t
                            .active
                            .as_ref()
                            .map(|b| {
                                bonus_dto(
                                    b.into(),
                                    label.clone(),
                                    &origin(&b.stage, ""),
                                    vec![],
                                    stats,
                                )
                            })
                            .transpose()?,
                        potential: t
                            .potential
                            .as_ref()
                            .map(|b| {
                                potential_dto(
                                    b.into(),
                                    label.clone(),
                                    &origin(&b.stage, " (potential)"),
                                    stats,
                                )
                            })
                            .transpose()?,
                    })
                })
                .collect::<AppResult<Vec<_>>>()?;
            Ok(PiecePreviewDto {
                slot: enum_text(&p.slot),
                asset_id: option.asset_id.clone(),
                piece_id: p.piece_id.0.clone(),
                set_id: p.set_id.0.clone(),
                set_name: set_name.clone(),
                name: format!("{set_name} {}", option.name),
                stage: p.stage.0.clone(),
                stage_label: stage_label(&p.stage),
                contribution: option.stats.clone(),
                set_progress: Some(SetProgressDto {
                    current: p.set_equipped,
                    required: EQUIPMENT_SET_PIECES,
                }),
                bonuses,
            })
        })
        .collect()
}
pub fn equipment_options(repository: &impl CatalogueRepository) -> AppResult<EquipmentOptionsDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    Ok(EquipmentOptionsDto {
        pieces: options(&snapshot)?,
        sets: set_previews(&snapshot)?,
        semantic: crate::semantic_filter::equipment_semantic_options(&snapshot)?,
    })
}
pub(crate) fn contribution(
    id: String,
    stat: &StatId,
    operation: Operation,
    value: f64,
    metadata: (Option<CapPolicy>, &Option<String>),
    source: String,
    stats: &StatCatalogue,
) -> ContributionDto {
    let formatted = match operation {
        Operation::AddFlat => format!("{value:+}"),
        Operation::AddPercentPoints => format!("{value:+}%"),
        Operation::ReducePercentPoints => format!("Reduce {value}%"),
        Operation::MultiplyCurrent => format!("×{value}"),
    };
    ContributionDto {
        id,
        stat: stat_name(stat, stats),
        value: formatted,
        operation: presentation::label(&enum_text(&operation)),
        cap: metadata
            .0
            .map(|c| presentation::label(&enum_text(&c)))
            .unwrap_or_else(|| "Not specified".into()),
        stacking: metadata
            .1
            .as_deref()
            .map(presentation::label)
            .unwrap_or_else(|| "Not specified".into()),
        source,
    }
}
/// The weakest support declared by any contained effect.
pub(crate) fn support_of(effects: &[Effect]) -> CalculationSupport {
    if effects
        .iter()
        .any(|e| e.calculation_support == CalculationSupport::None)
    {
        CalculationSupport::None
    } else if effects
        .iter()
        .any(|e| e.calculation_support == CalculationSupport::Partial)
    {
        CalculationSupport::Partial
    } else {
        CalculationSupport::Full
    }
}
/// Ledger, summary and conditional-effect DTOs shared by the Equipment and Accessory builders.
pub(crate) fn map_build(
    ledger: &[BuildContribution],
    summary: &[BuildSummary],
    conditional: &[GrantedEffect],
    source: &dyn Fn(&BuildSource) -> String,
    stats: &StatCatalogue,
) -> AppResult<(
    Vec<ContributionDto>,
    Vec<ContributionDto>,
    Vec<ConditionalDto>,
)> {
    let ledger_rows = ledger
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let e = &c.entry;
            contribution(
                i.to_string(),
                &e.stat_id,
                e.operation,
                e.value,
                (e.cap_policy, &e.stacking_rule),
                source(&c.source),
                stats,
            )
        })
        .collect();
    let summary_rows = summary
        .iter()
        .enumerate()
        .map(|(i, g)| {
            contribution(
                i.to_string(),
                &g.stat_id,
                g.operation,
                g.value,
                (g.cap_policy, &g.stacking_rule),
                format!("{} contributions", g.ledger_indices.len()),
                stats,
            )
        })
        .collect();
    let conditional_rows = conditional
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let origin = source(&c.source);
            Ok(ConditionalDto {
                id: i.to_string(),
                source: origin.clone(),
                support: c.effect.calculation_support,
                timing: c.effect.resolution_timing.clone(),
                reason: c.reason.clone(),
                rows: presentation::rows(std::slice::from_ref(&c.effect), &origin, stats)?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    Ok((ledger_rows, summary_rows, conditional_rows))
}
pub(crate) fn equipment_sets(snapshot: &CatalogueSnapshot) -> Vec<&EquipmentSetDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| {
            if let Content::EquipmentSetDefinition(d) = c {
                Some(d)
            } else {
                None
            }
        })
        .collect()
}
pub fn evaluate_build(
    repository: &impl CatalogueRepository,
    loadout: &ManualEquipmentLoadout,
) -> AppResult<EquipmentBuildDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let definitions = equipment_sets(&snapshot);
    let raw = evaluate_equipment_build(loadout, &definitions, &snapshot.stats)?;
    build_dto(&snapshot, loadout, raw)
}
/// The active bonuses of an evaluation as the builders and the generator present them.
pub(crate) fn active_bonus_dtos(
    active: &[ActiveEquipmentBonus],
    name: &dyn Fn(&ContentId) -> String,
    stats: &StatCatalogue,
) -> AppResult<Vec<ActiveBonusDto>> {
    active
        .iter()
        .map(|a| {
            let b = &a.bonus;
            let support = support_of(&b.effects);
            Ok(ActiveBonusDto {
                set_id: a.set_id.clone(),
                set_name: name(&a.set_id),
                threshold: b.required_pieces,
                support,
                text: BonusDto {
                    heading: format!("{}-piece bonus", b.required_pieces),
                    stage: b.stage.0.clone(),
                    rows: presentation::rows(
                        &b.effects,
                        &format!(
                            "{} {} {}-piece",
                            name(&a.set_id),
                            b.stage.0,
                            b.required_pieces
                        ),
                        stats,
                    )?,
                    source_text: b.source_text.clone(),
                    display_text: b.display_text.clone(),
                    editorial_notes: b.editorial_notes.clone(),
                    piece_ids: vec![],
                },
            })
        })
        .collect()
}
/// Presents an already evaluated loadout. The Ninja Build reuses it for the Equipment part, so
/// both builders read the same engine result the same way.
pub(crate) fn build_dto(
    snapshot: &CatalogueSnapshot,
    loadout: &ManualEquipmentLoadout,
    raw: EquipmentBuildResult,
) -> AppResult<EquipmentBuildDto> {
    let definitions = equipment_sets(snapshot);
    let available = options(snapshot)?;
    build_dto_with(snapshot, &definitions, &available, loadout, raw)
}
/// `build_dto` with the catalogue's sets and piece options already built, so that several loadouts
/// of one evaluation (a Formation) share them instead of reading the whole catalogue each time.
pub(crate) fn build_dto_with(
    snapshot: &CatalogueSnapshot,
    definitions: &[&EquipmentSetDefinition],
    available: &[EquipmentOptionDto],
    loadout: &ManualEquipmentLoadout,
    raw: EquipmentBuildResult,
) -> AppResult<EquipmentBuildDto> {
    let mut equipped = vec![];
    for (_, s) in loadout.slots() {
        if let Some(s) = s {
            equipped.push(
                available
                    .iter()
                    .find(|o| {
                        o.set_id == s.set_id && o.piece_id == s.piece_id && o.stage == s.stage
                    })
                    .ok_or("Equipment selection unavailable")?
                    .clone(),
            );
        }
    }
    let name = |id: &ContentId| {
        definitions
            .iter()
            .find(|d| d.id == *id)
            .unwrap()
            .name
            .clone()
    };
    let source = |s: &BuildSource| {
        let part = s
            .piece_id
            .as_ref()
            .and_then(|id| {
                equipped
                    .iter()
                    .find(|p| p.piece_id == *id && p.set_id == s.set_id)
            })
            .map(|p| p.name.clone())
            .unwrap_or_else(|| format!("{}-piece bonus", s.threshold.unwrap_or(0)));
        format!("{} {} {part}", name(&s.set_id), s.stage.0)
    };
    let active_bonuses = active_bonus_dtos(&raw.active_bonuses, &name, &snapshot.stats)?;
    let (ledger, summary, conditional_effects) = map_build(
        &raw.ledger,
        &raw.summary,
        &raw.conditional_effects,
        &source,
        &snapshot.stats,
    )?;
    let previews = piece_previews(&raw, &name, &equipped, &snapshot.stats)?;
    Ok(EquipmentBuildDto {
        complete: equipped.len() == 6,
        previews,
        equipped,
        active_bonuses,
        summary,
        ledger,
        conditional_effects,
        raw,
    })
}
