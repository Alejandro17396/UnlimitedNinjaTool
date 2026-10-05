//! M11: Formation evaluation at engine level. Real pack fixtures (Natsu, Nezuko, Shodai, Jigen,
//! Yin-Yang, Iron Will, Senju) cover what the catalogue records; synthetic definitions derived from
//! them cover the selectors and sources the catalogue does not exercise (roles, combat types,
//! identity, `include_self`, ALLY quantity, gear auras, immunities of every origin).
use domain::*;
use engine::equipment_build::BuildSummary;
use engine::formation::*;
use engine::ninja_build::*;
use engine::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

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
fn equipment_json(name: &str) -> Value {
    serde_json::from_str(match name {
        "yin_yang" => include_str!("../../../data/examples/equipment/yin_yang.json"),
        "iron_will" => include_str!("../../../data/examples/equipment/iron_will.json"),
        _ => panic!("unknown equipment {name}"),
    })
    .unwrap()
}
fn accessory_json(name: &str) -> Value {
    serde_json::from_str(match name {
        "senju" => include_str!("../../../data/examples/accessories/senju.json"),
        _ => panic!("unknown accessory {name}"),
    })
    .unwrap()
}
fn equipment_set(value: Value) -> EquipmentSetDefinition {
    let Content::EquipmentSetDefinition(d) = serde_json::from_value(value).unwrap() else {
        panic!("not an equipment set")
    };
    d
}
fn accessory_set(value: Value) -> AccessorySetDefinition {
    let Content::AccessorySetDefinition(d) = serde_json::from_value(value).unwrap() else {
        panic!("not an accessory set")
    };
    d
}
fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap()
}
fn effect(id: &str, target: Value, actions: Value) -> Value {
    json!({
        "id": id, "trigger": "ALWAYS", "resolution_timing": "IMMEDIATE",
        "lifetime": {"type": "WHILE_SOURCE_ACTIVE"}, "target": target, "conditions": [],
        "actions": actions, "calculation_support": "FULL"
    })
}
fn stat(stat: &str, value: f64) -> Value {
    json!({"type": "MODIFY_STAT", "stat_id": stat, "operation": "ADD_PERCENT_POINTS",
        "value": value, "stacking_rule": "ADDITIVE"})
}
fn ally(extra: Value) -> Value {
    let mut target = json!({"side": "ALLY", "selection": "ALL", "include_self": true});
    for (k, v) in extra.as_object().unwrap() {
        target[k] = v.clone();
    }
    target
}
/// A Ninja with the given identity and talent effects, derived from Natsu so everything else is a
/// real definition.
fn synthetic(id: &str, role: &str, combat: &str, effects: Vec<Value>) -> NinjaDefinition {
    let mut v = serde_json::to_value(Content::NinjaDefinition(ninja("natsu"))).unwrap();
    v["id"] = json!(format!("ninja:{id}"));
    v["name"] = json!(id);
    v["role"] = json!(role);
    v["combat_type"] = json!(combat);
    v["talent"]["effects"] = json!(effects);
    v["talent_awakenings"] = json!([]);
    v["skills"] = json!([]);
    v.as_object_mut().unwrap().remove("normal_attack");
    let Content::NinjaDefinition(d) = serde_json::from_value(v).unwrap() else {
        panic!()
    };
    d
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

struct Env {
    equipment: Vec<EquipmentSetDefinition>,
    accessories: Vec<AccessorySetDefinition>,
    stats: StatCatalogue,
}
fn env() -> Env {
    Env {
        equipment: vec![
            equipment_set(equipment_json("yin_yang")),
            equipment_set(equipment_json("iron_will")),
        ],
        accessories: vec![accessory_set(accessory_json("senju"))],
        stats: stats(),
    }
}
/// A copy of Iron Will whose 2-piece bonus is the given effects (4 and 6 are left as recorded).
fn aura_equipment(effects: Vec<Value>) -> EquipmentSetDefinition {
    let mut v = equipment_json("iron_will");
    v["id"] = json!("equipment_set:aura");
    for p in v["pieces"].as_array_mut().unwrap() {
        let id = p["id"].as_str().unwrap().replace("iron_will", "aura");
        p["id"] = json!(id);
    }
    let bonuses = v["set_bonuses"].as_array_mut().unwrap();
    for b in bonuses.iter_mut() {
        if b["required_pieces"] == 2 {
            b["effects"] = json!(effects.clone());
        }
    }
    v["variants"] = json!([]);
    equipment_set(v)
}
fn aura_accessories(effects: Vec<Value>) -> AccessorySetDefinition {
    let mut v = accessory_json("senju");
    v["id"] = json!("accessory_set:aura");
    for p in v["pieces"].as_array_mut().unwrap() {
        let id = p["id"].as_str().unwrap().replace("senju", "aura");
        p["id"] = json!(id);
    }
    for b in v["pair_bonuses"].as_array_mut().unwrap() {
        if b["category"] == "FORCE" {
            b["effects"] = json!(effects.clone());
        }
    }
    accessory_set(v)
}

struct Member {
    id: u64,
    ninja: NinjaDefinition,
    profile: ProfileNinja,
    equipment: Option<ManualEquipmentLoadout>,
    accessories: Option<ManualAccessoryLoadout>,
}
fn member(id: u64, ninja: &NinjaDefinition, nature: Nature, stage: &str) -> Member {
    Member {
        id,
        ninja: ninja.clone(),
        profile: profile(ninja, nature, stage),
        equipment: None,
        accessories: None,
    }
}
impl Member {
    fn gear(mut self, equipment: ManualEquipmentLoadout) -> Self {
        self.equipment = Some(equipment);
        self
    }
    fn acc(mut self, accessories: ManualAccessoryLoadout) -> Self {
        self.accessories = Some(accessories);
        self
    }
}
fn run(env: &Env, members: &[Member]) -> Result<FormationEvaluation, EvaluationError> {
    let equipment_sets: Vec<_> = env.equipment.iter().collect();
    let accessory_sets: Vec<_> = env.accessories.iter().collect();
    let inputs: Vec<_> = members
        .iter()
        .map(|m| FormationMemberInput {
            member_id: FormationMemberId(m.id),
            ninja: &m.ninja,
            profile: &m.profile,
            equipment: m.equipment.as_ref(),
            accessories: m.accessories.as_ref(),
        })
        .collect();
    evaluate_formation(&FormationInput {
        members: &inputs,
        equipment_sets: &equipment_sets,
        accessory_sets: &accessory_sets,
        stats: &env.stats,
    })
}
fn member_of(eval: &FormationEvaluation, id: u64) -> &MemberEvaluation {
    eval.members
        .iter()
        .find(|m| m.member_id.0 == id)
        .expect("member")
}
/// The contributions a member receives.
fn received(eval: &FormationEvaluation, id: u64) -> Vec<&FormationContribution> {
    member_of(eval, id)
        .received
        .iter()
        .map(|&i| &eval.ledger[i])
        .collect()
}
/// What `recipient` receives from one effect (identified by its id, so piece stats and other
/// effects of the same stat never interfere).
fn by_effect<'a>(
    eval: &'a FormationEvaluation,
    recipient: u64,
    effect_id: &str,
) -> Vec<&'a FormationContribution> {
    received(eval, recipient)
        .into_iter()
        .filter(|c| {
            c.entry
                .source_effect_id
                .as_ref()
                .is_some_and(|e| e.0 == effect_id)
        })
        .collect()
}
fn effect_value(eval: &FormationEvaluation, recipient: u64, effect_id: &str) -> f64 {
    by_effect(eval, recipient, effect_id)
        .iter()
        .map(|c| c.entry.value)
        .sum()
}
fn from(eval: &FormationEvaluation, id: u64, source: u64, stat: &str) -> f64 {
    received(eval, id)
        .iter()
        .filter(|c| c.source_member_id.0 == source && c.entry.stat_id.0 == stat)
        .map(|c| c.entry.value)
        .sum()
}
fn pending_reasons(eval: &FormationEvaluation, effect_id: &str) -> Vec<String> {
    eval.conditional
        .iter()
        .find(|c| c.effect.id.0 == effect_id)
        .map(|c| c.reasons.clone())
        .unwrap_or_default()
}
const ATTACK: &str = "stat:attack";

