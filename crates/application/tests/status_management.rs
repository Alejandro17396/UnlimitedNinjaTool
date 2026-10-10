use application::{
    catalogue::*,
    desktop::reference_catalogue,
    draft::{DraftMode, MediaSource, draft_vocabulary, new_draft},
    mechanics,
    status_management::*,
};
use domain::*;
use serde_json::{Value, json};

fn stored() -> StoredCatalogue {
    StoredCatalogue::from(&reference_catalogue().unwrap().at_revision(7))
}
fn draft() -> StatusDraft {
    StatusDraft {
        base_revision: 7,
        target_id: None,
        id: "status:custom_stormveil".into(),
        name: "Stormveil".into(),
        description: "Reduces Speed and Damage Rate by {value}%.".into(),
        category: "DEBUFF".into(),
        aliases: vec!["Storm Veil".into()],
        default_magnitude: Some(30.0),
        removal_policy: Some(RemovalPolicy::Cleansable),
        icon: None,
        builtin_icon: None,
    }
}
fn apply(d: &StatusDraft, s: &StoredCatalogue) -> StoredCatalogue {
    let p = plan_save(d, s).unwrap();
    StoredCatalogue::from(&p.catalogue.at_revision(s.revision + 1))
}
fn with_status() -> StoredCatalogue {
    apply(&draft(), &stored())
}
fn icon() -> MediaSource {
    MediaSource::Staged {
        sha256: "ab".repeat(32),
        media_type: "image/png".into(),
        extension: "png".into(),
        size: 100,
        file_name: Some("icon.png".into()),
    }
}

#[test]
fn creates_descriptive_status_with_default_and_explicit_override() {
    let s = with_status();
    let stats = mechanics::parse_stats(&s.stats_json).unwrap();
    let state = stats.status("Storm Veil").unwrap();
    assert_eq!(state.magnitude(None), Some(30.0));
    assert_eq!(state.magnitude(Some(45.0)), Some(45.0));
    assert_eq!(state.magnitude(Some(0.0)), Some(0.0));
    assert!(state.mechanics.is_empty());
    assert!(state.control_function.is_none());
    assert_eq!(
        state.help.as_ref().unwrap().description,
        draft().description
    );
    assert!(
        draft_vocabulary(&s)
            .unwrap()
            .statuses
            .iter()
            .any(|c| c.id == draft().id)
    );
    mechanics::validate_actions(
        &json!({"type":"APPLY_STATUS","status_id":draft().id,"duration_rounds":2}),
        Some(&stats.statuses),
    )
    .unwrap();
    assert!(
        mechanics::validate_actions(
            &json!({"type":"APPLY_STATUS","status_id":"status:unregistered","duration_rounds":2}),
            Some(&stats.statuses)
        )
        .is_err()
    );
}

#[test]
fn edits_custom_states_with_revision_lock_and_keeps_original_deletion_blocked() {
    let s = with_status();
    let mut d = draft();
    d.base_revision = s.revision;
    d.target_id = Some(d.id.clone());
    d.default_magnitude = Some(40.0);
    let edited = apply(&d, &s);
    assert_eq!(
        list(&edited)
            .unwrap()
            .iter()
            .find(|s| s.id == d.id)
            .unwrap()
            .default_magnitude,
        Some(40.0)
    );
    assert_eq!(plan_save(&d, &edited).unwrap_err().code, "STALE_REVISION");
    let deleted = plan_delete(&edited, &d.id, edited.revision).unwrap();
    assert!(
        list(&StoredCatalogue::from(&deleted.catalogue))
            .unwrap()
            .iter()
            .all(|s| s.id != d.id)
    );
    assert_eq!(
        plan_delete(&edited, "status:seal", edited.revision)
            .unwrap_err()
            .code,
        "STATUS_READ_ONLY"
    );
}
fn original_draft(s: &StoredCatalogue, id: &str) -> StatusDraft {
    let e = list(s).unwrap().into_iter().find(|e| e.id == id).unwrap();
    StatusDraft {
        base_revision: s.revision,
        target_id: Some(e.id.clone()),
        id: e.id,
        name: e.name,
        description: e.description,
        category: e.category,
        aliases: e.aliases,
        default_magnitude: e.default_magnitude,
        removal_policy: e.removal_policy,
        icon: e.icon.map(|asset| MediaSource::Registered { asset }),
        builtin_icon: e.builtin_icon,
    }
}

