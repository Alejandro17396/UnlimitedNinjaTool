//! M6: the single-Ninja Build at engine level. Real pack fixtures are read directly (no schema
//! layer): the Ninja is resolved and evaluated with `evaluate_static`, the loadouts with the
//! builders' own evaluators, and the composition only keeps provenance and never re-derives rules.
use domain::*;
use engine::equipment_build::EquipmentBuildResult;
use engine::ninja_build::*;
use engine::*;
use serde_json::json;

fn content(text: &str) -> Content {
    serde_json::from_str(text).unwrap()
}
fn ninja(name: &str) -> NinjaDefinition {
    let text = match name {
        "natsu" => include_str!("../../../data/examples/ninjas/natsu_dragneel.json"),
        "nezuko" => include_str!("../../../data/examples/ninjas/kamado_nezuko.json"),
        "shodai" => include_str!("../../../data/examples/ninjas/shodai_hokage.json"),
        "jigen" => include_str!("../../../data/examples/ninjas/otsutsuki_jigen.json"),
        _ => panic!("unknown ninja {name}"),
    };
    let Content::NinjaDefinition(d) = content(text) else {
        panic!("not a ninja")
    };
    d
}
fn equipment_set(name: &str) -> EquipmentSetDefinition {
    let text = match name {
        "yin_yang" => include_str!("../../../data/examples/equipment/yin_yang.json"),
        "izanami" => include_str!("../../../data/examples/equipment/izanami.json"),
        "iron_will" => include_str!("../../../data/examples/equipment/iron_will.json"),
        _ => panic!("unknown equipment {name}"),
    };
    let Content::EquipmentSetDefinition(d) = content(text) else {
        panic!("not an equipment set")
    };
    d
}
fn accessory_set(name: &str) -> AccessorySetDefinition {
    let text = match name {
        "senju" => include_str!("../../../data/examples/accessories/senju.json"),
        "radiance" => include_str!("../../../data/examples/accessories/radiance.json"),
        "guren" => include_str!("../../../data/examples/accessories/guren.json"),
        _ => panic!("unknown accessory {name}"),
    };
    let Content::AccessorySetDefinition(d) = content(text) else {
        panic!("not an accessory set")
    };
    d
}
fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap()
}
fn profile(ninja: &NinjaDefinition, nature: Nature, stage: &str) -> ProfileNinja {
    ProfileNinja {
        opponent: None,
        character_id: ninja.id.clone(),
        nature,
        awakening_stage: Stage(stage.into()),
    }
}
const EQUIPMENT_SLOTS: [&str; 6] = ["weapon", "armor", "headband", "cloak", "boots", "belt"];
const ACCESSORY_SLOTS: [&str; 8] = [
    "headband", "necklace", "pendant", "amulet", "bangle", "bracelet", "gloves", "ring",
];
/// `slots` limits the loadout; `weapon` is the kind of the weapon piece.
fn equipment(set: &str, stage: &str, weapon: &str, slots: &[&str]) -> ManualEquipmentLoadout {
    let mut v = json!({});
    for slot in slots {
        let kind = if *slot == "weapon" { weapon } else { slot };
        v[slot] = json!({"set_id": format!("equipment_set:{set}"),
            "piece_id": format!("equipment_piece:{set}_{kind}"), "stage": stage});
    }
    serde_json::from_value(v).unwrap()
}
fn accessories(set: &str, stage: &str, slots: &[&str]) -> ManualAccessoryLoadout {
    let mut v = json!({});
    for slot in slots {
        v[slot] = json!({"set_id": format!("accessory_set:{set}"),
            "piece_id": format!("accessory_piece:{set}_{slot}"), "stage": stage});
    }
    serde_json::from_value(v).unwrap()
}
struct Sets {
    equipment: Vec<EquipmentSetDefinition>,
    accessories: Vec<AccessorySetDefinition>,
}
fn sets() -> Sets {
    Sets {
        equipment: ["yin_yang", "izanami", "iron_will"]
            .map(equipment_set)
            .to_vec(),
        accessories: ["senju", "radiance", "guren"].map(accessory_set).to_vec(),
    }
}
fn build(
    sets: &Sets,
    ninja: &NinjaDefinition,
    profile: &ProfileNinja,
    equipment: Option<&ManualEquipmentLoadout>,
    accessories: Option<&ManualAccessoryLoadout>,
) -> Result<NinjaBuildResult, EvaluationError> {
    let equipment_sets: Vec<_> = sets.equipment.iter().collect();
    let accessory_sets: Vec<_> = sets.accessories.iter().collect();
    evaluate_ninja_build(&NinjaBuildInput {
        ninja,
        profile,
        equipment,
        accessories,
        equipment_sets: &equipment_sets,
        accessory_sets: &accessory_sets,
        stats: &stats(),
    })
}
fn ninja_only(ninja: &NinjaDefinition, profile: &ProfileNinja) -> NinjaEvaluation {
    evaluate_ninja(ninja, profile, &stats()).unwrap()
}
fn origin(c: &ComposedContribution) -> &'static str {
    match c.source {
        ContributionSource::Ninja(_) => "NINJA",
        ContributionSource::Equipment(_) => "EQUIPMENT",
        ContributionSource::Accessory(_) => "ACCESSORY",
    }
}
fn effect_ids(result: &NinjaEvaluation) -> Vec<&str> {
    result
        .ledger
        .iter()
        .filter_map(|c| c.entry.source_effect_id.as_ref().map(|e| e.0.as_str()))
        .collect()
}
fn reasons_of<'a>(result: &'a NinjaEvaluation, effect: &str) -> Vec<&'a str> {
    result
        .conditional
        .iter()
        .find(|c| c.effect.id.0 == effect)
        .unwrap_or_else(|| panic!("{effect} is not conditional"))
        .reasons
        .iter()
        .map(String::as_str)
        .collect()
}

