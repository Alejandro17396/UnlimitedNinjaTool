use application::{
    accessory_build::evaluate_build, accessory_generator::*, catalogue::*,
    desktop::reference_catalogue, saved_loadouts, user_data::InMemoryUserData,
};
use domain::*;
use serde_json::json;

fn repository() -> InMemoryCatalogue {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    r
}
fn request(value: serde_json::Value) -> GenerateRequest {
    serde_json::from_value(value).unwrap()
}
fn ask(criteria: serde_json::Value, extra: serde_json::Value, limit: usize) -> GenerateRequest {
    let mut query = json!({"match_mode": "ALL", "criteria": criteria});
    for (k, v) in extra.as_object().into_iter().flatten() {
        query[k] = v.clone();
    }
    request(json!({"query": query, "limit": limit}))
}
fn cc_at_least(value: f64, limit: usize) -> GenerateRequest {
    ask(
        json!([{"stat_id": "stat:control_resistance", "comparator": "GTE", "value": value}]),
        json!({}),
        limit,
    )
}
fn code(error: Box<dyn std::error::Error + Send + Sync>) -> &'static str {
    error
        .downcast_ref::<GeneratorError>()
        .expect("a structured generator error")
        .code()
}
fn variants_of(
    repo: &InMemoryCatalogue,
    asked: &GenerateRequest,
    profile: &StageProfileDto,
    page: usize,
    limit: Option<usize>,
) -> VariantsPageDto {
    variants(
        repo,
        &VariantsRequest {
            sort: vec![],
            pool: Default::default(),
            query: asked.query.clone(),
            profile: profile.key.clone(),
            page: Some(page),
            limit,
        },
    )
    .unwrap()
}

#[test]
fn the_options_describe_the_whole_catalogue_pool_and_the_criteria_of_each_source() {
    let options = generator_options(&repository()).unwrap();
    assert_eq!(options.pool_scope, "CATALOGUE");
    // Izanami (2 stages), Senju, Radiance and Guren (1): eight pieces each.
    assert_eq!(options.pool_size, (2 + 1 + 1 + 1) * 8);
    assert_eq!(options.set_count, 4);
    assert_eq!(options.search_space, 5f64.powi(8));
    let has = |stats: &[application::semantic_filter::SemanticStatDto], id: &str| {
        stats.iter().any(|s| s.stat_id == id)
    };
    // Pair and full-set bonuses feed these; the pieces feed the four attributes.
    assert!(has(&options.bonus_stats, "stat:attack"));
    assert!(!has(&options.bonus_stats, "stat:force"));
    assert!(has(&options.total_stats, "stat:attack"));
    assert!(has(&options.total_stats, "stat:force"));
    assert_eq!(options.page_size, PAGE_SIZE);
    assert_eq!(options.variants_page_size, VARIANTS_PAGE_SIZE);
}

#[test]
fn a_request_returns_combinations_with_their_profiles_totals_and_family_sets() {
    let asked = cc_at_least(120.0, 50);
    let page = generate(&repository(), &asked).unwrap();
    // Force in {Guren, Izanami, Senju}, Chakra and Power Izanami, Agility in {Guren, Izanami, Senju}.
    assert_eq!(page.combinations.len(), 9);
    assert!(!page.has_more && page.next_cursor.is_none() && page.order_complete);
    assert!(page.stats.states_pruned > 0 || page.stats.states_processed > 0);
    assert_eq!(page.counts.combinations, 9);
    assert_eq!(page.total_combinations, 9);
    assert_eq!(page.counts.variants, 576);
    assert!(page.counts.complete);
    for combination in &page.combinations {
        let families: Vec<_> = combination.sets.iter().map(|s| s.family.as_str()).collect();
        assert_eq!(families, ["FORCE", "CHAKRA", "AGILITY", "POWER"]);
        assert_eq!(combination.sets[0].slots, ["Headband", "Necklace"]);
        assert!(combination.sets.iter().all(|s| !s.set_name.is_empty()));
        assert_eq!(combination.profile_count, combination.profiles.len());
        for profile in &combination.profiles {
            assert_eq!(profile.pairs.len(), 4);
            let criterion = &profile.representative.criteria[0];
            assert!(criterion.matched && criterion.calculated.unwrap() >= 120.0);
            assert_eq!(profile.representative.pairs.len(), 4);
            assert!(profile.representative.pairs.iter().all(|p| p.active));
            assert_eq!(profile.representative.slots.len(), 8);
            // A confirmed singleton is rendered directly from this DTO without a variants request.
            if profile.variants.complete && profile.variants.count == 1 {
                assert_eq!(profile.representative.previews.len(), 8);
                let only = variants_of(&repository(), &asked, profile, 1, None);
                assert_eq!(only.total, 1);
                assert_eq!(
                    serde_json::to_value(&profile.representative).unwrap(),
                    serde_json::to_value(&only.variants[0]).unwrap()
                );
            } else {
                assert!(profile.representative.previews.is_empty());
            }
        }
    }
    // A single-set combination can carry the full set; Izanami x4 does.
    let izanami = page
        .combinations
        .iter()
        .find(|c| c.single_set)
        .expect("Izanami x4");
    assert!(izanami.has_full_set);
    assert!(izanami.profiles[0].full_set.is_some());
    assert!(
        page.combinations
            .iter()
            .filter(|c| !c.single_set)
            .all(|c| !c.has_full_set)
    );
}

