//! Composition root for catalogue maintenance; SQL remains inside the adapter.
use application::catalogue::*;
use application::{AppResult, load_case};
use domain::ContentId;
use persistence::SqliteCatalogue;
use std::path::Path;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
fn run() -> AppResult<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let usage = "Usage: cargo run -p persistence -- export-distribution <db> <new-directory> <bundled-media-root> | check-package <manifest> <root> | plan-package <db> <manifest> <root> | apply-package <db> <manifest> <root> | import <db> <manifest> [root] | list <db> | evaluate <db> <content-id> <case.json>";
    match args.first().map(String::as_str) {
        Some("export-distribution") if args.len() == 4 => {
            let database = std::fs::canonicalize(&args[1])?;
            let source = SqliteCatalogue::open_readonly(&database)?
                .stored_catalogue()?
                .ok_or("No catalogue")?;
            let roots = [
                database
                    .parent()
                    .ok_or("Missing database parent")?
                    .join("assets"),
                Path::new(&args[3]).to_path_buf(),
            ];
            persistence::catalogue_transfer::export_distribution(
                &source,
                &roots,
                Path::new(&args[2]),
            )?;
            println!(
                "Exported {} definitions, {} assets; no personal data",
                source.documents.len(),
                source.assets.assets.len()
            );
        }
        Some("check-package") if args.len() == 3 => {
            let root = Path::new(&args[2]);
            let pack = persistence::package::load(root, &root.join(&args[1]))?;
            println!(
                "Valid package: {} definitions, {} assets",
                pack.snapshot().contents.len(),
                pack.snapshot().assets.assets.len()
            );
        }
        Some("plan-package" | "apply-package") if args.len() == 4 => {
            let root = Path::new(&args[3]);
            let manifest = root.join(&args[2]);
            let report = if args[0] == "apply-package" {
                persistence::package::apply(Path::new(&args[1]), root, &manifest)?
            } else {
                let pack = persistence::package::load(root, &manifest)?;
                SqliteCatalogue::open_readonly(Path::new(&args[1]))?.plan_package(&pack)?
            };
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Some("import") if args.len() == 3 || args.len() == 4 => {
            let root = args.get(3).map(Path::new).unwrap_or(Path::new("."));
            let catalogue = load_catalogue(root, &root.join(&args[2]))?;
            let mut repository = SqliteCatalogue::open(Path::new(&args[1]))?;
            import_catalogue(&mut repository, &catalogue)?;
            println!(
                "Imported {} definitions, {} assets ({})",
                catalogue.snapshot().contents.len(),
                catalogue.snapshot().assets.assets.len(),
                catalogue.info().version
            );
        }
        Some("list") if args.len() == 2 => {
            let repository = SqliteCatalogue::open(Path::new(&args[1]))?;
            println!("{}", serde_json::to_string_pretty(&repository.list()?)?);
        }
        Some("evaluate") if args.len() == 4 => {
            let case = load_case(Path::new(&args[3]))?;
            let repository = SqliteCatalogue::open(Path::new(&args[1]))?;
            let result = evaluate_repository_case(&repository, &ContentId(args[2].clone()), &case)?;
            println!("{}", serde_json::to_string_pretty(&result)?);
            let failures = case.failures(&result);
            if !failures.is_empty() {
                return Err(failures.join("\n").into());
            }
            eprintln!("PASS {}", case.id);
        }
        _ => return Err(usage.into()),
    }
    Ok(())
}
