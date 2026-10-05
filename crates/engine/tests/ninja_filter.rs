//! M7: static filtering of Ninjas at engine level. The four real pack Ninjas are read directly;
//! synthetic variants of them prove the rules the pack does not exercise (blocked effects,
//! summing, unknown awakenings, Ninjas without attributes).
use domain::*;
use engine::NinjaAbility;
use engine::ninja_filter::*;
use engine::semantic_filter::{Comparator, MatchMode};
use serde_json::json;

fn ninja(name: &str) -> NinjaDefinition {
    let text = match name {
        "natsu" => include_str!("../../../data/examples/ninjas/natsu_dragneel.json"),
        "nezuko" => include_str!("../../../data/examples/ninjas/kamado_nezuko.json"),
        "shodai" => include_str!("../../../data/examples/ninjas/shodai_hokage.json"),
        "jigen" => include_str!("../../../data/examples/ninjas/otsutsuki_jigen.json"),
        _ => panic!("unknown ninja {name}"),
    };
    let Content::NinjaDefinition(d) = serde_json::from_str(text).unwrap() else {
        panic!("not a ninja")
    };
    d
}
fn all() -> Vec<NinjaDefinition> {
    ["natsu", "nezuko", "shodai", "jigen"]
        .map(ninja)
        .into_iter()
        .collect()
}
fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap()
}
fn effect(target: TargetScope, stat: &str, comparator: Comparator, value: f64) -> EffectCriterion {
    EffectCriterion {
        target,
        stat_id: stat.into(),
        kind: None,
        comparator,
        value,
    }
}
fn attribute(
    attribute: AttributeFamily,
    measure: AttributeMeasure,
    comparator: Comparator,
    value: f64,
) -> AttributeCriterion {
    AttributeCriterion {
        attribute,
        measure,
        comparator,
        value,
    }
}
fn effects_query(stage: Option<&str>, criteria: Vec<EffectCriterion>) -> NinjaSemanticQuery {
    NinjaSemanticQuery {
        immunities: vec![],
        stage: stage.map(|s| Stage(s.into())),
        match_mode: MatchMode::All,
        attributes: vec![],
        effects: criteria,
    }
}
fn run(query: &NinjaSemanticQuery, definitions: &[NinjaDefinition]) -> Vec<NinjaOutcome> {
    let refs: Vec<&NinjaDefinition> = definitions.iter().collect();
    semantic_filter_ninjas(query, &refs, &stats()).unwrap()
}
fn matched(query: &NinjaSemanticQuery, definitions: &[NinjaDefinition]) -> Vec<String> {
    run(query, definitions)
        .into_iter()
        .filter(|o| o.matched)
        .map(|o| match o.ninja_id.0.as_str() {
            "ninja:natsu_dragneel" => "natsu",
            "ninja:kamado_nezuko" => "nezuko",
            "ninja:shodai_hokage" => "shodai",
            "ninja:otsutsuki_jigen" => "jigen",
            other => panic!("unexpected ninja {other}"),
        })
        .map(String::from)
        .collect()
}
fn stages_of(outcome: &NinjaOutcome) -> Vec<&str> {
    outcome
        .matched_stages()
        .map(|s| s.stage.0.as_str())
        .collect()
}
const CC: &str = "stat:control_resistance";
const ATTACK: &str = "stat:attack";

// ---- Targets: the same stat means different things for different targets -----------------------

#[test]
fn self_and_allies_are_different_targets_for_the_same_stat() {
    let ninjas = all();
    // Jigen and Shodai give themselves +55% control resistance; nobody gives it to every ally at 55.
    let own = effects_query(
        None,
        vec![effect(TargetScope::SELF, CC, Comparator::Gte, 50.0)],
    );
    assert_eq!(matched(&own, &ninjas), ["shodai", "jigen"]);
    let allies = effects_query(
        None,
        vec![effect(TargetScope::ALLIES, CC, Comparator::Gte, 25.0)],
    );
    assert_eq!(matched(&allies, &ninjas), ["natsu"]);
    let allies_low = effects_query(
        None,
        vec![effect(TargetScope::ALLIES, CC, Comparator::Gte, 15.0)],
    );
    assert_eq!(matched(&allies_low, &ninjas), ["natsu", "shodai"]);
}

