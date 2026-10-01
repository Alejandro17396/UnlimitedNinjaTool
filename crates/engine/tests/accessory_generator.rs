//! M9 behavior of the Accessory generator: identities, the contribution sources, the Relevance
//! rule, the full set, ordering, cursors, windows, caps and errors. The differential suite proves
//! agreement with the exhaustive reference; the tests here pin down the semantics themselves with
//! expected values worked out by hand.
mod accessory_support;
use accessory_support::*;
use domain::*;
use engine::accessory_generator::*;
use engine::equipment_generator::{CriterionClass, GeneratorError};
use engine::semantic_filter::{Comparator::*, Criterion, MatchMode};

const CC: &str = "stat:control_resistance";

fn n(stat: &str, c: engine::semantic_filter::Comparator, v: f64) -> Criterion {
    crit(stat, None, c, v)
}
fn short(id: &ContentId) -> String {
    id.0.trim_start_matches("accessory_set:").to_string()
}
/// The Structural Combinations of a whole listing as "Force/Chakra/Agility/Power" set names.
fn structures(solver: &AccessorySolver<'_>) -> Vec<String> {
    let (listing, _, complete) = production_listing(solver, 50).unwrap();
    assert!(complete);
    listing
        .iter()
        .map(|c| {
            c.sets
                .iter()
                .map(|s| short(&s.set_id))
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect()
}
fn listed(
    defs: &[AccessorySetDefinition],
    pool: &[AccessorySelection],
    q: &AccessoryGeneratorQuery,
) -> Vec<String> {
    let stats = stats();
    let refs = refs_of(defs);
    let solver = AccessorySolver::new(q, pool, &refs, &stats).unwrap();
    let mut got = structures(&solver);
    got.sort();
    got
}
/// A set whose pairs add `cc` control resistance (when given) and otherwise 1% hp, with an
/// optional full-set control resistance.
fn cc_set(id: &str, cc: [Option<f64>; 4], full: Option<f64>, salt: u64) -> AccessorySetDefinition {
    let mut s = set(id, &["BASE"], salt);
    for (family, value) in cc.iter().enumerate() {
        let actions = match value {
            Some(v) => vec![action(CC, PCT, *v)],
            None => vec![action("stat:hp", PCT, 1.0)],
        };
        s.pairs.push(pair_at(family, 0, actions));
    }
    if let Some(v) = full {
        s.fulls.push(full_at(0, vec![action(CC, PCT, v)]));
    }
    s.build()
}

// -- Identity ----------------------------------------------------------------------------------------

#[test]
fn the_structure_names_the_set_of_each_pair_and_the_order_of_the_families_matters() {
    // X helps Force, Y helps Chakra: Force=X, Chakra=Y is not Force=Y, Chakra=X.
    let x = cc_set("x", [Some(40.0), None, None, None], None, 1);
    let y = cc_set("y", [None, Some(40.0), None, None], None, 2);
    let defs = vec![x, y];
    let pool = pool_of(&defs);
    let got = listed(&defs, &pool, &query(MatchMode::All, vec![n(CC, Gte, 40.0)]));
    assert!(got.contains(&"x/y/x/x".to_string()));
    assert!(
        !got.contains(&"y/x/x/x".to_string()),
        "Chakra=X and Force=Y give no control resistance"
    );
    assert!(got.contains(&"x/x/x/x".to_string()) && got.contains(&"y/y/y/y".to_string()));
    // Force=X OR Chakra=Y: 16 structures minus the 4 with Force=Y and Chakra=X.
    assert_eq!(got.len(), 12);
}

#[test]
fn only_active_pairs_are_searched() {
    // Two sets, no pair of mixed sets: every combination is four pairs of one set each.
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:control_resistance", Gte, 0.0)]);
    let stats = stats();
    let refs = refs_of(&defs);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let (listing, _, _) = production_listing(&solver, 50).unwrap();
    assert!(!listing.is_empty());
    for combination in &listing {
        assert_eq!(combination.sets.len(), 4);
        for profile in &combination.profiles {
            let result = &profile.representative.result;
            assert!(
                result
                    .pairs
                    .iter()
                    .all(|p| p.set_id.is_some() && p.stage.is_some())
            );
            // The four pairs of a profile name the stage of a really recorded bonus.
            assert_eq!(profile.key.pairs.len(), 4);
        }
    }
    // Each unit has only pairs of one set: Izanami's 4 stage combinations, one for each other set.
    assert_eq!(
        solver.unit_sizes().map(|(members, _)| members),
        [7, 7, 7, 7]
    );
}

#[test]
fn the_full_set_is_derived_from_the_structure_and_absent_when_unrecorded() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:damage_rate", Gte, 40.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let (listing, _, _) = production_listing(&solver, 50).unwrap();
    let senju = listing
        .iter()
        .find(|c| c.sets.iter().all(|s| short(&s.set_id) == "senju"))
        .expect("Senju x4 (damage rate 40 from the full set)");
    let key = &senju.profiles[0].key;
    assert_eq!(key.full_set.as_ref().unwrap().stage, "UNSPECIFIED");
    assert_eq!(key.totals, vec![Some(40_000_000)]);
    // A structure that is not one set has no full set, whatever the pairs say.
    let mixed = listing
        .iter()
        .find(|c| c.sets.iter().any(|s| short(&s.set_id) == "radiance"))
        .unwrap();
    assert!(mixed.profiles.iter().all(|p| p.key.full_set.is_none()));
    // A set without a full-set bonus still forms [A, A, A, A] with `full_set = none`.
    let mut radiance = real_definitions();
    radiance[2].full_set_bonus = None;
    let pool = pool_of(&radiance);
    let refs = refs_of(&radiance);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 50.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let (listing, _, _) = production_listing(&solver, 50).unwrap();
    let whole = listing
        .iter()
        .find(|c| c.sets.iter().all(|s| short(&s.set_id) == "radiance"))
        .unwrap();
    assert!(whole.profiles.iter().all(|p| p.key.full_set.is_none()));
}

#[test]
fn the_effective_pair_stage_is_the_recorded_bonus_stage_and_the_full_set_is_independent() {
    // Alpha records the Force pair at BASE and R2 only, the Chakra pair at all three stages and the
    // full set at R1 and R2 only.
    let defs = vec![alpha().build()];
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 0.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let (listing, ..) = production_listing(&solver, 50).unwrap();
    assert_eq!(listing.len(), 1);
    let profiles = &listing[0].profiles;
    // Seven of the eight BASE-only combinations do not exist: the Power pair is recorded at BASE
    // only, so every pair of pieces is active. Look at the profile where all eight pieces are R1.
    let all_r1 = profiles
        .iter()
        .find(|p| {
            p.key.pairs[0].stage == "BASE"   // no R1 Force bonus: R1 pieces use the BASE one
                && p.key.pairs[1].stage == "R1"
                && p.key.pairs[2].stage == "R1"
                && p.key.pairs[3].stage == "BASE"
        })
        .unwrap();
    assert_eq!(
        all_r1.key.full_set.as_ref().map(|f| f.stage.as_str()),
        Some("R1")
    );
    // BASE pieces give no full set: it is recorded at R1 and R2 only.
    assert!(profiles.iter().any(|p| p.key.full_set.is_none()));
}

// -- Contribution source ------------------------------------------------------------------------------

#[test]
fn set_bonuses_and_total_contribution_differ_on_the_hybrid_fixture() {
    // Agility: 68,500 on the Bangle and the Bracelet, +30,000 in the Chakra pair, +30,000 in the
    // Agility pair and +27,000 in the full set. Power: on its pieces and +5,000 in its pair.
    let defs = vec![hybrid().build()];
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    for (source, agility, class) in [
        (
            ContributionSource::SetBonuses,
            87_000.0,
            CriterionClass::BonusOnly,
        ),
        (
            ContributionSource::TotalAccessory,
            224_000.0,
            CriterionClass::Hybrid,
        ),
    ] {
        let mut q = query(MatchMode::All, vec![n("stat:agility", Gte, 1.0)]);
        q.source = source;
        let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
        assert_eq!(solver.criterion_classes(), [class]);
        let page = solver.combinations_page(None, 5).unwrap();
        assert_eq!(page.combinations.len(), 1);
        let profile = &page.combinations[0].profiles[0];
        assert_eq!(
            profile.key.totals,
            vec![Some((agility * 1e6) as i64)],
            "{source:?}"
        );
        assert!(profile.key.full_set.is_some());
        // The canonical evaluator's ledger gives the same, part by part.
        let outcome = &profile.representative.outcomes[0];
        assert_eq!(outcome.calculated, Some(agility));
        let from_pieces = outcome
            .parts
            .iter()
            .filter(|p| p.source.piece_id.is_some())
            .count();
        let from_pairs = outcome
            .parts
            .iter()
            .filter(|p| p.source.pair.is_some())
            .count();
        let from_full = outcome
            .parts
            .iter()
            .filter(|p| p.source.piece_id.is_none() && p.source.pair.is_none())
            .count();
        let expected = if source == ContributionSource::SetBonuses {
            0
        } else {
            2
        };
        assert_eq!(
            (from_pieces, from_pairs, from_full),
            (expected, 2, 1),
            "{source:?}"
        );
        // The fast path agrees with the evaluator on the very same loadout.
        let totals = solver.fast_totals(&profile.representative.loadout).unwrap();
        assert_eq!(totals, vec![Some(agility)]);
    }
}

#[test]
fn a_stat_fed_by_one_source_is_classified_from_the_pool_in_each_source() {
    let defs = vec![hybrid().build()];
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let classes = |source| {
        let mut q = query(
            MatchMode::Any,
            vec![
                n("stat:force", Gte, 1.0),  // pieces only
                n("stat:power", Gte, 1.0),  // pieces and a pair bonus
                n("stat:hp", Gte, 1.0),     // a pair bonus only
                n("stat:chakra", Gte, 1.0), // pieces only
            ],
        );
        q.source = source;
        AccessorySolver::new(&q, &pool, &refs, &stats)
            .unwrap()
            .criterion_classes()
            .to_vec()
    };
    use CriterionClass::*;
    // Under the set bonuses the pieces take no part: force and chakra are fed by nothing.
    assert_eq!(
        classes(ContributionSource::SetBonuses),
        [None, BonusOnly, BonusOnly, None]
    );
    assert_eq!(
        classes(ContributionSource::TotalAccessory),
        [DirectPiece, Hybrid, BonusOnly, DirectPiece]
    );
}

#[test]
fn the_criteria_on_offer_depend_on_the_source_and_untouched_means_no_match() {
    let defs = real_definitions();
    let refs = refs_of(&defs);
    let bonuses = accessory_generator_kinds(&refs, ContributionSource::SetBonuses).unwrap();
    let total = accessory_generator_kinds(&refs, ContributionSource::TotalAccessory).unwrap();
    let force = StatId("stat:force".into());
    assert!(!bonuses.contains_key(&force) && total.contains_key(&force));
    assert!(bonuses.contains_key(&StatId("stat:attack".into())));
    // Force is not fed by any bonus: `<= 1e9` must not match (no contribution is not a zero).
    let pool = pool_of(&defs);
    let stats = stats();
    let q = query(MatchMode::All, vec![n("stat:force", Lte, 1e9)]);
    // Under the set bonuses the stat has no contribution at all: the criterion is accepted and
    // simply never matches.
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    assert!(
        solver
            .combinations_page(None, 5)
            .unwrap()
            .combinations
            .is_empty()
    );
}

// -- Relevance ------------------------------------------------------------------------------------------

fn relevance_pair(
    defs: &[AccessorySetDefinition],
    criteria: Vec<Criterion>,
) -> (Vec<String>, Vec<String>) {
    let pool = pool_of(defs);
    let any = listed(defs, &pool, &query(MatchMode::All, criteria.clone()));
    let every = listed(defs, &pool, &every_set(query(MatchMode::All, criteria)));
    (any, every)
}

#[test]
fn a_set_is_relevant_if_one_of_its_pairs_contributes() {
    // A occupies Force and Chakra; only its Chakra pair adds control resistance. B adds it on
    // Agility. Force=A and Power=B/A: every set used still contributes.
    let a = cc_set("a", [None, Some(40.0), None, None], None, 1);
    let b = cc_set("b", [None, None, Some(30.0), None], None, 2);
    let c = cc_set("c", [None; 4], Some(30.0), 3);
    let defs = vec![a, b, c];
    let (any, every) = relevance_pair(&defs, vec![n(CC, Gte, 70.0)]);
    assert!(
        every.contains(&"a/a/b/b".to_string()),
        "A is relevant through its Chakra pair"
    );
    assert!(every.contains(&"a/a/b/a".to_string()));
    assert_eq!(every.len(), 4, "{every:?}");
    // Case B: C occupies a pair and contributes nothing active (its control resistance would
    // come from the 8-piece bonus, which is not active unless all eight pieces are C's).
    assert!(any.contains(&"a/a/b/c".to_string()));
    assert!(
        !every.contains(&"a/a/b/c".to_string()),
        "C is irrelevant in a/a/b/c"
    );
    assert!(any.len() > every.len());
}

#[test]
fn a_full_set_that_is_really_active_makes_its_set_relevant() {
    let a = cc_set("a", [None, Some(40.0), None, None], None, 1);
    let c = cc_set("c", [None; 4], Some(30.0), 3);
    let defs = vec![a, c];
    let (any, every) = relevance_pair(&defs, vec![n(CC, Gte, 30.0)]);
    // [C, C, C, C] reaches 30 only through its 8-piece bonus.
    assert!(any.contains(&"c/c/c/c".to_string()) && every.contains(&"c/c/c/c".to_string()));
    // C on three pairs does not activate it, so C is irrelevant when A supplies the control resistance.
    assert!(any.contains(&"c/a/c/c".to_string()));
    assert!(!every.contains(&"c/a/c/c".to_string()));
    assert!(every.contains(&"a/a/a/a".to_string()));
}

#[test]
fn a_set_need_not_reach_the_threshold_alone() {
    let e = cc_set("e", [Some(20.0), None, None, None], None, 1);
    let f = cc_set("f", [None, Some(40.0), None, None], None, 2);
    let g = cc_set("g", [None, None, Some(40.0), None], None, 3);
    let defs = vec![e, f, g];
    let (any, every) = relevance_pair(&defs, vec![n(CC, Gte, 100.0)]);
    // 20 + 40 + 40: none of them reaches 100, all of them contribute.
    for expected in ["e/f/g/e", "e/f/g/f", "e/f/g/g"] {
        assert!(
            every.contains(&expected.to_string()),
            "{expected}: {every:?}"
        );
    }
    assert_eq!(every, any);
}

#[test]
fn relevance_respects_the_direction_of_the_comparator() {
    // N lowers control resistance by 10 on its Power pair; P1 and P2 raise it.
    let p1 = cc_set("p1", [Some(40.0), None, None, None], None, 1);
    let p2 = cc_set("p2", [None, Some(30.0), None, None], None, 2);
    let nn = cc_set("n", [None, None, None, Some(-10.0)], None, 3);
    let defs = vec![p1, p2, nn];
    let pool = pool_of(&defs);
    // `>=`: N only moves the stat the wrong way, so it never counts as contributing.
    let (any, every) = relevance_pair(&defs, vec![n(CC, Gte, 60.0)]);
    assert!(any.contains(&"p1/p2/p1/n".to_string()), "40 + 30 - 10 = 60");
    assert!(
        every.iter().all(|s| !s.split('/').any(|x| x == "n")),
        "{every:?}"
    );
    assert!(every.contains(&"p1/p2/p1/p2".to_string()));
    // `<=`: now N is the one that moves it in the right direction and P1 and P2 are not.
    let (any, every) = relevance_pair(&defs, vec![n(CC, Lte, 65.0)]);
    assert!(any.contains(&"p1/p2/p1/n".to_string()));
    assert_eq!(every, vec!["n/n/n/n".to_string()]);
    // `=`: any change in the stat is a contribution (documented), in either direction.
    let eq = listed(
        &defs,
        &pool,
        &every_set(query(MatchMode::All, vec![n(CC, Eq, 60.0)])),
    );
    assert!(eq.contains(&"p1/p2/p1/n".to_string()), "{eq:?}");
}

#[test]
fn relevance_follows_the_source() {
    // The pieces of a set (Force on Headband/Necklace) count only under the total contribution.
    let mut s = set("h", &["BASE"], 1);
    for f in 0..4 {
        s.pairs
            .push(pair_at(f, 0, vec![action("stat:hp", PCT, 1.0)]));
    }
    let h = s.build();
    let k = cc_set("k", [Some(100.0), None, None, None], None, 2);
    let defs = vec![h, k];
    let pool = pool_of(&defs);
    // Force >= 2000 is fed by the pieces of the Force pair only. Under the set bonuses nothing
    // feeds it, so nothing matches.
    let force = vec![n("stat:force", Gte, 2000.0)];
    let bonus_only = every_set(query(MatchMode::All, force.clone()));
    assert!(listed(&defs, &pool, &bonus_only).is_empty());
    // Under the total, a set contributes through its pieces only when they sit in the Force pair:
    // with relevance every pair must then belong to the Force pair's set. Without it, anything
    // goes in the other three pairs.
    let any = listed(&defs, &pool, &total(query(MatchMode::All, force.clone())));
    let every = listed(
        &defs,
        &pool,
        &every_set(total(query(MatchMode::All, force))),
    );
    assert_eq!(any.len(), 16, "{any:?}");
    assert_eq!(every, vec!["h/h/h/h".to_string(), "k/k/k/k".to_string()]);
    // Control resistance from K's Force pair counts under both sources; H contributes nothing to
    // it, so with relevance H cannot take any pair.
    let cc = vec![n(CC, Gte, 100.0)];
    for source in [
        ContributionSource::SetBonuses,
        ContributionSource::TotalAccessory,
    ] {
        let mut q = every_set(query(MatchMode::All, cc.clone()));
        q.source = source;
        let got = listed(&defs, &pool, &q);
        // Under the total, K's pieces feed the stat criterion's source only for force: K stays
        // relevant through its pair bonus; H has neither a bonus nor a piece for control resistance.
        assert_eq!(got, vec!["k/k/k/k".to_string()], "{source:?}");
    }
}

// -- Ordering, cursors, windows ---------------------------------------------------------------------------

#[test]
fn combinations_are_listed_by_their_best_vector_then_the_canonical_key() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(
        MatchMode::All,
        vec![n("stat:control_resistance", Gte, 30.0)],
    );
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let (listing, ..) = production_listing(&solver, 50).unwrap();
    let best = |c: &AccessoryCombination| {
        c.profiles
            .iter()
            .filter_map(|p| p.key.totals[0])
            .max()
            .unwrap()
    };
    for pair in listing.windows(2) {
        let (a, b) = (best(&pair[0]), best(&pair[1]));
        assert!(a >= b, "a larger total is listed first");
        if a == b {
            let key = |c: &AccessoryCombination| {
                c.sets.iter().map(|s| s.set_id.clone()).collect::<Vec<_>>()
            };
            assert!(
                key(&pair[0]) < key(&pair[1]),
                "ties: the canonical structural key"
            );
        }
    }
}

