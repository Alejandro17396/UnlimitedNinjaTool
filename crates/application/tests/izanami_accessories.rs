//! Izanami accessory set (BASE + R1), typed chance granularity and the 0.5.0 reference pack.
use application::{
    catalogue::*,
    desktop::{catalogue_detail, reference_catalogue},
    parse_content,
};
use domain::*;
use engine::*;
use serde_json::{Value, json};

const SET: &str = "accessory_set:izanami";

fn pack() -> ValidatedCatalogue {
    reference_catalogue().unwrap()
}
fn izanami() -> AccessorySetDefinition {
    pack()
        .snapshot()
        .contents
        .iter()
        .find_map(|c| match c {
            Content::AccessorySetDefinition(d) if d.id.0 == SET => Some(d.clone()),
            _ => None,
        })
        .unwrap()
}
fn document(id: &str) -> Value {
    pack()
        .documents()
        .iter()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .find(|v| v["id"] == id)
        .unwrap()
}
fn detail(id: &str, kind: ContentKind) -> application::desktop::DetailDto {
    let mut repo = InMemoryCatalogue::default();
    import_catalogue(&mut repo, &pack()).unwrap();
    catalogue_detail(&repo, kind, id).unwrap().unwrap()
}
/// (pair bonuses, full-set bonus) for a stage, from the primary snapshot or the variant.
fn stage(d: &AccessorySetDefinition, stage: &str) -> (Vec<PairBonus>, SetBonus) {
    if d.progression_stage_of_source.0 == stage {
        (d.pair_bonuses.clone(), d.full_set_bonus.clone().unwrap())
    } else {
        let v = d.variants.iter().find(|v| v.stage.0 == stage).unwrap();
        (v.pair_bonuses.clone(), v.full_set_bonus.clone().unwrap())
    }
}
fn statics(effect: &Effect) -> Vec<(String, f64)> {
    effect
        .actions
        .iter()
        .map(|a| match a {
            EffectAction::ModifyStat {
                stat_id,
                operation,
                value,
                ..
            } => {
                assert_eq!(*operation, Operation::AddPercentPoints);
                (stat_id.0.clone(), *value)
            }
            other => panic!("unexpected action {other:?}"),
        })
        .collect()
}
fn status(effect: &Effect) -> &StatusApplication {
    match &effect.actions[..] {
        [EffectAction::ApplyStatus { payload }] => payload,
        other => panic!("expected a single APPLY_STATUS, got {other:?}"),
    }
}
fn pair(pairs: &[PairBonus], category: AttributeFamily) -> &PairBonus {
    pairs.iter().find(|p| p.category == category).unwrap()
}
fn s(id: &str, value: f64) -> (String, f64) {
    (id.to_owned(), value)
}

