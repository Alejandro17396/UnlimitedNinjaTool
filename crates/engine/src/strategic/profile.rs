//! Aggregation: atoms -> contributions -> axes -> profiles, against catalogue populations.
//!
//! * A **contribution** is one entity's value in one population. Atoms with the same exact signal,
//!   recipients and unit instance add up (a talent aura plus an awakening aura to the same
//!   allies); different recipients, twins (Physical / Strategy Defense), units (two pairs, two
//!   skills) or non-static effects are alternatives and the strongest one is the value (exclusive
//!   branches are therefore a maximum, never a sum).
//! * An **axis** takes its best scored contribution; rare capabilities and counters are kept apart.
//! * A **profile** is dominated by its peak axis; breadth lifts it at most one band.
use super::carrier::CarrierSummary;
use super::classify::*;
use super::extract::*;
use super::model::*;
use super::normalize::*;
use crate::*;
use serde::Deserialize;

/// The population a contribution is compared within.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct PopulationKey {
    pub kind: EntityKind,
    pub unit: UnitClass,
    pub axis: Axis,
    /// Canonical stat family (twins share it) or the signal identity.
    pub family: String,
    /// The recorded operation; absent for magnitudes that claim none (stats carried by a status,
    /// fury, ...).
    pub operation: Option<Operation>,
    pub scope: PopulationScope,
    pub availability: AvailabilityLevel,
}
impl PopulationKey {
    pub fn of(atom: &SignalAtom) -> Self {
        let (family, operation) = match &atom.signal {
            Signal::Stat {
                stat_id, operation, ..
            } => (stat_family(&stat_id.0), Some(*operation)),
            Signal::StatusStat { stat_id, .. } => (stat_family(&stat_id.0), None),
            other => (other.identity(), None),
        };
        Self {
            kind: atom.entity_kind,
            unit: atom.unit.class(),
            axis: atom.axis,
            family,
            operation,
            scope: atom.recipients.scope.population(),
            availability: atom.availability.level,
        }
    }
    /// e.g. `NINJA · NINJA_TALENT · AIR · stat:avoid_injury (ADD_PERCENT_POINTS) · TEAM · STATIC`.
    pub fn label(&self) -> String {
        format!(
            "{} · {} · {} · {}{} · {}{} · {}",
            enum_text(&self.kind),
            enum_text(&self.unit),
            enum_text(&self.axis),
            self.family,
            self.operation
                .map(|o| format!(" ({})", enum_text(&o)))
                .unwrap_or_default(),
            enum_text(&self.scope.class),
            self.scope
                .qualification
                .map(|q| format!("[{}]", enum_text(&q)))
                .unwrap_or_default(),
            enum_text(&self.availability)
        )
    }
}
/// The serialized name of an enum (`EQUIPMENT_SET_6` for a unit with fields).
fn enum_text<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value).unwrap_or_default() {
        serde_json::Value::String(s) => s,
        serde_json::Value::Object(o) => o
            .values()
            .map(|v| {
                v.as_str()
                    .map(String::from)
                    .unwrap_or_else(|| v.to_string())
            })
            .collect::<Vec<_>>()
            .join("_"),
        other => other.to_string(),
    }
}

/// One way an entity reaches a population: atoms that add up (same signal, recipients and unit).
#[derive(Debug, Clone, Serialize)]
pub struct ContributionVariant {
    pub value: f64,
    pub atoms: Vec<SignalAtom>,
}
fn signature(atom: &SignalAtom) -> String {
    // Static contributions to the same recipients add up; conditional or event effects never add
    // to each other (an event is never turned into a guaranteed sum).
    let effect = match atom.availability.level {
        AvailabilityLevel::Static | AvailabilityLevel::Formation => String::new(),
        _ => atom.provenance.effect_id.0.clone(),
    };
    format!(
        "{}|{}|{}|{}",
        atom.unit.instance(),
        atom.signal.identity(),
        serde_json::to_string(&atom.recipients.selector).unwrap_or_default(),
        effect
    )
}
/// The contributions of a set of atoms: per population, its variants strongest first.
pub fn contributions<'a>(
    atoms: impl Iterator<Item = &'a SignalAtom>,
) -> BTreeMap<PopulationKey, Vec<ContributionVariant>> {
    let mut grouped: BTreeMap<PopulationKey, BTreeMap<String, ContributionVariant>> =
        BTreeMap::new();
    for atom in atoms.filter(|a| a.scorable()) {
        let variant = grouped
            .entry(PopulationKey::of(atom))
            .or_default()
            .entry(signature(atom))
            .or_insert_with(|| ContributionVariant {
                value: 0.0,
                atoms: vec![],
            });
        variant.value += atom.magnitude.unwrap_or_default();
        variant.atoms.push(atom.clone());
    }
    grouped
        .into_iter()
        .map(|(key, variants)| {
            let mut variants: Vec<_> = variants.into_values().collect();
            // Stable: equal values keep the signature order.
            variants.sort_by(|a, b| b.value.total_cmp(&a.value));
            (key, variants)
        })
        .collect()
}

