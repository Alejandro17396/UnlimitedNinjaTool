//! Game Data Manager, second milestone: a **Draft** is a change to the catalogue that is not
//! applied. It can be created, edited, validated and previewed; nothing in this module writes the
//! catalogue, the media or the user data (there is no Apply yet, see docs/40).
//!
//! The Draft's source of truth is its `document`: the complete JSON text of one definition, exactly
//! what an Apply would store (ADR-015 keeps stored text verbatim). It is never rebuilt from domain
//! types or from a form: a form edits the paths it knows inside this document and leaves every
//! other field (unknown `extra` fields, complex effects, notes, evidence) as it was.
//!
//! - `new_draft`, `edit_draft`, `duplicate_draft`, `import_draft` make Drafts from the stored
//!   catalogue (read, never changed). Every Draft carries the `catalogue_revision` it was made on.
//! - `evaluate` validates a Draft alone (`content_issues`) and in the context of the current
//!   catalogue (the Audit's checks over the catalogue with the Draft substituted, in memory),
//!   computes its change against the stored definition on the canonical form, renders the Library
//!   detail of the Draft over an in-memory overlay, lists its media and its impact.
use crate::{
    AppResult,
    catalogue::{
        CatalogueSnapshot, ContentKind, InMemoryCatalogue, StoredCatalogue, import_catalogue,
    },
    catalogue_audit::{AuditInput, MediaFiles, MediaProbe, UserDataAudit, audit},
    catalogue_update::canonical_document,
    content_issues,
    desktop::{DetailDto, catalogue_detail},
    issue::{IssueScope, Severity, ValidationIssue, has_errors},
    user_data::{
        CollectionRepository, SavedFormationRepository, SavedLoadoutRepository,
        SavedNinjaBuildRepository,
    },
    vocabulary,
};
use domain::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// The `format` of the versioned exchange envelope. The simple canonical document (one definition,
/// as the catalogue stores it) is always accepted as well.
pub const ENVELOPE_FORMAT: &str = "unlimited-ninja/entry";
pub const ENVELOPE_VERSIONS: &[&str] = &["1"];
/// The segment that marks content created in the application (`ninja:custom:<slug>`). It keeps
/// the kind prefix every ID convention and listing relies on, and can never collide with the IDs
/// packages use (they have no `custom` segment).
pub const CUSTOM_SEGMENT: &str = "custom";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DraftMode {
    /// A new definition.
    Create,
    /// A new version of an existing definition (`target_id`); its identities are immutable.
    Edit,
    /// A new definition copied from `target_id`, with new identities.
    Duplicate,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DraftOrigin {
    /// Made in the application (New, Edit, Duplicate).
    Manual,
    /// Imported from a simple canonical document.
    ImportJson,
    /// Imported from the versioned envelope (`ENVELOPE_FORMAT`).
    ImportEnvelope,
    /// The original version of a package or seed definition (`restore_original_draft`).
    RestoreOriginal,
}

/// The folder (under the installed media root) and the asset ID prefix of media added in the
/// application. Content-addressed: `user/<sha256>.<ext>`, `asset:user:<sha256>`. The same bytes are
/// always the same file and the same asset; a replaced image is a new asset, never overwritten.
pub const USER_ASSET_DIR: &str = "user";
pub const USER_ASSET_PREFIX: &str = "asset:user:";
/// The media types an image can be staged as, with the one extension each is stored with.
pub const STAGED_MEDIA_TYPES: &[(&str, &str)] = &[
    ("image/png", "png"),
    ("image/jpeg", "jpg"),
    ("image/gif", "gif"),
    ("image/webp", "webp"),
];

/// Where the file of a media change comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MediaSource {
    /// A file the user chose and the application staged (checked by its signature, hashed): at
    /// Apply it is copied to `user/<sha256>.<ext>` and registered as `asset:user:<sha256>`.
    Staged {
        sha256: String,
        media_type: String,
        extension: String,
        size: u64,
        /// The chosen file's name (shown only; never used to name anything).
        #[serde(default)]
        file_name: Option<String>,
    },
    /// An asset the catalogue, the package baseline or the seed already declares (Restore
    /// original links the original images back).
    Registered { asset: AssetDefinition },
}
impl MediaSource {
    /// The asset definition this source is registered as (`None` for a malformed staged file).
    pub fn definition(&self) -> Option<AssetDefinition> {
        match self {
            Self::Staged {
                sha256,
                media_type,
                extension,
                ..
            } => Some(AssetDefinition {
                id: format!("{USER_ASSET_PREFIX}{sha256}").try_into().ok()?,
                relative_path: format!("{USER_ASSET_DIR}/{sha256}.{extension}")
                    .try_into()
                    .ok()?,
                media_type: media_type.clone(),
            }),
            Self::Registered { asset } => Some(asset.clone()),
        }
    }
}
/// The staged file's problem, if any: a SHA-256 in lowercase hex and one of `STAGED_MEDIA_TYPES`
/// with its own extension.
pub fn staged_problem(sha256: &str, media_type: &str, extension: &str) -> Option<String> {
    if sha256.len() != 64
        || !sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Some(format!("{sha256:?} is not a SHA-256 digest"));
    }
    if !STAGED_MEDIA_TYPES.contains(&(media_type, extension)) {
        return Some(format!(
            "{media_type} (.{extension}) is not a supported image type"
        ));
    }
    None
}
/// One image change of a Draft: the image of `role` for `entity_id` (the Ninja, or one piece of the
/// set) becomes `source`, replacing any image it had for that role, or is removed (`None`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftMediaChange {
    pub entity_id: String,
    pub role: AssetRole,
    pub source: Option<MediaSource>,
}

/// A change to the catalogue that is not applied yet. Lives in memory only.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Draft {
    pub kind: ContentKind,
    pub mode: DraftMode,
    /// EDIT: the definition this Draft replaces. DUPLICATE: the definition it was copied from.
    pub target_id: Option<String>,
    /// The `catalogue_revision` the Draft was made on: Apply refuses it when the catalogue has
    /// moved on (optimistic lock), and it is shown as stale.
    pub base_revision: u64,
    /// The complete JSON document, the Draft's only source of truth.
    pub document: String,
    pub origin: DraftOrigin,
    /// The imported file's name, when there was one.
    #[serde(default)]
    pub origin_label: Option<String>,
    /// What the import itself found (unsupported envelope parts, an ID that already exists).
    #[serde(default)]
    pub import_issues: Vec<ValidationIssue>,
    /// Image changes, applied with the document and never before it: a staged file is not an
    /// asset until Apply registers it.
    #[serde(default)]
    pub media: Vec<DraftMediaChange>,
}

fn kind_code(kind: &ContentKind) -> &'static str {
    match kind {
        ContentKind::NinjaDefinition => "ninja_definition",
        ContentKind::EquipmentSetDefinition => "equipment_set_definition",
        ContentKind::AccessorySetDefinition => "accessory_set_definition",
    }
}
fn kind_of(code: &str) -> Option<ContentKind> {
    match code {
        "ninja_definition" => Some(ContentKind::NinjaDefinition),
        "equipment_set_definition" => Some(ContentKind::EquipmentSetDefinition),
        "accessory_set_definition" => Some(ContentKind::AccessorySetDefinition),
        _ => None,
    }
}
fn scope_of(kind: &ContentKind) -> IssueScope {
    match kind {
        ContentKind::NinjaDefinition => IssueScope::Ninja,
        ContentKind::EquipmentSetDefinition => IssueScope::Equipment,
        ContentKind::AccessorySetDefinition => IssueScope::Accessory,
    }
}
/// The ID prefixes of a kind: the definition's and its pieces'.
pub fn id_prefixes(kind: &ContentKind) -> (&'static str, Option<&'static str>) {
    match kind {
        ContentKind::NinjaDefinition => ("ninja:", None),
        ContentKind::EquipmentSetDefinition => ("equipment_set:", Some("equipment_piece:")),
        ContentKind::AccessorySetDefinition => ("accessory_set:", Some("accessory_piece:")),
    }
}
fn json_text(value: &str) -> String {
    serde_json::to_string(value).expect("a string serializes")
}

/// Lowercase `[a-z0-9_]` slug of a name or ID segment (never empty).
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    let out = out.trim_end_matches('_').to_owned();
    if out.is_empty() { "new".into() } else { out }
}
/// `base`, or `base_2`, `base_3`, ... : the first one not in `used`.
fn unique(base: String, used: &BTreeSet<String>) -> String {
    if !used.contains(&base) {
        return base;
    }
    (2..)
        .map(|n| format!("{base}_{n}"))
        .find(|candidate| !used.contains(candidate))
        .expect("an unused suffix exists")
}

/// The stored documents, parsed (a document that is not JSON is skipped: the Audit reports it).
fn stored_values(stored: &StoredCatalogue) -> Vec<Value> {
    stored
        .documents
        .iter()
        .filter_map(|text| serde_json::from_str(text).ok())
        .collect()
}
fn doc_id(value: &Value) -> Option<&str> {
    value.get("id").and_then(Value::as_str)
}
fn piece_ids(value: &Value) -> Vec<String> {
    value
        .get("pieces")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|p| p.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect()
}
/// Every content and piece ID the stored catalogue uses.
fn used_ids(stored: &StoredCatalogue) -> BTreeSet<String> {
    stored_values(stored)
        .iter()
        .flat_map(|doc| {
            let mut ids = piece_ids(doc);
            ids.extend(doc_id(doc).map(str::to_owned));
            ids
        })
        .collect()
}
/// The effect and skill IDs a document declares, in document order, each once.
fn internal_ids(value: &Value) -> (Vec<String>, Vec<String>) {
    fn effects(value: &Value, out: &mut Vec<String>) {
        match value {
            Value::Object(fields) => {
                if fields.contains_key("trigger")
                    && fields.contains_key("actions")
                    && let Some(id) = fields.get("id").and_then(Value::as_str)
                    && !out.iter().any(|known| known == id)
                {
                    out.push(id.to_owned());
                }
                fields.values().for_each(|child| effects(child, out));
            }
            Value::Array(values) => values.iter().for_each(|child| effects(child, out)),
            _ => {}
        }
    }
    let mut effect_ids = Vec::new();
    effects(value, &mut effect_ids);
    let mut skill_ids = Vec::new();
    let skills = value.get("skills").and_then(Value::as_array);
    for skill in skills
        .into_iter()
        .flatten()
        .chain(value.get("normal_attack"))
    {
        if let Some(id) = skill.get("id").and_then(Value::as_str)
            && !skill_ids.iter().any(|known| known == id)
        {
            skill_ids.push(id.to_owned());
        }
    }
    (effect_ids, skill_ids)
}

