use application::{catalogue::*, comparison::*, desktop::reference_catalogue, user_data::*};
use domain::*;
use engine::comparison::{Change, State};
use serde_json::{Value, json};
fn catalogue() -> CatalogueSnapshot {
    reference_catalogue().unwrap().snapshot().clone()
}
fn capture_recipe(s: &CatalogueSnapshot, r: Recipe) -> SelectionSnapshot {
    capture(
        s,
        Source::Recipe {
            recipe: Box::new(r),
            name: None,
            origin: "BUILDER".into(),
        },
        &InMemoryUserData::default(),
        "2026-10-14T10:00:00Z",
    )
    .unwrap()
}
fn set(stage: &str) -> Recipe {
    Recipe::EquipmentSet {
        set_id: "equipment_set:izanami".into(),
        stage: Stage(stage.into()),
        weapon: Some("equipment_piece:izanami_kunai".into()),
        choices: Default::default(),
    }
}
fn total(item: &Item, stat: &str, op: Operation) -> f64 {
    item.facts
        .numeric
        .iter()
        .filter(|r| r.key.stat_id.0 == stat && r.key.operation == op)
        .map(|r| r.value.unwrap())
        .sum()
}

#[test]
fn base_talent_power_keeps_known_hp_and_unknown_percentages_distinct() {
    use engine::comparison::player::Audience;
    let package = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/intake/2026-11-13-update/package");
    let catalogue = load_catalogue(&package, &package.join("catalogue.json")).unwrap();
    let s = catalogue.snapshot();
    let pick = |id: &str| {
        capture_recipe(
            s,
            Recipe::NinjaBase {
                character_id: id.into(),
                awakening_stage: Stage("BASE".into()),
            },
        )
    };
    for (id, hp, power) in [
        ("ninja:source_1351943486869344297", 80., Some(60.)),
        ("ninja:source_1351940546137948191", 150., None),
    ] {
        let result = compare(
            s,
            &Request {
                a: Some(pick(id)),
                b: Some(pick("ninja:source_1560725954488172585")),
            },
        )
        .unwrap();
        let diffs = result.differences.unwrap();
        for (stat, expected_a, expected_b) in
            [("stat:power", power, 60.), ("stat:hp", Some(hp), 50.)]
        {
            let row = diffs
                .numeric
                .iter()
                .find(|r| r.key.stat_id.0 == stat && r.key.qualifiers["target"]["side"] == "SELF")
                .unwrap();
            assert_eq!((row.a.value, row.b.value), (expected_a, Some(expected_b)));
            assert_eq!(row.delta, expected_a.map(|v| expected_b - v));
            let p = result.player.as_ref().unwrap();
            let individual: Vec<_> = p
                .individual
                .iter()
                .filter(|r| r.audience == Audience::Own && r.stat == stat)
                .collect();
            assert_eq!(individual.len(), 1);
            assert_eq!(
                (individual[0].a.value, individual[0].b.value),
                (expected_a, Some(expected_b))
            );
            if expected_a.is_none() {
                for view in [&p.individual, &p.captured, &p.potential] {
                    let row = view
                        .iter()
                        .find(|r| r.stat == stat && r.audience == Audience::Own)
                        .unwrap();
                    assert!(row.a.unknown && row.a.value.is_none());
                    assert_eq!(row.outcome, "UNKNOWN");
                }
                let profile = diffs
                    .profiles
                    .iter()
                    .find(|r| r.key.stat_id.0 == stat)
                    .unwrap();
                assert_eq!(
                    (profile.a.state, profile.a.value, profile.delta),
                    (State::Unknown, None, None)
                );
                let talent = &result.a.as_ref().unwrap().recorded_prose[0];
                assert!(
                    talent
                        .note
                        .as_deref()
                        .unwrap()
                        .contains("Power. Percentage unspecified")
                );
                assert!(
                    talent
                        .original
                        .as_ref()
                        .unwrap()
                        .text
                        .contains("force, and hp, 86% speed")
                );
            }
        }
    }
}

