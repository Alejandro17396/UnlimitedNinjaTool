//! Saved Formations use cases (M11): the Formation Builder's documents.
//!
//! A Saved Formation is a user-owned COPY of a `ManualFormation`: every member keeps its identity
//! and position and its complete `ManualNinjaBuild` BY VALUE. It is never a link to a Saved Ninja
//! Build, a Saved Loadout or a catalogue row, and never a result: loading returns the stored
//! Formation unchanged and `evaluate` evaluates it like any hand-made draft. Rust checks every
//! stored reference and the composition against the CURRENT catalogue with the same functions the
//! workspace uses; nothing is coerced (an awakening never falls back to BASE, a missing piece or
//! Ninja is never replaced) and a Formation that cannot be reproduced is kept as stored.
//!
//! The operations take one catalogue snapshot: they never lock the catalogue.
use crate::{
    AppResult,
    catalogue::*,
    formation::{FormationIssueDto, blocking_messages, formation_issues},
    ninja_build::{awakening_label, code_of, portrait_of},
    saved_ninja_builds::{SavedNinjaDto, SavedPartDto, ninja_in, part},
    user_data::*,
};
use domain::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct SavedFormationMemberDto {
    pub member_id: u64,
    pub position: usize,
    pub ninja: SavedNinjaDto,
    pub equipment: SavedPartDto,
    pub accessories: SavedPartDto,
}
#[derive(Debug, Clone, Serialize)]
pub struct SavedFormationDto {
    pub id: i64,
    /// Always `formation`.
    pub kind: &'static str,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    /// `READY` or `NEEDS_ATTENTION`.
    pub status: &'static str,
    /// False when a stored reference cannot be reproduced (an unknown Ninja, awakening, set, piece
    /// or stage) or the composition breaks the rules with the roles of the current catalogue. An
    /// incompatible weapon does not block loading: the workspace reproduces it and reports it.
    pub can_apply: bool,
    pub issue_count: usize,
    pub issues: Vec<FormationIssueDto>,
    pub member_count: usize,
    pub members: Vec<SavedFormationMemberDto>,
}

fn dto(saved: &SavedFormation, snapshot: &CatalogueSnapshot) -> AppResult<SavedFormationDto> {
    let issues = formation_issues(snapshot, &saved.formation)?;
    let members = saved
        .formation
        .members_in_order()
        .map(|(position, m)| {
            let profile = &m.build.profile;
            let ninja = ninja_in(snapshot, &profile.character_id);
            SavedFormationMemberDto {
                member_id: m.member_id.0,
                position,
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
                equipment: part(&m.build.equipment, snapshot),
                accessories: part(&m.build.accessories, snapshot),
            }
        })
        .collect::<Vec<_>>();
    Ok(SavedFormationDto {
        id: saved.id.0,
        kind: "formation",
        name: saved.name.clone(),
        created_at: saved.created_at.clone(),
        updated_at: saved.updated_at.clone(),
        status: if issues.is_empty() {
            "READY"
        } else {
            "NEEDS_ATTENTION"
        },
        can_apply: blocking_messages(&issues).is_empty(),
        issue_count: issues.len(),
        issues,
        member_count: members.len(),
        members,
    })
}
/// A Formation the catalogue cannot reproduce is never written by Save, Save As or Update.
fn ensure_reproducible(formation: &ManualFormation, snapshot: &CatalogueSnapshot) -> AppResult<()> {
    ensure_storable(formation)?;
    let problems = blocking_messages(&formation_issues(snapshot, formation)?);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(UserDataError::InvalidFormation(problems).into())
    }
}

