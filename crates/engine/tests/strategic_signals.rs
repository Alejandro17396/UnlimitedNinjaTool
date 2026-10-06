//! Strategic Signals Engine on controlled synthetic catalogues: extraction (scopes, lenses,
//! availability, stages), aggregation (sums vs alternatives), normalization in context
//! (templates, rare capabilities), specialist vs generalist, tiers and multi-profile queries.
use domain::*;
use engine::strategic::*;
use serde_json::{Value, json};

fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/intake/package/stats.json")).unwrap()
}

/// A static stat effect. `target` is a TargetSelector JSON.
fn effect(id: &str, target: Value, stat: &str, value: f64) -> Value {
    json!({
        "id": id, "trigger": "ALWAYS", "resolution_timing": "IMMEDIATE",
        "lifetime": {"type": "WHILE_SOURCE_ACTIVE"}, "target": target, "conditions": [],
        "chance": null, "calculation_support": "FULL", "source_text": null,
        "actions": [{"type": "MODIFY_STAT", "stat_id": stat, "operation": "ADD_PERCENT_POINTS",
                     "value": value, "stacking_rule": "ADDITIVE", "cap_policy": null}]
    })
}
fn team() -> Value {
    json!({"side": "ALLY", "selection": "ALL", "include_self": true})
}
fn own() -> Value {
    json!({"side": "SELF", "selection": "ALL"})
}
fn enemies() -> Value {
    json!({"side": "ENEMY", "selection": "ALL"})
}
fn ninja_with(id: &str, role: &str, effects: Vec<Value>, awakenings: Value) -> NinjaDefinition {
    serde_json::from_value(json!({
        "schema_version": "1", "id": id, "name": id, "role": role, "combat_type": null,
        "base_attributes": null, "skills": [], "talent_awakenings": awakenings,
        "talent": {"name": "Talent", "effects": effects}
    }))
    .unwrap()
}
fn ninja(id: &str, effects: Vec<Value>) -> NinjaDefinition {
    ninja_with(id, "SUPPORT", effects, json!([]))
}
fn index_of(ninjas: &[NinjaDefinition], config: StrategicConfig) -> StrategicIndex {
    let stats = stats();
    StrategicIndex::build(
        &StrategicCatalogue {
            ninjas: ninjas.iter().collect(),
            equipment: vec![],
            accessories: vec![],
            stats: &stats,
        },
        DiscoveryStage::Max,
        config,
    )
}
fn id(s: &str) -> ContentId {
    s.into()
}
fn base() -> ProfileRequest {
    ProfileRequest::default()
}

/// Twelve ordinary team-tanking Ninjas, ten Ninjas with nothing strategic, and four probes:
/// A = Final Damage Reduction 45 only; B = Defense, Avoid Injury and FDR 40 each;
/// C = the same three at 20; D = Defense and Avoid Injury 40.
fn tanking_catalogue() -> Vec<NinjaDefinition> {
    let values = [
        20.0, 25.0, 30.0, 30.0, 30.0, 30.0, 30.0, 35.0, 35.0, 40.0, 40.0, 40.0,
    ];
    let mut ninjas = vec![];
    for (i, v) in values.iter().enumerate() {
        ninjas.push(ninja(
            &format!("filler:{i}"),
            vec![
                effect(
                    &format!("f{i}:fdr"),
                    team(),
                    "stat:final_damage_reduction",
                    *v,
                ),
                effect(&format!("f{i}:def"), team(), "stat:physical_defense", *v),
                effect(&format!("f{i}:air"), team(), "stat:avoid_injury", *v),
            ],
        ));
    }
    for i in 0..10 {
        ninjas.push(ninja(
            &format!("plain:{i}"),
            vec![effect(&format!("p{i}"), own(), "stat:speed", 86.0)],
        ));
    }
    let three = |name: &str, v: f64| {
        ninja(
            name,
            vec![
                effect(
                    &format!("{name}:fdr"),
                    team(),
                    "stat:final_damage_reduction",
                    v,
                ),
                effect(&format!("{name}:def"), team(), "stat:physical_defense", v),
                effect(&format!("{name}:air"), team(), "stat:avoid_injury", v),
            ],
        )
    };
    ninjas.push(ninja(
        "A",
        vec![effect("A:fdr", team(), "stat:final_damage_reduction", 45.0)],
    ));
    ninjas.push(three("B", 40.0));
    ninjas.push(three("C", 20.0));
    ninjas.push(ninja(
        "D",
        vec![
            effect("D:def", team(), "stat:physical_defense", 40.0),
            effect("D:air", team(), "stat:avoid_injury", 40.0),
        ],
    ));
    ninjas
}

