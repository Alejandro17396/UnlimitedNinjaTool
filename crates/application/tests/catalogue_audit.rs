//! The read-only Audit (Game Data Manager): the reference seed and the real package audit without
//! errors, every representative mistake is reported with its code, entity and path, and nothing
//! the Audit reports as a Warning or Info stops a catalogue that `ValidatedCatalogue` accepts.
use application::{
    catalogue::*,
    catalogue_audit::*,
    desktop::reference_catalogue,
    issue::{IssueScope, Severity, ValidationIssue},
    user_data::{CollectionRepository, InMemoryUserData, SavedLoadoutRepository},
};
use domain::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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
fn seed() -> StoredCatalogue {
    StoredCatalogue::from(&reference_catalogue().unwrap())
}
fn seed_snapshot() -> CatalogueSnapshot {
    reference_catalogue().unwrap().snapshot().clone()
}
fn run(stored: &StoredCatalogue, media: &dyn MediaFiles) -> AuditReport {
    let seed = seed_snapshot();
    audit(&AuditInput {
        stored,
        baseline: None,
        seed: Some(&seed),
        media,
        user_data: &UserDataAudit::NotChecked,
    })
}
fn codes(report: &AuditReport, severity: Severity) -> BTreeMap<String, usize> {
    report
        .findings
        .iter()
        .filter(|f| f.severity == severity)
        .fold(BTreeMap::new(), |mut map, f| {
            *map.entry(f.code.clone()).or_default() += 1;
            map
        })
}
fn find<'r>(report: &'r AuditReport, code: &str) -> Vec<&'r ValidationIssue> {
    report.findings.iter().filter(|f| f.code == code).collect()
}
/// The seed with one document changed through its JSON.
fn with_document(id: &str, change: impl FnOnce(&mut Value)) -> StoredCatalogue {
    let mut stored = seed();
    let document = stored
        .documents
        .iter_mut()
        .find(|d| serde_json::from_str::<Value>(d).unwrap()["id"] == id)
        .unwrap();
    let mut value: Value = serde_json::from_str(document).unwrap();
    change(&mut value);
    *document = value.to_string();
    stored
}
fn first_effect_path(value: &Value) -> String {
    // Natsu's talent effects are the first effects of the document.
    assert!(value["talent"]["effects"][0]["trigger"].is_string());
    "/talent/effects/0".into()
}

#[test]
fn the_reference_seed_audits_without_errors() {
    let stored = seed();
    let report = run(&stored, &Declared::of(&stored));
    let errors = codes(&report, Severity::Error);
    assert!(errors.is_empty(), "{errors:?}");
    assert!(report.catalogue.valid);
    assert_eq!(
        (
            report.catalogue.ninjas,
            report.catalogue.equipment_sets,
            report.catalogue.accessory_sets
        ),
        (4, 3, 4)
    );
    assert_eq!(
        report.catalogue.identity,
        "unlimited-ninja-reference@0.6.0+r0"
    );
    // Its vocabulary is the known one.
    let warnings = codes(&report, Severity::Warning);
    for code in [
        "EFFECT_TRIGGER_UNKNOWN",
        "EFFECT_TIMING_UNKNOWN",
        "CONDITION_TYPE_UNKNOWN",
        "IMMUNITY_MECHANIC_UNKNOWN",
        "STACKING_RULE_UNKNOWN",
        "ID_CONVENTION",
        "EFFECT_ID_DUPLICATE",
        "NINJA_PORTRAIT_MISSING",
        "PIECE_IMAGE_MISSING",
    ] {
        assert!(!warnings.contains_key(code), "{code}: {warnings:?}");
    }
    let info = codes(&report, Severity::Info);
    for code in [
        "CATALOGUE_SUMMARY",
        "CALCULATION_COVERAGE",
        "PROVENANCE_SUMMARY",
    ] {
        assert_eq!(info.get(code), Some(&1), "{code}");
    }
    // Everything comes from the seed, unmodified.
    assert!(!info.contains_key("CONTENT_LOCALLY_MODIFIED"));
    assert!(!info.contains_key("CONTENT_LOCAL_ONLY"));
    // The summary counts exactly the findings.
    assert_eq!(
        report.summary.errors + report.summary.warnings + report.summary.info,
        report.findings.len()
    );
    // Most severe first.
    assert!(
        report
            .findings
            .windows(2)
            .all(|w| w[0].severity <= w[1].severity)
    );
}