#[test]
fn player_views_keep_real_aw1_auras_roles_and_nominal_sources_separate() {
    use engine::comparison::player::{Audience, Row};
    let mut s = catalogue();
    for raw in [
        include_str!("../../../data/intake/package/content/ninja_source_1373338905251938404.json"),
        include_str!("../../../data/intake/package/content/ninja_source_1351953128878112869.json"),
    ] {
        s.contents.push(application::parse_content(raw).unwrap());
    }
    s.stats =
        serde_json::from_str(include_str!("../../../data/intake/package/stats.json")).unwrap();
    let pick = |id: &str| {
        capture_recipe(
            &s,
            Recipe::NinjaBase {
                character_id: id.into(),
                awakening_stage: Stage("AW1".into()),
            },
        )
    };
    let a = pick("ninja:source_1373338905251938404");
    let b = pick("ninja:source_1351953128878112869");
    let run = |a, b| {
        compare(
            &s,
            &Request {
                a: Some(a),
                b: Some(b),
            },
        )
        .unwrap()
    };
    let result = run(a.clone(), b.clone());
    let p = result.player.unwrap();
    for (links, stats, layers) in [
        (&p.captured_links, &p.captured, &p.impact_captured),
        (&p.potential_links, &p.potential, &p.impact_potential),
    ] {
        for (stat, origin, beneficiary) in [
            ("stat:avoid_injury", Audience::Own, Audience::Own),
            ("stat:avoid_injury", Audience::Allies, Audience::Allies),
            ("stat:damage_rate", Audience::Enemies, Audience::Own),
            ("stat:damage_rate", Audience::Enemies, Audience::Allies),
        ] {
            let link = links
                .iter()
                .find(|l| {
                    l.audience == origin
                        && l.beneficiary == beneficiary
                        && l.layer == "basis:DAMAGE_AVOID_DEFENSE"
                        && l.cases.iter().any(|&[i, _]| stats[i].stat == stat)
                })
                .unwrap();
            assert!(link.complete, "{stat} {origin:?} {beneficiary:?} {link:?}");
            for &[i, j] in &link.cases {
                assert_eq!(stats[i].audience, origin);
                assert_eq!(layers[j].audience, beneficiary);
                assert_eq!(layers[j].stat, link.layer);
            }
        }
    }
    fn only<'a>(rows: &'a [Row], id: &str, aud: Audience) -> &'a Row {
        let mut rs = rows.iter().filter(|r| r.stat == id && r.audience == aud);
        let r = rs.next().unwrap();
        assert!(rs.next().is_none(), "{id}");
        r
    }
    let check = |rows: &[Row], id: &str, aud, expected: (f64, f64)| {
        let r = only(rows, id, aud);
        assert_eq!(
            (r.a.value, r.b.value),
            (Some(expected.0), Some(expected.1)),
            "{id}"
        );
        assert!(!r.a.unknown && !r.b.unknown);
    };
    check(
        &p.individual,
        "stat:avoid_injury",
        Audience::Own,
        (75., 75.),
    );
    check(
        &p.individual,
        "stat:avoid_injury",
        Audience::Allies,
        (0., 40.),
    );
    check(&p.individual, "stat:hp", Audience::Allies, (40., 30.));
    check(&p.captured, "stat:avoid_injury", Audience::Own, (75., 75.));
    check(
        &p.potential,
        "stat:avoid_injury",
        Audience::Own,
        (75., 115.),
    );
    check(
        &p.captured,
        "stat:control_resistance",
        Audience::Own,
        (30., 55.),
    );
    check(
        &p.potential,
        "stat:control_resistance",
        Audience::Own,
        (55., 55.),
    );
    check(&p.captured, "stat:speed", Audience::Allies, (118., 116.));
    let other_air: Vec<_> = p
        .potential
        .iter()
        .filter(|r| r.stat == "stat:avoid_injury" && r.audience == Audience::Allies)
        .collect();
    assert_eq!(other_air.len(), 2);
    assert!(other_air[0].comparison_group.is_some());
    assert_eq!(other_air[0].comparison_group, other_air[1].comparison_group);
    assert!(!other_air[0].shared_recipient_scope);
    assert!(
        other_air
            .iter()
            .any(|r| r.a.value == Some(0.) && r.b.value == Some(40.))
    );
    assert!(
        other_air
            .iter()
            .any(|r| r.a.value == Some(0.) && r.b.value == Some(0.))
    );
    check(
        &p.impact_captured,
        "basis:DAMAGE_AVOID_DEFENSE",
        Audience::Own,
        (125., 75.),
    );
    check(
        &p.impact_potential,
        "basis:DAMAGE_AVOID_DEFENSE",
        Audience::Own,
        (125., 115.),
    );
    let impact = only(
        &p.impact_potential,
        "basis:DAMAGE_AVOID_DEFENSE",
        Audience::Own,
    );
    assert_eq!(impact.outcome, "A");
    assert_eq!(impact.a.parts.len(), 2);
    assert_eq!(impact.b.parts.len(), 2);
    assert_eq!(impact.component_values[0].iter().sum::<f64>(), 125.);
    assert_eq!(
        impact.b.natures,
        vec![Nature::Water, Nature::Earth, Nature::Thunder]
    );
    let attack: Vec<_> = p
        .captured
        .iter()
        .filter(|r| r.stat == "stat:attack" && r.audience == Audience::Enemies)
        .collect();
    assert_eq!(attack.len(), 2);
    for (rows, stat) in [
        (&p.captured, "stat:attack"),
        (&p.impact_captured, "basis:FINAL_DAMAGE_DEFENSE"),
    ] {
        let wearer = only(rows, stat, Audience::Own);
        let teammate = only(rows, stat, Audience::Allies);
        assert!(wearer.shared_recipient_scope && teammate.shared_recipient_scope);
        assert_eq!(wearer.comparison_group, teammate.comparison_group);
        assert_eq!(wearer.a.parts, teammate.a.parts);
        assert_eq!(wearer.b.parts, teammate.b.parts);
    }
    for r in attack {
        assert_eq!(r.dominance, Some("A"));
        assert_eq!(r.b.value, Some(-30.));
        if r.context.roles.contains(&NinjaRole::Support) {
            assert_eq!(r.context.roles.len(), 1);
            assert_eq!((r.a.value, r.outcome), (Some(-40.), "A"));
        } else {
            assert!(r.context.roles.contains(&NinjaRole::Vanguard));
            assert!(r.context.roles.contains(&NinjaRole::Assaulter));
            assert_eq!((r.a.value, r.outcome), (Some(-30.), "TIE"));
        }
    }
    let grant = &result.recorded_grants[1][0];
    assert_eq!(
        (&grant.stat.0, &grant.rank_stat.0, grant.value),
        (
            &"stat:hp".to_string(),
            &"stat:avoid_injury".to_string(),
            30.
        )
    );
    let mut water = b.clone();
    if let Recipe::NinjaBuild { build } = &mut water.recipe {
        build.profile.nature = Nature::Water;
    }
    let reverse = run(water, a).player.unwrap();
    check(
        &reverse.captured,
        "stat:avoid_injury",
        Audience::Own,
        (115., 75.),
    );
    assert_eq!(
        only(
            &reverse.impact_captured,
            "basis:DAMAGE_AVOID_DEFENSE",
            Audience::Own
        )
        .outcome,
        "B"
    );
}
#[test]
fn equipment_capture_is_exact_and_weapon_alternatives_are_not_summed() {
    let s = catalogue();
    let cap = capture_recipe(&s, set("R1"));
    let item = evaluate_item(&s, &cap).unwrap();
    assert_eq!(
        (item.equipped, item.total, item.source_type),
        (6, 6, "BASE")
    );
    let Recipe::EquipmentBuild { loadout } = cap.recipe else {
        panic!()
    };
    assert_eq!(
        loadout.weapon.as_ref().unwrap().piece_id.0,
        "equipment_piece:izanami_kunai"
    );
    let defs: Vec<_> = s
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::EquipmentSetDefinition(d) => Some(d),
            _ => None,
        })
        .collect();
    let raw = engine::equipment_build::evaluate_equipment_build(&loadout, &defs, &s.stats).unwrap();
    for row in &raw.summary {
        let expected: f64 = raw
            .summary
            .iter()
            .filter(|r| r.stat_id == row.stat_id && r.operation == row.operation)
            .map(|r| r.value)
            .sum();
        assert_eq!(total(&item, &row.stat_id.0, row.operation), expected);
    }
    assert!(
        materialize(
            &s,
            &Recipe::EquipmentSet {
                set_id: "equipment_set:izanami".into(),
                stage: Stage("BASE".into()),
                weapon: None,
                choices: Default::default(),
            }
        )
        .is_err()
    );
}