#[test]
fn enemy_debuffs_are_negative_contributions_to_the_enemy_target() {
    let ninjas = all();
    let q = effects_query(
        Some("BASE"),
        vec![effect(TargetScope::ENEMIES, ATTACK, Comparator::Lte, -30.0)],
    );
    assert_eq!(matched(&q, &ninjas), ["nezuko", "shodai", "jigen"]);
    // The same numbers as a buff do not exist: nobody gives enemies +attack.
    let q = effects_query(
        None,
        vec![effect(TargetScope::ENEMIES, ATTACK, Comparator::Gte, 0.0)],
    );
    assert!(matched(&q, &ninjas).is_empty());
    // And an enemy debuff is not a contribution to the Ninja itself.
    let q = effects_query(
        None,
        vec![effect(TargetScope::SELF, ATTACK, Comparator::Lte, -1.0)],
    );
    assert!(matched(&q, &ninjas).is_empty());
}

#[test]
fn nature_restricted_allies_never_leak_into_all_allies() {
    let ninjas = all();
    // Nezuko's control rate goes to Water/Wind/Thunder allies only; Natsu's goes to every ally.
    let all_allies = effects_query(
        Some("BASE"),
        vec![effect(
            TargetScope::ALLIES,
            "stat:control_rate",
            Comparator::Gte,
            25.0,
        )],
    );
    assert_eq!(matched(&all_allies, &ninjas), ["natsu"]);
    let water = effects_query(
        Some("BASE"),
        vec![effect(
            TargetScope::allies_of(Nature::Water),
            "stat:control_rate",
            Comparator::Gte,
            25.0,
        )],
    );
    assert_eq!(matched(&water, &ninjas), ["nezuko"]);
    // A Nature the effect does not name does not match.
    let fire = effects_query(
        Some("BASE"),
        vec![effect(
            TargetScope::allies_of(Nature::Fire),
            "stat:control_rate",
            Comparator::Gte,
            25.0,
        )],
    );
    assert!(matched(&fire, &ninjas).is_empty());
    // A Nature-restricted effect is also not summed into all allies: Jigen's +30% Attack goes to
    // Water/Earth/Thunder allies and nothing gives every ally Attack 30 at Jigen's BASE.
    let attack = effects_query(
        Some("BASE"),
        vec![effect(TargetScope::ALLIES, ATTACK, Comparator::Gte, 30.0)],
    );
    assert_eq!(matched(&attack, &ninjas), ["natsu", "nezuko"]);
}

#[test]
fn contributions_to_different_targets_are_never_added() {
    // Nezuko: +30 Attack to every ally, and +30 damage_rate/attack elsewhere; the all-allies
    // total stays 30, never 60, however many restricted effects there are.
    let nezuko = ninja("nezuko");
    let q = effects_query(
        Some("BASE"),
        vec![effect(TargetScope::ALLIES, ATTACK, Comparator::Eq, 30.0)],
    );
    assert_eq!(matched(&q, std::slice::from_ref(&nezuko)), ["nezuko"]);
    let q = effects_query(
        Some("BASE"),
        vec![effect(TargetScope::ALLIES, ATTACK, Comparator::Gt, 30.0)],
    );
    assert!(matched(&q, &[nezuko]).is_empty());
}