// ---- Composition.

fn entry(id: u64, character: &str, role: Option<NinjaRole>) -> CompositionEntry {
    CompositionEntry {
        member_id: FormationMemberId(id),
        character_id: character.into(),
        role,
    }
}
#[test]
fn capacities_are_exact_and_the_main_takes_no_place_from_them() {
    use NinjaRole::*;
    // Three Support, two Assaulter, one Vanguard are each allowed on their own.
    let ok = |roles: &[NinjaRole]| {
        let entries: Vec<_> = roles
            .iter()
            .enumerate()
            .map(|(i, r)| entry(i as u64 + 1, &format!("ninja:n{i}"), Some(*r)))
            .collect();
        check_composition(&entries)
    };
    assert!(ok(&[]).is_empty(), "the empty workspace is valid");
    assert!(ok(&[Support, Support, Support, Assaulter]).is_empty());
    assert!(ok(&[Support, Assaulter, Assaulter, Vanguard]).is_empty());
    assert!(ok(&[Support, Support, Vanguard]).is_empty());
    assert!(matches!(
        ok(&[Support, Support, Support, Support])[..],
        [CompositionProblem::RoleCapacityExceeded {
            role: Support,
            count: 4,
            capacity: 3,
            ..
        }]
    ));
    assert!(matches!(
        ok(&[Assaulter, Assaulter, Assaulter])[..],
        [CompositionProblem::RoleCapacityExceeded {
            role: Assaulter,
            count: 3,
            capacity: 2,
            ..
        }]
    ));
    assert!(matches!(
        ok(&[Vanguard, Vanguard])[..],
        [CompositionProblem::RoleCapacityExceeded {
            role: Vanguard,
            count: 2,
            capacity: 1,
            ..
        }]
    ));
    // Five members is too many even when every role fits.
    let five = ok(&[Support, Support, Assaulter, Assaulter, Vanguard]);
    assert!(five.iter().any(|p| matches!(
        p,
        CompositionProblem::TooManyMembers {
            count: 5,
            capacity: 4
        }
    )));
}
#[test]
fn a_character_appears_once_but_different_definitions_coexist() {
    let same = check_composition(&[
        entry(1, "ninja:kakashi_kamui", Some(NinjaRole::Support)),
        entry(2, "ninja:kakashi_kamui", Some(NinjaRole::Support)),
    ]);
    assert!(matches!(
        &same[..],
        [CompositionProblem::DuplicateCharacter { member_ids, .. }] if member_ids.len() == 2
    ));
    // Variants of one character are different definitions with different ids: nothing relates them.
    let variants = check_composition(&[
        entry(1, "ninja:kakashi", Some(NinjaRole::Support)),
        entry(2, "ninja:kakashi_kamui", Some(NinjaRole::Support)),
    ]);
    assert!(variants.is_empty());
}
#[test]
fn member_identities_are_unique_and_an_unknown_ninja_has_no_role() {
    let duplicated = check_composition(&[
        entry(7, "ninja:a", Some(NinjaRole::Support)),
        entry(7, "ninja:b", Some(NinjaRole::Support)),
    ]);
    assert!(matches!(
        &duplicated[..],
        [CompositionProblem::DuplicateMemberId { member_id }] if member_id.0 == 7
    ));
    // An unknown Ninja is reported and never counted: four unknown Ninjas break no capacity.
    let unknown: Vec<_> = (1..=3)
        .map(|i| entry(i, &format!("ninja:ghost{i}"), None))
        .collect();
    let problems = check_composition(&unknown);
    assert_eq!(problems.len(), 3);
    assert!(
        problems
            .iter()
            .all(|p| matches!(p, CompositionProblem::UnknownNinja { .. }))
    );
}
#[test]
fn evaluation_refuses_a_formation_that_breaks_the_composition() {
    let env = env();
    let natsu = ninja("natsu");
    let twice = [
        member(1, &natsu, Nature::Fire, "BASE"),
        member(2, &natsu, Nature::Water, "AW2"),
    ];
    assert!(run(&env, &twice).is_err(), "the same character twice");
    let four_support: Vec<_> = (1..=4)
        .map(|i| {
            member(
                i,
                &synthetic(&format!("s{i}"), "SUPPORT", "GENJUTSU", vec![]),
                Nature::None,
                "BASE",
            )
        })
        .collect();
    assert!(run(&env, &four_support).is_err(), "four Support");
}

