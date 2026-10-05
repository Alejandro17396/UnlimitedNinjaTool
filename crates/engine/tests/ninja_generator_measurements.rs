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
