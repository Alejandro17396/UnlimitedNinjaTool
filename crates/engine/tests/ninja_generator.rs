//! Complete enumeration is the oracle: no existing Generator ranking or rounded profile keys.
#[path = "accessory_support/mod.rs"]
mod acc;
#[path = "support/mod.rs"]
mod eq;
use domain::*;
use engine::{
    accessory_generator::{ContributionSource, Relevance},
    accessory_pool::AccessoryPool,
    equipment_pool::EquipmentPool,
    ninja_build::*,
    ninja_generator::*,
    semantic_filter::{Comparator, Criterion, MatchMode},
};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
fn ninja() -> NinjaDefinition {
    serde_json::from_value(json!({"schema_version":"0.4","id":"ninja:test","name":"Test","role":"ASSAULTER","combat_type":"TAIJUTSU","base_attributes":null,"talent":{"name":"Static","effects":[eq::own("effect:n",&[("stat:damage_rate",eq::PCT,85.0),("stat:attack",eq::PCT,7.0)])]},"talent_awakenings":[{"stage":"AW1","operations":[{"type":"ADD_EFFECT_GROUP","group_id":"aw","effects":[eq::own("effect:aw",&[("stat:damage_rate",eq::PCT,5.0)])]}]}],"skills":[]})).unwrap()
}
fn fixtures() -> (
    NinjaDefinition,
    Vec<EquipmentSetDefinition>,
    Vec<AccessorySetDefinition>,
) {
    let e = vec![
        eq::definition(
            "a",
            "BASE",
            "stat:hp",
            0.5,
            vec![
                eq::bonus(
                    2,
                    "BASE",
                    vec![eq::own("ea2", &[("stat:damage_rate", eq::PCT, 5.0)])],
                ),
                eq::bonus(
                    4,
                    "BASE",
                    vec![eq::own("ea4", &[("stat:damage_rate", eq::PCT, -7.0)])],
                ),
                eq::bonus(
                    6,
                    "BASE",
                    vec![eq::own("ea6", &[("stat:damage_rate", eq::PCT, 15.0)])],
                ),
            ],
            vec![],
        ),
        eq::definition(
            "b",
            "BASE",
            "stat:speed",
            -1.0,
            vec![eq::bonus(
                2,
                "BASE",
                vec![eq::own(
                    "eb2",
                    &[
                        ("stat:attack", eq::PCT, 15.0),
                        ("stat:control_resistance", eq::PCT, 0.0),
                    ],
                )],
            )],
            vec![],
        ),
    ];
    let a = (0..2)
        .map(|i| {
            let mut s = acc::set(&format!("a{i}"), &["BASE"], 0);
            s.pairs = (0..4)
                .map(|p| {
                    acc::pair_at(
                        p,
                        0,
                        vec![acc::action(
                            "stat:damage_rate",
                            acc::PCT,
                            if i == 0 { 5.0 } else { -2.0 },
                        )],
                    )
                })
                .collect();
            s.fulls = vec![acc::full_at(
                0,
                vec![acc::action("stat:damage_rate", acc::PCT, -15.0)],
            )];
            s.build()
        })
        .collect();
    (ninja(), e, a)
}
fn query(
    n: &NinjaDefinition,
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    criteria: Vec<Criterion>,
) -> NinjaGeneratorQuery {
    NinjaGeneratorQuery {
        opponent: None,
        ninjas: NinjaPool {
            ninja_ids: vec![n.id.clone()],
            awakenings: vec![Stage("BASE".into())],
            natures: vec![Nature::None],
        },
        equipment: EquipmentPool {
            candidates: eq::pool_of(e),
        },
        accessories: AccessoryPool {
            candidates: acc::pool_of(a),
        },
        compositions: vec![vec![6], vec![4, 2]],
        accessory_scope: AccessorySearchScope::ActivePairs,
        accessory_source: ContributionSource::TotalAccessory,
        accessory_relevance: Relevance::AnyValid,
        match_mode: MatchMode::All,
        criteria,
    }
}
fn run(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    q: NinjaGeneratorQuery,
) -> NinjaSearch {
    run_with_stats(n, e, a, q, &eq::stats())
}
fn run_with_stats(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    q: NinjaGeneratorQuery,
    stats: &StatCatalogue,
) -> NinjaSearch {
    let nr: Vec<_> = n.iter().collect();
    let er = eq::refs_of(e);
    let ar = acc::refs_of(a);
    NinjaSearch::build(
        &SearchCatalogue {
            ninjas: &nr,
            equipment: &er,
            accessories: &ar,
            stats,
        },
        q,
        SearchLimits::default(),
    )
    .unwrap()
}

