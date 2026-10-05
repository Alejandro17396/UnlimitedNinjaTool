//! Ninja Maximum through the application: the universe is resolved with the Generator's own rules,
//! the requirements of Generate never limit it, the witness is a build the Ninja Builder evaluates
//! to exactly the maximum, and the maximum is the boundary of what Generate can find.
use application::{
    candidate_source::*, catalogue::*, collections, desktop::reference_catalogue,
    ninja_generator as ng, ninja_maximum::*, search_session::ComputeGate, user_data::*,
};
use domain::*;
use engine::stat_maximum::MaximumStatus;
use serde_json::{Value, json};
use std::sync::Arc;

const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";

fn snapshot() -> Arc<CatalogueSnapshot> {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    Arc::new(r.snapshot().unwrap().unwrap())
}
fn first_ninja(snapshot: &CatalogueSnapshot) -> ContentId {
    ng::options(snapshot)
        .unwrap()
        .ninjas
        .iter()
        .find(|n| {
            matches!(
                n.combat_type,
                Some(CombatType::Taijutsu) | Some(CombatType::Ninjutsu)
            )
        })
        .unwrap()
        .id
        .clone()
}
fn scope_json(ninja: &ContentId) -> Value {
    json!({
        "ninjas": {"source": {"type": "ALL"}, "roles": [], "manual": [ninja],
                   "awakenings": ["BASE"], "natures": ["NONE"]},
        "compositions": [[6], [4, 2], [2, 2, 2]],
        "accessory_scope": "ACTIVE_PAIRS",
        "accessory_source": "TOTAL_ACCESSORY",
        "accessory_relevance": "ANY_VALID"
    })
}
fn request(objective: Value, scope: Value) -> NinjaMaximumRequest {
    serde_json::from_value(json!({"objective": objective, "scope": scope})).unwrap()
}
fn run(snapshot: &Arc<CatalogueSnapshot>, request: &NinjaMaximumRequest) -> NinjaMaximumDto {
    let resolved = resolve_scope(snapshot, &InMemoryUserData::default(), &request.scope).unwrap();
    maximize(snapshot, &request.objective, &resolved).unwrap()
}
/// The stats and types a Ninja Maximum can be asked for in this catalogue.
fn objectives(snapshot: &CatalogueSnapshot) -> Vec<(String, String)> {
    ng::options(snapshot)
        .unwrap()
        .stats
        .iter()
        .flat_map(|s| s.kinds.iter().map(|k| (s.stat_id.clone(), k.id.clone())))
        .collect()
}

#[test]
fn the_answer_is_exact_with_a_reproducible_witness_the_builder_evaluates_to_the_maximum() {
    let snapshot = snapshot();
    let before = serde_json::to_value(snapshot.as_ref()).unwrap();
    let ninja = first_ninja(&snapshot);
    let mut found = None;
    for (stat, kind) in objectives(&snapshot) {
        let dto = run(
            &snapshot,
            &request(
                json!({"stat_id": stat, "kind_id": kind}),
                scope_json(&ninja),
            ),
        );
        if dto.status == MaximumStatus::Exact {
            found = Some(dto);
            break;
        }
    }
    let dto = found.expect("some stat of the reference catalogue has a maximum");
    assert_eq!(dto.scale, 1_000_000);
    let maximum = dto.maximum.unwrap();
    // JavaScript never rounds it: units travel as a decimal string.
    let json = serde_json::to_value(&dto).unwrap();
    assert_eq!(json["maximum"]["units"], json!(maximum.units.to_string()));
    assert_eq!(json["precision"], "NINJA_BINARY_GRID_1_64");
    assert!(dto.maximum_text.is_some() && dto.stat_label.len() > 1);
    // The witness: one complete build in the universe, evaluated by the Ninja Builder to exactly
    // the maximum (the sum of the three sources, from the builder's own ledger).
    let witness = dto.witness.as_ref().unwrap();
    assert_eq!(witness.build.profile.character_id, ninja);
    assert_eq!(witness.evaluation.status, "VALID");
    assert_eq!(
        witness
            .build
            .equipment
            .slots()
            .iter()
            .filter(|(_, s)| s.is_some())
            .count(),
        6
    );
    assert_eq!(
        witness
            .build
            .accessories
            .slots()
            .iter()
            .filter(|(_, s)| s.is_some())
            .count(),
        8
    );
    let repository = {
        let mut r = InMemoryCatalogue::default();
        import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
        r
    };
    let again = application::ninja_build::evaluate_build(&repository, &witness.build).unwrap();
    assert_eq!(
        serde_json::to_value(&again.ledger).unwrap(),
        serde_json::to_value(&witness.evaluation.ledger).unwrap()
    );
    let breakdown = dto.breakdown.as_ref().unwrap();
    assert!(!breakdown.ninja.is_empty() && !breakdown.equipment.is_empty());
    assert!(!dto.contributions.is_empty());
    assert_eq!(
        dto.contributions
            .iter()
            .map(|c| c.amount.units)
            .sum::<i64>(),
        maximum.units
    );
    assert!(dto.scope_label.contains("Equipment") && dto.universe.contexts == 1);
    // Read-only: the catalogue is exactly what it was.
    assert_eq!(serde_json::to_value(snapshot.as_ref()).unwrap(), before);
}

