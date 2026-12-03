use application::mechanical_cc_policy::{CcFeature, CcReference, application_features};
use serde_json::Value;
use std::collections::BTreeMap;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/cc-policy-oracle.json")).unwrap()
}
fn applications(candidates: &Value) -> Vec<CcFeature> {
    candidates
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| {
            c["contexts"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|ctx| application_features(&c["entity"], ctx))
        })
        .collect()
}
fn check(features: &[CcFeature], reference: &CcReference, expected: &Value) {
    let mut sources: BTreeMap<String, Vec<CcFeature>> = BTreeMap::new();
    for f in features {
        sources.entry(f.id.clone()).or_default().push(f.clone());
    }
    assert_eq!(sources.len(), expected.as_array().unwrap().len());
    for e in expected.as_array().unwrap() {
        let id = e["id"].as_str().unwrap();
        let r = reference.assess(&sources[id]).unwrap();
        assert!(
            (r.score - e["score"].as_f64().unwrap()).abs() < 1e-8,
            "{id} score Rust={} oracle={}",
            r.score,
            e["score"]
        );
        assert_eq!(
            serde_json::to_value(r.band).unwrap().as_str().unwrap(),
            e["band"].as_str().unwrap().replace(' ', "_").to_uppercase(),
            "{id}"
        );
        for (k, v) in e["components"].as_object().unwrap() {
            if !v.is_null() {
                assert!(
                    (r.components[k] - v.as_f64().unwrap()).abs() < 1e-8,
                    "{id} component {k}: {} vs {v}",
                    r.components[k]
                );
            }
        }
        assert!(
            (r.percentile - e["percentile"].as_f64().unwrap()).abs() < 1e-8,
            "{id} percentile"
        );
    }
}
#[test]
fn python_oracle_application_base_max_and_synthetic_frontiers() {
    let d = fixture();
    let max = applications(&d["stages"]["MAX"]["candidates"]);
    let reference = CcReference::new(&max, false);
    assert_eq!(
        d["stages"]["MAX"]["application_expected"]
            .as_array()
            .unwrap()
            .len(),
        47
    );
    for stage in ["BASE", "MAX"] {
        check(
            &applications(&d["stages"][stage]["candidates"]),
            &reference,
            &d["stages"][stage]["application_expected"],
        );
    }
    for s in d["synthetics"].as_array().unwrap() {
        let added = applications(&s["candidates"]);
        let mut pool = max.clone();
        pool.extend(added.clone());
        check(&added, &CcReference::new(&pool, false), &s["expected"]);
    }
}
#[test]
fn python_oracle_unified_boost_base_max() {
    let d = fixture();
    let max: Vec<CcFeature> =
        serde_json::from_value(d["stages"]["MAX"]["boost_features"].clone()).unwrap();
    let reference = CcReference::new(&max, true);
    assert_eq!(max.len(), 34);
    for stage in ["BASE", "MAX"] {
        let rows: Vec<CcFeature> =
            serde_json::from_value(d["stages"][stage]["boost_features"].clone()).unwrap();
        check(&rows, &reference, &d["stages"][stage]["boost_expected"]);
    }
}

#[test]
fn python_oracle_boost_synthetic_catalogue_evolution() {
    let d = fixture();
    for e in d["boost_experiments"].as_array().unwrap() {
        let rows: Vec<CcFeature> = serde_json::from_value(e["features"].clone()).unwrap();
        check(&rows, &CcReference::new(&rows, true), &e["expected"]);
    }
}

