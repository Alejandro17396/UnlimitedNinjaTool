use application::{AppResult, catalogue::*};
use domain::*;
use persistence::SqliteCatalogue;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

fn pack() -> AppResult<ValidatedCatalogue> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    load_catalogue(&root, &root.join("catalogue.json"))
}

#[test]
fn all_imported_ninjas_have_a_game_release_date_including_curated_overlaps() -> AppResult<()> {
    let package = pack()?;
    let mut years = std::collections::BTreeMap::<u16, usize>::new();
    for content in &package.snapshot().contents {
        if let Content::NinjaDefinition(ninja) = content {
            *years
                .entry(ninja.release_year.expect("Documented release year"))
                .or_default() += 1;
            assert!((1..=12).contains(&ninja.release_month.expect("Documented month")));
            match ninja.id.0.as_str() {
                "ninja:natsu_dragneel" => assert_eq!(ninja.release_year, Some(2025)),
                "ninja:kamado_nezuko" | "ninja:shodai_hokage" => {
                    assert_eq!(ninja.release_year, Some(2023))
                }
                "ninja:otsutsuki_jigen" => assert_eq!(ninja.release_year, Some(2024)),
                _ => {}
            }
        }
    }
    assert_eq!(
        years,
        std::collections::BTreeMap::from([
            (2020, 12),
            (2021, 12),
            (2022, 12),
            (2023, 12),
            (2024, 12),
            (2025, 12),
            (2026, 9)
        ])
    );
    Ok(())
}

fn edited(source: &ValidatedCatalogue, id: &str, name: &str) -> AppResult<ValidatedCatalogue> {
    let docs = source
        .documents()
        .iter()
        .map(|s| {
            let mut v: Value = serde_json::from_str(s).unwrap();
            if v["id"] == id {
                v["name"] = name.into();
            }
            v.to_string()
        })
        .collect();
    ValidatedCatalogue::new(
        source.info().clone(),
        docs,
        source.stats_json().into(),
        source.snapshot().assets.clone(),
    )
}

#[test]
fn six_mixed_batches_are_valid_repeatable_and_resolve_every_awakening() -> AppResult<()> {
    let full = pack()?;
    assert_eq!(full.snapshot().contents.len(), 185);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let report: Value = serde_json::from_str(&std::fs::read_to_string(root.join("report.json"))?)?;
    let reference = application::desktop::reference_catalogue()?;
    let mut ids: BTreeSet<_> = reference
        .snapshot()
        .contents
        .iter()
        .map(|c| entry(c).id.0)
        .collect();
    let mut repo = SqliteCatalogue::in_memory()?;
    import_catalogue(&mut repo, &reference)?;
    for batch in report["batches"].as_array().unwrap() {
        for item in batch["entries"].as_array().unwrap() {
            ids.insert(item["id"].as_str().unwrap().into());
        }
        let partial = load_catalogue(&root, &root.join(batch["manifest"].as_str().unwrap()))?;
        let changes = repo.apply_package(&partial)?;
        assert!(changes.conflicts.is_empty(), "{:?}", changes.conflicts);
        assert_eq!(repo.list()?.len(), ids.len());
        let before = serde_json::to_value(repo.snapshot()?)?;
        let repeated = repo.apply_package(&partial)?;
        assert!(
            repeated.added.is_empty()
                && repeated.updated.is_empty()
                && repeated.conflicts.is_empty()
        );
        assert_eq!(before, serde_json::to_value(repo.snapshot()?)?);
    }
    for c in &full.snapshot().contents {
        if let Content::NinjaDefinition(d) = c {
            engine::resolve_ninja(d, &Stage("BASE".into()))?;
            for aw in &d.talent_awakenings {
                engine::resolve_ninja(d, &aw.stage)?;
            }
        }
    }
    let stored = repo.snapshot()?.unwrap();
    assert_eq!(
        stored
            .contents
            .iter()
            .filter_map(|c| match c {
                Content::NinjaDefinition(n) => Some(
                    n.skills
                        .iter()
                        .flat_map(|s| &s.effects)
                        .filter(|e| e.cc_attempt.is_some())
                        .count()
                ),
                _ => None,
            })
            .sum::<usize>(),
        93
    );
    // Options use the entire updated catalogue, with typed stats and variant snapshots.
    assert_eq!(
        application::equipment_generator::generator_options(&repo)?.pool_size,
        512
    );
    assert_eq!(
        application::accessory_generator::generator_options(&repo)?.set_count,
        49
    );
    Ok(())
}

