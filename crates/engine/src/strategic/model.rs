//! The vocabulary of the Strategic Signals Engine: what one catalogue fact means strategically
//! (`SignalAtom`), where it comes from, who receives it and how available it is. Everything here is
//! derived from structured catalogue data; nothing names an entity.
use crate::NinjaAbility;
use domain::*;
use serde::{Deserialize, Serialize};

/// The kind of catalogue entity a signal belongs to. Populations never mix kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EntityKind {
    Ninja,
    Equipment,
    Accessory,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntityRef {
    pub kind: EntityKind,
    pub id: ContentId,
    pub name: String,
}

/// The benchmark unit a signal is compared within. Ninja talent and awakening groups in force form
/// one unit; Equipment bonuses are cumulative per piece count; Accessory pairs and the 8-piece
/// bonus are separate units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "class", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UnitClass {
    NinjaTalent,
    /// Normal attack and skills (event abilities).
    NinjaAbility,
    /// Every Equipment bonus active with `pieces` pieces of the set (2, 4 or 6), cumulative.
    EquipmentSet {
        pieces: usize,
    },
    AccessoryPair,
    AccessoryFullSet,
}

/// Where inside the entity a signal comes from.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "unit", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SignalUnit {
    Ninja {
        ability: NinjaAbility,
    },
    /// One bonus (`bonus_threshold` pieces, recorded at `bonus_stage`) counted in the cumulative
    /// unit of `pieces` pieces.
    EquipmentSet {
        pieces: usize,
        bonus_threshold: usize,
        bonus_stage: Stage,
    },
    AccessoryPair {
        family: AttributeFamily,
        slots: [AccessorySlot; 2],
        bonus_stage: Stage,
    },
    AccessoryFullSet {
        bonus_stage: Stage,
    },
}
impl SignalUnit {
    pub fn class(&self) -> UnitClass {
        match self {
            Self::Ninja {
                ability: NinjaAbility::Talent | NinjaAbility::TalentAwakening { .. },
            } => UnitClass::NinjaTalent,
            Self::Ninja { .. } => UnitClass::NinjaAbility,
            Self::EquipmentSet { pieces, .. } => UnitClass::EquipmentSet { pieces: *pieces },
            Self::AccessoryPair { .. } => UnitClass::AccessoryPair,
            Self::AccessoryFullSet { .. } => UnitClass::AccessoryFullSet,
        }
    }
    /// Contributions of different instances of one unit class never add up: two skills fire on
    /// different events and two Accessory pairs are two separate units.
    pub fn instance(&self) -> String {
        match self {
            Self::Ninja {
                ability: NinjaAbility::Talent | NinjaAbility::TalentAwakening { .. },
            } => "TALENT".into(),
            Self::Ninja {
                ability: NinjaAbility::NormalAttack { skill_id },
            } => format!("NORMAL_ATTACK:{skill_id}"),
            Self::Ninja {
                ability: NinjaAbility::Skill { skill_id },
            } => format!("SKILL:{skill_id}"),
            Self::EquipmentSet { pieces, .. } => format!("SET_{pieces}"),
            Self::AccessoryPair { family, .. } => format!("PAIR_{family:?}").to_uppercase(),
            Self::AccessoryFullSet { .. } => "FULL_SET".into(),
        }
    }
}

