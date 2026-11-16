//! Player-facing views of captured contributions. All totals are nominal. A context is
//! a recipient and (only for enemy effects) one common opponent, never a combat simulation.
use super::*;
use crate::strategic::{self, Axis, Direction, ImpactMetric};
use std::collections::BTreeMap;
mod layer_coverage;
use layer_coverage::{LayerLink, layer_links};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Audience {
    Own,
    Allies,
    Enemies,
}

#[derive(Debug, Serialize)]
pub struct Term {
    pub stat: StatId,
    pub operation: Operation,
    pub value: Option<f64>,
    pub target: TargetSelector,
    pub source: Value,
    pub conditional: bool,
    pub supported: bool,
    pub cap: Option<CapPolicy>,
    pub stacking: Option<String>,
    pub qualifiers: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation: Option<Value>,
    // A certified defensive equivalent is available only in received totals.
    #[serde(skip)]
    received_target: Option<TargetSelector>,
    #[serde(skip)]
    received_stat: Option<StatId>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Amount {
    pub value: Option<f64>,
    pub parts: Vec<usize>,
    pub natures: Vec<Nature>,
    pub unknown: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Context {
    pub included: Vec<TargetSelectorLabel>,
    pub excluded: Vec<TargetSelectorLabel>,
    pub roles: Vec<NinjaRole>,
    pub proof_limited: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct TargetSelectorLabel {
    pub target: TargetSelector,
    pub opponent: bool,
}

#[derive(Debug, Serialize)]
pub struct Row {
    /// Identifies one compatible calculation within this view, before recipient partitioning.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_group: Option<usize>,
    /// Every contributing selector in this group treats the wearer and teammates alike.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shared_recipient_scope: bool,
    pub stat: String,
    pub operation: Operation,
    pub audience: Audience,
    pub a: Amount,
    pub b: Amount,
    /// Signed contributions in the row's own unit, aligned with each cell's part indices.
    pub component_values: [Vec<f64>; 2],
    pub context: Context,
    pub outcome: &'static str,
    pub dominance: Option<&'static str>,
}
#[derive(Debug, Serialize)]
pub struct Views {
    pub a: Vec<Term>,
    pub b: Vec<Term>,
    pub individual: Vec<Row>,
    pub captured: Vec<Row>,
    pub potential: Vec<Row>,
    pub impact_captured: Vec<Row>,
    pub impact_potential: Vec<Row>,
    pub captured_links: Vec<LayerLink>,
    pub potential_links: Vec<LayerLink>,
}
#[derive(Debug, Clone, Serialize)]
pub struct RecordedRankedGrant {
    pub stat: StatId,
    pub rank_stat: StatId,
    pub highest: bool,
    pub value: f64,
    pub text: String,
}

/// Display metadata for an explicitly worded documentary clause. This never creates
/// an executable effect, resolves a tie or assigns the selected ally to the source.
pub fn recorded_ranked_grant(text: &str, stats: &StatCatalogue) -> Option<RecordedRankedGrant> {
    let normalized = text
        .trim()
        .trim_end_matches('.')
        .replace('’', "'")
        .to_lowercase();
    let (increase, remaining) = normalized
        .strip_prefix("increases the ")
        .map(|s| (true, s))
        .or_else(|| {
            normalized
                .strip_prefix("decreases the ")
                .map(|s| (false, s))
        })?;
    let (highest, remaining) = remaining
        .strip_prefix("highest ")
        .map(|s| (true, s))
        .or_else(|| remaining.strip_prefix("lowest ").map(|s| (false, s)))?;
    let (rank, remaining) = remaining.split_once(" ally's ")?;
    let (stat, percent) = remaining.split_once(" by ")?;
    let amount = percent.strip_suffix('%')?.parse::<f64>().ok()?;
    if !amount.is_finite() || amount < 0. {
        return None;
    }
    let resolve = |name: &str| {
        let mut matches = stats.stats.iter().filter(|s| {
            s.id.0
                .strip_prefix("stat:")
                .is_some_and(|id| id.replace('_', " ") == name)
                || s.display_name.eq_ignore_ascii_case(name)
                || s.aliases.iter().any(|a| a.eq_ignore_ascii_case(name))
        });
        let first = matches.next()?;
        matches.next().is_none().then(|| first.id.clone())
    };
    Some(RecordedRankedGrant {
        stat: resolve(stat)?,
        rank_stat: resolve(rank)?,
        highest,
        value: if increase { amount } else { -amount },
        text: text.into(),
    })
}
fn signed(value: f64, op: Operation) -> f64 {
    if op == Operation::ReducePercentPoints {
        -value
    } else {
        value
    }
}
fn terms(f: &Facts) -> Vec<Term> {
    let mut out = vec![];
    for p in profiles::contributions(f) {
        let Some(receiver) = profiles::logical_target(&p.selector, &p.coverage) else {
            continue;
        };
        let raw = &p.part.source["original_action"];
        let original = raw.get("stat_id").and_then(Value::as_str);
        let operation = raw
            .get("operation")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or(p.key.operation);
        let target = p
            .part
            .source
            .get("target")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(|| receiver.clone());
        out.push(Term {
            stat: original
                .map(|id| canonical_stat_id(id).into())
                .unwrap_or_else(|| p.key.stat_id.clone()),
            operation,
            value: raw["value"]
                .as_f64()
                .or(p.part.value)
                .map(|v| signed(v, operation)),
            conditional: target.selection != Selection::All
                || target.quantity.is_some()
                || target.ranking_key.is_some(),
            received_stat: original.map(|_| p.key.stat_id.clone()),
            received_target: original.map(|_| receiver),
            target,
            supported: p.supported,
            cap: p.key.cap_policy,
            stacking: p.key.stacking_rule,
            qualifiers: p.key.qualifiers,
            source: p.part.source,
            activation: None,
        });
    }
    // Retain original stat actions suppressed from static projections (chance, trigger,
    // duration, condition). Their value describes the action only.
    for effect in &f.effects {
        let Some(actions) = effect.semantics["actions"].as_array() else {
            continue;
        };
        for (i, raw) in actions.iter().enumerate() {
            let Ok(EffectAction::ModifyStat {
                stat_id,
                operation,
                value,
                stacking_rule,
                cap_policy,
                extra,
            }) = serde_json::from_value(raw.clone())
            else {
                continue;
            };
            if out.iter().any(|t| {
                t.source["action_index"].as_u64() == Some(i as u64)
                    && t.source["effect_id"] == effect.source["effect_id"]
                    && t.source["origin"] == effect.source["origin"]
                    && t.source["build_source"] == effect.source["build_source"]
            }) {
                continue;
            }
            let Ok(target) = serde_json::from_value(effect.semantics["target"].clone()) else {
                continue;
            };
            let mut activation = effect.semantics.clone();
            for k in ["actions", "target"] {
                activation.as_object_mut().unwrap().remove(k);
            }
            let mut source = effect.source.clone();
            source["action_index"] = json!(i);
            source["lineage"] = json!(effect.lineage);
            out.push(Term {
                stat: canonical_stat_id(&stat_id.0).into(),
                operation,
                value: Some(signed(value, operation)),
                target,
                source,
                conditional: true,
                supported: effect.semantics["calculation_support"] == "FULL"
                    && crate::defensive::supported_stat_metadata(&stat_id, &extra)
                    && !effect.reasons.iter().any(|r| r.contains("UNSUPPORTED")),
                cap: cap_policy,
                stacking: stacking_rule,
                qualifiers: json!(extra),
                activation: Some(activation),
                received_stat: None,
                received_target: None,
            });
        }
    }
    out
}
fn direction(stat: &str, enemy: bool) -> Option<Direction> {
    let (axis, dir) = strategic::classify_stat(stat, enemy, true);
    (axis != Axis::Unclassified).then_some(dir)
}
fn outcome(a: &Amount, b: &Amount, dir: Option<Direction>) -> &'static str {
    if a.unknown || b.unknown {
        return "UNKNOWN";
    }
    let Some((x, y)) = a.value.zip(b.value) else {
        return "UNKNOWN";
    };
    if equal(x, y) {
        return "TIE";
    }
    match dir {
        None => "QUANTITY",
        Some(d) if (x > y) == (d == Direction::Benefit) => "A",
        _ => "B",
    }
}
fn blank() -> Context {
    Context {
        included: vec![],
        excluded: vec![],
        roles: vec![],
        proof_limited: false,
    }
}
fn single(index: Option<usize>, terms: &[Term], valid: bool) -> Amount {
    Amount {
        value: valid
            .then(|| index.map_or(Some(0.), |i| terms[i].value))
            .flatten(),
        parts: index.into_iter().collect(),
        natures: vec![],
        unknown: !valid || index.is_some_and(|i| !terms[i].supported),
    }
}
fn signature(t: &Term) -> String {
    let mut target = json!({"target":t.target});
    canonical_sets(&mut target);
    json!([
        t.stat,
        t.operation,
        target,
        t.cap,
        t.stacking,
        t.qualifiers,
        t.activation
    ])
    .to_string()
}
fn individual(ts: [&[Term]; 2], fs: [&Facts; 2]) -> Vec<Row> {
    let mut buckets = BTreeMap::<String, [Vec<usize>; 2]>::new();
    for (s, terms) in ts.iter().enumerate() {
        for (i, t) in terms.iter().enumerate() {
            buckets.entry(signature(t)).or_default()[s].push(i);
        }
    }
    let mut rows = vec![];
    for [a, b] in buckets.into_values() {
        // Identical occurrences match first; unmatched repeated actions remain distinct.
        let mut remaining = b;
        let mut pairs = vec![];
        let mut rest = vec![];
        for i in a {
            if let Some(j) = remaining
                .iter()
                .position(|j| equal_amount(ts[0][i].value, ts[1][*j].value))
            {
                pairs.push((Some(i), Some(remaining.remove(j))));
            } else {
                rest.push(i)
            }
        }
        for i in 0..rest.len().max(remaining.len()) {
            pairs.push((rest.get(i).copied(), remaining.get(i).copied()));
        }
        for (ai, bi) in pairs {
            let t = ai.map(|i| &ts[0][i]).unwrap_or_else(|| &ts[1][bi.unwrap()]);
            let a = single(ai, ts[0], fs[0].evaluable);
            let b = single(bi, ts[1], fs[1].evaluable);
            let audience = match t.target.side {
                Side::Self_ => Audience::Own,
                Side::Ally => Audience::Allies,
                Side::Enemy => Audience::Enemies,
            };
            let dir = (t.operation != Operation::MultiplyCurrent && t.cap.is_none())
                .then(|| direction(&t.stat.0, t.target.side == Side::Enemy))
                .flatten();
            // An absent multiplier has no numeric zero factor.
            let component_values = [
                ai.and_then(|i| ts[0][i].value).into_iter().collect(),
                bi.and_then(|i| ts[1][i].value).into_iter().collect(),
            ];
            let mut row = Row {
                comparison_group: None,
                shared_recipient_scope: false,
                stat: t.stat.0.clone(),
                operation: t.operation,
                audience,
                outcome: outcome(&a, &b, dir),
                a,
                b,
                component_values,
                context: blank(),
                dominance: None,
            };
            if t.operation == Operation::MultiplyCurrent && row.outcome != "UNKNOWN" {
                if ai.is_none() {
                    row.a.value = None
                }
                if bi.is_none() {
                    row.b.value = None
                }
                if ai.is_none() || bi.is_none() {
                    row.outcome = "QUANTITY";
                }
            }
            rows.push(row);
        }
    }
    rows
}
#[derive(Clone)]
struct Entry<'a> {
    index: usize,
    target: &'a TargetSelector,
    value: Option<f64>,
    supported: bool,
}
type Entries<'a> = [Vec<Entry<'a>>; 2];
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    stat: String,
    op: Operation,
    policy: String,
    enemy: bool,
}

