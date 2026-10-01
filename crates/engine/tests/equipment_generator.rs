//! Equipment Combination Generator (M8): exactness against exhaustive canonical evaluation,
//! candidate pools, ordering, paging, pruning and parity with `evaluate_equipment_build_for`.
use domain::*;
use engine::equipment_build::{SelectionIssue, evaluate_equipment_build_for};
use engine::equipment_generator::*;
use engine::equipment_pool::catalogue_pool;
use engine::semantic_filter::{Comparator, ContributionKind, Criterion, MatchMode};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";
const FLAT: &str = "ADD_FLAT|ADDITIVE";
const SLOT_NAMES: [&str; 6] = ["WEAPON", "ARMOR", "HEADBAND", "CLOAK", "BOOTS", "BELT"];

fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap()
}
fn effect(id: &str, target: Value, trigger: &str, actions: &[(&str, &str, f64)]) -> Value {
    json!({
        "id": id, "trigger": trigger, "resolution_timing": "IMMEDIATE",
        "lifetime": {"type": "WHILE_SOURCE_ACTIVE"}, "target": target, "conditions": [],
        "actions": actions.iter().map(|(stat, operation, value)| json!({
            "type": "MODIFY_STAT", "stat_id": stat, "operation": operation, "value": value,
            "stacking_rule": "ADDITIVE"
        })).collect::<Vec<_>>(),
        "calculation_support": "FULL"
    })
}
fn own(id: &str, actions: &[(&str, &str, f64)]) -> Value {
    effect(
        id,
        json!({"side": "SELF", "selection": "ALL"}),
        "ALWAYS",
        actions,
    )
}
fn bonus(threshold: usize, stage: &str, effects: Vec<Value>) -> Value {
    json!({"required_pieces": threshold, "stage": stage, "effects": effects})
}
fn pieces(set: &str, stat: &str, value: f64) -> Vec<Value> {
    SLOT_NAMES
        .iter()
        .map(|slot| {
            let mut piece = json!({
                "id": format!("equipment_piece:{set}_{}", slot.to_lowercase()),
                "slot": slot,
                "stats": [{"stat_id": stat, "value": value}]
            });
            if *slot == "WEAPON" {
                piece["weapon_kind"] = json!("KUNAI");
            }
            piece
        })
        .collect()
}
fn definition(
    set: &str,
    source_stage: &str,
    stat: &str,
    value: f64,
    bonuses: Vec<Value>,
    variants: Vec<Value>,
) -> EquipmentSetDefinition {
    serde_json::from_value(json!({
        "schema_version": "0.4", "id": format!("equipment_set:{set}"), "name": set.to_uppercase(),
        "progression_stage_of_source": source_stage,
        "pieces": pieces(set, stat, value),
        "set_bonuses": bonuses, "variants": variants
    }))
    .unwrap()
}
fn variant(set: &str, stage: &str, stat: &str, value: f64, bonuses: Vec<Value>) -> Value {
    json!({
        "stage": stage,
        "piece_stats": SLOT_NAMES.iter().map(|slot| json!({
            "piece_id": format!("equipment_piece:{set}_{}", slot.to_lowercase()),
            "stats": [{"stat_id": stat, "value": value}]
        })).collect::<Vec<_>>(),
        "set_bonuses": bonuses
    })
}

/// Four small sets built to exercise the rules, not to look like the catalogue:
/// * A: BASE and R1; attack% at 2/4/6 and a flat HP at 4.
/// * B: attack% and control resistance at 2, percentage HP at 4 next to two effects that must never
///   count (a triggered one and one aimed at a role), attack% at 6.
/// * C: attack% at 2/4/6.
/// * D: the biggest pieces, a NEGATIVE attack% at 2, a FLAT physical attack at 4 (the same kind
///   the piece stats use) and control resistance at 6.
fn synthetic() -> Vec<EquipmentSetDefinition> {
    let attack = "stat:attack";
    let hp = "stat:hp";
    let pct = "ADD_PERCENT_POINTS";
    let a = definition(
        "a",
        "BASE",
        "stat:physical_attack",
        100.0,
        vec![
            bonus(2, "BASE", vec![own("a2", &[(attack, pct, 10.0)])]),
            bonus(
                4,
                "BASE",
                vec![own("a4", &[(attack, pct, 5.0), (hp, "ADD_FLAT", 1000.0)])],
            ),
            bonus(6, "BASE", vec![own("a6", &[(attack, pct, 15.0)])]),
        ],
        vec![variant(
            "a",
            "R1",
            "stat:physical_attack",
            130.0,
            vec![
                bonus(2, "R1", vec![own("a2r", &[(attack, pct, 12.0)])]),
                bonus(
                    4,
                    "R1",
                    vec![own("a4r", &[(attack, pct, 6.0), (hp, "ADD_FLAT", 1200.0)])],
                ),
                bonus(6, "R1", vec![own("a6r", &[(attack, pct, 20.0)])]),
            ],
        )],
    );
    let b = definition(
        "b",
        "BASE",
        "stat:physical_attack",
        90.0,
        vec![
            bonus(
                2,
                "BASE",
                vec![own(
                    "b2",
                    &[(attack, pct, 8.0), ("stat:control_resistance", pct, 10.0)],
                )],
            ),
            bonus(
                4,
                "BASE",
                vec![
                    own("b4", &[(hp, pct, 5.0)]),
                    effect(
                        "b4:skill",
                        json!({"side": "SELF", "selection": "ALL"}),
                        "ON_SKILL",
                        &[(attack, pct, 99.0)],
                    ),
                    effect(
                        "b4:role",
                        json!({"side": "SELF", "selection": "ALL", "roles": ["SUPPORT"]}),
                        "ALWAYS",
                        &[(attack, pct, 99.0)],
                    ),
                ],
            ),
            bonus(6, "BASE", vec![own("b6", &[(attack, pct, 25.0)])]),
        ],
        vec![],
    );
    let c = definition(
        "c",
        "BASE",
        "stat:physical_attack",
        110.0,
        vec![
            bonus(2, "BASE", vec![own("c2", &[(attack, pct, 7.0)])]),
            bonus(4, "BASE", vec![own("c4", &[(attack, pct, 3.0)])]),
            bonus(6, "BASE", vec![own("c6", &[(attack, pct, 30.0)])]),
        ],
        vec![],
    );
    let d = definition(
        "d",
        "BASE",
        "stat:physical_attack",
        200.0,
        vec![
            bonus(2, "BASE", vec![own("d2", &[(attack, pct, -5.0)])]),
            bonus(
                4,
                "BASE",
                vec![own("d4", &[("stat:physical_attack", "ADD_FLAT", 5000.0)])],
            ),
            bonus(
                6,
                "BASE",
                vec![own("d6", &[("stat:control_resistance", pct, 40.0)])],
            ),
        ],
        vec![],
    );
    vec![a, b, c, d]
}

fn crit(stat: &str, kind: Option<&str>, comparator: Comparator, value: f64) -> Criterion {
    Criterion {
        stat_id: stat.into(),
        kind: kind.map(str::to_owned),
        comparator,
        value,
    }
}
fn query(match_mode: MatchMode, criteria: Vec<Criterion>) -> GeneratorQuery {
    GeneratorQuery {
        match_mode,
        criteria,
        compositions: vec![],
    }
}
fn slots_of(l: &ManualEquipmentLoadout) -> Vec<&EquipmentSelection> {
    l.slots().into_iter().map(|(_, s)| s.unwrap()).collect()
}
/// Pieces per set, largest first: `[4, 2]`, `[2, 2, 2]`...
fn shape(l: &ManualEquipmentLoadout) -> Vec<usize> {
    let mut counts: BTreeMap<&ContentId, usize> = BTreeMap::new();
    for s in slots_of(l) {
        *counts.entry(&s.set_id).or_default() += 1;
    }
    let mut shape: Vec<usize> = counts.into_values().collect();
    shape.sort_by(|a, b| b.cmp(a));
    shape
}
/// The canonical order of a selection: set, piece, stage rank.
fn order_key(s: &EquipmentSelection) -> (String, String, u32) {
    let rank = match s.stage.0.as_str() {
        "BASE" => 0,
        other => other[1..].parse().unwrap(),
    };
    (s.set_id.0.clone(), s.piece_id.0.clone(), rank)
}
fn loadout_key(l: &ManualEquipmentLoadout) -> Vec<(String, String, u32)> {
    slots_of(l).into_iter().map(order_key).collect()
}

/// Every solution of a solver, paging until nothing is left and keeping only the loadouts.
fn all(solver: &EquipmentSolver<'_>, limit: usize, budget: u64) -> Vec<ManualEquipmentLoadout> {
    let mut found = vec![];
    let mut cursor = None;
    loop {
        let page = solver
            .reference()
            .unwrap()
            .page(cursor.as_ref(), limit, budget)
            .unwrap();
        assert!(page.solutions.len() <= limit);
        found.extend(page.solutions.into_iter().map(|s| s.loadout));
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return found,
        }
    }
}

/// Totals per (stat id, contribution kind id).
type Totals = HashMap<(String, String), f64>;

/// The canonical evaluator on every loadout the four sets can form, as (stat, kind) totals read
/// from its Static Summary. This is the oracle the solver is compared with.
struct Table {
    definitions: Vec<EquipmentSetDefinition>,
    stats: StatCatalogue,
    rows: Vec<(ManualEquipmentLoadout, Totals)>,
}
fn summary_totals(result: &engine::equipment_build::EquipmentBuildResult) -> Totals {
    let mut totals = HashMap::new();
    for g in &result.summary {
        let kind = ContributionKind {
            operation: g.operation,
            stacking_rule: g.stacking_rule.clone(),
            cap_policy: g.cap_policy,
        };
        *totals
            .entry((g.stat_id.0.clone(), kind.id()))
            .or_insert(0.0) += g.value;
    }
    totals
}
fn by_slot(
    pool: &[EquipmentSelection],
    definitions: &[&EquipmentSetDefinition],
) -> Vec<Vec<EquipmentSelection>> {
    let mut slots: Vec<Vec<EquipmentSelection>> = vec![vec![]; 6];
    for s in pool {
        let d = definitions.iter().find(|d| d.id == s.set_id).unwrap();
        let slot = d.pieces.iter().find(|p| p.id == s.piece_id).unwrap().slot;
        slots[EquipmentSlot::ALL.iter().position(|x| *x == slot).unwrap()].push(s.clone());
    }
    slots
}
fn loadout_from(slots: &[Vec<EquipmentSelection>], index: [usize; 6]) -> ManualEquipmentLoadout {
    let pick = |d: usize| Some(slots[d][index[d]].clone());
    ManualEquipmentLoadout {
        weapon: pick(0),
        armor: pick(1),
        headband: pick(2),
        cloak: pick(3),
        boots: pick(4),
        belt: pick(5),
    }
}
fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let definitions = synthetic();
        let stats = stats();
        let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
        let pool = catalogue_pool(&refs).unwrap();
        let slots = by_slot(&pool, &refs);
        let mut rows = vec![];
        let radix: Vec<usize> = slots.iter().map(Vec::len).collect();
        for n in 0..radix.iter().product::<usize>() {
            let mut rest = n;
            let mut index = [0; 6];
            for d in (0..6).rev() {
                index[d] = rest % radix[d];
                rest /= radix[d];
            }
            let loadout = loadout_from(&slots, index);
            let result = evaluate_equipment_build_for(&loadout, &refs, &stats, None).unwrap();
            rows.push((loadout, summary_totals(&result)));
        }
        drop(refs);
        Table {
            definitions,
            stats,
            rows,
        }
    })
}
impl Table {
    fn refs(&self) -> Vec<&EquipmentSetDefinition> {
        self.definitions.iter().collect()
    }
    fn pool(&self) -> Vec<EquipmentSelection> {
        catalogue_pool(&self.refs()).unwrap()
    }
    /// The exhaustive answer, decided from the canonical Static Summary with the shared comparator.
    fn expected(&self, q: &GeneratorQuery, kinds: &[&str]) -> BTreeSet<Vec<(String, String, u32)>> {
        self.rows
            .iter()
            .filter(|(_, totals)| {
                let holds = |(c, kind): (&Criterion, &&str)| {
                    totals
                        .get(&(c.stat_id.0.clone(), kind.to_string()))
                        .is_some_and(|v| c.comparator.holds(*v, c.value))
                };
                let mut checks = q.criteria.iter().zip(kinds).map(holds);
                match q.match_mode {
                    MatchMode::All => checks.all(|x| x),
                    MatchMode::Any => checks.any(|x| x),
                }
            })
            .map(|(l, _)| loadout_key(l))
            .collect()
    }
}
fn solve(
    table: &Table,
    q: &GeneratorQuery,
    pool: &[EquipmentSelection],
) -> Vec<ManualEquipmentLoadout> {
    let refs = table.refs();
    let solver = EquipmentSolver::new(q, pool, &refs, &table.stats).unwrap();
    all(&solver, 500, 1_000_000)
}
fn assert_exact(table: &Table, q: GeneratorQuery, kinds: &[&str]) -> Vec<ManualEquipmentLoadout> {
    let found = solve(table, &q, &table.pool());
    let keys: Vec<_> = found.iter().map(loadout_key).collect();
    let unique: BTreeSet<_> = keys.iter().cloned().collect();
    assert_eq!(unique.len(), keys.len(), "a loadout appeared twice");
    assert_eq!(unique, table.expected(&q, kinds), "{q:?}");
    found
}

#[test]
fn the_solver_finds_exactly_what_exhaustive_canonical_evaluation_finds() {
    let t = table();
    // 5 candidates per slot (A twice: two stages): the whole space is 5^6.
    assert_eq!(t.rows.len(), 15_625);
    let queries = [
        (
            query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Gte, 25.0)],
            ),
            vec![PERCENT],
        ),
        (
            // Flat and percentage HP are separate kinds and must be named.
            query(
                MatchMode::All,
                vec![crit("stat:hp", Some(FLAT), Comparator::Gte, 1000.0)],
            ),
            vec![FLAT],
        ),
        (
            query(
                MatchMode::All,
                vec![crit("stat:hp", Some(PERCENT), Comparator::Gte, 5.0)],
            ),
            vec![PERCENT],
        ),
        (
            query(
                MatchMode::All,
                vec![
                    crit("stat:attack", None, Comparator::Gte, 20.0),
                    crit("stat:control_resistance", None, Comparator::Gte, 10.0),
                ],
            ),
            vec![PERCENT, PERCENT],
        ),
        (
            query(
                MatchMode::Any,
                vec![
                    crit("stat:attack", None, Comparator::Gte, 38.0),
                    crit("stat:hp", Some(FLAT), Comparator::Gte, 1200.0),
                    crit("stat:control_resistance", None, Comparator::Gte, 40.0),
                ],
            ),
            vec![PERCENT, FLAT, PERCENT],
        ),
        (
            // Piece stats and a bonus of the same kind add up (D's 4-piece flat bonus).
            query(
                MatchMode::All,
                vec![crit("stat:physical_attack", None, Comparator::Gte, 1500.0)],
            ),
            vec![FLAT],
        ),
        (
            // A criterion that is an upper bound; only loadouts that contribute to it count.
            query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Lte, 3.0)],
            ),
            vec![PERCENT],
        ),
        (
            query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Eq, 40.0)],
            ),
            vec![PERCENT],
        ),
        (
            query(
                MatchMode::All,
                vec![
                    crit("stat:attack", None, Comparator::Gt, 20.0),
                    crit("stat:attack", None, Comparator::Lt, 30.0),
                ],
            ),
            vec![PERCENT, PERCENT],
        ),
    ];
    for (q, kinds) in queries {
        let found = assert_exact(t, q, &kinds);
        let _ = found;
    }
}

#[test]
fn any_distribution_of_the_six_slots_can_appear() {
    let t = table();
    // Physical attack is a piece stat everywhere: every loadout satisfies this, so the result is
    // the whole space and every distribution of the six slots between the four sets must show up.
    let q = query(
        MatchMode::All,
        vec![crit("stat:physical_attack", None, Comparator::Gte, 0.0)],
    );
    let found = assert_exact(t, q, &[FLAT]);
    assert_eq!(found.len(), 15_625);
    let shapes: BTreeSet<Vec<usize>> = found.iter().map(shape).collect();
    for wanted in [
        vec![6],
        vec![5, 1],
        vec![4, 2],
        vec![4, 1, 1],
        vec![3, 3],
        vec![3, 2, 1],
        vec![2, 2, 2],
        vec![3, 1, 1, 1],
        vec![2, 2, 1, 1],
    ] {
        assert!(shapes.contains(&wanted), "{wanted:?} never explored");
    }
}

