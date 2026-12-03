//! Follow-up strikes documented on an activated equipment threshold or accessory pair.
use super::*;
use serde_json::Value;

pub(crate) fn supports(row: &Value) -> bool {
    !documented(row).is_empty()
}

fn documented(row: &Value) -> Vec<Strike> {
    let field = |keys: &[&str]| keys.iter().find_map(|k| row[*k].as_str()).unwrap_or("");
    if !matches!(
        field(&["trigger", "normalized_trigger"]),
        "AFTER_SKILL" | "AFTER_PRECEDING_SKILL_FULLY_RESOLVES" | "AFTER_USING_SKILL"
    ) {
        return vec![];
    }
    let kind = match field(&["damage_type", "type", "kind"]) {
        "PIERCE" | "PENETRATION" => HitKind::Pierce,
        "NORMAL_FOLLOW_UP" | "PHYSICAL_STRIKE" | "Physical Damage" | "PHYSICAL" => HitKind::Direct,
        _ if row["strategy_attack_percent"].is_number() => HitKind::Direct,
        _ => return vec![],
    };
    let basis = match field(&["damage_base", "basis", "damage_basis"]) {
        "PHYSICAL_ATTACK" | "Physical Attack" => DamageBasis::PhysicalAttack,
        "STRATEGY_ATTACK" | "Strategy Attack" => DamageBasis::StrategyAttack,
        "SOURCE_PRIMARY_ATTACK" | "ATTACK" => DamageBasis::PrimaryAttack,
        _ if row["strategy_attack_percent"].is_number() => DamageBasis::StrategyAttack,
        _ => return vec![],
    };
    let targets: Vec<_> = if let Some(ts) = row["targets"].as_array() {
        ts.iter().collect()
    } else {
        vec![row.get("target").unwrap_or(&row["normalized_selector"])]
    };
    targets
        .into_iter()
        .filter_map(|t| {
            let coefficient = t["coefficient_percent"]
                .as_f64()
                .or(row["coefficient_percent"].as_f64())
                .or(row["strategy_attack_percent"].as_f64())?;
            let scope = t
                .as_str()
                .or(t["selection"].as_str())
                .or(t["selector"].as_str())
                .or(t["kind"].as_str())?;
            let chance = row["chance_percent"].as_f64().filter(|n| *n < 100.);
            let count = t["count"].as_u64().map(|n| n as usize);
            let mut selector = match scope {
                "ALL" => enemy_selector(Selection::All, None),
                "RANDOM" => enemy_selector(Selection::Random, Some(count?)),
                "HIGHEST_CURRENT_ABSOLUTE_HP"
                | "LOWEST_CURRENT_ABSOLUTE_HP"
                | "LOWEST_HP_ENEMY"
                | "RANKED" => {
                    let high = scope.starts_with("HIGHEST") || t["ranking_direction"] == "HIGHEST";
                    let mut s = enemy_selector(
                        if high {
                            Selection::Highest
                        } else {
                            Selection::Lowest
                        },
                        Some(count.unwrap_or(1)),
                    );
                    s.ranking_key =
                        Some(t["ranking_key"].as_str().unwrap_or("CURRENT_HP").to_owned());
                    s
                }
                "UNKNOWN" => enemy_selector(Selection::All, None),
                _ => return None,
            };
            if let Some(natures) = t.get("chakra_natures") {
                selector.natures = serde_json::from_value(natures.clone()).ok()?;
            }
            Some(Strike {
                kind,
                basis,
                coefficient,
                source: chance.map(|n| format!(" · {n}%")).unwrap_or_default(),
                selector,
                conditional_target: chance.is_some() || scope == "UNKNOWN",
            })
        })
        .collect()
}

pub(super) fn strikes(name: &str, effects: &[Effect], extra: &Extensions) -> Vec<Strike> {
    let mut hits: Vec<_> = effects
        .iter()
        .filter(|e| e.trigger == "ON_SKILL")
        .flat_map(|e| explicit_hits(std::slice::from_ref(e)))
        .collect();
    let doc = crate::scenario::document(extra);
    let explicit_len = hits.len();
    let mut matched = std::collections::BTreeSet::new();
    for row in ["effects", "mechanics", "conditional_plan"]
        .iter()
        .flat_map(|k| doc[*k].as_array().into_iter().flatten())
    {
        for hit in documented(row) {
            let existing = hits[..explicit_len].iter().enumerate().find(|(i, h)| {
                !matched.contains(i)
                    && h.kind == hit.kind
                    && h.basis == hit.basis
                    && h.coefficient == hit.coefficient
                    && h.selector.selection == hit.selector.selection
                    && h.selector.quantity == hit.selector.quantity
                    && h.selector.natures == hit.selector.natures
            });
            if let Some((i, _)) = existing {
                matched.insert(i);
            } else {
                hits.push(hit);
            }
        }
    }
    for hit in &mut hits {
        hit.source.insert_str(0, name);
    }
    hits
}
