//! Storage-independent catalogue ports, validation and use cases.
use crate::{AppResult, CalculationCase, evaluate_content_case, parse_content, validate};
use domain::*;
use engine::EvaluationResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    sync::LazyLock,
};

static ASSET_SCHEMA: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    jsonschema::validator_for(
        &serde_json::from_str(include_str!("../../../schemas/assets.schema.json"))
            .expect("asset schema JSON"),
    )
    .expect("asset schema")
});
pub fn parse_assets(text: &str) -> AppResult<AssetManifest> {
    let value: Value = serde_json::from_str(text)?;
    validate(&value, &ASSET_SCHEMA, "Asset schema")?;
    let manifest: AssetManifest = serde_json::from_value(value)?;
    manifest.validate()?;
    Ok(manifest)
}

/// Shared display-only lookup for Library, Builders and comparison cards.
pub(crate) fn asset_for(
    snapshot: &CatalogueSnapshot,
    entity_id: &str,
    role: AssetRole,
) -> Option<String> {
    snapshot
        .assets
        .entity_assets
        .iter()
        .find(|r| r.entity_id.0 == entity_id && r.role == role)
        .map(|r| r.asset_id.as_str().to_owned())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentKind {
    NinjaDefinition,
    EquipmentSetDefinition,
    AccessorySetDefinition,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogueEntry {
    pub id: ContentId,
    pub kind: ContentKind,
    pub name: String,
}
pub fn entry(content: &Content) -> CatalogueEntry {
    let (id, name, kind) = match content {
        Content::NinjaDefinition(d) => (&d.id, &d.name, ContentKind::NinjaDefinition),
        Content::EquipmentSetDefinition(d) => (&d.id, &d.name, ContentKind::EquipmentSetDefinition),
        Content::AccessorySetDefinition(d) => (&d.id, &d.name, ContentKind::AccessorySetDefinition),
    };
    CatalogueEntry {
        id: id.clone(),
        name: name.clone(),
        kind,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Ninja,
    EquipmentPiece,
    AccessoryPiece,
}
#[derive(Debug, Clone)]
pub struct CatalogueEntity {
    pub id: EntityId,
    pub owner_id: ContentId,
    pub kind: EntityKind,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackInfo {
    pub id: String,
    pub version: String,
}

/// Which effective catalogue a result, session or cache was computed from. `pack_id` and
/// `pack_version` name the package (base) the catalogue was installed from and do not change when
/// the catalogue changes locally; `revision` does: it is the stored catalogue's monotonic revision
/// (see migration 003). Two catalogues are the same exactly when their identities are equal; a
/// result of one identity must never be served for another.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CatalogueIdentity {
    pub pack_id: String,
    pub pack_version: String,
    pub revision: u64,
}
impl std::fmt::Display for CatalogueIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}@{}+r{}",
            self.pack_id, self.pack_version, self.revision
        )
    }
}

/// Immutable validated input: adapters cannot receive partially validated payloads.
#[derive(Debug, Clone)]
pub struct ValidatedCatalogue {
    info: PackInfo,
    documents: Vec<String>,
    stats_json: String,
    snapshot: CatalogueSnapshot,
    entities: Vec<CatalogueEntity>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CatalogueSnapshot {
    pub info: PackInfo,
    pub contents: Vec<Content>,
    pub stats: StatCatalogue,
    pub assets: AssetManifest,
    /// The stored revision this snapshot was read at. 0 for a catalogue that was never stored (a
    /// package being planned) or that was read from a database older than migration 003. Never
    /// serialized: the serialized snapshot is the catalogue's content (package baselines are
    /// compared with it), the revision is only where that content sits in the store's history.
    #[serde(skip)]
    pub revision: u64,
    /// The content IDs archived in the store (migration 004). Archived definitions stay in
    /// `contents` and keep resolving by ID (saved builds, loadouts, formations); listings and
    /// candidate pools read `active()`, which leaves them out. Local state, never serialized.
    #[serde(skip)]
    pub archived: BTreeSet<String>,
}
impl CatalogueSnapshot {
    pub fn identity(&self) -> CatalogueIdentity {
        CatalogueIdentity {
            pack_id: self.info.id.clone(),
            pack_version: self.info.version.clone(),
            revision: self.revision,
        }
    }
    pub fn is_archived(&self, id: &ContentId) -> bool {
        self.archived.contains(&id.0)
    }
    /// The catalogue as listings and candidate pools see it: the same snapshot without its
    /// archived definitions. It keeps `archived`, so a Collection member that names one is reported
    /// as archived rather than missing.
    pub fn active(&self) -> CatalogueSnapshot {
        let mut active = self.clone();
        if !self.archived.is_empty() {
            active
                .contents
                .retain(|content| !self.archived.contains(&entry(content).id.0));
        }
        active
    }
}

/// What the store keeps about one definition besides its document (migration 004).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentState {
    /// Archived: out of listings and candidate pools, still resolvable by ID.
    pub archived: bool,
    pub archived_at: Option<String>,
    /// When the application last applied a change to the definition.
    pub modified_at: Option<String>,
}
impl ContentState {
    /// A state without anything to store (no row needed).
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
}

