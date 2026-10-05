//! Saved Ninja Builds use cases (M6.1): the Ninja Builder's explicit "Save Ninja" and its load.
//!
//! A Saved Ninja Build is a user-owned COPY of a `ManualNinjaBuild` (Ninja id, Nature, awakening
//! stage and both loadouts' selections, by value). It is never the catalogue definition of the
//! Ninja, never a reference to a Saved Equipment/Accessory Loadout, and never a result: loading
//! returns the stored build unchanged and the existing `evaluate_ninja_build` evaluates it like any
//! hand-made draft. Rust checks every stored reference against the current catalogue with the same
//! functions the Ninja Builder uses; nothing is coerced (an awakening never falls back to BASE, a
//! missing piece is never replaced) and a build that cannot be reproduced is kept as stored.
use crate::{
    AppResult,
    catalogue::*,
    equipment_build,
    ninja_build::{
        BuildIssueDto, CodeDto, awakening_label, code_of, portrait_of, slot_issues, weapon_message,
    },
    saved_loadouts::{SavedKind, SlotDto, SummaryLineDto},
    user_data::*,
};
use domain::*;
use engine::{
    available_awakening_stages,
    ninja_build::{WeaponCheck, check_weapon},
};
use serde::Serialize;

/// The Ninja of a saved build as the catalogue describes it now. Identity fields the catalogue no
/// longer knows stay absent; the stored choices are always shown.
#[derive(Debug, Clone, Serialize)]
pub struct SavedNinjaDto {
    pub character_id: String,
    pub name: Option<String>,
    pub portrait_id: Option<String>,
    pub role: Option<CodeDto>,
    pub combat_type: Option<CodeDto>,
    pub nature: CodeDto,
    pub awakening_stage: String,
    pub awakening_label: String,
}
/// One loadout of the saved build, resolved the way a Saved Loadout card is.
#[derive(Debug, Clone, Serialize)]
pub struct SavedPartDto {
    pub equipped: usize,
    pub total: usize,
    pub complete: bool,
    pub slots: Vec<SlotDto>,
    pub summary: Vec<SummaryLineDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SavedNinjaBuildDto {
    pub id: i64,
    /// Always `ninja`.
    pub kind: &'static str,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    /// `READY` or `NEEDS_ATTENTION`.
    pub status: &'static str,
    /// False when a stored reference cannot be reproduced (an unknown Ninja, awakening, set, piece
    /// or stage). An incompatible weapon does not block loading: the Ninja Builder reproduces the
    /// build exactly and reports it there.
    pub can_apply: bool,
    pub issue_count: usize,
    pub issues: Vec<BuildIssueDto>,
    pub ninja: SavedNinjaDto,
    pub equipment: SavedPartDto,
    pub accessories: SavedPartDto,
}

pub(crate) const INCOMPATIBLE_WEAPON: &str = "INCOMPATIBLE_WEAPON";

pub(crate) fn snapshot_of(catalogue: &impl CatalogueRepository) -> AppResult<CatalogueSnapshot> {
    Ok(catalogue
        .snapshot()?
        .ok_or("Catalogue has not been imported")?)
}
pub(crate) fn ninja_in<'a>(
    snapshot: &'a CatalogueSnapshot,
    id: &ContentId,
) -> Option<&'a NinjaDefinition> {
    snapshot.contents.iter().find_map(|c| match c {
        Content::NinjaDefinition(n) if n.id == *id => Some(n),
        _ => None,
    })
}
pub(crate) fn part<L: SavedKind>(loadout: &L, snapshot: &CatalogueSnapshot) -> SavedPartDto {
    let described = loadout.describe(snapshot);
    let equipped = loadout.occupied();
    SavedPartDto {
        equipped,
        total: L::SLOT_COUNT,
        complete: equipped == L::SLOT_COUNT,
        slots: described.slots,
        summary: described.summary,
    }
}

