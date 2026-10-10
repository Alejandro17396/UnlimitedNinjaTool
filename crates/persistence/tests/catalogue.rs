use application::{AppResult, catalogue::*, evaluate_case, load_case, load_content};
use domain::*;
use persistence::SqliteCatalogue;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn pack() -> ValidatedCatalogue {
    load_catalogue(&root(), &root().join("data/catalogue.json")).unwrap()
}
fn assets_pack() -> ValidatedCatalogue {
    let original = pack();
    let assets = parse_assets(&json!({"schema_version":"0.1","assets":[
        {"id":"asset:portrait","relative_path":"arbitrary/file.png","media_type":"image/png"},
        {"id":"asset:stats","relative_path":"arbitrary/stats.webp","media_type":"image/webp"},
        {"id":"asset:preview","relative_path":"arbitrary/preview.gif","media_type":"image/gif"},
        {"id":"asset:video","relative_path":"arbitrary/preview.webm","media_type":"video/webm"}
    ],"entity_assets":[
        {"entity_id":"ninja:natsu_dragneel","role":"PORTRAIT","asset_id":"asset:portrait"},
        {"entity_id":"ninja:natsu_dragneel","role":"STATS_CARD","asset_id":"asset:stats"},
        {"entity_id":"ninja:natsu_dragneel","role":"SKILL_PREVIEW","asset_id":"asset:preview"},
        {"entity_id":"ninja:natsu_dragneel","role":"SKILL_PREVIEW","asset_id":"asset:video"},
        {"entity_id":"equipment_piece:yin_yang_scroll","role":"ITEM_IMAGE","asset_id":"asset:portrait"},
        {"entity_id":"accessory_piece:senju_ring","role":"ITEM_IMAGE","asset_id":"asset:portrait"}
    ]}).to_string()).unwrap();
    ValidatedCatalogue::new(
        original.info().clone(),
        original.documents().to_vec(),
        original.stats_json().into(),
        assets,
    )
    .unwrap()
}
fn snapshot(repo: &impl CatalogueRepository) -> Value {
    serde_json::to_value(repo.snapshot().unwrap().unwrap()).unwrap()
}

