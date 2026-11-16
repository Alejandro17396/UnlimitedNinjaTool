//! Symbolic profiles of registered contributions. No combat simulation, expected values or target
//! ranking. Canonical blockers/action support govern projection; canonical target matching checks
//! stable Self eligibility. Dynamic activation remains exclusively in semantic effects.
use super::*;

#[derive(Debug, Clone, Serialize)]
pub struct ProfileContribution {
    pub key: NumericComparisonKey,
    pub selector: Value,
    pub coverage: Value,
    pub part: Part,
    pub supported: bool,
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Comparability {
    Comparable,
    DifferentCoverage,
    DifferentDistribution,
    ScenarioDependent,
    NotComparable,
    Unavailable,
}
#[derive(Debug, Clone, Serialize)]
pub struct CoverageDifference {
    pub a: Vec<Value>,
    pub b: Vec<Value>,
    pub different: bool,
    /// Intersection may be empty even though both recorded magnitudes are perfectly known.
    pub disjoint: bool,
    pub axes: Vec<CoverageAxis>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CoverageAxis {
    pub axis: String,
    pub shared: Vec<Value>,
    pub a_only: Vec<Value>,
    pub b_only: Vec<Value>,
    pub a_unrestricted: bool,
    pub b_unrestricted: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct Projection {
    pub status: Comparability,
    pub coverage: CoverageDifference,
    pub different_distribution: bool,
    /// These are predicates on a possible recipient, not a prediction that one exists.
    pub included: Vec<Value>,
    pub excluded: Vec<Value>,
    pub coverage_included: Vec<Value>,
    pub coverage_excluded: Vec<Value>,
    pub label: String,
    pub included_labels: Vec<String>,
    pub excluded_labels: Vec<String>,
    pub self_a: Option<SelfEligibility>,
    pub self_b: Option<SelfEligibility>,
    pub audience: Audience,
    pub has_defensive_equivalent: bool,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SelfEligibilityState {
    Guaranteed,
    Configurable,
    ScenarioDependent,
    Impossible,
    Unknown,
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Audience {
    SelfOnly,
    Team,
    OtherRecipients,
}
#[derive(Debug, Clone, Serialize)]
pub struct SelfSelectionCondition {
    pub selected: bool,
    pub selector: Value,
}
#[derive(Debug, Clone, Serialize)]
pub struct SelfEligibility {
    pub state: SelfEligibilityState,
    pub natures: Vec<Nature>,
    pub current_nature: Nature,
    pub current_eligible: bool,
    pub conditions: Vec<SelfSelectionCondition>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SelfNatureOption {
    pub nature: Nature,
    pub contributions: Vec<SelfNatureContribution>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SelfNatureContribution {
    pub key: NumericComparisonKey,
    pub value: f64,
    pub selection_dependent: bool,
    pub source: Value,
}

fn normalize_target(target: &TargetSelector) -> (Value, Value) {
    let mut raw = json!({"target": target});
    canonical_sets(&mut raw);
    let mut selector = raw["target"].as_object().unwrap().clone();
    let mut coverage = serde_json::Map::new();
    for key in [
        "genders",
        "roles",
        "natures",
        "combat_types",
        "character_ids",
        "character_group_ids",
        "is_main_character",
    ] {
        if let Some(v) = selector.remove(key)
            && !v.is_null()
            && v != json!([])
        {
            coverage.insert(key.into(), v);
        }
    }
    // Include-self is irrelevant for SELF/ENEMY. Normalize spelling, never broaden a selector.
    if target.side != Side::Ally {
        selector.remove("include_self");
    }
    // Ranked/limited selection ranks *within* its eligible population. Two different
    // populations must never imply that the same ranked Ninja was selected.
    if target.selection != Selection::All || target.quantity.is_some() {
        selector.extend(coverage.clone());
    }
    (Value::Object(selector), Value::Object(coverage))
}
pub(super) fn from_effect(
    effect: &Effect,
    source: &Value,
    opponent: Option<OpponentScope>,
) -> Vec<ProfileContribution> {
    if effect.trigger != "ALWAYS" {
        return vec![];
    }
    let mut activation = effect.clone();
    activation.extra.clear();
    activation.target.extra.clear();
    activation.calculation_support = CalculationSupport::Full;
    if !matches!(
        crate::static_blocker(&activation),
        None | Some("RANKING_SELECTOR" | "RANDOM_SELECTOR")
    ) {
        return vec![];
    }
    let blocker = crate::static_blocker(effect);
    // A ranked/limited selector is distribution, not an activation event. All earlier blockers
    // (chance, conditions, timing, lifetime, opaque extensions, support) remain authoritative.
    let projectable = matches!(blocker, None | Some("RANKING_SELECTOR" | "RANDOM_SELECTOR"));
    if !projectable
        && !matches!(
            blocker,
            Some("UNSUPPORTED_EXTENSION" | "CALCULATION_SUPPORT_NONE")
        )
    {
        return vec![];
    }
    let (mut selector, coverage) = normalize_target(&effect.target);
    if effect.target.selection == Selection::Random
        || effect.target.selection == Selection::All && effect.target.quantity.is_some()
    {
        // Separate choices made by different effects. Several actions of ONE effect share its
        // recipient choice; unrelated "one ally" effects need not pick the same Ninja.
        selector["_comparison_choice"] = json!({"origin":source["origin"],"ninja_id":source["ninja_id"],"effect_id":source["effect_id"],"build_source":source.get("build_source"),"ability":source.get("ability")});
    }
    effect.actions.iter().enumerate().filter_map(|(index, action)| {
        let EffectAction::ModifyStat {stat_id, operation, value, stacking_rule, cap_policy, extra} = action else { return None; };
        let supported = projectable && (matches!(effect.target.selection, Selection::All | Selection::Random) || effect.target.ranking_key.as_ref().is_some_and(|r| !r.is_empty())) && crate::defensive::supported_stat_metadata(stat_id, extra)
            && stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE" || (s == "MULTIPLY_CURRENT" && *operation == Operation::MultiplyCurrent));
        let mut source = source.clone();
        source["action_index"] = json!(index);
        source["target"] = json!(effect.target);
        // One canonical comparison dimension. The original action stays untouched in Effects.
        // Recognition and qualification come from the existing defensive rules, never a Ninja id.
        if let Some(amount) = crate::defensive::control_rate_reduction(effect,action) {
            let universal=crate::defensive::opponent_is_covered(&effect.target,None);
            let covered=crate::defensive::opponent_is_covered(&effect.target,opponent);
            source["comparison_basis"]=json!("DEFENSIVE_EQUIVALENT");
            source["original_action"]=json!(action);
            source["enemy_qualification"]=json!(effect.target);
            source["universal_equivalence"]=json!(universal);
            let mut qualifiers=json!({"action_metadata":{},"unsupported_effect_metadata":{}});
            if !universal {qualifiers["enemy_qualification"]=json!(effect.target);qualifiers["opponent"]=json!(opponent);}
            return Some(ProfileContribution {key:NumericComparisonKey {recipient:"FRIENDLY".into(),stat_id:"stat:control_resistance".into(),operation:Operation::AddPercentPoints,stacking_rule:Some("ADDITIVE".into()),cap_policy:None,qualifiers},
                selector:json!({"side":"ALLY","selection":"ALL","include_self":true,"quantity":null,"ranking_key":null}),coverage:json!({}),part:Part{value:Some(amount),source},supported:covered});
        }
        source["comparison_basis"]=json!("DIRECT");
        Some(ProfileContribution {
            key: NumericComparisonKey {
                recipient: if effect.target.side == Side::Enemy { "ENEMY" } else { "FRIENDLY" }.into(),
                stat_id: canonical_stat_id(&stat_id.0).into(), operation: *operation,
                stacking_rule: stacking_rule.clone(), cap_policy: *cap_policy,
                qualifiers: json!({"action_metadata":extra, "unsupported_effect_metadata":effect.extra}),
            }, selector: selector.clone(), coverage: coverage.clone(), part: Part {value:Some(*value), source}, supported,
        })
    }).collect()
}
fn same_source(a: &Value, b: &Value) -> bool {
    a["origin"] == b["origin"]
        && a["effect_id"] == b["effect_id"]
        && a.get("build_source") == b.get("build_source")
}
pub(super) fn contributions(f: &Facts) -> Vec<ProfileContribution> {
    let mut out = f.profile_contributions.clone();
    for numeric in &f.numeric {
        for part in &numeric.parts {
            // Literal actions already describe the complete scope; do not add the received
            // ledger occurrence a second time, including a normalized defensive equivalent.
            let derived_equivalence = numeric
                .key
                .qualifiers
                .get("defensive_equivalence")
                .is_some();
            if f.profile_contributions.iter().any(|p| {
                same_source(&p.part.source, &part.source)
                    && ((p.key.stat_id == numeric.key.stat_id
                        && p.key.operation == numeric.key.operation
                        && (derived_equivalence
                            && p.part.source["comparison_basis"] == "DEFENSIVE_EQUIVALENT"
                            || p.key.cap_policy == numeric.key.cap_policy
                                && p.key.stacking_rule == numeric.key.stacking_rule))
                        || p.part.source["comparison_basis"] == "DEFENSIVE_EQUIVALENT"
                            && p.part.source["original_action"]["stat_id"]
                                == json!(numeric.key.stat_id)
                            && p.part.source["original_action"]["operation"]
                                == json!(numeric.key.operation)
                            && p.part.source["original_action"]["value"] == json!(part.value))
            }) {
                continue;
            }
            let target = numeric
                .key
                .qualifiers
                .get("target")
                .cloned()
                .filter(|v| !v.is_null());
            let target = if derived_equivalence {
                None
            } else {
                target.and_then(|v| serde_json::from_value::<TargetSelector>(v).ok())
            };
            let (selector, coverage) = target.as_ref().map(normalize_target).unwrap_or((
                json!({"side":"SELF","selection":"ALL","quantity":null,"ranking_key":null}),
                json!({}),
            ));
            let mut key = numeric.key.clone();
            key.recipient = if target.as_ref().is_some_and(|t| t.side == Side::Enemy) {
                "ENEMY"
            } else {
                "FRIENDLY"
            }
            .into();
            key.qualifiers.as_object_mut().map(|q| q.remove("target"));
            if key.qualifiers.is_null() {
                key.qualifiers = json!({});
            }
            // Match the default metadata shape of literal actions. Preserve every other scope.
            if let Some(q) = key.qualifiers.as_object_mut() {
                q.entry("action_metadata").or_insert(json!({}));
                q.entry("unsupported_effect_metadata").or_insert(json!({}));
            }
            let supported = part.value.is_some()
                && key
                    .qualifiers
                    .pointer("/action_metadata/ambiguous_action_metadata")
                    .is_none();
            out.push(ProfileContribution {
                key,
                selector,
                coverage,
                part: part.clone(),
                supported,
            });
        }
    }
    for p in &mut out {
        // The canonical evaluator accepts an omitted additive stacking rule as additive.
        // Multipliers and explicit other policies never enter this equivalence class.
        if p.key.stacking_rule.is_none() && p.key.operation != Operation::MultiplyCurrent {
            p.key.stacking_rule = Some("ADDITIVE".into());
        }
    }
    out
}
fn unique(values: impl Iterator<Item = Value>) -> Vec<Value> {
    let mut values: Vec<_> = values.collect();
    values.sort_by_key(Value::to_string);
    values.dedup();
    values
}
fn axis_values(coverage: &Value, axis: &str) -> Vec<Value> {
    match coverage.get(axis) {
        Some(Value::Array(v)) => v.clone(),
        Some(v) => vec![v.clone()],
        _ => vec![],
    }
}
fn universe(axis: &str) -> Vec<Value> {
    match axis {
        "natures" => Nature::ALL.iter().map(|v| json!(v)).collect(),
        "roles" => NinjaRole::ALL.iter().map(|v| json!(v)).collect(),
        "genders" => Gender::ALL.iter().map(|v| json!(v)).collect(),
        "combat_types" => CombatType::ALL.iter().map(|v| json!(v)).collect(),
        "is_main_character" => vec![json!(false), json!(true)],
        _ => vec![],
    }
}
fn disjoint_coverage(a: &Value, b: &Value) -> bool {
    [
        "natures",
        "roles",
        "genders",
        "combat_types",
        "character_ids",
        "is_main_character",
    ]
    .iter()
    .any(|axis| {
        let av = axis_values(a, axis);
        let bv = axis_values(b, axis);
        !av.is_empty() && !bv.is_empty() && !av.iter().any(|v| bv.contains(v))
    })
}
fn coverage_difference(
    a: &[&ProfileContribution],
    b: &[&ProfileContribution],
) -> CoverageDifference {
    let a = unique(a.iter().map(|c| c.coverage.clone()));
    let b = unique(b.iter().map(|c| c.coverage.clone()));
    let mut axes = vec![];
    if a.len() == 1 && b.len() == 1 {
        for axis in [
            "natures",
            "roles",
            "genders",
            "combat_types",
            "character_ids",
            "character_group_ids",
            "is_main_character",
        ] {
            let av = axis_values(&a[0], axis);
            let bv = axis_values(&b[0], axis);
            if av.is_empty() && bv.is_empty() {
                continue;
            }
            let aa = if av.is_empty() {
                universe(axis)
            } else {
                av.clone()
            };
            let bb = if bv.is_empty() {
                universe(axis)
            } else {
                bv.clone()
            };
            axes.push(CoverageAxis {
                axis: axis.into(),
                shared: aa
                    .iter()
                    .filter(|v| bb.contains(v) || bv.is_empty())
                    .cloned()
                    .chain(
                        bb.iter()
                            .filter(|_| av.is_empty() && aa.is_empty())
                            .cloned(),
                    )
                    .collect(),
                a_only: aa
                    .iter()
                    .filter(|v| !bb.contains(v) && !bv.is_empty())
                    .cloned()
                    .collect(),
                b_only: bb
                    .iter()
                    .filter(|v| !aa.contains(v) && !av.is_empty())
                    .cloned()
                    .collect(),
                a_unrestricted: av.is_empty(),
                b_unrestricted: bv.is_empty(),
            });
        }
    }
    CoverageDifference {
        different: !a.is_empty() && !b.is_empty() && a != b,
        disjoint: !a.is_empty()
            && !b.is_empty()
            && a.iter()
                .all(|av| b.iter().all(|bv| disjoint_coverage(av, bv))),
        a,
        b,
        axes,
    }
}
fn all(s: &Value) -> bool {
    s["selection"] == "ALL" && s["quantity"].is_null() && s["ranking_key"].is_null()
}
fn contains(a: &Value, b: &Value) -> bool {
    if a == b {
        return true;
    }
    all(a)
        && match a["side"].as_str() {
            Some("ALLY") => {
                b["side"] == "SELF" && a["include_self"] == true
                    || b["side"] == "ALLY"
                        && (a["include_self"] == true || b["include_self"] != true)
            }
            Some("ENEMY") => b["side"] == "ENEMY",
            Some("SELF") => b["side"] == "SELF",
            _ => false,
        }
}
fn disjoint_selectors(a: &Value, b: &Value) -> bool {
    (a["side"] == "SELF" && b["side"] == "ALLY" && b["include_self"] != true)
        || (b["side"] == "SELF" && a["side"] == "ALLY" && a["include_self"] != true)
        || disjoint_coverage(a, b)
}
fn coverage_contains(a: &Value, b: &Value) -> bool {
    [
        "natures",
        "roles",
        "genders",
        "combat_types",
        "character_ids",
        "character_group_ids",
        "is_main_character",
    ]
    .iter()
    .all(|axis| {
        let aa = axis_values(a, axis);
        let bb = axis_values(b, axis);
        aa.is_empty() || !bb.is_empty() && bb.iter().all(|v| aa.contains(v))
    })
}
fn eligible_region_possible(r: &Region, c: &Region) -> bool {
    let positive: Vec<_> = r.included.iter().chain(&c.included).collect();
    let mut intersection = serde_json::Map::new();
    for axis in [
        "natures",
        "roles",
        "genders",
        "combat_types",
        "character_ids",
        "is_main_character",
    ] {
        let mut values: Option<Vec<Value>> = None;
        for p in &positive {
            let v = axis_values(p, axis);
            if !v.is_empty() {
                values = Some(match values {
                    None => v,
                    Some(old) => old.into_iter().filter(|x| v.contains(x)).collect(),
                });
            }
        }
        if let Some(v) = values {
            if v.is_empty() {
                return false;
            }
            intersection.insert(
                axis.into(),
                if axis == "is_main_character" {
                    v[0].clone()
                } else {
                    json!(v)
                },
            );
        }
    }
    let intersection = Value::Object(intersection);
    // These dimensions are total on Actor. Several excluded policies can exhaust
    // them together. Optional gender/combat type must retain their unspecified case.
    let mut candidates = vec![intersection];
    for axis in ["roles", "natures", "is_main_character"] {
        if !c.excluded.iter().any(|e| e.get(axis).is_some()) {
            continue;
        }
        candidates = candidates
            .into_iter()
            .flat_map(|region| {
                let mut choices = axis_values(&region, axis);
                if choices.is_empty() {
                    choices = universe(axis);
                }
                choices.into_iter().map(move |choice| {
                    let mut narrowed = region.clone();
                    narrowed[axis] = if axis == "is_main_character" {
                        choice
                    } else {
                        json!([choice])
                    };
                    narrowed
                })
            })
            .collect();
    }
    candidates.iter().any(|candidate| {
        !c.excluded.iter().any(|e| {
            coverage_contains(e, candidate) || positive.iter().any(|p| coverage_contains(e, p))
        })
    })
}
fn related(a: &Value, b: &Value) -> bool {
    contains(a, b) || contains(b, a) || disjoint_selectors(a, b)
}
struct Region {
    included: Vec<Value>,
    excluded: Vec<Value>,
    mask: usize,
}
fn regions(predicates: &[Value], coverage: bool) -> Vec<Region> {
    (1..(1usize << predicates.len()))
        .filter_map(|mask| {
            for (i, a) in predicates.iter().enumerate() {
                for (j, b) in predicates.iter().enumerate() {
                    let ia = mask & (1 << i) != 0;
                    let ib = mask & (1 << j) != 0;
                    if coverage {
                        if ia && ib && disjoint_coverage(a, b) {
                            return None;
                        }
                        if !ia && ib && (a == &json!({}) || a == b) {
                            return None;
                        }
                    } else if (!ia && ib && contains(a, b))
                        || (ia && ib && disjoint_selectors(a, b))
                    {
                        return None;
                    }
                }
            }
            Some(Region {
                mask,
                included: predicates
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, v)| v.clone())
                    .collect(),
                excluded: predicates
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) == 0)
                    .map(|(_, v)| v.clone())
                    .collect(),
            })
        })
        .collect()
}
fn region_has(region: &Region, predicates: &[Value], value: &Value) -> bool {
    predicates
        .iter()
        .position(|v| v == value)
        .is_some_and(|i| region.mask & (1 << i) != 0)
}
fn profile_cell(
    facts: &Facts,
    values: &[&ProfileContribution],
    key: &NumericComparisonKey,
    additive: bool,
) -> Cell {
    let missing_context = values.is_empty()
        && key
            .qualifiers
            .get("opponent")
            .is_some_and(|o| *o != json!(facts.opponent));
    let state = if !facts.evaluable {
        State::Unavailable
    } else if missing_context || values.iter().any(|v| !v.supported) {
        State::Unknown
    } else if values.is_empty() {
        State::Absent
    } else {
        State::Applied
    };
    let value = if state == State::Unavailable || missing_context {
        None
    } else if additive && values.iter().all(|c| c.supported) {
        values.iter().map(|c| c.part.value).sum()
    } else if values.len() == 1 {
        values[0].part.value
    } else {
        None
    };
    Cell {
        state,
        value,
        parts: values.iter().map(|c| c.part.clone()).collect(),
    }
}
pub(super) fn logical_target(selector: &Value, coverage: &Value) -> Option<TargetSelector> {
    let mut target = selector.clone();
    let object = target.as_object_mut()?;
    object.remove("_comparison_choice");
    if let Some(fields) = coverage.as_object() {
        object.extend(fields.clone());
    }
    serde_json::from_value(target).ok()
}
fn self_matches(actor: &Actor, nature: Nature, selector: &Value, coverage: &Value) -> bool {
    let Some(target) = logical_target(selector, coverage) else {
        return false;
    };
    let mut candidate = actor.clone();
    candidate.nature = nature;
    !crate::target_candidates(&target, &candidate, std::slice::from_ref(&candidate)).is_empty()
}
fn self_eligibility(
    facts: &Facts,
    own: &[&ProfileContribution],
    values: &[&ProfileContribution],
    r: &Region,
    c: &Region,
) -> Option<SelfEligibility> {
    let actor = facts.self_actor.as_ref()?;
    let missing_trait = |v: &Value| {
        actor.gender.is_none() && !axis_values(v, "genders").is_empty()
            || actor.combat_type.is_none() && !axis_values(v, "combat_types").is_empty()
    };
    let owns = |s: &Value| own.iter().any(|p| p.selector == *s);
    if !facts.evaluable
        || values
            .iter()
            .any(|v| !v.supported || missing_trait(&v.coverage))
        || c.included.iter().chain(&c.excluded).any(missing_trait)
        || r.included
            .iter()
            .chain(&r.excluded)
            .any(|s| owns(s) && missing_trait(s))
    {
        return Some(SelfEligibility {
            state: SelfEligibilityState::Unknown,
            natures: vec![],
            current_nature: actor.nature,
            current_eligible: false,
            conditions: vec![],
        });
    }
    let self_selector = json!({"side":"SELF","selection":"ALL"});
    let natures: Vec<_> = Nature::ALL
        .iter()
        .copied()
        .filter(|nature| {
            r.included
                .iter()
                .all(|s| (!all(s) && !owns(s)) || self_matches(actor, *nature, s, &json!({})))
                && r.excluded
                    .iter()
                    .all(|s| !all(s) || !self_matches(actor, *nature, s, &json!({})))
                && c.included
                    .iter()
                    .all(|coverage| self_matches(actor, *nature, &self_selector, coverage))
                && c.excluded
                    .iter()
                    .all(|coverage| !self_matches(actor, *nature, &self_selector, coverage))
                && values
                    .iter()
                    .all(|p| self_matches(actor, *nature, &p.selector, &p.coverage))
        })
        .collect();
    let conditions: Vec<_> = r
        .included
        .iter()
        .map(|s| (true, s))
        .chain(r.excluded.iter().map(|s| (false, s)))
        .filter(|(_, s)| {
            !all(s)
                && owns(s)
                && natures
                    .iter()
                    .any(|n| self_matches(actor, *n, s, &json!({})))
        })
        .map(|(selected, selector)| SelfSelectionCondition {
            selected,
            selector: selector.clone(),
        })
        .collect();
    let state = if natures.is_empty() {
        SelfEligibilityState::Impossible
    } else if !conditions.is_empty() {
        SelfEligibilityState::ScenarioDependent
    } else if natures.len() == Nature::ALL.len() {
        SelfEligibilityState::Guaranteed
    } else {
        SelfEligibilityState::Configurable
    };
    Some(SelfEligibility {
        state,
        current_nature: actor.nature,
        current_eligible: natures.contains(&actor.nature),
        natures,
        conditions,
    })
}
/// A single shared Nature assignment per option, across ALL stats and sources. Selection-dependent
/// entries remain potential, never added to the guaranteed contributions or across options.
pub fn self_nature_options(facts: &Facts) -> Vec<SelfNatureOption> {
    let Some(actor) = facts.self_actor.as_ref().filter(|_| facts.evaluable) else {
        return vec![];
    };
    let profiles = contributions(facts);
    Nature::ALL
        .iter()
        .copied()
        .map(|nature| SelfNatureOption {
            nature,
            contributions: profiles
                .iter()
                .filter(|p| p.supported && self_matches(actor, nature, &p.selector, &p.coverage))
                .filter_map(|p| {
                    Some(SelfNatureContribution {
                        key: p.key.clone(),
                        value: p.part.value?,
                        selection_dependent: !all(&p.selector),
                        source: p.part.source.clone(),
                    })
                })
                .collect(),
        })
        .collect()
}
pub(super) fn compare_profiles(a: &Facts, b: &Facts) -> Vec<NumericDifference> {
    let ac = contributions(a);
    let bc = contributions(b);
    let keys = unique(ac.iter().chain(&bc).map(|p| json!(p.key)));
    let mut out = vec![];
    for raw in keys {
        let candidates: Vec<_> = ac
            .iter()
            .chain(&bc)
            .filter(|p| json!(p.key) == raw)
            .collect();
        let key = candidates[0].key.clone();
        let aa: Vec<_> = ac.iter().filter(|p| p.key == key).collect();
        let bb: Vec<_> = bc.iter().filter(|p| p.key == key).collect();
        let coverage = coverage_difference(&aa, &bb);
        let selectors = unique(candidates.iter().map(|p| p.selector.clone()));
        let coverage_policies = unique(candidates.iter().map(|p| p.coverage.clone()));
        let distributions_differ = !aa.is_empty()
            && !bb.is_empty()
            && unique(aa.iter().map(|p| p.selector.clone()))
                != unique(bb.iter().map(|p| p.selector.clone()));
        let heterogeneous_coverage = coverage.a.len() > 1
            || coverage.b.len() > 1
            || coverage.different && distributions_differ;
        let ambiguous_overlap = selectors
            .iter()
            .any(|s| selectors.iter().any(|t| !related(s, t)));
        let additive = key.operation != Operation::MultiplyCurrent
            && key.stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE");
        // Bounded symbolic partitioning, never exponential work on arbitrary imported content.
        let limited = selectors.len()
            + if heterogeneous_coverage {
                coverage_policies.len()
            } else {
                0
            }
            > 8;
        let rs = if limited {
            vec![Region {
                included: vec![],
                excluded: vec![],
                mask: 0,
            }]
        } else {
            regions(&selectors, false)
        };
        let cs = if heterogeneous_coverage && !limited {
            regions(&coverage_policies, true)
        } else {
            vec![Region {
                included: vec![],
                excluded: vec![],
                mask: 0,
            }]
        };
        for r in &rs {
            for c in &cs {
                if heterogeneous_coverage && !limited && !eligible_region_possible(r, c) {
                    continue;
                }
                let selected = |p: &&ProfileContribution| {
                    limited
                        || (region_has(r, &selectors, &p.selector)
                            && (!heterogeneous_coverage
                                || region_has(c, &coverage_policies, &p.coverage)))
                };
                let av: Vec<_> = aa.iter().copied().filter(selected).collect();
                let bv: Vec<_> = bb.iter().copied().filter(selected).collect();
                if av.is_empty() && bv.is_empty() {
                    continue;
                }
                let acell = profile_cell(a, &av, &key, additive && !limited);
                let bcell = profile_cell(b, &bv, &key, additive && !limited);
                let supported = av.iter().chain(&bv).all(|p| p.supported);
                let status = if !a.evaluable || !b.evaluable {
                    Comparability::Unavailable
                } else if !supported
                    || !additive
                    || acell.state == State::Unknown
                    || bcell.state == State::Unknown
                {
                    Comparability::NotComparable
                } else if ambiguous_overlap || limited {
                    Comparability::ScenarioDependent
                } else if distributions_differ {
                    Comparability::DifferentDistribution
                } else if coverage.different {
                    Comparability::DifferentCoverage
                } else {
                    Comparability::Comparable
                };
                let delta = if supported && additive && !limited {
                    acell
                        .value
                        .zip(bcell.value)
                        .map(|(a, b)| if equal(a, b) { 0. } else { b - a })
                } else {
                    None
                };
                let same_amount = if additive {
                    acell
                        .value
                        .zip(bcell.value)
                        .is_some_and(|(a, b)| equal(a, b))
                        || acell.value.is_none()
                            && bcell.value.is_none()
                            && av
                                .iter()
                                .map(|p| p.part.value)
                                .eq(bv.iter().map(|p| p.part.value))
                } else {
                    av.iter()
                        .map(|p| p.part.value)
                        .eq(bv.iter().map(|p| p.part.value))
                };
                let change = if same_amount && !coverage.different && !distributions_differ {
                    Change::Unchanged
                } else if av.is_empty() {
                    Change::Added
                } else if bv.is_empty() {
                    Change::Removed
                } else {
                    Change::Modified
                };
                let self_a = self_eligibility(a, &aa, &av, r, c);
                let self_b = self_eligibility(b, &bb, &bv, r, c);
                let audience = if r.included.iter().any(|s| s["side"] == "SELF") {
                    Audience::SelfOnly
                } else if r.excluded.iter().any(|s| s["side"] == "SELF")
                    || r.included.iter().any(|s| {
                        s["side"] == "ENEMY" || s["side"] == "ALLY" && s["include_self"] != true
                    })
                {
                    Audience::OtherRecipients
                } else {
                    Audience::Team
                };
                let has_defensive_equivalent = candidates
                    .iter()
                    .any(|p| p.part.source["comparison_basis"] == "DEFENSIVE_EQUIVALENT");
                out.push(NumericDifference {
                    key: key.clone(),
                    a: acell,
                    b: bcell,
                    delta,
                    change,
                    reason: if limited {
                        Some("SYMBOLIC_PROJECTION_LIMIT".into())
                    } else if !supported {
                        Some("UNSUPPORTED_PROFILE_MECHANICS".into())
                    } else if !additive {
                        Some("NON_ADDITIVE_CONTRIBUTION".into())
                    } else {
                        None
                    },
                    projection: Some(Projection {
                        status,
                        coverage: coverage.clone(),
                        different_distribution: distributions_differ,
                        included: r
                            .included
                            .iter()
                            .filter(|v| {
                                !r.included
                                    .iter()
                                    .any(|other| *v != other && contains(v, other))
                            })
                            .cloned()
                            .collect(),
                        excluded: r.excluded.clone(),
                        coverage_included: c.included.clone(),
                        coverage_excluded: c.excluded.clone(),
                        label: String::new(),
                        included_labels: vec![],
                        excluded_labels: vec![],
                        self_a,
                        self_b,
                        audience,
                        has_defensive_equivalent,
                    }),
                });
            }
        }
    }
    out
}