#[test]
fn the_actor_is_built_once_from_the_definition_and_the_profile() {
    for (name, role, combat) in [
        ("natsu", NinjaRole::Support, CombatType::Genjutsu),
        ("shodai", NinjaRole::Assaulter, CombatType::Taijutsu),
        ("jigen", NinjaRole::Assaulter, CombatType::Taijutsu),
    ] {
        let d = ninja(name);
        let actor = ninja_actor(&d, &profile(&d, Nature::Water, "BASE"));
        assert_eq!(actor.character_id, d.id);
        assert_eq!((actor.role, actor.combat_type), (role, Some(combat)));
        assert_eq!(actor.nature, Nature::Water);
        // One actor, no formation: nothing is invented about groups or the main character.
        assert!(actor.character_group_ids.is_empty() && !actor.is_main_character);
        assert!(actor.active && actor.alive);
    }
    // Nature is the build's choice and is the only part of the actor that follows the profile.
    let d = ninja("natsu");
    let a = ninja_actor(&d, &profile(&d, Nature::None, "BASE"));
    let b = ninja_actor(&d, &profile(&d, Nature::Fire, "AW2"));
    assert_eq!((a.nature, b.nature), (Nature::None, Nature::Fire));
    assert_eq!((a.actor_id.clone(), a.role), (b.actor_id, b.role));
    // A definition without a recorded combat type keeps that unknown.
    let mut unknown = ninja("natsu");
    unknown.combat_type = None;
    assert_eq!(
        ninja_actor(&unknown, &profile(&unknown, Nature::None, "BASE")).combat_type,
        None
    );
}

#[test]
fn awakening_stages_are_base_plus_the_recorded_talent_awakenings_in_order() {
    let stages = |name: &str| {
        available_awakening_stages(&ninja(name))
            .unwrap()
            .into_iter()
            .map(|s| s.0)
            .collect::<Vec<_>>()
    };
    assert_eq!(stages("natsu"), ["BASE", "AW1", "AW2"]);
    assert_eq!(stages("shodai"), ["BASE", "AW1", "AW2", "AW3"]);
    assert_eq!(stages("nezuko"), ["BASE", "AW1"]);
    assert_eq!(stages("jigen"), ["BASE", "AW1"]);
    // Every offered stage resolves, and nothing else does.
    for name in ["natsu", "shodai", "nezuko", "jigen"] {
        let d = ninja(name);
        for stage in available_awakening_stages(&d).unwrap() {
            assert!(resolve_ninja(&d, &stage).is_ok(), "{name} {}", stage.0);
        }
    }
    assert!(resolve_ninja(&ninja("natsu"), &Stage("AW3".into())).is_err());
}

#[test]
fn resolution_records_where_each_effect_comes_from() {
    let natsu = ninja("natsu");
    let base = resolve_ninja(&natsu, &Stage("BASE".into())).unwrap();
    assert_eq!(base.effects.len(), base.effect_origins.len());
    assert!(
        base.effect_origins
            .iter()
            .all(|o| *o == NinjaAbility::Talent)
    );
    assert!(base.removed_groups.is_empty());

    let aw2 = resolve_ninja(&natsu, &Stage("AW2".into())).unwrap();
    assert_eq!(aw2.effects.len(), aw2.effect_origins.len());
    let origin_of = |id: &str| {
        let index = aw2.effects.iter().position(|e| e.id.0 == id).unwrap();
        aw2.effect_origins[index].clone()
    };
    assert_eq!(origin_of("effect:natsu:self_core"), NinjaAbility::Talent);
    // AW2 replaced the AW1 group, so the group in force was defined by AW2 and AW1's is gone.
    assert_eq!(
        origin_of("effect:natsu:aw2:element_allies"),
        NinjaAbility::TalentAwakening {
            stage: Stage("AW2".into()),
            group_id: "group:natsu_talent_awakening".into()
        }
    );
    assert!(!aw2.effects.iter().any(|e| e.id.0.contains(":aw1:")));
    let aw1 = resolve_ninja(&natsu, &Stage("AW1".into())).unwrap();
    assert!(
        aw1.effects
            .iter()
            .any(|e| e.id.0 == "effect:natsu:aw1:enemy_debuff")
    );

    // REMOVE: Shodai's AW3 cancels only the AW2 group.
    let shodai = ninja("shodai");
    let aw3 = resolve_ninja(&shodai, &Stage("AW3".into())).unwrap();
    assert_eq!(aw3.removed_groups.len(), 1);
    assert_eq!(aw3.removed_groups[0].stage, Stage("AW3".into()));
    assert!(
        aw3.effects
            .iter()
            .any(|e| e.id.0.starts_with("effect:shodai:aw1"))
    );
    assert!(
        !aw3.effects
            .iter()
            .any(|e| e.id.0.starts_with("effect:shodai:aw2"))
    );
}