#[test]
fn generic_attack_counts_toward_physical_and_strategy_attack_requirements() {
    let ninjas = all();
    let allies = |stat: &str| {
        effects_query(
            Some("BASE"),
            vec![effect(TargetScope::ALLIES, stat, Comparator::Gte, 30.0)],
        )
    };
    // Natsu and Nezuko give every ally +30% generic Attack: it serves both attack channels.
    let generic = matched(&allies(ATTACK), &ninjas);
    assert_eq!(generic, ["natsu", "nezuko"]);
    assert_eq!(matched(&allies("stat:physical_attack"), &ninjas), generic);
    assert_eq!(matched(&allies("stat:strategy_attack"), &ninjas), generic);
    // The total is the generic one, read twice without being consumed.
    let nezuko = ninja("nezuko");
    let q = effects_query(
        Some("BASE"),
        vec![
            effect(
                TargetScope::ALLIES,
                "stat:physical_attack",
                Comparator::Eq,
                30.0,
            ),
            effect(
                TargetScope::ALLIES,
                "stat:strategy_attack",
                Comparator::Eq,
                30.0,
            ),
            effect(TargetScope::ALLIES, ATTACK, Comparator::Eq, 30.0),
        ],
    );
    assert_eq!(matched(&q, std::slice::from_ref(&nezuko)), ["nezuko"]);
    // Contributions to another target never reach it through the generic stat either.
    let q = effects_query(
        Some("BASE"),
        vec![effect(
            TargetScope::SELF,
            "stat:physical_attack",
            Comparator::Gte,
            1.0,
        )],
    );
    assert!(matched(&q, &[nezuko]).is_empty());
}

#[test]
fn compatible_contributions_to_one_target_are_summed_with_their_origin() {
    let mut jigen = ninja("jigen");
    let mut second = jigen
        .talent
        .effects
        .iter()
        .find(|e| e.id.0 == "effect:jigen:allies_core")
        .unwrap()
        .clone();
    second.id = "effect:jigen:allies_extra".into();
    jigen.talent.effects.push(second);
    let q = effects_query(
        Some("BASE"),
        vec![effect(
            TargetScope::ALLIES,
            "stat:speed",
            Comparator::Eq,
            232.0,
        )],
    );
    let outcome = &run(&q, &[jigen])[0];
    assert!(outcome.matched);
    let parts = &outcome.stages[0].effects[0].parts;
    assert_eq!(parts.len(), 2);
    assert!(parts.iter().all(|p| p.ability == NinjaAbility::Talent));
}

// ---- Awakenings --------------------------------------------------------------------------------

#[test]
fn awakening_resolution_replaces_a_group_and_is_never_double_counted() {
    let natsu = vec![ninja("natsu")];
    let at = |stage: &str, comparator, value| {
        matched(
            &effects_query(
                Some(stage),
                vec![effect(TargetScope::ENEMIES, ATTACK, comparator, value)],
            ),
            &natsu,
        )
    };
    assert!(at("BASE", Comparator::Lte, -1.0).is_empty());
    assert_eq!(at("AW1", Comparator::Eq, -12.0), ["natsu"]);
    // AW2 REPLACES the AW1 group: -30, not -42.
    assert_eq!(at("AW2", Comparator::Eq, -30.0), ["natsu"]);
    assert!(at("AW2", Comparator::Eq, -42.0).is_empty());
}

#[test]
fn without_a_stage_every_awakening_is_evaluated_on_its_own() {
    let natsu = vec![ninja("natsu")];
    let q = effects_query(
        None,
        vec![effect(TargetScope::ENEMIES, ATTACK, Comparator::Lte, -30.0)],
    );
    let outcome = &run(&q, &natsu)[0];
    assert_eq!(outcome.stages.len(), 3, "BASE, AW1 and AW2");
    assert_eq!(stages_of(outcome), ["AW2"]);
    assert_eq!(outcome.stages[1].effects[0].calculated, Some(-12.0));
}

