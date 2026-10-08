//! Mechanical invariants on synthetic atoms extracted through the real engine.
use domain::*;
use engine::strategic::*;
use serde_json::{Value, json};

fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/intake/package/stats.json")).unwrap()
}
fn effect(id: &str, target: Value, stat: &str, value: f64) -> Value {
    json!({"id":id,"trigger":"ALWAYS","resolution_timing":"IMMEDIATE",
        "lifetime":{"type":"WHILE_SOURCE_ACTIVE"},"target":target,"conditions":[],
        "calculation_support":"FULL","actions":[{"type":"MODIFY_STAT","stat_id":stat,
        "operation":"ADD_PERCENT_POINTS","value":value,"stacking_rule":"ADDITIVE"}]})
}
fn own() -> Value {
    json!({"side":"SELF","selection":"ALL"})
}
fn team() -> Value {
    json!({"side":"ALLY","selection":"ALL","include_self":true})
}
fn enemy() -> Value {
    json!({"side":"ENEMY","selection":"ALL"})
}
fn ninja(effects: Vec<Value>) -> NinjaDefinition {
    serde_json::from_value(
        json!({"schema_version":"1","id":"ninja:probe","name":"Probe",
        "role":"SUPPORT","gender":"MALE","character_group_ids":["group:probe"],
        "combat_type":"TAIJUTSU","base_attributes":null,"skills":[],"talent_awakenings":[],
        "talent":{"name":"Talent","effects":effects}}),
    )
    .unwrap()
}
fn projector(effects: Vec<Value>) -> NinjaImpactProjector {
    let d = ninja(effects);
    let s = ninja_signals(&d, &Stage::default(), &stats()).unwrap();
    NinjaImpactProjector::new(&d, &s, &stats()).unwrap()
}
fn actor(id: &str, team: &str, role: NinjaRole, nature: Nature) -> Actor {
    Actor {
        actor_id: id.into(),
        team: team.into(),
        character_id: id.into(),
        role,
        nature,
        gender: Some(Gender::Female),
        combat_type: Some(CombatType::Ninjutsu),
        character_group_ids: vec!["group:ally".into()],
        is_main_character: false,
        active: true,
        alive: true,
    }
}
fn request(nature: ImpactNaturePolicy, opponent: Option<Actor>) -> ImpactRequest {
    ImpactRequest {
        recipient: ImpactRecipient::SelfOnly,
        nature,
        opponent,
        tier: Tier::Base,
    }
}
fn fixed(nature: Nature) -> ImpactNaturePolicy {
    ImpactNaturePolicy::Fixed { nature }
}
fn ally(nature: Nature, opponent: Option<Actor>) -> ImpactRequest {
    ImpactRequest {
        recipient: ImpactRecipient::Ally {
            actor: actor("ally", "player", NinjaRole::Assaulter, nature),
        },
        nature: fixed(nature),
        opponent,
        tier: Tier::Base,
    }
}
fn run(p: &NinjaImpactProjector, r: &ImpactRequest) -> ContextImpact {
    p.project(r).unwrap().contexts.remove(0)
}

