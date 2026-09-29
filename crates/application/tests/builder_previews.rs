//! Contextual (build-aware) and Library (catalogue) previews. The states, progress, effective
//! stages and potential bonuses are resolved in Rust; the frontend only presents them.
use application::{
    accessory_build as acc,
    catalogue::*,
    desktop::reference_catalogue,
    equipment_build as eq,
    preview::{BonusProgressDto, PiecePreviewDto},
};
use domain::*;
use engine::equipment_build::{PreviewState, evaluate_equipment_build};
use serde_json::{Value, json};

fn repository() -> InMemoryCatalogue {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    r
}

// ---------- Accessories ----------
const SLOTS: [&str; 8] = [
    "headband", "necklace", "pendant", "amulet", "bangle", "bracelet", "gloves", "ring",
];
fn accessories(entries: &[(&str, &str, &str)]) -> ManualAccessoryLoadout {
    let mut v = json!({});
    for (slot, set, stage) in entries {
        v[slot] = json!({"set_id": format!("accessory_set:{set}"),
            "piece_id": format!("accessory_piece:{set}_{slot}"), "stage": stage});
    }
    serde_json::from_value(v).unwrap()
}
fn all_of(set: &str, stages: [&str; 8]) -> ManualAccessoryLoadout {
    let entries: Vec<_> = SLOTS
        .iter()
        .zip(stages)
        .map(|(s, st)| (*s, set, st))
        .collect();
    accessories(&entries)
}
fn acc_previews(l: &ManualAccessoryLoadout) -> Vec<PiecePreviewDto> {
    acc::evaluate_build(&repository(), l).unwrap().previews
}
fn of<'a>(previews: &'a [PiecePreviewDto], slot: &str) -> &'a PiecePreviewDto {
    previews.iter().find(|p| p.slot == slot).unwrap()
}
fn row<'a>(p: &'a PiecePreviewDto, kind: &str) -> &'a BonusProgressDto {
    p.bonuses.iter().find(|b| b.kind == kind).unwrap()
}

#[test]
fn accessory_single_piece_shows_progress_contribution_and_labelled_potential() {
    let l = accessories(&[("headband", "izanami", "R1")]);
    let dto = acc::evaluate_build(&repository(), &l).unwrap();
    let p = of(&dto.previews, "HEADBAND");
    assert_eq!(
        (p.name.as_str(), p.stage.as_str()),
        ("Izanami Headband", "R1")
    );
    assert_eq!(p.contribution[0].label, "Force");
    assert_eq!(p.contribution[0].value, "69500");
    let pair = row(p, "PAIR");
    assert_eq!(pair.label, "Force pair");
    assert_eq!((pair.current, pair.required), (1, 2));
    assert_eq!(pair.state, "INCOMPLETE");
    assert_eq!(pair.reason.as_deref(), Some("Missing Necklace"));
    assert!(pair.active.is_none() && pair.effective_stage.is_none());
    let potential = pair.potential.as_ref().unwrap();
    assert_eq!(potential.stage, "R1");
    assert!(
        potential
            .bonus
            .display_text
            .as_ref()
            .unwrap()
            .contains("HP +30%")
    );
    let full = row(p, "FULL_SET");
    assert_eq!(full.label, "Izanami full set");
    assert_eq!(
        (full.current, full.required, full.state),
        (1, 8, "INCOMPLETE")
    );
    assert_eq!(full.reason.as_deref(), Some("Needs 7 more Izanami pieces"));
    assert_eq!(full.potential.as_ref().unwrap().stage, "R1");
    assert!(full.active.is_none());
    // A potential bonus is never a contribution: only the piece stat exists in the ledger.
    assert!(dto.raw.ledger.iter().all(|c| c.source.threshold.is_none()));
    assert!(dto.active_bonuses.is_empty());
}

