//! M6: the Ninja Builder use cases against the reference catalogue (pack 0.6.0). The engine has
//! its own tests for the actor, resolution and composition; these check what the application
//! presents: typed options, resolved effects, the composed evaluation and its issues.
use application::{
    catalogue::*,
    desktop::{list_catalogue, reference_catalogue},
    equipment_build,
    ninja_build::*,
};
use domain::*;
use serde_json::{Value, json};

const EQUIPMENT_SLOTS: [&str; 6] = ["weapon", "armor", "headband", "cloak", "boots", "belt"];
const ACCESSORY_SLOTS: [&str; 8] = [
    "headband", "necklace", "pendant", "amulet", "bangle", "bracelet", "gloves", "ring",
];

fn repository() -> InMemoryCatalogue {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    r
}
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
fn build(
    ninja: &str,
    nature: Nature,
    stage: &str,
    equipment: ManualEquipmentLoadout,
    accessories: ManualAccessoryLoadout,
) -> ManualNinjaBuild {
    ManualNinjaBuild {
        pvp: None,
        profile: ProfileNinja {
            opponent: None,
            character_id: format!("ninja:{ninja}").as_str().into(),
            nature,
            awakening_stage: Stage(stage.into()),
        },
        equipment,
        accessories,
    }
}
fn bare(ninja: &str, stage: &str) -> ManualNinjaBuild {
    build(
        ninja,
        Nature::None,
        stage,
        Default::default(),
        Default::default(),
    )
}
fn full_build(ninja: &str) -> ManualNinjaBuild {
    let scroll = ninja == "natsu_dragneel" || ninja == "kamado_nezuko";
    build(
        ninja,
        Nature::None,
        "BASE",
        equipment(
            "yin_yang",
            "R2",
            if scroll { "scroll" } else { "kunai" },
            &EQUIPMENT_SLOTS,
        ),
        accessories("senju", "UNSPECIFIED", &ACCESSORY_SLOTS),
    )
}
fn json_of<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap()
}
fn issue_codes(dto: &NinjaBuildDto) -> Vec<(&str, &str, Option<&str>)> {
    dto.issues
        .iter()
        .map(|i| (i.scope, i.code.as_str(), i.slot.as_deref()))
        .collect()
}

// ---- typed Ninja options --------------------------------------------------------------------

#[test]
fn the_ninja_list_carries_typed_values_next_to_the_display_labels() {
    let rows = list_catalogue(&repository(), ContentKind::NinjaDefinition).unwrap();
    assert_eq!(rows.len(), 4);
    let natsu = rows
        .iter()
        .find(|r| r.id == "ninja:natsu_dragneel")
        .unwrap();
    assert_eq!(natsu.role.as_deref(), Some("Support"));
    assert_eq!(natsu.role_code.as_deref(), Some("SUPPORT"));
    assert_eq!(natsu.combat_type.as_deref(), Some("Genjutsu"));
    assert_eq!(natsu.combat_type_code.as_deref(), Some("GENJUTSU"));
    assert_eq!(natsu.rating.as_deref(), Some("SSR"));
    assert_eq!(natsu.awakening_stages, ["BASE", "AW1", "AW2"]);
    let jigen = rows
        .iter()
        .find(|r| r.id == "ninja:otsutsuki_jigen")
        .unwrap();
    assert_eq!(
        (
            jigen.role_code.as_deref(),
            jigen.combat_type_code.as_deref()
        ),
        (Some("ASSAULTER"), Some("TAIJUTSU"))
    );
    assert_eq!(
        rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>(),
        [
            "Kamado Nezuko",
            "Natsu Dragneel",
            "Otsutsuki Jigen",
            "Shodai Hokage"
        ]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
    );
    // Sets have none of the Ninja-only fields on the wire.
    let sets = list_catalogue(&repository(), ContentKind::EquipmentSetDefinition).unwrap();
    let wire = json_of(&sets[0]);
    for key in [
        "role_code",
        "combat_type_code",
        "rating",
        "awakening_stages",
    ] {
        assert!(wire.get(key).is_none(), "{key}");
    }
}

