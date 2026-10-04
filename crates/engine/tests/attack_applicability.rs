//! Generic Attack applicability. `Attack` is a stat of its own that benefits both attack channels,
//! so it counts toward a Physical or Strategy Attack REQUIREMENT; Physical and Strategy Attack
//! count only toward their own, and neither counts toward an `Attack` requirement. The relation is
//! read-only (it never edits or consumes the ledger) and holds in the semantic filter, the Equipment
//! generator and the Accessory generator alike.
//!
//! The oracles here restate the rule by stat name on purpose: they are independent of the
//! production helper they check.
mod accessory_support;
use accessory_support::{
    PCT, action, crit as acrit, every_set, pair_at, pool_of, production_listing, query as aquery,
    refs_of, set, stats as astats,
};
use domain::*;
use engine::accessory_generator::{AccessoryGeneratorQuery, AccessorySolver};
use engine::accessory_generator_reference::{ReferenceEvaluations, ReferenceSolver};
use engine::equipment_build::{EquipmentBuildResult, evaluate_equipment_build_for};
use engine::equipment_generator::{EquipmentSolver, GeneratorQuery};
use engine::equipment_pool::catalogue_pool;
use engine::semantic_filter::{
    Aggregation, Comparator, ContributionKind, Criterion, EquipmentSemanticQuery, MatchMode,
    StageOutcome, semantic_filter_equipment,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const ATTACK: &str = "stat:attack";
const PHYSICAL: &str = "stat:physical_attack";
const STRATEGY: &str = "stat:strategy_attack";
const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";
const FLAT: &str = "ADD_FLAT|ADDITIVE";
const PCT_OP: &str = "ADD_PERCENT_POINTS";
const SLOT_NAMES: [&str; 6] = ["WEAPON", "ARMOR", "HEADBAND", "CLOAK", "BOOTS", "BELT"];

/// The rule under test, restated by name.
fn serves(contribution: &str, required: &str) -> bool {
    contribution == required || (contribution == ATTACK && [PHYSICAL, STRATEGY].contains(&required))
}
/// The behavior before the rule: exact stat only.
fn exact(contribution: &str, required: &str) -> bool {
    contribution == required
}

// -- The rule ---------------------------------------------------------------------------------------

#[test]
fn the_rule_is_one_way_and_leaves_every_other_stat_alone() {
    let applies = contribution_applies_to_requirement;
    assert!(applies(ATTACK, ATTACK));
    assert!(applies(ATTACK, PHYSICAL));
    assert!(applies(ATTACK, STRATEGY));
    assert!(applies(PHYSICAL, PHYSICAL));
    assert!(applies(STRATEGY, STRATEGY));
    // Neither channel feeds the other, and neither feeds the generic stat.
    assert!(!applies(PHYSICAL, STRATEGY));
    assert!(!applies(STRATEGY, PHYSICAL));
    assert!(!applies(PHYSICAL, ATTACK));
    assert!(!applies(STRATEGY, ATTACK));
    // Everything else is exact, Defense included (it is not handled by this rule).
    for (c, r) in [
        ("stat:hp", "stat:hp"),
        ("stat:physical_defense", "stat:physical_defense"),
        ("stat:control_resistance", "stat:control_resistance"),
    ] {
        assert!(applies(c, r), "{c}");
    }
    for (c, r) in [
        ("stat:hp", ATTACK),
        (ATTACK, "stat:hp"),
        ("stat:physical_defense", "stat:strategy_defense"),
        ("stat:defense", "stat:physical_defense"),
        (ATTACK, "stat:physical_defense"),
    ] {
        assert!(!applies(c, r), "{c} -> {r}");
    }
    assert_eq!(
        requirement_stats_served_by(ATTACK),
        [ATTACK, PHYSICAL, STRATEGY]
    );
    assert_eq!(requirement_stats_served_by(PHYSICAL), [PHYSICAL]);
    assert_eq!(requirement_stats_served_by("stat:hp"), ["stat:hp"]);
}

// -- Equipment sets: the semantic filter ------------------------------------------------------------

fn effect(id: &str, actions: &[(&str, &str, f64)]) -> Value {
    json!({
        "id": id, "trigger": "ALWAYS", "resolution_timing": "IMMEDIATE",
        "lifetime": {"type": "WHILE_SOURCE_ACTIVE"},
        "target": {"side": "SELF", "selection": "ALL"}, "conditions": [],
        "actions": actions.iter().map(|(stat, operation, value)| json!({
            "type": "MODIFY_STAT", "stat_id": stat, "operation": operation, "value": value,
            "stacking_rule": "ADDITIVE"
        })).collect::<Vec<_>>(),
        "calculation_support": "FULL"
    })
}
/// A bonus of one threshold with one effect.
fn bonus(threshold: usize, id: &str, actions: &[(&str, &str, f64)]) -> Value {
    json!({"required_pieces": threshold, "stage": "BASE", "effects": [effect(id, actions)]})
}
const FILLER: (&str, &str, f64) = ("stat:hp", "ADD_FLAT", 1.0);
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
fn equipment_set(
    set: &str,
    piece_stat: &str,
    piece_value: f64,
    bonuses: [Vec<(&str, &str, f64)>; 3],
) -> EquipmentSetDefinition {
    let set_bonuses: Vec<Value> = [2, 4, 6]
        .iter()
        .zip(&bonuses)
        .map(|(t, actions)| bonus(*t, &format!("{set}{t}"), actions))
        .collect();
    serde_json::from_value(json!({
        "schema_version": "0.4", "id": format!("equipment_set:{set}"), "name": set.to_uppercase(),
        "progression_stage_of_source": "BASE",
        "pieces": pieces(set, piece_stat, piece_value),
        "set_bonuses": set_bonuses, "variants": []
    }))
    .unwrap()
}
fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap()
}
fn crit(stat: &str, kind: Option<&str>, comparator: Comparator, value: f64) -> Criterion {
    Criterion {
        stat_id: stat.into(),
        kind: kind.map(str::to_owned),
        comparator,
        value,
    }
}

