//! Read-only Audit of the effective catalogue (Game Data Manager, first milestone): every check
//! the catalogue can be put through without changing anything, reported as `ValidationIssue`s.
//!
//! - Errors: what `ValidatedCatalogue` refuses (the same validators, item by item instead of
//!   stopping at the first), awakenings the engine cannot resolve, registered media whose file is
//!   missing, unreadable, unservable or not what its media type says, and the slot/family
//!   invariants of sets that today only fail late (when a Builder or Generator uses them).
//! - Warnings: valid content that is probably not what was meant (unknown vocabulary, dangling
//!   selectors, duplicated effect IDs, unconventional IDs, release dates out of range, missing
//!   images or texts, pending editorial notes, unused or unregistered media). Never blocking: the
//!   content schema is deliberately NOT hardened to turn these into errors.
//! - Info: what the catalogue is, its calculation coverage, its provenance (definitions modified
//!   locally against the package baseline or the seed) and saved user data that no longer resolves.
//!
//! The Audit reads: a stored catalogue (unvalidated), the package baseline, the embedded seed, the
//! media roots (header bytes only) and, optionally, the user data findings. It never writes.
use crate::{
    AppResult,
    catalogue::{
        CatalogueRepository, CatalogueSnapshot, ContentKind, StoredCatalogue,
        check_content_references, check_entity_asset, check_stat_registry, content_entities, entry,
        parse_assets,
    },
    collections, content_issues,
    issue::{IssueScope, Severity, ValidationIssue},
    mechanics::parse_stats,
    provenance::{ContentOrigin, content_provenance},
    saved_formations, saved_loadouts, saved_ninja_builds,
    user_data::{
        CollectionRepository, SavedFormationRepository, SavedLoadoutRepository,
        SavedNinjaBuildRepository,
    },
    vocabulary,
};
use domain::*;
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    path::PathBuf,
};

/// The media types the desktop serves (`catalogue-asset://`); anything else is never shown.
pub const SERVABLE_MEDIA_TYPES: &[&str] = &["image/png", "image/jpeg", "image/gif", "image/webp"];
/// Media type implied by a file's first bytes, independent of its extension and declaration.
pub fn sniff_media_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

/// What the Audit learns about one registered media file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaProbe {
    /// No configured root has it.
    Missing,
    /// A root has it but it cannot be used (outside its root, not a file, unreadable).
    Unreadable(String),
    /// Found in root number `root` (0 = the first, preferred one); its first bytes.
    Found { root: usize, header: Vec<u8> },
}
/// Read-only access to the media roots, by registered relative path only.
pub trait MediaFiles {
    fn probe(&self, path: &AssetRelativePath) -> MediaProbe;
    /// Every file under the root packages install media into, as `/`-separated relative paths;
    /// `None` when there is no such root or it cannot be listed safely.
    fn installed_files(&self) -> Option<Vec<String>>;
}
/// The media roots exactly as the desktop resolves them: the first root that has a registered
/// path serves it, and a file must stay inside its root.
pub struct MediaRoots {
    roots: Vec<PathBuf>,
    installed: Option<usize>,
}
impl MediaRoots {
    /// `installed` is the index of the root packages install into (the user data directory's
    /// `assets`), the only one whose unregistered files are reported: bundled resources may
    /// legitimately hold other files.
    pub fn new(roots: Vec<PathBuf>, installed: Option<usize>) -> Self {
        Self { roots, installed }
    }
}
const HEADER_BYTES: u64 = 16;
impl MediaFiles for MediaRoots {
    fn probe(&self, path: &AssetRelativePath) -> MediaProbe {
        for (index, root) in self.roots.iter().enumerate() {
            let Ok(root) = root.canonicalize() else {
                continue;
            };
            let candidate = root.join(path.as_str());
            if !candidate.exists() {
                continue;
            }
            let file = match candidate.canonicalize() {
                Ok(file) if file.starts_with(&root) && file.is_file() => file,
                Ok(_) => return MediaProbe::Unreadable("outside its media root".into()),
                Err(e) => return MediaProbe::Unreadable(e.to_string()),
            };
            let mut header = Vec::new();
            return match std::fs::File::open(&file)
                .and_then(|f| f.take(HEADER_BYTES).read_to_end(&mut header))
            {
                Ok(_) => MediaProbe::Found {
                    root: index,
                    header,
                },
                Err(e) => MediaProbe::Unreadable(e.to_string()),
            };
        }
        MediaProbe::Missing
    }
    fn installed_files(&self) -> Option<Vec<String>> {
        let root = self.roots.get(self.installed?)?;
        if !root.exists() {
            return Some(Vec::new());
        }
        let mut files = Vec::new();
        let mut pending = vec![(root.clone(), String::new())];
        while let Some((directory, prefix)) = pending.pop() {
            for item in std::fs::read_dir(&directory).ok()? {
                let item = item.ok()?;
                let kind = item.file_type().ok()?;
                let name = item.file_name().to_string_lossy().into_owned();
                let relative = if prefix.is_empty() {
                    name
                } else {
                    format!("{prefix}/{name}")
                };
                if kind.is_dir() {
                    pending.push((item.path(), relative));
                } else if kind.is_file() {
                    files.push(relative);
                }
                // Links are neither followed nor reported.
            }
        }
        files.sort();
        Some(files)
    }
}

/// The user data part of an Audit (computed separately: it needs the user data repositories).
#[derive(Debug, Clone)]
pub enum UserDataAudit {
    Checked(Vec<ValidationIssue>),
    Unavailable(String),
    NotChecked,
}

