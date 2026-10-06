//! Multi-profile queries ("TANKING + ANTI_CONTROL"), ready for Guided Discovery. Semantics: AND —
//! every selected profile must reach `min_band` ([`DEFAULT_QUERY_MIN_BAND`] = MODERATE by default;
//! the caller may ask for HIGH). Results are ordered by the weakest selected profile (bottleneck),
//! then the sum of bands, then the peak.
//!
//! The query filter is NOT the hybrid label: a "hybrid" is two or more profiles at
//! `StrategicConfig::hybrid_min_band` ([`DEFAULT_HYBRID_MIN_BAND`] = HIGH). The two thresholds are
//! independent and neither changes the other.
use super::model::*;
use super::normalize::Band;
use super::profile::*;
use crate::*;
use serde::Deserialize;

/// Default minimum band of every selected profile in a `ProfileQuery` (AND filter).
pub const DEFAULT_QUERY_MIN_BAND: Band = Band::Moderate;
fn default_query_min_band() -> Band {
    DEFAULT_QUERY_MIN_BAND
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileQuery {
    pub profiles: Vec<StrategicProfile>,
    /// The AND filter: every selected profile must reach it. Default MODERATE; independent of the
    /// hybrid label threshold.
    #[serde(default = "default_query_min_band")]
    pub min_band: Band,
    #[serde(default)]
    pub request: ProfileRequest,
    /// Empty = every entity kind.
    #[serde(default)]
    pub kinds: Vec<EntityKind>,
}
impl ProfileQuery {
    pub fn new(profiles: impl IntoIterator<Item = StrategicProfile>) -> Self {
        Self {
            profiles: profiles.into_iter().collect(),
            min_band: DEFAULT_QUERY_MIN_BAND,
            request: ProfileRequest::default(),
            kinds: vec![],
        }
    }
    pub fn with_min_band(mut self, band: Band) -> Self {
        self.min_band = band;
        self
    }
    fn validate(&self) -> Result<Vec<StrategicProfile>> {
        let mut profiles = self.profiles.clone();
        profiles.sort();
        profiles.dedup();
        if profiles.is_empty() {
            return Err(invalid("A profile query needs at least one profile"));
        }
        if self.min_band == Band::None {
            return Err(invalid(
                "The minimum band of a profile query must be at least Minor",
            ));
        }
        Ok(profiles)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ProfileBand {
    pub profile: StrategicProfile,
    pub band: Band,
}
#[derive(Debug, Clone, Serialize)]
pub struct QueryMatch {
    pub entity: EntityRef,
    pub stage: Stage,
    pub bands: Vec<ProfileBand>,
    /// The weakest selected profile.
    pub bottleneck: Band,
    pub band_sum: u32,
    pub peak: Band,
}

/// Whether one profile matches the query, and how it ranks.
pub fn match_profile(profile: &EntityProfile, query: &ProfileQuery) -> Result<Option<QueryMatch>> {
    let profiles = query.validate()?;
    if !query.kinds.is_empty() && !query.kinds.contains(&profile.entity.kind) {
        return Ok(None);
    }
    let bands: Vec<ProfileBand> = profiles
        .iter()
        .map(|p| ProfileBand {
            profile: *p,
            band: profile.band(*p),
        })
        .collect();
    let bottleneck = bands.iter().map(|b| b.band).min().unwrap_or(Band::None);
    if bottleneck < query.min_band {
        return Ok(None);
    }
    Ok(Some(QueryMatch {
        entity: profile.entity.clone(),
        stage: profile.stage.clone(),
        band_sum: bands.iter().map(|b| u32::from(b.band.rank())).sum(),
        peak: bands.iter().map(|b| b.band).max().unwrap_or(Band::None),
        bottleneck,
        bands,
    }))
}
/// Bottleneck, then sum, then peak (all descending), then name and id for a stable order.
pub fn rank_matches(matches: &mut [QueryMatch]) {
    matches.sort_by(|a, b| {
        b.bottleneck
            .cmp(&a.bottleneck)
            .then(b.band_sum.cmp(&a.band_sum))
            .then(b.peak.cmp(&a.peak))
            .then(a.entity.name.cmp(&b.entity.name))
            .then(a.entity.id.cmp(&b.entity.id))
    });
}
impl StrategicIndex {
    pub fn query(&self, query: &ProfileQuery) -> Result<Vec<QueryMatch>> {
        query.validate()?;
        let mut matches = vec![];
        for entity in self.entities() {
            if !query.kinds.is_empty() && !query.kinds.contains(&entity.entity.kind) {
                continue;
            }
            let profile = self.evaluate(entity, &query.request);
            if let Some(m) = match_profile(&profile, query)? {
                matches.push(m);
            }
        }
        rank_matches(&mut matches);
        Ok(matches)
    }
}
