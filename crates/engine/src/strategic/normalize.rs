//! Catalogue-relative normalization (analysis §8.2). A value is compared only with its compatible
//! population (same entity kind, unit, axis, stat family, operation, scope and availability):
//!
//! 1. **Rare capability**: a population with at most `rare_max_contributors` sources gets no
//!    percentile.
//! 2. **Template**: a modal value shared by at least `template_mode_share` of the universe (Mode
//!    template), or a signal present in at least `universal_prevalence` of the universe (Median
//!    template), scores only the excess over that baseline; at or below it the band is `None`.
//! 3. **Mid-rank ECDF** of the (excess) value, shrunk towards 0.5 for small `n`:
//!    `q' = (n·q + n0·0.5) / (n + n0)`.
//! 4. **Magnitude guard**: `ratio = value / median(population)` (always the recorded values, also
//!    for templates). Band = min(band by `q'`, band by ratio); a Tukey upper outlier whose `q'`
//!    reaches Exceptional keeps Exceptional. High needs a ratio strictly above its bound (1.0): the
//!    median value of a population is at most Moderate, whatever its ties make its rank.
//!
//! Every threshold lives in `NormalizationConfig` / `BandThresholds`; nothing here is a fixed
//! cut-off of the catalogue, so bands move when content enters.
use serde::{Deserialize, Serialize};

/// Strategic band. `None` = no contribution (shown as `—`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Band {
    None,
    Minor,
    Moderate,
    High,
    VeryHigh,
    Exceptional,
}
impl Band {
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Minor,
        Self::Moderate,
        Self::High,
        Self::VeryHigh,
        Self::Exceptional,
    ];
    pub fn rank(self) -> u8 {
        self as u8
    }
    pub fn from_rank(rank: u8) -> Self {
        Self::ALL[usize::from(rank.min(5))]
    }
    /// One band higher (Exceptional stays).
    pub fn lifted(self) -> Self {
        Self::from_rank(self.rank() + 1)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "—",
            Self::Minor => "Minor",
            Self::Moderate => "Moderate",
            Self::High => "High",
            Self::VeryHigh => "Very High",
            Self::Exceptional => "Exceptional",
        }
    }
}

