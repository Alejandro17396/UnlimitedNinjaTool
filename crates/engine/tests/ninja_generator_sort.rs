//! Order Results of the Ninja Generator, against complete enumeration.
//!
//! Every ranking the engine reports is checked against the canonical evaluator: each Family's
//! enumerated builds are evaluated one by one, their sort vectors are computed from the ledger and
//! the best one must be the Family's rank, the identity's rank must be the best of its Families and
//! the listings must be the default listings stably sorted by those ranks. Generate itself (what is
//! valid, how many builds, how it is certified, profiles and concrete builds) must be identical
//! with and without any order.
#[path = "accessory_support/mod.rs"]
mod acc;
#[path = "support/mod.rs"]
mod eq;
use domain::*;
use engine::{
    accessory_generator::{ContributionSource, Relevance},
    accessory_pool::AccessoryPool,
    equipment_pool::EquipmentPool,
    ninja_build::{ContributionSource as Origin, NinjaBuildInput, evaluate_ninja_build},
    ninja_generator::*,
    semantic_filter::{Comparator, Criterion, MatchMode},
    sort_order::{AggregateFunction, SortDirection, SortKey, SortTarget},
};
use serde_json::json;
use std::collections::BTreeMap;

const PERCENT: &str = eq::PERCENT;
const FLAT: &str = eq::FLAT;

// ---- The world ------------------------------------------------------------------------------
struct World {
    ninjas: Vec<NinjaDefinition>,
    equipment: Vec<EquipmentSetDefinition>,
    accessories: Vec<AccessorySetDefinition>,
    stats: StatCatalogue,
}
fn ninja_json(id: &str, combat: Option<&str>, effects: &[(&str, f64)]) -> NinjaDefinition {
    let effects: Vec<_> = effects
        .iter()
        .enumerate()
        .map(|(i, (stat, value))| eq::own(&format!("effect:{id}:{i}"), &[(stat, eq::PCT, *value)]))
        .collect();
    serde_json::from_value(json!({
        "schema_version": "0.4", "id": id, "name": id, "role": "ASSAULTER", "combat_type": combat,
        "base_attributes": null,
        "talent": {"name": "Static", "effects": effects},
        "talent_awakenings": [{"stage": "AW1", "operations": [{"type": "ADD_EFFECT_GROUP", "group_id": "aw",
            "effects": [eq::own(&format!("effect:{id}:aw"), &[("stat:strategy_defense", eq::PCT, 11.0)])]}]}],
        "skills": []
    }))
    .unwrap()
}
fn p_piece(slot: usize, _w: usize, _stage: usize, _salt: u64) -> Option<(&'static str, f64)> {
    Some(match slot {
        0 => ("stat:physical_attack", 50.0),
        1 => ("stat:physical_defense", 30.0),
        2 => ("stat:physical_defense", 20.0),
        3 => ("stat:strategy_defense", 10.0),
        4 => ("stat:speed", 5.0),
        _ => ("stat:power", 7.0),
    })
}
fn q_piece(slot: usize, _w: usize, _stage: usize, _salt: u64) -> Option<(&'static str, f64)> {
    Some(match slot {
        0 => ("stat:physical_attack", 20.0),
        1 => ("stat:strategy_defense", 40.0),
        2 => ("stat:strategy_defense", 15.0),
        3 => ("stat:physical_defense", 25.0),
        4 => ("stat:speed", 9.0),
        _ => ("stat:power", 3.0),
    })
}
fn a0_piece(slot: usize, _stage: usize, _salt: u64) -> Option<Vec<(&'static str, f64)>> {
    Some(vec![("stat:physical_defense", 1.0 + slot as f64 * 0.5)])
}
fn a1_piece(_slot: usize, _stage: usize, _salt: u64) -> Option<Vec<(&'static str, f64)>> {
    Some(vec![("stat:strategy_defense", 2.0)])
}
fn equipment_spec(
    id: &str,
    piece: eq::PieceFn,
    bonuses: Vec<eq::BonusSpec>,
) -> EquipmentSetDefinition {
    eq::SetSpec {
        id: id.into(),
        stages: vec!["BASE".into()],
        source: 0,
        weapons: 1,
        slots: vec![1, 2, 3, 4, 5],
        piece,
        salt: 0,
        bonuses,
    }
    .build()
}
fn world() -> World {
    let equipment = vec![
        equipment_spec(
            "p",
            p_piece,
            vec![
                eq::bonus_at(
                    2,
                    0,
                    vec![eq::action("stat:physical_defense", eq::PCT, 6.0)],
                ),
                eq::bonus_at(
                    4,
                    0,
                    vec![eq::action("stat:strategy_defense", eq::PCT, 8.0)],
                ),
                eq::bonus_at(
                    6,
                    0,
                    vec![eq::action("stat:control_resistance", eq::PCT, 12.0)],
                ),
            ],
        ),
        equipment_spec(
            "q",
            q_piece,
            vec![
                eq::bonus_at(
                    2,
                    0,
                    vec![eq::action("stat:control_resistance", eq::PCT, 10.0)],
                ),
                eq::bonus_at(
                    4,
                    0,
                    vec![eq::action("stat:physical_defense", eq::PCT, 5.0)],
                ),
                eq::bonus_at(
                    6,
                    0,
                    vec![eq::action("stat:strategy_defense", eq::PCT, 9.0)],
                ),
            ],
        ),
    ];
    let mut a0 = acc::set("a0", &["BASE"], 0);
    a0.piece = a0_piece;
    a0.pairs = (0..4)
        .map(|p| {
            acc::pair_at(
                p,
                0,
                vec![acc::action("stat:physical_defense", acc::PCT, 3.0)],
            )
        })
        .collect();
    a0.fulls = vec![acc::full_at(
        0,
        vec![acc::action("stat:control_resistance", acc::PCT, 9.0)],
    )];
    let mut a1 = acc::set("a1", &["BASE"], 0);
    a1.piece = a1_piece;
    a1.pairs = (0..4)
        .map(|p| {
            acc::pair_at(
                p,
                0,
                vec![acc::action("stat:strategy_defense", acc::PCT, 4.0)],
            )
        })
        .collect();
    World {
        ninjas: vec![
            ninja_json(
                "ninja:n1",
                Some("TAIJUTSU"),
                &[
                    ("stat:control_resistance", 20.0),
                    ("stat:physical_defense", 5.0),
                ],
            ),
            ninja_json(
                "ninja:n2",
                Some("TAIJUTSU"),
                &[("stat:strategy_defense", 7.0)],
            ),
            ninja_json("ninja:n3", Some("TAIJUTSU"), &[]),
        ],
        equipment,
        accessories: vec![a0.build(), a1.build()],
        stats: eq::stats(),
    }
}
fn crit(stat: &str, kind: &str, cmp: Comparator, value: f64) -> Criterion {
    eq::crit(stat, Some(kind), cmp, value)
}
fn query(w: &World, ids: &[&str], criteria: Vec<Criterion>) -> NinjaGeneratorQuery {
    NinjaGeneratorQuery {
        opponent: None,
        ninjas: NinjaPool {
            ninja_ids: ids.iter().map(|i| ContentId((*i).into())).collect(),
            awakenings: vec![Stage("BASE".into())],
            natures: vec![Nature::None],
        },
        equipment: EquipmentPool {
            candidates: eq::pool_of(&w.equipment),
        },
        accessories: AccessoryPool {
            candidates: acc::pool_of(&w.accessories),
        },
        compositions: vec![vec![6], vec![4, 2], vec![3, 3]],
        accessory_scope: AccessorySearchScope::ActivePairs,
        accessory_source: ContributionSource::TotalAccessory,
        accessory_relevance: Relevance::AnyValid,
        match_mode: MatchMode::All,
        criteria,
    }
}
fn build_with(
    w: &World,
    q: &NinjaGeneratorQuery,
    sort: &[SortKey],
    limits: SortLimits,
) -> Result<NinjaSearch, NinjaGeneratorError> {
    let nr: Vec<_> = w.ninjas.iter().collect();
    let er = eq::refs_of(&w.equipment);
    let ar = acc::refs_of(&w.accessories);
    NinjaSearch::build_sorted(
        &SearchCatalogue {
            ninjas: &nr,
            equipment: &er,
            accessories: &ar,
            stats: &w.stats,
        },
        q.clone(),
        sort,
        SearchLimits::default(),
        limits,
    )
}
fn build(w: &World, q: &NinjaGeneratorQuery, sort: &[SortKey]) -> NinjaSearch {
    build_with(w, q, sort, SortLimits::default()).unwrap()
}

