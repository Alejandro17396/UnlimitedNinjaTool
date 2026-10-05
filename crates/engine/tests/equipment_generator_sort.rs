//! Sort Results for the Equipment Generator. A sort changes the ORDER in which the valid loadouts
//! are listed, never which loadouts are valid: the oracle here evaluates every loadout of a small
//! pool with the canonical evaluator, filters them with the query's own criteria and orders the
//! Structural Combinations by the sort keys (then the criteria, then the canonical key) without
//! using any of the solver's machinery.
mod support;
use domain::*;
use engine::equipment_build::evaluate_equipment_build_for;
use engine::equipment_generator::*;
use engine::semantic_filter::{Comparator, MatchMode};
use engine::sort_order::*;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use support::*;

const DEFENSE_GROUP: &str = "group:defense";

fn defs() -> Vec<EquipmentSetDefinition> {
    // Three sets, 2 + 2 + 1 stages and one weapon each: 5 candidates per slot, 15,625 loadouts.
    let spec = |id: &str, stages: &[&str], salt: u64, bonuses: Vec<BonusSpec>| {
        SetSpec {
            id: id.into(),
            stages: stages.iter().map(|s| s.to_string()).collect(),
            source: 0,
            weapons: 1,
            slots: vec![1, 2, 3, 4, 5],
            piece: plain_piece,
            salt,
            bonuses,
        }
        .build()
    };
    let a = |stage: usize, k: f64| {
        vec![
            bonus_at(
                2,
                stage,
                vec![action("stat:physical_defense", PCT, 10.0 * k)],
            ),
            bonus_at(
                4,
                stage,
                vec![
                    action("stat:strategy_defense", PCT, 15.0 * k),
                    action("stat:speed", ADD, 5.0),
                ],
            ),
            bonus_at(
                6,
                stage,
                vec![action("stat:physical_defense", PCT, 20.0 * k)],
            ),
        ]
    };
    let b = |stage: usize, k: f64| {
        vec![
            bonus_at(
                2,
                stage,
                vec![action("stat:strategy_defense", PCT, 12.0 * k)],
            ),
            bonus_at(
                4,
                stage,
                vec![action("stat:physical_defense", PCT, 8.0 * k)],
            ),
            bonus_at(
                6,
                stage,
                vec![
                    action("stat:physical_defense", PCT, 25.0 * k),
                    action("stat:strategy_defense", PCT, 5.0 * k),
                ],
            ),
        ]
    };
    let c = |stage: usize, k: f64| {
        vec![
            bonus_at(2, stage, vec![action("stat:speed", ADD, 10.0 * k)]),
            bonus_at(
                4,
                stage,
                vec![action("stat:physical_defense", PCT, 5.0 * k)],
            ),
            bonus_at(
                6,
                stage,
                vec![action("stat:strategy_defense", PCT, 30.0 * k)],
            ),
        ]
    };
    vec![
        spec("a", &["BASE", "R1"], 1, [a(0, 1.0), a(1, 1.5)].concat()),
        spec("b", &["BASE", "R1"], 2, [b(0, 1.0), b(1, 1.5)].concat()),
        spec("c", &["BASE"], 3, c(0, 1.0)),
    ]
}

