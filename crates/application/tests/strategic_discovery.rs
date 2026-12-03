//! Guided Discovery over the real package (`data/intake/package`): the presentation contract
//! returns exactly what the engine decides (order, bands, AND, hybrids, counters, carrier totals),
//! for the stage, tier, lens and kind the user picks. Bands that may legitimately move with the
//! catalogue are not frozen; the semantic cases of docs/42 §16 are.
use application::{catalogue::*, strategic_discovery::*, strategic_profiles::strategic_query};
use domain::*;
use engine::strategic::{
    Band, EntityKind, Lens, ProfileQuery, ProfileRequest, StrategicProfile, Tier,
};
use std::path::Path;
use std::sync::{Arc, OnceLock};

fn production() -> CatalogueSnapshot {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone()
}
fn index() -> &'static DiscoveryIndex {
    static INDEX: OnceLock<DiscoveryIndex> = OnceLock::new();
    INDEX.get_or_init(|| DiscoveryIndex::build(Arc::new(production())))
}
fn id_of(name: &str) -> ContentId {
    index()
        .engine()
        .entities()
        .iter()
        .find(|e| e.entity.name == name)
        .unwrap_or_else(|| panic!("{name}"))
        .entity
        .id
        .clone()
}
fn request(profiles: &[StrategicProfile]) -> DiscoveryRequest {
    DiscoveryRequest {
        control: None,
        profiles: profiles.to_vec(),
        min_band: options().default_min_band,
        tier: Tier::Base,
        lens: None,
        stage: StageChoice::Max,
        kind: EntityKind::Ninja,
        role: Default::default(),
    }
}
fn discover(r: &DiscoveryRequest) -> DiscoveryResponse {
    index().discover(r, &CurrentStages::default()).unwrap()
}
fn ids(r: &DiscoveryResponse) -> Vec<String> {
    r.results.iter().map(|c| c.entity.id.0.clone()).collect()
}
fn explain(name: &str, tier: Tier, lens: Option<Lens>) -> Explanation {
    index()
        .explain(&ExplainRequest {
            id: id_of(name),
            stage: None,
            tier,
            lens,
            reference_stage: None,
        })
        .unwrap()
}
fn profile(e: &Explanation, p: StrategicProfile) -> &ProfileView {
    e.profiles.iter().find(|v| v.profile == p).unwrap()
}
use StrategicProfile::{AntiControl, Control, Damage, Tanking};

#[test]
fn options_come_from_the_engine_defaults() {
    let o = options();
    assert_eq!(
        o.default_min_band,
        engine::strategic::DEFAULT_QUERY_MIN_BAND
    );
    assert_eq!(o.min_bands, vec![Band::Moderate, Band::High]);
    assert_eq!(
        o.hybrid_min_band,
        engine::strategic::DEFAULT_HYBRID_MIN_BAND
    );
    assert_eq!(o.default_tier, Tier::default());
    assert_eq!(o.default_stage, StageChoice::Max);
    assert_eq!(o.profiles, vec![Tanking, Damage, Control, AntiControl]);
}

#[test]
fn discovery_returns_the_engine_query_in_the_engine_order() {
    // The same query through `strategic_query` (the engine) and through Guided Discovery.
    let snapshot = production();
    for profiles in [
        vec![Tanking],
        vec![Tanking, Damage],
        vec![Damage, AntiControl],
    ] {
        for min_band in [Band::Moderate, Band::High] {
            let engine = strategic_query(
                &snapshot,
                &ProfileQuery {
                    profiles: profiles.clone(),
                    min_band,
                    request: ProfileRequest::default(),
                    kinds: vec![EntityKind::Ninja],
                },
            )
            .unwrap();
            let ours = discover(&DiscoveryRequest {
                min_band,
                ..request(&profiles)
            });
            assert_eq!(
                ids(&ours),
                engine
                    .iter()
                    .map(|m| m.entity.id.0.clone())
                    .collect::<Vec<_>>(),
                "{profiles:?} {min_band:?}"
            );
            for (card, m) in ours.results.iter().zip(&engine) {
                assert_eq!(card.bottleneck, m.bottleneck);
                assert_eq!(card.selected, m.bands);
            }
        }
    }
}

