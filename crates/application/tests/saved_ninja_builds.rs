//! M6.1: Saved Ninja Builds at the application level, against the reference catalogue (pack 0.6.0)
//! and the storage-independent repository. The SQLite adapter has its own tests.
use application::{
    AppResult,
    catalogue::*,
    desktop::reference_catalogue,
    ninja_build::evaluate_build,
    saved_loadouts,
    saved_ninja_builds::{self, SavedNinjaBuildDto},
    user_data::*,
};
use domain::*;
use serde_json::{Value, json};

const T0: &str = "2026-09-30T10:00:00Z";
const T1: &str = "2026-09-30T11:00:00Z";
const T2: &str = "2026-09-30T12:00:00Z";
const EQUIPMENT_SLOTS: [&str; 6] = ["weapon", "armor", "headband", "cloak", "boots", "belt"];
const ACCESSORY_SLOTS: [&str; 8] = [
    "headband", "necklace", "pendant", "amulet", "bangle", "bracelet", "gloves", "ring",
];

fn catalogue() -> InMemoryCatalogue {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    r
}
fn error_of<T: std::fmt::Debug>(result: AppResult<T>) -> UserDataError {
    result
        .unwrap_err()
        .downcast_ref::<UserDataError>()
        .expect("a user data error")
        .clone()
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
/// Natsu (Genjutsu, three awakening stages) with a scroll, six equipment pieces and eight accessories.
fn natsu() -> ManualNinjaBuild {
    build(
        "natsu_dragneel",
        Nature::Fire,
        "AW2",
        equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS),
        accessories("senju", "UNSPECIFIED", &ACCESSORY_SLOTS),
    )
}
fn bare(ninja: &str) -> ManualNinjaBuild {
    build(
        ninja,
        Nature::None,
        "BASE",
        Default::default(),
        Default::default(),
    )
}
fn id(dto: &SavedNinjaBuildDto) -> SavedNinjaBuildId {
    SavedNinjaBuildId(dto.id)
}
fn codes(dto: &SavedNinjaBuildDto) -> Vec<(&str, &str)> {
    dto.issues
        .iter()
        .map(|i| (i.scope, i.code.as_str()))
        .collect()
}

#[test]
fn save_ninja_stores_a_copy_of_the_whole_draft_and_rust_describes_it() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let dto =
        saved_ninja_builds::create(&mut users, &repo, "  Natsu scroll ", &natsu(), T0).unwrap();
    assert_eq!((dto.kind, dto.name.as_str()), ("ninja", "Natsu scroll"));
    assert_eq!(
        (dto.status, dto.can_apply, dto.issue_count),
        ("READY", true, 0)
    );
    assert_eq!((dto.created_at.as_str(), dto.updated_at.as_str()), (T0, T0));
    assert_eq!(dto.ninja.character_id, "ninja:natsu_dragneel");
    assert_eq!(dto.ninja.name.as_deref(), Some("Natsu Dragneel"));
    assert_eq!(dto.ninja.role.as_ref().unwrap().code, "SUPPORT");
    assert_eq!(dto.ninja.combat_type.as_ref().unwrap().code, "GENJUTSU");
    assert_eq!(dto.ninja.nature.code, "FIRE");
    assert_eq!(dto.ninja.awakening_stage, "AW2");
    assert_eq!(dto.ninja.awakening_label, "Awakening 2");
    assert!(dto.ninja.portrait_id.is_some());
    assert_eq!(
        (
            dto.equipment.equipped,
            dto.equipment.total,
            dto.equipment.complete
        ),
        (6, 6, true)
    );
    assert_eq!(
        (
            dto.accessories.equipped,
            dto.accessories.total,
            dto.accessories.complete
        ),
        (8, 8, true)
    );
    assert_eq!(dto.equipment.summary[0].text, "Yin-Yang ×6");
    // What is stored is the draft itself, by value.
    let stored = users.get_build(id(&dto)).unwrap().unwrap();
    assert_eq!(stored.build, natsu());
    assert_eq!(stored.name, "Natsu scroll");
}