#[test]
fn options_give_the_registered_attributes_stages_natures_and_weapon_rules() {
    let repo = repository();
    let natsu = ninja_options(&repo, &"ninja:natsu_dragneel".into()).unwrap();
    assert_eq!(natsu.name, "Natsu Dragneel");
    assert_eq!(natsu.role.code, "SUPPORT");
    assert_eq!(natsu.combat_type.as_ref().unwrap().code, "GENJUTSU");
    assert_eq!(natsu.rating.as_deref(), Some("SSR"));
    let attributes: Vec<_> = natsu
        .attributes
        .iter()
        .map(|a| (a.code, a.value, a.growth))
        .collect();
    assert_eq!(
        attributes,
        [
            ("FORCE", Some(24500.0), Some(24.5)),
            ("CHAKRA", Some(46000.0), Some(46.0)),
            ("AGILITY", Some(44500.0), Some(44.5)),
            ("POWER", Some(400000.0), Some(40.0)),
        ]
    );
    assert!(natsu.attributes.iter().all(|a| a.contributions.is_empty()));
    let stages: Vec<_> = natsu
        .awakening_stages
        .iter()
        .map(|s| (s.stage.as_str(), s.label.as_str()))
        .collect();
    assert_eq!(
        stages,
        [
            ("BASE", "No awakening"),
            ("AW1", "Awakening 1"),
            ("AW2", "Awakening 2")
        ]
    );
    assert_eq!(
        natsu
            .natures
            .iter()
            .map(|n| n.code.as_str())
            .collect::<Vec<_>>(),
        ["NONE", "FIRE", "WATER", "EARTH", "WIND", "THUNDER"]
    );
    let rule = |o: &NinjaOptionsDto, kind: &str| {
        let r = o.weapon_rules.iter().find(|r| r.kind == kind).unwrap();
        (r.compatibility, r.reason.clone())
    };
    assert_eq!(rule(&natsu, "SCROLL"), ("COMPATIBLE", None));
    assert_eq!(
        rule(&natsu, "KUNAI"),
        (
            "INCOMPATIBLE",
            Some("Kunai is incompatible with this Genjutsu Ninja".into())
        )
    );
    let jigen = ninja_options(&repo, &"ninja:otsutsuki_jigen".into()).unwrap();
    assert_eq!(rule(&jigen, "SHURIKEN"), ("COMPATIBLE", None));
    assert_eq!(
        rule(&jigen, "SCROLL").1.as_deref(),
        Some("Scroll is incompatible with this Taijutsu Ninja")
    );
    assert_eq!(jigen.weapon_rules.len(), WeaponKind::ALL.len());
    assert!(ninja_options(&repo, &"ninja:missing".into()).is_err());
}

// ---- resolved effects -----------------------------------------------------------------------