fn envelope(effects: Vec<Value>) -> GeneralOpponentEnvelope {
    projector(effects)
        .general_envelope(&request(fixed(Nature::None), None))
        .unwrap()
}
fn envelope_value(e: &GeneralOpponentEnvelope) -> &EnvelopeValue {
    e.values
        .iter()
        .find(|v| v.metric == ImpactMetric::DrAirDefensive)
        .unwrap()
}
#[test]
fn opponent_universal_and_exhaustive_role_partition_have_exact_floors() {
    let universal = envelope(vec![effect("all", enemy(), "stat:damage_rate", -35.)]);
    assert_eq!(envelope_value(&universal).general_floor, 35.);
    let effects = [("VANGUARD", 30.), ("ASSAULTER", 30.), ("SUPPORT", 40.)]
        .into_iter()
        .map(|(r, n)| {
            effect(
                r,
                json!({"side":"ENEMY","selection":"ALL","roles":[r]}),
                "stat:damage_rate",
                -n,
            )
        })
        .collect();
    let e = envelope(effects);
    let v = envelope_value(&e);
    assert_eq!((v.general_floor, v.matchup_max), (30., 40.));
    assert_eq!(e.universe.logical_contexts, 3);
    assert_eq!(
        e.scenarios[v.maximum_scenarios[0]]
            .impact
            .context
            .opponent
            .as_ref()
            .unwrap()
            .role,
        NinjaRole::Support
    );
}
#[test]
fn opponent_partial_nature_never_becomes_general_or_combines_incompatible_natures() {
    let fire = json!({"side":"ENEMY","selection":"ALL","natures":["FIRE"]});
    let wind = json!({"side":"ENEMY","selection":"ALL","natures":["WIND"]});
    let e = envelope(vec![
        effect("fire", fire.clone(), "stat:damage_rate", -50.),
        effect("wind", wind, "stat:damage_rate", -30.),
    ]);
    assert_eq!(
        (
            envelope_value(&e).general_floor,
            envelope_value(&e).matchup_max
        ),
        (0., 50.)
    );
    assert!(
        e.scenarios
            .iter()
            .all(|s| s.impact.mitigation.dr_air.value <= 50.)
    );
    let e = envelope(vec![
        effect("all", enemy(), "stat:damage_rate", -20.),
        effect("fire", fire, "stat:damage_rate", -30.),
    ]);
    assert_eq!(
        (
            envelope_value(&e).general_floor,
            envelope_value(&e).matchup_max
        ),
        (20., 50.)
    );
}
#[test]
fn opponent_gender_groups_identity_main_and_coverage_gaps_are_not_universal() {
    for selector in [
        json!({"genders":["MALE"]}),
        json!({"character_group_ids":["group:a"]}),
        json!({"character_ids":["ninja:only"]}),
        json!({"is_main_character":true}),
        json!({"roles":["VANGUARD","ASSAULTER"]}),
    ] {
        let mut target = enemy();
        for (k, v) in selector.as_object().unwrap() {
            target[k] = v.clone();
        }
        let e = envelope(vec![effect("limited", target, "stat:damage_rate", -30.)]);
        assert_eq!(
            (
                envelope_value(&e).general_floor,
                envelope_value(&e).matchup_max
            ),
            (0., 30.)
        );
    }
    let e = envelope(vec![
        effect(
            "male",
            json!({"side":"ENEMY","selection":"ALL","genders":["MALE"]}),
            "stat:damage_rate",
            -30.,
        ),
        effect(
            "female",
            json!({"side":"ENEMY","selection":"ALL","genders":["FEMALE"]}),
            "stat:damage_rate",
            -30.,
        ),
    ]);
    // Unspecified gender is allowed by Actor. Two named genders alone do not certify all Actors.
    assert_eq!(envelope_value(&e).general_floor, 0.);
}
#[test]
fn opponent_envelope_keeps_debits_operations_and_full_provenance() {
    let e = envelope(vec![
        effect("all", enemy(), "stat:damage_rate", -35.),
        effect(
            "fire-debit",
            json!({"side":"ENEMY","selection":"ALL","natures":["FIRE"]}),
            "stat:damage_rate",
            15.,
        ),
    ]);
    let v = envelope_value(&e);
    assert_eq!((v.general_floor, v.matchup_max), (20., 35.));
    let c = &e.scenarios[v.floor_scenarios[0]].impact;
    assert!(
        c.mitigation
            .dr_air
            .parts
            .iter()
            .any(|p| p.signed_shift == -15. && p.atom.provenance.effect_id.0 == "fire-debit")
    );
    let mut unsupported = effect("multiply", enemy(), "stat:damage_rate", -50.);
    unsupported["actions"][0]["operation"] = json!("MULTIPLY_CURRENT");
    let e = envelope(vec![unsupported]);
    assert_eq!(envelope_value(&e).general_floor, 0.);
    assert!(!e.scenarios[0].impact.excluded.is_empty());
}
#[test]
fn general_envelope_refuses_optimizing_nature_inside_enemy_minimum() {
    assert!(
        projector(vec![])
            .general_envelope(&request(ImpactNaturePolicy::BestCompatible, None))
            .is_err()
    );
}

