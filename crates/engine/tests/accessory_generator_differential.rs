//! M9 differential harness: the production Accessory solver (pair-unit aggregation) against the
//! exhaustive reference (`accessory_generator_reference`: every complete loadout of the pool asked
//! to the canonical evaluator). Same query, same pool: the Structural Combination keys and their
//! order, the Stage Profile keys and order, the effective pair and full-set stages, the totals, the
//! variant counts, the representatives and trade-offs, the listing of Concrete Variants (arbitrary
//! windows), the cursors, the completeness and the errors must be equal.
//!
//! The default run is a representative subset; `M9_DIFF_EXTENDED=1` runs the whole corpus (meant
//! for release: `M9_DIFF_EXTENDED=1 cargo test --release -p engine --test
//! accessory_generator_differential -- --include-ignored`).
mod accessory_support;
use accessory_support::*;
use domain::*;
use engine::accessory_generator::*;
use engine::accessory_generator_reference::{ReferenceEvaluations, ReferenceSolver};
use engine::equipment_generator::GeneratorError;
use engine::semantic_filter::{Comparator::*, MatchMode};
use serde_json::{Value, json};

fn extended() -> bool {
    std::env::var("M9_DIFF_EXTENDED").is_ok()
}

/// Compares the whole listing and returns how many combinations, profiles and variants matched.
fn assert_agrees(
    label: &str,
    q: &AccessoryGeneratorQuery,
    pool: &[AccessorySelection],
    definitions: &[AccessorySetDefinition],
) -> (usize, usize, u64) {
    let stats = stats();
    let refs = refs_of(definitions);
    let evaluations = ReferenceEvaluations::new(pool, &refs, &stats).unwrap();
    assert_agrees_over(label, q, pool, definitions, &evaluations)
}
/// The same over the canonical evaluations of the pool, made once for many queries.
fn assert_agrees_over(
    label: &str,
    q: &AccessoryGeneratorQuery,
    pool: &[AccessorySelection],
    definitions: &[AccessorySetDefinition],
    evaluations: &ReferenceEvaluations,
) -> (usize, usize, u64) {
    let stats = stats();
    let refs = refs_of(definitions);
    let solver = AccessorySolver::new(q, pool, &refs, &stats).unwrap();
    let reference = ReferenceSolver::over(q, evaluations, &refs, &stats).unwrap();
    let expected = reference.combinations();
    let entries = reference.entries();
    let (mut profiles_seen, mut variants_seen) = (0, 0u64);
    for page in [1usize, 3, 7, 50] {
        let (listing, cursors, complete) = production_listing(&solver, page).unwrap();
        assert!(complete, "{label}: the order must be complete");
        assert_eq!(
            listing.len(),
            expected.len(),
            "{label}: combinations (page {page})"
        );
        for (i, (got, want)) in listing.iter().zip(&expected).enumerate() {
            let at = format!("{label} combination {i} (page {page})");
            assert_eq!(got.sets, want.sets, "{at}: structure");
            assert!(got.complete, "{at}: complete");
            assert_eq!(got.variant_count, want.variant_count, "{at}: variants");
            assert_eq!(
                got.profiles.len(),
                want.profiles.len(),
                "{at}: profile count"
            );
            for (j, (gp, wp)) in got.profiles.iter().zip(&want.profiles).enumerate() {
                let at = format!("{at} profile {j}");
                assert_eq!(gp.key, wp.key, "{at}: key");
                assert_eq!(gp.variants.count, wp.variants.len() as u64, "{at}: count");
                assert!(gp.variants.complete, "{at}: complete");
                assert_eq!(
                    gp.variants.has_tradeoffs, wp.has_tradeoffs,
                    "{at}: tradeoffs"
                );
                assert_eq!(
                    gp.variants.representative_is_dominant, wp.representative_is_dominant,
                    "{at}: dominant"
                );
                assert_eq!(
                    loadout_key(&gp.representative.loadout),
                    loadout_key(&entries[wp.representative].loadout),
                    "{at}: representative"
                );
                assert_eq!(gp.representative.outcomes.len(), q.criteria.len());
            }
        }
        // Cursors: the canonical first loadout of the next combination of the listing order.
        for (n, cursor) in cursors.iter().enumerate() {
            let next = (n + 1) * page;
            match (cursor, expected.get(next)) {
                (None, None) => {}
                (Some(got), Some(want)) => assert_eq!(
                    loadout_key(got),
                    loadout_key(&want.first_loadout),
                    "{label}: cursor after page {n} of {page}"
                ),
                (got, want) => panic!("{label}: cursor {got:?} against {:?}", want.is_some()),
            }
        }
    }
    // Windows of Concrete Variants, profile by profile (all of them in the extended run).
    let step = if extended() {
        1
    } else {
        1.max(expected.iter().map(|c| c.profiles.len()).sum::<usize>() / 40)
    };
    let mut counter = 0;
    for want in &expected {
        for wp in &want.profiles {
            profiles_seen += 1;
            variants_seen += wp.variants.len() as u64;
            counter += 1;
            if (counter - 1) % step != 0 {
                continue;
            }
            let total = wp.variants.len();
            let mut windows = vec![
                (0usize, 6usize),
                (total.saturating_sub(6), 6),
                (total, 6),
                (total + 5, 6),
                (0, 1),
                (0, 50),
            ];
            if total > 12 {
                windows.push((total / 2, 6));
                windows.push((total / 3, 11));
            }
            for (offset, limit) in windows {
                let got = solver.variants_window(&wp.key, offset, limit).unwrap();
                assert_eq!(got.total, total as u64, "{label}: window total");
                assert!(got.complete);
                let expect: Vec<_> = wp
                    .variants
                    .iter()
                    .skip(offset)
                    .take(limit)
                    .map(|i| loadout_key(&entries[*i].loadout))
                    .collect();
                let have: Vec<_> = got
                    .solutions
                    .iter()
                    .map(|s| loadout_key(&s.loadout))
                    .collect();
                assert_eq!(have, expect, "{label}: window {offset}+{limit} of {total}");
            }
        }
    }
    (expected.len(), profiles_seen, variants_seen)
}