// ---- Equivalence with the single-Ninja build.

type Key = (
    String,
    Operation,
    u64,
    Option<String>,
    Option<CapPolicy>,
    Option<String>,
    Option<String>,
    String,
);
fn key(e: &LedgerEntry) -> Key {
    (
        e.stat_id.0.clone(),
        e.operation,
        e.value.to_bits(),
        e.stacking_rule.clone(),
        e.cap_policy,
        e.source_effect_id.as_ref().map(|x| x.0.clone()),
        e.source_piece_id.as_ref().map(|x| x.0.clone()),
        e.source_id.0.clone(),
    )
}
#[test]
fn a_formation_of_one_member_equals_the_ninja_build() {
    let env = env();
    let natsu = ninja("natsu");
    let gear = equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS);
    let acc = accessories("senju", "UNSPECIFIED", &ACCESSORY_SLOTS);
    let profile = profile(&natsu, Nature::Fire, "AW2");
    let equipment_sets: Vec<_> = env.equipment.iter().collect();
    let accessory_sets: Vec<_> = env.accessories.iter().collect();
    let single = evaluate_ninja_build(&NinjaBuildInput {
        ninja: &natsu,
        profile: &profile,
        equipment: Some(&gear),
        accessories: Some(&acc),
        equipment_sets: &equipment_sets,
        accessory_sets: &accessory_sets,
        stats: &env.stats,
    })
    .unwrap();
    let formation = run(
        &env,
        &[member(1, &natsu, Nature::Fire, "AW2")
            .gear(gear.clone())
            .acc(acc.clone())],
    )
    .unwrap();
    let m = member_of(&formation, 1);

    let single_keys: Vec<_> = single.ledger.iter().map(|c| key(&c.entry)).collect();
    let formation_keys: Vec<_> = received(&formation, 1)
        .iter()
        .map(|c| key(&c.entry))
        .collect();
    assert_eq!(
        single_keys, formation_keys,
        "same contributions, same order"
    );
    // The technical origin is the builders' own.
    let origins = |sources: Vec<&ContributionSource>| -> Vec<String> {
        sources.iter().map(|s| format!("{s:?}")).collect()
    };
    assert_eq!(
        origins(single.ledger.iter().map(|c| &c.source).collect()),
        origins(received(&formation, 1).iter().map(|c| &c.source).collect())
    );
    let shape = |r: &BuildSummary| {
        (
            r.stat_id.0.clone(),
            r.operation,
            r.value.to_bits(),
            r.stacking_rule.clone(),
            r.cap_policy,
            r.ledger_indices.len(),
        )
    };
    assert_eq!(
        single.summary.iter().map(shape).collect::<Vec<_>>(),
        m.summary
            .iter()
            .map(|r| shape(&r.summary))
            .collect::<Vec<_>>()
    );
    // Everything of a single member is its own.
    assert!(
        m.summary
            .iter()
            .all(|r| r.groups.iter().all(|g| g.own && g.source_member_id.0 == 1))
    );
    assert_eq!(single.issues.len(), m.issues.len());
    assert_eq!(
        single.immunities.len(),
        eval_immunities(&formation, 1).len()
    );
}
fn eval_immunities(eval: &FormationEvaluation, id: u64) -> Vec<&FormationImmunity> {
    member_of(eval, id)
        .received_immunities
        .iter()
        .map(|&i| &eval.immunities[i])
        .collect()
}

// ---- Targeting: SELF, ALLY, include_self and the selectors.