/// What one loadout of the pool is, as the canonical evaluator sees it.
struct Evaluated {
    /// Pieces per set id.
    structure: BTreeMap<String, usize>,
    /// (stat, operation, value) of every ledger entry.
    entries: Vec<(String, Operation, f64)>,
}
fn evaluated() -> &'static Vec<Evaluated> {
    static ALL: OnceLock<Vec<Evaluated>> = OnceLock::new();
    ALL.get_or_init(|| {
        let definitions = defs();
        let refs = refs_of(&definitions);
        let st = stats();
        let pool = pool_of(&definitions);
        let slot_of = |s: &EquipmentSelection| {
            let d = definitions.iter().find(|d| d.id == s.set_id).unwrap();
            d.pieces.iter().find(|p| p.id == s.piece_id).unwrap().slot
        };
        let by_slot = |slot: EquipmentSlot| -> Vec<&EquipmentSelection> {
            pool.iter().filter(|s| slot_of(s) == slot).collect()
        };
        let slots = [
            by_slot(EquipmentSlot::Weapon),
            by_slot(EquipmentSlot::Armor),
            by_slot(EquipmentSlot::Headband),
            by_slot(EquipmentSlot::Cloak),
            by_slot(EquipmentSlot::Boots),
            by_slot(EquipmentSlot::Belt),
        ];
        let mut out = vec![];
        let mut at = [0usize; 6];
        loop {
            let pick = |i: usize| Some(slots[i][at[i]].clone());
            let loadout = ManualEquipmentLoadout {
                weapon: pick(0),
                armor: pick(1),
                headband: pick(2),
                cloak: pick(3),
                boots: pick(4),
                belt: pick(5),
            };
            let result = evaluate_equipment_build_for(&loadout, &refs, &st, None).unwrap();
            let mut structure = BTreeMap::new();
            for i in 0..6 {
                *structure
                    .entry(slots[i][at[i]].set_id.to_string())
                    .or_insert(0) += 1;
            }
            out.push(Evaluated {
                structure,
                entries: result
                    .ledger
                    .iter()
                    .filter(|b| {
                        b.entry.operation != Operation::MultiplyCurrent
                            && b.entry
                                .stacking_rule
                                .as_deref()
                                .is_none_or(|s| s == "ADDITIVE")
                    })
                    .map(|b| (b.entry.stat_id.0.clone(), b.entry.operation, b.entry.value))
                    .collect(),
            });
            let mut i = 5;
            loop {
                at[i] += 1;
                if at[i] < slots[i].len() {
                    break;
                }
                at[i] = 0;
                if i == 0 {
                    return out;
                }
                i -= 1;
            }
        }
    })
}
fn op_of(kind: &str) -> Operation {
    if kind == PERCENT {
        Operation::AddPercentPoints
    } else {
        Operation::AddFlat
    }
}
fn total(e: &Evaluated, stat: &str, kind: &str) -> Option<f64> {
    let parts: Vec<f64> = e
        .entries
        .iter()
        .filter(|(s, op, _)| s == stat && *op == op_of(kind))
        .map(|(_, _, v)| *v)
        .collect();
    (!parts.is_empty()).then(|| parts.iter().sum())
}
fn fx(v: f64) -> i64 {
    (v * 1e6).round() as i64
}
fn key_value(e: &Evaluated, key: &SortKey) -> i64 {
    let desc = key.direction == SortDirection::Desc;
    let fixed: Option<i64> = match &key.target {
        SortTarget::Stat { stat_id, kind } => {
            total(e, &stat_id.0, kind.as_deref().unwrap()).map(fx)
        }
        SortTarget::Aggregate {
            group_id,
            function,
            kind,
        } => {
            assert_eq!(group_id, DEFENSE_GROUP);
            let members: Vec<Option<i64>> = ["stat:physical_defense", "stat:strategy_defense"]
                .iter()
                .map(|s| total(e, s, kind.as_deref().unwrap()).map(fx))
                .collect();
            if members.iter().all(Option::is_none) {
                None
            } else {
                let values = members.iter().map(|m| m.unwrap_or(0));
                Some(match function {
                    AggregateFunction::Highest => values.max().unwrap(),
                    AggregateFunction::Lowest => values.min().unwrap(),
                })
            }
        }
    };
    match fixed {
        None => i64::MAX,
        Some(v) if desc => -v,
        Some(v) => v,
    }
}
fn criterion_value(e: &Evaluated, c: &engine::semantic_filter::Criterion) -> i64 {
    match total(e, &c.stat_id.0, c.kind.as_deref().unwrap()) {
        None => i64::MAX,
        Some(v) => match c.comparator {
            Comparator::Gte | Comparator::Gt => -fx(v),
            Comparator::Lte | Comparator::Lt => fx(v),
            Comparator::Eq => 0,
        },
    }
}
fn valid(e: &Evaluated, q: &GeneratorQuery) -> bool {
    let holds = |c: &engine::semantic_filter::Criterion| {
        total(e, &c.stat_id.0, c.kind.as_deref().unwrap())
            .is_some_and(|v| c.comparator.holds(v, c.value))
    };
    match q.match_mode {
        MatchMode::All => q.criteria.iter().all(holds),
        MatchMode::Any => q.criteria.iter().any(holds),
    }
}
/// One Structural Combination of the oracle: its sets and pieces, the best order vector any of its
/// valid loadouts reaches and how many valid loadouts it has.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Combo {
    structure: Vec<(String, usize)>,
    best: Vec<i64>,
    loadouts: u64,
}
fn oracle(q: &GeneratorQuery, sort: &[SortKey]) -> Vec<Combo> {
    type Structure = Vec<(String, usize)>;
    let mut by: BTreeMap<Structure, (Vec<i64>, u64)> = BTreeMap::new();
    for e in evaluated().iter().filter(|e| valid(e, q)) {
        let mut vector: Vec<i64> = sort.iter().map(|k| key_value(e, k)).collect();
        vector.extend(q.criteria.iter().map(|c| criterion_value(e, c)));
        let structure: Vec<(String, usize)> =
            e.structure.iter().map(|(k, v)| (k.clone(), *v)).collect();
        let slot = by.entry(structure).or_insert((vector.clone(), 0));
        if vector < slot.0 {
            slot.0 = vector;
        }
        slot.1 += 1;
    }
    // Sets are indexed by id, so the canonical key compares set ids; a shorter structure is padded
    // after the longer ones.
    let ids: Vec<String> = defs().iter().map(|d| d.id.to_string()).collect();
    let canonical = |s: &Vec<(String, usize)>| -> Vec<(usize, usize)> {
        let mut key: Vec<(usize, usize)> = s
            .iter()
            .map(|(id, n)| (ids.iter().position(|x| x == id).unwrap(), *n))
            .collect();
        key.resize(6, (usize::MAX, 0));
        key
    };
    let mut all: Vec<Combo> = by
        .into_iter()
        .map(|(structure, (best, loadouts))| Combo {
            structure,
            best,
            loadouts,
        })
        .collect();
    all.sort_by(|a, b| (&a.best, canonical(&a.structure)).cmp(&(&b.best, canonical(&b.structure))));
    all
}

