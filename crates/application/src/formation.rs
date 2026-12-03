//! Formation Builder use cases (M11): composing a Formation (add, replace, remove, move), and the
//! evaluation of all its members together.
//!
//! Everything mechanical is decided in `engine`: the composition rules, the actors, awakening
//! resolution, weapon compatibility, stages, thresholds, pairs, targeting and effect eligibility.
//! This module presents those results and adds nothing to them: no value here is a final stat, and
//! every number, group and reason is Rust's. All the operations take ONE catalogue snapshot, so an
//! evaluation or a composition change is coherent with itself; they never write anything.
use crate::{
    AppResult,
    accessory_build::{self, family_label},
    catalogue::*,
    equipment_build::{self, ContributionDto, contribution, enum_text, stat_name},
    ninja_build::{
        AccessoryPartDto, BuildIssueDto, CodeDto, EquipmentPartDto, NinjaSectionDto, ReasonDto,
        UnresolvedStatDto, ability_label, attributes, awakening_label, code_of, ninja_of,
        portrait_of, reason_in, slot_issues, stage_dto,
    },
    presentation::{self, EffectRowDto, label},
    saved_loadouts::SavedKind,
    saved_ninja_builds::{INCOMPATIBLE_WEAPON, issues_of, ninja_in},
};
use domain::*;
use engine::{
    equipment_build::BuildSource,
    formation::{
        self as core, CompositionEntry, CompositionProblem, ContributionOrigin, FormationInput,
        FormationMemberInput,
    },
    ninja_build::{BuildIssue, ContributionSource},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A failure of a Formation operation that the caller can act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormationError {
    pub code: &'static str,
    pub message: String,
}
impl FormationError {
    fn invalid(message: impl Into<String>) -> Self {
        Self {
            code: "INVALID_FORMATION",
            message: message.into(),
        }
    }
    fn member_not_found(id: FormationMemberId) -> Self {
        Self {
            code: "MEMBER_NOT_FOUND",
            message: format!("The Formation has no member {id}"),
        }
    }
}
impl std::fmt::Display for FormationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for FormationError {}

/// Where the build of a new member comes from. The catalogue source creates the starting build
/// (Nature NONE, Awakening BASE, no Equipment, no Accessories) here, in one place; a build source
/// carries a complete `ManualNinjaBuild` that is COPIED (a Saved Ninja Build loaded by value).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
// A request value that lives for one call: boxing the build would only complicate every caller.
#[allow(clippy::large_enum_variant)]
pub enum MemberSource {
    Catalogue { character_id: ContentId },
    Build { build: ManualNinjaBuild },
}
fn starting_build(character_id: &ContentId) -> ManualNinjaBuild {
    ManualNinjaBuild {
        pvp: None,
        profile: ProfileNinja {
            opponent: None,
            character_id: character_id.clone(),
            nature: Nature::None,
            awakening_stage: Stage::default(),
        },
        equipment: ManualEquipmentLoadout::default(),
        accessories: ManualAccessoryLoadout::default(),
    }
}
impl MemberSource {
    fn build(&self) -> ManualNinjaBuild {
        match self {
            Self::Catalogue { character_id } => starting_build(character_id),
            Self::Build { build } => build.clone(),
        }
    }
}

/// One problem of a Formation. Composition problems name the members they involve; the others
/// belong to one member (and one slot) and are the Ninja Builder's own issues for that build.
#[derive(Debug, Clone, Serialize)]
pub struct FormationIssueDto {
    /// `FORMATION`, `NINJA`, `EQUIPMENT` or `ACCESSORY`.
    pub scope: &'static str,
    pub member_id: Option<u64>,
    /// The position (0-3) of that member.
    pub position: Option<usize>,
    /// Members a composition problem involves.
    pub member_ids: Vec<u64>,
    pub slot: Option<String>,
    /// `TOO_MANY_MEMBERS`, `ROLE_CAPACITY_EXCEEDED`, `DUPLICATE_CHARACTER`, `DUPLICATE_MEMBER_ID`,
    /// or a build issue (`UNKNOWN_NINJA`, `AWAKENING_UNAVAILABLE`, `INCOMPATIBLE_WEAPON`,
    /// `UNKNOWN_SET`, `UNKNOWN_PIECE`, `SLOT_MISMATCH`, `WEAPON_KIND_MISMATCH`,
    /// `STAGE_UNAVAILABLE`, `STATS_UNAVAILABLE`).
    pub code: String,
    pub message: String,
    /// Whether the issue stops the member or the Formation from being reproduced. An incompatible
    /// weapon is reported and kept, never blocking.
    pub blocking: bool,
}
fn member_issue(
    issue: BuildIssueDto,
    member_id: FormationMemberId,
    position: Option<usize>,
) -> FormationIssueDto {
    FormationIssueDto {
        scope: issue.scope,
        member_id: Some(member_id.0),
        position,
        member_ids: vec![],
        slot: issue.slot,
        blocking: issue.code != INCOMPATIBLE_WEAPON,
        code: issue.code,
        message: issue.message,
    }
}

fn entry_of(
    snapshot: &CatalogueSnapshot,
    member_id: FormationMemberId,
    build: &ManualNinjaBuild,
) -> CompositionEntry {
    CompositionEntry {
        member_id,
        character_id: build.profile.character_id.clone(),
        role: ninja_in(snapshot, &build.profile.character_id).map(|n| n.role),
    }
}
fn entries_of(snapshot: &CatalogueSnapshot, formation: &ManualFormation) -> Vec<CompositionEntry> {
    formation
        .members_in_order()
        .map(|(_, m)| entry_of(snapshot, m.member_id, &m.build))
        .collect()
}
fn ninja_name(snapshot: &CatalogueSnapshot, id: &ContentId) -> String {
    ninja_in(snapshot, id).map_or_else(|| id.0.clone(), |n| n.name.clone())
}
fn composition_issues(
    problems: &[CompositionProblem],
    names: &BTreeMap<FormationMemberId, String>,
) -> Vec<FormationIssueDto> {
    let name = |id: &FormationMemberId| names.get(id).cloned().unwrap_or_else(|| id.to_string());
    let issue =
        |code: &str, member_ids: Vec<FormationMemberId>, message: String| FormationIssueDto {
            scope: "FORMATION",
            member_id: None,
            position: None,
            member_ids: member_ids.iter().map(|id| id.0).collect(),
            slot: None,
            code: code.into(),
            message,
            blocking: true,
        };
    problems
        .iter()
        // An unknown Ninja is reported by its member, with the builds' own wording.
        .filter(|p| !matches!(p, CompositionProblem::UnknownNinja { .. }))
        .map(|p| match p {
            CompositionProblem::TooManyMembers { count, capacity } => issue(
                "TOO_MANY_MEMBERS",
                vec![],
                format!("A Formation has {capacity} editable positions and this would be {count} members"),
            ),
            CompositionProblem::RoleCapacityExceeded {
                role,
                count,
                capacity,
                member_ids,
            } => issue(
                "ROLE_CAPACITY_EXCEEDED",
                member_ids.clone(),
                format!(
                    "{} allows {capacity} in a Formation and this would be {count}: {}",
                    label(&enum_text(role)),
                    member_ids.iter().map(name).collect::<Vec<_>>().join(", ")
                ),
            ),
            CompositionProblem::DuplicateCharacter {
                character_id,
                member_ids,
            } => issue(
                "DUPLICATE_CHARACTER",
                member_ids.clone(),
                format!(
                    "{} is in the Formation more than once; a Ninja can appear only once, whatever its Nature, Awakening or gear",
                    member_ids
                        .first()
                        .map(name)
                        .unwrap_or_else(|| character_id.0.clone())
                ),
            ),
            CompositionProblem::DuplicateMemberId { member_id } => issue(
                "DUPLICATE_MEMBER_ID",
                vec![*member_id],
                format!("Member identity {member_id} is used more than once"),
            ),
            CompositionProblem::UnknownNinja { .. } => unreachable!("filtered above"),
        })
        .collect()
}
fn names_of(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
) -> BTreeMap<FormationMemberId, String> {
    formation
        .members_in_order()
        .map(|(_, m)| {
            (
                m.member_id,
                ninja_name(snapshot, &m.build.profile.character_id),
            )
        })
        .collect()
}

/// Everything the current catalogue says against the Formation: its composition and, member by
/// member, the Ninja Builder's own issues (an unknown Ninja or awakening, an incompatible weapon,
/// stale selections). A partial Formation, a partial loadout and the empty workspace raise none.
pub fn formation_issues(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
) -> AppResult<Vec<FormationIssueDto>> {
    if formation
        .members_in_order()
        .any(|(_, m)| m.member_id == MAIN_MEMBER_ID)
    {
        return Err(FormationError::invalid("Reserved Main identity").into());
    }
    let main = formation.main.member();
    main_template(&main)?;
    selected_main_skill(&formation.main)?;
    let mut issues = composition_issues(
        &core::check_composition(&entries_of(snapshot, formation)),
        &names_of(snapshot, formation),
    );
    for (position, member) in formation.members_in_order() {
        for issue in issues_of(&member.build, snapshot)? {
            issues.push(member_issue(issue, member.member_id, Some(position)));
        }
    }
    for issue in slot_issues("EQUIPMENT", &formation.main.equipment.describe(snapshot))
        .into_iter()
        .chain(slot_issues(
            "ACCESSORY",
            &formation.main.accessories.describe(snapshot),
        ))
    {
        issues.push(member_issue(issue, MAIN_MEMBER_ID, None));
    }
    Ok(issues)
}
/// The reasons that stop a Formation from being reproduced or evaluated.
pub fn blocking_messages(issues: &[FormationIssueDto]) -> Vec<String> {
    issues
        .iter()
        .filter(|i| i.blocking)
        .map(|i| i.message.clone())
        .collect()
}

// ---- Composition: add, replace, remove, move.

/// A member that could leave so that an incoming Ninja fits.
#[derive(Debug, Clone, Serialize)]
pub struct ReplaceCandidateDto {
    pub member_id: u64,
    pub position: usize,
    pub character_id: String,
    pub name: String,
    pub portrait_id: Option<String>,
    pub role: Option<CodeDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ChangeOutcomeDto {
    /// `ACCEPTED`, `UNCHANGED` (a replacement that would change nothing) or `REJECTED`.
    pub status: &'static str,
    /// The Formation after the change; present unless it was rejected.
    pub formation: Option<ManualFormation>,
    /// The member that was added or put in place.
    pub member_id: Option<u64>,
    /// Why it was rejected; the Formation is then exactly as it was.
    pub issues: Vec<FormationIssueDto>,
    /// Members whose replacement would make the incoming Ninja valid. A suggestion only: nothing
    /// is removed until the user chooses one.
    pub replace_candidates: Vec<ReplaceCandidateDto>,
}
fn rejected(issues: Vec<FormationIssueDto>) -> ChangeOutcomeDto {
    ChangeOutcomeDto {
        status: "REJECTED",
        formation: None,
        member_id: None,
        issues,
        replace_candidates: vec![],
    }
}
fn accepted(formation: ManualFormation, member_id: FormationMemberId) -> ChangeOutcomeDto {
    ChangeOutcomeDto {
        status: "ACCEPTED",
        formation: Some(formation),
        member_id: Some(member_id.0),
        issues: vec![],
        replace_candidates: vec![],
    }
}
/// The incoming build must be reproducible against the catalogue (nothing is coerced); an
/// incompatible weapon is kept and reported like everywhere else.
fn incoming_problems(
    snapshot: &CatalogueSnapshot,
    build: &ManualNinjaBuild,
) -> AppResult<Vec<FormationIssueDto>> {
    Ok(issues_of(build, snapshot)?
        .into_iter()
        .filter(|i| i.code != INCOMPATIBLE_WEAPON)
        .map(|i| FormationIssueDto {
            scope: i.scope,
            member_id: None,
            position: None,
            member_ids: vec![],
            slot: i.slot,
            code: i.code,
            message: i.message,
            blocking: true,
        })
        .collect())
}

/// Adds a member in the first free position. When the Formation cannot take it, the Formation is
/// left untouched and the answer says why and which members could leave for it to fit.
pub fn add_member(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
    source: &MemberSource,
) -> AppResult<ChangeOutcomeDto> {
    let build = source.build();
    let problems = incoming_problems(snapshot, &build)?;
    if !problems.is_empty() {
        return Ok(rejected(problems));
    }
    let mut next = formation.clone();
    let id = next.issue_member_id();
    let candidate = entry_of(snapshot, id, &build);
    let mut names = names_of(snapshot, formation);
    names.insert(id, ninja_name(snapshot, &build.profile.character_id));

    let mut entries = entries_of(snapshot, formation);
    entries.push(candidate.clone());
    let composition = core::check_composition(&entries);
    let free = formation.members.iter().position(Option::is_none);
    if composition.is_empty()
        && let Some(slot) = free
    {
        next.members[slot] = Some(FormationMember {
            member_id: id,
            build,
        });
        return Ok(accepted(next, id));
    }
    let mut outcome = rejected(composition_issues(&composition, &names));
    // Who could leave: the Formation without that member plus the incoming Ninja, judged by the
    // same validation, never an intermediate state with both.
    for (position, member) in formation.members_in_order() {
        let mut entries: Vec<_> = entries_of(snapshot, formation)
            .into_iter()
            .filter(|e| e.member_id != member.member_id)
            .collect();
        entries.push(candidate.clone());
        if core::check_composition(&entries).is_empty() {
            let ninja = ninja_in(snapshot, &member.build.profile.character_id);
            outcome.replace_candidates.push(ReplaceCandidateDto {
                member_id: member.member_id.0,
                position,
                character_id: member.build.profile.character_id.0.clone(),
                name: ninja_name(snapshot, &member.build.profile.character_id),
                portrait_id: ninja.and_then(|n| portrait_of(snapshot, &n.id)),
                role: ninja.map(|n| code_of(&n.role)),
            });
        }
    }
    Ok(outcome)
}
/// Replaces a member's whole build with a new instance (a new identity) in the same position. The
/// result is validated as the Formation without the retired member plus the new one. A replacement
/// by exactly the same build changes nothing.
pub fn replace_member(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
    member_id: FormationMemberId,
    source: &MemberSource,
) -> AppResult<ChangeOutcomeDto> {
    let position = formation
        .position_of(member_id)
        .ok_or_else(|| FormationError::member_not_found(member_id))?;
    let build = source.build();
    let problems = incoming_problems(snapshot, &build)?;
    if !problems.is_empty() {
        return Ok(rejected(problems));
    }
    let current = formation.members[position]
        .as_ref()
        .expect("position_of found the member");
    if current.build == build {
        return Ok(ChangeOutcomeDto {
            status: "UNCHANGED",
            formation: Some(formation.clone()),
            member_id: Some(member_id.0),
            issues: vec![],
            replace_candidates: vec![],
        });
    }
    let mut next = formation.clone();
    let id = next.issue_member_id();
    let mut entries: Vec<_> = entries_of(snapshot, formation)
        .into_iter()
        .filter(|e| e.member_id != member_id)
        .collect();
    entries.push(entry_of(snapshot, id, &build));
    let composition = core::check_composition(&entries);
    if !composition.is_empty() {
        let mut names = names_of(snapshot, formation);
        names.insert(id, ninja_name(snapshot, &build.profile.character_id));
        return Ok(rejected(composition_issues(&composition, &names)));
    }
    next.members[position] = Some(FormationMember {
        member_id: id,
        build,
    });
    Ok(accepted(next, id))
}
/// Empties a member's position. Removing never depends on a rule; protecting its configuration is
/// the caller's job.
pub fn remove_member(
    formation: &ManualFormation,
    member_id: FormationMemberId,
) -> AppResult<ChangeOutcomeDto> {
    let position = formation
        .position_of(member_id)
        .ok_or_else(|| FormationError::member_not_found(member_id))?;
    let mut next = formation.clone();
    next.members[position] = None;
    Ok(accepted(next, member_id))
}
/// Moves a member to another position (swapping with whoever is there). Position is order and
/// presentation, never a mechanical position: the evaluation is unchanged.
pub fn move_member(
    formation: &ManualFormation,
    member_id: FormationMemberId,
    to: usize,
) -> AppResult<ChangeOutcomeDto> {
    let from = formation
        .position_of(member_id)
        .ok_or_else(|| FormationError::member_not_found(member_id))?;
    if to >= FORMATION_MEMBER_SLOTS {
        return Err(FormationError::invalid(format!("Position {to} does not exist")).into());
    }
    let mut next = formation.clone();
    next.members.swap(from, to);
    Ok(accepted(next, member_id))
}

// ---- Evaluation.

/// A contribution received by a member, with who produced it.
#[derive(Debug, Serialize)]
pub struct FormationContributionDto {
    #[serde(flatten)]
    pub row: ContributionDto,
    /// `NINJA`, `EQUIPMENT` or `ACCESSORY`.
    pub origin: &'static str,
    /// The engine's provenance, unchanged: Ninja ability and effect, or the set, stage, piece,
    /// threshold or pair of the builders.
    pub provenance: ContributionSource,
    pub source_member_id: u64,
    pub source_member_name: String,
    pub recipient_member_id: u64,
    /// `OWN` (the member's own Ninja, Equipment or Accessories) or `FORMATION` (an ally's).
    pub scope: &'static str,
    /// The piece behind this row has an issue (for example an incompatible weapon).
    pub flagged: bool,
}
/// The part of one summary row that one source contributes.
#[derive(Debug, Serialize)]
pub struct SummaryGroupDto {
    pub source_member_id: u64,
    pub source_member_name: String,
    pub own: bool,
    /// `NINJA`, `EQUIPMENT` or `ACCESSORY`.
    pub origin: &'static str,
    /// Formatted like the row.
    pub value: String,
    /// Positions in the member's `ledger`.
    pub ledger_indices: Vec<usize>,
}
#[derive(Debug, Serialize)]
pub struct FormationSummaryDto {
    #[serde(flatten)]
    pub row: ContributionDto,
    /// Positions in the member's `ledger`.
    pub ledger_indices: Vec<usize>,
    pub groups: Vec<SummaryGroupDto>,
}
/// A pending effect of the Formation: not (or not entirely) applied statically.
#[derive(Debug, Serialize)]
pub struct FormationPendingDto {
    /// Identity in the Formation's registry; every member that refers to it refers to this entry.
    pub id: usize,
    pub source_member_id: u64,
    pub source_member_name: String,
    pub origin: &'static str,
    pub provenance: ContributionSource,
    pub source: String,
    pub support: CalculationSupport,
    pub timing: String,
    pub reasons: Vec<ReasonDto>,
    pub rows: Vec<EffectRowDto>,
}
#[derive(Debug, Serialize)]
pub struct FormationImmunityDto {
    pub mechanic_id: String,
    pub mechanic: String,
    pub value: Option<f64>,
    pub source: String,
    pub origin: &'static str,
    pub provenance: ContributionSource,
    pub source_member_id: u64,
    pub source_member_name: String,
    pub recipient_member_id: u64,
    pub scope: &'static str,
}
/// Additive personal bonuses already included in a measured PvP card. Shared auras are
/// evaluated at battle entry, even when the wearer is among their recipients.
fn card_bonuses(member: &core::MemberEvaluation) -> BTreeMap<String, [i64; 2]> {
    let ninja = member.ninja.iter().flat_map(|n| n.ledger.iter())
        .map(|r| (&r.entry, r.shared_scope));
    let gear = member.equipment.iter().flat_map(|e| e.ledger.iter())
        .chain(member.accessories.iter().flat_map(|a| a.ledger.iter()))
        .map(|r| (&r.entry, r.shared_scope));
    let mut totals = BTreeMap::new();
    for (entry, shared) in ninja.chain(gear) {
        if shared || entry.actor_id != member.actor.actor_id { continue; }
        let stat = match entry.stat_id.0.trim_start_matches("stat:") {
            "crit_resistance" => "counter_rate",
            s @ ("damage_rate" | "avoid_injury" | "aid_rate" | "crit_rate" |
                "counter_rate" | "punch_rate" | "control_resistance") => s,
            _ => continue,
        };
        let points = match entry.operation {
            Operation::AddPercentPoints => entry.value,
            Operation::ReducePercentPoints => -entry.value.abs(),
            _ => continue,
        };
        let uncapped = entry.cap_policy == Some(CapPolicy::CanExceedCap);
        totals.entry(format!("{stat}_bps")).or_insert([0, 0])[usize::from(uncapped)]
            += (points * 100.0).round() as i64;
    }
    totals
}
#[derive(Debug, Serialize)]
pub struct FormationMemberDto {
    pub card_bonuses: BTreeMap<String, [i64; 2]>,
    pub combat_program: engine::scenario::Program,
    pub defensive_equivalences: Vec<crate::ninja_build::DefensiveEquivalenceDto>,
    pub member_id: u64,
    pub position: usize,
    /// `VALID` or `NEEDS_ATTENTION`.
    pub status: &'static str,
    pub issues: Vec<BuildIssueDto>,
    pub ninja: NinjaSectionDto,
    /// The member's own Equipment (slots, previews, active bonuses).
    pub equipment: EquipmentPartDto,
    pub accessories: AccessoryPartDto,
    /// The Static Summary rule over what the member receives, split by source.
    pub summary: Vec<FormationSummaryDto>,
    /// What the member receives, in the order `ledger_indices` refer to.
    pub ledger: Vec<FormationContributionDto>,
    pub immunities: Vec<FormationImmunityDto>,
    /// Registry ids of the member's own pending effects.
    pub own_pending: Vec<usize>,
    /// Registry ids of pending effects of other members aimed at allies whose selector matches
    /// this member. Pending: nothing says this member receives them.
    pub ally_pending: Vec<usize>,
    pub unresolved_stats: Vec<UnresolvedStatDto>,
    pub warnings: Vec<String>,
    /// The engine's own result for this member as a recipient and as a source. It is large and
    /// only read in Technical, so an evaluation leaves it out (`inspect` produces it on demand).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub technical: Option<serde_json::Value>,
}
#[derive(Debug, Serialize)]
pub struct FormationEvaluationDto {
    /// `VALID` or `NEEDS_ATTENTION`. A partial Formation is valid; an issue is not.
    pub status: &'static str,
    pub issues: Vec<FormationIssueDto>,
    /// In position order.
    pub members: Vec<FormationMemberDto>,
    /// Every pending effect of the Formation, once.
    pub pending: Vec<FormationPendingDto>,
    pub warnings: Vec<String>,
}

fn gear_label(source: &BuildSource, sets: &BTreeMap<&ContentId, &str>) -> String {
    let set = sets
        .get(&source.set_id)
        .map_or_else(|| source.set_id.0.clone(), |n| (*n).to_owned());
    let part = if let Some(pair) = &source.pair {
        format!("{} pair", family_label(pair))
    } else if let Some(n) = source.threshold {
        format!("{n}-piece bonus")
    } else {
        "piece".into()
    };
    format!("{set} {} {part}", source.stage.0)
}

/// Evaluates every member of the Formation together. A Formation that breaks its composition
/// rules or names an unknown Ninja is refused (`FormationError`), never evaluated partially; a
/// loadout the catalogue cannot reproduce is reported and left out, never corrected.
pub fn evaluate(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
) -> AppResult<FormationEvaluationDto> {
    evaluate_with(snapshot, formation, None)
}
pub use engine::hit::{BattleOptions, HitReport, TrialHit};
pub use engine::opening::OpeningSpeed;

fn main_template(member: &FormationMember) -> AppResult<&'static NinjaDefinition> {
    main_definition(&member.build.profile.character_id)
        .ok_or_else(|| FormationError::invalid("Unknown Main talent").into())
}

fn selected_main_skill(build: &MainBuild) -> AppResult<Option<&'static Skill>> {
    build
        .skill
        .as_deref()
        .map(|id| {
            main_skill(id).ok_or_else(|| FormationError::invalid("Unknown Main skill").into())
        })
        .transpose()
}