/// The whole real package (185 definitions): no errors, and the closed vocabulary covers it.
#[test]
fn the_real_package_audits_without_errors_and_within_the_known_vocabulary() {
    let package = root().join("data/intake/package");
    let catalogue = load_catalogue(&package, &package.join("catalogue.json")).unwrap();
    let stored = StoredCatalogue::from(&catalogue);
    let report = run(&stored, &Declared::of(&stored));
    let errors: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| format!("{} {:?} {:?} {}", f.code, f.entity_id, f.path, f.message))
        .collect();
    assert!(errors.is_empty(), "{errors:#?}");
    let warnings = codes(&report, Severity::Warning);
    println!("package warnings: {warnings:?}");
    println!("package info: {:?}", codes(&report, Severity::Info));
    for code in [
        "EFFECT_TRIGGER_UNKNOWN",
        "EFFECT_TIMING_UNKNOWN",
        "CONDITION_TYPE_UNKNOWN",
        "IMMUNITY_MECHANIC_UNKNOWN",
        "STACKING_RULE_UNKNOWN",
        "ID_CONVENTION",
        "EFFECT_ID_DUPLICATE",
        "NINJA_PORTRAIT_MISSING",
        "PIECE_IMAGE_MISSING",
    ] {
        assert!(!warnings.contains_key(code), "{code}: {warnings:?}");
    }
    // Real dangling selectors of the package are reported (never as errors).
    assert!(
        find(&report, "TARGET_GROUP_UNKNOWN")
            .iter()
            .any(|f| f.message.contains("group:ninja:naruto"))
    );
    // Jigen targets the Hashirama-Madara group, which the package declares: no dangling reference.
    assert!(find(&report, "TARGET_CHARACTER_UNKNOWN").is_empty());
    assert!(
        find(&report, "TARGET_GROUP_UNKNOWN")
            .iter()
            .all(|f| !f.message.contains("hashirama_madara"))
    );
    let pending = find(&report, "EDITORIAL_NOTES_PENDING");
    assert!(!pending.is_empty());
    // Within the Warnings, the repeated editorial notes come after every other warning.
    let warnings: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.severity == Severity::Warning)
        .collect();
    let first_note = warnings
        .iter()
        .position(|f| f.code == "EDITORIAL_NOTES_PENDING")
        .unwrap();
    assert!(
        warnings[first_note..]
            .iter()
            .all(|f| f.code == "EDITORIAL_NOTES_PENDING")
    );
    assert!(first_note > 0, "the dangling selectors are listed first");
    // Each finding quotes the pending notes themselves: one detail per note, with its location,
    // its note text and its recorded fields, exactly as stored.
    for finding in &pending {
        let count: usize = finding.message.split(' ').next().unwrap().parse().unwrap();
        assert_eq!(finding.details.len(), count, "{:?}", finding.entity_id);
        let document: Value = serde_json::from_str(
            stored
                .documents
                .iter()
                .find(|d| d.contains(&format!("\"{}\"", finding.entity_id.as_deref().unwrap())))
                .unwrap(),
        )
        .unwrap();
        for detail in &finding.details {
            let at = detail.lines().next().unwrap();
            let note = document.pointer(at).unwrap();
            let text = note["note"].as_str().unwrap();
            assert!(detail.contains(text), "{detail}");
            assert!(
                text.to_lowercase().contains("pending")
                    || detail.to_lowercase().contains("pending")
            );
            assert!(detail.contains(&format!("field: {}", note["field"].as_str().unwrap())));
        }
        // And each note itself, untouched, with its pointer (what the UI shows field by field).
        assert_eq!(finding.records.len(), count);
        assert_eq!(
            finding.path.as_deref(),
            Some(finding.records[0].path.as_str())
        );
        for record in &finding.records {
            assert_eq!(document.pointer(&record.path), Some(&record.value));
        }
    }
}