#[test]
fn resolved_effects_are_the_ones_in_force_at_the_selected_awakening() {
    let repo = repository();
    let ids = |dto: &ResolvedNinjaDto| {
        dto.talent
            .iter()
            .flat_map(|g| g.rows.iter().map(|r| r.id.clone()))
            .collect::<Vec<_>>()
    };
    let at = |stage: &str| {
        resolved_ninja(&repo, &"ninja:natsu_dragneel".into(), &Stage(stage.into())).unwrap()
    };
    let base = at("BASE");
    assert_eq!(base.stage_label, "No awakening");
    assert_eq!(base.talent.len(), 1);
    assert_eq!(base.talent[0].label, "Talent");
    let aw1 = at("AW1");
    let aw2 = at("AW2");
    assert!(
        ids(&aw1)
            .iter()
            .any(|i| i.contains("effect:natsu:aw1:enemy_debuff"))
    );
    // AW2 replaced the AW1 group: its rows come from AW2 and nothing of AW1 remains.
    assert!(
        ids(&aw2)
            .iter()
            .any(|i| i.contains("effect:natsu:aw2:enemy_debuff"))
    );
    assert!(!ids(&aw2).iter().any(|i| i.contains(":aw1:")));
    assert_eq!(aw2.talent.len(), 2);
    assert_eq!(
        aw2.talent[1].label,
        "Talent Awakening AW2 · Natsu Talent Awakening"
    );
    assert_eq!(aw2.skills.len(), 1);
    assert!(aw2.normal_attack.is_none());
    assert!(!aw2.skills[0].rows.is_empty());

    let shodai =
        resolved_ninja(&repo, &"ninja:shodai_hokage".into(), &Stage("AW3".into())).unwrap();
    assert_eq!(shodai.removed_groups.len(), 1);
    assert_eq!(shodai.removed_groups[0].stage, "AW3");
    assert!(
        shodai.removed_groups[0]
            .label
            .contains("removed by Awakening AW3")
    );
    assert!(!ids(&shodai).iter().any(|i| i.contains(":aw2:")));

    let jigen = resolved_ninja(
        &repo,
        &"ninja:otsutsuki_jigen".into(),
        &Stage("BASE".into()),
    )
    .unwrap();
    assert_eq!(
        jigen.normal_attack.as_ref().unwrap().name,
        "Sealed Cauldron"
    );
    assert!(resolved_ninja(&repo, &"ninja:natsu_dragneel".into(), &Stage("AW3".into())).is_err());
    assert!(resolved_ninja(&repo, &"ninja:missing".into(), &Stage("BASE".into())).is_err());
}

// ---- composed evaluation --------------------------------------------------------------------

#[test]
fn a_ninja_alone_is_a_valid_build_with_its_own_contributions() {
    let dto = evaluate_build(&repository(), &bare("natsu_dragneel", "BASE")).unwrap();
    assert_eq!(dto.status, "VALID");
    assert!(dto.issues.is_empty());
    assert!(dto.ninja.evaluated && dto.ninja.awakening_available);
    assert_eq!(dto.ninja.nature.code, "NONE");
    assert_eq!(dto.ninja.awakening.stage, "BASE");
    assert!(dto.ledger.iter().all(|r| r.origin == "NINJA"));
    assert!(!dto.ledger.is_empty());
    assert_eq!(
        (
            dto.equipment.equipped,
            dto.equipment.total,
            dto.equipment.complete
        ),
        (0, 6, false)
    );
    assert_eq!(
        (
            dto.accessories.equipped,
            dto.accessories.total,
            dto.accessories.complete
        ),
        (0, 8, false)
    );
    assert!(dto.equipment.evaluated && dto.accessories.evaluated);
    assert_eq!(dto.ninja.static_contributions, dto.ledger.len());
}

#[test]
fn partial_builds_are_valid_and_evaluate_what_exists() {
    let b = build(
        "natsu_dragneel",
        Nature::None,
        "BASE",
        equipment("yin_yang", "R2", "scroll", &["weapon", "armor", "belt"]),
        accessories(
            "senju",
            "UNSPECIFIED",
            &["headband", "necklace", "ring", "gloves"],
        ),
    );
    let dto = evaluate_build(&repository(), &b).unwrap();
    assert_eq!(dto.status, "VALID");
    assert_eq!((dto.equipment.equipped, dto.equipment.complete), (3, false));
    assert_eq!(
        (dto.accessories.equipped, dto.accessories.complete),
        (4, false)
    );
    let origins: std::collections::BTreeSet<_> = dto.ledger.iter().map(|r| r.origin).collect();
    assert_eq!(
        origins,
        ["ACCESSORY", "EQUIPMENT", "NINJA"].into_iter().collect()
    );
    // Two pairs are complete, two are missing pieces; the full set cannot be active.
    let pairs: Vec<_> = dto.accessories.pairs.iter().map(|p| p.state).collect();
    assert_eq!(
        pairs,
        ["ACTIVE", "MISSING_PIECES", "MISSING_PIECES", "ACTIVE"]
    );
    assert!(!dto.accessories.full_set.as_ref().unwrap().active);
    assert_eq!(dto.equipment.summary.len(), 1);
    assert_eq!(dto.equipment.summary[0].text, "Yin-Yang ×3");
}

