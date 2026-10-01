//! M8.1: the properties of the state-aggregation solver itself: how criteria are classified, that
//! counting and unranking do not enumerate variants, how multiplicities fold, representatives and
//! trade-offs, and what the new work caps report. Equivalence with M8 is in
//! `equipment_generator_differential.rs`.
mod support;
use domain::*;
use engine::equipment_generator::*;
use engine::equipment_generator_reference::ReferenceSolver;
use engine::equipment_pool::catalogue_pool;
use engine::semantic_filter::{Comparator, MatchMode};
use support::*;

fn spec(id: &str, stages: &[&str], weapons: usize, bonuses: Vec<BonusSpec>) -> SetSpec {
    SetSpec {
        id: id.into(),
        stages: stages.iter().map(|s| s.to_string()).collect(),
        source: 0,
        weapons,
        slots: vec![1, 2, 3, 4, 5],
        piece: plain_piece,
        salt: id.bytes().map(u64::from).sum(),
        bonuses,
    }
}
fn all_combinations(solver: &EquipmentSolver<'_>, limit: usize) -> Vec<GeneratedCombination> {
    let mut found = vec![];
    let mut cursor = None;
    loop {
        let page = solver.combinations_page(cursor.as_ref(), limit).unwrap();
        assert!(page.order_complete);
        found.extend(page.combinations);
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return found,
        }
    }
}
fn window_all(solver: &EquipmentSolver<'_>, key: &StageProfileKey, page: usize) -> Vec<String> {
    let mut found = vec![];
    loop {
        let w = solver.variants_window(key, found.len(), page).unwrap();
        if w.solutions.is_empty() {
            return found;
        }
        found.extend(
            w.solutions
                .iter()
                .map(|s| serde_json::to_string(&s.loadout).unwrap()),
        );
    }
}

#[test]
fn criteria_are_classified_from_what_the_pool_really_contributes() {
    // The synthetic sets: Attack % comes from bonuses only; Physical attack from pieces AND set D's
    // flat 4-piece bonus; flat HP only from set A's bonus; a
    // stat nothing gives has no class.
    let definitions = synthetic();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 1.0),
            crit("stat:physical_defense", None, Comparator::Gte, 1.0),
            crit("stat:physical_attack", None, Comparator::Gte, 1.0),
            crit("stat:crit_rate", None, Comparator::Gte, 1.0),
            crit("stat:hp", Some(FLAT), Comparator::Gte, 1.0),
        ],
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    assert_eq!(
        solver.criterion_classes(),
        [
            CriterionClass::BonusOnly,
            CriterionClass::None, // no synthetic piece gives Physical defense
            CriterionClass::Hybrid,
            CriterionClass::None,
            CriterionClass::BonusOnly, // set A's flat HP at four pieces
        ]
    );
    // It follows the pool, not the stat's name: without D (the only flat Physical attack bonus)
    // Physical attack is direct-piece only, and without A nobody gives flat HP.
    let without: Vec<EquipmentSelection> = pool
        .iter()
        .filter(|s| s.set_id.0 != "equipment_set:d" && s.set_id.0 != "equipment_set:a")
        .cloned()
        .collect();
    let solver = EquipmentSolver::new(&q, &without, &refs, &st).unwrap();
    assert_eq!(
        solver.criterion_classes(),
        [
            CriterionClass::BonusOnly,
            CriterionClass::None,
            CriterionClass::DirectPiece,
            CriterionClass::None,
            CriterionClass::None,
        ]
    );
}

#[test]
fn classification_does_not_depend_on_stat_names() {
    // Piece stats feed Attack (flat) and the bonuses feed Physical attack (percentage): the
    // opposite of the catalogue's habit.
    fn odd(slot: usize, _w: usize, stage: usize, _s: u64) -> Option<(&'static str, f64)> {
        Some(("stat:attack", 10.0 + slot as f64 + stage as f64))
    }
    let mut a = spec(
        "x",
        &["BASE"],
        1,
        vec![bonus_at(
            2,
            0,
            vec![action("stat:physical_attack", PCT, 5.0)],
        )],
    );
    a.piece = odd;
    let defs = vec![a.build()];
    let refs = refs_of(&defs);
    let pool = catalogue_pool(&refs).unwrap();
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", Some(FLAT), Comparator::Gte, 1.0),
            crit("stat:physical_attack", Some(PERCENT), Comparator::Gte, 1.0),
        ],
    );
    let st = stats();
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    assert_eq!(
        solver.criterion_classes(),
        [CriterionClass::DirectPiece, CriterionClass::BonusOnly]
    );
}

