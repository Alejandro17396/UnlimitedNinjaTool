//! Hito A: complete declarative CC catalogue and query/legacy contracts, no combat simulation.
use application::{
    catalogue::*,
    mechanics::validate_actions,
    parse_content,
    presentation::player as player_dto,
    strategic_discovery::{DiscoveryIndex, ExplainRequest},
};
use domain::*;
use engine::strategic::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    path::Path,
    sync::{Arc, OnceLock},
};

fn production() -> &'static CatalogueSnapshot {
    static SNAPSHOT: OnceLock<CatalogueSnapshot> = OnceLock::new();
    SNAPSHOT.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
        load_catalogue(&root, &root.join("catalogue.json"))
            .unwrap()
            .snapshot()
            .clone()
    })
}
fn ninja(name: &str) -> &NinjaDefinition {
    production()
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.name == name => Some(n),
            _ => None,
        })
        .unwrap()
}
fn raw_ninja(name: &str) -> Value {
    let id = ninja(name).id.0.replace(':', "_");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package/content");
    serde_json::from_str(&std::fs::read_to_string(root.join(format!("{id}.json"))).unwrap())
        .unwrap()
}
fn atoms(name: &str) -> Vec<SignalAtom> {
    ninja_signals(ninja(name), &Stage::default(), &production().stats)
        .unwrap()
        .atoms
        .into_iter()
        .filter(|a| a.axis == Axis::CcApplication)
        .collect()
}
fn attempt(atom: &SignalAtom) -> &CcAttempt {
    match &atom.signal {
        Signal::Status {
            cc_attempt: Some(cc),
            ..
        } => cc,
        _ => panic!("Missing CC contract"),
    }
}

#[test]
fn complete_catalogue_is_typed_validated_and_extractable() {
    let snapshot = production();
    let ninjas: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(n) => Some(n),
            _ => None,
        })
        .collect();
    assert_eq!(ninjas.len(), 81);
    assert_eq!(ninjas.iter().map(|n| n.skills.len()).sum::<usize>(), 89);
    assert_eq!(
        snapshot.stats.statuses.iter().filter(|s| s.is_cc()).count(),
        18
    );
    assert!(
        snapshot
            .stats
            .statuses
            .iter()
            .filter(|s| s.is_cc())
            .all(|s| s.control_function.is_some() && s.removal_policy.is_some())
    );
    let mut ids = BTreeSet::new();
    let (mut apps, mut rates, mut direct, mut skills, mut groups, mut alternatives) =
        (0, 0, 0, 0, 0, 0);
    for n in ninjas {
        for skill in &n.skills {
            skills += usize::from(skill.effects.iter().any(|e| e.cc_attempt.is_some()));
            groups += skill.cc_choice_groups.len();
            alternatives += skill
                .cc_choice_groups
                .iter()
                .map(|g| g.alternatives.len())
                .sum::<usize>();
            for e in &skill.effects {
                let Some(cc) = &e.cc_attempt else {
                    continue;
                };
                assert!(ids.insert(e.id.clone()));
                apps += 1;
                match cc.application {
                    CcApplicationMode::RateBased { base_points } => {
                        assert!(base_points >= 0.0);
                        rates += 1;
                    }
                    CcApplicationMode::Direct => direct += 1,
                    CcApplicationMode::Unknown { .. } => panic!("Audited application is UNKNOWN"),
                }
            }
        }
        let signals = ninja_signals(n, &Stage::default(), &snapshot.stats).unwrap();
        let cc_atoms: Vec<_> = signals
            .atoms
            .iter()
            .filter(|a| a.axis == Axis::CcApplication)
            .collect();
        assert_eq!(
            cc_atoms.len(),
            n.skills
                .iter()
                .flat_map(|s| &s.effects)
                .filter(|e| e.cc_attempt.is_some())
                .count()
        );
        for atom in cc_atoms {
            assert_eq!(atom.availability.level, AvailabilityLevel::Event);
            assert_eq!(atom.value, None);
            assert!(matches!(
                &atom.signal,
                Signal::Status {
                    removal_policy: Some(_),
                    control_function: Some(_),
                    cc_attempt: Some(_),
                    ..
                }
            ));
            assert_eq!(
                attempt(atom).choice.is_some(),
                matches!(
                    &atom.signal,
                    Signal::Status {
                        cc_choice_group: Some(_),
                        ..
                    }
                )
            );
        }
    }
    assert_eq!(
        (apps, rates, direct, skills, groups, alternatives),
        (93, 72, 21, 51, 9, 18)
    );
}

