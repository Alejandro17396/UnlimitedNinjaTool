use super::super::{
    AvailabilityLevel, Axis, EntityKind, EntityRef, EntitySignals, Signal, SignalAtom,
    StrategicIndex, UnitClass,
};
use super::*;
use crate::{
    EvaluationError, Result, defensive, ninja_build::ninja_actor, resolve_ninja, target_candidates,
};
use domain::*;
use std::collections::{BTreeMap, BTreeSet};

/// Prepared once per entity/stage from existing atoms. No population, ranking, or band creation.
#[derive(Debug, Clone)]
pub struct NinjaImpactProjector {
    entity: EntityRef,
    stage: Stage,
    source: Actor,
    atoms: Vec<SignalAtom>,
    certified_cc: BTreeMap<usize, f64>,
    normal_caps: BTreeMap<StatId, f64>,
    full_set: bool,
}
impl NinjaImpactProjector {
    pub fn new(
        definition: &NinjaDefinition,
        signals: &EntitySignals,
        stats: &StatCatalogue,
    ) -> Result<Self> {
        if signals.entity.kind != EntityKind::Ninja
            || definition.id != signals.entity.id
            || signals.atoms.iter().any(|a| {
                a.entity_id != definition.id
                    || a.entity_kind != EntityKind::Ninja
                    || a.stage != signals.stage
            })
        {
            return Err(EvaluationError(
                "Impact requires one Ninja's atoms at one resolved stage".into(),
            ));
        }
        let resolved = resolve_ninja(definition, &signals.stage)?;
        let certified_cc = signals
            .atoms
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                resolved
                    .effects
                    .iter()
                    .find(|e| e.id == a.provenance.effect_id)
                    .and_then(|e| {
                        e.actions
                            .get(a.provenance.action_index)
                            .and_then(|action| defensive::control_rate_reduction(e, action))
                    })
                    .map(|value| (i, value))
            })
            .collect();
        Ok(Self {
            entity: signals.entity.clone(),
            stage: signals.stage.clone(),
            source: ninja_actor(
                definition,
                &ProfileNinja {
                    character_id: definition.id.clone(),
                    nature: Nature::None,
                    awakening_stage: signals.stage.clone(),
                    opponent: None,
                },
            ),
            atoms: signals.atoms.clone(),
            certified_cc,
            normal_caps: stats
                .stats
                .iter()
                .filter_map(|s| s.normal_cap.map(|cap| (s.id.clone(), cap)))
                .collect(),
            full_set: false,
        })
    }
    /// Full-set projection for a real wearer. Ninja construction and admission stay unchanged.
    /// Callers must supply the six-piece equipment unit or all accessory pair/full units once.
    pub fn for_full_set(
        signals: &EntitySignals,
        wearer: Actor,
        stats: &StatCatalogue,
    ) -> Result<Self> {
        if signals.entity.kind == EntityKind::Ninja
            || signals.atoms.iter().any(|a| {
                a.entity_id != signals.entity.id
                    || a.stage != signals.stage
                    || a.entity_kind != signals.entity.kind
                    || !matches!(
                        a.unit.class(),
                        UnitClass::EquipmentSet { pieces: 6 }
                            | UnitClass::AccessoryPair
                            | UnitClass::AccessoryFullSet
                    )
            })
        {
            return Err(EvaluationError(
                "Full-set projection requires one complete set at one stage".into(),
            ));
        }
        Ok(Self {
            entity: signals.entity.clone(),
            stage: signals.stage.clone(),
            source: wearer,
            atoms: signals.atoms.clone(),
            certified_cc: BTreeMap::new(),
            normal_caps: stats
                .stats
                .iter()
                .filter_map(|s| s.normal_cap.map(|cap| (s.id.clone(), cap)))
                .collect(),
            full_set: true,
        })
    }
    fn simultaneous_unit(&self, atom: &SignalAtom) -> bool {
        if self.full_set {
            matches!(
                atom.unit.class(),
                UnitClass::EquipmentSet { pieces: 6 }
                    | UnitClass::AccessoryPair
                    | UnitClass::AccessoryFullSet
            )
        } else {
            atom.unit.class() == UnitClass::NinjaTalent
        }
    }
    pub fn entity(&self) -> &EntityRef {
        &self.entity
    }
    pub fn source_role(&self) -> NinjaRole {
        self.source.role
    }
    pub(super) fn source_actor(&self) -> Actor {
        self.source.clone()
    }
    pub(super) fn enemy_selectors(&self, tier: super::super::Tier) -> Vec<TargetSelector> {
        self.atoms
            .iter()
            .filter(|a| {
                tier.admits(a.availability.level)
                    && matches!(
                        a.availability.level,
                        AvailabilityLevel::Static | AvailabilityLevel::Formation
                    )
                    && self.simultaneous_unit(a)
            })
            .map(|a| &a.recipients.selector)
            .filter(|s| {
                s.side == Side::Enemy
                    && s.extra.is_empty()
                    && s.selection == Selection::All
                    && s.quantity.is_none()
                    && s.ranking_key.is_none()
            })
            .cloned()
            .collect()
    }

    pub fn project(&self, request: &ImpactRequest) -> Result<StrategicImpactProjection> {
        self.project_inner(request, None)
    }
    /// Adds the existing scorer's confirmed single-source counter coverage, without its bands.
    pub fn project_with_coverage(
        &self,
        request: &ImpactRequest,
        catalogue: &StrategicIndex,
    ) -> Result<StrategicImpactProjection> {
        self.project_inner(request, Some(catalogue))
    }
    fn project_inner(
        &self,
        request: &ImpactRequest,
        catalogue: Option<&StrategicIndex>,
    ) -> Result<StrategicImpactProjection> {
        let (kind, recipient) = match &request.recipient {
            ImpactRecipient::SelfOnly => (ImpactRecipientKind::SelfOnly, self.source.clone()),
            ImpactRecipient::Ally { actor } => {
                if actor.actor_id == self.source.actor_id
                    || actor.character_id == self.source.character_id
                    || actor.team != self.source.team
                {
                    return Err(EvaluationError(
                        "Allies requires a distinct friendly actor".into(),
                    ));
                }
                (ImpactRecipientKind::Allies, actor.clone())
            }
        };
        if !recipient.active || !recipient.alive {
            return Err(EvaluationError(
                "Impact recipient must be active and alive".into(),
            ));
        }
        if request.opponent.as_ref().is_some_and(|o| {
            o.team == self.source.team
                || o.actor_id == recipient.actor_id
                || o.actor_id == self.source.actor_id
        }) {
            return Err(EvaluationError(
                "Impact opponent must be an enemy actor".into(),
            ));
        }
        let natures = match request.nature {
            ImpactNaturePolicy::Fixed { nature } => vec![nature],
            ImpactNaturePolicy::BestCompatible => Nature::ALL.to_vec(),
        };
        let contexts = natures
            .into_iter()
            .map(|nature| {
                let mut receiver = recipient.clone();
                receiver.nature = nature;
                let mut source = self.source.clone();
                if kind == ImpactRecipientKind::SelfOnly {
                    source.nature = nature;
                }
                self.context(&source, receiver, request, catalogue)
            })
            .collect();
        Ok(StrategicImpactProjection {
            entity: self.entity.clone(),
            stage: self.stage.clone(),
            source_role: self.source.role,
            recipient: kind,
            nature_policy: request.nature,
            tier: request.tier,
            contexts,
        })
    }

    fn context(
        &self,
        source: &Actor,
        recipient: Actor,
        request: &ImpactRequest,
        catalogue: Option<&StrategicIndex>,
    ) -> ContextImpact {
        use ImpactExclusionReason::*;
        let nominal = || NominalImpact::empty(ImpactValueBasis::NominalApplicableSegmentPoints);
        let direct = || {
            let mut impact = nominal();
            impact.channel = Some(super::super::DamageChannel::Direct);
            impact
        };
        let mut out = ContextImpact {
            context: ImpactContext {
                recipient,
                opponent: request.opponent.clone(),
            },
            attack_defense: AttackDefenseVector::default(),
            mitigation: ImpactMitigation {
                dr_air: direct(),
                final_damage: direct(),
            },
            amplification: ImpactAmplification {
                dr_air: direct(),
                final_damage: direct(),
            },
            anti_control: nominal(),
            survivability: ImpactSurvivability {
                hp: NominalImpact::empty(ImpactValueBasis::KitHpPercentPoints),
            },
            robustness: vec![],
            excluded: vec![],
        };
        let mut seen = BTreeSet::new();
        for (i, atom) in self.atoms.iter().enumerate() {
            let exclude = |out: &mut ContextImpact, reason| {
                out.excluded.push(ImpactExcluded {
                    reason,
                    atom: atom.clone(),
                })
            };
            if !request.tier.admits(atom.availability.level) {
                exclude(&mut out, OutsideTier);
                continue;
            }
            if !matches!(
                atom.availability.level,
                AvailabilityLevel::Static | AvailabilityLevel::Formation
            ) || !self.simultaneous_unit(atom)
            {
                exclude(&mut out, NotSimultaneous);
                continue;
            }
            let selector = &atom.recipients.selector;
            if !selector.extra.is_empty()
                || selector.selection != Selection::All
                || selector.quantity.is_some()
                || selector.ranking_key.is_some()
            {
                exclude(&mut out, UnsupportedSelector);
                continue;
            }
            let enemy = selector.side == Side::Enemy;
            if enemy {
                match &request.opponent {
                    Some(opponent)
                        if target_candidates(selector, source, std::slice::from_ref(opponent))
                            .is_empty() =>
                    {
                        exclude(&mut out, OpponentNotCovered);
                        continue;
                    }
                    None if !universal_enemy(selector) => {
                        exclude(&mut out, OpponentContextRequired);
                        continue;
                    }
                    _ => {}
                }
            } else if target_candidates(
                selector,
                source,
                std::slice::from_ref(&out.context.recipient),
            )
            .is_empty()
            {
                exclude(&mut out, RecipientNotCovered);
                continue;
            }
            // One original action is counted once even if a caller repeats an extracted atom.
            let identity = (
                atom.provenance.effect_id.clone(),
                atom.provenance.action_index,
                atom.provenance.via_status.clone(),
                atom.unit.instance(),
                atom.signal.identity(),
            );
            if !seen.insert(identity) {
                exclude(&mut out, DuplicateProvenance);
                continue;
            }
            let categorical = matches!(atom.signal, Signal::Immunity { .. })
                && atom.unscored_reason.as_deref() == Some("CATEGORICAL");
            if atom.unscored_reason.is_some() && !categorical {
                exclude(&mut out, UnsupportedAtom);
                continue;
            }
            if let Some(association) = association(atom.axis) {
                if !categorical && !additive_points(atom) {
                    exclude(&mut out, UnsupportedOperation);
                    continue;
                }
                out.robustness.push(RobustnessPart {
                    association,
                    atom: atom.clone(),
                    coverage: atom
                        .value
                        .filter(|v| *v > 0.0)
                        .and_then(|v| catalogue.and_then(|c| c.counter_coverage(atom.axis, v))),
                });
                continue;
            }
            let Signal::Stat { stat_id, .. } = &atom.signal else {
                exclude(&mut out, OutsideMechanicalProjection);
                continue;
            };
            let stat = canonical_stat_id(&stat_id.0);
            if let Some(component) = vector_component(stat, enemy) {
                // Absolute additive ATK/DEF changes are valid vector facts, never percentage
                // composites. Multipliers/unsupported stacking remain explicitly excluded.
                let supported = additive_points(atom)
                    || matches!(&atom.signal, Signal::Stat { operation: Operation::AddFlat, metadata, .. } if metadata.is_empty())
                        && atom.value.is_some_and(f64::is_finite);
                if !supported {
                    exclude(&mut out, UnsupportedOperation);
                    continue;
                }
                out.attack_defense.components.push(AttackDefensePart {
                    component,
                    atom: atom.clone(),
                });
                continue;
            }
            if !additive_points(atom) {
                exclude(&mut out, UnsupportedOperation);
                continue;
            }
            let value = atom.value.unwrap_or_default();
            use ImpactComponent::*;
            let (component, shift, metric) = match (stat, enemy) {
                ("stat:avoid_injury", false) => (ReceivedAir, value, ImpactMetric::DrAirDefensive),
                ("stat:damage_rate", true) => {
                    (EnemyDrSuppression, -value, ImpactMetric::DrAirDefensive)
                }
                ("stat:damage_rate", false) => (ReceivedDr, value, ImpactMetric::DrAirOffensive),
                ("stat:avoid_injury", true) => {
                    (EnemyAirSuppression, -value, ImpactMetric::DrAirOffensive)
                }
                ("stat:final_damage_reduction", false) => {
                    (ReceivedFdr, value, ImpactMetric::FinalDamageDefensive)
                }
                ("stat:final_damage", true) => (
                    EnemyFdSuppression,
                    -value,
                    ImpactMetric::FinalDamageDefensive,
                ),
                ("stat:final_damage", false) => {
                    (ReceivedFd, value, ImpactMetric::FinalDamageOffensive)
                }
                ("stat:final_damage_reduction", true) => (
                    EnemyFdrSuppression,
                    -value,
                    ImpactMetric::FinalDamageOffensive,
                ),
                ("stat:control_resistance", false) => {
                    (ReceivedCcResistance, value, ImpactMetric::AntiControl)
                }
                ("stat:control_rate", true) if value < 0.0 => {
                    let scope = request.opponent.as_ref().map(|o| OpponentScope {
                        gender: o.gender,
                        role: Some(o.role),
                        nature: Some(o.nature),
                    });
                    let Some(certified) = self
                        .certified_cc
                        .get(&i)
                        .filter(|_| defensive::opponent_is_covered(selector, scope))
                    else {
                        exclude(&mut out, DefensiveEquivalenceNotCertified);
                        continue;
                    };
                    (
                        CertifiedEnemyControlSuppression,
                        *certified,
                        ImpactMetric::AntiControl,
                    )
                }
                ("stat:hp", false) => (ReceivedHp, value, ImpactMetric::HpSurvivability),
                _ => {
                    exclude(&mut out, OutsideMechanicalProjection);
                    continue;
                }
            };
            let part = ImpactPart {
                component,
                signed_shift: shift,
                atom: atom.clone(),
                restrictions: self.restrictions(atom, enemy, metric),
            };
            match metric {
                ImpactMetric::DrAirDefensive => out.mitigation.dr_air.push(part),
                ImpactMetric::DrAirOffensive => out.amplification.dr_air.push(part),
                ImpactMetric::FinalDamageDefensive => out.mitigation.final_damage.push(part),
                ImpactMetric::FinalDamageOffensive => out.amplification.final_damage.push(part),
                ImpactMetric::AntiControl => out.anti_control.push(part),
                ImpactMetric::HpSurvivability => out.survivability.hp.push(part),
            }
        }
        out
    }
    fn restrictions(
        &self,
        atom: &SignalAtom,
        enemy: bool,
        metric: ImpactMetric,
    ) -> Vec<NominalRestriction> {
        let mut restrictions = vec![];
        if let Signal::Stat {
            stat_id,
            cap_policy,
            ..
        } = &atom.signal
        {
            if matches!(stat_id.0.as_str(), "stat:damage_rate" | "stat:avoid_injury")
                || (stat_id.0 == "stat:final_damage_reduction"
                    && enemy
                    && atom.value.is_some_and(|v| v < 0.0))
            {
                restrictions.push(NominalRestriction::StatFloorZero {
                    stat_id: stat_id.clone(),
                    enemy,
                });
            }
            if let Some(cap) = self.normal_caps.get(stat_id) {
                restrictions.push(NominalRestriction::CatalogueCap {
                    stat_id: stat_id.clone(),
                    enemy,
                    normal_cap: *cap,
                    policy: *cap_policy,
                });
            }
        }
        if metric == ImpactMetric::AntiControl {
            restrictions.push(NominalRestriction::CcSuccessFormulaUnresolved);
        }
        restrictions
    }
}