fn damage_layer(stat: &str, enemy: bool, value: f64) -> Option<(&'static str, f64)> {
    let (_, points, metric) = strategic::nominal_components(stat, enemy, value, None)?;
    let basis = match metric {
        ImpactMetric::DrAirDefensive => "basis:DAMAGE_AVOID_DEFENSE",
        ImpactMetric::DrAirOffensive => "basis:DAMAGE_AVOID_OFFENSE",
        ImpactMetric::FinalDamageDefensive => "basis:FINAL_DAMAGE_DEFENSE",
        ImpactMetric::FinalDamageOffensive => "basis:FINAL_DAMAGE_OFFENSE",
        _ => return None,
    };
    Some((basis, points))
}
fn effective_terms<'a>(ts: [&'a [Term]; 2], impact: bool) -> BTreeMap<Key, Entries<'a>> {
    let mut groups = BTreeMap::<Key, Entries>::new();
    for (s, terms) in ts.iter().enumerate() {
        for (index, t) in terms.iter().enumerate() {
            if t.conditional
                || t.operation == Operation::MultiplyCurrent
                || t.stacking.as_deref().is_some_and(|v| v != "ADDITIVE")
            {
                continue;
            }
            let enemy = t.target.side == Side::Enemy;
            let mut value = t.value;
            let mut stat = t.stat.0.clone();
            let mut target = &t.target;
            let mut op = if t.operation == Operation::ReducePercentPoints {
                Operation::AddPercentPoints
            } else {
                t.operation
            };
            let mut policy = json!([t.cap, t.qualifiers]).to_string();
            if impact {
                if op != Operation::AddPercentPoints {
                    continue;
                }
                let Some((basis, points)) = value.and_then(|v| damage_layer(&stat, enemy, v))
                else {
                    continue;
                };
                stat = basis.into();
                value = Some(points);
                policy.clear();
            } else if let (Some(id), Some(receiver)) = (&t.received_stat, &t.received_target) {
                stat = id.0.clone();
                target = receiver;
                value = value.map(|v| -v);
                op = Operation::AddPercentPoints;
            }
            groups
                .entry(Key {
                    stat,
                    op,
                    policy,
                    enemy: !impact && target.side == Side::Enemy,
                })
                .or_default()[s]
                .push(Entry {
                    index,
                    target,
                    value,
                    supported: t.supported,
                });
        }
    }
    groups
}