#[test]
fn player_impact_uses_actual_equipment_thresholds_and_accessory_pairs() {
    use engine::comparison::player::Audience;
    let s = catalogue();
    let both = |a, b| {
        compare(
            &s,
            &Request {
                a: Some(a),
                b: Some(b),
            },
        )
        .unwrap()
        .player
        .unwrap()
    };
    let full = capture_recipe(&s, set("R1"));
    let mut partial = full.clone();
    let Recipe::EquipmentBuild { loadout } = &mut partial.recipe else {
        panic!()
    };
    loadout.armor = None;
    loadout.belt = None;
    let p = both(full, partial);
    let defense = p
        .impact_captured
        .iter()
        .find(|r| r.stat == "basis:DAMAGE_AVOID_DEFENSE" && r.audience == Audience::Own)
        .unwrap();
    assert_eq!((defense.a.value, defense.b.value), (Some(40.), Some(40.)));
    assert_eq!(defense.a.parts.len(), 2);
    let offense = p
        .impact_captured
        .iter()
        .find(|r| r.stat == "basis:DAMAGE_AVOID_OFFENSE" && r.audience == Audience::Own)
        .unwrap();
    assert_eq!((offense.a.value, offense.b.value), (Some(35.), Some(0.)));
    let full = capture_recipe(
        &s,
        Recipe::AccessorySet {
            set_id: "accessory_set:izanami".into(),
            stage: Stage("R1".into()),
        },
    );
    let mut mixed = full.clone();
    let Recipe::AccessoryBuild { loadout } = &mut mixed.recipe else {
        panic!()
    };
    loadout.ring = None;
    loadout.bangle.as_mut().unwrap().stage = Stage("BASE".into());
    let p = both(full, mixed);
    for (id, b) in [
        ("basis:DAMAGE_AVOID_DEFENSE", 20.),
        ("basis:FINAL_DAMAGE_DEFENSE", 0.),
    ] {
        let r = p
            .impact_captured
            .iter()
            .find(|r| r.stat == id && r.audience == Audience::Own)
            .unwrap();
        assert_eq!((r.a.value, r.b.value), (Some(25.), Some(b)));
        assert_eq!(r.a.parts.len(), 1);
    }
}

