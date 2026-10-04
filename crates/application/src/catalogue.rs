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
        let mut content_ids = BTreeSet::new();
        let mut entities = Vec::new();
        for content in &contents {
            let owner_id = entry(content).id;
            if owner_id.0.trim().is_empty() || !content_ids.insert(owner_id.clone()) {
                return Err(format!("Empty or duplicate content ID {owner_id}").into());
            }
            match content {
                Content::NinjaDefinition(d) => entities.push(CatalogueEntity {
                    id: EntityId(d.id.0.clone()),
                    owner_id: owner_id.clone(),
                    kind: EntityKind::Ninja,
                }),
                Content::EquipmentSetDefinition(d) => {
                    for p in &d.pieces {
                        entities.push(CatalogueEntity {
                            id: EntityId(p.id.0.clone()),
                            owner_id: owner_id.clone(),
                            kind: EntityKind::EquipmentPiece,
                        });
                    }
                }
                Content::AccessorySetDefinition(d) => {
                    for p in &d.pieces {
                        entities.push(CatalogueEntity {
                            id: EntityId(p.id.0.clone()),
                            owner_id: owner_id.clone(),
                            kind: EntityKind::AccessoryPiece,
                        });
                    }
                }
            }
            validate_stat_refs(&serde_json::to_value(content)?, &ids)?;
            crate::mechanics::validate_actions(
                &serde_json::to_value(content)?,
                Some(&stats.statuses),
            )?;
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
            let kind = entity_map
                .get(&reference.entity_id)
                .ok_or_else(|| format!("Unknown asset entity {}", reference.entity_id.0))?;
            let compatible = match kind {
                EntityKind::Ninja => reference.role != AssetRole::ItemImage,
                EntityKind::EquipmentPiece | EntityKind::AccessoryPiece => {
                    reference.role == AssetRole::ItemImage
                }
            };
            if !compatible {
                return Err(format!(
                    "Asset role {:?} incompatible with entity {}",
                    reference.role, reference.entity_id.0
                )
                .into());
            }
        }
        let snapshot = CatalogueSnapshot {
            info: info.clone(),
            contents,
            stats,
            assets,
        };
        Ok(Self {
            info,
            documents,
            stats_json,
            snapshot,
            entities,
        })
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
    fn replace_catalogue(&mut self, catalogue: &ValidatedCatalogue) -> AppResult<()> {
        self.data = Some(catalogue.snapshot.clone());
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
