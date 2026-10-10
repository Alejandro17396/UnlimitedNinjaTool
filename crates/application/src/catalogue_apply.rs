//! Game Data Manager, third milestone: what a runtime write of the catalogue would store, decided
//! purely (docs/41, ADR-043). Nothing here writes: each `plan_*` either refuses with a structured
//! reason, or returns the COMPLETE catalogue to store (validated as a whole), the definitions'
//! local state, and the staged files the write needs. The desktop then copies those files, takes
//! the mandatory backup and stores the plan in one transaction that re-checks the revision.
//!
//! Apply is the only way from a Draft to the stored catalogue: the Draft is checked against the
//! revision it was made on (optimistic lock, never merged), validated again individually and in
//! context exactly as the Preview did (`draft::evaluate`), and the hypothetical catalogue
//! (`draft::draft_overlay`, the one the Preview showed) must validate as a whole.
use crate::{
    catalogue::{ContentKind, ContentState, StoredCatalogue, ValidatedCatalogue},
    draft::{
        Draft, DraftEnvironment, DraftImpact, DraftMode, DraftOrigin, DraftStatus, ImpactRecord,
        USER_ASSET_PREFIX, canonical_of, definitions_referencing, draft_overlay, evaluate,
    },
    issue::{IssueScope, Severity, ValidationIssue},
    provenance::ContentOrigin,
};
use domain::*;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Operation {
    Create,
    Edit,
    Duplicate,
    RestoreOriginal,
    Archive,
    Unarchive,
    Delete,
    RestoreBackup,
    ImportPackage,
}
impl Operation {
    /// The backup reason slug of the operation.
    pub fn reason(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Edit => "edit",
            Self::Duplicate => "duplicate",
            Self::RestoreOriginal => "restore-original",
            Self::Archive => "archive",
            Self::Unarchive => "unarchive",
            Self::Delete => "delete",
            Self::RestoreBackup => "pre-restore",
            Self::ImportPackage => "package",
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Self::Create => "CREATE",
            Self::Edit => "EDIT",
            Self::Duplicate => "DUPLICATE",
            Self::RestoreOriginal => "RESTORE_ORIGINAL",
            Self::Archive => "ARCHIVE",
            Self::Unarchive => "UNARCHIVE",
            Self::Delete => "DELETE",
            Self::RestoreBackup => "RESTORE_BACKUP",
            Self::ImportPackage => "IMPORT_PACKAGE",
        }
    }
}

/// Why a write was refused. Nothing was written, the revision did not change and no cache was
/// invalidated.
#[derive(Debug, Clone, Serialize)]
pub struct WriteRefusal {
    /// `STALE_REVISION`, `INVALID`, `NO_CHANGES`, `WARNINGS_NOT_CONFIRMED`, `CATALOGUE_INVALID`,
    /// `NOT_FOUND`, `DELETE_NOT_CUSTOM`, `DELETE_REFERENCED`.
    pub code: &'static str,
    pub message: String,
    pub issues: Vec<ValidationIssue>,
}
impl std::fmt::Display for WriteRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for WriteRefusal {}
fn refuse(code: &'static str, message: impl Into<String>) -> WriteRefusal {
    WriteRefusal {
        code,
        message: message.into(),
        issues: Vec::new(),
    }
}
pub const STALE_MESSAGE: &str =
    "Catalogue changed since this Draft was created. Revalidate/rebase before applying.";

/// A staged file the write needs in the installed media root (`relative_path`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StagedFile {
    pub relative_path: String,
    /// `<sha256>.<ext>`: the name in the staging area.
    pub file_name: String,
    pub sha256: String,
}
/// What one runtime write stores.
#[derive(Debug, Clone)]
pub struct WritePlan {
    pub operation: Operation,
    pub content_id: String,
    pub content_name: String,
    /// The revision the plan was made on: the write is refused if the store is no longer at it.
    pub expected_revision: u64,
    /// The complete catalogue to store, validated as a whole.
    pub catalogue: ValidatedCatalogue,
    pub states: BTreeMap<String, ContentState>,
    pub staged: Vec<StagedFile>,
    pub warnings: Vec<ValidationIssue>,
}

