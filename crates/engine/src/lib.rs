//! Deterministic static contribution evaluation; final HUD formulas remain unresolved.
pub mod accessory_build;
pub mod accessory_generator;
#[cfg(feature = "reference")]
pub mod accessory_generator_reference;
pub mod accessory_maximum;
pub mod accessory_pool;
pub mod combat_mechanics;
pub mod comparison;
pub mod defensive;
pub mod equipment_build;
pub mod equipment_generator;
#[cfg(feature = "reference")]
pub mod equipment_generator_reference;
pub mod equipment_maximum;
pub mod equipment_pool;
pub mod formation;
pub mod generator_execution;
pub mod hit;
pub mod ninja_build;
pub mod ninja_filter;
pub mod ninja_generator;
pub mod opening;
pub mod scenario;
pub mod semantic_filter;
pub mod sort_order;
pub mod stat_maximum;
pub mod strategic;
use domain::*;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluationError(pub String);
impl std::fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for EvaluationError {}
type Result<T> = std::result::Result<T, EvaluationError>;
fn invalid(message: impl Into<String>) -> EvaluationError {
    EvaluationError(message.into())
}

#[derive(Debug, Clone, Serialize)]
pub struct LedgerEntry {
    pub source_id: ContentId,
    pub source_actor_id: ActorId,
    pub source_effect_id: Option<EffectId>,
    pub source_piece_id: Option<PieceId>,
    pub actor_id: ActorId,
    pub stat_id: StatId,
    pub operation: Operation,
    pub value: f64,
    pub stacking_rule: Option<String>,
    pub cap_policy: Option<CapPolicy>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Total {
    pub actor_id: ActorId,
    pub stat_id: StatId,
    pub operation: Operation,
    pub value: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct EffectRecord {
    pub source_id: ContentId,
    pub source_actor_id: ActorId,
    pub reason: String,
    pub effect: Effect,
}
#[derive(Debug, Clone, Serialize)]
pub struct Immunity {
    pub actor_id: ActorId,
    pub source_id: ContentId,
    pub source_actor_id: ActorId,
    pub source_effect_id: EffectId,
    pub mechanic_id: String,
    pub value: Option<f64>,
}
#[derive(Debug, Clone, Serialize)]
pub struct UnresolvedStat {
    pub actor_id: ActorId,
    pub stat_id: StatId,
    pub reason: String,
    pub value: Option<f64>,
}
#[derive(Debug, Default, Clone, Serialize)]
pub struct EvaluationResult {
    pub totals: Vec<Total>,
    pub ledger: Vec<LedgerEntry>,
    pub immunities: Vec<Immunity>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub defensive_equivalences: Vec<defensive::DefensiveEquivalence>,
    /// Effects present after content resolution, including event effects.
    pub active_effect_ids: BTreeSet<EffectId>,
    pub applied_effects: Vec<EffectRecord>,
    pub inactive_effects: Vec<EffectRecord>,
    pub unresolved_effects: Vec<EffectRecord>,
    pub excluded_triggers: BTreeMap<String, usize>,
    pub final_stats: Vec<UnresolvedStat>,
    pub normal_caps: BTreeMap<StatId, f64>,
    pub warnings: Vec<String>,
}
impl EvaluationResult {
    pub fn total(&self, actor: &ActorId, stat: &StatId, op: Operation) -> f64 {
        self.totals
            .iter()
            .filter(|t| {
                &t.actor_id == actor
                    && canonical_stat_id(&t.stat_id.0) == canonical_stat_id(&stat.0)
                    && t.operation == op
            })
            .map(|t| t.value)
            .sum()
    }
    pub fn cap_bypass_total(&self, actor: &ActorId, stat: &StatId) -> f64 {
        self.ledger
            .iter()
            .filter(|e| {
                &e.actor_id == actor
                    && canonical_stat_id(&e.stat_id.0) == canonical_stat_id(&stat.0)
                    && e.cap_policy == Some(CapPolicy::CanExceedCap)
                    && e.operation == Operation::AddPercentPoints
            })
            .map(|e| e.value)
            .sum()
    }
    fn contribute(&mut self, mut entry: LedgerEntry) {
        entry.stat_id = canonical_stat_id(&entry.stat_id.0).into();
        // Multipliers retain ledger order; they must never be summed as percentages.
        if entry.operation != Operation::MultiplyCurrent {
            if let Some(total) = self.totals.iter_mut().find(|t| {
                t.actor_id == entry.actor_id
                    && t.stat_id == entry.stat_id
                    && t.operation == entry.operation
            }) {
                total.value += entry.value;
            } else {
                self.totals.push(Total {
                    actor_id: entry.actor_id.clone(),
                    stat_id: entry.stat_id.clone(),
                    operation: entry.operation,
                    value: entry.value,
                });
            }
        }
        self.ledger.push(entry);
    }
}

/// Where an effect of a resolved Ninja comes from. Resolution is the only place that knows which
/// awakening group an effect belongs to, so provenance is recorded here and never rebuilt later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NinjaAbility {
    Talent,
    /// An effect of an awakening group; `stage` is the awakening whose ADD/REPLACE defined the
    /// group content that is in force.
    TalentAwakening {
        stage: Stage,
        group_id: GroupId,
    },
    NormalAttack {
        skill_id: String,
    },
    Skill {
        skill_id: String,
    },
}
/// An effect group that an awakening removed; nothing of it stays in `effects`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemovedGroup {
    pub group_id: GroupId,
    pub stage: Stage,
}
#[derive(Debug, Clone, Serialize)]
pub struct ResolvedNinja {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unquantified_self_attributes: Vec<StatId>,
    pub effects: Vec<Effect>,
    /// `NinjaAbility` of each entry of `effects`, in the same order (same length).
    pub effect_origins: Vec<NinjaAbility>,
    pub removed_groups: Vec<RemovedGroup>,
    pub normal_attack: Option<Box<Skill>>,
    pub skills: Vec<Skill>,
    pub pending_skill_patches: Vec<Extensions>,
}
fn awakening_rank(stage: &Stage) -> Result<u32> {
    if stage.0 == "BASE" {
        return Ok(0);
    }
    stage
        .0
        .strip_prefix("AW")
        .and_then(|n| n.parse().ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| invalid(format!("Unknown awakening stage: {}", stage.0)))
}
/// The stages `resolve_ninja` accepts for a Ninja, in awakening order: `BASE` (no awakening)
/// followed by every recorded talent awakening. Skill awakenings do not add stages.
pub fn available_awakening_stages(definition: &NinjaDefinition) -> Result<Vec<Stage>> {
    let mut ranked = vec![(0, Stage::default())];
    for awakening in &definition.talent_awakenings {
        ranked.push((awakening_rank(&awakening.stage)?, awakening.stage.clone()));
    }
    ranked.sort_by_key(|(rank, _)| *rank);
    if ranked.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(invalid("Duplicate awakening stage"));
    }
    Ok(ranked.into_iter().map(|(_, stage)| stage).collect())
}

