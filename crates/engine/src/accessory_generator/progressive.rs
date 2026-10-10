//! Exact disjoint partitions avoid retaining the whole-query DP. A pause never restarts a walk.
use super::*;
use crate::generator_execution::{Execution, SearchTask};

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
    stats: AccessorySearchStats,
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
    fn snapshot(&self, work: Option<&AccessorySearchStats>) -> RankingUpdate {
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
    pub(super) fn step(&self, work: Option<&AccessorySearchStats>) -> Solved<()> {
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
impl<'a> AccessorySolver<'a> {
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
        let partitions: Vec<u16> = self.classes_by_set[0]
            .iter()
            .enumerate()
            .filter(|(_, classes)| !classes.is_empty())
            .map(|(i, _)| i as u16)
            .collect();
        let run = Run {
            controller,
            pending: Rc::new(RefCell::new(Pending {
                entries: vec![],
                stats: self.initial_stats(),
                shape: self.shape(),
                completed: 0,
                total: partitions.len(),
                phase: "SEARCHING",
            })),
        };
        self.run = Some(run.clone());
        let result = self.progressive_rank(&run, &partitions, limits);
        // Preserve certified earlier partitions if a resource/precision failure ends the worker.
        if result.is_err() {
            let _ = run.controller.flush(run.snapshot(None));
        }
        result
    }
    fn progressive_rank(
        &self,
        run: &Run,
        partitions: &[u16],
        limits: ResourceLimits,
    ) -> Solved<StructuralRanking> {
        run.step(None)?;
        if self.no_complete_loadout() {
            return Ok(StructuralRanking {
                complete: true,
                ..self.empty_ranking()
            });
        }
        // Intern ordering vectors: lax bonus queries have millions of structures but very few
        // different totals. Retain 28 bytes per structure rather than a fixed 16-value vector.
        let mut vectors: Vec<[i64; ORDER_WIDTH]> = vec![];
        let mut ids: FxMap<[i64; ORDER_WIDTH], u32> = FxMap::default();
        let mut entries: Vec<(RankedStructure, u32)> = vec![];
        for &set in partitions {
            let mut dp = Dp::new(
                self,
                WorkCap {
                    states: limits.partition_states,
                    transitions: u64::MAX,
                },
                AccessorySearchStats::default(),
            );
            let part = dp.forward(Restrict::FirstSet(set), None, false, false)?;
            if !part.complete {
                run.pending.borrow_mut().stats.absorb(&dp.stats);
                return Err(GeneratorError::Evaluation("The accessory search reached its partition-state resource limit; remaining combinations are not certified".into()));
            }
            let mut ranked = FxMap::default();
            dp.collect_ranked(&part.finals, &mut ranked)?;
            // No structure belongs to two first-set partitions. Publish a partition only after
            // all its states are examined, so its canonical witness and best vector are final.
            if entries.len().saturating_add(ranked.len()) > limits.structures {
                run.pending.borrow_mut().stats.absorb(&dp.stats);
                return Err(GeneratorError::Evaluation("The accessory search reached its retained-result resource limit; remaining combinations are not certified".into()));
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
                        return Err(GeneratorError::Evaluation("The accessory search reached its ordering-vector resource limit; remaining combinations are not certified".into()));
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
}