#[test]
fn a_stage_a_ninja_lacks_matches_nothing_and_a_bad_label_is_an_error() {
    let jigen = vec![ninja("jigen")];
    let q = effects_query(
        Some("AW2"),
        vec![effect(TargetScope::SELF, CC, Comparator::Gte, 1.0)],
    );
    let outcome = &run(&q, &jigen)[0];
    assert!(outcome.stages.is_empty() && !outcome.matched);
    let bad = effects_query(
        Some("XX"),
        vec![effect(TargetScope::SELF, CC, Comparator::Gte, 1.0)],
    );
    let refs: Vec<&NinjaDefinition> = jigen.iter().collect();
    assert!(semantic_filter_ninjas(&bad, &refs, &stats()).is_err());
}

// ---- What counts as static ---------------------------------------------------------------------

#[test]
fn a_target_the_filter_cannot_express_is_reported_and_never_matches_a_broader_one() {
    let jigen = vec![ninja("jigen")];
    // AW1 gives one specific Ninja +20% avoid_injury: not "all allies".
    let q = effects_query(
        Some("AW1"),
        vec![effect(
            TargetScope::ALLIES,
            "stat:avoid_injury",
            Comparator::Gte,
            20.0,
        )],
    );
    let outcome = &run(&q, &jigen)[0];
    assert!(!outcome.matched);
    assert_eq!(outcome.stages[0].unexpressed_effects, 1);
}

#[test]
fn ranked_selections_are_not_static() {
    // Nezuko's +25% final damage goes to the ally with the highest damage.
    let q = effects_query(
        Some("BASE"),
        vec![effect(
            TargetScope::ALLIES,
            "stat:final_damage",
            Comparator::Gte,
            25.0,
        )],
    );
    assert_eq!(matched(&q, &all()), ["jigen"]);
}

#[test]
fn triggers_chance_timing_lifetime_and_conditions_are_never_counted() {
    type Mutate = fn(&mut Effect);
    let cases: [(&str, Mutate); 7] = [
        ("trigger", |e| e.trigger = "ON_ATTACKED".into()),
        ("chance", |e| e.chance = Some(50.0)),
        ("timing", |e| e.resolution_timing = "END_OF_TURN".into()),
        ("lifetime", |e| {
            e.lifetime = Lifetime::Timed { duration_rounds: 2 }
        }),
        ("condition", |e| {
            e.conditions = vec![serde_json::from_value(json!({"type": "COMPARE_STAT"})).unwrap()]
        }),
        ("quantity", |e| e.target.quantity = Some(1)),
        ("support", |e| {
            e.calculation_support = CalculationSupport::None
        }),
    ];
    for (name, mutate) in cases {
        let mut jigen = ninja("jigen");
        let e = jigen
            .talent
            .effects
            .iter_mut()
            .find(|e| e.id.0 == "effect:jigen:resistances")
            .unwrap();
        mutate(e);
        let q = effects_query(
            Some("BASE"),
            vec![effect(TargetScope::SELF, CC, Comparator::Gte, 55.0)],
        );
        assert!(
            matched(&q, &[jigen]).is_empty(),
            "{name} must exclude the effect"
        );
    }
    // The untouched effect does match.
    let q = effects_query(
        Some("BASE"),
        vec![effect(TargetScope::SELF, CC, Comparator::Gte, 55.0)],
    );
    assert_eq!(matched(&q, &[ninja("jigen")]), ["jigen"]);
}

#[test]
fn skills_and_the_normal_attack_are_not_static() {
    let mut jigen = ninja("jigen");
    let mut leaked = jigen.talent.effects[0].clone();
    leaked.id = "effect:jigen:skill_leak".into();
    leaked.actions = vec![
        serde_json::from_value(json!({
            "type": "MODIFY_STAT", "stat_id": "stat:crit_rate",
            "operation": "ADD_PERCENT_POINTS", "value": 99, "stacking_rule": "ADDITIVE"
        }))
        .unwrap(),
    ];
    jigen.skills[0].effects.push(leaked);
    let q = effects_query(
        None,
        vec![effect(
            TargetScope::SELF,
            "stat:crit_rate",
            Comparator::Gte,
            1.0,
        )],
    );
    assert!(matched(&q, &[jigen]).is_empty());
}

