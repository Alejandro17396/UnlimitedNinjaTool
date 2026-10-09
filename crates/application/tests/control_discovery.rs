//! Hito B: production catalogue capabilities and conservative context eligibility.
use application::{catalogue::*, strategic_discovery::*};
use domain::*;
use engine::strategic::*;
use serde_json::json;
use std::{
    path::Path,
    sync::{Arc, OnceLock},
};

fn snapshot() -> &'static CatalogueSnapshot {
    static S: OnceLock<CatalogueSnapshot> = OnceLock::new();
    S.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
        load_catalogue(&root, &root.join("catalogue.json"))
            .unwrap()
            .snapshot()
            .clone()
    })
}
fn ninja(name: &str) -> &'static NinjaDefinition {
    snapshot()
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.name == name => Some(n),
            _ => None,
        })
        .unwrap()
}
fn signals(n: &NinjaDefinition, stage: &str) -> EntitySignals {
    ninja_signals(n, &Stage(stage.into()), &snapshot().stats).unwrap()
}
fn report(name: &str) -> ControlReport {
    let n = ninja(name);
    control_report(&signals(n, "BASE"), Some(n), &snapshot().stats, None, None)
}
fn index() -> &'static DiscoveryIndex {
    static I: OnceLock<DiscoveryIndex> = OnceLock::new();
    I.get_or_init(|| DiscoveryIndex::build(Arc::new(snapshot().clone())))
}
fn query(control: serde_json::Value) -> DiscoveryRequest {
    serde_json::from_value(json!({"profiles":["CONTROL"],"kind":"NINJA","stage":"BASE","tier":"GUARANTEED","control":control})).unwrap()
}

#[test]
fn production_reference_dealers_keep_nominal_states_and_selected_attempts_separate() {
    for (name, nominal, selected, possible, groups, global) in [
        ("Shikamaru Nara", 2, 2, 2, 0, 2),
        ("Mitarashi Anko", 2, 2, 2, 0, 2),
        ("Baryon Naruto", 3, 2, 2, 1, 2),
        ("Kamado Nezuko", 3, 3, 3, 0, 2),
        ("Terumi Mei", 3, 2, 2, 1, 1),
        ("Kurotsuchi", 4, 2, 2, 2, 2),
        ("Hotaru", 2, 1, 2, 0, 0),
        ("Daiguren Toshiro", 1, 1, 1, 0, 1),
    ] {
        let r = report(name);
        assert!(r.dealer, "{name}");
        assert_eq!(r.applications.len(), nominal, "{name}");
        let u = &r.units[0];
        assert_eq!(
            (
                u.attempts_without_proc,
                u.possible_attempts,
                u.choice_groups,
                u.global_attempts
            ),
            (selected, possible, groups, global),
            "{name}"
        );
        assert!(r.applications.iter().all(|a| a.duration_rounds == 2));
    }
    let s = report("Shikamaru Nara");
    assert!(s.support);
    assert!(
        s.contributions
            .iter()
            .any(|c| c.atom.value == Some(10.0)
                && c.compatibility == ControlCompatibility::Applicable)
    );
    let t = report("Daiguren Toshiro");
    assert_eq!(t.role, Some(NinjaRole::Assaulter));
    assert!(!t.supporter_speed_advantage);
    assert!(matches!(
        t.applications[0].attempt.application,
        CcApplicationMode::RateBased { base_points: 95.0 }
    ));
}

