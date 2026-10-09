use application::mechanical_discovery::Side;
use application::{
    catalogue::load_catalogue, mechanical_cc, mechanical_discovery::*, strategic_discovery::*,
};
use domain::*;
use engine::{ninja_build::ninja_actor, strategic::Band};
use serde_json::json;
use std::{
    path::Path,
    sync::{Arc, OnceLock},
};

fn snapshot() -> &'static application::catalogue::CatalogueSnapshot {
    static SNAPSHOT: OnceLock<application::catalogue::CatalogueSnapshot> = OnceLock::new();
    SNAPSHOT.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
        load_catalogue(&root, &root.join("catalogue.json"))
            .unwrap()
            .snapshot()
            .clone()
    })
}
fn index() -> &'static DiscoveryIndex {
    static INDEX: OnceLock<DiscoveryIndex> = OnceLock::new();
    INDEX.get_or_init(|| DiscoveryIndex::build(Arc::new(snapshot().clone())))
}

#[test]
fn original_common_minimum_filters_and_orders_cc_and_mixed_profiles() {
    let query = |profiles: &[&str], minimum: &str, k: Option<usize>| {
        let request = q(
            json!({"profiles":profiles,"min_band":minimum,"stage":"MAX","impact":"SELF_ONLY","match_count":k}),
        );
        assert!(request.profile_minimums.is_empty());
        index()
            .discover_mechanical(&request, &CurrentStages::default())
            .unwrap()
    };
    for (minimum, expected) in [("MODERATE", 32), ("HIGH", 18), ("VERY_HIGH", 7)] {
        let result = query(&["CC_APPLICATION"], minimum, None);
        assert_eq!(result.total, expected, "{minimum}");
        assert!(result.cards.iter().all(|c| c.fulfillment.met == 1));
        assert!(result.cards.windows(2).all(
            |p| p[0].fulfillment.requirements[0].band >= p[1].fulfillment.requirements[0].band
        ));
        if minimum == "VERY_HIGH" {
            assert_eq!(
                result
                    .cards
                    .iter()
                    .filter(|c| c.fulfillment.requirements[0].band == Band::Exceptional)
                    .count(),
                2
            );
        }
    }
    assert_eq!(query(&["CC_BOOST"], "VERY_HIGH", None).total, 0);
    assert_eq!(query(&["CC_APPLICATION"], "MINOR", None).total, 47);
    assert_eq!(query(&["TANKING"], "VERY_HIGH", None).total, 12);
    let application = query(&["CC_APPLICATION"], "VERY_HIGH", None);
    let damage = query(&["DAMAGE"], "VERY_HIGH", None);
    let mixed = query(&["DAMAGE", "CC_APPLICATION"], "VERY_HIGH", None);
    for card in &mixed.cards {
        assert_eq!(card.fulfillment.met, 2);
        assert!(
            application
                .cards
                .iter()
                .any(|c| c.entity.id == card.entity.id)
        );
        assert!(damage.cards.iter().any(|c| c.entity.id == card.entity.id));
        assert!(
            card.fulfillment
                .requirements
                .iter()
                .all(|r| r.minimum == Band::VeryHigh && r.band >= Band::VeryHigh)
        );
    }
    let any = query(&["DAMAGE", "CC_APPLICATION"], "VERY_HIGH", Some(1));
    assert!(
        any.cards
            .iter()
            .all(|c| c.fulfillment.met >= 1 && c.fulfillment.present == 2)
    );
    assert!(
        mixed
            .cards
            .iter()
            .all(|c| any.cards.iter().any(|a| a.entity.id == c.entity.id))
    );
    query(&["TANKING", "CC_APPLICATION"], "MINOR", Some(1));
}
fn ninja(name: &str) -> &'static NinjaDefinition {
    snapshot()
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.name == name => Some(n),
            _ => None,
        })
        .unwrap()
}
fn own(name: &str, nature: Nature) -> mechanical_cc::MechanicalCcContext {
    mechanical_cc::context(
        index(),
        &ninja(name).id,
        &Stage("BASE".into()),
        nature,
        None,
    )
    .unwrap()
}
fn pair(source: &str, receiver: &str, nature: Nature) -> mechanical_cc::MechanicalCcContext {
    let n = ninja(receiver);
    let actor = ninja_actor(
        n,
        &ProfileNinja {
            character_id: n.id.clone(),
            nature,
            awakening_stage: Stage("BASE".into()),
            opponent: None,
        },
    );
    mechanical_cc::context(
        index(),
        &ninja(source).id,
        &Stage("BASE".into()),
        Nature::Water,
        Some((&actor, &Stage("BASE".into()))),
    )
    .unwrap()
}
fn q(value: serde_json::Value) -> MechanicalRequest {
    serde_json::from_value(value).unwrap()
}

