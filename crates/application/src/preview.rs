//! Contextual and catalogue previews shared by the manual builders. Everything here projects
//! statuses that the engine already resolved (state, progress, effective stage, potential
//! bonus); nothing in this module or in React decides whether a bonus is active.
use crate::{
    AppResult,
    equipment_build::support_of,
    presentation::{self, BonusDto, FactDto},
};
use domain::*;
use engine::equipment_build::PreviewState;
use serde::Serialize;

/// `UNSPECIFIED` is a distinct, unranked stage and is never presented as BASE.
pub(crate) fn stage_label(stage: &Stage) -> String {
    if stage.0 == "UNSPECIFIED" {
        "Stage not recorded".into()
    } else {
        stage.0.clone()
    }
}
/// Stage as shown inside a provenance string such as `Izanami R1 Force pair`.
pub(crate) fn origin_stage(stage: &Stage) -> String {
    if stage.0 == "UNSPECIFIED" {
        "(stage not recorded)".into()
    } else {
        stage.0.clone()
    }
}
pub(crate) fn preview_state_code(state: PreviewState) -> &'static str {
    match state {
        PreviewState::Active => "ACTIVE",
        PreviewState::Incomplete => "INCOMPLETE",
        PreviewState::Blocked => "BLOCKED",
        PreviewState::Unavailable => "UNAVAILABLE",
    }
}
pub(crate) fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("{count} {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

/// The evidence fields that set, pair and full-set bonuses share.
pub(crate) struct BonusView<'a> {
    pub stage: &'a Stage,
    pub effects: &'a [Effect],
    pub source_text: &'a Option<String>,
    pub display_text: &'a Option<String>,
    pub notes: &'a [EditorialNote],
}
impl<'a> From<&'a SetBonus> for BonusView<'a> {
    fn from(b: &'a SetBonus) -> Self {
        Self {
            stage: &b.stage,
            effects: &b.effects,
            source_text: &b.source_text,
            display_text: &b.display_text,
            notes: &b.editorial_notes,
        }
    }
}
impl<'a> From<&'a PairBonus> for BonusView<'a> {
    fn from(b: &'a PairBonus) -> Self {
        Self {
            stage: &b.stage,
            effects: &b.effects,
            source_text: &b.source_text,
            display_text: &b.display_text,
            notes: &b.editorial_notes,
        }
    }
}
pub(crate) fn bonus_dto(
    view: BonusView<'_>,
    heading: String,
    origin: &str,
    piece_ids: Vec<String>,
    stats: &StatCatalogue,
) -> AppResult<BonusDto> {
    Ok(BonusDto {
        heading,
        stage: view.stage.0.clone(),
        rows: presentation::rows(view.effects, origin, stats)?,
        source_text: view.source_text.clone(),
        display_text: view.display_text.clone(),
        editorial_notes: view.notes.to_vec(),
        piece_ids,
    })
}

/// A bonus that is not (yet) granted. It is labelled with the stage it would have if reached at
/// the inspected piece's own stage; it is never part of the ledger.
#[derive(Debug, Clone, Serialize)]
pub struct PotentialBonusDto {
    pub stage: String,
    pub stage_label: String,
    pub support: CalculationSupport,
    pub bonus: BonusDto,
}
pub(crate) fn potential_dto(
    view: BonusView<'_>,
    heading: String,
    origin: &str,
    stats: &StatCatalogue,
) -> AppResult<PotentialBonusDto> {
    let stage = view.stage.clone();
    let support = support_of(view.effects);
    Ok(PotentialBonusDto {
        stage: stage.0.clone(),
        stage_label: stage_label(&stage),
        support,
        bonus: bonus_dto(view, heading, origin, vec![], stats)?,
    })
}
/// One row of a contextual preview: a threshold, a pair or the full set.
#[derive(Debug, Clone, Serialize)]
pub struct BonusProgressDto {
    /// `THRESHOLD`, `PAIR` or `FULL_SET`.
    pub kind: &'static str,
    pub label: String,
    pub threshold: Option<usize>,
    pub current: usize,
    pub required: usize,
    /// `ACTIVE`, `INCOMPLETE`, `BLOCKED` or `UNAVAILABLE`.
    pub state: &'static str,
    pub reason: Option<String>,
    pub note: Option<String>,
    pub effective_stage: Option<String>,
    pub effective_stage_label: Option<String>,
    pub support: Option<CalculationSupport>,
    /// The bonus really granted; present only when `state` is `ACTIVE`.
    pub active: Option<BonusDto>,
    pub potential: Option<PotentialBonusDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SetProgressDto {
    pub current: usize,
    pub required: usize,
}
/// Build-aware preview of one equipped piece.
#[derive(Debug, Clone, Serialize)]
pub struct PiecePreviewDto {
    /// Slot code as in the loadout (`ARMOR`, `HEADBAND`, ...).
    pub slot: String,
    pub piece_id: String,
    pub asset_id: Option<String>,
    pub set_id: String,
    pub set_name: String,
    pub name: String,
    pub stage: String,
    pub stage_label: String,
    pub contribution: Vec<FactDto>,
    pub set_progress: Option<SetProgressDto>,
    pub bonuses: Vec<BonusProgressDto>,
}

/// A recorded bonus of a set at one stage, independent of any build.
#[derive(Debug, Serialize)]
pub struct CatalogueBonusDto {
    pub label: String,
    /// Pair family code (`FORCE`, ...); absent for thresholds and the full set.
    pub family: Option<String>,
    pub threshold: Option<usize>,
    pub support: CalculationSupport,
    pub text: BonusDto,
}
#[derive(Debug, Serialize)]
pub struct StagePreviewDto {
    pub stage: String,
    pub stage_label: String,
    pub bonuses: Vec<CatalogueBonusDto>,
}
#[derive(Debug, Serialize)]
pub struct SetPreviewDto {
    pub set_id: String,
    pub set_name: String,
    pub stages: Vec<StagePreviewDto>,
}
pub(crate) fn catalogue_bonus(
    view: BonusView<'_>,
    label: String,
    family: Option<String>,
    threshold: Option<usize>,
    origin: &str,
    piece_ids: Vec<String>,
    stats: &StatCatalogue,
) -> AppResult<CatalogueBonusDto> {
    let support = support_of(view.effects);
    Ok(CatalogueBonusDto {
        text: bonus_dto(view, label.clone(), origin, piece_ids, stats)?,
        label,
        family,
        threshold,
        support,
    })
}
