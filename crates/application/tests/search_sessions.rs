//! M9.2: Generate ranks once and keeps the ranking as the Generator's search session; every other
//! page is expanded from it. These tests pin the contract of both Generators: the pages are those
//! the stateless cursor walk lists, a page never ranks again, a new search replaces the session, a
//! session that no longer exists is rebuilt, and a partial ranking is told apart from an empty one.
use application::candidate_source::ResolvedPoolDto;
use application::{
    accessory_generator as acc, catalogue::*, desktop::reference_catalogue,
    equipment_generator as eq, search_session::*,
};
use serde_json::{Value, json};
use std::sync::Arc;

fn snapshot() -> Arc<CatalogueSnapshot> {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    Arc::new(r.snapshot().unwrap().unwrap())
}
fn eq_all(snapshot: &CatalogueSnapshot) -> ResolvedPoolDto {
    application::candidate_source::all_equipment_pool(snapshot).unwrap()
}
fn acc_all(snapshot: &CatalogueSnapshot) -> ResolvedPoolDto {
    application::candidate_source::all_accessory_pool(snapshot).unwrap()
}
fn gate() -> Arc<ComputeGate> {
    Arc::new(ComputeGate::default())
}
fn eq_query(value: f64) -> Value {
    json!({"match_mode": "ALL", "criteria": [
        {"stat_id": "stat:attack", "comparator": "GTE", "value": value}
    ]})
}
fn acc_query(value: f64) -> Value {
    json!({"match_mode": "ALL", "criteria": [
        {"stat_id": "stat:attack", "comparator": "GTE", "value": value}
    ]})
}
fn eq_start(query: Value, limit: usize) -> eq::SearchRequest {
    serde_json::from_value(json!({"query": query, "limit": limit})).unwrap()
}
fn eq_page(query: Value, session: &str, page: usize, limit: usize) -> eq::SearchPageRequest {
    serde_json::from_value(
        json!({"query": query, "session": session, "page": page, "limit": limit}),
    )
    .unwrap()
}
fn acc_start(query: Value, limit: usize) -> acc::SearchRequest {
    serde_json::from_value(json!({"query": query, "limit": limit})).unwrap()
}
fn acc_page(query: Value, session: &str, page: usize, limit: usize) -> acc::SearchPageRequest {
    serde_json::from_value(
        json!({"query": query, "session": session, "page": page, "limit": limit}),
    )
    .unwrap()
}
fn combos<T: serde::Serialize>(page: &T) -> Value {
    serde_json::to_value(page).unwrap()
}

/// What the stateless cursor walk lists, `limit` combinations at a time.
fn eq_walked(snapshot: &Arc<CatalogueSnapshot>, query: &Value, limit: usize) -> Vec<Value> {
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    let _ = snapshot;
    let mut found = vec![];
    let mut cursor = Value::Null;
    loop {
        let request: eq::GenerateRequest =
            serde_json::from_value(json!({"query": query, "cursor": cursor, "limit": limit}))
                .unwrap();
        let page = eq::generate(&repo, &request).unwrap();
        found.extend(page.combinations.iter().map(combos));
        match page.next_cursor {
            Some(next) => cursor = serde_json::to_value(next).unwrap(),
            None => return found,
        }
    }
}
fn acc_walked(query: &Value, limit: usize) -> Vec<Value> {
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    let mut found = vec![];
    let mut cursor = Value::Null;
    loop {
        let request: acc::GenerateRequest =
            serde_json::from_value(json!({"query": query, "cursor": cursor, "limit": limit}))
                .unwrap();
        let page = acc::generate(&repo, &request).unwrap();
        found.extend(page.combinations.iter().map(combos));
        match page.next_cursor {
            Some(next) => cursor = serde_json::to_value(next).unwrap(),
            None => return found,
        }
    }
}

// -- Equipment ---------------------------------------------------------------------------------------