/// Replaces, in one pass, every JSON string token whose exact content is a key of `map`. Only
/// whole strings are replaced (never a part of one, never text inside a string such as a quoted
/// JSON document), and the rest of the text (order, formatting, other values) is kept as it is.
fn rewrite_strings(text: &str, map: &BTreeMap<String, String>) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let (mut copied, mut i) = (0, 0);
    while i < bytes.len() {
        if bytes[i] != b'"' {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < bytes.len() && bytes[end] != b'"' {
            end += if bytes[end] == b'\\' { 2 } else { 1 };
        }
        if end >= bytes.len() {
            break;
        }
        if let Some(new) = map.get(&text[start..end]) {
            out.push_str(&text[copied..i]);
            out.push_str(&json_text(new));
            copied = end + 1;
        }
        i = end + 1;
    }
    out.push_str(&text[copied..]);
    out
}

/// The text with the string value of the top-level `key` replaced (everything else kept as it
/// is); `None` when the document has no such top-level string.
fn replace_top_level_string(text: &str, key: &str, value: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let (mut depth, mut i) = (0usize, 0usize);
    let mut key_seen = false;
    while i < bytes.len() {
        match bytes[i] {
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            b'"' => {
                let start = i + 1;
                let mut end = start;
                while end < bytes.len() && bytes[end] != b'"' {
                    end += if bytes[end] == b'\\' { 2 } else { 1 };
                }
                if end >= bytes.len() {
                    return None;
                }
                if depth == 1 {
                    let after = text[end + 1..].trim_start();
                    if key_seen {
                        return Some(format!(
                            "{}{}{}",
                            &text[..i],
                            json_text(value),
                            &text[end + 1..]
                        ));
                    }
                    key_seen = after.starts_with(':') && &text[start..end] == key;
                }
                i = end;
            }
            b',' if depth == 1 => key_seen = false,
            _ => {}
        }
        i += 1;
    }
    None
}

/// A first, editable proposal of a new definition. Its IDs are custom (`<kind>:custom:<slug>`) and
/// unused; it validates individually (the form fills in the rest).
pub fn new_draft(kind: ContentKind, stored: &StoredCatalogue) -> Draft {
    let used = used_ids(stored);
    let (prefix, _) = id_prefixes(&kind);
    let (name, base) = match kind {
        ContentKind::NinjaDefinition => ("New Ninja", "new_ninja"),
        ContentKind::EquipmentSetDefinition => ("New Equipment Set", "new_set"),
        ContentKind::AccessorySetDefinition => ("New Accessory Set", "new_set"),
    };
    let id = unique(format!("{prefix}{CUSTOM_SEGMENT}:{base}"), &used);
    let slug = id.rsplit(':').next().unwrap_or(base).to_owned();
    let document = match kind {
        ContentKind::NinjaDefinition => format!(
            "{{\n  \"schema_version\": \"0.3\",\n  \"kind\": \"ninja_definition\",\n  \"id\": {},\n  \"name\": {},\n  \"role\": \"VANGUARD\",\n  \"talent\": {{\n    \"name\": \"Talent\",\n    \"effects\": []\n  }},\n  \"talent_awakenings\": [],\n  \"skills\": []\n}}\n",
            json_text(&id),
            json_text(name)
        ),
        ContentKind::EquipmentSetDefinition => {
            let pieces: Vec<String> = [
                ("WEAPON", Some("KUNAI"), "kunai"),
                ("WEAPON", Some("SHURIKEN"), "shuriken"),
                ("WEAPON", Some("SCROLL"), "scroll"),
                ("ARMOR", None, "armor"),
                ("HEADBAND", None, "headband"),
                ("CLOAK", None, "cloak"),
                ("BOOTS", None, "boots"),
                ("BELT", None, "belt"),
            ]
            .iter()
            .map(|(slot, weapon, suffix)| {
                let piece = unique(
                    format!("equipment_piece:{CUSTOM_SEGMENT}:{slug}_{suffix}"),
                    &used,
                );
                let weapon = weapon
                    .map(|w| format!(", \"weapon_kind\": \"{w}\""))
                    .unwrap_or_default();
                format!(
                    "    {{ \"id\": {}, \"slot\": \"{slot}\"{weapon}, \"stats\": [] }}",
                    json_text(&piece)
                )
            })
            .collect();
            format!(
                "{{\n  \"schema_version\": \"0.4\",\n  \"kind\": \"equipment_set_definition\",\n  \"id\": {},\n  \"name\": {},\n  \"progression_stage_of_source\": \"BASE\",\n  \"pieces\": [\n{}\n  ],\n  \"set_bonuses\": []\n}}\n",
                json_text(&id),
                json_text(name),
                pieces.join(",\n")
            )
        }
        ContentKind::AccessorySetDefinition => {
            let pieces: Vec<String> = ACCESSORY_PAIRS
                .iter()
                .flat_map(|(family, slots)| slots.iter().map(move |slot| (*family, *slot)))
                .map(|(family, slot)| {
                    let slot = crate::equipment_build::enum_text(&slot);
                    let family = crate::equipment_build::enum_text(&family);
                    let piece = unique(
                        format!(
                            "accessory_piece:{CUSTOM_SEGMENT}:{slug}_{}",
                            slot.to_lowercase()
                        ),
                        &used,
                    );
                    format!(
                        "    {{ \"id\": {}, \"name\": {}, \"slot\": \"{slot}\", \"attribute_family\": \"{family}\", \"stats\": [] }}",
                        json_text(&piece),
                        json_text(&crate::presentation::label(&slot))
                    )
                })
                .collect();
            // One bonus per family on its canonical pair of slots: the shape every set has.
            let pairs: Vec<String> = ACCESSORY_PAIRS
                .iter()
                .map(|(family, [a, b])| {
                    format!(
                        "    {{ \"category\": \"{}\", \"required_slots\": [\"{}\", \"{}\"], \"stage\": \"BASE\", \"effects\": [] }}",
                        crate::equipment_build::enum_text(family),
                        crate::equipment_build::enum_text(a),
                        crate::equipment_build::enum_text(b)
                    )
                })
                .collect();
            format!(
                "{{\n  \"schema_version\": \"0.4\",\n  \"kind\": \"accessory_set_definition\",\n  \"id\": {},\n  \"name\": {},\n  \"progression_stage_of_source\": \"BASE\",\n  \"pieces\": [\n{}\n  ],\n  \"pair_bonuses\": [\n{}\n  ],\n  \"full_set_bonus\": null\n}}\n",
                json_text(&id),
                json_text(name),
                pieces.join(",\n"),
                pairs.join(",\n")
            )
        }
    };
    Draft {
        kind,
        mode: DraftMode::Create,
        target_id: None,
        base_revision: stored.revision,
        document,
        origin: DraftOrigin::Manual,
        origin_label: None,
        import_issues: Vec::new(),
        media: Vec::new(),
    }
}

/// The stored text of the definition `id` (verbatim) and its kind.
fn stored_document<'s>(stored: &'s StoredCatalogue, id: &str) -> Option<(&'s str, ContentKind)> {
    stored.documents.iter().find_map(|text| {
        let value: Value = serde_json::from_str(text).ok()?;
        (doc_id(&value) == Some(id))
            .then(|| kind_of(value.get("kind")?.as_str()?).map(|kind| (text.as_str(), kind)))?
    })
}

/// A Draft of the stored definition `id`, starting from its stored text verbatim: opening it and
/// changing nothing is no change at all.
pub fn edit_draft(id: &str, stored: &StoredCatalogue) -> AppResult<Draft> {
    let (text, kind) =
        stored_document(stored, id).ok_or_else(|| format!("Unknown definition {id}"))?;
    Ok(Draft {
        kind,
        mode: DraftMode::Edit,
        target_id: Some(id.to_owned()),
        base_revision: stored.revision,
        document: text.to_owned(),
        origin: DraftOrigin::Manual,
        origin_label: None,
        import_issues: Vec::new(),
        media: Vec::new(),
    })
}

