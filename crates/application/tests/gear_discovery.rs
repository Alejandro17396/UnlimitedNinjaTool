use application::{
    catalogue::load_catalogue, gear_discovery::*, strategic_discovery::DiscoveryIndex,
};
use domain::ContentId;
use engine::strategic::{Band, EntityKind};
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
fn query(kind: EntityKind, profiles: Vec<GearProfile>) -> GearRequest {
    GearRequest {
        kind,
        profiles,
        min_band: Band::Minor,
        layer: None,
        state_destination: None,
        match_count: None,
    }
}

#[test]
fn real_complete_catalogue_has_independent_profiles_coherent_cards_and_matching_explanations() {
    let mut observations = vec![];
    for kind in [EntityKind::Equipment, EntityKind::Accessory] {
        for profile in [
            GearProfile::Tanking,
            GearProfile::Damage,
            GearProfile::AntiControl,
            GearProfile::CcBoost,
            GearProfile::StateApplication,
        ] {
            let q = query(kind, vec![profile]);
            let response = index().discover_gear(&q).unwrap();
            assert_eq!(
                response.evaluated,
                if kind == EntityKind::Equipment {
                    55
                } else {
                    49
                }
            );
            assert!(!response.cards.is_empty(), "{kind:?} {profile:?}");
            for card in &response.cards {
                assert_eq!(card.entity.kind, kind);
                assert_eq!(card.met, card.total);
                assert_eq!(card.requirements.len(), 1);
                if profile != GearProfile::StateApplication {
                    assert_eq!(card.requirements[0].side, GearSide::Wearer);
                }
                let e = index().explain_gear(&card.entity.id, &q).unwrap();
                assert_eq!(
                    serde_json::to_value(&e.card).unwrap(),
                    serde_json::to_value(card).unwrap()
                );
            }
            observations.push(serde_json::json!({"query":q,"response":response}));
        }
    }
    std::fs::write(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/complete-set-discovery.json"),
        serde_json::to_vec_pretty(&observations).unwrap(),
    )
    .unwrap();
}

#[test]
fn state_destination_does_not_change_numeric_results_and_both_is_two_requirements() {
    for kind in [EntityKind::Equipment, EntityKind::Accessory] {
        let q = query(kind, vec![GearProfile::Tanking, GearProfile::AntiControl]);
        let original = serde_json::to_value(index().discover_gear(&q).unwrap()).unwrap();
        for side in [
            StateDestination::Friendly,
            StateDestination::Enemies,
            StateDestination::Both,
        ] {
            assert_eq!(
                original,
                serde_json::to_value(
                    index()
                        .discover_gear(&GearRequest {
                            state_destination: Some(side),
                            ..q.clone()
                        })
                        .unwrap()
                )
                .unwrap()
            );
        }
        let mixed = GearRequest {
            profiles: vec![GearProfile::Tanking, GearProfile::StateApplication],
            state_destination: Some(StateDestination::Both),
            ..q
        };
        let r = index().discover_gear(&mixed).unwrap();
        assert!(!r.cards.is_empty());
        assert!(r.cards.iter().all(|c| c.total == 3
            && c.met == 3
            && c.requirements[0].side == GearSide::Wearer
            && c.requirements[1].side == GearSide::Friendly
            && c.requirements[2].side == GearSide::Enemies));
    }
}