#[test]
fn counting_and_unranking_do_not_enumerate_variants() {
    // The real catalogue, only 2 + 2 + 2: 9,720 concrete variants in six profiles (the biggest
    // 4,050). No concrete placement is visited to count them or to open any page.
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![
                crit("stat:attack", None, Comparator::Gte, 40.0),
                crit("stat:damage_rate", None, Comparator::Gte, 30.0),
            ],
        ),
        &[&[2, 2, 2]],
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let page = solver.combinations_page(None, 20).unwrap();
    assert_eq!(page.combinations.len(), 1);
    let combination = &page.combinations[0];
    assert_eq!(combination.variant_count, 9720);
    let counts: Vec<u64> = combination
        .profiles
        .iter()
        .map(|p| p.variants.count)
        .collect();
    assert_eq!(counts, [270, 810, 810, 1350, 2430, 4050]);
    // Work is in aggregate states, orders of magnitude below the variants it stands for.
    assert!(page.stats.states_processed < 20_000, "{:?}", page.stats);
    let big = combination
        .profiles
        .iter()
        .max_by_key(|p| p.variants.count)
        .unwrap();
    let first = solver.variants_window(&big.key, 0, 6).unwrap();
    let middle = solver.variants_window(&big.key, 2000, 6).unwrap();
    let last = solver.variants_window(&big.key, 4044, 6).unwrap();
    let beyond = solver.variants_window(&big.key, 4050, 6).unwrap();
    for w in [&first, &middle, &last] {
        assert_eq!((w.total, w.complete, w.solutions.len()), (4050, true, 6));
    }
    assert!(beyond.solutions.is_empty() && beyond.total == 4050);
    // A late page costs what the first one does: nothing before it is walked.
    assert_eq!(
        first.stats.states_processed, last.stats.states_processed,
        "first and last window do the same work"
    );
    assert!(first.stats.states_processed < 2_000, "{:?}", first.stats);
    // And the last page is the last variants of the listing (a partial page at the very end).
    let tail = solver.variants_window(&big.key, 4048, 6).unwrap();
    assert_eq!(tail.solutions.len(), 2);
}

#[test]
fn weapons_are_distinct_variants_but_one_state() {
    // One set, six pieces, three weapons: 3 variants of the same profile, even though the query
    // does not read the weapon. The aggregate work is the same as with one weapon.
    let bonuses = vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 10.0)])];
    let one = vec![spec("solo", &["BASE"], 1, bonuses.clone()).build()];
    let three = vec![spec("solo", &["BASE"], 3, bonuses).build()];
    let st = stats();
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 10.0)],
        ),
        &[&[6]],
    );
    let run = |defs: &[EquipmentSetDefinition]| {
        let refs = refs_of(defs);
        let pool = catalogue_pool(&refs).unwrap();
        let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
        let page = solver.combinations_page(None, 5).unwrap();
        let profile = page.combinations[0].profiles[0].clone();
        let listing = window_all(&solver, &profile.key, 2);
        (profile.variants.count, listing, page.stats)
    };
    let (count1, list1, stats1) = run(&one);
    let (count3, list3, stats3) = run(&three);
    assert_eq!((count1, count3), (1, 3));
    assert_eq!(list1.len(), 1);
    assert_eq!(list3.len(), 3);
    let distinct: std::collections::BTreeSet<_> = list3.iter().collect();
    assert_eq!(distinct.len(), 3, "three different weapons");
    assert_eq!(stats1.states_processed, stats3.states_processed);
    assert_eq!(stats1.transitions_considered, stats3.transitions_considered);
}

#[test]
fn a_criterion_no_candidate_feeds_adds_no_sums_to_the_state() {
    // The same pool: a bonus-only query keeps only stage histograms in the state; one that reads
    // piece stats also carries their sums, so it needs at least as many states.
    let definitions = synthetic();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let bonus_only = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 1.0)],
    );
    let direct = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 1.0),
            crit("stat:physical_attack", None, Comparator::Gte, 0.0),
        ],
    );
    let work = |q: &GeneratorQuery| {
        let solver = EquipmentSolver::new(q, &pool, &refs, &st).unwrap();
        solver
            .combinations_page(None, 1)
            .unwrap()
            .stats
            .states_processed
    };
    assert!(work(&bonus_only) <= work(&direct));
}