#[test]
fn a_solution_of_an_unusual_shape_survives_the_bounds() {
    let t = table();
    // Attack >= 20 and control resistance >= 10 with three B pieces (2-piece bonus: 8% attack and
    // 10% resistance) and three A pieces at R1 (2-piece bonus 12%): 3 + 3, no set is complete.
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 20.0),
            crit("stat:control_resistance", None, Comparator::Gte, 10.0),
        ],
    );
    let found = assert_exact(t, q, &[PERCENT, PERCENT]);
    let wanted = found.iter().find(|l| {
        shape(l) == [3, 3]
            && slots_of(l).iter().all(|s| {
                (s.set_id.0 == "equipment_set:b" && s.stage.0 == "BASE")
                    || (s.set_id.0 == "equipment_set:a" && s.stage.0 == "R1")
            })
    });
    assert!(wanted.is_some(), "the 3 + 3 combination was pruned away");
}

#[test]
fn every_solution_has_one_piece_per_slot_and_is_confirmed_by_the_canonical_evaluator() {
    let t = table();
    let refs = t.refs();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 30.0)],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let page = solver
        .reference()
        .unwrap()
        .page(None, 40, 1_000_000)
        .unwrap();
    assert_eq!(page.solutions.len(), 40);
    assert_eq!(page.stats.oracle_rejections, 0);
    for g in &page.solutions {
        for (slot, s) in g.loadout.slots() {
            let s = s.expect("every slot is filled");
            let d = refs.iter().find(|d| d.id == s.set_id).unwrap();
            assert_eq!(
                d.pieces.iter().find(|p| p.id == s.piece_id).unwrap().slot,
                slot
            );
        }
        // The reported outcome is the canonical ledger's, and it satisfies the query.
        let attack = &g.outcomes[0];
        assert!(attack.matched && attack.calculated.unwrap() >= 30.0);
        let fresh = evaluate_equipment_build_for(&g.loadout, &refs, &t.stats, None).unwrap();
        assert_eq!(fresh.ledger.len(), g.result.ledger.len());
    }
}

#[test]
fn fast_totals_equal_the_canonical_evaluator_on_the_whole_space() {
    let t = table();
    let refs = t.refs();
    let q = query(
        MatchMode::Any,
        vec![
            crit("stat:attack", None, Comparator::Gte, 0.0),
            crit("stat:hp", Some(FLAT), Comparator::Gte, 0.0),
            crit("stat:hp", Some(PERCENT), Comparator::Gte, 0.0),
            crit("stat:control_resistance", None, Comparator::Gte, 0.0),
            crit("stat:physical_attack", None, Comparator::Gte, 0.0),
        ],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let keys = [
        ("stat:attack", PERCENT),
        ("stat:hp", FLAT),
        ("stat:hp", PERCENT),
        ("stat:control_resistance", PERCENT),
        ("stat:physical_attack", FLAT),
    ];
    for (loadout, totals) in &t.rows {
        let fast = solver.fast_totals(loadout).unwrap();
        for (i, (stat, kind)) in keys.iter().enumerate() {
            let canonical = totals.get(&(stat.to_string(), kind.to_string()));
            match (fast[i], canonical) {
                (None, None) => {}
                (Some(a), Some(b)) => assert!((a - b).abs() < 1e-9, "{stat}: {a} vs {b}"),
                (a, b) => panic!("{stat}: fast {a:?} vs canonical {b:?}"),
            }
        }
    }
}

#[test]
fn stages_of_a_set_follow_the_canonical_nth_highest_rule() {
    let t = table();
    let refs = t.refs();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let a = |slot: &str, stage: &str| EquipmentSelection {
        set_id: "equipment_set:a".into(),
        piece_id: format!("equipment_piece:a_{}", slot.to_lowercase())
            .as_str()
            .into(),
        stage: Stage(stage.into()),
    };
    // Four pieces of A at [R1, R1, BASE, BASE]: the 2-piece bonus is R1's (12) and the 4-piece
    // bonus BASE's (5): the fourth-highest piece bounds it. The other two slots are D's.
    let d = |slot: &str| EquipmentSelection {
        set_id: "equipment_set:d".into(),
        piece_id: format!("equipment_piece:d_{}", slot.to_lowercase())
            .as_str()
            .into(),
        stage: Stage("BASE".into()),
    };
    let loadout = ManualEquipmentLoadout {
        weapon: Some(a("weapon", "R1")),
        armor: Some(a("armor", "R1")),
        headband: Some(a("headband", "BASE")),
        cloak: Some(a("cloak", "BASE")),
        boots: Some(d("boots")),
        belt: Some(d("belt")),
    };
    // A: 12 + 5, D (two pieces): -5.
    assert_eq!(solver.fast_totals(&loadout).unwrap()[0], Some(12.0));
    let canonical = evaluate_equipment_build_for(&loadout, &refs, &t.stats, None).unwrap();
    let attack = summary_totals(&canonical)[&("stat:attack".to_string(), PERCENT.to_string())];
    assert_eq!(attack, 12.0);
}

#[test]
fn flat_and_percentage_contributions_stay_separate() {
    let t = table();
    let refs = t.refs();
    let pool = t.pool();
    // HP has two contribution kinds: the criterion must name one, whatever pool is searched.
    let ambiguous = query(
        MatchMode::All,
        vec![crit("stat:hp", None, Comparator::Gte, 1.0)],
    );
    for candidates in [&pool[..], &pool[..1]] {
        assert!(matches!(
            EquipmentSolver::new(&ambiguous, candidates, &refs, &t.stats),
            Err(GeneratorError::InvalidCriteria(_))
        ));
    }
    let flat = query(
        MatchMode::All,
        vec![crit("stat:hp", Some(FLAT), Comparator::Gte, 1000.0)],
    );
    let solver = EquipmentSolver::new(&flat, &pool, &refs, &t.stats).unwrap();
    // Every flat-HP solution has a 4-piece A bonus; none is explained by B's 5%.
    for g in solver
        .reference()
        .unwrap()
        .page(None, 60, 1_000_000)
        .unwrap()
        .solutions
    {
        let hp = &g.outcomes[0];
        assert!(
            hp.parts
                .iter()
                .all(|p| p.source.set_id.0 == "equipment_set:a")
        );
    }
}

#[test]
fn several_sets_add_up_to_one_criterion() {
    let t = table();
    let refs = t.refs();
    // 2 + 2 + 2: A at R1 (12) + B (8) + C (7) = 27, and nothing else can reach 27 without a
    // 6-piece C (40) or B (33) or a complete A at R1 (38).
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Eq, 27.0)],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let page = solver
        .reference()
        .unwrap()
        .page(None, 5, 1_000_000)
        .unwrap();
    let first = &page.solutions[0];
    let sets: BTreeSet<&str> = first.outcomes[0]
        .parts
        .iter()
        .map(|p| p.source.set_id.0.as_str())
        .collect();
    assert!(sets.len() >= 2, "one set cannot explain {sets:?}");
    assert_eq!(first.outcomes[0].calculated, Some(27.0));
}

#[test]
fn effects_that_cannot_be_resolved_standalone_never_count() {
    let t = table();
    let refs = t.refs();
    // B's 4-piece bonus carries +99% attack twice, once triggered and once aimed at a role. If
    // either were counted a B loadout would exceed 99; the largest real total is 40 (six C).
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 41.0)],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let page = solver
        .reference()
        .unwrap()
        .page(None, 5, 1_000_000)
        .unwrap();
    assert!(page.solutions.is_empty());
    assert!(page.next_cursor.is_none());
}

#[test]
fn the_order_is_deterministic_and_pages_never_repeat_or_skip() {
    let t = table();
    let refs = t.refs();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 20.0)],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let whole = all(&solver, 100_000, 10_000_000);
    assert!(whole.len() > 300);
    // Canonical order: strictly increasing slot by slot.
    let keys: Vec<_> = whole.iter().map(loadout_key).collect();
    assert!(keys.windows(2).all(|w| w[0] < w[1]));
    // Any page size, and a rerun, give the same sequence.
    for limit in [1, 7, 64] {
        assert_eq!(all(&solver, limit, 10_000_000), whole, "limit {limit}");
    }
    let again = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    assert_eq!(all(&again, 50, 10_000_000), whole);
    // The pool's order is irrelevant.
    let mut reversed = t.pool();
    reversed.reverse();
    let other = EquipmentSolver::new(&q, &reversed, &refs, &t.stats).unwrap();
    assert_eq!(all(&other, 50, 10_000_000), whole);
}

#[test]
fn a_full_page_knows_exactly_whether_more_exist() {
    let t = table();
    let refs = t.refs();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 20.0)],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let total = all(&solver, 1000, 10_000_000).len();
    let exact = solver
        .reference()
        .unwrap()
        .page(None, total, 10_000_000)
        .unwrap();
    assert_eq!(exact.solutions.len(), total);
    assert!(!exact.has_more() && !exact.budget_exhausted);
    let short = solver
        .reference()
        .unwrap()
        .page(None, total - 1, 10_000_000)
        .unwrap();
    assert!(short.has_more() && !short.budget_exhausted);
    // The cursor is the next result itself.
    assert_eq!(
        short.next_cursor.as_ref().unwrap(),
        &exact.solutions[total - 1].loadout
    );
}

#[test]
fn a_step_budget_pauses_visibly_and_resumes_without_loss() {
    let t = table();
    let refs = t.refs();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 20.0)],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let whole = all(&solver, 100_000, 10_000_000);
    let mut found = vec![];
    let mut cursor: Option<ManualEquipmentLoadout> = None;
    let mut pauses = 0;
    loop {
        let page = solver
            .reference()
            .unwrap()
            .page(cursor.as_ref(), 50, 300)
            .unwrap();
        assert!(page.stats.steps <= 300);
        if page.budget_exhausted {
            pauses += 1;
            assert!(page.has_more(), "a paused search must say where it resumes");
        }
        found.extend(page.solutions.into_iter().map(|s| s.loadout));
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    assert!(pauses > 3, "the budget never stopped the search");
    assert_eq!(found, whole);
}

#[test]
fn bounds_prune_without_losing_solutions() {
    let t = table();
    let refs = t.refs();
    // Demanding: only a few loadouts qualify, so most of the space must be cut.
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 33.0),
            crit("stat:physical_attack", None, Comparator::Gte, 0.0),
        ],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let page = solver
        .reference()
        .unwrap()
        .page(None, 100_000, 10_000_000)
        .unwrap();
    assert!(page.stats.pruned > 0);
    assert!(page.stats.evaluated < 15_625);
    let found: BTreeSet<_> = page
        .solutions
        .iter()
        .map(|g| loadout_key(&g.loadout))
        .collect();
    assert_eq!(found, t.expected(&q, &[PERCENT, FLAT]));
    // Pruning a negative bonus (D's 2-piece: -5) must not hide loadouts that carry it.
    let with_negative = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Lte, -5.0)],
    );
    assert_exact(t, with_negative, &[PERCENT]);
}

#[test]
fn a_reduced_pool_is_all_the_solver_needs() {
    let t = table();
    let refs = t.refs();
    // Only B's and C's pieces (one stage each): the sets A and D do not exist for this search.
    let pool: Vec<EquipmentSelection> = t
        .pool()
        .into_iter()
        .filter(|s| s.set_id.0 == "equipment_set:b" || s.set_id.0 == "equipment_set:c")
        .collect();
    assert_eq!(pool.len(), 12);
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 30.0)],
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &t.stats).unwrap();
    assert_eq!(solver.pool_size(), 12);
    assert_eq!(solver.search_space(), 2f64.powi(6));
    let found = all(&solver, 100, 1_000_000);
    assert!(!found.is_empty());
    for l in &found {
        for s in slots_of(l) {
            assert!(pool.contains(s), "{s:?} is outside the pool");
        }
    }
    // Same answers as filtering the exhaustive table down to those two sets.
    let expected: BTreeSet<_> = t
        .expected(&q, &[PERCENT])
        .into_iter()
        .filter(|k| {
            k.iter()
                .all(|(set, _, _)| set == "equipment_set:b" || set == "equipment_set:c")
        })
        .collect();
    let got: BTreeSet<_> = found.iter().map(loadout_key).collect();
    assert_eq!(got, expected);

    // An artificial pool of single pieces: one candidate per slot, one possible loadout.
    let single: Vec<EquipmentSelection> = SLOT_NAMES
        .iter()
        .map(|slot| EquipmentSelection {
            set_id: "equipment_set:c".into(),
            piece_id: format!("equipment_piece:c_{}", slot.to_lowercase())
                .as_str()
                .into(),
            stage: Stage("BASE".into()),
        })
        .collect();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Eq, 40.0)],
    );
    let solver = EquipmentSolver::new(&q, &single, &refs, &t.stats).unwrap();
    assert_eq!(all(&solver, 10, 1_000).len(), 1);
}

#[test]
fn a_pool_without_a_slot_has_no_loadouts_and_says_which_slot() {
    let t = table();
    let refs = t.refs();
    let pool: Vec<EquipmentSelection> = t
        .pool()
        .into_iter()
        .filter(|s| !s.piece_id.0.ends_with("_belt"))
        .collect();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &t.stats).unwrap();
    let page = solver.reference().unwrap().page(None, 10, 1_000).unwrap();
    assert!(page.solutions.is_empty() && !page.has_more());
    assert_eq!(page.stats.empty_slots, vec![EquipmentSlot::Belt]);
}

#[test]
fn invalid_input_is_reported_with_a_code() {
    let t = table();
    let refs = t.refs();
    let pool = t.pool();
    let ok = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 10.0)],
    );
    let code = |q: &GeneratorQuery, p: &[EquipmentSelection]| {
        EquipmentSolver::new(q, p, &refs, &t.stats)
            .err()
            .map(|e| e.code())
    };
    assert_eq!(
        code(&query(MatchMode::All, vec![]), &pool),
        Some("INVALID_CRITERIA")
    );
    assert_eq!(
        code(
            &query(
                MatchMode::All,
                vec![crit("stat:no_such_stat", None, Comparator::Gte, 1.0)]
            ),
            &pool
        ),
        Some("INVALID_CRITERIA")
    );
    assert_eq!(
        code(
            &query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Gte, f64::NAN)]
            ),
            &pool
        ),
        Some("INVALID_CRITERIA")
    );
    assert_eq!(
        code(
            &query(
                MatchMode::All,
                (0..13)
                    .map(|_| crit("stat:attack", None, Comparator::Gte, 1.0))
                    .collect()
            ),
            &pool
        ),
        Some("INVALID_CRITERIA")
    );
    // A stage the set never recorded, and an unknown set: rejected by the shared selection check.
    let mut bad = pool.clone();
    bad.push(EquipmentSelection {
        set_id: "equipment_set:b".into(),
        piece_id: "equipment_piece:b_belt".into(),
        stage: Stage("R1".into()),
    });
    let e = EquipmentSolver::new(&ok, &bad, &refs, &t.stats)
        .err()
        .unwrap();
    assert_eq!(
        e,
        GeneratorError::InvalidPool {
            index: pool.len(),
            issue: SelectionIssue::StageUnavailable
        }
    );
    assert_eq!(e.code(), "INVALID_POOL");
    bad[0].set_id = "equipment_set:ghost".into();
    assert!(matches!(
        EquipmentSolver::new(&ok, &bad, &refs, &t.stats),
        Err(GeneratorError::InvalidPool {
            index: 0,
            issue: SelectionIssue::UnknownSet
        })
    ));

    let solver = EquipmentSolver::new(&ok, &pool, &refs, &t.stats).unwrap();
    assert_eq!(
        solver
            .reference()
            .unwrap()
            .page(None, 0, 10)
            .err()
            .unwrap()
            .code(),
        "INVALID_LIMIT"
    );
    assert_eq!(
        solver
            .reference()
            .unwrap()
            .page(None, 10, 0)
            .err()
            .unwrap()
            .code(),
        "INVALID_LIMIT"
    );
    let first = solver
        .reference()
        .unwrap()
        .page(None, 1, 1_000_000)
        .unwrap()
        .solutions
        .remove(0)
        .loadout;
    let mut cursor = first.clone();
    cursor.belt = None;
    assert_eq!(
        solver
            .reference()
            .unwrap()
            .page(Some(&cursor), 5, 100)
            .err()
            .unwrap()
            .code(),
        "INVALID_CURSOR"
    );
    let mut cursor = first;
    cursor.belt.as_mut().unwrap().stage = Stage("R9".into());
    assert_eq!(
        solver
            .reference()
            .unwrap()
            .page(Some(&cursor), 5, 100)
            .err()
            .unwrap()
            .code(),
        "INVALID_CURSOR"
    );
}

