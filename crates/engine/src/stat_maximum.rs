//! Exact scalar optimization, separate from threshold satisfaction and Generator ranking.
//! Numeric contract: the shortest decimal representation of EVERY participating ledger primitive
//! must be a multiple of 10^-6. No epsilon, profile rounding or float accumulation decides a winner.
//! Values outside this contract and checked arithmetic overflow are UnsupportedObjective.
use super::equipment_build::{
    BuildContribution, BuildSource, Wearer, grant_effects, unbound_wearer,
};
use super::semantic_filter::{
    ContributionKind, Kinds, aggregable, counts_toward, requirement_kinds,
};
use super::*;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SingleStatObjective {
    pub stat_id: StatId,
    pub kind_id: String,
}

/// JSON-safe exact decimal: integer units are strings, never imprecise JavaScript integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize)]
pub struct ExactAmount {
    #[serde(serialize_with = "serialize_units")]
    pub units: i64,
}
fn serialize_units<S: serde::Serializer>(
    units: &i64,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.serialize_str(&units.to_string())
}
impl ExactAmount {
    pub const SCALE: i64 = 1_000_000;
    pub fn decimal(self) -> String {
        let value = i128::from(self.units);
        let abs = value.abs();
        let whole = abs / i128::from(Self::SCALE);
        let fraction = abs % i128::from(Self::SCALE);
        let sign = if value < 0 { "-" } else { "" };
        if fraction == 0 {
            format!("{sign}{whole}")
        } else {
            format!(
                "{sign}{whole}.{}",
                format!("{fraction:06}").trim_end_matches('0')
            )
        }
    }
    pub(crate) fn primitive(value: f64) -> Calc<Self> {
        if !value.is_finite() {
            return Err(Abort::unsupported("Non-finite objective contribution"));
        }
        let decimal = value.to_string();
        let (negative, digits) = decimal
            .strip_prefix('-')
            .map_or((false, decimal.as_str()), |v| (true, v));
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        let fraction = fraction.trim_end_matches('0');
        if fraction.len() > 6
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|c| c.is_ascii_digit())
        {
            return Err(Abort::unsupported(format!(
                "Contribution {decimal} is outside the exact six-decimal contract"
            )));
        }
        let whole: i128 = whole
            .parse()
            .map_err(|_| Abort::unsupported("Objective contribution is out of range"))?;
        let places = fraction.len() as u32;
        let fraction: i128 = if fraction.is_empty() {
            0
        } else {
            fraction
                .parse()
                .map_err(|_| Abort::unsupported("Invalid exact contribution"))?
        };
        let scaled = whole
            .checked_mul(i128::from(Self::SCALE))
            .and_then(|w| w.checked_add(fraction * 10i128.pow(6 - places)))
            .ok_or_else(|| Abort::unsupported("Objective contribution overflow"))?;
        let units = i64::try_from(if negative { -scaled } else { scaled })
            .map_err(|_| Abort::unsupported("Objective contribution overflow"))?;
        Ok(Self { units })
    }
    pub(crate) fn add(self, other: Self) -> Calc<Self> {
        self.units
            .checked_add(other.units)
            .map(|units| Self { units })
            .ok_or_else(|| Abort::unsupported("Exact objective sum overflow"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MaximumStatus {
    Exact,
    NoValidLoadout,
    NoCompatibleContribution,
    UnsupportedObjective,
    WorkLimitExceeded,
}
#[derive(Debug, Clone, Default, Serialize)]
pub struct MaximumWork {
    pub preparation_steps: u64,
    pub local_states: u64,
    pub cover_transitions: u64,
}
#[derive(Debug, Clone, Copy)]
pub struct MaximumLimits {
    pub preparation_steps: u64,
    pub local_states: u64,
    pub cover_transitions: u64,
}
impl Default for MaximumLimits {
    fn default() -> Self {
        Self {
            preparation_steps: 2_000_000,
            local_states: 2_000_000,
            cover_transitions: 5_000_000,
        }
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct MaximumPoolInfo {
    /// A deterministic non-cryptographic identity of normalized candidates (not a security hash).
    pub identity: String,
    pub candidate_count: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct MaximumResult<W> {
    pub status: MaximumStatus,
    pub objective: SingleStatObjective,
    pub resolved_kind: Option<ContributionKind>,
    pub maximum: Option<ExactAmount>,
    pub witness: Option<W>,
    pub contribution_parts: Vec<MaximumContributionPart>,
    pub pool: MaximumPoolInfo,
    pub work: MaximumWork,
    pub reason: Option<String>,
}
/// Preserve the ledger's actual stat, including generic Attack, while projecting to the objective.
#[derive(Debug, Clone, Serialize)]
pub struct MaximumContributionPart {
    pub source: BuildSource,
    pub effect_id: Option<EffectId>,
    pub stat_id: StatId,
    pub kind: ContributionKind,
    pub amount: ExactAmount,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaximumError {
    InvalidPool(String),
    InvalidScope(String),
    Evaluation(String),
}
impl std::fmt::Display for MaximumError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPool(v) | Self::InvalidScope(v) | Self::Evaluation(v) => f.write_str(v),
        }
    }
}
impl std::error::Error for MaximumError {}
pub type MaximumResultOrError<W> = std::result::Result<MaximumResult<W>, MaximumError>;
pub(crate) enum Abort {
    Unsupported(String),
    Limit,
    Error(MaximumError),
}
impl Abort {
    pub(crate) fn unsupported(v: impl Into<String>) -> Self {
        Self::Unsupported(v.into())
    }
}
impl From<EvaluationError> for Abort {
    fn from(v: EvaluationError) -> Self {
        Self::Error(MaximumError::Evaluation(v.0))
    }
}
pub(crate) type Calc<T> = std::result::Result<T, Abort>;

pub(crate) struct Budget {
    pub work: MaximumWork,
    limits: MaximumLimits,
}
impl Budget {
    pub(crate) fn new(limits: MaximumLimits) -> Self {
        Self {
            work: MaximumWork::default(),
            limits,
        }
    }
    pub(crate) fn prepare(&mut self) -> Calc<()> {
        Self::step(
            &mut self.work.preparation_steps,
            self.limits.preparation_steps,
        )
    }
    pub(crate) fn prepare_many(&mut self, count: u64) -> Calc<()> {
        let total = self
            .work
            .preparation_steps
            .checked_add(count)
            .ok_or(Abort::Limit)?;
        if total > self.limits.preparation_steps {
            return Err(Abort::Limit);
        }
        self.work.preparation_steps = total;
        Ok(())
    }
    pub(crate) fn local(&mut self) -> Calc<()> {
        Self::step(&mut self.work.local_states, self.limits.local_states)
    }
    fn transition(&mut self) -> Calc<()> {
        Self::step(
            &mut self.work.cover_transitions,
            self.limits.cover_transitions,
        )
    }
    fn step(count: &mut u64, limit: u64) -> Calc<()> {
        if *count >= limit {
            return Err(Abort::Limit);
        }
        *count += 1;
        Ok(())
    }
}
pub(crate) struct Projection {
    pub stat: StatId,
    pub kind: ContributionKind,
}
impl Projection {
    pub(crate) fn resolve(
        objective: &SingleStatObjective,
        kinds: &Kinds,
        stats: &StatCatalogue,
    ) -> Calc<Self> {
        let stat = StatId(canonical_stat_id(&objective.stat_id.0).into());
        if !stats.stats.iter().any(|s| s.id == stat) {
            return Err(Abort::unsupported(format!("Unknown stat {stat}")));
        }
        let available = requirement_kinds(kinds);
        let kind = available
            .get(&stat)
            .into_iter()
            .flatten()
            .find(|k| k.id() == objective.kind_id)
            .or_else(|| {
                kinds
                    .values()
                    .flatten()
                    .find(|k| k.id() == objective.kind_id)
            })
            .cloned()
            .ok_or_else(|| Abort::unsupported("Unknown or non-additive contribution type"))?;
        Ok(Self { stat, kind })
    }
    pub(crate) fn entries<'a>(
        &self,
        entries: impl Iterator<Item = &'a LedgerEntry>,
    ) -> Calc<Tally> {
        let mut t = Tally::default();
        for entry in entries {
            if aggregable(entry)
                && counts_toward(
                    &entry.stat_id,
                    &ContributionKind::of(entry),
                    &self.stat,
                    Some(&self.kind),
                )
            {
                t.amount = t.amount.add(ExactAmount::primitive(entry.value)?)?;
                t.present = true;
            }
        }
        Ok(t)
    }
    pub(crate) fn ledger(
        &self,
        ledger: &[BuildContribution],
        pieces: bool,
    ) -> Calc<(Tally, Vec<MaximumContributionPart>)> {
        let selected: Vec<_> = ledger
            .iter()
            .filter(|c| {
                (pieces || c.source.piece_id.is_none())
                    && aggregable(&c.entry)
                    && counts_toward(
                        &c.entry.stat_id,
                        &ContributionKind::of(&c.entry),
                        &self.stat,
                        Some(&self.kind),
                    )
            })
            .collect();
        let tally = self.entries(selected.iter().map(|c| &c.entry))?;
        let parts = selected
            .iter()
            .map(|c| {
                Ok(MaximumContributionPart {
                    source: c.source.clone(),
                    effect_id: c.entry.source_effect_id.clone(),
                    stat_id: c.entry.stat_id.clone(),
                    kind: ContributionKind::of(&c.entry),
                    amount: ExactAmount::primitive(c.entry.value)?,
                })
            })
            .collect::<Calc<Vec<_>>>()?;
        Ok((tally, parts))
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Tally {
    pub amount: ExactAmount,
    pub present: bool,
}
impl Tally {
    pub(crate) fn add(self, other: Self) -> Calc<Self> {
        Ok(Self {
            amount: self.amount.add(other.amount)?,
            present: self.present || other.present,
        })
    }
}

pub(crate) fn bonus_ledger(
    owner_kind: &str,
    set: &ContentId,
    stage: &Stage,
    threshold: usize,
    pair: Option<AttributeFamily>,
    effects: &[Effect],
) -> Vec<BuildContribution> {
    let owner = unbound_wearer(owner_kind);
    let mut out = EvaluationResult::default();
    let mut ledger = vec![];
    let mut conditional = vec![];
    let source = BuildSource {
        set_id: set.clone(),
        stage: stage.clone(),
        piece_id: None,
        threshold: Some(threshold),
        pair,
    };
    grant_effects(
        set,
        Wearer::unbound(&owner),
        effects,
        &source,
        &mut out,
        &mut ledger,
        &mut conditional,
    );
    ledger
}
pub fn describe_pool<T: Serialize>(pool: &[T]) -> MaximumPoolInfo {
    let mut selections: Vec<_> = pool
        .iter()
        .map(|s| serde_json::to_string(s).expect("Selections serialize"))
        .collect();
    selections.sort();
    selections.dedup();
    let bytes = serde_json::to_vec(&selections).expect("Selections serialize");
    let hash = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    });
    MaximumPoolInfo {
        identity: format!("candidates-fnv1a64:{hash:016x}"),
        candidate_count: selections.len(),
    }
}
pub(crate) use describe_pool as identity;
pub(crate) fn response<W>(
    objective: &SingleStatObjective,
    pool: MaximumPoolInfo,
    kind: Option<ContributionKind>,
    work: MaximumWork,
    calculation: Calc<Option<(W, Tally, Vec<MaximumContributionPart>)>>,
    valid: bool,
) -> MaximumResultOrError<W> {
    let (status, maximum, witness, parts, reason) = match calculation {
        Ok(Some((w, t, p))) => (MaximumStatus::Exact, Some(t.amount), Some(w), p, None),
        Ok(None) => (
            if valid {
                MaximumStatus::NoCompatibleContribution
            } else {
                MaximumStatus::NoValidLoadout
            },
            None,
            None,
            vec![],
            None,
        ),
        Err(Abort::Unsupported(r)) => (
            MaximumStatus::UnsupportedObjective,
            None,
            None,
            vec![],
            Some(r),
        ),
        Err(Abort::Limit) => (
            MaximumStatus::WorkLimitExceeded,
            None,
            None,
            vec![],
            Some("The exact search exceeded its work limit; no maximum was certified".into()),
        ),
        Err(Abort::Error(e)) => return Err(e),
    };
    Ok(MaximumResult {
        status,
        objective: objective.clone(),
        resolved_kind: kind,
        maximum,
        witness,
        contribution_parts: parts,
        pool,
        work,
        reason,
    })
}

/// Local witnesses use global indices in canonical per-slot candidate order. Missing slots carry
/// usize::MAX. Comparing paths makes all merges deterministic; progression is not another objective.
#[derive(Clone)]
pub(crate) struct Cell<const D: usize> {
    pub tally: Tally,
    pub path: [usize; D],
}
pub(crate) fn retain<const D: usize>(old: &mut Option<Cell<D>>, new: Cell<D>) {
    if old.as_ref().is_none_or(|v| {
        new.tally.amount > v.tally.amount
            || (new.tally.amount == v.tally.amount && new.path < v.path)
    }) {
        *old = Some(new)
    }
}
pub(crate) fn normalize_compositions(
    compositions: &[Vec<usize>],
) -> std::result::Result<Vec<Vec<usize>>, MaximumError> {
    let mut out = compositions.to_vec();
    for c in &mut out {
        c.sort_unstable_by(|a, b| b.cmp(a));
        if c.is_empty()
            || c.contains(&0)
            || c.iter().try_fold(0usize, |sum, n| sum.checked_add(*n)) != Some(6)
        {
            return Err(MaximumError::InvalidScope(
                "A composition must divide six slots into positive parts".into(),
            ));
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}
/// Process each set ONCE. Local tables contain its complete contribution to its assigned subset,
/// including any mandatory bonuses. Do not combine two local rows of the same set.
pub(crate) fn cover<const D: usize, const U: usize>(
    tables: Vec<Vec<Option<Cell<D>>>>,
    compositions: &[Vec<usize>],
    budget: &mut Budget,
) -> Calc<(Option<Cell<D>>, bool)> {
    let size = 1 << U;
    let signatures = !compositions.is_empty();
    let mut dp = BTreeMap::<(usize, Vec<usize>, bool), Cell<D>>::new();
    dp.insert(
        (0, vec![], false),
        Cell {
            tally: Tally::default(),
            path: [usize::MAX; D],
        },
    );
    for table in tables {
        let mut next = dp.clone();
        for ((mask, signature, _), previous) in &dp {
            let mut sub = (size - 1) ^ mask;
            while sub != 0 {
                let mut sig = signature.clone();
                if signatures {
                    sig.push(sub.count_ones() as usize);
                    sig.sort_unstable_by(|a, b| b.cmp(a));
                    if !compositions
                        .iter()
                        .any(|c| sig.len() <= c.len() && sig.iter().zip(c).all(|(a, b)| a <= b))
                    {
                        sub = (sub - 1) & ((size - 1) ^ mask);
                        continue;
                    }
                }
                for present in 0..2 {
                    let Some(local) = &table[2 * sub + present] else {
                        continue;
                    };
                    budget.transition()?;
                    let tally = previous.tally.add(local.tally)?;
                    let mut path = previous.path;
                    for (d, slot) in path.iter_mut().enumerate() {
                        if sub & (1 << (d / (D / U))) != 0 {
                            *slot = local.path[d]
                        }
                    }
                    let key = (mask | sub, sig.clone(), tally.present);
                    let candidate = Cell { tally, path };
                    match next.entry(key) {
                        std::collections::btree_map::Entry::Vacant(v) => {
                            v.insert(candidate);
                        }
                        std::collections::btree_map::Entry::Occupied(mut v) => {
                            if candidate.tally.amount > v.get().tally.amount
                                || (candidate.tally.amount == v.get().tally.amount
                                    && candidate.path < v.get().path)
                            {
                                v.insert(candidate);
                            }
                        }
                    }
                }
                sub = (sub - 1) & ((size - 1) ^ mask);
            }
        }
        dp = next;
    }
    let mut best = None;
    let mut valid = false;
    for ((mask, signature, present), cell) in dp {
        if mask == size - 1 && (!signatures || compositions.contains(&signature)) {
            valid = true;
            if present {
                retain(&mut best, cell)
            }
        }
    }
    Ok((best, valid))
}

#[cfg(test)]
mod numeric_tests {
    use super::*;
    fn amount(value: f64) -> ExactAmount {
        ExactAmount::primitive(value).unwrap_or_else(|_| panic!("unsupported {value}"))
    }
    #[test]
    fn decimal_grid_checked_arithmetic_and_safe_json() {
        assert_eq!(
            amount(0.1)
                .add(amount(0.2))
                .unwrap_or_else(|_| panic!("sum"))
                .units,
            300_000
        );
        assert_eq!(amount(-0.000001).decimal(), "-0.000001");
        assert_eq!(amount(8.000001).units, 8_000_001);
        assert_eq!(amount(-0.0).units, 0);
        for v in [0.0000001, 1.2345678, f64::NAN, f64::INFINITY, 1e20] {
            assert!(matches!(
                ExactAmount::primitive(v),
                Err(Abort::Unsupported(_))
            ));
        }
        assert!(matches!(
            ExactAmount { units: i64::MAX }.add(ExactAmount { units: 1 }),
            Err(Abort::Unsupported(_))
        ));
        assert_eq!(
            serde_json::to_value(ExactAmount { units: i64::MAX }).unwrap()["units"],
            i64::MAX.to_string()
        );
        assert_eq!(
            ExactAmount { units: i64::MIN }.decimal(),
            "-9223372036854.775808"
        );
    }
}
