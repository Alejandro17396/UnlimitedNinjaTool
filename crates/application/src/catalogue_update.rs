//! Conservative package updates: identity is an ID, never a display name.
//! Keep local edits and entries absent from a package. Compare with the last upstream baseline.
use crate::{AppResult, catalogue::*};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Debug, Default, Serialize)]
pub struct UpdateReport {
    pub added: Vec<String>,
    pub updated: Vec<String>,
    pub unchanged: Vec<String>,
    /// The installed value is retained; the incoming value remains in the package/baseline.
    pub conflicts: Vec<String>,
}

fn keyed(values: &Value, key: &impl Fn(&Value) -> String) -> BTreeMap<String, Value> {
    values
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| (key(v), v.clone()))
        .collect()
}

// Domain Option fields serialize as null; the interchange schema requires absent optional
// fields instead. Full-set null is meaningful and required for accessories without that bonus.
fn interchange(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            let optional: &[&str] =
                if fields.contains_key("side") && fields.contains_key("selection") {
                    &["quantity", "ranking_key", "is_main_character"]
                } else if fields.contains_key("trigger") && fields.contains_key("actions") {
                    &["chance", "source_text"]
                } else if fields.contains_key("stage") && fields.contains_key("effects") {
                    &["source_text"]
                } else if fields.get("kind").and_then(Value::as_str) == Some("ninja_definition") {
                    &["base_attributes"]
                } else {
                    &[]
                };
            fields.retain(|key, value| !value.is_null() || !optional.contains(&key.as_str()));
            for value in fields.values_mut() {
                interchange(value);
            }
        }
        Value::Array(values) => {
            for value in values {
                interchange(value);
            }
        }
        _ => {}
    }
}

fn merge_rows(
    kind: &str,
    current: &Value,
    incoming: &Value,
    baseline: &Value,
    key: impl Fn(&Value) -> String,
    report: &mut UpdateReport,
) -> Value {
    let mut installed = keyed(current, &key);
    let prior = keyed(baseline, &key);
    for (id, next) in keyed(incoming, &key) {
        let label = format!("{kind}:{id}");
        match installed.get(&id) {
            None if prior.contains_key(&id) => report.conflicts.push(label), // local deletion
            None => {
                installed.insert(id, next);
                report.added.push(label);
            }
            Some(old) if old == &next => report.unchanged.push(label),
            Some(old) if prior.get(&id) == Some(old) => {
                installed.insert(id, next);
                report.updated.push(label);
            }
            Some(_) => report.conflicts.push(label),
        }
    }
    Value::Array(installed.into_values().collect())
}

/// `baseline` is the last imported version of this package, not the user's current catalogue.
pub fn plan_update(
    current: Option<&CatalogueSnapshot>,
    incoming: &ValidatedCatalogue,
    baseline: Option<&Value>,
) -> AppResult<(ValidatedCatalogue, UpdateReport)> {
    let mut incoming = serde_json::to_value(incoming.snapshot())?;
    let mut current = current
        .map(serde_json::to_value)
        .transpose()?
        .unwrap_or(json!({}));
    let mut baseline = baseline.cloned().unwrap_or(json!({}));
    interchange(&mut incoming);
    interchange(&mut current);
    interchange(&mut baseline);
    let mut report = UpdateReport::default();
    let by_id = |v: &Value| v["id"].as_str().unwrap_or_default().to_owned();
    let contents = merge_rows(
        "content",
        &current["contents"],
        &incoming["contents"],
        &baseline["contents"],
        by_id,
        &mut report,
    );
    let mut stats = incoming["stats"].clone();
    for field in ["stats", "statuses"] {
        stats[field] = merge_rows(
            field,
            &current["stats"][field],
            &incoming["stats"][field],
            &baseline["stats"][field],
            by_id,
            &mut report,
        );
    }
    // Relationships are immutable declarations; retain unknown/local declarations as well.
    stats["relationships"] = merge_rows(
        "relationship",
        &current["stats"]["relationships"],
        &incoming["stats"]["relationships"],
        &baseline["stats"]["relationships"],
        |v| v.to_string(),
        &mut report,
    );
    let assets = merge_rows(
        "asset",
        &current["assets"]["assets"],
        &incoming["assets"]["assets"],
        &baseline["assets"]["assets"],
        by_id,
        &mut report,
    );
    let mut links = merge_rows(
        "link",
        &current["assets"]["entity_assets"],
        &incoming["assets"]["entity_assets"],
        &baseline["assets"]["entity_assets"],
        |v| format!("{}|{}", v["entity_id"], v["role"]),
        &mut report,
    );
    // A locally removed piece/entry must also keep its incoming media link out. Otherwise
    // an unrelated update would fail validation instead of preserving the local deletion.
    let entities: std::collections::BTreeSet<_> = contents
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|doc| {
            let mut ids = vec![doc["id"].as_str().unwrap_or_default().to_owned()];
            if let Some(pieces) = doc["pieces"].as_array() {
                ids.extend(
                    pieces
                        .iter()
                        .filter_map(|p| p["id"].as_str().map(str::to_owned)),
                );
            }
            ids
        })
        .collect();
    links.as_array_mut().unwrap().retain(|link| {
        let keep = entities.contains(link["entity_id"].as_str().unwrap_or_default());
        if !keep {
            report
                .conflicts
                .push(format!("link:{}|{}", link["entity_id"], link["role"]));
        }
        keep
    });
    let pack = ValidatedCatalogue::new(
        serde_json::from_value(incoming["info"].clone())?,
        contents
            .as_array()
            .unwrap()
            .iter()
            .map(Value::to_string)
            .collect(),
        stats.to_string(),
        parse_assets(
            &json!({"schema_version":"0.1", "assets":assets, "entity_assets":links}).to_string(),
        )?,
    )?;
    Ok((pack, report))
}