#[test]
fn defensive_cc_baseline_keeps_enemy_scope_and_is_available_as_a_generator_dimension() {
    let (mut n, e, a) = fixtures();
    n.talent_awakenings.clear();
    n.talent.effects = serde_json::from_value(json!([{
        "id":"effect:enemy-control", "trigger":"ALWAYS", "resolution_timing":"IMMEDIATE", "lifetime":{"type":"WHILE_SOURCE_ACTIVE"},
        "target":{"side":"ENEMY","selection":"ALL","roles":["SUPPORT"]}, "conditions":[], "calculation_support":"FULL",
        "actions":[{"type":"MODIFY_STAT","stat_id":"stat:control_rate","operation":"ADD_PERCENT_POINTS","value":-25,"stacking_rule":"ADDITIVE"}]
    }])).unwrap();
    for (opponent, expected) in [
        (None, false),
        (
            Some(OpponentScope {
                gender: None,
                role: Some(NinjaRole::Support),
                nature: None,
            }),
            true,
        ),
        (
            Some(OpponentScope {
                gender: None,
                role: Some(NinjaRole::Assaulter),
                nature: None,
            }),
            false,
        ),
    ] {
        let mut q = query(
            &n,
            &e,
            &a,
            vec![criterion(
                "stat:control_resistance",
                "ADD_PERCENT_POINTS|ADDITIVE",
                Comparator::Gte,
                25.0,
            )],
        );
        q.opponent = opponent;
        let result = run_with_stats(
            &[n.clone()],
            &e,
            &a,
            q,
            &serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap(),
        );
        assert_eq!(result.preflight.len(), 1);
        assert_eq!(result.preflight[0].baseline_satisfies, expected);
        assert_eq!(result.preflight[0].context.opponent, opponent);
    }
}
fn criterion(stat: &str, kind: &str, cmp: Comparator, value: f64) -> Criterion {
    eq::crit(stat, Some(kind), cmp, value)
}
fn amount(entry: &engine::LedgerEntry, c: &Criterion) -> bool {
    engine::semantic_filter::ContributionKind {
        operation: entry.operation,
        stacking_rule: entry.stacking_rule.clone(),
        cap_policy: entry.cap_policy,
    }
    .id()
        == c.kind.clone().unwrap()
        && domain::contribution_applies_to_requirement(&entry.stat_id.0, &c.stat_id.0)
}
fn projected<'a>(
    entries: impl Iterator<Item = &'a engine::LedgerEntry>,
    c: &Criterion,
) -> Option<f64> {
    let values: Vec<_> = entries.filter(|e| amount(e, c)).map(|e| e.value).collect();
    (!values.is_empty()).then(|| values.iter().sum())
}
fn products<T: Clone>(choices: &[Vec<T>], i: usize, path: &mut Vec<T>, out: &mut Vec<Vec<T>>) {
    if i == choices.len() {
        out.push(path.clone());
        return;
    }
    for c in &choices[i] {
        path.push(c.clone());
        products(choices, i + 1, path, out);
        path.pop();
    }
}
fn key(b: &ManualNinjaBuild) -> String {
    serde_json::to_string(b).unwrap()
}
fn oracle(
    n: &NinjaDefinition,
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    q: &NinjaGeneratorQuery,
) -> BTreeSet<String> {
    oracle_with_stats(n, e, a, q, &eq::stats())
}
fn oracle_with_stats(
    n: &NinjaDefinition,
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    q: &NinjaGeneratorQuery,
    stats: &StatCatalogue,
) -> BTreeSet<String> {
    let er = eq::refs_of(e);
    let ar = acc::refs_of(a);
    let mut ec = vec![vec![]; 6];
    let mut ac = vec![vec![]; 8];
    for s in &q.equipment.candidates {
        let p = e
            .iter()
            .find(|d| d.id == s.set_id)
            .unwrap()
            .pieces
            .iter()
            .find(|p| p.id == s.piece_id)
            .unwrap();
        if p.slot == EquipmentSlot::Weapon
            && engine::weapon_compatibility(n.combat_type, p.weapon_kind.unwrap())
                != engine::WeaponCompatibility::Compatible
        {
            continue;
        }
        ec[EquipmentSlot::ALL
            .iter()
            .position(|slot| *slot == p.slot)
            .unwrap()]
        .push(s.clone());
    }
    for s in &q.accessories.candidates {
        let p = a
            .iter()
            .find(|d| d.id == s.set_id)
            .unwrap()
            .pieces
            .iter()
            .find(|p| p.id == s.piece_id)
            .unwrap();
        ac[AccessorySlot::ALL
            .iter()
            .position(|slot| *slot == p.slot)
            .unwrap()]
        .push(s.clone());
    }
    let mut es = vec![];
    let mut az = vec![];
    products(&ec, 0, &mut vec![], &mut es);
    products(&ac, 0, &mut vec![], &mut az);
    let mut builds = BTreeSet::new();
    for stage in engine::available_awakening_stages(n)
        .unwrap()
        .into_iter()
        .filter(|s| q.ninjas.awakenings.contains(s))
    {
        for nature in &q.ninjas.natures {
            let profile = ProfileNinja {
                opponent: None,
                character_id: n.id.clone(),
                awakening_stage: stage.clone(),
                nature: *nature,
            };
            let owner = ninja_actor(n, &profile);
            let baseline = evaluate_ninja(n, &profile, stats).unwrap();
            let mut ev = vec![];
            for selections in &es {
                let mut counts = BTreeMap::<ContentId, usize>::new();
                for s in selections {
                    *counts.entry(s.set_id.clone()).or_default() += 1
                }
                let mut comp: Vec<_> = counts.values().copied().collect();
                comp.sort_by(|a, b| b.cmp(a));
                if !q.compositions.contains(&comp) {
                    continue;
                }
                let x: ManualEquipmentLoadout = serde_json::from_value(serde_json::Value::Object(
                    eq::SLOT_NAMES
                        .iter()
                        .zip(selections)
                        .map(|(slot, s)| (slot.to_lowercase(), serde_json::to_value(s).unwrap()))
                        .collect(),
                ))
                .unwrap();
                let out = engine::equipment_build::evaluate_equipment_build_for(
                    &x,
                    &er,
                    stats,
                    Some(&owner),
                )
                .unwrap();
                ev.push((x, out));
            }
            for selections in &az {
                let x: ManualAccessoryLoadout = serde_json::from_value(serde_json::Value::Object(
                    acc::SLOT_NAMES
                        .iter()
                        .zip(selections)
                        .map(|(slot, s)| (slot.to_lowercase(), serde_json::to_value(s).unwrap()))
                        .collect(),
                ))
                .unwrap();
                let out = engine::accessory_build::evaluate_accessory_build_for(
                    &x,
                    &ar,
                    stats,
                    Some(&owner),
                )
                .unwrap();
                if q.accessory_scope == AccessorySearchScope::ActivePairs
                    && out.pairs.iter().any(|p| p.stage.is_none())
                {
                    continue;
                }
                if q.accessory_relevance == Relevance::EverySetContributes {
                    let used: BTreeSet<_> = selections.iter().map(|s| &s.set_id).collect();
                    let contributes = used.iter().all(|id| {
                        let mut elements = BTreeMap::<String, Vec<&engine::LedgerEntry>>::new();
                        for b in &out.ledger {
                            if &b.source.set_id != *id
                                || q.accessory_source == ContributionSource::SetBonuses
                                    && b.source.piece_id.is_some()
                            {
                                continue;
                            }
                            elements
                                .entry(format!(
                                    "{:?}/{:?}/{:?}",
                                    b.source.piece_id, b.source.pair, b.source.threshold
                                ))
                                .or_default()
                                .push(&b.entry)
                        }
                        elements.values().any(|entries| {
                            q.criteria.iter().any(|c| {
                                projected(entries.iter().copied(), c).is_some_and(|v| {
                                    match c.comparator {
                                        Comparator::Gte | Comparator::Gt => v > 0.0,
                                        Comparator::Lte | Comparator::Lt => v < 0.0,
                                        Comparator::Eq => v != 0.0,
                                    }
                                })
                            })
                        })
                    });
                    if !contributes {
                        continue;
                    }
                }
                for (el, eo) in &ev {
                    let holds = q.criteria.iter().map(|c| {
                        let values = [
                            projected(baseline.ledger.iter().map(|b| &b.entry), c),
                            projected(eo.ledger.iter().map(|b| &b.entry), c),
                            projected(
                                out.ledger
                                    .iter()
                                    .filter(|b| {
                                        q.accessory_source == ContributionSource::TotalAccessory
                                            || b.source.piece_id.is_none()
                                    })
                                    .map(|b| &b.entry),
                                c,
                            ),
                        ];
                        values.iter().any(Option::is_some)
                            && c.comparator
                                .holds(values.into_iter().flatten().sum(), c.value)
                    });
                    let matched = if q.criteria.is_empty() {
                        true
                    } else {
                        match q.match_mode {
                            MatchMode::All => holds.clone().all(|b| b),
                            MatchMode::Any => holds.clone().any(|b| b),
                        }
                    };
                    if matched {
                        builds.insert(key(&ManualNinjaBuild {
                            pvp: None,
                            profile: profile.clone(),
                            equipment: el.clone(),
                            accessories: x.clone(),
                        }));
                    }
                }
            }
        }
    }
    builds
}
fn enumerate(search: &mut NinjaSearch, n: &NinjaDefinition) -> BTreeSet<String> {
    let mut builds = BTreeSet::new();
    let mut family_offset = 0;
    loop {
        let families = search.families(&n.id, family_offset, 25).unwrap();
        if families.is_empty() {
            break;
        }
        family_offset += families.len();
        for family in families {
            let mut sum = 0usize;
            let mut offset = 0;
            loop {
                let page = search
                    .profiles(family.id, offset, 25, SearchLimits::default())
                    .unwrap();
                assert!(page.issue.is_none(), "{:?}", page.issue);
                for p in &page.items {
                    let mut concrete = BigCount::zero();
                    loop {
                        let page = search
                            .concrete(
                                family.id,
                                p.id,
                                concrete.clone(),
                                25,
                                SearchLimits::default(),
                            )
                            .unwrap();
                        for b in &page.items {
                            assert!(
                                builds.insert(key(b)),
                                "Overlapping family/profile partitions"
                            );
                        }
                        sum += page.items.len();
                        concrete = BigCount(concrete.0 + page.items.len());
                        if !page.has_more {
                            break;
                        }
                    }
                    assert_eq!(
                        p.concrete_count, concrete,
                        "Profile count must equal compatible recovery"
                    );
                }
                offset += page.items.len();
                if !page.has_more {
                    assert_eq!(
                        page.count.value.as_ref().unwrap().decimal(),
                        offset.to_string()
                    );
                    break;
                }
            }
            assert_eq!(
                family.concrete_builds.value.unwrap().decimal(),
                sum.to_string()
            );
        }
    }
    assert_eq!(
        search
            .ninjas
            .iter()
            .find(|r| r.ninja_id == n.id)
            .unwrap()
            .concrete_builds
            .value
            .as_ref()
            .unwrap()
            .decimal(),
        builds.len().to_string()
    );
    builds
}
#[test]
fn differential_complete_builds_all_any_scopes_relevance_and_nonmonotonic_bonuses() {
    let (n, e, a) = fixtures();
    let cases = vec![
        vec![],
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Gte,
            90.0,
        )],
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Lte,
            84.0,
        )],
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Eq,
            90.0,
        )],
        vec![criterion(
            "stat:physical_attack",
            eq::PERCENT,
            Comparator::Gte,
            20.0,
        )],
        vec![criterion(
            "stat:control_resistance",
            eq::PERCENT,
            Comparator::Eq,
            0.0,
        )],
        vec![criterion("stat:speed", eq::FLAT, Comparator::Lt, -2.0)],
        vec![
            criterion("stat:damage_rate", eq::PERCENT, Comparator::Gt, 99.0),
            criterion("stat:physical_attack", eq::PERCENT, Comparator::Gte, 20.0),
        ],
    ];
    for (i, criteria) in cases.into_iter().enumerate() {
        let mut q = query(&n, &e, &a, criteria);
        if i % 2 == 1 {
            q.match_mode = MatchMode::Any
        }
        if i == 2 || i == 6 {
            q.accessory_scope = AccessorySearchScope::AllComplete
        }
        if i == 3 {
            q.accessory_relevance = Relevance::EverySetContributes;
            q.accessory_source = ContributionSource::SetBonuses
        }
        let expected = oracle(&n, &e, &a, &q);
        let mut s = run(std::slice::from_ref(&n), &e, &a, q);
        assert_eq!(enumerate(&mut s, &n), expected, "case {i}");
    }
}
#[test]
fn identity_pool_multiselection_unavailable_context_without_fallback() {
    let (n, e, a) = fixtures();
    let mut q = query(&n, &e, &a, vec![]);
    q.ninjas.awakenings = vec![
        Stage("BASE".into()),
        Stage("AW1".into()),
        Stage("AW2".into()),
    ];
    q.ninjas.natures = vec![Nature::Fire, Nature::Water];
    q.ninjas.ninja_ids.push(n.id.clone());
    let s = run(std::slice::from_ref(&n), &e, &a, q.clone());
    assert_eq!(s.ninjas.len(), 1);
    assert_eq!(s.ninjas[0].eligible_contexts, 4);
    let families = s.families(&n.id, 0, 25).unwrap();
    assert_eq!(families.len(), 4);
    assert!(
        families
            .iter()
            .all(|f| f.context.awakening_stage.0 != "AW2")
    );
    q.ninjas.awakenings = vec![Stage("AW2".into())];
    assert_eq!(
        run(std::slice::from_ref(&n), &e, &a, q.clone()).ninjas[0]
            .concrete_builds
            .value
            .as_ref()
            .unwrap()
            .decimal(),
        "0"
    );
    q.ninjas.ninja_ids.clear();
    assert!(run(std::slice::from_ref(&n), &e, &a, q).ninjas.is_empty());
}
#[test]
fn baseline_sufficient_still_obeys_relevance_and_keeps_signed_residuals() {
    let (n, e, a) = fixtures();
    let q = query(
        &n,
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Gte,
            50.0,
        )],
    );
    let s = run(std::slice::from_ref(&n), &e, &a, q.clone());
    assert_eq!(s.preflight[0].residuals[0], -35.0);
    assert!(s.preflight[0].baseline_satisfies);
    let count = s.ninjas[0].concrete_builds.value.clone().unwrap();
    let mut constrained = q;
    constrained.accessory_relevance = Relevance::EverySetContributes;
    let c = run(std::slice::from_ref(&n), &e, &a, constrained);
    assert!(c.ninjas[0].concrete_builds.value.as_ref().unwrap() < &count);
    let q = query(
        &n,
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Gte,
            90.0,
        )],
    );
    assert_eq!(run(&[n], &e, &a, q).preflight[0].residuals[0], 5.0);
}
#[test]
fn weapon_compatibility_and_impossible_queries_are_certified() {
    let (mut n, mut e, a) = fixtures();
    n.combat_type = Some(CombatType::Genjutsu);
    let q = query(&n, &e, &a, vec![]);
    assert_eq!(
        run(std::slice::from_ref(&n), &e, &a, q).ninjas[0]
            .concrete_builds
            .value
            .as_ref()
            .unwrap()
            .decimal(),
        "0"
    );
    e[0].pieces[0].weapon_kind = Some(WeaponKind::Scroll);
    let q = query(&n, &e, &a, vec![]);
    let mut s = run(std::slice::from_ref(&n), &e, &a, q);
    for f in s.families(&n.id, 0, 25).unwrap() {
        let p = s.profiles(f.id, 0, 1, SearchLimits::default()).unwrap();
        let concrete = s
            .concrete(
                f.id,
                p.items[0].id,
                BigCount::zero(),
                1,
                SearchLimits::default(),
            )
            .unwrap();
        assert_eq!(
            concrete.items[0].equipment.weapon.as_ref().unwrap().set_id,
            e[0].id
        )
    }
    let q = query(
        &n,
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Gte,
            10000.0,
        )],
    );
    assert_eq!(
        run(&[n], &e, &a, q).ninjas[0]
            .families
            .value
            .as_ref()
            .unwrap()
            .decimal(),
        "0"
    );
}
#[test]
fn profiles_split_requested_dimensions_only_and_preserve_exact_values() {
    let (n, _, a) = fixtures();
    let e = vec![eq::definition(
        "stage",
        "BASE",
        "stat:hp",
        0.5,
        vec![],
        vec![eq::variant("stage", "R1", "stat:hp", 1.5, vec![])],
    )];
    let mut q = query(&n, &e, &a, vec![]);
    q.compositions = vec![vec![6]];
    q.accessories.candidates.retain(|s| s.set_id == a[0].id);
    let mut s = run(std::slice::from_ref(&n), &e, &a, q.clone());
    let f = s.families(&n.id, 0, 25).unwrap()[0].clone();
    let p = s.profiles(f.id, 0, 25, SearchLimits::default()).unwrap();
    assert_eq!(p.items.len(), 1);
    assert_eq!(p.items[0].equipment.concrete_count.decimal(), "64");
    q.criteria = vec![criterion("stat:hp", eq::FLAT, Comparator::Gte, 0.0)];
    let mut s = run(std::slice::from_ref(&n), &e, &a, q);
    let f = s.families(&n.id, 0, 25).unwrap()[0].clone();
    let p = s.profiles(f.id, 0, 25, SearchLimits::default()).unwrap();
    assert_eq!(p.items.len(), 7);
    let er = eq::refs_of(&e);
    for cp in p.items {
        let page = s
            .concrete(f.id, cp.id, BigCount::zero(), 25, SearchLimits::default())
            .unwrap();
        for b in page.items {
            let owner = ninja_actor(&n, &b.profile);
            let evaluated = engine::equipment_build::evaluate_equipment_build_for(
                &b.equipment,
                &er,
                &eq::stats(),
                Some(&owner),
            )
            .unwrap();
            let total = projected(
                evaluated.ledger.iter().map(|b| &b.entry),
                &s.query.criteria[0],
            )
            .unwrap();
            assert_eq!(cp.equipment.contributions[0].units, (total * 1e6) as i64);
        }
    }
}
#[test]
fn counts_roundtrip_above_u64_and_limits_never_claim_zero() {
    let n: BigCount = serde_json::from_str("\"824149017292202950707380224\"").unwrap();
    assert_eq!(
        serde_json::to_string(&n).unwrap(),
        "\"824149017292202950707380224\""
    );
    assert!(serde_json::from_str::<BigCount>("123").is_err());
    let (n, e, a) = fixtures();
    let q = query(&n, &e, &a, vec![]);
    let nr = vec![&n];
    let er = eq::refs_of(&e);
    let ar = acc::refs_of(&a);
    let s = NinjaSearch::build(
        &SearchCatalogue {
            ninjas: &nr,
            equipment: &er,
            accessories: &ar,
            stats: &eq::stats(),
        },
        q,
        SearchLimits {
            preparation: 0,
            states: 0,
            transitions: 0,
        },
    )
    .unwrap();
    assert_eq!(
        s.ninjas[0].concrete_builds.status,
        CountStatus::NotCertified
    );
    assert!(s.ninjas[0].concrete_builds.value.is_none());
    let mut s = run(std::slice::from_ref(&n), &e, &a, query(&n, &e, &a, vec![]));
    let f = s.families(&n.id, 0, 25).unwrap()[0].clone();
    let p = s
        .profiles(
            f.id,
            0,
            1,
            SearchLimits {
                preparation: 0,
                states: 0,
                transitions: 0,
            },
        )
        .unwrap();
    assert_eq!(p.count.status, CountStatus::NotCertified);
    assert!(p.items.is_empty());
    assert!(p.has_more);
}

