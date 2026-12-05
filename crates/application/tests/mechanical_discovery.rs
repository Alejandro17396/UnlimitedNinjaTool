use application::{
    catalogue::load_catalogue,
    mechanical_discovery::*,
    strategic_discovery::{CurrentStages, DiscoveryIndex, DiscoveryRequest, StageChoice},
    strategic_impact::NinjaRoleFilter,
};
use engine::strategic::*;
use serde_json::json;
use std::{
    path::Path,
    sync::{Arc, OnceLock},
};
fn index() -> &'static DiscoveryIndex {
    static INDEX: OnceLock<DiscoveryIndex> = OnceLock::new();
    INDEX.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
        DiscoveryIndex::build(Arc::new(
            load_catalogue(&root, &root.join("catalogue.json"))
                .unwrap()
                .snapshot()
                .clone(),
        ))
    })
}
fn query(
    profiles: Vec<MechanicalProfile>,
    impact: RecipientMode,
    min_band: Band,
) -> MechanicalRequest {
    MechanicalRequest {
        profiles,
        impact,
        min_band,
        role: NinjaRoleFilter::All,
        stage: StageChoice::Max,
        layer: None,
        release_period: None,
        benchmark: BenchmarkMode::FullCatalogue,
        atk_def_reference: AtkDefReference::Current,
        match_count: None,
        profile_minimums: Default::default(),
        include_unclassified: false,
        include_conditional_cc: false,
    }
}

#[test]
fn atk_def_calibration_matches_all_48_diagnostic_query_sets_and_defaults_to_current() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/atk-def-reference-queries.json")).unwrap();
    let current = CurrentStages::default();
    let base = query(
        vec![MechanicalProfile::Tanking],
        RecipientMode::Any,
        Band::Moderate,
    );
    let mut wire = serde_json::to_value(&base).unwrap();
    wire.as_object_mut().unwrap().remove("atk_def_reference");
    let default: MechanicalRequest = serde_json::from_value(wire).unwrap();
    assert_eq!(default.atk_def_reference, AtkDefReference::Current);
    let mut timings = vec![];
    for expected in fixture["queries"].as_array().unwrap() {
        let q: MechanicalRequest = serde_json::from_value(json!({
            "profiles": expected["profiles"], "impact": expected["impact"],
            "min_band": expected["minimum"], "stage": "MAX", "layer": "ATTACK_DEFENSE",
            "atk_def_reference": expected["reference"]
        }))
        .unwrap();
        let response = index().discover_mechanical(&q, &current).unwrap();
        let mut names: Vec<_> = response
            .cards
            .iter()
            .map(|c| c.entity.name.clone())
            .collect();
        names.sort();
        assert_eq!(json!(names), expected["names"], "{q:?}");
        assert_eq!(response.scope.atk_def_reference, q.atk_def_reference);
        assert!(
            response
                .cards
                .iter()
                .all(|c| c.fulfillment.present == c.fulfillment.total
                    && c.fulfillment.met == c.fulfillment.total)
        );
        timings.push(
            json!({"query":q,"count":response.total,"query_ms":response.query_ms,
            "reference_build_ms":response.scope.reference_build_ms}),
        );
    }
    let mut bad = serde_json::to_value(&base).unwrap();
    bad["atk_def_reference"] = json!("ADJUSTED_40");
    assert!(serde_json::from_value::<MechanicalRequest>(bad).is_err());
    std::fs::write(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/atk-def-calibration-validation.json"),
        serde_json::to_vec_pretty(&timings).unwrap(),
    )
    .unwrap();
}

