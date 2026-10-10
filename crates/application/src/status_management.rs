//! Status identity/help edits stored by normal GDM transactions. Original mechanics are
//! preserved; new custom definitions deliberately carry no inferred combat mechanics.
use crate::catalogue_apply::Operation;
use crate::{
    AppResult,
    catalogue::*,
    catalogue_apply::*,
    draft::{MediaSource, staged_problem},
};
use domain::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

pub const CUSTOM_PREFIX: &str = "status:custom_";
const BUILTIN_HELP: &str = include_str!("../../../frontend/src/status-help/catalogue.json");
const HELP_BINDINGS: &str = include_str!("../../../frontend/src/status-help/cc-mechanics.json");

fn help_id(id: &str) -> String {
    let bindings: Value = serde_json::from_str(HELP_BINDINGS).expect("embedded help bindings");
    bindings[id]["help_id"].as_str().unwrap_or(id).into()
}
fn builtin_help(id: &str) -> Option<Value> {
    let help: Value = serde_json::from_str(BUILTIN_HELP).expect("embedded status help");
    let identity = help_id(id);
    help["definitions"]
        .as_array()?
        .iter()
        .find(|h| h["id"] == identity)
        .cloned()
}
fn category(help: &Value) -> String {
    match help["category"].as_str() {
        Some("Crowd control") => "CONTROL",
        Some("Buff" | "Protection") => "BUFF",
        _ => "DEBUFF",
    }
    .into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusDraft {
    pub base_revision: u64,
    pub target_id: Option<String>,
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub aliases: Vec<String>,
    pub default_magnitude: Option<f64>,
    pub removal_policy: Option<RemovalPolicy>,
    /// Null removes the icon. A registered source must already belong to this catalogue.
    pub icon: Option<MediaSource>,
    #[serde(default)]
    pub builtin_icon: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatusEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub aliases: Vec<String>,
    pub default_magnitude: Option<f64>,
    pub removal_policy: Option<RemovalPolicy>,
    pub icon: Option<AssetDefinition>,
    pub custom: bool,
    pub edited: bool,
    pub builtin_icon: Option<String>,
}

fn custom(s: &StatusDefinition) -> bool {
    s.id.starts_with(CUSTOM_PREFIX) && s.help.is_some()
}

/// Help-only originals are exposed without changing the stored mechanics registry on reads.
/// Their existing help identity is persisted only when the user applies an edit.
fn unregistered_help(stats: &StatCatalogue) -> Vec<StatusDefinition> {
    let represented: BTreeSet<_> = stats.statuses.iter().map(|s| help_id(&s.id)).collect();
    let help: Value = serde_json::from_str(BUILTIN_HELP).expect("embedded status help");
    help["definitions"]
        .as_array()
        .expect("embedded definitions")
        .iter()
        .filter(|h| !represented.contains(h["id"].as_str().expect("help identity")))
        .map(|h| StatusDefinition {
            id: h["id"].as_str().expect("help identity").into(),
            display_name: h["name"].as_str().expect("help name").into(),
            aliases: h["aliases"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            removal_policy: Some(match h["removal"].as_str() {
                Some(
                    "Can be cleansed."
                    | "Can be cleansed unless the applying source explicitly states otherwise.",
                ) => RemovalPolicy::Cleansable,
                Some("Cannot be cleansed.") => RemovalPolicy::Uncleansable,
                _ => RemovalPolicy::Special,
            }),
            default_magnitude: h["defaultMagnitude"].as_f64(),
            mechanics: vec![],
            control_function: None,
            help: None,
        })
        .collect()
}

fn editable_status(stats: &StatCatalogue, id: &str) -> Option<StatusDefinition> {
    stats
        .statuses
        .iter()
        .find(|s| s.id == id)
        .cloned()
        .or_else(|| unregistered_help(stats).into_iter().find(|s| s.id == id))
}

pub fn list(stored: &StoredCatalogue) -> AppResult<Vec<StatusEntry>> {
    let stats = crate::mechanics::parse_stats(&stored.stats_json)?;
    let help_only = unregistered_help(&stats);
    let mut entries: Vec<_> = stats
        .statuses
        .iter()
        .chain(help_only.iter())
        .map(|s| {
            let builtin = builtin_help(&s.id);
            let mut aliases = s.aliases.clone();
            if s.help.is_none() {
                if let Some(help) = &builtin {
                    aliases.extend(
                        help["aliases"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .map(str::to_owned),
                    );
                    if let Some(name) = help["name"].as_str() {
                        aliases.push(name.into());
                    }
                }
                aliases.sort();
                aliases.dedup();
            }
            StatusEntry {
                id: s.id.clone(),
                name: s.display_name.clone(),
                aliases,
                default_magnitude: s.default_magnitude,
                removal_policy: s.removal_policy,
                category: s
                    .help
                    .as_ref()
                    .map(|h| h.category.clone())
                    .unwrap_or_else(|| {
                        builtin
                            .as_ref()
                            .map(category)
                            .unwrap_or_else(|| "DEBUFF".into())
                    }),
                description: s
                    .help
                    .as_ref()
                    .map(|h| h.description.clone())
                    .unwrap_or_else(|| {
                        builtin
                            .as_ref()
                            .and_then(|h| h["description"].as_str())
                            .unwrap_or("")
                            .into()
                    }),
                icon: s
                    .help
                    .as_ref()
                    .and_then(|h| h.icon_asset_id.as_ref())
                    .and_then(|id| stored.assets.assets.iter().find(|a| &a.id == id))
                    .cloned(),
                custom: custom(s),
                edited: s.help.is_some(),
                builtin_icon: match &s.help {
                    Some(h) => h.builtin_icon.clone(),
                    None => builtin
                        .as_ref()
                        .and_then(|h| h["icon"].as_str())
                        .map(str::to_owned),
                },
            }
        })
        .collect();
    entries.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
    Ok(entries)
}

pub fn icon_ids(stats: &StatCatalogue) -> BTreeSet<AssetId> {
    stats
        .statuses
        .iter()
        .filter_map(|s| s.help.as_ref()?.icon_asset_id.clone())
        .collect()
}

pub fn validate_help_assets(stats: &StatCatalogue, assets: &AssetManifest) -> AppResult<()> {
    for id in icon_ids(stats) {
        let asset = assets
            .assets
            .iter()
            .find(|a| a.id == id)
            .ok_or("Unknown status icon asset")?;
        if !["image/png", "image/jpeg"].contains(&asset.media_type.as_str()) {
            return Err("Status icons must be PNG or JPEG".into());
        }
    }
    for s in &stats.statuses {
        if let Some(icon) = s.help.as_ref().and_then(|h| h.builtin_icon.as_ref())
            && builtin_help(&s.id)
                .as_ref()
                .and_then(|h| h["icon"].as_str())
                != Some(icon.as_str())
        {
            return Err("Unknown original status icon".into());
        }
        if let Some(help) = &s.help
            && (!["BUFF", "DEBUFF", "CONTROL"].contains(&help.category.as_str())
                || help.description.trim().is_empty())
        {
            return Err("Invalid status help category or description".into());
        }
    }
    Ok(())
}

fn refusal(code: &'static str, message: impl Into<String>) -> WriteRefusal {
    WriteRefusal {
        code,
        message: message.into(),
        issues: vec![],
    }
}
fn read(stored: &StoredCatalogue, revision: u64) -> Result<StatCatalogue, WriteRefusal> {
    if stored.revision != revision {
        return Err(refusal(
            "STALE_REVISION",
            crate::catalogue_apply::STALE_MESSAGE,
        ));
    }
    crate::mechanics::parse_stats(&stored.stats_json)
        .map_err(|e| refusal("CATALOGUE_INVALID", e.to_string()))
}

fn ensure_custom(stats: &StatCatalogue, id: &str) -> Result<(), WriteRefusal> {
    let s = editable_status(stats, id).ok_or_else(|| refusal("NOT_FOUND", "Status not found"))?;
    if !custom(&s) {
        return Err(refusal(
            "STATUS_READ_ONLY",
            "Original statuses cannot be deleted",
        ));
    }
    Ok(())
}

fn validate_names(draft: &StatusDraft, stats: &StatCatalogue) -> Result<Vec<String>, WriteRefusal> {
    let slug = draft.id.strip_prefix(CUSTOM_PREFIX).unwrap_or("");
    if draft.target_id.is_none()
        && (slug.is_empty()
            || !slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'))
    {
        return Err(refusal(
            "INVALID",
            "Custom status IDs must start with status:custom_ and contain lowercase letters, digits or underscores",
        ));
    }
    if draft.name.trim().is_empty() || draft.description.trim().is_empty() {
        return Err(refusal(
            "INVALID",
            "A status requires a name and description",
        ));
    }
    if !["BUFF", "DEBUFF", "CONTROL"].contains(&draft.category.as_str())
        || draft
            .default_magnitude
            .is_some_and(|m| !m.is_finite() || m < 0.0)
    {
        return Err(refusal("INVALID", "Invalid category or default magnitude"));
    }
    let mut occupied: BTreeSet<String> = stats
        .statuses
        .iter()
        .filter(|s| Some(&s.id) != draft.target_id.as_ref())
        .flat_map(|s| {
            std::iter::once(&s.id)
                .chain(std::iter::once(&s.display_name))
                .chain(s.aliases.iter())
        })
        .map(|s| normalized_name(s))
        .collect();
    let help: Value = serde_json::from_str(BUILTIN_HELP).expect("embedded status help is valid");
    for s in help["definitions"]
        .as_array()
        .expect("embedded definitions")
    {
        if draft
            .target_id
            .as_ref()
            .is_some_and(|id| s["id"] == help_id(id))
        {
            continue;
        }
        for name in std::iter::once(s["name"].as_str())
            .chain(std::iter::once(s["id"].as_str()))
            .chain(
                s["aliases"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(Value::as_str),
            )
            .flatten()
        {
            occupied.insert(normalized_name(name));
        }
    }
    for name in std::iter::once(&draft.id)
        .chain(std::iter::once(&draft.name))
        .chain(draft.aliases.iter().filter(|a| !a.trim().is_empty()))
    {
        let name = normalized_name(name);
        if name.is_empty() || occupied.contains(&name) {
            return Err(refusal(
                "STATUS_NAME_CONFLICT",
                "Status ID, name or alias is empty or conflicts with an existing status",
            ));
        }
    }
    let mut aliases = BTreeSet::new();
    Ok(draft
        .aliases
        .iter()
        .map(|a| a.trim().to_owned())
        .filter(|a| !a.is_empty())
        .filter(|a| {
            normalized_name(a) != normalized_name(&draft.name)
                && a != &draft.id
                && aliases.insert(normalized_name(a))
        })
        .collect())
}

fn normalized_name(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn plan_save(draft: &StatusDraft, stored: &StoredCatalogue) -> Result<WritePlan, WriteRefusal> {
    let mut stats = read(stored, draft.base_revision)?;
    let operation = if let Some(target) = &draft.target_id {
        if editable_status(&stats, target).is_none() {
            return Err(refusal("NOT_FOUND", "Status not found"));
        }
        if target != &draft.id {
            return Err(refusal("INVALID", "A saved status ID cannot change"));
        }
        Operation::Edit
    } else {
        Operation::Create
    };
    let aliases = validate_names(draft, &stats)?;
    if let Some(icon) = &draft.builtin_icon
        && (draft.icon.is_some()
            || builtin_help(&draft.id)
                .as_ref()
                .and_then(|h| h["icon"].as_str())
                != Some(icon.as_str()))
    {
        return Err(refusal("INVALID", "Invalid original status icon"));
    }
    let mut next = stored.clone();
    let mut staged = vec![];
    let icon = if let Some(source) = &draft.icon {
        if let MediaSource::Staged {
            sha256,
            media_type,
            extension,
            size,
            ..
        } = source
            && (*size == 0 || staged_problem(sha256, media_type, extension).is_some())
        {
            return Err(refusal("INVALID", "Invalid staged icon"));
        }
        let asset = source
            .definition()
            .ok_or_else(|| refusal("INVALID", "Invalid icon"))?;
        if !["image/png", "image/jpeg"].contains(&asset.media_type.as_str()) {
            return Err(refusal("INVALID", "Status icons must be PNG or JPEG"));
        }
        let existing = next.assets.assets.iter().find(|a| a.id == asset.id);
        if matches!(source, MediaSource::Registered { .. }) && existing != Some(&asset) {
            return Err(refusal(
                "INVALID",
                "The registered icon is not in this catalogue",
            ));
        }
        if existing.is_some_and(|a| a != &asset) {
            return Err(refusal("INVALID", "Icon asset identity conflict"));
        }
        if existing.is_none() {
            next.assets.assets.push(asset.clone());
            if let MediaSource::Staged { sha256, .. } = source {
                staged.push(StagedFile {
                    relative_path: asset.relative_path.as_str().into(),
                    file_name: asset
                        .relative_path
                        .as_str()
                        .rsplit('/')
                        .next()
                        .unwrap()
                        .into(),
                    sha256: sha256.clone(),
                });
            }
        }
        Some(asset.id)
    } else {
        None
    };
    let old_icons = icon_ids(&stats);
    let definition = StatusDefinition {
        id: draft.id.clone(),
        display_name: draft.name.trim().into(),
        aliases,
        default_magnitude: draft.default_magnitude,
        removal_policy: draft.removal_policy,
        mechanics: stats
            .statuses
            .iter()
            .find(|s| s.id == draft.id)
            .map(|s| s.mechanics.clone())
            .unwrap_or_default(),
        control_function: stats
            .statuses
            .iter()
            .find(|s| s.id == draft.id)
            .and_then(|s| s.control_function),
        help: Some(StatusHelp {
            category: draft.category.clone(),
            description: draft.description.trim().into(),
            icon_asset_id: icon,
            builtin_icon: draft.builtin_icon.clone(),
        }),
    };
    if let Some(old) = stats.statuses.iter_mut().find(|s| s.id == draft.id) {
        if serde_json::to_value(&old).unwrap() == serde_json::to_value(&definition).unwrap() {
            return Err(refusal("NO_CHANGES", "No status changes to apply"));
        }
        *old = definition;
    } else {
        stats.statuses.push(definition);
    }
    finish(
        next,
        stats,
        old_icons,
        operation,
        &draft.id,
        &draft.name,
        staged,
    )
}

#[derive(Debug, Clone, Serialize)]
pub struct StatusReferenceEntry {
    pub id: String,
    pub name: String,
}

fn mentions(text: &str, name: &str) -> bool {
    let text = normalized_name(text);
    let name = normalized_name(name);
    text.match_indices(&name).any(|(i, _)| {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        !text[..i].chars().next_back().is_some_and(word)
            && !text[i + name.len()..].chars().next().is_some_and(word)
    })
}
fn referenced(value: &Value, s: &StatusDefinition) -> bool {
    match value {
        Value::String(text) => {
            text == &s.id
                || std::iter::once(&s.display_name)
                    .chain(s.aliases.iter())
                    .any(|a| mentions(text, a))
        }
        Value::Array(values) => values.iter().any(|v| referenced(v, s)),
        Value::Object(values) => values.values().any(|v| referenced(v, s)),
        _ => false,
    }
}
pub fn references(stored: &StoredCatalogue, id: &str) -> AppResult<Vec<StatusReferenceEntry>> {
    let stats = crate::mechanics::parse_stats(&stored.stats_json)?;
    let s = editable_status(&stats, id).ok_or("Status not found")?;
    let mut out = vec![];
    for doc in &stored.documents {
        let value: Value = serde_json::from_str(doc)?;
        if referenced(&value, &s) {
            out.push(StatusReferenceEntry {
                id: value["id"].as_str().unwrap_or_default().into(),
                name: value["name"].as_str().unwrap_or_default().into(),
            });
        }
    }
    Ok(out)
}

pub fn plan_delete(
    stored: &StoredCatalogue,
    id: &str,
    revision: u64,
) -> Result<WritePlan, WriteRefusal> {
    let mut stats = read(stored, revision)?;
    ensure_custom(&stats, id)?;
    let refs = references(stored, id).map_err(|e| refusal("CATALOGUE_INVALID", e.to_string()))?;
    if !refs.is_empty() {
        return Err(refusal(
            "DELETE_REFERENCED",
            format!(
                "Status is used by: {}",
                refs.iter()
                    .map(|r| r.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }
    let name = stats
        .statuses
        .iter()
        .find(|s| s.id == id)
        .unwrap()
        .display_name
        .clone();
    let old_icons = icon_ids(&stats);
    stats.statuses.retain(|s| s.id != id);
    finish(
        stored.clone(),
        stats,
        old_icons,
        Operation::Delete,
        id,
        &name,
        vec![],
    )
}

fn finish(
    mut next: StoredCatalogue,
    stats: StatCatalogue,
    old_icons: BTreeSet<AssetId>,
    operation: Operation,
    id: &str,
    name: &str,
    staged: Vec<StagedFile>,
) -> Result<WritePlan, WriteRefusal> {
    let mut used = icon_ids(&stats);
    used.extend(next.assets.entity_assets.iter().map(|l| l.asset_id.clone()));
    next.assets
        .assets
        .retain(|a| !old_icons.contains(&a.id) || used.contains(&a.id));
    next.stats_json =
        serde_json::to_string(&stats).map_err(|e| refusal("INVALID", e.to_string()))?;
    let catalogue = next
        .validate()
        .map_err(|e| refusal("CATALOGUE_INVALID", e.to_string()))?;
    Ok(WritePlan {
        operation,
        content_id: id.into(),
        content_name: name.into(),
        expected_revision: next.revision,
        catalogue,
        states: next.states,
        staged,
        warnings: vec![],
    })
}