#[test]
fn dr_air_and_final_damage_keep_signed_breakdown_in_one_context() {
    let p = projector(vec![
        effect("air", team(), "stat:avoid_injury", 40.),
        effect("dr-down", enemy(), "stat:damage_rate", -30.),
        effect("dr", team(), "stat:damage_rate", 20.),
        effect("air-down", enemy(), "stat:avoid_injury", -15.),
        effect("fdr", team(), "stat:final_damage_reduction", 25.),
        effect("fd-down", enemy(), "stat:final_damage", -5.),
        effect("fd", team(), "stat:final_damage", 20.),
        effect("fdr-down", enemy(), "stat:final_damage_reduction", -10.),
    ]);
    let c = run(&p, &ally(Nature::Fire, None));
    assert_eq!(c.mitigation.dr_air.value, 70.);
    assert_eq!(c.amplification.dr_air.value, 35.);
    assert_eq!(c.mitigation.final_damage.value, 30.);
    assert_eq!(c.amplification.final_damage.value, 30.);
    assert_eq!(
        c.mitigation
            .dr_air
            .parts
            .iter()
            .map(|p| p.signed_shift)
            .collect::<Vec<_>>(),
        vec![40., 30.]
    );
    assert_eq!(c.mitigation.dr_air.parts[1].atom.value, Some(-30.));
    assert_eq!(
        c.mitigation.dr_air.parts[1].atom.provenance.effect_id.0,
        "dr-down"
    );
    assert_eq!(
        c.mitigation.dr_air.parts[1].atom.recipients.selector.side,
        Side::Enemy
    );
    assert!(matches!(
        c.amplification.final_damage.parts[1].restrictions[0],
        NominalRestriction::StatFloorZero { enemy: true, .. }
    ));
}

#[test]
fn mutually_exclusive_natures_have_separate_witnesses_and_no_union_maximum() {
    let p = projector(vec![
        effect(
            "fire-air",
            json!({"side":"ALLY","selection":"ALL","include_self":true,"natures":["FIRE"]}),
            "stat:avoid_injury",
            40.,
        ),
        effect(
            "water-air",
            json!({"side":"ALLY","selection":"ALL","include_self":true,"natures":["WATER"]}),
            "stat:avoid_injury",
            60.,
        ),
        effect(
            "fire-cc",
            json!({"side":"ALLY","selection":"ALL","include_self":true,"natures":["FIRE"]}),
            "stat:control_resistance",
            70.,
        ),
    ]);
    let x = p
        .project(&request(ImpactNaturePolicy::BestCompatible, None))
        .unwrap();
    assert_eq!(x.contexts.len(), 6);
    let best = x.best_for(ImpactMetric::DrAirDefensive);
    assert_eq!(best.value, 60.);
    assert_eq!(best.natures, vec![Nature::Water]);
    assert_eq!(
        x.best_for(ImpactMetric::AntiControl).natures,
        vec![Nature::Fire]
    );
    assert!(
        !x.contexts
            .iter()
            .any(|c| c.mitigation.dr_air.value >= 60. && c.anti_control.value >= 70.)
    );
    let real = run(&p, &request(fixed(Nature::Fire), None));
    assert_eq!(real.mitigation.dr_air.value, 40.);
    assert_eq!(real.anti_control.value, 70.);
}