/// The new identities a duplicate of `source` gets: a custom content ID, and custom piece, skill
/// and effect IDs, none of them used anywhere in the catalogue. Each distinct old ID maps to one
/// new ID (an effect repeated in several stage variants stays one effect). Character groups and
/// awakening effect groups are shared meanings, not identities: they are kept.
fn duplicate_ids(
    source: &Value,
    kind: &ContentKind,
    stored: &StoredCatalogue,
) -> BTreeMap<String, String> {
    let (prefix, piece_prefix) = id_prefixes(kind);
    let mut used = used_ids(stored);
    for doc in stored_values(stored) {
        let (effects, skills) = internal_ids(&doc);
        used.extend(effects);
        used.extend(skills);
    }
    let old_id = doc_id(source).unwrap_or_default();
    let old_slug = old_id
        .strip_prefix(prefix)
        .map(|rest| rest.strip_prefix("custom:").unwrap_or(rest))
        .map(|rest| rest.replace(':', "_"))
        .unwrap_or_else(|| slug(old_id));
    let mut map = BTreeMap::new();
    let new_id = unique(format!("{prefix}{CUSTOM_SEGMENT}:{old_slug}_copy"), &used);
    used.insert(new_id.clone());
    let new_slug = new_id.rsplit(':').next().unwrap_or("copy").to_owned();
    map.insert(old_id.to_owned(), new_id);
    if let Some(piece_prefix) = piece_prefix {
        for (index, old) in piece_ids(source).into_iter().enumerate() {
            let rest = old.strip_prefix(piece_prefix).unwrap_or(&old);
            let rest = rest.strip_prefix("custom:").unwrap_or(rest);
            let suffix = rest
                .strip_prefix(&format!("{old_slug}_"))
                .map(slug)
                .unwrap_or_else(|| format!("{}", index + 1));
            let new = unique(
                format!("{piece_prefix}{CUSTOM_SEGMENT}:{new_slug}_{suffix}"),
                &used,
            );
            used.insert(new.clone());
            map.insert(old, new);
        }
    }
    let (effects, skills) = internal_ids(source);
    for (label, ids) in [("skill", skills), ("effect", effects)] {
        for (index, old) in ids.into_iter().enumerate() {
            if map.contains_key(&old) {
                continue;
            }
            // A normal attack keeps its own prefix (`normal_attack:`).
            let label = match old.split(':').next() {
                Some("normal_attack") => "normal_attack",
                _ => label,
            };
            let new = unique(
                format!("{label}:{CUSTOM_SEGMENT}:{new_slug}:{}", index + 1),
                &used,
            );
            used.insert(new.clone());
            map.insert(old, new);
        }
    }
    map
}

/// A Draft of a new definition copied from the stored definition `id`: every field is kept, the
/// identities are new (see `duplicate_ids`), the name says it is a copy. Media links are not
/// copied (the copy has new entities; it shows its images as pending).
pub fn duplicate_draft(id: &str, stored: &StoredCatalogue) -> AppResult<Draft> {
    let (text, kind) =
        stored_document(stored, id).ok_or_else(|| format!("Unknown definition {id}"))?;
    let source: Value = serde_json::from_str(text)?;
    let map = duplicate_ids(&source, &kind, stored);
    let mut document = rewrite_strings(text, &map);
    // Only the definition's own name says it is a copy (not a skill or an official name).
    if let Some(name) = source.get("name").and_then(Value::as_str)
        && let Some(renamed) =
            replace_top_level_string(&document, "name", &format!("{name} (Copy)"))
    {
        document = renamed;
    }
    Ok(Draft {
        kind,
        mode: DraftMode::Duplicate,
        target_id: Some(id.to_owned()),
        base_revision: stored.revision,
        document,
        origin: DraftOrigin::Manual,
        origin_label: None,
        import_issues: Vec::new(),
        media: Vec::new(),
    })
}

/// The import envelope; `entry` is kept as its exact text (field order and layout preserved).
#[derive(Deserialize)]
struct Envelope<'a> {
    format: String,
    version: Value,
    #[serde(default)]
    kind: Option<String>,
    #[serde(borrow)]
    entry: Option<&'a serde_json::value::RawValue>,
    #[serde(default)]
    assets: Option<Value>,
    #[serde(default)]
    registry_additions: Option<Value>,
    #[serde(flatten)]
    other: BTreeMap<String, Value>,
}
fn import_error(code: &str, message: impl Into<String>) -> Vec<ValidationIssue> {
    vec![ValidationIssue::error(code, IssueScope::Catalogue, message)]
}

/// Imports a JSON text as a Draft: a simple canonical document, or the versioned envelope
/// (`ENVELOPE_FORMAT`). It never writes: Import â†’ Draft, never Import â†’ catalogue. The document is
/// kept as given (a schema error still makes a Draft, to be fixed in it). Refused: text that is
/// not JSON, not an object, or whose kind cannot be told.
///
/// The Draft is a CREATE. When `as_edit` and a definition of the same kind already has the
/// document's ID, it is an EDIT of that definition instead; without `as_edit` such a collision is
/// reported (`IMPORT_ID_EXISTS`) and validation refuses the duplicated ID.
pub fn import_draft(
    text: &str,
    label: Option<String>,
    as_edit: bool,
    stored: &StoredCatalogue,
) -> Result<Draft, Vec<ValidationIssue>> {
    let value: Value = serde_json::from_str(text).map_err(|e| {
        import_error(
            "IMPORT_JSON_INVALID",
            format!("The text is not valid JSON: {e}"),
        )
    })?;
    if !value.is_object() {
        return Err(import_error(
            "IMPORT_NOT_A_DOCUMENT",
            "The JSON must be one object: a definition or an import envelope",
        ));
    }
    let mut notes = Vec::new();
    let (document, origin) = if value.get("format").is_some() {
        let envelope: Envelope = serde_json::from_str(text).map_err(|e| {
            import_error(
                "IMPORT_ENVELOPE_INVALID",
                format!("The import envelope is malformed: {e}"),
            )
        })?;
        if envelope.format != ENVELOPE_FORMAT {
            return Err(import_error(
                "IMPORT_FORMAT_UNKNOWN",
                format!(
                    "Unknown format {:?}; expected {ENVELOPE_FORMAT:?} or a definition",
                    envelope.format
                ),
            ));
        }
        let version = match &envelope.version {
            Value::String(v) => v.clone(),
            other => other.to_string(),
        };
        if !ENVELOPE_VERSIONS.contains(&version.as_str()) {
            return Err(import_error(
                "IMPORT_VERSION_UNSUPPORTED",
                format!(
                    "Envelope version {version} is not supported (supported: {})",
                    ENVELOPE_VERSIONS.join(", ")
                ),
            ));
        }
        let Some(entry) = envelope.entry else {
            return Err(import_error(
                "IMPORT_ENTRY_MISSING",
                "The envelope has no entry",
            ));
        };
        let entry_kind = serde_json::from_str::<Value>(entry.get())
            .ok()
            .and_then(|v| v.get("kind").and_then(Value::as_str).map(str::to_owned));
        if let (Some(declared), Some(actual)) = (&envelope.kind, &entry_kind)
            && declared != actual
        {
            return Err(import_error(
                "IMPORT_KIND_MISMATCH",
                format!("The envelope says {declared} but its entry is a {actual}"),
            ));
        }
        let not_empty = |v: &Option<Value>| match v {
            None | Some(Value::Null) => false,
            Some(Value::Array(items)) => !items.is_empty(),
            Some(Value::Object(fields)) => !fields.is_empty(),
            Some(_) => true,
        };
        if not_empty(&envelope.assets) {
            notes.push(ValidationIssue::warning(
                "IMPORT_ASSETS_NOT_SUPPORTED",
                IssueScope::Asset,
                "The envelope lists assets: importing media is not available yet; they were ignored (the Draft shows its images as pending)",
            ));
        }
        if not_empty(&envelope.registry_additions) {
            notes.push(ValidationIssue::warning(
                "IMPORT_REGISTRY_ADDITIONS_NOT_SUPPORTED",
                IssueScope::Catalogue,
                "The envelope adds stats or statuses: changing the stats/status registry is not available; they were ignored and nothing was added (a stat or status the entry needs and the registry lacks is an error)",
            ));
        }
        for key in envelope.other.keys() {
            notes.push(ValidationIssue::warning(
                "IMPORT_ENVELOPE_FIELD_IGNORED",
                IssueScope::Catalogue,
                format!("The envelope field {key:?} is not part of the format; ignored"),
            ));
        }
        (entry.get().to_owned(), DraftOrigin::ImportEnvelope)
    } else {
        (text.to_owned(), DraftOrigin::ImportJson)
    };
    let parsed: Value = serde_json::from_str(&document).map_err(|e| {
        import_error(
            "IMPORT_JSON_INVALID",
            format!("The entry is not valid JSON: {e}"),
        )
    })?;
    let kind = parsed
        .get("kind")
        .and_then(Value::as_str)
        .and_then(kind_of)
        .ok_or_else(|| {
            import_error(
                "IMPORT_KIND_UNKNOWN",
                "The document's \"kind\" must be ninja_definition, equipment_set_definition or accessory_set_definition",
            )
        })?;
    let mut mode = DraftMode::Create;
    let mut target_id = None;
    if let Some(id) = doc_id(&parsed)
        && let Some((_, existing_kind)) = stored_document(stored, id)
    {
        if as_edit && existing_kind == kind {
            mode = DraftMode::Edit;
            target_id = Some(id.to_owned());
        } else {
            notes.push(
                ValidationIssue::info(
                    "IMPORT_ID_EXISTS",
                    scope_of(&kind),
                    format!(
                        "The catalogue already has a definition with ID {id}: import it as an edit of that definition, or give this one another ID"
                    ),
                )
                .entity(id)
                .at("/id"),
            );
        }
    }
    Ok(Draft {
        kind,
        mode,
        target_id,
        base_revision: stored.revision,
        document,
        origin,
        origin_label: label,
        import_issues: notes,
        media: Vec::new(),
    })
}

