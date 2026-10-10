use application::{
    accessory_generator as ag, candidate_source,
    catalogue::*,
    desktop::reference_catalogue,
    search_session::{ComputeGate, GeneratorStatus},
};
use serde_json::{Value, json};
use std::sync::Arc;
fn snapshot() -> Arc<CatalogueSnapshot> {
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    Arc::new(repo.snapshot().unwrap().unwrap())
}
fn request() -> ag::SearchRequest {
    serde_json::from_value(json!({"query":{"match_mode":"ALL","criteria":[{"stat_id":"stat:attack","comparator":"GTE","value":0}]},"limit":3})).unwrap()
}
fn complete(slot: &ag::AccessorySearches, id: &str, resume: bool) -> ag::SearchPageDto {
    let mut resumed = resume;
    loop {
        let page = ag::advance(
            slot,
            ag::BatchRequest {
                session: id.into(),
                operations: 2_000_000,
                resume: resumed,
            },
        )
        .unwrap();
        resumed = false;
        if page.progress.as_ref().unwrap().status != GeneratorStatus::Running {
            return page;
        }
    }
}
#[test]
fn cancel_resume_and_final_pages_match_the_existing_exact_session() {
    let snapshot = snapshot();
    let slot = ag::AccessorySearches::new("accessory", Arc::new(ComputeGate::default()));
    let asked = request();
    let initial = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_accessory_pool(&snapshot).unwrap(),
        &asked,
    )
    .unwrap();
    assert_eq!(
        initial.progress.as_ref().unwrap().status,
        GeneratorStatus::Running
    );
    assert!(!initial.order_complete);
    let partial = ag::advance(
        &slot,
        ag::BatchRequest {
            session: initial.session.clone(),
            operations: 7,
            resume: false,
        },
    )
    .unwrap();
    let cancelled = ag::cancel(
        &slot,
        ag::CancelRequest {
            session: initial.session.clone(),
        },
    )
    .unwrap();
    assert_eq!(
        cancelled.progress.as_ref().unwrap().status,
        GeneratorStatus::Cancelled
    );
    assert_eq!(
        cancelled.stats.transitions_considered,
        partial.stats.transitions_considered
    );
    let parked = ag::advance(
        &slot,
        ag::BatchRequest {
            session: initial.session.clone(),
            operations: 2_000_000,
            resume: false,
        },
    )
    .unwrap();
    assert_eq!(
        parked.stats.transitions_considered,
        partial.stats.transitions_considered
    );
    let final_page = complete(&slot, &initial.session, true);
    assert!(final_page.order_complete);
    assert_eq!(
        final_page.progress.as_ref().unwrap().status,
        GeneratorStatus::Complete
    );
    let reference = ag::AccessorySearch::build(snapshot.clone(), asked.query.clone()).unwrap();
    assert_eq!(
        final_page.total_combinations,
        reference.total_combinations()
    );
    for number in 1..=final_page.page_count {
        let actual = ag::progressive_page(
            &slot,
            &snapshot,
            &ag::SearchPageRequest {
                query: asked.query.clone(),
                sort: vec![],
                pool: initial.pool.frozen.clone(),
                session: initial.session.clone(),
                page: number,
                limit: Some(3),
            },
        )
        .unwrap();
        let expected = reference
            .page("oracle", number, 3, false, std::time::Instant::now())
            .unwrap();
        let serialize = |page: &ag::SearchPageDto| -> Value {
            serde_json::to_value(&page.combinations).unwrap()
        };
        assert_eq!(serialize(&actual), serialize(&expected));
    }
    assert_eq!(slot.builds(), 1);
}
#[test]
fn replaced_and_invalidated_workers_never_publish_or_resume() {
    let snapshot = snapshot();
    let slot = ag::AccessorySearches::new("accessory", Arc::new(ComputeGate::default()));
    let asked = request();
    let a = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_accessory_pool(&snapshot).unwrap(),
        &asked,
    )
    .unwrap();
    let b = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_accessory_pool(&snapshot).unwrap(),
        &asked,
    )
    .unwrap();
    assert!(
        ag::advance(
            &slot,
            ag::BatchRequest {
                session: a.session,
                operations: 1,
                resume: true
            }
        )
        .is_err()
    );
    slot.invalidate(snapshot.revision + 1);
    assert!(ag::cancel(&slot, ag::CancelRequest { session: b.session }).is_err());
}
#[test]
fn invalid_query_does_not_displace_the_live_continuation() {
    let snapshot = snapshot();
    let slot = ag::AccessorySearches::new("accessory", Arc::new(ComputeGate::default()));
    let mut asked = request();
    let first = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_accessory_pool(&snapshot).unwrap(),
        &asked,
    )
    .unwrap();
    asked.query.criteria[0].stat_id = "stat:does_not_exist".into();
    assert!(
        ag::start_progressive(
            &slot,
            &snapshot,
            candidate_source::all_accessory_pool(&snapshot).unwrap(),
            &asked
        )
        .is_err()
    );
    assert_eq!(slot.current().unwrap().id, first.session);
    assert!(complete(&slot, &first.session, false).order_complete);
}