#[test]
fn the_weapon_rule_is_the_one_documented_in_the_domain_model() {
    use WeaponCompatibility::*;
    for (combat, kind, expected) in [
        (CombatType::Taijutsu, WeaponKind::Kunai, Compatible),
        (CombatType::Taijutsu, WeaponKind::Shuriken, Compatible),
        (CombatType::Taijutsu, WeaponKind::Scroll, Incompatible),
        (CombatType::Ninjutsu, WeaponKind::Kunai, Compatible),
        (CombatType::Ninjutsu, WeaponKind::Shuriken, Compatible),
        (CombatType::Ninjutsu, WeaponKind::Scroll, Incompatible),
        (CombatType::Genjutsu, WeaponKind::Scroll, Compatible),
        (CombatType::Genjutsu, WeaponKind::Kunai, Incompatible),
        (CombatType::Genjutsu, WeaponKind::Shuriken, Incompatible),
    ] {
        assert_eq!(weapon_compatibility(Some(combat), kind), expected);
    }
    for kind in WeaponKind::ALL {
        assert_eq!(weapon_compatibility(None, *kind), Unknown);
    }
    // The static evaluator refuses exactly what the rule calls incompatible.
    let natsu = ninja("natsu");
    let owner = ninja_actor(&natsu, &profile(&natsu, Nature::None, "BASE"));
    let yin_yang = equipment_set("yin_yang");
    let static_with = |kind: &str| {
        let pieces = [EquippedPiece {
            piece_id: format!("equipment_piece:yin_yang_{kind}").as_str().into(),
            stage: Stage("R2".into()),
        }];
        evaluate_static(&EvaluationContext {
            actors: std::slice::from_ref(&owner),
            ninjas: &[],
            equipment: &[EquipmentLoadout {
                definition: &yin_yang,
                owner: &owner.actor_id,
                pieces: &pieces,
                stage_order: &[],
            }],
            accessories: &[],
            stats: &stats(),
        })
    };
    assert!(static_with("scroll").is_ok());
    assert!(static_with("kunai").is_err());
}

#[test]
fn a_single_ninja_contributes_only_what_selects_it_and_reports_the_rest_as_context() {
    let natsu = ninja("natsu");
    let r = ninja_only(&natsu, &profile(&natsu, Nature::None, "BASE"));
    let applied = effect_ids(&r);
    // Self effects and "all allies including self" select the only actor.
    assert!(applied.contains(&"effect:natsu:self_core"));
    assert!(applied.contains(&"effect:natsu:allies_core"));
    assert!(applied.contains(&"effect:natsu:immunities"));
    // The ally effect reaches other recipients too; only this Ninja's part is counted.
    let shared = |id: &str| {
        r.ledger
            .iter()
            .find(|c| c.entry.source_effect_id.as_ref().unwrap().0 == id)
            .unwrap()
            .shared_scope
    };
    assert!(!shared("effect:natsu:self_core") && shared("effect:natsu:allies_core"));
    // Enemies do not exist here: the effect needs a formation, it is not "without targets".
    assert_eq!(
        reasons_of(&r, "effect:natsu:enemies_base_debuff"),
        ["FORMATION_CONTEXT_REQUIRED"]
    );
    assert!(!applied.contains(&"effect:natsu:enemies_base_debuff"));
    // Skill effects are kept, never simulated.
    assert_eq!(
        r.conditional
            .iter()
            .filter(|c| matches!(
                &c.source,
                ContributionSource::Ninja(p) if matches!(p.ability, NinjaAbility::Skill { .. })
            ))
            .count(),
        natsu.skills.iter().map(|s| s.effects.len()).sum::<usize>()
    );
    assert!(
        r.immunities
            .iter()
            .all(|i| i.value.is_none() || i.value.unwrap() >= 0.0)
    );
    assert!(!r.immunities.is_empty());
}

#[test]
fn normal_attack_and_talent_triggers_stay_contextual() {
    let jigen = ninja("jigen");
    let r = ninja_only(&jigen, &profile(&jigen, Nature::None, "BASE"));
    let normal_attack: Vec<_> = r
        .conditional
        .iter()
        .filter(|c| {
            matches!(&c.source, ContributionSource::Ninja(p)
                if matches!(p.ability, NinjaAbility::NormalAttack { .. }))
        })
        .collect();
    assert_eq!(
        normal_attack.len(),
        jigen.normal_attack.as_ref().unwrap().effects.len()
    );
    assert!(
        normal_attack
            .iter()
            .all(|c| c.reasons.contains(&"NORMAL_ATTACK_SCENARIO".to_string()))
    );
    // A talent trigger (ON_ATTACKED) is an event, not a static contribution.
    let triggered = jigen
        .talent
        .effects
        .iter()
        .find(|e| e.trigger == "ON_ATTACKED")
        .unwrap();
    assert!(reasons_of(&r, &triggered.id.0).contains(&"SCENARIO_TRIGGER"));
    assert!(!effect_ids(&r).contains(&triggered.id.0.as_str()));
}

