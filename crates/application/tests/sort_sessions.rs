//! Sort Results through the application: an order is part of what a search is (its session key, its
//! rebuild, its pages and its variants), never a filter, and a same-pool re-sort never reads a
//! Collection again. The independent side of every comparison is the engine fed directly with the
//! explicit pool and the same keys.
use application::{
    accessory_generator as acc, candidate_source::*, catalogue::*, collections,
    desktop::reference_catalogue, equipment_generator as eq, search_session::*, user_data::*,
};
use domain::*;
use engine::{
    accessory_generator::AccessorySolver,
    accessory_pool::catalogue_pool as accessory_catalogue_pool,
    equipment_generator::EquipmentSolver,
    equipment_pool::catalogue_pool as equipment_catalogue_pool,
    sort_order::{AggregateFunction, SortDirection, SortKey, SortTarget},
};
use serde_json::{Value, json};
use std::sync::Arc;

const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";

fn snapshot() -> Arc<CatalogueSnapshot> {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    Arc::new(r.snapshot().unwrap().unwrap())
}
fn gate() -> Arc<ComputeGate> {
    Arc::new(ComputeGate::default())
}
fn eq_defs(snapshot: &CatalogueSnapshot) -> Vec<&EquipmentSetDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::EquipmentSetDefinition(d) => Some(d),
            _ => None,
        })
        .collect()
}
fn acc_defs(snapshot: &CatalogueSnapshot) -> Vec<&AccessorySetDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::AccessorySetDefinition(d) => Some(d),
            _ => None,
        })
        .collect()
}
fn query(stat: &str, value: f64) -> Value {
    json!({"match_mode": "ALL", "criteria": [
        {"stat_id": stat, "comparator": "GTE", "value": value}
    ]})
}
fn stat_key(stat: &str, kind: Option<&str>, direction: SortDirection) -> SortKey {
    SortKey {
        target: SortTarget::Stat {
            stat_id: stat.into(),
            kind: kind.map(str::to_owned),
        },
        direction,
    }
}
fn eq_start(q: &Value, sort: &[SortKey], limit: usize) -> eq::SearchRequest {
    serde_json::from_value(json!({"query": q, "sort": sort, "limit": limit})).unwrap()
}
fn eq_page(
    q: &Value,
    sort: &[SortKey],
    pool: &FrozenPool,
    session: &str,
    page: usize,
    limit: usize,
) -> eq::SearchPageRequest {
    serde_json::from_value(json!({
        "query": q, "sort": sort, "pool": pool, "session": session, "page": page, "limit": limit
    }))
    .unwrap()
}
fn acc_start(q: &Value, sort: &[SortKey], limit: usize) -> acc::SearchRequest {
    serde_json::from_value(json!({"query": q, "sort": sort, "limit": limit})).unwrap()
}
fn ids<T>(combinations: &[T], id: impl Fn(&T) -> &str) -> Vec<String> {
    combinations.iter().map(|c| id(c).to_string()).collect()
}
/// Every combination of a search, page after page, as (id, profiles, variants).
fn eq_all_pages(
    slot: &eq::EquipmentSearches,
    snapshot: &Arc<CatalogueSnapshot>,
    q: &Value,
    sort: &[SortKey],
    first: &eq::SearchPageDto,
    size: usize,
) -> Vec<(String, usize, u64)> {
    let mut found: Vec<_> = first
        .combinations
        .iter()
        .map(|c| (c.id.clone(), c.profile_count, c.variant_count))
        .collect();
    for page in 2..=first.page_count {
        let p = eq::search_page(
            slot,
            snapshot,
            &eq_page(q, sort, &first.pool.frozen, &first.session, page, size),
        )
        .unwrap();
        found.extend(
            p.combinations
                .iter()
                .map(|c| (c.id.clone(), c.profile_count, c.variant_count)),
        );
    }
    found
}

