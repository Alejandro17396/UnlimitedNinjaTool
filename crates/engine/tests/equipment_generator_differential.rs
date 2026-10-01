//! M8.1 differential suite: the state-aggregation solver (production) against the frozen M8
//! placement-first solver (`equipment_generator_reference`, the oracle) over the same query, pool
//! and composition filter. They must agree on everything observable: Structural Combination keys
//! and order, Stage Profile keys and order, totals, active bonuses, variant counts, representatives,
//! `has_tradeoffs`, `representative_is_dominant`, Concrete Variant order, arbitrary windows, cursors
//! and structured errors. A discrepancy is investigated, never resolved by trusting the new solver.
//!
//! **Size.** The default run is a representative subset that is reasonable in a debug build (the
//! M8 oracle is slow). The whole corpus runs with `M81_DIFF_EXTENDED=1`, meant for release:
//! `M81_DIFF_EXTENDED=1 cargo test --release -p engine --test equipment_generator_differential
//! -- --include-ignored` (the pseudo-random extended run, 3 seeds x 120 cases, is `#[ignore]`d).
mod support;
use domain::*;
use engine::equipment_generator::*;
use engine::equipment_generator_reference::ReferenceSolver;
use engine::equipment_pool::catalogue_pool;
use engine::semantic_filter::{Comparator, MatchMode};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use support::*;

/// The whole corpus instead of the representative subset.
fn extended() -> bool {
    std::env::var_os("M81_DIFF_EXTENDED").is_some()
}
fn j<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap()
}
/// The first place two JSON values differ, for a readable failure.
fn difference(path: &str, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for key in x.keys().chain(y.keys()) {
                let (l, r) = (x.get(key), y.get(key));
                match (l, r) {
                    (Some(l), Some(r)) => {
                        if let Some(found) = difference(&format!("{path}.{key}"), l, r) {
                            return Some(found);
                        }
                    }
                    _ => return Some(format!("{path}.{key}: only on one side ({l:?} / {r:?})")),
                }
            }
            None
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                return Some(format!("{path}: {} items against {}", x.len(), y.len()));
            }
            x.iter()
                .zip(y)
                .enumerate()
                .find_map(|(i, (l, r))| difference(&format!("{path}[{i}]"), l, r))
        }
        _ if a == b => None,
        _ => Some(format!("{path}: {a} against {b}")),
    }
}
fn same(label: &str, what: &str, new: &Value, reference: &Value) {
    if let Some(found) = difference("", new, reference) {
        panic!("{label}: {what} differ (new against M8): {found}");
    }
}

#[derive(Clone)]
struct Opts {
    /// Page sizes of combinations compared (each repeats the ranking walk of the reference).
    page_limits: Vec<usize>,
    /// Profiles whose variant windows are compared (spread over the list).
    profiles: usize,
    /// Profiles whose whole variant listing is compared page by page.
    full_listing_up_to: u64,
    /// Compare against the exhaustive flat `page()` when the space is at most this.
    flat_up_to: f64,
}
impl Default for Opts {
    fn default() -> Self {
        Self {
            page_limits: vec![50],
            profiles: 3,
            full_listing_up_to: 150,
            flat_up_to: 150_000.0,
        }
    }
}
impl Opts {
    /// Also cuts the combinations into small pages to compare every cursor (each page repeats the
    /// reference's ranking walk, so only for queries with few combinations).
    fn paged() -> Self {
        Self {
            page_limits: vec![4, 50],
            ..Self::default()
        }
    }
}
#[derive(Default, Debug, Clone, Copy)]
pub struct Seen {
    pub combinations: usize,
    pub profiles: usize,
    pub variants: u64,
    pub errors: usize,
}

type Pages = (
    Vec<GeneratedCombination>,
    Vec<Option<ManualEquipmentLoadout>>,
    bool,
);
fn pages_new(solver: &EquipmentSolver<'_>, limit: usize) -> Result<Pages, GeneratorError> {
    let (mut found, mut cursors, mut complete) = (vec![], vec![], true);
    let mut cursor = None;
    loop {
        let page = solver.combinations_page(cursor.as_ref(), limit)?;
        complete &= page.order_complete;
        found.extend(page.combinations);
        cursors.push(page.next_cursor.clone());
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return Ok((found, cursors, complete)),
        }
    }
}
fn pages_reference(solver: &ReferenceSolver<'_>, limit: usize) -> Result<Pages, GeneratorError> {
    let (mut found, mut cursors, mut complete) = (vec![], vec![], true);
    let mut cursor = None;
    loop {
        let page = solver.combinations_page(cursor.as_ref(), limit)?;
        complete &= page.order_complete;
        found.extend(page.combinations);
        cursors.push(page.next_cursor.clone());
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return Ok((found, cursors, complete)),
        }
    }
}
fn loadout_keys(loadouts: &[GeneratedLoadout]) -> Vec<Value> {
    loadouts.iter().map(|l| j(&l.loadout)).collect()
}