#[test]
fn non_additive_contributions_are_not_queryable() {
    let mut jigen = ninja("jigen");
    let e = jigen
        .talent
        .effects
        .iter_mut()
        .find(|e| e.id.0 == "effect:jigen:resistances")
        .unwrap();
    for action in &mut e.actions {
        if let EffectAction::ModifyStat { stacking_rule, .. } = action {
            *stacking_rule = Some("HIGHEST_ONLY".into());
        }
    }
    let q = effects_query(
        Some("BASE"),
        vec![effect(TargetScope::SELF, CC, Comparator::Gte, 55.0)],
    );
    assert!(matched(&q, &[jigen]).is_empty());
}

// ---- Own stats ---------------------------------------------------------------------------------

#[test]
fn registered_attributes_and_growth_are_compared_as_recorded() {
    let ninjas = all();
    let power = |comparator, value| NinjaSemanticQuery {
        immunities: vec![],
        stage: None,
        match_mode: MatchMode::All,
        attributes: vec![attribute(
            AttributeFamily::Power,
            AttributeMeasure::Value,
            comparator,
            value,
        )],
        effects: vec![],
    };
    assert_eq!(
        matched(&power(Comparator::Gte, 450_000.0), &ninjas),
        ["shodai"]
    );
    assert_eq!(
        matched(&power(Comparator::Lt, 410_000.0), &ninjas),
        ["natsu"]
    );
    let growth = NinjaSemanticQuery {
        immunities: vec![],
        stage: None,
        match_mode: MatchMode::All,
        attributes: vec![attribute(
            AttributeFamily::Force,
            AttributeMeasure::Growth,
            Comparator::Gte,
            42.0,
        )],
        effects: vec![],
    };
    assert_eq!(matched(&growth, &ninjas), ["shodai", "jigen"]);
    // An attribute-only query has no awakening stages to report.
    assert!(run(&growth, &ninjas).iter().all(|o| o.stages.is_empty()));
}

#[test]
fn a_ninja_without_registered_attributes_never_matches_an_attribute_criterion() {
    let mut shodai = ninja("shodai");
    shodai.base_attributes = None;
    let q = NinjaSemanticQuery {
        immunities: vec![],
        stage: None,
        match_mode: MatchMode::All,
        attributes: vec![attribute(
            AttributeFamily::Force,
            AttributeMeasure::Value,
            Comparator::Gte,
            0.0,
        )],
        effects: vec![],
    };
    let outcome = &run(&q, &[shodai])[0];
    assert!(!outcome.matched);
    assert_eq!(outcome.attributes[0].recorded, None);
}

// ---- Combining criteria --------------------------------------------------------------------------

#[test]
fn all_and_any_combine_attributes_and_effects() {
    let ninjas = all();
    let mut q = NinjaSemanticQuery {
        immunities: vec![],
        stage: Some(Stage("BASE".into())),
        match_mode: MatchMode::All,
        attributes: vec![attribute(
            AttributeFamily::Power,
            AttributeMeasure::Value,
            Comparator::Gte,
            450_000.0,
        )],
        effects: vec![effect(TargetScope::SELF, CC, Comparator::Gte, 50.0)],
    };
    assert_eq!(matched(&q, &ninjas), ["shodai"]);
    q.match_mode = MatchMode::Any;
    assert_eq!(matched(&q, &ninjas), ["shodai", "jigen"]);
    // Several effect criteria in one awakening: each is a different target.
    let both = effects_query(
        Some("BASE"),
        vec![
            effect(TargetScope::SELF, CC, Comparator::Gte, 50.0),
            effect(TargetScope::ENEMIES, ATTACK, Comparator::Lte, -30.0),
        ],
    );
    assert_eq!(matched(&both, &ninjas), ["shodai", "jigen"]);
}