#[test]
#[ignore = "production catalogue measurement: run in release with --ignored --nocapture"]
fn production_lax_query_completes_and_matches_independent_frozen_pool_partitions() {
    use domain::AccessorySlot;
    use engine::accessory_generator::AccessorySolver;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let snapshot = Arc::new(
        load_catalogue(&root, &root.join("catalogue.json"))
            .unwrap()
            .snapshot()
            .clone(),
    );
    let asked = request();
    let definitions: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|content| {
            if let domain::Content::AccessorySetDefinition(definition) = content {
                Some(definition)
            } else {
                None
            }
        })
        .collect();
    let pool = engine::accessory_pool::catalogue_pool(&definitions).unwrap();
    let slot = ag::AccessorySearches::new("accessory", Arc::new(ComputeGate::default()));
    let started = std::time::Instant::now();
    let initial = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_accessory_pool(&snapshot).unwrap(),
        &asked,
    )
    .unwrap();
    let mut last_count = 0;
    let mut batches = 0;
    let final_page = loop {
        let page = ag::advance(
            &slot,
            ag::BatchRequest {
                session: initial.session.clone(),
                operations: 100_000,
                resume: false,
            },
        )
        .unwrap();
        assert!(page.total_combinations >= last_count);
        last_count = page.total_combinations;
        batches += 1;
        if page.progress.as_ref().unwrap().status != GeneratorStatus::Running {
            break page;
        }
    };
    println!(
        "progressive lax: {} structures, {} batches, {:.3}s, states {}, transitions {}, status {:?}",
        final_page.total_combinations,
        batches,
        started.elapsed().as_secs_f64(),
        final_page.stats.states_processed,
        final_page.stats.transitions_considered,
        final_page.progress.as_ref().unwrap().status
    );
    assert!(
        final_page.order_complete,
        "{:?}",
        final_page.progress.as_ref().unwrap().reason
    );
    // Independent reference: constrain the physical pool, use the unchanged monolithic DP,
    // and add the exact counts of disjoint Force-set pools. It does not use FirstSet or the
    // progressive ranking path. The giant full-query DP is deliberately not materialized.
    let mut expected = 0;
    for definition in &definitions {
        let restricted: Vec<_> = pool
            .iter()
            .filter(|selection| {
                let d = definitions
                    .iter()
                    .find(|d| d.id == selection.set_id)
                    .unwrap();
                let piece = d
                    .pieces
                    .iter()
                    .find(|p| p.id == selection.piece_id)
                    .unwrap();
                !matches!(
                    piece.slot,
                    AccessorySlot::Headband | AccessorySlot::Necklace
                ) || selection.set_id == definition.id
            })
            .cloned()
            .collect();
        let ranking =
            AccessorySolver::new(&asked.query, &restricted, &definitions, &snapshot.stats)
                .unwrap()
                .rank()
                .unwrap();
        assert!(ranking.is_complete());
        expected += ranking.len();
    }
    println!("independent old-DP count: {expected}");
    assert_eq!(final_page.total_combinations, expected);
}