#[test]
fn an_invalid_catalogue_is_reported_item_by_item_with_the_store_verdict() {
    // A schema error, a duplicate definition and an unknown stat at once.
    let mut stored = with_document("ninja:natsu_dragneel", |v| v["role"] = json!("INVALID"));
    let izanami = stored
        .documents
        .iter()
        .find(|d| d.contains("\"equipment_set:izanami\""))
        .unwrap()
        .clone();
    stored.documents.push(izanami);
    let mut shodai: Value = serde_json::from_str(
        stored
            .documents
            .iter()
            .find(|d| d.contains("\"ninja:shodai_hokage\""))
            .unwrap(),
    )
    .unwrap();
    let report = run(&stored, &Declared::of(&stored));
    assert!(!report.catalogue.valid);
    let whole = find(&report, "CATALOGUE_INVALID");
    assert_eq!(whole.len(), 1);
    // The verdict is exactly what the store's validator says.
    let verdict = stored.validate().unwrap_err().to_string();
    assert!(whole[0].message.ends_with(&verdict), "{}", whole[0].message);
    let schema = find(&report, "CONTENT_SCHEMA");
    assert!(!schema.is_empty());
    assert!(
        schema
            .iter()
            .all(|f| f.entity_id.as_deref() == Some("ninja:natsu_dragneel"))
    );
    assert!(schema.iter().any(|f| f.path.as_deref() == Some("/role")));
    assert_eq!(schema[0].scope, IssueScope::Ninja);
    assert_eq!(find(&report, "CONTENT_ID_DUPLICATE").len(), 1);
    assert!(!find(&report, "ENTITY_ID_DUPLICATE").is_empty());
    // An unknown stat reference.
    shodai["talent"]["effects"][0]["actions"][0]["stat_id"] = json!("stat:nonexistent");
    let mut stored = seed();
    let at = stored
        .documents
        .iter()
        .position(|d| d.contains("\"ninja:shodai_hokage\""))
        .unwrap();
    stored.documents[at] = shodai.to_string();
    let report = run(&stored, &Declared::of(&stored));
    let reference = find(&report, "CONTENT_REFERENCE_INVALID");
    assert_eq!(reference.len(), 1, "{:?}", report.findings);
    assert_eq!(
        reference[0].entity_id.as_deref(),
        Some("ninja:shodai_hokage")
    );
    assert!(reference[0].message.contains("stat:nonexistent"));
}

#[test]
fn an_awakening_that_cannot_be_resolved_is_an_error_although_the_catalogue_validates() {
    let stored = with_document("ninja:natsu_dragneel", |v| {
        v["talent_awakenings"][0]["operations"] =
            json!([{"type": "REMOVE_EFFECT_GROUP", "group_id": "group:missing"}]);
    });
    assert!(stored.validate().is_ok(), "the store accepts it today");
    let report = run(&stored, &Declared::of(&stored));
    let found = find(&report, "AWAKENING_UNRESOLVABLE");
    assert!(!found.is_empty(), "{:?}", codes(&report, Severity::Error));
    assert_eq!(found[0].entity_id.as_deref(), Some("ninja:natsu_dragneel"));
    assert_eq!(found[0].path.as_deref(), Some("/talent_awakenings"));
}

/// A release date out of range is refused by the content schema itself: an Error with its path.
#[test]
fn a_release_date_out_of_range_is_a_schema_error() {
    let stored = with_document("ninja:natsu_dragneel", |v| v["release_month"] = json!(13));
    let report = run(&stored, &Declared::of(&stored));
    let schema = find(&report, "CONTENT_SCHEMA");
    assert_eq!(schema.len(), 1);
    assert_eq!(schema[0].path.as_deref(), Some("/release_month"));
    assert_eq!(schema[0].severity, Severity::Error);
}

