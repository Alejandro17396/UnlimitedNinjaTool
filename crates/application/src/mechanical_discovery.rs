//! Ninja-only discovery over coherent mechanical contexts. Legacy index/profile objects are read
//! for atoms/stages only; their bands, populations, ranking and queries are never mutated.
use crate::{
    AppResult,
    strategic_discovery::{CurrentStage, CurrentStages, DiscoveryIndex, StageChoice},
    strategic_impact::NinjaRoleFilter,
    strategic_impact_evidence::compatible_pair,
};
use domain::*;
use engine::{ninja_build::ninja_actor, strategic::*, target_candidates};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Instant,
};

pub const MODEL: &str = "ninja-mechanical-discovery-v7-cc-B-v6-B-v8";
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseMonth {
    pub year: u16,
    pub month: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleasePeriod {
    pub from: ReleaseMonth,
    pub through: ReleaseMonth,
}
impl ReleasePeriod {
    fn validate(self) -> AppResult<()> {
        if [self.from, self.through]
            .iter()
            .any(|m| m.year == 0 || m.year > 9999 || !(1..=12).contains(&m.month))
            || self.from > self.through
        {
            return Err("Release period requires valid ordered year/month boundaries".into());
        }
        Ok(())
    }
    fn contains(self, s: &SourceRows) -> bool {
        s.release_year
            .zip(s.release_month)
            .is_some_and(|(year, month)| {
                let date = ReleaseMonth { year, month };
                self.from <= date && date <= self.through
            })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BenchmarkMode {
    #[default]
    FullCatalogue,
    SelectedPeriod,
}
/// Review calibration for defensive ATK/DEF only; never a catalogue/prevalence change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AtkDefReference {
    #[default]
    Current,
    #[serde(rename = "ADJUSTED_25")]
    Adjusted25,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalScope {
    pub atk_def_reference: AtkDefReference,
    pub release_period: Option<ReleasePeriod>,
    pub eligible_ninjas: usize,
    pub unknown_dates_excluded: usize,
    pub benchmark: BenchmarkMode,
    pub reference_ninjas: usize,
    pub reference_period: Option<ReleasePeriod>,
    pub reference_build_ms: f64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MechanicalProfile {
    Tanking,
    Damage,
    AntiControl,
    CcApplication,
    CcBoost,
}
impl MechanicalProfile {
    pub fn uses_layer(self) -> bool {
        matches!(self, Self::Tanking | Self::Damage)
    }
    pub fn is_cc(self) -> bool {
        matches!(self, Self::CcApplication | Self::CcBoost)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RecipientMode {
    #[default]
    Any,
    SelfOnly,
    Allies,
    SelfAndAllies,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MechanicalLayer {
    DrAir,
    FinalDamage,
    AttackDefense,
    AntiControl,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MechanicalRequest {
    pub profiles: Vec<MechanicalProfile>,
    pub min_band: Band,
    #[serde(default)]
    pub impact: RecipientMode,
    #[serde(default)]
    pub role: NinjaRoleFilter,
    #[serde(default)]
    pub stage: StageChoice,
    #[serde(default)]
    pub layer: Option<MechanicalLayer>,
    #[serde(default)]
    pub release_period: Option<ReleasePeriod>,
    #[serde(default)]
    pub benchmark: BenchmarkMode,
    #[serde(default)]
    pub atk_def_reference: AtkDefReference,
    /// None tracks all selected requirements. Some(k) relaxes intensity, never presence.
    #[serde(default)]
    pub match_count: Option<usize>,
    #[serde(default)]
    pub profile_minimums: BTreeMap<MechanicalProfile, Band>,
    /// Explicit diagnostic preview: unclassified CC requirements never count as meeting a band.
    #[serde(default)]
    pub include_unclassified: bool,
    /// Include contextual candidates without certifying their minimum as confirmed.
    #[serde(default)]
    pub include_conditional_cc: bool,
}
impl MechanicalRequest {
    fn requirement_count(&self) -> usize {
        self.profiles
            .iter()
            .map(|p| {
                if !p.is_cc() && self.impact == RecipientMode::SelfAndAllies {
                    2
                } else {
                    1
                }
            })
            .sum()
    }
    fn minimum(&self, profile: MechanicalProfile) -> Band {
        self.profile_minimums
            .get(&profile)
            .copied()
            .unwrap_or(self.min_band)
    }
    fn has_cc(&self) -> bool {
        self.profiles.iter().any(|p| p.is_cc())
    }
    fn validate(&self) -> AppResult<()> {
        if self.profiles.is_empty() {
            return Err("Select at least one mechanical profile".into());
        }
        if self
            .profiles
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != self.profiles.len()
        {
            return Err("Mechanical profiles must be distinct".into());
        }
        if !matches!(
            self.min_band,
            Band::Minor | Band::Moderate | Band::High | Band::VeryHigh
        ) && !(self.profiles.iter().all(|p| p.is_cc())
            && matches!(self.min_band, Band::Minor | Band::Exceptional))
        {
            return Err("Shared minimum must be Minor, Moderate, High or Very High; CC also permits Exceptional".into());
        }
        if self.profile_minimums.iter().any(|(p, b)| {
            !self.profiles.contains(p)
                || !(matches!(b, Band::Moderate | Band::High | Band::VeryHigh)
                    || p.is_cc() && matches!(b, Band::Minor | Band::Exceptional))
        }) {
            return Err("Profile minimums must belong to selected profiles and use Moderate, High or Very High".into());
        }
        if self
            .match_count
            .is_some_and(|k| k == 0 || k > self.requirement_count())
        {
            return Err(
                "Match count must be between 1 and the number of selected requirements".into(),
            );
        }
        if self.layer == Some(MechanicalLayer::AntiControl) {
            return Err("Layer filter applies to Tanking/Damage, not Anti-Control".into());
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct RequirementResult {
    pub evidence_state: Option<crate::mechanical_cc_policy::CcEvidenceState>,
    pub evidence_reason: Option<String>,
    pub side: Side,
    pub profile: MechanicalProfile,
    pub layer: Option<MechanicalLayer>,
    pub band: Band,
    pub present: bool,
    pub meets_minimum: bool,
    pub minimum: Band,
    pub calibration_pending: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalFulfillment {
    pub minimum: Band,
    pub required: usize,
    pub total: usize,
    pub present: usize,
    pub met: usize,
    pub pending: usize,
    pub requirements: Vec<RequirementResult>,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalRolePosition {
    pub side: Side,
    pub metric: MechanicalMetric,
    pub role: NinjaRole,
    pub value: f64,
    pub rank_first: usize,
    pub rank_last: usize,
    pub total_candidates: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MechanicalMetric {
    DefensiveDrAir,
    OffensiveDrAir,
    DefensiveFinalDamage,
    OffensiveFinalDamage,
    AntiControl,
    DefensePhysical,
    DefenseStrategy,
    EnemyAttack,
    Attack,
    EnemyDefensePhysical,
    EnemyDefenseStrategy,
    /// Gear-only comparison of the bearer's defensive stat (ADR-005).
    /// Kept out of ALL to preserve the existing Ninja reference model.
    WeakenEnemyAttack,
}
impl MechanicalMetric {
    pub const ALL: [Self; 11] = [
        Self::DefensiveDrAir,
        Self::OffensiveDrAir,
        Self::DefensiveFinalDamage,
        Self::OffensiveFinalDamage,
        Self::AntiControl,
        Self::DefensePhysical,
        Self::DefenseStrategy,
        Self::EnemyAttack,
        Self::Attack,
        Self::EnemyDefensePhysical,
        Self::EnemyDefenseStrategy,
    ];
    fn scalar(self) -> Option<ImpactMetric> {
        Some(match self {
            Self::DefensiveDrAir => ImpactMetric::DrAirDefensive,
            Self::OffensiveDrAir => ImpactMetric::DrAirOffensive,
            Self::DefensiveFinalDamage => ImpactMetric::FinalDamageDefensive,
            Self::OffensiveFinalDamage => ImpactMetric::FinalDamageOffensive,
            Self::AntiControl => ImpactMetric::AntiControl,
            _ => return None,
        })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Side {
    SelfOnly,
    Allies,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalValue {
    pub metric: MechanicalMetric,
    pub general_floor: f64,
    pub matchup_max: f64,
    pub band: Band,
    pub normalization: Option<Normalization>,
    pub state: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct LayerAssessment {
    pub layer: MechanicalLayer,
    pub band: Band,
    pub components: Vec<MechanicalMetric>,
    pub independent_strong_components: usize,
    pub primary_component: Option<MechanicalMetric>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ProfileAssessment {
    pub profile: MechanicalProfile,
    pub band: Band,
    pub primary_layer: MechanicalLayer,
    pub layers: Vec<LayerAssessment>,
    pub breadth: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalWitness {
    pub side: Side,
    pub recipient: Actor,
    pub equivalent_recipients: Vec<Actor>,
    pub recipient_name: String,
    pub natures: Vec<Nature>,
    pub values: Vec<MechanicalValue>,
    pub profiles: Vec<ProfileAssessment>,
    pub hp_survivability: f64,
    pub robustness: Vec<RobustnessPart>,
    pub requirements: Vec<TargetSelector>,
    pub cc: Option<crate::mechanical_cc::MechanicalCcContext>,
}
#[derive(Debug, Clone)]
struct ContextRow {
    summary: MechanicalWitness,
    envelope: Arc<GeneralOpponentEnvelope>,
}
#[derive(Debug, Clone)]
struct SourceRows {
    entity: EntityRef,
    role: NinjaRole,
    stage: Stage,
    portrait_id: Option<String>,
    release_year: Option<u16>,
    release_month: Option<u8>,
    rows: Vec<ContextRow>,
    elapsed_ms: f64,
    ally_ms: f64,
    logical_recipients: usize,
    not_evaluated: Vec<NotEvaluated>,
}
#[derive(Debug, Clone, Serialize)]
pub struct PopulationRow {
    pub id: ContentId,
    pub name: String,
    pub value: f64,
    pub normalization: Option<Normalization>,
    pub band: Band,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalPopulation {
    pub side: Side,
    pub metric: MechanicalMetric,
    pub stats: PopulationStats,
    pub all_values: Vec<f64>,
    pub zero_or_negative: usize,
    pub all_median: f64,
    pub prevalence: f64,
    pub none_positive: usize,
    pub template_none_positive: usize,
    pub percentiles: [f64; 5],
    pub rows: Vec<PopulationRow>,
}
type ReferenceCache = BTreeMap<(Option<ReleasePeriod>, AtkDefReference), Arc<MechanicalReference>>;
pub struct MechanicalIndex {
    cc_sources: Mutex<BTreeMap<(ContentId, String, String), Arc<CcSource>>>,
    cc_references: Mutex<BTreeMap<Option<ReleasePeriod>, Arc<CcCalibration>>>,
    reference: Arc<MechanicalReference>,
    cohorts: Mutex<ReferenceCache>,
    max: BTreeMap<ContentId, Arc<SourceRows>>,
    stages: Mutex<BTreeMap<(ContentId, String), Arc<SourceRows>>>,
    build_ms: f64,
}
#[derive(Clone)]
struct CcSource {
    application: Vec<crate::mechanical_cc_policy::CcFeature>,
    boost: Vec<crate::mechanical_cc_policy::CcFeature>,
}
struct CcCalibration {
    application: crate::mechanical_cc_policy::CcReference,
    boost: crate::mechanical_cc_policy::CcReference,
}
struct MechanicalReference {
    populations: Vec<MechanicalPopulation>,
    ninjas: usize,
    build_ms: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalCard {
    pub entity: EntityRef,
    pub role: NinjaRole,
    pub stage: Stage,
    pub portrait_id: Option<String>,
    pub release_year: Option<u16>,
    pub release_month: Option<u8>,
    pub witnesses: Vec<MechanicalWitness>,
    pub coherent_alternatives: usize,
    pub fulfillment: MechanicalFulfillment,
    pub role_positions: Vec<MechanicalRolePosition>,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalResponse {
    pub scope: MechanicalScope,
    pub release_years: Vec<u16>,
    pub model_version: String,
    pub catalogue: String,
    pub opponent_policy: String,
    pub cards: Vec<MechanicalCard>,
    pub total: usize,
    pub evaluated: usize,
    pub omitted_current: Vec<String>,
    pub reference_stage: String,
    pub counted_contribution: String,
    pub order_note: String,
    pub index_build_ms: f64,
    pub query_ms: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct MechanicalExplanation {
    /// CC detail fixes the source build chosen by this query; receiver alternatives remain real.
    pub cc_source_nature: Option<Nature>,
    pub cc_counters: Option<BTreeMap<String, Vec<ControlCounter>>>,
    pub scope: MechanicalScope,
    pub model_version: String,
    pub entity: EntityRef,
    pub stage: Stage,
    pub witnesses: Vec<MechanicalWitness>,
    pub envelopes: Vec<GeneralOpponentEnvelope>,
    pub witness_indices: Vec<usize>,
    pub matching_witness_indices: Vec<usize>,
    pub populations: Vec<MechanicalPopulation>,
    pub elapsed_ms: f64,
    pub projection_ms: f64,
    pub ally_resolution_ms: f64,
    pub real_recipient_contexts_examined: usize,
    pub contexts_projected: usize,
    pub scope_note: String,
    pub not_evaluated: Vec<NotEvaluated>,
    pub fulfillment: MechanicalFulfillment,
    pub role_positions: Vec<MechanicalRolePosition>,
}
/// Lossless wire registry. All original atom fields are preserved once; every `atom` reference
/// resolves through this explanation's registry. The model version fixes this transport contract.
pub fn compact_explanation(e: &MechanicalExplanation) -> AppResult<serde_json::Value> {
    fn intern(
        node: &mut serde_json::Value,
        indices: &mut BTreeMap<String, usize>,
        atoms: &mut Vec<serde_json::Value>,
    ) {
        match node {
            serde_json::Value::Object(fields) => {
                for (key, value) in fields {
                    if key == "atom"
                        && value.get("provenance").is_some()
                        && value.get("entity_id").is_some()
                    {
                        let encoded = serde_json::to_string(value).unwrap();
                        let index = *indices.entry(encoded).or_insert_with(|| {
                            let i = atoms.len();
                            atoms.push(value.clone());
                            i
                        });
                        *value = serde_json::json!(index);
                    } else {
                        intern(value, indices, atoms);
                    }
                }
            }
            serde_json::Value::Array(values) => {
                for value in values {
                    intern(value, indices, atoms);
                }
            }
            _ => {}
        }
    }
    let mut value = serde_json::to_value(e)?;
    let mut atoms = vec![];
    intern(&mut value, &mut BTreeMap::new(), &mut atoms);
    value["atoms"] = serde_json::json!(atoms);
    // Identical declarative reports and statistical references repeat across real receivers.
    // Share them losslessly on the wire; this changes neither witnesses nor evaluations.
    fn share_cc(
        node: &mut serde_json::Value,
        indices: &mut BTreeMap<String, usize>,
        evidence: &mut Vec<serde_json::Value>,
    ) {
        match node {
            serde_json::Value::Object(fields) => {
                for (key, value) in fields {
                    share_cc(value, indices, evidence);
                    let report = matches!(key.as_str(), "application" | "boost")
                        && value.get("dealer").is_some();
                    let assessment =
                        matches!(key.as_str(), "application_assessment" | "boost_assessment")
                            && value.get("policy").is_some();
                    let reference =
                        matches!(key.as_str(), "reference_components" | "reference_scores")
                            && value.is_object();
                    let applications = matches!(
                        key.as_str(),
                        "own_rates" | "recipient_applications" | "applications"
                    ) && value.as_array().is_some_and(|a| !a.is_empty());
                    let counters =
                        key == "counters" && value.as_object().is_some_and(|m| !m.is_empty());
                    if report || assessment || reference || applications || counters {
                        let encoded = serde_json::to_string(value).unwrap();
                        let i = *indices.entry(encoded).or_insert_with(|| {
                            let i = evidence.len();
                            evidence.push(value.clone());
                            i
                        });
                        *value = serde_json::json!({"$cc_evidence":i});
                    }
                }
            }
            serde_json::Value::Array(items) => {
                for item in items {
                    share_cc(item, indices, evidence);
                }
            }
            _ => {}
        }
    }
    let mut evidence = vec![];
    share_cc(&mut value, &mut BTreeMap::new(), &mut evidence);
    if !evidence.is_empty() {
        value["cc_evidence"] = serde_json::json!(evidence);
    }
    Ok(value)
}

fn actor(n: &NinjaDefinition, nature: Nature) -> Actor {
    ninja_actor(
        n,
        &ProfileNinja {
            character_id: n.id.clone(),
            nature,
            awakening_stage: Stage::default(),
            opponent: None,
        },
    )
}
pub(crate) fn metric_number(c: &ContextImpact, m: MechanicalMetric) -> f64 {
    if let Some(s) = m.scalar() {
        return c.metric(s).value;
    }
    let value: f64 = c
        .attack_defense
        .components
        .iter()
        .filter_map(|p| {
            // Flat absolute attributes remain evidence, never mixed with percent-point populations.
            let Signal::Stat { operation, .. } = &p.atom.signal else {
                return None;
            };
            if !matches!(
                operation,
                Operation::AddPercentPoints | Operation::ReducePercentPoints
            ) {
                return None;
            }
            let (component, sign) = match m {
                MechanicalMetric::DefensePhysical => {
                    (AttackDefenseComponent::PhysicalDefenseReinforcement, 1.)
                }
                MechanicalMetric::DefenseStrategy => {
                    (AttackDefenseComponent::StrategyDefenseReinforcement, 1.)
                }
                MechanicalMetric::EnemyAttack => (AttackDefenseComponent::EnemyAttackChange, -1.),
                MechanicalMetric::WeakenEnemyAttack => {
                    (AttackDefenseComponent::WeakenEnemyAttack, 1.)
                }
                MechanicalMetric::Attack => (AttackDefenseComponent::AttackReinforcement, 1.),
                MechanicalMetric::EnemyDefensePhysical => {
                    (AttackDefenseComponent::EnemyPhysicalDefenseChange, -1.)
                }
                MechanicalMetric::EnemyDefenseStrategy => {
                    (AttackDefenseComponent::EnemyStrategyDefenseChange, -1.)
                }
                _ => return None,
            };
            (p.component == component).then_some(sign * p.atom.value.unwrap_or(0.))
        })
        .sum();
    if value == 0. { 0. } else { value }
}
fn source_rows(index: &DiscoveryIndex, signals: &EntitySignals) -> AppResult<SourceRows> {
    let started = Instant::now();
    let snapshot = &index.snapshot;
    let ninjas: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(n) if !snapshot.is_archived(&n.id) => Some(n),
            _ => None,
        })
        .collect();
    let source = *ninjas
        .iter()
        .find(|n| n.id == signals.entity.id)
        .ok_or("Mechanical source must be an active Ninja")?;
    let source_actor = actor(source, Nature::None);
    let projector = NinjaImpactProjector::new(source, signals, &snapshot.stats)?;
    let mut rows = vec![];
    let mut project =
        |side, recipient: ImpactRecipient, equivalents: Vec<Actor>| -> AppResult<()> {
            for nature in Nature::ALL {
                let envelope = projector.general_envelope(&ImpactRequest {
                    recipient: recipient.clone(),
                    nature: ImpactNaturePolicy::Fixed { nature: *nature },
                    opponent: None,
                    tier: Tier::Base,
                })?;
                let values = MechanicalMetric::ALL
                    .into_iter()
                    .map(|metric| {
                        let numbers: Vec<_> = envelope
                            .scenarios
                            .iter()
                            .map(|s| metric_number(&s.impact, metric))
                            .collect();
                        MechanicalValue {
                            metric,
                            general_floor: *numbers.iter().min_by(|a, b| a.total_cmp(b)).unwrap(),
                            matchup_max: *numbers.iter().max_by(|a, b| a.total_cmp(b)).unwrap(),
                            band: Band::None,
                            normalization: None,
                            state: "Unbanded".into(),
                        }
                    })
                    .collect();
                let c = &envelope.scenarios[0].impact;
                let counted_atoms = ImpactMetric::ALL
                    .iter()
                    .flat_map(|m| c.metric(*m).parts.iter().map(|p| &p.atom))
                    .chain(c.attack_defense.components.iter().map(|p| &p.atom))
                    .chain(c.robustness.iter().map(|p| &p.atom));
                let requirements = counted_atoms
                    .filter(|a| a.recipients.selector.side != domain::Side::Enemy)
                    .map(|a| {
                        (
                            serde_json::to_string(&a.recipients.selector).unwrap(),
                            a.recipients.selector.clone(),
                        )
                    })
                    .collect::<BTreeMap<_, _>>()
                    .into_values()
                    .collect();
                let recipient_name = ninjas
                    .iter()
                    .find(|n| n.id == envelope.recipient.character_id)
                    .map(|n| n.name.clone())
                    .unwrap_or_default();
                let summary = MechanicalWitness {
                    side,
                    recipient: envelope.recipient.clone(),
                    recipient_name,
                    equivalent_recipients: equivalents
                        .iter()
                        .map(|a| {
                            let mut a = a.clone();
                            a.nature = *nature;
                            a
                        })
                        .collect(),
                    natures: vec![*nature],
                    values,
                    profiles: vec![],
                    hp_survivability: c.survivability.hp.value,
                    robustness: c
                        .robustness
                        .iter()
                        .filter(|part| {
                            let key = serde_json::to_string(part).unwrap();
                            envelope.scenarios.iter().all(|scenario| {
                                scenario
                                    .impact
                                    .robustness
                                    .iter()
                                    .any(|other| serde_json::to_string(other).unwrap() == key)
                            })
                        })
                        .cloned()
                        .collect(),
                    requirements,
                    cc: None,
                };
                rows.push(ContextRow {
                    summary,
                    envelope: Arc::new(envelope),
                });
            }
            Ok(())
        };
    project(Side::SelfOnly, ImpactRecipient::SelfOnly, vec![])?;
    let ally_started = Instant::now();
    let mut groups: BTreeMap<Vec<(usize, usize)>, Vec<Actor>> = BTreeMap::new();
    let mut logical_recipients = 0;
    for n in &ninjas {
        let receiver = actor(n, Nature::None);
        if !compatible_pair(&source_actor, &receiver) {
            continue;
        }
        logical_recipients += Nature::ALL.len();
        let mut key = vec![];
        for (ni, nature) in Nature::ALL.iter().enumerate() {
            let mut a = receiver.clone();
            a.nature = *nature;
            for (i, atom) in signals
                .atoms
                .iter()
                .enumerate()
                .filter(|(_, a)| a.recipients.selector.side != domain::Side::Enemy)
            {
                if !target_candidates(
                    &atom.recipients.selector,
                    &source_actor,
                    std::slice::from_ref(&a),
                )
                .is_empty()
                {
                    key.push((ni, i));
                }
            }
        }
        groups.entry(key).or_default().push(receiver);
    }
    for receivers in groups.into_values() {
        project(
            Side::Allies,
            ImpactRecipient::Ally {
                actor: receivers[0].clone(),
            },
            receivers,
        )?;
    }
    let mut equivalent_natures: BTreeMap<(Side, ContentId, String), Vec<usize>> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        equivalent_natures
            .entry((
                r.summary.side,
                r.summary.recipient.character_id.clone(),
                proof_key(r),
            ))
            .or_default()
            .push(i);
    }
    for indices in equivalent_natures.values() {
        let natures: Vec<_> = indices
            .iter()
            .map(|i| rows[*i].summary.recipient.nature)
            .collect();
        for i in indices {
            rows[*i].summary.natures = natures.clone();
        }
    }
    Ok(SourceRows {
        entity: signals.entity.clone(),
        role: source.role,
        stage: signals.stage.clone(),
        release_year: source.release_year,
        release_month: source.release_month,
        portrait_id: snapshot
            .assets
            .entity_assets
            .iter()
            .find(|r| r.entity_id.0 == source.id.0 && r.role == AssetRole::Portrait)
            .map(|r| r.asset_id.as_str().into()),
        rows,
        elapsed_ms: started.elapsed().as_secs_f64() * 1000.,
        ally_ms: ally_started.elapsed().as_secs_f64() * 1000.,
        logical_recipients,
        not_evaluated: signals.not_evaluated.clone(),
    })
}
pub(crate) fn band_value(value: f64, p: &PopulationStats) -> (Band, Option<Normalization>, String) {
    band_value_with_config(value, p, &NormalizationConfig::default())
}
pub(crate) fn band_value_with_config(
    value: f64,
    p: &PopulationStats,
    config: &NormalizationConfig,
) -> (Band, Option<Normalization>, String) {
    if value <= 0. {
        return (Band::None, None, "No positive general contribution".into());
    }
    let n = normalize(value, p, config);
    let state = match n.outcome {
        NormalizationOutcome::AtOrBelowTemplate { .. } => "Baseline / below template (not absent)",
        NormalizationOutcome::RareCapability => "Insufficient population (unbanded)",
        _ => "Scored",
    }
    .into();
    (n.band, Some(n), state)
}
fn cc_rows(
    index: &DiscoveryIndex,
    s: Arc<SourceRows>,
    q: &MechanicalRequest,
    current: &CurrentStages,
) -> AppResult<Arc<SourceRows>> {
    if !q.has_cc() {
        return Ok(s);
    }
    let mut result = s.as_ref().clone();
    result.rows.clear();
    let boost = q.profiles.contains(&MechanicalProfile::CcBoost);
    let mut own = BTreeMap::new();
    for nature in Nature::ALL {
        own.insert(
            *nature,
            crate::mechanical_cc::context(index, &s.entity.id, &s.stage, *nature, None)?,
        );
    }
    for row in &s.rows {
        if row.summary.side == Side::SelfOnly {
            let mut row = row.clone();
            row.summary.natures = vec![row.summary.recipient.nature];
            row.summary.cc = own.get(&row.summary.recipient.nature).cloned();
            result.rows.push(row);
        } else {
            if !boost && q.profiles.iter().all(|p| p.is_cc()) {
                continue;
            }
            if boost
                && own.values().all(|c| {
                    c.documented_boosts.is_empty()
                        && c.application
                            .contributions
                            .iter()
                            .all(|a| a.atom.recipients.selector.side == domain::Side::Self_)
                })
            {
                continue;
            }
            let mut receivers: Vec<_> = std::iter::once(row.summary.recipient.clone())
                .chain(row.summary.equivalent_recipients.iter().cloned())
                .collect();
            receivers.sort_by(|a, b| a.character_id.cmp(&b.character_id));
            receivers.dedup_by(|a, b| a.character_id == b.character_id);
            for mut recipient in receivers {
                recipient.nature = row.summary.recipient.nature;
                let receiver_stage = crate::mechanical_cc::receiver_stage(
                    index,
                    &recipient.character_id,
                    q.stage,
                    current,
                );
                if boost && receiver_stage.is_none() {
                    continue;
                }
                if boost && !index.signals_at(&recipient.character_id, receiver_stage.as_ref().unwrap())?.atoms.iter().any(|a| matches!(&a.signal, Signal::Status {cc_attempt: Some(attempt), ..} if matches!(attempt.application,CcApplicationMode::RateBased { .. }))) { continue; }
                let source_natures = if q.profiles == [MechanicalProfile::CcBoost] {
                    vec![Nature::None]
                } else {
                    Nature::ALL.to_vec()
                };
                // The paired report uses the receiver's Nature. Evaluate it once; emitter
                // application/own-rate evidence is still evaluated independently for each build.
                let paired = if boost {
                    Some(crate::mechanical_cc::context(
                        index,
                        &s.entity.id,
                        &s.stage,
                        Nature::None,
                        receiver_stage.as_ref().map(|stage| (&recipient, stage)),
                    )?)
                } else {
                    None
                };
                for nature in &source_natures {
                    let mut copy = row.clone();
                    copy.summary.recipient = recipient.clone();
                    copy.summary.recipient_name = index
                        .engine()
                        .signals(&recipient.character_id)
                        .map(|s| s.entity.name.clone())
                        .unwrap_or_default();
                    copy.summary.equivalent_recipients.clear();
                    copy.summary.natures = vec![recipient.nature];
                    copy.summary.cc = Some(if let Some(pair) = &paired {
                        let mut c = pair.clone();
                        let own = &own[nature];
                        c.source_nature = *nature;
                        c.application = own.application.clone();
                        c.own_rates = own.own_rates.clone();
                        c.opening_comparison = own.opening_comparison.clone();
                        c.documented_boosts = own.documented_boosts.clone();
                        c
                    } else {
                        own[nature].clone()
                    });
                    result.rows.push(copy);
                }
            }
        }
    }
    Ok(Arc::new(result))
}
/// Ordinal Tanking vector policy; component normalization and nominal values stay independent.
/// Positive baseline/unbanded evidence is not absence and cannot earn a combination promotion.
fn defensive_vector_band(defense: (Band, bool), suppression: (Band, bool)) -> Band {
    let high = defense.0.max(suppression.0);
    let low = defense.0.min(suppression.0);
    if high == Band::None {
        return Band::None;
    }
    let penalized = !defense.1 || !suppression.1 || high.rank() - low.rank() > 2;
    let balanced = if penalized {
        // A positive classified Minor contribution remains Minor, never absent/unbanded.
        Band::from_rank(high.rank().saturating_sub(1).max(Band::Minor.rank()))
    } else {
        high
    };
    let combined = if low >= Band::High {
        Band::VeryHigh
    } else if low >= Band::Moderate {
        Band::High
    } else {
        Band::None
    };
    balanced.max(combined)
}

pub(crate) fn assessment(w: &MechanicalWitness, p: MechanicalProfile) -> ProfileAssessment {
    use MechanicalMetric::*;
    let components: Vec<(MechanicalLayer, Vec<_>)> = match p {
        MechanicalProfile::Tanking => vec![
            (MechanicalLayer::DrAir, vec![DefensiveDrAir]),
            (MechanicalLayer::FinalDamage, vec![DefensiveFinalDamage]),
            (MechanicalLayer::AttackDefense, {
                let mut metrics = vec![DefensePhysical, DefenseStrategy, EnemyAttack];
                if w.values.iter().any(|v| v.metric == WeakenEnemyAttack) {
                    metrics.push(WeakenEnemyAttack);
                }
                metrics
            }),
        ],
        MechanicalProfile::Damage => vec![
            (MechanicalLayer::DrAir, vec![OffensiveDrAir]),
            (MechanicalLayer::FinalDamage, vec![OffensiveFinalDamage]),
            (
                MechanicalLayer::AttackDefense,
                vec![Attack, EnemyDefensePhysical, EnemyDefenseStrategy],
            ),
        ],
        MechanicalProfile::AntiControl => vec![(MechanicalLayer::AntiControl, vec![AntiControl])],
        MechanicalProfile::CcApplication | MechanicalProfile::CcBoost => {
            unreachable!("CC uses declarative assessment, not numeric layers")
        }
    };
    let mut layers: Vec<_> = components
        .into_iter()
        .map(|(layer, components)| {
            let mut band = components
                .iter()
                .map(|m| w.values.iter().find(|v| v.metric == *m).unwrap().band)
                .max()
                .unwrap();
            if layer == MechanicalLayer::AttackDefense && p == MechanicalProfile::Tanking {
                let value = |m| w.values.iter().find(|v| v.metric == m).unwrap();
                let physical = value(DefensePhysical);
                let strategy = value(DefenseStrategy);
                let attack = value(EnemyAttack);
                // Enemy ATK down and bearer-local Weaken Enemy Attack stay separate
                // populations and values. Either supports this defensive channel;
                // percentages of distinct mechanics are never added together.
                let weaken = w.values.iter().find(|v| v.metric == WeakenEnemyAttack);
                let suppression_band = attack.band.max(weaken.map_or(Band::None, |v| v.band));
                let suppression_present =
                    attack.general_floor > 0. || weaken.is_some_and(|v| v.general_floor > 0.);
                band = defensive_vector_band(
                    (
                        physical.band.max(strategy.band),
                        physical.general_floor > 0. || strategy.general_floor > 0.,
                    ),
                    (suppression_band, suppression_present),
                );
            }
            // Physical/strategy DEF are channels of one mechanism, not two independent mechanisms.
            let strong = |m| {
                w.values
                    .iter()
                    .any(|v| v.metric == m && v.band >= Band::High)
            };
            let independent_strong_components = if layer == MechanicalLayer::AttackDefense {
                match p {
                    MechanicalProfile::Tanking => {
                        usize::from(strong(DefensePhysical) || strong(DefenseStrategy))
                            + usize::from(strong(EnemyAttack) || strong(WeakenEnemyAttack))
                    }
                    _ => {
                        usize::from(strong(Attack))
                            + usize::from(
                                strong(EnemyDefensePhysical) || strong(EnemyDefenseStrategy),
                            )
                    }
                }
            } else {
                usize::from(band >= Band::High)
            };
            LayerAssessment {
                layer,
                band,
                primary_component: components
                    .iter()
                    .enumerate()
                    .min_by_key(|(i, m)| {
                        (
                            std::cmp::Reverse(
                                w.values.iter().find(|v| v.metric == **m).unwrap().band,
                            ),
                            *i,
                        )
                    })
                    .map(|(_, m)| *m),
                components,
                independent_strong_components,
            }
        })
        .collect();
    layers.sort_by_key(|l| std::cmp::Reverse(l.band));
    let count = layers.iter().filter(|l| l.band >= Band::High).count();
    ProfileAssessment {
        profile: p,
        band: layers[0].band,
        primary_layer: layers[0].layer,
        layers,
        breadth: match count {
            0 => "No High layer",
            1 => "Specialist",
            2 => "Multiple strong layers",
            _ => "Generalist across evaluated layers",
        }
        .into(),
    }
}
fn build_populations(
    max: &BTreeMap<ContentId, Arc<SourceRows>>,
    calibration: AtkDefReference,
) -> Vec<MechanicalPopulation> {
    let mut populations = vec![];
    for side in [Side::SelfOnly, Side::Allies] {
        for metric in MechanicalMetric::ALL {
            let mut rows: Vec<_> = max
                .values()
                .map(|s| PopulationRow {
                    id: s.entity.id.clone(),
                    name: s.entity.name.clone(),
                    value: s
                        .rows
                        .iter()
                        .filter(|r| r.summary.side == side)
                        .map(|r| {
                            r.summary
                                .values
                                .iter()
                                .find(|v| v.metric == metric)
                                .unwrap()
                                .general_floor
                        })
                        .max_by(f64::total_cmp)
                        .unwrap_or(0.),
                    normalization: None,
                    band: Band::None,
                })
                .collect();
            let stats = PopulationStats::new(
                rows.iter().map(|r| r.value).filter(|v| *v > 0.).collect(),
                max.len(),
                &NormalizationConfig::default(),
            );
            let stats = if calibration == AtkDefReference::Adjusted25
                && matches!(
                    metric,
                    MechanicalMetric::DefensePhysical
                        | MechanicalMetric::DefenseStrategy
                        | MechanicalMetric::EnemyAttack
                ) {
                stats.with_quarter_zero_reference()
            } else {
                stats
            };
            for r in &mut rows {
                (r.band, r.normalization, _) = band_value(r.value, &stats);
            }
            let mut all_values: Vec<_> = rows.iter().map(|r| r.value).collect();
            all_values.sort_by(f64::total_cmp);
            populations.push(MechanicalPopulation {
                side,
                metric,
                zero_or_negative: all_values.iter().filter(|v| **v <= 0.).count(),
                all_median: quantile(&all_values, 0.5),
                percentiles: [0., 0.25, 0.5, 0.75, 1.].map(|p| quantile(&all_values, p)),
                prevalence: stats.n as f64 / stats.universe.max(1) as f64,
                none_positive: rows
                    .iter()
                    .filter(|r| r.value > 0. && r.band == Band::None)
                    .count(),
                template_none_positive: rows
                    .iter()
                    .filter(|r| {
                        r.normalization.as_ref().is_some_and(|n| {
                            matches!(n.outcome, NormalizationOutcome::AtOrBelowTemplate { .. })
                        })
                    })
                    .count(),
                all_values,
                stats,
                rows,
            });
        }
    }
    populations
}
impl MechanicalIndex {
    fn cc_source(
        &self,
        index: &DiscoveryIndex,
        id: &ContentId,
        stage: &Stage,
        choice: StageChoice,
        current: &CurrentStages,
    ) -> AppResult<Arc<CcSource>> {
        use crate::mechanical_cc_policy as policy;
        let choice_key = if choice == StageChoice::Current {
            format!("{current:?}")
        } else {
            format!("{choice:?}")
        };
        let key = (id.clone(), stage.0.clone(), choice_key);
        let mut cached = self.cc_sources.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(c) = cached.get(&key) {
            return Ok(c.clone());
        }
        let source = self.at(index, id, stage)?;
        let entity = serde_json::to_value(&source.entity)?;
        let mut application = vec![];
        for nature in Nature::ALL {
            let context = crate::mechanical_cc::context(index, id, stage, *nature, None)?;
            let mut features =
                policy::application_features(&entity, &serde_json::to_value(context)?);
            for f in &mut features {
                f.evidence["stage"] = serde_json::json!(stage);
            }
            application.extend(features);
        }
        let query: MechanicalRequest = serde_json::from_value(
            serde_json::json!({"profiles":["CC_BOOST"],"min_band":"MODERATE","stage":choice,"include_conditional_cc":true}),
        )?;
        let raw = cc_rows(index, source, &query, current)?;
        let mut rate_ids = std::collections::BTreeSet::new();
        for s in index
            .engine()
            .entities()
            .iter()
            .filter(|s| s.entity.kind == EntityKind::Ninja)
        {
            if let Some(stage) = crate::mechanical_cc::receiver_stage(index, &s.entity.id, choice, current)
                && index.signals_at(&s.entity.id,&stage)?.atoms.iter().any(|a|matches!(&a.signal,Signal::Status{cc_attempt:Some(t),..} if matches!(t.application,CcApplicationMode::RateBased{..}))){
                rate_ids.insert(s.entity.id.clone());
            }
        }
        let denominator = rate_ids.len() - usize::from(rate_ids.contains(id));
        let eligible: std::collections::BTreeSet<_> = raw
            .rows
            .iter()
            .filter(|r| r.summary.cc.as_ref().is_some_and(|c| c.boost_present))
            .map(|r| r.summary.recipient.character_id.clone())
            .collect();
        let representative = raw
            .rows
            .iter()
            .filter_map(|r| r.summary.cc.as_ref())
            .filter(|c| c.boost_present)
            .max_by(|a, b| {
                a.boost_points
                    .unwrap_or(0.)
                    .total_cmp(&b.boost_points.unwrap_or(0.))
            });
        let boost = if let Some(c) = representative.filter(|_| denominator > 0) {
            policy::boost_feature(
                &entity,
                &serde_json::to_value(c)?,
                eligible.len() as f64 / denominator as f64,
            )
            .into_iter()
            .map(|mut f| {
                f.evidence["stage"] = serde_json::json!(stage);
                f
            })
            .collect()
        } else {
            vec![]
        };
        let result = Arc::new(CcSource { application, boost });
        if choice == StageChoice::Current && cached.len() > 400 {
            cached.retain(|(_, _, mode), _| !mode.starts_with("CurrentStages"));
        }
        cached.insert(key, result.clone());
        Ok(result)
    }
    fn cc_reference(
        &self,
        index: &DiscoveryIndex,
        q: &MechanicalRequest,
    ) -> AppResult<Arc<CcCalibration>> {
        let period = if q.benchmark == BenchmarkMode::SelectedPeriod {
            q.release_period
        } else {
            None
        };
        let mut cached = self.cc_references.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(r) = cached.get(&period) {
            return Ok(r.clone());
        }
        let mut app = vec![];
        let mut boost = vec![];
        for (id, s) in &self.max {
            if period.is_some_and(|p| !p.contains(s)) {
                continue;
            }
            let c = self.cc_source(
                index,
                id,
                &s.stage,
                StageChoice::Max,
                &CurrentStages::default(),
            )?;
            app.extend(c.application.clone());
            boost.extend(c.boost.clone());
        }
        let result = Arc::new(CcCalibration {
            application: crate::mechanical_cc_policy::CcReference::new(&app, false),
            boost: crate::mechanical_cc_policy::CcReference::new(&boost, true),
        });
        cached.insert(period, result.clone());
        Ok(result)
    }
    fn grade_cc(
        &self,
        index: &DiscoveryIndex,
        s: Arc<SourceRows>,
        q: &MechanicalRequest,
        current: &CurrentStages,
    ) -> AppResult<Arc<SourceRows>> {
        if !q.has_cc() {
            return Ok(s);
        }
        let reference = self.cc_reference(index, q)?;
        let source = self.cc_source(index, &s.entity.id, &s.stage, q.stage, current)?;
        let mut result = s.as_ref().clone();
        let mut own_assessments = BTreeMap::new();
        if q.profiles.contains(&MechanicalProfile::CcApplication) {
            for nature in Nature::ALL {
                let name = serde_json::to_value(nature)?.as_str().unwrap().to_string();
                let features: Vec<_> = source
                    .application
                    .iter()
                    .filter(|f| f.source_nature == name)
                    .cloned()
                    .collect();
                own_assessments.insert(*nature, reference.application.assess(&features));
            }
        }
        let boost_assessment = if q.profiles.contains(&MechanicalProfile::CcBoost) {
            reference.boost.assess(&source.boost)
        } else {
            None
        };
        for row in &mut result.rows {
            let Some(cc) = &mut row.summary.cc else {
                continue;
            };
            let boost_assessment = boost_assessment.clone().map(|mut a| {
                // Support's recipient selectors use the receiver Nature. Its nominal features
                // are independent of the emitter's own build Nature; keep the joint witness.
                a.witness.source_nature = serde_json::to_value(cc.source_nature)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .into();
                a
            });
            if let Some(a) = &boost_assessment {
                cc.boost_feasibility = Some(crate::mechanical_cc_policy::feasibility(
                    &serde_json::to_value(&*cc)?,
                    &a.witness,
                ));
            }
            cc.application_assessment = own_assessments.get(&cc.source_nature).cloned().flatten();
            cc.boost_assessment = boost_assessment;
        }
        Ok(Arc::new(result))
    }
    fn reference_for(&self, q: &MechanicalRequest) -> AppResult<Arc<MechanicalReference>> {
        if let Some(period) = q.release_period {
            period.validate()?;
        }
        if q.benchmark == BenchmarkMode::FullCatalogue
            && q.atk_def_reference == AtkDefReference::Current
        {
            return Ok(self.reference.clone());
        }
        let period = if q.benchmark == BenchmarkMode::SelectedPeriod {
            Some(
                q.release_period
                    .ok_or("Selected period benchmark requires a release period")?,
            )
        } else {
            None
        };
        let key = (period, q.atk_def_reference);
        let mut cached = self.cohorts.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(reference) = cached.get(&key) {
            return Ok(reference.clone());
        }
        let started = Instant::now();
        // Filter sources only; the envelopes retain the original full ally pool.
        let sources: BTreeMap<_, _> = self
            .max
            .iter()
            .filter(|(_, s)| period.is_none_or(|p| p.contains(s)))
            .map(|(id, s)| (id.clone(), s.clone()))
            .collect();
        let reference = Arc::new(MechanicalReference {
            populations: build_populations(&sources, q.atk_def_reference),
            ninjas: sources.len(),
            build_ms: started.elapsed().as_secs_f64() * 1000.,
        });
        if cached.len() >= 4 {
            cached.pop_first();
        }
        cached.insert(key, reference.clone());
        Ok(reference)
    }
    fn scope(&self, q: &MechanicalRequest, reference: &MechanicalReference) -> MechanicalScope {
        MechanicalScope {
            atk_def_reference: q.atk_def_reference,
            release_period: q.release_period,
            eligible_ninjas: self
                .max
                .values()
                .filter(|s| q.release_period.is_none_or(|p| p.contains(s)))
                .count(),
            unknown_dates_excluded: if q.release_period.is_some() {
                self.max
                    .values()
                    .filter(|s| s.release_year.zip(s.release_month).is_none())
                    .count()
            } else {
                0
            },
            benchmark: q.benchmark,
            reference_ninjas: reference.ninjas,
            reference_period: if q.benchmark == BenchmarkMode::SelectedPeriod {
                q.release_period
            } else {
                None
            },
            reference_build_ms: reference.build_ms,
        }
    }
    fn graded_at(
        &self,
        index: &DiscoveryIndex,
        id: &ContentId,
        stage: &Stage,
        q: &MechanicalRequest,
        reference: &MechanicalReference,
    ) -> AppResult<Arc<SourceRows>> {
        let source = self.at(index, id, stage)?;
        if q.benchmark == BenchmarkMode::FullCatalogue
            && q.atk_def_reference == AtkDefReference::Current
        {
            return Ok(source);
        }
        let mut source = source.as_ref().clone();
        for row in &mut source.rows {
            for value in &mut row.summary.values {
                let p = reference
                    .populations
                    .iter()
                    .find(|p| p.side == row.summary.side && p.metric == value.metric)
                    .unwrap();
                (value.band, value.normalization, value.state) =
                    band_value(value.general_floor, &p.stats);
            }
            row.summary.profiles = [
                MechanicalProfile::Tanking,
                MechanicalProfile::Damage,
                MechanicalProfile::AntiControl,
            ]
            .into_iter()
            .map(|p| assessment(&row.summary, p))
            .collect();
        }
        Ok(Arc::new(source))
    }
    fn build(index: &DiscoveryIndex) -> AppResult<Self> {
        let started = Instant::now();
        let mut max = BTreeMap::new();
        for s in index
            .engine()
            .entities()
            .iter()
            .filter(|s| s.entity.kind == EntityKind::Ninja)
        {
            max.insert(s.entity.id.clone(), Arc::new(source_rows(index, s)?));
        }
        let reference_started = Instant::now();
        let populations = build_populations(&max, AtkDefReference::Current);
        let reference_ms = reference_started.elapsed().as_secs_f64() * 1000.;
        let mut result = Self {
            cc_sources: Mutex::new(BTreeMap::new()),
            cc_references: Mutex::new(BTreeMap::new()),
            reference: Arc::new(MechanicalReference {
                populations,
                ninjas: max.len(),
                build_ms: reference_ms,
            }),
            cohorts: Mutex::new(BTreeMap::new()),
            max,
            stages: Mutex::new(BTreeMap::new()),
            build_ms: 0.,
        };
        result.max = result
            .max
            .iter()
            .map(|(id, s)| {
                let mut s = (**s).clone();
                result.apply(&mut s);
                (id.clone(), Arc::new(s))
            })
            .collect();
        result.build_ms = started.elapsed().as_secs_f64() * 1000.;
        Ok(result)
    }
    fn apply(&self, s: &mut SourceRows) {
        for r in &mut s.rows {
            for v in &mut r.summary.values {
                let p = self
                    .reference
                    .populations
                    .iter()
                    .find(|p| p.side == r.summary.side && p.metric == v.metric)
                    .unwrap();
                (v.band, v.normalization, v.state) = band_value(v.general_floor, &p.stats);
            }
            r.summary.profiles = [
                MechanicalProfile::Tanking,
                MechanicalProfile::Damage,
                MechanicalProfile::AntiControl,
            ]
            .into_iter()
            .map(|p| assessment(&r.summary, p))
            .collect();
        }
    }
    fn at(
        &self,
        index: &DiscoveryIndex,
        id: &ContentId,
        stage: &Stage,
    ) -> AppResult<Arc<SourceRows>> {
        let max = self.max.get(id).ok_or("Unknown mechanical Ninja")?;
        if max.stage == *stage {
            return Ok(max.clone());
        }
        let mut cache = self.stages.lock().unwrap_or_else(|p| p.into_inner());
        let key = (id.clone(), stage.0.clone());
        if let Some(s) = cache.get(&key) {
            return Ok(s.clone());
        }
        let signals = index.signals_at(id, stage)?;
        let mut s = source_rows(index, &signals)?;
        self.apply(&mut s);
        let s = Arc::new(s);
        cache.insert(key, s.clone());
        Ok(s)
    }
}
fn requirements(w: &MechanicalWitness, q: &MechanicalRequest) -> Vec<RequirementResult> {
    q.profiles
        .iter()
        .filter_map(|profile| {
            let minimum = q.minimum(*profile);
            if profile.is_cc() {
                if *profile == MechanicalProfile::CcBoost && w.side != Side::Allies {
                    return None;
                }
                let present = w.cc.as_ref().is_some_and(|c| match profile {
                    MechanicalProfile::CcApplication => c.application.dealer,
                    MechanicalProfile::CcBoost => c.boost_present,
                    _ => false,
                });
                let assessment = w.cc.as_ref().and_then(|c| {
                    if *profile == MechanicalProfile::CcApplication {
                        c.application_assessment.as_ref()
                    } else {
                        c.boost_assessment.as_ref()
                    }
                });
                let band = assessment.map_or(Band::None, |a| a.band);
                let evidence = w.cc.as_ref().and_then(|c| c.boost_feasibility.as_ref());
                let confirmed = *profile == MechanicalProfile::CcApplication
                    || evidence.is_some_and(|e| {
                        e.state == crate::mechanical_cc_policy::CcEvidenceState::Confirmed
                    });
                return Some(RequirementResult {
                    evidence_state: Some(if *profile == MechanicalProfile::CcApplication {
                        if assessment.is_some() {
                            crate::mechanical_cc_policy::CcEvidenceState::Confirmed
                        } else {
                            crate::mechanical_cc_policy::CcEvidenceState::Unknown
                        }
                    } else {
                        evidence
                            .map_or(crate::mechanical_cc_policy::CcEvidenceState::Unknown, |e| {
                                e.state
                            })
                    }),
                    evidence_reason: evidence.map(|e| e.reason.clone()),
                    side: if *profile == MechanicalProfile::CcApplication {
                        Side::SelfOnly
                    } else {
                        Side::Allies
                    },
                    profile: *profile,
                    layer: None,
                    band,
                    present,
                    meets_minimum: present && band >= minimum && confirmed,
                    minimum,
                    calibration_pending: false,
                });
            }
            if q.impact == RecipientMode::SelfOnly && w.side == Side::Allies
                || q.impact == RecipientMode::Allies && w.side == Side::SelfOnly
            {
                return None;
            }
            let a = w.profiles.iter().find(|a| a.profile == *profile).unwrap();
            let layer = if profile.uses_layer() { q.layer } else { None };
            let band = layer.map_or(a.band, |layer| {
                a.layers
                    .iter()
                    .find(|l| l.layer == layer)
                    .map_or(Band::None, |l| l.band)
            });
            let present = if *profile == MechanicalProfile::AntiControl {
                w.values
                    .iter()
                    .any(|v| v.metric == MechanicalMetric::AntiControl && v.general_floor > 0.)
            } else {
                a.layers
                    .iter()
                    .filter(|l| layer.is_none_or(|selected| selected == l.layer))
                    .any(|l| {
                        l.components.iter().any(|m| {
                            w.values
                                .iter()
                                .any(|v| v.metric == *m && v.general_floor > 0.)
                        })
                    })
            };
            Some(RequirementResult {
                evidence_state: None,
                evidence_reason: None,
                side: w.side,
                profile: *profile,
                layer,
                band,
                present,
                meets_minimum: present && band >= minimum,
                minimum,
                calibration_pending: false,
            })
        })
        .collect()
}
fn fulfillment<'a>(
    witnesses: impl IntoIterator<Item = &'a MechanicalWitness>,
    q: &MechanicalRequest,
) -> MechanicalFulfillment {
    let witnesses: Vec<_> = witnesses.into_iter().collect();
    let numeric_side = if q.impact == RecipientMode::Any && witnesses.len() > 1 {
        Some(Side::SelfOnly)
    } else {
        None
    };
    let mut seen = std::collections::BTreeSet::new();
    let requirements: Vec<_> = witnesses
        .into_iter()
        .flat_map(|w| requirements(w, q))
        .filter(|r| r.profile.is_cc() || numeric_side.is_none_or(|s| r.side == s))
        .filter(|r| seen.insert((r.side, r.profile)))
        .collect();
    MechanicalFulfillment {
        minimum: q.min_band,
        required: q.match_count.unwrap_or(q.requirement_count()),
        total: q.requirement_count(),
        present: requirements.iter().filter(|r| r.present).count(),
        met: requirements.iter().filter(|r| r.meets_minimum).count(),
        pending: requirements
            .iter()
            .filter(|r| r.present && r.calibration_pending)
            .count(),
        requirements,
    }
}
fn fulfillment_quality(f: &MechanicalFulfillment) -> [usize; 6] {
    let count = |band| f.requirements.iter().filter(|r| r.band == band).count();
    // Lexicographic counts of ordinal bands, never a sum of ranks or mechanical magnitudes.
    [
        f.met,
        count(Band::Exceptional),
        count(Band::VeryHigh),
        count(Band::High),
        count(Band::Moderate),
        count(Band::Minor),
    ]
}
fn choices(s: &SourceRows, q: &MechanicalRequest) -> Vec<Vec<usize>> {
    let candidates = |side| {
        s.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                r.summary.side == side
                    && requirements(&r.summary, q)
                        .iter()
                        .filter(|r| {
                            !(q.impact == RecipientMode::Any
                                && q.profiles.contains(&MechanicalProfile::CcBoost)
                                && side == Side::Allies
                                && !r.profile.is_cc())
                        })
                        .all(|r| r.present)
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
    };
    let own = candidates(Side::SelfOnly);
    let allies = candidates(Side::Allies);
    let pairs = || {
        own.iter()
            .flat_map(|i| {
                allies
                    .iter()
                    .filter(move |j| {
                        compatible_pair(
                            &s.rows[*i].summary.recipient,
                            &s.rows[**j].summary.recipient,
                        ) && s.rows[*i]
                            .summary
                            .cc
                            .as_ref()
                            .zip(s.rows[**j].summary.cc.as_ref())
                            .is_none_or(|(a, b)| a.source_nature == b.source_nature)
                    })
                    .map(move |j| vec![*i, *j])
            })
            .collect::<Vec<_>>()
    };
    let boost = q.profiles.contains(&MechanicalProfile::CcBoost);
    let has_numeric = q.profiles.iter().any(|p| !p.is_cc());
    let choices: Vec<_> = if !has_numeric {
        if boost {
            allies.into_iter().map(|i| vec![i]).collect()
        } else {
            own.into_iter().map(|i| vec![i]).collect()
        }
    } else {
        match q.impact {
            RecipientMode::Any if boost => pairs()
                .into_iter()
                .chain(allies.into_iter().map(|i| vec![i]))
                .collect(),
            RecipientMode::SelfOnly if boost => pairs(),
            RecipientMode::Any => own.into_iter().chain(allies).map(|i| vec![i]).collect(),
            RecipientMode::SelfOnly => own.into_iter().map(|i| vec![i]).collect(),
            RecipientMode::Allies => allies.into_iter().map(|i| vec![i]).collect(),
            RecipientMode::SelfAndAllies => pairs(),
        }
    };
    choices
        .into_iter()
        .filter(|indices| {
            let f = fulfillment(indices.iter().map(|i| &s.rows[*i].summary), q);
            let conditional = f
                .requirements
                .iter()
                .filter(|r| {
                    r.profile.is_cc()
                        && r.band >= r.minimum
                        && r.evidence_state
                            == Some(crate::mechanical_cc_policy::CcEvidenceState::Conditional)
                })
                .count();
            f.present == f.total
                && f.met
                    + if q.include_conditional_cc {
                        conditional
                    } else {
                        0
                    }
                    >= f.required
        })
        .collect()
}
fn quality(s: &SourceRows, indices: &[usize], q: &MechanicalRequest) -> [usize; 6] {
    fulfillment_quality(&fulfillment(indices.iter().map(|i| &s.rows[*i].summary), q))
}
fn selected(s: &SourceRows, q: &MechanicalRequest) -> Vec<usize> {
    choices(s, q)
        .into_iter()
        .max_by(|a, b| {
            quality(s, a, q)
                .cmp(&quality(s, b, q))
                .then_with(|| comparable_context(a, b, s, q))
                .then_with(|| {
                    if q.profiles.iter().all(|p| p.is_cc()) {
                        std::cmp::Ordering::Equal
                    } else {
                        context_pareto(a, b, s)
                    }
                })
                .then_with(|| {
                    // Coherent controllable context choice only, never a cross-Ninja band or combined score.
                    let values = |indices: &[usize]| {
                        let application = indices
                            .iter()
                            .filter_map(|i| s.rows[*i].summary.cc.as_ref())
                            .flat_map(|c| &c.own_rates)
                            .map(|r| r.own_points)
                            .max_by(f64::total_cmp)
                            .unwrap_or(0.);
                        let boost = indices
                            .iter()
                            .filter_map(|i| {
                                s.rows[*i].summary.cc.as_ref().and_then(|c| c.boost_points)
                            })
                            .max_by(f64::total_cmp)
                            .unwrap_or(0.);
                        (application, boost)
                    };
                    if q.has_cc() {
                        let a = values(a);
                        let b = values(b);
                        a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1))
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .then_with(|| b.cmp(a))
        })
        .unwrap_or_default()
}
fn summary(s: &SourceRows, i: usize) -> MechanicalWitness {
    s.rows[i].summary.clone()
}
fn role_positions(
    index: &MechanicalIndex,
    reference: &MechanicalReference,
    s: &SourceRows,
    indices: &[usize],
) -> Vec<MechanicalRolePosition> {
    let mut result = vec![];
    if index
        .max
        .get(&s.entity.id)
        .is_none_or(|max| max.stage != s.stage)
    {
        return result;
    }
    for i in indices {
        let w = &s.rows[*i].summary;
        for v in w
            .values
            .iter()
            .filter(|v| v.metric.scalar().is_some() && v.general_floor > 0.)
        {
            let p = reference
                .populations
                .iter()
                .find(|p| p.side == w.side && p.metric == v.metric)
                .unwrap();
            // Independent maxima cannot rank a lower-valued joint query witness.
            if p.rows
                .iter()
                .find(|r| r.id == s.entity.id)
                .is_none_or(|r| (r.value - v.general_floor).abs() > 1e-9)
            {
                continue;
            }
            let values: Vec<_> = p
                .rows
                .iter()
                .filter(|r| {
                    index
                        .max
                        .get(&r.id)
                        .is_some_and(|source| source.role == s.role)
                })
                .map(|r| r.value)
                .collect();
            let above = values
                .iter()
                .filter(|value| **value > v.general_floor + 1e-9)
                .count();
            let tied = values
                .iter()
                .filter(|value| (**value - v.general_floor).abs() <= 1e-9)
                .count();
            result.push(MechanicalRolePosition {
                side: w.side,
                metric: v.metric,
                role: s.role,
                value: v.general_floor,
                rank_first: above + 1,
                rank_last: above + tied,
                total_candidates: values.len(),
            });
        }
    }
    result
}
fn context_pareto(a: &[usize], b: &[usize], s: &SourceRows) -> std::cmp::Ordering {
    if a.len() != b.len()
        || a.iter()
            .zip(b)
            .any(|(a, b)| s.rows[*a].summary.side != s.rows[*b].summary.side)
    {
        return std::cmp::Ordering::Equal;
    }
    let pairs: Vec<_> = a
        .iter()
        .zip(b)
        .flat_map(|(a, b)| {
            s.rows[*a]
                .summary
                .values
                .iter()
                .zip(&s.rows[*b].summary.values)
                .map(|(a, b)| (a.general_floor, b.general_floor))
        })
        .collect();
    if pairs.iter().all(|(a, b)| *a >= *b - 1e-9) && pairs.iter().any(|(a, b)| *a > *b + 1e-9) {
        std::cmp::Ordering::Greater
    } else if pairs.iter().all(|(a, b)| *b >= *a - 1e-9)
        && pairs.iter().any(|(a, b)| *b > *a + 1e-9)
    {
        std::cmp::Ordering::Less
    } else {
        std::cmp::Ordering::Equal
    }
}
fn comparable_context(
    a: &[usize],
    b: &[usize],
    s: &SourceRows,
    q: &MechanicalRequest,
) -> std::cmp::Ordering {
    if a.len() != 1 || b.len() != 1 || q.profiles.len() != 1 {
        return std::cmp::Ordering::Equal;
    }
    let a = &s.rows[a[0]].summary;
    let b = &s.rows[b[0]].summary;
    if a.side != b.side {
        return std::cmp::Ordering::Equal;
    }
    let p = q.profiles[0];
    if p.is_cc() {
        let score = |w: &MechanicalWitness| {
            w.cc.as_ref()
                .and_then(|c| {
                    if p == MechanicalProfile::CcApplication {
                        c.application_assessment.as_ref()
                    } else {
                        c.boost_assessment.as_ref()
                    }
                })
                .map_or(0., |a| a.score)
        };
        return score(a).total_cmp(&score(b));
    }
    let pa = a.profiles.iter().find(|x| x.profile == p).unwrap();
    let pb = b.profiles.iter().find(|x| x.profile == p).unwrap();
    let selected_layer = if p.uses_layer() { q.layer } else { None };
    let layer = selected_layer.unwrap_or(pa.primary_layer);
    if selected_layer.is_none() && pa.primary_layer != pb.primary_layer {
        return std::cmp::Ordering::Equal;
    }
    if layer == MechanicalLayer::AttackDefense {
        let components = &pa
            .layers
            .iter()
            .find(|l| l.layer == layer)
            .unwrap()
            .components;
        let pairs: Vec<_> = components
            .iter()
            .map(|m| {
                (
                    a.values
                        .iter()
                        .find(|v| v.metric == *m)
                        .unwrap()
                        .general_floor,
                    b.values
                        .iter()
                        .find(|v| v.metric == *m)
                        .unwrap()
                        .general_floor,
                )
            })
            .collect();
        if pairs.iter().all(|(a, b)| *a >= *b - 1e-9) && pairs.iter().any(|(a, b)| *a > *b + 1e-9) {
            return std::cmp::Ordering::Greater;
        }
        if pairs.iter().all(|(a, b)| *b >= *a - 1e-9) && pairs.iter().any(|(a, b)| *b > *a + 1e-9) {
            return std::cmp::Ordering::Less;
        }
        return std::cmp::Ordering::Equal;
    }
    let Some(m) = pa
        .layers
        .iter()
        .find(|l| l.layer == layer)
        .and_then(|l| l.components.first())
    else {
        return std::cmp::Ordering::Equal;
    };
    a.values
        .iter()
        .find(|v| v.metric == *m)
        .unwrap()
        .general_floor
        .total_cmp(
            &b.values
                .iter()
                .find(|v| v.metric == *m)
                .unwrap()
                .general_floor,
        )
}
fn proof_key(r: &ContextRow) -> String {
    serde_json::to_string(
        &r.envelope
            .scenarios
            .iter()
            .map(|c| {
                (
                    &c.impact.mitigation,
                    &c.impact.amplification,
                    &c.impact.anti_control,
                    &c.impact.survivability,
                    &c.impact.attack_defense,
                    &c.impact.robustness,
                    &c.impact.excluded,
                )
            })
            .collect::<Vec<_>>(),
    )
    .unwrap()
}
fn card_quality(c: &MechanicalCard) -> [usize; 6] {
    fulfillment_quality(&c.fulfillment)
}
fn vector_dominates(a: &MechanicalCard, b: &MechanicalCard, q: &MechanicalRequest) -> bool {
    if q.profiles.len() != 1
        || !q.profiles[0].uses_layer()
        || a.witnesses.len() != 1
        || b.witnesses.len() != 1
    {
        return false;
    }
    let a = &a.witnesses[0];
    let b = &b.witnesses[0];
    if a.side != b.side {
        return false;
    }
    let profile = q.profiles[0];
    let pa = a.profiles.iter().find(|p| p.profile == profile).unwrap();
    let pb = b.profiles.iter().find(|p| p.profile == profile).unwrap();
    if q.layer != Some(MechanicalLayer::AttackDefense)
        && (pa.primary_layer != MechanicalLayer::AttackDefense
            || pb.primary_layer != MechanicalLayer::AttackDefense)
    {
        return false;
    }
    let components = &pa
        .layers
        .iter()
        .find(|l| l.layer == MechanicalLayer::AttackDefense)
        .unwrap()
        .components;
    let pairs: Vec<_> = components
        .iter()
        .map(|m| {
            (
                a.values
                    .iter()
                    .find(|v| v.metric == *m)
                    .unwrap()
                    .general_floor,
                b.values
                    .iter()
                    .find(|v| v.metric == *m)
                    .unwrap()
                    .general_floor,
            )
        })
        .collect();
    pairs.iter().all(|(a, b)| *a >= *b - 1e-9) && pairs.iter().any(|(a, b)| *a > *b + 1e-9)
}
fn sort_cards(cards: &mut Vec<MechanicalCard>, q: &MechanicalRequest) {
    cards.sort_by(|a, b| {
        card_quality(b)
            .cmp(&card_quality(a))
            .then_with(|| {
                // A selected scalar layer is comparable within the same recipient population only.
                if matches!(
                    q.layer,
                    Some(MechanicalLayer::DrAir | MechanicalLayer::FinalDamage)
                ) && q.profiles.len() == 1
                    && q.profiles[0].uses_layer()
                    && a.witnesses.len() == 1
                    && b.witnesses.len() == 1
                {
                    let wa = &a.witnesses[0];
                    let wb = &b.witnesses[0];
                    let component = wa
                        .profiles
                        .iter()
                        .find(|p| p.profile == q.profiles[0])
                        .and_then(|p| p.layers.iter().find(|l| Some(l.layer) == q.layer))
                        .map(|l| l.components[0]);
                    if let Some(m) = component {
                        let va = wa.values.iter().find(|v| v.metric == m).unwrap();
                        let vb = wb.values.iter().find(|v| v.metric == m).unwrap();
                        return wa
                            .side
                            .cmp(&wb.side)
                            .then_with(|| vb.general_floor.total_cmp(&va.general_floor));
                    }
                }
                std::cmp::Ordering::Equal
            })
            .then_with(|| a.entity.name.cmp(&b.entity.name))
            .then_with(|| a.entity.id.cmp(&b.entity.id))
    });
    // Stable topological ordering: preserve vector dominance without a non-transitive comparator
    // or a weighted vector scalar. Incomparable cards retain deterministic order.
    let mut remaining = std::mem::take(cards);
    while !remaining.is_empty() {
        let quality = card_quality(&remaining[0]);
        let position = (0..remaining.len())
            .take_while(|i| card_quality(&remaining[*i]) == quality)
            .find(|i| {
                !remaining.iter().any(|other| {
                    card_quality(other) == quality && vector_dominates(other, &remaining[*i], q)
                })
            })
            .unwrap_or(0);
        cards.push(remaining.remove(position));
    }
}
impl DiscoveryIndex {
    pub fn mechanical_index(&self) -> AppResult<Arc<MechanicalIndex>> {
        let mut cached = self.mechanical.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(i) = cached.as_ref() {
            return Ok(i.clone());
        }
        let i = Arc::new(MechanicalIndex::build(self)?);
        *cached = Some(i.clone());
        Ok(i)
    }
    pub fn mechanical_populations(&self) -> AppResult<Vec<MechanicalPopulation>> {
        Ok(self.mechanical_index()?.reference.populations.clone())
    }
    pub fn mechanical_populations_for(
        &self,
        q: &MechanicalRequest,
    ) -> AppResult<Vec<MechanicalPopulation>> {
        Ok(self
            .mechanical_index()?
            .reference_for(q)?
            .populations
            .clone())
    }
    pub fn discover_mechanical(
        &self,
        q: &MechanicalRequest,
        current: &CurrentStages,
    ) -> AppResult<MechanicalResponse> {
        q.validate()?;
        let started = Instant::now();
        let index = self.mechanical_index()?;
        let reference = index.reference_for(q)?;
        let scope = index.scope(q, &reference);
        let mut cards = vec![];
        let mut omitted_current = vec![];
        let mut evaluated = 0;
        for max in index.max.values() {
            if q.release_period.is_some_and(|p| !p.contains(max)) {
                continue;
            }
            let stage = match q.stage {
                StageChoice::Max => max.stage.clone(),
                StageChoice::Base => self
                    .engine()
                    .signals(&max.entity.id)
                    .unwrap()
                    .available_stages[0]
                    .clone(),
                StageChoice::Current => match current.get(&max.entity.id) {
                    Some(CurrentStage::Saved { stage, .. })
                        if self
                            .engine()
                            .signals(&max.entity.id)
                            .unwrap()
                            .available_stages
                            .contains(stage) =>
                    {
                        stage.clone()
                    }
                    _ => {
                        omitted_current.push(max.entity.name.clone());
                        continue;
                    }
                },
            };
            // Presence is mandatory even for K-of-N. Skip expensive receiver expansion only
            // when the declarative signals prove that an own CC capability cannot exist.
            let no_application = q.profiles.contains(&MechanicalProfile::CcApplication)
                && !self
                    .signals_at(&max.entity.id, &stage)?
                    .atoms
                    .iter()
                    .any(|a| {
                        matches!(
                            &a.signal,
                            Signal::Status {
                                cc_attempt: Some(_),
                                ..
                            }
                        )
                    });
            if no_application || q.role.role().is_some_and(|r| r != max.role) {
                evaluated += 1;
                continue;
            }
            let s = cc_rows(
                self,
                index.graded_at(self, &max.entity.id, &stage, q, &reference)?,
                q,
                current,
            )?;
            let s = index.grade_cc(self, s, q, current)?;
            evaluated += 1;
            if q.role.role().is_some_and(|r| r != s.role) {
                continue;
            }
            let indices = selected(&s, q);
            if indices.is_empty() {
                continue;
            }
            cards.push(MechanicalCard {
                entity: s.entity.clone(),
                role: s.role,
                stage: s.stage.clone(),
                portrait_id: s.portrait_id.clone(),
                release_year: s.release_year,
                release_month: s.release_month,
                witnesses: indices.iter().map(|i| summary(&s, *i)).collect(),
                coherent_alternatives: choices(&s, q).len(),
                fulfillment: fulfillment(indices.iter().map(|i| &s.rows[*i].summary), q),
                role_positions: role_positions(&index, &reference, &s, &indices),
            });
        }
        // No cross-layer sum or normalization tie-break: equal bands use a stable name/ID order.
        sort_cards(&mut cards, q);
        Ok(MechanicalResponse { scope, release_years:index.max.values().filter_map(|s|s.release_year).collect::<std::collections::BTreeSet<_>>().into_iter().collect(), model_version:MODEL.into(),catalogue:self.identity().to_string(),opponent_policy:"General — exact minimum over enemy selector classes".into(),total:cards.len(),cards,evaluated,omitted_current,reference_stage:"MAX; independent populations for Self / Allies and each effective metric".into(),counted_contribution:if q.has_cc(){"Numeric profiles count simultaneous Static + Compatible setup. CC bands use versioned adaptive MAX references; conditional Boost candidates are opt-in and never certify a confirmed minimum. No uptime or final CC probability assumption.".into()}else{"Simultaneous Static + Compatible setup; Conditional/Event evidence excluded. No uptime assumption.".into()},order_note:"Requirements meeting the minimum first; then counts in Exceptional, Very High, High, Moderate and Minor, in that order. Stable order for remaining incomparable ties; no sum of magnitudes.".into(),index_build_ms:index.build_ms,query_ms:started.elapsed().as_secs_f64()*1000. })
    }
    pub fn explain_mechanical(
        &self,
        id: &ContentId,
        stage: &Stage,
        q: &MechanicalRequest,
    ) -> AppResult<MechanicalExplanation> {
        self.explain_mechanical_with_current(id, stage, q, &CurrentStages::default())
    }
    pub fn explain_mechanical_with_current(
        &self,
        id: &ContentId,
        stage: &Stage,
        q: &MechanicalRequest,
        current: &CurrentStages,
    ) -> AppResult<MechanicalExplanation> {
        q.validate()?;
        let started = Instant::now();
        let index = self.mechanical_index()?;
        let reference = index.reference_for(q)?;
        let scope = index.scope(q, &reference);
        let s = cc_rows(
            self,
            index.graded_at(self, id, stage, q, &reference)?,
            q,
            current,
        )?;
        let s = index.grade_cc(self, s, q, current)?;
        let selected_indices = selected(&s, q);
        let cc_source_nature = if q.has_cc() {
            selected_indices
                .first()
                .or(Some(&0))
                .and_then(|i| s.rows.get(*i))
                .and_then(|r| r.summary.cc.as_ref())
                .map(|c| c.source_nature)
        } else {
            None
        };
        let mut representatives = vec![];
        let mut groups = BTreeMap::new();
        let mut mapping = vec![];
        for (i, r) in s.rows.iter().enumerate() {
            if cc_source_nature.is_some_and(|nature| {
                r.summary
                    .cc
                    .as_ref()
                    .is_some_and(|c| c.source_nature != nature)
            }) {
                mapping.push(None);
                continue;
            }
            let key = (
                r.summary.side,
                r.summary.recipient.character_id.clone(),
                serde_json::to_string(&(&r.summary.natures, &r.summary.cc)).unwrap(),
            );
            let group = *groups.entry(key).or_insert_with(|| {
                let group = representatives.len();
                representatives.push(i);
                group
            });
            mapping.push(Some(group));
        }
        let indices = selected_indices
            .iter()
            .filter_map(|i| mapping[*i])
            .collect();
        let mut matching_witness_indices: Vec<_> = choices(&s, q)
            .into_iter()
            .flatten()
            .filter_map(|i| mapping[i])
            .collect();
        matching_witness_indices.sort();
        matching_witness_indices.dedup();
        // Full detail remains lazy and source-local. Population rows are reported by a separate API.
        let populations = reference
            .populations
            .iter()
            .map(|p| {
                let mut p = p.clone();
                p.rows.clear();
                p
            })
            .collect();
        let cc_counters = if q.has_cc() {
            let sources: Vec<_> = self
                .engine()
                .entities()
                .iter()
                .filter_map(|signals| {
                    if signals.entity.kind != EntityKind::Ninja {
                        return Some(signals.clone());
                    }
                    crate::mechanical_cc::receiver_stage(self, &signals.entity.id, q.stage, current)
                        .and_then(|stage| self.signals_at(&signals.entity.id, &stage).ok())
                        .map(|s| s.as_ref().clone())
                })
                .collect();
            let mut report =
                crate::mechanical_cc::context(self, &s.entity.id, &s.stage, Nature::None, None)?
                    .application;
            control_counters(&mut report, &sources, &self.snapshot.stats);
            Some(report.counters)
        } else {
            None
        };
        let envelopes = representatives
            .iter()
            .map(|i| {
                let row = &s.rows[*i];
                let mut envelope = row.envelope.as_ref().clone();
                // cc_rows expands the certified numeric selector-equivalence class into real dealers.
                // The source-only numeric projection is identical; its proof must name the actual
                // selected actor, not the cached equivalence representative. No recipient kit enters
                // these numeric values; that kit is consulted separately by the CC adapter.
                if row.summary.cc.is_some() {
                    envelope.recipient = row.summary.recipient.clone();
                    for scenario in &mut envelope.scenarios {
                        scenario.impact.context.recipient = row.summary.recipient.clone();
                    }
                }
                envelope
            })
            .collect();
        Ok(MechanicalExplanation { cc_source_nature, cc_counters, scope, model_version:MODEL.into(),entity:s.entity.clone(),stage:s.stage.clone(),witnesses:representatives.iter().map(|i|summary(&s,*i)).collect(),envelopes,witness_indices:indices,matching_witness_indices,populations,elapsed_ms:started.elapsed().as_secs_f64()*1000.,projection_ms:s.elapsed_ms,ally_resolution_ms:s.ally_ms,real_recipient_contexts_examined:s.logical_recipients,contexts_projected:s.rows.len(),scope_note:"General floors are guaranteed nominal shifts in the applicable segment, not damage avoided. Nature is a controllable discovery hypothesis. Allies is one real compatible recipient, not team coverage. HP and counters do not raise Mitigation. CC Application/Boost use fixed scopes, versioned adaptive MAX references and coherent declarative witnesses. CC Boost bands describe comparative capacity; a confirmed minimum additionally requires compatible demonstrated conditions. Role positions are shown only for scalar values equal to this source\'s MAX benchmark value; never for lower joint witnesses or whole vectors.".into(),not_evaluated:s.not_evaluated.clone(),fulfillment:fulfillment(selected_indices.iter().map(|i| &s.rows[*i].summary),q),role_positions:role_positions(&index,&reference,&s,&selected_indices) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defensive_vector_balance_and_combination_policy() {
        use Band::*;
        for (a, b, expected) in [
            (VeryHigh, None, High),
            (VeryHigh, Minor, High),
            (VeryHigh, Moderate, VeryHigh),
            (High, Minor, High),
            (High, None, Moderate),
            (Moderate, Moderate, High),
            (High, High, VeryHigh),
            (Exceptional, Moderate, VeryHigh),
            (Exceptional, High, Exceptional),
            (Exceptional, None, VeryHigh),
            (Minor, Minor, Minor),
            (VeryHigh, VeryHigh, VeryHigh),
            (Minor, None, Minor),
            (None, None, None),
        ] {
            assert_eq!(
                defensive_vector_band((a, a != None), (b, b != None)),
                expected
            );
            assert_eq!(
                defensive_vector_band((b, b != None), (a, a != None)),
                expected
            );
        }
        // Absence and positive unbanded evidence are distinct; neither earns a promotion.
        assert_eq!(
            defensive_vector_band((Moderate, true), (None, true)),
            Moderate
        );
        assert_eq!(
            defensive_vector_band((Moderate, true), (None, false)),
            Minor
        );
        assert_eq!(defensive_vector_band((None, true), (None, true)), None);
    }
    #[test]
    fn defensive_vector_policy_is_monotone_over_all_classified_pairs() {
        for a in Band::ALL {
            for b in Band::ALL {
                let lower = defensive_vector_band((a, a != Band::None), (b, b != Band::None));
                for higher_a in Band::ALL.into_iter().filter(|v| *v >= a) {
                    for higher_b in Band::ALL.into_iter().filter(|v| *v >= b) {
                        assert!(
                            defensive_vector_band(
                                (higher_a, higher_a != Band::None),
                                (higher_b, higher_b != Band::None)
                            ) >= lower
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn defensive_vector_uses_one_defense_mechanism_and_only_the_same_context() {
        use MechanicalMetric::*;
        let mut w = row(Side::SelfOnly, Nature::Fire, Band::Moderate, Band::High).summary;
        for metric in MechanicalMetric::ALL {
            if !w.values.iter().any(|v| v.metric == metric) {
                w.values.push(MechanicalValue {
                    metric,
                    general_floor: 0.,
                    matchup_max: 0.,
                    band: Band::None,
                    normalization: None,
                    state: "test".into(),
                });
            }
        }
        let set = |w: &mut MechanicalWitness, metric, value, band| {
            let v = w.values.iter_mut().find(|v| v.metric == metric).unwrap();
            v.general_floor = value;
            v.band = band;
        };
        set(&mut w, DefenseStrategy, 40., Band::Moderate);
        let vector = |w: &MechanicalWitness| {
            assessment(w, MechanicalProfile::Tanking)
                .layers
                .into_iter()
                .find(|l| l.layer == MechanicalLayer::AttackDefense)
                .unwrap()
        };
        // Two DEF channels cannot substitute for suppression, including a matchup-only maximum.
        w.values
            .iter_mut()
            .find(|v| v.metric == EnemyAttack)
            .unwrap()
            .matchup_max = 50.;
        assert_eq!(vector(&w).band, Band::Minor);
        let mut wind = w.clone();
        wind.recipient.nature = Nature::Wind;
        set(&mut wind, DefensePhysical, 0., Band::None);
        set(&mut wind, DefenseStrategy, 0., Band::None);
        set(&mut wind, EnemyAttack, 30., Band::Moderate);
        assert_eq!(vector(&wind).band, Band::Minor);
        set(&mut w, EnemyAttack, 30., Band::Moderate);
        assert_eq!(vector(&w).band, Band::High);
        set(&mut w, DefensePhysical, 50., Band::High);
        set(&mut w, EnemyAttack, 35., Band::High);
        assert_eq!(vector(&w).band, Band::VeryHigh);
        assert_eq!(vector(&w).independent_strong_components, 2);
        // Scalars and the offensive vector retain their existing aggregation.
        set(&mut w, DefensiveDrAir, 140., Band::Exceptional);
        set(&mut w, DefensiveFinalDamage, 40., Band::VeryHigh);
        set(&mut w, Attack, 60., Band::VeryHigh);
        assert_eq!(
            assessment(&w, MechanicalProfile::Tanking).band,
            Band::Exceptional
        );
        assert_eq!(
            assessment(&w, MechanicalProfile::AntiControl).band,
            Band::High
        );
        assert_eq!(
            assessment(&w, MechanicalProfile::Damage).band,
            Band::VeryHigh
        );
        assert_eq!(
            w.values
                .iter()
                .find(|v| v.metric == EnemyAttack)
                .unwrap()
                .band,
            Band::High
        );
    }
    fn row(side: Side, nature: Nature, tanking: Band, cc: Band) -> ContextRow {
        let id = if side == Side::SelfOnly {
            "source"
        } else {
            "receiver"
        };
        let recipient = Actor {
            actor_id: id.into(),
            character_id: id.into(),
            team: "player".into(),
            role: NinjaRole::Support,
            nature,
            gender: Some(Gender::Male),
            combat_type: Some(CombatType::Taijutsu),
            character_group_ids: vec![],
            is_main_character: false,
            active: true,
            alive: true,
        };
        let profiles = vec![
            ProfileAssessment {
                profile: MechanicalProfile::Tanking,
                band: tanking,
                primary_layer: MechanicalLayer::AttackDefense,
                layers: vec![LayerAssessment {
                    layer: MechanicalLayer::AttackDefense,
                    band: tanking,
                    components: vec![
                        MechanicalMetric::DefensePhysical,
                        MechanicalMetric::EnemyAttack,
                    ],
                    independent_strong_components: 1,
                    primary_component: Some(MechanicalMetric::DefensePhysical),
                }],
                breadth: "Specialist".into(),
            },
            ProfileAssessment {
                profile: MechanicalProfile::AntiControl,
                band: cc,
                primary_layer: MechanicalLayer::AntiControl,
                layers: vec![],
                breadth: "Specialist".into(),
            },
        ];
        ContextRow {
            summary: MechanicalWitness {
                side,
                recipient: recipient.clone(),
                recipient_name: id.into(),
                equivalent_recipients: vec![],
                natures: vec![nature],
                values: vec![
                    MechanicalValue {
                        metric: MechanicalMetric::AntiControl,
                        general_floor: if cc == Band::None { 0. } else { 25. },
                        matchup_max: 25.,
                        band: cc,
                        normalization: None,
                        state: "test".into(),
                    },
                    MechanicalValue {
                        metric: MechanicalMetric::DefensePhysical,
                        general_floor: if tanking == Band::None { 0. } else { 50. },
                        matchup_max: 50.,
                        band: tanking,
                        normalization: None,
                        state: "test".into(),
                    },
                    MechanicalValue {
                        metric: MechanicalMetric::EnemyAttack,
                        general_floor: 0.,
                        matchup_max: 0.,
                        band: Band::None,
                        normalization: None,
                        state: "test".into(),
                    },
                ],
                profiles,
                hp_survivability: 1000.,
                robustness: vec![],
                requirements: vec![],
                cc: None,
            },
            envelope: Arc::new(GeneralOpponentEnvelope {
                universe: OpponentUniverse {
                    policy: "test".into(),
                    dimensions: vec![],
                    logical_contexts: 1,
                    equivalence_classes: 1,
                    note: "test".into(),
                },
                recipient,
                values: vec![],
                scenarios: vec![],
            }),
        }
    }
    fn source(rows: Vec<ContextRow>) -> SourceRows {
        SourceRows {
            entity: EntityRef {
                kind: EntityKind::Ninja,
                id: "source".into(),
                name: "test".into(),
            },
            role: NinjaRole::Support,
            stage: Stage::default(),
            portrait_id: None,
            release_year: Some(2025),
            release_month: Some(1),
            rows,
            elapsed_ms: 0.,
            ally_ms: 0.,
            logical_recipients: 1,
            not_evaluated: vec![],
        }
    }
    fn q(impact: RecipientMode) -> MechanicalRequest {
        MechanicalRequest {
            profiles: vec![MechanicalProfile::Tanking, MechanicalProfile::AntiControl],
            min_band: Band::High,
            impact,
            role: NinjaRoleFilter::All,
            stage: StageChoice::Max,
            layer: None,
            release_period: None,
            benchmark: BenchmarkMode::FullCatalogue,
            atk_def_reference: AtkDefReference::Current,
            match_count: None,
            profile_minimums: BTreeMap::new(),
            include_unclassified: false,
            include_conditional_cc: false,
        }
    }
    #[test]
    fn and_cannot_join_incompatible_natures_or_split_query_across_self_and_ally() {
        let s = source(vec![
            row(Side::SelfOnly, Nature::Fire, Band::High, Band::None),
            row(Side::SelfOnly, Nature::Wind, Band::None, Band::High),
            row(Side::Allies, Nature::Water, Band::None, Band::High),
        ]);
        for mode in [
            RecipientMode::SelfOnly,
            RecipientMode::Any,
            RecipientMode::SelfAndAllies,
        ] {
            assert!(choices(&s, &q(mode)).is_empty());
        }
    }
    #[test]
    fn self_and_allies_require_two_full_queries_and_basic_capacity() {
        let mut s = source(vec![
            row(Side::SelfOnly, Nature::Fire, Band::High, Band::High),
            row(Side::Allies, Nature::Water, Band::High, Band::High),
        ]);
        assert_eq!(
            choices(&s, &q(RecipientMode::SelfAndAllies)),
            vec![vec![0, 1]]
        );
        s.rows[0].summary.recipient.role = NinjaRole::Vanguard;
        s.rows[1].summary.recipient.role = NinjaRole::Vanguard;
        assert!(choices(&s, &q(RecipientMode::SelfAndAllies)).is_empty());
        s.rows[1].summary.recipient.role = NinjaRole::Assaulter;
        assert_eq!(choices(&s, &q(RecipientMode::SelfAndAllies)).len(), 1);
        s.rows[1].summary.recipient.character_id = s.rows[0].summary.recipient.character_id.clone();
        assert!(choices(&s, &q(RecipientMode::SelfAndAllies)).is_empty());
    }
    #[test]
    fn vector_dominance_respects_components_without_a_sum_or_breadth_lift() {
        let w = row(Side::SelfOnly, Nature::None, Band::High, Band::None).summary;
        let weaker = MechanicalCard {
            entity: EntityRef {
                kind: EntityKind::Ninja,
                id: "weak".into(),
                name: "A weak".into(),
            },
            role: NinjaRole::Support,
            stage: Stage::default(),
            portrait_id: None,
            release_year: None,
            release_month: None,
            witnesses: vec![w.clone()],
            coherent_alternatives: 1,
            fulfillment: fulfillment(
                [&w],
                &MechanicalRequest {
                    profiles: vec![MechanicalProfile::Tanking],
                    ..q(RecipientMode::SelfOnly)
                },
            ),
            role_positions: vec![],
        };
        let mut stronger = weaker.clone();
        stronger.entity.id = "strong".into();
        stronger.entity.name = "Z stronger".into();
        stronger.witnesses[0].values[2].general_floor = 35.;
        let mut q = q(RecipientMode::SelfOnly);
        q.profiles = vec![MechanicalProfile::Tanking];
        assert!(vector_dominates(&stronger, &weaker, &q));
        assert!(!vector_dominates(&weaker, &stronger, &q));
        let mut cards = vec![weaker, stronger];
        sort_cards(&mut cards, &q);
        assert_eq!(cards[0].entity.id.0, "strong");
        assert_eq!(cards[0].witnesses[0].profiles[0].band, Band::High);
        let weak = row(Side::SelfOnly, Nature::None, Band::High, Band::None);
        let mut strong = weak.clone();
        strong.summary.values[2].general_floor = 35.;
        strong.summary.recipient.nature = Nature::Fire;
        let s = source(vec![weak, strong]);
        assert_eq!(selected(&s, &q), vec![1]);
    }
    #[test]
    fn mechanical_contract_rejects_legacy_profiles_and_enemy_best_contexts() {
        let request = serde_json::json!({"profiles":["CONTROL"],"min_band":"HIGH"});
        assert!(serde_json::from_value::<MechanicalRequest>(request).is_err());
        let request = serde_json::json!({"profiles":["TANKING"],"min_band":"HIGH","opponent":"BEST_COMPATIBLE"});
        assert!(serde_json::from_value::<MechanicalRequest>(request).is_err());
    }
    #[test]
    fn flexible_intensity_never_relaxes_presence_or_counts_matchup_hp_as_mitigation() {
        let mut s = source(vec![
            row(Side::SelfOnly, Nature::Fire, Band::High, Band::VeryHigh),
            row(Side::Allies, Nature::Water, Band::Moderate, Band::Moderate),
        ]);
        let mut q = q(RecipientMode::SelfAndAllies);
        assert!(choices(&s, &q).is_empty());
        q.match_count = Some(3);
        assert!(choices(&s, &q).is_empty());
        q.match_count = Some(2);
        assert_eq!(choices(&s, &q), vec![vec![0, 1]]);
        let f = fulfillment(s.rows.iter().map(|r| &r.summary), &q);
        assert_eq!((f.total, f.present, f.met, f.required), (4, 4, 2, 2));
        // Baseline/unbanded positive contribution still exists; zero/matchup-only does not.
        s.rows[1].summary.profiles[1].band = Band::None;
        s.rows[1].summary.values[0].band = Band::None;
        assert_eq!(choices(&s, &q).len(), 1);
        s.rows[1].summary.values[0].general_floor = 0.;
        s.rows[1].summary.values[0].matchup_max = 30.;
        q.match_count = Some(1);
        assert!(choices(&s, &q).is_empty());
        s.rows[1].summary.values[0].general_floor = 25.;
        s.rows[1].summary.values[1].general_floor = 0.;
        assert!(choices(&s, &q).is_empty()); // HP1000 cannot substitute for missing vector.
    }
    #[test]
    fn flexible_queries_preserve_same_recipient_nature_and_pair_capacity() {
        let mut s = source(vec![
            row(Side::SelfOnly, Nature::Fire, Band::High, Band::Minor),
            row(Side::SelfOnly, Nature::Wind, Band::Minor, Band::High),
            row(Side::Allies, Nature::Water, Band::Minor, Band::High),
        ]);
        let mut q = q(RecipientMode::SelfAndAllies);
        q.match_count = Some(3);
        assert!(choices(&s, &q).is_empty()); // Neither Self context can supply both High requirements.
        q.match_count = Some(2);
        assert_eq!(choices(&s, &q).len(), 2);
        s.rows[0].summary.recipient.role = NinjaRole::Vanguard;
        s.rows[1].summary.recipient.role = NinjaRole::Vanguard;
        s.rows[2].summary.recipient.role = NinjaRole::Vanguard;
        assert!(choices(&s, &q).is_empty());
        // Any evaluates one whole side; it cannot count one High from each side.
        q.impact = RecipientMode::Any;
        assert!(choices(&s, &q).is_empty());
        q.match_count = Some(1);
        assert_eq!(choices(&s, &q).len(), 3);
    }
    #[test]
    fn sorting_uses_met_count_then_band_histogram_and_witness_selection_agrees() {
        let q = MechanicalRequest {
            min_band: Band::Moderate,
            ..q(RecipientMode::SelfAndAllies)
        };
        let first = source(vec![
            row(Side::SelfOnly, Nature::Fire, Band::Moderate, Band::VeryHigh),
            row(Side::Allies, Nature::Water, Band::Moderate, Band::Moderate),
        ]);
        let second = source(vec![
            row(Side::SelfOnly, Nature::Fire, Band::VeryHigh, Band::VeryHigh),
            row(Side::Allies, Nature::Water, Band::Moderate, Band::Moderate),
        ]);
        let card = |s: &SourceRows, name: &str| MechanicalCard {
            entity: EntityRef {
                kind: EntityKind::Ninja,
                id: name.into(),
                name: name.into(),
            },
            role: s.role,
            stage: s.stage.clone(),
            portrait_id: None,
            release_year: None,
            release_month: None,
            witnesses: s.rows.iter().map(|r| r.summary.clone()).collect(),
            coherent_alternatives: 1,
            fulfillment: fulfillment(s.rows.iter().map(|r| &r.summary), &q),
            role_positions: vec![],
        };
        let mut cards = vec![card(&first, "A first"), card(&second, "Z second")];
        sort_cards(&mut cards, &q);
        assert_eq!(cards[0].entity.name, "Z second"); // Two Very High beat one, without band sums.
        let mut contexts = first.clone();
        let mut stronger = contexts.rows[0].clone();
        stronger.summary.profiles[0].band = Band::VeryHigh;
        stronger.summary.recipient.nature = Nature::Earth;
        contexts.rows.push(stronger);
        assert_eq!(selected(&contexts, &q), vec![2, 1]);
        let mut high = q.clone();
        high.min_band = Band::High;
        high.match_count = Some(1);
        let mut strong_one = card(&first, "A exceptional");
        strong_one.witnesses[0].profiles[1].band = Band::Exceptional;
        strong_one.fulfillment = fulfillment(strong_one.witnesses.iter(), &high);
        let mut strong_two = card(&second, "Z two high");
        strong_two.fulfillment = fulfillment(strong_two.witnesses.iter(), &high);
        let mut cards = vec![strong_one, strong_two];
        sort_cards(&mut cards, &high);
        assert_eq!(cards[0].entity.name, "Z two high"); // Met count precedes a single higher band.
    }
    #[test]
    fn match_contract_defaults_dynamic_all_and_rejects_invalid_counts() {
        let request: MechanicalRequest = serde_json::from_value(serde_json::json!({"profiles":["TANKING","ANTI_CONTROL"],"min_band":"HIGH","impact":"SELF_AND_ALLIES"})).unwrap();
        assert_eq!(request.match_count, None);
        assert_eq!(request.requirement_count(), 4);
        for count in [0, 5] {
            let mut q = request.clone();
            q.match_count = Some(count);
            assert!(q.validate().is_err());
        }
        let mut q = request.clone();
        q.match_count = Some(2);
        assert!(q.validate().is_ok());
        q.min_band = Band::VeryHigh;
        assert!(q.validate().is_ok());
        q.profiles.push(MechanicalProfile::Damage);
        q.match_count = None;
        assert_eq!(q.requirement_count(), 6);
        q.impact = RecipientMode::Any;
        assert_eq!(q.requirement_count(), 3);
        q.profiles.push(MechanicalProfile::Damage);
        assert!(q.validate().is_err());
        let roundtrip: MechanicalRequest =
            serde_json::from_value(serde_json::to_value(&request).unwrap()).unwrap();
        assert_eq!(roundtrip.match_count, None);
    }
    #[test]
    fn role_positions_omit_lower_joint_values_and_preserve_ties_and_denominator() {
        let mut s = source(vec![row(
            Side::SelfOnly,
            Nature::Fire,
            Band::High,
            Band::High,
        )]);
        let mut other = s.clone();
        other.entity.id = "other".into();
        let stats = PopulationStats::new(vec![70., 70.], 2, &NormalizationConfig::default());
        let reference = MechanicalReference {
            ninjas: 2,
            build_ms: 0.,
            populations: vec![MechanicalPopulation {
                side: Side::SelfOnly,
                metric: MechanicalMetric::AntiControl,
                stats,
                all_values: vec![70., 70.],
                zero_or_negative: 0,
                all_median: 70.,
                prevalence: 1.,
                none_positive: 0,
                template_none_positive: 0,
                percentiles: [70.; 5],
                rows: vec![
                    PopulationRow {
                        id: s.entity.id.clone(),
                        name: "source".into(),
                        value: 70.,
                        normalization: None,
                        band: Band::High,
                    },
                    PopulationRow {
                        id: other.entity.id.clone(),
                        name: "other".into(),
                        value: 70.,
                        normalization: None,
                        band: Band::High,
                    },
                ],
            }],
        };
        let index = MechanicalIndex {
            cc_sources: Mutex::new(BTreeMap::new()),
            cc_references: Mutex::new(BTreeMap::new()),
            max: BTreeMap::from([
                (s.entity.id.clone(), Arc::new(s.clone())),
                (other.entity.id.clone(), Arc::new(other)),
            ]),
            reference: Arc::new(reference),
            cohorts: Mutex::new(BTreeMap::new()),
            stages: Mutex::new(BTreeMap::new()),
            build_ms: 0.,
        };
        assert!(role_positions(&index, &index.reference, &s, &[0]).is_empty()); // Actual25 vs independent max70.
        s.rows[0].summary.values[0].general_floor = 70.;
        let positions = role_positions(&index, &index.reference, &s, &[0]);
        assert_eq!(
            (
                positions[0].rank_first,
                positions[0].rank_last,
                positions[0].total_candidates
            ),
            (1, 2, 2)
        );
        s.stage = Stage("AW1".into());
        assert!(role_positions(&index, &index.reference, &s, &[0]).is_empty());
    }
}