#[test]
fn calibration_changes_only_defensive_references_and_keeps_evidence_coherent() {
    let current = CurrentStages::default();
    let base = query(
        vec![MechanicalProfile::Tanking],
        RecipientMode::Any,
        Band::Moderate,
    );
    let mut snapshots = vec![];
    for period in [
        None,
        Some(ReleasePeriod {
            from: ReleaseMonth {
                year: 2026,
                month: 1,
            },
            through: ReleaseMonth {
                year: 2026,
                month: 10,
            },
        }),
    ] {
        let q = MechanicalRequest {
            release_period: period,
            benchmark: if period.is_some() {
                BenchmarkMode::SelectedPeriod
            } else {
                BenchmarkMode::FullCatalogue
            },
            ..base.clone()
        };
        let adjusted = MechanicalRequest {
            atk_def_reference: AtkDefReference::Adjusted25,
            ..q.clone()
        };
        let original = index().mechanical_populations_for(&q).unwrap();
        let alternate = index().mechanical_populations_for(&adjusted).unwrap();
        for (a, b) in original.iter().zip(&alternate) {
            let defensive = matches!(
                a.metric,
                MechanicalMetric::DefensePhysical
                    | MechanicalMetric::DefenseStrategy
                    | MechanicalMetric::EnemyAttack
            );
            if defensive {
                assert_eq!(b.stats.zero_reference_share, 0.25);
                assert_eq!(a.stats.n, b.stats.n);
                assert_eq!(a.stats.universe, b.stats.universe);
                assert_eq!(a.stats.values, b.stats.values);
                assert_eq!(a.stats.template, b.stats.template);
                assert_eq!(a.prevalence, b.prevalence);
                assert_eq!(a.all_values, b.all_values);
                assert!(
                    a.rows
                        .iter()
                        .zip(&b.rows)
                        .all(|(x, y)| x.id == y.id && x.value == y.value)
                );
            } else {
                assert_eq!(
                    serde_json::to_value(a).unwrap(),
                    serde_json::to_value(b).unwrap()
                );
            }
        }
        let r = index().discover_mechanical(&adjusted, &current).unwrap();
        let role = index()
            .discover_mechanical(
                &MechanicalRequest {
                    role: NinjaRoleFilter::Supporter,
                    ..adjusted.clone()
                },
                &current,
            )
            .unwrap();
        assert_eq!(role.scope.reference_ninjas, r.scope.reference_ninjas);
        assert!(
            role.cards
                .iter()
                .all(|c| c.role == domain::NinjaRole::Support)
        );
        let card = r
            .cards
            .iter()
            .find(|c| c.entity.name == "Kakashi (Kamui)")
            .unwrap();
        let a = index()
            .explain_mechanical(&card.entity.id, &card.stage, &q)
            .unwrap();
        let b = index()
            .explain_mechanical(&card.entity.id, &card.stage, &adjusted)
            .unwrap();
        assert_eq!(b.scope.atk_def_reference, AtkDefReference::Adjusted25);
        assert_eq!(
            serde_json::to_value(&a.envelopes).unwrap(),
            serde_json::to_value(&b.envelopes).unwrap()
        );
        for (x, y) in a.witnesses.iter().zip(&b.witnesses) {
            assert_eq!(x.natures, y.natures);
            assert_eq!(
                serde_json::to_value(&x.recipient).unwrap(),
                serde_json::to_value(&y.recipient).unwrap()
            );
            assert_eq!(
                serde_json::to_value(&x.requirements).unwrap(),
                serde_json::to_value(&y.requirements).unwrap()
            );
            assert_eq!(x.hp_survivability, y.hp_survivability);
            for profile in [MechanicalProfile::Damage, MechanicalProfile::AntiControl] {
                assert_eq!(
                    serde_json::to_value(x.profiles.iter().find(|p| p.profile == profile)).unwrap(),
                    serde_json::to_value(y.profiles.iter().find(|p| p.profile == profile)).unwrap()
                );
            }
        }
        for profile in [MechanicalProfile::Damage, MechanicalProfile::AntiControl] {
            let original = index()
                .discover_mechanical(
                    &MechanicalRequest {
                        profiles: vec![profile],
                        ..q.clone()
                    },
                    &current,
                )
                .unwrap();
            let adjusted = index()
                .discover_mechanical(
                    &MechanicalRequest {
                        profiles: vec![profile],
                        ..adjusted.clone()
                    },
                    &current,
                )
                .unwrap();
            assert_eq!(
                original
                    .cards
                    .iter()
                    .map(|c| &c.entity.id)
                    .collect::<Vec<_>>(),
                adjusted
                    .cards
                    .iter()
                    .map(|c| &c.entity.id)
                    .collect::<Vec<_>>()
            );
        }
        let again = index().mechanical_populations_for(&q).unwrap();
        assert_eq!(
            serde_json::to_value(&original).unwrap(),
            serde_json::to_value(again).unwrap()
        );
        snapshots.push(json!({"period":period,"scope":r.scope,"explanation_bytes":serde_json::to_vec(&b).unwrap().len(),
            "explanation_ms":b.elapsed_ms,"contexts":b.contexts_projected,"recipient_contexts":b.real_recipient_contexts_examined}));
    }
    for stage in [StageChoice::Base, StageChoice::Current] {
        let q = MechanicalRequest {
            stage,
            atk_def_reference: AtkDefReference::Adjusted25,
            ..base.clone()
        };
        let r = index().discover_mechanical(&q, &current).unwrap();
        assert_eq!(r.scope.atk_def_reference, AtkDefReference::Adjusted25);
    }
    let flexible = MechanicalRequest {
        profiles: vec![MechanicalProfile::Tanking, MechanicalProfile::AntiControl],
        impact: RecipientMode::SelfAndAllies,
        layer: Some(MechanicalLayer::AttackDefense),
        min_band: Band::High,
        match_count: Some(3),
        atk_def_reference: AtkDefReference::Adjusted25,
        ..base
    };
    let r = index().discover_mechanical(&flexible, &current).unwrap();
    assert!(r.total > 0);
    assert!(
        r.cards.iter().all(|c| c.fulfillment.present == 4
            && c.fulfillment.met >= 3
            && c.witnesses.len() == 2)
    );
    std::fs::write(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/atk-def-calibration-evidence.json"),
        serde_json::to_vec_pretty(&snapshots).unwrap(),
    )
    .unwrap();
}
#[test]
fn defensive_vector_catalogue_queries_use_balanced_bands_not_component_maxima() {
    let q = MechanicalRequest {
        layer: Some(MechanicalLayer::AttackDefense),
        ..query(
            vec![MechanicalProfile::Tanking],
            RecipientMode::Allies,
            Band::Moderate,
        )
    };
    let r = index()
        .discover_mechanical(&q, &CurrentStages::default())
        .unwrap();
    let mut cases = vec![];
    for (name, defense, attack, expected) in [
        ("Pain Animal Path", 60., 30., Band::VeryHigh),
        ("Orochimaru (Akatsuki)", 50., 35., Band::VeryHigh),
        ("Hades", 60., 20., Band::High),
        ("Sakon Ukon", 60., 0., Band::High),
        ("Hotaru", 50., 30., Band::High),
        ("Uchiha Hikari", 50., 30., Band::High),
        ("Uchiha Madara (Moon's Eye)", 20., 35., Band::High),
        ("Utakata", 50., 0., Band::Moderate),
        ("Xmas Temari", 40., 30., Band::High),
        ("Hashirama-Madara", 35., 30., Band::Moderate),
    ] {
        let card = r.cards.iter().find(|c| c.entity.name == name).unwrap();
        let w = &card.witnesses[0];
        assert_eq!(w.side, Side::Allies);
        for (metric, expected) in [
            (MechanicalMetric::DefensePhysical, defense),
            (MechanicalMetric::EnemyAttack, attack),
        ] {
            assert_eq!(
                w.values
                    .iter()
                    .find(|v| v.metric == metric)
                    .unwrap()
                    .general_floor,
                expected,
                "{name}"
            );
        }
        let layer = w
            .profiles
            .iter()
            .find(|p| p.profile == MechanicalProfile::Tanking)
            .unwrap()
            .layers
            .iter()
            .find(|l| l.layer == MechanicalLayer::AttackDefense)
            .unwrap();
        assert_eq!(layer.band, expected, "{name}");
        assert_eq!(card.fulfillment.requirements[0].band, expected);
        cases.push(json!({"name":name,"band":expected,"defense":defense,"suppression":attack}));
    }
    let high = index()
        .discover_mechanical(
            &MechanicalRequest {
                min_band: Band::High,
                ..q.clone()
            },
            &CurrentStages::default(),
        )
        .unwrap();
    assert!(!high.cards.iter().any(|c| c.entity.name == "Utakata"));
    assert!(high.cards.iter().any(|c| c.entity.name == "Xmas Temari"));
    let very_high = index()
        .discover_mechanical(
            &MechanicalRequest {
                min_band: Band::VeryHigh,
                ..q
            },
            &CurrentStages::default(),
        )
        .unwrap();
    assert!(
        very_high
            .cards
            .iter()
            .any(|c| c.entity.name == "Orochimaru (Akatsuki)")
    );
    assert!(
        !very_high
            .cards
            .iter()
            .any(|c| c.entity.name == "Sakon Ukon")
    );
    std::fs::write(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/mechanical-vector-validation.json"),
        serde_json::to_vec_pretty(&json!({"model":MODEL,"cases":cases,"counts":{"moderate":r.total,"high":high.total,"very_high":very_high.total}})).unwrap()).unwrap();
}
#[test]
fn flexible_real_queries_keep_all_contributions_and_rank_only_comparable_max_values() {
    let i = index();
    let current = CurrentStages::default();
    let base = MechanicalRequest {
        layer: Some(MechanicalLayer::AttackDefense),
        ..query(
            vec![MechanicalProfile::Tanking, MechanicalProfile::AntiControl],
            RecipientMode::SelfAndAllies,
            Band::High,
        )
    };
    assert_eq!(i.discover_mechanical(&base, &current).unwrap().total, 0);
    let mut results = vec![];
    for minimum in [Band::Moderate, Band::High, Band::VeryHigh] {
        for k in [None, Some(3), Some(2), Some(1)] {
            let q = MechanicalRequest {
                min_band: minimum,
                match_count: k,
                ..base.clone()
            };
            let r = i.discover_mechanical(&q, &current).unwrap();
            for c in &r.cards {
                assert_eq!(c.fulfillment.total, 4);
                assert_eq!(c.fulfillment.present, 4);
                assert!(c.fulfillment.met >= c.fulfillment.required);
                assert!(c.fulfillment.requirements.iter().all(|r| r.present));
                assert_eq!(c.witnesses.len(), 2);
                assert_ne!(
                    c.witnesses[0].recipient.character_id,
                    c.witnesses[1].recipient.character_id
                );
            }
            let key = |c: &MechanicalCard| {
                let count = |band| {
                    c.fulfillment
                        .requirements
                        .iter()
                        .filter(|r| r.band == band)
                        .count()
                };
                [
                    c.fulfillment.met,
                    count(Band::Exceptional),
                    count(Band::VeryHigh),
                    count(Band::High),
                    count(Band::Moderate),
                    count(Band::Minor),
                ]
            };
            assert!(r.cards.windows(2).all(|w| key(&w[0]) >= key(&w[1])));
            results.push(
                json!({"minimum": minimum, "match_count": k, "total":r.total, "cards":r.cards}),
            );
        }
    }
    let q = MechanicalRequest {
        match_count: Some(3),
        ..base.clone()
    };
    let r = i.discover_mechanical(&q, &current).unwrap();
    let madara = r
        .cards
        .iter()
        .find(|c| c.entity.name == "Uchiha Madara (Moon's Eye)")
        .unwrap();
    assert_eq!(madara.fulfillment.met, 3);
    assert!(
        madara
            .fulfillment
            .requirements
            .iter()
            .any(|r| r.side == Side::Allies
                && r.profile == MechanicalProfile::AntiControl
                && r.band == Band::Moderate)
    );
    let position = madara
        .role_positions
        .iter()
        .find(|p| p.side == Side::SelfOnly && p.metric == MechanicalMetric::AntiControl)
        .unwrap();
    assert_eq!(
        (
            position.value,
            position.rank_first,
            position.rank_last,
            position.total_candidates
        ),
        (70., 1, 1, 38)
    );
    let e = i
        .explain_mechanical(&madara.entity.id, &madara.stage, &q)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&e.fulfillment).unwrap(),
        serde_json::to_value(&madara.fulfillment).unwrap()
    );
    let mut threshold = q.clone();
    threshold.role = NinjaRoleFilter::Supporter;
    let filtered = i.discover_mechanical(&threshold, &current).unwrap();
    assert_eq!(
        serde_json::to_value(
            &filtered
                .cards
                .iter()
                .find(|c| c.entity.id == madara.entity.id)
                .unwrap()
                .role_positions
        )
        .unwrap(),
        serde_json::to_value(&madara.role_positions).unwrap()
    );
    // Lower Nature witness45 must never carry the rank of the independent maximum70.
    assert!(e.witnesses.iter().any(|w| {
        w.side == Side::SelfOnly
            && w.values
                .iter()
                .any(|v| v.metric == MechanicalMetric::AntiControl && v.general_floor == 45.)
    }));
    assert!(
        !e.role_positions
            .iter()
            .any(|p| p.metric == MechanicalMetric::AntiControl && p.value == 45.)
    );
    let out = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/mechanical-flexible-validation.json");
    std::fs::write(
        out,
        serde_json::to_vec_pretty(&json!({"model":MODEL,"queries":results,"madara":madara}))
            .unwrap(),
    )
    .unwrap();
}
#[test]
fn actual_populations_and_acceptance_report_without_nominal_tuning() {
    let i = index();
    let current = CurrentStages::default();
    let legacy: DiscoveryRequest = serde_json::from_value(
        json!({"profiles":["TANKING","ANTI_CONTROL"],"min_band":"HIGH","kind":"NINJA"}),
    )
    .unwrap();
    let before = serde_json::to_value(i.discover(&legacy, &current).unwrap()).unwrap();
    let mut counts = vec![];
    for p in [
        MechanicalProfile::Tanking,
        MechanicalProfile::Damage,
        MechanicalProfile::AntiControl,
    ] {
        for impact in [
            RecipientMode::Any,
            RecipientMode::SelfOnly,
            RecipientMode::Allies,
            RecipientMode::SelfAndAllies,
        ] {
            for band in [Band::Moderate, Band::High] {
                let r = i
                    .discover_mechanical(&query(vec![p], impact, band), &current)
                    .unwrap();
                counts.push(json!({"profile":p,"impact":impact,"minimum":band,"count":r.total,"query_ms":r.query_ms}));
            }
        }
    }
    let q = query(
        vec![MechanicalProfile::Tanking, MechanicalProfile::AntiControl],
        RecipientMode::Any,
        Band::High,
    );
    let and = i.discover_mechanical(&q, &current).unwrap();
    assert!(!and.cards.iter().any(|c| c.entity.name == "Jugo Sage"));
    let tank = i
        .discover_mechanical(
            &query(
                vec![MechanicalProfile::Tanking],
                RecipientMode::SelfOnly,
                Band::High,
            ),
            &current,
        )
        .unwrap();
    assert!(tank.cards.iter().any(|c| c.entity.name == "Shodai Hokage"));
    let cc = i
        .discover_mechanical(
            &query(
                vec![MechanicalProfile::AntiControl],
                RecipientMode::Any,
                Band::Moderate,
            ),
            &current,
        )
        .unwrap();
    assert!(cc.cards.iter().any(|c| c.entity.name == "Hyūga Neji"));
    let mut cases = vec![];
    for name in [
        "Shodai Hokage",
        "Uchiha Madara (Moon's Eye)",
        "Orochimaru (Akatsuki)",
        "Awakened Mitsuki",
        "Sakon Ukon",
        "Utakata",
        "Jugo Sage",
        "Hyūga Neji",
        "Otsutsuki Jigen",
        "Kakashi (Kamui)",
        "Karin (Guyver)",
    ] {
        let s = i
            .engine()
            .entities()
            .iter()
            .find(|s| s.entity.name == name)
            .unwrap_or_else(|| panic!("missing {name}"));
        let e = i
            .explain_mechanical(
                &s.entity.id,
                &s.stage,
                &query(
                    vec![MechanicalProfile::Tanking],
                    RecipientMode::Any,
                    Band::Moderate,
                ),
            )
            .unwrap();
        assert!(
            e.witnesses
                .iter()
                .filter(|w| w.side == Side::Allies)
                .all(|w| w.recipient.character_id != e.entity.id)
        );
        let best = |side, metric| {
            e.witnesses
                .iter()
                .filter(|w| w.side == side)
                .flat_map(|w| {
                    w.values
                        .iter()
                        .filter(|v| v.metric == metric)
                        .map(|v| v.general_floor)
                })
                .max_by(f64::total_cmp)
                .unwrap()
        };
        use MechanicalMetric::*;
        match name {
            "Shodai Hokage" => {
                assert_eq!(best(Side::SelfOnly, DefensiveDrAir), 140.);
                assert_eq!(best(Side::Allies, DefensiveDrAir), 70.);
            }
            "Uchiha Madara (Moon's Eye)" => {
                assert_eq!(best(Side::SelfOnly, AntiControl), 70.);
                let w = e
                    .witnesses
                    .iter()
                    .find(|w| {
                        w.side == Side::SelfOnly
                            && w.values
                                .iter()
                                .any(|v| v.metric == AntiControl && v.general_floor == 70.)
                    })
                    .unwrap();
                assert_eq!(
                    w.natures,
                    vec![
                        domain::Nature::Fire,
                        domain::Nature::Earth,
                        domain::Nature::Thunder
                    ]
                );
            }
            "Orochimaru (Akatsuki)" => {
                assert_eq!(best(Side::SelfOnly, DefensePhysical), 50.);
                assert_eq!(best(Side::SelfOnly, EnemyAttack), 35.);
                assert_eq!(best(Side::SelfOnly, DefensiveFinalDamage), 40.);
            }
            "Awakened Mitsuki" => {
                assert_eq!(best(Side::SelfOnly, EnemyAttack), 30.);
                assert!(
                    e.witnesses
                        .iter()
                        .flat_map(|w| &w.values)
                        .any(|v| v.metric == EnemyAttack && v.matchup_max == 40.)
                );
            }
            "Sakon Ukon" => {
                assert_eq!(best(Side::SelfOnly, EnemyAttack), 0.);
                assert_eq!(best(Side::SelfOnly, AntiControl), 0.);
                for env in &e.envelopes {
                    assert!(env.scenarios.iter().all(|s| {
                        !(s.impact.anti_control.value > 0.
                            && s.impact
                                .attack_defense
                                .components
                                .iter()
                                .any(|p| p.atom.value == Some(-50.)))
                    }));
                }
            }
            "Utakata" => {
                assert_eq!(best(Side::SelfOnly, AntiControl), 30.);
                assert_eq!(best(Side::Allies, AntiControl), 30.);
            }
            "Jugo Sage" => {
                assert_eq!(best(Side::SelfOnly, DefensiveFinalDamage), 0.);
                assert_eq!(best(Side::Allies, DefensiveFinalDamage), 30.);
                assert!(
                    e.witnesses
                        .iter()
                        .filter(|w| w.side == Side::SelfOnly)
                        .all(|w| w.hp_survivability == 140.)
                );
            }
            "Hyūga Neji" => assert_eq!(best(Side::SelfOnly, AntiControl), 30.),
            "Otsutsuki Jigen" => {
                assert_eq!(best(Side::SelfOnly, AntiControl), 80.);
                // The corrected base talent contributes +60 Power. The +45 HP still applies.
                assert!(
                    e.witnesses
                        .iter()
                        .filter(|w| w.side == Side::SelfOnly)
                        .all(|w| w.hp_survivability == 45.)
                );
            }
            "Kakashi (Kamui)" => {
                assert_eq!(best(Side::SelfOnly, AntiControl), 80.);
                assert_eq!(best(Side::Allies, AntiControl), 35.);
            }
            "Karin (Guyver)" => {
                assert_eq!(best(Side::SelfOnly, DefensiveDrAir), 100.);
                // The +60 base talent is Power. The +50 and -25 HP effects remain.
                assert!(
                    e.witnesses
                        .iter()
                        .filter(|w| w.side == Side::SelfOnly)
                        .all(|w| w.hp_survivability == 25.)
                );
            }
            _ => unreachable!(),
        }
        for env in &e.envelopes {
            for scenario in &env.scenarios {
                for metric in ImpactMetric::ALL {
                    assert!(
                        scenario
                            .impact
                            .metric(metric)
                            .parts
                            .iter()
                            .all(|p| p.atom.entity_id == e.entity.id)
                    );
                }
                assert!(
                    scenario
                        .impact
                        .attack_defense
                        .components
                        .iter()
                        .all(|p| p.atom.entity_id == e.entity.id)
                );
            }
        }
        let wire = compact_explanation(&e).unwrap();
        fn restore(node: &mut serde_json::Value, atoms: &serde_json::Value) {
            match node {
                serde_json::Value::Object(fields) => {
                    for (key, value) in fields {
                        if key == "atom" && value.is_number() {
                            *value = atoms[value.as_u64().unwrap() as usize].clone();
                        } else {
                            restore(value, atoms);
                        }
                    }
                }
                serde_json::Value::Array(values) => {
                    for value in values {
                        restore(value, atoms);
                    }
                }
                _ => {}
            }
        }
        let mut restored = wire.clone();
        let atoms = restored.as_object_mut().unwrap().remove("atoms").unwrap();
        restore(&mut restored, &atoms);
        assert_eq!(
            restored,
            serde_json::to_value(&e).unwrap(),
            "lossless registry round trip: {name}"
        );
        cases.push(json!({"name":name,"witnesses":e.witnesses,"projection_ms":e.projection_ms,"ally_ms":e.ally_resolution_ms,"contexts":e.contexts_projected,"payload_context_groups":e.witnesses.len(),"raw_payload_bytes":serde_json::to_vec(&e).unwrap().len(),"payload_bytes":serde_json::to_vec(&wire).unwrap().len()}));
    }
    let after = serde_json::to_value(i.discover(&legacy, &current).unwrap()).unwrap();
    assert_eq!(before, after);
    let populations = i.mechanical_populations().unwrap();
    assert_eq!(populations.len(), 22);
    for p in &populations {
        assert_eq!(p.all_values.len(), 81);
        assert_eq!(p.stats.universe, 81);
    }
    let report = json!({"model":MODEL,"normalization_config":NormalizationConfig::default(),"populations":populations,"counts":counts,"and_high":and,"cases":cases});
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/mechanical-validation.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    println!("report {}", path.display());
}