#[test]
fn disk_import_reopen_and_repeat_preserve_all_five_documents() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let pack = pack();
    {
        let mut repo = SqliteCatalogue::open(&path)?;
        assert!(repo.snapshot()?.is_none());
        assert!(repo.list()?.is_empty());
        import_catalogue(&mut repo, &pack)?;
    }
    let mut repo = SqliteCatalogue::open(&path)?;
    let before = snapshot(&repo);
    assert_eq!(repo.list()?.len(), 11);
    for expected in &pack.snapshot().contents {
        let actual = repo.get_content(&entry(expected).id)?.unwrap();
        assert_eq!(
            serde_json::to_value(actual)?,
            serde_json::to_value(expected)?
        );
    }
    assert!(repo.get_content(&"ninja:missing".into())?.is_none());
    import_catalogue(&mut repo, &pack)?;
    assert_eq!(before, snapshot(&repo));
    let connection = Connection::open(&path)?;
    let count: i64 =
        connection.query_row("SELECT count(*) FROM catalogue_migrations", [], |r| {
            r.get(0)
        })?;
    assert_eq!(count, 5);
    Ok(())
}
#[test]
fn every_case_has_exact_result_and_ordered_ledger_parity_after_reopening() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let seed = pack();
    {
        let mut repo = SqliteCatalogue::open(&path)?;
        import_catalogue(&mut repo, &seed)?;
    }
    let repo = SqliteCatalogue::open(&path)?;
    for path in [
        "static/natsu_aw2_replacement.json",
        "static/nezuko_nature_targeting.json",
        "static/senju_full_set.json",
        "static/yin_yang_full_set_genjutsu.json",
        "resolution/shodai_aw3_cancels_aw2.json",
    ] {
        let mut case = load_case(&root().join("data/tests").join(path))?;
        let legacy_result = evaluate_case(&root(), &case)?;
        let id = entry(&load_content(&root().join(&case.definition))?).id;
        let content = seed
            .snapshot()
            .contents
            .iter()
            .find(|c| entry(c).id == id)
            .unwrap();
        let json_result =
            application::evaluate_content_case(content, &seed.snapshot().stats, &case)?;
        // The legacy fixture keeps its old CC descriptors/IDs, while the runtime seed uses
        // the generated contract. Neither may change static totals or the ordered ledger.
        assert_eq!(
            serde_json::to_value(&legacy_result.totals)?,
            serde_json::to_value(&json_result.totals)?,
            "{path}"
        );
        assert_eq!(
            serde_json::to_string(&legacy_result.ledger)?,
            serde_json::to_string(&json_result.ledger)?,
            "{path}"
        );
        case.definition = "this/file/does/not/exist.json".into();
        let stored_result = evaluate_repository_case(&repo, &id, &case)?;
        assert!(case.failures(&stored_result).is_empty());
        assert_eq!(
            serde_json::to_string(&stored_result.ledger)?,
            serde_json::to_string(&json_result.ledger)?,
            "{path}"
        );
        assert_eq!(
            serde_json::to_value(stored_result)?,
            serde_json::to_value(json_result)?,
            "{path}"
        );
    }
    Ok(())
}
#[test]
fn assets_round_trip_without_files_or_blob_columns() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let pack = assets_pack();
    {
        let mut repo = SqliteCatalogue::open(&path)?;
        import_catalogue(&mut repo, &pack)?;
    }
    let repo = SqliteCatalogue::open(&path)?;
    assert_eq!(repo.snapshot()?.unwrap().assets, pack.snapshot().assets);
    let conn = Connection::open(&path)?;
    let mut stmt = conn.prepare("SELECT type FROM pragma_table_info('catalogue_assets')")?;
    let types = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    assert_eq!(types, vec!["TEXT", "TEXT", "TEXT", "INTEGER"]);
    assert!(!dir.path().join("arbitrary").exists());
    Ok(())
}
#[test]
fn sql_failure_mid_import_rolls_back_content_assets_and_pack_metadata() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = SqliteCatalogue::open(&path)?;
    import_catalogue(&mut repo, &pack())?;
    let before = snapshot(&repo);
    let connection = Connection::open(&path)?;
    connection.execute_batch("CREATE TRIGGER fail_import BEFORE INSERT ON catalogue_assets BEGIN SELECT RAISE(ABORT, 'injected write failure'); END;")?;
    let result = import_catalogue(&mut repo, &assets_pack());
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("injected write failure")
    );
    assert_eq!(before, snapshot(&repo));
    connection.execute_batch("DROP TRIGGER fail_import")?;
    import_catalogue(&mut repo, &assets_pack())?;
    assert_eq!(repo.snapshot()?.unwrap().assets.assets.len(), 4);
    Ok(())
}
#[test]
fn full_snapshot_replacement_preserves_unrelated_user_data() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = SqliteCatalogue::open(&path)?;
    import_catalogue(&mut repo, &assets_pack())?;
    let conn = Connection::open(&path)?;
    conn.execute_batch("CREATE TABLE user_notes(id INTEGER PRIMARY KEY, note TEXT); INSERT INTO user_notes VALUES(1,'keep me');")?;
    let original = pack();
    let reduced = ValidatedCatalogue::new(
        PackInfo {
            id: "smaller".into(),
            version: "2".into(),
        },
        vec![original.documents()[0].clone()],
        original.stats_json().into(),
        AssetManifest::default(),
    )?;
    import_catalogue(&mut repo, &reduced)?;
    assert_eq!(repo.list()?.len(), 1);
    assert!(repo.snapshot()?.unwrap().assets.assets.is_empty());
    let note: String = conn.query_row("SELECT note FROM user_notes", [], |r| r.get(0))?;
    assert_eq!(note, "keep me");
    assert_eq!(repo.snapshot()?.unwrap().info.version, "2");
    Ok(())
}
#[test]
fn newer_or_modified_migration_history_is_rejected_without_writing() -> AppResult<()> {
    for newer in [true, false] {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        {
            let mut repo = SqliteCatalogue::open(&path)?;
            import_catalogue(&mut repo, &pack())?;
        }
        let conn = Connection::open(&path)?;
        if newer {
            conn.execute("INSERT INTO catalogue_migrations VALUES (6,'future')", [])?;
        } else {
            conn.execute(
                "UPDATE catalogue_migrations SET sql='modified' WHERE version=1",
                [],
            )?;
        }
        assert!(SqliteCatalogue::open(&path).is_err());
        let count: i64 =
            conn.query_row("SELECT count(*) FROM catalogue_content", [], |r| r.get(0))?;
        assert_eq!(count, 11);
    }
    Ok(())
}
#[test]
fn failed_initial_migration_leaves_no_partial_tables_or_history() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let conn = Connection::open(&path)?;
    conn.execute_batch("CREATE TABLE catalogue_assets (existing TEXT)")?;
    assert!(SqliteCatalogue::open(&path).is_err());
    let mut stmt =
        conn.prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")?;
    let names = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    assert_eq!(names, vec!["catalogue_assets"]);
    Ok(())
}
#[test]
fn changed_asset_path_keeps_stable_id_and_refs_after_reimport() -> AppResult<()> {
    let mut repo = SqliteCatalogue::in_memory()?;
    let original = assets_pack();
    import_catalogue(&mut repo, &original)?;
    let mut assets = original.snapshot().assets.clone();
    assets.assets[0].relative_path = "moved/new.png".to_owned().try_into()?;
    let update = ValidatedCatalogue::new(
        original.info().clone(),
        original.documents().to_vec(),
        original.stats_json().into(),
        assets,
    )?;
    import_catalogue(&mut repo, &update)?;
    let stored = repo.snapshot()?.unwrap();
    assert_eq!(
        stored.assets.entity_assets,
        original.snapshot().assets.entity_assets
    );
    assert_eq!(
        stored.assets.assets[0].id,
        original.snapshot().assets.assets[0].id
    );
    assert_eq!(
        stored.assets.assets[0].relative_path.as_str(),
        "moved/new.png"
    );
    Ok(())
}