#[test]
fn nature_changes_a_result_only_through_effects_that_select_by_nature() {
    let nezuko = ninja("nezuko");
    let none = ninja_only(&nezuko, &profile(&nezuko, Nature::None, "BASE"));
    let water = ninja_only(&nezuko, &profile(&nezuko, Nature::Water, "BASE"));
    assert!(!effect_ids(&none).contains(&"effect:nezuko:water_extra"));
    assert!(effect_ids(&water).contains(&"effect:nezuko:water_extra"));
    // Without the matching Nature the selector needs other allies, so it is formation context.
    assert_eq!(
        reasons_of(&none, "effect:nezuko:water_extra"),
        ["FORMATION_CONTEXT_REQUIRED"]
    );
    assert_eq!(none.nature_selector_effects, 5);
    // A Ninja whose effects never select by Nature is unaffected by it.
    let natsu = ninja("natsu");
    let base: Vec<_> = Nature::ALL
        .iter()
        .map(|n| {
            let r = ninja_only(&natsu, &profile(&natsu, *n, "BASE"));
            assert_eq!(r.nature_selector_effects, 0);
            serde_json::to_value(&r.ledger).unwrap()
        })
        .collect();
    assert!(base.windows(2).all(|w| w[0] == w[1]));
    // Natsu's awakening adds a Nature selector, and then Nature starts to matter.
    let fire = ninja_only(&natsu, &profile(&natsu, Nature::Fire, "AW2"));
    assert_eq!(fire.nature_selector_effects, 1);
    assert!(effect_ids(&fire).contains(&"effect:natsu:aw2:element_allies"));
    let water = ninja_only(&natsu, &profile(&natsu, Nature::Water, "AW2"));
    assert!(!effect_ids(&water).contains(&"effect:natsu:aw2:element_allies"));
}

#[test]
fn ninja_provenance_names_the_ability_and_the_awakening_that_defined_the_effect() {
    let natsu = ninja("natsu");
    let r = ninja_only(&natsu, &profile(&natsu, Nature::Fire, "AW2"));
    let ability = |id: &str| {
        let c = r
            .ledger
            .iter()
            .find(|c| c.entry.source_effect_id.as_ref().unwrap().0 == id)
            .unwrap();
        let ContributionSource::Ninja(p) = &c.source else {
            panic!("not a Ninja contribution")
        };
        assert_eq!(p.ninja_id, natsu.id);
        p.ability.clone()
    };
    assert_eq!(ability("effect:natsu:self_core"), NinjaAbility::Talent);
    assert_eq!(
        ability("effect:natsu:aw2:element_allies"),
        NinjaAbility::TalentAwakening {
            stage: Stage("AW2".into()),
            group_id: "group:natsu_talent_awakening".into()
        }
    );
    // Skill effects are conditional, with the skill that owns them.
    let skill = &natsu.skills[0];
    let c = r
        .conditional
        .iter()
        .find(|c| c.effect.id == skill.effects[0].id)
        .unwrap();
    assert!(matches!(&c.source, ContributionSource::Ninja(p)
        if p.ability == NinjaAbility::Skill { skill_id: skill.id.clone() }));
}

#[test]
fn equipment_and_accessories_join_the_ninja_with_their_own_provenance() {
    let sets = sets();
    let natsu = ninja("natsu");
    let p = profile(&natsu, Nature::None, "BASE");
    let gear = equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS);
    let jewels = accessories("senju", "UNSPECIFIED", &ACCESSORY_SLOTS);
    let r = build(&sets, &natsu, &p, Some(&gear), Some(&jewels)).unwrap();
    assert!(r.issues.is_empty());
    let origins: Vec<_> = r.ledger.iter().map(origin).collect();
    // Ninja first, then Equipment, then Accessory, and every source is present.
    let first = |o: &str| origins.iter().position(|x| *x == o).unwrap();
    assert!(first("NINJA") < first("EQUIPMENT") && first("EQUIPMENT") < first("ACCESSORY"));

    // Each part is the builder's own result for the same wearer: nothing is re-derived.
    let standalone_equipment = engine::equipment_build::evaluate_equipment_build_for(
        &gear,
        &sets.equipment.iter().collect::<Vec<_>>(),
        &stats(),
        Some(&r.actor),
    )
    .unwrap();
    let composed_equipment: Vec<_> = r
        .ledger
        .iter()
        .filter_map(|c| match &c.source {
            ContributionSource::Equipment(s) => Some((s.clone(), c.entry.value)),
            _ => None,
        })
        .collect();
    assert_eq!(composed_equipment.len(), standalone_equipment.ledger.len());
    for ((source, value), own) in composed_equipment.iter().zip(&standalone_equipment.ledger) {
        assert_eq!(
            serde_json::to_value(source).unwrap(),
            serde_json::to_value(&own.source).unwrap()
        );
        assert_eq!(*value, own.entry.value);
    }
    // Equipment provenance is the builder's: set, stage and piece or threshold.
    assert!(
        r.ledger.iter().any(|c| matches!(&c.source,
        ContributionSource::Equipment(s) if s.piece_id.is_some() && s.stage == Stage("R2".into())))
    );
    assert!(r.ledger.iter().any(|c| matches!(&c.source,
        ContributionSource::Equipment(s) if s.threshold == Some(6))));
    assert!(r.ledger.iter().any(|c| matches!(&c.source,
        ContributionSource::Accessory(s) if s.pair.is_some() || s.threshold == Some(8))));
    assert_eq!(r.equipment.as_ref().unwrap().active_bonuses.len(), 3);
}

