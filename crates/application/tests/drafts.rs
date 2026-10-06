//! Game Data Manager, second milestone: Drafts (Create, Edit, Duplicate, Import JSON) are made,
//! validated and previewed WITHOUT writing anything. The canonical round-trip is checked on every
//! real definition: opening a Draft and changing nothing is never a change.
use application::{
    catalogue::*,
    catalogue_audit::{MediaFiles, MediaProbe},
    content_issues,
    desktop::reference_catalogue,
    draft::*,
    issue::{Severity, ValidationIssue},
    user_data::{
        CollectionRepository, InMemoryUserData, SavedLoadoutRepository, SavedNinjaBuildRepository,
    },
};
use domain::*;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
/// The real package (185 definitions, its media manifest) as a store would hold it at revision 4.
fn package() -> StoredCatalogue {
    let package = root().join("data/intake/package");
    StoredCatalogue::from(
        &load_catalogue(&package, &package.join("catalogue.json"))
            .unwrap()
            .at_revision(4),
    )
}
fn seed() -> StoredCatalogue {
    StoredCatalogue::from(&reference_catalogue().unwrap().at_revision(1))
}
/// Every registered file present, with the first bytes of its declared type.
struct Declared(BTreeMap<String, Vec<u8>>);
impl Declared {
    fn of(stored: &StoredCatalogue) -> Self {
        Self(
            stored
                .assets
                .assets
                .iter()
                .map(|a| {
                    let header = match a.media_type.as_str() {
                        "image/png" => b"\x89PNG\r\n\x1a\n".to_vec(),
                        "image/gif" => b"GIF89a".to_vec(),
                        "image/webp" => b"RIFF\0\0\0\0WEBP".to_vec(),
                        _ => vec![0xFF, 0xD8, 0xFF, 0xE0],
                    };
                    (a.relative_path.as_str().to_owned(), header)
                })
                .collect(),
        )
    }
}
impl MediaFiles for Declared {
    fn probe(&self, path: &AssetRelativePath) -> MediaProbe {
        match self.0.get(path.as_str()) {
            Some(header) => MediaProbe::Found {
                root: 0,
                header: header.clone(),
            },
            None => MediaProbe::Missing,
        }
    }
    fn installed_files(&self) -> Option<Vec<String>> {
        None
    }
}
fn evaluate_on(stored: &StoredCatalogue, draft: &Draft) -> DraftEvaluation {
    evaluate_with(stored, draft, DraftImpact::default())
}
fn evaluate_with(stored: &StoredCatalogue, draft: &Draft, impact: DraftImpact) -> DraftEvaluation {
    let media = Declared::of(stored);
    let seed = reference_catalogue().unwrap().snapshot().clone();
    evaluate(
        draft,
        &DraftEnvironment {
            stored,
            baseline: None,
            seed: Some(&seed),
            media: &media,
            impact,
        },
    )
}
fn codes(evaluation: &DraftEvaluation, severity: Severity) -> BTreeSet<String> {
    evaluation
        .issues
        .iter()
        .filter(|i| i.severity == severity)
        .map(|i| i.code.clone())
        .collect()
}
fn issue<'e>(evaluation: &'e DraftEvaluation, code: &str) -> Vec<&'e ValidationIssue> {
    evaluation
        .issues
        .iter()
        .filter(|i| i.code == code)
        .collect()
}
/// A Draft whose document is the given JSON value (as a form or the JSON editor would write it).
fn with_document(draft: &Draft, value: &Value) -> Draft {
    Draft {
        document: serde_json::to_string_pretty(value).unwrap(),
        ..draft.clone()
    }
}
fn value_of(draft: &Draft) -> Value {
    serde_json::from_str(&draft.document).unwrap()
}
fn id_of(text: &str) -> String {
    serde_json::from_str::<Value>(text).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}
/// Every string value of a JSON document.
fn strings(value: &Value, out: &mut BTreeSet<String>) {
    match value {
        Value::String(s) => {
            out.insert(s.clone());
        }
        Value::Array(values) => values.iter().for_each(|v| strings(v, out)),
        Value::Object(fields) => fields.values().for_each(|v| strings(v, out)),
        _ => {}
    }
}
/// The effect IDs a document declares.
fn effect_ids(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(fields) => {
            if fields.contains_key("trigger") && fields.contains_key("actions") {
                out.push(fields["id"].as_str().unwrap().to_owned());
            }
            fields.values().for_each(|v| effect_ids(v, out));
        }
        Value::Array(values) => values.iter().for_each(|v| effect_ids(v, out)),
        _ => {}
    }
}

