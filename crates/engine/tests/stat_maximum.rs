//! Independent exhaustive canonical evaluation, plus complete Generator rankings in tiny pools.
//! Timing is reported, never asserted. Regression checks bound deterministic work instead.
#[path = "accessory_support/mod.rs"]
mod acc;
#[path = "support/mod.rs"]
mod eq;
use domain::*;
use engine::accessory_build::{BonusState, evaluate_accessory_build_for};
use engine::accessory_generator::{AccessorySolver, ContributionSource, Relevance};
use engine::accessory_maximum::*;
use engine::accessory_pool::AccessoryPool;
use engine::equipment_build::{BuildContribution, evaluate_equipment_build_for};
use engine::equipment_generator::EquipmentSolver;
use engine::equipment_maximum::*;
use engine::equipment_pool::EquipmentPool;
use engine::semantic_filter::{Comparator, MatchMode};
use engine::stat_maximum::*;

fn objective(stat: &str, kind: &str) -> SingleStatObjective {
    SingleStatObjective {
        stat_id: stat.into(),
        kind_id: kind.into(),
    }
}
fn eq_spec(id: &str, stages: &[&str]) -> eq::SetSpec {
    eq::SetSpec {
        id: id.into(),
        stages: stages.iter().map(|s| s.to_string()).collect(),
        source: 0,
        weapons: 1,
        slots: (1..6).collect(),
        piece: eq::plain_piece,
        salt: 0,
        bonuses: vec![],
    }
}
fn total() -> AccessoryMaximumScope {
    AccessoryMaximumScope {
        source: ContributionSource::TotalAccessory,
        ..Default::default()
    }
}
fn canonical_units(
    ledger: &[BuildContribution],
    obj: &SingleStatObjective,
    pieces: bool,
) -> Option<i64> {
    // Independent projection for our fixtures. Never use Stage Profile totals to choose a winner.
    let operation = if obj.kind_id == eq::FLAT {
        Operation::AddFlat
    } else {
        Operation::AddPercentPoints
    };
    let mut present = false;
    let mut units = 0;
    for c in ledger {
        let id = c.entry.stat_id.0.as_str();
        let compatible = id == obj.stat_id.0
            || (id == "stat:attack"
                && matches!(
                    obj.stat_id.0.as_str(),
                    "stat:physical_attack" | "stat:strategy_attack"
                ));
        if (pieces || c.source.piece_id.is_none())
            && compatible
            && c.entry.operation == operation
            && c.entry.stacking_rule.as_deref() == Some("ADDITIVE")
            && c.entry.cap_policy.is_none()
        {
            // All oracle fixtures are explicitly on this grid (production conversion is separately tested).
            let scaled = c.entry.value * 1_000_000.0;
            assert!((scaled - scaled.round()).abs() < 0.0001);
            units += scaled.round() as i64;
            present = true;
        }
    }
    present.then_some(units)
}
fn products<T: Clone>(
    choices: &[Vec<T>],
    depth: usize,
    path: &mut Vec<T>,
    visit: &mut impl FnMut(&[T]),
) {
    if depth == choices.len() {
        visit(path);
        return;
    }
    for item in &choices[depth] {
        path.push(item.clone());
        products(choices, depth + 1, path, visit);
        path.pop();
    }
}
fn brute_equipment(
    defs: &[EquipmentSetDefinition],
    pool: &EquipmentPool,
    scope: &EquipmentMaximumScope,
    obj: &SingleStatObjective,
) -> (bool, Option<i64>) {
    let refs = eq::refs_of(defs);
    let stats = eq::stats();
    let mut choices = vec![vec![]; 6];
    for s in &pool.candidates {
        let d = defs.iter().find(|d| d.id == s.set_id).unwrap();
        let p = d.pieces.iter().find(|p| p.id == s.piece_id).unwrap();
        let n = [
            EquipmentSlot::Weapon,
            EquipmentSlot::Armor,
            EquipmentSlot::Headband,
            EquipmentSlot::Cloak,
            EquipmentSlot::Boots,
            EquipmentSlot::Belt,
        ]
        .iter()
        .position(|v| *v == p.slot)
        .unwrap();
        choices[n].push(s.clone());
    }
    let mut best = None;
    let mut valid = false;
    products(&choices, 0, &mut vec![], &mut |path| {
        let mut counts = std::collections::BTreeMap::new();
        for s in path {
            *counts.entry(&s.set_id).or_insert(0usize) += 1
        }
        let mut signature: Vec<_> = counts.into_values().collect();
        signature.sort_unstable_by(|a, b| b.cmp(a));
        if !scope.compositions.is_empty()
            && !scope.compositions.iter().any(|c| {
                let mut c = c.clone();
                c.sort_unstable_by(|a, b| b.cmp(a));
                c == signature
            })
        {
            return;
        }
        let l = ManualEquipmentLoadout {
            weapon: Some(path[0].clone()),
            armor: Some(path[1].clone()),
            headband: Some(path[2].clone()),
            cloak: Some(path[3].clone()),
            boots: Some(path[4].clone()),
            belt: Some(path[5].clone()),
        };
        let result = evaluate_equipment_build_for(&l, &refs, &stats, None).unwrap();
        valid = true;
        if let Some(amount) = canonical_units(&result.ledger, obj, true) {
            best = Some(best.map_or(amount, |old: i64| old.max(amount)));
        }
    });
    (valid, best)
}
fn brute_accessories(
    defs: &[AccessorySetDefinition],
    pool: &AccessoryPool,
    scope: &AccessoryMaximumScope,
    obj: &SingleStatObjective,
) -> (bool, Option<i64>) {
    assert_eq!(scope.relevance, Relevance::AnyValid);
    let refs = acc::refs_of(defs);
    let stats = acc::stats();
    let slots = [
        AccessorySlot::Headband,
        AccessorySlot::Necklace,
        AccessorySlot::Pendant,
        AccessorySlot::Amulet,
        AccessorySlot::Bangle,
        AccessorySlot::Bracelet,
        AccessorySlot::Gloves,
        AccessorySlot::Ring,
    ];
    let mut candidates = vec![vec![]; 8];
    for s in &pool.candidates {
        let d = defs.iter().find(|d| d.id == s.set_id).unwrap();
        let p = d.pieces.iter().find(|p| p.id == s.piece_id).unwrap();
        candidates[slots.iter().position(|v| *v == p.slot).unwrap()].push(s.clone());
    }
    // Enumerate every concrete same-set pair, including mixed stages and piece variants.
    let pairs: Vec<Vec<[AccessorySelection; 2]>> = (0..4)
        .map(|n| {
            candidates[2 * n]
                .iter()
                .flat_map(|a| {
                    candidates[2 * n + 1]
                        .iter()
                        .filter(move |b| a.set_id == b.set_id)
                        .map(move |b| [a.clone(), b.clone()])
                })
                .collect()
        })
        .collect();
    let mut best = None;
    let mut valid = false;
    products(&pairs, 0, &mut vec![], &mut |p| {
        let l = ManualAccessoryLoadout {
            headband: Some(p[0][0].clone()),
            necklace: Some(p[0][1].clone()),
            pendant: Some(p[1][0].clone()),
            amulet: Some(p[1][1].clone()),
            bangle: Some(p[2][0].clone()),
            bracelet: Some(p[2][1].clone()),
            gloves: Some(p[3][0].clone()),
            ring: Some(p[3][1].clone()),
        };
        let result = evaluate_accessory_build_for(&l, &refs, &stats, None).unwrap();
        if !result
            .pairs
            .iter()
            .all(|p| matches!(p.state, BonusState::Active))
        {
            return;
        }
        valid = true;
        if let Some(amount) = canonical_units(
            &result.ledger,
            obj,
            scope.source == ContributionSource::TotalAccessory,
        ) {
            best = Some(best.map_or(amount, |old: i64| old.max(amount)));
        }
    });
    (valid, best)
}
fn assert_status<W>(r: &MaximumResult<W>, valid: bool, best: Option<i64>) {
    assert_eq!(
        r.status,
        if best.is_some() {
            MaximumStatus::Exact
        } else if valid {
            MaximumStatus::NoCompatibleContribution
        } else {
            MaximumStatus::NoValidLoadout
        }
    );
    assert_eq!(r.maximum.map(|v| v.units), best);
    assert_eq!(r.witness.is_some(), best.is_some());
}
fn eq_differential(
    defs: &[EquipmentSetDefinition],
    pool: &EquipmentPool,
    scope: &EquipmentMaximumScope,
    obj: &SingleStatObjective,
    ranking: bool,
) {
    let (valid, best) = brute_equipment(defs, pool, scope, obj);
    let refs = eq::refs_of(defs);
    let r = maximize_equipment(obj, pool, scope, &refs, &eq::stats()).unwrap();
    assert_status(&r, valid, best);
    if let Some(w) = &r.witness {
        assert_eq!(canonical_units(&w.result.ledger, obj, true), best);
    }
    if ranking {
        let q = eq::with_compositions(
            eq::query(
                MatchMode::All,
                vec![eq::crit(
                    &obj.stat_id.0,
                    Some(&obj.kind_id),
                    Comparator::Gte,
                    -1e9,
                )],
            ),
            &scope
                .compositions
                .iter()
                .map(Vec::as_slice)
                .collect::<Vec<_>>(),
        );
        let stats = eq::stats();
        let solver = EquipmentSolver::new(&q, &pool.candidates, &refs, &stats).unwrap();
        let ranked = solver.rank().unwrap();
        assert!(ranked.is_complete());
        let full = solver.combinations_slice(&ranked, 0, ranked.len()).unwrap();
        let found = full
            .combinations
            .iter()
            .flat_map(|c| &c.profiles)
            .filter_map(|p| canonical_units(&p.representative.result.ledger, obj, true))
            .max();
        assert_eq!(found, best);
    }
}
fn acc_differential(
    defs: &[AccessorySetDefinition],
    pool: &AccessoryPool,
    scope: &AccessoryMaximumScope,
    obj: &SingleStatObjective,
    ranking: bool,
) {
    let (valid, best) = brute_accessories(defs, pool, scope, obj);
    let refs = acc::refs_of(defs);
    let r = maximize_accessories(obj, pool, scope, &refs, &acc::stats()).unwrap();
    assert_status(&r, valid, best);
    if let Some(w) = &r.witness {
        assert_eq!(
            canonical_units(
                &w.result.ledger,
                obj,
                scope.source == ContributionSource::TotalAccessory
            ),
            best
        );
    }
    if ranking {
        let mut q = acc::query(
            MatchMode::All,
            vec![acc::crit(
                &obj.stat_id.0,
                Some(&obj.kind_id),
                Comparator::Gte,
                -1e9,
            )],
        );
        q.source = scope.source;
        let stats = acc::stats();
        let solver = AccessorySolver::new(&q, &pool.candidates, &refs, &stats).unwrap();
        let ranked = solver.rank().unwrap();
        assert!(ranked.is_complete());
        let full = solver.combinations_slice(&ranked, 0, ranked.len()).unwrap();
        let found = full
            .combinations
            .iter()
            .flat_map(|c| &c.profiles)
            .filter_map(|p| {
                canonical_units(
                    &p.representative.result.ledger,
                    obj,
                    scope.source == ContributionSource::TotalAccessory,
                )
            })
            .max();
        assert_eq!(found, best);
    }
}

