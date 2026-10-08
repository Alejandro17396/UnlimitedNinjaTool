//! Declarative crowd-control capabilities. These contracts never resolve combat rolls.
use crate::{EffectId, Stage, StatId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum CcApplicationMode {
    RateBased { base_points: f64 },
    Direct,
    Unknown { reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CcAttemptScope {
    PerTargetPerStatusIndependent,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SkillVariant {
    Normal,
    Special,
    PublishedUnspecified,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CcSelectionTiming {
    AfterSkillDamage,
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CcTiePolicy {
    Unknown,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct CcTargetContext {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection_timing: Option<CcSelectionTiming>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tie_policy: Option<CcTiePolicy>,
    /// Excludes the selected target, regardless of whether the previous CC entered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclude_selected_by: Option<EffectId>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CcChoiceRef {
    pub group_id: String,
    pub alternative_id: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CcSourceProperty {
    pub stat_id: StatId,
    /// Source-dependent stat points carried by this CC, never a static buff.
    pub value: f64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CcKnowledge {
    SourceDocumented,
    UserConfirmed,
    LegacyUnknown,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CcEvidence {
    pub source: String,
    pub locator: String,
    pub knowledge: CcKnowledge,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CcAttempt {
    pub application: CcApplicationMode,
    pub attempt_scope: CcAttemptScope,
    pub variant: SkillVariant,
    pub stage_origin: Stage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_context: Option<CcTargetContext>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<CcChoiceRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_properties: Vec<CcSourceProperty>,
    pub evidence: Vec<CcEvidence>,
}
impl CcAttempt {
    /// Absence in an older pack establishes neither a numeric base nor a direct application.
    pub fn legacy_unknown() -> Self {
        Self {
            application: CcApplicationMode::Unknown {
                reason: "Legacy CC application has no explicit application mechanism".into(),
            },
            attempt_scope: CcAttemptScope::PerTargetPerStatusIndependent,
            variant: SkillVariant::PublishedUnspecified,
            stage_origin: Stage::default(),
            target_context: None,
            choice: None,
            source_properties: vec![],
            evidence: vec![CcEvidence {
                source: "legacy-content".into(),
                locator: "APPLY_STATUS".into(),
                knowledge: CcKnowledge::LegacyUnknown,
            }],
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CcChoiceScope {
    PerActivation,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CcGroupRelation {
    Independent,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CcAlternative {
    pub id: String,
    pub weight: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CcChoiceGroup {
    pub id: String,
    pub scope: CcChoiceScope,
    pub relation: CcGroupRelation,
    pub alternatives: Vec<CcAlternative>,
    pub evidence: Vec<CcEvidence>,
}