// ---- Sort keys ------------------------------------------------------------------------------
fn direction(desc: bool) -> SortDirection {
    if desc {
        SortDirection::Desc
    } else {
        SortDirection::Asc
    }
}
fn stat(stat: &str, kind: &str, desc: bool) -> SortKey {
    SortKey {
        target: SortTarget::Stat {
            stat_id: StatId(stat.into()),
            kind: Some(kind.into()),
        },
        direction: direction(desc),
    }
}
fn defense(function: AggregateFunction, kind: &str, desc: bool) -> SortKey {
    SortKey {
        target: SortTarget::Aggregate {
            group_id: "group:defense".into(),
            function,
            kind: Some(kind.into()),
        },
        direction: direction(desc),
    }
}

// ---- The oracle -----------------------------------------------------------------------------
type Values = Vec<Option<i64>>;
fn units(v: Option<f64>) -> Option<i64> {
    v.map(|v| (v * 1_000_000.0).round() as i64)
}
/// The total of one stat and contribution type of a build, from the canonical ledger.
fn total(
    result: &engine::ninja_build::NinjaBuildResult,
    source: ContributionSource,
    stat: &str,
    kind: &str,
) -> Option<f64> {
    let values: Vec<f64> = result
        .ledger
        .iter()
        .filter(|l| match &l.source {
            Origin::Accessory(b) => {
                source == ContributionSource::TotalAccessory || b.piece_id.is_none()
            }
            _ => true,
        })
        .filter(|l| {
            l.entry.operation != Operation::MultiplyCurrent
                && l.entry
                    .stacking_rule
                    .as_deref()
                    .is_none_or(|s| s == "ADDITIVE")
                && (engine::semantic_filter::ContributionKind {
                    operation: l.entry.operation,
                    stacking_rule: l.entry.stacking_rule.clone(),
                    cap_policy: l.entry.cap_policy,
                })
                .id()
                    == kind
                && contribution_applies_to_requirement(&l.entry.stat_id.0, stat)
        })
        .map(|l| l.entry.value)
        .collect();
    (!values.is_empty()).then(|| values.iter().sum())
}
fn key_values(
    w: &World,
    source: ContributionSource,
    build: &ManualNinjaBuild,
    keys: &[SortKey],
) -> Values {
    let ninja = w
        .ninjas
        .iter()
        .find(|n| n.id == build.profile.character_id)
        .unwrap();
    let er = eq::refs_of(&w.equipment);
    let ar = acc::refs_of(&w.accessories);
    let result = evaluate_ninja_build(&NinjaBuildInput {
        ninja,
        profile: &build.profile,
        equipment: Some(&build.equipment),
        accessories: Some(&build.accessories),
        equipment_sets: &er,
        accessory_sets: &ar,
        stats: &w.stats,
    })
    .unwrap();
    assert!(result.issues.is_empty());
    keys.iter()
        .map(|key| match &key.target {
            SortTarget::Stat { stat_id, kind } => {
                units(total(&result, source, &stat_id.0, kind.as_deref().unwrap()))
            }
            SortTarget::Aggregate {
                group_id,
                function,
                kind,
            } => {
                let group = w
                    .stats
                    .display_groups
                    .iter()
                    .find(|g| &g.id == group_id)
                    .unwrap();
                let members: Vec<Option<i64>> = group
                    .stat_ids
                    .iter()
                    .map(|s| units(total(&result, source, &s.0, kind.as_deref().unwrap())))
                    .collect();
                if members.iter().all(Option::is_none) {
                    None
                } else {
                    let v = members.iter().map(|m| m.unwrap_or(0));
                    Some(match function {
                        AggregateFunction::Highest => v.max().unwrap(),
                        AggregateFunction::Lowest => v.min().unwrap(),
                    })
                }
            }
        })
        .collect()
}
/// The vector the listing compares, smaller first: absent last whatever the direction.
fn order_of(values: &Values, keys: &[SortKey]) -> Vec<i64> {
    values
        .iter()
        .zip(keys)
        .map(|(v, k)| match v {
            None => i64::MAX,
            Some(v) if k.direction == SortDirection::Desc => -v,
            Some(v) => *v,
        })
        .collect()
}
fn all_families(search: &NinjaSearch, id: &ContentId) -> Vec<BuildFamily> {
    let mut out = vec![];
    loop {
        let page = search.families(id, out.len(), 25).unwrap();
        if page.is_empty() {
            return out;
        }
        out.extend(page);
    }
}
/// Every concrete build of a Family, in the canonical order of its profiles.
fn family_builds(search: &mut NinjaSearch, family: usize) -> Vec<ManualNinjaBuild> {
    let mut builds = vec![];
    let mut offset = 0;
    loop {
        let page = search
            .profiles(family, offset, 25, SearchLimits::default())
            .unwrap();
        assert!(page.issue.is_none());
        for p in &page.items {
            let mut concrete = BigCount::zero();
            loop {
                let page = search
                    .concrete(family, p.id, concrete.clone(), 25, SearchLimits::default())
                    .unwrap();
                concrete = BigCount(concrete.0 + page.items.len());
                builds.extend(page.items);
                if !page.has_more {
                    break;
                }
            }
        }
        offset += page.items.len();
        if !page.has_more {
            return builds;
        }
    }
}
fn same_json<T: serde::Serialize>(a: &T, b: &T) -> bool {
    serde_json::to_string(a).unwrap() == serde_json::to_string(b).unwrap()
}
/// Generate decides validity: with or without an order, everything it reports is identical.
fn assert_same_generate(default: &NinjaSearch, sorted: &NinjaSearch, ids: &[ContentId]) {
    assert!(same_json(&default.preflight, &sorted.preflight));
    assert!(same_json(&default.dimensions, &sorted.dimensions));
    assert!(same_json(&default.work, &sorted.work));
    let by_id = |s: &NinjaSearch| -> BTreeMap<String, String> {
        s.ninjas
            .iter()
            .map(|n| (n.ninja_id.0.clone(), serde_json::to_string(n).unwrap()))
            .collect()
    };
    assert_eq!(by_id(default), by_id(sorted));
    for id in ids {
        let family_set = |s: &NinjaSearch| -> BTreeMap<usize, String> {
            all_families(s, id)
                .into_iter()
                .map(|f| (f.id, serde_json::to_string(&f).unwrap()))
                .collect()
        };
        assert_eq!(family_set(default), family_set(sorted));
    }
}
/// The whole contract against the oracle. Returns the sorted search.
fn check(w: &World, q: &NinjaGeneratorQuery, keys: &[SortKey]) -> NinjaSearch {
    let mut default = build(w, q, &[]);
    let mut sorted = build(w, q, keys);
    assert!(sorted.order.applied, "{:?}", sorted.order);
    assert_eq!(sorted.order.keys.len(), keys.len());
    let ids: Vec<ContentId> = default.ninjas.iter().map(|n| n.ninja_id.clone()).collect();
    assert_same_generate(&default, &sorted, &ids);

    // Expected rank of every family from its enumerated builds.
    let mut best: BTreeMap<usize, (Values, Vec<i64>)> = BTreeMap::new();
    let mut identity: BTreeMap<String, (Values, Vec<i64>)> = BTreeMap::new();
    for id in &ids {
        for f in all_families(&default, id) {
            let default_builds = family_builds(&mut default, f.id);
            let sorted_builds = family_builds(&mut sorted, f.id);
            // Profiles and concrete builds keep their canonical navigation.
            assert!(same_json(&default_builds, &sorted_builds));
            assert!(!default_builds.is_empty());
            let mut family_best: Option<(Values, Vec<i64>)> = None;
            for b in &default_builds {
                let values = key_values(w, q.accessory_source, b, keys);
                let order = order_of(&values, keys);
                if family_best.as_ref().is_none_or(|(_, o)| order < *o) {
                    family_best = Some((values, order));
                }
            }
            let family_best = family_best.unwrap();
            let entry = identity.entry(id.0.clone());
            entry
                .and_modify(|e| {
                    if family_best.1 < e.1 {
                        *e = family_best.clone()
                    }
                })
                .or_insert_with(|| family_best.clone());
            best.insert(f.id, family_best);
        }
    }
    for id in &ids {
        // Families: exact rank, then the default listing stably sorted by it.
        let mut expected = all_families(&default, id);
        expected.sort_by(|a, b| best[&a.id].1.cmp(&best[&b.id].1));
        let actual = all_families(&sorted, id);
        assert_eq!(
            expected.iter().map(|f| f.id).collect::<Vec<_>>(),
            actual.iter().map(|f| f.id).collect::<Vec<_>>(),
            "family order of {id}"
        );
        for f in &actual {
            let rank = f.rank.as_ref().expect("a ranked Family");
            assert!(rank.exact);
            assert_eq!(rank.values, best[&f.id].0, "family {} of {id}", f.id);
        }
        // The identity: best of its families.
        let result = sorted.ninjas.iter().find(|n| &n.ninja_id == id).unwrap();
        match identity.get(&id.0) {
            Some((values, _)) => {
                let rank = result.rank.as_ref().unwrap();
                assert!(rank.exact);
                assert_eq!(&rank.values, values, "identity {id}");
            }
            None => assert!(result.rank.is_none()),
        }
    }
    // Identities: exact ranks first (best first, ties in the default order), then the rest.
    let mut expected: Vec<_> = default.ninjas.iter().map(|n| n.ninja_id.clone()).collect();
    expected.sort_by_key(|id| match identity.get(&id.0) {
        Some((_, order)) => (0, order.clone()),
        None => (1, vec![]),
    });
    assert_eq!(
        expected,
        sorted
            .ninjas
            .iter()
            .map(|n| n.ninja_id.clone())
            .collect::<Vec<_>>()
    );
    sorted
}
fn ids() -> [&'static str; 3] {
    ["ninja:n1", "ninja:n2", "ninja:n3"]
}
fn cc_at_least(v: f64) -> Vec<Criterion> {
    vec![crit("stat:control_resistance", PERCENT, Comparator::Gte, v)]
}