// ---- Canonical round-trip, on every real definition.

#[test]
fn opening_any_real_definition_and_changing_nothing_is_no_change() {
    let mut documents = package().documents;
    documents.extend(seed().documents);
    assert_eq!(documents.len(), 196);
    for text in &documents {
        let id = id_of(text);
        // The stored text itself.
        let same = compare_documents(text, text);
        assert!(same.no_changes && same.identical_text, "{id}");
        // Reformatted and with its fields in another order (what the JSON editor writes).
        let value: Value = serde_json::from_str(text).unwrap();
        let reformatted = serde_json::to_string_pretty(&value).unwrap();
        let compared = compare_documents(text, &reformatted);
        assert!(compared.canonical, "{id}");
        assert!(
            compared.no_changes && compared.entries.is_empty(),
            "{id}: {:?}",
            compared.entries
        );
        // The canonical form (with serde's empty defaults written out or omitted) is no change
        // either, and contains no null the schema refuses.
        let canonical = compared.after.clone().unwrap();
        let rewritten = serde_json::to_string(&canonical).unwrap();
        assert!(content_issues(&rewritten).is_ok(), "{id}");
        assert!(compare_documents(text, &rewritten).no_changes, "{id}");
    }
}

#[test]
fn nulls_and_empty_defaults_are_not_changes_but_values_are() {
    let stored = seed();
    let draft = edit_draft("ninja:natsu_dragneel", &stored).unwrap();
    let mut value = value_of(&draft);
    // Schema-accepted nulls and empty defaults: not a change.
    value["talent"]["effects"][0]["actions"][0]["cap_policy"] = Value::Null;
    value["talent"]["effects"][0]["target"]["include_self"] = json!(false);
    value["talent"]["effects"][0]["target"]["roles"] = json!([]);
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    assert_eq!(
        evaluation.status,
        DraftStatus::NoChanges,
        "{:?}",
        evaluation.issues
    );
    assert!(evaluation.change.no_changes && !evaluation.change.identical_text);
    // A value is.
    value["talent"]["effects"][0]["actions"][0]["value"] = json!(61);
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    assert!(!evaluation.change.no_changes);
    assert_eq!(
        evaluation.change.entries.len(),
        1,
        "{:?}",
        evaluation.change.entries
    );
    let entry = &evaluation.change.entries[0];
    assert_eq!(entry.path, "/talent/effects/0/actions/0/value");
    assert_eq!(entry.change, DiffChange::Changed);
    assert_eq!(entry.before, Some(json!(60.0)));
    assert_eq!(entry.after, Some(json!(61.0)));
}

// ---- Create.

#[test]
fn a_new_draft_of_each_kind_has_a_free_custom_id_and_validates() {
    let stored = package();
    for kind in [
        ContentKind::NinjaDefinition,
        ContentKind::EquipmentSetDefinition,
        ContentKind::AccessorySetDefinition,
    ] {
        let draft = new_draft(kind.clone(), &stored);
        assert_eq!(draft.mode, DraftMode::Create);
        assert_eq!(draft.base_revision, 4);
        assert_eq!(draft.target_id, None);
        let (prefix, piece_prefix) = id_prefixes(&kind);
        let value = value_of(&draft);
        let id = value["id"].as_str().unwrap();
        assert!(id.starts_with(&format!("{prefix}custom:")), "{id}");
        assert!(
            content_issues(&draft.document).is_ok(),
            "{:?}",
            content_issues(&draft.document).err()
        );
        if let Some(piece_prefix) = piece_prefix {
            let pieces = value["pieces"].as_array().unwrap();
            assert_eq!(pieces.len(), 8);
            assert!(pieces.iter().all(|p| {
                p["id"]
                    .as_str()
                    .unwrap()
                    .starts_with(&format!("{piece_prefix}custom:"))
            }));
        }
        let evaluation = evaluate_on(&stored, &draft);
        assert!(
            codes(&evaluation, Severity::Error).is_empty(),
            "{kind:?}: {:?}",
            evaluation.issues
        );
        assert!(!codes(&evaluation, Severity::Warning).contains("DRAFT_ID_NOT_CUSTOM"));
        assert_eq!(evaluation.change.mode, DraftMode::Create);
        assert!(evaluation.change.entries.is_empty() && evaluation.change.after.is_some());
        // Its images are pending: not linked (asset staging is a later milestone).
        assert!(!evaluation.media.is_empty());
        assert!(
            evaluation
                .media
                .iter()
                .all(|m| m.state == MediaState::NotLinked)
        );
        assert!(evaluation.preview.is_some(), "{kind:?}");
    }
    // A second proposal never reuses a taken ID.
    let first = new_draft(ContentKind::NinjaDefinition, &stored);
    let mut taken = stored.clone();
    taken.documents.push(first.document.clone());
    let second = new_draft(ContentKind::NinjaDefinition, &taken);
    assert_ne!(id_of(&first.document), id_of(&second.document));
}