#[test]
fn a_partial_build_and_a_ninja_alone_are_saved_as_they_are() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let ninja_only =
        saved_ninja_builds::create(&mut users, &repo, "Just Shodai", &bare("shodai_hokage"), T0)
            .unwrap();
    assert_eq!(ninja_only.status, "READY");
    assert_eq!(
        (
            ninja_only.equipment.equipped,
            ninja_only.accessories.equipped
        ),
        (0, 0)
    );
    let partial = build(
        "shodai_hokage",
        Nature::Earth,
        "BASE",
        equipment("iron_will", "BASE", "kunai", &["weapon", "armor", "belt"]),
        accessories("guren", "BASE", &["headband", "necklace"]),
    );
    let dto = saved_ninja_builds::create(&mut users, &repo, "Partial", &partial, T1).unwrap();
    assert_eq!((dto.status, dto.issue_count), ("READY", 0));
    assert_eq!(
        (
            dto.equipment.equipped,
            dto.equipment.complete,
            dto.accessories.equipped
        ),
        (3, false, 2)
    );
    let loaded = saved_ninja_builds::load(&users, &repo, id(&dto)).unwrap();
    assert_eq!(
        loaded, partial,
        "partial loadouts are not filled or trimmed"
    );
}

#[test]
fn loading_restores_exactly_what_was_saved_and_evaluates_like_the_original_draft() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let draft = natsu();
    let dto = saved_ninja_builds::create(&mut users, &repo, "Natsu", &draft, T0).unwrap();
    let loaded = saved_ninja_builds::load(&users, &repo, id(&dto)).unwrap();
    assert_eq!(loaded, draft);
    assert_eq!(loaded.profile.nature, Nature::Fire);
    assert_eq!(loaded.profile.awakening_stage.0, "AW2");
    // One calculation path: the loaded build is an ordinary draft for the existing evaluator.
    let original: Value = serde_json::to_value(evaluate_build(&repo, &draft).unwrap()).unwrap();
    let again: Value = serde_json::to_value(evaluate_build(&repo, &loaded).unwrap()).unwrap();
    assert_eq!(original, again);
    // And nothing was written by reading.
    let before = users.list_builds().unwrap();
    saved_ninja_builds::load(&users, &repo, id(&dto)).unwrap();
    saved_ninja_builds::get(&users, &repo, id(&dto)).unwrap();
    saved_ninja_builds::list(&users, &repo, None).unwrap();
    assert_eq!(users.list_builds().unwrap(), before);
}

#[test]
fn every_nature_and_awakening_choice_survives_the_round_trip() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    for nature in Nature::ALL {
        for stage in ["BASE", "AW1", "AW2"] {
            let draft = build(
                "natsu_dragneel",
                *nature,
                stage,
                Default::default(),
                Default::default(),
            );
            let dto = saved_ninja_builds::create(&mut users, &repo, "n", &draft, T0).unwrap();
            assert_eq!(
                saved_ninja_builds::load(&users, &repo, id(&dto)).unwrap(),
                draft
            );
        }
    }
}

