//! Required Phase A regressions on the entire current real package, plus an opt-in cost report.
use domain::*;
use engine::{ninja_build::ninja_actor, strategic::*};
use std::{collections::BTreeMap, sync::OnceLock, time::Instant};

struct Catalogue {
    contents: Vec<Content>,
    index: StrategicIndex,
    projectors: BTreeMap<String, NinjaImpactProjector>,
}
fn load() -> (Vec<Content>, StatCatalogue) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let stats = serde_json::from_slice(&std::fs::read(root.join("stats.json")).unwrap()).unwrap();
    let mut files: Vec<_> = std::fs::read_dir(root.join("content"))
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    files.sort();
    (
        files
            .iter()
            .map(|f| serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap())
            .collect(),
        stats,
    )
}
fn catalogue() -> &'static Catalogue {
    static C: OnceLock<Catalogue> = OnceLock::new();
    C.get_or_init(|| {
        let (contents, stats) = load();
        let index = StrategicIndex::build(
            &StrategicCatalogue::from_contents(&contents, &stats),
            DiscoveryStage::Max,
            StrategicConfig::default(),
        );
        let projectors = contents
            .iter()
            .filter_map(|c| match c {
                Content::NinjaDefinition(n) => Some((
                    n.name.clone(),
                    NinjaImpactProjector::new(n, index.signals(&n.id).unwrap(), &stats).unwrap(),
                )),
                _ => None,
            })
            .collect();
        Catalogue {
            contents,
            index,
            projectors,
        }
    })
}
fn def(name: &str) -> &'static NinjaDefinition {
    catalogue()
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.name == name => Some(n),
            _ => None,
        })
        .unwrap()
}
fn actor(name: &str, nature: Nature, enemy: bool) -> Actor {
    let mut a = ninja_actor(
        def(name),
        &ProfileNinja {
            character_id: def(name).id.clone(),
            nature,
            awakening_stage: Stage::default(),
            opponent: None,
        },
    );
    if enemy {
        a.team = "enemy".into();
        a.actor_id = format!("enemy:{}", name).as_str().into();
    }
    a
}
fn request(
    nature: ImpactNaturePolicy,
    ally: Option<Actor>,
    opponent: Option<Actor>,
) -> ImpactRequest {
    ImpactRequest {
        recipient: ally
            .map(|actor| ImpactRecipient::Ally { actor })
            .unwrap_or(ImpactRecipient::SelfOnly),
        nature,
        opponent,
        tier: Tier::Base,
    }
}
fn fixed(nature: Nature) -> ImpactNaturePolicy {
    ImpactNaturePolicy::Fixed { nature }
}
fn project(name: &str, r: &ImpactRequest) -> StrategicImpactProjection {
    catalogue().projectors[name]
        .project_with_coverage(r, &catalogue().index)
        .unwrap()
}
fn real(name: &str, nature: Nature, ally: Option<Actor>, foe: Option<Actor>) -> ContextImpact {
    project(name, &request(fixed(nature), ally, foe))
        .contexts
        .remove(0)
}
fn best(name: &str, metric: ImpactMetric) -> BestCompatibleImpact {
    project(
        name,
        &request(ImpactNaturePolicy::BestCompatible, None, None),
    )
    .best_for(metric)
}
fn signed(c: &NominalImpact) -> Vec<f64> {
    c.parts.iter().map(|p| p.signed_shift).collect()
}