#[test]
fn old_requests_without_sort_parse_and_search_exactly_as_before() {
    let snapshot = snapshot();
    // No `sort`, no `pool`: the request of every earlier version.
    let request: eq::SearchRequest = serde_json::from_value(json!({
        "query": query("stat:attack", 0.0), "limit": 3
    }))
    .unwrap();
    assert!(request.sort.is_empty() && request.pool.is_none());
    let page: eq::SearchPageRequest = serde_json::from_value(json!({
        "query": query("stat:attack", 0.0), "session": "x", "page": 1
    }))
    .unwrap();
    assert!(page.sort.is_empty());
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let pool = application::candidate_source::all_equipment_pool(&snapshot).unwrap();
    let first = eq::start_search(&slot, &snapshot, pool, &request).unwrap();
    assert!(first.order.applied && !first.order.requested && first.order.reason.is_none());
    // The engine without any sort lists the same combinations in the same order.
    let defs = eq_defs(&snapshot);
    let pool = equipment_catalogue_pool(&defs).unwrap();
    let q: eq::GeneratorQuery = serde_json::from_value(query("stat:attack", 0.0)).unwrap();
    let solver = EquipmentSolver::new(&q, &pool, &defs, &snapshot.stats).unwrap();
    let direct = solver.combinations_page(None, 3).unwrap();
    assert_eq!(
        first
            .combinations
            .iter()
            .map(|c| c.profile_count)
            .collect::<Vec<_>>(),
        direct
            .combinations
            .iter()
            .map(|c| c.profiles.len())
            .collect::<Vec<_>>()
    );
    // And an empty sort is the very same search as none.
    let again = eq::start_search(
        &slot,
        &snapshot,
        application::candidate_source::all_equipment_pool(&snapshot).unwrap(),
        &eq_start(&query("stat:attack", 0.0), &[], 3),
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(&first.combinations).unwrap(),
        serde_json::to_value(&again.combinations).unwrap()
    );
}

#[test]
fn a_sorted_search_lists_the_same_results_in_another_order_and_pages_are_slices_of_one_listing() {
    let snapshot = snapshot();
    let q = query("stat:attack", 0.0);
    let by_damage = [stat_key("stat:damage_rate", None, SortDirection::Desc)];
    let pool_of = || application::candidate_source::all_equipment_pool(&snapshot).unwrap();
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let plain = eq::start_search(&slot, &snapshot, pool_of(), &eq_start(&q, &[], 2)).unwrap();
    let plain_all = eq_all_pages(&slot, &snapshot, &q, &[], &plain, 2);
    let sorted =
        eq::start_search(&slot, &snapshot, pool_of(), &eq_start(&q, &by_damage, 2)).unwrap();
    assert!(sorted.order.requested && sorted.order.applied);
    assert_eq!(sorted.total_combinations, plain.total_combinations);
    let sorted_all = eq_all_pages(&slot, &snapshot, &q, &by_damage, &sorted, 2);
    // The same combinations with the same variant counts (profiles may split), maybe another order.
    let key = |v: &[(String, usize, u64)]| {
        let mut v: Vec<_> = v.iter().map(|(id, _, n)| (id.clone(), *n)).collect();
        v.sort();
        v
    };
    assert_eq!(key(&plain_all), key(&sorted_all));
    for ((_, p, _), (_, s, _)) in {
        let mut a = plain_all.clone();
        let mut b = sorted_all.clone();
        a.sort();
        b.sort();
        a.into_iter().zip(b)
    } {
        assert!(s >= p, "a sort can only split profiles");
    }
    // Pages of any size are slices of the one listing.
    for size in [1usize, 3, 5] {
        let again = eq::search_page(
            &slot,
            &snapshot,
            &eq_page(
                &q,
                &by_damage,
                &sorted.pool.frozen,
                &sorted.session,
                1,
                size,
            ),
        )
        .unwrap();
        let all = eq_all_pages(&slot, &snapshot, &q, &by_damage, &again, size);
        assert_eq!(
            all.iter().map(|(id, ..)| id.clone()).collect::<Vec<_>>(),
            sorted_all
                .iter()
                .map(|(id, ..)| id.clone())
                .collect::<Vec<_>>()
        );
    }
    // The independent side: the engine over the explicit pool with the same keys.
    let defs = eq_defs(&snapshot);
    let explicit = equipment_catalogue_pool(&defs).unwrap();
    let engine_query: eq::GeneratorQuery = serde_json::from_value(q.clone()).unwrap();
    let solver =
        EquipmentSolver::new_sorted(&engine_query, &by_damage, &explicit, &defs, &snapshot.stats)
            .unwrap();
    let ranking = solver.rank().unwrap();
    let direct = solver
        .combinations_slice(&ranking, 0, ranking.len())
        .unwrap();
    assert_eq!(direct.combinations.len(), sorted_all.len());
    for (d, (id, profiles, variants)) in direct.combinations.iter().zip(&sorted_all) {
        assert_eq!(&serde_json::to_string(&d.sets).unwrap(), id);
        assert_eq!(d.profiles.len(), *profiles);
        assert_eq!(d.variant_count, *variants);
    }
}