/// `mix`: generic Attack at 2 pieces, Physical Attack at 4. `phys`: only Physical Attack (a flat
/// bonus too). `strat`: only Strategy Attack.
fn filter_sets() -> Vec<EquipmentSetDefinition> {
    vec![
        equipment_set(
            "mix",
            "stat:hp",
            10.0,
            [
                vec![(ATTACK, PCT_OP, 20.0)],
                vec![(PHYSICAL, PCT_OP, 15.0)],
                vec![FILLER],
            ],
        ),
        equipment_set(
            "phys",
            "stat:hp",
            10.0,
            [
                vec![(PHYSICAL, PCT_OP, 15.0)],
                vec![(PHYSICAL, "ADD_FLAT", 500.0)],
                vec![FILLER],
            ],
        ),
        equipment_set(
            "strat",
            "stat:hp",
            10.0,
            [vec![(STRATEGY, PCT_OP, 10.0)], vec![FILLER], vec![FILLER]],
        ),
    ]
}
fn evaluate(
    set: &str,
    threshold: usize,
    aggregation: Aggregation,
    mode: MatchMode,
    criteria: Vec<Criterion>,
) -> StageOutcome {
    let definitions = filter_sets();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let query = EquipmentSemanticQuery {
        threshold,
        aggregation,
        stage: None,
        match_mode: mode,
        criteria,
    };
    let outcomes = semantic_filter_equipment(&query, &refs, &stats()).unwrap();
    let outcome = outcomes
        .into_iter()
        .find(|o| o.set_id.0 == format!("equipment_set:{set}"))
        .unwrap();
    assert_eq!(outcome.stages.len(), 1);
    outcome.stages.into_iter().next().unwrap()
}
fn calculated(stage: &StageOutcome, i: usize) -> Option<f64> {
    stage.criteria[i].calculated
}

