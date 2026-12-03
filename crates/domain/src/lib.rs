//! Pure content and evaluation input types. No filesystem or UI dependencies.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

mod accessory_build;
mod equipment_build;
mod main_build;
pub use main_build::*;
mod formation;
mod ninja_build;
mod saved_loadout;
pub use accessory_build::*;
pub use equipment_build::*;
pub use formation::*;
pub use ninja_build::*;
pub use saved_loadout::*;
mod assets;
pub use assets::*;
mod mechanics;
pub use mechanics::*;
mod cc;
pub use cc::*;

/// Preserve schema extensions and scenario payloads without interpreting them.
pub type Extensions = BTreeMap<String, Value>;

macro_rules! id {
    ($($name:ident),+) => {$ (
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);
        impl From<&str> for $name { fn from(value: &str) -> Self { Self(value.into()) } }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { self.0.fmt(f) }
        }
    )+};
}
id!(ContentId, ActorId, StatId, EffectId, PieceId, GroupId);

macro_rules! enumeration {
    ($name:ident { $($variant:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        pub enum $name { $($variant),+ }
        impl $name {
            /// Every value, in declaration order.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
        }
    };
}
mod collection;
pub use collection::*;
enumeration!(NinjaRole {
    Vanguard,
    Assaulter,
    Support
});
enumeration!(CombatType {
    Taijutsu,
    Ninjutsu,
    Genjutsu
});
enumeration!(Nature {
    None,
    Fire,
    Water,
    Earth,
    Wind,
    Thunder
});
enumeration!(Gender { Male, Female });
/// Optional static opponent qualification. Unknown fields are not filled with
/// invented defaults: a restricted reduction needs its corresponding qualification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpponentScope {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<Gender>,
    #[serde(default)]
    pub role: Option<NinjaRole>,
    #[serde(default)]
    pub nature: Option<Nature>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    #[serde(rename = "SELF")]
    Self_,
    #[serde(rename = "ALLY")]
    Ally,
    #[serde(rename = "ENEMY")]
    Enemy,
}
enumeration!(Selection {
    All,
    Random,
    Highest,
    Lowest
});
enumeration!(Operation {
    AddFlat,
    AddPercentPoints,
    ReducePercentPoints,
    MultiplyCurrent
});
enumeration!(CapPolicy {
    NormalCap,
    CanExceedCap
});
enumeration!(CalculationSupport {
    Full,
    Partial,
    None
});
enumeration!(AttributeFamily {
    Force,
    Chakra,
    Agility,
    Power
});
enumeration!(EquipmentSlot {
    Weapon,
    Armor,
    Headband,
    Cloak,
    Boots,
    Belt
});
enumeration!(AccessorySlot {
    Headband,
    Necklace,
    Pendant,
    Amulet,
    Bangle,
    Bracelet,
    Gloves,
    Ring
});
enumeration!(WeaponKind {
    Kunai,
    Shuriken,
    Scroll
});

/// Stage labels remain extensible; ordering is supplied explicitly by the caller.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Stage(pub String);
impl Default for Stage {
    fn default() -> Self {
        Self("BASE".into())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetSelector {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub genders: Vec<Gender>,
    pub side: Side,
    pub selection: Selection,
    #[serde(default)]
    pub include_self: bool,
    #[serde(default)]
    pub roles: Vec<NinjaRole>,
    #[serde(default)]
    pub natures: Vec<Nature>,
    #[serde(default, alias = "combatTypes")]
    pub combat_types: Vec<CombatType>,
    #[serde(default, alias = "characterIds")]
    pub character_ids: Vec<ContentId>,
    #[serde(default, alias = "characterGroupIds")]
    pub character_group_ids: Vec<GroupId>,
    pub is_main_character: Option<bool>,
    pub quantity: Option<usize>,
    pub ranking_key: Option<String>,
    #[serde(flatten)]
    pub extra: Extensions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Lifetime {
    WhileSourceActive,
    Timed {
        duration_rounds: u32,
    },
    Instant,
    /// The action/recipient is known, but the source gives no duration. Never
    /// promote this to a permanent contribution or invent a turn count.
    Unspecified,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EffectAction {
    ModifyStat {
        stat_id: StatId,
        operation: Operation,
        value: f64,
        stacking_rule: Option<String>,
        cap_policy: Option<CapPolicy>,
        #[serde(flatten)]
        extra: Extensions,
    },
    AddImmunity {
        mechanic_id: String,
        value: Option<f64>,
        #[serde(flatten)]
        extra: Extensions,
    },
    ApplyStatus {
        #[serde(flatten)]
        payload: StatusApplication,
    },
    CleanseDebuffs {
        #[serde(flatten)]
        payload: Extensions,
    },
    DispelBuffs {
        #[serde(flatten)]
        payload: Extensions,
    },
    Heal {
        #[serde(flatten)]
        payload: Extensions,
    },
    RestoreFury {
        #[serde(flatten)]
        payload: Extensions,
    },
    DealDamage {
        #[serde(flatten)]
        payload: DamageAction,
    },
    LoseHp {
        #[serde(flatten)]
        payload: Extensions,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Condition {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(flatten)]
    pub payload: Extensions,
}

/// Granularity of `Effect::chance`. Structured information for a future scenario evaluator;
/// nothing here rolls dice. Absent when the effect has no chance, and also absent for legacy
/// chance effects whose granularity has not been confirmed (no default is invented).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChanceScope {
    /// One roll per activation; on success the effect applies to every selected target.
    PerActivation,
    /// One independent roll for each selected (eligible) target.
    PerTarget,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    pub id: EffectId,
    pub trigger: String,
    pub resolution_timing: String,
    pub lifetime: Lifetime,
    pub target: TargetSelector,
    pub conditions: Vec<Condition>,
    pub chance: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chance_scope: Option<ChanceScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_attempt: Option<CcAttempt>,
    pub actions: Vec<EffectAction>,
    pub calculation_support: CalculationSupport,
    pub source_text: Option<String>,
    #[serde(flatten)]
    pub extra: Extensions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Talent {
    pub name: String,
    /// Own attribute increases named by the BASE talent without a percentage in the source.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unquantified_self_attributes: Vec<StatId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_text: Option<OriginalText>,
    pub effects: Vec<Effect>,
    #[serde(flatten)]
    pub extra: Extensions,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_text: Option<OriginalText>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub awakenings: Vec<Awakening>,
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cc_choice_groups: Vec<CcChoiceGroup>,
    #[serde(flatten)]
    pub extra: Extensions,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Awakening {
    pub stage: Stage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_text: Option<OriginalText>,
    pub operations: Vec<AwakeningOperation>,
    #[serde(flatten)]
    pub extra: Extensions,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AwakeningOperation {
    AddEffectGroup {
        group_id: GroupId,
        effects: Vec<Effect>,
    },
    ReplaceEffectGroup {
        group_id: GroupId,
        effects: Vec<Effect>,
    },
    RemoveEffectGroup {
        group_id: GroupId,
    },
    PatchSkill {
        #[serde(flatten)]
        payload: Extensions,
    },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NinjaDefinition {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<Gender>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub character_group_ids: Vec<GroupId>,
    pub schema_version: String,
    pub id: ContentId,
    pub name: String,
    pub role: NinjaRole,
    pub combat_type: Option<CombatType>,
    pub base_attributes: Option<CatalogueAttributes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalog_source: Option<String>,
    /// Documented game release date, independent of source-message/import dates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_year: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_month: Option<u8>,
    pub talent: Talent,
    #[serde(default)]
    pub talent_awakenings: Vec<Awakening>,
    /// A normal attack that is mechanically a full ability (its own effects, triggered by
    /// `ON_NORMAL_ATTACK`). Distinct from `skills`; absent for ninjas whose normal attack is plain.
    /// Boxed so the common ninja-less-normal-attack case keeps `Content` small.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal_attack: Option<Box<Skill>>,
    pub skills: Vec<Skill>,
    #[serde(flatten)]
    pub extra: Extensions,
}

/// Verbatim editorial source, independent of executable mechanics and interpretation notes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalText {
    pub text: String,
    pub language: String,
    pub provenance: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogueAttribute {
    pub value: f64,
    pub growth: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogueAttributes {
    pub force: CatalogueAttribute,
    pub chakra: CatalogueAttribute,
    pub agility: CatalogueAttribute,
    pub power: CatalogueAttribute,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatValue {
    pub stat_id: StatId,
    pub value: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquipmentPiece {
    pub id: PieceId,
    pub slot: EquipmentSlot,
    pub weapon_kind: Option<WeaponKind>,
    pub stats: Vec<StatValue>,
    #[serde(flatten)]
    pub extra: Extensions,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessoryPiece {
    pub id: PieceId,
    pub name: String,
    pub slot: AccessorySlot,
    pub attribute_family: AttributeFamily,
    pub stats: Vec<StatValue>,
    #[serde(flatten)]
    pub extra: Extensions,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetBonus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_text: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub editorial_notes: Vec<EditorialNote>,
    pub required_pieces: usize,
    pub stage: Stage,
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_text: Option<String>,
    #[serde(flatten)]
    pub extra: Extensions,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairBonus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_text: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub editorial_notes: Vec<EditorialNote>,
    pub category: AttributeFamily,
    pub required_slots: [AccessorySlot; 2],
    pub stage: Stage,
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_text: Option<String>,
    #[serde(flatten)]
    pub extra: Extensions,
}
/// Stage-specific values reference stable piece identities; no duplicated media or slots.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PieceStatsVariant {
    pub piece_id: PieceId,
    pub stats: Vec<StatValue>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquipmentVariant {
    pub stage: Stage,
    pub piece_stats: Vec<PieceStatsVariant>,
    pub set_bonuses: Vec<SetBonus>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessoryVariant {
    pub stage: Stage,
    pub piece_stats: Vec<PieceStatsVariant>,
    pub pair_bonuses: Vec<PairBonus>,
    pub full_set_bonus: Option<SetBonus>,
    /// Provenance/corrections for this stage snapshot, e.g. a source image with stale piece stats.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub editorial_notes: Vec<EditorialNote>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquipmentSetDefinition {
    pub schema_version: String,
    pub id: ContentId,
    pub name: String,
    pub progression_stage_of_source: Stage,
    pub pieces: Vec<EquipmentPiece>,
    pub set_bonuses: Vec<SetBonus>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<EquipmentVariant>,
    #[serde(flatten)]
    pub extra: Extensions,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessorySetDefinition {
    pub schema_version: String,
    pub id: ContentId,
    pub name: String,
    pub progression_stage_of_source: Stage,
    pub pieces: Vec<AccessoryPiece>,
    pub pair_bonuses: Vec<PairBonus>,
    pub full_set_bonus: Option<SetBonus>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<AccessoryVariant>,
    #[serde(flatten)]
    pub extra: Extensions,
}
impl EquipmentSetDefinition {
    pub fn piece_stats_at(&self, id: &PieceId, stage: &Stage) -> Option<&[StatValue]> {
        if stage == &self.progression_stage_of_source {
            return self
                .pieces
                .iter()
                .find(|p| &p.id == id)
                .map(|p| p.stats.as_slice());
        }
        self.variants
            .iter()
            .find(|v| &v.stage == stage)?
            .piece_stats
            .iter()
            .find(|p| &p.piece_id == id)
            .map(|p| p.stats.as_slice())
    }
}
impl AccessorySetDefinition {
    pub fn piece_stats_at(&self, id: &PieceId, stage: &Stage) -> Option<&[StatValue]> {
        if stage == &self.progression_stage_of_source {
            return self
                .pieces
                .iter()
                .find(|p| &p.id == id)
                .map(|p| p.stats.as_slice());
        }
        self.variants
            .iter()
            .find(|v| &v.stage == stage)?
            .piece_stats
            .iter()
            .find(|p| &p.piece_id == id)
            .map(|p| p.stats.as_slice())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Content {
    NinjaDefinition(NinjaDefinition),
    EquipmentSetDefinition(EquipmentSetDefinition),
    AccessorySetDefinition(AccessorySetDefinition),
}

/// The user's choices for one Ninja: which Ninja (`character_id`, the same identity that an
/// `Actor` and an effect's `character_ids` use), the Nature the build assigns to it and its
/// awakening stage (`BASE` means no awakening). Definition data never lives here (ADR-001/002).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileNinja {
    pub character_id: ContentId,
    pub nature: Nature,
    pub awakening_stage: Stage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponent: Option<OpponentScope>,
}
fn yes() -> bool {
    true
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Actor {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<Gender>,
    pub actor_id: ActorId,
    pub team: String,
    pub character_id: ContentId,
    pub role: NinjaRole,
    pub combat_type: Option<CombatType>,
    pub nature: Nature,
    #[serde(default)]
    pub character_group_ids: Vec<GroupId>,
    #[serde(default)]
    pub is_main_character: bool,
    #[serde(default = "yes")]
    pub active: bool,
    #[serde(default = "yes")]
    pub alive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquippedPiece {
    pub piece_id: PieceId,
    pub stage: Stage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatDefinition {
    pub id: StatId,
    pub display_name: String,
    pub kind: String,
    pub normal_cap: Option<f64>,
    #[serde(default)]
    pub aliases: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatRelationship {
    pub from: StatId,
    pub to: StatId,
    #[serde(rename = "type")]
    pub kind: String,
    pub formula_status: String,
}
/// A name for stats that a source wording improves together (generic `Defense` = Physical +
/// Strategy Defense). Presentation only: the contributions stay separate stat contributions, so no
/// calculation, filter or summary changes; it lets a normalized text say `Defense +30%`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatDisplayGroup {
    pub id: String,
    pub display_name: String,
    pub stat_ids: Vec<StatId>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatCatalogue {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub combat_rules: Vec<CombatMechanicDefinition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<StatusDefinition>,
    pub stats: Vec<StatDefinition>,
    pub relationships: Vec<StatRelationship>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub display_groups: Vec<StatDisplayGroup>,
}