#[test]
fn compatible_own_auras_increase_only_rate_based_attempts_once() {
    for (name, points) in [
        ("Shikamaru Nara", 10.),
        ("Mitarashi Anko", 5.),
        ("Kamado Nezuko", 25.),
    ] {
        let c = own(name, Nature::Water);
        assert!(!c.own_rates.is_empty());
        assert!(
            c.own_rates
                .iter()
                .all(|r| r.own_points == points && r.nominal_points == r.base_points + points),
            "{name}: {:?}",
            c.own_rates
        );
    }
    assert!(
        own("Kamado Nezuko", Nature::Fire)
            .own_rates
            .iter()
            .all(|r| r.own_points == 0.)
    );
    let nezuko = own("Kamado Nezuko", Nature::Water);
    assert_eq!(nezuko.own_rates.len(), 2);
    assert!(
        nezuko
            .application
            .applications
            .iter()
            .any(|a| matches!(a.attempt.application, CcApplicationMode::Direct))
    );
}
#[test]
fn boosting_another_ally_excludes_self_only_and_direct_only() {
    assert!(!pair("Shikamaru Nara", "Mitarashi Anko", Nature::Water).boost_present);
    assert!(!pair("Mitarashi Anko", "Shikamaru Nara", Nature::Water).boost_present);
    assert!(pair("Kamado Nezuko", "Shikamaru Nara", Nature::Water).boost_present);
    assert_eq!(
        pair("Kamado Nezuko", "Shikamaru Nara", Nature::Water).boost_points,
        Some(25.)
    );
    assert!(!pair("Kamado Nezuko", "Hotaru", Nature::Water).boost_present);
    assert!(!pair("Kamado Nezuko", "Shikamaru Nara", Nature::Fire).boost_present);
}