#[test]
fn base_and_r1_piece_stats_are_separate_recorded_snapshots_and_r2_does_not_exist() {
    let d = izanami();
    assert_eq!(d.progression_stage_of_source.0, "BASE");
    assert_eq!(d.variants.len(), 1);
    assert_eq!(d.variants[0].stage.0, "R1");
    assert!(d.variants.iter().all(|v| v.stage.0 != "R2"));
    let expected = |attribute: &str| match attribute {
        "stat:power" => (680000.0, 695000.0),
        _ => (68000.0, 69500.0),
    };
    assert_eq!(d.pieces.len(), 8);
    for p in &d.pieces {
        let [value] = &p.stats[..] else {
            panic!("one attribute per piece")
        };
        let (base, r1) = expected(&value.stat_id.0);
        assert_eq!(value.value, base, "{} BASE", p.id.0);
        let r1_stats = &d.variants[0]
            .piece_stats
            .iter()
            .find(|v| v.piece_id == p.id)
            .unwrap()
            .stats;
        assert_eq!(r1_stats.len(), 1);
        assert_eq!(r1_stats[0].stat_id, value.stat_id);
        assert_eq!(r1_stats[0].value, r1, "{} R1", p.id.0);
    }
    // The player read model keeps the two variants apart with the mechanical values.
    let dto = detail(SET, ContentKind::AccessorySetDefinition);
    let variants = &dto.player.variants;
    assert_eq!(
        variants
            .iter()
            .map(|v| v.stage.as_str())
            .collect::<Vec<_>>(),
        ["BASE", "R1"]
    );
    let values = |i: usize| {
        variants[i]
            .pieces
            .iter()
            .map(|p| p.stats[0].value.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        values(0),
        [
            "68000", "68000", "68000", "68000", "68000", "68000", "680000", "680000"
        ]
    );
    assert_eq!(
        values(1),
        [
            "69500", "69500", "69500", "69500", "69500", "69500", "695000", "695000"
        ]
    );
}

#[test]
fn stale_r1_capture_stats_are_documented_as_editorial_provenance() {
    let d = izanami();
    let notes = &d.variants[0].editorial_notes;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].field, "piece_stats");
    for figure in ["68000", "680000", "69500", "695000", "BASE", "in game"] {
        assert!(
            notes[0].note.contains(figure) || notes[0].validation.contains(figure),
            "{figure}"
        );
    }
    // Every R1 bonus points at the same evidence, and the BASE snapshot carries no such note.
    let (r1_pairs, r1_full) = stage(&d, "R1");
    for bonus in r1_pairs
        .iter()
        .map(|p| &p.editorial_notes)
        .chain([&r1_full.editorial_notes])
    {
        assert!(bonus.iter().any(|n| n.field == "piece_stats"));
    }
    let (base_pairs, base_full) = stage(&d, "BASE");
    for bonus in base_pairs
        .iter()
        .map(|p| &p.editorial_notes)
        .chain([&base_full.editorial_notes])
    {
        assert!(bonus.iter().all(|n| n.field != "piece_stats"));
    }
    // The source is never rewritten to look as if the capture said 69500.
    for text in r1_pairs
        .iter()
        .filter_map(|p| p.source_text.as_deref())
        .chain(r1_full.source_text.as_deref())
    {
        assert!(!text.contains("69500") && !text.contains("695000"));
    }
    let dto = detail(SET, ContentKind::AccessorySetDefinition);
    assert!(dto.player.variants[0].editorial_notes.is_empty());
    assert_eq!(dto.player.variants[1].editorial_notes.len(), 1);
}

#[test]
fn pair_bonuses_and_full_set_match_the_confirmed_values_per_stage() {
    let d = izanami();
    let cc = |v: f64| s("stat:control_resistance", v);
    for (name, (hp, def, avoid, reduction)) in [
        ("BASE", (25.0, 25.0, 20.0, 20.0)),
        ("R1", (30.0, 30.0, 25.0, 25.0)),
    ] {
        let (pairs, full) = stage(&d, name);
        assert_eq!(pairs.len(), 4);
        for p in &pairs {
            assert_eq!(p.stage.0, name);
        }
        let first = |c| statics(&pair(&pairs, c).effects[0]);
        assert_eq!(first(AttributeFamily::Force), [cc(30.0), s("stat:hp", hp)]);
        assert_eq!(
            first(AttributeFamily::Chakra),
            [
                cc(30.0),
                s("stat:strategy_defense", def),
                s("stat:physical_defense", def)
            ]
        );
        assert_eq!(
            first(AttributeFamily::Agility),
            [cc(30.0), s("stat:avoid_injury", avoid)]
        );
        assert_eq!(
            first(AttributeFamily::Power),
            [
                cc(30.0),
                s("stat:final_damage_reduction", reduction),
                s("stat:weaken_enemy_attack", 20.0)
            ]
        );
        for (family, slots) in [
            (
                AttributeFamily::Force,
                [AccessorySlot::Headband, AccessorySlot::Necklace],
            ),
            (
                AttributeFamily::Chakra,
                [AccessorySlot::Pendant, AccessorySlot::Amulet],
            ),
            (
                AttributeFamily::Agility,
                [AccessorySlot::Bangle, AccessorySlot::Bracelet],
            ),
            (
                AttributeFamily::Power,
                [AccessorySlot::Gloves, AccessorySlot::Ring],
            ),
        ] {
            assert_eq!(pair(&pairs, family).required_slots, slots);
        }
        // One 8-piece bonus per stage (not four), identical in both stages, no chance.
        assert_eq!(full.required_pieces, 8);
        assert_eq!(full.stage.0, name);
        assert_eq!(
            statics(&full.effects[0]),
            [cc(5.0), s("stat:weaken_enemy_attack", 5.0)]
        );
        assert_eq!(full.effects.len(), 2);
    }
}

