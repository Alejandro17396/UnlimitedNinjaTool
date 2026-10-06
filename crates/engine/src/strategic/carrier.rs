//! Effective carrier contributions: what the unit itself receives from its own signals that apply
//! at the same time — Hashirama-Madara's Defense +80 to itself and +35 to all allies is +115 to
//! itself. Derived after extraction and normalization: atoms and populations are untouched, and
//! every part keeps its own contribution and band. Only what coexists is added:
//!
//! * static stat atoms (STATIC, or FORMATION when the unit itself is a recipient); conditional and
//!   event signals are never added (listed as not simultaneous);
//! * one coexistence context: a Ninja's talent and awakening groups in force; an Equipment set's
//!   largest cumulative unit (the smaller ones are subsets of it); an Accessory set's pairs and
//!   8-piece bonus (all eight pieces equipped);
//! * the same exact stat, operation and cap policy (the grouping rule of `summarize_entries`);
//! * one Nature at a time: a buff to allies of some Natures reaches the Ninja only when its build
//!   has one of them, so buffs qualified by different Natures are never added together.
//!
//! Totals carry no band: a band would need a population of totals of its own, and mixing them into
//! the SELF / TEAM populations would distort those (docs/42 §7).
use super::classify::*;
use super::model::*;
use super::normalize::Band;
use super::profile::*;
use crate::*;