#[test]
fn help_only_originals_are_visible_editable_and_keep_one_identity() {
    let s = stored();
    let before = mechanics::parse_stats(&s.stats_json).unwrap();
    let entries = list(&s).unwrap();
    let help: Value = serde_json::from_str(include_str!(
        "../../../frontend/src/status-help/catalogue.json"
    ))
    .unwrap();
    let bindings: Value = serde_json::from_str(include_str!(
        "../../../frontend/src/status-help/cc-mechanics.json"
    ))
    .unwrap();
    for h in help["definitions"].as_array().unwrap() {
        assert_eq!(
            entries
                .iter()
                .filter(|e| {
                    bindings[&e.id]["help_id"].as_str().unwrap_or(&e.id)
                        == h["id"].as_str().unwrap()
                })
                .count(),
            1,
            "{}",
            h["id"]
        );
    }
    for e in entries.iter().filter(|e| before.status(&e.id).is_none()) {
        assert!(!e.custom && !e.edited);
        assert!(!e.description.is_empty());
        references(&s, &e.id).unwrap();
        assert_eq!(
            plan_delete(&s, &e.id, s.revision).unwrap_err().code,
            "STATUS_READ_ONLY"
        );
        let d = original_draft(&s, &e.id);
        let p = plan_save(&d, &s).unwrap_or_else(|error| panic!("{}: {error:?}", e.id));
        assert_eq!(p.operation, application::catalogue_apply::Operation::Edit);
        let saved = StoredCatalogue::from(&p.catalogue);
        assert_eq!(list(&saved).unwrap().len(), entries.len());
        let definition = p.catalogue.snapshot().stats.status(&e.id).unwrap();
        assert!(definition.mechanics.is_empty());
        assert!(definition.control_function.is_none());
        assert_eq!(
            definition.help.as_ref().unwrap().builtin_icon,
            e.builtin_icon
        );
        assert!(
            draft_vocabulary(&saved)
                .unwrap()
                .statuses
                .iter()
                .any(|c| c.id == e.id)
        );
    }
    assert_eq!(
        mechanics::parse_stats(&s.stats_json)
            .unwrap()
            .statuses
            .len(),
        before.statuses.len()
    );
}

#[test]
fn edits_attack_reduction_instead_of_creating_a_conflicting_custom_copy() {
    let s = stored();
    let mut copy = draft();
    copy.name = "Attack Reduction".into();
    assert_eq!(
        plan_save(&copy, &s).unwrap_err().code,
        "STATUS_NAME_CONFLICT"
    );
    let mut d = original_draft(&s, "guide:attack-reduction");
    d.name = "Attack Reduction".into();
    d.aliases = vec!["Attack Reduction".into()];
    d.default_magnitude = Some(20.0);
    d.description = "Reduces Attack by {value}%.".into();
    let saved = apply(&d, &s);
    let mut again = original_draft(&saved, &d.id);
    again.description = "Updated Attack Reduction: {value}%.".into();
    let saved = apply(&again, &saved);
    assert_eq!(
        list(&saved)
            .unwrap()
            .iter()
            .filter(|e| e.id == d.id)
            .count(),
        1
    );
    let stats = mechanics::parse_stats(&saved.stats_json).unwrap();
    assert_eq!(stats.status(&d.id).unwrap().magnitude(None), Some(20.0));
    assert_eq!(
        stats.status(&d.id).unwrap().magnitude(Some(45.0)),
        Some(45.0)
    );
    mechanics::validate_actions(
        &json!({"type":"APPLY_STATUS", "status_id": d.id, "duration_rounds":2}),
        Some(&stats.statuses),
    )
    .unwrap();
    let mut forged = original_draft(&s, "guide:attack-reduction");
    forged.id = "guide:unregistered".into();
    forged.target_id = Some(forged.id.clone());
    assert_eq!(plan_save(&forged, &s).unwrap_err().code, "NOT_FOUND");
}

#[test]
fn every_original_can_be_edited_without_losing_its_rules_or_original_image() {
    let s = stored();
    let before = mechanics::parse_stats(&s.stats_json).unwrap();
    for original in &before.statuses {
        let d = original_draft(&s, &original.id);
        assert!(!d.description.is_empty(), "{}", d.id);
        let p = plan_save(&d, &s).unwrap_or_else(|e| panic!("{}: {e:?}", d.id));
        let after = p.catalogue.snapshot().stats.status(&d.id).unwrap();
        assert_eq!(
            serde_json::to_value(&after.mechanics).unwrap(),
            serde_json::to_value(&original.mechanics).unwrap()
        );
        assert_eq!(after.control_function, original.control_function);
        assert_eq!(after.default_magnitude, original.default_magnitude);
        assert_eq!(after.removal_policy, original.removal_policy);
        assert_eq!(after.help.as_ref().unwrap().builtin_icon, d.builtin_icon);
        let saved = StoredCatalogue::from(&p.catalogue);
        let e = list(&saved)
            .unwrap()
            .into_iter()
            .find(|e| e.id == d.id)
            .unwrap();
        assert!(!e.custom && e.edited);
    }
}