#[test]
fn bond_and_strong_keep_per_target_chance_and_explicit_twenty_percent() {
    let d = izanami();
    for name in ["BASE", "R1"] {
        let (pairs, _) = stage(&d, name);
        for (family, status_id) in [
            (AttributeFamily::Force, "status:bond"),
            (AttributeFamily::Chakra, "status:strong"),
        ] {
            let effects = &pair(&pairs, family).effects;
            assert_eq!(effects.len(), 2, "one static effect and one event effect");
            let e = &effects[1];
            assert_eq!(e.trigger, "ON_SKILL");
            assert_eq!(e.resolution_timing, "AFTER_SKILL");
            assert_eq!(e.target.side, Side::Ally);
            assert_eq!(e.target.selection, Selection::All);
            assert!(e.target.include_self);
            assert_eq!(e.chance, Some(40.0));
            assert_eq!(e.chance_scope, Some(ChanceScope::PerTarget));
            assert_eq!(e.calculation_support, CalculationSupport::Partial);
            assert!(matches!(e.lifetime, Lifetime::Timed { duration_rounds: 2 }));
            let applied = status(e);
            assert_eq!(applied.status_id, status_id);
            assert_eq!(applied.duration_rounds, 2);
            assert_eq!(applied.magnitude, Some(20.0), "explicit magnitude");
            assert_eq!(
                applied.removal_policy, None,
                "registry already says UNCLEANSABLE"
            );
        }
    }
}

#[test]
fn position_interchange_and_chaotic_storm_have_no_chance_or_scope() {
    let d = izanami();
    for name in ["BASE", "R1"] {
        let (pairs, full) = stage(&d, name);
        let pi = &pair(&pairs, AttributeFamily::Agility).effects[1];
        assert_eq!(pi.target.side, Side::Self_);
        assert_eq!((pi.chance, pi.chance_scope), (None, None));
        assert_eq!(
            (pi.trigger.as_str(), pi.resolution_timing.as_str()),
            ("ON_SKILL", "AFTER_SKILL")
        );
        let applied = status(pi);
        assert_eq!(applied.status_id, "status:position_interchange");
        assert_eq!((applied.duration_rounds, applied.magnitude), (2, None));

        let storm = &full.effects[1];
        assert_eq!(storm.target.side, Side::Enemy);
        assert_eq!(storm.target.selection, Selection::All);
        assert_eq!(storm.target.roles, [NinjaRole::Assaulter]);
        assert!(!storm.target.include_self);
        assert_eq!((storm.chance, storm.chance_scope), (None, None));
        assert_eq!(
            (storm.trigger.as_str(), storm.resolution_timing.as_str()),
            ("ON_SKILL", "AFTER_SKILL")
        );
        let applied = status(storm);
        assert_eq!(applied.status_id, "status:chaotic_storm");
        assert_eq!(applied.duration_rounds, 2);
        assert_eq!(
            applied.magnitude,
            Some(20.0),
            "explicit 20% kept though equal to default"
        );
        assert!(
            !serde_json::to_string(storm)
                .unwrap()
                .contains("chance_scope")
        );
    }
}

