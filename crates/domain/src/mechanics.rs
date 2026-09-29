//! Declarative scenario contracts; these types do not execute combat events.
use crate::{CapPolicy, StatId};
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusDefinition {
    pub id: String,
    pub display_name: String,
    pub aliases: Vec<String>,
    pub removal_policy: Option<RemovalPolicy>,
    pub default_magnitude: Option<f64>,
    pub mechanics: Vec<StatusMechanic>,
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

/// Only confirmed identifier aliases are migrated. Human prose is never rewritten.
pub fn canonical_stat_id(id: &str) -> &str {
    match id {
        "stat:cc_resistance" => "stat:control_resistance",
        _ => id,
    }
}
