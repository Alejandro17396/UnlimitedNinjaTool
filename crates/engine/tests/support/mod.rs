//! Shared fixtures of the Equipment Generator test suites (differential, state aggregation, scale).
//! Everything here builds definitions in memory: nothing touches the catalogue pack.
#![allow(dead_code)]
use domain::*;
use engine::equipment_build::evaluate_equipment_build_for;
use engine::equipment_generator::*;
use engine::equipment_pool::catalogue_pool;
use engine::semantic_filter::{Comparator, Criterion, MatchMode};
use serde_json::{Value, json};

pub const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";
pub const FLAT: &str = "ADD_FLAT|ADDITIVE";
pub const SLOT_NAMES: [&str; 6] = ["WEAPON", "ARMOR", "HEADBAND", "CLOAK", "BOOTS", "BELT"];

pub fn stats() -> StatCatalogue {
    serde_json::from_str(include_str!("../../../../data/reference/stats.json")).unwrap()
}
pub fn crit(stat: &str, kind: Option<&str>, comparator: Comparator, value: f64) -> Criterion {
    Criterion {
        stat_id: stat.into(),
        kind: kind.map(str::to_owned),
        comparator,
        value,
    }
}
pub fn query(match_mode: MatchMode, criteria: Vec<Criterion>) -> GeneratorQuery {
    GeneratorQuery {
        match_mode,
        criteria,
        compositions: vec![],
    }
}
pub fn with_compositions(mut q: GeneratorQuery, compositions: &[&[usize]]) -> GeneratorQuery {
    q.compositions = compositions.iter().map(|c| c.to_vec()).collect();
    q
}
pub fn real_definitions() -> Vec<EquipmentSetDefinition> {
    ["yin_yang", "izanami", "iron_will"]
        .iter()
        .map(|name| {
            let path = format!(
                "{}/../../data/examples/equipment/{name}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
        })
        .collect()
}

/// A bonus recorded at one threshold and stage.
#[derive(Clone)]
pub struct BonusSpec {
    pub threshold: usize,
    pub stage: usize,
    /// (stat, operation, value)
    pub actions: Vec<(String, String, f64)>,
    /// Effects that must never count in the standalone context (a triggered one).
    pub triggered: bool,
}
/// (slot index, weapon index, stage index, salt) -> the piece's one stat and value.
pub type PieceFn = fn(usize, usize, usize, u64) -> Option<(&'static str, f64)>;
/// A set described by numbers: its stages (the first is the progression source), the weapons it
/// has, the non-weapon slots it covers, piece stats per (slot, weapon, stage) and its bonuses.
#[derive(Clone)]
pub struct SetSpec {
    pub id: String,
    pub stages: Vec<String>,
    pub source: usize,
    pub weapons: usize,
    /// Non-weapon slots present (indices 1..=5 of `SLOT_NAMES`).
    pub slots: Vec<usize>,
    /// (slot index, weapon index, stage index) -> (stat, value); `None`: the stage has no stats
    /// for that piece (the catalogue pool then leaves that candidate out).
    pub piece: PieceFn,
    pub salt: u64,
    pub bonuses: Vec<BonusSpec>,
}
const WEAPON_KINDS: [&str; 3] = ["KUNAI", "SHURIKEN", "SCROLL"];
fn piece_id(set: &str, slot: usize, weapon: usize) -> String {
    if slot == 0 {
        format!("equipment_piece:{set}_weapon{weapon}")
    } else {
        format!("equipment_piece:{set}_{}", SLOT_NAMES[slot].to_lowercase())
    }
}
impl SetSpec {
    pub fn build(&self) -> EquipmentSetDefinition {
        let piece_slots: Vec<(usize, usize)> = (0..self.weapons)
            .map(|w| (0, w))
            .chain(self.slots.iter().map(|s| (*s, 0)))
            .collect();
        let stats_at =
            |slot: usize, weapon: usize, stage: usize| (self.piece)(slot, weapon, stage, self.salt);
        let pieces: Vec<Value> = piece_slots
            .iter()
            .map(|(slot, weapon)| {
                let mut piece = json!({
                    "id": piece_id(&self.id, *slot, *weapon),
                    "slot": SLOT_NAMES[*slot],
                    "stats": stats_at(*slot, *weapon, self.source)
                        .map(|(stat, value)| vec![json!({"stat_id": stat, "value": value})])
                        .unwrap_or_default()
                });
                if *slot == 0 {
                    piece["weapon_kind"] = json!(WEAPON_KINDS[*weapon % 3]);
                }
                piece
            })
            .collect();
        let bonus_json = |stage: usize| -> Vec<Value> {
            self.bonuses
                .iter()
                .filter(|b| b.stage == stage)
                .map(|b| {
                    let effects = vec![json!({
                        "id": format!("effect:{}:{}:{}", self.id, b.threshold, stage),
                        "trigger": if b.triggered { "ON_SKILL" } else { "ALWAYS" },
                        "resolution_timing": "IMMEDIATE",
                        "lifetime": {"type": "WHILE_SOURCE_ACTIVE"},
                        "target": {"side": "SELF", "selection": "ALL"},
                        "conditions": [],
                        "actions": b.actions.iter().map(|(stat, op, value)| json!({
                            "type": "MODIFY_STAT", "stat_id": stat, "operation": op,
                            "value": value, "stacking_rule": "ADDITIVE"
                        })).collect::<Vec<_>>(),
                        "calculation_support": "FULL"
                    })];
                    json!({"required_pieces": b.threshold, "stage": self.stages[stage], "effects": effects})
                })
                .collect()
        };
        let variants: Vec<Value> = (0..self.stages.len())
            .filter(|i| *i != self.source)
            .map(|stage| {
                json!({
                    "stage": self.stages[stage],
                    "piece_stats": piece_slots.iter().filter_map(|(slot, weapon)| {
                        stats_at(*slot, *weapon, stage).map(|(stat, value)| json!({
                            "piece_id": piece_id(&self.id, *slot, *weapon),
                            "stats": [{"stat_id": stat, "value": value}]
                        }))
                    }).collect::<Vec<_>>(),
                    "set_bonuses": bonus_json(stage)
                })
            })
            .collect();
        serde_json::from_value(json!({
            "schema_version": "0.4", "id": format!("equipment_set:{}", self.id),
            "name": self.id.to_uppercase(),
            "progression_stage_of_source": self.stages[self.source],
            "pieces": pieces, "set_bonuses": bonus_json(self.source), "variants": variants
        }))
        .unwrap()
    }
}
pub fn action(stat: &str, op: &str, value: f64) -> (String, String, f64) {
    (stat.to_string(), op.to_string(), value)
}
pub const PCT: &str = "ADD_PERCENT_POINTS";
pub const ADD: &str = "ADD_FLAT";
pub fn bonus_at(threshold: usize, stage: usize, actions: Vec<(String, String, f64)>) -> BonusSpec {
    BonusSpec {
        threshold,
        stage,
        actions,
        triggered: false,
    }
}
/// One piece stat per slot, the value rising with the stage; ties between weapons on purpose.
pub fn plain_piece(
    slot: usize,
    weapon: usize,
    stage: usize,
    salt: u64,
) -> Option<(&'static str, f64)> {
    let stat = [
        "stat:physical_attack",
        "stat:physical_defense",
        "stat:physical_defense",
        "stat:strategy_defense",
        "stat:speed",
        "stat:power",
    ][slot];
    let base = 100.0 + (salt % 7) as f64 * 10.0 + slot as f64 * 5.0;
    // weapon 1 ties with weapon 0; weapon 2 is different
    let weapon_bump = if weapon == 2 { 7.0 } else { 0.0 };
    Some((stat, base + stage as f64 * 25.0 + weapon_bump))
}

/// Every selection the definitions can form, as the catalogue pool does.
pub fn pool_of(definitions: &[EquipmentSetDefinition]) -> Vec<EquipmentSelection> {
    let refs: Vec<&EquipmentSetDefinition> = definitions.iter().collect();
    catalogue_pool(&refs).unwrap()
}
pub fn refs_of(definitions: &[EquipmentSetDefinition]) -> Vec<&EquipmentSetDefinition> {
    definitions.iter().collect()
}

/// Tiny deterministic generator (xorshift64*): the same seed always gives the same corpus.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// The canonical evaluator's own verdict for a loadout, for totals checks.
pub fn canonical_ok(
    loadout: &ManualEquipmentLoadout,
    refs: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
) -> bool {
    evaluate_equipment_build_for(loadout, refs, stats, None).is_ok()
}

// -- The four synthetic sets of the M8 suite (A, B, C, D), shared --------------------------------
pub fn effect(id: &str, target: Value, trigger: &str, actions: &[(&str, &str, f64)]) -> Value {
    json!({
        "id": id, "trigger": trigger, "resolution_timing": "IMMEDIATE",
        "lifetime": {"type": "WHILE_SOURCE_ACTIVE"}, "target": target, "conditions": [],
        "actions": actions.iter().map(|(stat, operation, value)| json!({
            "type": "MODIFY_STAT", "stat_id": stat, "operation": operation, "value": value,
            "stacking_rule": "ADDITIVE"
        })).collect::<Vec<_>>(),
        "calculation_support": "FULL"
    })
}
pub fn own(id: &str, actions: &[(&str, &str, f64)]) -> Value {
    effect(
        id,
        json!({"side": "SELF", "selection": "ALL"}),
        "ALWAYS",
        actions,
    )
}
pub fn bonus(threshold: usize, stage: &str, effects: Vec<Value>) -> Value {
    json!({"required_pieces": threshold, "stage": stage, "effects": effects})
}
pub fn pieces(set: &str, stat: &str, value: f64) -> Vec<Value> {
    SLOT_NAMES
        .iter()
        .map(|slot| {
            let mut piece = json!({
                "id": format!("equipment_piece:{set}_{}", slot.to_lowercase()),
                "slot": slot,
                "stats": [{"stat_id": stat, "value": value}]
            });
            if *slot == "WEAPON" {
                piece["weapon_kind"] = json!("KUNAI");
            }
            piece
        })
        .collect()
}
pub fn definition(
    set: &str,
    source_stage: &str,
    stat: &str,
    value: f64,
    bonuses: Vec<Value>,
    variants: Vec<Value>,
) -> EquipmentSetDefinition {
    serde_json::from_value(json!({
        "schema_version": "0.4", "id": format!("equipment_set:{set}"), "name": set.to_uppercase(),
        "progression_stage_of_source": source_stage,
        "pieces": pieces(set, stat, value),
        "set_bonuses": bonuses, "variants": variants
    }))
    .unwrap()
}
pub fn variant(set: &str, stage: &str, stat: &str, value: f64, bonuses: Vec<Value>) -> Value {
    json!({
        "stage": stage,
        "piece_stats": SLOT_NAMES.iter().map(|slot| json!({
            "piece_id": format!("equipment_piece:{set}_{}", slot.to_lowercase()),
            "stats": [{"stat_id": stat, "value": value}]
        })).collect::<Vec<_>>(),
        "set_bonuses": bonuses
    })
}

/// Four small sets built to exercise the rules, not to look like the catalogue:
/// * A: BASE and R1; attack% at 2/4/6 and a flat HP at 4.
/// * B: attack% and control resistance at 2, percentage HP at 4 next to two effects that must never
///   count (a triggered one and one aimed at a role), attack% at 6.
/// * C: attack% at 2/4/6.
/// * D: the biggest pieces, a NEGATIVE attack% at 2, a FLAT physical attack at 4 (the same kind
///   the piece stats use) and control resistance at 6.
pub fn synthetic() -> Vec<EquipmentSetDefinition> {
    let attack = "stat:attack";
    let hp = "stat:hp";
    let pct = "ADD_PERCENT_POINTS";
    let a = definition(
        "a",
        "BASE",
        "stat:physical_attack",
        100.0,
        vec![
            bonus(2, "BASE", vec![own("a2", &[(attack, pct, 10.0)])]),
            bonus(
                4,
                "BASE",
                vec![own("a4", &[(attack, pct, 5.0), (hp, "ADD_FLAT", 1000.0)])],
            ),
            bonus(6, "BASE", vec![own("a6", &[(attack, pct, 15.0)])]),
        ],
        vec![variant(
            "a",
            "R1",
            "stat:physical_attack",
            130.0,
            vec![
                bonus(2, "R1", vec![own("a2r", &[(attack, pct, 12.0)])]),
                bonus(
                    4,
                    "R1",
                    vec![own("a4r", &[(attack, pct, 6.0), (hp, "ADD_FLAT", 1200.0)])],
                ),
                bonus(6, "R1", vec![own("a6r", &[(attack, pct, 20.0)])]),
            ],
        )],
    );
    let b = definition(
        "b",
        "BASE",
        "stat:physical_attack",
        90.0,
        vec![
            bonus(
                2,
                "BASE",
                vec![own(
                    "b2",
                    &[(attack, pct, 8.0), ("stat:control_resistance", pct, 10.0)],
                )],
            ),
            bonus(
                4,
                "BASE",
                vec![
                    own("b4", &[(hp, pct, 5.0)]),
                    effect(
                        "b4:skill",
                        json!({"side": "SELF", "selection": "ALL"}),
                        "ON_SKILL",
                        &[(attack, pct, 99.0)],
                    ),
                    effect(
                        "b4:role",
                        json!({"side": "SELF", "selection": "ALL", "roles": ["SUPPORT"]}),
                        "ALWAYS",
                        &[(attack, pct, 99.0)],
                    ),
                ],
            ),
            bonus(6, "BASE", vec![own("b6", &[(attack, pct, 25.0)])]),
        ],
        vec![],
    );
    let c = definition(
        "c",
        "BASE",
        "stat:physical_attack",
        110.0,
        vec![
            bonus(2, "BASE", vec![own("c2", &[(attack, pct, 7.0)])]),
            bonus(4, "BASE", vec![own("c4", &[(attack, pct, 3.0)])]),
            bonus(6, "BASE", vec![own("c6", &[(attack, pct, 30.0)])]),
        ],
        vec![],
    );
    let d = definition(
        "d",
        "BASE",
        "stat:physical_attack",
        200.0,
        vec![
            bonus(2, "BASE", vec![own("d2", &[(attack, pct, -5.0)])]),
            bonus(
                4,
                "BASE",
                vec![own("d4", &[("stat:physical_attack", "ADD_FLAT", 5000.0)])],
            ),
            bonus(
                6,
                "BASE",
                vec![own("d6", &[("stat:control_resistance", pct, 40.0)])],
            ),
        ],
        vec![],
    );
    vec![a, b, c, d]
}
pub fn six_bonus_set(set: &str, attack: f64, hp: f64) -> EquipmentSetDefinition {
    definition(
        set,
        "BASE",
        "stat:physical_attack",
        100.0,
        vec![bonus(
            6,
            "BASE",
            vec![own(
                &format!("{set}6"),
                &[
                    ("stat:attack", "ADD_PERCENT_POINTS", attack),
                    ("stat:hp", "ADD_PERCENT_POINTS", hp),
                ],
            )],
        )],
        vec![],
    )
}
