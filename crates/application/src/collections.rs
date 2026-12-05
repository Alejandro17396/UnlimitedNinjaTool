//! Collections / Generation Pools use cases: creating, listing, renaming and deleting Collections
//! and managing their members.
//!
//! A Collection says which Ninjas, Equipment sets or Accessory sets may take part in future
//! Generator searches; it is not a Saved Loadout (a concrete build) and holds no inventory (no
//! pieces, no quantities). The unit of Equipment and Accessory membership is the SET, with a stage
//! policy: every registered stage (`ALL_REGISTERED_STAGES`) or exactly one (`EXACT_STAGE`, never
//! "up to" it). Storage keeps identities and policies by value; these use cases check them against
//! the CURRENT catalogue when they are written and report, on every read, which members the
//! catalogue can use today. A member that cannot be resolved is kept and counted (`8/10`), never
//! removed or replaced by name. The operations take one catalogue snapshot and never lock it.
use crate::{
    AppResult,
    accessory_build::sets as accessory_sets,
    candidate_source::{MemberResolution, ninjas_in, resolve_member, stage_labels},
    catalogue::CatalogueSnapshot,
    equipment_build::{enum_text, equipment_sets},
    ninja_build::portrait_of,
    presentation,
    user_data::*,
};
use domain::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CollectionMemberDto {
    pub content_id: ContentId,
    /// The name the current catalogue gives it; absent when it is not there.
    pub name: Option<String>,
    pub portrait_id: Option<String>,
    pub stage_policy: Option<StagePolicy>,
    /// Stages the set registers today (empty for Ninjas).
    pub registered_stages: Vec<String>,
    /// Stages this membership resolves to today.
    pub usable_stages: Vec<String>,
    /// `USABLE`, `MISSING`, `ARCHIVED`, `STAGE_UNAVAILABLE` or `NO_CANDIDATES`.
    pub status: &'static str,
    pub issue: Option<String>,
    /// Explicit candidates it contributes to a pool (pieces x stages for a set).
    pub candidate_count: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct CollectionDto {
    pub id: CollectionId,
    pub domain: CollectionDomain,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub member_count: usize,
    /// Members the current catalogue can use: the `8` of `8/10`.
    pub usable_count: usize,
    pub members: Vec<CollectionMemberDto>,
}

fn member_dto(
    snapshot: &CatalogueSnapshot,
    domain: CollectionDomain,
    m: &CollectionMember,
) -> CollectionMemberDto {
    let r: MemberResolution = resolve_member(snapshot, domain, m);
    CollectionMemberDto {
        content_id: m.content_id.clone(),
        name: r.name.clone(),
        portrait_id: r.portrait_id.clone(),
        stage_policy: m.stage_policy.clone(),
        registered_stages: stage_labels(&r.registered_stages),
        usable_stages: stage_labels(&r.usable_stages),
        status: r.status,
        issue: r.issue.clone(),
        candidate_count: r.candidates,
    }
}
pub fn collection_dto(snapshot: &CatalogueSnapshot, collection: &Collection) -> CollectionDto {
    let members: Vec<_> = collection
        .members
        .iter()
        .map(|m| member_dto(snapshot, collection.domain, m))
        .collect();
    CollectionDto {
        id: collection.id,
        domain: collection.domain,
        name: collection.name.clone(),
        created_at: collection.created_at.clone(),
        updated_at: collection.updated_at.clone(),
        member_count: members.len(),
        usable_count: members.iter().filter(|m| m.status == "USABLE").count(),
        members,
    }
}

/// Every Collection (of one domain, or of all), most recently updated first. A failing read of the
/// user data is an error: an empty list always means that no Collection exists.
pub fn list(
    snapshot: &CatalogueSnapshot,
    repository: &(impl CollectionRepository + ?Sized),
    domain: Option<CollectionDomain>,
) -> AppResult<Vec<CollectionDto>> {
    Ok(repository
        .list_collections(domain)?
        .iter()
        .map(|c| collection_dto(snapshot, c))
        .collect())
}
pub fn get(
    snapshot: &CatalogueSnapshot,
    repository: &(impl CollectionRepository + ?Sized),
    id: CollectionId,
) -> AppResult<CollectionDto> {
    let collection = repository
        .get_collection(id)?
        .ok_or(UserDataError::CollectionNotFound(id))?;
    Ok(collection_dto(snapshot, &collection))
}
pub fn create(
    snapshot: &CatalogueSnapshot,
    repository: &mut impl CollectionRepository,
    domain: CollectionDomain,
    name: &str,
) -> AppResult<CollectionDto> {
    let collection = repository.create_collection(domain, name, &now_utc())?;
    Ok(collection_dto(snapshot, &collection))
}
/// Changes the name only: identity and members stay.
pub fn rename(
    snapshot: &CatalogueSnapshot,
    repository: &mut impl CollectionRepository,
    id: CollectionId,
    name: &str,
) -> AppResult<CollectionDto> {
    let collection = repository.rename_collection(id, name, &now_utc())?;
    Ok(collection_dto(snapshot, &collection))
}
/// Deletes the Collection and its memberships. Searches that already started keep the pool they
/// froze: they do not depend on it.
pub fn delete(repository: &mut impl CollectionRepository, id: CollectionId) -> AppResult<()> {
    repository.delete_collection(id)
}

/// What the catalogue must say about a member before it is written: it exists, it is of the
/// Collection's domain, and an exact stage is registered for it today. (Reading is more tolerant:
/// a member written earlier may stop resolving later and is kept.)
fn check_member(
    snapshot: &CatalogueSnapshot,
    domain: CollectionDomain,
    member: &CollectionMember,
) -> Result<(), UserDataError> {
    ensure_member_shape(domain, member)?;
    let resolution = resolve_member(snapshot, domain, member);
    if resolution.status == "MISSING" || resolution.status == "STAGE_UNAVAILABLE" {
        return Err(UserDataError::InvalidCollection(vec![format!(
            "{}: {}",
            member.content_id,
            resolution.issue.unwrap_or_default()
        )]));
    }
    Ok(())
}
/// Adds a member. Adding what is already there changes nothing, whatever policy it has: use
/// `set_member_policy` to change it.
pub fn add_member(
    snapshot: &CatalogueSnapshot,
    repository: &mut impl CollectionRepository,
    id: CollectionId,
    member: &CollectionMember,
) -> AppResult<CollectionDto> {
    let collection = repository
        .get_collection(id)?
        .ok_or(UserDataError::CollectionNotFound(id))?;
    check_member(snapshot, collection.domain, member)?;
    if collection
        .members
        .iter()
        .any(|m| m.content_id == member.content_id)
    {
        return Ok(collection_dto(snapshot, &collection));
    }
    let saved = repository.put_member(id, member, &now_utc())?;
    Ok(collection_dto(snapshot, &saved))
}
/// Changes the stage policy of a member that is in the Collection.
pub fn set_member_policy(
    snapshot: &CatalogueSnapshot,
    repository: &mut impl CollectionRepository,
    id: CollectionId,
    content_id: &ContentId,
    policy: StagePolicy,
) -> AppResult<CollectionDto> {
    let collection = repository
        .get_collection(id)?
        .ok_or(UserDataError::CollectionNotFound(id))?;
    if !collection
        .members
        .iter()
        .any(|m| m.content_id == *content_id)
    {
        return Err(UserDataError::CollectionMemberNotFound(id, content_id.clone()).into());
    }
    let member = CollectionMember {
        content_id: content_id.clone(),
        stage_policy: Some(policy),
    };
    check_member(snapshot, collection.domain, &member)?;
    let saved = repository.put_member(id, &member, &now_utc())?;
    Ok(collection_dto(snapshot, &saved))
}
pub fn remove_member(
    snapshot: &CatalogueSnapshot,
    repository: &mut impl CollectionRepository,
    id: CollectionId,
    content_id: &ContentId,
) -> AppResult<CollectionDto> {
    let saved = repository.remove_member(id, content_id, &now_utc())?;
    Ok(collection_dto(snapshot, &saved))
}

/// One catalogue entity a member can be chosen from, with the stages a set registers.
#[derive(Debug, Clone, Serialize)]
pub struct CandidateEntityDto {
    pub content_id: ContentId,
    pub name: String,
    pub portrait_id: Option<String>,
    /// `Support · Ninjutsu` for a Ninja, `6 pieces` for a set.
    pub detail: String,
    /// Typed `Role` / `Combat Type` of a Ninja (`SUPPORT`, `GENJUTSU`...), as the Library lists
    /// them; the picker's simple filters use these, never the display text. Absent for sets.
    pub role_code: Option<String>,
    pub combat_type_code: Option<String>,
    /// Registered stages in progression order (empty for Ninjas).
    pub stages: Vec<String>,
}
/// What a Collection of the domain can contain today, sorted by name.
pub fn catalogue_entities(
    snapshot: &CatalogueSnapshot,
    domain: CollectionDomain,
) -> AppResult<Vec<CandidateEntityDto>> {
    let mut entities: Vec<CandidateEntityDto> = match domain {
        CollectionDomain::Ninja => ninjas_in(snapshot)
            .into_iter()
            .map(|n| CandidateEntityDto {
                content_id: n.id.clone(),
                name: n.name.clone(),
                portrait_id: portrait_of(snapshot, &n.id),
                detail: [
                    Some(presentation::label(&enum_text(&n.role))),
                    n.combat_type.map(|c| presentation::label(&enum_text(&c))),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" \u{b7} "),
                role_code: Some(enum_text(&n.role)),
                combat_type_code: n.combat_type.as_ref().map(enum_text),
                stages: vec![],
            })
            .collect(),
        CollectionDomain::Equipment => equipment_sets(snapshot)
            .into_iter()
            .map(|d| {
                Ok(CandidateEntityDto {
                    content_id: d.id.clone(),
                    name: d.name.clone(),
                    portrait_id: crate::desktop::equipment_thumbnail(snapshot, d),
                    detail: format!("{} pieces", d.pieces.len()),
                    role_code: None,
                    combat_type_code: None,
                    stages: stage_labels(&engine::equipment_pool::registered_stages(d)?),
                })
            })
            .collect::<AppResult<_>>()?,
        CollectionDomain::Accessory => accessory_sets(snapshot)
            .into_iter()
            .map(|d| {
                Ok(CandidateEntityDto {
                    content_id: d.id.clone(),
                    name: d.name.clone(),
                    portrait_id: crate::desktop::accessory_thumbnail(snapshot, d),
                    detail: format!("{} pieces", d.pieces.len()),
                    role_code: None,
                    combat_type_code: None,
                    stages: stage_labels(&engine::accessory_pool::registered_stages(d)?),
                })
            })
            .collect::<AppResult<_>>()?,
    };
    entities.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.content_id.cmp(&b.content_id))
    });
    Ok(entities)
}