#[test]
fn equipment_exhaustive_thresholds_stages_compositions_and_partial_pools() {
    let mut a = eq_spec("a", &["BASE", "R1"]);
    a.bonuses = vec![
        eq::bonus_at(2, 0, vec![eq::action("stat:damage_rate", eq::PCT, 0.1)]),
        eq::bonus_at(4, 0, vec![eq::action("stat:damage_rate", eq::PCT, 0.2)]),
        eq::bonus_at(6, 0, vec![eq::action("stat:damage_rate", eq::PCT, -7.0)]),
        eq::bonus_at(2, 1, vec![eq::action("stat:damage_rate", eq::PCT, -3.0)]),
        eq::bonus_at(
            4,
            1,
            vec![eq::action("stat:damage_rate", eq::PCT, 0.000001)],
        ),
        eq::bonus_at(6, 1, vec![eq::action("stat:damage_rate", eq::PCT, 8.0)]),
    ];
    let mut b = eq_spec("b", &["BASE"]);
    b.bonuses = vec![eq::bonus_at(
        2,
        0,
        vec![eq::action("stat:damage_rate", eq::PCT, 2.0)],
    )];
    let defs = vec![a.build(), b.build()];
    let all = EquipmentPool {
        candidates: eq::pool_of(&defs),
    };
    for compositions in [
        vec![],
        vec![vec![6]],
        vec![vec![4, 2]],
        vec![vec![3, 3]],
        vec![vec![5, 1]],
        vec![vec![6], vec![4, 2], vec![2, 2, 2]],
    ] {
        let scope = EquipmentMaximumScope { compositions };
        eq_differential(
            &defs,
            &all,
            &scope,
            &objective("stat:damage_rate", eq::PERCENT),
            true,
        );
        eq_differential(
            &defs,
            &all,
            &scope,
            &objective("stat:speed", eq::FLAT),
            true,
        );
        let partial = EquipmentPool {
            candidates: all
                .candidates
                .iter()
                .enumerate()
                .filter(|(n, _)| n % 3 != 0)
                .map(|(_, s)| s.clone())
                .collect(),
        };
        eq_differential(
            &defs,
            &partial,
            &scope,
            &objective("stat:damage_rate", eq::PERCENT),
            false,
        );
    }
}
#[test]
fn accessories_exhaustive_pair_full_stages_sources_and_partial_pools() {
    let mut a = acc::set("a", &["BASE", "R1"], 0);
    a.second_pieces = vec![4];
    for n in 0..4 {
        a.pairs.push(acc::pair_at(
            n,
            0,
            vec![acc::action("stat:damage_rate", acc::PCT, 4.0 + n as f64)],
        ));
        a.pairs.push(acc::pair_at(
            n,
            1,
            vec![acc::action("stat:damage_rate", acc::PCT, -2.0)],
        ));
    }
    a.fulls = vec![
        acc::full_at(0, vec![acc::action("stat:damage_rate", acc::PCT, -20.0)]),
        acc::full_at(1, vec![acc::action("stat:damage_rate", acc::PCT, 24.0)]),
    ];
    let mut b = acc::set("b", &["BASE"], 3);
    for n in 0..4 {
        b.pairs.push(acc::pair_at(
            n,
            0,
            vec![acc::action("stat:damage_rate", acc::PCT, 2.0)],
        ));
    }
    let defs = vec![a.build(), b.build()];
    let all = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    for scope in [total(), AccessoryMaximumScope::default()] {
        acc_differential(
            &defs,
            &all,
            &scope,
            &objective("stat:damage_rate", acc::PERCENT),
            true,
        );
        if scope.source == ContributionSource::TotalAccessory {
            acc_differential(
                &defs,
                &all,
                &scope,
                &objective("stat:agility", acc::FLAT),
                true,
            );
        }
        let partial = AccessoryPool {
            candidates: all
                .candidates
                .iter()
                .enumerate()
                .filter(|(n, _)| n % 5 != 0)
                .map(|(_, s)| s.clone())
                .collect(),
        };
        acc_differential(
            &defs,
            &partial,
            &scope,
            &objective("stat:damage_rate", acc::PERCENT),
            false,
        );
    }
}
#[test]
fn generic_attack_is_one_way_and_kind_specific_without_ledger_mutation() {
    let mut s = eq_spec("attack", &["BASE"]);
    s.bonuses = vec![eq::bonus_at(
        2,
        0,
        vec![
            eq::action("stat:attack", eq::PCT, 8.0),
            eq::action("stat:physical_attack", eq::PCT, 3.0),
            eq::action("stat:strategy_attack", eq::PCT, 5.0),
            eq::action("stat:attack", eq::ADD, 7.0),
        ],
    )];
    let defs = vec![s.build()];
    let pool = EquipmentPool {
        candidates: eq::pool_of(&defs),
    };
    let refs = eq::refs_of(&defs);
    for (stat, kind, amount) in [
        ("stat:attack", eq::PERCENT, 8.0),
        ("stat:physical_attack", eq::PERCENT, 11.0),
        ("stat:strategy_attack", eq::PERCENT, 13.0),
        ("stat:attack", eq::FLAT, 7.0),
        ("stat:physical_attack", eq::FLAT, 107.0),
    ] {
        let obj = objective(stat, kind);
        let r = maximize_equipment(&obj, &pool, &Default::default(), &refs, &eq::stats()).unwrap();
        assert_eq!(r.maximum.unwrap().units, (amount * 1e6) as i64);
        assert_eq!(r.resolved_kind.unwrap().id(), kind);
        let w = r.witness.unwrap();
        assert_eq!(
            serde_json::to_value(&w.result).unwrap(),
            serde_json::to_value(
                evaluate_equipment_build_for(&w.loadout, &refs, &eq::stats(), None).unwrap()
            )
            .unwrap()
        );
    }
    let mut a = acc::set("attack", &["BASE"], 0);
    for n in 0..4 {
        a.pairs.push(acc::pair_at(
            n,
            0,
            vec![
                acc::action("stat:attack", acc::PCT, 2.0),
                acc::action("stat:physical_attack", acc::PCT, 1.0),
            ],
        ));
    }
    let defs = vec![a.build()];
    let pool = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    for (stat, expected) in [
        ("stat:attack", 8),
        ("stat:physical_attack", 12),
        ("stat:strategy_attack", 8),
    ] {
        let r = maximize_accessories(
            &objective(stat, acc::PERCENT),
            &pool,
            &Default::default(),
            &acc::refs_of(&defs),
            &acc::stats(),
        )
        .unwrap();
        assert_eq!(r.maximum.unwrap().units, expected * 1_000_000);
    }
}
#[test]
fn absence_zero_and_negative_are_distinct() {
    let mut s = eq_spec("a", &["BASE"]);
    s.bonuses = vec![eq::bonus_at(
        2,
        0,
        vec![eq::action("stat:damage_rate", eq::PCT, 0.0)],
    )];
    let defs = vec![s.build()];
    let pool = EquipmentPool {
        candidates: eq::pool_of(&defs),
    };
    let r = maximize_equipment(
        &objective("stat:damage_rate", eq::PERCENT),
        &pool,
        &Default::default(),
        &eq::refs_of(&defs),
        &eq::stats(),
    )
    .unwrap();
    assert_status(&r, true, Some(0));
    let r = maximize_equipment(
        &objective("stat:cc_resistance", eq::PERCENT),
        &pool,
        &Default::default(),
        &eq::refs_of(&defs),
        &eq::stats(),
    )
    .unwrap();
    assert_status(&r, true, None);
    s.bonuses[0].actions[0].2 = -5.0;
    let defs = vec![s.build()];
    let pool = EquipmentPool {
        candidates: eq::pool_of(&defs),
    };
    eq_differential(
        &defs,
        &pool,
        &Default::default(),
        &objective("stat:damage_rate", eq::PERCENT),
        true,
    );
    let mut a = acc::set("negative", &["BASE"], 0);
    for n in 0..4 {
        a.pairs.push(acc::pair_at(
            n,
            0,
            vec![acc::action("stat:damage_rate", acc::PCT, -1.0)],
        ));
    }
    a.fulls.push(acc::full_at(
        0,
        vec![acc::action("stat:damage_rate", acc::PCT, -2.0)],
    ));
    let defs = vec![a.build()];
    let pool = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    let r = maximize_accessories(
        &objective("stat:damage_rate", acc::PERCENT),
        &pool,
        &Default::default(),
        &acc::refs_of(&defs),
        &acc::stats(),
    )
    .unwrap();
    assert_status(&r, true, Some(-6_000_000));
    acc_differential(
        &defs,
        &pool,
        &Default::default(),
        &objective("stat:cc_resistance", acc::PERCENT),
        true,
    );
}
#[test]
fn empty_slots_inactive_pairs_errors_and_limits_never_certify() {
    let defs = vec![eq_spec("a", &["BASE"]).build()];
    let mut pool = EquipmentPool {
        candidates: eq::pool_of(&defs),
    };
    let refs = eq::refs_of(&defs);
    let obj = objective("stat:speed", eq::FLAT);
    for limits in [
        MaximumLimits {
            preparation_steps: 0,
            ..Default::default()
        },
        MaximumLimits {
            local_states: 0,
            ..Default::default()
        },
        MaximumLimits {
            cover_transitions: 0,
            ..Default::default()
        },
    ] {
        let r = maximize_equipment_with_limits(
            &obj,
            &pool,
            &Default::default(),
            &refs,
            &eq::stats(),
            limits,
        )
        .unwrap();
        assert_eq!(r.status, MaximumStatus::WorkLimitExceeded);
        assert!(r.maximum.is_none() && r.witness.is_none());
    }
    for o in [
        objective("stat:unknown", eq::FLAT),
        objective("stat:speed", "MULTIPLY_CURRENT|ADDITIVE"),
    ] {
        let r = maximize_equipment(&o, &pool, &Default::default(), &refs, &eq::stats()).unwrap();
        assert_eq!(r.status, MaximumStatus::UnsupportedObjective);
        assert!(r.maximum.is_none());
    }
    assert!(matches!(
        maximize_equipment(
            &obj,
            &pool,
            &EquipmentMaximumScope {
                compositions: vec![vec![usize::MAX, 7]]
            },
            &refs,
            &eq::stats()
        ),
        Err(MaximumError::InvalidScope(_))
    ));
    pool.candidates[0].stage = Stage("UNSPECIFIED".into());
    assert!(matches!(
        maximize_equipment(&obj, &pool, &Default::default(), &refs, &eq::stats()),
        Err(MaximumError::InvalidPool(_))
    ));
    pool.candidates.remove(0);
    let r = maximize_equipment(&obj, &pool, &Default::default(), &refs, &eq::stats()).unwrap();
    assert_status(&r, false, None);
    let defs = vec![acc::set("inactive", &["BASE"], 0).build()];
    let pool = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    let r = maximize_accessories(
        &objective("stat:agility", acc::FLAT),
        &pool,
        &total(),
        &acc::refs_of(&defs),
        &acc::stats(),
    )
    .unwrap();
    assert_status(&r, false, None);
    let relevance = AccessoryMaximumScope {
        relevance: Relevance::EverySetContributes,
        ..total()
    };
    assert!(matches!(
        maximize_accessories(
            &objective("stat:agility", acc::FLAT),
            &pool,
            &relevance,
            &acc::refs_of(&defs),
            &acc::stats()
        ),
        Err(MaximumError::InvalidScope(_))
    ));
}
#[test]
fn canonical_ties_survive_pool_order_duplicates_and_definition_order() {
    let defs = vec![
        eq_spec("a", &["BASE", "R1"]).build(),
        eq_spec("b", &["BASE"]).build(),
    ];
    let mut pool = EquipmentPool {
        candidates: eq::pool_of(&defs),
    };
    let obj = objective("stat:speed", eq::FLAT);
    let a = maximize_equipment(
        &obj,
        &pool,
        &Default::default(),
        &eq::refs_of(&defs),
        &eq::stats(),
    )
    .unwrap();
    pool.candidates.reverse();
    pool.candidates.extend(pool.candidates.clone());
    let mut reversed = defs.clone();
    reversed.reverse();
    let b = maximize_equipment(
        &obj,
        &pool,
        &Default::default(),
        &eq::refs_of(&reversed),
        &eq::stats(),
    )
    .unwrap();
    assert_eq!(a.pool.identity, b.pool.identity);
    assert_eq!(
        serde_json::to_value(a.witness.unwrap().loadout).unwrap(),
        serde_json::to_value(b.witness.unwrap().loadout).unwrap()
    );
    let defs = acc::real_definitions();
    let mut pool = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    let obj = objective("stat:cc_resistance", acc::PERCENT);
    let a =
        maximize_accessories(&obj, &pool, &total(), &acc::refs_of(&defs), &acc::stats()).unwrap();
    pool.candidates.reverse();
    pool.candidates.extend(pool.candidates.clone());
    let b =
        maximize_accessories(&obj, &pool, &total(), &acc::refs_of(&defs), &acc::stats()).unwrap();
    assert_eq!(a.pool.identity, b.pool.identity);
    assert_eq!(
        serde_json::to_value(a.witness.unwrap().loadout).unwrap(),
        serde_json::to_value(b.witness.unwrap().loadout).unwrap()
    );
}
#[test]
fn relevance_uses_current_direction_source_and_elements_without_thresholds() {
    let mut a = acc::set("a", &["BASE", "R1"], 0);
    let mut b = acc::set("b", &["BASE"], 0);
    for n in 0..4 {
        a.pairs.push(acc::pair_at(
            n,
            0,
            vec![
                acc::action("stat:damage_rate", acc::PCT, 8.0),
                acc::action("stat:cc_resistance", acc::PCT, -1.0),
            ],
        ));
        a.pairs.push(acc::pair_at(
            n,
            1,
            vec![
                acc::action("stat:damage_rate", acc::PCT, 3.0),
                acc::action("stat:cc_resistance", acc::PCT, 1.0),
            ],
        ));
        b.pairs.push(acc::pair_at(
            n,
            0,
            vec![
                acc::action("stat:damage_rate", acc::PCT, 2.0),
                acc::action("stat:cc_resistance", acc::PCT, 1.0),
            ],
        ));
    }
    let defs = vec![a.build(), b.build()];
    let pool = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    let refs = acc::refs_of(&defs);
    let obj = objective("stat:damage_rate", acc::PERCENT);
    for (comparator, expected) in [
        (Comparator::Gte, 27),
        (Comparator::Lte, 32),
        (Comparator::Eq, 32),
    ] {
        // One positive R1 pair can make the whole used set relevant. Net over all pairs is NOT the predicate.
        let scope = AccessoryMaximumScope {
            relevance: Relevance::EverySetContributes,
            relevance_criteria: vec![RelevanceCriterion {
                stat_id: "stat:cc_resistance".into(),
                kind: Some(acc::PERCENT.into()),
                comparator,
            }],
            ..Default::default()
        };
        let r = maximize_accessories(&obj, &pool, &scope, &refs, &acc::stats()).unwrap();
        assert_eq!(r.maximum.unwrap().units, expected * 1_000_000);
        let mut q = acc::every_set(acc::query(
            MatchMode::All,
            vec![
                acc::crit(
                    "stat:damage_rate",
                    Some(acc::PERCENT),
                    Comparator::Gte,
                    -1e9,
                ),
                acc::crit(
                    "stat:cc_resistance",
                    Some(acc::PERCENT),
                    comparator,
                    if comparator == Comparator::Lte {
                        1e9
                    } else if comparator == Comparator::Eq {
                        -2.0
                    } else {
                        -1e9
                    },
                ),
            ],
        ));
        q.source = scope.source;
        // Do not compare this q's relevance: it includes objective criterion as well. Instead
        // confirm the witness can satisfy the relevance-only Generator query with permissive thresholds.
        q.criteria.remove(0);
        if comparator != Comparator::Eq {
            let stats = acc::stats();
            let solver = AccessorySolver::new(&q, &pool.candidates, &refs, &stats).unwrap();
            assert!(!solver.rank().unwrap().is_empty());
        }
    }
    let scope = AccessoryMaximumScope {
        relevance: Relevance::EverySetContributes,
        relevance_criteria: vec![RelevanceCriterion {
            stat_id: "stat:agility".into(),
            kind: Some(acc::FLAT.into()),
            comparator: Comparator::Gte,
        }],
        ..total()
    };
    let r = maximize_accessories(&obj, &pool, &scope, &refs, &acc::stats()).unwrap();
    assert_eq!(r.maximum.unwrap().units, 32_000_000);
    let scope = AccessoryMaximumScope {
        source: ContributionSource::SetBonuses,
        ..scope
    };
    let r = maximize_accessories(&obj, &pool, &scope, &refs, &acc::stats()).unwrap();
    assert_status(&r, false, None);
}

