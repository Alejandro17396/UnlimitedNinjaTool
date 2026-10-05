//! Sort Results for the Accessory Generator. As for Equipment, a sort changes the ORDER of the
//! valid loadouts and never which ones are valid: the oracle evaluates every loadout of active pairs
//! of a small pool with the canonical evaluator, filters them with the query's own criteria and
//! orders the Structural Combinations by the sort keys, then the criteria, then the canonical key,
//! without any of the solver's machinery.
mod accessory_support;
use accessory_support::*;
use domain::*;
use engine::accessory_build::{BonusState, evaluate_accessory_build_for};
use engine::accessory_generator::*;
use engine::semantic_filter::{Comparator, MatchMode};
use engine::sort_order::*;
use std::collections::BTreeMap;

const DEFENSE_GROUP: &str = "group:defense";

fn defs() -> Vec<AccessorySetDefinition> {
    vec![alpha().build(), beta().build()]
}
/// A loadout of active pairs, as the canonical evaluator sees it.
struct Evaluated {
    /// The set of each pair unit (Force, Chakra, Agility, Power).
    structure: [String; 4],
    /// (stat, operation, value, is_piece) of every aggregable ledger entry.
    entries: Vec<(String, Operation, f64, bool)>,
}
fn evaluate_all(definitions: &[AccessorySetDefinition]) -> Vec<Evaluated> {
    let refs = refs_of(definitions);
    let st = stats();
    let pool = pool_of(definitions);
    let slot_index = |s: &AccessorySelection| {
        let d = definitions.iter().find(|d| d.id == s.set_id).unwrap();
        let slot = d.pieces.iter().find(|p| p.id == s.piece_id).unwrap().slot;
        ACCESSORY_PAIRS
            .iter()
            .enumerate()
            .find_map(|(u, (_, slots))| slots.iter().position(|x| *x == slot).map(|i| (u, i)))
            .unwrap()
    };
    // Same-set pairs per unit.
    let mut pairs: Vec<Vec<(AccessorySelection, AccessorySelection)>> = vec![vec![]; 4];
    for a in &pool {
        let (unit, i) = slot_index(a);
        if i != 0 {
            continue;
        }
        for b in &pool {
            let (unit_b, j) = slot_index(b);
            if unit_b == unit && j == 1 && b.set_id == a.set_id {
                pairs[unit].push((a.clone(), b.clone()));
            }
        }
    }
    let mut out = vec![];
    let mut at = [0usize; 4];
    'all: loop {
        let p = |u: usize| &pairs[u][at[u]];
        let loadout = ManualAccessoryLoadout {
            headband: Some(p(0).0.clone()),
            necklace: Some(p(0).1.clone()),
            pendant: Some(p(1).0.clone()),
            amulet: Some(p(1).1.clone()),
            bangle: Some(p(2).0.clone()),
            bracelet: Some(p(2).1.clone()),
            gloves: Some(p(3).0.clone()),
            ring: Some(p(3).1.clone()),
        };
        let result = evaluate_accessory_build_for(&loadout, &refs, &st, None).unwrap();
        if result
            .pairs
            .iter()
            .all(|x| matches!(x.state, BonusState::Active))
        {
            out.push(Evaluated {
                structure: std::array::from_fn(|u| p(u).0.set_id.to_string()),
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
                    .map(|b| {
                        (
                            b.entry.stat_id.0.clone(),
                            b.entry.operation,
                            b.entry.value,
                            b.source.piece_id.is_some(),
                        )
                    })
                    .collect(),
            });
        }
        let mut i = 3;
        loop {
            at[i] += 1;
            if at[i] < pairs[i].len() {
                break;
            }
            at[i] = 0;
            if i == 0 {
                break 'all;
            }
            i -= 1;
        }
    }
    out
}
fn op_of(kind: &str) -> Operation {
    if kind == PERCENT {
        Operation::AddPercentPoints
    } else {
        Operation::AddFlat
    }
}
fn fx(v: f64) -> i64 {
    (v * 1e6).round() as i64
}
struct Rules {
    source: ContributionSource,
}
impl Rules {
    fn total(&self, e: &Evaluated, stat: &str, kind: &str) -> Option<f64> {
        let parts: Vec<f64> = e
            .entries
            .iter()
            .filter(|(s, op, _, piece)| {
                s == stat
                    && *op == op_of(kind)
                    && (self.source == ContributionSource::TotalAccessory || !*piece)
            })
            .map(|(_, _, v, _)| *v)
            .collect();
        (!parts.is_empty()).then(|| parts.iter().sum())
    }
    fn key_value(&self, e: &Evaluated, key: &SortKey) -> i64 {
        let fixed: Option<i64> = match &key.target {
            SortTarget::Stat { stat_id, kind } => {
                self.total(e, &stat_id.0, kind.as_deref().unwrap()).map(fx)
            }
            SortTarget::Aggregate {
                group_id,
                function,
                kind,
            } => {
                assert_eq!(group_id, DEFENSE_GROUP);
                let members: Vec<Option<i64>> = ["stat:physical_defense", "stat:strategy_defense"]
                    .iter()
                    .map(|s| self.total(e, s, kind.as_deref().unwrap()).map(fx))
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
            Some(v) if key.direction == SortDirection::Desc => -v,
            Some(v) => v,
        }
    }
    fn criterion_value(&self, e: &Evaluated, c: &engine::semantic_filter::Criterion) -> i64 {
        match self.total(e, &c.stat_id.0, c.kind.as_deref().unwrap()) {
            None => i64::MAX,
            Some(v) => match c.comparator {
                Comparator::Gte | Comparator::Gt => -fx(v),
                Comparator::Lte | Comparator::Lt => fx(v),
                Comparator::Eq => 0,
            },
        }
    }
    fn valid(&self, e: &Evaluated, q: &AccessoryGeneratorQuery) -> bool {
        let holds = |c: &engine::semantic_filter::Criterion| {
            self.total(e, &c.stat_id.0, c.kind.as_deref().unwrap())
                .is_some_and(|v| c.comparator.holds(v, c.value))
        };
        match q.match_mode {
            MatchMode::All => q.criteria.iter().all(holds),
            MatchMode::Any => q.criteria.iter().any(holds),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Combo {
    structure: [String; 4],
    best: Vec<i64>,
    loadouts: u64,
}
fn oracle(
    definitions: &[AccessorySetDefinition],
    evaluated: &[Evaluated],
    q: &AccessoryGeneratorQuery,
    sort: &[SortKey],
) -> Vec<Combo> {
    let rules = Rules { source: q.source };
    let mut by: BTreeMap<[String; 4], (Vec<i64>, u64)> = BTreeMap::new();
    for e in evaluated.iter().filter(|e| rules.valid(e, q)) {
        let mut vector: Vec<i64> = sort.iter().map(|k| rules.key_value(e, k)).collect();
        vector.extend(q.criteria.iter().map(|c| rules.criterion_value(e, c)));
        let slot = by.entry(e.structure.clone()).or_insert((vector.clone(), 0));
        if vector < slot.0 {
            slot.0 = vector;
        }
        slot.1 += 1;
    }
    let ids: Vec<String> = definitions.iter().map(|d| d.id.to_string()).collect();
    let canonical = |s: &[String; 4]| -> Vec<usize> {
        s.iter()
            .map(|id| ids.iter().position(|x| x == id).unwrap())
            .collect()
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
fn stat_key(stat: &str, kind: &str, direction: SortDirection) -> SortKey {
    SortKey {
        target: SortTarget::Stat {
            stat_id: stat.into(),
            kind: Some(kind.into()),
        },
        direction,
    }
}
fn desc(stat: &str, kind: &str) -> SortKey {
    stat_key(stat, kind, SortDirection::Desc)
}
fn asc(stat: &str, kind: &str) -> SortKey {
    stat_key(stat, kind, SortDirection::Asc)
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
fn structure_of(c: &AccessoryCombination) -> [String; 4] {
    let s = &c.sets;
    std::array::from_fn(|u| s[u].set_id.to_string())
}
/// The listing of a solver, whole.
fn listing(
    q: &AccessoryGeneratorQuery,
    sort: &[SortKey],
    pool: &[AccessorySelection],
    refs: &[&AccessorySetDefinition],
) -> Vec<AccessoryCombination> {
    let st = stats();
    let solver = AccessorySolver::new_sorted(q, sort, pool, refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    assert!(ranking.is_complete());
    solver
        .combinations_slice(&ranking, 0, ranking.len())
        .unwrap()
        .combinations
}
fn check(
    evaluated: &[Evaluated],
    q: &AccessoryGeneratorQuery,
    sort: &[SortKey],
) -> Vec<AccessoryCombination> {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let found = listing(q, sort, &pool, &refs);
    let expected = oracle(&definitions, evaluated, q, sort);
    assert!(!expected.is_empty(), "the fixture must have results");
    assert_eq!(
        found.iter().map(structure_of).collect::<Vec<_>>(),
        expected
            .iter()
            .map(|c| c.structure.clone())
            .collect::<Vec<_>>(),
        "combination order for {sort:?}"
    );
    for (got, want) in found.iter().zip(&expected) {
        assert_eq!(got.variant_count, want.loadouts, "{:?}", want.structure);
        assert!(got.complete);
    }
    found
}
fn evaluated() -> &'static Vec<Evaluated> {
    static ALL: std::sync::OnceLock<Vec<Evaluated>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| evaluate_all(&defs()))
}
fn hp_at_least(v: f64) -> AccessoryGeneratorQuery {
    query(
        MatchMode::All,
        vec![crit("stat:hp", Some(PERCENT), Comparator::Gte, v)],
    )
}

#[test]
fn zero_sort_keys_is_exactly_the_default_order() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    for q in [
        hp_at_least(0.0),
        total(hp_at_least(0.0)),
        every_set(hp_at_least(5.0)),
        query(
            MatchMode::Any,
            vec![
                crit("stat:hp", Some(PERCENT), Comparator::Gte, 20.0),
                crit("stat:attack", Some(PERCENT), Comparator::Gte, 40.0),
            ],
        ),
    ] {
        let plain = AccessorySolver::new(&q, &pool, &refs, &st).unwrap();
        let sorted = AccessorySolver::new_sorted(&q, &[], &pool, &refs, &st).unwrap();
        let (a, b) = (plain.rank().unwrap(), sorted.rank().unwrap());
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
    }
}

#[test]
fn the_default_order_is_the_oracle_with_no_keys() {
    check(evaluated(), &hp_at_least(0.0), &[]);
}

#[test]
fn one_stat_in_each_direction_including_one_the_criteria_never_named() {
    let q = hp_at_least(0.0);
    // Attack (percent) is not a criterion: it only orders.
    let d = check(evaluated(), &q, &[desc("stat:attack", PERCENT)]);
    let a = check(evaluated(), &q, &[asc("stat:attack", PERCENT)]);
    assert_ne!(
        d.iter().map(structure_of).collect::<Vec<_>>(),
        a.iter().map(structure_of).collect::<Vec<_>>()
    );
    // A stat that already is a criterion, against its own `>=` preference.
    check(evaluated(), &q, &[asc("stat:hp", PERCENT)]);
    check(evaluated(), &q, &[desc("stat:hp", PERCENT)]);
}

#[test]
fn multi_sort_ties_are_broken_by_the_next_key_and_the_canonical_key() {
    let q = hp_at_least(0.0);
    let first = [desc("stat:hp", PERCENT)];
    let distinct: std::collections::BTreeSet<_> = oracle(&defs(), evaluated(), &q, &first)
        .iter()
        .map(|c| c.best[0])
        .collect();
    let one = check(evaluated(), &q, &first);
    assert!(distinct.len() < one.len(), "the first key must tie");
    check(
        evaluated(),
        &q,
        &[desc("stat:hp", PERCENT), asc("stat:attack", PERCENT)],
    );
    check(
        evaluated(),
        &q,
        &[
            asc("stat:attack", PERCENT),
            desc("stat:hp", PERCENT),
            desc("stat:agility", FLAT),
        ],
    );
}

#[test]
fn both_contribution_sources_order_by_what_each_counts() {
    // Under the bonuses-only source the pieces' flat Agility is outside the order; under the total
    // it takes part.
    let q = hp_at_least(0.0);
    let key = [desc("stat:agility", FLAT)];
    check(evaluated(), &q, &key);
    check(evaluated(), &total(q), &key);
}

#[test]
fn a_sort_changes_the_profiles_but_never_the_valid_results() {
    let q = total(hp_at_least(0.0));
    let plain = check(evaluated(), &q, &[]);
    let totals = |l: &[AccessoryCombination]| {
        (
            l.len(),
            l.iter().map(|c| c.variant_count).sum::<u64>(),
            l.iter().map(|c| c.profiles.len()).sum::<usize>(),
        )
    };
    let (combos, loadouts, profiles) = totals(&plain);
    for sort in [
        vec![desc("stat:attack", PERCENT)],
        vec![desc("stat:agility", FLAT)],
        vec![desc("stat:agility", FLAT), asc("stat:attack", PERCENT)],
    ] {
        let sorted = check(evaluated(), &q, &sort);
        let (c, l, p) = totals(&sorted);
        assert_eq!((c, l), (combos, loadouts), "{sort:?}");
        assert!(p >= profiles, "{sort:?}");
        for combination in &sorted {
            assert_eq!(
                combination
                    .profiles
                    .iter()
                    .map(|p| p.variants.count)
                    .sum::<u64>(),
                combination.variant_count
            );
        }
    }
    // The flat Agility of the pieces varies inside a profile of the default order, so ordering by
    // it must split profiles.
    let by_agility = check(evaluated(), &q, &[desc("stat:agility", FLAT)]);
    assert!(totals(&by_agility).2 > profiles);
}

#[test]
fn a_sort_dimension_is_never_a_filter_never_prunes_and_never_makes_a_set_relevant() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    // A stat nothing contributes to (Strategy Attack): it is ordered by without removing anything.
    let nothing = desc("stat:strategy_attack", PERCENT);
    for q in [
        hp_at_least(0.0),
        hp_at_least(20.0),
        total(hp_at_least(0.0)),
        every_set(hp_at_least(5.0)),
        every_set(total(query(
            MatchMode::All,
            vec![crit("stat:attack", Some(PERCENT), Comparator::Gte, 10.0)],
        ))),
        query(
            MatchMode::Any,
            vec![
                crit("stat:hp", Some(PERCENT), Comparator::Gte, 20.0),
                crit("stat:attack", Some(PERCENT), Comparator::Gte, 40.0),
            ],
        ),
    ] {
        let plain = AccessorySolver::new(&q, &pool, &refs, &st).unwrap();
        // Also a stat that real sets contribute to, which must not make any set "relevant".
        for key in [
            nothing.clone(),
            desc("stat:agility", FLAT),
            desc("stat:attack", PERCENT),
        ] {
            let sorted =
                AccessorySolver::new_sorted(&q, std::slice::from_ref(&key), &pool, &refs, &st)
                    .unwrap();
            let (a, b) = (plain.rank().unwrap(), sorted.rank().unwrap());
            assert_eq!(a.len(), b.len(), "{q:?} {key:?}");
            let sets = |s: &AccessorySolver<'_>, r: &StructuralRanking| {
                let mut v: Vec<_> = s
                    .combinations_slice(r, 0, r.len())
                    .unwrap()
                    .combinations
                    .iter()
                    .map(|c| (structure_of(c), c.variant_count))
                    .collect();
                v.sort();
                v
            };
            assert_eq!(sets(&plain, &a), sets(&sorted, &b));
        }
    }
}

#[test]
fn defense_highest_and_lowest_follow_the_worked_example() {
    // x: Physical 50 / Strategy 20 over its four pairs; y: Physical 40 / Strategy 35.
    let mut x = set("x", &["BASE"], 1);
    let mut y = set("y", &["BASE"], 2);
    x.pairs = (0..4)
        .map(|f| {
            pair_at(
                f,
                0,
                vec![
                    action("stat:physical_defense", PCT, 12.5),
                    action("stat:strategy_defense", PCT, 5.0),
                ],
            )
        })
        .collect();
    y.pairs = (0..4)
        .map(|f| {
            pair_at(
                f,
                0,
                vec![
                    action("stat:physical_defense", PCT, 10.0),
                    action("stat:strategy_defense", PCT, 8.75),
                ],
            )
        })
        .collect();
    let definitions = vec![x.build(), y.build()];
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let q = query(
        MatchMode::All,
        vec![crit(
            "stat:physical_defense",
            Some(PERCENT),
            Comparator::Gte,
            0.0,
        )],
    );
    let ev = evaluate_all(&definitions);
    let first = |sort: SortKey| -> [String; 4] {
        let l = listing(&q, &[sort], &pool, &refs);
        structure_of(&l[0])
    };
    let all = |id: &str| -> [String; 4] { std::array::from_fn(|_| format!("accessory_set:{id}")) };
    assert_eq!(
        first(aggregate(AggregateFunction::Highest, SortDirection::Desc)),
        all("x")
    );
    assert_eq!(
        first(aggregate(AggregateFunction::Lowest, SortDirection::Desc)),
        all("y")
    );
    assert_eq!(
        first(aggregate(AggregateFunction::Highest, SortDirection::Asc)),
        all("y")
    );
    assert_eq!(
        first(aggregate(AggregateFunction::Lowest, SortDirection::Asc)),
        all("x")
    );
    // The members on their own, and the whole listing against the oracle.
    assert_eq!(first(desc("stat:physical_defense", PERCENT)), all("x"));
    assert_eq!(first(desc("stat:strategy_defense", PERCENT)), all("y"));
    for function in [AggregateFunction::Highest, AggregateFunction::Lowest] {
        for direction in [SortDirection::Desc, SortDirection::Asc] {
            let sort = [aggregate(function, direction)];
            let found = listing(&q, &sort, &pool, &refs);
            let expected = oracle(&definitions, &ev, &q, &sort);
            assert_eq!(
                found.iter().map(structure_of).collect::<Vec<_>>(),
                expected
                    .iter()
                    .map(|c| c.structure.clone())
                    .collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn stage_profiles_follow_the_sort_and_their_variants_open_with_the_same_sort() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    let q = total(hp_at_least(0.0));
    let sort = [desc("stat:agility", FLAT), asc("stat:attack", PERCENT)];
    let solver = AccessorySolver::new_sorted(&q, &sort, &pool, &refs, &st).unwrap();
    let ranking = solver.rank().unwrap();
    let slice = solver.combinations_slice(&ranking, 0, 6).unwrap();
    for combination in &slice.combinations {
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
            assert_eq!(profile.representative.outcomes.len(), 1);
            assert_eq!(profile.representative.sort_values.len(), 2);
        }
    }
    // A profile key of another sort is not a profile of the plain query.
    let plain = AccessorySolver::new(&q, &pool, &refs, &st).unwrap();
    assert!(
        plain
            .variants_window(&slice.combinations[0].profiles[0].key, 0, 5)
            .is_err()
    );
}

#[test]
fn sort_keys_that_cannot_be_resolved_are_refused_with_their_own_error() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    let q = hp_at_least(0.0);
    let new = |sort: Vec<SortKey>| AccessorySolver::new_sorted(&q, &sort, &pool, &refs, &st);
    let code = |r: Result<AccessorySolver<'_>, engine::equipment_generator::GeneratorError>| {
        r.err().unwrap().code()
    };
    assert_eq!(code(new(vec![desc("stat:nope", FLAT)])), "INVALID_SORT");
    assert_eq!(
        code(new(vec![desc("stat:hp", PERCENT), asc("stat:hp", PERCENT)])),
        "INVALID_SORT"
    );
    let many: Vec<SortKey> = [
        ("stat:hp", PERCENT),
        ("stat:attack", PERCENT),
        ("stat:agility", FLAT),
        ("stat:power", FLAT),
        ("stat:force", FLAT),
    ]
    .iter()
    .map(|(s, k)| desc(s, k))
    .collect();
    assert_eq!(code(new(many)), "INVALID_SORT");
}

#[test]
fn pages_of_a_sorted_ranking_are_slices_of_one_listing() {
    let definitions = defs();
    let refs = refs_of(&definitions);
    let pool = pool_of(&definitions);
    let st = stats();
    let q = hp_at_least(0.0);
    let sort = [desc("stat:attack", PERCENT), desc("stat:hp", PERCENT)];
    let solver = AccessorySolver::new_sorted(&q, &sort, &pool, &refs, &st).unwrap();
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
    assert_eq!(solver.rank_calls(), 1);
}