#[test]
fn normalized_ranked_enemy_resistance_documentation_is_potential_boost_not_global_or_anti_control()
{
    let result = pair("Hinata (Soccer Star)", "Shikamaru Nara", Nature::Water);
    assert!(result.boost_present);
    assert_eq!(result.boost_points, Some(0.));
    assert_eq!(result.documented_boosts.len(), 1);
    let evidence = &result.documented_boosts[0];
    assert_eq!(evidence.points, 5.);
    assert_eq!(evidence.target.side, domain::Side::Enemy);
    assert_eq!(evidence.target.selection, Selection::Highest);
    assert_eq!(
        evidence.target.ranking_key.as_deref(),
        Some("stat:control_resistance")
    );
    assert_eq!(evidence.tie_policy, "UNKNOWN");
    assert!(!pair("Hinata (Soccer Star)", "Hotaru", Nature::Water).boost_present);
    assert!(result.own_rates.is_empty());
    assert_eq!(
        pair("Hinata the Last", "Shikamaru Nara", Nature::Water).boost_points,
        Some(30.)
    );
}
#[test]
fn all_nominal_applications_and_choices_remain_declarative() {
    let mut count = 0;
    let mut states = std::collections::BTreeSet::new();
    let mut groups = std::collections::BTreeSet::new();
    for n in snapshot().contents.iter().filter_map(|c| {
        if let Content::NinjaDefinition(n) = c {
            Some(n)
        } else {
            None
        }
    }) {
        let c = own(&n.name, Nature::Water);
        for a in &c.application.applications {
            count += 1;
            states.insert(a.status_id.clone());
            if let Some(g) = &a.attempt.choice {
                groups.insert(g.group_id.clone());
            }
        }
    }
    assert_eq!((count, states.len(), groups.len()), (93, 18, 9));
    for name in ["Baryon Naruto", "Kurotsuchi"] {
        assert_eq!(
            own(name, Nature::Water).application.units[0].possible_attempts,
            2
        );
    }
    let hotaru = own("Hotaru", Nature::Water);
    assert!(hotaru.own_rates.is_empty());
    assert_eq!(hotaru.application.units[0].attempts_without_proc, 1);
    assert_eq!(hotaru.application.units[0].possible_attempts, 2);
    assert_eq!(
        hotaru
            .application
            .applications
            .iter()
            .filter(|a| a.atom.availability.chance == Some(35.0))
            .count(),
        1
    );
    assert_eq!(
        own("Daiguren Toshiro", Nature::Water).application.role,
        Some(NinjaRole::Assaulter)
    );
}
#[test]
fn anti_control_layers_are_invariant_including_attack_defense() {
    let mut request = q(
        json!({"profiles":["ANTI_CONTROL"],"min_band":"MODERATE","stage":"MAX","impact":"SELF_ONLY"}),
    );
    let expected = serde_json::to_value(
        index()
            .discover_mechanical(&request, &CurrentStages::default())
            .unwrap()
            .cards,
    )
    .unwrap();
    for layer in [
        MechanicalLayer::DrAir,
        MechanicalLayer::FinalDamage,
        MechanicalLayer::AttackDefense,
    ] {
        request.layer = Some(layer);
        assert_eq!(
            serde_json::to_value(
                index()
                    .discover_mechanical(&request, &CurrentStages::default())
                    .unwrap()
                    .cards
            )
            .unwrap(),
            expected
        );
    }
}
#[test]
fn cc_application_has_fixed_own_scope_and_real_adaptive_bands() {
    let mut request = q(
        json!({"profiles":["CC_APPLICATION"],"min_band":"HIGH","profile_minimums":{"CC_APPLICATION":"MINOR"},"stage":"BASE"}),
    );
    let baseline = index()
        .discover_mechanical(&request, &CurrentStages::default())
        .unwrap();
    assert_eq!(baseline.total, 47);
    assert!(baseline.cards.iter().all(|c| c.fulfillment.total == 1
        && c.fulfillment.pending == 0
        && c.fulfillment.met == 1
        && c.fulfillment.requirements[0].side == Side::SelfOnly));
    let nezu = baseline
        .cards
        .iter()
        .find(|c| c.entity.name == "Kamado Nezuko")
        .unwrap();
    assert!(
        nezu.witnesses[0]
            .cc
            .as_ref()
            .unwrap()
            .own_rates
            .iter()
            .all(|r| r.own_points == 25.)
    );
    for impact in [
        RecipientMode::Allies,
        RecipientMode::SelfOnly,
        RecipientMode::SelfAndAllies,
    ] {
        request.impact = impact;
        request.layer = Some(MechanicalLayer::AttackDefense);
        assert_eq!(
            serde_json::to_value(
                index()
                    .discover_mechanical(&request, &CurrentStages::default())
                    .unwrap()
                    .cards
            )
            .unwrap(),
            serde_json::to_value(&baseline.cards).unwrap()
        );
    }
    request.include_unclassified = false;
    assert_eq!(
        index()
            .discover_mechanical(&request, &CurrentStages::default())
            .unwrap()
            .total,
        47
    );
}
#[test]
fn mixed_profile_minimums_and_effective_scopes_are_independent() {
    let mut request = q(
        json!({"profiles":["DAMAGE","CC_APPLICATION"],"min_band":"MODERATE","profile_minimums":{"DAMAGE":"VERY_HIGH","CC_APPLICATION":"HIGH"},"impact":"ALLIES","layer":"ATTACK_DEFENSE","stage":"MAX","include_unclassified":true}),
    );
    let result = index()
        .discover_mechanical(&request, &CurrentStages::default())
        .unwrap();
    let numeric = q(
        json!({"profiles":["DAMAGE"],"min_band":"VERY_HIGH","impact":"ALLIES","layer":"ATTACK_DEFENSE","stage":"MAX"}),
    );
    let expected = index()
        .discover_mechanical(&numeric, &CurrentStages::default())
        .unwrap();
    let cc_only = index()
        .discover_mechanical(
            &q(json!({"profiles":["CC_APPLICATION"],"min_band":"HIGH","stage":"MAX"})),
            &CurrentStages::default(),
        )
        .unwrap();
    let cc_ids: std::collections::BTreeSet<_> =
        cc_only.cards.iter().map(|c| c.entity.id.clone()).collect();
    let expected: std::collections::BTreeSet<_> = expected
        .cards
        .iter()
        .filter(|c| cc_ids.contains(&c.entity.id))
        .map(|c| c.entity.id.clone())
        .collect();
    assert_eq!(
        result
            .cards
            .iter()
            .map(|c| c.entity.id.clone())
            .collect::<std::collections::BTreeSet<_>>(),
        expected
    );
    request
        .profile_minimums
        .insert(MechanicalProfile::Damage, Band::Moderate);
    let result = index()
        .discover_mechanical(&request, &CurrentStages::default())
        .unwrap();
    assert!(!result.cards.is_empty());
    for c in result.cards {
        assert_eq!(c.fulfillment.total, 2);
        let damage = c
            .fulfillment
            .requirements
            .iter()
            .find(|r| r.profile == MechanicalProfile::Damage)
            .unwrap();
        assert_eq!(damage.side, Side::Allies);
        assert_eq!(damage.minimum, Band::Moderate);
        assert!(damage.meets_minimum);
        let cc = c
            .fulfillment
            .requirements
            .iter()
            .find(|r| r.profile == MechanicalProfile::CcApplication)
            .unwrap();
        assert_eq!(cc.side, Side::SelfOnly);
        assert_eq!(cc.minimum, Band::High);
        assert!(!cc.calibration_pending);
        assert!(cc.meets_minimum);
    }
}
#[test]
fn override_validation_and_current_do_not_invent_contexts() {
    let bad =
        q(json!({"profiles":["DAMAGE"],"min_band":"HIGH","profile_minimums":{"CC_BOOST":"HIGH"}}));
    assert!(
        index()
            .discover_mechanical(&bad, &CurrentStages::default())
            .is_err()
    );
    let current = q(
        json!({"profiles":["CC_APPLICATION","CC_BOOST"],"min_band":"HIGH","stage":"CURRENT","include_unclassified":true}),
    );
    assert_eq!(
        index()
            .discover_mechanical(&current, &CurrentStages::default())
            .unwrap()
            .total,
        0
    );
}