#[test]
fn the_contribution_source_and_relevance_cross_the_boundary() {
    let repo = repository();
    // Force is fed by the pieces only: nothing matches under the set bonuses,
    // and every combination with a Force pair of 130,000 does under the total.
    let force = json!([{"stat_id": "stat:force", "comparator": "GTE", "value": 130000}]);
    let bonuses = generate(&repo, &ask(force.clone(), json!({}), 5)).unwrap();
    assert!(bonuses.combinations.is_empty());
    let total = generate(&repo, &ask(force, json!({"source": "TOTAL_ACCESSORY"}), 50)).unwrap();
    assert!(!total.combinations.is_empty());
    let first = &total.combinations[0].profiles[0].representative;
    assert!(
        first.criteria[0]
            .contributions
            .iter()
            .all(|c| c.label.contains("Headband") || c.label.contains("Necklace"))
    );
    // Relevance: every set used must contribute to the requested criteria.
    let attack = json!([{"stat_id": "stat:attack", "comparator": "GTE", "value": 30}]);
    let any = generate(&repo, &ask(attack.clone(), json!({}), 50)).unwrap();
    let every = generate(
        &repo,
        &ask(attack, json!({"relevance": "EVERY_SET_CONTRIBUTES"}), 50),
    )
    .unwrap();
    assert!(!every.combinations.is_empty());
    assert!(every.combinations.len() < any.combinations.len());
}

#[test]
fn cursors_continue_where_the_page_ended() {
    let repo = repository();
    // The same listing however the pages are cut: nothing repeated and nothing skipped.
    let listing = |size: usize| {
        let mut seen = vec![];
        let mut cursor = None;
        loop {
            let mut asked = cc_at_least(30.0, size);
            asked.cursor = cursor.clone();
            let page = generate(&repo, &asked).unwrap();
            assert!(page.order_complete);
            assert!(page.total_combinations > 50);
            seen.extend(page.combinations.iter().map(|c| c.id.clone()));
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        seen
    };
    let (small, large) = (listing(10), listing(50));
    let total = generate(&repo, &cc_at_least(30.0, 10))
        .unwrap()
        .total_combinations;
    assert_eq!(total, small.len());
    assert!(small.len() > 50, "more than a page of 50");
    assert_eq!(small, large);
    let mut unique = small.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), small.len());
}

#[test]
fn variants_come_six_to_a_page_with_the_builders_previews_and_exact_totals() {
    let repo = repository();
    let asked = cc_at_least(120.0, 50);
    let page = generate(&repo, &asked).unwrap();
    let profile = page
        .combinations
        .iter()
        .flat_map(|c| &c.profiles)
        .max_by_key(|p| p.variants.count)
        .unwrap();
    assert_eq!(profile.variants.count, 81);
    let first = variants_of(&repo, &asked, profile, 1, None);
    assert_eq!(
        (first.page_size, first.total, first.page_count),
        (6, 81, 14)
    );
    assert_eq!((first.from, first.to), (1, 6));
    assert!(first.complete && first.variants.len() == 6);
    for variant in &first.variants {
        assert_eq!(variant.slots.len(), 8);
        assert_eq!(variant.previews.len(), 8);
        // The preview is the Accessory Builder's own for this exact loadout.
        let build = evaluate_build(&repo, &variant.loadout).unwrap();
        assert_eq!(
            serde_json::to_value(&variant.previews).unwrap(),
            serde_json::to_value(&build.previews).unwrap()
        );
        assert_eq!(
            serde_json::to_value(&variant.pairs).unwrap(),
            serde_json::to_value(&build.pairs).unwrap()
        );
    }
    let last = variants_of(&repo, &asked, profile, 14, None);
    assert_eq!((last.from, last.to, last.variants.len()), (79, 81, 3));
    let beyond = variants_of(&repo, &asked, profile, 15, None);
    assert!(beyond.variants.is_empty() && beyond.total == 81 && beyond.from == 0);
    // Pages never repeat a variant.
    let mut keys = vec![];
    for n in 1..=14 {
        keys.extend(
            variants_of(&repo, &asked, profile, n, None)
                .variants
                .into_iter()
                .map(|v| v.key),
        );
    }
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), 81);
}

