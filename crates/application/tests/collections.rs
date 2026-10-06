//! Collections / Generation Pools: resolution of Candidate Sources against the current catalogue,
//! and the guarantee that a search from a Collection is the search over its explicit pool.
//!
//! The independent side of every equivalence is the engine fed directly with a pool built here by
//! filtering `catalogue_pool`, so the application's resolution, freezing and expansion are never
//! compared with themselves.
use application::{
    accessory_generator as acc, candidate_source::*, catalogue::*, collections,
    desktop::reference_catalogue, equipment_generator as eq, ninja_generator as ng,
    search_session::ComputeGate, stat_maximum::*, user_data::*,
};
use domain::*;
use engine::{
    accessory_generator::AccessorySolver,
    accessory_pool::{AccessoryPool, catalogue_pool as accessory_catalogue_pool},
    equipment_generator::EquipmentSolver,
    equipment_pool::{EquipmentPool, catalogue_pool as equipment_catalogue_pool},
    stat_maximum::{MaximumStatus, SingleStatObjective},
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, sync::Arc};

const FLAT: &str = "ADD_FLAT|ADDITIVE";
const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";
const IZANAMI: &str = "equipment_set:izanami";
const IRON_WILL: &str = "equipment_set:iron_will";
const YIN_YANG: &str = "equipment_set:yin_yang";
const A_IZANAMI: &str = "accessory_set:izanami";
const A_SENJU: &str = "accessory_set:senju";
const A_GUREN: &str = "accessory_set:guren";

fn snapshot() -> Arc<CatalogueSnapshot> {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    Arc::new(r.snapshot().unwrap().unwrap())
}
/// The same catalogue without one definition: what a catalogue that lost (or has not yet gained)
/// a set looks like.
fn without(snapshot: &CatalogueSnapshot, id: &str) -> Arc<CatalogueSnapshot> {
    let mut copy = snapshot.clone();
    copy.contents.retain(|c| entry(c).id.0 != id);
    Arc::new(copy)
}
fn id(text: &str) -> ContentId {
    ContentId(text.into())
}
fn all_stages(set: &str) -> CollectionMember {
    CollectionMember {
        content_id: id(set),
        stage_policy: Some(StagePolicy::AllRegisteredStages),
    }
}
fn exact(set: &str, stage: &str) -> CollectionMember {
    CollectionMember {
        content_id: id(set),
        stage_policy: Some(StagePolicy::ExactStage {
            stage: Stage(stage.into()),
        }),
    }
}
fn ninja(id_text: &str) -> CollectionMember {
    CollectionMember {
        content_id: id(id_text),
        stage_policy: None,
    }
}
/// A Collection built through the use cases (so every member is checked against the catalogue).
fn make(
    repo: &mut InMemoryUserData,
    snapshot: &CatalogueSnapshot,
    domain: CollectionDomain,
    name: &str,
    members: &[CollectionMember],
) -> CollectionId {
    let created = collections::create(snapshot, repo, domain, name).unwrap();
    for member in members {
        collections::add_member(snapshot, repo, created.id, member).unwrap();
    }
    created.id
}
fn source(id: CollectionId) -> CandidateSource {
    CandidateSource::Collection { id }
}
fn error_code(error: &(dyn std::error::Error + Send + Sync + 'static)) -> String {
    if let Some(e) = error.downcast_ref::<PoolError>() {
        return e.code.into();
    }
    match error.downcast_ref::<UserDataError>() {
        Some(UserDataError::CollectionNotFound(_)) => "NOT_FOUND".into(),
        Some(UserDataError::InvalidCollection(_)) => "INVALID_COLLECTION".into(),
        Some(UserDataError::DuplicateCollectionName(_)) => "DUPLICATE_NAME".into(),
        Some(UserDataError::CollectionMemberNotFound(..)) => "NOT_FOUND".into(),
        _ => format!("OTHER: {error}"),
    }
}

// -- Independent explicit pools ---------------------------------------------------------------------

fn equipment_defs(snapshot: &CatalogueSnapshot) -> Vec<&EquipmentSetDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::EquipmentSetDefinition(d) => Some(d),
            _ => None,
        })
        .collect()
}
fn accessory_defs(snapshot: &CatalogueSnapshot) -> Vec<&AccessorySetDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::AccessorySetDefinition(d) => Some(d),
            _ => None,
        })
        .collect()
}
/// Every candidate of the sets named, at the stage named (any stage for `None`).
fn explicit_equipment(
    snapshot: &CatalogueSnapshot,
    wanted: &[(&str, Option<&str>)],
) -> Vec<EquipmentSelection> {
    equipment_catalogue_pool(&equipment_defs(snapshot))
        .unwrap()
        .into_iter()
        .filter(|s| {
            wanted
                .iter()
                .any(|(set, stage)| s.set_id.0 == *set && stage.is_none_or(|st| s.stage.0 == st))
        })
        .collect()
}
fn explicit_accessories(
    snapshot: &CatalogueSnapshot,
    wanted: &[(&str, Option<&str>)],
) -> Vec<AccessorySelection> {
    accessory_catalogue_pool(&accessory_defs(snapshot))
        .unwrap()
        .into_iter()
        .filter(|s| {
            wanted
                .iter()
                .any(|(set, stage)| s.set_id.0 == *set && stage.is_none_or(|st| s.stage.0 == st))
        })
        .collect()
}
fn sort_key<T: serde::Serialize>(items: Vec<T>) -> Vec<String> {
    let mut keys: Vec<String> = items
        .iter()
        .map(|i| serde_json::to_string(i).unwrap())
        .collect();
    keys.sort();
    keys
}