#[test]
fn profiles_are_listed_by_vector_then_progression_without_favouring_a_family() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    // Izanami x4: pair bonuses BASE or R1 (and the full set), same control resistance in BASE/R1.
    let q = query(MatchMode::All, vec![n(CC, Gte, 120.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let page = solver.combinations_page(None, 50).unwrap();
    let izanami = page
        .combinations
        .iter()
        .find(|c| c.sets.iter().all(|s| short(&s.set_id) == "izanami"))
        .unwrap();
    let levels = |p: &AccessoryProfile| {
        let mut l: Vec<u8> = p
            .key
            .pairs
            .iter()
            .map(|x| if x.stage == "R1" { 2 } else { 1 })
            .collect();
        if let Some(f) = &p.key.full_set {
            l.push(if f.stage == "R1" { 2 } else { 1 });
        }
        l.sort_by(|a, b| b.cmp(a));
        l
    };
    // The totals tie, so the progression decides: the most advanced bonuses first.
    let all: Vec<Vec<u8>> = izanami.profiles.iter().map(levels).collect();
    let mut sorted = all.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    assert_eq!(all, sorted);
    assert_eq!(izanami.profiles.len(), 16, "2^4 stages of the four pairs");
}

#[test]
fn cursors_continue_without_repeating_or_skipping_and_stale_ones_are_refused() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 30.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let whole = structures(&solver);
    let mut seen = vec![];
    let mut cursor = None;
    loop {
        let page = solver.combinations_page(cursor.as_ref(), 4).unwrap();
        for c in &page.combinations {
            seen.push(
                c.sets
                    .iter()
                    .map(|s| short(&s.set_id))
                    .collect::<Vec<_>>()
                    .join("/"),
            );
        }
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    assert_eq!(seen, whole);
    // A cursor that is not a candidate of the pool, or whose pair has two sets, is refused.
    let page = solver.combinations_page(None, 1).unwrap();
    let mut stale = page.combinations[0].profiles[0]
        .representative
        .loadout
        .clone();
    stale.ring.as_mut().unwrap().stage = Stage("R9".into());
    assert_eq!(
        solver
            .combinations_page(Some(&stale), 3)
            .unwrap_err()
            .code(),
        "INVALID_CURSOR"
    );
    let mut crossed = page.combinations[0].profiles[0]
        .representative
        .loadout
        .clone();
    crossed.necklace = Some(AccessorySelection {
        set_id: "accessory_set:senju".into(),
        piece_id: "accessory_piece:senju_necklace".into(),
        stage: Stage("UNSPECIFIED".into()),
    });
    assert_eq!(
        solver
            .combinations_page(Some(&crossed), 3)
            .unwrap_err()
            .code(),
        "INVALID_CURSOR"
    );
    assert_eq!(
        solver.combinations_page(None, 0).unwrap_err().code(),
        "INVALID_LIMIT"
    );
}

#[test]
fn windows_list_variants_in_order_and_invalid_profiles_are_refused() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n(CC, Gte, 120.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let page = solver.combinations_page(None, 50).unwrap();
    // The largest profile is the all-BASE Izanami one: pairs (BASE,BASE),(BASE,R1),(R1,BASE) = 3^4.
    let profile = page
        .combinations
        .iter()
        .flat_map(|c| &c.profiles)
        .max_by_key(|p| p.variants.count)
        .unwrap();
    assert_eq!(profile.variants.count, 81);
    let mut all = vec![];
    for window in 0..14 {
        let got = solver.variants_window(&profile.key, window * 6, 6).unwrap();
        assert_eq!(got.total, 81);
        all.extend(got.solutions.into_iter().map(|s| s.loadout));
    }
    assert_eq!(all.len(), 81);
    // Strictly increasing in the listing order (stage advancement, then the canonical key).
    for pair in all.windows(2) {
        assert_eq!(
            solver.compare_variants(&pair[0], &pair[1]).unwrap(),
            std::cmp::Ordering::Less
        );
    }
    // The most advanced variants come first: the first has the most R1 pieces of its profile.
    let r1 = |l: &ManualAccessoryLoadout| {
        l.slots()
            .iter()
            .filter(|(_, s)| s.unwrap().stage.0 == "R1")
            .count()
    };
    assert!(r1(&all[0]) >= r1(&all[80]));
    // A profile that is not of this query is refused with its own code.
    let mut bad = profile.key.clone();
    bad.totals.push(None);
    assert_eq!(
        solver.variants_window(&bad, 0, 6).unwrap_err().code(),
        "INVALID_PROFILE"
    );
    let mut bad = profile.key.clone();
    bad.pairs[0].stage = "R9".into();
    assert_eq!(
        solver.variants_window(&bad, 0, 6).unwrap_err().code(),
        "INVALID_PROFILE"
    );
    assert_eq!(
        solver
            .variants_window(&profile.key, 0, 0)
            .unwrap_err()
            .code(),
        "INVALID_LIMIT"
    );
}

#[test]
fn duplicate_pieces_of_a_slot_are_distinct_variants() {
    let defs = vec![beta().build()];
    let pool = pool_of(&defs);
    // The pool holds the second Pendant at both stages.
    assert_eq!(
        pool.iter()
            .filter(|s| s.piece_id.0.ends_with("pendant_b"))
            .count(),
        2
    );
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, -100.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let page = solver.combinations_page(None, 5).unwrap();
    let count: u64 = page.combinations.iter().map(|c| c.variant_count).sum();
    // 4 stage combinations for every pair, and the Chakra pair has two Pendants: 4 * 8 * 4 * 4.
    assert_eq!(count, 4 * 8 * 4 * 4);
    let with_b = page.combinations[0]
        .profiles
        .iter()
        .flat_map(|p| {
            solver
                .variants_window(&p.key, 0, 50)
                .unwrap()
                .solutions
                .into_iter()
        })
        .filter(|s| {
            s.loadout
                .pendant
                .as_ref()
                .unwrap()
                .piece_id
                .0
                .ends_with("_b")
        })
        .count();
    assert!(with_b > 0);
}

// -- Trade-offs and dominance ---------------------------------------------------------------------------------

fn crossed_piece(slot: usize, stage: usize, _salt: u64) -> Option<Vec<(&'static str, f64)>> {
    match (slot, stage) {
        (0, 0) => Some(vec![("stat:force", 2000.0), ("stat:chakra", 100.0)]),
        (0, _) => Some(vec![("stat:force", 3000.0), ("stat:chakra", 0.0)]),
        (1, 0) => Some(vec![("stat:force", 2000.0)]),
        (1, _) => Some(vec![("stat:force", 2500.0)]),
        _ => family_piece(slot, stage, 0),
    }
}

#[test]
fn variants_that_trade_off_are_reported_and_the_representative_is_the_first() {
    let mut s = set("t", &["BASE", "R1"], 1);
    s.piece = crossed_piece;
    // Only BASE bonuses: every stage combination of a pair resolves to the BASE bonus.
    for f in 0..4 {
        s.pairs
            .push(pair_at(f, 0, vec![action("stat:attack", PCT, 10.0)]));
    }
    let defs = vec![s.build()];
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 40.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let page = solver.combinations_page(None, 5).unwrap();
    let profile = &page.combinations[0].profiles[0];
    assert_eq!(profile.variants.count, 4 * 4 * 4 * 4);
    // The Force pair trades force (R1 headband) against chakra (BASE headband): no variant is at
    // least as good as every other.
    assert!(profile.variants.has_tradeoffs && !profile.variants.representative_is_dominant);
    let first = &profile.representative.loadout;
    assert!(
        first
            .slots()
            .iter()
            .all(|(_, s)| s.unwrap().stage.0 == "BASE")
    );
    // The reference agrees (canonically first variant, trade-offs).
    let reference = solver.reference().unwrap().combinations();
    assert!(reference[0].profiles[0].has_tradeoffs);
}

#[test]
fn a_dominant_variant_is_the_canonically_first_one_that_is_at_least_as_good_everywhere() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n(CC, Gte, 120.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let page = solver.combinations_page(None, 50).unwrap();
    for profile in page.combinations.iter().flat_map(|c| &c.profiles) {
        // Izanami stages only ever raise every piece stat: a dominant variant always exists.
        assert!(profile.variants.representative_is_dominant && !profile.variants.has_tradeoffs);
    }
}

// -- Caps and completeness ---------------------------------------------------------------------------------------

#[test]
fn a_ranking_that_reaches_its_cap_says_so_and_lists_only_real_combinations() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 0.0)]);
    let full = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let exact = structures(&full);
    let capped = AccessorySolver::new(&q, &pool, &refs, &stats)
        .unwrap()
        .with_rank_caps(6, 1_000_000);
    let first = full.combinations_page(None, 10).unwrap();
    assert!(first.order_complete);
    assert_eq!(first.total_combinations, exact.len());
    assert!(first.combinations.len() < first.total_combinations);
    let page = capped.combinations_page(None, 50).unwrap();
    assert!(!page.order_complete);
    assert!(page.total_combinations <= exact.len());
    assert!(page.total_combinations >= page.combinations.len());
    for c in &page.combinations {
        let name = c
            .sets
            .iter()
            .map(|s| short(&s.set_id))
            .collect::<Vec<_>>()
            .join("/");
        assert!(
            exact.contains(&name),
            "{name} is a real combination of the exact answer"
        );
    }
    assert!(page.combinations.len() < exact.len());
}