#[test]
fn an_ally_aura_reaches_the_allies_its_nature_selector_chooses() {
    let env = env();
    let (natsu, shodai) = (ninja("natsu"), ninja("shodai"));
    // Natsu AW1 selects EARTH, FIRE and THUNDER allies (itself included).
    let formation = |shodai_nature, natsu_nature| {
        run(
            &env,
            &[
                member(1, &natsu, natsu_nature, "AW1"),
                member(2, &shodai, shodai_nature, "BASE"),
            ],
        )
        .unwrap()
    };
    const ELEMENT: &str = "effect:natsu:aw1:element_allies";
    const CORE: &str = "effect:natsu:allies_core";
    let fire = formation(Nature::Fire, Nature::Water);
    assert_eq!(from(&fire, 2, 1, "stat:final_damage"), 25.0);
    assert!(effect_value(&fire, 2, ELEMENT) > 0.0);
    // Natsu's own Nature is WATER: the selector does not choose it, the unconditional aura does.
    assert_eq!(effect_value(&fire, 1, ELEMENT), 0.0);
    assert!(effect_value(&fire, 1, CORE) > 0.0);
    // The recipient stops matching when its Nature changes: the contribution disappears.
    let water = formation(Nature::Water, Nature::Water);
    assert_eq!(effect_value(&water, 2, ELEMENT), 0.0);
    assert!(effect_value(&water, 2, CORE) > 0.0);
    // Natsu's own Nature decides whether it receives its own aura.
    let own = formation(Nature::Water, Nature::Fire);
    assert!(effect_value(&own, 1, ELEMENT) > 0.0);
}
#[test]
fn include_self_decides_whether_the_source_is_a_recipient() {
    let env = env();
    let target = |include_self| {
        let mut t = ally(json!({}));
        t["include_self"] = json!(include_self);
        t
    };
    let aura = |include_self| {
        synthetic(
            "aura",
            "SUPPORT",
            "GENJUTSU",
            vec![effect(
                "effect:aura",
                target(include_self),
                json!([stat(ATTACK, 20.0)]),
            )],
        )
    };
    let other = synthetic("other", "ASSAULTER", "TAIJUTSU", vec![]);
    let with = run(
        &env,
        &[
            member(1, &aura(true), Nature::None, "BASE"),
            member(2, &other, Nature::None, "BASE"),
        ],
    )
    .unwrap();
    assert_eq!(from(&with, 1, 1, ATTACK), 20.0);
    assert_eq!(from(&with, 2, 1, ATTACK), 20.0);
    let without = run(
        &env,
        &[
            member(1, &aura(false), Nature::None, "BASE"),
            member(2, &other, Nature::None, "BASE"),
        ],
    )
    .unwrap();
    assert_eq!(
        from(&without, 1, 1, ATTACK),
        0.0,
        "the source is not its own ally"
    );
    assert_eq!(from(&without, 2, 1, ATTACK), 20.0);
}
#[test]
fn role_combat_type_identity_and_combined_selectors() {
    let env = env();
    let support = synthetic(
        "giver",
        "SUPPORT",
        "GENJUTSU",
        vec![
            effect(
                "effect:by_role",
                ally(json!({"roles": ["ASSAULTER"]})),
                json!([stat("stat:force", 1.0)]),
            ),
            effect(
                "effect:by_combat",
                ally(json!({"combat_types": ["TAIJUTSU"]})),
                json!([stat("stat:chakra", 2.0)]),
            ),
            effect(
                "effect:by_identity",
                ally(json!({"character_ids": ["ninja:vanguard"]})),
                json!([stat("stat:agility", 3.0)]),
            ),
            effect(
                "effect:combined",
                ally(
                    json!({"roles": ["VANGUARD"], "natures": ["FIRE"], "combat_types": ["NINJUTSU"]}),
                ),
                json!([stat("stat:power", 4.0)]),
            ),
        ],
    );
    let assaulter = synthetic("assaulter", "ASSAULTER", "TAIJUTSU", vec![]);
    let vanguard = synthetic("vanguard", "VANGUARD", "NINJUTSU", vec![]);
    let eval = run(
        &env,
        &[
            member(1, &support, Nature::None, "BASE"),
            member(2, &assaulter, Nature::Fire, "BASE"),
            member(3, &vanguard, Nature::Fire, "BASE"),
        ],
    )
    .unwrap();
    assert_eq!(from(&eval, 2, 1, "stat:force"), 1.0);
    assert_eq!(from(&eval, 3, 1, "stat:force"), 0.0);
    assert_eq!(from(&eval, 2, 1, "stat:chakra"), 2.0);
    assert_eq!(from(&eval, 3, 1, "stat:chakra"), 0.0);
    assert_eq!(from(&eval, 3, 1, "stat:agility"), 3.0);
    assert_eq!(from(&eval, 2, 1, "stat:agility"), 0.0);
    // All the filters of one selector must hold together.
    assert_eq!(from(&eval, 3, 1, "stat:power"), 4.0);
    assert_eq!(from(&eval, 2, 1, "stat:power"), 0.0);
    assert_eq!(from(&eval, 1, 1, "stat:power"), 0.0);
    // The same Ninja with another Nature stops matching the combined selector.
    let water = run(
        &env,
        &[
            member(1, &support, Nature::None, "BASE"),
            member(3, &vanguard, Nature::Water, "BASE"),
        ],
    )
    .unwrap();
    assert_eq!(from(&water, 3, 1, "stat:power"), 0.0);
    assert_eq!(from(&water, 3, 1, "stat:agility"), 3.0);
}
#[test]
fn a_selector_without_compatible_recipients_keeps_the_effect_and_says_so() {
    let env = env();
    let giver = synthetic(
        "giver",
        "SUPPORT",
        "GENJUTSU",
        vec![effect(
            "effect:nobody",
            ally(json!({"roles": ["VANGUARD"]})),
            json!([stat(ATTACK, 10.0)]),
        )],
    );
    let eval = run(&env, &[member(1, &giver, Nature::None, "BASE")]).unwrap();
    assert!(eval.ledger.is_empty());
    assert_eq!(pending_reasons(&eval, "effect:nobody"), vec!["NO_TARGETS"]);
}
#[test]
fn ally_quantity_stays_pending_unless_it_covers_every_ally_that_could_exist() {
    let env = env();
    let quantity = |n: u64, include_self: bool| {
        let mut t = ally(json!({}));
        t["quantity"] = json!(n);
        t["include_self"] = json!(include_self);
        synthetic(
            "picker",
            "SUPPORT",
            "GENJUTSU",
            vec![effect("effect:pick", t, json!([stat(ATTACK, 10.0)]))],
        )
    };
    let other = synthetic("other", "ASSAULTER", "TAIJUTSU", vec![]);
    let formation = |ninja: &NinjaDefinition| {
        run(
            &env,
            &[
                member(1, ninja, Nature::None, "BASE"),
                member(2, &other, Nature::None, "BASE"),
            ],
        )
        .unwrap()
    };
    // One selected ally with exactly one modeled candidate would be universal for the modeled
    // actors, but the Main and empty positions are allies too: pending.
    for (n, include_self) in [(1, true), (2, true), (3, true), (4, true), (3, false)] {
        let eval = formation(&quantity(n, include_self));
        assert!(
            eval.ledger.is_empty(),
            "quantity {n} include_self {include_self}"
        );
        assert_eq!(
            pending_reasons(&eval, "effect:pick"),
            vec!["QUANTITY_SELECTION"]
        );
    }
    // Only a quantity that covers the whole pool of allies is certified: the Main and four
    // positions (five), or four when the source is not its own ally.
    for (n, include_self) in [(5, true), (4, false), (9, true)] {
        let eval = formation(&quantity(n, include_self));
        assert!(
            !eval.ledger.is_empty(),
            "quantity {n} include_self {include_self}"
        );
        assert!(eval.conditional.is_empty());
    }
    // The single-Ninja build keeps its own rule: a selection that covers the only actor applies.
    let single = evaluate_ninja(
        &quantity(1, true),
        &profile(&quantity(1, true), Nature::None, "BASE"),
        &env.stats,
    )
    .unwrap();
    assert_eq!(single.ledger.len(), 1);
}
#[test]
fn ranking_random_chance_trigger_and_enemy_effects_stay_pending_with_their_reasons() {
    let env = env();
    let nezuko = ninja("nezuko");
    let shodai = ninja("shodai");
    let eval = run(
        &env,
        &[
            member(1, &nezuko, Nature::Water, "AW1"),
            member(2, &shodai, Nature::Fire, "BASE"),
        ],
    )
    .unwrap();
    assert_eq!(
        pending_reasons(&eval, "effect:nezuko:highest_damage"),
        vec!["RANKING_SELECTOR"]
    );
    assert_eq!(
        pending_reasons(&eval, "effect:nezuko:enemy_attack_down"),
        vec!["ENEMY_CONTEXT_REQUIRED"]
    );
    assert!(
        pending_reasons(&eval, "effect:nezuko:aw1:heal").contains(&"SCENARIO_TRIGGER".to_owned())
    );
    // A pending effect of an ally that targets allies is referenced by the members its selector
    // could choose, without saying they receive it.
    let shodai_member = member_of(&eval, 2);
    let aimed_at_shodai: Vec<_> = shodai_member
        .ally_conditional
        .iter()
        .map(|&i| eval.conditional[i].effect.id.0.as_str())
        .collect();
    assert!(aimed_at_shodai.contains(&"effect:nezuko:highest_damage"));
    assert!(!aimed_at_shodai.iter().any(|id| id.contains("enemy")));
    // Nothing pending is double counted: the registry holds each effect once.
    let mut ids: Vec<_> = eval
        .conditional
        .iter()
        .map(|c| (c.source_member_id, c.effect.id.0.clone()))
        .collect();
    let before = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(before, ids.len());
    // The skills and the Normal Attack are recorded, never executed.
    assert!(!eval.ledger.iter().any(|c| {
        c.entry
            .source_effect_id
            .as_ref()
            .is_some_and(|e| e.0.contains(":skill:"))
    }));
}