#[test]
fn explicit_magnitudes_prevail_over_registry_defaults() {
    let stats = pack().snapshot().stats.clone();
    let bond = stats.status("status:bond").unwrap();
    assert_eq!(bond.default_magnitude, Some(35.0));
    assert_eq!(bond.magnitude(Some(20.0)), Some(20.0));
    assert_eq!(
        bond.modifiers(Some(20.0)),
        [
            (StatId("stat:control_resistance".into()), 20.0, None),
            (
                StatId("stat:block_rate".into()),
                20.0,
                Some(CapPolicy::CanExceedCap)
            ),
            (StatId("stat:avoid_injury".into()), 20.0, None),
        ]
    );
    let strong = stats.status("status:strong").unwrap();
    assert_eq!(strong.default_magnitude, None);
    assert!(
        strong.modifiers(None).is_empty(),
        "no default to fall back on"
    );
    assert_eq!(
        strong.modifiers(Some(20.0)),
        [
            (StatId("stat:avoid_injury".into()), 20.0, None),
            (StatId("stat:final_damage_reduction".into()), 20.0, None),
        ]
    );
    let storm = stats.status("status:chaotic_storm").unwrap();
    assert_eq!(
        storm.modifiers(Some(20.0)),
        [
            (StatId("stat:attack".into()), -20.0, None),
            (StatId("stat:physical_defense".into()), -20.0, None),
            (StatId("stat:strategy_defense".into()), -20.0, None),
        ]
    );
    let interchange = stats.status("Shielding State").unwrap();
    assert_eq!(interchange.id, "status:position_interchange");
    assert_eq!(stats.status("Amenotejikara").unwrap().id, interchange.id);
    for id in [
        "status:bond",
        "status:strong",
        "status:chaotic_storm",
        "status:position_interchange",
    ] {
        assert_eq!(
            stats.status(id).unwrap().removal_policy,
            Some(RemovalPolicy::Uncleansable),
            "{id}"
        );
    }
}

#[test]
fn damage_taken_reduction_is_final_damage_reduction_with_registered_aliases_only() {
    let stats = pack().snapshot().stats.clone();
    let reduction = stats
        .stats
        .iter()
        .find(|s| s.id.0 == "stat:final_damage_reduction")
        .unwrap();
    assert_eq!(reduction.aliases, ["Damage taken reduction"]);
    let control = stats
        .stats
        .iter()
        .find(|s| s.id.0 == "stat:control_resistance")
        .unwrap();
    for wording in [
        "Decrease the success rate of enemy's control skills",
        "Decrease the success rate of enemy\u{2019}s control skills",
    ] {
        assert!(control.aliases.iter().any(|a| a == wording), "{wording}");
    }
    let mut ids: Vec<_> = stats.stats.iter().map(|s| &s.id.0).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), stats.stats.len(), "no duplicate stat concepts");
    // The set uses the canonical stats, never a new or duplicated one.
    let text = document(SET).to_string();
    assert!(text.contains("stat:final_damage_reduction"));
    assert!(!text.contains("stat:cc_resistance") && !text.contains("damage_taken"));
    assert!(!text.contains("stat:final_damage_received"));
}

#[test]
fn source_display_and_effects_remain_separate_and_round_trip_losslessly() {
    let d = izanami();
    let (pairs, full) = stage(&d, "BASE");
    let power = pair(&pairs, AttributeFamily::Power);
    assert_eq!(
        power.source_text.as_deref().unwrap(),
        "Decrease the success rate of enemy's control skills+30%\nDamage taken reduction+20%\nWeaken enemy\u{2019}s ATK +20%"
    );
    assert_eq!(
        power.display_text.as_deref().unwrap(),
        "CC Resistance +30%. Final Damage Reduction +20%. Weaken Enemy Attack +20%."
    );
    assert_ne!(power.source_text, power.display_text);
    assert_eq!(
        full.source_text.as_deref().unwrap(),
        "Decrease the success rate of enemy's control skills+5%\nWeaken enemy's ATK+5%\nAfter a skill, makes enemies Assaulters enter Chaotic Storm state(20%) for 2 rounds"
    );
    let force = pair(&stage(&d, "R1").0, AttributeFamily::Force).clone();
    assert!(force.source_text.unwrap().contains("HP+30%"));
    assert!(force.display_text.unwrap().contains("HP +30%"));
    // R1 8-piece is its own explicit snapshot with its own source text.
    let (_, r1_full) = stage(&d, "R1");
    assert_eq!(r1_full.stage.0, "R1");
    assert_eq!(r1_full.source_text, full.source_text);
    // Typed parsing keeps the textual/provenance fields and scopes (numbers are covered by the\n    // value tests above; serde re-encodes 40 as 40.0).
    let original = document(SET);
    let parsed = serde_json::to_value(parse_content(&original.to_string()).unwrap()).unwrap();
    for pointer in [
        "/name",
        "/variants/0/editorial_notes",
        "/pair_bonuses/0/source_text",
        "/pair_bonuses/0/display_text",
        "/pair_bonuses/0/editorial_notes",
        "/pair_bonuses/0/effects/1/chance_scope",
        "/variants/0/pair_bonuses/1/effects/1/chance_scope",
        "/variants/0/full_set_bonus/source_text",
    ] {
        assert_eq!(
            parsed.pointer(pointer),
            original.pointer(pointer),
            "{pointer}"
        );
        assert!(original.pointer(pointer).is_some(), "{pointer}");
    }
}

