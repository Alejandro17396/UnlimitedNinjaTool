//! Exact static complete-Ninja search. Compressed contribution families are independent of the
//! visible structural refinement; all recovery uses counts, never a concrete Cartesian product.
mod count;
mod domain;
mod execution;
mod index;
mod maximum;
mod projection;
mod query;
mod rank;
mod search;
pub use self::domain::{DomainProfile, EffectiveBonus, LocalMechanical, ProfileSignature};
pub use count::*;
pub use execution::*;
pub use index::{CombinedProfile, ConcretePage, ProfilePage};
pub use maximum::*;
pub use projection::Dimension;
pub use query::*;
pub use rank::{OrderOutcome, Rank, SortLimits, SortWork};
pub use search::*;

use std::fmt;
#[derive(Debug, Clone)]
pub struct NinjaGeneratorError {
    pub code: &'static str,
    pub message: String,
}
impl fmt::Display for NinjaGeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}
impl std::error::Error for NinjaGeneratorError {}
type Result<T> = std::result::Result<T, NinjaGeneratorError>;
fn error(code: &'static str, message: impl Into<String>) -> NinjaGeneratorError {
    NinjaGeneratorError {
        code,
        message: message.into(),
    }
}
impl From<crate::EvaluationError> for NinjaGeneratorError {
    fn from(e: crate::EvaluationError) -> Self {
        error("EVALUATION_FAILED", e.0)
    }
}
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct SearchLimits {
    pub preparation: u64,
    pub states: u64,
    pub transitions: u64,
}
impl Default for SearchLimits {
    fn default() -> Self {
        Self {
            preparation: 2_000_000,
            states: 2_000_000,
            transitions: 20_000_000,
        }
    }
}
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Work {
    pub preparation: u64,
    pub states: u64,
    pub transitions: u64,
}
pub(crate) struct Budget {
    limits: SearchLimits,
    pub work: Work,
    exhausted: bool,
    execution: Option<Execution>,
    retained: usize,
}
impl Budget {
    fn new(limits: SearchLimits) -> Self {
        Self {
            limits,
            work: Work::default(),
            exhausted: false,
            execution: None,
            retained: 0,
        }
    }
    fn step(&mut self, kind: u8) -> Result<()> {
        if let Some(execution) = &self.execution {
            execution.step(Some(&self.work))?;
            match kind {
                0 => self.work.preparation += 1,
                1 => self.work.states += 1,
                _ => self.work.transitions += 1,
            }
            return Ok(());
        }
        if self.exhausted {
            return Err(error(
                "WORK_LIMIT_EXCEEDED",
                "The requested index/count was not certified within its work budget",
            ));
        }
        let (n, limit) = match kind {
            0 => (&mut self.work.preparation, self.limits.preparation),
            1 => (&mut self.work.states, self.limits.states),
            _ => (&mut self.work.transitions, self.limits.transitions),
        };
        if *n >= limit {
            self.exhausted = true;
            return Err(error(
                "WORK_LIMIT_EXCEEDED",
                "The requested index/count was not certified within its work budget",
            ));
        }
        *n += 1;
        Ok(())
    }
    fn memory(&self, temporary: usize) -> Result<()> {
        if let Some(execution) = &self.execution {
            execution.memory(self.retained.saturating_add(temporary))?;
        }
        Ok(())
    }
}