/// The same Draft, re-based on the current catalogue: its document is kept and it is validated
/// again against `stored` (the user decides; nothing is merged automatically).
pub fn rebase_draft(mut draft: Draft, stored: &StoredCatalogue) -> Draft {
    draft.base_revision = stored.revision;
    draft
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DraftStatus {
    /// No error: it could be applied once Apply exists.
    Ready,
    /// No error; warnings to acknowledge.
    HasWarnings,
    /// An EDIT whose document means exactly what is stored: nothing would change.
    NoChanges,
    /// At least one error: it cannot be applied.
    Invalid,
    /// Made on an older catalogue revision: validate it again on the current one first.
    StaleRevision,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiffChange {
    Added,
    Removed,
    Changed,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiffEntry {
    /// JSON pointer into the definition.
    pub path: String,
    pub change: DiffChange,
    pub before: Option<Value>,
    pub after: Option<Value>,
}
#[derive(Debug, Clone, Serialize)]
pub struct DraftChange {
    pub mode: DraftMode,
    /// EDIT: the definition replaced; DUPLICATE: the one copied.
    pub target_id: Option<String>,
    /// EDIT: the document means exactly what is stored (canonical comparison).
    pub no_changes: bool,
    /// EDIT: the document is even the same text as the stored one.
    pub identical_text: bool,
    /// The diff was computed on the canonical form (both sides validate). Otherwise it compares
    /// the raw JSON (a `null` counts as absent).
    pub canonical: bool,
    /// EDIT: what changes, field by field. Empty for CREATE and DUPLICATE (a new definition).
    pub entries: Vec<DiffEntry>,
    /// The canonical form of the stored definition (EDIT) or of the source (DUPLICATE).
    pub before: Option<Value>,
    /// The canonical form of the Draft, when it validates.
    pub after: Option<Value>,
    /// Exactly the text an Apply would store.
    pub stored_document: String,
    /// The image links that would change (added, replaced, removed), by entity and role.
    pub media: Vec<MediaChangeSummary>,
}
/// One image link an Apply would change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MediaChangeSummary {
    pub entity_id: String,
    pub role: String,
    /// ADDED (no image before), CHANGED (replaced) or REMOVED.
    pub change: DiffChange,
    pub before: Option<String>,
    pub after: Option<String>,
    /// The new image is a file staged in this session (it becomes an asset at Apply).
    pub staged: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MediaState {
    /// Linked and its file is usable.
    Present,
    /// Linked, but its file is missing or unusable.
    FileMissing,
    /// Expected (a portrait, a piece image) but not linked: pending (asset staging comes later).
    NotLinked,
}
#[derive(Debug, Clone, Serialize)]
pub struct DraftMedia {
    pub entity_id: String,
    pub role: String,
    pub asset_id: Option<String>,
    pub relative_path: Option<String>,
    pub media_type: Option<String>,
    pub state: MediaState,
    /// The staged file (`<sha256>.<ext>`) when the image was chosen in this Draft and is not an
    /// asset of the catalogue yet (shown from the staging area).
    pub staged_file: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImpactRecord {
    pub id: String,
    pub name: String,
}
/// What already refers to the definition an EDIT changes (by content, piece or character ID).
/// Informative: identities and stages are immutable in EDIT, so these references keep resolving.
#[derive(Debug, Clone, Default, Serialize)]
pub struct DraftImpact {
    /// The IDs looked for (the definition and its pieces); empty for a new definition.
    pub ids: Vec<String>,
    /// The saved user data could be read.
    pub user_data_checked: bool,
    pub user_data_message: Option<String>,
    pub collections: Vec<ImpactRecord>,
    pub saved_ninja_builds: Vec<ImpactRecord>,
    pub saved_equipment_loadouts: Vec<ImpactRecord>,
    pub saved_accessory_loadouts: Vec<ImpactRecord>,
    pub formations: Vec<ImpactRecord>,
    /// Other definitions whose effects target it (`target.character_ids`, etc.).
    pub definitions: Vec<ImpactRecord>,
}
#[derive(Debug, Clone, Default, Serialize)]
pub struct IssueSummary {
    pub errors: usize,
    pub warnings: usize,
    pub info: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct DraftEvaluation {
    pub status: DraftStatus,
    pub base_revision: u64,
    pub current_revision: u64,
    pub stale: bool,
    /// `pack@version+rN` of the catalogue the Draft was evaluated against.
    pub catalogue_identity: String,
    pub content_id: Option<String>,
    pub name: Option<String>,
    pub summary: IssueSummary,
    /// Errors, then warnings, then info.
    pub issues: Vec<ValidationIssue>,
    pub change: DraftChange,
    /// The Library detail of the Draft, rendered over the catalogue with the Draft substituted
    /// (in memory). Absent when the Draft does not validate.
    pub preview: Option<DetailDto>,
    pub media: Vec<DraftMedia>,
    pub impact: DraftImpact,
}

/// What a Draft is evaluated against. Everything is read; nothing is written.
pub struct DraftEnvironment<'a> {
    pub stored: &'a StoredCatalogue,
    pub baseline: Option<&'a Value>,
    pub seed: Option<&'a CatalogueSnapshot>,
    pub media: &'a dyn MediaFiles,
    /// The references from saved user data (`user_data_references`), computed by the caller.
    pub impact: DraftImpact,
}

/// The IDs whose references an EDIT reports: the stored definition's and its pieces'.
pub fn reference_ids(draft: &Draft, stored: &StoredCatalogue) -> Vec<String> {
    if draft.mode != DraftMode::Edit {
        return Vec::new();
    }
    let Some(target) = &draft.target_id else {
        return Vec::new();
    };
    let Some((text, _)) = stored_document(stored, target) else {
        return Vec::new();
    };
    let mut ids = vec![target.clone()];
    if let Ok(value) = serde_json::from_str::<Value>(text) {
        ids.extend(piece_ids(&value));
    }
    ids
}
fn mentions(value: &Value, ids: &BTreeSet<String>) -> bool {
    match value {
        Value::String(text) => ids.contains(text),
        Value::Array(values) => values.iter().any(|v| mentions(v, ids)),
        Value::Object(fields) => fields.values().any(|v| mentions(v, ids)),
        _ => false,
    }
}
/// Saved user data that refers to any of `ids` (content, piece or character IDs), read only.
pub fn user_data_references<U>(user: &U, ids: &[String]) -> AppResult<DraftImpact>
where
    U: SavedLoadoutRepository<ManualEquipmentLoadout>
        + SavedLoadoutRepository<ManualAccessoryLoadout>
        + SavedNinjaBuildRepository
        + SavedFormationRepository
        + CollectionRepository,
{
    let wanted: BTreeSet<String> = ids.iter().cloned().collect();
    let mut impact = DraftImpact {
        ids: ids.to_vec(),
        user_data_checked: true,
        ..Default::default()
    };
    if wanted.is_empty() {
        return Ok(impact);
    }
    let record = |id: i64, name: &str| ImpactRecord {
        id: id.to_string(),
        name: name.to_owned(),
    };
    for saved in SavedLoadoutRepository::<ManualEquipmentLoadout>::list(user)? {
        if mentions(&serde_json::to_value(&saved.loadout)?, &wanted) {
            impact
                .saved_equipment_loadouts
                .push(record(saved.id.0, &saved.name));
        }
    }
    for saved in SavedLoadoutRepository::<ManualAccessoryLoadout>::list(user)? {
        if mentions(&serde_json::to_value(&saved.loadout)?, &wanted) {
            impact
                .saved_accessory_loadouts
                .push(record(saved.id.0, &saved.name));
        }
    }
    for saved in user.list_builds()? {
        if mentions(&serde_json::to_value(&saved.build)?, &wanted) {
            impact
                .saved_ninja_builds
                .push(record(saved.id.0, &saved.name));
        }
    }
    for saved in user.list_formations()? {
        if mentions(&serde_json::to_value(&saved.formation)?, &wanted) {
            impact.formations.push(record(saved.id.0, &saved.name));
        }
    }
    for collection in user.list_collections(None)? {
        if mentions(&serde_json::to_value(&collection.members)?, &wanted) {
            impact
                .collections
                .push(record(collection.id.0, &collection.name));
        }
    }
    Ok(impact)
}

/// The field-by-field difference of two JSON values (objects by key, arrays by position).
fn diff(before: &Value, after: &Value, path: String, out: &mut Vec<DiffEntry>) {
    match (before, after) {
        (Value::Object(a), Value::Object(b)) => {
            let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for key in keys {
                let at = format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"));
                match (a.get(key), b.get(key)) {
                    (Some(x), Some(y)) => diff(x, y, at, out),
                    (Some(x), None) => out.push(DiffEntry {
                        path: at,
                        change: DiffChange::Removed,
                        before: Some(x.clone()),
                        after: None,
                    }),
                    (None, Some(y)) => out.push(DiffEntry {
                        path: at,
                        change: DiffChange::Added,
                        before: None,
                        after: Some(y.clone()),
                    }),
                    (None, None) => {}
                }
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            for index in 0..a.len().max(b.len()) {
                let at = format!("{path}/{index}");
                match (a.get(index), b.get(index)) {
                    (Some(x), Some(y)) => diff(x, y, at, out),
                    (Some(x), None) => out.push(DiffEntry {
                        path: at,
                        change: DiffChange::Removed,
                        before: Some(x.clone()),
                        after: None,
                    }),
                    (None, Some(y)) => out.push(DiffEntry {
                        path: at,
                        change: DiffChange::Added,
                        before: None,
                        after: Some(y.clone()),
                    }),
                    (None, None) => {}
                }
            }
        }
        (a, b) if a == b => {}
        (Value::Number(a), Value::Number(b)) if a.as_f64() == b.as_f64() => {}
        (a, b) => out.push(DiffEntry {
            path: if path.is_empty() { "/".into() } else { path },
            change: DiffChange::Changed,
            before: Some(a.clone()),
            after: Some(b.clone()),
        }),
    }
}
/// `null` counts as absent (the raw comparison of documents that do not validate).
fn without_nulls(value: &Value) -> Value {
    match value {
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k.clone(), without_nulls(v)))
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.iter().map(without_nulls).collect()),
        other => other.clone(),
    }
}
/// The other definitions whose documents name any of `ids` (effect targets, for example).
pub fn definitions_referencing(stored: &StoredCatalogue, ids: &[String]) -> Vec<ImpactRecord> {
    let wanted: BTreeSet<String> = ids.iter().cloned().collect();
    stored_values(stored)
        .iter()
        .filter_map(|doc| {
            let other = doc_id(doc)?;
            (!wanted.contains(other) && mentions(doc, &wanted)).then(|| ImpactRecord {
                id: other.to_owned(),
                name: doc
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(other)
                    .to_owned(),
            })
        })
        .collect()
}
/// The canonical form of a document text, when it validates as a definition.
pub(crate) fn canonical_of(text: &str) -> Option<Value> {
    content_issues(text)
        .ok()
        .and_then(|content| canonical_document(&content).ok())
}

/// How a document compares with the stored one it would replace.
#[derive(Debug, Clone, Serialize)]
pub struct DocumentComparison {
    /// Both mean exactly the same definition: their canonical forms are equal (or the text is).
    pub no_changes: bool,
    pub identical_text: bool,
    /// Compared on the canonical form (both validate); otherwise on the raw JSON.
    pub canonical: bool,
    pub entries: Vec<DiffEntry>,
    pub before: Option<Value>,
    pub after: Option<Value>,
}
/// Compares two texts of one definition. **Canonical round-trip** (docs/40): two documents are
/// the same definition exactly when their canonical forms (`canonical_document` of what
/// `parse_content` accepts, the rule package updates and provenance compare with) are equal. So
/// formatting, field order, a `null` where the schema allows absence and the empty defaults serde
/// writes or omits (`include_self: false`, `roles: []`, `variants: []`) are never a change; any
/// value that means something is. Documents that do not validate are compared raw (`null` =
/// absent).
pub fn compare_documents(before_text: &str, after_text: &str) -> DocumentComparison {
    let identical_text = before_text == after_text;
    let (before, after) = (canonical_of(before_text), canonical_of(after_text));
    let mut entries = Vec::new();
    let canonical = before.is_some() && after.is_some();
    if !identical_text {
        match (&before, &after) {
            (Some(b), Some(a)) => diff(b, a, String::new(), &mut entries),
            _ => {
                let raw = |text: &str| {
                    serde_json::from_str::<Value>(text)
                        .map(|v| without_nulls(&v))
                        .unwrap_or(Value::Null)
                };
                diff(
                    &raw(before_text),
                    &raw(after_text),
                    String::new(),
                    &mut entries,
                );
            }
        }
    }
    DocumentComparison {
        no_changes: identical_text || (canonical && entries.is_empty()),
        identical_text,
        canonical,
        entries,
        before,
        after,
    }
}

/// The stages a definition's saved data can name: awakening stages of a Ninja, the source stage
/// and the variant stages of a set.
fn stages_of(content: &Content) -> BTreeSet<String> {
    match content {
        Content::NinjaDefinition(d) => engine::available_awakening_stages(d)
            .map(|stages| stages.into_iter().map(|s| s.0).collect())
            .unwrap_or_default(),
        Content::EquipmentSetDefinition(d) => std::iter::once(&d.progression_stage_of_source)
            .chain(d.variants.iter().map(|v| &v.stage))
            .map(|s| s.0.clone())
            .collect(),
        Content::AccessorySetDefinition(d) => std::iter::once(&d.progression_stage_of_source)
            .chain(d.variants.iter().map(|v| &v.stage))
            .map(|s| s.0.clone())
            .collect(),
    }
}
/// The stages of a set read from its JSON (source stage and variant stages).
fn set_stages(value: &Value) -> BTreeSet<String> {
    value
        .get("progression_stage_of_source")
        .into_iter()
        .chain(
            value
                .get("variants")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|v| v.get("stage")),
        )
        .filter_map(|s| s.as_str().map(str::to_owned))
        .collect()
}
/// Each piece's slot, read from the JSON.
fn piece_slots(value: &Value) -> BTreeMap<String, String> {
    value
        .get("pieces")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|p| {
            Some((
                p.get("id")?.as_str()?.to_owned(),
                p.get("slot")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            ))
        })
        .collect()
}