#[test]
fn a_single_strong_axis_is_not_beaten_by_counting_three_weaker_stats() {
    let index = index_of(&tanking_catalogue(), StrategicConfig::default());
    let tanking = |name: &str| {
        index
            .profile(&id(name), &base())
            .unwrap()
            .profile(StrategicProfile::Tanking)
            .clone()
    };
    let a = tanking("A");
    let b = tanking("B");
    let c = tanking("C");
    let d = tanking("D");
    // A: FDR 45 above every other team FDR, 1.5x the median.
    assert_eq!(a.band, Band::VeryHigh);
    assert_eq!(a.shape.as_ref().unwrap().kind, ShapeKind::Specialist);
    assert_eq!(a.peak_axis, Some(Axis::Fdr));
    // B: three axes at the top of their (compressed) populations: High each, generalist, and
    // breadth does not lift it (four strong axes are required).
    assert_eq!(b.band, Band::High);
    assert!(!b.breadth_lift);
    let shape = b.shape.as_ref().unwrap();
    assert_eq!(shape.kind, ShapeKind::Generalist);
    assert_eq!(shape.axes.len(), 3);
    assert!(a.band > b.band, "A must not lose for having fewer stats");
    // C: three weak stats are three weak stats.
    assert_eq!(c.band, Band::Minor);
    assert_eq!(c.shape.as_ref().unwrap().kind, ShapeKind::Peak);
    // D: two strong axes.
    assert_eq!(d.shape.as_ref().unwrap().kind, ShapeKind::Dual);
    // Explanation: B's FDR knows its population, percentile and ratio.
    let fdr = b.axes.iter().find(|x| x.axis == Axis::Fdr).unwrap();
    let best = &fdr.contributions[0];
    assert_eq!(best.value, 40.0);
    assert_eq!(best.normalization.n, 15);
    assert_eq!(best.normalization.population_median, 30.0);
    assert_eq!(best.key.scope.class, ScopeClass::Team);
    match best.normalization.outcome {
        NormalizationOutcome::Scored {
            ratio_to_median,
            band_by_percentile,
            band_by_ratio,
            ..
        } => {
            assert!((ratio_to_median - 4.0 / 3.0).abs() < 1e-9);
            assert_eq!(band_by_percentile, Band::High);
            assert_eq!(band_by_ratio, Band::VeryHigh);
        }
        ref other => panic!("{other:?}"),
    }
}

#[test]
fn breadth_lifts_at_most_one_band_and_its_threshold_is_configurable() {
    let config = StrategicConfig {
        breadth_min_axes: 3,
        ..StrategicConfig::default()
    };
    let index = index_of(&tanking_catalogue(), config);
    let b = index.profile(&id("B"), &base()).unwrap();
    let b = b.profile(StrategicProfile::Tanking);
    assert!(b.breadth_lift);
    assert_eq!(b.peak_band, Band::High);
    assert_eq!(b.band, Band::VeryHigh);
    // Never more than one band, even with a lower requirement.
    let config = StrategicConfig {
        breadth_min_axes: 1,
        ..StrategicConfig::default()
    };
    let index = index_of(&tanking_catalogue(), config);
    let c = index.profile(&id("C"), &base()).unwrap();
    let c = c.profile(StrategicProfile::Tanking);
    // C has no strong axis: nothing to lift.
    assert!(!c.breadth_lift);
    let b = index.profile(&id("B"), &base()).unwrap();
    assert_eq!(b.band(StrategicProfile::Tanking), Band::VeryHigh);
}