#[test]
fn original_edits_enforce_identity_conflicts_revisions_and_icon_validation() {
    let s = stored();
    let mut d = original_draft(&s, "status:seal");
    d.default_magnitude = Some(45.0);
    d.description = "Edited original: {value}%.".into();
    let saved = apply(&d, &s);
    assert_eq!(
        mechanics::parse_stats(&saved.stats_json)
            .unwrap()
            .status(&d.id)
            .unwrap()
            .default_magnitude,
        Some(45.0)
    );
    assert_eq!(plan_save(&d, &saved).unwrap_err().code, "STALE_REVISION");
    d.id = "status:freeze".into();
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "INVALID");
    d = original_draft(&s, "status:seal");
    d.name = "Stun".into();
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "STATUS_NAME_CONFLICT");
    d = original_draft(&s, "status:seal");
    d.builtin_icon = Some("arbitrary.png".into());
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "INVALID");
    d = original_draft(&s, "status:seal");
    d.builtin_icon = None;
    let saved = apply(&d, &s);
    assert!(
        list(&saved)
            .unwrap()
            .into_iter()
            .find(|e| e.id == d.id)
            .unwrap()
            .builtin_icon
            .is_none()
    );
}

#[test]
fn validates_names_aliases_magnitudes_and_stable_ids() {
    let s = stored();
    for name in ["Stun", "sTuN", "Strong", "Seal"] {
        let mut d = draft();
        d.name = name.into();
        assert_eq!(plan_save(&d, &s).unwrap_err().code, "STATUS_NAME_CONFLICT");
    }
    let mut d = draft();
    d.aliases.push("Stun".into());
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "STATUS_NAME_CONFLICT");
    d = draft();
    d.default_magnitude = Some(-1.0);
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "INVALID");
    d = draft();
    d.description = " ".into();
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "INVALID");
    d = draft();
    d.id = "status:custom_bad-name".into();
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "INVALID");
    let s = with_status();
    d = draft();
    d.base_revision = s.revision;
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "STATUS_NAME_CONFLICT");
    d.target_id = Some(d.id.clone());
    d.id = "status:custom_changed".into();
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "INVALID");
}

#[test]
fn supports_nonnumeric_states_and_large_percentages() {
    let mut d = draft();
    d.default_magnitude = None;
    d.category = "CONTROL".into();
    let s = apply(&d, &stored());
    let state = mechanics::parse_stats(&s.stats_json)
        .unwrap()
        .status(&d.id)
        .unwrap()
        .clone();
    assert_eq!(state.magnitude(None), None);
    assert!(!state.is_cc());
    d.target_id = Some(d.id.clone());
    d.base_revision = s.revision;
    d.default_magnitude = Some(250.0);
    apply(&d, &s);
}

#[test]
fn no_change_and_conflicting_alias_refuse_without_mutating_input() {
    let s = with_status();
    let original = s.stats_json.clone();
    let mut d = draft();
    d.target_id = Some(d.id.clone());
    d.base_revision = s.revision;
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "NO_CHANGES");
    d.target_id = None;
    d.id = "status:custom_second".into();
    d.name = "Second".into();
    d.aliases = vec!["storm veil".into()];
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "STATUS_NAME_CONFLICT");
    assert_eq!(s.stats_json, original);
}

#[test]
fn blocks_deletion_for_typed_and_source_references_in_all_content_kinds() {
    for kind in [
        ContentKind::NinjaDefinition,
        ContentKind::EquipmentSetDefinition,
        ContentKind::AccessorySetDefinition,
    ] {
        let mut s = with_status();
        let d = new_draft(kind, &s);
        let mut value: Value = serde_json::from_str(&d.document).unwrap();
        value["test_reference"] =
            json!({"type":"APPLY_STATUS","status_id":draft().id,"duration_rounds":2});
        s.documents.push(value.to_string());
        assert_eq!(references(&s, &draft().id).unwrap().len(), 1);
        assert_eq!(
            plan_delete(&s, &draft().id, s.revision).unwrap_err().code,
            "DELETE_REFERENCED"
        );
        value["test_reference"] = json!("Applies Storm Veil to all enemies.");
        *s.documents.last_mut().unwrap() = value.to_string();
        assert_eq!(references(&s, &draft().id).unwrap().len(), 1);
        value["test_reference"] = json!("Stormveiling is not this state.");
        *s.documents.last_mut().unwrap() = value.to_string();
        assert!(references(&s, &draft().id).unwrap().is_empty());
    }
}