#[test]
fn role_filters_output_only_and_current_and_gear_semantics_are_preserved() {
    let i = index();
    let current = CurrentStages::default();
    let q = query(
        vec![MechanicalProfile::Tanking],
        RecipientMode::Any,
        Band::Moderate,
    );
    let all = i.discover_mechanical(&q, &current).unwrap();
    let populations = serde_json::to_value(i.mechanical_populations().unwrap()).unwrap();
    let filtered = i
        .discover_mechanical(
            &MechanicalRequest {
                role: NinjaRoleFilter::Supporter,
                ..q.clone()
            },
            &current,
        )
        .unwrap();
    for c in &filtered.cards {
        assert_eq!(c.role, domain::NinjaRole::Support);
        let original = all
            .cards
            .iter()
            .find(|o| o.entity.id == c.entity.id)
            .unwrap();
        assert_eq!(
            serde_json::to_value(c).unwrap(),
            serde_json::to_value(original).unwrap()
        );
    }
    assert_eq!(
        populations,
        serde_json::to_value(i.mechanical_populations().unwrap()).unwrap()
    );
    let empty = i
        .discover_mechanical(
            &MechanicalRequest {
                stage: StageChoice::Current,
                ..q
            },
            &current,
        )
        .unwrap();
    assert_eq!(empty.evaluated, 0);
    assert_eq!(empty.omitted_current.len(), 81);
    for kind in [EntityKind::Equipment, EntityKind::Accessory] {
        let legacy: DiscoveryRequest = serde_json::from_value(
            json!({"profiles":["TANKING"],"min_band":"MODERATE","kind":kind}),
        )
        .unwrap();
        let before = serde_json::to_value(i.discover(&legacy, &current).unwrap()).unwrap();
        let _ = i.mechanical_populations().unwrap();
        assert_eq!(
            before,
            serde_json::to_value(i.discover(&legacy, &current).unwrap()).unwrap()
        );
    }
}

