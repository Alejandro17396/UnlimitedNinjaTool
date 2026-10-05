use application::{
    catalogue::*, desktop::reference_catalogue, equipment_build::evaluate_build,
    equipment_generator::*,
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
fn attack_at_least(value: f64, limit: usize) -> GenerateRequest {
    request(json!({
        "query": {"match_mode": "ALL", "criteria": [
            {"stat_id": "stat:attack", "comparator": "GTE", "value": value}
        ]},
        "limit": limit
    }))
}
fn with_compositions(value: f64, limit: usize, compositions: serde_json::Value) -> GenerateRequest {
    request(json!({
        "query": {"match_mode": "ALL", "criteria": [
            {"stat_id": "stat:attack", "comparator": "GTE", "value": value}
        ], "compositions": compositions},
        "limit": limit
    }))
}
fn code(error: Box<dyn std::error::Error + Send + Sync>) -> &'static str {
    error
        .downcast_ref::<GeneratorError>()
        .expect("a structured generator error")
        .code()
}
/// The example of the review: two criteria that many combinations satisfy in the same way.
fn attack_and_damage() -> GenerateRequest {
    request(json!({
        "query": {"match_mode": "ALL", "criteria": [
            {"stat_id": "stat:attack", "comparator": "GTE", "value": 40},
            {"stat_id": "stat:damage_rate", "comparator": "GTE", "value": 30}
        ]},
        "limit": 50
    }))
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
fn the_options_describe_the_whole_catalogue_pool_and_the_criteria_it_offers() {
    let options = generator_options(&repository()).unwrap();
    assert_eq!(options.pool_scope, "CATALOGUE");
    // Yin-Yang (2 stages), Izanami (3) and Iron Will (2), eight pieces each.
    assert_eq!(options.pool_size, (2 + 3 + 2) * 8);
    // Three weapons per set and stage in the weapon slot, one piece per set and stage elsewhere.
    assert_eq!(options.search_space, 21.0 * 7f64.powi(5));
    let attack = options
        .stats
        .iter()
        .find(|s| s.stat_id == "stat:attack")
        .unwrap();
    assert_eq!(attack.kinds.len(), 1);
    assert_eq!(attack.kinds[0].unit, "%");
    // Piece stats are offered too, not only set bonuses.
    let physical = options
        .stats
        .iter()
        .find(|s| s.stat_id == "stat:physical_attack")
        .unwrap();
    assert_eq!(physical.kinds[0].unit, "");
    assert_eq!(options.page_size, PAGE_SIZE);
    // Compositions come from the number of sets (three here), largest parts first.
    assert_eq!(
        options
            .compositions
            .iter()
            .map(|c| c.label.as_str())
            .collect::<Vec<_>>(),
        [
            "6",
            "5 + 1",
            "4 + 2",
            "4 + 1 + 1",
            "3 + 3",
            "3 + 2 + 1",
            "2 + 2 + 2"
        ]
    );
    assert_eq!(options.compositions[2].parts, vec![4, 2]);
}

#[test]
fn a_request_returns_combinations_with_their_profiles_and_the_criterion_totals() {
    let page = generate(&repository(), &attack_at_least(50.0, 5)).unwrap();
    // Attack % 50 needs the 2-piece bonuses of three different sets: one structural combination.
    assert_eq!(page.combinations.len(), 1);
    assert!(!page.has_more && page.next_cursor.is_none() && page.order_complete);
    assert!(page.stats.states_pruned > 0);
    let combination = &page.combinations[0];
    assert_eq!(combination.composition_label, "2 + 2 + 2");
    assert_eq!(combination.sets.len(), 3);
    assert!(combination.sets.iter().all(|s| s.pieces == 2));
    assert!(combination.complete);
    // Stages make profiles inside it, not other combinations.
    assert!(combination.profile_count > 1);
    assert_eq!(combination.profile_count, combination.profiles.len());
    for profile in &combination.profiles {
        let r = &profile.representative;
        assert_eq!(r.slots.len(), 6);
        assert_eq!(r.composition_label, "2 + 2 + 2");
        let attack = &r.criteria[0];
        assert!(attack.matched && attack.calculated.unwrap() >= 50.0);
        assert_eq!(attack.comparator_symbol, ">=");
        assert_eq!(attack.required_text, "50%");
        assert!(
            attack.contributions.len() >= 3,
            "one contribution per set at least"
        );
        assert_eq!(r.bonuses.len(), 3);
        assert!(r.bonuses.iter().all(|b| b.threshold == 2));
        // The profile says how many concrete variants it stands for, and they are all kept.
        assert!(profile.variants.count >= 1);
        assert_eq!(profile.key.signature(), vec![2, 2, 2]);
        // The representative is the very loadout the manual builder evaluates.
        let built = evaluate_build(&repository(), &r.loadout).unwrap();
        assert!(built.complete);
        assert_eq!(built.active_bonuses.len(), r.bonuses.len());
    }
    // The counts of the page are the levels, not one ambiguous number.
    assert_eq!(page.counts.combinations, 1);
    assert_eq!(page.counts.profiles, combination.profile_count);
    assert_eq!(
        page.counts.variants,
        combination
            .profiles
            .iter()
            .map(|p| p.variants.count)
            .sum::<u64>()
    );
    assert_eq!(page.counts.variants, combination.variant_count);
    assert!(page.counts.complete);
    assert!(page.counts.variants > page.counts.profiles as u64);
}

#[test]
fn many_equivalent_loadouts_are_few_combinations_fewer_profiles_and_none_is_lost() {
    let repo = repository();
    let page = generate(&repo, &attack_and_damage()).unwrap();
    assert!(!page.has_more);
    // Thousands of concrete loadouts, a few dozen profiles, a handful of combinations.
    assert!(page.counts.variants > 1_000, "{}", page.counts.variants);
    assert!(page.counts.profiles > page.counts.combinations);
    assert!((page.counts.profiles as u64) * 10 < page.counts.variants);
    assert!(page.counts.combinations < 20);
    let signatures: std::collections::BTreeSet<_> = page
        .combinations
        .iter()
        .map(|c| c.composition_label.clone())
        .collect();
    assert!(signatures.len() > 1);
    // A combination is never listed twice, and BASE/R1/R2 never split one.
    let ids: std::collections::BTreeSet<_> =
        page.combinations.iter().map(|c| c.id.clone()).collect();
    assert_eq!(ids.len(), page.combinations.len());
    for c in &page.combinations {
        let variants: u64 = c.profiles.iter().map(|p| p.variants.count).sum();
        assert_eq!(variants, c.variant_count);
        assert_eq!(c.profile_count, c.profiles.len());
        assert!(c.complete);
    }
    // Every variant of a profile can be listed, each with its own complete loadout.
    let combination = page
        .combinations
        .iter()
        .find(|c| c.profiles.iter().any(|p| p.variants.count > 1))
        .unwrap();
    let profile = combination
        .profiles
        .iter()
        .find(|p| p.variants.count > 1)
        .unwrap();
    let mut listed = vec![];
    let mut page_number = 1;
    loop {
        let answer = variants_of(&repo, &attack_and_damage(), profile, page_number, Some(50));
        assert_eq!(answer.total, profile.variants.count);
        if answer.variants.is_empty() {
            break;
        }
        listed.extend(answer.variants);
        page_number += 1;
    }
    if profile.variants.complete {
        assert_eq!(listed.len() as u64, profile.variants.count);
    } else {
        assert!(listed.len() as u64 >= profile.variants.count);
    }
    let keys: std::collections::BTreeSet<_> = listed.iter().map(|v| v.key.clone()).collect();
    assert_eq!(keys.len(), listed.len(), "no variant twice");
    assert!(
        listed
            .iter()
            .any(|v| v.loadout == profile.representative.loadout),
        "the representative is one of the variants"
    );
    for v in &listed {
        assert_eq!(
            v.composition_label,
            profile.representative.composition_label
        );
        assert_eq!(v.slots.len(), 6);
        // Variants of a profile agree on what the query reads.
        assert_eq!(
            v.criteria
                .iter()
                .map(|c| c.calculated_text.clone())
                .collect::<Vec<_>>(),
            profile
                .representative
                .criteria
                .iter()
                .map(|c| c.calculated_text.clone())
                .collect::<Vec<_>>()
        );
    }
    assert!(listed.len() > 1);
}

#[test]
fn profiles_of_a_combination_differ_in_their_effective_stage_not_in_their_sets() {
    let page = generate(&repository(), &attack_at_least(50.0, 5)).unwrap();
    let combination = &page.combinations[0];
    let first = &combination.profiles[0];
    for profile in &combination.profiles {
        // Same sets and pieces per set...
        assert_eq!(profile.key.sets, first.key.sets);
        let sets = |p: &StageProfileDto| {
            p.representative
                .composition
                .iter()
                .map(|c| (c.set_id.0.clone(), c.pieces))
                .collect::<Vec<_>>()
        };
        assert_eq!(sets(profile), sets(first));
    }
    // ...and every profile is told apart by something the engine computed.
    let identities: std::collections::BTreeSet<_> = combination
        .profiles
        .iter()
        .map(|p| serde_json::to_string(&(&p.key.bonuses, &p.key.totals)).unwrap())
        .collect();
    assert_eq!(identities.len(), combination.profiles.len());
    assert!(
        combination
            .profiles
            .iter()
            .any(|p| p.key.bonuses.iter().any(|b| b.stage != "BASE"))
    );
}

#[test]
fn a_composition_filter_is_part_of_the_query_and_of_every_page() {
    let repo = repository();
    let unfiltered = generate(&repo, &with_compositions(40.0, 50, json!([]))).unwrap();
    let labels: std::collections::BTreeSet<_> = unfiltered
        .combinations
        .iter()
        .map(|c| c.composition_label.clone())
        .collect();
    assert!(labels.contains("2 + 2 + 2") && labels.len() > 1);
    // Only 2 + 2 + 2, read page by page with a tiny page size.
    let mut seen = vec![];
    let mut request = with_compositions(40.0, 1, json!([[2, 2, 2]]));
    loop {
        let page = generate(&repo, &request).unwrap();
        for c in &page.combinations {
            assert_eq!(c.composition_label, "2 + 2 + 2");
            seen.push(c.id.clone());
        }
        match page.next_cursor {
            Some(next) => request.cursor = Some(next),
            None => break,
        }
    }
    let expected: Vec<_> = unfiltered
        .combinations
        .iter()
        .filter(|c| c.composition_label == "2 + 2 + 2")
        .map(|c| c.id.clone())
        .collect();
    assert!(!expected.is_empty());
    assert_eq!(seen, expected);
    // 4 + 2 stays apart from 2 + 2 + 2.
    let four_two = generate(&repo, &with_compositions(40.0, 50, json!([[4, 2]]))).unwrap();
    assert!(!four_two.combinations.is_empty());
    assert!(
        four_two
            .combinations
            .iter()
            .all(|c| c.composition_label == "4 + 2")
    );
    // Several at once.
    let several = generate(&repo, &with_compositions(40.0, 50, json!([[2, 2, 2], [6]]))).unwrap();
    assert!(
        several
            .combinations
            .iter()
            .all(|c| ["2 + 2 + 2", "6"].contains(&c.composition_label.as_str()))
    );
    assert!(several.combinations.len() > expected.len());
    // An impossible division is refused.
    assert_eq!(
        code(generate(&repo, &with_compositions(40.0, 5, json!([[3, 2]]))).unwrap_err()),
        "INVALID_CRITERIA"
    );
}

#[test]
fn continuing_from_the_cursor_neither_repeats_nor_skips_combinations() {
    let repo = repository();
    let whole = generate(&repo, &attack_and_damage()).unwrap();
    let mut first_request = attack_and_damage();
    first_request.limit = Some(3);
    let first = generate(&repo, &first_request).unwrap();
    assert!(first.has_more);
    let mut second_request = attack_and_damage();
    second_request.limit = Some(7);
    second_request.cursor = first.next_cursor.clone();
    let second = generate(&repo, &second_request).unwrap();
    let ids = |p: &GeneratorPageDto| {
        p.combinations
            .iter()
            .map(|c| c.id.clone())
            .collect::<Vec<_>>()
    };
    let mut stitched = ids(&first);
    stitched.extend(ids(&second));
    assert_eq!(stitched, ids(&whole));
}

#[test]
fn a_criterion_nobody_reaches_answers_no_combinations_and_no_more() {
    let page = generate(&repository(), &attack_at_least(60.0, 5)).unwrap();
    assert!(page.combinations.is_empty());
    assert_eq!(page.counts.combinations + page.counts.profiles, 0);
    assert_eq!(page.counts.variants, 0);
    assert!(!page.has_more && page.next_cursor.is_none() && page.order_complete);
}

#[test]
fn several_criteria_combine_with_all_and_any() {
    let repo = repository();
    let both = |mode: &str| {
        request(json!({
            "query": {"match_mode": mode, "criteria": [
                {"stat_id": "stat:attack", "comparator": "GTE", "value": 50},
                {"stat_id": "stat:control_resistance", "comparator": "GTE", "value": 45}
            ]},
            "limit": 10
        }))
    };
    let all = generate(&repo, &both("ALL")).unwrap();
    for c in &all.combinations {
        for p in &c.profiles {
            assert!(p.representative.criteria.iter().all(|c| c.matched));
        }
    }
    let any = generate(&repo, &both("ANY")).unwrap();
    // Attack % 50 alone has twelve profiles of one combination; ANY never has fewer than ALL.
    assert!(any.counts.profiles >= 12);
    assert!(any.counts.profiles >= all.counts.profiles);
    // Only the profiles that satisfy at least one criterion appear, never the whole combination.
    for c in &any.combinations {
        for p in &c.profiles {
            assert!(p.representative.criteria.iter().any(|c| c.matched));
        }
    }
}

#[test]
fn a_piece_stat_criterion_keeps_the_stage_and_slot_differences_that_reach_it() {
    let repo = repository();
    // Physical attack is a piece stat of the Kunai and Shuriken (Yin-Yang 86,500 at R2, Izanami
    // 77,000...). Asking for it next to a set bonus makes the concrete pieces matter.
    let ask = |physical: f64| {
        request(json!({
            "query": {"match_mode": "ALL", "criteria": [
                {"stat_id": "stat:attack", "comparator": "GTE", "value": 40},
                {"stat_id": "stat:physical_attack", "comparator": "GTE", "value": physical}
            ]},
            "limit": 50
        }))
    };
    let strict = generate(&repo, &ask(86_500.0)).unwrap();
    assert!(!strict.combinations.is_empty());
    for c in &strict.combinations {
        for p in &c.profiles {
            let physical = &p.representative.criteria[1];
            assert!(physical.calculated.unwrap() >= 86_500.0);
            // What the query reads is part of the profile: every variant reaches it.
            assert!(p.key.totals[1].unwrap() >= 86_500_000_000);
        }
    }
    // Asking for more physical attack never admits a profile the looser query did not have.
    let loose = generate(&repo, &ask(1.0)).unwrap();
    assert!(loose.counts.profiles >= strict.counts.profiles);
    assert!(loose.counts.variants > strict.counts.variants);
}

#[test]
fn invalid_requests_fail_with_structured_errors() {
    let repo = repository();
    let with = |criteria: serde_json::Value| {
        request(json!({"query": {"match_mode": "ALL", "criteria": criteria}}))
    };
    // No criteria, an unknown stat, and a stat with two contribution types (Strategy Attack is a
    // piece stat and a bonus percentage) named without one.
    for criteria in [
        json!([]),
        json!([{"stat_id": "stat:not_a_stat", "comparator": "GTE", "value": 1}]),
        json!([{"stat_id": "stat:strategy_attack", "comparator": "GTE", "value": 1}]),
    ] {
        assert_eq!(
            code(generate(&repo, &with(criteria)).unwrap_err()),
            "INVALID_CRITERIA"
        );
    }
    for limit in [0, MAX_PAGE_SIZE + 1] {
        assert_eq!(
            code(generate(&repo, &attack_at_least(50.0, limit)).unwrap_err()),
            "INVALID_LIMIT"
        );
    }
    // A cursor that is not a candidate of the pool (a stage the set never recorded).
    let mut stale = attack_at_least(50.0, 5);
    let mut cursor = generate(&repo, &attack_at_least(50.0, 1))
        .unwrap()
        .combinations
        .remove(0)
        .profiles
        .remove(0)
        .representative
        .loadout;
    cursor.belt.as_mut().unwrap().stage = Stage("R9".into());
    stale.cursor = Some(cursor);
    assert_eq!(code(generate(&repo, &stale).unwrap_err()), "INVALID_CURSOR");
    // A Stage Profile that does not belong to the query.
    let asked = attack_at_least(50.0, 5);
    let mut profile = generate(&repo, &asked)
        .unwrap()
        .combinations
        .remove(0)
        .profiles
        .remove(0)
        .key;
    profile.totals.push(None);
    let bad = variants(
        &repo,
        &VariantsRequest {
            sort: vec![],
            pool: Default::default(),
            query: asked.query,
            profile,
            page: None,
            limit: None,
        },
    );
    assert_eq!(code(bad.unwrap_err()), "INVALID_PROFILE");
    // Unknown fields and shapes are rejected before anything runs.
    assert!(
        serde_json::from_value::<GenerateRequest>(json!({"query": {"match_mode": "ALL",
            "criteria": []}, "top": 100}))
        .is_err()
    );
}

/// Combinations as `(set names with pieces)`, in the order the application lists them.
fn labels(combinations: &[CombinationDto]) -> Vec<String> {
    combinations
        .iter()
        .map(|c| {
            c.sets
                .iter()
                .map(|s| format!("{}x{}", s.set_name, s.pieces))
                .collect::<Vec<_>>()
                .join(" + ")
        })
        .collect()
}
/// The effective stage of each active bonus of a profile, in the order the key holds them.
fn stages_of(profile: &StageProfileDto) -> Vec<String> {
    profile
        .key
        .bonuses
        .iter()
        .map(|b| {
            format!(
                "{}@{}",
                b.set_id.0.trim_start_matches("equipment_set:"),
                b.stage
            )
        })
        .collect()
}

#[test]
fn combinations_profiles_and_variants_follow_the_query_order_on_the_real_catalogue() {
    let repo = repository();
    // Attack >= 40, then Damage Rate >= 30.
    let page = generate(&repo, &attack_and_damage()).unwrap();
    assert!(page.order_complete && !page.has_more);
    // The best (Attack, Damage Rate) each combination reaches: 50/30, 42/35, 40/50, then a tie at
    // 40/30 for all the others, which a canonical key (set ids, then pieces) orders: nothing
    // about reincarnation, piece counts or the number of profiles and variants takes part.
    assert_eq!(
        labels(&page.combinations),
        [
            "Iron Willx2 + Izanamix2 + Yin-Yangx2",
            "Izanamix6",
            "Yin-Yangx6",
            "Yin-Yangx3 + Izanamix2 + Iron Willx1",
            "Izanamix3 + Yin-Yangx2 + Iron Willx1",
            "Yin-Yangx4 + Izanamix2",
            "Izanamix3 + Yin-Yangx3",
            "Izanamix4 + Yin-Yangx2",
        ]
    );
    // Profile 1 of 2 + 2 + 2 is the one with every bonus at R2, and BASE / BASE / R2 is the last:
    // all six share Attack 50 and Damage Rate 30, so the most advanced effective stages list first.
    let first = &page.combinations[0];
    assert_eq!(first.profile_count, 6);
    assert_eq!(
        stages_of(&first.profiles[0]),
        ["iron_will@R2", "izanami@R2", "yin_yang@R2"]
    );
    assert_eq!(
        stages_of(&first.profiles[5]),
        ["iron_will@BASE", "izanami@BASE", "yin_yang@R2"]
    );
    assert!(
        first
            .profiles
            .iter()
            .all(|p| p.key.totals == first.profiles[0].key.totals)
    );
    // Progression is compared stage by stage from the highest, not summed: Izanami x6 at 41% lists
    // "one R2 + BASE" before "R1 + R1 + BASE".
    let izanami = &page.combinations[1];
    let at_41: Vec<_> = izanami
        .profiles
        .iter()
        .filter(|p| p.key.totals[0] == Some(41_000_000))
        .map(|p| {
            p.key
                .bonuses
                .iter()
                .map(|b| b.stage.as_str())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect();
    assert_eq!(
        at_41,
        [
            "R2/R2/BASE",
            "R2/R1/BASE",
            "R2/BASE/BASE",
            "R1/R1/BASE",
            "R1/BASE/BASE",
            "BASE/BASE/BASE"
        ]
    );
    // The order the criteria were defined in is the priority: Damage Rate first puts Yin-Yang x6
    // (50), Izanami x6 (35) and 2 + 2 + 2 (30, then Attack 50 before the rest at 40) in front.
    let swapped = request(json!({
        "query": {"match_mode": "ALL", "criteria": [
            {"stat_id": "stat:damage_rate", "comparator": "GTE", "value": 30},
            {"stat_id": "stat:attack", "comparator": "GTE", "value": 40}
        ]},
        "limit": 50
    }));
    let page = generate(&repo, &swapped).unwrap();
    assert_eq!(
        labels(&page.combinations)[..3],
        [
            "Yin-Yangx6",
            "Izanamix6",
            "Iron Willx2 + Izanamix2 + Yin-Yangx2"
        ]
    );
    // Whatever the page size the same listing comes back from the cursor.
    let whole = labels(&generate(&repo, &attack_and_damage()).unwrap().combinations);
    for limit in [3] {
        let mut request = attack_and_damage();
        request.limit = Some(limit);
        let mut stitched = vec![];
        loop {
            let page = generate(&repo, &request).unwrap();
            assert!(page.combinations.len() <= limit);
            stitched.extend(labels(&page.combinations));
            match page.next_cursor {
                Some(next) => request.cursor = Some(next),
                None => break,
            }
        }
        assert_eq!(stitched, whole, "page size {limit}");
    }
}

#[test]
fn generating_reads_the_catalogue_and_creates_nothing() {
    let repo = repository();
    let before = repo.snapshot().unwrap().unwrap();
    generate(&repo, &attack_at_least(50.0, 20)).unwrap();
    let after = repo.snapshot().unwrap().unwrap();
    assert_eq!(before.contents.len(), after.contents.len());
}

/// The biggest Stage Profile of the example query restricted to `2 + 2 + 2` (4,050 variants).
fn big_profile(repo: &InMemoryCatalogue) -> (GenerateRequest, StageProfileDto) {
    let asked = request(json!({
        "query": {"match_mode": "ALL", "criteria": [
            {"stat_id": "stat:attack", "comparator": "GTE", "value": 40},
            {"stat_id": "stat:damage_rate", "comparator": "GTE", "value": 30}
        ], "compositions": [[2, 2, 2]]},
        "limit": 5
    }));
    let mut page = generate(repo, &asked).unwrap();
    let profile = page
        .combinations
        .remove(0)
        .profiles
        .into_iter()
        .find(|p| p.variants.count == 4050)
        .expect("the 4,050-variant profile");
    (asked, profile)
}
fn rank(stage: &str) -> u32 {
    if stage == "BASE" {
        0
    } else {
        stage[1..].parse().unwrap()
    }
}
fn ranks_desc(v: &GeneratedLoadoutDto) -> Vec<u32> {
    let mut ranks: Vec<u32> = v.slots.iter().map(|s| rank(&s.stage.0)).collect();
    ranks.sort_by(|a, b| b.cmp(a));
    ranks
}

#[test]
fn concrete_variants_come_in_pages_of_six_with_their_totals() {
    let repo = repository();
    let (asked, profile) = big_profile(&repo);
    assert_eq!(generator_options(&repo).unwrap().variants_page_size, 6);
    let first = variants(
        &repo,
        &VariantsRequest {
            sort: vec![],
            pool: Default::default(),
            query: asked.query.clone(),
            profile: profile.key.clone(),
            page: None,
            limit: None,
        },
    )
    .unwrap();
    // Six of 4,050: Rust builds six DTOs, not the thousands the profile stands for.
    assert_eq!(first.variants.len(), 6);
    assert_eq!(
        (first.total, first.complete, first.page, first.page_size),
        (4050, true, 1, 6)
    );
    assert_eq!((first.page_count, first.from, first.to), (675, 1, 6));
    // A middle page, the last page and the page after it.
    let middle = variants_of(&repo, &asked, &profile, 300, None);
    assert_eq!(
        (middle.from, middle.to, middle.variants.len()),
        (1795, 1800, 6)
    );
    let last = variants_of(&repo, &asked, &profile, 675, None);
    assert_eq!((last.from, last.to, last.variants.len()), (4045, 4050, 6));
    let beyond = variants_of(&repo, &asked, &profile, 676, None);
    assert!(beyond.variants.is_empty());
    assert_eq!(
        (beyond.total, beyond.page_count, beyond.from, beyond.to),
        (4050, 675, 0, 0)
    );
    // A partial last page when the size does not divide the total (4,050 = 101 x 40 + 10).
    let odd = variants_of(&repo, &asked, &profile, 103, Some(40));
    assert_eq!((odd.page_count, odd.variants.len()), (102, 0));
    let odd = variants_of(&repo, &asked, &profile, 102, Some(40));
    assert_eq!((odd.from, odd.to, odd.variants.len()), (4041, 4050, 10));
    // Pages are disjoint and every page holds distinct variants.
    let mut seen = std::collections::BTreeSet::new();
    for page in [1, 2, 3, 300, 674, 675] {
        for v in variants_of(&repo, &asked, &profile, page, None).variants {
            assert!(seen.insert(v.key.clone()), "a variant is on two pages");
        }
    }
    assert_eq!(seen.len(), 36);
    // Page numbers start at 1 and sizes are bounded.
    for (page, limit, expected) in [
        (Some(0), None, "INVALID_PAGE"),
        (Some(1), Some(0), "INVALID_LIMIT"),
        (Some(1), Some(MAX_PAGE_SIZE + 1), "INVALID_LIMIT"),
    ] {
        let error = variants(
            &repo,
            &VariantsRequest {
                sort: vec![],
                pool: Default::default(),
                query: asked.query.clone(),
                profile: profile.key.clone(),
                page,
                limit,
            },
        )
        .unwrap_err();
        assert_eq!(code(error), expected);
    }
    // Cursors no longer exist for variants.
    assert!(
        serde_json::from_value::<VariantsRequest>(json!({
            "query": asked.query, "profile": profile.key, "cursor": null
        }))
        .is_err()
    );
}

#[test]
fn the_first_page_lists_the_most_advanced_stages_first_and_pages_continue_the_order() {
    let repo = repository();
    let (asked, profile) = big_profile(&repo);
    // Inside this profile (Iron Will 2p BASE, Izanami 2p BASE, Yin-Yang 2p R2) every criterion ties
    // by construction, so the order is stage advancement: Yin-Yang needs both pieces at R2 and each
    // of the other sets may have one R2 piece next to a BASE one, which gives [2, 2, 2, 2, 0, 0]
    // first.
    let first = variants_of(&repo, &asked, &profile, 1, None);
    assert_eq!(ranks_desc(&first.variants[0]), [2, 2, 2, 2, 0, 0]);
    let mut previous: Option<Vec<u32>> = None;
    let mut keys = vec![];
    for page in 1..=10 {
        for v in variants_of(&repo, &asked, &profile, page, None).variants {
            let ranks = ranks_desc(&v);
            if let Some(p) = &previous {
                // Never a less advanced variant before a more advanced one.
                assert!(*p >= ranks, "{p:?} then {ranks:?}");
            }
            previous = Some(ranks);
            keys.push(v.key);
        }
    }
    assert_eq!(keys.len(), 60);
    // The same query lists the same sequence every time.
    let again: Vec<_> = (1..=10)
        .flat_map(|page| variants_of(&repo, &asked, &profile, page, None).variants)
        .map(|v| v.key)
        .collect();
    assert_eq!(keys, again);
    // Another page size reads the same sequence.
    let by_twelve: Vec<_> = (1..=5)
        .flat_map(|page| variants_of(&repo, &asked, &profile, page, Some(12)).variants)
        .map(|v| v.key)
        .collect();
    assert_eq!(by_twelve, keys);
    // Wording: a listing order, never a verdict.
    let text = serde_json::to_string(&first).unwrap().to_lowercase();
    assert!(!text.contains("best") && !text.contains("recommended") && !text.contains("score"));
}

#[test]
fn a_variant_carries_the_equipment_builders_contextual_preview_of_its_exact_loadout() {
    let repo = repository();
    let (asked, profile) = big_profile(&repo);
    let page = variants_of(&repo, &asked, &profile, 2, None);
    for v in &page.variants {
        assert_eq!(v.previews.len(), 6);
        // The preview is the Equipment Builder's for exactly this loadout: same function, same
        // engine result, so the two can never diverge.
        let builder = evaluate_build(&repo, &v.loadout).unwrap();
        assert_eq!(
            serde_json::to_value(&v.previews).unwrap(),
            serde_json::to_value(&builder.previews).unwrap()
        );
        for (slot, preview) in v.slots.iter().zip(&v.previews) {
            // The six exact selections: piece ids and stages of THIS variant.
            assert_eq!(preview.piece_id, slot.piece_id.0);
            assert_eq!(preview.set_id, slot.set_id.0);
            assert_eq!(preview.stage, slot.stage.0);
            assert_eq!(preview.slot, serde_json::to_value(slot.slot).unwrap());
            // Direct stats of the piece at its exact stage.
            assert_eq!(preview.contribution.len(), slot.stats.len());
            for (shown, recorded) in preview.contribution.iter().zip(&slot.stats) {
                assert_eq!(
                    (&shown.label, &shown.value),
                    (&recorded.label, &recorded.value)
                );
            }
            // This is a 2 + 2 + 2: the 2-piece bonus of the set is active, 4 and 6 are not reached.
            let progress = preview.set_progress.as_ref().unwrap();
            assert_eq!((progress.current, progress.required), (2, 6));
            let states: Vec<_> = preview
                .bonuses
                .iter()
                .map(|b| (b.threshold.unwrap(), b.state))
                .collect();
            assert_eq!(
                states,
                [(2, "ACTIVE"), (4, "INCOMPLETE"), (6, "INCOMPLETE")]
            );
            // The effective stage of the active bonus is the one the Stage Profile names.
            let active = &preview.bonuses[0];
            let named = profile
                .key
                .bonuses
                .iter()
                .find(|b| b.set_id.0 == preview.set_id && b.threshold == 2)
                .unwrap();
            assert_eq!(
                active.effective_stage.as_deref(),
                Some(named.stage.as_str())
            );
            assert!(active.active.is_some() && active.potential.is_none());
            // What is not reached yet says what it would give.
            assert!(preview.bonuses[1].active.is_none());
            assert!(
                preview.bonuses[1]
                    .reason
                    .as_deref()
                    .unwrap()
                    .starts_with("Needs")
            );
        }
    }
    // A Stage Profile's representative is not a preview carrier.
    assert!(profile.representative.previews.is_empty());
}

#[test]
fn a_four_plus_two_variant_previews_the_four_piece_bonus_as_active() {
    let repo = repository();
    let asked = request(json!({
        "query": {"match_mode": "ALL", "criteria": [
            {"stat_id": "stat:attack", "comparator": "GTE", "value": 40},
            {"stat_id": "stat:damage_rate", "comparator": "GTE", "value": 30}
        ], "compositions": [[4, 2]]},
        "limit": 5
    }));
    let page = generate(&repo, &asked).unwrap();
    let profile = &page.combinations[0].profiles[0];
    let window = variants_of(&repo, &asked, profile, 1, Some(2));
    for v in &window.variants {
        for (slot, preview) in v.slots.iter().zip(&v.previews) {
            let current = v.slots.iter().filter(|s| s.set_id == slot.set_id).count();
            let progress = preview.set_progress.as_ref().unwrap();
            assert_eq!(progress.current, current);
            let states: Vec<_> = preview
                .bonuses
                .iter()
                .map(|b| (b.threshold.unwrap(), b.state))
                .collect();
            // The set of four has its 2- and 4-piece bonuses, the pair only the 2-piece one.
            if current == 4 {
                assert_eq!(states[0].1, "ACTIVE");
                assert_eq!(states[1].1, "ACTIVE");
                assert_eq!(states[2].1, "INCOMPLETE");
            } else {
                assert_eq!(states[0].1, "ACTIVE");
                assert_eq!(states[1].1, "INCOMPLETE");
            }
        }
    }
}