#[test]
fn attack_satisfies_physical_and_strategy_requirements() {
    use Aggregation::BonusOnly;
    // The 2-piece bonus of `mix` is Attack +20% alone.
    for stat in [PHYSICAL, STRATEGY] {
        let stage = evaluate(
            "mix",
            2,
            BonusOnly,
            MatchMode::All,
            vec![crit(stat, Some(PERCENT), Comparator::Gte, 20.0)],
        );
        assert!(stage.matched, "{stat}");
        assert_eq!(calculated(&stage, 0), Some(20.0), "{stat}");
        // The contribution is listed as the part of the total.
        assert_eq!(stage.criteria[0].parts.len(), 1);
        let stage = evaluate(
            "mix",
            2,
            BonusOnly,
            MatchMode::All,
            vec![crit(stat, Some(PERCENT), Comparator::Gte, 21.0)],
        );
        assert!(!stage.matched, "{stat}");
    }
}

#[test]
fn generic_and_specific_attack_add_up_once() {
    use Aggregation::Cumulative;
    // Cumulative 4 pieces of `mix`: Attack +20 and Physical Attack +15.
    let stage = evaluate(
        "mix",
        4,
        Cumulative,
        MatchMode::All,
        vec![
            crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 35.0),
            crit(STRATEGY, None, Comparator::Gte, 20.0),
        ],
    );
    assert!(stage.matched);
    assert_eq!(calculated(&stage, 0), Some(35.0), "not 55, not 40");
    assert_eq!(
        calculated(&stage, 1),
        Some(20.0),
        "Physical never reaches Strategy"
    );
    let stage = evaluate(
        "mix",
        4,
        Cumulative,
        MatchMode::All,
        vec![crit(PHYSICAL, Some(PERCENT), Comparator::Gt, 35.0)],
    );
    assert!(!stage.matched);
}

#[test]
fn a_channel_never_counts_toward_the_other_channel() {
    use Aggregation::Cumulative;
    // `phys` only has Physical Attack, `strat` only Strategy Attack.
    let stage = evaluate(
        "phys",
        2,
        Cumulative,
        MatchMode::All,
        vec![crit(STRATEGY, None, Comparator::Gte, 0.0)],
    );
    assert_eq!(calculated(&stage, 0), None, "no contribution is not a zero");
    assert!(!stage.matched);
    let stage = evaluate(
        "strat",
        2,
        Cumulative,
        MatchMode::All,
        vec![crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 0.0)],
    );
    assert_eq!(calculated(&stage, 0), None);
    assert!(!stage.matched);
    // Each still satisfies its own.
    let stage = evaluate(
        "phys",
        2,
        Cumulative,
        MatchMode::All,
        vec![crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 15.0)],
    );
    assert!(stage.matched);
}

#[test]
fn an_attack_requirement_counts_only_generic_attack() {
    use Aggregation::Cumulative;
    let stage = evaluate(
        "mix",
        4,
        Cumulative,
        MatchMode::All,
        vec![
            crit(ATTACK, None, Comparator::Gte, 20.0),
            crit(ATTACK, None, Comparator::Gte, 35.0),
        ],
    );
    assert_eq!(
        calculated(&stage, 0),
        Some(20.0),
        "Physical Attack does not add to Attack"
    );
    assert!(stage.criteria[0].matched);
    assert!(!stage.criteria[1].matched);
    // Specific attack alone gives Attack nothing at all.
    for set in ["phys", "strat"] {
        let stage = evaluate(
            set,
            2,
            Cumulative,
            MatchMode::All,
            vec![crit(ATTACK, None, Comparator::Gte, 0.0)],
        );
        assert_eq!(calculated(&stage, 0), None, "{set}");
        assert!(!stage.matched, "{set}");
    }
}

#[test]
fn contribution_types_still_never_mix() {
    use Aggregation::Cumulative;
    // Attack is a percentage; a flat Physical Attack requirement is not fed by it.
    let stage = evaluate(
        "mix",
        4,
        Cumulative,
        MatchMode::All,
        vec![crit(PHYSICAL, Some(FLAT), Comparator::Gte, 0.0)],
    );
    assert_eq!(calculated(&stage, 0), None);
    let stage = evaluate(
        "phys",
        4,
        Cumulative,
        MatchMode::All,
        vec![
            crit(PHYSICAL, Some(FLAT), Comparator::Gte, 500.0),
            crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 15.0),
        ],
    );
    assert_eq!(calculated(&stage, 0), Some(500.0));
    assert_eq!(calculated(&stage, 1), Some(15.0));
    assert!(stage.matched);
}