fn eq_query() -> eq::GeneratorQuery {
    serde_json::from_value(json!({"match_mode": "ALL", "criteria": [
        {"stat_id": "stat:attack", "comparator": "GTE", "value": 0}
    ]}))
    .unwrap()
}
fn acc_query() -> acc::AccessoryGeneratorQuery {
    serde_json::from_value(json!({"match_mode": "ALL", "criteria": [
        {"stat_id": "stat:attack", "comparator": "GTE", "value": 0}
    ]}))
    .unwrap()
}
fn eq_request(source: CandidateSource, limit: usize) -> eq::SearchRequest {
    serde_json::from_value(json!({"query": eq_query(), "source": source, "limit": limit})).unwrap()
}
fn acc_request(source: CandidateSource, limit: usize) -> acc::SearchRequest {
    serde_json::from_value(json!({"query": acc_query(), "source": source, "limit": limit})).unwrap()
}
fn eq_slot() -> eq::EquipmentSearches {
    eq::EquipmentSearches::new("equipment", Arc::new(ComputeGate::default()))
}
fn acc_slot() -> acc::AccessorySearches {
    acc::AccessorySearches::new("accessory", Arc::new(ComputeGate::default()))
}
/// The contribution types the reference catalogue has for each statistic used here.
fn objective(stat: &str) -> SingleStatObjective {
    SingleStatObjective {
        stat_id: stat.into(),
        kind_id: if stat == "stat:physical_attack" {
            PERCENT
        } else {
            FLAT
        }
        .into(),
    }
}
/// What a page of Structural Combinations says, as the engine says it.
fn engine_equipment_view(
    snapshot: &CatalogueSnapshot,
    pool: &[EquipmentSelection],
    limit: usize,
) -> Vec<Value> {
    let defs = equipment_defs(snapshot);
    let solver = EquipmentSolver::new(&eq_query(), pool, &defs, &snapshot.stats).unwrap();
    let page = solver.combinations_page(None, limit).unwrap();
    assert!(page.order_complete);
    page.combinations
        .iter()
        .map(|c| {
            json!({
                "id": serde_json::to_string(&c.sets).unwrap(),
                "variants": c.variant_count,
                "complete": c.complete,
                "profiles": c.profiles.iter().map(|p| json!({
                    "id": serde_json::to_string(&p.key).unwrap(),
                    "count": p.variants.count,
                })).collect::<Vec<_>>(),
            })
        })
        .collect()
}
fn application_equipment_view(page: &eq::SearchPageDto) -> Vec<Value> {
    page.combinations
        .iter()
        .map(|c| {
            json!({
                "id": c.id,
                "variants": c.variant_count,
                "complete": c.complete,
                "profiles": c.profiles.iter().map(|p| json!({
                    "id": p.id,
                    "count": p.variants.count,
                })).collect::<Vec<_>>(),
            })
        })
        .collect()
}
fn sets_of(loadout: &ManualEquipmentLoadout) -> BTreeSet<String> {
    loadout
        .slots()
        .iter()
        .filter_map(|(_, s)| s.map(|s| s.set_id.0.clone()))
        .collect()
}

// -- Use cases and resolution -----------------------------------------------------------------------

#[test]
fn members_are_checked_against_the_catalogue_when_they_are_written() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let ninjas = collections::create(&snap, &mut repo, CollectionDomain::Ninja, "Owned").unwrap();
    let sets = collections::create(&snap, &mut repo, CollectionDomain::Equipment, "Owned").unwrap();
    let accessories =
        collections::create(&snap, &mut repo, CollectionDomain::Accessory, "owned").unwrap();
    // The same name in the three domains is three Collections; a second one in a domain is not.
    assert_eq!(
        (ninjas.id, sets.id, accessories.id),
        (CollectionId(1), CollectionId(2), CollectionId(3))
    );
    let duplicate =
        collections::create(&snap, &mut repo, CollectionDomain::Ninja, " OWNED ").unwrap_err();
    assert_eq!(error_code(duplicate.as_ref()), "DUPLICATE_NAME");

    for (collection, member, why) in [
        // Wrong domain: an Equipment set in a Ninja Collection, a Ninja in an Equipment one...
        (
            ninjas.id,
            all_stages(IZANAMI),
            "equipment set in a Ninja Collection",
        ),
        (
            sets.id,
            ninja("ninja:natsu_dragneel"),
            "Ninja in an Equipment Collection",
        ),
        // ...an Accessory set in an Equipment Collection (known id, wrong kind)...
        (
            sets.id,
            all_stages(A_IZANAMI),
            "accessory set in an Equipment Collection",
        ),
        // ...an identity the catalogue does not have...
        (sets.id, all_stages("equipment_set:ghost"), "unknown set"),
        (ninjas.id, ninja("ninja:ghost"), "unknown Ninja"),
        // ...and an exact stage the set does not register.
        (sets.id, exact(IZANAMI, "R9"), "unregistered stage"),
        (
            accessories.id,
            exact(A_SENJU, "BASE"),
            "BASE is not UNSPECIFIED",
        ),
    ] {
        let error = collections::add_member(&snap, &mut repo, collection, &member).unwrap_err();
        assert_eq!(
            error_code(error.as_ref()),
            "INVALID_COLLECTION",
            "{why}: {error}"
        );
    }
    for c in [ninjas.id, sets.id, accessories.id] {
        assert_eq!(collections::get(&snap, &repo, c).unwrap().member_count, 0);
    }
}

#[test]
fn adding_is_idempotent_and_the_policy_is_changed_explicitly() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "Current",
        &[exact(IZANAMI, "R1")],
    );
    // Adding it again, even with another policy, changes nothing: that is what the explicit
    // operation is for.
    let again = collections::add_member(&snap, &mut repo, c, &all_stages(IZANAMI)).unwrap();
    assert_eq!(again.member_count, 1);
    assert_eq!(
        again.members[0].stage_policy,
        Some(StagePolicy::ExactStage {
            stage: Stage("R1".into())
        })
    );
    let changed = collections::set_member_policy(
        &snap,
        &mut repo,
        c,
        &id(IZANAMI),
        StagePolicy::AllRegisteredStages,
    )
    .unwrap();
    assert_eq!(
        changed.members[0].stage_policy,
        Some(StagePolicy::AllRegisteredStages)
    );
    let missing = collections::set_member_policy(
        &snap,
        &mut repo,
        c,
        &id(IRON_WILL),
        StagePolicy::AllRegisteredStages,
    )
    .unwrap_err();
    assert_eq!(error_code(missing.as_ref()), "NOT_FOUND");
}

