use application::{AppResult, evaluate_case, load_case};
use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
fn run() -> AppResult<()> {
    let mut args = std::env::args_os().skip(1);
    let case_path = args
        .next()
        .ok_or("Usage: cargo run -p application -- <calculation-case.json> [repository-root]")?;
    let root = args
        .next()
        .map(PathBuf::from)
        .unwrap_or(std::env::current_dir()?);
    if args.next().is_some() {
        return Err("Too many arguments".into());
    }
    let case = load_case(&root.join(case_path))?;
    let result = evaluate_case(&root, &case)?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    let failures = case.failures(&result);
    if !failures.is_empty() {
        return Err(failures.join("\n").into());
    }
    eprintln!("PASS {} ({} assertions)", case.id, case.assertions.len());
    Ok(())
}