#[test]
fn other_stats_and_repeated_requirements_keep_their_own_totals() {
    use Aggregation::Cumulative;
    // Several requirements over the same contributions: nothing is consumed or counted twice.
    let stage = evaluate(
        "mix",
        4,
        Cumulative,
        MatchMode::All,
        vec![
            crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 35.0),
            crit(PHYSICAL, Some(PERCENT), Comparator::Lte, 35.0),
            crit(STRATEGY, None, Comparator::Eq, 20.0),
            crit(ATTACK, None, Comparator::Eq, 20.0),
            crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 35.0),
        ],
    );
    let totals: Vec<_> = (0..5).map(|i| calculated(&stage, i)).collect();
    assert_eq!(
        totals,
        [Some(35.0), Some(35.0), Some(20.0), Some(20.0), Some(35.0)]
    );
    assert!(stage.matched);
    // HP is exact: nothing of Attack reaches it, and a cumulative 6 adds the filler.
    let stage = evaluate(
        "mix",
        6,
        Cumulative,
        MatchMode::All,
        vec![
            crit("stat:hp", None, Comparator::Gte, 1.0),
            crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 35.0),
        ],
    );
    assert_eq!(calculated(&stage, 0), Some(1.0));
    assert_eq!(calculated(&stage, 1), Some(35.0));
    // Any mode: one satisfied requirement is enough, the other stays unmatched.
    let stage = evaluate(
        "strat",
        2,
        Cumulative,
        MatchMode::Any,
        vec![
            crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 1.0),
            crit(STRATEGY, None, Comparator::Gte, 10.0),
        ],
    );
    assert!(stage.matched);
    assert!(!stage.criteria[0].matched && stage.criteria[1].matched);
}

// -- Equipment Generator ------------------------------------------------------------------------------

