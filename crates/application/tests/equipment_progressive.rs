use application::{
    candidate_source,
    catalogue::*,
    desktop::reference_catalogue,
    equipment_generator as ag,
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
fn complete(slot: &ag::EquipmentSearches, id: &str, resume: bool) -> ag::SearchPageDto {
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
    let slot = ag::EquipmentSearches::new("equipment", Arc::new(ComputeGate::default()));
    let asked = request();
    let initial = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_equipment_pool(&snapshot).unwrap(),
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
    let reference = ag::EquipmentSearch::build(snapshot.clone(), asked.query.clone()).unwrap();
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
    let slot = ag::EquipmentSearches::new("equipment", Arc::new(ComputeGate::default()));
    let asked = request();
    let a = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_equipment_pool(&snapshot).unwrap(),
        &asked,
    )
    .unwrap();
    let b = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_equipment_pool(&snapshot).unwrap(),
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
    let slot = ag::EquipmentSearches::new("equipment", Arc::new(ComputeGate::default()));
    let mut asked = request();
    let first = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_equipment_pool(&snapshot).unwrap(),
        &asked,
    )
    .unwrap();
    asked.query.criteria[0].stat_id = "stat:does_not_exist".into();
    assert!(
        ag::start_progressive(
            &slot,
            &snapshot,
            candidate_source::all_equipment_pool(&snapshot).unwrap(),
            &asked
        )
        .is_err()
    );
    assert_eq!(slot.current().unwrap().id, first.session);
    assert!(complete(&slot, &first.session, false).order_complete);
}

#[test]
fn a_resource_limit_is_terminal_incomplete_and_never_certifies_an_empty_answer() {
    let snapshot = snapshot();
    let slot = ag::EquipmentSearches::new("equipment", Arc::new(ComputeGate::default()));
    let asked = request();
    let pool = candidate_source::all_equipment_pool(&snapshot).unwrap();
    let entry = slot
        .start("resource-test".into(), || {
            ag::EquipmentSearch::build_progressive(
                snapshot,
                asked.query,
                asked.sort,
                pool,
                3,
                engine::equipment_generator::progressive::ResourceLimits {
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
    let slot = ag::EquipmentSearches::new("equipment", Arc::new(ComputeGate::default()));
    let asked = request();
    let first = ag::start_progressive(
        &slot,
        &snapshot,
        candidate_source::all_equipment_pool(&snapshot).unwrap(),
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