/// Which stage every entity of the index is evaluated at. Discovery uses `Max`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiscoveryStage {
    /// The highest awakening of a Ninja, the highest recorded stage of a set.
    #[default]
    Max,
    Base,
}

/// Default band two profiles must reach for the derived hybrid label (not a query filter).
pub const DEFAULT_HYBRID_MIN_BAND: Band = Band::High;

/// Every tunable of the engine, in one place.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StrategicConfig {
    pub normalization: NormalizationConfig,
    /// Breadth lifts a profile one band when at least this many core axes reach `breadth_min_band`.
    pub breadth_min_axes: usize,
    pub breadth_min_band: Band,
    /// Specialist: peak at least this band and the second axis at most `specialist_max_second`.
    pub specialist_min_band: Band,
    pub specialist_max_second: Band,
    /// Generalist: at least this many axes at `breadth_min_band` or more (Dual: exactly two).
    pub generalist_min_axes: usize,
    /// The hybrid LABEL: two or more profiles at this band or more ([`DEFAULT_HYBRID_MIN_BAND`] =
    /// HIGH). Unrelated to the query filter `ProfileQuery::min_band` (MODERATE by default).
    pub hybrid_min_band: Band,
}
impl Default for StrategicConfig {
    fn default() -> Self {
        Self {
            normalization: NormalizationConfig::default(),
            breadth_min_axes: 4,
            breadth_min_band: Band::High,
            specialist_min_band: Band::VeryHigh,
            specialist_max_second: Band::Moderate,
            generalist_min_axes: 3,
            hybrid_min_band: DEFAULT_HYBRID_MIN_BAND,
        }
    }
}

/// Which availability levels a profile reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Tier {
    /// Static contributions with unqualified recipients only.
    Guaranteed,
    /// Static contributions, including formation-qualified recipients (labelled `FORMATION`).
    #[default]
    Base,
    /// Base plus conditional and event contributions at their nominal magnitude.
    Potential,
}
impl Tier {
    pub fn admits(self, level: AvailabilityLevel) -> bool {
        use AvailabilityLevel::*;
        match self {
            Self::Guaranteed => level == Static,
            Self::Base => matches!(level, Static | Formation),
            Self::Potential => matches!(level, Static | Formation | Conditional | Event),
        }
    }
}
/// What a profile looks at: availability tier, an optional lens and optional units.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProfileRequest {
    #[serde(default)]
    pub tier: Tier,
    #[serde(default)]
    pub lens: Option<Lens>,
    /// Empty = every unit (a set's profile is the one of its best unit).
    #[serde(default)]
    pub units: Vec<UnitClass>,
}
impl ProfileRequest {
    pub fn admits(&self, atom: &SignalAtom) -> bool {
        self.tier.admits(atom.availability.level)
            && self
                .lens
                .is_none_or(|lens| atom.recipients.lenses.contains(&lens))
            && (self.units.is_empty() || self.units.contains(&atom.unit.class()))
    }
}

/// One entity's population: its members and statistics.
#[derive(Debug, Clone, Serialize)]
pub struct Population {
    pub key: PopulationKey,
    pub label: String,
    pub members: Vec<(ContentId, f64)>,
    pub stats: PopulationStats,
}