#[test]
fn recipient_and_enemy_role_gender_group_character_and_combat_selectors_are_resolved() {
    let target = json!({"side":"ALLY","selection":"ALL","include_self":true,"roles":["ASSAULTER"],
        "genders":["FEMALE"],"natures":["EARTH"],"character_group_ids":["group:ally"],
        "character_ids":["ally"],"combat_types":["NINJUTSU"],"is_main_character":false});
    let et = json!({"side":"ENEMY","selection":"ALL","roles":["VANGUARD"],"genders":["FEMALE"],
        "natures":["FIRE"],"character_group_ids":["group:ally"],"character_ids":["foe"],"combat_types":["NINJUTSU"]});
    let p = projector(vec![
        effect("qualified", target, "stat:avoid_injury", 40.),
        effect("suppression", et, "stat:damage_rate", -30.),
    ]);
    let foe = actor("foe", "enemy", NinjaRole::Vanguard, Nature::Fire);
    let r = ally(Nature::Earth, Some(foe));
    assert_eq!(run(&p, &r).mitigation.dr_air.value, 70.);
    for change in ["role", "gender", "group", "character", "combat", "main"] {
        let mut bad = r.clone();
        if let ImpactRecipient::Ally { actor: a } = &mut bad.recipient {
            match change {
                "role" => a.role = NinjaRole::Support,
                "gender" => a.gender = None,
                "group" => a.character_group_ids.clear(),
                "character" => a.character_id = "other".into(),
                "combat" => a.combat_type = None,
                "main" => a.is_main_character = true,
                _ => unreachable!(),
            }
        }
        assert_eq!(run(&p, &bad).mitigation.dr_air.value, 30., "{change}");
    }
    let mut wrong = r.clone();
    wrong.opponent.as_mut().unwrap().nature = Nature::Wind;
    assert_eq!(run(&p, &wrong).mitigation.dr_air.value, 40.);
    let mut missing = r;
    missing.opponent = None;
    let c = run(&p, &missing);
    assert_eq!(c.mitigation.dr_air.value, 40.);
    assert!(
        c.excluded
            .iter()
            .any(|e| e.reason == ImpactExclusionReason::OpponentContextRequired)
    );
    assert_eq!(
        run(&p, &request(fixed(Nature::Earth), None))
            .mitigation
            .dr_air
            .value,
        0.
    );
}

#[test]
fn include_self_never_overrides_role_or_identity_and_main_is_not_invented() {
    let p = projector(vec![
        effect(
            "role",
            json!({"side":"ALLY","selection":"ALL","include_self":true,"roles":["ASSAULTER"]}),
            "stat:final_damage_reduction",
            30.,
        ),
        effect(
            "group",
            json!({"side":"ALLY","selection":"ALL","include_self":true,"character_group_ids":["group:probe"]}),
            "stat:hp",
            40.,
        ),
        effect(
            "main",
            json!({"side":"ALLY","selection":"ALL","include_self":true,"is_main_character":true}),
            "stat:avoid_injury",
            99.,
        ),
    ]);
    let c = run(&p, &request(fixed(Nature::None), None));
    assert_eq!(c.mitigation.final_damage.value, 0.);
    assert_eq!(c.survivability.hp.value, 40.);
    assert_eq!(c.mitigation.dr_air.value, 0.);
    assert!(!c.context.recipient.is_main_character);
}

#[test]
fn availability_static_formation_and_potential_never_sum_event_or_conditional() {
    let mut event = effect("event", own(), "stat:avoid_injury", 100.);
    event["trigger"] = json!("ON_SKILL");
    let mut chance = effect("chance", own(), "stat:avoid_injury", 200.);
    chance["chance"] = json!(50);
    let mut random = effect(
        "random",
        json!({"side":"ALLY","selection":"RANDOM","include_self":true}),
        "stat:avoid_injury",
        300.,
    );
    random["target"]["quantity"] = json!(1);
    let p = projector(vec![
        effect("static", own(), "stat:avoid_injury", 20.),
        effect(
            "formation",
            json!({"side":"ALLY","selection":"ALL","include_self":true,"natures":["FIRE"]}),
            "stat:avoid_injury",
            30.,
        ),
        event,
        chance,
        random,
    ]);
    let mut r = request(fixed(Nature::Fire), None);
    assert_eq!(run(&p, &r).mitigation.dr_air.value, 50.);
    r.tier = Tier::Guaranteed;
    assert_eq!(run(&p, &r).mitigation.dr_air.value, 20.);
    r.tier = Tier::Potential;
    let c = run(&p, &r);
    assert_eq!(c.mitigation.dr_air.value, 50.);
    assert_eq!(
        c.excluded
            .iter()
            .filter(|e| e.reason == ImpactExclusionReason::NotSimultaneous)
            .count(),
        3
    );
}