#[test]
fn off_grid_and_overflow_are_unsupported_not_rounded_maxima() {
    for value in [0.0000001, 1e20, 2_000_000_000_000.0] {
        let mut s = eq_spec("numeric", &["BASE"]);
        s.bonuses = vec![eq::bonus_at(
            2,
            0,
            vec![eq::action("stat:damage_rate", eq::PCT, value); 6],
        )];
        let defs = vec![s.build()];
        let pool = EquipmentPool {
            candidates: eq::pool_of(&defs),
        };
        let r = maximize_equipment(
            &objective("stat:damage_rate", eq::PERCENT),
            &pool,
            &Default::default(),
            &eq::refs_of(&defs),
            &eq::stats(),
        )
        .unwrap();
        assert_eq!(r.status, MaximumStatus::UnsupportedObjective);
        assert!(r.maximum.is_none() && r.witness.is_none());
        let mut a = acc::set("numeric", &["BASE"], 0);
        for n in 0..4 {
            a.pairs.push(acc::pair_at(
                n,
                0,
                vec![acc::action("stat:damage_rate", acc::PCT, value); 6],
            ));
        }
        let defs = vec![a.build()];
        let pool = AccessoryPool {
            candidates: acc::pool_of(&defs),
        };
        let r = maximize_accessories(
            &objective("stat:damage_rate", acc::PERCENT),
            &pool,
            &Default::default(),
            &acc::refs_of(&defs),
            &acc::stats(),
        )
        .unwrap();
        assert_eq!(r.status, MaximumStatus::UnsupportedObjective);
        assert!(r.maximum.is_none() && r.witness.is_none());
    }
}
#[test]
fn full_bonus_can_supply_relevance_and_missing_pairs_never_do() {
    let mut a = acc::set("full", &["BASE"], 0);
    for n in 0..4 {
        a.pairs.push(acc::pair_at(
            n,
            0,
            vec![acc::action("stat:damage_rate", acc::PCT, 2.0)],
        ));
    }
    a.fulls.push(acc::full_at(
        0,
        vec![acc::action("stat:cc_resistance", acc::PCT, 1.0)],
    ));
    let defs = vec![a.build()];
    let pool = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    let scope = AccessoryMaximumScope {
        relevance: Relevance::EverySetContributes,
        relevance_criteria: vec![RelevanceCriterion {
            stat_id: "stat:cc_resistance".into(),
            kind: Some(acc::PERCENT.into()),
            comparator: Comparator::Gte,
        }],
        ..Default::default()
    };
    let obj = objective("stat:damage_rate", acc::PERCENT);
    let r = maximize_accessories(&obj, &pool, &scope, &acc::refs_of(&defs), &acc::stats()).unwrap();
    assert_status(&r, true, Some(8_000_000));
    for limits in [
        MaximumLimits {
            preparation_steps: 0,
            ..Default::default()
        },
        MaximumLimits {
            local_states: 0,
            ..Default::default()
        },
        MaximumLimits {
            cover_transitions: 0,
            ..Default::default()
        },
    ] {
        let r = maximize_accessories_with_limits(
            &obj,
            &pool,
            &scope,
            &acc::refs_of(&defs),
            &acc::stats(),
            limits,
        )
        .unwrap();
        assert_eq!(r.status, MaximumStatus::WorkLimitExceeded);
        assert!(r.maximum.is_none() && r.witness.is_none());
    }
    let mut pool = pool;
    pool.candidates.pop();
    let r = maximize_accessories(&obj, &pool, &scope, &acc::refs_of(&defs), &acc::stats()).unwrap();
    assert_status(&r, false, None);
}

