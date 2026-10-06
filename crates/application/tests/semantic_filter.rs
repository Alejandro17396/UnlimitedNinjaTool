//! M5D semantic filters. Rules are checked on synthetic set definitions (one rule at a time) and
//! on the reference pack. Every query evaluates existing sets one by one; none of these cases can
//! ever produce a mixed-set or piece combination.
use application::{
    accessory_build as acc,
    catalogue::*,
    desktop::reference_catalogue,
    equipment_build as eq,
    semantic_filter::{
        AccessorySemanticQuery, AccessorySemanticResultDto, EquipmentSemanticQuery,
        SemanticResultDto, accessory_semantic_options, equipment_semantic_options,
        query_accessory_sets, query_accessory_sets_in, query_equipment_sets,
        query_equipment_sets_in,
    },
};
use domain::*;
use engine::semantic_filter::*;
use serde_json::{Value, json};

fn repository() -> InMemoryCatalogue {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    r
}
fn stats() -> StatCatalogue {
    reference_catalogue().unwrap().snapshot().stats.clone()
}

// ---------- synthetic definitions ----------
fn modify(stat: &str, operation: &str, value: f64) -> Value {
    json!({"type": "MODIFY_STAT", "stat_id": format!("stat:{stat}"), "operation": operation,
        "value": value, "stacking_rule": "ADDITIVE"})
}
fn percent(stat: &str, value: f64) -> Value {
    modify(stat, "ADD_PERCENT_POINTS", value)
}
fn flat(stat: &str, value: f64) -> Value {
    modify(stat, "ADD_FLAT", value)
}
fn effect(id: &str, actions: Vec<Value>) -> Value {
    json!({"id": id, "trigger": "ALWAYS", "resolution_timing": "IMMEDIATE",
        "lifetime": {"type": "WHILE_SOURCE_ACTIVE"},
        "target": {"side": "SELF", "selection": "ALL"}, "conditions": [],
        "actions": actions, "calculation_support": "FULL"})
}
fn with(mut effect: Value, key: &str, value: Value) -> Value {
    effect[key] = value;
    effect
}
fn bonus(threshold: usize, stage: &str, effects: Vec<Value>) -> Value {
    json!({"required_pieces": threshold, "stage": stage, "effects": effects})
}
/// `stages`: (stage, [(threshold, effects)]). The first stage is the source stage.
fn equipment_set(name: &str, stages: Vec<EquipmentStageSpec<'_>>) -> EquipmentSetDefinition {
    let bonuses = |stage: &str, list: &Vec<(usize, Vec<Value>)>| -> Vec<Value> {
        list.iter()
            .map(|(t, e)| bonus(*t, stage, e.clone()))
            .collect()
    };
    let variants: Vec<Value> = stages[1..]
        .iter()
        .map(|(s, list)| json!({"stage": s, "piece_stats": [], "set_bonuses": bonuses(s, list)}))
        .collect();
    serde_json::from_value(json!({
        "schema_version": "0.4", "id": format!("equipment_set:{name}"), "name": name,
        "progression_stage_of_source": stages[0].0, "pieces": [],
        "set_bonuses": bonuses(stages[0].0, &stages[0].1), "variants": variants}))
    .unwrap()
}
fn pair_bonus(family: &str, stage: &str, effects: Vec<Value>) -> Value {
    let slots = match family {
        "FORCE" => ["HEADBAND", "NECKLACE"],
        "CHAKRA" => ["PENDANT", "AMULET"],
        "AGILITY" => ["BANGLE", "BRACELET"],
        _ => ["GLOVES", "RING"],
    };
    json!({"category": family, "required_slots": slots, "stage": stage, "effects": effects})
}
/// `stages`: (stage, pairs [(family, effects)], full-set effects).
fn accessory_set(name: &str, stages: Vec<AccessoryStageSpec<'_>>) -> AccessorySetDefinition {
    let pairs = |stage: &str, list: &Vec<(&str, Vec<Value>)>| -> Vec<Value> {
        list.iter()
            .map(|(f, e)| pair_bonus(f, stage, e.clone()))
            .collect()
    };
    let full = |stage: &str, e: &Option<Vec<Value>>| -> Value {
        e.as_ref()
            .map(|e| bonus(8, stage, e.clone()))
            .unwrap_or(Value::Null)
    };
    let variants: Vec<Value> = stages[1..]
        .iter()
        .map(|(s, p, f)| {
            json!({"stage": s, "piece_stats": [], "pair_bonuses": pairs(s, p), "full_set_bonus": full(s, f)})
        })
        .collect();
    serde_json::from_value(json!({
        "schema_version": "0.4", "id": format!("accessory_set:{name}"), "name": name,
        "progression_stage_of_source": stages[0].0, "pieces": [],
        "pair_bonuses": pairs(stages[0].0, &stages[0].1),
        "full_set_bonus": full(stages[0].0, &stages[0].2), "variants": variants}))
    .unwrap()
}
type EquipmentStageSpec<'a> = (&'a str, Vec<(usize, Vec<Value>)>);
type AccessoryStageSpec<'a> = (&'a str, Vec<(&'a str, Vec<Value>)>, Option<Vec<Value>>);
fn criterion(stat: &str, comparator: Comparator, value: f64) -> Criterion {
    Criterion {
        stat_id: format!("stat:{stat}").as_str().into(),
        kind: None,
        comparator,
        value,
    }
}
fn equipment_query(
    threshold: usize,
    aggregation: Aggregation,
    stage: Option<&str>,
    mode: MatchMode,
    criteria: Vec<Criterion>,
) -> EquipmentSemanticQuery {
    EquipmentSemanticQuery {
        threshold,
        aggregation,
        stage: stage.map(|s| Stage(s.into())),
        match_mode: mode,
        criteria,
    }
}
fn run_equipment(
    query: &EquipmentSemanticQuery,
    sets: &[&EquipmentSetDefinition],
) -> Vec<SetOutcome> {
    semantic_filter_equipment(query, sets, &stats()).unwrap()
}
fn matched(outcomes: &[SetOutcome], name: &str) -> Vec<String> {
    outcomes
        .iter()
        .find(|o| o.set_id.0 == name)
        .map(|o| o.matched_stages().map(|s| s.stage.0.clone()).collect())
        .unwrap_or_default()
}
fn calculated(outcomes: &[SetOutcome], set: &str, stage: &str, index: usize) -> Option<f64> {
    outcomes
        .iter()
        .find(|o| o.set_id.0 == set)
        .unwrap()
        .stages
        .iter()
        .find(|s| s.stage.0 == stage)
        .unwrap()
        .criteria[index]
        .calculated
}
use Aggregation::{BonusOnly, Cumulative};
use Comparator::*;
use MatchMode::{All, Any};

/// The spec's example: 2p +15, 4p +20, 6p +25 (BASE); R2 is stronger; there is no R1.
fn alpha() -> EquipmentSetDefinition {
    equipment_set(
        "alpha",
        vec![
            (
                "BASE",
                vec![
                    (
                        2,
                        vec![effect(
                            "a2",
                            vec![percent("attack", 15.0), flat("speed", 100.0)],
                        )],
                    ),
                    (4, vec![effect("a4", vec![percent("attack", 20.0)])]),
                    (
                        6,
                        vec![
                            effect("a6", vec![percent("attack", 25.0)]),
                            // A triggered effect never counts as a static contribution.
                            with(
                                effect("a6-skill", vec![percent("attack", 999.0)]),
                                "trigger",
                                json!("ON_SKILL"),
                            ),
                        ],
                    ),
                ],
            ),
            (
                "R2",
                vec![
                    (2, vec![effect("b2", vec![percent("attack", 17.0)])]),
                    (4, vec![effect("b4", vec![percent("attack", 25.0)])]),
                    (6, vec![effect("b6", vec![percent("attack", 30.0)])]),
                ],
            ),
        ],
    )
}

// ---------- Equipment: scopes and aggregation ----------
#[test]
fn bonus_only_reads_just_the_selected_threshold_and_cumulative_adds_lower_ones() {
    let a = alpha();
    let attack = |v| vec![criterion("attack", Gte, v)];
    // 4-piece BONUS ONLY: 20, so >= 30 fails even though 15 + 20 = 35.
    let r = run_equipment(
        &equipment_query(4, BonusOnly, Some("BASE"), All, attack(30.0)),
        &[&a],
    );
    assert!(matched(&r, "equipment_set:alpha").is_empty());
    assert_eq!(calculated(&r, "equipment_set:alpha", "BASE", 0), Some(20.0));
    // 4-piece CUMULATIVE: 15 + 20.
    let r = run_equipment(
        &equipment_query(4, Cumulative, Some("BASE"), All, attack(30.0)),
        &[&a],
    );
    assert_eq!(matched(&r, "equipment_set:alpha"), ["BASE"]);
    assert_eq!(calculated(&r, "equipment_set:alpha", "BASE", 0), Some(35.0));
    // 6-piece CUMULATIVE >= 50: 15 + 20 + 25 (the ON_SKILL +999 is not static).
    let r = run_equipment(
        &equipment_query(6, Cumulative, Some("BASE"), All, attack(50.0)),
        &[&a],
    );
    assert_eq!(matched(&r, "equipment_set:alpha"), ["BASE"]);
    let stage = &r[0].stages[0];
    assert_eq!(stage.criteria[0].calculated, Some(60.0));
    assert!(stage.ignored_effects >= 1);
    let parts: Vec<_> = stage.criteria[0]
        .parts
        .iter()
        .map(|p| (p.source.threshold, p.value))
        .collect();
    assert_eq!(parts, [(Some(2), 15.0), (Some(4), 20.0), (Some(6), 25.0)]);
    // 6-piece BONUS ONLY reads the 25 of that bonus alone.
    let r = run_equipment(
        &equipment_query(6, BonusOnly, Some("BASE"), All, attack(25.0)),
        &[&a],
    );
    assert_eq!(calculated(&r, "equipment_set:alpha", "BASE", 0), Some(25.0));
    assert_eq!(matched(&r, "equipment_set:alpha"), ["BASE"]);
    let r = run_equipment(
        &equipment_query(6, BonusOnly, Some("BASE"), All, attack(26.0)),
        &[&a],
    );
    assert!(matched(&r, "equipment_set:alpha").is_empty());
}
#[test]
fn two_piece_bonus_only_and_cumulative_are_equivalent() {
    let a = alpha();
    let query = |aggregation| {
        run_equipment(
            &equipment_query(
                2,
                aggregation,
                None,
                All,
                vec![criterion("attack", Gte, 15.0)],
            ),
            &[&a],
        )
    };
    let (only, cumulative) = (query(BonusOnly), query(Cumulative));
    assert_eq!(matched(&only, "equipment_set:alpha"), ["BASE", "R2"]);
    for stage in ["BASE", "R2"] {
        assert_eq!(
            calculated(&only, "equipment_set:alpha", stage, 0),
            calculated(&cumulative, "equipment_set:alpha", stage, 0)
        );
    }
    let parts = |r: &[SetOutcome]| r[0].stages[0].criteria[0].parts.len();
    assert_eq!((parts(&only), parts(&cumulative)), (1, 1));
}
#[test]
fn comparators_apply_to_the_calculated_total() {
    let a = alpha();
    let hit = |comparator, value| {
        !matched(
            &run_equipment(
                &equipment_query(
                    4,
                    Cumulative,
                    Some("BASE"),
                    All,
                    vec![criterion("attack", comparator, value)],
                ),
                &[&a],
            ),
            "equipment_set:alpha",
        )
        .is_empty()
    };
    assert!(hit(Gte, 35.0) && !hit(Gte, 35.5));
    assert!(hit(Lte, 35.0) && !hit(Lte, 34.5));
    assert!(hit(Eq, 35.0) && !hit(Eq, 34.0));
    assert!(hit(Gt, 34.9) && !hit(Gt, 35.0));
    assert!(hit(Lt, 35.1) && !hit(Lt, 35.0));
}
#[test]
fn a_stat_with_no_static_contribution_in_scope_never_matches() {
    let a = alpha();
    // Alpha has no HP bonus: "HP <= 1000" and "HP = 0" must not match on an empty sum.
    for comparator in [Gte, Lte, Eq, Gt, Lt] {
        let r = run_equipment(
            &equipment_query(
                4,
                Cumulative,
                None,
                All,
                vec![criterion("hp", comparator, 0.0)],
            ),
            &[&a],
        );
        assert!(!r[0].matches(), "{comparator:?}");
        assert_eq!(r[0].stages[0].criteria[0].calculated, None);
    }
}

// ---------- Equipment: stages ----------
#[test]
fn stages_are_exact_registered_and_never_interpolated() {
    let a = alpha();
    let attack = vec![criterion("attack", Gte, 30.0)];
    let run = |stage: Option<&str>| {
        run_equipment(
            &equipment_query(4, Cumulative, stage, All, attack.clone()),
            &[&a],
        )
    };
    assert_eq!(matched(&run(Some("BASE")), "equipment_set:alpha"), ["BASE"]);
    assert_eq!(matched(&run(Some("R2")), "equipment_set:alpha"), ["R2"]);
    // R1 is not registered for this set: nothing is evaluated and nothing matches.
    let r1 = run(Some("R1"));
    assert!(r1[0].stages.is_empty() && !r1[0].matches());
    // Any registered stage: each is evaluated on its own and the matching ones are reported.
    let any = run(None);
    assert_eq!(any[0].stages.len(), 2);
    assert_eq!(matched(&any, "equipment_set:alpha"), ["BASE", "R2"]);
    assert_eq!(calculated(&any, "equipment_set:alpha", "R2", 0), Some(42.0));
    // A high threshold only some stages reach reports just those.
    let high = run_equipment(
        &equipment_query(
            6,
            Cumulative,
            None,
            All,
            vec![criterion("attack", Gte, 65.0)],
        ),
        &[&a],
    );
    assert_eq!(matched(&high, "equipment_set:alpha"), ["R2"]);
}
#[test]
fn a_stage_missing_a_needed_bonus_is_not_evaluable_and_is_never_completed() {
    let holed = equipment_set(
        "holed",
        vec![(
            "BASE",
            vec![
                (2, vec![effect("h2", vec![percent("attack", 10.0)])]),
                (6, vec![effect("h6", vec![percent("attack", 10.0)])]),
            ],
        )],
    );
    let r = run_equipment(
        &equipment_query(
            6,
            Cumulative,
            None,
            Any,
            vec![criterion("attack", Gte, 1.0)],
        ),
        &[&holed],
    );
    let stage = &r[0].stages[0];
    assert!(!stage.evaluable && !stage.matched);
    assert_eq!(stage.missing, ["4-piece bonus"]);
    // The 6-piece bonus alone is still queryable.
    let r = run_equipment(
        &equipment_query(
            6,
            BonusOnly,
            None,
            All,
            vec![criterion("attack", Gte, 10.0)],
        ),
        &[&holed],
    );
    assert!(r[0].matches());
}

// ---------- Equipment: several criteria ----------
fn beta() -> EquipmentSetDefinition {
    // Criterion A (attack) is met only in BASE, criterion B (speed) only in R2.
    equipment_set(
        "beta",
        vec![
            (
                "BASE",
                vec![(2, vec![effect("x", vec![percent("attack", 10.0)])])],
            ),
            (
                "R2",
                vec![(2, vec![effect("y", vec![flat("speed", 50.0)])])],
            ),
        ],
    )
}
#[test]
fn all_and_any_are_decided_stage_by_stage_without_mixing_stages() {
    let b = beta();
    let criteria = vec![
        criterion("attack", Gte, 10.0),
        criterion("speed", Gte, 50.0),
    ];
    let all = run_equipment(
        &equipment_query(2, BonusOnly, None, All, criteria.clone()),
        &[&b],
    );
    assert!(
        !all[0].matches(),
        "A only in BASE and B only in R2 must not satisfy ALL"
    );
    let any = run_equipment(&equipment_query(2, BonusOnly, None, Any, criteria), &[&b]);
    assert_eq!(matched(&any, "equipment_set:beta"), ["BASE", "R2"]);
    // In each matching stage the unmet criterion is still reported as unmet.
    let base = &any[0].stages[0];
    assert!(base.criteria[0].matched && !base.criteria[1].matched);
}
#[test]
fn several_criteria_in_one_stage_satisfy_all() {
    let a = alpha();
    let r = run_equipment(
        &equipment_query(
            2,
            BonusOnly,
            None,
            All,
            vec![
                criterion("attack", Gte, 15.0),
                criterion("speed", Gte, 100.0),
            ],
        ),
        &[&a],
    );
    // BASE 2-piece has both; R2's has no Speed at all.
    assert_eq!(matched(&r, "equipment_set:alpha"), ["BASE"]);
}
#[test]
fn a_query_needs_criteria_and_a_supported_threshold() {
    let a = alpha();
    let empty = equipment_query(2, BonusOnly, None, All, vec![]);
    assert!(semantic_filter_equipment(&empty, &[&a], &stats()).is_err());
    let bad = equipment_query(3, BonusOnly, None, All, vec![criterion("attack", Gte, 1.0)]);
    assert!(semantic_filter_equipment(&bad, &[&a], &stats()).is_err());
    let unknown = equipment_query(
        2,
        BonusOnly,
        None,
        All,
        vec![criterion("not_a_stat", Gte, 1.0)],
    );
    assert!(semantic_filter_equipment(&unknown, &[&a], &stats()).is_err());
    let nan = equipment_query(
        2,
        BonusOnly,
        None,
        All,
        vec![criterion("attack", Gte, f64::NAN)],
    );
    assert!(semantic_filter_equipment(&nan, &[&a], &stats()).is_err());
}

// ---------- Equipment: contribution compatibility ----------
fn mixed_units() -> EquipmentSetDefinition {
    equipment_set(
        "mixed",
        vec![(
            "BASE",
            vec![
                (
                    2,
                    vec![effect(
                        "m2",
                        vec![percent("attack", 15.0), flat("attack", 3000.0)],
                    )],
                ),
                (4, vec![effect("m4", vec![percent("attack", 20.0)])]),
            ],
        )],
    )
}
#[test]
fn flat_and_percentage_contributions_are_never_added_or_confused() {
    let m = mixed_units();
    let kinds = equipment_contribution_kinds(&[&m]).unwrap();
    let attack = &kinds[&StatId("stat:attack".into())];
    assert_eq!(
        attack.len(),
        2,
        "attack exists as flat and as percentage points"
    );
    // Naming no type is ambiguous, so the query is refused rather than guessed.
    let ambiguous = equipment_query(
        4,
        Cumulative,
        None,
        All,
        vec![criterion("attack", Gte, 1.0)],
    );
    assert!(semantic_filter_equipment(&ambiguous, &[&m], &stats()).is_err());
    let with_kind = |kind: &str, value: f64| {
        let mut c = criterion("attack", Gte, value);
        c.kind = Some(kind.into());
        run_equipment(&equipment_query(4, Cumulative, None, All, vec![c]), &[&m])
    };
    let percent = with_kind("ADD_PERCENT_POINTS|ADDITIVE", 30.0);
    assert_eq!(
        calculated(&percent, "equipment_set:mixed", "BASE", 0),
        Some(35.0)
    );
    assert!(percent[0].matches());
    let flat_hit = with_kind("ADD_FLAT|ADDITIVE", 3000.0);
    assert_eq!(
        calculated(&flat_hit, "equipment_set:mixed", "BASE", 0),
        Some(3000.0)
    );
    // 3035 would be the naive sum: neither kind reaches it.
    assert!(!with_kind("ADD_PERCENT_POINTS|ADDITIVE", 3035.0)[0].matches());
    assert!(!with_kind("ADD_FLAT|ADDITIVE", 3035.0)[0].matches());
}
#[test]
fn different_stacking_or_cap_policy_stays_a_separate_contribution_type() {
    let mut unspecified = percent("attack", 5.0);
    unspecified.as_object_mut().unwrap().remove("stacking_rule");
    let mut capped = percent("attack", 7.0);
    capped["cap_policy"] = json!("CAN_EXCEED_CAP");
    let s = equipment_set(
        "stack",
        vec![(
            "BASE",
            vec![(
                2,
                vec![effect(
                    "s",
                    vec![percent("attack", 15.0), unspecified, capped],
                )],
            )],
        )],
    );
    let query = |kind: &str| {
        let mut c = criterion("attack", Gte, 0.0);
        c.kind = Some(kind.into());
        run_equipment(&equipment_query(2, BonusOnly, None, All, vec![c]), &[&s])
    };
    assert_eq!(
        calculated(
            &query("ADD_PERCENT_POINTS|ADDITIVE"),
            "equipment_set:stack",
            "BASE",
            0
        ),
        Some(15.0)
    );
    assert_eq!(
        calculated(
            &query("ADD_PERCENT_POINTS"),
            "equipment_set:stack",
            "BASE",
            0
        ),
        Some(5.0)
    );
    assert_eq!(
        calculated(
            &query("ADD_PERCENT_POINTS|ADDITIVE|CAN_EXCEED_CAP"),
            "equipment_set:stack",
            "BASE",
            0
        ),
        Some(7.0)
    );
}
#[test]
fn multipliers_and_unsupported_stacking_are_not_queryable_totals() {
    let mut multiply = modify("attack", "MULTIPLY_CURRENT", 1.1);
    multiply["stacking_rule"] = json!("MULTIPLY_CURRENT");
    let mut unsupported = percent("attack", 50.0);
    unsupported["stacking_rule"] = json!("HIGHEST_ONLY");
    let s = equipment_set(
        "odd",
        vec![(
            "BASE",
            vec![(
                2,
                vec![effect(
                    "o",
                    vec![percent("attack", 10.0), multiply, unsupported],
                )],
            )],
        )],
    );
    let kinds = equipment_contribution_kinds(&[&s]).unwrap();
    assert_eq!(kinds[&StatId("stat:attack".into())].len(), 1);
    let r = run_equipment(
        &equipment_query(
            2,
            BonusOnly,
            None,
            All,
            vec![criterion("attack", Gte, 10.0)],
        ),
        &[&s],
    );
    assert_eq!(calculated(&r, "equipment_set:odd", "BASE", 0), Some(10.0));
}
#[test]
fn contributions_aimed_at_other_recipients_or_conditions_are_not_summed_into_the_holder() {
    let ally = with(
        effect("ally", vec![percent("attack", 100.0)]),
        "target",
        json!({"side": "ALLY", "selection": "ALL"}),
    );
    let enemy = with(
        effect("enemy", vec![percent("attack", 200.0)]),
        "target",
        json!({"side": "ENEMY", "selection": "ALL"}),
    );
    let conditional = with(
        effect("cond", vec![percent("attack", 300.0)]),
        "conditions",
        json!([{"type": "HP_BELOW", "value": 50}]),
    );
    let chance = with(
        effect("chance", vec![percent("attack", 400.0)]),
        "chance",
        json!(30.0),
    );
    let timed = with(
        effect("timed", vec![percent("attack", 500.0)]),
        "lifetime",
        json!({"type": "TIMED", "duration_rounds": 2}),
    );
    let s = equipment_set(
        "targets",
        vec![(
            "BASE",
            vec![(
                2,
                vec![
                    effect("own", vec![percent("attack", 10.0)]),
                    ally,
                    enemy,
                    conditional,
                    chance,
                    timed,
                ],
            )],
        )],
    );
    let r = run_equipment(
        &equipment_query(
            2,
            BonusOnly,
            None,
            All,
            vec![criterion("attack", Gte, 10.0)],
        ),
        &[&s],
    );
    assert_eq!(
        calculated(&r, "equipment_set:targets", "BASE", 0),
        Some(10.0)
    );
    assert_eq!(r[0].stages[0].ignored_effects, 5);
}
#[test]
fn partial_support_counts_when_the_engine_treats_it_as_static() {
    let partial = with(
        effect("p", vec![percent("attack", 12.0)]),
        "calculation_support",
        json!("PARTIAL"),
    );
    let none = with(
        effect("n", vec![percent("attack", 88.0)]),
        "calculation_support",
        json!("NONE"),
    );
    let s = equipment_set("support", vec![("BASE", vec![(2, vec![partial, none])])]);
    let r = run_equipment(
        &equipment_query(
            2,
            BonusOnly,
            None,
            All,
            vec![criterion("attack", Gte, 12.0)],
        ),
        &[&s],
    );
    // Same eligibility as the builders' ledger: PARTIAL contributes, NONE does not.
    assert_eq!(
        calculated(&r, "equipment_set:support", "BASE", 0),
        Some(12.0)
    );
}
#[test]
fn sets_are_never_combined_and_no_piece_combination_is_generated() {
    let a = alpha();
    let gamma = equipment_set(
        "gamma",
        vec![(
            "BASE",
            vec![(2, vec![effect("g2", vec![percent("attack", 40.0)])])],
        )],
    );
    // alpha reaches 60 cumulatively; gamma only has a 2-piece +40. 60 + 40 or 40 + 20 (a "4+2"
    // or "2+2+2" style mix) would show up as a total that no single set records.
    let r = run_equipment(
        &equipment_query(
            6,
            Cumulative,
            Some("BASE"),
            All,
            vec![criterion("attack", Gte, 100.0)],
        ),
        &[&a, &gamma],
    );
    assert!(r.iter().all(|o| !o.matches()));
    let r = run_equipment(
        &equipment_query(
            6,
            Cumulative,
            Some("BASE"),
            All,
            vec![criterion("attack", Gte, 40.0)],
        ),
        &[&a, &gamma],
    );
    assert_eq!(matched(&r, "equipment_set:alpha"), ["BASE"]);
    // gamma only records its 2-piece bonus, so a 6-piece cumulative query cannot use it...
    assert!(matched(&r, "equipment_set:gamma").is_empty());
    // ...while a 2-piece query evaluates it on its own (alpha's 2-piece is only +15).
    let r = run_equipment(
        &equipment_query(
            2,
            Cumulative,
            Some("BASE"),
            All,
            vec![criterion("attack", Gte, 40.0)],
        ),
        &[&a, &gamma],
    );
    assert_eq!(matched(&r, "equipment_set:gamma"), ["BASE"]);
    assert!(matched(&r, "equipment_set:alpha").is_empty());
    assert_eq!(calculated(&r, "equipment_set:gamma", "BASE", 0), Some(40.0));
    // gamma records no 4-piece or 6-piece bonus, so it cannot be completed from alpha's.
    let r = run_equipment(
        &equipment_query(
            4,
            BonusOnly,
            Some("BASE"),
            All,
            vec![criterion("attack", Gte, 1.0)],
        ),
        &[&gamma],
    );
    assert!(!r[0].stages[0].evaluable);
}
#[test]
fn piece_stats_are_not_part_of_set_bonus_queries() {
    let mut s = serde_json::to_value(alpha()).unwrap();
    s["pieces"] = json!([{"id": "equipment_piece:x", "slot": "ARMOR",
        "stats": [{"stat_id": "stat:speed", "value": 99999}]}]);
    let s: EquipmentSetDefinition = serde_json::from_value(s).unwrap();
    let r = run_equipment(
        &equipment_query(
            6,
            Cumulative,
            Some("BASE"),
            All,
            vec![criterion("speed", Gte, 100000.0)],
        ),
        &[&s],
    );
    assert!(!r[0].matches());
    assert_eq!(
        calculated(&r, "equipment_set:alpha", "BASE", 0),
        Some(100.0)
    );
}

// ---------- Accessories ----------
fn resist(v: f64) -> Value {
    percent("control_resistance", v)
}
/// Every pair gives Control Resistance 10/20/30/40 and Force also HP; the 8-piece gives 5.
fn acc_a() -> AccessorySetDefinition {
    let stage = |bonus: f64, hp: f64| {
        (
            vec![
                (
                    "FORCE",
                    vec![effect("f", vec![resist(10.0 + bonus), percent("hp", hp)])],
                ),
                ("CHAKRA", vec![effect("c", vec![resist(20.0 + bonus)])]),
                ("AGILITY", vec![effect("g", vec![resist(30.0 + bonus)])]),
                ("POWER", vec![effect("p", vec![resist(40.0 + bonus)])]),
            ],
            Some(vec![effect("full", vec![resist(5.0)])]),
        )
    };
    let (p0, f0) = stage(0.0, 25.0);
    let (p1, f1) = stage(1.0, 30.0);
    accessory_set("acc_a", vec![("BASE", p0, f0), ("R1", p1, f1)])
}
fn accessory_query(
    scope: AccessoryScope,
    aggregation: Aggregation,
    stage: Option<&str>,
    mode: MatchMode,
    criteria: Vec<Criterion>,
) -> AccessorySemanticQuery {
    AccessorySemanticQuery {
        groups: vec![AccessoryFilterGroup {
            scope,
            aggregation,
            stage: stage.map(|s| Stage(s.into())),
            match_mode: mode,
            criteria,
            projection: Projection::MatchingPair,
        }],
    }
}
fn run_accessories(
    query: &AccessorySemanticQuery,
    sets: &[&AccessorySetDefinition],
) -> Vec<SetOutcome> {
    let mut groups = semantic_filter_accessories(query, sets, &stats()).unwrap();
    assert_eq!(groups.len(), 1);
    groups.remove(0).sets
}
#[test]
fn each_pair_scope_reads_only_that_pair() {
    let a = acc_a();
    for (scope, expected) in [
        (AccessoryScope::Force, 10.0),
        (AccessoryScope::Chakra, 20.0),
        (AccessoryScope::Agility, 30.0),
        (AccessoryScope::Power, 40.0),
    ] {
        let r = run_accessories(
            &accessory_query(
                scope,
                BonusOnly,
                Some("BASE"),
                All,
                vec![criterion("control_resistance", Gte, expected)],
            ),
            &[&a],
        );
        assert_eq!(
            calculated(&r, "accessory_set:acc_a", "BASE", 0),
            Some(expected),
            "{scope:?}"
        );
        assert!(r[0].matches());
        // One more point than that pair alone gives is not reachable by adding other pairs.
        let r = run_accessories(
            &accessory_query(
                scope,
                BonusOnly,
                Some("BASE"),
                All,
                vec![criterion("control_resistance", Gt, expected)],
            ),
            &[&a],
        );
        assert!(!r[0].matches(), "{scope:?}");
    }
    // Aggregation is irrelevant for a pair.
    let cumulative = run_accessories(
        &accessory_query(
            AccessoryScope::Force,
            Cumulative,
            Some("BASE"),
            All,
            vec![criterion("control_resistance", Gte, 10.0)],
        ),
        &[&a],
    );
    assert_eq!(
        calculated(&cumulative, "accessory_set:acc_a", "BASE", 0),
        Some(10.0)
    );
    // HP only exists in the Force pair.
    let chakra_hp = run_accessories(
        &accessory_query(
            AccessoryScope::Chakra,
            BonusOnly,
            None,
            All,
            vec![criterion("hp", Gte, 1.0)],
        ),
        &[&a],
    );
    assert!(!chakra_hp[0].matches());
}
#[test]
fn full_set_bonus_only_is_the_8_piece_bonus_and_cumulative_adds_the_four_pairs() {
    let a = acc_a();
    let query = |aggregation, value| {
        run_accessories(
            &accessory_query(
                AccessoryScope::FullSet,
                aggregation,
                Some("BASE"),
                All,
                vec![criterion("control_resistance", Gte, value)],
            ),
            &[&a],
        )
    };
    // 8-piece alone gives 5: it fails 100 while the cumulative 10 + 20 + 30 + 40 + 5 passes.
    let only = query(BonusOnly, 100.0);
    assert!(!only[0].matches());
    assert_eq!(
        calculated(&only, "accessory_set:acc_a", "BASE", 0),
        Some(5.0)
    );
    let cumulative = query(Cumulative, 100.0);
    assert!(cumulative[0].matches());
    assert_eq!(
        calculated(&cumulative, "accessory_set:acc_a", "BASE", 0),
        Some(105.0)
    );
    let labels: Vec<_> = cumulative[0].stages[0].criteria[0]
        .parts
        .iter()
        .map(|p| (p.source.pair.map(|f| format!("{f:?}")), p.source.threshold))
        .collect();
    assert_eq!(
        labels,
        [
            (Some("Force".into()), Some(2)),
            (Some("Chakra".into()), Some(2)),
            (Some("Agility".into()), Some(2)),
            (Some("Power".into()), Some(2)),
            (None, Some(8)),
        ]
    );
    assert!(query(BonusOnly, 5.0)[0].matches());
}
#[test]
fn accessory_stages_are_evaluated_independently_and_all_needs_one_stage() {
    let a = acc_a();
    let cumulative = |stage: Option<&str>, mode, criteria| {
        run_accessories(
            &accessory_query(AccessoryScope::FullSet, Cumulative, stage, mode, criteria),
            &[&a],
        )
    };
    let resistance = || vec![criterion("control_resistance", Gte, 105.0)];
    assert!(cumulative(Some("BASE"), All, resistance())[0].matches());
    assert_eq!(
        calculated(
            &cumulative(Some("R1"), All, resistance()),
            "accessory_set:acc_a",
            "R1",
            0
        ),
        Some(109.0)
    );
    assert!(
        cumulative(Some("R2"), All, resistance())[0]
            .stages
            .is_empty()
    );
    // HP: BASE 25 / R1 30 in the Force pair. Force pair cumulative and bonus-only agree.
    let r = run_accessories(
        &accessory_query(
            AccessoryScope::Force,
            BonusOnly,
            None,
            All,
            vec![criterion("hp", Gte, 30.0)],
        ),
        &[&a],
    );
    assert_eq!(matched(&r, "accessory_set:acc_a"), ["R1"]);
    // Criterion A only true in BASE (resist 105 needs +0) and B only in R1 (hp >= 30) at full set:
    // the full set has no HP outside Force, so use Force scope with two stages.
    let r = run_accessories(
        &accessory_query(
            AccessoryScope::Force,
            BonusOnly,
            None,
            All,
            vec![
                criterion("control_resistance", Lte, 10.0),
                criterion("hp", Gte, 30.0),
            ],
        ),
        &[&a],
    );
    assert!(
        !r[0].matches(),
        "BASE meets A only, R1 meets B only: ALL must fail"
    );
    let r = run_accessories(
        &accessory_query(
            AccessoryScope::Force,
            BonusOnly,
            None,
            Any,
            vec![
                criterion("control_resistance", Lte, 10.0),
                criterion("hp", Gte, 30.0),
            ],
        ),
        &[&a],
    );
    assert_eq!(matched(&r, "accessory_set:acc_a"), ["BASE", "R1"]);
}
#[test]
fn accessory_sets_are_never_paired_or_pooled_and_incompatible_units_do_not_add() {
    let a = acc_a();
    // Radiance-like set with a flat Control Resistance and a percent one in the same pair.
    let flat_resist = accessory_set(
        "flatty",
        vec![(
            "BASE",
            vec![
                (
                    "FORCE",
                    vec![effect(
                        "ff",
                        vec![resist(10.0), flat("control_resistance", 500.0)],
                    )],
                ),
                ("CHAKRA", vec![effect("cc", vec![resist(10.0)])]),
            ],
            Some(vec![effect("f8", vec![resist(5.0)])]),
        )],
    );
    // Pooling acc_a's Force (10) with flatty's Force (10) would give 20: never.
    let r = run_accessories(
        &accessory_query(
            AccessoryScope::Force,
            BonusOnly,
            Some("BASE"),
            All,
            vec![{
                let mut c = criterion("control_resistance", Gte, 20.0);
                c.kind = Some("ADD_PERCENT_POINTS|ADDITIVE".into());
                c
            }],
        ),
        &[&a, &flat_resist],
    );
    assert!(r.iter().all(|o| !o.matches()));
    // Within flatty, percent 10 + 10 + 5 = 25 while the flat 500 stays apart.
    let mut percent_kind = criterion("control_resistance", Gte, 25.0);
    percent_kind.kind = Some("ADD_PERCENT_POINTS|ADDITIVE".into());
    let r = run_accessories(
        &accessory_query(
            AccessoryScope::FullSet,
            Cumulative,
            None,
            All,
            vec![percent_kind.clone()],
        ),
        &[&flat_resist],
    );
    // flatty has no Agility/Power bonus: the full-set scope is not evaluable, never guessed.
    assert!(!r[0].stages[0].evaluable);
    assert_eq!(
        r[0].stages[0].missing,
        ["Agility pair bonus", "Power pair bonus"]
    );
    // The same set queried as its Force pair alone: 10 percent and 500 flat.
    let force = |kind: &str, value: f64| {
        let mut c = criterion("control_resistance", Gte, value);
        c.kind = Some(kind.into());
        run_accessories(
            &accessory_query(AccessoryScope::Force, BonusOnly, None, All, vec![c]),
            &[&flat_resist],
        )
    };
    assert_eq!(
        calculated(
            &force("ADD_PERCENT_POINTS|ADDITIVE", 10.0),
            "accessory_set:flatty",
            "BASE",
            0
        ),
        Some(10.0)
    );
    assert_eq!(
        calculated(
            &force("ADD_FLAT|ADDITIVE", 500.0),
            "accessory_set:flatty",
            "BASE",
            0
        ),
        Some(500.0)
    );
    assert!(!force("ADD_PERCENT_POINTS|ADDITIVE", 510.0)[0].matches());
}
#[test]
fn unspecified_is_its_own_stage_and_never_base() {
    let unspecified = accessory_set(
        "unspec",
        vec![(
            "UNSPECIFIED",
            vec![("FORCE", vec![effect("u", vec![resist(30.0)])])],
            None,
        )],
    );
    let a = acc_a();
    let force = |stage: Option<&str>| {
        run_accessories(
            &accessory_query(
                AccessoryScope::Force,
                BonusOnly,
                stage,
                All,
                vec![criterion("control_resistance", Gte, 10.0)],
            ),
            &[&unspecified, &a],
        )
    };
    assert_eq!(
        matched(&force(Some("UNSPECIFIED")), "accessory_set:unspec"),
        ["UNSPECIFIED"]
    );
    assert!(matched(&force(Some("UNSPECIFIED")), "accessory_set:acc_a").is_empty());
    assert!(matched(&force(Some("BASE")), "accessory_set:unspec").is_empty());
    assert_eq!(
        matched(&force(Some("BASE")), "accessory_set:acc_a"),
        ["BASE"]
    );
    // Any registered stage evaluates UNSPECIFIED without giving it a rank.
    let any = force(None);
    assert_eq!(matched(&any, "accessory_set:unspec"), ["UNSPECIFIED"]);
    assert_eq!(matched(&any, "accessory_set:acc_a"), ["BASE", "R1"]);
}

// ---------- Reference pack (through the application DTOs) ----------
fn eq_query(
    threshold: usize,
    aggregation: &str,
    stage: Option<&str>,
    mode: &str,
    criteria: Value,
) -> EquipmentSemanticQuery {
    serde_json::from_value(json!({"threshold": threshold, "aggregation": aggregation,
        "stage": stage, "match_mode": mode, "criteria": criteria}))
    .unwrap()
}
fn acc_query(
    scope: &str,
    aggregation: &str,
    stage: Option<&str>,
    mode: &str,
    criteria: Value,
) -> AccessorySemanticQuery {
    serde_json::from_value(
        json!({"groups": [{"scope": scope, "aggregation": aggregation,
        "stage": stage, "match_mode": mode, "criteria": criteria}]}),
    )
    .unwrap()
}
/// The first (only) group of a single-group query, shaped like an Equipment answer.
fn query_accessory_group(
    repo: &InMemoryCatalogue,
    query: &AccessorySemanticQuery,
) -> Result<SemanticResultDto, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = query_accessory_sets(repo, query)?;
    let group = result.groups.remove(0);
    Ok(SemanticResultDto {
        scope: group.scope_label,
        aggregation: group.aggregation,
        evaluated_sets: group.evaluated_sets,
        matches: group.matches.into_iter().map(|m| m.set).collect(),
    })
}
fn names(result: &SemanticResultDto) -> Vec<(String, Vec<String>)> {
    result
        .matches
        .iter()
        .map(|m| {
            (
                m.set_name.clone(),
                m.stages.iter().map(|s| s.stage.clone()).collect(),
            )
        })
        .collect()
}
#[test]
fn reference_equipment_cumulative_attack_reports_sets_and_stages() {
    let repo = repository();
    // Yin-Yang BASE/R2 2p+6p Attack = 40; Izanami 41/42/42; Iron Will 28/33.
    let r = query_equipment_sets(
        &repo,
        &eq_query(
            6,
            "CUMULATIVE",
            None,
            "ALL",
            json!([{"stat_id": "stat:attack", "comparator": "GTE", "value": 40}]),
        ),
    )
    .unwrap();
    assert_eq!(r.evaluated_sets, 3);
    assert_eq!(r.scope, "6-piece");
    assert_eq!(r.aggregation, Aggregation::Cumulative);
    assert_eq!(
        names(&r),
        [
            (
                "Izanami".into(),
                vec!["BASE".into(), "R1".into(), "R2".into()]
            ),
            ("Yin-Yang".into(), vec!["BASE".into(), "R2".into()]),
        ]
    );
    let izanami = &r.matches[0].stages[1];
    assert_eq!(izanami.stage, "R1");
    let c = &izanami.criteria[0];
    assert_eq!(
        (c.calculated_text.as_deref(), c.required_text.as_str()),
        (Some("+42%"), "40%")
    );
    assert_eq!(c.comparator_symbol, ">=");
    let parts: Vec<_> = c
        .contributions
        .iter()
        .map(|p| (p.label.as_str(), p.value.as_str()))
        .collect();
    assert_eq!(
        parts,
        [("2-piece bonus", "+20%"), ("6-piece bonus", "+22%")]
    );
    // BONUS ONLY 6-piece only sees the 6-piece bonus: Izanami R1 22, Iron Will R2 23, Yin-Yang 20.
    let r = query_equipment_sets(
        &repo,
        &eq_query(
            6,
            "BONUS_ONLY",
            Some("R2"),
            "ALL",
            json!([{"stat_id": "stat:attack", "comparator": "GTE", "value": 22}]),
        ),
    )
    .unwrap();
    assert_eq!(
        names(&r),
        [
            ("Iron Will".into(), vec!["R2".into()]),
            ("Izanami".into(), vec!["R2".into()])
        ]
    );
    // R1 exists only for Izanami: Yin-Yang and Iron Will cannot match it.
    let r = query_equipment_sets(
        &repo,
        &eq_query(
            2,
            "BONUS_ONLY",
            Some("R1"),
            "ALL",
            json!([{"stat_id": "stat:attack", "comparator": "GTE", "value": 1}]),
        ),
    )
    .unwrap();
    assert_eq!(names(&r), [("Izanami".into(), vec!["R1".into()])]);
}
#[test]
fn reference_equipment_uses_only_static_bonus_contributions() {
    let repo = repository();
    // Yin-Yang's 4-piece ON_SKILL Damage Rate is not static: only the 2p and 6p count.
    let r = query_equipment_sets(
        &repo,
        &eq_query(
            4,
            "CUMULATIVE",
            Some("BASE"),
            "ALL",
            json!([{"stat_id": "stat:damage_rate", "comparator": "GTE", "value": 20}]),
        ),
    )
    .unwrap();
    let yin = r.matches.iter().find(|m| m.set_name == "Yin-Yang").unwrap();
    assert_eq!(yin.stages[0].criteria[0].calculated, Some(20.0));
    assert!(yin.stages[0].ignored_effects >= 1);
    // Piece stats are not queryable through set bonuses: Physical Attack is a flat piece stat, and
    // the flat type is unknown to a set query. Only the percentage that generic Attack bonuses
    // contribute to it exists, so the percentage is what an unnamed type resolves to.
    let physical = |kind: Option<&str>| {
        let mut criterion =
            json!({"stat_id": "stat:physical_attack", "comparator": "GTE", "value": 1});
        if let Some(kind) = kind {
            criterion["kind"] = json!(kind);
        }
        query_equipment_sets(
            &repo,
            &eq_query(6, "CUMULATIVE", None, "ALL", json!([criterion])),
        )
    };
    assert!(physical(Some("ADD_FLAT|ADDITIVE")).is_err());
    let r = physical(None).unwrap();
    assert!(!r.matches.is_empty());
    assert!(
        r.matches[0].stages[0].criteria[0]
            .kind_id
            .as_deref()
            .is_some_and(|k| k.starts_with("ADD_PERCENT_POINTS"))
    );
}
#[test]
fn reference_accessories_pairs_full_set_and_unspecified() {
    let repo = repository();
    let cr =
        |v: i32| json!([{"stat_id": "stat:control_resistance", "comparator": "GTE", "value": v}]);
    // Force pair: Senju 30 (UNSPECIFIED), Guren 30, Izanami 30 (BASE, R1).
    let r = query_accessory_group(
        &repo,
        &acc_query("FORCE", "BONUS_ONLY", None, "ALL", cr(30)),
    )
    .unwrap();
    assert_eq!(
        names(&r),
        [
            ("Guren".into(), vec!["BASE".into()]),
            ("Izanami".into(), vec!["BASE".into(), "R1".into()]),
            ("Senju".into(), vec!["UNSPECIFIED".into()]),
        ]
    );
    // UNSPECIFIED is not BASE, in either direction.
    let r = query_accessory_group(
        &repo,
        &acc_query("FORCE", "BONUS_ONLY", Some("BASE"), "ALL", cr(30)),
    )
    .unwrap();
    assert_eq!(
        names(&r).iter().map(|n| n.0.as_str()).collect::<Vec<_>>(),
        ["Guren", "Izanami"]
    );
    let r = query_accessory_group(
        &repo,
        &acc_query("FORCE", "BONUS_ONLY", Some("UNSPECIFIED"), "ALL", cr(30)),
    )
    .unwrap();
    assert_eq!(names(&r), [("Senju".into(), vec!["UNSPECIFIED".into()])]);
    assert_eq!(r.matches[0].stages[0].stage_label, "Stage not recorded");
    // A pair reads one bonus whatever aggregation was asked for.
    let asked = acc_query("FORCE", "CUMULATIVE", None, "ALL", cr(30));
    let r = query_accessory_group(&repo, &asked).unwrap();
    assert_eq!(
        (r.scope.as_str(), r.aggregation),
        ("Force pair", Aggregation::BonusOnly)
    );
    // Full set: the 8-piece bonus alone gives Izanami 5; cumulative sums four pairs and the 8-piece.
    let r = query_accessory_group(
        &repo,
        &acc_query("FULL_SET", "BONUS_ONLY", None, "ALL", cr(100)),
    )
    .unwrap();
    assert!(r.matches.is_empty());
    let r = query_accessory_group(
        &repo,
        &acc_query("FULL_SET", "CUMULATIVE", None, "ALL", cr(100)),
    )
    .unwrap();
    assert_eq!(
        names(&r),
        [("Izanami".into(), vec!["BASE".into(), "R1".into()])]
    );
    let c = &r.matches[0].stages[0].criteria[0];
    assert_eq!(c.calculated_text.as_deref(), Some("+125%"));
    let parts: Vec<_> = c.contributions.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(
        parts,
        [
            "Force pair",
            "Chakra pair",
            "Agility pair",
            "Power pair",
            "8-piece bonus"
        ]
    );
    // Guren and Senju reach 60 through their pairs, Radiance only 15.
    let r = query_accessory_group(
        &repo,
        &acc_query("FULL_SET", "CUMULATIVE", None, "ALL", cr(60)),
    )
    .unwrap();
    assert_eq!(
        names(&r).iter().map(|n| n.0.as_str()).collect::<Vec<_>>(),
        ["Guren", "Izanami", "Senju"]
    );
    // Force pair HP: Izanami BASE 25, R1 30.
    let hp = json!([{"stat_id": "stat:hp", "comparator": "GTE", "value": 30}]);
    let r =
        query_accessory_group(&repo, &acc_query("FORCE", "BONUS_ONLY", None, "ALL", hp)).unwrap();
    assert_eq!(names(&r), [("Izanami".into(), vec!["R1".into()])]);
}
#[test]
fn reference_capped_and_uncapped_contributions_are_distinct_types() {
    let repo = repository();
    // Senju's Block/Crit Rate can exceed the cap; that is its own contribution type.
    let options = acc::accessory_options(&repo).unwrap().semantic;
    let crit = options
        .stats
        .iter()
        .find(|s| s.stat_id == "stat:crit_rate")
        .unwrap();
    assert_eq!(crit.kinds.len(), 1);
    assert_eq!(
        crit.kinds[0].id,
        "ADD_PERCENT_POINTS|ADDITIVE|CAN_EXCEED_CAP"
    );
    assert!(crit.kinds[0].label.contains("Can Exceed Cap"));
    let r = query_accessory_group(
        &repo,
        &acc_query(
            "AGILITY",
            "BONUS_ONLY",
            None,
            "ALL",
            json!([{"stat_id": "stat:crit_rate", "comparator": "GTE", "value": 25}]),
        ),
    )
    .unwrap();
    assert_eq!(names(&r), [("Senju".into(), vec!["UNSPECIFIED".into()])]);
    // Naming a type that the stat does not have is an error, not a silent no-match.
    let bad = acc_query(
        "AGILITY",
        "BONUS_ONLY",
        None,
        "ALL",
        json!([{"stat_id": "stat:crit_rate", "kind": "ADD_FLAT|ADDITIVE", "comparator": "GTE", "value": 1}]),
    );
    assert!(query_accessory_group(&repo, &bad).is_err());
}
#[test]
fn options_come_from_the_catalogue() {
    let repo = repository();
    let equipment = eq::equipment_options(&repo).unwrap().semantic;
    assert_eq!(
        equipment
            .scopes
            .iter()
            .map(|s| (s.id.as_str(), s.aggregation))
            .collect::<Vec<_>>(),
        [("2", false), ("4", true), ("6", true)]
    );
    assert_eq!(
        equipment
            .stages
            .iter()
            .map(|s| s.stage.as_str())
            .collect::<Vec<_>>(),
        ["BASE", "R1", "R2"]
    );
    let attack = equipment
        .stats
        .iter()
        .find(|s| s.stat_id == "stat:attack")
        .unwrap();
    assert_eq!(
        (
            attack.label.as_str(),
            attack.kinds.len(),
            attack.kinds[0].unit
        ),
        ("Attack", 1, "%")
    );
    // Only stats with a static set-bonus contribution are offered; piece stats are not. Physical
    // and Strategy Attack are offered because the generic Attack bonuses count toward them, and
    // only with that percentage type (never the flat piece stat).
    for stat in ["stat:physical_attack", "stat:strategy_attack"] {
        let offered = equipment.stats.iter().find(|s| s.stat_id == stat).unwrap();
        assert_eq!(
            offered
                .kinds
                .iter()
                .map(|k| k.id.clone())
                .collect::<Vec<_>>(),
            attack
                .kinds
                .iter()
                .map(|k| k.id.clone())
                .collect::<Vec<_>>(),
            "{stat}"
        );
    }
    let accessories = acc::accessory_options(&repo).unwrap().semantic;
    assert_eq!(
        accessories
            .scopes
            .iter()
            .map(|s| (s.id.as_str(), s.aggregation))
            .collect::<Vec<_>>(),
        [
            ("FORCE", false),
            ("CHAKRA", false),
            ("AGILITY", false),
            ("POWER", false),
            ("FULL_SET", true)
        ]
    );
    assert_eq!(
        accessories
            .stages
            .iter()
            .map(|s| (s.stage.as_str(), s.label.as_str()))
            .collect::<Vec<_>>(),
        [
            ("BASE", "BASE"),
            ("R1", "R1"),
            ("UNSPECIFIED", "Stage not recorded")
        ]
    );
}
#[test]
fn queries_never_change_the_catalogue() {
    let repo = repository();
    let before = serde_json::to_string(&repo.snapshot().unwrap().unwrap().contents).unwrap();
    let _ = query_equipment_sets(
        &repo,
        &eq_query(
            6,
            "CUMULATIVE",
            None,
            "ANY",
            json!([{"stat_id": "stat:attack", "comparator": "GTE", "value": 1}]),
        ),
    )
    .unwrap();
    let after = serde_json::to_string(&repo.snapshot().unwrap().unwrap().contents).unwrap();
    assert_eq!(before, after);
}
#[test]
fn malformed_queries_are_rejected_at_the_boundary() {
    assert!(
        serde_json::from_value::<EquipmentSemanticQuery>(json!({"threshold": 2,
        "aggregation": "SOMETIMES", "match_mode": "ALL", "criteria": []}))
        .is_err()
    );
    assert!(
        serde_json::from_value::<EquipmentSemanticQuery>(json!({"threshold": 2,
        "aggregation": "BONUS_ONLY", "match_mode": "ALL", "criteria": [], "best": true}))
        .is_err()
    );
    assert!(
        serde_json::from_value::<AccessorySemanticQuery>(json!({"groups": [{"scope": "SEVEN",
        "aggregation": "BONUS_ONLY", "match_mode": "ALL", "criteria": []}]}))
        .is_err()
    );
}

