//! Shared fixtures of the Accessory Generator test suites (behavior, differential, state
//! aggregation, scale). Everything here builds definitions in memory: nothing touches the pack.
#![allow(dead_code)]
use domain::*;
use engine::accessory_generator::*;
use engine::accessory_generator_reference::{ReferenceEvaluations, ReferenceSolver};
use engine::accessory_pool::catalogue_pool;
use engine::equipment_generator::{GeneratorError, VariantsSummary};
use engine::semantic_filter::{Comparator, Criterion, MatchMode};
use serde_json::{Value, json};

pub const PERCENT: &str = "ADD_PERCENT_POINTS|ADDITIVE";
pub const FLAT: &str = "ADD_FLAT|ADDITIVE";
pub const SLOT_NAMES: [&str; 8] = [
    "HEADBAND", "NECKLACE", "PENDANT", "AMULET", "BANGLE", "BRACELET", "GLOVES", "RING",
];
pub const FAMILIES: [&str; 4] = ["FORCE", "CHAKRA", "AGILITY", "POWER"];
pub const ATTRIBUTES: [&str; 4] = ["stat:force", "stat:chakra", "stat:agility", "stat:power"];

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
pub fn query(match_mode: MatchMode, criteria: Vec<Criterion>) -> AccessoryGeneratorQuery {
    AccessoryGeneratorQuery {
        match_mode,
        criteria,
        source: ContributionSource::SetBonuses,
        relevance: Relevance::AnyValid,
    }
}
pub fn total(mut q: AccessoryGeneratorQuery) -> AccessoryGeneratorQuery {
    q.source = ContributionSource::TotalAccessory;
    q
}
pub fn every_set(mut q: AccessoryGeneratorQuery) -> AccessoryGeneratorQuery {
    q.relevance = Relevance::EverySetContributes;
    q
}
pub fn real_definitions() -> Vec<AccessorySetDefinition> {
    ["guren", "izanami", "radiance", "senju"]
        .iter()
        .map(|name| {
            let path = format!(
                "{}/../../data/examples/accessories/{name}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
        })
        .collect()
}
pub fn refs_of(definitions: &[AccessorySetDefinition]) -> Vec<&AccessorySetDefinition> {
    definitions.iter().collect()
}
pub fn pool_of(definitions: &[AccessorySetDefinition]) -> Vec<AccessorySelection> {
    let refs: Vec<&AccessorySetDefinition> = definitions.iter().collect();
    catalogue_pool(&refs).unwrap()
}
/// The slot index (0..8) of a selection of the real pack.
pub fn slot_of(selection: &AccessorySelection) -> usize {
    let id = &selection.piece_id.0;
    SLOT_NAMES
        .iter()
        .position(|s| id.contains(&format!("_{}", s.to_lowercase())))
        .unwrap()
}

pub type Actions = Vec<(String, String, f64)>;
pub fn action(stat: &str, op: &str, value: f64) -> (String, String, f64) {
    (stat.to_string(), op.to_string(), value)
}
pub const PCT: &str = "ADD_PERCENT_POINTS";
pub const ADD: &str = "ADD_FLAT";

/// A pair bonus recorded at one stage.
#[derive(Clone)]
pub struct PairSpec {
    pub family: usize,
    pub stage: usize,
    pub actions: Actions,
    /// The whole bonus is triggered: it never counts in the standalone context.
    pub triggered: bool,
    /// A second, triggered effect in the same bonus: it never counts either.
    pub on_skill: Actions,
}
/// The full-set bonus recorded at one stage.
#[derive(Clone)]
pub struct FullSpec {
    pub stage: usize,
    pub actions: Actions,
}
/// (slot, stage index, salt) -> the piece's stats; `None`: the stage has no stats for that piece
/// (the catalogue pool then leaves that candidate out).
pub type PieceFn = fn(usize, usize, u64) -> Option<Vec<(&'static str, f64)>>;
/// A set described by numbers.
#[derive(Clone)]
pub struct AccSpec {
    pub id: String,
    /// The first is the progression source.
    pub stages: Vec<String>,
    pub piece: PieceFn,
    pub salt: u64,
    /// Slots that get a SECOND piece (id suffixed `_b`) with its own stats.
    pub second_pieces: Vec<usize>,
    pub pairs: Vec<PairSpec>,
    pub fulls: Vec<FullSpec>,
}
fn piece_id(set: &str, slot: usize, second: bool) -> String {
    format!(
        "accessory_piece:{set}_{}{}",
        SLOT_NAMES[slot].to_lowercase(),
        if second { "_b" } else { "" }
    )
}
fn stats_json(stats: &[(&'static str, f64)]) -> Vec<Value> {
    stats
        .iter()
        .map(|(stat, value)| json!({"stat_id": stat, "value": value}))
        .collect()
}
impl AccSpec {
    fn effects(
        &self,
        kind: &str,
        stage: usize,
        actions: &Actions,
        triggered: bool,
        on_skill: &Actions,
    ) -> Vec<Value> {
        let effect = |suffix: &str, trigger: &str, actions: &Actions| {
            json!({
                "id": format!("effect:{}:{kind}:{stage}{suffix}", self.id),
                "trigger": trigger,
                "resolution_timing": "IMMEDIATE",
                "lifetime": {"type": "WHILE_SOURCE_ACTIVE"},
                "target": {"side": "SELF", "selection": "ALL"},
                "conditions": [],
                "actions": actions.iter().map(|(stat, op, value)| json!({
                    "type": "MODIFY_STAT", "stat_id": stat, "operation": op,
                    "value": value, "stacking_rule": "ADDITIVE"
                })).collect::<Vec<_>>(),
                "calculation_support": "FULL"
            })
        };
        let mut effects = vec![effect(
            "",
            if triggered { "ON_SKILL" } else { "ALWAYS" },
            actions,
        )];
        if !on_skill.is_empty() {
            effects.push(effect("-skill", "ON_SKILL", on_skill));
        }
        effects
    }
    fn pair_json(&self, stage: usize) -> Vec<Value> {
        self.pairs
            .iter()
            .filter(|p| p.stage == stage)
            .map(|p| {
                json!({
                    "category": FAMILIES[p.family],
                    "required_slots": [SLOT_NAMES[2 * p.family], SLOT_NAMES[2 * p.family + 1]],
                    "stage": self.stages[stage],
                    "effects": self.effects(&format!("pair{}", p.family), stage, &p.actions, p.triggered, &p.on_skill)
                })
            })
            .collect()
    }
    fn full_json(&self, stage: usize) -> Value {
        self.fulls
            .iter()
            .find(|f| f.stage == stage)
            .map(|f| {
                json!({
                    "required_pieces": 8, "stage": self.stages[stage],
                    "effects": self.effects("full", stage, &f.actions, false, &vec![])
                })
            })
            .unwrap_or(Value::Null)
    }
    pub fn build(&self) -> AccessorySetDefinition {
        let source = 0;
        let mut piece_slots: Vec<(usize, bool)> = (0..8).map(|s| (s, false)).collect();
        piece_slots.extend(self.second_pieces.iter().map(|s| (*s, true)));
        let salt = |second: bool| if second { self.salt + 1000 } else { self.salt };
        let pieces: Vec<Value> = piece_slots
            .iter()
            .map(|(slot, second)| {
                json!({
                    "id": piece_id(&self.id, *slot, *second),
                    "name": format!("{} {}", self.id, SLOT_NAMES[*slot]),
                    "slot": SLOT_NAMES[*slot],
                    "attribute_family": FAMILIES[*slot / 2],
                    "stats": (self.piece)(*slot, source, salt(*second))
                        .map(|s| stats_json(&s)).unwrap_or_default()
                })
            })
            .collect();
        let variants: Vec<Value> = (1..self.stages.len())
            .map(|stage| {
                json!({
                    "stage": self.stages[stage],
                    "piece_stats": piece_slots.iter().filter_map(|(slot, second)| {
                        (self.piece)(*slot, stage, salt(*second)).map(|s| json!({
                            "piece_id": piece_id(&self.id, *slot, *second),
                            "stats": stats_json(&s)
                        }))
                    }).collect::<Vec<_>>(),
                    "pair_bonuses": self.pair_json(stage),
                    "full_set_bonus": self.full_json(stage)
                })
            })
            .collect();
        serde_json::from_value(json!({
            "schema_version": "0.4", "id": format!("accessory_set:{}", self.id),
            "name": self.id.to_uppercase(),
            "progression_stage_of_source": self.stages[source],
            "pieces": pieces, "pair_bonuses": self.pair_json(source),
            "full_set_bonus": self.full_json(source), "variants": variants
        }))
        .unwrap()
    }
}
/// One stat per slot: the attribute of its family, the value rising with the stage.
pub fn family_piece(slot: usize, stage: usize, salt: u64) -> Option<Vec<(&'static str, f64)>> {
    Some(vec![(
        ATTRIBUTES[slot / 2],
        1000.0 + (salt % 7) as f64 * 100.0 + slot as f64 * 10.0 + stage as f64 * 250.0,
    )])
}
/// Pair bonus of `family` at `stage`.
pub fn pair_at(family: usize, stage: usize, actions: Vec<(String, String, f64)>) -> PairSpec {
    PairSpec {
        family,
        stage,
        actions,
        triggered: false,
        on_skill: vec![],
    }
}
pub fn full_at(stage: usize, actions: Vec<(String, String, f64)>) -> FullSpec {
    FullSpec { stage, actions }
}
pub fn set(id: &str, stages: &[&str], salt: u64) -> AccSpec {
    AccSpec {
        id: id.into(),
        stages: stages.iter().map(|s| s.to_string()).collect(),
        piece: family_piece,
        salt,
        second_pieces: vec![],
        pairs: vec![],
        fulls: vec![],
    }
}

// -- Synthetic sets ------------------------------------------------------------------------------

/// Pieces without stats at some (slot, stage): the catalogue pool leaves those candidates out.
pub fn sparse_piece(slot: usize, stage: usize, salt: u64) -> Option<Vec<(&'static str, f64)>> {
    if (slot + stage + salt as usize) % 5 == 4 {
        None
    } else {
        family_piece(slot, stage, salt)
    }
}
/// The hybrid fixture's pieces: Agility on the Bangle and the Bracelet (68,500 each), the
/// attribute of the family elsewhere.
pub fn hybrid_piece(slot: usize, stage: usize, salt: u64) -> Option<Vec<(&'static str, f64)>> {
    match slot {
        4 | 5 => Some(vec![("stat:agility", 68_500.0 + 1000.0 * stage as f64)]),
        _ => family_piece(slot, stage, salt),
    }
}
/// Agility on the pieces, in two pair bonuses and in the full set (and Power in a pair bonus and
/// on its pieces): the stat is fed by all three sources. Not in the pack.
pub fn hybrid() -> AccSpec {
    let mut s = set("hyb", &["BASE"], 0);
    s.piece = hybrid_piece;
    s.pairs = vec![
        pair_at(1, 0, vec![action("stat:agility", ADD, 30_000.0)]),
        pair_at(
            2,
            0,
            vec![
                action("stat:agility", ADD, 30_000.0),
                action("stat:attack", PCT, 5.0),
            ],
        ),
        pair_at(0, 0, vec![action("stat:hp", PCT, 10.0)]),
        pair_at(3, 0, vec![action("stat:power", ADD, 5_000.0)]),
    ];
    s.fulls = vec![full_at(0, vec![action("stat:agility", ADD, 27_000.0)])];
    s
}
/// Three stages; the Force pair is recorded at BASE and R2 only, Power at BASE only, the full set
/// at R1 and R2 only.
pub fn alpha() -> AccSpec {
    let mut s = set("alpha", &["BASE", "R1", "R2"], 1);
    s.pairs = vec![
        pair_at(
            0,
            0,
            vec![
                action("stat:attack", PCT, 10.0),
                action("stat:hp", PCT, 5.0),
            ],
        ),
        pair_at(
            0,
            2,
            vec![
                action("stat:attack", PCT, 25.0),
                action("stat:hp", PCT, 5.0),
            ],
        ),
        pair_at(1, 0, vec![action("stat:attack", PCT, 12.0)]),
        pair_at(1, 1, vec![action("stat:attack", PCT, 18.0)]),
        pair_at(
            1,
            2,
            vec![
                action("stat:attack", PCT, 24.0),
                action("stat:agility", ADD, 500.0),
            ],
        ),
        pair_at(2, 0, vec![action("stat:agility", ADD, 3000.0)]),
        pair_at(2, 1, vec![action("stat:agility", ADD, 3300.0)]),
        pair_at(2, 2, vec![action("stat:agility", ADD, 3600.0)]),
        pair_at(3, 0, vec![action("stat:hp", PCT, 20.0)]),
    ];
    s.fulls = vec![
        full_at(
            1,
            vec![
                action("stat:attack", PCT, 7.0),
                action("stat:agility", ADD, 1000.0),
            ],
        ),
        full_at(2, vec![action("stat:attack", PCT, 9.0)]),
    ];
    s
}
/// A negative bonus, a second Pendant piece, full sets at both stages.
pub fn beta() -> AccSpec {
    let mut s = set("beta", &["BASE", "R1"], 2);
    s.second_pieces = vec![2];
    for stage in 0..2 {
        let bump = stage as f64 * 2.0;
        s.pairs.push(pair_at(
            0,
            stage,
            vec![
                action("stat:attack", PCT, -5.0 + bump),
                action("stat:hp", PCT, 8.0),
            ],
        ));
        s.pairs.push(pair_at(
            1,
            stage,
            vec![action("stat:attack", PCT, 20.0 + bump)],
        ));
        s.pairs.push(pair_at(
            2,
            stage,
            vec![
                action("stat:attack", PCT, 20.0),
                action("stat:agility", ADD, 2000.0 + 100.0 * stage as f64),
            ],
        ));
        s.pairs.push(pair_at(
            3,
            stage,
            vec![
                action("stat:agility", ADD, 1500.0),
                action("stat:attack", PCT, -3.0),
            ],
        ));
        s.fulls.push(full_at(
            stage,
            vec![action("stat:attack", PCT, 4.0 + 2.0 * stage as f64)],
        ));
    }
    s
}
/// A single stage outside the BASE/Rn family, no full set.
pub fn gamma() -> AccSpec {
    let mut s = set("gamma", &["UNSPECIFIED"], 3);
    s.pairs = vec![
        pair_at(0, 0, vec![action("stat:attack", PCT, 15.0)]),
        pair_at(1, 0, vec![action("stat:hp", PCT, 15.0)]),
        pair_at(2, 0, vec![action("stat:attack", PCT, 15.0)]),
        pair_at(3, 0, vec![action("stat:hp", PCT, 15.0)]),
    ];
    s
}
/// Pair bonuses recorded at R1 only (BASE pieces have no bonus), the full set at BASE only, and a
/// piece without stats at R1.
pub fn delta() -> AccSpec {
    fn piece(slot: usize, stage: usize, salt: u64) -> Option<Vec<(&'static str, f64)>> {
        if slot == 3 && stage == 1 {
            None
        } else {
            family_piece(slot, stage, salt)
        }
    }
    let mut s = set("delta", &["BASE", "R1"], 4);
    s.piece = piece;
    s.pairs = (0..4)
        .map(|f| pair_at(f, 1, vec![action("stat:attack", PCT, 11.0 + f as f64)]))
        .collect();
    s.fulls = vec![full_at(0, vec![action("stat:hp", PCT, 6.0)])];
    s
}
/// BASE only, no full set, and a triggered effect that must never count.
pub fn epsilon() -> AccSpec {
    let mut s = set("epsilon", &["BASE"], 5);
    s.pairs = (0..4)
        .map(|f| pair_at(f, 0, vec![action("stat:hp", PCT, 9.0 + f as f64)]))
        .collect();
    s.pairs[0].on_skill = vec![action("stat:attack", PCT, 99.0)];
    s
}
pub fn synthetic_defs() -> Vec<AccessorySetDefinition> {
    [alpha(), beta(), gamma(), delta(), epsilon()]
        .iter()
        .map(AccSpec::build)
        .collect()
}

/// `k` sets: a third with one stage (BASE), a third with two (BASE, R1), a third with three (BASE,
/// R1, R2). Every pair is recorded at every stage with two or three static effects drawn from
/// attack, hp, control resistance and damage rate (percent) and, on some pairs, agility (flat, like
/// the pieces of the Agility pair); every set has a full-set bonus at every stage that adds attack,
/// agility and a stat only full sets feed (final damage reduction). Not part of the pack.
pub fn scale_sets(k: usize) -> Vec<AccessorySetDefinition> {
    const PERCENT_STATS: [&str; 4] = [
        "stat:attack",
        "stat:hp",
        "stat:control_resistance",
        "stat:damage_rate",
    ];
    (0..k)
        .map(|i| {
            let stages: &[&str] = match i % 3 {
                0 => &["BASE"],
                1 => &["BASE", "R1"],
                _ => &["BASE", "R1", "R2"],
            };
            let mut s = set(&format!("set{i:03}"), stages, i as u64);
            for stage in 0..stages.len() {
                for family in 0..4 {
                    let value = |extra: usize| {
                        5.0 + ((i * 7 + family * 13 + stage * 5 + extra * 3) % 30) as f64
                    };
                    let mut actions = vec![
                        action(PERCENT_STATS[(i + family) % 4], PCT, value(0)),
                        action(PERCENT_STATS[(i + family + 1 + stage) % 4], PCT, value(1)),
                    ];
                    if (i + family) % 3 == 0 {
                        actions.push(action("stat:agility", ADD, 1000.0 * value(2)));
                    }
                    s.pairs.push(pair_at(family, stage, actions));
                }
                s.fulls.push(full_at(
                    stage,
                    vec![
                        action("stat:attack", PCT, 3.0 + (i % 5) as f64 + stage as f64),
                        action("stat:agility", ADD, 2000.0 + 100.0 * stage as f64),
                        action("stat:final_damage_reduction", PCT, 4.0 + (i % 4) as f64),
                    ],
                ));
            }
            s.build()
        })
        .collect()
}

/// A small random catalogue, pool and query: the same seed always gives the same case.
pub fn random_case(
    seed: u64,
) -> (
    Vec<AccessorySetDefinition>,
    Vec<AccessorySelection>,
    AccessoryGeneratorQuery,
) {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..4 {
        rng.next();
    }
    let stage_lists: [&[&str]; 4] = [
        &["BASE"],
        &["BASE", "R1"],
        &["BASE", "R1", "R2"],
        &["UNSPECIFIED"],
    ];
    let pieces: [PieceFn; 3] = [family_piece, sparse_piece, hybrid_piece];
    let stats_list: [(&str, &str, bool); 5] = [
        ("stat:attack", PCT, true),
        ("stat:hp", PCT, true),
        ("stat:agility", ADD, false),
        ("stat:force", ADD, false),
        ("stat:power", ADD, false),
    ];
    let random_actions = |rng: &mut Rng| -> Actions {
        (0..1 + rng.below(2))
            .map(|_| {
                let (stat, op, percent) = *rng.pick(&stats_list);
                let value = if percent {
                    rng.below(41) as f64 - 10.0
                } else {
                    (rng.below(8) as f64 - 1.0) * 500.0
                };
                action(stat, op, value)
            })
            .collect()
    };
    let set_count = 2 + rng.below(2);
    let mut specs = vec![];
    for i in 0..set_count {
        let stages = *rng.pick(&stage_lists);
        let mut s = set(&format!("s{i}"), stages, rng.below(9) as u64);
        s.piece = *rng.pick(&pieces);
        if s.stages[0] == "UNSPECIFIED" {
            s.piece = family_piece;
        }
        if rng.chance(25) {
            s.second_pieces = vec![rng.below(8)];
        }
        // Most sets record every pair at their first stage (so every pair of the set is active);
        // the others record bonuses at random, which leaves pairs without a bonus.
        let dense = rng.chance(80);
        for stage in 0..stages.len() {
            for family in 0..4 {
                if (dense && stage == 0) || rng.chance(75) {
                    s.pairs
                        .push(pair_at(family, stage, random_actions(&mut rng)));
                }
            }
            if rng.chance(55) {
                s.fulls.push(full_at(stage, random_actions(&mut rng)));
            }
        }
        specs.push(s);
    }
    let defs: Vec<AccessorySetDefinition> = specs.iter().map(AccSpec::build).collect();
    // A pool of one to three (set, stage) cells per pair unit, so that pairs of one set exist;
    // sometimes one candidate is missing, rarely a whole slot.
    let all = pool_of(&defs);
    let mut cells: Vec<(ContentId, Stage)> = vec![];
    for s in &all {
        if !cells.contains(&(s.set_id.clone(), s.stage.clone())) {
            cells.push((s.set_id.clone(), s.stage.clone()));
        }
    }
    let mut pool: Vec<AccessorySelection> = vec![];
    for unit in 0..4 {
        let mut available = cells.clone();
        for _ in 0..1 + rng.below(3.min(available.len())) {
            let cell = available.remove(rng.below(available.len()));
            pool.extend(
                all.iter()
                    .filter(|s| {
                        slot_of(s) / 2 == unit && (s.set_id.clone(), s.stage.clone()) == cell
                    })
                    .cloned(),
            );
        }
    }
    if rng.chance(25) && !pool.is_empty() {
        pool.remove(rng.below(pool.len()));
    }
    if rng.chance(3) {
        let slot = rng.below(8);
        pool.retain(|s| slot_of(s) != slot);
    }
    let source = if rng.chance(45) {
        ContributionSource::TotalAccessory
    } else {
        ContributionSource::SetBonuses
    };
    let relevance = if rng.chance(40) {
        Relevance::EverySetContributes
    } else {
        Relevance::AnyValid
    };
    // Thresholds mostly taken from what loadouts of the pool really reach, so that the answers are
    // not empty; otherwise arbitrary.
    let st = stats();
    let refs: Vec<&AccessorySetDefinition> = defs.iter().collect();
    let evaluations = ReferenceEvaluations::new(&pool, &refs, &st).unwrap();
    let thresholds_pct = [-10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 30.0, 40.0, 60.0];
    let thresholds_flat = [
        -500.0, 0.0, 500.0, 1000.0, 1500.0, 2000.0, 3000.0, 4000.0, 6000.0, 10_000.0,
    ];
    let comparators = [Gte, Gte, Gte, Lte, Gt, Lt, Eq];
    let criteria: Vec<Criterion> = (0..1 + rng.below(3))
        .map(|_| {
            let comparator = *rng.pick(&comparators);
            // A stat some loadout of the pool is touched on, when one is found.
            let mut picked = None;
            for _ in 0..6 {
                let (stat, _, percent) = *rng.pick(&stats_list);
                let probe = AccessoryGeneratorQuery {
                    match_mode: MatchMode::All,
                    criteria: vec![crit(stat, None, Gte, -1e12)],
                    source,
                    relevance: Relevance::AnyValid,
                };
                let found = match ReferenceSolver::over(&probe, &evaluations, &refs, &st) {
                    Ok(reference) if !reference.entries().is_empty() => Some(reference),
                    _ => None,
                };
                let has = found.is_some();
                picked = Some((stat, percent, found));
                if has {
                    break;
                }
            }
            let (stat, percent, found) = picked.unwrap();
            let fallback = if percent {
                *rng.pick(&thresholds_pct)
            } else {
                *rng.pick(&thresholds_flat)
            };
            let value = match found {
                Some(reference) if rng.chance(90) => {
                    let entry = rng.pick(reference.entries());
                    let total = entry.key.totals[0].map_or(0.0, |t| t as f64 / 1e6);
                    let step = if percent { 1.0 } else { 500.0 };
                    total + *rng.pick(&[0.0, 0.0, -step, step])
                }
                _ => fallback,
            };
            crit(stat, None, comparator, value)
        })
        .collect();
    let mut q = query(
        if rng.chance(70) {
            MatchMode::All
        } else {
            MatchMode::Any
        },
        criteria,
    );
    q.source = source;
    q.relevance = relevance;
    (defs, pool, q)
}
use engine::semantic_filter::Comparator::{Eq, Gt, Gte, Lt, Lte};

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

// -- Comparing the production solver with the exhaustive reference ---------------------------------

/// A loadout as a comparable key: (slot, set, piece, stage).
pub fn loadout_key(l: &ManualAccessoryLoadout) -> Vec<(String, String, String)> {
    l.slots()
        .iter()
        .map(|(_, s)| {
            let s = s.unwrap();
            (s.set_id.0.clone(), s.piece_id.0.clone(), s.stage.0.clone())
        })
        .collect()
}
pub fn summary_json(v: &VariantsSummary) -> Value {
    json!({"count": v.count, "complete": v.complete, "tradeoffs": v.has_tradeoffs,
        "dominant": v.representative_is_dominant})
}

/// Every combination of a listing, the cursor each page ended with and whether the order was
/// complete.
pub type Listing = (
    Vec<AccessoryCombination>,
    Vec<Option<ManualAccessoryLoadout>>,
    bool,
);
/// Pages through the whole production listing with pages of `page` combinations and returns the
/// combinations plus the cursor each page ended with.
pub fn production_listing(
    solver: &AccessorySolver<'_>,
    page: usize,
) -> Result<Listing, GeneratorError> {
    let (mut all, mut cursors) = (vec![], vec![]);
    let mut cursor = None;
    let mut complete = true;
    loop {
        let got = solver.combinations_page(cursor.as_ref(), page)?;
        complete &= got.order_complete;
        all.extend(got.combinations.clone());
        cursors.push(got.next_cursor.clone());
        match got.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    Ok((all, cursors, complete))
}