#[test]
fn set_slot_and_family_invariants_are_errors() {
    // Two weapons of the same kind, and a second ARMOR in place of the BOOTS.
    let stored = with_document("equipment_set:izanami", |v| {
        for piece in v["pieces"].as_array_mut().unwrap() {
            if piece["weapon_kind"] == "SHURIKEN" {
                piece["weapon_kind"] = json!("KUNAI");
            }
            if piece["slot"] == "BOOTS" {
                piece["slot"] = json!("ARMOR");
            }
        }
    });
    let report = run(&stored, &Declared::of(&stored));
    let slots = find(&report, "EQUIPMENT_SLOTS_INVALID");
    assert_eq!(slots.len(), 2, "ARMOR twice, BOOTS never: {slots:?}");
    assert!(slots.iter().all(|f| f.scope == IssueScope::Equipment));
    assert!(slots.iter().any(|f| f.message.starts_with("BOOTS has 0")));
    assert_eq!(find(&report, "EQUIPMENT_WEAPON_KIND_INVALID").len(), 1);
    // An accessory pair bonus that requires the wrong slots for its family.
    let stored = with_document("accessory_set:senju", |v| {
        v["pair_bonuses"][0]["required_slots"] = json!(["HEADBAND", "PENDANT"]);
    });
    let report = run(&stored, &Declared::of(&stored));
    let pairs = find(&report, "ACCESSORY_PAIR_INVALID");
    assert_eq!(pairs.len(), 1, "{:?}", codes(&report, Severity::Error));
    assert_eq!(
        pairs[0].path.as_deref(),
        Some("/pair_bonuses/0/required_slots")
    );
    assert_eq!(pairs[0].scope, IssueScope::Accessory);
    // A piece outside its slot's family.
    let stored = with_document("accessory_set:radiance", |v| {
        let pieces = v["pieces"].as_array_mut().unwrap();
        let ring = pieces.iter_mut().find(|p| p["slot"] == "RING").unwrap();
        ring["attribute_family"] = json!("FORCE");
    });
    let report = run(&stored, &Declared::of(&stored));
    let errors = codes(&report, Severity::Error);
    assert!(
        errors.contains_key("ACCESSORY_FAMILY_INVALID")
            || errors.contains_key("CONTENT_VARIANTS_INVALID"),
        "{errors:?}"
    );
    // A base bonus recorded at another stage.
    let stored = with_document("equipment_set:iron_will", |v| {
        v["set_bonuses"][0]["stage"] = json!("R9");
    });
    assert_eq!(
        find(
            &run(&stored, &Declared::of(&stored)),
            "BONUS_STAGE_MISMATCH"
        )
        .len(),
        1
    );
}

#[test]
fn unknown_vocabulary_dangling_selectors_and_duplicate_ids_are_warnings() {
    let stored = with_document("ninja:natsu_dragneel", |v| {
        let path = first_effect_path(v);
        assert_eq!(path, "/talent/effects/0");
        let effect = &mut v["talent"]["effects"][0];
        effect["trigger"] = json!("ON_SKILLL");
        effect["resolution_timing"] = json!("LATER");
        effect["conditions"] = json!([{"type": "WEATHER"}]);
        effect["target"]["character_ids"] = json!(["ninja:nobody"]);
        effect["target"]["character_group_ids"] = json!(["group:ninja:nobody"]);
        let copy = v["talent"]["effects"][0].clone();
        v["talent"]["effects"].as_array_mut().unwrap().push(copy);
        v["release_year"] = Value::Null;
        v.as_object_mut().unwrap().remove("release_year");
    });
    if let Err(e) = stored.validate() {
        panic!("all of it is valid content: {e}");
    }
    let report = run(&stored, &Declared::of(&stored));
    let errors: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.blocking())
        .map(|f| format!("{} {:?} {}", f.code, f.path, f.message))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let at = |code: &str| -> Vec<String> {
        find(&report, code)
            .iter()
            .map(|f| f.path.clone().unwrap_or_default())
            .collect()
    };
    let last = report
        .findings
        .iter()
        .find(|f| f.code == "EFFECT_ID_DUPLICATE")
        .unwrap();
    assert_eq!(last.entity_id.as_deref(), Some("ninja:natsu_dragneel"));
    assert!(at("EFFECT_TRIGGER_UNKNOWN").contains(&"/talent/effects/0/trigger".to_string()));
    assert!(
        at("EFFECT_TIMING_UNKNOWN").contains(&"/talent/effects/0/resolution_timing".to_string())
    );
    assert!(
        at("CONDITION_TYPE_UNKNOWN").contains(&"/talent/effects/0/conditions/0/type".to_string())
    );
    assert!(
        at("TARGET_CHARACTER_UNKNOWN")
            .contains(&"/talent/effects/0/target/character_ids/0".to_string())
    );
    assert!(
        at("TARGET_GROUP_UNKNOWN")
            .contains(&"/talent/effects/0/target/character_group_ids/0".to_string())
    );
    assert_eq!(at("RELEASE_DATE_INCOMPLETE"), ["/release_year"]);
    // A mechanic and a stacking rule nobody knows; a static effect marked NONE.
    let stored = with_document("ninja:kamado_nezuko", |v| {
        let mut effects = Vec::new();
        collect(v, &mut effects);
        let (immunity, stat) = (
            effects
                .iter()
                .find(|p| p.ends_with("ADD_IMMUNITY"))
                .cloned(),
            effects.iter().find(|p| p.ends_with("MODIFY_STAT")).cloned(),
        );
        if let Some(path) = immunity {
            *v.pointer_mut(&format!(
                "{}/mechanic_id",
                path.trim_end_matches("|ADD_IMMUNITY")
            ))
            .unwrap() = json!("mechanic:nope");
        }
        let path = stat.unwrap();
        *v.pointer_mut(&format!(
            "{}/stacking_rule",
            path.trim_end_matches("|MODIFY_STAT")
        ))
        .unwrap() = json!("SOMETIMES");
    });
    let report = run(&stored, &Declared::of(&stored));
    assert_eq!(find(&report, "STACKING_RULE_UNKNOWN").len(), 1);
    assert!(codes(&report, Severity::Error).is_empty());
}
/// `"<pointer>|<action type>"` of every action of a document.
fn collect(value: &Value, out: &mut Vec<String>) {
    fn walk(value: &Value, path: String, out: &mut Vec<String>) {
        match value {
            Value::Object(fields) => {
                if let Some(kind) = fields.get("type").and_then(Value::as_str)
                    && path.contains("/actions/")
                {
                    out.push(format!("{path}|{kind}"));
                }
                for (k, v) in fields {
                    walk(v, format!("{path}/{k}"), out);
                }
            }
            Value::Array(values) => {
                for (i, v) in values.iter().enumerate() {
                    walk(v, format!("{path}/{i}"), out);
                }
            }
            _ => {}
        }
    }
    walk(value, String::new(), out);
}