fn matches(target: &TargetSelector, source: &Actor, receiver: &Actor) -> bool {
    !crate::target_candidates(target, source, std::slice::from_ref(receiver)).is_empty()
}
fn selector_traits(t: &TargetSelector) -> bool {
    !t.roles.is_empty()
        || !t.natures.is_empty()
        || !t.genders.is_empty()
        || !t.combat_types.is_empty()
        || !t.character_ids.is_empty()
        || !t.character_group_ids.is_empty()
        || t.is_main_character.is_some()
}
fn logical_actor() -> Actor {
    Actor {
        actor_id: "comparison:source".into(),
        character_id: "comparison:unspecified".into(),
        team: "comparison:player".into(),
        role: NinjaRole::Vanguard,
        nature: Nature::None,
        gender: None,
        combat_type: None,
        character_group_ids: vec![],
        is_main_character: false,
        active: true,
        alive: true,
    }
}
// Exact joint classes from both selections. Collapse witnesses only when they match
// the same selectors. Negated predicates stay in the description of the class.
fn classes(
    selectors: &[TargetSelector],
    enemy: bool,
    scopes: &[Option<OpponentScope>],
) -> Option<Vec<(Actor, Context)>> {
    let mut dimensions = selectors.to_vec();
    // Split a class at a captured opponent even if both roles match the same
    // selector. The representative must witness the actual captured context.
    for q in scopes
        .iter()
        .flatten()
        .filter(|_| enemy && !selectors.is_empty())
    {
        let mut t: TargetSelector =
            serde_json::from_value(json!({"side":"ENEMY","selection":"ALL"})).unwrap();
        if selectors.iter().any(|s| !s.roles.is_empty()) {
            t.roles = q.role.into_iter().collect()
        }
        if selectors.iter().any(|s| !s.natures.is_empty()) {
            t.natures = q.nature.into_iter().collect()
        }
        if selectors.iter().any(|s| !s.genders.is_empty()) {
            t.genders = q.gender.into_iter().collect()
        }
        if selector_traits(&t) && !dimensions.iter().any(|d| json!(d) == json!(t)) {
            dimensions.push(t);
        }
    }
    let (actors, _) = strategic::logical_recipients(&dimensions).ok()?;
    let source = logical_actor();
    let mut groups = BTreeMap::new();
    for mut actor in actors {
        if !enemy {
            actor.team = source.team.clone()
        }
        let mask: Vec<_> = dimensions
            .iter()
            .map(|t| matches(t, &source, &actor))
            .collect();
        let (_, ctx) = groups.entry(mask).or_insert_with_key(|mask| {
            let mut ctx = blank();
            for (t, hit) in dimensions.iter().zip(mask) {
                let predicate = TargetSelectorLabel {
                    target: t.clone(),
                    opponent: enemy,
                };
                if *hit {
                    ctx.included.push(predicate)
                } else {
                    ctx.excluded.push(predicate)
                }
            }
            (actor.clone(), ctx)
        });
        if selectors.iter().any(|t| !t.roles.is_empty()) {
            let roles = &mut ctx.roles;
            if !roles.contains(&actor.role) {
                roles.push(actor.role)
            }
        }
    }
    Some(groups.into_values().collect())
}
fn selectors(entries: &Entries, enemy: bool) -> Vec<TargetSelector> {
    let mut distinct = BTreeMap::new();
    for e in entries.iter().flatten() {
        if (e.target.side == Side::Enemy) == enemy
            && e.target.side != Side::Self_
            && selector_traits(e.target)
        {
            distinct.insert(json!(e.target).to_string(), e.target.clone());
        }
    }
    distinct.into_values().collect()
}
fn amount(
    f: &Facts,
    entries: &[Entry],
    audience: Audience,
    ally: &Actor,
    opponent: &Actor,
    nature: Nature,
) -> Amount {
    let mut source = f.self_actor.clone().unwrap_or_else(logical_actor);
    source.nature = nature;
    let mut cell = Amount {
        value: f.evaluable.then_some(0.),
        unknown: !f.evaluable,
        parts: vec![],
        natures: vec![],
    };
    if !f.evaluable {
        return cell;
    }
    for e in entries {
        let mut actor = match e.target.side {
            Side::Enemy => opponent.clone(),
            _ if audience == Audience::Own => source.clone(),
            _ => ally.clone(),
        };
        if e.target.side != Side::Enemy {
            actor.team = source.team.clone()
        }
        // Anonymous gear wearers have no recorded role, identity or Nature. Never
        // give them the placeholder actor's traits as an actual build configuration.
        let unknown_traits = audience == Audience::Own
            && e.target.side != Side::Enemy
            && (e.target.side == Side::Self_ || e.target.include_self)
            && ((f.self_actor.is_none() && selector_traits(e.target))
                || (!e.target.genders.is_empty() && source.gender.is_none())
                || (!e.target.combat_types.is_empty() && source.combat_type.is_none()));
        if unknown_traits {
            cell.unknown = true;
            continue;
        }
        if matches(e.target, &source, &actor) {
            if let Some(value) = e.value.filter(|_| e.supported) {
                cell.parts.push(e.index);
                *cell.value.as_mut().unwrap() += value
            } else {
                cell.unknown = true
            }
        }
    }
    if cell.unknown && cell.parts.is_empty() {
        cell.value = None;
    }
    cell
}
fn best(
    f: &Facts,
    es: &[Entry],
    audience: Audience,
    ally: &Actor,
    enemy: &Actor,
    potential: bool,
    dir: Option<Direction>,
) -> Amount {
    let current = f.self_actor.as_ref().map_or(Nature::None, |a| a.nature);
    if !potential || audience != Audience::Own || f.self_actor.is_none() {
        return amount(f, es, audience, ally, enemy, current);
    }
    let mut options = Nature::ALL
        .iter()
        .copied()
        .map(|n| (n, amount(f, es, audience, ally, enemy, n)))
        .collect::<Vec<_>>();
    if options.iter().any(|(_, v)| v.unknown)
        || (dir.is_none() && options.windows(2).any(|p| p[0].1.value != p[1].1.value))
    {
        let mut result = amount(f, es, audience, ally, enemy, current);
        result.unknown = true;
        return result;
    }
    let best = options.iter().filter_map(|(_, v)| v.value).reduce(|a, b| {
        if dir == Some(Direction::Penalty) {
            a.min(b)
        } else {
            a.max(b)
        }
    });
    options.retain(|(_, opt)| opt.value.zip(best).is_some_and(|(a, b)| equal(a, b)));
    let Some((_, mut result)) = options.first().cloned() else {
        return amount(f, es, audience, ally, enemy, current);
    };
    // Equal totals can have different sources. The breakdown belongs to ONE witness.
    result.natures = options
        .into_iter()
        .filter(|(_, v)| v.parts == result.parts)
        .map(|(n, _)| n)
        .collect();
    result
}
fn opposite_allowed(f: &Facts, actor: &Actor, selectors: &[TargetSelector]) -> bool {
    f.opponent.is_none_or(|q| {
        (!selectors.iter().any(|s| !s.roles.is_empty()) || q.role.is_none_or(|r| r == actor.role))
            && (!selectors.iter().any(|s| !s.natures.is_empty())
                || q.nature.is_none_or(|n| n == actor.nature))
            && (!selectors.iter().any(|s| !s.genders.is_empty())
                || q.gender.is_none_or(|g| Some(g) == actor.gender))
    })
}
fn totals(
    groups: &BTreeMap<Key, Entries>,
    fs: [&Facts; 2],
    impact: bool,
    potential: bool,
) -> Vec<Row> {
    let mut rows = vec![];
    for (group_id, (key, es)) in groups.iter().enumerate() {
        let shared_recipient_scope = es.iter().flatten().all(|e| match e.target.side {
            Side::Ally => e.target.include_self && !selector_traits(e.target),
            Side::Enemy => true,
            Side::Self_ => false,
        });
        let ally_selectors = selectors(es, false);
        let enemy_selectors = selectors(es, true);
        let enemies = classes(&enemy_selectors, true, &fs.map(|f| f.opponent));
        let allies = classes(&ally_selectors, false, &[]);
        let dir = if impact {
            Some(Direction::Benefit)
        } else {
            direction(&key.stat, key.enemy)
        };
        for audience in if key.enemy {
            vec![Audience::Enemies]
        } else {
            vec![Audience::Own, Audience::Allies]
        } {
            if !es
                .iter()
                .flatten()
                .any(|e| match (audience, e.target.side) {
                    (Audience::Allies, Side::Self_) => false,
                    (Audience::Own, Side::Ally) => e.target.include_self,
                    _ => true,
                })
            {
                continue;
            }
            let start = rows.len();
            let default = vec![(logical_actor(), blank())];
            let candidates = if audience == Audience::Allies {
                allies.as_ref()
            } else {
                Some(&default)
            };
            let Some((candidates, enemies)) =
                candidates
                    .zip(enemies.as_ref())
                    .filter(|(receivers, opponents)| {
                        receivers.len().saturating_mul(opponents.len()) <= 32768
                    })
            else {
                let missing = Amount {
                    value: None,
                    unknown: true,
                    parts: vec![],
                    natures: vec![],
                };
                rows.push(Row {
                    comparison_group: Some(group_id),
                    shared_recipient_scope,
                    stat: key.stat.clone(),
                    operation: key.op,
                    audience,
                    a: missing.clone(),
                    b: missing,
                    component_values: Default::default(),
                    outcome: "UNKNOWN",
                    context: Context {
                        proof_limited: true,
                        ..blank()
                    },
                    dominance: None,
                });
                continue;
            };
            for (ally, ac) in candidates {
                for (enemy, ec) in enemies {
                    let mut values = std::array::from_fn::<_, 2, _>(|i| {
                        best(fs[i], &es[i], audience, ally, enemy, potential, dir)
                    });
                    let covered = fs.map(|f| opposite_allowed(f, enemy, &enemy_selectors));
                    if !covered[0] && !covered[1] {
                        continue;
                    }
                    for (v, valid) in values.iter_mut().zip(covered) {
                        if !valid {
                            v.unknown = true;
                            v.value = None;
                            v.parts.clear()
                        }
                    }
                    let [a, b] = values;
                    let mut context = ac.clone();
                    context.included.extend(ec.included.clone());
                    context.excluded.extend(ec.excluded.clone());
                    if audience == Audience::Enemies {
                        context.roles = ec.roles.clone()
                    }
                    let component_values = std::array::from_fn(|i| {
                        es[i]
                            .iter()
                            .filter(|e| [&a, &b][i].parts.contains(&e.index))
                            .filter_map(|e| e.value)
                            .collect()
                    });
                    rows.push(Row {
                        comparison_group: Some(group_id),
                        shared_recipient_scope,
                        stat: key.stat.clone(),
                        operation: key.op,
                        audience,
                        outcome: outcome(&a, &b, dir),
                        a,
                        b,
                        component_values,
                        context,
                        dominance: None,
                    });
                }
            }
            let group = &mut rows[start..];
            if audience == Audience::Enemies
                && !enemy_selectors.is_empty()
                && enemy_selectors.iter().all(|s| {
                    let mut bare = s.clone();
                    bare.roles.clear();
                    !selector_traits(&bare)
                })
                && NinjaRole::ALL
                    .iter()
                    .all(|role| group.iter().any(|r| r.context.roles.contains(role)))
            {
                for side in ["A", "B"] {
                    if group.iter().any(|r| r.outcome == side)
                        && group
                            .iter()
                            .all(|r| r.outcome == side || r.outcome == "TIE")
                    {
                        for r in &mut *group {
                            r.dominance = Some(side)
                        }
                    }
                }
            }
        }
    }
    rows
}
pub fn compare(a: &Facts, b: &Facts) -> Views {
    let a_terms = terms(a);
    let b_terms = terms(b);
    let ts = [a_terms.as_slice(), b_terms.as_slice()];
    let fs = [a, b];
    let originals = effective_terms(ts, false);
    let layers = effective_terms(ts, true);
    let captured = totals(&originals, fs, false, false);
    let potential = totals(&originals, fs, false, true);
    let impact_captured = totals(&layers, fs, true, false);
    let impact_potential = totals(&layers, fs, true, true);
    Views {
        individual: individual(ts, fs),
        captured_links: layer_links(&originals, &captured, &impact_captured, fs),
        potential_links: layer_links(&originals, &potential, &impact_potential, fs),
        captured,
        potential,
        impact_captured,
        impact_potential,
        a: a_terms,
        b: b_terms,
    }
}
