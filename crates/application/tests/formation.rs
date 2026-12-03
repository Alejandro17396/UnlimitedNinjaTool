//! M11: the Formation Builder at application level, against the reference catalogue (pack 0.6.0:
//! Natsu and Nezuko are Support, Shodai and Jigen are Assaulter) with synthetic Ninjas added to a
//! copy of its snapshot for the roles and the character variants the pack does not have, and the
//! storage-independent repository for Saved Formations. The SQLite adapter has its own tests.
use application::{
    AppResult,
    catalogue::*,
    desktop::reference_catalogue,
    formation::{self, ChangeOutcomeDto, FormationError, MemberSource},
    saved_formations,
    user_data::*,
};
use domain::*;
use serde_json::json;

const T0: &str = "2026-10-05T10:00:00Z";
const T1: &str = "2026-10-05T11:00:00Z";
const EQUIPMENT_SLOTS: [&str; 6] = ["weapon", "armor", "headband", "cloak", "boots", "belt"];

fn snapshot() -> CatalogueSnapshot {
    let mut repository = InMemoryCatalogue::default();
    import_catalogue(&mut repository, &reference_catalogue().unwrap()).unwrap();
    repository.snapshot().unwrap().unwrap()
}
/// The pack plus clones of Natsu with other identities and roles (`(id, role)`).
fn extended(extra: &[(&str, &str)]) -> CatalogueSnapshot {
    let mut snapshot = snapshot();
    let natsu = snapshot
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.id.0 == "ninja:natsu_dragneel" => Some(n.clone()),
            _ => None,
        })
        .unwrap();
    for (id, role) in extra {
        let mut v = serde_json::to_value(Content::NinjaDefinition(natsu.clone())).unwrap();
        v["id"] = json!(format!("ninja:{id}"));
        v["name"] = json!(id);
        v["role"] = json!(role);
        snapshot.contents.push(serde_json::from_value(v).unwrap());
    }
    snapshot
}
fn catalogue_member(id: &str) -> MemberSource {
    MemberSource::Catalogue {
        character_id: format!("ninja:{id}").as_str().into(),
    }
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
fn build(
    ninja: &str,
    nature: Nature,
    stage: &str,
    gear: ManualEquipmentLoadout,
) -> ManualNinjaBuild {
    ManualNinjaBuild {
        pvp: None,
        profile: ProfileNinja {
            opponent: None,
            character_id: format!("ninja:{ninja}").as_str().into(),
            nature,
            awakening_stage: Stage(stage.into()),
        },
        equipment: gear,
        accessories: Default::default(),
    }
}
/// Applies an accepted change and returns the new Formation and the member it concerns.
fn accepted(outcome: ChangeOutcomeDto) -> (ManualFormation, FormationMemberId) {
    assert_eq!(outcome.status, "ACCEPTED", "{:?}", outcome.issues);
    (
        outcome.formation.unwrap(),
        FormationMemberId(outcome.member_id.unwrap()),
    )
}
fn add(
    snapshot: &CatalogueSnapshot,
    formation: &ManualFormation,
    id: &str,
) -> (ManualFormation, FormationMemberId) {
    accepted(formation::add_member(snapshot, formation, &catalogue_member(id)).unwrap())
}
fn codes(outcome: &ChangeOutcomeDto) -> Vec<&str> {
    outcome.issues.iter().map(|i| i.code.as_str()).collect()
}
fn characters(formation: &ManualFormation) -> Vec<(usize, &str)> {
    formation
        .members_in_order()
        .map(|(slot, m)| (slot, m.build.profile.character_id.0.as_str()))
        .collect()
}
fn error_of<T: std::fmt::Debug>(result: AppResult<T>) -> FormationError {
    result
        .unwrap_err()
        .downcast_ref::<FormationError>()
        .expect("a formation error")
        .clone()
}
fn user_error<T: std::fmt::Debug>(result: AppResult<T>) -> UserDataError {
    result
        .unwrap_err()
        .downcast_ref::<UserDataError>()
        .expect("a user data error")
        .clone()
}

// ---- Add.

#[test]
fn adding_from_the_catalogue_starts_with_none_base_and_no_gear_and_selects_the_new_member() {
    let snapshot = snapshot();
    let empty = ManualFormation::default();
    let (formation, id) = add(&snapshot, &empty, "natsu_dragneel");
    let member = formation.member(id).unwrap();
    assert_eq!(member.build.profile.nature, Nature::None);
    assert_eq!(member.build.profile.awakening_stage.0, "BASE");
    assert_eq!(member.build.equipment, ManualEquipmentLoadout::default());
    assert_eq!(member.build.accessories, ManualAccessoryLoadout::default());
    assert_eq!(formation.position_of(id), Some(0));
    // The next member takes the next free position and a new identity.
    let (formation, second) = add(&snapshot, &formation, "shodai_hokage");
    assert_ne!(id, second);
    assert_eq!(formation.position_of(second), Some(1));
    // The Formation that was passed in is untouched: a change returns a new one.
    assert_eq!(empty.occupied(), 0);
}
#[test]
fn identities_are_never_reused_inside_a_document() {
    let snapshot = snapshot();
    let (formation, first) = add(&snapshot, &ManualFormation::default(), "natsu_dragneel");
    let (formation, second) = add(&snapshot, &formation, "shodai_hokage");
    let removed = accepted(formation::remove_member(&formation, second).unwrap()).0;
    let (_, third) = add(&snapshot, &removed, "otsutsuki_jigen");
    assert!(first.0 < second.0 && second.0 < third.0);
    assert_eq!(removed.position_of(second), None);
    // The position freed is reused; the identity is not.
    assert_eq!(removed.members[1], None);
}
#[test]
fn the_same_character_cannot_be_added_twice_whatever_its_configuration() {
    let snapshot = snapshot();
    let (formation, natsu) = add(&snapshot, &ManualFormation::default(), "natsu_dragneel");
    let twice = formation::add_member(
        &snapshot,
        &formation,
        &MemberSource::Build {
            build: build(
                "natsu_dragneel",
                Nature::Water,
                "AW2",
                equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS),
            ),
        },
    )
    .unwrap();
    assert_eq!(twice.status, "REJECTED");
    assert_eq!(codes(&twice), vec!["DUPLICATE_CHARACTER"]);
    assert!(twice.formation.is_none(), "the Formation is left untouched");
    // Only replacing the Ninja that is already there would make it fit.
    let candidates: Vec<_> = twice
        .replace_candidates
        .iter()
        .map(|c| c.member_id)
        .collect();
    assert_eq!(candidates, vec![natsu.0]);
}
#[test]
fn different_definitions_of_the_same_character_are_different_ninjas() {
    let snapshot = extended(&[("natsu_variant", "SUPPORT")]);
    let (formation, _) = add(&snapshot, &ManualFormation::default(), "natsu_dragneel");
    let (formation, _) = add(&snapshot, &formation, "natsu_variant");
    assert_eq!(formation.occupied(), 2);
}
#[test]
fn a_full_formation_tells_who_could_leave_and_never_replaces_silently() {
    let snapshot = extended(&[("s3", "SUPPORT"), ("s4", "SUPPORT"), ("v1", "VANGUARD")]);
    // Support, Support, Support, Assaulter: four members.
    let mut formation = ManualFormation::default();
    for id in ["natsu_dragneel", "kamado_nezuko", "s3", "shodai_hokage"] {
        formation = add(&snapshot, &formation, id).0;
    }
    assert_eq!(formation.occupied(), 4);
    let outcome = formation::add_member(&snapshot, &formation, &catalogue_member("s4")).unwrap();
    assert_eq!(outcome.status, "REJECTED");
    assert_eq!(
        codes(&outcome),
        vec!["TOO_MANY_MEMBERS", "ROLE_CAPACITY_EXCEEDED"]
    );
    // A fourth Support fits only if a Support leaves: removing the Assaulter would leave four.
    let names: Vec<_> = outcome
        .replace_candidates
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, vec!["Natsu Dragneel", "Kamado Nezuko", "s3"]);
    assert!(
        outcome
            .replace_candidates
            .iter()
            .all(|c| c.role.as_ref().unwrap().code == "SUPPORT")
    );
    assert_eq!(formation.occupied(), 4, "nothing was removed");
    // A Vanguard instead fits wherever somebody leaves.
    let outcome = formation::add_member(&snapshot, &formation, &catalogue_member("v1")).unwrap();
    assert_eq!(outcome.replace_candidates.len(), 4);
}
#[test]
fn role_capacities_are_checked_by_rust_on_the_final_state() {
    let snapshot = extended(&[("v1", "VANGUARD"), ("v2", "VANGUARD"), ("a3", "ASSAULTER")]);
    let (formation, v1) = add(&snapshot, &ManualFormation::default(), "v1");
    let rejected = formation::add_member(&snapshot, &formation, &catalogue_member("v2")).unwrap();
    assert_eq!(codes(&rejected), vec!["ROLE_CAPACITY_EXCEEDED"]);
    assert_eq!(
        rejected
            .replace_candidates
            .iter()
            .map(|c| c.member_id)
            .collect::<Vec<_>>(),
        vec![v1.0]
    );
    // Two Assaulter are allowed, a third is not, whatever else is in the Formation.
    let (formation, _) = add(&snapshot, &formation, "shodai_hokage");
    let (formation, _) = add(&snapshot, &formation, "otsutsuki_jigen");
    let rejected = formation::add_member(&snapshot, &formation, &catalogue_member("a3")).unwrap();
    assert_eq!(codes(&rejected), vec!["ROLE_CAPACITY_EXCEEDED"]);
    assert_eq!(
        rejected
            .replace_candidates
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Shodai Hokage", "Otsutsuki Jigen"]
    );
}
#[test]
fn an_unknown_ninja_or_unreproducible_build_is_rejected_and_never_coerced() {
    let snapshot = snapshot();
    let empty = ManualFormation::default();
    let unknown = formation::add_member(&snapshot, &empty, &catalogue_member("nobody")).unwrap();
    assert_eq!(
        (unknown.status, codes(&unknown)),
        ("REJECTED", vec!["UNKNOWN_NINJA"])
    );
    let mut stale = build("natsu_dragneel", Nature::None, "BASE", Default::default());
    stale.equipment = serde_json::from_value(json!({"armor": {
        "set_id": "equipment_set:gone", "piece_id": "equipment_piece:gone_armor", "stage": "BASE"}}))
    .unwrap();
    let outcome =
        formation::add_member(&snapshot, &empty, &MemberSource::Build { build: stale }).unwrap();
    assert_eq!(
        (outcome.status, codes(&outcome)),
        ("REJECTED", vec!["UNKNOWN_SET"])
    );
    let awakening = build("natsu_dragneel", Nature::None, "AW9", Default::default());
    let outcome =
        formation::add_member(&snapshot, &empty, &MemberSource::Build { build: awakening })
            .unwrap();
    assert_eq!(codes(&outcome), vec!["AWAKENING_UNAVAILABLE"]);
}
#[test]
fn adding_from_a_saved_build_copies_it_complete_and_keeps_an_incompatible_weapon() {
    let snapshot = snapshot();
    let saved = build(
        "natsu_dragneel",
        Nature::Fire,
        "AW2",
        equipment("yin_yang", "R2", "kunai", &EQUIPMENT_SLOTS),
    );
    let (formation, id) = accepted(
        formation::add_member(
            &snapshot,
            &ManualFormation::default(),
            &MemberSource::Build {
                build: saved.clone(),
            },
        )
        .unwrap(),
    );
    // The complete build is copied, an incompatible weapon included (it is an issue, not a rejection).
    assert_eq!(formation.member(id).unwrap().build, saved);
    let evaluation = formation::evaluate(&snapshot, &formation).unwrap();
    assert_eq!(evaluation.status, "NEEDS_ATTENTION");
    assert!(
        evaluation
            .issues
            .iter()
            .any(|i| i.code == "INCOMPATIBLE_WEAPON" && !i.blocking)
    );
    // Editing the Formation never changes the build it was copied from.
    let mut edited = formation.clone();
    edited.members[0].as_mut().unwrap().build.profile.nature = Nature::Water;
    assert_eq!(saved.profile.nature, Nature::Fire);
}