/// Runs the whole comparison of one case.
fn differential(
    label: &str,
    q: &GeneratorQuery,
    pool: &[EquipmentSelection],
    refs: &[&EquipmentSetDefinition],
    st: &StatCatalogue,
    opts: &Opts,
) -> Seen {
    let mut seen = Seen::default();
    let clock = std::time::Instant::now();
    let lap = |what: &str| {
        if std::env::var_os("DIFF_TIMING").is_some() {
            eprintln!("  [{label}] {what}: {:?}", clock.elapsed());
        }
    };
    let new = EquipmentSolver::new(q, pool, refs, st);
    let old = ReferenceSolver::new(q, pool, refs, st);
    let (new, old) = match (new, old) {
        (Ok(n), Ok(o)) => (n, o),
        (Err(a), Err(b)) => {
            assert_eq!(a, b, "{label}: construction errors differ");
            seen.errors += 1;
            return seen;
        }
        (Err(e), Ok(_)) => panic!("{label}: only the new solver refuses the input: {e}"),
        (Ok(_), Err(e)) => panic!("{label}: only M8 refuses the input: {e}"),
    };
    assert_eq!(new.pool_size(), old.pool_size(), "{label}: pool size");
    assert_eq!(new.set_count(), old.set_count(), "{label}: set count");
    assert_eq!(new.search_space(), old.search_space(), "{label}: space");

    // Combinations, page by page, with their cursors.
    let mut everything: Option<Pages> = None;
    for limit in &opts.page_limits {
        let (n, o) = (pages_new(&new, *limit), pages_reference(&old, *limit));
        match (n, o) {
            (Err(a), Err(b)) => {
                assert_eq!(a, b, "{label}: errors differ");
                seen.errors += 1;
                return seen;
            }
            (Err(e), Ok(_)) => panic!("{label}: only the new solver fails: {e}"),
            (Ok(_), Err(e)) => panic!("{label}: only M8 fails: {e}"),
            (Ok(n), Ok(o)) => {
                same(
                    label,
                    &format!("combinations (pages of {limit})"),
                    &j(&n.0),
                    &j(&o.0),
                );
                same(
                    label,
                    &format!("cursors (pages of {limit})"),
                    &j(&n.1),
                    &j(&o.1),
                );
                assert_eq!(n.2, o.2, "{label}: order_complete");
                if everything.is_none() || *limit >= 50 {
                    everything = Some(n);
                }
            }
        }
    }
    lap("combination pages");
    let (combinations, _, _) = everything.expect("at least one page size");
    seen.combinations = combinations.len();
    let profiles: Vec<&GeneratedProfile> = combinations.iter().flat_map(|c| &c.profiles).collect();
    seen.profiles = profiles.len();
    seen.variants = combinations.iter().map(|c| c.variant_count).sum();

    // Variant windows of a spread of profiles, including the first, the last and the biggest.
    let mut chosen: BTreeSet<usize> = BTreeSet::new();
    if !profiles.is_empty() {
        chosen.insert(0);
        chosen.insert(profiles.len() - 1);
        chosen.insert(
            (0..profiles.len())
                .max_by_key(|i| profiles[*i].variants.count)
                .unwrap(),
        );
        let step = (profiles.len() / opts.profiles.max(1)).max(1);
        chosen.extend((0..profiles.len()).step_by(step).take(opts.profiles));
    }
    for index in chosen {
        let profile = profiles[index];
        let total = profile.variants.count;
        let asks: Vec<(usize, usize)> = {
            let t = total as usize;
            vec![
                (0, 6),
                (t / 2, 7),
                (t.saturating_sub(1), 6),
                (1, 50),
                (t + 3, 6),
            ]
        };
        for (offset, limit) in asks {
            let n = new.variants_window(&profile.key, offset, limit).unwrap();
            let o = old.variants_window(&profile.key, offset, limit).unwrap();
            let what = format!("window {offset}+{limit} of profile {index}");
            assert_eq!(n.total, o.total, "{label}: {what}: total");
            assert_eq!(n.complete, o.complete, "{label}: {what}: complete");
            assert_eq!(
                n.total, total,
                "{label}: {what}: total against the profile's count"
            );
            same(label, &what, &j(&n.solutions), &j(&o.solutions));
        }
        // The whole listing, page by page, when the profile is small enough.
        if total <= opts.full_listing_up_to {
            let (mut n_all, mut o_all) = (vec![], vec![]);
            while (n_all.len() as u64) < total {
                let n = new.variants_window(&profile.key, n_all.len(), 7).unwrap();
                assert!(!n.solutions.is_empty(), "{label}: a window came back empty");
                n_all.extend(n.solutions);
            }
            while (o_all.len() as u64) < total {
                let o = old.variants_window(&profile.key, o_all.len(), 7).unwrap();
                assert!(
                    !o.solutions.is_empty(),
                    "{label}: M8 window came back empty"
                );
                o_all.extend(o.solutions);
            }
            same(
                label,
                "whole listing",
                &j(&loadout_keys(&n_all)),
                &j(&loadout_keys(&o_all)),
            );
        }
    }

    lap("windows");
    // The exhaustive flat search is an oracle independent of the grouping: every variant of every
    // profile is one of its loadouts and none is missing.
    if new.search_space() <= opts.flat_up_to {
        let mut flat: Vec<ManualEquipmentLoadout> = vec![];
        let mut cursor = None;
        loop {
            let page = old.page(cursor.as_ref(), 500, 100_000_000).unwrap();
            flat.extend(page.solutions.into_iter().map(|s| s.loadout));
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        assert_eq!(
            flat.len() as u64,
            seen.variants,
            "{label}: variants against the flat search"
        );
        if flat.len() <= 20_000 {
            let flat_keys: BTreeSet<String> = flat.iter().map(|l| j(l).to_string()).collect();
            let mut union: BTreeSet<String> = BTreeSet::new();
            for profile in &profiles {
                let mut got = 0usize;
                while (got as u64) < profile.variants.count {
                    let w = new.variants_window(&profile.key, got, 50).unwrap();
                    assert!(!w.solutions.is_empty());
                    got += w.solutions.len();
                    for s in w.solutions {
                        assert!(
                            union.insert(j(&s.loadout).to_string()),
                            "{label}: a variant listed twice"
                        );
                    }
                }
            }
            assert_eq!(
                union, flat_keys,
                "{label}: union of variants against the flat search"
            );
        }
        lap("flat search and union");
        // Totals, profile identity and listing order of loadouts, read one at a time.
        let sample: Vec<&ManualEquipmentLoadout> = flat.iter().take(25).collect();
        for l in &sample {
            let (a, b) = (new.fast_totals(l).unwrap(), old.fast_totals(l).unwrap());
            assert_eq!(a.len(), b.len());
            for (x, y) in a.iter().zip(&b) {
                match (x, y) {
                    (None, None) => {}
                    (Some(x), Some(y)) => assert!(
                        (x - y).abs() <= 1e-9 * (1.0 + x.abs()),
                        "{label}: fast total {x} against {y}"
                    ),
                    _ => panic!("{label}: touched mask differs"),
                }
            }
            same(
                label,
                "profile_of",
                &j(&new.profile_of(l).unwrap()),
                &j(&old.profile_of(l).unwrap()),
            );
        }
        for pair in sample.windows(2) {
            assert_eq!(
                new.compare_variants(pair[0], pair[1]).unwrap(),
                old.compare_variants(pair[0], pair[1]).unwrap(),
                "{label}: compare_variants"
            );
        }
    }
    seen
}

// -- Corpus: the real catalogue 0.6.0 ------------------------------------------------------------

#[test]
fn real_catalogue_agrees_with_m8() {
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    // Each page of the M8 reference repeats its whole ranking walk, so only the first query is also
    // cut into small pages (to compare the cursors).
    let opts = Opts {
        page_limits: vec![50],
        profiles: 2,
        full_listing_up_to: 0,
        flat_up_to: 0.0,
    };
    let paged = Opts {
        page_limits: vec![3, 50],
        ..opts.clone()
    };
    let cases: Vec<(&str, GeneratorQuery)> = vec![
        (
            "Attack >= 40 and Damage rate >= 30",
            query(
                MatchMode::All,
                vec![
                    crit("stat:attack", None, Comparator::Gte, 40.0),
                    crit("stat:damage_rate", None, Comparator::Gte, 30.0),
                ],
            ),
        ),
        (
            "same, only 2 + 2 + 2",
            with_compositions(
                query(
                    MatchMode::All,
                    vec![
                        crit("stat:attack", None, Comparator::Gte, 40.0),
                        crit("stat:damage_rate", None, Comparator::Gte, 30.0),
                    ],
                ),
                &[&[2, 2, 2]],
            ),
        ),
        (
            "Attack >= 50",
            query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Gte, 50.0)],
            ),
        ),
        (
            "Damage rate (Yin-Yang has -30 at 4 pieces) <= 10, Attack >= 20",
            query(
                MatchMode::All,
                vec![
                    crit("stat:damage_rate", None, Comparator::Lte, 10.0),
                    crit("stat:attack", None, Comparator::Gte, 20.0),
                ],
            ),
        ),
        (
            "Damage rate = 0 OR Attack > 49",
            query(
                MatchMode::Any,
                vec![
                    crit("stat:damage_rate", None, Comparator::Eq, 0.0),
                    crit("stat:attack", None, Comparator::Gt, 49.0),
                ],
            ),
        ),
        (
            "Power >= 12500 (piece stat and bonus: hybrid)",
            with_compositions(
                query(
                    MatchMode::All,
                    vec![crit("stat:power", None, Comparator::Gte, 12_500.0)],
                ),
                &[&[4, 2]],
            ),
        ),
        (
            "Agility >= 60000 and Attack >= 40 (bonus only, flat and percentage)",
            query(
                MatchMode::All,
                vec![
                    crit("stat:agility", None, Comparator::Gte, 60_000.0),
                    crit("stat:attack", None, Comparator::Gte, 40.0),
                ],
            ),
        ),
    ];
    for (index, (name, q)) in cases.into_iter().enumerate() {
        if !extended() && !matches!(index, 1 | 3) {
            continue;
        }
        let seen = differential(
            name,
            &q,
            &pool,
            &refs,
            &st,
            if index == 1 { &paged } else { &opts },
        );
        eprintln!("{name}: {seen:?}");
    }
}

