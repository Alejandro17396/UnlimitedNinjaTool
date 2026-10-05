//! Ninja Maximum as a read-only use case: the exact maximum of one stat over the candidate universe
//! a Ninja Generator query selects (Ninjas, Awakenings, Natures, Equipment and Accessory pools,
//! compositions, Accessory scope, source and relevance), WITHOUT the query's requirements, and a
//! witness build that reaches it. The engine decides everything (`engine::ninja_generator::
//! maximize_ninja`); this module resolves the Candidate Sources into explicit pools, calls it and
//! formats the answer. Nothing is stored, no search session is involved and the catalogue is
//! only read through the shared immutable snapshot.
use crate::{
    AppResult,
    candidate_source::CandidateSource,
    catalogue::CatalogueSnapshot,
    equipment_build::{enum_text, stat_name},
    ninja_build::{NinjaBuildDto, evaluate_build},
    ninja_generator::{
        NinjaSelection, SnapshotRepository, SourcedQuery, SourcesDto, catalogue, resolve_query,
    },
    presentation,
    semantic_filter::kind_label,
    user_data::CollectionRepository,
};
use domain::*;
use engine::{
    accessory_generator::{ContributionSource, Relevance},
    accessory_maximum::RelevanceCriterion,
    ninja_build::ContributionSource as Origin,
    ninja_generator::{
        AccessorySearchScope, NinjaMaximumScope, NinjaUniverse, RelevanceBasis, SearchCatalogue,
        SearchLimits, maximize_ninja,
    },
    semantic_filter::{ContributionKind, MatchMode},
    stat_maximum::{ExactAmount, MaximumStatus, MaximumWork, SingleStatObjective},
};
use serde::{Deserialize, Serialize};
use std::{sync::Arc, time::Instant};

/// The universe of a Ninja Maximum with each pool given as a Candidate Source: a Ninja Generator
/// query without its criteria and ALL/ANY, plus the directions Every-set-contributes reads.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcedScope {
    #[serde(default)]
    pub opponent: Option<OpponentScope>,
    pub ninjas: NinjaSelection,
    #[serde(default)]
    pub equipment_candidates: CandidateSource,
    #[serde(default)]
    pub accessory_candidates: CandidateSource,
    pub compositions: Vec<Vec<usize>>,
    pub accessory_scope: AccessorySearchScope,
    pub accessory_source: ContributionSource,
    pub accessory_relevance: Relevance,
    /// Direction and type only; thresholds never constrain a Maximum. Empty: the objective itself.
    #[serde(default)]
    pub relevance_criteria: Vec<RelevanceCriterion>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NinjaMaximumRequest {
    pub objective: SingleStatObjective,
    pub scope: SourcedScope,
}
/// The explicit universe a request resolved to, and where each side came from.
pub struct ResolvedScope {
    pub scope: NinjaMaximumScope,
    pub sources: SourcesDto,
}
/// Resolves every Candidate Source and restriction into explicit pools: the Collections are read
/// here and nowhere else, before the engine prepares anything combinatorial. The rules are the
/// Generator's own (`Source ∩ Role ∩ Manual` for Ninjas; a side without candidates fails with
/// `POOL_EMPTY`), by construction: the Generator's resolution is what runs.
pub fn resolve_scope(
    snapshot: &CatalogueSnapshot,
    collections: &(impl CollectionRepository + ?Sized),
    scope: &SourcedScope,
) -> AppResult<ResolvedScope> {
    let resolved = resolve_query(
        snapshot,
        collections,
        &SourcedQuery {
            opponent: scope.opponent,
            ninjas: scope.ninjas.clone(),
            equipment_candidates: scope.equipment_candidates.clone(),
            accessory_candidates: scope.accessory_candidates.clone(),
            compositions: scope.compositions.clone(),
            accessory_scope: scope.accessory_scope,
            accessory_source: scope.accessory_source,
            accessory_relevance: scope.accessory_relevance,
            // A Maximum has no requirements: these two are never read.
            match_mode: MatchMode::All,
            criteria: vec![],
        },
    )?;
    let q = resolved.query;
    Ok(ResolvedScope {
        scope: NinjaMaximumScope {
            ninjas: q.ninjas,
            equipment: q.equipment,
            accessories: q.accessories,
            compositions: q.compositions,
            accessory_scope: q.accessory_scope,
            accessory_source: q.accessory_source,
            accessory_relevance: q.accessory_relevance,
            relevance_criteria: scope.relevance_criteria.clone(),
            opponent: q.opponent,
        },
        sources: resolved.sources,
    })
}