// ---- Awakening.

#[test]
fn awakening_add_replace_and_remove_change_what_allies_receive() {
    let env = env();
    let (natsu, shodai) = (ninja("natsu"), ninja("shodai"));
    let at = |stage: &str| {
        run(
            &env,
            &[
                member(1, &natsu, Nature::Fire, stage),
                member(2, &shodai, Nature::Fire, "BASE"),
            ],
        )
        .unwrap()
    };
    // BASE: no awakening group at all.
    let base = at("BASE");
    assert_eq!(from(&base, 2, 1, "stat:final_damage"), 0.0);
    // AW1 adds the group; AW2 replaces it.
    let aw1 = at("AW1");
    assert_eq!(from(&aw1, 2, 1, "stat:final_damage"), 25.0);
    assert_eq!(from(&aw1, 2, 1, "stat:final_damage_reduction"), 0.0);
    let aw2 = at("AW2");
    assert_eq!(from(&aw2, 2, 1, "stat:final_damage"), 0.0);
    assert_eq!(from(&aw2, 2, 1, "stat:final_damage_reduction"), 25.0);
    // The provenance keeps the awakening that defined the group in force.
    let origin = received(&aw2, 2)
        .iter()
        .find(|c| c.entry.stat_id.0 == "stat:final_damage_reduction")
        .map(|c| c.source.clone())
        .unwrap();
    assert!(matches!(
        origin,
        ContributionSource::Ninja(NinjaProvenance { ability: NinjaAbility::TalentAwakening { ref stage, .. }, .. }) if stage.0 == "AW2"
    ));
    // REMOVE: a synthetic awakening that adds a group at AW1 and removes it at AW2.
    let mut v = serde_json::to_value(Content::NinjaDefinition(synthetic(
        "remover",
        "SUPPORT",
        "GENJUTSU",
        vec![],
    )))
    .unwrap();
    v["talent_awakenings"] = json!([
        {"stage": "AW1", "operations": [{"type": "ADD_EFFECT_GROUP", "group_id": "group:g",
            "effects": [effect("effect:g", ally(json!({})), json!([stat(ATTACK, 7.0)]))]}]},
        {"stage": "AW2", "operations": [{"type": "REMOVE_EFFECT_GROUP", "group_id": "group:g"}]}
    ]);
    let Content::NinjaDefinition(remover) = serde_json::from_value(v).unwrap() else {
        panic!()
    };
    let with = |stage: &str| {
        run(
            &env,
            &[
                member(1, &remover, Nature::None, stage),
                member(2, &shodai, Nature::None, "BASE"),
            ],
        )
        .unwrap()
    };
    assert_eq!(from(&with("AW1"), 2, 1, ATTACK), 7.0);
    assert_eq!(from(&with("AW2"), 2, 1, ATTACK), 0.0);
}
#[test]
fn an_unavailable_awakening_is_an_issue_and_the_member_still_receives_from_its_allies() {
    let env = env();
    let (natsu, shodai) = (ninja("natsu"), ninja("shodai"));
    let eval = run(
        &env,
        &[
            member(1, &natsu, Nature::Fire, "AW9"),
            member(2, &shodai, Nature::Fire, "BASE"),
        ],
    );
    // An awakening the Ninja does not have cannot even be parsed as a stage rank: the member is
    // reported, not coerced to BASE.
    let eval = eval.unwrap();
    let natsu_member = member_of(&eval, 1);
    assert!(natsu_member.ninja.is_none());
    assert!(matches!(
        natsu_member.issues[..],
        [BuildIssue::AwakeningUnavailable { .. }]
    ));
    assert_eq!(
        from(&eval, 2, 1, "stat:speed"),
        0.0,
        "an unevaluated Ninja gives nothing"
    );
}