#[test]
fn signed_reduce_operations_and_debits_survive_and_multipliers_are_excluded() {
    let mut reduce = effect("reduce", enemy(), "stat:damage_rate", 30.);
    reduce["actions"][0]["operation"] = json!("REDUCE_PERCENT_POINTS");
    let mut mult = effect("mult", own(), "stat:avoid_injury", 1.5);
    mult["actions"][0]["operation"] = json!("MULTIPLY_CURRENT");
    let mut flat = effect("flat", own(), "stat:avoid_injury", 100.);
    flat["actions"][0]["operation"] = json!("ADD_FLAT");
    let p = projector(vec![
        effect("air", own(), "stat:avoid_injury", 75.),
        effect("cost", own(), "stat:avoid_injury", -15.),
        reduce,
        mult,
        flat,
        effect("hp", own(), "stat:hp", 60.),
        effect("hp-aura", team(), "stat:hp", 50.),
        effect("hp-cost", own(), "stat:hp", -25.),
    ]);
    let c = run(&p, &request(fixed(Nature::None), None));
    assert_eq!(c.mitigation.dr_air.value, 90.);
    assert_eq!(c.survivability.hp.value, 85.);
    assert_eq!(c.mitigation.dr_air.parts[2].signed_shift, 30.);
    assert_eq!(c.survivability.hp.parts[2].signed_shift, -25.);
    assert_eq!(
        c.survivability.hp.basis,
        ImpactValueBasis::KitHpPercentPoints
    );
    assert_eq!(
        c.excluded
            .iter()
            .filter(|e| matches!(
                e.reason,
                ImpactExclusionReason::UnsupportedAtom
                    | ImpactExclusionReason::UnsupportedOperation
            ))
            .count(),
        2
    );
}

#[test]
fn attack_defense_is_a_vector_and_counters_and_hp_cannot_lift_mitigation() {
    let mut immunity = effect("immunity", own(), "stat:hp", 0.);
    immunity["actions"] = json!([{"type":"ADD_IMMUNITY","mechanic_id":"mechanic:stun"}]);
    let p = projector(vec![
        effect("def", own(), "stat:physical_defense", 50.),
        effect("atk-down", enemy(), "stat:attack", -35.),
        effect("rid", own(), "stat:resistance_to_ignore_defense", 30.),
        effect("reflect", own(), "stat:reflect_resistance", 150.),
        effect("pierce", own(), "stat:penetration_damage_resistance", 40.),
        effect("hp", own(), "stat:hp", 500.),
        immunity,
    ]);
    let c = run(&p, &request(fixed(Nature::None), None));
    assert_eq!(c.attack_defense.components.len(), 2);
    assert_eq!(c.mitigation.dr_air.value, 0.);
    assert_eq!(c.mitigation.final_damage.value, 0.);
    assert_eq!(c.anti_control.value, 0.);
    assert_eq!(c.survivability.hp.value, 500.);
    assert_eq!(c.robustness.len(), 4);
    assert!(
        c.robustness
            .iter()
            .any(|r| r.association == RobustnessAssociation::AntiControlCategorical)
    );
    let json = serde_json::to_value(c).unwrap();
    assert!(json["attack_defense"].get("total").is_none());
    assert!(json.get("band").is_none());
}

