//! Game Data Manager over IPC, first milestone: read-only. Its only command is the Audit. No
//! command of this module (or of any other) creates, edits, archives, imports or deletes catalogue
//! content; the runtime write path (`GeneratorState::write_catalogue`) is prepared but not exposed.
use crate::{ApiError, DesktopState, UserDataState, media::MediaRoot};
use application::{
    catalogue::{InMemoryCatalogue, import_catalogue},
    catalogue_audit::{
        AuditInput, AuditReport, MediaFiles, MediaProbe, MediaRoots, UserDataAudit, audit,
        audit_user_data,
    },
    desktop::reference_catalogue,
};
use domain::AssetRelativePath;

/// Media roots that could not be resolved: every registered file is reported as unusable.
struct NoRoots(String);
impl MediaFiles for NoRoots {
    fn probe(&self, _: &AssetRelativePath) -> MediaProbe {
        MediaProbe::Unreadable(format!("media roots unavailable: {}", self.0))
    }
    fn installed_files(&self) -> Option<Vec<String>> {
        None
    }
}

/// The Audit of the catalogue as it is stored now. Reads the catalogue (unvalidated, so a catalogue
/// that no longer validates is still reported), the package baseline, the media roots (header
/// bytes only) and the user data (only to describe what no longer resolves). Writes nothing.
pub(crate) fn run_audit(
    catalogue: &DesktopState,
    user: &UserDataState,
    roots: &MediaRoot,
) -> Result<AuditReport, ApiError> {
    let (stored, baseline) = catalogue.with(|repository| {
        let stored = repository
            .stored_catalogue()
            .map_err(ApiError::from_read)?
            .ok_or_else(|| ApiError::unavailable("Catalogue has not been imported"))?;
        let baseline = repository
            .package_baseline(&stored.info.id)
            .map_err(ApiError::from_read)?;
        Ok((stored, baseline))
    })?;
    let seed = reference_catalogue()
        .map_err(ApiError::from_read)?
        .snapshot()
        .clone();
    // Saved user data is described against the stored catalogue (when it validates), without
    // holding the catalogue's lock.
    let user_data = match stored.validate() {
        Ok(validated) => {
            let mut current = InMemoryCatalogue::default();
            import_catalogue(&mut current, &validated).map_err(ApiError::from_read)?;
            match user.with(|u| audit_user_data(&current, &*u).map_err(ApiError::from_read)) {
                Ok(issues) => UserDataAudit::Checked(issues),
                Err(e) => UserDataAudit::Unavailable(e.message),
            }
        }
        Err(_) => UserDataAudit::Unavailable(
            "the stored catalogue does not validate (see its errors)".into(),
        ),
    };
    let report = |media: &dyn MediaFiles| {
        audit(&AuditInput {
            stored: &stored,
            baseline: baseline.as_ref(),
            seed: Some(&seed),
            media,
            user_data: &user_data,
        })
    };
    Ok(match &roots.0 {
        Ok(list) => report(&MediaRoots::new(list.clone(), roots.1)),
        Err(e) => report(&NoRoots(e.clone())),
    })
}

#[tauri::command]
pub async fn audit_catalogue(
    catalogue: tauri::State<'_, DesktopState>,
    user: tauri::State<'_, UserDataState>,
    roots: tauri::State<'_, MediaRoot>,
) -> Result<AuditReport, ApiError> {
    let (catalogue, user) = (catalogue.inner().clone(), user.inner().clone());
    let roots = MediaRoot(roots.0.clone(), roots.1);
    tauri::async_runtime::spawn_blocking(move || run_audit(&catalogue, &user, &roots))
        .await
        .map_err(ApiError::unavailable)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::issue::Severity;
    use std::path::Path;

    fn bundled() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets")
    }

    /// A first-run profile audits without errors through the command path, and the Audit leaves
    /// the catalogue, the user data and the media folder exactly as they were.
    #[test]
    fn the_audit_of_a_fresh_profile_has_no_errors_and_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let catalogue_path = dir.path().join("catalogue.sqlite");
        let user_path = dir.path().join("user-data.sqlite");
        let catalogue = DesktopState::new(Ok(crate::open_catalogue(&catalogue_path).unwrap()));
        let user = UserDataState::new(Ok(crate::open_user_data(&user_path).unwrap()));
        let before = (
            std::fs::read(&catalogue_path).unwrap(),
            std::fs::read(&user_path).unwrap(),
        );
        let roots = MediaRoot(Ok(vec![dir.path().join("assets"), bundled()]), Some(0));
        let report = run_audit(&catalogue, &user, &roots).unwrap();
        let errors: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(report.catalogue.revision, 1);
        assert_eq!(
            report.catalogue.identity,
            "unlimited-ninja-reference@0.6.0+r1"
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.code == "USER_DATA_SUMMARY")
        );
        assert_eq!(
            (
                std::fs::read(&catalogue_path).unwrap(),
                std::fs::read(&user_path).unwrap()
            ),
            before
        );
        assert!(!dir.path().join("assets").exists());
    }

    #[test]
    fn audit_failures_cross_the_command_boundary_as_renderable_errors() {
        let dir = tempfile::tempdir().unwrap();
        let user = UserDataState::new(Err(ApiError::unavailable("no user data")));
        let roots = MediaRoot(Ok(vec![bundled()]), None);
        let offline = DesktopState::new(Err(ApiError::unavailable("offline")));
        assert_eq!(
            run_audit(&offline, &user, &roots).unwrap_err().code,
            "DATABASE_UNAVAILABLE"
        );
        // Without user data or media roots the Audit still runs and says what it could not check.
        let catalogue = DesktopState::new(Ok(crate::open_catalogue(
            &dir.path().join("catalogue.sqlite"),
        )
        .unwrap()));
        let report = run_audit(&catalogue, &user, &MediaRoot(Err("gone".into()), None)).unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.code == "USER_DATA_UNAVAILABLE")
        );
        assert!(
            report
                .findings
                .iter()
                .filter(|f| f.code == "ASSET_FILE_UNREADABLE")
                .all(|f| f.message.contains("media roots unavailable: gone"))
        );
    }
}
