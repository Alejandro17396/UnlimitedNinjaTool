//! Candidate sources and effective pools (Generation Pools).
//!
//! A Generator search starts from a CANDIDATE SOURCE: `All` (the whole catalogue, exactly as
//! before Collections existed) or one Collection. Resolving it is an application concern: this
//! module reads the user's Collection and the CURRENT catalogue and produces the explicit pool
//! the engine receives, so the engine never learns about Collections, names or storage.
//!
//! ```text
//! Collection (persistent, by value)  ->  Candidate source  ->  resolution (this module)
//!   ->  FROZEN POOL (sets and stages, sorted)  ->  explicit selections  ->  engine
//! ```
//!
//! A search freezes the pool it used. The frozen pool is a compact, canonical description (the
//! sets and the stages that were allowed), not a reference to the Collection: renaming, editing
//! or deleting the Collection afterwards cannot change a search that already started, and every
//! later request of that search (pages, variants, a rebuilt session, a Maximum) carries the frozen
//! pool back and expands it against the same catalogue.
//!
//! Members the catalogue cannot resolve are reported, never repaired: they stay in the Collection,
//! are not used by the search, and are used again as soon as a catalogue can resolve them. A
//! Collection with no usable member never becomes `All`: it fails with `POOL_EMPTY`.
use crate::{
    AppResult,
    accessory_build::sets as accessory_sets,
    catalogue::CatalogueSnapshot,
    equipment_build::equipment_sets,
    ninja_build::portrait_of,
    user_data::{CollectionRepository, UserDataError},
};
use domain::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// A failure of the pool itself, with a stable code for the transport layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolError {
    pub code: &'static str,
    pub message: String,
}
impl PoolError {
    /// No candidate is left: a Collection without usable members, or a manual selection that is
    /// empty. The search is refused; the source is never silently replaced by `All`.
    pub fn empty(message: impl Into<String>) -> Self {
        Self {
            code: "POOL_EMPTY",
            message: message.into(),
        }
    }
    pub fn invalid(message: impl Into<String>) -> Self {
        Self {
            code: "INVALID_POOL",
            message: message.into(),
        }
    }
}
impl std::fmt::Display for PoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for PoolError {}

/// Where a search takes its candidates from. `All` is the default and keeps the behaviour the
/// Generators always had.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CandidateSource {
    #[default]
    All,
    Collection {
        id: CollectionId,
    },
}