#[test]
fn trade_offs_dominance_and_the_first_canonical_representative_match_m8() {
    // F (better weapon AND better armor, but only one piece fits) against E: trade-offs.
    let set = |id: &str, weapon: f64, armor: f64| {
        fn pieces(slot: usize, w: usize, stage: usize, salt: u64) -> Option<(&'static str, f64)> {
            let _ = (w, stage);
            match slot {
                0 => Some(("stat:physical_attack", salt as f64)),
                1 => Some(("stat:physical_defense", (salt / 1000) as f64)),
                _ => Some(("stat:hp", 10.0)),
            }
        }
        let mut s = spec(
            id,
            &["BASE"],
            1,
            vec![
                bonus_at(2, 0, vec![action("stat:attack", PCT, 10.0)]),
                bonus_at(4, 0, vec![action("stat:attack", PCT, 5.0)]),
            ],
        );
        s.piece = pieces;
        s.salt = weapon as u64 + (armor as u64) * 1000;
        s.build()
    };
    let defs = vec![set("e", 300.0, 100.0), set("f", 500.0, 300.0)];
    let refs = refs_of(&defs);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 15.0)],
        ),
        &[&[5, 1]],
    );
    let new = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let old = ReferenceSolver::new(&q, &pool, &refs, &st).unwrap();
    let a = all_combinations(&new, 10);
    let mut b = vec![];
    let mut cursor = None;
    loop {
        let page = old.combinations_page(cursor.as_ref(), 10).unwrap();
        b.extend(page.combinations);
        match page.next_cursor {
            Some(n) => cursor = Some(n),
            None => break,
        }
    }
    assert_eq!(
        serde_json::to_value(&a).unwrap(),
        serde_json::to_value(&b).unwrap()
    );
    assert!(
        a.iter()
            .flat_map(|c| &c.profiles)
            .any(|p| p.variants.has_tradeoffs)
    );
    assert!(
        a.iter()
            .flat_map(|c| &c.profiles)
            .all(|p| p.variants.has_tradeoffs != p.variants.representative_is_dominant)
    );
}

#[test]
fn several_dominant_variants_give_the_first_canonical_one() {
    // Three weapons with the same stats tie for the best vector: all dominant, the first in
    // canonical order (the lowest piece id) represents the profile.
    fn tied(slot: usize, w: usize, stage: usize, _s: u64) -> Option<(&'static str, f64)> {
        let _ = w;
        match slot {
            0 => Some(("stat:physical_attack", 500.0 + stage as f64)),
            _ => Some(("stat:hp", 10.0)),
        }
    }
    let mut s = spec(
        "tie",
        &["BASE"],
        3,
        vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 10.0)])],
    );
    s.piece = tied;
    let defs = vec![s.build()];
    let refs = refs_of(&defs);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 10.0)],
        ),
        &[&[6]],
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let combos = all_combinations(&solver, 5);
    let profile = &combos[0].profiles[0];
    assert_eq!(profile.variants.count, 3);
    assert!(profile.variants.representative_is_dominant && !profile.variants.has_tradeoffs);
    let weapon = profile.representative.loadout.weapon.as_ref().unwrap();
    assert_eq!(weapon.piece_id.0, "equipment_piece:tie_weapon0");
}

#[test]
fn a_capped_ranking_says_combinations_may_be_missing_and_invents_nothing() {
    let definitions = synthetic();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 8.0)],
    );
    let exact = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let truth = all_combinations(&exact, 100);
    assert!(truth.len() > 3);
    let known: std::collections::BTreeSet<String> = truth
        .iter()
        .map(|c| serde_json::to_string(&c.sets).unwrap())
        .collect();
    // Generous cap: complete, same as the default.
    let roomy = EquipmentSolver::new(&q, &pool, &refs, &st)
        .unwrap()
        .with_rank_caps(10_000_000, 100_000_000);
    assert!(roomy.combinations_page(None, 100).unwrap().order_complete);
    // Caps from far too small to roomy: a walk that was cut says the order is not proven and lists
    // only combinations that exist; one that was not cut lists them all.
    let mut cut = 0;
    for states in [8u64, 30, 80, 200, 1200] {
        let capped = EquipmentSolver::new(&q, &pool, &refs, &st)
            .unwrap()
            .with_rank_caps(states, 1_000_000_000);
        let mut cursor = None;
        let mut listed = 0;
        let mut complete;
        loop {
            let page = capped.combinations_page(cursor.as_ref(), 3).unwrap();
            complete = page.order_complete;
            for c in &page.combinations {
                // never a combination the exhaustive search does not have, never invented profiles
                assert!(known.contains(&serde_json::to_string(&c.sets).unwrap()));
                assert!(c.complete && !c.profiles.is_empty());
                listed += 1;
            }
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        if complete {
            assert_eq!(listed, truth.len(), "cap {states} claims completeness");
        } else {
            cut += 1;
            assert!(listed <= truth.len(), "cap {states}");
        }
    }
    assert!(cut >= 2, "the smaller caps must actually cut the walk");
}