/// `gen`: Attack 20 at 2, 5 at 4. `phys`: Physical 15 at 2, 5 at 4. `strat`: Strategy 10 at 2 and 6.
/// One stage, one candidate per set and slot: 3^6 = 729 loadouts the oracle can evaluate whole.
fn generator_sets() -> Vec<EquipmentSetDefinition> {
    vec![
        equipment_set(
            "gen",
            "stat:hp",
            10.0,
            [
                vec![(ATTACK, PCT_OP, 20.0)],
                vec![(ATTACK, PCT_OP, 5.0)],
                vec![FILLER],
            ],
        ),
        equipment_set(
            "phys",
            "stat:hp",
            10.0,
            [
                vec![(PHYSICAL, PCT_OP, 15.0)],
                vec![(PHYSICAL, PCT_OP, 5.0)],
                vec![FILLER],
            ],
        ),
        equipment_set(
            "strat",
            "stat:hp",
            10.0,
            [
                vec![(STRATEGY, PCT_OP, 10.0)],
                vec![FILLER],
                vec![(STRATEGY, PCT_OP, 10.0)],
            ],
        ),
    ]
}
type Key = Vec<(String, String)>;
fn key_of(l: &ManualEquipmentLoadout) -> Key {
    l.slots()
        .into_iter()
        .map(|(_, s)| {
            let s = s.unwrap();
            (s.set_id.0.clone(), s.piece_id.0.clone())
        })
        .collect()
}
/// The canonical Static Summary total of one criterion, by the given applicability.
fn total_of(
    result: &EquipmentBuildResult,
    required: &str,
    kind: &str,
    applies: fn(&str, &str) -> bool,
) -> Option<f64> {
    let parts: Vec<f64> = result
        .summary
        .iter()
        .filter(|g| {
            let k = ContributionKind {
                operation: g.operation,
                stacking_rule: g.stacking_rule.clone(),
                cap_policy: g.cap_policy,
            };
            k.id() == kind && applies(&g.stat_id.0, required)
        })
        .map(|g| g.value)
        .collect();
    (!parts.is_empty()).then(|| parts.iter().sum())
}
/// Every loadout of the pool with its canonical evaluation.
fn every_loadout(
    pool: &[EquipmentSelection],
    refs: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
) -> Vec<(ManualEquipmentLoadout, EquipmentBuildResult)> {
    let mut slots: Vec<Vec<EquipmentSelection>> = vec![vec![]; 6];
    for s in pool {
        let d = refs.iter().find(|d| d.id == s.set_id).unwrap();
        let slot = d.pieces.iter().find(|p| p.id == s.piece_id).unwrap().slot;
        slots[EquipmentSlot::ALL.iter().position(|x| *x == slot).unwrap()].push(s.clone());
    }
    let radix: Vec<usize> = slots.iter().map(Vec::len).collect();
    let mut all = vec![];
    for n in 0..radix.iter().product::<usize>() {
        let mut rest = n;
        let mut index = [0; 6];
        for d in (0..6).rev() {
            index[d] = rest % radix[d];
            rest /= radix[d];
        }
        let pick = |d: usize| Some(slots[d][index[d]].clone());
        let loadout = ManualEquipmentLoadout {
            weapon: pick(0),
            armor: pick(1),
            headband: pick(2),
            cloak: pick(3),
            boots: pick(4),
            belt: pick(5),
        };
        let result = evaluate_equipment_build_for(&loadout, refs, stats, None).unwrap();
        all.push((loadout, result));
    }
    all
}
/// What the exhaustive canonical evaluation accepts under a given applicability.
fn expected_loadouts(
    all: &[(ManualEquipmentLoadout, EquipmentBuildResult)],
    q: &GeneratorQuery,
    applies: fn(&str, &str) -> bool,
) -> BTreeSet<Key> {
    all.iter()
        .filter(|(_, result)| {
            let mut checks = q.criteria.iter().map(|c| {
                total_of(result, &c.stat_id.0, c.kind.as_deref().unwrap(), applies)
                    .is_some_and(|v| c.comparator.holds(v, c.value))
            });
            match q.match_mode {
                MatchMode::All => checks.all(|x| x),
                MatchMode::Any => checks.any(|x| x),
            }
        })
        .map(|(l, _)| key_of(l))
        .collect()
}
/// Every concrete variant the production solver lists, with the totals it reports for each.
fn production(
    q: &GeneratorQuery,
    pool: &[EquipmentSelection],
    refs: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
) -> Vec<(Key, Vec<Option<f64>>)> {
    let solver = EquipmentSolver::new(q, pool, refs, stats).unwrap();
    let mut found = vec![];
    let mut cursor = None;
    loop {
        let page = solver.combinations_page(cursor.as_ref(), 50).unwrap();
        assert!(page.order_complete);
        for combination in &page.combinations {
            assert!(combination.complete);
            for profile in &combination.profiles {
                let window = solver.variants_window(&profile.key, 0, 100_000).unwrap();
                assert!(window.complete);
                for s in window.solutions {
                    found.push((
                        key_of(&s.loadout),
                        s.outcomes.iter().map(|o| o.calculated).collect(),
                    ));
                }
            }
        }
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return found,
        }
    }
}
/// The exhaustive M8 solver, an independent search over the same query.
fn reference(
    q: &GeneratorQuery,
    pool: &[EquipmentSelection],
    refs: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
) -> BTreeSet<Key> {
    let solver = EquipmentSolver::new(q, pool, refs, stats).unwrap();
    let reference = solver.reference().unwrap();
    let mut found = BTreeSet::new();
    let mut cursor = None;
    loop {
        let page = reference.page(cursor.as_ref(), 500, 1_000_000).unwrap();
        found.extend(page.solutions.iter().map(|s| key_of(&s.loadout)));
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return found,
        }
    }
}
fn gquery(match_mode: MatchMode, criteria: Vec<Criterion>) -> GeneratorQuery {
    GeneratorQuery {
        match_mode,
        criteria,
        compositions: vec![],
    }
}