/// The catalogue template is shared. Each formation supplies its own display name.
struct MainParticipant {
    member: FormationMember,
    ninja: NinjaDefinition,
}
impl MainParticipant {
    fn new(build: &MainBuild) -> AppResult<Self> {
        let member = build.member();
        let mut ninja = main_template(&member)?.clone();
        if let Some(skill) = selected_main_skill(build)? {
            ninja.skills.push(skill.clone());
        }
        if !build.name.trim().is_empty() {
            ninja.name = build.name.trim().to_owned();
        }
        Ok(Self { member, ninja })
    }

    fn definition<'a>(
        &'a self,
        catalogue: &'a CatalogueSnapshot,
        member: &FormationMember,
    ) -> AppResult<&'a NinjaDefinition> {
        if member.member_id == MAIN_MEMBER_ID {
            Ok(&self.ninja)
        } else {
            ninja_of(catalogue, &member.build.profile.character_id)
        }
    }
}

/// Evaluate both teams in one opening context; saved identities are local to each formation.
pub fn opening_order(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
    opponent: Option<&ManualFormation>,
) -> AppResult<Vec<OpeningSpeed>> {
    let own_main = MainParticipant::new(&formation.main)?;
    let rival_main = opponent
        .map(|f| MainParticipant::new(&f.main))
        .transpose()?;
    Ok(engine::opening::opening_order(&opening_members(
        snapshot,
        (formation, &own_main),
        opponent.zip(rival_main.as_ref()),
    )?)?)
}