#[test]
fn contextual_proofs_keep_target_existence_coverage_and_event_time_separate() {
    use application::mechanical_cc_policy::{CcEvidenceState as E, feasibility};
    use serde_json::json;
    let d = fixture();
    let rows: Vec<CcFeature> =
        serde_json::from_value(d["stages"]["MAX"]["boost_features"].clone()).unwrap();
    let template = rows[0].clone();
    let ctx = json!({"boost_points":30,"recipient_applications":[{"attempt":{"application":{"type":"RATE_BASED","base_points":90}},"target":{"side":"ENEMY","selection":"ALL"}}]});
    for (target, state) in [
        (
            json!({"side":"ALLY","selection":"ALL","natures":["WATER"]}),
            E::Confirmed,
        ),
        (
            json!({"side":"ENEMY","selection":"ALL","roles":["ASSAULTER"]}),
            E::Confirmed,
        ),
        (
            json!({"side":"ENEMY","selection":"ALL","roles":["SUPPORT"]}),
            E::Confirmed,
        ),
        (
            json!({"side":"ENEMY","selection":"HIGHEST","quantity":1,"ranking_key":"stat:control_resistance"}),
            E::Confirmed,
        ),
        (
            json!({"side":"ENEMY","selection":"ALL","roles":["VANGUARD"]}),
            E::Conditional,
        ),
        (
            json!({"side":"ENEMY","selection":"ALL","natures":["FIRE"]}),
            E::Conditional,
        ),
        (
            json!({"side":"ENEMY","selection":"ALL","genders":["FEMALE"]}),
            E::Conditional,
        ),
    ] {
        let mut f = template.clone();
        f.values.insert("availability".into(), Some(1.));
        f.evidence = json!({"targets":[target]});
        assert_eq!(feasibility(&ctx, &f).state, state, "{:?}", f.evidence);
    }
    let mut event = template.clone();
    event.values.insert("availability".into(), Some(0.));
    event.evidence = json!({"targets":[{"side":"ENEMY","selection":"ALL","roles":["ASSAULTER"]}]});
    assert_eq!(feasibility(&ctx, &event).state, E::Conditional);
    let direct = json!({"recipient_applications":[{"attempt":{"application":{"type":"DIRECT"}},"target":{"side":"ENEMY","selection":"ALL"}}]});
    assert_eq!(feasibility(&direct, &template).state, E::No);
    let mut restricted = ctx.clone();
    restricted["recipient_applications"][0]["target"]["roles"] = json!(["SUPPORT"]);
    event.values.insert("availability".into(), Some(1.));
    assert_eq!(feasibility(&restricted, &event).state, E::No);
}

#[test]
fn equal_scores_preserve_ties_and_small_cohorts_do_not_fabricate_bands() {
    use engine::strategic::Band;
    let d = fixture();
    let rows: Vec<CcFeature> =
        serde_json::from_value(d["stages"]["MAX"]["boost_features"].clone()).unwrap();
    let pool: Vec<_> = (0..12)
        .map(|i| {
            let mut f = rows[0].clone();
            f.id = format!("tie:{i}");
            f
        })
        .collect();
    let reference = CcReference::new(&pool, true);
    let baseline = reference.assess(&pool[..1]).unwrap();
    for f in &pool {
        let a = reference.assess(std::slice::from_ref(f)).unwrap();
        assert_eq!(a.score, baseline.score);
        assert_eq!(a.band, baseline.band);
        assert_eq!(a.percentile, baseline.percentile);
    }
    let tiny = CcReference::new(&pool[..3], true);
    assert_eq!(tiny.assess(&pool[..1]).unwrap().band, Band::None);
}

#[test]
fn boost_dominance_and_reference_evolution_are_monotone_in_comparable_contexts() {
    let d = fixture();
    let mut pool: Vec<CcFeature> =
        serde_json::from_value(d["stages"]["MAX"]["boost_features"].clone()).unwrap();
    let mut narrow = pool[0].clone();
    narrow.id = "synthetic:narrow".into();
    for (k, v) in [
        ("magnitude", 30.),
        ("eligible_fraction", 0.4),
        ("predicate_breadth", 1. / 6.),
        ("selection_extent", 0.),
        ("target_exists", 0.),
        ("availability", 0.),
    ] {
        narrow.values.insert(k.into(), Some(v));
    }
    let mut broad = narrow.clone();
    broad.id = "synthetic:broad".into();
    for (k, v) in [
        ("eligible_fraction", 1.),
        ("predicate_breadth", 1.),
        ("selection_extent", 1.),
        ("target_exists", 1.),
        ("availability", 1.),
    ] {
        broad.values.insert(k.into(), Some(v));
    }
    pool.extend([narrow.clone(), broad.clone()]);
    for extension in [None, Some(35.), Some(40.), Some(50.)] {
        if let Some(m) = extension {
            let mut f = broad.clone();
            f.id = format!("synthetic:boost:{m}");
            f.values.insert("magnitude".into(), Some(m));
            pool.push(f);
        }
        let r = CcReference::new(&pool, true);
        let a = r.assess(std::slice::from_ref(&narrow)).unwrap();
        let b = r.assess(std::slice::from_ref(&broad)).unwrap();
        assert!(b.score >= a.score);
        assert!(b.band >= a.band);
    }
}