#[test]
fn comparison_piece_hovers_reuse_builder_previews_for_the_captured_loadout() {
    let validated = reference_catalogue().unwrap();
    let s = validated.snapshot();
    let mut repository = InMemoryCatalogue::default();
    repository.replace_catalogue(&validated).unwrap();
    for stage in ["BASE", "R1", "R2"] {
        let mut cap = capture_recipe(s, set(stage));
        let Recipe::EquipmentBuild { loadout } = &mut cap.recipe else {
            panic!()
        };
        // Deliberately mixed stages: the hover must show the actual effective thresholds.
        loadout.armor.as_mut().unwrap().stage = Stage("BASE".into());
        let expected = application::equipment_build::evaluate_build(&repository, loadout).unwrap();
        let item = evaluate_item(s, &cap).unwrap();
        assert_eq!(item.piece_previews.len(), 6);
        for preview in &expected.previews {
            let key = format!("EQUIPMENT/{}", preview.slot);
            assert_eq!(json!(item.piece_previews[&key]), json!(preview));
            assert_eq!(
                item.visual_slots[&key].piece_id.as_deref(),
                Some(preview.piece_id.as_str())
            );
            assert_eq!(
                item.visual_slots[&key].stage.as_deref(),
                Some(preview.stage_label.as_str())
            );
            assert_eq!(
                preview
                    .bonuses
                    .iter()
                    .map(|b| b.required)
                    .collect::<Vec<_>>(),
                vec![2, 4, 6]
            );
        }
    }
    for stage in ["BASE", "R1"] {
        let mut cap = capture_recipe(
            s,
            Recipe::AccessorySet {
                set_id: "accessory_set:izanami".into(),
                stage: Stage(stage.into()),
            },
        );
        let Recipe::AccessoryBuild { loadout } = &mut cap.recipe else {
            panic!()
        };
        loadout.headband.as_mut().unwrap().stage = Stage("BASE".into());
        let expected = application::accessory_build::evaluate_build(&repository, loadout).unwrap();
        let item = evaluate_item(s, &cap).unwrap();
        assert_eq!(item.piece_previews.len(), 8);
        for preview in &expected.previews {
            let key = format!("ACCESSORY/{}", preview.slot);
            assert_eq!(json!(item.piece_previews[&key]), json!(preview));
            assert_eq!(
                item.visual_slots[&key].piece_id.as_deref(),
                Some(preview.piece_id.as_str())
            );
            assert_eq!(
                preview.bonuses.iter().map(|b| b.kind).collect::<Vec<_>>(),
                vec!["PAIR", "FULL_SET"]
            );
        }
    }
}
#[test]
fn partials_mixed_stages_and_unknown_references() {
    let s = catalogue();
    let mut cap = capture_recipe(&s, set("R2"));
    let Recipe::EquipmentBuild { loadout } = &mut cap.recipe else {
        panic!()
    };
    loadout.armor.as_mut().unwrap().stage = Stage("BASE".into());
    loadout.belt = None;
    let a = evaluate_item(&s, &cap).unwrap();
    assert_eq!(a.equipped, 5);
    assert!(a.facts.evaluable);
    let mut broken = cap.clone();
    let Recipe::EquipmentBuild { loadout } = &mut broken.recipe else {
        panic!()
    };
    loadout.weapon.as_mut().unwrap().piece_id = "piece:missing".into();
    let result = compare(
        &s,
        &Request {
            a: Some(cap),
            b: Some(broken),
        },
    )
    .unwrap();
    let b = result.b.unwrap();
    assert!(!b.can_open);
    assert!(!b.issues.is_empty());
    assert!(
        result
            .differences
            .unwrap()
            .numeric
            .iter()
            .all(|r| r.b.state == State::Unavailable && r.delta.is_none())
    );
}
#[test]
fn accessories_share_the_core_and_preserve_pair_and_event_semantics() {
    let s = catalogue();
    let a = capture_recipe(
        &s,
        Recipe::AccessorySet {
            set_id: "accessory_set:izanami".into(),
            stage: Stage("BASE".into()),
        },
    );
    let b = capture_recipe(
        &s,
        Recipe::AccessorySet {
            set_id: "accessory_set:izanami".into(),
            stage: Stage("R1".into()),
        },
    );
    let result = compare(
        &s,
        &Request {
            a: Some(a.clone()),
            b: Some(b),
        },
    )
    .unwrap();
    let item = result.a.unwrap();
    assert_eq!(item.equipped, 8);
    assert_eq!(item.facts.bonuses.len(), 5);
    assert!(
        item.facts
            .effects
            .iter()
            .any(|e| e.semantics["chance_scope"] == "PER_TARGET")
    );
    assert!(
        item.facts
            .effects
            .iter()
            .filter(|e| e.semantics["trigger"] != "ALWAYS")
            .all(|e| !e.reasons.is_empty())
    );
    assert!(
        compare(
            &s,
            &Request {
                a: Some(a.clone()),
                b: Some(a)
            }
        )
        .unwrap()
        .differences
        .unwrap()
        .effects
        .iter()
        .all(|e| e.change == Change::Unchanged)
    );
    let senju = capture_recipe(
        &s,
        Recipe::AccessorySet {
            set_id: "accessory_set:senju".into(),
            stage: Stage("UNSPECIFIED".into()),
        },
    );
    assert!(evaluate_item(&s, &senju).unwrap().facts.evaluable);
}
#[test]
fn saved_capture_does_not_link_or_write_and_revisions_keep_selections() {
    let mut s = catalogue();
    let mut users = InMemoryUserData::default();
    let c = capture_recipe(&s, set("BASE"));
    let Recipe::EquipmentBuild { loadout } = c.recipe else {
        panic!()
    };
    let saved = SavedLoadoutRepository::<ManualEquipmentLoadout>::create(
        &mut users,
        "saved",
        &loadout,
        "2026-10-14T10:00:00Z",
    )
    .unwrap();
    let before = SavedLoadoutRepository::<ManualEquipmentLoadout>::list(&users).unwrap();
    let captured = capture(
        &s,
        Source::Saved {
            domain: engine::comparison::Domain::Equipment,
            id: saved.id.0,
        },
        &users,
        "2026-10-14T10:01:00Z",
    )
    .unwrap();
    let after = SavedLoadoutRepository::<ManualEquipmentLoadout>::list(&users).unwrap();
    assert_eq!(json!(before), json!(after));
    let frozen = json!(captured.recipe);
    s.revision = 10;
    let item = evaluate_item(&s, &captured).unwrap();
    assert_eq!(item.catalogue.revision, 10);
    assert_eq!(json!(item.selection.recipe), frozen);
}
#[test]
fn ninja_parity_and_conditional_awakening_removal() {
    let s = catalogue();
    for name in ["natsu_dragneel", "kamado_nezuko", "shodai_hokage"] {
        let cap = capture_recipe(
            &s,
            Recipe::NinjaBase {
                character_id: format!("ninja:{name}").as_str().into(),
                awakening_stage: Stage("BASE".into()),
            },
        );
        let item = evaluate_item(&s, &cap).unwrap();
        assert!(item.facts.evaluable, "{name}");
        let Recipe::NinjaBuild { build } = &cap.recipe else {
            panic!()
        };
        let mut repository = InMemoryCatalogue::default();
        import_catalogue(&mut repository, &reference_catalogue().unwrap()).unwrap();
        let raw = application::ninja_build::evaluate_build(&repository, build)
            .unwrap()
            .raw;
        let library = application::desktop::catalogue_detail(
            &repository,
            ContentKind::NinjaDefinition,
            &build.profile.character_id.0,
        )
        .unwrap()
        .unwrap();
        assert_eq!(json!(item.recorded_prose), json!(library.player.prose));
        assert!(
            item.recorded_prose
                .iter()
                .any(|p| p.heading == "Skill" && p.original.is_some())
        );
        for row in &raw.summary {
            let expected: f64 = raw
                .summary
                .iter()
                .filter(|r| r.stat_id == row.stat_id && r.operation == row.operation)
                .map(|r| r.value)
                .sum();
            assert_eq!(total(&item, &row.stat_id.0, row.operation), expected);
        }
        let effects: Vec<Value> = item
            .facts
            .effects
            .iter()
            .map(|e| e.semantics.clone())
            .collect();
        assert!(effects.iter().any(|e| e["trigger"] != "ALWAYS"));
    }
    let a = capture_recipe(
        &s,
        Recipe::NinjaBase {
            character_id: "ninja:shodai_hokage".into(),
            awakening_stage: Stage("AW2".into()),
        },
    );
    let b = capture_recipe(
        &s,
        Recipe::NinjaBase {
            character_id: "ninja:shodai_hokage".into(),
            awakening_stage: Stage("AW3".into()),
        },
    );
    assert!(
        compare(
            &s,
            &Request {
                a: Some(a),
                b: Some(b)
            }
        )
        .unwrap()
        .differences
        .unwrap()
        .effects
        .iter()
        .any(|e| e.change == Change::Removed)
    );
}