/// Media probes limited to the Draft's own files: the overlay's other registered files are
/// reported usable without reading them (their findings are not the Draft's), and the installed
/// folder is not listed.
struct DraftMediaScope<'a> {
    inner: &'a dyn MediaFiles,
    draft_paths: BTreeSet<String>,
    types: BTreeMap<String, String>,
}
impl MediaFiles for DraftMediaScope<'_> {
    fn probe(&self, path: &AssetRelativePath) -> MediaProbe {
        if self.draft_paths.contains(path.as_str()) {
            return self.inner.probe(path);
        }
        let header: &[u8] = match self.types.get(path.as_str()).map(String::as_str) {
            Some("image/png") => b"\x89PNG\r\n\x1a\n",
            Some("image/jpeg") => &[0xFF, 0xD8, 0xFF],
            Some("image/gif") => b"GIF89a",
            Some("image/webp") => b"RIFF\0\0\0\0WEBP",
            _ => return MediaProbe::Missing,
        };
        MediaProbe::Found {
            root: 0,
            header: header.to_vec(),
        }
    }
    fn installed_files(&self) -> Option<Vec<String>> {
        None
    }
}

fn order_issues(issues: &mut Vec<ValidationIssue>) {
    let mut seen = BTreeSet::new();
    issues.retain(|i| {
        seen.insert((
            i.severity,
            i.code.clone(),
            i.entity_id.clone(),
            i.path.clone(),
            i.message.clone(),
        ))
    });
    issues.sort_by_key(|i| i.severity);
}