fn desc(stat: &str, kind: &str) -> SortKey {
    stat_key(stat, kind, SortDirection::Desc)
}
fn asc(stat: &str, kind: &str) -> SortKey {
    stat_key(stat, kind, SortDirection::Asc)
}
fn stat_key(stat: &str, kind: &str, direction: SortDirection) -> SortKey {
    SortKey {
        target: SortTarget::Stat {
            stat_id: stat.into(),
            kind: Some(kind.into()),
        },
        direction,
    }
}
fn aggregate(function: AggregateFunction, direction: SortDirection) -> SortKey {
    SortKey {
        target: SortTarget::Aggregate {
            group_id: DEFENSE_GROUP.into(),
            function,
            kind: Some(PERCENT.into()),
        },
        direction,
    }
}
fn speed_at_least(v: f64) -> GeneratorQuery {
    query(
        MatchMode::All,
        vec![crit("stat:speed", Some(FLAT), Comparator::Gte, v)],
    )
}

/// The listing of a solver as (structure, loadouts) in order, plus every profile.
struct Listing {
    combos: Vec<GeneratedCombination>,
}
fn listing(
    q: &GeneratorQuery,
    sort: &[SortKey],
    pool: &[EquipmentSelection],
    refs: &[&EquipmentSetDefinition],
) -> Listing {
    let st = stats();
    let solver = EquipmentSolver::new_sorted(q, sort, pool, refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    assert!(ranking.is_complete());
    let slice = solver
        .combinations_slice(&ranking, 0, ranking.len())
        .unwrap();
    Listing {
        combos: slice.combinations,
    }
}
fn structure_of(c: &GeneratedCombination) -> Vec<(String, usize)> {
    let mut s: Vec<_> = c
        .sets
        .iter()
        .map(|x| (x.set_id.to_string(), x.pieces))
        .collect();
    s.sort();
    s
}
/// The solver's listing against the oracle: same combinations, same order, same variant counts.
fn check(q: &GeneratorQuery, sort: &[SortKey]) -> Listing {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let found = listing(q, sort, &pool, &refs);
    let expected = oracle(q, sort);
    assert!(!expected.is_empty(), "the fixture must have results");
    assert_eq!(
        found.combos.iter().map(structure_of).collect::<Vec<_>>(),
        expected
            .iter()
            .map(|c| c.structure.clone())
            .collect::<Vec<_>>(),
        "combination order for {sort:?}"
    );
    for (got, want) in found.combos.iter().zip(&expected) {
        assert_eq!(got.variant_count, want.loadouts, "{:?}", want.structure);
        assert!(got.complete);
    }
    found
}
fn totals_of(l: &Listing) -> (usize, u64) {
    (
        l.combos.len(),
        l.combos.iter().map(|c| c.variant_count).sum(),
    )
}
fn profile_count(l: &Listing) -> usize {
    l.combos.iter().map(|c| c.profiles.len()).sum()
}

#[test]
fn zero_sort_keys_is_exactly_the_default_order() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    for q in [
        speed_at_least(0.0),
        query(
            MatchMode::Any,
            vec![
                crit("stat:speed", Some(FLAT), Comparator::Gte, 20.0),
                crit(
                    "stat:physical_defense",
                    Some(PERCENT),
                    Comparator::Gte,
                    30.0,
                ),
            ],
        ),
        with_compositions(speed_at_least(0.0), &[&[2, 2, 2], &[4, 2]]),
    ] {
        let plain = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
        let sorted = EquipmentSolver::new_sorted(&q, &[], &pool, &refs, &st).unwrap();
        let a = plain.rank().unwrap();
        let b = sorted.rank().unwrap();
        let ja = serde_json::to_value(
            plain
                .combinations_slice(&a, 0, a.len())
                .unwrap()
                .combinations,
        )
        .unwrap();
        let jb = serde_json::to_value(
            sorted
                .combinations_slice(&b, 0, b.len())
                .unwrap()
                .combinations,
        )
        .unwrap();
        assert_eq!(ja, jb);
        assert_eq!(a.len(), b.len());
    }
}