#[test]
fn catalogue_all_93_applications_9_groups_and_18_statuses_survive_discovery() {
    let response = index()
        .discover(
            &query(json!({"function":"DEALER"})),
            &CurrentStages::default(),
        )
        .unwrap();
    let reports: Vec<_> = response
        .results
        .iter()
        .map(|c| c.control.as_ref().unwrap())
        .collect();
    assert_eq!(
        reports.iter().map(|r| r.applications.len()).sum::<usize>(),
        93
    );
    assert_eq!(
        reports
            .iter()
            .flat_map(|r| &r.units)
            .map(|u| u.choice_groups)
            .sum::<usize>(),
        9
    );
    let apps: Vec<_> = reports.iter().flat_map(|r| &r.applications).collect();
    assert_eq!(
        apps.iter()
            .filter(|a| matches!(a.attempt.application, CcApplicationMode::RateBased { .. }))
            .count(),
        72
    );
    assert_eq!(
        apps.iter()
            .filter(|a| matches!(a.attempt.application, CcApplicationMode::Direct))
            .count(),
        21
    );
    assert_eq!(
        apps.iter()
            .map(|a| &a.status_id)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        18
    );
    let again = index()
        .discover(
            &query(json!({"function":"DEALER"})),
            &CurrentStages::default(),
        )
        .unwrap();
    assert_eq!(
        serde_json::to_value(response).unwrap(),
        serde_json::to_value(again).unwrap()
    );
}

#[test]
fn direct_only_never_receives_rate_boost_and_hotaru_proc_remains_single() {
    let hotaru = ninja("Hotaru");
    let hs = signals(hotaru, "BASE");
    let nezu = ninja("Kamado Nezuko");
    let r = control_report(
        &signals(nezu, "BASE"),
        Some(nezu),
        &snapshot().stats,
        Some((hotaru, &hs)),
        Some(Nature::Water),
    );
    assert!(
        r.contributions
            .iter()
            .all(|c| c.compatibility == ControlCompatibility::DirectOnly)
    );
    let h = report("Hotaru");
    assert_eq!(
        h.applications
            .iter()
            .filter(|a| a.atom.availability.chance == Some(35.0))
            .count(),
        1
    );
    let extra = h
        .applications
        .iter()
        .find(|a| a.atom.availability.chance == Some(35.0))
        .unwrap();
    assert_eq!(
        extra.atom.availability.chance_scope,
        Some(ChanceScope::PerActivation)
    );
    assert!(
        extra
            .attempt
            .target_context
            .as_ref()
            .unwrap()
            .exclude_selected_by
            .is_some()
    );
}

#[test]
fn ally_nature_gender_role_and_self_exclusion_use_real_recipient_selectors() {
    let shika = ninja("Shikamaru Nara");
    let ss = signals(shika, "BASE");
    let nezu = ninja("Kamado Nezuko");
    let ns = signals(nezu, "BASE");
    let pair = |nature| {
        control_report(
            &ns,
            Some(nezu),
            &snapshot().stats,
            Some((shika, &ss)),
            nature,
        )
    };
    assert!(
        pair(Some(Nature::Water))
            .contributions
            .iter()
            .any(|c| c.compatibility == ControlCompatibility::Applicable)
    );
    assert!(
        pair(Some(Nature::Fire))
            .contributions
            .iter()
            .all(|c| c.compatibility == ControlCompatibility::Incompatible)
    );
    assert!(
        pair(None)
            .contributions
            .iter()
            .any(|c| c.compatibility == ControlCompatibility::Potential)
    );
    let own = control_report(
        &ss,
        Some(shika),
        &snapshot().stats,
        Some((nezu, &ns)),
        Some(Nature::Water),
    );
    assert!(
        own.contributions
            .iter()
            .all(|c| c.compatibility == ControlCompatibility::Incompatible)
    );
    let naruko = ninja("Uzumaki Naruko");
    let us = signals(naruko, "BASE");
    assert!(
        control_report(
            &us,
            Some(naruko),
            &snapshot().stats,
            Some((shika, &ss)),
            None
        )
        .contributions
        .iter()
        .any(|c| c.compatibility == ControlCompatibility::Applicable)
    );
    assert!(
        control_report(
            &us,
            Some(naruko),
            &snapshot().stats,
            Some((nezu, &ns)),
            None
        )
        .contributions
        .iter()
        .all(|c| c.compatibility != ControlCompatibility::Applicable)
    );
    let mikoto = ninja("Uchiha Mikoto");
    let ms = signals(mikoto, "BASE");
    let toshiro = ninja("Daiguren Toshiro");
    let ts = signals(toshiro, "BASE");
    assert!(
        control_report(
            &ms,
            Some(mikoto),
            &snapshot().stats,
            Some((shika, &ss)),
            None
        )
        .contributions
        .iter()
        .any(|c| c.compatibility == ControlCompatibility::Applicable)
    );
    assert!(
        control_report(
            &ms,
            Some(mikoto),
            &snapshot().stats,
            Some((toshiro, &ts)),
            None
        )
        .contributions
        .iter()
        .all(|c| c.compatibility == ControlCompatibility::Incompatible)
    );
}