fn additive_points(atom: &SignalAtom) -> bool {
    matches!(&atom.signal, Signal::Stat { operation: Operation::AddPercentPoints | Operation::ReducePercentPoints, metadata, .. } if metadata.is_empty())
        && atom.value.is_some_and(f64::is_finite)
}
fn universal_enemy(t: &TargetSelector) -> bool {
    t.side == Side::Enemy
        && t.roles.is_empty()
        && t.natures.is_empty()
        && t.genders.is_empty()
        && t.combat_types.is_empty()
        && t.character_ids.is_empty()
        && t.character_group_ids.is_empty()
        && t.is_main_character.is_none()
}
fn vector_component(stat: &str, enemy: bool) -> Option<AttackDefenseComponent> {
    use AttackDefenseComponent::*;
    Some(match (stat, enemy) {
        ("stat:attack", false) => AttackReinforcement,
        ("stat:attack", true) => EnemyAttackChange,
        ("stat:physical_defense", false) => PhysicalDefenseReinforcement,
        ("stat:strategy_defense", false) => StrategyDefenseReinforcement,
        ("stat:physical_defense", true) => EnemyPhysicalDefenseChange,
        ("stat:strategy_defense", true) => EnemyStrategyDefenseChange,
        ("stat:weaken_enemy_attack", false) => WeakenEnemyAttack,
        ("stat:ignore_defense", false) => IgnoreDefense,
        _ => return None,
    })
}
fn association(axis: Axis) -> Option<RobustnessAssociation> {
    use RobustnessAssociation::*;
    Some(match axis {
        Axis::ResistIgnoreDef => AttackDefense,
        Axis::AtkReductionResist => OffensiveAttack,
        Axis::PierceRes => PierceChannel,
        Axis::ReflectRes => ReflectChannel,
        Axis::CcImmunity => AntiControlCategorical,
        Axis::CcResSpecific => SpecificControlResistance,
        Axis::DebuffImmunity => DebuffImmunitySpecific,
        Axis::ShieldBypass => OffensiveShieldBypass,
        Axis::ProtectionBypass => OffensiveProtectionBypass,
        Axis::AntiSustain => AntiSustain,
        Axis::AntiAid => AntiAid,
        _ => return None,
    })
}