#[test]
fn huge_universe_is_counted_without_structural_enumeration() {
    let n = ninja();
    let e: Vec<_> = (0..25)
        .map(|i| eq::definition(&format!("u{i:02}"), "BASE", "stat:hp", 1.0, vec![], vec![]))
        .collect();
    let a: Vec<_> = (0..25)
        .map(|i| acc::set(&format!("u{i:02}"), &["BASE"], 0).build())
        .collect();
    let mut q = query(&n, &e, &a, vec![]);
    q.compositions = engine::equipment_generator::possible_compositions(e.len());
    q.accessory_scope = AccessorySearchScope::AllComplete;
    let s = run(std::slice::from_ref(&n), &e, &a, q);
    let expected = num_bigint::BigUint::from(25u32).pow(14);
    assert_eq!(
        s.ninjas[0].concrete_builds.value.as_ref().unwrap().0,
        expected
    );
    assert!(expected > num_bigint::BigUint::from(u64::MAX));
    let families = s.families(&n.id, 0, 25).unwrap();
    assert_eq!(families.len(), 1);
    assert!(families[0].universal);
    assert_eq!(families[0].combined_profiles.status, CountStatus::Pending);
}
#[test]
fn standard_and_advanced_equipment_scopes_are_explicit() {
    let (n, mut e, mut a) = fixtures();
    e.push(eq::definition("c", "BASE", "stat:hp", 1.0, vec![], vec![]));
    a.truncate(1);
    for (composition, expected) in [(vec![2, 2, 2], 90), (vec![5, 1], 36), (vec![3, 2, 1], 360)] {
        let mut q = query(&n, &e, &a, vec![]);
        q.compositions = vec![composition];
        let s = run(std::slice::from_ref(&n), &e, &a, q);
        assert_eq!(
            s.ninjas[0]
                .concrete_builds
                .value
                .as_ref()
                .unwrap()
                .decimal(),
            expected.to_string()
        );
    }
}
#[test]
fn precision_limits_unknown_compatibility_and_absent_scopes_are_honest() {
    let (mut n, mut e, a) = fixtures();
    n.combat_type = None;
    let s = run(std::slice::from_ref(&n), &e, &a, query(&n, &e, &a, vec![]));
    assert_eq!(
        s.ninjas[0].concrete_builds.status,
        CountStatus::NotCertified
    );
    n.combat_type = Some(CombatType::Taijutsu);
    e[0].pieces[0].stats[0].value = 0.1;
    let s = run(
        std::slice::from_ref(&n),
        &e,
        &a,
        query(
            &n,
            &e,
            &a,
            vec![criterion("stat:hp", eq::FLAT, Comparator::Gte, 0.0)],
        ),
    );
    assert_eq!(
        s.ninjas[0].concrete_builds.status,
        CountStatus::NotCertified
    );
    let mut q = query(&n, &e, &a, vec![]);
    q.compositions.clear();
    let nr = vec![&n];
    let er = eq::refs_of(&e);
    let ar = acc::refs_of(&a);
    let error = NinjaSearch::build(
        &SearchCatalogue {
            ninjas: &nr,
            equipment: &er,
            accessories: &ar,
            stats: &eq::stats(),
        },
        q,
        SearchLimits::default(),
    )
    .err()
    .unwrap();
    assert_eq!(error.code, "INVALID_SCOPE");
}
#[test]
fn canonical_epsilon_and_kind_cap_boundaries_use_the_original_predicate() {
    let (n, mut e, a) = fixtures();
    for comparator in [
        Comparator::Gte,
        Comparator::Gt,
        Comparator::Lte,
        Comparator::Lt,
        Comparator::Eq,
    ] {
        for value in [90.0 + 89e-9, 90.0 + 91e-9] {
            let q = query(
                &n,
                &e,
                &a,
                vec![criterion(
                    "stat:damage_rate",
                    eq::PERCENT,
                    comparator,
                    value,
                )],
            );
            let expected = oracle(&n, &e, &a, &q);
            let mut s = run(std::slice::from_ref(&n), &e, &a, q);
            assert_eq!(enumerate(&mut s, &n), expected);
        }
    }
    let action = &mut e[0].set_bonuses[0].effects[0].actions[0];
    if let EffectAction::ModifyStat {
        cap_policy,
        stacking_rule,
        ..
    } = action
    {
        *cap_policy = Some(CapPolicy::CanExceedCap);
        *stacking_rule = None
    }
    let q = query(
        &n,
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            "ADD_PERCENT_POINTS|CAN_EXCEED_CAP",
            Comparator::Gte,
            5.0,
        )],
    );
    let expected = oracle(&n, &e, &a, &q);
    let mut s = run(std::slice::from_ref(&n), &e, &a, q);
    assert_eq!(enumerate(&mut s, &n), expected);
    assert!(!expected.is_empty());
}
#[test]
fn multi_stat_all_differential_and_canonical_order_ignore_comparator_preference() {
    let (n, e, a) = fixtures();
    let mut q = query(
        &n,
        &e,
        &a,
        vec![
            criterion("stat:damage_rate", eq::PERCENT, Comparator::Gte, 90.0),
            criterion("stat:physical_attack", eq::PERCENT, Comparator::Gte, 20.0),
        ],
    );
    let expected = oracle(&n, &e, &a, &q);
    let mut s = run(std::slice::from_ref(&n), &e, &a, q.clone());
    assert_eq!(enumerate(&mut s, &n), expected);
    q.criteria = vec![criterion(
        "stat:damage_rate",
        eq::PERCENT,
        Comparator::Gte,
        -100.0,
    )];
    let mut gte = run(std::slice::from_ref(&n), &e, &a, q.clone());
    q.criteria[0].comparator = Comparator::Lte;
    q.criteria[0].value = 10000.0;
    let mut lte = run(std::slice::from_ref(&n), &e, &a, q);
    let gf = gte.families(&n.id, 0, 1).unwrap()[0].clone();
    let lf = lte.families(&n.id, 0, 1).unwrap()[0].clone();
    assert_eq!(
        serde_json::to_value(
            gte.profiles(gf.id, 0, 5, SearchLimits::default())
                .unwrap()
                .items
        )
        .unwrap(),
        serde_json::to_value(
            lte.profiles(lf.id, 0, 5, SearchLimits::default())
                .unwrap()
                .items
        )
        .unwrap()
    );
}