#[test]
fn the_default_order_is_the_oracle_with_no_keys() {
    check(&speed_at_least(0.0), &[]);
}

#[test]
fn one_stat_descending_and_ascending_including_one_the_criteria_never_named() {
    let q = speed_at_least(0.0);
    // Physical Defense (percent) is not a criterion: it only orders.
    let d = check(&q, &[desc("stat:physical_defense", PERCENT)]);
    let a = check(&q, &[asc("stat:physical_defense", PERCENT)]);
    // Ascending lists the smallest first, so the two listings differ.
    assert_ne!(
        d.combos.iter().map(structure_of).collect::<Vec<_>>(),
        a.combos.iter().map(structure_of).collect::<Vec<_>>()
    );
    // A stat that already is a criterion, in both directions (against `>=`'s own preference).
    check(&q, &[asc("stat:speed", FLAT)]);
    check(&q, &[desc("stat:speed", FLAT)]);
}

#[test]
fn multi_sort_ties_on_the_first_key_are_broken_by_the_next() {
    let q = speed_at_least(0.0);
    let one = check(&q, &[desc("stat:strategy_defense", PERCENT)]);
    // Many combinations tie on the first key (the fixture has few distinct values), so the second
    // key really decides.
    let distinct: std::collections::BTreeSet<_> =
        oracle(&q, &[desc("stat:strategy_defense", PERCENT)])
            .iter()
            .map(|c| c.best[0])
            .collect();
    assert!(distinct.len() < one.combos.len());
    check(
        &q,
        &[
            desc("stat:strategy_defense", PERCENT),
            asc("stat:physical_defense", PERCENT),
        ],
    );
    check(
        &q,
        &[
            asc("stat:physical_defense", PERCENT),
            desc("stat:strategy_defense", PERCENT),
            desc("stat:speed", FLAT),
        ],
    );
}