/// A repository seen as listings and candidate pools see it: archived definitions are absent.
/// Resolution by ID (saved data, builders, details) uses the repository itself.
pub struct ActiveCatalogue<'a, R: CatalogueRepository>(pub &'a R);
impl<R: CatalogueRepository> CatalogueRepository for ActiveCatalogue<'_, R> {
    fn list(&self) -> AppResult<Vec<CatalogueEntry>> {
        let Some(snapshot) = self.snapshot()? else {
            return Ok(Vec::new());
        };
        let mut entries: Vec<_> = snapshot.contents.iter().map(entry).collect();
        entries.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(entries)
    }
    fn get_content(&self, id: &ContentId) -> AppResult<Option<Content>> {
        Ok(self
            .snapshot()?
            .and_then(|s| s.contents.into_iter().find(|c| entry(c).id == *id)))
    }
    fn snapshot(&self) -> AppResult<Option<CatalogueSnapshot>> {
        Ok(self.0.snapshot()?.map(|s| s.active()))
    }
}

/// What a catalogue store holds, read back WITHOUT validating it: the input `ValidatedCatalogue`
/// validates, and what the Audit inspects, so that a stored catalogue that no longer validates is
/// reported item by item instead of stopping at its first error.
#[derive(Debug, Clone)]
pub struct StoredCatalogue {
    pub info: PackInfo,
    pub revision: u64,
    pub documents: Vec<String>,
    pub stats_json: String,
    pub assets: AssetManifest,
    /// The local state of each definition that has one (archived, modified), by content ID.
    pub states: BTreeMap<String, ContentState>,
}
impl StoredCatalogue {
    pub fn validate(&self) -> AppResult<ValidatedCatalogue> {
        Ok(ValidatedCatalogue::new(
            self.info.clone(),
            self.documents.clone(),
            self.stats_json.clone(),
            self.assets.clone(),
        )?
        .at_revision(self.revision)
        .with_archived(self.archived()))
    }
    /// The archived content IDs.
    pub fn archived(&self) -> BTreeSet<String> {
        self.states
            .iter()
            .filter(|(_, state)| state.archived)
            .map(|(id, _)| id.clone())
            .collect()
    }
}
impl From<&ValidatedCatalogue> for StoredCatalogue {
    fn from(catalogue: &ValidatedCatalogue) -> Self {
        Self {
            info: catalogue.info.clone(),
            revision: catalogue.snapshot.revision,
            documents: catalogue.documents.clone(),
            stats_json: catalogue.stats_json.clone(),
            assets: catalogue.snapshot.assets.clone(),
            states: catalogue
                .snapshot
                .archived
                .iter()
                .map(|id| {
                    (
                        id.clone(),
                        ContentState {
                            archived: true,
                            ..Default::default()
                        },
                    )
                })
                .collect(),
        }
    }
}

