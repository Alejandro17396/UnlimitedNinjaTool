//! Own static search session; the immutable snapshot also retains all effect provenance.
use crate::{
    AppResult,
    candidate_source::{
        CandidateSource, PoolError, SourceInfoDto, expand_accessory, expand_equipment, ninja_in,
        resolve_accessory_pool, resolve_equipment_pool, resolve_ninjas,
    },
    catalogue::{CatalogueEntry, CatalogueRepository, CatalogueSnapshot},
    search_session::{SearchEntry, SearchSlot},
    semantic_filter::{SemanticStatDto, stat_rows},
    user_data::CollectionRepository,
};
use domain::*;
pub use engine::ninja_generator::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

pub(crate) fn catalogue(
    s: &CatalogueSnapshot,
) -> (
    Vec<&NinjaDefinition>,
    Vec<&EquipmentSetDefinition>,
    Vec<&AccessorySetDefinition>,
) {
    let mut n = vec![];
    let mut e = vec![];
    let mut a = vec![];
    for c in &s.contents {
        match c {
            Content::NinjaDefinition(d) => n.push(d),
            Content::EquipmentSetDefinition(d) => e.push(d),
            Content::AccessorySetDefinition(d) => a.push(d),
        }
    }
    (n, e, a)
}
#[derive(Debug, Clone, Serialize)]
pub struct NinjaOption {
    pub id: ContentId,
    pub name: String,
    pub portrait_id: Option<String>,
    pub role: NinjaRole,
    pub combat_type: Option<CombatType>,
    pub awakenings: Vec<Stage>,
}
#[derive(Serialize)]
pub struct Options {
    pub ninjas: Vec<NinjaOption>,
    pub stats: Vec<SemanticStatDto>,
    pub equipment: engine::equipment_pool::EquipmentPool,
    pub accessories: engine::accessory_pool::AccessoryPool,
    pub compositions: Vec<Vec<usize>>,
    pub natures: Vec<Nature>,
    pub equipment_sets: BTreeMap<ContentId, String>,
    pub accessory_sets: BTreeMap<ContentId, String>,
}
pub fn options(s: &CatalogueSnapshot) -> AppResult<Options> {
    let (n, e, a) = catalogue(s);
    let c = SearchCatalogue {
        ninjas: &n,
        equipment: &e,
        accessories: &a,
        stats: &s.stats,
    };
    let kinds = contribution_kinds(&c);
    let mut ninjas = vec![];
    for d in n {
        ninjas.push(NinjaOption {
            id: d.id.clone(),
            name: d.name.clone(),
            portrait_id: crate::ninja_build::portrait_of(s, &d.id),
            role: d.role,
            combat_type: d.combat_type,
            awakenings: engine::available_awakening_stages(d)?,
        })
    }
    ninjas.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(Options {
        ninjas,
        stats: stat_rows(kinds, &s.stats),
        equipment: engine::equipment_pool::EquipmentPool {
            candidates: engine::equipment_pool::catalogue_pool(&e)?,
        },
        accessories: engine::accessory_pool::AccessoryPool {
            candidates: engine::accessory_pool::catalogue_pool(&a)?,
        },
        compositions: engine::equipment_generator::possible_compositions(e.len()),
        natures: Nature::ALL.to_vec(),
        equipment_sets: e.iter().map(|d| (d.id.clone(), d.name.clone())).collect(),
        accessory_sets: a.iter().map(|d| (d.id.clone(), d.name.clone())).collect(),
    })
}
/// Which Ninjas may take part: a Candidate Source, narrowed by Role and by a manual selection.
/// The three restrictions are INTERSECTED (`Source ∩ Role ∩ Manual`): none of them widens another,
/// and a manual identity outside the source or the role never gets in. Awakenings and Natures are
/// search context, not part of any Collection.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NinjaSelection {
    #[serde(default)]
    pub source: CandidateSource,
    /// Empty: every role. Otherwise only Ninjas of one of these roles.
    #[serde(default)]
    pub roles: Vec<NinjaRole>,
    /// `None`: the manual selection is off and restricts nothing. `Some`: only these identities,
    /// among those the source and the roles allow; `Some([])` selects nobody and cannot be searched.
    #[serde(default)]
    pub manual: Option<Vec<ContentId>>,
    pub awakenings: Vec<Stage>,
    pub natures: Vec<Nature>,
}
/// The query of a Ninja search with each pool given as a Candidate Source. `resolve_query` turns
/// it into the engine's explicit query before anything combinatorial is prepared.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcedQuery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponent: Option<OpponentScope>,
    pub ninjas: NinjaSelection,
    #[serde(default)]
    pub equipment_candidates: CandidateSource,
    #[serde(default)]
    pub accessory_candidates: CandidateSource,
    pub compositions: Vec<Vec<usize>>,
    pub accessory_scope: AccessorySearchScope,
    pub accessory_source: engine::accessory_generator::ContributionSource,
    pub accessory_relevance: engine::accessory_generator::Relevance,
    pub match_mode: engine::semantic_filter::MatchMode,
    pub criteria: Vec<engine::semantic_filter::Criterion>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcedStartRequest {
    pub query: SourcedQuery,
}
/// What each side of a search resolved to.
#[derive(Debug, Clone, Serialize)]
pub struct SourcesDto {
    /// The Ninja source before Role and Manual narrow it.
    pub ninja_source: SourceInfoDto,
    /// The Ninjas that remain: `Source ∩ Role ∩ Manual`.
    pub ninja_ids: Vec<ContentId>,
    /// Manual identities that the source or the roles do not allow (ignored, never added).
    pub manual_outside: Vec<ContentId>,
    pub equipment: SourceInfoDto,
    pub accessories: SourceInfoDto,
}
/// The explicit query the engine receives, with where it came from.
#[derive(Debug, Clone)]
pub struct ResolvedQuery {
    pub query: NinjaGeneratorQuery,
    pub sources: SourcesDto,
}
/// Resolves every Candidate Source and restriction into explicit pools: the Collections are read
/// here and nowhere else, before the engine prepares anything combinatorial. A side with no
/// candidate fails with `POOL_EMPTY`; a source is never replaced by `All`.
pub fn resolve_query(
    snapshot: &CatalogueSnapshot,
    collections: &(impl CollectionRepository + ?Sized),
    query: &SourcedQuery,
) -> AppResult<ResolvedQuery> {
    let selection = &query.ninjas;
    let allowed = resolve_ninjas(snapshot, collections, &selection.source)?;
    let mut ids: Vec<ContentId> = allowed
        .ids
        .iter()
        .filter(|id| {
            selection.roles.is_empty()
                || ninja_in(snapshot, id).is_some_and(|n| selection.roles.contains(&n.role))
        })
        .cloned()
        .collect();
    let mut manual_outside = vec![];
    if let Some(manual) = &selection.manual {
        if manual.is_empty() {
            return Err(PoolError::empty(
                "The manual Ninja selection is on but nothing is selected, so there is nothing to search",
            )
            .into());
        }
        let wanted: std::collections::BTreeSet<&ContentId> = manual.iter().collect();
        manual_outside = wanted
            .iter()
            .filter(|id| !ids.contains(id))
            .map(|id| (*id).clone())
            .collect();
        ids.retain(|id| wanted.contains(id));
    }
    if ids.is_empty() {
        return Err(PoolError::empty(
            "No Ninja satisfies the source, the role and the manual selection together",
        )
        .into());
    }
    let equipment = resolve_equipment_pool(snapshot, collections, &query.equipment_candidates)?;
    let accessories = resolve_accessory_pool(snapshot, collections, &query.accessory_candidates)?;
    let explicit = NinjaGeneratorQuery {
        opponent: query.opponent,
        ninjas: NinjaPool {
            ninja_ids: ids.clone(),
            awakenings: selection.awakenings.clone(),
            natures: selection.natures.clone(),
        },
        equipment: engine::equipment_pool::EquipmentPool {
            candidates: expand_equipment(snapshot, &equipment.frozen)?,
        },
        accessories: engine::accessory_pool::AccessoryPool {
            candidates: expand_accessory(snapshot, &accessories.frozen)?,
        },
        compositions: query.compositions.clone(),
        accessory_scope: query.accessory_scope,
        accessory_source: query.accessory_source,
        accessory_relevance: query.accessory_relevance,
        match_mode: query.match_mode,
        criteria: query.criteria.clone(),
    };
    Ok(ResolvedQuery {
        query: explicit,
        sources: SourcesDto {
            ninja_source: allowed.info,
            ninja_ids: ids,
            manual_outside,
            equipment: equipment.info,
            accessories: accessories.info,
        },
    })
}
pub struct Session {
    snapshot: Arc<CatalogueSnapshot>,
    search: Mutex<NinjaSearch>,
    profiles: Mutex<BTreeMap<(usize, usize, usize), ProfilePage>>,
    concrete: Mutex<BTreeMap<(usize, usize, String, usize), ConcretePageDto>>,
}
pub type NinjaSearches = SearchSlot<Session>;
#[derive(Debug, Clone, Serialize)]
pub struct SearchDto {
    pub session_id: String,
    /// Where each side's candidates came from, when the search started from Candidate Sources
    /// (`start_resolved`). Provenance for presentation: the search runs over the explicit pools it
    /// froze and depends on no Collection.
    pub sources: Option<SourcesDto>,
    pub ninjas: Vec<NinjaResult>,
    pub preflight: Vec<PreflightContext>,
    pub dimensions: Vec<Dimension>,
    pub work: Work,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartRequest {
    pub query: NinjaGeneratorQuery,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageRequest {
    pub session_id: String,
    pub ninja_id: ContentId,
    pub offset: usize,
    pub limit: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileRequest {
    pub session_id: String,
    pub family_id: usize,
    pub offset: usize,
    pub limit: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConcreteRequest {
    pub session_id: String,
    pub family_id: usize,
    pub profile_id: usize,
    pub offset: BigCount,
    pub limit: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InspectRequest {
    pub session_id: String,
    pub family_id: usize,
    pub profile_id: usize,
    pub offset: BigCount,
}
/// Presentation only: the same described slots and bound previews used by Ninja Builder.
#[derive(Debug, Clone, Serialize)]
pub struct ConcretePieceDto {
    #[serde(flatten)]
    pub slot: crate::saved_loadouts::SlotDto,
    pub asset_id: Option<String>,
    /// Canonical Accessory slot family; Equipment has none. Independent of display labels.
    pub pair_family: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ConcreteGearDto {
    pub slots: Vec<ConcretePieceDto>,
    pub previews: Vec<crate::preview::PiecePreviewDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ConcreteBuildPresentationDto {
    pub equipment: ConcreteGearDto,
    pub accessories: ConcreteGearDto,
    pub pairs: Vec<crate::accessory_build::BonusStatusDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ConcretePageDto {
    pub offset: BigCount,
    pub items: Vec<ManualNinjaBuild>,
    pub count: CertifiedCount,
    pub has_more: bool,
    pub work: Work,
    /// One presentation per exact item, in the same canonical order. Never used for acceptance.
    pub presentation: Vec<ConcreteBuildPresentationDto>,
}
fn concrete_slots(
    snapshot: &CatalogueSnapshot,
    slots: Vec<crate::saved_loadouts::SlotDto>,
    accessories: bool,
) -> Vec<ConcretePieceDto> {
    slots
        .into_iter()
        .map(|slot| {
            let asset_id = slot.selection.as_ref().and_then(|selection| {
                snapshot
                    .assets
                    .entity_assets
                    .iter()
                    .find(|asset| {
                        asset.entity_id.0 == selection.piece_id
                            && asset.role == AssetRole::ItemImage
                    })
                    .map(|asset| asset.asset_id.as_str().to_owned())
            });
            let pair_family = accessories
                .then(|| {
                    ACCESSORY_PAIRS
                        .iter()
                        .find(|(_, slots)| {
                            slots
                                .iter()
                                .any(|s| crate::equipment_build::enum_text(s) == slot.slot)
                        })
                        .map(|(family, _)| crate::equipment_build::enum_text(family))
                })
                .flatten();
            ConcretePieceDto {
                slot,
                asset_id,
                pair_family,
            }
        })
        .collect()
}
/// Starts a search from an explicit query: the contract of the engine, with the three pools given.
pub fn start(
    slot: &NinjaSearches,
    s: Arc<CatalogueSnapshot>,
    request: StartRequest,
) -> AppResult<SearchDto> {
    start_with(slot, s, request.query, None)
}
/// Starts a search from a query whose sides were resolved from Candidate Sources
/// (`resolve_query`). The explicit query is what the search freezes.
pub fn start_resolved(
    slot: &NinjaSearches,
    s: Arc<CatalogueSnapshot>,
    resolved: ResolvedQuery,
) -> AppResult<SearchDto> {
    start_with(slot, s, resolved.query, Some(resolved.sources))
}
fn start_with(
    slot: &NinjaSearches,
    s: Arc<CatalogueSnapshot>,
    query: NinjaGeneratorQuery,
    sources: Option<SourcesDto>,
) -> AppResult<SearchDto> {
    let key = serde_json::to_string(&query)?;
    let entry = slot.start(key, move || {
        let (n, e, a) = catalogue(&s);
        let c = SearchCatalogue {
            ninjas: &n,
            equipment: &e,
            accessories: &a,
            stats: &s.stats,
        };
        let search = NinjaSearch::build(&c, query, SearchLimits::default())?;
        Ok(Session {
            snapshot: s,
            search: Mutex::new(search),
            profiles: Mutex::new(BTreeMap::new()),
            concrete: Mutex::new(BTreeMap::new()),
        })
    })?;
    let search = entry.value.search.lock().unwrap();
    Ok(SearchDto {
        sources,
        session_id: entry.id.clone(),
        ninjas: search.ninjas.clone(),
        preflight: search.preflight.clone(),
        dimensions: search.dimensions.clone(),
        work: search.work.clone(),
    })
}
fn session(slot: &NinjaSearches, id: &str) -> AppResult<Arc<SearchEntry<Session>>> {
    slot.current().filter(|s| s.id == id).ok_or_else(|| {
        NinjaGeneratorError {
            code: "SESSION_EXPIRED",
            message: "This Ninja Generator session has been replaced".into(),
        }
        .into()
    })
}
pub fn families(slot: &NinjaSearches, r: PageRequest) -> AppResult<Vec<BuildFamily>> {
    let s = session(slot, &r.session_id)?;
    let search = s.value.search.lock().unwrap();
    Ok(search.families(&r.ninja_id, r.offset, r.limit)?)
}
pub fn profiles(slot: &NinjaSearches, r: ProfileRequest) -> AppResult<ProfilePage> {
    let s = session(slot, &r.session_id)?;
    let key = (r.family_id, r.offset, r.limit);
    let mut cache = s.value.profiles.lock().unwrap();
    if let Some(p) = cache.get(&key) {
        let mut p = p.clone();
        p.count = s.value.search.lock().unwrap().profile_count(r.family_id)?;
        if let Some(total) = &p.count.value {
            p.has_more = BigCount::from_usize(r.offset + p.items.len()) < *total;
        }
        return Ok(p);
    }
    let p = s.value.search.lock().unwrap().profiles(
        r.family_id,
        r.offset,
        r.limit,
        SearchLimits::default(),
    )?;
    if p.issue.is_none() {
        if cache.len() >= 256 {
            cache.pop_first();
        }
        cache.insert(key, p.clone());
    }
    Ok(p)
}
pub fn concrete(slot: &NinjaSearches, r: ConcreteRequest) -> AppResult<ConcretePageDto> {
    let s = session(slot, &r.session_id)?;
    let key = (r.family_id, r.profile_id, r.offset.decimal(), r.limit);
    let mut cache = s.value.concrete.lock().unwrap();
    if let Some(p) = cache.get(&key) {
        return Ok(p.clone());
    }
    let p = s.value.search.lock().unwrap().concrete(
        r.family_id,
        r.profile_id,
        r.offset,
        r.limit,
        SearchLimits::default(),
    )?;
    // The canonical evaluator is bound to each item's real Ninja/Awakening/Nature context.
    // Only the read model is added; membership, counts and unranking stay engine-owned.
    let repository = SnapshotRepository(s.value.snapshot.clone());
    let presentation = p
        .items
        .iter()
        .map(|build| {
            let read = crate::ninja_build::evaluate_build(&repository, build)?;
            Ok(ConcreteBuildPresentationDto {
                equipment: ConcreteGearDto {
                    slots: concrete_slots(&s.value.snapshot, read.equipment.slots, false),
                    previews: read.equipment.previews,
                },
                accessories: ConcreteGearDto {
                    slots: concrete_slots(&s.value.snapshot, read.accessories.slots, true),
                    previews: read.accessories.previews,
                },
                pairs: read.accessories.pairs,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    let p = ConcretePageDto {
        offset: p.offset,
        items: p.items,
        count: p.count,
        has_more: p.has_more,
        work: p.work,
        presentation,
    };
    if cache.len() >= 256 {
        cache.pop_first();
    }
    cache.insert(key, p.clone());
    Ok(p)
}
pub(crate) struct SnapshotRepository(pub(crate) Arc<CatalogueSnapshot>);
impl CatalogueRepository for SnapshotRepository {
    fn list(&self) -> AppResult<Vec<CatalogueEntry>> {
        Ok(self
            .0
            .contents
            .iter()
            .map(crate::catalogue::entry)
            .collect())
    }
    fn get_content(&self, id: &ContentId) -> AppResult<Option<Content>> {
        Ok(self
            .0
            .contents
            .iter()
            .find(|c| crate::catalogue::entry(c).id == *id)
            .cloned())
    }
    fn snapshot(&self) -> AppResult<Option<CatalogueSnapshot>> {
        Ok(Some((*self.0).clone()))
    }
}
/// Resolve the indexed variant server-side, rather than trusting an arbitrary client build.
pub fn inspect(
    slot: &NinjaSearches,
    r: InspectRequest,
) -> AppResult<crate::ninja_build::NinjaBuildDto> {
    let s = session(slot, &r.session_id)?;
    let page = concrete(
        slot,
        ConcreteRequest {
            session_id: r.session_id,
            family_id: r.family_id,
            profile_id: r.profile_id,
            offset: r.offset,
            limit: 1,
        },
    )?;
    crate::ninja_build::evaluate_build(
        &SnapshotRepository(s.value.snapshot.clone()),
        &page.items[0],
    )
}