#[test]
fn another_order_is_another_search_and_a_page_is_never_served_for_the_wrong_one() {
    let snapshot = snapshot();
    let q = query("stat:attack", 0.0);
    let by_damage = [stat_key("stat:damage_rate", None, SortDirection::Desc)];
    let by_damage_up = [stat_key("stat:damage_rate", None, SortDirection::Asc)];
    let pool = || application::candidate_source::all_equipment_pool(&snapshot).unwrap();
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let first = eq::start_search(&slot, &snapshot, pool(), &eq_start(&q, &by_damage, 2)).unwrap();
    assert_eq!(slot.builds(), 1);
    // The same order and session: from the session, no ranking.
    eq::search_page(
        &slot,
        &snapshot,
        &eq_page(&q, &by_damage, &first.pool.frozen, &first.session, 2, 2),
    )
    .unwrap();
    assert_eq!(slot.builds(), 1);
    // The same session id asked with another order (or none) is another search: it is ranked for
    // that order and never answered from the session of this one.
    let other = eq::search_page(
        &slot,
        &snapshot,
        &eq_page(&q, &by_damage_up, &first.pool.frozen, &first.session, 1, 2),
    )
    .unwrap();
    assert_eq!(slot.builds(), 2);
    assert_ne!(other.session, first.session);
    let none = eq::search_page(
        &slot,
        &snapshot,
        &eq_page(&q, &[], &first.pool.frozen, &first.session, 1, 2),
    )
    .unwrap();
    assert_eq!(slot.builds(), 3);
    assert_ne!(none.session, first.session);
    // A late request of an older order never displaces the current session.
    assert_eq!(slot.current().unwrap().id, first.session);
    // A new Generate in another order replaces the session; the old session id no longer answers.
    let resorted =
        eq::start_search(&slot, &snapshot, pool(), &eq_start(&q, &by_damage_up, 2)).unwrap();
    assert_eq!(slot.current().unwrap().id, resorted.session);
    assert!(slot.find(&first.session, "anything").is_none());
    // A session that no longer exists is rebuilt IN ITS ORDER (never the default one).
    slot.clear();
    let rebuilt = eq::search_page(
        &slot,
        &snapshot,
        &eq_page(&q, &by_damage_up, &resorted.pool.frozen, "gone", 1, 2),
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(&rebuilt.combinations).unwrap(),
        serde_json::to_value(&resorted.combinations).unwrap()
    );
    assert!(rebuilt.order.applied && rebuilt.order.requested);
}