#[test]
fn ninja_base_vs_full_build_and_build_vs_build_keep_the_entire_recipe() {
    let s = catalogue();
    let a = capture_recipe(
        &s,
        Recipe::NinjaBase {
            character_id: "ninja:shodai_hokage".into(),
            awakening_stage: Stage("AW2".into()),
        },
    );
    let Recipe::EquipmentBuild { loadout: equipment } = materialize(&s, &set("R1")).unwrap() else {
        panic!()
    };
    let Recipe::AccessoryBuild {
        loadout: accessories,
    } = materialize(
        &s,
        &Recipe::AccessorySet {
            set_id: "accessory_set:izanami".into(),
            stage: Stage("R1".into()),
        },
    )
    .unwrap()
    else {
        panic!()
    };
    let build = ManualNinjaBuild {
        pvp: None,
        profile: ProfileNinja {
            character_id: "ninja:shodai_hokage".into(),
            awakening_stage: Stage("AW2".into()),
            nature: Nature::Earth,
            opponent: None,
        },
        equipment,
        accessories,
    };
    let b = capture_recipe(
        &s,
        Recipe::NinjaBuild {
            build: Box::new(build.clone()),
        },
    );
    let result = compare(
        &s,
        &Request {
            a: Some(a),
            b: Some(b.clone()),
        },
    )
    .unwrap();
    assert_eq!(result.a.as_ref().unwrap().source_type, "BASE");
    let full = result.b.unwrap();
    assert_eq!(
        (full.source_type, full.equipped, full.total),
        ("BUILD", 14, 14)
    );
    assert_eq!(full.metadata["nature"], "EARTH");
    assert_eq!(full.visual_name, "Shodai Hokage");
    assert!(full.asset_id.is_some());
    assert_eq!(full.visual_slots.len(), 14);
    assert!(
        full.visual_slots
            .values()
            .all(|v| v.name.is_some() && v.set_name.is_some())
    );
    assert_eq!(json!(b.recipe)["build"], json!(build));
    let mut repository = InMemoryCatalogue::default();
    import_catalogue(&mut repository, &reference_catalogue().unwrap()).unwrap();
    let raw = application::ninja_build::evaluate_build(&repository, &build)
        .unwrap()
        .raw;
    for row in &raw.summary {
        let expected: f64 = raw
            .summary
            .iter()
            .filter(|r| r.stat_id == row.stat_id && r.operation == row.operation)
            .map(|r| r.value)
            .sum();
        assert_eq!(total(&full, &row.stat_id.0, row.operation), expected);
    }
    let mut alternate = build;
    alternate.profile.nature = Nature::Fire;
    alternate.equipment.weapon = None;
    let c = capture_recipe(
        &s,
        Recipe::NinjaBuild {
            build: Box::new(alternate),
        },
    );
    let compared = compare(
        &s,
        &Request {
            a: Some(b),
            b: Some(c),
        },
    )
    .unwrap();
    assert_eq!(compared.a.unwrap().equipped, 14);
    assert_eq!(compared.b.unwrap().equipped, 13);
    let changes = compared.differences.unwrap().components;
    assert!(changes.iter().any(|c| c.change == Change::Modified
        && c.a.as_ref().is_some_and(|f| f.lineage == "NINJA/PROFILE")));
    assert!(changes.iter().any(|c| {
        c.change != Change::Unchanged
            && c.a
                .as_ref()
                .is_some_and(|f| f.lineage == "EQUIPMENT/WEAPON")
    }));
}