#[test]
fn profiles_are_and_and_high_narrows_moderate() {
    let tanking = discover(&request(&[Tanking]));
    let damage = discover(&request(&[Damage]));
    let both = discover(&request(&[Tanking, Damage]));
    assert!(!both.results.is_empty());
    for card in &both.results {
        assert!(ids(&tanking).contains(&card.entity.id.0));
        assert!(ids(&damage).contains(&card.entity.id.0));
        assert!(card.selected.iter().all(|b| b.band >= Band::Moderate));
        // The card's four profiles agree with the selected bands.
        for b in &card.selected {
            let p = card
                .profiles
                .iter()
                .find(|p| p.profile == b.profile)
                .unwrap();
            assert_eq!(p.band, b.band);
            assert!(p.selected);
        }
    }
    // Every Tanking ∩ Damage entity is listed (AND, not OR, and nothing missing).
    let intersection = ids(&tanking)
        .into_iter()
        .filter(|id| ids(&damage).contains(id))
        .count();
    assert_eq!(both.results.len(), intersection);
    let high = discover(&DiscoveryRequest {
        min_band: Band::High,
        ..request(&[Tanking, Damage])
    });
    assert!(high.results.len() < both.results.len());
    for card in &high.results {
        assert!(card.selected.iter().all(|b| b.band >= Band::High));
        assert!(ids(&both).contains(&card.entity.id.0));
    }
    // No result has a zero band in a selected profile; an empty query is refused.
    assert!(
        both.results
            .iter()
            .all(|c| c.selected.iter().all(|b| b.band > Band::None))
    );
    assert!(
        index()
            .discover(&request(&[]), &CurrentStages::default())
            .is_err()
    );
}

#[test]
fn kinds_are_never_mixed_and_every_kind_is_counted() {
    let mut total = 0;
    for kind in [
        EntityKind::Ninja,
        EntityKind::Equipment,
        EntityKind::Accessory,
    ] {
        let r = discover(&DiscoveryRequest {
            kind,
            ..request(&[Tanking])
        });
        assert!(r.results.iter().all(|c| c.entity.kind == kind));
        let count = r.counts.iter().find(|c| c.kind == kind).unwrap().matches;
        assert_eq!(count, r.results.len());
        assert!(r.evaluated >= r.results.len());
        total += count;
    }
    assert!(total > 0);
    // Sets carry their stage, never an awakening; they have no Ninja subtitle.
    let gear = discover(&DiscoveryRequest {
        kind: EntityKind::Equipment,
        ..request(&[Tanking])
    });
    assert!(gear.results.iter().all(|c| c.subtitle.is_none()));
}

#[test]
fn hybrids_come_from_the_engine_and_are_not_a_filter() {
    let r = discover(&request(&[Tanking]));
    let hashirama = r
        .results
        .iter()
        .find(|c| c.entity.name == "Hashirama-Madara")
        .unwrap();
    let hybrid = hashirama.hybrid.as_ref().unwrap();
    assert!(hybrid.profiles.contains(&Tanking) && hybrid.profiles.contains(&Damage));
    // A card without two High+ profiles has no hybrid label even when it matches.
    for card in &r.results {
        let strong = card
            .profiles
            .iter()
            .filter(|p| p.band >= options().hybrid_min_band)
            .count();
        assert_eq!(card.hybrid.is_some(), strong >= 2, "{}", card.entity.name);
    }
}

