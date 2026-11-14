//! Ninja Builder use cases (M6): the typed options of a Ninja, its resolved effects at an
//! awakening stage, and the composed evaluation of one Ninja with its Equipment and Accessories.
//!
//! Everything mechanical is decided in `engine`: the actor, awakening resolution, weapon
//! compatibility, stages, thresholds, pairs and effect eligibility. This module presents those
//! results and adds nothing to them: no value here is a final stat, because attribute-to-stat
//! formulas, growth and cross-source cap/stacking rules are not known.
use crate::{
    AppResult,
    accessory_build::{self, ActiveAccessoryBonusDto, BonusStatusDto},
    catalogue::*,
    equipment_build::{self, ActiveBonusDto, ContributionDto, contribution, enum_text, stat_name},
    presentation::{self, EffectRowDto, label},
    preview::PiecePreviewDto,
    saved_loadouts::{Described, SavedKind, SlotDto, SummaryLineDto},
};
use domain::*;
use engine::{
    NinjaAbility, WeaponCompatibility, available_awakening_stages,
    ninja_build::{self as core, BuildIssue, ContributionSource},
    weapon_compatibility,
};
use serde::Serialize;

/// A typed value (`code`, used by mechanics and tests) with its display label.
#[derive(Debug, Clone, Serialize)]
pub struct CodeDto {
    pub code: String,
    pub label: String,
}
pub(crate) fn code_of(value: &impl Serialize) -> CodeDto {
    let code = enum_text(value);
    CodeDto {
        label: label(&code),
        code,
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct StageDto {
    pub stage: String,
    pub label: String,
}
/// `BASE` is the Ninja without any awakening.
pub(crate) fn awakening_label(stage: &Stage) -> String {
    if stage.0 == "BASE" {
        "No awakening".into()
    } else if let Some(n) = stage.0.strip_prefix("AW") {
        format!("Awakening {n}")
    } else {
        stage.0.clone()
    }
}
pub(crate) fn stage_dto(stage: &Stage) -> StageDto {
    StageDto {
        stage: stage.0.clone(),
        label: awakening_label(stage),
    }
}

/// The stat each registered attribute is. The recorded attribute and the static contributions to
/// the same stat are shown together but never added: how they combine is not known.
const ATTRIBUTES: [(&str, &str, &str); 4] = [
    ("FORCE", "Force", "stat:force"),
    ("CHAKRA", "Chakra", "stat:chakra"),
    ("AGILITY", "Agility", "stat:agility"),
    ("POWER", "Power", "stat:power"),
];
#[derive(Debug, Clone, Serialize)]
pub struct AttributeDto {
    pub code: &'static str,
    pub label: &'static str,
    pub stat_id: &'static str,
    /// The recorded value; absent when the catalogue has none for this Ninja.
    pub value: Option<f64>,
    pub growth: Option<f64>,
    /// Summary rows of the composed evaluation for this same stat (`+60%`...), kept apart from
    /// `value`. Empty outside an evaluation.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub contributions: Vec<ContributionDto>,
}
pub(crate) fn attributes(ninja: &NinjaDefinition) -> Vec<AttributeDto> {
    ATTRIBUTES
        .iter()
        .map(|(code, label, stat_id)| {
            let recorded = ninja.base_attributes.as_ref().map(|a| match *code {
                "FORCE" => &a.force,
                "CHAKRA" => &a.chakra,
                "AGILITY" => &a.agility,
                _ => &a.power,
            });
            AttributeDto {
                code,
                label,
                stat_id,
                value: recorded.map(|a| a.value),
                growth: recorded.map(|a| a.growth),
                contributions: vec![],
            }
        })
        .collect()
}

pub(crate) fn weapon_message(kind: WeaponKind, combat_type: CombatType) -> String {
    format!(
        "{} is incompatible with this {} Ninja",
        label(&enum_text(&kind)),
        label(&enum_text(&combat_type))
    )
}
/// What the Ninja may wield, decided by the engine's compatibility rule; presentation only reads it.
#[derive(Debug, Clone, Serialize)]
pub struct WeaponRuleDto {
    pub kind: String,
    pub label: String,
    /// `COMPATIBLE`, `INCOMPATIBLE` or `UNKNOWN` (the Ninja has no recorded combat type).
    pub compatibility: &'static str,
    pub reason: Option<String>,
}
fn weapon_rules(combat_type: Option<CombatType>) -> Vec<WeaponRuleDto> {
    WeaponKind::ALL
        .iter()
        .map(|&kind| {
            let (compatibility, reason) =
                match (weapon_compatibility(combat_type, kind), combat_type) {
                    (WeaponCompatibility::Compatible, _) => ("COMPATIBLE", None),
                    (WeaponCompatibility::Incompatible, Some(c)) => {
                        ("INCOMPATIBLE", Some(weapon_message(kind, c)))
                    }
                    _ => (
                        "UNKNOWN",
                        Some(
                            "Compatibility is unresolved: this Ninja has no recorded combat type"
                                .into(),
                        ),
                    ),
                };
            WeaponRuleDto {
                kind: enum_text(&kind),
                label: label(&enum_text(&kind)),
                compatibility,
                reason,
            }
        })
        .collect()
}

pub(crate) fn ninja_of<'a>(
    snapshot: &'a CatalogueSnapshot,
    id: &ContentId,
) -> AppResult<&'a NinjaDefinition> {
    snapshot
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.id == *id => Some(n),
            _ => None,
        })
        .ok_or_else(|| format!("Unknown Ninja {id}").into())
}
pub(crate) fn portrait_of(snapshot: &CatalogueSnapshot, id: &ContentId) -> Option<String> {
    asset_for(snapshot, &id.0, AssetRole::Portrait)
}

