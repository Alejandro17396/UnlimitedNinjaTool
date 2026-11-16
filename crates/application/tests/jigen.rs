//! Otsutsuki Jigen, the structured normal attack, the 0.6.0 stat/immunity normalization and the
//! completed Nezuko/Shodai catalogue attributes.
use application::desktop::{catalogue_detail, reference_catalogue};
use application::{catalogue::*, *};
use domain::*;
use engine::EvaluationResult;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn document(name: &str) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(root().join(format!("data/examples/ninjas/{name}.json"))).unwrap(),
    )
    .unwrap()
}
fn jigen() -> Value {
    document("otsutsuki_jigen")
}
fn all_effects(doc: &Value) -> Vec<&Value> {
    fn walk<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
        match v {
            Value::Object(o) => {
                if o.contains_key("trigger") && o.contains_key("actions") {
                    out.push(v);
                }
                o.values().for_each(|c| walk(c, out));
            }
            Value::Array(a) => a.iter().for_each(|c| walk(c, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    walk(doc, &mut out);
    out
}
fn effect<'a>(doc: &'a Value, id: &str) -> &'a Value {
    all_effects(doc)
        .into_iter()
        .find(|e| e["id"] == id)
        .unwrap_or_else(|| panic!("effect {id}"))
}
/// `(stat_id, value)` of every MODIFY_STAT action of an effect.
fn stats(e: &Value) -> Vec<(String, f64)> {
    e["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["type"] == "MODIFY_STAT")
        .map(|a| {
            assert_eq!(a["operation"], "ADD_PERCENT_POINTS");
            (
                a["stat_id"].as_str().unwrap().into(),
                a["value"].as_f64().unwrap(),
            )
        })
        .collect()
}
fn action<'a>(e: &'a Value, kind: &str) -> &'a Value {
    e["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["type"] == kind)
        .unwrap_or_else(|| panic!("action {kind}"))
}
fn typed(doc: &Value) -> NinjaDefinition {
    let Content::NinjaDefinition(d) = parse_content(&doc.to_string()).unwrap() else {
        panic!("ninja")
    };
    d
}
fn reference_stats() -> StatCatalogue {
    reference_catalogue().unwrap().snapshot().stats.clone()
}

#[test]
fn jigen_catalogue_attributes_role_and_metadata() {
    let d = typed(&jigen());
    assert_eq!(d.id.0, "ninja:otsutsuki_jigen");
    assert_eq!(d.name, "Otsutsuki Jigen");
    assert_eq!(d.role, NinjaRole::Assaulter);
    assert_eq!(d.combat_type, Some(CombatType::Taijutsu));
    assert_eq!(d.rating.as_deref(), Some("SR"));
    assert_eq!(d.catalog_source.as_deref(), Some("Other"));
    assert_eq!(d.extra["franchise"], "NARUTO");
    let a = d.base_attributes.unwrap();
    for (attribute, value, growth) in [
        (&a.force, 44000.0, 44.0),
        (&a.chakra, 22000.0, 22.0),
        (&a.agility, 42000.0, 42.0),
        (&a.power, 420000.0, 42.0),
    ] {
        assert_eq!((attribute.value, attribute.growth), (value, growth));
    }
    // The biography is out of scope for 0.6.0.
    assert!(jigen().get("biography").is_none() && jigen().get("description").is_none());
}

#[test]
fn jigen_abilities_are_talent_awakening_normal_attack_and_skill() {
    let d = typed(&jigen());
    assert_eq!(d.talent.name, "Pupil Technique");
    assert_eq!(d.talent_awakenings.len(), 1);
    assert_eq!(d.talent_awakenings[0].stage.0, "AW1");
    assert_eq!(d.talent_awakenings[0].extra["name"], "Wedge·Absorption");
    let normal = d.normal_attack.expect("normal attack");
    assert_eq!(normal.name, "Sealed Cauldron");
    // Not a second skill: `skills` holds only Wedge·Mahakala.
    assert_eq!(d.skills.len(), 1);
    assert_eq!(d.skills[0].name, "Wedge·Mahakala");
    assert!(
        normal
            .effects
            .iter()
            .all(|e| e.trigger == "ON_NORMAL_ATTACK")
    );
    assert!(d.skills[0].effects.iter().all(|e| e.trigger == "ON_SKILL"));
}

#[test]
fn jigen_source_text_is_literal_without_markdown_markers() {
    let d = jigen();
    let text = |pointer: &str| d.pointer(pointer).unwrap().as_str().unwrap().to_owned();
    let pupil = text("/talent/original_text/text");
    assert_eq!(pupil.lines().count(), 6);
    assert!(pupil.starts_with("Increases self agility, force, and hp (60%), 86% speed"));
    assert!(pupil.contains("Immune to 9% attack reduction, 55% control rate, 150% reflect rate, super dodge, s-super dodge, death seed, poisonous wind, and weakened state."));
    assert!(pupil.contains("30% chance to dispel 2 random enemies' buffs."));
    assert_eq!(
        text("/talent_awakenings/0/original_text/text"),
        "Increases ally Hashirama & Madara's avoid injury by 20%."
    );
    let cauldron = text("/normal_attack/original_text/text");
    assert_eq!(cauldron.lines().count(), 8);
    assert!(cauldron.contains("Incinerates enemies with 70% rate for 2 rounds."));
    assert_eq!(text("/skills/0/original_text/text").lines().count(), 8);
    for path in [
        "/talent/original_text/text",
        "/normal_attack/original_text/text",
        "/skills/0/original_text/text",
    ] {
        assert!(
            text(path).lines().all(|l| !l.starts_with(['-', '*'])),
            "{path}"
        );
    }
}

#[test]
fn pupil_technique_effects() {
    let d = jigen();
    let self_core = effect(&d, "effect:jigen:self_core");
    assert_eq!(self_core["target"]["side"], "SELF");
    assert_eq!(
        stats(self_core),
        [
            ("stat:agility".to_owned(), 60.0),
            ("stat:force".into(), 60.0),
            ("stat:power".into(), 60.0),
            ("stat:speed".into(), 86.0),
            ("stat:damage_rate".into(), 80.0),
            ("stat:avoid_injury".into(), 60.0),
        ]
    );
    let allies = effect(&d, "effect:jigen:allies_core");
    assert_eq!(allies["target"]["include_self"], true);
    assert_eq!(
        stats(allies),
        [
            ("stat:speed".to_owned(), 116.0),
            ("stat:damage_rate".into(), 30.0),
            ("stat:final_damage".into(), 30.0),
            ("stat:hp".into(), 45.0),
        ]
    );
    let natures = effect(&d, "effect:jigen:water_earth_thunder");
    assert_eq!(
        natures["target"]["natures"],
        json!(["WATER", "EARTH", "THUNDER"])
    );
    assert_eq!(
        stats(natures),
        [
            ("stat:control_resistance".to_owned(), 25.0),
            ("stat:attack".into(), 30.0),
            ("stat:resistance_to_ignore_defense".into(), 30.0),
        ]
    );
}

#[test]
fn enemy_attack_down_and_punch_rate_use_existing_stats_not_weaken_enemy_attack() {
    let d = jigen();
    let debuff = effect(&d, "effect:jigen:enemy_debuff");
    assert_eq!(debuff["target"]["side"], "ENEMY");
    assert_eq!(
        stats(debuff),
        [
            ("stat:attack".to_owned(), -30.0),
            ("stat:punch_rate".into(), -45.0)
        ]
    );
    assert!(all_effects(&d).iter().all(|e| {
        stats(e)
            .iter()
            .all(|(s, _)| s != "stat:weaken_enemy_attack")
    }));
    let registry = reference_stats();
    let punch = registry
        .stats
        .iter()
        .find(|s| s.id.0 == "stat:punch_rate")
        .unwrap();
    assert_eq!(punch.normal_cap, None);
}

#[test]
fn resistances_are_stats_and_absolute_immunities_stay_immunities() {
    let d = jigen();
    let resist = effect(&d, "effect:jigen:resistances");
    assert_eq!(resist["target"]["side"], "SELF");
    assert_eq!(
        stats(resist),
        [
            ("stat:attack_reduction_resistance".to_owned(), 9.0),
            ("stat:control_resistance".into(), 55.0),
            ("stat:reflect_resistance".into(), 150.0),
        ]
    );
    let immunities: Vec<_> = resist["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["type"] == "ADD_IMMUNITY")
        .map(|a| {
            assert!(
                a.get("value").is_none(),
                "absolute immunities carry no percentage"
            );
            a["mechanic_id"].as_str().unwrap()
        })
        .collect();
    assert_eq!(
        immunities,
        [
            "mechanic:super_dodge",
            "mechanic:s_super_dodge",
            "mechanic:death_seed",
            "mechanic:poisonous_wind",
            "mechanic:weakened_state",
        ]
    );
}

#[test]
fn new_resistance_stats_are_uncapped_rate_stats_with_wording_aliases() {
    let registry = reference_stats();
    for (id, alias) in [
        (
            "stat:attack_reduction_resistance",
            "Immune to X% attack reduction",
        ),
        ("stat:reflect_resistance", "Immune to X% reflect rate"),
        ("stat:reflect_resistance", "Immune to X% damage reflection"),
        ("stat:control_resistance", "Immune to X% control rate"),
    ] {
        let stat = registry.stats.iter().find(|s| s.id.0 == id).unwrap();
        assert!(stat.aliases.iter().any(|a| a == alias), "{id} {alias}");
        assert_eq!(stat.normal_cap, None);
    }
    assert!(
        registry
            .stats
            .iter()
            .filter(|s| s.id.0 == "stat:attack_reduction_resistance"
                || s.id.0 == "stat:reflect_resistance")
            .all(|s| serde_json::to_value(s).unwrap()["kind"] == "RATE_STAT")
    );
    // A different mechanic: Weaken Enemy Attack keeps its own wording.
    let weaken = registry
        .stats
        .iter()
        .find(|s| s.id.0 == "stat:weaken_enemy_attack")
        .unwrap();
    assert!(
        weaken
            .aliases
            .iter()
            .any(|a| a == "Immune to X% enemy attack")
    );
    assert!(
        !weaken
            .aliases
            .iter()
            .any(|a| a.contains("attack reduction"))
    );
}

#[test]
fn dispel_after_being_attacked_is_a_single_thirty_percent_roll() {
    let d = jigen();
    let cleanse = effect(&d, "effect:jigen:on_attacked_cleanse");
    assert_eq!(cleanse["trigger"], "ON_ATTACKED");
    assert_eq!(cleanse["resolution_timing"], "AFTER_DAMAGE");
    assert_eq!(cleanse["target"]["side"], "SELF");
    assert!(cleanse.get("chance").is_none() && cleanse.get("chance_scope").is_none());
    assert_eq!(action(cleanse, "CLEANSE_DEBUFFS")["count"], "ALL");
    let dispel = effect(&d, "effect:jigen:on_attacked_dispel");
    assert_eq!(dispel["trigger"], "ON_ATTACKED");
    assert_eq!(dispel["resolution_timing"], "AFTER_DAMAGE");
    assert_eq!(dispel["chance"], 30);
    assert_eq!(dispel["chance_scope"], "PER_ACTIVATION");
    assert_eq!(dispel["target"]["side"], "ENEMY");
    assert_eq!(dispel["target"]["selection"], "RANDOM");
    assert_eq!(dispel["target"]["quantity"], 2);
    assert_eq!(action(dispel, "DISPEL_BUFFS")["count"], "ALL");
}

#[test]
fn sealed_cauldron_damage_pierce_and_heal() {
    let d = jigen();
    let damage = effect(&d, "effect:jigen:normal:damage");
    assert_eq!(
        damage["target"],
        json!({"side": "ENEMY", "selection": "ALL"})
    );
    assert_eq!(
        action(damage, "DEAL_DAMAGE"),
        &json!({"type": "DEAL_DAMAGE", "basis": "PRIMARY_ATTACK", "coefficient": 100, "damage_type": "NORMAL"})
    );
    let pierce = effect(&d, "effect:jigen:normal:pierce");
    assert_eq!(
        pierce["target"],
        json!({"side": "ENEMY", "selection": "ALL"})
    );
    assert_eq!(
        action(pierce, "DEAL_DAMAGE"),
        &json!({"type": "DEAL_DAMAGE", "basis": "PRIMARY_ATTACK", "coefficient": 80, "damage_type": "PIERCE"})
    );
    let heal = effect(&d, "effect:jigen:normal:heal");
    assert_eq!(heal["target"]["side"], "ALLY");
    assert_eq!(heal["target"]["selection"], "ALL");
    assert_eq!(heal["target"]["include_self"], true);
    assert_eq!(action(heal, "HEAL")["rate"], 100);
}

#[test]
fn incinerate_is_guaranteed_with_a_coefficient_basis_and_timing() {
    let d = jigen();
    let burn = effect(&d, "effect:jigen:normal:incinerate");
    assert_eq!(burn["target"], json!({"side": "ENEMY", "selection": "ALL"}));
    assert!(
        burn.get("chance").is_none() && burn.get("chance_scope").is_none(),
        "the 70% is a DoT coefficient, never a chance"
    );
    let status = action(burn, "APPLY_STATUS");
    assert_eq!(status["status_id"], "status:incinerate");
    assert_eq!(status["duration_rounds"], 2);
    assert_eq!(status["magnitude"], 70);
    // The status identity (with its Burn alias) declares the scaling basis and timing.
    let registry = reference_stats();
    let incinerate = registry.status("Burn").unwrap();
    assert_eq!(incinerate.id, "status:incinerate");
    let [
        StatusMechanic::DamageOverTime {
            bypasses,
            basis,
            timing,
        },
    ] = incinerate.mechanics.as_slice()
    else {
        panic!("incinerate mechanics")
    };
    assert_eq!(*basis, Some(DamageBasis::PrimaryAttack));
    assert_eq!(*timing, Some(DotTiming::BeforeAffectedAction));
    // `bypasses` only records what is known to ignore mitigation; it is not a mitigation model.
    assert!(bypasses.is_empty());
    // The second catalogue review confirms the same Attack basis and turn-start
    // timing for the other DoTs; their coefficients still come from each source.
    for other in ["status:poison", "status:bleed", "status:sticky_acid"] {
        let StatusMechanic::DamageOverTime { basis, timing, .. } =
            &registry.status(other).unwrap().mechanics[0]
        else {
            panic!("{other}")
        };
        assert_eq!(*basis, Some(DamageBasis::PrimaryAttack), "{other}");
        assert_eq!(*timing, Some(DotTiming::BeforeAffectedAction), "{other}");
    }
}

#[test]
fn dot_with_a_basis_requires_an_explicit_coefficient() {
    let seed = reference_catalogue().unwrap();
    let mut doc = jigen();
    let effects = doc["normal_attack"]["effects"].as_array_mut().unwrap();
    let burn = effects
        .iter_mut()
        .find(|e| e["id"] == "effect:jigen:normal:incinerate")
        .unwrap();
    burn["actions"][0]
        .as_object_mut()
        .unwrap()
        .remove("magnitude");
    let mut docs = seed.documents().to_vec();
    let index = docs
        .iter()
        .position(|d| d.contains("ninja:otsutsuki_jigen"))
        .unwrap();
    docs[index] = doc.to_string();
    let error = ValidatedCatalogue::new(
        seed.info().clone(),
        docs,
        seed.stats_json().into(),
        seed.snapshot().assets.clone(),
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("Missing coefficient"), "{error}");
}

#[test]
fn sealed_cauldron_superarmor_is_one_roll_for_all_ally_assaulters_including_self() {
    let d = typed(&jigen());
    let e = d
        .normal_attack
        .unwrap()
        .effects
        .into_iter()
        .find(|e| e.id.0 == "effect:jigen:normal:superarmor")
        .unwrap();
    assert_eq!(e.trigger, "ON_NORMAL_ATTACK");
    assert_eq!(e.chance, Some(50.0));
    assert_eq!(e.chance_scope, Some(ChanceScope::PerActivation));
    assert_eq!(e.target.side, Side::Ally);
    assert_eq!(e.target.selection, Selection::All);
    assert_eq!(e.target.roles, [NinjaRole::Assaulter]);
    assert!(e.target.include_self);
    assert!(matches!(e.lifetime, Lifetime::Timed { duration_rounds: 2 }));
    let EffectAction::ApplyStatus { payload } = &e.actions[0] else {
        panic!("status")
    };
    assert_eq!(
        (payload.status_id.as_str(), payload.duration_rounds),
        ("status:superarmor", 2)
    );
    assert_eq!(payload.magnitude, None);
}

#[test]
fn sealed_cauldron_upwind_weakened_and_fury() {
    let d = jigen();
    let upwind = effect(&d, "effect:jigen:normal:upwind");
    assert_eq!(
        upwind["target"],
        json!({"side": "ENEMY", "selection": "ALL", "roles": ["ASSAULTER"]})
    );
    assert!(upwind.get("chance").is_none());
    let s = action(upwind, "APPLY_STATUS");
    assert_eq!(
        (s["status_id"].as_str(), s["duration_rounds"].as_i64()),
        (Some("status:upwind"), Some(2))
    );
    assert!(s.get("magnitude").is_none());
    let weakened = effect(&d, "effect:jigen:normal:weakened");
    assert_eq!(
        weakened["target"],
        json!({"side": "ENEMY", "selection": "RANDOM", "quantity": 2})
    );
    assert!(weakened.get("chance").is_none());
    assert_eq!(
        action(weakened, "APPLY_STATUS")["status_id"],
        "status:weakened_state"
    );
    assert_eq!(action(weakened, "APPLY_STATUS")["duration_rounds"], 2);
    let fury = effect(&d, "effect:jigen:normal:fury_allies");
    assert_eq!(
        fury["target"],
        json!({"side": "ALLY", "selection": "ALL", "include_self": false})
    );
    assert_eq!(action(fury, "RESTORE_FURY")["value"], 30);
}

#[test]
fn wedge_mahakala_skill() {
    let d = jigen();
    let damage = effect(&d, "effect:jigen:skill:damage");
    assert_eq!(action(damage, "DEAL_DAMAGE")["coefficient"], 390);
    assert_eq!(action(damage, "DEAL_DAMAGE")["damage_type"], "NORMAL");
    assert_eq!(
        action(effect(&d, "effect:jigen:skill:heal"), "HEAL")["rate"],
        100
    );
    let armor = effect(&d, "effect:jigen:skill:superarmor");
    assert_eq!(
        armor["target"],
        json!({"side": "ALLY", "selection": "RANDOM", "include_self": true, "quantity": 1})
    );
    assert_eq!(
        action(armor, "APPLY_STATUS")["status_id"],
        "status:superarmor"
    );
    let bond = effect(&d, "effect:jigen:skill:bond");
    assert_eq!(
        bond["target"],
        json!({"side": "ALLY", "selection": "RANDOM", "include_self": true, "quantity": 2})
    );
    assert_eq!(action(bond, "APPLY_STATUS")["status_id"], "status:bond");
    assert!(
        action(bond, "APPLY_STATUS").get("magnitude").is_none(),
        "Bond keeps its canonical default"
    );
    let wind = effect(&d, "effect:jigen:skill:wind_release");
    assert_eq!(
        wind["target"],
        json!({"side": "ALLY", "selection": "RANDOM", "include_self": true, "quantity": 2})
    );
    assert_eq!(
        action(wind, "APPLY_STATUS")["status_id"],
        "status:wind_release"
    );
    assert_eq!(action(wind, "APPLY_STATUS")["magnitude"], 10);
    assert_eq!(action(wind, "APPLY_STATUS")["duration_rounds"], 2);
    let corrosion = effect(&d, "effect:jigen:skill:corrosion");
    assert_eq!(
        corrosion["target"],
        json!({"side": "ENEMY", "selection": "RANDOM", "quantity": 2})
    );
    assert_eq!(
        action(corrosion, "APPLY_STATUS")["status_id"],
        "status:corrosion"
    );
    assert!(action(corrosion, "APPLY_STATUS").get("magnitude").is_none());
    let dispel = effect(&d, "effect:jigen:skill:dispel");
    assert_eq!(
        dispel["target"],
        json!({"side": "ENEMY", "selection": "ALL"})
    );
    assert_eq!(action(dispel, "DISPEL_BUFFS")["count"], "ALL");
    let own = effect(&d, "effect:jigen:skill:fury_self");
    assert_eq!(own["target"]["side"], "SELF");
    assert_eq!(action(own, "RESTORE_FURY")["value"], 68);
    let allies = effect(&d, "effect:jigen:skill:fury_allies");
    assert_eq!(allies["target"]["include_self"], false);
    assert_eq!(action(allies, "RESTORE_FURY")["value"], 30);
    // "Wind Escape" is the existing alias of Wind Release; no separate status exists.
    let registry = reference_stats();
    assert_eq!(
        registry.status("Wind Escape").unwrap().id,
        "status:wind_release"
    );
    assert!(
        registry
            .statuses
            .iter()
            .all(|s| !s.id.to_lowercase().contains("wind_escape"))
    );
}

#[test]
fn hashirama_and_madara_is_the_curated_group_of_the_one_double_ninja() {
    let d = typed(&jigen());
    let effect = &d.talent_awakenings[0].operations;
    let AwakeningOperation::AddEffectGroup { effects, .. } = &effect[0] else {
        panic!("group")
    };
    let t = &effects[0].target;
    assert_eq!(t.side, Side::Ally);
    assert!(!t.include_self);
    // Like Indra&Ashura's, the exact reference is the curated group, never a reserved ID or a name.
    assert!(t.character_ids.is_empty());
    assert_eq!(
        t.character_group_ids,
        [GroupId::from("group:ninja:hashirama_madara")]
    );
    let selectors: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("data/reference/ninja-selectors.json")).unwrap(),
    )
    .unwrap();
    let group = selectors["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["id"] == "group:ninja:hashirama_madara")
        .unwrap();
    assert_eq!(
        group["members"],
        json!(["ninja:source_1351943486869344297"])
    );
    assert_eq!(group["membership_status"], "CONFIRMED");
    // That one member is the Hashirama-Madara of the package, and carries the group.
    let hm: Value = serde_json::from_str(
        &std::fs::read_to_string(
            root().join("data/intake/package/content/ninja_source_1351943486869344297.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(hm["name"], "Hashirama-Madara");
    assert_eq!(
        hm["character_group_ids"],
        json!(["group:ninja:hashirama_madara"])
    );
    let notes = jigen()["notes"].to_string();
    assert!(
        notes.contains("group:ninja:hashirama_madara")
            && !notes.contains("not in the catalogue yet")
    );
}

fn case(actors: Value, stage: &str) -> CalculationCase {
    parse_case(
        &json!({
            "test_schema_version": "0.1",
            "kind": "STATIC_NINJA_TALENT",
            "id": "test:jigen",
            "definition": "data/examples/ninjas/otsutsuki_jigen.json",
            "source_actor_id": "jigen",
            "awakening_stage": stage,
            "actors": actors,
            "assertions": [{"type": "EFFECT_ACTIVE", "effect_id": "effect:jigen:self_core", "expected": true}]
        })
        .to_string(),
    )
    .unwrap()
}
fn actor(id: &str, team: &str, character: &str, role: &str, nature: &str) -> Value {
    json!({"actor_id": id, "team": team, "character_id": character, "role": role, "nature": nature})
}
fn total(result: &EvaluationResult, actor: &str, stat: &str) -> f64 {
    result.total(
        &actor.into(),
        &StatId::from(stat),
        Operation::AddPercentPoints,
    )
}

#[test]
fn static_evaluation_applies_the_talent_only_and_never_executes_normal_attack_or_skill() {
    let actors = json!([
        actor("jigen", "A", "ninja:otsutsuki_jigen", "ASSAULTER", "NONE"),
        actor("water", "A", "test:water", "SUPPORT", "WATER"),
        actor("fire", "A", "test:fire", "SUPPORT", "FIRE"),
        actor("enemy", "B", "test:enemy", "ASSAULTER", "NONE")
    ]);
    let result = evaluate_case(&root(), &case(actors, "BASE")).unwrap();
    assert_eq!(total(&result, "jigen", "stat:reflect_resistance"), 150.0);
    assert_eq!(
        total(&result, "jigen", "stat:attack_reduction_resistance"),
        9.0
    );
    assert_eq!(total(&result, "jigen", "stat:control_resistance"), 55.0);
    // Water ally: base ally aura only + the water/earth/thunder aura.
    assert_eq!(total(&result, "water", "stat:control_resistance"), 25.0);
    assert_eq!(total(&result, "fire", "stat:control_resistance"), 0.0);
    assert_eq!(total(&result, "enemy", "stat:attack"), -30.0);
    assert_eq!(total(&result, "enemy", "stat:punch_rate"), -45.0);
    assert_eq!(total(&result, "enemy", "stat:weaken_enemy_attack"), 0.0);
    // Jigen has no reflect/control immunity records any more, only the five absolute ones.
    let mechanics: Vec<_> = result
        .immunities
        .iter()
        .map(|i| i.mechanic_id.as_str())
        .collect();
    assert_eq!(mechanics.len(), 5);
    assert!(mechanics.iter().all(|m| {
        [
            "mechanic:super_dodge",
            "mechanic:s_super_dodge",
            "mechanic:death_seed",
            "mechanic:poisonous_wind",
            "mechanic:weakened_state",
        ]
        .contains(m)
    }));
    assert!(result.immunities.iter().all(|i| i.value.is_none()));
    // Normal attack, skill and reactions are inactive events, not contributions.
    let reason = |id: &str| {
        result
            .inactive_effects
            .iter()
            .find(|r| r.effect.id.0 == id)
            .map(|r| r.reason.as_str())
    };
    assert_eq!(
        reason("effect:jigen:normal:damage"),
        Some("NORMAL_ATTACK_SCENARIO")
    );
    assert_eq!(
        reason("effect:jigen:normal:incinerate"),
        Some("NORMAL_ATTACK_SCENARIO")
    );
    assert_eq!(reason("effect:jigen:skill:damage"), Some("SKILL_SCENARIO"));
    assert!(result.excluded_triggers.contains_key("ON_ATTACKED"));
    assert!(result.ledger.iter().all(|e| {
        !e.source_effect_id
            .as_ref()
            .is_some_and(|id| id.0.contains(":normal:") || id.0.contains(":skill:"))
    }));
}

#[test]
fn wedge_absorption_applies_only_to_the_hashirama_madara_group() {
    let mut hm = actor(
        "hm",
        "A",
        "ninja:source_1351943486869344297",
        "ASSAULTER",
        "NONE",
    );
    hm["character_group_ids"] = json!(["group:ninja:hashirama_madara"]);
    let actors = json!([
        actor("jigen", "A", "ninja:otsutsuki_jigen", "ASSAULTER", "NONE"),
        hm,
        // The old reserved ID alone no longer matches anything: membership is structured.
        actor("reserved", "A", "ninja:hashirama_madara", "SUPPORT", "NONE"),
        actor("hashirama", "A", "ninja:hashirama", "SUPPORT", "NONE"),
        actor("madara", "A", "ninja:madara", "VANGUARD", "NONE")
    ]);
    let base = evaluate_case(&root(), &case(actors.clone(), "BASE")).unwrap();
    assert_eq!(total(&base, "hm", "stat:avoid_injury"), 0.0);
    let aw1 = evaluate_case(&root(), &case(actors, "AW1")).unwrap();
    assert_eq!(total(&aw1, "hm", "stat:avoid_injury"), 20.0);
    for other in ["jigen", "reserved", "hashirama", "madara"] {
        // Jigen's own avoid injury comes from his talent (+60); the others get nothing.
        let expected = if other == "jigen" { 60.0 } else { 0.0 };
        assert_eq!(total(&aw1, other, "stat:avoid_injury"), expected, "{other}");
    }
}

#[test]
fn normal_attack_is_optional_and_does_not_alter_the_earlier_ninjas() {
    for name in ["natsu_dragneel", "kamado_nezuko", "shodai_hokage"] {
        let doc = document(name);
        assert!(doc.get("normal_attack").is_none(), "{name}");
        let d = typed(&doc);
        assert!(d.normal_attack.is_none(), "{name}");
        assert_eq!(d.skills.len(), 1, "{name}");
        // Round-trips without inventing the key.
        assert!(
            serde_json::to_value(&d)
                .unwrap()
                .get("normal_attack")
                .is_none()
        );
    }
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    for id in [
        "ninja:natsu_dragneel",
        "ninja:kamado_nezuko",
        "ninja:shodai_hokage",
    ] {
        let detail = catalogue_detail(
            &repo,
            application::catalogue::ContentKind::NinjaDefinition,
            id,
        )
        .unwrap()
        .unwrap();
        assert!(
            detail
                .player
                .prose
                .iter()
                .all(|p| p.heading != "Normal Attack"),
            "{id}"
        );
        assert!(
            detail.sections.iter().all(|s| s.label != "Normal attack"),
            "{id}"
        );
        assert!(
            detail
                .player
                .effects
                .iter()
                .all(|r| !r.source.starts_with("Normal Attack")),
            "{id}"
        );
    }
}

#[test]
fn normal_attack_schema_rejects_other_triggers_and_scope_without_chance() {
    let mut doc = jigen();
    doc["normal_attack"]["effects"][0]["trigger"] = "ON_SKILL".into();
    assert!(parse_content(&doc.to_string()).is_err());
    let mut doc = jigen();
    doc["normal_attack"]["effects"][0]["chance_scope"] = "PER_TARGET".into();
    assert!(parse_content(&doc.to_string()).is_err());
    let mut doc = jigen();
    doc["normal_attack"]["effects"] = json!([]);
    assert!(parse_content(&doc.to_string()).is_err());
    let mut doc = jigen();
    doc["normal_attack"].as_object_mut().unwrap().remove("name");
    assert!(parse_content(&doc.to_string()).is_err());
}

#[test]
fn presentation_shows_a_dedicated_normal_attack_section_between_talent_and_skill() {
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &reference_catalogue().unwrap()).unwrap();
    let detail = catalogue_detail(
        &repo,
        application::catalogue::ContentKind::NinjaDefinition,
        "ninja:otsutsuki_jigen",
    )
    .unwrap()
    .unwrap();
    let headings: Vec<_> = detail
        .player
        .prose
        .iter()
        .map(|p| (p.heading.as_str(), p.name.as_str()))
        .collect();
    assert_eq!(
        headings,
        [
            ("Talent", "Pupil Technique"),
            ("Talent Awakening", "AW1 · Wedge·Absorption"),
            ("Normal Attack", "Sealed Cauldron"),
            ("Skill", "Wedge·Mahakala"),
        ]
    );
    assert!(detail.player.prose.iter().all(|p| p.original.is_some()));
    let rows: Vec<_> = detail
        .player
        .effects
        .iter()
        .filter(|r| r.source.starts_with("Normal Attack"))
        .collect();
    assert_eq!(rows.len(), 8);
    assert!(
        rows.iter()
            .all(|r| r.source == "Normal Attack · Sealed Cauldron · Base"
                && r.trigger == "On Normal Attack")
    );
    let by = |id: &str| {
        detail
            .player
            .effects
            .iter()
            .find(|r| r.id.contains(id))
            .unwrap()
    };
    assert!(
        by("normal:superarmor")
            .chance
            .contains("50% · per activation")
    );
    assert_eq!(by("normal:incinerate").chance, "Not specified");
    assert!(
        detail
            .player
            .effects
            .iter()
            .any(|r| r.source.starts_with("Talent Awakening"))
    );
    assert!(detail.sections.iter().any(|s| s.label == "Normal attack"));
    let facts: Vec<_> = detail
        .player
        .facts
        .iter()
        .map(|f| (f.label.as_str(), f.value.as_str()))
        .collect();
    assert!(facts.contains(&("Role / Formation", "Assaulter")));
    assert!(facts.contains(&("Combat Type", "Taijutsu")));
    assert!(facts.contains(&("Rating", "SR")));
}

#[test]
fn nezuko_and_shodai_stats_card_data_completes_the_missing_fields() {
    for (name, role, combat, attributes) in [
        (
            "kamado_nezuko",
            NinjaRole::Support,
            CombatType::Genjutsu,
            [
                (22000.0, 22.0),
                (43000.0, 43.0),
                (43000.0, 43.0),
                (420000.0, 42.0),
            ],
        ),
        (
            "shodai_hokage",
            NinjaRole::Assaulter,
            CombatType::Taijutsu,
            [
                (42000.0, 42.0),
                (20000.0, 20.0),
                (38000.0, 38.0),
                (500000.0, 50.0),
            ],
        ),
    ] {
        let d = typed(&document(name));
        assert_eq!(d.role, role, "{name}");
        assert_eq!(d.combat_type, Some(combat), "{name}");
        assert_eq!(d.rating.as_deref(), Some("SR"), "{name}");
        assert_eq!(d.catalog_source.as_deref(), Some("Other"), "{name}");
        let a = d.base_attributes.unwrap();
        for (got, want) in [&a.force, &a.chakra, &a.agility, &a.power]
            .into_iter()
            .zip(attributes)
        {
            assert_eq!((got.value, got.growth), want, "{name}");
        }
        let notes = document(name)["notes"].to_string();
        assert!(
            !notes.contains("not supplied") || name == "kamado_nezuko" && notes.contains("Ranking"),
            "{name}: {notes}"
        );
        assert!(notes.contains("Stats Card"), "{name}");
    }
    // Existing recorded names are untouched.
    assert_eq!(document("shodai_hokage")["name"], "Shodai Hokage");
    assert_eq!(
        document("shodai_hokage")["skills"][0]["name"],
        "Wooden Style Wooden Dum"
    );
    assert_eq!(
        document("kamado_nezuko")["skills"][0]["name"],
        "Bloodghost. Bloodburst"
    );
}

#[test]
fn shodai_control_resistance_is_corrected_and_weaken_enemy_attack_is_untouched() {
    let d = document("shodai_hokage");
    let immunities = effect(&d, "effect:shodai:immunities");
    let list = stats(immunities);
    assert_eq!(
        list,
        [
            ("stat:weaken_enemy_attack".to_owned(), 10.0),
            ("stat:control_resistance".into(), 55.0)
        ]
    );
    assert!(!d.to_string().contains("mechanic:control_rate"));
    assert!(
        list.iter()
            .all(|(s, _)| s != "stat:attack_reduction_resistance")
    );
    let remaining: Vec<_> = immunities["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["type"] == "ADD_IMMUNITY")
        .map(|a| a["mechanic_id"].as_str().unwrap())
        .collect();
    assert_eq!(
        remaining,
        [
            "mechanic:death_seed",
            "mechanic:freeze",
            "mechanic:fury_reduction",
            "mechanic:weakened_state"
        ]
    );
}

#[test]
fn reflect_wording_is_normalized_to_one_resistance_stat_everywhere() {
    for name in ["natsu_dragneel", "kamado_nezuko"] {
        let d = document(name);
        let e = effect(
            &d,
            &format!(
                "effect:{}:immunities",
                if name == "natsu_dragneel" {
                    "natsu"
                } else {
                    "nezuko"
                }
            ),
        );
        assert!(
            stats(e).contains(&("stat:reflect_resistance".to_owned(), 150.0)),
            "{name}"
        );
        // Original prose stays verbatim; only the structured data was normalized.
        assert!(
            d["talent"]["original_text"]["text"]
                .as_str()
                .unwrap()
                .contains("150%")
        );
    }
    let seed = reference_catalogue().unwrap();
    for doc in seed.documents() {
        assert!(!doc.contains("mechanic:damage_reflection"));
        assert!(!doc.contains("mechanic:reflect_rate"));
        assert!(!doc.contains("mechanic:control_rate"));
    }
}