pub struct AuditInput<'a> {
    pub stored: &'a StoredCatalogue,
    /// The upstream baseline of the installed package (`stored.info.id`), if one was applied.
    pub baseline: Option<&'a Value>,
    /// The embedded reference catalogue (what a first run installs).
    pub seed: Option<&'a CatalogueSnapshot>,
    pub media: &'a dyn MediaFiles,
    pub user_data: &'a UserDataAudit,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditedCatalogue {
    pub pack_id: String,
    pub pack_version: String,
    pub revision: u64,
    /// `pack@version+rN`: the identity every result computed from this catalogue carries.
    pub identity: String,
    /// The stored catalogue validates as a whole (`ValidatedCatalogue`).
    pub valid: bool,
    pub ninjas: usize,
    pub equipment_sets: usize,
    pub accessory_sets: usize,
    pub assets: usize,
    pub asset_links: usize,
}
#[derive(Debug, Clone, Default, Serialize)]
pub struct AuditSummary {
    pub errors: usize,
    pub warnings: usize,
    pub info: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct AuditReport {
    pub catalogue: AuditedCatalogue,
    pub summary: AuditSummary,
    /// Most severe first, then grouped by scope and entity.
    pub findings: Vec<ValidationIssue>,
}

fn scope_of(kind: &ContentKind) -> IssueScope {
    match kind {
        ContentKind::NinjaDefinition => IssueScope::Ninja,
        ContentKind::EquipmentSetDefinition => IssueScope::Equipment,
        ContentKind::AccessorySetDefinition => IssueScope::Accessory,
    }
}
fn about(issue: ValidationIssue, content: &Content) -> ValidationIssue {
    let e = entry(content);
    issue.entity(e.id.0.clone()).content(e.id.0).named(e.name)
}
fn enum_code(value: &impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// `prefix` followed by one or more `:`-separated segments of `[a-z0-9_]` (plus `extra`).
fn conventional(id: &str, prefix: &str, extra: &[char]) -> bool {
    id.strip_prefix(prefix).is_some_and(|rest| {
        !rest.is_empty()
            && rest.split(':').all(|segment| {
                !segment.is_empty()
                    && segment.chars().all(|c| {
                        c.is_ascii_lowercase()
                            || c.is_ascii_digit()
                            || c == '_'
                            || extra.contains(&c)
                    })
            })
    })
}

/// Every effect object of a document with its JSON pointer.
fn effects_of<'v>(value: &'v Value, path: String, out: &mut Vec<(String, &'v Value)>) {
    match value {
        Value::Object(fields) => {
            if fields.contains_key("trigger") && fields.contains_key("actions") {
                out.push((path.clone(), value));
            }
            for (key, child) in fields {
                effects_of(child, format!("{path}/{key}"), out);
            }
        }
        Value::Array(values) => {
            for (index, child) in values.iter().enumerate() {
                effects_of(child, format!("{path}/{index}"), out);
            }
        }
        _ => {}
    }
}
/// Every `editorial_notes` entry of a document with its JSON pointer.
fn notes_of<'v>(value: &'v Value, path: String, out: &mut Vec<(String, &'v Value)>) {
    match value {
        Value::Object(fields) => {
            for (key, child) in fields {
                let here = format!("{path}/{key}");
                if key == "editorial_notes"
                    && let Some(notes) = child.as_array()
                {
                    for (index, note) in notes.iter().enumerate() {
                        out.push((format!("{here}/{index}"), note));
                    }
                }
                notes_of(child, here, out);
            }
        }
        Value::Array(values) => {
            for (index, child) in values.iter().enumerate() {
                notes_of(child, format!("{path}/{index}"), out);
            }
        }
        _ => {}
    }
}
/// An editorial note exactly as recorded, for the reader: where it is, its `note` text, then every
/// other field it has (`field`, `validation`, `source`...). Nothing is added or reworded.
fn note_text(path: &str, note: &Value) -> String {
    let scalar = |value: &Value| match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    match note {
        Value::Object(fields) => {
            let mut lines = vec![path.to_owned()];
            if let Some(text) = fields.get("note") {
                lines.push(scalar(text));
            }
            lines.extend(
                fields
                    .iter()
                    .filter(|(key, _)| key.as_str() != "note")
                    .map(|(key, value)| format!("{key}: {}", scalar(value))),
            );
            lines.join("\n")
        }
        other => format!("{path}\n{}", scalar(other)),
    }
}
/// Within one severity, findings that repeat the same documented state (pending editorial work)
/// are listed after the structural and semantic ones, so they never bury them.
fn listing_priority(code: &str) -> u8 {
    u8::from(code == "EDITORIAL_NOTES_PENDING")
}
fn mentions_pending(value: &Value) -> bool {
    match value {
        Value::String(text) => text.to_lowercase().contains("pending"),
        Value::Array(values) => values.iter().any(mentions_pending),
        Value::Object(fields) => fields.values().any(mentions_pending),
        _ => false,
    }
}

/// What the effect walk needs to know about the whole catalogue.
struct Context<'a> {
    stats: Option<&'a StatCatalogue>,
    ninja_ids: BTreeSet<String>,
    declared_groups: BTreeSet<String>,
}

fn effect_findings(
    content: &Content,
    document: &Value,
    context: &Context,
    out: &mut Vec<ValidationIssue>,
) {
    let scope = scope_of(&entry(content).kind);
    let issue = |severity, code: &str, message: String, path: String| {
        about(
            ValidationIssue::new(severity, code, scope, message),
            content,
        )
        .at(path)
    };
    let mut effects = Vec::new();
    effects_of(document, String::new(), &mut effects);
    let mut ids: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for (path, effect) in &effects {
        let text = |key: &str| effect.get(key).and_then(Value::as_str).unwrap_or_default();
        let trigger = text("trigger");
        let timing = text("resolution_timing");
        let support = text("calculation_support");
        if !vocabulary::TRIGGERS.contains(&trigger) {
            out.push(issue(
                Severity::Warning,
                "EFFECT_TRIGGER_UNKNOWN",
                format!("Unknown trigger {trigger:?}: it is stored, but nothing evaluates it"),
                format!("{path}/trigger"),
            ));
        }
        if !vocabulary::RESOLUTION_TIMINGS.contains(&timing) {
            out.push(issue(
                Severity::Warning,
                "EFFECT_TIMING_UNKNOWN",
                format!("Unknown resolution timing {timing:?}"),
                format!("{path}/resolution_timing"),
            ));
        }
        for (index, condition) in effect["conditions"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let kind = condition.get("type").and_then(Value::as_str).unwrap_or("");
            if !vocabulary::CONDITION_TYPES.contains(&kind) {
                out.push(issue(
                    Severity::Warning,
                    "CONDITION_TYPE_UNKNOWN",
                    format!("Unknown condition type {kind:?}"),
                    format!("{path}/conditions/{index}/type"),
                ));
            }
        }
        let actions = effect["actions"].as_array().cloned().unwrap_or_default();
        for (index, action) in actions.iter().enumerate() {
            match action.get("type").and_then(Value::as_str) {
                Some("ADD_IMMUNITY") => {
                    let mechanic = action
                        .get("mechanic_id")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let known = match context.stats {
                        Some(stats) => vocabulary::known_mechanic(mechanic, stats),
                        None => vocabulary::IMMUNITY_MECHANICS.contains(&mechanic),
                    };
                    if !known {
                        out.push(issue(
                            Severity::Warning,
                            "IMMUNITY_MECHANIC_UNKNOWN",
                            format!("Unknown immunity mechanic {mechanic:?}"),
                            format!("{path}/actions/{index}/mechanic_id"),
                        ));
                    }
                }
                Some("MODIFY_STAT") => {
                    if let Some(rule) = action.get("stacking_rule").and_then(Value::as_str)
                        && !vocabulary::STACKING_RULES.contains(&rule)
                    {
                        out.push(issue(
                            Severity::Warning,
                            "STACKING_RULE_UNKNOWN",
                            format!(
                                "Unknown stacking rule {rule:?}: the engine leaves it unresolved"
                            ),
                            format!("{path}/actions/{index}/stacking_rule"),
                        ));
                    }
                }
                _ => {}
            }
        }
        // ranking_key is an enum of the content schema already (an unknown one is an Error).
        let target = &effect["target"];
        let selection = target
            .get("selection")
            .and_then(Value::as_str)
            .unwrap_or("");
        if selection == "ALL"
            && (target.get("quantity").is_some_and(|v| !v.is_null())
                || target.get("ranking_key").is_some_and(|v| !v.is_null()))
        {
            out.push(issue(
                Severity::Warning,
                "TARGET_SELECTOR_SUSPICIOUS",
                "A quantity or ranking key only means something with a HIGHEST, LOWEST or RANDOM selection, not ALL".into(),
                format!("{path}/target"),
            ));
        }
        for (index, id) in target["character_ids"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let id = id.as_str().unwrap_or_default();
            if !context.ninja_ids.contains(id) {
                out.push(issue(
                    Severity::Warning,
                    "TARGET_CHARACTER_UNKNOWN",
                    format!("Targets Ninja {id}, which is not in the catalogue: it never matches"),
                    format!("{path}/target/character_ids/{index}"),
                ));
            }
        }
        for (index, id) in target["character_group_ids"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let id = id.as_str().unwrap_or_default();
            if !context.declared_groups.contains(id) {
                out.push(issue(
                    Severity::Warning,
                    "TARGET_GROUP_UNKNOWN",
                    format!("Targets group {id}, which no Ninja of the catalogue belongs to"),
                    format!("{path}/target/character_group_ids/{index}"),
                ));
            }
        }
        // calculation_support against what the static calculation would do with the effect.
        let static_shape = timing == "IMMEDIATE"
            && effect["lifetime"]["type"] == "WHILE_SOURCE_ACTIVE"
            && effect["conditions"].as_array().is_none_or(Vec::is_empty)
            && effect["chance"].as_f64().is_none_or(|c| c >= 100.0)
            && selection == "ALL";
        if trigger == "ALWAYS" && support == "NONE" && static_shape && !actions.is_empty() {
            out.push(issue(
                Severity::Warning,
                "CALCULATION_SUPPORT_SUSPICIOUS",
                "A static ALWAYS effect is marked calculation_support NONE: it is excluded from every total only because of that mark".into(),
                format!("{path}/calculation_support"),
            ));
        }
        if support != "NONE" && actions.is_empty() {
            out.push(issue(
                Severity::Warning,
                "CALCULATION_SUPPORT_SUSPICIOUS",
                format!("calculation_support {support} but the effect has no actions to calculate"),
                format!("{path}/calculation_support"),
            ));
        }
        if trigger == "ALWAYS" && support != "NONE" && timing != "IMMEDIATE" {
            out.push(issue(
                Severity::Warning,
                "CALCULATION_SUPPORT_SUSPICIOUS",
                format!("An ALWAYS effect resolving {timing} is never counted statically, although it is marked {support}"),
                format!("{path}/resolution_timing"),
            ));
        }
        let id = text("id").to_owned();
        if !conventional(&id, "effect:", &['.', '-']) {
            out.push(issue(
                Severity::Warning,
                "ID_CONVENTION",
                format!("Effect ID {id:?} does not follow effect:<lowercase segments>"),
                format!("{path}/id"),
            ));
        }
        // Stage variants of a set are never active together: an ID repeats legitimately across them.
        let group = match path.strip_prefix("/variants/") {
            Some(rest) => format!("variant {}", rest.split('/').next().unwrap_or_default()),
            None => "base".into(),
        };
        *ids.entry(group).or_default().entry(id).or_default() += 1;
    }
    for (group, counts) in ids {
        for (id, count) in counts.into_iter().filter(|(_, n)| *n > 1) {
            let path = effects
                .iter()
                .filter(|(_, e)| e["id"].as_str() == Some(id.as_str()))
                .map(|(p, _)| format!("{p}/id"))
                .nth(1)
                .unwrap_or_default();
            out.push(issue(
                Severity::Warning,
                "EFFECT_ID_DUPLICATE",
                format!("Effect ID {id} is used {count} times in the {group} of this definition"),
                path,
            ));
        }
    }
}

fn set_findings(content: &Content, out: &mut Vec<ValidationIssue>) {
    let scope = scope_of(&entry(content).kind);
    let error = |code: &str, message: String, path: &str| {
        about(ValidationIssue::error(code, scope, message), content).at(path)
    };
    let warning = |code: &str, message: String, path: &str| {
        about(ValidationIssue::warning(code, scope, message), content).at(path)
    };
    let base_bonuses = |source: &Stage,
                        bonuses: Vec<(String, &Stage, usize)>,
                        limit: usize,
                        out: &mut Vec<ValidationIssue>| {
        let mut thresholds = BTreeSet::new();
        for (path, stage, threshold) in bonuses {
            if stage != source {
                out.push(error(
                    "BONUS_STAGE_MISMATCH",
                    format!(
                        "Bonus of stage {} in a definition recorded at stage {}",
                        stage.0, source.0
                    ),
                    &format!("{path}/stage"),
                ));
            }
            if !thresholds.insert(threshold) {
                out.push(error(
                    "BONUS_THRESHOLD_DUPLICATE",
                    format!("Two bonuses for {threshold} pieces"),
                    &format!("{path}/required_pieces"),
                ));
            }
            if threshold == 0 || threshold > limit {
                out.push(warning(
                    "BONUS_THRESHOLD_UNREACHABLE",
                    format!("A bonus for {threshold} pieces can never be reached (1 to {limit})"),
                    &format!("{path}/required_pieces"),
                ));
            }
        }
    };
    match content {
        Content::EquipmentSetDefinition(d) => {
            for slot in EquipmentSlot::ALL
                .iter()
                .filter(|s| **s != EquipmentSlot::Weapon)
            {
                let count = d.pieces.iter().filter(|p| p.slot == *slot).count();
                if count != 1 {
                    out.push(error(
                        "EQUIPMENT_SLOTS_INVALID",
                        format!(
                            "{} has {count} pieces; every non-weapon slot has exactly one",
                            enum_code(slot)
                        ),
                        "/pieces",
                    ));
                }
            }
            let mut kinds = BTreeSet::new();
            let weapons = d
                .pieces
                .iter()
                .filter(|p| p.slot == EquipmentSlot::Weapon)
                .count();
            if weapons == 0 {
                out.push(error(
                    "EQUIPMENT_SLOTS_INVALID",
                    "The set has no WEAPON piece".into(),
                    "/pieces",
                ));
            }
            for (index, piece) in d.pieces.iter().enumerate() {
                let path = format!("/pieces/{index}/weapon_kind");
                match (piece.slot == EquipmentSlot::Weapon, piece.weapon_kind) {
                    (true, None) => out.push(error(
                        "EQUIPMENT_WEAPON_KIND_INVALID",
                        format!("Weapon {} has no weapon kind", piece.id),
                        &path,
                    )),
                    (true, Some(kind)) if !kinds.insert(kind) => out.push(error(
                        "EQUIPMENT_WEAPON_KIND_INVALID",
                        format!("Two weapons of kind {}", enum_code(&kind)),
                        &path,
                    )),
                    (false, Some(_)) => out.push(error(
                        "EQUIPMENT_WEAPON_KIND_INVALID",
                        format!("{} is not a weapon but has a weapon kind", piece.id),
                        &path,
                    )),
                    _ => {}
                }
            }
            if weapons > 0 && kinds.len() < WeaponKind::ALL.len() && kinds.len() == weapons {
                out.push(warning(
                    "EQUIPMENT_WEAPON_KINDS_INCOMPLETE",
                    format!(
                        "The set has {} of the {} weapon kinds",
                        kinds.len(),
                        WeaponKind::ALL.len()
                    ),
                    "/pieces",
                ));
            }
            base_bonuses(
                &d.progression_stage_of_source,
                d.set_bonuses
                    .iter()
                    .enumerate()
                    .map(|(i, b)| (format!("/set_bonuses/{i}"), &b.stage, b.required_pieces))
                    .collect(),
                EquipmentSlot::ALL.len(),
                out,
            );
        }
        Content::AccessorySetDefinition(d) => {
            for slot in AccessorySlot::ALL {
                let count = d.pieces.iter().filter(|p| p.slot == *slot).count();
                if count != 1 {
                    out.push(error(
                        "ACCESSORY_SLOTS_INVALID",
                        format!(
                            "{} has {count} pieces; every accessory slot has exactly one",
                            enum_code(slot)
                        ),
                        "/pieces",
                    ));
                }
            }
            let family_of = |slot: AccessorySlot| {
                ACCESSORY_PAIRS
                    .iter()
                    .find(|(_, slots)| slots.contains(&slot))
                    .map(|(family, _)| *family)
            };
            for (index, piece) in d.pieces.iter().enumerate() {
                if family_of(piece.slot) != Some(piece.attribute_family) {
                    out.push(error(
                        "ACCESSORY_FAMILY_INVALID",
                        format!(
                            "{} ({}) belongs to the {} family, not {}",
                            piece.id,
                            enum_code(&piece.slot),
                            family_of(piece.slot)
                                .map(|f| enum_code(&f))
                                .unwrap_or_default(),
                            enum_code(&piece.attribute_family)
                        ),
                        &format!("/pieces/{index}/attribute_family"),
                    ));
                }
            }
            let pairs = |prefix: String, bonuses: &[PairBonus], out: &mut Vec<ValidationIssue>| {
                let mut seen = BTreeSet::new();
                for (index, bonus) in bonuses.iter().enumerate() {
                    let mut slots = bonus.required_slots;
                    slots.sort();
                    let canonical = ACCESSORY_PAIRS
                        .iter()
                        .find(|(family, _)| *family == bonus.category)
                        .map(|(_, s)| {
                            let mut s = *s;
                            s.sort();
                            s
                        });
                    if canonical != Some(slots) || !seen.insert(bonus.category) {
                        out.push(error(
                            "ACCESSORY_PAIR_INVALID",
                            format!(
                                "The {} pair bonus requires {} + {}, not its family's pair (or repeats it)",
                                enum_code(&bonus.category),
                                enum_code(&bonus.required_slots[0]),
                                enum_code(&bonus.required_slots[1])
                            ),
                            &format!("{prefix}/{index}/required_slots"),
                        ));
                    }
                }
            };
            pairs("/pair_bonuses".into(), &d.pair_bonuses, out);
            for (index, variant) in d.variants.iter().enumerate() {
                pairs(
                    format!("/variants/{index}/pair_bonuses"),
                    &variant.pair_bonuses,
                    out,
                );
            }
            // Pair bonuses are keyed by family (checked above), not by threshold: here only the
            // stage of every base bonus is checked.
            let mut base: Vec<(String, &Stage)> = d
                .pair_bonuses
                .iter()
                .enumerate()
                .map(|(i, b)| (format!("/pair_bonuses/{i}"), &b.stage))
                .collect();
            if let Some(full) = &d.full_set_bonus {
                base.push(("/full_set_bonus".into(), &full.stage));
                if full.required_pieces != AccessorySlot::ALL.len() {
                    out.push(warning(
                        "FULL_SET_THRESHOLD_UNEXPECTED",
                        format!(
                            "The full-set bonus requires {} pieces, not {}",
                            full.required_pieces,
                            AccessorySlot::ALL.len()
                        ),
                        "/full_set_bonus/required_pieces",
                    ));
                }
            }
            for (path, stage) in &base {
                if *stage != &d.progression_stage_of_source {
                    out.push(error(
                        "BONUS_STAGE_MISMATCH",
                        format!(
                            "Bonus of stage {} in a definition recorded at stage {}",
                            stage.0, d.progression_stage_of_source.0
                        ),
                        &format!("{path}/stage"),
                    ));
                }
            }
        }
        Content::NinjaDefinition(_) => {}
    }
}

fn ninja_findings(
    d: &NinjaDefinition,
    content: &Content,
    has_portrait: bool,
    out: &mut Vec<ValidationIssue>,
) {
    let issue = |severity, code: &str, message: String, path: &str| {
        about(
            ValidationIssue::new(severity, code, IssueScope::Ninja, message),
            content,
        )
        .at(path)
    };
    match engine::available_awakening_stages(d) {
        Err(e) => out.push(issue(
            Severity::Error,
            "AWAKENING_STAGES_INVALID",
            format!("The awakening stages cannot be ordered: {e}"),
            "/talent_awakenings",
        )),
        Ok(stages) => {
            for stage in stages {
                if let Err(e) = engine::resolve_ninja(d, &stage) {
                    out.push(issue(
                        Severity::Error,
                        "AWAKENING_UNRESOLVABLE",
                        format!("Stage {} cannot be resolved: {e}", stage.0),
                        "/talent_awakenings",
                    ));
                }
            }
        }
    }
    // The ranges (year 1-9999, month 1-12) are part of the content schema: out of range is an
    // Error (CONTENT_SCHEMA) before this point. Only an incomplete date is left to warn about.
    match (d.release_year, d.release_month) {
        (Some(_), None) | (None, Some(_)) => out.push(issue(
            Severity::Warning,
            "RELEASE_DATE_INCOMPLETE",
            "Only one of release_year and release_month is recorded".into(),
            if d.release_year.is_some() {
                "/release_month"
            } else {
                "/release_year"
            },
        )),
        _ => {}
    }
    if !has_portrait {
        out.push(issue(
            Severity::Warning,
            "NINJA_PORTRAIT_MISSING",
            "The Ninja has no PORTRAIT image".into(),
            "",
        ));
    }
    for (index, skill) in d.skills.iter().enumerate() {
        if !conventional(&skill.id, "skill:", &[]) {
            out.push(issue(
                Severity::Warning,
                "ID_CONVENTION",
                format!(
                    "Skill ID {:?} does not follow skill:<lowercase segments>",
                    skill.id
                ),
                &format!("/skills/{index}/id"),
            ));
        }
    }
    for (index, group) in d.character_group_ids.iter().enumerate() {
        if !conventional(&group.0, "group:", &[]) {
            out.push(issue(
                Severity::Warning,
                "ID_CONVENTION",
                format!(
                    "Group ID {:?} does not follow group:<lowercase segments>",
                    group.0
                ),
                &format!("/character_group_ids/{index}"),
            ));
        }
    }
}

/// `display_text` of every bonus of a set (base and stage variants).
fn display_findings(content: &Content, out: &mut Vec<ValidationIssue>) {
    let scope = scope_of(&entry(content).kind);
    let mut missing = |path: String| {
        out.push(
            about(
                ValidationIssue::warning(
                    "DISPLAY_TEXT_MISSING",
                    scope,
                    "This bonus has no display_text: the screens fall back to its effects",
                ),
                content,
            )
            .at(path),
        )
    };
    let blank = |text: &Option<String>| text.as_deref().is_none_or(|t| t.trim().is_empty());
    match content {
        Content::EquipmentSetDefinition(d) => {
            for (i, b) in d.set_bonuses.iter().enumerate() {
                if blank(&b.display_text) {
                    missing(format!("/set_bonuses/{i}/display_text"));
                }
            }
            for (v, variant) in d.variants.iter().enumerate() {
                for (i, b) in variant.set_bonuses.iter().enumerate() {
                    if blank(&b.display_text) {
                        missing(format!("/variants/{v}/set_bonuses/{i}/display_text"));
                    }
                }
            }
        }
        Content::AccessorySetDefinition(d) => {
            for (i, b) in d.pair_bonuses.iter().enumerate() {
                if blank(&b.display_text) {
                    missing(format!("/pair_bonuses/{i}/display_text"));
                }
            }
            if let Some(b) = &d.full_set_bonus
                && blank(&b.display_text)
            {
                missing("/full_set_bonus/display_text".into());
            }
            for (v, variant) in d.variants.iter().enumerate() {
                for (i, b) in variant.pair_bonuses.iter().enumerate() {
                    if blank(&b.display_text) {
                        missing(format!("/variants/{v}/pair_bonuses/{i}/display_text"));
                    }
                }
                if let Some(b) = &variant.full_set_bonus
                    && blank(&b.display_text)
                {
                    missing(format!("/variants/{v}/full_set_bonus/display_text"));
                }
            }
        }
        Content::NinjaDefinition(_) => {}
    }
}

/// Runs every check. Pure: reads its input, writes nothing.
pub fn audit(input: &AuditInput) -> AuditReport {
    let stored = input.stored;
    let mut out = Vec::new();
    let whole = stored.validate();
    if let Err(e) = &whole {
        out.push(ValidationIssue::error(
            "CATALOGUE_INVALID",
            IssueScope::Catalogue,
            format!("The stored catalogue would be refused as a whole: {e}"),
        ));
    }
    if stored.info.id.trim().is_empty() || stored.info.version.trim().is_empty() {
        out.push(ValidationIssue::error(
            "PACK_INFO_INVALID",
            IssueScope::Catalogue,
            "Pack ID and version must be nonempty",
        ));
    }
    // Registry and media manifest.
    let stats = match parse_stats(&stored.stats_json) {
        Ok(stats) => match check_stat_registry(&stats) {
            Ok(ids) => Some((stats, ids)),
            Err(e) => {
                out.push(ValidationIssue::from_error(
                    "STATS_REGISTRY_INVALID",
                    IssueScope::Catalogue,
                    e,
                ));
                None
            }
        },
        Err(e) => {
            out.push(ValidationIssue::from_error(
                "STATS_REGISTRY_INVALID",
                IssueScope::Catalogue,
                e,
            ));
            None
        }
    };
    if let Err(e) = serde_json::to_string(&stored.assets)
        .map_err(Into::into)
        .and_then(|text| parse_assets(&text))
    {
        out.push(ValidationIssue::from_error(
            "ASSET_MANIFEST_INVALID",
            IssueScope::Asset,
            e,
        ));
    }
    // Definitions, one by one, with the same validator the store uses.
    let mut contents: Vec<(Content, Value)> = Vec::new();
    for (position, document) in stored.documents.iter().enumerate() {
        match content_issues(document) {
            Ok(content) => {
                let value = serde_json::from_str(document).unwrap_or(Value::Null);
                contents.push((content, value));
            }
            Err(issues) => out.extend(issues.into_iter().map(|mut issue| {
                if issue.entity_id.is_none() {
                    issue.entity_id = Some(format!("document #{}", position + 1));
                }
                issue
            })),
        }
    }
    // Identity, references and media links across definitions.
    let mut content_ids = BTreeSet::new();
    let mut entity_kinds = BTreeMap::new();
    let mut owners: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (content, _) in &contents {
        let e = entry(content);
        let scope = scope_of(&e.kind);
        if e.id.0.trim().is_empty() || !content_ids.insert(e.id.clone()) {
            out.push(about(
                ValidationIssue::error(
                    "CONTENT_ID_DUPLICATE",
                    scope,
                    format!("Empty or duplicate content ID {}", e.id),
                ),
                content,
            ));
        }
        for entity in content_entities(content) {
            if entity.id.0.trim().is_empty()
                || entity_kinds
                    .insert(entity.id.clone(), entity.kind)
                    .is_some()
            {
                out.push(
                    about(
                        ValidationIssue::error(
                            "ENTITY_ID_DUPLICATE",
                            scope,
                            format!("Empty or duplicate entity ID {}", entity.id.0),
                        ),
                        content,
                    )
                    .entity(entity.id.0.clone()),
                );
            }
            owners.insert(entity.id.0.clone(), (e.id.0.clone(), e.name.clone()));
        }
        if let Some((stats, ids)) = &stats
            && let Err(error) = check_content_references(content, ids, &stats.statuses)
        {
            out.push(about(
                ValidationIssue::from_error("CONTENT_REFERENCE_INVALID", scope, error),
                content,
            ));
        }
    }
    let located = |issue: ValidationIssue, entity: &str| match owners.get(entity) {
        Some((content, name)) => issue.content(content.clone()).named(name.clone()),
        None => issue,
    };
    for (index, link) in stored.assets.entity_assets.iter().enumerate() {
        if let Err((code, message)) = check_entity_asset(link, &entity_kinds) {
            out.push(located(
                ValidationIssue::error(code, IssueScope::Asset, message)
                    .entity(link.entity_id.0.clone())
                    .at(format!("entity_assets/{index}")),
                &link.entity_id.0,
            ));
        }
    }
    // Per definition.
    let roles: BTreeSet<(String, AssetRole)> = stored
        .assets
        .entity_assets
        .iter()
        .map(|l| (l.entity_id.0.clone(), l.role))
        .collect();
    let context = Context {
        stats: stats.as_ref().map(|(s, _)| s),
        ninja_ids: contents
            .iter()
            .filter(|(c, _)| matches!(c, Content::NinjaDefinition(_)))
            .map(|(c, _)| entry(c).id.0)
            .collect(),
        declared_groups: contents
            .iter()
            .filter_map(|(c, _)| match c {
                Content::NinjaDefinition(d) => {
                    Some(d.character_group_ids.iter().map(|g| g.0.clone()))
                }
                _ => None,
            })
            .flatten()
            .collect(),
    };
    let mut coverage: BTreeMap<String, usize> = BTreeMap::new();
    let mut static_effects = 0usize;
    for (content, document) in &contents {
        let e = entry(content);
        let scope = scope_of(&e.kind);
        let prefix = match e.kind {
            ContentKind::NinjaDefinition => "ninja:",
            ContentKind::EquipmentSetDefinition => "equipment_set:",
            ContentKind::AccessorySetDefinition => "accessory_set:",
        };
        if !conventional(&e.id.0, prefix, &[]) {
            out.push(about(
                ValidationIssue::warning(
                    "ID_CONVENTION",
                    scope,
                    format!(
                        "Content ID {} does not follow {prefix}<lowercase segments>",
                        e.id
                    ),
                )
                .at("/id"),
                content,
            ));
        }
        match content {
            Content::NinjaDefinition(d) => ninja_findings(
                d,
                content,
                roles.contains(&(d.id.0.clone(), AssetRole::Portrait)),
                &mut out,
            ),
            Content::EquipmentSetDefinition(_) | Content::AccessorySetDefinition(_) => {
                set_findings(content, &mut out);
                display_findings(content, &mut out);
                let piece_prefix = if matches!(content, Content::EquipmentSetDefinition(_)) {
                    "equipment_piece:"
                } else {
                    "accessory_piece:"
                };
                for entity in content_entities(content) {
                    if !roles.contains(&(entity.id.0.clone(), AssetRole::ItemImage)) {
                        out.push(
                            about(
                                ValidationIssue::warning(
                                    "PIECE_IMAGE_MISSING",
                                    scope,
                                    format!("Piece {} has no ITEM_IMAGE", entity.id.0),
                                ),
                                content,
                            )
                            .entity(entity.id.0.clone()),
                        );
                    }
                    if !conventional(&entity.id.0, piece_prefix, &[]) {
                        out.push(
                            about(
                                ValidationIssue::warning(
                                    "ID_CONVENTION",
                                    scope,
                                    format!(
                                        "Piece ID {} does not follow {piece_prefix}<lowercase segments>",
                                        entity.id.0
                                    ),
                                ),
                                content,
                            )
                            .entity(entity.id.0.clone()),
                        );
                    }
                }
            }
        }
        effect_findings(content, document, &context, &mut out);
        let mut effects = Vec::new();
        effects_of(document, String::new(), &mut effects);
        for (_, effect) in &effects {
            *coverage
                .entry(effect["calculation_support"].as_str().unwrap_or("?").into())
                .or_default() += 1;
            static_effects += usize::from(effect["trigger"] == "ALWAYS");
        }
        let mut notes = Vec::new();
        notes_of(document, String::new(), &mut notes);
        let pending: Vec<_> = notes.iter().filter(|(_, n)| mentions_pending(n)).collect();
        if let Some((path, _)) = pending.first() {
            out.push(
                about(
                    ValidationIssue::warning(
                        "EDITORIAL_NOTES_PENDING",
                        scope,
                        format!(
                            "{} of this definition mention pending work",
                            plural(pending.len(), "editorial note", "editorial notes")
                        ),
                    ),
                    content,
                )
                .at(path.clone())
                .with_details(pending.iter().map(|(at, note)| note_text(at, note)))
                .with_records(
                    pending
                        .iter()
                        .map(|(at, note)| crate::issue::RecordedEntry {
                            path: at.clone(),
                            value: (*note).clone(),
                        }),
                ),
            );
        }
    }
    // Media files.
    let linked: BTreeMap<&AssetId, Vec<&EntityAssetRef>> =
        stored
            .assets
            .entity_assets
            .iter()
            .fold(BTreeMap::new(), |mut map, link| {
                map.entry(&link.asset_id).or_default().push(link);
                map
            });
    let status_icons = stats
        .as_ref()
        .map(|(s, _)| crate::status_management::icon_ids(s))
        .unwrap_or_default();
    for asset in &stored.assets.assets {
        let links = linked.get(&asset.id);
        let owner = links.and_then(|l| l.first()).map(|l| l.entity_id.0.clone());
        let issue = |severity, code: &str, message: String| {
            let issue = ValidationIssue::new(severity, code, IssueScope::Asset, message)
                .entity(asset.id.as_str())
                .at(asset.relative_path.as_str());
            match &owner {
                Some(entity) => located(issue, entity),
                None => issue,
            }
        };
        let status_icon = status_icons.contains(&asset.id);
        if links.is_none() && !status_icon {
            out.push(issue(
                Severity::Warning,
                "ASSET_UNUSED",
                format!(
                    "Asset {} is registered but no entity uses it",
                    asset.id.as_str()
                ),
            ));
        }
        if !SERVABLE_MEDIA_TYPES.contains(&asset.media_type.as_str()) {
            out.push(issue(
                Severity::Error,
                "ASSET_MEDIA_TYPE_UNSUPPORTED",
                format!(
                    "{} is not a media type the application can show",
                    asset.media_type
                ),
            ));
        }
        match input.media.probe(&asset.relative_path) {
            MediaProbe::Missing => out.push(issue(
                Severity::Error,
                "ASSET_FILE_MISSING",
                "The registered file exists in no media root".into(),
            )),
            MediaProbe::Unreadable(reason) => out.push(issue(
                Severity::Error,
                "ASSET_FILE_UNREADABLE",
                format!("The registered file cannot be used: {reason}"),
            )),
            MediaProbe::Found { header, .. } => {
                let actual = sniff_media_type(&header);
                if actual != Some(asset.media_type.as_str()) {
                    out.push(issue(
                        Severity::Error,
                        "ASSET_SIGNATURE_MISMATCH",
                        format!(
                            "Declared {}, but the file is {}",
                            asset.media_type,
                            actual.unwrap_or("not a recognised image")
                        ),
                    ));
                }
            }
        }
    }
    if let Some(files) = input.media.installed_files() {
        let registered: BTreeSet<&str> = stored
            .assets
            .assets
            .iter()
            .map(|a| a.relative_path.as_str())
            .collect();
        let extra: Vec<_> = files
            .iter()
            .filter(|f| !registered.contains(f.as_str()))
            .collect();
        if let Some(first) = extra.first() {
            let shown: Vec<_> = extra.iter().take(10).map(|s| s.as_str()).collect();
            out.push(
                ValidationIssue::warning(
                    "ASSET_FILES_UNREGISTERED",
                    IssueScope::Asset,
                    format!(
                        "{} in the installed media folder no asset registers (left by earlier packages, or copied by hand): {}{}",
                        plural(extra.len(), "file", "files"),
                        shown.join(", "),
                        if extra.len() > shown.len() { ", ..." } else { "" }
                    ),
                )
                .at(first.as_str()),
            );
        }
    }
    // Information.
    let count = |kind: ContentKind| {
        contents
            .iter()
            .filter(|(c, _)| entry(c).kind == kind)
            .count()
    };
    let catalogue = AuditedCatalogue {
        pack_id: stored.info.id.clone(),
        pack_version: stored.info.version.clone(),
        revision: stored.revision,
        identity: format!(
            "{}@{}+r{}",
            stored.info.id, stored.info.version, stored.revision
        ),
        valid: whole.is_ok(),
        ninjas: count(ContentKind::NinjaDefinition),
        equipment_sets: count(ContentKind::EquipmentSetDefinition),
        accessory_sets: count(ContentKind::AccessorySetDefinition),
        assets: stored.assets.assets.len(),
        asset_links: stored.assets.entity_assets.len(),
    };
    out.push(ValidationIssue::info(
        "CATALOGUE_SUMMARY",
        IssueScope::Catalogue,
        format!(
            "{}: {}, {}, {}; {} with {}. Base package {} version {}; revision {}.",
            catalogue.identity,
            plural(catalogue.ninjas, "Ninja", "Ninjas"),
            plural(catalogue.equipment_sets, "Equipment set", "Equipment sets"),
            plural(catalogue.accessory_sets, "Accessory set", "Accessory sets"),
            plural(catalogue.assets, "asset", "assets"),
            plural(catalogue.asset_links, "link", "links"),
            catalogue.pack_id,
            catalogue.pack_version,
            catalogue.revision
        ),
    ));
    let total: usize = coverage.values().sum();
    out.push(ValidationIssue::info(
        "CALCULATION_COVERAGE",
        IssueScope::Catalogue,
        format!(
            "{}: {}. {} fire ALWAYS (the only ones the static calculation can count).",
            plural(total, "effect", "effects"),
            coverage
                .iter()
                .map(|(support, n)| format!("{support} {n}"))
                .collect::<Vec<_>>()
                .join(" · "),
            static_effects
        ),
    ));
    if let Ok(validated) = &whole {
        match content_provenance(validated.snapshot(), input.baseline, input.seed) {
            Ok(provenance) => {
                let by = |origin| provenance.iter().filter(|p| p.origin == origin).count();
                let modified: Vec<_> = provenance.iter().filter(|p| p.locally_modified).collect();
                out.push(ValidationIssue::info(
                    "PROVENANCE_SUMMARY",
                    IssueScope::Catalogue,
                    format!(
                        "From the installed package: {} · from the seed only: {} · local only: {} · modified locally: {}{}",
                        by(ContentOrigin::Package),
                        by(ContentOrigin::Seed),
                        by(ContentOrigin::Local),
                        modified.len(),
                        if input.baseline.is_none() {
                            " (no package baseline: definitions are compared with the seed only)"
                        } else {
                            ""
                        }
                    ),
                ));
                for p in &provenance {
                    let Some((content, _)) = contents.iter().find(|(c, _)| entry(c).id == p.id)
                    else {
                        continue;
                    };
                    let scope = scope_of(&entry(content).kind);
                    if p.locally_modified {
                        out.push(about(
                            ValidationIssue::info(
                                "CONTENT_LOCALLY_MODIFIED",
                                scope,
                                format!(
                                    "Differs from the version its {} provided",
                                    if p.origin == ContentOrigin::Package {
                                        "package"
                                    } else {
                                        "seed"
                                    }
                                ),
                            ),
                            content,
                        ));
                    } else if p.origin == ContentOrigin::Local {
                        out.push(about(
                            ValidationIssue::info(
                                "CONTENT_LOCAL_ONLY",
                                scope,
                                "Neither the installed package nor the seed has this definition",
                            ),
                            content,
                        ));
                    }
                }
            }
            Err(e) => out.push(ValidationIssue::from_error(
                "PROVENANCE_UNAVAILABLE",
                IssueScope::Catalogue,
                e,
            )),
        }
    }
    match input.user_data {
        UserDataAudit::Checked(issues) => out.extend(issues.iter().cloned()),
        UserDataAudit::Unavailable(reason) => out.push(ValidationIssue::info(
            "USER_DATA_UNAVAILABLE",
            IssueScope::UserData,
            format!("Saved user data could not be checked: {reason}"),
        )),
        UserDataAudit::NotChecked => {}
    }
    // Errors, then Warnings, then Info; within a severity, repeated editorial notes go last.
    out.sort_by(|a, b| {
        (
            a.severity,
            listing_priority(&a.code),
            a.scope,
            &a.content_id,
            &a.entity_id,
            &a.code,
            &a.path,
        )
            .cmp(&(
                b.severity,
                listing_priority(&b.code),
                b.scope,
                &b.content_id,
                &b.entity_id,
                &b.code,
                &b.path,
            ))
    });
    let summary = AuditSummary {
        errors: out.iter().filter(|i| i.severity == Severity::Error).count(),
        warnings: out
            .iter()
            .filter(|i| i.severity == Severity::Warning)
            .count(),
        info: out.iter().filter(|i| i.severity == Severity::Info).count(),
    };
    AuditReport {
        catalogue,
        summary,
        findings: out,
    }
}

/// Saved user data that no longer resolves against `catalogue`: the same descriptions the saved
/// lists show (`NEEDS_ATTENTION`, Collection members that are not usable), as Info findings.
/// Reads only.
pub fn audit_user_data<U>(
    catalogue: &impl CatalogueRepository,
    user: &U,
) -> AppResult<Vec<ValidationIssue>>
where
    U: SavedLoadoutRepository<ManualEquipmentLoadout>
        + SavedLoadoutRepository<ManualAccessoryLoadout>
        + SavedNinjaBuildRepository
        + SavedFormationRepository
        + CollectionRepository,
{
    let snapshot = catalogue
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let mut out = Vec::new();
    let mut checked = 0;
    let unresolved = |kind: &str, id: i64, name: &str, details: Vec<String>| {
        ValidationIssue::info(
            "USER_DATA_UNRESOLVED",
            IssueScope::UserData,
            format!(
                "{kind} \"{name}\" no longer resolves: {}",
                details.join("; ")
            ),
        )
        .entity(format!("{}:{id}", kind.to_lowercase().replace(' ', "_")))
        .named(name)
    };
    for (kind, list) in [
        (
            "Saved Equipment Loadout",
            saved_loadouts::list::<ManualEquipmentLoadout>(user, catalogue, None)?,
        ),
        (
            "Saved Accessory Loadout",
            saved_loadouts::list::<ManualAccessoryLoadout>(user, catalogue, None)?,
        ),
    ] {
        for saved in list {
            checked += 1;
            if saved.status != "READY" {
                let details = saved
                    .slots
                    .iter()
                    .filter_map(|s| s.issue.as_ref().map(|i| format!("{}: {}", s.slot, i.code)))
                    .collect();
                out.push(unresolved(kind, saved.id, &saved.name, details));
            }
        }
    }
    for saved in saved_ninja_builds::list(user, catalogue, None)? {
        checked += 1;
        if saved.status != "READY" {
            let details = saved.issues.iter().map(|i| i.code.clone()).collect();
            out.push(unresolved(
                "Saved Ninja Build",
                saved.id,
                &saved.name,
                details,
            ));
        }
    }
    for saved in saved_formations::list(user, &snapshot, None)? {
        checked += 1;
        if saved.status != "READY" {
            let details = saved.issues.iter().map(|i| i.code.clone()).collect();
            out.push(unresolved(
                "Saved Formation",
                saved.id,
                &saved.name,
                details,
            ));
        }
    }
    for collection in collections::list(&snapshot, user, None)? {
        checked += 1;
        let details: Vec<String> = collection
            .members
            .iter()
            .filter(|m| m.status != "USABLE")
            .map(|m| format!("{}: {}", m.content_id, m.status))
            .collect();
        if !details.is_empty() {
            out.push(
                unresolved("Collection", collection.id.0, &collection.name, details)
                    .entity(format!("collection:{}", collection.id.0)),
            );
        }
    }
    out.push(ValidationIssue::info(
        "USER_DATA_SUMMARY",
        IssueScope::UserData,
        format!(
            "{} checked against the catalogue; {} no longer {}",
            plural(checked, "saved record", "saved records"),
            out.len(),
            if out.len() == 1 {
                "resolves"
            } else {
                "resolve"
            }
        ),
    ));
    Ok(out)
}

/// The finding codes, by severity (documentation and the UI legend).
pub const ERROR_CODES: &[&str] = &[
    "CATALOGUE_INVALID",
    "PACK_INFO_INVALID",
    "STATS_REGISTRY_INVALID",
    "ASSET_MANIFEST_INVALID",
    "CONTENT_JSON_INVALID",
    "CONTENT_ACTION_INVALID",
    "CONTENT_SCHEMA",
    "CONTENT_STRUCTURE_INVALID",
    "CONTENT_VARIANTS_INVALID",
    "CONTENT_ID_DUPLICATE",
    "ENTITY_ID_DUPLICATE",
    "CONTENT_REFERENCE_INVALID",
    "ASSET_LINK_UNKNOWN_ENTITY",
    "ASSET_LINK_ROLE_INCOMPATIBLE",
    "AWAKENING_STAGES_INVALID",
    "AWAKENING_UNRESOLVABLE",
    "EQUIPMENT_SLOTS_INVALID",
    "EQUIPMENT_WEAPON_KIND_INVALID",
    "ACCESSORY_SLOTS_INVALID",
    "ACCESSORY_FAMILY_INVALID",
    "ACCESSORY_PAIR_INVALID",
    "BONUS_STAGE_MISMATCH",
    "BONUS_THRESHOLD_DUPLICATE",
    "ASSET_MEDIA_TYPE_UNSUPPORTED",
    "ASSET_FILE_MISSING",
    "ASSET_FILE_UNREADABLE",
    "ASSET_SIGNATURE_MISMATCH",
];
pub const WARNING_CODES: &[&str] = &[
    "EFFECT_TRIGGER_UNKNOWN",
    "EFFECT_TIMING_UNKNOWN",
    "CONDITION_TYPE_UNKNOWN",
    "IMMUNITY_MECHANIC_UNKNOWN",
    "STACKING_RULE_UNKNOWN",
    "TARGET_SELECTOR_SUSPICIOUS",
    "TARGET_CHARACTER_UNKNOWN",
    "TARGET_GROUP_UNKNOWN",
    "CALCULATION_SUPPORT_SUSPICIOUS",
    "EFFECT_ID_DUPLICATE",
    "ID_CONVENTION",
    "RELEASE_DATE_INCOMPLETE",
    "NINJA_PORTRAIT_MISSING",
    "PIECE_IMAGE_MISSING",
    "DISPLAY_TEXT_MISSING",
    "EDITORIAL_NOTES_PENDING",
    "EQUIPMENT_WEAPON_KINDS_INCOMPLETE",
    "BONUS_THRESHOLD_UNREACHABLE",
    "FULL_SET_THRESHOLD_UNEXPECTED",
    "ASSET_UNUSED",
    "ASSET_FILES_UNREGISTERED",
];
pub const INFO_CODES: &[&str] = &[
    "CATALOGUE_SUMMARY",
    "CALCULATION_COVERAGE",
    "PROVENANCE_SUMMARY",
    "PROVENANCE_UNAVAILABLE",
    "CONTENT_LOCALLY_MODIFIED",
    "CONTENT_LOCAL_ONLY",
    "USER_DATA_SUMMARY",
    "USER_DATA_UNRESOLVED",
    "USER_DATA_UNAVAILABLE",
];
