//! Opt-in release measurements of Ninja Maximum on the production catalogue (docs/36). Printed, never
//! asserted: nothing here is a time limit. The Maximum prepares what a Ninja Generator search
//! prepares (the local gear states of each context) but counts no coverage, builds no rectangles
//! and enumerates nothing, so it is compared with a no-requirement Generate of the same universe.
//!
//! cargo test --release -p application --test ninja_maximum_measurements --offline -- --ignored --nocapture --test-threads=1
use application::{
    catalogue::*, ninja_generator as ng, ninja_maximum::*, search_session::ComputeGate,
    user_data::InMemoryUserData,
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path, sync::Arc, time::Instant};

const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";
const FLAT: &str = "ADD_FLAT|ADDITIVE";

fn production() -> Arc<CatalogueSnapshot> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    Arc::new(
        load_catalogue(&root, &root.join("catalogue.json"))
            .unwrap()
            .snapshot()
            .clone(),
    )
}
fn scope(
    awakenings: &[String],
    natures: &[&str],
    roles: &[&str],
    source: &str,
    accessory_scope: &str,
    relevance: &str,
    criteria: Value,
) -> Value {
    json!({
        "ninjas": {"source": {"type": "ALL"}, "roles": roles, "manual": null,
                   "awakenings": awakenings, "natures": natures},
        "compositions": [[6], [4, 2], [2, 2, 2]],
        "accessory_scope": accessory_scope,
        "accessory_source": source,
        "accessory_relevance": relevance,
        "relevance_criteria": criteria
    })
}

#[test]
#[ignore = "release measurement"]
fn ninja_maximum_costs() {
    let snapshot = production();
    let options = ng::options(&snapshot).unwrap();
    let stages: Vec<String> = options
        .ninjas
        .iter()
        .flat_map(|n| n.awakenings.iter().map(|s| s.0.clone()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    println!(
        "catalogue: {} Ninjas, {} Equipment candidates, {} Accessory candidates, stages {stages:?}",
        options.ninjas.len(),
        options.equipment.candidates.len(),
        options.accessories.candidates.len()
    );
    let base = ["BASE".to_string()];
    let all_natures = ["NONE", "FIRE", "WATER", "EARTH", "WIND", "THUNDER"];
    let cases: Vec<(&str, Value, Value)> = vec![
        (
            "CC Resistance %, 81 Ninjas, BASE/NONE, Total, ActivePairs, AnyValid",
            json!({"stat_id": "stat:control_resistance", "kind_id": PERCENT}),
            scope(
                &base,
                &["NONE"],
                &[],
                "TOTAL_ACCESSORY",
                "ACTIVE_PAIRS",
                "ANY_VALID",
                json!([]),
            ),
        ),
        (
            "CC Resistance %, 81 Ninjas, BASE/NONE, SetBonuses, AllComplete, AnyValid",
            json!({"stat_id": "stat:control_resistance", "kind_id": PERCENT}),
            scope(
                &base,
                &["NONE"],
                &[],
                "SET_BONUSES",
                "ALL_COMPLETE",
                "ANY_VALID",
                json!([]),
            ),
        ),
        (
            "CC Resistance %, 81 Ninjas, BASE/NONE, Total, ActivePairs, EverySet (objective)",
            json!({"stat_id": "stat:control_resistance", "kind_id": PERCENT}),
            scope(
                &base,
                &["NONE"],
                &[],
                "TOTAL_ACCESSORY",
                "ACTIVE_PAIRS",
                "EVERY_SET_CONTRIBUTES",
                json!([]),
            ),
        ),
        (
            "Damage Rate %, 81 Ninjas, BASE/NONE, Total, ActivePairs, AnyValid",
            json!({"stat_id": "stat:damage_rate", "kind_id": PERCENT}),
            scope(
                &base,
                &["NONE"],
                &[],
                "TOTAL_ACCESSORY",
                "ACTIVE_PAIRS",
                "ANY_VALID",
                json!([]),
            ),
        ),
        (
            "Speed flat, 81 Ninjas, BASE/NONE, Total, ActivePairs, AnyValid",
            json!({"stat_id": "stat:speed", "kind_id": FLAT}),
            scope(
                &base,
                &["NONE"],
                &[],
                "TOTAL_ACCESSORY",
                "ACTIVE_PAIRS",
                "ANY_VALID",
                json!([]),
            ),
        ),
        (
            "CC Resistance %, SUPPORT only, every Awakening x every Nature",
            json!({"stat_id": "stat:control_resistance", "kind_id": PERCENT}),
            scope(
                &stages,
                &all_natures,
                &["SUPPORT"],
                "TOTAL_ACCESSORY",
                "ACTIVE_PAIRS",
                "ANY_VALID",
                json!([]),
            ),
        ),
        (
            "CC Resistance %, 81 Ninjas, every Awakening x every Nature",
            json!({"stat_id": "stat:control_resistance", "kind_id": PERCENT}),
            scope(
                &stages,
                &all_natures,
                &[],
                "TOTAL_ACCESSORY",
                "ACTIVE_PAIRS",
                "ANY_VALID",
                json!([]),
            ),
        ),
    ];
    for (label, objective, scope) in cases {
        let request: NinjaMaximumRequest =
            serde_json::from_value(json!({"objective": objective, "scope": scope})).unwrap();
        let start = Instant::now();
        let resolved =
            resolve_scope(&snapshot, &InMemoryUserData::default(), &request.scope).unwrap();
        let resolve_ms = start.elapsed().as_secs_f64() * 1000.0;
        let dto = maximize(&snapshot, &request.objective, &resolved).unwrap();
        println!(
            "== {label}\n   {:?} · maximum {} · contexts {} · {:.0} ms total (resolve {:.0} ms, engine+witness {} ms) · work prep {} / states {} / transitions {}",
            dto.status,
            dto.maximum_text.as_deref().unwrap_or("-"),
            dto.universe.contexts,
            start.elapsed().as_secs_f64() * 1000.0,
            resolve_ms,
            dto.elapsed_ms,
            dto.work.preparation_steps,
            dto.work.local_states,
            dto.work.cover_transitions
        );
        if let Some(reason) = &dto.reason {
            println!("   reason: {reason}");
        }
    }
    // The Generator on the same widest universe with no requirement: what Maximum avoids.
    let query: ng::SourcedQuery = serde_json::from_value(json!({
        "ninjas": {"source": {"type": "ALL"}, "roles": [], "manual": null,
                   "awakenings": base, "natures": ["NONE"]},
        "compositions": [[6], [4, 2], [2, 2, 2]],
        "accessory_scope": "ACTIVE_PAIRS",
        "accessory_source": "TOTAL_ACCESSORY",
        "accessory_relevance": "ANY_VALID",
        "match_mode": "ALL",
        "criteria": []
    }))
    .unwrap();
    let resolved = ng::resolve_query(&snapshot, &InMemoryUserData::default(), &query).unwrap();
    let slot = ng::NinjaSearches::new("ninja", Arc::new(ComputeGate::default()));
    let start = Instant::now();
    let _ = ng::start_resolved(&slot, snapshot.clone(), resolved).unwrap();
    println!(
        "== Generate with no requirement, 81 Ninjas, BASE/NONE (the same universe): {:.0} ms",
        start.elapsed().as_secs_f64() * 1000.0
    );
}