#[test]
fn capped_profile_walks_report_at_least_and_never_dominance() {
    let definitions = synthetic();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 1.0)],
        ),
        &[&[6]],
    );
    let exact = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let truth = all_combinations(&exact, 50);
    let a = truth
        .iter()
        .find(|c| c.sets.len() == 1 && c.sets[0].set_id.0 == "equipment_set:a")
        .unwrap();
    let capped = EquipmentSolver::new(&q, &pool, &refs, &st)
        .unwrap()
        .with_profile_caps(24, 1_000_000);
    let page = capped.combinations_page(None, 50).unwrap();
    assert!(page.order_complete, "the ranking has its own cap");
    let a_capped = page
        .combinations
        .iter()
        .find(|c| c.sets[0].set_id.0 == "equipment_set:a")
        .unwrap();
    assert!(!a_capped.complete);
    assert!(a_capped.variant_count < a.variant_count);
    for p in &a_capped.profiles {
        assert!(!p.variants.complete);
        assert!(!p.variants.has_tradeoffs && !p.variants.representative_is_dominant);
    }
    // A window of a capped profile is at least what it lists, and only lists real variants.
    let key = &a.profiles[0].key;
    let all: std::collections::BTreeSet<String> = window_all(&exact, key, 7).into_iter().collect();
    let w = capped.variants_window(key, 0, 50).unwrap();
    assert!(!w.complete && w.total < a.profiles[0].variants.count);
    for s in w.solutions {
        assert!(all.contains(&serde_json::to_string(&s.loadout).unwrap()));
    }
}

#[test]
fn invalid_windows_and_profiles_keep_their_codes() {
    let definitions = synthetic();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![crit("stat:attack", None, Comparator::Gte, 1.0)],
        ),
        &[&[6]],
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let combos = all_combinations(&solver, 10);
    let key = combos[0].profiles[0].key.clone();
    assert_eq!(
        solver.variants_window(&key, 0, 0).err().map(|e| e.code()),
        Some("INVALID_LIMIT")
    );
    let mut foreign = key.clone();
    foreign.bonuses[0].stage = "R9".into();
    assert_eq!(
        solver
            .variants_window(&foreign, 0, 5)
            .err()
            .map(|e| e.code()),
        Some("INVALID_PROFILE")
    );
    assert_eq!(
        solver.combinations_page(None, 0).err().map(|e| e.code()),
        Some("INVALID_LIMIT")
    );
}

/// The six piece stage ranks of a variant, most advanced first: what the listing groups by.
fn ranks_desc(l: &ManualEquipmentLoadout) -> Vec<u32> {
    let mut ranks: Vec<u32> = l
        .slots()
        .into_iter()
        .map(|(_, s)| match s.unwrap().stage.0.as_str() {
            "BASE" => 0,
            other => other[1..].parse().unwrap(),
        })
        .collect();
    ranks.sort_by(|a, b| b.cmp(a));
    ranks
}