fn chance_effects(value: &Value, found: &mut Vec<(String, Option<String>)>) {
    match value {
        Value::Object(map) => {
            if map.contains_key("trigger") && map.contains_key("actions") {
                let scope = map.get("chance_scope").and_then(Value::as_str);
                match map.get("chance").filter(|c| !c.is_null()) {
                    Some(_) => found.push((
                        map["id"].as_str().unwrap().to_owned(),
                        scope.map(str::to_owned),
                    )),
                    None => assert!(scope.is_none(), "chance_scope without chance"),
                }
            }
            map.values().for_each(|v| chance_effects(v, found));
        }
        Value::Array(items) => items.iter().for_each(|v| chance_effects(v, found)),
        _ => {}
    }
}

#[test]
fn chance_scope_is_typed_confirmed_only_and_never_invented() {
    let scopes = |id: &str| {
        let mut found = vec![];
        chance_effects(&document(id), &mut found);
        found
    };
    // Confirmed per-activation effects keep their scope through the typed field.
    let guren = scopes("accessory_set:guren");
    assert_eq!(guren.len(), 5);
    assert!(
        guren
            .iter()
            .all(|(_, s)| s.as_deref() == Some("PER_ACTIVATION"))
    );
    let typed_guren = pack()
        .snapshot()
        .contents
        .iter()
        .find_map(|c| match c {
            Content::AccessorySetDefinition(d) if d.id.0 == "accessory_set:guren" => {
                Some(d.clone())
            }
            _ => None,
        })
        .unwrap();
    let with_chance: Vec<_> = typed_guren
        .pair_bonuses
        .iter()
        .flat_map(|p| &p.effects)
        .filter(|e| e.chance.is_some())
        .collect();
    assert_eq!(with_chance.len(), 5);
    assert!(
        with_chance
            .iter()
            .all(|e| e.chance_scope == Some(ChanceScope::PerActivation))
    );
    // Izanami: exactly the two confirmed per-target effects per stage.
    let izanami = scopes(SET);
    assert_eq!(izanami.len(), 4);
    assert!(
        izanami
            .iter()
            .all(|(_, s)| s.as_deref() == Some("PER_TARGET"))
    );
    // Legacy chance effects without a confirmed granularity stay unscoped.
    for id in ["ninja:kamado_nezuko", "ninja:shodai_hokage"] {
        let found = scopes(id);
        assert!(!found.is_empty(), "{id}");
        assert!(found.iter().all(|(_, s)| s.is_none()), "{id}");
    }
}

#[test]
fn chance_scope_requires_a_chance_and_a_known_value() {
    let doc = document(SET);
    let mut ok = doc.clone();
    assert!(parse_content(&ok.to_string()).is_ok());
    // No scope on an effect without chance.
    ok["pair_bonuses"][2]["effects"][1]["chance_scope"] = json!("PER_TARGET");
    assert!(parse_content(&ok.to_string()).is_err());
    // Unknown granularity.
    let mut unknown = doc.clone();
    unknown["pair_bonuses"][0]["effects"][1]["chance_scope"] = json!("PER_HIT");
    assert!(parse_content(&unknown.to_string()).is_err());
    // A scope moves independently of the number: PER_ACTIVATION is equally valid here.
    let mut other = doc;
    other["pair_bonuses"][0]["effects"][1]["chance_scope"] = json!("PER_ACTIVATION");
    let Content::AccessorySetDefinition(d) = parse_content(&other.to_string()).unwrap() else {
        panic!("accessory")
    };
    assert_eq!(
        d.pair_bonuses[0].effects[1].chance_scope,
        Some(ChanceScope::PerActivation)
    );
}