#[test]
fn template_values_score_only_their_excess_and_rare_signals_are_capabilities() {
    let mut ninjas: Vec<NinjaDefinition> = (0..20)
        .map(|i| {
            ninja(
                &format!("t:{i}"),
                vec![effect(&format!("t{i}"), own(), "stat:hp", 60.0)],
            )
        })
        .collect();
    ninjas.push(ninja("big", vec![effect("big", own(), "stat:hp", 100.0)]));
    ninjas.push(ninja(
        "shield:a",
        vec![
            effect("sa:hp", own(), "stat:hp", 60.0),
            effect("sa", team(), "stat:physical_defense_shield", 70.0),
        ],
    ));
    ninjas.push(ninja(
        "shield:b",
        vec![
            effect("sb:hp", own(), "stat:hp", 60.0),
            effect("sb", team(), "stat:strategy_defense_shield", 50.0),
        ],
    ));
    let index = index_of(&ninjas, StrategicConfig::default());
    // 22 of 23 Ninjas share HP 60: a template, scored only above it.
    let plain = index.profile(&id("t:0"), &base()).unwrap();
    let plain = plain.profile(StrategicProfile::Tanking);
    assert_eq!(plain.band, Band::None);
    let hp = &plain.axes[0].contributions[0];
    let template = hp.normalization.template.unwrap();
    assert_eq!(template.kind, TemplateKind::Mode);
    assert_eq!(template.baseline, 60.0);
    assert!(matches!(
        hp.normalization.outcome,
        NormalizationOutcome::AtOrBelowTemplate { .. }
    ));
    let big = index.profile(&id("big"), &base()).unwrap();
    assert!(big.band(StrategicProfile::Tanking) > Band::None);
    // Two shield providers: no percentile, a rare capability, the profile is not inflated.
    let shield = index.profile(&id("shield:a"), &base()).unwrap();
    let tanking = shield.profile(StrategicProfile::Tanking);
    assert_eq!(tanking.band, Band::None);
    assert!(tanking.axes.iter().all(|a| a.axis != Axis::Shield));
    let rare = &tanking.rare_capabilities[0];
    assert_eq!(rare.key.axis, Axis::Shield);
    assert_eq!(rare.value, 70.0);
    assert!(rare.normalization.is_rare());
    assert_eq!(rare.normalization.n, 2);
    // Shields act on channels that are still open questions: listed as unverified.
    for channel in &tanking.channels {
        assert_eq!(channel.unverified_axes, vec![Axis::Shield]);
        assert_eq!(channel.band, Band::None);
    }
}

#[test]
fn scopes_keep_their_populations_and_single_targets_are_never_divided() {
    let mut ninjas = tanking_catalogue();
    ninjas.push(ninja(
        "self50",
        vec![effect("s50", own(), "stat:avoid_injury", 50.0)],
    ));
    ninjas.push(ninja(
        "lowest",
        vec![effect(
            "low",
            json!({"side": "ALLY", "selection": "LOWEST", "include_self": true, "quantity": 1,
                   "ranking_key": "CURRENT_HP"}),
            "stat:avoid_injury",
            50.0,
        )],
    ));
    let index = index_of(&ninjas, StrategicConfig::default());
    let own_air = index.profile(&id("self50"), &base()).unwrap();
    let contribution = &own_air.profile(StrategicProfile::Tanking).rare_capabilities[0];
    assert_eq!(contribution.key.scope.class, ScopeClass::SelfOnly);
    // Compared only with own Avoid Injury, never with the team auras.
    assert_eq!(contribution.normalization.n, 1);
    // The ranked single-target selection: conditional, its own population, value 50 as recorded.
    let signals = index.signals(&id("lowest")).unwrap();
    let atom = &signals.atoms[0];
    assert_eq!(atom.recipients.scope.class, ScopeClass::AllySelected);
    assert_eq!(atom.availability.level, AvailabilityLevel::Conditional);
    assert_eq!(
        atom.availability.blocker.as_deref(),
        Some("RANKING_SELECTOR")
    );
    assert_eq!(atom.recipients.selector.selection, Selection::Lowest);
    assert_eq!(atom.recipients.selector.quantity, Some(1));
    assert_eq!(atom.magnitude, Some(50.0));
    // Base reads nothing of it; Potential shows it as a rare capability of 50.
    assert_eq!(
        index
            .profile(&id("lowest"), &base())
            .unwrap()
            .band(StrategicProfile::Tanking),
        Band::None
    );
    let potential = index
        .profile(
            &id("lowest"),
            &ProfileRequest {
                tier: Tier::Potential,
                ..base()
            },
        )
        .unwrap();
    let rare = &potential
        .profile(StrategicProfile::Tanking)
        .rare_capabilities[0];
    assert_eq!(rare.value, 50.0);
    assert_eq!(rare.key.scope.class, ScopeClass::AllySelected);
    for population in index.populations() {
        assert!(
            population.members.iter().all(|(_, v)| *v != 10.0),
            "a single-target value was divided"
        );
    }
}