#[test]
fn duplicated_candidates_are_ignored() {
    let t = table();
    let refs = t.refs();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 30.0)],
    );
    let pool = t.pool();
    let mut doubled = pool.clone();
    doubled.extend(pool.clone());
    let a = EquipmentSolver::new(&q, &pool, &refs, &t.stats).unwrap();
    let b = EquipmentSolver::new(&q, &doubled, &refs, &t.stats).unwrap();
    assert_eq!(a.pool_size(), b.pool_size());
    assert_eq!(all(&a, 200, 10_000_000), all(&b, 200, 10_000_000));
}

// -- The real catalogue ------------------------------------------------------------------------

fn real_definitions() -> Vec<EquipmentSetDefinition> {
    [
        include_str!("../../../data/examples/equipment/yin_yang.json"),
        include_str!("../../../data/examples/equipment/izanami.json"),
        include_str!("../../../data/examples/equipment/iron_will.json"),
    ]
    .iter()
    .map(|text| match serde_json::from_str(text).unwrap() {
        Content::EquipmentSetDefinition(d) => d,
        _ => panic!("not an equipment set"),
    })
    .collect()
}

#[test]
fn the_catalogue_pool_holds_only_selections_the_shared_check_accepts() {
    let definitions = real_definitions();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let pool = catalogue_pool(&refs).unwrap();
    // Yin-Yang 2 stages, Izanami 3, Iron Will 2, eight pieces each.
    assert_eq!(pool.len(), (2 + 3 + 2) * 8);
    for s in &pool {
        let piece = definitions
            .iter()
            .find(|d| d.id == s.set_id)
            .and_then(|d| d.pieces.iter().find(|p| p.id == s.piece_id))
            .unwrap();
        assert!(engine::equipment_build::check_equipment_selection(piece.slot, s, &refs).is_ok());
    }
}

#[test]
fn real_catalogue_totals_match_the_canonical_evaluator_and_attack_50_needs_three_sets() {
    let definitions = real_definitions();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let stats = stats();
    let pool = catalogue_pool(&refs).unwrap();

    // Parity on a spread of real loadouts (every 997th of the whole space).
    let slots = by_slot(&pool, &refs);
    let radix: Vec<usize> = slots.iter().map(Vec::len).collect();
    let space: usize = radix.iter().product();
    assert_eq!(space, 21 * 7usize.pow(5));
    let q = query(
        MatchMode::Any,
        vec![
            crit("stat:attack", None, Comparator::Gte, 0.0),
            crit("stat:agility", None, Comparator::Gte, 0.0),
            crit("stat:hp", None, Comparator::Gte, 0.0),
            crit("stat:control_resistance", None, Comparator::Gte, 0.0),
            crit("stat:physical_attack", None, Comparator::Gte, 0.0),
            crit("stat:damage_rate", None, Comparator::Gte, 0.0),
        ],
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &stats).unwrap();
    let keys = [
        ("stat:attack", PERCENT),
        ("stat:agility", FLAT),
        ("stat:hp", PERCENT),
        ("stat:control_resistance", PERCENT),
        ("stat:physical_attack", FLAT),
        ("stat:damage_rate", PERCENT),
    ];
    let mut checked = 0;
    for n in (0..space).step_by(997) {
        let mut rest = n;
        let mut index = [0; 6];
        for d in (0..6).rev() {
            index[d] = rest % radix[d];
            rest /= radix[d];
        }
        let loadout = loadout_from(&slots, index);
        let canonical =
            summary_totals(&evaluate_equipment_build_for(&loadout, &refs, &stats, None).unwrap());
        let fast = solver.fast_totals(&loadout).unwrap();
        for (i, (stat, kind)) in keys.iter().enumerate() {
            match (
                fast[i],
                canonical.get(&(stat.to_string(), kind.to_string())),
            ) {
                (None, None) => {}
                (Some(a), Some(b)) => assert!((a - b).abs() < 1e-9, "{stat}: {a} vs {b}"),
                (a, b) => panic!("{stat}: fast {a:?} vs canonical {b:?}"),
            }
        }
        checked += 1;
    }
    assert!(checked > 300);

    // Attack% >= 50: no complete set reaches it (Izanami 42, Yin-Yang 40) and no 4 + 2 either, so
    // every answer combines three sets' 2-piece bonuses (20 + 20 + 10).
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 50.0)],
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &stats).unwrap();
    let page = solver
        .reference()
        .unwrap()
        .page(None, 60, 10_000_000)
        .unwrap();
    assert_eq!(page.solutions.len(), 60);
    assert!(page.has_more());
    assert!(page.stats.pruned > 0);
    for g in &page.solutions {
        assert_eq!(shape(&g.loadout), vec![2, 2, 2]);
        assert!(g.outcomes[0].calculated.unwrap() >= 50.0);
    }
}

/// Measurement, not a gate: `cargo test --release -p engine --test equipment_generator
/// measure_real_catalogue -- --ignored --nocapture`.
#[test]
#[ignore = "measurement, not a gate"]
fn measure_real_catalogue() {
    let definitions = real_definitions();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let stats = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let cases = [
        (
            "Attack% >= 50",
            vec![crit("stat:attack", None, Comparator::Gte, 50.0)],
        ),
        (
            "Attack% >= 60 (none exist)",
            vec![crit("stat:attack", None, Comparator::Gte, 60.0)],
        ),
        (
            "Attack% >= 20",
            vec![crit("stat:attack", None, Comparator::Gte, 20.0)],
        ),
        (
            "Attack% >= 40 and Control resistance% >= 40",
            vec![
                crit("stat:attack", None, Comparator::Gte, 40.0),
                crit("stat:control_resistance", None, Comparator::Gte, 40.0),
            ],
        ),
        (
            "Physical attack >= 0 (everything)",
            vec![crit("stat:physical_attack", None, Comparator::Gte, 0.0)],
        ),
        (
            // The bounds contain 41.5 but no loadout reaches it: a full scan with no result.
            "Attack% = 41.5 (none exist, weak bound)",
            vec![crit("stat:attack", None, Comparator::Eq, 41.5)],
        ),
    ];
    for (name, criteria) in cases {
        let q = query(MatchMode::All, criteria);
        let started = std::time::Instant::now();
        let solver = EquipmentSolver::new(&q, &pool, &refs, &stats).unwrap();
        let prepared = started.elapsed();
        let first = solver
            .reference()
            .unwrap()
            .page(None, 25, 50_000_000)
            .unwrap();
        let first_page = started.elapsed();
        // Walk the space (loadouts only) to know the cost; at most 20 pages of results, because
        // confirming every result with the canonical evaluator dominates the time.
        let (mut count, mut steps, mut evaluated, mut pruned, mut pages) =
            (0usize, 0u64, 0u64, 0u64, 0);
        let mut cursor = None;
        let walk = std::time::Instant::now();
        while pages < 20 {
            let page = solver
                .reference()
                .unwrap()
                .page(cursor.as_ref(), 500, 50_000_000)
                .unwrap();
            count += page.solutions.len();
            steps += page.stats.steps;
            evaluated += page.stats.evaluated;
            pruned += page.stats.pruned;
            pages += 1;
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        println!(
            "{name}: pool {} space {} | prepare {:?}, first page ({} results, more: {}) {:?} | exhaustive {:?}: {count} results in {pages} pages, {steps} steps, {evaluated} evaluated, {pruned} pruned",
            solver.pool_size(),
            solver.search_space(),
            prepared,
            first.solutions.len(),
            first.has_more(),
            first_page,
            walk.elapsed(),
        );
    }
}

// -- Stage profiles and structural combinations (M8 revision): one result per mechanically different solution, variants kept ----

fn with_compositions(mut q: GeneratorQuery, compositions: &[&[usize]]) -> GeneratorQuery {
    q.compositions = compositions.iter().map(|c| c.to_vec()).collect();
    q
}
/// A loadout from (set, stage) per slot, in slot order; pieces are the synthetic sets'.
fn built(spec: [(&str, &str); 6]) -> ManualEquipmentLoadout {
    let pick = |slot: usize| {
        let (set, stage) = spec[slot];
        Some(EquipmentSelection {
            set_id: format!("equipment_set:{set}").as_str().into(),
            piece_id: format!("equipment_piece:{set}_{}", SLOT_NAMES[slot].to_lowercase())
                .as_str()
                .into(),
            stage: Stage(stage.into()),
        })
    };
    ManualEquipmentLoadout {
        weapon: pick(0),
        armor: pick(1),
        headband: pick(2),
        cloak: pick(3),
        boots: pick(4),
        belt: pick(5),
    }
}
/// Every Structural Combination of a solver, paging until nothing is left.
fn combinations_all(
    solver: &EquipmentSolver<'_>,
    limit: usize,
    _budget: u64,
) -> Vec<GeneratedCombination> {
    let mut found = vec![];
    let mut cursor = None;
    loop {
        let page = solver.combinations_page(cursor.as_ref(), limit).unwrap();
        assert!(page.order_complete);
        assert!(page.combinations.len() <= limit);
        found.extend(page.combinations);
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return found,
        }
    }
}
/// Every Stage Profile of every combination, combination by combination.
fn profiles_all(solver: &EquipmentSolver<'_>, limit: usize, budget: u64) -> Vec<GeneratedProfile> {
    combinations_all(solver, limit, budget)
        .into_iter()
        .flat_map(|c| c.profiles)
        .collect()
}
/// `equipment_set:a` x2 + ... as (set name without prefix, pieces).
fn structure(sets: &[CombinationSet]) -> Vec<(String, usize)> {
    sets.iter()
        .map(|s| {
            (
                s.set_id.0.trim_start_matches("equipment_set:").to_string(),
                s.pieces,
            )
        })
        .collect()
}
/// Rank of a stage label as the domain names it (BASE 0, Rn n): the oracle's own reading.
fn stage_rank(label: &str) -> i64 {
    match label {
        "BASE" => 0,
        other => other[1..].parse().unwrap(),
    }
}
/// The query vector of a profile, read from its public key and the query alone (smaller lists
/// first): `>=`/`>` prefer larger totals, `<=`/`<` smaller ones, `=` no preference, nothing
/// contributed last.
fn query_vector(q: &GeneratorQuery, totals: &[Option<i64>]) -> Vec<i128> {
    q.criteria
        .iter()
        .zip(totals)
        .map(|(c, total)| match total {
            None => i128::MAX,
            Some(v) => match c.comparator {
                Comparator::Gte | Comparator::Gt => -i128::from(*v),
                Comparator::Lte | Comparator::Lt => i128::from(*v),
                Comparator::Eq => 0,
            },
        })
        .collect()
}
type ProfileSortKey = (
    Vec<i128>,
    Vec<i64>,
    Vec<(String, usize, i64)>,
    Vec<Option<i64>>,
);
/// How the oracle sorts the profiles of a combination: the query vector, then effective-stage
/// progression (the ranks of the active bonuses, most advanced first, compared one by one), then a
/// canonical key.
fn profile_sort_key(q: &GeneratorQuery, key: &StageProfileKey) -> ProfileSortKey {
    let mut progression: Vec<i64> = key.bonuses.iter().map(|b| -stage_rank(&b.stage)).collect();
    progression.sort();
    (
        query_vector(q, &key.totals),
        progression,
        key.bonuses
            .iter()
            .map(|b| (b.set_id.0.clone(), b.threshold, stage_rank(&b.stage)))
            .collect(),
        key.totals.clone(),
    )
}
/// How the oracle sorts the combinations: the best query vector any profile reaches, then the
/// canonical structural key. Nothing about stages.
fn combination_sort_key(
    q: &GeneratorQuery,
    combination: &GeneratedCombination,
) -> (Vec<i128>, Vec<(String, usize)>) {
    (
        combination
            .profiles
            .iter()
            .map(|p| query_vector(q, &p.key.totals))
            .min()
            .unwrap(),
        structure(&combination.sets),
    )
}
/// The combinations are listed in the oracle's order and so are the profiles of each.
fn assert_listing_order(q: &GeneratorQuery, combinations: &[GeneratedCombination]) {
    for pair in combinations.windows(2) {
        assert!(
            combination_sort_key(q, &pair[0]) < combination_sort_key(q, &pair[1]),
            "{:?} before {:?}",
            structure(&pair[0].sets),
            structure(&pair[1].sets)
        );
    }
    for combination in combinations {
        for pair in combination.profiles.windows(2) {
            assert!(
                profile_sort_key(q, &pair[0].key) < profile_sort_key(q, &pair[1].key),
                "profiles of {:?} are not in listing order",
                structure(&combination.sets)
            );
        }
    }
}
/// Every Concrete Variant of a profile in listing order, read `limit` at a time.
fn variants_all(
    solver: &EquipmentSolver<'_>,
    profile: &StageProfileKey,
    limit: usize,
    _budget: u64,
) -> Vec<ManualEquipmentLoadout> {
    let mut found = vec![];
    loop {
        let window = solver.variants_window(profile, found.len(), limit).unwrap();
        assert!(window.complete);
        assert!(window.solutions.len() <= limit);
        found.extend(window.solutions.into_iter().map(|s| s.loadout));
        if window.total == found.len() as u64 {
            return found;
        }
        assert!(
            (found.len() as u64) < window.total,
            "a window came back empty"
        );
    }
}
fn attack_query(at_least: f64) -> GeneratorQuery {
    query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, at_least)],
    )
}

#[test]
fn compositions_are_derived_structural_signatures() {
    assert_eq!(
        possible_compositions(3),
        vec![
            vec![6],
            vec![5, 1],
            vec![4, 2],
            vec![4, 1, 1],
            vec![3, 3],
            vec![3, 2, 1],
            vec![2, 2, 2],
        ]
    );
    assert_eq!(possible_compositions(6).len(), 11);
    assert_eq!(possible_compositions(1), vec![vec![6]]);
    let t = table();
    let refs = t.refs();
    let solver = EquipmentSolver::new(&attack_query(0.0), &t.pool(), &refs, &t.stats).unwrap();
    // The signature of a loadout is read from what it holds, not looked up in a list.
    let shapes = [
        (built([("a", "BASE"); 6]), vec![6]),
        (
            built([
                ("a", "BASE"),
                ("a", "BASE"),
                ("a", "BASE"),
                ("a", "BASE"),
                ("a", "BASE"),
                ("b", "BASE"),
            ]),
            vec![5, 1],
        ),
        (
            built([
                ("a", "BASE"),
                ("a", "BASE"),
                ("a", "BASE"),
                ("a", "BASE"),
                ("b", "BASE"),
                ("b", "BASE"),
            ]),
            vec![4, 2],
        ),
        (
            built([
                ("a", "BASE"),
                ("a", "BASE"),
                ("a", "BASE"),
                ("a", "BASE"),
                ("b", "BASE"),
                ("c", "BASE"),
            ]),
            vec![4, 1, 1],
        ),
        (
            built([
                ("a", "BASE"),
                ("b", "BASE"),
                ("a", "BASE"),
                ("b", "BASE"),
                ("a", "BASE"),
                ("b", "BASE"),
            ]),
            vec![3, 3],
        ),
        (
            built([
                ("c", "BASE"),
                ("a", "BASE"),
                ("b", "BASE"),
                ("a", "BASE"),
                ("b", "BASE"),
                ("a", "BASE"),
            ]),
            vec![3, 2, 1],
        ),
        (
            built([
                ("a", "BASE"),
                ("b", "BASE"),
                ("c", "BASE"),
                ("a", "BASE"),
                ("b", "BASE"),
                ("c", "BASE"),
            ]),
            vec![2, 2, 2],
        ),
    ];
    for (loadout, expected) in shapes {
        assert_eq!(solver.profile_of(&loadout).unwrap().signature(), expected);
        assert_eq!(shape(&loadout), expected);
    }
}