/// Whether a weapon kind can be used by a combat type. Genjutsu uses Scrolls; Taijutsu and
/// Ninjutsu use Kunai or Shuriken. An unknown combat type resolves nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WeaponCompatibility {
    Compatible,
    Incompatible,
    Unknown,
}
pub fn weapon_compatibility(
    combat_type: Option<CombatType>,
    kind: WeaponKind,
) -> WeaponCompatibility {
    match (combat_type, kind) {
        (Some(CombatType::Genjutsu), WeaponKind::Scroll) => WeaponCompatibility::Compatible,
        (
            Some(CombatType::Taijutsu | CombatType::Ninjutsu),
            WeaponKind::Kunai | WeaponKind::Shuriken,
        ) => WeaponCompatibility::Compatible,
        (None, _) => WeaponCompatibility::Unknown,
        _ => WeaponCompatibility::Incompatible,
    }
}
/// With a single Ninja there is nobody else to receive an effect aimed at allies or enemies:
/// an empty candidate list on such a side means the effect needs a formation, not that it is
/// inapplicable. Effects that select the Ninja itself keep `NO_TARGETS`.
/// How the targets of an effect are selected in the context that evaluates it.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TargetPolicy {
    /// Formation context (M11). The Main and any empty position are real allies that are not
    /// modeled, so the modeled candidates do not tell how many allies a `quantity` selection
    /// chooses among: such a selection is only static when it is large enough to cover every
    /// ally that could exist, and stays pending otherwise.
    pub formation: bool,
}
/// Allies a selector can choose among in a Formation: the Main and the four editable positions,
/// minus the source unless it includes itself.
const FORMATION_ALLY_POOL: usize = FORMATION_MEMBER_SLOTS + 1;
impl TargetPolicy {
    fn quantity_is_partial(&self, target: &TargetSelector, candidates: usize) -> bool {
        let Some(quantity) = target.quantity else {
            return false;
        };
        if self.formation && target.side == Side::Ally {
            let pool = FORMATION_ALLY_POOL - usize::from(!target.include_self);
            quantity < pool
        } else {
            quantity < candidates
        }
    }
}
/// Without enemy actors an effect aimed at enemies has nobody to apply to: the context is missing,
/// which is not the same as a selector that matched nobody (Formation context, M11).
pub(crate) fn relabel_enemy_context(records: &mut [EffectRecord]) {
    for record in records {
        if record.reason == "NO_TARGETS" && record.effect.target.side == Side::Enemy {
            record.reason = "ENEMY_CONTEXT_REQUIRED".into();
        }
    }
}
pub(crate) fn relabel_formation_context(records: &mut [EffectRecord]) {
    for record in records {
        if record.reason == "NO_TARGETS" && record.effect.target.side != Side::Self_ {
            record.reason = "FORMATION_CONTEXT_REQUIRED".into();
        }
    }
}
pub fn resolve_ninja(definition: &NinjaDefinition, stage: &Stage) -> Result<ResolvedNinja> {
    let limit = awakening_rank(stage)?;
    if limit != 0
        && !definition
            .talent_awakenings
            .iter()
            .any(|a| a.stage == *stage)
    {
        return Err(invalid(format!(
            "Awakening {} absent from {}",
            stage.0, definition.id
        )));
    }
    let mut awakenings = definition
        .talent_awakenings
        .iter()
        .map(|a| Ok((awakening_rank(&a.stage)?, a)))
        .collect::<Result<Vec<_>>>()?;
    awakenings.sort_by_key(|(rank, _)| *rank);
    if awakenings.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(invalid("Duplicate awakening stage"));
    }
    let mut groups: BTreeMap<GroupId, (Stage, Vec<Effect>)> = BTreeMap::new();
    let mut removed_groups = Vec::new();
    let mut patches = Vec::new();
    for (_, awakening) in awakenings.into_iter().filter(|(rank, _)| *rank <= limit) {
        for op in &awakening.operations {
            match op {
                AwakeningOperation::AddEffectGroup { group_id, effects } => {
                    if groups
                        .insert(group_id.clone(), (awakening.stage.clone(), effects.clone()))
                        .is_some()
                    {
                        return Err(invalid(format!("Duplicate group {group_id}")));
                    }
                }
                AwakeningOperation::ReplaceEffectGroup { group_id, effects } => {
                    let group = groups.get_mut(group_id).ok_or_else(|| {
                        invalid(format!("Cannot replace missing group {group_id}"))
                    })?;
                    *group = (awakening.stage.clone(), effects.clone());
                }
                AwakeningOperation::RemoveEffectGroup { group_id } => {
                    if groups.remove(group_id).is_none() {
                        return Err(invalid(format!("Cannot remove missing group {group_id}")));
                    }
                    removed_groups.push(RemovedGroup {
                        group_id: group_id.clone(),
                        stage: awakening.stage.clone(),
                    });
                }
                AwakeningOperation::PatchSkill { payload } => patches.push(payload.clone()),
            }
        }
    }
    let mut effects = definition.talent.effects.clone();
    let mut effect_origins = vec![NinjaAbility::Talent; effects.len()];
    for (group_id, (stage, group_effects)) in groups {
        for effect in group_effects {
            effects.push(effect);
            effect_origins.push(NinjaAbility::TalentAwakening {
                stage: stage.clone(),
                group_id: group_id.clone(),
            });
        }
    }
    Ok(ResolvedNinja {
        unquantified_self_attributes: definition.talent.unquantified_self_attributes.clone(),
        effects,
        effect_origins,
        removed_groups,
        normal_attack: definition.normal_attack.clone(),
        skills: definition.skills.clone(),
        pending_skill_patches: patches,
    })
}