fn staged_files(stored: &StoredCatalogue, overlay: &StoredCatalogue) -> Vec<StagedFile> {
    overlay
        .assets
        .assets
        .iter()
        .filter(|a| {
            a.id.as_str().starts_with(USER_ASSET_PREFIX)
                && !stored.assets.assets.iter().any(|s| s.id == a.id)
        })
        .filter_map(|a| {
            let path = a.relative_path.as_str();
            let file_name = path.rsplit('/').next()?.to_owned();
            Some(StagedFile {
                relative_path: path.to_owned(),
                sha256: file_name.split('.').next()?.to_owned(),
                file_name,
            })
        })
        .collect()
}
fn validated(stored: &StoredCatalogue) -> Result<ValidatedCatalogue, WriteRefusal> {
    stored.validate().map_err(|e| {
        refuse(
            "CATALOGUE_INVALID",
            format!("The catalogue would be refused as a whole: {e}"),
        )
    })
}
fn check_revision(stored: &StoredCatalogue, expected: u64) -> Result<(), WriteRefusal> {
    if stored.revision != expected {
        let mut refusal = refuse("STALE_REVISION", STALE_MESSAGE);
        refusal.issues.push(ValidationIssue::error(
            "STALE_REVISION",
            IssueScope::Catalogue,
            format!(
                "Prepared on revision {expected}; the catalogue is now at revision {}",
                stored.revision
            ),
        ));
        return Err(refusal);
    }
    Ok(())
}

/// Apply a Draft: refused when the catalogue moved since the Draft's revision, when the Draft has
/// any error (validated again here, individually and in context), when it changes nothing, when
/// it has warnings the user did not confirm, or when the resulting catalogue is refused as a
/// whole. Otherwise the plan stores exactly the Preview's catalogue: an EDIT replaces the
/// definition in its place, a new definition goes at the end, images change with it, and the
/// definition is stamped `modified_at = now` (an archived definition stays archived).
pub fn plan_apply(
    draft: &Draft,
    env: &DraftEnvironment,
    confirm_warnings: bool,
    now: &str,
) -> Result<WritePlan, WriteRefusal> {
    let stored = env.stored;
    check_revision(stored, draft.base_revision)?;
    let evaluation = evaluate(draft, env);
    let errors: Vec<ValidationIssue> = evaluation
        .issues
        .iter()
        .filter(|i| i.severity == Severity::Error)
        .cloned()
        .collect();
    if !errors.is_empty() {
        return Err(WriteRefusal {
            code: "INVALID",
            message: format!(
                "The Draft has {} error(s): fix them before applying",
                errors.len()
            ),
            issues: errors,
        });
    }
    match evaluation.status {
        DraftStatus::StaleRevision => return Err(refuse("STALE_REVISION", STALE_MESSAGE)),
        DraftStatus::NoChanges => {
            return Err(refuse(
                "NO_CHANGES",
                "Nothing would change: the Draft means what is stored",
            ));
        }
        _ => {}
    }
    let warnings: Vec<ValidationIssue> = evaluation
        .issues
        .iter()
        .filter(|i| i.severity == Severity::Warning)
        .cloned()
        .collect();
    if !warnings.is_empty() && !confirm_warnings {
        return Err(WriteRefusal {
            code: "WARNINGS_NOT_CONFIRMED",
            message: format!(
                "The Draft has {} warning(s): confirm them to apply",
                warnings.len()
            ),
            issues: warnings,
        });
    }
    let content = crate::content_issues(&draft.document).map_err(|issues| WriteRefusal {
        code: "INVALID",
        message: "The Draft's document is not a valid definition".into(),
        issues,
    })?;
    let id = crate::catalogue::entry(&content).id.0;
    let name = crate::catalogue::entry(&content).name;
    let mut overlay = draft_overlay(draft, stored, &content);
    let state = overlay.states.entry(id.clone()).or_default();
    state.modified_at = Some(now.to_owned());
    let catalogue = validated(&overlay)?;
    Ok(WritePlan {
        operation: match (draft.origin, draft.mode) {
            (DraftOrigin::RestoreOriginal, _) => Operation::RestoreOriginal,
            (_, DraftMode::Create) => Operation::Create,
            (_, DraftMode::Edit) => Operation::Edit,
            (_, DraftMode::Duplicate) => Operation::Duplicate,
        },
        content_id: id,
        content_name: name,
        expected_revision: stored.revision,
        staged: staged_files(stored, &overlay),
        states: overlay.states,
        catalogue,
        warnings,
    })
}