// ---- Tests ----------------------------------------------------------------------------------
#[test]
fn progressive_order_across_tiny_batches_matches_canonical_ranked_search() {
    let w = world();
    let q = query(&w, &ids(), cc_at_least(10.0));
    let keys = vec![
        stat("stat:physical_defense", PERCENT, true),
        stat("stat:speed", FLAT, false),
    ];
    let mut expected = check(&w, &q, &keys);
    let mut task = SearchTask::spawn(move |execution| {
        NinjaSearch::build_progressive(
            &SearchCatalogue {
                ninjas: &w.ninjas.iter().collect::<Vec<_>>(),
                equipment: &eq::refs_of(&w.equipment),
                accessories: &acc::refs_of(&w.accessories),
                stats: &w.stats,
            },
            q,
            &keys,
            SortLimits::default(),
            execution,
        )
    });
    task.receive().unwrap();
    let mut result = loop {
        if let BatchEvent::Finished(result) = task.advance(23).unwrap() {
            break result.unwrap();
        }
    };
    assert!(same_json(&result.ninjas, &expected.ninjas));
    assert!(same_json(&result.preflight, &expected.preflight));
    assert_eq!(result.order.applied, expected.order.applied);
    assert_eq!(result.order.code, expected.order.code);
    assert!(same_json(&result.order.keys, &expected.order.keys));
    assert_eq!(result.order.work.states, expected.order.work.states);
    assert_eq!(
        result.order.work.transitions,
        expected.order.work.transitions
    );
    assert_eq!(result.order.work.candidates, expected.order.work.candidates);
    // Hash-map insertion order can change dominance comparison counts; membership and ranks
    // must still be identical, and no states or candidates may be replayed between batches.
    for id in ids() {
        for family in all_families(&result, &id.into()) {
            assert!(same_json(
                &family_builds(&mut result, family.id),
                &family_builds(&mut expected, family.id)
            ));
        }
        assert!(same_json(
            &all_families(&result, &id.into()),
            &all_families(&expected, &id.into())
        ));
    }
}

