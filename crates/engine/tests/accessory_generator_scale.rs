//! M9 scale harness: synthetic Accessory catalogues of tens of sets (NOT part of the pack).
//!
//! The default run checks one mid-size catalogue; the ignored measurements print the tables of the
//! M9 report (release): `cargo test --release -p engine --test accessory_generator_scale
//! scale_table -- --ignored --nocapture`.
mod accessory_support;
use accessory_support::*;
use domain::*;
use engine::accessory_generator::*;
use engine::semantic_filter::{Comparator::*, MatchMode};
use std::time::Instant;

fn n(
    stat: &str,
    c: engine::semantic_filter::Comparator,
    v: f64,
) -> engine::semantic_filter::Criterion {
    crit(stat, None, c, v)
}

/// A measured case.
struct Row {
    label: String,
    combinations: usize,
    more: bool,
    profiles: usize,
    variants: u64,
    states: u64,
    transitions: u64,
    pruned: u64,
    complete: bool,
    page1_ms: f64,
    page2_ms: f64,
    window_ms: [f64; 3],
}

fn measure(label: &str, q: &AccessoryGeneratorQuery, defs: &[AccessorySetDefinition]) -> Row {
    let stats = stats();
    let refs = refs_of(defs);
    let pool = pool_of(defs);
    let solver = AccessorySolver::new(q, &pool, &refs, &stats).unwrap();
    let t = Instant::now();
    let first = solver.combinations_page(None, 5).unwrap();
    let page1_ms = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    let second = solver
        .combinations_page(first.next_cursor.as_ref(), 5)
        .unwrap();
    let page2_ms = t.elapsed().as_secs_f64() * 1e3;
    let all: Vec<_> = first
        .combinations
        .iter()
        .chain(&second.combinations)
        .collect();
    let profiles = all.iter().map(|c| c.profiles.len()).sum();
    let variants = all.iter().map(|c| c.variant_count).sum();
    // Windows of the biggest profile: first, middle and last.
    let mut window_ms = [0.0; 3];
    if let Some(biggest) = all
        .iter()
        .flat_map(|c| &c.profiles)
        .max_by_key(|p| p.variants.count)
    {
        let total = biggest.variants.count as usize;
        for (i, offset) in [0, total / 2, total.saturating_sub(6)]
            .into_iter()
            .enumerate()
        {
            let t = Instant::now();
            solver.variants_window(&biggest.key, offset, 6).unwrap();
            window_ms[i] = t.elapsed().as_secs_f64() * 1e3;
        }
    }
    Row {
        label: label.to_string(),
        combinations: all.len(),
        more: second.next_cursor.is_some(),
        profiles,
        variants,
        states: first.stats.states_processed,
        transitions: first.stats.transitions_considered,
        pruned: first.stats.states_pruned,
        complete: first.order_complete,
        page1_ms,
        page2_ms,
        window_ms,
    }
}

fn print(rows: &[Row]) {
    println!(
        "| case | combinations | profiles | variants | states | transitions | pruned | complete | page 1 ms | page 2 ms | variants first / middle / last ms |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    for r in rows {
        println!(
            "| {} | {}{} | {} | {} | {} | {} | {} | {} | {:.1} | {:.1} | {:.2} / {:.2} / {:.2} |",
            r.label,
            r.combinations,
            if r.more { "+" } else { "" },
            r.profiles,
            r.variants,
            r.states,
            r.transitions,
            r.pruned,
            if r.complete { "yes" } else { "NO" },
            r.page1_ms,
            r.page2_ms,
            r.window_ms[0],
            r.window_ms[1],
            r.window_ms[2]
        );
    }
}

/// The highest threshold of the list that leaves at least `want` combinations.
fn selective(
    defs: &[AccessorySetDefinition],
    want: usize,
    thresholds: &[f64],
    build: impl Fn(f64) -> AccessoryGeneratorQuery,
) -> AccessoryGeneratorQuery {
    let stats = stats();
    let refs = refs_of(defs);
    let pool = pool_of(defs);
    for t in thresholds {
        let q = build(*t);
        let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
        let page = solver.combinations_page(None, want).unwrap();
        if page.combinations.len() >= want {
            return q;
        }
    }
    build(*thresholds.last().unwrap())
}