#[test]
fn windows_across_listing_groups_and_whole_listings_match_the_m8_order() {
    // The 4,050-variant profile of the real catalogue (2 + 2 + 2): its variants fall in several
    // listing groups (the piece-stage progressions). Windows that start inside a group, end in the
    // next, or span three, and a whole profile read page by page, equal M8's.
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = with_compositions(
        query(
            MatchMode::All,
            vec![
                crit("stat:attack", None, Comparator::Gte, 40.0),
                crit("stat:damage_rate", None, Comparator::Gte, 30.0),
            ],
        ),
        &[&[2, 2, 2]],
    );
    let new = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let old = ReferenceSolver::new(&q, &pool, &refs, &st).unwrap();
    let combo = &new.combinations_page(None, 5).unwrap().combinations[0];
    let big = combo
        .profiles
        .iter()
        .max_by_key(|p| p.variants.count)
        .unwrap();
    // Group boundaries, read from the listing itself.
    let mut boundaries = vec![];
    let mut previous: Option<Vec<u32>> = None;
    let mut offset = 0usize;
    loop {
        let w = new.variants_window(&big.key, offset, 50).unwrap();
        if w.solutions.is_empty() {
            break;
        }
        for (i, s) in w.solutions.iter().enumerate() {
            let ranks = ranks_desc(&s.loadout);
            if previous.as_ref().is_some_and(|p| *p != ranks) {
                boundaries.push(offset + i);
            }
            previous = Some(ranks);
        }
        offset += w.solutions.len();
    }
    assert_eq!(offset, 4050);
    assert!(boundaries.len() >= 2, "{boundaries:?}");
    let mut asks: Vec<(usize, usize)> = vec![];
    for b in &boundaries {
        asks.push((b.saturating_sub(3), 6));
        asks.push((*b, 1));
        asks.push((b.saturating_sub(1), 2));
    }
    asks.push((
        boundaries[0].saturating_sub(2),
        boundaries[1] - boundaries[0] + 4,
    ));
    asks.retain(|(_, limit)| *limit <= 50);
    for (offset, limit) in asks {
        let a = new.variants_window(&big.key, offset, limit).unwrap();
        let b = old.variants_window(&big.key, offset, limit).unwrap();
        assert_eq!(a.total, b.total);
        assert_eq!(
            serde_json::to_value(&a.solutions).unwrap(),
            serde_json::to_value(&b.solutions).unwrap(),
            "window {offset}+{limit}"
        );
    }
    // A whole small profile, six at a time, is M8's whole listing.
    let small = combo
        .profiles
        .iter()
        .min_by_key(|p| p.variants.count)
        .unwrap();
    let (mut a, mut b) = (vec![], vec![]);
    while (a.len() as u64) < small.variants.count {
        let w = new.variants_window(&small.key, a.len(), 6).unwrap();
        a.extend(
            w.solutions
                .into_iter()
                .map(|s| serde_json::to_string(&s.loadout).unwrap()),
        );
    }
    while (b.len() as u64) < small.variants.count {
        let w = old.variants_window(&small.key, b.len(), 6).unwrap();
        b.extend(
            w.solutions
                .into_iter()
                .map(|s| serde_json::to_string(&s.loadout).unwrap()),
        );
    }
    assert_eq!(a, b);
}

#[test]
fn cursors_are_the_canonical_first_loadouts_of_the_next_combinations() {
    // From the exhaustive flat listing (canonical order, an oracle independent of any grouping):
    // the first satisfying loadout of every structure. The ranking's cursors, page by page with one
    // combination each, are exactly those, in the listing order.
    let definitions = synthetic();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 10.0),
            crit("stat:physical_attack", None, Comparator::Gte, 600.0),
        ],
    );
    let new = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let old = new.reference().unwrap();
    let mut firsts: std::collections::BTreeMap<String, ManualEquipmentLoadout> = Default::default();
    let mut cursor = None;
    loop {
        let page = old.page(cursor.as_ref(), 500, 100_000_000).unwrap();
        for s in page.solutions {
            let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
            for (_, sel) in s.loadout.slots() {
                *counts.entry(sel.unwrap().set_id.0.clone()).or_default() += 1;
            }
            firsts.entry(format!("{counts:?}")).or_insert(s.loadout);
        }
        match page.next_cursor {
            Some(n) => cursor = Some(n),
            None => break,
        }
    }
    let mut cursors = vec![];
    let mut structures = vec![];
    let mut cursor: Option<ManualEquipmentLoadout> = None;
    loop {
        let page = new.combinations_page(cursor.as_ref(), 1).unwrap();
        for c in &page.combinations {
            let counts: std::collections::BTreeMap<String, usize> = c
                .sets
                .iter()
                .map(|s| (s.set_id.0.clone(), s.pieces))
                .collect();
            structures.push(format!("{counts:?}"));
        }
        match page.next_cursor {
            Some(n) => {
                cursors.push(serde_json::to_string(&n).unwrap());
                cursor = Some(n);
            }
            None => break,
        }
    }
    assert_eq!(
        structures.len(),
        firsts.len(),
        "every structure exactly once"
    );
    // the cursor that opens combination k+1 is that structure's canonical first loadout
    for (structure, cursor) in structures.iter().skip(1).zip(&cursors) {
        assert_eq!(
            *cursor,
            serde_json::to_string(&firsts[structure]).unwrap(),
            "{structure}"
        );
    }
}