#[test]
fn release_filter_and_cohort_references_are_explicit_without_changing_raw_impact_or_ally_pool() {
    let i = index();
    let current = CurrentStages::default();
    let q = query(
        vec![MechanicalProfile::Tanking],
        RecipientMode::Any,
        Band::Moderate,
    );
    let global = i.discover_mechanical(&q, &current).unwrap();
    let global_populations = i.mechanical_populations().unwrap();
    let mut reports = vec![];
    for from in [
        ReleaseMonth {
            year: 2023,
            month: 12,
        },
        ReleaseMonth {
            year: 2025,
            month: 1,
        },
        ReleaseMonth {
            year: 2026,
            month: 1,
        },
    ] {
        let period = ReleasePeriod {
            from,
            through: ReleaseMonth {
                year: 2026,
                month: 10,
            },
        };
        let filter = MechanicalRequest {
            release_period: Some(period),
            ..q.clone()
        };
        let filtered = i.discover_mechanical(&filter, &current).unwrap();
        assert_eq!(filtered.scope.reference_ninjas, 81);
        assert_eq!(filtered.scope.unknown_dates_excluded, 0);
        let expected: Vec<_> = global
            .cards
            .iter()
            .filter(|c| {
                let date = ReleaseMonth {
                    year: c.release_year.unwrap(),
                    month: c.release_month.unwrap(),
                };
                period.from <= date && date <= period.through
            })
            .collect();
        assert_eq!(filtered.cards.len(), expected.len());
        for card in &filtered.cards {
            let original = expected
                .iter()
                .find(|c| c.entity.id == card.entity.id)
                .unwrap();
            assert_eq!(
                serde_json::to_value(card).unwrap(),
                serde_json::to_value(original).unwrap(),
                "date filter must not change the card witness or band"
            );
        }
        let cohort = MechanicalRequest {
            benchmark: BenchmarkMode::SelectedPeriod,
            ..filter.clone()
        };
        let response = i.discover_mechanical(&cohort, &current).unwrap();
        assert_eq!(
            response.scope.reference_ninjas,
            response.scope.eligible_ninjas
        );
        assert_eq!(response.scope.reference_period, Some(period));
        let populations = i.mechanical_populations_for(&cohort).unwrap();
        assert_eq!(populations.len(), 22);
        for p in &populations {
            assert_eq!(p.rows.len(), response.scope.reference_ninjas);
            assert_eq!(p.stats.universe, response.scope.reference_ninjas);
            let original = global_populations
                .iter()
                .find(|o| o.side == p.side && o.metric == p.metric)
                .unwrap();
            for row in &p.rows {
                assert_eq!(
                    row.value,
                    original.rows.iter().find(|r| r.id == row.id).unwrap().value
                );
            }
        }
        assert!(
            populations
                .iter()
                .zip(&global_populations)
                .any(|(a, b)| serde_json::to_value(&a.stats).unwrap()
                    != serde_json::to_value(&b.stats).unwrap())
        );
        let role = i
            .discover_mechanical(
                &MechanicalRequest {
                    role: NinjaRoleFilter::Supporter,
                    ..cohort.clone()
                },
                &current,
            )
            .unwrap();
        assert_eq!(role.scope.reference_ninjas, response.scope.reference_ninjas);
        let mut counts = vec![];
        for profile in [
            MechanicalProfile::Tanking,
            MechanicalProfile::Damage,
            MechanicalProfile::AntiControl,
        ] {
            for impact in [
                RecipientMode::Any,
                RecipientMode::SelfOnly,
                RecipientMode::Allies,
                RecipientMode::SelfAndAllies,
            ] {
                for minimum in [Band::Moderate, Band::High] {
                    let r = i
                        .discover_mechanical(
                            &MechanicalRequest {
                                profiles: vec![profile],
                                impact,
                                min_band: minimum,
                                ..cohort.clone()
                            },
                            &current,
                        )
                        .unwrap();
                    counts.push(json!({"profile":profile,"impact":impact,"minimum":minimum,"count":r.total,"query_ms":r.query_ms}));
                }
            }
        }
        reports.push(json!({"period":period,"scope":response.scope,"populations":populations,"counts":counts}));
    }
    // Kamui's cohort explanation uses the same raw envelopes and old compatible receivers.
    let period = ReleasePeriod {
        from: ReleaseMonth {
            year: 2026,
            month: 1,
        },
        through: ReleaseMonth {
            year: 2026,
            month: 10,
        },
    };
    let cohort = MechanicalRequest {
        release_period: Some(period),
        benchmark: BenchmarkMode::SelectedPeriod,
        ..q.clone()
    };
    let card = global
        .cards
        .iter()
        .find(|c| c.entity.name == "Kakashi (Kamui)")
        .unwrap();
    let a = i
        .explain_mechanical(&card.entity.id, &card.stage, &q)
        .unwrap();
    let b = i
        .explain_mechanical(&card.entity.id, &card.stage, &cohort)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&a.envelopes).unwrap(),
        serde_json::to_value(&b.envelopes).unwrap()
    );
    assert!(
        b.witnesses
            .iter()
            .flat_map(|w| &w.equivalent_recipients)
            .any(|r| r.character_id.0 == "ninja:shodai_hokage")
    );
    assert_eq!(
        serde_json::to_value(global_populations).unwrap(),
        serde_json::to_value(i.mechanical_populations().unwrap()).unwrap()
    );
    let empty = MechanicalRequest {
        release_period: Some(ReleasePeriod {
            from: ReleaseMonth {
                year: 9999,
                month: 1,
            },
            through: ReleaseMonth {
                year: 9999,
                month: 12,
            },
        }),
        benchmark: BenchmarkMode::SelectedPeriod,
        ..q
    };
    let none = i.discover_mechanical(&empty, &current).unwrap();
    assert_eq!(none.total, 0);
    assert_eq!(none.scope.reference_ninjas, 0);
    let report = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/mechanical-cohort-validation.json");
    std::fs::write(report,serde_json::to_vec_pretty(&json!({"model":MODEL,"normalization_config":NormalizationConfig::default(),"cohorts":reports})).unwrap()).unwrap();
}

