//! One-time repair of the exact shipped 0.1.0 pack, never a general datapack updater.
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
    if snapshot.info.id != "unlimited-ninja-reference"
        || snapshot.info.version != "0.1.0"
        || !snapshot.assets.assets.is_empty()
        || !snapshot.assets.entity_assets.is_empty()
    {
        return Ok(());
    }
    let replacement = reference_catalogue()?;
    if serde_json::to_value(&snapshot.contents)? != serde_json::to_value(legacy_documents()?)?
        || serde_json::to_value(&snapshot.stats)?
            != serde_json::to_value(&replacement.snapshot().stats)?
    {
        return Ok(());
    }
    // Reserve a unique backup path; retain it even if the subsequent import fails.
    let file = tempfile::Builder::new()
        .prefix("catalogue-before-m4-1-")
        .suffix(".sqlite")
        .tempfile_in(directory)?;
    repo.backup_to(file.path())?;
    file.keep()?;
    import_catalogue(repo, &replacement)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn old_pack() -> AppResult<ValidatedCatalogue> {
        let current = reference_catalogue()?;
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
            current.stats_json().into(),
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
        assert_eq!(repo.snapshot()?.unwrap().assets.assets.len(), 11);
        assert_eq!(
            before,
            serde_json::to_value(application::desktop::evaluate_demonstration(&repo)?.ledger)?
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
