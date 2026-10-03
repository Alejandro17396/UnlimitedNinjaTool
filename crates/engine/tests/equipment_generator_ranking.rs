//! M9.2: the ranking of the Structural Combinations is made once (`rank`) and pages are expanded
//! from it (`combinations_slice`) without ranking again. Nothing about the answer changes: the
//! pages are exactly those the cursor walk (`combinations_page`, which now ranks and expands) has
//! always listed, in the same order, with the same totals and the same work cap behavior.
mod support;
use engine::equipment_generator::*;
use engine::equipment_pool::catalogue_pool;
use engine::semantic_filter::{Comparator, MatchMode};
use support::*;

fn attack(value: f64) -> GeneratorQuery {
    query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, value)],
    )
}
/// The whole listing the cursor walk gives, `limit` combinations at a time.
fn walked(solver: &EquipmentSolver<'_>, limit: usize) -> Vec<serde_json::Value> {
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
    solver: &EquipmentSolver<'_>,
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
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    for q in [
        attack(40.0),
        with_compositions(attack(0.0), &[&[2, 2, 2], &[4, 2]]),
        query(
            MatchMode::Any,
            vec![
                crit("stat:attack", None, Comparator::Gte, 45.0),
                crit("stat:damage_rate", None, Comparator::Gte, 45.0),
            ],
        ),
    ] {
        let reference = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
        let truth = walked(&reference, 3);
        assert!(!truth.is_empty());
        let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
        let ranking = solver.rank().unwrap();
        assert!(ranking.is_complete());
        // One ranking walk serves every page of every size: none ranks again.
        for size in [1, 2, 3, 7, 20, 50] {
            assert_eq!(sliced(&solver, &ranking, size), truth, "page size {size}");
        }
        assert_eq!(solver.rank_calls(), 1);
        // The total is the length of the listing, known before any page is expanded.
        assert_eq!(ranking.len(), truth.len());
        // The cursor walk ranks for every page: the cost the session removes.
        assert!(reference.rank_calls() as usize >= truth.len().div_ceil(3));
    }
}

#[test]
fn any_slice_of_a_ranking_is_that_part_of_the_listing_and_pages_never_change() {
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = attack(40.0);
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    let listing = sliced(&solver, &ranking, 1);
    assert!(listing.len() >= 5);
    let middle = solver.combinations_slice(&ranking, 2, 5).unwrap();
    let middle: Vec<_> = middle
        .combinations
        .iter()
        .map(|c| serde_json::to_value(c).unwrap())
        .collect();
    assert_eq!(middle, listing[2..5]);
    // Asking again, in any order, gives the same page: nothing is consumed or reordered.
    let first = solver.combinations_slice(&ranking, 0, 2).unwrap();
    let again = solver.combinations_slice(&ranking, 2, 5).unwrap();
    let first: Vec<_> = first
        .combinations
        .iter()
        .map(|c| serde_json::to_value(c).unwrap())
        .collect();
    let again: Vec<_> = again
        .combinations
        .iter()
        .map(|c| serde_json::to_value(c).unwrap())
        .collect();
    assert_eq!(first, listing[0..2]);
    assert_eq!(again, middle);
    // Past the end there is nothing; a range that overruns the end stops at it.
    assert!(
        solver
            .combinations_slice(&ranking, ranking.len(), ranking.len() + 5)
            .unwrap()
            .combinations
            .is_empty()
    );
    assert!(
        solver
            .combinations_slice(&ranking, ranking.len() + 10, ranking.len() + 20)
            .unwrap()
            .combinations
            .is_empty()
    );
    let tail = solver
        .combinations_slice(&ranking, ranking.len() - 1, ranking.len() + 99)
        .unwrap();
    assert_eq!(tail.combinations.len(), 1);
    assert_eq!(solver.rank_calls(), 1);
}

#[test]
fn a_ranking_keeps_the_ranking_walks_stats_and_a_slice_only_its_own_work() {
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = attack(40.0);
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    assert_eq!(ranking.stats().pool_size, pool.len());
    assert!(ranking.stats().states_processed > 0);
    assert!(ranking.stats().empty_slots.is_empty());
    let page = solver.combinations_page(None, 5).unwrap();
    assert_eq!(page.total_combinations, ranking.len());
    assert!(page.order_complete);
    // The wrapper reports the ranking's work plus its page's, as it always did.
    assert!(page.stats.states_processed >= ranking.stats().states_processed);
    let slice = solver.combinations_slice(&ranking, 0, 5).unwrap();
    assert_eq!(slice.combinations.len(), page.combinations.len());
    // Only the expansion's own work: the ranking's pool figures are not repeated in it.
    assert_eq!(slice.stats.pool_size, 0);
    assert!(slice.stats.states_processed > 0);
}

#[test]
fn a_capped_ranking_is_partial_deterministic_and_pages_like_the_walk_it_replaces() {
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = attack(8.0);
    let exact = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let all = exact.rank().unwrap();
    let mut seen_partial = false;
    for states in [8u64, 30, 80, 200, 1200] {
        let capped = || {
            EquipmentSolver::new(&q, &pool, &refs, &st)
                .unwrap()
                .with_rank_caps(states, 1_000_000_000)
        };
        let solver = capped();
        let ranking = solver.rank().unwrap();
        // Deterministic: the same caps give the same partial ranking every time.
        let twin = capped();
        let again = twin.rank().unwrap();
        assert_eq!(ranking.len(), again.len());
        assert_eq!(ranking.is_complete(), again.is_complete());
        assert_eq!(sliced(&solver, &ranking, 4), sliced(&twin, &again, 4));
        // Pages from the partial ranking are those of the cursor walk under the same cap.
        assert_eq!(
            sliced(&solver, &ranking, 3),
            walked(&capped(), 3),
            "cap {states}"
        );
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
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let solver = EquipmentSolver::new(&attack(8.0), &pool, &refs, &st)
        .unwrap()
        .with_rank_caps(1, 1);
    let ranking = solver.rank().unwrap();
    // Nothing was confirmed before the cap: zero structures, and the order is not complete, which
    // is not the same as "nothing satisfies the query".
    assert_eq!(ranking.len(), 0);
    assert!(ranking.is_empty());
    assert!(!ranking.is_complete());
    let slice = solver.combinations_slice(&ranking, 0, 20).unwrap();
    assert!(slice.combinations.is_empty());
    let page = solver.combinations_page(None, 20).unwrap();
    assert!(page.combinations.is_empty() && !page.order_complete);
    assert_eq!(page.total_combinations, 0);
    assert!(!page.has_more());
    // A query nobody satisfies is empty AND complete.
    let none = EquipmentSolver::new(&attack(100_000.0), &pool, &refs, &st).unwrap();
    let nothing = none.rank().unwrap();
    assert!(nothing.is_empty() && nothing.is_complete());
}

#[test]
fn a_ranking_of_another_pool_is_refused() {
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = attack(40.0);
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    let smaller: Vec<_> = pool.iter().take(pool.len() - 1).cloned().collect();
    let other = EquipmentSolver::new(&q, &smaller, &refs, &st).unwrap();
    let refused = other.combinations_slice(&ranking, 0, 5).err();
    assert_eq!(refused.map(|e| e.code()), Some("INVALID_CURSOR"));
}

#[test]
fn a_ranking_is_compact() {
    // 24 bytes of structure and 12 of candidate indices per Structural Combination (it was 168
    // with the query vector and machine-word indices).
    assert!(StructuralRanking::bytes_per_entry() <= 40);
}
