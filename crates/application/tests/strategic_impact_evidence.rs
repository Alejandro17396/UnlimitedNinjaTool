use application::{
    catalogue::*, strategic_discovery::*, strategic_impact::NinjaRoleFilter,
    strategic_impact_evidence::*,
};
use domain::*;
use engine::strategic::EntityKind;
use engine::strategic::*;
use std::{
    path::Path,
    sync::{Arc, OnceLock},
    time::Instant,
};

fn snapshot() -> CatalogueSnapshot {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone()
}
fn index() -> &'static DiscoveryIndex {
    static I: OnceLock<DiscoveryIndex> = OnceLock::new();
    I.get_or_init(|| DiscoveryIndex::build(Arc::new(snapshot())))
}
fn id(name: &str) -> ContentId {
    index()
        .engine()
        .entities()
        .iter()
        .find(|s| s.entity.name == name)
        .unwrap()
        .entity
        .id
        .clone()
}
fn explain(name: &str, tier: Tier) -> Explanation {
    index()
        .explain(&ExplainRequest {
            id: id(name),
            stage: None,
            tier,
            lens: None,
            reference_stage: Some(StageChoice::Max),
        })
        .unwrap()
}
fn evidence(name: &str) -> MechanicalImpactEvidence {
    explain(name, Tier::Base).mechanical_impact.unwrap()
}
fn maximum(e: &RecipientEvidence, metric: ImpactMetric) -> &EvidenceMaximum {
    e.maxima.iter().find(|m| m.metric == metric).unwrap()
}
fn value(w: &EvidenceWitness, metric: ImpactMetric) -> f64 {
    w.metrics.iter().find(|m| m.metric == metric).unwrap().value
}
fn best(e: &RecipientEvidence, m: ImpactMetric) -> f64 {
    maximum(e, m).value
}

#[test]
fn ten_required_cases_keep_certified_mechanics_costs_and_nature() {
    use ImpactMetric::*;
    for (name, air, hp, cc) in [
        ("Shodai Hokage", 140., 100., 70.),
        ("Uchiha Madara (Moon's Eye)", 115., 100., 70.),
        ("Orochimaru (Akatsuki)", 82., 100., 25.),
        ("Jugo Sage", 90., 140., 60.),
        ("Otsutsuki Jigen", 60., 105., 80.),
        ("Utakata", 65., 110., 30.),
        ("Hyūga Neji", 110., 95., 30.),
        ("Sakon Ukon", 135., 90., 0.),
        ("Kakashi (Kamui)", 115., 95., 80.),
        ("Karin (Guyver)", 100., 85., 55.),
    ] {
        let e = evidence(name);
        assert_eq!(best(&e.self_evidence, DrAirDefensive), air, "{name}");
        assert_eq!(best(&e.self_evidence, HpSurvivability), hp, "{name}");
        assert_eq!(best(&e.self_evidence, AntiControl), cc, "{name}");
        assert!(e.atoms.iter().all(|a| a.atom.entity_id == e.source.id));
    }
    let shodai = evidence("Shodai Hokage");
    assert_eq!(best(&shodai.ally_evidence, DrAirDefensive), 70.);
    let w = &shodai.self_evidence.witnesses
        [maximum(&shodai.self_evidence, DrAirDefensive).witness_indices[0]];
    assert_eq!(
        w.metrics
            .iter()
            .find(|m| m.metric == DrAirDefensive)
            .unwrap()
            .parts
            .iter()
            .map(|p| p.signed_shift)
            .collect::<Vec<_>>(),
        vec![70., 40., 30.]
    );
    let madara = evidence("Uchiha Madara (Moon's Eye)");
    let m = maximum(&madara.self_evidence, AntiControl);
    assert_eq!(
        m.natures,
        vec![Nature::Fire, Nature::Earth, Nature::Thunder]
    );
    assert_eq!(m.nature_independent_value, Some(45.));
    let rank = m.within_role.as_ref().unwrap();
    assert_eq!(
        (rank.rank_first, rank.rank_last, rank.total_candidates),
        (1, 1, 38)
    );
    let jugo = evidence("Jugo Sage");
    assert_eq!(best(&jugo.self_evidence, FinalDamageDefensive), 0.);
    assert_eq!(best(&jugo.ally_evidence, FinalDamageDefensive), 30.);
    assert!(jugo.ally_evidence.witnesses.iter().all(|w| {
        w.equivalent_recipients
            .iter()
            .all(|a| a.role != NinjaRole::Vanguard)
    }));
    let utakata = evidence("Utakata");
    assert_eq!(
        maximum(&utakata.self_evidence, AntiControl).natures,
        vec![Nature::Water]
    );
    assert_eq!(best(&utakata.ally_evidence, AntiControl), 30.);
    let kakashi = evidence("Kakashi (Kamui)");
    assert_eq!(best(&kakashi.ally_evidence, AntiControl), 35.);
    assert!(
        kakashi
            .ally_evidence
            .witnesses
            .iter()
            .any(|w| w.context.recipient.role == NinjaRole::Assaulter
                && value(w, AntiControl) == 25.)
    );
    let karin = evidence("Karin (Guyver)");
    let w = &karin.self_evidence.witnesses[0];
    assert_eq!(
        w.metrics
            .iter()
            .find(|m| m.metric == HpSurvivability)
            .unwrap()
            .parts
            .iter()
            .map(|p| p.signed_shift)
            .collect::<Vec<_>>(),
        vec![60., 50., -25.]
    );
    assert_eq!(
        w.metrics
            .iter()
            .find(|m| m.metric == DrAirDefensive)
            .unwrap()
            .parts
            .iter()
            .map(|p| p.signed_shift)
            .collect::<Vec<_>>(),
        vec![75., 40., -15.]
    );
}