#[test]
fn base_and_max_stages_use_the_same_populations() {
    let pain = id_of("Human Path Pain");
    let max = discover(&request(&[Damage]));
    let base = discover(&DiscoveryRequest {
        stage: StageChoice::Base,
        ..request(&[Damage])
    });
    let card = |r: &DiscoveryResponse| r.results.iter().find(|c| c.entity.id == pain).cloned();
    let at_max = card(&max).unwrap();
    assert_eq!(at_max.stage.0, "AW1");
    assert_eq!(at_max.stage_source, StageSource::Max);
    // BASE has no Ignore Defense: explained at the result's stage.
    let has_ignore = |stage: &str| {
        let e = index()
            .explain(&ExplainRequest {
                id: pain.clone(),
                stage: Some(Stage(stage.into())),
                tier: Tier::Base,
                lens: None,
                reference_stage: None,
            })
            .unwrap();
        assert_eq!(e.stage.0, stage);
        profile(&e, Damage)
            .axes
            .iter()
            .any(|a| a.label == "Ignore Defense")
    };
    assert!(has_ignore("AW1"));
    assert!(!has_ignore("BASE"));
    if let Some(at_base) = card(&base) {
        assert_eq!(at_base.stage.0, "BASE");
        assert_eq!(at_base.stage_source, StageSource::Base);
    }
    assert!(
        base.results
            .iter()
            .all(|c| c.stage_source == StageSource::Base)
    );
    // An unknown stage is refused, never replaced.
    assert!(
        index()
            .explain(&ExplainRequest {
                id: pain,
                stage: Some(Stage("AW9".into())),
                tier: Tier::Base,
                lens: None,
                reference_stage: None,
            })
            .is_err()
    );
}

fn saved(id: i64, ninja: &ContentId, stage: &str) -> SavedNinjaBuild {
    SavedNinjaBuild {
        id: SavedNinjaBuildId(id),
        name: format!("Build {id}"),
        created_at: "2026-10-06T00:00:00Z".into(),
        updated_at: "2026-10-06T00:00:00Z".into(),
        build: ManualNinjaBuild {
            pvp: None,
            profile: ProfileNinja {
                character_id: ninja.clone(),
                nature: Nature::Fire,
                awakening_stage: Stage(stage.into()),
                opponent: None,
            },
            equipment: Default::default(),
            accessories: Default::default(),
        },
    }
}

#[test]
fn current_reads_saved_ninja_builds_and_never_guesses() {
    let pain = id_of("Human Path Pain");
    let hashirama = id_of("Hashirama-Madara");
    let jiraiya = id_of("Armored Jiraiya");
    let current = CurrentStages::from_saved_builds(&[
        saved(1, &pain, "BASE"),
        saved(2, &pain, "BASE"),
        saved(3, &hashirama, "BASE"),
        saved(4, &hashirama, "AW1"),
        saved(5, &jiraiya, "AW9"),
    ]);
    assert_eq!(
        current.get(&pain),
        Some(&CurrentStage::Saved {
            stage: Stage("BASE".into()),
            builds: 2
        })
    );
    assert!(matches!(
        current.get(&hashirama),
        Some(CurrentStage::Ambiguous { stages }) if stages.len() == 2
    ));
    let r = index()
        .discover(
            &DiscoveryRequest {
                stage: StageChoice::Current,
                min_band: Band::Minor,
                ..request(&[Tanking])
            },
            &current,
        )
        .unwrap();
    let report = r.current.as_ref().unwrap();
    assert!(report.kind_supported);
    assert_eq!(report.resolved, 1);
    assert!(report.ambiguous.iter().any(|a| a.id == hashirama));
    assert!(report.unavailable.iter().any(|a| a.id == jiraiya));
    assert_eq!(
        report.missing.len(),
        index()
            .engine()
            .entities()
            .iter()
            .filter(|e| e.entity.kind == EntityKind::Ninja)
            .count()
            - 3
    );
    // Only the resolved Ninja is evaluated, at its saved stage; nothing falls back to Max.
    assert_eq!(r.evaluated, 1);
    assert!(r.results.iter().all(|c| c.entity.id == pain));
    for c in &r.results {
        assert_eq!(c.stage.0, "BASE");
        assert_eq!(c.stage_source, StageSource::SavedBuild);
    }
    // Sets have no stored stage: Current is explicitly unsupported for them.
    let gear = index()
        .discover(
            &DiscoveryRequest {
                stage: StageChoice::Current,
                kind: EntityKind::Equipment,
                ..request(&[Tanking])
            },
            &current,
        )
        .unwrap();
    assert!(!gear.current.as_ref().unwrap().kind_supported);
    // No count is shown for a kind Current cannot evaluate.
    assert!(gear.counts.iter().all(|c| c.kind == EntityKind::Ninja));
    assert!(gear.results.is_empty());
    assert_eq!(gear.evaluated, 0);
}