#[test]
fn a_static_effect_marked_none_and_an_unknown_mechanic_are_reported() {
    let mut stored = seed();
    let mut found_none = false;
    let mut found_mechanic = false;
    for document in stored.documents.iter_mut() {
        let mut value: Value = serde_json::from_str(document).unwrap();
        let mut actions = Vec::new();
        collect(&value, &mut actions);
        if !found_mechanic && let Some(path) = actions.iter().find(|p| p.ends_with("|ADD_IMMUNITY"))
        {
            let at = format!("{}/mechanic_id", path.trim_end_matches("|ADD_IMMUNITY"));
            *value.pointer_mut(&at).unwrap() = json!("mechanic:nope");
            found_mechanic = true;
        }
        if !found_none
            && value["kind"] == "ninja_definition"
            && let Some(effect) = value["talent"]["effects"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|e| {
                    e["trigger"] == "ALWAYS"
                        && e["resolution_timing"] == "IMMEDIATE"
                        && e["lifetime"]["type"] == "WHILE_SOURCE_ACTIVE"
                        && e["conditions"].as_array().is_some_and(Vec::is_empty)
                        && e["chance"].is_null()
                        && e["target"]["selection"] == "ALL"
                        && e["calculation_support"] == "FULL"
                })
        {
            effect["calculation_support"] = json!("NONE");
            found_none = true;
        }
        *document = value.to_string();
    }
    assert!(found_none && found_mechanic);
    let report = run(&stored, &Declared::of(&stored));
    assert_eq!(find(&report, "IMMUNITY_MECHANIC_UNKNOWN").len(), 1);
    assert!(
        find(&report, "CALCULATION_SUPPORT_SUSPICIOUS")
            .iter()
            .any(|f| f.message.contains("marked calculation_support NONE"))
    );
}