#[test]
fn equipment_generate_ranks_once_keeps_the_session_and_answers_page_one_with_the_totals() {
    let snapshot = snapshot();
    let slot = eq::EquipmentSearches::new("equipment", gate());
    assert!(slot.current().is_none());
    let first = eq::start_search(
        &slot,
        &snapshot,
        eq_all(&snapshot),
        &eq_start(eq_query(0.0), 2),
    )
    .unwrap();
    assert_eq!(slot.builds(), 1);
    assert!(!first.session.is_empty() && first.session.starts_with("equipment-"));
    assert_eq!(first.page, 1);
    assert_eq!(first.page_size, 2);
    assert!(first.order_complete);
    // The number of pages is known from the first answer.
    assert!(
        first.total_combinations >= 5,
        "the seed catalogue is big enough for several pages"
    );
    assert_eq!(first.page_count, first.total_combinations.div_ceil(2));
    assert_eq!(first.combinations.len(), 2);
    assert_eq!(first.counts.combinations, 2);
    assert!(first.stats.states_processed > 0 && first.stats.pool_size > 0);
    let kept = slot.current().unwrap();
    assert_eq!(kept.id, first.session);
    assert_eq!(kept.value.total_combinations(), first.total_combinations);
    assert!(kept.value.order_complete());
    assert_eq!(
        kept.value.retained_bytes(),
        first.total_combinations
            * engine::equipment_generator::StructuralRanking::bytes_per_entry()
    );
}

#[test]
fn equipment_pages_from_the_session_are_the_stateless_listing_and_never_rank_again() {
    let snapshot = snapshot();
    for (query, size) in [(eq_query(0.0), 2), (eq_query(40.0), 1), (eq_query(0.0), 7)] {
        let slot = eq::EquipmentSearches::new("equipment", gate());
        let first = eq::start_search(
            &slot,
            &snapshot,
            eq_all(&snapshot),
            &eq_start(query.clone(), size),
        )
        .unwrap();
        let mut listing: Vec<Value> = first.combinations.iter().map(combos).collect();
        for page in 2..=first.page_count {
            let next = eq::search_page(
                &slot,
                &snapshot,
                &eq_page(query.clone(), &first.session, page, size),
            )
            .unwrap();
            assert_eq!(next.session, first.session);
            assert_eq!(next.page, page);
            assert_eq!(next.total_combinations, first.total_combinations);
            assert_eq!(next.page_count, first.page_count);
            assert_eq!(next.order_complete, first.order_complete);
            listing.extend(next.combinations.iter().map(combos));
        }
        // Same combinations, same order and the same profiles as the cursor walk.
        assert_eq!(listing, eq_walked(&snapshot, &query, size));
        assert_eq!(listing.len(), first.total_combinations);
        // One ranking served every page.
        assert_eq!(slot.builds(), 1);
    }
}

#[test]
fn equipment_previous_and_next_are_stable_and_a_page_is_the_same_whenever_it_is_asked() {
    let snapshot = snapshot();
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let query = eq_query(0.0);
    let first = eq::start_search(
        &slot,
        &snapshot,
        eq_all(&snapshot),
        &eq_start(query.clone(), 2),
    )
    .unwrap();
    let ask = |page: usize| {
        let page = eq::search_page(
            &slot,
            &snapshot,
            &eq_page(query.clone(), &first.session, page, 2),
        )
        .unwrap();
        combos(&page.combinations)
    };
    let (p2, p3) = (ask(2), ask(3));
    assert_eq!(ask(2), p2);
    assert_eq!(ask(3), p3);
    assert_eq!(ask(1), combos(&first.combinations));
    assert_ne!(p2, p3);
    assert_eq!(slot.builds(), 1);
}

#[test]
fn a_page_past_the_end_is_refused_and_an_empty_ranking_has_a_first_page() {
    let snapshot = snapshot();
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let query = eq_query(0.0);
    let first = eq::start_search(
        &slot,
        &snapshot,
        eq_all(&snapshot),
        &eq_start(query.clone(), 5),
    )
    .unwrap();
    let past = eq::search_page(
        &slot,
        &snapshot,
        &eq_page(query.clone(), &first.session, first.page_count + 1, 5),
    )
    .err()
    .unwrap();
    assert_eq!(
        past.downcast_ref::<eq::GeneratorError>().unwrap().code(),
        "INVALID_PAGE"
    );
    let zero = eq::search_page(&slot, &snapshot, &eq_page(query, &first.session, 0, 5))
        .err()
        .unwrap();
    assert_eq!(
        zero.downcast_ref::<eq::GeneratorError>().unwrap().code(),
        "INVALID_PAGE"
    );
    // A query nobody satisfies: complete, zero structures, page 1 exists and is empty.
    let none = eq::start_search(
        &slot,
        &snapshot,
        eq_all(&snapshot),
        &eq_start(eq_query(1.0e6), 5),
    )
    .unwrap();
    assert!(none.order_complete);
    assert_eq!(none.total_combinations, 0);
    assert_eq!(none.page_count, 0);
    assert!(none.combinations.is_empty());
}