#[test]
fn five_representative_cases_and_source_variants_survive_extraction() {
    let shika = atoms("Shikamaru Nara");
    assert_eq!(shika.len(), 2);
    assert!(shika.iter().all(|a| attempt(a).choice.is_none()
        && attempt(a).variant == SkillVariant::Special
        && attempt(a).application == CcApplicationMode::RateBased { base_points: 90.0 }));
    let baryon = atoms("Baryon Naruto");
    assert_eq!(baryon.len(), 3);
    assert_eq!(
        baryon
            .iter()
            .filter(|a| attempt(a).choice.is_some())
            .count(),
        2
    );
    let hotaru = atoms("Hotaru");
    assert_eq!(hotaru.len(), 2);
    assert!(
        hotaru
            .iter()
            .all(|a| attempt(a).application == CcApplicationMode::Direct
                && attempt(a).variant == SkillVariant::Normal
                && a.recipients.selector.selection == Selection::Random
                && a.recipients.selector.quantity == Some(1))
    );
    assert_eq!(hotaru[0].availability.chance, None);
    assert_eq!(hotaru[1].availability.chance, Some(35.0));
    assert_eq!(
        hotaru[1].availability.chance_scope,
        Some(ChanceScope::PerActivation)
    );
    assert_eq!(
        attempt(&hotaru[1])
            .target_context
            .as_ref()
            .unwrap()
            .exclude_selected_by
            .as_ref(),
        Some(&hotaru[0].provenance.effect_id)
    );
    assert_eq!(atoms("Kamado Nezuko").len(), 3);
    let terumi = atoms("Terumi Mei");
    assert_eq!(terumi.len(), 3);
    assert!(
        terumi
            .iter()
            .filter(|a| attempt(a).choice.is_some())
            .all(|a| a.recipients.selector.selection == Selection::All
                && a.recipients.selector.roles.is_empty())
    );
    assert_eq!(
        attempt(&atoms("4-Tail Roshi")[0]).variant,
        SkillVariant::Normal
    );
    assert_eq!(attempt(&atoms("Hades")[0]).variant, SkillVariant::Normal);
    assert_eq!(attempt(&atoms("Hades")[1]).variant, SkillVariant::Special);
    assert_eq!(
        attempt(&atoms("Daiguren Toshiro")[0]).variant,
        SkillVariant::PublishedUnspecified
    );
    for stage in ninja_stages(ninja("Sakon Ukon")).unwrap() {
        let signals = ninja_signals(ninja("Sakon Ukon"), &stage, &production().stats).unwrap();
        assert_eq!(
            signals
                .atoms
                .iter()
                .filter(|a| a.axis == Axis::CcApplication)
                .count(),
            1
        );
    }
}

#[test]
fn query_dtos_expose_contract_without_new_control_ranking() {
    let index = DiscoveryIndex::build(Arc::new(production().clone()));
    let response = index
        .explain(&ExplainRequest {
            id: ninja("Hotaru").id.clone(),
            stage: Some(Stage::default()),
            tier: Tier::Potential,
            lens: None,
            reference_stage: None,
        })
        .unwrap();
    let encoded = serde_json::to_value(response).unwrap();
    fn collect_cc<'a>(v: &'a Value, result: &mut Vec<&'a Value>) {
        match v {
            Value::Object(o) => {
                if let Some(cc) = o.get("cc") {
                    result.push(cc);
                }
                for child in o.values() {
                    collect_cc(child, result);
                }
            }
            Value::Array(a) => {
                for child in a {
                    collect_cc(child, result);
                }
            }
            _ => {}
        }
    }
    let mut found = vec![];
    collect_cc(&encoded, &mut found);
    let unique: std::collections::BTreeMap<_, _> = found
        .into_iter()
        .map(|cc| (cc["effect_id"].as_str().unwrap(), cc))
        .collect();
    assert_eq!(unique.len(), 2);
    assert!(unique.values().all(|cc| cc["entity_id"].as_str()
        == Some(ninja("Hotaru").id.0.as_str())
        && cc["unit"]["ability"]["skill_id"].as_str()
            == Some(ninja("Hotaru").skills[0].id.as_str())
        && cc["trigger"] == "ON_SKILL"
        && cc["conditions"] == json!([])));
    assert!(
        unique
            .values()
            .all(|cc| cc["attempt"]["application"]["type"] == "DIRECT")
    );
    assert_eq!(
        unique
            .values()
            .filter(|cc| cc["proc"].as_f64() == Some(35.0))
            .count(),
        1
    );
    let content = Content::NinjaDefinition(ninja("Hotaru").clone());
    let dto = player_dto(&content, &production().stats).unwrap();
    let cc: Vec<_> = dto
        .effects
        .iter()
        .filter(|e| e.cc_attempt.is_some())
        .collect();
    assert_eq!(cc.len(), 2);
    assert_eq!(
        cc[1].chance,
        "Direct application · 35% chance of additional attempt per skill use"
    );
    assert_eq!(
        cc[0]
            .status_help
            .as_ref()
            .unwrap()
            .removal_policy
            .as_deref(),
        Some("UNCLEANSABLE")
    );
}