#[test]
fn slot_permutations_of_one_composition_are_one_profile() {
    let t = table();
    let refs = t.refs();
    let solver = EquipmentSolver::new(&attack_query(20.0), &t.pool(), &refs, &t.stats).unwrap();
    // B x2 + C x2 + A x2, in different slots: the same sets, bonuses and totals.
    let one = built([
        ("b", "BASE"),
        ("b", "BASE"),
        ("c", "BASE"),
        ("c", "BASE"),
        ("a", "BASE"),
        ("a", "BASE"),
    ]);
    let two = built([
        ("c", "BASE"),
        ("a", "BASE"),
        ("a", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
        ("c", "BASE"),
    ]);
    let three = built([
        ("a", "BASE"),
        ("c", "BASE"),
        ("b", "BASE"),
        ("c", "BASE"),
        ("b", "BASE"),
        ("a", "BASE"),
    ]);
    let key = solver.profile_of(&one).unwrap();
    assert_eq!(key, solver.profile_of(&two).unwrap());
    assert_eq!(key, solver.profile_of(&three).unwrap());
    // They are still three different loadouts.
    assert_ne!(loadout_key(&one), loadout_key(&two));
    // Another distribution of the same sets is another structural combination (and profile).
    let other = built([
        ("b", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
        ("c", "BASE"),
        ("a", "BASE"),
        ("a", "BASE"),
    ]);
    assert_ne!(key, solver.profile_of(&other).unwrap());
}

#[test]
fn a_piece_stage_that_changes_no_bonus_and_no_criterion_is_a_variant() {
    let t = table();
    let refs = t.refs();
    let solver = EquipmentSolver::new(&attack_query(20.0), &t.pool(), &refs, &t.stats).unwrap();
    // A x3 with stages [R1, R1, BASE] or [R1, R1, R1]: the 2-piece bonus is R1's in both (the
    // second-highest piece is R1) and there is no 4-piece bonus, so nothing the query reads changes.
    let with_base = built([
        ("a", "R1"),
        ("a", "R1"),
        ("a", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
    ]);
    let all_r1 = built([
        ("a", "R1"),
        ("a", "R1"),
        ("a", "R1"),
        ("b", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
    ]);
    assert_eq!(
        solver.profile_of(&with_base).unwrap(),
        solver.profile_of(&all_r1).unwrap()
    );
    // But a stage that changes the bonus's stage changes the profile (R1 -> BASE: 12% -> 10%).
    let weaker = built([
        ("a", "R1"),
        ("a", "BASE"),
        ("a", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
    ]);
    let k_all = solver.profile_of(&all_r1).unwrap();
    let k_weaker = solver.profile_of(&weaker).unwrap();
    assert_ne!(k_all, k_weaker);
    assert_ne!(k_all.bonuses, k_weaker.bonuses);
    assert_ne!(k_all.totals, k_weaker.totals);
}

#[test]
fn a_stage_that_changes_a_requested_total_is_a_different_profile() {
    let t = table();
    let refs = t.refs();
    // Physical attack is a piece stat (A: 100 at BASE, 130 at R1): asking for it keeps the stage
    // of every piece visible, so the two loadouts above are no longer the same solution.
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 20.0),
            crit("stat:physical_attack", None, Comparator::Gte, 0.0),
        ],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let with_base = built([
        ("a", "R1"),
        ("a", "R1"),
        ("a", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
    ]);
    let all_r1 = built([
        ("a", "R1"),
        ("a", "R1"),
        ("a", "R1"),
        ("b", "BASE"),
        ("b", "BASE"),
        ("b", "BASE"),
    ]);
    let (a, b) = (
        solver.profile_of(&with_base).unwrap(),
        solver.profile_of(&all_r1).unwrap(),
    );
    assert_eq!(a.bonuses, b.bonuses);
    assert_ne!(a.totals, b.totals);
    assert_ne!(a, b);
    // And the criterion is really evaluated on those stages: 130 + 130 + 100 + 270 versus 3 x 130 + 270.
    assert_eq!(solver.fast_totals(&with_base).unwrap()[1], Some(630.0));
    assert_eq!(solver.fast_totals(&all_r1).unwrap()[1], Some(660.0));
    // A threshold on it only admits the variants that reach it.
    let strict = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 20.0),
            crit("stat:physical_attack", None, Comparator::Gte, 660.0),
        ],
    );
    let solver = EquipmentSolver::new(&strict, &t.pool(), &refs, &t.stats).unwrap();
    let found: BTreeSet<_> = all(&solver, 500, 10_000_000)
        .iter()
        .map(loadout_key)
        .collect();
    assert!(found.contains(&loadout_key(&all_r1)));
    assert!(!found.contains(&loadout_key(&with_base)));
}

#[test]
fn combinations_group_every_concrete_loadout_and_lose_none() {
    let t = table();
    let refs = t.refs();
    let q = attack_query(20.0);
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let flat: Vec<_> = all(&solver, 1000, 10_000_000)
        .iter()
        .map(loadout_key)
        .collect();
    let combinations = combinations_all(&solver, 50, 10_000_000);
    let profiles: usize = combinations.iter().map(|c| c.profiles.len()).sum();
    assert!(combinations.len() > 5 && profiles > combinations.len());
    // Far fewer combinations than profiles than loadouts: that is the point.
    assert!(
        combinations.len() < profiles,
        "{} vs {profiles}",
        combinations.len()
    );
    assert!(profiles * 10 < flat.len());
    let mut seen = BTreeSet::new();
    let mut structures = std::collections::HashSet::new();
    let mut keys = std::collections::HashSet::new();
    for combination in &combinations {
        assert!(
            structures.insert(structure(&combination.sets)),
            "a combination appeared twice"
        );
        assert!(combination.complete);
        let mut in_combination = 0;
        for profile in &combination.profiles {
            assert_eq!(profile.key.sets, combination.sets);
            assert!(keys.insert(profile.key.clone()), "a profile appeared twice");
            let variants = variants_all(&solver, &profile.key, 40, 10_000_000);
            assert!(!variants.is_empty());
            // Counts come from the scan, variants from the listing: they must agree.
            assert_eq!(profile.variants.count as usize, variants.len());
            assert!(profile.variants.complete);
            in_combination += variants.len();
            // Listed in the listing order: strictly increasing under the solver's comparison.
            for pair in variants.windows(2) {
                assert_eq!(
                    solver.compare_variants(&pair[0], &pair[1]).unwrap(),
                    std::cmp::Ordering::Less
                );
            }
            for v in &variants {
                // Every variant really belongs to the profile and satisfies the query.
                assert_eq!(solver.profile_of(v).unwrap(), profile.key);
                assert!(seen.insert(loadout_key(v)), "a variant is in two profiles");
            }
            assert!(variants.contains(&profile.representative.loadout));
        }
        assert_eq!(combination.variant_count as usize, in_combination);
    }
    let flat: BTreeSet<_> = flat.into_iter().collect();
    assert_eq!(seen, flat, "a concrete loadout was lost or invented");
    // Combinations and their profiles come in the listing order, whatever the page size.
    assert_listing_order(&q, &combinations);
    for limit in [1, 3, 7] {
        let again: Vec<_> = combinations_all(&solver, limit, 10_000_000)
            .into_iter()
            .map(|c| {
                (
                    c.sets,
                    c.profiles.into_iter().map(|p| p.key).collect::<Vec<_>>(),
                )
            })
            .collect();
        assert_eq!(
            again,
            combinations
                .iter()
                .map(|c| (
                    c.sets.clone(),
                    c.profiles.iter().map(|p| p.key.clone()).collect::<Vec<_>>()
                ))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn profile_keys_match_the_canonical_evaluation() {
    let t = table();
    let refs = t.refs();
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 10.0),
            crit("stat:physical_attack", None, Comparator::Gte, 0.0),
        ],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    for (index, (loadout, _)) in t.rows.iter().enumerate().step_by(97) {
        let canonical = evaluate_equipment_build_for(loadout, &refs, &t.stats, None).unwrap();
        let totals = summary_totals(&canonical);
        let key = solver.profile_of(loadout).unwrap();
        let mut sets: BTreeMap<String, usize> = BTreeMap::new();
        for s in slots_of(loadout) {
            *sets.entry(s.set_id.0.clone()).or_default() += 1;
        }
        assert_eq!(
            key.sets
                .iter()
                .map(|s| (s.set_id.0.clone(), s.pieces))
                .collect::<Vec<_>>(),
            sets.into_iter().collect::<Vec<_>>(),
            "row {index}"
        );
        let mut bonuses: Vec<_> = canonical
            .active_bonuses
            .iter()
            .map(|b| {
                (
                    b.set_id.0.clone(),
                    b.bonus.required_pieces,
                    b.bonus.stage.0.clone(),
                )
            })
            .collect();
        bonuses.sort();
        assert_eq!(
            key.bonuses
                .iter()
                .map(|b| (b.set_id.0.clone(), b.threshold, b.stage.clone()))
                .collect::<Vec<_>>(),
            bonuses,
            "row {index}"
        );
        for (i, (stat, kind)) in [("stat:attack", PERCENT), ("stat:physical_attack", FLAT)]
            .iter()
            .enumerate()
        {
            let expected = totals
                .get(&(stat.to_string(), kind.to_string()))
                .map(|v| (v * 1e6).round() as i64);
            assert_eq!(key.totals[i], expected, "row {index} {stat}");
        }
    }
}

#[test]
fn a_profile_keeps_every_variant_and_prefers_only_a_dominant_one() {
    let t = table();
    let refs = t.refs();
    let q = with_compositions(attack_query(12.0), &[&[3, 3]]);
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let profiles = profiles_all(&solver, 50, 10_000_000);
    // A x3 (2-piece bonus at R1: 12%) + B x3 (8%): total 20, whatever the stages and slots.
    let profile = profiles
        .iter()
        .find(|f| {
            f.key
                .sets
                .iter()
                .map(|s| (s.set_id.0.as_str(), s.pieces))
                .collect::<Vec<_>>()
                == [("equipment_set:a", 3), ("equipment_set:b", 3)]
                && f.key
                    .bonuses
                    .iter()
                    .any(|b| b.set_id.0 == "equipment_set:a" && b.stage == "R1")
        })
        .expect("the A + B profile");
    assert!(profile.variants.complete);
    let variants = variants_all(&solver, &profile.key, 25, 10_000_000);
    assert_eq!(profile.variants.count as usize, variants.len());
    // Variants with BASE pieces are kept next to the all-R1 ones...
    let stages = |l: &ManualEquipmentLoadout| -> Vec<String> {
        slots_of(l)
            .iter()
            .filter(|s| s.set_id.0 == "equipment_set:a")
            .map(|s| s.stage.0.clone())
            .collect()
    };
    assert!(
        variants
            .iter()
            .any(|v| stages(v).contains(&"BASE".to_string()))
    );
    assert!(variants.iter().any(|v| stages(v).iter().all(|s| s == "R1")));
    // ...and the representative is the one that is at least as good everywhere: every A piece R1.
    assert!(profile.variants.representative_is_dominant && !profile.variants.has_tradeoffs);
    assert!(
        stages(&profile.representative.loadout)
            .iter()
            .all(|s| s == "R1")
    );
}

/// Two sets whose pieces differ by slot: the set F has the better weapon AND the better armor
/// but, placed alone among five E pieces, it can only improve one of them.
fn trade_off_sets() -> Vec<EquipmentSetDefinition> {
    let set = |id: &str, weapon: f64, armor: f64| {
        let piece = |slot: &str, stat: &str, value: f64| {
            let mut p = json!({
                "id": format!("equipment_piece:{id}_{}", slot.to_lowercase()),
                "slot": slot, "stats": [{"stat_id": stat, "value": value}]
            });
            if slot == "WEAPON" {
                p["weapon_kind"] = json!("KUNAI");
            }
            p
        };
        let mut pieces = vec![
            piece("WEAPON", "stat:physical_attack", weapon),
            piece("ARMOR", "stat:physical_defense", armor),
        ];
        for slot in ["HEADBAND", "CLOAK", "BOOTS", "BELT"] {
            pieces.push(piece(slot, "stat:hp", 10.0));
        }
        serde_json::from_value(json!({
            "schema_version": "0.4", "id": format!("equipment_set:{id}"), "name": id,
            "progression_stage_of_source": "BASE", "pieces": pieces,
            "set_bonuses": [
                bonus(2, "BASE", vec![own(&format!("{id}2"), &[("stat:attack", "ADD_PERCENT_POINTS", 10.0)])]),
                bonus(4, "BASE", vec![own(&format!("{id}4"), &[("stat:attack", "ADD_PERCENT_POINTS", 5.0)])])
            ],
            "variants": []
        }))
        .unwrap()
    };
    vec![set("e", 300.0, 100.0), set("f", 500.0, 300.0)]
}

#[test]
fn variants_with_trade_offs_are_all_kept_and_none_is_called_better() {
    let definitions = trade_off_sets();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let stats = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = with_compositions(attack_query(15.0), &[&[5, 1]]);
    let solver = EquipmentSolver::new(&q, &pool, &refs, &stats).unwrap();
    let profiles = profiles_all(&solver, 10, 1_000_000);
    assert_eq!(profiles.len(), 2, "E x5 + F x1 and F x5 + E x1");
    let profile = profiles
        .iter()
        .find(|f| f.key.sets[0].set_id.0 == "equipment_set:e" && f.key.sets[0].pieces == 5)
        .unwrap();
    // The single F piece can sit in any of the six slots: six variants, all kept.
    let variants = variants_all(&solver, &profile.key, 2, 1_000_000);
    assert_eq!(variants.len(), 6);
    assert_eq!(profile.variants.count, 6);
    assert!(profile.variants.complete);
    // F's weapon raises physical attack, F's armor raises physical defense, neither beats the
    // other: no dominant variant, nothing is ranked, the representative is just the first.
    assert!(profile.variants.has_tradeoffs);
    assert!(!profile.variants.representative_is_dominant);
    // (the first in canonical order, whatever order the variants are listed in)
    assert_eq!(
        loadout_key(&profile.representative.loadout),
        variants.iter().map(loadout_key).min().unwrap()
    );
    let holds_f = |slot: usize| {
        variants
            .iter()
            .any(|v| slots_of(v)[slot].set_id.0 == "equipment_set:f")
    };
    assert!(holds_f(0) && holds_f(1));
}

/// A combination as its structure and the keys of its profiles: what a page must reproduce.
type Shape = (Vec<(String, usize)>, Vec<StageProfileKey>);
fn shapes_of(combinations: Vec<GeneratedCombination>) -> Vec<Shape> {
    combinations
        .into_iter()
        .map(|c| {
            (
                structure(&c.sets),
                c.profiles.into_iter().map(|p| p.key).collect(),
            )
        })
        .collect()
}
fn signature_of(sets: &[(String, usize)]) -> Vec<usize> {
    let mut signature: Vec<usize> = sets.iter().map(|(_, pieces)| *pieces).collect();
    signature.sort_by(|a, b| b.cmp(a));
    signature
}

#[test]
fn a_composition_filter_is_part_of_the_search_and_its_pages() {
    let t = table();
    let refs = t.refs();
    let everything = {
        let solver = EquipmentSolver::new(&attack_query(20.0), &t.pool(), &refs, &t.stats).unwrap();
        shapes_of(combinations_all(&solver, 100, 10_000_000))
    };
    assert!(everything.iter().any(|(s, _)| signature_of(s) == [2, 2, 2]));
    assert!(everything.iter().any(|(s, _)| signature_of(s) != [2, 2, 2]));

    let only = with_compositions(attack_query(20.0), &[&[2, 2, 2]]);
    let solver = EquipmentSolver::new(&only, &t.pool(), &refs, &t.stats).unwrap();
    let expected: Vec<_> = everything
        .iter()
        .filter(|(s, _)| signature_of(s) == [2, 2, 2])
        .cloned()
        .collect();
    // Small pages: every page holds only 2 + 2 + 2 combinations, from the first to the last.
    let mut got = vec![];
    let mut cursor = None;
    let mut steps = 0;
    loop {
        let page = solver.combinations_page(cursor.as_ref(), 1).unwrap();
        assert!(!page.combinations.is_empty() || page.next_cursor.is_none());
        for c in &page.combinations {
            assert_eq!(signature_of(&structure(&c.sets)), vec![2, 2, 2]);
            for p in &c.profiles {
                assert_eq!(p.key.signature(), vec![2, 2, 2]);
            }
        }
        steps += page.stats.states_processed;
        got.extend(shapes_of(page.combinations));
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    assert_eq!(got, expected);
    // The filter cuts the walk itself: far fewer aggregate states than the unfiltered search needs.
    let unfiltered = EquipmentSolver::new(&attack_query(20.0), &t.pool(), &refs, &t.stats).unwrap();
    let mut unfiltered_steps = 0;
    let mut cursor = None;
    loop {
        let page = unfiltered.combinations_page(cursor.as_ref(), 1).unwrap();
        unfiltered_steps += page.stats.states_processed;
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    assert!(steps < unfiltered_steps, "{steps} vs {unfiltered_steps}");
    // The flat loadouts honor it too.
    for l in all(&solver, 500, 10_000_000) {
        assert_eq!(shape(&l), vec![2, 2, 2]);
    }
}

#[test]
fn several_compositions_can_be_selected_together() {
    let t = table();
    let refs = t.refs();
    let base = {
        let solver = EquipmentSolver::new(&attack_query(20.0), &t.pool(), &refs, &t.stats).unwrap();
        shapes_of(combinations_all(&solver, 100, 10_000_000))
    };
    // Unsorted input is normalized; a repeated signature is ignored.
    let q = with_compositions(attack_query(20.0), &[&[2, 4], &[2, 2, 2], &[4, 2]]);
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let got = shapes_of(combinations_all(&solver, 3, 10_000_000));
    let expected: Vec<_> = base
        .iter()
        .filter(|(s, _)| [vec![4, 2], vec![2, 2, 2]].contains(&signature_of(s)))
        .cloned()
        .collect();
    assert!(expected.len() > 2);
    assert_eq!(got, expected);
    // Pages cut differently stay inside the selection and give the same listing.
    for limit in [1, 2] {
        let again = shapes_of(combinations_all(&solver, limit, 0));
        assert_eq!(again, expected);
    }
}

#[test]
fn invalid_compositions_and_profiles_are_refused_with_codes() {
    let t = table();
    let refs = t.refs();
    for bad in [&[3, 2][..], &[6, 0], &[], &[7], &[3, 3, 1]] {
        let q = with_compositions(attack_query(1.0), &[bad]);
        assert_eq!(
            EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats)
                .err()
                .map(|e| e.code()),
            Some("INVALID_CRITERIA"),
            "{bad:?}"
        );
    }
    let solver = EquipmentSolver::new(&attack_query(20.0), &t.pool(), &refs, &t.stats).unwrap();
    let key = solver
        .profile_of(&built([
            ("a", "BASE"),
            ("a", "BASE"),
            ("b", "BASE"),
            ("b", "BASE"),
            ("c", "BASE"),
            ("c", "BASE"),
        ]))
        .unwrap();
    let code = |k: &StageProfileKey| solver.variants_window(k, 0, 5).err().map(|e| e.code());
    assert_eq!(code(&key), None);
    let mut ghost = key.clone();
    ghost.sets[0].set_id = "equipment_set:ghost".into();
    assert_eq!(code(&ghost), Some("INVALID_PROFILE"));
    let mut short = key.clone();
    short.sets[0].pieces = 1;
    assert_eq!(code(&short), Some("INVALID_PROFILE"));
    let mut wrong_criteria = key;
    wrong_criteria.totals.push(None);
    assert_eq!(code(&wrong_criteria), Some("INVALID_PROFILE"));
}

#[test]
fn a_physical_attack_criterion_keeps_the_slot_assignment_that_reaches_it() {
    let t = table();
    let refs = t.refs();
    // Physical attack per piece is 100 (A base), 130 (A R1), 90 (B), 110 (C), 200 (D): 1000 needs
    // at least some D pieces or R1 pieces, so only the loadouts that really reach it may appear and each profile keeps its totals.
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 20.0),
            crit("stat:physical_attack", None, Comparator::Gte, 720.0),
        ],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let flat = all(&solver, 500, 10_000_000);
    let expected = t.expected(&q, &[PERCENT, FLAT]);
    assert_eq!(
        flat.iter().map(loadout_key).collect::<BTreeSet<_>>(),
        expected
    );
    let profiles = profiles_all(&solver, 100, 10_000_000);
    let mut grouped = BTreeSet::new();
    for f in &profiles {
        assert!(f.key.totals[1].unwrap() >= 720_000_000);
        for v in variants_all(&solver, &f.key, 50, 10_000_000) {
            grouped.insert(loadout_key(&v));
        }
    }
    assert_eq!(grouped, expected);
}

// -- Structural Combination -> Stage Profile -> Concrete Variant -----------------------------------

fn only_sets(combinations: &[GeneratedCombination], wanted: &[(&str, usize)]) -> Vec<usize> {
    combinations
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            structure(&c.sets)
                == wanted
                    .iter()
                    .map(|(s, n)| (s.to_string(), *n))
                    .collect::<Vec<_>>()
        })
        .map(|(i, _)| i)
        .collect()
}
/// Bonuses a profile names, as (set, threshold, stage).
fn bonus_names(key: &StageProfileKey) -> Vec<(String, usize, String)> {
    key.bonuses
        .iter()
        .map(|b| {
            (
                b.set_id.0.trim_start_matches("equipment_set:").to_string(),
                b.threshold,
                b.stage.clone(),
            )
        })
        .collect()
}