#[test]
fn boost_scope_and_joint_cc_profiles_do_not_duplicate_requirements() {
    let request = q(
        json!({"profiles":["CC_APPLICATION","CC_BOOST"],"min_band":"HIGH","profile_minimums":{"CC_BOOST":"MINOR"},"stage":"BASE","impact":"SELF_AND_ALLIES","layer":"ATTACK_DEFENSE"}),
    );
    let result = index()
        .discover_mechanical(&request, &CurrentStages::default())
        .unwrap();
    assert!(!result.cards.is_empty());
    assert!(
        !result
            .cards
            .iter()
            .any(|c| c.entity.name == "Shikamaru Nara" || c.entity.name == "Mitarashi Anko")
    );
    assert!(
        result
            .cards
            .iter()
            .any(|c| c.entity.name == "Kamado Nezuko")
    );
    let nezuko = result
        .cards
        .iter()
        .find(|c| c.entity.name == "Kamado Nezuko")
        .unwrap();
    for witness in &nezuko.witnesses {
        let cc = witness.cc.as_ref().unwrap();
        assert!(
            cc.own_rates.iter().all(|r| r.nominal_points == 115.),
            "Joint context must retain Nezuko's compatible own aura"
        );
        for a in [&cc.application_assessment, &cc.boost_assessment]
            .into_iter()
            .flatten()
        {
            assert_eq!(
                a.witness.source_nature,
                serde_json::to_value(cc.source_nature)
                    .unwrap()
                    .as_str()
                    .unwrap()
            );
        }
        if cc.boost.is_some() {
            let mut actual = cc.clone();
            actual.application_assessment = None;
            actual.boost_assessment = None;
            actual.boost_feasibility = None;
            let expected = mechanical_cc::context(
                index(),
                &nezuko.entity.id,
                &nezuko.stage,
                cc.source_nature,
                Some((&witness.recipient, cc.receiver_stage.as_ref().unwrap())),
            )
            .unwrap();
            assert_eq!(
                serde_json::to_value(actual).unwrap(),
                serde_json::to_value(expected).unwrap(),
                "Reused pair must equal the direct engine query"
            );
        }
    }
    assert!(result.cards.iter().all(|c| {
        c.fulfillment.total == 2
            && c.fulfillment.pending == 0
            && c.fulfillment.met == 2
            && c.fulfillment
                .requirements
                .iter()
                .filter(|r| r.profile == MechanicalProfile::CcBoost && r.side == Side::Allies)
                .count()
                == 1
    }));
    let mut numeric = request.clone();
    numeric.profiles = vec![MechanicalProfile::Damage, MechanicalProfile::CcBoost];
    numeric.profile_minimums.clear();
    numeric.impact = RecipientMode::SelfOnly;
    numeric.min_band = Band::Moderate;
    numeric.layer = None;
    let result = index()
        .discover_mechanical(&numeric, &CurrentStages::default())
        .unwrap();
    assert!(!result.cards.is_empty());
    assert!(result.cards.iter().all(|c| {
        c.fulfillment.total == 2
            && c.fulfillment
                .requirements
                .iter()
                .any(|r| r.profile == MechanicalProfile::Damage && r.side == Side::SelfOnly)
    }));
}