#[test]
fn legacy_pack_is_readable_and_never_infers_base_100() {
    let mut raw = raw_ninja("Kamado Nezuko");
    for s in raw["skills"].as_array_mut().unwrap() {
        s.as_object_mut().unwrap().remove("cc_choice_groups");
        for e in s["effects"].as_array_mut().unwrap() {
            e.as_object_mut().unwrap().remove("cc_attempt");
        }
    }
    let Content::NinjaDefinition(mut n) = parse_content(&raw.to_string()).unwrap() else {
        panic!()
    };
    let signals = ninja_signals(&n, &Stage::default(), &production().stats).unwrap();
    for a in signals
        .atoms
        .iter()
        .filter(|a| a.axis == Axis::CcApplication)
    {
        assert!(matches!(
            attempt(a).application,
            CcApplicationMode::Unknown { .. }
        ));
    }
    // A legacy chance is preserved without claiming it is a confirmed activation proc.
    n.skills[0]
        .effects
        .iter_mut()
        .find(|e| matches!(e.actions.first(), Some(EffectAction::ApplyStatus { payload }) if payload.status_id == "status:seal"))
        .unwrap()
        .chance = Some(90.0);
    let mut snapshot = production().clone();
    let slot = snapshot
        .contents
        .iter_mut()
        .find(|c| matches!(c, Content::NinjaDefinition(d) if d.id == n.id))
        .unwrap();
    *slot = Content::NinjaDefinition(n.clone());
    let query = DiscoveryIndex::build(Arc::new(snapshot))
        .explain(&ExplainRequest {
            id: n.id.clone(),
            stage: Some(Stage::default()),
            tier: Tier::Potential,
            lens: None,
            reference_stage: None,
        })
        .unwrap();
    let encoded = serde_json::to_string(&query).unwrap();
    assert!(encoded.contains("\"legacy_chance\":90.0"));
    assert!(!encoded.contains("\"proc\":90.0"));
    // Application overrides win over the global registry in query metadata.
    let e=n.skills[0].effects.iter_mut().find(|e| matches!(&e.actions[0],EffectAction::ApplyStatus { payload } if payload.status_id == "status:seal")).unwrap();
    let EffectAction::ApplyStatus { payload } = &mut e.actions[0] else {
        panic!()
    };
    payload.removal_policy = Some(RemovalPolicy::Cleansable);
    let encoded = serde_json::to_value(&n).unwrap();
    let round_trip: NinjaDefinition = serde_json::from_value(encoded).unwrap();
    assert!(ninja_signals(&round_trip,&Stage::default(),&production().stats).unwrap().atoms.iter().any(|a|
        matches!(&a.signal,Signal::Status { status_id,removal_policy:Some(RemovalPolicy::Cleansable), .. } if status_id=="status:seal")));
}