#[test]
fn a_complete_tie_is_settled_by_the_canonical_key_and_is_deterministic() {
    let q = speed_at_least(0.0);
    // Power (flat) is the same for every combination of a pool where it varies per piece only, so
    // the key ties a lot; whatever remains is settled by the criteria and the canonical key.
    let key = [desc("stat:power", FLAT)];
    let first = check(&q, &key);
    let again = check(&q, &key);
    assert_eq!(
        serde_json::to_value(&first.combos).unwrap(),
        serde_json::to_value(&again.combos).unwrap()
    );
    // The pool given in another order lists the same sequence.
    let definitions = defs();
    let refs = refs_of(&definitions);
    let mut pool = pool_of(&definitions);
    pool.reverse();
    let reversed = listing(&q, &key, &pool, &refs);
    assert_eq!(
        reversed.combos.iter().map(structure_of).collect::<Vec<_>>(),
        first.combos.iter().map(structure_of).collect::<Vec<_>>()
    );
}

#[test]
fn defense_highest_and_lowest_order_by_the_larger_and_the_smaller_member() {
    let q = speed_at_least(0.0);
    for function in [AggregateFunction::Highest, AggregateFunction::Lowest] {
        for direction in [SortDirection::Desc, SortDirection::Asc] {
            check(&q, &[aggregate(function, direction)]);
        }
    }
    // Physical and Strategy Defense stay selectable on their own.
    check(&q, &[desc("stat:physical_defense", PERCENT)]);
    check(&q, &[desc("stat:strategy_defense", PERCENT)]);
}

/// A: Physical 50, Strategy 20. B: Physical 40, Strategy 35 (the six pieces of one set).
fn two_sets() -> Vec<EquipmentSetDefinition> {
    let build = |id: &str, physical: f64, strategy: f64| {
        SetSpec {
            id: id.into(),
            stages: vec!["BASE".into()],
            source: 0,
            weapons: 1,
            slots: vec![1, 2, 3, 4, 5],
            piece: |slot, _, _, _| Some((["stat:speed"; 6][slot], 1.0)),
            salt: 0,
            bonuses: vec![bonus_at(
                6,
                0,
                vec![
                    action("stat:physical_defense", PCT, physical),
                    action("stat:strategy_defense", PCT, strategy),
                ],
            )],
        }
        .build()
    };
    vec![build("a", 50.0, 20.0), build("b", 40.0, 35.0)]
}
#[test]
fn highest_and_lowest_follow_the_worked_example() {
    let definitions = two_sets();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:speed", Some(FLAT), Comparator::Gte, 0.0)],
        ),
        &[&[6]],
    );
    let first = |sort: &[SortKey]| -> String {
        let l = listing(&q, sort, &pool, &refs);
        assert_eq!(l.combos.len(), 2);
        l.combos[0].sets[0].set_id.to_string()
    };
    let highest = aggregate(AggregateFunction::Highest, SortDirection::Desc);
    let lowest = aggregate(AggregateFunction::Lowest, SortDirection::Desc);
    // Highest DESC: A (50) before B (40). Lowest DESC: B (35) before A (20).
    assert_eq!(first(std::slice::from_ref(&highest)), "equipment_set:a");
    assert_eq!(first(std::slice::from_ref(&lowest)), "equipment_set:b");
    assert_eq!(
        first(&[aggregate(AggregateFunction::Highest, SortDirection::Asc)]),
        "equipment_set:b"
    );
    assert_eq!(
        first(&[aggregate(AggregateFunction::Lowest, SortDirection::Asc)]),
        "equipment_set:a"
    );
    // The members stay selectable on their own.
    assert_eq!(
        first(&[desc("stat:physical_defense", PERCENT)]),
        "equipment_set:a"
    );
    assert_eq!(
        first(&[desc("stat:strategy_defense", PERCENT)]),
        "equipment_set:b"
    );
}