#[test]
fn all_registered_stages_exact_stage_and_unspecified_resolve_exactly() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let equipment = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "Mixed",
        &[all_stages(IZANAMI), exact(IRON_WILL, "R2")],
    );
    let resolved = resolve_equipment_pool(&snap, &repo, &source(equipment)).unwrap();
    let defs = equipment_defs(&snap);
    let registered = |set: &str| -> Vec<Stage> {
        let d = defs.iter().find(|d| d.id.0 == set).unwrap();
        engine::equipment_pool::registered_stages(d).unwrap()
    };
    let FrozenPool::Sets { sets } = &resolved.frozen else {
        panic!("a Collection freezes its sets")
    };
    // `ALL_REGISTERED_STAGES` is every stage registered today; `EXACT_STAGE(R2)` is R2 and only R2
    // (not BASE, not "up to R2").
    assert_eq!(sets.len(), 2);
    assert_eq!(sets[0].set_id.0, IRON_WILL);
    assert_eq!(sets[0].stages, vec![Stage("R2".into())]);
    assert_eq!(sets[1].set_id.0, IZANAMI);
    assert_eq!(sets[1].stages, registered(IZANAMI));
    assert!(
        registered(IZANAMI).len() > 1,
        "the reference Izanami has several stages"
    );
    // The explicit pool is exactly the candidates of those sets at those stages.
    let expanded = expand_equipment(&snap, &resolved.frozen).unwrap();
    let mut expected = explicit_equipment(&snap, &[(IZANAMI, None), (IRON_WILL, Some("R2"))]);
    assert_eq!(sort_key(expanded.clone()), sort_key(expected.clone()));
    expected.retain(|s| s.set_id.0 == IRON_WILL);
    assert!(expected.iter().all(|s| s.stage.0 == "R2"));
    assert_eq!(resolved.info.members_total, 2);
    assert_eq!(resolved.info.members_usable, 2);
    assert_eq!(resolved.info.candidate_count, expanded.len());

    // UNSPECIFIED is a real stage of Senju, exactly that and nothing else.
    let accessories = make(
        &mut repo,
        &snap,
        CollectionDomain::Accessory,
        "Unspecified",
        &[exact(A_SENJU, "UNSPECIFIED"), all_stages(A_IZANAMI)],
    );
    let resolved = resolve_accessory_pool(&snap, &repo, &source(accessories)).unwrap();
    let expanded = expand_accessory(&snap, &resolved.frozen).unwrap();
    assert!(
        expanded
            .iter()
            .any(|s| s.set_id.0 == A_SENJU && s.stage.0 == "UNSPECIFIED")
    );
    assert!(
        expanded
            .iter()
            .filter(|s| s.set_id.0 == A_SENJU)
            .all(|s| s.stage.0 == "UNSPECIFIED")
    );
    assert_eq!(
        sort_key(expanded),
        sort_key(explicit_accessories(
            &snap,
            &[(A_SENJU, None), (A_IZANAMI, None)]
        ))
    );
}

#[test]
fn a_stored_exact_stage_the_catalogue_lacks_is_unusable_and_never_replaced() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = repo
        .create_collection(CollectionDomain::Equipment, "Old", "2026-10-05T10:00:00Z")
        .unwrap()
        .id;
    // Written long ago, when the catalogue had other stages: storage keeps it as it is.
    repo.put_member(c, &exact(IZANAMI, "R9"), "2026-10-05T10:00:00Z")
        .unwrap();
    repo.put_member(c, &all_stages(IRON_WILL), "2026-10-05T10:00:00Z")
        .unwrap();
    let dto = collections::get(&snap, &repo, c).unwrap();
    assert_eq!((dto.member_count, dto.usable_count), (2, 1));
    let izanami = dto
        .members
        .iter()
        .find(|m| m.content_id.0 == IZANAMI)
        .unwrap();
    assert_eq!(izanami.status, "STAGE_UNAVAILABLE");
    assert!(
        izanami.usable_stages.is_empty(),
        "no fallback to another stage"
    );
    let resolved = resolve_equipment_pool(&snap, &repo, &source(c)).unwrap();
    assert_eq!(
        (resolved.info.members_total, resolved.info.members_usable),
        (2, 1)
    );
    assert_eq!(resolved.info.unusable.len(), 1);
    assert_eq!(resolved.info.unusable[0].content_id.0, IZANAMI);
    let FrozenPool::Sets { sets } = &resolved.frozen else {
        panic!()
    };
    assert_eq!(
        sets.iter().map(|s| s.set_id.0.as_str()).collect::<Vec<_>>(),
        [IRON_WILL]
    );
    // Both memberships are still stored.
    assert_eq!(repo.get_collection(c).unwrap().unwrap().members.len(), 2);
}

#[test]
fn missing_references_are_counted_kept_and_recovered_when_the_catalogue_has_them_again() {
    let full = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &full,
        CollectionDomain::Equipment,
        "Three",
        &[
            all_stages(IZANAMI),
            all_stages(IRON_WILL),
            all_stages(YIN_YANG),
        ],
    );
    let reduced = without(&full, IZANAMI);
    // A catalogue without Izanami: 2 of 3 members are usable, nothing is deleted or replaced.
    let info = describe_source(&reduced, &repo, CollectionDomain::Equipment, &source(c)).unwrap();
    assert_eq!((info.members_usable, info.members_total), (2, 3));
    assert_eq!(info.unusable[0].content_id.0, IZANAMI);
    let resolved = resolve_equipment_pool(&reduced, &repo, &source(c)).unwrap();
    let FrozenPool::Sets { sets } = &resolved.frozen else {
        panic!()
    };
    assert_eq!(sets.len(), 2);
    assert!(sets.iter().all(|s| s.set_id.0 != IZANAMI));
    assert_eq!(repo.get_collection(c).unwrap().unwrap().members.len(), 3);
    // The catalogue that has it again uses it again, with no repair step.
    let back = resolve_equipment_pool(&full, &repo, &source(c)).unwrap();
    assert_eq!((back.info.members_usable, back.info.members_total), (3, 3));
    let FrozenPool::Sets { sets } = &back.frozen else {
        panic!()
    };
    assert!(sets.iter().any(|s| s.set_id.0 == IZANAMI));
}

#[test]
fn a_collection_without_usable_members_fails_and_never_becomes_all() {
    let full = snapshot();
    let mut repo = InMemoryUserData::default();
    let only = make(
        &mut repo,
        &full,
        CollectionDomain::Equipment,
        "Only Izanami",
        &[all_stages(IZANAMI)],
    );
    let empty = make(&mut repo, &full, CollectionDomain::Equipment, "Empty", &[]);
    let reduced = without(&full, IZANAMI);
    for (snap, collection) in [(&reduced, only), (&full, empty)] {
        let error = resolve_equipment_pool(snap, &repo, &source(collection)).unwrap_err();
        assert_eq!(error_code(error.as_ref()), "POOL_EMPTY", "{error}");
        // The form can still describe it (0 usable) to explain why Generate is blocked.
        let info = describe_source(
            snap,
            &repo,
            CollectionDomain::Equipment,
            &source(collection),
        )
        .unwrap();
        assert_eq!(info.members_usable, 0);
        assert_eq!(info.candidate_count, 0);
        // A search is refused too, with no pool to fall back to.
        let slot = eq_slot();
        assert!(resolve_equipment_pool(snap, &repo, &source(collection)).is_err());
        assert_eq!(slot.builds(), 0);
    }
    // Same for every domain, and for a Collection that does not exist or has another domain.
    let ninjas = make(&mut repo, &full, CollectionDomain::Ninja, "Nobody", &[]);
    assert_eq!(
        error_code(
            resolve_ninjas(&full, &repo, &source(ninjas))
                .unwrap_err()
                .as_ref()
        ),
        "POOL_EMPTY"
    );
    assert_eq!(
        error_code(
            resolve_accessory_pool(&full, &repo, &source(empty))
                .unwrap_err()
                .as_ref()
        ),
        "INVALID_COLLECTION",
        "an Equipment Collection is not an Accessory source"
    );
    assert_eq!(
        error_code(
            resolve_equipment_pool(&full, &repo, &source(CollectionId(404)))
                .unwrap_err()
                .as_ref()
        ),
        "NOT_FOUND"
    );
}

