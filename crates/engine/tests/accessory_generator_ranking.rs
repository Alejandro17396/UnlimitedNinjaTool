//! M9.2: the ranking of the Structural Combinations is made once (`rank`) and pages are expanded
//! from it (`combinations_slice`) without ranking again. Nothing about the answer changes: the
//! pages are exactly those the cursor walk (`combinations_page`, which now ranks and expands) has
//! always listed, in the same order, with the same totals and the same work cap behavior.
mod accessory_support;
use accessory_support::*;
use engine::accessory_generator::*;
use engine::semantic_filter::{Comparator, MatchMode};

fn attack(value: f64) -> AccessoryGeneratorQuery {
    query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, value)],
    )
}
/// The whole listing the cursor walk gives, `limit` combinations at a time.
fn walked(solver: &AccessorySolver<'_>, limit: usize) -> Vec<serde_json::Value> {
    let mut found = vec![];
    let mut cursor = None;
    loop {
        let page = solver.combinations_page(cursor.as_ref(), limit).unwrap();
        found.extend(
            page.combinations
                .iter()
                .map(|c| serde_json::to_value(c).unwrap()),
        );
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return found,
        }
    }
}
/// The whole listing taken from one ranking, `size` combinations per page.
fn sliced(
    solver: &AccessorySolver<'_>,
    ranking: &StructuralRanking,
    size: usize,
) -> Vec<serde_json::Value> {
    let mut found = vec![];
    let mut start = 0;
    while start < ranking.len() {
        let slice = solver
            .combinations_slice(ranking, start, start + size)
            .unwrap();
        found.extend(
            slice
                .combinations
                .iter()
                .map(|c| serde_json::to_value(c).unwrap()),
        );
        start += size;
    }
    found
}

#[test]
fn pages_taken_from_one_ranking_are_exactly_the_cursor_walk_and_rank_only_once() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let st = stats();
    let refs = refs_of(&defs);
    for q in [
        attack(0.0),
        every_set(attack(0.0)),
        total(attack(0.0)),
        query(
            MatchMode::Any,
            vec![
                crit("stat:attack", None, Comparator::Gte, 30.0),
                crit("stat:control_resistance", None, Comparator::Gte, 20.0),
            ],
        ),
    ] {
        let reference = AccessorySolver::new(&q, &pool, &refs, &st).unwrap();
        let truth = walked(&reference, 4);
        assert!(!truth.is_empty());
        let solver = AccessorySolver::new(&q, &pool, &refs, &st).unwrap();
        let ranking = solver.rank().unwrap();
        assert!(ranking.is_complete());
        for size in [1, 3, 4, 10, 50] {
            assert_eq!(sliced(&solver, &ranking, size), truth, "page size {size}");
        }
        assert_eq!(solver.rank_calls(), 1);
        // The total is the length of the listing, known before any page is expanded, and it is the
        // same figure the cursor walk reports.
        assert_eq!(ranking.len(), truth.len());
        let page = reference.combinations_page(None, 4).unwrap();
        assert_eq!(page.total_combinations, ranking.len());
        assert!(reference.rank_calls() as usize >= truth.len().div_ceil(4));
    }
}

#[test]
fn any_slice_of_a_ranking_is_that_part_of_the_listing_and_pages_never_change() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let st = stats();
    let refs = refs_of(&defs);
    let q = attack(0.0);
    let solver = AccessorySolver::new(&q, &pool, &refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    let listing = sliced(&solver, &ranking, 1);
    assert!(listing.len() >= 5);
    let render = |from: usize, to: usize| -> Vec<serde_json::Value> {
        solver
            .combinations_slice(&ranking, from, to)
            .unwrap()
            .combinations
            .iter()
            .map(|c| serde_json::to_value(c).unwrap())
            .collect()
    };
    assert_eq!(render(2, 5), listing[2..5]);
    // Backwards and again: the same pages, nothing consumed or reordered.
    assert_eq!(render(0, 2), listing[0..2]);
    assert_eq!(render(2, 5), listing[2..5]);
    assert!(render(ranking.len(), ranking.len() + 5).is_empty());
    assert!(render(ranking.len() + 10, ranking.len() + 20).is_empty());
    assert_eq!(render(ranking.len() - 1, ranking.len() + 99).len(), 1);
    assert_eq!(solver.rank_calls(), 1);
}