#[test]
fn the_composed_totals_equal_the_static_evaluator_for_the_same_actor_and_pieces() {
    let sets = sets();
    let natsu = ninja("natsu");
    let p = profile(&natsu, Nature::Fire, "AW2");
    let gear = equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS);
    let jewels = accessories("senju", "UNSPECIFIED", &ACCESSORY_SLOTS);
    let r = build(&sets, &natsu, &p, Some(&gear), Some(&jewels)).unwrap();

    let yin_yang = &sets.equipment[0];
    let senju = &sets.accessories[0];
    let equipped = |ids: Vec<String>, stage: &str| {
        ids.into_iter()
            .map(|id| EquippedPiece {
                piece_id: id.as_str().into(),
                stage: Stage(stage.into()),
            })
            .collect::<Vec<_>>()
    };
    let gear_pieces = equipped(
        EQUIPMENT_SLOTS
            .iter()
            .map(|s| {
                let kind = if *s == "weapon" { "scroll" } else { s };
                format!("equipment_piece:yin_yang_{kind}")
            })
            .collect(),
        "R2",
    );
    let jewel_pieces = equipped(
        ACCESSORY_SLOTS
            .iter()
            .map(|s| format!("accessory_piece:senju_{s}"))
            .collect(),
        "UNSPECIFIED",
    );
    let order = engine::equipment_build::available_stages(yin_yang).unwrap();
    let static_result = evaluate_static(&EvaluationContext {
        actors: std::slice::from_ref(&r.actor),
        ninjas: &[NinjaSource {
            definition: &natsu,
            actor_id: &r.actor.actor_id,
            stage: &p.awakening_stage,
        }],
        equipment: &[EquipmentLoadout {
            definition: yin_yang,
            owner: &r.actor.actor_id,
            pieces: &gear_pieces,
            stage_order: &order,
        }],
        accessories: &[AccessoryLoadout {
            definition: senju,
            owner: &r.actor.actor_id,
            pieces: &jewel_pieces,
            stage_order: &[],
        }],
        stats: &stats(),
    })
    .unwrap();
    assert!(!static_result.totals.is_empty());
    for total in &static_result.totals {
        let composed = r
            .evaluation
            .total(&total.actor_id, &total.stat_id, total.operation);
        assert_eq!(
            composed, total.value,
            "{} {:?}",
            total.stat_id, total.operation
        );
    }
    // And nothing extra: the same number of additive groups on both sides.
    assert_eq!(r.evaluation.totals.len(), static_result.totals.len());
}

#[test]
fn the_static_summary_never_combines_flat_with_percent_or_multipliers() {
    let sets = sets();
    let natsu = ninja("natsu");
    let p = profile(&natsu, Nature::None, "BASE");
    let gear = equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS);
    let r = build(&sets, &natsu, &p, Some(&gear), None).unwrap();
    // Every summary group is one (stat, operation, stacking, cap) combination and its indices
    // point at exactly the ledger entries that share it.
    let mut keys = std::collections::BTreeSet::new();
    for group in &r.summary {
        for index in &group.ledger_indices {
            let e = &r.ledger[*index].entry;
            assert_eq!(
                (&e.stat_id, e.operation, &e.stacking_rule, e.cap_policy),
                (
                    &group.stat_id,
                    group.operation,
                    &group.stacking_rule,
                    group.cap_policy
                )
            );
        }
        keys.insert(format!(
            "{}|{:?}|{:?}|{:?}",
            group.stat_id, group.operation, group.stacking_rule, group.cap_policy
        ));
    }
    assert_eq!(keys.len(), r.summary.len());
    // Speed receives a flat piece stat and percentage points from the talent: two groups.
    let speed: Vec<_> = r
        .summary
        .iter()
        .filter(|g| g.stat_id.0 == "stat:speed")
        .map(|g| g.operation)
        .collect();
    assert!(speed.contains(&Operation::AddFlat) && speed.contains(&Operation::AddPercentPoints));
    // The recorded base attributes are never added to any group.
    let sum_force: f64 = r
        .ledger
        .iter()
        .filter(|c| c.entry.stat_id.0 == "stat:force" && c.entry.operation == Operation::AddFlat)
        .map(|c| c.entry.value)
        .sum();
    let force = r
        .summary
        .iter()
        .find(|g| g.stat_id.0 == "stat:force" && g.operation == Operation::AddFlat);
    assert_eq!(force.map(|g| g.value).unwrap_or(0.0), sum_force);
    // Final values stay unresolved: no formula is applied.
    assert!(r.evaluation.final_stats.iter().all(|s| s.value.is_none()));
    assert!(
        r.evaluation
            .final_stats
            .iter()
            .any(|s| s.reason == "UNRESOLVED_FORMULA")
    );
}