/// What the Ninja Builder needs to configure one Ninja: typed identity, registered attributes,
/// the valid awakening stages, the Natures and the weapon rules.
#[derive(Debug, Serialize)]
pub struct NinjaOptionsDto {
    pub character_id: String,
    pub name: String,
    pub portrait_id: Option<String>,
    pub role: CodeDto,
    pub combat_type: Option<CodeDto>,
    pub rating: Option<String>,
    pub attributes: Vec<AttributeDto>,
    pub awakening_stages: Vec<StageDto>,
    pub natures: Vec<CodeDto>,
    pub weapon_rules: Vec<WeaponRuleDto>,
}
pub fn ninja_options(
    repository: &impl CatalogueRepository,
    character_id: &ContentId,
) -> AppResult<NinjaOptionsDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let ninja = ninja_of(&snapshot, character_id)?;
    Ok(NinjaOptionsDto {
        character_id: ninja.id.0.clone(),
        name: ninja.name.clone(),
        portrait_id: portrait_of(&snapshot, &ninja.id),
        role: code_of(&ninja.role),
        combat_type: ninja.combat_type.as_ref().map(code_of),
        rating: ninja.rating.clone(),
        attributes: attributes(ninja),
        awakening_stages: available_awakening_stages(ninja)?
            .iter()
            .map(stage_dto)
            .collect(),
        natures: Nature::ALL.iter().map(code_of).collect(),
        weapon_rules: weapon_rules(ninja.combat_type),
    })
}

pub(crate) fn ability_label(ability: &NinjaAbility, ninja: &NinjaDefinition) -> String {
    let skill_name = |id: &str| {
        ninja
            .normal_attack
            .iter()
            .map(|s| &**s)
            .chain(&ninja.skills)
            .find(|s| s.id == id)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| id.to_owned())
    };
    match ability {
        NinjaAbility::Talent => "Talent".into(),
        NinjaAbility::TalentAwakening { stage, .. } => format!("Talent Awakening {}", stage.0),
        NinjaAbility::NormalAttack { skill_id } => {
            format!("Normal Attack · {}", skill_name(skill_id))
        }
        NinjaAbility::Skill { skill_id } => format!("Skill · {}", skill_name(skill_id)),
    }
}