#[test]
fn a_tracked_legacy_cc_baseline_upgrades_completely_and_idempotently() -> AppResult<()> {
    let incoming = pack()?;
    let docs = incoming
        .documents()
        .iter()
        .map(|text| {
            let mut doc: Value = serde_json::from_str(text).unwrap();
            if doc["id"] == "ninja:kamado_nezuko" {
                return include_str!("../../../data/examples/ninjas/kamado_nezuko.json").to_owned();
            }
            if let Some(skills) = doc["skills"].as_array_mut() {
                for skill in skills {
                    skill.as_object_mut().unwrap().remove("cc_choice_groups");
                    skill["effects"]
                        .as_array_mut()
                        .unwrap()
                        .retain(|e| e.get("cc_attempt").is_none());
                }
            }
            doc.to_string()
        })
        .collect();
    let legacy = ValidatedCatalogue::new(
        PackInfo {
            id: incoming.info().id.clone(),
            version: "before-declarative-cc".into(),
        },
        docs,
        incoming.stats_json().into(),
        incoming.snapshot().assets.clone(),
    )?;
    let mut repo = SqliteCatalogue::in_memory()?;
    repo.apply_package(&legacy)?;
    let report = repo.apply_package(&incoming)?;
    assert!(report.conflicts.is_empty(), "{:?}", report.conflicts);
    assert!(
        report
            .updated
            .contains(&"content:ninja:kamado_nezuko".to_owned())
    );
    let before = serde_json::to_value(repo.snapshot()?)?;
    let repeated = repo.apply_package(&incoming)?;
    assert!(
        repeated.added.is_empty() && repeated.updated.is_empty() && repeated.conflicts.is_empty()
    );
    assert_eq!(before, serde_json::to_value(repo.snapshot()?)?);
    assert_eq!(
        repo.snapshot()?
            .unwrap()
            .contents
            .iter()
            .filter_map(|c| match c {
                Content::NinjaDefinition(n) => Some(
                    n.skills
                        .iter()
                        .flat_map(|s| &s.effects)
                        .filter(|e| e.cc_attempt.is_some())
                        .count()
                ),
                _ => None,
            })
            .sum::<usize>(),
        93
    );
    Ok(())
}

#[test]
fn updates_keep_local_edits_same_named_entries_and_missing_upstream_content() -> AppResult<()> {
    let original = application::desktop::reference_catalogue()?;
    let mut repo = SqliteCatalogue::in_memory()?;
    repo.apply_package(&original)?;
    let local = edited(&original, "ninja:natsu_dragneel", "My Natsu")?;
    repo.replace_catalogue(&local)?;
    let next = edited(&original, "ninja:natsu_dragneel", "Official Natsu revision")?;
    let report = repo.apply_package(&next)?;
    assert!(
        report
            .conflicts
            .contains(&"content:ninja:natsu_dragneel".into())
    );
    assert_eq!(
        entry(&repo.get_content(&"ninja:natsu_dragneel".into())?.unwrap()).name,
        "My Natsu"
    );
    let mut docs = next.documents().to_vec();
    let mut extra: Value = serde_json::from_str(&docs[0])?;
    extra["id"] = json!("ninja:local_same_name");
    extra["name"] = json!("My Natsu");
    docs.push(extra.to_string());
    let local = ValidatedCatalogue::new(
        next.info().clone(),
        docs,
        next.stats_json().into(),
        next.snapshot().assets.clone(),
    )?;
    repo.replace_catalogue(&local)?;
    repo.apply_package(&original)?;
    assert!(repo.get_content(&"ninja:local_same_name".into())?.is_some());
    assert_eq!(repo.list()?.len(), 12);
    Ok(())
}

#[test]
fn unmodified_upstream_update_and_readonly_plan() -> AppResult<()> {
    let original = application::desktop::reference_catalogue()?;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = SqliteCatalogue::open(&path)?;
    repo.apply_package(&original)?;
    let next = edited(&original, "ninja:natsu_dragneel", "Official revision")?;
    drop(repo);
    let bytes = std::fs::read(&path)?;
    let report = SqliteCatalogue::open_readonly(&path)?.plan_package(&next)?;
    assert_eq!(report.updated, vec!["content:ninja:natsu_dragneel"]);
    assert_eq!(bytes, std::fs::read(&path)?);
    let mut repo = SqliteCatalogue::open(&path)?;
    assert!(repo.apply_package(&next)?.conflicts.is_empty());
    assert_eq!(
        entry(&repo.get_content(&"ninja:natsu_dragneel".into())?.unwrap()).name,
        "Official revision"
    );
    Ok(())
}