#[test]
fn real_catalogue_direct_piece_criteria_agree_with_m8() {
    let definitions = real_definitions();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let opts = Opts {
        page_limits: vec![50],
        profiles: 3,
        full_listing_up_to: 0,
        flat_up_to: 0.0,
    };
    // Piece stats the query reads split profiles; both solvers must split them the same way.
    let cases: Vec<(&str, GeneratorQuery)> = vec![
        (
            "Physical defense >= 0 and Attack >= 40",
            with_compositions(
                query(
                    MatchMode::All,
                    vec![
                        crit("stat:attack", None, Comparator::Gte, 40.0),
                        crit("stat:physical_defense", None, Comparator::Gte, 0.0),
                    ],
                ),
                &[&[2, 2, 2]],
            ),
        ),
        (
            "Physical attack >= 150000 and Attack >= 40",
            with_compositions(
                query(
                    MatchMode::All,
                    vec![
                        crit("stat:attack", None, Comparator::Gte, 40.0),
                        crit("stat:physical_attack", None, Comparator::Gte, 150_000.0),
                    ],
                ),
                &[&[3, 3], &[2, 2, 2]],
            ),
        ),
    ];
    for (index, (name, q)) in cases.into_iter().enumerate() {
        if !extended() && index > 0 {
            continue;
        }
        let seen = differential(name, &q, &pool, &refs, &st, &opts);
        eprintln!("{name}: {seen:?}");
    }
}

// -- Corpus: the synthetic sets of the M8 suite --------------------------------------------------