#[test]
fn real_ninja_coverage_is_known_even_when_the_captured_nature_is_not_eligible() {
    let mut s = catalogue();
    for raw in [
        include_str!("../../../data/intake/package/content/ninja_source_1535242673688944792.json"),
        include_str!("../../../data/intake/package/content/ninja_source_1351950795557568573.json"),
    ] {
        s.contents.push(application::parse_content(raw).unwrap());
    }
    s.stats =
        serde_json::from_str(include_str!("../../../data/intake/package/stats.json")).unwrap();
    let a = capture_recipe(
        &s,
        Recipe::NinjaBase {
            character_id: "ninja:source_1535242673688944792".into(),
            awakening_stage: Stage::default(),
        },
    );
    let b = capture_recipe(
        &s,
        Recipe::NinjaBase {
            character_id: "ninja:source_1351950795557568573".into(),
            awakening_stage: Stage::default(),
        },
    );
    let result = compare(
        &s,
        &Request {
            a: Some(a.clone()),
            b: Some(b.clone()),
        },
    )
    .unwrap();
    let rows = result.differences.unwrap().profiles;
    let resistance = rows
        .iter()
        .find(|r| r.key.stat_id.0 == "stat:resistance_to_ignore_defense")
        .unwrap();
    assert_eq!(
        (resistance.a.value, resistance.b.value, resistance.delta),
        (Some(20.), Some(45.), Some(25.))
    );
    assert_eq!(
        resistance.projection.as_ref().unwrap().status,
        engine::comparison::Comparability::DifferentCoverage
    );
    assert!(!resistance.projection.as_ref().unwrap().label.is_empty());
    assert!(
        resistance.b.parts[0].source["description"]
            .as_str()
            .unwrap()
            .contains("Hikari")
    );
    assert_eq!(json!(b.recipe)["build"]["profile"]["nature"], "NONE");
    let result = compare(
        &s,
        &Request {
            a: Some(a.clone()),
            b: Some(b.clone()),
        },
    )
    .unwrap();
    let ia = result.a.as_ref().unwrap();
    let ib = result.b.as_ref().unwrap();
    let differences = result.differences.as_ref().unwrap();
    let cc: Vec<_> = differences
        .profiles
        .iter()
        .filter(|r| r.key.stat_id.0 == "stat:control_resistance")
        .collect();
    assert_eq!(cc.len(), 1);
    assert_eq!(
        (cc[0].a.value, cc[0].b.value, cc[0].delta),
        (Some(25.), Some(25.), Some(0.))
    );
    assert!(cc[0].projection.as_ref().unwrap().has_defensive_equivalent);
    assert!(
        !differences
            .profiles
            .iter()
            .any(|r| r.key.stat_id.0 == "stat:control_rate")
    );
    let received: Vec<_> = ia
        .facts
        .numeric
        .iter()
        .filter(|r| r.key.stat_id.0 == "stat:control_resistance")
        .collect();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].value, Some(25.));
    assert!(
        received[0]
            .key
            .qualifiers
            .get("defensive_equivalence")
            .is_some()
    );
    assert_eq!(received[0].key.recipient, "SELF"); // canonical single-Ninja received ledger
    assert!(ia.facts.effects.iter().any(|e| {
        e.semantics["target"]["side"] == "ENEMY"
            && e.semantics["actions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|a| a["stat_id"] == "stat:control_rate" && a["value"] == -25.)
    }));
    let self_cc = cc[0].projection.as_ref().unwrap().self_b.as_ref().unwrap();
    assert_eq!(
        self_cc.state,
        engine::comparison::SelfEligibilityState::Configurable
    );
    assert_eq!(
        self_cc.natures,
        vec![Nature::Water, Nature::Earth, Nature::Thunder]
    );
    assert!(!self_cc.current_eligible);
    assert_eq!(ib.self_nature_options.len(), Nature::ALL.len());
    let avoid: Vec<_> = differences
        .profiles
        .iter()
        .filter(|r| {
            r.key.stat_id.0 == "stat:avoid_injury"
                && r.projection.as_ref().unwrap().audience == engine::comparison::Audience::SelfOnly
        })
        .collect();
    assert_eq!(avoid.len(), 2);
    assert!(
        avoid
            .iter()
            .any(|r| r.a.value == Some(75.) && r.b.value == Some(80.))
    );
    assert!(
        avoid
            .iter()
            .any(|r| r.a.value == Some(125.) && r.b.value == Some(80.))
    );
    let Recipe::NinjaBuild { build } = &a.recipe else {
        panic!()
    };
    let definition = s
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.id == build.profile.character_id => Some(n),
            _ => None,
        })
        .unwrap();
    let canonical =
        engine::ninja_build::evaluate_ninja(definition, &build.profile, &s.stats).unwrap();
    assert_eq!(canonical.evaluation.defensive_equivalences.len(), 1);
    assert!(canonical.evaluation.defensive_equivalences[0].universal);
    assert_eq!(
        canonical
            .ledger
            .iter()
            .filter(|c| c.entry.stat_id.0 == "stat:control_resistance")
            .count(),
        1
    );
    let identity = compare(
        &s,
        &Request {
            a: Some(a.clone()),
            b: Some(a),
        },
    )
    .unwrap();
    assert!(
        identity
            .differences
            .unwrap()
            .profiles
            .iter()
            .all(|r| r.change == Change::Unchanged)
    );
}

