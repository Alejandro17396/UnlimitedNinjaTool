use application::{
    catalogue::*, desktop::reference_catalogue, ninja_generator::*, search_session::ComputeGate,
};
use domain::*;
use std::sync::Arc;

#[test]
fn uncertified_context_exposes_its_reason_without_any_certified_families() {
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    let mut snapshot = repo.snapshot().unwrap().unwrap();
    let ninja = snapshot
        .contents
        .iter_mut()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) => Some(n),
            _ => None,
        })
        .unwrap();
    ninja.combat_type = None;
    let ninja_id = ninja.id.clone();
    let options = options(&snapshot).unwrap();
    let query = NinjaGeneratorQuery {
        opponent: None,
        ninjas: NinjaPool {
            ninja_ids: vec![ninja_id],
            awakenings: vec![Stage::default()],
            natures: vec![Nature::Water],
        },
        equipment: options.equipment,
        accessories: options.accessories,
        compositions: vec![vec![6]],
        accessory_scope: AccessorySearchScope::ActivePairs,
        accessory_source: engine::accessory_generator::ContributionSource::TotalAccessory,
        accessory_relevance: engine::accessory_generator::Relevance::AnyValid,
        match_mode: engine::semantic_filter::MatchMode::All,
        criteria: vec![],
    };
    let slot = NinjaSearches::new("ninja", Arc::new(ComputeGate::default()));
    let snapshot = Arc::new(snapshot);
    let mut result =
        start_progressive_explicit(&slot, snapshot.clone(), query.clone(), vec![]).unwrap();
    while matches!(result.progress.status, ExecutionStatus::Running) {
        result = advance(
            &slot,
            BatchRequest {
                session_id: result.session_id,
                resume: false,
                operations: 100_000,
            },
        )
        .unwrap();
    }
    assert!(matches!(
        result.progress.status,
        ExecutionStatus::Incomplete
    ));
    assert!(result.reason.unwrap().contains("combat type"));
    assert_eq!(result.progress.unresolved_contexts, 1);
    assert_eq!(result.ninjas[0].families.status, CountStatus::NotCertified);
    assert!(result.ninjas[0].families.value.is_none());
    let mut invalid = query;
    invalid.compositions.clear();
    assert!(start_progressive_explicit(&slot, snapshot, invalid, vec![]).is_err());
    assert_eq!(slot.current().unwrap().id, result.session_id);
}