#[test]
fn the_equipment_generator_accepts_what_generic_attack_makes_possible() {
    let definitions = generator_sets();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let stats = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let all = every_loadout(&pool, &refs, &stats);
    assert_eq!(all.len(), 729);
    let p = |stat, comparator, value| crit(stat, Some(PERCENT), comparator, value);
    let queries = [
        // Physical needs 35: Physical alone reaches 20 at most, generic Attack does the rest.
        gquery(MatchMode::All, vec![p(PHYSICAL, Comparator::Gte, 35.0)]),
        gquery(MatchMode::All, vec![p(STRATEGY, Comparator::Gte, 20.0)]),
        gquery(
            MatchMode::All,
            vec![
                p(PHYSICAL, Comparator::Gte, 35.0),
                p(STRATEGY, Comparator::Gte, 30.0),
            ],
        ),
        // Attack counts only generic Attack.
        gquery(MatchMode::All, vec![p(ATTACK, Comparator::Gte, 25.0)]),
        gquery(
            MatchMode::All,
            vec![
                p(ATTACK, Comparator::Gte, 20.0),
                p(PHYSICAL, Comparator::Gte, 40.0),
            ],
        ),
        // Bounds and equality see the summed total, never an inflated one.
        gquery(MatchMode::All, vec![p(PHYSICAL, Comparator::Eq, 35.0)]),
        gquery(
            MatchMode::All,
            vec![
                p(PHYSICAL, Comparator::Gt, 20.0),
                p(PHYSICAL, Comparator::Lt, 40.0),
            ],
        ),
        gquery(
            MatchMode::Any,
            vec![
                p(PHYSICAL, Comparator::Gte, 40.0),
                p(STRATEGY, Comparator::Gte, 40.0),
            ],
        ),
        // Another stat: exact, as before.
        gquery(
            MatchMode::All,
            vec![
                crit("stat:hp", Some(FLAT), Comparator::Gte, 1.0),
                p(PHYSICAL, Comparator::Gte, 20.0),
            ],
        ),
    ];
    for q in queries {
        let want = expected_loadouts(&all, &q, serves);
        assert!(!want.is_empty(), "{q:?}");
        let got = production(&q, &pool, &refs, &stats);
        let keys: BTreeSet<Key> = got.iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(keys.len(), got.len(), "no loadout twice: {q:?}");
        assert_eq!(keys, want, "production: {q:?}");
        assert_eq!(
            reference(&q, &pool, &refs, &stats),
            want,
            "reference: {q:?}"
        );
        // The reported totals are the summed ones, criterion by criterion.
        let by_key: std::collections::HashMap<Key, &EquipmentBuildResult> =
            all.iter().map(|(l, r)| (key_of(l), r)).collect();
        for (key, reported) in &got {
            for (c, value) in q.criteria.iter().zip(reported) {
                let canonical = total_of(
                    by_key[key],
                    &c.stat_id.0,
                    c.kind.as_deref().unwrap(),
                    serves,
                );
                assert_eq!(*value, canonical, "{c:?}");
            }
        }
    }
}

#[test]
fn before_the_rule_these_requests_found_nothing() {
    let definitions = generator_sets();
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let stats = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let all = every_loadout(&pool, &refs, &stats);
    let q = gquery(
        MatchMode::All,
        vec![crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 35.0)],
    );
    assert!(expected_loadouts(&all, &q, exact).is_empty());
    assert!(!expected_loadouts(&all, &q, serves).is_empty());
    // The same loadouts the exact rule did accept are still accepted: nothing is taken away.
    let q = gquery(
        MatchMode::All,
        vec![crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 15.0)],
    );
    let before = expected_loadouts(&all, &q, exact);
    let after = expected_loadouts(&all, &q, serves);
    assert!(before.is_subset(&after) && before.len() < after.len());
    assert_eq!(
        production(&q, &pool, &refs, &stats).len(),
        after.len(),
        "the production count is the new one"
    );
}