// ---- Edit.

#[test]
fn an_edit_starts_from_the_stored_text_verbatim_and_is_no_change() {
    let stored = package();
    for id in [
        "ninja:kamado_nezuko",
        "equipment_set:amegakure",
        "accessory_set:amegakure",
    ] {
        let draft = edit_draft(id, &stored).unwrap();
        assert_eq!(draft.mode, DraftMode::Edit);
        assert_eq!(draft.target_id.as_deref(), Some(id));
        assert_eq!(draft.base_revision, 4);
        assert!(stored.documents.contains(&draft.document));
        let evaluation = evaluate_on(&stored, &draft);
        assert_eq!(
            evaluation.status,
            DraftStatus::NoChanges,
            "{id}: {:?}",
            evaluation.issues
        );
        assert!(evaluation.change.identical_text);
        assert!(evaluation.change.entries.is_empty());
        assert!(evaluation.preview.is_some());
    }
    assert!(edit_draft("ninja:nobody", &stored).is_err());
}

#[test]
fn an_edit_keeps_every_field_it_does_not_touch() {
    let stored = package();
    let draft = edit_draft("accessory_set:amegakure", &stored).unwrap();
    let mut value = value_of(&draft);
    value["name"] = json!("Amegakure Renamed");
    let edited = with_document(&draft, &value);
    let evaluation = evaluate_on(&stored, &edited);
    assert_eq!(
        evaluation.change.entries.len(),
        1,
        "{:?}",
        evaluation.change.entries
    );
    assert_eq!(evaluation.change.entries[0].path, "/name");
    // Unknown fields (`official_name`, evidence JSON inside a bonus) are still there, unchanged.
    let after = value_of(&edited);
    let before = value_of(&draft);
    assert_eq!(after["official_name"], before["official_name"]);
    assert_eq!(
        after["pair_bonuses"][0]["documented_mechanics_json"],
        before["pair_bonuses"][0]["documented_mechanics_json"]
    );
    assert!(after["pair_bonuses"][0]["documented_mechanics_json"].is_string());
    // The preview is the Draft, not the stored definition.
    let preview = evaluation.preview.unwrap();
    assert_eq!(preview.name, "Amegakure Renamed");
    // Nothing was written: the store still has the old text.
    assert!(stored.documents.contains(&draft.document));
}

#[test]
fn complex_effects_survive_an_edit_of_a_simple_one() {
    let stored = seed();
    // Nezuko has DEAL_DAMAGE, APPLY_STATUS and awakening operations next to static effects.
    let draft = edit_draft("ninja:kamado_nezuko", &stored).unwrap();
    let before = value_of(&draft);
    let mut value = before.clone();
    let (path, old) = first_modify_stat(&value).unwrap();
    *value.pointer_mut(&path).unwrap() = json!(old + 1.0);
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    assert_eq!(
        evaluation.change.entries.len(),
        1,
        "{:?}",
        evaluation.change.entries
    );
    assert_eq!(evaluation.change.entries[0].path, path);
    assert_eq!(value["skills"], before["skills"]);
    assert_eq!(value["talent_awakenings"], before["talent_awakenings"]);
    assert!(
        codes(&evaluation, Severity::Error).is_empty(),
        "{:?}",
        evaluation.issues
    );
}
fn first_modify_stat(value: &Value) -> Option<(String, f64)> {
    let effects = value["talent"]["effects"].as_array()?;
    for (e, effect) in effects.iter().enumerate() {
        for (a, action) in effect["actions"].as_array()?.iter().enumerate() {
            if action["type"] == "MODIFY_STAT" {
                return Some((
                    format!("/talent/effects/{e}/actions/{a}/value"),
                    action["value"].as_f64()?,
                ));
            }
        }
    }
    None
}

