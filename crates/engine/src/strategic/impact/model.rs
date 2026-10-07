use super::super::*;
use domain::*;
use serde::{Deserialize, Serialize};

/// The beneficiary, not the mechanism/lens of the source atom. An Ally is one distinct actor,
/// never a statement about every ally or a generated formation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "recipient",
    rename_all = "SCREAMING_SNAKE_CASE",
    deny_unknown_fields
)]
pub enum ImpactRecipient {
    #[serde(rename = "SELF")]
    SelfOnly,
    Ally {
        actor: Actor,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum ImpactNaturePolicy {
    /// A real/fixed build choice, including Nature::None when explicitly unassigned.
    Fixed { nature: Nature },
    /// Discovery hypothesis: six separate contexts, never their union.
    BestCompatible,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImpactRequest {
    pub recipient: ImpactRecipient,
    pub nature: ImpactNaturePolicy,
    /// None admits universal suppression only. No role/gender/Nature/group of a rival is guessed.
    pub opponent: Option<Actor>,
    #[serde(default)]
    pub tier: Tier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImpactRecipientKind {
    #[serde(rename = "SELF")]
    SelfOnly,
    Allies,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImpactMetric {
    DrAirDefensive,
    DrAirOffensive,
    FinalDamageDefensive,
    FinalDamageOffensive,
    AntiControl,
    HpSurvivability,
}
impl ImpactMetric {
    pub const ALL: [Self; 6] = [
        Self::DrAirDefensive,
        Self::DrAirOffensive,
        Self::FinalDamageDefensive,
        Self::FinalDamageOffensive,
        Self::AntiControl,
        Self::HpSurvivability,
    ];
}

/// A positive value shifts the differential in favour of the recipient; a debit stays negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImpactComponent {
    ReceivedAir,
    EnemyDrSuppression,
    ReceivedDr,
    EnemyAirSuppression,
    ReceivedFdr,
    EnemyFdSuppression,
    ReceivedFd,
    EnemyFdrSuppression,
    ReceivedCcResistance,
    CertifiedEnemyControlSuppression,
    ReceivedHp,
}

/// Known restrictions on using a *nominal* number. No base stat or final damage is invented.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "restriction", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NominalRestriction {
    /// DR/AIR floors and enemy-caused FDR suppression require a sufficient pre-change stat for
    /// the full nominal shift. This is not a floor on DR-AIR or final damage dealt.
    StatFloorZero { stat_id: StatId, enemy: bool },
    /// Catalogue cap retained as evidence. Base/build totals are needed to apply it; policies
    /// remain on each original atom, including CanExceedCap. Never clamp a kit-only total.
    CatalogueCap {
        stat_id: StatId,
        enemy: bool,
        normal_cap: f64,
        policy: Option<CapPolicy>,
    },
    /// The general formula/cap of CC success is not certified by this projection.
    CcSuccessFormulaUnresolved,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImpactPart {
    pub component: ImpactComponent,
    pub signed_shift: f64,
    /// Full original selector, operation, cap policy, availability, provenance and channels.
    pub atom: SignalAtom,
    pub restrictions: Vec<NominalRestriction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImpactValueBasis {
    NominalApplicableSegmentPoints,
    KitHpPercentPoints,
}

#[derive(Debug, Clone, Serialize)]
pub struct NominalImpact {
    pub value: f64,
    pub basis: ImpactValueBasis,
    /// Direct for DR/AIR and Final Damage; None for CC and HP. Never infer DoT/Pierce coverage.
    pub channel: Option<DamageChannel>,
    pub parts: Vec<ImpactPart>,
}
impl NominalImpact {
    pub(super) fn empty(basis: ImpactValueBasis) -> Self {
        Self {
            value: 0.0,
            basis,
            channel: None,
            parts: vec![],
        }
    }
    pub(super) fn push(&mut self, part: ImpactPart) {
        self.value += part.signed_shift;
        self.parts.push(part);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AttackDefenseComponent {
    AttackReinforcement,
    PhysicalDefenseReinforcement,
    StrategyDefenseReinforcement,
    EnemyAttackChange,
    EnemyPhysicalDefenseChange,
    EnemyStrategyDefenseChange,
    WeakenEnemyAttack,
    IgnoreDefense,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttackDefensePart {
    pub component: AttackDefenseComponent,
    pub atom: SignalAtom,
}
/// Intentionally no total or band: needs absolute ATK/DEF and complete Ignore/Resist rules.
#[derive(Debug, Clone, Serialize, Default)]
pub struct AttackDefenseVector {
    pub components: Vec<AttackDefensePart>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RobustnessAssociation {
    AttackDefense,
    OffensiveAttack,
    PierceChannel,
    ReflectChannel,
    AntiControlCategorical,
    SpecificControlResistance,
    DebuffImmunitySpecific,
    OffensiveShieldBypass,
    OffensiveProtectionBypass,
    AntiSustain,
    AntiAid,
}

#[derive(Debug, Clone, Serialize)]
pub struct RobustnessPart {
    pub association: RobustnessAssociation,
    pub atom: SignalAtom,
    /// Single-source catalogue coverage where existing engine arithmetic is certified. No claim
    /// that several counters have been summed, nor that a rival battle threat is fully covered.
    pub coverage: Option<CounterCoverage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImpactExclusionReason {
    OutsideTier,
    NotSimultaneous,
    UnsupportedOperation,
    UnsupportedAtom,
    UnsupportedSelector,
    RecipientNotCovered,
    OpponentContextRequired,
    OpponentNotCovered,
    DefensiveEquivalenceNotCertified,
    DuplicateProvenance,
    OutsideMechanicalProjection,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImpactExcluded {
    pub reason: ImpactExclusionReason,
    pub atom: SignalAtom,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImpactContext {
    pub recipient: Actor,
    pub opponent: Option<Actor>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImpactMitigation {
    pub dr_air: NominalImpact,
    pub final_damage: NominalImpact,
}
#[derive(Debug, Clone, Serialize)]
pub struct ImpactAmplification {
    pub dr_air: NominalImpact,
    pub final_damage: NominalImpact,
}
#[derive(Debug, Clone, Serialize)]
pub struct ImpactSurvivability {
    pub hp: NominalImpact,
}

/// All fields here coexist in this one context. HP and counters are outside mitigation totals.
#[derive(Debug, Clone, Serialize)]
pub struct ContextImpact {
    pub context: ImpactContext,
    /// The shared ATK/DEF family, including both offensive and defensive components.
    pub attack_defense: AttackDefenseVector,
    pub mitigation: ImpactMitigation,
    pub amplification: ImpactAmplification,
    pub anti_control: NominalImpact,
    pub survivability: ImpactSurvivability,
    pub robustness: Vec<RobustnessPart>,
    pub excluded: Vec<ImpactExcluded>,
}
impl ContextImpact {
    pub fn metric(&self, metric: ImpactMetric) -> &NominalImpact {
        match metric {
            ImpactMetric::DrAirDefensive => &self.mitigation.dr_air,
            ImpactMetric::DrAirOffensive => &self.amplification.dr_air,
            ImpactMetric::FinalDamageDefensive => &self.mitigation.final_damage,
            ImpactMetric::FinalDamageOffensive => &self.amplification.final_damage,
            ImpactMetric::AntiControl => &self.anti_control,
            ImpactMetric::HpSurvivability => &self.survivability.hp,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StrategicImpactProjection {
    pub entity: EntityRef,
    pub stage: Stage,
    pub source_role: NinjaRole,
    pub recipient: ImpactRecipientKind,
    pub nature_policy: ImpactNaturePolicy,
    pub tier: Tier,
    pub contexts: Vec<ContextImpact>,
}

/// Maximum of *one* metric, with coherent witnesses, not a combined profile or unconditional kit
/// property. Tied Nature choices remain visible (e.g. Fire/Earth/Thunder for Madara CC70).
#[derive(Debug, Clone, Serialize)]
pub struct BestCompatibleImpact {
    pub metric: ImpactMetric,
    pub value: f64,
    pub context_indices: Vec<usize>,
    pub natures: Vec<Nature>,
}
impl StrategicImpactProjection {
    pub fn best_for(&self, metric: ImpactMetric) -> BestCompatibleImpact {
        let value = self
            .contexts
            .iter()
            .map(|c| c.metric(metric).value)
            .max_by(f64::total_cmp)
            .expect("projection has at least one context");
        let context_indices: Vec<_> = self
            .contexts
            .iter()
            .enumerate()
            .filter(|(_, c)| (c.metric(metric).value - value).abs() < 1e-9)
            .map(|(i, _)| i)
            .collect();
        BestCompatibleImpact {
            metric,
            value,
            natures: context_indices
                .iter()
                .map(|i| self.contexts[*i].context.recipient.nature)
                .collect(),
            context_indices,
        }
    }

    /// Witnesses for a future Self AND Allies predicate. Each predicate runs on a coherent result;
    /// no signals or maxima are unioned, no new band and no formation search. Incompatible source,
    /// stage, tier or opponent contexts are rejected. Nature choices belong to distinct recipients.
    pub fn self_and_allies(
        &self,
        allies: &Self,
        self_accepts: impl Fn(&ContextImpact) -> bool,
        allies_accepts: impl Fn(&ContextImpact) -> bool,
    ) -> Vec<(usize, usize)> {
        if self.recipient != ImpactRecipientKind::SelfOnly
            || allies.recipient != ImpactRecipientKind::Allies
            || self.entity != allies.entity
            || self.source_role != allies.source_role
            || self.stage != allies.stage
            || self.tier != allies.tier
        {
            return vec![];
        }
        let mut pairs = vec![];
        for (si, s) in self
            .contexts
            .iter()
            .enumerate()
            .filter(|(_, c)| self_accepts(c))
        {
            for (ai, a) in allies
                .contexts
                .iter()
                .enumerate()
                .filter(|(_, c)| allies_accepts(c))
            {
                // Actor has no PartialEq: compare its complete serialized context, not just Nature.
                if serde_json::to_value(&s.context.opponent).ok()
                    == serde_json::to_value(&a.context.opponent).ok()
                {
                    pairs.push((si, ai));
                }
            }
        }
        pairs
    }
}