#[test]
fn a_new_generate_replaces_the_session_and_a_stale_page_request_cannot_displace_it() {
    let snapshot = snapshot();
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let a = eq_query(0.0);
    let b = eq_query(40.0);
    let first_a =
        eq::start_search(&slot, &snapshot, eq_all(&snapshot), &eq_start(a.clone(), 2)).unwrap();
    let first_b =
        eq::start_search(&slot, &snapshot, eq_all(&snapshot), &eq_start(b.clone(), 2)).unwrap();
    assert_ne!(first_a.session, first_b.session);
    assert_eq!(slot.current().unwrap().id, first_b.session);
    assert_eq!(slot.builds(), 2);
    // A late request of the old search still gets a correct page (its ranking is rebuilt for it)
    // but does not displace the new session.
    let late = eq::search_page(
        &slot,
        &snapshot,
        &eq_page(a.clone(), &first_a.session, 2, 2),
    )
    .unwrap();
    assert_eq!(late.total_combinations, first_a.total_combinations);
    assert_eq!(slot.current().unwrap().id, first_b.session);
    assert_eq!(slot.builds(), 3);
    // The new session keeps serving without ranking.
    eq::search_page(&slot, &snapshot, &eq_page(b, &first_b.session, 1, 2)).unwrap();
    assert_eq!(slot.builds(), 3);
}

#[test]
fn a_session_that_no_longer_exists_is_rebuilt_transparently_with_identical_results() {
    let snapshot = snapshot();
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let query = eq_query(0.0);
    let first = eq::start_search(
        &slot,
        &snapshot,
        eq_all(&snapshot),
        &eq_start(query.clone(), 2),
    )
    .unwrap();
    let before = eq::search_page(
        &slot,
        &snapshot,
        &eq_page(query.clone(), &first.session, 3, 2),
    )
    .unwrap();
    slot.clear();
    assert!(slot.current().is_none());
    let after = eq::search_page(
        &slot,
        &snapshot,
        &eq_page(query.clone(), &first.session, 3, 2),
    )
    .unwrap();
    assert_eq!(combos(&after.combinations), combos(&before.combinations));
    assert_eq!(after.total_combinations, first.total_combinations);
    assert_ne!(
        after.session, first.session,
        "the rebuilt session has its own identifier"
    );
    assert_eq!(slot.current().unwrap().id, after.session);
    assert_eq!(slot.builds(), 2);
    // A made-up identifier is just a session that does not exist.
    let invented = eq::search_page(&slot, &snapshot, &eq_page(query, "nonsense", 1, 2)).unwrap();
    assert_eq!(invented.total_combinations, first.total_combinations);
}

#[test]
fn a_partial_ranking_says_so_and_an_empty_partial_ranking_is_not_a_proof_of_nothing() {
    let snapshot = snapshot();
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let query = eq_query(0.0);
    let q: eq::GeneratorQuery = serde_json::from_value(query.clone()).unwrap();
    // Cut before the first candidate completes: N = 0, the order is not complete.
    let entry = slot
        .start("capped".into(), || {
            eq::EquipmentSearch::build_capped(snapshot.clone(), q.clone(), 1, 1)
        })
        .unwrap();
    let page = entry
        .value
        .page(&entry.id, 1, 5, true, std::time::Instant::now())
        .unwrap();
    assert!(!page.order_complete);
    assert_eq!(page.total_combinations, 0);
    assert_eq!(page.page_count, 0);
    assert!(page.combinations.is_empty());
    // A partial ranking with some structures: the total is what was examined.
    let some = slot
        .start("capped-some".into(), || {
            eq::EquipmentSearch::build_capped(snapshot.clone(), q.clone(), 400, 1_000_000_000)
        })
        .unwrap();
    let page = some
        .value
        .page(&some.id, 1, 2, true, std::time::Instant::now())
        .unwrap();
    let full = eq::start_search(&slot, &snapshot, eq_all(&snapshot), &eq_start(query, 2)).unwrap();
    assert!(page.total_combinations <= full.total_combinations);
    assert_eq!(page.page_count, page.total_combinations.div_ceil(2));
    assert_eq!(
        page.order_complete,
        page.total_combinations == full.total_combinations
    );
}