/// The sets of an Equipment or Accessory pool and the stages each one allows. Canonical: sets
/// sorted by id, stages in progression order, so equal pools are equal values and make equal
/// session keys. `All` is the whole current catalogue at every registered stage.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FrozenPool {
    #[default]
    All,
    Sets {
        sets: Vec<FrozenSet>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenSet {
    pub set_id: ContentId,
    pub stages: Vec<Stage>,
}

/// A saved member the current catalogue cannot use, and why.
#[derive(Debug, Clone, Serialize)]
pub struct UnusableMemberDto {
    pub content_id: ContentId,
    pub name: Option<String>,
    pub reason: String,
}
/// What a source resolves to, for forms and provenance. A frozen search keeps it only as
/// presentation: nothing depends on the Collection still existing.
#[derive(Debug, Clone, Serialize)]
pub struct SourceInfoDto {
    /// `ALL` or `COLLECTION`.
    pub kind: &'static str,
    pub collection_id: Option<CollectionId>,
    pub collection_name: Option<String>,
    /// `All Equipment`, `Collection: CC`...
    pub label: String,
    /// Members saved in the Collection (for `All`, every entity of the catalogue).
    pub members_total: usize,
    /// Members the current catalogue can use (the `8/10` of "8/10 usable").
    pub members_usable: usize,
    pub unusable: Vec<UnusableMemberDto>,
    /// The Ninjas, or the Equipment/Accessory sets, that take part, sorted by id.
    pub entities: Vec<ContentId>,
    /// Sets of the pool (Equipment/Accessories) or Ninjas.
    pub entity_count: usize,
    /// Explicit candidates after expansion: pieces x stages for sets, one per Ninja.
    pub candidate_count: usize,
    /// The ways the six Equipment slots can be divided between the sets of this pool (`[6]`,
    /// `[4, 2]`...), derived from its number of sets. Only for an Equipment source; empty
    /// otherwise.
    pub compositions: Vec<Vec<usize>>,
}

/// An Equipment or Accessory source resolved against the current catalogue.
#[derive(Debug, Clone, Serialize)]
pub struct ResolvedPoolDto {
    /// What later requests of the search send back, unchanged.
    pub frozen: FrozenPool,
    pub info: SourceInfoDto,
}
/// A Ninja source resolved against the current catalogue.
#[derive(Debug, Clone)]
pub struct ResolvedNinjas {
    pub ids: Vec<ContentId>,
    pub info: SourceInfoDto,
}

/// How one saved member resolves today.
#[derive(Debug, Clone)]
pub(crate) struct MemberResolution {
    pub name: Option<String>,
    pub portrait_id: Option<String>,
    pub registered_stages: Vec<Stage>,
    /// Stages that give candidates (empty for Ninjas and for an unusable member).
    pub usable_stages: Vec<Stage>,
    pub candidates: usize,
    /// `USABLE`, `MISSING`, `ARCHIVED`, `STAGE_UNAVAILABLE` or `NO_CANDIDATES`.
    pub status: &'static str,
    pub issue: Option<String>,
}
impl MemberResolution {
    pub fn usable(&self) -> bool {
        self.status == "USABLE"
    }
    fn unusable(status: &'static str, issue: impl Into<String>) -> Self {
        Self {
            name: None,
            portrait_id: None,
            registered_stages: vec![],
            usable_stages: vec![],
            candidates: 0,
            status,
            issue: Some(issue.into()),
        }
    }
}

pub(crate) fn ninja_in<'a>(
    snapshot: &'a CatalogueSnapshot,
    id: &ContentId,
) -> Option<&'a NinjaDefinition> {
    snapshot.contents.iter().find_map(|c| match c {
        Content::NinjaDefinition(d) if d.id == *id => Some(d),
        _ => None,
    })
}
pub(crate) fn ninjas_in(snapshot: &CatalogueSnapshot) -> Vec<&NinjaDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(d) => Some(d),
            _ => None,
        })
        .collect()
}
pub(crate) fn stage_labels(stages: &[Stage]) -> Vec<String> {
    stages.iter().map(|s| s.0.clone()).collect()
}