fn opening_members<'a>(
    snapshot: &'a CatalogueSnapshot,
    formation: (&'a ManualFormation, &'a MainParticipant),
    opponent: Option<(&'a ManualFormation, &'a MainParticipant)>,
) -> AppResult<Vec<engine::opening::OpeningMember<'a>>> {
    let mut members = Vec::new();
    for (team, rival) in [(Some(formation), false), (opponent, true)] {
        let Some((team, main)) = team else { continue };
        let issues = blocking_messages(&formation_issues(snapshot, team)?);
        if !issues.is_empty() {
            return Err(FormationError::invalid(issues.join("; ")).into());
        }
        for (_, member) in team
            .members_in_order()
            .chain(std::iter::once((FORMATION_MEMBER_SLOTS, &main.member)))
        {
            members.push(engine::opening::OpeningMember {
                member,
                ninja: main.definition(snapshot, member)?,
                rival,
            });
        }
    }
    Ok(members)
}

pub fn preview_hit(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
    opponent: &ManualFormation,
    attacker: FormationMemberId,
    rival: bool,
    trial: Option<engine::hit::TrialHit>,
    hp: BTreeMap<FormationMemberId, u64>,
    battle: Option<BattleOptions>,
) -> AppResult<engine::hit::HitReport> {
    let mut battle = battle;
    for (side, team) in [formation, opponent].into_iter().enumerate() {
        for (&nature, &level) in &team.chakra_levels.0 {
            battle.get_or_insert_with(BattleOptions::default).levels[side]
                .entry(nature).or_insert(level);
        }
    }
    let own_main = MainParticipant::new(&formation.main)?;
    let rival_main = MainParticipant::new(&opponent.main)?;
    let mut members = opening_members(
        snapshot,
        (formation, &own_main),
        Some((opponent, &rival_main)),
    )?;
    if battle.as_ref().is_some_and(|options| options.solo) {
        members.retain(|m| m.rival == rival);
    }
    let context = engine::hit::HitContext {
        members: &members,
        equipment: &equipment_build::equipment_sets(snapshot),
        accessories: &accessory_build::sets(snapshot),
        stats: &snapshot.stats,
    };
    Ok(engine::hit::preview_with_options(
        &context,
        attacker,
        rival,
        trial,
        &hp,
        battle.as_ref(),
    )?)
}

