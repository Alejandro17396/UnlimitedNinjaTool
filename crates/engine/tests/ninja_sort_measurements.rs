//! Opt-in real-catalogue measurements of Order Results; wall times are data, never CI assertions.
//! Every row compares the order against Generate without any order over the same query.
use domain::*;
use engine::{
    accessory_generator::{ContributionSource, Relevance},
    accessory_pool::AccessoryPool,
    equipment_pool::EquipmentPool,
    ninja_generator::*,
    semantic_filter::{Comparator, Criterion, MatchMode},
    sort_order::{AggregateFunction, SortDirection, SortKey, SortTarget},
};
use std::{path::Path, time::Instant};

#[cfg(windows)]
fn process_peak_bytes() -> usize {
    #[repr(C)]
    struct Counters {
        cb: u32,
        faults: u32,
        peak: usize,
        working: usize,
        paged_peak: usize,
        paged: usize,
        nonpaged_peak: usize,
        nonpaged: usize,
        pagefile: usize,
        pagefile_peak: usize,
        private: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
    }
    #[link(name = "psapi")]
    unsafe extern "system" {
        fn GetProcessMemoryInfo(
            process: *mut std::ffi::c_void,
            counters: *mut Counters,
            size: u32,
        ) -> i32;
    }
    let mut c = Counters {
        cb: std::mem::size_of::<Counters>() as u32,
        faults: 0,
        peak: 0,
        working: 0,
        paged_peak: 0,
        paged: 0,
        nonpaged_peak: 0,
        nonpaged: 0,
        pagefile: 0,
        pagefile_peak: 0,
        private: 0,
    };
    unsafe {
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut c,
            std::mem::size_of::<Counters>() as u32,
        );
    }
    c.peak
}
#[cfg(not(windows))]
fn process_peak_bytes() -> usize {
    0
}
fn read<T: serde::de::DeserializeOwned>(root: &Path) -> Vec<T> {
    let manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("intake/package/catalogue.json")).unwrap(),
    )
    .unwrap();
    manifest["content_files"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| {
            serde_json::from_str::<T>(
                &std::fs::read_to_string(root.join("intake/package").join(p.as_str().unwrap()))
                    .unwrap(),
            )
            .ok()
        })
        .collect()
}
const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";
const FLAT: &str = "ADD_FLAT|ADDITIVE";
fn req(stat: &str, kind: &str, value: f64) -> Criterion {
    Criterion {
        stat_id: stat.into(),
        kind: Some(kind.into()),
        comparator: Comparator::Gte,
        value,
    }
}
fn stat(stat: &str, kind: &str, desc: bool) -> SortKey {
    SortKey {
        target: SortTarget::Stat {
            stat_id: StatId(stat.into()),
            kind: Some(kind.into()),
        },
        direction: if desc {
            SortDirection::Desc
        } else {
            SortDirection::Asc
        },
    }
}
fn defense(function: AggregateFunction, kind: &str, desc: bool) -> SortKey {
    SortKey {
        target: SortTarget::Aggregate {
            group_id: "group:defense".into(),
            function,
            kind: Some(kind.into()),
        },
        direction: if desc {
            SortDirection::Desc
        } else {
            SortDirection::Asc
        },
    }
}