/// A group of resolved talent effects that share an origin.
#[derive(Debug, Serialize)]
pub struct ResolvedGroupDto {
    pub ability: NinjaAbility,
    pub label: String,
    pub rows: Vec<EffectRowDto>,
}
#[derive(Debug, Serialize)]
pub struct AbilityEffectsDto {
    pub skill_id: String,
    pub name: String,
    pub label: String,
    pub rows: Vec<EffectRowDto>,
}
#[derive(Debug, Serialize)]
pub struct RemovedGroupDto {
    pub group_id: String,
    pub stage: String,
    pub label: String,
}
/// The Ninja's effects after the selected awakening was applied by `resolve_ninja`. The source
/// texts and every awakening as recorded stay in the catalogue detail; this is what is in force.
#[derive(Debug, Serialize)]
pub struct ResolvedNinjaDto {
    pub character_id: String,
    pub name: String,
    pub stage: String,
    pub stage_label: String,
    /// Talent effects in force: Base, then each awakening group at the stage that defined it.
    pub talent: Vec<ResolvedGroupDto>,
    /// Normal Attack and Skill effects as recorded; they are actions, not static contributions.
    pub normal_attack: Option<AbilityEffectsDto>,
    pub skills: Vec<AbilityEffectsDto>,
    pub removed_groups: Vec<RemovedGroupDto>,
    /// `PATCH_SKILL` operations that are preserved but not executed.
    pub pending_patches: usize,
}
pub fn resolved_ninja(
    repository: &impl CatalogueRepository,
    character_id: &ContentId,
    stage: &Stage,
) -> AppResult<ResolvedNinjaDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    resolved_ninja_in(&snapshot, character_id, stage)
}

pub fn resolved_ninja_in(
    snapshot: &CatalogueSnapshot,
    character_id: &ContentId,
    stage: &Stage,
) -> AppResult<ResolvedNinjaDto> {
    let ninja = ninja_of(snapshot, character_id)?;
    let resolved = engine::resolve_ninja(ninja, stage)?;
    let mut talent: Vec<ResolvedGroupDto> = vec![];
    for (effect, ability) in resolved.effects.iter().zip(&resolved.effect_origins) {
        let origin = format!("{} · {}", ninja.name, ability_label(ability, ninja));
        let rows = presentation::rows(std::slice::from_ref(effect), &origin, &snapshot.stats)?;
        match talent.last_mut() {
            Some(group) if group.ability == *ability => group.rows.extend(rows),
            _ => talent.push(ResolvedGroupDto {
                ability: ability.clone(),
                label: match ability {
                    NinjaAbility::TalentAwakening { stage, group_id } => {
                        format!("Talent Awakening {} · {}", stage.0, label(&group_id.0))
                    }
                    other => ability_label(other, ninja),
                },
                rows,
            }),
        }
    }
    let ability = |skill: &Skill, normal: bool| -> AppResult<AbilityEffectsDto> {
        let heading = if normal {
            format!("Normal Attack · {}", skill.name)
        } else {
            format!("Skill · {}", skill.name)
        };
        Ok(AbilityEffectsDto {
            skill_id: skill.id.clone(),
            name: skill.name.clone(),
            rows: presentation::rows(
                &skill.effects,
                &format!("{} · {heading}", ninja.name),
                &snapshot.stats,
            )?,
            label: heading,
        })
    };
    Ok(ResolvedNinjaDto {
        character_id: ninja.id.0.clone(),
        name: ninja.name.clone(),
        stage: stage.0.clone(),
        stage_label: awakening_label(stage),
        talent,
        normal_attack: resolved
            .normal_attack
            .as_deref()
            .map(|s| ability(s, true))
            .transpose()?,
        skills: resolved
            .skills
            .iter()
            .map(|s| ability(s, false))
            .collect::<AppResult<_>>()?,
        removed_groups: resolved
            .removed_groups
            .iter()
            .map(|r| RemovedGroupDto {
                group_id: r.group_id.0.clone(),
                stage: r.stage.0.clone(),
                label: format!(
                    "{} removed by Awakening {}",
                    label(&r.group_id.0),
                    r.stage.0
                ),
            })
            .collect(),
        pending_patches: resolved.pending_skill_patches.len(),
    })
}

