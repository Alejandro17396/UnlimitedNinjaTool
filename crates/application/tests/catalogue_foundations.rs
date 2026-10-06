//! Foundations of the Game Data Manager: the effective catalogue's identity follows its revision,
//! the typed validation adapter accepts exactly what the validator accepts, and the canonical JSON
//! of every real definition round-trips without losing or inventing anything the schema refuses.
use application::{
    catalogue::*,
    catalogue_update::{canonical_document, canonical_value},
    content_issues,
    desktop::reference_catalogue,
    equipment_generator as eq,
    issue::{IssueScope, Severity, has_errors},
    parse_content,
    search_session::ComputeGate,
};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
/// The 185 documents of the real package and the 11 of the reference seed, verbatim.
fn real_documents() -> Vec<String> {
    let package = root().join("data/intake/package");
    let mut documents = load_catalogue(&package, &package.join("catalogue.json"))
        .unwrap()
        .documents()
        .to_vec();
    documents.extend(reference_catalogue().unwrap().documents().iter().cloned());
    assert_eq!(documents.len(), 196);
    documents
}
fn at_revision(revision: u64) -> Arc<CatalogueSnapshot> {
    Arc::new(
        reference_catalogue()
            .unwrap()
            .at_revision(revision)
            .snapshot()
            .clone(),
    )
}

// ---- Identity.

#[test]
fn identity_is_base_pack_version_and_revision() {
    let (one, also_one, two) = (at_revision(1), at_revision(1), at_revision(2));
    assert_eq!(one.identity(), also_one.identity());
    assert_ne!(one.identity(), two.identity());
    // pack_version keeps naming the base; only the revision tells the two apart.
    assert_eq!(one.info.version, two.info.version);
    assert_eq!(
        two.identity().to_string(),
        "unlimited-ninja-reference@0.6.0+r2"
    );
    // The revision is not part of the serialized content (package baselines compare it).
    assert_eq!(
        serde_json::to_value(&*one).unwrap(),
        serde_json::to_value(&*two).unwrap()
    );
}

#[test]
fn the_in_memory_store_follows_the_same_revision_rule() {
    let mut store = InMemoryCatalogue::default();
    import_catalogue(&mut store, &reference_catalogue().unwrap()).unwrap();
    assert_eq!(store.snapshot().unwrap().unwrap().revision, 1);
    import_catalogue(&mut store, &reference_catalogue().unwrap()).unwrap();
    assert_eq!(store.snapshot().unwrap().unwrap().revision, 1);
    let seed = reference_catalogue().unwrap();
    let smaller = ValidatedCatalogue::new(
        seed.info().clone(),
        seed.documents()[..3].to_vec(),
        seed.stats_json().into(),
        Default::default(),
    )
    .unwrap();
    import_catalogue(&mut store, &smaller).unwrap();
    assert_eq!(store.snapshot().unwrap().unwrap().revision, 2);
}

fn eq_request() -> eq::SearchRequest {
    serde_json::from_value(json!({
        "query": {"match_mode": "ALL", "criteria": [
            {"stat_id": "stat:attack", "comparator": "GTE", "value": 40}
        ]},
        "limit": 2
    }))
    .unwrap()
}
fn eq_page(session: &str) -> eq::SearchPageRequest {
    serde_json::from_value(json!({
        "query": {"match_mode": "ALL", "criteria": [
            {"stat_id": "stat:attack", "comparator": "GTE", "value": 40}
        ]},
        "session": session, "page": 2, "limit": 2
    }))
    .unwrap()
}

/// A session of one revision is never served for another, even when pack and version are equal.
#[test]
fn a_session_of_an_older_revision_is_never_served_for_a_newer_one() {
    let slot = eq::EquipmentSearches::new("equipment", Arc::new(ComputeGate::default()));
    let one = at_revision(1);
    let pool = application::candidate_source::all_equipment_pool(&one).unwrap();
    let first = eq::start_search(&slot, &one, pool, &eq_request()).unwrap();
    let builds = slot.builds();
    // Same revision: page 2 comes from the session.
    let same = eq::search_page(&slot, &one, &eq_page(&first.session)).unwrap();
    assert_eq!(slot.builds(), builds);
    // Next revision, same content: the request's key differs, the page is ranked again.
    let two = at_revision(2);
    let next = eq::search_page(&slot, &two, &eq_page(&first.session)).unwrap();
    assert_eq!(slot.builds(), builds + 1);
    assert_ne!(next.session, first.session);
    // Same content gives the same page; only where it came from differs.
    assert_eq!(
        serde_json::to_value(&next.combinations).unwrap(),
        serde_json::to_value(&same.combinations).unwrap()
    );
    // Invalidation at the new revision refuses the old one for good.
    slot.invalidate(2);
    assert!(slot.current().is_none());
    let pool = application::candidate_source::all_equipment_pool(&one).unwrap();
    let stale = eq::start_search(&slot, &one, pool, &eq_request()).unwrap_err();
    assert!(
        stale
            .downcast_ref::<application::search_session::CatalogueChanged>()
            .is_some()
    );
}

