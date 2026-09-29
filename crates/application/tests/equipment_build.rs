use application::{catalogue::*, desktop::reference_catalogue, equipment_build::*};
use domain::*;
use engine::equipment_build::*;
use serde_json::json;

fn repository() -> InMemoryCatalogue {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    r
}
fn loadout(sets: [&str; 6], stages: [&str; 6], weapon: &str) -> ManualEquipmentLoadout {
    let mut v = json!({});
    for (i, slot) in ["weapon", "armor", "headband", "cloak", "boots", "belt"]
        .iter()
        .enumerate()
    {
        if sets[i].is_empty() {
            continue;
        }
        let kind = if i == 0 { weapon } else { slot };
        v[slot] = json!({"set_id":format!("equipment_set:{}",sets[i]),"piece_id":format!("equipment_piece:{}_{kind}",sets[i]),"stage":stages[i]});
    }
    serde_json::from_value(v).unwrap()
}
fn progression(stages: [&str; 6], expected: [&str; 3]) {
    let r = evaluate_build(&repository(), &loadout(["izanami"; 6], stages, "kunai")).unwrap();
    assert!(r.complete);
    assert_eq!(
        r.active_bonuses
            .iter()
            .map(|b| (b.threshold, b.text.stage.as_str()))
            .collect::<Vec<_>>(),
        vec![(2, expected[0]), (4, expected[1]), (6, expected[2])]
    );
}
#[test]
fn mixed_a() {
    progression(
        ["R2", "R2", "BASE", "BASE", "BASE", "BASE"],
        ["R2", "BASE", "BASE"],
    );
}
#[test]
fn mixed_b() {
    progression(
        ["R2", "R2", "R2", "R2", "BASE", "BASE"],
        ["R2", "R2", "BASE"],
    );
}
#[test]
fn mixed_c() {
    progression(
        ["R2", "R2", "R1", "R1", "BASE", "BASE"],
        ["R2", "R1", "BASE"],
    );
}
#[test]
fn mixed_d() {
    progression(["R2"; 6], ["R2"; 3]);
}
#[test]
fn sets_activate_independently_and_cumulatively() {
    let repo = repository();
    for (sets, expected) in [
        (
            [
                "izanami",
                "izanami",
                "izanami",
                "izanami",
                "iron_will",
                "iron_will",
            ],
            vec![("Iron Will", 2), ("Izanami", 2), ("Izanami", 4)],
        ),
        (
            [
                "yin_yang",
                "yin_yang",
                "izanami",
                "izanami",
                "iron_will",
                "iron_will",
            ],
            vec![("Iron Will", 2), ("Izanami", 2), ("Yin-Yang", 2)],
        ),
        (["izanami", "", "", "", "", ""], vec![]),
    ] {
        let r = evaluate_build(&repo, &loadout(sets, ["BASE"; 6], "kunai")).unwrap();
        let mut got = r
            .active_bonuses
            .iter()
            .map(|b| (b.set_name.as_str(), b.threshold))
            .collect::<Vec<_>>();
        got.sort();
        assert_eq!(got, expected);
    }
}
#[test]
fn options_and_evaluation_reject_missing_stage_wrong_slot_and_unknown_ids() {
    let repo = repository();
    let options = equipment_options(&repo).unwrap();
    assert_eq!(options.pieces.len(), 56); // 8 * (2 + 3 + 2)
    assert!(
        !options
            .pieces
            .iter()
            .any(|o| o.set_name == "Iron Will" && o.stage.0 == "R1")
    );
    assert!(evaluate_build(&repo, &loadout(["iron_will"; 6], ["R1"; 6], "kunai")).is_err());
    let mut l = loadout(["izanami"; 6], ["BASE"; 6], "kunai");
    l.armor = l.weapon.clone();
    assert!(evaluate_build(&repo, &l).is_err());
    l.weapon.as_mut().unwrap().set_id = "unknown".into();
    assert!(evaluate_build(&repo, &l).is_err());
    assert!(serde_json::from_value::<ManualEquipmentLoadout>(json!({"seventh":null})).is_err());
    assert!(
        serde_json::from_str::<ManualEquipmentLoadout>(r#"{"weapon":null,"weapon":null}"#).is_err()
    );
}
#[test]
fn each_weapon_replaces_one_slot_without_ninja_compatibility() {
    for weapon in ["kunai", "shuriken", "scroll"] {
        let r = evaluate_build(&repository(), &loadout(["izanami"; 6], ["R2"; 6], weapon)).unwrap();
        assert_eq!(r.equipped.len(), 6);
        assert_eq!(
            r.raw
                .ledger
                .iter()
                .filter(|c| c.source.piece_id.is_some())
                .count(),
            6
        );
        let w = r
            .raw
            .ledger
            .iter()
            .find(|c| {
                c.source
                    .piece_id
                    .as_ref()
                    .is_some_and(|p| p.0.ends_with(weapon))
            })
            .unwrap();
        assert_eq!(w.entry.value, 82000.0);
        assert_eq!(
            w.entry.stat_id.0,
            if weapon == "scroll" {
                "stat:strategy_attack"
            } else {
                "stat:physical_attack"
            }
        );
        assert!(
            r.raw
                .evaluation
                .warnings
                .iter()
                .all(|w| !w.contains("compatibility"))
        );
    }
}
#[test]
fn static_summary_and_provenance_preserve_piece_stage_threshold_and_conditional_actions() {
    let repo = repository();
    let r = evaluate_build(&repo, &loadout(["izanami"; 6], ["R2"; 6], "kunai")).unwrap();
    let total = |stat: &str, op| {
        r.raw
            .summary
            .iter()
            .filter(|s| s.stat_id.0 == stat && s.operation == op)
            .map(|s| s.value)
            .sum::<f64>()
    };
    assert_eq!(total("stat:physical_attack", Operation::AddFlat), 82000.0);
    assert_eq!(total("stat:physical_defense", Operation::AddFlat), 164000.0);
    assert_eq!(total("stat:agility", Operation::AddFlat), 60000.0);
    assert_eq!(total("stat:attack", Operation::AddPercentPoints), 42.0);
    assert_eq!(total("stat:attack", Operation::AddFlat), 0.0);
    assert_eq!(r.conditional_effects.len(), 1);
    assert_eq!(r.conditional_effects[0].timing, "AFTER_SKILL");
    assert_eq!(
        r.conditional_effects[0].support,
        CalculationSupport::Partial
    );
    assert_eq!(r.raw.conditional_effects[0].effect.trigger, "ON_SKILL");
    assert!(r.raw.ledger.iter().all(|c| c.source.stage.0 == "R2"));
    assert!(
        r.ledger
            .iter()
            .any(|c| c.source == "Izanami R2 2-piece bonus")
    );
    let conditional_id = &r.raw.conditional_effects[0].effect.id;
    assert!(
        !r.raw
            .ledger
            .iter()
            .any(|c| c.entry.source_effect_id.as_ref() == Some(conditional_id))
    );
    for s in &r.raw.summary {
        assert_eq!(
            s.value,
            s.ledger_indices
                .iter()
                .map(|i| r.raw.ledger[*i].entry.value)
                .sum::<f64>()
        );
    }
    let r = evaluate_build(&repo, &loadout(["iron_will"; 6], ["BASE"; 6], "scroll")).unwrap();
    assert!(
        r.ledger
            .iter()
            .any(|c| c.source == "Iron Will BASE 2-piece bonus"
                && c.stat == "HP"
                && c.value == "+30%")
    );
    assert!(r.raw.conditional_effects.iter().any(|c| {
        c.effect
            .actions
            .iter()
            .any(|a| matches!(a, EffectAction::ApplyStatus { .. }))
    }));
}
#[test]
fn empty_build_and_evidence_dto_round_trip() {
    let repo = repository();
    let before = serde_json::to_value(repo.snapshot().unwrap()).unwrap();
    let empty = evaluate_build(&repo, &ManualEquipmentLoadout::default()).unwrap();
    assert!(!empty.complete);
    assert!(empty.summary.is_empty());
    assert!(empty.active_bonuses.is_empty());
    let r = evaluate_build(&repo, &loadout(["izanami"; 6], ["BASE"; 6], "kunai")).unwrap();
    let b = r.active_bonuses.iter().find(|b| b.threshold == 6).unwrap();
    assert!(b.text.source_text.as_ref().unwrap().contains("Attack +22%"));
    assert!(
        b.text
            .display_text
            .as_ref()
            .unwrap()
            .contains("Attack +21%")
    );
    assert!(!b.text.editorial_notes.is_empty());
    let json = serde_json::to_value(&r).unwrap();
    let restored: ManualEquipmentLoadout =
        serde_json::from_value(json["raw"]["loadout"].clone()).unwrap();
    assert_eq!(restored.weapon.unwrap().stage.0, "BASE");
    assert_eq!(
        before,
        serde_json::to_value(repo.snapshot().unwrap()).unwrap()
    );
}
#[test]
fn summary_never_combines_caps_operations_or_multipliers() {
    let mut r = evaluate_build(
        &repository(),
        &loadout(["izanami", "", "", "", "", ""], ["BASE"; 6], "kunai"),
    )
    .unwrap()
    .raw;
    let mut c = r.ledger[0].clone();
    c.entry.operation = Operation::AddPercentPoints;
    c.entry.value = 20.0;
    c.entry.cap_policy = Some(CapPolicy::NormalCap);
    r.ledger.push(c.clone());
    c.entry.cap_policy = Some(CapPolicy::CanExceedCap);
    r.ledger.push(c.clone());
    c.entry.operation = Operation::MultiplyCurrent;
    c.entry.value = 1.2;
    c.entry.stacking_rule = Some("MULTIPLY_CURRENT".into());
    r.ledger.extend([c.clone(), c]);
    let summary = summarize(&r.ledger);
    assert_eq!(summary.len(), 5);
    assert_eq!(
        summary
            .iter()
            .filter(|s| s.operation == Operation::MultiplyCurrent)
            .count(),
        2
    );
}
#[test]
fn non_wearer_always_requires_context_instead_of_fabricating_a_ninja() {
    let mut pack = reference_catalogue().unwrap().snapshot().clone();
    let d = pack
        .contents
        .iter_mut()
        .find_map(|c| match c {
            Content::EquipmentSetDefinition(d) if d.id.0 == "equipment_set:izanami" => Some(d),
            _ => None,
        })
        .unwrap();
    d.set_bonuses[0].effects[0].target.natures = vec![Nature::Water];
    let l = loadout(["izanami", "izanami", "", "", "", ""], ["BASE"; 6], "kunai");
    let r = evaluate_equipment_build(&l, &[d], &pack.stats).unwrap();
    assert!(
        r.conditional_effects
            .iter()
            .any(|e| e.reason == "NINJA_OR_FORMATION_CONTEXT_REQUIRED")
    );
    assert!(
        !r.ledger
            .iter()
            .any(|c| c.entry.source_effect_id.as_ref() == Some(&d.set_bonuses[0].effects[0].id))
    );
}