#[test]
fn stages_of_one_set_never_split_the_structural_combination() {
    let t = table();
    let refs = t.refs();
    let solver = EquipmentSolver::new(&attack_query(20.0), &t.pool(), &refs, &t.stats).unwrap();
    let combinations = combinations_all(&solver, 50, 10_000_000);
    // A x2 + B x2 + C x2 is ONE combination whatever the stage of A's pieces.
    let found = only_sets(&combinations, &[("a", 2), ("b", 2), ("c", 2)]);
    assert_eq!(found.len(), 1);
    let combination = &combinations[found[0]];
    // Its profiles: A's 2-piece bonus at BASE (10%) or at R1 (12%), and nothing else. The query
    // asks for Attack, so the 12% profile lists first.
    let stages: Vec<_> = combination
        .profiles
        .iter()
        .map(|p| {
            bonus_names(&p.key)
                .into_iter()
                .find(|(set, threshold, _)| set == "a" && *threshold == 2)
                .map(|(_, _, stage)| stage)
                .unwrap()
        })
        .collect();
    assert_eq!(stages, ["R1", "BASE"]);
    assert_ne!(combination.profiles[0].key, combination.profiles[1].key);
    // The other structural combinations do not repeat it under another stage.
    assert_eq!(
        combinations
            .iter()
            .filter(|c| structure(&c.sets) == structure(&combination.sets))
            .count(),
        1
    );
    // Every concrete loadout with those sets is one of its variants, none is lost.
    let flat = all(&solver, 2000, 10_000_000);
    let of_structure = flat
        .iter()
        .filter(|l| {
            let mut sets: Vec<_> = slots_of(l)
                .iter()
                .map(|s| s.set_id.0.trim_start_matches("equipment_set:").to_string())
                .collect();
            sets.sort();
            sets.iter().filter(|s| *s == "a").count() == 2
                && sets.iter().filter(|s| *s == "b").count() == 2
                && sets.iter().filter(|s| *s == "c").count() == 2
        })
        .count();
    assert_eq!(combination.variant_count as usize, of_structure);
    assert_eq!(
        combination
            .profiles
            .iter()
            .map(|p| p.variants.count)
            .sum::<u64>(),
        combination.variant_count
    );
}