#[test]
fn variants_of_a_sorted_search_use_its_order_and_a_profile_of_another_order_is_refused() {
    let snapshot = snapshot();
    let q = query("stat:attack", 0.0);
    let sort = [stat_key("stat:damage_rate", None, SortDirection::Desc)];
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let pool = application::candidate_source::all_equipment_pool(&snapshot).unwrap();
    let first = eq::start_search(&slot, &snapshot, pool, &eq_start(&q, &sort, 3)).unwrap();
    let profile = &first.combinations[0].profiles[0];
    let ask = |sort: &[SortKey]| -> eq::VariantsRequest {
        serde_json::from_value(json!({
            "query": q, "sort": sort, "profile": profile.key, "pool": first.pool.frozen,
            "page": 1, "limit": 6
        }))
        .unwrap()
    };
    let window = eq::variants_for_snapshot(&snapshot, &ask(&sort)).unwrap();
    assert_eq!(window.total, profile.variants.count);
    assert!(!window.variants.is_empty());
    // Each variant reports what the order reads from it.
    assert_eq!(window.variants[0].sort_values.len(), 1);
    assert_eq!(window.variants[0].sort_values[0].label, "Damage Rate");
    // The profile key of this order does not describe a profile of the default order.
    let error = eq::variants_for_snapshot(&snapshot, &ask(&[])).unwrap_err();
    assert_eq!(
        error.downcast_ref::<eq::GeneratorError>().map(|e| e.code()),
        Some("INVALID_PROFILE")
    );
    // The request of an earlier version (no sort) still parses.
    let old: eq::VariantsRequest = serde_json::from_value(json!({
        "query": q, "profile": profile.key, "pool": first.pool.frozen
    }))
    .unwrap();
    assert!(old.sort.is_empty());
}

#[test]
fn a_re_sort_over_a_frozen_pool_never_reads_the_collection_again() {
    let snapshot = snapshot();
    let mut repo = InMemoryUserData::default();
    let created =
        collections::create(&snapshot, &mut repo, CollectionDomain::Equipment, "X").unwrap();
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
    let source = CandidateSource::Collection { id: created.id };
    let q = query("stat:attack", 0.0);
    let slot = eq::EquipmentSearches::new("equipment", gate());
    let pool = eq::resolve_source(&snapshot, &repo, &source).unwrap();
    let request: eq::SearchRequest =
        serde_json::from_value(json!({"query": q, "source": source, "limit": 50})).unwrap();
    let first = eq::start_search(&slot, &snapshot, pool, &request).unwrap();
    // The Collection changes afterwards (a third set): a search that already started is unaffected.
    collections::add_member(
        &snapshot,
        &mut repo,
        created.id,
        &CollectionMember {
            content_id: ContentId("equipment_set:yin_yang".into()),
            stage_policy: Some(StagePolicy::AllRegisteredStages),
        },
    )
    .unwrap();
    // Re-sorting asks for exactly the pool the first answer froze.
    let sort = [stat_key("stat:damage_rate", None, SortDirection::Desc)];
    let frozen =
        describe_frozen(&snapshot, &first.pool.frozen, CollectionDomain::Equipment).unwrap();
    let resorted: eq::SearchRequest = serde_json::from_value(json!({
        "query": q, "sort": sort, "pool": first.pool.frozen, "source": source, "limit": 50
    }))
    .unwrap();
    assert_eq!(resorted.pool.as_ref(), Some(&first.pool.frozen));
    let again = eq::start_search(&slot, &snapshot, frozen, &resorted).unwrap();
    assert_eq!(again.pool.frozen, first.pool.frozen);
    assert_eq!(again.total_combinations, first.total_combinations);
    let mut a: Vec<_> = first.combinations.iter().map(|c| c.id.clone()).collect();
    let mut b: Vec<_> = again.combinations.iter().map(|c| c.id.clone()).collect();
    a.sort();
    b.sort();
    assert_eq!(a, b, "the same candidates give the same combinations");
    // Which is what the engine says over the explicit pool of the two sets.
    let defs = eq_defs(&snapshot);
    let explicit: Vec<_> = equipment_catalogue_pool(&defs)
        .unwrap()
        .into_iter()
        .filter(|s| {
            s.set_id.0 == "equipment_set:izanami" || s.set_id.0 == "equipment_set:iron_will"
        })
        .collect();
    let engine_query: eq::GeneratorQuery = serde_json::from_value(q).unwrap();
    let solver =
        EquipmentSolver::new_sorted(&engine_query, &sort, &explicit, &defs, &snapshot.stats)
            .unwrap();
    assert_eq!(solver.rank().unwrap().len(), again.total_combinations);
}

