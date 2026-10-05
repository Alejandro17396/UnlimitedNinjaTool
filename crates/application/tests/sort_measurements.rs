//! Opt-in release measurements of Sort Results on the production catalogue (docs/36). They print
//! what a sort costs next to the same Generate without one and assert nothing about time: the
//! limits of the sort (`MAX_SORT_KEYS`, `MAX_SORT_DIMS`) were decided from these numbers.
//!
//! cargo test --release -p application --test sort_measurements --offline -- --ignored --nocapture
use application::catalogue::*;
use domain::*;
use engine::accessory_generator::{
    AccessoryGeneratorQuery, AccessorySolver, ContributionSource, Relevance,
};
use engine::equipment_generator::{EquipmentSolver, GeneratorQuery};
use engine::semantic_filter::{Comparator, ContributionKind, Criterion, MatchMode};
use engine::sort_order::*;
use std::{path::Path, time::Instant};

const FLAT: &str = "ADD_FLAT|ADDITIVE";
const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";

fn production() -> CatalogueSnapshot {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone()
}
fn criterion(stat: &str, kind: &str, value: f64) -> Criterion {
    Criterion {
        stat_id: stat.into(),
        kind: Some(kind.into()),
        comparator: Comparator::Gte,
        value,
    }
}
fn key(stat: &str, kind: &str, direction: SortDirection) -> SortKey {
    SortKey {
        target: SortTarget::Stat {
            stat_id: stat.into(),
            kind: Some(kind.into()),
        },
        direction,
    }
}
fn defense(function: AggregateFunction, direction: SortDirection, kind: &str) -> SortKey {
    SortKey {
        target: SortTarget::Aggregate {
            group_id: "group:defense".into(),
            function,
            kind: Some(kind.into()),
        },
        direction,
    }
}
/// The kinds a stat can have, to choose measurable keys without guessing.
fn kinds_of(
    kinds: &std::collections::BTreeMap<StatId, std::collections::BTreeSet<ContributionKind>>,
    stat: &str,
) -> Vec<String> {
    kinds
        .get(&StatId(stat.into()))
        .map(|k| k.iter().map(|k| k.id()).collect())
        .unwrap_or_default()
}

#[test]
#[ignore = "release measurement"]
fn equipment_sort_costs() {
    let snapshot = production();
    let refs: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::EquipmentSetDefinition(d) => Some(d),
            _ => None,
        })
        .collect();
    let pool = engine::equipment_pool::catalogue_pool(&refs).unwrap();
    let kinds = engine::equipment_generator::generator_contribution_kinds(&refs).unwrap();
    for stat in [
        "stat:physical_defense",
        "stat:strategy_defense",
        "stat:control_resistance",
        "stat:speed",
        "stat:physical_attack",
        "stat:power",
        "stat:agility",
        "stat:damage_rate",
    ] {
        println!("kinds {stat}: {:?}", kinds_of(&kinds, stat));
    }
    let standard = vec![vec![6], vec![4, 2], vec![2, 2, 2]];
    let queries: [(&str, Criterion); 4] = [
        (
            "Damage Rate >= 100",
            criterion("stat:damage_rate", PERCENT, 100.0),
        ),
        ("Attack >= 0", criterion("stat:attack", PERCENT, 0.0)),
        ("Speed >= 0", criterion("stat:speed", FLAT, 0.0)),
        (
            "Physical Attack Flat >= 0",
            criterion("stat:physical_attack", FLAT, 0.0),
        ),
    ];
    let pd = |d| key("stat:physical_defense", PERCENT, d);
    let sorts: Vec<(&str, Vec<SortKey>)> = vec![
        ("no sort", vec![]),
        ("PhysDef% DESC", vec![pd(SortDirection::Desc)]),
        (
            "Defense Lowest% DESC",
            vec![defense(
                AggregateFunction::Lowest,
                SortDirection::Desc,
                PERCENT,
            )],
        ),
        (
            "Defense Lowest% DESC, CC Res% DESC",
            vec![
                defense(AggregateFunction::Lowest, SortDirection::Desc, PERCENT),
                key("stat:control_resistance", PERCENT, SortDirection::Desc),
            ],
        ),
        (
            "Highest, Lowest, Speed flat, Power flat (4 keys, 5-6 dims)",
            vec![
                defense(AggregateFunction::Highest, SortDirection::Desc, PERCENT),
                defense(AggregateFunction::Lowest, SortDirection::Asc, PERCENT),
                key("stat:speed", FLAT, SortDirection::Desc),
                key("stat:power", FLAT, SortDirection::Desc),
            ],
        ),
        (
            "4 piece-fed flat keys (Phys Atk, Speed, Power, Agility)",
            vec![
                key("stat:physical_attack", FLAT, SortDirection::Desc),
                key("stat:speed", FLAT, SortDirection::Desc),
                key("stat:power", FLAT, SortDirection::Desc),
                key("stat:agility", FLAT, SortDirection::Desc),
            ],
        ),
    ];
    for (name, c) in queries {
        let q = GeneratorQuery {
            criteria: vec![c],
            match_mode: MatchMode::All,
            compositions: standard.clone(),
        };
        println!("== Equipment · {name}");
        for (label, sort) in &sorts {
            let start = Instant::now();
            let solver = match EquipmentSolver::new_sorted(&q, sort, &pool, &refs, &snapshot.stats)
            {
                Ok(s) => s,
                Err(e) => {
                    println!("   {label:<60} refused: {e}");
                    continue;
                }
            };
            let rank = solver.rank().unwrap();
            println!(
                "   {label:<60} {:>9.1} ms | structures {:>7} | complete {} | states {:>9}",
                start.elapsed().as_secs_f64() * 1000.0,
                rank.len(),
                rank.is_complete(),
                rank.stats().states_processed
            );
        }
    }
}