fn n(
    stat: &str,
    c: engine::semantic_filter::Comparator,
    v: f64,
) -> engine::semantic_filter::Criterion {
    crit(stat, None, c, v)
}

#[test]
fn real_pack_bonus_only_queries_agree_with_the_reference() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    assert_eq!(pool.len(), 40);
    let queries = vec![
        (
            "control resistance >= 120",
            query(
                MatchMode::All,
                vec![n("stat:control_resistance", Gte, 120.0)],
            ),
        ),
        (
            "attack and cc",
            query(
                MatchMode::All,
                vec![
                    n("stat:attack", Gte, 30.0),
                    n("stat:control_resistance", Gte, 60.0),
                ],
            ),
        ),
        (
            "damage rate >= 35",
            query(MatchMode::All, vec![n("stat:damage_rate", Gte, 35.0)]),
        ),
        (
            "any of attack, hp",
            query(
                MatchMode::Any,
                vec![n("stat:attack", Gte, 50.0), n("stat:hp", Gte, 55.0)],
            ),
        ),
    ];
    for (label, q) in queries {
        let (combinations, profiles, _) = assert_agrees(label, &q, &pool, &defs);
        assert!(combinations > 0 && profiles >= combinations, "{label}");
    }
}

#[test]
fn control_resistance_120_has_nine_combinations_and_576_variants() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let q = query(
        MatchMode::All,
        vec![n("stat:control_resistance", Gte, 120.0)],
    );
    let (combinations, _, variants) = assert_agrees("cc120", &q, &pool, &defs);
    assert_eq!((combinations, variants), (9, 576));
}

