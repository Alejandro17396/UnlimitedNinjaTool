//! Ninja Maximum. The oracle enumerates every complete build of a small universe through the
//! canonical evaluators, sums what Ninja, Equipment and Accessories contribute to the objective and
//! takes the largest total among the builds that have a compatible contribution: nothing of the
//! Generator's solver, distributions or index takes part in it.
#[path = "accessory_support/mod.rs"]
mod acc;
#[path = "support/mod.rs"]
mod eq;
use domain::*;
use engine::{
    accessory_generator::{ContributionSource, Relevance},
    accessory_maximum::RelevanceCriterion,
    accessory_pool::AccessoryPool,
    equipment_pool::EquipmentPool,
    ninja_build::*,
    ninja_generator::*,
    semantic_filter::{Comparator, Criterion, MatchMode},
    stat_maximum::{MaximumStatus, SingleStatObjective},
};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

fn ninja(id: &str) -> NinjaDefinition {
    serde_json::from_value(json!({"schema_version":"0.4","id":id,"name":id,"role":"ASSAULTER","combat_type":"TAIJUTSU","base_attributes":null,"talent":{"name":"Static","effects":[eq::own("effect:n",&[("stat:damage_rate",eq::PCT,85.0),("stat:attack",eq::PCT,7.0)])]},"talent_awakenings":[{"stage":"AW1","operations":[{"type":"ADD_EFFECT_GROUP","group_id":"aw","effects":[eq::own("effect:aw",&[("stat:damage_rate",eq::PCT,5.0)])]}]}],"skills":[]})).unwrap()
}
fn fixtures() -> (
    Vec<NinjaDefinition>,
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
    (vec![ninja("ninja:test")], e, a)
}
fn objective(stat: &str, kind: &str) -> SingleStatObjective {
    SingleStatObjective {
        stat_id: stat.into(),
        kind_id: kind.into(),
    }
}
fn scope(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
) -> NinjaMaximumScope {
    NinjaMaximumScope {
        ninjas: NinjaPool {
            ninja_ids: n.iter().map(|n| n.id.clone()).collect(),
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
        relevance_criteria: vec![],
        opponent: None,
    }
}
fn maximize_with(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    stats: &StatCatalogue,
    o: &SingleStatObjective,
    s: &NinjaMaximumScope,
    limits: SearchLimits,
) -> NinjaMaximumResult {
    let nr: Vec<_> = n.iter().collect();
    let er = eq::refs_of(e);
    let ar = acc::refs_of(a);
    maximize_ninja(
        o,
        s,
        &SearchCatalogue {
            ninjas: &nr,
            equipment: &er,
            accessories: &ar,
            stats,
        },
        limits,
    )
    .unwrap()
}
fn maximize(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    o: &SingleStatObjective,
    s: &NinjaMaximumScope,
) -> NinjaMaximumResult {
    maximize_with(n, e, a, &eq::stats(), o, s, SearchLimits::default())
}

// -- The oracle ---------------------------------------------------------------------------------

fn counts(entry: &engine::LedgerEntry, stat: &str, kind: &str) -> bool {
    engine::semantic_filter::ContributionKind {
        operation: entry.operation,
        stacking_rule: entry.stacking_rule.clone(),
        cap_policy: entry.cap_policy,
    }
    .id()
        == kind
        && domain::contribution_applies_to_requirement(&entry.stat_id.0, stat)
}
fn projected<'a>(
    entries: impl Iterator<Item = &'a engine::LedgerEntry>,
    stat: &str,
    kind: &str,
) -> Option<f64> {
    let values: Vec<_> = entries
        .filter(|e| counts(e, stat, kind))
        .map(|e| e.value)
        .collect();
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
/// The largest total of the objective among the complete builds of the scope that have a compatible
/// contribution (`None`: no complete build, or none with a contribution), plus the number of
/// complete builds it examined.
fn oracle(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    s: &NinjaMaximumScope,
    stats: &StatCatalogue,
    o: &SingleStatObjective,
) -> (Option<f64>, usize) {
    let er = eq::refs_of(e);
    let ar = acc::refs_of(a);
    let relevance: Vec<(String, String, Comparator)> = if s.relevance_criteria.is_empty() {
        vec![(o.stat_id.0.clone(), o.kind_id.clone(), Comparator::Gte)]
    } else {
        s.relevance_criteria
            .iter()
            .map(|r| (r.stat_id.0.clone(), r.kind.clone().unwrap(), r.comparator))
            .collect()
    };
    let (mut best, mut examined): (Option<f64>, usize) = (None, 0);
    let ids: BTreeSet<_> = s.ninjas.ninja_ids.iter().collect();
    for n in n.iter().filter(|n| ids.contains(&n.id)) {
        let mut ec = vec![vec![]; 6];
        let mut ac = vec![vec![]; 8];
        for sel in &s.equipment.candidates {
            let p = e
                .iter()
                .find(|d| d.id == sel.set_id)
                .unwrap()
                .pieces
                .iter()
                .find(|p| p.id == sel.piece_id)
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
            .push(sel.clone());
        }
        for sel in &s.accessories.candidates {
            let p = a
                .iter()
                .find(|d| d.id == sel.set_id)
                .unwrap()
                .pieces
                .iter()
                .find(|p| p.id == sel.piece_id)
                .unwrap();
            ac[AccessorySlot::ALL
                .iter()
                .position(|slot| *slot == p.slot)
                .unwrap()]
            .push(sel.clone());
        }
        let mut es = vec![];
        let mut az = vec![];
        products(&ec, 0, &mut vec![], &mut es);
        products(&ac, 0, &mut vec![], &mut az);
        for stage in engine::available_awakening_stages(n)
            .unwrap()
            .into_iter()
            .filter(|st| s.ninjas.awakenings.contains(st))
        {
            for nature in &s.ninjas.natures {
                let profile = ProfileNinja {
                    opponent: s.opponent,
                    character_id: n.id.clone(),
                    awakening_stage: stage.clone(),
                    nature: *nature,
                };
                let owner = ninja_actor(n, &profile);
                let baseline = evaluate_ninja(n, &profile, stats).unwrap();
                let mut ev = vec![];
                for selections in &es {
                    let mut per_set = BTreeMap::<ContentId, usize>::new();
                    for sel in selections {
                        *per_set.entry(sel.set_id.clone()).or_default() += 1
                    }
                    let mut comp: Vec<_> = per_set.values().copied().collect();
                    comp.sort_by(|x, y| y.cmp(x));
                    if !s.compositions.contains(&comp) {
                        continue;
                    }
                    let x: ManualEquipmentLoadout =
                        serde_json::from_value(serde_json::Value::Object(
                            eq::SLOT_NAMES
                                .iter()
                                .zip(selections)
                                .map(|(slot, sel)| {
                                    (slot.to_lowercase(), serde_json::to_value(sel).unwrap())
                                })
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
                    ev.push(out);
                }
                for selections in &az {
                    let x: ManualAccessoryLoadout =
                        serde_json::from_value(serde_json::Value::Object(
                            acc::SLOT_NAMES
                                .iter()
                                .zip(selections)
                                .map(|(slot, sel)| {
                                    (slot.to_lowercase(), serde_json::to_value(sel).unwrap())
                                })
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
                    if s.accessory_scope == AccessorySearchScope::ActivePairs
                        && out.pairs.iter().any(|p| p.stage.is_none())
                    {
                        continue;
                    }
                    let counted = |b: &&engine::equipment_build::BuildContribution| {
                        s.accessory_source == ContributionSource::TotalAccessory
                            || b.source.piece_id.is_none()
                    };
                    if s.accessory_relevance == Relevance::EverySetContributes {
                        let used: BTreeSet<_> = selections.iter().map(|sel| &sel.set_id).collect();
                        let contributes = used.iter().all(|id| {
                            let mut elements = BTreeMap::<String, Vec<&engine::LedgerEntry>>::new();
                            for b in out.ledger.iter().filter(|b| &b.source.set_id == *id) {
                                if !counted(&b) {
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
                                relevance.iter().any(|(stat, kind, cmp)| {
                                    projected(entries.iter().copied(), stat, kind).is_some_and(
                                        |v| match cmp {
                                            Comparator::Gte | Comparator::Gt => v > 0.0,
                                            Comparator::Lte | Comparator::Lt => v < 0.0,
                                            Comparator::Eq => v != 0.0,
                                        },
                                    )
                                })
                            })
                        });
                        if !contributes {
                            continue;
                        }
                    }
                    for eo in &ev {
                        examined += 1;
                        let parts = [
                            projected(
                                baseline.ledger.iter().map(|b| &b.entry),
                                &o.stat_id.0,
                                &o.kind_id,
                            ),
                            projected(eo.ledger.iter().map(|b| &b.entry), &o.stat_id.0, &o.kind_id),
                            projected(
                                out.ledger.iter().filter(counted).map(|b| &b.entry),
                                &o.stat_id.0,
                                &o.kind_id,
                            ),
                        ];
                        if parts.iter().any(Option::is_some) {
                            let total: f64 = parts.into_iter().flatten().sum();
                            if best.is_none_or(|b| total > b) {
                                best = Some(total);
                            }
                        }
                    }
                }
            }
        }
    }
    (best, examined)
}
fn units(v: f64) -> i64 {
    (v * 1e6).round() as i64
}
/// Maximum against the oracle, and the witness against the canonical evaluator.
fn check(
    n: &[NinjaDefinition],
    e: &[EquipmentSetDefinition],
    a: &[AccessorySetDefinition],
    s: &NinjaMaximumScope,
    o: &SingleStatObjective,
) -> NinjaMaximumResult {
    let stats = eq::stats();
    let (expected, examined) = oracle(n, e, a, s, &stats, o);
    let found = maximize(n, e, a, o, s);
    match expected {
        Some(v) => {
            assert_eq!(
                found.status,
                MaximumStatus::Exact,
                "{o:?}: {:?}",
                found.reason
            );
            assert_eq!(found.maximum.unwrap().units, units(v), "{o:?}");
            let witness = found.witness.as_ref().unwrap();
            // The witness is a build of the universe that reproduces the maximum exactly.
            let breakdown = found.breakdown.as_ref().unwrap();
            assert_eq!(
                breakdown.ninja.units + breakdown.equipment.units + breakdown.accessories.units,
                units(v)
            );
            assert!(
                s.ninjas
                    .ninja_ids
                    .contains(&witness.build.profile.character_id)
            );
            assert!(
                s.ninjas
                    .awakenings
                    .contains(&witness.build.profile.awakening_stage)
            );
            assert!(s.ninjas.natures.contains(&witness.build.profile.nature));
            assert_eq!(witness.build.profile.opponent, s.opponent);
            for (_, sel) in witness.build.equipment.slots() {
                assert!(s.equipment.candidates.contains(sel.unwrap()));
            }
            for (_, sel) in witness.build.accessories.slots() {
                assert!(s.accessories.candidates.contains(sel.unwrap()));
            }
            assert!(witness.result.issues.is_empty());
            let sum: f64 = witness
                .result
                .ledger
                .iter()
                .filter(|l| match &l.source {
                    engine::ninja_build::ContributionSource::Accessory(b) => {
                        s.accessory_source == ContributionSource::TotalAccessory
                            || b.piece_id.is_none()
                    }
                    _ => true,
                })
                .filter(|l| counts(&l.entry, &o.stat_id.0, &o.kind_id))
                .map(|l| l.entry.value)
                .sum();
            assert_eq!(units(sum), units(v));
            assert!(!found.contribution_parts.is_empty());
            assert_eq!(
                found
                    .contribution_parts
                    .iter()
                    .map(|p| p.amount.units)
                    .sum::<i64>(),
                units(v)
            );
        }
        None => {
            assert!(found.maximum.is_none() && found.witness.is_none(), "{o:?}");
            assert_eq!(
                found.status,
                if examined == 0 {
                    MaximumStatus::NoValidLoadout
                } else {
                    MaximumStatus::NoCompatibleContribution
                },
                "{o:?}"
            );
        }
    }
    found
}

#[test]
fn the_maximum_equals_the_exhaustive_oracle_across_stats_scopes_sources_and_relevance() {
    let (n, e, a) = fixtures();
    let stats = [
        ("stat:damage_rate", eq::PERCENT),
        ("stat:attack", eq::PERCENT),
        ("stat:physical_attack", eq::PERCENT),
        ("stat:hp", eq::FLAT),
        ("stat:speed", eq::FLAT),
        ("stat:control_resistance", eq::PERCENT),
    ];
    for (stat, kind) in stats {
        for (i, source) in [
            ContributionSourceKind::Total,
            ContributionSourceKind::Bonuses,
        ]
        .into_iter()
        .enumerate()
        {
            let mut s = scope(&n, &e, &a);
            s.accessory_source = match source {
                ContributionSourceKind::Total => ContributionSource::TotalAccessory,
                ContributionSourceKind::Bonuses => ContributionSource::SetBonuses,
            };
            if i == 1 {
                s.accessory_scope = AccessorySearchScope::AllComplete;
            }
            check(&n, &e, &a, &s, &objective(stat, kind));
        }
    }
}
enum ContributionSourceKind {
    Total,
    Bonuses,
}

#[test]
fn every_set_contributes_reads_the_named_criteria_or_else_the_objective_itself() {
    let (n, e, a) = fixtures();
    let o = objective("stat:damage_rate", eq::PERCENT);
    // Without criteria: the objective, maximizing. The basis says so.
    let mut s = scope(&n, &e, &a);
    s.accessory_relevance = Relevance::EverySetContributes;
    s.accessory_source = ContributionSource::SetBonuses;
    let found = check(&n, &e, &a, &s, &o);
    assert_eq!(found.relevance_basis, RelevanceBasis::Objective);
    // With criteria: their directions (never their thresholds), whatever the objective is.
    for (stat, kind, cmp) in [
        ("stat:damage_rate", eq::PERCENT, Comparator::Lte),
        ("stat:attack", eq::PERCENT, Comparator::Gte),
        ("stat:damage_rate", eq::PERCENT, Comparator::Gte),
    ] {
        let mut s = s.clone();
        s.relevance_criteria = vec![RelevanceCriterion {
            stat_id: stat.into(),
            kind: Some(kind.into()),
            comparator: cmp,
        }];
        let found = check(&n, &e, &a, &s, &o);
        assert_eq!(found.relevance_basis, RelevanceBasis::Criteria);
    }
    // ANY_VALID has no relevance basis at all.
    let any = check(&n, &e, &a, &scope(&n, &e, &a), &o);
    assert_eq!(any.relevance_basis, RelevanceBasis::NotApplicable);
}

#[test]
fn thresholds_all_any_and_other_criteria_never_limit_it_and_it_matches_what_generate_can_find() {
    let (n, e, a) = fixtures();
    let o = objective("stat:damage_rate", eq::PERCENT);
    let s = scope(&n, &e, &a);
    let found = check(&n, &e, &a, &s, &o);
    let max = found.maximum.unwrap().units as f64 / 1e6;
    // Generate with the requirement at the maximum finds builds, one tick above finds none: the
    // maximum is the boundary of the very predicate Generate uses (a different engine path).
    let nr: Vec<_> = n.iter().collect();
    let er = eq::refs_of(&e);
    let ar = acc::refs_of(&a);
    let stats = eq::stats();
    let generate = |threshold: f64| {
        let q = NinjaGeneratorQuery {
            opponent: None,
            ninjas: s.ninjas.clone(),
            equipment: s.equipment.clone(),
            accessories: s.accessories.clone(),
            compositions: s.compositions.clone(),
            accessory_scope: s.accessory_scope,
            accessory_source: s.accessory_source,
            accessory_relevance: s.accessory_relevance,
            match_mode: MatchMode::All,
            criteria: vec![Criterion {
                stat_id: "stat:damage_rate".into(),
                kind: Some(eq::PERCENT.into()),
                comparator: Comparator::Gte,
                value: threshold,
            }],
        };
        NinjaSearch::build(
            &SearchCatalogue {
                ninjas: &nr,
                equipment: &er,
                accessories: &ar,
                stats: &stats,
            },
            q,
            SearchLimits::default(),
        )
        .unwrap()
        .ninjas[0]
            .concrete_builds
            .value
            .clone()
    };
    assert!(generate(max).is_some_and(|v| !v.is_zero()));
    assert!(generate(max + 0.015625).is_some_and(|v| v.is_zero()));
    // The scope has no place for a threshold at all, and `deny_unknown_fields` keeps it so.
    let with_threshold = serde_json::to_value(&s).unwrap();
    let mut polluted = with_threshold.clone();
    polluted["criteria"] = json!([]);
    assert!(serde_json::from_value::<NinjaMaximumScope>(polluted).is_err());
    assert!(serde_json::from_value::<NinjaMaximumScope>(with_threshold).is_ok());
}

#[test]
fn candidate_restrictions_do_limit_it_pool_composition_awakening_nature_and_ninjas() {
    let (mut n, e, a) = fixtures();
    n.push(ninja("ninja:other"));
    let o = objective("stat:damage_rate", eq::PERCENT);
    let mut s = scope(&n, &e, &a);
    s.ninjas.awakenings = vec![Stage("BASE".into()), Stage("AW1".into())];
    s.ninjas.natures = vec![Nature::None, Nature::Fire];
    let all = check(&n, &e, &a, &s, &o);
    // AW1 adds 5 to Damage Rate: the best context is an awakened one, and the first Ninja keeps a
    // tie (canonical order: identity, Awakening, Nature).
    let witness = all.witness.as_ref().unwrap();
    assert_eq!(witness.build.profile.awakening_stage.0, "AW1");
    assert_eq!(witness.build.profile.character_id.0, "ninja:other");
    assert_eq!(
        all.universe,
        NinjaUniverse {
            ninjas: 2,
            contexts: 8,
            examined: 8
        }
    );
    // Only the base awakening, one composition, a smaller pool or fewer Ninjas: each lowers or keeps
    // the maximum exactly as the oracle says.
    let mut base = s.clone();
    base.ninjas.awakenings = vec![Stage("BASE".into())];
    let lower = check(&n, &e, &a, &base, &o);
    assert!(lower.maximum.unwrap() < all.maximum.unwrap());
    let mut six = s.clone();
    six.compositions = vec![vec![6]];
    check(&n, &e, &a, &six, &o);
    let mut few = s.clone();
    few.equipment
        .candidates
        .retain(|c| c.set_id.0.ends_with(":b") || c.set_id.0.contains("b"));
    few.accessories.candidates.truncate(24);
    // A pool that cannot fill a side has no complete build.
    let found = maximize(&n, &e, &a, &o, &few);
    let (expected, _) = oracle(&n, &e, &a, &few, &eq::stats(), &o);
    assert_eq!(found.maximum.map(|m| m.units as f64 / 1e6), expected);
    let mut one = s.clone();
    one.ninjas.ninja_ids = vec![ContentId("ninja:test".into())];
    let single = check(&n, &e, &a, &one, &o);
    assert_eq!(
        single
            .witness
            .as_ref()
            .unwrap()
            .build
            .profile
            .character_id
            .0,
        "ninja:test"
    );
    assert_eq!(single.universe.ninjas, 1);
}

#[test]
fn the_witness_is_deterministic_and_does_not_depend_on_the_order_of_the_pools() {
    let (n, e, a) = fixtures();
    let o = objective("stat:attack", eq::PERCENT);
    let s = scope(&n, &e, &a);
    let first = maximize(&n, &e, &a, &o, &s);
    let again = maximize(&n, &e, &a, &o, &s);
    assert_eq!(
        serde_json::to_value(&first.witness.as_ref().unwrap().build).unwrap(),
        serde_json::to_value(&again.witness.as_ref().unwrap().build).unwrap()
    );
    let mut reversed = s.clone();
    reversed.equipment.candidates.reverse();
    reversed.accessories.candidates.reverse();
    reversed.ninjas.ninja_ids.reverse();
    let other = maximize(&n, &e, &a, &o, &reversed);
    assert_eq!(first.maximum.unwrap(), other.maximum.unwrap());
    assert_eq!(
        serde_json::to_value(&first.witness.as_ref().unwrap().build).unwrap(),
        serde_json::to_value(&other.witness.as_ref().unwrap().build).unwrap()
    );
}

#[test]
fn a_negative_maximum_stays_negative_and_an_absent_contribution_never_dominates_it() {
    // Speed only comes from set b's pieces (-1 each); loadouts without a b piece have no Speed at
    // all. With the compositions asking for two sets, the best loadout still wears two b pieces.
    let (n, e, a) = fixtures();
    let o = objective("stat:speed", eq::FLAT);
    let mut s = scope(&n, &e, &a);
    s.compositions = vec![vec![4, 2]];
    let found = check(&n, &e, &a, &s, &o);
    assert!(found.maximum.unwrap().units < 0);
    assert_eq!(found.maximum.unwrap().units, -2_000_000);
}

#[test]
fn every_domain_outcome_has_its_own_status_and_never_a_value() {
    let (n, e, a) = fixtures();
    let s = scope(&n, &e, &a);
    let stats = eq::stats();
    let run = |o: &SingleStatObjective, s: &NinjaMaximumScope| maximize(&n, &e, &a, o, s);
    // A registered stat nothing contributes to under any type (Strategy Attack would not do: a generic Attack counts toward it).
    let none = run(&objective("stat:crit_damage", eq::PERCENT), &s);
    assert_eq!(none.status, MaximumStatus::UnsupportedObjective);
    assert!(none.maximum.is_none() && none.witness.is_none());
    // A registered stat whose type has no compatible contribution in the universe.
    let o = objective("stat:control_resistance", eq::PERCENT);
    let mut s2 = s.clone();
    s2.equipment
        .candidates
        .retain(|c| c.set_id.0.ends_with(":a"));
    let nothing = run(&o, &s2);
    assert!(matches!(
        nothing.status,
        MaximumStatus::NoCompatibleContribution | MaximumStatus::NoValidLoadout
    ));
    assert!(nothing.maximum.is_none());
    // No eligible context: an Awakening the Ninja does not have.
    let mut s3 = s.clone();
    s3.ninjas.awakenings = vec![Stage("AW3".into())];
    let nobody = run(&objective("stat:damage_rate", eq::PERCENT), &s3);
    assert_eq!(nobody.status, MaximumStatus::NoValidLoadout);
    assert_eq!(nobody.universe.contexts, 0);
    // A side that cannot be filled: no Belt in the Equipment pool.
    let mut s4 = s.clone();
    s4.equipment
        .candidates
        .retain(|c| !c.piece_id.0.ends_with("_belt"));
    let belt = run(&objective("stat:damage_rate", eq::PERCENT), &s4);
    assert_eq!(belt.status, MaximumStatus::NoValidLoadout);
    // Unknown stat, unknown type, explicit compositions required.
    let bad = run(&objective("stat:nope", eq::PERCENT), &s);
    assert_eq!(bad.status, MaximumStatus::UnsupportedObjective);
    let bad = run(&objective("stat:damage_rate", "ADD_WHATEVER"), &s);
    assert_eq!(bad.status, MaximumStatus::UnsupportedObjective);
    let mut empty = s.clone();
    empty.compositions.clear();
    let nr: Vec<_> = n.iter().collect();
    let (er, ar) = (eq::refs_of(&e), acc::refs_of(&a));
    let error = maximize_ninja(
        &objective("stat:damage_rate", eq::PERCENT),
        &empty,
        &SearchCatalogue {
            ninjas: &nr,
            equipment: &er,
            accessories: &ar,
            stats: &stats,
        },
        SearchLimits::default(),
    )
    .err()
    .unwrap();
    assert_eq!(error.code, "INVALID_SCOPE");
    // Every set contributes needs something to read: an unknown relevance stat is an error.
    let mut rel = s.clone();
    rel.accessory_relevance = Relevance::EverySetContributes;
    rel.relevance_criteria = vec![RelevanceCriterion {
        stat_id: "stat:nope".into(),
        kind: None,
        comparator: Comparator::Gte,
    }];
    assert!(
        maximize_ninja(
            &objective("stat:damage_rate", eq::PERCENT),
            &rel,
            &SearchCatalogue {
                ninjas: &nr,
                equipment: &er,
                accessories: &ar,
                stats: &stats
            },
            SearchLimits::default(),
        )
        .is_err()
    );
}

#[test]
fn work_limits_never_certify_and_unknown_compatibility_is_not_guessed() {
    let (mut n, e, a) = fixtures();
    let s = scope(&n, &e, &a);
    let o = objective("stat:damage_rate", eq::PERCENT);
    for limits in [
        SearchLimits {
            preparation: 5,
            ..SearchLimits::default()
        },
        SearchLimits {
            states: 3,
            ..SearchLimits::default()
        },
        SearchLimits {
            transitions: 1,
            ..SearchLimits::default()
        },
    ] {
        let found = maximize_with(&n, &e, &a, &eq::stats(), &o, &s, limits);
        assert_eq!(found.status, MaximumStatus::WorkLimitExceeded);
        assert!(found.maximum.is_none() && found.witness.is_none() && found.breakdown.is_none());
    }
    // The default limits certify it (the control).
    assert_eq!(maximize(&n, &e, &a, &o, &s).status, MaximumStatus::Exact);
    // A Ninja without a registered combat type cannot tell which weapons it can wield.
    n[0].combat_type = None;
    let found = maximize(&n, &e, &a, &o, &s);
    assert_eq!(found.status, MaximumStatus::UnsupportedObjective);
    assert!(found.reason.unwrap().contains("combat type"));
    assert!(found.maximum.is_none());
}

#[test]
fn the_precision_is_the_ninja_engines_own_never_the_equipment_maximums() {
    let (n, mut e, a) = fixtures();
    let o = objective("stat:hp", eq::FLAT);
    let s = scope(&n, &e, &a);
    // A value on the binary grid (1/64) is exact, however many decimals it takes in decimal.
    e[0].pieces[0].stats[0].value = 0.015625;
    let found = maximize(&n, &e, &a, &o, &s);
    assert_eq!(found.status, MaximumStatus::Exact);
    check(&n, &e, &a, &s, &o);
    // 0.1 is a six-decimal value (Equipment Maximum would take it) but off the Ninja grid: it is
    // reported as an unsupported objective, never rounded into a maximum.
    e[0].pieces[0].stats[0].value = 0.1;
    let found = maximize(&n, &e, &a, &o, &s);
    assert_eq!(found.status, MaximumStatus::UnsupportedObjective);
    assert!(found.maximum.is_none() && found.witness.is_none());
    assert!(
        found
            .reason
            .unwrap()
            .contains("canonical accumulation order")
    );
    // A value whose exact units overflow the checked 64-bit range is refused too.
    e[0].pieces[0].stats[0].value = 1e13;
    let found = maximize(&n, &e, &a, &o, &s);
    assert_eq!(found.status, MaximumStatus::UnsupportedObjective);
    assert!(found.maximum.is_none() && found.reason.is_some());
}

#[test]
fn the_opponent_the_search_is_evaluated_against_limits_the_maximum_like_it_limits_generate() {
    let (mut n, e, a) = fixtures();
    n[0].talent_awakenings.clear();
    n[0].talent.effects = serde_json::from_value(json!([{
        "id":"effect:enemy-control", "trigger":"ALWAYS", "resolution_timing":"IMMEDIATE", "lifetime":{"type":"WHILE_SOURCE_ACTIVE"},
        "target":{"side":"ENEMY","selection":"ALL","roles":["SUPPORT"]}, "conditions":[], "calculation_support":"FULL",
        "actions":[{"type":"MODIFY_STAT","stat_id":"stat:control_rate","operation":"ADD_PERCENT_POINTS","value":-25,"stacking_rule":"ADDITIVE"}]
    }])).unwrap();
    let stats: StatCatalogue =
        serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap();
    let o = objective("stat:control_resistance", eq::PERCENT);
    let mut s = scope(&n, &e, &a);
    let scoped = |role: Option<NinjaRole>| OpponentScope {
        gender: None,
        role,
        nature: None,
    };
    let mut maximum = |opponent: Option<OpponentScope>| {
        s.opponent = opponent;
        maximize_with(&n, &e, &a, &stats, &o, &s, SearchLimits::default())
    };
    // Against a Support opponent the reduction applies: 25 from the Ninja itself.
    let support = maximum(Some(scoped(Some(NinjaRole::Support))));
    assert_eq!(support.status, MaximumStatus::Exact);
    assert_eq!(support.maximum.unwrap().units, 25_000_000);
    assert_eq!(support.breakdown.as_ref().unwrap().ninja.units, 25_000_000);
    assert_eq!(
        support.witness.as_ref().unwrap().build.profile.opponent,
        Some(scoped(Some(NinjaRole::Support)))
    );
    // Against another role, or none, the Ninja contributes nothing to it.
    for opponent in [None, Some(scoped(Some(NinjaRole::Assaulter)))] {
        let found = maximum(opponent);
        assert_ne!(found.maximum.map(|m| m.units), Some(25_000_000));
    }
}

#[test]
fn what_it_reports_about_its_universe_and_its_work_is_deterministic() {
    let (n, e, a) = fixtures();
    let o = objective("stat:damage_rate", eq::PERCENT);
    let s = scope(&n, &e, &a);
    let first = maximize(&n, &e, &a, &o, &s);
    let again = maximize(&n, &e, &a, &o, &s);
    assert_eq!(first.universe, again.universe);
    assert_eq!(first.work.preparation_steps, again.work.preparation_steps);
    assert_eq!(first.work.local_states, again.work.local_states);
    assert_eq!(first.work.cover_transitions, again.work.cover_transitions);
    assert!(first.work.preparation_steps > 0);
    assert_eq!(
        first.universe,
        NinjaUniverse {
            ninjas: 1,
            contexts: 1,
            examined: 1
        }
    );
    assert!(first.resolved_kind.is_some());
    // The result serializes with exact integer strings for the amounts.
    let json = serde_json::to_value(&first).unwrap();
    assert_eq!(json["status"], "EXACT");
    assert!(json["maximum"]["units"].is_string());
    let _ = MatchMode::All;
}