#[test]
fn accessory_pair_states_follow_the_engine_rule() {
    let base = |stage: &str, partner: &str| {
        acc_previews(&accessories(&[
            ("headband", "izanami", stage),
            ("necklace", "izanami", partner),
        ]))
    };
    // 2/2 same set and stage: active at that stage, no potential.
    let previews = base("R1", "R1");
    for slot in ["HEADBAND", "NECKLACE"] {
        let pair = row(of(&previews, slot), "PAIR");
        assert_eq!((pair.current, pair.required, pair.state), (2, 2, "ACTIVE"));
        assert_eq!(pair.effective_stage.as_deref(), Some("R1"));
        assert_eq!(pair.active.as_ref().unwrap().stage, "R1");
        assert!(pair.potential.is_none() && pair.reason.is_none() && pair.note.is_none());
    }
    // R1 + BASE: the granted bonus is BASE for both pieces, never R1.
    let previews = base("R1", "BASE");
    let high = row(of(&previews, "HEADBAND"), "PAIR");
    assert_eq!(high.state, "ACTIVE");
    assert_eq!(high.effective_stage.as_deref(), Some("BASE"));
    assert_eq!(high.active.as_ref().unwrap().stage, "BASE");
    assert!(
        high.active
            .as_ref()
            .unwrap()
            .display_text
            .as_ref()
            .unwrap()
            .contains("HP +25%")
    );
    assert_eq!(
        high.note.as_deref(),
        Some("Effective stage limited by Necklace (BASE)")
    );
    let low = row(of(&previews, "NECKLACE"), "PAIR");
    assert_eq!(low.effective_stage.as_deref(), Some("BASE"));
    assert!(low.note.is_none());
}

#[test]
fn accessory_pair_across_sets_is_blocked_with_no_bonus() {
    let l = accessories(&[
        ("headband", "izanami", "R1"),
        ("necklace", "radiance", "BASE"),
    ]);
    let dto = acc::evaluate_build(&repository(), &l).unwrap();
    for (slot, expected) in [
        ("HEADBAND", "Incompatible sets: Izanami and Radiance"),
        ("NECKLACE", "Incompatible sets: Radiance and Izanami"),
    ] {
        let pair = row(of(&dto.previews, slot), "PAIR");
        assert_eq!((pair.current, pair.required, pair.state), (2, 2, "BLOCKED"));
        assert_eq!(pair.reason.as_deref(), Some(expected));
        assert!(pair.active.is_none() && pair.potential.is_none());
        assert!(pair.effective_stage.is_none());
    }
    assert!(dto.active_bonuses.is_empty());
    assert!(!dto.pairs[0].active);
}

#[test]
fn accessory_full_set_counts_only_its_own_set_and_uses_the_lowest_stage() {
    // Five Izanami pieces: 5/8 incomplete, with a potential 8-piece.
    let five = accessories(&[
        ("headband", "izanami", "BASE"),
        ("necklace", "izanami", "BASE"),
        ("pendant", "izanami", "BASE"),
        ("amulet", "izanami", "BASE"),
        ("bangle", "izanami", "BASE"),
    ]);
    let previews = acc_previews(&five);
    let full = row(of(&previews, "HEADBAND"), "FULL_SET");
    assert_eq!(
        (full.current, full.required, full.state),
        (5, 8, "INCOMPLETE")
    );
    assert_eq!(full.reason.as_deref(), Some("Needs 3 more Izanami pieces"));
    // The Force pair is active while the full set is not: independent states.
    assert_eq!(row(of(&previews, "HEADBAND"), "PAIR").state, "ACTIVE");
    // Homogeneous and mixed completions.
    for (stages, expected) in [
        (["BASE"; 8], "BASE"),
        (["R1"; 8], "R1"),
        (["R1", "R1", "R1", "R1", "R1", "R1", "R1", "BASE"], "BASE"),
    ] {
        let previews = acc_previews(&all_of("izanami", stages));
        for slot in ["HEADBAND", "GLOVES", "RING"] {
            let full = row(of(&previews, slot), "FULL_SET");
            assert_eq!((full.current, full.required, full.state), (8, 8, "ACTIVE"));
            assert_eq!(full.effective_stage.as_deref(), Some(expected));
            assert_eq!(full.active.as_ref().unwrap().stage, expected);
            assert!(full.potential.is_none());
        }
    }
    // 7 R1 + 1 BASE: an R1 piece is told which piece bounds the stage.
    let previews = acc_previews(&all_of(
        "izanami",
        ["R1", "R1", "R1", "R1", "R1", "R1", "R1", "BASE"],
    ));
    assert_eq!(
        row(of(&previews, "HEADBAND"), "FULL_SET").note.as_deref(),
        Some("Effective stage limited by Ring (BASE)")
    );
    assert!(row(of(&previews, "RING"), "FULL_SET").note.is_none());
    // The Power pair (Gloves R1 + Ring BASE) is BASE; the Force pair stays R1.
    assert_eq!(
        row(of(&previews, "HEADBAND"), "PAIR")
            .effective_stage
            .as_deref(),
        Some("R1")
    );
    assert_eq!(
        row(of(&previews, "GLOVES"), "PAIR")
            .effective_stage
            .as_deref(),
        Some("BASE")
    );
}