#[test]
fn same_recipients_add_up_twins_and_disjoint_recipients_do_not() {
    let roles = |role: &str| json!({"side": "ALLY", "selection": "ALL", "include_self": true, "roles": [role]});
    let n = ninja(
        "mix",
        vec![
            effect("talent:air", team(), "stat:avoid_injury", 30.0),
            effect("talent:air2", team(), "stat:avoid_injury", 10.0),
            effect("p:def", team(), "stat:physical_defense", 35.0),
            effect("s:def", team(), "stat:strategy_defense", 35.0),
            effect("v", roles("VANGUARD"), "stat:final_damage_reduction", 20.0),
            effect("a", roles("ASSAULTER"), "stat:final_damage_reduction", 35.0),
            effect("s", roles("SUPPORT"), "stat:final_damage_reduction", 30.0),
        ],
    );
    let index = index_of(&[n], StrategicConfig::default());
    let profile = index.profile(&id("mix"), &base()).unwrap();
    let tanking = profile.profile(StrategicProfile::Tanking);
    let rare = |a: Axis| {
        tanking
            .rare_capabilities
            .iter()
            .find(|c| c.key.axis == a)
            .unwrap()
    };
    // A one-Ninja catalogue: every population is rare, but the values are what matter here.
    let air = rare(Axis::Air);
    assert_eq!(air.value, 40.0);
    assert_eq!(air.variants.len(), 1);
    assert_eq!(air.variants[0].atoms.len(), 2);
    let def = rare(Axis::Def);
    assert_eq!(def.value, 35.0, "Physical and Strategy Defense are twins");
    assert_eq!(def.variants.len(), 2);
    let fdr = rare(Axis::Fdr);
    assert_eq!(
        fdr.value, 35.0,
        "disjoint roles are never summed (20/35/30 is not 85)"
    );
    assert_eq!(fdr.variants.len(), 3);
    assert_eq!(fdr.key.availability, AvailabilityLevel::Formation);
    assert_eq!(fdr.key.scope.qualification, Some(Qualification::Category));
    assert!(tanking.axes.is_empty());
}

#[test]
fn awakenings_are_resolved_never_summed_across_stages() {
    let add = json!([
        {"stage": "AW1", "operations": [{"type": "ADD_EFFECT_GROUP", "group_id": "g1",
            "effects": [effect("aw1", team(), "stat:avoid_injury", 10.0)]}]},
        {"stage": "AW2", "operations": [{"type": "REPLACE_EFFECT_GROUP", "group_id": "g1",
            "effects": [effect("aw2", team(), "stat:avoid_injury", 30.0)]}]},
        {"stage": "AW3", "operations": [{"type": "REMOVE_EFFECT_GROUP", "group_id": "g1"}]}
    ]);
    let n = ninja_with(
        "staged",
        "SUPPORT",
        vec![effect("talent", team(), "stat:avoid_injury", 20.0)],
        add,
    );
    let stats = stats();
    let value_at = |stage: &str| -> f64 {
        let signals = ninja_signals(&n, &Stage(stage.into()), &stats).unwrap();
        let groups = contributions(signals.atoms.iter());
        groups
            .iter()
            .find(|(k, _)| k.axis == Axis::Air)
            .map(|(_, v)| v[0].value)
            .unwrap()
    };
    assert_eq!(value_at("BASE"), 20.0);
    assert_eq!(value_at("AW1"), 30.0);
    // AW2 replaces AW1's group: 20 + 30, never 20 + 10 + 30.
    assert_eq!(value_at("AW2"), 50.0);
    // AW3 removes it.
    assert_eq!(value_at("AW3"), 20.0);
    let signals = ninja_signals(&n, &Stage("AW2".into()), &stats).unwrap();
    assert!(
        signals
            .atoms
            .iter()
            .all(|a| a.provenance.effect_id.0 != "aw1")
    );
    assert_eq!(
        signals.available_stages,
        ["BASE", "AW1", "AW2", "AW3"].map(|s| Stage(s.into()))
    );
    // Discovery evaluates the maximum awakening; another stage is evaluated on request against
    // the same populations.
    let index = index_of(std::slice::from_ref(&n), StrategicConfig::default());
    assert_eq!(index.signals(&n.id).unwrap().stage.0, "AW3");
    let aw2 = ninja_signals(&n, &Stage("AW2".into()), &stats).unwrap();
    let profile = index.evaluate(&aw2, &base());
    assert_eq!(profile.stage.0, "AW2");
    let base_index = StrategicIndex::build(
        &StrategicCatalogue {
            ninjas: vec![&n],
            equipment: vec![],
            accessories: vec![],
            stats: &stats,
        },
        DiscoveryStage::Base,
        StrategicConfig::default(),
    );
    assert_eq!(base_index.signals(&n.id).unwrap().stage.0, "BASE");
}