#[test]
fn own_session_reuses_indices_and_inspection_is_read_only_with_exact_build() {
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    let snapshot = Arc::new(repo.snapshot().unwrap().unwrap());
    let before = serde_json::to_value(snapshot.as_ref()).unwrap();
    let options = options(&snapshot).unwrap();
    let ninja = options
        .ninjas
        .iter()
        .find(|n| {
            n.combat_type == Some(CombatType::Taijutsu)
                || n.combat_type == Some(CombatType::Ninjutsu)
        })
        .unwrap();
    let query = NinjaGeneratorQuery {
        opponent: None,
        ninjas: NinjaPool {
            ninja_ids: vec![ninja.id.clone()],
            awakenings: vec![Stage::default()],
            natures: vec![Nature::Fire, Nature::Water],
        },
        equipment: options.equipment,
        accessories: options.accessories,
        compositions: vec![vec![6]],
        accessory_scope: AccessorySearchScope::ActivePairs,
        accessory_source: engine::accessory_generator::ContributionSource::TotalAccessory,
        accessory_relevance: engine::accessory_generator::Relevance::AnyValid,
        match_mode: engine::semantic_filter::MatchMode::All,
        criteria: vec![],
    };
    let slot = NinjaSearches::new("ninja", Arc::new(ComputeGate::default()));
    let result = start(
        &slot,
        snapshot.clone(),
        StartRequest {
            query: query.clone(),
        },
    )
    .unwrap();
    let id = result.session_id;
    let family = families(
        &slot,
        PageRequest {
            session_id: id.clone(),
            ninja_id: ninja.id.clone(),
            offset: 0,
            limit: 5,
        },
    )
    .unwrap()[0]
        .clone();
    let page = profiles(
        &slot,
        ProfileRequest {
            session_id: id.clone(),
            family_id: family.id,
            offset: 0,
            limit: 2,
        },
    )
    .unwrap();
    let repeated = profiles(
        &slot,
        ProfileRequest {
            session_id: id.clone(),
            family_id: family.id,
            offset: 0,
            limit: 2,
        },
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(&page).unwrap(),
        serde_json::to_value(&repeated).unwrap()
    );
    assert_eq!(slot.builds(), 1);
    let cp = &page.items[0];
    let concrete = concrete(
        &slot,
        ConcreteRequest {
            session_id: id.clone(),
            family_id: family.id,
            profile_id: cp.id,
            offset: BigCount::zero(),
            limit: 2,
        },
    )
    .unwrap();
    let build = &concrete.items[0];
    assert_eq!(build.profile, family.context);
    assert_eq!(
        build
            .equipment
            .slots()
            .iter()
            .filter(|(_, s)| s.is_some())
            .count(),
        6
    );
    assert_eq!(
        build
            .accessories
            .slots()
            .iter()
            .filter(|(_, s)| s.is_some())
            .count(),
        8
    );
    let read = inspect(
        &slot,
        InspectRequest {
            session_id: id.clone(),
            family_id: family.id,
            profile_id: cp.id,
            offset: BigCount::zero(),
        },
    )
    .unwrap();
    assert_eq!(read.ninja.character_id, build.profile.character_id.0);
    assert_eq!(
        read.ninja.nature.code,
        serde_json::to_value(build.profile.nature)
            .unwrap()
            .as_str()
            .unwrap()
    );
    assert_eq!(read.ninja.awakening.stage, build.profile.awakening_stage.0);
    assert!(read.equipment.complete && read.accessories.complete);
    assert_eq!(concrete.presentation.len(), concrete.items.len());
    for (item, presentation) in concrete.items.iter().zip(&concrete.presentation) {
        assert_eq!(presentation.equipment.slots.len(), 6);
        assert_eq!(presentation.accessories.slots.len(), 8);
        assert!(
            presentation
                .equipment
                .slots
                .iter()
                .all(|p| p.pair_family.is_none())
        );
        assert!(
            presentation
                .accessories
                .slots
                .iter()
                .all(|p| p.pair_family.is_some())
        );
        for pair in &presentation.pairs {
            assert_eq!(
                presentation
                    .accessories
                    .slots
                    .iter()
                    .filter(|p| p.pair_family == pair.family)
                    .count(),
                2
            );
        }
        let canonical = application::ninja_build::evaluate_build(&repo, item).unwrap();
        assert_eq!(
            serde_json::to_value(&presentation.equipment.previews).unwrap(),
            serde_json::to_value(&canonical.equipment.previews).unwrap()
        );
        assert_eq!(
            serde_json::to_value(&presentation.accessories.previews).unwrap(),
            serde_json::to_value(&canonical.accessories.previews).unwrap()
        );
        assert_eq!(
            serde_json::to_value(&presentation.pairs).unwrap(),
            serde_json::to_value(&canonical.accessories.pairs).unwrap()
        );
        for (gear, canonical_slots) in [
            (&presentation.equipment, &canonical.equipment.slots),
            (&presentation.accessories, &canonical.accessories.slots),
        ] {
            for (piece, canonical_slot) in gear.slots.iter().zip(canonical_slots) {
                assert_eq!(
                    serde_json::to_value(&piece.slot).unwrap(),
                    serde_json::to_value(canonical_slot).unwrap()
                );
                let selection = piece.slot.selection.as_ref().unwrap();
                let asset = snapshot
                    .assets
                    .entity_assets
                    .iter()
                    .find(|asset| {
                        asset.entity_id.0 == selection.piece_id
                            && asset.role == AssetRole::ItemImage
                    })
                    .map(|asset| asset.asset_id.as_str().to_owned());
                assert_eq!(piece.asset_id, asset);
                if let Some(family) = &piece.pair_family {
                    let pair = presentation
                        .pairs
                        .iter()
                        .find(|p| p.family.as_ref() == Some(family))
                        .unwrap();
                    assert!(pair.slots.contains(&piece.slot.slot_label));
                }
            }
        }
    }
    let cached = application::ninja_generator::concrete(
        &slot,
        ConcreteRequest {
            session_id: id.clone(),
            family_id: family.id,
            profile_id: cp.id,
            offset: BigCount::zero(),
            limit: 2,
        },
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(&concrete).unwrap(),
        serde_json::to_value(cached).unwrap()
    );
    assert!(
        !read.conditional_effects.is_empty(),
        "Conditional provenance must remain recoverable"
    );
    assert_eq!(serde_json::to_value(snapshot.as_ref()).unwrap(), before);
    assert_eq!(
        serde_json::to_value(repo.snapshot().unwrap().unwrap()).unwrap(),
        before
    );
    assert_eq!(slot.builds(), 1);
    let mut small = query.clone();
    let equipment_set = &build.equipment.weapon.as_ref().unwrap().set_id;
    small
        .equipment
        .candidates
        .retain(|s| &s.set_id == equipment_set && s.stage == Stage::default());
    let accessory_sets: std::collections::BTreeSet<_> = small
        .accessories
        .candidates
        .iter()
        .map(|s| s.set_id.clone())
        .collect();
    let accessory_sets: Vec<_> = accessory_sets.into_iter().take(2).collect();
    small
        .accessories
        .candidates
        .retain(|s| accessory_sets.contains(&s.set_id) && s.stage == Stage::default());
    let small_search = start(&slot, snapshot.clone(), StartRequest { query: small }).unwrap();
    let small_family = families(
        &slot,
        PageRequest {
            session_id: small_search.session_id.clone(),
            ninja_id: ninja.id.clone(),
            offset: 0,
            limit: 1,
        },
    )
    .unwrap()[0]
        .id;
    let first_request = || ProfileRequest {
        session_id: small_search.session_id.clone(),
        family_id: small_family,
        offset: 0,
        limit: 2,
    };
    let first = profiles(&slot, first_request()).unwrap();
    assert_eq!(first.count.status, CountStatus::Pending);
    let complete = profiles(
        &slot,
        ProfileRequest {
            session_id: small_search.session_id.clone(),
            family_id: small_family,
            offset: 2,
            limit: 25,
        },
    )
    .unwrap();
    assert_eq!(complete.count.status, CountStatus::Exact);
    let refreshed = profiles(&slot, first_request()).unwrap();
    assert_eq!(refreshed.count.status, complete.count.status);
    assert_eq!(refreshed.count.value, complete.count.value);
    assert_eq!(
        serde_json::to_value(first.items).unwrap(),
        serde_json::to_value(refreshed.items).unwrap()
    );
    assert_eq!(slot.builds(), 2);
    // Replacing an Assaulter/Vanguard query with SUPPORT must rebuild contexts and indices.
    let support = application::ninja_generator::options(&snapshot)
        .unwrap()
        .ninjas
        .into_iter()
        .find(|n| n.combat_type == Some(CombatType::Genjutsu))
        .unwrap();
    let mut support_query = query.clone();
    support_query.ninjas.ninja_ids = vec![support.id.clone()];
    let next = start(
        &slot,
        snapshot.clone(),
        StartRequest {
            query: support_query,
        },
    )
    .unwrap();
    assert_ne!(id, next.session_id);
    assert_eq!(slot.builds(), 3);
    assert_eq!(next.ninjas.len(), 1);
    assert_eq!(next.ninjas[0].ninja_id, support.id);
    let support_families = families(
        &slot,
        PageRequest {
            session_id: next.session_id.clone(),
            ninja_id: support.id.clone(),
            offset: 0,
            limit: 1,
        },
    )
    .unwrap();
    assert_eq!(support_families[0].context.character_id, support.id);
    let stale_profile = profiles(
        &slot,
        ProfileRequest {
            session_id: id.clone(),
            family_id: family.id,
            offset: 0,
            limit: 1,
        },
    )
    .unwrap_err();
    assert_eq!(
        stale_profile
            .downcast_ref::<NinjaGeneratorError>()
            .unwrap()
            .code,
        "SESSION_EXPIRED"
    );
    let error = families(
        &slot,
        PageRequest {
            session_id: id,
            ninja_id: ninja.id.clone(),
            offset: 0,
            limit: 5,
        },
    )
    .unwrap_err();
    assert_eq!(
        error.downcast_ref::<NinjaGeneratorError>().unwrap().code,
        "SESSION_EXPIRED"
    );
    // AllComplete still presents the real four slot groups, without claiming four active pairs.
    let mut mixed = build.clone();
    let old_set = &mixed.accessories.necklace.as_ref().unwrap().set_id;
    let replacement = application::ninja_generator::options(&snapshot).unwrap().accessories.candidates.into_iter().find(|s|
        &s.set_id != old_set && s.stage == Stage::default() && snapshot.contents.iter().any(|c|
            matches!(c, Content::AccessorySetDefinition(d) if d.id == s.set_id && d.pieces.iter().any(|p| p.id == s.piece_id && p.slot == AccessorySlot::Necklace))
        )).unwrap();
    mixed.accessories.necklace = Some(replacement);
    let mut mixed_query = query;
    mixed_query.ninjas.ninja_ids = vec![mixed.profile.character_id.clone()];
    mixed_query.ninjas.awakenings = vec![mixed.profile.awakening_stage.clone()];
    mixed_query.ninjas.natures = vec![mixed.profile.nature];
    mixed_query.equipment.candidates = mixed
        .equipment
        .slots()
        .into_iter()
        .filter_map(|(_, s)| s.cloned())
        .collect();
    mixed_query.accessories.candidates = mixed
        .accessories
        .slots()
        .into_iter()
        .filter_map(|(_, s)| s.cloned())
        .collect();
    mixed_query.accessory_scope = AccessorySearchScope::AllComplete;
    let mixed_result = start(&slot, snapshot, StartRequest { query: mixed_query }).unwrap();
    let mixed_family = families(
        &slot,
        PageRequest {
            session_id: mixed_result.session_id.clone(),
            ninja_id: mixed.profile.character_id.clone(),
            offset: 0,
            limit: 1,
        },
    )
    .unwrap()[0]
        .id;
    let mixed_profiles = profiles(
        &slot,
        ProfileRequest {
            session_id: mixed_result.session_id.clone(),
            family_id: mixed_family,
            offset: 0,
            limit: 1,
        },
    )
    .unwrap();
    let mixed_page = application::ninja_generator::concrete(
        &slot,
        ConcreteRequest {
            session_id: mixed_result.session_id,
            family_id: mixed_family,
            profile_id: mixed_profiles.items[0].id,
            offset: BigCount::zero(),
            limit: 1,
        },
    )
    .unwrap();
    assert_eq!(mixed_page.items, vec![mixed]);
    let pair = mixed_page.presentation[0]
        .pairs
        .iter()
        .find(|p| p.family.as_deref() == Some("FORCE"))
        .unwrap();
    assert!(!pair.active);
    assert_eq!(pair.state, "DIFFERENT_SETS");
    assert_eq!(mixed_page.presentation[0].accessories.slots.len(), 8);
}