#[test]
fn ninja_collects_applied_immunities_from_all_three_origins_without_numeric_coercion() {
    let mut s = catalogue();
    let immunity:Effect=serde_json::from_value(json!({"id":"effect:test:immunity","trigger":"ALWAYS","resolution_timing":"IMMEDIATE","lifetime":{"type":"WHILE_SOURCE_ACTIVE"},"target":{"side":"SELF","selection":"ALL"},"conditions":[],"chance":null,"actions":[{"type":"ADD_IMMUNITY","mechanic_id":"freeze","value":null}],"calculation_support":"FULL"})).unwrap();
    for content in &mut s.contents {
        match content {
            Content::EquipmentSetDefinition(d) if d.id.0 == "equipment_set:izanami" => {
                d.set_bonuses[0].effects.push(immunity.clone())
            }
            Content::AccessorySetDefinition(d) if d.id.0 == "accessory_set:izanami" => {
                d.pair_bonuses[0].effects.push(immunity.clone())
            }
            _ => {}
        }
    }
    let gear = materialize(&s, &set("BASE")).unwrap();
    let Recipe::EquipmentBuild { loadout: equipment } = gear else {
        panic!()
    };
    let accessories = materialize(
        &s,
        &Recipe::AccessorySet {
            set_id: "accessory_set:izanami".into(),
            stage: Stage("BASE".into()),
        },
    )
    .unwrap();
    let Recipe::AccessoryBuild {
        loadout: accessories,
    } = accessories
    else {
        panic!()
    };
    let build = ManualNinjaBuild {
        pvp: None,
        profile: ProfileNinja {
            character_id: "ninja:natsu_dragneel".into(),
            nature: Nature::None,
            awakening_stage: Stage("BASE".into()),
            opponent: None,
        },
        equipment,
        accessories,
    };
    let captured = capture_recipe(
        &s,
        Recipe::NinjaBuild {
            build: Box::new(build),
        },
    );
    let item = evaluate_item(&s, &captured).unwrap();
    let origins: std::collections::BTreeSet<_> = item
        .facts
        .immunities
        .iter()
        .map(|i| i.source["origin"].as_str().unwrap())
        .collect();
    assert_eq!(
        origins,
        std::collections::BTreeSet::from(["NINJA", "EQUIPMENT", "ACCESSORY"])
    );
    assert!(item.facts.evaluable); // an incompatible weapon is flagged, not silently corrected
    assert!(
        item.facts
            .numeric
            .iter()
            .all(|n| n.key.stat_id.0 != "freeze")
    );
}

#[test]
fn frozen_catalogue_pieces_are_not_replaced_when_catalogue_slots_change() {
    let mut s = catalogue();
    let captured = capture_recipe(&s, set("BASE"));
    let frozen = json!(captured.recipe);
    for c in &mut s.contents {
        if let Content::EquipmentSetDefinition(d) = c
            && d.id.0 == "equipment_set:izanami"
        {
            d.pieces.retain(|p| p.slot != EquipmentSlot::Armor);
        }
    }
    s.revision += 1;
    let item = evaluate_item(&s, &captured).unwrap();
    assert_eq!(json!(item.selection.recipe), frozen);
    assert!(!item.can_open);
    assert!(!item.facts.evaluable);
}

#[test]
fn mixed_accessory_stages_and_sets_use_canonical_pair_states() {
    let s = catalogue();
    let mut cap = capture_recipe(
        &s,
        Recipe::AccessorySet {
            set_id: "accessory_set:izanami".into(),
            stage: Stage("R1".into()),
        },
    );
    let Recipe::AccessoryBuild { loadout } = &mut cap.recipe else {
        panic!()
    };
    loadout.necklace.as_mut().unwrap().stage = Stage("BASE".into());
    let item = evaluate_item(&s, &cap).unwrap();
    let pair = item
        .facts
        .bonuses
        .iter()
        .find(|p| p.lineage == "ACCESSORY/PAIR/Force")
        .unwrap();
    assert_eq!(pair.semantics["stage"], "BASE");
    let full = item
        .facts
        .bonuses
        .iter()
        .find(|p| p.lineage == "ACCESSORY/FULL_SET")
        .unwrap();
    assert_eq!(full.semantics["stage"], "BASE");
    let Recipe::AccessoryBuild { loadout } = &mut cap.recipe else {
        panic!()
    };
    loadout.necklace = Some(AccessorySelection {
        set_id: "accessory_set:senju".into(),
        piece_id: "accessory_piece:senju_necklace".into(),
        stage: Stage("UNSPECIFIED".into()),
    });
    let mixed = evaluate_item(&s, &cap).unwrap();
    let force = mixed
        .facts
        .bonuses
        .iter()
        .find(|p| p.lineage == "ACCESSORY/PAIR/Force")
        .unwrap();
    assert_eq!(force.semantics["state"], "DIFFERENT_SETS");
}

#[test]
fn library_and_build_are_distinct_sources_of_the_same_concrete_contributions_in_each_domain() {
    let s = catalogue();
    for base in [
        set("R1"),
        Recipe::AccessorySet {
            set_id: "accessory_set:izanami".into(),
            stage: Stage("R1".into()),
        },
        Recipe::NinjaBase {
            character_id: "ninja:kamado_nezuko".into(),
            awakening_stage: Stage("BASE".into()),
        },
    ] {
        let a = capture_recipe(&s, base);
        let b = capture_recipe(&s, a.recipe.clone());
        let result = compare(
            &s,
            &Request {
                a: Some(a),
                b: Some(b),
            },
        )
        .unwrap();
        assert_eq!(result.a.unwrap().source_type, "BASE");
        assert_eq!(result.b.unwrap().source_type, "BUILD");
        let differences = result.differences.unwrap();
        assert!(
            differences
                .numeric
                .iter()
                .all(|r| r.change == Change::Unchanged)
        );
        assert!(
            differences
                .effects
                .iter()
                .all(|r| r.change == Change::Unchanged)
        );
        assert!(
            differences
                .components
                .iter()
                .all(|r| r.change == Change::Unchanged)
        );
        assert!(
            differences
                .documentation
                .iter()
                .all(|r| r.change == Change::Unchanged)
        );
    }
}