#[test]
fn real_pack_total_contribution_queries_agree_with_the_reference() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let queries = vec![
        (
            "force >= 130000",
            total(query(MatchMode::All, vec![n("stat:force", Gte, 130_000.0)])),
        ),
        (
            "force and attack",
            total(query(
                MatchMode::All,
                vec![n("stat:force", Gte, 125_000.0), n("stat:attack", Gte, 30.0)],
            )),
        ),
    ];
    for (label, q) in queries {
        assert_agrees(label, &q, &pool, &defs);
    }
}

fn sets_of(pool: &[AccessorySelection], names: &[&str]) -> Vec<AccessorySelection> {
    pool.iter()
        .filter(|s| {
            names
                .iter()
                .any(|n| s.set_id.0 == format!("accessory_set:{n}"))
        })
        .cloned()
        .collect()
}
fn without_stage(pool: &[AccessorySelection], stage: &str) -> Vec<AccessorySelection> {
    pool.iter()
        .filter(|s| s.stage.0 != stage)
        .cloned()
        .collect()
}
const COMPARATORS: [engine::semantic_filter::Comparator; 5] = [Gte, Lte, Eq, Gt, Lt];

/// Alpha at BASE and R2 (R1 left out) with beta at both its stages: small enough for the
/// exhaustive reference, rich enough for missing bonus stages, a negative bonus and a duplicate
/// piece.
fn alpha_beta(pool: &[AccessorySelection]) -> Vec<AccessorySelection> {
    without_stage(&sets_of(pool, &["alpha", "beta"]), "R1")
        .into_iter()
        .chain(
            sets_of(pool, &["beta"])
                .into_iter()
                .filter(|s| s.stage.0 == "R1"),
        )
        .collect()
}