/// The engine's own result for one member, as read in Technical. It evaluates the Formation again
/// (nothing is cached) and returns what an evaluation leaves out.
pub fn inspect(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
    member_id: FormationMemberId,
) -> AppResult<serde_json::Value> {
    evaluate_with(snapshot, formation, Some(member_id))?
        .members
        .into_iter()
        .find(|m| m.member_id == member_id.0)
        .and_then(|m| m.technical)
        .ok_or_else(|| FormationError::member_not_found(member_id).into())
}
/// Canonical preparation for the Comparison Talents-only scope. The caller supplies the
/// copied recipe with known-empty excluded loadouts; no catalogue definition is rewritten.
pub(crate) fn evaluate_talents_raw(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
) -> AppResult<core::FormationEvaluation> {
    let inputs: Vec<FormationMemberInput<'_>> = formation
        .members_in_order()
        .map(|(_, m)| {
            Ok(FormationMemberInput {
                member_id: m.member_id,
                ninja: ninja_of(snapshot, &m.build.profile.character_id)?,
                profile: &m.build.profile,
                equipment: Some(&m.build.equipment),
                accessories: Some(&m.build.accessories),
            })
        })
        .collect::<AppResult<_>>()?;
    Ok(core::evaluate_formation(&FormationInput {
        members: &inputs,
        equipment_sets: &[],
        accessory_sets: &[],
        stats: &snapshot.stats,
    })?)
}
fn evaluate_with(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
    technical_of: Option<FormationMemberId>,
) -> AppResult<FormationEvaluationDto> {
    let issues = formation_issues(snapshot, formation)?;
    let refused: Vec<String> = issues
        .iter()
        .filter(|i| i.scope == "FORMATION" || i.code == "UNKNOWN_NINJA")
        .map(|i| i.message.clone())
        .collect();
    if !refused.is_empty() {
        return Err(FormationError::invalid(refused.join("; ")).into());
    }
    let stats = &snapshot.stats;
    let equipment_sets = equipment_build::equipment_sets(snapshot);
    let accessory_sets = accessory_build::sets(snapshot);

    struct Prepared<'a> {
        member: &'a FormationMember,
        position: usize,
        ninja: &'a NinjaDefinition,
        equipment_described: crate::saved_loadouts::Described,
        accessory_described: crate::saved_loadouts::Described,
        equipment_issues: Vec<BuildIssueDto>,
        accessory_issues: Vec<BuildIssueDto>,
    }
    let main = MainParticipant::new(&formation.main)?;
    let mut prepared = vec![];
    for (position, member) in formation
        .members_in_order()
        .chain(std::iter::once((FORMATION_MEMBER_SLOTS, &main.member)))
    {
        let equipment_described = member.build.equipment.describe(snapshot);
        let accessory_described = member.build.accessories.describe(snapshot);
        prepared.push(Prepared {
            member,
            position,
            ninja: main.definition(snapshot, member)?,
            equipment_issues: slot_issues("EQUIPMENT", &equipment_described),
            accessory_issues: slot_issues("ACCESSORY", &accessory_described),
            equipment_described,
            accessory_described,
        });
    }
    let inputs: Vec<FormationMemberInput<'_>> = prepared
        .iter()
        .map(|p| FormationMemberInput {
            member_id: p.member.member_id,
            ninja: p.ninja,
            profile: &p.member.build.profile,
            equipment: p
                .equipment_issues
                .is_empty()
                .then_some(&p.member.build.equipment),
            accessories: p
                .accessory_issues
                .is_empty()
                .then_some(&p.member.build.accessories),
        })
        .collect();
    let raw = core::evaluate_formation(&FormationInput {
        members: &inputs,
        equipment_sets: &equipment_sets,
        accessory_sets: &accessory_sets,
        stats,
    })?;

    // Presentation. The catalogue's piece options are built once for the whole Formation.
    let equipment_options = if inputs.iter().any(|i| i.equipment.is_some()) {
        equipment_build::options(snapshot)?
    } else {
        vec![]
    };
    let accessory_options = if inputs.iter().any(|i| i.accessories.is_some()) {
        accessory_build::options(snapshot)?
    } else {
        vec![]
    };
    let name_of: BTreeMap<FormationMemberId, &str> = prepared
        .iter()
        .map(|p| (p.member.member_id, p.ninja.name.as_str()))
        .collect();
    let ninja_of_member: BTreeMap<FormationMemberId, &NinjaDefinition> = prepared
        .iter()
        .map(|p| (p.member.member_id, p.ninja))
        .collect();
    let equipment_names: BTreeMap<&ContentId, &str> = equipment_sets
        .iter()
        .map(|d| (&d.id, d.name.as_str()))
        .collect();
    let accessory_names: BTreeMap<&ContentId, &str> = accessory_sets
        .iter()
        .map(|d| (&d.id, d.name.as_str()))
        .collect();

    // The rows of each source in the engine's order: Ninja, then Equipment, then Accessories.
    let mut rows: Vec<ContributionDto> = vec![];
    let mut pending: Vec<FormationPendingDto> = vec![];
    let mut own_gear: BTreeMap<
        FormationMemberId,
        (
            Option<equipment_build::EquipmentBuildDto>,
            Option<accessory_build::AccessoryBuildDto>,
        ),
    > = BTreeMap::new();
    let pending_of = |id: usize,
                      member_id: FormationMemberId,
                      origin: &'static str,
                      provenance: &ContributionSource,
                      source: String,
                      support: CalculationSupport,
                      timing: String,
                      reasons: &[String],
                      rows: Vec<EffectRowDto>| FormationPendingDto {
        id,
        source_member_id: member_id.0,
        source_member_name: name_of[&member_id].to_owned(),
        origin,
        provenance: provenance.clone(),
        source,
        support,
        timing,
        reasons: reasons.iter().map(|r| reason_in(r, true)).collect(),
        rows,
    };
    for (p, m) in prepared.iter().zip(&raw.members) {
        let ninja = p.ninja;
        let mut eq_dto = None;
        let mut acc_dto = None;
        if let Some(n) = &m.ninja {
            for c in &n.ledger {
                let ContributionSource::Ninja(provenance) = &c.source else {
                    unreachable!("a Ninja ledger holds Ninja contributions")
                };
                rows.push(contribution(
                    String::new(),
                    &c.entry.stat_id,
                    c.entry.operation,
                    c.entry.value,
                    (c.entry.cap_policy, &c.entry.stacking_rule),
                    format!(
                        "{} · {}",
                        ninja.name,
                        ability_label(&provenance.ability, ninja)
                    ),
                    stats,
                ));
            }
        }
        if let Some(e) = &m.equipment {
            let dto = equipment_build::build_dto_with(
                snapshot,
                &equipment_sets,
                &equipment_options,
                &p.member.build.equipment,
                e.clone(),
            )?;
            rows.extend(dto.ledger.iter().cloned());
            eq_dto = Some(dto);
        }
        if let Some(a) = &m.accessories {
            let dto = accessory_build::build_dto_with(
                snapshot,
                &accessory_sets,
                &accessory_options,
                &p.member.build.accessories,
                a.clone(),
            )?;
            rows.extend(dto.ledger.iter().cloned());
            acc_dto = Some(dto);
        }
        // Pending effects, registry ids in the engine's order.
        let first = pending.len();
        let mut next = first;
        let id_of = |next: &mut usize| {
            let id = *next;
            *next += 1;
            id
        };
        if let Some(n) = &m.ninja {
            for c in &n.conditional {
                let ContributionSource::Ninja(provenance) = &c.source else {
                    unreachable!("a Ninja conditional holds Ninja provenance")
                };
                let source = format!(
                    "{} · {}",
                    ninja.name,
                    ability_label(&provenance.ability, ninja)
                );
                pending.push(pending_of(
                    id_of(&mut next),
                    p.member.member_id,
                    "NINJA",
                    &c.source,
                    source.clone(),
                    c.effect.calculation_support,
                    c.effect.resolution_timing.clone(),
                    &c.reasons,
                    presentation::rows(std::slice::from_ref(&c.effect), &source, stats)?,
                ));
            }
        }
        if let (Some(e), Some(dto)) = (&m.equipment, &eq_dto) {
            for (g, c) in e.conditional_effects.iter().zip(&dto.conditional_effects) {
                pending.push(pending_of(
                    id_of(&mut next),
                    p.member.member_id,
                    "EQUIPMENT",
                    &ContributionSource::Equipment(g.source.clone()),
                    c.source.clone(),
                    c.support,
                    c.timing.clone(),
                    &g.reason.split(", ").map(str::to_owned).collect::<Vec<_>>(),
                    c.rows.clone(),
                ));
            }
        }
        if let (Some(a), Some(dto)) = (&m.accessories, &acc_dto) {
            for (g, c) in a.conditional_effects.iter().zip(&dto.conditional_effects) {
                pending.push(pending_of(
                    id_of(&mut next),
                    p.member.member_id,
                    "ACCESSORY",
                    &ContributionSource::Accessory(g.source.clone()),
                    c.source.clone(),
                    c.support,
                    c.timing.clone(),
                    &g.reason.split(", ").map(str::to_owned).collect::<Vec<_>>(),
                    c.rows.clone(),
                ));
            }
        }
        own_gear.insert(p.member.member_id, (eq_dto, acc_dto));
    }
    debug_assert_eq!(rows.len(), raw.ledger.len());
    debug_assert_eq!(pending.len(), raw.conditional.len());

    let mut members = vec![];
    for (p, m) in prepared.into_iter().zip(&raw.members) {
        let ninja = p.ninja;
        let member_id = p.member.member_id;
        let build = &p.member.build;
        let mut member_issues: Vec<BuildIssueDto> = vec![];
        let mut flagged_weapon = None;
        for issue in &m.issues {
            match issue {
                BuildIssue::AwakeningUnavailable { stage } => member_issues.push(BuildIssueDto {
                    scope: "NINJA",
                    slot: None,
                    code: "AWAKENING_UNAVAILABLE".into(),
                    message: format!(
                        "{} is not an awakening stage of {}",
                        awakening_label(stage),
                        ninja.name
                    ),
                }),
                BuildIssue::IncompatibleWeapon(w) => {
                    flagged_weapon = Some(w);
                    member_issues.push(BuildIssueDto {
                        scope: "EQUIPMENT",
                        slot: Some("WEAPON".into()),
                        code: INCOMPATIBLE_WEAPON.into(),
                        message: crate::ninja_build::weapon_message(w.weapon_kind, w.combat_type),
                    });
                }
            }
        }
        member_issues.extend(p.equipment_issues);
        member_issues.extend(p.accessory_issues);

        let ledger: Vec<FormationContributionDto> = m
            .received
            .iter()
            .enumerate()
            .map(|(position, &g)| {
                let c = &raw.ledger[g];
                let mut row = rows[g].clone();
                row.id = position.to_string();
                let own = c.source_member_id == member_id;
                let flagged = match (&c.source, flagged_weapon) {
                    (ContributionSource::Equipment(s), Some(w)) => {
                        own && s.piece_id.as_ref() == Some(&w.piece_id) && s.set_id == w.set_id
                    }
                    _ => false,
                };
                FormationContributionDto {
                    row,
                    origin: origin_text(origin_code_of(&c.source)),
                    provenance: c.source.clone(),
                    source_member_id: c.source_member_id.0,
                    source_member_name: name_of[&c.source_member_id].to_owned(),
                    recipient_member_id: c.recipient_member_id.0,
                    scope: if own { "OWN" } else { "FORMATION" },
                    flagged,
                }
            })
            .collect();
        let summary: Vec<FormationSummaryDto> = m
            .summary
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let s = &r.summary;
                let meta = (s.cap_policy, &s.stacking_rule);
                let row = contribution(
                    i.to_string(),
                    &s.stat_id,
                    s.operation,
                    s.value,
                    meta,
                    format!("{} contributions", s.ledger_indices.len()),
                    stats,
                );
                FormationSummaryDto {
                    row,
                    ledger_indices: s.ledger_indices.clone(),
                    groups: r
                        .groups
                        .iter()
                        .map(|g| SummaryGroupDto {
                            source_member_id: g.source_member_id.0,
                            source_member_name: name_of[&g.source_member_id].to_owned(),
                            own: g.own,
                            origin: origin_text(g.origin),
                            value: contribution(
                                String::new(),
                                &s.stat_id,
                                s.operation,
                                g.value,
                                meta,
                                String::new(),
                                stats,
                            )
                            .value,
                            ledger_indices: g.ledger_indices.clone(),
                        })
                        .collect(),
                }
            })
            .collect();

        let mut attributes = attributes(ninja);
        for attribute in &mut attributes {
            attribute.contributions = summary
                .iter()
                .filter(|r| {
                    m.summary[r.row.id.parse::<usize>().unwrap_or(0)]
                        .summary
                        .stat_id
                        .0
                        == attribute.stat_id
                })
                .map(|r| r.row.clone())
                .collect();
        }
        let immunities = m
            .received_immunities
            .iter()
            .map(|&i| {
                let im = &raw.immunities[i];
                let source = match &im.source {
                    ContributionSource::Ninja(p) => {
                        let source_ninja = ninja_of_member[&im.source_member_id];
                        format!(
                            "{} · {}",
                            source_ninja.name,
                            ability_label(&p.ability, source_ninja)
                        )
                    }
                    ContributionSource::Equipment(s) => gear_label(s, &equipment_names),
                    ContributionSource::Accessory(s) => gear_label(s, &accessory_names),
                };
                FormationImmunityDto {
                    mechanic_id: im.mechanic_id.clone(),
                    mechanic: crate::presentation::immunity_label(&im.mechanic_id),
                    value: im.value,
                    source,
                    origin: origin_text(origin_code_of(&im.source)),
                    provenance: im.source.clone(),
                    source_member_id: im.source_member_id.0,
                    source_member_name: name_of[&im.source_member_id].to_owned(),
                    recipient_member_id: im.recipient_member_id.0,
                    scope: if im.source_member_id == member_id {
                        "OWN"
                    } else {
                        "FORMATION"
                    },
                }
            })
            .collect();
        let unresolved_stats = m
            .evaluation
            .final_stats
            .iter()
            .map(|s| UnresolvedStatDto {
                stat_id: s.stat_id.0.clone(),
                stat: stat_name(&s.stat_id, stats),
                reason: s.reason.clone(),
                explanation: if s.reason == "UNRESOLVED_FORMULA" {
                    "The formula that turns attributes into this stat is not known."
                } else {
                    "Combining every source into a final value is not implemented."
                },
            })
            .collect();

        let (eq_dto, acc_dto) = own_gear.remove(&member_id).unwrap_or_default();
        let mut equipment = EquipmentPartDto {
            equipped: build.equipment.occupied(),
            total: <ManualEquipmentLoadout as SavedLoadoutKind>::SLOT_COUNT,
            complete: build.equipment.occupied()
                == <ManualEquipmentLoadout as SavedLoadoutKind>::SLOT_COUNT,
            evaluated: eq_dto.is_some(),
            slots: p.equipment_described.slots,
            summary: p.equipment_described.summary,
            active_bonuses: vec![],
            previews: vec![],
        };
        if let Some(d) = eq_dto {
            equipment.active_bonuses = d.active_bonuses;
            equipment.previews = d.previews;
        }
        let mut accessories = AccessoryPartDto {
            equipped: build.accessories.occupied(),
            total: <ManualAccessoryLoadout as SavedLoadoutKind>::SLOT_COUNT,
            complete: build.accessories.occupied()
                == <ManualAccessoryLoadout as SavedLoadoutKind>::SLOT_COUNT,
            evaluated: acc_dto.is_some(),
            slots: p.accessory_described.slots,
            summary: p.accessory_described.summary,
            pairs: vec![],
            full_set: None,
            active_bonuses: vec![],
            previews: vec![],
        };
        if let Some(d) = acc_dto {
            accessories.pairs = d.pairs;
            accessories.full_set = Some(d.full_set);
            accessories.active_bonuses = d.active_bonuses;
            accessories.previews = d.previews;
        }
        let own_ninja_contributions = ledger
            .iter()
            .filter(|c| c.scope == "OWN" && c.origin == "NINJA")
            .count();
        members.push(FormationMemberDto {
            card_bonuses: card_bonuses(m),
            combat_program: engine::scenario::compile(ninja, m, &build.profile.awakening_stage, stats),
            defensive_equivalences: crate::ninja_build::defensive_equivalences(
                &raw.defensive_equivalences,
                &m.actor.actor_id,
                build.profile.opponent,
                snapshot,
            ),
            member_id: member_id.0,
            position: p.position,
            status: if member_issues.is_empty() {
                "VALID"
            } else {
                "NEEDS_ATTENTION"
            },
            issues: member_issues,
            ninja: NinjaSectionDto {
                character_id: ninja.id.0.clone(),
                name: ninja.name.clone(),
                portrait_id: portrait_of(snapshot, &ninja.id),
                role: code_of(&ninja.role),
                combat_type: ninja.combat_type.as_ref().map(code_of),
                rating: ninja.rating.clone(),
                nature: code_of(&build.profile.nature),
                awakening: stage_dto(&build.profile.awakening_stage),
                awakening_available: m.ninja.is_some(),
                attributes,
                evaluated: m.ninja.is_some(),
                nature_selector_effects: m.ninja.as_ref().map_or(0, |n| n.nature_selector_effects),
                static_contributions: own_ninja_contributions,
            },
            equipment,
            accessories,
            summary,
            ledger,
            immunities,
            own_pending: m.own_conditional.clone(),
            ally_pending: m.ally_conditional.clone(),
            unresolved_stats,
            warnings: m.warnings.clone(),
            technical: if technical_of == Some(member_id) {
                Some(serde_json::to_value(m)?)
            } else {
                None
            },
        });
    }
    Ok(FormationEvaluationDto {
        status: if issues.is_empty() {
            "VALID"
        } else {
            "NEEDS_ATTENTION"
        },
        issues,
        members,
        pending,
        warnings: raw.warnings,
    })
}
fn origin_code_of(source: &ContributionSource) -> ContributionOrigin {
    core::origin_of(source)
}
fn origin_text(origin: ContributionOrigin) -> &'static str {
    match origin {
        ContributionOrigin::Ninja => "NINJA",
        ContributionOrigin::Equipment => "EQUIPMENT",
        ContributionOrigin::Accessory => "ACCESSORY",
    }
}