#[test]
fn the_all_source_is_exactly_the_catalogue_pool() {
    let snap = snapshot();
    let repo = InMemoryUserData::default();
    let resolved = resolve_equipment_pool(&snap, &repo, &CandidateSource::All).unwrap();
    assert_eq!(resolved.frozen, FrozenPool::All);
    assert_eq!(resolved.info.kind, "ALL");
    assert_eq!(
        expand_equipment(&snap, &FrozenPool::All).unwrap(),
        equipment_catalogue_pool(&equipment_defs(&snap)).unwrap(),
        "same candidates in the same order as before Collections existed"
    );
    assert_eq!(
        expand_accessory(&snap, &FrozenPool::All).unwrap(),
        accessory_catalogue_pool(&accessory_defs(&snap)).unwrap()
    );
    assert_eq!(resolved.info.members_usable, equipment_defs(&snap).len());
    // `All` is fully usable without any user data at all.
    let ninjas = resolve_ninjas(&snap, &repo, &CandidateSource::All).unwrap();
    assert_eq!(ninjas.ids.len(), 4);
}

// -- Equipment Generator ----------------------------------------------------------------------------

#[test]
fn an_equipment_search_from_a_collection_is_the_search_over_its_explicit_pool() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "X",
        &[all_stages(IZANAMI), exact(IRON_WILL, "R2")],
    );
    let slot = eq_slot();
    let pool = eq::resolve_source(&snap, &repo, &source(c)).unwrap();
    let first = eq::start_search(&slot, &snap, pool, &eq_request(source(c), 50)).unwrap();
    let explicit = explicit_equipment(&snap, &[(IZANAMI, None), (IRON_WILL, Some("R2"))]);
    // Combinations, profiles and counts, in the engine's own order.
    let direct = engine_equipment_view(&snap, &explicit, 50);
    assert!(!direct.is_empty());
    assert_eq!(application_equipment_view(&first), direct);
    assert_eq!(first.total_combinations, direct.len());
    // Variants of every profile of every combination: the pages hold exactly the engine's variants
    // over the explicit pool, in order, and never a set or a stage outside it.
    let defs = equipment_defs(&snap);
    let solver = EquipmentSolver::new(&eq_query(), &explicit, &defs, &snap.stats).unwrap();
    let page = solver.combinations_page(None, 50).unwrap();
    for (combination, dto) in page.combinations.iter().zip(&first.combinations) {
        for (profile, profile_dto) in combination.profiles.iter().zip(&dto.profiles) {
            let mut listed = vec![];
            let mut page_number = 1;
            loop {
                let request = eq::VariantsRequest {
                    sort: vec![],
                    query: eq_query(),
                    profile: profile_dto.key.clone(),
                    pool: first.pool.frozen.clone(),
                    page: Some(page_number),
                    limit: Some(6),
                };
                let window = eq::variants_for_snapshot(&snap, &request).unwrap();
                listed.extend(window.variants.iter().map(|v| v.loadout.clone()));
                if window.variants.is_empty() || listed.len() as u64 >= window.total {
                    break;
                }
                page_number += 1;
            }
            let direct: Vec<_> = solver
                .variants_window(&profile.key, 0, listed.len().max(1))
                .unwrap()
                .solutions
                .into_iter()
                .map(|g| g.loadout)
                .collect();
            assert_eq!(listed, direct, "variants of {}", profile_dto.id);
            for loadout in &listed {
                for (_, s) in loadout.slots() {
                    let s = s.unwrap();
                    assert!(explicit.contains(s), "{s:?} is outside the pool");
                }
            }
        }
    }
}

#[test]
fn pagination_and_variants_stay_inside_the_frozen_pool() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "Two sets",
        &[exact(IZANAMI, "BASE"), exact(IRON_WILL, "BASE")],
    );
    let slot = eq_slot();
    let pool = eq::resolve_source(&snap, &repo, &source(c)).unwrap();
    let first = eq::start_search(&slot, &snap, pool, &eq_request(source(c), 2)).unwrap();
    let allowed: BTreeSet<&str> = [IZANAMI, IRON_WILL].into();
    let mut seen = vec![];
    for page in 1..=first.page_count.max(1) {
        let request: eq::SearchPageRequest = serde_json::from_value(json!({
            "query": eq_query(), "pool": first.pool.frozen, "session": first.session,
            "page": page, "limit": 2
        }))
        .unwrap();
        let answer = eq::search_page(&slot, &snap, &request).unwrap();
        for combination in &answer.combinations {
            seen.push(combination.id.clone());
            assert!(
                combination
                    .sets
                    .iter()
                    .all(|s| allowed.contains(s.set_id.0.as_str()))
            );
            for profile in &combination.profiles {
                assert!(
                    sets_of(&profile.representative.loadout)
                        .iter()
                        .all(|s| allowed.contains(s.as_str()))
                );
                for slot_dto in &profile.representative.slots {
                    assert_eq!(
                        slot_dto.stage.0, "BASE",
                        "only the stage the membership names"
                    );
                }
            }
        }
    }
    assert_eq!(seen.len(), first.total_combinations);
    assert_eq!(
        slot.builds(),
        1,
        "pages come from the session and never rank again"
    );
}