#[test]
fn duplicate_provenance_is_not_counted_twice_but_distinct_actions_are() {
    let d = ninja(vec![
        effect("first", own(), "stat:avoid_injury", 20.),
        effect("second", team(), "stat:avoid_injury", 30.),
    ]);
    let mut s = ninja_signals(&d, &Stage::default(), &stats()).unwrap();
    s.atoms.push(s.atoms[0].clone());
    let p = NinjaImpactProjector::new(&d, &s, &stats()).unwrap();
    let c = run(&p, &request(fixed(Nature::Fire), None));
    assert_eq!(c.mitigation.dr_air.value, 50.);
    assert_eq!(c.mitigation.dr_air.parts.len(), 2);
    assert_eq!(
        c.excluded.last().unwrap().reason,
        ImpactExclusionReason::DuplicateProvenance
    );
}

#[test]
fn cc_equivalence_requires_certification_and_a_covered_rival_not_population_size() {
    let p = projector(vec![
        effect("own", own(), "stat:control_resistance", 45.),
        effect(
            "aura",
            json!({"side":"ALLY","selection":"ALL","include_self":true,"natures":["FIRE","EARTH","THUNDER"]}),
            "stat:control_resistance",
            25.,
        ),
        effect(
            "cc-down",
            json!({"side":"ENEMY","selection":"ALL","natures":["WIND"]}),
            "stat:control_rate",
            -30.,
        ),
        effect("offensive", enemy(), "stat:control_resistance", -99.),
    ]);
    let r = request(ImpactNaturePolicy::BestCompatible, None);
    let x = p.project(&r).unwrap();
    assert_eq!(x.best_for(ImpactMetric::AntiControl).value, 70.);
    assert_eq!(
        x.best_for(ImpactMetric::AntiControl).natures,
        vec![Nature::Fire, Nature::Earth, Nature::Thunder]
    );
    let mut covered = r;
    covered.opponent = Some(actor("foe", "enemy", NinjaRole::Support, Nature::Wind));
    assert_eq!(
        p.project(&covered)
            .unwrap()
            .best_for(ImpactMetric::AntiControl)
            .value,
        100.
    );
    // Offensive Control (rate gain / enemy resistance loss) is never included.
    assert!(
        run(&p, &covered)
            .excluded
            .iter()
            .any(|e| e.atom.provenance.effect_id.0 == "offensive")
    );
    let group = projector(vec![effect(
        "group-supp",
        json!({"side":"ENEMY","selection":"ALL","character_group_ids":["group:ally"]}),
        "stat:control_rate",
        -30.,
    )]);
    let c = run(&group, &covered);
    assert_eq!(c.anti_control.value, 0.);
    assert!(
        c.excluded
            .iter()
            .any(|e| e.reason == ImpactExclusionReason::DefensiveEquivalenceNotCertified)
    );
}

#[test]
fn fire_and_wind_rival_effects_cannot_be_union_composited_or_conjoined() {
    let p = projector(vec![
        effect(
            "fire",
            json!({"side":"ENEMY","selection":"ALL","natures":["FIRE"]}),
            "stat:damage_rate",
            -40.,
        ),
        effect(
            "wind",
            json!({"side":"ENEMY","selection":"ALL","natures":["WIND"]}),
            "stat:control_rate",
            -30.,
        ),
    ]);
    let fire = actor("foe", "enemy", NinjaRole::Support, Nature::Fire);
    let wind = actor("foe", "enemy", NinjaRole::Support, Nature::Wind);
    let s = p
        .project(&request(fixed(Nature::Fire), Some(fire.clone())))
        .unwrap();
    assert_eq!(s.contexts[0].anti_control.value, 0.);
    let w = p.project(&ally(Nature::Earth, Some(wind))).unwrap();
    assert_eq!(w.contexts[0].mitigation.dr_air.value, 0.);
    assert!(s.self_and_allies(&w, |_| true, |_| true).is_empty());
    let a = p.project(&ally(Nature::Earth, Some(fire))).unwrap();
    assert_eq!(
        s.self_and_allies(
            &a,
            |c| c.mitigation.dr_air.value >= 40.,
            |c| c.mitigation.dr_air.value >= 40.
        ),
        vec![(0, 0)]
    );
}