// ---- Replace, Remove and Move.

#[test]
fn a_replacement_is_validated_without_the_retired_member_and_gets_a_new_identity() {
    let snapshot = extended(&[("s3", "SUPPORT"), ("s4", "SUPPORT"), ("v1", "VANGUARD")]);
    let mut formation = ManualFormation::default();
    let mut ids = vec![];
    for id in ["natsu_dragneel", "kamado_nezuko", "s3", "shodai_hokage"] {
        let (next, member) = add(&snapshot, &formation, id);
        formation = next;
        ids.push(member);
    }
    // Replacing a Support by a Support in a full Formation: never a five-member state.
    let (replaced, new) = accepted(
        formation::replace_member(&snapshot, &formation, ids[0], &catalogue_member("s4")).unwrap(),
    );
    assert_eq!(replaced.occupied(), 4);
    assert_eq!(replaced.position_of(new), Some(0));
    assert!(
        new.0 > ids[3].0 && replaced.position_of(ids[0]).is_none(),
        "a new instance"
    );
    // The Assaulter cannot become a fourth Support.
    let rejected =
        formation::replace_member(&snapshot, &formation, ids[3], &catalogue_member("s4")).unwrap();
    assert_eq!(
        (rejected.status, codes(&rejected)),
        ("REJECTED", vec!["ROLE_CAPACITY_EXCEEDED"])
    );
    assert!(rejected.formation.is_none() && rejected.replace_candidates.is_empty());
    // A Vanguard replaces anyone.
    let vanguard =
        formation::replace_member(&snapshot, &formation, ids[3], &catalogue_member("v1")).unwrap();
    assert_eq!(vanguard.status, "ACCEPTED");
    // Replacing by exactly the same build changes nothing and keeps the identity.
    let same = formation::replace_member(
        &snapshot,
        &formation,
        ids[0],
        &MemberSource::Build {
            build: formation.member(ids[0]).unwrap().build.clone(),
        },
    )
    .unwrap();
    assert_eq!((same.status, same.member_id), ("UNCHANGED", Some(ids[0].0)));
    assert_eq!(same.formation.unwrap(), formation);
    // An unknown member is an error, not a silent no-op.
    assert_eq!(
        error_of(formation::replace_member(
            &snapshot,
            &formation,
            FormationMemberId(99),
            &catalogue_member("s4")
        ))
        .code,
        "MEMBER_NOT_FOUND"
    );
}
#[test]
fn replacing_a_member_by_the_same_character_with_another_configuration_is_valid() {
    let snapshot = snapshot();
    let (formation, id) = add(&snapshot, &ManualFormation::default(), "natsu_dragneel");
    let other = build("natsu_dragneel", Nature::Fire, "AW2", Default::default());
    let (replaced, new) = accepted(
        formation::replace_member(
            &snapshot,
            &formation,
            id,
            &MemberSource::Build {
                build: other.clone(),
            },
        )
        .unwrap(),
    );
    assert_eq!(replaced.member(new).unwrap().build, other);
    assert_eq!(replaced.occupied(), 1);
}
#[test]
fn removing_and_moving_keep_gaps_and_identities() {
    let snapshot = snapshot();
    let (formation, natsu) = add(&snapshot, &ManualFormation::default(), "natsu_dragneel");
    let (formation, shodai) = add(&snapshot, &formation, "shodai_hokage");
    let moved = accepted(formation::move_member(&formation, natsu, 3).unwrap()).0;
    assert_eq!(
        characters(&moved),
        vec![(1, "ninja:shodai_hokage"), (3, "ninja:natsu_dragneel")]
    );
    assert_eq!(
        moved.position_of(natsu),
        Some(3),
        "the identity travels with the member"
    );
    let removed = accepted(formation::remove_member(&moved, shodai).unwrap()).0;
    assert_eq!(characters(&removed), vec![(3, "ninja:natsu_dragneel")]);
    assert_eq!(
        error_of(formation::move_member(&formation, natsu, 4)).code,
        "INVALID_FORMATION"
    );
    // Moving never changes what the Formation evaluates to for each member.
    let before = formation::evaluate(&snapshot, &formation).unwrap();
    let after = formation::evaluate(&snapshot, &moved).unwrap();
    let project = |e: &application::formation::FormationEvaluationDto, id: FormationMemberId| {
        let mut rows = e
            .members
            .iter()
            .find(|m| m.member_id == id.0)
            .unwrap()
            .ledger
            .iter()
            .map(|c| (c.row.stat.clone(), c.row.value.clone(), c.source_member_id))
            .collect::<Vec<_>>();
        rows.sort();
        rows
    };
    assert_eq!(project(&before, natsu), project(&after, natsu));
    assert_eq!(project(&before, shodai), project(&after, shodai));
}

