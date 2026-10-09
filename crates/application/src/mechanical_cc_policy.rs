//! Versioned declarative CC policies. Python is a test oracle, never a runtime dependency.
//! Feature adapters read Rust's existing serialized evidence; scores are not success chances.
use engine::strategic::{Band, quantile};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const APPLICATION_POLICY: &str = "cc-application-B-v6-20261009";
pub const BOOST_POLICY: &str = "cc-boost-unified-B-v8-20261009";
const EPS: f64 = 1e-9;
const BOUNDS: [f64; 4] = [0.35, 0.60, 0.80, 0.93];
const APP_WEIGHTS: [(&str, f64); 7] = [
    ("persistence", 0.28),
    ("rate", 0.24),
    ("attempts", 0.18),
    ("coverage", 0.15),
    ("initiative", 0.10),
    ("duration", 0.02),
    ("complement", 0.03),
];
const BOOST_WEIGHTS: [(&str, f64); 3] = [
    ("magnitude", 0.65),
    ("coverage", 0.25),
    ("availability", 0.10),
];
const ROLES: [&str; 3] = ["SUPPORT", "ASSAULTER", "VANGUARD"];
const GENDERS: [&str; 2] = ["MALE", "FEMALE"];
const NATURES: [&str; 6] = ["NONE", "FIRE", "WATER", "WIND", "EARTH", "THUNDER"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CcFeature {
    pub id: String,
    pub name: String,
    pub source_nature: String,
    pub role: String,
    pub values: BTreeMap<String, Option<f64>>,
    pub scope_shares: [f64; 3],
    pub extra_scope_shares: [f64; 3],
    pub evidence: Value,
}
#[derive(Debug, Clone, Serialize)]
pub struct CcStatistics {
    pub n: usize,
    pub values: Vec<f64>,
    pub median: f64,
    pub q1: f64,
    pub q3: f64,
    pub iqr: f64,
}
impl CcStatistics {
    fn new(mut values: Vec<f64>) -> Self {
        values.sort_by(f64::total_cmp);
        let (q1, median, q3) = if values.is_empty() {
            (0., 0., 0.)
        } else {
            (
                quantile(&values, 0.25),
                quantile(&values, 0.5),
                quantile(&values, 0.75),
            )
        };
        Self {
            n: values.len(),
            values,
            median,
            q1,
            q3,
            iqr: q3 - q1,
        }
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct CcAssessment {
    pub policy: String,
    pub score: f64,
    pub band: Band,
    pub percentile: f64,
    pub tail_percentile: f64,
    pub boundary_distance: f64,
    pub confidence: String,
    pub components: BTreeMap<String, f64>,
    pub contributions: BTreeMap<String, f64>,
    pub effective_weights: BTreeMap<String, f64>,
    pub reference_n: usize,
    pub reference_stage: String,
    pub reference_components: BTreeMap<String, CcStatistics>,
    pub reference_scores: CcStatistics,
    pub stability_percentile: f64,
    pub witness: CcFeature,
}
#[derive(Debug, Clone)]
pub struct CcReference {
    boost: bool,
    refs: BTreeMap<String, Vec<f64>>,
    scores: Vec<f64>,
    leave_out: Vec<Vec<f64>>,
}
fn number(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.)
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn array(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn value(w: &CcFeature, k: &str) -> Option<f64> {
    w.values.get(k).copied().flatten()
}
fn midrank(x: f64, v: &[f64]) -> f64 {
    if v.is_empty() {
        return 0.5;
    }
    (v.iter().filter(|y| **y < x - EPS).count() as f64
        + 0.5 * v.iter().filter(|y| (**y - x).abs() <= EPS).count() as f64)
        / v.len() as f64
}
fn kernel(x: f64, v: &[f64], h: f64) -> f64 {
    if h <= EPS {
        return midrank(x, v);
    }
    v.iter()
        .map(|y| (0.5 + (x - y) / (2. * h)).clamp(0., 1.))
        .sum::<f64>()
        / v.len() as f64
}
fn norm(x: Option<f64>, v: &[f64], categorical: bool) -> f64 {
    let Some(x) = x else {
        return 0.5;
    };
    let p = CcStatistics::new(v.to_vec());
    if v.is_empty()
        || v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - v.iter().copied().fold(f64::INFINITY, f64::min)
            <= EPS
    {
        return 0.5;
    }
    let scale = if p.median > EPS {
        p.median
    } else {
        CcStatistics::new(v.iter().copied().filter(|x| *x > EPS).collect()).median
    };
    let q = if categorical {
        midrank(x, v)
    } else {
        kernel(x, v, 0.05 * scale)
    };
    let r = (v.len() as f64 * q + 1.5) / (v.len() as f64 + 3.);
    if categorical || p.median <= EPS {
        return r;
    }
    let r = 0.5 + p.iqr / (p.iqr + 0.05 * p.median.abs()) * (r - 0.5);
    0.7 * r + 0.3 * x / (x + p.median)
}
fn stability(score: f64, v: &[f64]) -> f64 {
    if v.is_empty() {
        return 0.5;
    }
    if v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        - v.iter().copied().fold(f64::INFINITY, f64::min)
        <= EPS
    {
        return 1.;
    }
    (v.len() as f64 * midrank(score, v) + 1.5) / (v.len() as f64 + 3.)
}
impl CcReference {
    pub fn new(rows: &[CcFeature], boost: bool) -> Self {
        let mut caps: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
        for row in rows {
            for (k, v) in &row.values {
                if let Some(v) = v {
                    caps.entry(k.clone())
                        .or_default()
                        .entry(row.id.clone())
                        .and_modify(|x| *x = x.max(*v))
                        .or_insert(*v);
                }
            }
            if let Some(v) = value(row, "growth") {
                caps.entry(format!("role_growth:{}", row.role))
                    .or_default()
                    .insert(row.id.clone(), v);
            }
        }
        let mut result = Self {
            boost,
            refs: caps
                .into_iter()
                .map(|(k, v)| (k, v.into_values().collect()))
                .collect(),
            scores: vec![],
            leave_out: vec![],
        };
        result.scores = result.selected_scores(rows, None);
        let blocks = if boost {
            vec!["magnitude", "coverage", "availability"]
        } else {
            vec!["persistence", "rate", "attempts", "coverage", "initiative"]
        };
        result.leave_out = blocks
            .iter()
            .map(|block| result.selected_scores(rows, Some(block)))
            .collect();
        result
    }
    fn normalized(&self, w: &CcFeature, key: &str, category: bool) -> f64 {
        norm(
            value(w, key),
            self.refs.get(key).map(Vec::as_slice).unwrap_or(&[]),
            category,
        )
    }
    fn components(&self, w: &CcFeature) -> BTreeMap<String, f64> {
        if self.boost {
            return BTreeMap::from([
                ("magnitude".into(), self.normalized(w, "magnitude", false)),
                (
                    "coverage".into(),
                    0.5 * self.normalized(w, "eligible_fraction", false)
                        + 0.25 * self.normalized(w, "predicate_breadth", false)
                        + 0.125 * self.normalized(w, "selection_extent", true)
                        + 0.125 * value(w, "target_exists").unwrap_or(0.),
                ),
                (
                    "availability".into(),
                    value(w, "availability").unwrap_or(0.),
                ),
            ]);
        }
        let role_key = format!("role_growth:{}", w.role);
        let peers = self.refs.get(&role_key).map(Vec::as_slice).unwrap_or(&[]);
        let growth = if peers.len() <= 3 {
            0.5
        } else {
            norm(value(w, "growth"), peers, false)
        };
        let coverage = |shares: [f64; 3]| {
            shares
                .iter()
                .enumerate()
                .map(|(k, s)| {
                    s * norm(
                        Some(k as f64),
                        self.refs.get("coverage").map(Vec::as_slice).unwrap_or(&[]),
                        true,
                    )
                })
                .sum::<f64>()
        };
        let mass = value(w, "complement_mass").unwrap_or(0.);
        let positive: Vec<_> = self
            .refs
            .get("complement_mass")
            .into_iter()
            .flatten()
            .copied()
            .filter(|x| *x > 0.)
            .collect();
        let median = if positive.is_empty() {
            1.
        } else {
            CcStatistics::new(positive).median
        };
        let mut out = BTreeMap::from([
            ("persistence".into(), value(w, "persistence").unwrap_or(0.)),
            ("attempts".into(), self.normalized(w, "attempts", false)),
            ("coverage".into(), coverage(w.scope_shares)),
            (
                "initiative".into(),
                0.4 * growth
                    + 0.2 * f64::from(w.role == "SUPPORT")
                    + 0.3 * self.normalized(w, "speed_bonus", false)
                    + 0.1 * self.normalized(w, "agility_bonus", false),
            ),
            ("duration".into(), self.normalized(w, "duration", false)),
            (
                "complement".into(),
                mass / (mass + median)
                    * (0.7 * value(w, "extra_persistence").unwrap_or(0.)
                        + 0.3 * coverage(w.extra_scope_shares)),
            ),
        ]);
        if value(w, "rate").is_some() {
            out.insert("rate".into(), self.normalized(w, "rate", false));
        }
        out
    }
    fn score_components(
        &self,
        comp: &BTreeMap<String, f64>,
        omit: Option<&str>,
    ) -> (f64, BTreeMap<String, f64>, BTreeMap<String, f64>) {
        let weights = if self.boost {
            BOOST_WEIGHTS.as_slice()
        } else {
            APP_WEIGHTS.as_slice()
        };
        let duration_constant = self
            .refs
            .get("duration")
            .is_none_or(|v| v.is_empty() || v.iter().all(|x| *x == v[0]));
        let active: Vec<_> = weights
            .iter()
            .filter(|(k, _)| {
                comp.contains_key(*k)
                    && Some(*k) != omit
                    && (self.boost || *k != "duration" || !duration_constant)
            })
            .collect();
        let sum = active.iter().map(|(_, v)| v).sum::<f64>();
        let effective: BTreeMap<_, _> = active
            .iter()
            .map(|(k, v)| ((*k).to_string(), v / sum))
            .collect();
        let parts: BTreeMap<_, _> = effective
            .iter()
            .map(|(k, v)| (k.clone(), 100. * v * comp[k]))
            .collect();
        (parts.values().sum(), effective, parts)
    }
    fn selected_scores(&self, rows: &[CcFeature], omit: Option<&str>) -> Vec<f64> {
        let mut scores: BTreeMap<String, f64> = BTreeMap::new();
        for row in rows {
            let s = self.score_components(&self.components(row), omit).0;
            scores
                .entry(row.id.clone())
                .and_modify(|x| {
                    if s > *x + EPS {
                        *x = s;
                    }
                })
                .or_insert(s);
        }
        scores.into_values().collect()
    }
    pub fn assess(&self, rows: &[CcFeature]) -> Option<CcAssessment> {
        let parts: Vec<_> = rows.iter().map(|w| self.components(w)).collect();
        let mut chosen = None;
        for (i, comp) in parts.iter().enumerate() {
            let s = self.score_components(comp, None).0;
            if chosen.is_none_or(|(_, best): (usize, f64)| s > best + EPS) {
                chosen = Some((i, s));
            }
        }
        let (i, score) = chosen?;
        let w = &rows[i];
        let components = parts[i].clone();
        let (_, effective_weights, contributions) = self.score_components(&components, None);
        let blocks = if self.boost {
            vec!["magnitude", "coverage", "availability"]
        } else {
            vec!["persistence", "rate", "attempts", "coverage", "initiative"]
        };
        // Coherent frontier reselects on each leave-one-block-out evaluation.
        let stable = blocks
            .iter()
            .zip(&self.leave_out)
            .map(|(b, p)| {
                let s = parts
                    .iter()
                    .map(|r| self.score_components(r, Some(b)).0)
                    .fold(f64::NEG_INFINITY, f64::max);
                stability(s, p)
            })
            .fold(1., f64::min);
        let p = CcStatistics::new(self.scores.clone());
        let q = if self.boost {
            kernel(score, &self.scores, 0.01 * p.median.abs())
        } else {
            midrank(score, &self.scores)
        };
        let tail = (p.n as f64 * q + 1.5) / (p.n as f64 + 3.);
        let contrast = if p.iqr + p.median.abs() > EPS {
            p.iqr / (p.iqr + 0.01 * p.median.abs())
        } else {
            0.
        };
        let percentile = 0.5 + contrast * (tail - 0.5);
        let robust = p.iqr > EPS && score > p.q3 + 1.5 * p.iqr + EPS;
        let exceptional = tail >= 0.93 - EPS
            && robust
            && score - p.q3 > 0.01 * p.median.abs() + EPS
            && stable >= 0.80 - EPS;
        let rank = BOUNDS.iter().filter(|b| percentile >= **b - EPS).count();
        let (band, confidence) = if p.n <= 3 {
            (Band::None, "SMALL_POOL")
        } else if p.values.last().unwrap() - p.values.first().unwrap() <= EPS {
            (Band::Moderate, "ALL_TIED")
        } else {
            let mut rank = rank;
            if rank == 4 && !exceptional {
                rank = 3;
            }
            if rank >= 3 && stable < 0.60 - EPS {
                rank = 2;
            }
            if exceptional {
                rank = 4;
            }
            (
                [
                    Band::Minor,
                    Band::Moderate,
                    Band::High,
                    Band::VeryHigh,
                    Band::Exceptional,
                ][rank],
                "SCORED",
            )
        };
        Some(CcAssessment {
            policy: if self.boost {
                BOOST_POLICY
            } else {
                APPLICATION_POLICY
            }
            .into(),
            score,
            band,
            percentile,
            tail_percentile: tail,
            boundary_distance: BOUNDS
                .iter()
                .map(|b| (percentile - b).abs())
                .fold(1., f64::min),
            confidence: confidence.into(),
            components,
            contributions,
            effective_weights,
            reference_n: p.n,
            reference_stage: "MAX".into(),
            reference_components: self
                .refs
                .iter()
                .map(|(k, v)| (k.clone(), CcStatistics::new(v.clone())))
                .collect(),
            reference_scores: p,
            stability_percentile: stable,
            witness: w.clone(),
        })
    }
}

fn restricted(t: &Value) -> bool {
    [
        "roles",
        "genders",
        "natures",
        "combat_types",
        "character_ids",
        "character_group_ids",
    ]
    .iter()
    .any(|k| !array(&t[*k]).is_empty())
}
fn unknown(t: &Value) -> bool {
    ["combat_types", "character_ids", "character_group_ids"]
        .iter()
        .any(|k| !array(&t[*k]).is_empty())
        || !t["is_main_character"].is_null()
}
fn scope(t: &Value) -> usize {
    if text(t, "selection") == "ALL" {
        if restricted(t) { 1 } else { 2 }
    } else if number(t, "quantity") > 1. {
        1
    } else {
        0
    }
}
fn compatible(t: &Value, e: &Value) -> bool {
    ["roles", "genders", "natures"]
        .iter()
        .all(|k| e.get(*k).is_none() || array(&t[*k]).is_empty() || array(&t[*k]).contains(&e[*k]))
}
fn branches(a: &Value) -> Option<f64> {
    if a["attempt"]["choice"].is_null() {
        return Some(1.);
    }
    let g = &a["choice_group"];
    if text(g, "relation") != "INDEPENDENT" || text(g, "scope") != "PER_ACTIVATION" {
        return None;
    }
    let alts = array(&g["alternatives"]);
    if (alts.iter().map(|x| number(x, "weight")).sum::<f64>() - 100.).abs() > EPS {
        return None;
    }
    alts.iter()
        .find(|x| x["id"] == a["attempt"]["choice"]["alternative_id"])
        .map(|x| number(x, "weight") / 100.)
}
fn proc_mass(a: &Value) -> Option<f64> {
    let av = &a["atom"]["availability"];
    if av["chance"].is_null() {
        Some(1.)
    } else if text(av, "chance_scope") == "PER_ACTIVATION" {
        Some(number(av, "chance") / 100.)
    } else {
        None
    }
}
fn effect(a: &Value) -> String {
    text(&a["atom"]["provenance"], "effect_id").into()
}
fn mode(a: &Value) -> &str {
    text(&a["attempt"]["application"], "type")
}
fn slots(apps: &[Value]) -> Option<Vec<Vec<Value>>> {
    let mut groups: Vec<(String, Vec<Value>)> = vec![];
    let mut seen = BTreeSet::new();
    for a in apps {
        if !seen.insert(effect(a)) || branches(a).is_none() || proc_mass(a).is_none() {
            return None;
        }
        let key = a["attempt"]["choice"]["group_id"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| effect(a));
        if let Some((_, g)) = groups.iter_mut().find(|(k, _)| *k == key) {
            g.push(a.clone());
        } else {
            groups.push((key, vec![a.clone()]));
        }
    }
    if groups.iter().any(|(_, g)| {
        !matches!(mode(&g[0]), "DIRECT" | "RATE_BASED") || g.iter().any(|a| mode(a) != mode(&g[0]))
    }) {
        return None;
    }
    Some(groups.into_iter().map(|(_, g)| g).collect())
}
fn subsets(groups: &[Vec<Value>], empty: bool) -> Vec<Vec<Value>> {
    if groups.len() > 12 {
        return vec![];
    } // Retain unknown frontier complexity, never truncate a branch.
    (usize::from(!empty)..(1usize << groups.len()))
        .map(|mask| {
            groups
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .flat_map(|(_, g)| g.clone())
                .collect()
        })
        .collect()
}
fn enemy_classes(apps: &[Value], full: bool) -> Vec<Value> {
    let mut rows = vec![json!({})];
    for (k, domain) in [
        ("roles", ROLES.as_slice()),
        ("genders", GENDERS.as_slice()),
        ("natures", NATURES.as_slice()),
    ] {
        if full || apps.iter().any(|a| !array(&a["target"][k]).is_empty()) {
            let mut values: Vec<Value> = domain.iter().map(|s| json!(s)).collect();
            if full && k == "genders" {
                values.push(Value::Null);
            }
            rows = rows
                .into_iter()
                .flat_map(|r| {
                    values.iter().map(move |v| {
                        let mut r = r.clone();
                        r[k] = v.clone();
                        r
                    })
                })
                .collect();
        }
    }
    rows
}
fn app_vector(
    entity: &Value,
    ctx: &Value,
    ability: &str,
    variant: &str,
    apps: &[Value],
    enemy: Value,
) -> Option<CcFeature> {
    let selected: Vec<_> = apps
        .iter()
        .filter(|a| compatible(&a["target"], &enemy))
        .cloned()
        .collect();
    if selected.is_empty() {
        return None;
    }
    let mass: Vec<_> = selected
        .iter()
        .map(|a| Some(branches(a)? * proc_mass(a)?))
        .collect::<Option<_>>()?;
    let n: f64 = mass.iter().sum();
    if n <= EPS {
        return None;
    }
    let mean = |f: &dyn Fn(&Value) -> Option<f64>| -> Option<f64> {
        let v = selected.iter().map(f).collect::<Option<Vec<_>>>()?;
        Some(v.iter().zip(&mass).map(|(x, q)| x * q).sum::<f64>() / n)
    };
    let rate = if mode(&selected[0]) == "RATE_BASED" {
        mean(&|a| {
            array(&ctx["own_rates"])
                .iter()
                .find(|r| {
                    r["effect_id"] == a["atom"]["provenance"]["effect_id"]
                        && r["action_index"] == a["atom"]["provenance"]["action_index"]
                })
                .map(|r| number(r, "nominal_points"))
        })
    } else {
        None
    };
    let shares = std::array::from_fn(|k| {
        selected
            .iter()
            .zip(&mass)
            .filter(|(a, _)| scope(&a["target"]) == k)
            .map(|(_, q)| q)
            .sum::<f64>()
            / n
    });
    let mut ag = 0.;
    let mut speed = 0.;
    let mut seen = BTreeSet::new();
    for c in array(&ctx["application"]["opening_modifiers"]) {
        let a = &c["atom"];
        if c["opening"] != true
            || text(c, "compatibility") != "APPLICABLE"
            || text(&a["signal"], "operation") != "ADD_PERCENT_POINTS"
            || !seen.insert(format!(
                "{}:{}",
                text(&a["provenance"], "effect_id"),
                a["provenance"]["action_index"]
            ))
        {
            continue;
        }
        match text(&a["signal"], "stat_id") {
            "stat:agility" => ag += number(a, "value"),
            "stat:speed" => speed += number(a, "value"),
            _ => {}
        }
    }
    Some(CcFeature {
        id: text(entity, "id").into(),
        name: text(entity, "name").into(),
        source_nature: text(ctx, "source_nature").into(),
        role: text(&ctx["application"], "role").into(),
        values: BTreeMap::from([
            (
                "persistence".into(),
                mean(&|a| Some(f64::from(text(a, "removal_policy") == "UNCLEANSABLE"))),
            ),
            ("rate".into(), rate),
            ("attempts".into(), Some(n)),
            (
                "coverage".into(),
                Some(selected.iter().map(|a| scope(&a["target"])).max()? as f64),
            ),
            ("duration".into(), mean(&|a| a["duration_rounds"].as_f64())),
            (
                "growth".into(),
                ctx["application"]["agility"]["growth"].as_f64(),
            ),
            ("agility_bonus".into(), Some(ag)),
            ("speed_bonus".into(), Some(speed)),
            ("complement_mass".into(), Some(0.)),
            ("extra_persistence".into(), Some(0.)),
        ]),
        scope_shares: shares,
        extra_scope_shares: [0.; 3],
        evidence: json!({"ability":ability,"variant":variant,"mode":mode(&selected[0]),"enemy":enemy,"primary":selected,"global_floor":false,"complements":[]}),
    })
}
/// Preserves complete OR slots and evaluates homogeneous primary/complement frontiers.
pub fn application_features(entity: &Value, ctx: &Value) -> Vec<CcFeature> {
    let mut abilities: Vec<((String, String), Vec<Value>)> = vec![];
    for a in array(&ctx["application"]["applications"]) {
        let ab = &a["atom"]["unit"]["ability"];
        let key = (
            ab["skill_id"]
                .as_str()
                .unwrap_or(text(ab, "kind"))
                .to_string(),
            text(&a["attempt"], "variant").to_string(),
        );
        if let Some((_, v)) = abilities.iter_mut().find(|(k, _)| *k == key) {
            v.push(a.clone());
        } else {
            abilities.push((key, vec![a.clone()]));
        }
    }
    let mut out = vec![];
    for ((ability, variant), apps) in abilities {
        let Some(groups) = slots(&apps) else {
            continue;
        };
        for mechanism in ["RATE_BASED", "DIRECT"] {
            let homogeneous: Vec<_> = groups
                .iter()
                .filter(|g| mode(&g[0]) == mechanism)
                .cloned()
                .collect();
            for primary in subsets(&homogeneous, false) {
                let mut rows = vec![];
                let full = enemy_classes(&primary, true);
                let global = full.iter().all(|e| {
                    groups_for(&primary).iter().any(|g| {
                        g.iter().all(|a| {
                            text(&a["target"], "selection") == "ALL"
                                && !unknown(&a["target"])
                                && proc_mass(a).is_some_and(|x| x >= 1. - EPS)
                                && compatible(&a["target"], e)
                        })
                    })
                });
                if global {
                    let vectors: Vec<_> = full
                        .into_iter()
                        .filter_map(|e| app_vector(entity, ctx, &ability, &variant, &primary, e))
                        .collect();
                    if let Some(mut w) = vectors.first().cloned() {
                        for k in ["persistence", "rate", "attempts", "duration"] {
                            w.values.insert(
                                k.into(),
                                vectors
                                    .iter()
                                    .map(|v| value(v, k))
                                    .collect::<Option<Vec<_>>>()
                                    .and_then(|v| v.into_iter().min_by(f64::total_cmp)),
                            );
                        }
                        let n = value(&w, "attempts").unwrap_or(1.);
                        let share = vectors
                            .iter()
                            .map(|v| {
                                array(&v.evidence["primary"])
                                    .iter()
                                    .filter(|a| text(&a["target"], "selection") == "ALL")
                                    .map(|a| branches(a).unwrap_or(0.) * proc_mass(a).unwrap_or(0.))
                                    .sum::<f64>()
                            })
                            .fold(f64::INFINITY, f64::min)
                            / n;
                        let limited = vectors
                            .iter()
                            .map(|v| v.scope_shares[0])
                            .fold(1., f64::min)
                            .min(1. - share);
                        w.scope_shares = [limited, (1. - share - limited).max(0.), share];
                        w.values.insert("coverage".into(), Some(2.));
                        w.evidence["enemy"] = json!({});
                        w.evidence["global_floor"] = json!(true);
                        w.evidence["primary"] = json!(primary);
                        rows.push(w);
                    }
                }
                let mut seen = BTreeSet::new();
                for e in enemy_classes(&apps, false) {
                    if let Some(w) = app_vector(entity, ctx, &ability, &variant, &primary, e) {
                        let sig: Vec<_> =
                            array(&w.evidence["primary"]).iter().map(effect).collect();
                        if seen.insert(sig) {
                            rows.push(w);
                        }
                    }
                }
                let remaining: Vec<_> = groups
                    .iter()
                    .filter(|g| !primary.iter().any(|a| effect(a) == effect(&g[0])))
                    .cloned()
                    .collect();
                for w in rows {
                    for extras in subsets(&remaining, true) {
                        let mut w = w.clone();
                        let extras: Vec<_> = extras
                            .into_iter()
                            .filter(|a| {
                                compatible(&a["target"], &w.evidence["enemy"])
                                    && (w.evidence["global_floor"] != true
                                        || !restricted(&a["target"]))
                            })
                            .collect();
                        let mass: Vec<_> = extras
                            .iter()
                            .map(|a| branches(a).unwrap_or(0.) * proc_mass(a).unwrap_or(0.))
                            .collect();
                        let n = mass.iter().sum::<f64>();
                        w.values.insert("complement_mass".into(), Some(n));
                        w.values.insert(
                            "extra_persistence".into(),
                            Some(if n > 0. {
                                extras
                                    .iter()
                                    .zip(&mass)
                                    .filter(|(a, _)| text(a, "removal_policy") == "UNCLEANSABLE")
                                    .map(|(_, q)| q)
                                    .sum::<f64>()
                                    / n
                            } else {
                                0.
                            }),
                        );
                        w.extra_scope_shares = std::array::from_fn(|k| {
                            if n > 0. {
                                extras
                                    .iter()
                                    .zip(&mass)
                                    .filter(|(a, _)| scope(&a["target"]) == k)
                                    .map(|(_, q)| q)
                                    .sum::<f64>()
                                    / n
                            } else {
                                0.
                            }
                        });
                        w.evidence["complements"] = json!(extras);
                        // The full original atoms live in MechanicalCcContext.application.
                        // Policy focuses retain stable provenance pointers instead of copies.
                        for key in ["primary", "complements"] {
                            if let Some(values) = w.evidence[key].as_array_mut() {
                                for a in values {
                                    let provenance = a["atom"]["provenance"].clone();
                                    a["provenance"] = provenance;
                                    if let Some(map) = a.as_object_mut() {
                                        map.remove("atom");
                                    }
                                }
                            }
                        }
                        out.push(w);
                    }
                }
            }
        }
    }
    out
}
fn groups_for(apps: &[Value]) -> Vec<Vec<Value>> {
    slots(apps).unwrap_or_default()
}
pub fn guaranteed_target(t: &Value) -> bool {
    let wildcard = |key: &str, domain: &[&str]| {
        array(&t[key]).is_empty() || domain.iter().all(|s| array(&t[key]).contains(&json!(s)))
    };
    !unknown(t)
        && wildcard("genders", &GENDERS)
        && wildcard("natures", &NATURES)
        && (wildcard("roles", &ROLES)
            || array(&t["roles"])
                .iter()
                .any(|r| r == "ASSAULTER" || r == "SUPPORT"))
}
pub fn boost_feature(entity: &Value, ctx: &Value, eligible_fraction: f64) -> Option<CcFeature> {
    let contributions: Vec<_> = array(&ctx["boost"]["contributions"])
        .iter()
        .filter(|c| {
            matches!(
                text(c, "compatibility"),
                "APPLICABLE" | "POTENTIAL" | "CONDITIONAL"
            )
        })
        .collect();
    let ready = number(ctx, "boost_points");
    let included: Vec<_> = contributions
        .into_iter()
        .filter(|c| {
            if ready > 0. {
                c["opening"] == true && text(c, "compatibility") == "APPLICABLE"
            } else {
                c["opening"] != true || text(c, "compatibility") != "APPLICABLE"
            }
        })
        .collect();
    let docs = if ready > 0. {
        &[][..]
    } else {
        array(&ctx["documented_boosts"])
    };
    let targets: Vec<_> = included
        .iter()
        .map(|c| c["atom"]["recipients"]["selector"].clone())
        .chain(docs.iter().map(|d| d["target"].clone()))
        .collect();
    let magnitude = if ready > 0. {
        ready
    } else {
        included
            .iter()
            .map(|c| number(&c["atom"], "value").abs())
            .chain(docs.iter().map(|d| number(d, "points")))
            .fold(0., f64::max)
    };
    if magnitude <= 0. {
        return None;
    }
    let enemy = targets.iter().find(|t| text(t, "side") == "ENEMY");
    if enemy.is_some_and(|t| {
        unknown(t)
            || targets
                .iter()
                .filter(|t| text(t, "side") == "ENEMY")
                .any(|other| other != t)
    }) {
        return None;
    }
    if included.iter().any(|c| {
        !matches!(
            text(&c["atom"]["signal"], "stat_id"),
            "stat:control_rate" | "stat:control_resistance"
        )
    }) {
        return None;
    }
    let breadth = enemy.map_or(1., |t| {
        [("roles", 3.), ("genders", 2.), ("natures", 6.)]
            .iter()
            .map(|(k, n)| {
                if array(&t[*k]).is_empty() {
                    1.
                } else {
                    array(&t[*k]).len() as f64 / n
                }
            })
            .product()
    });
    let extent = enemy.map_or(2., |t| {
        if text(t, "selection") == "ALL" {
            2.
        } else if number(t, "quantity") > 1. {
            1.
        } else {
            0.
        }
    });
    let available = ready > 0. || !docs.is_empty() || included.iter().any(|c| c["opening"] == true);
    Some(CcFeature {
        id: text(entity, "id").into(),
        name: text(entity, "name").into(),
        source_nature: text(ctx, "source_nature").into(),
        role: text(&ctx["application"], "role").into(),
        values: BTreeMap::from([
            ("magnitude".into(), Some(magnitude)),
            ("eligible_fraction".into(), Some(eligible_fraction)),
            ("predicate_breadth".into(), Some(breadth)),
            ("selection_extent".into(), Some(extent)),
            (
                "target_exists".into(),
                Some(f64::from(enemy.is_none_or(guaranteed_target))),
            ),
            ("availability".into(), Some(f64::from(available))),
        ]),
        scope_shares: [0.; 3],
        extra_scope_shares: [0.; 3],
        evidence: json!({"mechanism":if enemy.is_some(){"ENEMY_CC_RES_DOWN"}else{"ALLY_CONTROL_RATE_UP"},"targets":targets,"contributions":included,"documented":docs}),
    })
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CcEvidenceState {
    Confirmed,
    Conditional,
    No,
    Unknown,
}
#[derive(Debug, Clone, Serialize)]
pub struct CcFeasibility {
    pub state: CcEvidenceState,
    pub reason: String,
}
/// Conservative proof for the actual paired recipient, never a successful-control guarantee.
pub fn feasibility(ctx: &Value, feature: &CcFeature) -> CcFeasibility {
    let answer = |state, reason: &str| CcFeasibility {
        state,
        reason: reason.into(),
    };
    let rate: Vec<_> = array(&ctx["recipient_applications"])
        .iter()
        .filter(|a| mode(a) == "RATE_BASED")
        .collect();
    if rate.is_empty() {
        return answer(CcEvidenceState::No, "DIRECT_ONLY_OR_NO_RATE_RECEIVER");
    }
    if value(feature, "availability") == Some(0.) {
        return answer(
            CcEvidenceState::Conditional,
            "EVENT_EFFECT_NOT_CONFIRMED_ACTIVE",
        );
    }
    let targets = array(&feature.evidence["targets"]);
    let Some(enemy) = targets.iter().find(|t| text(t, "side") == "ENEMY") else {
        return if number(ctx, "boost_points") > 0. {
            answer(
                CcEvidenceState::Confirmed,
                "COMPATIBLE_PREPARED_ALLY_RATE_ATTEMPT",
            )
        } else {
            answer(
                CcEvidenceState::Conditional,
                "ALLY_ELIGIBILITY_NOT_DEMONSTRATED",
            )
        };
    };
    let overlap = |a: &&Value| {
        ["roles", "genders", "natures"].iter().all(|k| {
            array(&enemy[*k]).is_empty()
                || array(&a["target"][*k]).is_empty()
                || array(&enemy[*k])
                    .iter()
                    .any(|x| array(&a["target"][*k]).contains(x))
        })
    };
    let compatible: Vec<_> = rate.iter().filter(|a| overlap(a)).collect();
    if compatible.is_empty() {
        return answer(CcEvidenceState::No, "DISJOINT_ENEMY_SELECTORS");
    }
    if !guaranteed_target(enemy) {
        return answer(
            CcEvidenceState::Conditional,
            "ENEMY_COMPOSITION_NOT_GUARANTEED",
        );
    }
    for a in compatible {
        let t = &a["target"];
        if text(t, "selection") != "ALL" || unknown(t) {
            continue;
        }
        if text(enemy, "selection") == "ALL" {
            let mut intersection = enemy.clone();
            for (k, domain) in [
                ("roles", ROLES.as_slice()),
                ("genders", GENDERS.as_slice()),
                ("natures", NATURES.as_slice()),
            ] {
                let values: Vec<_> = domain
                    .iter()
                    .filter(|x| {
                        (array(&enemy[k]).is_empty() || array(&enemy[k]).contains(&json!(x)))
                            && (array(&t[k]).is_empty() || array(&t[k]).contains(&json!(x)))
                    })
                    .map(|x| json!(x))
                    .collect();
                if values.len() != domain.len() {
                    intersection[k] = json!(values);
                } else {
                    intersection[k] = json!([]);
                }
            }
            if guaranteed_target(&intersection) {
                return answer(CcEvidenceState::Confirmed, "STRUCTURAL_ENEMY_RATE_OVERLAP");
            }
        } else if ["roles", "genders", "natures"].iter().all(|k| {
            array(&t[*k]).is_empty()
                || (!array(&enemy[*k]).is_empty()
                    && array(&enemy[*k]).iter().all(|x| array(&t[*k]).contains(x)))
        }) {
            return answer(
                CcEvidenceState::Confirmed,
                "GUARANTEED_SELECTED_ENEMY_COVERED_BY_RATE",
            );
        }
    }
    answer(
        CcEvidenceState::Conditional,
        "ENEMY_APPLICATION_OVERLAP_NOT_GUARANTEED",
    )
}