#[test]
#[ignore = "release measurement"]
fn accessory_sort_costs() {
    let snapshot = production();
    let refs: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::AccessorySetDefinition(d) => Some(d),
            _ => None,
        })
        .collect();
    let pool = engine::accessory_pool::catalogue_pool(&refs).unwrap();
    let kinds = engine::accessory_generator::accessory_generator_kinds(
        &refs,
        ContributionSource::TotalAccessory,
    )
    .unwrap();
    for stat in [
        "stat:physical_defense",
        "stat:strategy_defense",
        "stat:control_resistance",
        "stat:agility",
        "stat:attack",
        "stat:damage_rate",
    ] {
        println!("kinds {stat}: {:?}", kinds_of(&kinds, stat));
    }
    let queries: [(&str, Criterion); 2] = [
        (
            "CC Resistance >= 60",
            criterion("stat:cc_resistance", PERCENT, 60.0),
        ),
        (
            "CC Resistance >= 100",
            criterion("stat:cc_resistance", PERCENT, 100.0),
        ),
    ];
    let sorts: Vec<(&str, Vec<SortKey>)> = vec![
        ("no sort", vec![]),
        (
            "PhysDef% DESC",
            vec![key("stat:physical_defense", PERCENT, SortDirection::Desc)],
        ),
        (
            "Defense Lowest% DESC",
            vec![defense(
                AggregateFunction::Lowest,
                SortDirection::Desc,
                PERCENT,
            )],
        ),
        (
            "Defense Lowest% DESC, Damage Rate% DESC",
            vec![
                defense(AggregateFunction::Lowest, SortDirection::Desc, PERCENT),
                key("stat:damage_rate", PERCENT, SortDirection::Desc),
            ],
        ),
        (
            "Highest, Lowest, Damage Rate%, Attack% (4 keys, 4 dims)",
            vec![
                defense(AggregateFunction::Highest, SortDirection::Desc, PERCENT),
                defense(AggregateFunction::Lowest, SortDirection::Asc, PERCENT),
                key("stat:damage_rate", PERCENT, SortDirection::Desc),
                key("stat:attack", PERCENT, SortDirection::Desc),
            ],
        ),
    ];
    for source in [
        ContributionSource::SetBonuses,
        ContributionSource::TotalAccessory,
    ] {
        for (name, c) in &queries {
            let q = AccessoryGeneratorQuery {
                criteria: vec![c.clone()],
                match_mode: MatchMode::All,
                source,
                relevance: Relevance::AnyValid,
            };
            println!("== Accessories · {source:?} · {name}");
            for (label, sort) in &sorts {
                let start = Instant::now();
                let solver =
                    match AccessorySolver::new_sorted(&q, sort, &pool, &refs, &snapshot.stats) {
                        Ok(s) => s,
                        Err(e) => {
                            println!("   {label:<60} refused: {e}");
                            continue;
                        }
                    };
                let rank = solver.rank().unwrap();
                println!(
                    "   {label:<60} {:>9.1} ms | structures {:>8} | complete {} | states {:>9}",
                    start.elapsed().as_secs_f64() * 1000.0,
                    rank.len(),
                    rank.is_complete(),
                    rank.stats().states_processed
                );
            }
        }
    }
}