#[test]
fn partial_loadouts_are_evaluated_and_are_not_issues() {
    let sets = sets();
    let natsu = ninja("natsu");
    let p = profile(&natsu, Nature::None, "BASE");
    let gear = equipment("yin_yang", "BASE", "scroll", &["weapon", "armor", "belt"]);
    let jewels = accessories("senju", "UNSPECIFIED", &["headband", "necklace", "ring"]);
    let r = build(&sets, &natsu, &p, Some(&gear), Some(&jewels)).unwrap();
    assert!(r.issues.is_empty());
    assert!(r.equipment.as_ref().unwrap().loadout.armor.is_some());
    assert!(r.ledger.iter().any(|c| origin(c) == "EQUIPMENT"));
    // The Force pair is complete (headband + necklace), the Power pair is not.
    let accessories = r.accessories.as_ref().unwrap();
    assert!(matches!(
        accessories.pairs[0].state,
        engine::accessory_build::BonusState::Active
    ));
    assert!(matches!(
        accessories.pairs[3].state,
        engine::accessory_build::BonusState::MissingPieces { .. }
    ));
    // Nothing selected at all is also a legal build of one Ninja.
    let empty = build(
        &sets,
        &natsu,
        &p,
        Some(&Default::default()),
        Some(&Default::default()),
    )
    .unwrap();
    assert!(empty.issues.is_empty() && empty.ledger.iter().all(|c| origin(c) == "NINJA"));
}

#[test]
fn an_incompatible_weapon_is_reported_and_kept_never_replaced() {
    let sets = sets();
    let slots = ["weapon", "armor"];
    for (name, weapon, expected) in [
        ("natsu", "scroll", None),
        (
            "natsu",
            "kunai",
            Some((WeaponKind::Kunai, CombatType::Genjutsu)),
        ),
        (
            "natsu",
            "shuriken",
            Some((WeaponKind::Shuriken, CombatType::Genjutsu)),
        ),
        ("shodai", "kunai", None),
        ("shodai", "shuriken", None),
        (
            "shodai",
            "scroll",
            Some((WeaponKind::Scroll, CombatType::Taijutsu)),
        ),
    ] {
        let d = ninja(name);
        let gear = equipment("yin_yang", "R2", weapon, &slots);
        let r = build(
            &sets,
            &d,
            &profile(&d, Nature::None, "BASE"),
            Some(&gear),
            None,
        )
        .unwrap();
        match expected {
            None => assert!(r.issues.is_empty(), "{name} {weapon}"),
            Some((kind, combat)) => {
                assert_eq!(r.issues.len(), 1, "{name} {weapon}");
                let BuildIssue::IncompatibleWeapon(m) = &r.issues[0] else {
                    panic!("expected a weapon issue")
                };
                assert_eq!((m.weapon_kind, m.combat_type), (kind, combat));
                assert_eq!(m.piece_id.0, format!("equipment_piece:yin_yang_{weapon}"));
            }
        }
        // The selection is evaluated exactly as chosen, compatible or not.
        let evaluated = r.equipment.as_ref().unwrap();
        assert_eq!(evaluated.loadout, gear);
        assert!(
            evaluated
                .ledger
                .iter()
                .any(|c| c.source.piece_id.as_ref().map(|p| p.0.as_str())
                    == Some(&format!("equipment_piece:yin_yang_{weapon}")[..]))
        );
    }
    // A Ninja without a recorded combat type resolves nothing: a warning, not an issue.
    let mut unknown = ninja("natsu");
    unknown.combat_type = None;
    let gear = equipment("yin_yang", "R2", "kunai", &["weapon"]);
    let r = build(
        &sets,
        &unknown,
        &profile(&unknown, Nature::None, "BASE"),
        Some(&gear),
        None,
    )
    .unwrap();
    assert!(r.issues.is_empty());
    assert!(
        r.evaluation
            .warnings
            .iter()
            .any(|w| w.contains("combat type unknown"))
    );
}

#[test]
fn an_unavailable_awakening_is_an_issue_and_the_loadouts_are_still_evaluated() {
    let sets = sets();
    let natsu = ninja("natsu");
    let gear = equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS);
    for stage in ["AW3", "typo", "aw1"] {
        let r = build(
            &sets,
            &natsu,
            &profile(&natsu, Nature::None, stage),
            Some(&gear),
            None,
        )
        .unwrap();
        assert_eq!(
            r.issues,
            [BuildIssue::AwakeningUnavailable {
                stage: Stage(stage.into())
            }]
        );
        assert!(r.ninja.is_none());
        assert!(r.ledger.iter().all(|c| origin(c) == "EQUIPMENT"));
    }
    // A profile for another definition is a programming error, not a build issue.
    let shodai = ninja("shodai");
    assert!(evaluate_ninja(&natsu, &profile(&shodai, Nature::None, "BASE"), &stats()).is_err());
}