#[test]
fn zero_keys_is_exactly_the_default_search() {
    let w = world();
    let q = query(&w, &ids(), cc_at_least(10.0));
    let plain = build(&w, &q, &[]);
    let zero = build(&w, &q, &[]);
    let nr: Vec<_> = w.ninjas.iter().collect();
    let er = eq::refs_of(&w.equipment);
    let ar = acc::refs_of(&w.accessories);
    let via_build = NinjaSearch::build(
        &SearchCatalogue {
            ninjas: &nr,
            equipment: &er,
            accessories: &ar,
            stats: &w.stats,
        },
        q.clone(),
        SearchLimits::default(),
    )
    .unwrap();
    for other in [&zero, &via_build] {
        assert!(same_json(&plain.ninjas, &other.ninjas));
        assert!(same_json(&plain.preflight, &other.preflight));
        assert!(other.order.applied && !other.order.requested());
        for id in &ids() {
            let id = ContentId((*id).into());
            assert!(same_json(
                &all_families(&plain, &id),
                &all_families(other, &id)
            ));
        }
        assert!(other.ninjas.iter().all(|n| n.rank.is_none()));
    }
    // A zero-key search carries no rank anywhere and does no ranking work.
    assert_eq!(plain.order.work.states, 0);
    assert_eq!(plain.order.work.candidates, 0);
}
#[test]
fn single_stat_desc_and_asc_percentage_and_flat() {
    let w = world();
    for criteria in [vec![], cc_at_least(10.0)] {
        let q = query(&w, &ids(), criteria);
        for desc in [true, false] {
            check(&w, &q, &[stat("stat:physical_defense", PERCENT, desc)]);
            check(&w, &q, &[stat("stat:physical_defense", FLAT, desc)]);
            check(&w, &q, &[stat("stat:strategy_defense", FLAT, desc)]);
            check(&w, &q, &[stat("stat:speed", FLAT, desc)]);
            check(&w, &q, &[stat("stat:control_resistance", PERCENT, desc)]);
        }
    }
}
#[test]
fn a_stat_that_is_not_a_criterion_and_one_that_is() {
    let w = world();
    let q = query(&w, &ids(), cc_at_least(10.0));
    // Not among the criteria of this Generate.
    check(&w, &q, &[stat("stat:power", FLAT, true)]);
    // Also a criterion (same stat and type).
    check(&w, &q, &[stat("stat:control_resistance", PERCENT, true)]);
    check(&w, &q, &[stat("stat:control_resistance", PERCENT, false)]);
}
#[test]
fn multi_sort_is_lexicographic_over_one_coherent_build() {
    let w = world();
    let q = query(&w, &ids(), cc_at_least(10.0));
    for keys in [
        vec![
            stat("stat:physical_defense", FLAT, true),
            stat("stat:control_resistance", PERCENT, true),
        ],
        vec![
            stat("stat:physical_defense", FLAT, true),
            stat("stat:strategy_defense", FLAT, false),
            stat("stat:control_resistance", PERCENT, true),
        ],
        vec![
            stat("stat:speed", FLAT, false),
            stat("stat:power", FLAT, true),
            stat("stat:physical_defense", PERCENT, true),
            stat("stat:strategy_defense", PERCENT, false),
        ],
        vec![
            stat("stat:control_resistance", PERCENT, true),
            stat("stat:physical_defense", FLAT, true),
        ],
    ] {
        check(&w, &q, &keys);
    }
}