#[test]
fn a_sort_that_needs_more_work_than_the_cap_keeps_the_default_order_and_says_so() {
    let snapshot = snapshot();
    let defs = eq_defs(&snapshot);
    let pool = equipment_catalogue_pool(&defs).unwrap();
    let q = query("stat:attack", 0.0);
    let engine_query: eq::GeneratorQuery = serde_json::from_value(q.clone()).unwrap();
    // Flat stats of the pieces split states: find an order that costs more than the plain search.
    let flat = |s: &str| stat_key(s, Some("ADD_FLAT|ADDITIVE"), SortDirection::Desc);
    let heavy = [
        flat("stat:physical_defense"),
        flat("stat:strategy_defense"),
        flat("stat:speed"),
    ];
    let plain = EquipmentSolver::new(&engine_query, &pool, &defs, &snapshot.stats)
        .unwrap()
        .rank()
        .unwrap();
    let sorted = EquipmentSolver::new_sorted(&engine_query, &heavy, &pool, &defs, &snapshot.stats)
        .unwrap()
        .rank()
        .unwrap();
    let (a, b) = (
        plain.stats().states_processed,
        sorted.stats().states_processed,
    );
    assert!(
        b > a,
        "the fixture must make the order cost more ({a} vs {b})"
    );
    // A cap between the two: the default search fits, the sorted one does not.
    let cap = (a + b) / 2;
    let default = eq::EquipmentSearch::build_capped(
        snapshot.clone(),
        engine_query.clone(),
        cap,
        u64::MAX / 2,
    )
    .unwrap();
    assert!(default.order_complete());
    let search = eq::EquipmentSearch::build_sorted_capped(
        snapshot.clone(),
        engine_query,
        heavy.to_vec(),
        cap,
        u64::MAX / 2,
    )
    .unwrap();
    // Never a partial listing because of an order: the results keep the default order, complete.
    assert!(search.order_complete());
    assert!(search.sort().is_empty());
    assert!(search.order().requested && !search.order().applied);
    assert!(
        search
            .order()
            .reason
            .as_ref()
            .unwrap()
            .contains("default order")
    );
    assert_eq!(search.total_combinations(), default.total_combinations());
    let page = search
        .page("s", 1, 50, true, std::time::Instant::now())
        .unwrap();
    assert!(!page.order.applied && page.order.requested);
    assert_eq!(
        page.combinations[0].profiles[0]
            .representative
            .sort_values
            .len(),
        0
    );
}