pub fn target_candidates<'a>(
    target: &TargetSelector,
    source: &Actor,
    actors: &'a [Actor],
) -> Vec<&'a Actor> {
    actors
        .iter()
        .filter(|a| {
            a.active
                && a.alive
                && match target.side {
                    Side::Self_ => a.actor_id == source.actor_id,
                    Side::Ally => {
                        a.team == source.team
                            && (target.include_self || a.actor_id != source.actor_id)
                    }
                    Side::Enemy => a.team != source.team,
                }
        })
        .filter(|a| {
            (target.roles.is_empty() || target.roles.contains(&a.role))
                && (target.natures.is_empty()
                    || (!a.is_main_character && target.natures.contains(&a.nature)))
                && (target.genders.is_empty()
                    || a.gender.is_some_and(|g| target.genders.contains(&g)))
                && (target.combat_types.is_empty()
                    || a.combat_type
                        .is_some_and(|t| target.combat_types.contains(&t)))
                && (target.character_ids.is_empty()
                    || target.character_ids.contains(&a.character_id))
                && (target.character_group_ids.is_empty()
                    || a.character_group_ids
                        .iter()
                        .any(|g| target.character_group_ids.contains(g)))
                && target
                    .is_main_character
                    .is_none_or(|v| a.is_main_character == v)
        })
        .collect()
}