#[test]
fn a_rebuilt_session_uses_the_original_pool_and_the_collection_can_change_meanwhile() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "Moving",
        &[all_stages(IZANAMI), all_stages(IRON_WILL)],
    );
    let slot = eq_slot();
    let pool = eq::resolve_source(&snap, &repo, &source(c)).unwrap();
    let first = eq::start_search(&slot, &snap, pool, &eq_request(source(c), 50)).unwrap();
    let frozen = first.pool.frozen.clone();
    let before = application_equipment_view(&first);

    // The Collection changes (Izanami out, Yin-Yang in), is renamed and then deleted.
    collections::remove_member(&snap, &mut repo, c, &id(IZANAMI)).unwrap();
    collections::add_member(&snap, &mut repo, c, &all_stages(YIN_YANG)).unwrap();
    collections::rename(&snap, &mut repo, c, "Renamed").unwrap();
    let late = |session: &str| -> eq::SearchPageRequest {
        serde_json::from_value(json!({
            "query": eq_query(), "pool": frozen, "session": session, "page": 1, "limit": 50
        }))
        .unwrap()
    };
    // The live session still answers, with the pool it started with.
    assert_eq!(
        application_equipment_view(&eq::search_page(&slot, &snap, &late(&first.session)).unwrap()),
        before
    );
    // A session that no longer exists is rebuilt from the pool the request carries (the original
    // one), not from the Collection as it is now.
    let rebuilt = eq::search_page(&slot, &snap, &late("expired")).unwrap();
    assert_eq!(application_equipment_view(&rebuilt), before);
    collections::delete(&mut repo, c).unwrap();
    let after_delete = eq::search_page(&slot, &snap, &late("expired-again")).unwrap();
    assert_eq!(application_equipment_view(&after_delete), before);
    assert!(
        after_delete
            .combinations
            .iter()
            .all(|c| c.sets.iter().all(|s| s.set_id.0 != YIN_YANG)),
        "the edit made after the search does not reach it"
    );

    // A NEW search from the edited Collection uses the new members.
    let edited = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "Edited",
        &[all_stages(IRON_WILL), all_stages(YIN_YANG)],
    );
    let pool = eq::resolve_source(&snap, &repo, &source(edited)).unwrap();
    let fresh = eq::start_search(&slot, &snap, pool, &eq_request(source(edited), 50)).unwrap();
    assert_ne!(application_equipment_view(&fresh), before);
    let sets: BTreeSet<String> = fresh
        .combinations
        .iter()
        .flat_map(|c| c.sets.iter().map(|s| s.set_id.0.clone()))
        .collect();
    assert!(sets.contains(YIN_YANG) && !sets.contains(IZANAMI));
}

#[test]
fn another_pool_is_another_search() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "One",
        &[all_stages(IZANAMI)],
    );
    let slot = eq_slot();
    let all = eq::resolve_source(&snap, &repo, &CandidateSource::All).unwrap();
    let a = eq::start_search(&slot, &snap, all, &eq_request(CandidateSource::All, 50)).unwrap();
    let pool = eq::resolve_source(&snap, &repo, &source(c)).unwrap();
    let b = eq::start_search(&slot, &snap, pool, &eq_request(source(c), 50)).unwrap();
    assert_ne!(a.session, b.session);
    // The older search's session was replaced; the page request carries its pool and is rebuilt
    // for that pool, not answered with the newer search's ranking.
    let late: eq::SearchPageRequest = serde_json::from_value(json!({
        "query": eq_query(), "pool": a.pool.frozen, "session": a.session, "page": 1, "limit": 50
    }))
    .unwrap();
    let answer = eq::search_page(&slot, &snap, &late).unwrap();
    assert_eq!(
        application_equipment_view(&answer),
        application_equipment_view(&a)
    );
    assert_ne!(
        application_equipment_view(&answer),
        application_equipment_view(&b)
    );
}

#[test]
fn options_follow_the_candidate_source_without_changing_the_semantic_definitions() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "Small",
        &[exact(IZANAMI, "BASE"), exact(IRON_WILL, "BASE")],
    );
    let all = eq::generator_options_for(
        &snap,
        &eq::resolve_source(&snap, &repo, &CandidateSource::All).unwrap(),
    )
    .unwrap();
    let small = eq::generator_options_for(
        &snap,
        &eq::resolve_source(&snap, &repo, &source(c)).unwrap(),
    )
    .unwrap();
    let explicit = explicit_equipment(&snap, &[(IZANAMI, Some("BASE")), (IRON_WILL, Some("BASE"))]);
    assert_eq!(all.pool_scope, "CATALOGUE");
    assert_eq!(small.pool_scope, "COLLECTION");
    assert_eq!(small.pool_size, explicit.len());
    assert!(small.pool_size < all.pool_size);
    assert!(small.search_space < all.search_space);
    assert_eq!(
        small.pool_identity,
        engine::stat_maximum::describe_pool(&explicit).identity
    );
    // Two sets can only be divided as 6, 5+1... never as three sets (2+2+2) or more.
    assert_eq!(
        small
            .compositions
            .iter()
            .map(|c| c.parts.clone())
            .collect::<Vec<_>>(),
        engine::equipment_generator::possible_compositions(2)
    );
    assert!(small.compositions.len() < all.compositions.len());
    // What a statistic or a criterion MEANS does not depend on the pool.
    assert_eq!(
        serde_json::to_value(&small.stats).unwrap(),
        serde_json::to_value(&all.stats).unwrap()
    );
    assert_eq!(small.source.members_usable, 2);
    assert_eq!(small.source.collection_name.as_deref(), Some("Small"));
}

// -- Maximum ----------------------------------------------------------------------------------------