#[test]
fn tiers_keep_conditional_signals_apart() {
    // Orochimaru (Akatsuki): +50 Avoid Injury to the lowest-HP ally exists only in Potential, as a
    // conditional single-target contribution with its selector in words.
    let lowest = |e: &Explanation| {
        let t = profile(e, Tanking);
        t.axes
            .iter()
            .flat_map(|a| &a.contributions)
            .chain(&t.rare_capabilities)
            .find(|c| c.scope == engine::strategic::ScopeClass::AllySelected)
            .cloned()
    };
    assert!(lowest(&explain("Orochimaru (Akatsuki)", Tier::Base, None)).is_none());
    let c = lowest(&explain("Orochimaru (Akatsuki)", Tier::Potential, None)).unwrap();
    assert_eq!(c.value, 50.0);
    assert_eq!(
        c.availability,
        engine::strategic::AvailabilityLevel::Conditional
    );
    assert!(
        c.recipients.to_lowercase().contains("lowest"),
        "{}",
        c.recipients
    );
    // Guaranteed reads static recipients only: Hashirama's Avoid Injury to Fire/Water/Earth allies
    // leaves the carrier total.
    let air = |tier| {
        explain("Hashirama-Madara", tier, Some(Lens::Carrier))
            .carrier
            .totals
            .into_iter()
            .find(|t| t.stat == "Avoid Injury Rate")
            .unwrap()
    };
    assert_eq!(air(Tier::Base).best, 110.0);
    assert_eq!(air(Tier::Guaranteed).best, 70.0);
    // Potential can only add matches: nothing guaranteed is lost.
    let base = discover(&request(&[Tanking]));
    let potential = discover(&DiscoveryRequest {
        tier: Tier::Potential,
        ..request(&[Tanking])
    });
    assert!(potential.results.len() >= base.results.len());
}

#[test]
fn lenses_filter_what_is_read() {
    // Jigen's +20 Avoid Injury to the Hashirama-Madara group: an Enabler signal only.
    let group = |lens| {
        let e = explain("Otsutsuki Jigen", Tier::Base, Some(lens));
        let t = profile(&e, Tanking);
        t.axes
            .iter()
            .flat_map(|a| &a.contributions)
            .chain(&t.rare_capabilities)
            .any(|c| c.recipients.contains("Hashirama"))
    };
    assert!(group(Lens::Enabler));
    assert!(!group(Lens::Carrier));
    assert!(!group(Lens::Suppressor));
    // Suppressor reads enemy-side signals only.
    let e = explain("Orochimaru (Akatsuki)", Tier::Base, Some(Lens::Suppressor));
    for c in profile(&e, Tanking)
        .axes
        .iter()
        .flat_map(|a| &a.contributions)
    {
        assert!(c.recipients.contains("enemies"), "{}", c.recipients);
    }
    // The query honors the lens too.
    let suppressor = discover(&DiscoveryRequest {
        lens: Some(Lens::Suppressor),
        ..request(&[Tanking])
    });
    assert!(
        suppressor
            .results
            .iter()
            .any(|c| c.entity.name == "Orochimaru (Akatsuki)")
    );
}

