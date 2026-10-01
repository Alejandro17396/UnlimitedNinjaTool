//! M8.1: the composition-aware enumeration of the state-aggregation solver. With wanted
//! compositions a state is extended only by the classes of the sets the composition still admits
//! (`EquipmentSolver::admissible_sets`); that is purely structural and never looks at the query's
//! criteria. These tests check the rule against an independent brute-force definition of "can still
//! be completed to a wanted composition", on the cases the rule is meant for, and that the answers
//! of the solver do not change (equivalence with M8 is in `equipment_generator_differential.rs`).
mod support;
use domain::*;
use engine::equipment_generator::*;
use engine::equipment_pool::catalogue_pool;
use engine::semantic_filter::{Comparator, MatchMode};
use std::collections::BTreeSet;
use support::*;

const IDS: [&str; 6] = ["a", "b", "c", "d", "e", "f"];

fn spec(id: &str, slots: Vec<usize>, bonuses: Vec<BonusSpec>) -> SetSpec {
    SetSpec {
        id: id.into(),
        stages: vec!["BASE".into()],
        source: 0,
        weapons: 1,
        slots,
        piece: plain_piece,
        salt: id.bytes().map(u64::from).sum(),
        bonuses,
    }
}
fn six_sets() -> Vec<EquipmentSetDefinition> {
    IDS.iter()
        .map(|id| {
            spec(
                id,
                vec![1, 2, 3, 4, 5],
                vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 5.0)])],
            )
            .build()
        })
        .collect()
}
fn solver_for<'a>(
    refs: &'a [&'a EquipmentSetDefinition],
    pool: &[EquipmentSelection],
    st: &'a StatCatalogue,
    compositions: &[&[usize]],
) -> EquipmentSolver<'a> {
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
        ),
        compositions,
    );
    EquipmentSolver::new(&q, pool, refs, st).unwrap()
}
/// `EquipmentSolver::admissible_sets` with the short names of the fixtures (`a`..`f`).
fn adm(solver: &EquipmentSolver<'_>, depth: usize, present: &[(&str, u8)]) -> Vec<String> {
    let full: Vec<(String, u8)> = present
        .iter()
        .map(|(id, n)| (format!("equipment_set:{id}"), *n))
        .collect();
    let full: Vec<(&str, u8)> = full.iter().map(|(id, n)| (id.as_str(), *n)).collect();
    solver
        .admissible_sets(depth, &full)
        .iter()
        .map(|id| id.trim_start_matches("equipment_set:").to_string())
        .collect()
}
fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}
fn all_but(except: &[&str]) -> Vec<String> {
    IDS.iter()
        .filter(|id| !except.contains(id))
        .map(|s| s.to_string())
        .collect()
}

#[test]
fn two_two_two_with_one_slot_left_admits_only_the_set_that_is_missing_a_piece() {
    let definitions = six_sets();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let solver = solver_for(&refs, &pool, &st, &[&[2, 2, 2]]);
    // a x2, b x2, c x1 and the belt (slot 5) left: only c can complete 2+2+2.
    assert_eq!(
        adm(&solver, 5, &[("a", 2), ("b", 2), ("c", 1)]),
        names(&["c"])
    );
    // Not the sets that do not contribute to anything: structural only. A fresh set with the two
    // pieces still to place is admitted although it is not one of the sets that fill the query.
    assert_eq!(adm(&solver, 4, &[("a", 2), ("b", 2)]), all_but(&["a", "b"]));
}

#[test]
fn four_two_forces_the_remaining_classes() {
    let definitions = six_sets();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let solver = solver_for(&refs, &pool, &st, &[&[4, 2]]);
    // a x3, b x1, two slots left: a (4+1, then b closes the 2) or b (3+2, then a's fourth), but
    // not a new set (3+1+1 cannot become 4+2).
    assert_eq!(adm(&solver, 4, &[("a", 3), ("b", 1)]), names(&["a", "b"]));
    // a x4 and two slots: a fifth a is too many; a new set opens the two-piece part.
    assert_eq!(adm(&solver, 4, &[("a", 4)]), all_but(&["a"]));
    // a x4, b x1 and one slot: only b closes the 2.
    assert_eq!(adm(&solver, 5, &[("a", 4), ("b", 1)]), names(&["b"]));
    // a x2, b x2, c x1: no part can reach four any more.
    assert!(adm(&solver, 5, &[("a", 2), ("b", 2), ("c", 1)]).is_empty());
}

