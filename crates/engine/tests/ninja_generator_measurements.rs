//! Opt-in real-catalogue measurements; wall times are data, never CI assertions.
use domain::*;
use engine::{
    accessory_generator::{ContributionSource, Relevance},
    accessory_pool::AccessoryPool,
    equipment_pool::EquipmentPool,
    ninja_generator::*,
    semantic_filter::{Comparator, Criterion, MatchMode},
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
fn read<T: serde::de::DeserializeOwned>(directory: &Path) -> Vec<T> {
    let repo = directory
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(repo.join("data/intake/package/catalogue.json")).unwrap(),
    )
    .unwrap();
    manifest["content_files"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| {
            serde_json::from_str::<T>(
                &std::fs::read_to_string(
                    repo.join("data/intake/package").join(p.as_str().unwrap()),
                )
                .unwrap(),
            )
            .ok()
        })
        .collect()
}
fn req(stat: &str, value: f64) -> Criterion {
    Criterion {
        stat_id: stat.into(),
        kind: Some(
            if stat == "stat:speed" {
                "ADD_FLAT|ADDITIVE"
            } else {
                "ADD_PERCENT_POINTS|ADDITIVE"
            }
            .into(),
        ),
        comparator: Comparator::Gte,
        value,
    }
}
#[test]
#[ignore = "reported CC250/Attack50/Weaken40 query; run with --release --ignored --nocapture"]
fn reported_cc250_attack50_weaken40() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let n: Vec<NinjaDefinition> = read(&root.join("examples/ninjas"));
    let e: Vec<EquipmentSetDefinition> = read(&root.join("examples/equipment"));
    let a: Vec<AccessorySetDefinition> = read(&root.join("examples/accessories"));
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
    let q = NinjaGeneratorQuery {
        opponent: None,
        ninjas: NinjaPool {
            ninja_ids: n.iter().map(|n| n.id.clone()).collect(),
            awakenings: ["AW1", "AW2", "AW3"].map(|s| Stage(s.into())).to_vec(),
            natures: vec![
                Nature::Fire,
                Nature::Water,
                Nature::Earth,
                Nature::Wind,
                Nature::Thunder,
            ],
        },
        equipment: EquipmentPool {
            candidates: engine::equipment_pool::catalogue_pool(&er).unwrap(),
        },
        accessories: AccessoryPool {
            candidates: engine::accessory_pool::catalogue_pool(&ar).unwrap(),
        },
        compositions: vec![vec![6], vec![4, 2], vec![2, 2, 2]],
        accessory_scope: AccessorySearchScope::ActivePairs,
        accessory_source: ContributionSource::TotalAccessory,
        accessory_relevance: Relevance::AnyValid,
        match_mode: MatchMode::All,
        criteria: vec![
            req("stat:control_resistance", 250.0),
            req("stat:attack", 50.0),
            req("stat:weaken_enemy_attack", 40.0),
        ],
    };
    for label in [
        "all-default",
        "danzo-default",
        "jigen-default",
        "all-progressive",
    ] {
        if std::env::var("NINJA_SEARCH_MEASUREMENT_LABEL").is_ok_and(|selected| selected != label) {
            continue;
        }
        let mut query = q.clone();
        if label != "all-default" && label != "all-progressive" {
            query.ninjas.ninja_ids = n
                .iter()
                .filter(|n| {
                    if label == "danzo-default" {
                        n.name.contains("Danzo")
                    } else {
                        n.name == "Otsutsuki Jigen"
                    }
                })
                .map(|n| n.id.clone())
                .collect();
            assert_eq!(query.ninjas.ninja_ids.len(), 1);
        }
        let start = Instant::now();
        let mut batch_count = 0;
        let mut s = if label == "all-progressive" {
            let (n, e, a, stats) = (n.clone(), e.clone(), a.clone(), stats.clone());
            let mut task = SearchTask::spawn(move |execution| {
                NinjaSearch::build_progressive(
                    &SearchCatalogue {
                        ninjas: &n.iter().collect::<Vec<_>>(),
                        equipment: &e.iter().collect::<Vec<_>>(),
                        accessories: &a.iter().collect::<Vec<_>>(),
                        stats: &stats,
                    },
                    query,
                    &[],
                    SortLimits::default(),
                    execution,
                )
            });
            task.receive().unwrap();
            loop {
                batch_count += 1;
                if let BatchEvent::Finished(result) =
                    task.advance(DEFAULT_BATCH_OPERATIONS).unwrap()
                {
                    break *result.unwrap();
                }
            }
        } else {
            NinjaSearch::build(&c, query, SearchLimits::default()).unwrap()
        };
        if label == "all-progressive" {
            assert!(s.preflight.iter().all(|p| p.issue.is_none()));
        }
        println!(
            "MEASUREMENT {}",
            serde_json::json!({"label":label,"batch_count":batch_count,"statistics":s.statistics,"process_peak_bytes":process_peak_bytes()})
        );
        println!(
            "AUDIT {}",
            serde_json::json!({"label":label,"ms":start.elapsed().as_millis(),"work":s.work,"contexts":s.preflight.len(),"uncertified":s.preflight.iter().filter(|p|p.status=="NOT_CERTIFIED").count(),"first_issue":s.preflight.iter().find(|p|p.issue.is_some()),"ninjas":s.ninjas.iter().map(|r|serde_json::json!({"name":n.iter().find(|n|n.id==r.ninja_id).unwrap().name,"result":r})).collect::<Vec<_>>()})
        );
        for ninja in &n {
            if !["Otsutsuki Jigen", "Hokage Candidate Danzo"].contains(&ninja.name.as_str()) {
                continue;
            }
            println!(
                "CONTEXTS {}",
                serde_json::json!({"label":label,"name":ninja.name,"contexts":s.preflight.iter().filter(|p|p.context.character_id==ninja.id).collect::<Vec<_>>()})
            );
            if let Some(f) = s.families(&ninja.id, 0, 1).unwrap().first().cloned() {
                let p = s.profiles(f.id, 0, 1, SearchLimits::default()).unwrap();
                if let Some(p) = p.items.first() {
                    let builds = s
                        .concrete(f.id, p.id, BigCount::zero(), 1, SearchLimits::default())
                        .unwrap();
                    println!(
                        "WITNESS {}",
                        serde_json::json!({"label":label,"name":ninja.name,"profile":p,"build":builds.items.first()})
                    );
                    let mut witness = builds.items.first().unwrap().clone();
                    if ninja.name.contains("Danzo") {
                        witness.profile.nature = Nature::Earth;
                    }
                    let evaluated = engine::ninja_build::evaluate_ninja_build(
                        &engine::ninja_build::NinjaBuildInput {
                            ninja,
                            profile: &witness.profile,
                            equipment: Some(&witness.equipment),
                            accessories: Some(&witness.accessories),
                            equipment_sets: &er,
                            accessory_sets: &ar,
                            stats: &stats,
                        },
                    )
                    .unwrap();
                    assert!(evaluated.issues.is_empty());
                    let values: Vec<f64> = q
                        .criteria
                        .iter()
                        .map(|criterion| {
                            evaluated
                                .ledger
                                .iter()
                                .map(|b| &b.entry)
                                .filter(|entry| {
                                    engine::semantic_filter::ContributionKind {
                                        operation: entry.operation,
                                        stacking_rule: entry.stacking_rule.clone(),
                                        cap_policy: entry.cap_policy,
                                    }
                                    .id()
                                        == criterion.kind.as_ref().unwrap().as_str()
                                        && domain::contribution_applies_to_requirement(
                                            &entry.stat_id.0,
                                            &criterion.stat_id.0,
                                        )
                                })
                                .map(|entry| entry.value)
                                .sum()
                        })
                        .collect();
                    assert_eq!(values, vec![251.0, 55.0, 50.0]);
                    let count = &s
                        .ninjas
                        .iter()
                        .find(|r| r.ninja_id == ninja.id)
                        .unwrap()
                        .concrete_builds;
                    if let Some(value) = &count.value {
                        assert_eq!(value.decimal(), "30061878");
                    } else {
                        assert_eq!(
                            label, "all-default",
                            "individual and progressive results must be certified"
                        );
                    }
                    println!(
                        "CANONICAL {}",
                        serde_json::json!({"label":label,"name":ninja.name,"context":witness.profile,"values":values,"issues":evaluated.issues})
                    );
                }
            }
        }
    }
}