#[test]
#[ignore = "real-catalogue benchmark; run with --release --ignored --nocapture"]
fn order_results_against_generate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let n: Vec<NinjaDefinition> = read(&root);
    let e: Vec<EquipmentSetDefinition> = read(&root);
    let a: Vec<AccessorySetDefinition> = read(&root);
    let nr: Vec<_> = n.iter().collect();
    let er: Vec<_> = e.iter().collect();
    let ar: Vec<_> = a.iter().collect();
    let stats: StatCatalogue = serde_json::from_str(
        &std::fs::read_to_string(root.join("intake/package/stats.json")).unwrap(),
    )
    .unwrap();
    let c = SearchCatalogue {
        ninjas: &nr,
        equipment: &er,
        accessories: &ar,
        stats: &stats,
    };
    assert_eq!((n.len(), e.len(), a.len()), (81, 55, 49));
    let only = std::env::var("SORT_BENCH_ONLY").ok();
    let all_stages: Vec<Stage> = {
        let mut v: Vec<Stage> = n
            .iter()
            .flat_map(|d| engine::available_awakening_stages(d).unwrap())
            .collect();
        v.sort();
        v.dedup();
        v
    };
    // (label, ninjas, awakenings, natures)
    let universes: Vec<(&str, usize, Vec<Stage>, Vec<Nature>)> = vec![
        ("1-ninja", 1, vec![Stage::default()], vec![Nature::None]),
        ("81-ninjas", 81, vec![Stage::default()], vec![Nature::None]),
        (
            "10-ninjas-all-contexts",
            10,
            all_stages.clone(),
            Nature::ALL.to_vec(),
        ),
        (
            "81-ninjas-all-contexts",
            81,
            all_stages.clone(),
            Nature::ALL.to_vec(),
        ),
    ];
    // Orders built to make the Pareto frontier as large as the data allows: opposite directions
    // over the same Defense members (no dominance), and several flat dimensions at once.
    let stress: Vec<(&str, Vec<SortKey>)> = vec![
        (
            "Highest flat DESC + Lowest flat ASC",
            vec![
                defense(AggregateFunction::Highest, FLAT, true),
                defense(AggregateFunction::Lowest, FLAT, false),
            ],
        ),
        (
            "Lowest flat DESC + Phys Def flat ASC",
            vec![
                defense(AggregateFunction::Lowest, FLAT, true),
                stat("stat:physical_defense", FLAT, false),
            ],
        ),
        (
            "Lowest flat DESC + Strat Def flat ASC + Speed",
            vec![
                defense(AggregateFunction::Lowest, FLAT, true),
                stat("stat:strategy_defense", FLAT, false),
                stat("stat:speed", FLAT, true),
            ],
        ),
        (
            "Highest flat, Lowest pct, Speed, Power (flat)",
            vec![
                defense(AggregateFunction::Highest, FLAT, true),
                defense(AggregateFunction::Lowest, PERCENT, false),
                stat("stat:speed", FLAT, true),
                stat("stat:power", FLAT, false),
            ],
        ),
        (
            "Lowest flat DESC, 3 flat stats DESC",
            vec![
                defense(AggregateFunction::Lowest, FLAT, true),
                stat("stat:speed", FLAT, true),
                stat("stat:power", FLAT, true),
                stat("stat:physical_attack", FLAT, true),
            ],
        ),
    ];
    let key_sets: Vec<(&str, Vec<SortKey>)> = if std::env::var("SORT_BENCH_STRESS").is_ok() {
        stress
    } else {
        default_key_sets()
    };
    let criteria_sets: Vec<(&str, Vec<Criterion>)> = vec![
        ("no requirement", vec![]),
        (
            "Damage Rate >= 90",
            vec![req("stat:damage_rate", PERCENT, 90.0)],
        ),
    ];
    println!(
        "{:<24} {:<18} {:<44} {:>9} {:>9} {:>6} {:>8} {:>9} {:>10} {:>9} {:>12} {:>7} {:>5}  status",
        "universe",
        "requirement",
        "order",
        "gen ms",
        "order ms",
        "x",
        "applied",
        "states",
        "transit.",
        "cands",
        "compar.",
        "front",
        "MiB"
    );
    for (ulabel, count, awakenings, natures) in &universes {
        if only
            .as_ref()
            .is_some_and(|o| !o.split(',').any(|x| x == *ulabel))
        {
            continue;
        }
        for (clabel, criteria) in &criteria_sets {
            let query = NinjaGeneratorQuery {
                opponent: None,
                ninjas: NinjaPool {
                    ninja_ids: n.iter().take(*count).map(|d| d.id.clone()).collect(),
                    awakenings: awakenings.clone(),
                    natures: natures.clone(),
                },
                equipment: EquipmentPool {
                    candidates: engine::equipment_pool::catalogue_pool(&er).unwrap(),
                },
                accessories: AccessoryPool {
                    candidates: engine::accessory_pool::catalogue_pool(&ar).unwrap(),
                },
                compositions: engine::equipment_generator::possible_compositions(e.len()),
                accessory_scope: AccessorySearchScope::AllComplete,
                accessory_source: ContributionSource::TotalAccessory,
                accessory_relevance: Relevance::AnyValid,
                match_mode: MatchMode::All,
                criteria: criteria.clone(),
            };
            let started = Instant::now();
            let plain = NinjaSearch::build(&c, query.clone(), SearchLimits::default()).unwrap();
            let generate_ms = started.elapsed().as_secs_f64() * 1000.0;
            let certified = plain
                .ninjas
                .iter()
                .filter(|x| x.concrete_builds.status == CountStatus::Exact)
                .count();
            println!(
                "{:<24} {:<18} {:<44} {:>9.0} {:>9} {:>6} {:>8} {:>9} {:>10} {:>9} {:>12} {:>7} {:>5.0}  {certified}/{} identities certified by Generate",
                ulabel,
                clabel,
                "(Generate, no order)",
                generate_ms,
                "-",
                "-",
                "-",
                plain.work.states,
                plain.work.transitions,
                "-",
                "-",
                "-",
                process_peak_bytes() as f64 / 1_048_576.0,
                plain.ninjas.len()
            );
            for (klabel, keys) in &key_sets {
                if keys.is_empty() {
                    continue;
                }
                let started = Instant::now();
                match NinjaSearch::build_sorted(
                    &c,
                    query.clone(),
                    keys,
                    SearchLimits::default(),
                    SortLimits::default(),
                ) {
                    Ok(sorted) => {
                        let ms = started.elapsed().as_secs_f64() * 1000.0;
                        let ranked = sorted
                            .ninjas
                            .iter()
                            .filter(|x| x.rank.as_ref().is_some_and(|r| r.exact))
                            .count();
                        println!(
                            "{:<24} {:<18} {:<44} {:>9.0} {:>9.0} {:>6.2} {:>8} {:>9} {:>10} {:>9} {:>12} {:>7} {:>5.0}  {}",
                            ulabel,
                            clabel,
                            klabel,
                            generate_ms,
                            ms,
                            ms / generate_ms,
                            sorted.order.applied,
                            sorted.order.work.states,
                            sorted.order.work.transitions,
                            sorted.order.work.candidates,
                            sorted.order.work.comparisons,
                            sorted.order.work.largest_frontier,
                            process_peak_bytes() as f64 / 1_048_576.0,
                            match (sorted.order.applied, sorted.order.code) {
                                (true, _) => format!("{ranked} identities ranked exactly"),
                                (false, code) => format!("NOT APPLIED {code:?}"),
                            }
                        );
                    }
                    Err(error) => {
                        println!("{ulabel:<24} {clabel:<18} {klabel:<44} {}", error.message)
                    }
                }
            }
        }
    }
}
fn default_key_sets() -> Vec<(&'static str, Vec<SortKey>)> {
    vec![
        ("0 keys", vec![]),
        (
            "1 pct (CC Res)",
            vec![stat("stat:control_resistance", PERCENT, true)],
        ),
        ("1 flat (Speed)", vec![stat("stat:speed", FLAT, true)]),
        ("1 flat ASC (Speed)", vec![stat("stat:speed", FLAT, false)]),
        (
            "2 keys (CC pct, Speed flat)",
            vec![
                stat("stat:control_resistance", PERCENT, true),
                stat("stat:speed", FLAT, true),
            ],
        ),
        (
            "3 keys (CC pct, Damage pct, Speed flat)",
            vec![
                stat("stat:control_resistance", PERCENT, true),
                stat("stat:damage_rate", PERCENT, true),
                stat("stat:speed", FLAT, true),
            ],
        ),
        (
            "4 keys (CC, Damage, Speed, Power flat)",
            vec![
                stat("stat:control_resistance", PERCENT, true),
                stat("stat:damage_rate", PERCENT, true),
                stat("stat:speed", FLAT, true),
                stat("stat:power", FLAT, true),
            ],
        ),
        (
            "Defense Highest pct DESC",
            vec![defense(AggregateFunction::Highest, PERCENT, true)],
        ),
        (
            "Defense Lowest pct DESC",
            vec![defense(AggregateFunction::Lowest, PERCENT, true)],
        ),
        (
            "Defense Highest flat DESC",
            vec![defense(AggregateFunction::Highest, FLAT, true)],
        ),
        (
            "Defense Lowest flat DESC",
            vec![defense(AggregateFunction::Lowest, FLAT, true)],
        ),
        (
            "Defense Lowest flat, CC, Phys Attack flat",
            vec![
                defense(AggregateFunction::Lowest, FLAT, true),
                stat("stat:control_resistance", PERCENT, true),
                stat("stat:physical_attack", FLAT, true),
            ],
        ),
        (
            "Defense Lowest pct, CC, Speed (3 keys)",
            vec![
                defense(AggregateFunction::Lowest, PERCENT, true),
                stat("stat:control_resistance", PERCENT, true),
                stat("stat:speed", FLAT, true),
            ],
        ),
    ]
}