// ---- Evaluation.

#[test]
fn a_partial_formation_is_valid_and_the_empty_workspace_evaluates() {
    let snapshot = snapshot();
    let empty = formation::evaluate(&snapshot, &ManualFormation::default()).unwrap();
    assert_eq!((empty.status, empty.members.len()), ("VALID", 1));
    assert_eq!(empty.members[0].member_id, MAIN_MEMBER_ID.0);
    let (formation, _) = add(&snapshot, &ManualFormation::default(), "natsu_dragneel");
    let partial = formation::evaluate(&snapshot, &formation).unwrap();
    assert_eq!(partial.status, "VALID");
    let m = &partial.members[0];
    assert!(!m.equipment.complete && !m.accessories.complete);
    assert!(m.equipment.evaluated && m.accessories.evaluated);
}
#[test]
fn the_selected_member_reads_its_own_and_its_allys_contributions_apart() {
    let snapshot = snapshot();
    let mut formation = ManualFormation::default();
    let natsu = build("natsu_dragneel", Nature::Fire, "AW1", Default::default());
    let (next, natsu_id) = accepted(
        formation::add_member(&snapshot, &formation, &MemberSource::Build { build: natsu })
            .unwrap(),
    );
    formation = next;
    let shodai = build(
        "shodai_hokage",
        Nature::Fire,
        "BASE",
        equipment("iron_will", "BASE", "kunai", &["armor", "boots"]),
    );
    let (formation, shodai_id) = accepted(
        formation::add_member(
            &snapshot,
            &formation,
            &MemberSource::Build { build: shodai },
        )
        .unwrap(),
    );
    let evaluation = formation::evaluate(&snapshot, &formation).unwrap();
    assert_eq!(evaluation.status, "VALID");
    let shodai_dto = evaluation
        .members
        .iter()
        .find(|m| m.member_id == shodai_id.0)
        .unwrap();
    // Natsu's aura appears under Formation, Shodai's own gear and Ninja under Own.
    let from_natsu: Vec<_> = shodai_dto
        .ledger
        .iter()
        .filter(|c| c.source_member_id == natsu_id.0)
        .collect();
    assert!(!from_natsu.is_empty());
    assert!(
        from_natsu
            .iter()
            .all(|c| c.scope == "FORMATION" && c.origin == "NINJA")
    );
    assert!(
        from_natsu
            .iter()
            .all(|c| c.source_member_name == "Natsu Dragneel")
    );
    assert!(
        shodai_dto
            .ledger
            .iter()
            .any(|c| c.scope == "OWN" && c.origin == "EQUIPMENT")
    );
    // Every summary row is partitioned by source and the counts of the groups equal the row.
    for row in &shodai_dto.summary {
        let grouped: usize = row.groups.iter().map(|g| g.ledger_indices.len()).sum();
        assert_eq!(grouped, row.ledger_indices.len());
        assert!(
            row.groups.windows(2).all(|w| w[0].own || !w[1].own),
            "own groups come first"
        );
    }
    // Natsu's source label names Natsu, not the recipient.
    assert!(
        from_natsu
            .iter()
            .all(|c| c.row.source.starts_with("Natsu Dragneel"))
    );
    // Pending effects are registered once and referenced.
    let ids: std::collections::BTreeSet<_> = evaluation.pending.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), evaluation.pending.len());
    for m in &evaluation.members {
        assert!(
            m.own_pending
                .iter()
                .chain(&m.ally_pending)
                .all(|id| evaluation.pending.get(*id).is_some_and(|p| p.id == *id))
        );
    }
    // The Static summary indices of each member index its own ledger.
    for m in &evaluation.members {
        assert!(
            m.summary
                .iter()
                .all(|r| r.ledger_indices.iter().all(|i| *i < m.ledger.len()))
        );
    }
}
#[test]
fn technical_is_left_out_of_an_evaluation_and_produced_on_demand() {
    let snapshot = snapshot();
    let (formation, natsu) = add(&snapshot, &ManualFormation::default(), "natsu_dragneel");
    let (formation, _) = add(&snapshot, &formation, "shodai_hokage");
    let evaluation = formation::evaluate(&snapshot, &formation).unwrap();
    assert!(evaluation.members.iter().all(|m| m.technical.is_none()));
    let json = serde_json::to_value(&evaluation).unwrap();
    assert!(
        json["members"][0].get("technical").is_none(),
        "not even a null on the wire"
    );
    let technical = formation::inspect(&snapshot, &formation, natsu).unwrap();
    assert_eq!(technical["member_id"], natsu.0);
    assert!(technical["received"].is_array() && technical["summary"].is_array());
    assert_eq!(
        error_of(formation::inspect(
            &snapshot,
            &formation,
            FormationMemberId(99)
        ))
        .code,
        "MEMBER_NOT_FOUND"
    );
}
#[test]
fn rust_distinguishes_the_reasons_a_formation_leaves_an_effect_pending() {
    let snapshot = snapshot();
    let nezuko = build("kamado_nezuko", Nature::Water, "AW1", Default::default());
    let (formation, _) = accepted(
        formation::add_member(
            &snapshot,
            &ManualFormation::default(),
            &MemberSource::Build { build: nezuko },
        )
        .unwrap(),
    );
    let evaluation = formation::evaluate(&snapshot, &formation).unwrap();
    let reasons = |effect: &str| -> Vec<String> {
        evaluation
            .pending
            .iter()
            .find(|p| {
                matches!(&p.provenance, engine::ninja_build::ContributionSource::Ninja(n) if n.effect_id.0 == effect)
            })
            .map(|p| p.reasons.iter().map(|r| r.code.clone()).collect())
            .unwrap_or_default()
    };
    assert_eq!(
        reasons("effect:nezuko:highest_damage"),
        vec!["RANKING_SELECTOR"]
    );
    assert_eq!(
        reasons("effect:nezuko:enemy_attack_down"),
        vec!["ENEMY_CONTEXT_REQUIRED"]
    );
    assert!(reasons("effect:nezuko:aw1:heal").contains(&"SCENARIO_TRIGGER".to_owned()));
    // The explanations are Formation's own: they never say that there are no allies.
    let enemy = evaluation
        .pending
        .iter()
        .flat_map(|p| &p.reasons)
        .find(|r| r.code == "ENEMY_CONTEXT_REQUIRED")
        .unwrap();
    assert_eq!(enemy.category, "ENEMY");
}
#[test]
fn evaluation_refuses_what_the_workspace_never_produces() {
    let snapshot = extended(&[("s3", "SUPPORT"), ("s4", "SUPPORT")]);
    let build_of = |id: &str| FormationMember {
        member_id: FormationMemberId(0),
        build: build(id, Nature::None, "BASE", Default::default()),
    };
    let mut formation = ManualFormation::default();
    for (i, id) in ["natsu_dragneel", "kamado_nezuko", "s3", "s4"]
        .iter()
        .enumerate()
    {
        let mut m = build_of(id);
        m.member_id = FormationMemberId(i as u64 + 1);
        formation.members[i] = Some(m);
    }
    formation.next_member_id = 5;
    let e = error_of(formation::evaluate(&snapshot, &formation));
    assert_eq!(e.code, "INVALID_FORMATION");
    assert!(e.message.contains("Support"));
    // An unknown Ninja is not evaluated with a placeholder.
    let mut ghost = ManualFormation::default();
    let mut m = build_of("nobody");
    m.member_id = FormationMemberId(1);
    ghost.members[0] = Some(m);
    ghost.next_member_id = 2;
    assert_eq!(
        error_of(formation::evaluate(&snapshot, &ghost)).code,
        "INVALID_FORMATION"
    );
}
#[test]
fn an_unreproducible_loadout_is_reported_and_left_out_of_the_evaluation() {
    let snapshot = snapshot();
    let mut stale = build("natsu_dragneel", Nature::Fire, "BASE", Default::default());
    stale.equipment = serde_json::from_value(json!({"armor": {
        "set_id": "equipment_set:gone", "piece_id": "equipment_piece:gone_armor", "stage": "BASE"}}))
    .unwrap();
    let mut formation = ManualFormation::default();
    formation.members[2] = Some(FormationMember {
        member_id: FormationMemberId(1),
        build: stale,
    });
    formation.next_member_id = 2;
    let evaluation = formation::evaluate(&snapshot, &formation).unwrap();
    assert_eq!(evaluation.status, "NEEDS_ATTENTION");
    let m = &evaluation.members[0];
    assert_eq!(m.position, 2);
    assert!(!m.equipment.evaluated && m.ninja.evaluated);
    assert_eq!(m.issues[0].code, "UNKNOWN_SET");
}