#[test]
fn a_maximum_names_the_catalogue_identity_it_was_computed_from() {
    use application::{stat_maximum::*, user_data::InMemoryUserData};
    let request: EquipmentMaximumRequest = serde_json::from_value(json!({
        "objective": {"stat_id": "stat:physical_attack", "kind_id": "ADD_PERCENT_POINTS|ADDITIVE"},
        "pool": "ALL",
        "scope": {"compositions": [[6]]}
    }))
    .unwrap();
    let answer =
        equipment_maximum(&at_revision(4), &InMemoryUserData::default(), &request).unwrap();
    assert_eq!(
        answer.pool.catalogue_revision,
        "unlimited-ninja-reference@0.6.0+r4"
    );
}

// ---- Typed validation: the adapter accepts exactly what the validator accepts.

#[test]
fn typed_validation_accepts_exactly_what_the_validator_accepts() {
    let documents = real_documents();
    for document in &documents {
        assert!(parse_content(document).is_ok());
        assert!(content_issues(document).is_ok());
    }
    let natsu: Value = serde_json::from_str(&documents[documents.len() - 11]).unwrap();
    let mut broken: Vec<(Value, &str)> = Vec::new();
    let mut add = |change: &dyn Fn(&mut Value), code: &'static str| {
        let mut value = natsu.clone();
        change(&mut value);
        broken.push((value, code));
    };
    add(&|v| v["role"] = json!("INVALID"), "CONTENT_SCHEMA");
    add(&|v| v["release_month"] = json!(0), "CONTENT_SCHEMA");
    add(
        &|v| v["talent"]["effects"][0]["lifetime"] = json!({"type": "FOREVER"}),
        "CONTENT_SCHEMA",
    );
    add(
        &|v| {
            v["talent"]["effects"][0]["actions"] = json!([
                {"type": "APPLY_STATUS", "status_id": "status:seal", "duration_rounds": 0}
            ])
        },
        "CONTENT_ACTION_INVALID",
    );
    add(
        &|v| v["skills"][0]["effects"] = json!("not a list"),
        "CONTENT_SCHEMA",
    );
    for (value, code) in &broken {
        let text = value.to_string();
        let strict = parse_content(&text).unwrap_err().to_string();
        let issues = content_issues(&text).unwrap_err();
        assert!(has_errors(&issues));
        assert!(issues.iter().all(|i| i.code == *code), "{code}: {issues:?}");
        assert!(issues.iter().all(|i| i.severity == Severity::Error));
        assert!(issues.iter().all(|i| i.scope == IssueScope::Ninja));
        assert!(
            issues
                .iter()
                .all(|i| i.entity_id.as_deref() == Some("ninja:natsu_dragneel"))
        );
        // Every message the typed form reports is part of what the strict validator said.
        for issue in &issues {
            assert!(
                strict.contains(&issue.message),
                "{strict} / {}",
                issue.message
            );
        }
    }
    // Schema errors keep their JSON pointer.
    let issues = content_issues(&broken[0].0.to_string()).unwrap_err();
    assert!(issues.iter().any(|i| i.path.as_deref() == Some("/role")));
    let issues = content_issues(&broken[2].0.to_string()).unwrap_err();
    assert!(
        issues
            .iter()
            .all(|i| i.path.as_deref().unwrap().starts_with("/talent/effects/0"))
    );
    assert_eq!(
        content_issues("{").unwrap_err()[0].code,
        "CONTENT_JSON_INVALID"
    );
}

// ---- Canonical JSON round-trip.