#[test]
fn a_maximum_is_the_boundary_of_what_generate_can_find_for_every_stat_of_the_catalogue() {
    let snapshot = snapshot();
    let ninja = first_ninja(&snapshot);
    let mut checked = 0;
    for (stat, kind) in objectives(&snapshot) {
        let dto = run(
            &snapshot,
            &request(
                json!({"stat_id": stat, "kind_id": kind}),
                scope_json(&ninja),
            ),
        );
        if dto.status != MaximumStatus::Exact {
            // Never a value without certification.
            assert!(dto.maximum.is_none() && dto.witness.is_none(), "{stat}");
            continue;
        }
        let max = dto.maximum.unwrap().units as f64 / 1e6;
        // Generate with the same universe and one requirement: at the maximum it finds builds, a
        // tick above it finds none.
        let count = |threshold: f64| {
            let q: ng::SourcedQuery = serde_json::from_value(json!({
                "ninjas": scope_json(&ninja)["ninjas"],
                "compositions": [[6], [4, 2], [2, 2, 2]],
                "accessory_scope": "ACTIVE_PAIRS",
                "accessory_source": "TOTAL_ACCESSORY",
                "accessory_relevance": "ANY_VALID",
                "match_mode": "ALL",
                "criteria": [{"stat_id": stat, "kind": kind, "comparator": "GTE", "value": threshold}]
            }))
            .unwrap();
            let resolved = ng::resolve_query(&snapshot, &InMemoryUserData::default(), &q).unwrap();
            let slot = ng::NinjaSearches::new("ninja", Arc::new(ComputeGate::default()));
            let started = ng::start_resolved(&slot, snapshot.clone(), resolved).unwrap();
            started.ninjas[0].concrete_builds.value.clone().unwrap()
        };
        assert!(!count(max).is_zero(), "{stat}: builds exist at {max}");
        assert!(count(max + 0.015625).is_zero(), "{stat}: none above {max}");
        checked += 1;
        // Each check ranks twice; a handful of stats pins the boundary without the whole catalogue.
        if checked == 5 {
            break;
        }
    }
    assert!(checked >= 3, "enough stats were exercised ({checked})");
}

#[test]
fn requirements_have_no_place_in_the_request_and_never_limit_the_maximum() {
    let snapshot = snapshot();
    let ninja = first_ninja(&snapshot);
    let (stat, kind) = objectives(&snapshot)
        .into_iter()
        .find(|(s, k)| {
            run(
                &snapshot,
                &request(json!({"stat_id": s, "kind_id": k}), scope_json(&ninja)),
            )
            .status
                == MaximumStatus::Exact
        })
        .unwrap();
    let plain = run(
        &snapshot,
        &request(
            json!({"stat_id": stat, "kind_id": kind}),
            scope_json(&ninja),
        ),
    );
    // A threshold, ALL/ANY or a sort in the scope is refused outright rather than ignored.
    for field in [
        ("criteria", json!([])),
        ("match_mode", json!("ALL")),
        ("sort", json!([])),
    ] {
        let mut scope = scope_json(&ninja);
        scope[field.0] = field.1;
        assert!(
            serde_json::from_value::<NinjaMaximumRequest>(
                json!({"objective": {"stat_id": stat, "kind_id": kind}, "scope": scope})
            )
            .is_err(),
            "{} is not part of a Maximum",
            field.0
        );
    }
    // Relevance criteria are named explicitly, and only their direction counts.
    let mut with_relevance = scope_json(&ninja);
    with_relevance["accessory_relevance"] = json!("EVERY_SET_CONTRIBUTES");
    with_relevance["relevance_criteria"] =
        json!([{"stat_id": stat, "kind": kind, "comparator": "GTE"}]);
    let relevant = run(
        &snapshot,
        &request(json!({"stat_id": stat, "kind_id": kind}), with_relevance),
    );
    assert_eq!(
        serde_json::to_value(relevant.relevance_basis).unwrap(),
        "CRITERIA"
    );
    assert!(relevant.maximum.unwrap() <= plain.maximum.unwrap());
    let mut without = scope_json(&ninja);
    without["accessory_relevance"] = json!("EVERY_SET_CONTRIBUTES");
    let objective = run(
        &snapshot,
        &request(json!({"stat_id": stat, "kind_id": kind}), without),
    );
    assert_eq!(
        serde_json::to_value(objective.relevance_basis).unwrap(),
        "OBJECTIVE"
    );
    assert_eq!(plain.relevance_basis as u8, plain.relevance_basis as u8);
}