// ---- Saved Formations.

fn sample(snapshot: &CatalogueSnapshot) -> ManualFormation {
    let mut formation = ManualFormation::default();
    for (ninja, nature, stage, gear) in [
        (
            "natsu_dragneel",
            Nature::Fire,
            "AW2",
            equipment("yin_yang", "R2", "scroll", &EQUIPMENT_SLOTS),
        ),
        (
            "shodai_hokage",
            Nature::Earth,
            "BASE",
            equipment("iron_will", "BASE", "kunai", &["armor", "boots"]),
        ),
    ] {
        formation = accepted(
            formation::add_member(
                snapshot,
                &formation,
                &MemberSource::Build {
                    build: build(ninja, nature, stage, gear),
                },
            )
            .unwrap(),
        )
        .0;
    }
    // A gap and a non-trivial order are part of what is stored.
    accepted(formation::move_member(&formation, FormationMemberId(2), 3).unwrap()).0
}
#[test]
fn a_saved_formation_keeps_gaps_order_identities_and_partial_gear_by_value() {
    let snapshot = snapshot();
    let mut users = InMemoryUserData::default();
    let formation = sample(&snapshot);
    let dto =
        saved_formations::create(&mut users, &snapshot, "  Fire team ", &formation, T0).unwrap();
    assert_eq!(
        (dto.kind, dto.name.as_str(), dto.status, dto.can_apply),
        ("formation", "Fire team", "READY", true)
    );
    assert_eq!(dto.member_count, 2);
    assert_eq!(
        dto.members.iter().map(|m| m.position).collect::<Vec<_>>(),
        vec![0, 3]
    );
    assert_eq!(dto.members[1].equipment.equipped, 2);
    assert!(!dto.members[1].equipment.complete);
    let loaded = saved_formations::load(&users, &snapshot, SavedFormationId(dto.id)).unwrap();
    assert_eq!(loaded.members, formation.members);
    assert!(
        loaded.next_member_id
            > loaded
                .members
                .iter()
                .flatten()
                .map(|m| m.member_id.0)
                .max()
                .unwrap()
    );
}
#[test]
fn save_updates_the_same_document_and_save_as_creates_another() {
    let snapshot = snapshot();
    let mut users = InMemoryUserData::default();
    let formation = sample(&snapshot);
    let created = saved_formations::create(&mut users, &snapshot, "Team", &formation, T0).unwrap();
    let id = SavedFormationId(created.id);
    let mut edited = formation.clone();
    edited.members[0].as_mut().unwrap().build.profile.nature = Nature::Water;
    let updated = saved_formations::update(&mut users, &snapshot, id, &edited, T1).unwrap();
    assert_eq!(
        (
            updated.id,
            updated.name.as_str(),
            updated.created_at.as_str(),
            updated.updated_at.as_str()
        ),
        (created.id, "Team", T0, T1)
    );
    assert_eq!(users.list_formations().unwrap().len(), 1);
    let as_new = saved_formations::create(&mut users, &snapshot, "Team B", &edited, T1).unwrap();
    assert_ne!(as_new.id, created.id);
    // Save As leaves the original exactly as it was saved.
    let original = users.get_formation(id).unwrap().unwrap();
    assert_eq!(original.formation.members, edited.members);
    // Rename changes nothing but the name and the stamp.
    let renamed = saved_formations::rename(&mut users, &snapshot, id, "Renamed", T1).unwrap();
    assert_eq!(renamed.name, "Renamed");
    assert_eq!(
        users.get_formation(id).unwrap().unwrap().formation.members,
        edited.members
    );
    // A document whose saved row is gone is never silently created again.
    saved_formations::delete(&mut users, id).unwrap();
    assert!(matches!(
        user_error(saved_formations::update(
            &mut users, &snapshot, id, &edited, T1
        )),
        UserDataError::FormationNotFound(_)
    ));
    // Duplicating gives an independent identity with the same members.
    let source = SavedFormationId(as_new.id);
    let copy = saved_formations::duplicate(&mut users, &snapshot, source, None, T1).unwrap();
    assert_eq!(copy.name, "Team B (copy)");
    assert_ne!(copy.id, as_new.id);
    saved_formations::delete(&mut users, source).unwrap();
    assert_eq!(
        users
            .get_formation(SavedFormationId(copy.id))
            .unwrap()
            .unwrap()
            .formation
            .members,
        edited.members
    );
}
#[test]
fn empty_and_partial_formations_are_saveable_and_names_follow_the_other_saved_kinds() {
    let snapshot = snapshot();
    let mut users = InMemoryUserData::default();
    assert!(
        saved_formations::create(
            &mut users,
            &snapshot,
            "Empty",
            &ManualFormation::default(),
            T0
        )
        .is_ok()
    );
    assert!(matches!(
        user_error(saved_formations::create(
            &mut users,
            &snapshot,
            "   ",
            &ManualFormation::default(),
            T0
        )),
        UserDataError::InvalidName(_)
    ));
    assert!(
        saved_formations::create(
            &mut users,
            &snapshot,
            &"x".repeat(MAX_NAME_CHARS + 1),
            &ManualFormation::default(),
            T0
        )
        .is_err()
    );
}
#[test]
fn a_formation_the_catalogue_cannot_reproduce_is_never_saved_but_one_that_drifted_is_kept() {
    let snapshot = snapshot();
    let mut users = InMemoryUserData::default();
    let formation = sample(&snapshot);
    let dto = saved_formations::create(&mut users, &snapshot, "Team", &formation, T0).unwrap();
    // The catalogue no longer has Shodai (a drift): the Formation is kept as stored.
    let mut drifted = snapshot.clone();
    drifted
        .contents
        .retain(|c| !matches!(c, Content::NinjaDefinition(n) if n.id.0 == "ninja:shodai_hokage"));
    let needs = saved_formations::get(&users, &drifted, SavedFormationId(dto.id)).unwrap();
    assert_eq!((needs.status, needs.can_apply), ("NEEDS_ATTENTION", false));
    assert!(
        needs
            .issues
            .iter()
            .any(|i| i.code == "UNKNOWN_NINJA" && i.member_id == Some(2) && i.position == Some(3))
    );
    // Load is blocked, never partial, and nothing is rewritten.
    let before = users.get_formation(SavedFormationId(dto.id)).unwrap();
    assert!(matches!(
        user_error(saved_formations::load(
            &users,
            &drifted,
            SavedFormationId(dto.id)
        )),
        UserDataError::FormationNeedsAttention(_)
    ));
    assert_eq!(
        users.get_formation(SavedFormationId(dto.id)).unwrap(),
        before
    );
    // It can still be inspected, renamed, duplicated and deleted.
    assert!(
        saved_formations::rename(&mut users, &drifted, SavedFormationId(dto.id), "Old", T1).is_ok()
    );
    assert!(
        saved_formations::duplicate(&mut users, &drifted, SavedFormationId(dto.id), None, T1)
            .is_ok()
    );
    // Saving something the current catalogue cannot reproduce is refused.
    assert!(matches!(
        user_error(saved_formations::create(
            &mut users, &drifted, "New", &formation, T1
        )),
        UserDataError::InvalidFormation(_)
    ));
    // A missing piece is also an attention, member and slot named.
    let mut stale = formation.clone();
    stale.members[0].as_mut().unwrap().build.equipment.armor = Some(EquipmentSelection {
        set_id: "equipment_set:gone".into(),
        piece_id: "equipment_piece:gone_armor".into(),
        stage: Stage("BASE".into()),
    });
    assert!(matches!(
        user_error(saved_formations::create(
            &mut users, &snapshot, "Stale", &stale, T1
        )),
        UserDataError::InvalidFormation(_)
    ));
}
#[test]
fn a_role_change_in_the_catalogue_that_breaks_a_capacity_blocks_loading() {
    let snapshot = extended(&[("v1", "VANGUARD"), ("v2", "VANGUARD")]);
    let mut users = InMemoryUserData::default();
    let (formation, _) = add(&snapshot, &ManualFormation::default(), "v1");
    let (formation, _) = add(&snapshot, &formation, "natsu_dragneel");
    let dto = saved_formations::create(&mut users, &snapshot, "Team", &formation, T0).unwrap();
    // The catalogue now says natsu is a Vanguard too.
    let mut drifted = snapshot.clone();
    for c in &mut drifted.contents {
        if let Content::NinjaDefinition(n) = c
            && n.id.0 == "ninja:natsu_dragneel"
        {
            n.role = NinjaRole::Vanguard;
        }
    }
    let needs = saved_formations::get(&users, &drifted, SavedFormationId(dto.id)).unwrap();
    assert_eq!(needs.status, "NEEDS_ATTENTION");
    assert!(
        needs
            .issues
            .iter()
            .any(|i| i.code == "ROLE_CAPACITY_EXCEEDED")
    );
    assert!(saved_formations::load(&users, &drifted, SavedFormationId(dto.id)).is_err());
    // With changed effects but valid references it loads and is evaluated with the current catalogue.
    assert!(saved_formations::load(&users, &snapshot, SavedFormationId(dto.id)).is_ok());
}