/// Every saved Formation, newest update first, optionally narrowed by a case-insensitive search
/// over its name and the names of its Ninjas. Listing validates against the current catalogue and
/// never writes.
pub fn list(
    repository: &impl SavedFormationRepository,
    snapshot: &CatalogueSnapshot,
    query: Option<&str>,
) -> AppResult<Vec<SavedFormationDto>> {
    let needle = query.map(|q| q.trim().to_lowercase()).unwrap_or_default();
    repository
        .list_formations()?
        .iter()
        .map(|saved| dto(saved, snapshot))
        .filter(|built| match built {
            Ok(b) => {
                needle.is_empty()
                    || b.name.to_lowercase().contains(&needle)
                    || b.members.iter().any(|m| {
                        m.ninja
                            .name
                            .as_deref()
                            .is_some_and(|n| n.to_lowercase().contains(&needle))
                    })
            }
            Err(_) => true,
        })
        .collect()
}
pub fn get(
    repository: &impl SavedFormationRepository,
    snapshot: &CatalogueSnapshot,
    id: SavedFormationId,
) -> AppResult<SavedFormationDto> {
    let saved = repository
        .get_formation(id)?
        .ok_or(UserDataError::FormationNotFound(id))?;
    dto(&saved, snapshot)
}
/// "Save" of a new document and "Save As": always a NEW saved Formation.
pub fn create(
    repository: &mut impl SavedFormationRepository,
    snapshot: &CatalogueSnapshot,
    name: &str,
    formation: &ManualFormation,
    now: &str,
) -> AppResult<SavedFormationDto> {
    let name = normalize_name(name)?;
    ensure_reproducible(formation, snapshot)?;
    let saved = repository.create_formation(&name, formation, now)?;
    dto(&saved, snapshot)
}
/// Renaming changes `updated_at` and nothing else; it never evaluates anything.
pub fn rename(
    repository: &mut impl SavedFormationRepository,
    snapshot: &CatalogueSnapshot,
    id: SavedFormationId,
    name: &str,
    now: &str,
) -> AppResult<SavedFormationDto> {
    let name = normalize_name(name)?;
    let saved = repository.rename_formation(id, &name, now)?;
    dto(&saved, snapshot)
}
/// "Save" of a loaded document: replaces the stored Formation of THAT identity. A document whose
/// saved row no longer exists is never silently created again: this fails with `FormationNotFound`
/// and "Save As" is the explicit way to create.
pub fn update(
    repository: &mut impl SavedFormationRepository,
    snapshot: &CatalogueSnapshot,
    id: SavedFormationId,
    formation: &ManualFormation,
    now: &str,
) -> AppResult<SavedFormationDto> {
    ensure_reproducible(formation, snapshot)?;
    let saved = repository.replace_formation(id, formation, now)?;
    dto(&saved, snapshot)
}
/// A new identity with the same stored members and new timestamps. Without a proposed name the
/// copy is called `<name> (copy)`. A Formation that needs attention can be duplicated as it is.
pub fn duplicate(
    repository: &mut impl SavedFormationRepository,
    snapshot: &CatalogueSnapshot,
    id: SavedFormationId,
    name: Option<&str>,
    now: &str,
) -> AppResult<SavedFormationDto> {
    let source = repository
        .get_formation(id)?
        .ok_or(UserDataError::FormationNotFound(id))?;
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
    let saved = repository.duplicate_formation(id, &proposed, now)?;
    dto(&saved, snapshot)
}
/// Deleting touches only the Formation's own rows: never a Saved Ninja Build, a Saved Loadout or
/// a draft that was loaded from it.
pub fn delete(
    repository: &mut impl SavedFormationRepository,
    id: SavedFormationId,
) -> AppResult<()> {
    repository.delete_formation(id)
}
/// The Formation to copy into the workspace. Refused (`FormationNeedsAttention`) unless every
/// stored reference and the composition can be reproduced with the current catalogue; it is
/// returned exactly as stored and never writes. The identities of its members are kept.
pub fn load(
    repository: &impl SavedFormationRepository,
    snapshot: &CatalogueSnapshot,
    id: SavedFormationId,
) -> AppResult<ManualFormation> {
    let saved = repository
        .get_formation(id)?
        .ok_or(UserDataError::FormationNotFound(id))?;
    let problems = blocking_messages(&formation_issues(snapshot, &saved.formation)?);
    if problems.is_empty() {
        Ok(saved.formation.with_counter_after_members())
    } else {
        Err(UserDataError::FormationNeedsAttention(problems).into())
    }
}