#[derive(Debug, Serialize)]
pub struct NinjaWitnessDto {
    /// The exact, reproducible build: Ninja, Awakening, Nature, opponent and both loadouts.
    pub build: ManualNinjaBuild,
    /// The Ninja Builder's own read-only evaluation of it.
    pub evaluation: NinjaBuildDto,
}
#[derive(Debug, Serialize)]
pub struct NinjaBreakdownDto {
    pub ninja: String,
    pub equipment: String,
    pub accessories: String,
}
#[derive(Debug, Serialize)]
pub struct NinjaContributionDto {
    /// `NINJA`, `EQUIPMENT` or `ACCESSORY`.
    pub origin: &'static str,
    pub label: String,
    pub stat: String,
    pub value: String,
    pub amount: ExactAmount,
}
#[derive(Debug, Serialize)]
pub struct NinjaMaximumDto {
    pub status: MaximumStatus,
    pub objective: SingleStatObjective,
    pub stat_label: String,
    pub resolved_kind: Option<ContributionKind>,
    pub kind_label: Option<String>,
    /// Only with `EXACT`: exact integer units at `scale` (a decimal string, never a JS number).
    pub maximum: Option<ExactAmount>,
    pub scale: i64,
    pub maximum_text: Option<String>,
    pub witness: Option<NinjaWitnessDto>,
    pub breakdown: Option<NinjaBreakdownDto>,
    pub contributions: Vec<NinjaContributionDto>,
    pub scope_label: String,
    /// Where each side of the universe came from, for presentation.
    pub sources: SourcesDto,
    pub universe: NinjaUniverse,
    pub relevance_basis: RelevanceBasis,
    /// The numeric contract this engine certifies under. Not the Equipment/Accessory Maximum's:
    /// every projected primitive must lie on the binary grid (multiples of 1/64).
    pub precision: &'static str,
    pub reason: Option<String>,
    pub work: MaximumWork,
    pub elapsed_ms: u64,
}

fn text(kind: &Option<ContributionKind>, amount: ExactAmount, signed: bool) -> String {
    let percent = kind.as_ref().is_some_and(|k| {
        matches!(
            k.operation,
            Operation::AddPercentPoints | Operation::ReducePercentPoints
        )
    });
    let decimal = amount.decimal();
    let body = if signed && amount.units >= 0 {
        format!("+{decimal}")
    } else {
        decimal
    };
    if percent { format!("{body}%") } else { body }
}
fn set_name(snapshot: &CatalogueSnapshot, id: &ContentId) -> String {
    snapshot
        .contents
        .iter()
        .find_map(|c| match c {
            Content::EquipmentSetDefinition(d) if d.id == *id => Some(d.name.clone()),
            Content::AccessorySetDefinition(d) if d.id == *id => Some(d.name.clone()),
            _ => None,
        })
        .unwrap_or_else(|| id.0.clone())
}
fn ability_label(ability: &engine::NinjaAbility) -> String {
    use engine::NinjaAbility::*;
    match ability {
        Talent => "Talent".into(),
        TalentAwakening { stage, .. } => {
            format!("Talent · {}", crate::preview::stage_label(stage))
        }
        NormalAttack { .. } => "Normal attack".into(),
        Skill { skill_id } => format!("Skill {skill_id}"),
    }
}
fn origin_label(snapshot: &CatalogueSnapshot, origin: &Origin) -> (&'static str, String) {
    let gear = |source: &engine::equipment_build::BuildSource| {
        let what = match (&source.piece_id, source.pair, source.threshold) {
            (Some(piece), _, _) => piece.0.clone(),
            (None, Some(family), _) => {
                format!("{} pair", presentation::label(&enum_text(&family)))
            }
            (None, None, Some(threshold)) => format!("{threshold}-piece bonus"),
            (None, None, None) => "bonus".into(),
        };
        format!(
            "{} {} {what}",
            set_name(snapshot, &source.set_id),
            crate::preview::stage_label(&source.stage)
        )
    };
    match origin {
        Origin::Ninja(provenance) => (
            "NINJA",
            format!(
                "{} · {}",
                snapshot
                    .contents
                    .iter()
                    .find_map(|c| match c {
                        Content::NinjaDefinition(d) if d.id == provenance.ninja_id =>
                            Some(d.name.clone()),
                        _ => None,
                    })
                    .unwrap_or_else(|| provenance.ninja_id.0.clone()),
                ability_label(&provenance.ability)
            ),
        ),
        Origin::Equipment(source) => ("EQUIPMENT", gear(source)),
        Origin::Accessory(source) => ("ACCESSORY", gear(source)),
    }
}
fn scope_label(resolved: &ResolvedScope) -> String {
    let s = &resolved.scope;
    let compositions = s
        .compositions
        .iter()
        .map(|c| {
            c.iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(" + ")
        })
        .collect::<Vec<_>>()
        .join(" / ");
    format!(
        "Ninjas {} · Equipment {} ({compositions}) · Accessories {} · {} · {} · {}",
        resolved.sources.ninja_source.label,
        resolved.sources.equipment.label,
        resolved.sources.accessories.label,
        match s.accessory_scope {
            AccessorySearchScope::ActivePairs => "Active Pairs",
            AccessorySearchScope::AllComplete => "All complete loadouts",
        },
        match s.accessory_source {
            ContributionSource::SetBonuses => "Set bonuses",
            ContributionSource::TotalAccessory => "Total Accessories",
        },
        match s.accessory_relevance {
            Relevance::AnyValid => "Any valid combination",
            Relevance::EverySetContributes => "Every set contributes",
        }
    )
}