#[test]
fn media_files_are_checked_against_their_roots_and_signatures() {
    let stored = seed();
    // No file anywhere: every registered asset is missing.
    let empty = tempfile::tempdir().unwrap();
    let report = run(
        &stored,
        &MediaRoots::new(vec![empty.path().join("assets")], Some(0)),
    );
    let missing = find(&report, "ASSET_FILE_MISSING");
    assert_eq!(missing.len(), stored.assets.assets.len());
    assert!(missing.iter().all(|f| f.scope == IssueScope::Asset));
    // The missing portrait is located on its Ninja.
    let portrait = missing
        .iter()
        .find(|f| f.entity_id.as_deref() == Some("asset:natsu:portrait"))
        .unwrap();
    assert_eq!(portrait.content_id.as_deref(), Some("ninja:natsu_dragneel"));
    // The bundled media root of the repository serves every seed asset with the right bytes.
    let report = run(&stored, &MediaRoots::new(vec![root().join("assets")], None));
    let errors = codes(&report, Severity::Error);
    assert!(errors.is_empty(), "{errors:?}");
    // An installed root that overrides one file with other bytes, and holds an unknown file.
    let installed = tempfile::tempdir().unwrap();
    let asset = stored
        .assets
        .assets
        .iter()
        .find(|a| a.id.as_str() == "asset:natsu:portrait")
        .unwrap();
    let file = installed.path().join(asset.relative_path.as_str());
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, b"GIF89a not a png").unwrap();
    std::fs::create_dir_all(installed.path().join("intake")).unwrap();
    std::fs::write(installed.path().join("intake/orphan.png"), b"x").unwrap();
    let report = run(
        &stored,
        &MediaRoots::new(
            vec![installed.path().to_owned(), root().join("assets")],
            Some(0),
        ),
    );
    let mismatch = find(&report, "ASSET_SIGNATURE_MISMATCH");
    assert_eq!(mismatch.len(), 1);
    assert!(mismatch[0].message.contains("image/gif"));
    let orphans = find(&report, "ASSET_FILES_UNREGISTERED");
    assert_eq!(orphans.len(), 1);
    assert_eq!(orphans[0].path.as_deref(), Some("intake/orphan.png"));
    assert_eq!(orphans[0].severity, Severity::Warning);
}

#[test]
fn missing_images_and_unused_or_unservable_assets_are_reported() {
    let mut stored = seed();
    stored
        .assets
        .entity_assets
        .retain(|l| !(l.entity_id.0 == "ninja:natsu_dragneel" && l.role == AssetRole::Portrait));
    stored
        .assets
        .entity_assets
        .retain(|l| l.entity_id.0 != "equipment_piece:izanami_kunai");
    stored.assets.assets[1].media_type = "video/webm".into();
    let report = run(&stored, &Declared::of(&stored));
    let portrait = find(&report, "NINJA_PORTRAIT_MISSING");
    assert_eq!(portrait.len(), 1);
    assert_eq!(
        portrait[0].entity_id.as_deref(),
        Some("ninja:natsu_dragneel")
    );
    let piece = find(&report, "PIECE_IMAGE_MISSING");
    assert_eq!(piece.len(), 1);
    assert_eq!(
        piece[0].entity_id.as_deref(),
        Some("equipment_piece:izanami_kunai")
    );
    assert_eq!(
        piece[0].content_id.as_deref(),
        Some("equipment_set:izanami")
    );
    assert!(!find(&report, "ASSET_UNUSED").is_empty());
    assert_eq!(find(&report, "ASSET_MEDIA_TYPE_UNSUPPORTED").len(), 1);
}

#[test]
fn provenance_tells_package_seed_and_local_content_apart() {
    let seed_snapshot = seed_snapshot();
    let stored = with_document("ninja:natsu_dragneel", |v| v["rating"] = json!("UR"));
    // A baseline of a package that provides Natsu (unmodified) and nothing else.
    let original = reference_catalogue().unwrap();
    let mut baseline = serde_json::to_value(original.snapshot()).unwrap();
    baseline["contents"]
        .as_array_mut()
        .unwrap()
        .retain(|c| c["id"] == "ninja:natsu_dragneel");
    let report = audit(&AuditInput {
        stored: &stored,
        baseline: Some(&baseline),
        seed: Some(&seed_snapshot),
        media: &Declared::of(&stored),
        user_data: &UserDataAudit::NotChecked,
    });
    let modified = find(&report, "CONTENT_LOCALLY_MODIFIED");
    assert_eq!(modified.len(), 1);
    assert_eq!(
        modified[0].entity_id.as_deref(),
        Some("ninja:natsu_dragneel")
    );
    assert!(modified[0].message.contains("package"));
    let summary = find(&report, "PROVENANCE_SUMMARY");
    assert!(summary[0].message.contains("From the installed package: 1"));
    assert!(summary[0].message.contains("from the seed only: 10"));
    assert!(summary[0].message.contains("modified locally: 1"));
    // Without the seed nor a baseline, everything is local only.
    let stored = seed();
    let report = audit(&AuditInput {
        stored: &stored,
        baseline: None,
        seed: None,
        media: &Declared::of(&stored),
        user_data: &UserDataAudit::NotChecked,
    });
    assert_eq!(find(&report, "CONTENT_LOCAL_ONLY").len(), 11);
}