#[test]
fn rename_update_duplicate_and_delete_follow_the_saved_loadout_rules() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let first = saved_ninja_builds::create(&mut users, &repo, "Natsu", &natsu(), T0).unwrap();
    let second = saved_ninja_builds::create(&mut users, &repo, "Natsu", &natsu(), T0).unwrap();
    assert_ne!(first.id, second.id, "names may repeat, identity is opaque");

    let renamed =
        saved_ninja_builds::rename(&mut users, &repo, id(&first), " Fire Natsu ", T1).unwrap();
    assert_eq!(renamed.name, "Fire Natsu");
    assert_eq!(
        (renamed.created_at.as_str(), renamed.updated_at.as_str()),
        (T0, T1),
        "renaming counts as a modification"
    );
    assert_eq!(
        users.get_build(id(&first)).unwrap().unwrap().build,
        natsu(),
        "renaming never touches the build"
    );

    // "Update from current" replaces the whole build and keeps name and creation time.
    let other = build(
        "otsutsuki_jigen",
        Nature::Thunder,
        "BASE",
        equipment("iron_will", "R2", "kunai", &["weapon", "armor"]),
        Default::default(),
    );
    let updated =
        saved_ninja_builds::update_from_current(&mut users, &repo, id(&first), &other, T2).unwrap();
    assert_eq!(updated.name, "Fire Natsu");
    assert_eq!(
        (updated.created_at.as_str(), updated.updated_at.as_str()),
        (T0, T2)
    );
    assert_eq!(updated.ninja.character_id, "ninja:otsutsuki_jigen");
    assert_eq!(
        saved_ninja_builds::load(&users, &repo, id(&first)).unwrap(),
        other
    );
    assert_eq!(
        saved_ninja_builds::load(&users, &repo, id(&second)).unwrap(),
        natsu(),
        "another saved build is untouched"
    );

    // Duplicate: a new identity, proposed name, no link to the original.
    let copy = saved_ninja_builds::duplicate(&mut users, &repo, id(&second), None, T1).unwrap();
    assert_eq!(copy.name, "Natsu (copy)");
    assert_eq!(
        (copy.created_at.as_str(), copy.updated_at.as_str()),
        (T1, T1)
    );
    saved_ninja_builds::update_from_current(&mut users, &repo, id(&second), &other, T2).unwrap();
    assert_eq!(
        saved_ninja_builds::load(&users, &repo, id(&copy)).unwrap(),
        natsu()
    );
    let long = "x".repeat(MAX_NAME_CHARS);
    let long_id = saved_ninja_builds::create(&mut users, &repo, &long, &natsu(), T0).unwrap();
    let long_copy =
        saved_ninja_builds::duplicate(&mut users, &repo, id(&long_id), None, T0).unwrap();
    assert!(
        long_copy.name.chars().count() <= MAX_NAME_CHARS && long_copy.name.ends_with(" (copy)")
    );

    // Delete removes only that build, for good.
    saved_ninja_builds::delete(&mut users, id(&copy)).unwrap();
    assert!(matches!(
        error_of(saved_ninja_builds::get(&users, &repo, id(&copy))),
        UserDataError::BuildNotFound(_)
    ));
    assert!(matches!(
        error_of(saved_ninja_builds::delete(&mut users, id(&copy))),
        UserDataError::BuildNotFound(_)
    ));
    let next = saved_ninja_builds::create(&mut users, &repo, "After", &natsu(), T2).unwrap();
    assert!(next.id > copy.id, "identities are never reused");
}

#[test]
fn listing_is_newest_update_first_and_searches_build_and_ninja_names() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let a =
        saved_ninja_builds::create(&mut users, &repo, "Tank", &bare("shodai_hokage"), T0).unwrap();
    saved_ninja_builds::create(&mut users, &repo, "Burst", &natsu(), T1).unwrap();
    fn names(users: &InMemoryUserData, repo: &InMemoryCatalogue, q: Option<&str>) -> Vec<String> {
        saved_ninja_builds::list(users, repo, q)
            .unwrap()
            .into_iter()
            .map(|d| d.name)
            .collect()
    }
    assert_eq!(names(&users, &repo, None), ["Burst", "Tank"]);
    assert_eq!(names(&users, &repo, Some(" TANK ")), ["Tank"]);
    assert_eq!(
        names(&users, &repo, Some("natsu")),
        ["Burst"],
        "the Ninja's own name is searchable"
    );
    assert!(names(&users, &repo, Some("nobody")).is_empty());
    saved_ninja_builds::rename(&mut users, &repo, id(&a), "Tank", T2).unwrap();
    assert_eq!(names(&users, &repo, None), ["Tank", "Burst"]);
}

