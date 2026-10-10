mod accessory_support;
use accessory_support::*;
use engine::{
    accessory_generator::{progressive::*, *},
    generator_execution::BatchEvent,
    semantic_filter::{Comparator, MatchMode},
    sort_order::SortKey,
};
use serde_json::{Value, json};

fn listing(solver: &AccessorySolver<'_>, ranking: &StructuralRanking) -> Vec<Value> {
    solver
        .combinations_slice(ranking, 0, ranking.len())
        .unwrap()
        .combinations
        .iter()
        .map(|c| serde_json::to_value(c).unwrap())
        .collect()
}
fn task(q: AccessoryGeneratorQuery, sort: Vec<SortKey>, limits: ResourceLimits) -> RankingTask {
    RankingTask::spawn(move |execution| {
        let defs = vec![alpha().build(), beta().build()];
        let refs = refs_of(&defs);
        let st = stats();
        let pool = pool_of(&defs);
        AccessorySolver::new_sorted(&q, &sort, &pool, &refs, &st)?
            .rank_progressive(execution, limits)
    })
}
fn drain(
    mut task: RankingTask,
    size: u64,
    mut partial: StructuralRanking,
) -> (StructuralRanking, Vec<Value>) {
    let mut keys = vec![];
    let mut event = task.receive().unwrap();
    loop {
        match event {
            BatchEvent::Progress { update, .. } => {
                let old = partial.len();
                partial.append_progress(update.delta);
                assert!(partial.len() >= old);
                keys.push(json!([update.completed_partitions, partial.len()]));
            }
            BatchEvent::Finished(result) => return (result.unwrap(), keys),
        }
        event = task.advance(size).unwrap();
    }
}
#[test]
fn batches_preserve_every_structure_profile_variant_count_and_order() {
    let defs = vec![alpha().build(), beta().build()];
    let refs = refs_of(&defs);
    let st = stats();
    let pool = pool_of(&defs);
    let queries = [
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
        ),
        every_set(query(
            MatchMode::Any,
            vec![
                crit("stat:attack", None, Comparator::Gte, 25.0),
                crit("stat:hp", None, Comparator::Lt, 20.0),
            ],
        )),
        total(query(
            MatchMode::All,
            vec![crit("stat:power", Some(FLAT), Comparator::Gte, 0.0)],
        )),
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gt, 1e10)],
        ),
    ];
    for q in queries {
        for sort in [vec![], serde_json::from_value(json!([{"target":{"type":"STAT","stat_id":"stat:hp","kind":PERCENT},"direction":"DESC"}])).unwrap()] {
            let solver = AccessorySolver::new_sorted(&q, &sort, &pool, &refs, &st).unwrap();
            let expected = listing(&solver, &solver.rank().unwrap());
            let mut work = None;
            for size in [7, 31, 2_000_000] {
                let (ranking, updates) = drain(task(q.clone(), sort.clone(), ResourceLimits::default()), size, solver.empty_ranking());
                assert!(ranking.is_complete());
                assert_eq!(listing(&solver, &ranking), expected);
                let current = (ranking.stats().states_processed, ranking.stats().transitions_considered);
                if let Some(previous) = work { assert_eq!(current, previous); }
                work = Some(current);
                assert!(!updates.is_empty());
            }
        }
    }
}
#[test]
fn cancelling_and_resuming_keeps_the_stack_and_the_same_work() {
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
    );
    let mut task = task(q.clone(), vec![], ResourceLimits::default());
    let cancellation = task.cancellation();
    assert!(matches!(
        task.receive().unwrap(),
        BatchEvent::Progress { .. }
    ));
    assert!(matches!(
        task.advance(7).unwrap(),
        BatchEvent::Progress { .. }
    ));
    cancellation.cancel();
    // A token is signalled while the worker is parked; resuming uses its pending instruction.
    cancellation.resume();
    let actual = loop {
        if let BatchEvent::Finished(result) = task.advance(19).unwrap() {
            break result.unwrap();
        }
    };
    let defs = vec![alpha().build(), beta().build()];
    let refs = refs_of(&defs);
    let st = stats();
    let pool = pool_of(&defs);
    let solver = AccessorySolver::new(&q, &pool, &refs, &st).unwrap();
    assert_eq!(
        listing(&solver, &actual),
        listing(&solver, &solver.rank().unwrap())
    );
}
#[test]
fn resource_failure_preserves_earlier_certified_partitions_and_never_certifies_zero() {
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
    );
    for limits in [
        ResourceLimits {
            partition_states: 1,
            ..ResourceLimits::default()
        },
        ResourceLimits {
            structures: 8,
            ..ResourceLimits::default()
        },
    ] {
        let mut task = task(q.clone(), vec![], limits);
        let mut found = 0;
        let mut event = task.receive().unwrap();
        loop {
            match event {
                BatchEvent::Progress { update, .. } => {
                    assert!(!update.delta.is_complete());
                    found += update.delta.len();
                }
                BatchEvent::Finished(result) => {
                    assert!(result.is_err());
                    assert!(found <= 8);
                    if limits.structures == 8 {
                        assert!(found > 0);
                    }
                    break;
                }
            }
            event = task.advance(2_000_000).unwrap();
        }
    }
}
