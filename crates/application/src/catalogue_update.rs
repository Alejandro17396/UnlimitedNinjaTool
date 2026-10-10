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

/// The canonical JSON of serialized domain values. Domain `Option` fields serialize as `null`, but
/// the content schema requires those optional fields to be ABSENT instead; this removes exactly
/// those nulls (a `null` full-set bonus stays: it is meaningful and required for accessories
/// without that bonus). It is how two serialized catalogues, documents or baselines are compared
/// (package updates, provenance) and how a document produced from domain types (a future Draft)
/// must be written: never store a raw `serde_json::to_value` of a definition.
pub fn canonical_value(value: &mut Value) {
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
                canonical_value(value);
            }
        }
        Value::Array(values) => {
            for value in values {
                canonical_value(value);
            }
        }
        _ => {}
    }
}

/// The canonical JSON document of a definition (`canonical_value` of its serialization). It keeps
/// every field the definition has, known or not (unknown ones are kept by `extra`), adds no null
/// the schema refuses, and validates again as the same definition. It may differ from the stored
/// text only by EMPTY defaults: serde writes some out (`include_self: false`, `roles: []`) and
/// omits others (`variants: []`), never a value that means something. The stored text itself is
/// what is kept (ADR-015); this is the form to compare definitions with and to produce new ones.
pub fn canonical_document(content: &domain::Content) -> AppResult<Value> {
    let mut value = serde_json::to_value(content)?;
    canonical_value(&mut value);
    Ok(value)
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
    canonical_value(&mut incoming);
    canonical_value(&mut current);
    canonical_value(&mut baseline);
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
    for field in ["stats", "statuses", "combat_rules", "display_groups"] {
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