#[test]
fn relative_opening_keeps_role_agility_growth_and_speed_separate() {
    let shika = own("Shikamaru Nara", Nature::Water);
    let toshiro = own("Daiguren Toshiro", Nature::Water);
    let comparison = shika.opening_comparison.unwrap();
    assert_eq!(comparison.growth.value, 46.);
    assert_eq!(comparison.agility.value, 46000.);
    assert_eq!(comparison.growth.dealer_peers, 47);
    assert!(comparison.growth.role_peers > 3);
    assert!(comparison.growth.role_percentile > 0.9);
    assert!(toshiro.application.dealer);
    assert!(!toshiro.application.supporter_speed_advantage);
    assert_eq!(toshiro.opening_comparison.unwrap().growth.value, 35.);
    assert!(
        shika
            .application
            .opening_modifiers
            .iter()
            .all(|c| { !c.opening || c.atom.availability.trigger == "ALWAYS" })
    );
}

#[test]
fn enemy_nature_restrictions_require_target_overlap_not_recipient_build_nature() {
    let mut data = snapshot().clone();
    for c in &mut data.contents {
        let Content::NinjaDefinition(n) = c else {
            continue;
        };
        if n.name == "Cyber Naruto" {
            for e in &mut n.talent.effects {
                for a in &mut e.actions {
                    if let EffectAction::ModifyStat { stat_id, value, .. } = a
                        && stat_id.0 == "stat:control_rate"
                    {
                        *stat_id = StatId("stat:control_resistance".into());
                        *value = -value.abs();
                        e.target.side = domain::Side::Enemy;
                        e.target.natures = vec![Nature::Fire];
                        e.target.roles.clear();
                        e.target.genders.clear();
                        e.target.include_self = false;
                    }
                }
            }
        }
        if n.name == "Shikamaru Nara" {
            for skill in &mut n.skills {
                for e in &mut skill.effects {
                    e.target.natures = vec![Nature::Water];
                }
            }
        }
    }
    let receiver = ninja_actor(
        ninja("Shikamaru Nara"),
        &ProfileNinja {
            character_id: ninja("Shikamaru Nara").id.clone(),
            nature: Nature::Water,
            awakening_stage: Stage("BASE".into()),
            opponent: None,
        },
    );
    let check = |snapshot| {
        mechanical_cc::context(
            &DiscoveryIndex::build(Arc::new(snapshot)),
            &ninja("Cyber Naruto").id,
            &Stage("BASE".into()),
            Nature::None,
            Some((&receiver, &Stage("BASE".into()))),
        )
        .unwrap()
    };
    assert!(!check(data.clone()).boost_present);
    for c in &mut data.contents {
        if let Content::NinjaDefinition(n) = c
            && n.name == "Shikamaru Nara"
        {
            for skill in &mut n.skills {
                for e in &mut skill.effects {
                    e.target.natures = vec![Nature::Fire];
                }
            }
        }
    }
    let result = check(data);
    assert!(result.boost_present); // the ally build remains WATER; the enemy selector is FIRE
    assert_eq!(result.boost_points, Some(0.)); // restricted enemies are never a global ready shift
}