#[test]
fn member_identities_are_not_reused_after_saving_and_loading() {
    let snapshot = snapshot();
    let mut users = InMemoryUserData::default();
    let (formation, _) = add(&snapshot, &ManualFormation::default(), "natsu_dragneel");
    let (formation, _) = add(&snapshot, &formation, "kamado_nezuko");
    let (formation, top) = add(&snapshot, &formation, "shodai_hokage");
    // The member that holds the highest identity leaves, and the document is saved and loaded back.
    let formation = accepted(formation::remove_member(&formation, top).unwrap()).0;
    let saved = saved_formations::create(&mut users, &snapshot, "Team", &formation, T0).unwrap();
    let loaded = saved_formations::load(&users, &snapshot, SavedFormationId(saved.id)).unwrap();
    let (_, next) = add(&snapshot, &loaded, "otsutsuki_jigen");
    assert!(
        next.0 > top.0,
        "{} was issued before the save, so it must not be issued again",
        top.0
    );
}

#[test]
fn the_two_mains_are_independent_actors_and_a_talent_change_preserves_the_pvp_reading() {
    let snapshot = snapshot();
    let mut own = ManualFormation::default();
    own.main.pvp = Some(Box::new(PvpStats {
        speed: Some(1000),
        ..Default::default()
    }));
    let mut rival = own.clone();
    own.main.name = "Indra".into();
    rival.main.name = "Ulises".into();
    own.main.talent = Some("alien-mifune".into());
    let speeds = formation::opening_order(&snapshot, &own, Some(&rival)).unwrap();
    assert_eq!(speeds.len(), 2);
    for row in &speeds {
        assert_eq!(row.member_id, MAIN_MEMBER_ID);
        assert_eq!(row.pvp_speed, Some(1000));
        assert_eq!(row.name, if row.rival { "Ulises" } else { "Indra" });
        assert_eq!(row.speed, Some(if row.rival { 520.0 } else { 1000.0 }));
    }
    own.main.talent = Some("neji-hinata".into());
    let speeds = formation::opening_order(&snapshot, &own, Some(&rival)).unwrap();
    assert!(speeds.iter().all(|row| row.speed == Some(1000.0)));
    let report = formation::preview_hit(
        &snapshot,
        &own,
        &rival,
        MAIN_MEMBER_ID,
        false,
        None,
        Default::default(),
        None,
    )
    .unwrap();
    assert_eq!(report.defenders.len(), 1);
    assert_eq!(report.defenders[0].id, MAIN_MEMBER_ID);
    assert_eq!(report.defenders[0].name, "Ulises");
    assert!(
        report
            .attacker_bonuses
            .iter()
            .any(|b| b.stat == "damage_rate" && b.points == Some(30.0))
    );
}