#[test]
fn player_content_and_assets_survive_import_reimport_and_reopen() -> AppResult<()> {
    use application::desktop::catalogue_detail;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let seed = pack();
    for _ in 0..2 {
        let mut repo = SqliteCatalogue::open(&path)?;
        import_catalogue(&mut repo, &seed)?;
        drop(repo);
        let repo = SqliteCatalogue::open(&path)?;
        let n =
            catalogue_detail(&repo, ContentKind::NinjaDefinition, "ninja:natsu_dragneel")?.unwrap();
        for (label, value, growth) in [
            ("Force", "24500", 24.5),
            ("Chakra", "46000", 46.0),
            ("Agility", "44500", 44.5),
            ("Power", "400000", 40.0),
        ] {
            let f = n.player.facts.iter().find(|f| f.label == label).unwrap();
            assert_eq!(f.value, value);
            assert_eq!(f.growth, Some(growth));
        }
        for (label, value) in [
            ("Combat Type", "Genjutsu"),
            ("Role / Formation", "Support"),
            ("Rating", "SSR"),
            ("Catalog Source", "Other"),
        ] {
            assert_eq!(
                n.player
                    .facts
                    .iter()
                    .find(|f| f.label == label)
                    .unwrap()
                    .value,
                value
            );
        }
        assert_eq!(n.assets.len(), 3);
        for (id, count) in [
            ("ninja:natsu_dragneel", 5),
            ("ninja:kamado_nezuko", 3),
            ("ninja:shodai_hokage", 5),
        ] {
            let d = catalogue_detail(&repo, ContentKind::NinjaDefinition, id)?.unwrap();
            assert_eq!(d.player.prose.len(), count);
            assert!(
                d.player
                    .prose
                    .iter()
                    .all(|p| p.original.as_ref().is_some_and(|s| !s.text.is_empty()))
            );
            let expected = seed
                .snapshot()
                .contents
                .iter()
                .find(|c| entry(c).id.0 == id)
                .unwrap();
            assert_eq!(
                serde_json::to_value(repo.get_content(&id.into())?.unwrap())?,
                serde_json::to_value(expected)?
            );
        }
        let senju = catalogue_detail(
            &repo,
            ContentKind::AccessorySetDefinition,
            "accessory_set:senju",
        )?
        .unwrap();
        assert_eq!(senju.assets.len(), 8);
        assert!(!serde_json::to_string(&senju.player)?.contains("UNSPECIFIED"));
    }
    Ok(())
}