#[test]
fn accessory_pieces_of_other_sets_block_the_full_set_only() {
    let mut entries: Vec<_> = SLOTS.iter().map(|s| (*s, "izanami", "BASE")).collect();
    entries[7] = ("ring", "radiance", "BASE");
    let previews = acc_previews(&accessories(&entries));
    let full = row(of(&previews, "HEADBAND"), "FULL_SET");
    assert_eq!((full.current, full.required, full.state), (7, 8, "BLOCKED"));
    assert!(
        full.reason
            .as_ref()
            .unwrap()
            .contains("other sets equipped: Radiance")
    );
    assert!(full.active.is_none() && full.potential.is_none());
    // The Force pair (both Izanami) is unaffected; the Power pair is blocked.
    assert_eq!(row(of(&previews, "HEADBAND"), "PAIR").state, "ACTIVE");
    assert_eq!(row(of(&previews, "GLOVES"), "PAIR").state, "BLOCKED");
    let ring = row(of(&previews, "RING"), "FULL_SET");
    assert_eq!((ring.current, ring.state), (1, "BLOCKED"));
    assert_eq!(ring.label, "Radiance full set");
}

#[test]
fn accessory_unspecified_is_never_converted_to_base() {
    let previews = acc_previews(&all_of("senju", ["UNSPECIFIED"; 8]));
    for p in &previews {
        assert_eq!(p.stage, "UNSPECIFIED");
        assert_eq!(p.stage_label, "Stage not recorded");
        for b in &p.bonuses {
            assert_eq!(b.state, "ACTIVE");
            assert_eq!(b.effective_stage.as_deref(), Some("UNSPECIFIED"));
            assert_eq!(
                b.effective_stage_label.as_deref(),
                Some("Stage not recorded")
            );
            assert_eq!(b.active.as_ref().unwrap().stage, "UNSPECIFIED");
        }
    }
    let one = acc_previews(&accessories(&[("pendant", "senju", "UNSPECIFIED")]));
    let pair = row(of(&one, "PENDANT"), "PAIR");
    assert_eq!(pair.state, "INCOMPLETE");
    assert_eq!(pair.potential.as_ref().unwrap().stage, "UNSPECIFIED");
    assert_eq!(
        pair.potential.as_ref().unwrap().stage_label,
        "Stage not recorded"
    );
    assert!(
        serde_json::to_string(&one)
            .unwrap()
            .matches("\"BASE\"")
            .next()
            .is_none()
    );
}