#[test]
fn equal_totals_do_not_merge_source_breakdowns_and_nonmonotonic_stages_are_exact() {
    let (n, e, mut a) = fixtures();
    let q = query(
        &n,
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Eq,
            103.0,
        )],
    );
    let mut s = run(std::slice::from_ref(&n), &e, &a, q);
    let mut splits = BTreeSet::new();
    for family in s.families(&n.id, 0, 25).unwrap() {
        let mut offset = 0;
        loop {
            let page = s
                .profiles(family.id, offset, 25, SearchLimits::default())
                .unwrap();
            for p in &page.items {
                assert_eq!(p.total[0].units, 103000000);
                splits.insert((
                    p.equipment.contributions[0].units,
                    p.accessories.contributions[0].units,
                ));
            }
            offset += page.items.len();
            if !page.has_more {
                break;
            }
        }
    }
    assert!(splits.len() > 1);
    let bonus = |stage: &str, value: f64| {
        eq::bonus(
            6,
            stage,
            vec![eq::own(stage, &[("stat:damage_rate", eq::PCT, value)])],
        )
    };
    let e = vec![eq::definition(
        "nonmonotonic",
        "BASE",
        "stat:hp",
        0.5,
        vec![bonus("BASE", 10.0)],
        vec![eq::variant(
            "nonmonotonic",
            "R1",
            "stat:hp",
            1.5,
            vec![bonus("R1", -10.0)],
        )],
    )];
    a.truncate(1);
    let mut q = query(
        &n,
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Gte,
            90.0,
        )],
    );
    q.compositions = vec![vec![6]];
    let expected = oracle(&n, &e, &a, &q);
    let mut s = run(std::slice::from_ref(&n), &e, &a, q);
    assert_eq!(enumerate(&mut s, &n), expected);
    assert_eq!(expected.len(), 63);
}