#[test]
fn lenses_separate_carrier_enabler_and_suppressor() {
    let qualified = |role: &str| json!({"side": "ALLY", "selection": "ALL", "include_self": true, "roles": [role]});
    let n = ninja_with(
        "lens",
        "VANGUARD",
        vec![
            effect("own", own(), "stat:physical_defense", 30.0),
            effect("team", team(), "stat:avoid_injury", 30.0),
            effect(
                "others",
                json!({"side": "ALLY", "selection": "ALL", "include_self": false}),
                "stat:final_damage_reduction",
                30.0,
            ),
            effect("vanguards", qualified("VANGUARD"), "stat:hp", 30.0),
            effect("supports", qualified("SUPPORT"), "stat:hp", 20.0),
            effect("enemy", enemies(), "stat:attack", -30.0),
        ],
        json!([]),
    );
    let stats = stats();
    let signals = ninja_signals(&n, &Stage::default(), &stats).unwrap();
    let lenses = |effect: &str| {
        signals
            .atoms
            .iter()
            .find(|a| a.provenance.effect_id.0 == effect)
            .unwrap()
            .recipients
            .lenses
            .clone()
    };
    assert_eq!(lenses("own"), vec![Lens::Carrier]);
    assert_eq!(lenses("team"), vec![Lens::Carrier, Lens::Enabler]);
    assert_eq!(lenses("others"), vec![Lens::Enabler]);
    // The engine's own selector rule decides whether the Ninja receives a qualified buff.
    assert_eq!(lenses("vanguards"), vec![Lens::Carrier, Lens::Enabler]);
    assert_eq!(lenses("supports"), vec![Lens::Enabler]);
    assert_eq!(lenses("enemy"), vec![Lens::Suppressor]);
    let enemy = signals
        .atoms
        .iter()
        .find(|a| a.provenance.effect_id.0 == "enemy")
        .unwrap();
    assert_eq!(enemy.axis, Axis::EnemyAtkDown);
    assert_eq!(enemy.direction, Direction::Benefit);
    assert_eq!(enemy.value, Some(-30.0));
    assert_eq!(enemy.magnitude, Some(30.0));
    let index = index_of(std::slice::from_ref(&n), StrategicConfig::default());
    let axes_of = |lens: Lens| -> Vec<(Axis, ScopeClass)> {
        let p = index
            .profile(
                &n.id,
                &ProfileRequest {
                    lens: Some(lens),
                    ..base()
                },
            )
            .unwrap();
        let mut axes: Vec<_> = p
            .profile(StrategicProfile::Tanking)
            .rare_capabilities
            .iter()
            .map(|c| (c.key.axis, c.key.scope.class))
            .collect();
        axes.sort();
        axes
    };
    assert_eq!(
        axes_of(Lens::Carrier),
        vec![
            (Axis::Def, ScopeClass::SelfOnly),
            (Axis::Air, ScopeClass::Team),
            (Axis::Hp, ScopeClass::TeamQualified)
        ]
    );
    assert_eq!(
        axes_of(Lens::Enabler),
        vec![
            (Axis::Air, ScopeClass::Team),
            (Axis::Fdr, ScopeClass::TeamExceptSelf),
            (Axis::Hp, ScopeClass::TeamQualified)
        ]
    );
    assert_eq!(
        axes_of(Lens::Suppressor),
        vec![(Axis::EnemyAtkDown, ScopeClass::EnemyTeam)]
    );
}