#[test]
fn the_main_receives_general_speed_auras_and_is_ineligible_for_an_elemental_aura() {
    let mut snapshot = snapshot();
    let ninja = snapshot
        .contents
        .iter_mut()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.id.0 == "ninja:natsu_dragneel" => Some(n),
            _ => None,
        })
        .unwrap();
    let template = json!({
        "id":"aura", "conditions":[], "trigger":"ALWAYS","lifetime":{"type":"WHILE_SOURCE_ACTIVE"},
        "resolution_timing":"IMMEDIATE","calculation_support":"FULL",
        "target":{"side":"ALLY","selection":"ALL","include_self":true},
        "actions":[{"type":"MODIFY_STAT","stat_id":"stat:speed","operation":"ADD_PERCENT_POINTS","value":20,"stacking_rule":"ADDITIVE"}]
    });
    let mut elemental = template.clone();
    elemental["id"] = json!("water-aura");
    elemental["target"]["natures"] = json!(["WATER"]);
    ninja.talent.effects = serde_json::from_value(json!([template, elemental])).unwrap();
    let (mut team, _) = add(&snapshot, &ManualFormation::default(), "natsu_dragneel");
    let pvp = Some(Box::new(PvpStats {
        speed: Some(1000),
        ..Default::default()
    }));
    team.main.pvp = pvp.clone();
    let n = team.members[0].as_mut().unwrap();
    n.build.pvp = pvp;
    n.build.profile.nature = Nature::Water;
    let speeds = formation::opening_order(&snapshot, &team, None).unwrap();
    let main = speeds
        .iter()
        .find(|r| r.member_id == MAIN_MEMBER_ID)
        .unwrap();
    assert_eq!(main.speed, Some(1200.0));
    assert_eq!(
        speeds
            .iter()
            .find(|r| r.member_id != MAIN_MEMBER_ID)
            .unwrap()
            .speed,
        Some(1400.0)
    );
}