/// The entities a definition declares (the Ninja, or each piece) plus the definition's own ID.
pub fn draft_entities(content: &Content) -> BTreeSet<String> {
    let mut ids: BTreeSet<String> = crate::catalogue::content_entities(content)
        .into_iter()
        .map(|e| e.id.0)
        .collect();
    ids.insert(crate::catalogue::entry(content).id.0);
    ids
}
fn role_fits(content: &Content, entity: &str, role: AssetRole) -> bool {
    match content {
        Content::NinjaDefinition(d) => d.id.0 == entity && role != AssetRole::ItemImage,
        _ => role == AssetRole::ItemImage && entity != crate::catalogue::entry(content).id.0,
    }
}
/// The last change of each (entity, role), in a stable order.
fn latest_media(changes: &[DraftMediaChange]) -> BTreeMap<(String, AssetRole), &DraftMediaChange> {
    changes
        .iter()
        .map(|c| ((c.entity_id.clone(), c.role), c))
        .collect()
}
/// Applies image changes to a media manifest: each (entity, role) changed loses its links and,
/// unless removed, links its new source (registered once; the same bytes are the same asset). An
/// asset definition left without any link by the change is dropped from the manifest (its file
/// stays on disk: nothing is ever deleted from the media folders). Changes for entities the
/// definition does not declare, or for a role the entity cannot have, are ignored here (they are
/// errors of the Draft).
fn apply_media_changes(
    assets: &mut AssetManifest,
    content: &Content,
    changes: &[DraftMediaChange],
) {
    let entities = draft_entities(content);
    for ((entity, role), change) in latest_media(changes) {
        if !entities.contains(&entity) || !role_fits(content, &entity, role) {
            continue;
        }
        let new = change.source.as_ref().map(MediaSource::definition);
        if matches!(new, Some(None)) {
            continue;
        }
        let removed: Vec<AssetId> = assets
            .entity_assets
            .iter()
            .filter(|l| l.entity_id.0 == entity && l.role == role)
            .map(|l| l.asset_id.clone())
            .collect();
        assets
            .entity_assets
            .retain(|l| !(l.entity_id.0 == entity && l.role == role));
        if let Some(Some(definition)) = new {
            if !assets.assets.iter().any(|a| a.id == definition.id) {
                assets.assets.push(definition.clone());
            }
            assets.entity_assets.push(EntityAssetRef {
                entity_id: EntityId(entity.clone()),
                role,
                asset_id: definition.id,
            });
        }
        for old in removed {
            if !assets.entity_assets.iter().any(|l| l.asset_id == old) {
                assets.assets.retain(|a| a.id != old);
            }
        }
    }
}
/// The catalogue exactly as it would be stored with the Draft applied: the stored documents with
/// the Draft's document substituted (an EDIT of a definition that exists, in its position) or
/// appended at the end (a new definition; existing content is never reordered), and the Draft's
/// image changes applied. A definition already holding a new Draft's ID is left out, so that the
/// Draft's own findings are computed without it (such a Draft never applies: `DRAFT_ID_IN_USE`).
pub fn draft_overlay(
    draft: &Draft,
    stored: &StoredCatalogue,
    content: &Content,
) -> StoredCatalogue {
    let id = crate::catalogue::entry(content).id.0;
    let mut overlay = stored.clone();
    let replaced = match (draft.mode, &draft.target_id) {
        (DraftMode::Edit, Some(target)) if stored_document(stored, target).is_some() => {
            target.clone()
        }
        _ => id,
    };
    let position = overlay.documents.iter().position(|text| {
        serde_json::from_str::<Value>(text)
            .ok()
            .is_some_and(|v| doc_id(&v) == Some(replaced.as_str()))
    });
    match (draft.mode, position) {
        (DraftMode::Edit, Some(position)) => {
            overlay.documents[position] = draft.document.clone();
        }
        (_, position) => {
            if let Some(position) = position {
                overlay.documents.remove(position);
                overlay.states.remove(&replaced);
            }
            overlay.documents.push(draft.document.clone());
        }
    }
    // An icon can share its content-addressed asset with a portrait/piece image.
    let status_icons = crate::mechanics::parse_stats(&overlay.stats_json)
        .map(|s| crate::status_management::icon_ids(&s))
        .unwrap_or_default();
    let protected: Vec<_> = overlay
        .assets
        .assets
        .iter()
        .filter(|a| status_icons.contains(&a.id))
        .cloned()
        .collect();
    apply_media_changes(&mut overlay.assets, content, &draft.media);
    for asset in protected {
        if !overlay.assets.assets.iter().any(|a| a.id == asset.id) {
            overlay.assets.assets.push(asset);
        }
    }
    overlay
}
/// What is wrong with the Draft's image changes.
fn media_issues(draft: &Draft, content: &Content, env: &DraftEnvironment) -> Vec<ValidationIssue> {
    let scope = IssueScope::Asset;
    let entities = draft_entities(content);
    let declared = |asset: &AssetDefinition| -> Option<AssetDefinition> {
        let baseline = env
            .baseline
            .and_then(|b| b.get("assets"))
            .and_then(|a| a.get("assets"))
            .and_then(|a| serde_json::from_value::<Vec<AssetDefinition>>(a.clone()).ok())
            .unwrap_or_default();
        env.stored
            .assets
            .assets
            .iter()
            .chain(env.seed.map(|s| &s.assets.assets).into_iter().flatten())
            .chain(baseline.iter())
            .find(|a| a.id == asset.id)
            .cloned()
    };
    let mut out = Vec::new();
    for ((entity, role), change) in latest_media(&draft.media) {
        let role_code = crate::equipment_build::enum_text(&role);
        let at = |issue: ValidationIssue| {
            issue
                .entity(entity.clone())
                .at(format!("media/{role_code}"))
        };
        if !entities.contains(&entity) {
            out.push(at(ValidationIssue::error(
                "DRAFT_MEDIA_ENTITY_UNKNOWN",
                scope,
                format!("{entity} is not this definition nor one of its pieces: its image cannot be changed here"),
            )));
            continue;
        }
        if !role_fits(content, &entity, role) {
            out.push(at(ValidationIssue::error(
                "DRAFT_MEDIA_ROLE_INCOMPATIBLE",
                scope,
                format!("{entity} cannot have a {role_code} image (a Ninja has PORTRAIT, STATS_CARD and SKILL_PREVIEW; a piece has ITEM_IMAGE)"),
            )));
            continue;
        }
        match &change.source {
            None => {}
            Some(MediaSource::Staged {
                sha256,
                media_type,
                extension,
                ..
            }) => {
                if let Some(problem) = staged_problem(sha256, media_type, extension) {
                    out.push(at(ValidationIssue::error(
                        "DRAFT_MEDIA_INVALID",
                        scope,
                        format!("The chosen image cannot be used: {problem}"),
                    )));
                }
            }
            Some(MediaSource::Registered { asset }) => match declared(asset) {
                None => out.push(at(ValidationIssue::error(
                    "DRAFT_MEDIA_ASSET_UNKNOWN",
                    scope,
                    format!("Asset {} is declared neither by the catalogue nor by its original package or seed", asset.id.as_str()),
                ))),
                Some(known) if known != *asset => out.push(at(ValidationIssue::error(
                    "DRAFT_MEDIA_ASSET_CONFLICT",
                    scope,
                    format!("Asset {} is declared with another file or type", asset.id.as_str()),
                ))),
                Some(_) => {}
            },
        }
    }
    out
}
/// The image links of `entities` that differ between two manifests, by entity and role.
fn media_summary(
    stored: &StoredCatalogue,
    overlay: &StoredCatalogue,
    entities: &BTreeSet<String>,
) -> Vec<MediaChangeSummary> {
    let links = |manifest: &AssetManifest| -> BTreeMap<(String, AssetRole), Vec<String>> {
        let mut map: BTreeMap<(String, AssetRole), Vec<String>> = BTreeMap::new();
        for link in &manifest.entity_assets {
            if entities.contains(&link.entity_id.0) {
                map.entry((link.entity_id.0.clone(), link.role))
                    .or_default()
                    .push(link.asset_id.as_str().to_owned());
            }
        }
        map
    };
    let (before, after) = (links(&stored.assets), links(&overlay.assets));
    let keys: BTreeSet<_> = before.keys().chain(after.keys()).cloned().collect();
    keys.into_iter()
        .filter_map(|key| {
            let (old, new) = (before.get(&key), after.get(&key));
            if old == new {
                return None;
            }
            let after_id = new.and_then(|v| v.first().cloned());
            Some(MediaChangeSummary {
                entity_id: key.0.clone(),
                role: crate::equipment_build::enum_text(&key.1),
                change: match (old, new) {
                    (None, _) => DiffChange::Added,
                    (_, None) => DiffChange::Removed,
                    _ => DiffChange::Changed,
                },
                before: old.and_then(|v| v.first().cloned()),
                staged: after_id.as_ref().is_some_and(|id| {
                    id.starts_with(USER_ASSET_PREFIX)
                        && !stored.assets.assets.iter().any(|a| a.id.as_str() == id)
                }),
                after: after_id,
            })
        })
        .collect()
}

/// The original version of a package or seed definition, as an EDIT Draft to preview and apply:
/// the document the installed package's baseline (or, for content only the seed has, the embedded
/// seed) provides, and the image links it provides for the definition's entities. Fails when there
/// is no original to restore (custom content); an original is never invented.
pub fn restore_original_draft(
    id: &str,
    stored: &StoredCatalogue,
    baseline: Option<&Value>,
    seed: Option<&crate::catalogue::ValidatedCatalogue>,
) -> AppResult<Draft> {
    let (_, kind) =
        stored_document(stored, id).ok_or_else(|| format!("Unknown definition {id}"))?;
    let from_baseline = baseline
        .and_then(|b| b.get("contents"))
        .and_then(Value::as_array)
        .and_then(|docs| docs.iter().find(|d| doc_id(d) == Some(id)))
        .map(|doc| {
            let mut doc = doc.clone();
            crate::catalogue_update::canonical_value(&mut doc);
            doc
        });
    let (document, manifest, label) = if let Some(doc) = from_baseline {
        let manifest: AssetManifest = baseline
            .and_then(|b| b.get("assets"))
            .and_then(|a| serde_json::from_value(a.clone()).ok())
            .unwrap_or_default();
        let package = baseline
            .and_then(|b| b.get("info"))
            .map(|i| {
                format!(
                    "{}@{}",
                    i.get("id").and_then(Value::as_str).unwrap_or("?"),
                    i.get("version").and_then(Value::as_str).unwrap_or("?")
                )
            })
            .unwrap_or_default();
        (doc.to_string(), manifest, format!("package {package}"))
    } else if let Some(seed) = seed
        && let Some(text) = seed.documents().iter().find(|text| {
            serde_json::from_str::<Value>(text)
                .ok()
                .is_some_and(|v| doc_id(&v) == Some(id))
        })
    {
        (
            text.clone(),
            seed.snapshot().assets.clone(),
            format!("seed {}@{}", seed.info().id, seed.info().version),
        )
    } else {
        return Err(format!(
            "{id} has no original version to restore: it was not installed by a package or the seed"
        )
        .into());
    };
    let content = content_issues(&document)
        .map_err(|_| format!("The original version of {id} does not validate"))?;
    let entities = draft_entities(&content);
    let current = |manifest: &AssetManifest| -> BTreeMap<(String, AssetRole), AssetId> {
        manifest
            .entity_assets
            .iter()
            .filter(|l| entities.contains(&l.entity_id.0))
            .map(|l| ((l.entity_id.0.clone(), l.role), l.asset_id.clone()))
            .collect()
    };
    let (now, original) = (current(&stored.assets), current(&manifest));
    let keys: BTreeSet<_> = now.keys().chain(original.keys()).cloned().collect();
    let mut media = Vec::new();
    for key in keys {
        if now.get(&key) == original.get(&key) {
            continue;
        }
        let source = original.get(&key).and_then(|asset_id| {
            manifest
                .assets
                .iter()
                .find(|a| &a.id == asset_id)
                .map(|asset| MediaSource::Registered {
                    asset: asset.clone(),
                })
        });
        media.push(DraftMediaChange {
            entity_id: key.0,
            role: key.1,
            source,
        });
    }
    Ok(Draft {
        kind,
        mode: DraftMode::Edit,
        target_id: Some(id.to_owned()),
        base_revision: stored.revision,
        document,
        origin: DraftOrigin::RestoreOriginal,
        origin_label: Some(label),
        import_issues: Vec::new(),
        media,
    })
}