#[test]
fn installs_and_retrieves_icon_metadata_and_rejects_forged_registered_sources() {
    let mut d = draft();
    d.icon = Some(icon());
    let p = plan_save(&d, &stored()).unwrap();
    assert_eq!(p.staged.len(), 1);
    let s = StoredCatalogue::from(&p.catalogue.at_revision(8));
    let entry = list(&s).unwrap().into_iter().find(|e| e.custom).unwrap();
    assert_eq!(entry.icon, Some(icon().definition().unwrap()));
    d.base_revision = s.revision;
    d.target_id = Some(d.id.clone());
    d.icon = Some(MediaSource::Registered {
        asset: entry.icon.unwrap(),
    });
    d.description = "Updated help".into();
    let s = apply(&d, &s);
    assert_eq!(
        list(&s)
            .unwrap()
            .iter()
            .find(|e| e.custom)
            .unwrap()
            .description,
        "Updated help"
    );
    if let Some(MediaSource::Registered { asset }) = &mut d.icon {
        asset.relative_path = "fake.png".to_owned().try_into().unwrap();
    }
    d.base_revision = s.revision;
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "INVALID");
    d.icon = Some(MediaSource::Staged {
        sha256: "ab".repeat(32),
        media_type: "image/gif".into(),
        extension: "gif".into(),
        size: 2,
        file_name: None,
    });
    assert_eq!(plan_save(&d, &s).unwrap_err().code, "INVALID");
}

#[test]
fn preserves_shared_assets_when_status_is_deleted_or_image_removed() {
    let mut d = draft();
    d.icon = Some(icon());
    let mut s = apply(&d, &stored());
    let asset = icon().definition().unwrap();
    s.assets.entity_assets.push(EntityAssetRef {
        entity_id: EntityId("ninja:natsu_dragneel".into()),
        role: AssetRole::Portrait,
        asset_id: asset.id.clone(),
    });
    let p = plan_delete(&s, &d.id, s.revision).unwrap();
    assert!(
        p.catalogue
            .snapshot()
            .assets
            .assets
            .iter()
            .any(|a| a.id == asset.id)
    );
    d.target_id = Some(d.id.clone());
    d.base_revision = s.revision;
    d.icon = None;
    let edited = apply(&d, &s);
    assert!(edited.assets.assets.iter().any(|a| a.id == asset.id));
    // Removing the last owner drops only metadata; physical files remain for backups.
    s.assets.entity_assets.retain(|l| l.asset_id != asset.id);
    let p = plan_delete(&s, &d.id, s.revision).unwrap();
    assert!(
        p.catalogue
            .snapshot()
            .assets
            .assets
            .iter()
            .all(|a| a.id != asset.id)
    );
}

#[test]
fn package_updates_preserve_custom_states_and_icons() {
    let mut d = draft();
    d.icon = Some(icon());
    let s = apply(&d, &stored());
    let seed = reference_catalogue().unwrap();
    let baseline = serde_json::to_value(seed.snapshot()).unwrap();
    let (updated, report) = application::catalogue_update::plan_update(
        Some(s.validate().unwrap().snapshot()),
        &seed,
        Some(&baseline),
    )
    .unwrap();
    assert!(updated.snapshot().stats.status(&d.id).is_some());
    assert!(
        updated
            .snapshot()
            .assets
            .assets
            .iter()
            .any(|a| a.id == icon().definition().unwrap().id)
    );
    assert!(report.conflicts.is_empty());
}

#[test]
fn replacing_content_image_keeps_status_icon_alive() {
    use application::draft::{DraftMediaChange, draft_overlay, edit_draft};
    let mut d = draft();
    d.icon = Some(icon());
    let mut s = apply(&d, &stored());
    let asset = icon().definition().unwrap();
    s.assets
        .entity_assets
        .retain(|l| !(l.entity_id.0 == "ninja:natsu_dragneel" && l.role == AssetRole::Portrait));
    s.assets.entity_assets.push(EntityAssetRef {
        entity_id: EntityId("ninja:natsu_dragneel".into()),
        role: AssetRole::Portrait,
        asset_id: asset.id.clone(),
    });
    let mut content = edit_draft("ninja:natsu_dragneel", &s).unwrap();
    assert_eq!(content.mode, DraftMode::Edit);
    content.media.push(DraftMediaChange {
        entity_id: "ninja:natsu_dragneel".into(),
        role: AssetRole::Portrait,
        source: None,
    });
    let definition = application::parse_content(&content.document).unwrap();
    let overlay = draft_overlay(&content, &s, &definition);
    overlay.validate().unwrap();
    assert!(overlay.assets.assets.iter().any(|a| a.id == asset.id));
}