#[test]
fn legacy_unknown_application_is_neither_direct_only_nor_an_inferred_rate_or_proc() {
    let n = ninja("Shikamaru Nara");
    let mut s = signals(n, "BASE");
    for a in s.atoms.iter_mut().filter(|a| a.axis == Axis::CcApplication) {
        if let Signal::Status { cc_attempt, .. } = &mut a.signal {
            *cc_attempt = None;
        }
        a.availability.chance = Some(90.0);
    }
    let r = control_report(&s, Some(n), &snapshot().stats, None, None);
    assert!(
        r.contributions
            .iter()
            .all(|c| c.compatibility == ControlCompatibility::Potential)
    );
    assert_eq!(r.units[0].attempts_without_proc, 0);
    assert!(
        r.applications
            .iter()
            .all(|a| matches!(a.attempt.application, CcApplicationMode::Unknown { .. }))
    );
}

#[test]
fn supports_and_non_cc_candidates_are_not_promoted_to_dealers() {
    let all = index()
        .discover(&query(json!({})), &CurrentStages::default())
        .unwrap();
    assert!(all.results.iter().any(|c| {
        let r = c.control.as_ref().unwrap();
        r.support && !r.dealer
    }));
    let dealers = index()
        .discover(
            &query(json!({"function":"DEALER"})),
            &CurrentStages::default(),
        )
        .unwrap();
    assert!(
        dealers
            .results
            .iter()
            .all(|c| c.control.as_ref().unwrap().dealer)
    );
    assert!(
        snapshot()
            .contents
            .iter()
            .filter_map(|c| if let Content::NinjaDefinition(n) = c {
                Some(n)
            } else {
                None
            })
            .any(|n| {
                let r = report(&n.name);
                !r.dealer && !r.support && !all.results.iter().any(|c| c.entity.id == n.id)
            })
    );
}

#[test]
fn opening_keeps_speed_agility_separate_and_excludes_event_and_qualified_buffs() {
    let shika = report("Shikamaru Nara");
    assert!(shika.supporter_speed_advantage);
    assert!(shika.opening_modifiers.iter().any(|c| c.opening
        && c.atom.signal.stat().unwrap().0 == "stat:speed"
        && c.atom.value == Some(118.0)));
    assert!(
        shika
            .opening_modifiers
            .iter()
            .any(|c| c.opening && c.atom.signal.stat().unwrap().0 == "stat:agility")
    );
    for c in snapshot().contents.iter().filter_map(|c| {
        if let Content::NinjaDefinition(n) = c {
            Some(n)
        } else {
            None
        }
    }) {
        let r = report(&c.name);
        for m in r.opening_modifiers {
            if m.atom.availability.trigger != "ALWAYS" || !m.atom.availability.conditions.is_empty()
            {
                assert!(!m.opening, "{}", c.name);
            }
            if m.opening {
                assert!(matches!(m.atom.unit.class(), UnitClass::NinjaTalent));
            }
        }
    }
}