/// The literal catalogue fact behind an atom.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Signal {
    Stat {
        stat_id: StatId,
        operation: Operation,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cap_policy: Option<CapPolicy>,
        #[serde(default, skip_serializing_if = "Extensions::is_empty")]
        metadata: Extensions,
    },
    Immunity {
        mechanic_id: String,
    },
    /// The application of a status (its identity, not the stats it carries).
    Status {
        status_id: String,
        duration_rounds: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        magnitude: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        removal_policy: Option<RemovalPolicy>,
        #[serde(skip_serializing_if = "Option::is_none")]
        control_function: Option<CcFunction>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cc_attempt: Option<Box<CcAttempt>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cc_choice_group: Option<CcChoiceGroup>,
    },
    /// A stat modifier carried by an applied status, at the application's magnitude (explicit or
    /// the status default) times the recorded scale. No operation is claimed for it.
    StatusStat {
        status_id: String,
        stat_id: StatId,
        scale: f64,
    },
    Damage {
        damage_type: DamageType,
        basis: DamageBasis,
    },
    Heal,
    Cleanse,
    Dispel,
    RestoreFury,
    LoseHp,
}
impl Signal {
    /// The stat the signal changes, if any.
    pub fn stat(&self) -> Option<&StatId> {
        match self {
            Self::Stat { stat_id, .. } | Self::StatusStat { stat_id, .. } => Some(stat_id),
            _ => None,
        }
    }
    /// Exact identity used to decide which atoms add up (never the canonical family).
    pub fn identity(&self) -> String {
        match self {
            Self::Stat { stat_id, .. } => stat_id.0.clone(),
            Self::Immunity { mechanic_id } => mechanic_id.clone(),
            Self::Status { status_id, .. } => status_id.clone(),
            Self::StatusStat {
                status_id, stat_id, ..
            } => format!("{status_id}>{stat_id}"),
            Self::Damage {
                damage_type, basis, ..
            } => format!("damage:{damage_type:?}:{basis:?}"),
            Self::Heal => "heal".into(),
            Self::Cleanse => "cleanse".into(),
            Self::Dispel => "dispel".into(),
            Self::RestoreFury => "restore_fury".into(),
            Self::LoseHp => "lose_hp".into(),
        }
    }
}

/// The four strategic profiles of v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StrategicProfile {
    Tanking,
    Damage,
    /// v1: CC Support / Enablement only (Control Rate, enemy CC Resistance reductions). CC
    /// application is a capability, never scored.
    Control,
    AntiControl,
}
impl StrategicProfile {
    pub const ALL: [Self; 4] = [
        Self::Tanking,
        Self::Damage,
        Self::Control,
        Self::AntiControl,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Tanking => "Tanking",
            Self::Damage => "Damage",
            Self::Control => "Control",
            Self::AntiControl => "Anti-Control",
        }
    }
}

/// Where a signal belongs. Tempo, attributes and utilities are kept and explained but produce no
/// profile score in v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SignalFamily {
    Tanking,
    Damage,
    Control,
    AntiControl,
    Tempo,
    Attribute,
    Utility,
    Unclassified,
}
impl SignalFamily {
    pub fn profile(self) -> Option<StrategicProfile> {
        match self {
            Self::Tanking => Some(StrategicProfile::Tanking),
            Self::Damage => Some(StrategicProfile::Damage),
            Self::Control => Some(StrategicProfile::Control),
            Self::AntiControl => Some(StrategicProfile::AntiControl),
            _ => None,
        }
    }
}

/// What part a signal plays in its family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AxisRole {
    /// Scored into the profile.
    Core,
    /// Situational: valuable only against a specific threat. Scored and explained apart, never
    /// part of the profile level.
    Counter,
    /// Listed (no magnitude or not scored in v1), never part of the profile level.
    Capability,
    /// Tempo: normalized for detail, no profile score in v1.
    Secondary,
    /// Out of every profile (attributes, negative utility, other statuses).
    Utility,
    Unclassified,
}

/// Whether the atom helps (`Benefit`) or hurts (`Penalty`, a cost) its axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Direction {
    Benefit,
    Penalty,
}

