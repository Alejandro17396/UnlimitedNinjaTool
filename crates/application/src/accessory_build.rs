//! Read-only catalogue-backed manual Accessory builder use cases and presentation DTOs.
//! Pair/8-piece activation and stage resolution stay in the engine; this only projects them.
use crate::{
    AppResult,
    catalogue::*,
    equipment_build::{
        ConditionalDto, ContributionDto, enum_text, map_build, stat_name, support_of,
    },
    presentation::{self, BonusDto, FactDto},
};
use domain::*;
use engine::accessory_build::*;
use engine::equipment_build::BuildSource;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AccessoryOptionDto {
    pub set_id: ContentId,
    pub set_name: String,
    pub piece_id: PieceId,
    pub slot: AccessorySlot,
    pub attribute_family: AttributeFamily,
    pub name: String,
    pub stage: Stage,
    pub stage_label: String,
    pub stats: Vec<FactDto>,
    pub asset_id: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct AccessoryOptionsDto {
    pub pieces: Vec<AccessoryOptionDto>,
}
/// Presentation only: `UNSPECIFIED` is a distinct, unranked stage and is never shown as BASE.
fn stage_label(stage: &Stage) -> String {
    if stage.0 == "UNSPECIFIED" {
        "Stage not recorded".into()
    } else {
        stage.0.clone()
    }
}
fn origin_stage(stage: &Stage) -> String {
    if stage.0 == "UNSPECIFIED" {
        "(stage not recorded)".into()
    } else {
        stage.0.clone()
    }
}
fn slot_label(slot: &AccessorySlot) -> String {
    presentation::label(&enum_text(slot))
}
fn family_label(family: &AttributeFamily) -> String {
    presentation::label(&enum_text(family))
}
fn sets(snapshot: &CatalogueSnapshot) -> Vec<&AccessorySetDefinition> {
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
fn options(snapshot: &CatalogueSnapshot) -> AppResult<Vec<AccessoryOptionDto>> {
    let mut result = vec![];
    for d in sets(snapshot) {
        for stage in accessory_progression(d)?.stages {
            for p in &d.pieces {
                let values = d
                    .piece_stats_at(&p.id, &stage)
                    .ok_or("Piece stats unavailable")?;
                result.push(AccessoryOptionDto {
                    set_id: d.id.clone(),
                    set_name: d.name.clone(),
                    piece_id: p.id.clone(),
                    slot: p.slot,
                    attribute_family: p.attribute_family,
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
                    asset_id: snapshot
                        .assets
                        .entity_assets
                        .iter()
                        .find(|a| a.entity_id.0 == p.id.0 && a.role == AssetRole::ItemImage)
                        .map(|a| a.asset_id.as_str().to_owned()),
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
pub fn accessory_options(repository: &impl CatalogueRepository) -> AppResult<AccessoryOptionsDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    Ok(AccessoryOptionsDto {
        pieces: options(&snapshot)?,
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
#[derive(Debug, Serialize)]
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
    let available = options(&snapshot)?;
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
    Ok(AccessoryBuildDto {
        complete: equipped.len() == ACCESSORY_FULL_SET_PIECES,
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