#[test]
fn local_deletions_and_nullable_custom_evidence_survive_updates() -> AppResult<()> {
    let original = application::desktop::reference_catalogue()?;
    let mut repo = SqliteCatalogue::in_memory()?;
    repo.apply_package(&original)?;
    let mut docs = original.documents().to_vec();
    docs.retain(|s| serde_json::from_str::<Value>(s).unwrap()["id"] != "ninja:natsu_dragneel");
    let mut custom: Value = serde_json::from_str(&docs[0])?;
    custom["custom_evidence"] = json!({"unknown":null});
    docs[0] = custom.to_string();
    let mut assets = original.snapshot().assets.clone();
    assets
        .entity_assets
        .retain(|r| r.entity_id.0 != "ninja:natsu_dragneel");
    let local = ValidatedCatalogue::new(
        original.info().clone(),
        docs,
        original.stats_json().into(),
        assets,
    )?;
    repo.replace_catalogue(&local)?;
    let changes = repo.apply_package(&original)?;
    assert!(
        changes
            .conflicts
            .contains(&"content:ninja:natsu_dragneel".into())
    );
    assert!(repo.get_content(&"ninja:natsu_dragneel".into())?.is_none());
    let retained = serde_json::to_value(
        repo.get_content(&custom["id"].as_str().unwrap().into())?
            .unwrap(),
    )?;
    assert_eq!(retained["custom_evidence"], json!({"unknown":null}));
    Ok(())
}

#[test]
fn corrupted_package_never_touches_database_and_install_is_a_true_noop_on_repeat() -> AppResult<()>
{
    use sha2::{Digest, Sha256};
    let reference = application::desktop::reference_catalogue()?;
    let dir = tempfile::tempdir()?;
    let root = dir.path().join("package");
    let profile = dir.path().join("profile");
    std::fs::create_dir_all(&root)?;
    std::fs::create_dir_all(&profile)?;
    let doc = reference
        .documents()
        .iter()
        .find(|s| serde_json::from_str::<Value>(s).unwrap()["id"] == "ninja:natsu_dragneel")
        .unwrap();
    std::fs::write(root.join("ninja.json"), doc)?;
    std::fs::write(root.join("stats.json"), reference.stats_json())?;
    let mut assets = reference.snapshot().assets.clone();
    assets
        .assets
        .retain(|a| a.id.as_str() == "asset:natsu:portrait");
    assets
        .entity_assets
        .retain(|r| r.asset_id.as_str() == "asset:natsu:portrait");
    let relative = assets.assets[0].relative_path.as_str();
    let media = root.join("assets").join(relative);
    std::fs::create_dir_all(media.parent().unwrap())?;
    let original_media = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets")
            .join(relative),
    )?;
    std::fs::write(&media, &original_media)?;
    std::fs::write(root.join("assets.json"), serde_json::to_string(&assets)?)?;
    std::fs::write(root.join("catalogue.json"), json!({"schema_version":"0.1","pack_id":"test-update","pack_version":"1","content_files":["ninja.json"],"stats_file":"stats.json","assets_file":"assets.json"}).to_string())?;
    let files = [
        "catalogue.json".into(),
        "ninja.json".into(),
        "stats.json".into(),
        "assets.json".into(),
        format!("assets/{relative}"),
    ];
    let checksums: std::collections::BTreeMap<_, _> = files
        .into_iter()
        .map(|file: String| {
            let digest = format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(&file)).unwrap())
            );
            (file, digest)
        })
        .collect();
    std::fs::write(
        root.join("integrity.json"),
        json!({"files":checksums}).to_string(),
    )?;
    let database = profile.join("catalogue.sqlite");
    let user = profile.join("user-data.sqlite");
    std::fs::write(&user, b"user data must remain byte-identical")?;
    std::fs::write(&media, b"corrupted image")?;
    assert!(persistence::package::apply(&database, &root, &root.join("catalogue.json")).is_err());
    assert!(!database.exists());
    std::fs::write(&media, original_media)?;
    let first = persistence::package::apply(&database, &root, &root.join("catalogue.json"))?;
    assert!(first.added.contains(&"content:ninja:natsu_dragneel".into()));
    let before = std::fs::read(&database)?;
    let backups = std::fs::read_dir(&profile)?.count();
    let repeated = persistence::package::apply(&database, &root, &root.join("catalogue.json"))?;
    assert!(
        repeated.added.is_empty() && repeated.updated.is_empty() && repeated.conflicts.is_empty()
    );
    assert_eq!(std::fs::read(&database)?, before);
    assert_eq!(std::fs::read_dir(&profile)?.count(), backups);
    assert_eq!(
        std::fs::read(&user)?,
        b"user data must remain byte-identical"
    );
    Ok(())
}