fn record(id: &ContentId, source: &Actor, effect: &Effect, reason: &str) -> EffectRecord {
    EffectRecord {
        source_id: id.clone(),
        source_actor_id: source.actor_id.clone(),
        effect: effect.clone(),
        reason: reason.into(),
    }
}
/// Why an effect that fires `ALWAYS` still cannot be counted as a plain static contribution
/// (unsupported, timed, conditional, chance-based or a random/ranked selection). The one rule
/// `apply_effect_with` and the Ninja static filters share; `None` means the effect is static.
pub(crate) fn static_blocker(effect: &Effect) -> Option<&'static str> {
    if effect.calculation_support == CalculationSupport::None {
        Some("CALCULATION_SUPPORT_NONE")
    } else if !effect.extra.is_empty() || !effect.target.extra.is_empty() {
        Some("UNSUPPORTED_EXTENSION")
    } else if effect.resolution_timing != "IMMEDIATE" {
        Some("RESOLUTION_TIMING")
    } else if !matches!(effect.lifetime, Lifetime::WhileSourceActive) {
        Some("SCENARIO_LIFETIME")
    } else if !effect.conditions.is_empty() {
        Some("SCENARIO_OR_UNSUPPORTED_CONDITION")
    } else if effect.chance.is_some_and(|v| v < 100.0) {
        Some("CHANCE")
    } else {
        match effect.target.selection {
            Selection::Random => Some("RANDOM_SELECTOR"),
            Selection::Highest | Selection::Lowest => Some("RANKING_SELECTOR"),
            Selection::All => None,
        }
    }
}
fn apply_effect_with(
    id: &ContentId,
    source: &Actor,
    actors: &[Actor],
    effect: &Effect,
    out: &mut EvaluationResult,
    policy: TargetPolicy,
) {
    out.active_effect_ids.insert(effect.id.clone());
    if !source.active || !source.alive {
        out.inactive_effects
            .push(record(id, source, effect, "SOURCE_INACTIVE"));
        return;
    }
    if effect.trigger != "ALWAYS" {
        *out.excluded_triggers
            .entry(effect.trigger.clone())
            .or_default() += 1;
        out.inactive_effects
            .push(record(id, source, effect, "SCENARIO_TRIGGER"));
        return;
    }
    if let Some(reason) = static_blocker(effect) {
        out.unresolved_effects
            .push(record(id, source, effect, reason));
        return;
    }
    defensive::derive(id, source, actors, effect, out);
    let candidates = target_candidates(&effect.target, source, actors);
    if policy.quantity_is_partial(&effect.target, candidates.len()) {
        out.unresolved_effects
            .push(record(id, source, effect, "QUANTITY_SELECTION"));
        return;
    }
    if candidates.is_empty() {
        out.inactive_effects
            .push(record(id, source, effect, "NO_TARGETS"));
        return;
    }
    let contributions_before = out.ledger.len() + out.immunities.len();
    for action in &effect.actions {
        match action {
            EffectAction::ModifyStat {
                stat_id,
                operation,
                value,
                stacking_rule,
                cap_policy,
                extra,
            } => {
                let supported_stacking = stacking_rule.as_deref().is_none_or(|s| {
                    s == "ADDITIVE"
                        || (s == "MULTIPLY_CURRENT" && *operation == Operation::MultiplyCurrent)
                });
                if !supported_stacking || !defensive::supported_stat_metadata(stat_id, extra) {
                    out.unresolved_effects.push(record(
                        id,
                        source,
                        effect,
                        "UNSUPPORTED_STAT_ACTION",
                    ));
                    continue;
                }
                for actor in &candidates {
                    out.contribute(LedgerEntry {
                        source_id: id.clone(),
                        source_actor_id: source.actor_id.clone(),
                        source_effect_id: Some(effect.id.clone()),
                        source_piece_id: None,
                        actor_id: actor.actor_id.clone(),
                        stat_id: stat_id.clone(),
                        operation: *operation,
                        value: *value,
                        stacking_rule: stacking_rule.clone(),
                        cap_policy: *cap_policy,
                    });
                }
            }
            EffectAction::AddImmunity {
                mechanic_id,
                value,
                extra,
            } if extra.is_empty() => {
                for actor in &candidates {
                    out.immunities.push(Immunity {
                        actor_id: actor.actor_id.clone(),
                        source_id: id.clone(),
                        source_actor_id: source.actor_id.clone(),
                        source_effect_id: effect.id.clone(),
                        mechanic_id: mechanic_id.clone(),
                        value: *value,
                    });
                }
            }
            _ => out
                .unresolved_effects
                .push(record(id, source, effect, "UNSUPPORTED_ACTION")),
        }
    }
    if out.ledger.len() + out.immunities.len() > contributions_before {
        out.applied_effects
            .push(record(id, source, effect, "STATIC"));
    }
    if effect.calculation_support == CalculationSupport::Partial {
        out.warnings
            .push(format!("{} declares PARTIAL support", effect.id));
    }
}