/// Two equipment sets whose loadouts trade Defense for control resistance: the hi set has more
/// Defense, the cc set has a 6-piece bonus worth 500 control resistance.
fn trade_off_world() -> World {
    fn hi(slot: usize, _w: usize, _s: usize, _salt: u64) -> Option<(&'static str, f64)> {
        let _ = slot;
        Some(("stat:physical_defense", 10.0))
    }
    fn cc(slot: usize, _w: usize, _s: usize, _salt: u64) -> Option<(&'static str, f64)> {
        let _ = slot;
        Some(("stat:physical_defense", 9.0))
    }
    let mut w = world();
    w.equipment = vec![
        equipment_spec("hi", hi, vec![]),
        equipment_spec(
            "cc",
            cc,
            vec![eq::bonus_at(
                6,
                0,
                vec![eq::action("stat:control_resistance", eq::PCT, 500.0)],
            )],
        ),
    ];
    let mut a = acc::set("a0", &["BASE"], 0);
    a.piece = |_, _, _| Some(vec![("stat:force", 1.0)]);
    w.accessories = vec![a.build()];
    w.ninjas = vec![ninja_json("ninja:only", Some("TAIJUTSU"), &[])];
    w
}
#[test]
fn the_best_defense_build_beats_a_build_with_far_more_control_resistance() {
    let w = trade_off_world();
    let mut q = query(&w, &["ninja:only"], vec![]);
    q.compositions = vec![vec![6]];
    q.accessory_scope = AccessorySearchScope::AllComplete;
    let keys = [
        stat("stat:physical_defense", FLAT, true),
        stat("stat:control_resistance", PERCENT, true),
    ];
    // (60 defense, no control resistance) beats (54, 500): never the independent maxima (60, 500).
    let sorted = check(&w, &q, &keys);
    assert_eq!(
        sorted.ninjas[0].rank.as_ref().unwrap().values,
        vec![Some(60_000_000), None]
    );
    // Generate says which builds are valid: with control resistance >= 100 only the cc set is.
    q.criteria = cc_at_least(100.0);
    let sorted = check(&w, &q, &keys);
    assert_eq!(
        sorted.ninjas[0].rank.as_ref().unwrap().values,
        vec![Some(54_000_000), Some(500_000_000)]
    );
    // ASC: the smallest Defense a valid build reaches.
    let sorted = check(&w, &query_with(&w, cc_at_least(0.0)), &[keys[0].clone()]);
    assert!(sorted.ninjas[0].rank.as_ref().unwrap().exact);
}
fn query_with(w: &World, criteria: Vec<Criterion>) -> NinjaGeneratorQuery {
    let mut q = query(w, &["ninja:only"], criteria);
    q.compositions = vec![vec![6]];
    q.accessory_scope = AccessorySearchScope::AllComplete;
    q
}

