//! Catalogue media metadata. No file access or decoding.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AssetId(String);
impl AssetId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl TryFrom<String> for AssetId {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let suffix = value
            .strip_prefix("asset:")
            .ok_or("AssetId must start with asset:")?;
        if suffix.is_empty()
            || !suffix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
        {
            return Err("AssetId needs a nonempty portable identifier".into());
        }
        Ok(Self(value))
    }
}
impl From<AssetId> for String {
    fn from(value: AssetId) -> Self {
        value.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntityId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AssetRelativePath(String);
impl AssetRelativePath {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl TryFrom<String> for AssetRelativePath {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        for segment in value.split('/') {
            let stem = segment
                .split('.')
                .next()
                .unwrap_or_default()
                .to_ascii_uppercase();
            let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                || (stem.len() == 4
                    && (stem.starts_with("COM") || stem.starts_with("LPT"))
                    && matches!(stem.as_bytes()[3], b'1'..=b'9'));
            if segment.is_empty()
                || segment == "."
                || segment == ".."
                || segment.ends_with('.')
                || reserved
                || !segment
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            {
                return Err(format!("Invalid portable asset path: {value}"));
            }
        }
        Ok(Self(value))
    }
}
impl From<AssetRelativePath> for String {
    fn from(value: AssetRelativePath) -> Self {
        value.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AssetRole {
    Portrait,
    StatsCard,
    SkillPreview,
    ItemImage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetDefinition {
    pub id: AssetId,
    pub relative_path: AssetRelativePath,
    pub media_type: String,
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityAssetRef {
    pub entity_id: EntityId,
    pub role: AssetRole,
    pub asset_id: AssetId,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetManifest {
    pub schema_version: String,
    pub assets: Vec<AssetDefinition>,
    pub entity_assets: Vec<EntityAssetRef>,
}
impl Default for AssetManifest {
    fn default() -> Self {
        Self {
            schema_version: "0.1".into(),
            assets: vec![],
            entity_assets: vec![],
        }
    }
}
impl AssetManifest {
    /// Entity existence and role compatibility require the catalogue, checked on import.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != "0.1" {
            return Err("Unsupported asset schema version".into());
        }
        let mut ids = BTreeSet::new();
        for asset in &self.assets {
            if !ids.insert(&asset.id) {
                return Err(format!("Duplicate asset {}", asset.id.as_str()));
            }
            let parts: Vec<_> = asset.media_type.split('/').collect();
            if parts.len() != 2
                || parts.iter().any(|s| {
                    s.is_empty()
                        || !s
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&b))
                })
            {
                return Err(format!("Invalid media type {}", asset.media_type));
            }
        }
        let mut refs = BTreeSet::new();
        for reference in &self.entity_assets {
            if reference.entity_id.0.trim().is_empty() {
                return Err("Empty entity ID".into());
            }
            if !ids.contains(&reference.asset_id) {
                return Err(format!("Unknown asset {}", reference.asset_id.as_str()));
            }
            if !refs.insert(reference) {
                return Err("Duplicate entity/role/asset reference".into());
            }
        }
        Ok(())
    }
}