#[test]
fn accessory_zero_unspecified_and_builder_only_loadouts_are_not_confused() {
    let mut s = acc::set("zero", &["UNSPECIFIED"], 0);
    for n in 0..4 {
        s.pairs.push(acc::pair_at(
            n,
            0,
            vec![acc::action("stat:damage_rate", acc::PCT, 0.0)],
        ));
    }
    let defs = vec![s.build()];
    let pool = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    let r = maximize_accessories(
        &objective("stat:damage_rate", acc::PERCENT),
        &pool,
        &Default::default(),
        &acc::refs_of(&defs),
        &acc::stats(),
    )
    .unwrap();
    assert_status(&r, true, Some(0));
    assert!(
        r.witness
            .unwrap()
            .result
            .pairs
            .iter()
            .flat_map(|pair| &pair.pieces)
            .all(|piece| piece.stage.0 == "UNSPECIFIED")
    );
    s.pairs.clear();
    s.fulls.push(acc::full_at(
        0,
        vec![acc::action("stat:damage_rate", acc::PCT, 100.0)],
    ));
    let defs = vec![s.build()];
    let pool = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    let r = maximize_accessories(
        &objective("stat:damage_rate", acc::PERCENT),
        &pool,
        &Default::default(),
        &acc::refs_of(&defs),
        &acc::stats(),
    )
    .unwrap();
    assert_status(&r, false, None);
    // A complete Builder loadout can still have the full bonus; it is outside ActivePairs.
    let p = &pool.candidates;
    let loadout = ManualAccessoryLoadout {
        headband: Some(
            p.iter()
                .find(|s| s.piece_id.0.ends_with("headband"))
                .unwrap()
                .clone(),
        ),
        necklace: Some(
            p.iter()
                .find(|s| s.piece_id.0.ends_with("necklace"))
                .unwrap()
                .clone(),
        ),
        pendant: Some(
            p.iter()
                .find(|s| s.piece_id.0.ends_with("pendant"))
                .unwrap()
                .clone(),
        ),
        amulet: Some(
            p.iter()
                .find(|s| s.piece_id.0.ends_with("amulet"))
                .unwrap()
                .clone(),
        ),
        bangle: Some(
            p.iter()
                .find(|s| s.piece_id.0.ends_with("bangle"))
                .unwrap()
                .clone(),
        ),
        bracelet: Some(
            p.iter()
                .find(|s| s.piece_id.0.ends_with("bracelet"))
                .unwrap()
                .clone(),
        ),
        gloves: Some(
            p.iter()
                .find(|s| s.piece_id.0.ends_with("gloves"))
                .unwrap()
                .clone(),
        ),
        ring: Some(
            p.iter()
                .find(|s| s.piece_id.0.ends_with("ring"))
                .unwrap()
                .clone(),
        ),
    };
    let result =
        evaluate_accessory_build_for(&loadout, &acc::refs_of(&defs), &acc::stats(), None).unwrap();
    assert_eq!(
        canonical_units(
            &result.ledger,
            &objective("stat:damage_rate", acc::PERCENT),
            false
        ),
        Some(100_000_000)
    );
}
#[test]
fn seeded_small_pools_match_independent_enumeration() {
    let mut rng = eq::Rng(0x5e771e);
    for case in 0..16 {
        let mut specs = vec![];
        for id in ["a", "b"] {
            let mut s = eq_spec(id, &["BASE", "R1"]);
            s.salt = rng.below(8) as u64;
            s.weapons = 2;
            for stage in 0..2 {
                for threshold in [2, 4, 6] {
                    s.bonuses.push(eq::bonus_at(
                        threshold,
                        stage,
                        vec![eq::action(
                            "stat:attack",
                            eq::PCT,
                            rng.below(17) as f64 - 8.0,
                        )],
                    ));
                }
            }
            specs.push(s.build());
        }
        let pool = EquipmentPool {
            candidates: eq::pool_of(&specs)
                .into_iter()
                .filter(|_| rng.below(4) != 0)
                .collect(),
        };
        let scope = EquipmentMaximumScope {
            compositions: if case % 2 == 0 {
                vec![vec![4, 2]]
            } else {
                vec![]
            },
        };
        eq_differential(
            &specs,
            &pool,
            &scope,
            &objective("stat:physical_attack", eq::PERCENT),
            false,
        );
        let mut specs = vec![];
        for id in ["a", "b"] {
            let mut s = acc::set(id, &["BASE", "R1"], rng.below(8) as u64);
            for stage in 0..2 {
                for family in 0..4 {
                    s.pairs.push(acc::pair_at(
                        family,
                        stage,
                        vec![acc::action(
                            "stat:attack",
                            acc::PCT,
                            rng.below(17) as f64 - 8.0,
                        )],
                    ));
                }
                s.fulls.push(acc::full_at(
                    stage,
                    vec![acc::action(
                        "stat:attack",
                        acc::PCT,
                        rng.below(25) as f64 - 12.0,
                    )],
                ));
            }
            specs.push(s.build());
        }
        let pool = AccessoryPool {
            candidates: acc::pool_of(&specs)
                .into_iter()
                .filter(|_| rng.below(4) != 0)
                .collect(),
        };
        acc_differential(
            &specs,
            &pool,
            &Default::default(),
            &objective("stat:strategy_attack", acc::PERCENT),
            false,
        );
    }
}