/// Set A: Physical 50 / Strategy 20. Set B: Physical 40 / Strategy 35.
fn defense_world() -> World {
    fn a(slot: usize, _w: usize, _s: usize, _salt: u64) -> Option<(&'static str, f64)> {
        Some(match slot {
            1 | 2 => ("stat:physical_defense", 25.0),
            3 | 4 => ("stat:strategy_defense", 10.0),
            _ => ("stat:speed", 1.0),
        })
    }
    fn b(slot: usize, _w: usize, _s: usize, _salt: u64) -> Option<(&'static str, f64)> {
        Some(match slot {
            1 | 2 => ("stat:physical_defense", 20.0),
            3 => ("stat:strategy_defense", 20.0),
            4 => ("stat:strategy_defense", 15.0),
            _ => ("stat:speed", 1.0),
        })
    }
    let mut w = trade_off_world();
    w.equipment = vec![
        equipment_spec("a", a, vec![]),
        equipment_spec("b", b, vec![]),
    ];
    w
}
#[test]
fn defense_highest_and_lowest_use_the_member_totals_of_one_loadout() {
    let w = defense_world();
    let q = query_with(&w, vec![]);
    for (function, desc, expected) in [
        (AggregateFunction::Highest, true, 50),
        (AggregateFunction::Lowest, true, 35),
        (AggregateFunction::Highest, false, 40),
        (AggregateFunction::Lowest, false, 20),
    ] {
        let sorted = check(&w, &q, &[defense(function, FLAT, desc)]);
        assert_eq!(
            sorted.ninjas[0].rank.as_ref().unwrap().values,
            vec![Some(expected * 1_000_000)],
            "{function:?} {desc}"
        );
    }
    // Physical and Strategy Defense on their own.
    for (s, desc, expected) in [
        ("stat:physical_defense", true, 50),
        ("stat:physical_defense", false, 40),
        ("stat:strategy_defense", true, 35),
        ("stat:strategy_defense", false, 20),
    ] {
        let sorted = check(&w, &q, &[stat(s, FLAT, desc)]);
        assert_eq!(
            sorted.ninjas[0].rank.as_ref().unwrap().values,
            vec![Some(expected * 1_000_000)]
        );
    }
}
#[test]
fn aggregates_in_every_position_against_the_oracle() {
    let w = world();
    let q = query(&w, &ids(), cc_at_least(10.0));
    use AggregateFunction::{Highest, Lowest};
    for keys in [
        vec![defense(Lowest, FLAT, true)],
        vec![defense(Highest, PERCENT, false)],
        vec![
            defense(Lowest, FLAT, true),
            stat("stat:control_resistance", PERCENT, true),
        ],
        vec![
            defense(Lowest, FLAT, true),
            stat("stat:control_resistance", PERCENT, true),
            stat("stat:physical_attack", FLAT, true),
        ],
        vec![
            stat("stat:control_resistance", PERCENT, true),
            defense(Lowest, FLAT, true),
        ],
        vec![
            stat("stat:speed", FLAT, false),
            defense(Highest, FLAT, false),
            stat("stat:power", FLAT, true),
        ],
        // The same member in two keys with opposite directions.
        vec![
            defense(Lowest, FLAT, true),
            stat("stat:physical_defense", FLAT, false),
        ],
        vec![defense(Highest, FLAT, true), defense(Lowest, FLAT, false)],
        vec![
            stat("stat:power", FLAT, true),
            defense(Lowest, PERCENT, true),
            defense(Highest, PERCENT, false),
            stat("stat:speed", FLAT, true),
        ],
    ] {
        check(&w, &q, &keys);
    }
}
#[test]
fn a_pareto_frontier_is_kept_when_the_aggregate_needs_it() {
    let w = world();
    let q = query(&w, &ids(), vec![]);
    let sorted = check(&w, &q, &[defense(AggregateFunction::Lowest, FLAT, true)]);
    // Physical and Strategy Defense trade off between the sets, so one state keeps several
    // candidates; a stat key alone never does.
    assert!(sorted.order.work.largest_frontier > 1);
    // A stat key keeps one candidate per presence pattern (absent is never zero); only the
    // aggregate needs more.
    let stat_only = check(&w, &q, &[stat("stat:physical_defense", FLAT, true)]);
    assert!(sorted.order.work.largest_frontier > stat_only.order.work.largest_frontier);
}
#[test]
fn missing_values_go_last_in_both_directions_and_are_not_zero() {
    let mut w = world();
    w.ninjas = vec![
        // Sorts first by id, has no control resistance at all.
        ninja_json("ninja:a_none", Some("TAIJUTSU"), &[]),
        ninja_json(
            "ninja:b_cc",
            Some("TAIJUTSU"),
            &[("stat:control_resistance", 20.0)],
        ),
        // A present zero.
        ninja_json(
            "ninja:c_zero",
            Some("TAIJUTSU"),
            &[("stat:control_resistance", 0.0)],
        ),
    ];
    // Gear contributes no control resistance in this query.
    w.equipment = vec![
        equipment_spec("p", p_piece, vec![]),
        equipment_spec("q", q_piece, vec![]),
    ];
    w.accessories = vec![{
        let mut a = acc::set("a0", &["BASE"], 0);
        a.piece = a0_piece;
        a.build()
    }];
    let mut q = query(&w, &["ninja:a_none", "ninja:b_cc", "ninja:c_zero"], vec![]);
    q.accessory_scope = AccessorySearchScope::AllComplete;
    let cc = |desc| stat("stat:control_resistance", PERCENT, desc);
    let order = |s: &NinjaSearch| -> Vec<String> {
        s.ninjas.iter().map(|n| n.ninja_id.0.clone()).collect()
    };
    let desc = check(&w, &q, &[cc(true)]);
    assert_eq!(order(&desc), ["ninja:b_cc", "ninja:c_zero", "ninja:a_none"]);
    let asc = check(&w, &q, &[cc(false)]);
    assert_eq!(order(&asc), ["ninja:c_zero", "ninja:b_cc", "ninja:a_none"]);
    let none = asc
        .ninjas
        .iter()
        .find(|n| n.ninja_id.0 == "ninja:a_none")
        .unwrap();
    assert_eq!(none.rank.as_ref().unwrap().values, vec![None]);
    let zero = asc
        .ninjas
        .iter()
        .find(|n| n.ninja_id.0 == "ninja:c_zero")
        .unwrap();
    assert_eq!(zero.rank.as_ref().unwrap().values, vec![Some(0)]);
    check(&w, &q, &[defense(AggregateFunction::Lowest, FLAT, true)]);
    check(&w, &q, &[defense(AggregateFunction::Highest, FLAT, false)]);
}
#[test]
fn contexts_awakening_nature_and_opponent_are_all_considered() {
    let w = world();
    let mut q = query(&w, &ids(), vec![]);
    q.ninjas.awakenings = vec![Stage("BASE".into()), Stage("AW1".into())];
    q.ninjas.natures = vec![Nature::None, Nature::Fire];
    let sorted = check(
        &w,
        &q,
        &[defense(AggregateFunction::Highest, PERCENT, true)],
    );
    // One Family per context at least: the identity is the best of all of them.
    assert!(sorted.preflight.len() >= 12);
    check(&w, &q, &[stat("stat:strategy_defense", PERCENT, true)]);

    // An opponent reaches every context and the baseline the order reads.
    let mut w = world();
    w.equipment = vec![
        equipment_spec("p", p_piece, vec![]),
        equipment_spec("q", q_piece, vec![]),
    ];
    w.accessories = vec![acc::set("a0", &["BASE"], 0).build()];
    w.ninjas =
        vec![serde_json::from_value(json!({
        "schema_version": "0.4", "id": "ninja:enemy", "name": "Enemy", "role": "ASSAULTER",
        "combat_type": "TAIJUTSU", "base_attributes": null,
        "talent": {"name": "Static", "effects": [{
            "id": "effect:enemy-control", "trigger": "ALWAYS", "resolution_timing": "IMMEDIATE",
            "lifetime": {"type": "WHILE_SOURCE_ACTIVE"},
            "target": {"side": "ENEMY", "selection": "ALL", "roles": ["SUPPORT"]},
            "conditions": [], "calculation_support": "FULL",
            "actions": [{"type": "MODIFY_STAT", "stat_id": "stat:control_rate",
                "operation": "ADD_PERCENT_POINTS", "value": -25, "stacking_rule": "ADDITIVE"}]
        }]},
        "talent_awakenings": [], "skills": []
    }))
    .unwrap()];
    let mut q = query(&w, &["ninja:enemy"], vec![]);
    q.accessory_scope = AccessorySearchScope::AllComplete;
    for opponent in [
        None,
        Some(OpponentScope {
            gender: None,
            role: Some(NinjaRole::Support),
            nature: None,
        }),
    ] {
        q.opponent = opponent;
        let sorted = check(&w, &q, &[stat("stat:control_resistance", PERCENT, true)]);
        let value = sorted.ninjas[0].rank.as_ref().unwrap().values[0];
        // Only the Support opponent makes the Ninja's own enemy-scoped reduction apply.
        assert_eq!(value.is_some(), opponent.is_some(), "{opponent:?}");
    }
}
#[test]
fn scopes_sources_relevance_and_all_any_never_change_what_the_order_ranks() {
    let w = world();
    let keys = [
        defense(AggregateFunction::Lowest, FLAT, true),
        stat("stat:control_resistance", PERCENT, true),
    ];
    let criteria = || {
        vec![
            crit("stat:control_resistance", PERCENT, Comparator::Gte, 20.0),
            crit("stat:physical_defense", FLAT, Comparator::Gte, 60.0),
        ]
    };
    for mode in [MatchMode::All, MatchMode::Any] {
        for scope in [
            AccessorySearchScope::ActivePairs,
            AccessorySearchScope::AllComplete,
        ] {
            for source in [
                ContributionSource::SetBonuses,
                ContributionSource::TotalAccessory,
            ] {
                for relevance in [Relevance::AnyValid, Relevance::EverySetContributes] {
                    let mut q = query(&w, &ids(), criteria());
                    q.match_mode = mode;
                    q.accessory_scope = scope;
                    q.accessory_source = source;
                    q.accessory_relevance = relevance;
                    check(&w, &q, &keys);
                }
            }
        }
    }
}
#[test]
fn the_keys_never_change_which_sets_are_relevant_or_what_is_valid() {
    let w = world();
    let mut q = query(&w, &ids(), cc_at_least(10.0));
    q.accessory_relevance = Relevance::EverySetContributes;
    q.accessory_source = ContributionSource::SetBonuses;
    let default = build(&w, &q, &[]);
    for keys in [
        vec![stat("stat:power", FLAT, true)],
        vec![stat("stat:speed", FLAT, false)],
        vec![
            stat("stat:physical_defense", PERCENT, true),
            stat("stat:strategy_defense", PERCENT, true),
        ],
        vec![
            defense(AggregateFunction::Lowest, PERCENT, true),
            stat("stat:physical_attack", FLAT, false),
            stat("stat:power", FLAT, true),
            stat("stat:speed", FLAT, true),
        ],
    ] {
        let sorted = build(&w, &q, &keys);
        let ids: Vec<ContentId> = default.ninjas.iter().map(|n| n.ninja_id.clone()).collect();
        assert_same_generate(&default, &sorted, &ids);
    }
}
#[test]
fn ties_are_settled_canonically_whatever_the_order_of_the_pools() {
    let w = world();
    let q = query(&w, &ids(), cc_at_least(10.0));
    let keys = [stat("stat:speed", FLAT, true)];
    let listing = |q: &NinjaGeneratorQuery| -> Vec<(String, String, Option<Values>)> {
        let s = build(&w, q, &keys);
        let mut out = vec![];
        for n in &s.ninjas {
            out.push((
                n.ninja_id.0.clone(),
                n.concrete_builds.value.as_ref().unwrap().decimal(),
                n.rank.as_ref().map(|r| r.values.clone()),
            ));
            for f in all_families(&s, &n.ninja_id) {
                out.push((
                    format!("{}/{:?}", f.context.awakening_stage.0, f.context.nature),
                    f.concrete_builds.value.as_ref().unwrap().decimal(),
                    f.rank.as_ref().map(|r| r.values.clone()),
                ));
            }
        }
        out
    };
    let straight = listing(&q);
    let mut reversed = q.clone();
    reversed.equipment.candidates.reverse();
    reversed.accessories.candidates.reverse();
    reversed.ninjas.ninja_ids.reverse();
    assert_eq!(straight, listing(&reversed));
}
#[test]
fn unsupported_precision_of_a_sort_value_only_costs_the_order() {
    let mut w = world();
    // 0.1 is a valid decimal but off the Ninja engine's binary grid: fine as a gear stat nobody
    // projects, not exact as a sort value.
    fn off_grid(slot: usize, w: usize, s: usize, salt: u64) -> Option<(&'static str, f64)> {
        if slot == 5 {
            Some(("stat:power", 0.1))
        } else {
            q_piece(slot, w, s, salt)
        }
    }
    w.equipment[1] = equipment_spec("q", off_grid, vec![]);
    let q = query(&w, &ids(), cc_at_least(0.0));
    let default = build(&w, &q, &[]);
    let sorted = build(&w, &q, &[stat("stat:power", FLAT, true)]);
    assert!(!sorted.order.applied);
    assert_eq!(sorted.order.code, Some("UNSUPPORTED_PRECISION"));
    assert!(sorted.order.message.is_some());
    // Generate is untouched, and every listing keeps the default order without any rank.
    let ids: Vec<ContentId> = default.ninjas.iter().map(|n| n.ninja_id.clone()).collect();
    assert_same_generate(&default, &sorted, &ids);
    assert_eq!(
        default
            .ninjas
            .iter()
            .map(|n| &n.ninja_id)
            .collect::<Vec<_>>(),
        sorted
            .ninjas
            .iter()
            .map(|n| &n.ninja_id)
            .collect::<Vec<_>>()
    );
    assert!(sorted.ninjas.iter().all(|n| n.rank.is_none()));
    for id in &ids {
        assert_eq!(
            all_families(&default, id)
                .iter()
                .map(|f| f.id)
                .collect::<Vec<_>>(),
            all_families(&sorted, id)
                .iter()
                .map(|f| f.id)
                .collect::<Vec<_>>()
        );
        assert!(all_families(&sorted, id).iter().all(|f| f.rank.is_none()));
    }
    // The same data sorts fine by a value that is exact.
    check(&w, &q, &[stat("stat:speed", FLAT, true)]);
}
#[test]
fn an_exhausted_sort_budget_only_costs_the_order() {
    let w = world();
    let q = query(&w, &ids(), cc_at_least(10.0));
    let keys = [defense(AggregateFunction::Lowest, FLAT, true)];
    let default = build(&w, &q, &[]);
    for limits in [
        SortLimits {
            states: 3,
            ..SortLimits::default()
        },
        SortLimits {
            transitions: 3,
            ..SortLimits::default()
        },
        SortLimits {
            candidates: 3,
            ..SortLimits::default()
        },
        SortLimits {
            comparisons: 3,
            ..SortLimits::default()
        },
    ] {
        let sorted = build_with(&w, &q, &keys, limits).unwrap();
        assert!(!sorted.order.applied);
        assert_eq!(sorted.order.code, Some("SORT_WORK_LIMIT"));
        let ids: Vec<ContentId> = default.ninjas.iter().map(|n| n.ninja_id.clone()).collect();
        assert_same_generate(&default, &sorted, &ids);
        assert!(sorted.ninjas.iter().all(|n| n.rank.is_none()));
        assert_eq!(
            default
                .ninjas
                .iter()
                .map(|n| &n.ninja_id)
                .collect::<Vec<_>>(),
            sorted
                .ninjas
                .iter()
                .map(|n| &n.ninja_id)
                .collect::<Vec<_>>()
        );
    }
}
#[test]
fn an_identity_generate_could_not_certify_has_no_exact_rank_and_goes_last() {
    let mut w = world();
    // No registered combat type: weapon compatibility cannot be certified (Generate says so).
    w.ninjas = vec![
        ninja_json("ninja:a_unknown", None, &[("stat:speed", 1.0)]),
        ninja_json("ninja:b_known", Some("TAIJUTSU"), &[]),
        ninja_json("ninja:c_known", Some("TAIJUTSU"), &[]),
    ];
    let q = query(
        &w,
        &["ninja:a_unknown", "ninja:b_known", "ninja:c_known"],
        vec![],
    );
    let keys = [stat("stat:speed", FLAT, true)];
    let sorted = build(&w, &q, &keys);
    assert!(sorted.order.applied);
    let names: Vec<_> = sorted
        .ninjas
        .iter()
        .map(|n| n.ninja_id.0.as_str())
        .collect();
    assert_eq!(names, ["ninja:b_known", "ninja:c_known", "ninja:a_unknown"]);
    let unknown = &sorted.ninjas[2];
    assert_eq!(unknown.families.status, CountStatus::NotCertified);
    assert!(!unknown.rank.as_ref().unwrap().exact);
    assert!(sorted.ninjas[0].rank.as_ref().unwrap().exact);
}
#[test]
fn a_baseline_that_is_not_exact_only_costs_its_own_identity_the_ranking() {
    let mut w = world();
    // 0.1 on the Ninja's own baseline (a contribution Generate never projects here).
    w.ninjas = vec![
        ninja_json(
            "ninja:a_off",
            Some("TAIJUTSU"),
            &[("stat:strategy_defense", 0.1)],
        ),
        ninja_json(
            "ninja:b_ok",
            Some("TAIJUTSU"),
            &[("stat:strategy_defense", 7.0)],
        ),
        ninja_json("ninja:c_ok", Some("TAIJUTSU"), &[]),
    ];
    let q = query(&w, &["ninja:a_off", "ninja:b_ok", "ninja:c_ok"], vec![]);
    let default = build(&w, &q, &[]);
    let sorted = build(&w, &q, &[stat("stat:strategy_defense", PERCENT, true)]);
    // The order stays applied: the other identities are ranked exactly, this one is not.
    assert!(sorted.order.applied);
    let names: Vec<_> = sorted
        .ninjas
        .iter()
        .map(|n| n.ninja_id.0.as_str())
        .collect();
    assert_eq!(names, ["ninja:b_ok", "ninja:c_ok", "ninja:a_off"]);
    assert!(!sorted.ninjas[2].rank.as_ref().unwrap().exact);
    // Generate certified every context regardless.
    assert!(
        sorted
            .ninjas
            .iter()
            .all(|n| n.families.status == CountStatus::Exact)
    );
    let ids: Vec<ContentId> = default.ninjas.iter().map(|n| n.ninja_id.clone()).collect();
    assert_same_generate(&default, &sorted, &ids);
    for f in all_families(&sorted, &ContentId("ninja:a_off".into())) {
        assert!(!f.rank.as_ref().unwrap().exact);
    }
}
#[test]
fn invalid_orders_are_refused() {
    let w = world();
    let q = query(&w, &ids(), vec![]);
    let key = |i: usize| {
        stat(
            [
                "stat:speed",
                "stat:power",
                "stat:physical_attack",
                "stat:physical_defense",
                "stat:strategy_defense",
            ][i],
            FLAT,
            true,
        )
    };
    let too_many: Vec<_> = (0..5).map(key).collect();
    let error = build_with(&w, &q, &too_many, SortLimits::default())
        .err()
        .unwrap();
    assert_eq!(error.code, "INVALID_SORT");
    // The limit is the same as Equipment's and Accessories'.
    assert_eq!(engine::sort_order::MAX_SORT_KEYS, 4);
    let four: Vec<_> = (0..4).map(key).collect();
    assert!(build_with(&w, &q, &four, SortLimits::default()).is_ok());
    let duplicated = vec![key(0), key(0)];
    assert_eq!(
        build_with(&w, &q, &duplicated, SortLimits::default())
            .err()
            .unwrap()
            .code,
        "INVALID_SORT"
    );
    let unknown = vec![stat("stat:does_not_exist", FLAT, true)];
    assert_eq!(
        build_with(&w, &q, &unknown, SortLimits::default())
            .err()
            .unwrap()
            .code,
        "INVALID_SORT"
    );
    let no_type = vec![stat("stat:physical_defense", "ADD_FLAT|NOPE", true)];
    assert_eq!(
        build_with(&w, &q, &no_type, SortLimits::default())
            .err()
            .unwrap()
            .code,
        "INVALID_SORT"
    );
}