#[test]
fn actual_support_cc230_reduced_pool_oracle() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let stats: StatCatalogue =
        serde_json::from_str(&std::fs::read_to_string(root.join("stats.json")).unwrap()).unwrap();
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("catalogue.json")).unwrap())
            .unwrap();
    let mut n = vec![];
    let mut e = vec![];
    let mut a = vec![];
    for p in manifest["content_files"].as_array().unwrap() {
        let raw = std::fs::read_to_string(root.join(p.as_str().unwrap())).unwrap();
        if let Ok(x) = serde_json::from_str::<NinjaDefinition>(&raw) {
            n.push(x)
        } else if let Ok(x) = serde_json::from_str::<EquipmentSetDefinition>(&raw) {
            e.push(x)
        } else if let Ok(x) = serde_json::from_str::<AccessorySetDefinition>(&raw) {
            a.push(x)
        }
    }
    e.retain(|d| ["equipment_set:guren", "equipment_set:oblivion"].contains(&d.id.0.as_str()));
    a.retain(|d| {
        [
            "accessory_set:yaksa",
            "accessory_set:summoning",
            "accessory_set:sarutobi_attack",
        ]
        .contains(&d.id.0.as_str())
    });

    let selected: Vec<_> = n
        .iter()
        .filter(|x| {
            [
                "Kamado Nezuko",
                "Natsu Dragneel",
                "Awakened Mitsuki",
                "Uchiha Madara (Moon's Eye)",
                "Otsutsuki Jigen",
                "Jugo Sage",
            ]
            .contains(&x.name.as_str())
        })
        .cloned()
        .collect();
    assert_eq!(selected.len(), 6);
    for value in [230.0, 216.0] {
        let mut q = query(
            &selected[0],
            &e,
            &a,
            vec![criterion(
                "stat:control_resistance",
                eq::PERCENT,
                Comparator::Gte,
                value,
            )],
        );
        q.ninjas.awakenings = ["BASE", "AW1", "AW2", "AW3"]
            .map(|s| Stage(s.into()))
            .to_vec();
        q.ninjas.natures = vec![
            Nature::Fire,
            Nature::Water,
            Nature::Earth,
            Nature::Wind,
            Nature::Thunder,
        ];
        q.ninjas.ninja_ids = selected.iter().map(|x| x.id.clone()).collect();
        q.compositions = vec![vec![6], vec![4, 2], vec![2, 2, 2]];
        q.equipment.candidates.retain(|s| s.stage.0 == "BASE");
        q.accessory_relevance = Relevance::EverySetContributes;
        q.accessories.candidates = acc::pool_of(&a)
            .into_iter()
            .filter(|s| {
                s.stage.0 == "BASE"
                    && [
                        "accessory_piece:yaksa_headband",
                        "accessory_piece:yaksa_necklace",
                        "accessory_piece:summoning_pendant",
                        "accessory_piece:summoning_amulet",
                        "accessory_piece:sarutobi_attack_bangle",
                        "accessory_piece:sarutobi_attack_bracelet",
                        "accessory_piece:summoning_gloves",
                        "accessory_piece:summoning_ring",
                    ]
                    .contains(&s.piece_id.0.as_str())
            })
            .collect();
        q.accessories
            .candidates
            .extend(acc::pool_of(&a).into_iter().filter(|s| {
                s.set_id.0.as_str() == "accessory_set:summoning"
                    && s.stage.0 == "BASE"
                    && (s.piece_id.0.ends_with("_headband") || s.piece_id.0.ends_with("_necklace"))
            }));
        assert_eq!(q.equipment.candidates.len(), 16);
        assert_eq!(q.accessories.candidates.len(), 10);
        let mut group = run_with_stats(&n, &e, &a, q.clone(), &stats);
        let mut supports = q.clone();
        supports.ninjas.ninja_ids = selected
            .iter()
            .filter(|n| n.combat_type == Some(CombatType::Genjutsu))
            .map(|n| n.id.clone())
            .collect();
        let mut support_group = run_with_stats(&n, &e, &a, supports, &stats);
        for ninja in &selected {
            let expected = oracle_with_stats(ninja, &e, &a, &q, &stats);
            let actual = enumerate(&mut group, ninja);
            assert_eq!(actual, expected, "{} threshold {}", ninja.name, value);
            let mut one = q.clone();
            one.ninjas.ninja_ids = vec![ninja.id.clone()];
            let mut alone = run_with_stats(&n, &e, &a, one, &stats);
            assert_eq!(actual, enumerate(&mut alone, ninja));
            if ninja.combat_type == Some(CombatType::Genjutsu) {
                assert_eq!(actual, enumerate(&mut support_group, ninja));
            }
            let counts = if value == 230.0 {
                [0, 0, 180, 342, 816, 1240]
            } else {
                [90, 225, 342, 412, 1144, 1880]
            };
            let names = [
                "Kamado Nezuko",
                "Natsu Dragneel",
                "Awakened Mitsuki",
                "Uchiha Madara (Moon's Eye)",
                "Otsutsuki Jigen",
                "Jugo Sage",
            ];
            assert_eq!(
                expected.len(),
                counts[names.iter().position(|name| *name == ninja.name).unwrap()]
            );
            if value == 230.0 && ["Kamado Nezuko", "Natsu Dragneel"].contains(&ninja.name.as_str())
            {
                assert!(expected.is_empty())
            } else {
                assert!(!expected.is_empty(), "{} threshold {}", ninja.name, value)
            }
            println!(
                "ORACLE {}",
                serde_json::json!({"ninja":ninja.name,"threshold":value,"eligible_contexts":alone.preflight.len(),"brute_force":expected.len(),"generator":actual.len(),"families":alone.ninjas[0].families})
            );
            for text in actual {
                let build: ManualNinjaBuild = serde_json::from_str(&text).unwrap();
                let s = build.equipment.weapon.as_ref().unwrap();
                let p = e
                    .iter()
                    .find(|d| d.id == s.set_id)
                    .unwrap()
                    .pieces
                    .iter()
                    .find(|p| p.id == s.piece_id)
                    .unwrap();
                assert_eq!(
                    engine::weapon_compatibility(ninja.combat_type, p.weapon_kind.unwrap()),
                    engine::WeaponCompatibility::Compatible
                );
            }
        }
    }
}