/// Resolves one saved member against the current catalogue. Nothing is substituted: a missing
/// set, a stage the set does not register and a set that gives no candidate at the allowed stages
/// are each unusable, and an exact stage never falls back to another one.
pub(crate) fn resolve_member(
    snapshot: &CatalogueSnapshot,
    domain: CollectionDomain,
    member: &CollectionMember,
) -> MemberResolution {
    // Archived content stays resolvable by ID for saved builds, but is never a candidate: the
    // member is kept and reported, like a missing one.
    if snapshot.is_archived(&member.content_id) {
        return MemberResolution::unusable(
            "ARCHIVED",
            "Archived in Manage Game Data: it is not a candidate until it is unarchived",
        );
    }
    match domain {
        CollectionDomain::Ninja => match ninja_in(snapshot, &member.content_id) {
            Some(n) => MemberResolution {
                name: Some(n.name.clone()),
                portrait_id: portrait_of(snapshot, &n.id),
                registered_stages: vec![],
                usable_stages: vec![],
                candidates: 1,
                status: "USABLE",
                issue: None,
            },
            None => {
                MemberResolution::unusable("MISSING", "This Ninja is not in the current catalogue")
            }
        },
        CollectionDomain::Equipment => {
            let defs = equipment_sets(snapshot);
            let Some(d) = defs.iter().copied().find(|d| d.id == member.content_id) else {
                return MemberResolution::unusable(
                    "MISSING",
                    "This Equipment set is not in the current catalogue",
                );
            };
            let registered = match engine::equipment_pool::registered_stages(d) {
                Ok(stages) => stages,
                Err(e) => return MemberResolution::unusable("MISSING", e.to_string()),
            };
            stage_resolution(&d.name, registered, member, |stage| {
                engine::equipment_pool::set_stage_pool(d, stage, &defs).len()
            })
        }
        CollectionDomain::Accessory => {
            let defs = accessory_sets(snapshot);
            let Some(d) = defs.iter().copied().find(|d| d.id == member.content_id) else {
                return MemberResolution::unusable(
                    "MISSING",
                    "This Accessory set is not in the current catalogue",
                );
            };
            let registered = match engine::accessory_pool::registered_stages(d) {
                Ok(stages) => stages,
                Err(e) => return MemberResolution::unusable("MISSING", e.to_string()),
            };
            stage_resolution(&d.name, registered, member, |stage| {
                engine::accessory_pool::set_stage_pool(d, stage, &defs).len()
            })
        }
    }
}
fn stage_resolution(
    name: &str,
    registered: Vec<Stage>,
    member: &CollectionMember,
    candidates_at: impl Fn(&Stage) -> usize,
) -> MemberResolution {
    let allowed: Vec<Stage> = match &member.stage_policy {
        Some(StagePolicy::ExactStage { stage }) => {
            if registered.contains(stage) {
                vec![stage.clone()]
            } else {
                // Never another stage: the set is there, this stage is not.
                return MemberResolution {
                    name: Some(name.to_owned()),
                    registered_stages: registered,
                    ..MemberResolution::unusable(
                        "STAGE_UNAVAILABLE",
                        format!("Stage {} is not registered for this set", stage.0),
                    )
                };
            }
        }
        // `AllRegisteredStages`, and a set member stored without a policy (which storage refuses)
        // are read as every stage registered today.
        _ => registered.clone(),
    };
    let per_stage: Vec<(Stage, usize)> = allowed
        .into_iter()
        .map(|stage| {
            let n = candidates_at(&stage);
            (stage, n)
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    if per_stage.is_empty() {
        return MemberResolution {
            name: Some(name.to_owned()),
            registered_stages: registered,
            ..MemberResolution::unusable(
                "NO_CANDIDATES",
                "No piece of this set can be used at the allowed stages",
            )
        };
    }
    MemberResolution {
        name: Some(name.to_owned()),
        portrait_id: None,
        registered_stages: registered,
        candidates: per_stage.iter().map(|(_, n)| n).sum(),
        usable_stages: per_stage.into_iter().map(|(s, _)| s).collect(),
        status: "USABLE",
        issue: None,
    }
}

fn collection_for(
    repository: &(impl CollectionRepository + ?Sized),
    id: CollectionId,
    domain: CollectionDomain,
) -> AppResult<Collection> {
    let collection = repository
        .get_collection(id)?
        .ok_or(UserDataError::CollectionNotFound(id))?;
    if collection.domain != domain {
        return Err(UserDataError::InvalidCollection(vec![format!(
            "Collection \u{201c}{}\u{201d} belongs to another domain than the one it is used for",
            collection.name
        )])
        .into());
    }
    Ok(collection)
}
fn domain_noun(domain: CollectionDomain) -> &'static str {
    match domain {
        CollectionDomain::Ninja => "Ninjas",
        CollectionDomain::Equipment => "Equipment",
        CollectionDomain::Accessory => "Accessories",
    }
}

/// The Ninjas a source allows. `All` is every Ninja of the catalogue.
pub fn resolve_ninjas(
    snapshot: &CatalogueSnapshot,
    repository: &(impl CollectionRepository + ?Sized),
    source: &CandidateSource,
) -> AppResult<ResolvedNinjas> {
    let resolved = describe_ninjas(snapshot, repository, source)?;
    if resolved.ids.is_empty() {
        return Err(empty_error(&resolved.info).into());
    }
    Ok(resolved)
}
/// What a Ninja source resolves to, even when nothing is usable: a form must be able to show
/// `0/10 usable` and block Generate, which `resolve_ninjas` does by failing with `POOL_EMPTY`.
pub fn describe_ninjas(
    snapshot: &CatalogueSnapshot,
    repository: &(impl CollectionRepository + ?Sized),
    source: &CandidateSource,
) -> AppResult<ResolvedNinjas> {
    let (ids, mut info) = match source {
        CandidateSource::All => {
            let mut ids: Vec<ContentId> =
                ninjas_in(snapshot).iter().map(|n| n.id.clone()).collect();
            ids.sort();
            let n = ids.len();
            (ids, all_info("All Ninjas", n))
        }
        CandidateSource::Collection { id } => {
            let collection = collection_for(repository, *id, CollectionDomain::Ninja)?;
            let mut ids = BTreeSet::new();
            let mut unusable = vec![];
            for member in &collection.members {
                let resolution = resolve_member(snapshot, CollectionDomain::Ninja, member);
                if resolution.usable() {
                    ids.insert(member.content_id.clone());
                } else {
                    unusable.push(unusable_dto(member, &resolution));
                }
            }
            let ids: Vec<ContentId> = ids.into_iter().collect();
            let info = collection_info(&collection, ids.len(), unusable, ids.clone(), ids.len());
            (ids, info)
        }
    };
    info.entity_count = ids.len();
    Ok(ResolvedNinjas { ids, info })
}

/// The pool of an Equipment source: the frozen description and what it resolves to.
pub fn resolve_equipment_pool(
    snapshot: &CatalogueSnapshot,
    repository: &(impl CollectionRepository + ?Sized),
    source: &CandidateSource,
) -> AppResult<ResolvedPoolDto> {
    resolve_set_pool(snapshot, repository, source, CollectionDomain::Equipment)
}
pub fn resolve_accessory_pool(
    snapshot: &CatalogueSnapshot,
    repository: &(impl CollectionRepository + ?Sized),
    source: &CandidateSource,
) -> AppResult<ResolvedPoolDto> {
    resolve_set_pool(snapshot, repository, source, CollectionDomain::Accessory)
}
fn resolve_set_pool(
    snapshot: &CatalogueSnapshot,
    repository: &(impl CollectionRepository + ?Sized),
    source: &CandidateSource,
    domain: CollectionDomain,
) -> AppResult<ResolvedPoolDto> {
    let resolved = describe_set_pool(snapshot, repository, source, domain)?;
    if let FrozenPool::Sets { sets } = &resolved.frozen
        && sets.is_empty()
    {
        return Err(empty_error(&resolved.info).into());
    }
    Ok(resolved)
}
/// What a set source resolves to, even when nothing is usable (the frozen pool is then an empty
/// list of sets, which no search accepts).
pub fn describe_set_pool(
    snapshot: &CatalogueSnapshot,
    repository: &(impl CollectionRepository + ?Sized),
    source: &CandidateSource,
    domain: CollectionDomain,
) -> AppResult<ResolvedPoolDto> {
    match source {
        CandidateSource::All => describe_frozen(snapshot, &FrozenPool::All, domain),
        CandidateSource::Collection { id } => {
            let collection = collection_for(repository, *id, domain)?;
            let mut sets: Vec<FrozenSet> = vec![];
            let mut unusable = vec![];
            let mut candidates = 0;
            for member in &collection.members {
                let resolution = resolve_member(snapshot, domain, member);
                if resolution.usable() {
                    candidates += resolution.candidates;
                    sets.push(FrozenSet {
                        set_id: member.content_id.clone(),
                        stages: resolution.usable_stages.clone(),
                    });
                } else {
                    unusable.push(unusable_dto(member, &resolution));
                }
            }
            sets.sort_by(|a, b| a.set_id.cmp(&b.set_id));
            sets.dedup_by(|a, b| a.set_id == b.set_id);
            let ids: Vec<ContentId> = sets.iter().map(|s| s.set_id.clone()).collect();
            let info = collection_info(&collection, sets.len(), unusable, ids, candidates);
            Ok(with_compositions(
                ResolvedPoolDto {
                    frozen: FrozenPool::Sets { sets },
                    info,
                },
                domain,
            ))
        }
    }
}
fn sets_in(snapshot: &CatalogueSnapshot, domain: CollectionDomain) -> usize {
    match domain {
        CollectionDomain::Equipment => equipment_sets(snapshot).len(),
        CollectionDomain::Accessory => accessory_sets(snapshot).len(),
        CollectionDomain::Ninja => ninjas_in(snapshot).len(),
    }
}
fn all_info(label: &str, count: usize) -> SourceInfoDto {
    SourceInfoDto {
        kind: "ALL",
        collection_id: None,
        collection_name: None,
        label: label.to_owned(),
        members_total: count,
        members_usable: count,
        unusable: vec![],
        entities: vec![],
        entity_count: count,
        candidate_count: count,
        compositions: vec![],
    }
}
fn collection_info(
    collection: &Collection,
    usable: usize,
    unusable: Vec<UnusableMemberDto>,
    entities: Vec<ContentId>,
    candidates: usize,
) -> SourceInfoDto {
    SourceInfoDto {
        kind: "COLLECTION",
        collection_id: Some(collection.id),
        collection_name: Some(collection.name.clone()),
        label: format!("Collection: {}", collection.name),
        members_total: collection.members.len(),
        members_usable: usable,
        unusable,
        entity_count: entities.len(),
        entities,
        candidate_count: candidates,
        compositions: vec![],
    }
}
fn unusable_dto(member: &CollectionMember, resolution: &MemberResolution) -> UnusableMemberDto {
    UnusableMemberDto {
        content_id: member.content_id.clone(),
        name: resolution.name.clone(),
        reason: resolution.issue.clone().unwrap_or_default(),
    }
}
fn empty_error(info: &SourceInfoDto) -> PoolError {
    PoolError::empty(match (&info.collection_name, info.members_total) {
        (Some(name), 0) => format!(
            "Collection \u{201c}{name}\u{201d} has no members, so there is nothing to search"
        ),
        (Some(name), total) => format!(
            "None of the {total} members of Collection \u{201c}{name}\u{201d} can be used with the current catalogue, so there is nothing to search"
        ),
        (None, _) => "The catalogue has no candidates for this pool".to_owned(),
    })
}

/// The set of every explicit selection a frozen pool expands to, per domain.
fn selection_set_ids(
    snapshot: &CatalogueSnapshot,
    frozen: &FrozenPool,
    domain: CollectionDomain,
) -> AppResult<Vec<ContentId>> {
    match domain {
        CollectionDomain::Equipment => Ok(expand_equipment(snapshot, frozen)?
            .into_iter()
            .map(|s| s.set_id)
            .collect()),
        CollectionDomain::Accessory => Ok(expand_accessory(snapshot, frozen)?
            .into_iter()
            .map(|s| s.set_id)
            .collect()),
        CollectionDomain::Ninja => {
            Err(PoolError::invalid("Ninjas have no stages to expand").into())
        }
    }
}

/// A frozen pool described against the current catalogue. `All` is the whole catalogue; a pool of
/// sets that does not come from a Collection of this request (a search rebuilt from the pool it
/// froze) is described as `FROZEN`, since only the pool itself is known.
pub fn describe_frozen(
    snapshot: &CatalogueSnapshot,
    frozen: &FrozenPool,
    domain: CollectionDomain,
) -> AppResult<ResolvedPoolDto> {
    let frozen = frozen.canonical();
    let set_ids = selection_set_ids(snapshot, &frozen, domain)?;
    let candidates = set_ids.len();
    let mut ids = set_ids;
    ids.sort();
    ids.dedup();
    let info = match &frozen {
        FrozenPool::All => SourceInfoDto {
            entity_count: ids.len(),
            entities: ids,
            candidate_count: candidates,
            members_total: sets_in(snapshot, domain),
            members_usable: sets_in(snapshot, domain),
            ..all_info(&format!("All {}", domain_noun(domain)), 0)
        },
        FrozenPool::Sets { .. } => SourceInfoDto {
            kind: "FROZEN",
            label: "Frozen pool".to_owned(),
            members_total: ids.len(),
            members_usable: ids.len(),
            entity_count: ids.len(),
            entities: ids,
            candidate_count: candidates,
            ..all_info("", 0)
        },
    };
    Ok(with_compositions(ResolvedPoolDto { frozen, info }, domain))
}
/// Fills the compositions an Equipment pool allows, from its number of sets.
fn with_compositions(mut resolved: ResolvedPoolDto, domain: CollectionDomain) -> ResolvedPoolDto {
    if domain == CollectionDomain::Equipment {
        resolved.info.compositions =
            engine::equipment_generator::possible_compositions(resolved.info.entity_count);
    }
    resolved
}
/// The whole catalogue as an Equipment pool: the source every Generator starts from by default.
pub fn all_equipment_pool(snapshot: &CatalogueSnapshot) -> AppResult<ResolvedPoolDto> {
    describe_frozen(snapshot, &FrozenPool::All, CollectionDomain::Equipment)
}
pub fn all_accessory_pool(snapshot: &CatalogueSnapshot) -> AppResult<ResolvedPoolDto> {
    describe_frozen(snapshot, &FrozenPool::All, CollectionDomain::Accessory)
}

/// The explicit Equipment candidates a frozen pool stands for, against the current catalogue.
/// `All` is exactly `engine::equipment_pool::catalogue_pool`, so a search from `All` is the search
/// the Generator always did. A frozen set or stage the catalogue no longer has is an error: a
/// search is never answered from something else.
pub fn expand_equipment(
    snapshot: &CatalogueSnapshot,
    frozen: &FrozenPool,
) -> AppResult<Vec<EquipmentSelection>> {
    let defs = equipment_sets(snapshot);
    let pool = match frozen {
        FrozenPool::All => engine::equipment_pool::catalogue_pool(&defs)?,
        FrozenPool::Sets { sets } => {
            let mut pool = vec![];
            for frozen_set in sets {
                let d = defs
                    .iter()
                    .copied()
                    .find(|d| d.id == frozen_set.set_id)
                    .ok_or_else(|| {
                        PoolError::invalid(format!(
                            "Equipment set {} is not in the catalogue",
                            frozen_set.set_id
                        ))
                    })?;
                let registered = engine::equipment_pool::registered_stages(d)?;
                for stage in &frozen_set.stages {
                    if !registered.contains(stage) {
                        return Err(PoolError::invalid(format!(
                            "Stage {} is not registered for {}",
                            stage.0, frozen_set.set_id
                        ))
                        .into());
                    }
                    pool.extend(engine::equipment_pool::set_stage_pool(d, stage, &defs));
                }
            }
            pool
        }
    };
    if pool.is_empty() {
        return Err(PoolError::empty("The pool has no Equipment candidates").into());
    }
    Ok(pool)
}
pub fn expand_accessory(
    snapshot: &CatalogueSnapshot,
    frozen: &FrozenPool,
) -> AppResult<Vec<AccessorySelection>> {
    let defs = accessory_sets(snapshot);
    let pool = match frozen {
        FrozenPool::All => engine::accessory_pool::catalogue_pool(&defs)?,
        FrozenPool::Sets { sets } => {
            let mut pool = vec![];
            for frozen_set in sets {
                let d = defs
                    .iter()
                    .copied()
                    .find(|d| d.id == frozen_set.set_id)
                    .ok_or_else(|| {
                        PoolError::invalid(format!(
                            "Accessory set {} is not in the catalogue",
                            frozen_set.set_id
                        ))
                    })?;
                let registered = engine::accessory_pool::registered_stages(d)?;
                for stage in &frozen_set.stages {
                    if !registered.contains(stage) {
                        return Err(PoolError::invalid(format!(
                            "Stage {} is not registered for {}",
                            stage.0, frozen_set.set_id
                        ))
                        .into());
                    }
                    pool.extend(engine::accessory_pool::set_stage_pool(d, stage, &defs));
                }
            }
            pool
        }
    };
    if pool.is_empty() {
        return Err(PoolError::empty("The pool has no Accessory candidates").into());
    }
    Ok(pool)
}
impl FrozenPool {
    /// The same value in its canonical form (sets sorted and de-duplicated by id, stages kept in
    /// the order given), so a request that carries a hand-made pool still makes a stable key.
    pub fn canonical(&self) -> Self {
        match self {
            Self::All => Self::All,
            Self::Sets { sets } => {
                let mut sets = sets.clone();
                sets.sort();
                sets.dedup();
                Self::Sets { sets }
            }
        }
    }
}

/// What a Candidate Source of any domain resolves to, for forms: counts, usable and unusable
/// members and the entities that take part. It never fails because a Collection has no usable
/// member (that is exactly what a form must show); it fails when the Collection does not exist,
/// belongs to another domain, or user data cannot be read.
pub fn describe_source(
    snapshot: &CatalogueSnapshot,
    repository: &(impl CollectionRepository + ?Sized),
    domain: CollectionDomain,
    source: &CandidateSource,
) -> AppResult<SourceInfoDto> {
    Ok(match domain {
        CollectionDomain::Ninja => describe_ninjas(snapshot, repository, source)?.info,
        _ => describe_set_pool(snapshot, repository, source, domain)?.info,
    })
}