#[test]
fn tiers_separate_guaranteed_formation_and_potential() {
    let nature =
        json!({"side": "ALLY", "selection": "ALL", "include_self": true, "natures": ["FIRE"]});
    let mut chance = effect("chance", team(), "stat:avoid_injury", 50.0);
    chance["chance"] = json!(30.0);
    let mut event = effect("event", team(), "stat:final_damage_reduction", 40.0);
    event["trigger"] = json!("ON_ATTACKED");
    event["lifetime"] = json!({"type": "TIMED", "duration_rounds": 2});
    let n = ninja(
        "tiers",
        vec![
            effect("static", team(), "stat:physical_defense", 30.0),
            effect("formation", nature, "stat:hp", 30.0),
            chance,
            event,
        ],
    );
    let index = index_of(std::slice::from_ref(&n), StrategicConfig::default());
    let axes = |tier: Tier| -> Vec<(Axis, AvailabilityLevel)> {
        let p = index
            .profile(&n.id, &ProfileRequest { tier, ..base() })
            .unwrap();
        let mut axes: Vec<_> = p
            .profile(StrategicProfile::Tanking)
            .rare_capabilities
            .iter()
            .map(|c| (c.key.axis, c.key.availability))
            .collect();
        axes.sort();
        axes
    };
    use AvailabilityLevel::*;
    assert_eq!(axes(Tier::Guaranteed), vec![(Axis::Def, Static)]);
    assert_eq!(
        axes(Tier::Base),
        vec![(Axis::Def, Static), (Axis::Hp, Formation)]
    );
    assert_eq!(
        axes(Tier::Potential),
        vec![
            (Axis::Def, Static),
            (Axis::Air, Conditional),
            (Axis::Fdr, Event),
            (Axis::Hp, Formation)
        ]
    );
    let guaranteed = index
        .profile(
            &n.id,
            &ProfileRequest {
                tier: Tier::Guaranteed,
                ..base()
            },
        )
        .unwrap();
    assert_eq!(guaranteed.outside_request, 3);
    // The chance effect keeps its chance; it is never promoted to a guaranteed contribution.
    let atom = index
        .signals(&n.id)
        .unwrap()
        .atoms
        .iter()
        .find(|a| a.provenance.effect_id.0 == "chance")
        .unwrap();
    assert_eq!(atom.availability.chance, Some(30.0));
    assert_eq!(atom.availability.blocker.as_deref(), Some("CHANCE"));
}

#[test]
fn tempo_is_secondary_and_control_counts_only_cc_enablement() {
    let n = ninja(
        "cc",
        vec![
            effect("speed", team(), "stat:speed", 100.0),
            effect("rate", team(), "stat:control_rate", 30.0),
            effect("res", enemies(), "stat:control_resistance", -30.0),
            effect("own_res", own(), "stat:control_resistance", 55.0),
            effect("punch", enemies(), "stat:punch_rate", -45.0),
        ],
    );
    let index = index_of(std::slice::from_ref(&n), StrategicConfig::default());
    let p = index.profile(&n.id, &base()).unwrap();
    assert_eq!(p.profiles.len(), 4, "no Tempo profile in v1");
    let control: Vec<Axis> = p
        .profile(StrategicProfile::Control)
        .rare_capabilities
        .iter()
        .map(|c| c.key.axis)
        .collect();
    assert_eq!(control, vec![Axis::CcRate, Axis::EnemyCcResDown]);
    let anti: Vec<Axis> = p
        .profile(StrategicProfile::AntiControl)
        .rare_capabilities
        .iter()
        .map(|c| c.key.axis)
        .collect();
    assert_eq!(anti, vec![Axis::CcRes]);
    let tempo: Vec<Axis> = p.secondary.iter().map(|c| c.key.axis).collect();
    assert_eq!(tempo, vec![Axis::Speed, Axis::EnemyPunchDown]);
    assert!(
        p.secondary
            .iter()
            .all(|c| c.key.axis.role() == AxisRole::Secondary)
    );
}

#[test]
fn queries_are_and_with_a_configurable_threshold_and_a_stable_order() {
    let index = index_of(&tanking_catalogue(), StrategicConfig::default());
    let moderate = index
        .query(&ProfileQuery::new([StrategicProfile::Tanking]))
        .unwrap();
    assert!(!moderate.is_empty());
    assert!(moderate.iter().all(|m| m.bottleneck >= Band::Moderate));
    assert_eq!(moderate[0].entity.id.0, "A");
    for pair in moderate.windows(2) {
        let key = |m: &QueryMatch| (m.bottleneck, m.band_sum, m.peak);
        assert!(key(&pair[0]) >= key(&pair[1]));
    }
    let high = index
        .query(&ProfileQuery::new([StrategicProfile::Tanking]).with_min_band(Band::High))
        .unwrap();
    assert!(high.len() < moderate.len());
    assert!(high.iter().all(|m| m.bottleneck >= Band::High));
    // AND: nobody in this catalogue has Damage, so Tanking + Damage matches nothing.
    let both = index
        .query(&ProfileQuery::new([
            StrategicProfile::Tanking,
            StrategicProfile::Damage,
        ]))
        .unwrap();
    assert!(both.is_empty());
    assert!(index.query(&ProfileQuery::new([])).is_err());
    assert!(
        index
            .query(&ProfileQuery::new([StrategicProfile::Tanking]).with_min_band(Band::None))
            .is_err()
    );
    // Deterministic.
    let again = index
        .query(&ProfileQuery::new([StrategicProfile::Tanking]))
        .unwrap();
    assert_eq!(
        serde_json::to_string(&moderate).unwrap(),
        serde_json::to_string(&again).unwrap()
    );
}