#[test]
fn a_mid_size_synthetic_catalogue_is_answered_exactly_and_quickly() {
    let defs = scale_sets(12);
    let stats = stats();
    let refs = refs_of(&defs);
    let pool = pool_of(&defs);
    let q = query(
        MatchMode::All,
        vec![n("stat:attack", Gte, 70.0), n("stat:hp", Gte, 20.0)],
    );
    let solver = AccessorySolver::new(&q, &pool, &refs, &stats).unwrap();
    let space = solver.search_space();
    assert!(space > 1e9, "12 sets: {space} physical loadouts");
    let page = solver.combinations_page(None, 5).unwrap();
    assert!(page.order_complete && !page.combinations.is_empty());
    // The work is states, not loadouts: far below the physical space.
    assert!(
        (page.stats.states_processed as f64) < space / 1e3,
        "{} states for {space} loadouts",
        page.stats.states_processed
    );
    // The variants of a profile are counted by multiplicity: the window totals agree.
    for c in &page.combinations {
        for p in &c.profiles {
            let window = solver.variants_window(&p.key, 0, 6).unwrap();
            assert_eq!(window.total, p.variants.count);
        }
    }
}

#[test]
#[ignore = "measurement: run in release with --nocapture"]
fn scale_table() {
    let mut rows = vec![];
    for k in [10usize, 20, 30, 40, 60] {
        let defs = scale_sets(k);
        let pool_cells = pool_of(&defs).len() / 8;
        println!(
            "\n### {k} sets ({pool_cells} cells per slot, {:.2e} physical loadouts)",
            {
                let stats = stats();
                let refs = refs_of(&defs);
                AccessorySolver::new(
                    &query(MatchMode::All, vec![n("stat:attack", Gte, 0.0)]),
                    &pool_of(&defs),
                    &refs,
                    &stats,
                )
                .unwrap()
                .search_space()
            }
        );
        rows.clear();
        let bonus = selective(&defs, 5, &[160.0, 140.0, 120.0, 100.0, 80.0, 60.0], |t| {
            query(
                MatchMode::All,
                vec![n("stat:attack", Gte, t), n("stat:hp", Gte, 20.0)],
            )
        });
        rows.push(measure("bonus-only selective", &bonus, &defs));
        let mut every = bonus.clone();
        every.relevance = Relevance::EverySetContributes;
        rows.push(measure("bonus-only, every set contributes", &every, &defs));
        let total_q = selective(
            &defs,
            5,
            &[400_000.0, 300_000.0, 200_000.0, 150_000.0],
            |t| {
                total(query(
                    MatchMode::All,
                    vec![n("stat:force", Gte, t / 100.0), n("stat:attack", Gte, 60.0)],
                ))
            },
        );
        rows.push(measure("total, direct piece + bonus", &total_q, &defs));
        let hybrid_q = selective(
            &defs,
            5,
            &[120_000.0, 100_000.0, 80_000.0, 60_000.0, 40_000.0, 20_000.0],
            |t| total(query(MatchMode::All, vec![n("stat:agility", Gte, t)])),
        );
        rows.push(measure("total, hybrid (agility)", &hybrid_q, &defs));
        let mut hybrid_every = hybrid_q.clone();
        hybrid_every.relevance = Relevance::EverySetContributes;
        rows.push(measure(
            "total, hybrid, every set contributes",
            &hybrid_every,
            &defs,
        ));
        let full = query(
            MatchMode::All,
            vec![n("stat:final_damage_reduction", Gte, 6.0)],
        );
        rows.push(measure(
            "full set only (final damage reduction)",
            &full,
            &defs,
        ));
        rows.push(measure(
            "moderately open (attack >= 40)",
            &query(MatchMode::All, vec![n("stat:attack", Gte, 40.0)]),
            &defs,
        ));
        rows.push(measure(
            "deliberately lax (attack >= 0)",
            &query(MatchMode::All, vec![n("stat:attack", Gte, 0.0)]),
            &defs,
        ));
        print(&rows);
    }
}

#[test]
#[ignore = "measurement: run in release with --nocapture"]
fn scale_dominance_and_windows_do_not_grow_with_the_catalogue() {
    for k in [10usize, 40] {
        let defs = scale_sets(k);
        let q = query(
            MatchMode::All,
            vec![n("stat:attack", Gte, 100.0), n("stat:hp", Gte, 20.0)],
        );
        let r = measure(&format!("{k} sets"), &q, &defs);
        println!(
            "{k} sets: first / middle / last window {:.2} / {:.2} / {:.2} ms",
            r.window_ms[0], r.window_ms[1], r.window_ms[2]
        );
    }
}