#[test]
fn hashirama_why_shows_carrier_breakdown_and_unevaluated_text() {
    let e = explain("Hashirama-Madara", Tier::Base, Some(Lens::Carrier));
    assert_eq!(e.carrier.context, "NINJA_TALENT");
    let def = e
        .carrier
        .totals
        .iter()
        .find(|t| t.stat == "Physical Defense")
        .unwrap();
    assert_eq!(def.best, 115.0);
    let mut parts: Vec<f64> = def.parts.iter().map(|p| p.value).collect();
    parts.sort_by(f64::total_cmp);
    assert_eq!(parts, vec![35.0, 80.0]);
    assert!(def.parts.iter().any(|p| p.recipients == "Self"));
    // The SELF contribution keeps its own value (80) and normalization.
    let tanking = profile(&e, Tanking);
    let own = tanking
        .axes
        .iter()
        .flat_map(|a| &a.contributions)
        .find(|c| c.axis_label == "Defense" && c.recipients == "Self")
        .unwrap();
    assert_eq!(own.value, 80.0);
    assert_eq!(own.normalization.outcome, "SCORED");
    assert!(own.normalization.n > 3);
    assert!(tanking.shape.is_some());
    assert!(
        e.not_evaluated
            .iter()
            .any(|n| n.text.starts_with("Every 10%"))
    );
}

#[test]
fn counters_and_rare_capabilities_stay_apart_from_axes() {
    // Armored Jiraiya: Reflect resistance is a counter, never a Tanking axis.
    let e = explain("Armored Jiraiya", Tier::Base, None);
    let tanking = profile(&e, Tanking);
    assert!(tanking.axes.iter().all(|a| a.label != "Reflect resistance"));
    let reflect = tanking
        .counters
        .iter()
        .find(|c| c.contribution.axis_label == "Reflect resistance")
        .unwrap();
    assert_eq!(reflect.contribution.value, 170.0);
    assert!(reflect.coverage.is_none());
    // Fuu: Defense Shield resistance with coverage against every shield population.
    for name in ["7-tail Fuu", "Hayate&Yugao"] {
        let e = explain(name, Tier::Base, None);
        let damage = profile(&e, Damage);
        let shield = damage
            .counters
            .iter()
            .find(|c| c.contribution.axis_label == "Defense Shield resistance")
            .unwrap();
        assert_eq!(shield.contribution.value, 25.0);
        let coverage = shield.coverage.as_ref().unwrap();
        assert_eq!(coverage.against, "Defense Shield");
        assert!(coverage.entries.iter().all(|e| e.neutralized <= e.n));
    }
    // Kurotsuchi: RID coverage against Ignore Defense.
    let e = explain("Kurotsuchi", Tier::Base, None);
    assert!(
        profile(&e, Tanking)
            .counters
            .iter()
            .any(|c| c.contribution.axis_label == "Resist Ignore Defense" && c.coverage.is_some())
    );
    // Sarada: two RID counters of 40, never 80.
    let e = explain("Uchiha Sarada", Tier::Base, None);
    let rid: Vec<_> = profile(&e, Tanking)
        .counters
        .iter()
        .filter(|c| c.contribution.axis_label == "Resist Ignore Defense")
        .collect();
    assert_eq!(rid.len(), 2);
    assert!(rid.iter().all(|c| c.contribution.value == 40.0));
    // Chojuro: the shield is a rare capability with unknown channels; Control is enablement.
    let e = explain("6th Mizukage Chojuro", Tier::Base, None);
    let tanking = profile(&e, Tanking);
    assert!(
        tanking
            .rare_capabilities
            .iter()
            .any(|c| c.axis_label == "Defense Shield" && c.value == 70.0)
    );
    assert!(tanking.axes.iter().all(|a| a.label != "Defense Shield"));
    assert!(
        tanking
            .channels
            .iter()
            .all(|c| c.unverified.contains(&"Defense Shield".to_string()))
    );
    let control = profile(&e, Control);
    let cc = control
        .axes
        .iter()
        .flat_map(|a| &a.contributions)
        .chain(&control.rare_capabilities)
        .find(|c| c.axis_label == "Enemy CC Resistance reduction")
        .unwrap();
    assert_eq!(
        cc.availability,
        engine::strategic::AvailabilityLevel::Formation
    );
    // Cards show those badges for the selected profiles.
    let r = discover(&DiscoveryRequest {
        min_band: Band::Minor,
        ..request(&[Tanking])
    });
    let card = r
        .results
        .iter()
        .find(|c| c.entity.name == "6th Mizukage Chojuro")
        .unwrap();
    assert!(
        card.highlights
            .iter()
            .any(|h| { h.kind == HighlightKind::RareCapability && h.label == "Defense Shield" })
    );
    // Tempo is never a profile: it is secondary detail.
    assert_eq!(e.profiles.len(), 4);
}

