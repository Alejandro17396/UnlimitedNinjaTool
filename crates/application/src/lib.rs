//! JSON-first use cases. Filesystem/schema validation stay outside domain and engine.
use domain::*;
use engine::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub mod accessory_build;
pub mod accessory_generator;
pub mod candidate_source;
pub mod catalogue;
pub mod catalogue_update;
pub mod collections;
pub mod desktop;
pub mod equipment_build;
pub mod equipment_generator;
pub mod formation;
pub mod mechanics;
pub mod ninja_build;
pub mod ninja_filter;
pub mod ninja_generator;
pub mod ninja_maximum;
pub mod presentation;
pub mod preview;
mod saved_accessory;
mod saved_equipment;
pub mod saved_formations;
pub mod saved_loadouts;
pub mod saved_ninja_builds;
pub mod search_session;
pub mod semantic_filter;
pub mod sort_options;
pub mod stat_maximum;
pub mod user_data;
mod variants;
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub type AppResult<T> = Result<T, Box<dyn Error + Send + Sync>>;
static CONTENT_SCHEMA: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    jsonschema::validator_for(
        &serde_json::from_str(include_str!("../../../schemas/content.schema.json"))
            .expect("bundled schema JSON"),
    )
    .expect("bundled content schema")
});
static TEST_SCHEMA: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    jsonschema::validator_for(
        &serde_json::from_str(include_str!(
            "../../../schemas/calculation-test.schema.json"
        ))
        .expect("bundled schema JSON"),
    )
    .expect("bundled test schema")
});
static EFFECT_SCHEMA: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    let content: Value = serde_json::from_str(include_str!("../../../schemas/content.schema.json"))
        .expect("bundled schema JSON");
    jsonschema::validator_for(&serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$defs": content["$defs"], "$ref": "#/$defs/effect"
    }))
    .expect("bundled effect schema")
});