fn complete_reported_search(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    stats: &StatCatalogue,
    query: NinjaGeneratorQuery,
) -> NinjaSearch {
    let (n, e, a, stats) = (n.to_vec(), e.to_vec(), a.to_vec(), stats.clone());
    let mut task = SearchTask::spawn(move |execution| {
        NinjaSearch::build_progressive(
            &SearchCatalogue {
                ninjas: &n.iter().collect::<Vec<_>>(),
                equipment: &e.iter().collect::<Vec<_>>(),
                accessories: &a.iter().collect::<Vec<_>>(),
                stats: &stats,
            },
            query,
            &[],
            SortLimits::default(),
            execution,
        )
    });
    task.receive().unwrap();
    loop {
        if let BatchEvent::Finished(result) = task.advance(DEFAULT_BATCH_OPERATIONS).unwrap() {
            return *result.unwrap();
        }
    }
}

#[test]
#[ignore = "full 81-identity consistency audit; run with --release --ignored --nocapture"]
fn reported_all_individual_consistency() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let n: Vec<NinjaDefinition> = read(&root.join("examples/ninjas"));
    let e: Vec<EquipmentSetDefinition> = read(&root.join("examples/equipment"));
    let a: Vec<AccessorySetDefinition> = read(&root.join("examples/accessories"));
    let stats: StatCatalogue = serde_json::from_str(
        &std::fs::read_to_string(root.join("intake/package/stats.json")).unwrap(),
    )
    .unwrap();
    let q = NinjaGeneratorQuery {
        opponent: None,
        ninjas: NinjaPool {
            ninja_ids: n.iter().map(|n| n.id.clone()).collect(),
            awakenings: ["AW1", "AW2", "AW3"].map(|s| Stage(s.into())).to_vec(),
            natures: vec![
                Nature::Fire,
                Nature::Water,
                Nature::Earth,
                Nature::Wind,
                Nature::Thunder,
            ],
        },
        equipment: EquipmentPool {
            candidates: engine::equipment_pool::catalogue_pool(&e.iter().collect::<Vec<_>>())
                .unwrap(),
        },
        accessories: AccessoryPool {
            candidates: engine::accessory_pool::catalogue_pool(&a.iter().collect::<Vec<_>>())
                .unwrap(),
        },
        compositions: vec![vec![6], vec![4, 2], vec![2, 2, 2]],
        accessory_scope: AccessorySearchScope::ActivePairs,
        accessory_source: ContributionSource::TotalAccessory,
        accessory_relevance: Relevance::AnyValid,
        match_mode: MatchMode::All,
        criteria: vec![
            req("stat:control_resistance", 250.0),
            req("stat:attack", 50.0),
            req("stat:weaken_enemy_attack", 40.0),
        ],
    };
    let all = complete_reported_search(&n, &e, &a, &stats, q.clone());
    assert!(all.preflight.iter().all(|p| p.issue.is_none()));
    let normalize = |search: &NinjaSearch, id: &ContentId| {
        let mut offset = 0;
        let mut out = vec![];
        loop {
            let families = search.families(id, offset, 25).unwrap();
            let more = families.len() == 25;
            for mut family in families {
                family.id = 0;
                out.push(serde_json::to_value(family).unwrap());
            }
            if !more {
                break;
            }
            offset += 25;
        }
        out
    };
    for ninja in &n {
        let mut query = q.clone();
        query.ninjas.ninja_ids = vec![ninja.id.clone()];
        let start = Instant::now();
        let alone = complete_reported_search(&n, &e, &a, &stats, query);
        assert!(
            alone.preflight.iter().all(|p| p.issue.is_none()),
            "{}",
            ninja.name
        );
        let expected = all.ninjas.iter().find(|r| r.ninja_id == ninja.id).unwrap();
        assert_eq!(
            serde_json::to_value(expected).unwrap(),
            serde_json::to_value(&alone.ninjas[0]).unwrap(),
            "{}",
            ninja.name
        );
        assert_eq!(
            normalize(&all, &ninja.id),
            normalize(&alone, &ninja.id),
            "{}",
            ninja.name
        );
        println!(
            "INDIVIDUAL {}",
            serde_json::json!({"name":ninja.name,"ms":start.elapsed().as_millis(),"families":expected.families,"builds":expected.concrete_builds})
        );
    }
    println!(
        "ALL_INDIVIDUAL_CONSISTENCY {}",
        serde_json::json!({"identities":n.len(),"contexts":all.preflight.len(),"matched":true})
    );
}
#[test]
#[ignore = "real-catalogue benchmark; run with --release --ignored --nocapture"]
fn catalogue_search_and_lazy_recovery() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let n: Vec<NinjaDefinition> = read(&root.join("examples/ninjas"));
    let e: Vec<EquipmentSetDefinition> = read(&root.join("examples/equipment"));
    let a: Vec<AccessorySetDefinition> = read(&root.join("examples/accessories"));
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
    for (label, criteria, selection, reduced) in [
        ("universal-all", vec![], 0, false),
        (
            "damage50-all",
            vec![req("stat:damage_rate", 50.0)],
            0,
            false,
        ),
        (
            "damage90-all",
            vec![req("stat:damage_rate", 90.0)],
            0,
            false,
        ),
        (
            "damage90-support",
            vec![req("stat:damage_rate", 90.0)],
            1,
            false,
        ),
        (
            "damage300-subset",
            vec![req("stat:damage_rate", 300.0)],
            2,
            false,
        ),
        (
            "cc120-subset",
            vec![req("stat:control_resistance", 120.0)],
            2,
            false,
        ),
        (
            "cc220-subset",
            vec![req("stat:control_resistance", 220.0)],
            2,
            false,
        ),
        (
            "speed80000-subset",
            vec![req("stat:speed", 80000.0)],
            2,
            false,
        ),
        (
            "multi-subset",
            vec![
                req("stat:damage_rate", 160.0),
                req("stat:control_resistance", 200.0),
                req("stat:speed", 80000.0),
            ],
            2,
            false,
        ),
        ("small-pools", vec![req("stat:damage_rate", 90.0)], 2, true),
    ] {
        let mut equipment = engine::equipment_pool::catalogue_pool(&er).unwrap();
        let mut accessories = engine::accessory_pool::catalogue_pool(&ar).unwrap();
        if reduced {
            equipment.retain(|s| e.iter().take(3).any(|d| d.id == s.set_id));
            accessories.retain(|s| a.iter().take(3).any(|d| d.id == s.set_id));
        }
        let ids = n
            .iter()
            .filter(|n| selection != 1 || n.role == NinjaRole::Support)
            .take(if selection == 2 { 3 } else { usize::MAX })
            .map(|n| n.id.clone())
            .collect();
        let q = NinjaGeneratorQuery {
            opponent: None,
            ninjas: NinjaPool {
                ninja_ids: ids,
                awakenings: vec![Stage::default()],
                natures: vec![Nature::None],
            },
            equipment: EquipmentPool {
                candidates: equipment,
            },
            accessories: AccessoryPool {
                candidates: accessories,
            },
            compositions: engine::equipment_generator::possible_compositions(e.len()),
            accessory_scope: AccessorySearchScope::AllComplete,
            accessory_source: ContributionSource::TotalAccessory,
            accessory_relevance: Relevance::AnyValid,
            match_mode: MatchMode::All,
            criteria,
        };
        let start = Instant::now();
        let mut s = NinjaSearch::build(&c, q, SearchLimits::default()).unwrap();
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        let mut total = num_bigint::BigUint::default();
        let mut families = num_bigint::BigUint::default();
        let certified = s
            .ninjas
            .iter()
            .all(|n| n.concrete_builds.status == CountStatus::Exact);
        for n in &s.ninjas {
            if let Some(c) = &n.concrete_builds.value {
                total += &c.0
            }
            if let Some(c) = &n.families.value {
                families += &c.0
            }
        }
        let first = s
            .ninjas
            .iter()
            .find_map(|n| s.families(&n.ninja_id, 0, 1).unwrap().first().cloned());
        let mut profile_ms = None;
        let mut concrete_ms = None;
        let mut warm_ms = None;
        let mut index_status = "NO_FAMILIES".to_owned();
        let mut index_work = None;
        if let Some(f) = first {
            let start = Instant::now();
            let page = s.profiles(f.id, 0, 5, SearchLimits::default()).unwrap();
            profile_ms = Some(start.elapsed().as_secs_f64() * 1000.0);
            index_status = format!("{:?}", page.count.status);
            index_work = Some(page.work.clone());
            if let Some(p) = page.items.first() {
                let start = Instant::now();
                let page = s
                    .concrete(f.id, p.id, BigCount::zero(), 6, SearchLimits::default())
                    .unwrap();
                concrete_ms = Some(start.elapsed().as_secs_f64() * 1000.0);
                assert_eq!(
                    page.items.len(),
                    6.min(
                        page.count
                            .value
                            .as_ref()
                            .unwrap()
                            .decimal()
                            .parse::<usize>()
                            .unwrap_or(usize::MAX)
                    )
                );
                let start = Instant::now();
                s.concrete(f.id, p.id, BigCount::zero(), 6, SearchLimits::default())
                    .unwrap();
                warm_ms = Some(start.elapsed().as_secs_f64() * 1000.0);
            }
        }
        println!(
            "{}",
            serde_json::json!({"label":label,"candidate_ninjas":s.ninjas.len(),"contexts":s.preflight.len(),"baseline_satisfies":s.preflight.iter().filter(|p|p.baseline_satisfies).count(),"certified":certified,"families":if certified{Some(families.to_string())}else{None},"concrete_builds":if certified{Some(total.to_string())}else{None},"certified_contexts_subtotal":total.to_string(),"search_ms":ms,"first_profile_page_ms":profile_ms,"first_concrete_page_ms":concrete_ms,"warm_recovery_ms":warm_ms,"profile_count_status":index_status,"work":s.work,"index_work":index_work,"equipment_states_max":s.preflight.iter().filter_map(|p|p.equipment_states).max(),"accessory_states_max":s.preflight.iter().filter_map(|p|p.accessory_states).max(),"process_peak_working_set_bytes":process_peak_bytes()})
        );
    }
}
