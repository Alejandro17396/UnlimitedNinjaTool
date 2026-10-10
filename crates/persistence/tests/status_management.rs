use application::{AppResult, catalogue::*, desktop::reference_catalogue, status_management::*};
use persistence::SqliteCatalogue;

#[test]
fn edited_original_help_survives_restart_and_backup_restoration() -> AppResult<()> {
    for id in ["status:seal", "guide:attack-reduction"] {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("catalogue.sqlite");
        let mut repo = SqliteCatalogue::open(&path)?;
        import_catalogue(&mut repo, &reference_catalogue()?)?;
        let stored = repo.stored_catalogue()?.unwrap();
        let original = list(&stored)?.into_iter().find(|s| s.id == id).unwrap();
        let before = repo.backup_with_reason(dir.path(), "edit")?;
        let draft = StatusDraft {
            base_revision: stored.revision,
            target_id: Some(original.id.clone()),
            id: original.id.clone(),
            name: original.name,
            description: "Edited Seal: {value}%.".into(),
            category: original.category,
            aliases: original.aliases,
            default_magnitude: Some(45.0),
            removal_policy: original.removal_policy,
            icon: None,
            builtin_icon: original.builtin_icon.clone(),
        };
        let plan = plan_save(&draft, &stored).unwrap();
        repo.write_runtime(plan.expected_revision, &plan.catalogue, &plan.states)?;
        let edited = repo.backup_with_reason(dir.path(), "edit")?;
        drop(repo);
        let mut repo = SqliteCatalogue::open(&path)?;
        let check = |repo: &SqliteCatalogue| -> AppResult<()> {
            let stored = repo.stored_catalogue()?.unwrap();
            let e = list(&stored)?
                .into_iter()
                .find(|s| s.id == draft.id)
                .unwrap();
            assert!(!e.custom && e.edited);
            assert_eq!(e.description, draft.description);
            assert_eq!(e.builtin_icon, original.builtin_icon);
            assert_eq!(e.default_magnitude, Some(45.0));
            assert_eq!(
                stored
                    .validate()?
                    .snapshot()
                    .stats
                    .status(&draft.id)
                    .unwrap()
                    .control_function,
                reference_catalogue()?
                    .snapshot()
                    .stats
                    .status(&draft.id)
                    .and_then(|s| s.control_function)
            );
            Ok(())
        };
        check(&repo)?;
        repo.restore_from(&before, dir.path())?;
        assert!(
            !list(&repo.stored_catalogue()?.unwrap())?
                .into_iter()
                .find(|s| s.id == draft.id)
                .unwrap()
                .edited
        );
        repo.restore_from(&edited, dir.path())?;
        check(&repo)?;
    }
    Ok(())
}

#[test]
fn statuses_survive_restart_edits_deletion_and_both_backup_restores() -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("catalogue.sqlite");
    let mut repo = SqliteCatalogue::open(&path)?;
    import_catalogue(&mut repo, &reference_catalogue()?)?;
    let before = repo.backup_with_reason(dir.path(), "create")?;
    let stored = repo.stored_catalogue()?.unwrap();
    let mut draft = StatusDraft {
        base_revision: stored.revision,
        target_id: None,
        id: "status:custom_stormveil".into(),
        name: "Stormveil".into(),
        category: "DEBUFF".into(),
        description: "Reduces Speed by {value}%.".into(),
        aliases: vec!["Storm Veil".into()],
        default_magnitude: Some(30.0),
        removal_policy: None,
        icon: None,
        builtin_icon: None,
    };
    let plan = plan_save(&draft, &stored).unwrap();
    repo.write_runtime(plan.expected_revision, &plan.catalogue, &plan.states)?;
    let with_status = repo.backup_with_reason(dir.path(), "edit")?;
    drop(repo);
    let mut repo = SqliteCatalogue::open(&path)?;
    let stored = repo.stored_catalogue()?.unwrap();
    let state = list(&stored)?
        .into_iter()
        .find(|s| s.id == draft.id)
        .unwrap();
    assert_eq!(state.default_magnitude, Some(30.0));
    assert_eq!(state.aliases, vec!["Storm Veil"]);
    draft.base_revision = stored.revision;
    draft.target_id = Some(draft.id.clone());
    draft.default_magnitude = Some(45.0);
    let p = plan_save(&draft, &stored).unwrap();
    repo.write_runtime(p.expected_revision, &p.catalogue, &p.states)?;
    let stored = repo.stored_catalogue()?.unwrap();
    assert_eq!(
        list(&stored)?
            .iter()
            .find(|s| s.custom)
            .unwrap()
            .default_magnitude,
        Some(45.0)
    );
    let p = plan_delete(&stored, &draft.id, stored.revision).unwrap();
    repo.write_runtime(p.expected_revision, &p.catalogue, &p.states)?;
    assert!(
        list(&repo.stored_catalogue()?.unwrap())?
            .iter()
            .all(|s| !s.custom)
    );
    repo.restore_from(&with_status, dir.path())?;
    assert_eq!(
        list(&repo.stored_catalogue()?.unwrap())?
            .iter()
            .find(|s| s.custom)
            .unwrap()
            .default_magnitude,
        Some(30.0)
    );
    repo.restore_from(&before, dir.path())?;
    assert!(
        list(&repo.stored_catalogue()?.unwrap())?
            .iter()
            .all(|s| !s.custom)
    );
    Ok(())
}
