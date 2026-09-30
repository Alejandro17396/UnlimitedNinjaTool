//! M5E: Saved Equipment and Accessory Loadouts at the application level, against the reference
//! catalogue and the storage-independent repository. The SQLite adapter has its own tests.
use application::{
    AppResult, accessory_build,
    catalogue::*,
    desktop::reference_catalogue,
    equipment_build,
    saved_loadouts::{self, SavedLoadoutDto},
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
fn equipment_piece(set: &str, slot: &str, weapon: &str) -> String {
    let kind = if slot == "weapon" { weapon } else { slot };
    format!("equipment_piece:{set}_{kind}")
}
/// Entries are (slot, set, stage); the weapon is a kunai unless `weapon` says otherwise.
fn equipment(entries: &[(&str, &str, &str)], weapon: &str) -> ManualEquipmentLoadout {
    let mut v = json!({});
    for (slot, set, stage) in entries {
        v[slot] = json!({"set_id": format!("equipment_set:{set}"),
            "piece_id": equipment_piece(set, slot, weapon), "stage": stage});
    }
    serde_json::from_value(v).unwrap()
}
fn full_equipment(set: &str, stage: &str) -> ManualEquipmentLoadout {
    let entries: Vec<_> = EQUIPMENT_SLOTS.iter().map(|s| (*s, set, stage)).collect();
    equipment(&entries, "kunai")
}
fn accessory(entries: &[(&str, &str, &str)]) -> ManualAccessoryLoadout {
    let mut v = json!({});
    for (slot, set, stage) in entries {
        v[slot] = json!({"set_id": format!("accessory_set:{set}"),
            "piece_id": format!("accessory_piece:{set}_{slot}"), "stage": stage});
    }
    serde_json::from_value(v).unwrap()
}
fn full_accessory(set: &str, stage: &str) -> ManualAccessoryLoadout {
    let entries: Vec<_> = ACCESSORY_SLOTS.iter().map(|s| (*s, set, stage)).collect();
    accessory(&entries)
}
fn json_of<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap()
}
fn slot<'a>(dto: &'a SavedLoadoutDto, name: &str) -> &'a saved_loadouts::SlotDto {
    dto.slots
        .iter()
        .find(|s| s.slot == name.to_uppercase())
        .unwrap()
}
fn id(dto: &SavedLoadoutDto) -> SavedLoadoutId {
    SavedLoadoutId(dto.id)
}

// ---- Equipment ---------------------------------------------------------------------------