#[test]
fn accessory_searches_sort_key_rebuild_and_variants_like_equipment() {
    let snapshot = snapshot();
    let q = query("stat:attack", 0.0);
    let sort = [stat_key("stat:hp", None, SortDirection::Desc)];
    let pool = || application::candidate_source::all_accessory_pool(&snapshot).unwrap();
    let slot = acc::AccessorySearches::new("accessory", gate());
    let plain = acc::start_search(&slot, &snapshot, pool(), &acc_start(&q, &[], 2)).unwrap();
    assert!(plain.order.applied && !plain.order.requested);
    let first = acc::start_search(&slot, &snapshot, pool(), &acc_start(&q, &sort, 2)).unwrap();
    assert!(first.order.requested && first.order.applied);
    assert_eq!(first.total_combinations, plain.total_combinations);
    // The independent side: the engine with the same keys.
    let defs = acc_defs(&snapshot);
    let explicit = accessory_catalogue_pool(&defs).unwrap();
    let engine_query: acc::AccessoryGeneratorQuery = serde_json::from_value(q.clone()).unwrap();
    let solver =
        AccessorySolver::new_sorted(&engine_query, &sort, &explicit, &defs, &snapshot.stats)
            .unwrap();
    let ranking = solver.rank().unwrap();
    let direct = solver.combinations_slice(&ranking, 0, 2).unwrap();
    assert_eq!(
        ids(&first.combinations, |c| &c.id),
        direct
            .combinations
            .iter()
            .map(|c| serde_json::to_string(&c.sets).unwrap())
            .collect::<Vec<_>>()
    );
    // Another order is another session; the same order is the session already there.
    let builds = slot.builds();
    let page = |sort: &[SortKey], session: &str| -> acc::SearchPageRequest {
        serde_json::from_value(json!({
            "query": q, "sort": sort, "pool": first.pool.frozen, "session": session,
            "page": 1, "limit": 2
        }))
        .unwrap()
    };
    acc::search_page(&slot, &snapshot, &page(&sort, &first.session)).unwrap();
    assert_eq!(slot.builds(), builds);
    let other = acc::search_page(
        &slot,
        &snapshot,
        &page(
            &[stat_key("stat:hp", None, SortDirection::Asc)],
            &first.session,
        ),
    )
    .unwrap();
    assert_eq!(slot.builds(), builds + 1);
    assert_ne!(other.session, first.session);
    // Variants of a profile of this order.
    let profile = &first.combinations[0].profiles[0];
    let request: acc::VariantsRequest = serde_json::from_value(json!({
        "query": q, "sort": sort, "profile": profile.key, "pool": first.pool.frozen, "limit": 6
    }))
    .unwrap();
    let window = acc::variants_for_snapshot(&snapshot, &request).unwrap();
    assert_eq!(window.total, profile.variants.count);
    assert_eq!(window.variants[0].sort_values.len(), 1);
    assert_eq!(window.variants[0].sort_values[0].label, "HP");
}

#[test]
fn the_options_say_what_an_order_may_name() {
    let snapshot = snapshot();
    let pool = application::candidate_source::all_equipment_pool(&snapshot).unwrap();
    let options = eq::generator_options_for(&snapshot, &pool).unwrap();
    assert_eq!(options.sort.max_keys, engine::sort_order::MAX_SORT_KEYS);
    // The stats an order can name are the ones a criterion can (plus the aggregates of groups).
    assert!(!options.stats.is_empty());
    // Defense is offered as a group (Highest / Lowest of Physical and Strategy Defense), never as a
    // stat of its own: it is not among the stats a criterion can name.
    let defense = options
        .sort
        .groups
        .iter()
        .find(|g| g.group_id == "group:defense")
        .expect("the Defense group is offered");
    assert_eq!(defense.label, "Defense");
    assert!(!options.stats.iter().any(|s| s.stat_id == "group:defense"));
    for group in &options.sort.groups {
        // A group is offered only if every member is on offer, with the types they share.
        for member in &group.stat_ids {
            assert!(options.stats.iter().any(|s| &s.stat_id == member));
        }
        assert!(!group.kinds.is_empty());
    }
    let accessories = application::candidate_source::all_accessory_pool(&snapshot).unwrap();
    let a = acc::generator_options_for(&snapshot, &accessories).unwrap();
    assert_eq!(a.sort_bonus.max_keys, a.sort_total.max_keys);
    // The options serialize with the shape the screen reads.
    let json = serde_json::to_value(&options).unwrap();
    assert!(json["sort"]["max_keys"].is_number() && json["sort"]["groups"].is_array());
    let _ = (AggregateFunction::Highest, PERCENT);
}