#[test]
fn saving_refuses_what_the_catalogue_cannot_reproduce_and_writes_nothing() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let mut problems = |draft: ManualNinjaBuild| match error_of(saved_ninja_builds::create(
        &mut users, &repo, "Bad", &draft, T0,
    )) {
        UserDataError::InvalidBuild(problems) => problems,
        other => panic!("{other:?}"),
    };
    assert!(problems(bare("nobody"))[0].contains("no longer in the catalogue"));
    let unavailable = build(
        "shodai_hokage",
        Nature::None,
        "AW7",
        Default::default(),
        Default::default(),
    );
    assert!(problems(unavailable)[0].contains("Awakening 7"));
    let stale = build(
        "shodai_hokage",
        Nature::None,
        "BASE",
        equipment("iron_will", "R1", "kunai", &["armor"]),
        Default::default(),
    );
    assert!(problems(stale)[0].contains("stage R1"));
    assert!(matches!(
        error_of(saved_ninja_builds::create(
            &mut users,
            &repo,
            "  ",
            &natsu(),
            T0
        )),
        UserDataError::InvalidName(_)
    ));
    assert!(matches!(
        error_of(saved_ninja_builds::create(
            &mut users,
            &repo,
            &"x".repeat(81),
            &natsu(),
            T0
        )),
        UserDataError::InvalidName(_)
    ));
    assert!(users.list_builds().unwrap().is_empty());
    // Update refuses the same things and leaves the stored build as it was.
    let ok = saved_ninja_builds::create(&mut users, &repo, "Ok", &natsu(), T0).unwrap();
    assert!(matches!(
        error_of(saved_ninja_builds::update_from_current(
            &mut users,
            &repo,
            id(&ok),
            &bare("nobody"),
            T1
        )),
        UserDataError::InvalidBuild(_)
    ));
    assert_eq!(users.get_build(id(&ok)).unwrap().unwrap().build, natsu());
    assert_eq!(users.get_build(id(&ok)).unwrap().unwrap().updated_at, T0);
}

#[test]
fn an_incompatible_weapon_is_saved_flagged_and_loaded_exactly_never_corrected() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    // A kunai for a Genjutsu Ninja: the draft can legitimately be in this state.
    let draft = build(
        "natsu_dragneel",
        Nature::None,
        "BASE",
        equipment("iron_will", "BASE", "kunai", &["weapon", "armor"]),
        Default::default(),
    );
    let dto = saved_ninja_builds::create(&mut users, &repo, "Mismatch", &draft, T0).unwrap();
    assert_eq!(dto.status, "NEEDS_ATTENTION");
    assert_eq!(codes(&dto), [("EQUIPMENT", "INCOMPATIBLE_WEAPON")]);
    assert_eq!(
        dto.issues[0].message,
        "Kunai is incompatible with this Genjutsu Ninja"
    );
    assert!(dto.can_apply, "the Ninja Builder reproduces and reports it");
    let loaded = saved_ninja_builds::load(&users, &repo, id(&dto)).unwrap();
    assert_eq!(loaded, draft);
    // The builder's own evaluation reports the same issue for the loaded draft.
    let evaluated = evaluate_build(&repo, &loaded).unwrap();
    assert!(
        evaluated
            .issues
            .iter()
            .any(|i| i.code == "INCOMPATIBLE_WEAPON")
    );
}

#[test]
fn a_stored_build_the_catalogue_no_longer_knows_is_kept_flagged_and_cannot_be_loaded() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    // Written straight to the repository: what an older catalogue could have accepted.
    let stale_equipment = build(
        "shodai_hokage",
        Nature::Wind,
        "BASE",
        equipment("iron_will", "R1", "kunai", &["weapon", "armor"]),
        Default::default(),
    );
    let gone = build(
        "gone_ninja",
        Nature::Fire,
        "AW1",
        equipment("yin_yang", "BASE", "scroll", &["weapon"]),
        Default::default(),
    );
    let unavailable = build(
        "shodai_hokage",
        Nature::None,
        "AW9",
        Default::default(),
        Default::default(),
    );
    let ids: Vec<_> = [&stale_equipment, &gone, &unavailable]
        .iter()
        .map(|b| users.create_build("Stale", b, T0).unwrap().id)
        .collect();
    let listed = saved_ninja_builds::list(&users, &repo, None).unwrap();
    assert_eq!(listed.len(), 3);
    for dto in &listed {
        assert_eq!((dto.status, dto.can_apply), ("NEEDS_ATTENTION", false));
        assert!(dto.issue_count > 0);
    }
    let by_id = |i: SavedNinjaBuildId| listed.iter().find(|d| d.id == i.0).unwrap();
    assert_eq!(
        codes(by_id(ids[0])),
        [
            ("EQUIPMENT", "STAGE_UNAVAILABLE"),
            ("EQUIPMENT", "STAGE_UNAVAILABLE")
        ]
    );
    assert_eq!(codes(by_id(ids[1]))[0], ("NINJA", "UNKNOWN_NINJA"));
    let gone_dto = by_id(ids[1]);
    assert_eq!(gone_dto.ninja.name, None, "unknown to the catalogue");
    assert_eq!(gone_dto.ninja.character_id, "ninja:gone_ninja");
    assert_eq!(
        (
            gone_dto.ninja.nature.code.as_str(),
            gone_dto.ninja.awakening_stage.as_str()
        ),
        ("FIRE", "AW1"),
        "the stored choices stay visible"
    );
    assert_eq!(codes(by_id(ids[2])), [("NINJA", "AWAKENING_UNAVAILABLE")]);
    for id in &ids {
        assert!(matches!(
            error_of(saved_ninja_builds::load(&users, &repo, *id)),
            UserDataError::BuildNeedsAttention(_)
        ));
    }
    // Nothing fell back and nothing was rewritten.
    assert_eq!(
        users.get_build(ids[0]).unwrap().unwrap().build,
        stale_equipment
    );
    assert_eq!(users.get_build(ids[2]).unwrap().unwrap().build, unavailable);
    // They can still be duplicated and deleted.
    saved_ninja_builds::duplicate(&mut users, &repo, ids[1], None, T1).unwrap();
    saved_ninja_builds::delete(&mut users, ids[1]).unwrap();
}