#[test]
fn equipment_create_complete_reports_six_of_six_and_a_summary_computed_by_rust() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let l = equipment(
        &[
            ("weapon", "iron_will", "BASE"),
            ("armor", "iron_will", "R2"),
            ("headband", "iron_will", "BASE"),
            ("cloak", "iron_will", "BASE"),
            ("boots", "izanami", "R1"),
            ("belt", "izanami", "R1"),
        ],
        "kunai",
    );
    let dto = saved_loadouts::create(&mut users, &repo, "  Iron Will 4+2 ", &l, T0).unwrap();
    assert_eq!(
        (dto.kind, dto.name.as_str()),
        ("equipment", "Iron Will 4+2")
    );
    assert_eq!((dto.equipped, dto.total, dto.complete), (6, 6, true));
    assert_eq!(
        (dto.status, dto.can_apply, dto.issue_count),
        ("READY", true, 0)
    );
    assert_eq!((dto.created_at.as_str(), dto.updated_at.as_str()), (T0, T0));
    let summary: Vec<_> = dto
        .summary
        .iter()
        .map(|s| (s.text.as_str(), s.detail.as_deref().unwrap()))
        .collect();
    assert_eq!(
        summary,
        [("Iron Will ×4", "BASE, R2"), ("Izanami ×2", "R1")]
    );
    assert_eq!(
        slot(&dto, "weapon")
            .selection
            .as_ref()
            .unwrap()
            .piece_name
            .as_deref(),
        Some("Kunai")
    );
    assert_eq!(slot(&dto, "boots").selection.as_ref().unwrap().stage, "R1");
}
#[test]
fn equipment_create_partial_keeps_empty_slots_empty() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let l = equipment(
        &[
            ("weapon", "izanami", "BASE"),
            ("armor", "izanami", "BASE"),
            ("cloak", "izanami", "BASE"),
            ("belt", "izanami", "BASE"),
        ],
        "kunai",
    );
    let dto = saved_loadouts::create(&mut users, &repo, "Partial test", &l, T0).unwrap();
    assert_eq!((dto.equipped, dto.total, dto.complete), (4, 6, false));
    assert!(slot(&dto, "headband").selection.is_none());
    assert!(slot(&dto, "boots").selection.is_none());
    assert!(
        dto.can_apply,
        "an empty slot is a legitimate partial loadout"
    );
    assert_eq!(dto.slots.len(), 6);
}
#[test]
fn equipment_empty_loadout_is_rejected_everywhere() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let empty = ManualEquipmentLoadout::default();
    assert_eq!(
        error_of(saved_loadouts::create(
            &mut users, &repo, "Nothing", &empty, T0
        )),
        UserDataError::EmptyLoadout
    );
    let saved = saved_loadouts::create(
        &mut users,
        &repo,
        "One",
        &full_equipment("izanami", "BASE"),
        T0,
    )
    .unwrap();
    assert_eq!(
        error_of(saved_loadouts::update_from_current(
            &mut users,
            &repo,
            id(&saved),
            &empty,
            T1
        )),
        UserDataError::EmptyLoadout
    );
    let listed = saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, None).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].updated_at, T0, "a refused update writes nothing");
}
#[test]
fn equipment_names_are_trimmed_nonempty_and_may_repeat() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let l = full_equipment("izanami", "BASE");
    for bad in ["", "   ", "\t\n"] {
        assert!(matches!(
            error_of(saved_loadouts::create(&mut users, &repo, bad, &l, T0)),
            UserDataError::InvalidName(_)
        ));
    }
    let a = saved_loadouts::create(&mut users, &repo, "Same", &l, T0).unwrap();
    let b = saved_loadouts::create(&mut users, &repo, " Same ", &l, T1).unwrap();
    assert_ne!(a.id, b.id, "identity is the id, never the name");
    assert_eq!(a.name, b.name);
    // Both coexist and are managed independently.
    saved_loadouts::rename::<ManualEquipmentLoadout>(&mut users, &repo, id(&a), "Renamed", T2)
        .unwrap();
    let names: Vec<_> = saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, None)
        .unwrap()
        .into_iter()
        .map(|d| (d.id, d.name))
        .collect();
    assert_eq!(
        names,
        [(a.id, "Renamed".to_string()), (b.id, "Same".to_string())]
    );
    assert!(matches!(
        error_of(saved_loadouts::rename::<ManualEquipmentLoadout>(
            &mut users,
            &repo,
            id(&a),
            "  ",
            T2
        )),
        UserDataError::InvalidName(_)
    ));
}
#[test]
fn equipment_read_list_order_and_search() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let l = full_equipment("izanami", "BASE");
    let a = saved_loadouts::create(&mut users, &repo, "Jigen Speed Test", &l, T0).unwrap();
    let b = saved_loadouts::create(&mut users, &repo, "Iron Will 4+2", &l, T1).unwrap();
    let c = saved_loadouts::create(&mut users, &repo, "Partial test", &l, T2).unwrap();
    let all = saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, None).unwrap();
    assert_eq!(
        all.iter().map(|d| d.id).collect::<Vec<_>>(),
        [c.id, b.id, a.id],
        "most recently updated first"
    );
    let got = saved_loadouts::get::<ManualEquipmentLoadout>(&users, &repo, id(&b)).unwrap();
    assert_eq!(json_of(&got), json_of(&all[1]));
    let search = |q| {
        saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, Some(q))
            .unwrap()
            .into_iter()
            .map(|d| d.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(search("test"), ["Partial test", "Jigen Speed Test"]);
    assert_eq!(search("  IRON "), ["Iron Will 4+2"]);
    assert!(search("missing").is_empty());
    assert_eq!(search("   ").len(), 3, "a blank search lists everything");
    // Listing, reading and searching never change timestamps.
    assert_eq!(
        saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, None)
            .unwrap()
            .iter()
            .map(|d| d.updated_at.as_str())
            .collect::<Vec<_>>(),
        [T2, T1, T0]
    );
}
#[test]
fn equipment_rename_and_update_move_only_updated_at() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let original = full_equipment("izanami", "BASE");
    let saved =
        saved_loadouts::create(&mut users, &repo, "Jigen Speed Test", &original, T0).unwrap();
    let renamed = saved_loadouts::rename::<ManualEquipmentLoadout>(
        &mut users,
        &repo,
        id(&saved),
        "Speed",
        T1,
    )
    .unwrap();
    assert_eq!((renamed.id, renamed.name.as_str()), (saved.id, "Speed"));
    assert_eq!(
        (renamed.created_at.as_str(), renamed.updated_at.as_str()),
        (T0, T1)
    );
    assert_eq!(
        json_of(&renamed.slots),
        json_of(&saved.slots),
        "rename keeps the selections"
    );
    // "Update from current" replaces the stored selections explicitly.
    let changed = equipment(
        &[("weapon", "iron_will", "R2"), ("belt", "izanami", "R1")],
        "shuriken",
    );
    let updated =
        saved_loadouts::update_from_current(&mut users, &repo, id(&saved), &changed, T2).unwrap();
    assert_eq!(
        (
            updated.name.as_str(),
            updated.created_at.as_str(),
            updated.updated_at.as_str()
        ),
        ("Speed", T0, T2)
    );
    assert_eq!((updated.equipped, updated.complete), (2, false));
    assert_eq!(
        slot(&updated, "weapon")
            .selection
            .as_ref()
            .unwrap()
            .piece_name
            .as_deref(),
        Some("Shuriken")
    );
    assert_eq!(
        error_of(saved_loadouts::update_from_current(
            &mut users,
            &repo,
            SavedLoadoutId(999),
            &changed,
            T2
        )),
        UserDataError::NotFound(SavedLoadoutId(999))
    );
}
#[test]
fn equipment_duplicate_is_a_new_independent_identity() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let source = saved_loadouts::create(
        &mut users,
        &repo,
        "Jigen Speed Test",
        &full_equipment("izanami", "R1"),
        T0,
    )
    .unwrap();
    let copy = saved_loadouts::duplicate::<ManualEquipmentLoadout>(
        &mut users,
        &repo,
        id(&source),
        None,
        T1,
    )
    .unwrap();
    assert_ne!(copy.id, source.id);
    assert_eq!(copy.name, "Jigen Speed Test (copy)");
    assert_eq!(
        (copy.created_at.as_str(), copy.updated_at.as_str()),
        (T1, T1)
    );
    assert_eq!(json_of(&copy.slots), json_of(&source.slots));
    let named = saved_loadouts::duplicate::<ManualEquipmentLoadout>(
        &mut users,
        &repo,
        id(&source),
        Some(" Fork "),
        T2,
    )
    .unwrap();
    assert_eq!(named.name, "Fork");
    // Changing the original does not reach the copy.
    saved_loadouts::update_from_current(
        &mut users,
        &repo,
        id(&source),
        &full_equipment("iron_will", "BASE"),
        T2,
    )
    .unwrap();
    let copy_again =
        saved_loadouts::get::<ManualEquipmentLoadout>(&users, &repo, id(&copy)).unwrap();
    assert_eq!(json_of(&copy_again.slots), json_of(&copy.slots));
    assert_eq!(copy_again.updated_at, T1);
}
#[test]
fn equipment_delete_is_final_and_reports_unknown_ids() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let l = full_equipment("izanami", "BASE");
    let a = saved_loadouts::create(&mut users, &repo, "A", &l, T0).unwrap();
    let b = saved_loadouts::create(&mut users, &repo, "B", &l, T0).unwrap();
    saved_loadouts::delete::<ManualEquipmentLoadout>(&mut users, id(&a)).unwrap();
    assert_eq!(
        error_of(saved_loadouts::get::<ManualEquipmentLoadout>(
            &users,
            &repo,
            id(&a)
        )),
        UserDataError::NotFound(id(&a))
    );
    assert_eq!(
        error_of(saved_loadouts::delete::<ManualEquipmentLoadout>(
            &mut users,
            id(&a)
        )),
        UserDataError::NotFound(id(&a))
    );
    assert_eq!(
        saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, None)
            .unwrap()
            .len(),
        1
    );
    // An identity is never handed out again.
    let c = saved_loadouts::create(&mut users, &repo, "C", &l, T1).unwrap();
    assert!(c.id > b.id);
}
#[test]
fn equipment_six_slots_weapons_and_stages_round_trip_exactly() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    for weapon in ["kunai", "shuriken", "scroll"] {
        let l = equipment(
            &[
                ("weapon", "iron_will", "R2"),
                ("armor", "izanami", "R1"),
                ("headband", "yin_yang", "BASE"),
                ("cloak", "izanami", "R2"),
                ("boots", "iron_will", "BASE"),
                ("belt", "yin_yang", "R2"),
            ],
            weapon,
        );
        let saved = saved_loadouts::create(&mut users, &repo, weapon, &l, T0).unwrap();
        let applied =
            saved_loadouts::apply::<ManualEquipmentLoadout>(&users, &repo, id(&saved)).unwrap();
        assert_eq!(json_of(&applied), json_of(&l), "{weapon}");
    }
}
#[test]
fn equipment_apply_copies_exact_selections_and_partial_apply_leaves_other_slots_empty() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let partial = equipment(
        &[("armor", "izanami", "R1"), ("boots", "iron_will", "BASE")],
        "kunai",
    );
    let saved = saved_loadouts::create(&mut users, &repo, "Partial", &partial, T0).unwrap();
    let applied =
        saved_loadouts::apply::<ManualEquipmentLoadout>(&users, &repo, id(&saved)).unwrap();
    assert_eq!(json_of(&applied), json_of(&partial));
    assert!(
        applied.weapon.is_none()
            && applied.headband.is_none()
            && applied.cloak.is_none()
            && applied.belt.is_none()
    );
    // The applied value is an independent copy: editing it never touches the stored loadout.
    let mut draft = applied;
    draft.armor = None;
    let again = saved_loadouts::apply::<ManualEquipmentLoadout>(&users, &repo, id(&saved)).unwrap();
    assert!(again.armor.is_some());
    // Applying never writes.
    assert_eq!(
        saved_loadouts::get::<ManualEquipmentLoadout>(&users, &repo, id(&saved))
            .unwrap()
            .updated_at,
        T0
    );
}
/// A stored loadout the catalogue can no longer reproduce, built without going through Save
/// (which would refuse it), exactly as a future catalogue change would leave it.
fn stored_equipment(
    users: &mut InMemoryUserData,
    entries: &[(&str, &str, &str)],
) -> SavedLoadoutId {
    let l = equipment(entries, "kunai");
    SavedLoadoutRepository::<ManualEquipmentLoadout>::create(users, "Stale", &l, T0)
        .unwrap()
        .id
}
#[test]
fn equipment_invalid_references_are_reported_kept_and_block_apply() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    // Iron Will has no R1, so this can only exist if the stage disappeared from the catalogue.
    let stale = stored_equipment(
        &mut users,
        &[("armor", "iron_will", "R1"), ("boots", "izanami", "BASE")],
    );
    let dto = saved_loadouts::get::<ManualEquipmentLoadout>(&users, &repo, stale).unwrap();
    assert_eq!(
        (dto.status, dto.can_apply, dto.issue_count),
        ("NEEDS_ATTENTION", false, 1)
    );
    let armor = slot(&dto, "armor");
    assert_eq!(armor.issue.as_ref().unwrap().code, "STAGE_UNAVAILABLE");
    assert!(armor.issue.as_ref().unwrap().message.contains("R1"));
    // The stored value is shown exactly as saved; the healthy slot stays healthy.
    assert_eq!(armor.selection.as_ref().unwrap().stage, "R1");
    // The piece is still named because the catalogue knows it; only its stage is gone.
    assert_eq!(
        armor.selection.as_ref().unwrap().piece_name.as_deref(),
        Some("Armor")
    );
    assert!(slot(&dto, "boots").issue.is_none());
    assert_eq!(
        error_of(saved_loadouts::apply::<ManualEquipmentLoadout>(
            &users, &repo, stale
        )),
        UserDataError::NeedsAttention(vec![armor.issue.as_ref().unwrap().message.clone()])
    );
    // Listed and inspectable, and the persisted content is untouched by all of this.
    let listed = saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, None).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].status, "NEEDS_ATTENTION");
    let stored = SavedLoadoutRepository::<ManualEquipmentLoadout>::get(&users, stale)
        .unwrap()
        .unwrap();
    assert_eq!(stored.loadout.armor.unwrap().stage.0, "R1");
    assert_eq!(stored.updated_at, T0);
}
#[test]
fn equipment_every_kind_of_stale_reference_is_named_and_nothing_falls_back() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    type Case = (
        &'static str,
        [(&'static str, &'static str, &'static str); 1],
        &'static str,
    );
    let cases: [Case; 3] = [
        (
            "unknown set",
            [("armor", "vanished", "BASE")],
            "UNKNOWN_SET",
        ),
        (
            "unknown stage",
            [("armor", "izanami", "R9")],
            "STAGE_UNAVAILABLE",
        ),
        (
            "stage of another set",
            [("armor", "iron_will", "R1")],
            "STAGE_UNAVAILABLE",
        ),
    ];
    for (label, entries, code) in cases {
        let stale = stored_equipment(&mut users, &entries);
        let dto = saved_loadouts::get::<ManualEquipmentLoadout>(&users, &repo, stale).unwrap();
        assert_eq!(
            slot(&dto, "armor").issue.as_ref().unwrap().code,
            code,
            "{label}"
        );
        assert!(!dto.can_apply, "{label}");
    }
    // A piece that vanished from an existing set, and a piece that no longer fits the slot.
    let mut l = full_equipment("izanami", "BASE");
    l.armor.as_mut().unwrap().piece_id = "equipment_piece:izanami_gone".into();
    l.cloak = l.headband.clone(); // the headband piece in the cloak slot
    let stale =
        SavedLoadoutRepository::<ManualEquipmentLoadout>::create(&mut users, "Broken", &l, T0)
            .unwrap()
            .id;
    let dto = saved_loadouts::get::<ManualEquipmentLoadout>(&users, &repo, stale).unwrap();
    assert_eq!(
        slot(&dto, "armor").issue.as_ref().unwrap().code,
        "UNKNOWN_PIECE"
    );
    assert_eq!(
        slot(&dto, "cloak").issue.as_ref().unwrap().code,
        "SLOT_MISMATCH"
    );
    assert_eq!(dto.issue_count, 2);
    assert!(saved_loadouts::apply::<ManualEquipmentLoadout>(&users, &repo, stale).is_err());
}
#[test]
fn equipment_save_and_update_refuse_selections_the_catalogue_cannot_reproduce() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let stale = equipment(&[("armor", "iron_will", "R1")], "kunai");
    assert!(matches!(
        error_of(saved_loadouts::create(
            &mut users, &repo, "Nope", &stale, T0
        )),
        UserDataError::InvalidLoadout(_)
    ));
    let good = saved_loadouts::create(
        &mut users,
        &repo,
        "Good",
        &full_equipment("izanami", "BASE"),
        T0,
    )
    .unwrap();
    assert!(matches!(
        error_of(saved_loadouts::update_from_current(
            &mut users,
            &repo,
            id(&good),
            &stale,
            T1
        )),
        UserDataError::InvalidLoadout(_)
    ));
    let listed = saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, None).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].updated_at, T0);
    assert!(listed[0].can_apply);
}
#[test]
fn equipment_a_needs_attention_loadout_can_still_be_renamed_duplicated_and_deleted() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let stale = stored_equipment(&mut users, &[("armor", "iron_will", "R1")]);
    let renamed =
        saved_loadouts::rename::<ManualEquipmentLoadout>(&mut users, &repo, stale, "Old", T1)
            .unwrap();
    assert_eq!(renamed.status, "NEEDS_ATTENTION");
    let copy =
        saved_loadouts::duplicate::<ManualEquipmentLoadout>(&mut users, &repo, stale, None, T2)
            .unwrap();
    assert_eq!(copy.status, "NEEDS_ATTENTION");
    assert_eq!(slot(&copy, "armor").selection.as_ref().unwrap().stage, "R1");
    saved_loadouts::delete::<ManualEquipmentLoadout>(&mut users, stale).unwrap();
    assert_eq!(
        saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, None)
            .unwrap()
            .len(),
        1
    );
}
#[test]
fn equipment_applied_loadout_evaluates_exactly_like_the_same_manual_selection() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let manual = equipment(
        &[
            ("weapon", "izanami", "R2"),
            ("armor", "izanami", "R1"),
            ("headband", "izanami", "BASE"),
            ("cloak", "izanami", "R2"),
            ("boots", "iron_will", "BASE"),
            ("belt", "iron_will", "R2"),
        ],
        "kunai",
    );
    let saved = saved_loadouts::create(&mut users, &repo, "Mixed", &manual, T0).unwrap();
    let applied =
        saved_loadouts::apply::<ManualEquipmentLoadout>(&users, &repo, id(&saved)).unwrap();
    let from_saved = equipment_build::evaluate_build(&repo, &applied).unwrap();
    let from_manual = equipment_build::evaluate_build(&repo, &manual).unwrap();
    assert_eq!(json_of(&from_saved), json_of(&from_manual));
    assert!(!from_saved.active_bonuses.is_empty());
    // No evaluation result is part of what is stored or described.
    assert!(json_of(&saved).get("ledger").is_none());
}
#[test]
fn equipment_and_accessory_loadouts_never_collide() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let e = saved_loadouts::create(
        &mut users,
        &repo,
        "Shared name",
        &full_equipment("izanami", "BASE"),
        T0,
    )
    .unwrap();
    let a = saved_loadouts::create(
        &mut users,
        &repo,
        "Shared name",
        &full_accessory("izanami", "BASE"),
        T0,
    )
    .unwrap();
    assert_eq!((e.kind, a.kind), ("equipment", "accessory"));
    // Each kind numbers its own loadouts, so the same id can exist in both kinds...
    assert_eq!(e.id, a.id);
    // ...and a lookup only ever reaches its own kind.
    assert_eq!(
        saved_loadouts::list::<ManualEquipmentLoadout>(&users, &repo, None)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        saved_loadouts::list::<ManualAccessoryLoadout>(&users, &repo, None)
            .unwrap()
            .len(),
        1
    );
    saved_loadouts::delete::<ManualEquipmentLoadout>(&mut users, id(&e)).unwrap();
    assert!(saved_loadouts::get::<ManualAccessoryLoadout>(&users, &repo, id(&a)).is_ok());
    assert!(saved_loadouts::get::<ManualEquipmentLoadout>(&users, &repo, id(&e)).is_err());
}

