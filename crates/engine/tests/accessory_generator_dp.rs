//! M9 state aggregation: what the pair-unit solver does and, above all, what it does not do.
//! Variants are counted by multiplicity and unranked by skipping branches (never enumerated); a
//! bonus-only criterion needs a smaller state than a piece-fed one; work is states, not loadouts;
//! a late page costs what the first one does.
mod accessory_support;
use accessory_support::*;
use domain::*;
use engine::accessory_generator::*;
use engine::equipment_generator::CriterionClass;
use engine::semantic_filter::{Comparator::*, Criterion, MatchMode};

fn n(stat: &str, c: engine::semantic_filter::Comparator, v: f64) -> Criterion {
    crit(stat, None, c, v)
}

/// One set with three stages and TWO pieces in every slot: six candidates per slot, 36 physical
/// pairs per unit and 36^4 = 1,679,616 physical loadouts in one structure. Pair bonuses at every
/// stage, so the stage of each pair bonus is the stage of its lowest piece.
fn wide() -> AccessorySetDefinition {
    let mut s = set("wide", &["BASE", "R1", "R2"], 1);
    s.second_pieces = (0..8).collect();
    for stage in 0..3 {
        for family in 0..4 {
            s.pairs.push(pair_at(
                family,
                stage,
                vec![action(
                    "stat:attack",
                    PCT,
                    10.0 + 5.0 * stage as f64 + family as f64,
                )],
            ));
        }
        s.fulls.push(full_at(
            stage,
            vec![action("stat:attack", PCT, 2.0 + stage as f64)],
        ));
    }
    s.build()
}

#[test]
fn counting_and_unranking_do_not_enumerate_variants() {
    let defs = vec![wide()];
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 0.0)]);
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    assert_eq!(solver.search_space(), 6f64.powi(8));
    let page = solver.combinations_page(None, 5).unwrap();
    assert_eq!(page.combinations.len(), 1);
    let combination = &page.combinations[0];
    // 36 physical pairs in each of the four units: every loadout is a variant of this structure.
    assert_eq!(combination.variant_count, 36u64.pow(4));
    assert_eq!(
        combination
            .profiles
            .iter()
            .map(|p| p.variants.count)
            .sum::<u64>(),
        36u64.pow(4)
    );
    // The work is states: nowhere near the 1.7 million variants nor the 36 members per unit.
    assert!(page.stats.states_processed < 3_000, "{:?}", page.stats);
    // Windows of the biggest profile cost the same wherever they are.
    let profile = combination
        .profiles
        .iter()
        .max_by_key(|p| p.variants.count)
        .unwrap();
    let total = profile.variants.count as usize;
    assert!(total > 100_000);
    let cost = |offset: usize| {
        let w = solver.variants_window(&profile.key, offset, 6).unwrap();
        assert_eq!(w.total, total as u64);
        assert_eq!(w.solutions.len(), 6);
        w.stats.states_processed
    };
    let (first, middle, last) = (cost(0), cost(total / 2), cost(total - 6));
    assert!(
        first < 2_000 && middle < 2_000 && last < 2_000,
        "{first} {middle} {last}"
    );
    assert_eq!(first, middle);
    assert_eq!(middle, last);
    // The last window ends with the last variant of the listing and nothing follows it.
    let tail = solver.variants_window(&profile.key, total - 1, 6).unwrap();
    assert_eq!(tail.solutions.len(), 1);
    let before = solver.variants_window(&profile.key, total - 6, 6).unwrap();
    assert_eq!(
        loadout_key(&tail.solutions[0].loadout),
        loadout_key(&before.solutions[5].loadout)
    );
    assert!(
        solver
            .variants_window(&profile.key, total, 6)
            .unwrap()
            .solutions
            .is_empty()
    );
    // Sampled windows in the listing order: strictly increasing, whichever the page.
    let mut seen = vec![];
    for offset in [0, 7, total / 3, total / 2 + 1, total - 12] {
        let w = solver.variants_window(&profile.key, offset, 6).unwrap();
        for pair in w.solutions.windows(2) {
            assert_eq!(
                solver
                    .compare_variants(&pair[0].loadout, &pair[1].loadout)
                    .unwrap(),
                std::cmp::Ordering::Less
            );
        }
        seen.push(w.solutions[0].loadout.clone());
    }
    for pair in seen.windows(2) {
        assert_eq!(
            solver.compare_variants(&pair[0], &pair[1]).unwrap(),
            std::cmp::Ordering::Less
        );
    }
}

