//! Enemy Control Rate reduction retains its literal action and enemy selector.
//! Its defensive projection is separate evidence; only covered opponent contexts
//! can add its positive equivalent to the recipient's CC Resistance ledger.
use super::*;

#[derive(Debug, Clone, Serialize)]
pub struct DefensiveEquivalence {
    pub source_id: ContentId,
    pub source_actor_id: ActorId,
    pub source_effect_id: EffectId,
    pub enemy_target: TargetSelector,
    pub value: f64,
    pub universal: bool,
    pub recipients: Vec<ActorId>,
}

pub fn opponent_is_covered(target: &TargetSelector, opponent: Option<OpponentScope>) -> bool {
    if target.side != Side::Enemy
        || target.selection != Selection::All
        || target.quantity.is_some()
        || target.ranking_key.is_some()
        || !target.combat_types.is_empty()
        || !target.character_ids.is_empty()
        || !target.character_group_ids.is_empty()
        || target.is_main_character.is_some()
        || !target.extra.is_empty()
    {
        return false;
    }
    let role = opponent.and_then(|o| o.role);
    let nature = opponent.and_then(|o| o.nature);
    let gender = opponent.and_then(|o| o.gender);
    (target.roles.is_empty() || role.is_some_and(|r| target.roles.contains(&r)))
        && (target.natures.is_empty() || nature.is_some_and(|n| target.natures.contains(&n)))
        && (target.genders.is_empty() || gender.is_some_and(|g| target.genders.contains(&g)))
}

pub fn control_rate_reduction(effect: &Effect, action: &EffectAction) -> Option<f64> {
    if effect.trigger != "ALWAYS"
        || static_blocker(effect).is_some()
        || effect.target.side != Side::Enemy
    {
        return None;
    }
    match action {
        EffectAction::ModifyStat {
            stat_id,
            operation,
            value,
            stacking_rule,
            extra,
            ..
        } if stat_id.0 == "stat:control_rate"
            && extra.is_empty()
            && stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE") =>
        {
            match operation {
                Operation::AddPercentPoints if *value < 0.0 => Some(-value),
                Operation::ReducePercentPoints if *value > 0.0 => Some(*value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn entry(e: &DefensiveEquivalence, recipient: &ActorId) -> LedgerEntry {
    LedgerEntry {
        source_id: e.source_id.clone(),
        source_actor_id: e.source_actor_id.clone(),
        source_effect_id: Some(e.source_effect_id.clone()),
        source_piece_id: None,
        actor_id: recipient.clone(),
        stat_id: "stat:control_resistance".into(),
        operation: Operation::AddPercentPoints,
        value: e.value,
        stacking_rule: Some("ADDITIVE".into()),
        cap_policy: None,
    }
}

pub(crate) fn derive(
    id: &ContentId,
    source: &Actor,
    actors: &[Actor],
    effect: &Effect,
    out: &mut EvaluationResult,
) {
    for action in &effect.actions {
        let Some(value) = control_rate_reduction(effect, action) else {
            continue;
        };
        let equivalence = DefensiveEquivalence {
            source_id: id.clone(),
            source_actor_id: source.actor_id.clone(),
            source_effect_id: effect.id.clone(),
            enemy_target: effect.target.clone(),
            value,
            universal: opponent_is_covered(&effect.target, None),
            recipients: actors
                .iter()
                .filter(|a| a.team == source.team && a.active && a.alive)
                .map(|a| a.actor_id.clone())
                .collect(),
        };
        if equivalence.universal {
            for recipient in &equivalence.recipients {
                out.contribute(entry(&equivalence, recipient));
            }
        }
        out.defensive_equivalences.push(equivalence);
    }
}

/// Universal equivalents already have exactly one ledger entry per recipient.
/// This adds only scoped equivalents, once, when an explicit opponent is covered.
pub(crate) fn apply_opponent_context(
    out: &mut EvaluationResult,
    recipients: &BTreeMap<ActorId, OpponentScope>,
) {
    let additions: Vec<_> = out
        .defensive_equivalences
        .iter()
        .filter(|e| !e.universal)
        .flat_map(|e| {
            e.recipients.iter().filter_map(|id| {
                recipients
                    .get(id)
                    .filter(|o| opponent_is_covered(&e.enemy_target, Some(**o)))
                    .map(|_| entry(e, id))
            })
        })
        .collect();
    for contribution in additions {
        out.contribute(contribution);
    }
}

/// DoT type metadata is declarative and explicit, not an unsupported extension.
pub(crate) fn supported_stat_metadata(stat_id: &StatId, extra: &Extensions) -> bool {
    extra.is_empty()
        || (stat_id.0 == "stat:dot_damage"
            && extra.len() == 1
            && extra
                .get("dot_types")
                .and_then(|v| v.as_array())
                .is_some_and(|types| {
                    !types.is_empty()
                        && types
                            .iter()
                            .all(|v| v.as_str().is_some_and(|s| s.starts_with("status:")))
                }))
}