#[test]
fn maximum_respects_the_collection_and_the_frozen_pool() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "Max",
        &[all_stages(IZANAMI), exact(IRON_WILL, "BASE")],
    );
    let scope = engine::equipment_maximum::EquipmentMaximumScope {
        compositions: vec![vec![6], vec![4, 2], vec![2, 2, 2]],
    };
    let request = |pool: MaximumPoolRequest| EquipmentMaximumRequest {
        objective: objective("stat:physical_attack"),
        pool,
        scope: scope.clone(),
    };
    let from_collection = equipment_maximum(
        &snap,
        &repo,
        &request(MaximumPoolRequest::Collection { id: c }),
    )
    .unwrap();
    // Independent: the engine over the explicit pool.
    let defs = equipment_defs(&snap);
    let explicit = EquipmentPool {
        candidates: explicit_equipment(&snap, &[(IZANAMI, None), (IRON_WILL, Some("BASE"))]),
    };
    let direct = engine::equipment_maximum::maximize_equipment(
        &objective("stat:physical_attack"),
        &explicit,
        &scope,
        &defs,
        &snap.stats,
    )
    .unwrap();
    assert_eq!(from_collection.status, MaximumStatus::Exact);
    assert_eq!(from_collection.status, direct.status);
    assert_eq!(from_collection.maximum, direct.maximum);
    assert_eq!(
        from_collection.witness.as_ref().map(|w| w.loadout.clone()),
        direct.witness.as_ref().map(|w| w.loadout.clone())
    );
    assert_eq!(from_collection.pool.identity, direct.pool.identity);
    // The witness never comes from a candidate outside the pool.
    for (_, s) in from_collection.witness.as_ref().unwrap().loadout.slots() {
        assert!(explicit.candidates.contains(s.unwrap()));
    }
    // A Maximum tied to results already applied uses their frozen pool, whatever happened to the
    // Collection since.
    let frozen = from_collection.pool.frozen.clone().unwrap();
    collections::delete(&mut repo, c).unwrap();
    let from_frozen = equipment_maximum(
        &snap,
        &repo,
        &request(MaximumPoolRequest::Frozen { pool: frozen }),
    )
    .unwrap();
    assert_eq!(from_frozen.maximum, from_collection.maximum);
    assert_eq!(from_frozen.pool.identity, from_collection.pool.identity);
    // ...while naming the deleted Collection fails instead of becoming `All`.
    let gone = equipment_maximum(
        &snap,
        &repo,
        &request(MaximumPoolRequest::Collection { id: c }),
    )
    .unwrap_err();
    assert_eq!(error_code(gone.as_ref()), "NOT_FOUND");
    // `All` is unchanged.
    let all = equipment_maximum(&snap, &repo, &request(MaximumPoolRequest::All)).unwrap();
    let all_direct = engine::equipment_maximum::maximize_equipment(
        &objective("stat:physical_attack"),
        &EquipmentPool {
            candidates: equipment_catalogue_pool(&defs).unwrap(),
        },
        &scope,
        &defs,
        &snap.stats,
    )
    .unwrap();
    assert_eq!(all.maximum, all_direct.maximum);
    assert_eq!(all.pool.label, "All Equipment");
}

// -- Accessory Generator ----------------------------------------------------------------------------

#[test]
fn an_accessory_search_from_a_collection_is_the_search_over_its_explicit_pool() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Accessory,
        "Acc",
        &[
            all_stages(A_IZANAMI),
            exact(A_SENJU, "UNSPECIFIED"),
            all_stages(A_GUREN),
        ],
    );
    for relevance in ["ANY_VALID", "EVERY_SET_CONTRIBUTES"] {
        let query: acc::AccessoryGeneratorQuery = serde_json::from_value(json!({
            "match_mode": "ALL",
            "relevance": relevance,
            "criteria": [{"stat_id": "stat:attack", "comparator": "GTE", "value": 0}]
        }))
        .unwrap();
        let request: acc::SearchRequest = serde_json::from_value(json!({
            "query": query, "source": source(c), "limit": 50
        }))
        .unwrap();
        let slot = acc_slot();
        let pool = acc::resolve_source(&snap, &repo, &source(c)).unwrap();
        let first = acc::start_search(&slot, &snap, pool, &request).unwrap();
        let explicit = explicit_accessories(
            &snap,
            &[
                (A_IZANAMI, None),
                (A_SENJU, Some("UNSPECIFIED")),
                (A_GUREN, None),
            ],
        );
        let defs = accessory_defs(&snap);
        let direct = AccessorySolver::new(&query, &explicit, &defs, &snap.stats)
            .unwrap()
            .combinations_page(None, 50)
            .unwrap();
        let ids = |view: Vec<String>| view;
        assert_eq!(
            ids(first.combinations.iter().map(|c| c.id.clone()).collect()),
            ids(direct
                .combinations
                .iter()
                .map(|c| serde_json::to_string(&c.sets).unwrap())
                .collect())
        );
        assert_eq!(
            first
                .combinations
                .iter()
                .map(|c| c.variant_count)
                .collect::<Vec<_>>(),
            direct
                .combinations
                .iter()
                .map(|c| c.variant_count)
                .collect::<Vec<_>>()
        );
        assert_eq!(first.total_combinations, direct.total_combinations);
        // Variants stay inside the pool.
        for (combination, dto) in direct.combinations.iter().zip(&first.combinations) {
            for (profile, profile_dto) in combination.profiles.iter().zip(&dto.profiles) {
                let request = acc::VariantsRequest {
                    sort: vec![],
                    query: query.clone(),
                    profile: profile_dto.key.clone(),
                    pool: first.pool.frozen.clone(),
                    page: Some(1),
                    limit: Some(6),
                };
                let window = acc::variants_for_snapshot(&snap, &request).unwrap();
                let expected = AccessorySolver::new(&query, &explicit, &defs, &snap.stats)
                    .unwrap()
                    .variants_window(&profile.key, 0, 6)
                    .unwrap();
                assert_eq!(
                    window
                        .variants
                        .iter()
                        .map(|v| v.loadout.clone())
                        .collect::<Vec<_>>(),
                    expected
                        .solutions
                        .iter()
                        .map(|g| g.loadout.clone())
                        .collect::<Vec<_>>()
                );
                for variant in &window.variants {
                    for (_, s) in variant.loadout.slots() {
                        assert!(explicit.contains(s.unwrap()));
                    }
                }
            }
        }
        // The relevance mode reads the sets of each generated configuration, never the members
        // of the Collection: a Collection of three sets still yields single-set configurations.
        if relevance == "EVERY_SET_CONTRIBUTES" {
            assert!(first.combinations.iter().any(|c| c.single_set));
        }
    }
}