#[test]
fn release_contract_validates_dates_and_unknown_dates_are_never_guessed() {
    let q = query(
        vec![MechanicalProfile::Tanking],
        RecipientMode::Any,
        Band::Moderate,
    );
    let current = CurrentStages::default();
    for period in [
        ReleasePeriod {
            from: ReleaseMonth {
                year: 2025,
                month: 13,
            },
            through: ReleaseMonth {
                year: 2026,
                month: 10,
            },
        },
        ReleasePeriod {
            from: ReleaseMonth {
                year: 2026,
                month: 10,
            },
            through: ReleaseMonth {
                year: 2025,
                month: 1,
            },
        },
    ] {
        assert!(
            index()
                .discover_mechanical(
                    &MechanicalRequest {
                        release_period: Some(period),
                        ..q.clone()
                    },
                    &current
                )
                .is_err()
        );
    }
    assert!(
        index()
            .discover_mechanical(
                &MechanicalRequest {
                    benchmark: BenchmarkMode::SelectedPeriod,
                    ..q.clone()
                },
                &current
            )
            .is_err()
    );
    let restored: MechanicalRequest =
        serde_json::from_value(serde_json::to_value(&q).unwrap()).unwrap();
    assert_eq!(restored.benchmark, BenchmarkMode::FullCatalogue);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let original = load_catalogue(&root, &root.join("catalogue.json")).unwrap();
    let mut documents = original.documents().to_vec();
    for document in &mut documents {
        let mut value: serde_json::Value = serde_json::from_str(document).unwrap();
        if value["name"] == "Kakashi (Kamui)" {
            value.as_object_mut().unwrap().remove("release_month");
            *document = serde_json::to_string(&value).unwrap();
        }
    }
    let changed = application::catalogue::ValidatedCatalogue::new(
        original.info().clone(),
        documents,
        original.stats_json().into(),
        original.snapshot().assets.clone(),
    )
    .unwrap();
    let i = DiscoveryIndex::build(Arc::new(changed.snapshot().clone()));
    let all = i.discover_mechanical(&q, &current).unwrap();
    assert!(all.cards.iter().any(|c| c.entity.name == "Kakashi (Kamui)"));
    let filtered = i
        .discover_mechanical(
            &MechanicalRequest {
                release_period: Some(ReleasePeriod {
                    from: ReleaseMonth {
                        year: 2026,
                        month: 1,
                    },
                    through: ReleaseMonth {
                        year: 2026,
                        month: 10,
                    },
                }),
                ..q
            },
            &current,
        )
        .unwrap();
    assert!(
        !filtered
            .cards
            .iter()
            .any(|c| c.entity.name == "Kakashi (Kamui)")
    );
    assert_eq!(filtered.scope.unknown_dates_excluded, 1);
}