/// serde's explicit defaults: what the canonical form may add or omit.
fn is_default(value: &Value) -> bool {
    value == &json!(false)
        || value.as_array().is_some_and(Vec::is_empty)
        || value.as_object().is_some_and(|o| o.is_empty())
}
fn same_number(a: &Value, b: &Value) -> bool {
    a.as_f64().is_some() && a.as_f64() == b.as_f64()
}
/// Every field of `original` is in `canonical` with the same value (numbers by value).
fn contained(original: &Value, canonical: &Value, path: &str, problems: &mut Vec<String>) {
    match (original, canonical) {
        (Value::Object(a), Value::Object(b)) => {
            for (key, value) in a {
                match b.get(key) {
                    Some(other) => contained(value, other, &format!("{path}/{key}"), problems),
                    // serde omits some defaults (`variants: []`): only an empty value may go.
                    None if is_default(value) => {}
                    None => problems.push(format!("{path}/{key} lost")),
                }
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (index, (x, y)) in a.iter().zip(b).enumerate() {
                contained(x, y, &format!("{path}/{index}"), problems);
            }
        }
        (a, b) if a == b || same_number(a, b) => {}
        (a, b) => problems.push(format!("{path}: {a} became {b}")),
    }
}
/// What `canonical` has that `original` has not: only the defaults serde writes out.
fn additions(original: &Value, canonical: &Value, path: &str, out: &mut Vec<(String, Value)>) {
    match (original, canonical) {
        (Value::Object(a), Value::Object(b)) => {
            for (key, value) in b {
                match a.get(key) {
                    Some(other) => additions(other, value, &format!("{path}/{key}"), out),
                    None => out.push((format!("{path}/{key}"), value.clone())),
                }
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            for (index, (x, y)) in a.iter().zip(b).enumerate() {
                additions(x, y, &format!("{path}/{index}"), out);
            }
        }
        _ => {}
    }
}
fn nulls(value: &Value, path: &str, out: &mut Vec<String>) {
    match value {
        Value::Null => out.push(path.into()),
        Value::Object(fields) => {
            for (k, v) in fields {
                nulls(v, &format!("{path}/{k}"), out)
            }
        }
        Value::Array(values) => {
            for (i, v) in values.iter().enumerate() {
                nulls(v, &format!("{path}/{i}"), out)
            }
        }
        _ => {}
    }
}

#[test]
fn every_real_definition_round_trips_through_its_canonical_json() {
    for document in real_documents() {
        let mut original: Value = serde_json::from_str(&document).unwrap();
        application::mechanics::normalize_ids(&mut original);
        let content = parse_content(&document).unwrap();
        let canonical = canonical_document(&content).unwrap();
        let id = original["id"].to_string();
        // Nothing the definition has is lost or changed.
        let mut problems = Vec::new();
        contained(&original, &canonical, "", &mut problems);
        assert!(problems.is_empty(), "{id}: {problems:?}");
        // What is added is only serde's explicit defaults, never a null the schema refuses.
        let mut added = Vec::new();
        additions(&original, &canonical, "", &mut added);
        for (path, value) in &added {
            // The only nulls serde adds are three optional fields the schema accepts as null
            // (the canonical document validates again below). A Draft must not write them
            // (docs/39, deferred): `canonical_value` is what package updates compare and write.
            let key = path.rsplit('/').next().unwrap();
            if value.is_null() {
                assert!(
                    ["cap_policy", "value", "weapon_kind"].contains(&key),
                    "{id}: {path} added as null"
                );
                continue;
            }
            assert!(is_default(value), "{id}: {path} added as {value}");
        }
        let mut original_nulls = Vec::new();
        nulls(&original, "", &mut original_nulls);
        let mut canonical_nulls = Vec::new();
        nulls(&canonical, "", &mut canonical_nulls);
        // Every null of the original stays (a null full-set bonus is meaningful).
        assert!(
            original_nulls.iter().all(|p| canonical_nulls.contains(p)),
            "{id}"
        );
        // The canonical document is valid, is the same definition, and is a fixed point.
        let again = parse_content(&canonical.to_string()).unwrap();
        let mut twice = serde_json::to_value(&again).unwrap();
        canonical_value(&mut twice);
        assert_eq!(twice, canonical, "{id}");
    }
}

#[test]
fn unknown_fields_survive_the_canonical_round_trip() {
    let seed = reference_catalogue().unwrap();
    let mut value: Value = serde_json::from_str(&seed.documents()[0]).unwrap();
    value["x_curator"] = json!({"checked": true, "by": "someone"});
    value["talent"]["effects"][0]["x_trace"] = json!([1, 2]);
    value["talent"]["effects"][0]["target"]["x_scope"] = json!("note");
    let content = parse_content(&value.to_string()).unwrap();
    let canonical = canonical_document(&content).unwrap();
    assert_eq!(canonical["x_curator"], value["x_curator"]);
    assert_eq!(
        canonical["talent"]["effects"][0]["x_trace"],
        value["talent"]["effects"][0]["x_trace"]
    );
    assert_eq!(
        canonical["talent"]["effects"][0]["target"]["x_scope"],
        value["talent"]["effects"][0]["target"]["x_scope"]
    );
    assert!(parse_content(&canonical.to_string()).is_ok());
}