#[test]
fn automatic_allies_are_real_distinct_metadata_preserving_and_have_no_external_kit() {
    let snapshot = snapshot();
    let e = evidence("Kakashi (Kamui)");
    for w in &e.ally_evidence.witnesses {
        for a in &w.equivalent_recipients {
            let n = snapshot
                .contents
                .iter()
                .find_map(|c| match c {
                    Content::NinjaDefinition(n) if n.id == a.character_id => Some(n),
                    _ => None,
                })
                .unwrap();
            assert_ne!(a.character_id, e.source.id);
            assert_eq!(a.role, n.role);
            assert_eq!(a.gender, n.gender);
            assert_eq!(a.combat_type, n.combat_type);
            assert_eq!(a.character_group_ids, n.character_group_ids);
            assert!(!a.is_main_character);
            assert!(a.active && a.alive);
            assert!(
                w.metrics
                    .iter()
                    .flat_map(|m| &m.parts)
                    .all(|p| e.atoms[p.atom].atom.entity_id == e.source.id)
            );
        }
    }
    assert_eq!(best(&e.ally_evidence, ImpactMetric::AntiControl), 35.); // never + external Support bonus
    assert_eq!(e.diagnostics.compatible_recipients, 80);
    assert_eq!(e.diagnostics.recipient_contexts_examined, 480);
}

#[test]
fn paired_witnesses_share_opponent_and_sakon_scenarios_never_union_fire_and_wind() {
    let e = evidence("Sakon Ukon");
    assert_eq!(best(&e.self_evidence, ImpactMetric::AntiControl), 0.);
    for p in &e.pairs {
        let s = &e.self_evidence.witnesses[p.self_witness];
        let a = &e.ally_evidence.witnesses[p.ally_witness];
        assert_eq!(
            serde_json::to_value(&s.context.opponent).unwrap(),
            serde_json::to_value(&a.context.opponent).unwrap()
        );
        assert!(s.context.opponent.is_none());
    }
    let mut fire = false;
    let mut wind = false;
    for scenario in &e.opponent_scenarios {
        for w in &scenario.self_evidence.witnesses {
            let atk = w.attack_defense.iter().any(|p| {
                p.component == AttackDefenseComponent::EnemyAttackChange
                    && e.atoms[p.atom].atom.value == Some(-50.)
            });
            let cc = value(w, ImpactMetric::AntiControl);
            assert!(!(atk && cc > 0.));
            if scenario.opponent.nature == Nature::Fire {
                fire = true;
                assert!(atk);
                assert_eq!(cc, 0.);
            }
            if scenario.opponent.nature == Nature::Wind {
                wind = true;
                assert!(!atk);
                assert_eq!(cc, 30.);
            }
        }
    }
    assert!(fire && wind);
}

#[test]
fn potential_is_evidence_only_and_vector_never_becomes_a_total() {
    let e = explain("Orochimaru (Akatsuki)", Tier::Potential)
        .mechanical_impact
        .unwrap();
    let w = &e.self_evidence.witnesses[0];
    assert!(
        w.attack_defense
            .iter()
            .any(|p| e.atoms[p.atom].atom.value == Some(50.))
    );
    assert!(
        w.attack_defense
            .iter()
            .any(|p| e.atoms[p.atom].atom.value == Some(-35.))
    );
    assert!(
        w.robustness
            .iter()
            .any(|p| e.atoms[p.atom].atom.value == Some(20.))
    );
    for witness in &e.ally_evidence.witnesses {
        assert!(
            witness
                .metrics
                .iter()
                .flat_map(|m| &m.parts)
                .all(|p| matches!(
                    e.atoms[p.atom].atom.availability.level,
                    AvailabilityLevel::Static | AvailabilityLevel::Formation
                ))
        );
    }
    assert!(e.atoms.iter().any(|a| a.atom.value == Some(50.)
        && a.atom.availability.level == AvailabilityLevel::Conditional));
    let json = serde_json::to_value(&e).unwrap();
    assert_eq!(json["model_version"], MODEL_VERSION);
    assert_eq!(json["opponent_policy"], "UNSPECIFIED");
    assert_eq!(json["opponent_policy_provisional"], true);
    assert!(json.get("band").is_none());
    assert!(json.get("minimum").is_none());
    assert!(json["self_evidence"]["witnesses"][0]["attack_defense"].is_array());
    assert!(json["atoms"][0]["atom"]["provenance"].is_object());
}