/// A concrete problem that stops the build from being a valid configuration. Partial loadouts
/// are not issues.
#[derive(Debug, Clone, Serialize)]
pub struct BuildIssueDto {
    /// `NINJA`, `EQUIPMENT` or `ACCESSORY`.
    pub scope: &'static str,
    /// Slot code (`WEAPON`, `HEADBAND`...) when the issue belongs to one slot.
    pub slot: Option<String>,
    /// `AWAKENING_UNAVAILABLE`, `INCOMPATIBLE_WEAPON` or a selection issue (`UNKNOWN_SET`,
    /// `UNKNOWN_PIECE`, `SLOT_MISMATCH`, `WEAPON_KIND_MISMATCH`, `STAGE_UNAVAILABLE`,
    /// `STATS_UNAVAILABLE`).
    pub code: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct NinjaSectionDto {
    pub character_id: String,
    pub name: String,
    pub portrait_id: Option<String>,
    pub role: CodeDto,
    pub combat_type: Option<CodeDto>,
    pub rating: Option<String>,
    pub nature: CodeDto,
    pub awakening: StageDto,
    /// False when the selected awakening stage does not exist for this Ninja.
    pub awakening_available: bool,
    /// Registered attributes, each with the static contributions to that stat kept separate.
    pub attributes: Vec<AttributeDto>,
    /// Whether the Ninja's own effects were evaluated.
    pub evaluated: bool,
    /// Resolved effects of this Ninja that select targets by Nature: the only way the chosen
    /// Nature can change a result. Zero means it changes nothing for this Ninja.
    pub nature_selector_effects: usize,
    pub static_contributions: usize,
}
#[derive(Debug, Serialize)]
pub struct EquipmentPartDto {
    pub equipped: usize,
    pub total: usize,
    pub complete: bool,
    /// False when the loadout could not be reproduced against the catalogue (see `issues`).
    pub evaluated: bool,
    pub slots: Vec<SlotDto>,
    pub summary: Vec<SummaryLineDto>,
    pub active_bonuses: Vec<ActiveBonusDto>,
    pub previews: Vec<PiecePreviewDto>,
}
#[derive(Debug, Serialize)]
pub struct AccessoryPartDto {
    pub equipped: usize,
    pub total: usize,
    pub complete: bool,
    pub evaluated: bool,
    pub slots: Vec<SlotDto>,
    pub summary: Vec<SummaryLineDto>,
    pub pairs: Vec<BonusStatusDto>,
    pub full_set: Option<BonusStatusDto>,
    pub active_bonuses: Vec<ActiveAccessoryBonusDto>,
    pub previews: Vec<PiecePreviewDto>,
}

/// One contribution of the composed ledger: the builders' own row plus where it comes from.
#[derive(Debug, Serialize)]
pub struct ComposedContributionDto {
    #[serde(flatten)]
    pub row: ContributionDto,
    /// `NINJA`, `EQUIPMENT` or `ACCESSORY`.
    pub origin: &'static str,
    /// The engine's provenance, unchanged: Ninja ability and effect, or the set, stage, piece,
    /// threshold or pair of the builders.
    pub provenance: ContributionSource,
    /// The effect also aims at other recipients; only this Ninja's part is counted.
    pub shared_scope: bool,
    /// The piece behind this row has an issue (for example an incompatible weapon).
    pub flagged: bool,
}
#[derive(Debug, Serialize)]
pub struct ReasonDto {
    /// The engine's reason code.
    pub code: String,
    /// `TRIGGER`, `TIMING`, `CONDITION`, `CHANCE`, `SELECTION`, `FORMATION`, `NORMAL_ATTACK`,
    /// `SKILL`, `UNSUPPORTED`, `TARGET` or `OTHER`.
    pub category: &'static str,
    pub explanation: String,
}
fn reason(code: &str) -> ReasonDto {
    reason_in(code, false)
}
/// The explanation of an engine reason code. A single-Ninja build and a Formation read the same
/// codes differently: with one Ninja there are no allies at all, in a Formation a selector can be
/// known and still match nobody, and enemies are a context a Formation does not have.
pub(crate) fn reason_in(code: &str, formation: bool) -> ReasonDto {
    let (category, text) = match code {
        "NO_TARGETS" if formation => (
            "TARGET",
            "Its selector is known, but no member of this Formation matches it.",
        ),
        "ENEMY_CONTEXT_REQUIRED" => (
            "ENEMY",
            "Aimed at enemies; a Formation has no enemy context to apply it to.",
        ),
        "QUANTITY_SELECTION" if formation => (
            "SELECTION",
            "Affects only some of the allies and which ones is not known; the Main is not modeled, so it is never assumed to cover everyone.",
        ),
        "SCENARIO_TRIGGER" => (
            "TRIGGER",
            "Needs an event (a skill, an attack, a death...); nothing is executed without a scenario.",
        ),
        "SCENARIO_LIFETIME" => (
            "TIMING",
            "Lasts a number of rounds or happens once; that needs a scenario.",
        ),
        "RESOLUTION_TIMING" => (
            "TIMING",
            "Resolves after another action, which needs a scenario.",
        ),
        "SCENARIO_OR_UNSUPPORTED_CONDITION" => (
            "CONDITION",
            "Depends on a condition the static evaluation cannot decide.",
        ),
        "CHANCE" => (
            "CHANCE",
            "Happens with a chance below 100%; no dice are rolled.",
        ),
        "RANDOM_SELECTOR" => ("SELECTION", "Targets are chosen at random."),
        "RANKING_SELECTOR" => (
            "SELECTION",
            "Targets are chosen by ranking (highest or lowest), which needs a formation.",
        ),
        "QUANTITY_SELECTION" => (
            "SELECTION",
            "Affects a limited number of targets, which needs a formation to choose.",
        ),
        "FORMATION_CONTEXT_REQUIRED" | "NINJA_OR_FORMATION_CONTEXT_REQUIRED" => (
            "FORMATION",
            "Needs allies, enemies or a formation; a single-Ninja build has none.",
        ),
        "NORMAL_ATTACK_SCENARIO" => (
            "NORMAL_ATTACK",
            "An action of the Normal Attack; it is not simulated.",
        ),
        "SKILL_SCENARIO" => ("SKILL", "An action of a Skill; it is not simulated."),
        "CALCULATION_SUPPORT_NONE" => (
            "UNSUPPORTED",
            "The catalogue declares that this effect is not supported by the static calculation.",
        ),
        "UNSUPPORTED_EXTENSION" | "UNSUPPORTED_ACTION" | "UNSUPPORTED_STAT_ACTION" => (
            "UNSUPPORTED",
            "Contains an action or data the static evaluation does not support.",
        ),
        "NO_TARGETS" => (
            "TARGET",
            "Its target conditions (role, type or Nature) do not select this Ninja.",
        ),
        other => ("OTHER", other),
    };
    ReasonDto {
        code: code.to_owned(),
        category,
        explanation: text.to_owned(),
    }
}
#[derive(Debug, Serialize)]
pub struct ComposedConditionalDto {
    pub id: String,
    pub origin: &'static str,
    pub provenance: ContributionSource,
    pub source: String,
    pub support: CalculationSupport,
    pub timing: String,
    pub reasons: Vec<ReasonDto>,
    pub rows: Vec<EffectRowDto>,
}
#[derive(Debug, Serialize)]
pub struct ImmunityDto {
    pub mechanic_id: String,
    pub mechanic: String,
    pub value: Option<f64>,
    pub source: String,
}
/// A stat the ledger touches whose final value is not resolved, and why.
#[derive(Debug, Serialize)]
pub struct UnresolvedStatDto {
    pub stat_id: String,
    pub stat: String,
    pub reason: String,
    pub explanation: &'static str,
}

#[derive(Debug, Serialize)]
pub struct NinjaBuildDto {
    pub defensive_equivalences: Vec<DefensiveEquivalenceDto>,
    /// `VALID` or `NEEDS_ATTENTION`. A partial loadout is valid; an issue is not.
    pub status: &'static str,
    pub issues: Vec<BuildIssueDto>,
    pub ninja: NinjaSectionDto,
    pub equipment: EquipmentPartDto,
    pub accessories: AccessoryPartDto,
    /// The Static Summary rule over every source; `ledger_indices` are in `raw.summary`.
    pub summary: Vec<ContributionDto>,
    pub ledger: Vec<ComposedContributionDto>,
    pub conditional_effects: Vec<ComposedConditionalDto>,
    pub immunities: Vec<ImmunityDto>,
    /// Stats touched by the ledger whose final value is not calculated.
    pub unresolved_stats: Vec<UnresolvedStatDto>,
    pub warnings: Vec<String>,
    pub raw: core::NinjaBuildResult,
}

#[derive(Debug, Serialize)]
pub struct DefensiveEquivalenceDto {
    pub source: String,
    pub value: f64,
    pub enemy_scope: String,
    pub enemy_target: TargetSelector,
    pub universal: bool,
    pub counted: bool,
}
pub(crate) fn defensive_equivalences(
    values: &[engine::defensive::DefensiveEquivalence],
    actor: &ActorId,
    opponent: Option<OpponentScope>,
    snapshot: &CatalogueSnapshot,
) -> Vec<DefensiveEquivalenceDto> {
    values
        .iter()
        .filter(|e| e.recipients.contains(actor))
        .map(|e| {
            let t = &e.enemy_target;
            let mut scope = "All enemies".to_owned();
            if !t.roles.is_empty() {
                scope.push_str(&format!(" · Roles: {:?}", t.roles));
            }
            if !t.natures.is_empty() {
                scope.push_str(&format!(" · Natures: {:?}", t.natures));
            }
            if !t.genders.is_empty() {
                scope.push_str(&format!(" · Genders: {:?}", t.genders));
            }
            let source = snapshot
                .contents
                .iter()
                .find_map(|c| match c {
                    Content::NinjaDefinition(n) if n.id == e.source_id => Some(n.name.clone()),
                    Content::EquipmentSetDefinition(n) if n.id == e.source_id => {
                        Some(n.name.clone())
                    }
                    Content::AccessorySetDefinition(n) if n.id == e.source_id => {
                        Some(n.name.clone())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| e.source_id.0.clone());
            DefensiveEquivalenceDto {
                source,
                value: e.value,
                enemy_scope: scope,
                enemy_target: t.clone(),
                universal: e.universal,
                counted: engine::defensive::opponent_is_covered(t, opponent),
            }
        })
        .collect()
}

pub(crate) fn origin_of(source: &ContributionSource) -> &'static str {
    match source {
        ContributionSource::Ninja(_) => "NINJA",
        ContributionSource::Equipment(_) => "EQUIPMENT",
        ContributionSource::Accessory(_) => "ACCESSORY",
    }
}
pub(crate) fn slot_issues(scope: &'static str, described: &Described) -> Vec<BuildIssueDto> {
    described
        .slots
        .iter()
        .filter_map(|s| {
            s.issue.as_ref().map(|i| BuildIssueDto {
                scope,
                slot: Some(s.slot.clone()),
                code: i.code.clone(),
                message: i.message.clone(),
            })
        })
        .collect()
}

pub fn evaluate_build(
    repository: &impl CatalogueRepository,
    build: &ManualNinjaBuild,
) -> AppResult<NinjaBuildDto> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let ninja = ninja_of(&snapshot, &build.profile.character_id)?;
    let stats = &snapshot.stats;
    let equipment_sets = equipment_build::equipment_sets(&snapshot);
    let accessory_sets = accessory_build::sets(&snapshot);

    // The same check Saved Loadouts use decides whether a loadout can be reproduced; one that
    // cannot is reported and left out of the evaluation, never corrected.
    let equipment_described = build.equipment.describe(&snapshot);
    let accessory_described = build.accessories.describe(&snapshot);
    let equipment_issues = slot_issues("EQUIPMENT", &equipment_described);
    let accessory_issues = slot_issues("ACCESSORY", &accessory_described);
    let raw = core::evaluate_ninja_build(&core::NinjaBuildInput {
        ninja,
        profile: &build.profile,
        equipment: equipment_issues.is_empty().then_some(&build.equipment),
        accessories: accessory_issues.is_empty().then_some(&build.accessories),
        equipment_sets: &equipment_sets,
        accessory_sets: &accessory_sets,
        stats,
    })?;

    let mut issues = vec![];
    let mut flagged_weapon = None;
    for issue in &raw.issues {
        match issue {
            BuildIssue::AwakeningUnavailable { stage } => issues.push(BuildIssueDto {
                scope: "NINJA",
                slot: None,
                code: "AWAKENING_UNAVAILABLE".into(),
                message: format!(
                    "{} is not an awakening stage of {}",
                    awakening_label(stage),
                    ninja.name
                ),
            }),
            BuildIssue::IncompatibleWeapon(m) => {
                flagged_weapon = Some(m);
                issues.push(BuildIssueDto {
                    scope: "EQUIPMENT",
                    slot: Some("WEAPON".into()),
                    code: "INCOMPATIBLE_WEAPON".into(),
                    message: weapon_message(m.weapon_kind, m.combat_type),
                });
            }
        }
    }
    issues.extend(equipment_issues);
    issues.extend(accessory_issues);

    let equipment_dto = raw
        .equipment
        .as_ref()
        .map(|r| equipment_build::build_dto(&snapshot, &build.equipment, r.clone()))
        .transpose()?;
    let accessory_dto = raw
        .accessories
        .as_ref()
        .map(|r| accessory_build::build_dto(&snapshot, &build.accessories, r.clone()))
        .transpose()?;

    // Summary first: the attributes borrow its rows.
    let summary: Vec<ContributionDto> = raw
        .summary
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
    let mut attributes = attributes(ninja);
    for attribute in &mut attributes {
        attribute.contributions = raw
            .summary
            .iter()
            .zip(&summary)
            .filter(|(g, _)| g.stat_id.0 == attribute.stat_id)
            .map(|(_, row)| row.clone())
            .collect();
    }

    let mut equipment_rows = equipment_dto
        .as_ref()
        .map(|d| d.ledger.clone())
        .unwrap_or_default()
        .into_iter();
    let mut accessory_rows = accessory_dto
        .as_ref()
        .map(|d| d.ledger.clone())
        .unwrap_or_default()
        .into_iter();
    let mut ledger = vec![];
    for (index, c) in raw.ledger.iter().enumerate() {
        let mut row = match &c.source {
            ContributionSource::Ninja(p) => contribution(
                String::new(),
                &c.entry.stat_id,
                c.entry.operation,
                c.entry.value,
                (c.entry.cap_policy, &c.entry.stacking_rule),
                format!("{} · {}", ninja.name, ability_label(&p.ability, ninja)),
                stats,
            ),
            ContributionSource::Equipment(_) => equipment_rows
                .next()
                .ok_or("Equipment ledger row unavailable")?,
            ContributionSource::Accessory(_) => accessory_rows
                .next()
                .ok_or("Accessory ledger row unavailable")?,
        };
        row.id = index.to_string();
        let flagged = match (&c.source, flagged_weapon) {
            (ContributionSource::Equipment(s), Some(m)) => {
                s.piece_id.as_ref() == Some(&m.piece_id) && s.set_id == m.set_id
            }
            _ => false,
        };
        ledger.push(ComposedContributionDto {
            row,
            origin: origin_of(&c.source),
            provenance: c.source.clone(),
            shared_scope: c.shared_scope,
            flagged,
        });
    }

    let mut equipment_conditional = equipment_dto
        .as_ref()
        .map(|d| d.conditional_effects.iter())
        .into_iter()
        .flatten();
    let mut accessory_conditional = accessory_dto
        .as_ref()
        .map(|d| d.conditional_effects.iter())
        .into_iter()
        .flatten();
    let mut conditional_effects = vec![];
    for (index, c) in raw.conditional.iter().enumerate() {
        let reasons = c.reasons.iter().map(|r| reason(r)).collect();
        let (source, support, timing, rows) = match &c.source {
            ContributionSource::Ninja(p) => {
                let source = format!("{} · {}", ninja.name, ability_label(&p.ability, ninja));
                let rows = presentation::rows(std::slice::from_ref(&c.effect), &source, stats)?;
                (
                    source,
                    c.effect.calculation_support,
                    c.effect.resolution_timing.clone(),
                    rows,
                )
            }
            ContributionSource::Equipment(_) | ContributionSource::Accessory(_) => {
                let source = if matches!(c.source, ContributionSource::Equipment(_)) {
                    equipment_conditional.next()
                } else {
                    accessory_conditional.next()
                }
                .ok_or("Conditional effect unavailable")?;
                (
                    source.source.clone(),
                    source.support,
                    source.timing.clone(),
                    source.rows.clone(),
                )
            }
        };
        conditional_effects.push(ComposedConditionalDto {
            id: index.to_string(),
            origin: origin_of(&c.source),
            provenance: c.source.clone(),
            source,
            support,
            timing,
            reasons,
            rows,
        });
    }

    let immunities = raw
        .immunities
        .iter()
        .map(|i| ImmunityDto {
            mechanic_id: i.mechanic_id.clone(),
            mechanic: crate::presentation::immunity_label(&i.mechanic_id),
            value: i.value,
            source: format!(
                "{} · {}",
                ninja.name,
                ability_label(&i.provenance.ability, ninja)
            ),
        })
        .collect();
    let unresolved_stats = raw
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

    let mut equipment = EquipmentPartDto {
        equipped: build.equipment.occupied(),
        total: <ManualEquipmentLoadout as SavedLoadoutKind>::SLOT_COUNT,
        complete: build.equipment.occupied()
            == <ManualEquipmentLoadout as SavedLoadoutKind>::SLOT_COUNT,
        evaluated: equipment_dto.is_some(),
        slots: equipment_described.slots,
        summary: equipment_described.summary,
        active_bonuses: vec![],
        previews: vec![],
    };
    if let Some(d) = equipment_dto {
        equipment.active_bonuses = d.active_bonuses;
        equipment.previews = d.previews;
    }
    let mut accessories = AccessoryPartDto {
        equipped: build.accessories.occupied(),
        total: <ManualAccessoryLoadout as SavedLoadoutKind>::SLOT_COUNT,
        complete: build.accessories.occupied()
            == <ManualAccessoryLoadout as SavedLoadoutKind>::SLOT_COUNT,
        evaluated: accessory_dto.is_some(),
        slots: accessory_described.slots,
        summary: accessory_described.summary,
        pairs: vec![],
        full_set: None,
        active_bonuses: vec![],
        previews: vec![],
    };
    if let Some(d) = accessory_dto {
        accessories.pairs = d.pairs;
        accessories.full_set = Some(d.full_set);
        accessories.active_bonuses = d.active_bonuses;
        accessories.previews = d.previews;
    }

    let ninja_section = NinjaSectionDto {
        character_id: ninja.id.0.clone(),
        name: ninja.name.clone(),
        portrait_id: portrait_of(&snapshot, &ninja.id),
        role: code_of(&ninja.role),
        combat_type: ninja.combat_type.as_ref().map(code_of),
        rating: ninja.rating.clone(),
        nature: code_of(&build.profile.nature),
        awakening: stage_dto(&build.profile.awakening_stage),
        awakening_available: raw.ninja.is_some(),
        attributes,
        evaluated: raw.ninja.is_some(),
        nature_selector_effects: raw.ninja.as_ref().map_or(0, |n| n.nature_selector_effects),
        static_contributions: raw.ninja.as_ref().map_or(0, |n| n.ledger.len()),
    };
    let warnings = raw.evaluation.warnings.clone();
    Ok(NinjaBuildDto {
        defensive_equivalences: defensive_equivalences(
            &raw.evaluation.defensive_equivalences,
            &raw.actor.actor_id,
            build.profile.opponent,
            &snapshot,
        ),
        status: if issues.is_empty() {
            "VALID"
        } else {
            "NEEDS_ATTENTION"
        },
        issues,
        ninja: ninja_section,
        equipment,
        accessories,
        summary,
        ledger,
        conditional_effects,
        immunities,
        unresolved_stats,
        warnings,
        raw,
    })
}