/// An explicitly supplied ordering avoids inventing a meaning for UNSPECIFIED.
pub fn effective_stage<'a>(
    pieces: &[Stage],
    threshold: usize,
    order: &'a [Stage],
) -> Result<Option<&'a Stage>> {
    if threshold == 0 {
        return Err(invalid("Piece threshold must be positive"));
    }
    if order.iter().collect::<BTreeSet<_>>().len() != order.len() {
        return Err(invalid("Duplicate stage in progression order"));
    }
    let mut ranks = pieces
        .iter()
        .map(|s| {
            order
                .iter()
                .position(|x| x == s)
                .ok_or_else(|| invalid(format!("Stage {} absent from explicit order", s.0)))
        })
        .collect::<Result<Vec<_>>>()?;
    ranks.sort_unstable_by(|a, b| b.cmp(a));
    Ok(ranks.get(threshold - 1).map(|i| &order[*i]))
}
fn stage_qualifies(
    stages: &[Stage],
    threshold: usize,
    bonus: &Stage,
    order: &[Stage],
) -> Result<bool> {
    if threshold == 0 {
        return Err(invalid("Piece threshold must be positive"));
    }
    if stages.iter().all(|s| s == bonus) {
        return Ok(stages.len() >= threshold);
    }
    // Without a progression order, homogeneous snapshots match their exact stage only.
    if order.is_empty() && stages.windows(2).all(|s| s[0] == s[1]) {
        return Ok(false);
    }
    let rank = order
        .iter()
        .position(|s| s == bonus)
        .ok_or_else(|| invalid(format!("Unordered bonus stage {}", bonus.0)))?;
    Ok(effective_stage(stages, threshold, order)?
        .is_some_and(|s| order.iter().position(|x| x == s).unwrap() >= rank))
}
fn choose_bonus<'a>(
    bonuses: impl Iterator<Item = &'a SetBonus>,
    stages: &[Stage],
    order: &[Stage],
) -> Result<Vec<&'a SetBonus>> {
    let mut selected: BTreeMap<usize, &SetBonus> = BTreeMap::new();
    for bonus in bonuses {
        if !stage_qualifies(stages, bonus.required_pieces, &bonus.stage, order)? {
            continue;
        }
        if let Some(previous) = selected.get(&bonus.required_pieces) {
            if previous.stage == bonus.stage {
                return Err(invalid("Duplicate threshold/stage bonus"));
            }
            let rank = |s: &Stage| {
                order
                    .iter()
                    .position(|x| x == s)
                    .ok_or_else(|| invalid("Missing progression order"))
            };
            if rank(&bonus.stage)? < rank(&previous.stage)? {
                continue;
            }
        }
        selected.insert(bonus.required_pieces, bonus);
    }
    Ok(selected.into_values().collect())
}