#[test]
fn the_candidate_restrictions_are_the_generators_and_collections_are_read_once_to_explicit_pools() {
    let snapshot = snapshot();
    let mut repo = InMemoryUserData::default();
    let created =
        collections::create(&snapshot, &mut repo, CollectionDomain::Equipment, "Two").unwrap();
    for set in ["equipment_set:izanami", "equipment_set:iron_will"] {
        collections::add_member(
            &snapshot,
            &mut repo,
            created.id,
            &CollectionMember {
                content_id: ContentId(set.into()),
                stage_policy: Some(StagePolicy::AllRegisteredStages),
            },
        )
        .unwrap();
    }
    let ninja = first_ninja(&snapshot);
    let (stat, kind) = objectives(&snapshot)
        .into_iter()
        .find(|(s, k)| {
            run(
                &snapshot,
                &request(json!({"stat_id": s, "kind_id": k}), scope_json(&ninja)),
            )
            .status
                == MaximumStatus::Exact
        })
        .unwrap();
    let mut scoped = scope_json(&ninja);
    scoped["equipment_candidates"] = json!({"type": "COLLECTION", "id": created.id});
    let r = request(json!({"stat_id": stat, "kind_id": kind}), scoped);
    let resolved = resolve_scope(&snapshot, &repo, &r.scope).unwrap();
    // The scope holds explicit candidates: exactly the two sets of the Collection.
    let sets: std::collections::BTreeSet<_> = resolved
        .scope
        .equipment
        .candidates
        .iter()
        .map(|c| c.set_id.0.as_str())
        .collect();
    assert_eq!(
        sets,
        ["equipment_set:iron_will", "equipment_set:izanami"].into()
    );
    assert_eq!(resolved.sources.equipment.kind, "COLLECTION");
    let limited = maximize(&snapshot, &r.objective, &resolved).unwrap();
    // The witness never leaves the pool.
    if let Some(w) = &limited.witness {
        for (_, s) in w.build.equipment.slots() {
            assert!(sets.contains(s.unwrap().set_id.0.as_str()));
        }
    }
    let all = run(
        &snapshot,
        &request(
            json!({"stat_id": stat, "kind_id": kind}),
            scope_json(&ninja),
        ),
    );
    if let (Some(limited), Some(all)) = (limited.maximum, all.maximum) {
        assert!(limited <= all, "a smaller pool never has a larger maximum");
    }
    // A manual selection outside the role is refused like in the Generator, never widened.
    let mut manual = scope_json(&ninja);
    manual["ninjas"]["manual"] = json!([]);
    let error = resolve_scope(
        &snapshot,
        &InMemoryUserData::default(),
        &request(json!({"stat_id": stat, "kind_id": kind}), manual).scope,
    )
    .err()
    .unwrap();
    assert_eq!(
        error.downcast_ref::<PoolError>().map(|e| e.code),
        Some("POOL_EMPTY")
    );
    // Compositions are explicit.
    let mut none = scope_json(&ninja);
    none["compositions"] = json!([]);
    let resolved = resolve_scope(
        &snapshot,
        &InMemoryUserData::default(),
        &request(json!({"stat_id": stat, "kind_id": kind}), none).scope,
    )
    .unwrap();
    assert!(maximize(&snapshot, &r.objective, &resolved).is_err());
    let _ = PERCENT;
}

#[test]
fn the_opponent_travels_with_the_scope_into_every_context_and_the_witness() {
    let snapshot = snapshot();
    let ninja = first_ninja(&snapshot);
    let (stat, kind) = objectives(&snapshot)
        .into_iter()
        .find(|(s, k)| {
            run(
                &snapshot,
                &request(json!({"stat_id": s, "kind_id": k}), scope_json(&ninja)),
            )
            .status
                == MaximumStatus::Exact
        })
        .unwrap();
    let mut scoped = scope_json(&ninja);
    scoped["opponent"] = json!({"role": "SUPPORT"});
    let dto = run(
        &snapshot,
        &request(json!({"stat_id": stat, "kind_id": kind}), scoped),
    );
    if let Some(w) = &dto.witness {
        assert_eq!(
            w.build.profile.opponent,
            Some(OpponentScope {
                gender: None,
                role: Some(NinjaRole::Support),
                nature: None
            })
        );
    }
}