/// The maximum over a resolved universe, with the Ninja Builder's evaluation of the witness.
pub fn maximize(
    snapshot: &Arc<CatalogueSnapshot>,
    objective: &SingleStatObjective,
    resolved: &ResolvedScope,
) -> AppResult<NinjaMaximumDto> {
    maximize_with_limits(snapshot, objective, resolved, SearchLimits::default())
}
pub fn maximize_with_limits(
    snapshot: &Arc<CatalogueSnapshot>,
    objective: &SingleStatObjective,
    resolved: &ResolvedScope,
    limits: SearchLimits,
) -> AppResult<NinjaMaximumDto> {
    let started = Instant::now();
    let (n, e, a) = catalogue(snapshot);
    let raw = maximize_ninja(
        objective,
        &resolved.scope,
        &SearchCatalogue {
            ninjas: &n,
            equipment: &e,
            accessories: &a,
            stats: &snapshot.stats,
        },
        limits,
    )?;
    let kind = raw.resolved_kind.clone();
    let witness = raw
        .witness
        .as_ref()
        .map(|w| -> AppResult<NinjaWitnessDto> {
            let repository = SnapshotRepository(snapshot.clone());
            Ok(NinjaWitnessDto {
                evaluation: evaluate_build(&repository, &w.build)?,
                build: w.build.clone(),
            })
        })
        .transpose()?;
    let breakdown = raw.breakdown.as_ref().map(|b| NinjaBreakdownDto {
        ninja: text(&kind, b.ninja, true),
        equipment: text(&kind, b.equipment, true),
        accessories: text(&kind, b.accessories, true),
    });
    let contributions = raw
        .contribution_parts
        .iter()
        .map(|p| {
            let (origin, label) = origin_label(snapshot, &p.source);
            NinjaContributionDto {
                origin,
                label,
                stat: stat_name(&p.stat_id, &snapshot.stats),
                value: text(&Some(p.kind.clone()), p.amount, true),
                amount: p.amount,
            }
        })
        .collect();
    let stat_label = stat_name(
        &StatId(canonical_stat_id(&raw.objective.stat_id.0).into()),
        &snapshot.stats,
    );
    Ok(NinjaMaximumDto {
        status: raw.status,
        stat_label,
        kind_label: kind.as_ref().map(kind_label),
        maximum_text: raw.maximum.map(|m| text(&kind, m, false)),
        resolved_kind: kind,
        maximum: raw.maximum,
        scale: ExactAmount::SCALE,
        objective: raw.objective,
        witness,
        breakdown,
        contributions,
        scope_label: scope_label(resolved),
        sources: resolved.sources.clone(),
        universe: raw.universe,
        relevance_basis: raw.relevance_basis,
        precision: "NINJA_BINARY_GRID_1_64",
        reason: raw.reason,
        work: raw.work,
        elapsed_ms: started.elapsed().as_millis() as u64,
    })
}