#[test]
fn synthetic_sets_agree_with_m8_on_every_comparator_and_mode() {
    let definitions = synthetic();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let attack = |c, v| crit("stat:attack", None, c, v);
    let cases: Vec<(&str, GeneratorQuery)> = vec![
        (
            ">=",
            query(MatchMode::All, vec![attack(Comparator::Gte, 20.0)]),
        ),
        (
            ">",
            query(MatchMode::All, vec![attack(Comparator::Gt, 20.0)]),
        ),
        (
            "<=",
            query(MatchMode::All, vec![attack(Comparator::Lte, 8.0)]),
        ),
        (
            "<",
            query(MatchMode::All, vec![attack(Comparator::Lt, 8.0)]),
        ),
        (
            "=",
            query(MatchMode::All, vec![attack(Comparator::Eq, 20.0)]),
        ),
        (
            "attack and hp flat, ALL",
            query(
                MatchMode::All,
                vec![
                    attack(Comparator::Gte, 10.0),
                    crit("stat:hp", Some(FLAT), Comparator::Gte, 1000.0),
                ],
            ),
        ),
        (
            "attack or control resistance, ANY",
            query(
                MatchMode::Any,
                vec![
                    attack(Comparator::Gte, 30.0),
                    crit("stat:control_resistance", None, Comparator::Gte, 40.0),
                ],
            ),
        ),
        (
            "criterion nobody contributes to, ALL",
            query(
                MatchMode::All,
                vec![
                    attack(Comparator::Gte, 5.0),
                    crit("stat:crit_rate", None, Comparator::Lte, 100.0),
                ],
            ),
        ),
        (
            "hybrid: physical attack (piece stats and D's flat bonus)",
            query(
                MatchMode::All,
                vec![
                    attack(Comparator::Gte, 5.0),
                    crit("stat:physical_attack", None, Comparator::Gte, 605.0),
                ],
            ),
        ),
        (
            "direct piece only: physical defense none -> untouched",
            query(
                MatchMode::All,
                vec![crit("stat:physical_defense", None, Comparator::Gte, 0.0)],
            ),
        ),
        (
            "3 + 3 and 2 + 2 + 2 only, attack >= 12",
            with_compositions(
                query(MatchMode::All, vec![attack(Comparator::Gte, 12.0)]),
                &[&[3, 3], &[2, 2, 2]],
            ),
        ),
        (
            "4 + 2 only, several criteria",
            with_compositions(
                query(
                    MatchMode::All,
                    vec![
                        attack(Comparator::Gte, 5.0),
                        crit("stat:control_resistance", None, Comparator::Gte, 10.0),
                    ],
                ),
                &[&[4, 2]],
            ),
        ),
    ];
    for (name, mut q) in cases {
        if !extended() {
            if !matches!(
                name,
                ">" | "="
                    | "attack or control resistance, ANY"
                    | "criterion nobody contributes to, ALL"
                    | "4 + 2 only, several criteria"
                    | "hybrid: physical attack (piece stats and D's flat bonus)"
            ) {
                continue;
            }
            if name.starts_with("hybrid") {
                // the unfiltered hybrid query is the most expensive for the M8 oracle
                q.compositions = vec![vec![3, 3], vec![2, 2, 2]];
            }
        }
        let few = matches!(
            name,
            ">" | "=" | "attack or control resistance, ANY" | "4 + 2 only, several criteria"
        );
        let opts = if few { Opts::paged() } else { Opts::default() };
        let seen = differential(name, &q, &pool, &refs, &st, &opts);
        eprintln!("synthetic {name}: {seen:?}");
    }
}

// -- Corpus: reduced and non-uniform pools -------------------------------------------------------

#[test]
fn reduced_and_non_uniform_pools_agree_with_m8() {
    let definitions = synthetic();
    let refs = refs_of(&definitions);
    let st = stats();
    let full = catalogue_pool(&refs).unwrap();
    let opts = Opts::default();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 10.0)],
    );
    let any_q = query(
        MatchMode::Any,
        vec![
            crit("stat:attack", None, Comparator::Gte, 20.0),
            crit("stat:physical_attack", None, Comparator::Gte, 650.0),
        ],
    );
    let mut rng = Rng(0x00C0_FFEE);
    let mut shapes: Vec<(String, Vec<EquipmentSelection>)> = vec![];
    // Two sets of four pieces, one piece per slot, one stage missing, one slot served by one set.
    shapes.push((
        "only A and B".into(),
        full.iter()
            .filter(|s| ["equipment_set:a", "equipment_set:b"].contains(&s.set_id.0.as_str()))
            .cloned()
            .collect(),
    ));
    shapes.push((
        "A at R1 only".into(),
        full.iter()
            .filter(|s| s.set_id.0 != "equipment_set:a" || s.stage.0 == "R1")
            .cloned()
            .collect(),
    ));
    shapes.push((
        "the belt is only set C's".into(),
        full.iter()
            .filter(|s| !s.piece_id.0.ends_with("_belt") || s.set_id.0 == "equipment_set:c")
            .cloned()
            .collect(),
    ));
    shapes.push(("one piece per slot".into(), {
        let mut seen = BTreeSet::new();
        full.iter()
            .filter(|s| {
                let slot = s.piece_id.0.rsplit('_').next().unwrap().to_string();
                seen.insert(slot)
            })
            .cloned()
            .collect()
    }));
    shapes.push((
        "a doubled and reversed pool".into(),
        full.iter().chain(full.iter()).rev().cloned().collect(),
    ));
    for round in 0..3 {
        shapes.push((
            format!("random subset {round}"),
            full.iter().filter(|_| rng.chance(65)).cloned().collect(),
        ));
    }
    for (index, (name, pool)) in shapes.into_iter().enumerate() {
        if !extended() && index > 1 {
            continue;
        }
        for (qname, query) in [("ALL", &q), ("ANY", &any_q)] {
            // cursors cut into small pages are compared on the first shapes only (cost)
            let opts = if index < 2 && qname == "ANY" {
                Opts::paged()
            } else {
                opts.clone()
            };
            let seen = differential(
                &format!("{name} / {qname}"),
                query,
                &pool,
                &refs,
                &st,
                &opts,
            );
            eprintln!("{name} / {qname}: {seen:?}");
        }
    }
}