#[test]
fn documented_states_are_counted_without_duplicate_damage_coefficients_or_cc_probabilities() {
    let q = query(EntityKind::Accessory, vec![GearProfile::StateApplication]);
    let e = index()
        .explain_gear(&ContentId("accessory_set:uchiha".into()), &q)
        .unwrap();
    assert_eq!(e.states.len(), 3); // Poison has an explicitly UNKNOWN destination in this record.
    assert!(
        e.notes
            .iter()
            .any(|s| s.contains("unresolved identity or target"))
    );
    assert!(e.states.iter().all(|s| s.chance.is_none())); // 50% is the DoT's damage coefficient.
    assert_eq!(e.card.requirements[0].distinct_states, 3);
    assert_eq!(e.card.requirements[0].value, Some(3.));
    let cc = index()
        .explain_gear(&ContentId("accessory_set:uzumaki".into()), &q)
        .unwrap();
    assert!(cc.states.iter().any(|s| s.chance == Some(110.)));
    assert!(
        cc.states
            .iter()
            .all(|s| s.chance_semantics != "ACTIVATION_PROC")
    );
    assert!(cc.card.requirements[0].provisional);
    let bran = index()
        .explain_gear(&ContentId("accessory_set:branded".into()), &q)
        .unwrap();
    assert_eq!(bran.states.len(), 4);
    assert_eq!(bran.card.requirements[0].nonremovable_states, 2); // ANY selects one side: 2 buffs and 2 debuffs.
    assert_eq!(bran.card.requirements[0].value, Some(6.));
    let susano = index()
        .explain_gear(&ContentId("accessory_set:susano".into()), &q)
        .unwrap();
    let strong: Vec<_> = susano
        .states
        .iter()
        .filter(|s| s.status_id.as_deref() == Some("status:strong"))
        .collect();
    assert_eq!(strong.len(), 1);
    let state = strong[0];
    assert_eq!(state.trigger, "ON_SKILL");
    assert_eq!(state.duration_rounds, Some(2));
    assert_eq!(state.intensity["value"], 15);
    assert_eq!(state.target["include_self"], true);
    assert_eq!(state.target["ranking_key"], "Damage Rate");
    assert_eq!(state.target["tie_break"], "UNKNOWN");
    assert!(state.locator.ends_with("/documented/mechanic"));

    let crystalys = index()
        .explain_gear(
            &ContentId("equipment_set:crystalys".into()),
            &query(EntityKind::Equipment, vec![GearProfile::StateApplication]),
        )
        .unwrap();
    let strong: Vec<_> = crystalys
        .states
        .iter()
        .filter(|s| s.status_id.as_deref() == Some("status:strong"))
        .collect();
    assert_eq!(strong.len(), 1);
    assert_eq!(strong[0].chance, None);
    assert_eq!(strong[0].intensity.as_f64(), Some(10.));
    assert_eq!(strong[0].duration_rounds, Some(2));
}

#[test]
fn request_validation_rejects_legacy_partial_sets_and_invalid_counts() {
    let q = query(EntityKind::Equipment, vec![GearProfile::Tanking]);
    for patch in [
        serde_json::json!({"stage":"BASE"}),
        serde_json::json!({"pieces":2}),
    ] {
        let mut wire = serde_json::to_value(&q).unwrap();
        wire.as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        assert!(serde_json::from_value::<GearRequest>(wire).is_err());
    }
    assert!(
        index()
            .discover_gear(&GearRequest {
                kind: EntityKind::Ninja,
                ..q.clone()
            })
            .is_err()
    );
    assert!(
        index()
            .discover_gear(&GearRequest {
                match_count: Some(0),
                ..q.clone()
            })
            .is_err()
    );
    assert!(
        index()
            .discover_gear(&GearRequest {
                profiles: vec![GearProfile::Tanking, GearProfile::Tanking],
                ..q
            })
            .is_err()
    );
}

#[test]
fn full_bonus_totals_count_each_threshold_once_and_keep_events_out_of_static_stats() {
    let ashura = index()
        .explain_gear(
            &ContentId("equipment_set:ashura".into()),
            &query(EntityKind::Equipment, vec![GearProfile::Tanking]),
        )
        .unwrap();
    // Original complete-set source: AIR 30 from four pieces + AIR 40 from six.
    assert_eq!(
        ashura
            .values
            .iter()
            .find(
                |v| v.metric == application::mechanical_discovery::MechanicalMetric::DefensiveDrAir
            )
            .unwrap()
            .general_floor,
        70.
    );
    assert_eq!(ashura.hp_survivability, 0.); // The 40% healing on being hit is an event, not static HP.
    let summoning = index()
        .explain_gear(
            &ContentId("accessory_set:summoning".into()),
            &query(EntityKind::Accessory, vec![GearProfile::AntiControl]),
        )
        .unwrap();
    assert_eq!(summoning.card.requirements[0].value, Some(130.)); // Four pairs × 30 + full-set 10.
    let susanoo = index()
        .explain_gear(
            &ContentId("equipment_set:susanoo".into()),
            &query(EntityKind::Equipment, vec![GearProfile::CcBoost]),
        )
        .unwrap();
    assert_eq!(susanoo.card.stage.0, "R2");
    assert_eq!(susanoo.control_rate, 58.);
}