// ---- Gear with the Formation as context.

#[test]
fn an_equipment_aura_reaches_every_ally_with_its_own_provenance() {
    let mut env = env();
    env.equipment.push(aura_equipment(vec![effect(
        "effect:aura_gear",
        ally(json!({})),
        json!([stat(ATTACK, 10.0)]),
    )]));
    let (natsu, shodai) = (ninja("natsu"), ninja("shodai"));
    let two = equipment("aura", "BASE", "scroll", &["armor", "boots"]);
    let eval = run(
        &env,
        &[
            member(1, &natsu, Nature::None, "BASE").gear(two.clone()),
            member(2, &shodai, Nature::None, "BASE"),
        ],
    )
    .unwrap();
    // The wearer's bonus reaches the ally who wears nothing.
    assert_eq!(effect_value(&eval, 2, "effect:aura_gear"), 10.0);
    assert_eq!(effect_value(&eval, 1, "effect:aura_gear"), 10.0);
    let c = by_effect(&eval, 2, "effect:aura_gear")[0];
    assert_eq!(c.source_member_id.0, 1);
    assert_eq!(c.recipient_member_id.0, 2);
    assert_eq!(
        c.entry.source_actor_id,
        formation_actor_id(FormationMemberId(1))
    );
    assert_eq!(c.entry.actor_id, formation_actor_id(FormationMemberId(2)));
    let ContributionSource::Equipment(source) = &c.source else {
        panic!("equipment origin")
    };
    assert_eq!(source.set_id.0, "equipment_set:aura");
    assert_eq!(source.threshold, Some(2));
    assert_eq!(source.stage.0, "BASE");
    assert!(source.piece_id.is_none());
    assert_eq!(
        c.entry.source_effect_id.as_ref().unwrap().0,
        "effect:aura_gear"
    );
    // The single-Ninja build of the same wearer keeps its own, narrower, behavior.
    let equipment_sets: Vec<_> = env.equipment.iter().collect();
    let accessory_sets: Vec<_> = env.accessories.iter().collect();
    let profile = profile(&natsu, Nature::None, "BASE");
    let single = evaluate_ninja_build(&NinjaBuildInput {
        ninja: &natsu,
        profile: &profile,
        equipment: Some(&two),
        accessories: None,
        equipment_sets: &equipment_sets,
        accessory_sets: &accessory_sets,
        stats: &env.stats,
    })
    .unwrap();
    assert_eq!(
        single
            .ledger
            .iter()
            .filter(|c| c
                .entry
                .source_effect_id
                .as_ref()
                .is_some_and(|e| e.0 == "effect:aura_gear"))
            .count(),
        1,
        "alone, the wearer only sees itself"
    );
}
#[test]
fn the_same_set_on_two_members_never_collides() {
    let mut env = env();
    env.equipment.push(aura_equipment(vec![effect(
        "effect:aura_gear",
        ally(json!({})),
        json!([stat(ATTACK, 10.0)]),
    )]));
    let (natsu, shodai) = (ninja("natsu"), ninja("shodai"));
    let two = equipment("aura", "BASE", "scroll", &["armor", "boots"]);
    let eval = run(
        &env,
        &[
            member(1, &natsu, Nature::None, "BASE").gear(two.clone()),
            member(2, &shodai, Nature::None, "BASE").gear(two),
        ],
    )
    .unwrap();
    // Each wearer's bonus reaches both members: four contributions, two per recipient, each from
    // a different source member although set and effect are the same.
    for recipient in [1, 2] {
        let rows = by_effect(&eval, recipient, "effect:aura_gear");
        assert_eq!(rows.len(), 2);
        let sources: Vec<_> = rows.iter().map(|c| c.source_member_id.0).collect();
        assert_eq!(sources, vec![1, 2]);
        let m = member_of(&eval, recipient);
        // One summary row per stat and operation holds Natsu's own Ninja effect (30) and the two
        // auras (10 each); its groups split it by source, own first, then by member position.
        let row = m
            .summary
            .iter()
            .find(|r| {
                r.summary.stat_id.0 == ATTACK && r.summary.operation == Operation::AddPercentPoints
            })
            .unwrap();
        assert_eq!(row.summary.value, 50.0);
        let groups: Vec<_> = row
            .groups
            .iter()
            .map(|g| (g.source_member_id.0, g.own, g.origin, g.value))
            .collect();
        let expected = if recipient == 1 {
            vec![
                (1, true, ContributionOrigin::Ninja, 30.0),
                (1, true, ContributionOrigin::Equipment, 10.0),
                (2, false, ContributionOrigin::Equipment, 10.0),
            ]
        } else {
            vec![
                (2, true, ContributionOrigin::Equipment, 10.0),
                (1, false, ContributionOrigin::Ninja, 30.0),
                (1, false, ContributionOrigin::Equipment, 10.0),
            ]
        };
        assert_eq!(groups, expected);
    }
}
#[test]
fn a_gear_effect_selects_recipients_by_nature_and_stops_when_the_nature_changes() {
    let mut env = env();
    env.equipment.push(aura_equipment(vec![effect(
        "effect:fire_gear",
        ally(json!({"natures": ["FIRE"]})),
        json!([stat(ATTACK, 15.0)]),
    )]));
    let (natsu, shodai) = (ninja("natsu"), ninja("shodai"));
    let two = equipment("aura", "BASE", "scroll", &["armor", "boots"]);
    let with = |nature| {
        run(
            &env,
            &[
                member(1, &natsu, Nature::Water, "BASE").gear(two.clone()),
                member(2, &shodai, nature, "BASE"),
            ],
        )
        .unwrap()
    };
    assert_eq!(
        effect_value(&with(Nature::Fire), 2, "effect:fire_gear"),
        15.0
    );
    assert_eq!(
        effect_value(&with(Nature::Earth), 2, "effect:fire_gear"),
        0.0
    );
}
#[test]
fn gear_effects_that_need_an_enemy_context_or_a_selection_stay_pending() {
    let mut env = env();
    let mut picker = ally(json!({}));
    picker["quantity"] = json!(1);
    env.equipment.push(aura_equipment(vec![
        effect(
            "effect:gear_enemy",
            json!({"side": "ENEMY", "selection": "ALL"}),
            json!([stat(ATTACK, -5.0)]),
        ),
        effect("effect:gear_pick", picker, json!([stat(ATTACK, 5.0)])),
    ]));
    let natsu = ninja("natsu");
    let two = equipment("aura", "BASE", "scroll", &["armor", "boots"]);
    let eval = run(&env, &[member(1, &natsu, Nature::None, "BASE").gear(two)]).unwrap();
    assert_eq!(
        pending_reasons(&eval, "effect:gear_enemy"),
        vec!["ENEMY_CONTEXT_REQUIRED"]
    );
    assert_eq!(
        pending_reasons(&eval, "effect:gear_pick"),
        vec!["QUANTITY_SELECTION"]
    );
    let gear: Vec<_> = eval
        .conditional
        .iter()
        .filter(|c| c.effect.id.0.starts_with("effect:gear_"))
        .map(|c| origin_of(&c.source))
        .collect();
    assert_eq!(gear, vec![ContributionOrigin::Equipment; 2]);
}
#[test]
fn an_accessory_pair_aura_reaches_allies_and_keeps_its_pair_provenance() {
    let mut env = env();
    env.accessories.push(aura_accessories(vec![effect(
        "effect:aura_pair",
        ally(json!({})),
        json!([stat(ATTACK, 12.0)]),
    )]));
    let (natsu, shodai) = (ninja("natsu"), ninja("shodai"));
    let eval = run(
        &env,
        &[
            member(1, &natsu, Nature::None, "BASE").acc(accessories(
                "aura",
                "UNSPECIFIED",
                &["headband", "necklace"],
            )),
            member(2, &shodai, Nature::None, "BASE"),
        ],
    )
    .unwrap();
    assert_eq!(effect_value(&eval, 2, "effect:aura_pair"), 12.0);
    let c = by_effect(&eval, 2, "effect:aura_pair")[0];
    let ContributionSource::Accessory(source) = &c.source else {
        panic!("accessory origin")
    };
    assert_eq!(source.set_id.0, "accessory_set:aura");
    assert_eq!(source.pair, Some(AttributeFamily::Force));
    assert_eq!(c.source_member_id.0, 1);
    assert_eq!(c.recipient_member_id.0, 2);
}
#[test]
fn an_incompatible_weapon_is_an_issue_and_the_build_is_still_evaluated() {
    let env = env();
    let natsu = ninja("natsu");
    let eval = run(
        &env,
        &[member(1, &natsu, Nature::None, "BASE").gear(equipment(
            "yin_yang",
            "R2",
            "kunai",
            &["weapon", "armor"],
        ))],
    )
    .unwrap();
    let m = member_of(&eval, 1);
    assert!(matches!(m.issues[..], [BuildIssue::IncompatibleWeapon(_)]));
    assert!(m.equipment.is_some(), "the loadout is kept and evaluated");
}