#[test]
fn a_pool_with_an_empty_slot_agrees_with_m8() {
    let definitions = synthetic();
    let refs = refs_of(&definitions);
    let st = stats();
    let pool: Vec<EquipmentSelection> = catalogue_pool(&refs)
        .unwrap()
        .into_iter()
        .filter(|s| !s.piece_id.0.ends_with("_boots"))
        .collect();
    let q = query(
        MatchMode::All,
        vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
    );
    let seen = differential("no boots", &q, &pool, &refs, &st, &Opts::default());
    assert_eq!(seen.combinations, 0);
}

#[test]
fn every_partition_of_six_agrees_with_m8() {
    // The composition-aware enumeration, one wanted partition at a time (and a few together) over
    // six sets with different bonuses, one with two stages: bonus-only and direct-piece criteria.
    let sets = vec![
        spec(
            "a",
            &["BASE", "R1"],
            1,
            vec![
                bonus_at(2, 0, vec![action("stat:attack", PCT, 10.0)]),
                bonus_at(2, 1, vec![action("stat:attack", PCT, 13.0)]),
                bonus_at(4, 0, vec![action("stat:attack", PCT, 5.0)]),
            ],
        )
        .build(),
        spec(
            "b",
            &["BASE"],
            1,
            vec![
                bonus_at(2, 0, vec![action("stat:attack", PCT, 8.0)]),
                bonus_at(6, 0, vec![action("stat:attack", PCT, 12.0)]),
            ],
        )
        .build(),
        spec(
            "c",
            &["BASE"],
            1,
            vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 6.0)])],
        )
        .build(),
        spec(
            "d",
            &["BASE"],
            1,
            vec![bonus_at(4, 0, vec![action("stat:attack", PCT, 9.0)])],
        )
        .build(),
        spec("e", &["BASE"], 1, vec![]).build(),
        spec(
            "f",
            &["BASE"],
            1,
            vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 4.0)])],
        )
        .build(),
    ];
    let refs = refs_of(&sets);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let partitions: Vec<Vec<usize>> = vec![
        vec![6],
        vec![5, 1],
        vec![4, 2],
        vec![4, 1, 1],
        vec![3, 3],
        vec![3, 2, 1],
        vec![3, 1, 1, 1],
        vec![2, 2, 2],
        vec![2, 2, 1, 1],
        vec![2, 1, 1, 1, 1],
        vec![1, 1, 1, 1, 1, 1],
    ];
    let mut lists: Vec<Vec<&[usize]>> = partitions.iter().map(|p| vec![p.as_slice()]).collect();
    let p = |i: usize| partitions[i].as_slice();
    lists.push(vec![p(0), p(2), p(4), p(7)]);
    lists.push(vec![p(1), p(5), p(3)]);
    lists.push(vec![]);
    let queries: Vec<(&str, GeneratorQuery)> = vec![
        (
            "attack from bonuses",
            query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Gte, 10.0)],
            ),
        ),
        (
            "direct piece defense, ANY with attack",
            query(
                MatchMode::Any,
                vec![
                    crit("stat:physical_defense", None, Comparator::Gte, 400.0),
                    crit("stat:attack", None, Comparator::Gte, 18.0),
                ],
            ),
        ),
    ];
    let mut total = Seen::default();
    for (index, list) in lists.iter().enumerate() {
        for (name, q) in &queries {
            // default: 4+2, 3+2+1, 2+2+2 and the four usual ones together, bonus-only
            if !extended() && (!matches!(index, 2 | 5 | 7 | 11) || !name.starts_with("attack")) {
                continue;
            }
            let q = with_compositions(q.clone(), list);
            let label = format!("{list:?} / {name}");
            let seen = differential(&label, &q, &pool, &refs, &st, &Opts::default());
            total.combinations += seen.combinations;
            total.variants += seen.variants;
        }
    }
    assert!(total.combinations > 15 && total.variants > 50, "{total:?}");
}

// -- Corpus: specific edge fixtures --------------------------------------------------------------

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

#[test]
fn several_weapons_with_equal_and_different_totals_agree_with_m8() {
    // Weapons 0 and 1 tie, weapon 2 differs (`plain_piece`): the variants of a weapon that the
    // query does not read still count, and the ones it reads split profiles.
    let sets = vec![
        spec(
            "w1",
            &["BASE", "R1"],
            3,
            vec![
                bonus_at(2, 0, vec![action("stat:attack", PCT, 10.0)]),
                bonus_at(2, 1, vec![action("stat:attack", PCT, 14.0)]),
                bonus_at(4, 0, vec![action("stat:attack", PCT, 5.0)]),
            ],
        )
        .build(),
        spec(
            "w2",
            &["BASE"],
            2,
            vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 8.0)])],
        )
        .build(),
    ];
    let refs = refs_of(&sets);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    for (name, q) in [
        (
            "bonus only",
            query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Gte, 14.0)],
            ),
        ),
        (
            "weapon stat read",
            query(
                MatchMode::All,
                vec![
                    crit("stat:attack", None, Comparator::Gte, 10.0),
                    crit("stat:physical_attack", None, Comparator::Gte, 100.0),
                ],
            ),
        ),
        (
            "weapon stat <= read",
            query(
                MatchMode::All,
                vec![
                    crit("stat:physical_attack", None, Comparator::Lte, 140.0),
                    crit("stat:attack", None, Comparator::Gte, 8.0),
                ],
            ),
        ),
    ] {
        let seen = differential(name, &q, &pool, &refs, &st, &Opts::default());
        assert!(seen.combinations > 0, "{name}");
        eprintln!("weapons / {name}: {seen:?}");
    }
}