#[test]
fn a_library_piece_is_exactly_one_slot_and_never_activates_a_set_bonus() {
    let s = catalogue();
    let captured = capture_recipe(
        &s,
        Recipe::EquipmentPiece {
            selection: EquipmentSelection {
                set_id: "equipment_set:izanami".into(),
                piece_id: "equipment_piece:izanami_scroll".into(),
                stage: Stage("R1".into()),
            },
        },
    );
    let item = evaluate_item(&s, &captured).unwrap();
    assert_eq!((item.equipped, item.total), (1, 6));
    assert!(item.facts.effects.is_empty());
    assert!(
        item.facts
            .bonuses
            .iter()
            .all(|b| b.semantics["state"] != "ACTIVE")
    );
    let Recipe::EquipmentBuild { loadout } = captured.recipe else {
        panic!()
    };
    assert_eq!(
        loadout.weapon.unwrap().piece_id.0,
        "equipment_piece:izanami_scroll"
    );
}

#[test]
fn non_weapon_alternatives_require_an_explicit_single_selection() {
    let mut s = catalogue();
    let alternate = "equipment_piece:izanami_alternate_armor";
    for c in &mut s.contents {
        if let Content::EquipmentSetDefinition(d) = c
            && d.id.0 == "equipment_set:izanami"
        {
            let mut p = d
                .pieces
                .iter()
                .find(|p| p.slot == EquipmentSlot::Armor)
                .unwrap()
                .clone();
            p.id = alternate.into();
            d.pieces.push(p);
        }
    }
    let mut r = set("BASE");
    assert!(materialize(&s, &r).is_err());
    let Recipe::EquipmentSet { choices, .. } = &mut r else {
        panic!()
    };
    choices.insert(EquipmentSlot::Armor, alternate.into());
    let captured = capture_recipe(&s, r);
    let item = evaluate_item(&s, &captured).unwrap();
    assert_eq!(item.equipped, 6);
    let Recipe::EquipmentBuild { loadout } = captured.recipe else {
        panic!()
    };
    assert_eq!(loadout.armor.unwrap().piece_id.0, alternate);
}

#[test]
fn changing_a_recorded_stage_can_modify_effects_even_when_catalogue_effect_ids_change() {
    let s = catalogue();
    let a = capture_recipe(&s, set("BASE"));
    let b = capture_recipe(&s, set("R1"));
    let compared = compare(
        &s,
        &Request {
            a: Some(a),
            b: Some(b),
        },
    )
    .unwrap();
    assert!(
        compared
            .differences
            .unwrap()
            .effects
            .iter()
            .any(|e| e.change == Change::Modified)
    );
}

#[test]
fn stat_direction_hints_follow_the_existing_classifier_for_the_recipient() {
    use engine::strategic::Direction;
    let s = catalogue();
    let request = Request {
        a: Some(capture_recipe(&s, set("BASE"))),
        b: Some(capture_recipe(&s, set("R1"))),
    };
    let result = compare(&s, &request).unwrap();
    let hint = result.stat_directions.get("stat:agility").unwrap();
    assert_eq!(hint.friendly, Some(Direction::Benefit));
    assert_eq!(hint.enemy, Some(Direction::Penalty));
    assert!(
        result
            .stat_directions
            .values()
            .all(|h| h.friendly.is_some() || h.enemy.is_some())
    );
}

#[test]
fn arcane_numbers_and_unregistered_charm_remain_separate_in_the_player_response() {
    use engine::strategic::Direction;
    let package =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let catalogue = load_catalogue(&package, &package.join("catalogue.json")).unwrap();
    let s = catalogue.snapshot();
    let selection = |name: &str| {
        capture_recipe(
            s,
            Recipe::EquipmentSet {
                set_id: format!("equipment_set:{name}").as_str().into(),
                stage: Stage("BASE".into()),
                weapon: Some(format!("equipment_piece:{name}_kunai").as_str().into()),
                choices: Default::default(),
            },
        )
    };
    let result = compare(
        s,
        &Request {
            a: Some(selection("arcane")),
            b: Some(selection("amenonuhoko")),
        },
    )
    .unwrap();
    let diffs = result.differences.unwrap();
    for (stat, value) in [("stat:crit_rate", 20.0), ("stat:s_attack", 35.0)] {
        let row = diffs
            .profiles
            .iter()
            .find(|r| {
                r.key.stat_id.0 == stat
                    && r.projection.as_ref().is_some_and(|p| {
                        p.audience == engine::comparison::Audience::SelfOnly
                            && p.status == engine::comparison::Comparability::Comparable
                    })
            })
            .unwrap();
        assert_eq!((row.a.state, row.a.value), (State::Applied, Some(value)));
        assert_eq!((row.b.state, row.b.value), (State::Absent, Some(0.0)));
        assert_eq!(row.delta, Some(-value));
        assert_eq!(
            result.stat_directions[stat].friendly,
            Some(Direction::Benefit)
        );
    }
    let bonus = diffs
        .bonuses
        .iter()
        .filter_map(|r| r.a.as_ref())
        .find(|f| f.lineage.ends_with("equipment_set:arcane/6"))
        .unwrap();
    let source: Value = serde_json::from_str(
        bonus.semantics["active"]["documented_mechanics_json"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    let charm = source["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["status_identity"] == "CHARM")
        .unwrap();
    assert_eq!(charm["application_mapping"], "NOT_REGISTERED");
    assert_eq!(charm["chance_percent"], 50);
    assert_eq!(charm["duration_rounds"], 2);
    assert!(
        diffs
            .effects
            .iter()
            .filter_map(|r| r.a.as_ref())
            .all(|e| e.semantics["trigger"] == "ALWAYS")
    );
}