// ---- Distribution, summaries and provenance.

#[test]
fn summaries_are_per_recipient_and_never_mix_operations_stacking_or_caps() {
    let env = env();
    let (natsu, shodai) = (ninja("natsu"), ninja("shodai"));
    let eval = run(
        &env,
        &[
            member(1, &natsu, Nature::Fire, "AW1")
                .gear(equipment(
                    "iron_will",
                    "BASE",
                    "scroll",
                    &["armor", "boots"],
                ))
                .acc(accessories(
                    "senju",
                    "UNSPECIFIED",
                    &["headband", "necklace"],
                )),
            member(2, &shodai, Nature::Fire, "BASE").gear(equipment(
                "iron_will",
                "BASE",
                "kunai",
                &["armor", "boots"],
            )),
        ],
    )
    .unwrap();
    for m in &eval.members {
        let entries: Vec<_> = m.received.iter().map(|&i| &eval.ledger[i]).collect();
        // Everything a member receives is addressed to it.
        assert!(entries.iter().all(|c| c.recipient_member_id == m.member_id));
        assert!(entries.iter().all(|c| c.entry.actor_id == m.actor.actor_id));
        for row in &m.summary {
            let s = &row.summary;
            let parts: Vec<_> = s.ledger_indices.iter().map(|&i| entries[i]).collect();
            // One row is one stat, operation, stacking rule and cap.
            assert!(parts.iter().all(|c| c.entry.stat_id == s.stat_id
                && c.entry.operation == s.operation
                && c.entry.stacking_rule == s.stacking_rule
                && c.entry.cap_policy == s.cap_policy));
            // The groups partition the row exactly and add up to it.
            let mut indices: Vec<_> = row
                .groups
                .iter()
                .flat_map(|g| g.ledger_indices.clone())
                .collect();
            indices.sort();
            let mut expected = s.ledger_indices.clone();
            expected.sort();
            assert_eq!(indices, expected);
            let total: f64 = row.groups.iter().map(|g| g.value).sum();
            assert!((total - s.value).abs() < 1e-9);
        }
        // A flat and a percentage contribution to the same stat are different rows.
        let ops: Vec<_> = m
            .summary
            .iter()
            .filter(|r| r.summary.stat_id.0 == "stat:agility" && r.summary.cap_policy.is_none())
            .map(|r| r.summary.operation)
            .collect();
        let unique: std::collections::BTreeSet<_> = ops.iter().collect();
        assert_eq!(
            ops.len(),
            unique.len(),
            "one row per operation, so flat and percentage never merge"
        );
    }
    // The pair's `CAN_EXCEED_CAP` percentage never joins a plain one: cap policy is a row key.
    let natsu_rows: Vec<_> = member_of(&eval, 1)
        .summary
        .iter()
        .filter(|r| r.summary.stat_id.0 == "stat:block_rate")
        .map(|r| r.summary.cap_policy)
        .collect();
    assert_eq!(natsu_rows, vec![Some(CapPolicy::CanExceedCap)]);
    // Recipients stay apart: Shodai never sees Natsu's own gear.
    let from_natsu_gear = received(&eval, 2)
        .iter()
        .filter(|c| {
            c.source_member_id.0 == 1 && matches!(c.source, ContributionSource::Equipment(_))
        })
        .count();
    assert_eq!(from_natsu_gear, 0);
}
#[test]
fn immunities_of_every_origin_name_their_source_and_recipient() {
    let mut env = env();
    let immunity = |id: &str, mechanic: &str| {
        effect(
            id,
            ally(json!({})),
            json!([{"type": "ADD_IMMUNITY", "mechanic_id": mechanic}]),
        )
    };
    env.equipment.push(aura_equipment(vec![immunity(
        "effect:gear_immunity",
        "mechanic:gear_shield",
    )]));
    env.accessories.push(aura_accessories(vec![immunity(
        "effect:acc_immunity",
        "mechanic:acc_shield",
    )]));
    let giver = synthetic(
        "giver",
        "SUPPORT",
        "GENJUTSU",
        vec![immunity("effect:ninja_immunity", "mechanic:ninja_shield")],
    );
    let shodai = ninja("shodai");
    let eval = run(
        &env,
        &[
            member(1, &giver, Nature::None, "BASE")
                .gear(equipment("aura", "BASE", "scroll", &["armor", "boots"]))
                .acc(accessories(
                    "aura",
                    "UNSPECIFIED",
                    &["headband", "necklace"],
                )),
            member(2, &shodai, Nature::None, "BASE"),
        ],
    )
    .unwrap();
    let of = |id| -> Vec<(u64, u64, ContributionOrigin, String)> {
        eval_immunities(&eval, id)
            .iter()
            .filter(|i| i.source_member_id.0 == 1)
            .map(|i| {
                (
                    i.source_member_id.0,
                    i.recipient_member_id.0,
                    origin_of(&i.source),
                    i.mechanic_id.clone(),
                )
            })
            .collect()
    };
    let expected = |recipient| {
        vec![
            (
                1,
                recipient,
                ContributionOrigin::Ninja,
                "mechanic:ninja_shield".to_owned(),
            ),
            (
                1,
                recipient,
                ContributionOrigin::Equipment,
                "mechanic:gear_shield".to_owned(),
            ),
            (
                1,
                recipient,
                ContributionOrigin::Accessory,
                "mechanic:acc_shield".to_owned(),
            ),
        ]
    };
    assert_eq!(of(1), expected(1));
    assert_eq!(of(2), expected(2));
}
#[test]
fn reordering_members_changes_nothing_mechanical() {
    let env = env();
    let (natsu, nezuko, shodai) = (ninja("natsu"), ninja("nezuko"), ninja("shodai"));
    let members = || {
        vec![
            member(1, &natsu, Nature::Fire, "AW1").gear(equipment(
                "yin_yang",
                "R2",
                "scroll",
                &EQUIPMENT_SLOTS,
            )),
            member(2, &nezuko, Nature::Wind, "BASE"),
            member(3, &shodai, Nature::Fire, "BASE"),
        ]
    };
    let forward = run(&env, &members()).unwrap();
    let mut reversed = members();
    reversed.reverse();
    let backward = run(&env, &reversed).unwrap();
    for id in [1, 2, 3] {
        let project = |eval: &FormationEvaluation| {
            let mut rows: Vec<_> = received(eval, id)
                .iter()
                .map(|c| {
                    (
                        c.source_member_id.0,
                        key(&c.entry),
                        format!("{:?}", c.source),
                    )
                })
                .collect();
            rows.sort();
            rows
        };
        assert_eq!(project(&forward), project(&backward), "member {id}");
    }
}
#[test]
fn the_main_is_not_an_actor_and_an_empty_or_partial_formation_evaluates() {
    let env = env();
    let empty = run(&env, &[]).unwrap();
    assert!(empty.members.is_empty() && empty.ledger.is_empty());
    let natsu = ninja("natsu");
    let eval = run(&env, &[member(1, &natsu, Nature::Fire, "AW2")]).unwrap();
    assert_eq!(eval.members.len(), 1);
    assert!(eval.members.iter().all(|m| !m.actor.is_main_character));
    // A member without gear contributes its own certified effects.
    assert!(!eval.ledger.is_empty());
    // Actors are identified by their member, never by their Ninja.
    assert_eq!(
        eval.members[0].actor.actor_id,
        formation_actor_id(FormationMemberId(1))
    );
    let _: BTreeMap<u8, u8> = BTreeMap::new();
}