#[test]
fn statuses_carry_their_stats_and_cc_application_stays_a_capability() {
    let apply = |id: &str, status: &str, magnitude: Value| {
        json!({
            "id": id, "trigger": "ON_SKILL", "resolution_timing": "IMMEDIATE",
            "lifetime": {"type": "TIMED", "duration_rounds": 2}, "target": enemies(),
            "conditions": [], "chance": null, "calculation_support": "FULL", "source_text": null,
            "actions": [{"type": "APPLY_STATUS", "status_id": status, "duration_rounds": 2,
                         "magnitude": magnitude}]
        })
    };
    let n = ninja(
        "statuses",
        vec![
            apply("armor", "status:armor_break", json!(30.0)),
            apply("seal", "status:seal", Value::Null),
            apply("forbid", "status:heal_forbid", Value::Null),
        ],
    );
    let stats = stats();
    let signals = ninja_signals(&n, &Stage::default(), &stats).unwrap();
    let of = |effect: &str| -> Vec<&SignalAtom> {
        signals
            .atoms
            .iter()
            .filter(|a| a.provenance.effect_id.0 == effect)
            .collect()
    };
    // Armor Break: the application itself plus the two Defense reductions it carries.
    let armor = of("armor");
    assert_eq!(armor.len(), 3);
    assert_eq!(armor[0].axis, Axis::StatusApplication);
    for carried in &armor[1..] {
        assert_eq!(carried.axis, Axis::EnemyDefDown);
        assert_eq!(carried.magnitude, Some(30.0));
        assert_eq!(
            carried.provenance.via_status.as_deref(),
            Some("status:armor_break")
        );
        assert_eq!(carried.availability.level, AvailabilityLevel::Event);
        assert!(matches!(carried.signal, Signal::StatusStat { .. }));
        // No operation is claimed for a status magnitude.
        assert_eq!(PopulationKey::of(carried).operation, None);
    }
    let seal = of("seal");
    assert_eq!(seal.len(), 1);
    assert_eq!(seal[0].axis, Axis::CcApplication);
    assert_eq!(seal[0].role, AxisRole::Capability);
    let forbid = of("forbid");
    assert_eq!(forbid[0].axis, Axis::NegativeUtility);
    assert_eq!(forbid[0].family, SignalFamily::Utility);
    let index = index_of(std::slice::from_ref(&n), StrategicConfig::default());
    let p = index
        .profile(
            &n.id,
            &ProfileRequest {
                tier: Tier::Potential,
                ..base()
            },
        )
        .unwrap();
    let control = p.profile(StrategicProfile::Control);
    assert_eq!(control.band, Band::None);
    assert!(control.axes.is_empty() && control.rare_capabilities.is_empty());
    assert_eq!(control.capabilities.len(), 1);
    assert!(p.utilities.iter().any(|a| a.axis == Axis::NegativeUtility));
    // The carried Defense reduction is Damage potential, never a static contribution.
    let base_profile = index.profile(&n.id, &base()).unwrap();
    assert!(
        base_profile
            .profile(StrategicProfile::Damage)
            .rare_capabilities
            .is_empty()
    );
    assert!(
        p.profile(StrategicProfile::Damage)
            .rare_capabilities
            .iter()
            .any(|c| c.key.axis == Axis::EnemyDefDown && c.value == 30.0)
    );
}