#[test]
fn touched_and_untouched_criteria_agree_with_m8() {
    // E gives Attack +0 at two pieces (a contribution of zero is still a contribution), F has only
    // a triggered effect (never counted: nothing contributes), G gives nothing to Attack.
    let sets = vec![
        spec(
            "e",
            &["BASE"],
            1,
            vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 0.0)])],
        )
        .build(),
        {
            let mut f = spec(
                "f",
                &["BASE"],
                1,
                vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 50.0)])],
            );
            f.bonuses[0].triggered = true;
            f.build()
        },
        spec(
            "g",
            &["BASE"],
            1,
            vec![bonus_at(2, 0, vec![action("stat:hp", PCT, 10.0)])],
        )
        .build(),
    ];
    let refs = refs_of(&sets);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    for (name, q) in [
        // 0 <= 5 holds only where something touched Attack.
        (
            "attack <= 5",
            query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Lte, 5.0)],
            ),
        ),
        (
            "attack = 0",
            query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Eq, 0.0)],
            ),
        ),
        (
            "attack < 1 or hp >= 10, ANY",
            query(
                MatchMode::Any,
                vec![
                    crit("stat:attack", None, Comparator::Lt, 1.0),
                    crit("stat:hp", None, Comparator::Gte, 10.0),
                ],
            ),
        ),
    ] {
        let seen = differential(name, &q, &pool, &refs, &st, &Opts::default());
        eprintln!("touched / {name}: {seen:?}");
    }
}

#[test]
fn thresholds_tolerance_and_summation_orders_agree_with_m8() {
    // Three sets whose 2-piece bonuses are 0.1, 0.2 and 0.3: the same three numbers added in a
    // different order give 0.6000000000000001 or 0.6. M8 sums bonuses in the order the sets first
    // appear in the slots; the new solver sums them in set order. Neither order may show.
    let sets = vec![
        spec(
            "n1",
            &["BASE"],
            1,
            vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 0.1)])],
        )
        .build(),
        spec(
            "n2",
            &["BASE"],
            1,
            vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 0.2)])],
        )
        .build(),
        spec(
            "n3",
            &["BASE"],
            1,
            vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 0.3)])],
        )
        .build(),
    ];
    let refs = refs_of(&sets);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = |c, v| query(MatchMode::All, vec![crit("stat:attack", None, c, v)]);
    let mut cases = vec![];
    for c in [
        Comparator::Gte,
        Comparator::Gt,
        Comparator::Lte,
        Comparator::Lt,
        Comparator::Eq,
    ] {
        // exactly at the threshold, inside the tolerance (1e-9 relative) and just outside it
        let values: &[f64] = if extended() {
            &[
                0.6,
                0.6 + 1e-10,
                0.6 - 1e-10,
                0.6 + 1e-7,
                0.6 - 1e-7,
                0.3,
                0.1,
                0.0,
            ]
        } else {
            &[0.6, 0.6 + 1e-10, 0.6 - 1e-7]
        };
        for &v in values {
            cases.push((format!("{c:?} {v}"), q(c, v)));
        }
    }
    let opts = Opts {
        page_limits: vec![50],
        ..Opts::default()
    };
    for (name, query) in cases {
        differential(&name, &query, &pool, &refs, &st, &opts);
    }
}

#[test]
fn values_beyond_the_fixed_point_grid_keep_keys_counts_and_order() {
    // Piece stats that differ by 4e-7 fall in the same six-decimal profile (M8's identity) but are
    // different sums. Dominance between such variants cannot be proven on the fixed-point grid, so
    // the new solver reports it unknown instead of guessing; everything else must still agree.
    fn fine(slot: usize, weapon: usize, stage: usize, salt: u64) -> Option<(&'static str, f64)> {
        let (stat, base) = plain_piece(slot, weapon, stage, salt)?;
        Some((stat, base + (slot + weapon + 1) as f64 * 4e-7))
    }
    let mut s1 = spec(
        "f1",
        &["BASE", "R1"],
        1,
        vec![
            bonus_at(2, 0, vec![action("stat:attack", PCT, 10.0)]),
            bonus_at(2, 1, vec![action("stat:attack", PCT, 12.0)]),
        ],
    );
    s1.piece = fine;
    let mut s2 = spec(
        "f2",
        &["BASE"],
        2,
        vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 9.0)])],
    );
    s2.piece = fine;
    let sets = vec![s1.build(), s2.build()];
    let refs = refs_of(&sets);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = query(
        MatchMode::All,
        vec![
            crit("stat:attack", None, Comparator::Gte, 9.0),
            crit("stat:physical_defense", None, Comparator::Gte, 0.0),
        ],
    );
    let new = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let old = ReferenceSolver::new(&q, &pool, &refs, &st).unwrap();
    let (n, _, _) = pages_new(&new, 50).unwrap();
    let (o, _, _) = pages_reference(&old, 50).unwrap();
    assert_eq!(n.len(), o.len());
    for (a, b) in n.iter().zip(&o) {
        assert_eq!(j(&a.sets), j(&b.sets));
        assert_eq!(a.variant_count, b.variant_count);
        assert_eq!(a.profiles.len(), b.profiles.len());
        for (pa, pb) in a.profiles.iter().zip(&b.profiles) {
            assert_eq!(j(&pa.key), j(&pb.key));
            assert_eq!(pa.variants.count, pb.variants.count);
            // never claims what it cannot prove
            assert!(!pa.variants.has_tradeoffs && !pa.variants.representative_is_dominant);
        }
    }
}