#[test]
fn a_profile_that_reaches_its_cap_reports_at_least_and_no_dominance() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n(CC, Gte, 120.0)]);
    let exact = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let exact_page = exact.combinations_page(None, 50).unwrap();
    let biggest = exact_page
        .combinations
        .iter()
        .flat_map(|c| &c.profiles)
        .max_by_key(|p| p.variants.count)
        .unwrap();
    let mut incomplete_combinations = 0;
    let mut incomplete_windows = 0;
    for cap in [4u64, 8, 12, 20, 40, 60, 100, 200] {
        let capped = AccessorySolver::new(&q, &pool, &refs, &stats)
            .unwrap()
            .with_profile_caps(cap, 1_000_000);
        let page = capped.combinations_page(None, 50).unwrap();
        for c in &page.combinations {
            let truth = exact_page
                .combinations
                .iter()
                .find(|e| e.sets == c.sets)
                .unwrap();
            assert!(
                c.variant_count <= truth.variant_count,
                "a partial count is a lower bound"
            );
            if c.complete {
                assert_eq!(c.variant_count, truth.variant_count);
            } else {
                incomplete_combinations += 1;
            }
            for p in &c.profiles {
                // Only profiles that are really there, and unknown dominance when cut.
                let real = truth.profiles.iter().find(|t| t.key == p.key).unwrap();
                assert!(p.variants.count <= real.variants.count);
                assert_eq!(p.variants.complete, c.complete);
                if !p.variants.complete {
                    assert!(!p.variants.has_tradeoffs && !p.variants.representative_is_dominant);
                }
            }
        }
        // A window of a capped profile only lists real variants of that profile.
        let window = capped.variants_window(&biggest.key, 0, 6).unwrap();
        assert!(window.total <= biggest.variants.count);
        if window.complete {
            assert_eq!(window.total, biggest.variants.count);
        } else {
            incomplete_windows += 1;
        }
        for s in &window.solutions {
            assert_eq!(exact.profile_of(&s.loadout).unwrap(), biggest.key);
        }
    }
    assert!(
        incomplete_combinations > 0 && incomplete_windows > 0,
        "the caps did cut some walks"
    );
}

#[test]
fn errors_are_structured() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 0.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    assert!(matches!(
        solver.combinations_page(None, 0),
        Err(GeneratorError::InvalidLimit(_))
    ));
    // Two criteria that name the same stat with several contribution types must name one: the
    // real pack has flat and percentage contributions of different stats only, so use a bad id.
    let bad = query(
        MatchMode::All,
        vec![crit("stat:attack", Some("NOPE"), Gte, 1.0)],
    );
    assert_eq!(
        AccessorySolver::new(&bad, &pool, &refs, &stats)
            .err()
            .unwrap()
            .code(),
        "INVALID_CRITERIA"
    );
}