#[test]
fn cap_and_floor_evidence_is_preserved_without_clamping_unknown_build_totals() {
    let mut capped = effect("cap", own(), "stat:avoid_injury", 100.);
    capped["actions"][0]["cap_policy"] = json!("CAN_EXCEED_CAP");
    let mut st = stats();
    st.stats
        .iter_mut()
        .find(|s| s.id.0 == "stat:avoid_injury")
        .unwrap()
        .normal_cap = Some(90.);
    let d = ninja(vec![capped]);
    let s = ninja_signals(&d, &Stage::default(), &st).unwrap();
    let c = run(
        &NinjaImpactProjector::new(&d, &s, &st).unwrap(),
        &request(fixed(Nature::None), None),
    );
    assert_eq!(c.mitigation.dr_air.value, 100.);
    assert!(
        c.mitigation.dr_air.parts[0]
            .restrictions
            .iter()
            .any(|r| matches!(
                r,
                NominalRestriction::CatalogueCap {
                    normal_cap: 90.,
                    policy: Some(CapPolicy::CanExceedCap),
                    ..
                }
            ))
    );
    assert!(
        c.mitigation.dr_air.parts[0]
            .restrictions
            .iter()
            .any(|r| matches!(r, NominalRestriction::StatFloorZero { enemy: false, .. }))
    );
}

#[test]
fn invalid_self_ally_enemy_and_stage_contexts_are_rejected() {
    let p = projector(vec![]);
    let mut a = ally(Nature::Fire, None);
    if let ImpactRecipient::Ally { actor } = &mut a.recipient {
        actor.character_id = "ninja:probe".into();
    }
    assert!(p.project(&a).is_err());
    let mut e = request(
        fixed(Nature::Fire),
        Some(actor("bad", "player", NinjaRole::Support, Nature::Wind)),
    );
    assert!(p.project(&e).is_err());
    e.opponent = None;
    let mut a = ally(Nature::Fire, None);
    if let ImpactRecipient::Ally { actor } = &mut a.recipient {
        actor.alive = false;
    }
    assert!(p.project(&a).is_err());
    let d = ninja(vec![]);
    let mut s = ninja_signals(&d, &Stage::default(), &stats()).unwrap();
    s.entity.id = "another".into();
    assert!(NinjaImpactProjector::new(&d, &s, &stats()).is_err());
}

#[test]
fn absolute_attack_defense_changes_remain_literal_vector_components() {
    let mut flat = effect("absolute-def", own(), "stat:physical_defense", 500.);
    flat["actions"][0]["operation"] = json!("ADD_FLAT");
    let p = projector(vec![flat, effect("atk-down", enemy(), "stat:attack", -35.)]);
    let c = run(&p, &request(fixed(Nature::None), None));
    assert_eq!(c.attack_defense.components.len(), 2);
    assert!(matches!(
        c.attack_defense.components[0].atom.signal,
        Signal::Stat {
            operation: Operation::AddFlat,
            ..
        }
    ));
    assert_eq!(c.mitigation.dr_air.value, 0.);
    assert!(
        serde_json::to_value(&c.attack_defense)
            .unwrap()
            .get("value")
            .is_none()
    );
}

#[test]
fn contextual_conditions_and_extensions_stay_pending_even_in_potential() {
    let mut conditioned = effect("condition", own(), "stat:avoid_injury", 100.);
    conditioned["conditions"] = json!([{"type":"HP_BELOW","value":50}]);
    let mut extended = effect("extension", own(), "stat:avoid_injury", 200.);
    extended["target"]["future_selector"] = json!(true);
    let mut unsupported = effect("stack", own(), "stat:avoid_injury", 300.);
    unsupported["actions"][0]["stacking_rule"] = json!("REPLACE");
    let p = projector(vec![conditioned, extended, unsupported]);
    let mut r = request(ImpactNaturePolicy::BestCompatible, None);
    r.tier = Tier::Potential;
    let x = p.project(&r).unwrap();
    assert!(x.contexts.iter().all(|c| c.mitigation.dr_air.value == 0.));
    assert!(x.contexts.iter().all(|c| c.excluded.len() == 3));
}
