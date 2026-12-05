//! Backed-up upgrades of exact archived reference packs; custom content is preserved.
use application::{AppResult, catalogue::*, desktop::reference_catalogue, parse_content};
use persistence::SqliteCatalogue;
use std::path::Path;

fn legacy_documents() -> AppResult<Vec<domain::Content>> {
    serde_json::from_str::<Vec<serde_json::Value>>(include_str!(
        "../fixtures/reference-0.1.0.json"
    ))?
    .iter()
    .map(|v| parse_content(&v.to_string()))
    .collect()
}

pub fn repair_known_legacy(repo: &mut SqliteCatalogue, directory: &Path) -> AppResult<()> {
    let Some(snapshot) = repo.snapshot()? else {
        return Ok(());
    };
    if snapshot.info.id != "unlimited-ninja-reference" {
        return Ok(());
    }
    let replacement = reference_catalogue()?;
    let matches = match snapshot.info.version.as_str() {
        "0.1.0" => {
            snapshot.assets.assets.is_empty()
                && snapshot.assets.entity_assets.is_empty()
                && serde_json::to_value(&snapshot.contents)?
                    == serde_json::to_value(legacy_documents()?)?
                && serde_json::to_value(&snapshot.stats)?
                    == serde_json::to_value(application::mechanics::parse_stats(
                        &serde_json::from_str::<serde_json::Value>(include_str!(
                            "../fixtures/reference-0.2.0.json"
                        ))?["stats"]
                            .to_string(),
                    )?)?
        }
        "0.2.0" | "0.3.0" | "0.4.0" | "0.5.0" => {
            let frozen: serde_json::Value =
                serde_json::from_str(match snapshot.info.version.as_str() {
                    "0.5.0" => include_str!("../fixtures/reference-0.5.0.json"),
                    "0.4.0" => include_str!("../fixtures/reference-0.4.0.json"),
                    "0.3.0" => include_str!("../fixtures/reference-0.3.0.json"),
                    _ => include_str!("../fixtures/reference-0.2.0.json"),
                })?;
            let documents = frozen["documents"]
                .as_array()
                .ok_or("Invalid archived pack")?
                .iter()
                .map(|d| parse_content(&d.to_string()))
                .collect::<AppResult<Vec<_>>>()?;
            serde_json::to_value(&snapshot.contents)? == serde_json::to_value(documents)?
                && serde_json::to_value(&snapshot.assets)? == frozen["assets"]
                && serde_json::to_value(&snapshot.stats)?
                    == serde_json::to_value(application::mechanics::parse_stats(
                        &frozen["stats"].to_string(),
                    )?)?
        }
        _ => false,
    };
    if !matches {
        return Ok(());
    }
    // A unique backup, retained even if the subsequent import fails.
    repo.backup_with_reason(directory, "m4-1")?;
    import_catalogue(repo, &replacement)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reference_03_upgrade_preserves_backup_and_custom_edits() -> AppResult<()> {
        let frozen: serde_json::Value =
            serde_json::from_str(include_str!("../fixtures/reference-0.3.0.json"))?;
        for custom in [false, true] {
            let dir = tempfile::tempdir()?;
            let path = dir.path().join("catalogue.sqlite");
            let mut docs = frozen["documents"].as_array().unwrap().clone();
            if custom {
                docs[3]["name"] = "Custom Yin-Yang".into();
            }
            let pack = ValidatedCatalogue::new(
                PackInfo {
                    id: "unlimited-ninja-reference".into(),
                    version: "0.3.0".into(),
                },
                docs.iter().map(|v| v.to_string()).collect(),
                frozen["stats"].to_string(),
                parse_assets(&frozen["assets"].to_string())?,
            )?;
            let mut repo = SqliteCatalogue::open(&path)?;
            import_catalogue(&mut repo, &pack)?;
            repair_known_legacy(&mut repo, dir.path())?;
            drop(repo);
            let repo = SqliteCatalogue::open(&path)?;
            let snapshot = repo.snapshot()?.unwrap();
            assert_eq!(snapshot.contents.len(), if custom { 5 } else { 11 });
            assert_eq!(
                snapshot.info.version,
                if custom { "0.3.0" } else { "0.6.0" }
            );
            let backups = std::fs::read_dir(dir.path())?
                .filter_map(Result::ok)
                .filter(|f| {
                    f.file_name()
                        .to_string_lossy()
                        .starts_with("catalogue-before-")
                })
                .collect::<Vec<_>>();
            assert_eq!(backups.len(), if custom { 0 } else { 1 });
            if !custom {
                let backup = SqliteCatalogue::open(&backups[0].path())?;
                assert_eq!(backup.snapshot()?.unwrap().contents.len(), 5);
                assert_eq!(backup.snapshot()?.unwrap().info.version, "0.3.0");
                assert!(snapshot.stats.status("Wind Escape").is_some());
                let detail = application::desktop::catalogue_detail(
                    &repo,
                    ContentKind::EquipmentSetDefinition,
                    "equipment_set:izanami",
                )?
                .unwrap();
                assert!(
                    detail.player.variants[0].bonuses[2]
                        .display_text
                        .as_ref()
                        .unwrap()
                        .contains("Attack +21%")
                );
            }
        }
        Ok(())
    }
    fn frozen_04() -> AppResult<(serde_json::Value, ValidatedCatalogue)> {
        let frozen: serde_json::Value =
            serde_json::from_str(include_str!("../fixtures/reference-0.4.0.json"))?;
        let pack = ValidatedCatalogue::new(
            PackInfo {
                id: "unlimited-ninja-reference".into(),
                version: "0.4.0".into(),
            },
            frozen["documents"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.to_string())
                .collect(),
            frozen["stats"].to_string(),
            parse_assets(&frozen["assets"].to_string())?,
        )?;
        Ok((frozen, pack))
    }
    /// Replacing the exact archived packs applies the accepted Natsu corrections: +60 Power
    /// from the base talent and +150 Reflect Resistance in place of the old immunity record.
    fn assert_ledger_with_catalogue_corrections(
        mut before: serde_json::Value,
        mut after: serde_json::Value,
    ) {
        let old_rows = before.as_array_mut().unwrap();
        let mut power_corrections = 0;
        for row in old_rows {
            if row["source_effect_id"] == "effect:natsu:self_core"
                && row["stat_id"] == "stat:hp"
                && row["value"].as_f64() == Some(60.0)
            {
                row["stat_id"] = "stat:power".into();
                power_corrections += 1;
            }
        }
        assert_eq!(power_corrections, 1, "one corrected base talent entry");

        let rows = after.as_array_mut().unwrap();
        let count = rows.len();
        rows.retain(|row| {
            row["source_id"] != "ninja:natsu_dragneel"
                || row["stat_id"] != "stat:reflect_resistance"
                || row["value"].as_f64() != Some(150.0)
        });
        assert_eq!(
            count - rows.len(),
            1,
            "one migrated Reflect Resistance entry"
        );
        assert_eq!(before, after);
    }
    fn backups(dir: &Path) -> Vec<std::path::PathBuf> {
        std::fs::read_dir(dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|f| {
                f.file_name()
                    .to_string_lossy()
                    .starts_with("catalogue-before-")
            })
            .map(|f| f.path())
            .collect()
    }
    /// The 0.4.0 -> 0.5.0 step followed the earlier upgrades: exact archived pack, consistent
    /// backup first, full catalogue replacement; anything else is preserved untouched. It now
    /// lands directly on the current pack.
    #[test]
    fn reference_04_upgrade_adds_izanami_accessories_with_backup_and_is_idempotent() -> AppResult<()>
    {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let (_, pack) = frozen_04()?;
        assert_eq!(pack.documents().len(), 9);
        let mut repo = SqliteCatalogue::open(&path)?;
        import_catalogue(&mut repo, &pack)?;
        drop(repo);
        for _ in 0..2 {
            let repo = crate::open_catalogue(&path).unwrap();
            let snapshot = repo.snapshot()?.unwrap();
            assert_eq!(snapshot.info.version, "0.6.0");
            assert_eq!(snapshot.contents.len(), 11);
            assert_eq!(snapshot.assets.assets.len(), 68);
            let detail = application::desktop::catalogue_detail(
                &repo,
                ContentKind::AccessorySetDefinition,
                "accessory_set:izanami",
            )?
            .unwrap();
            assert_eq!(
                detail
                    .player
                    .variants
                    .iter()
                    .map(|v| v.stage.as_str())
                    .collect::<Vec<_>>(),
                ["BASE", "R1"]
            );
            assert!(snapshot.stats.status("status:chaotic_storm").is_some());
        }
        let found = backups(dir.path());
        assert_eq!(found.len(), 1, "exactly one backup, not repeated on reopen");
        let backup = SqliteCatalogue::open(&found[0])?.snapshot()?.unwrap();
        assert_eq!(backup.info.version, "0.4.0");
        assert_eq!(backup.contents.len(), 9);
        Ok(())
    }
    #[test]
    fn modified_04_content_stats_or_assets_are_preserved_without_backup() -> AppResult<()> {
        let (frozen, pack) = frozen_04()?;
        for change in ["document", "stats", "assets"] {
            let dir = tempfile::tempdir()?;
            let mut docs = pack.documents().to_vec();
            let mut stats = frozen["stats"].clone();
            let mut assets = pack.snapshot().assets.clone();
            match change {
                "document" => {
                    let mut d: serde_json::Value = serde_json::from_str(&docs[3])?;
                    d["name"] = "Custom Yin-Yang".into();
                    docs[3] = d.to_string();
                }
                "stats" => stats["stats"][0]["display_name"] = "Custom Force".into(),
                _ => assets.assets[0].media_type = "image/webp".into(),
            }
            let custom =
                ValidatedCatalogue::new(pack.info().clone(), docs, stats.to_string(), assets)?;
            let mut repo = SqliteCatalogue::in_memory()?;
            import_catalogue(&mut repo, &custom)?;
            repair_known_legacy(&mut repo, dir.path())?;
            let snapshot = repo.snapshot()?.unwrap();
            assert_eq!(snapshot.info.version, "0.4.0", "{change}");
            assert_eq!(snapshot.contents.len(), 9, "{change}");
            assert!(backups(dir.path()).is_empty(), "{change}");
        }
        // A newer or unrelated pack is never replaced either.
        let dir = tempfile::tempdir()?;
        let mut repo = SqliteCatalogue::in_memory()?;
        import_catalogue(&mut repo, &reference_catalogue()?)?;
        repair_known_legacy(&mut repo, dir.path())?;
        assert_eq!(repo.snapshot()?.unwrap().info.version, "0.6.0");
        assert!(backups(dir.path()).is_empty());
        Ok(())
    }
    #[test]
    fn backup_failure_leaves_04_catalogue_untouched() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let (_, pack) = frozen_04()?;
        let mut repo = SqliteCatalogue::in_memory()?;
        import_catalogue(&mut repo, &pack)?;
        assert!(repair_known_legacy(&mut repo, &dir.path().join("missing")).is_err());
        let snapshot = repo.snapshot()?.unwrap();
        assert_eq!(snapshot.info.version, "0.4.0");
        assert_eq!(snapshot.contents.len(), 9);
        Ok(())
    }
    fn frozen_05() -> AppResult<(serde_json::Value, ValidatedCatalogue)> {
        let frozen: serde_json::Value =
            serde_json::from_str(include_str!("../fixtures/reference-0.5.0.json"))?;
        let pack = ValidatedCatalogue::new(
            PackInfo {
                id: "unlimited-ninja-reference".into(),
                version: "0.5.0".into(),
            },
            frozen["documents"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.to_string())
                .collect(),
            frozen["stats"].to_string(),
            parse_assets(&frozen["assets"].to_string())?,
        )?;
        Ok((frozen, pack))
    }
    /// The archived 0.5.0 pack is the state that shipped before Jigen, the normal-attack
    /// concept, the 57 new assets and the Senju WebP correction.
    #[test]
    fn frozen_05_is_the_previous_shipped_pack() -> AppResult<()> {
        let (frozen, pack) = frozen_05()?;
        assert_eq!(pack.documents().len(), 10);
        assert_eq!(pack.snapshot().assets.assets.len(), 11);
        assert_eq!(pack.snapshot().assets.entity_assets.len(), 11);
        let senju = &pack.snapshot().assets.assets;
        assert_eq!(
            senju
                .iter()
                .filter(|a| a.relative_path.as_str().ends_with("senju-ring.jpg")
                    && a.media_type == "image/jpeg")
                .count(),
            1
        );
        assert!(
            frozen["documents"]
                .as_array()
                .unwrap()
                .iter()
                .all(|d| d["id"] != "ninja:otsutsuki_jigen")
        );
        Ok(())
    }
    /// The 0.5.0 -> 0.6.0 step: exact archived pack, consistent backup first, full transactional
    /// replacement, idempotent on reopen.
    #[test]
    fn reference_05_upgrade_adds_jigen_and_assets_with_backup_and_is_idempotent() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let (_, pack) = frozen_05()?;
        let mut repo = SqliteCatalogue::open(&path)?;
        import_catalogue(&mut repo, &pack)?;
        drop(repo);
        for _ in 0..2 {
            let repo = crate::open_catalogue(&path).unwrap();
            let snapshot = repo.snapshot()?.unwrap();
            assert_eq!(snapshot.info.version, "0.6.0");
            assert_eq!(snapshot.contents.len(), 11);
            assert_eq!(snapshot.assets.assets.len(), 68);
            assert_eq!(snapshot.assets.entity_assets.len(), 68);
            assert!(
                snapshot
                    .stats
                    .stats
                    .iter()
                    .any(|s| s.id.0 == "stat:reflect_resistance")
            );
            assert!(
                snapshot
                    .assets
                    .assets
                    .iter()
                    .filter(|a| a.id.as_str().starts_with("asset:senju:"))
                    .all(|a| a.relative_path.as_str().ends_with(".webp")
                        && a.media_type == "image/webp")
            );
            let jigen = application::desktop::catalogue_detail(
                &repo,
                ContentKind::NinjaDefinition,
                "ninja:otsutsuki_jigen",
            )?
            .unwrap();
            assert_eq!(jigen.name, "Otsutsuki Jigen");
        }
        let found = backups(dir.path());
        assert_eq!(found.len(), 1, "exactly one backup, not repeated on reopen");
        let backup = SqliteCatalogue::open(&found[0])?.snapshot()?.unwrap();
        assert_eq!(backup.info.version, "0.5.0");
        assert_eq!(backup.contents.len(), 10);
        assert_eq!(backup.assets.assets.len(), 11);
        Ok(())
    }
    #[test]
    fn modified_05_content_stats_or_assets_are_preserved_without_backup() -> AppResult<()> {
        let (frozen, pack) = frozen_05()?;
        for change in ["document", "stats", "assets"] {
            let dir = tempfile::tempdir()?;
            let mut docs = pack.documents().to_vec();
            let mut stats = frozen["stats"].clone();
            let mut assets = pack.snapshot().assets.clone();
            match change {
                "document" => {
                    let mut d: serde_json::Value = serde_json::from_str(&docs[3])?;
                    d["name"] = "Custom Yin-Yang".into();
                    docs[3] = d.to_string();
                }
                "stats" => stats["stats"][0]["display_name"] = "Custom Force".into(),
                _ => assets.assets[0].media_type = "image/webp".into(),
            }
            let custom =
                ValidatedCatalogue::new(pack.info().clone(), docs, stats.to_string(), assets)?;
            let mut repo = SqliteCatalogue::in_memory()?;
            import_catalogue(&mut repo, &custom)?;
            repair_known_legacy(&mut repo, dir.path())?;
            let snapshot = repo.snapshot()?.unwrap();
            assert_eq!(snapshot.info.version, "0.5.0", "{change}");
            assert_eq!(snapshot.contents.len(), 10, "{change}");
            assert_eq!(snapshot.assets.assets.len(), 11, "{change}");
            assert!(backups(dir.path()).is_empty(), "{change}");
        }
        Ok(())
    }
    #[test]
    fn backup_failure_leaves_05_catalogue_untouched() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let (_, pack) = frozen_05()?;
        let mut repo = SqliteCatalogue::in_memory()?;
        import_catalogue(&mut repo, &pack)?;
        assert!(repair_known_legacy(&mut repo, &dir.path().join("missing")).is_err());
        let snapshot = repo.snapshot()?.unwrap();
        assert_eq!(snapshot.info.version, "0.5.0");
        assert_eq!(snapshot.contents.len(), 10);
        assert_eq!(snapshot.assets.assets.len(), 11);
        Ok(())
    }
    fn previous_pack() -> AppResult<ValidatedCatalogue> {
        let frozen: serde_json::Value =
            serde_json::from_str(include_str!("../fixtures/reference-0.2.0.json"))?;
        ValidatedCatalogue::new(
            PackInfo {
                id: "unlimited-ninja-reference".into(),
                version: "0.2.0".into(),
            },
            frozen["documents"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.to_string())
                .collect(),
            frozen["stats"].to_string(),
            parse_assets(&frozen["assets"].to_string())?,
        )
    }
    #[test]
    fn reference_02_upgrade_backs_up_preserves_ledger_and_reopens_variants() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let mut repo = SqliteCatalogue::open(&path)?;
        import_catalogue(&mut repo, &previous_pack()?)?;
        let before =
            serde_json::to_value(application::desktop::evaluate_demonstration(&repo)?.ledger)?;
        drop(repo);
        for _ in 0..2 {
            let repo = crate::open_catalogue(&path).unwrap();
            assert_eq!(repo.snapshot()?.unwrap().info.version, "0.6.0");
            let d = application::desktop::catalogue_detail(
                &repo,
                ContentKind::EquipmentSetDefinition,
                "equipment_set:yin_yang",
            )?
            .unwrap();
            assert_eq!(d.player.variants.len(), 2);
            assert_eq!(d.player.variants[0].pieces[0].stats[0].value, "78500");
            assert!(d.player.variants[0].bonuses[0].source_text.is_some());
            assert_ledger_with_catalogue_corrections(
                before.clone(),
                serde_json::to_value(application::desktop::evaluate_demonstration(&repo)?.ledger)?,
            );
        }
        let backups = std::fs::read_dir(dir.path())?
            .filter_map(Result::ok)
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("catalogue-before-")
            })
            .collect::<Vec<_>>();
        assert_eq!(backups.len(), 1);
        assert_eq!(
            SqliteCatalogue::open(&backups[0].path())?
                .snapshot()?
                .unwrap()
                .info
                .version,
            "0.2.0"
        );
        Ok(())
    }
    #[test]
    fn changed_02_originals_assets_and_backup_failure_prevent_replacement() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let old = previous_pack()?;
        for changed_asset in [false, true] {
            let mut docs = old.documents().to_vec();
            let mut assets = old.snapshot().assets.clone();
            if changed_asset {
                assets.assets[0].media_type = "image/webp".into();
            } else {
                let mut d: serde_json::Value = serde_json::from_str(&docs[4])?;
                d["pair_bonuses"][0]["source_text"] = "Custom original".into();
                docs[4] = d.to_string();
            }
            let custom =
                ValidatedCatalogue::new(old.info().clone(), docs, old.stats_json().into(), assets)?;
            let mut repo = SqliteCatalogue::in_memory()?;
            import_catalogue(&mut repo, &custom)?;
            repair_known_legacy(&mut repo, dir.path())?;
            assert_eq!(repo.snapshot()?.unwrap().info.version, "0.2.0");
        }
        let mut repo = SqliteCatalogue::in_memory()?;
        import_catalogue(&mut repo, &old)?;
        assert!(repair_known_legacy(&mut repo, &dir.path().join("missing")).is_err());
        assert_eq!(repo.snapshot()?.unwrap().info.version, "0.2.0");
        assert_eq!(std::fs::read_dir(dir.path())?.count(), 0);
        Ok(())
    }
    fn old_pack() -> AppResult<ValidatedCatalogue> {
        ValidatedCatalogue::new(
            PackInfo {
                id: "unlimited-ninja-reference".into(),
                version: "0.1.0".into(),
            },
            serde_json::from_str::<Vec<serde_json::Value>>(include_str!(
                "../fixtures/reference-0.1.0.json"
            ))?
            .iter()
            .map(|v| v.to_string())
            .collect(),
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../fixtures/reference-0.2.0.json"
            ))?["stats"]
                .to_string(),
            Default::default(),
        )
    }
    #[test]
    fn legacy_repair_is_backed_up_and_survives_restart() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let mut repo = SqliteCatalogue::open(&path)?;
        import_catalogue(&mut repo, &old_pack()?)?;
        let before =
            serde_json::to_value(application::desktop::evaluate_demonstration(&repo)?.ledger)?;
        drop(repo);
        let repo = crate::open_catalogue(&path).unwrap();
        assert_eq!(repo.snapshot()?.unwrap().assets.assets.len(), 68);
        assert_ledger_with_catalogue_corrections(
            before,
            serde_json::to_value(application::desktop::evaluate_demonstration(&repo)?.ledger)?,
        );
        drop(repo);
        let files = std::fs::read_dir(dir.path())?.collect::<Result<Vec<_>, _>>()?;
        let backups: Vec<_> = files
            .iter()
            .filter(|f| {
                f.file_name()
                    .to_string_lossy()
                    .starts_with("catalogue-before-")
            })
            .collect();
        assert_eq!(backups.len(), 1);
        let backup = SqliteCatalogue::open(&backups[0].path())?;
        assert_eq!(backup.snapshot()?.unwrap().info.version, "0.1.0");
        let repo = crate::open_catalogue(&path).unwrap();
        let d = application::desktop::catalogue_detail(
            &repo,
            ContentKind::NinjaDefinition,
            "ninja:natsu_dragneel",
        )?
        .unwrap();
        assert_eq!(d.player.prose.len(), 5);
        assert!(d.player.prose.iter().all(|p| p.original.is_some()));
        assert_eq!(std::fs::read_dir(dir.path())?.count(), files.len());
        Ok(())
    }
    #[test]
    fn modified_legacy_pack_is_not_replaced() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let old = old_pack()?;
        let mut documents = old.documents().to_vec();
        let mut edited: serde_json::Value = serde_json::from_str(&documents[0])?;
        edited["name"] = "Custom Natsu".into();
        documents[0] = edited.to_string();
        let custom = ValidatedCatalogue::new(
            old.info().clone(),
            documents,
            old.stats_json().into(),
            Default::default(),
        )?;
        let mut repo = SqliteCatalogue::in_memory()?;
        import_catalogue(&mut repo, &custom)?;
        repair_known_legacy(&mut repo, dir.path())?;
        assert_eq!(repo.snapshot()?.unwrap().info.version, "0.1.0");
        assert_eq!(std::fs::read_dir(dir.path())?.count(), 0);
        Ok(())
    }
    #[test]
    fn backup_failure_leaves_legacy_catalogue_untouched() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let mut repo = SqliteCatalogue::in_memory()?;
        import_catalogue(&mut repo, &old_pack()?)?;
        assert!(repair_known_legacy(&mut repo, &dir.path().join("missing")).is_err());
        assert_eq!(repo.snapshot()?.unwrap().info.version, "0.1.0");
        assert!(repo.snapshot()?.unwrap().assets.assets.is_empty());
        Ok(())
    }
}