#[test]
fn full_set_attack_and_defense_totals_include_weaken_without_changing_damage() {
    use application::mechanical_discovery::MechanicalMetric as M;
    let cases = [
        (EntityKind::Equipment, "equipment_set:pain", 30.),
        (EntityKind::Accessory, "accessory_set:pain", 25.),
        (EntityKind::Equipment, "equipment_set:truth_seeking", 35.),
    ];
    for (kind, id, weaken) in cases {
        let q = query(kind, vec![GearProfile::Tanking]);
        let e = index().explain_gear(&ContentId(id.into()), &q).unwrap();
        let value = |metric| e.values.iter().find(|v| v.metric == metric).unwrap();
        assert_eq!(value(M::WeakenEnemyAttack).general_floor, weaken, "{id}");
        // It is a wearer stat, not a debuff to the enemy's stored Attack.
        assert_eq!(value(M::EnemyAttack).general_floor, 0., "{id}");
        assert!(e.layers.iter().any(|a| a.layers.iter().any(|l| {
            l.layer == application::mechanical_discovery::MechanicalLayer::AttackDefense
                && l.components.contains(&M::WeakenEnemyAttack)
        })));
        if id == "equipment_set:pain" {
            // Complete source: 40 + 50 + 60 for each channel, NOT 150 + 150.
            assert_eq!(value(M::DefensePhysical).general_floor, 150.);
            assert_eq!(value(M::DefenseStrategy).general_floor, 150.);
            assert_eq!(e.card.requirements[0].band, Band::VeryHigh);
        }
        println!(
            "{id}: {:?}; weaken={weaken}, band={:?}, reference={:?}",
            e.card.requirements[0].band,
            value(M::WeakenEnemyAttack).band,
            value(M::WeakenEnemyAttack).normalization,
        );
    }
    let e = index()
        .explain_gear(
            &ContentId("equipment_set:truth_seeking".into()),
            &query(EntityKind::Equipment, vec![GearProfile::Damage]),
        )
        .unwrap();
    // Recorded R2 source: 15 + 20 + 15. Weaken ATK is defensive, not offensive ATK.
    let attack = e.values.iter().find(|v| v.metric == M::Attack).unwrap();
    assert_eq!(attack.general_floor, 50.);
    assert_eq!(attack.band, Band::Exceptional);
    assert_eq!(e.card.requirements[0].band, Band::Exceptional);
    let damage = e
        .layers
        .iter()
        .find(|a| a.profile == application::mechanical_discovery::MechanicalProfile::Damage)
        .unwrap();
    assert!(
        !damage
            .layers
            .iter()
            .any(|l| l.components.contains(&M::WeakenEnemyAttack))
    );
}