/// Validates and previews a Draft against the current catalogue. Pure: it reads `env` and writes
/// nothing (the overlay catalogue lives in memory for the duration of the call).
pub fn evaluate(draft: &Draft, env: &DraftEnvironment) -> DraftEvaluation {
    let stored = env.stored;
    let scope = scope_of(&draft.kind);
    let mut issues = draft.import_issues.clone();
    let stale = draft.base_revision != stored.revision;
    let parsed: Option<Value> = match serde_json::from_str::<Value>(&draft.document) {
        Ok(value) if value.is_object() => Some(value),
        Ok(_) => {
            issues.push(ValidationIssue::error(
                "DRAFT_NOT_A_DOCUMENT",
                scope,
                "The Draft must be one JSON object (a definition)",
            ));
            None
        }
        Err(e) => {
            issues.push(ValidationIssue::error(
                "DRAFT_JSON_INVALID",
                scope,
                format!("The Draft is not valid JSON: {e}"),
            ));
            None
        }
    };
    let draft_id = parsed
        .as_ref()
        .and_then(doc_id)
        .map(str::to_owned)
        .filter(|id| !id.trim().is_empty());
    let name = parsed
        .as_ref()
        .and_then(|v| v.get("name").and_then(Value::as_str))
        .map(str::to_owned);
    let about = |issue: ValidationIssue| {
        let mut issue = issue;
        if issue.entity_id.is_none() {
            issue.entity_id = draft_id.clone();
        }
        issue.content_id = issue.content_id.or_else(|| draft_id.clone());
        issue.entity_name = issue.entity_name.or_else(|| name.clone());
        issue
    };
    if let Some(value) = &parsed {
        let declared = value.get("kind").and_then(Value::as_str);
        if declared != Some(kind_code(&draft.kind)) {
            issues.push(about(
                ValidationIssue::error(
                    "DRAFT_KIND_MISMATCH",
                    scope,
                    format!(
                        "This Draft is a {} but its document says {}",
                        kind_code(&draft.kind),
                        declared.unwrap_or("nothing")
                    ),
                )
                .at("/kind"),
            ));
        }
        if draft_id.is_none() {
            issues.push(about(
                ValidationIssue::error("DRAFT_ID_MISSING", scope, "The definition needs an ID")
                    .at("/id"),
            ));
        }
    }
    // Validation of the document alone: exactly what the catalogue store accepts.
    let content = match content_issues(&draft.document) {
        Ok(content) => Some(content),
        Err(found) => {
            if parsed.is_some() {
                issues.extend(found.into_iter().map(about));
            }
            None
        }
    };
    let target = draft.target_id.as_deref().and_then(|id| {
        stored_document(stored, id).map(|(text, kind)| (id.to_owned(), text.to_owned(), kind))
    });
    if draft.target_id.is_some() && target.is_none() {
        issues.push(about(ValidationIssue::error(
            "DRAFT_TARGET_MISSING",
            scope,
            format!(
                "The catalogue no longer has {} (the definition this Draft {})",
                draft.target_id.as_deref().unwrap_or_default(),
                if draft.mode == DraftMode::Edit {
                    "edits"
                } else {
                    "was copied from"
                }
            ),
        )));
    }
    let used = used_ids(stored);
    // Identities.
    match draft.mode {
        DraftMode::Edit => {
            if let (Some((target_id, text, target_kind)), Some(id)) = (&target, &draft_id) {
                if id != target_id {
                    issues.push(about(
                        ValidationIssue::error(
                            "DRAFT_ID_IMMUTABLE",
                            scope,
                            format!(
                                "An existing definition keeps its ID: {target_id} cannot become {id} (saved data refers to it). Duplicate it to make a new one"
                            ),
                        )
                        .at("/id"),
                    ));
                }
                if *target_kind != draft.kind {
                    issues.push(about(ValidationIssue::error(
                        "DRAFT_KIND_MISMATCH",
                        scope,
                        "An existing definition keeps its kind",
                    )));
                }
                // Checked on the JSON, so that they are reported even while the document does
                // not validate (renaming a piece also breaks its variants, for example).
                if let (Ok(before), Some(after)) =
                    (serde_json::from_str::<Value>(text), parsed.as_ref())
                {
                    let (old_stages, new_stages) = match (content_issues(text), &content) {
                        (Ok(old), Some(new)) => (stages_of(&old), stages_of(new)),
                        _ => (set_stages(&before), set_stages(after)),
                    };
                    for stage in old_stages.difference(&new_stages) {
                        issues.push(about(ValidationIssue::error(
                            "DRAFT_STAGE_IMMUTABLE",
                            scope,
                            format!(
                                "Stage {stage} exists and saved data can name it: it cannot be renamed or removed in an edit"
                            ),
                        )));
                    }
                    let (old_pieces, new_pieces) = (piece_slots(&before), piece_slots(after));
                    for (piece, slot) in &old_pieces {
                        match new_pieces.get(piece) {
                            None => issues.push(about(
                                ValidationIssue::error(
                                    "DRAFT_PIECE_ID_IMMUTABLE",
                                    scope,
                                    format!(
                                        "Piece {piece} exists and saved loadouts refer to it: it cannot be renamed or removed in an edit"
                                    ),
                                )
                                .entity(piece.clone())
                                .at("/pieces"),
                            )),
                            Some(new_slot) if new_slot != slot => issues.push(about(
                                ValidationIssue::error(
                                    "DRAFT_PIECE_SLOT_IMMUTABLE",
                                    scope,
                                    format!(
                                        "Piece {piece} is a {slot}: saved loadouts place it by slot, it cannot become a {new_slot}"
                                    ),
                                )
                                .entity(piece.clone())
                                .at("/pieces"),
                            )),
                            Some(_) => {}
                        }
                    }
                }
            }
        }
        DraftMode::Create | DraftMode::Duplicate => {
            let (prefix, piece_prefix) = id_prefixes(&draft.kind);
            if let Some(id) = &draft_id {
                if used.contains(id) {
                    let holder = stored_document(stored, id)
                        .and_then(|(text, _)| serde_json::from_str::<Value>(text).ok())
                        .and_then(|v| v.get("name").and_then(Value::as_str).map(str::to_owned));
                    issues.push(about(
                        ValidationIssue::error(
                            "DRAFT_ID_IN_USE",
                            scope,
                            format!(
                                "ID {id} is already used{}: a new definition needs its own ID",
                                holder.map(|n| format!(" by {n}")).unwrap_or_default()
                            ),
                        )
                        .at("/id"),
                    ));
                }
                if !id.starts_with(&format!("{prefix}{CUSTOM_SEGMENT}:")) {
                    issues.push(about(
                        ValidationIssue::warning(
                            "DRAFT_ID_NOT_CUSTOM",
                            scope,
                            format!(
                                "New content should use a custom ID ({prefix}{CUSTOM_SEGMENT}:<name>) so that future packages never collide with it"
                            ),
                        )
                        .at("/id"),
                    ));
                }
            }
            if let (Some(piece_prefix), Some(value)) = (piece_prefix, &parsed) {
                for piece in piece_ids(value) {
                    if !piece.starts_with(&format!("{piece_prefix}{CUSTOM_SEGMENT}:")) {
                        issues.push(about(
                            ValidationIssue::warning(
                                "DRAFT_ID_NOT_CUSTOM",
                                scope,
                                format!(
                                    "New pieces should use custom IDs ({piece_prefix}{CUSTOM_SEGMENT}:<set>_<slot>)"
                                ),
                            )
                            .entity(piece)
                            .at("/pieces"),
                        ));
                    }
                }
            }
            if let Some(value) = &parsed {
                let (effects, skills) = internal_ids(value);
                let mut elsewhere = BTreeMap::new();
                for doc in stored_values(stored) {
                    if doc_id(&doc).is_some() && doc_id(&doc) == draft_id.as_deref() {
                        continue;
                    }
                    let (e, s) = internal_ids(&doc);
                    for id in e.into_iter().chain(s) {
                        elsewhere
                            .entry(id)
                            .or_insert_with(|| doc_id(&doc).unwrap_or_default().to_owned());
                    }
                }
                for (label, ids) in [("Skill", skills), ("Effect", effects)] {
                    for id in ids {
                        if let Some(owner) = elsewhere.get(&id) {
                            issues.push(about(ValidationIssue::warning(
                                "DRAFT_INTERNAL_ID_IN_USE",
                                scope,
                                format!(
                                    "{label} ID {id} is already used by {owner}: a new definition should not share internal IDs"
                                ),
                            )));
                        }
                    }
                }
            }
        }
    }
    // Validation in context: the Audit's checks over the catalogue with the Draft in it.
    let mut preview = None;
    let mut media = Vec::new();
    let mut media_changes = Vec::new();
    if let (Some(content), Some(id)) = (&content, &draft_id) {
        let entity_ids = draft_entities(content);
        issues.extend(media_issues(draft, content, env).into_iter().map(&about));
        let overlay = draft_overlay(draft, stored, content);
        media_changes = media_summary(stored, &overlay, &entity_ids);
        let draft_paths: BTreeSet<String> = overlay
            .assets
            .entity_assets
            .iter()
            .filter(|link| entity_ids.contains(&link.entity_id.0))
            .filter_map(|link| {
                overlay
                    .assets
                    .assets
                    .iter()
                    .find(|a| a.id == link.asset_id)
                    .map(|a| a.relative_path.as_str().to_owned())
            })
            .collect();
        let scoped = DraftMediaScope {
            inner: env.media,
            draft_paths,
            types: overlay
                .assets
                .assets
                .iter()
                .map(|a| (a.relative_path.as_str().to_owned(), a.media_type.clone()))
                .collect(),
        };
        let report = audit(&AuditInput {
            stored: &overlay,
            baseline: env.baseline,
            seed: env.seed,
            media: &scoped,
            user_data: &UserDataAudit::NotChecked,
        });
        let mut whole_error = None;
        for finding in report.findings {
            if finding.code == "CATALOGUE_INVALID" {
                whole_error = Some(finding.message);
                continue;
            }
            let ours = finding.content_id.as_deref() == Some(id.as_str())
                || finding
                    .entity_id
                    .as_ref()
                    .is_some_and(|e| entity_ids.contains(e));
            if ours {
                issues.push(finding);
            }
        }
        match overlay.validate() {
            Ok(validated) => {
                let mut memory = InMemoryCatalogue::default();
                if import_catalogue(&mut memory, &validated).is_ok() {
                    preview = catalogue_detail(&memory, draft.kind.clone(), id)
                        .ok()
                        .flatten();
                }
            }
            Err(e) => {
                // Anything the item-by-item checks did not attribute to the Draft.
                if !has_errors(&issues) && stored.validate().is_ok() {
                    issues.push(about(ValidationIssue::error(
                        "DRAFT_CATALOGUE_INVALID",
                        scope,
                        format!(
                            "The catalogue with this Draft would be refused: {}",
                            whole_error.unwrap_or_else(|| e.to_string())
                        ),
                    )));
                }
            }
        }
        // Media: what is linked to the Draft's entities, and what is expected but missing.
        for entity in &entity_ids {
            let expected = if entity == id {
                matches!(draft.kind, ContentKind::NinjaDefinition).then_some(AssetRole::Portrait)
            } else {
                Some(AssetRole::ItemImage)
            };
            let links: Vec<_> = overlay
                .assets
                .entity_assets
                .iter()
                .filter(|link| &link.entity_id.0 == entity)
                .collect();
            if let Some(role) = expected
                && !links.iter().any(|l| l.role == role)
            {
                media.push(DraftMedia {
                    entity_id: entity.clone(),
                    role: crate::equipment_build::enum_text(&role),
                    asset_id: None,
                    relative_path: None,
                    media_type: None,
                    state: MediaState::NotLinked,
                    staged_file: None,
                });
            }
            for link in links {
                let asset = overlay.assets.assets.iter().find(|a| a.id == link.asset_id);
                let state = match asset.map(|a| env.media.probe(&a.relative_path)) {
                    Some(MediaProbe::Found { .. }) => MediaState::Present,
                    _ => MediaState::FileMissing,
                };
                // A file staged in this session: not an asset of the catalogue yet.
                let staged_file = asset
                    .filter(|a| {
                        a.id.as_str().starts_with(USER_ASSET_PREFIX)
                            && !stored.assets.assets.iter().any(|s| s.id == a.id)
                    })
                    .and_then(|a| {
                        a.relative_path
                            .as_str()
                            .strip_prefix(&format!("{USER_ASSET_DIR}/"))
                            .map(str::to_owned)
                    });
                media.push(DraftMedia {
                    entity_id: entity.clone(),
                    role: crate::equipment_build::enum_text(&link.role),
                    asset_id: Some(link.asset_id.as_str().to_owned()),
                    relative_path: asset.map(|a| a.relative_path.as_str().to_owned()),
                    media_type: asset.map(|a| a.media_type.clone()),
                    state,
                    staged_file,
                });
            }
        }
    }
    // The change.
    let before_text = target.as_ref().map(|(_, text, _)| text.as_str());
    let comparison = match (draft.mode, before_text) {
        (DraftMode::Edit, Some(before_text)) => compare_documents(before_text, &draft.document),
        (_, source) => DocumentComparison {
            no_changes: false,
            identical_text: false,
            canonical: false,
            entries: Vec::new(),
            before: source.and_then(canonical_of),
            after: content
                .as_ref()
                .and_then(|content| canonical_document(content).ok()),
        },
    };
    // An EDIT changes nothing when its document means what is stored AND its images are those
    // already linked.
    let no_changes = comparison.no_changes && media_changes.is_empty();
    // Other definitions that refer to it (dangling-tolerant selectors; informative).
    let mut impact = env.impact.clone();
    if draft.mode == DraftMode::Edit && !impact.ids.is_empty() {
        let ids = impact.ids.clone();
        impact
            .definitions
            .extend(definitions_referencing(stored, &ids));
    }
    order_issues(&mut issues);
    let summary = IssueSummary {
        errors: issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .count(),
        warnings: issues
            .iter()
            .filter(|i| i.severity == Severity::Warning)
            .count(),
        info: issues
            .iter()
            .filter(|i| i.severity == Severity::Info)
            .count(),
    };
    let status = if summary.errors > 0 {
        DraftStatus::Invalid
    } else if stale {
        DraftStatus::StaleRevision
    } else if no_changes {
        DraftStatus::NoChanges
    } else if summary.warnings > 0 {
        DraftStatus::HasWarnings
    } else {
        DraftStatus::Ready
    };
    DraftEvaluation {
        status,
        base_revision: draft.base_revision,
        current_revision: stored.revision,
        stale,
        catalogue_identity: format!(
            "{}@{}+r{}",
            stored.info.id, stored.info.version, stored.revision
        ),
        content_id: draft_id,
        name,
        summary,
        issues,
        change: DraftChange {
            mode: draft.mode,
            target_id: draft.target_id.clone(),
            no_changes,
            identical_text: comparison.identical_text,
            canonical: comparison.canonical,
            entries: comparison.entries,
            before: comparison.before,
            after: comparison.after,
            stored_document: draft.document.clone(),
            media: media_changes,
        },
        preview,
        media,
        impact,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Choice {
    pub id: String,
    pub label: String,
}
/// The closed vocabularies the Draft form offers: the stats and statuses of the registry (never
/// edited here), the enumerations of the content model and the reviewed free-string vocabulary.
#[derive(Debug, Clone, Serialize)]
pub struct DraftVocabulary {
    pub stats: Vec<Choice>,
    pub statuses: Vec<Choice>,
    /// `ADD_IMMUNITY.mechanic_id` values: the reviewed list, the registry's combat rules and
    /// `mechanic:<x>` for every registered status.
    pub immunity_mechanics: Vec<Choice>,
    pub operations: Vec<String>,
    pub stacking_rules: Vec<String>,
    pub cap_policies: Vec<String>,
    pub calculation_supports: Vec<String>,
    pub triggers: Vec<String>,
    pub resolution_timings: Vec<String>,
    pub sides: Vec<String>,
    pub selections: Vec<String>,
    pub roles: Vec<String>,
    pub combat_types: Vec<String>,
    pub genders: Vec<String>,
    pub natures: Vec<String>,
    pub equipment_slots: Vec<String>,
    pub weapon_kinds: Vec<String>,
    pub accessory_slots: Vec<String>,
    pub attribute_families: Vec<String>,
    /// Each family's canonical pair of accessory slots.
    pub accessory_pairs: Vec<(String, [String; 2])>,
    pub character_groups: Vec<String>,
}
fn codes<T: Serialize>(values: &[T]) -> Vec<String> {
    values
        .iter()
        .map(crate::equipment_build::enum_text)
        .collect()
}
pub fn draft_vocabulary(stored: &StoredCatalogue) -> AppResult<DraftVocabulary> {
    let stats = crate::mechanics::parse_stats(&stored.stats_json)?;
    let mut mechanics: BTreeMap<String, String> = vocabulary::IMMUNITY_MECHANICS
        .iter()
        .map(|m| ((*m).to_owned(), crate::presentation::label(m)))
        .collect();
    for rule in &stats.combat_rules {
        mechanics
            .entry(rule.id.clone())
            .or_insert_with(|| crate::presentation::label(&rule.id));
    }
    for status in &stats.statuses {
        if let Some(name) = status.id.strip_prefix("status:") {
            mechanics
                .entry(format!("mechanic:{name}"))
                .or_insert_with(|| status.display_name.clone());
        }
    }
    let groups: BTreeSet<String> = stored_values(stored)
        .iter()
        .flat_map(|doc| {
            doc.get("character_group_ids")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|g| g.as_str().map(str::to_owned))
                .collect::<Vec<_>>()
        })
        .collect();
    let strings = |values: &[&str]| values.iter().map(|v| (*v).to_owned()).collect();
    Ok(DraftVocabulary {
        stats: stats
            .stats
            .iter()
            .map(|s| Choice {
                id: s.id.0.clone(),
                label: s.display_name.clone(),
            })
            .collect(),
        statuses: stats
            .statuses
            .iter()
            .map(|s| Choice {
                id: s.id.clone(),
                label: s.display_name.clone(),
            })
            .collect(),
        immunity_mechanics: mechanics
            .into_iter()
            .map(|(id, label)| Choice { id, label })
            .collect(),
        operations: codes(&[
            Operation::AddFlat,
            Operation::AddPercentPoints,
            Operation::ReducePercentPoints,
            Operation::MultiplyCurrent,
        ]),
        stacking_rules: strings(vocabulary::STACKING_RULES),
        cap_policies: codes(&[CapPolicy::NormalCap, CapPolicy::CanExceedCap]),
        calculation_supports: codes(&[
            CalculationSupport::Full,
            CalculationSupport::Partial,
            CalculationSupport::None,
        ]),
        triggers: strings(vocabulary::TRIGGERS),
        resolution_timings: strings(vocabulary::RESOLUTION_TIMINGS),
        sides: codes(&[Side::Self_, Side::Ally, Side::Enemy]),
        selections: codes(&[
            Selection::All,
            Selection::Random,
            Selection::Highest,
            Selection::Lowest,
        ]),
        roles: codes(&[
            NinjaRole::Vanguard,
            NinjaRole::Assaulter,
            NinjaRole::Support,
        ]),
        combat_types: codes(&[
            CombatType::Taijutsu,
            CombatType::Ninjutsu,
            CombatType::Genjutsu,
        ]),
        genders: codes(&[Gender::Male, Gender::Female]),
        natures: codes(&[
            Nature::None,
            Nature::Fire,
            Nature::Water,
            Nature::Earth,
            Nature::Wind,
            Nature::Thunder,
        ]),
        equipment_slots: codes(&[
            EquipmentSlot::Weapon,
            EquipmentSlot::Armor,
            EquipmentSlot::Headband,
            EquipmentSlot::Cloak,
            EquipmentSlot::Boots,
            EquipmentSlot::Belt,
        ]),
        weapon_kinds: codes(&[WeaponKind::Kunai, WeaponKind::Shuriken, WeaponKind::Scroll]),
        accessory_slots: ACCESSORY_PAIRS
            .iter()
            .flat_map(|(_, slots)| slots.iter().map(crate::equipment_build::enum_text))
            .collect(),
        attribute_families: ACCESSORY_PAIRS
            .iter()
            .map(|(family, _)| crate::equipment_build::enum_text(family))
            .collect(),
        accessory_pairs: ACCESSORY_PAIRS
            .iter()
            .map(|(family, [a, b])| {
                (
                    crate::equipment_build::enum_text(family),
                    [
                        crate::equipment_build::enum_text(a),
                        crate::equipment_build::enum_text(b),
                    ],
                )
            })
            .collect(),
        character_groups: groups.into_iter().collect(),
    })
}
