use super::*;
use crate::{
    LedgerEntry,
    equipment_build::BuildContribution,
    semantic_filter::{ContributionKind, Criterion, aggregable, counts_toward},
    stat_maximum::ExactAmount,
};
use ::domain::*;
#[derive(Debug, Clone, serde::Serialize)]
pub struct Dimension {
    pub criterion: Criterion,
    pub kind: ContributionKind,
}
pub(crate) fn resolve(
    criteria: &[Criterion],
    kinds: &crate::semantic_filter::Kinds,
    stats: &StatCatalogue,
) -> Result<Vec<Dimension>> {
    if criteria.iter().any(|c| !c.value.is_finite()) {
        return Err(error("INVALID_CRITERIA", "Criteria must be finite"));
    }
    criteria
        .iter()
        .map(|c| {
            let kind = crate::semantic_filter::resolve_kind(kinds, c, stats)?.ok_or_else(|| {
                error(
                    "UNSUPPORTED_KIND",
                    format!(
                        "No static contribution type is registered for {}",
                        c.stat_id
                    ),
                )
            })?;
            let mut criterion = c.clone();
            criterion.stat_id = canonical_stat_id(&c.stat_id.0).into();
            Ok(Dimension { criterion, kind })
        })
        .collect()
}
pub(crate) fn project<'a>(
    dimensions: &[Dimension],
    entries: impl Iterator<Item = &'a LedgerEntry>,
) -> Result<ContributionVector> {
    Ok(project_bounded(dimensions, entries)?.0)
}
pub(crate) fn project_bounded<'a>(
    dimensions: &[Dimension],
    entries: impl Iterator<Item = &'a LedgerEntry>,
) -> Result<(ContributionVector, Vec<i64>)> {
    let mut out = zero(dimensions.len());
    let mut magnitude = vec![0i64; dimensions.len()];
    for e in entries.filter(|e| aggregable(e)) {
        let k = ContributionKind::of(e);
        for (i, d) in dimensions.iter().enumerate() {
            if !counts_toward(&e.stat_id, &k, &d.criterion.stat_id, Some(&d.kind)) {
                continue;
            }
            let n = ExactAmount::primitive(e.value)
                .map_err(|_| {
                    error(
                        "UNSUPPORTED_PRECISION",
                        "A projected primitive is outside the exact decimal contract",
                    )
                })?
                .units;
            // Exact binary fractions on the decimal grid have an order-independent canonical f64 sum.
            // Reject other primitives rather than certify equivalence by rounded StageProfile keys.
            if n % 15625 != 0 {
                return Err(error(
                    "UNSUPPORTED_PRECISION",
                    "This projected decimal cannot yet certify canonical accumulation order",
                ));
            }
            out[i].units = out[i]
                .units
                .checked_add(n)
                .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Projected sum overflow"))?;
            out[i].present = true;
            magnitude[i] = magnitude[i]
                .checked_add(
                    n.checked_abs()
                        .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Magnitude overflow"))?,
                )
                .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Magnitude overflow"))?;
        }
    }
    Ok((out, magnitude))
}
pub(crate) fn matches(
    dimensions: &[Dimension],
    mode: crate::semantic_filter::MatchMode,
    total: &ContributionVector,
) -> bool {
    let holds = |i: usize| {
        total[i].present
            && dimensions[i]
                .criterion
                .comparator
                .holds(amount(total[i].units), dimensions[i].criterion.value)
    };
    if dimensions.is_empty() {
        return true;
    }
    match mode {
        crate::semantic_filter::MatchMode::All => (0..dimensions.len()).all(holds),
        crate::semantic_filter::MatchMode::Any => (0..dimensions.len()).any(holds),
    }
}
pub(crate) fn amount(units: i64) -> f64 {
    (units / 15625) as f64 / 64.0
}
pub(crate) fn relevance(
    dimensions: &[Dimension],
    ledger: &[BuildContribution],
    source: crate::accessory_generator::ContributionSource,
) -> Result<bool> {
    use std::collections::BTreeMap;
    let mut elements: BTreeMap<String, Vec<&LedgerEntry>> = BTreeMap::new();
    for b in ledger {
        if source == crate::accessory_generator::ContributionSource::SetBonuses
            && b.source.piece_id.is_some()
        {
            continue;
        }
        elements
            .entry(format!(
                "{:?}/{:?}/{:?}",
                b.source.piece_id, b.source.pair, b.source.threshold
            ))
            .or_default()
            .push(&b.entry);
    }
    for entries in elements.values() {
        let v = project(dimensions, entries.iter().copied())?;
        if dimensions
            .iter()
            .zip(v)
            .any(|(d, n)| match d.criterion.comparator {
                crate::semantic_filter::Comparator::Gte
                | crate::semantic_filter::Comparator::Gt => n.units > 0,
                crate::semantic_filter::Comparator::Lte
                | crate::semantic_filter::Comparator::Lt => n.units < 0,
                crate::semantic_filter::Comparator::Eq => n.units != 0,
            })
        {
            return Ok(true);
        }
    }
    Ok(false)
}