// The v0.3 schema does not attach its effect definition to every nested location.
// Reuse that same definition for skills, awakenings and equipment bonuses too.
fn validate_nested_effects(value: &Value, path: &str) -> AppResult<()> {
    match value {
        Value::Object(fields) => {
            for (key, child) in fields {
                if key == "effects" {
                    let effects = child
                        .as_array()
                        .ok_or_else(|| format!("{path}/effects must be an array"))?;
                    for (index, effect) in effects.iter().enumerate() {
                        validate(effect, &EFFECT_SCHEMA, &format!("{path}/effects/{index}"))?;
                    }
                }
                validate_nested_effects(child, &format!("{path}/{key}"))?;
            }
        }
        Value::Array(values) => {
            for (index, child) in values.iter().enumerate() {
                validate_nested_effects(child, &format!("{path}/{index}"))?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate(value: &Value, schema: &jsonschema::Validator, label: &str) -> AppResult<()> {
    let errors: Vec<_> = schema
        .iter_errors(value)
        .map(|e| format!("{}: {}", e.instance_path, e))
        .collect();
    if !errors.is_empty() {
        return Err(format!("{label}: {}", errors.join("; ")).into());
    }
    Ok(())
}
pub fn parse_content(text: &str) -> AppResult<Content> {
    let mut value: Value = serde_json::from_str(text)?;
    mechanics::normalize_ids(&mut value);
    mechanics::validate_actions(&value, None)?;
    validate(&value, &CONTENT_SCHEMA, "Content schema validation")?;
    validate_nested_effects(&value, "")?;
    let content = serde_json::from_value(value)?;
    variants::validate(&content)?;
    Ok(content)
}
pub fn load_content(path: &Path) -> AppResult<Content> {
    parse_content(&fs::read_to_string(path)?).map_err(|e| format!("{}: {e}", path.display()).into())
}
pub fn load_stats(path: &Path) -> AppResult<StatCatalogue> {
    mechanics::parse_stats(&fs::read_to_string(path)?)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CaseKind {
    StaticNinjaTalent,
    StaticAccessoryLoadout,
    StaticEquipmentLoadout,
    AwakeningResolution,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculationCase {
    pub test_schema_version: String,
    pub kind: CaseKind,
    pub id: String,
    pub definition: PathBuf,
    pub source_actor_id: Option<ActorId>,
    pub owner_actor_id: Option<ActorId>,
    #[serde(default)]
    pub awakening_stage: Stage,
    #[serde(default)]
    pub actors: Vec<Actor>,
    #[serde(default)]
    pub equipped_piece_ids: Vec<PieceId>,
    pub assertions: Vec<Assertion>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Assertion {
    StatTotal {
        actor_id: ActorId,
        stat_id: StatId,
        operation: Operation,
        expected: f64,
    },
    CapBypassTotal {
        actor_id: ActorId,
        stat_id: StatId,
        expected: f64,
    },
    ExcludedTriggerCount {
        trigger: String,
        expected: usize,
    },
    UnresolvedEffectCount {
        reason: String,
        expected: usize,
    },
    EffectActive {
        effect_id: EffectId,
        expected: bool,
    },
}
impl CalculationCase {
    pub fn failures(&self, result: &EvaluationResult) -> Vec<String> {
        self.assertions
            .iter()
            .filter_map(|a| {
                let equal = match a {
                    Assertion::StatTotal {
                        actor_id,
                        stat_id,
                        operation,
                        expected,
                    } => (result.total(actor_id, stat_id, *operation) - expected).abs() < 1e-9,
                    Assertion::CapBypassTotal {
                        actor_id,
                        stat_id,
                        expected,
                    } => (result.cap_bypass_total(actor_id, stat_id) - expected).abs() < 1e-9,
                    Assertion::ExcludedTriggerCount { trigger, expected } => {
                        result.excluded_triggers.get(trigger).copied().unwrap_or(0) == *expected
                    }
                    Assertion::UnresolvedEffectCount { reason, expected } => {
                        result
                            .unresolved_effects
                            .iter()
                            .filter(|e| e.reason == *reason)
                            .count()
                            == *expected
                    }
                    Assertion::EffectActive {
                        effect_id,
                        expected,
                    } => result.active_effect_ids.contains(effect_id) == *expected,
                };
                (!equal).then(|| format!("{}: failed {a:?}", self.id))
            })
            .collect()
    }
}
pub fn load_case(path: &Path) -> AppResult<CalculationCase> {
    parse_case(&fs::read_to_string(path)?).map_err(|e| format!("{}: {e}", path.display()).into())
}
pub fn parse_case(text: &str) -> AppResult<CalculationCase> {
    let value: Value = serde_json::from_str(text)?;
    validate(&value, &TEST_SCHEMA, "Calculation case")?;
    Ok(serde_json::from_value(value)?)
}
pub fn evaluate_case(root: &Path, case: &CalculationCase) -> AppResult<EvaluationResult> {
    let content = load_content(&root.join(&case.definition))?;
    let stats = load_stats(&root.join("data/reference/stats.json"))?;
    evaluate_content_case(&content, &stats, case)
}

/// Shared evaluation path for JSON and repository data; no filesystem dependency.
pub fn evaluate_content_case(
    content: &Content,
    stats: &StatCatalogue,
    case: &CalculationCase,
) -> AppResult<EvaluationResult> {
    let result = match (&case.kind, content) {
        (CaseKind::AwakeningResolution, Content::NinjaDefinition(d)) => {
            let resolved = resolve_ninja(d, &case.awakening_stage)?;
            EvaluationResult {
                active_effect_ids: resolved.effects.into_iter().map(|e| e.id).collect(),
                ..Default::default()
            }
        }
        (CaseKind::StaticNinjaTalent, Content::NinjaDefinition(d)) => {
            let source = case
                .source_actor_id
                .as_ref()
                .ok_or("Missing source_actor_id")?;
            evaluate_static(&EvaluationContext {
                actors: &case.actors,
                ninjas: &[NinjaSource {
                    definition: d,
                    actor_id: source,
                    stage: &case.awakening_stage,
                }],
                equipment: &[],
                accessories: &[],
                stats,
            })?
        }
        (CaseKind::StaticEquipmentLoadout, Content::EquipmentSetDefinition(d)) => {
            let owner = fixture_owner(
                case.owner_actor_id
                    .as_ref()
                    .ok_or("Missing owner_actor_id")?,
            );
            let pieces = case
                .equipped_piece_ids
                .iter()
                .map(|id| EquippedPiece {
                    piece_id: id.clone(),
                    stage: d.progression_stage_of_source.clone(),
                })
                .collect::<Vec<_>>();
            evaluate_static(&EvaluationContext {
                actors: std::slice::from_ref(&owner),
                ninjas: &[],
                equipment: &[EquipmentLoadout {
                    definition: d,
                    owner: &owner.actor_id,
                    pieces: &pieces,
                    stage_order: &[],
                }],
                accessories: &[],
                stats,
            })?
        }
        (CaseKind::StaticAccessoryLoadout, Content::AccessorySetDefinition(d)) => {
            let owner = fixture_owner(
                case.owner_actor_id
                    .as_ref()
                    .ok_or("Missing owner_actor_id")?,
            );
            let pieces = case
                .equipped_piece_ids
                .iter()
                .map(|id| EquippedPiece {
                    piece_id: id.clone(),
                    stage: d.progression_stage_of_source.clone(),
                })
                .collect::<Vec<_>>();
            evaluate_static(&EvaluationContext {
                actors: std::slice::from_ref(&owner),
                ninjas: &[],
                equipment: &[],
                accessories: &[AccessoryLoadout {
                    definition: d,
                    owner: &owner.actor_id,
                    pieces: &pieces,
                    stage_order: &[],
                }],
                stats,
            })?
        }
        _ => return Err("Case kind does not match content kind".into()),
    };
    Ok(result)
}
/// Legacy loadout cases provide no combat type. Preserve that unknown explicitly.
fn fixture_owner(id: &ActorId) -> Actor {
    Actor {
        gender: None,
        actor_id: id.clone(),
        team: "A".into(),
        character_id: "test:owner".into(),
        role: NinjaRole::Support,
        combat_type: None,
        nature: Nature::None,
        character_group_ids: vec![],
        is_main_character: false,
        active: true,
        alive: true,
    }
}
