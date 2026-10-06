//! Runtime catalogue writes (prepared for the Game Data Manager; no command writes yet): the
//! shared snapshot and every Generator session follow the catalogue revision.
use super::*;
use application::{
    catalogue::{PackInfo, ValidatedCatalogue, import_catalogue},
    desktop::reference_catalogue,
    ninja_generator as ninja,
};
use serde_json::json;

fn state() -> (tempfile::TempDir, DesktopState, GeneratorState) {
    let dir = tempfile::tempdir().unwrap();
    let catalogue = DesktopState::new(Ok(crate::open_catalogue(
        &dir.path().join("catalogue.sqlite"),
    )
    .unwrap()));
    let generators = GeneratorState::new(SharedSnapshot::new());
    (dir, catalogue, generators)
}
/// The seed with one Ninja fewer: a catalogue change that keeps every Equipment set.
fn changed() -> ValidatedCatalogue {
    let seed = reference_catalogue().unwrap();
    let documents: Vec<String> = seed
        .documents()
        .iter()
        .filter(|d| !d.contains("\"ninja:kamado_nezuko\""))
        .cloned()
        .collect();
    let mut assets = seed.snapshot().assets.clone();
    assets
        .entity_assets
        .retain(|a| a.entity_id.0 != "ninja:kamado_nezuko");
    let used: Vec<_> = assets
        .entity_assets
        .iter()
        .map(|a| a.asset_id.clone())
        .collect();
    assets.assets.retain(|a| used.contains(&a.id));
    ValidatedCatalogue::new(
        seed.info().clone(),
        documents,
        seed.stats_json().into(),
        assets,
    )
    .unwrap()
}
fn criteria() -> serde_json::Value {
    json!({"match_mode": "ALL", "criteria": [
        {"stat_id": "stat:attack", "comparator": "GTE", "value": 40}
    ]})
}
fn eq_request() -> equipment::SearchRequest {
    serde_json::from_value(json!({"query": criteria(), "limit": 2})).unwrap()
}
fn eq_page(session: &str) -> equipment::SearchPageRequest {
    serde_json::from_value(json!({
        "query": criteria(), "session": session, "page": 2, "limit": 2
    }))
    .unwrap()
}
fn ninja_start(g: &GeneratorState, snapshot: Arc<CatalogueSnapshot>) -> String {
    let query: ninja::SourcedQuery = serde_json::from_value(json!({
        "ninjas": {"source": {"type": "ALL"}, "roles": [], "manual": ["ninja:natsu_dragneel"],
                   "awakenings": ["BASE"], "natures": ["NONE"]},
        "compositions": [[6]],
        "accessory_scope": "ACTIVE_PAIRS",
        "accessory_source": "TOTAL_ACCESSORY",
        "accessory_relevance": "ANY_VALID",
        "match_mode": "ALL",
        "criteria": []
    }))
    .unwrap();
    let resolved = ninja::resolve_query(&snapshot, &InMemoryUserData::default(), &query).unwrap();
    ninja::start_resolved_sorted(&g.0.ninja, snapshot, resolved, vec![])
        .unwrap()
        .session_id
}
fn families(g: &GeneratorState, session: &str) -> Result<usize, ApiError> {
    let request: ninja::PageRequest = serde_json::from_value(json!({
        "session_id": session, "ninja_id": "ninja:natsu_dragneel", "offset": 0, "limit": 5
    }))
    .unwrap();
    ninja::families_ranked(&g.0.ninja, request)
        .map(|f| f.len())
        .map_err(ApiError::from_generator)
}
fn write(g: &GeneratorState, catalogue: &DesktopState, next: &ValidatedCatalogue) {
    g.write_catalogue(catalogue, |repository| {
        import_catalogue(repository, next).map_err(ApiError::from_read)
    })
    .unwrap();
}

