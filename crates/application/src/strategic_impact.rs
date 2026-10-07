//! Phase A application/API over the parallel engine projection (docs/44). No UI/Tauri wiring.
//! The active catalogue and already-built legacy scorer are shared; source-role filtering never
//! rebuilds global bands. Secondary positions are raw ranks, not normalized role bands.
use crate::{
    AppResult,
    catalogue::{CatalogueIdentity, CatalogueSnapshot},
};
use domain::*;
use engine::strategic::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NinjaRoleFilter {
    #[default]
    All,
    Vanguard,
    Assaulter,
    Supporter,
}
impl NinjaRoleFilter {
    pub fn role(self) -> Option<NinjaRole> {
        match self {
            Self::All => None,
            Self::Vanguard => Some(NinjaRole::Vanguard),
            Self::Assaulter => Some(NinjaRole::Assaulter),
            Self::Supporter => Some(NinjaRole::Support),
        }
    }
    fn admits(self, role: NinjaRole) -> bool {
        self.role().is_none_or(|r| r == role)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImpactDiscoveryRequest {
    pub impact: ImpactRequest,
    #[serde(default)]
    pub role: NinjaRoleFilter,
}

/// Comparisons at the same stage policy, availability, Nature policy, beneficiary and opponent.
/// Includes zero contributors; tied ranks are explicit. Raw mid-rank is in [0,1], with no
/// shrinkage, template, ratio guard or band. The role is the *source Ninja's* role.
#[derive(Debug, Clone, Serialize)]
pub struct RoleImpactPosition {
    pub metric: ImpactMetric,
    pub role: NinjaRole,
    pub value: f64,
    pub rank_first: usize,
    pub rank_last: usize,
    pub total_candidates: usize,
    pub raw_midrank_percentile: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct ImpactDiscoveryRow {
    pub projection: StrategicImpactProjection,
    pub within_role: Vec<RoleImpactPosition>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ImpactDiscoveryResponse {
    pub catalogue: CatalogueIdentity,
    pub request: ImpactDiscoveryRequest,
    /// Before the source-role filter; an Ally identical to the source cannot be compared.
    pub comparable_candidates: usize,
    pub results: Vec<ImpactDiscoveryRow>,
}

/// Cache once per active snapshot/stage policy. The caller can share an Arc to its existing
/// scorer using from_scorer; neither role filters nor impact queries rebuild its populations.
pub struct ImpactDiscoveryIndex {
    identity: CatalogueIdentity,
    scorer: Arc<StrategicIndex>,
    projectors: BTreeMap<ContentId, NinjaImpactProjector>,
}
impl ImpactDiscoveryIndex {
    pub fn build(snapshot: &CatalogueSnapshot, stage: DiscoveryStage) -> AppResult<Self> {
        Self::from_scorer(
            snapshot,
            Arc::new(crate::strategic_profiles::strategic_index(
                snapshot,
                stage,
                StrategicConfig::default(),
            )),
        )
    }
    /// `scorer` must originate from this snapshot. Unknown/archived entities are rejected; skipped
    /// extraction remains skipped. This cache is not persisted or attached to Guided Discovery.
    pub fn from_scorer(
        snapshot: &CatalogueSnapshot,
        scorer: Arc<StrategicIndex>,
    ) -> AppResult<Self> {
        let mut projectors = BTreeMap::new();
        for signals in scorer
            .entities()
            .iter()
            .filter(|s| s.entity.kind == EntityKind::Ninja)
        {
            let definition = snapshot
                .contents
                .iter()
                .find_map(|c| match c {
                    Content::NinjaDefinition(n)
                        if n.id == signals.entity.id && !snapshot.is_archived(&n.id) =>
                    {
                        Some(n)
                    }
                    _ => None,
                })
                .ok_or_else(|| format!("Impact scorer/snapshot mismatch: {}", signals.entity.id))?;
            projectors.insert(
                definition.id.clone(),
                NinjaImpactProjector::new(definition, signals, &snapshot.stats)?,
            );
        }
        Ok(Self {
            identity: snapshot.identity(),
            scorer,
            projectors,
        })
    }
    pub fn identity(&self) -> &CatalogueIdentity {
        &self.identity
    }
    pub fn scorer(&self) -> &StrategicIndex {
        &self.scorer
    }
    pub fn project(
        &self,
        id: &ContentId,
        request: &ImpactRequest,
    ) -> AppResult<StrategicImpactProjection> {
        Ok(self
            .projectors
            .get(id)
            .ok_or_else(|| format!("{id} is not in the impact index"))?
            .project_with_coverage(request, &self.scorer)?)
    }
    /// Compatibility/Any: old global scoring followed by a source-role restriction. No new
    /// projection band, thresholds or Team query. Non-Ninja kinds never enter this Ninja API.
    pub fn legacy_ninja_query(
        &self,
        query: &ProfileQuery,
        role: NinjaRoleFilter,
    ) -> AppResult<Vec<QueryMatch>> {
        if !query.kinds.is_empty() && !query.kinds.contains(&EntityKind::Ninja) {
            return Err("A Ninja role query requires Ninja kind".into());
        }
        let mut q = query.clone();
        q.kinds = vec![EntityKind::Ninja];
        Ok(self
            .scorer
            .query(&q)?
            .into_iter()
            .filter(|m| {
                self.projectors
                    .get(&m.entity.id)
                    .is_some_and(|p| role.admits(p.source_role()))
            })
            .collect())
    }
    pub fn discover(&self, request: &ImpactDiscoveryRequest) -> AppResult<ImpactDiscoveryResponse> {
        // All source roles first; a filter must not change ranks or the legacy global benchmark.
        let projections: Vec<_> = self.projectors.iter().filter(|(id, _)| {
            !matches!(&request.impact.recipient, ImpactRecipient::Ally { actor } if actor.character_id == **id)
        }).map(|(_, p)| p.project_with_coverage(&request.impact, &self.scorer))
            .collect::<Result<_, _>>()?;
        let values: Vec<Vec<f64>> = projections
            .iter()
            .map(|p| {
                ImpactMetric::ALL
                    .iter()
                    .map(|m| p.best_for(*m).value)
                    .collect()
            })
            .collect();
        let mut results = vec![];
        for (i, projection) in projections.iter().enumerate() {
            if !request.role.admits(projection.source_role) {
                continue;
            }
            let cohort: Vec<_> = projections
                .iter()
                .enumerate()
                .filter(|(_, p)| p.source_role == projection.source_role)
                .map(|(j, _)| j)
                .collect();
            let within_role = ImpactMetric::ALL
                .iter()
                .enumerate()
                .map(|(m, metric)| {
                    let value = values[i][m];
                    let above = cohort
                        .iter()
                        .filter(|j| values[**j][m] > value + 1e-9)
                        .count();
                    let tied = cohort
                        .iter()
                        .filter(|j| (values[**j][m] - value).abs() < 1e-9)
                        .count();
                    let below = cohort.len() - above - tied;
                    RoleImpactPosition {
                        metric: *metric,
                        role: projection.source_role,
                        value,
                        rank_first: above + 1,
                        rank_last: above + tied,
                        total_candidates: cohort.len(),
                        raw_midrank_percentile: (below as f64 + tied as f64 / 2.0)
                            / cohort.len() as f64,
                    }
                })
                .collect();
            results.push(ImpactDiscoveryRow {
                projection: projection.clone(),
                within_role,
            });
        }
        Ok(ImpactDiscoveryResponse {
            catalogue: self.identity.clone(),
            request: request.clone(),
            comparable_candidates: projections.len(),
            results,
        })
    }
}