/// The highest recorded stage of the pair bonus for `key` that both pieces (`stages`) qualify for.
fn choose_pair_bonus<'a>(
    bonuses: impl Iterator<Item = &'a PairBonus>,
    key: [AccessorySlot; 2],
    stages: &[Stage],
    order: &[Stage],
) -> Result<Option<&'a PairBonus>> {
    let mut chosen: Option<&PairBonus> = None;
    for bonus in bonuses {
        let mut slots = bonus.required_slots;
        slots.sort();
        if slots != key || !stage_qualifies(stages, 2, &bonus.stage, order)? {
            continue;
        }
        if let Some(previous) = chosen {
            if previous.stage == bonus.stage {
                return Err(invalid("Duplicate pair stage"));
            }
            let rank = |s: &Stage| {
                order
                    .iter()
                    .position(|x| x == s)
                    .ok_or_else(|| invalid("Missing pair progression order"))
            };
            if rank(&bonus.stage)? < rank(&previous.stage)? {
                continue;
            }
        }
        chosen = Some(bonus);
    }
    Ok(chosen)
}

pub struct NinjaSource<'a> {
    pub definition: &'a NinjaDefinition,
    pub actor_id: &'a ActorId,
    pub stage: &'a Stage,
}
pub struct EquipmentLoadout<'a> {
    pub definition: &'a EquipmentSetDefinition,
    pub owner: &'a ActorId,
    pub pieces: &'a [EquippedPiece],
    pub stage_order: &'a [Stage],
}
pub struct AccessoryLoadout<'a> {
    pub definition: &'a AccessorySetDefinition,
    pub owner: &'a ActorId,
    pub pieces: &'a [EquippedPiece],
    pub stage_order: &'a [Stage],
}
pub struct EvaluationContext<'a> {
    pub actors: &'a [Actor],
    pub ninjas: &'a [NinjaSource<'a>],
    pub equipment: &'a [EquipmentLoadout<'a>],
    pub accessories: &'a [AccessoryLoadout<'a>],
    pub stats: &'a StatCatalogue,
}
fn actor<'a>(actors: &'a [Actor], id: &ActorId) -> Result<&'a Actor> {
    actors
        .iter()
        .find(|a| &a.actor_id == id)
        .ok_or_else(|| invalid(format!("Unknown actor {id}")))
}
fn piece_stats(
    id: &ContentId,
    owner: &Actor,
    piece: &PieceId,
    stats: &[StatValue],
    out: &mut EvaluationResult,
) {
    if !owner.active || !owner.alive {
        return;
    }
    for stat in stats {
        out.contribute(LedgerEntry {
            source_id: id.clone(),
            source_actor_id: owner.actor_id.clone(),
            source_piece_id: Some(piece.clone()),
            source_effect_id: None,
            actor_id: owner.actor_id.clone(),
            stat_id: stat.stat_id.clone(),
            operation: Operation::AddFlat,
            value: stat.value,
            stacking_rule: Some("ADDITIVE".into()),
            cap_policy: None,
        });
    }
}