/// Everything the current catalogue says against the stored build, in the order the Ninja Builder
/// reports it: the Ninja, its awakening, its weapon, then stale selections.
pub(crate) fn issues_of(
    build: &ManualNinjaBuild,
    snapshot: &CatalogueSnapshot,
) -> AppResult<Vec<BuildIssueDto>> {
    let equipment = build.equipment.describe(snapshot);
    let accessories = build.accessories.describe(snapshot);
    let equipment_issues = slot_issues("EQUIPMENT", &equipment);
    let mut issues = vec![];
    match ninja_in(snapshot, &build.profile.character_id) {
        None => issues.push(BuildIssueDto {
            scope: "NINJA",
            slot: None,
            code: "UNKNOWN_NINJA".into(),
            message: format!(
                "Ninja {} is no longer in the catalogue",
                build.profile.character_id
            ),
        }),
        Some(ninja) => {
            if !available_awakening_stages(ninja)?.contains(&build.profile.awakening_stage) {
                issues.push(BuildIssueDto {
                    scope: "NINJA",
                    slot: None,
                    code: "AWAKENING_UNAVAILABLE".into(),
                    message: format!(
                        "{} is not an awakening stage of {}",
                        awakening_label(&build.profile.awakening_stage),
                        ninja.name
                    ),
                });
            }
            // The weapon is judged by the engine's rule, and only when its selection is valid.
            if equipment_issues.is_empty()
                && let WeaponCheck::Incompatible(m) = check_weapon(
                    ninja.combat_type,
                    &build.equipment,
                    &equipment_build::equipment_sets(snapshot),
                )?
            {
                issues.push(BuildIssueDto {
                    scope: "EQUIPMENT",
                    slot: Some("WEAPON".into()),
                    code: INCOMPATIBLE_WEAPON.into(),
                    message: weapon_message(m.weapon_kind, m.combat_type),
                });
            }
        }
    }
    issues.extend(equipment_issues);
    issues.extend(slot_issues("ACCESSORY", &accessories));
    Ok(issues)
}
pub(crate) fn blocking(issues: &[BuildIssueDto]) -> Vec<String> {
    issues
        .iter()
        .filter(|i| i.code != INCOMPATIBLE_WEAPON)
        .map(|i| i.message.clone())
        .collect()
}
/// A build whose references the catalogue cannot reproduce is never written by Save or Update.
fn ensure_reproducible(build: &ManualNinjaBuild, snapshot: &CatalogueSnapshot) -> AppResult<()> {
    let problems = blocking(&issues_of(build, snapshot)?);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(UserDataError::InvalidBuild(problems).into())
    }
}
fn dto(saved: &SavedNinjaBuild, snapshot: &CatalogueSnapshot) -> AppResult<SavedNinjaBuildDto> {
    let profile = &saved.build.profile;
    let ninja = ninja_in(snapshot, &profile.character_id);
    let issues = issues_of(&saved.build, snapshot)?;
    Ok(SavedNinjaBuildDto {
        id: saved.id.0,
        kind: "ninja",
        name: saved.name.clone(),
        created_at: saved.created_at.clone(),
        updated_at: saved.updated_at.clone(),
        status: if issues.is_empty() {
            "READY"
        } else {
            "NEEDS_ATTENTION"
        },
        can_apply: blocking(&issues).is_empty(),
        issue_count: issues.len(),
        issues,
        ninja: SavedNinjaDto {
            character_id: profile.character_id.0.clone(),
            name: ninja.map(|n| n.name.clone()),
            portrait_id: ninja.and_then(|n| portrait_of(snapshot, &n.id)),
            role: ninja.map(|n| code_of(&n.role)),
            combat_type: ninja.and_then(|n| n.combat_type.as_ref().map(code_of)),
            nature: code_of(&profile.nature),
            awakening_stage: profile.awakening_stage.0.clone(),
            awakening_label: awakening_label(&profile.awakening_stage),
        },
        equipment: part(&saved.build.equipment, snapshot),
        accessories: part(&saved.build.accessories, snapshot),
    })
}