/// The shared snapshot is read once, rebuilt after an explicit invalidation or a write, and
/// carries the revision it was read at. Rewriting the same catalogue keeps the revision; a write
/// whose work fails leaves the catalogue as it was.
#[test]
fn the_shared_snapshot_follows_the_catalogue_revision() {
    let (dir, catalogue, g) = state();
    let first = g.snapshot(&catalogue).unwrap();
    assert_eq!(
        first.revision, 1,
        "a first run stores the seed as revision 1"
    );
    assert!(Arc::ptr_eq(&first, &g.snapshot(&catalogue).unwrap()));
    // Explicit invalidation: a new read of the same stored catalogue, deterministically equal.
    g.0.snapshot.invalidate();
    let reread = g.snapshot(&catalogue).unwrap();
    assert!(!Arc::ptr_eq(&first, &reread));
    assert_eq!(reread.identity(), first.identity());
    assert_eq!(
        serde_json::to_value(&*reread).unwrap(),
        serde_json::to_value(&*first).unwrap()
    );
    // A write that changes the catalogue: the next read is the next revision.
    write(&g, &catalogue, &changed());
    let after = g.snapshot(&catalogue).unwrap();
    assert_eq!(after.revision, 2);
    assert_eq!(after.contents.len(), first.contents.len() - 1);
    // Same base pack and version, another revision: another catalogue.
    assert_eq!(
        (&after.info.id, &after.info.version),
        (&first.info.id, &first.info.version)
    );
    assert_ne!(after.identity(), first.identity());
    // The same catalogue written again keeps its revision.
    write(&g, &catalogue, &changed());
    assert_eq!(g.snapshot(&catalogue).unwrap().identity(), after.identity());
    // A write whose work fails before writing leaves the revision and the content as they were.
    let failed = g.write_catalogue(&catalogue, |_| {
        Err::<(), _>(ApiError::invalid("refused before writing"))
    });
    assert_eq!(failed.unwrap_err().message, "refused before writing");
    let unchanged = g.snapshot(&catalogue).unwrap();
    assert_eq!(unchanged.identity(), after.identity());
    assert_eq!(unchanged.contents.len(), after.contents.len());
    // A write the store refuses halfway is rolled back with its revision: nothing changes.
    let other = ValidatedCatalogue::new(
        PackInfo {
            id: "other".into(),
            version: "9".into(),
        },
        reference_catalogue().unwrap().documents().to_vec(),
        reference_catalogue().unwrap().stats_json().into(),
        Default::default(),
    )
    .unwrap();
    let side = rusqlite::Connection::open(dir.path().join("catalogue.sqlite")).unwrap();
    side.execute_batch("CREATE TRIGGER fail_write BEFORE INSERT ON catalogue_content BEGIN SELECT RAISE(ABORT, 'injected write failure'); END;").unwrap();
    let refused = g.write_catalogue(&catalogue, |repository| {
        import_catalogue(repository, &other).map_err(ApiError::from_read)
    });
    assert!(
        refused
            .unwrap_err()
            .message
            .contains("injected write failure")
    );
    let kept = g.snapshot(&catalogue).unwrap();
    assert_eq!(kept.identity(), after.identity());
    assert_eq!(kept.contents.len(), after.contents.len());
    side.execute_batch("DROP TRIGGER fail_write").unwrap();
}

/// After a write no Generator serves a session of the previous revision: Equipment pages are
/// ranked again over the new catalogue, a request still holding the old snapshot publishes
/// nothing, and a Ninja session id of the old revision no longer answers.
#[test]
fn a_catalogue_write_invalidates_every_generator_session() {
    let (_dir, catalogue, g) = state();
    let before = g.snapshot(&catalogue).unwrap();
    let pool = application::candidate_source::all_equipment_pool(&before).unwrap();
    let first = equipment::start_search(&g.0.equipment, &before, pool, &eq_request()).unwrap();
    let builds = g.0.equipment.builds();
    // Page 2 of the same revision comes from the session: nothing is ranked again.
    equipment::search_page(&g.0.equipment, &before, &eq_page(&first.session)).unwrap();
    assert_eq!(g.0.equipment.builds(), builds);
    let ninja_session = ninja_start(&g, before.clone());
    assert!(families(&g, &ninja_session).unwrap() > 0);

    write(&g, &catalogue, &changed());
    assert!(g.0.equipment.current().is_none());
    assert!(g.0.accessory.current().is_none());
    assert!(g.0.ninja.current().is_none());
    assert_eq!(g.0.equipment.revision_floor(), 2);
    // The old session cannot be served: the page is ranked again over the new revision.
    let after = g.snapshot(&catalogue).unwrap();
    let page = equipment::search_page(&g.0.equipment, &after, &eq_page(&first.session)).unwrap();
    assert_eq!(g.0.equipment.builds(), builds + 1);
    assert_ne!(page.session, first.session);
    // A request that still holds the old snapshot cannot publish a session of it.
    let stale = equipment::start_search(
        &g.0.equipment,
        &before,
        application::candidate_source::all_equipment_pool(&before).unwrap(),
        &eq_request(),
    )
    .map_err(ApiError::from_generator)
    .unwrap_err();
    assert_eq!(stale.code, "CATALOGUE_CHANGED");
    // The Ninja session of the old revision has expired; a new one works.
    assert_eq!(
        families(&g, &ninja_session).unwrap_err().code,
        "SESSION_EXPIRED"
    );
    let fresh = ninja_start(&g, after);
    assert!(families(&g, &fresh).unwrap() > 0);
}
