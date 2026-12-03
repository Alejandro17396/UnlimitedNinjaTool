use domain::*;
use engine::{
    formation::*,
    scenario::{Program, compile},
};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

fn pack() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/2026-11-13-update/package")
}
fn load<T: serde::de::DeserializeOwned>(file: &str) -> T {
    serde_json::from_slice(&fs::read(pack().join(file)).unwrap()).unwrap()
}
fn program(
    n: &NinjaDefinition,
    stage: Stage,
    sets: &[&EquipmentSetDefinition],
    items: Value,
    acc: &[&AccessorySetDefinition],
    parts: Value,
    stats: &StatCatalogue,
) -> Program {
    let (items, parts) = (
        serde_json::from_value(items).unwrap(),
        serde_json::from_value(parts).unwrap(),
    );
    let p = ProfileNinja {
        character_id: n.id.clone(),
        nature: Nature::None,
        awakening_stage: stage.clone(),
        opponent: None,
    };
    let members = [FormationMemberInput {
        member_id: FormationMemberId(1),
        ninja: n,
        profile: &p,
        equipment: Some(&items),
        accessories: Some(&parts),
    }];
    let evaluated = evaluate_formation(&FormationInput {
        members: &members,
        equipment_sets: sets,
        accessory_sets: acc,
        stats,
    })
    .unwrap();
    compile(n, &evaluated.members[0], &stage, stats)
}
fn ninja(slug: &str) -> NinjaDefinition {
    load(&format!("content/ninja_{slug}.json"))
}
fn equipment(set: &EquipmentSetDefinition, slots: &[&str], load: &mut Value) {
    for slot in slots {
        let p = set
            .pieces
            .iter()
            .find(|p| {
                format!("{:?}", p.slot).to_lowercase() == *slot
                    && (*slot != "weapon" || p.weapon_kind == Some(WeaponKind::Scroll))
            })
            .unwrap();
        load[slot] = json!({"set_id":set.id,"piece_id":p.id,"stage":"BASE"});
    }
}
#[test]
fn crit_resistance_skills_reduce_counter_rate_in_percentage_points() {
    let stats = load("stats.json");
    for (slug, points) in [("source_1459202198096580812", -30.), ("natsu_dragneel", -20.)] {
        let p = program(&ninja(slug), Stage("AW1".into()), &[], json!({}), &[], json!({}), &stats);
        let rule = p.rules.iter().find(|r| r.identity == "status:crit_resistance_reduction" && r.phase == "skill").unwrap();
        assert_eq!(rule.modifiers.get("counter_rate"), Some(&points), "{slug}");
    }
}

#[test]
fn both_support_skills_restore_fury_once_to_self_and_once_to_other_allies() {
    let stats = load("stats.json");
    for slug in ["source_1459202198096580812", "natsu_dragneel"] {
        let p = program(&ninja(slug), Stage("AW1".into()), &[], json!({}), &[], json!({}), &stats);
        let changes: Vec<_> = p.rules.iter().filter(|r| r.action == "changeFury" && r.phase == "skill").collect();
        assert_eq!(changes.len(), 2, "{slug}");
        assert!(changes.iter().any(|r| r.target["side"] == "SELF" && r.magnitude == 68.));
        assert!(changes.iter().any(|r| r.target["side"] == "ALLY" && r.target["include_self"] == false && r.magnitude == 30.));
        assert!(changes.iter().all(|r| r.turns.is_none() && r.modifiers.is_empty()));
    }
}

#[test]
fn active_thresholds_own_independent_choices_and_follow_the_wearer() {
    let stats = load("stats.json");
    let sakura: EquipmentSetDefinition = load("content/equipment_set_sakura.json");
    let black: EquipmentSetDefinition = load("content/equipment_set_black_feather.json");
    let n = ninja("natsu_dragneel");
    let mut items = json!({});
    equipment(&sakura, &["weapon", "armor", "belt", "boots"], &mut items);
    equipment(&black, &["headband", "cloak"], &mut items);
    let sets = [&sakura, &black];
    let make = |items: Value| {
        program(
            &n,
            Stage("AW1".into()),
            &sets,
            items,
            &[],
            json!({}),
            &stats,
        )
    };
    let mixed = make(items.clone());
    let gear = |p: &Program, id: &str| {
        p.rules
            .iter()
            .filter(|r| r.phase == "equipment" && r.identity == id)
            .count()
    };
    assert_eq!(gear(&mixed, "status:fury_shield"), 1);
    let dot = mixed
        .rules
        .iter()
        .find(|r| r.identity == "status:incinerate" && r.phase == "equipment")
        .unwrap();
    assert_eq!(
        (
            dot.magnitude,
            dot.target["quantity"].as_f64(),
            dot.turns,
            dot.periodic
        ),
        (120., Some(2.), Some(2), true)
    );
    assert_eq!(gear(&mixed, "status:position_interchange"), 0);
    equipment(&sakura, &["headband", "cloak"], &mut items);
    let full = make(items.clone());
    assert_eq!(
        full.rules
            .iter()
            .filter(|r| r.identity == "status:painful_will")
            .count(),
        2
    );
    assert_eq!(
        full.rules
            .iter()
            .find(|r| r.identity == "status:fury_shield")
            .unwrap()
            .modifiers["final_damage"],
        30.
    );
    assert_eq!(
        full.rules
            .iter()
            .find(|r| r.identity == "status:position_interchange")
            .unwrap()
            .chance,
        Some(50.)
    );
    equipment(
        &black,
        &["weapon", "armor", "belt", "boots", "headband", "cloak"],
        &mut items,
    );
    let worn = make(items);
    let r = worn
        .rules
        .iter()
        .find(|r| r.identity == "status:position_interchange")
        .unwrap();
    assert_eq!(
        (r.chance, r.target["quantity"].as_f64(), r.shared),
        (Some(35.), Some(2.), true)
    );
}