#[test]
fn synthetic_sets_with_every_comparator_both_modes_and_both_relevances_agree() {
    let defs = synthetic_defs();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let pools: Vec<(&str, Vec<AccessorySelection>)> = vec![
        ("alpha+beta", alpha_beta(&pool)),
        (
            "gamma+delta+epsilon",
            sets_of(&pool, &["gamma", "delta", "epsilon"]),
        ),
        (
            "alpha R1",
            sets_of(&pool, &["alpha"])
                .into_iter()
                .filter(|s| s.stage.0 == "R1")
                .collect(),
        ),
    ];
    let thresholds: &[(&str, &[f64])] = &[
        ("stat:attack", &[-5.0, 0.0, 20.0, 40.0]),
        ("stat:hp", &[0.0, 8.0, 15.0]),
    ];
    let mut checked = 0;
    for (name, sub) in &pools {
        let evaluations = ReferenceEvaluations::new(sub, &refs, &stats).unwrap();
        for (stat, values) in thresholds {
            for comparator in COMPARATORS {
                if !extended() && !matches!(comparator, Gte | Lt | Eq) {
                    continue;
                }
                for value in *values {
                    for relevance in [Relevance::AnyValid, Relevance::EverySetContributes] {
                        let mut q = query(MatchMode::All, vec![n(stat, comparator, *value)]);
                        q.relevance = relevance;
                        let label = format!("{name} {stat} {comparator:?} {value} {relevance:?}");
                        assert_agrees_over(&label, &q, sub, &defs, &evaluations);
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 40);
}

#[test]
fn two_criteria_all_and_any_with_every_source_agree() {
    let defs = synthetic_defs();
    let sub = alpha_beta(&pool_of(&defs));
    let stats = stats();
    let refs = refs_of(&defs);
    let evaluations = ReferenceEvaluations::new(&sub, &refs, &stats).unwrap();
    for mode in [MatchMode::All, MatchMode::Any] {
        for source in [
            ContributionSource::SetBonuses,
            ContributionSource::TotalAccessory,
        ] {
            for relevance in [Relevance::AnyValid, Relevance::EverySetContributes] {
                let mut q = query(
                    mode,
                    vec![n("stat:attack", Gte, 25.0), n("stat:agility", Gte, 3000.0)],
                );
                q.source = source;
                q.relevance = relevance;
                let label = format!("{mode:?} {source:?} {relevance:?}");
                assert_agrees_over(&label, &q, &sub, &defs, &evaluations);
            }
        }
    }
}

#[test]
fn a_stat_nobody_feeds_never_matches_and_an_unfed_total_is_not_zero() {
    let defs = synthetic_defs();
    let sub = sets_of(&pool_of(&defs), &["gamma", "delta", "epsilon"]);
    let stats = stats();
    let refs = refs_of(&defs);
    let evaluations = ReferenceEvaluations::new(&sub, &refs, &stats).unwrap();
    // Nothing contributes to Chakra under the set bonuses: `<=` against it must not match.
    for source in [
        ContributionSource::SetBonuses,
        ContributionSource::TotalAccessory,
    ] {
        let mut q = query(MatchMode::All, vec![n("stat:chakra", Lte, 1e9)]);
        q.source = source;
        let (combinations, ..) = assert_agrees_over("chakra", &q, &sub, &defs, &evaluations);
        // Under the total, the Chakra pieces of gamma, delta and epsilon feed it.
        assert_eq!(
            combinations > 0,
            source == ContributionSource::TotalAccessory
        );
    }
}

#[test]
fn reduced_pools_missing_stages_slots_and_duplicates_agree() {
    let defs = synthetic_defs();
    let pool = pool_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 20.0)]);
    let base = alpha_beta(&pool);
    // No R1 candidates: the Force pair still resolves from BASE and R2.
    assert_agrees("without R1", &q, &without_stage(&base, "R1"), &defs);
    // No R2 candidates.
    assert_agrees("without R2", &q, &without_stage(&base, "R2"), &defs);
    // One set only; one stage only.
    assert_agrees(
        "alpha",
        &q,
        &sets_of(&pool, &["alpha"])
            .into_iter()
            .filter(|s| s.stage.0 != "R1")
            .collect::<Vec<_>>(),
        &defs,
    );
    assert_agrees(
        "gamma",
        &query(MatchMode::All, vec![n("stat:attack", Gte, 15.0)]),
        &sets_of(&pool, &["gamma"]),
        &defs,
    );
    // A slot served by one set only: the other set cannot pair with anything in that unit.
    let mut lopsided = base.clone();
    lopsided.retain(|s| !(s.set_id.0.ends_with("beta") && s.piece_id.0.contains("_ring")));
    assert_agrees("ring only alpha", &q, &lopsided, &defs);
    // A slot with no candidate at all: no complete loadout exists.
    let mut empty = base.clone();
    empty.retain(|s| !s.piece_id.0.contains("_pendant"));
    let stats = stats();
    let refs = refs_of(&defs);
    let solver = AccessorySolver::new(&q, &empty, &refs, &stats).unwrap();
    assert!(
        solver
            .combinations_page(None, 5)
            .unwrap()
            .combinations
            .is_empty()
    );
    assert_eq!(solver.reference().unwrap().combinations().len(), 0);
    // Doubled and reversed pools are the same pool.
    let mut doubled = base.clone();
    doubled.extend(base.iter().rev().cloned());
    let one = assert_agrees("pool", &q, &base, &defs);
    let two = assert_agrees("doubled pool", &q, &doubled, &defs);
    assert_eq!(one, two);
}

#[test]
fn a_pair_without_a_recorded_bonus_and_a_set_without_a_full_set_agree() {
    let defs = synthetic_defs();
    let pool = pool_of(&defs);
    // Delta records its pair bonuses at R1 only, and has no Amulet at R1: BASE pairs and pairs of
    // mixed stages have no bonus and the Chakra pair cannot be active, so nothing is complete.
    let delta = sets_of(&pool, &["delta"]);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 11.0)]);
    assert_eq!(assert_agrees("delta", &q, &delta, &defs).0, 0);
    // Without the gap it has combinations; its full set (hp) is recorded at BASE only.
    let mut gapless = defs.clone();
    let spec = {
        let mut s = delta_spec_without_gap();
        s.fulls = vec![full_at(0, vec![action("stat:hp", PCT, 6.0)])];
        s
    };
    gapless[3] = spec.build();
    let whole = pool_of(&gapless)
        .into_iter()
        .filter(|s| s.set_id.0.ends_with("delta"))
        .collect::<Vec<_>>();
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 11.0)]);
    let (combinations, _, variants) = assert_agrees("delta whole", &q, &whole, &gapless);
    assert!(
        combinations == 1 && variants == 1,
        "only the R1 pieces make four active pairs"
    );
    let q = query(MatchMode::All, vec![n("stat:hp", Gte, 6.0)]);
    assert_eq!(assert_agrees("delta full", &q, &whole, &gapless).0, 1);
    // The full-set bonus recorded at BASE serves eight R1 pieces, while the pairs are at R1.
    let stats = stats();
    let refs = refs_of(&gapless);
    let solver = AccessorySolver::new(&q, &whole, &refs, &stats).unwrap();
    let page = solver.combinations_page(None, 5).unwrap();
    let key = &page.combinations[0].profiles[0].key;
    assert_eq!(key.full_set.as_ref().unwrap().stage, "BASE");
    assert!(key.pairs.iter().all(|p| p.stage == "R1"));
    // Epsilon has no full set and a triggered effect that must not count.
    let eps = sets_of(&pool, &["epsilon"]);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 0.0)]);
    let (combinations, ..) = assert_agrees("epsilon triggered", &q, &eps, &defs);
    assert_eq!(combinations, 0, "a triggered effect never counts");
    let q = query(MatchMode::All, vec![n("stat:hp", Gte, 36.0)]);
    assert_eq!(assert_agrees("epsilon hp", &q, &eps, &defs).0, 1);
}
fn delta_spec_without_gap() -> AccSpec {
    let mut s = delta();
    s.piece = family_piece;
    s
}

