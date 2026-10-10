mod support;
use engine::{
    equipment_generator::{progressive::*, *},
    generator_execution::BatchEvent,
    semantic_filter::{Comparator, MatchMode},
    sort_order::SortKey,
};
use serde_json::{Value, json};
use support::*;
fn listing(solver: &EquipmentSolver<'_>, ranking: &StructuralRanking) -> Vec<Value> {
    solver
        .combinations_slice(ranking, 0, ranking.len())
        .unwrap()
        .combinations
        .iter()
        .map(|c| serde_json::to_value(c).unwrap())
        .collect()
}
fn task(q: GeneratorQuery, sort: Vec<SortKey>, limits: ResourceLimits) -> RankingTask {
    RankingTask::spawn(move |execution| {
        let defs = real_definitions();
        let refs = refs_of(&defs);
        let st = stats();
        let pool = pool_of(&defs);
        EquipmentSolver::new_sorted(&q, &sort, &pool, &refs, &st)?
            .rank_progressive(execution, limits)
    })
}
#[test]
fn batches_match_exact_profiles_counts_witnesses_and_order_for_all_compositions() {
    let defs = real_definitions();
    let refs = refs_of(&defs);
    let st = stats();
    let pool = pool_of(&defs);
    for q in [
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
        ),
        with_compositions(
            query(
                MatchMode::Any,
                vec![
                    crit("stat:attack", None, Comparator::Gte, 45.0),
                    crit("stat:damage_rate", None, Comparator::Lt, 20.0),
                ],
            ),
            &[&[4, 2], &[2, 2, 2], &[4, 2]],
        ),
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gt, 1e10)],
        ),
    ] {
        let extra_sort: Vec<SortKey> = serde_json::from_value(json!([{
            "target": {"type":"STAT", "stat_id":"stat:hp", "kind":PERCENT},
            "direction":"DESC"
        }]))
        .unwrap();
        for sort in [vec![], extra_sort] {
            let solver = EquipmentSolver::new_sorted(&q, &sort, &pool, &refs, &st).unwrap();
            let expected = listing(&solver, &solver.rank().unwrap());
            let mut work = None;
            for size in [103, 100_000] {
                let mut task = task(q.clone(), sort.clone(), ResourceLimits::default());
                let mut partial = solver.empty_ranking();
                let mut event = task.receive().unwrap();
                let cancellation = task.cancellation();
                let mut paused = false;
                let ranking = loop {
                    match event {
                        BatchEvent::Progress { update, .. } => {
                            partial.append_progress(update.delta);
                            if !paused && !partial.is_empty() {
                                cancellation.cancel();
                                cancellation.resume();
                                paused = true;
                            }
                        }
                        BatchEvent::Finished(result) => break result.unwrap(),
                    }
                    event = task.advance(size).unwrap();
                };
                assert!(ranking.is_complete());
                assert_eq!(listing(&solver, &ranking), expected);
                assert!(partial.len() <= ranking.len());
                let certified = listing(&solver, &partial);
                for entry in &certified {
                    assert!(expected.contains(entry));
                }
                let mut distinct = certified.iter().map(Value::to_string).collect::<Vec<_>>();
                distinct.sort();
                distinct.dedup();
                assert_eq!(distinct.len(), certified.len());
                let current = (
                    ranking.stats().states_processed,
                    ranking.stats().transitions_considered,
                );
                if let Some(previous) = work {
                    assert_eq!(current, previous);
                }
                work = Some(current);
            }
        }
    }
}
#[test]
fn resource_failure_preserves_only_certified_partitions() {
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
    );
    let defs = real_definitions();
    let refs = refs_of(&defs);
    let st = stats();
    let pool = pool_of(&defs);
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let mut partial = solver.empty_ranking();
    let mut task = task(
        q,
        vec![],
        ResourceLimits {
            structures: 2,
            ..Default::default()
        },
    );
    let mut event = task.receive().unwrap();
    loop {
        match event {
            BatchEvent::Progress { update, .. } => partial.append_progress(update.delta),
            BatchEvent::Finished(result) => {
                assert!(result.unwrap_err().to_string().contains("resource limit"));
                break;
            }
        }
        event = task.advance(100_000).unwrap();
    }
    assert_eq!(partial.len(), 2);
    assert!(!partial.is_complete());
    assert_eq!(listing(&solver, &partial).len(), 2);
}