#[test]
fn all_requires_the_criteria_to_hold_in_the_same_awakening() {
    // Natsu: enemy attack -30 only at AW2; the ally control resistance is there at every stage.
    let natsu = vec![ninja("natsu")];
    let q = effects_query(
        None,
        vec![
            effect(TargetScope::ENEMIES, ATTACK, Comparator::Lte, -30.0),
            effect(TargetScope::ALLIES, CC, Comparator::Gte, 25.0),
        ],
    );
    assert_eq!(stages_of(&run(&q, &natsu)[0]), ["AW2"]);
    // -12 (AW1) and -30 (AW2) never combine into a match of AW1 for "<= -30".
    let q = effects_query(
        Some("AW1"),
        vec![effect(TargetScope::ENEMIES, ATTACK, Comparator::Lte, -30.0)],
    );
    assert!(matched(&q, &natsu).is_empty());
}

// ---- Validation and robustness ---------------------------------------------------------------------

#[test]
fn invalid_queries_are_rejected() {
    let ninjas = all();
    let refs: Vec<&NinjaDefinition> = ninjas.iter().collect();
    let check = |q: &NinjaSemanticQuery| semantic_filter_ninjas(q, &refs, &stats());
    assert!(
        check(&effects_query(None, vec![])).is_err(),
        "needs a criterion"
    );
    assert!(
        check(&effects_query(
            None,
            vec![effect(TargetScope::SELF, CC, Comparator::Gte, f64::NAN)]
        ))
        .is_err()
    );
    let nature_on_enemies = TargetScope {
        gender: None,
        opponent: None,
        side: Side::Enemy,
        nature: Some(Nature::Fire),
    };
    assert!(
        check(&effects_query(
            None,
            vec![effect(nature_on_enemies, CC, Comparator::Gte, 1.0)]
        ))
        .is_err()
    );
    assert!(
        check(&effects_query(
            None,
            vec![effect(
                TargetScope::SELF,
                "stat:nonsense",
                Comparator::Gte,
                1.0
            )]
        ))
        .is_err()
    );
    // A real stat that no Ninja gives statically is a valid query with no match.
    let q = effects_query(
        None,
        vec![effect(
            TargetScope::SELF,
            "stat:crit_rate",
            Comparator::Gte,
            1.0,
        )],
    );
    assert!(check(&q).unwrap().iter().all(|o| !o.matched));
}

#[test]
fn a_ninja_with_unknown_awakening_labels_is_reported_and_only_fails_effect_queries() {
    let mut odd = ninja("shodai");
    odd.talent_awakenings[0].stage = Stage("MYTHIC".into());
    let effects = effects_query(
        None,
        vec![effect(TargetScope::SELF, CC, Comparator::Gte, 50.0)],
    );
    let outcomes = run(&effects, &[odd.clone(), ninja("jigen")]);
    assert!(!outcomes[0].evaluable && !outcomes[0].matched);
    assert!(outcomes[1].matched);
    let attributes = NinjaSemanticQuery {
        immunities: vec![],
        stage: None,
        match_mode: MatchMode::All,
        attributes: vec![attribute(
            AttributeFamily::Power,
            AttributeMeasure::Value,
            Comparator::Gte,
            450_000.0,
        )],
        effects: vec![],
    };
    assert!(run(&attributes, &[odd])[0].matched);
}