pub fn evaluate_static(context: &EvaluationContext<'_>) -> Result<EvaluationResult> {
    evaluate_static_with(context, TargetPolicy::default())
}
pub(crate) fn evaluate_static_with(
    context: &EvaluationContext<'_>,
    policy: TargetPolicy,
) -> Result<EvaluationResult> {
    if context
        .actors
        .iter()
        .map(|a| &a.actor_id)
        .collect::<BTreeSet<_>>()
        .len()
        != context.actors.len()
    {
        return Err(invalid("Duplicate actor ID"));
    }
    let mut out = EvaluationResult::default();
    let mut ninja_owners = BTreeSet::new();
    for input in context.ninjas {
        let source = actor(context.actors, input.actor_id)?;
        if !ninja_owners.insert(input.actor_id) {
            return Err(invalid("Duplicate ninja source actor"));
        }
        if source.character_id != input.definition.id {
            return Err(invalid("Actor character does not match ninja definition"));
        }
        let resolved = resolve_ninja(input.definition, input.stage)?;
        for effect in &resolved.effects {
            apply_effect_with(
                &input.definition.id,
                source,
                context.actors,
                effect,
                &mut out,
                policy,
            );
        }
        // Normal attack and skill events remain available, without executing them or changing
        // talent fixture counts.
        for effect in resolved.normal_attack.iter().flat_map(|a| &a.effects) {
            out.inactive_effects.push(record(
                &input.definition.id,
                source,
                effect,
                "NORMAL_ATTACK_SCENARIO",
            ));
        }
        for skill in &resolved.skills {
            for effect in &skill.effects {
                out.inactive_effects.push(record(
                    &input.definition.id,
                    source,
                    effect,
                    "SKILL_SCENARIO",
                ));
            }
        }
        if !resolved.pending_skill_patches.is_empty() {
            out.warnings.push(format!(
                "{} has pending PATCH_SKILL operations",
                input.definition.id
            ));
        }
    }
    let mut equipment_slots = BTreeSet::new();
    let mut equipment_sets = BTreeSet::new();
    for input in context.equipment {
        if !equipment_sets.insert((input.owner, &input.definition.id)) {
            return Err(invalid(
                "Group equipment pieces by owner and set in one loadout",
            ));
        }
        let owner = actor(context.actors, input.owner)?;
        let d = input.definition;
        let mut stages = Vec::new();
        for equipped in input.pieces {
            let piece = d
                .pieces
                .iter()
                .find(|p| p.id == equipped.piece_id)
                .ok_or_else(|| invalid(format!("Unknown equipment piece {}", equipped.piece_id)))?;
            if !equipment_slots.insert((input.owner, piece.slot)) {
                return Err(invalid("Duplicate equipment slot"));
            }
            let values = d
                .piece_stats_at(&piece.id, &equipped.stage)
                .ok_or_else(|| invalid("Piece stats unavailable for requested stage"))?;
            if piece.slot == EquipmentSlot::Weapon {
                let compatible = match piece
                    .weapon_kind
                    .map(|kind| weapon_compatibility(owner.combat_type, kind))
                {
                    Some(WeaponCompatibility::Compatible) => true,
                    Some(WeaponCompatibility::Unknown) => {
                        out.warnings
                            .push("Weapon compatibility unresolved: combat type unknown".into());
                        true
                    }
                    _ => false,
                };
                if !compatible {
                    return Err(invalid("Incompatible or missing weapon kind"));
                }
            }
            stages.push(equipped.stage.clone());
            piece_stats(&d.id, owner, &piece.id, values, &mut out);
        }
        for bonus in choose_bonus(
            d.set_bonuses
                .iter()
                .chain(d.variants.iter().flat_map(|v| &v.set_bonuses)),
            &stages,
            input.stage_order,
        )? {
            for effect in &bonus.effects {
                apply_effect_with(&d.id, owner, context.actors, effect, &mut out, policy);
            }
        }
    }
    let mut accessory_slots = BTreeSet::new();
    let mut accessory_sets = BTreeSet::new();
    for input in context.accessories {
        if !accessory_sets.insert((input.owner, &input.definition.id)) {
            return Err(invalid(
                "Group accessory pieces by owner and set in one loadout",
            ));
        }
        let owner = actor(context.actors, input.owner)?;
        let d = input.definition;
        let mut slots = BTreeMap::new();
        for equipped in input.pieces {
            let piece = d
                .pieces
                .iter()
                .find(|p| p.id == equipped.piece_id)
                .ok_or_else(|| invalid(format!("Unknown accessory piece {}", equipped.piece_id)))?;
            if !accessory_slots.insert((input.owner, piece.slot)) {
                return Err(invalid("Duplicate accessory slot"));
            }
            let values = d
                .piece_stats_at(&piece.id, &equipped.stage)
                .ok_or_else(|| invalid("Piece stats unavailable for requested stage"))?;
            slots.insert(piece.slot, equipped.stage.clone());
            piece_stats(&d.id, owner, &piece.id, values, &mut out);
        }
        let bonuses = d
            .pair_bonuses
            .iter()
            .chain(d.variants.iter().flat_map(|v| &v.pair_bonuses));
        let mut keys = BTreeSet::new();
        for bonus in bonuses.clone() {
            let mut key = bonus.required_slots;
            key.sort();
            if key[0] == key[1] {
                return Err(invalid("Pair requires two distinct slots"));
            }
            keys.insert(key);
        }
        for key in keys {
            let stages: Vec<_> = key.iter().filter_map(|s| slots.get(s).cloned()).collect();
            if stages.len() < 2 {
                continue;
            }
            if let Some(bonus) =
                choose_pair_bonus(bonuses.clone(), key, &stages, input.stage_order)?
            {
                for effect in &bonus.effects {
                    apply_effect_with(&d.id, owner, context.actors, effect, &mut out, policy);
                }
            }
        }
        let stages: Vec<_> = slots.into_values().collect();
        for bonus in choose_bonus(
            d.full_set_bonus
                .iter()
                .chain(d.variants.iter().filter_map(|v| v.full_set_bonus.as_ref())),
            &stages,
            input.stage_order,
        )? {
            for effect in &bonus.effects {
                apply_effect_with(&d.id, owner, context.actors, effect, &mut out, policy);
            }
        }
    }
    finish(&mut out, context.stats)?;
    Ok(out)
}