/// Lower bounds of Moderate, High, Very High and Exceptional (Minor below the first).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BandThresholds {
    pub percentile: [f64; 4],
    pub ratio: [f64; 4],
}
impl Default for BandThresholds {
    fn default() -> Self {
        Self {
            percentile: [0.35, 0.60, 0.80, 0.93],
            ratio: [0.75, 1.0, 1.25, 1.6],
        }
    }
}
fn band_of(value: f64, bounds: &[f64; 4]) -> Band {
    Band::from_rank(1 + bounds.iter().filter(|b| value >= **b).count() as u8)
}
impl BandThresholds {
    pub fn by_percentile(&self, shrunk: f64) -> Band {
        band_of(shrunk, &self.percentile)
    }
    /// Band by `value / median`. Every bound is inclusive except High's, which must be exceeded
    /// (user decision, docs/42 §8): a value equal to its population's median (ratio 1.0 with the
    /// default bounds) is at most Moderate, however its ties rank it.
    pub fn by_ratio(&self, ratio: f64) -> Band {
        let band = band_of(ratio, &self.ratio);
        if band == Band::High && ratio <= self.ratio[1] + EPS {
            Band::Moderate
        } else {
            band
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NormalizationConfig {
    /// Pseudo-observations at the median used to shrink percentiles of small populations.
    pub shrinkage_n0: f64,
    pub template_mode_share: f64,
    pub universal_prevalence: f64,
    pub rare_max_contributors: usize,
    /// Tukey fence multiplier (Q3 + k·IQR).
    pub tukey_k: f64,
    pub outlier_unlocks_exceptional: bool,
    pub bands: BandThresholds,
}
impl Default for NormalizationConfig {
    fn default() -> Self {
        Self {
            shrinkage_n0: 3.0,
            template_mode_share: 0.60,
            universal_prevalence: 0.80,
            rare_max_contributors: 3,
            tukey_k: 1.5,
            outlier_unlocks_exceptional: true,
            bands: BandThresholds::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TemplateKind {
    /// A modal value most entities share: only the excess over the mode scores.
    Mode,
    /// A signal nearly every entity has: only the deviation above the median scores.
    Median,
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Template {
    pub kind: TemplateKind,
    pub baseline: f64,
    /// Share of the universe holding the baseline (Mode) or contributing at all (Median).
    pub share: f64,
}

fn sorted(mut values: Vec<f64>) -> Vec<f64> {
    values.sort_by(f64::total_cmp);
    values
}
/// Linear-interpolation quantile (type 7) of a sorted, non-empty slice.
pub fn quantile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let h = (sorted.len() - 1) as f64 * p;
    let lo = h.floor() as usize;
    let hi = (lo + 1).min(sorted.len() - 1);
    sorted[lo] + (h - lo as f64) * (sorted[hi] - sorted[lo])
}
/// Mid-rank ECDF: (count below + half the ties) / n.
pub fn mid_rank(value: f64, population: &[f64]) -> f64 {
    if population.is_empty() {
        return 0.5;
    }
    let below = population.iter().filter(|v| **v < value - EPS).count() as f64;
    let ties = population
        .iter()
        .filter(|v| (**v - value).abs() <= EPS)
        .count() as f64;
    (below + 0.5 * ties) / population.len() as f64
}
pub fn shrink(percentile: f64, n: usize, n0: f64) -> f64 {
    (n as f64 * percentile + n0 * 0.5) / (n as f64 + n0)
}
const EPS: f64 = 1e-9;

/// The statistics of one population, computed once.
#[derive(Debug, Clone, Serialize)]
pub struct PopulationStats {
    /// Optional hypothetical zero mass; real contributors/templates remain unchanged.
    #[serde(skip_serializing_if = "is_zero")]
    pub zero_reference_share: f64,
    /// Contributing entities.
    pub n: usize,
    /// Entities of the kind that have this unit at all (denominator of template shares).
    pub universe: usize,
    /// Recorded values, ascending.
    pub values: Vec<f64>,
    pub median: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<Template>,
    /// The values that are scored: the excess over the template, or `values`.
    pub scored: Vec<f64>,
    pub scored_q1: f64,
    pub scored_q3: f64,
}
impl PopulationStats {
    pub fn new(values: Vec<f64>, universe: usize, config: &NormalizationConfig) -> Self {
        let values = sorted(values);
        let n = values.len();
        let universe = universe.max(n);
        let median = quantile(&values, 0.5);
        let template = (n > config.rare_max_contributors && universe > 0)
            .then(|| {
                // The most frequent value; ties keep the smaller value (deterministic).
                let mut best: Option<(f64, usize)> = None;
                let mut i = 0;
                while i < n {
                    let j = values[i..]
                        .iter()
                        .take_while(|v| (**v - values[i]).abs() <= EPS)
                        .count();
                    if best.is_none_or(|(_, c)| j > c) {
                        best = Some((values[i], j));
                    }
                    i += j;
                }
                let (mode, count) = best?;
                let mode_share = count as f64 / universe as f64;
                let prevalence = n as f64 / universe as f64;
                if mode_share >= config.template_mode_share {
                    Some(Template {
                        kind: TemplateKind::Mode,
                        baseline: mode,
                        share: mode_share,
                    })
                } else if prevalence >= config.universal_prevalence {
                    Some(Template {
                        kind: TemplateKind::Median,
                        baseline: median,
                        share: prevalence,
                    })
                } else {
                    None
                }
            })
            .flatten();
        let scored: Vec<f64> = match template {
            Some(t) => values
                .iter()
                .filter(|v| **v > t.baseline + EPS)
                .map(|v| v - t.baseline)
                .collect(),
            None => values.clone(),
        };
        Self {
            zero_reference_share: 0.0,
            n,
            universe,
            median,
            template,
            scored_q1: quantile(&scored, 0.25),
            scored_q3: quantile(&scored, 0.75),
            scored,
            values,
        }
    }

    /// 75% observed contribution / 25% zero reference. Exact rational frequency weights
    /// (three copies per observed value, n zeros) preserve type-7 quantiles. Replicas are
    /// weights, never additional contributors or shrinkage evidence. Real templates survive.
    pub fn with_quarter_zero_reference(mut self) -> Self {
        fn mixture(values: &[f64]) -> Vec<f64> {
            let mut weighted = vec![0.0; values.len()];
            for value in values {
                weighted.extend([*value; 3]);
            }
            sorted(weighted)
        }
        self.zero_reference_share = 0.25;
        self.median = quantile(&mixture(&self.values), 0.5);
        let scored = mixture(&self.scored);
        self.scored_q1 = quantile(&scored, 0.25);
        self.scored_q3 = quantile(&scored, 0.75);
        self
    }

    fn reference_rank(&self, value: f64, values: &[f64]) -> f64 {
        let zero_rank = mid_rank(value, &[0.0]);
        self.zero_reference_share * zero_rank
            + (1.0 - self.zero_reference_share) * mid_rank(value, values)
    }
}

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "outcome", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NormalizationOutcome {
    Scored {
        /// The value compared (the excess for templates).
        scored_value: f64,
        scored_n: usize,
        percentile: f64,
        shrunk_percentile: f64,
        /// `value / median` of the recorded population (the magnitude guard).
        ratio_to_median: f64,
        band_by_percentile: Band,
        band_by_ratio: Band,
        robust_outlier: bool,
    },
    AtOrBelowTemplate {
        baseline: f64,
    },
    /// Too few sources for a meaningful percentile.
    RareCapability,
}
/// How one value compares with its population: everything needed to explain its band.
#[derive(Debug, Clone, Serialize)]
pub struct Normalization {
    pub value: f64,
    pub n: usize,
    pub universe: usize,
    pub population_median: f64,
    /// Mid-rank of the recorded value in the selected reference (detail only).
    pub raw_percentile: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<Template>,
    #[serde(flatten)]
    pub outcome: NormalizationOutcome,
    pub band: Band,
}
impl Normalization {
    pub fn is_rare(&self) -> bool {
        matches!(self.outcome, NormalizationOutcome::RareCapability)
    }
    /// The shrunk percentile used to break ties between equal bands (0 when not scored).
    pub fn strength(&self) -> f64 {
        match self.outcome {
            NormalizationOutcome::Scored {
                shrunk_percentile, ..
            } => shrunk_percentile,
            _ => 0.0,
        }
    }
}

/// Normalize `value` (> 0) against `population`.
pub fn normalize(
    value: f64,
    population: &PopulationStats,
    config: &NormalizationConfig,
) -> Normalization {
    let base = |outcome, band| Normalization {
        value,
        n: population.n,
        universe: population.universe,
        population_median: population.median,
        raw_percentile: population.reference_rank(value, &population.values),
        template: population.template,
        outcome,
        band,
    };
    if population.n <= config.rare_max_contributors {
        return base(NormalizationOutcome::RareCapability, Band::None);
    }
    let scored_value = match population.template {
        Some(t) if value <= t.baseline + EPS => {
            return base(
                NormalizationOutcome::AtOrBelowTemplate {
                    baseline: t.baseline,
                },
                Band::None,
            );
        }
        Some(t) => value - t.baseline,
        None => value,
    };
    // A value from another stage may not be part of the population: compare with itself only.
    let fallback = [scored_value];
    let scored: &[f64] = if population.scored.is_empty() {
        &fallback
    } else {
        &population.scored
    };
    let percentile = population.reference_rank(scored_value, scored);
    let shrunk_percentile = shrink(percentile, scored.len(), config.shrinkage_n0);
    let ratio_to_median = if population.median > 0.0 {
        value / population.median
    } else {
        1.0
    };
    let band_by_percentile = config.bands.by_percentile(shrunk_percentile);
    let band_by_ratio = config.bands.by_ratio(ratio_to_median);
    let iqr = population.scored_q3 - population.scored_q1;
    let robust_outlier =
        iqr > EPS && scored_value > population.scored_q3 + config.tukey_k * iqr + EPS;
    let band = if config.outlier_unlocks_exceptional
        && robust_outlier
        && band_by_percentile == Band::Exceptional
    {
        Band::Exceptional
    } else {
        band_by_percentile.min(band_by_ratio)
    };
    base(
        NormalizationOutcome::Scored {
            scored_value,
            scored_n: scored.len(),
            percentile,
            shrunk_percentile,
            ratio_to_median,
            band_by_percentile,
            band_by_ratio,
            robust_outlier,
        },
        band,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quarter_zero_reference_preserves_real_counts_templates_and_confidence() {
        let p = pop(&[20., 30., 40., 50., 60.], 81);
        let adjusted = p.clone().with_quarter_zero_reference();
        assert_eq!(adjusted.n, p.n);
        assert_eq!(adjusted.universe, p.universe);
        assert_eq!(adjusted.values, p.values);
        assert_eq!(adjusted.scored, p.scored);
        assert_eq!(adjusted.template, p.template);
        assert_eq!(adjusted.median, 30.);
        let n = norm(30., &adjusted);
        let (percentile, shrunk, ratio) = scored(&n);
        assert!((percentile - (0.25 + 0.75 * 0.3)).abs() < EPS);
        assert!((shrunk - shrink(percentile, 5, 3.)).abs() < EPS);
        assert_eq!(ratio, 1.);
        // Quarter zeros are frequency weights, not rounded synthetic entities.
        let mut literal = vec![0.; 5];
        for v in &p.values {
            literal.extend([*v; 3]);
        }
        literal.sort_by(f64::total_cmp);
        assert_eq!(adjusted.scored_q1, quantile(&literal, 0.25));
        assert_eq!(adjusted.scored_q3, quantile(&literal, 0.75));

        let rare = pop(&[20., 30., 40.], 81).with_quarter_zero_reference();
        assert!(norm(40., &rare).is_rare());
        let template = pop(&[40.; 8], 10);
        let adjusted_template = template.clone().with_quarter_zero_reference();
        assert_eq!(template.template, adjusted_template.template);
        assert_eq!(norm(40., &adjusted_template).band, Band::None);
        let empty = pop(&[], 0).with_quarter_zero_reference();
        assert_eq!(empty.median, 0.);
        assert!(norm(40., &empty).is_rare());
    }

    fn pop(values: &[f64], universe: usize) -> PopulationStats {
        PopulationStats::new(values.to_vec(), universe, &NormalizationConfig::default())
    }
    fn norm(value: f64, p: &PopulationStats) -> Normalization {
        normalize(value, p, &NormalizationConfig::default())
    }
    fn scored(n: &Normalization) -> (f64, f64, f64) {
        match n.outcome {
            NormalizationOutcome::Scored {
                percentile,
                shrunk_percentile,
                ratio_to_median,
                ..
            } => (percentile, shrunk_percentile, ratio_to_median),
            _ => panic!("not scored: {n:?}"),
        }
    }

    #[test]
    fn the_median_value_is_never_high_however_its_ties_rank_it() {
        // Like CC Rate to nature allies: a lower tail and most values tied at the median.
        let mut values = vec![20.0; 10];
        values.extend([30.0; 20]);
        values.push(35.0);
        let p = pop(&values, 81);
        assert_eq!(p.median, 30.0);
        let typical = norm(30.0, &p);
        let (_, q, ratio) = scored(&typical);
        assert!(q >= 0.60, "the ties alone would rank it High: {q}");
        assert_eq!(ratio, 1.0);
        assert_eq!(typical.band, Band::Moderate);
        // Just above the median, High is still reachable.
        assert!(norm(35.0, &p).band >= Band::High);
    }

    #[test]
    fn bands_follow_the_configured_thresholds() {
        let t = BandThresholds::default();
        assert_eq!(t.by_percentile(0.0), Band::Minor);
        assert_eq!(t.by_percentile(0.35), Band::Moderate);
        assert_eq!(t.by_percentile(0.79), Band::High);
        assert_eq!(t.by_percentile(0.93), Band::Exceptional);
        assert_eq!(t.by_ratio(0.74), Band::Minor);
        // High needs ratio > 1: the median value itself is at most Moderate.
        assert_eq!(t.by_ratio(1.0), Band::Moderate);
        assert_eq!(t.by_ratio(1.01), Band::High);
        assert_eq!(t.by_ratio(1.25), Band::VeryHigh);
        assert_eq!(t.by_ratio(1.59), Band::VeryHigh);
        assert_eq!(t.by_ratio(1.6), Band::Exceptional);
        let strict = BandThresholds {
            percentile: [0.5, 0.7, 0.9, 0.99],
            ratio: [1.0, 1.5, 2.0, 3.0],
        };
        assert_eq!(strict.by_percentile(0.8), Band::High);
        assert_eq!(strict.by_ratio(1.2), Band::Moderate);
        assert_eq!(Band::VeryHigh.lifted(), Band::Exceptional);
        assert_eq!(Band::Exceptional.lifted(), Band::Exceptional);
    }

    #[test]
    fn mid_rank_handles_ties_and_shrinkage_pulls_small_populations_to_the_middle() {
        let values = [30.0, 30.0, 30.0, 40.0];
        assert_eq!(mid_rank(30.0, &values), 0.375);
        assert_eq!(mid_rank(40.0, &values), 0.875);
        assert_eq!(mid_rank(50.0, &values), 1.0);
        // n = 4, n0 = 3: (4·0.875 + 1.5) / 7
        assert!((shrink(0.875, 4, 3.0) - 5.0 / 7.0).abs() < 1e-12);
        // A large population is barely shrunk.
        assert!((shrink(1.0, 1000, 3.0) - 0.9985).abs() < 1e-3);
        assert_eq!(quantile(&[10.0, 20.0, 30.0, 40.0], 0.5), 25.0);
    }

    #[test]
    fn the_top_of_a_compressed_distribution_is_held_back_by_the_ratio_guard() {
        // Like HP to the team: everybody at 30-40, one 45. Rank says Exceptional, magnitude not.
        let mut values = vec![30.0; 20];
        values.extend([35.0; 10]);
        values.extend([40.0; 25]);
        values.push(45.0);
        let p = pop(&values, 81);
        let n = norm(45.0, &p);
        let (_, q, ratio) = scored(&n);
        assert!(q >= 0.93, "{q}");
        assert!(ratio < 1.6);
        assert_eq!(n.band, Band::VeryHigh);
        // A clear magnitude outlier passes both guards.
        let mut values = vec![25.0; 10];
        values.extend([30.0; 10]);
        values.extend([35.0; 9]);
        values.push(60.0);
        let p = pop(&values, 81);
        assert_eq!(norm(60.0, &p).band, Band::Exceptional);
        // An outlier does not change the band of the others (the ECDF counts it once).
        let without = pop(&values[..29], 81);
        assert_eq!(norm(35.0, &p).band, Band::High);
        assert_eq!(norm(35.0, &p).band, norm(35.0, &without).band);
        // Small populations cannot reach Exceptional by rank alone: the top of 8 is shrunk.
        let p = pop(&[20.0, 25.0, 30.0, 30.0, 30.0, 35.0, 40.0, 60.0], 81);
        let (_, q, ratio) = scored(&norm(60.0, &p));
        assert!(q < 0.93 && ratio >= 1.6);
        assert_eq!(norm(60.0, &p).band, Band::VeryHigh);
    }

    #[test]
    fn template_values_score_only_their_excess() {
        // Like Reflect Resistance: 59 of 81 at 150, one at 170.
        let mut values = vec![150.0; 58];
        values.push(170.0);
        let p = pop(&values, 81);
        let t = p.template.unwrap();
        assert_eq!(t.kind, TemplateKind::Mode);
        assert_eq!(t.baseline, 150.0);
        let at = norm(150.0, &p);
        assert_eq!(at.band, Band::None);
        assert!(matches!(
            at.outcome,
            NormalizationOutcome::AtOrBelowTemplate { .. }
        ));
        // 170 is the only excess: its percentile is the middle, and 170/150 is a small ratio.
        let top = norm(170.0, &p);
        let (pct, _, ratio) = scored(&top);
        assert_eq!(pct, 0.5);
        assert!(ratio < 1.25);
        assert!(top.band <= Band::Moderate, "{:?}", top.band);

        // A universal signal without a dominant mode (like own Avoid Injury): deviation above the
        // median; below it there is no score.
        let mut values = vec![];
        for (v, c) in [(50.0, 4), (55.0, 3), (60.0, 6), (65.0, 6), (70.0, 30)] {
            values.extend(vec![v; c]);
        }
        for (v, c) in [(75.0, 28), (80.0, 3), (85.0, 1)] {
            values.extend(vec![v; c]);
        }
        let p = pop(&values, 81);
        assert_eq!(p.template.unwrap().kind, TemplateKind::Median);
        assert_eq!(norm(55.0, &p).band, Band::None);
        let top = norm(85.0, &p);
        let (_, _, ratio) = scored(&top);
        // 85 / 70 keeps it at High: a +15 deviation is not "Exceptional".
        assert!(ratio < 1.25);
        assert_eq!(top.band, Band::High);
    }

    #[test]
    fn rare_capabilities_get_no_percentile() {
        let p = pop(&[70.0, 50.0], 81);
        let n = norm(70.0, &p);
        assert!(n.is_rare());
        assert_eq!(n.band, Band::None);
        let p = pop(&[25.0, 25.0, 30.0, 35.0], 81);
        assert!(!norm(35.0, &p).is_rare());
        // Configurable.
        let config = NormalizationConfig {
            rare_max_contributors: 1,
            ..Default::default()
        };
        let p = PopulationStats::new(vec![70.0, 50.0], 81, &config);
        assert!(!normalize(70.0, &p, &config).is_rare());
    }

    #[test]
    fn a_value_absent_from_the_population_is_still_compared() {
        let p = pop(&[30.0, 30.0, 40.0, 40.0, 50.0], 81);
        let n = norm(45.0, &p);
        let (pct, _, _) = scored(&n);
        assert_eq!(pct, 0.8);
    }
}