/// The entities a definition declares: the Ninja itself, or each piece of a set.
pub(crate) fn content_entities(content: &Content) -> Vec<CatalogueEntity> {
    let owner_id = entry(content).id;
    match content {
        Content::NinjaDefinition(d) => vec![CatalogueEntity {
            id: EntityId(d.id.0.clone()),
            owner_id,
            kind: EntityKind::Ninja,
        }],
        Content::EquipmentSetDefinition(d) => d
            .pieces
            .iter()
            .map(|p| CatalogueEntity {
                id: EntityId(p.id.0.clone()),
                owner_id: owner_id.clone(),
                kind: EntityKind::EquipmentPiece,
            })
            .collect(),
        Content::AccessorySetDefinition(d) => d
            .pieces
            .iter()
            .map(|p| CatalogueEntity {
                id: EntityId(p.id.0.clone()),
                owner_id: owner_id.clone(),
                kind: EntityKind::AccessoryPiece,
            })
            .collect(),
    }
}
/// The stat registry's own consistency; returns the registered stat IDs.
pub(crate) fn check_stat_registry(stats: &StatCatalogue) -> AppResult<BTreeSet<String>> {
    let mut ids = BTreeSet::new();
    for stat in &stats.stats {
        if stat.id.0.trim().is_empty() || !ids.insert(stat.id.0.clone()) {
            return Err(format!("Empty or duplicate stat ID {}", stat.id).into());
        }
    }
    for relationship in &stats.relationships {
        if !ids.contains(&relationship.from.0) || !ids.contains(&relationship.to.0) {
            return Err("Unknown stat relationship endpoint".into());
        }
    }
    let mut group_ids = BTreeSet::new();
    for group in &stats.display_groups {
        if group.id.trim().is_empty()
            || group.display_name.trim().is_empty()
            || group.stat_ids.len() < 2
            || !group_ids.insert(group.id.clone())
            || group.stat_ids.iter().any(|s| !ids.contains(&s.0))
        {
            return Err(format!("Invalid stat display group {}", group.id).into());
        }
    }
    Ok(ids)
}
/// Every stat and status a definition refers to is registered.
pub(crate) fn check_content_references(
    content: &Content,
    stat_ids: &BTreeSet<String>,
    statuses: &[StatusDefinition],
) -> AppResult<()> {
    validate_stat_refs(&serde_json::to_value(content)?, stat_ids)?;
    crate::mechanics::validate_actions(&serde_json::to_value(content)?, Some(statuses))
}
/// Why a media link is refused: its entity is unknown, or the role does not fit the entity.
pub(crate) fn check_entity_asset(
    reference: &EntityAssetRef,
    entities: &BTreeMap<EntityId, EntityKind>,
) -> Result<(), (&'static str, String)> {
    let kind = entities.get(&reference.entity_id).ok_or_else(|| {
        (
            "ASSET_LINK_UNKNOWN_ENTITY",
            format!("Unknown asset entity {}", reference.entity_id.0),
        )
    })?;
    let compatible = match kind {
        EntityKind::Ninja => reference.role != AssetRole::ItemImage,
        EntityKind::EquipmentPiece | EntityKind::AccessoryPiece => {
            reference.role == AssetRole::ItemImage
        }
    };
    if !compatible {
        return Err((
            "ASSET_LINK_ROLE_INCOMPATIBLE",
            format!(
                "Asset role {:?} incompatible with entity {}",
                reference.role, reference.entity_id.0
            ),
        ));
    }
    Ok(())
}
impl ValidatedCatalogue {
    pub fn new(
        info: PackInfo,
        documents: Vec<String>,
        stats_json: String,
        assets: AssetManifest,
    ) -> AppResult<Self> {
        if info.id.trim().is_empty() || info.version.trim().is_empty() {
            return Err("Pack ID and version must be nonempty".into());
        }
        let assets = parse_assets(&serde_json::to_string(&assets)?)?;
        let contents = documents
            .iter()
            .map(|text| parse_content(text))
            .collect::<AppResult<Vec<_>>>()?;
        let stats = crate::mechanics::parse_stats(&stats_json)?;
        crate::status_management::validate_help_assets(&stats, &assets)?;
        let ids = check_stat_registry(&stats)?;
        let mut content_ids = BTreeSet::new();
        let mut entities = Vec::new();
        for content in &contents {
            let owner_id = entry(content).id;
            if owner_id.0.trim().is_empty() || !content_ids.insert(owner_id.clone()) {
                return Err(format!("Empty or duplicate content ID {owner_id}").into());
            }
            entities.extend(content_entities(content));
            check_content_references(content, &ids, &stats.statuses)?;
        }
        let mut entity_map = BTreeMap::new();
        for entity in &entities {
            if entity.id.0.trim().is_empty()
                || entity_map.insert(entity.id.clone(), entity.kind).is_some()
            {
                return Err(format!("Empty or duplicate entity ID {}", entity.id.0).into());
            }
        }
        for reference in &assets.entity_assets {
            check_entity_asset(reference, &entity_map).map_err(|(_, message)| message)?;
        }
        let snapshot = CatalogueSnapshot {
            info: info.clone(),
            contents,
            stats,
            assets,
            revision: 0,
            archived: BTreeSet::new(),
        };
        Ok(Self {
            info,
            documents,
            stats_json,
            snapshot,
            entities,
        })
    }
    /// The same catalogue, as the store holds it at `revision`.
    pub fn at_revision(mut self, revision: u64) -> Self {
        self.snapshot.revision = revision;
        self
    }
    /// The same catalogue with these content IDs archived (IDs it does not hold are ignored).
    pub fn with_archived(mut self, archived: BTreeSet<String>) -> Self {
        let present: BTreeSet<String> = self
            .snapshot
            .contents
            .iter()
            .map(|c| entry(c).id.0)
            .collect();
        self.snapshot.archived = archived.intersection(&present).cloned().collect();
        self
    }
    pub fn info(&self) -> &PackInfo {
        &self.info
    }
    pub fn documents(&self) -> &[String] {
        &self.documents
    }
    pub fn stats_json(&self) -> &str {
        &self.stats_json
    }
    pub fn snapshot(&self) -> &CatalogueSnapshot {
        &self.snapshot
    }
    pub fn entities(&self) -> &[CatalogueEntity] {
        &self.entities
    }
}
fn validate_stat_refs(value: &Value, stats: &BTreeSet<String>) -> AppResult<()> {
    match value {
        Value::Object(fields) => {
            for (key, value) in fields {
                if key == "stat_id" && !value.as_str().is_some_and(|id| stats.contains(id)) {
                    return Err(format!("Unknown stat reference {value}").into());
                }
                validate_stat_refs(value, stats)?;
            }
        }
        Value::Array(values) => {
            for value in values {
                validate_stat_refs(value, stats)?;
            }
        }
        _ => {}
    }
    Ok(())
}