#[test]
fn an_incompatible_weapon_makes_the_build_need_attention_without_changing_anything() {
    let repo = repository();
    let natsu_with_kunai = build(
        "natsu_dragneel",
        Nature::None,
        "BASE",
        equipment("yin_yang", "R2", "kunai", &EQUIPMENT_SLOTS),
        Default::default(),
    );
    let dto = evaluate_build(&repo, &natsu_with_kunai).unwrap();
    assert_eq!(dto.status, "NEEDS_ATTENTION");
    assert_eq!(
        issue_codes(&dto),
        [("EQUIPMENT", "INCOMPATIBLE_WEAPON", Some("WEAPON"))]
    );
    assert_eq!(
        dto.issues[0].message,
        "Kunai is incompatible with this Genjutsu Ninja"
    );
    // The loadout is still evaluated exactly as chosen and the weapon's rows are flagged.
    assert!(dto.equipment.evaluated);
    assert_eq!(dto.equipment.equipped, 6);
    let flagged: Vec<_> = dto.ledger.iter().filter(|r| r.flagged).collect();
    assert!(!flagged.is_empty());
    assert!(flagged.iter().all(|r| r.origin == "EQUIPMENT"));
    assert!(
        dto.ledger
            .iter()
            .filter(|r| !r.flagged && r.origin == "EQUIPMENT")
            .all(|r| !json_of(&r.provenance)["piece_id"]
                .as_str()
                .is_some_and(|p| p.ends_with("_kunai")))
    );
    let weapon = dto
        .equipment
        .slots
        .iter()
        .find(|s| s.slot == "WEAPON")
        .unwrap();
    assert_eq!(
        weapon.selection.as_ref().unwrap().piece_id,
        "equipment_piece:yin_yang_kunai"
    );

    // Taijutsu Ninjas refuse the Scroll; Kunai and Shuriken are fine.
    for (weapon, expected) in [("scroll", true), ("kunai", false), ("shuriken", false)] {
        let b = build(
            "shodai_hokage",
            Nature::None,
            "BASE",
            equipment("yin_yang", "R2", weapon, &["weapon"]),
            Default::default(),
        );
        let dto = evaluate_build(&repo, &b).unwrap();
        assert_eq!(dto.status == "NEEDS_ATTENTION", expected, "{weapon}");
        if expected {
            assert_eq!(
                dto.issues[0].message,
                "Scroll is incompatible with this Taijutsu Ninja"
            );
        }
    }
}

