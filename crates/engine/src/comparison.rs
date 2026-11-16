//! Comparison of player-controlled contributions. Never resolves final game statistics.
//! Adapters consume canonical evaluations; this module neither activates effects nor chooses gear.
use crate::{LedgerEntry, equipment_build::BuildSource};
use domain::*;
use serde::Serialize;
use serde_json::{Value, json};
mod adapters;
pub mod formation;
pub mod player;
mod profiles;
pub use adapters::*;
pub use profiles::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Domain {
    Ninja,
    Equipment,
    Accessory,
    Formation,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum State {
    Applied,
    Absent,
    Unknown,
    Unavailable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Change {
    Added,
    Removed,
    Modified,
    Unchanged,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NumericComparisonKey {
    pub recipient: String,
    pub stat_id: StatId,
    pub operation: Operation,
    pub stacking_rule: Option<String>,
    pub cap_policy: Option<CapPolicy>,
    /// Restrictions of the original action and explicit opponent context, never erased by summary.
    pub qualifiers: Value,
}
#[derive(Debug, Clone, Serialize)]
pub struct Part {
    pub value: Option<f64>,
    pub source: Value,
}
#[derive(Debug, Clone, Serialize)]
pub struct NumericFact {
    pub key: NumericComparisonKey,
    pub value: Option<f64>,
    pub parts: Vec<Part>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SemanticFact {
    /// Source lineage permits a changed rule to match across stages. Exact signatures can also
    /// match unrelated sources; occurrences are always consumed one at a time (a multiset).
    pub lineage: String,
    pub label: String,
    pub semantics: Value,
    pub source: Value,
    pub reasons: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Facts {
    pub domain: Domain,
    pub opponent: Option<OpponentScope>,
    pub self_actor: Option<Actor>,
    pub evaluable: bool,
    pub numeric: Vec<NumericFact>,
    pub unknown_stats: Vec<StatId>,
    pub effects: Vec<SemanticFact>,
    pub immunities: Vec<SemanticFact>,
    pub documentation: Vec<SemanticFact>,
    pub components: Vec<SemanticFact>,
    pub bonuses: Vec<SemanticFact>,
    pub profile_contributions: Vec<ProfileContribution>,
}
impl Facts {
    pub fn new(domain: Domain) -> Self {
        Self {
            domain,
            opponent: None,
            self_actor: None,
            evaluable: true,
            numeric: vec![],
            unknown_stats: vec![],
            effects: vec![],
            immunities: vec![],
            documentation: vec![],
            components: vec![],
            bonuses: vec![],
            profile_contributions: vec![],
        }
    }
    pub fn contribute(&mut self, entry: &LedgerEntry, source: Value, qualifiers: Value) {
        let recipient = if self.domain == Domain::Ninja {
            "SELF"
        } else {
            "WEARER"
        };
        self.contribute_to(recipient, entry, source, qualifiers);
    }
    /// Explicit logical/concrete recipient; callers retain original IDs in provenance.
    pub fn contribute_to(
        &mut self,
        recipient: &str,
        entry: &LedgerEntry,
        source: Value,
        qualifiers: Value,
    ) {
        let key = NumericComparisonKey {
            recipient: recipient.into(),
            stat_id: canonical_stat_id(&entry.stat_id.0).into(),
            operation: entry.operation,
            stacking_rule: entry.stacking_rule.clone(),
            cap_policy: entry.cap_policy,
            qualifiers,
        };
        self.contribute_part(
            key,
            Part {
                value: Some(entry.value),
                source,
            },
        );
    }
    fn contribute_part(&mut self, key: NumericComparisonKey, part: Part) {
        let additive = key.operation != Operation::MultiplyCurrent
            && key.stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE")
            && key
                .qualifiers
                .pointer("/action_metadata/ambiguous_action_metadata")
                .is_none();
        if let Some(row) = self.numeric.iter_mut().find(|r| additive && r.key == key) {
            row.value = row.value.zip(part.value).map(|(a, b)| a + b);
            row.parts.push(part);
        } else {
            self.numeric.push(NumericFact {
                key,
                value: part.value,
                parts: vec![part],
            });
        }
    }
    pub fn effect(
        &mut self,
        lineage: String,
        label: String,
        effect: &Effect,
        mut source: Value,
        reasons: Vec<String>,
    ) {
        // Event/conditional magnitudes are facts, never static contributions. Only unresolved
        // static context/support blocks a missing compatible quantity from becoming zero.
        if reasons.iter().any(|r| {
            r.contains("CONTEXT_REQUIRED")
                || r.contains("UNSUPPORTED")
                || r == "CALCULATION_SUPPORT_NONE"
        }) {
            for action in &effect.actions {
                if let EffectAction::ModifyStat { stat_id, .. } = action {
                    let id = canonical_stat_id(&stat_id.0).into();
                    if !self.unknown_stats.contains(&id) {
                        self.unknown_stats.push(id);
                    }
                }
            }
        }
        let mut semantics = serde_json::to_value(effect).expect("Effect serializes");
        let fields = semantics.as_object_mut().unwrap();
        fields.remove("id");
        fields.remove("source_text");
        source["source_text"] = json!(effect.source_text);
        source["effect_id"] = json!(effect.id);
        let contributions = profiles::from_effect(effect, &source, self.opponent);
        if contributions
            .iter()
            .any(|p| p.part.source["comparison_basis"] == "DEFENSIVE_EQUIVALENT")
        {
            source["comparison_dimension"] = json!("stat:control_resistance");
        }
        self.profile_contributions.extend(contributions);
        canonical_sets(&mut semantics);
        self.effects.push(SemanticFact {
            lineage,
            label,
            semantics,
            source,
            reasons,
        });
    }
}
/// Canonicalize only fields whose domain contract denotes a set. Action/condition order and
/// opaque extension arrays remain intact; unfamiliar data can never broaden equivalence.
pub fn canonical_sets(value: &mut Value) {
    if let Some(target) = value.get_mut("target").and_then(Value::as_object_mut) {
        for key in [
            "genders",
            "roles",
            "natures",
            "combat_types",
            "character_ids",
            "character_group_ids",
        ] {
            if let Some(values) = target.get_mut(key).and_then(Value::as_array_mut) {
                values.sort_by_key(Value::to_string);
                values.dedup();
            }
        }
    }
}
pub fn action_qualifiers(entry: &LedgerEntry, effects: &[Effect]) -> Value {
    let candidates: Vec<_> = effects
        .iter()
        .filter(|e| Some(&e.id) == entry.source_effect_id.as_ref())
        .flat_map(|e| &e.actions)
        .filter_map(|a| match a {
            EffectAction::ModifyStat {
                stat_id,
                operation,
                value,
                extra,
                ..
            } if canonical_stat_id(&stat_id.0) == entry.stat_id.0
                && *operation == entry.operation
                && *value == entry.value =>
            {
                Some(json!(extra))
            }
            _ => None,
        })
        .collect();
    if candidates.iter().all(|v| v == &json!({})) {
        json!({})
    } else if candidates.windows(2).all(|w| w[0] == w[1]) {
        candidates.first().cloned().unwrap_or(json!({}))
    } else {
        json!({"ambiguous_action_metadata": candidates})
    }
}
pub fn gear_lineage(origin: &str, source: &BuildSource, index: usize) -> String {
    format!(
        "{origin}/{}/{:?}/{:?}/{}",
        source.set_id, source.threshold, source.pair, index
    )
}
#[derive(Debug, Clone, Serialize)]
pub struct Cell {
    pub state: State,
    pub value: Option<f64>,
    pub parts: Vec<Part>,
}
#[derive(Debug, Clone, Serialize)]
pub struct NumericDifference {
    pub key: NumericComparisonKey,
    pub a: Cell,
    pub b: Cell,
    pub delta: Option<f64>,
    pub change: Change,
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projection: Option<Projection>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SemanticDifference {
    pub change: Change,
    pub a: Option<SemanticFact>,
    pub b: Option<SemanticFact>,
    pub changed_fields: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Differences {
    pub numeric: Vec<NumericDifference>,
    /// Symbolic contribution policies by eligible recipient, separate from the received ledger.
    pub profiles: Vec<NumericDifference>,
    pub effects: Vec<SemanticDifference>,
    pub immunities: Vec<SemanticDifference>,
    pub documentation: Vec<SemanticDifference>,
    pub components: Vec<SemanticDifference>,
    pub bonuses: Vec<SemanticDifference>,
}
fn cell(facts: &Facts, fact: Option<&NumericFact>, key: &NumericComparisonKey) -> Cell {
    let state = if !facts.evaluable {
        State::Unavailable
    } else if key
        .qualifiers
        .pointer("/action_metadata/ambiguous_action_metadata")
        .is_some()
    {
        State::Unknown
    } else if fact.is_some_and(|f| f.value.is_none()) {
        State::Unknown
    } else if fact.is_some() {
        State::Applied
    } else if facts.unknown_stats.contains(&key.stat_id)
        || key
            .qualifiers
            .get("opponent")
            .is_some_and(|o| *o != json!(facts.opponent))
    {
        State::Unknown
    } else {
        State::Absent
    };
    Cell {
        state,
        value: match state {
            State::Applied => fact.and_then(|f| f.value),
            State::Absent => Some(0.0),
            _ => None,
        },
        parts: fact.map(|f| f.parts.clone()).unwrap_or_default(),
    }
}
fn equal(a: f64, b: f64) -> bool {
    // Tolerate accumulation noise, without erasing whole-unit differences on large flat totals.
    (a - b).abs() <= (64.0 * f64::EPSILON * a.abs().max(b.abs())).max(1e-9)
}
fn equal_amount(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => equal(x, y),
        (None, None) => true,
        _ => false,
    }
}
pub fn diff(a: &Facts, b: &Facts) -> Result<Differences, crate::EvaluationError> {
    if a.domain != b.domain {
        return Err(crate::EvaluationError(
            "INCOMPATIBLE_COMPARISON_DOMAINS".into(),
        ));
    }
    let mut used = vec![false; b.numeric.len()];
    let mut numeric = vec![];
    let mut pair = |af: Option<&NumericFact>, bf: Option<&NumericFact>| {
        let key = &af.or(bf).unwrap().key;
        let ac = cell(a, af, key);
        let bc = cell(b, bf, key);
        let additive = key.operation != Operation::MultiplyCurrent
            && key.stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE");
        let delta = if additive {
            ac.value
                .zip(bc.value)
                .map(|(x, y)| if equal(x, y) { 0.0 } else { y - x })
        } else {
            None
        };
        let change = match (af, bf) {
            (Some(x), Some(y)) if equal_amount(x.value, y.value) => Change::Unchanged,
            (Some(_), Some(_)) => Change::Modified,
            (None, Some(_)) => Change::Added,
            _ => Change::Removed,
        };
        let reason = if !additive {
            Some("NON_ADDITIVE_CONTRIBUTION".into())
        } else if delta.is_none() {
            Some("INCOMPLETE_INFORMATION_OR_CONTEXT".into())
        } else {
            None
        };
        numeric.push(NumericDifference {
            key: key.clone(),
            a: ac,
            b: bc,
            delta,
            change,
            reason,
            projection: None,
        });
    };
    for af in &a.numeric {
        let matched = b
            .numeric
            .iter()
            .enumerate()
            .find(|(i, bf)| !used[*i] && af.key == bf.key);
        if let Some((i, bf)) = matched {
            used[i] = true;
            pair(Some(af), Some(bf));
        } else {
            pair(Some(af), None);
        }
    }
    for (i, bf) in b.numeric.iter().enumerate() {
        if !used[i] {
            pair(None, Some(bf));
        }
    }
    Ok(Differences {
        numeric,
        // Formation already resolves its Package policies and concrete recipients from one
        // registry. Never reinterpret received facts as a second emitted Ninja profile.
        profiles: if a.domain == Domain::Formation {
            vec![]
        } else {
            profiles::compare_profiles(a, b)
        },
        effects: semantic_diff(&a.effects, &b.effects, true),
        immunities: semantic_diff(&a.immunities, &b.immunities, true),
        documentation: semantic_diff(&a.documentation, &b.documentation, true),
        components: semantic_diff(&a.components, &b.components, false),
        bonuses: semantic_diff(&a.bonuses, &b.bonuses, false),
    })
}
fn fields(a: &Value, b: &Value, path: &str, out: &mut Vec<String>) {
    if a == b {
        return;
    }
    if let (Some(ao), Some(bo)) = (a.as_object(), b.as_object()) {
        let mut keys: Vec<_> = ao.keys().chain(bo.keys()).collect();
        keys.sort();
        keys.dedup();
        for k in keys {
            fields(
                ao.get(k).unwrap_or(&Value::Null),
                bo.get(k).unwrap_or(&Value::Null),
                &if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                },
                out,
            );
        }
    } else {
        out.push(path.into());
    }
}
pub fn semantic_diff(
    a: &[SemanticFact],
    b: &[SemanticFact],
    cross_source: bool,
) -> Vec<SemanticDifference> {
    let mut matches = vec![None; a.len()];
    let mut used = vec![false; b.len()];
    // Exact rules first, including reordered occurrences; then a unique occurrence in the same
    // source unit. Catalogue effect IDs often change between recorded progression variants.
    for (i, af) in a.iter().enumerate() {
        if let Some((j, _)) = b
            .iter()
            .enumerate()
            .find(|(j, bf)| !used[*j] && bf.lineage == af.lineage && bf.semantics == af.semantics)
        {
            matches[i] = Some(j);
            used[j] = true;
        }
    }
    if cross_source {
        for (i, af) in a.iter().enumerate() {
            if matches[i].is_none()
                && let Some((j, _)) = b
                    .iter()
                    .enumerate()
                    .find(|(j, bf)| !used[*j] && bf.semantics == af.semantics)
            {
                matches[i] = Some(j);
                used[j] = true;
            }
        }
    }
    for (i, af) in a.iter().enumerate() {
        if matches[i].is_some() {
            continue;
        }
        let aa = a.iter().filter(|f| f.lineage == af.lineage).count();
        let candidates: Vec<_> = b
            .iter()
            .enumerate()
            .filter(|(j, bf)| !used[*j] && bf.lineage == af.lineage)
            .collect();
        if aa == 1 && candidates.len() == 1 {
            let j = candidates[0].0;
            matches[i] = Some(j);
            used[j] = true;
        }
    }
    let mut out = vec![];
    for (i, af) in a.iter().enumerate() {
        let bf = matches[i].map(|j| &b[j]);
        let mut changed_fields = vec![];
        if let Some(bf) = bf {
            fields(&af.semantics, &bf.semantics, "", &mut changed_fields);
            if af.reasons != bf.reasons {
                changed_fields.push("evaluation_context".into());
            }
        }
        let change = match bf {
            None => Change::Removed,
            Some(_) if changed_fields.is_empty() => Change::Unchanged,
            Some(_) => Change::Modified,
        };
        out.push(SemanticDifference {
            change,
            a: Some(af.clone()),
            b: bf.cloned(),
            changed_fields,
        });
    }
    for (j, bf) in b.iter().enumerate() {
        if !used[j] {
            out.push(SemanticDifference {
                change: Change::Added,
                a: None,
                b: Some(bf.clone()),
                changed_fields: vec![],
            });
        }
    }
    out
}