#[test]
fn an_aggregate_counts_a_member_without_contribution_as_zero_and_is_absent_only_without_any() {
    // Set a gives only Physical Defense; set b gives only Strategy Defense; set c nothing.
    let build = |id: &str, bonus: Vec<(String, String, f64)>| {
        SetSpec {
            id: id.into(),
            stages: vec!["BASE".into()],
            source: 0,
            weapons: 1,
            slots: vec![1, 2, 3, 4, 5],
            piece: |slot, _, _, _| Some((["stat:speed"; 6][slot], 1.0)),
            salt: 0,
            bonuses: if bonus.is_empty() {
                vec![]
            } else {
                vec![bonus_at(6, 0, bonus)]
            },
        }
        .build()
    };
    let definitions = vec![
        build("a", vec![action("stat:physical_defense", PCT, 30.0)]),
        build("b", vec![action("stat:strategy_defense", PCT, 10.0)]),
        build("c", vec![]),
    ];
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:speed", Some(FLAT), Comparator::Gte, 0.0)],
        ),
        &[&[6]],
    );
    let order = |sort: SortKey| -> Vec<String> {
        listing(&q, &[sort], &pool, &refs)
            .combos
            .iter()
            .map(|c| c.sets[0].set_id.to_string())
            .collect()
    };
    // Lowest: a = min(30, 0) = 0, b = min(0, 10) = 0, c absent: c is last in both directions.
    for direction in [SortDirection::Desc, SortDirection::Asc] {
        let l = order(aggregate(AggregateFunction::Lowest, direction));
        assert_eq!(l.last().unwrap(), "equipment_set:c", "{direction:?}");
    }
    // Highest DESC: a (30), b (10), c absent.
    assert_eq!(
        order(aggregate(AggregateFunction::Highest, SortDirection::Desc)),
        ["equipment_set:a", "equipment_set:b", "equipment_set:c"]
    );
    // Highest ASC: b (10), a (30), c still last.
    assert_eq!(
        order(aggregate(AggregateFunction::Highest, SortDirection::Asc)),
        ["equipment_set:b", "equipment_set:a", "equipment_set:c"]
    );
}

#[test]
fn absent_values_are_listed_last_whichever_the_direction() {
    // Strategy Defense (percent) comes from set bonuses only, so loadouts of set c at two or four
    // pieces (no Strategy bonus there) have no value for it.
    let q = speed_at_least(0.0);
    let mut seen_absent = false;
    for stat in ["stat:physical_defense", "stat:strategy_defense"] {
        for direction in [SortDirection::Desc, SortDirection::Asc] {
            let key = stat_key(stat, PERCENT, direction);
            check(&q, std::slice::from_ref(&key));
            let expected = oracle(&q, &[key]);
            // Absent combinations (vector entry i64::MAX) are the tail of the listing.
            if let Some(at) = expected.iter().position(|c| c.best[0] == i64::MAX) {
                assert!(expected[at..].iter().all(|c| c.best[0] == i64::MAX));
                assert!(at > 0, "some combination has a value");
                seen_absent = true;
            }
        }
    }
    assert!(
        seen_absent,
        "the fixture must have combinations without the value"
    );
}

#[test]
fn a_sort_changes_the_profiles_but_never_the_valid_results() {
    let q = speed_at_least(0.0);
    let plain = check(&q, &[]);
    let (combos, loadouts) = totals_of(&plain);
    // Sorting by a stat the criteria never read splits profiles that differ only in it.
    for sort in [
        vec![desc("stat:physical_attack", FLAT)],
        vec![desc("stat:physical_defense", FLAT)],
        vec![aggregate(AggregateFunction::Lowest, SortDirection::Desc)],
    ] {
        let sorted = check(&q, &sort);
        assert_eq!(totals_of(&sorted), (combos, loadouts), "{sort:?}");
        assert!(profile_count(&sorted) >= profile_count(&plain), "{sort:?}");
        // The same loadouts, grouped differently.
        for c in &sorted.combos {
            assert_eq!(
                c.profiles.iter().map(|p| p.variants.count).sum::<u64>(),
                c.variant_count
            );
        }
    }
    let by_attack = check(&q, &[desc("stat:physical_attack", FLAT)]);
    assert!(
        profile_count(&by_attack) > profile_count(&plain),
        "physical attack (flat) varies by piece stage and splits profiles"
    );
}

