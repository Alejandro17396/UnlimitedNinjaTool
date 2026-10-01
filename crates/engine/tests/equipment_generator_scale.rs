//! M8.1 scale harness: synthetic catalogues of 10 to 40 sets (never part of the pack) and
//! measurements of the state-aggregation solver, plus M8 against M8.1 where the old solver can still
//! finish. The measurements are ignored tests (`--ignored --nocapture`, release); the one
//! non-ignored test only checks that a mid-size synthetic catalogue is answered exactly and
//! quickly. Orders of magnitude, not microbenchmarks.
mod support;
use domain::*;
use engine::equipment_generator::*;
use engine::equipment_generator_reference::ReferenceSolver;
use engine::equipment_pool::catalogue_pool;
use engine::semantic_filter::{Comparator, MatchMode};
use std::time::{Duration, Instant};
use support::*;

/// A piece stat per slot that varies with the set (salt), the stage and the weapon, so direct-piece
/// totals really differ between loadouts.
fn scale_piece(slot: usize, weapon: usize, stage: usize, salt: u64) -> Option<(&'static str, f64)> {
    let stat = [
        "stat:physical_attack",
        "stat:physical_defense",
        "stat:physical_defense",
        "stat:strategy_defense",
        "stat:speed",
        "stat:power",
    ][slot];
    let base = 50_000.0 + (salt % 13) as f64 * 1_000.0 + slot as f64 * 2_000.0;
    Some((
        stat,
        base + stage as f64 * 4_000.0 + weapon as f64 * 1_500.0,
    ))
}
/// `count` sets: a third with one stage (BASE), a third with two (BASE, R1) and a third with three
/// (BASE, R1, R2); three weapons each; bonuses at 2, 4 and 6 pieces per stage. Attack % and Power
/// (flat, also a piece stat) are the criteria the benchmarks read; every fifth set has a negative
/// Damage rate at four pieces, like Yin-Yang.
fn scale_sets(count: usize, seed: u64) -> Vec<EquipmentSetDefinition> {
    let mut rng = Rng(seed);
    (0..count)
        .map(|i| {
            let stages: &[&str] = [&["BASE"][..], &["BASE", "R1"], &["BASE", "R1", "R2"]][i % 3];
            let mut bonuses = vec![];
            let strength = 1.0 + (rng.below(8) as f64) * 0.35;
            for (stage, _) in stages.iter().enumerate() {
                let k = 1.0 + stage as f64 * 0.2;
                bonuses.push(bonus_at(
                    2,
                    stage,
                    vec![
                        action("stat:attack", PCT, (8.0 * strength * k).round()),
                        action("stat:agility", ADD, 25_000.0),
                    ],
                ));
                let mut four = vec![action("stat:attack", PCT, (4.0 * strength * k).round())];
                if i % 5 == 0 {
                    four.push(action("stat:damage_rate", PCT, -30.0));
                } else {
                    four.push(action("stat:damage_rate", PCT, 15.0));
                }
                bonuses.push(bonus_at(4, stage, four));
                bonuses.push(bonus_at(
                    6,
                    stage,
                    vec![
                        action("stat:attack", PCT, (12.0 * strength * k).round()),
                        action("stat:power", ADD, (3_000.0 * strength * k).round()),
                    ],
                ));
            }
            SetSpec {
                id: format!("s{i:02}"),
                stages: stages.iter().map(|s| s.to_string()).collect(),
                source: 0,
                weapons: 3,
                slots: vec![1, 2, 3, 4, 5],
                piece: scale_piece,
                salt: rng.next() % 1000,
                bonuses,
            }
            .build()
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    BonusOnly,
    DirectPiece,
    Hybrid,
    Lax,
}
fn criteria_for(kind: Kind, threshold: f64) -> Vec<engine::semantic_filter::Criterion> {
    match kind {
        Kind::BonusOnly => vec![
            crit("stat:attack", None, Comparator::Gte, threshold),
            crit("stat:agility", None, Comparator::Gte, 50_000.0),
        ],
        Kind::DirectPiece => vec![
            crit("stat:attack", None, Comparator::Gte, threshold),
            crit("stat:physical_defense", None, Comparator::Gte, 125_000.0),
        ],
        Kind::Hybrid => vec![
            crit("stat:attack", None, Comparator::Gte, threshold),
            crit("stat:power", None, Comparator::Gte, 66_000.0),
        ],
        Kind::Lax => vec![crit("stat:attack", None, Comparator::Gte, 0.0)],
    }
}
struct Row {
    label: String,
    sets: usize,
    cells: usize,
    composition: String,
    kind: String,
    combinations: usize,
    profiles: usize,
    variants: u64,
    truncated: bool,
    complete: bool,
    states: u64,
    transitions: u64,
    pruned: u64,
    first: Duration,
    second: Option<Duration>,
    third: Option<Duration>,
    variant_first: Option<Duration>,
    variant_middle: Option<Duration>,
    variant_last: Option<Duration>,
    biggest: u64,
}
impl Row {
    fn print(&self) {
        let ms = |d: Duration| format!("{:.1}", d.as_secs_f64() * 1e3);
        let opt = |d: &Option<Duration>| d.map_or("-".into(), ms);
        let cells = [
            self.label.clone(),
            self.sets.to_string(),
            self.cells.to_string(),
            self.composition.clone(),
            self.kind.clone(),
            format!(
                "{}{}",
                self.combinations,
                if self.truncated { "+" } else { "" }
            ),
            self.profiles.to_string(),
            self.variants.to_string(),
            self.biggest.to_string(),
            format!(
                "{}{}",
                self.states,
                if self.complete { "" } else { " (cap)" }
            ),
            self.transitions.to_string(),
            self.pruned.to_string(),
            (if self.complete { "yes" } else { "NO" }).to_string(),
            ms(self.first),
            opt(&self.second),
            opt(&self.third),
            opt(&self.variant_first),
            opt(&self.variant_middle),
            opt(&self.variant_last),
        ];
        println!("| {} |", cells.join(" | "));
    }
}
const HEADER: &str = "| case | sets | cells | composition | criteria | combinations | profiles | variants | biggest profile | DP states (first page) | transitions | pruned | complete | page 1 ms (5 combinations) | page 2 ms | page 3 ms | variants p1 ms | variants middle ms | variants last ms |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|";

fn measure(
    label: &str,
    definitions: &[EquipmentSetDefinition],
    kind: Kind,
    threshold: f64,
    compositions: &[&[usize]],
    max_pages: usize,
) -> Row {
    let refs = refs_of(definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let q = with_compositions(
        query(MatchMode::All, criteria_for(kind, threshold)),
        compositions,
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let cells: usize = definitions
        .iter()
        .map(|d| engine::equipment_build::available_stages(d).unwrap().len())
        .sum();
    let started = Instant::now();
    let first_page = solver.combinations_page(None, 5).unwrap();
    let first = started.elapsed();
    let mut pages_after: Vec<Duration> = vec![];
    let mut next = first_page.next_cursor.clone();
    while let Some(cursor) = next.take() {
        if pages_after.len() == 2 {
            break;
        }
        let t = Instant::now();
        let page = solver.combinations_page(Some(&cursor), 5).unwrap();
        pages_after.push(t.elapsed());
        next = page.next_cursor;
    }
    let (second, third) = (pages_after.first().copied(), pages_after.get(1).copied());
    // How many results the query really has: page through them (bounded).
    let (mut combinations, mut profiles, mut variants, mut truncated) = (0, 0, 0u64, false);
    let mut complete = first_page.order_complete;
    let mut cursor = None;
    let mut biggest: Option<GeneratedProfile> = None;
    for page_no in 0..max_pages {
        let page = if page_no == 0 && cursor.is_none() {
            // the first call already was this page, with another size; ask again at the wide size
            solver.combinations_page(None, 50).unwrap()
        } else {
            solver.combinations_page(cursor.as_ref(), 50).unwrap()
        };
        complete &= page.order_complete;
        for c in page.combinations {
            combinations += 1;
            profiles += c.profiles.len();
            variants += c.variant_count;
            complete &= c.complete;
            for p in c.profiles {
                if biggest
                    .as_ref()
                    .is_none_or(|b| p.variants.count > b.variants.count)
                {
                    biggest = Some(p);
                }
            }
        }
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
        if page_no + 1 == max_pages {
            truncated = true;
        }
    }
    let (mut vf, mut vm, mut vl, mut size) = (None, None, None, 0);
    if let Some(big) = &biggest {
        size = big.variants.count;
        let t = size as usize;
        let time = |offset: usize| {
            let started = Instant::now();
            let w = solver.variants_window(&big.key, offset, 6).unwrap();
            assert_eq!(w.total, big.variants.count);
            started.elapsed()
        };
        vf = Some(time(0));
        vm = Some(time(t / 2 / 6 * 6));
        vl = Some(time(t.saturating_sub(1) / 6 * 6));
    }
    Row {
        label: label.into(),
        sets: definitions.len(),
        cells,
        composition: if compositions.is_empty() {
            "all".into()
        } else {
            compositions
                .iter()
                .map(|c| {
                    c.iter()
                        .map(|n| n.to_string())
                        .collect::<Vec<_>>()
                        .join("+")
                })
                .collect::<Vec<_>>()
                .join(",")
        },
        kind: format!("{kind:?} >= {threshold}"),
        combinations,
        profiles,
        variants,
        truncated,
        complete,
        states: first_page.stats.states_processed,
        transitions: first_page.stats.transitions_considered,
        pruned: first_page.stats.states_pruned,
        first,
        second,
        third,
        variant_first: vf,
        variant_middle: vm,
        variant_last: vl,
        biggest: size,
    }
}
/// The highest threshold (from a descending list) for which the query has at least `wanted`
/// combinations: selective enough to keep the output manageable, big enough to be real.
fn pick_threshold(
    definitions: &[EquipmentSetDefinition],
    kind: Kind,
    compositions: &[&[usize]],
    wanted: usize,
) -> f64 {
    let refs = refs_of(definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    for threshold in [
        120.0, 100.0, 90.0, 80.0, 70.0, 60.0, 50.0, 45.0, 40.0, 35.0, 30.0, 25.0, 20.0,
    ] {
        let q = with_compositions(
            query(MatchMode::All, criteria_for(kind, threshold)),
            compositions,
        );
        let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
        let page = solver.combinations_page(None, 50).unwrap();
        if page.combinations.len() >= wanted || page.has_more() {
            return threshold;
        }
    }
    20.0
}

#[test]
fn a_mid_size_synthetic_catalogue_is_answered_exactly_and_quickly() {
    // 12 sets (about 3 * 24^6 = 570 million placements for M8): the answer comes from states.
    let definitions = scale_sets(12, 0x5CA1E);
    let refs = refs_of(&definitions);
    let st = stats();
    let pool = catalogue_pool(&refs).unwrap();
    let t = pick_threshold(&definitions, Kind::BonusOnly, &[&[2, 2, 2]], 3);
    let q = with_compositions(
        query(MatchMode::All, criteria_for(Kind::BonusOnly, t)),
        &[&[2, 2, 2]],
    );
    let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
    let started = Instant::now();
    let page = solver.combinations_page(None, 10).unwrap();
    assert!(page.order_complete, "{:?}", page.stats);
    assert!(!page.combinations.is_empty());
    // Every profile's variants are counted without enumeration and the first page lists them.
    for c in &page.combinations {
        assert!(c.complete);
        let total: u64 = c.profiles.iter().map(|p| p.variants.count).sum();
        assert_eq!(total, c.variant_count);
        let p = &c.profiles[0];
        let w = solver.variants_window(&p.key, 0, 6).unwrap();
        assert_eq!(w.total, p.variants.count);
        assert_eq!(w.solutions.len(), (p.variants.count as usize).min(6));
    }
    eprintln!("12 sets: {:?} in {:?}", page.stats, started.elapsed());
}

// -- Measurements ----------------------------------------------------------------------------

/// `cargo test --release -p engine --test equipment_generator_scale scale_table -- --ignored --nocapture`
#[test]
#[ignore = "measurement, not a gate"]
fn scale_table() {
    println!("\n{HEADER}");
    for sets in [10usize, 20, 30, 40] {
        let definitions = scale_sets(sets, 0x5CA1E ^ sets as u64);
        let cases: [(Kind, &[&[usize]]); 7] = [
            (Kind::BonusOnly, &[&[2, 2, 2]]),
            (Kind::BonusOnly, &[&[4, 2]]),
            (Kind::BonusOnly, &[]),
            (Kind::DirectPiece, &[&[2, 2, 2]]),
            (Kind::Hybrid, &[&[4, 2]]),
            (Kind::Hybrid, &[&[2, 2, 2]]),
            (Kind::Lax, &[&[2, 2, 2]]),
        ];
        for (kind, compositions) in cases {
            let threshold = match kind {
                Kind::Lax => 0.0,
                _ => pick_threshold(&definitions, kind, compositions, 5),
            };
            let label = format!("{sets} sets");
            // A lax query lists far more combinations than anyone reads: only its first pages.
            let pages = if matches!(kind, Kind::Lax) { 2 } else { 40 };
            measure(&label, &definitions, kind, threshold, compositions, pages).print();
        }
    }
}

/// The natural limit of a lax query: the answer itself is huge. `Attack >= 0` with every
/// composition over 30 sets lists structural combinations of any six pieces.
#[test]
#[ignore = "measurement, not a gate"]
fn scale_lax_query_limit() {
    println!("\n{HEADER}");
    for sets in [10usize, 20, 30] {
        let definitions = scale_sets(sets, 0xFEED ^ sets as u64);
        let t = Instant::now();
        let row = measure(
            &format!("{sets} sets lax"),
            &definitions,
            Kind::Lax,
            0.0,
            &[],
            3,
        );
        row.print();
        println!(
            "  (lax, all compositions, {sets} sets: total {:?})",
            t.elapsed()
        );
    }
}

/// M8 against M8.1 where M8 can still finish: same output, time and internal work.
#[test]
#[ignore = "measurement, not a gate"]
fn scale_m8_against_m81() {
    println!(
        "\n| sets | cells | placements (M8 space) | criteria | M8 first page ms | M8.1 first page ms | M8 steps | M8.1 states | outputs equal |\n|---|---|---|---|---|---|---|---|---|"
    );
    for sets in [3usize, 4, 5, 6] {
        let definitions = scale_sets(sets, 0xABCD ^ sets as u64);
        let refs = refs_of(&definitions);
        let st = stats();
        let pool = catalogue_pool(&refs).unwrap();
        for (kind, compositions) in [
            (Kind::BonusOnly, &[&[2, 2, 2][..]][..]),
            (Kind::Hybrid, &[&[4, 2][..]][..]),
            (Kind::BonusOnly, &[][..]),
        ] {
            let threshold = pick_threshold(&definitions, kind, compositions, 2);
            let q = with_compositions(
                query(MatchMode::All, criteria_for(kind, threshold)),
                compositions,
            );
            let new = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
            let old = ReferenceSolver::new(&q, &pool, &refs, &st).unwrap();
            let t = Instant::now();
            let n = new.combinations_page(None, 50).unwrap();
            let new_ms = t.elapsed().as_secs_f64() * 1e3;
            let t = Instant::now();
            let o = old.combinations_page(None, 50).unwrap();
            let old_ms = t.elapsed().as_secs_f64() * 1e3;
            let equal = serde_json::to_value(&n.combinations).unwrap()
                == serde_json::to_value(&o.combinations).unwrap()
                && n.order_complete == o.order_complete;
            println!(
                "| {sets} | {} | {:.3e} | {kind:?} >= {threshold} {compositions:?} | {old_ms:.1} | {new_ms:.1} | {} | {} | {equal} |",
                definitions
                    .iter()
                    .map(|d| engine::equipment_build::available_stages(d).unwrap().len())
                    .sum::<usize>(),
                new.search_space(),
                o.stats.steps,
                n.stats.states_processed,
            );
            assert!(equal, "{sets} sets: outputs differ");
        }
    }
}

/// Where the work cap starts to matter: for 20, 30 and 40 synthetic sets, selective queries, a
/// threshold sweep from selective to very open, and the deliberately lax query. Per case: whether the
/// ranking completed, the combinations of the first page (50), the states and the time.
/// `cargo test --release -p engine --test equipment_generator_scale scale_cap_risk -- --ignored --nocapture`
#[test]
#[ignore = "measurement, not a gate"]
fn scale_cap_risk() {
    println!(
        "\n| sets | query | composition | order_complete | combinations on page 1 (of 50) | more | DP states | transitions | ms |\n|---|---|---|---|---|---|---|---|---|"
    );
    for sets in [20usize, 30, 40] {
        let definitions = scale_sets(sets, 0x5CA1E ^ sets as u64);
        let refs = refs_of(&definitions);
        let st = stats();
        let pool = catalogue_pool(&refs).unwrap();
        let mut cases: Vec<(String, Kind, f64, Vec<&[usize]>)> = vec![];
        for (kind, compositions) in [
            (Kind::BonusOnly, vec![&[2usize, 2, 2][..]]),
            (Kind::BonusOnly, vec![&[4, 2][..]]),
            (Kind::DirectPiece, vec![&[2, 2, 2][..]]),
            (Kind::Hybrid, vec![&[4, 2][..]]),
        ] {
            let t = pick_threshold(&definitions, kind, &compositions, 5);
            cases.push((format!("selective {kind:?}"), kind, t, compositions));
        }
        // moderately open: every composition, thresholds from selective down to open
        for t in [100.0, 80.0, 60.0, 50.0, 40.0, 30.0, 20.0, 10.0] {
            cases.push(("sweep".to_string(), Kind::BonusOnly, t, vec![]));
        }
        // the same thresholds when the user keeps only the usual compositions
        for t in [40.0, 20.0, 0.0] {
            cases.push((
                "usual compositions".to_string(),
                Kind::BonusOnly,
                t,
                vec![&[2, 2, 2][..], &[4, 2][..], &[3, 3][..], &[6][..]],
            ));
        }
        cases.push(("deliberately lax".into(), Kind::Lax, 0.0, vec![]));
        for (name, kind, t, compositions) in cases {
            let q = with_compositions(query(MatchMode::All, criteria_for(kind, t)), &compositions);
            let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
            let started = Instant::now();
            let page = solver.combinations_page(None, 50).unwrap();
            let ms = started.elapsed().as_secs_f64() * 1e3;
            println!(
                "| {sets} | {name}: {kind:?} >= {t} | {} | {} | {} | {} | {} | {} | {ms:.0} |",
                if compositions.is_empty() {
                    "all".to_string()
                } else {
                    compositions
                        .iter()
                        .map(|c| {
                            c.iter()
                                .map(|n| n.to_string())
                                .collect::<Vec<_>>()
                                .join("+")
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                },
                if page.order_complete { "yes" } else { "NO" },
                page.combinations.len(),
                page.has_more(),
                page.stats.states_processed,
                page.stats.transitions_considered,
            );
        }
    }
}

/// After the last-layer pruning (pre-closure review, second round): the cap-risk battery again.
/// Phase A runs with the production caps. Phase B re-runs the cases that reached a cap with a
/// roomy cap of this harness only (production caps untouched) to learn what completing costs and
/// how many Structural Combinations the query really has.
/// `cargo test --release -p engine --test equipment_generator_scale scale_cap_after_fix -- --ignored --nocapture`
#[test]
#[ignore = "measurement, not a gate"]
fn scale_cap_after_fix() {
    fn name(compositions: &[&[usize]]) -> String {
        if compositions.is_empty() {
            "all".to_string()
        } else {
            compositions
                .iter()
                .map(|c| {
                    c.iter()
                        .map(|n| n.to_string())
                        .collect::<Vec<_>>()
                        .join("+")
                })
                .collect::<Vec<_>>()
                .join(",")
        }
    }
    println!(
        "\n| sets | query | composition | caps | order_complete | combinations (limit) | more | DP states | transitions | pruned | ms |\n|---|---|---|---|---|---|---|---|---|---|---|"
    );
    let only: Option<usize> = std::env::var("SCALE_SETS")
        .ok()
        .and_then(|v| v.parse().ok());
    for sets in [20usize, 30, 40] {
        if only.is_some_and(|o| o != sets) {
            continue;
        }
        let definitions = scale_sets(sets, 0x5CA1E ^ sets as u64);
        let refs = refs_of(&definitions);
        let st = stats();
        let pool = catalogue_pool(&refs).unwrap();
        let mut cases: Vec<(String, Kind, f64, Vec<&[usize]>)> = vec![];
        for (kind, compositions) in [
            (Kind::BonusOnly, vec![&[2usize, 2, 2][..]]),
            (Kind::BonusOnly, vec![&[4, 2][..]]),
            (Kind::DirectPiece, vec![&[2, 2, 2][..]]),
            (Kind::Hybrid, vec![&[4, 2][..]]),
        ] {
            let t = pick_threshold(&definitions, kind, &compositions, 5);
            cases.push((format!("A selective {kind:?}"), kind, t, compositions));
        }
        let usual = || vec![&[2usize, 2, 2][..], &[4, 2][..], &[3, 3][..], &[6][..]];
        for t in [40.0, 20.0, 0.0] {
            cases.push(("A/B usual compositions".into(), Kind::BonusOnly, t, usual()));
        }
        for t in [100.0, 80.0, 60.0, 40.0] {
            cases.push(("B every composition".into(), Kind::BonusOnly, t, vec![]));
        }
        cases.push(("C lax".into(), Kind::Lax, 0.0, vec![]));
        let only_label = std::env::var("SCALE_LABEL").ok();
        for (label, kind, t, compositions) in cases {
            if only_label
                .as_ref()
                .is_some_and(|l| !label.contains(l.as_str()))
            {
                continue;
            }
            let q = with_compositions(query(MatchMode::All, criteria_for(kind, t)), &compositions);
            let solver = EquipmentSolver::new(&q, &pool, &refs, &st).unwrap();
            let started = Instant::now();
            let page = solver.combinations_page(None, 50).unwrap();
            let ms = started.elapsed().as_secs_f64() * 1e3;
            println!(
                "| {sets} | {label}: {kind:?} >= {t} | {} | production | {} | {} | {} | {} | {} | {} | {ms:.0} |",
                name(&compositions),
                if page.order_complete { "yes" } else { "NO" },
                page.combinations.len(),
                page.has_more(),
                page.stats.states_processed,
                page.stats.transitions_considered,
                page.stats.states_pruned,
            );
            if page.order_complete && std::env::var_os("SCALE_ALWAYS").is_none() {
                continue;
            }
            // Phase B: what would completing cost, and what does the query really have?
            let roomy = EquipmentSolver::new(&q, &pool, &refs, &st)
                .unwrap()
                .with_rank_caps(30_000_000, 4_000_000_000);
            let started = Instant::now();
            let ranking = roomy.combinations_page(None, 1).unwrap();
            let ms = started.elapsed().as_secs_f64() * 1e3;
            println!(
                "| {sets} | {label}: {kind:?} >= {t} | {} | roomy 30M states / 4000M transitions | {} | 1 | {} | {} | {} | {} | {ms:.0} |",
                name(&compositions),
                if ranking.order_complete { "yes" } else { "NO" },
                ranking.has_more(),
                ranking.stats.states_processed,
                ranking.stats.transitions_considered,
                ranking.stats.states_pruned,
            );
            if ranking.order_complete
                && ranking.stats.transitions_considered < 400_000_000
                && std::env::var_os("SCALE_COUNT").is_some()
            {
                let started = Instant::now();
                let all = roomy.combinations_page(None, 100_000).unwrap();
                let ms = started.elapsed().as_secs_f64() * 1e3;
                println!(
                    "| {sets} | {label}: {kind:?} >= {t} | {} | true output | {} | {} | {} | - | - | - | {ms:.0} |",
                    name(&compositions),
                    if all.order_complete { "yes" } else { "NO" },
                    all.combinations.len(),
                    all.has_more(),
                );
            }
        }
    }
}