#[test]
fn an_unnamed_type_keeps_resolving_to_the_stats_own_single_type() {
    // Physical Attack is only a flat piece stat here while Attack is a percentage: an unnamed
    // Physical requirement is still the flat one (as before), the percentage is asked by name.
    let attack_set = equipment_set(
        "gen",
        "stat:hp",
        10.0,
        [vec![(ATTACK, PCT_OP, 20.0)], vec![FILLER], vec![FILLER]],
    );
    let flat_set = equipment_set(
        "flat",
        PHYSICAL,
        100.0,
        [vec![FILLER], vec![FILLER], vec![FILLER]],
    );
    let definitions = [attack_set, flat_set];
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    let stats = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let kind_of = |criterion: Criterion| {
        let q = gquery(MatchMode::All, vec![criterion]);
        let solver = EquipmentSolver::new(&q, &pool, &refs, &stats).unwrap();
        let page = solver.combinations_page(None, 5).unwrap();
        let profile = &page.combinations[0].profiles[0];
        profile.representative.outcomes[0]
            .kind
            .as_ref()
            .unwrap()
            .id()
    };
    assert_eq!(kind_of(crit(PHYSICAL, None, Comparator::Gte, 100.0)), FLAT);
    assert_eq!(
        kind_of(crit(PHYSICAL, Some(PERCENT), Comparator::Gte, 20.0)),
        PERCENT
    );
    assert_eq!(
        kind_of(crit(PHYSICAL, Some(FLAT), Comparator::Gte, 100.0)),
        FLAT
    );
}

// -- Accessory Generator ------------------------------------------------------------------------------

/// Three sets whose four pairs all give the same bonus: `g` Attack +20, `p` Physical Attack +15,
/// `s` Strategy Attack +10. A structure is the set of each family (Force/Chakra/Agility/Power).
fn accessory_sets() -> Vec<AccessorySetDefinition> {
    [
        ("g", ATTACK, 20.0),
        ("p", PHYSICAL, 15.0),
        ("s", STRATEGY, 10.0),
    ]
    .iter()
    .enumerate()
    .map(|(salt, (id, stat, value))| {
        let mut spec = set(id, &["BASE"], salt as u64 + 1);
        for family in 0..4 {
            spec.pairs
                .push(pair_at(family, 0, vec![action(stat, PCT, *value)]));
        }
        spec.build()
    })
    .collect()
}
fn short(id: &ContentId) -> String {
    id.0.trim_start_matches("accessory_set:").to_string()
}
fn listed(definitions: &[AccessorySetDefinition], q: &AccessoryGeneratorQuery) -> Vec<String> {
    let stats = astats();
    let refs = refs_of(definitions);
    let pool = pool_of(definitions);
    let solver = AccessorySolver::new(q, &pool, &refs, &stats).unwrap();
    let (listing, _, complete) = production_listing(&solver, 50).unwrap();
    assert!(complete);
    // The exhaustive reference lists the same structures in the same order.
    let evaluations = ReferenceEvaluations::new(&pool, &refs, &stats).unwrap();
    let reference = ReferenceSolver::over(q, &evaluations, &refs, &stats).unwrap();
    let expected = reference.combinations();
    assert_eq!(listing.len(), expected.len());
    for (got, want) in listing.iter().zip(&expected) {
        assert_eq!(got.sets, want.sets);
        assert_eq!(got.variant_count, want.variant_count);
    }
    let mut got: Vec<String> = listing
        .iter()
        .map(|c| {
            c.sets
                .iter()
                .map(|s| short(&s.set_id))
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect();
    got.sort();
    got
}
/// The structures the hand rule accepts: totals by stat summed over the four pairs.
fn expected_structures(
    mode: MatchMode,
    criteria: &[(&str, Comparator, f64)],
    applies: fn(&str, &str) -> bool,
) -> Vec<String> {
    let contributes = |set: char| match set {
        'g' => (ATTACK, 20.0),
        'p' => (PHYSICAL, 15.0),
        _ => (STRATEGY, 10.0),
    };
    let mut result = vec![];
    for n in 0..81usize {
        let sets: Vec<char> = (0..4)
            .map(|d| ['g', 'p', 's'][(n / 3usize.pow(d)) % 3])
            .collect();
        let mut checks = criteria.iter().map(|(stat, comparator, value)| {
            let parts: Vec<f64> = sets
                .iter()
                .map(|s| contributes(*s))
                .filter(|(c, _)| applies(c, stat))
                .map(|(_, v)| v)
                .collect();
            !parts.is_empty() && comparator.holds(parts.iter().sum(), *value)
        });
        let ok = match mode {
            MatchMode::All => checks.all(|x| x),
            MatchMode::Any => checks.any(|x| x),
        };
        if ok {
            result.push(
                sets.iter()
                    .map(char::to_string)
                    .collect::<Vec<_>>()
                    .join("/"),
            );
        }
    }
    result.sort();
    result
}

/// A query as (stat, comparator, value) requirements under one match mode.
type Case<'a> = (MatchMode, Vec<(&'a str, Comparator, f64)>);