#[test]
fn restricted_enemy_suppression_never_becomes_a_global_guaranteed_boost() {
    let ss = signals(ninja("Shikamaru Nara"), "BASE");
    let source = ninja("Cursed Tayuya");
    let r = control_report(
        &signals(source, "BASE"),
        Some(source),
        &snapshot().stats,
        Some((ninja("Shikamaru Nara"), &ss)),
        None,
    );
    let reduction = r
        .contributions
        .iter()
        .find(|c| c.atom.axis == Axis::EnemyCcResDown)
        .unwrap();
    assert_eq!(reduction.compatibility, ControlCompatibility::Potential);
    assert_eq!(
        reduction.atom.recipients.selector.roles,
        vec![NinjaRole::Assaulter]
    );
    let mut ranked = signals(source, "BASE");
    let ranked_atom = ranked
        .atoms
        .iter_mut()
        .find(|a| a.axis == Axis::EnemyCcResDown)
        .unwrap();
    ranked_atom.recipients.selector.roles.clear();
    ranked_atom.recipients.selector.selection = Selection::Highest;
    ranked_atom.recipients.selector.quantity = Some(1);
    ranked_atom.recipients.selector.ranking_key = Some("stat:control_resistance".into());
    let selected = control_report(
        &ranked,
        Some(source),
        &snapshot().stats,
        Some((ninja("Shikamaru Nara"), &ss)),
        None,
    );
    assert_eq!(
        selected.contributions[0].compatibility,
        ControlCompatibility::Potential
    );
    assert_eq!(
        selected.contributions[0].atom.recipients.selector.quantity,
        Some(1)
    );
    let all = index()
        .discover(&query(json!({})), &CurrentStages::default())
        .unwrap();
    assert!(
        all.results
            .iter()
            .flat_map(|c| &c.control.as_ref().unwrap().contributions)
            .filter(|c| matches!(
                c.atom.recipients.selector.selection,
                Selection::Highest | Selection::Lowest
            ))
            .all(|c| c.compatibility != ControlCompatibility::Applicable)
    );
}

#[test]
fn state_filters_require_the_same_application_and_leave_or_branch_selection_explicit() {
    let q = query(
        json!({"state_function":"SELF_ATTACK","application":"RATE_BASED","global_only":true,"persistent_only":true}),
    );
    let result = index().discover(&q, &CurrentStages::default()).unwrap();
    assert!(
        result
            .results
            .iter()
            .any(|c| c.entity.id == ninja("Daiguren Toshiro").id)
    );
    assert!(
        !result
            .results
            .iter()
            .any(|c| c.entity.id == ninja("Terumi Mei").id)
    );
    assert!(
        !result
            .results
            .iter()
            .any(|c| c.entity.id == ninja("Hotaru").id)
    );
    let search = index()
        .discover(
            &query(json!({"search":"  baryon  "})),
            &CurrentStages::default(),
        )
        .unwrap();
    assert_eq!(search.results.len(), 1);
    assert_eq!(
        search.results[0].control.as_ref().unwrap().units[0].possible_attempts,
        2
    );
}

#[test]
fn max_and_base_keep_resolved_stage_and_support_provenance_and_cc_topology() {
    for stage in [StageChoice::Base, StageChoice::Max] {
        let mut q = query(json!({"function":"DEALER"}));
        q.stage = stage;
        let result = index().discover(&q, &CurrentStages::default()).unwrap();
        assert_eq!(
            result
                .results
                .iter()
                .flat_map(|c| &c.control.as_ref().unwrap().applications)
                .count(),
            93
        );
        assert!(result.results.iter().all(|c| {
            c.control
                .as_ref()
                .unwrap()
                .applications
                .iter()
                .all(|a| a.atom.stage == c.stage)
        }));
        for c in result.results {
            let n = ninja(&c.entity.name);
            let expected = signals(n, &c.stage.0);
            for p in &c.control.as_ref().unwrap().contributions {
                assert!(
                    expected
                        .atoms
                        .iter()
                        .any(|a| a.provenance.effect_id == p.atom.provenance.effect_id
                            && a.provenance.action_index == p.atom.provenance.action_index
                            && a.value == p.atom.value)
                );
            }
        }
    }
}