#[test]
fn the_unit_tables_fold_physical_pairs_into_classes() {
    let defs = real_definitions();
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    // Under the set bonuses the pieces do not take part: Izanami's (BASE, R1) and (R1, BASE) fold.
    let bonus = query(MatchMode::All, vec![n("stat:attack", Gte, 0.0)]);
    let solver = AccessorySolver::new(&bonus, &pool, &refs, &stats).unwrap();
    // Guren 1 + Izanami 4 + Radiance 1 + Senju 1 physical active pairs per unit; the classes are
    // Guren, Radiance, Senju and Izanami's three (BASE-BASE, BASE-R1 either way, R1-R1).
    assert_eq!(solver.unit_sizes(), [(7, 6); 4]);
    // A criterion fed by the Force pieces tells the two orders of (BASE, R1) apart in that unit.
    let force = total(query(MatchMode::All, vec![n("stat:force", Gte, 0.0)]));
    let solver = AccessorySolver::new(&force, &pool, &refs, &stats).unwrap();
    assert_eq!(solver.unit_sizes(), [(7, 7), (7, 6), (7, 6), (7, 6)]);
}

#[test]
fn bonus_only_needs_fewer_states_than_a_piece_fed_criterion() {
    let defs = scale_sets(8);
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let states = |q: &AccessoryGeneratorQuery| {
        let solver = AccessorySolver::new(q, &pool, &refs, &stats).unwrap();
        let page = solver.combinations_page(None, 1).unwrap();
        (
            page.stats.states_processed,
            solver.criterion_classes().to_vec(),
        )
    };
    // The same stat, agility: under the set bonuses only the bonuses feed it, under the total the
    // pieces of the Agility pair do too.
    let bonus = query(MatchMode::All, vec![n("stat:agility", Gte, 1000.0)]);
    let (bonus_states, bonus_class) = states(&bonus);
    let (total_states, total_class) = states(&total(bonus));
    assert_eq!(bonus_class, [CriterionClass::BonusOnly]);
    assert_eq!(total_class, [CriterionClass::Hybrid]);
    assert!(
        bonus_states < total_states,
        "{bonus_states} states for the bonuses, {total_states} for the total"
    );
}

#[test]
fn the_work_grows_with_states_and_not_with_physical_loadouts() {
    let defs = scale_sets(16);
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(
        MatchMode::All,
        vec![n("stat:attack", Gte, 80.0), n("stat:hp", Gte, 20.0)],
    );
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let page = solver.combinations_page(None, 5).unwrap();
    assert!(page.order_complete && !page.combinations.is_empty());
    let space = solver.search_space();
    assert!(space > 1e10, "{space}");
    assert!(
        (page.stats.states_processed as f64) < space / 1e6,
        "{:?}",
        page.stats
    );
    // A repeated request gives the same answer and the same work (stateless, deterministic).
    let again = solver.combinations_page(None, 5).unwrap();
    assert_eq!(again.stats.states_processed, page.stats.states_processed);
    assert_eq!(
        again
            .combinations
            .iter()
            .map(|c| c.variant_count)
            .collect::<Vec<_>>(),
        page.combinations
            .iter()
            .map(|c| c.variant_count)
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_full_set_only_criterion_finds_only_one_set_structures() {
    let defs = scale_sets(10);
    let pool = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    // Only the full sets add final damage reduction: only [X, X, X, X] can reach it.
    let q = query(
        MatchMode::All,
        vec![n("stat:final_damage_reduction", Gte, 1.0)],
    );
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let (listing, _, complete) = production_listing(&solver, 50).unwrap();
    assert!(complete);
    assert_eq!(listing.len(), 10, "one structure per set");
    for c in &listing {
        let first = &c.sets[0].set_id;
        assert!(c.sets.iter().all(|s| &s.set_id == first));
        assert!(c.profiles.iter().all(|p| p.key.full_set.is_some()));
    }
}

#[test]
fn the_unit_solver_uses_the_pool_it_was_given() {
    // Doubling or reordering the pool changes nothing; a smaller pool is a smaller answer.
    let defs = scale_sets(6);
    let all = pool_of(&defs);
    let stats = stats();
    let refs = refs_of(&defs);
    let q = query(MatchMode::All, vec![n("stat:attack", Gte, 30.0)]);
    let listing = |pool: &[AccessorySelection]| {
        let solver = AccessorySolver::new(&q, pool, &refs, &stats).unwrap();
        production_listing(&solver, 50)
            .unwrap()
            .0
            .iter()
            .map(|c| (c.sets.clone(), c.variant_count))
            .collect::<Vec<_>>()
    };
    let base = listing(&all);
    let mut doubled = all.clone();
    doubled.extend(all.iter().rev().cloned());
    assert_eq!(listing(&doubled), base);
    let fewer: Vec<_> = all
        .iter()
        .filter(|s| !s.set_id.0.ends_with("set000"))
        .cloned()
        .collect();
    assert!(listing(&fewer).len() < base.len());
}