fn document_of<'s>(stored: &'s StoredCatalogue, id: &str) -> Option<(&'s String, Value)> {
    stored.documents.iter().find_map(|text| {
        let value: Value = serde_json::from_str(text).ok()?;
        (value.get("id").and_then(Value::as_str) == Some(id)).then_some((text, value))
    })
}
fn name_of(value: &Value, id: &str) -> String {
    value
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(id)
        .to_owned()
}

/// Archive (or unarchive) a definition: it stays stored and resolvable by ID; only listings and
/// candidate pools leave it out. Pieces are never archived on their own.
pub fn plan_archive(
    stored: &StoredCatalogue,
    id: &str,
    archived: bool,
    expected_revision: u64,
    now: &str,
) -> Result<WritePlan, WriteRefusal> {
    check_revision(stored, expected_revision)?;
    let (_, value) = document_of(stored, id)
        .ok_or_else(|| refuse("NOT_FOUND", format!("Unknown definition {id}")))?;
    let mut states = stored.states.clone();
    let state = states.entry(id.to_owned()).or_default();
    if state.archived == archived {
        return Err(refuse(
            "NO_CHANGES",
            if archived {
                format!("{id} is already archived")
            } else {
                format!("{id} is not archived")
            },
        ));
    }
    state.archived = archived;
    state.archived_at = archived.then(|| now.to_owned());
    Ok(WritePlan {
        operation: if archived {
            Operation::Archive
        } else {
            Operation::Unarchive
        },
        content_id: id.to_owned(),
        content_name: name_of(&value, id),
        expected_revision,
        catalogue: validated(stored)?,
        states,
        staged: Vec::new(),
        warnings: Vec::new(),
    })
}

/// The IDs saved data and other definitions can name for a definition: its own and its pieces'.
pub fn definition_ids(stored: &StoredCatalogue, id: &str) -> Vec<String> {
    let Some((_, value)) = document_of(stored, id) else {
        return Vec::new();
    };
    let mut ids = vec![id.to_owned()];
    ids.extend(
        value
            .get("pieces")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|p| p.get("id").and_then(Value::as_str).map(str::to_owned)),
    );
    ids
}

