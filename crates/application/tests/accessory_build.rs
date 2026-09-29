use application::{accessory_build::*, catalogue::*, desktop::reference_catalogue};
use domain::*;
use engine::accessory_build::*;
use serde_json::{Value, json};

const SLOTS: [&str; 8] = [
    "headband", "necklace", "pendant", "amulet", "bangle", "bracelet", "gloves", "ring",
];
fn repository() -> InMemoryCatalogue {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    r
}
fn selection(set: &str, slot: &str, stage: &str) -> Value {
    json!({"set_id": format!("accessory_set:{set}"),
        "piece_id": format!("accessory_piece:{set}_{slot}"), "stage": stage})
}
/// Slots not listed stay empty; entries are (slot, set, stage).
fn loadout(entries: &[(&str, &str, &str)]) -> ManualAccessoryLoadout {
    let mut v = json!({});
    for (slot, set, stage) in entries {
        v[slot] = selection(set, slot, stage);
    }
    serde_json::from_value(v).unwrap()
}
fn full(set: &str, stages: [&str; 8]) -> ManualAccessoryLoadout {
    let entries: Vec<_> = SLOTS
        .iter()
        .zip(stages)
        .map(|(slot, stage)| (*slot, set, stage))
        .collect();
    loadout(&entries)
}
fn pair_stage(dto: &AccessoryBuildDto, family: &str) -> Option<String> {
    dto.pairs
        .iter()
        .find(|p| p.category.as_deref() == Some(family))
        .unwrap()
        .stage
        .clone()
}
fn total(dto: &AccessoryBuildDto, stat: &str, op: Operation) -> f64 {
    dto.raw
        .summary
        .iter()
        .filter(|s| s.stat_id.0 == stat && s.operation == op)
        .map(|s| s.value)
        .sum()
}
fn accessory(pack: &CatalogueSnapshot, name: &str) -> AccessorySetDefinition {
    pack.contents
        .iter()
        .find_map(|c| match c {
            Content::AccessorySetDefinition(d) if d.id.0 == format!("accessory_set:{name}") => {
                Some(d.clone())
            }
            _ => None,
        })
        .unwrap()
}