/// Every saved Ninja Build, newest update first, optionally narrowed by a case-insensitive search
/// over its name and the Ninja's name. Listing validates against the current catalogue, never writes.
pub fn list(
    repository: &impl SavedNinjaBuildRepository,
    catalogue: &impl CatalogueRepository,
    query: Option<&str>,
) -> AppResult<Vec<SavedNinjaBuildDto>> {
    let snapshot = snapshot_of(catalogue)?;
    let needle = query.map(|q| q.trim().to_lowercase()).unwrap_or_default();
    repository
        .list_builds()?
        .iter()
        .map(|saved| dto(saved, &snapshot))
        .filter(|built| match built {
            Ok(b) => {
                needle.is_empty()
                    || b.name.to_lowercase().contains(&needle)
                    || b.ninja
                        .name
                        .as_deref()
                        .is_some_and(|n| n.to_lowercase().contains(&needle))
            }
            Err(_) => true,
        })
        .collect()
}
pub fn get(
    repository: &impl SavedNinjaBuildRepository,
    catalogue: &impl CatalogueRepository,
    id: SavedNinjaBuildId,
) -> AppResult<SavedNinjaBuildDto> {
    let snapshot = snapshot_of(catalogue)?;
    let saved = repository
        .get_build(id)?
        .ok_or(UserDataError::BuildNotFound(id))?;
    dto(&saved, &snapshot)
}
/// "Save Ninja": always a NEW saved build.
pub fn create(
    repository: &mut impl SavedNinjaBuildRepository,
    catalogue: &impl CatalogueRepository,
    name: &str,
    build: &ManualNinjaBuild,
    now: &str,
) -> AppResult<SavedNinjaBuildDto> {
    let name = normalize_name(name)?;
    let snapshot = snapshot_of(catalogue)?;
    ensure_reproducible(build, &snapshot)?;
    let saved = repository.create_build(&name, build, now)?;
    dto(&saved, &snapshot)
}
/// Renaming changes `updated_at` (as for Saved Loadouts) and nothing else.
pub fn rename(
    repository: &mut impl SavedNinjaBuildRepository,
    catalogue: &impl CatalogueRepository,
    id: SavedNinjaBuildId,
    name: &str,
    now: &str,
) -> AppResult<SavedNinjaBuildDto> {
    let name = normalize_name(name)?;
    let snapshot = snapshot_of(catalogue)?;
    let saved = repository.rename_build(id, &name, now)?;
    dto(&saved, &snapshot)
}
/// "Update from current": explicitly replaces the stored build; only `updated_at` moves.
pub fn update_from_current(
    repository: &mut impl SavedNinjaBuildRepository,
    catalogue: &impl CatalogueRepository,
    id: SavedNinjaBuildId,
    build: &ManualNinjaBuild,
    now: &str,
) -> AppResult<SavedNinjaBuildDto> {
    let snapshot = snapshot_of(catalogue)?;
    ensure_reproducible(build, &snapshot)?;
    let saved = repository.replace_build(id, build, now)?;
    dto(&saved, &snapshot)
}
/// A new identity with the same stored build and new timestamps. Without a proposed name the copy
/// is called `<name> (copy)`. A build that needs attention can be duplicated as it is.
pub fn duplicate(
    repository: &mut impl SavedNinjaBuildRepository,
    catalogue: &impl CatalogueRepository,
    id: SavedNinjaBuildId,
    name: Option<&str>,
    now: &str,
) -> AppResult<SavedNinjaBuildDto> {
    let snapshot = snapshot_of(catalogue)?;
    let source = repository
        .get_build(id)?
        .ok_or(UserDataError::BuildNotFound(id))?;
    let proposed = match name {
        Some(name) => normalize_name(name)?,
        None => {
            let suffix = " (copy)";
            let room = MAX_NAME_CHARS - suffix.chars().count();
            format!(
                "{}{suffix}",
                source
                    .name
                    .chars()
                    .take(room)
                    .collect::<String>()
                    .trim_end()
            )
        }
    };
    let saved = repository.duplicate_build(id, &proposed, now)?;
    dto(&saved, &snapshot)
}
pub fn delete(
    repository: &mut impl SavedNinjaBuildRepository,
    id: SavedNinjaBuildId,
) -> AppResult<()> {
    repository.delete_build(id)
}
/// The build to copy into the Ninja Builder's draft. Refused (`BuildNeedsAttention`) unless every
/// stored reference can be reproduced; it is returned exactly as stored and never writes.
pub fn load(
    repository: &impl SavedNinjaBuildRepository,
    catalogue: &impl CatalogueRepository,
    id: SavedNinjaBuildId,
) -> AppResult<ManualNinjaBuild> {
    let snapshot = snapshot_of(catalogue)?;
    let saved = repository
        .get_build(id)?
        .ok_or(UserDataError::BuildNotFound(id))?;
    let problems = blocking(&issues_of(&saved.build, &snapshot)?);
    if problems.is_empty() {
        Ok(saved.build)
    } else {
        Err(UserDataError::BuildNeedsAttention(problems).into())
    }
}