#[test]
fn main_skill_uses_the_selected_formation_and_resolves_one_max_level_area_hit() {
    let snapshot = snapshot();
    let mut own = ManualFormation::default();
    let mut rival = add(&snapshot, &ManualFormation::default(), "otsutsuki_jigen").0;
    rival.main.skill = Some("roll-of-the-end".into());
    let options = || formation::BattleOptions {
        main_attack_basis: [
            Some(DamageBasis::PhysicalAttack),
            Some(DamageBasis::StrategyAttack),
        ],
        ..Default::default()
    };
    for (skill, coefficient) in [
        ("s-ability-dragon-flame", 280.0),
        ("sage-art-tree-incarnation", 280.0),
        ("fire-will", 280.0),
        ("six-paths-hell-parasite", 300.0),
        ("coat-of-the-flame-rat", 300.0),
        ("roll-of-the-end", 300.0),
    ] {
        own.main.skill = Some(skill.into());
        let report = formation::preview_hit(
            &snapshot,
            &own,
            &rival,
            MAIN_MEMBER_ID,
            false,
            None,
            Default::default(),
            Some(options()),
        )
        .unwrap();
        assert_eq!(report.skills.len(), 1);
        assert_eq!(report.skills[0].name, main_skill(skill).unwrap().name);
        let hit = &report.skills[0].components[0];
        assert_eq!(hit.coefficient, coefficient);
        assert_eq!(hit.basis, DamageBasis::PhysicalAttack);
        assert_eq!(hit.targets.len(), 2);
    }
    own.main.skill = None;
    let report = formation::preview_hit(
        &snapshot,
        &own,
        &rival,
        MAIN_MEMBER_ID,
        true,
        None,
        Default::default(),
        Some(options()),
    )
    .unwrap();
    assert_eq!(report.skills[0].name, "Roll of the End");
    assert_eq!(
        report.skills[0].components[0].basis,
        DamageBasis::StrategyAttack
    );
    assert!(
        formation::preview_hit(
            &snapshot,
            &own,
            &rival,
            MAIN_MEMBER_ID,
            false,
            None,
            Default::default(),
            None
        )
        .unwrap()
        .skills
        .is_empty()
    );
    own.main.skill = Some("not-in-catalogue".into());
    assert!(formation::formation_issues(&snapshot, &own).is_err());
}