#[test]
fn switching_ninja_keeps_the_loadouts_exactly_and_only_the_ninja_part_changes() {
    let sets = sets();
    let gear = equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS);
    let jewels = accessories("senju", "UNSPECIFIED", &ACCESSORY_SLOTS);
    let (natsu, shodai) = (ninja("natsu"), ninja("shodai"));
    let first = build(
        &sets,
        &natsu,
        &profile(&natsu, Nature::None, "BASE"),
        Some(&gear),
        Some(&jewels),
    )
    .unwrap();
    let second = build(
        &sets,
        &shodai,
        &profile(&shodai, Nature::None, "BASE"),
        Some(&gear),
        Some(&jewels),
    )
    .unwrap();
    // The same loadouts are returned untouched for both Ninjas...
    assert_eq!(first.equipment.as_ref().unwrap().loadout, gear);
    assert_eq!(second.equipment.as_ref().unwrap().loadout, gear);
    assert_eq!(second.accessories.as_ref().unwrap().loadout, jewels);
    // ... the Scroll is incompatible with the Taijutsu Ninja and is reported, not swapped ...
    assert!(first.issues.is_empty());
    assert!(matches!(
        second.issues[..],
        [BuildIssue::IncompatibleWeapon(_)]
    ));
    // ... and the Equipment and Accessory contributions are identical for both.
    let part = |r: &NinjaBuildResult, o: &str| {
        serde_json::to_value(
            r.ledger
                .iter()
                .filter(|c| origin(c) == o)
                .map(|c| (&c.source, c.entry.value))
                .collect::<Vec<_>>(),
        )
        .unwrap()
    };
    assert_eq!(part(&first, "EQUIPMENT"), part(&second, "EQUIPMENT"));
    assert_eq!(part(&first, "ACCESSORY"), part(&second, "ACCESSORY"));
    assert_ne!(part(&first, "NINJA"), part(&second, "NINJA"));
}

#[test]
fn a_stage_that_is_not_recorded_is_refused_and_never_replaced() {
    let sets = sets();
    let natsu = ninja("natsu");
    let p = profile(&natsu, Nature::None, "BASE");
    // Yin-Yang has no R1: the selection is not reproducible and nothing falls back to BASE or R2.
    let gear = equipment("yin_yang", "R1", "scroll", &["armor"]);
    assert!(build(&sets, &natsu, &p, Some(&gear), None).is_err());
    let equipment_sets: Vec<_> = sets.equipment.iter().collect();
    assert_eq!(
        engine::equipment_build::check_equipment_selection(
            EquipmentSlot::Armor,
            gear.armor.as_ref().unwrap(),
            &equipment_sets
        )
        .unwrap_err(),
        engine::equipment_build::SelectionIssue::StageUnavailable
    );
    // A loadout the caller could not validate is left out, not corrected.
    let left_out = build(&sets, &natsu, &p, None, None).unwrap();
    assert!(left_out.equipment.is_none() && left_out.accessories.is_none());
    assert!(left_out.ledger.iter().all(|c| origin(c) == "NINJA"));
}

#[test]
fn the_standalone_builders_are_unchanged_by_the_ninja_context() {
    let sets = sets();
    let gear = equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS);
    let equipment_sets: Vec<_> = sets.equipment.iter().collect();
    let alone = engine::equipment_build::evaluate_equipment_build(&gear, &equipment_sets, &stats())
        .unwrap();
    // Unbound wearer: the recipient is internal, never a Ninja, and nothing is shared.
    assert!(
        alone
            .ledger
            .iter()
            .all(|c| c.entry.actor_id.0 == "equipment:wearer")
    );
    assert!(alone.ledger.iter().all(|c| !c.shared_scope));
    let json = serde_json::to_value(&alone.ledger[0]).unwrap();
    assert!(json.get("shared_scope").is_none());
}

/// A two-piece set whose bonus holds the given targets, to see how a real wearer changes what
/// the same effect does for the unbound wearer of a standalone builder.
fn synthetic_set(targets: &[serde_json::Value]) -> EquipmentSetDefinition {
    let effects: Vec<_> = targets
        .iter()
        .enumerate()
        .map(|(i, target)| {
            json!({"id": format!("effect:synth:{i}"), "trigger": "ALWAYS",
                "resolution_timing": "IMMEDIATE", "lifetime": {"type": "WHILE_SOURCE_ACTIVE"},
                "target": target, "conditions": [],
                "actions": [{"type": "MODIFY_STAT", "stat_id": "stat:attack",
                    "operation": "ADD_PERCENT_POINTS", "value": 10, "stacking_rule": "ADDITIVE"}],
                "calculation_support": "FULL"})
        })
        .collect();
    serde_json::from_value(json!({
        "schema_version": "0.3", "id": "equipment_set:synth", "name": "Synthetic",
        "progression_stage_of_source": "BASE",
        "pieces": [
            {"id": "equipment_piece:synth_armor", "slot": "ARMOR", "weapon_kind": null,
             "stats": [{"stat_id": "stat:physical_defense", "value": 1000}]},
            {"id": "equipment_piece:synth_headband", "slot": "HEADBAND", "weapon_kind": null,
             "stats": [{"stat_id": "stat:physical_defense", "value": 1000}]}],
        "set_bonuses": [{"required_pieces": 2, "stage": "BASE", "effects": effects}]
    }))
    .unwrap()
}
fn synthetic_loadout() -> ManualEquipmentLoadout {
    serde_json::from_value(json!({
        "armor": {"set_id": "equipment_set:synth", "piece_id": "equipment_piece:synth_armor", "stage": "BASE"},
        "headband": {"set_id": "equipment_set:synth", "piece_id": "equipment_piece:synth_headband", "stage": "BASE"}
    }))
    .unwrap()
}