/// The scored contribution an atom belongs to, in its own population.
#[derive(Debug, Clone, Serialize)]
pub struct ContributionRef {
    pub population: String,
    pub band: Band,
    /// Whether the atom is part of the variant that gives the contribution its value (false for a
    /// weaker alternative, e.g. the Strategy twin of an equal Physical value).
    pub chosen: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct CarrierPart {
    /// Signed, as recorded.
    pub value: f64,
    pub reach: CarrierReach,
    pub scope: ScopeKey,
    pub availability: AvailabilityLevel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contribution: Option<ContributionRef>,
    pub atom: SignalAtom,
}
/// One stat the unit receives from several of its own simultaneous signals.
#[derive(Debug, Clone, Serialize)]
pub struct CarrierTotal {
    pub stat_id: StatId,
    pub operation: Operation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap_policy: Option<CapPolicy>,
    pub axis: Axis,
    pub family: SignalFamily,
    /// Parts received whatever Nature the build assigns.
    pub guaranteed: f64,
    /// The highest total one Nature reaches (= `guaranteed` when no part depends on the Nature).
    pub best: f64,
    /// Natures that reach `best`; empty when no part depends on the Nature.
    pub best_natures: Vec<Nature>,
    pub parts: Vec<CarrierPart>,
}
impl CarrierTotal {
    /// The total for a build with `nature`.
    pub fn with_nature(&self, nature: Nature) -> f64 {
        self.parts
            .iter()
            .filter(|p| match &p.reach {
                CarrierReach::Always => true,
                CarrierReach::Natures { natures } => natures.contains(&nature),
                _ => false,
            })
            .map(|p| p.value)
            .sum()
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NotAddedReason {
    /// Conditional or event: not guaranteed to apply together with the static parts.
    NotSimultaneous,
    /// A qualified gear buff: whether the wearer qualifies is unknown.
    DependsOnWearer,
    /// A multiplier or an unsupported stacking / metadata: never added.
    NotAdditive,
}
#[derive(Debug, Clone, Serialize)]
pub struct NotAdded {
    pub reason: NotAddedReason,
    pub atom: SignalAtom,
}
/// Everything the unit itself receives from its own signals (the Carrier lens, totalled).
#[derive(Debug, Clone, Serialize)]
pub struct CarrierSummary {
    /// `NINJA_TALENT`, `EQUIPMENT_SET_6`, `ACCESSORY_8_PIECES`, or `NONE`.
    pub context: String,
    pub totals: Vec<CarrierTotal>,
    /// Stat signals that reach the unit but are not added (with the reason).
    pub not_added: Vec<NotAdded>,
}

const EPS: f64 = 1e-9;
fn same_atom(a: &SignalAtom, b: &SignalAtom) -> bool {
    a.provenance.effect_id == b.provenance.effect_id
        && a.provenance.action_index == b.provenance.action_index
        && a.provenance.via_status == b.provenance.via_status
        && a.unit == b.unit
}

impl StrategicIndex {
    pub(super) fn carrier_summary(
        &self,
        signals: &EntitySignals,
        request: &ProfileRequest,
    ) -> CarrierSummary {
        let in_units =
            |a: &SignalAtom| request.units.is_empty() || request.units.contains(&a.unit.class());
        // The coexistence context of the entity.
        let largest_set = signals
            .atoms
            .iter()
            .filter(|a| in_units(a))
            .filter_map(|a| match a.unit.class() {
                UnitClass::EquipmentSet { pieces } => Some(pieces),
                _ => None,
            })
            .max();
        let context = match (signals.entity.kind, largest_set) {
            (EntityKind::Ninja, _) => "NINJA_TALENT".to_string(),
            (EntityKind::Equipment, Some(pieces)) => format!("EQUIPMENT_SET_{pieces}"),
            (EntityKind::Equipment, None) => "NONE".to_string(),
            (EntityKind::Accessory, _) => "ACCESSORY_8_PIECES".to_string(),
        };
        // Only Equipment has nested units (2 and 4 pieces are subsets of the largest one).
        let in_context = |a: &SignalAtom| match a.unit.class() {
            UnitClass::EquipmentSet { pieces } => Some(pieces) == largest_set,
            _ => true,
        };
        let static_level = |level: AvailabilityLevel| match request.tier {
            Tier::Guaranteed => level == AvailabilityLevel::Static,
            _ => matches!(
                level,
                AvailabilityLevel::Static | AvailabilityLevel::Formation
            ),
        };
        // The entity's contributions regardless of lens, to give each part its band.
        let unlensed = contributions(
            signals
                .atoms
                .iter()
                .filter(|a| in_units(a) && request.tier.admits(a.availability.level)),
        );
        let mut bands: BTreeMap<PopulationKey, Band> = BTreeMap::new();
        let mut contribution_of = |atom: &SignalAtom| -> Option<ContributionRef> {
            if !atom.scorable() {
                return None;
            }
            let key = PopulationKey::of(atom);
            let variants = unlensed.get(&key)?;
            let index = variants
                .iter()
                .position(|v| v.atoms.iter().any(|a| same_atom(a, atom)))?;
            let band = *bands
                .entry(key.clone())
                .or_insert_with(|| self.score(key.clone(), variants.clone()).band);
            Some(ContributionRef {
                population: key.label(),
                band,
                chosen: index == 0,
            })
        };
        let mut groups: BTreeMap<(StatId, Operation, Option<CapPolicy>), Vec<CarrierPart>> =
            BTreeMap::new();
        let mut not_added = vec![];
        for atom in signals.atoms.iter().filter(|a| in_units(a)) {
            if atom.recipients.carrier == CarrierReach::No || atom.signal.stat().is_none() {
                continue;
            }
            let level = atom.availability.level;
            if matches!(
                level,
                AvailabilityLevel::Conditional | AvailabilityLevel::Event
            ) {
                if request.tier == Tier::Potential {
                    not_added.push(NotAdded {
                        reason: NotAddedReason::NotSimultaneous,
                        atom: atom.clone(),
                    });
                }
                continue;
            }
            if !static_level(level) || !in_context(atom) {
                continue;
            }
            if atom.recipients.carrier == CarrierReach::DependsOnWearer {
                not_added.push(NotAdded {
                    reason: NotAddedReason::DependsOnWearer,
                    atom: atom.clone(),
                });
                continue;
            }
            match &atom.unscored_reason {
                Some(reason) if reason == "ZERO_VALUE" => continue,
                Some(_) => {
                    not_added.push(NotAdded {
                        reason: NotAddedReason::NotAdditive,
                        atom: atom.clone(),
                    });
                    continue;
                }
                None => {}
            }
            let Signal::Stat {
                stat_id,
                operation,
                cap_policy,
                ..
            } = &atom.signal
            else {
                continue;
            };
            groups
                .entry((stat_id.clone(), *operation, *cap_policy))
                .or_default()
                .push(CarrierPart {
                    value: atom.value.unwrap_or_default(),
                    reach: atom.recipients.carrier.clone(),
                    scope: atom.recipients.scope.clone(),
                    availability: level,
                    contribution: contribution_of(atom),
                    atom: atom.clone(),
                });
        }
        let mut totals: Vec<CarrierTotal> = groups
            .into_iter()
            .map(|((stat_id, operation, cap_policy), parts)| {
                let guaranteed: f64 = parts
                    .iter()
                    .filter(|p| p.reach == CarrierReach::Always)
                    .map(|p| p.value)
                    .sum();
                let depends = parts
                    .iter()
                    .any(|p| matches!(p.reach, CarrierReach::Natures { .. }));
                let mut total = CarrierTotal {
                    axis: Axis::Unclassified,
                    family: SignalFamily::Unclassified,
                    stat_id,
                    operation,
                    cap_policy,
                    guaranteed,
                    best: guaranteed,
                    best_natures: vec![],
                    parts,
                };
                if depends {
                    let by_nature: Vec<(Nature, f64)> = Nature::ALL
                        .iter()
                        .map(|n| (*n, total.with_nature(*n)))
                        .collect();
                    total.best = by_nature
                        .iter()
                        .map(|(_, v)| *v)
                        .fold(f64::NEG_INFINITY, f64::max);
                    total.best_natures = by_nature
                        .iter()
                        .filter(|(_, v)| (v - total.best).abs() <= EPS)
                        .map(|(n, _)| *n)
                        .collect();
                }
                let (axis, _) = classify_stat(&total.stat_id.0, false, total.best > 0.0);
                total.axis = axis;
                total.family = axis.family();
                total
            })
            .collect();
        totals.sort_by(|a, b| (a.family, a.axis, &a.stat_id).cmp(&(b.family, b.axis, &b.stat_id)));
        CarrierSummary {
            context,
            totals,
            not_added,
        }
    }
}