#[test]
fn accessory_potential_is_absent_when_no_bonus_is_recorded_at_that_stage() {
    // Radiance records only BASE; a synthetic R1 piece would have no potential, so simulate it
    // with a set whose R1 pair bonus was removed.
    let pack = reference_catalogue().unwrap().snapshot().clone();
    let mut d = pack
        .contents
        .iter()
        .find_map(|c| match c {
            Content::AccessorySetDefinition(d) if d.id.0 == "accessory_set:izanami" => {
                Some(d.clone())
            }
            _ => None,
        })
        .unwrap();
    d.variants[0]
        .pair_bonuses
        .retain(|b| b.category != AttributeFamily::Force);
    let l = accessories(&[("headband", "izanami", "R1")]);
    let r = engine::accessory_build::evaluate_accessory_build(&l, &[&d], &pack.stats).unwrap();
    let p = &r.piece_previews[0];
    assert_eq!(p.pair.state, PreviewState::Incomplete);
    assert!(p.pair.potential.is_none());
    // Two R1 pieces still qualify for the BASE pair: the highest recorded stage they both meet.
    let l = accessories(&[("headband", "izanami", "R1"), ("necklace", "izanami", "R1")]);
    let r = engine::accessory_build::evaluate_accessory_build(&l, &[&d], &pack.stats).unwrap();
    assert_eq!(r.piece_previews[0].pair.state, PreviewState::Active);
    assert_eq!(
        r.piece_previews[0].pair.effective_stage.as_ref().unwrap().0,
        "BASE"
    );
    // Both pieces present, same set, but nothing recorded for the combination at all.
    d.pair_bonuses
        .retain(|b| b.category != AttributeFamily::Force);
    let r = engine::accessory_build::evaluate_accessory_build(&l, &[&d], &pack.stats).unwrap();
    assert_eq!(r.piece_previews[0].pair.state, PreviewState::Unavailable);
    assert!(r.piece_previews[0].pair.active.is_none());
}

#[test]
fn accessory_library_preview_is_catalogue_data_independent_of_any_build() {
    let options = acc::accessory_options(&repository()).unwrap();
    let izanami = options
        .sets
        .iter()
        .find(|s| s.set_id == "accessory_set:izanami")
        .unwrap();
    assert_eq!(
        izanami
            .stages
            .iter()
            .map(|s| s.stage.as_str())
            .collect::<Vec<_>>(),
        ["BASE", "R1"]
    );
    for stage in &izanami.stages {
        let families: Vec<_> = stage
            .bonuses
            .iter()
            .filter_map(|b| b.family.clone())
            .collect();
        assert_eq!(families, ["FORCE", "CHAKRA", "AGILITY", "POWER"]);
        let full = stage.bonuses.iter().find(|b| b.family.is_none()).unwrap();
        assert_eq!(full.threshold, Some(8));
        assert!(stage.bonuses.iter().all(|b| b.text.display_text.is_some()));
    }
    let r1_force = &izanami.stages[1].bonuses[0];
    assert!(
        r1_force
            .text
            .display_text
            .as_ref()
            .unwrap()
            .contains("HP +30%")
    );
    assert!(!r1_force.text.editorial_notes.is_empty());
    let senju = options
        .sets
        .iter()
        .find(|s| s.set_id == "accessory_set:senju")
        .unwrap();
    assert_eq!(senju.stages.len(), 1);
    assert_eq!(senju.stages[0].stage, "UNSPECIFIED");
    assert_eq!(senju.stages[0].stage_label, "Stage not recorded");
    let piece = |name: &str| {
        options
            .pieces
            .iter()
            .find(|o| o.piece_id.0 == name)
            .unwrap()
    };
    assert_eq!(
        piece("accessory_piece:radiance_bracelet").pair_family,
        "AGILITY"
    );
    assert_eq!(piece("accessory_piece:guren_ring").pair_family, "POWER");
    // No state, progress or activation vocabulary leaks into the catalogue preview.
    let json = serde_json::to_string(&options.sets).unwrap();
    assert!(!json.contains("INCOMPLETE") && !json.contains("\"state\""));
}

// ---------- Equipment ----------
fn equipment(sets: [&str; 6], stages: [&str; 6]) -> ManualEquipmentLoadout {
    let mut v = json!({});
    for (i, slot) in ["weapon", "armor", "headband", "cloak", "boots", "belt"]
        .iter()
        .enumerate()
    {
        if sets[i].is_empty() {
            continue;
        }
        let kind = if i == 0 { "kunai" } else { slot };
        v[slot] = json!({"set_id":format!("equipment_set:{}",sets[i]),
            "piece_id":format!("equipment_piece:{}_{kind}",sets[i]),"stage":stages[i]});
    }
    serde_json::from_value(v).unwrap()
}
fn eq_previews(l: &ManualEquipmentLoadout) -> Vec<PiecePreviewDto> {
    eq::evaluate_build(&repository(), l).unwrap().previews
}
fn threshold(p: &PiecePreviewDto, n: usize) -> &BonusProgressDto {
    p.bonuses.iter().find(|b| b.threshold == Some(n)).unwrap()
}

