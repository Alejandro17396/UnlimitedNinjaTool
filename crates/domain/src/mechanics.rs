//! Declarative scenario contracts; these types do not execute combat events.
use crate::{CapPolicy, StatId};
use serde::{Deserialize, Serialize};

/// Confirmed mechanics available for inspection and downstream scenario engines.
/// Formula strings are documentation, never executable code.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CombatMechanicDefinition {
    pub id: String,
    pub stat_ids: Vec<StatId>,
    pub basis: Option<String>,
    pub timing: Option<String>,
    pub formula: Option<String>,
    pub rules: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorialNote {
    pub field: String,
    pub source: String,
    pub validation: String,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RemovalPolicy {
    Cleansable,
    Uncleansable,
    Undispellable,
    Special,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CcFunction {
    TurnLoss,
    ForceNormal,
    SelfAttack,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusDefinition {
    pub id: String,
    pub display_name: String,
    pub aliases: Vec<String>,
    pub removal_policy: Option<RemovalPolicy>,
    pub default_magnitude: Option<f64>,
    pub mechanics: Vec<StatusMechanic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_function: Option<CcFunction>,
    /// User-authored presentation. No formulas or executable mechanics are inferred from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<StatusHelp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusHelp {
    pub category: String,
    pub description: String,
    pub icon_asset_id: Option<crate::AssetId>,
    /// Original contextual-help image, retained without importing a duplicate asset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub builtin_icon: Option<String>,
}

/// Composition separates status identity from reusable mechanics. A missing magnitude
/// uses the definition default; an explicit zero is still an override.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum StatusMechanic {
    ModifyStat {
        stat_id: StatId,
        scale: f64,
        cap_policy: Option<CapPolicy>,
    },
    Immunity {
        mechanic: String,
    },
    Classification {
        category: String,
    },
    Prevent {
        action: String,
    },
    Protection {
        protects_from: Vec<String>,
        excludes: Vec<String>,
        bypass: Option<String>,
    },
    TurnStart {
        action: String,
        basis: Option<String>,
        percent: Option<f64>,
    },
    /// Identity, scaling source and timing of a periodic damage status. The coefficient is the
    /// application's `magnitude`. Mitigation (Defense, shields, DoT reductions) is not modelled
    /// here: `bypasses` only lists what is recorded to ignore it, and the resolution formula is
    /// pending ScenarioEvaluator.
    DamageOverTime {
        bypasses: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        basis: Option<DamageBasis>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        timing: Option<DotTiming>,
    },
    ConditionalRemoval {
        condition: String,
    },
}
impl StatusDefinition {
    pub fn is_cc(&self) -> bool {
        self.mechanics.iter().any(|m| {
            matches!(m,
            StatusMechanic::Classification { category } if category == "CC")
        })
    }

    pub fn magnitude(&self, explicit: Option<f64>) -> Option<f64> {
        explicit.or(self.default_magnitude)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DamageBasis {
    PrimaryAttack,
    PhysicalAttack,
    StrategyAttack,
}
/// When a periodic damage status becomes due. Declarative only; nothing resolves it yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DotTiming {
    /// On the affected ninja's turn, before its action.
    BeforeAffectedAction,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DamageType {
    Normal,
    Pierce,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DamageAction {
    pub basis: DamageBasis,
    /// Percentage, e.g. 240 means 240%, consistent with legacy content.
    pub coefficient: f64,
    pub damage_type: DamageType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusApplication {
    pub status_id: String,
    pub duration_rounds: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removal_policy: Option<RemovalPolicy>,
}

impl crate::StatCatalogue {
    pub fn status(&self, id_or_alias: &str) -> Option<&StatusDefinition> {
        self.statuses.iter().find(|s| {
            s.id == id_or_alias
                || s.display_name.eq_ignore_ascii_case(id_or_alias)
                || s.aliases
                    .iter()
                    .any(|a| a.eq_ignore_ascii_case(id_or_alias))
        })
    }
}

impl StatusDefinition {
    /// Expand declarative stat parameters for inspection, without activating an effect.
    pub fn modifiers(&self, explicit: Option<f64>) -> Vec<(StatId, f64, Option<CapPolicy>)> {
        let Some(magnitude) = self.magnitude(explicit) else {
            return vec![];
        };
        self.mechanics
            .iter()
            .filter_map(|m| match m {
                StatusMechanic::ModifyStat {
                    stat_id,
                    scale,
                    cap_policy,
                } => Some((stat_id.clone(), magnitude * scale, *cap_policy)),
                _ => None,
            })
            .collect()
    }
}

/// Generic stats that also serve the requirements of other stats: a generic `Attack` benefits both
/// attack channels, so it counts toward a Physical or Strategy Attack requirement. The relation is
/// one-way (`Physical Attack` never counts toward an `Attack` requirement) and is evaluated only
/// when comparing requirements: the contribution itself stays one entry of its own stat.
const REQUIREMENT_APPLICABILITY: &[(&str, &[&str])] = &[(
    "stat:attack",
    &["stat:physical_attack", "stat:strategy_attack"],
)];

/// Whether a contribution to `contribution_stat` counts toward a requirement on `required_stat`:
/// the stat itself, or a generic stat registered above as serving it. Both ids are canonical.
pub fn contribution_applies_to_requirement(contribution_stat: &str, required_stat: &str) -> bool {
    contribution_stat == required_stat
        || REQUIREMENT_APPLICABILITY.iter().any(|(generic, served)| {
            *generic == contribution_stat && served.contains(&required_stat)
        })
}

/// The stats whose requirements a contribution to `contribution_stat` counts toward (itself first).
pub fn requirement_stats_served_by(contribution_stat: &str) -> Vec<&str> {
    let mut served = vec![contribution_stat];
    for (generic, targets) in REQUIREMENT_APPLICABILITY {
        if *generic == contribution_stat {
            served.extend(targets.iter().copied());
        }
    }
    served
}

/// Only confirmed identifier aliases are migrated. Human prose is never rewritten.
pub fn canonical_stat_id(id: &str) -> &str {
    match id {
        "stat:cc_resistance" => "stat:control_resistance",
        _ => id,
    }
}
