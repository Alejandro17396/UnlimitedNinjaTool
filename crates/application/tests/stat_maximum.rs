use application::{
    catalogue::*, desktop::reference_catalogue, stat_maximum::*, user_data::InMemoryUserData,
};
use domain::*;
use engine::{
    accessory_generator::ContributionSource, accessory_maximum::AccessoryMaximumScope,
    equipment_maximum::EquipmentMaximumScope, stat_maximum::*,
};
use std::{path::Path, time::Instant};
const FLAT: &str = "ADD_FLAT|ADDITIVE";
const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";
fn objective(stat: &str, kind: &str) -> SingleStatObjective {
    SingleStatObjective {
        stat_id: stat.into(),
        kind_id: kind.into(),
    }
}
fn standard() -> EquipmentMaximumScope {
    EquipmentMaximumScope {
        compositions: vec![vec![6], vec![4, 2], vec![2, 2, 2]],
    }
}
fn production() -> CatalogueSnapshot {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone()
}
#[test]
fn api_exact_units_scope_witness_and_pool_are_explicit_and_read_only() {
    let snapshot = reference_catalogue().unwrap().snapshot().clone();
    let before = serde_json::to_value(&snapshot).unwrap();
    let request = EquipmentMaximumRequest {
        objective: objective("stat:physical_attack", PERCENT),
        pool: MaximumPoolRequest::All,
        scope: standard(),
    };
    let result = equipment_maximum(&snapshot, &InMemoryUserData::default(), &request).unwrap();
    assert_eq!(result.status, MaximumStatus::Exact);
    assert_eq!(result.scope_label, "Standard compositions");
    let json = serde_json::to_value(&result).unwrap();
    assert!(json["maximum"]["units"].is_string());
    assert_eq!(result.scale, 1_000_000);
    assert_eq!(result.pool.label, "All Equipment");
    assert!(!result.pool.identity.is_empty());
    assert!(result.witness.as_ref().unwrap().evaluation.complete);
    assert!(!result.contributions.is_empty());
    let refs: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| {
            if let Content::EquipmentSetDefinition(d) = c {
                Some(d)
            } else {
                None
            }
        })
        .collect();
    let raw = engine::equipment_build::evaluate_equipment_build_for(
        &result.witness.as_ref().unwrap().loadout,
        &refs,
        &snapshot.stats,
        None,
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(raw).unwrap(),
        serde_json::to_value(&result.witness.unwrap().evaluation.raw).unwrap()
    );
    assert_eq!(before, serde_json::to_value(&snapshot).unwrap());
    assert_eq!(
        describe_pool(&engine::equipment_pool::catalogue_pool(&refs).unwrap()).identity,
        result.pool.identity
    );
}
#[test]
fn explicit_partial_pool_keeps_identity_scope_and_no_contribution_state() {
    let snapshot = reference_catalogue().unwrap().snapshot().clone();
    let refs: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| {
            if let Content::EquipmentSetDefinition(d) = c {
                Some(d)
            } else {
                None
            }
        })
        .collect();
    let candidates = engine::equipment_pool::catalogue_pool(&refs).unwrap();
    let set = candidates[0].set_id.clone();
    let pool = engine::equipment_pool::EquipmentPool {
        candidates: candidates.into_iter().filter(|c| c.set_id == set).collect(),
    };
    let r = equipment_maximum_from_pool(
        &snapshot,
        &objective("stat:cc_resistance", PERCENT),
        &EquipmentMaximumScope {
            compositions: vec![vec![6]],
        },
        &pool,
        "Fixture subset",
    )
    .unwrap();
    assert_eq!(r.pool.label, "Fixture subset");
    assert_eq!(r.pool.candidate_count, pool.candidates.len());
    assert_eq!(r.scope_label, "Selected compositions: 6");
    let pool = engine::equipment_pool::EquipmentPool::default();
    let r = equipment_maximum_from_pool(
        &snapshot,
        &objective("stat:speed", FLAT),
        &standard(),
        &pool,
        "Empty",
    )
    .unwrap();
    assert_eq!(r.status, MaximumStatus::NoValidLoadout);
    assert!(r.maximum_text.is_none() && r.witness.is_none());
    let r = accessory_maximum(
        &snapshot,
        &InMemoryUserData::default(),
        &AccessoryMaximumRequest {
            objective: objective("stat:speed", FLAT),
            pool: MaximumPoolRequest::All,
            scope: AccessoryMaximumScope {
                source: ContributionSource::TotalAccessory,
                ..Default::default()
            },
        },
    )
    .unwrap();
    assert_eq!(r.status, MaximumStatus::NoCompatibleContribution);
    assert!(r.maximum_text.is_none() && r.witness.is_none());
    assert!(r.scope_label.starts_with("Active Pairs"));
}
#[test]
fn production_maxima_and_work_regression_without_machine_time_limits() {
    let snapshot = production();
    for (stat, kind, expected) in [
        ("stat:cc_resistance", PERCENT, 50),
        ("stat:damage_rate", PERCENT, 120),
        ("stat:speed", FLAT, 86500),
        ("stat:attack", PERCENT, 70),
        ("stat:physical_attack", PERCENT, 70),
        ("stat:physical_attack", FLAT, 86500),
    ] {
        let start = Instant::now();
        let r = equipment_maximum(
            &snapshot,
            &InMemoryUserData::default(),
            &EquipmentMaximumRequest {
                objective: objective(stat, kind),
                pool: MaximumPoolRequest::All,
                scope: standard(),
            },
        )
        .unwrap();
        assert_eq!(r.status, MaximumStatus::Exact, "{stat}/{kind}");
        assert_eq!(r.maximum.unwrap().units, expected * 1_000_000);
        assert!(
            r.work.local_states < 100_000 && r.work.cover_transitions < 500_000,
            "scalar search must remain bounded by local tables and coverage"
        );
        println!(
            "equipment {stat} {kind}: {} | {:.3} ms | prep/local/cover {}/{}/{} | candidates {}",
            r.maximum_text.unwrap(),
            start.elapsed().as_secs_f64() * 1e3,
            r.work.preparation_steps,
            r.work.local_states,
            r.work.cover_transitions,
            r.pool.candidate_count
        );
    }
    for source in [
        ContributionSource::SetBonuses,
        ContributionSource::TotalAccessory,
    ] {
        for (stat, kind, expected) in [
            ("stat:cc_resistance", PERCENT, 141),
            ("stat:damage_rate", PERCENT, 160),
            ("stat:attack", PERCENT, 115),
            ("stat:physical_attack", PERCENT, 115),
        ] {
            let start = Instant::now();
            let r = accessory_maximum(
                &snapshot,
                &InMemoryUserData::default(),
                &AccessoryMaximumRequest {
                    objective: objective(stat, kind),
                    pool: MaximumPoolRequest::All,
                    scope: AccessoryMaximumScope {
                        source,
                        ..Default::default()
                    },
                },
            )
            .unwrap();
            assert_eq!(r.status, MaximumStatus::Exact);
            assert_eq!(r.maximum.unwrap().units, expected * 1_000_000);
            assert!(r.work.local_states < 100_000 && r.work.cover_transitions < 100_000);
            println!(
                "accessory {stat} {kind} {source:?}: {} | {:.3} ms | prep/local/cover {}/{}/{} | candidates {}",
                r.maximum_text.unwrap(),
                start.elapsed().as_secs_f64() * 1e3,
                r.work.preparation_steps,
                r.work.local_states,
                r.work.cover_transitions,
                r.pool.candidate_count
            );
        }
    }
    let r = accessory_maximum(
        &snapshot,
        &InMemoryUserData::default(),
        &AccessoryMaximumRequest {
            objective: objective("stat:agility", FLAT),
            pool: MaximumPoolRequest::All,
            scope: AccessoryMaximumScope {
                source: ContributionSource::TotalAccessory,
                ..Default::default()
            },
        },
    )
    .unwrap();
    assert_eq!(r.maximum.unwrap().units, 227_000_000_000);
    println!(
        "accessory agility total: {} | {} ms | work {} {} {}",
        r.maximum_text.unwrap(),
        r.elapsed_ms,
        r.work.preparation_steps,
        r.work.local_states,
        r.work.cover_transitions
    );
}
/// Deliberately expensive broad Generator comparisons are opt-in. They do NOT certify a maximum
/// if ranking is partial. Uses production caps and reports both completion and structure counts.
#[test]
#[ignore = "release measurement of broad production Generator queries"]
fn production_generator_comparison() {
    let snapshot = production();
    let refs: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| {
            if let Content::EquipmentSetDefinition(d) = c {
                Some(d)
            } else {
                None
            }
        })
        .collect();
    let pool = engine::equipment_pool::catalogue_pool(&refs).unwrap();
    for (stat, kind, threshold) in [
        ("stat:damage_rate", PERCENT, 100.0),
        ("stat:attack", PERCENT, 0.0),
        ("stat:speed", FLAT, 0.0),
        ("stat:physical_attack", FLAT, 0.0),
    ] {
        let q = engine::equipment_generator::GeneratorQuery {
            criteria: vec![engine::semantic_filter::Criterion {
                stat_id: stat.into(),
                kind: Some(kind.into()),
                comparator: engine::semantic_filter::Comparator::Gte,
                value: threshold,
            }],
            match_mode: engine::semantic_filter::MatchMode::All,
            compositions: standard().compositions,
        };
        let start = Instant::now();
        let solver =
            engine::equipment_generator::EquipmentSolver::new(&q, &pool, &refs, &snapshot.stats)
                .unwrap();
        let rank = solver.rank().unwrap();
        println!(
            "Generator Equipment {stat}/{kind} >= {threshold}: {:.3} ms | structures {} | complete {}",
            start.elapsed().as_secs_f64() * 1000.0,
            rank.len(),
            rank.is_complete()
        );
    }
    let refs: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| {
            if let Content::AccessorySetDefinition(d) = c {
                Some(d)
            } else {
                None
            }
        })
        .collect();
    let pool = engine::accessory_pool::catalogue_pool(&refs).unwrap();
    let q = engine::accessory_generator::AccessoryGeneratorQuery {
        criteria: vec![engine::semantic_filter::Criterion {
            stat_id: "stat:cc_resistance".into(),
            kind: Some(PERCENT.into()),
            comparator: engine::semantic_filter::Comparator::Gte,
            value: 60.0,
        }],
        match_mode: engine::semantic_filter::MatchMode::All,
        source: ContributionSource::SetBonuses,
        relevance: engine::accessory_generator::Relevance::AnyValid,
    };
    let start = Instant::now();
    let solver =
        engine::accessory_generator::AccessorySolver::new(&q, &pool, &refs, &snapshot.stats)
            .unwrap();
    let rank = solver.rank().unwrap();
    println!(
        "Generator Accessories CC >= 60: {:.3} ms | structures {} | complete {}",
        start.elapsed().as_secs_f64() * 1000.0,
        rank.len(),
        rank.is_complete()
    );
}