#[test]
fn a_combination_is_canonical_whatever_order_the_sets_are_found_in() {
    let t = table();
    let refs = t.refs();
    let q = attack_query(20.0);
    let normal = {
        let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
        combinations_all(&solver, 7, 10_000_000)
    };
    // Reversed and doubled pools, and definitions handed over in another order.
    let mut pool = t.pool();
    pool.reverse();
    pool.extend(t.pool());
    let mut reversed_refs = refs.clone();
    reversed_refs.reverse();
    let solver = EquipmentSolver::new(&q, &pool, &reversed_refs, &t.stats).unwrap();
    let shuffled = combinations_all(&solver, 3, 10_000_000);
    let summary = |list: &[GeneratedCombination]| {
        list.iter()
            .map(|c| {
                (
                    c.sets.clone(),
                    c.variant_count,
                    c.profiles
                        .iter()
                        .map(|p| (p.key.clone(), p.variants.count))
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(summary(&normal), summary(&shuffled));
    // The sets of a combination are listed by id, and 2 + 2 + 2 is the same whatever slots hold them.
    for c in &normal {
        let ids: Vec<_> = c.sets.iter().map(|s| s.set_id.0.clone()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
    }
    let three = only_sets(&normal, &[("a", 2), ("b", 2), ("c", 2)]);
    assert_eq!(three.len(), 1);
}

#[test]
fn four_plus_two_stays_apart_from_two_plus_two_plus_two() {
    let t = table();
    let refs = t.refs();
    let solver = EquipmentSolver::new(&attack_query(20.0), &t.pool(), &refs, &t.stats).unwrap();
    let combinations = combinations_all(&solver, 50, 10_000_000);
    let signatures: BTreeSet<Vec<usize>> = combinations
        .iter()
        .map(|c| signature_of(&structure(&c.sets)))
        .collect();
    assert!(signatures.contains(&vec![4, 2]) && signatures.contains(&vec![2, 2, 2]));
    // A structure is one or the other, and a 4 + 2 never lists a 2 + 2 + 2 profile.
    for c in &combinations {
        let signature = signature_of(&structure(&c.sets));
        for p in &c.profiles {
            assert_eq!(p.key.signature(), signature);
        }
    }
    // Filtering by 4 + 2 leaves only those, the same ones the unfiltered search found.
    let q = with_compositions(attack_query(20.0), &[&[4, 2]]);
    let filtered = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let got = shapes_of(combinations_all(&filtered, 5, 10_000_000));
    let expected: Vec<_> = shapes_of(combinations)
        .into_iter()
        .filter(|(s, _)| signature_of(s) == [4, 2])
        .collect();
    assert!(!expected.is_empty());
    assert_eq!(got, expected);
}

#[test]
fn six_pieces_of_one_set_are_one_combination_with_several_stage_profiles() {
    let t = table();
    let refs = t.refs();
    let q = with_compositions(attack_query(1.0), &[&[6]]);
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let combinations = combinations_all(&solver, 50, 10_000_000);
    // A, B and C reach 1% with six pieces; D (-5%) does not. The best Attack each can reach is
    // C 40% (7 + 3 + 30), A 38% (R1: 12 + 6 + 20) and B 33% (8 + 0 + 25): that is their order.
    let names: Vec<_> = combinations.iter().map(|c| structure(&c.sets)).collect();
    assert_eq!(
        names,
        [
            vec![("c".to_string(), 6)],
            vec![("a".to_string(), 6)],
            vec![("b".to_string(), 6)]
        ]
    );
    assert_listing_order(&q, &combinations);
    let a = &combinations[1];
    // A has BASE and R1. With k R1 pieces out of 6 the engine's N-th highest rule gives:
    //   k = 0, 1 -> 2p BASE, 4p BASE, 6p BASE        (1 + 6 variants)
    //   k = 2, 3 -> 2p R1,   4p BASE, 6p BASE        (15 + 20)
    //   k = 4, 5 -> 2p R1,   4p R1,   6p BASE        (15 + 6)
    //   k = 6    -> 2p R1,   4p R1,   6p R1          (1)
    // Listed by Attack (38, 33, 32, 30): the order of the query, not of the stages.
    let expected = [
        ([("a", 2, "R1"), ("a", 4, "R1"), ("a", 6, "R1")], 1),
        ([("a", 2, "R1"), ("a", 4, "R1"), ("a", 6, "BASE")], 21),
        ([("a", 2, "R1"), ("a", 4, "BASE"), ("a", 6, "BASE")], 35),
        ([("a", 2, "BASE"), ("a", 4, "BASE"), ("a", 6, "BASE")], 7),
    ];
    assert_eq!(a.profiles.len(), 4);
    for (profile, (bonuses, count)) in a.profiles.iter().zip(expected) {
        assert_eq!(
            bonus_names(&profile.key),
            bonuses
                .iter()
                .map(|(s, n, st)| (s.to_string(), *n, st.to_string()))
                .collect::<Vec<_>>()
        );
        assert_eq!(profile.variants.count, count);
        assert!(profile.variants.complete);
        // Every variant of the profile has exactly those effective bonuses in the canonical
        // evaluation, and its attack total is what the engine's Static Summary says.
        for v in variants_all(&solver, &profile.key, 13, 10_000_000) {
            let canonical = evaluate_equipment_build_for(&v, &refs, &t.stats, None).unwrap();
            let mut active: Vec<_> = canonical
                .active_bonuses
                .iter()
                .map(|b| {
                    (
                        b.set_id.0.trim_start_matches("equipment_set:").to_string(),
                        b.bonus.required_pieces,
                        b.bonus.stage.0.clone(),
                    )
                })
                .collect();
            active.sort_by_key(|(_, threshold, _)| *threshold);
            assert_eq!(active, bonus_names(&profile.key));
        }
    }
    // 64 loadouts in all (two stages per piece, six slots) and none is hidden.
    assert_eq!(a.variant_count, 64);
    assert!(a.complete);
    // The other two sets have a single stage: one profile and one variant each.
    for other in [&combinations[0], &combinations[2]] {
        assert_eq!(other.profiles.len(), 1);
        assert_eq!(other.variant_count, 1);
    }
}

#[test]
fn only_profiles_that_satisfy_the_query_appear_and_dominated_ones_are_kept() {
    let t = table();
    let refs = t.refs();
    // A x6 reaches 30% (all BASE), 32% (2p R1), 33% (2p and 4p R1), 38% (all R1).
    let profiles_with = |at_least: f64| {
        let q = with_compositions(attack_query(at_least), &[&[6]]);
        let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
        let combinations = combinations_all(&solver, 50, 10_000_000);
        let a = only_sets(&combinations, &[("a", 6)]);
        combinations[a[0]]
            .profiles
            .iter()
            .map(|p| (p.key.totals[0].unwrap() / 1_000_000, p.variants.count))
            .collect::<Vec<_>>()
    };
    // Nothing is dropped because R1 is "better": the BASE profile stays next to the R1 ones (Attack
    // asked for, so the larger total lists first).
    assert_eq!(profiles_with(30.0), [(38, 1), (33, 21), (32, 35), (30, 7)]);
    // A stricter query shows only the profiles that really reach it, not the whole combination.
    assert_eq!(profiles_with(32.5), [(38, 1), (33, 21)]);
    assert_eq!(profiles_with(35.0), [(38, 1)]);
    // Every variant of a shown profile satisfies it: the listing and the counts agree with the
    // flat exhaustive search.
    let q = with_compositions(attack_query(32.5), &[&[6]]);
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let flat: Vec<_> = all(&solver, 500, 10_000_000)
        .into_iter()
        .filter(|l| slots_of(l).iter().all(|s| s.set_id.0 == "equipment_set:a"))
        .collect();
    assert_eq!(flat.len(), 22);
    // An ANY query keeps the same rule per profile.
    let any = with_compositions(
        query(
            MatchMode::Any,
            vec![
                crit("stat:attack", None, Comparator::Gte, 35.0),
                crit("stat:hp", Some(FLAT), Comparator::Gte, 1_000.0),
            ],
        ),
        &[&[6]],
    );
    let solver = EquipmentSolver::new(&any, &t.pool(), &refs, &t.stats).unwrap();
    let combinations = combinations_all(&solver, 50, 10_000_000);
    let a = only_sets(&combinations, &[("a", 6)]);
    // The 4-piece bonus (1000 or 1200 HP) is active when 4+ pieces reach it: every profile with a
    // 4-piece bonus satisfies it, and all four do (BASE 1000 >= 1000).
    assert_eq!(combinations[a[0]].profiles.len(), 4);
}

#[test]
fn two_physical_assignments_with_the_same_semantics_share_a_profile() {
    let t = table();
    let refs = t.refs();
    // R1 on weapon + armor versus R1 on headband + cloak (A's pieces all have the same stat, so
    // neither the bonuses nor any total changes): one profile, two different loadouts.
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 20.0),
            crit("stat:physical_attack", None, Comparator::Gte, 0.0),
        ],
    );
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    // Two A pieces at R1 placed in different slots (weapon+armor vs headband+cloak) are one
    // profile: the same bonuses and the same totals.
    let in_front = built([
        ("a", "R1"),
        ("a", "R1"),
        ("b", "BASE"),
        ("b", "BASE"),
        ("c", "BASE"),
        ("c", "BASE"),
    ]);
    let behind = built([
        ("b", "BASE"),
        ("b", "BASE"),
        ("a", "R1"),
        ("a", "R1"),
        ("c", "BASE"),
        ("c", "BASE"),
    ]);
    assert_eq!(
        solver.profile_of(&in_front).unwrap(),
        solver.profile_of(&behind).unwrap()
    );
    // They are still two different concrete variants of it.
    assert_ne!(loadout_key(&in_front), loadout_key(&behind));
    let key = solver.profile_of(&in_front).unwrap();
    let variants = variants_all(&solver, &key, 200, 10_000_000);
    assert!(
        variants
            .iter()
            .any(|v| loadout_key(v) == loadout_key(&in_front))
    );
    assert!(
        variants
            .iter()
            .any(|v| loadout_key(v) == loadout_key(&behind))
    );
}

#[test]
fn direct_piece_contributions_that_differ_are_not_grouped_when_the_query_reads_them() {
    let definitions = trade_off_sets();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let stats = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let run = |criteria: Vec<Criterion>| {
        let q = with_compositions(query(MatchMode::All, criteria), &[&[5, 1]]);
        let solver = EquipmentSolver::new(&q, &pool, &refs, &stats).unwrap();
        combinations_all(&solver, 10, 1_000_000)
    };
    let e5_f1 = |combinations: &[GeneratedCombination]| {
        let found = only_sets(combinations, &[("e", 5), ("f", 1)]);
        assert_eq!(found.len(), 1);
        combinations[found[0]].clone()
    };
    // Reading only Attack %, F's weapon, armor or any other piece changes no bonus and no
    // criterion: one profile, six variants, and it says the variants trade off.
    let plain = e5_f1(&run(vec![crit("stat:attack", None, Comparator::Gte, 15.0)]));
    assert_eq!(plain.profiles.len(), 1);
    assert_eq!(plain.profiles[0].variants.count, 6);
    assert!(plain.profiles[0].variants.has_tradeoffs);
    // Reading Physical Attack: F's weapon adds 500 instead of E's 300, so the profile splits in
    // the piece stats and nothing of that difference is hidden.
    let physical = e5_f1(&run(vec![
        crit("stat:attack", None, Comparator::Gte, 15.0),
        crit("stat:physical_attack", None, Comparator::Gte, 0.0),
    ]));
    let counts: Vec<_> = physical.profiles.iter().map(|p| p.variants.count).collect();
    assert_eq!(counts, [1, 5]);
    let totals: Vec<_> = physical
        .profiles
        .iter()
        .map(|p| p.key.totals[1].unwrap() / 1_000_000)
        .collect();
    assert_eq!(totals, [500, 300]);
    // Reading both physical attack and physical defense: F in the weapon, in the armor or in
    // another slot are three different results.
    let both = e5_f1(&run(vec![
        crit("stat:attack", None, Comparator::Gte, 15.0),
        crit("stat:physical_attack", None, Comparator::Gte, 0.0),
        crit("stat:physical_defense", None, Comparator::Gte, 0.0),
    ]));
    let counts: Vec<_> = both.profiles.iter().map(|p| p.variants.count).collect();
    // Physical Attack first, then Physical Defense: the weapon, the armor, then the four others.
    assert_eq!(counts, [1, 1, 4]);
    assert_eq!(both.variant_count, 6);
    // A threshold only lets through the profiles that reach it.
    let strict = e5_f1(&run(vec![
        crit("stat:attack", None, Comparator::Gte, 15.0),
        crit("stat:physical_attack", None, Comparator::Gte, 400.0),
    ]));
    assert_eq!(strict.profiles.len(), 1);
    assert_eq!(strict.profiles[0].variants.count, 1);
    assert!(strict.profiles[0].key.totals[1].unwrap() >= 400_000_000);
}

#[test]
fn a_scan_that_reaches_its_cap_says_the_counts_are_at_least() {
    let t = table();
    let refs = t.refs();
    let q = with_compositions(attack_query(1.0), &[&[6]]);
    let exact = {
        let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
        combinations_all(&solver, 50, 10_000_000)
    };
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats)
        .unwrap()
        .with_profile_caps(24, 1_000_000);
    let capped = combinations_all(&solver, 50, 10_000_000);
    assert_eq!(
        capped.len(),
        exact.len(),
        "every combination is still found"
    );
    let a = &capped[only_sets(&capped, &[("a", 6)])[0]];
    assert!(!a.complete);
    assert!(a.variant_count < 64);
    for p in &a.profiles {
        // An incomplete scan reports neither a dominant variant nor trade-offs: it does not know.
        assert!(!p.variants.complete);
        assert!(!p.variants.has_tradeoffs && !p.variants.representative_is_dominant);
    }
    // The complete ones are untouched.
    assert_eq!(capped.iter().filter(|c| c.complete).count(), 2);
}

#[test]
fn profile_keys_of_the_public_api_round_trip_and_are_refused_when_foreign() {
    let t = table();
    let refs = t.refs();
    let q = with_compositions(attack_query(1.0), &[&[6]]);
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let combinations = combinations_all(&solver, 50, 10_000_000);
    let key = combinations[only_sets(&combinations, &[("a", 6)])[0]].profiles[1]
        .key
        .clone();
    // A key that names a bonus the set never records is refused, not guessed.
    let mut foreign = key.clone();
    foreign.bonuses[0].stage = "R9".into();
    assert_eq!(
        solver
            .variants_window(&foreign, 0, 5)
            .err()
            .map(|e| e.code()),
        Some("INVALID_PROFILE")
    );
    // A profile the query does not admit has no variants: nothing is invented for it.
    let mut unwanted = key.clone();
    unwanted.totals[0] = Some(1_000_000);
    let none = solver.variants_window(&unwanted, 0, 5).unwrap();
    assert!(none.solutions.is_empty() && none.total == 0);
}

// -- Listing order and windows of the Concrete Variants of a Stage Profile -------------------------

/// The profile of A x6 (a single set, two stages) with `k` R1 pieces, `k` in 2..=3 (35 variants).
fn a_six_profile(solver: &EquipmentSolver<'_>) -> Vec<GeneratedCombination> {
    let combinations = combinations_all(solver, 50, 10_000_000);
    let a = only_sets(&combinations, &[("a", 6)]);
    vec![combinations[a[0]].clone()]
}
/// The profile of a combination that has `variants` Concrete Variants.
fn profile_with(combination: &GeneratedCombination, variants: u64) -> &GeneratedProfile {
    let found: Vec<_> = combination
        .profiles
        .iter()
        .filter(|p| p.variants.count == variants)
        .collect();
    assert_eq!(found.len(), 1);
    found[0]
}
/// R1 pieces of a loadout of set A (rank 1) against BASE (rank 0), most advanced first, as the
/// frontend-independent oracle of the stage tie-break.
fn ranks_desc(l: &ManualEquipmentLoadout) -> Vec<u32> {
    let mut ranks: Vec<u32> = slots_of(l).iter().map(|s| order_key(s).2).collect();
    ranks.sort_by(|a, b| b.cmp(a));
    ranks
}

#[test]
fn variants_are_listed_by_stage_advancement_then_canonically() {
    let t = table();
    let refs = t.refs();
    let q = with_compositions(attack_query(1.0), &[&[6]]);
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let combination = &a_six_profile(&solver)[0];
    for profile in &combination.profiles {
        let listed = variants_all(&solver, &profile.key, 6, 0);
        assert_eq!(listed.len() as u64, profile.variants.count);
        // Every criterion ties inside a profile, so the order is: the variant whose most advanced
        // piece is more advanced first, then the second most advanced..., then the canonical key.
        let expected = {
            let mut sorted = listed.clone();
            sorted.sort_by(|a, b| {
                ranks_desc(b)
                    .cmp(&ranks_desc(a))
                    .then_with(|| loadout_key(a).cmp(&loadout_key(b)))
            });
            sorted
        };
        assert_eq!(
            listed.iter().map(loadout_key).collect::<Vec<_>>(),
            expected.iter().map(loadout_key).collect::<Vec<_>>()
        );
    }
    // 2p R1 / 4p BASE profile (k = 2 or 3 pieces at R1): the three-R1 variants come first, in
    // canonical order among themselves (the first one has its R1 pieces in the LAST three slots),
    // then the two-R1 ones.
    let second = listed_ranks(&solver, &profile_with(combination, 35).key);
    assert_eq!(second.len(), 35);
    assert!(second[..20].iter().all(|r| r.iter().sum::<u32>() == 3));
    assert!(second[20..].iter().all(|r| r.iter().sum::<u32>() == 2));
    let first = &variants_all(&solver, &profile_with(combination, 35).key, 6, 0)[0];
    let stages: Vec<_> = slots_of(first).iter().map(|s| s.stage.0.clone()).collect();
    assert_eq!(stages, ["BASE", "BASE", "BASE", "R1", "R1", "R1"]);
    // The first profile holds the all-BASE loadout and the six one-R1 loadouts: the R1 ones first.
    let zero_one = variants_all(&solver, &profile_with(combination, 7).key, 6, 0);
    let first_ranks: Vec<u32> = zero_one
        .iter()
        .map(|l| ranks_desc(l).iter().sum())
        .collect();
    assert_eq!(first_ranks, [1, 1, 1, 1, 1, 1, 0]);
}
fn listed_ranks(solver: &EquipmentSolver<'_>, key: &StageProfileKey) -> Vec<Vec<u32>> {
    variants_all(solver, key, 7, 0)
        .iter()
        .map(ranks_desc)
        .collect()
}

#[test]
fn the_listing_order_does_not_depend_on_how_the_pool_was_given() {
    let t = table();
    let refs = t.refs();
    let q = with_compositions(attack_query(20.0), &[&[2, 2, 2]]);
    let normal = {
        let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
        profiles_all(&solver, 50, 10_000_000)
            .iter()
            .map(|p| {
                (
                    p.key.clone(),
                    variants_all(&solver, &p.key, 6, 0)
                        .iter()
                        .map(loadout_key)
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
    };
    let mut pool = t.pool();
    pool.reverse();
    pool.extend(t.pool());
    let mut reversed = refs.clone();
    reversed.reverse();
    let solver = EquipmentSolver::new(&q, &pool, &reversed, &t.stats).unwrap();
    let other: Vec<_> = profiles_all(&solver, 50, 10_000_000)
        .iter()
        .map(|p| {
            (
                p.key.clone(),
                variants_all(&solver, &p.key, 4, 0)
                    .iter()
                    .map(loadout_key)
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    assert_eq!(normal, other);
    assert!(normal.iter().any(|(_, v)| v.len() > 6));
}

#[test]
fn the_query_criteria_order_the_variants_in_the_order_they_were_defined() {
    let t = table();
    let refs = t.refs();
    // A x6 at BASE: attack 30%, physical attack 600. B x6: attack 33%, physical attack 540.
    let a6 = built([("a", "BASE"); 6]);
    let b6 = built([("b", "BASE"); 6]);
    let order = |criteria: Vec<Criterion>| {
        let solver =
            EquipmentSolver::new(&query(MatchMode::All, criteria), &t.pool(), &refs, &t.stats)
                .unwrap();
        solver.compare_variants(&a6, &b6).unwrap()
    };
    use std::cmp::Ordering::{Greater, Less};
    let attack = |c: Comparator, v: f64| crit("stat:attack", None, c, v);
    let physical = |c: Comparator, v: f64| crit("stat:physical_attack", None, c, v);
    // `>=`: larger first. Attack first: B (33) before A (30)...
    assert_eq!(
        order(vec![
            attack(Comparator::Gte, 1.0),
            physical(Comparator::Gte, 1.0)
        ]),
        Greater
    );
    // ...physical attack first: A (600) before B (540). Criteria are never reordered.
    assert_eq!(
        order(vec![
            physical(Comparator::Gte, 1.0),
            attack(Comparator::Gte, 1.0)
        ]),
        Less
    );
    // `>`: the same direction as `>=`.
    assert_eq!(order(vec![attack(Comparator::Gt, 1.0)]), Greater);
    // `<=` / `<`: smaller first, so the direction inverts.
    assert_eq!(order(vec![attack(Comparator::Lte, 100.0)]), Less);
    assert_eq!(order(vec![attack(Comparator::Lt, 100.0)]), Less);
    assert_eq!(order(vec![physical(Comparator::Lte, 9999.0)]), Greater);
    // A second criterion only decides when the first ties (here it does not).
    assert_eq!(
        order(vec![
            attack(Comparator::Lte, 100.0),
            physical(Comparator::Gte, 1.0)
        ]),
        Less
    );
    // `=` states no preference: the order falls through to the canonical key (A before B) whatever
    // the totals are, and nothing weighs one loadout against the other.
    assert_eq!(order(vec![attack(Comparator::Eq, 30.0)]), Less);
    assert_eq!(order(vec![physical(Comparator::Eq, 600.0)]), Less);
}

#[test]
fn stats_the_query_did_not_ask_for_never_order_variants() {
    let definitions = trade_off_sets();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let stats = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let solver = EquipmentSolver::new(
        &with_compositions(attack_query(15.0), &[&[5, 1]]),
        &pool,
        &refs,
        &stats,
    )
    .unwrap();
    let pick = |f_slot: usize| {
        let mut spec = [("e", "BASE"); 6];
        spec[f_slot] = ("f", "BASE");
        built(spec)
    };
    // F in the weapon slot has 500 physical attack against 300; the query never asked for it, so
    // the variant with E's weapon still lists first (canonical key: e before f), and the order does
    // not flip when the criterion is the one that is asked.
    assert_eq!(
        solver.compare_variants(&pick(1), &pick(0)).unwrap(),
        std::cmp::Ordering::Less
    );
    let asks = EquipmentSolver::new(
        &with_compositions(
            query(
                MatchMode::All,
                vec![
                    crit("stat:attack", None, Comparator::Gte, 15.0),
                    crit("stat:physical_attack", None, Comparator::Gte, 0.0),
                ],
            ),
            &[&[5, 1]],
        ),
        &pool,
        &refs,
        &stats,
    )
    .unwrap();
    assert_eq!(
        asks.compare_variants(&pick(1), &pick(0)).unwrap(),
        std::cmp::Ordering::Greater
    );
}
#[test]
fn windows_cover_exactly_the_variants_of_the_profile() {
    let t = table();
    let refs = t.refs();
    let q = with_compositions(attack_query(1.0), &[&[6]]);
    let solver = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let combination = &a_six_profile(&solver)[0];
    let profile = profile_with(combination, 35);
    let whole = solver.variants_window(&profile.key, 0, 100).unwrap();
    assert_eq!(
        (whole.total, whole.complete, whole.solutions.len()),
        (35, true, 35)
    );
    let listing: Vec<_> = whole
        .solutions
        .iter()
        .map(|s| loadout_key(&s.loadout))
        .collect();
    let window =
        |offset: usize, limit: usize| solver.variants_window(&profile.key, offset, limit).unwrap();
    let keys = |w: &VariantsWindow| {
        w.solutions
            .iter()
            .map(|s| loadout_key(&s.loadout))
            .collect::<Vec<_>>()
    };
    // First page, a middle page (it crosses the boundary of the stage groups: 20 + 15), the last
    // partial page and a page past the end.
    let first = window(0, 6);
    assert_eq!(keys(&first), listing[0..6]);
    assert_eq!((first.total, first.offset), (35, 0));
    let middle = window(18, 6);
    assert_eq!(keys(&middle), listing[18..24]);
    let last = window(30, 6);
    assert_eq!(keys(&last), listing[30..35]);
    assert_eq!(last.solutions.len(), 5);
    let beyond = window(36, 6);
    assert!(beyond.solutions.is_empty());
    assert_eq!((beyond.total, beyond.complete), (35, true));
    let edge = window(35, 6);
    assert!(edge.solutions.is_empty() && edge.total == 35);
    // Any page size walks the same sequence and never changes which variants belong to the profile.
    for size in [1, 4, 6, 13, 50] {
        let mut stitched = vec![];
        let mut offset = 0;
        while offset < 35 {
            let w = window(offset, size);
            assert!(w.solutions.len() <= size);
            stitched.extend(keys(&w));
            offset += size;
        }
        assert_eq!(stitched, listing, "page size {size}");
    }
    let members: BTreeSet<_> = listing.iter().cloned().collect();
    assert_eq!(members.len(), 35);
    for w in whole.solutions {
        // Every returned loadout is the canonical evaluator's and belongs to the profile.
        assert_eq!(solver.profile_of(&w.loadout).unwrap(), profile.key);
        assert!(w.outcomes.iter().all(|o| o.matched));
    }
    // Only the window is evaluated by the canonical evaluator and returned: a window of one is one.
    assert_eq!(window(20, 1).solutions.len(), 1);
    assert_eq!(
        solver
            .variants_window(&profile.key, 0, 0)
            .err()
            .map(|e| e.code()),
        Some("INVALID_LIMIT")
    );
}

#[test]
fn a_window_reports_at_least_when_the_scan_reached_its_cap() {
    let t = table();
    let refs = t.refs();
    let q = with_compositions(attack_query(1.0), &[&[6]]);
    let exact = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats).unwrap();
    let key = profile_with(&a_six_profile(&exact)[0], 35).key.clone();
    let capped = EquipmentSolver::new(&q, &t.pool(), &refs, &t.stats)
        .unwrap()
        .with_profile_caps(24, 1_000_000);
    let window = capped.variants_window(&key, 0, 6).unwrap();
    assert!(!window.complete);
    assert!(window.total < 35);
}
// -- Listing order of the three levels ------------------------------------------------------------

/// A set whose only bonus is at six pieces (Attack % and HP %): six pieces of it are one Structural
/// Combination with exactly that vector, so the order of combinations can be read off the numbers.
fn six_bonus_set(set: &str, attack: f64, hp: f64) -> EquipmentSetDefinition {
    definition(
        set,
        "BASE",
        "stat:physical_attack",
        100.0,
        vec![bonus(
            6,
            "BASE",
            vec![own(
                &format!("{set}6"),
                &[
                    ("stat:attack", "ADD_PERCENT_POINTS", attack),
                    ("stat:hp", "ADD_PERCENT_POINTS", hp),
                ],
            )],
        )],
        vec![],
    )
}
fn attack_hp(a: Comparator, av: f64, h: Comparator, hv: f64) -> Vec<Criterion> {
    vec![
        crit("stat:attack", None, a, av),
        crit("stat:hp", None, h, hv),
    ]
}
/// The combinations of a query over `sets` in listing order, as their set names joined (`s3x6`).
fn listed(
    sets: &[EquipmentSetDefinition],
    q: &GeneratorQuery,
    limit: usize,
) -> (Vec<String>, Vec<GeneratedCombination>) {
    let refs: Vec<&EquipmentSetDefinition> = sets.iter().collect();
    let pool = catalogue_pool(&refs).unwrap();
    let st = stats();
    let solver = EquipmentSolver::new(q, &pool, &refs, &st).unwrap();
    let combinations = combinations_all(&solver, limit, 0);
    assert_listing_order(q, &combinations);
    let names = combinations
        .iter()
        .map(|c| {
            structure(&c.sets)
                .iter()
                .map(|(s, n)| format!("{s}x{n}"))
                .collect::<Vec<_>>()
                .join("+")
        })
        .collect();
    (names, combinations)
}
fn six_only(mode: MatchMode, criteria: Vec<Criterion>) -> GeneratorQuery {
    with_compositions(query(mode, criteria), &[&[6]])
}

#[test]
fn combinations_are_listed_by_the_best_query_vector_in_the_order_the_criteria_were_defined() {
    // (Attack, HP): s1 (50, 10), s2 (45, 50), s3 (50, 20), s4 (40, 90).
    let sets = vec![
        six_bonus_set("s1", 50.0, 10.0),
        six_bonus_set("s2", 45.0, 50.0),
        six_bonus_set("s3", 50.0, 20.0),
        six_bonus_set("s4", 40.0, 90.0),
    ];
    use Comparator::*;
    let order = |criteria: Vec<Criterion>| listed(&sets, &six_only(MatchMode::All, criteria), 50).0;
    // The first criterion decides; the second breaks a tie on the first (s3 and s1 share Attack 50).
    assert_eq!(
        order(attack_hp(Gte, 1.0, Gte, 1.0)),
        ["s3x6", "s1x6", "s2x6", "s4x6"]
    );
    // The order the criteria were defined in is the priority: HP first reverses the list.
    assert_eq!(
        order(vec![
            crit("stat:hp", None, Gte, 1.0),
            crit("stat:attack", None, Gte, 1.0)
        ]),
        ["s4x6", "s2x6", "s3x6", "s1x6"]
    );
    // `>` prefers larger totals like `>=`.
    assert_eq!(
        order(attack_hp(Gt, 1.0, Gt, 1.0)),
        ["s3x6", "s1x6", "s2x6", "s4x6"]
    );
    // `<=` and `<` prefer smaller totals: Attack ascending, then HP descending for the tie.
    assert_eq!(
        order(attack_hp(Lte, 100.0, Gte, 1.0)),
        ["s4x6", "s2x6", "s3x6", "s1x6"]
    );
    assert_eq!(
        order(attack_hp(Lt, 100.0, Lt, 100.0)),
        ["s4x6", "s2x6", "s1x6", "s3x6"]
    );
    // `=` states no preference: among the combinations that satisfy it, the next criterion orders
    // them (s3 before s1 by HP) and, with nothing left, the canonical key (s1 before s3).
    assert_eq!(order(attack_hp(Eq, 50.0, Gte, 1.0)), ["s3x6", "s1x6"]);
    assert_eq!(
        order(vec![crit("stat:attack", None, Eq, 50.0)]),
        ["s1x6", "s3x6"]
    );
}

#[test]
fn match_any_decides_which_combinations_exist_and_never_weighs_a_criterion() {
    let sets = vec![
        six_bonus_set("s1", 50.0, 10.0),
        six_bonus_set("s2", 45.0, 50.0),
        six_bonus_set("s3", 50.0, 20.0),
        six_bonus_set("s4", 40.0, 90.0),
    ];
    use Comparator::*;
    // Only s2 (HP 50) and s4 (HP 90) satisfy "Attack >= 60 OR HP >= 50". They are listed by the
    // criteria in the order defined (Attack first, the criterion neither satisfies), not by how
    // many criteria each satisfies or by a sum.
    let any = six_only(MatchMode::Any, attack_hp(Gte, 60.0, Gte, 50.0));
    assert_eq!(listed(&sets, &any, 50).0, ["s2x6", "s4x6"]);
    // The same two under ALL: nobody satisfies both.
    let all = six_only(MatchMode::All, attack_hp(Gte, 60.0, Gte, 50.0));
    assert!(listed(&sets, &all, 50).0.is_empty());
}

#[test]
fn equal_best_vectors_are_a_real_tie_settled_only_by_the_canonical_structural_key() {
    // u, v, w: a 2-piece bonus of Attack +15 and a 4-piece bonus of Attack +15 (and R1 with the
    // same numbers plus an HP bonus nobody asks for). 2 + 2 + 2 of any three sets gives 15 x 3 = 45, 4 + 2 gives (15 + 15) + 15:
    // every structure reaches exactly Attack 45.
    let ladder = |set: &str| {
        let two = |stage: &str, extra: bool| {
            let mut actions = vec![("stat:attack", "ADD_PERCENT_POINTS", 15.0)];
            if extra {
                actions.push(("stat:hp", "ADD_PERCENT_POINTS", 7.0));
            }
            bonus(2, stage, vec![own(&format!("{set}2{stage}"), &actions)])
        };
        let four = |stage: &str| {
            bonus(
                4,
                stage,
                vec![own(
                    &format!("{set}4{stage}"),
                    &[("stat:attack", "ADD_PERCENT_POINTS", 15.0)],
                )],
            )
        };
        definition(
            set,
            "BASE",
            "stat:physical_attack",
            100.0,
            vec![two("BASE", false), four("BASE")],
            vec![variant(
                set,
                "R1",
                "stat:physical_attack",
                100.0,
                vec![two("R1", true), four("R1")],
            )],
        )
    };
    let sets = vec![ladder("u"), ladder("v"), ladder("w")];
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 1.0)],
        ),
        &[&[2, 2, 2], &[4, 2]],
    );
    let (names, combinations) = listed(&sets, &q, 50);
    // 2 + 2 + 2 and the six 4 + 2 combinations tie on Attack 45, so nothing but their canonical key
    // (set ids, then pieces) orders them: neither the piece count, nor the sets, nor the stages.
    assert_eq!(
        names,
        [
            "ux2+vx2+wx2",
            "ux2+vx4",
            "ux2+wx4",
            "ux4+vx2",
            "ux4+wx2",
            "vx2+wx4",
            "vx4+wx2"
        ]
    );
    for c in &combinations {
        let vectors: Vec<_> = c.profiles.iter().map(|p| p.key.totals[0]).collect();
        assert!(
            vectors.iter().all(|t| *t == Some(45_000_000)),
            "{vectors:?}"
        );
    }
    // Every combination can be reincarnated to the same extent (R1 pieces exist for all three
    // sets); the same list comes back however the pool reaches the solver and however it is paged.
    let refs: Vec<&EquipmentSetDefinition> = sets.iter().collect();
    let mut pool = catalogue_pool(&refs).unwrap();
    pool.reverse();
    let mut reversed = refs.clone();
    reversed.reverse();
    let st = stats();
    let solver = EquipmentSolver::new(&q, &pool, &reversed, &st).unwrap();
    for limit in [1, 2, 3, 50] {
        let again: Vec<_> = combinations_all(&solver, limit, 0)
            .iter()
            .map(|c| structure(&c.sets))
            .collect();
        assert_eq!(
            again,
            combinations
                .iter()
                .map(|c| structure(&c.sets))
                .collect::<Vec<_>>(),
            "page size {limit}"
        );
    }
}

#[test]
fn reincarnation_never_orders_structural_combinations_that_tie() {
    // e and g have one stage; f has BASE, R1 and R2 with the same Attack and can reach an all-R2
    // profile. All three reach exactly Attack 30 (the R2 bonus adds HP, which nobody asked for).
    let fixed = |set: &str| six_bonus_set(set, 30.0, 0.0);
    let f = {
        let six = |stage: &str, extra: bool| {
            let mut actions = vec![("stat:attack", "ADD_PERCENT_POINTS", 30.0)];
            if extra {
                actions.push(("stat:hp", "ADD_PERCENT_POINTS", 5.0));
            }
            bonus(6, stage, vec![own(&format!("f6{stage}"), &actions)])
        };
        definition(
            "f",
            "BASE",
            "stat:physical_attack",
            100.0,
            vec![six("BASE", false)],
            vec![
                variant(
                    "f",
                    "R1",
                    "stat:physical_attack",
                    100.0,
                    vec![six("R1", false)],
                ),
                variant(
                    "f",
                    "R2",
                    "stat:physical_attack",
                    100.0,
                    vec![six("R2", true)],
                ),
            ],
        )
    };
    let sets = vec![fixed("e"), f, fixed("g")];
    let q = six_only(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 1.0)],
    );
    let (names, combinations) = listed(&sets, &q, 50);
    // f sits between e and g by its key; its reincarnated profiles do not lift it above e (that
    // would be "more progression first") nor sink it below g.
    assert_eq!(names, ["ex6", "fx6", "gx6"]);
    let f_profiles = &combinations[1].profiles;
    assert_eq!(f_profiles.len(), 3);
    assert_eq!(
        f_profiles
            .iter()
            .map(|p| p.key.bonuses[0].stage.as_str())
            .collect::<Vec<_>>(),
        ["R2", "R1", "BASE"]
    );
}