#[test]
fn shodai_dr_air_self_140_allies_70_with_literal_provenance() {
    let s = real("Shodai Hokage", Nature::None, None, None);
    assert_eq!(s.mitigation.dr_air.value, 140.);
    assert_eq!(signed(&s.mitigation.dr_air), vec![70., 40., 30.]);
    let a = real(
        "Shodai Hokage",
        Nature::Water,
        Some(actor("Hyūga Neji", Nature::Water, false)),
        None,
    );
    assert_eq!(a.mitigation.dr_air.value, 70.);
    assert_eq!(signed(&a.mitigation.dr_air), vec![40., 30.]);
    assert!(
        a.mitigation
            .dr_air
            .parts
            .iter()
            .all(|p| !p.atom.provenance.effect_id.0.is_empty())
    );
    assert_eq!(a.mitigation.final_damage.value, 30.);
}
#[test]
fn madara_has_separate_layers_cc70_rid30_and_hp100() {
    let name = "Uchiha Madara (Moon's Eye)";
    let cc = best(name, ImpactMetric::AntiControl);
    assert_eq!(cc.value, 70.);
    assert_eq!(
        cc.natures,
        vec![Nature::Fire, Nature::Earth, Nature::Thunder]
    );
    let c = real(name, Nature::Fire, None, None);
    assert_eq!(signed(&c.anti_control), vec![25., 45.]);
    assert_eq!(c.mitigation.dr_air.value, 115.);
    assert_eq!(c.mitigation.final_damage.value, 40.);
    assert_eq!(c.survivability.hp.value, 100.);
    assert_eq!(
        c.attack_defense
            .components
            .iter()
            .filter(|v| v.component == AttackDefenseComponent::EnemyAttackChange)
            .count(),
        1
    );
    let rid = c
        .robustness
        .iter()
        .find(|r| r.atom.axis == Axis::ResistIgnoreDef)
        .unwrap();
    assert_eq!(rid.atom.value, Some(30.));
    assert!(rid.coverage.is_some());
    assert!(
        !c.mitigation
            .dr_air
            .parts
            .iter()
            .any(|p| p.atom.axis == Axis::ResistIgnoreDef)
    );
}
#[test]
fn orochimaru_attack_defense_vector_keeps_def50_atk_minus35_and_rid20_apart() {
    let c = real("Orochimaru (Akatsuki)", Nature::None, None, None);
    assert!(c.attack_defense.components.iter().any(|p| p.component
        == AttackDefenseComponent::PhysicalDefenseReinforcement
        && p.atom.value == Some(50.)));
    assert!(
        c.attack_defense
            .components
            .iter()
            .any(|p| p.component == AttackDefenseComponent::EnemyAttackChange
                && p.atom.value == Some(-35.))
    );
    assert_eq!(c.mitigation.final_damage.value, 40.);
    assert_eq!(c.mitigation.dr_air.value, 82.);
    assert_eq!(
        c.robustness
            .iter()
            .find(|r| r.atom.axis == Axis::ResistIgnoreDef)
            .unwrap()
            .atom
            .value,
        Some(20.)
    );
    assert!(
        serde_json::to_value(&c.attack_defense)
            .unwrap()
            .get("value")
            .is_none()
    );
}
#[test]
fn jugo_hp140_is_survivability_and_fdr30_never_reaches_his_vanguard_role() {
    let s = real("Jugo Sage", Nature::Fire, None, None);
    assert_eq!(s.survivability.hp.value, 140.);
    assert_eq!(s.mitigation.dr_air.value, 90.);
    assert_eq!(s.mitigation.final_damage.value, 0.);
    let a = real(
        "Jugo Sage",
        Nature::Fire,
        Some(actor("Hyūga Neji", Nature::Fire, false)),
        None,
    );
    assert_eq!(a.mitigation.final_damage.value, 30.);
    assert_eq!(a.survivability.hp.value, 40.);
    assert_eq!(a.anti_control.value, 0.);
}
#[test]
fn jigen_hp105_cc80_and_counters_do_not_become_mitigation() {
    let c = real("Otsutsuki Jigen", Nature::Earth, None, None);
    assert_eq!(c.survivability.hp.value, 105.);
    assert_eq!(c.anti_control.value, 80.);
    assert_eq!(c.mitigation.dr_air.value, 60.);
    assert_eq!(c.mitigation.final_damage.value, 0.);
    assert!(
        c.robustness
            .iter()
            .any(|r| r.atom.axis == Axis::ResistIgnoreDef && r.atom.value == Some(30.))
    );
    assert_eq!(best("Warrior Sakura", ImpactMetric::AntiControl).value, 80.);
}
#[test]
fn utakata_has_no_self_cc_atom_and_water_is_required_for_both_receivers() {
    let name = "Utakata";
    assert_eq!(real(name, Nature::Fire, None, None).anti_control.value, 0.);
    let s = real(name, Nature::Water, None, None);
    assert_eq!(s.anti_control.value, 30.);
    assert_eq!(s.anti_control.parts.len(), 1);
    assert_eq!(
        s.anti_control.parts[0].atom.recipients.selector.side,
        Side::Ally
    );
    assert_eq!(
        s.anti_control.parts[0].atom.recipients.selector.natures,
        vec![Nature::Water]
    );
    let a = real(
        name,
        Nature::Water,
        Some(actor("Hyūga Neji", Nature::Water, false)),
        None,
    );
    assert_eq!(a.anti_control.value, 30.);
    assert_eq!(
        best(name, ImpactMetric::AntiControl).natures,
        vec![Nature::Water]
    );
    // Equal nominal maxima are intentional: "stronger for allies" was a relative benchmark,
    // not permission to fabricate a greater raw aura value for an ally than its own Water build.
}
#[test]
fn neji_cc30_reaches_self_and_allies_without_rare_population_filtering() {
    let s = real("Hyūga Neji", Nature::None, None, None);
    assert_eq!(s.anti_control.value, 30.);
    let a = real(
        "Hyūga Neji",
        Nature::None,
        Some(actor("Utakata", Nature::None, false)),
        None,
    );
    assert_eq!(a.anti_control.value, 30.);
    assert_eq!(
        a.anti_control.parts[0].component,
        ImpactComponent::CertifiedEnemyControlSuppression
    );
    assert_eq!(a.anti_control.parts[0].atom.value, Some(-30.));
    assert_eq!(
        catalogue()
            .index
            .profile(&def("Hyūga Neji").id, &ProfileRequest::default())
            .unwrap()
            .band(StrategicProfile::AntiControl),
        Band::None
    );
}
#[test]
fn sakon_fire_atk_suppression_and_wind_cc_suppression_do_not_coexist() {
    let f = real(
        "Sakon Ukon",
        Nature::Earth,
        None,
        Some(actor("Utakata", Nature::Fire, true)),
    );
    assert_eq!(f.anti_control.value, 0.);
    assert!(
        f.attack_defense
            .components
            .iter()
            .any(|p| p.component == AttackDefenseComponent::EnemyAttackChange
                && p.atom.value == Some(-50.))
    );
    let w = real(
        "Sakon Ukon",
        Nature::Earth,
        None,
        Some(actor("Utakata", Nature::Wind, true)),
    );
    assert_eq!(w.anti_control.value, 30.);
    assert!(
        !w.attack_defense
            .components
            .iter()
            .any(|p| p.component == AttackDefenseComponent::EnemyAttackChange)
    );
    assert_eq!(f.mitigation.dr_air.value, 135.);
    assert_eq!(w.mitigation.dr_air.value, 135.);
    assert_eq!(
        real("Sakon Ukon", Nature::Earth, None, None)
            .anti_control
            .value,
        0.
    );
}
#[test]
fn kakashi_own_cc80_ally_support35_and_assaulter25_keep_kit_scope() {
    assert_eq!(
        real("Kakashi (Kamui)", Nature::Fire, None, None)
            .anti_control
            .value,
        80.
    );
    let s = real(
        "Kakashi (Kamui)",
        Nature::Fire,
        Some(actor("Utakata", Nature::Fire, false)),
        None,
    );
    assert_eq!(s.anti_control.value, 35.);
    assert_eq!(signed(&s.anti_control), vec![25., 10.]);
    let a = real(
        "Kakashi (Kamui)",
        Nature::Fire,
        Some(actor("Warrior Sakura", Nature::Fire, false)),
        None,
    );
    assert_eq!(a.anti_control.value, 25.);
    let w = real(
        "Kakashi (Kamui)",
        Nature::Water,
        Some(actor("Utakata", Nature::Water, false)),
        None,
    );
    assert_eq!(w.anti_control.value, 10.); // own kit bonus only, no external +10 Support upgrade
}
#[test]
fn karin_hp85_air100_preserve_negative_self_debits() {
    let c = real("Karin (Guyver)", Nature::None, None, None);
    assert_eq!(c.survivability.hp.value, 85.);
    assert_eq!(signed(&c.survivability.hp), vec![60., 50., -25.]);
    assert_eq!(c.mitigation.dr_air.value, 100.);
    assert_eq!(signed(&c.mitigation.dr_air), vec![75., 40., -15.]);
    assert_eq!(c.mitigation.final_damage.value, 0.);
    assert_eq!(c.amplification.final_damage.value, 30.);
}
#[test]
fn real_offensive_fdr_scopes_and_absent_enemy_fd_counterpart_remain_explicit() {
    let c = real(
        "Cyber Naruto",
        Nature::None,
        None,
        Some(actor("Utakata", Nature::Fire, true)),
    );
    assert_eq!(c.amplification.final_damage.value, 40.);
    assert_eq!(signed(&c.amplification.final_damage), vec![20., 20.]);
    assert_eq!(
        real("Cyber Naruto", Nature::None, None, None)
            .amplification
            .final_damage
            .value,
        20.
    );
    for p in catalogue().projectors.values() {
        let x = p
            .project(&request(ImpactNaturePolicy::BestCompatible, None, None))
            .unwrap();
        assert!(
            x.contexts
                .iter()
                .flat_map(|c| &c.mitigation.final_damage.parts)
                .all(|p| p.component != ImpactComponent::EnemyFdSuppression)
        );
    }
}
#[test]
fn all_81_direct_cc_hp_air_match_carrier_and_legacy_profiles_are_unchanged() {
    assert_eq!(catalogue().projectors.len(), 81);
    for p in catalogue().projectors.values() {
        let before = catalogue()
            .index
            .profile(&p.entity().id, &ProfileRequest::default())
            .unwrap();
        let encoded = serde_json::to_value(&before).unwrap();
        let x = p
            .project(&request(ImpactNaturePolicy::BestCompatible, None, None))
            .unwrap();
        for c in &x.contexts {
            for (stat, total) in [
                ("stat:hp", &c.survivability.hp),
                ("stat:control_resistance", &c.anti_control),
                ("stat:avoid_injury", &c.mitigation.dr_air),
            ] {
                let direct: f64 = total
                    .parts
                    .iter()
                    .filter(|p| p.atom.recipients.selector.side != Side::Enemy)
                    .map(|p| p.signed_shift)
                    .sum();
                let carrier: f64 = before
                    .carrier
                    .totals
                    .iter()
                    .filter(|t| t.stat_id.0 == stat)
                    .map(|t| t.with_nature(c.context.recipient.nature))
                    .sum();
                assert_eq!(
                    direct,
                    carrier,
                    "{} {stat} {:?}",
                    p.entity().name,
                    c.context.recipient.nature
                );
            }
        }
        assert_eq!(
            encoded,
            serde_json::to_value(
                catalogue()
                    .index
                    .profile(&p.entity().id, &ProfileRequest::default())
                    .unwrap()
            )
            .unwrap()
        );
    }
}
#[test]
#[ignore = "opt-in timing report; no machine-dependent assertion"]
fn measure_projection_cost() {
    let (contents, stats) = load();
    let t = Instant::now();
    let index = StrategicIndex::build(
        &StrategicCatalogue::from_contents(&contents, &stats),
        DiscoveryStage::Max,
        StrategicConfig::default(),
    );
    let legacy_ms = t.elapsed().as_secs_f64() * 1000.;
    let t = Instant::now();
    let ps: Vec<_> = contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(n) => {
                Some(NinjaImpactProjector::new(n, index.signals(&n.id).unwrap(), &stats).unwrap())
            }
            _ => None,
        })
        .collect();
    let prepare_ms = t.elapsed().as_secs_f64() * 1000.;
    let r = request(ImpactNaturePolicy::BestCompatible, None, None);
    let t = Instant::now();
    let mut checksum = 0.;
    for _ in 0..20 {
        for p in &ps {
            let x = std::hint::black_box(p.project_with_coverage(&r, &index).unwrap());
            checksum += x.best_for(ImpactMetric::AntiControl).value;
        }
    }
    let batch_ms = t.elapsed().as_secs_f64() * 1000. / 20.;
    let recipient = actor("Hyūga Neji", Nature::Water, false);
    let ally_request = request(ImpactNaturePolicy::BestCompatible, Some(recipient), None);
    let t = Instant::now();
    for _ in 0..20 {
        for p in ps.iter().filter(|p| p.entity().id != def("Hyūga Neji").id) {
            std::hint::black_box(p.project_with_coverage(&ally_request, &index).unwrap());
        }
    }
    let allies_batch_ms = t.elapsed().as_secs_f64() * 1000. / 20.;
    if let Ok(path) = std::env::var("IMPACT_EVIDENCE_OUTPUT") {
        let profiles: Vec<_> = ps
            .iter()
            .map(|p| {
                index
                    .profile(&p.entity().id, &ProfileRequest::default())
                    .unwrap()
            })
            .collect();
        let projections: Vec<_> = ps
            .iter()
            .map(|p| p.project_with_coverage(&r, &index).unwrap())
            .collect();
        std::fs::write(
            path,
            serde_json::to_vec(
                &serde_json::json!({"legacy_profiles":profiles,"self_projections":projections}),
            )
            .unwrap(),
        )
        .unwrap();
    }
    println!(
        "IMPACT_COST {}",
        serde_json::json!({"legacy_index_ms":legacy_ms,"prepare_81_ms":prepare_ms,"project_81_six_natures_with_coverage_ms":batch_ms,"project_80_allies_six_natures_with_coverage_ms":allies_batch_ms,"individual_mean_ms":batch_ms/81.,"contexts_per_ninja":6,"checksum":checksum})
    );
}