#[test]
fn query_shape_is_strict_and_stable() {
    let q: NinjaSemanticQuery = serde_json::from_value(json!({
        "stage": null, "match_mode": "ANY",
        "attributes": [{"attribute": "FORCE", "measure": "GROWTH", "comparator": "GTE", "value": 1.5}],
        "effects": [{"target": {"side": "ALLY", "nature": "FIRE"}, "stat_id": "stat:attack",
                     "kind": null, "comparator": "LTE", "value": -1.0}]
    }))
    .unwrap();
    assert_eq!(q.effects[0].target, TargetScope::allies_of(Nature::Fire));
    assert_eq!(q.effects[0].target.id(), "ALLY:FIRE");
    assert!(
        serde_json::from_value::<NinjaSemanticQuery>(json!({
            "match_mode": "ALL", "effects": [], "flag": true
        }))
        .is_err()
    );
    assert!(
        serde_json::from_value::<EffectCriterion>(json!({
            "target": {"side": "SELF", "isSelf": true}, "stat_id": "stat:attack",
            "comparator": "GTE", "value": 1
        }))
        .is_err()
    );
}

// ---- The catalogue the drawer offers -----------------------------------------------------------------

#[test]
fn the_offered_targets_are_exactly_those_the_static_data_reaches() {
    let ninjas = all();
    let refs: Vec<&NinjaDefinition> = ninjas.iter().collect();
    let catalogue = ninja_filter_catalogue(&refs);
    let ids: Vec<String> = catalogue.targets.iter().map(|(t, _)| t.id()).collect();
    assert_eq!(
        ids,
        [
            "ALLY",
            "ALLY:EARTH",
            "ALLY:FIRE",
            "ALLY:THUNDER",
            "ALLY:WATER",
            "ALLY:WIND",
            "ENEMY",
            "SELF"
        ]
    );
    let stages: Vec<&str> = catalogue.stages.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(stages, ["BASE", "AW1", "AW2", "AW3"]);
    let enemy = &catalogue
        .targets
        .iter()
        .find(|(t, _)| t.id() == "ENEMY")
        .unwrap()
        .1;
    assert!(enemy.contains(&StatId("stat:attack".into())));
    assert!(!enemy.contains(&StatId("stat:control_resistance".into())));
    // Every offered stat has exactly one contribution type in this pack.
    assert!(catalogue.kinds.values().all(|k| k.len() == 1));
}

#[test]
fn target_scopes_are_derived_from_the_structured_selector() {
    let base: TargetSelector = serde_json::from_value(json!({
        "side": "ALLY", "selection": "ALL", "include_self": true
    }))
    .unwrap();
    assert_eq!(static_target_scopes(&base), Some(vec![TargetScope::ALLIES]));
    let with = |patch: serde_json::Value| {
        let mut v = json!({"side": "ALLY", "selection": "ALL", "include_self": true});
        for (k, val) in patch.as_object().unwrap() {
            v[k] = val.clone();
        }
        static_target_scopes(&serde_json::from_value(v).unwrap())
    };
    assert_eq!(
        with(json!({"natures": ["WIND", "WATER", "WIND"]})),
        Some(vec![
            TargetScope::allies_of(Nature::Water),
            TargetScope::allies_of(Nature::Wind)
        ])
    );
    assert_eq!(
        with(json!({"include_self": false})),
        None,
        "allies except self"
    );
    assert_eq!(with(json!({"roles": ["SUPPORT"]})), None);
    assert_eq!(with(json!({"combat_types": ["TAIJUTSU"]})), None);
    assert_eq!(with(json!({"character_ids": ["ninja:x"]})), None);
    assert_eq!(with(json!({"character_group_ids": ["group:x"]})), None);
    assert_eq!(with(json!({"is_main_character": true})), None);
    assert_eq!(with(json!({"selection": "HIGHEST", "quantity": 1})), None);
    assert_eq!(
        with(json!({"side": "ENEMY"})),
        Some(vec![TargetScope::ENEMIES])
    );
    assert_eq!(with(json!({"side": "ENEMY", "natures": ["FIRE"]})), None);
    assert_eq!(with(json!({"side": "SELF"})), Some(vec![TargetScope::SELF]));
    assert_eq!(with(json!({"side": "SELF", "natures": ["FIRE"]})), None);
}