// ---- Accessories -------------------------------------------------------------------------

#[test]
fn accessory_complete_eight_of_eight_and_pair_summary_from_the_engine_rules() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let l = accessory(&[
        ("headband", "izanami", "R1"),
        ("necklace", "izanami", "R1"),
        ("pendant", "guren", "BASE"),
        ("amulet", "guren", "BASE"),
        ("bangle", "izanami", "R1"),
        ("bracelet", "izanami", "R1"),
        ("gloves", "radiance", "BASE"),
        ("ring", "radiance", "BASE"),
    ]);
    let dto = saved_loadouts::create(&mut users, &repo, "Mixed CC build", &l, T0).unwrap();
    assert_eq!(
        (dto.kind, dto.equipped, dto.total, dto.complete),
        ("accessory", 8, 8, true)
    );
    let lines: Vec<_> = dto
        .summary
        .iter()
        .map(|s| (s.label.as_deref().unwrap(), s.text.as_str(), s.state))
        .collect();
    assert_eq!(
        lines,
        [
            ("FORCE", "Izanami R1", "SAME_SET"),
            ("CHAKRA", "Guren BASE", "SAME_SET"),
            ("AGILITY", "Izanami R1", "SAME_SET"),
            ("POWER", "Radiance BASE", "SAME_SET"),
        ]
    );
    assert!(
        slot(&dto, "necklace")
            .selection
            .as_ref()
            .unwrap()
            .piece_name
            .is_some(),
        "the piece is named by the catalogue"
    );
}
#[test]
fn accessory_partial_mixed_sets_and_stages_are_described_without_inventing_bonuses() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let l = accessory(&[
        ("headband", "izanami", "BASE"),
        ("necklace", "izanami", "R1"), // one set, two stages
        ("pendant", "guren", "BASE"),  // Chakra pair with a missing amulet
        ("bangle", "guren", "BASE"),
        ("bracelet", "radiance", "BASE"), // mixed sets in one pair
    ]);
    let dto = saved_loadouts::create(&mut users, &repo, "Partial", &l, T0).unwrap();
    assert_eq!((dto.equipped, dto.total, dto.complete), (5, 8, false));
    let by_label = |label: &str| {
        dto.summary
            .iter()
            .find(|s| s.label.as_deref() == Some(label))
            .unwrap()
    };
    assert_eq!(
        (by_label("FORCE").text.as_str(), by_label("FORCE").state),
        ("Izanami BASE / R1", "SAME_SET")
    );
    assert_eq!(
        (
            by_label("CHAKRA").state,
            by_label("CHAKRA").detail.as_deref()
        ),
        ("INCOMPLETE", Some("Pendant only"))
    );
    let mixed = by_label("AGILITY");
    assert_eq!(mixed.state, "MIXED_SETS");
    assert_eq!(mixed.text, "Guren BASE + Radiance BASE");
    assert_eq!(
        mixed.detail.as_deref(),
        Some("Different sets: no pair bonus")
    );
    assert_eq!(
        (by_label("POWER").state, by_label("POWER").text.as_str()),
        ("EMPTY", "Empty")
    );
}
#[test]
fn accessory_empty_is_rejected_and_reads_do_not_change_anything() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    assert_eq!(
        error_of(saved_loadouts::create(
            &mut users,
            &repo,
            "Nothing",
            &ManualAccessoryLoadout::default(),
            T0
        )),
        UserDataError::EmptyLoadout
    );
    assert!(
        saved_loadouts::list::<ManualAccessoryLoadout>(&users, &repo, None)
            .unwrap()
            .is_empty()
    );
}
#[test]
fn accessory_all_eight_slots_round_trip_with_mixed_sets_stages_and_unspecified() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let l = accessory(&[
        ("headband", "izanami", "R1"),
        ("necklace", "izanami", "BASE"),
        ("pendant", "senju", "UNSPECIFIED"),
        ("amulet", "senju", "UNSPECIFIED"),
        ("bangle", "guren", "BASE"),
        ("bracelet", "radiance", "BASE"),
        ("gloves", "izanami", "R1"),
        ("ring", "senju", "UNSPECIFIED"),
    ]);
    let saved = saved_loadouts::create(&mut users, &repo, "Everything", &l, T0).unwrap();
    let applied =
        saved_loadouts::apply::<ManualAccessoryLoadout>(&users, &repo, id(&saved)).unwrap();
    assert_eq!(json_of(&applied), json_of(&l));
    let senju = slot(&saved, "pendant").selection.as_ref().unwrap();
    assert_eq!(senju.stage, "UNSPECIFIED", "never rewritten as BASE");
    assert_eq!(senju.stage_label, "Stage not recorded");
    let pendant_pair = saved
        .summary
        .iter()
        .find(|s| s.label.as_deref() == Some("CHAKRA"))
        .unwrap();
    assert_eq!(pendant_pair.text, "Senju (stage not recorded)");
    // And the whole listing keeps every slot.
    let listed = saved_loadouts::list::<ManualAccessoryLoadout>(&users, &repo, None).unwrap();
    assert_eq!(
        listed[0]
            .slots
            .iter()
            .filter(|s| s.selection.is_some())
            .count(),
        8
    );
}
#[test]
fn accessory_rename_update_duplicate_delete_and_apply_exact_snapshot() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let first = full_accessory("izanami", "R1");
    let saved = saved_loadouts::create(&mut users, &repo, "CC build", &first, T0).unwrap();
    let renamed =
        saved_loadouts::rename::<ManualAccessoryLoadout>(&mut users, &repo, id(&saved), "CC", T1)
            .unwrap();
    assert_eq!(
        (renamed.created_at.as_str(), renamed.updated_at.as_str()),
        (T0, T1)
    );
    let second = accessory(&[("ring", "guren", "BASE"), ("gloves", "guren", "BASE")]);
    let updated =
        saved_loadouts::update_from_current(&mut users, &repo, id(&saved), &second, T2).unwrap();
    assert_eq!(
        (
            updated.equipped,
            updated.created_at.as_str(),
            updated.updated_at.as_str()
        ),
        (2, T0, T2)
    );
    let applied =
        saved_loadouts::apply::<ManualAccessoryLoadout>(&users, &repo, id(&saved)).unwrap();
    assert_eq!(json_of(&applied), json_of(&second));
    assert!(applied.headband.is_none(), "slots left empty stay empty");
    let copy = saved_loadouts::duplicate::<ManualAccessoryLoadout>(
        &mut users,
        &repo,
        id(&saved),
        None,
        T2,
    )
    .unwrap();
    assert_ne!(copy.id, saved.id);
    assert_eq!(copy.name, "CC (copy)");
    saved_loadouts::delete::<ManualAccessoryLoadout>(&mut users, id(&saved)).unwrap();
    assert!(saved_loadouts::get::<ManualAccessoryLoadout>(&users, &repo, id(&copy)).is_ok());
    assert!(saved_loadouts::get::<ManualAccessoryLoadout>(&users, &repo, id(&saved)).is_err());
}
#[test]
fn accessory_stage_is_never_replaced_by_another() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    // Radiance records only BASE and Senju only UNSPECIFIED: neither may be read as anything else.
    for (set, stage) in [
        ("radiance", "R1"),
        ("senju", "BASE"),
        ("izanami", "UNSPECIFIED"),
        ("guren", "R2"),
    ] {
        let l = accessory(&[("headband", set, stage)]);
        let stale =
            SavedLoadoutRepository::<ManualAccessoryLoadout>::create(&mut users, set, &l, T0)
                .unwrap()
                .id;
        let dto = saved_loadouts::get::<ManualAccessoryLoadout>(&users, &repo, stale).unwrap();
        assert_eq!(
            slot(&dto, "headband").issue.as_ref().unwrap().code,
            "STAGE_UNAVAILABLE",
            "{set} {stage}"
        );
        assert!(!dto.can_apply);
        assert!(
            dto.summary.is_empty(),
            "a loadout with issues has no summary to trust"
        );
        assert!(saved_loadouts::apply::<ManualAccessoryLoadout>(&users, &repo, stale).is_err());
    }
    let mut l = full_accessory("izanami", "BASE");
    l.ring.as_mut().unwrap().piece_id = "accessory_piece:izanami_vanished".into();
    l.amulet = l.pendant.clone(); // a pendant in the amulet slot
    let stale =
        SavedLoadoutRepository::<ManualAccessoryLoadout>::create(&mut users, "Broken", &l, T0)
            .unwrap()
            .id;
    let dto = saved_loadouts::get::<ManualAccessoryLoadout>(&users, &repo, stale).unwrap();
    assert_eq!(
        slot(&dto, "ring").issue.as_ref().unwrap().code,
        "UNKNOWN_PIECE"
    );
    assert_eq!(
        slot(&dto, "amulet").issue.as_ref().unwrap().code,
        "SLOT_MISMATCH"
    );
}
#[test]
fn accessory_applied_loadout_evaluates_exactly_like_the_same_manual_selection() {
    let (mut users, repo) = (InMemoryUserData::default(), catalogue());
    let manual = accessory(&[
        ("headband", "izanami", "R1"),
        ("necklace", "izanami", "BASE"),
        ("pendant", "guren", "BASE"),
        ("amulet", "guren", "BASE"),
        ("bangle", "guren", "BASE"),
        ("bracelet", "radiance", "BASE"),
    ]);
    let saved = saved_loadouts::create(&mut users, &repo, "Manual", &manual, T0).unwrap();
    let applied =
        saved_loadouts::apply::<ManualAccessoryLoadout>(&users, &repo, id(&saved)).unwrap();
    assert_eq!(
        json_of(&accessory_build::evaluate_build(&repo, &applied).unwrap()),
        json_of(&accessory_build::evaluate_build(&repo, &manual).unwrap())
    );
}