#[test]
fn gear_explanations_keep_their_units_and_benchmarks() {
    for kind in [EntityKind::Equipment, EntityKind::Accessory] {
        let r = discover(&DiscoveryRequest {
            kind,
            ..request(&[Tanking])
        });
        let card = r.results.first().expect("some set reaches Tanking");
        let e = index()
            .explain(&ExplainRequest {
                id: card.entity.id.clone(),
                stage: Some(card.stage.clone()),
                tier: Tier::Base,
                lens: None,
                reference_stage: None,
            })
            .unwrap();
        assert_eq!(e.stage, card.stage);
        let contributions: Vec<_> = e
            .profiles
            .iter()
            .flat_map(|p| p.axes.iter().flat_map(|a| &a.contributions))
            .collect();
        assert!(!contributions.is_empty());
        for c in contributions {
            // Benchmarks never mix kinds: a set is compared with sets of its kind and unit.
            match kind {
                EntityKind::Equipment => {
                    assert!(c.unit.contains("-piece set"), "{}", c.unit);
                    assert!(c.population.starts_with("Equipment · "), "{}", c.population);
                }
                _ => {
                    assert!(
                        c.unit.contains("pair") || c.unit.contains("8-piece"),
                        "{}",
                        c.unit
                    );
                    assert!(
                        c.population.starts_with("Accessories · "),
                        "{}",
                        c.population
                    );
                }
            }
        }
        let context = &e.carrier.context;
        match kind {
            EntityKind::Equipment => assert!(context.starts_with("EQUIPMENT_SET_"), "{context}"),
            _ => assert_eq!(context, "ACCESSORY_8_PIECES"),
        }
    }
}

#[test]
fn archived_entities_are_not_discovered() {
    let mut snapshot = production();
    let hashirama = id_of("Hashirama-Madara");
    snapshot.archived.insert(hashirama.0.clone());
    let archived = DiscoveryIndex::build(Arc::new(snapshot));
    let r = archived
        .discover(&request(&[Tanking]), &CurrentStages::default())
        .unwrap();
    assert!(r.results.iter().all(|c| c.entity.id != hashirama));
    assert!(
        archived
            .explain(&ExplainRequest {
                id: hashirama,
                stage: None,
                tier: Tier::Base,
                lens: None,
                reference_stage: None,
            })
            .is_err()
    );
}

/// Timing on the real package (release build recommended):
/// `cargo test -p application --test strategic_discovery --release -- --ignored --nocapture`.
#[test]
#[ignore]
fn timing() {
    let hashirama = id_of("Hashirama-Madara");
    let started = std::time::Instant::now();
    let index = DiscoveryIndex::build(Arc::new(production()));
    println!("build: {:?}", started.elapsed());
    for (name, r) in [
        ("tanking", request(&[Tanking])),
        (
            "tanking+damage high",
            DiscoveryRequest {
                min_band: Band::High,
                ..request(&[Tanking, Damage])
            },
        ),
        (
            "potential base",
            DiscoveryRequest {
                tier: Tier::Potential,
                stage: StageChoice::Base,
                ..request(&[Damage])
            },
        ),
    ] {
        let started = std::time::Instant::now();
        let response = index.discover(&r, &CurrentStages::default()).unwrap();
        println!(
            "{name}: {:?} ({} results, {} bytes)",
            started.elapsed(),
            response.results.len(),
            serde_json::to_string(&response).unwrap().len()
        );
    }
    let started = std::time::Instant::now();
    let e = index
        .explain(&ExplainRequest {
            id: hashirama,
            stage: None,
            tier: Tier::Potential,
            lens: None,
            reference_stage: None,
        })
        .unwrap();
    println!(
        "explain: {:?} ({} bytes)",
        started.elapsed(),
        serde_json::to_string(&e).unwrap().len()
    );
}