#[test]
fn switching_ninja_keeps_the_loadouts_and_surfaces_the_incompatibility() {
    let repo = repository();
    let natsu = evaluate_build(&repo, &full_build("natsu_dragneel")).unwrap();
    assert_eq!(natsu.status, "VALID");
    // The same loadouts on a Taijutsu Ninja: nothing is changed, the Scroll is reported.
    let mut other = full_build("natsu_dragneel");
    other.profile.character_id = "ninja:shodai_hokage".into();
    let shodai = evaluate_build(&repo, &other).unwrap();
    assert_eq!(shodai.status, "NEEDS_ATTENTION");
    assert_eq!(
        issue_codes(&shodai),
        [("EQUIPMENT", "INCOMPATIBLE_WEAPON", Some("WEAPON"))]
    );
    assert_eq!(
        json_of(&shodai.raw.equipment.as_ref().unwrap().loadout),
        json_of(&other.equipment)
    );
    assert_eq!(shodai.equipment.equipped, natsu.equipment.equipped);
    assert_eq!(shodai.accessories.equipped, natsu.accessories.equipped);
    let gear = |d: &NinjaBuildDto| {
        json_of(
            &d.ledger
                .iter()
                .filter(|r| r.origin != "NINJA")
                .map(|r| (&r.row.stat, &r.row.value, &r.row.source))
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(gear(&natsu), gear(&shodai));
}

#[test]
fn stale_references_are_reported_per_slot_and_never_corrected() {
    let repo = repository();
    // Yin-Yang has no R1, and "ghost" is no set at all.
    let mut gear = equipment("yin_yang", "R2", "scroll", &["weapon", "armor"]);
    gear.armor.as_mut().unwrap().stage = Stage("R1".into());
    let mut jewels = accessories("senju", "UNSPECIFIED", &["headband", "necklace"]);
    jewels.necklace.as_mut().unwrap().set_id = "accessory_set:ghost".into();
    let b = build(
        "natsu_dragneel",
        Nature::None,
        "BASE",
        gear.clone(),
        jewels.clone(),
    );
    let dto = evaluate_build(&repo, &b).unwrap();
    assert_eq!(dto.status, "NEEDS_ATTENTION");
    assert_eq!(
        issue_codes(&dto),
        [
            ("EQUIPMENT", "STAGE_UNAVAILABLE", Some("ARMOR")),
            ("ACCESSORY", "UNKNOWN_SET", Some("NECKLACE"))
        ]
    );
    assert!(
        dto.issues[0]
            .message
            .contains("stage R1 is no longer recorded")
    );
    // Neither part could be reproduced, so neither is evaluated; both stay exactly as chosen.
    assert!(!dto.equipment.evaluated && !dto.accessories.evaluated);
    assert!(dto.ledger.iter().all(|r| r.origin == "NINJA"));
    let armor = dto
        .equipment
        .slots
        .iter()
        .find(|s| s.slot == "ARMOR")
        .unwrap();
    assert_eq!(armor.selection.as_ref().unwrap().stage, "R1");
    assert_eq!(dto.equipment.equipped, 2);
    // One broken part does not hide the other.
    let b = build(
        "natsu_dragneel",
        Nature::None,
        "BASE",
        gear,
        accessories("senju", "UNSPECIFIED", &["headband", "necklace"]),
    );
    let dto = evaluate_build(&repo, &b).unwrap();
    assert_eq!(issue_codes(&dto).len(), 1);
    assert!(!dto.equipment.evaluated && dto.accessories.evaluated);
    assert!(dto.ledger.iter().any(|r| r.origin == "ACCESSORY"));
}

#[test]
fn an_awakening_that_does_not_exist_is_an_issue() {
    let repo = repository();
    let b = build(
        "nezuko_missing",
        Nature::None,
        "BASE",
        Default::default(),
        Default::default(),
    );
    assert!(evaluate_build(&repo, &b).is_err());
    let mut natsu = full_build("natsu_dragneel");
    natsu.profile.awakening_stage = Stage("AW3".into());
    let dto = evaluate_build(&repo, &natsu).unwrap();
    assert_eq!(dto.status, "NEEDS_ATTENTION");
    assert_eq!(
        issue_codes(&dto),
        [("NINJA", "AWAKENING_UNAVAILABLE", None)]
    );
    assert_eq!(
        dto.issues[0].message,
        "Awakening 3 is not an awakening stage of Natsu Dragneel"
    );
    assert!(!dto.ninja.evaluated && !dto.ninja.awakening_available);
    // The loadouts are still evaluated.
    assert!(dto.ledger.iter().any(|r| r.origin == "EQUIPMENT"));
}

#[test]
fn the_ledger_says_where_every_contribution_comes_from() {
    let repo = repository();
    let mut b = full_build("natsu_dragneel");
    b.profile.awakening_stage = Stage("AW2".into());
    b.profile.nature = Nature::Fire;
    let dto = evaluate_build(&repo, &b).unwrap();
    assert_eq!(dto.status, "VALID");
    // Ids are the positions in the composed ledger.
    assert!(
        dto.ledger
            .iter()
            .enumerate()
            .all(|(i, r)| r.row.id == i.to_string())
    );
    let of = |origin: &'static str| dto.ledger.iter().filter(move |r| r.origin == origin);
    assert!(of("NINJA").count() > 0 && of("EQUIPMENT").count() > 0 && of("ACCESSORY").count() > 0);
    // Ninja rows name the ability and the effect; awakening rows name the stage and group.
    let awakening = of("NINJA")
        .find(|r| json_of(&r.provenance)["effect_id"] == "effect:natsu:aw2:element_allies")
        .unwrap();
    let provenance = json_of(&awakening.provenance);
    assert_eq!(provenance["origin"], "NINJA");
    assert_eq!(provenance["ninja_id"], "ninja:natsu_dragneel");
    assert_eq!(provenance["ability"]["kind"], "TALENT_AWAKENING");
    assert_eq!(provenance["ability"]["stage"], "AW2");
    assert_eq!(
        awakening.row.source,
        "Natsu Dragneel · Talent Awakening AW2"
    );
    assert!(awakening.shared_scope);
    let core = of("NINJA")
        .find(|r| json_of(&r.provenance)["effect_id"] == "effect:natsu:self_core")
        .unwrap();
    assert_eq!(json_of(&core.provenance)["ability"]["kind"], "TALENT");
    assert!(!core.shared_scope);
    // Equipment and Accessory rows keep the builders' provenance and text.
    let piece = of("EQUIPMENT")
        .find(|r| json_of(&r.provenance)["piece_id"].is_string())
        .unwrap();
    assert_eq!(json_of(&piece.provenance)["stage"], "R2");
    assert!(piece.row.source.starts_with("Yin-Yang R2"));
    assert!(of("EQUIPMENT").any(|r| json_of(&r.provenance)["threshold"] == 6));
    assert!(of("ACCESSORY").any(|r| json_of(&r.provenance)["pair"] == "FORCE"));
    // The summary rows point into this ledger.
    for group in &dto.raw.summary {
        assert!(group.ledger_indices.iter().all(|i| *i < dto.ledger.len()));
    }
    assert_eq!(dto.summary.len(), dto.raw.summary.len());
}

#[test]
fn the_parts_equal_what_the_standalone_builders_show_for_the_same_selection() {
    let repo = repository();
    let b = full_build("natsu_dragneel");
    let dto = evaluate_build(&repo, &b).unwrap();
    let alone = equipment_build::evaluate_build(&repo, &b.equipment).unwrap();
    let bonuses = |v: &[equipment_build::ActiveBonusDto]| {
        v.iter()
            .map(|a| (a.set_id.0.clone(), a.threshold, a.text.stage.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        bonuses(&dto.equipment.active_bonuses),
        bonuses(&alone.active_bonuses)
    );
    assert_eq!(dto.equipment.previews.len(), alone.previews.len());
    let accessory_alone =
        application::accessory_build::evaluate_build(&repo, &b.accessories).unwrap();
    let states = |v: &[application::accessory_build::BonusStatusDto]| {
        v.iter()
            .map(|p| (p.state, p.stage.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        states(&dto.accessories.pairs),
        states(&accessory_alone.pairs)
    );
    assert_eq!(
        dto.accessories.full_set.as_ref().map(|f| f.state),
        Some(accessory_alone.full_set.state)
    );
    // Piece-level contributions are the same numbers as in the standalone ledger.
    let own: Vec<_> = dto
        .ledger
        .iter()
        .filter(|r| r.origin == "EQUIPMENT")
        .map(|r| (r.row.stat.clone(), r.row.value.clone()))
        .collect();
    let standalone: Vec<_> = alone
        .ledger
        .iter()
        .map(|r| (r.stat.clone(), r.value.clone()))
        .collect();
    assert_eq!(own, standalone);
}

#[test]
fn registered_attributes_and_static_contributions_are_shown_together_and_never_added() {
    let repo = repository();
    let b = build(
        "otsutsuki_jigen",
        Nature::None,
        "BASE",
        Default::default(),
        accessories("senju", "UNSPECIFIED", &ACCESSORY_SLOTS),
    );
    let dto = evaluate_build(&repo, &b).unwrap();
    let force = dto
        .ninja
        .attributes
        .iter()
        .find(|a| a.code == "FORCE")
        .unwrap();
    // The registered value is exactly what the catalogue records.
    assert_eq!((force.value, force.growth), (Some(44000.0), Some(44.0)));
    assert_eq!(force.stat_id, "stat:force");
    // The contributions to the same stat stay beside it, each in its own unit.
    assert!(!force.contributions.is_empty());
    let shown: Vec<_> = force
        .contributions
        .iter()
        .map(|c| c.value.as_str())
        .collect();
    assert!(
        shown
            .iter()
            .all(|v| v.starts_with('+') || v.starts_with('-'))
    );
    assert!(!shown.iter().any(|v| v.contains("44000")));
    // No row anywhere is a sum of the registered value and a contribution, and no final stat
    // exists: every stat the ledger touches is listed as not calculated.
    assert!(!dto.summary.iter().any(|c| c.value.contains("44000")));
    assert!(!dto.unresolved_stats.is_empty());
    let physical_attack = dto
        .unresolved_stats
        .iter()
        .find(|s| s.stat_id == "stat:physical_attack")
        .unwrap();
    assert_eq!(physical_attack.reason, "UNRESOLVED_FORMULA");
    assert!(physical_attack.explanation.contains("not known"));
    assert!(
        dto.raw
            .evaluation
            .final_stats
            .iter()
            .all(|s| s.value.is_none())
    );
}

#[test]
fn what_is_not_applied_is_kept_with_its_reason_and_an_explanation() {
    let repo = repository();
    let mut b = full_build("otsutsuki_jigen");
    b.equipment = equipment("yin_yang", "R2", "kunai", &EQUIPMENT_SLOTS);
    let dto = evaluate_build(&repo, &b).unwrap();
    assert_eq!(dto.status, "VALID");
    let categories: std::collections::BTreeSet<_> = dto
        .conditional_effects
        .iter()
        .flat_map(|c| c.reasons.iter().map(|r| r.category))
        .collect();
    for expected in ["FORMATION", "TRIGGER", "NORMAL_ATTACK", "SKILL"] {
        assert!(
            categories.contains(expected),
            "{expected} in {categories:?}"
        );
    }
    assert!(dto.conditional_effects.iter().all(|c| !c.reasons.is_empty()
        && c.reasons.iter().all(|r| !r.explanation.is_empty())
        && !c.rows.is_empty()));
    let origins: std::collections::BTreeSet<_> =
        dto.conditional_effects.iter().map(|c| c.origin).collect();
    assert_eq!(origins, ["EQUIPMENT", "NINJA"].into_iter().collect());
    // A Ninja effect that needs enemies or allies says so, with the engine's own code.
    let enemy = dto
        .conditional_effects
        .iter()
        .find(|c| json_of(&c.provenance)["effect_id"] == "effect:jigen:enemy_debuff")
        .unwrap();
    assert_eq!(enemy.reasons[0].code, "FORMATION_CONTEXT_REQUIRED");
    assert_eq!(enemy.reasons[0].category, "FORMATION");
    assert_eq!(enemy.source, "Otsutsuki Jigen · Talent");
    // Normal Attack actions are listed under the Normal Attack, never executed.
    let normal = dto
        .conditional_effects
        .iter()
        .find(|c| json_of(&c.provenance)["ability"]["kind"] == "NORMAL_ATTACK")
        .unwrap();
    assert!(
        normal
            .source
            .starts_with("Otsutsuki Jigen · Normal Attack · Sealed Cauldron")
    );
    assert!(
        normal
            .reasons
            .iter()
            .any(|r| r.code == "NORMAL_ATTACK_SCENARIO")
    );
    // Immunities granted by the talent are static and listed apart from the ledger.
    assert!(!dto.immunities.is_empty());
    assert!(
        dto.immunities
            .iter()
            .all(|i| i.source.starts_with("Otsutsuki Jigen"))
    );
}

#[test]
fn nature_reaches_the_evaluation_only_through_nature_selectors() {
    let repo = repository();
    let with = |ninja: &str, nature: Nature| {
        evaluate_build(
            &repo,
            &build(
                ninja,
                nature,
                "BASE",
                Default::default(),
                Default::default(),
            ),
        )
        .unwrap()
    };
    let none = with("kamado_nezuko", Nature::None);
    let water = with("kamado_nezuko", Nature::Water);
    assert_eq!(water.ninja.nature.code, "WATER");
    assert_eq!(none.ninja.nature_selector_effects, 5);
    assert!(water.ledger.len() > none.ledger.len());
    // Natsu selects by Nature only after an awakening: at BASE the choice changes nothing.
    let a = with("natsu_dragneel", Nature::None);
    let b = with("natsu_dragneel", Nature::Fire);
    assert_eq!(a.ninja.nature_selector_effects, 0);
    assert_eq!(json_of(&a.ledger), json_of(&b.ledger));
}

#[test]
fn the_evaluation_is_deterministic_and_serializes_stably() {
    let repo = repository();
    let b = full_build("natsu_dragneel");
    let first = json_of(&evaluate_build(&repo, &b).unwrap());
    let second = json_of(&evaluate_build(&repo, &b).unwrap());
    assert_eq!(first, second);
    for key in [
        "status",
        "issues",
        "ninja",
        "equipment",
        "accessories",
        "summary",
        "ledger",
        "conditional_effects",
        "immunities",
        "unresolved_stats",
        "warnings",
        "raw",
    ] {
        assert!(first.get(key).is_some(), "{key}");
    }
    // Rows are flat objects: the builders' fields plus the origin, never nested presentation.
    let row = &first["ledger"][0];
    for key in [
        "id",
        "stat",
        "value",
        "operation",
        "cap",
        "stacking",
        "source",
        "origin",
        "provenance",
        "flagged",
    ] {
        assert!(row.get(key).is_some(), "{key}");
    }
    // The draft round-trips through its wire form with no extra fields.
    let wire = json_of(&b);
    assert_eq!(
        serde_json::from_value::<ManualNinjaBuild>(wire.clone()).unwrap(),
        b
    );
    assert!(
        serde_json::from_value::<ManualNinjaBuild>(json!({"profile": wire["profile"], "extra": 1}))
            .is_err()
    );
    let minimal: ManualNinjaBuild = serde_json::from_value(json!({"profile": {
        "character_id": "ninja:natsu_dragneel", "nature": "NONE", "awakening_stage": "BASE"}}))
    .unwrap();
    assert_eq!(minimal, bare("natsu_dragneel", "BASE"));
}

#[test]
fn the_catalogue_is_only_read() {
    let repo = repository();
    let before = json_of(&repo.snapshot().unwrap().unwrap().contents);
    let _ = evaluate_build(&repo, &full_build("shodai_hokage")).unwrap();
    let _ = ninja_options(&repo, &"ninja:shodai_hokage".into()).unwrap();
    let _ = resolved_ninja(&repo, &"ninja:shodai_hokage".into(), &Stage("AW3".into())).unwrap();
    assert_eq!(before, json_of(&repo.snapshot().unwrap().unwrap().contents));
}
