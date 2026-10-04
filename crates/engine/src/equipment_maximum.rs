//! Exact six-slot Maximum. Per-set subset tables + disjoint coverage; no Generator ranking.
use super::equipment_build::{
    available_stages, check_equipment_selection, equipment_stage_rank,
    evaluate_equipment_build_for, select_set_bonuses, unbound_wearer,
};
use super::equipment_generator::generator_contribution_kinds;
use super::equipment_pool::EquipmentPool;
use super::stat_maximum::*;
use super::*;
use serde::Deserialize;

const SLOTS: [EquipmentSlot; 6] = [
    EquipmentSlot::Weapon,
    EquipmentSlot::Armor,
    EquipmentSlot::Headband,
    EquipmentSlot::Cloak,
    EquipmentSlot::Boots,
    EquipmentSlot::Belt,
];
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquipmentMaximumScope {
    /// Empty means all compositions. The UI always sends its concrete current selection.
    pub compositions: Vec<Vec<usize>>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EquipmentMaximumWitness {
    pub loadout: ManualEquipmentLoadout,
    pub result: super::equipment_build::EquipmentBuildResult,
}
struct Candidate {
    selection: EquipmentSelection,
    rank: u32,
    tally: Tally,
}

pub fn maximize_equipment(
    objective: &SingleStatObjective,
    pool: &EquipmentPool,
    scope: &EquipmentMaximumScope,
    definitions: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
) -> MaximumResultOrError<EquipmentMaximumWitness> {
    maximize_equipment_with_limits(
        objective,
        pool,
        scope,
        definitions,
        stats,
        MaximumLimits::default(),
    )
}
pub fn maximize_equipment_with_limits(
    objective: &SingleStatObjective,
    pool: &EquipmentPool,
    scope: &EquipmentMaximumScope,
    definitions: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
    limits: MaximumLimits,
) -> MaximumResultOrError<EquipmentMaximumWitness> {
    let compositions = normalize_compositions(&scope.compositions)?;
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
            check_equipment_selection(p.slot, s, definitions).map_err(|issue| {
                Abort::Error(MaximumError::InvalidPool(format!(
                    "Candidate {index}: {issue:?}"
                )))
            })?;
            unique
                .entry((
                    s.set_id.clone(),
                    s.piece_id.clone(),
                    equipment_stage_rank(&s.stage)?,
                ))
                .or_insert((p.slot, s.clone()));
        }
        let normalized: Vec<_> = unique.values().map(|(_, s)| s.clone()).collect();
        pool_info = identity(&normalized);
        let projection = Projection::resolve(
            objective,
            &generator_contribution_kinds(definitions)?,
            stats,
        )?;
        kind = Some(projection.kind.clone());
        let owner = unbound_wearer("equipment");
        let mut slots: [Vec<Candidate>; 6] = std::array::from_fn(|_| vec![]);
        for (_, (slot, s)) in unique {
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
            let tally = projection.entries(out.ledger.iter())?;
            let rank = equipment_stage_rank(&s.stage)?;
            slots[SLOTS.iter().position(|v| *v == slot).unwrap()].push(Candidate {
                selection: s,
                rank,
                tally,
            });
        }
        if slots.iter().any(Vec::is_empty) {
            return Ok(None);
        }
        let set_ids: BTreeSet<_> = slots
            .iter()
            .flatten()
            .map(|c| c.selection.set_id.clone())
            .collect();
        let mut tables = vec![];
        for id in set_ids {
            budget.prepare()?;
            let d = *definitions.iter().find(|d| d.id == id).unwrap();
            // Validates progression even if a pool allows only one of its recorded stages.
            available_stages(d)?;
            let mut bonuses = BTreeMap::new();
            for b in d
                .set_bonuses
                .iter()
                .chain(d.variants.iter().flat_map(|v| &v.set_bonuses))
            {
                budget.prepare()?;
                let ledger = bonus_ledger(
                    "equipment",
                    &id,
                    &b.stage,
                    b.required_pieces,
                    None,
                    &b.effects,
                );
                bonuses.insert(
                    (b.required_pieces, b.stage.clone()),
                    projection.entries(ledger.iter().map(|c| &c.entry))?,
                );
            }
            let options: [Vec<usize>; 6] = std::array::from_fn(|slot| {
                let mut reduced = BTreeMap::<(u32, bool), usize>::new();
                for (i, c) in slots[slot]
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.selection.set_id == id)
                {
                    let old = reduced.entry((c.rank, c.tally.present)).or_insert(i);
                    if c.tally.amount > slots[slot][*old].tally.amount {
                        *old = i
                    }
                }
                reduced.into_values().collect()
            });
            let mut table = vec![None; 128];
            let mut memo = BTreeMap::new();
            let mut local = Local {
                slots: &slots,
                options: &options,
                definition: d,
                bonuses: &bonuses,
                memo: &mut memo,
                table: &mut table,
                budget: &mut budget,
                compositions: &compositions,
            };
            local.visit(0, 0, &mut [usize::MAX; 6], Tally::default())?;
            tables.push(table);
        }
        let (best, has_valid) = cover::<6, 6>(tables, &compositions, &mut budget)?;
        valid = has_valid;
        let Some(best) = best else { return Ok(None) };
        let selections: Vec<_> = best
            .path
            .iter()
            .enumerate()
            .map(|(d, i)| Some(slots[d][*i].selection.clone()))
            .collect();
        let loadout = ManualEquipmentLoadout {
            weapon: selections[0].clone(),
            armor: selections[1].clone(),
            headband: selections[2].clone(),
            cloak: selections[3].clone(),
            boots: selections[4].clone(),
            belt: selections[5].clone(),
        };
        let result = evaluate_equipment_build_for(&loadout, definitions, stats, None)?;
        let (checked, parts) = projection.ledger(&result.ledger, true)?;
        if checked.amount != best.tally.amount || checked.present != best.tally.present {
            return Err(Abort::Error(MaximumError::Evaluation(
                "Canonical evaluator disagrees with Equipment Maximum".into(),
            )));
        }
        Ok(Some((
            EquipmentMaximumWitness { loadout, result },
            checked,
            parts,
        )))
    })();
    response(objective, pool_info, kind, budget.work, calculation, valid)
}
struct Local<'a, 'b> {
    slots: &'a [Vec<Candidate>; 6],
    options: &'a [Vec<usize>; 6],
    definition: &'a EquipmentSetDefinition,
    bonuses: &'a BTreeMap<(usize, Stage), Tally>,
    memo: &'b mut BTreeMap<Vec<u32>, Tally>,
    table: &'b mut [Option<Cell<6>>],
    budget: &'b mut Budget,
    compositions: &'a [Vec<usize>],
}
impl Local<'_, '_> {
    fn visit(
        &mut self,
        depth: usize,
        mask: usize,
        path: &mut [usize; 6],
        piece: Tally,
    ) -> Calc<()> {
        self.budget.local()?;
        if depth == 6 {
            if mask == 0
                || (!self.compositions.is_empty()
                    && !self
                        .compositions
                        .iter()
                        .any(|c| c.contains(&(mask.count_ones() as usize))))
            {
                return Ok(());
            }
            let mut ranks = vec![];
            let mut stages = vec![];
            for (slot, index) in path.iter().enumerate() {
                if *index != usize::MAX {
                    let c = &self.slots[slot][*index];
                    ranks.push(c.rank);
                    stages.push(c.selection.stage.clone());
                }
            }
            ranks.sort_unstable();
            let bonus = if let Some(known) = self.memo.get(&ranks) {
                *known
            } else {
                let mut amount = Tally::default();
                for b in select_set_bonuses(self.definition, &stages)? {
                    amount = amount.add(self.bonuses[&(b.required_pieces, b.stage.clone())])?
                }
                self.memo.insert(ranks, amount);
                amount
            };
            let tally = piece.add(bonus)?;
            retain(
                &mut self.table[2 * mask + usize::from(tally.present)],
                Cell { tally, path: *path },
            );
            return Ok(());
        }
        path[depth] = usize::MAX;
        self.visit(depth + 1, mask, path, piece)?;
        for &i in &self.options[depth] {
            path[depth] = i;
            self.visit(
                depth + 1,
                mask | (1 << depth),
                path,
                piece.add(self.slots[depth][i].tally)?,
            )?;
        }
        path[depth] = usize::MAX;
        Ok(())
    }
}