#[test]
fn carrier_totals_add_only_what_reaches_the_ninja_at_the_same_time() {
    let qualified = |key: &str, value: &str| json!({"side": "ALLY", "selection": "ALL", "include_self": true, key: [value]});
    let mut chance = effect("chance", own(), "stat:avoid_injury", 50.0);
    chance["chance"] = json!(30.0);
    let n = ninja_with(
        "carrier",
        "VANGUARD",
        vec![
            effect("own", own(), "stat:avoid_injury", 10.0),
            effect("team", team(), "stat:avoid_injury", 5.0),
            effect(
                "fire",
                qualified("natures", "FIRE"),
                "stat:avoid_injury",
                30.0,
            ),
            effect(
                "water",
                qualified("natures", "WATER"),
                "stat:avoid_injury",
                20.0,
            ),
            effect(
                "supports",
                qualified("roles", "SUPPORT"),
                "stat:avoid_injury",
                40.0,
            ),
            effect(
                "others",
                json!({"side": "ALLY", "selection": "ALL", "include_self": false}),
                "stat:avoid_injury",
                60.0,
            ),
            effect("enemy", enemies(), "stat:avoid_injury", -25.0),
            effect("cost", own(), "stat:hp", -10.0),
            effect("hp", team(), "stat:hp", 30.0),
            chance,
        ],
        json!([]),
    );
    let index = index_of(std::slice::from_ref(&n), StrategicConfig::default());
    let p = index.profile(&n.id, &base()).unwrap();
    let total = |stat: &str| {
        p.carrier
            .totals
            .iter()
            .find(|t| t.stat_id.0 == stat)
            .unwrap()
    };
    let air = total("stat:avoid_injury");
    // 10 (self) + 5 (team) whatever the Nature; +30 with Fire or +20 with Water, never both;
    // the Support buff, the others-only buff, the enemy debuff and the chance are never added.
    assert_eq!(air.guaranteed, 15.0);
    assert_eq!(air.best, 45.0);
    assert_eq!(air.best_natures, vec![Nature::Fire]);
    assert_eq!(air.with_nature(Nature::Water), 35.0);
    assert_eq!(air.with_nature(Nature::Wind), 15.0);
    assert_eq!(air.parts.len(), 4);
    // A cost is part of what the Ninja receives.
    assert_eq!(total("stat:hp").guaranteed, 20.0);
    // The chance effect is listed as not simultaneous only when Potential is asked.
    assert!(p.carrier.not_added.is_empty());
    let potential = index
        .profile(
            &n.id,
            &ProfileRequest {
                tier: Tier::Potential,
                ..base()
            },
        )
        .unwrap();
    assert_eq!(potential.carrier.not_added.len(), 1);
    assert_eq!(
        potential.carrier.not_added[0].reason,
        NotAddedReason::NotSimultaneous
    );
    assert_eq!(
        potential
            .carrier
            .totals
            .iter()
            .find(|t| t.stat_id.0 == "stat:avoid_injury")
            .unwrap()
            .best,
        45.0
    );
    // Guaranteed reads unqualified statics only.
    let guaranteed = index
        .profile(
            &n.id,
            &ProfileRequest {
                tier: Tier::Guaranteed,
                ..base()
            },
        )
        .unwrap();
    let air = guaranteed
        .carrier
        .totals
        .iter()
        .find(|t| t.stat_id.0 == "stat:avoid_injury")
        .unwrap();
    assert_eq!((air.guaranteed, air.best), (15.0, 15.0));
    // The totals are independent of the requested lens, and populations keep single values.
    let enabler = index
        .profile(
            &n.id,
            &ProfileRequest {
                lens: Some(Lens::Enabler),
                ..base()
            },
        )
        .unwrap();
    assert_eq!(
        serde_json::to_value(&enabler.carrier.totals).unwrap(),
        serde_json::to_value(&p.carrier.totals).unwrap()
    );
    assert!(
        index
            .populations()
            .all(|pop| pop.members.iter().all(|(_, v)| *v != 45.0 && *v != 15.0))
    );
}

#[test]
fn hybrids_are_derived_from_bands() {
    let mut ninjas = tanking_catalogue();
    for i in 0..12 {
        ninjas.push(ninja(
            &format!("dmg:{i}"),
            vec![effect(
                &format!("d{i}"),
                team(),
                "stat:final_damage",
                20.0 + i as f64,
            )],
        ));
    }
    ninjas.push(ninja(
        "hybrid",
        vec![
            effect("h:fdr", team(), "stat:final_damage_reduction", 45.0),
            effect("h:fd", team(), "stat:final_damage", 45.0),
        ],
    ));
    let index = index_of(&ninjas, StrategicConfig::default());
    let p = index.profile(&id("hybrid"), &base()).unwrap();
    assert!(p.band(StrategicProfile::Tanking) >= Band::High);
    assert!(p.band(StrategicProfile::Damage) >= Band::High);
    let hybrid = p.hybrid.unwrap();
    assert_eq!(
        hybrid.profiles,
        vec![StrategicProfile::Tanking, StrategicProfile::Damage]
    );
    assert_eq!(hybrid.label, "Tanking / Damage hybrid");
    assert!(index.profile(&id("A"), &base()).unwrap().hybrid.is_none());
}
