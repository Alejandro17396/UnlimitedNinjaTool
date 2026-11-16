//! Beginner discovery of complete sets at their highest recorded refinement.
//! Numeric effects belong to one coherent wearer; triggered states are a separate capability.
use crate::mechanical_discovery::{
    self as mechanical, MechanicalLayer, MechanicalMetric, MechanicalProfile, MechanicalValue,
    MechanicalWitness,
};
use crate::{AppResult, catalogue::CatalogueSnapshot, strategic_discovery::DiscoveryIndex};
use domain::*;
use engine::{ninja_build::ninja_actor, strategic::*, target_candidates};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub const MODEL: &str = "complete-set-discovery-v1";
// Complete-set comparisons additionally include the bearer's Weaken Enemy Attack.
// Ninja discovery continues to use MechanicalMetric::ALL unchanged.
fn numerical_metrics() -> impl Iterator<Item = MechanicalMetric> {
    MechanicalMetric::ALL
        .into_iter()
        .chain([MechanicalMetric::WeakenEnemyAttack])
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearProfile {
    Tanking,
    Damage,
    AntiControl,
    CcBoost,
    StateApplication,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StateDestination {
    #[default]
    Any,
    Friendly,
    Enemies,
    Both,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GearSide {
    Wearer,
    Friendly,
    Enemies,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearRequest {
    pub kind: EntityKind,
    pub profiles: Vec<GearProfile>,
    pub min_band: Band,
    #[serde(default)]
    pub layer: Option<MechanicalLayer>,
    #[serde(default)]
    pub state_destination: Option<StateDestination>,
    #[serde(default)]
    pub match_count: Option<usize>,
}
impl GearRequest {
    fn count(&self) -> usize {
        self.profiles.len()
            + usize::from(
                self.profiles.contains(&GearProfile::StateApplication)
                    && self.state_destination == Some(StateDestination::Both),
            )
    }
    fn validate(&self) -> AppResult<()> {
        if self.kind == EntityKind::Ninja
            || self.profiles.is_empty()
            || self.profiles.iter().collect::<BTreeSet<_>>().len() != self.profiles.len()
        {
            return Err("Choose Equipment/Accessories and distinct nonempty profiles".into());
        }
        if !matches!(
            self.min_band,
            Band::Minor | Band::Moderate | Band::High | Band::VeryHigh
        ) || self.layer == Some(MechanicalLayer::AntiControl)
        {
            return Err("Invalid minimum or layer for complete-set discovery".into());
        }
        if self.match_count.is_some_and(|k| k == 0 || k > self.count()) {
            return Err("Invalid Match count".into());
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct StateApplication {
    pub status_id: Option<String>,
    pub name: String,
    pub side: GearSide,
    pub removal_policy: Option<RemovalPolicy>,
    pub trigger: String,
    pub chance: Option<f64>,
    pub chance_semantics: String,
    pub chance_scope: Option<String>,
    pub duration_rounds: Option<u32>,
    pub description: Option<String>,
    pub intensity: Value,
    pub mechanics: Value,
    pub target: Value,
    pub source: String,
    pub locator: String,
    pub contribution: Option<f64>,
    pub notes: Vec<String>,
    pub choice_group: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct GearRequirement {
    pub profile: GearProfile,
    pub side: GearSide,
    pub band: Band,
    pub present: bool,
    pub meets_minimum: bool,
    pub layer: Option<MechanicalLayer>,
    pub value: Option<f64>,
    pub normalization: Option<Normalization>,
    pub distinct_states: usize,
    pub nonremovable_states: usize,
    pub provisional: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct GearCard {
    pub entity: EntityRef,
    pub stage: Stage,
    pub portrait_id: Option<String>,
    pub requirements: Vec<GearRequirement>,
    pub met: usize,
    pub total: usize,
    pub required: usize,
    pub wearer: String,
    pub nature: Nature,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atk_def_tie_break: Option<AtkDefTieBreak>,
}
#[derive(Debug, Clone, Serialize)]
pub struct AtkDefTieBreak {
    pub defense_ratio: f64,
    pub suppression_ratio: f64,
    pub index: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct GearResponse {
    pub model: String,
    pub catalogue: String,
    pub kind: EntityKind,
    pub evaluated: usize,
    pub total: usize,
    pub cards: Vec<GearCard>,
    pub unclassified_states: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct GearExplanation {
    pub model: String,
    pub catalogue: String,
    pub card: GearCard,
    pub values: Vec<MechanicalValue>,
    pub layers: Vec<mechanical::ProfileAssessment>,
    pub control_rate: f64,
    pub hp_survivability: f64,
    pub states: Vec<StateApplication>,
    pub notes: Vec<String>,
    pub numerical_evidence: Value,
}
#[derive(Clone)]
struct Row {
    witness: MechanicalWitness,
    control_rate: f64,
    control_band: Band,
    control_normalization: Option<Normalization>,
    evidence: Value,
}
struct Entry {
    entity: EntityRef,
    stage: Stage,
    portrait_id: Option<String>,
    rows: Vec<Row>,
    states: Vec<StateApplication>,
    notes: Vec<String>,
}
pub struct GearIndex {
    entries: Vec<Entry>,
    populations: BTreeMap<(EntityKind, String), PopulationStats>,
}
struct Bonus<'a> {
    unit: String,
    stage: &'a Stage,
    effects: &'a [Effect],
    extra: &'a Extensions,
    source: Option<&'a str>,
}

fn bonuses_with_stats<'a>(
    content: &'a Content,
    stats: &StatCatalogue,
) -> AppResult<(EntitySignals, Vec<Bonus<'a>>)> {
    let mut selected = vec![];
    let mut signals = match content {
        Content::EquipmentSetDefinition(d) => {
            let stages = equipment_stages(d)?;
            let max = stages.last().ok_or("Set has no recorded stage")?;
            for threshold in engine::equipment_build::EQUIPMENT_THRESHOLDS {
                if let Some(b) = stages
                    .iter()
                    .rev()
                    .find_map(|s| engine::equipment_build::recorded_set_bonus(d, threshold, s))
                {
                    selected.push(Bonus {
                        unit: format!("SET_{threshold}"),
                        stage: &b.stage,
                        effects: &b.effects,
                        extra: &b.extra,
                        source: b.source_text.as_deref(),
                    });
                }
            }
            equipment_signals(d, max, stats)?
        }
        Content::AccessorySetDefinition(d) => {
            let stages = accessory_stages(d)?;
            let max = stages.last().ok_or("Set has no recorded stage")?;
            for (family, slots) in ACCESSORY_PAIRS {
                if let Some(b) = engine::accessory_build::select_pair_bonus(
                    d,
                    slots,
                    &[max.clone(), max.clone()],
                )? {
                    selected.push(Bonus {
                        unit: format!("PAIR_{family:?}"),
                        stage: &b.stage,
                        effects: &b.effects,
                        extra: &b.extra,
                        source: b.source_text.as_deref(),
                    });
                }
            }
            if let Some(b) = engine::accessory_build::select_full_bonus(d, &vec![max.clone(); 8])? {
                selected.push(Bonus {
                    unit: "FULL_SET".into(),
                    stage: &b.stage,
                    effects: &b.effects,
                    extra: &b.extra,
                    source: b.source_text.as_deref(),
                });
            }
            accessory_signals(d, max, stats)?
        }
        _ => return Err("Complete-set discovery cannot evaluate a Ninja".into()),
    };
    signals
        .atoms
        .retain(|a| !matches!(a.unit.class(), UnitClass::EquipmentSet { pieces } if pieces != 6));
    Ok((signals, selected))
}
fn text(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|k| value.get(k).and_then(Value::as_str).map(str::to_string))
}
fn trigger(raw: &str) -> String {
    if raw.contains("ATTACKED")
        || raw.contains("RECEIVED_ATTACK")
        || raw.contains("ATTACK_RECEIVED")
    {
        "ON_ATTACKED"
    } else if raw.contains("SKILL") {
        "ON_SKILL"
    } else if raw.contains("ATTACK") {
        "ON_ATTACK"
    } else {
        raw
    }
    .into()
}
fn target_side(target: &Value, row: &Value) -> Option<GearSide> {
    match text(target, &["side", "pool", "team"])
        .or_else(|| text(row, &["target_team"]))
        .as_deref()
    {
        Some("SELF" | "ALLY" | "ALLIES") => Some(GearSide::Friendly),
        Some("ENEMY" | "ENEMIES") => Some(GearSide::Enemies),
        _ => None,
    }
}
fn removal(row: &Value, status: Option<&StatusDefinition>) -> Option<RemovalPolicy> {
    row.get("removal_policy")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .or_else(|| {
            row.get("cleansable").and_then(Value::as_bool).map(|b| {
                if b {
                    RemovalPolicy::Cleansable
                } else {
                    RemovalPolicy::Uncleansable
                }
            })
        })
        .or_else(|| status.and_then(|s| s.removal_policy))
}
fn state_row(
    row: &Value,
    target: Value,
    raw_trigger: &str,
    registry: &StatCatalogue,
    locator: String,
    source: String,
) -> Option<StateApplication> {
    let identity = text(row, &["status_id", "canonical_status_id"]);
    let name = text(
        row,
        &[
            "normalized_status",
            "canonical_status_name",
            "raw_status_name",
            "status_observed",
            "status_raw",
        ],
    );
    let status = identity
        .as_deref()
        .or(name.as_deref())
        .and_then(|s| registry.status(s));
    let name = status
        .map(|s| s.display_name.clone())
        .or(name)
        .or(identity.clone())?;
    let side = target_side(&target, row)?;
    let removal_policy = removal(row, status);
    let chance = row
        .get("chance_percent")
        .or_else(|| row.get("chance"))
        .and_then(Value::as_f64);
    let cc = status.is_some_and(|s| s.is_cc())
        || matches!(
            text(row, &["status_kind", "category"]).as_deref(),
            Some("CC" | "CROWD_CONTROL")
        )
        || row.get("cc_attempt").is_some_and(|v| !v.is_null());
    let semantics = if chance.is_none() {
        "NO_EXPLICIT_PROC"
    } else if row.get("application_rate_policy").is_some() {
        "CC_APPLICATION_RATE"
    } else if cc {
        "CC_PERCENTAGE_UNRESOLVED"
    } else {
        "ACTIVATION_PROC"
    };
    let mut notes = vec![];
    if matches!(
        semantics,
        "CC_APPLICATION_RATE" | "CC_PERCENTAGE_UNRESOLVED"
    ) {
        notes.push("Published CC percentage is retained; it is not a final success probability. Capacity assessment is provisional.".into());
    }
    if row
        .get("conditions")
        .and_then(Value::as_array)
        .is_some_and(|v| !v.is_empty())
    {
        notes
            .push("Additional activation conditions apply; no battle frequency is assumed.".into());
    }
    let weight = match removal_policy {
        Some(RemovalPolicy::Uncleansable | RemovalPolicy::Undispellable) => Some(3.),
        Some(RemovalPolicy::Cleansable) => Some(1.),
        _ => None,
    };
    let factor = if semantics == "ACTIVATION_PROC" {
        chance
            .filter(|p| (0. ..=100.).contains(p))
            .map(|p| p / 100.)
    } else {
        Some(1.)
    };
    if weight.is_none() {
        notes.push("Removal policy unknown: no persistence weight is invented.".into());
    }
    Some(StateApplication {
        status_id: status.map(|s| s.id.clone()).or(identity),
        name,
        side,
        removal_policy,
        trigger: trigger(raw_trigger),
        chance,
        chance_semantics: semantics.into(),
        chance_scope: text(row, &["chance_scope"]),
        description: status
            .and_then(|s| s.help.as_ref())
            .map(|h| h.description.clone()),
        intensity: row
            .get("intensity")
            .or_else(|| row.get("magnitude"))
            .cloned()
            .unwrap_or(Value::Null),
        mechanics: row
            .get("normalized_status_effects")
            .cloned()
            .unwrap_or_else(|| status.map(|s| json!(s.mechanics)).unwrap_or(Value::Null)),
        duration_rounds: row
            .get("duration_rounds")
            .and_then(Value::as_u64)
            .and_then(|n| n.try_into().ok()),
        target,
        source,
        locator,
        contribution: weight.zip(factor).map(|(w, p)| w * p),
        notes,
        choice_group: row
            .pointer("/cc_attempt/choice/group_id")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}
fn states(
    bonuses: &[Bonus<'_>],
    registry: &StatCatalogue,
) -> AppResult<(Vec<StateApplication>, Vec<String>)> {
    let mut out = vec![];
    let mut notes = vec![];
    for b in bonuses {
        for effect in b.effects {
            for (i, action) in effect.actions.iter().enumerate() {
                if let EffectAction::ApplyStatus { payload } = action {
                    let mut row = serde_json::to_value(payload)?;
                    row["chance"] = json!(effect.chance);
                    row["chance_scope"] = json!(effect.chance_scope);
                    row["conditions"] = json!(effect.conditions);
                    row["cc_attempt"] = json!(effect.cc_attempt);
                    if let Some(a) = state_row(
                        &row,
                        serde_json::to_value(&effect.target)?,
                        &format!("{:?}", effect.trigger).to_uppercase(),
                        registry,
                        format!("{}@{}/{}/actions/{i}", b.unit, b.stage.0, effect.id.0),
                        effect
                            .source_text
                            .as_deref()
                            .or(b.source)
                            .unwrap_or("")
                            .into(),
                    ) {
                        out.push(a);
                    }
                }
            }
        }
        if let Some(raw) = b
            .extra
            .get("documented_mechanics_json")
            .and_then(Value::as_str)
        {
            let document: Value = match serde_json::from_str(raw) {
                Ok(value) => value,
                Err(error) => {
                    notes.push(format!(
                        "{}@{}: documented state data could not be read: {error}",
                        b.unit, b.stage.0
                    ));
                    continue;
                }
            };
            let rows = document
                .get("effects")
                .or_else(|| document.get("mechanics"))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(i, row)| (i.to_string(), row))
                .chain(
                    document
                        .get("mechanic")
                        .filter(|v| v.is_object())
                        .map(|row| ("mechanic".into(), row)),
                );
            for (locator, row) in rows {
                let explicit = matches!(
                    text(row, &["type", "kind"]).as_deref(),
                    Some("APPLY_STATUS")
                );
                let legacy = row.get("type").is_none()
                    && row.get("kind").is_none()
                    && row.get("status_raw").is_some()
                    && row.get("normalized_status").is_some();
                if !explicit && !legacy {
                    continue;
                }
                let target = row
                    .get("normalized_selector")
                    .or_else(|| row.get("target"))
                    .cloned()
                    .unwrap_or(Value::Null);
                let raw_trigger = text(row, &["normalized_trigger", "trigger"])
                    .unwrap_or_else(|| "UNKNOWN".into());
                let source = text(
                    row,
                    &[
                        "raw_text",
                        "raw_source_clause",
                        "source_clause_raw",
                        "status_raw",
                    ],
                )
                .filter(|_| locator != "mechanic" || b.source.is_none())
                .or_else(|| b.source.map(str::to_string))
                .unwrap_or_default();
                if let Some(a) = state_row(
                    row,
                    target,
                    &raw_trigger,
                    registry,
                    format!("{}@{}/documented/{locator}", b.unit, b.stage.0),
                    source.clone(),
                ) {
                    // Documentation often mirrors a structured action. Deduplicate the application,
                    // retaining separate Self/Ally clauses with different procs/targets.
                    if !out.iter().any(|old: &StateApplication| {
                        old.name == a.name
                            && old.side == a.side
                            && old.chance == a.chance
                            && old.trigger == a.trigger
                            && old
                                .locator
                                .starts_with(&format!("{}@{}/", b.unit, b.stage.0))
                    }) {
                        out.push(a);
                    }
                } else {
                    notes.push(format!(
                        "{}@{}: documented state has unresolved identity or target: {}",
                        b.unit, b.stage.0, source
                    ));
                }
            }
        } else if let Some(source) = b.source {
            // Only a named registry identity in an explicit original "enter ... state" clause.
            // This descriptive fallback adds no inferred mechanics, magnitude or final chance.
            let normalized = source.split_whitespace().collect::<Vec<_>>().join(" ");
            let lower = normalized.to_lowercase();
            if let Some((_, clause)) = lower.split_once("enter ") {
                let mut found = false;
                for status in &registry.statuses {
                    let name = status.display_name.to_lowercase();
                    let short = name.strip_suffix(" state").unwrap_or(&name);
                    if !clause.starts_with(&format!("{short} state")) && !clause.starts_with(&name)
                    {
                        continue;
                    }
                    let side = if lower.contains("enem") {
                        "ENEMY"
                    } else if lower.contains("ally") || lower.contains("allies") {
                        "ALLY"
                    } else if lower.contains("self") {
                        "SELF"
                    } else {
                        "UNKNOWN"
                    };
                    if lower.contains("chance") {
                        notes.push(format!(
                            "{}: original state clause has an unparsed activation percentage",
                            b.unit
                        ));
                        break;
                    }
                    let row = json!({"status_id":status.id, "duration_rounds":null});
                    let raw_trigger = if lower.contains("after releasing skill")
                        || lower.contains("after using skill")
                    {
                        "ON_SKILL"
                    } else if lower.contains("attacked") || lower.contains("hit") {
                        "ON_ATTACKED"
                    } else if lower.contains("after attacking") {
                        "ON_ATTACK"
                    } else {
                        "UNKNOWN"
                    };
                    if let Some(mut a) = state_row(
                        &row,
                        json!({"side":side,"original":normalized}),
                        raw_trigger,
                        registry,
                        format!("{}@{}/original-named-state", b.unit, b.stage.0),
                        source.into(),
                    ) {
                        a.notes.push("Named application read from original source; selector details remain in the original text.".into());
                        if !out.iter().any(|old| {
                            old.name == a.name
                                && old.side == a.side
                                && old
                                    .locator
                                    .starts_with(&format!("{}@{}/", b.unit, b.stage.0))
                        }) {
                            out.push(a);
                        }
                        found = true;
                    }
                    break;
                }
                if !found {
                    notes.push(format!(
                        "{}: original application clause not fully represented: {}",
                        b.unit, source
                    ));
                }
            }
        }
    }
    Ok((out, notes))
}
fn state_score(apps: &[StateApplication], side: GearSide) -> (f64, usize, usize, bool) {
    let mut ordinary: BTreeMap<String, (f64, bool)> = BTreeMap::new();
    let mut alternatives: BTreeMap<String, (f64, bool)> = BTreeMap::new();
    let mut provisional = false;
    for a in apps.iter().filter(|a| a.side == side) {
        provisional |= a.contribution.is_none() || a.chance_semantics.contains("CC_");
        let Some(value) = a.contribution else {
            continue;
        };
        let map = if a.choice_group.is_some() {
            &mut alternatives
        } else {
            &mut ordinary
        };
        let key = a
            .choice_group
            .as_ref()
            .map(|group| format!("{}:{group}", a.locator.split('/').next().unwrap_or("")))
            .unwrap_or_else(|| a.status_id.clone().unwrap_or_else(|| a.name.clone()));
        let row = map.entry(key).or_insert((0., false));
        if value > row.0 {
            *row = (
                value,
                matches!(
                    a.removal_policy,
                    Some(RemovalPolicy::Uncleansable | RemovalPolicy::Undispellable)
                ),
            );
        }
    }
    let values: Vec<_> = ordinary.values().chain(alternatives.values()).collect();
    (
        values.iter().map(|r| r.0).sum(),
        values.len(),
        values.iter().filter(|r| r.1).count(),
        provisional,
    )
}
fn build(snapshot: &CatalogueSnapshot) -> AppResult<GearIndex> {
    let mut entries = vec![];
    for content in &snapshot.contents {
        let id = match content {
            Content::EquipmentSetDefinition(d) => &d.id,
            Content::AccessorySetDefinition(d) => &d.id,
            _ => continue,
        };
        if snapshot.is_archived(id) {
            continue;
        }
        let (signals, selected) = bonuses_with_stats(content, &snapshot.stats)?;
        let (apps, mut notes) = states(&selected, &snapshot.stats)?;
        notes.extend(
            signals
                .not_evaluated
                .iter()
                .map(|n| format!("{}: {}", n.location, n.text)),
        );
        let mut wearers: BTreeMap<Vec<usize>, (Actor, String)> = BTreeMap::new();
        for ninja in snapshot.contents.iter().filter_map(|c| {
            if let Content::NinjaDefinition(n) = c {
                (!snapshot.is_archived(&n.id)).then_some(n)
            } else {
                None
            }
        }) {
            for nature in Nature::ALL {
                let actor = ninja_actor(
                    ninja,
                    &ProfileNinja {
                        character_id: ninja.id.clone(),
                        nature: *nature,
                        awakening_stage: Stage::default(),
                        opponent: None,
                    },
                );
                let key = signals
                    .atoms
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| {
                        a.recipients.selector.side != domain::Side::Enemy
                            && !target_candidates(
                                &a.recipients.selector,
                                &actor,
                                std::slice::from_ref(&actor),
                            )
                            .is_empty()
                    })
                    .map(|(i, _)| i)
                    .collect();
                wearers.entry(key).or_insert((actor, ninja.name.clone()));
            }
        }
        if wearers.is_empty() {
            notes.push(
                "No real active wearer metadata is available to certify restricted bonuses.".into(),
            );
        }
        let mut rows = vec![];
        for (wearer, name) in wearers.into_values() {
            let projector =
                NinjaImpactProjector::for_full_set(&signals, wearer.clone(), &snapshot.stats)?;
            let envelope = projector.general_envelope(&ImpactRequest {
                recipient: ImpactRecipient::SelfOnly,
                nature: ImpactNaturePolicy::Fixed {
                    nature: wearer.nature,
                },
                opponent: None,
                tier: Tier::Base,
            })?;
            let first = &envelope.scenarios[0].impact;
            let values = numerical_metrics()
                .map(|metric| {
                    let floor = envelope
                        .scenarios
                        .iter()
                        .map(|s| mechanical::metric_number(&s.impact, metric))
                        .min_by(f64::total_cmp)
                        .unwrap_or(0.);
                    let max = envelope
                        .scenarios
                        .iter()
                        .map(|s| mechanical::metric_number(&s.impact, metric))
                        .max_by(f64::total_cmp)
                        .unwrap_or(0.);
                    MechanicalValue {
                        metric,
                        general_floor: floor,
                        matchup_max: max,
                        band: Band::None,
                        normalization: None,
                        state: "Unbanded".into(),
                    }
                })
                .collect();
            let control_rate: f64 = signals.atoms.iter().filter(|a| {
                matches!(&a.signal, Signal::Stat{stat_id,operation:Operation::AddPercentPoints | Operation::ReducePercentPoints,metadata,..} if canonical_stat_id(&stat_id.0)=="stat:control_rate" && metadata.is_empty()) && a.unscored_reason.is_none()
                && matches!(a.availability.level,AvailabilityLevel::Static | AvailabilityLevel::Formation)
                && !target_candidates(&a.recipients.selector,&wearer,std::slice::from_ref(&wearer)).is_empty()
            }).map(|a|a.value.unwrap_or(0.)).sum();
            rows.push(Row {
                witness: MechanicalWitness {
                    side: mechanical::Side::SelfOnly,
                    recipient: wearer,
                    recipient_name: name,
                    equivalent_recipients: vec![],
                    natures: vec![],
                    values,
                    profiles: vec![],
                    hp_survivability: first.survivability.hp.value,
                    robustness: first.robustness.clone(),
                    requirements: vec![],
                    cc: None,
                },
                control_rate,
                control_band: Band::None,
                control_normalization: None,
                evidence: serde_json::to_value(&envelope)?,
            });
        }
        entries.push(Entry {
            entity: signals.entity,
            stage: signals.stage,
            portrait_id: snapshot
                .assets
                .entity_assets
                .iter()
                .find(|r| r.entity_id.0 == id.0 && r.role == AssetRole::Portrait)
                .map(|r| r.asset_id.as_str().to_string()),
            rows,
            states: apps,
            notes,
        });
    }
    let mut populations = BTreeMap::new();
    for kind in [EntityKind::Equipment, EntityKind::Accessory] {
        let pool: Vec<_> = entries.iter().filter(|e| e.entity.kind == kind).collect();
        for key in numerical_metrics().map(|m| format!("{m:?}")).chain([
            "CONTROL_RATE".into(),
            "STATES_FRIENDLY".into(),
            "STATES_ENEMIES".into(),
        ]) {
            let numbers = pool
                .iter()
                .map(|e| match key.as_str() {
                    "STATES_FRIENDLY" => state_score(&e.states, GearSide::Friendly).0,
                    "STATES_ENEMIES" => state_score(&e.states, GearSide::Enemies).0,
                    "CONTROL_RATE" => e
                        .rows
                        .iter()
                        .map(|r| r.control_rate)
                        .max_by(f64::total_cmp)
                        .unwrap_or(0.),
                    _ => e
                        .rows
                        .iter()
                        .flat_map(|r| {
                            r.witness
                                .values
                                .iter()
                                .filter(|v| format!("{:?}", v.metric) == key)
                                .map(|v| v.general_floor)
                        })
                        .max_by(f64::total_cmp)
                        .unwrap_or(0.),
                })
                .filter(|v| *v > 0.)
                .collect();
            populations.insert(
                (kind, key),
                PopulationStats::new(numbers, pool.len(), &NormalizationConfig::default()),
            );
        }
    }
    for entry in &mut entries {
        for row in &mut entry.rows {
            for v in &mut row.witness.values {
                let config = NormalizationConfig {
                    // Gear Tanking ATK/DEF must satisfy BOTH percentile and magnitude guards.
                    // Being an outlier alone must not turn a modest relative gain Exceptional.
                    outlier_unlocks_exceptional: !matches!(
                        v.metric,
                        MechanicalMetric::DefensePhysical
                            | MechanicalMetric::DefenseStrategy
                            | MechanicalMetric::EnemyAttack
                            | MechanicalMetric::WeakenEnemyAttack
                    ),
                    ..NormalizationConfig::default()
                };
                (v.band, v.normalization, v.state) = mechanical::band_value_with_config(
                    v.general_floor,
                    &populations[&(entry.entity.kind, format!("{:?}", v.metric))],
                    &config,
                );
            }
            for profile in [
                MechanicalProfile::Tanking,
                MechanicalProfile::Damage,
                MechanicalProfile::AntiControl,
            ] {
                row.witness
                    .profiles
                    .push(mechanical::assessment(&row.witness, profile));
            }
            (row.control_band, row.control_normalization, _) = mechanical::band_value(
                row.control_rate,
                &populations[&(entry.entity.kind, "CONTROL_RATE".into())],
            );
        }
    }
    Ok(GearIndex {
        entries,
        populations,
    })
}
fn quality(card: &GearCard) -> [usize; 6] {
    let mut score = [0; 6];
    score[0] = card.met;
    for r in &card.requirements {
        if r.band != Band::None {
            score[6 - r.band.rank() as usize] += 1;
        }
    }
    score
}
fn atk_def_tie_break(row: &Row, q: &GearRequest) -> Option<AtkDefTieBreak> {
    if q.profiles != [GearProfile::Tanking] || q.layer != Some(MechanicalLayer::AttackDefense) {
        return None;
    }
    let ratio = |metric| {
        row.witness
            .values
            .iter()
            .find(|v| v.metric == metric)
            .and_then(|v| {
                v.normalization
                    .as_ref()
                    .map(|n| (v.general_floor, n.population_median))
            })
            .filter(|(_, median)| *median > 0.)
            .map_or(0., |(value, median)| (value / median).max(0.))
    };
    // Physical/strategy DEF are alternatives, and both forms of suppression are
    // alternatives. Do not double-count channels or mix nominal percentages.
    let defense_ratio =
        ratio(MechanicalMetric::DefensePhysical).max(ratio(MechanicalMetric::DefenseStrategy));
    let suppression_ratio =
        ratio(MechanicalMetric::EnemyAttack).max(ratio(MechanicalMetric::WeakenEnemyAttack));
    Some(AtkDefTieBreak {
        defense_ratio,
        suppression_ratio,
        index: defense_ratio.sqrt() * suppression_ratio.sqrt(),
    })
}
fn tie_index(card: &GearCard) -> f64 {
    card.atk_def_tie_break.as_ref().map_or(0., |t| t.index)
}
impl GearIndex {
    fn state_requirement(&self, entry: &Entry, side: GearSide, q: &GearRequest) -> GearRequirement {
        let (value, count, persistent, provisional) = state_score(&entry.states, side);
        let key = if side == GearSide::Friendly {
            "STATES_FRIENDLY"
        } else {
            "STATES_ENEMIES"
        };
        let (band, normalization, _) =
            mechanical::band_value(value, &self.populations[&(entry.entity.kind, key.into())]);
        GearRequirement {
            profile: GearProfile::StateApplication,
            side,
            band,
            present: value > 0.,
            meets_minimum: band >= q.min_band,
            layer: None,
            value: Some(value),
            normalization,
            distinct_states: count,
            nonremovable_states: persistent,
            provisional,
        }
    }
    fn card(&self, entry: &Entry, row: &Row, q: &GearRequest) -> GearCard {
        let mut requirements = vec![];
        for p in &q.profiles {
            if *p == GearProfile::StateApplication {
                let own = self.state_requirement(entry, GearSide::Friendly, q);
                let enemy = self.state_requirement(entry, GearSide::Enemies, q);
                match q.state_destination.unwrap_or_default() {
                    StateDestination::Friendly => requirements.push(own),
                    StateDestination::Enemies => requirements.push(enemy),
                    StateDestination::Both => requirements.extend([own, enemy]),
                    StateDestination::Any => requirements.push(
                        if (own.band, own.value.unwrap_or(0.))
                            >= (enemy.band, enemy.value.unwrap_or(0.))
                        {
                            own
                        } else {
                            enemy
                        },
                    ),
                }
                continue;
            }
            let (band, layer, value, normalization) = if *p == GearProfile::CcBoost {
                (
                    row.control_band,
                    None,
                    Some(row.control_rate),
                    row.control_normalization.clone(),
                )
            } else {
                let mp = match p {
                    GearProfile::Tanking => MechanicalProfile::Tanking,
                    GearProfile::Damage => MechanicalProfile::Damage,
                    _ => MechanicalProfile::AntiControl,
                };
                let a = row
                    .witness
                    .profiles
                    .iter()
                    .find(|a| a.profile == mp)
                    .unwrap();
                let layer = a
                    .layers
                    .iter()
                    .find(|l| {
                        q.layer
                            .is_none_or(|wanted| !mp.uses_layer() || l.layer == wanted)
                    })
                    .unwrap();
                let value = layer
                    .components
                    .iter()
                    .filter_map(|m| row.witness.values.iter().find(|v| v.metric == *m))
                    .max_by_key(|v| v.band)
                    .unwrap();
                (
                    layer.band,
                    Some(layer.layer),
                    Some(value.general_floor),
                    value.normalization.clone(),
                )
            };
            let present = if *p == GearProfile::CcBoost {
                row.control_rate > 0.
            } else {
                let mp = match p {
                    GearProfile::Tanking => MechanicalProfile::Tanking,
                    GearProfile::Damage => MechanicalProfile::Damage,
                    _ => MechanicalProfile::AntiControl,
                };
                row.witness
                    .profiles
                    .iter()
                    .find(|a| a.profile == mp)
                    .unwrap()
                    .layers
                    .iter()
                    .filter(|l| {
                        q.layer
                            .is_none_or(|wanted| !mp.uses_layer() || l.layer == wanted)
                    })
                    .any(|l| {
                        l.components.iter().any(|m| {
                            row.witness
                                .values
                                .iter()
                                .any(|v| v.metric == *m && v.general_floor > 0.)
                        })
                    })
            };
            requirements.push(GearRequirement {
                profile: *p,
                side: GearSide::Wearer,
                band,
                present,
                meets_minimum: band >= q.min_band,
                layer,
                value,
                normalization,
                distinct_states: 0,
                nonremovable_states: 0,
                provisional: false,
            });
        }
        let met = requirements.iter().filter(|r| r.meets_minimum).count();
        GearCard {
            entity: entry.entity.clone(),
            stage: entry.stage.clone(),
            portrait_id: entry.portrait_id.clone(),
            total: requirements.len(),
            required: q.match_count.unwrap_or(requirements.len()),
            requirements,
            met,
            wearer: row.witness.recipient_name.clone(),
            nature: row.witness.recipient.nature,
            atk_def_tie_break: atk_def_tie_break(row, q),
        }
    }
    fn best<'a>(&self, entry: &'a Entry, q: &GearRequest) -> Option<(GearCard, &'a Row)> {
        entry
            .rows
            .iter()
            .map(|r| (self.card(entry, r, q), r))
            .max_by(|(a, _), (b, _)| {
                a.requirements
                    .iter()
                    .filter(|r| r.present)
                    .count()
                    .cmp(&b.requirements.iter().filter(|r| r.present).count())
                    .then_with(|| quality(a).cmp(&quality(b)))
                    .then_with(|| tie_index(a).total_cmp(&tie_index(b)))
            })
    }
}
impl DiscoveryIndex {
    fn gear_index(&self) -> AppResult<Arc<GearIndex>> {
        let mut cache = self.gear.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(index) = cache.as_ref() {
            return Ok(index.clone());
        }
        let index = Arc::new(build(&self.snapshot)?);
        *cache = Some(index.clone());
        Ok(index)
    }
    pub fn discover_gear(&self, q: &GearRequest) -> AppResult<GearResponse> {
        q.validate()?;
        let index = self.gear_index()?;
        let entries: Vec<_> = index
            .entries
            .iter()
            .filter(|e| e.entity.kind == q.kind)
            .collect();
        let mut cards: Vec<_> = entries
            .iter()
            .filter_map(|e| index.best(e, q))
            .map(|(c, _)| c)
            .filter(|c| c.requirements.iter().all(|r| r.present) && c.met >= c.required)
            .collect();
        cards.sort_by(|a, b| {
            quality(b)
                .cmp(&quality(a))
                .then_with(|| tie_index(b).total_cmp(&tie_index(a)))
                .then_with(|| {
                    // One comparable scalar may refine ties; different profiles are never fused.
                    if q.profiles.len() == 1
                        && (q.profiles[0] == GearProfile::CcBoost
                            || q.profiles[0] == GearProfile::AntiControl
                            || matches!(
                                q.layer,
                                Some(MechanicalLayer::DrAir | MechanicalLayer::FinalDamage)
                            ))
                    {
                        b.requirements[0]
                            .value
                            .unwrap_or(0.)
                            .total_cmp(&a.requirements[0].value.unwrap_or(0.))
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .then_with(|| a.entity.name.cmp(&b.entity.name))
                .then_with(|| a.entity.id.cmp(&b.entity.id))
        });
        Ok(GearResponse {
            model: MODEL.into(),
            catalogue: self.identity().to_string(),
            kind: q.kind,
            evaluated: entries.len(),
            total: cards.len(),
            cards,
            unclassified_states: entries
                .iter()
                .filter(|e| {
                    e.states.iter().any(|a| a.contribution.is_none())
                        || e.notes.iter().any(|s| {
                            s.contains("not fully represented")
                                || s.contains("unresolved identity")
                                || s.contains("could not be read")
                        })
                })
                .count(),
        })
    }
    pub fn explain_gear(&self, id: &ContentId, q: &GearRequest) -> AppResult<GearExplanation> {
        q.validate()?;
        let index = self.gear_index()?;
        let entry = index
            .entries
            .iter()
            .find(|e| &e.entity.id == id && e.entity.kind == q.kind)
            .ok_or("Set is unavailable in this catalogue/category")?;
        let (card, row) = index
            .best(entry, q)
            .ok_or("No compatible wearer context available")?;
        Ok(GearExplanation {
            model: MODEL.into(),
            catalogue: self.identity().to_string(),
            card,
            values: row.witness.values.clone(),
            layers: row.witness.profiles.clone(),
            control_rate: row.control_rate,
            hp_survivability: row.witness.hp_survivability,
            states: entry.states.clone(),
            notes: entry.notes.clone(),
            numerical_evidence: row.evidence.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn application(
        name: &str,
        removal: Option<RemovalPolicy>,
        chance: Option<f64>,
        cc: bool,
    ) -> StateApplication {
        let registry: StatCatalogue =
            serde_json::from_str(include_str!("../../../data/intake/package/stats.json")).unwrap();
        state_row(&json!({"status_id":name,"removal_policy":removal,"chance":chance,"category":if cc {"CC"} else {"BUFF"}}),json!({"side":"ENEMY"}),"ON_SKILL",&registry,format!("SET_6@BASE/{name}"),"original".into()).unwrap()
    }
    #[test]
    fn persistence_and_confirmed_proc_are_independent_from_cc_rates_and_unknowns() {
        let a = application(
            "state:a",
            Some(RemovalPolicy::Uncleansable),
            Some(10.),
            false,
        );
        assert!((a.contribution.unwrap() - 0.3).abs() < 1e-9);
        assert_eq!(
            application("state:b", Some(RemovalPolicy::Cleansable), Some(10.), false).contribution,
            Some(0.1)
        );
        assert_eq!(
            application("state:c", Some(RemovalPolicy::Undispellable), None, false).contribution,
            Some(3.)
        );
        assert_eq!(
            application("state:d", Some(RemovalPolicy::Special), None, false).contribution,
            None
        );
        assert_eq!(application("state:e", None, None, false).contribution, None);
        let cc = application(
            "state:cc",
            Some(RemovalPolicy::Uncleansable),
            Some(110.),
            true,
        );
        assert_eq!(cc.contribution, Some(3.));
        assert_eq!(cc.chance, Some(110.));
        assert_ne!(cc.chance_semantics, "ACTIVATION_PROC");
    }
    #[test]
    fn repeats_targets_and_alternative_outcomes_do_not_inflate_state_count() {
        let a = application("state:a", Some(RemovalPolicy::Uncleansable), None, false);
        let mut again = a.clone();
        again.target = json!({"side":"ENEMY","quantity":6});
        assert_eq!(
            state_score(&[a.clone(), again], GearSide::Enemies),
            (3., 1, 1, false)
        );
        let mut b = application("state:b", Some(RemovalPolicy::Cleansable), None, false);
        let mut a = a;
        a.choice_group = Some("or".into());
        b.choice_group = Some("or".into());
        assert_eq!(state_score(&[a, b], GearSide::Enemies), (3., 1, 1, false));
    }
}