#[test]
fn concrete_variants_work_from_the_shared_snapshot_exactly_as_before() {
    let snapshot = snapshot();
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let query = eq_query(40.0);
    let first = eq::start_search(
        &slot,
        &snapshot,
        eq_all(&snapshot),
        &eq_start(query.clone(), 5),
    )
    .unwrap();
    let profile = &first.combinations[0].profiles[0];
    let request = eq::VariantsRequest {
        sort: vec![],
        pool: Default::default(),
        query: serde_json::from_value(query).unwrap(),
        profile: profile.key.clone(),
        page: Some(1),
        limit: Some(4),
    };
    let from_repo = eq::variants(&repo, &request).unwrap();
    let from_snapshot = eq::variants_for_snapshot(&snapshot, &request).unwrap();
    assert_eq!(combos(&from_repo.variants), combos(&from_snapshot.variants));
    assert_eq!(from_repo.total, from_snapshot.total);
    assert!(from_snapshot.total >= 1);
}

// -- Accessories -------------------------------------------------------------------------------------

#[test]
fn accessory_generate_ranks_once_and_its_pages_are_the_stateless_listing() {
    let snapshot = snapshot();
    for (query, size) in [(acc_query(0.0), 3), (acc_query(30.0), 4)] {
        let slot = acc::AccessorySearches::new("accessory", gate());
        let first = acc::start_search(
            &slot,
            &snapshot,
            acc_all(&snapshot),
            &acc_start(query.clone(), size),
        )
        .unwrap();
        assert_eq!(slot.builds(), 1);
        assert!(first.session.starts_with("accessory-"));
        assert!(first.order_complete);
        assert_eq!(first.page_count, first.total_combinations.div_ceil(size));
        let mut listing: Vec<Value> = first.combinations.iter().map(combos).collect();
        for page in 2..=first.page_count {
            let next = acc::search_page(
                &slot,
                &snapshot,
                &acc_page(query.clone(), &first.session, page, size),
            )
            .unwrap();
            assert_eq!(next.total_combinations, first.total_combinations);
            listing.extend(next.combinations.iter().map(combos));
        }
        assert_eq!(listing, acc_walked(&query, size));
        assert_eq!(listing.len(), first.total_combinations);
        assert_eq!(slot.builds(), 1, "no page ranked again");
        let kept = slot.current().unwrap();
        assert_eq!(
            kept.value.retained_bytes(),
            first.total_combinations
                * engine::accessory_generator::StructuralRanking::bytes_per_entry()
        );
    }
}

#[test]
fn accessory_sessions_replace_rebuild_and_report_partial_rankings_like_equipment() {
    let snapshot = snapshot();
    let slot = acc::AccessorySearches::new("accessory", gate());
    let a = acc_query(0.0);
    let b = acc_query(30.0);
    let first_a = acc::start_search(
        &slot,
        &snapshot,
        acc_all(&snapshot),
        &acc_start(a.clone(), 3),
    )
    .unwrap();
    let first_b = acc::start_search(
        &slot,
        &snapshot,
        acc_all(&snapshot),
        &acc_start(b.clone(), 3),
    )
    .unwrap();
    assert_eq!(slot.current().unwrap().id, first_b.session);
    let late = acc::search_page(
        &slot,
        &snapshot,
        &acc_page(a.clone(), &first_a.session, 2, 3),
    )
    .unwrap();
    assert_eq!(late.total_combinations, first_a.total_combinations);
    assert_eq!(slot.current().unwrap().id, first_b.session);
    // After the session is gone, the same page comes back identical.
    let before = acc::search_page(
        &slot,
        &snapshot,
        &acc_page(b.clone(), &first_b.session, 2, 3),
    )
    .unwrap();
    slot.clear();
    let after = acc::search_page(&slot, &snapshot, &acc_page(b, &first_b.session, 2, 3)).unwrap();
    assert_eq!(combos(&after.combinations), combos(&before.combinations));
    // Partial ranking with N = 0.
    let q: acc::AccessoryGeneratorQuery = serde_json::from_value(a).unwrap();
    let entry = slot
        .start("capped".into(), || {
            acc::AccessorySearch::build_capped(snapshot.clone(), q.clone(), 1, 1)
        })
        .unwrap();
    let page = entry
        .value
        .page(&entry.id, 1, 10, true, std::time::Instant::now())
        .unwrap();
    assert!(!page.order_complete && page.total_combinations == 0 && page.page_count == 0);
    assert!(page.combinations.is_empty());
}