#[test]
fn tanking_atk_def_respects_magnitude_and_orders_equal_bands_by_geometric_balance() {
    use application::mechanical_discovery::{MechanicalLayer, MechanicalMetric};
    let q = GearRequest {
        layer: Some(MechanicalLayer::AttackDefense),
        ..query(EntityKind::Accessory, vec![GearProfile::Tanking])
    };
    let response = index().discover_gear(&q).unwrap();
    let ids = [
        "accessory_set:flamvell",
        "accessory_set:yaksa",
        "accessory_set:sand_burial",
    ];
    let positions: Vec<_> = ids
        .iter()
        .map(|id| {
            response
                .cards
                .iter()
                .position(|c| c.entity.id.0 == *id)
                .unwrap()
        })
        .collect();
    assert!(positions[0] < positions[1] && positions[1] < positions[2]);
    for (id, expected_defense, expected_suppression) in [
        (ids[0], 100. / 37.5, 1.),
        (ids[1], 99. / 37.5, 1.),
        (ids[2], 50. / 37.5, 32. / 25.),
    ] {
        let e = index().explain_gear(&ContentId(id.into()), &q).unwrap();
        assert_eq!(e.card.requirements[0].band, Band::VeryHigh);
        let t = e.card.atk_def_tie_break.as_ref().unwrap();
        assert!((t.defense_ratio - expected_defense).abs() < 1e-9);
        assert!((t.suppression_ratio - expected_suppression).abs() < 1e-9);
        assert!((t.index - (expected_defense * expected_suppression).sqrt()).abs() < 1e-9);
        assert_eq!(
            serde_json::to_value(&e.card).unwrap(),
            serde_json::to_value(
                &response.cards[positions[ids.iter().position(|x| *x == id).unwrap()]]
            )
            .unwrap()
        );
        if id == ids[2] {
            let value = e
                .values
                .iter()
                .find(|v| v.metric == MechanicalMetric::WeakenEnemyAttack)
                .unwrap();
            assert_eq!(value.general_floor, 32.);
            assert_eq!(value.band, Band::VeryHigh);
            // The percentile is Exceptional, but ratio 1.28 satisfies only Very High.
            let n = serde_json::to_value(value.normalization.as_ref().unwrap()).unwrap();
            assert_eq!(n["band_by_percentile"], "EXCEPTIONAL");
            assert_eq!(n["band_by_ratio"], "VERY_HIGH");
            assert_eq!(n["robust_outlier"], true);
        }
    }
    // The tie-break is specific to this comparison, not mixed profiles or other layers.
    for other in [
        GearRequest {
            layer: None,
            ..q.clone()
        },
        GearRequest {
            layer: Some(MechanicalLayer::DrAir),
            ..q.clone()
        },
        GearRequest {
            layer: Some(MechanicalLayer::FinalDamage),
            ..q.clone()
        },
        GearRequest {
            profiles: vec![GearProfile::Damage],
            ..q.clone()
        },
        GearRequest {
            profiles: vec![GearProfile::Tanking, GearProfile::AntiControl],
            ..q.clone()
        },
    ] {
        assert!(
            index()
                .discover_gear(&other)
                .unwrap()
                .cards
                .iter()
                .all(|c| c.atk_def_tie_break.is_none())
        );
    }
    let arcane = index()
        .explain_gear(
            &ContentId("accessory_set:arcane".into()),
            &GearRequest {
                layer: Some(MechanicalLayer::DrAir),
                ..q
            },
        )
        .unwrap();
    assert_eq!(arcane.card.requirements[0].band, Band::Exceptional);
}

#[test]
fn active_catalogue_changes_rebuild_category_references_and_do_not_force_exceptional() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let mut snapshot = load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone();
    // A small real pool must remain unbanded rather than declaring its strongest set Exceptional.
    let mut kept = 0;
    snapshot.contents.retain(|c| {
        if matches!(c, domain::Content::EquipmentSetDefinition(_)) {
            kept += 1;
            kept <= 2
        } else {
            true
        }
    });
    snapshot.revision += 1;
    let reduced = DiscoveryIndex::build(Arc::new(snapshot));
    let response = reduced
        .discover_gear(&query(EntityKind::Equipment, vec![GearProfile::Damage]))
        .unwrap();
    assert_eq!(response.evaluated, 2);
    assert!(response.cards.is_empty());
    assert_ne!(
        response.catalogue,
        index()
            .discover_gear(&query(EntityKind::Equipment, vec![GearProfile::Damage]))
            .unwrap()
            .catalogue
    );
    // An archived set leaves both the result list and its calibration population.
    let mut snapshot = load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone();
    snapshot.archived.insert("accessory_set:summoning".into());
    snapshot.revision += 1;
    let updated = DiscoveryIndex::build(Arc::new(snapshot));
    let q = query(EntityKind::Accessory, vec![GearProfile::AntiControl]);
    let after = updated.discover_gear(&q).unwrap();
    assert_eq!(after.evaluated, 48);
    assert!(
        after
            .cards
            .iter()
            .all(|c| c.entity.id.0 != "accessory_set:summoning")
    );
    assert!(
        updated
            .explain_gear(&ContentId("accessory_set:summoning".into()), &q)
            .is_err()
    );
    let before = index().discover_gear(&q).unwrap();
    assert!(after.cards.iter().any(|card| {
        before
            .cards
            .iter()
            .find(|old| old.entity.id == card.entity.id)
            .is_some_and(|old| {
                serde_json::to_value(&old.requirements[0].normalization).unwrap()
                    != serde_json::to_value(&card.requirements[0].normalization).unwrap()
            })
    }));
}