#[test]
fn the_accessory_generator_accepts_what_generic_attack_makes_possible() {
    use Comparator::*;
    let definitions = accessory_sets();
    let cases: Vec<Case> = vec![
        (MatchMode::All, vec![(PHYSICAL, Gte, 35.0)]),
        (MatchMode::All, vec![(STRATEGY, Gte, 30.0)]),
        (MatchMode::All, vec![(ATTACK, Gte, 40.0)]),
        (
            MatchMode::All,
            vec![(PHYSICAL, Gte, 35.0), (STRATEGY, Gte, 30.0)],
        ),
        (
            MatchMode::All,
            vec![(ATTACK, Gte, 20.0), (PHYSICAL, Gte, 50.0)],
        ),
        (MatchMode::All, vec![(PHYSICAL, Eq, 35.0)]),
        (
            MatchMode::Any,
            vec![(PHYSICAL, Gte, 60.0), (STRATEGY, Gte, 40.0)],
        ),
        (
            MatchMode::All,
            vec![(PHYSICAL, Gt, 20.0), (PHYSICAL, Lt, 50.0)],
        ),
    ];
    for (mode, criteria) in cases {
        let q = aquery(
            mode,
            criteria
                .iter()
                .map(|(stat, comparator, value)| acrit(stat, None, *comparator, *value))
                .collect(),
        );
        let want = expected_structures(mode, &criteria, serves);
        assert!(!want.is_empty(), "{criteria:?}");
        assert_eq!(listed(&definitions, &q), want, "{criteria:?}");
        // Every set must still be relevant to the request when asked: g feeds Physical now.
        let every = listed(&definitions, &every_set(q));
        assert!(every.iter().all(|s| want.contains(s)), "{criteria:?}");
    }
}

#[test]
fn before_the_rule_the_accessory_requests_found_fewer_structures() {
    use Comparator::*;
    let definitions = accessory_sets();
    let criteria = [(PHYSICAL, Gte, 35.0)];
    let before = expected_structures(MatchMode::All, &criteria, exact);
    let after = expected_structures(MatchMode::All, &criteria, serves);
    // 15 per `p` pair: three of them (45) were needed; now `g` pairs help too.
    assert!(before.len() < after.len());
    assert!(before.iter().all(|s| after.contains(s)));
    let q = aquery(
        MatchMode::All,
        vec![acrit(PHYSICAL, Some(PERCENT), Gte, 35.0)],
    );
    assert_eq!(listed(&definitions, &q).len(), after.len());
    // `g` never helps a Strategy requirement through Physical Attack and vice versa.
    let q = aquery(MatchMode::All, vec![acrit(STRATEGY, None, Gte, 40.0)]);
    let want = expected_structures(MatchMode::All, &[(STRATEGY, Gte, 40.0)], serves);
    assert_eq!(listed(&definitions, &q), want);
    // Every accepted structure reaches 40 through `g` and `s` pairs alone: `p` adds nothing.
    assert!(
        want.iter()
            .all(|s| { s.matches('g').count() * 20 + s.matches('s').count() * 10 >= 40 })
    );
}