// ---------- Accessory filter groups: semantic match vs piece projection ----------
const ALL_SLOTS: [&str; 8] = [
    "headband", "necklace", "pendant", "amulet", "bangle", "bracelet", "gloves", "ring",
];
fn with_pieces(set: AccessorySetDefinition) -> AccessorySetDefinition {
    let name = set.id.0.trim_start_matches("accessory_set:").to_string();
    let mut value = serde_json::to_value(&set).unwrap();
    value["pieces"] = ALL_SLOTS
        .iter()
        .enumerate()
        .map(|(i, slot)| {
            let family = ["FORCE", "CHAKRA", "AGILITY", "POWER"][i / 2];
            json!({"id": format!("accessory_piece:{name}_{slot}"), "name": slot,
                "slot": slot.to_uppercase(),
                "attribute_family": family, "stats": []})
        })
        .collect();
    serde_json::from_value(value).unwrap()
}
fn group(
    scope: AccessoryScope,
    stage: Option<&str>,
    mode: MatchMode,
    projection: Projection,
    criteria: Vec<Criterion>,
) -> AccessoryFilterGroup {
    AccessoryFilterGroup {
        scope,
        aggregation: Cumulative,
        stage: stage.map(|s| Stage(s.into())),
        match_mode: mode,
        criteria,
        projection,
    }
}
fn groups_query(groups: Vec<AccessoryFilterGroup>) -> AccessorySemanticQuery {
    AccessorySemanticQuery { groups }
}
fn run_groups(
    groups: Vec<AccessoryFilterGroup>,
    sets: &[&AccessorySetDefinition],
) -> Vec<GroupOutcome> {
    semantic_filter_accessories(&groups_query(groups), sets, &stats()).unwrap()
}
fn slots_of(outcome: &GroupOutcome, set: &str) -> Vec<String> {
    outcome
        .pieces
        .get(&ContentId(format!("accessory_set:{set}")))
        .map(|ids| {
            ids.iter()
                .map(|id| id.0.rsplit('_').next().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}
fn matched_stage_names(outcome: &GroupOutcome, set: &str) -> Vec<String> {
    outcome
        .sets
        .iter()
        .find(|s| s.set_id.0 == set)
        .unwrap()
        .matched_stages()
        .map(|s| s.stage.0.clone())
        .collect()
}
fn slot_names(candidates: &[CandidatePiece]) -> Vec<String> {
    candidates
        .iter()
        .map(|p| p.piece_id.0.rsplit('_').next().unwrap().to_string())
        .collect()
}
fn resistance(comparator: Comparator, value: f64) -> Vec<Criterion> {
    vec![criterion("control_resistance", comparator, value)]
}

#[test]
fn a_pair_match_projects_only_the_slots_of_that_pair_by_default() {
    let a = with_pieces(acc_a());
    for (scope, expected) in [
        (AccessoryScope::Force, ["headband", "necklace"]),
        (AccessoryScope::Chakra, ["pendant", "amulet"]),
        (AccessoryScope::Agility, ["bangle", "bracelet"]),
        (AccessoryScope::Power, ["gloves", "ring"]),
    ] {
        let g = run_groups(
            vec![group(
                scope,
                None,
                All,
                Projection::default(),
                resistance(Gte, 1.0),
            )],
            &[&a],
        );
        assert!(g[0].sets[0].matches());
        assert_eq!(g[0].projection, Projection::MatchingPair);
        assert_eq!(slots_of(&g[0], "acc_a"), expected, "{scope:?}");
        assert_eq!(candidate_pieces(&g).len(), 2, "{scope:?}");
    }
}
#[test]
fn the_entire_matching_set_and_the_full_set_project_all_eight_pieces() {
    let a = with_pieces(acc_a());
    let force = |projection| {
        run_groups(
            vec![group(
                AccessoryScope::Force,
                None,
                All,
                projection,
                resistance(Gte, 10.0),
            )],
            &[&a],
        )
    };
    let entire = force(Projection::EntireMatchingSet);
    assert_eq!(slots_of(&entire[0], "acc_a"), ALL_SLOTS);
    // The projection never changes what matches.
    let pair = force(Projection::MatchingPair);
    assert_eq!(
        matched_stage_names(&entire[0], "accessory_set:acc_a"),
        matched_stage_names(&pair[0], "accessory_set:acc_a")
    );
    for aggregation in [BonusOnly, Cumulative] {
        let mut full = group(
            AccessoryScope::FullSet,
            None,
            All,
            Projection::MatchingPair,
            resistance(Gte, 5.0),
        );
        full.aggregation = aggregation;
        let g = run_groups(vec![full], &[&a]);
        assert!(g[0].sets[0].matches());
        // A full set has no pair choice: it always projects the whole set.
        assert_eq!(g[0].projection, Projection::EntireMatchingSet);
        assert_eq!(slots_of(&g[0], "acc_a"), ALL_SLOTS);
    }
    // A set that does not match projects nothing.
    let none = run_groups(
        vec![group(
            AccessoryScope::Force,
            None,
            All,
            Projection::EntireMatchingSet,
            resistance(Gte, 1000.0),
        )],
        &[&a],
    );
    assert!(none[0].pieces.is_empty());
}
#[test]
fn a_query_has_at_most_one_group_per_scope_and_each_needs_criteria() {
    let a = with_pieces(acc_a());
    let force = || {
        group(
            AccessoryScope::Force,
            None,
            All,
            Projection::MatchingPair,
            resistance(Gte, 1.0),
        )
    };
    let two_forces = groups_query(vec![force(), force()]);
    assert!(semantic_filter_accessories(&two_forces, &[&a], &stats()).is_err());
    assert!(semantic_filter_accessories(&groups_query(vec![]), &[&a], &stats()).is_err());
    let mut empty = force();
    empty.criteria.clear();
    assert!(semantic_filter_accessories(&groups_query(vec![empty]), &[&a], &stats()).is_err());
    assert!(
        serde_json::from_value::<AccessorySemanticQuery>(json!({"groups": [{"scope": "FORCE",
            "aggregation": "BONUS_ONLY", "match_mode": "ALL", "criteria": [],
            "projection": "EVERYTHING"}]}))
        .is_err()
    );
}
#[test]
fn several_criteria_inside_a_group_follow_all_or_any_per_stage() {
    let a = with_pieces(acc_a());
    // BASE: CC 10, HP 25. R1: CC 11, HP 30.
    let run = |mode, cc: f64, hp: f64| {
        let criteria = vec![
            criterion("control_resistance", Gte, cc),
            criterion("hp", Gte, hp),
        ];
        let g = run_groups(
            vec![group(
                AccessoryScope::Force,
                None,
                mode,
                Projection::MatchingPair,
                criteria,
            )],
            &[&a],
        );
        matched_stage_names(&g[0], "accessory_set:acc_a")
    };
    assert_eq!(run(All, 10.0, 25.0), ["BASE", "R1"]);
    assert_eq!(run(All, 11.0, 25.0), ["R1"]);
    assert!(
        run(All, 11.0, 31.0).is_empty(),
        "no single stage meets both"
    );
    assert_eq!(run(Any, 11.0, 25.0), ["BASE", "R1"]);
    assert_eq!(run(Any, 11.0, 31.0), ["R1"]);
    assert!(run(Any, 12.0, 31.0).is_empty());
}
#[test]
fn groups_are_independent_and_their_pieces_are_united_without_duplicates() {
    let a = with_pieces(acc_a());
    let g = run_groups(
        vec![
            // Force fails everywhere; Chakra (CC 20 at BASE) still projects its own pair.
            group(
                AccessoryScope::Force,
                None,
                All,
                Projection::MatchingPair,
                resistance(Gte, 1000.0),
            ),
            group(
                AccessoryScope::Chakra,
                Some("BASE"),
                All,
                Projection::MatchingPair,
                resistance(Gte, 20.0),
            ),
        ],
        &[&a],
    );
    assert!(!g[0].sets[0].matches() && g[1].sets[0].matches());
    assert_eq!(slot_names(&candidate_pieces(&g)), ["pendant", "amulet"]);
    // Four independent scopes, each with its own stage, union to the eight pieces once each.
    let all_four = run_groups(
        vec![
            group(
                AccessoryScope::Force,
                Some("BASE"),
                All,
                Projection::MatchingPair,
                resistance(Gte, 10.0),
            ),
            group(
                AccessoryScope::Chakra,
                Some("R1"),
                All,
                Projection::MatchingPair,
                resistance(Gte, 21.0),
            ),
            group(
                AccessoryScope::Agility,
                None,
                All,
                Projection::MatchingPair,
                resistance(Gte, 30.0),
            ),
            group(
                AccessoryScope::Power,
                None,
                Any,
                Projection::MatchingPair,
                resistance(Gte, 41.0),
            ),
        ],
        &[&a],
    );
    let candidates = candidate_pieces(&all_four);
    assert_eq!(slot_names(&candidates), ALL_SLOTS);
    assert!(candidates.iter().all(|c| c.reasons.len() == 1));
    let reason = |i: usize| {
        let r = &candidates[i].reasons[0];
        (
            r.scope,
            r.stages.iter().map(|s| s.0.clone()).collect::<Vec<_>>(),
        )
    };
    assert_eq!(reason(0), (AccessoryScope::Force, vec!["BASE".to_string()]));
    assert_eq!(reason(2), (AccessoryScope::Chakra, vec!["R1".to_string()]));
    assert_eq!(
        reason(4),
        (
            AccessoryScope::Agility,
            vec!["BASE".to_string(), "R1".to_string()]
        )
    );
    assert_eq!(reason(6), (AccessoryScope::Power, vec!["R1".to_string()]));
}
#[test]
fn a_piece_kept_once_records_every_group_that_projects_it() {
    let a = with_pieces(acc_a());
    let g = run_groups(
        vec![
            group(
                AccessoryScope::Force,
                None,
                All,
                Projection::EntireMatchingSet,
                resistance(Gte, 10.0),
            ),
            group(
                AccessoryScope::Chakra,
                None,
                All,
                Projection::MatchingPair,
                resistance(Gte, 20.0),
            ),
            group(
                AccessoryScope::FullSet,
                None,
                All,
                Projection::EntireMatchingSet,
                resistance(Gte, 100.0),
            ),
        ],
        &[&a],
    );
    let candidates = candidate_pieces(&g);
    assert_eq!(candidates.len(), 8, "eight pieces, each once");
    let reasons = |slot: &str| {
        candidates
            .iter()
            .find(|c| c.piece_id.0.ends_with(slot))
            .unwrap()
            .reasons
            .iter()
            .map(|r| r.scope)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        reasons("pendant"),
        [
            AccessoryScope::Force,
            AccessoryScope::Chakra,
            AccessoryScope::FullSet
        ]
    );
    assert_eq!(
        reasons("ring"),
        [AccessoryScope::Force, AccessoryScope::FullSet]
    );
}
#[test]
fn stage_is_independent_per_group_and_unspecified_is_not_base() {
    let unspecified = with_pieces(accessory_set(
        "unspec",
        vec![(
            "UNSPECIFIED",
            vec![
                ("FORCE", vec![effect("u", vec![resist(30.0)])]),
                ("CHAKRA", vec![effect("v", vec![resist(30.0)])]),
            ],
            None,
        )],
    ));
    let a = with_pieces(acc_a());
    let g = run_groups(
        vec![
            group(
                AccessoryScope::Force,
                Some("BASE"),
                All,
                Projection::MatchingPair,
                resistance(Gte, 10.0),
            ),
            group(
                AccessoryScope::Chakra,
                Some("UNSPECIFIED"),
                All,
                Projection::MatchingPair,
                resistance(Gte, 10.0),
            ),
        ],
        &[&unspecified, &a],
    );
    assert_eq!(slots_of(&g[0], "acc_a"), ["headband", "necklace"]);
    assert!(slots_of(&g[0], "unspec").is_empty());
    assert_eq!(slots_of(&g[1], "unspec"), ["pendant", "amulet"]);
    assert!(slots_of(&g[1], "acc_a").is_empty());
}
#[test]
fn groups_never_combine_pieces_of_different_sets() {
    let a = with_pieces(acc_a());
    let weak = with_pieces(accessory_set(
        "weak",
        vec![(
            "BASE",
            vec![
                ("FORCE", vec![effect("wf", vec![resist(90.0)])]),
                ("CHAKRA", vec![effect("wc", vec![resist(1.0)])]),
            ],
            None,
        )],
    ));
    let g = run_groups(
        vec![
            group(
                AccessoryScope::Force,
                None,
                All,
                Projection::MatchingPair,
                resistance(Gte, 50.0),
            ),
            group(
                AccessoryScope::Chakra,
                None,
                All,
                Projection::MatchingPair,
                resistance(Gte, 20.0),
            ),
        ],
        &[&a, &weak],
    );
    let names: Vec<_> = candidate_pieces(&g)
        .iter()
        .map(|c| {
            c.piece_id
                .0
                .trim_start_matches("accessory_piece:")
                .to_string()
        })
        .collect();
    // weak's Force and acc_a's Chakra; never weak's Chakra or acc_a's Force.
    assert_eq!(
        names,
        [
            "weak_headband",
            "weak_necklace",
            "acc_a_pendant",
            "acc_a_amulet"
        ]
    );
}

// ---------- Accessory filter groups on the reference pack (DTOs) ----------
fn group_json(scope: &str, stage: Option<&str>, projection: &str, criteria: Value) -> Value {
    json!({"scope": scope, "aggregation": "CUMULATIVE", "stage": stage, "match_mode": "ALL",
        "criteria": criteria, "projection": projection})
}
fn multi_query(groups: Vec<Value>) -> AccessorySemanticQuery {
    serde_json::from_value(json!({"groups": groups})).unwrap()
}
fn crit(stat: &str, value: i32) -> Value {
    json!([{"stat_id": format!("stat:{stat}"), "comparator": "GTE", "value": value}])
}
fn group_sets(r: &AccessorySemanticResultDto, i: usize) -> Vec<String> {
    r.groups[i]
        .matches
        .iter()
        .map(|m| m.set.set_name.clone())
        .collect()
}
#[test]
fn reference_force_pair_projects_two_pieces_per_matching_set() {
    let repo = repository();
    let matching = |projection: &str| {
        query_accessory_sets(
            &repo,
            &multi_query(vec![group_json(
                "FORCE",
                None,
                projection,
                crit("control_resistance", 25),
            )]),
        )
        .unwrap()
    };
    let pair = matching("MATCHING_PAIR");
    let group = &pair.groups[0];
    assert_eq!(
        (group.scope.as_str(), group.unit.as_str()),
        ("FORCE", "pair")
    );
    assert_eq!(group.projection, Projection::MatchingPair);
    assert_eq!(group_sets(&pair, 0), ["Guren", "Izanami", "Senju"]);
    assert!(group.matches.iter().all(|m| m.piece_ids.len() == 2));
    assert_eq!(pair.candidates.len(), 6);
    assert!(
        pair.candidates
            .iter()
            .all(|c| c.piece_id.ends_with("_headband") || c.piece_id.ends_with("_necklace"))
    );
    assert!(
        pair.candidates
            .iter()
            .all(|c| c.reasons.len() == 1 && c.reasons[0].tag == "FORCE MATCH")
    );
    // Same semantic matches, eight pieces per set.
    let entire = matching("ENTIRE_MATCHING_SET");
    assert_eq!(entire.candidates.len(), 24);
    assert_eq!(group_sets(&entire, 0), ["Guren", "Izanami", "Senju"]);
    let ring = entire
        .candidates
        .iter()
        .find(|c| c.piece_id.ends_with("izanami_ring"))
        .unwrap();
    assert_eq!(
        ring.reasons[0]
            .stages
            .iter()
            .map(|s| s.stage.as_str())
            .collect::<Vec<_>>(),
        ["BASE", "R1"]
    );
}
#[test]
fn reference_force_and_chakra_are_united_and_full_set_coexists_with_a_pair() {
    let repo = repository();
    let r = query_accessory_sets(
        &repo,
        &multi_query(vec![
            group_json(
                "FORCE",
                None,
                "MATCHING_PAIR",
                crit("control_resistance", 25),
            ),
            group_json("CHAKRA", Some("BASE"), "MATCHING_PAIR", crit("attack", 30)),
        ]),
    )
    .unwrap();
    assert_eq!(
        r.groups
            .iter()
            .map(|g| g.scope.as_str())
            .collect::<Vec<_>>(),
        ["FORCE", "CHAKRA"]
    );
    // Chakra Attack >= 30 at BASE: Guren and Radiance.
    assert_eq!(group_sets(&r, 1), ["Guren", "Radiance"]);
    assert_eq!(r.candidates.len(), 6 + 4);
    let ids: Vec<_> = r.candidates.iter().map(|c| c.piece_id.as_str()).collect();
    assert!(ids.contains(&"accessory_piece:radiance_pendant"));
    assert!(ids.contains(&"accessory_piece:guren_amulet"));
    // Guren contributes its Force pair and its Chakra pair, never its other four pieces.
    assert!(!ids.contains(&"accessory_piece:guren_ring"));
    assert!(!ids.contains(&"accessory_piece:radiance_headband"));
    // A full set and a pair may coexist; overlapping pieces stay single with both reasons.
    let both = query_accessory_sets(
        &repo,
        &multi_query(vec![
            group_json(
                "FORCE",
                None,
                "MATCHING_PAIR",
                crit("control_resistance", 30),
            ),
            group_json(
                "FULL_SET",
                None,
                "MATCHING_PAIR",
                crit("control_resistance", 100),
            ),
        ]),
    )
    .unwrap();
    assert_eq!(both.groups[1].unit, "full set");
    assert_eq!(both.groups[1].projection, Projection::EntireMatchingSet);
    // Izanami: 8 pieces; Guren and Senju: their Force pieces only.
    assert_eq!(both.candidates.len(), 8 + 2 + 2);
    let headband = both
        .candidates
        .iter()
        .find(|c| c.piece_id == "accessory_piece:izanami_headband")
        .unwrap();
    assert_eq!(
        headband
            .reasons
            .iter()
            .map(|r| r.tag.as_str())
            .collect::<Vec<_>>(),
        ["FORCE MATCH", "FULL SET MATCH"]
    );
    let ring = both
        .candidates
        .iter()
        .find(|c| c.piece_id == "accessory_piece:izanami_ring")
        .unwrap();
    assert_eq!(ring.reasons.len(), 1);
}
#[test]
fn reference_four_scopes_at_once_and_unspecified() {
    let repo = repository();
    let r = query_accessory_sets(
        &repo,
        &multi_query(vec![
            group_json(
                "FORCE",
                Some("UNSPECIFIED"),
                "MATCHING_PAIR",
                crit("control_resistance", 30),
            ),
            group_json(
                "CHAKRA",
                Some("UNSPECIFIED"),
                "MATCHING_PAIR",
                crit("attack", 20),
            ),
            group_json(
                "AGILITY",
                Some("BASE"),
                "MATCHING_PAIR",
                crit("control_resistance", 30),
            ),
            group_json("POWER", None, "MATCHING_PAIR", crit("hp", 30)),
        ]),
    )
    .unwrap();
    // Senju is UNSPECIFIED, never BASE: it answers Force/Chakra/Power but not Agility at BASE.
    assert_eq!(group_sets(&r, 0), ["Senju"]);
    assert_eq!(group_sets(&r, 1), ["Senju"]);
    assert_eq!(group_sets(&r, 2), ["Guren", "Izanami"]);
    assert_eq!(group_sets(&r, 3), ["Guren", "Senju"]);
    let senju = r
        .candidates
        .iter()
        .filter(|c| c.set_id == "accessory_set:senju")
        .count();
    assert_eq!(senju, 6, "Force, Chakra and Power pairs of Senju");
}
#[test]
fn reference_projection_defaults_to_the_matching_pair_on_the_wire() {
    let query: AccessorySemanticQuery = serde_json::from_value(json!({"groups": [{
        "scope": "POWER", "aggregation": "BONUS_ONLY", "match_mode": "ALL",
        "criteria": [{"stat_id": "stat:hp", "comparator": "GTE", "value": 30}]}]}))
    .unwrap();
    assert_eq!(query.groups[0].projection, Projection::MatchingPair);
    let r = query_accessory_sets(&repository(), &query).unwrap();
    assert!(!r.candidates.is_empty());
    assert!(
        r.candidates
            .iter()
            .all(|c| c.piece_id.ends_with("_gloves") || c.piece_id.ends_with("_ring"))
    );
}

/// The Library asks for the filter options alone, and queries the shared snapshot. Both must be
/// the Builders' own answers, not a second implementation of them.
#[test]
fn standalone_options_and_snapshot_queries_are_the_builders_answers() {
    let repo = repository();
    let snapshot = repo.snapshot().unwrap().unwrap();
    assert_eq!(
        serde_json::to_value(equipment_semantic_options(&snapshot).unwrap()).unwrap(),
        serde_json::to_value(eq::equipment_options(&repo).unwrap().semantic).unwrap()
    );
    assert_eq!(
        serde_json::to_value(accessory_semantic_options(&snapshot).unwrap()).unwrap(),
        serde_json::to_value(acc::accessory_options(&repo).unwrap().semantic).unwrap()
    );
    let equipment = eq_query(
        6,
        "CUMULATIVE",
        None,
        "ALL",
        json!([{"stat_id": "stat:attack", "comparator": "GTE", "value": 40}]),
    );
    assert_eq!(
        serde_json::to_value(query_equipment_sets_in(&snapshot, &equipment).unwrap()).unwrap(),
        serde_json::to_value(query_equipment_sets(&repo, &equipment).unwrap()).unwrap()
    );
    let accessories = acc_query(
        "POWER",
        "BONUS_ONLY",
        None,
        "ALL",
        json!([{"stat_id": "stat:hp", "comparator": "GTE", "value": 30}]),
    );
    assert_eq!(
        serde_json::to_value(query_accessory_sets_in(&snapshot, &accessories).unwrap()).unwrap(),
        serde_json::to_value(query_accessory_sets(&repo, &accessories).unwrap()).unwrap()
    );
}