pub(crate) fn finish(out: &mut EvaluationResult, catalogue: &StatCatalogue) -> Result<()> {
    let mut unresolved = BTreeMap::new();
    for entry in &out.ledger {
        let stat = catalogue
            .stats
            .iter()
            .find(|s| s.id == entry.stat_id)
            .ok_or_else(|| invalid(format!("Unknown stat {}", entry.stat_id)))?;
        if let Some(cap) = stat.normal_cap {
            out.normal_caps.insert(stat.id.clone(), cap);
        }
        unresolved
            .entry((entry.actor_id.clone(), entry.stat_id.clone()))
            .or_insert("FINAL_RESOLVER_DEFERRED");
        for relation in &catalogue.relationships {
            if relation.formula_status == "UNKNOWN"
                && (relation.from == entry.stat_id || relation.to == entry.stat_id)
            {
                unresolved.insert(
                    (entry.actor_id.clone(), relation.to.clone()),
                    "UNRESOLVED_FORMULA",
                );
            }
        }
    }
    out.final_stats = unresolved
        .into_iter()
        .map(|((actor_id, stat_id), reason)| UnresolvedStat {
            actor_id,
            stat_id,
            reason: reason.into(),
            value: None,
        })
        .collect();
    out.totals.sort_by(|a, b| {
        (&a.actor_id, &a.stat_id, a.operation).cmp(&(&b.actor_id, &b.stat_id, b.operation))
    });
    Ok(())
}

#[cfg(test)]
mod progression_tests {
    use super::*;
    #[test]
    fn highest_available_variant_is_selected_once_per_threshold() {
        let order = [Stage("BASE".into()), Stage("R1".into()), Stage("R2".into())];
        let stages = [
            order[2].clone(),
            order[2].clone(),
            order[1].clone(),
            order[1].clone(),
            order[0].clone(),
            order[0].clone(),
        ];
        let mut bonuses = Vec::new();
        for threshold in [2, 4, 6] {
            for stage in &order {
                bonuses.push(SetBonus {
                    source_text: None,
                    display_text: None,
                    editorial_notes: vec![],
                    required_pieces: threshold,
                    stage: stage.clone(),
                    effects: vec![],
                    extra: Extensions::new(),
                });
            }
        }
        let selected = choose_bonus(bonuses.iter(), &stages, &order).unwrap();
        assert_eq!(
            selected
                .iter()
                .map(|b| (b.required_pieces, b.stage.0.as_str()))
                .collect::<Vec<_>>(),
            vec![(2, "R2"), (4, "R1"), (6, "BASE")]
        );
    }
}