#[test]
fn mixed_weapon_siblings_are_filtered_before_compression_and_unranking() {
    // Kunai is the canonical unbound piece. It must never invalidate its Scroll sibling.
    let e = vec![
        eq::SetSpec {
            id: "mixed".into(),
            stages: vec!["BASE".into(), "R1".into()],
            source: 0,
            weapons: 3,
            slots: vec![1, 2, 3, 4, 5],
            piece: |_, _, stage, _| Some(("stat:hp", stage as f64 + 1.0)),
            salt: 0,
            bonuses: vec![],
        }
        .build(),
    ];
    let (_, _, mut a) = fixtures();
    a.truncate(1);
    let mut support = ninja();
    support.id = ContentId("ninja:support".into());
    support.role = NinjaRole::Support;
    support.combat_type = Some(CombatType::Genjutsu);
    let mut assaulter = ninja();
    assaulter.id = ContentId("ninja:assaulter".into());
    let mut vanguard = ninja();
    vanguard.id = ContentId("ninja:vanguard".into());
    vanguard.role = NinjaRole::Vanguard;
    vanguard.combat_type = Some(CombatType::Ninjutsu);
    let ninjas = vec![support, assaulter, vanguard];
    let mut q = query(
        &ninjas[0],
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Gte,
            50.0,
        )],
    );
    q.ninjas.ninja_ids = ninjas.iter().map(|n| n.id.clone()).collect();
    q.compositions = vec![vec![6]];
    q.equipment.candidates.push(
        q.equipment
            .candidates
            .iter()
            .find(|s| s.piece_id.0.ends_with("weapon2"))
            .unwrap()
            .clone(),
    );
    let mut search = run(&ninjas, &e, &a, q.clone());
    for n in &ninjas {
        let expected = oracle(n, &e, &a, &q);
        let expected_count = if n.combat_type == Some(CombatType::Genjutsu) {
            64
        } else {
            128
        };
        assert_eq!(expected.len(), expected_count);
        let families = search.families(&n.id, 0, 25).unwrap();
        assert_eq!(families.len(), 1);
        assert_eq!(
            families[0]
                .concrete_builds
                .value
                .as_ref()
                .unwrap()
                .decimal(),
            expected_count.to_string()
        );
        let profiles = search
            .profiles(families[0].id, 0, 25, SearchLimits::default())
            .unwrap();
        assert_eq!(profiles.items.len(), 1);
        assert!(!profiles.has_more);
        assert_eq!(
            profiles.items[0].concrete_count.decimal(),
            expected_count.to_string()
        );
        let actual = enumerate(&mut search, n);
        assert_eq!(actual, expected);
        for text in actual {
            let b: ManualNinjaBuild = serde_json::from_str(&text).unwrap();
            let w = b.equipment.weapon.as_ref().unwrap();
            let kind = e[0]
                .pieces
                .iter()
                .find(|p| p.id == w.piece_id)
                .unwrap()
                .weapon_kind
                .unwrap();
            assert_eq!(
                engine::weapon_compatibility(n.combat_type, kind),
                engine::WeaponCompatibility::Compatible
            );
        }
    }
}

fn progressive_search(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    q: NinjaGeneratorQuery,
    operations: u64,
) -> (NinjaSearch, usize) {
    progressive_with_limit(n, e, a, q, operations, DEFAULT_LIVE_UNITS)
}

fn progressive_with_limit(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    q: NinjaGeneratorQuery,
    operations: u64,
    memory: usize,
) -> (NinjaSearch, usize) {
    let (n, e, a) = (n.to_vec(), e.to_vec(), a.to_vec());
    let mut task = SearchTask::with_memory_limit(memory, move |execution| {
        NinjaSearch::build_progressive(
            &SearchCatalogue {
                ninjas: &n.iter().collect::<Vec<_>>(),
                equipment: &eq::refs_of(&e),
                accessories: &acc::refs_of(&a),
                stats: &eq::stats(),
            },
            q,
            &[],
            SortLimits::default(),
            execution,
        )
    });
    let first = task.receive().unwrap();
    assert!(matches!(first, BatchEvent::Progress { .. }));
    let mut batches = 0;
    loop {
        batches += 1;
        match task.advance(operations).unwrap() {
            BatchEvent::Finished(result) => return (*result.unwrap(), batches),
            BatchEvent::Progress { .. } => {}
        }
        assert!(batches < 100_000);
    }
}