/// A damage channel. Mitigation is never interchangeable between channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DamageChannel {
    Direct,
    Dot,
    Pierce,
}
impl DamageChannel {
    pub const ALL: [Self; 3] = [Self::Direct, Self::Dot, Self::Pierce];
}
/// What the evidence says about an axis on one channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChannelEvidence {
    Applies,
    DoesNotApply,
    /// Open mechanical question (docs/42 §Open questions): never counted either way.
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ChannelCoverage {
    pub direct: ChannelEvidence,
    pub dot: ChannelEvidence,
    pub pierce: ChannelEvidence,
}
impl ChannelCoverage {
    pub fn on(&self, channel: DamageChannel) -> ChannelEvidence {
        match channel {
            DamageChannel::Direct => self.direct,
            DamageChannel::Dot => self.dot,
            DamageChannel::Pierce => self.pierce,
        }
    }
}

/// Who receives a signal, by class. Qualified classes keep which qualifier kinds restrict them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ScopeClass {
    #[serde(rename = "SELF")]
    SelfOnly,
    Team,
    TeamExceptSelf,
    TeamQualified,
    /// Allies chosen by a ranking, at random or in a limited quantity: single/few-target.
    AllySelected,
    EnemyTeam,
    EnemyQualified,
    EnemySelected,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Qualifier {
    Role,
    Nature,
    Gender,
    CombatType,
    Character,
    Group,
    MainCharacter,
    /// A selector extension the engine does not interpret: still a restriction.
    Extension,
}
/// How a qualified scope is restricted, for populations. Category qualifiers (role, nature,
/// gender, combat type) pick a subset of a formation; identity qualifiers (character, group,
/// main character) pick specific units; an uninterpreted extension is its own class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Qualification {
    Category,
    Identity,
    Extension,
}
/// Scope class plus the kinds of qualifiers restricting it (sorted, unique). The exact qualifier
/// values stay on the atom's selector.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ScopeKey {
    pub class: ScopeClass,
    pub qualifiers: Vec<Qualifier>,
}
/// The scope part of a population: the class and the most specific qualification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PopulationScope {
    pub class: ScopeClass,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualification: Option<Qualification>,
}
impl ScopeKey {
    pub fn qualification(&self) -> Option<Qualification> {
        self.qualifiers
            .iter()
            .map(|q| match q {
                Qualifier::Role | Qualifier::Nature | Qualifier::Gender | Qualifier::CombatType => {
                    Qualification::Category
                }
                Qualifier::Character | Qualifier::Group | Qualifier::MainCharacter => {
                    Qualification::Identity
                }
                Qualifier::Extension => Qualification::Extension,
            })
            .max()
    }
    pub fn population(&self) -> PopulationScope {
        PopulationScope {
            class: self.class,
            qualification: self.qualification(),
        }
    }
    pub fn label(&self) -> String {
        let class = serde_json::to_value(self.class)
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        if self.qualifiers.is_empty() {
            class
        } else {
            let q: Vec<String> = self
                .qualifiers
                .iter()
                .filter_map(|q| serde_json::to_value(q).ok()?.as_str().map(String::from))
                .collect();
            format!("{class}[{}]", q.join("+"))
        }
    }
}
/// The reading of a signal from the entity's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Lens {
    /// What the unit itself receives (a Ninja; the wearer of a set).
    Carrier,
    /// What it gives to allies.
    Enabler,
    /// What it does to enemies.
    Suppressor,
}
/// Whether the unit itself (the Ninja; the wearer of a set) receives a signal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "reach", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CarrierReach {
    No,
    /// Whatever Nature the build assigns (for gear: whoever wears it).
    Always,
    /// Only when the build assigns one of these Natures (decided by `target_candidates`).
    Natures {
        natures: Vec<Nature>,
    },
    /// A qualified gear selector: depends on a wearer the set does not know.
    DependsOnWearer,
}
/// The complete recipient selector, as recorded, with its derived scope and lenses.
#[derive(Debug, Clone, Serialize)]
pub struct Recipients {
    pub selector: TargetSelector,
    pub scope: ScopeKey,
    pub lenses: Vec<Lens>,
    pub carrier: CarrierReach,
}