#[test]
fn structured_effects_distinguish_per_target_from_per_activation() {
    let izanami = detail(SET, ContentKind::AccessorySetDefinition);
    for variant in &izanami.player.variants {
        let chances: Vec<_> = variant
            .effects
            .iter()
            .filter(|r| r.chance != "Not specified")
            .map(|r| r.chance.as_str())
            .collect();
        assert_eq!(chances, ["40% · per target", "40% · per target"]);
        assert!(
            variant
                .effects
                .iter()
                .filter(|r| r.trigger == "On Skill" && r.chance == "Not specified")
                .count()
                >= 2,
            "Position Interchange and Chaotic Storm show no chance"
        );
    }
    let guren = detail("accessory_set:guren", ContentKind::AccessorySetDefinition);
    let chances: Vec<_> = guren
        .player
        .effects
        .iter()
        .filter(|r| r.chance != "Not specified")
        .map(|r| r.chance.clone())
        .collect();
    assert!(!chances.is_empty());
    assert!(chances.iter().all(|c| c.ends_with("% · per activation")));
    // Unscoped legacy chances are not decorated.
    let nezuko = detail("ninja:kamado_nezuko", ContentKind::NinjaDefinition);
    let plain: Vec<_> = nezuko
        .player
        .effects
        .iter()
        .filter(|r| r.chance != "Not specified")
        .collect();
    assert!(!plain.is_empty());
    assert!(plain.iter().all(|r| !r.chance.contains("per ")));
}

#[test]
fn static_evaluation_sums_full_set_contributions_and_keeps_events_unexecuted() {
    let pack = pack();
    let d = izanami();
    let owner = Actor {
        gender: None,
        actor_id: "owner".into(),
        team: "A".into(),
        character_id: "test:owner".into(),
        role: NinjaRole::Support,
        combat_type: None,
        nature: Nature::None,
        character_group_ids: vec![],
        is_main_character: false,
        active: true,
        alive: true,
    };
    let order = [Stage("BASE".into()), Stage("R1".into())];
    for (name, force, power, expected) in [
        (
            "BASE",
            136000.0,
            1360000.0,
            [
                ("stat:control_resistance", 125.0),
                ("stat:hp", 25.0),
                ("stat:strategy_defense", 25.0),
                ("stat:physical_defense", 25.0),
                ("stat:avoid_injury", 20.0),
                ("stat:final_damage_reduction", 20.0),
                ("stat:weaken_enemy_attack", 25.0),
            ],
        ),
        (
            "R1",
            139000.0,
            1390000.0,
            [
                ("stat:control_resistance", 125.0),
                ("stat:hp", 30.0),
                ("stat:strategy_defense", 30.0),
                ("stat:physical_defense", 30.0),
                ("stat:avoid_injury", 25.0),
                ("stat:final_damage_reduction", 25.0),
                ("stat:weaken_enemy_attack", 25.0),
            ],
        ),
    ] {
        let pieces: Vec<_> = d
            .pieces
            .iter()
            .map(|p| EquippedPiece {
                piece_id: p.id.clone(),
                stage: Stage(name.into()),
            })
            .collect();
        let result = evaluate_static(&EvaluationContext {
            actors: std::slice::from_ref(&owner),
            ninjas: &[],
            equipment: &[],
            accessories: &[AccessoryLoadout {
                definition: &d,
                owner: &owner.actor_id,
                pieces: &pieces,
                stage_order: &order,
            }],
            stats: &pack.snapshot().stats,
        })
        .unwrap();
        let total = |stat: &str, op| result.total(&owner.actor_id, &StatId(stat.into()), op);
        assert_eq!(total("stat:force", Operation::AddFlat), force, "{name}");
        assert_eq!(total("stat:chakra", Operation::AddFlat), force, "{name}");
        assert_eq!(total("stat:agility", Operation::AddFlat), force, "{name}");
        assert_eq!(total("stat:power", Operation::AddFlat), power, "{name}");
        for (stat, value) in expected {
            assert_eq!(
                total(stat, Operation::AddPercentPoints),
                value,
                "{name} {stat}"
            );
        }
        // Bond, Strong, Position Interchange and Chaotic Storm are granted, not executed.
        assert_eq!(result.excluded_triggers.get("ON_SKILL"), Some(&4), "{name}");
        assert_eq!(
            total("stat:block_rate", Operation::AddPercentPoints),
            0.0,
            "{name}"
        );
    }
}