#[test]
fn progressive_small_batches_equal_complete_canonical_oracle_and_individual_searches() {
    let (n, e, a) = fixtures();
    let mut sibling = n.clone();
    sibling.id = "ninja:sibling".into();
    let mut support = n.clone();
    support.id = "ninja:support".into();
    support.combat_type = Some(CombatType::Genjutsu);
    support.role = NinjaRole::Support;
    let ninjas = vec![n, sibling, support];
    for (mode, criteria) in [
        (
            MatchMode::All,
            vec![
                criterion("stat:damage_rate", eq::PERCENT, Comparator::Gte, 100.0),
                criterion("stat:attack", eq::PERCENT, Comparator::Gte, 7.0),
            ],
        ),
        (
            MatchMode::Any,
            vec![
                criterion("stat:damage_rate", eq::PERCENT, Comparator::Gte, 100.0),
                criterion("stat:attack", eq::PERCENT, Comparator::Lt, 8.0),
            ],
        ),
    ] {
        let mut q = query(&ninjas[0], &e, &a, criteria);
        q.ninjas.ninja_ids = ninjas.iter().map(|n| n.id.clone()).collect();
        q.ninjas.awakenings = vec![Stage("BASE".into()), Stage("AW1".into())];
        q.ninjas.natures = vec![Nature::Earth, Nature::Water];
        q.match_mode = mode;
        let one_pass = run(&ninjas, &e, &a, q.clone());
        for operations in [7, 100_000] {
            let (mut batched, batches) = progressive_search(&ninjas, &e, &a, q.clone(), operations);
            assert_eq!(
                serde_json::to_value(&batched.ninjas).unwrap(),
                serde_json::to_value(&one_pass.ninjas).unwrap()
            );
            assert_eq!(
                serde_json::to_value(&batched.work).unwrap(),
                serde_json::to_value(&one_pass.work).unwrap()
            );
            assert!(batched.preflight.iter().all(|p| p.issue.is_none()));
            assert!(batched.statistics.relation_cache_hits > 0);
            if operations == 7 {
                assert!(batches > 1);
            }
            for ninja in &ninjas {
                let expected = oracle(ninja, &e, &a, &q);
                let actual = enumerate(&mut batched, ninja);
                assert_eq!(actual, expected, "{} batch {}", ninja.id, operations);
                let mut individual = q.clone();
                individual.ninjas.ninja_ids = vec![ninja.id.clone()];
                let (mut alone, _) = progressive_search(&ninjas, &e, &a, individual, operations);
                assert_eq!(enumerate(&mut alone, ninja), actual);
                let group_count = batched
                    .ninjas
                    .iter()
                    .find(|n| n.ninja_id == ninja.id)
                    .unwrap();
                assert_eq!(
                    serde_json::to_value(&group_count.families).unwrap(),
                    serde_json::to_value(&alone.ninjas[0].families).unwrap()
                );
                assert_eq!(
                    serde_json::to_value(&group_count.concrete_builds).unwrap(),
                    serde_json::to_value(&alone.ninjas[0].concrete_builds).unwrap()
                );
            }
        }
        let mut reversed = q.clone();
        reversed.ninjas.ninja_ids.reverse();
        reversed.ninjas.natures.reverse();
        reversed.ninjas.awakenings.reverse();
        let (reverse, _) = progressive_search(
            &ninjas.iter().cloned().rev().collect::<Vec<_>>(),
            &e,
            &a,
            reversed,
            7,
        );
        assert_eq!(
            serde_json::to_value(&reverse.ninjas).unwrap(),
            serde_json::to_value(&one_pass.ninjas).unwrap()
        );
        for ninja in &ninjas {
            let original: Vec<_> = one_pass.families(&ninja.id, 0, 25).unwrap();
            assert_eq!(
                serde_json::to_value(original).unwrap(),
                serde_json::to_value(reverse.families(&ninja.id, 0, 25).unwrap()).unwrap()
            );
        }
    }
}

#[test]
fn progressive_cancellation_keeps_stack_and_unfinished_counts_unknown() {
    let (n, e, a) = fixtures();
    let q = query(&n, &e, &a, vec![]);
    let expected = run(std::slice::from_ref(&n), &e, &a, q.clone());
    let mut partial = NinjaSearch::pending(q.clone(), &[]);
    let mut task = SearchTask::spawn(move |execution| {
        NinjaSearch::build_progressive(
            &SearchCatalogue {
                ninjas: &[&n],
                equipment: &eq::refs_of(&e),
                accessories: &acc::refs_of(&a),
                stats: &eq::stats(),
            },
            q,
            &[],
            SortLimits::default(),
            execution,
        )
    });
    if let BatchEvent::Progress {
        update: Some(update),
        work,
        peak_live_units,
        ..
    } = task.receive().unwrap()
    {
        partial.apply_update(update, work, peak_live_units);
    }
    assert_eq!(partial.ninjas[0].families.status, CountStatus::Pending);
    if let BatchEvent::Progress {
        update,
        work,
        peak_live_units,
        ..
    } = task.advance(1).unwrap()
    {
        if let Some(update) = update {
            partial.apply_update(update, work, peak_live_units);
        }
    } else {
        panic!("one operation must leave work pending");
    }
    assert_eq!(
        partial
            .progress(ExecutionStatus::Running, 1)
            .partial_contexts,
        1
    );
    let cancellation = task.cancellation();
    cancellation.cancel();
    assert!(cancellation.is_cancelled());
    task.resume();
    loop {
        match task.advance(13).unwrap() {
            BatchEvent::Progress { .. } => {}
            BatchEvent::Finished(result) => {
                let completed = result.unwrap();
                assert_eq!(
                    serde_json::to_value(&completed.work).unwrap(),
                    serde_json::to_value(&expected.work).unwrap()
                );
                assert_eq!(
                    serde_json::to_value(&completed.ninjas).unwrap(),
                    serde_json::to_value(&expected.ninjas).unwrap()
                );
                break;
            }
        }
    }
}

#[test]
fn memory_pressure_retries_the_context_and_preserves_earlier_variants() {
    let (n, mut e, a) = fixtures();
    e[0].set_bonuses[0].effects[0].target.natures = vec![Nature::Water];
    let mut q = query(&n, &e, &a, vec![]);
    let ninjas = std::slice::from_ref(&n);
    q.ninjas.natures = vec![Nature::Earth, Nature::Water];
    let limit = q
        .ninjas
        .natures
        .iter()
        .map(|nature| {
            let mut single = q.clone();
            single.ninjas.natures = vec![*nature];
            progressive_search(ninjas, &e, &a, single, 100000)
                .0
                .statistics
                .peak_live_units
        })
        .max()
        .unwrap()
        + 4;
    let (mut combined, _) = progressive_with_limit(ninjas, &e, &a, q.clone(), 100000, limit);
    assert!(
        combined.statistics.peak_live_units > limit,
        "must exercise eviction"
    );
    assert!(combined.preflight.iter().all(|p| p.issue.is_none()));
    assert_eq!(enumerate(&mut combined, &n), oracle(&n, &e, &a, &q));
}