#[test]
fn equipment_progress_grows_1_2_4_6_with_engine_resolved_states() {
    let stages = ["R2"; 6];
    let mut seen = vec![];
    for count in [1, 2, 4, 6] {
        let mut sets = [""; 6];
        sets[..count].fill("izanami");
        let previews = eq_previews(&equipment(sets, stages));
        let p = &previews[0];
        assert_eq!(previews.len(), count);
        let progress = p.set_progress.as_ref().unwrap();
        assert_eq!((progress.current, progress.required), (count, 6));
        assert_eq!(p.set_name, "Izanami");
        assert_eq!(p.name, "Izanami Kunai");
        seen.push(
            [2, 4, 6]
                .map(|n| {
                    let t = threshold(p, n);
                    (t.current, t.required, t.state, t.effective_stage.clone())
                })
                .to_vec(),
        );
    }
    let active = |stage: &str| Some(stage.to_string());
    assert_eq!(
        seen[0],
        [
            (1, 2, "INCOMPLETE", None),
            (1, 4, "INCOMPLETE", None),
            (1, 6, "INCOMPLETE", None)
        ]
    );
    assert_eq!(
        seen[1],
        [
            (2, 2, "ACTIVE", active("R2")),
            (2, 4, "INCOMPLETE", None),
            (2, 6, "INCOMPLETE", None)
        ]
    );
    assert_eq!(
        seen[2],
        [
            (2, 2, "ACTIVE", active("R2")),
            (4, 4, "ACTIVE", active("R2")),
            (4, 6, "INCOMPLETE", None)
        ]
    );
    assert_eq!(
        seen[3],
        [
            (2, 2, "ACTIVE", active("R2")),
            (4, 4, "ACTIVE", active("R2")),
            (6, 6, "ACTIVE", active("R2"))
        ]
    );
}

#[test]
fn equipment_preview_reports_mixed_stages_exactly_as_the_engine_resolved_them() {
    let dto = eq::evaluate_build(
        &repository(),
        &equipment(["izanami"; 6], ["R2", "R2", "R1", "R1", "BASE", "BASE"]),
    )
    .unwrap();
    for p in &dto.previews {
        let stages: Vec<_> = [2, 4, 6]
            .iter()
            .map(|n| threshold(p, *n).effective_stage.clone().unwrap())
            .collect();
        assert_eq!(stages, ["R2", "R1", "BASE"]);
    }
    // Same stages as Active Bonuses.
    let active: Vec<_> = dto
        .active_bonuses
        .iter()
        .map(|b| b.text.stage.clone())
        .collect();
    assert_eq!(active, ["R2", "R1", "BASE"]);
    let t = threshold(&dto.previews[0], 4);
    assert_eq!(t.active.as_ref().unwrap().stage, "R1");
    assert!(t.active.as_ref().unwrap().display_text.is_some());
    assert!(t.potential.is_none());
}