fn original_documents(
    baseline: Option<&Value>,
    seed: Option<&ValidatedCatalogue>,
) -> (BTreeMap<String, Value>, BTreeMap<String, Value>) {
    let by_id = |docs: Vec<Value>| -> BTreeMap<String, Value> {
        docs.into_iter()
            .filter_map(|mut doc| {
                crate::catalogue_update::canonical_value(&mut doc);
                Some((doc.get("id")?.as_str()?.to_owned(), doc))
            })
            .collect()
    };
    let package = by_id(
        baseline
            .and_then(|b| b.get("contents"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
    );
    let seeded = by_id(
        seed.map(|s| {
            s.documents()
                .iter()
                .filter_map(|text| canonical_of(text))
                .collect()
        })
        .unwrap_or_default(),
    );
    (package, seeded)
}

/// Delete a definition for good. Only custom content (neither the installed package nor the seed
/// provides it: package and seed content is archived instead), and only when nothing refers to it:
/// no Collection, saved build, loadout or formation (`references`, read from the user data by the
/// caller) and no other definition. Its image links go with it (and asset definitions no other
/// link uses); files on disk are never deleted.
pub fn plan_delete(
    stored: &StoredCatalogue,
    id: &str,
    expected_revision: u64,
    baseline: Option<&Value>,
    seed: Option<&ValidatedCatalogue>,
    references: &DraftImpact,
) -> Result<WritePlan, WriteRefusal> {
    check_revision(stored, expected_revision)?;
    let (text, value) = document_of(stored, id)
        .ok_or_else(|| refuse("NOT_FOUND", format!("Unknown definition {id}")))?;
    let (package, seeded) = original_documents(baseline, seed);
    if package.contains_key(id) || seeded.contains_key(id) {
        return Err(refuse(
            "DELETE_NOT_CUSTOM",
            format!(
                "{id} comes from the installed package or the seed: archive it instead (Delete is only for custom content)"
            ),
        ));
    }
    let ids = definition_ids(stored, id);
    let definitions = definitions_referencing(stored, &ids);
    let groups: [(&str, &Vec<ImpactRecord>); 6] = [
        ("Collection", &references.collections),
        ("Saved Ninja Build", &references.saved_ninja_builds),
        (
            "Saved Equipment Loadout",
            &references.saved_equipment_loadouts,
        ),
        (
            "Saved Accessory Loadout",
            &references.saved_accessory_loadouts,
        ),
        ("Formation", &references.formations),
        ("Definition", &definitions),
    ];
    let found: Vec<ValidationIssue> = groups
        .iter()
        .flat_map(|(label, records)| {
            records.iter().map(move |r| {
                ValidationIssue::error(
                    "DELETE_REFERENCED",
                    IssueScope::UserData,
                    format!("{label} \"{}\" refers to it", r.name),
                )
                .entity(r.id.clone())
            })
        })
        .collect();
    if !references.user_data_checked {
        return Err(refuse(
            "DELETE_REFERENCED",
            "The saved data could not be read, so it is unknown whether something refers to this definition: nothing was deleted",
        ));
    }
    if !found.is_empty() {
        return Err(WriteRefusal {
            code: "DELETE_REFERENCED",
            message: format!(
                "{} saved record(s) or definition(s) refer to {id}: remove those references (or archive it) first",
                found.len()
            ),
            issues: found,
        });
    }
    let entities: BTreeSet<&String> = ids.iter().collect();
    let mut next = stored.clone();
    next.documents.retain(|doc| doc != text);
    next.states.remove(id);
    let removed: BTreeSet<AssetId> = next
        .assets
        .entity_assets
        .iter()
        .filter(|l| entities.contains(&l.entity_id.0))
        .map(|l| l.asset_id.clone())
        .collect();
    next.assets
        .entity_assets
        .retain(|l| !entities.contains(&l.entity_id.0));
    let mut still_used: BTreeSet<AssetId> = next
        .assets
        .entity_assets
        .iter()
        .map(|l| l.asset_id.clone())
        .collect();
    still_used.extend(
        crate::mechanics::parse_stats(&next.stats_json)
            .map(|s| crate::status_management::icon_ids(&s))
            .map_err(|e| refuse("CATALOGUE_INVALID", e.to_string()))?,
    );
    next.assets
        .assets
        .retain(|a| !removed.contains(&a.id) || still_used.contains(&a.id));
    Ok(WritePlan {
        operation: Operation::Delete,
        content_id: id.to_owned(),
        content_name: name_of(&value, id),
        expected_revision,
        catalogue: validated(&next)?,
        states: next.states,
        staged: Vec::new(),
        warnings: Vec::new(),
    })
}

/// One definition as the Game Data Manager lists it, with its provenance and local state.
#[derive(Debug, Clone, Serialize)]
pub struct GameDataEntry {
    pub id: String,
    pub kind: ContentKind,
    pub name: String,
    /// PACKAGE, SEED or LOCAL (custom: created in the application or imported).
    pub origin: ContentOrigin,
    /// The document differs from the one its package or seed provides.
    pub locally_modified: bool,
    /// Its image links differ from the ones its package or seed provides.
    pub media_modified: bool,
    pub archived: bool,
    pub archived_at: Option<String>,
    pub modified_at: Option<String>,
    /// An original version exists and differs: `Restore original` is available.
    pub restorable: bool,
    /// Custom content: `Delete` may be offered (it is still refused when referenced).
    pub deletable: bool,
    pub portrait_id: Option<String>,
}

/// Every stored definition (archived ones included) with what the Game Data Manager shows about
/// it. Reads only; a document that does not parse is listed by its raw ID and name.
pub fn game_data_entries(
    stored: &StoredCatalogue,
    baseline: Option<&Value>,
    seed: Option<&ValidatedCatalogue>,
) -> Vec<GameDataEntry> {
    let (package, seeded) = original_documents(baseline, seed);
    let package_links: AssetManifest = baseline
        .and_then(|b| b.get("assets"))
        .and_then(|a| serde_json::from_value(a.clone()).ok())
        .unwrap_or_default();
    let seed_links = seed
        .map(|s| s.snapshot().assets.clone())
        .unwrap_or_default();
    let links = |manifest: &AssetManifest,
                 ids: &BTreeSet<String>|
     -> BTreeSet<(String, AssetRole, String)> {
        manifest
            .entity_assets
            .iter()
            .filter(|l| ids.contains(&l.entity_id.0))
            .map(|l| {
                (
                    l.entity_id.0.clone(),
                    l.role,
                    l.asset_id.as_str().to_owned(),
                )
            })
            .collect()
    };
    stored
        .documents
        .iter()
        .filter_map(|text| {
            let value: Value = serde_json::from_str(text).ok()?;
            let id = value.get("id")?.as_str()?.to_owned();
            let kind = match value.get("kind")?.as_str()? {
                "ninja_definition" => ContentKind::NinjaDefinition,
                "equipment_set_definition" => ContentKind::EquipmentSetDefinition,
                "accessory_set_definition" => ContentKind::AccessorySetDefinition,
                _ => return None,
            };
            let ids: BTreeSet<String> = definition_ids(stored, &id).into_iter().collect();
            let current = canonical_of(text);
            let (origin, original, manifest) = if let Some(doc) = package.get(&id) {
                (ContentOrigin::Package, Some(doc), Some(&package_links))
            } else if let Some(doc) = seeded.get(&id) {
                (ContentOrigin::Seed, Some(doc), Some(&seed_links))
            } else {
                (ContentOrigin::Local, None, None)
            };
            let locally_modified = original.is_some_and(|o| current.as_ref() != Some(o));
            let media_modified =
                manifest.is_some_and(|m| links(m, &ids) != links(&stored.assets, &ids));
            let state = stored.states.get(&id).cloned().unwrap_or_default();
            Some(GameDataEntry {
                name: name_of(&value, &id),
                portrait_id: stored
                    .assets
                    .entity_assets
                    .iter()
                    .find(|l| l.entity_id.0 == id && l.role == AssetRole::Portrait)
                    .map(|l| l.asset_id.as_str().to_owned()),
                restorable: origin != ContentOrigin::Local && (locally_modified || media_modified),
                deletable: origin == ContentOrigin::Local,
                origin,
                locally_modified,
                media_modified,
                archived: state.archived,
                archived_at: state.archived_at,
                modified_at: state.modified_at,
                kind,
                id,
            })
        })
        .collect()
}