#[test]
fn a_generated_variant_opens_in_the_builder_and_saves_as_an_accessory_loadout() {
    let repo = repository();
    let asked = cc_at_least(120.0, 3);
    let page = generate(&repo, &asked).unwrap();
    let profile = &page.combinations[0].profiles[0];
    let variant = &variants_of(&repo, &asked, profile, 1, Some(1)).variants[0];
    // Complete loadout: eight selections, valid in the Accessory Builder.
    assert!(variant.loadout.slots().iter().all(|(_, s)| s.is_some()));
    let build = evaluate_build(&repo, &variant.loadout).unwrap();
    assert!(build.complete && build.pairs.iter().all(|p| p.active));
    // Saved with the existing Saved Loadouts, as a copy.
    let before = serde_json::to_value(repo.snapshot().unwrap()).unwrap();
    let mut users = InMemoryUserData::default();
    let saved = saved_loadouts::create(
        &mut users,
        &repo,
        "Generated",
        &variant.loadout,
        "2026-10-01T10:00:00Z",
    )
    .unwrap();
    assert_eq!(
        (saved.kind, saved.equipped, saved.complete),
        ("accessory", 8, true)
    );
    assert_eq!(saved.status, "READY");
    // Applying it again gives back exactly the generated selections (a copy, no live link).
    let applied: ManualAccessoryLoadout =
        saved_loadouts::apply(&users, &repo, SavedLoadoutId(saved.id)).unwrap();
    assert_eq!(applied, variant.loadout);
    assert_eq!(
        serde_json::to_value(repo.snapshot().unwrap()).unwrap(),
        before
    );
}

#[test]
fn failures_the_user_can_act_on_have_codes() {
    let repo = repository();
    assert_eq!(
        code(generate(&repo, &ask(json!([]), json!({}), 5)).unwrap_err()),
        "INVALID_CRITERIA"
    );
    assert_eq!(
        code(generate(&repo, &cc_at_least(30.0, 0)).unwrap_err()),
        "INVALID_LIMIT"
    );
    assert_eq!(
        code(generate(&repo, &cc_at_least(30.0, 51)).unwrap_err()),
        "INVALID_LIMIT"
    );
    let bad = ask(
        json!([{"stat_id": "stat:nope", "comparator": "GTE", "value": 1}]),
        json!({}),
        5,
    );
    assert_eq!(code(generate(&repo, &bad).unwrap_err()), "INVALID_CRITERIA");
    // A stale cursor and a profile of another query.
    let page = generate(&repo, &cc_at_least(120.0, 3)).unwrap();
    let mut stale = cc_at_least(120.0, 3);
    let mut cursor = page.combinations[0].profiles[0]
        .representative
        .loadout
        .clone();
    cursor.ring.as_mut().unwrap().stage = Stage("R9".into());
    stale.cursor = Some(cursor);
    assert_eq!(code(generate(&repo, &stale).unwrap_err()), "INVALID_CURSOR");
    let profile = &page.combinations[0].profiles[0];
    let other = VariantsRequest {
        sort: vec![],
        pool: Default::default(),
        query: cc_at_least(120.0, 3).query,
        profile: {
            let mut key = profile.key.clone();
            key.totals.push(None);
            key
        },
        page: Some(1),
        limit: None,
    };
    assert_eq!(
        code(variants(&repo, &other).unwrap_err()),
        "INVALID_PROFILE"
    );
    let zero = VariantsRequest {
        sort: vec![],
        pool: Default::default(),
        query: cc_at_least(120.0, 3).query,
        profile: profile.key.clone(),
        page: Some(0),
        limit: None,
    };
    assert_eq!(code(variants(&repo, &zero).unwrap_err()), "INVALID_PAGE");
}

#[test]
fn reading_never_changes_the_catalogue() {
    let repo = repository();
    let before = serde_json::to_value(repo.snapshot().unwrap()).unwrap();
    let asked = cc_at_least(30.0, 5);
    let page = generate(&repo, &asked).unwrap();
    let profile = &page.combinations[0].profiles[0];
    let _ = variants_of(&repo, &asked, profile, 1, None);
    let _ = generator_options(&repo).unwrap();
    assert_eq!(
        serde_json::to_value(repo.snapshot().unwrap()).unwrap(),
        before
    );
}

#[test]
fn the_profile_identity_is_the_stage_of_each_pair_bonus_and_the_full_set() {
    let repo = repository();
    let asked = cc_at_least(120.0, 50);
    let page = generate(&repo, &asked).unwrap();
    let izanami = page.combinations.iter().find(|c| c.single_set).unwrap();
    // Four pairs and the full set at BASE or R1: sixteen profiles, none merged by label.
    assert_eq!(izanami.profiles.len(), 16);
    let mut keys: Vec<_> = izanami
        .profiles
        .iter()
        .map(|p| {
            (
                p.pairs.iter().map(|x| x.stage.clone()).collect::<Vec<_>>(),
                p.full_set.as_ref().map(|f| f.stage.clone()),
            )
        })
        .collect();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), 16);
    // The full set follows the pieces: all eight at R1 give an R1 full set; one BASE piece gives BASE.
    let all_r1 = izanami
        .profiles
        .iter()
        .find(|p| p.pairs.iter().all(|x| x.stage == "R1"))
        .unwrap();
    assert_eq!(all_r1.full_set.as_ref().unwrap().stage, "R1");
    let one_base = izanami
        .profiles
        .iter()
        .find(|p| p.pairs.iter().filter(|x| x.stage == "BASE").count() == 1)
        .unwrap();
    assert_eq!(one_base.full_set.as_ref().unwrap().stage, "BASE");
}
