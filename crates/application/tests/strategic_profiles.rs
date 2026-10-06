//! Strategic Profiles use cases over a catalogue snapshot (the real package).
use application::{catalogue::*, strategic_profiles::*};
use domain::*;
use engine::strategic::{Axis, Band, EntityKind, StrategicProfile, Tier};
use std::path::Path;

fn production() -> CatalogueSnapshot {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone()
}
fn ninja_id(snapshot: &CatalogueSnapshot, name: &str) -> ContentId {
    snapshot
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.name == name => Some(n.id.clone()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn profiles_default_to_the_maximum_stage_and_other_stages_are_evaluated_on_request() {
    let snapshot = production();
    let before = serde_json::to_value(&snapshot).unwrap();
    let pain = ninja_id(&snapshot, "Human Path Pain");
    let max = strategic_profile(&snapshot, &pain, &ProfileRequest::default()).unwrap();
    assert_eq!(max.stage.0, "AW1");
    let has_ignore = |p: &EntityProfile| {
        p.profile(StrategicProfile::Damage)
            .axes
            .iter()
            .any(|a| a.axis == Axis::IgnoreDef)
    };
    assert!(has_ignore(&max));
    let base = strategic_profile_at(
        &snapshot,
        &pain,
        &Stage("BASE".into()),
        &ProfileRequest::default(),
    )
    .unwrap();
    assert_eq!(base.stage.0, "BASE");
    assert!(!has_ignore(&base));
    assert!(
        strategic_profile_at(
            &snapshot,
            &pain,
            &Stage("AW9".into()),
            &ProfileRequest::default()
        )
        .is_err()
    );
    // Read-only.
    assert_eq!(serde_json::to_value(&snapshot).unwrap(), before);
}

#[test]
fn queries_read_the_active_catalogue_only() {
    let mut snapshot = production();
    let query = ProfileQuery {
        kinds: vec![EntityKind::Ninja],
        request: ProfileRequest {
            tier: Tier::Base,
            ..Default::default()
        },
        ..ProfileQuery::new([StrategicProfile::Tanking, StrategicProfile::Damage])
    };
    let matches = strategic_query(&snapshot, &query).unwrap();
    assert!(!matches.is_empty());
    assert!(matches.iter().all(|m| m.bottleneck >= Band::Moderate));
    let first = matches[0].entity.id.clone();
    snapshot.archived.insert(first.0.clone());
    let without = strategic_query(&snapshot, &query).unwrap();
    assert!(without.iter().all(|m| m.entity.id != first));
    assert!(strategic_profile(&snapshot, &first, &ProfileRequest::default()).is_err());
    let index = strategic_index(&snapshot, DiscoveryStage::Max, StrategicConfig::default());
    assert!(index.signals(&first).is_none());
}
