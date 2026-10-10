//! Guided Discovery (Strategic Profiles UI; docs/43, ADR-045): the presentation contract over the
//! Strategic Signals Engine. Nothing here scores: bands, thresholds, percentiles, shapes, hybrids,
//! counters, coverage and carrier totals all come from `engine::strategic` (docs/42). This module
//! only decides
//!
//! * which signals an entity is evaluated with (the awakening/stage choice `Base | Current | Max`,
//!   always against the discovery populations at MAX, docs/42 §13);
//! * what the user's `Current` stage is: the awakening stored in their Saved Ninja Builds, and only
//!   when those builds agree (never guessed; Equipment and Accessories have no stored stage);
//! * how an `EntityProfile` is projected into scannable cards and the "Why?" explanation (labels,
//!   recipients in words, the normalization of each contribution as recorded).
//!
//! A `DiscoveryIndex` is built once per catalogue identity (`pack@version+rN`) and reused for every
//! interaction; the desktop drops it when the catalogue changes.
use crate::{
    AppResult,
    catalogue::{CatalogueIdentity, CatalogueSnapshot},
    presentation::{immunity_label, label, stat_label, target},
    strategic_impact::NinjaRoleFilter,
    strategic_impact_evidence::{MechanicalImpactEvidence, mechanical_evidence},
};
use domain::*;
use engine::NinjaAbility;
use engine::strategic::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

pub use engine::strategic::{Band, EntityKind, Lens, StrategicProfile, Tier};

/// Which stage an entity is evaluated at. Populations are always the discovery ones (every entity
/// at its maximum stage), so a Base or Current profile reads "this unit at this stage, against the
/// catalogue".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StageChoice {
    Base,
    Current,
    #[default]
    Max,
}

/// The minimum bands the UI offers for the AND filter: the engine default first.
pub const QUERY_MIN_BAND_CHOICES: [Band; 2] = [DEFAULT_QUERY_MIN_BAND, Band::High];

/// Everything the controls need, from the engine's own defaults (the UI duplicates none).
#[derive(Debug, Clone, Serialize)]
pub struct DiscoveryOptions {
    pub profiles: Vec<StrategicProfile>,
    pub min_bands: Vec<Band>,
    pub default_min_band: Band,
    /// The band two profiles must reach for the derived hybrid label (not a filter).
    pub hybrid_min_band: Band,
    pub tiers: Vec<Tier>,
    pub default_tier: Tier,
    pub lenses: Vec<Lens>,
    pub stages: Vec<StageChoice>,
    pub default_stage: StageChoice,
    pub kinds: Vec<EntityKind>,
}
pub fn options() -> DiscoveryOptions {
    DiscoveryOptions {
        profiles: StrategicProfile::ALL.to_vec(),
        min_bands: QUERY_MIN_BAND_CHOICES.to_vec(),
        default_min_band: DEFAULT_QUERY_MIN_BAND,
        hybrid_min_band: StrategicConfig::default().hybrid_min_band,
        tiers: vec![Tier::Guaranteed, Tier::Base, Tier::Potential],
        default_tier: Tier::default(),
        lenses: vec![Lens::Carrier, Lens::Enabler, Lens::Suppressor],
        stages: vec![StageChoice::Base, StageChoice::Current, StageChoice::Max],
        default_stage: StageChoice::default(),
        kinds: vec![
            EntityKind::Ninja,
            EntityKind::Equipment,
            EntityKind::Accessory,
        ],
    }
}

