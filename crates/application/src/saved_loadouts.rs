//! Saved Loadouts use cases (M5E), independent of any UI and reusable by a future Ninja Builder.
//!
//! Rust resolves every stored selection against the current catalogue and reports what it
//! found: nothing is coerced (a missing stage never becomes BASE, a missing piece is never
//! replaced by another one) and a loadout that cannot be reproduced faithfully is kept as it was
//! stored and flagged `NEEDS_ATTENTION`. Applying returns the stored selections unchanged, so the
//! draft is evaluated by exactly the same evaluator as a hand-built one; no result is persisted.
use crate::{AppResult, catalogue::*, user_data::*};
use domain::*;
use engine::equipment_build::SelectionIssue;
use serde::Serialize;

/// A stored selection with the names the catalogue gives it now. Names are absent when the
/// catalogue no longer knows the set or piece.
#[derive(Debug, Clone, Serialize)]
pub struct SelectionDto {
    pub set_id: String,
    pub set_name: Option<String>,
    pub piece_id: String,
    pub piece_name: Option<String>,
    pub asset_id: Option<String>,
    pub stage: String,
    pub stage_label: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct IssueDto {
    /// `UNKNOWN_SET`, `UNKNOWN_PIECE`, `SLOT_MISMATCH`, `WEAPON_KIND_MISMATCH`,
    /// `STAGE_UNAVAILABLE` or `STATS_UNAVAILABLE`.
    pub code: String,
    pub message: String,
}
/// One slot of the loadout, in canonical order; empty slots are legal (a partial loadout).
#[derive(Debug, Clone, Serialize)]
pub struct SlotDto {
    pub slot: String,
    pub slot_label: String,
    pub selection: Option<SelectionDto>,
    pub issue: Option<IssueDto>,
}
/// A line of the card summary, computed here so that React never derives it: sets and their
/// stages for Equipment, one line per canonical pair for Accessories.
#[derive(Debug, Clone, Serialize)]
pub struct SummaryLineDto {
    /// `FORCE`, `CHAKRA`... for a pair; absent for an Equipment set line.
    pub label: Option<String>,
    pub text: String,
    pub detail: Option<String>,
    /// `SET`, `SAME_SET`, `MIXED_SETS`, `INCOMPLETE` or `EMPTY`. Never claims an active bonus.
    pub state: &'static str,
}
#[derive(Debug, Clone, Serialize)]
pub struct SavedLoadoutDto {
    pub id: i64,
    /// `equipment` or `accessory`.
    pub kind: &'static str,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub equipped: usize,
    pub total: usize,
    pub complete: bool,
    /// `READY` or `NEEDS_ATTENTION`.
    pub status: &'static str,
    /// False when any occupied selection cannot be reproduced faithfully.
    pub can_apply: bool,
    pub issue_count: usize,
    pub slots: Vec<SlotDto>,
    pub summary: Vec<SummaryLineDto>,
}

pub struct Described {
    pub slots: Vec<SlotDto>,
    pub summary: Vec<SummaryLineDto>,
}
/// What each kind of loadout adds to the shared machinery: resolving its own slots and summary.
pub trait SavedKind: SavedLoadoutKind {
    fn describe(&self, snapshot: &CatalogueSnapshot) -> Described;
}

pub(crate) fn issue_dto(
    issue: SelectionIssue,
    slot_label: &str,
    selection: &SelectionDto,
) -> IssueDto {
    let set = selection.set_name.as_deref().unwrap_or(&selection.set_id);
    let piece = selection
        .piece_name
        .as_deref()
        .unwrap_or(&selection.piece_id);
    let message = match issue {
        SelectionIssue::UnknownSet => {
            format!(
                "{slot_label}: set {} is no longer in the catalogue",
                selection.set_id
            )
        }
        SelectionIssue::UnknownPiece => {
            format!(
                "{slot_label}: piece {} is no longer part of {set}",
                selection.piece_id
            )
        }
        SelectionIssue::SlotMismatch | SelectionIssue::WeaponKindMismatch => {
            format!("{slot_label}: {set} {piece} no longer fits this slot")
        }
        SelectionIssue::StageUnavailable => format!(
            "{slot_label}: stage {} is no longer recorded for {set}",
            selection.stage
        ),
        SelectionIssue::StatsUnavailable => format!(
            "{slot_label}: no stats are recorded for {set} {piece} at stage {}",
            selection.stage
        ),
    };
    IssueDto {
        code: crate::equipment_build::enum_text(&issue),
        message,
    }
}

fn snapshot_of(catalogue: &impl CatalogueRepository) -> AppResult<CatalogueSnapshot> {
    Ok(catalogue
        .snapshot()?
        .ok_or("Catalogue has not been imported")?)
}
fn dto<L: SavedKind>(saved: &SavedLoadout<L>, snapshot: &CatalogueSnapshot) -> SavedLoadoutDto {
    let described = saved.loadout.describe(snapshot);
    let issue_count = described.slots.iter().filter(|s| s.issue.is_some()).count();
    let equipped = saved.loadout.occupied();
    SavedLoadoutDto {
        id: saved.id.0,
        kind: L::KIND,
        name: saved.name.clone(),
        created_at: saved.created_at.clone(),
        updated_at: saved.updated_at.clone(),
        equipped,
        total: L::SLOT_COUNT,
        complete: equipped == L::SLOT_COUNT,
        status: if issue_count == 0 {
            "READY"
        } else {
            "NEEDS_ATTENTION"
        },
        can_apply: issue_count == 0,
        issue_count,
        slots: described.slots,
        summary: described.summary,
    }
}
fn issues_of<L: SavedKind>(loadout: &L, snapshot: &CatalogueSnapshot) -> Vec<String> {
    loadout
        .describe(snapshot)
        .slots
        .into_iter()
        .filter_map(|s| s.issue.map(|i| i.message))
        .collect()
}
/// A loadout that the catalogue cannot reproduce is never written by Save or Update.
fn ensure_reproducible<L: SavedKind>(loadout: &L, snapshot: &CatalogueSnapshot) -> AppResult<()> {
    ensure_not_empty(loadout)?;
    let issues = issues_of(loadout, snapshot);
    if issues.is_empty() {
        Ok(())
    } else {
        Err(UserDataError::InvalidLoadout(issues).into())
    }
}

/// Every saved loadout of one kind, newest update first, optionally narrowed by a
/// case-insensitive name search. Listing validates against the current catalogue but never writes.
pub fn list<L: SavedKind>(
    repository: &impl SavedLoadoutRepository<L>,
    catalogue: &impl CatalogueRepository,
    query: Option<&str>,
) -> AppResult<Vec<SavedLoadoutDto>> {
    let snapshot = snapshot_of(catalogue)?;
    let needle = query.map(|q| q.trim().to_lowercase()).unwrap_or_default();
    Ok(repository
        .list()?
        .iter()
        .filter(|s| needle.is_empty() || s.name.to_lowercase().contains(&needle))
        .map(|s| dto(s, &snapshot))
        .collect())
}
pub fn get<L: SavedKind>(
    repository: &impl SavedLoadoutRepository<L>,
    catalogue: &impl CatalogueRepository,
    id: SavedLoadoutId,
) -> AppResult<SavedLoadoutDto> {
    let snapshot = snapshot_of(catalogue)?;
    let saved = repository.get(id)?.ok_or(UserDataError::NotFound(id))?;
    Ok(dto(&saved, &snapshot))
}
/// "Save current": always a NEW saved loadout.
pub fn create<L: SavedKind>(
    repository: &mut impl SavedLoadoutRepository<L>,
    catalogue: &impl CatalogueRepository,
    name: &str,
    loadout: &L,
    now: &str,
) -> AppResult<SavedLoadoutDto> {
    let name = normalize_name(name)?;
    let snapshot = snapshot_of(catalogue)?;
    ensure_reproducible(loadout, &snapshot)?;
    let saved = repository.create(&name, loadout, now)?;
    Ok(dto(&saved, &snapshot))
}
/// Renaming changes `updated_at` (documented convention) and nothing else.
pub fn rename<L: SavedKind>(
    repository: &mut impl SavedLoadoutRepository<L>,
    catalogue: &impl CatalogueRepository,
    id: SavedLoadoutId,
    name: &str,
    now: &str,
) -> AppResult<SavedLoadoutDto> {
    let name = normalize_name(name)?;
    let snapshot = snapshot_of(catalogue)?;
    let saved = repository.rename(id, &name, now)?;
    Ok(dto(&saved, &snapshot))
}
/// "Update from current": explicitly replaces the stored selections; only `updated_at` moves.
pub fn update_from_current<L: SavedKind>(
    repository: &mut impl SavedLoadoutRepository<L>,
    catalogue: &impl CatalogueRepository,
    id: SavedLoadoutId,
    loadout: &L,
    now: &str,
) -> AppResult<SavedLoadoutDto> {
    let snapshot = snapshot_of(catalogue)?;
    ensure_reproducible(loadout, &snapshot)?;
    let saved = repository.replace_selections(id, loadout, now)?;
    Ok(dto(&saved, &snapshot))
}
/// A new identity with the same stored selections and new timestamps. Without a proposed name
/// the copy is called `<name> (copy)`. A loadout that needs attention can be duplicated as is.
pub fn duplicate<L: SavedKind>(
    repository: &mut impl SavedLoadoutRepository<L>,
    catalogue: &impl CatalogueRepository,
    id: SavedLoadoutId,
    name: Option<&str>,
    now: &str,
) -> AppResult<SavedLoadoutDto> {
    let snapshot = snapshot_of(catalogue)?;
    let source = repository.get(id)?.ok_or(UserDataError::NotFound(id))?;
    let proposed = match name {
        Some(name) => normalize_name(name)?,
        None => copy_name(&source.name),
    };
    let saved = repository.duplicate(id, &proposed, now)?;
    Ok(dto(&saved, &snapshot))
}
fn copy_name(name: &str) -> String {
    let suffix = " (copy)";
    let room = MAX_NAME_CHARS - suffix.chars().count();
    format!(
        "{}{suffix}",
        name.chars().take(room).collect::<String>().trim_end()
    )
}
pub fn delete<L: SavedKind>(
    repository: &mut impl SavedLoadoutRepository<L>,
    id: SavedLoadoutId,
) -> AppResult<()> {
    repository.delete(id)
}
/// The selections to copy into a draft. Refused (`NeedsAttention`) unless every occupied
/// selection can be reproduced faithfully; empty slots stay empty. It never writes.
pub fn apply<L: SavedKind>(
    repository: &impl SavedLoadoutRepository<L>,
    catalogue: &impl CatalogueRepository,
    id: SavedLoadoutId,
) -> AppResult<L> {
    let snapshot = snapshot_of(catalogue)?;
    let saved = repository.get(id)?.ok_or(UserDataError::NotFound(id))?;
    let issues = issues_of(&saved.loadout, &snapshot);
    if issues.is_empty() {
        Ok(saved.loadout)
    } else {
        Err(UserDataError::NeedsAttention(issues).into())
    }
}