#[test]
fn a_combination_with_a_superior_profile_lists_before_one_whose_profiles_are_all_below_it() {
    // Both sets have BASE and R1. pa: BASE (45 Attack, 35 HP), R1 (50, 35). pb: BASE (45, 35),
    // R1 (48, 40). Profiles of A: [45,35] and [50,35]; of B: [45,35] and [48,40].
    let staged = |set: &str, base: (f64, f64), r1: (f64, f64)| {
        let six = |stage: &str, v: (f64, f64)| {
            bonus(
                6,
                stage,
                vec![own(
                    &format!("{set}6{stage}"),
                    &[
                        ("stat:attack", "ADD_PERCENT_POINTS", v.0),
                        ("stat:hp", "ADD_PERCENT_POINTS", v.1),
                    ],
                )],
            )
        };
        definition(
            set,
            "BASE",
            "stat:physical_attack",
            100.0,
            vec![six("BASE", base)],
            vec![variant(
                set,
                "R1",
                "stat:physical_attack",
                100.0,
                vec![six("R1", r1)],
            )],
        )
    };
    let sets = vec![
        staged("pa", (45.0, 35.0), (50.0, 35.0)),
        staged("pb", (45.0, 35.0), (48.0, 40.0)),
    ];
    use Comparator::*;
    // Attack first: A's best is [50, 35] and B's [48, 40]: A first, although B holds the larger HP.
    let q = six_only(MatchMode::All, attack_hp(Gte, 1.0, Gte, 1.0));
    let (names, combinations) = listed(&sets, &q, 50);
    assert_eq!(names, ["pax6", "pbx6"]);
    let totals = |c: &GeneratedCombination| {
        c.profiles
            .iter()
            .map(|p| {
                (
                    p.key.totals[0].unwrap() / 1_000_000,
                    p.key.totals[1].unwrap() / 1_000_000,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(totals(&combinations[0]), [(50, 35), (45, 35)]);
    assert_eq!(totals(&combinations[1]), [(48, 40), (45, 35)]);
    // HP first: the same two profiles now make B first, the same priority the user defined.
    let q = six_only(
        MatchMode::All,
        vec![
            crit("stat:hp", None, Gte, 1.0),
            crit("stat:attack", None, Gte, 1.0),
        ],
    );
    assert_eq!(listed(&sets, &q, 50).0, ["pbx6", "pax6"]);
}

#[test]
fn profiles_with_the_same_query_vector_list_the_most_advanced_stages_first() {
    // Iron Will x2 + Izanami x2 + Yin-Yang x2, in miniature: x, y, z each give Attack +10 at 2
    // pieces at BASE, R1 and R2 (R1 and R2 differ only in a stat nobody asked for), so the 27
    // effective-stage combinations all reach Attack 30 and are different Stage Profiles.
    let ladder = |set: &str| {
        let two = |stage: &str, hp: f64| {
            let mut actions = vec![("stat:attack", "ADD_PERCENT_POINTS", 10.0)];
            if hp > 0.0 {
                actions.push(("stat:hp", "ADD_PERCENT_POINTS", hp));
            }
            bonus(2, stage, vec![own(&format!("{set}2{stage}"), &actions)])
        };
        definition(
            set,
            "BASE",
            "stat:physical_attack",
            100.0,
            vec![two("BASE", 0.0)],
            vec![
                variant(
                    set,
                    "R1",
                    "stat:physical_attack",
                    100.0,
                    vec![two("R1", 1.0)],
                ),
                variant(
                    set,
                    "R2",
                    "stat:physical_attack",
                    100.0,
                    vec![two("R2", 2.0)],
                ),
            ],
        )
    };
    let sets = vec![ladder("x"), ladder("y"), ladder("z")];
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 1.0)],
        ),
        &[&[2, 2, 2]],
    );
    let (names, combinations) = listed(&sets, &q, 50);
    assert_eq!(names, ["xx2+yx2+zx2"]);
    let profiles = &combinations[0].profiles;
    assert_eq!(profiles.len(), 27);
    assert!(profiles.iter().all(|p| p.key.totals == [Some(30_000_000)]));
    // The effective stage of each set's 2-piece bonus, in set order: [x, y, z].
    let stages = |p: &GeneratedProfile| -> Vec<String> {
        p.key.bonuses.iter().map(|b| b.stage.clone()).collect()
    };
    let index_of = |wanted: [&str; 3]| {
        profiles
            .iter()
            .position(|p| stages(p) == wanted)
            .unwrap_or_else(|| panic!("no profile {wanted:?}"))
    };
    // R2 / R2 / R2 is Profile 1 and BASE / BASE / BASE the last: the most advanced lists first, the
    // opposite of what the canonical order of first variants used to give.
    assert_eq!(index_of(["R2", "R2", "R2"]), 0);
    assert_eq!(index_of(["BASE", "BASE", "BASE"]), 26);
    assert!(index_of(["R2", "R2", "R2"]) < index_of(["BASE", "BASE", "R2"]));
    // Progression is compared stage by stage from the highest, never summed: one R2 lists before
    // two R1 (a sum would call them equal), and two R2 before one R2 and two R1.
    assert!(index_of(["R2", "BASE", "BASE"]) < index_of(["R1", "R1", "BASE"]));
    assert!(index_of(["R2", "R2", "BASE"]) < index_of(["R2", "R1", "R1"]));
    assert!(index_of(["R2", "BASE", "BASE"]) < index_of(["R1", "R1", "R1"]));
    // Mixed progression follows the histogram of effective stages, highest first: the number of
    // R2 bonuses, then of R1 ones.
    let histogram = |p: &GeneratedProfile| {
        let s = stages(p);
        let count = |label: &str| s.iter().filter(|x| *x == label).count();
        (count("R2"), count("R1"))
    };
    let counts: Vec<_> = profiles.iter().map(histogram).collect();
    assert!(counts.windows(2).all(|w| w[0] >= w[1]), "{counts:?}");
    // Profiles with the same histogram (same progression) fall to the canonical key, which is
    // deterministic: the same list whatever the pool order and the page size.
    let refs: Vec<&EquipmentSetDefinition> = sets.iter().collect();
    let mut pool = catalogue_pool(&refs).unwrap();
    pool.reverse();
    let mut reversed = refs.clone();
    reversed.reverse();
    let st = stats();
    let solver = EquipmentSolver::new(&q, &pool, &reversed, &st).unwrap();
    let again: Vec<_> = combinations_all(&solver, 1, 0)
        .into_iter()
        .flat_map(|c| c.profiles.into_iter().map(|p| p.key))
        .collect();
    assert_eq!(
        again,
        profiles.iter().map(|p| p.key.clone()).collect::<Vec<_>>()
    );
}