#[test]
fn definitions_that_fail_to_evaluate_fail_like_m8() {
    // A 3-piece bonus (unsupported threshold) and a bonus whose stage is not in the progression:
    // `select_set_bonuses` refuses them for the histograms that reach them, in both solvers.
    let unsupported = spec(
        "bad3",
        &["BASE"],
        1,
        vec![
            bonus_at(3, 0, vec![action("stat:attack", PCT, 10.0)]),
            bonus_at(2, 0, vec![action("stat:attack", PCT, 5.0)]),
        ],
    )
    .build();
    let mut stray = spec(
        "bad_stage",
        &["BASE"],
        1,
        vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 10.0)])],
    );
    stray.stages = vec!["BASE".into(), "R1".into()];
    stray
        .bonuses
        .push(bonus_at(2, 1, vec![action("stat:attack", PCT, 20.0)]));
    let stray_def = {
        // R1 has bonuses but no variant stats: build it, then drop the variant so the bonus stage
        // is recorded only on a stage the progression does not offer.
        let mut def = serde_json::to_value(stray.build()).unwrap();
        def["variants"] = json!([]);
        def["set_bonuses"].as_array_mut().unwrap().push(json!({
            "required_pieces": 2, "stage": "R3", "effects": []
        }));
        serde_json::from_value::<EquipmentSetDefinition>(def).unwrap()
    };
    let good = spec(
        "good",
        &["BASE"],
        1,
        vec![bonus_at(2, 0, vec![action("stat:attack", PCT, 10.0)])],
    )
    .build();
    let st = stats();
    for (name, sets) in [
        ("unsupported threshold", vec![unsupported, good.clone()]),
        ("stage outside the progression", vec![stray_def, good]),
    ] {
        let refs = refs_of(&sets);
        let pool = catalogue_pool(&refs).unwrap();
        // a lax query and a demanding one (which may cut branches before they reach the set)
        for value in [0.0, 5.0, 10.0, 25.0, 1000.0] {
            let q = query(
                MatchMode::All,
                vec![crit("stat:attack", None, Comparator::Gte, value)],
            );
            let label = format!("{name} / attack >= {value}");
            let new = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
            let old = ReferenceSolver::new(&q, &pool, &refs, &st).unwrap();
            match (
                new.combinations_page(None, 5),
                old.combinations_page(None, 5),
            ) {
                (Err(a), Err(b)) => assert_eq!(a, b, "{label}"),
                (Ok(a), Ok(b)) => same(
                    &label,
                    "combinations",
                    &j(&a.combinations),
                    &j(&b.combinations),
                ),
                (Err(a), Ok(_)) => panic!("{label}: only the new solver fails ({a})"),
                (Ok(_), Err(b)) => panic!("{label}: only M8 fails ({b})"),
            }
        }
    }
}

// -- Corpus: deterministic pseudo-random small pools and queries ---------------------------------

