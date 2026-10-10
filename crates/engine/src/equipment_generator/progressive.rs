//! Exact disjoint partitions avoid retaining the whole-query DP. A pause never restarts a walk.
use super::*;
use crate::generator_execution::{Execution, SearchTask};
use std::{cell::RefCell, rc::Rc};

pub type RankingTask = SearchTask<RankingUpdate, StructuralRanking>;
type Controller = Execution<RankingUpdate, StructuralRanking>;

#[derive(Debug)]
pub struct RankingUpdate {
    /// New certified structures only; discovery order until the global order is complete.
    pub delta: StructuralRanking,
    pub completed_partitions: usize,
    pub total_partitions: usize,
    pub phase: &'static str,
}
#[derive(Clone, Copy)]
pub struct ResourceLimits {
    pub partition_states: u64,
    pub structures: usize,
    pub order_vectors: usize,
}
impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            partition_states: 2_000_000,
            structures: 8_000_000,
            order_vectors: 2_000_000,
        }
    }
}
struct Pending {
    entries: Vec<RankedStructure>,
    stats: SearchStats,
    shape: [usize; DEPTH],
    completed: usize,
    total: usize,
    phase: &'static str,
}
#[derive(Clone)]
pub(super) struct Run {
    controller: Controller,
    pending: Rc<RefCell<Pending>>,
}
impl Run {
    fn snapshot(&self, work: Option<&SearchStats>) -> RankingUpdate {
        let mut p = self.pending.borrow_mut();
        let mut stats = p.stats.clone();
        if let Some(work) = work {
            stats.absorb(work);
        }
        RankingUpdate {
            delta: StructuralRanking {
                entries: std::mem::take(&mut p.entries),
                complete: false,
                stats,
                shape: p.shape,
            },
            completed_partitions: p.completed,
            total_partitions: p.total,
            phase: p.phase,
        }
    }
    pub(super) fn step(&self, work: Option<&SearchStats>) -> Solved<()> {
        self.controller.step(|| self.snapshot(work))
    }
}
impl StructuralRanking {
    pub fn append_progress(&mut self, delta: StructuralRanking) {
        assert_eq!(self.shape, delta.shape);
        self.entries.extend(delta.entries);
        self.stats = delta.stats;
    }
}
impl<'a> EquipmentSolver<'a> {
    pub fn empty_ranking(&self) -> StructuralRanking {
        StructuralRanking {
            entries: vec![],
            complete: false,
            stats: self.initial_stats(),
            shape: self.shape(),
        }
    }
    /// The same query/order as `rank`, with no cumulative transition budget. Resource limits
    /// apply to one partition and the retained output, independently of batch size.
    pub fn rank_progressive(
        mut self,
        controller: Controller,
        limits: ResourceLimits,
    ) -> Solved<StructuralRanking> {
        let signatures = if self.compositions.is_empty() {
            possible_compositions(self.sets.len())
        } else {
            self.compositions.clone()
        };
        let mut layouts = vec![];
        for signature in signatures {
            permutations(&signature, &mut vec![], &mut layouts);
        }
        let total = layouts
            .iter()
            .map(|p| choose(self.sets.len(), p.len()))
            .fold(0usize, usize::saturating_add);
        let run = Run {
            controller,
            pending: Rc::new(RefCell::new(Pending {
                entries: vec![],
                stats: self.initial_stats(),
                shape: self.shape(),
                completed: 0,
                total,
                phase: "SEARCHING",
            })),
        };
        self.run = Some(run.clone());
        let result = self.progressive_rank(&run, &layouts, limits);
        // Preserve certified earlier partitions if a resource/precision failure ends the worker.
        if result.is_err() {
            let _ = run.controller.flush(run.snapshot(None));
        }
        result
    }
    fn progressive_rank(
        &self,
        run: &Run,
        layouts: &[Vec<usize>],
        limits: ResourceLimits,
    ) -> Solved<StructuralRanking> {
        run.step(None)?;
        if self.slots.iter().any(Vec::is_empty) {
            return Ok(StructuralRanking {
                complete: true,
                ..self.empty_ranking()
            });
        }
        // Intern ordering vectors: lax bonus queries have millions of structures but very few
        // different totals. Retain one compact entry per structure rather than a fixed 16-value vector.
        let mut vectors: Vec<[i64; ORDER_WIDTH]> = vec![];
        let mut ids: FxMap<[i64; ORDER_WIDTH], u32> = FxMap::default();
        let mut entries: Vec<(RankedStructure, u32)> = vec![];
        for layout in layouts {
            self.visit_partitions(
                run,
                layout,
                0,
                0,
                &mut [(u16::MAX, 0); DEPTH],
                limits,
                &mut vectors,
                &mut ids,
                &mut entries,
            )?;
        }
        drop(ids);
        run.pending.borrow_mut().phase = "ORDERING";
        run.step(None)?;
        let mut failure = None;
        entries.sort_unstable_by(|(a, av), (b, bv)| {
            if failure.is_none() {
                failure = run.step(None).err();
            }
            vectors[*av as usize]
                .cmp(&vectors[*bv as usize])
                .then_with(|| a.structure.cmp(&b.structure))
        });
        if let Some(error) = failure {
            return Err(error);
        }
        let mut compact = Vec::with_capacity(entries.len());
        for (entry, _) in entries {
            run.step(None)?;
            compact.push(entry);
        }
        Ok(StructuralRanking {
            entries: compact,
            complete: true,
            stats: run.pending.borrow().stats.clone(),
            shape: self.shape(),
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn visit_partitions(
        &self,
        run: &Run,
        layout: &[usize],
        depth: usize,
        from: usize,
        structure: &mut SKey,
        limits: ResourceLimits,
        vectors: &mut Vec<[i64; ORDER_WIDTH]>,
        ids: &mut FxMap<[i64; ORDER_WIDTH], u32>,
        entries: &mut Vec<(RankedStructure, u32)>,
    ) -> Solved<()> {
        run.step(None)?;
        if depth < layout.len() {
            let left = layout.len() - depth;
            if self.sets.len() < from + left {
                return Ok(());
            }
            for set in from..=self.sets.len() - left {
                structure[depth] = (set as u16, layout[depth] as u8);
                self.visit_partitions(
                    run,
                    layout,
                    depth + 1,
                    set + 1,
                    structure,
                    limits,
                    vectors,
                    ids,
                    entries,
                )?;
            }
            structure[depth] = (u16::MAX, 0);
            return Ok(());
        }
        let structure = *structure;
        let mut dp = Dp::new(
            self,
            WorkCap {
                states: limits.partition_states,
                transitions: u64::MAX,
            },
            SearchStats::default(),
        );
        let part = dp.forward(Some(&target_of(&structure, self.sets.len())), None, false)?;
        if !part.complete {
            run.pending.borrow_mut().stats.absorb(&dp.stats);
            return Err(GeneratorError::Evaluation("The equipment search reached its partition-state resource limit; remaining combinations are not certified".into()));
        }
        let mut ranked = FxMap::default();
        dp.collect_ranked(&part.finals, &mut ranked)?;
        // Each structural partition includes every stage and slot assignment. Publish a partition only after
        // all its states are examined, so its canonical witness and best vector are final.
        if entries.len().saturating_add(ranked.len()) > limits.structures {
            run.pending.borrow_mut().stats.absorb(&dp.stats);
            return Err(GeneratorError::Evaluation("The equipment search reached its retained-result resource limit; remaining combinations are not certified".into()));
        }
        let mut block: Vec<_> = ranked.into_iter().collect();
        let mut failure = None;
        block.sort_unstable_by(|(a, _), (b, _)| {
            if failure.is_none() {
                failure = run.step(Some(&dp.stats)).err();
            }
            a.cmp(b)
        });
        if let Some(error) = failure {
            return Err(error);
        }
        let mut certified = vec![];
        for (structure, (first, vector)) in block {
            run.step(Some(&dp.stats))?;
            let id = if let Some(id) = ids.get(&vector) {
                *id
            } else {
                if vectors.len() >= limits.order_vectors {
                    run.pending.borrow_mut().stats.absorb(&dp.stats);
                    return Err(GeneratorError::Evaluation("The equipment search reached its ordering-vector resource limit; remaining combinations are not certified".into()));
                }
                let id = vectors.len() as u32;
                vectors.push(vector);
                ids.insert(vector, id);
                id
            };
            let entry = RankedStructure { structure, first };
            certified.push(entry);
            entries.push((entry, id));
        }
        let mut p = run.pending.borrow_mut();
        p.entries.extend(certified);
        p.stats.absorb(&dp.stats);
        p.completed += 1;

        Ok(())
    }
}

// Only small count layouts are materialized (at most 6!); set selections stay on the worker's stack.
fn permutations(parts: &[usize], prefix: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
    if parts.is_empty() {
        out.push(prefix.clone());
        return;
    }
    for i in 0..parts.len() {
        if parts[..i].contains(&parts[i]) {
            continue;
        }
        let mut rest = parts.to_vec();
        prefix.push(rest.remove(i));
        permutations(&rest, prefix, out);
        prefix.pop();
    }
}
fn choose(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }
    let mut value = 1u128;
    for i in 0..k {
        value = value * (n - i) as u128 / (i + 1) as u128;
    }
    usize::try_from(value).unwrap_or(usize::MAX)
}