#[test]
fn accessory_pages_rebuild_from_the_original_pool_and_maximum_stays_inside_it() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Accessory,
        "A",
        &[all_stages(A_IZANAMI), all_stages(A_GUREN)],
    );
    let slot = acc_slot();
    let pool = acc::resolve_source(&snap, &repo, &source(c)).unwrap();
    let first = acc::start_search(&slot, &snap, pool, &acc_request(source(c), 5)).unwrap();
    collections::delete(&mut repo, c).unwrap();
    let late: acc::SearchPageRequest = serde_json::from_value(json!({
        "query": acc_query(), "pool": first.pool.frozen, "session": "gone", "page": 1, "limit": 5
    }))
    .unwrap();
    let rebuilt = acc::search_page(&slot, &snap, &late).unwrap();
    assert_eq!(
        rebuilt
            .combinations
            .iter()
            .map(|c| c.id.clone())
            .collect::<Vec<_>>(),
        first
            .combinations
            .iter()
            .map(|c| c.id.clone())
            .collect::<Vec<_>>()
    );
    // Maximum over the frozen pool equals the engine over the explicit pool.
    let scope = engine::accessory_maximum::AccessoryMaximumScope {
        source: engine::accessory_generator::ContributionSource::TotalAccessory,
        ..Default::default()
    };
    let r = accessory_maximum(
        &snap,
        &repo,
        &AccessoryMaximumRequest {
            objective: objective("stat:agility"),
            pool: MaximumPoolRequest::Frozen {
                pool: first.pool.frozen.clone(),
            },
            scope: scope.clone(),
        },
    )
    .unwrap();
    let explicit = AccessoryPool {
        candidates: explicit_accessories(&snap, &[(A_IZANAMI, None), (A_GUREN, None)]),
    };
    let direct = engine::accessory_maximum::maximize_accessories(
        &objective("stat:agility"),
        &explicit,
        &scope,
        &accessory_defs(&snap),
        &snap.stats,
    )
    .unwrap();
    assert_eq!(r.status, MaximumStatus::Exact);
    assert_eq!(r.maximum, direct.maximum);
    for (_, s) in r.witness.as_ref().unwrap().loadout.slots() {
        assert!(explicit.candidates.contains(s.unwrap()));
    }
}

// -- Ninja Generator --------------------------------------------------------------------------------

fn role_of(snapshot: &CatalogueSnapshot, id_text: &str) -> NinjaRole {
    snapshot
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(d) if d.id.0 == id_text => Some(d.role),
            _ => None,
        })
        .unwrap()
}
const NATSU: &str = "ninja:natsu_dragneel";
const NEZUKO: &str = "ninja:kamado_nezuko";
const SHODAI: &str = "ninja:shodai_hokage";
const JIGEN: &str = "ninja:otsutsuki_jigen";

fn sourced(
    ninjas: ng::NinjaSelection,
    equipment: CandidateSource,
    accessories: CandidateSource,
) -> ng::SourcedQuery {
    ng::SourcedQuery {
        opponent: None,
        ninjas,
        equipment_candidates: equipment,
        accessory_candidates: accessories,
        compositions: vec![vec![6]],
        accessory_scope: ng::AccessorySearchScope::ActivePairs,
        accessory_source: engine::accessory_generator::ContributionSource::TotalAccessory,
        accessory_relevance: engine::accessory_generator::Relevance::AnyValid,
        match_mode: engine::semantic_filter::MatchMode::All,
        criteria: vec![],
    }
}
fn selection(
    source: CandidateSource,
    roles: Vec<NinjaRole>,
    manual: Option<Vec<&str>>,
) -> ng::NinjaSelection {
    ng::NinjaSelection {
        source,
        roles,
        manual: manual.map(|m| m.into_iter().map(id).collect()),
        awakenings: vec![Stage::default()],
        natures: vec![Nature::None],
    }
}

#[test]
fn ninja_candidates_are_the_intersection_of_source_role_and_manual_selection() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let c = make(
        &mut repo,
        &snap,
        CollectionDomain::Ninja,
        "Four",
        &[ninja(NATSU), ninja(NEZUKO), ninja(SHODAI), ninja(JIGEN)],
    );
    let two = make(
        &mut repo,
        &snap,
        CollectionDomain::Ninja,
        "Two",
        &[ninja(NATSU), ninja(SHODAI)],
    );
    let ids = |query: ng::SourcedQuery| -> Result<BTreeSet<String>, String> {
        ng::resolve_query(&snap, &repo, &query)
            .map(|r| {
                r.query
                    .ninjas
                    .ninja_ids
                    .iter()
                    .map(|i| i.0.clone())
                    .collect()
            })
            .map_err(|e| error_code(e.as_ref()))
    };
    let query = |n: ng::NinjaSelection| sourced(n, CandidateSource::All, CandidateSource::All);
    let all_ids: BTreeSet<String> = [NATSU, NEZUKO, SHODAI, JIGEN]
        .iter()
        .map(|s| s.to_string())
        .collect();
    // Source alone.
    assert_eq!(
        ids(query(selection(CandidateSource::All, vec![], None))).unwrap(),
        all_ids
    );
    assert_eq!(
        ids(query(selection(source(two), vec![], None))).unwrap(),
        [NATSU, SHODAI].iter().map(|s| s.to_string()).collect()
    );
    // Source + Role: the Ninjas of the Collection whose role matches (computed independently).
    let role = role_of(&snap, NATSU);
    let by_role: BTreeSet<String> = [NATSU, NEZUKO, SHODAI, JIGEN]
        .iter()
        .filter(|n| role_of(&snap, n) == role)
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        ids(query(selection(source(c), vec![role], None))).unwrap(),
        by_role
    );
    // Source + Manual: only identities of the source; the one outside it is reported, never added.
    let outside = ng::resolve_query(
        &snap,
        &repo,
        &query(selection(source(two), vec![], Some(vec![NATSU, NEZUKO]))),
    )
    .unwrap();
    assert_eq!(outside.query.ninjas.ninja_ids, vec![id(NATSU)]);
    assert_eq!(outside.sources.manual_outside, vec![id(NEZUKO)]);
    // Source + Role + Manual: all three at once.
    let all_three = ids(query(selection(
        source(c),
        vec![role],
        Some(vec![NATSU, SHODAI, NEZUKO]),
    )))
    .unwrap();
    let expected: BTreeSet<String> = [NATSU, SHODAI, NEZUKO]
        .iter()
        .filter(|n| role_of(&snap, n) == role)
        .map(|s| s.to_string())
        .collect();
    assert_eq!(all_three, expected);
    // Manual is OFF when absent (restricts nothing) and ON with nobody selected (blocks).
    assert_eq!(
        ids(query(selection(source(two), vec![], None)))
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        ids(query(selection(source(two), vec![], Some(vec![])))).unwrap_err(),
        "POOL_EMPTY"
    );
    // An empty intersection blocks too, with no fallback to a wider set.
    let other_role = *NinjaRole::ALL.iter().find(|r| **r != role).unwrap();
    let none = ids(query(selection(
        source(two),
        vec![other_role],
        Some(vec![NATSU]),
    )));
    assert!(
        none.is_err()
            || none
                .unwrap()
                .iter()
                .all(|n| role_of(&snap, n) == other_role)
    );
}