fn sparse_piece(
    slot: usize,
    weapon: usize,
    stage: usize,
    salt: u64,
) -> Option<(&'static str, f64)> {
    // Some pieces have no stats at some stages: the catalogue pool leaves those candidates out.
    if stage > 0 && (salt + slot as u64 * 3 + stage as u64 + weapon as u64).is_multiple_of(7) {
        return None;
    }
    plain_piece(slot, weapon, stage, salt)
}
const BONUS_CHOICES: [(&str, &str, [f64; 3]); 6] = [
    ("stat:attack", PCT, [5.0, 12.5, -5.0]),
    ("stat:damage_rate", PCT, [30.0, -30.0, 15.0]),
    ("stat:hp", PCT, [10.0, 25.0, 10.0]),
    ("stat:power", ADD, [500.0, 1250.0, 500.0]),
    ("stat:physical_attack", ADD, [1000.0, 2500.0, 1000.0]),
    ("stat:control_resistance", PCT, [10.0, 40.0, 10.0]),
];
fn random_sets(rng: &mut Rng) -> Vec<EquipmentSetDefinition> {
    let nsets = 2 + rng.below(2);
    (0..nsets)
        .map(|i| {
            let mut stages: Vec<&str> = vec!["BASE", "R1", "R2"];
            while stages.len() > 1 + rng.below(if nsets == 3 { 2 } else { 3 }) {
                stages.remove(rng.below(stages.len()));
            }
            let mut slots: Vec<usize> = vec![1, 2, 3, 4, 5];
            if rng.chance(15) {
                slots.remove(rng.below(5));
            }
            let mut bonuses = vec![];
            for stage in 0..stages.len() {
                for threshold in [2usize, 4, 6] {
                    if !rng.chance(75) {
                        continue;
                    }
                    let mut actions = vec![];
                    for _ in 0..1 + rng.below(2) {
                        let (stat, op, values) = *rng.pick(&BONUS_CHOICES);
                        let value = values[rng.below(3)] * (1.0 + stage as f64 * 0.2);
                        if !actions.iter().any(|(s, _, _)| s == stat) {
                            actions.push(action(stat, op, value));
                        }
                    }
                    let mut b = bonus_at(threshold, stage, actions);
                    b.triggered = rng.chance(6);
                    bonuses.push(b);
                }
            }
            SetSpec {
                id: format!("r{i}"),
                stages: stages.iter().map(|s| s.to_string()).collect(),
                source: rng.below(stages.len()),
                weapons: 1 + rng.below(if stages.len() == 1 { 3 } else { 2 }),
                slots,
                piece: if rng.chance(25) {
                    sparse_piece
                } else {
                    plain_piece
                },
                salt: rng.next() % 50,
                bonuses,
            }
            .build()
        })
        .collect()
}
const QUERY_STATS: [&str; 8] = [
    "stat:attack",
    "stat:damage_rate",
    "stat:hp",
    "stat:control_resistance",
    "stat:power",
    "stat:physical_attack",
    "stat:physical_defense",
    "stat:speed",
];
/// A random query whose thresholds sit at (or next to) what a random loadout of the pool reaches,
/// so that results exist and the comparators are exercised at their boundaries.
fn random_query(
    rng: &mut Rng,
    pool: &[EquipmentSelection],
    refs: &[&EquipmentSetDefinition],
    st: &StatCatalogue,
    sets: usize,
) -> GeneratorQuery {
    let stats_asked: Vec<&str> = {
        let mut chosen = vec![];
        for _ in 0..1 + rng.below(3) {
            let s = *rng.pick(&QUERY_STATS);
            if !chosen.contains(&s) {
                chosen.push(s);
            }
        }
        chosen
    };
    let probe_criteria: Vec<_> = stats_asked
        .iter()
        .map(|s| crit(s, None, Comparator::Gte, 0.0))
        .collect();
    let probe_query = query(MatchMode::All, probe_criteria);
    let mut totals: Vec<Option<f64>> = vec![None; stats_asked.len()];
    if let Ok(probe) = EquipmentSolver::new(&probe_query, pool, refs, st) {
        // One random candidate per slot (when the slot has any).
        let mut picks: Vec<Option<EquipmentSelection>> = vec![];
        for slot in EquipmentSlot::ALL {
            let candidates: Vec<&EquipmentSelection> = pool
                .iter()
                .filter(|s| {
                    refs.iter()
                        .find(|d| d.id == s.set_id)
                        .and_then(|d| d.pieces.iter().find(|p| p.id == s.piece_id))
                        .is_some_and(|p| p.slot == *slot)
                })
                .collect();
            picks.push((!candidates.is_empty()).then(|| (*rng.pick(&candidates)).clone()));
        }
        if picks.iter().all(Option::is_some) {
            let loadout = ManualEquipmentLoadout {
                weapon: picks[0].clone(),
                armor: picks[1].clone(),
                headband: picks[2].clone(),
                cloak: picks[3].clone(),
                boots: picks[4].clone(),
                belt: picks[5].clone(),
            };
            if let Ok(found) = probe.fast_totals(&loadout) {
                totals = found;
            }
        }
    }
    let comparators = [
        Comparator::Gte,
        Comparator::Gt,
        Comparator::Lte,
        Comparator::Lt,
        Comparator::Eq,
    ];
    let criteria = stats_asked
        .iter()
        .zip(&totals)
        .map(|(s, total)| {
            let base = total.unwrap_or(0.0);
            let nudge = match rng.below(4) {
                0 => 0.0,
                1 => 0.0,
                2 => -if base.abs() >= 100.0 { 50.0 } else { 2.5 },
                _ => {
                    if base.abs() >= 100.0 {
                        50.0
                    } else {
                        2.5
                    }
                }
            };
            crit(s, None, *rng.pick(&comparators), base + nudge)
        })
        .collect();
    let mut q = query(
        if rng.chance(70) {
            MatchMode::All
        } else {
            MatchMode::Any
        },
        criteria,
    );
    if rng.chance(30) {
        let all = possible_compositions(sets);
        q.compositions = vec![rng.pick(&all).clone()];
    }
    q
}

fn random_corpus(seed: u64, cases: usize, opts: &Opts) -> Seen {
    let st = stats();
    let mut rng = Rng(seed);
    let mut total = Seen::default();
    for case in 0..cases {
        let definitions = random_sets(&mut rng);
        let refs = refs_of(&definitions);
        let mut pool = catalogue_pool(&refs).unwrap();
        if rng.chance(40) {
            pool.retain(|_| rng.chance(80));
        }
        let q = random_query(&mut rng, &pool, &refs, &st, definitions.len());
        let label = format!("random case {case} (seed {seed:#x}) {}", j(&q));
        let seen = differential(&label, &q, &pool, &refs, &st, opts);
        total.combinations += seen.combinations;
        total.profiles += seen.profiles;
        total.variants += seen.variants;
        total.errors += seen.errors;
    }
    total
}

#[test]
fn pseudo_random_small_pools_and_queries_agree_with_m8() {
    let seen = random_corpus(
        0x5EED_0001,
        if extended() { 24 } else { 6 },
        &Opts {
            page_limits: if extended() { vec![3, 50] } else { vec![50] },
            profiles: if extended() { 3 } else { 2 },
            full_listing_up_to: if extended() { 100 } else { 50 },
            flat_up_to: if extended() { 60_000.0 } else { 20_000.0 },
        },
    );
    eprintln!("random corpus: {seen:?}");
    // The corpus must actually contain results, or it proves nothing.
    assert!(seen.combinations > 1 && seen.variants > 20, "{seen:?}");
}

/// A larger run with other seeds (`cargo test -p engine --test equipment_generator_differential
/// -- --ignored`); not part of the default suite.
#[test]
#[ignore = "larger differential run, not a gate"]
fn pseudo_random_small_pools_and_queries_agree_with_m8_extended() {
    for seed in [0xA11CE, 0xBEEF, 0xD00D_F00D] {
        let seen = random_corpus(
            seed,
            120,
            &Opts {
                page_limits: vec![1, 3, 50],
                profiles: 8,
                full_listing_up_to: 400,
                flat_up_to: 200_000.0,
            },
        );
        eprintln!("seed {seed:#x}: {seen:?}");
    }
}
