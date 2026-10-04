//! Explicit maintenance entry point. A normal launch never installs a content package.
use application::{AppResult, catalogue::CatalogueRepository};
use persistence::SqliteCatalogue;
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

pub struct Request {
    root: PathBuf,
    report: PathBuf,
}

impl Request {
    pub fn from_args(args: impl IntoIterator<Item = OsString>) -> AppResult<Option<Self>> {
        let mut args = args.into_iter();
        let (mut root, mut report) = (None, None);
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--catalogue-package") if root.is_none() => {
                    root = Some(PathBuf::from(
                        args.next().ok_or("Missing package directory")?,
                    ));
                }
                Some("--catalogue-report") if report.is_none() => {
                    report = Some(PathBuf::from(args.next().ok_or("Missing report path")?));
                }
                _ => return Err("Unknown or repeated desktop argument".into()),
            }
        }
        match (root, report) {
            (None, None) => Ok(None),
            (Some(root), Some(report)) if root.is_absolute() && report.is_absolute() => {
                if !report.parent().is_some_and(Path::is_dir) {
                    return Err("Report parent must exist".into());
                }
                if report.starts_with(&root) {
                    return Err("Installation report must be outside the package".into());
                }
                Ok(Some(Self { root, report }))
            }
            _ => Err(
                "Use --catalogue-package ABSOLUTE_DIRECTORY --catalogue-report ABSOLUTE_FILE"
                    .into(),
            ),
        }
    }
}

fn hash(path: &Path) -> AppResult<Option<String>> {
    if !path.exists() {
        return Ok(None);
    }
    Ok(Some(format!("{:x}", Sha256::digest(fs::read(path)?))))
}

pub fn apply(request: &Request, database: &Path) -> AppResult<()> {
    let user_data = database.with_file_name("user-data.sqlite");
    if request.report.exists() && !fs::symlink_metadata(&request.report)?.file_type().is_file() {
        return Err("Installation report must be a regular file".into());
    }
    // A report must never overwrite either persistence file or package content.
    let report_parent = request
        .report
        .parent()
        .ok_or("Report parent missing")?
        .canonicalize()?;
    let report_path = report_parent.join(
        request
            .report
            .file_name()
            .ok_or("Report filename missing")?,
    );
    if report_parent
        == database
            .parent()
            .ok_or("Database parent missing")?
            .canonicalize()?
        || report_path.starts_with(request.root.canonicalize()?)
    {
        return Err("Installation report cannot be inside application data or the package".into());
    }
    let before = hash(&user_data)?;
    let result = (|| -> AppResult<_> {
        let pack = persistence::package::load(&request.root, &request.root.join("catalogue.json"))?;
        let plan = SqliteCatalogue::open_readonly(database)?.plan_package(&pack)?;
        if !plan.conflicts.is_empty() {
            return Err(format!(
                "Catalogue conflicts; no package applied: {:?}",
                plan.conflicts
            )
            .into());
        }
        let changes = persistence::package::apply(
            database,
            &request.root,
            &request.root.join("catalogue.json"),
        )?;
        let snapshot = SqliteCatalogue::open_readonly(database)?
            .snapshot()?
            .ok_or("No catalogue")?;
        Ok((changes, snapshot))
    })();
    let after = hash(&user_data)?;
    let value = match &result {
        Ok((changes, snapshot)) => serde_json::json!({
            "database": database.canonicalize()?,
            "package": request.root,
            "changes": changes,
            "definitions": snapshot.contents.len(),
            "catalogue_sha256": hash(database)?,
            "user_data_before_sha256": before,
            "user_data_after_sha256": after,
            "ninja_release_years": snapshot.contents.iter().filter_map(|c| {
                if let domain::Content::NinjaDefinition(n) = c {
                    Some((n.id.0.as_str(), n.release_year))
                } else { None }
            }).collect::<std::collections::BTreeMap<_,_>>()
        }),
        Err(error) => serde_json::json!({"database": database, "error": error.to_string(),
            "user_data_before_sha256": before, "user_data_after_sha256": after}),
    };
    fs::write(&request.report, serde_json::to_vec_pretty(&value)?)?;
    result?;
    if before != after {
        return Err("User data changed during catalogue installation".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::catalogue::import_catalogue;

    #[test]
    fn normal_launch_does_not_request_installation_and_maintenance_requires_explicit_paths() {
        assert!(
            Request::from_args(Vec::<OsString>::new())
                .unwrap()
                .is_none()
        );
        for args in [
            vec!["--catalogue-package"],
            vec!["--catalogue-package", "relative"],
            vec!["--unknown"],
            vec![
                "--catalogue-package",
                "relative",
                "--catalogue-report",
                "relative",
            ],
        ] {
            assert!(Request::from_args(args.into_iter().map(OsString::from)).is_err());
        }
    }

    #[test]
    fn launch_context_installation_preserves_user_data_and_reports_repeat_noop() -> AppResult<()> {
        let temporary = tempfile::tempdir()?;
        let data = temporary.path().join("profile");
        fs::create_dir(&data)?;
        let database = data.join("catalogue.sqlite");
        let mut repo = SqliteCatalogue::open(&database)?;
        import_catalogue(&mut repo, &application::desktop::reference_catalogue()?)?;
        drop(repo);
        fs::write(data.join("user-data.sqlite"), b"untouched user data")?;
        let root = temporary.path().join("package");
        fs::create_dir(&root)?;
        fs::write(
            root.join("natsu.json"),
            include_str!("../../data/examples/ninjas/natsu_dragneel.json"),
        )?;
        fs::write(
            root.join("stats.json"),
            include_str!("../../data/reference/stats.json"),
        )?;
        fs::write(
            root.join("assets.json"),
            r#"{"schema_version":"0.1","assets":[],"entity_assets":[]}"#,
        )?;
        fs::write(
            root.join("catalogue.json"),
            r#"{"schema_version":"0.1","pack_id":"test-date","pack_version":"1","stats_file":"stats.json","assets_file":"assets.json","content_files":["natsu.json"]}"#,
        )?;
        let files = ["natsu.json", "stats.json", "assets.json", "catalogue.json"]
            .into_iter()
            .map(|name| Ok((name, hash(&root.join(name))?.unwrap())))
            .collect::<AppResult<std::collections::BTreeMap<_, _>>>()?;
        fs::write(
            root.join("integrity.json"),
            serde_json::to_vec(&serde_json::json!({"files":files}))?,
        )?;
        let request = Request {
            root,
            report: temporary.path().join("report.json"),
        };
        apply(&request, &database)?;
        let bytes = fs::read(&database)?;
        apply(&request, &database)?;
        assert_eq!(fs::read(&database)?, bytes);
        assert_eq!(
            fs::read(data.join("user-data.sqlite"))?,
            b"untouched user data"
        );
        let report: serde_json::Value = serde_json::from_slice(&fs::read(request.report)?)?;
        assert_eq!(report["definitions"], 11);
        assert_eq!(
            report["user_data_before_sha256"],
            report["user_data_after_sha256"]
        );
        assert_eq!(report["changes"]["added"].as_array().unwrap().len(), 0);
        assert_eq!(report["ninja_release_years"]["ninja:natsu_dragneel"], 2025);
        Ok(())
    }
}