/// The costliest orders the limits admit: piece-fed (flat) dimensions multiply the states the
/// ranking tells apart, bonus-fed (percentage) ones do not.
#[test]
#[ignore = "release measurement"]
fn worst_case_orders() {
    let snapshot = production();
    let refs: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::EquipmentSetDefinition(d) => Some(d),
            _ => None,
        })
        .collect();
    let pool = engine::equipment_pool::catalogue_pool(&refs).unwrap();
    let standard = vec![vec![6], vec![4, 2], vec![2, 2, 2]];
    let flat_defense = |f| defense(f, SortDirection::Desc, FLAT);
    let orders: Vec<(&str, Vec<SortKey>)> = vec![
        (
            "Defense Highest flat (2 dims) + Speed + Power + Agility = 5 piece dims",
            vec![
                flat_defense(AggregateFunction::Highest),
                key("stat:speed", FLAT, SortDirection::Desc),
                key("stat:power", FLAT, SortDirection::Desc),
                key("stat:agility", FLAT, SortDirection::Desc),
            ],
        ),
        (
            "Defense Highest flat + Lowest flat (2 dims) + Speed + Power = 4 piece dims",
            vec![
                flat_defense(AggregateFunction::Highest),
                flat_defense(AggregateFunction::Lowest),
                key("stat:speed", FLAT, SortDirection::Desc),
                key("stat:power", FLAT, SortDirection::Desc),
            ],
        ),
        (
            "Speed + Power + Agility (3 piece dims)",
            vec![
                key("stat:speed", FLAT, SortDirection::Desc),
                key("stat:power", FLAT, SortDirection::Desc),
                key("stat:agility", FLAT, SortDirection::Desc),
            ],
        ),
        (
            "Speed + Power (2 piece dims)",
            vec![
                key("stat:speed", FLAT, SortDirection::Desc),
                key("stat:power", FLAT, SortDirection::Desc),
            ],
        ),
    ];
    for (name, c) in [
        ("Attack >= 0", criterion("stat:attack", PERCENT, 0.0)),
        (
            "Physical Attack Flat >= 0",
            criterion("stat:physical_attack", FLAT, 0.0),
        ),
    ] {
        let q = GeneratorQuery {
            criteria: vec![c],
            match_mode: MatchMode::All,
            compositions: standard.clone(),
        };
        println!("== Equipment worst · {name}");
        for (label, sort) in &orders {
            let start = Instant::now();
            let solver =
                EquipmentSolver::new_sorted(&q, sort, &pool, &refs, &snapshot.stats).unwrap();
            let rank = solver.rank().unwrap();
            println!(
                "   {label:<80} {:>9.1} ms | structures {:>7} | complete {} | states {:>9}",
                start.elapsed().as_secs_f64() * 1000.0,
                rank.len(),
                rank.is_complete(),
                rank.stats().states_processed
            );
        }
    }
    let refs: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::AccessorySetDefinition(d) => Some(d),
            _ => None,
        })
        .collect();
    let pool = engine::accessory_pool::catalogue_pool(&refs).unwrap();
    let q = AccessoryGeneratorQuery {
        criteria: vec![criterion("stat:cc_resistance", PERCENT, 60.0)],
        match_mode: MatchMode::All,
        source: ContributionSource::TotalAccessory,
        relevance: Relevance::AnyValid,
    };
    let orders: Vec<(&str, Vec<SortKey>)> = vec![
        (
            "Agility + Force + Chakra + Power flat (4 piece dims)",
            vec![
                key("stat:agility", FLAT, SortDirection::Desc),
                key("stat:force", FLAT, SortDirection::Desc),
                key("stat:chakra", FLAT, SortDirection::Desc),
                key("stat:power", FLAT, SortDirection::Desc),
            ],
        ),
        (
            "Agility + Force (2 piece dims)",
            vec![
                key("stat:agility", FLAT, SortDirection::Desc),
                key("stat:force", FLAT, SortDirection::Desc),
            ],
        ),
    ];
    println!("== Accessories worst · TotalAccessory · CC Resistance >= 60");
    for (label, sort) in &orders {
        let start = Instant::now();
        let solver = AccessorySolver::new_sorted(&q, sort, &pool, &refs, &snapshot.stats).unwrap();
        let rank = solver.rank().unwrap();
        println!(
            "   {label:<80} {:>9.1} ms | structures {:>8} | complete {} | states {:>9}",
            start.elapsed().as_secs_f64() * 1000.0,
            rank.len(),
            rank.is_complete(),
            rank.stats().states_processed
        );
    }
}
