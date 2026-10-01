//! M9 step 0: characterization of the canonical Accessory evaluator before and after the pair and
//! full-set selectors were extracted from it (`select_pair_bonus`, `select_full_bonus`).
//!
//! The semantic tests assert what the evaluator has always done (they passed before the
//! extraction). The digest tests fingerprint the evaluator's whole observable answer (every pair,
//! the full set, the summary and the ledger) over the loadouts the real pack can form from its five
//! `(set, stage)` cells (5^8 = 390,625 physical loadouts); the digests were recorded from the
//! evaluator as it was BEFORE the extraction and must never change by a refactor.
use domain::*;
use engine::accessory_build::{BonusState, evaluate_accessory_build};

const SLOTS: [&str; 8] = [
    "headband", "necklace", "pendant", "amulet", "bangle", "bracelet", "gloves", "ring",
];

fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../data/reference/stats.json")).unwrap()
}
fn definition(name: &str) -> AccessorySetDefinition {
    let path = format!(
        "{}/../../data/examples/accessories/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}
fn real() -> Vec<AccessorySetDefinition> {
    ["guren", "izanami", "radiance", "senju"]
        .iter()
        .map(|n| definition(n))
        .collect()
}
fn selection(set: &str, slot: &str, stage: &str) -> AccessorySelection {
    AccessorySelection {
        set_id: format!("accessory_set:{set}").as_str().into(),
        piece_id: format!("accessory_piece:{set}_{slot}").as_str().into(),
        stage: Stage(stage.into()),
    }
}
/// A loadout from (slot index, set, stage) entries; the rest stays empty.
fn loadout(entries: &[(usize, &str, &str)]) -> ManualAccessoryLoadout {
    let mut l = ManualAccessoryLoadout::default();
    for (slot, set, stage) in entries {
        let s = Some(selection(set, SLOTS[*slot], stage));
        match slot {
            0 => l.headband = s,
            1 => l.necklace = s,
            2 => l.pendant = s,
            3 => l.amulet = s,
            4 => l.bangle = s,
            5 => l.bracelet = s,
            6 => l.gloves = s,
            _ => l.ring = s,
        }
    }
    l
}
fn all(set: &str, stages: [&str; 8]) -> ManualAccessoryLoadout {
    let entries: Vec<_> = stages
        .iter()
        .enumerate()
        .map(|(slot, stage)| (slot, set, *stage))
        .collect();
    loadout(&entries)
}
fn build(
    l: &ManualAccessoryLoadout,
    defs: &[&AccessorySetDefinition],
) -> Result<engine::accessory_build::AccessoryBuildResult, engine::EvaluationError> {
    evaluate_accessory_build(l, defs, &stats())
}
fn state_of(s: &BonusState) -> &'static str {
    match s {
        BonusState::Active => "ACTIVE",
        BonusState::MissingPieces { .. } => "MISSING",
        BonusState::DifferentSets { .. } => "DIFFERENT",
        BonusState::NoBonusRecorded => "NO_BONUS",
    }
}

// -- Semantics the extraction must keep -----------------------------------------------------------

#[test]
fn a_homogeneous_pair_resolves_its_own_stage_and_a_mixed_one_the_lowest() {
    let d = definition("izanami");
    for (a, b, expected) in [
        ("BASE", "BASE", "BASE"),
        ("R1", "R1", "R1"),
        ("R1", "BASE", "BASE"),
        ("BASE", "R1", "BASE"),
    ] {
        let r = build(&loadout(&[(0, "izanami", a), (1, "izanami", b)]), &[&d]).unwrap();
        assert_eq!(state_of(&r.pairs[0].state), "ACTIVE");
        assert_eq!(r.pairs[0].stage.as_ref().unwrap().0, expected);
    }
}

#[test]
fn pieces_of_two_sets_never_activate_a_pair() {
    let (a, b) = (definition("izanami"), definition("radiance"));
    let l = loadout(&[(0, "izanami", "BASE"), (1, "radiance", "BASE")]);
    let r = build(&l, &[&a, &b]).unwrap();
    assert_eq!(state_of(&r.pairs[0].state), "DIFFERENT");
    assert!(r.pairs[0].bonus.is_none());
}

/// A bonus recorded only at BASE still serves a pair of R1 pieces: the rule is "the highest
/// recorded bonus stage the pieces reach", not "the stage the pieces are at".
#[test]
fn a_bonus_recorded_only_at_base_serves_pieces_at_r1() {
    let mut d = definition("izanami");
    d.variants[0].pair_bonuses.clear();
    let l = loadout(&[(0, "izanami", "R1"), (1, "izanami", "R1")]);
    let r = build(&l, &[&d]).unwrap();
    assert_eq!(state_of(&r.pairs[0].state), "ACTIVE");
    assert_eq!(r.pairs[0].stage.as_ref().unwrap().0, "BASE");
}

/// A pair of one set whose lowest piece is below every recorded bonus stage has no bonus at all.
#[test]
fn a_pair_below_every_recorded_bonus_stage_has_no_bonus_recorded() {
    let mut d = definition("izanami");
    d.pair_bonuses.clear();
    let l = loadout(&[(0, "izanami", "BASE"), (1, "izanami", "BASE")]);
    let r = build(&l, &[&d]).unwrap();
    assert_eq!(state_of(&r.pairs[0].state), "NO_BONUS");
    assert!(r.pairs[0].bonus.is_none() && r.pairs[0].stage.is_none());
    // The same pair with one R1 piece is still below R1's bonus; two R1 pieces reach it.
    let r = build(
        &loadout(&[(0, "izanami", "R1"), (1, "izanami", "BASE")]),
        &[&d],
    )
    .unwrap();
    assert_eq!(state_of(&r.pairs[0].state), "NO_BONUS");
    let r = build(
        &loadout(&[(0, "izanami", "R1"), (1, "izanami", "R1")]),
        &[&d],
    )
    .unwrap();
    assert_eq!(state_of(&r.pairs[0].state), "ACTIVE");
    assert_eq!(r.pairs[0].stage.as_ref().unwrap().0, "R1");
}

#[test]
fn the_full_set_takes_the_lowest_of_eight_and_is_independent_of_the_pairs() {
    let d = definition("izanami");
    let stage_of = |stages: [&str; 8]| {
        let r = build(&all("izanami", stages), &[&d]).unwrap();
        (
            r.full_set.stage.as_ref().map(|s| s.0.clone()),
            r.pairs
                .iter()
                .map(|p| p.stage.as_ref().unwrap().0.clone())
                .collect::<Vec<_>>(),
        )
    };
    let (full, pairs) = stage_of(["R1", "R1", "R1", "R1", "R1", "R1", "R1", "BASE"]);
    assert_eq!(full.as_deref(), Some("BASE"));
    assert_eq!(pairs, ["R1", "R1", "R1", "BASE"]);
    assert_eq!(stage_of(["R1"; 8]).0.as_deref(), Some("R1"));
    assert_eq!(stage_of(["BASE"; 8]).0.as_deref(), Some("BASE"));
}

/// The full-set stage does not follow the pair stages: with the full bonus recorded at BASE only,
/// eight R1 pieces give R1 pairs and the BASE full set.
#[test]
fn the_full_set_stage_is_resolved_from_the_pieces_not_from_the_pair_stages() {
    let mut d = definition("izanami");
    d.variants[0].full_set_bonus = None;
    let r = build(&all("izanami", ["R1"; 8]), &[&d]).unwrap();
    assert!(r.pairs.iter().all(|p| p.stage.as_ref().unwrap().0 == "R1"));
    assert_eq!(state_of(&r.full_set.state), "ACTIVE");
    assert_eq!(r.full_set.stage.as_ref().unwrap().0, "BASE");
}

#[test]
fn a_set_without_a_full_set_bonus_still_activates_its_pairs() {
    let mut d = definition("radiance");
    d.full_set_bonus = None;
    let r = build(&all("radiance", ["BASE"; 8]), &[&d]).unwrap();
    assert!(r.pairs.iter().all(|p| state_of(&p.state) == "ACTIVE"));
    assert_eq!(state_of(&r.full_set.state), "NO_BONUS");
    assert!(r.full_set.bonus.is_none() && r.full_set.stage.is_none());
}

#[test]
fn eight_pieces_of_two_sets_activate_no_full_set_but_keep_their_pairs() {
    let (a, b) = (definition("izanami"), definition("radiance"));
    let mut entries: Vec<_> = (0..8).map(|s| (s, "izanami", "BASE")).collect();
    entries[6] = (6, "radiance", "BASE");
    entries[7] = (7, "radiance", "BASE");
    let r = build(&loadout(&entries), &[&a, &b]).unwrap();
    assert_eq!(state_of(&r.full_set.state), "DIFFERENT");
    assert_eq!(
        r.pairs
            .iter()
            .filter(|p| state_of(&p.state) == "ACTIVE")
            .count(),
        4
    );
}

#[test]
fn unspecified_is_exact_and_never_base() {
    let d = definition("senju");
    let r = build(&all("senju", ["UNSPECIFIED"; 8]), &[&d]).unwrap();
    assert!(r.pairs.iter().all(|p| state_of(&p.state) == "ACTIVE"));
    assert_eq!(r.full_set.stage.as_ref().unwrap().0, "UNSPECIFIED");
    assert!(build(&all("senju", ["BASE"; 8]), &[&d]).is_err());
}

#[test]
fn unavailable_stages_unknown_references_and_malformed_pairs_are_errors() {
    let d = definition("izanami");
    // An unrecorded stage, an unknown set and a piece in the wrong slot are refused.
    assert!(build(&loadout(&[(0, "izanami", "R2")]), &[&d]).is_err());
    assert!(build(&loadout(&[(0, "radiance", "BASE")]), &[&d]).is_err());
    let mut wrong = loadout(&[(0, "izanami", "BASE")]);
    wrong.necklace = wrong.headband.take();
    assert!(build(&wrong, &[&d]).is_err());
    // A pair bonus that does not name a canonical pair is an error (it would be unreachable).
    let mut bad = definition("izanami");
    bad.pair_bonuses[0].required_slots = [AccessorySlot::Headband, AccessorySlot::Ring];
    let error = build(&loadout(&[(0, "izanami", "BASE")]), &[&bad]).unwrap_err();
    assert!(
        error.0.contains("does not use a canonical accessory pair"),
        "{}",
        error.0
    );
    // A set that mixes a ranked stage with an unranked one has no known order.
    let mut mixed = definition("senju");
    let mut extra = definition("izanami").variants[0].clone();
    extra.stage = Stage("BASE".into());
    mixed.variants.push(extra);
    assert!(build(&all("senju", ["UNSPECIFIED"; 8]), &[&mixed]).is_err());
}

// -- The extracted selectors ----------------------------------------------------------------------

use engine::accessory_build::{check_canonical_pair_bonuses, select_full_bonus, select_pair_bonus};

fn stage(s: &str) -> Stage {
    Stage(s.into())
}
const FORCE: [AccessorySlot; 2] = [AccessorySlot::Headband, AccessorySlot::Necklace];

#[test]
fn select_pair_bonus_follows_the_lowest_piece_and_reports_none_below_every_stage() {
    let d = definition("izanami");
    let pick = |a: &str, b: &str| {
        select_pair_bonus(&d, FORCE, &[stage(a), stage(b)])
            .unwrap()
            .map(|b| b.stage.0.clone())
    };
    assert_eq!(pick("BASE", "BASE").as_deref(), Some("BASE"));
    assert_eq!(pick("R1", "R1").as_deref(), Some("R1"));
    assert_eq!(pick("R1", "BASE").as_deref(), Some("BASE"));
    assert_eq!(pick("BASE", "R1").as_deref(), Some("BASE"));
    // Only the requested pair's bonuses are considered.
    let chakra = select_pair_bonus(
        &d,
        [AccessorySlot::Pendant, AccessorySlot::Amulet],
        &[stage("R1"), stage("R1")],
    )
    .unwrap()
    .unwrap();
    assert_eq!(chakra.category, AttributeFamily::Chakra);
    // Below every recorded stage: no bonus, not an error.
    let mut late = definition("izanami");
    late.pair_bonuses.clear();
    assert!(
        select_pair_bonus(&late, FORCE, &[stage("BASE"), stage("BASE")])
            .unwrap()
            .is_none()
    );
    // Stages outside the set's progression are an error, as they are for the evaluator.
    assert!(select_pair_bonus(&d, FORCE, &[stage("R1"), stage("UNSPECIFIED")]).is_err());
}

#[test]
fn select_pair_bonus_matches_unordered_sets_by_exact_stage_only() {
    let d = definition("senju");
    let both = select_pair_bonus(&d, FORCE, &[stage("UNSPECIFIED"), stage("UNSPECIFIED")]);
    assert_eq!(both.unwrap().unwrap().stage.0, "UNSPECIFIED");
    // A homogeneous pair of another label matches nothing (UNSPECIFIED is never BASE); validating
    // the stage against the set is the selection check's job, not the selector's.
    assert!(
        select_pair_bonus(&d, FORCE, &[stage("BASE"), stage("BASE")])
            .unwrap()
            .is_none()
    );
}

#[test]
fn select_full_bonus_uses_the_lowest_of_eight_and_none_when_absent() {
    let d = definition("izanami");
    let pick = |stages: &[&str]| {
        let stages: Vec<Stage> = stages.iter().map(|s| stage(s)).collect();
        select_full_bonus(&d, &stages)
            .unwrap()
            .map(|b| b.stage.0.clone())
    };
    assert_eq!(pick(&["R1"; 8]).as_deref(), Some("R1"));
    assert_eq!(
        pick(&["R1", "R1", "R1", "R1", "R1", "R1", "R1", "BASE"]).as_deref(),
        Some("BASE")
    );
    // The selector depends on the multiset of stages only, never on their order.
    assert_eq!(
        pick(&["BASE", "R1", "R1", "R1", "R1", "R1", "R1", "R1"]).as_deref(),
        Some("BASE")
    );
    let mut none = definition("izanami");
    none.full_set_bonus = None;
    none.variants[0].full_set_bonus = None;
    assert!(
        select_full_bonus(&none, &vec![stage("R1"); 8])
            .unwrap()
            .is_none()
    );
    // A recorded bonus that does not need eight pieces is an error.
    let mut bad = definition("radiance");
    bad.full_set_bonus.as_mut().unwrap().required_pieces = 6;
    assert!(select_full_bonus(&bad, &vec![stage("BASE"); 8]).is_err());
}

#[test]
fn the_selectors_agree_with_the_evaluator_on_every_stage_assignment_of_a_set() {
    let d = definition("izanami");
    let stages = ["BASE", "R1"];
    for mask in 0..256usize {
        let chosen: Vec<&str> = (0..8).map(|i| stages[(mask >> i) & 1]).collect();
        let entries: Vec<_> = chosen
            .iter()
            .enumerate()
            .map(|(slot, s)| (slot, "izanami", *s))
            .collect();
        let r = build(&loadout(&entries), &[&d]).unwrap();
        for (i, (_, slots)) in ACCESSORY_PAIRS.iter().enumerate() {
            let picked = select_pair_bonus(
                &d,
                *slots,
                &[stage(chosen[2 * i]), stage(chosen[2 * i + 1])],
            )
            .unwrap();
            assert_eq!(
                picked.map(|b| b.stage.0.clone()),
                r.pairs[i].stage.as_ref().map(|s| s.0.clone())
            );
        }
        let all: Vec<Stage> = chosen.iter().map(|s| stage(s)).collect();
        assert_eq!(
            select_full_bonus(&d, &all)
                .unwrap()
                .map(|b| b.stage.0.clone()),
            r.full_set.stage.as_ref().map(|s| s.0.clone())
        );
    }
}

#[test]
fn canonical_pair_bonuses_are_checked_by_the_shared_function() {
    assert!(check_canonical_pair_bonuses(&definition("guren")).is_ok());
    let mut bad = definition("guren");
    bad.pair_bonuses[1].required_slots = [AccessorySlot::Pendant, AccessorySlot::Ring];
    let error = check_canonical_pair_bonuses(&bad).unwrap_err();
    assert!(error.0.contains("accessory_set:guren"), "{}", error.0);
}

// -- Exhaustive digest over the real pack ---------------------------------------------------------

const CELLS: [(&str, &str); 5] = [
    ("guren", "BASE"),
    ("izanami", "BASE"),
    ("izanami", "R1"),
    ("radiance", "BASE"),
    ("senju", "UNSPECIFIED"),
];

struct Fnv(u64);
impl Fnv {
    fn bytes(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 ^= u64::from(*b);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    fn text(&mut self, text: &str) {
        self.bytes(text.as_bytes());
        self.bytes(&[0xff]);
    }
    fn number(&mut self, value: f64) {
        self.bytes(&value.to_bits().to_le_bytes());
    }
}
fn feed_state(h: &mut Fnv, state: &BonusState) {
    match state {
        BonusState::Active => h.text("ACTIVE"),
        BonusState::MissingPieces { missing } => {
            h.text("MISSING");
            for m in missing {
                h.text(&format!("{m:?}"));
            }
        }
        BonusState::DifferentSets { sets } => {
            h.text("DIFFERENT");
            for s in sets {
                h.text(&s.0);
            }
        }
        BonusState::NoBonusRecorded => h.text("NO_BONUS"),
    }
}
fn feed_result(h: &mut Fnv, r: &engine::accessory_build::AccessoryBuildResult) {
    for p in &r.pairs {
        feed_state(h, &p.state);
        h.text(&p.set_id.as_ref().map_or("-".into(), |s| s.0.clone()));
        h.text(&p.stage.as_ref().map_or("-".into(), |s| s.0.clone()));
        if let Some(b) = &p.bonus {
            for e in &b.effects {
                h.text(&e.id.0);
            }
        }
    }
    feed_state(h, &r.full_set.state);
    h.text(
        &r.full_set
            .set_id
            .as_ref()
            .map_or("-".into(), |s| s.0.clone()),
    );
    h.text(
        &r.full_set
            .stage
            .as_ref()
            .map_or("-".into(), |s| s.0.clone()),
    );
    if let Some(b) = &r.full_set.bonus {
        for e in &b.effects {
            h.text(&e.id.0);
        }
    }
    for s in &r.summary {
        h.text(&s.stat_id.0);
        h.text(&format!("{:?}", s.operation));
        h.number(s.value);
    }
    h.bytes(&(r.ledger.len() as u64).to_le_bytes());
    for c in &r.ledger {
        h.text(&c.source.set_id.0);
        h.text(&c.source.stage.0);
        h.text(
            &c.source
                .piece_id
                .as_ref()
                .map_or("-".into(), |p| p.0.clone()),
        );
        h.text(&format!("{:?}", c.source.pair));
        h.text(&c.entry.stat_id.0);
        h.number(c.entry.value);
    }
    h.bytes(&(r.conditional_effects.len() as u64).to_le_bytes());
}
/// Digest of the evaluator's answer over every `stride`-th loadout of the pack's 5^8 (index in
/// base 5, headband most significant).
fn digest(stride: usize) -> (u64, usize) {
    let defs = real();
    let refs: Vec<&AccessorySetDefinition> = defs.iter().collect();
    let stats = stats();
    let mut h = Fnv(0xcbf2_9ce4_8422_2325);
    let mut evaluated = 0;
    let total = CELLS.len().pow(8);
    for index in (0..total).step_by(stride) {
        let mut rest = index;
        let mut chosen = [0usize; 8];
        for slot in (0..8).rev() {
            chosen[slot] = rest % CELLS.len();
            rest /= CELLS.len();
        }
        let entries: Vec<_> = chosen
            .iter()
            .enumerate()
            .map(|(slot, c)| (slot, CELLS[*c].0, CELLS[*c].1))
            .collect();
        let r = evaluate_accessory_build(&loadout(&entries), &refs, &stats).unwrap();
        h.bytes(&(index as u64).to_le_bytes());
        feed_result(&mut h, &r);
        evaluated += 1;
    }
    (h.0, evaluated)
}

/// Recorded from the evaluator before the selectors were extracted (stride 61: 6,404 loadouts).
const SAMPLE_DIGEST: u64 = 0xe390_4e35_cc1e_d9e4;
/// Recorded from the evaluator before the selectors were extracted (all 390,625 loadouts).
const FULL_DIGEST: u64 = 0xc246_deac_0164_a8b7;

#[test]
fn a_sample_of_the_pack_loadouts_keeps_the_recorded_digest() {
    let (digest, n) = digest(61);
    assert_eq!(n, 6404);
    assert_eq!(digest, SAMPLE_DIGEST, "recorded value: {digest:#018x}");
}

/// The exhaustive characterization (release recommended: `cargo test --release -p engine --test
/// accessory_selectors -- --ignored`).
#[test]
#[ignore = "exhaustive: 390,625 canonical evaluations; run in release"]
fn every_pack_loadout_keeps_the_recorded_digest() {
    let (digest, n) = digest(1);
    assert_eq!(n, 390_625);
    assert_eq!(digest, FULL_DIGEST, "recorded value: {digest:#018x}");
}