#[test]
fn progressive_memory_failure_is_incomplete_and_never_a_certified_zero() {
    let (n, e, a) = fixtures();
    let q = query(&n, &e, &a, vec![]);
    let mut task = SearchTask::with_memory_limit(0, move |execution| {
        NinjaSearch::build_progressive(
            &SearchCatalogue {
                ninjas: &[&n],
                equipment: &eq::refs_of(&e),
                accessories: &acc::refs_of(&a),
                stats: &eq::stats(),
            },
            q,
            &[],
            SortLimits::default(),
            execution,
        )
    });
    task.receive().unwrap();
    loop {
        if let BatchEvent::Finished(result) = task.advance(100_000).unwrap() {
            let search = result.unwrap();
            assert_eq!(search.ninjas[0].families.status, CountStatus::NotCertified);
            assert!(search.ninjas[0].families.value.is_none());
            assert_eq!(
                search
                    .progress(ExecutionStatus::Incomplete, 1)
                    .unresolved_contexts,
                1
            );
            assert!(
                search.preflight[0]
                    .issue
                    .as_ref()
                    .unwrap()
                    .contains("memory")
            );
            break;
        }
    }
}

#[test]
fn cache_respects_gender_group_and_nature_selectors_in_compatible_gear() {
    let (n, mut e, a) = fixtures();
    let effect = &mut e[0].set_bonuses[0].effects[0];
    effect.target.genders = vec![Gender::Female];
    effect.target.character_group_ids = vec![GroupId("group:chosen".into())];
    effect.target.natures = vec![Nature::Earth];
    let mut ninjas = vec![];
    for (index, gender, groups) in [
        (0, Gender::Female, vec![GroupId("group:chosen".into())]),
        (1, Gender::Male, vec![GroupId("group:chosen".into())]),
        (2, Gender::Female, vec![]),
    ] {
        let mut ninja = n.clone();
        ninja.id = format!("ninja:selector-{index}").as_str().into();
        ninja.gender = Some(gender);
        ninja.character_group_ids = groups;
        ninjas.push(ninja);
    }
    let mut q = query(
        &ninjas[0],
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Gte,
            100.0,
        )],
    );
    q.ninjas.ninja_ids = ninjas.iter().map(|n| n.id.clone()).collect();
    q.ninjas.natures = vec![Nature::Earth, Nature::Water];
    let (mut search, _) = progressive_search(&ninjas, &e, &a, q.clone(), 11);
    let mut actual = vec![];
    for ninja in &ninjas {
        let builds = enumerate(&mut search, ninja);
        assert_eq!(builds, oracle(ninja, &e, &a, &q));
        actual.push(builds.len());
    }
    assert!(actual[0] > actual[1]);
    assert_eq!(actual[1], actual[2]);
}

#[test]
fn terminal_precision_error_preserves_previously_certified_family_deltas() {
    let (mut valid, e, a) = fixtures();
    valid.id = "ninja:a-valid".into();
    let mut unsupported = valid.clone();
    unsupported.id = "ninja:z-unsupported".into();
    unsupported.talent.effects = serde_json::from_value(json!([eq::own(
        "effect:fraction",
        &[("stat:damage_rate", eq::PCT, 0.1)]
    )]))
    .unwrap();
    let mut q = query(
        &valid,
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Gte,
            100.0,
        )],
    );
    q.ninjas.ninja_ids = vec![valid.id.clone(), unsupported.id.clone()];
    let expected = run(
        std::slice::from_ref(&valid),
        &e,
        &a,
        query(&valid, &e, &a, q.criteria.clone()),
    );
    assert!(!expected.ninjas[0].found_families.is_zero());
    let mut partial = NinjaSearch::pending(q.clone(), &[]);
    let mut task = SearchTask::spawn(move |execution| {
        NinjaSearch::build_progressive(
            &SearchCatalogue {
                ninjas: &[&valid, &unsupported],
                equipment: &eq::refs_of(&e),
                accessories: &acc::refs_of(&a),
                stats: &eq::stats(),
            },
            q,
            &[],
            SortLimits::default(),
            execution,
        )
    });
    let mut event = task.receive().unwrap();
    loop {
        match event {
            BatchEvent::Progress {
                update,
                work,
                peak_live_units,
                ..
            } => {
                if let Some(update) = update {
                    partial.apply_update(update, work, peak_live_units);
                }
            }
            BatchEvent::Finished(result) => {
                let error = result
                    .err()
                    .expect("unsupported baseline must remain uncertified");
                assert_eq!(error.code, "UNSUPPORTED_PRECISION");
                partial.fail_remaining(&error.message);
                break;
            }
        }
        event = task.advance(100_000).unwrap();
    }
    assert_eq!(
        serde_json::to_value(&partial.ninjas[0]).unwrap(),
        serde_json::to_value(&expected.ninjas[0]).unwrap()
    );
    assert_eq!(partial.ninjas[1].families.status, CountStatus::NotCertified);
    assert!(partial.ninjas[1].families.value.is_none());
    assert_eq!(
        partial
            .families(&partial.ninjas[0].ninja_id, 0, 25)
            .unwrap()
            .len(),
        expected
            .families(&expected.ninjas[0].ninja_id, 0, 25)
            .unwrap()
            .len()
    );
}

#[test]
fn changing_actual_identity_traversal_preserves_complete_membership_and_family_partitions() {
    let (n, e, a) = fixtures();
    let mut sibling = n.clone();
    sibling.id = "ninja:z".into();
    let ninjas = vec![n, sibling];
    let mut q = query(
        &ninjas[0],
        &e,
        &a,
        vec![criterion(
            "stat:damage_rate",
            eq::PERCENT,
            Comparator::Gte,
            100.0,
        )],
    );
    q.ninjas.ninja_ids = ninjas.iter().map(|n| n.id.clone()).collect();
    let (mut original, _) = progressive_search(&ninjas, &e, &a, q.clone(), 5);
    // Changing the identities changes the actual BTreeSet traversal, not just input ordering.
    let mut renamed = ninjas.clone();
    renamed[0].id = "ninja:zz".into();
    renamed[1].id = "ninja:aa".into();
    q.ninjas.ninja_ids = renamed.iter().map(|n| n.id.clone()).collect();
    let (mut reversed, _) = progressive_search(&renamed, &e, &a, q, 19);
    for (old, new) in ninjas.iter().zip(&renamed) {
        let expected = enumerate(&mut original, old);
        let remapped: BTreeSet<String> = enumerate(&mut reversed, new)
            .into_iter()
            .map(|text| {
                let mut build: ManualNinjaBuild = serde_json::from_str(&text).unwrap();
                build.profile.character_id = old.id.clone();
                key(&build)
            })
            .collect();
        assert_eq!(remapped, expected);
        let normalize = |families: Vec<BuildFamily>| {
            families
                .into_iter()
                .map(|mut f| {
                    f.id = 0;
                    f.context.character_id = old.id.clone();
                    serde_json::to_string(&f).unwrap()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            normalize(original.families(&old.id, 0, 25).unwrap()),
            normalize(reversed.families(&new.id, 0, 25).unwrap())
        );
    }
}