#[test]
fn a_ninja_search_from_three_independent_sources_is_the_search_over_the_explicit_query() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let ninjas = make(
        &mut repo,
        &snap,
        CollectionDomain::Ninja,
        "N",
        &[ninja(NATSU)],
    );
    let equipment = make(
        &mut repo,
        &snap,
        CollectionDomain::Equipment,
        "E",
        &[
            exact(IZANAMI, "BASE"),
            exact(IRON_WILL, "BASE"),
            exact(YIN_YANG, "R2"),
        ],
    );
    let accessories = make(
        &mut repo,
        &snap,
        CollectionDomain::Accessory,
        "A",
        &[
            all_stages(A_GUREN),
            exact(A_SENJU, "UNSPECIFIED"),
            all_stages(A_IZANAMI),
        ],
    );
    let query = sourced(
        selection(source(ninjas), vec![], None),
        source(equipment),
        source(accessories),
    );
    let resolved = ng::resolve_query(&snap, &repo, &query).unwrap();
    // Each side's explicit pool is what the independent filter says.
    let equipment_pool = explicit_equipment(
        &snap,
        &[
            (IZANAMI, Some("BASE")),
            (IRON_WILL, Some("BASE")),
            (YIN_YANG, Some("R2")),
        ],
    );
    let accessory_pool = explicit_accessories(
        &snap,
        &[
            (A_GUREN, None),
            (A_SENJU, Some("UNSPECIFIED")),
            (A_IZANAMI, None),
        ],
    );
    assert_eq!(
        sort_key(resolved.query.equipment.candidates.clone()),
        sort_key(equipment_pool.clone())
    );
    assert_eq!(
        sort_key(resolved.query.accessories.candidates.clone()),
        sort_key(accessory_pool.clone())
    );
    assert_eq!(resolved.query.ninjas.ninja_ids, vec![id(NATSU)]);
    assert_eq!(resolved.sources.equipment.members_usable, 3);
    assert_eq!(
        resolved.sources.ninja_source.collection_name.as_deref(),
        Some("N")
    );

    let from_sources_slot = ng::NinjaSearches::new("ninja", Arc::new(ComputeGate::default()));
    let from_sources = ng::start_resolved(&from_sources_slot, snap.clone(), resolved).unwrap();
    let explicit_query = ng::NinjaGeneratorQuery {
        opponent: None,
        ninjas: ng::NinjaPool {
            ninja_ids: vec![id(NATSU)],
            awakenings: vec![Stage::default()],
            natures: vec![Nature::None],
        },
        equipment: EquipmentPool {
            candidates: equipment_pool,
        },
        accessories: AccessoryPool {
            candidates: accessory_pool,
        },
        compositions: vec![vec![6]],
        accessory_scope: ng::AccessorySearchScope::ActivePairs,
        accessory_source: engine::accessory_generator::ContributionSource::TotalAccessory,
        accessory_relevance: engine::accessory_generator::Relevance::AnyValid,
        match_mode: engine::semantic_filter::MatchMode::All,
        criteria: vec![],
    };
    let direct_slot = ng::NinjaSearches::new("ninja", Arc::new(ComputeGate::default()));
    let direct = ng::start(
        &direct_slot,
        snap.clone(),
        ng::StartRequest {
            query: explicit_query,
        },
    )
    .unwrap();
    let view = |s: &ng::SearchDto| {
        json!({
            "ninjas": s.ninjas, "preflight": s.preflight, "dimensions": s.dimensions,
            "work": s.work,
        })
    };
    assert_eq!(view(&from_sources), view(&direct));
    assert!(from_sources.sources.is_some() && direct.sources.is_none());

    // Deleting every Collection afterwards does not touch the search that started: its families
    // are still served from the session, and a replaced session is still SESSION_EXPIRED.
    collections::delete(&mut repo, ninjas).unwrap();
    collections::delete(&mut repo, equipment).unwrap();
    collections::delete(&mut repo, accessories).unwrap();
    let page = ng::families(
        &from_sources_slot,
        ng::PageRequest {
            session_id: from_sources.session_id.clone(),
            ninja_id: id(NATSU),
            offset: 0,
            limit: 5,
        },
    )
    .unwrap();
    assert!(!page.is_empty());
    let newer = ng::start(
        &from_sources_slot,
        snap.clone(),
        ng::StartRequest {
            query: ng::resolve_query(
                &snap,
                &repo,
                &sourced(
                    selection(CandidateSource::All, vec![], Some(vec![NATSU])),
                    CandidateSource::All,
                    CandidateSource::All,
                ),
            )
            .unwrap()
            .query,
        },
    )
    .unwrap();
    assert_ne!(newer.session_id, from_sources.session_id);
    let expired = ng::families(
        &from_sources_slot,
        ng::PageRequest {
            session_id: from_sources.session_id,
            ninja_id: id(NATSU),
            offset: 0,
            limit: 5,
        },
    )
    .unwrap_err();
    assert_eq!(
        expired
            .downcast_ref::<ng::NinjaGeneratorError>()
            .map(|e| e.code),
        Some("SESSION_EXPIRED"),
        "the Ninja Generator keeps its behaviour: no transparent rebuild"
    );
}

#[test]
fn a_ninja_side_with_no_usable_candidate_blocks_the_search() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let nobody = make(&mut repo, &snap, CollectionDomain::Equipment, "None", &[]);
    let query = sourced(
        selection(CandidateSource::All, vec![], None),
        source(nobody),
        CandidateSource::All,
    );
    assert_eq!(
        error_code(
            ng::resolve_query(&snap, &repo, &query)
                .unwrap_err()
                .as_ref()
        ),
        "POOL_EMPTY"
    );
}

/// The candidate pickers filter Ninjas by Role and Combat Type through the typed codes (the same
/// ones the Library lists), never through display text. Sets carry none.
#[test]
fn candidates_carry_the_typed_codes_the_pickers_filter_by() {
    let snapshot = snapshot();
    let ninjas = collections::catalogue_entities(&snapshot, CollectionDomain::Ninja).unwrap();
    assert!(!ninjas.is_empty());
    for n in &ninjas {
        let role = n.role_code.as_deref().expect("every Ninja has a Role");
        assert!(
            n.detail.to_uppercase().starts_with(&role.replace('_', " ")),
            "{} / {}",
            n.detail,
            role
        );
    }
    for domain in [CollectionDomain::Equipment, CollectionDomain::Accessory] {
        let sets = collections::catalogue_entities(&snapshot, domain).unwrap();
        assert!(
            sets.iter()
                .all(|s| s.role_code.is_none() && s.combat_type_code.is_none())
        );
    }
}