#[test]
fn invalid_modes_choices_exclusions_and_proc_are_rejected() {
    let valid = raw_ninja("Hotaru");
    parse_content(&valid.to_string()).unwrap();
    let cc_indices: Vec<_> = valid["skills"][0]["effects"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.get("cc_attempt").is_some())
        .map(|(i, _)| i)
        .collect();
    let first = cc_indices[0];
    let second = cc_indices[1];
    for invalid in [
        json!({"type":"DIRECT","base_points":100}),
        json!({"type":"RATE_BASED"}),
        json!({"type":"RATE_BASED","base_points":-1}),
        json!({"type":"UNKNOWN","reason":""}),
    ] {
        let mut doc = valid.clone();
        doc["skills"][0]["effects"][first]["cc_attempt"]["application"] = invalid;
        assert!(parse_content(&doc.to_string()).is_err());
    }
    for chance in [-1, 101, 150] {
        let mut doc = valid.clone();
        doc["skills"][0]["effects"][second]["chance"] = json!(chance);
        assert!(parse_content(&doc.to_string()).is_err());
    }
    let mut doc = valid.clone();
    doc["skills"][0]["effects"][first]["cc_attempt"]["target_context"] =
        json!({"exclude_selected_by":valid["skills"][0]["effects"][second]["id"]});
    assert!(parse_content(&doc.to_string()).is_err());
    let mut doc = valid.clone();
    doc["skills"][0]["effects"][second]["cc_attempt"]["target_context"]["exclude_selected_by"] =
        json!("missing");
    assert!(parse_content(&doc.to_string()).is_err());
    let mut doc = valid.clone();
    doc["skills"][0]["effects"][first]["actions"][0]["status_id"] = json!("status:not_registered");
    assert!(validate_actions(&doc, Some(&production().stats.statuses)).is_err());
    let mut doc = raw_ninja("Baryon Naruto");
    doc["skills"][0]["cc_choice_groups"][0]["alternatives"][0]["weight"] = json!(60);
    assert!(parse_content(&doc.to_string()).is_err());
    doc["skills"][0]["cc_choice_groups"] = json!([]);
    assert!(parse_content(&doc.to_string()).is_err());
    let snow = atoms("Snow Sakura");
    assert_eq!(
        attempt(&snow[0]).application,
        CcApplicationMode::RateBased { base_points: 150.0 }
    );
}

#[test]
fn declarative_cc_does_not_change_existing_profile_scores_or_carrier() {
    let snapshot = production();
    for stage in [DiscoveryStage::Base, DiscoveryStage::Max] {
        let current = StrategicIndex::build(
            &StrategicCatalogue::from_contents(&snapshot.contents, &snapshot.stats),
            stage,
            StrategicConfig::default(),
        );
        let mut without_cc = current.entities().to_vec();
        for entity in &mut without_cc {
            entity.atoms.retain(|atom| atom.axis != Axis::CcApplication);
        }
        let previous =
            StrategicIndex::from_signals(without_cc, vec![], stage, StrategicConfig::default());
        for tier in [Tier::Guaranteed, Tier::Potential] {
            let request = ProfileRequest {
                tier,
                ..ProfileRequest::default()
            };
            for entity in current.entities() {
                let now = current.profile(&entity.entity.id, &request).unwrap();
                let before = previous.profile(&entity.entity.id, &request).unwrap();
                for (now, before) in now.profiles.iter().zip(&before.profiles) {
                    assert_eq!(
                        now.band, before.band,
                        "{} {:?}",
                        entity.entity.id, now.profile
                    );
                    for (now_axis, before_axis) in now.axes.iter().zip(&before.axes) {
                        assert_eq!(now_axis.axis, before_axis.axis);
                        assert_eq!(now_axis.band, before_axis.band);
                        assert_eq!(now_axis.strength, before_axis.strength);
                        let scores = |axis: &AxisResult| {
                            axis.contributions
                                .iter()
                                .map(|c| {
                                    (
                                        c.key.clone(),
                                        c.value,
                                        c.band,
                                        serde_json::to_value(&c.normalization).unwrap(),
                                    )
                                })
                                .collect::<Vec<_>>()
                        };
                        assert_eq!(
                            scores(now_axis),
                            scores(before_axis),
                            "{} {:?}",
                            entity.entity.id,
                            now_axis.axis
                        );
                    }
                    assert_eq!(now.strong_axes, before.strong_axes);
                    assert_eq!(now.breadth_lift, before.breadth_lift);
                }
                assert_eq!(
                    serde_json::to_value(&now.carrier).unwrap(),
                    serde_json::to_value(&before.carrier).unwrap()
                );
            }
        }
    }
}