#[test]
fn live_package_queries_reproduce_all_approved_candidates() {
    use application::{catalogue::load_catalogue, mechanical_discovery::*, strategic_discovery::*};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let snapshot = load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone();
    let index = DiscoveryIndex::build(std::sync::Arc::new(snapshot));
    let d = fixture();
    for stage in ["MAX", "BASE"] {
        use domain::*;
        let builds: Vec<_> = index
            .engine()
            .entities()
            .iter()
            .filter(|s| s.entity.kind == EntityKind::Ninja)
            .enumerate()
            .map(|(i, s)| {
                let id = s.entity.id.clone();
                let signals = index.engine().signals(&id).unwrap();
                let selected = if stage == "MAX" {
                    signals.stage.clone()
                } else {
                    signals.available_stages[0].clone()
                };
                SavedNinjaBuild {
                    id: SavedNinjaBuildId(i as i64),
                    name: "Transient test only".into(),
                    created_at: "2026-10-09T00:00:00Z".into(),
                    updated_at: "2026-10-09T00:00:00Z".into(),
                    build: ManualNinjaBuild {
                        pvp: None,
                        profile: ProfileNinja {
                            character_id: id,
                            nature: Nature::Water,
                            awakening_stage: selected,
                            opponent: None,
                        },
                        equipment: Default::default(),
                        accessories: Default::default(),
                    },
                }
            })
            .collect();
        for (profile, key) in [
            ("CC_APPLICATION", "application_expected"),
            ("CC_BOOST", "boost_expected"),
        ] {
            let request:MechanicalRequest=serde_json::from_value(serde_json::json!({"profiles":[profile],"stage":stage,"min_band":"MODERATE","profile_minimums":{profile:"MINOR"},"include_conditional_cc":true})).unwrap();
            let response = index
                .discover_mechanical(&request, &CurrentStages::default())
                .unwrap();
            let expected = d["stages"][stage][key].as_array().unwrap();
            assert_eq!(response.cards.len(), expected.len(), "{stage}/{profile}");
            for e in expected {
                let card = response
                    .cards
                    .iter()
                    .find(|c| c.entity.id.0 == e["id"].as_str().unwrap())
                    .unwrap();
                let cc = card.witnesses[0].cc.as_ref().unwrap();
                let a = if profile == "CC_APPLICATION" {
                    cc.application_assessment.as_ref()
                } else {
                    cc.boost_assessment.as_ref()
                }
                .unwrap();
                assert_eq!(
                    a.witness.source_nature,
                    serde_json::to_value(cc.source_nature)
                        .unwrap()
                        .as_str()
                        .unwrap(),
                    "Coherent source Nature"
                );
                assert!(
                    (a.score - e["score"].as_f64().unwrap()).abs() < 1e-8,
                    "{stage}/{profile}/{}: {} vs {}",
                    card.entity.name,
                    a.score,
                    e["score"]
                );
                assert_eq!(
                    serde_json::to_value(a.band).unwrap().as_str().unwrap(),
                    e["band"].as_str().unwrap().replace(' ', "_").to_uppercase(),
                    "{}",
                    card.entity.name
                );
                assert!(
                    card.fulfillment
                        .requirements
                        .iter()
                        .all(|r| !r.calibration_pending)
                );
            }
            // CURRENT reads saved stages, while retaining the same MAX reference. These builds
            // exist only in memory; no personal profile or user database is touched.
            let current = CurrentStages::from_saved_builds(&builds);
            let mut current_request = request.clone();
            current_request.stage = StageChoice::Current;
            let current_response = index
                .discover_mechanical(&current_request, &current)
                .unwrap();
            for card in &response.cards {
                let actual = current_response
                    .cards
                    .iter()
                    .find(|c| c.entity.id == card.entity.id)
                    .unwrap_or_else(|| {
                        panic!("Missing CURRENT {stage}/{profile}/{}", card.entity.name)
                    });
                let cc = actual.witnesses[0].cc.as_ref().unwrap();
                let a = if profile == "CC_APPLICATION" {
                    cc.application_assessment.as_ref()
                } else {
                    cc.boost_assessment.as_ref()
                }
                .unwrap();
                let original = card.witnesses[0].cc.as_ref().unwrap();
                let expected = if profile == "CC_APPLICATION" {
                    original.application_assessment.as_ref()
                } else {
                    original.boost_assessment.as_ref()
                }
                .unwrap();
                assert!(
                    (a.score - expected.score).abs() < 1e-8,
                    "CURRENT {}",
                    card.entity.name
                );
                assert_eq!(a.band, expected.band);
                assert_eq!(a.reference_n, expected.reference_n);
            }
        }
    }
}