#[test]
fn one_decimal_tick_beats_canonical_ties_and_cap_kinds_do_not_mix() {
    fn tick(slot: usize, weapon: usize, _stage: usize, _salt: u64) -> Option<(&'static str, f64)> {
        Some((
            "stat:speed",
            if slot == 0 {
                10_000.0 + weapon as f64 * 0.000001
            } else {
                0.0
            },
        ))
    }
    let mut s = eq_spec("tick", &["BASE"]);
    s.piece = tick;
    s.weapons = 2;
    s.bonuses = vec![eq::bonus_at(
        2,
        0,
        vec![
            eq::action("stat:damage_rate", eq::PCT, 100.0),
            eq::action("stat:damage_rate", eq::PCT, 25.0),
        ],
    )];
    let mut json = serde_json::to_value(s.build()).unwrap();
    json["set_bonuses"][0]["effects"][0]["actions"][0]["cap_policy"] =
        serde_json::json!("NORMAL_CAP");
    let defs = vec![serde_json::from_value::<EquipmentSetDefinition>(json).unwrap()];
    let pool = EquipmentPool {
        candidates: eq::pool_of(&defs),
    };
    let refs = eq::refs_of(&defs);
    let r = maximize_equipment(
        &objective("stat:speed", eq::FLAT),
        &pool,
        &Default::default(),
        &refs,
        &eq::stats(),
    )
    .unwrap();
    assert_eq!(r.maximum.unwrap().units, 10_000_000_001);
    assert!(
        r.witness
            .unwrap()
            .loadout
            .weapon
            .unwrap()
            .piece_id
            .0
            .ends_with("weapon1")
    );
    for (kind, expected) in [
        (eq::PERCENT, 25),
        ("ADD_PERCENT_POINTS|ADDITIVE|NORMAL_CAP", 100),
    ] {
        let r = maximize_equipment(
            &objective("stat:damage_rate", kind),
            &pool,
            &Default::default(),
            &refs,
            &eq::stats(),
        )
        .unwrap();
        assert_eq!(r.maximum.unwrap().units, expected * 1_000_000);
        assert!(r.contribution_parts.iter().all(|p| p.kind.id() == kind));
    }
}