#[test]
fn six_admits_no_second_set_once_one_set_is_placed() {
    let definitions = six_sets();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let solver = solver_for(&refs, &pool, &st, &[&[6]]);
    assert_eq!(adm(&solver, 0, &[]), all_but(&[]));
    assert_eq!(adm(&solver, 1, &[("c", 1)]), names(&["c"]));
    assert_eq!(adm(&solver, 5, &[("c", 5)]), names(&["c"]));
}

#[test]
fn compositions_with_odd_parts_and_several_compositions_at_once() {
    let definitions = six_sets();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    // 3+2+1: a x3 cannot take a fourth piece; b x2 beside it cannot grow either.
    let solver = solver_for(&refs, &pool, &st, &[&[3, 2, 1]]);
    assert_eq!(adm(&solver, 3, &[("a", 3)]), all_but(&["a"]));
    assert_eq!(adm(&solver, 5, &[("a", 3), ("b", 2)]), all_but(&["a", "b"]));
    assert_eq!(
        adm(&solver, 5, &[("a", 3), ("b", 1), ("c", 1)]),
        names(&["b", "c"])
    );
    // 5+1: after five of a only a new set; after a x4 either.
    let solver = solver_for(&refs, &pool, &st, &[&[5, 1]]);
    assert_eq!(adm(&solver, 5, &[("a", 5)]), all_but(&["a"]));
    assert_eq!(adm(&solver, 4, &[("a", 4)]), all_but(&[]));
    // Several wanted compositions: a part is admitted as soon as one of them can use it.
    let solver = solver_for(&refs, &pool, &st, &[&[5, 1], &[4, 2]]);
    assert_eq!(adm(&solver, 4, &[("a", 4)]), all_but(&[]));
    assert_eq!(adm(&solver, 5, &[("a", 4), ("b", 1)]), names(&["a", "b"]));
}

#[test]
fn a_new_set_is_still_admitted_while_the_composition_has_room_for_it() {
    let definitions = six_sets();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let solver = solver_for(&refs, &pool, &st, &[&[2, 2, 2]]);
    assert_eq!(adm(&solver, 0, &[]), all_but(&[]));
    assert_eq!(adm(&solver, 1, &[("a", 1)]), all_but(&[]));
    assert_eq!(adm(&solver, 3, &[("a", 2), ("b", 1)]), all_but(&["a"]));
    // No wanted composition: every set with a candidate in the slot.
    let open = solver_for(&refs, &pool, &st, &[]);
    assert_eq!(adm(&open, 5, &[("a", 5)]), all_but(&[]));
}

#[test]
fn a_set_the_composition_needs_but_that_has_no_piece_in_the_slot_has_no_transition() {
    // Set c has no belt: after a x2, b x2, c x1 the belt slot has nothing that completes 2+2+2.
    let mut definitions = six_sets();
    definitions[2] = spec(
        "c",
        vec![1, 2, 3, 4],
        vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 5.0)])],
    )
    .build();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let solver = solver_for(&refs, &pool, &st, &[&[2, 2, 2]]);
    assert!(adm(&solver, 5, &[("a", 2), ("b", 2), ("c", 1)]).is_empty());
    // The same state in an earlier slot: c still has a piece there.
    assert_eq!(adm(&solver, 4, &[("a", 2), ("b", 2)]), all_but(&["a", "b"]));
    // And the solver still answers: c can only be one of the 2-piece parts of a loadout that
    // does not need its belt (the belt goes to another set).
    let page = solver.combinations_page(None, 1_000).unwrap();
    assert!(page.order_complete);
    assert!(!page.combinations.is_empty());
}