/// An entity left out of the index because its stage could not be resolved.
#[derive(Debug, Clone, Serialize)]
pub struct SkippedEntity {
    pub kind: EntityKind,
    pub id: ContentId,
    pub reason: String,
}

/// The catalogue the index is built from.
pub struct StrategicCatalogue<'a> {
    pub ninjas: Vec<&'a NinjaDefinition>,
    pub equipment: Vec<&'a EquipmentSetDefinition>,
    pub accessories: Vec<&'a AccessorySetDefinition>,
    pub stats: &'a StatCatalogue,
}
impl<'a> StrategicCatalogue<'a> {
    pub fn from_contents(contents: &'a [Content], stats: &'a StatCatalogue) -> Self {
        let mut catalogue = Self {
            ninjas: vec![],
            equipment: vec![],
            accessories: vec![],
            stats,
        };
        for content in contents {
            match content {
                Content::NinjaDefinition(d) => catalogue.ninjas.push(d),
                Content::EquipmentSetDefinition(d) => catalogue.equipment.push(d),
                Content::AccessorySetDefinition(d) => catalogue.accessories.push(d),
            }
        }
        catalogue
    }
}

fn policy_stage(stages: &[Stage], policy: DiscoveryStage) -> Result<Stage> {
    match policy {
        DiscoveryStage::Max => stages.last(),
        DiscoveryStage::Base => stages.first(),
    }
    .cloned()
    .ok_or_else(|| invalid("No stage"))
}

/// Signals of the whole catalogue at one stage policy, with their populations. Rebuilt whenever
/// the catalogue changes: nothing in it is a stored membership.
#[derive(Debug, Clone)]
pub struct StrategicIndex {
    config: StrategicConfig,
    policy: DiscoveryStage,
    entities: Vec<EntitySignals>,
    universe: BTreeMap<(EntityKind, UnitClass), usize>,
    populations: BTreeMap<PopulationKey, Population>,
    skipped: Vec<SkippedEntity>,
}