#[test]
fn saved_user_data_that_no_longer_resolves_is_information() {
    let mut catalogue = InMemoryCatalogue::default();
    import_catalogue(&mut catalogue, &reference_catalogue().unwrap()).unwrap();
    let mut user = InMemoryUserData::default();
    let gone: ManualEquipmentLoadout = serde_json::from_value(json!({
        "weapon": {"set_id": "equipment_set:gone", "piece_id": "equipment_piece:gone_kunai", "stage": "BASE"}
    }))
    .unwrap();
    SavedLoadoutRepository::<ManualEquipmentLoadout>::create(&mut user, "Old", &gone, "t0")
        .unwrap();
    let fine: ManualEquipmentLoadout = serde_json::from_value(json!({
        "weapon": {"set_id": "equipment_set:izanami", "piece_id": "equipment_piece:izanami_kunai", "stage": "BASE"}
    }))
    .unwrap();
    SavedLoadoutRepository::<ManualEquipmentLoadout>::create(&mut user, "Fine", &fine, "t0")
        .unwrap();
    let collection = user
        .create_collection(CollectionDomain::Ninja, "Team", "t0")
        .unwrap();
    user.put_member(
        collection.id,
        &CollectionMember {
            content_id: ContentId("ninja:missing".into()),
            stage_policy: None,
        },
        "t0",
    )
    .unwrap();
    let issues = audit_user_data(&catalogue, &user).unwrap();
    let unresolved: Vec<_> = issues
        .iter()
        .filter(|i| i.code == "USER_DATA_UNRESOLVED")
        .collect();
    assert_eq!(unresolved.len(), 2, "{issues:?}");
    assert!(unresolved.iter().all(|i| i.severity == Severity::Info));
    assert!(
        unresolved
            .iter()
            .any(|i| i.entity_name.as_deref() == Some("Old"))
    );
    assert!(
        unresolved
            .iter()
            .any(|i| i.message.contains("ninja:missing"))
    );
    let summary = issues
        .iter()
        .find(|i| i.code == "USER_DATA_SUMMARY")
        .unwrap();
    assert!(
        summary.message.starts_with("3 saved records checked"),
        "{}",
        summary.message
    );
    // They reach the report as they are.
    let stored = seed();
    let report = audit(&AuditInput {
        stored: &stored,
        baseline: None,
        seed: None,
        media: &Declared::of(&stored),
        user_data: &UserDataAudit::Checked(issues),
    });
    assert_eq!(find(&report, "USER_DATA_UNRESOLVED").len(), 2);
    let report = audit(&AuditInput {
        stored: &stored,
        baseline: None,
        seed: None,
        media: &Declared::of(&stored),
        user_data: &UserDataAudit::Unavailable("offline".into()),
    });
    assert_eq!(find(&report, "USER_DATA_UNAVAILABLE").len(), 1);
}

#[test]
fn every_reported_code_is_documented_with_its_severity() {
    let mut stored = with_document("ninja:natsu_dragneel", |v| {
        v["talent"]["effects"][0]["trigger"] = json!("ON_SKILLL")
    });
    stored.documents.push("{not json".into());
    let report = run(&stored, &Declared::of(&stored));
    for finding in &report.findings {
        let list = match finding.severity {
            Severity::Error => ERROR_CODES,
            Severity::Warning => WARNING_CODES,
            Severity::Info => INFO_CODES,
        };
        assert!(list.contains(&finding.code.as_str()), "{}", finding.code);
    }
    let broken = find(&report, "CONTENT_JSON_INVALID");
    assert_eq!(broken.len(), 1);
    assert_eq!(broken[0].entity_id.as_deref(), Some("document #12"));
}