/// A set whose 2-piece bonus gets WORSE in Attack as it is reincarnated and trades it for HP:
/// BASE (Attack 10, HP 300), R1 (10, 200), R2 (20, 100).
fn trading_set() -> EquipmentSetDefinition {
    let two = |stage: &str, attack: f64, hp: f64| {
        bonus(
            2,
            stage,
            vec![own(
                &format!("q2{stage}"),
                &[
                    ("stat:attack", "ADD_PERCENT_POINTS", attack),
                    ("stat:hp", "ADD_PERCENT_POINTS", hp),
                ],
            )],
        )
    };
    definition(
        "q",
        "BASE",
        "stat:physical_attack",
        100.0,
        vec![two("BASE", 10.0, 300.0)],
        vec![
            variant(
                "q",
                "R1",
                "stat:physical_attack",
                100.0,
                vec![two("R1", 10.0, 200.0)],
            ),
            variant(
                "q",
                "R2",
                "stat:physical_attack",
                100.0,
                vec![two("R2", 20.0, 100.0)],
            ),
        ],
    )
}

#[test]
fn query_criteria_outrank_progression_in_the_profile_order() {
    let sets = vec![trading_set()];
    use Comparator::*;
    let stage_of = |combinations: &[GeneratedCombination]| {
        combinations[0]
            .profiles
            .iter()
            .map(|p| p.key.bonuses[0].stage.clone())
            .collect::<Vec<_>>()
    };
    // Attack first: R2 (20) is ahead of BASE and R1 (10), which tie on Attack and fall to HP
    // (300 before 200): here the most advanced profile wins because the criterion says so.
    let q = six_only(MatchMode::All, attack_hp(Gte, 1.0, Gte, 1.0));
    let (_, by_attack) = listed(&sets, &q, 50);
    assert_eq!(stage_of(&by_attack), ["R2", "BASE", "R1"]);
    // HP first: BASE (300) is ahead of R1 (200) and R2 (100); the highest progression lists LAST.
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![
                crit("stat:hp", None, Gte, 1.0),
                crit("stat:attack", None, Gte, 1.0),
            ],
        ),
        &[&[6]],
    );
    let (_, by_hp) = listed(&sets, &q, 50);
    assert_eq!(stage_of(&by_hp), ["BASE", "R1", "R2"]);
    // `<=` flips the direction: the smaller Attack lists first, so R2 is last and BASE/R1 tie on
    // Attack and on HP order (smaller HP first under `<=`).
    let q = with_compositions(
        query(MatchMode::All, attack_hp(Lte, 100.0, Lte, 1000.0)),
        &[&[6]],
    );
    let (_, ascending) = listed(&sets, &q, 50);
    assert_eq!(stage_of(&ascending), ["R1", "BASE", "R2"]);
}

#[test]
fn progression_levels_come_from_the_domain_ranks_and_unspecified_is_never_base() {
    let level = |label: &str| progression_level(&Stage(label.into()));
    // BASE < R1 < R2 < R10 by the number, not by the text.
    assert!(level("BASE") < level("R1") && level("R1") < level("R2") && level("R2") < level("R10"));
    assert_eq!(level("R1") - level("BASE"), 1);
    // A label outside the BASE/Rn family has no place in the progression: not BASE, not any Rn.
    assert_eq!(level("UNSPECIFIED"), 0);
    assert_ne!(level("UNSPECIFIED"), level("BASE"));
    assert!(level("UNSPECIFIED") < level("BASE"));
    assert_eq!(level("R0"), 0);
    assert_eq!(level("X2"), 0);
}

#[test]
fn a_variant_never_leaves_its_profile_to_gain_progression() {
    // Iron Will x2 + Izanami x2 + Yin-Yang x2 in miniature (see above): the profile whose
    // effective 2-piece stages are x BASE, y BASE, z R2.
    let ladder = |set: &str| {
        let two = |stage: &str, hp: f64| {
            let mut actions = vec![("stat:attack", "ADD_PERCENT_POINTS", 10.0)];
            if hp > 0.0 {
                actions.push(("stat:hp", "ADD_PERCENT_POINTS", hp));
            }
            bonus(2, stage, vec![own(&format!("{set}2{stage}"), &actions)])
        };
        definition(
            set,
            "BASE",
            "stat:physical_attack",
            100.0,
            vec![two("BASE", 0.0)],
            vec![
                variant(
                    set,
                    "R1",
                    "stat:physical_attack",
                    100.0,
                    vec![two("R1", 1.0)],
                ),
                variant(
                    set,
                    "R2",
                    "stat:physical_attack",
                    100.0,
                    vec![two("R2", 2.0)],
                ),
            ],
        )
    };
    let sets = [ladder("x"), ladder("y"), ladder("z")];
    let refs: Vec<&EquipmentSetDefinition> = sets.iter().collect();
    let pool = catalogue_pool(&refs).unwrap();
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 1.0)],
        ),
        &[&[2, 2, 2]],
    );
    let st = stats();
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let combinations = combinations_all(&solver, 50, 0);
    let profile = combinations[0]
        .profiles
        .iter()
        .find(|p| {
            p.key
                .bonuses
                .iter()
                .map(|b| b.stage.as_str())
                .eq(["BASE", "BASE", "R2"])
        })
        .unwrap();
    let listing = variants_all(&solver, &profile.key, 1000, 0);
    assert_eq!(listing.len() as u64, profile.variants.count);
    let ranks_of = |l: &ManualEquipmentLoadout| {
        let mut per_set: BTreeMap<String, Vec<u32>> = BTreeMap::new();
        for s in slots_of(l) {
            per_set
                .entry(s.set_id.0.clone())
                .or_default()
                .push(order_key(s).2);
        }
        per_set
    };
    // The first variant is the most advanced one the profile allows: Yin-Yang (z) at R2 + R2, and x
    // and y at BASE + R2 (their 2-piece bonus is the SECOND highest piece stage, so one BASE piece
    // keeps it at BASE). Four R2 pieces and two BASE pieces, in the order of the listing.
    assert_eq!(ranks_desc(&listing[0]), [2, 2, 2, 2, 0, 0]);
    let first = ranks_of(&listing[0]);
    assert!(first["equipment_set:z"].iter().all(|r| *r == 2));
    for set in ["equipment_set:x", "equipment_set:y"] {
        let mut ranks = first[set].clone();
        ranks.sort();
        assert_eq!(ranks, [0, 2]);
    }
    // No listed variant is more advanced than that, and each one still belongs to the profile.
    assert!(
        listing
            .iter()
            .all(|l| ranks_desc(l) <= ranks_desc(&listing[0]))
    );
    for l in &listing {
        assert_eq!(solver.profile_of(l).unwrap(), profile.key);
    }
    // Making x R2 + R2 would be "more advanced" but it is another Stage Profile (x's bonus becomes
    // R2): it is not among this profile's variants and lives in another profile's listing.
    let mut stolen = listing[0].clone();
    for slot in [
        &mut stolen.weapon,
        &mut stolen.armor,
        &mut stolen.headband,
        &mut stolen.cloak,
        &mut stolen.boots,
        &mut stolen.belt,
    ] {
        let s = slot.as_mut().unwrap();
        if s.set_id.0 == "equipment_set:x" {
            s.stage = Stage("R2".into());
        }
    }
    let other = solver.profile_of(&stolen).unwrap();
    assert_ne!(other, profile.key);
    assert!(
        !listing
            .iter()
            .any(|l| loadout_key(l) == loadout_key(&stolen))
    );
    assert!(
        variants_all(&solver, &other, 1000, 0)
            .iter()
            .any(|l| loadout_key(l) == loadout_key(&stolen))
    );
    // The listing is strictly increasing under the solver's own comparison and stable under paging.
    for pair in listing.windows(2) {
        assert_eq!(
            solver.compare_variants(&pair[0], &pair[1]).unwrap(),
            std::cmp::Ordering::Less
        );
    }
    for size in [700, 1000] {
        let mut stitched = vec![];
        while (stitched.len() as u64) < profile.variants.count {
            let w = solver
                .variants_window(&profile.key, stitched.len(), size)
                .unwrap();
            assert!(!w.solutions.is_empty());
            stitched.extend(w.solutions.into_iter().map(|s| loadout_key(&s.loadout)));
        }
        assert_eq!(
            stitched,
            listing.iter().map(loadout_key).collect::<Vec<_>>(),
            "page size {size}"
        );
    }
}

#[test]
fn a_cursor_of_another_combination_is_refused_and_a_capped_ranking_says_so() {
    let sets = [
        six_bonus_set("s1", 50.0, 10.0),
        six_bonus_set("s2", 45.0, 50.0),
        six_bonus_set("s3", 50.0, 20.0),
    ];
    let refs: Vec<&EquipmentSetDefinition> = sets.iter().collect();
    let pool = catalogue_pool(&refs).unwrap();
    let st = stats();
    let q = six_only(
        MatchMode::All,
        attack_hp(Comparator::Gte, 48.0, Comparator::Gte, 1.0),
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let first = solver.combinations_page(None, 1).unwrap();
    assert!(first.order_complete && first.has_more());
    assert_eq!(
        structure(&first.combinations[0].sets),
        [("s3".to_string(), 6)]
    );
    // The cursor is the canonical first loadout of the NEXT combination in the listing order.
    let second = solver
        .combinations_page(first.next_cursor.as_ref(), 5)
        .unwrap();
    assert_eq!(
        structure(&second.combinations[0].sets),
        [("s1".to_string(), 6)]
    );
    assert!(!second.has_more());
    // A loadout of s2, which does not satisfy this query, is not a cursor of it.
    let foreign = built([("s2", "BASE"); 6]);
    assert_eq!(
        solver
            .combinations_page(Some(&foreign), 5)
            .err()
            .map(|e| e.code()),
        Some("INVALID_CURSOR")
    );
    // A ranking walk that reaches its work cap says the order is not complete (and combinations may
    // be missing).
    let capped = EquipmentSolver::new(&q, &pool, &refs, &st)
        .unwrap()
        .with_rank_caps(10, 1_000_000);
    let page = capped.combinations_page(None, 5).unwrap();
    assert!(!page.order_complete);
}

/// Measurement, not a gate: combinations over the real catalogue (`--ignored --nocapture`).
#[test]
#[ignore = "measurement, not a gate"]
fn measure_real_combinations() {
    let definitions = real_definitions();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let stats = stats();
    let pool = catalogue_pool(&refs).unwrap();
    type Case = (&'static str, Vec<Criterion>, Vec<Vec<usize>>);
    let cases: Vec<Case> = vec![
        (
            "Attack% >= 40 and Damage rate% >= 30",
            vec![
                crit("stat:attack", None, Comparator::Gte, 40.0),
                crit("stat:damage_rate", None, Comparator::Gte, 30.0),
            ],
            vec![],
        ),
        (
            "same, only 2 + 2 + 2",
            vec![
                crit("stat:attack", None, Comparator::Gte, 40.0),
                crit("stat:damage_rate", None, Comparator::Gte, 30.0),
            ],
            vec![vec![2, 2, 2]],
        ),
        (
            "Attack% >= 50",
            vec![crit("stat:attack", None, Comparator::Gte, 50.0)],
            vec![],
        ),
        (
            "Attack% >= 40 and Physical attack >= 500000",
            vec![
                crit("stat:attack", None, Comparator::Gte, 40.0),
                crit("stat:physical_attack", None, Comparator::Gte, 500000.0),
            ],
            vec![],
        ),
    ];
    for (name, criteria, compositions) in cases {
        let q = with_compositions(
            query(MatchMode::All, criteria),
            &compositions.iter().map(Vec::as_slice).collect::<Vec<_>>(),
        );
        let started = std::time::Instant::now();
        let solver = EquipmentSolver::new(&q, &pool, &refs, &stats).unwrap();
        let first = solver.combinations_page(None, 20).unwrap();
        let first_time = started.elapsed();
        let (mut combinations, mut profiles, mut variants, mut steps, mut pages) =
            (0usize, 0usize, 0u64, 0u64, 0);
        let mut cursor = None;
        let mut shapes: BTreeSet<Vec<usize>> = BTreeSet::new();
        let walk = std::time::Instant::now();
        loop {
            let page = solver.combinations_page(cursor.as_ref(), 50).unwrap();
            steps += page.stats.states_processed;
            pages += 1;
            for c in &page.combinations {
                combinations += 1;
                profiles += c.profiles.len();
                variants += c.variant_count;
                shapes.insert(signature_of(&structure(&c.sets)));
            }
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        // One window of the biggest profile: the cost of a click on Next.
        if let Some(big) = first
            .combinations
            .iter()
            .flat_map(|c| &c.profiles)
            .max_by_key(|p| p.variants.count)
        {
            let started = std::time::Instant::now();
            let head = solver.variants_window(&big.key, 0, 6).unwrap();
            let head_time = started.elapsed();
            let started = std::time::Instant::now();
            let tail = solver
                .variants_window(&big.key, ((head.total as usize - 1) / 6) * 6, 6)
                .unwrap();
            println!(
                "  biggest profile ({} variants): first window {head_time:?} ({} shown, {} states), last {:?} ({} shown)",
                head.total,
                head.solutions.len(),
                head.stats.states_processed,
                started.elapsed(),
                tail.solutions.len()
            );
        }
        println!(
            "{name}: first page of 20 combinations {first_time:?} ({} shown) | all: {combinations} combinations, {profiles} stage profiles, {variants} variants (shapes {shapes:?}) in {:?}, {pages} pages, {steps} states",
            first.combinations.len(),
            walk.elapsed(),
        );
    }
}