#[test]
fn a_sort_dimension_is_never_a_filter_and_never_prunes() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    // The sort stat nothing contributes to (Strategy Attack): no loadout is dropped for it, in ALL
    // or ANY mode, and the order is simply the default one.
    let nothing = SortKey {
        target: SortTarget::Stat {
            stat_id: "stat:strategy_attack".into(),
            kind: Some(FLAT.into()),
        },
        direction: SortDirection::Desc,
    };
    for q in [
        speed_at_least(0.0),
        query(
            MatchMode::Any,
            vec![
                crit("stat:speed", Some(FLAT), Comparator::Gte, 20.0),
                crit(
                    "stat:physical_defense",
                    Some(PERCENT),
                    Comparator::Gte,
                    30.0,
                ),
            ],
        ),
        // A selective query: the pruning bounds cut most states.
        speed_at_least(25.0),
    ] {
        let plain = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
        let sorted =
            EquipmentSolver::new_sorted(&q, std::slice::from_ref(&nothing), &pool, &refs, &st)
                .unwrap();
        let (a, b) = (plain.rank().unwrap(), sorted.rank().unwrap());
        assert_eq!(a.len(), b.len());
        let names = |s: &EquipmentSolver<'_>, r: &StructuralRanking| {
            s.combinations_slice(r, 0, r.len())
                .unwrap()
                .combinations
                .iter()
                .map(structure_of)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&plain, &a), names(&sorted, &b));
    }
    // A sort stat with enormous values does not change which loadouts are valid either.
    let q = speed_at_least(10.0);
    let expected = oracle(&q, &[]);
    let sorted = check(&q, &[desc("stat:power", FLAT)]);
    assert_eq!(sorted.combos.len(), expected.len());
}

#[test]
fn stage_profiles_follow_the_sort_and_their_variants_open_with_the_same_sort() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    let q = speed_at_least(0.0);
    let sort = [
        desc("stat:physical_defense", FLAT),
        asc("stat:strategy_defense", PERCENT),
    ];
    let solver = EquipmentSolver::new_sorted(&q, &sort, &pool, &refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    let slice = solver.combinations_slice(&ranking, 0, 6).unwrap();
    for combination in &slice.combinations {
        // Inside a combination the profiles never get worse for the first key.
        let firsts: Vec<f64> = combination
            .profiles
            .iter()
            .map(|p| p.representative.sort_values[0].value.unwrap_or(f64::MIN))
            .collect();
        assert!(firsts.windows(2).all(|w| w[0] >= w[1]), "{firsts:?}");
        for profile in &combination.profiles {
            assert_eq!(
                profile.key.totals.len(),
                3,
                "criterion + two sort dimensions"
            );
            let window = solver.variants_window(&profile.key, 0, 50).unwrap();
            assert_eq!(window.total, profile.variants.count);
            assert!(window.complete);
        }
    }
    // A profile key of another sort does not describe a profile of this one.
    let plain = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let key = slice.combinations[0].profiles[0].key.clone();
    assert!(plain.variants_window(&key, 0, 5).is_err());
}

#[test]
fn the_first_loadouts_values_are_reported_for_every_key() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    let q = speed_at_least(0.0);
    let sort = [
        aggregate(AggregateFunction::Highest, SortDirection::Desc),
        desc("stat:power", FLAT),
    ];
    let solver = EquipmentSolver::new_sorted(&q, &sort, &pool, &refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    let slice = solver.combinations_slice(&ranking, 0, 1).unwrap();
    let rep = &slice.combinations[0].profiles[0].representative;
    assert_eq!(rep.sort_values.len(), 2);
    // The canonical ledger's Highest of the two Defense members (percent).
    let e = evaluated()
        .iter()
        .filter(|e| valid(e, &q))
        .find(|e| {
            e.structure
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect::<Vec<_>>()
                == structure_of(&slice.combinations[0])
        })
        .unwrap();
    assert!(rep.sort_values[0].value.is_some());
    assert!(!e.entries.is_empty());
    // Criteria outcomes never include the sort dimensions.
    assert_eq!(rep.outcomes.len(), 1);
}