#[test]
fn role_filters_only_output_and_gear_and_search_remain_legacy() {
    let q = DiscoveryRequest {
        control: None,
        profiles: vec![StrategicProfile::Tanking, StrategicProfile::AntiControl],
        min_band: Band::High,
        tier: Tier::Base,
        lens: None,
        stage: StageChoice::Max,
        kind: EntityKind::Ninja,
        role: NinjaRoleFilter::All,
    };
    let before = index().discover(&q, &CurrentStages::default()).unwrap();
    let profiles_before: Vec<_> = index()
        .engine()
        .entities()
        .iter()
        .map(|s| {
            serde_json::to_value(index().engine().evaluate(s, &ProfileRequest::default())).unwrap()
        })
        .collect();
    let _ = evidence("Hyūga Neji");
    let after = index().discover(&q, &CurrentStages::default()).unwrap();
    assert_eq!(
        serde_json::to_value(&before).unwrap(),
        serde_json::to_value(&after).unwrap()
    );
    for (i, s) in index().engine().entities().iter().enumerate() {
        assert_eq!(
            profiles_before[i],
            serde_json::to_value(index().engine().evaluate(s, &ProfileRequest::default())).unwrap()
        );
    }
    assert_eq!(
        before
            .results
            .iter()
            .map(|c| c.entity.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Jugo Sage", "Utakata"]
    );
    let filtered = index()
        .discover(
            &DiscoveryRequest {
                role: NinjaRoleFilter::Supporter,
                ..q.clone()
            },
            &CurrentStages::default(),
        )
        .unwrap();
    assert_eq!(filtered.results.len(), 1);
    assert_eq!(filtered.results[0].entity.name, "Utakata");
    assert_eq!(
        serde_json::to_value(&filtered.counts).unwrap(),
        serde_json::to_value(&before.counts).unwrap()
    );
    assert_eq!(
        serde_json::to_value(&filtered.results[0]).unwrap(),
        serde_json::to_value(&before.results[1]).unwrap()
    );
    for kind in [EntityKind::Equipment, EntityKind::Accessory] {
        let a = index()
            .discover(
                &DiscoveryRequest { kind, ..q.clone() },
                &CurrentStages::default(),
            )
            .unwrap();
        let b = index()
            .discover(
                &DiscoveryRequest {
                    kind,
                    role: NinjaRoleFilter::Vanguard,
                    ..q.clone()
                },
                &CurrentStages::default(),
            )
            .unwrap();
        assert_eq!(
            serde_json::to_value(&a).unwrap(),
            serde_json::to_value(&b).unwrap()
        );
        let c = &a.results[0];
        let e = index()
            .explain(&ExplainRequest {
                id: c.entity.id.clone(),
                stage: Some(c.stage.clone()),
                tier: Tier::Base,
                lens: None,
                reference_stage: Some(StageChoice::Max),
            })
            .unwrap();
        assert!(e.mechanical_impact.is_none());
        assert!(
            serde_json::to_value(e)
                .unwrap()
                .get("mechanical_impact")
                .is_none()
        );
    }
}

#[test]
fn base_current_reference_omits_incomparable_rank_and_unknown_stage_is_refused() {
    let e = index()
        .explain(&ExplainRequest {
            id: id("Uchiha Madara (Moon's Eye)"),
            stage: Some(Stage("BASE".into())),
            tier: Tier::Base,
            lens: None,
            reference_stage: Some(StageChoice::Current),
        })
        .unwrap()
        .mechanical_impact
        .unwrap();
    assert_eq!(e.stage, Stage("BASE".into()));
    assert!(
        e.self_evidence
            .maxima
            .iter()
            .all(|m| m.within_role.is_none() && m.rank_omission_reason.is_some())
    );
    assert!(matches!(
        e.nature_policy,
        ImpactNaturePolicy::BestCompatible
    ));
    assert!(
        index()
            .explain(&ExplainRequest {
                id: id("Utakata"),
                stage: Some(Stage("AW99".into())),
                tier: Tier::Base,
                lens: None,
                reference_stage: Some(StageChoice::Current)
            })
            .is_err()
    );
    let json: serde_json::Value =
        serde_json::from_str(r#"{"profiles":["TANKING"],"kind":"NINJA"}"#).unwrap();
    assert_eq!(
        serde_json::from_value::<DiscoveryRequest>(json)
            .unwrap()
            .role,
        NinjaRoleFilter::All
    );
}

#[test]
#[ignore]
fn measure_why_evidence() {
    let build = Instant::now();
    let _ = index();
    println!("Cold catalogue/index load: {:?}", build.elapsed());
    for name in [
        "Shodai Hokage",
        "Uchiha Madara (Moon's Eye)",
        "Sakon Ukon",
        "Kakashi (Kamui)",
    ] {
        let started = Instant::now();
        let e = explain(name, Tier::Base);
        let elapsed = started.elapsed();
        let payload = serde_json::to_vec(&e).unwrap().len();
        println!(
            "{name}: Why {:?}, payload {} bytes, {:?}",
            elapsed,
            payload,
            e.mechanical_impact.unwrap().diagnostics
        );
    }
}