pub trait CatalogueRepository {
    fn list(&self) -> AppResult<Vec<CatalogueEntry>>;
    fn get_content(&self, id: &ContentId) -> AppResult<Option<Content>>;
    /// One consistent read snapshot, even if another connection imports concurrently.
    fn snapshot(&self) -> AppResult<Option<CatalogueSnapshot>>;
}
pub trait CatalogueWriter {
    /// Replace only catalogue data atomically. This is not a partial import.
    fn replace_catalogue(&mut self, catalogue: &ValidatedCatalogue) -> AppResult<()>;
}
pub fn import_catalogue(
    repository: &mut impl CatalogueWriter,
    catalogue: &ValidatedCatalogue,
) -> AppResult<()> {
    repository.replace_catalogue(catalogue)
}
pub fn evaluate_repository_case(
    repository: &impl CatalogueRepository,
    id: &ContentId,
    case: &CalculationCase,
) -> AppResult<EvaluationResult> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let content = snapshot
        .contents
        .iter()
        .find(|c| entry(c).id == *id)
        .ok_or_else(|| format!("Unknown content {id}"))?;
    evaluate_content_case(content, &snapshot.stats, case)
}

#[derive(Debug, Default)]
pub struct InMemoryCatalogue {
    data: Option<CatalogueSnapshot>,
}
impl CatalogueWriter for InMemoryCatalogue {
    /// The revision rule of every store: a write that changes the catalogue is the next revision,
    /// rewriting the same catalogue keeps the current one.
    fn replace_catalogue(&mut self, catalogue: &ValidatedCatalogue) -> AppResult<()> {
        let previous = self.data.as_ref().map_or(0, |s| s.revision);
        let unchanged = match &self.data {
            Some(current) => {
                serde_json::to_value(current)? == serde_json::to_value(&catalogue.snapshot)?
            }
            None => false,
        };
        let mut snapshot = catalogue.snapshot.clone();
        snapshot.revision = if unchanged { previous } else { previous + 1 };
        self.data = Some(snapshot);
        Ok(())
    }
}
impl CatalogueRepository for InMemoryCatalogue {
    fn list(&self) -> AppResult<Vec<CatalogueEntry>> {
        let mut entries: Vec<_> = self
            .data
            .iter()
            .flat_map(|s| s.contents.iter().map(entry))
            .collect();
        entries.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(entries)
    }
    fn get_content(&self, id: &ContentId) -> AppResult<Option<Content>> {
        Ok(self
            .data
            .iter()
            .flat_map(|s| &s.contents)
            .find(|c| entry(c).id == *id)
            .cloned())
    }
    fn snapshot(&self) -> AppResult<Option<CatalogueSnapshot>> {
        Ok(self.data.clone())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportManifest {
    schema_version: String,
    pack_id: String,
    pack_version: String,
    content_files: Vec<AssetRelativePath>,
    stats_file: AssetRelativePath,
    assets_file: Option<AssetRelativePath>,
}
/// All paths are explicitly declared relative to root, never derived from entity names.
pub fn load_catalogue(root: &Path, manifest_path: &Path) -> AppResult<ValidatedCatalogue> {
    let manifest: ImportManifest = serde_json::from_str(&fs::read_to_string(manifest_path)?)?;
    if manifest.schema_version != "0.1" {
        return Err("Unsupported catalogue manifest schema".into());
    }
    let read = |p: &AssetRelativePath| -> AppResult<String> {
        let path = root.join(p.as_str());
        Ok(fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?)
    };
    let documents = manifest
        .content_files
        .iter()
        .map(read)
        .collect::<AppResult<Vec<_>>>()?;
    let assets = manifest
        .assets_file
        .as_ref()
        .map(|p| parse_assets(&read(p)?))
        .transpose()?
        .unwrap_or_default();
    ValidatedCatalogue::new(
        PackInfo {
            id: manifest.pack_id,
            version: manifest.pack_version,
        },
        documents,
        read(&manifest.stats_file)?,
        assets,
    )
}