/// One entity's value in one population, and why it gets its band.
#[derive(Debug, Clone, Serialize)]
pub struct ScoredContribution {
    pub key: PopulationKey,
    pub population: String,
    pub value: f64,
    /// Strongest first; `variants[0]` is the value. Others are disjoint recipients or units.
    pub variants: Vec<ContributionVariant>,
    pub normalization: Normalization,
    pub band: Band,
}
impl ScoredContribution {
    pub fn atoms(&self) -> &[SignalAtom] {
        &self.variants[0].atoms
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct AxisResult {
    pub axis: Axis,
    pub label: String,
    pub band: Band,
    /// Shrunk percentile of the best contribution (tie-break between equal bands).
    pub strength: f64,
    /// Best first.
    pub contributions: Vec<ScoredContribution>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ShapeKind {
    Specialist,
    Dual,
    Generalist,
    Peak,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Shape {
    pub kind: ShapeKind,
    pub axes: Vec<Axis>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ChannelSummary {
    pub channel: DamageChannel,
    /// Best band among the axes that act on this channel (`None` = nothing known to act on it).
    pub band: Band,
    pub axes: Vec<Axis>,
    /// Axes present whose effect on this channel is an open question: never counted.
    pub unverified_axes: Vec<Axis>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CoverageEntry {
    pub population: PopulationKey,
    pub label: String,
    pub n: usize,
    /// Sources whose value the counter fully neutralizes (single source, no stacking).
    pub neutralized: usize,
    pub fraction: f64,
    pub max_source: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct CounterCoverage {
    pub against: Axis,
    pub rule: String,
    pub entries: Vec<CoverageEntry>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CounterResult {
    pub contribution: ScoredContribution,
    /// Only where the counter's arithmetic is confirmed (points against points).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage: Option<CounterCoverage>,
}
/// Counters whose neutralization is confirmed point-for-point, so coverage can be stated.
pub const COVERAGE_RULES: &[(Axis, Axis, &str)] = &[
    (
        Axis::ResistIgnoreDef,
        Axis::IgnoreDef,
        "Resist Ignore Defense nets Ignore Defense point for point; excess is lost (Excel H6)",
    ),
    (
        Axis::ShieldBypass,
        Axis::Shield,
        "Defense Shield resistance subtracts points from the shield coefficient \
         (mechanic:defense_shield_resistance)",
    ),
];

#[derive(Debug, Clone, Serialize)]
pub struct ProfileResult {
    pub profile: StrategicProfile,
    pub band: Band,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_axis: Option<Axis>,
    pub peak_band: Band,
    /// True when breadth lifted the profile one band over its peak.
    pub breadth_lift: bool,
    /// Core axes at `breadth_min_band` or more.
    pub strong_axes: Vec<Axis>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<Shape>,
    /// Ranked: band, then strength.
    pub axes: Vec<AxisResult>,
    pub rare_capabilities: Vec<ScoredContribution>,
    pub counters: Vec<CounterResult>,
    /// Counters without a magnitude (categorical immunities).
    pub categorical_counters: Vec<SignalAtom>,
    /// Listed, never scored in v1 (CC application, hits, protection grants...).
    pub capabilities: Vec<SignalAtom>,
    /// Costs to this profile's axes.
    pub penalties: Vec<SignalAtom>,
    /// Numeric core atoms that cannot be scored (unsupported stacking, no calculation support).
    pub unscored: Vec<SignalAtom>,
    /// Tanking and Damage only.
    pub channels: Vec<ChannelSummary>,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hybrid {
    pub profiles: Vec<StrategicProfile>,
    pub label: String,
}
/// Everything needed to answer "Why?" for one entity.
#[derive(Debug, Clone, Serialize)]
pub struct EntityProfile {
    pub entity: EntityRef,
    pub stage: Stage,
    pub request: ProfileRequest,
    /// In `StrategicProfile::ALL` order.
    pub profiles: Vec<ProfileResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hybrid: Option<Hybrid>,
    /// Tempo contributions, normalized for detail; no profile score in v1.
    pub secondary: Vec<ScoredContribution>,
    /// Tempo atoms that are not scored (immunities, penalties, no magnitude).
    pub secondary_atoms: Vec<SignalAtom>,
    /// Attribute and utility atoms (out of every profile).
    pub utilities: Vec<SignalAtom>,
    pub unclassified: Vec<SignalAtom>,
    pub not_evaluated: Vec<NotEvaluated>,
    /// What the unit itself receives from its own simultaneous signals, totalled per stat (the
    /// Carrier lens as effective values; independent of the request's lens).
    pub carrier: CarrierSummary,
    /// Atoms outside the request's tier, lens or units.
    pub outside_request: usize,
}
impl EntityProfile {
    pub fn profile(&self, profile: StrategicProfile) -> &ProfileResult {
        self.profiles
            .iter()
            .find(|p| p.profile == profile)
            .expect("every profile is evaluated")
    }
    pub fn band(&self, profile: StrategicProfile) -> Band {
        self.profile(profile).band
    }
}

impl StrategicIndex {
    /// Extracts every entity at `policy` and builds the populations.
    pub fn build(
        catalogue: &StrategicCatalogue<'_>,
        policy: DiscoveryStage,
        config: StrategicConfig,
    ) -> Self {
        let mut entities = vec![];
        let mut skipped = vec![];
        let mut add = |kind, id: &ContentId, signals: Result<EntitySignals>| match signals {
            Ok(s) => entities.push(s),
            Err(e) => skipped.push(SkippedEntity {
                kind,
                id: id.clone(),
                reason: e.0,
            }),
        };
        for d in &catalogue.ninjas {
            let signals = ninja_stages(d)
                .and_then(|s| policy_stage(&s, policy))
                .and_then(|stage| ninja_signals(d, &stage, catalogue.stats));
            add(EntityKind::Ninja, &d.id, signals);
        }
        for d in &catalogue.equipment {
            let signals = equipment_stages(d)
                .and_then(|s| policy_stage(&s, policy))
                .and_then(|stage| equipment_signals(d, &stage, catalogue.stats));
            add(EntityKind::Equipment, &d.id, signals);
        }
        for d in &catalogue.accessories {
            let signals = accessory_stages(d)
                .and_then(|s| policy_stage(&s, policy))
                .and_then(|stage| accessory_signals(d, &stage, catalogue.stats));
            add(EntityKind::Accessory, &d.id, signals);
        }
        Self::from_signals(entities, skipped, policy, config)
    }
    /// The index over signals extracted elsewhere (synthetic catalogues in tests).
    pub fn from_signals(
        entities: Vec<EntitySignals>,
        skipped: Vec<SkippedEntity>,
        policy: DiscoveryStage,
        config: StrategicConfig,
    ) -> Self {
        let mut universe: BTreeMap<(EntityKind, UnitClass), usize> = BTreeMap::new();
        let mut members: BTreeMap<PopulationKey, Vec<(ContentId, f64)>> = BTreeMap::new();
        for entity in &entities {
            // Declarative CC coverage must not enlarge the reference population of existing
            // numeric skill metrics. CC applications are capabilities, never scored members.
            let units: BTreeSet<UnitClass> = entity
                .atoms
                .iter()
                .filter(|a| a.axis != Axis::CcApplication)
                .map(|a| a.unit.class())
                .collect();
            for unit in units {
                *universe.entry((entity.entity.kind, unit)).or_default() += 1;
            }
            for (key, variants) in contributions(entity.atoms.iter()) {
                members
                    .entry(key)
                    .or_default()
                    .push((entity.entity.id.clone(), variants[0].value));
            }
        }
        let populations = members
            .into_iter()
            .map(|(key, members)| {
                let stats = PopulationStats::new(
                    members.iter().map(|(_, v)| *v).collect(),
                    universe.get(&(key.kind, key.unit)).copied().unwrap_or(0),
                    &config.normalization,
                );
                let population = Population {
                    label: key.label(),
                    key: key.clone(),
                    members,
                    stats,
                };
                (key, population)
            })
            .collect();
        Self {
            config,
            policy,
            entities,
            universe,
            populations,
            skipped,
        }
    }
    pub fn config(&self) -> &StrategicConfig {
        &self.config
    }
    pub fn policy(&self) -> DiscoveryStage {
        self.policy
    }
    pub fn entities(&self) -> &[EntitySignals] {
        &self.entities
    }
    pub fn signals(&self, id: &ContentId) -> Option<&EntitySignals> {
        self.entities.iter().find(|e| &e.entity.id == id)
    }
    pub fn skipped(&self) -> &[SkippedEntity] {
        &self.skipped
    }
    pub fn populations(&self) -> impl Iterator<Item = &Population> {
        self.populations.values()
    }
    pub fn population(&self, key: &PopulationKey) -> Option<&Population> {
        self.populations.get(key)
    }
    /// The profile of an indexed entity at the index's stage.
    pub fn profile(&self, id: &ContentId, request: &ProfileRequest) -> Result<EntityProfile> {
        let signals = self
            .signals(id)
            .ok_or_else(|| invalid(format!("{id} is not in the strategic index")))?;
        Ok(self.evaluate(signals, request))
    }
    /// Every indexed entity's profile.
    pub fn profiles(&self, request: &ProfileRequest) -> Vec<EntityProfile> {
        self.entities
            .iter()
            .map(|s| self.evaluate(s, request))
            .collect()
    }

    pub(super) fn score(
        &self,
        key: PopulationKey,
        variants: Vec<ContributionVariant>,
    ) -> ScoredContribution {
        let value = variants[0].value;
        let empty;
        let stats = match self.populations.get(&key) {
            Some(p) => &p.stats,
            None => {
                // Off-index stage: a signal nobody has at the index stage is a rare capability.
                empty = PopulationStats::new(
                    vec![],
                    self.universe
                        .get(&(key.kind, key.unit))
                        .copied()
                        .unwrap_or(0),
                    &self.config.normalization,
                );
                &empty
            }
        };
        let normalization = normalize(value, stats, &self.config.normalization);
        ScoredContribution {
            population: key.label(),
            band: normalization.band,
            key,
            value,
            variants,
            normalization,
        }
    }

    /// The profile of any signals (another stage of an entity, for instance) against the index's
    /// populations.
    pub fn evaluate(&self, signals: &EntitySignals, request: &ProfileRequest) -> EntityProfile {
        let admitted: Vec<&SignalAtom> =
            signals.atoms.iter().filter(|a| request.admits(a)).collect();
        let scored: Vec<ScoredContribution> = contributions(admitted.iter().copied())
            .into_iter()
            .map(|(key, variants)| self.score(key, variants))
            .collect();
        let profiles: Vec<ProfileResult> = StrategicProfile::ALL
            .iter()
            .map(|p| self.profile_result(*p, &scored, &admitted))
            .collect();
        let strong: Vec<StrategicProfile> = profiles
            .iter()
            .filter(|p| p.band >= self.config.hybrid_min_band)
            .map(|p| p.profile)
            .collect();
        let hybrid = (strong.len() >= 2).then(|| Hybrid {
            label: format!(
                "{} hybrid",
                strong
                    .iter()
                    .map(|p| p.label())
                    .collect::<Vec<_>>()
                    .join(" / ")
            ),
            profiles: strong,
        });
        let of_family = |f: &dyn Fn(SignalFamily) -> bool| -> Vec<SignalAtom> {
            admitted
                .iter()
                .filter(|a| f(a.family))
                .map(|a| (*a).clone())
                .collect()
        };
        EntityProfile {
            entity: signals.entity.clone(),
            stage: signals.stage.clone(),
            request: request.clone(),
            profiles,
            hybrid,
            secondary: scored
                .iter()
                .filter(|c| c.key.axis.family() == SignalFamily::Tempo)
                .cloned()
                .collect(),
            secondary_atoms: admitted
                .iter()
                .filter(|a| a.family == SignalFamily::Tempo && !a.scorable())
                .map(|a| (*a).clone())
                .collect(),
            utilities: of_family(&|f| matches!(f, SignalFamily::Attribute | SignalFamily::Utility)),
            unclassified: of_family(&|f| f == SignalFamily::Unclassified),
            not_evaluated: signals.not_evaluated.clone(),
            carrier: self.carrier_summary(signals, request),
            outside_request: signals.atoms.len() - admitted.len(),
        }
    }

    fn profile_result(
        &self,
        profile: StrategicProfile,
        scored: &[ScoredContribution],
        admitted: &[&SignalAtom],
    ) -> ProfileResult {
        let config = &self.config;
        let ours = |axis: Axis| axis.family().profile() == Some(profile);
        let mut rare = vec![];
        let mut by_axis: BTreeMap<Axis, Vec<ScoredContribution>> = BTreeMap::new();
        let mut counters = vec![];
        for c in scored.iter().filter(|c| ours(c.key.axis)) {
            match c.key.axis.role() {
                AxisRole::Core if c.normalization.is_rare() => rare.push(c.clone()),
                AxisRole::Core => by_axis.entry(c.key.axis).or_default().push(c.clone()),
                AxisRole::Counter => counters.push(CounterResult {
                    coverage: self.coverage(c),
                    contribution: c.clone(),
                }),
                _ => {}
            }
        }
        let mut axes: Vec<AxisResult> = by_axis
            .into_iter()
            .map(|(axis, mut contributions)| {
                contributions.sort_by(|a, b| {
                    b.band.cmp(&a.band).then(
                        b.normalization
                            .strength()
                            .total_cmp(&a.normalization.strength()),
                    )
                });
                AxisResult {
                    axis,
                    label: axis.label().into(),
                    band: contributions[0].band,
                    strength: contributions[0].normalization.strength(),
                    contributions,
                }
            })
            .collect();
        axes.sort_by(|a, b| {
            b.band
                .cmp(&a.band)
                .then(b.strength.total_cmp(&a.strength))
                .then(a.axis.cmp(&b.axis))
        });
        let peak_band = axes.first().map_or(Band::None, |a| a.band);
        let peak_axis = axes.first().filter(|a| a.band > Band::None).map(|a| a.axis);
        let strong_axes: Vec<Axis> = axes
            .iter()
            .filter(|a| a.band >= config.breadth_min_band)
            .map(|a| a.axis)
            .collect();
        let breadth_lift = peak_band > Band::None
            && peak_band < Band::Exceptional
            && strong_axes.len() >= config.breadth_min_axes;
        let band = if breadth_lift {
            peak_band.lifted()
        } else {
            peak_band
        };
        let shape = peak_axis.map(|peak| {
            let second = axes.get(1).map_or(Band::None, |a| a.band);
            if peak_band >= config.specialist_min_band && second <= config.specialist_max_second {
                Shape {
                    kind: ShapeKind::Specialist,
                    axes: vec![peak],
                }
            } else if strong_axes.len() >= config.generalist_min_axes {
                Shape {
                    kind: ShapeKind::Generalist,
                    axes: strong_axes.clone(),
                }
            } else if strong_axes.len() == 2 {
                Shape {
                    kind: ShapeKind::Dual,
                    axes: strong_axes.clone(),
                }
            } else {
                Shape {
                    kind: ShapeKind::Peak,
                    axes: vec![peak],
                }
            }
        });
        let atoms_where = |f: &dyn Fn(&SignalAtom) -> bool| -> Vec<SignalAtom> {
            admitted
                .iter()
                .filter(|a| ours(a.axis) && f(a))
                .map(|a| (*a).clone())
                .collect()
        };
        let channels = if matches!(
            profile,
            StrategicProfile::Tanking | StrategicProfile::Damage
        ) {
            DamageChannel::ALL
                .iter()
                .map(|channel| {
                    let on = |axis: Axis| axis.channels().map(|c| c.on(*channel));
                    let acting: Vec<&AxisResult> = axes
                        .iter()
                        .filter(|a| {
                            a.band > Band::None && on(a.axis) == Some(ChannelEvidence::Applies)
                        })
                        .collect();
                    let mut unverified: Vec<Axis> = axes
                        .iter()
                        .filter(|a| a.band > Band::None)
                        .map(|a| a.axis)
                        .chain(rare.iter().map(|c| c.key.axis))
                        .filter(|axis| on(*axis) == Some(ChannelEvidence::Unknown))
                        .collect();
                    unverified.sort();
                    unverified.dedup();
                    ChannelSummary {
                        channel: *channel,
                        band: acting.iter().map(|a| a.band).max().unwrap_or(Band::None),
                        axes: acting.iter().map(|a| a.axis).collect(),
                        unverified_axes: unverified,
                    }
                })
                .collect()
        } else {
            vec![]
        };
        ProfileResult {
            profile,
            band,
            peak_axis,
            peak_band,
            breadth_lift,
            strong_axes,
            shape,
            axes,
            rare_capabilities: rare,
            counters,
            categorical_counters: atoms_where(&|a| {
                a.role == AxisRole::Counter && a.direction == Direction::Benefit && !a.scorable()
            }),
            capabilities: atoms_where(&|a| {
                a.role == AxisRole::Capability && a.direction == Direction::Benefit
            }),
            penalties: atoms_where(&|a| a.direction == Direction::Penalty),
            unscored: atoms_where(&|a| {
                a.role == AxisRole::Core && a.direction == Direction::Benefit && !a.scorable()
            }),
            channels,
        }
    }

    fn coverage(&self, counter: &ScoredContribution) -> Option<CounterCoverage> {
        self.counter_coverage(counter.key.axis, counter.value)
    }

    /// Confirmed point-for-point coverage against the existing catalogue populations. This is
    /// evidence, not a band or a battle guarantee; it also serves the parallel impact projection.
    pub fn counter_coverage(&self, axis: Axis, value: f64) -> Option<CounterCoverage> {
        let (_, against, rule) = COVERAGE_RULES
            .iter()
            .find(|(counter_axis, _, _)| *counter_axis == axis)?;
        let entries = self
            .populations
            .values()
            .filter(|p| p.key.axis == *against)
            .map(|p| {
                let neutralized = p
                    .stats
                    .values
                    .iter()
                    .filter(|v| **v <= value + 1e-9)
                    .count();
                CoverageEntry {
                    population: p.key.clone(),
                    label: p.label.clone(),
                    n: p.stats.n,
                    neutralized,
                    fraction: neutralized as f64 / p.stats.n.max(1) as f64,
                    max_source: p.stats.values.last().copied().unwrap_or_default(),
                }
            })
            .collect();
        Some(CounterCoverage {
            against: *against,
            rule: rule.to_string(),
            entries,
        })
    }
}