#[test]
fn catalogue_ninjas_resolve_without_identity_branches() {
    let stats = load("stats.json");
    let mut count = 0;
    for file in fs::read_dir(pack().join("content")).unwrap().flatten() {
        let path = file.path();
        if !path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("ninja_")
        {
            continue;
        }
        let n: NinjaDefinition = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        for stage in engine::available_awakening_stages(&n).unwrap() {
            let p = program(&n, stage.clone(), &[], json!({}), &[], json!({}), &stats);
            assert!(
                p.rules
                    .iter()
                    .all(|r| !r.identity.is_empty() && !r.key.is_empty())
            );
            if n.name.contains("6-tails") {
                assert!(p.rules.iter().any(|r| r.identity == "status:chaotic_storm"
                    && r.target["quantity"].as_f64() == Some(2.)));
                assert!(
                    p.rules
                        .iter()
                        .any(|r| r.identity == "status:corrosion" && r.magnitude == 30.)
                );
            }
            if n.name == "Sesshomaru" {
                assert!(p.rules.iter().any(|r| r.identity == "status:armor_break"));
            }
            if n.name.contains("Moon's Eye") && stage.0 == "AW1" {
                assert!(
                    p.rules
                        .iter()
                        .any(|r| r.phase == "hitTalent" && r.chance == Some(35.))
                );
            }
        }
        count += 1;
    }
    assert!(count >= 80);
}

#[test]
fn all_catalogued_loadouts_compile_at_each_recorded_stage() {
    let n = ninja("natsu_dragneel");
    let stats = load("stats.json");
    let mut totals = [0; 2];
    let validate = |program: Program| {
        let mut keys = std::collections::BTreeSet::new();
        for r in program.rules {
            assert!(keys.insert(r.key));
            assert!(r.magnitude.is_finite());
        }
    };
    for file in fs::read_dir(pack().join("content")).unwrap().flatten() {
        let path = file.path();
        let name = path.file_name().unwrap().to_string_lossy();
        if name.starts_with("equipment_set_") {
            let set: EquipmentSetDefinition =
                serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
            for stage in std::iter::once(&set.progression_stage_of_source)
                .chain(set.variants.iter().map(|v| &v.stage))
            {
                let mut slots = json!({});
                for p in &set.pieces {
                    if p.weapon_kind.is_some_and(|k| k != WeaponKind::Scroll) {
                        continue;
                    }
                    slots[format!("{:?}", p.slot).to_lowercase()] =
                        json!({"set_id":set.id,"piece_id":p.id,"stage":stage});
                }
                validate(program(
                    &n,
                    Stage("BASE".into()),
                    &[&set],
                    slots,
                    &[],
                    json!({}),
                    &stats,
                ));
            }
            totals[0] += 1;
        } else if name.starts_with("accessory_set_") {
            let set: AccessorySetDefinition =
                serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
            for stage in std::iter::once(&set.progression_stage_of_source)
                .chain(set.variants.iter().map(|v| &v.stage))
            {
                let mut slots = json!({});
                for p in &set.pieces {
                    slots[format!("{:?}", p.slot).to_lowercase()] =
                        json!({"set_id":set.id,"piece_id":p.id,"stage":stage});
                }
                validate(program(
                    &n,
                    Stage("BASE".into()),
                    &[],
                    json!({}),
                    &[&set],
                    slots,
                    &stats,
                ));
            }
            totals[1] += 1;
        }
    }
    assert!(totals[0] >= 57 && totals[1] >= 51, "{totals:?}");
}
#[test]
fn mixed_accessory_pairs_keep_their_own_trigger_and_scope() {
    let stats = load("stats.json");
    let izanami: AccessorySetDefinition = load("content/accessory_set_izanami.json");
    let sakura: AccessorySetDefinition = load("content/accessory_set_sakura.json");
    let sets = [&izanami, &sakura];
    let mut slots = json!({});
    for (set, family) in [
        (&izanami, AttributeFamily::Agility),
        (&sakura, AttributeFamily::Power),
    ] {
        for piece in set.pieces.iter().filter(|p| p.attribute_family == family) {
            slots[format!("{:?}", piece.slot).to_lowercase()] = json!({"set_id":set.id,"piece_id":piece.id,"stage":set.progression_stage_of_source});
        }
    }
    let test = |slots| {
        program(
            &ninja("natsu_dragneel"),
            Stage("BASE".into()),
            &[],
            json!({}),
            &sets,
            slots,
            &stats,
        )
    };
    let p = test(slots.clone());
    assert!(p.rules.iter().any(|r| r.phase == "equipment"
        && r.identity == "status:position_interchange"
        && r.target["side"] == "SELF"));
    assert!(
        p.rules
            .iter()
            .any(|r| r.phase == "hitGear" && r.modifiers.get("final_damage") == Some(&-25.))
    );
    assert!(p.rules.iter().all(|r| !r.key.contains("8 pcs")));
    let key = sakura
        .pieces
        .iter()
        .find(|p| p.attribute_family == AttributeFamily::Power)
        .unwrap()
        .slot;
    slots[format!("{key:?}").to_lowercase()] = Value::Null;
    assert!(
        !test(slots)
            .rules
            .iter()
            .any(|r| r.phase == "hitGear" && r.modifiers.contains_key("final_damage"))
    );
}
