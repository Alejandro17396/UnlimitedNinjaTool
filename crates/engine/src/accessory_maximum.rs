//! Exact scalar Maximum over the Generator's four ACTIVE pairs. Per-set family tables include
//! full bonuses before disjoint coverage. Relevance uses the Generator's canonical predicate.
use super::accessory_build::{
    BonusState, accessory_progression, check_accessory_selection, check_canonical_pair_bonuses,
    evaluate_accessory_build_for, select_full_bonus, select_pair_bonus,
};
use super::accessory_generator::{
    AccessoryGeneratorQuery, AccessorySolver, ContributionSource, Relevance,
    accessory_generator_kinds,
};
use super::accessory_pool::AccessoryPool;
use super::equipment_build::{BuildContribution, BuildSource, unbound_wearer};
use super::semantic_filter::{Comparator, Criterion, MatchMode};
use super::stat_maximum::*;
use super::*;
use serde::Deserialize;

const SLOTS: [AccessorySlot; 8] = [
    AccessorySlot::Headband,
    AccessorySlot::Necklace,
    AccessorySlot::Pendant,
    AccessorySlot::Amulet,
    AccessorySlot::Bangle,
    AccessorySlot::Bracelet,
    AccessorySlot::Gloves,
    AccessorySlot::Ring,
];
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelevanceCriterion {
    pub stat_id: StatId,
    pub kind: Option<String>,
    pub comparator: Comparator,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessoryMaximumScope {
    #[serde(default)]
    pub source: ContributionSource,
    #[serde(default)]
    pub relevance: Relevance,
    /// Direction/type only: thresholds NEVER constrain Maximum. Only read for EverySetContributes.
    #[serde(default)]
    pub relevance_criteria: Vec<RelevanceCriterion>,
}
#[derive(Debug, Clone, Serialize)]
pub struct AccessoryMaximumWitness {
    pub loadout: ManualAccessoryLoadout,
    pub result: super::accessory_build::AccessoryBuildResult,
}
struct Candidate {
    selection: AccessorySelection,
    position: usize,
    tally: Tally,
    favorable: bool,
}
#[derive(Clone)]
struct Pair {
    tally: Tally,
    path: [usize; 2],
    minimum: usize,
    favorable: bool,
}

pub fn maximize_accessories(
    objective: &SingleStatObjective,
    pool: &AccessoryPool,
    scope: &AccessoryMaximumScope,
    definitions: &[&AccessorySetDefinition],
    stats: &StatCatalogue,
) -> MaximumResultOrError<AccessoryMaximumWitness> {
    maximize_accessories_with_limits(
        objective,
        pool,
        scope,
        definitions,
        stats,
        MaximumLimits::default(),
    )
}
pub fn maximize_accessories_with_limits(
    objective: &SingleStatObjective,
    pool: &AccessoryPool,
    scope: &AccessoryMaximumScope,
    definitions: &[&AccessorySetDefinition],
    stats: &StatCatalogue,
    limits: MaximumLimits,
) -> MaximumResultOrError<AccessoryMaximumWitness> {
    let mut budget = Budget::new(limits);
    let mut pool_info = identity(&pool.candidates);
    let mut kind = None;
    let mut valid = false;
    let calculation = (|| {
        let mut unique = BTreeMap::new();
        for (index, s) in pool.candidates.iter().enumerate() {
            budget.prepare()?;
            let d = definitions
                .iter()
                .find(|d| d.id == s.set_id)
                .ok_or_else(|| {
                    Abort::Error(MaximumError::InvalidPool(format!(
                        "Candidate {index}: unknown set"
                    )))
                })?;
            let p = d
                .pieces
                .iter()
                .find(|p| p.id == s.piece_id)
                .ok_or_else(|| {
                    Abort::Error(MaximumError::InvalidPool(format!(
                        "Candidate {index}: unknown piece"
                    )))
                })?;
            check_accessory_selection(p.slot, s, definitions).map_err(|issue| {
                Abort::Error(MaximumError::InvalidPool(format!(
                    "Candidate {index}: {issue:?}"
                )))
            })?;
            let position = accessory_progression(d)?
                .stages
                .iter()
                .position(|v| v == &s.stage)
                .unwrap();
            unique
                .entry((s.set_id.clone(), s.piece_id.clone(), position))
                .or_insert((p.slot, s.clone(), position));
        }
        let normalized: Vec<_> = unique.values().map(|(_, s, _)| s.clone()).collect();
        pool_info = identity(&normalized);
        let projection = Projection::resolve(
            objective,
            &accessory_generator_kinds(definitions, scope.source)?,
            stats,
        )?;
        kind = Some(projection.kind.clone());
        let relevance = if scope.relevance == Relevance::EverySetContributes {
            if scope.relevance_criteria.is_empty() {
                return Err(Abort::Error(MaximumError::InvalidScope(
                    "Every set contributes needs relevance criteria".into(),
                )));
            }
            // The canonical relevance adapter prepares Generator pairs. Reserve this Cartesian
            // work before constructing it, so unusually large explicit pools cannot bypass limits.
            for id in normalized
                .iter()
                .map(|s| &s.set_id)
                .collect::<BTreeSet<_>>()
            {
                let d = definitions.iter().find(|d| &d.id == id).unwrap();
                for (_, pair_slots) in ACCESSORY_PAIRS {
                    let counts = pair_slots.map(|slot| {
                        normalized
                            .iter()
                            .filter(|s| {
                                &s.set_id == id
                                    && d.pieces
                                        .iter()
                                        .any(|p| p.id == s.piece_id && p.slot == slot)
                            })
                            .count() as u64
                    });
                    budget.prepare_many(counts[0].checked_mul(counts[1]).ok_or(Abort::Limit)?)?;
                }
            }
            let query = AccessoryGeneratorQuery {
                match_mode: MatchMode::All,
                source: scope.source,
                relevance: scope.relevance,
                criteria: scope
                    .relevance_criteria
                    .iter()
                    .map(|c| Criterion {
                        stat_id: c.stat_id.clone(),
                        kind: c.kind.clone(),
                        comparator: c.comparator,
                        value: 0.0,
                    })
                    .collect(),
            };
            Some(
                AccessorySolver::new(&query, &normalized, definitions, stats)
                    .map_err(|e| Abort::Error(MaximumError::InvalidScope(e.to_string())))?,
            )
        } else {
            None
        };
        let favorable = |ledger: &[BuildContribution]| {
            ledger.iter().any(|c| {
                (scope.source == ContributionSource::TotalAccessory || c.source.piece_id.is_none())
                    && super::semantic_filter::aggregable(&c.entry)
            }) && relevance
                .as_ref()
                .is_some_and(|s| s.canonical_relevance(ledger))
        };
        let owner = unbound_wearer("accessory");
        let mut slots: [Vec<Candidate>; 8] = std::array::from_fn(|_| vec![]);
        for (_, (slot, s, position)) in unique {
            budget.prepare()?;
            let d = definitions.iter().find(|d| d.id == s.set_id).unwrap();
            let mut out = EvaluationResult::default();
            piece_stats(
                &d.id,
                &owner,
                &s.piece_id,
                d.piece_stats_at(&s.piece_id, &s.stage).unwrap(),
                &mut out,
            );
            let ledger: Vec<_> = out
                .ledger
                .into_iter()
                .map(|entry| BuildContribution {
                    entry,
                    source: BuildSource {
                        set_id: s.set_id.clone(),
                        piece_id: Some(s.piece_id.clone()),
                        stage: s.stage.clone(),
                        threshold: None,
                        pair: None,
                    },
                    shared_scope: false,
                })
                .collect();
            let tally = if scope.source == ContributionSource::TotalAccessory {
                projection.entries(ledger.iter().map(|c| &c.entry))?
            } else {
                Tally::default()
            };
            let contributes = favorable(&ledger);
            slots[SLOTS.iter().position(|v| *v == slot).unwrap()].push(Candidate {
                selection: s,
                position,
                tally,
                favorable: contributes,
            });
        }
        if slots.iter().any(Vec::is_empty) {
            return Ok(None);
        }
        let ids: BTreeSet<_> = slots
            .iter()
            .flatten()
            .map(|c| c.selection.set_id.clone())
            .collect();
        let mut tables = vec![];
        for id in ids {
            budget.prepare()?;
            let d = *definitions.iter().find(|d| d.id == id).unwrap();
            check_canonical_pair_bonuses(d)?;
            let mut pair_bonuses = BTreeMap::new();
            for b in d
                .pair_bonuses
                .iter()
                .chain(d.variants.iter().flat_map(|v| &v.pair_bonuses))
            {
                budget.prepare()?;
                let mut required = b.required_slots;
                required.sort();
                let unit = ACCESSORY_PAIRS
                    .iter()
                    .position(|(_, s)| *s == required)
                    .unwrap();
                let ledger = bonus_ledger(
                    "accessory",
                    &id,
                    &b.stage,
                    2,
                    Some(ACCESSORY_PAIRS[unit].0),
                    &b.effects,
                );
                pair_bonuses.insert(
                    (unit, b.stage.clone()),
                    (
                        projection.entries(ledger.iter().map(|c| &c.entry))?,
                        favorable(&ledger),
                    ),
                );
            }
            let mut full_bonuses = BTreeMap::new();
            for b in d
                .full_set_bonus
                .iter()
                .chain(d.variants.iter().filter_map(|v| v.full_set_bonus.as_ref()))
            {
                budget.prepare()?;
                let ledger = bonus_ledger(
                    "accessory",
                    &id,
                    &b.stage,
                    b.required_pieces,
                    None,
                    &b.effects,
                );
                full_bonuses.insert(
                    b.stage.clone(),
                    (
                        projection.entries(ledger.iter().map(|c| &c.entry))?,
                        favorable(&ledger),
                    ),
                );
            }
            let options: [Vec<usize>; 8] = std::array::from_fn(|slot| {
                let mut reduced = BTreeMap::<(usize, bool, bool), usize>::new();
                for (i, c) in slots[slot]
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.selection.set_id == id)
                {
                    let old = reduced
                        .entry((c.position, c.tally.present, c.favorable))
                        .or_insert(i);
                    if c.tally.amount > slots[slot][*old].tally.amount {
                        *old = i
                    }
                }
                reduced.into_values().collect()
            });
            let mut pairs: [Vec<Pair>; 4] = std::array::from_fn(|_| vec![]);
            for unit in 0..4 {
                let mut memo = BTreeMap::<(usize, usize), Option<Stage>>::new();
                let mut reduced = BTreeMap::<(usize, bool, bool), Pair>::new();
                for &a in &options[2 * unit] {
                    for &b in &options[2 * unit + 1] {
                        budget.prepare()?;
                        let ca = &slots[2 * unit][a];
                        let cb = &slots[2 * unit + 1][b];
                        let stages = [ca.selection.stage.clone(), cb.selection.stage.clone()];
                        let selected = if let Some(known) = memo.get(&(ca.position, cb.position)) {
                            known.clone()
                        } else {
                            let picked = select_pair_bonus(d, ACCESSORY_PAIRS[unit].1, &stages)?
                                .map(|v| v.stage.clone());
                            memo.insert((ca.position, cb.position), picked.clone());
                            picked
                        };
                        let Some(stage) = selected else { continue };
                        let (bonus, bf) = pair_bonuses[&(unit, stage)];
                        let tally = ca.tally.add(cb.tally)?.add(bonus)?;
                        let favorable = ca.favorable || cb.favorable || bf;
                        let minimum = ca.position.min(cb.position);
                        let pair = Pair {
                            tally,
                            path: [a, b],
                            minimum,
                            favorable,
                        };
                        let key = (minimum, tally.present, favorable);
                        match reduced.entry(key) {
                            std::collections::btree_map::Entry::Vacant(v) => {
                                v.insert(pair);
                            }
                            std::collections::btree_map::Entry::Occupied(mut v) => {
                                if pair.tally.amount > v.get().tally.amount
                                    || (pair.tally.amount == v.get().tally.amount
                                        && pair.path < v.get().path)
                                {
                                    v.insert(pair);
                                }
                            }
                        }
                    }
                }
                pairs[unit] = reduced.into_values().collect();
            }
            let mut table = vec![None; 32];
            let mut memo = BTreeMap::new();
            let mut local = Local {
                slots: &slots,
                pairs: &pairs,
                definition: d,
                full_bonuses: &full_bonuses,
                full_memo: &mut memo,
                table: &mut table,
                budget: &mut budget,
                needs_relevance: relevance.is_some(),
            };
            local.visit(
                0,
                0,
                &mut [usize::MAX; 8],
                Tally::default(),
                false,
                usize::MAX,
            )?;
            tables.push(table);
        }
        let (best, has_valid) = cover::<8, 4>(tables, &[], &mut budget)?;
        valid = has_valid;
        let Some(best) = best else { return Ok(None) };
        let selections: Vec<_> = best
            .path
            .iter()
            .enumerate()
            .map(|(d, i)| Some(slots[d][*i].selection.clone()))
            .collect();
        let loadout = ManualAccessoryLoadout {
            headband: selections[0].clone(),
            necklace: selections[1].clone(),
            pendant: selections[2].clone(),
            amulet: selections[3].clone(),
            bangle: selections[4].clone(),
            bracelet: selections[5].clone(),
            gloves: selections[6].clone(),
            ring: selections[7].clone(),
        };
        let result = evaluate_accessory_build_for(&loadout, definitions, stats, None)?;
        let (checked, parts) = projection.ledger(
            &result.ledger,
            scope.source == ContributionSource::TotalAccessory,
        )?;
        if checked.amount != best.tally.amount
            || checked.present != best.tally.present
            || !result
                .pairs
                .iter()
                .all(|p| matches!(p.state, BonusState::Active))
            || relevance
                .as_ref()
                .is_some_and(|r| !r.canonical_relevance(&result.ledger))
        {
            return Err(Abort::Error(MaximumError::Evaluation(
                "Canonical evaluator disagrees with Accessory Maximum".into(),
            )));
        }
        Ok(Some((
            AccessoryMaximumWitness { loadout, result },
            checked,
            parts,
        )))
    })();
    response(objective, pool_info, kind, budget.work, calculation, valid)
}
struct Local<'a, 'b> {
    slots: &'a [Vec<Candidate>; 8],
    pairs: &'a [Vec<Pair>; 4],
    definition: &'a AccessorySetDefinition,
    full_bonuses: &'a BTreeMap<Stage, (Tally, bool)>,
    full_memo: &'b mut BTreeMap<usize, (Tally, bool)>,
    table: &'b mut [Option<Cell<8>>],
    budget: &'b mut Budget,
    needs_relevance: bool,
}
impl Local<'_, '_> {
    fn visit(
        &mut self,
        unit: usize,
        mask: usize,
        path: &mut [usize; 8],
        tally: Tally,
        favorable: bool,
        minimum: usize,
    ) -> Calc<()> {
        self.budget.local()?;
        if unit == 4 {
            if mask == 0 {
                return Ok(());
            }
            let (bonus, bf) = if mask == 15 {
                if let Some(known) = self.full_memo.get(&minimum) {
                    *known
                } else {
                    let stages: Vec<_> = path
                        .iter()
                        .enumerate()
                        .map(|(d, i)| self.slots[d][*i].selection.stage.clone())
                        .collect();
                    let selected = select_full_bonus(self.definition, &stages)?
                        .map_or((Tally::default(), false), |b| self.full_bonuses[&b.stage]);
                    self.full_memo.insert(minimum, selected);
                    selected
                }
            } else {
                (Tally::default(), false)
            };
            if self.needs_relevance && !favorable && !bf {
                return Ok(());
            }
            let tally = tally.add(bonus)?;
            retain(
                &mut self.table[2 * mask + usize::from(tally.present)],
                Cell { tally, path: *path },
            );
            return Ok(());
        }
        path[2 * unit] = usize::MAX;
        path[2 * unit + 1] = usize::MAX;
        self.visit(unit + 1, mask, path, tally, favorable, minimum)?;
        for pair in &self.pairs[unit] {
            path[2 * unit] = pair.path[0];
            path[2 * unit + 1] = pair.path[1];
            self.visit(
                unit + 1,
                mask | (1 << unit),
                path,
                tally.add(pair.tally)?,
                favorable || pair.favorable,
                minimum.min(pair.minimum),
            )?;
        }
        path[2 * unit] = usize::MAX;
        path[2 * unit + 1] = usize::MAX;
        Ok(())
    }
}