#[test]
fn paired_opening_auras_reach_actual_dealer_and_direct_does_not_disable_speed_eligibility() {
    let n = ninja("Kamado Nezuko");
    let ns = signals(n, "BASE");
    let h = ninja("Hotaru");
    let hs = signals(h, "BASE");
    let r = control_report(
        &ns,
        Some(n),
        &snapshot().stats,
        Some((h, &hs)),
        Some(Nature::Water),
    );
    assert!(
        r.contributions
            .iter()
            .all(|c| c.compatibility == ControlCompatibility::DirectOnly)
    );
    // Speed eligibility has its own selector/timing; it never uses rate-based application tests.
    for c in &r.paired_opening_modifiers {
        assert!(
            c.compatibility != ControlCompatibility::DirectOnly
                && c.compatibility != ControlCompatibility::Incompatible
        );
        if c.opening {
            assert_eq!(c.atom.availability.trigger, "ALWAYS");
        }
    }
    let s = ninja("Shikamaru Nara");
    let ss = signals(s, "BASE");
    let pair = control_report(&ss, Some(s), &snapshot().stats, Some((h, &hs)), None);
    assert!(
        pair.paired_opening_modifiers
            .iter()
            .any(|c| c.opening && c.atom.value == Some(118.0))
    );
    assert!(
        pair.paired_opening_modifiers
            .iter()
            .all(|c| c.atom.recipients.selector.side == Side::Ally)
    );
}

#[test]
fn noncleansable_states_can_have_documented_immunity_counters_without_assuming_an_enemy() {
    let r = index()
        .discover(&query(json!({})), &CurrentStages::default())
        .unwrap();
    let nezu = r
        .results
        .iter()
        .find(|c| c.entity.id == ninja("Kamado Nezuko").id)
        .unwrap()
        .control
        .as_ref()
        .unwrap();
    assert!(
        nezu.counters["status:freeze"]
            .iter()
            .any(|c| c.kind == "IMMUNITY" && c.entity.id == ninja("Shikamaru Nara").id)
    );
    assert!(
        nezu.applications
            .iter()
            .any(|a| a.removal_policy == Some(RemovalPolicy::Uncleansable))
    );
    assert!(
        r.results
            .iter()
            .flat_map(|c| &c.control.as_ref().unwrap().applications)
            .any(|a| a.removal_policy == Some(RemovalPolicy::Cleansable))
    );
}

#[test]
fn component_order_is_explicit_deterministic_and_does_not_exclude_assaulters() {
    let r = index()
        .discover(
            &query(json!({"function":"DEALER","order":"PERSISTENT_GLOBAL"})),
            &CurrentStages::default(),
        )
        .unwrap();
    let components: Vec<_> = r
        .results
        .iter()
        .map(|c| {
            c.control
                .as_ref()
                .unwrap()
                .order_component(ControlOrder::PersistentGlobal)
        })
        .collect();
    assert!(components.windows(2).all(|p| p[0] >= p[1]));
    assert!(
        r.results
            .iter()
            .any(|c| c.entity.id == ninja("Daiguren Toshiro").id)
    );
    assert_eq!(
        report("Kurotsuchi").order_component(ControlOrder::Coverage),
        2
    );
    assert_eq!(
        report("Baryon Naruto").order_component(ControlOrder::Coverage),
        2
    );
}

#[test]
fn mixed_queries_preserve_other_profile_thresholds_and_current_never_guesses_stage() {
    let mut q = query(json!({}));
    q.profiles.push(StrategicProfile::Tanking);
    let response = index().discover(&q, &CurrentStages::default()).unwrap();
    assert!(response.results.iter().all(|c| {
        c.selected
            .iter()
            .all(|p| p.profile != StrategicProfile::Control && p.band >= q.min_band)
    }));
    q.stage = StageChoice::Current;
    assert!(
        index()
            .discover(&q, &CurrentStages::default())
            .unwrap()
            .results
            .is_empty()
    );
    q.control.as_mut().unwrap().dealer_id = Some(ninja("Shikamaru Nara").id.clone());
    assert!(index().discover(&q, &CurrentStages::default()).is_err());
}