#[test]
fn accessory_variants_work_from_the_shared_snapshot_exactly_as_before() {
    let snapshot = snapshot();
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    let slot = acc::AccessorySearches::new("accessory", gate());
    let query = acc_query(30.0);
    let first = acc::start_search(
        &slot,
        &snapshot,
        acc_all(&snapshot),
        &acc_start(query.clone(), 5),
    )
    .unwrap();
    let profile = &first.combinations[0].profiles[0];
    let request = acc::VariantsRequest {
        sort: vec![],
        pool: Default::default(),
        query: serde_json::from_value(query).unwrap(),
        profile: profile.key.clone(),
        page: Some(1),
        limit: Some(4),
    };
    let from_repo = acc::variants(&repo, &request).unwrap();
    let from_snapshot = acc::variants_for_snapshot(&snapshot, &request).unwrap();
    assert_eq!(combos(&from_repo.variants), combos(&from_snapshot.variants));
    assert_eq!(from_repo.total, from_snapshot.total);
}

// -- Latest wins and the shared gate, with the real Generators ---------------------------------------

fn superseded<T>(result: &Result<T, Box<dyn std::error::Error + Send + Sync>>) -> bool {
    matches!(result, Err(e) if e.downcast_ref::<SearchSuperseded>().is_some())
}

/// The gate is held by "a ranking in progress" while query A and then query B are started on the
/// same Generator, and an Equipment search is started on the other one. Nothing may build until the
/// gate is free; then only the latest query of each Generator builds, A never publishes anything over
/// B, and the other Generator's ranking waits for its turn instead of running beside it.
#[test]
fn latest_wins_with_real_generators_and_one_ranking_runs_at_a_time() {
    use std::{thread, time::Duration};
    let snapshot = snapshot();
    let gate = gate();
    let accessories = Arc::new(acc::AccessorySearches::new("accessory", gate.clone()));
    let equipment = Arc::new(eq::EquipmentSearches::new("equipment", gate.clone()));
    let held = gate.acquire();
    let spawn_acc = |query: Value| {
        let (slot, snapshot) = (accessories.clone(), snapshot.clone());
        thread::spawn(move || {
            acc::start_search(&slot, &snapshot, acc_all(&snapshot), &acc_start(query, 3))
        })
    };
    let a = spawn_acc(acc_query(0.0));
    thread::sleep(Duration::from_millis(80));
    let b = spawn_acc(acc_query(30.0));
    thread::sleep(Duration::from_millis(80));
    let other = {
        let (slot, snapshot) = (equipment.clone(), snapshot.clone());
        thread::spawn(move || {
            eq::start_search(
                &slot,
                &snapshot,
                eq_all(&snapshot),
                &eq_start(eq_query(0.0), 2),
            )
        })
    };
    thread::sleep(Duration::from_millis(150));
    assert_eq!(
        accessories.builds() + equipment.builds(),
        0,
        "nothing ranks while the gate is busy"
    );
    assert!(accessories.current().is_none() && equipment.current().is_none());
    drop(held);
    let a = a.join().unwrap();
    let b = b.join().unwrap().unwrap();
    let other = other.join().unwrap().unwrap();
    assert!(superseded(&a), "A is abandoned and publishes nothing");
    assert_eq!(
        accessories.builds(),
        1,
        "A never ranked: it was replaced before the gate"
    );
    let kept = accessories.current().unwrap();
    assert_eq!(kept.id, b.session, "B is the visible session");
    assert_eq!(b.total_combinations, acc_walked(&acc_query(30.0), 50).len());
    assert_eq!(equipment.builds(), 1);
    assert_eq!(equipment.current().unwrap().id, other.session);
}