#[test]
fn the_hybrid_fixture_agrees_in_both_sources() {
    let defs = vec![hybrid().build(), beta().build()];
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let evaluations = ReferenceEvaluations::new(&pool, &refs, &stats).unwrap();
    for source in [
        ContributionSource::SetBonuses,
        ContributionSource::TotalAccessory,
    ] {
        for relevance in [Relevance::AnyValid, Relevance::EverySetContributes] {
            for threshold in [30_000.0, 60_000.0, 87_000.0, 200_000.0, 224_000.0] {
                let mut q = query(MatchMode::All, vec![n("stat:agility", Gte, threshold)]);
                q.source = source;
                q.relevance = relevance;
                let label = format!("{source:?} {relevance:?} {threshold}");
                assert_agrees_over(&label, &q, &pool, &defs, &evaluations);
            }
        }
    }
}

fn random_cases() -> (u64, u64) {
    if extended() { (3, 120) } else { (1, 8) }
}
fn run_random(seed: u64, cases: u64) -> (usize, usize, u64) {
    let (mut combinations, mut profiles, mut variants) = (0, 0, 0);
    for case in 0..cases {
        let (defs, pool, q) = random_case(seed * 1_000 + case);
        let (c, p, v) = assert_agrees(&format!("seed {seed} case {case}"), &q, &pool, &defs);
        combinations += c;
        profiles += p;
        variants += v;
    }
    (combinations, profiles, variants)
}

#[test]
fn seeded_pseudo_random_catalogues_agree() {
    let (seeds, cases) = random_cases();
    let mut seen = (0, 0, 0u64);
    for seed in 1..=seeds {
        let (c, p, v) = run_random(seed, cases);
        seen = (seen.0 + c, seen.1 + p, seen.2 + v);
    }
    println!(
        "random corpus: {} combinations, {} profiles, {} variants compared",
        seen.0, seen.1, seen.2
    );
    assert!(seen.0 > 0, "the corpus must exercise non-empty answers");
}