#[test]
fn a_resource_limit_is_terminal_incomplete_and_never_certifies_an_empty_answer() {
    let snapshot = snapshot();
    let slot = ag::AccessorySearches::new("accessory", Arc::new(ComputeGate::default()));
    let asked = request();
    let pool = candidate_source::all_accessory_pool(&snapshot).unwrap();
    let entry = slot
        .start("resource-test".into(), || {
            ag::AccessorySearch::build_progressive(
                snapshot,
                asked.query,
                asked.sort,
                pool,
                3,
                engine::accessory_generator::progressive::ResourceLimits {
                    partition_states: 1,
                    ..Default::default()
                },
            )
        })
        .unwrap();
    let page = complete(&slot, &entry.id, false);
    assert_eq!(
        page.progress.as_ref().unwrap().status,
        GeneratorStatus::Incomplete
    );
    assert!(
        page.progress
            .as_ref()
            .unwrap()
            .reason
            .as_ref()
            .unwrap()
            .contains("resource limit")
    );
    assert!(!page.order_complete);
    assert_eq!(page.total_combinations, 0);
    let resumed = complete(&slot, &entry.id, true);
    assert_eq!(
        resumed.progress.as_ref().unwrap().status,
        GeneratorStatus::Incomplete
    );
    assert_eq!(
        resumed.stats.transitions_considered,
        page.stats.transitions_considered
    );
}

#[test]
fn existing_provisional_pages_keep_their_entries_through_batches_and_cancellation() {
    let snapshot = snapshot();
    let slot = ag::AccessorySearches::new("accessory", Arc::new(ComputeGate::default()));
    let asked = request();
    let first = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_accessory_pool(&snapshot).unwrap(),
        &asked,
    )
    .unwrap();
    let mut found = ag::progressive_page(
        &slot,
        &snapshot,
        &ag::SearchPageRequest {
            query: asked.query.clone(),
            sort: vec![],
            pool: first.pool.frozen.clone(),
            session: first.session.clone(),
            page: 1,
            limit: Some(3),
        },
    )
    .unwrap();
    while found.total_combinations < 6
        && found.progress.as_ref().unwrap().status == GeneratorStatus::Running
    {
        found = ag::advance(
            &slot,
            ag::BatchRequest {
                session: first.session.clone(),
                operations: 23,
                resume: false,
            },
        )
        .unwrap();
    }
    assert!(!found.order_complete);
    assert!(found.page_count >= 2);
    let request = ag::SearchPageRequest {
        query: asked.query,
        sort: vec![],
        pool: first.pool.frozen,
        session: first.session.clone(),
        page: 2,
        limit: Some(3),
    };
    let before = ag::progressive_page(&slot, &snapshot, &request).unwrap();
    let json = |p: &ag::SearchPageDto| serde_json::to_value(&p.combinations).unwrap();
    for _ in 0..5 {
        let next = ag::advance(
            &slot,
            ag::BatchRequest {
                session: first.session.clone(),
                operations: 23,
                resume: false,
            },
        )
        .unwrap();
        assert!(!next.order_complete);
    }
    assert_eq!(
        json(&before),
        json(&ag::progressive_page(&slot, &snapshot, &request).unwrap())
    );
    ag::cancel(
        &slot,
        ag::CancelRequest {
            session: first.session,
        },
    )
    .unwrap();
    let cancelled = ag::progressive_page(&slot, &snapshot, &request).unwrap();
    assert_eq!(
        cancelled.progress.unwrap().status,
        GeneratorStatus::Cancelled
    );
    assert_eq!(
        json(&before),
        json(&ag::progressive_page(&slot, &snapshot, &request).unwrap())
    );
}
