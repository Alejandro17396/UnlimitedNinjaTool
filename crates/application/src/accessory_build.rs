//! Read-only catalogue-backed manual Accessory builder use cases and presentation DTOs.
//! Pair/8-piece activation and stage resolution stay in the engine; this only projects them.
use crate::{
    AppResult,
    catalogue::*,
    equipment_build::{
        ConditionalDto, ContributionDto, enum_text, map_build, stat_name, support_of,
    },
    presentation::{self, BonusDto, FactDto},
    preview::*,
};
use domain::*;
use engine::accessory_build::*;
use engine::equipment_build::{BuildSource, PreviewState};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AccessoryOptionDto {
    pub set_id: ContentId,
    pub set_name: String,
    pub piece_id: PieceId,
    pub slot: AccessorySlot,
    pub attribute_family: AttributeFamily,
    /// Family code of the canonical pair this piece's slot belongs to.
    pub pair_family: String,
    pub name: String,
    pub stage: Stage,
    pub stage_label: String,
    pub stats: Vec<FactDto>,
    pub asset_id: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct AccessoryOptionsDto {
    pub pieces: Vec<AccessoryOptionDto>,
    /// Recorded bonuses per set and stage for the Library preview (independent of any build).
    pub sets: Vec<SetPreviewDto>,
    /// Scopes, stages and stats the Advanced Filters drawer may offer.
    pub semantic: crate::semantic_filter::SemanticOptionsDto,
}
pub(crate) fn slot_label(slot: &AccessorySlot) -> String {
    presentation::label(&enum_text(slot))
}
pub(crate) fn family_label(family: &AttributeFamily) -> String {
    presentation::label(&enum_text(family))
}
pub(crate) fn sets(snapshot: &CatalogueSnapshot) -> Vec<&AccessorySetDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| {
            if let Content::AccessorySetDefinition(d) = c {
                Some(d)
            } else {
                None
            }
        })
        .collect()
}
pub fn options(snapshot: &CatalogueSnapshot) -> AppResult<Vec<AccessoryOptionDto>> {
    options_for(snapshot, None)
}
pub(crate) fn selected_options(
    snapshot: &CatalogueSnapshot,
    loadout: &ManualAccessoryLoadout,
) -> AppResult<Vec<AccessoryOptionDto>> {
    options_for(snapshot, Some(loadout))
}
fn options_for(
    snapshot: &CatalogueSnapshot,
    loadout: Option<&ManualAccessoryLoadout>,
) -> AppResult<Vec<AccessoryOptionDto>> {
    let mut result = vec![];
    for d in sets(snapshot) {
        if loadout.is_some_and(|l| {
            !l.slots()
                .iter()
                .any(|(_, s)| s.as_ref().is_some_and(|s| s.set_id == d.id))
        }) {
            continue;
        }
        for stage in accessory_progression(d)?.stages {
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
                let values = d
                    .piece_stats_at(&p.id, &stage)
                    .ok_or("Piece stats unavailable")?;
                result.push(AccessoryOptionDto {
                    set_id: d.id.clone(),
                    set_name: d.name.clone(),
                    piece_id: p.id.clone(),
                    slot: p.slot,
                    attribute_family: p.attribute_family,
                    pair_family: ACCESSORY_PAIRS
                        .iter()
                        .find(|(_, slots)| slots.contains(&p.slot))
                        .map(|(family, _)| enum_text(family))
                        .unwrap_or_default(),
                    name: p.name.clone(),
                    stage: stage.clone(),
                    stage_label: stage_label(&stage),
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
    // Stable sort: each piece keeps its recorded stages in progression order.
    result.sort_by(|a, b| {
        (&a.set_name, a.slot, &a.piece_id).cmp(&(&b.set_name, b.slot, &b.piece_id))
    });
    Ok(result)
}
fn set_previews(snapshot: &CatalogueSnapshot) -> AppResult<Vec<SetPreviewDto>> {
    let mut result = vec![];
    for d in sets(snapshot) {
        let mut stages = vec![];
        for stage in accessory_progression(d)?.stages {
            let mut bonuses = vec![];
            for (category, slots) in ACCESSORY_PAIRS {
                if let Some(b) = recorded_pair_bonus(d, slots, &stage) {
                    let label = format!("{} pair", family_label(&category));
                    bonuses.push(catalogue_bonus(
                        b.into(),
                        label.clone(),
                        Some(enum_text(&category)),
                        None,
                        &format!("{} {} {label}", d.name, origin_stage(&stage)),
                        d.pieces
                            .iter()
                            .filter(|p| slots.contains(&p.slot))
                            .map(|p| p.id.0.clone())
                            .collect(),
                        &snapshot.stats,
                    )?);
                }
            }
            if let Some(b) = recorded_full_bonus(d, &stage) {
                bonuses.push(catalogue_bonus(
                    b.into(),
                    format!("{}-piece bonus", b.required_pieces),
                    None,
                    Some(b.required_pieces),
                    &format!("{} {} 8-piece", d.name, origin_stage(&stage)),
                    d.pieces.iter().map(|p| p.id.0.clone()).collect(),
                    &snapshot.stats,
                )?);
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
/// Contextual previews: engine-resolved state of the inspected piece's pair and set.
fn piece_previews(
    raw: &AccessoryBuildResult,
    name: &dyn Fn(&ContentId) -> String,
    equipped: &[AccessoryOptionDto],
    stats: &StatCatalogue,
) -> AppResult<Vec<PiecePreviewDto>> {
    let occupied: Vec<AccessorySlot> = raw
        .loadout
        .slots()
        .into_iter()
        .filter(|(_, s)| s.is_some())
        .map(|(slot, _)| slot)
        .collect();
    let limited_by = |slots: &[AccessorySlot], stage: &Option<Stage>| {
        (!slots.is_empty()).then(|| {
            format!(
                "Effective stage limited by {} ({})",
                join_labels(slots.iter().map(slot_label).collect()),
                stage.as_ref().map(stage_label).unwrap_or_default()
            )
        })
    };
    raw.piece_previews
        .iter()
        .map(|p| {
            let set_name = name(&p.set_id);
            let option = equipped
                .iter()
                .find(|o| o.set_id == p.set_id && o.piece_id == p.piece_id && o.stage == p.stage)
                .ok_or("Accessory selection unavailable")?;
            let pair = &p.pair;
            let pair_label = format!("{} pair", family_label(&pair.category));
            let pair_origin = |stage: &Stage, suffix: &str| {
                format!("{set_name} {} {pair_label}{suffix}", origin_stage(stage))
            };
            let pair_row = BonusProgressDto {
                kind: "PAIR",
                label: pair_label.clone(),
                threshold: None,
                current: pair.current,
                required: pair.required,
                state: preview_state_code(pair.state),
                reason: match pair.state {
                    PreviewState::Incomplete => Some(format!(
                        "Missing {}",
                        join_labels(
                            pair.slots
                                .iter()
                                .filter(|s| !occupied.contains(s))
                                .map(slot_label)
                                .collect()
                        )
                    )),
                    PreviewState::Blocked => Some(format!(
                        "Incompatible sets: {}",
                        join_labels(
                            std::iter::once(set_name.clone())
                                .chain(pair.other_sets.iter().map(name))
                                .collect()
                        )
                    )),
                    PreviewState::Unavailable => {
                        Some("No bonus is recorded for this stage combination".into())
                    }
                    PreviewState::Active => None,
                },
                note: match pair.state {
                    PreviewState::Active => limited_by(&pair.limiting_slots, &pair.effective_stage),
                    PreviewState::Incomplete if pair.potential.is_none() => Some(format!(
                        "No {pair_label} bonus is recorded at {}",
                        stage_label(&p.stage)
                    )),
                    _ => None,
                },
                effective_stage: pair.effective_stage.as_ref().map(|s| s.0.clone()),
                effective_stage_label: pair.effective_stage.as_ref().map(stage_label),
                support: pair.active.as_ref().map(|b| support_of(&b.effects)),
                active: pair
                    .active
                    .as_ref()
                    .map(|b| {
                        bonus_dto(
                            b.into(),
                            pair_label.clone(),
                            &pair_origin(&b.stage, ""),
                            vec![],
                            stats,
                        )
                    })
                    .transpose()?,
                potential: pair
                    .potential
                    .as_ref()
                    .map(|b| {
                        potential_dto(
                            b.into(),
                            pair_label.clone(),
                            &pair_origin(&b.stage, " (potential)"),
                            stats,
                        )
                    })
                    .transpose()?,
            };
            let full = &p.full_set;
            let full_label = format!("{set_name} full set");
            let full_origin = |stage: &Stage, suffix: &str| {
                format!("{set_name} {} 8-piece{suffix}", origin_stage(stage))
            };
            let full_row = BonusProgressDto {
                kind: "FULL_SET",
                label: full_label.clone(),
                threshold: Some(full.required),
                current: full.current,
                required: full.required,
                state: preview_state_code(full.state),
                reason: match full.state {
                    PreviewState::Incomplete => Some(format!(
                        "Needs {}",
                        plural(
                            full.required - full.current,
                            &format!("more {set_name} piece")
                        )
                    )),
                    PreviewState::Blocked => Some(format!(
                        "Requires all eight pieces from {set_name}; other sets equipped: {}",
                        full.other_sets
                            .iter()
                            .map(name)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )),
                    PreviewState::Unavailable => {
                        Some("No 8-piece bonus is recorded for this stage combination".into())
                    }
                    PreviewState::Active => None,
                },
                note: match full.state {
                    PreviewState::Active => limited_by(&full.limiting_slots, &full.effective_stage),
                    PreviewState::Incomplete if full.potential.is_none() => Some(format!(
                        "No 8-piece bonus is recorded at {}",
                        stage_label(&p.stage)
                    )),
                    _ => None,
                },
                effective_stage: full.effective_stage.as_ref().map(|s| s.0.clone()),
                effective_stage_label: full.effective_stage.as_ref().map(stage_label),
                support: full.active.as_ref().map(|b| support_of(&b.effects)),
                active: full
                    .active
                    .as_ref()
                    .map(|b| {
                        bonus_dto(
                            b.into(),
                            full_label.clone(),
                            &full_origin(&b.stage, ""),
                            vec![],
                            stats,
                        )
                    })
                    .transpose()?,
                potential: full
                    .potential
                    .as_ref()
                    .map(|b| {
                        potential_dto(
                            b.into(),
                            full_label.clone(),
                            &full_origin(&b.stage, " (potential)"),
                            stats,
                        )
                    })
                    .transpose()?,
            };
            Ok(PiecePreviewDto {
                slot: enum_text(&p.slot),
                asset_id: option.asset_id.clone(),
                piece_id: p.piece_id.0.clone(),
                set_id: p.set_id.0.clone(),
                set_name: set_name.clone(),
                name: option.name.clone(),
                stage: p.stage.0.clone(),
                stage_label: stage_label(&p.stage),
                contribution: option.stats.clone(),
                set_progress: None,
                bonuses: vec![pair_row, full_row],
            })
        })
        .collect()
}
pub fn accessory_options(repository: &impl CatalogueRepository) -> AppResult<AccessoryOptionsDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    Ok(AccessoryOptionsDto {
        pieces: options(&snapshot)?,
        sets: set_previews(&snapshot)?,
        semantic: crate::semantic_filter::accessory_semantic_options(&snapshot)?,
    })
}

#[derive(Debug, Serialize)]
pub struct ActiveAccessoryBonusDto {
    /// `PAIR` or `FULL_SET`.
    pub kind: &'static str,
    pub category: Option<String>,
    pub set_id: ContentId,
    pub set_name: String,
    pub stage: String,
    pub stage_label: String,
    pub support: CalculationSupport,
    pub text: BonusDto,
}
/// Status of one pair or of the 8-piece bonus. `bonus` and `set_*`/`stage*` exist only when active.
#[derive(Debug, Clone, Serialize)]
pub struct BonusStatusDto {
    /// Stable attribute-family code (`FORCE`, ...) of a pair; absent for the 8-piece bonus.
    pub family: Option<String>,
    pub category: Option<String>,
    pub slots: Vec<String>,
    /// `ACTIVE`, `MISSING_PIECES`, `DIFFERENT_SETS` or `NO_BONUS_RECORDED`.
    pub state: &'static str,
    pub active: bool,
    pub reason: Option<String>,
    pub set_id: Option<ContentId>,
    pub set_name: Option<String>,
    pub stage: Option<String>,
    pub stage_label: Option<String>,
    pub support: Option<CalculationSupport>,
    pub bonus: Option<BonusDto>,
}
#[derive(Debug, Serialize)]
pub struct AccessoryBuildDto {
    pub equipped: Vec<AccessoryOptionDto>,
    pub complete: bool,
    pub pairs: Vec<BonusStatusDto>,
    pub full_set: BonusStatusDto,
    pub active_bonuses: Vec<ActiveAccessoryBonusDto>,
    pub summary: Vec<ContributionDto>,
    pub ledger: Vec<ContributionDto>,
    pub conditional_effects: Vec<ConditionalDto>,
    /// Contextual preview of each equipped piece, resolved by the engine.
    pub previews: Vec<PiecePreviewDto>,
    pub raw: AccessoryBuildResult,
}

fn join_labels(labels: Vec<String>) -> String {
    labels.join(" and ")
}
fn state_code(state: &BonusState) -> &'static str {
    match state {
        BonusState::Active => "ACTIVE",
        BonusState::MissingPieces { .. } => "MISSING_PIECES",
        BonusState::DifferentSets { .. } => "DIFFERENT_SETS",
        BonusState::NoBonusRecorded => "NO_BONUS_RECORDED",
    }
}

pub fn evaluate_build(
    repository: &impl CatalogueRepository,
    loadout: &ManualAccessoryLoadout,
) -> AppResult<AccessoryBuildDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let definitions = sets(&snapshot);
    let raw = evaluate_accessory_build(loadout, &definitions, &snapshot.stats)?;
    build_dto(&snapshot, loadout, raw)
}
/// Presents an already evaluated loadout. The Ninja Build reuses it for the Accessories part, so
/// both builders read the same engine result the same way.
pub(crate) fn build_dto(
    snapshot: &CatalogueSnapshot,
    loadout: &ManualAccessoryLoadout,
    raw: AccessoryBuildResult,
) -> AppResult<AccessoryBuildDto> {
    let definitions = sets(snapshot);
    let available = options(snapshot)?;
    build_dto_with(snapshot, &definitions, &available, loadout, raw)
}
/// `build_dto` with the catalogue's sets and piece options already built (see the Equipment one).
pub(crate) fn build_dto_with(
    snapshot: &CatalogueSnapshot,
    definitions: &[&AccessorySetDefinition],
    available: &[AccessoryOptionDto],
    loadout: &ManualAccessoryLoadout,
    raw: AccessoryBuildResult,
) -> AppResult<AccessoryBuildDto> {
    let mut equipped = vec![];
    for (_, s) in loadout.slots() {
        if let Some(s) = s {
            equipped.push(
                available
                    .iter()
                    .find(|o| {
                        o.set_id == s.set_id && o.piece_id == s.piece_id && o.stage == s.stage
                    })
                    .ok_or("Accessory selection unavailable")?
                    .clone(),
            );
        }
    }
    let name = |id: &ContentId| {
        definitions
            .iter()
            .find(|d| d.id == *id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| id.0.clone())
    };
    let source = |s: &BuildSource| {
        let part = if let Some(id) = &s.piece_id {
            equipped
                .iter()
                .find(|p| p.piece_id == *id && p.set_id == s.set_id)
                .map(|p| slot_label(&p.slot))
                .unwrap_or_default()
        } else if let Some(family) = &s.pair {
            format!("{} pair", family_label(family))
        } else {
            format!("{}-piece bonus", s.threshold.unwrap_or(0))
        };
        format!("{} {} {part}", name(&s.set_id), origin_stage(&s.stage))
    };
    let piece_ids = |slots: &[AccessorySlot]| -> Vec<String> {
        loadout
            .slots()
            .into_iter()
            .filter(|(slot, _)| slots.contains(slot))
            .filter_map(|(_, s)| s.map(|s| s.piece_id.0.clone()))
            .collect()
    };
    let bonus_text = |heading: String,
                      stage: &Stage,
                      set_id: &ContentId,
                      part: String,
                      effects: &[Effect],
                      source_text: &Option<String>,
                      display_text: &Option<String>,
                      notes: &[EditorialNote],
                      pieces: Vec<String>|
     -> AppResult<BonusDto> {
        Ok(BonusDto {
            heading,
            stage: stage.0.clone(),
            rows: presentation::rows(
                effects,
                &format!("{} {} {part}", name(set_id), origin_stage(stage)),
                &snapshot.stats,
            )?,
            source_text: source_text.clone(),
            display_text: display_text.clone(),
            editorial_notes: notes.to_vec(),
            piece_ids: pieces,
        })
    };

    let all_slots: Vec<AccessorySlot> = ACCESSORY_PAIRS
        .iter()
        .flat_map(|(_, slots)| *slots)
        .collect();
    let mut active_bonuses = vec![];
    let mut pairs = vec![];
    for p in &raw.pairs {
        let category = family_label(&p.category);
        let mut status = BonusStatusDto {
            family: Some(enum_text(&p.category)),
            category: Some(category.clone()),
            slots: p.slots.iter().map(slot_label).collect(),
            state: state_code(&p.state),
            active: matches!(p.state, BonusState::Active),
            reason: match &p.state {
                BonusState::Active => None,
                BonusState::MissingPieces { missing } => Some(format!(
                    "Missing {}",
                    join_labels(missing.iter().map(slot_label).collect())
                )),
                BonusState::DifferentSets { sets } => Some(format!(
                    "Pieces belong to different sets: {}",
                    join_labels(sets.iter().map(&name).collect())
                )),
                BonusState::NoBonusRecorded => {
                    Some("No bonus is recorded for this stage combination".into())
                }
            },
            set_id: None,
            set_name: None,
            stage: None,
            stage_label: None,
            support: None,
            bonus: None,
        };
        if let (Some(set_id), Some(stage), Some(bonus)) = (&p.set_id, &p.stage, &p.bonus) {
            let text = bonus_text(
                format!("{category} pair"),
                stage,
                set_id,
                format!("{category} pair"),
                &bonus.effects,
                &bonus.source_text,
                &bonus.display_text,
                &bonus.editorial_notes,
                piece_ids(&p.slots),
            )?;
            let support = support_of(&bonus.effects);
            status.set_id = Some(set_id.clone());
            status.set_name = Some(name(set_id));
            status.stage = Some(stage.0.clone());
            status.stage_label = Some(stage_label(stage));
            status.support = Some(support);
            status.bonus = Some(text.clone());
            active_bonuses.push(ActiveAccessoryBonusDto {
                kind: "PAIR",
                category: Some(category),
                set_id: set_id.clone(),
                set_name: name(set_id),
                stage: stage.0.clone(),
                stage_label: stage_label(stage),
                support,
                text,
            });
        }
        pairs.push(status);
    }
    let f = &raw.full_set;
    let mut full_set = BonusStatusDto {
        family: None,
        category: None,
        slots: vec![],
        state: state_code(&f.state),
        active: matches!(f.state, BonusState::Active),
        reason: match &f.state {
            BonusState::Active => None,
            BonusState::MissingPieces { .. } => Some(format!(
                "{} / {} pieces equipped",
                f.equipped, ACCESSORY_FULL_SET_PIECES
            )),
            BonusState::DifferentSets { .. } => {
                Some("The eight pieces belong to different sets".into())
            }
            BonusState::NoBonusRecorded => {
                Some("No 8-piece bonus is recorded for this stage combination".into())
            }
        },
        set_id: None,
        set_name: None,
        stage: None,
        stage_label: None,
        support: None,
        bonus: None,
    };
    if let (Some(set_id), Some(stage), Some(bonus)) = (&f.set_id, &f.stage, &f.bonus) {
        let text = bonus_text(
            format!("{}-piece bonus", bonus.required_pieces),
            stage,
            set_id,
            format!("{}-piece bonus", bonus.required_pieces),
            &bonus.effects,
            &bonus.source_text,
            &bonus.display_text,
            &bonus.editorial_notes,
            piece_ids(&all_slots),
        )?;
        let support = support_of(&bonus.effects);
        full_set.set_id = Some(set_id.clone());
        full_set.set_name = Some(name(set_id));
        full_set.stage = Some(stage.0.clone());
        full_set.stage_label = Some(stage_label(stage));
        full_set.support = Some(support);
        full_set.bonus = Some(text.clone());
        active_bonuses.push(ActiveAccessoryBonusDto {
            kind: "FULL_SET",
            category: None,
            set_id: set_id.clone(),
            set_name: name(set_id),
            stage: stage.0.clone(),
            stage_label: stage_label(stage),
            support,
            text,
        });
    }
    let (ledger, summary, conditional_effects) = map_build(
        &raw.ledger,
        &raw.summary,
        &raw.conditional_effects,
        &source,
        &snapshot.stats,
    )?;
    let previews = piece_previews(&raw, &name, &equipped, &snapshot.stats)?;
    Ok(AccessoryBuildDto {
        complete: equipped.len() == ACCESSORY_FULL_SET_PIECES,
        previews,
        equipped,
        pairs,
        full_set,
        active_bonuses,
        summary,
        ledger,
        conditional_effects,
        raw,
    })
}