#[test]
fn options_list_one_entry_per_recorded_piece_stage_without_inventing_any() {
    let options = accessory_options(&repository()).unwrap();
    assert_eq!(options.pieces.len(), 40); // Izanami 8 x (BASE, R1) + Senju, Radiance, Guren 8 each
    let stages = |set: &str, piece: &str| {
        options
            .pieces
            .iter()
            .filter(|o| {
                o.set_id.0 == format!("accessory_set:{set}")
                    && serde_json::to_value(o.slot).unwrap() == json!(piece)
            })
            .map(|o| o.stage.0.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(stages("izanami", "HEADBAND"), ["BASE", "R1"]);
    assert_eq!(stages("radiance", "RING"), ["BASE"]);
    assert_eq!(stages("guren", "RING"), ["BASE"]);
    assert_eq!(stages("senju", "RING"), ["UNSPECIFIED"]);
    let senju = options
        .pieces
        .iter()
        .find(|o| o.set_id.0 == "accessory_set:senju")
        .unwrap();
    assert_eq!(senju.stage_label, "Stage not recorded");
    assert!(options.pieces.iter().all(|o| o.stage.0 != "R2"));
    assert!(
        options
            .pieces
            .iter()
            .filter(|o| o.stage.0 == "R1")
            .all(|o| o.set_name == "Izanami")
    );
}

#[test]
fn homogeneous_pairs_resolve_their_own_stage() {
    let repo = repository();
    for stage in ["BASE", "R1"] {
        let r = evaluate_build(
            &repo,
            &loadout(&[
                ("headband", "izanami", stage),
                ("necklace", "izanami", stage),
            ]),
        )
        .unwrap();
        assert_eq!(pair_stage(&r, "Force").as_deref(), Some(stage));
        assert!(r.pairs[0].active);
        assert_eq!(r.pairs[0].set_name.as_deref(), Some("Izanami"));
        assert_eq!(r.pairs.iter().filter(|p| p.active).count(), 1);
        assert!(!r.full_set.active);
        assert_eq!(r.full_set.state, "MISSING_PIECES");
        assert_eq!(r.active_bonuses.len(), 1);
        assert_eq!(r.active_bonuses[0].kind, "PAIR");
        assert_eq!(r.active_bonuses[0].text.stage, stage);
    }
}

#[test]
fn mixed_pair_is_bounded_by_the_lowest_piece_in_either_order() {
    let repo = repository();
    for (headband, necklace) in [("R1", "BASE"), ("BASE", "R1")] {
        let r = evaluate_build(
            &repo,
            &loadout(&[
                ("headband", "izanami", headband),
                ("necklace", "izanami", necklace),
            ]),
        )
        .unwrap();
        assert_eq!(pair_stage(&r, "Force").as_deref(), Some("BASE"));
        // Piece stats keep their own stage; only the bonus is bounded.
        assert_eq!(
            total(&r, "stat:force", Operation::AddFlat),
            68000.0 + 69500.0
        );
        assert_eq!(total(&r, "stat:hp", Operation::AddPercentPoints), 25.0);
        assert!(!r.ledger.iter().any(|c| c.source == "Izanami R1 Force pair"));
        assert!(
            r.ledger
                .iter()
                .any(|c| c.source == "Izanami BASE Force pair")
        );
    }
    // Both pieces R1 reach the R1 pair.
    let r = evaluate_build(
        &repo,
        &loadout(&[("headband", "izanami", "R1"), ("necklace", "izanami", "R1")]),
    )
    .unwrap();
    assert_eq!(total(&r, "stat:hp", Operation::AddPercentPoints), 30.0);
}

#[test]
fn pairs_need_both_slots_from_the_same_set() {
    let repo = repository();
    let r = evaluate_build(
        &repo,
        &loadout(&[
            ("headband", "izanami", "BASE"),
            ("necklace", "radiance", "BASE"),
        ]),
    )
    .unwrap();
    let force = &r.pairs[0];
    assert!(!force.active);
    assert_eq!(force.state, "DIFFERENT_SETS");
    assert!(
        force
            .reason
            .as_ref()
            .unwrap()
            .contains("Izanami and Radiance")
    );
    assert!(force.bonus.is_none() && force.set_id.is_none() && force.stage.is_none());
    assert!(r.active_bonuses.is_empty());
    assert!(r.raw.summary.iter().all(|s| s.stat_id.0 == "stat:force"));
    // A single piece fails on a missing partner.
    let r = evaluate_build(&repo, &loadout(&[("headband", "izanami", "BASE")])).unwrap();
    assert_eq!(r.pairs[0].state, "MISSING_PIECES");
    assert_eq!(r.pairs[0].reason.as_deref(), Some("Missing Necklace"));
    assert_eq!(
        r.pairs[1].reason.as_deref(),
        Some("Missing Pendant and Amulet")
    );
    // Two different sets across different pairs each keep their own pair.
    let r = evaluate_build(
        &repo,
        &loadout(&[
            ("headband", "izanami", "BASE"),
            ("necklace", "izanami", "BASE"),
            ("pendant", "radiance", "BASE"),
            ("amulet", "radiance", "BASE"),
        ]),
    )
    .unwrap();
    let sets: Vec<_> = r.pairs.iter().filter_map(|p| p.set_name.clone()).collect();
    assert_eq!(sets, ["Izanami", "Radiance"]);
}

#[test]
fn full_set_uses_the_same_lowest_piece_rule() {
    let repo = repository();
    for (stages, expected) in [
        (["BASE"; 8], "BASE"),
        (["R1"; 8], "R1"),
        (["R1", "R1", "R1", "R1", "R1", "R1", "R1", "BASE"], "BASE"),
        (["BASE", "R1", "R1", "R1", "R1", "R1", "R1", "R1"], "BASE"),
    ] {
        let r = evaluate_build(&repo, &full("izanami", stages)).unwrap();
        assert!(r.complete && r.full_set.active);
        assert_eq!(r.full_set.stage.as_deref(), Some(expected));
        assert_eq!(r.full_set.set_name.as_deref(), Some("Izanami"));
        assert_eq!(r.full_set.bonus.as_ref().unwrap().stage, expected);
        assert_eq!(r.active_bonuses.len(), 5);
        assert_eq!(r.active_bonuses[4].kind, "FULL_SET");
        assert_eq!(r.active_bonuses[4].text.piece_ids.len(), 8);
        // Own snapshot even though BASE and R1 8-piece text is identical today.
        assert!(
            r.ledger
                .iter()
                .any(|c| c.source == format!("Izanami {expected} 8-piece bonus"))
        );
    }
    // 7 R1 + 1 BASE: the pairs that do not include the BASE piece still reach R1.
    let r = evaluate_build(
        &repo,
        &full(
            "izanami",
            ["R1", "R1", "R1", "R1", "R1", "R1", "R1", "BASE"],
        ),
    )
    .unwrap();
    let stages: Vec<_> = r.pairs.iter().map(|p| p.stage.clone().unwrap()).collect();
    assert_eq!(stages, ["R1", "R1", "R1", "BASE"]);
    let r = evaluate_build(&repo, &full("izanami", ["R1"; 8])).unwrap();
    assert_eq!(total(&r, "stat:force", Operation::AddFlat), 2.0 * 69500.0);
    assert_eq!(total(&r, "stat:power", Operation::AddFlat), 2.0 * 695000.0);
    assert_eq!(
        total(&r, "stat:control_resistance", Operation::AddPercentPoints),
        4.0 * 30.0 + 5.0
    );
    assert_eq!(
        total(&r, "stat:weaken_enemy_attack", Operation::AddPercentPoints),
        20.0 + 5.0
    );
}

#[test]
fn full_set_needs_eight_pieces_of_one_set() {
    let repo = repository();
    let mut entries: Vec<_> = SLOTS.iter().map(|s| (*s, "izanami", "BASE")).collect();
    entries[7] = ("ring", "radiance", "BASE");
    let r = evaluate_build(&repo, &loadout(&entries)).unwrap();
    assert!(r.complete);
    assert!(!r.full_set.active);
    assert_eq!(r.full_set.state, "DIFFERENT_SETS");
    assert_eq!(r.pairs.iter().filter(|p| p.active).count(), 3);
    assert!(r.active_bonuses.iter().all(|b| b.kind == "PAIR"));
    entries.pop();
    let r = evaluate_build(&repo, &loadout(&entries)).unwrap();
    assert!(!r.complete);
    assert_eq!(r.full_set.state, "MISSING_PIECES");
    assert_eq!(r.full_set.reason.as_deref(), Some("7 / 8 pieces equipped"));
}

#[test]
fn unspecified_is_a_distinct_unranked_stage_and_never_base() {
    let repo = repository();
    let r = evaluate_build(&repo, &full("senju", ["UNSPECIFIED"; 8])).unwrap();
    assert!(r.full_set.active);
    assert_eq!(r.full_set.stage.as_deref(), Some("UNSPECIFIED"));
    assert_eq!(
        r.full_set.stage_label.as_deref(),
        Some("Stage not recorded")
    );
    assert!(r.pairs.iter().all(|p| p.active));
    assert!(
        r.pairs
            .iter()
            .all(|p| p.stage.as_deref() == Some("UNSPECIFIED"))
    );
    assert!(r.ledger.iter().all(|c| !c.source.contains("BASE")));
    assert!(
        r.ledger
            .iter()
            .any(|c| c.source == "Senju (stage not recorded) Force pair")
    );
    assert_eq!(
        total(&r, "stat:damage_rate", Operation::AddPercentPoints),
        40.0
    );
    // BASE is not a recorded stage of Senju and is not accepted in its place.
    assert!(evaluate_build(&repo, &full("senju", ["BASE"; 8])).is_err());
    // A BASE-only set does not accept UNSPECIFIED either.
    assert!(evaluate_build(&repo, &full("radiance", ["UNSPECIFIED"; 8])).is_err());
    // A set that mixes UNSPECIFIED with ranked stages has no known order: it is refused.
    let pack = reference_catalogue().unwrap().snapshot().clone();
    let mut senju = accessory(&pack, "senju");
    let mut variant = accessory(&pack, "izanami").variants[0].clone();
    variant.stage = Stage("BASE".into());
    senju.variants.push(variant);
    assert!(accessory_progression(&senju).is_err());
    assert!(
        !accessory_progression(&accessory(&pack, "senju"))
            .unwrap()
            .ordered
    );
    assert!(
        accessory_progression(&accessory(&pack, "izanami"))
            .unwrap()
            .ordered
    );
}

#[test]
fn progression_extends_to_future_rn_stages_without_special_casing() {
    let pack = reference_catalogue().unwrap().snapshot().clone();
    let mut d = accessory(&pack, "izanami");
    let mut r2 = d.variants[0].clone();
    r2.stage = Stage("R2".into());
    for p in &mut r2.pair_bonuses {
        p.stage = Stage("R2".into());
    }
    r2.full_set_bonus.as_mut().unwrap().stage = Stage("R2".into());
    for p in &mut r2.piece_stats {
        for s in &mut p.stats {
            s.value += 1000.0;
        }
    }
    d.variants.push(r2);
    assert_eq!(
        accessory_progression(&d).unwrap().stages,
        [Stage("BASE".into()), Stage("R1".into()), Stage("R2".into())]
    );
    let pair = |a: &str, b: &str| {
        let l = loadout(&[("headband", "izanami", a), ("necklace", "izanami", b)]);
        evaluate_accessory_build(&l, &[&d], &pack.stats)
            .unwrap()
            .pairs[0]
            .stage
            .clone()
            .map(|s| s.0)
    };
    assert_eq!(pair("R2", "R2").as_deref(), Some("R2"));
    assert_eq!(pair("R2", "R1").as_deref(), Some("R1"));
    assert_eq!(pair("R1", "R2").as_deref(), Some("R1"));
    assert_eq!(pair("R2", "BASE").as_deref(), Some("BASE"));
    let staged = |top: usize| {
        let entries: Vec<_> = SLOTS
            .iter()
            .enumerate()
            .map(|(i, s)| (*s, "izanami", if i < top { "R2" } else { "R1" }))
            .collect();
        evaluate_accessory_build(&loadout(&entries), &[&d], &pack.stats).unwrap()
    };
    assert_eq!(staged(5).full_set.stage.as_ref().unwrap().0, "R1");
    let r = staged(7);
    assert_eq!(r.full_set.stage.as_ref().unwrap().0, "R1");
    assert_eq!(r.pairs[0].stage.as_ref().unwrap().0, "R2");
    assert_eq!(r.pairs[3].stage.as_ref().unwrap().0, "R1");
    assert_eq!(staged(8).full_set.stage.as_ref().unwrap().0, "R2");
}

#[test]
fn rust_rejects_invalid_selections() {
    let repo = repository();
    let ok = loadout(&[("headband", "izanami", "BASE")]);
    assert!(evaluate_build(&repo, &ok).is_ok());
    let mutate = |f: &dyn Fn(&mut ManualAccessoryLoadout)| {
        let mut l = ok.clone();
        f(&mut l);
        evaluate_build(&repo, &l)
    };
    // Unknown set, unknown piece, piece of another set, piece for another slot, unrecorded stage.
    assert!(
        mutate(&|l| l.headband.as_mut().unwrap().set_id = "accessory_set:nope".into()).is_err()
    );
    assert!(
        mutate(&|l| l.headband.as_mut().unwrap().piece_id = "accessory_piece:nope".into()).is_err()
    );
    assert!(
        mutate(&|l| l.headband.as_mut().unwrap().set_id = "accessory_set:radiance".into()).is_err()
    );
    assert!(mutate(&|l| l.necklace = l.headband.take()).is_err());
    assert!(mutate(&|l| l.headband.as_mut().unwrap().stage = Stage("R2".into())).is_err());
    assert!(mutate(&|l| l.headband.as_mut().unwrap().stage = Stage("UNSPECIFIED".into())).is_err());
    assert!(mutate(&|l| l.headband.as_mut().unwrap().stage = Stage("base".into())).is_err());
    assert!(
        mutate(&|l| l.headband.as_mut().unwrap().set_id = "equipment_set:izanami".into()).is_err()
    );
    // Slots are unique by construction; unknown slots, duplicates and extra fields are refused.
    assert!(serde_json::from_value::<ManualAccessoryLoadout>(json!({"shoes": null})).is_err());
    assert!(
        serde_json::from_str::<ManualAccessoryLoadout>(r#"{"ring":null,"ring":null}"#).is_err()
    );
    assert!(
        serde_json::from_value::<ManualAccessoryLoadout>(
            json!({"ring": {"set_id":"a","piece_id":"b","stage":"BASE","extra":1}})
        )
        .is_err()
    );
}

#[test]
fn empty_build_is_valid_and_leaves_the_catalogue_untouched() {
    let repo = repository();
    let before = serde_json::to_value(repo.snapshot().unwrap()).unwrap();
    let r = evaluate_build(&repo, &ManualAccessoryLoadout::default()).unwrap();
    assert!(!r.complete && r.equipped.is_empty());
    assert!(r.summary.is_empty() && r.ledger.is_empty() && r.active_bonuses.is_empty());
    assert_eq!(
        r.pairs
            .iter()
            .map(|p| p.category.clone().unwrap())
            .collect::<Vec<_>>(),
        ["Force", "Chakra", "Agility", "Power"]
    );
    assert!(r.pairs.iter().all(|p| p.state == "MISSING_PIECES"));
    let l = evaluate_build(&repo, &full("izanami", ["BASE"; 8])).unwrap();
    let json = serde_json::to_value(&l).unwrap();
    let restored: ManualAccessoryLoadout =
        serde_json::from_value(json["raw"]["loadout"].clone()).unwrap();
    assert_eq!(restored.ring.unwrap().stage.0, "BASE");
    assert_eq!(json["pairs"][0]["state"], "ACTIVE");
    assert_eq!(
        before,
        serde_json::to_value(repo.snapshot().unwrap()).unwrap()
    );
}

#[test]
fn conditional_scope_is_preserved_and_never_executed() {
    let repo = repository();
    // Izanami: Bond/Strong are per target; Position Interchange and Chaotic Storm carry no chance.
    let r = evaluate_build(&repo, &full("izanami", ["BASE"; 8])).unwrap();
    let chance = |needle: &str| {
        r.conditional_effects
            .iter()
            .filter(|c| c.source.contains(needle))
            .flat_map(|c| c.rows.iter().map(|row| row.chance.clone()))
            .collect::<Vec<_>>()
    };
    assert!(chance("Force pair").iter().any(|c| c == "40% · per target"));
    assert!(
        chance("Chakra pair")
            .iter()
            .any(|c| c == "40% · per target")
    );
    assert!(chance("Agility pair").iter().all(|c| !c.contains('%')));
    assert!(chance("8-piece").iter().all(|c| !c.contains('%')));
    assert_eq!(r.conditional_effects.len(), 4); // Bond, Strong, Position Interchange, Chaotic Storm
    for c in &r.raw.conditional_effects {
        assert!(
            !r.raw
                .ledger
                .iter()
                .any(|l| l.entry.source_effect_id.as_ref() == Some(&c.effect.id))
        );
    }
    // Guren: per activation, plus effects without chance and without scope.
    let r = evaluate_build(&repo, &full("guren", ["BASE"; 8])).unwrap();
    let chances: Vec<_> = r
        .conditional_effects
        .iter()
        .flat_map(|c| c.rows.iter().map(|row| row.chance.clone()))
        .collect();
    for expected in [
        "40% · per activation",
        "30% · per activation",
        "50% · per activation",
    ] {
        assert!(chances.iter().any(|c| c == expected), "{expected}");
    }
    assert!(chances.iter().all(|c| !c.contains("per target")));
    assert!(chances.iter().any(|c| !c.contains('%')));
    // Radiance 8-piece keeps its ON_SKILL damage as a granted, unevaluated effect.
    let r = evaluate_build(&repo, &full("radiance", ["BASE"; 8])).unwrap();
    assert!(
        r.conditional_effects
            .iter()
            .any(|c| c.source == "Radiance BASE 8-piece bonus")
    );
    assert!(
        r.conditional_effects
            .iter()
            .any(|c| c.support == CalculationSupport::Partial && c.timing == "AFTER_SKILL")
    );
}

#[test]
fn source_display_and_editorial_evidence_accompany_active_bonuses() {
    let repo = repository();
    let r = evaluate_build(&repo, &full("izanami", ["R1"; 8])).unwrap();
    let force = r.pairs[0].bonus.as_ref().unwrap();
    assert!(force.source_text.as_ref().unwrap().contains("HP"));
    assert!(force.display_text.as_ref().unwrap().contains("HP +30%"));
    assert!(!force.editorial_notes.is_empty());
    assert_eq!(force.piece_ids.len(), 2);
    assert!(
        force
            .rows
            .iter()
            .any(|row| row.chance == "40% · per target")
    );
    assert_eq!(r.active_bonuses[0].stage_label, "R1");
}

#[test]
fn summary_is_traceable_and_flat_and_percent_stay_separate() {
    let repo = repository();
    let r = evaluate_build(&repo, &full("izanami", ["BASE"; 8])).unwrap();
    for s in &r.raw.summary {
        assert_eq!(
            s.value,
            s.ledger_indices
                .iter()
                .map(|i| r.raw.ledger[*i].entry.value)
                .sum::<f64>()
        );
    }
    assert_eq!(total(&r, "stat:hp", Operation::AddPercentPoints), 25.0);
    assert_eq!(total(&r, "stat:hp", Operation::AddFlat), 0.0);
    assert_eq!(total(&r, "stat:power", Operation::AddFlat), 1_360_000.0);
    assert_eq!(total(&r, "stat:force", Operation::AddFlat), 136_000.0);
    assert!(r.ledger.iter().any(|c| c.source == "Izanami BASE Headband"));
    assert!(
        r.ledger
            .iter()
            .any(|c| c.source == "Izanami BASE Power pair")
    );
    assert!(
        r.ledger
            .iter()
            .any(|c| c.source == "Izanami BASE 8-piece bonus")
    );
}

#[test]
fn contexts_are_not_fabricated_for_non_wearer_static_effects() {
    let pack = reference_catalogue().unwrap().snapshot().clone();
    let mut d = accessory(&pack, "radiance");
    d.pair_bonuses[0].effects[0].target.natures = vec![Nature::Water];
    let l = loadout(&[
        ("headband", "radiance", "BASE"),
        ("necklace", "radiance", "BASE"),
    ]);
    let r = evaluate_accessory_build(&l, &[&d], &pack.stats).unwrap();
    assert!(
        r.conditional_effects
            .iter()
            .any(|e| e.reason == "NINJA_OR_FORMATION_CONTEXT_REQUIRED")
    );
    assert!(
        r.ledger
            .iter()
            .filter(|c| c.source.threshold == Some(2))
            .all(|c| c.entry.stat_id.0 != "stat:damage_rate")
    );
    // A pair bonus that is not on a canonical pair is an error, never silently ignored.
    d.pair_bonuses[0].required_slots = [AccessorySlot::Headband, AccessorySlot::Ring];
    assert!(evaluate_accessory_build(&l, &[&d], &pack.stats).is_err());
}