fn default_min_band() -> Band {
    DEFAULT_QUERY_MIN_BAND
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DiscoveryRequest {
    /// Opt-in declarative Control view. Absent keeps legacy profile requests unchanged.
    #[serde(default)]
    pub control: Option<ControlQuery>,
    pub profiles: Vec<StrategicProfile>,
    #[serde(default = "default_min_band")]
    pub min_band: Band,
    #[serde(default)]
    pub tier: Tier,
    /// Absent = every lens.
    #[serde(default)]
    pub lens: Option<Lens>,
    #[serde(default)]
    pub stage: StageChoice,
    pub kind: EntityKind,
    /// Output restriction only. Counts and evaluation stay on the legacy query.
    #[serde(default)]
    pub role: NinjaRoleFilter,
}
impl DiscoveryRequest {
    fn profile_request(&self) -> ProfileRequest {
        ProfileRequest {
            tier: self.tier,
            lens: self.lens,
            units: vec![],
        }
    }
}

/// The user's current stage of one Ninja, read from their Saved Ninja Builds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CurrentStage {
    /// Every saved build of the Ninja uses this awakening.
    Saved { stage: Stage, builds: usize },
    /// Saved builds disagree: no stage is chosen for the user.
    Ambiguous { stages: Vec<Stage> },
}
/// Current stages by Ninja id. A Ninja absent from the map has no saved build.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CurrentStages(BTreeMap<ContentId, CurrentStage>);
impl CurrentStages {
    /// From the awakening of every Saved Ninja Build (its `ProfileNinja`), nothing else.
    pub fn from_saved_builds(builds: &[SavedNinjaBuild]) -> Self {
        let mut seen: BTreeMap<ContentId, (BTreeSet<String>, usize)> = BTreeMap::new();
        for b in builds {
            let entry = seen
                .entry(b.build.profile.character_id.clone())
                .or_default();
            entry.0.insert(b.build.profile.awakening_stage.0.clone());
            entry.1 += 1;
        }
        Self(
            seen.into_iter()
                .map(|(id, (stages, builds))| {
                    let current = if stages.len() == 1 {
                        CurrentStage::Saved {
                            stage: Stage(stages.into_iter().next().unwrap_or_default()),
                            builds,
                        }
                    } else {
                        CurrentStage::Ambiguous {
                            stages: stages.into_iter().map(Stage).collect(),
                        }
                    };
                    (id, current)
                })
                .collect(),
        )
    }
    pub fn get(&self, id: &ContentId) -> Option<&CurrentStage> {
        self.0.get(id)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct EntityName {
    pub id: ContentId,
    pub name: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct AmbiguousCurrent {
    pub id: ContentId,
    pub name: String,
    pub stages: Vec<Stage>,
}
/// How the Current choice was resolved for the requested kind. Entities without a meaningful
/// Current stage are not evaluated (never silently replaced by Max) and are listed here.
#[derive(Debug, Clone, Serialize)]
pub struct CurrentReport {
    /// False for Equipment and Accessories: no current stage is stored for sets.
    pub kind_supported: bool,
    pub resolved: usize,
    pub missing: Vec<EntityName>,
    pub ambiguous: Vec<AmbiguousCurrent>,
    /// A saved stage the catalogue no longer has for that Ninja.
    pub unavailable: Vec<AmbiguousCurrent>,
}

/// Where the stage of a result comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StageSource {
    Max,
    Base,
    SavedBuild,
}

#[derive(Debug, Clone, Serialize)]
pub struct CardProfile {
    pub profile: StrategicProfile,
    pub band: Band,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<ShapeKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_axis: Option<String>,
    pub breadth_lift: bool,
    /// Availability of the contribution behind the peak (FORMATION, CONDITIONAL, EVENT matter).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_availability: Option<AvailabilityLevel>,
    pub selected: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HighlightKind {
    RareCapability,
    Counter,
}
/// A badge on a card: a rare capability or a counter of a selected profile (never in its band).
#[derive(Debug, Clone, Serialize)]
pub struct CardHighlight {
    pub kind: HighlightKind,
    pub profile: StrategicProfile,
    pub label: String,
    pub value: f64,
    pub band: Band,
}
#[derive(Debug, Clone, Serialize)]
pub struct DiscoveryCard {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control: Option<ControlReport>,
    pub entity: EntityRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portrait_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub stage: Stage,
    pub stage_source: StageSource,
    /// The selected profiles' bands (the AND), in query order.
    pub selected: Vec<ProfileBand>,
    pub bottleneck: Band,
    /// All four profiles, in `StrategicProfile::ALL` order.
    pub profiles: Vec<CardProfile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hybrid: Option<Hybrid>,
    pub highlights: Vec<CardHighlight>,
    /// Text lines the engine reports as not evaluated for this entity.
    pub not_evaluated: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct KindCount {
    pub kind: EntityKind,
    pub matches: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct DiscoveryResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_dealers: Option<Vec<EntityName>>,
    /// `pack@version+rN` the results were computed from.
    pub catalogue: String,
    pub kind: EntityKind,
    pub stage: StageChoice,
    pub min_band: Band,
    /// Matches of the same query for every kind it evaluated (the kind tabs); a kind Current
    /// cannot evaluate (sets) has no count.
    pub counts: Vec<KindCount>,
    /// Entities of `kind` that were evaluated.
    pub evaluated: usize,
    pub results: Vec<DiscoveryCard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<CurrentReport>,
}

// ---------------------------------------------------------------------------------------------
// "Why?" explanation: a projection of `EntityProfile`, nothing recomputed.

#[derive(Debug, Clone, Serialize)]
pub struct NormalizationView {
    /// `SCORED`, `AT_OR_BELOW_TEMPLATE` or `RARE_CAPABILITY`.
    pub outcome: String,
    pub n: usize,
    pub universe: usize,
    pub median: f64,
    pub raw_percentile: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shrunk_percentile: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio_to_median: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub band_by_percentile: Option<Band>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub band_by_ratio: Option<Band>,
    pub outlier: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<Template>,
}
/// One atom inside a contribution (talent + awakening auras to the same allies add up).
#[derive(Debug, Clone, Serialize)]
pub struct AtomPart {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ContributionView {
    pub axis: Axis,
    pub axis_label: String,
    pub signal: String,
    pub value: f64,
    pub band: Band,
    pub recipients: String,
    pub scope: ScopeClass,
    pub availability: AvailabilityLevel,
    /// Trigger, chance and duration of a conditional or event contribution, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability_note: Option<String>,
    pub unit: String,
    /// Human description of the population (kind, benchmark unit, recipients, availability).
    pub population: String,
    pub normalization: NormalizationView,
    pub parts: Vec<AtomPart>,
    /// Weaker alternatives (twins, disjoint recipients, other units) that do not add up.
    pub alternatives: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct AtomView {
    /// Consultable declarative capability; does not enable a Control ranking/profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc: Option<CcCapabilityView>,
    pub axis: Axis,
    pub axis_label: String,
    pub signal: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    pub recipients: String,
    pub availability: AvailabilityLevel,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability_note: Option<String>,
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CcCapabilityView {
    pub entity_id: domain::ContentId,
    pub unit: SignalUnit,
    pub trigger: String,
    pub conditions: Vec<domain::Condition>,
    pub status_id: String,
    pub control_function: Option<domain::CcFunction>,
    pub removal_policy: Option<domain::RemovalPolicy>,
    pub attempt: domain::CcAttempt,
    pub choice_group: Option<domain::CcChoiceGroup>,
    pub target: domain::TargetSelector,
    pub stage: domain::Stage,
    pub effect_id: domain::EffectId,
    pub action_index: usize,
    pub proc: Option<f64>,
    pub proc_scope: Option<domain::ChanceScope>,
    /// Preserved legacy chance, whose meaning is not confirmed as a CC base or a proc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy_chance: Option<f64>,
    pub duration_rounds: u32,
}
#[derive(Debug, Clone, Serialize)]
pub struct AxisView {
    pub axis: Axis,
    pub label: String,
    pub band: Band,
    pub contributions: Vec<ContributionView>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CoverageEntryView {
    pub population: String,
    pub n: usize,
    pub neutralized: usize,
    pub fraction: f64,
    pub max_source: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct CoverageView {
    pub against: String,
    pub rule: String,
    pub entries: Vec<CoverageEntryView>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CounterView {
    pub contribution: ContributionView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<CoverageView>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ChannelView {
    pub channel: DamageChannel,
    pub band: Band,
    pub axes: Vec<String>,
    pub unverified: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ShapeView {
    pub kind: ShapeKind,
    pub axes: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ProfileView {
    pub profile: StrategicProfile,
    pub band: Band,
    pub peak_band: Band,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_axis: Option<String>,
    pub breadth_lift: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<ShapeView>,
    pub axes: Vec<AxisView>,
    pub rare_capabilities: Vec<ContributionView>,
    pub counters: Vec<CounterView>,
    pub categorical_counters: Vec<AtomView>,
    pub capabilities: Vec<AtomView>,
    pub penalties: Vec<AtomView>,
    pub unscored: Vec<AtomView>,
    pub channels: Vec<ChannelView>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CarrierPartView {
    pub value: f64,
    pub recipients: String,
    pub scope: ScopeClass,
    pub availability: AvailabilityLevel,
    /// `ALWAYS`, `NATURES`, `NO`, `DEPENDS_ON_WEARER`.
    pub reach: String,
    pub natures: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub band: Option<Band>,
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CarrierTotalView {
    pub stat: String,
    pub axis_label: String,
    pub family: SignalFamily,
    pub guaranteed: f64,
    pub best: f64,
    pub best_natures: Vec<String>,
    pub parts: Vec<CarrierPartView>,
}
#[derive(Debug, Clone, Serialize)]
pub struct NotAddedView {
    pub reason: NotAddedReason,
    pub atom: AtomView,
}
#[derive(Debug, Clone, Serialize)]
pub struct CarrierView {
    pub context: String,
    pub totals: Vec<CarrierTotalView>,
    pub not_added: Vec<NotAddedView>,
}
#[derive(Debug, Clone, Serialize)]
pub struct NotEvaluatedView {
    pub reason: NotEvaluatedReason,
    pub location: String,
    pub text: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct Explanation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control: Option<ControlReport>,
    pub catalogue: String,
    pub entity: EntityRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portrait_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub stage: Stage,
    pub available_stages: Vec<Stage>,
    pub tier: Tier,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lens: Option<Lens>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hybrid: Option<Hybrid>,
    pub profiles: Vec<ProfileView>,
    pub carrier: CarrierView,
    /// Tempo: secondary, never a profile.
    pub tempo: Vec<ContributionView>,
    pub not_evaluated: Vec<NotEvaluatedView>,
    /// Atoms outside the requested tier or lens.
    pub outside_request: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanical_impact: Option<MechanicalImpactEvidence>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExplainRequest {
    pub id: ContentId,
    /// The exact stage of the result (`AW1`, `R2`...); absent = the discovery stage (MAX).
    #[serde(default)]
    pub stage: Option<Stage>,
    #[serde(default)]
    pub tier: Tier,
    #[serde(default)]
    pub lens: Option<Lens>,
    /// Current still selects awakening only, never a saved Nature.
    #[serde(default)]
    pub reference_stage: Option<StageChoice>,
}

// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
struct EntityMeta {
    portrait_id: Option<String>,
    subtitle: Option<String>,
}

/// The discovery index of one catalogue identity: the engine's `StrategicIndex` at MAX (the
/// populations), every entity's signals at its first stage (Base), and signals of other stages
/// extracted on demand and kept (Current).
pub struct DiscoveryIndex {
    identity: CatalogueIdentity,
    pub(crate) snapshot: Arc<CatalogueSnapshot>,
    index: StrategicIndex,
    base: HashMap<ContentId, EntitySignals>,
    meta: HashMap<ContentId, EntityMeta>,
    at_stage: Mutex<HashMap<(String, String), Arc<EntitySignals>>>,
    pub(crate) mechanical: Mutex<Option<Arc<crate::mechanical_discovery::MechanicalIndex>>>,
    pub(crate) gear: Mutex<Option<Arc<crate::gear_discovery::GearIndex>>>,
}
impl std::fmt::Debug for DiscoveryIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiscoveryIndex")
            .field("identity", &self.identity)
            .field("entities", &self.index.entities().len())
            .finish()
    }
}

fn signals_of(content: &Content, stage: &Stage, stats: &StatCatalogue) -> AppResult<EntitySignals> {
    Ok(match content {
        Content::NinjaDefinition(d) => ninja_signals(d, stage, stats)?,
        Content::EquipmentSetDefinition(d) => equipment_signals(d, stage, stats)?,
        Content::AccessorySetDefinition(d) => accessory_signals(d, stage, stats)?,
    })
}
fn content_id(content: &Content) -> &ContentId {
    match content {
        Content::NinjaDefinition(d) => &d.id,
        Content::EquipmentSetDefinition(d) => &d.id,
        Content::AccessorySetDefinition(d) => &d.id,
    }
}

impl DiscoveryIndex {
    /// Builds the index from a snapshot; archived definitions are never discovered.
    pub fn build(snapshot: Arc<CatalogueSnapshot>) -> Self {
        let index = crate::strategic_profiles::strategic_index(
            &snapshot,
            DiscoveryStage::Max,
            StrategicConfig::default(),
        );
        let mut base = HashMap::new();
        for entity in index.entities() {
            let Some(first) = entity.available_stages.first() else {
                continue;
            };
            if *first == entity.stage {
                continue;
            }
            if let Some(content) = snapshot
                .contents
                .iter()
                .find(|c| content_id(c) == &entity.entity.id)
                && let Ok(signals) = signals_of(content, first, &snapshot.stats)
            {
                base.insert(entity.entity.id.clone(), signals);
            }
        }
        let meta = snapshot
            .contents
            .iter()
            .map(|content| {
                let id = content_id(content).clone();
                let portrait_id = snapshot
                    .assets
                    .entity_assets
                    .iter()
                    .find(|r| r.entity_id.0 == id.0 && r.role == AssetRole::Portrait)
                    .map(|r| r.asset_id.as_str().to_string());
                let subtitle = match content {
                    Content::NinjaDefinition(n) => Some(
                        [
                            Some(label(&format!("{:?}", n.role))),
                            n.combat_type.map(|c| label(&format!("{c:?}"))),
                        ]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(" · "),
                    ),
                    _ => None,
                };
                (
                    id,
                    EntityMeta {
                        portrait_id,
                        subtitle,
                    },
                )
            })
            .collect();
        Self {
            identity: snapshot.identity(),
            snapshot,
            index,
            base,
            meta,
            at_stage: Mutex::new(HashMap::new()),
            mechanical: Mutex::new(None),
            gear: Mutex::new(None),
        }
    }
    pub fn identity(&self) -> &CatalogueIdentity {
        &self.identity
    }
    pub fn engine(&self) -> &StrategicIndex {
        &self.index
    }

    fn max_signals(&self, id: &ContentId) -> Option<&EntitySignals> {
        self.index.signals(id)
    }
    fn base_signals<'a>(&'a self, max: &'a EntitySignals) -> &'a EntitySignals {
        self.base.get(&max.entity.id).unwrap_or(max)
    }
    /// The signals of `id` at an exact stage (cached).
    pub(crate) fn signals_at(
        &self,
        id: &ContentId,
        stage: &Stage,
    ) -> AppResult<Arc<EntitySignals>> {
        let max = self
            .max_signals(id)
            .ok_or_else(|| format!("{id} is not in the strategic index"))?;
        if !max.available_stages.contains(stage) {
            return Err(format!("{} has no stage {}", max.entity.name, stage.0).into());
        }
        let key = (id.0.clone(), stage.0.clone());
        let mut cache = self
            .at_stage
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(signals) = cache.get(&key) {
            return Ok(signals.clone());
        }
        let signals = if *stage == max.stage {
            max.clone()
        } else if self.base_signals(max).stage == *stage {
            self.base_signals(max).clone()
        } else {
            let content = self
                .snapshot
                .contents
                .iter()
                .find(|c| content_id(c) == id)
                .ok_or_else(|| format!("Unknown catalogue entry {id}"))?;
            signals_of(content, stage, &self.snapshot.stats)?
        };
        let signals = Arc::new(signals);
        cache.insert(key, signals.clone());
        Ok(signals)
    }

    /// Runs a Guided Discovery query: AND of the selected profiles at `min_band`, ordered by the
    /// engine (`rank_matches`). Every kind is evaluated to count its matches; cards are returned for
    /// the requested kind only.
    pub fn discover(
        &self,
        request: &DiscoveryRequest,
        current: &CurrentStages,
    ) -> AppResult<DiscoveryResponse> {
        let profile_request = request.profile_request();
        let query = ProfileQuery {
            profiles: request.profiles.clone(),
            min_band: request.min_band,
            request: profile_request.clone(),
            kinds: vec![],
        };
        let control_query = request
            .control
            .as_ref()
            .filter(|_| request.profiles.contains(&StrategicProfile::Control));
        let other_query = ProfileQuery {
            profiles: request
                .profiles
                .iter()
                .copied()
                .filter(|p| *p != StrategicProfile::Control)
                .collect(),
            ..query.clone()
        };
        let paired = if let Some(id) = control_query.and_then(|q| q.dealer_id.as_ref()) {
            let n = self
                .ninja_definition(id)
                .ok_or_else(|| format!("Unknown Control dealer {id}"))?;
            let stage = match request.stage {
                StageChoice::Base => self
                    .base_signals(self.max_signals(id).ok_or("Dealer absent from index")?)
                    .stage
                    .clone(),
                StageChoice::Max => self
                    .max_signals(id)
                    .ok_or("Dealer absent from index")?
                    .stage
                    .clone(),
                StageChoice::Current => match current.get(id) {
                    Some(CurrentStage::Saved { stage, .. }) => stage.clone(),
                    _ => {
                        return Err(
                            "Control pairing needs an unambiguous saved dealer stage".into()
                        );
                    }
                },
            };
            let signals = self.signals_at(id, &stage)?;
            if !control_report(&signals, Some(n), &self.snapshot.stats, None, None).dealer {
                return Err(
                    "Control pairing requires a Ninja with an actual CC application".into(),
                );
            }
            Some((n, signals))
        } else {
            None
        };
        let mut control_reports = HashMap::new();
        let mut control_dealers = Vec::new();
        let mut control_sources = Vec::new();
        let mut counts: BTreeMap<EntityKind, usize> = options()
            .kinds
            .into_iter()
            .filter(|k| request.stage != StageChoice::Current || *k == EntityKind::Ninja)
            .map(|k| (k, 0))
            .collect();
        let mut matches: Vec<(QueryMatch, EntityProfile, StageSource)> = vec![];
        let mut evaluated = 0;
        let mut report = (request.stage == StageChoice::Current).then(|| CurrentReport {
            kind_supported: request.kind == EntityKind::Ninja,
            resolved: 0,
            missing: vec![],
            ambiguous: vec![],
            unavailable: vec![],
        });
        for max in self.index.entities() {
            let kind = max.entity.kind;
            let held: Arc<EntitySignals>;
            let (signals, source): (&EntitySignals, StageSource) = match request.stage {
                StageChoice::Max => (max, StageSource::Max),
                StageChoice::Base => (self.base_signals(max), StageSource::Base),
                StageChoice::Current => {
                    if kind != EntityKind::Ninja {
                        continue;
                    }
                    let name = || EntityName {
                        id: max.entity.id.clone(),
                        name: max.entity.name.clone(),
                    };
                    match current.get(&max.entity.id) {
                        None => {
                            if let Some(r) = report.as_mut().filter(|_| kind == request.kind) {
                                r.missing.push(name());
                            }
                            continue;
                        }
                        Some(CurrentStage::Ambiguous { stages }) => {
                            if let Some(r) = report.as_mut().filter(|_| kind == request.kind) {
                                r.ambiguous.push(AmbiguousCurrent {
                                    id: max.entity.id.clone(),
                                    name: max.entity.name.clone(),
                                    stages: stages.clone(),
                                });
                            }
                            continue;
                        }
                        Some(CurrentStage::Saved { stage, .. }) => {
                            match self.signals_at(&max.entity.id, stage) {
                                Ok(s) => {
                                    if let Some(r) =
                                        report.as_mut().filter(|_| kind == request.kind)
                                    {
                                        r.resolved += 1;
                                    }
                                    held = s;
                                    (&*held, StageSource::SavedBuild)
                                }
                                Err(_) => {
                                    if let Some(r) =
                                        report.as_mut().filter(|_| kind == request.kind)
                                    {
                                        r.unavailable.push(AmbiguousCurrent {
                                            id: max.entity.id.clone(),
                                            name: max.entity.name.clone(),
                                            stages: vec![stage.clone()],
                                        });
                                    }
                                    continue;
                                }
                            }
                        }
                    }
                }
            };
            if kind == request.kind {
                evaluated += 1;
            }
            if control_query.is_some() {
                control_sources.push(signals.clone());
            }
            let profile = self.index.evaluate(signals, &profile_request);
            let matched = if let Some(q) = control_query {
                let report = control_report(
                    signals,
                    self.ninja_definition(&signals.entity.id),
                    &self.snapshot.stats,
                    paired.as_ref().map(|(n, s)| (*n, s.as_ref())),
                    q.nature,
                );
                if report.dealer && kind == EntityKind::Ninja {
                    control_dealers.push(EntityName {
                        id: signals.entity.id.clone(),
                        name: signals.entity.name.clone(),
                    });
                }
                if !report.matches_query(q)
                    || !signals
                        .entity
                        .name
                        .to_lowercase()
                        .contains(&q.search.trim().to_lowercase())
                {
                    None
                } else {
                    control_reports.insert(signals.entity.id.clone(), report);
                    if other_query.profiles.is_empty() {
                        Some(QueryMatch {
                            entity: signals.entity.clone(),
                            stage: signals.stage.clone(),
                            bands: vec![],
                            bottleneck: Band::None,
                            band_sum: 0,
                            peak: Band::None,
                        })
                    } else {
                        match_profile(&profile, &other_query)?
                    }
                }
            } else {
                match_profile(&profile, &query)?
            };
            if let Some(m) = matched {
                *counts.entry(kind).or_default() += 1;
                if kind == request.kind {
                    matches.push((m, profile, source));
                }
            }
        }
        // The engine's order, carried back to the profiles.
        let mut ranked: Vec<QueryMatch> = matches.iter().map(|(m, _, _)| m.clone()).collect();
        rank_matches(&mut ranked);
        let mut by_id: HashMap<ContentId, (EntityProfile, StageSource)> = matches
            .into_iter()
            .map(|(m, p, s)| (m.entity.id, (p, s)))
            .collect();
        let mut results: Vec<DiscoveryCard> = ranked
            .into_iter()
            .filter(|m| request.kind != EntityKind::Ninja || request.role.role().is_none_or(|role|
                self.snapshot.contents.iter().any(|c| matches!(c, Content::NinjaDefinition(n) if n.id == m.entity.id && n.role == role))))
            .filter_map(|m| {
                let (profile, source) = by_id.remove(&m.entity.id)?;
                let mut card = self.card(&m, &profile, source, &request.profiles);
                card.control = control_reports.remove(&m.entity.id);
                if let Some(c) = &mut card.control { control_counters(c, &control_sources, &self.snapshot.stats); }
                Some(card)
            })
            .collect();
        if let Some(q) = control_query {
            results.sort_by(|a, b| {
                b.control
                    .as_ref()
                    .map(|c| c.order_component(q.order))
                    .unwrap_or(0)
                    .cmp(
                        &a.control
                            .as_ref()
                            .map(|c| c.order_component(q.order))
                            .unwrap_or(0),
                    )
                    .then(a.entity.name.cmp(&b.entity.name))
                    .then(a.entity.id.cmp(&b.entity.id))
            });
        }
        Ok(DiscoveryResponse {
            control_dealers: control_query.map(|_| {
                control_dealers.sort_by(|a, b| a.name.cmp(&b.name));
                control_dealers
            }),
            catalogue: self.identity.to_string(),
            kind: request.kind,
            stage: request.stage,
            min_band: request.min_band,
            counts: counts
                .into_iter()
                .map(|(kind, matches)| KindCount { kind, matches })
                .collect(),
            evaluated,
            results,
            current: report,
        })
    }

    fn card(
        &self,
        m: &QueryMatch,
        profile: &EntityProfile,
        source: StageSource,
        selected: &[StrategicProfile],
    ) -> DiscoveryCard {
        let meta = self.meta.get(&m.entity.id).cloned().unwrap_or_default();
        let profiles = profile
            .profiles
            .iter()
            .map(|p| CardProfile {
                profile: p.profile,
                band: p.band,
                shape: p.shape.as_ref().map(|s| s.kind),
                peak_axis: p.peak_axis.map(|a| a.label().to_string()),
                breadth_lift: p.breadth_lift,
                peak_availability: p
                    .axes
                    .first()
                    .filter(|a| a.band > Band::None)
                    .and_then(|a| a.contributions.first())
                    .map(|c| c.key.availability),
                selected: selected.contains(&p.profile),
            })
            .collect();
        let mut highlights = vec![];
        for p in profile
            .profiles
            .iter()
            .filter(|p| selected.contains(&p.profile))
        {
            for c in &p.rare_capabilities {
                highlights.push(CardHighlight {
                    kind: HighlightKind::RareCapability,
                    profile: p.profile,
                    label: c.key.axis.label().to_string(),
                    value: c.value,
                    band: c.band,
                });
            }
            for c in &p.counters {
                highlights.push(CardHighlight {
                    kind: HighlightKind::Counter,
                    profile: p.profile,
                    label: c.contribution.key.axis.label().to_string(),
                    value: c.contribution.value,
                    band: c.contribution.band,
                });
            }
        }
        // One badge per kind and label, strongest first.
        highlights.sort_by(|a, b| {
            (a.kind as u8, &a.label)
                .cmp(&(b.kind as u8, &b.label))
                .then(b.value.total_cmp(&a.value))
        });
        highlights.dedup_by(|a, b| a.kind == b.kind && a.label == b.label);
        DiscoveryCard {
            control: None,
            entity: m.entity.clone(),
            portrait_id: meta.portrait_id,
            subtitle: meta.subtitle,
            stage: m.stage.clone(),
            stage_source: source,
            selected: m.bands.clone(),
            bottleneck: m.bottleneck,
            profiles,
            hybrid: profile.hybrid.clone(),
            highlights,
            not_evaluated: profile.not_evaluated.len(),
        }
    }

    /// "Why?": the full profile of one entity at one stage, projected for presentation.
    pub fn explain(&self, request: &ExplainRequest) -> AppResult<Explanation> {
        let max = self
            .max_signals(&request.id)
            .ok_or_else(|| format!("{} is not in the strategic index", request.id))?;
        let signals = match &request.stage {
            Some(stage) => self.signals_at(&request.id, stage)?,
            None => Arc::new(max.clone()),
        };
        let profile = self.index.evaluate(
            &signals,
            &ProfileRequest {
                tier: request.tier,
                lens: request.lens,
                units: vec![],
            },
        );
        let meta = self.meta.get(&request.id).cloned().unwrap_or_default();
        let present = Presenter {
            stats: &self.snapshot.stats,
        };
        let mut control = control_report(
            &signals,
            self.ninja_definition(&request.id),
            &self.snapshot.stats,
            None,
            None,
        );
        control_counters(&mut control, self.index.entities(), &self.snapshot.stats);
        Ok(Explanation {
            control: Some(control),
            catalogue: self.identity.to_string(),
            entity: profile.entity.clone(),
            portrait_id: meta.portrait_id,
            subtitle: meta.subtitle,
            stage: profile.stage.clone(),
            available_stages: signals.available_stages.clone(),
            tier: request.tier,
            lens: request.lens,
            hybrid: profile.hybrid.clone(),
            profiles: profile
                .profiles
                .iter()
                .map(|p| present.profile(p))
                .collect(),
            carrier: present.carrier(&profile.carrier),
            tempo: profile
                .secondary
                .iter()
                .map(|c| present.contribution(c))
                .collect(),
            not_evaluated: profile
                .not_evaluated
                .iter()
                .map(|n| NotEvaluatedView {
                    reason: n.reason,
                    location: n.location.clone(),
                    text: n.text.clone(),
                })
                .collect(),
            outside_request: profile.outside_request,
            mechanical_impact: if signals.entity.kind == EntityKind::Ninja {
                Some(mechanical_evidence(
                    &self.snapshot,
                    &self.index,
                    &signals,
                    request.tier,
                    request.reference_stage == Some(StageChoice::Max)
                        || (request.reference_stage.is_none() && request.stage.is_none()),
                )?)
            } else {
                None
            },
        })
    }

    fn ninja_definition(&self, id: &ContentId) -> Option<&NinjaDefinition> {
        self.snapshot.contents.iter().find_map(|c| match c {
            Content::NinjaDefinition(n) if n.id == *id => Some(n),
            _ => None,
        })
    }
}

/// Labels and words for engine values; never a number of its own.
pub(crate) struct Presenter<'a> {
    pub(crate) stats: &'a StatCatalogue,
}
fn enum_code<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}
impl Presenter<'_> {
    fn status_label(&self, id: &str) -> String {
        self.stats
            .statuses
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.display_name.clone())
            .unwrap_or_else(|| label(id))
    }
    fn signal(&self, signal: &Signal) -> String {
        match signal {
            Signal::Stat { stat_id, .. } => stat_label(stat_id, self.stats),
            Signal::Immunity { mechanic_id } => {
                // An immunity to a protection reads as a bypass ("Bypass enemy Super Dodge").
                let name = immunity_label(mechanic_id);
                if name.starts_with("Bypass") {
                    name
                } else {
                    format!("Immune: {name}")
                }
            }
            Signal::Status { status_id, .. } => self.status_label(status_id),
            Signal::StatusStat {
                status_id, stat_id, ..
            } => format!(
                "{} (via {})",
                stat_label(stat_id, self.stats),
                self.status_label(status_id)
            ),
            Signal::Damage { damage_type, basis } => format!(
                "{} damage ({})",
                label(&enum_code(damage_type)),
                label(&enum_code(basis)).to_lowercase()
            ),
            Signal::Heal => "Heal".into(),
            Signal::Cleanse => "Cleanse".into(),
            Signal::Dispel => "Dispel".into(),
            Signal::RestoreFury => "Restore Fury".into(),
            Signal::LoseHp => "Lose HP".into(),
        }
    }
    fn unit(atom: &SignalAtom) -> String {
        match &atom.unit {
            SignalUnit::Ninja { ability } => match ability {
                NinjaAbility::Talent => "Talent".into(),
                NinjaAbility::TalentAwakening { stage, .. } => format!("Awakening {}", stage.0),
                NinjaAbility::NormalAttack { .. } => "Normal attack".into(),
                NinjaAbility::Skill { skill_id } => format!("Skill · {}", label(skill_id)),
            },
            SignalUnit::EquipmentSet {
                pieces,
                bonus_threshold,
                bonus_stage,
            } => format!(
                "{pieces}-piece set · {bonus_threshold}-piece bonus @{}",
                bonus_stage.0
            ),
            SignalUnit::AccessoryPair {
                family,
                bonus_stage,
                ..
            } => format!("{} pair @{}", label(&enum_code(family)), bonus_stage.0),
            SignalUnit::AccessoryFullSet { bonus_stage } => {
                format!("8-piece bonus @{}", bonus_stage.0)
            }
        }
    }
    fn availability_note(a: &Availability) -> Option<String> {
        if a.level == AvailabilityLevel::Static || a.level == AvailabilityLevel::Formation {
            return None;
        }
        let mut parts = vec![];
        if a.trigger != "ALWAYS" {
            parts.push(label(&a.trigger));
        }
        if let Some(blocker) = &a.blocker {
            parts.push(label(blocker));
        }
        if let Some(c) = a.chance {
            parts.push(format!("{c}% chance"));
        }
        match a.lifetime {
            Lifetime::Timed { duration_rounds } => parts.push(format!("{duration_rounds} rounds")),
            Lifetime::Unspecified => parts.push("duration not recorded".into()),
            _ => {}
        }
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
    fn population(key: &PopulationKey) -> String {
        let kind = match key.kind {
            EntityKind::Ninja => "Ninjas",
            EntityKind::Equipment => "Equipment",
            EntityKind::Accessory => "Accessories",
        };
        let unit = match key.unit {
            UnitClass::NinjaTalent => "talent & awakenings".to_string(),
            UnitClass::NinjaAbility => "skills & normal attack".to_string(),
            UnitClass::EquipmentSet { pieces } => format!("{pieces}-piece bonuses"),
            UnitClass::AccessoryPair => "pair bonuses".to_string(),
            UnitClass::AccessoryFullSet => "8-piece bonuses".to_string(),
        };
        let scope = match key.scope.class {
            ScopeClass::SelfOnly => "self",
            ScopeClass::Team => "all allies",
            ScopeClass::TeamExceptSelf => "allies except self",
            ScopeClass::TeamQualified => "qualified allies",
            ScopeClass::AllySelected => "selected ally",
            ScopeClass::EnemyTeam => "all enemies",
            ScopeClass::EnemyQualified => "qualified enemies",
            ScopeClass::EnemySelected => "selected enemy",
        };
        let qualification = match key.scope.qualification {
            Some(Qualification::Category) => " (by role/nature/gender)",
            Some(Qualification::Identity) => " (specific characters)",
            Some(Qualification::Extension) => " (other restriction)",
            None => "",
        };
        format!(
            "{kind} · {unit} · {} to {scope}{qualification} · {}",
            key.axis.label(),
            label(&enum_code(&key.availability)).to_lowercase()
        )
    }
    fn normalization(n: &Normalization) -> NormalizationView {
        let mut view = NormalizationView {
            outcome: String::new(),
            n: n.n,
            universe: n.universe,
            median: n.population_median,
            raw_percentile: n.raw_percentile,
            shrunk_percentile: None,
            ratio_to_median: None,
            band_by_percentile: None,
            band_by_ratio: None,
            outlier: false,
            template: n.template,
        };
        match &n.outcome {
            NormalizationOutcome::Scored {
                shrunk_percentile,
                ratio_to_median,
                band_by_percentile,
                band_by_ratio,
                robust_outlier,
                ..
            } => {
                view.outcome = "SCORED".into();
                view.shrunk_percentile = Some(*shrunk_percentile);
                view.ratio_to_median = Some(*ratio_to_median);
                view.band_by_percentile = Some(*band_by_percentile);
                view.band_by_ratio = Some(*band_by_ratio);
                view.outlier = *robust_outlier;
            }
            NormalizationOutcome::AtOrBelowTemplate { .. } => {
                view.outcome = "AT_OR_BELOW_TEMPLATE".into()
            }
            NormalizationOutcome::RareCapability => view.outcome = "RARE_CAPABILITY".into(),
        }
        view
    }
    fn contribution(&self, c: &ScoredContribution) -> ContributionView {
        let atoms = c.atoms();
        let first = &atoms[0];
        ContributionView {
            axis: c.key.axis,
            axis_label: c.key.axis.label().into(),
            signal: self.signal(&first.signal),
            value: c.value,
            band: c.band,
            recipients: target(&first.recipients.selector),
            scope: first.recipients.scope.class,
            availability: c.key.availability,
            availability_note: Self::availability_note(&first.availability),
            unit: Self::unit(first),
            population: Self::population(&c.key),
            normalization: Self::normalization(&c.normalization),
            parts: atoms
                .iter()
                .map(|a| AtomPart {
                    value: a.magnitude,
                    unit: Self::unit(a),
                    source: a.provenance.source_text.clone(),
                })
                .collect(),
            alternatives: c.variants.len() - 1,
        }
    }
    pub(crate) fn atom(&self, a: &SignalAtom) -> AtomView {
        AtomView {
            cc: match &a.signal {
                Signal::Status {
                    status_id,
                    control_function,
                    removal_policy,
                    cc_attempt: Some(attempt),
                    cc_choice_group,
                    duration_rounds,
                    ..
                } => {
                    let legacy = attempt
                        .evidence
                        .iter()
                        .any(|e| e.knowledge == domain::CcKnowledge::LegacyUnknown);
                    Some(CcCapabilityView {
                        entity_id: a.entity_id.clone(),
                        unit: a.unit.clone(),
                        trigger: a.availability.trigger.clone(),
                        conditions: a.availability.conditions.clone(),
                        status_id: status_id.clone(),
                        control_function: *control_function,
                        removal_policy: *removal_policy,
                        attempt: attempt.as_ref().clone(),
                        choice_group: cc_choice_group.clone(),
                        target: a.recipients.selector.clone(),
                        stage: a.stage.clone(),
                        effect_id: a.provenance.effect_id.clone(),
                        action_index: a.provenance.action_index,
                        proc: a.availability.chance.filter(|_| !legacy),
                        proc_scope: a.availability.chance_scope.filter(|_| !legacy),
                        legacy_chance: a.availability.chance.filter(|_| legacy),
                        duration_rounds: *duration_rounds,
                    })
                }
                _ => None,
            },
            axis: a.axis,
            axis_label: a.axis.label().into(),
            signal: self.signal(&a.signal),
            value: a.value,
            recipients: target(&a.recipients.selector),
            availability: a.availability.level,
            availability_note: Self::availability_note(&a.availability),
            unit: Self::unit(a),
            source: a.provenance.source_text.clone(),
            reason: a.unscored_reason.clone(),
        }
    }
    fn profile(&self, p: &ProfileResult) -> ProfileView {
        let axis_labels = |axes: &[Axis]| axes.iter().map(|a| a.label().to_string()).collect();
        ProfileView {
            profile: p.profile,
            band: p.band,
            peak_band: p.peak_band,
            peak_axis: p.peak_axis.map(|a| a.label().to_string()),
            breadth_lift: p.breadth_lift,
            shape: p.shape.as_ref().map(|s| ShapeView {
                kind: s.kind,
                axes: axis_labels(&s.axes),
            }),
            axes: p
                .axes
                .iter()
                .map(|a| AxisView {
                    axis: a.axis,
                    label: a.label.clone(),
                    band: a.band,
                    contributions: a
                        .contributions
                        .iter()
                        .map(|c| self.contribution(c))
                        .collect(),
                })
                .collect(),
            rare_capabilities: p
                .rare_capabilities
                .iter()
                .map(|c| self.contribution(c))
                .collect(),
            counters: p
                .counters
                .iter()
                .map(|c| CounterView {
                    contribution: self.contribution(&c.contribution),
                    coverage: c.coverage.as_ref().map(|cov| CoverageView {
                        against: cov.against.label().into(),
                        rule: cov.rule.clone(),
                        entries: cov
                            .entries
                            .iter()
                            .map(|e| CoverageEntryView {
                                population: Self::population(&e.population),
                                n: e.n,
                                neutralized: e.neutralized,
                                fraction: e.fraction,
                                max_source: e.max_source,
                            })
                            .collect(),
                    }),
                })
                .collect(),
            categorical_counters: p
                .categorical_counters
                .iter()
                .map(|a| self.atom(a))
                .collect(),
            capabilities: p.capabilities.iter().map(|a| self.atom(a)).collect(),
            penalties: p.penalties.iter().map(|a| self.atom(a)).collect(),
            unscored: p.unscored.iter().map(|a| self.atom(a)).collect(),
            channels: p
                .channels
                .iter()
                .map(|c| ChannelView {
                    channel: c.channel,
                    band: c.band,
                    axes: axis_labels(&c.axes),
                    unverified: axis_labels(&c.unverified_axes),
                })
                .collect(),
        }
    }
    fn carrier(&self, c: &CarrierSummary) -> CarrierView {
        let natures = |n: &[Nature]| n.iter().map(|n| label(&enum_code(n))).collect();
        CarrierView {
            context: c.context.clone(),
            totals: c
                .totals
                .iter()
                .map(|t| CarrierTotalView {
                    stat: stat_label(&t.stat_id, self.stats),
                    axis_label: t.axis.label().into(),
                    family: t.family,
                    guaranteed: t.guaranteed,
                    best: t.best,
                    best_natures: natures(&t.best_natures),
                    parts: t
                        .parts
                        .iter()
                        .map(|p| CarrierPartView {
                            value: p.value,
                            recipients: target(&p.atom.recipients.selector),
                            scope: p.scope.class,
                            availability: p.availability,
                            reach: match &p.reach {
                                CarrierReach::No => "NO",
                                CarrierReach::Always => "ALWAYS",
                                CarrierReach::Natures { .. } => "NATURES",
                                CarrierReach::DependsOnWearer => "DEPENDS_ON_WEARER",
                            }
                            .into(),
                            natures: match &p.reach {
                                CarrierReach::Natures { natures: n } => natures(n),
                                _ => vec![],
                            },
                            band: p.contribution.as_ref().map(|c| c.band),
                            unit: Self::unit(&p.atom),
                            source: p.atom.provenance.source_text.clone(),
                        })
                        .collect(),
                })
                .collect(),
            not_added: c
                .not_added
                .iter()
                .map(|n| NotAddedView {
                    reason: n.reason,
                    atom: self.atom(&n.atom),
                })
                .collect(),
        }
    }
}