#[test]
fn identities_and_stages_of_an_existing_definition_are_immutable() {
    let stored = seed();
    // Content ID.
    let draft = edit_draft("ninja:natsu_dragneel", &stored).unwrap();
    let mut value = value_of(&draft);
    value["id"] = json!("ninja:natsu_renamed");
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    assert_eq!(evaluation.status, DraftStatus::Invalid);
    assert_eq!(issue(&evaluation, "DRAFT_ID_IMMUTABLE").len(), 1);
    // Awakening stage removed.
    let mut value = value_of(&draft);
    value["talent_awakenings"].as_array_mut().unwrap().pop();
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    assert!(
        issue(&evaluation, "DRAFT_STAGE_IMMUTABLE")
            .iter()
            .any(|i| i.message.contains("AW2")),
        "{:?}",
        evaluation.issues
    );
    // A piece renamed, a piece moved to another slot.
    let draft = edit_draft("equipment_set:izanami", &stored).unwrap();
    let mut value = value_of(&draft);
    value["pieces"][0]["id"] = json!("equipment_piece:izanami_other");
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    assert_eq!(issue(&evaluation, "DRAFT_PIECE_ID_IMMUTABLE").len(), 1);
    let mut value = value_of(&draft);
    let armor = value["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .position(|p| p["slot"] == "ARMOR")
        .unwrap();
    value["pieces"][armor]["slot"] = json!("BELT");
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    assert_eq!(issue(&evaluation, "DRAFT_PIECE_SLOT_IMMUTABLE").len(), 1);
    assert_eq!(evaluation.status, DraftStatus::Invalid);
}

// ---- Duplicate.

#[test]
fn duplicating_any_real_definition_gives_new_identities_and_keeps_everything_else() {
    let stored = package();
    let mut taken = BTreeSet::new();
    for text in &stored.documents {
        let value: Value = serde_json::from_str(text).unwrap();
        let mut effects = Vec::new();
        effect_ids(&value, &mut effects);
        taken.extend(effects);
        taken.insert(value["id"].as_str().unwrap().to_owned());
        for piece in value["pieces"].as_array().into_iter().flatten() {
            taken.insert(piece["id"].as_str().unwrap().to_owned());
        }
        for skill in value["skills"].as_array().into_iter().flatten() {
            taken.insert(skill["id"].as_str().unwrap().to_owned());
        }
        if let Some(attack) = value["normal_attack"]["id"].as_str() {
            taken.insert(attack.to_owned());
        }
    }
    for text in &stored.documents {
        let source: Value = serde_json::from_str(text).unwrap();
        let id = source["id"].as_str().unwrap();
        let draft = duplicate_draft(id, &stored).unwrap();
        assert_eq!(draft.mode, DraftMode::Duplicate);
        assert_eq!(draft.target_id.as_deref(), Some(id));
        let copy = value_of(&draft);
        assert!(content_issues(&draft.document).is_ok(), "{id}");
        let new_id = copy["id"].as_str().unwrap();
        assert!(
            new_id.contains(":custom:") && !taken.contains(new_id),
            "{new_id}"
        );
        assert_eq!(
            copy["name"].as_str().unwrap(),
            format!("{} (Copy)", source["name"].as_str().unwrap())
        );
        // New piece, skill and effect IDs, none of them used anywhere.
        let mut new_ids = vec![new_id.to_owned()];
        for piece in copy["pieces"].as_array().into_iter().flatten() {
            new_ids.push(piece["id"].as_str().unwrap().to_owned());
        }
        for skill in copy["skills"].as_array().into_iter().flatten() {
            new_ids.push(skill["id"].as_str().unwrap().to_owned());
        }
        let mut effects = Vec::new();
        effect_ids(&copy, &mut effects);
        let distinct: BTreeSet<_> = effects.iter().cloned().collect();
        for new in new_ids.iter().chain(&distinct) {
            assert!(!taken.contains(new), "{id}: {new} reused");
        }
        // The same structure: as many effects (an effect repeated across stage variants stays
        // one effect), and every value other than identities and the name is the source's.
        let mut source_effects = Vec::new();
        effect_ids(&source, &mut source_effects);
        assert_eq!(effects.len(), source_effects.len(), "{id}");
        let distinct_source: BTreeSet<_> = source_effects.iter().collect();
        assert_eq!(distinct.len(), distinct_source.len(), "{id}");
        let (mut before, mut after) = (BTreeSet::new(), BTreeSet::new());
        strings(&source, &mut before);
        strings(&copy, &mut after);
        let removed: Vec<_> = before.difference(&after).collect();
        for gone in removed {
            assert!(
                gone == id || taken.contains(gone) || gone == source["name"].as_str().unwrap(),
                "{id}: lost {gone:?}"
            );
        }
    }
}

#[test]
fn a_duplicate_validates_in_context_and_shows_its_images_as_pending() {
    let stored = package();
    let draft = duplicate_draft("equipment_set:amegakure", &stored).unwrap();
    let evaluation = evaluate_on(&stored, &draft);
    assert!(
        codes(&evaluation, Severity::Error).is_empty(),
        "{:?}",
        evaluation.issues
    );
    for code in [
        "DRAFT_INTERNAL_ID_IN_USE",
        "DRAFT_ID_NOT_CUSTOM",
        "ENTITY_ID_DUPLICATE",
    ] {
        assert!(issue(&evaluation, code).is_empty(), "{code}");
    }
    assert_eq!(issue(&evaluation, "PIECE_IMAGE_MISSING").len(), 8);
    assert!(
        evaluation
            .media
            .iter()
            .all(|m| m.state == MediaState::NotLinked)
    );
    assert_eq!(evaluation.change.mode, DraftMode::Duplicate);
    assert!(evaluation.change.before.is_some());
    assert!(evaluation.preview.is_some());
    // The source keeps its images.
    let source = evaluate_on(
        &stored,
        &edit_draft("equipment_set:amegakure", &stored).unwrap(),
    );
    assert!(source.media.iter().all(|m| m.state == MediaState::Present));
    assert_eq!(source.media.len(), 8);
}

// ---- Import JSON.

/// A canonical Ninja document, as an AI would produce it: a real one under a new custom ID.
fn ai_ninja(stored: &StoredCatalogue) -> String {
    let text = stored
        .documents
        .iter()
        .find(|d| id_of(d) == "ninja:kamado_nezuko")
        .unwrap();
    let mut value: Value = serde_json::from_str(text).unwrap();
    value["id"] = json!("ninja:custom:ai_nezuko");
    value["name"] = json!("AI Nezuko");
    serde_json::to_string_pretty(&value).unwrap()
}

#[test]
fn a_canonical_document_imports_as_a_create_draft() {
    let stored = package();
    let text = ai_ninja(&stored);
    let draft = import_draft(&text, Some("nezuko.json".into()), false, &stored).unwrap();
    assert_eq!(draft.kind, ContentKind::NinjaDefinition);
    assert_eq!(draft.mode, DraftMode::Create);
    assert_eq!(draft.origin, DraftOrigin::ImportJson);
    assert_eq!(draft.origin_label.as_deref(), Some("nezuko.json"));
    assert_eq!(draft.document, text, "kept verbatim");
    assert_eq!(draft.base_revision, 4);
    let evaluation = evaluate_on(&stored, &draft);
    assert!(
        codes(&evaluation, Severity::Error).is_empty(),
        "{:?}",
        evaluation.issues
    );
    // The copied skills keep the original's IDs: reported, not silently accepted.
    assert!(!issue(&evaluation, "DRAFT_INTERNAL_ID_IN_USE").is_empty());
    assert!(!issue(&evaluation, "NINJA_PORTRAIT_MISSING").is_empty());
    assert_eq!(evaluation.preview.as_ref().unwrap().name, "AI Nezuko");
    assert_eq!(evaluation.status, DraftStatus::HasWarnings);
}

#[test]
fn the_envelope_is_accepted_and_its_unsupported_parts_are_reported() {
    let stored = package();
    let entry = ai_ninja(&stored);
    let text = format!(
        "{{\"format\": \"unlimited-ninja/entry\", \"version\": \"1\", \"kind\": \"ninja_definition\", \"entry\": {entry}, \"assets\": [{{\"role\": \"PORTRAIT\"}}], \"registry_additions\": [{{\"id\": \"stat:new\"}}]}}"
    );
    let draft = import_draft(&text, None, false, &stored).unwrap();
    assert_eq!(draft.origin, DraftOrigin::ImportEnvelope);
    assert_eq!(draft.document, entry, "the entry's own text");
    let found: BTreeSet<_> = draft
        .import_issues
        .iter()
        .map(|i| i.code.as_str())
        .collect();
    assert!(found.contains("IMPORT_ASSETS_NOT_SUPPORTED"));
    assert!(found.contains("IMPORT_REGISTRY_ADDITIONS_NOT_SUPPORTED"));
    // The registry is not touched: the evaluation still knows only the registry's stats.
    let evaluation = evaluate_on(&stored, &draft);
    assert!(
        codes(&evaluation, Severity::Warning).contains("IMPORT_REGISTRY_ADDITIONS_NOT_SUPPORTED")
    );
    for (text, code) in [
        (
            "{\"format\": \"other\", \"version\": \"1\", \"entry\": {}}",
            "IMPORT_FORMAT_UNKNOWN",
        ),
        (
            "{\"format\": \"unlimited-ninja/entry\", \"version\": \"9\", \"entry\": {}}",
            "IMPORT_VERSION_UNSUPPORTED",
        ),
        (
            "{\"format\": \"unlimited-ninja/entry\", \"version\": \"1\"}",
            "IMPORT_ENTRY_MISSING",
        ),
        (
            "{\"format\": \"unlimited-ninja/entry\", \"version\": \"1\", \"kind\": \"accessory_set_definition\", \"entry\": {\"kind\": \"ninja_definition\"}}",
            "IMPORT_KIND_MISMATCH",
        ),
    ] {
        let refused = import_draft(text, None, false, &stored).unwrap_err();
        assert_eq!(refused[0].code, code);
    }
}

#[test]
fn invalid_imports_are_refused_or_become_invalid_drafts() {
    let stored = seed();
    for (text, code) in [
        ("{\"kind\": \"ninja_definition\", ", "IMPORT_JSON_INVALID"),
        ("[1, 2]", "IMPORT_NOT_A_DOCUMENT"),
        (
            "{\"kind\": \"weapon\", \"id\": \"x\"}",
            "IMPORT_KIND_UNKNOWN",
        ),
        ("{\"id\": \"x\"}", "IMPORT_KIND_UNKNOWN"),
    ] {
        let refused = import_draft(text, None, false, &stored).unwrap_err();
        assert_eq!(refused.len(), 1);
        assert_eq!(refused[0].code, code, "{text}");
        assert_eq!(refused[0].severity, Severity::Error);
    }
    // Valid JSON of a known kind that the schema refuses: a Draft to fix, marked Invalid.
    let draft = import_draft(
        "{\"schema_version\": \"0.3\", \"kind\": \"ninja_definition\", \"id\": \"ninja:custom:x\", \"name\": \"X\", \"role\": \"HEALER\", \"talent\": {\"name\": \"T\", \"effects\": []}, \"skills\": []}",
        None,
        false,
        &stored,
    )
    .unwrap();
    let evaluation = evaluate_on(&stored, &draft);
    assert_eq!(evaluation.status, DraftStatus::Invalid);
    let schema = issue(&evaluation, "CONTENT_SCHEMA");
    assert!(
        schema.iter().any(|i| i.path.as_deref() == Some("/role")),
        "{schema:?}"
    );
    assert!(evaluation.preview.is_none());
}

#[test]
fn importing_an_existing_id_is_a_collision_unless_imported_as_its_edit() {
    let stored = seed();
    let text = stored
        .documents
        .iter()
        .find(|d| id_of(d) == "ninja:natsu_dragneel")
        .unwrap()
        .clone();
    let draft = import_draft(&text, None, false, &stored).unwrap();
    assert_eq!(draft.mode, DraftMode::Create);
    assert!(
        draft
            .import_issues
            .iter()
            .any(|i| i.code == "IMPORT_ID_EXISTS")
    );
    let evaluation = evaluate_on(&stored, &draft);
    assert_eq!(evaluation.status, DraftStatus::Invalid);
    assert_eq!(issue(&evaluation, "DRAFT_ID_IN_USE").len(), 1);
    // As an edit of that definition: nothing changes.
    let draft = import_draft(&text, None, true, &stored).unwrap();
    assert_eq!(draft.mode, DraftMode::Edit);
    assert_eq!(draft.target_id.as_deref(), Some("ninja:natsu_dragneel"));
    assert_eq!(evaluate_on(&stored, &draft).status, DraftStatus::NoChanges);
}

// ---- Validation in context.

#[test]
fn the_catalogue_context_finds_unknown_references_vocabulary_and_set_invariants() {
    let stored = seed();
    let draft = duplicate_draft("ninja:natsu_dragneel", &stored).unwrap();
    let mut value = value_of(&draft);
    value["talent"]["effects"][0]["actions"][0]["stat_id"] = json!("stat:not_a_stat");
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    assert_eq!(evaluation.status, DraftStatus::Invalid);
    assert_eq!(issue(&evaluation, "CONTENT_REFERENCE_INVALID").len(), 1);
    let mut value = value_of(&draft);
    value["talent"]["effects"][0]["trigger"] = json!("ON_SKILLL");
    value["talent"]["effects"][0]["target"]["character_ids"] = json!(["ninja:nobody"]);
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    let warnings = codes(&evaluation, Severity::Warning);
    assert!(warnings.contains("EFFECT_TRIGGER_UNKNOWN"), "{warnings:?}");
    assert!(
        warnings.contains("TARGET_CHARACTER_UNKNOWN"),
        "{warnings:?}"
    );
    assert_eq!(evaluation.status, DraftStatus::HasWarnings);
    // Equipment: two weapons of one kind.
    let draft = duplicate_draft("equipment_set:izanami", &stored).unwrap();
    let mut value = value_of(&draft);
    let pieces = value["pieces"].as_array_mut().unwrap();
    let weapons: Vec<usize> = (0..pieces.len())
        .filter(|&i| pieces[i]["slot"] == "WEAPON")
        .collect();
    pieces[weapons[1]]["weapon_kind"] = pieces[weapons[0]]["weapon_kind"].clone();
    let evaluation = evaluate_on(&stored, &with_document(&draft, &value));
    assert!(
        !issue(&evaluation, "EQUIPMENT_WEAPON_KIND_INVALID").is_empty(),
        "{:?}",
        evaluation.issues
    );
    // Only the Draft's own findings: nothing about other definitions.
    assert!(
        evaluation
            .issues
            .iter()
            .all(|i| i.content_id.as_deref() == evaluation.content_id.as_deref())
    );
}

#[test]
fn a_piece_id_taken_by_another_set_is_an_error() {
    let stored = seed();
    let draft = duplicate_draft("equipment_set:izanami", &stored).unwrap();
    // The first piece (and every variant entry of it) takes another set's piece ID.
    let piece = value_of(&draft)["pieces"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let taken = Draft {
        document: draft
            .document
            .replace(&format!("\"{piece}\""), "\"equipment_piece:izanami_kunai\""),
        ..draft
    };
    let evaluation = evaluate_on(&stored, &taken);
    assert_eq!(evaluation.status, DraftStatus::Invalid);
    assert_eq!(
        issue(&evaluation, "ENTITY_ID_DUPLICATE").len(),
        1,
        "{:?}",
        evaluation.issues
    );
}

// ---- Revision.

#[test]
fn a_draft_made_on_an_older_revision_is_stale_until_rebased() {
    let stored = seed();
    let draft = edit_draft("ninja:natsu_dragneel", &stored).unwrap();
    let mut value = value_of(&draft);
    value["rating"] = json!("UR");
    let draft = with_document(&draft, &value);
    assert_eq!(evaluate_on(&stored, &draft).status, DraftStatus::Ready);
    let mut moved = stored.clone();
    moved.revision = 2;
    let evaluation = evaluate_on(&moved, &draft);
    assert!(evaluation.stale);
    assert_eq!(evaluation.status, DraftStatus::StaleRevision);
    assert_eq!(
        (evaluation.base_revision, evaluation.current_revision),
        (1, 2)
    );
    let rebased = rebase_draft(draft.clone(), &moved);
    assert_eq!(rebased.base_revision, 2);
    assert_eq!(rebased.document, draft.document, "the document is kept");
    assert_eq!(evaluate_on(&moved, &rebased).status, DraftStatus::Ready);
    // Errors still come first.
    let mut broken = value.clone();
    broken["role"] = json!("NOPE");
    let evaluation = evaluate_on(&moved, &with_document(&draft, &broken));
    assert_eq!(evaluation.status, DraftStatus::Invalid);
    assert!(evaluation.stale);
}

#[test]
fn a_draft_whose_json_is_broken_is_invalid_with_a_syntax_error() {
    let stored = seed();
    let mut draft = edit_draft("ninja:natsu_dragneel", &stored).unwrap();
    draft.document.truncate(draft.document.len() / 2);
    let evaluation = evaluate_on(&stored, &draft);
    assert_eq!(evaluation.status, DraftStatus::Invalid);
    assert_eq!(issue(&evaluation, "DRAFT_JSON_INVALID").len(), 1);
    assert!(evaluation.preview.is_none());
}

// ---- Impact.

#[test]
fn an_edit_reports_what_already_refers_to_the_definition() {
    let stored = seed();
    let mut user = InMemoryUserData::default();
    let loadout: ManualEquipmentLoadout = serde_json::from_value(json!({
        "weapon": {"set_id": "equipment_set:izanami", "piece_id": "equipment_piece:izanami_kunai", "stage": "BASE"}
    }))
    .unwrap();
    SavedLoadoutRepository::<ManualEquipmentLoadout>::create(&mut user, "Izanami", &loadout, "t0")
        .unwrap();
    let other: ManualEquipmentLoadout = serde_json::from_value(json!({
        "weapon": {"set_id": "equipment_set:yin_yang", "piece_id": "equipment_piece:yin_yang_kunai", "stage": "BASE"}
    }))
    .unwrap();
    SavedLoadoutRepository::<ManualEquipmentLoadout>::create(&mut user, "Other", &other, "t0")
        .unwrap();
    let build: ManualNinjaBuild = serde_json::from_value(json!({
        "profile": {"character_id": "ninja:natsu_dragneel", "nature": "FIRE", "awakening_stage": "BASE"},
        "equipment": {"weapon": {"set_id": "equipment_set:izanami", "piece_id": "equipment_piece:izanami_kunai", "stage": "BASE"}}
    }))
    .unwrap();
    user.create_build("Natsu", &build, "t0").unwrap();
    let collection = user
        .create_collection(CollectionDomain::Equipment, "Sets", "t0")
        .unwrap();
    user.put_member(
        collection.id,
        &CollectionMember {
            content_id: ContentId("equipment_set:izanami".into()),
            stage_policy: Some(StagePolicy::AllRegisteredStages),
        },
        "t0",
    )
    .unwrap();
    let draft = edit_draft("equipment_set:izanami", &stored).unwrap();
    let ids = reference_ids(&draft, &stored);
    assert!(ids.contains(&"equipment_set:izanami".to_owned()));
    assert!(ids.contains(&"equipment_piece:izanami_kunai".to_owned()));
    let impact = user_data_references(&user, &ids).unwrap();
    assert!(impact.user_data_checked);
    assert_eq!(impact.saved_equipment_loadouts.len(), 1);
    assert_eq!(impact.saved_equipment_loadouts[0].name, "Izanami");
    assert_eq!(impact.saved_ninja_builds.len(), 1);
    assert_eq!(impact.collections.len(), 1);
    assert!(impact.formations.is_empty() && impact.saved_accessory_loadouts.is_empty());
    let evaluation = evaluate_with(&stored, &draft, impact);
    assert_eq!(evaluation.impact.collections.len(), 1);
    // A new definition has nothing referring to it yet.
    let copy = duplicate_draft("equipment_set:izanami", &stored).unwrap();
    assert!(reference_ids(&copy, &stored).is_empty());
    // Other definitions that target a Ninja are listed too.
    let mut targeted = stored.clone();
    let mut nezuko: Value = serde_json::from_str(
        targeted
            .documents
            .iter()
            .find(|d| id_of(d) == "ninja:kamado_nezuko")
            .unwrap(),
    )
    .unwrap();
    nezuko["talent"]["effects"][0]["target"]["character_ids"] = json!(["ninja:natsu_dragneel"]);
    let position = targeted
        .documents
        .iter()
        .position(|d| id_of(d) == "ninja:kamado_nezuko")
        .unwrap();
    targeted.documents[position] = nezuko.to_string();
    let draft = edit_draft("ninja:natsu_dragneel", &targeted).unwrap();
    let impact = DraftImpact {
        ids: reference_ids(&draft, &targeted),
        ..Default::default()
    };
    let evaluation = evaluate_with(&targeted, &draft, impact);
    assert_eq!(evaluation.impact.definitions.len(), 1);
    assert_eq!(evaluation.impact.definitions[0].id, "ninja:kamado_nezuko");
}

// ---- Vocabulary.

#[test]
fn the_form_vocabulary_comes_from_the_registry_and_the_reviewed_lists() {
    let stored = package();
    let vocabulary = draft_vocabulary(&stored).unwrap();
    assert!(
        vocabulary
            .stats
            .iter()
            .any(|s| s.id == "stat:physical_attack")
    );
    assert!(
        vocabulary
            .immunity_mechanics
            .iter()
            .any(|m| m.id == "mechanic:seal")
    );
    assert_eq!(vocabulary.accessory_pairs.len(), 4);
    assert_eq!(vocabulary.sides, ["SELF", "ALLY", "ENEMY"]);
    assert!(
        vocabulary
            .operations
            .contains(&"REDUCE_PERCENT_POINTS".to_owned())
    );
    assert!(
        vocabulary
            .character_groups
            .contains(&"group:ninja:naruto".to_owned())
            || !vocabulary.character_groups.is_empty()
    );
}