#[test]
fn a_capped_ranking_is_partial_deterministic_and_pages_like_the_walk_it_replaces() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let st = stats();
    let refs = refs_of(&defs);
    let q = attack(0.0);
    let all = AccessorySolver::new(&q, &pool, &refs, &st)
        .unwrap()
        .rank()
        .unwrap();
    let mut seen_partial = false;
    for states in [6u64, 40, 200, 2000] {
        let capped = || {
            AccessorySolver::new(&q, &pool, &refs, &st)
                .unwrap()
                .with_rank_caps(states, 1_000_000_000)
        };
        let solver = capped();
        let ranking = solver.rank().unwrap();
        let twin = capped();
        let again = twin.rank().unwrap();
        assert_eq!(ranking.len(), again.len());
        assert_eq!(ranking.is_complete(), again.is_complete());
        // Capped pages are those of the walk under the same cap, and the total is what that walk reports.
        let limit = 5;
        let walk = capped();
        let first = walk.combinations_page(None, limit).unwrap();
        assert_eq!(first.total_combinations, ranking.len());
        assert_eq!(first.order_complete, ranking.is_complete());
        assert_eq!(sliced(&solver, &ranking, limit), walked(&capped(), limit));
        assert!(ranking.len() <= all.len());
        if !ranking.is_complete() {
            seen_partial = true;
        } else {
            assert_eq!(ranking.len(), all.len(), "cap {states} claims completeness");
        }
    }
    assert!(seen_partial, "the smaller caps must actually cut the walk");
}

#[test]
fn a_ranking_cut_before_its_first_candidate_is_empty_and_says_it_is_partial() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let st = stats();
    let refs = refs_of(&defs);
    let solver = AccessorySolver::new(&attack(0.0), &pool, &refs, &st)
        .unwrap()
        .with_rank_caps(1, 1);
    let ranking = solver.rank().unwrap();
    // Nothing was confirmed before the cap: zero structures, and the order is not complete, which
    // is not the same as "nothing satisfies the query".
    assert_eq!(ranking.len(), 0);
    assert!(ranking.is_empty());
    assert!(!ranking.is_complete());
    let slice = solver.combinations_slice(&ranking, 0, 10).unwrap();
    assert!(slice.combinations.is_empty());
    let page = solver.combinations_page(None, 10).unwrap();
    assert!(page.combinations.is_empty() && !page.order_complete);
    assert_eq!(page.total_combinations, 0);
    assert!(!page.has_more());
    // A query nobody satisfies is empty AND complete.
    let none = AccessorySolver::new(&attack(1_000_000.0), &pool, &refs, &st).unwrap();
    let nothing = none.rank().unwrap();
    assert!(nothing.is_empty() && nothing.is_complete());
}

#[test]
fn a_ranking_of_another_pool_is_refused() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let st = stats();
    let refs = refs_of(&defs);
    let q = attack(0.0);
    let solver = AccessorySolver::new(&q, &pool, &refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    let senju_only: Vec<_> = pool
        .iter()
        .filter(|s| s.set_id.0.contains("senju"))
        .cloned()
        .collect();
    let other = AccessorySolver::new(&q, &senju_only, &refs, &st).unwrap();
    let refused = other.combinations_slice(&ranking, 0, 5).err();
    assert_eq!(refused.map(|e| e.code()), Some("INVALID_CURSOR"));
}

#[test]
fn a_ranking_is_compact() {
    // 8 bytes of structure and 16 of candidate indices per Structural Combination (it was 168 with
    // the query vector and machine-word indices).
    assert!(StructuralRanking::bytes_per_entry() <= 32);
}