/// The whole random corpus: 3 seeds x 120 cases. Release recommended.
#[test]
#[ignore = "extended: run in release with M9_DIFF_EXTENDED=1"]
fn extended_pseudo_random_corpus_agrees() {
    let mut total = (0, 0, 0u64);
    for seed in [0xA11CE_u64, 0xBEEF, 0xD00D_F00D] {
        let (c, p, v) = run_random(seed % 100_000, 120);
        total = (total.0 + c, total.1 + p, total.2 + v);
        println!("seed {seed:#x}: {c} combinations, {p} profiles, {v} variants");
    }
    assert!(total.0 > 100);
}

#[test]
fn errors_have_the_same_codes_as_the_reference() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let code = |q: &AccessoryGeneratorQuery, pool: &[AccessorySelection]| {
        let production = AccessorySolver::new(q, pool, &refs, &stats)
            .err()
            .map(|e| e.code());
        let reference = ReferenceSolver::new(q, pool, &refs, &stats)
            .err()
            .map(|e| e.code());
        assert_eq!(production, reference, "{q:?}");
        production
    };
    let ok = query(MatchMode::All, vec![n("stat:attack", Gte, 1.0)]);
    assert_eq!(code(&ok, &pool), None);
    assert_eq!(
        code(&query(MatchMode::All, vec![]), &pool),
        Some("INVALID_CRITERIA")
    );
    assert_eq!(
        code(
            &query(MatchMode::All, vec![n("stat:nope", Gte, 1.0)]),
            &pool
        ),
        Some("INVALID_CRITERIA")
    );
    assert_eq!(
        code(
            &query(MatchMode::All, vec![n("stat:attack", Gte, f64::NAN)]),
            &pool
        ),
        Some("INVALID_CRITERIA")
    );
    let many: Vec<_> = (0..13).map(|_| n("stat:attack", Gte, 1.0)).collect();
    assert_eq!(
        code(&query(MatchMode::All, many), &pool),
        Some("INVALID_CRITERIA")
    );
    // Pool entries the shared selection check refuses.
    let mut bad = pool.clone();
    bad[0].set_id = "accessory_set:nope".into();
    assert_eq!(code(&ok, &bad), Some("INVALID_POOL"));
    let mut bad = pool.clone();
    bad[0].piece_id = "accessory_piece:nope".into();
    assert_eq!(code(&ok, &bad), Some("INVALID_POOL"));
    let mut bad = pool.clone();
    bad[0].stage = Stage("R9".into());
    assert_eq!(code(&ok, &bad), Some("INVALID_POOL"));
    let mut bad = pool.clone();
    bad[0].stage = Stage("UNSPECIFIED".into());
    assert_eq!(code(&ok, &bad), Some("INVALID_POOL"));
}

#[test]
fn malformed_definitions_fail_the_same_way_in_both() {
    let stats = stats();
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 1.0)]);
    let fails = |defs: &[AccessorySetDefinition], pool: &[AccessorySelection]| {
        let refs = refs_of(defs);
        let production = AccessorySolver::new(&q, pool, &refs, &stats).err().unwrap();
        let reference = ReferenceSolver::new(&q, pool, &refs, &stats).err().unwrap();
        assert_eq!(production, reference);
        production
    };
    // A pair bonus that does not name a canonical pair.
    let mut defs = real_definitions();
    defs[0].pair_bonuses[0].required_slots = [AccessorySlot::Headband, AccessorySlot::Ring];
    let pool = pool_of(&defs);
    assert_eq!(fails(&defs, &pool).code(), "EVALUATION_FAILED");
    // A set that mixes an unranked stage with a ranked one has no known order.
    let mut defs = real_definitions();
    let mut extra = defs[1].variants[0].clone();
    extra.stage = Stage("BASE".into());
    defs[3].variants.push(extra);
    let pool = vec![AccessorySelection {
        set_id: "accessory_set:senju".into(),
        piece_id: "accessory_piece:senju_ring".into(),
        stage: Stage("UNSPECIFIED".into()),
    }];
    assert_eq!(fails(&defs, &pool).code(), "EVALUATION_FAILED");
    let _ = (
        GeneratorError::InvalidLimit(String::new()),
        json!({}),
        Value::Null,
    );
}