#[test]
fn equipment_preview_only_explains_the_inspected_pieces_set() {
    let dto = eq::evaluate_build(
        &repository(),
        &equipment(
            [
                "iron_will",
                "iron_will",
                "izanami",
                "izanami",
                "yin_yang",
                "yin_yang",
            ],
            ["R2", "R2", "R1", "R1", "BASE", "BASE"],
        ),
    )
    .unwrap();
    for (index, (set, stage)) in [("Iron Will", "R2"), ("Izanami", "R1"), ("Yin-Yang", "BASE")]
        .into_iter()
        .enumerate()
    {
        let p = &dto.previews[index * 2];
        assert_eq!(p.set_name, set);
        assert_eq!(p.set_progress.as_ref().unwrap().current, 2);
        let two = threshold(p, 2);
        assert_eq!(
            (two.state, two.effective_stage.as_deref()),
            ("ACTIVE", Some(stage))
        );
        assert_eq!(threshold(p, 4).state, "INCOMPLETE");
        assert_eq!(threshold(p, 6).state, "INCOMPLETE");
        // Text and provenance mention only this set.
        let json = serde_json::to_string(p).unwrap();
        for other in ["Iron Will", "Izanami", "Yin-Yang"] {
            if other != set {
                assert!(!json.contains(other), "{set} preview mentions {other}");
            }
        }
    }
    // The potential 4-piece of the Iron Will R2 piece is labelled with the piece's stage.
    let p = &dto.previews[0];
    let potential = threshold(p, 4).potential.as_ref().unwrap();
    assert_eq!(potential.stage, "R2");
    assert!(threshold(p, 4).active.is_none());
    // Potential bonuses are not in the ledger: Iron Will only has its 2-piece contributions.
    assert!(
        dto.raw
            .ledger
            .iter()
            .filter(|c| c.source.set_id.0 == "equipment_set:iron_will")
            .all(|c| matches!(c.source.threshold, None | Some(2)))
    );
}

#[test]
fn equipment_potential_uses_the_pieces_own_stage_and_may_be_unavailable() {
    let previews = eq_previews(&equipment(["iron_will", "", "", "", "", ""], ["BASE"; 6]));
    assert_eq!(
        threshold(&previews[0], 2).potential.as_ref().unwrap().stage,
        "BASE"
    );
    // Synthetic set: no 4-piece bonus recorded at all.
    let pack = reference_catalogue().unwrap().snapshot().clone();
    let mut d = pack
        .contents
        .iter()
        .find_map(|c| match c {
            Content::EquipmentSetDefinition(d) if d.id.0 == "equipment_set:izanami" => {
                Some(d.clone())
            }
            _ => None,
        })
        .unwrap();
    d.set_bonuses.retain(|b| b.required_pieces != 4);
    d.variants
        .iter_mut()
        .for_each(|v| v.set_bonuses.retain(|b| b.required_pieces != 4));
    let one = evaluate_equipment_build(
        &equipment(["izanami", "", "", "", "", ""], ["R1"; 6]),
        &[&d],
        &pack.stats,
    )
    .unwrap();
    let four_piece = &one.piece_previews[0].thresholds[1];
    assert_eq!(four_piece.state, PreviewState::Incomplete);
    assert!(four_piece.potential.is_none());
    let four = evaluate_equipment_build(
        &equipment(
            ["izanami", "izanami", "izanami", "izanami", "", ""],
            ["BASE"; 6],
        ),
        &[&d],
        &pack.stats,
    )
    .unwrap();
    let t = &four.piece_previews[0].thresholds[1];
    assert_eq!(t.state, PreviewState::Unavailable);
    assert!(t.active.is_none() && t.potential.is_none());
    assert_eq!(
        four.piece_previews[0].thresholds[0].state,
        PreviewState::Active
    );
}

#[test]
fn equipment_library_preview_lists_recorded_bonuses_per_stage() {
    let options = eq::equipment_options(&repository()).unwrap();
    let izanami = options
        .sets
        .iter()
        .find(|s| s.set_id == "equipment_set:izanami")
        .unwrap();
    assert_eq!(
        izanami
            .stages
            .iter()
            .map(|s| s.stage.as_str())
            .collect::<Vec<_>>(),
        ["BASE", "R1", "R2"]
    );
    for stage in &izanami.stages {
        assert_eq!(
            stage
                .bonuses
                .iter()
                .map(|b| b.threshold.unwrap())
                .collect::<Vec<_>>(),
            [2, 4, 6]
        );
        assert!(stage.bonuses.iter().all(|b| b.text.source_text.is_some()));
    }
    let iron = options
        .sets
        .iter()
        .find(|s| s.set_id == "equipment_set:iron_will")
        .unwrap();
    assert_eq!(
        iron.stages
            .iter()
            .map(|s| s.stage.as_str())
            .collect::<Vec<_>>(),
        ["BASE", "R2"]
    );
    let json: Value = serde_json::to_value(&options.sets).unwrap();
    assert!(!json.to_string().contains("INCOMPLETE"));
}