#[test]
fn progressive_session_cancel_resume_and_replacement_preserve_exact_counts_and_indices() {
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    let snapshot = Arc::new(repo.snapshot().unwrap().unwrap());
    let before = serde_json::to_value(snapshot.as_ref()).unwrap();
    let options = options(&snapshot).unwrap();
    let ninja = options
        .ninjas
        .iter()
        .find(|n| n.combat_type == Some(CombatType::Taijutsu))
        .unwrap();
    let query = NinjaGeneratorQuery {
        opponent: None,
        ninjas: NinjaPool {
            ninja_ids: vec![ninja.id.clone()],
            awakenings: vec![Stage::default()],
            natures: vec![Nature::Earth, Nature::Water],
        },
        equipment: options.equipment,
        accessories: options.accessories,
        compositions: vec![vec![6]],
        accessory_scope: AccessorySearchScope::ActivePairs,
        accessory_source: engine::accessory_generator::ContributionSource::TotalAccessory,
        accessory_relevance: engine::accessory_generator::Relevance::AnyValid,
        match_mode: engine::semantic_filter::MatchMode::All,
        criteria: vec![],
    };
    let gate = Arc::new(ComputeGate::default());
    let slot = NinjaSearches::new("ninja", gate.clone());
    let expected = start(
        &slot,
        snapshot.clone(),
        StartRequest {
            query: query.clone(),
        },
    )
    .unwrap();
    let mut result =
        start_progressive_explicit(&slot, snapshot.clone(), query.clone(), vec![]).unwrap();
    assert!(matches!(result.progress.status, ExecutionStatus::Running));
    assert_eq!(result.progress.pending_contexts, 2);
    let id = result.session_id.clone();
    result = advance(
        &slot,
        BatchRequest {
            session_id: id.clone(),
            resume: false,
            operations: 1,
        },
    )
    .unwrap();
    assert_eq!(result.progress.partial_contexts, 1);
    assert!(result.ninjas[0].families.value.is_none());
    let work = serde_json::to_value(&result.work).unwrap();
    result = cancel(
        &slot,
        CancelRequest {
            session_id: id.clone(),
        },
    )
    .unwrap();
    assert!(matches!(result.progress.status, ExecutionStatus::Cancelled));
    let parked = advance(
        &slot,
        BatchRequest {
            session_id: id.clone(),
            resume: false,
            operations: 100_000,
        },
    )
    .unwrap();
    assert_eq!(serde_json::to_value(&parked.work).unwrap(), work);
    // Pausing releases the shared compute gate, so other generators and lazy requests can run.
    drop(gate.acquire());
    let mut cached_family = None;
    loop {
        result = advance(
            &slot,
            BatchRequest {
                session_id: id.clone(),
                resume: true,
                operations: 10_000,
            },
        )
        .unwrap();
        if cached_family.is_none() && !result.ninjas[0].found_families.is_zero() {
            let family = families(
                &slot,
                PageRequest {
                    session_id: id.clone(),
                    ninja_id: ninja.id.clone(),
                    offset: 0,
                    limit: 1,
                },
            )
            .unwrap()[0]
                .clone();
            let page = profiles(
                &slot,
                ProfileRequest {
                    session_id: id.clone(),
                    family_id: family.id,
                    offset: 0,
                    limit: 1,
                },
            )
            .unwrap();
            assert!(!page.items.is_empty());
            cached_family = Some((family.id, serde_json::to_value(&page.items).unwrap()));
        }
        if !matches!(result.progress.status, ExecutionStatus::Running) {
            break;
        }
    }
    assert!(matches!(result.progress.status, ExecutionStatus::Complete));
    assert_eq!(result.progress.completed_contexts, 2);
    assert_eq!(
        serde_json::to_value(&result.ninjas).unwrap(),
        serde_json::to_value(&expected.ninjas).unwrap()
    );
    if let Some((family_id, items)) = cached_family {
        let page = profiles(
            &slot,
            ProfileRequest {
                session_id: id.clone(),
                family_id,
                offset: 0,
                limit: 1,
            },
        )
        .unwrap();
        assert_eq!(serde_json::to_value(&page.items).unwrap(), items);
    }
    let replaced =
        start_progressive_explicit(&slot, snapshot.clone(), query.clone(), vec![]).unwrap();
    assert!(
        advance(
            &slot,
            BatchRequest {
                session_id: id.clone(),
                resume: true,
                operations: 1
            }
        )
        .is_err()
    );
    assert!(cancel(&slot, CancelRequest { session_id: id }).is_err());
    slot.invalidate(snapshot.revision + 1);
    assert!(
        advance(
            &slot,
            BatchRequest {
                session_id: replaced.session_id,
                resume: true,
                operations: 1
            }
        )
        .is_err()
    );
    assert_eq!(serde_json::to_value(snapshot.as_ref()).unwrap(), before);
}