#[test]
fn sort_keys_that_cannot_be_resolved_are_refused_with_their_own_error() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    let q = speed_at_least(0.0);
    let new = |sort: Vec<SortKey>| EquipmentSolver::new_sorted(&q, &sort, &pool, &refs, &st);
    let code = |r: Result<EquipmentSolver<'_>, GeneratorError>| r.err().unwrap().code();
    // Unknown stat, unknown group, ambiguous type, unknown type.
    assert_eq!(code(new(vec![desc("stat:nope", FLAT)])), "INVALID_SORT");
    let group = |id: &str| SortKey {
        target: SortTarget::Aggregate {
            group_id: id.into(),
            function: AggregateFunction::Highest,
            kind: Some(PERCENT.into()),
        },
        direction: SortDirection::Desc,
    };
    assert_eq!(code(new(vec![group("group:nope")])), "INVALID_SORT");
    let ambiguous = SortKey {
        target: SortTarget::Stat {
            stat_id: "stat:physical_defense".into(),
            kind: None,
        },
        direction: SortDirection::Desc,
    };
    assert_eq!(code(new(vec![ambiguous])), "INVALID_SORT");
    assert_eq!(
        code(new(vec![desc("stat:physical_defense", "ADD_WHATEVER")])),
        "INVALID_SORT"
    );
    // The same value twice, and more keys than the limit.
    assert_eq!(
        code(new(vec![desc("stat:speed", FLAT), asc("stat:speed", FLAT)])),
        "INVALID_SORT"
    );
    let many: Vec<SortKey> = [
        ("stat:physical_defense", PERCENT),
        ("stat:strategy_defense", PERCENT),
        ("stat:speed", FLAT),
        ("stat:power", FLAT),
        ("stat:physical_attack", FLAT),
    ]
    .iter()
    .map(|(s, k)| desc(s, k))
    .collect();
    assert!(many.len() > MAX_SORT_KEYS);
    assert_eq!(code(new(many)), "INVALID_SORT");
    // The limits are what the constants say.
    assert_eq!(MAX_DIMS, 12 + MAX_SORT_DIMS);
    assert_eq!(ORDER_WIDTH, 12 + MAX_SORT_KEYS);
}

#[test]
fn queries_and_sort_specs_round_trip_and_old_requests_still_parse() {
    // The query itself never carries a sort: an old query is unchanged.
    let q: GeneratorQuery = serde_json::from_value(serde_json::json!({
        "match_mode": "ALL",
        "criteria": [{"stat_id": "stat:speed", "comparator": "GTE", "value": 1.0}]
    }))
    .unwrap();
    assert_eq!(q.compositions.len(), 0);
    let sort = vec![
        desc("stat:physical_defense", PERCENT),
        aggregate(AggregateFunction::Lowest, SortDirection::Asc),
    ];
    let json = serde_json::to_value(&sort).unwrap();
    assert_eq!(json[0]["target"]["type"], "STAT");
    assert_eq!(json[0]["direction"], "DESC");
    assert_eq!(json[1]["target"]["type"], "AGGREGATE");
    assert_eq!(json[1]["target"]["function"], "LOWEST");
    let back: Vec<SortKey> = serde_json::from_value(json).unwrap();
    assert_eq!(back, sort);
    // `kind` may be left out.
    let k: SortKey = serde_json::from_value(serde_json::json!({
        "target": {"type": "STAT", "stat_id": "stat:speed"}, "direction": "ASC"
    }))
    .unwrap();
    assert!(matches!(k.target, SortTarget::Stat { kind: None, .. }));
    // Unknown fields are refused, like everywhere else.
    assert!(
        serde_json::from_value::<SortKey>(serde_json::json!({
            "target": {"type": "STAT", "stat_id": "stat:speed", "extra": 1}, "direction": "ASC"
        }))
        .is_err()
    );
}

#[test]
fn pages_of_a_sorted_ranking_are_slices_of_one_listing() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    let q = speed_at_least(0.0);
    let sort = [aggregate(AggregateFunction::Lowest, SortDirection::Desc)];
    let solver = EquipmentSolver::new_sorted(&q, &sort, &pool, &refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    let whole = solver
        .combinations_slice(&ranking, 0, ranking.len())
        .unwrap();
    let mut paged = vec![];
    let mut at = 0;
    while at < ranking.len() {
        paged.extend(
            solver
                .combinations_slice(&ranking, at, at + 3)
                .unwrap()
                .combinations,
        );
        at += 3;
    }
    assert_eq!(
        serde_json::to_value(&whole.combinations).unwrap(),
        serde_json::to_value(&paged).unwrap()
    );
    // A ranking made for one sort is refused by a solver of another listing shape only through the
    // shared shape check; the application keys sessions by sort so that never happens (see the
    // application tests).
    assert_eq!(solver.rank_calls(), 1);
}