/// How available a signal is. `Static` and `Formation` reuse `static_blocker` (no blocker);
/// `Formation` is static for qualified recipients (role / nature / gender / group / main character
/// of either formation). `Conditional` fires ALWAYS but is blocked (chance, condition, ranking,
/// random or limited selection, timing, lifetime, unsupported). `Event` needs a trigger.
/// `TextOnly` exists only in source text and never becomes an atom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AvailabilityLevel {
    Static,
    Formation,
    Conditional,
    Event,
    TextOnly,
}
#[derive(Debug, Clone, Serialize)]
pub struct Availability {
    pub level: AvailabilityLevel,
    pub trigger: String,
    /// `static_blocker` reason (or `QUANTITY_SELECTION`) of an ALWAYS effect that is not static.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chance: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chance_scope: Option<ChanceScope>,
    pub lifetime: Lifetime,
    pub resolution_timing: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<Condition>,
    pub calculation_support: CalculationSupport,
}

#[derive(Debug, Clone, Serialize)]
pub struct Provenance {
    pub effect_id: EffectId,
    /// Index of the action inside the effect.
    pub action_index: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_text: Option<String>,
    /// Set for a stat carried by an applied status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_status: Option<String>,
}

/// One strategic reading of one catalogue action for one recipient selector.
#[derive(Debug, Clone, Serialize)]
pub struct SignalAtom {
    pub entity_kind: EntityKind,
    pub entity_id: ContentId,
    pub unit: SignalUnit,
    /// The stage the entity was resolved at.
    pub stage: Stage,
    pub signal: Signal,
    pub family: SignalFamily,
    pub axis: super::Axis,
    pub role: AxisRole,
    pub direction: Direction,
    /// The value as recorded (signed); `ReducePercentPoints` is reported negated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Strategic size (absolute value); absent when the catalogue gives no number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnitude: Option<f64>,
    pub recipients: Recipients,
    pub availability: Availability,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<ChannelCoverage>,
    /// Why a numeric atom is never scored (unsupported stacking or metadata, no calculation
    /// support, multiplier).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unscored_reason: Option<String>,
    pub provenance: Provenance,
}
impl SignalAtom {
    /// Whether the atom can enter a population: a numeric benefit of a scored role.
    pub fn scorable(&self) -> bool {
        matches!(
            self.role,
            AxisRole::Core | AxisRole::Counter | AxisRole::Secondary
        ) && self.direction == Direction::Benefit
            && self.unscored_reason.is_none()
            && self.magnitude.is_some_and(|m| m > 0.0)
            && self.availability.level != AvailabilityLevel::TextOnly
    }
}

/// Why some recorded text was not evaluated. Text is reported, never turned into effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NotEvaluatedReason {
    /// A line of a talent/awakening text that no effect's `source_text` covers.
    UncoveredSourceText,
    /// The effects of this text do not name their source lines, so coverage cannot be checked.
    CoverageUnverified,
    /// A skill or normal attack recorded as text only.
    SkillTextOnly,
    /// A recorded editorial note (pending mechanics).
    EditorialNote,
    /// A skill awakening (`PATCH_SKILL`) the engine does not apply.
    PendingSkillAwakening,
}
#[derive(Debug, Clone, Serialize)]
pub struct NotEvaluated {
    pub availability: AvailabilityLevel,
    pub reason: NotEvaluatedReason,
    /// `TALENT`, `AW1`, `SKILL:<id>`, `SET_2@BASE`, `PAIR_FORCE@R1`, `FULL_SET@BASE`, `DEFINITION`.
    pub location: String,
    pub text: String,
}

/// Every signal of one entity at one stage.
#[derive(Debug, Clone, Serialize)]
pub struct EntitySignals {
    pub entity: EntityRef,
    pub stage: Stage,
    /// Stages the entity can be evaluated at, in progression order.
    pub available_stages: Vec<Stage>,
    pub atoms: Vec<SignalAtom>,
    pub not_evaluated: Vec<NotEvaluated>,
}
