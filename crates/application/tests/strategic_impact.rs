//! Phase A source-role restrictions and transparent raw positions, independent of legacy bands.
use application::{catalogue::*, strategic_impact::*};
use domain::*;
use engine::strategic::EntityKind;
use engine::strategic::*;
use std::{
    path::Path,
    sync::{Arc, OnceLock},
};

fn production() -> CatalogueSnapshot {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone()
}
fn index() -> &'static ImpactDiscoveryIndex {
    static I: OnceLock<ImpactDiscoveryIndex> = OnceLock::new();
    I.get_or_init(|| ImpactDiscoveryIndex::build(&production(), DiscoveryStage::Max).unwrap())
}
fn request(role: NinjaRoleFilter) -> ImpactDiscoveryRequest {
    ImpactDiscoveryRequest {
        impact: ImpactRequest {
            recipient: ImpactRecipient::SelfOnly,
            nature: ImpactNaturePolicy::BestCompatible,
            opponent: None,
            tier: Tier::Base,
        },
        role,
    }
}
#[test]
fn role_filter_only_restricts_legacy_ninja_results_with_identical_global_bands_and_order() {
    let mut q = ProfileQuery::new([StrategicProfile::Tanking, StrategicProfile::AntiControl])
        .with_min_band(Band::High);
    q.kinds = vec![EntityKind::Ninja];
    let all = index()
        .legacy_ninja_query(&q, NinjaRoleFilter::All)
        .unwrap();
    assert_eq!(
        all.iter()
            .map(|m| m.entity.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Jugo Sage", "Utakata"]
    );
    assert_eq!(
        serde_json::to_value(&all).unwrap(),
        serde_json::to_value(index().scorer().query(&q).unwrap()).unwrap()
    );
    let supports = index()
        .legacy_ninja_query(&q, NinjaRoleFilter::Supporter)
        .unwrap();
    assert_eq!(supports.len(), 1);
    assert_eq!(supports[0].entity.name, "Utakata");
    assert_eq!(
        serde_json::to_value(&supports[0]).unwrap(),
        serde_json::to_value(&all[1]).unwrap()
    );
    assert!(
        index()
            .legacy_ninja_query(&q, NinjaRoleFilter::Assaulter)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        index()
            .legacy_ninja_query(&q, NinjaRoleFilter::Vanguard)
            .unwrap()[0]
            .entity
            .name,
        "Jugo Sage"
    );
    assert_eq!(
        index().scorer().config().normalization,
        StrategicConfig::default().normalization
    );
}
#[test]
fn role_references_include_all_comparable_candidates_zeros_and_ties_without_bands() {
    let all = index().discover(&request(NinjaRoleFilter::All)).unwrap();
    assert_eq!(all.comparable_candidates, 81);
    assert_eq!(all.results.len(), 81);
    let moon = all
        .results
        .iter()
        .find(|r| r.projection.entity.name == "Uchiha Madara (Moon's Eye)")
        .unwrap();
    let cc = moon
        .within_role
        .iter()
        .find(|p| p.metric == ImpactMetric::AntiControl)
        .unwrap();
    assert_eq!(
        (cc.value, cc.rank_first, cc.rank_last, cc.total_candidates),
        (70., 1, 1, 38)
    );
    assert!((cc.raw_midrank_percentile - (37.5 / 38.)).abs() < 1e-9);
    assert!(serde_json::to_value(cc).unwrap().get("band").is_none());
    let daiguren = all
        .results
        .iter()
        .find(|r| r.projection.entity.name == "Daiguren Toshiro")
        .unwrap();
    let cc = daiguren
        .within_role
        .iter()
        .find(|p| p.metric == ImpactMetric::AntiControl)
        .unwrap();
    assert_eq!((cc.value, cc.rank_first, cc.total_candidates), (75., 8, 30));
    let zero = all
        .results
        .iter()
        .find(|r| r.projection.entity.name == "Kyūbi Minato")
        .unwrap();
    let hp = zero
        .within_role
        .iter()
        .find(|p| p.metric == ImpactMetric::FinalDamageDefensive)
        .unwrap();
    assert_eq!(hp.value, 0.);
    assert!(hp.rank_last > hp.rank_first);
}
#[test]
fn filtering_secondary_results_preserves_the_full_role_reference_and_contexts() {
    let all = index().discover(&request(NinjaRoleFilter::All)).unwrap();
    for (filter, count) in [
        (NinjaRoleFilter::Vanguard, 13),
        (NinjaRoleFilter::Assaulter, 30),
        (NinjaRoleFilter::Supporter, 38),
    ] {
        let filtered = index().discover(&request(filter)).unwrap();
        assert_eq!(filtered.results.len(), count);
        assert_eq!(filtered.comparable_candidates, 81);
        for row in filtered.results {
            let original = all
                .results
                .iter()
                .find(|r| r.projection.entity.id == row.projection.entity.id)
                .unwrap();
            assert_eq!(
                serde_json::to_value(original).unwrap(),
                serde_json::to_value(row).unwrap()
            );
        }
    }
}
#[test]
fn allies_comparisons_exclude_the_source_itself_and_keep_role_of_source_explicit() {
    let snapshot = production();
    let n = snapshot
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.name == "Hyūga Neji" => Some(n),
            _ => None,
        })
        .unwrap();
    let actor = engine::ninja_build::ninja_actor(
        n,
        &ProfileNinja {
            character_id: n.id.clone(),
            nature: Nature::Water,
            awakening_stage: Stage::default(),
            opponent: None,
        },
    );
    let mut r = request(NinjaRoleFilter::Supporter);
    r.impact.recipient = ImpactRecipient::Ally { actor };
    let result = index().discover(&r).unwrap();
    assert_eq!(result.comparable_candidates, 80);
    assert_eq!(result.results.len(), 37);
    assert!(
        result
            .results
            .iter()
            .all(|p| p.projection.recipient == ImpactRecipientKind::Allies
                && p.projection.entity.id != n.id)
    );
    assert!(
        result
            .results
            .iter()
            .flat_map(|p| &p.within_role)
            .all(|p| p.role == NinjaRole::Support && p.total_candidates == 37)
    );
}
#[test]
fn archived_content_never_enters_projection_and_stale_archived_scorer_is_rejected() {
    let mut snapshot = production();
    let scorer = Arc::new(application::strategic_profiles::strategic_index(
        &snapshot,
        DiscoveryStage::Max,
        StrategicConfig::default(),
    ));
    let n = scorer
        .entities()
        .iter()
        .find(|e| e.entity.name == "Utakata")
        .unwrap()
        .entity
        .id
        .clone();
    snapshot.archived.insert(n.0.clone());
    assert!(ImpactDiscoveryIndex::from_scorer(&snapshot, scorer).is_err());
    let i = ImpactDiscoveryIndex::build(&snapshot, DiscoveryStage::Max).unwrap();
    assert!(
        i.project(&n, &request(NinjaRoleFilter::All).impact)
            .is_err()
    );
    assert_eq!(
        i.discover(&request(NinjaRoleFilter::All))
            .unwrap()
            .comparable_candidates,
        80
    );
}