#[test]
fn a_saved_ninja_build_is_a_copy_independent_of_saved_loadouts() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let draft = natsu();
    let loadout = SavedLoadoutRepository::<ManualEquipmentLoadout>::create(
        &mut users,
        "Scroll set",
        &draft.equipment,
        T0,
    )
    .unwrap();
    let dto = saved_ninja_builds::create(&mut users, &repo, "Natsu", &draft, T0).unwrap();
    // Saving the build created no Saved Loadout and kept no reference to the existing one.
    assert_eq!(
        SavedLoadoutRepository::<ManualEquipmentLoadout>::list(&users)
            .unwrap()
            .len(),
        1
    );
    assert!(
        SavedLoadoutRepository::<ManualAccessoryLoadout>::list(&users)
            .unwrap()
            .is_empty()
    );
    // Deleting or editing the Saved Loadout never changes the build.
    saved_loadouts::update_from_current::<ManualEquipmentLoadout>(
        &mut users,
        &repo,
        loadout.id,
        &equipment("iron_will", "BASE", "scroll", &["weapon"]),
        T1,
    )
    .unwrap();
    SavedLoadoutRepository::<ManualEquipmentLoadout>::delete(&mut users, loadout.id).unwrap();
    assert_eq!(
        saved_ninja_builds::load(&users, &repo, id(&dto)).unwrap(),
        draft
    );
    // And deleting the build never touches Saved Loadouts.
    let again = SavedLoadoutRepository::<ManualEquipmentLoadout>::create(
        &mut users,
        "Again",
        &draft.equipment,
        T1,
    )
    .unwrap();
    saved_ninja_builds::delete(&mut users, id(&dto)).unwrap();
    assert_eq!(
        SavedLoadoutRepository::<ManualEquipmentLoadout>::get(&users, again.id)
            .unwrap()
            .unwrap()
            .loadout,
        draft.equipment
    );
}

#[test]
fn the_wire_form_is_stable_and_carries_no_stats_or_catalogue_copy() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let dto = saved_ninja_builds::create(&mut users, &repo, "Natsu", &natsu(), T0).unwrap();
    let wire = serde_json::to_value(&dto).unwrap();
    let mut keys: Vec<_> = wire.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "accessories",
            "can_apply",
            "created_at",
            "equipment",
            "id",
            "issue_count",
            "issues",
            "kind",
            "name",
            "ninja",
            "status",
            "updated_at"
        ]
    );
    // A build is stored and loaded in the same form the evaluator and the frontend draft use.
    assert_eq!(
        serde_json::to_value(natsu()).unwrap()["profile"],
        json!({"character_id": "ninja:natsu_dragneel", "nature": "FIRE", "awakening_stage": "AW2"})
    );
    let text = wire.to_string().to_lowercase();
    assert!(!text.contains("final") && !text.contains("\"stats\""));
}