#[test]
fn a_real_wearer_resolves_selectors_against_its_own_nature_and_combat_type() {
    let set = synthetic_set(&[
        json!({"side": "SELF", "selection": "ALL", "natures": ["WATER"]}),
        json!({"side": "SELF", "selection": "ALL", "combat_types": ["TAIJUTSU"]}),
        json!({"side": "ALLY", "selection": "ALL", "include_self": true}),
        json!({"side": "ALLY", "selection": "ALL", "include_self": false}),
        json!({"side": "ENEMY", "selection": "ALL"}),
    ]);
    let gear = synthetic_loadout();
    let sets = [&set];
    let applied = |r: &EquipmentBuildResult| -> Vec<String> {
        r.ledger
            .iter()
            .filter_map(|c| c.entry.source_effect_id.as_ref().map(|e| e.0.clone()))
            .collect()
    };
    let reasons = |r: &EquipmentBuildResult, effect: &str| -> Vec<String> {
        r.conditional_effects
            .iter()
            .find(|c| c.effect.id.0 == effect)
            .map(|c| c.reason.split(", ").map(str::to_owned).collect())
            .unwrap_or_default()
    };

    // Standalone: the wearer is an internal recipient, so only effects aimed at it alone count
    // and every selector needs a Ninja or a formation.
    let alone = engine::equipment_build::evaluate_equipment_build(&gear, &sets, &stats()).unwrap();
    assert!(applied(&alone).is_empty());
    assert_eq!(
        reasons(&alone, "effect:synth:0"),
        ["NINJA_OR_FORMATION_CONTEXT_REQUIRED"]
    );

    // Natsu (Genjutsu) with Water: the Nature selector and the ally-including-self effect apply.
    let natsu = ninja("natsu");
    let water = ninja_actor(&natsu, &profile(&natsu, Nature::Water, "BASE"));
    let r =
        engine::equipment_build::evaluate_equipment_build_for(&gear, &sets, &stats(), Some(&water))
            .unwrap();
    assert_eq!(
        applied(&r)
            .into_iter()
            .filter(|e| e.starts_with("effect:synth"))
            .collect::<Vec<_>>(),
        ["effect:synth:0", "effect:synth:2"]
    );
    // The combat type does not match; the effect is about this Ninja, so it is simply not for it.
    assert_eq!(reasons(&r, "effect:synth:1"), ["NO_TARGETS"]);
    // Other allies and enemies do not exist: that needs a formation, never "no targets".
    assert_eq!(
        reasons(&r, "effect:synth:3"),
        ["FORMATION_CONTEXT_REQUIRED"]
    );
    assert_eq!(
        reasons(&r, "effect:synth:4"),
        ["FORMATION_CONTEXT_REQUIRED"]
    );
    // Only the effect that also aims at others says so.
    let shared = |r: &EquipmentBuildResult, e: &str| {
        r.ledger
            .iter()
            .find(|c| {
                c.entry
                    .source_effect_id
                    .as_ref()
                    .is_some_and(|id| id.0 == e)
            })
            .unwrap()
            .shared_scope
    };
    assert!(!shared(&r, "effect:synth:0") && shared(&r, "effect:synth:2"));
    // Every contribution goes to the Ninja's own actor, so totals add up per recipient.
    assert!(r.ledger.iter().all(|c| c.entry.actor_id == water.actor_id));

    // Nature NONE: the Water selector no longer selects this Ninja.
    let none = ninja_actor(&natsu, &profile(&natsu, Nature::None, "BASE"));
    let r =
        engine::equipment_build::evaluate_equipment_build_for(&gear, &sets, &stats(), Some(&none))
            .unwrap();
    assert!(!applied(&r).contains(&"effect:synth:0".to_string()));
    assert_eq!(reasons(&r, "effect:synth:0"), ["NO_TARGETS"]);

    // Shodai (Taijutsu): now the combat type selector applies.
    let shodai = ninja("shodai");
    let taijutsu = ninja_actor(&shodai, &profile(&shodai, Nature::None, "BASE"));
    let r = engine::equipment_build::evaluate_equipment_build_for(
        &gear,
        &sets,
        &stats(),
        Some(&taijutsu),
    )
    .unwrap();
    assert!(applied(&r).contains(&"effect:synth:1".to_string()));
}