/// The independent definition: set `s` is admissible at `depth` from the pieces `present` iff some
/// sequence of the remaining slots that starts with a piece of `s` ends in a wanted composition.
fn brute_force(
    depth: usize,
    present: &[(&str, u8)],
    wanted: &[&[usize]],
    sets: &[&str],
) -> Vec<String> {
    fn finish(counts: &mut Vec<usize>, left: usize, wanted: &[&[usize]]) -> bool {
        if left == 0 {
            let mut signature: Vec<usize> = counts.iter().copied().filter(|c| *c > 0).collect();
            signature.sort_by(|a, b| b.cmp(a));
            return wanted.contains(&signature.as_slice());
        }
        for set in 0..counts.len() {
            counts[set] += 1;
            let ok = finish(counts, left - 1, wanted);
            counts[set] -= 1;
            if ok {
                return true;
            }
        }
        false
    }
    sets.iter()
        .filter(|set| {
            let mut counts: Vec<usize> = sets
                .iter()
                .map(|s| {
                    present
                        .iter()
                        .find(|(p, _)| p == s)
                        .map_or(0, |(_, n)| usize::from(*n))
                })
                .collect();
            let at = sets.iter().position(|s| s == *set).unwrap();
            counts[at] += 1;
            finish(&mut counts, DEPTH_SLOTS - depth - 1, wanted)
        })
        .map(|s| s.to_string())
        .collect()
}
const DEPTH_SLOTS: usize = 6;

#[test]
fn the_rule_equals_the_brute_force_definition_for_every_composition_and_state() {
    let definitions = six_sets();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let partitions: Vec<Vec<usize>> = vec![
        vec![6],
        vec![5, 1],
        vec![4, 2],
        vec![4, 1, 1],
        vec![3, 3],
        vec![3, 2, 1],
        vec![3, 1, 1, 1],
        vec![2, 2, 2],
        vec![2, 2, 1, 1],
        vec![2, 1, 1, 1, 1],
        vec![1, 1, 1, 1, 1, 1],
    ];
    let mut lists: Vec<Vec<&[usize]>> = partitions.iter().map(|p| vec![p.as_slice()]).collect();
    let p = |i: usize| partitions[i].as_slice();
    lists.push(vec![p(0), p(2), p(4), p(7)]);
    lists.push(vec![p(1), p(5)]);
    lists.push(vec![p(3), p(6), p(8)]);
    // Every state reachable after `depth` slots: the multisets of pieces per set.
    let mut states: BTreeSet<(usize, Vec<u8>)> = BTreeSet::new();
    fn grow(counts: &mut Vec<u8>, left: usize, depth: usize, out: &mut BTreeSet<(usize, Vec<u8>)>) {
        out.insert((depth, counts.clone()));
        if left == 0 {
            return;
        }
        for set in 0..counts.len() {
            counts[set] += 1;
            grow(counts, left - 1, depth + 1, out);
            counts[set] -= 1;
        }
    }
    grow(&mut vec![0u8; 6], 5, 0, &mut states);
    let mut checked = 0;
    for list in &lists {
        let solver = solver_for(&refs, &pool, &st, list);
        for (depth, counts) in &states {
            let present: Vec<(&str, u8)> = IDS
                .iter()
                .zip(counts)
                .filter(|(_, n)| **n > 0)
                .map(|(id, n)| (*id, *n))
                .collect();
            assert_eq!(
                adm(&solver, *depth, &present),
                brute_force(*depth, &present, list, &IDS),
                "compositions {list:?}, state {present:?} before slot {depth}"
            );
            checked += 1;
        }
    }
    assert!(checked > 5_000, "{checked}");
}

#[test]
fn the_filtered_enumeration_finds_what_m8_finds_in_the_same_order() {
    // Six sets, the usual compositions and the odd ones: the same combinations (keys, profiles,
    // counts, representatives, order) as the M8 oracle, which tests the composition at the leaf.
    let definitions = six_sets();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    for wanted in [
        &[&[2, 2, 2][..], &[4, 2][..], &[3, 3][..], &[6][..]][..],
        &[&[3, 2, 1][..], &[5, 1][..]][..],
        &[&[4, 1, 1][..], &[2, 2, 1, 1][..]][..],
    ] {
        let solver = solver_for(&refs, &pool, &st, wanted);
        let reference = solver.reference().unwrap();
        let new = solver.combinations_page(None, 1_000).unwrap();
        let old = reference.combinations_page(None, 1_000).unwrap();
        assert!(new.order_complete && old.order_complete);
        assert!(!new.combinations.is_empty(), "{wanted:?}");
        assert_eq!(
            serde_json::to_value(&new.combinations).unwrap(),
            serde_json::to_value(&old.combinations).unwrap(),
            "{wanted:?}"
        );
    }
}