#[test]
fn five_profiles_keep_eight_natural_requirements_and_coherent_proofs() {
    let request = q(
        json!({"profiles":["TANKING","DAMAGE","ANTI_CONTROL","CC_APPLICATION","CC_BOOST"],"min_band":"MODERATE","match_count":1,"stage":"MAX","impact":"SELF_AND_ALLIES","include_unclassified":true}),
    );
    let result = index()
        .discover_mechanical(&request, &CurrentStages::default())
        .unwrap();
    assert!(!result.cards.is_empty());
    for card in &result.cards {
        assert_eq!(card.fulfillment.total, 8);
        assert_eq!(card.fulfillment.present, 8);
        assert_eq!(card.fulfillment.pending, 0);
        assert_eq!(
            card.fulfillment
                .requirements
                .iter()
                .filter(|r| r.profile.is_cc())
                .count(),
            2
        );
        let cc: Vec<_> = card
            .witnesses
            .iter()
            .filter_map(|w| w.cc.as_ref())
            .collect();
        assert!(
            cc.windows(2)
                .all(|pair| pair[0].source_nature == pair[1].source_nature)
        );
    }
    let card = &result.cards[0];
    let explanation = index()
        .explain_mechanical(&card.entity.id, &card.stage, &request)
        .unwrap();
    let mut wire = compact_explanation(&explanation).unwrap();
    let atoms = wire.as_object_mut().unwrap().remove("atoms").unwrap();
    let evidence = wire.as_object_mut().unwrap().remove("cc_evidence").unwrap();
    fn restore(v: &mut serde_json::Value, atoms: &serde_json::Value, evidence: &serde_json::Value) {
        if let Some(i) = v.get("$cc_evidence").and_then(|i| i.as_u64()) {
            *v = evidence[i as usize].clone();
            restore(v, atoms, evidence);
            return;
        }
        match v {
            serde_json::Value::Object(fields) => {
                for (k, value) in fields {
                    if k == "atom" && value.is_number() {
                        *value = atoms[value.as_u64().unwrap() as usize].clone();
                    } else {
                        restore(value, atoms, evidence);
                    }
                }
            }
            serde_json::Value::Array(a) => {
                for value in a {
                    restore(value, atoms, evidence);
                }
            }
            _ => {}
        }
    }
    restore(&mut wire, &atoms, &evidence);
    assert_eq!(
        wire,
        serde_json::to_value(&explanation).unwrap(),
        "Shared CC transport must be lossless"
    );
    for (w, e) in explanation.witnesses.iter().zip(&explanation.envelopes) {
        assert_eq!(
            w.cc.as_ref().map(|c| c.source_nature),
            explanation.cc_source_nature
        );
        assert_eq!(w.recipient.character_id, e.recipient.character_id);
        assert_eq!(w.recipient.nature, e.recipient.nature);
        assert!(
            e.scenarios
                .iter()
                .all(|s| s.impact.context.recipient.character_id == w.recipient.character_id)
        );
        if let Some(cc) = &w.cc
            && cc.boost_present
        {
            assert_eq!(
                cc.receiver_stage,
                Some(
                    index()
                        .engine()
                        .signals(&w.recipient.character_id)
                        .unwrap()
                        .stage
                        .clone()
                )
            );
        }
    }
}