#[test]
fn absent_zero_loadouts_cannot_dominate_a_negative_compatible_maximum() {
    let mut a = eq_spec("a", &["BASE"]);
    a.bonuses = vec![eq::bonus_at(
        2,
        0,
        vec![eq::action("stat:damage_rate", eq::PCT, -5.0)],
    )];
    let defs = vec![a.build(), eq_spec("b", &["BASE"]).build()];
    let pool = EquipmentPool {
        candidates: eq::pool_of(&defs),
    };
    let objective = objective("stat:damage_rate", eq::PERCENT);
    eq_differential(&defs, &pool, &Default::default(), &objective, true);
    let result = maximize_equipment(
        &objective,
        &pool,
        &Default::default(),
        &eq::refs_of(&defs),
        &eq::stats(),
    )
    .unwrap();
    assert_eq!(result.maximum.unwrap().units, -5_000_000);
    let mut a = acc::set("a", &["BASE"], 0);
    let mut b = acc::set("b", &["BASE"], 0);
    for n in 0..4 {
        a.pairs.push(acc::pair_at(
            n,
            0,
            vec![acc::action("stat:damage_rate", acc::PCT, -5.0)],
        ));
        b.pairs.push(acc::pair_at(
            n,
            0,
            vec![acc::action("stat:cc_resistance", acc::PCT, 1.0)],
        ));
    }
    let defs = vec![a.build(), b.build()];
    let pool = AccessoryPool {
        candidates: acc::pool_of(&defs),
    };
    acc_differential(&defs, &pool, &Default::default(), &objective, true);
    let result = maximize_accessories(
        &objective,
        &pool,
        &Default::default(),
        &acc::refs_of(&defs),
        &acc::stats(),
    )
    .unwrap();
    assert_eq!(result.maximum.unwrap().units, -5_000_000);
}
