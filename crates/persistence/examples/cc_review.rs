//! Manual Hito A review: verified package -> isolated SQLite -> real Rust explanation queries.
//! No rankings, simulation, or writes to an existing catalogue.
use application::{
    AppResult,
    catalogue::{CatalogueRepository, CatalogueSnapshot},
    strategic_discovery::{DiscoveryIndex, ExplainRequest, Tier},
};
use domain::{Content, Stage};
use engine::strategic::{Axis, ninja_signals};
use persistence::SqliteCatalogue;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fmt::Write as _, fs, path::Path, sync::Arc};

const NAMES: [&str; 7] = [
    "Shikamaru Nara",
    "Baryon Naruto",
    "Kamado Nezuko",
    "Hotaru",
    "Terumi Mei",
    "Kurotsuchi",
    "Daiguren Toshiro",
];

fn main() {
    if let Err(e) = run() {
        eprintln!("CC review: {e}");
        std::process::exit(1);
    }
}
fn digest(path: &Path) -> AppResult<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(path)?)))
}
fn definitions(snapshot: &CatalogueSnapshot) -> AppResult<BTreeMap<String, Value>> {
    snapshot
        .contents
        .iter()
        .map(|c| {
            let v = serde_json::to_value(c)?;
            Ok((v["id"].as_str().ok_or("Missing ID")?.into(), v))
        })
        .collect()
}
fn collect_cc(v: &Value, out: &mut BTreeMap<String, Value>) -> AppResult<()> {
    match v {
        Value::Object(o) => {
            if let Some(cc) = o.get("cc").filter(|cc| cc.is_object()) {
                let key = format!(
                    "{}:{}:{}",
                    cc["entity_id"], cc["effect_id"], cc["action_index"]
                );
                if let Some(previous) = out.insert(key, cc.clone())
                    && previous != *cc
                {
                    return Err("Contradictory duplicate query projection".into());
                }
            }
            for child in o.values() {
                collect_cc(child, out)?;
            }
        }
        Value::Array(a) => {
            for child in a {
                collect_cc(child, out)?;
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn confirmed_variants_do_not_claim_they_are_unspecified() {
        assert_eq!(variant_explanation("NORMAL"), "Variante NORMAL confirmada.");
        assert_eq!(
            variant_explanation("SPECIAL"),
            "Variante SPECIAL confirmada."
        );
        assert!(
            variant_explanation("PUBLISHED_UNSPECIFIED").contains("sin inventar Normal/Special")
        );
    }
    #[test]
    fn repeated_views_are_deduplicated_but_distinct_attempts_survive() {
        let first = json!({"entity_id":"ninja:hotaru","effect_id":"first","action_index":0,"status_id":"status:charm"});
        let second = json!({"entity_id":"ninja:hotaru","effect_id":"second","action_index":0,"status_id":"status:charm","proc":35});
        let mut found = BTreeMap::new();
        collect_cc(
            &json!([{ "cc":first }, { "nested":[{"cc":first},{"cc":second}]}]),
            &mut found,
        )
        .unwrap();
        assert_eq!(found.len(), 2);
    }
    #[test]
    fn contradictory_query_views_are_rejected() {
        let mut found = BTreeMap::new();
        let input = json!([
            {"cc":{"entity_id":"ninja:x","effect_id":"x","action_index":0,"proc":35}},
            {"cc":{"entity_id":"ninja:x","effect_id":"x","action_index":0,"proc":100}}
        ]);
        assert!(collect_cc(&input, &mut found).is_err());
    }
    #[test]
    fn parity_allows_identity_order_only() {
        let a = json!({"statuses":[{"id":"a","effects":[1,2]},{"id":"b"}]});
        let b = json!({"statuses":[{"id":"b"},{"id":"a","effects":[1,2]}]});
        let wrong = json!({"statuses":[{"id":"b"},{"id":"a","effects":[2,1]}]});
        assert_eq!(
            unordered_collections(a.clone(), &["statuses"]),
            unordered_collections(b, &["statuses"])
        );
        assert_ne!(
            unordered_collections(a, &["statuses"]),
            unordered_collections(wrong, &["statuses"])
        );
    }
}
fn compact(v: &Value) -> String {
    serde_json::to_string(v).unwrap().replace('|', "\\|")
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("—")
}
// Installation reorders identity collections. Nested arrays keep their original order.
fn unordered_collections(mut v: Value, keys: &[&str]) -> Value {
    for key in keys {
        if let Some(a) = v.get_mut(*key).and_then(Value::as_array_mut) {
            a.sort_by_key(|child| serde_json::to_string(child).unwrap());
        }
    }
    v
}
fn unknowns(v: &Value, path: &str, out: &mut Vec<String>) {
    match v {
        Value::String(s) if s == "UNKNOWN" || s == "PUBLISHED_UNSPECIFIED" => {
            out.push(format!("{path}: {s}"))
        }
        Value::Object(o) => {
            for (k, child) in o {
                unknowns(child, &format!("{path}.{k}"), out);
            }
        }
        Value::Array(a) => {
            for (i, child) in a.iter().enumerate() {
                unknowns(child, &format!("{path}[{i}]"), out);
            }
        }
        _ => {}
    }
}
fn target_label(v: &Value) -> String {
    let selection = match text(&v["selection"]) {
        "ALL" => "Todos".to_string(),
        "RANDOM" => format!("{} aleatorio(s)", v["quantity"]),
        other => other.to_string(),
    };
    let side = match text(&v["side"]) {
        "ENEMY" => "enemigos",
        "ALLY" => "aliados",
        other => other,
    };
    let filters: Vec<_> = [
        "roles",
        "ranking_key",
        "character_ids",
        "character_group_ids",
        "natures",
        "combat_types",
        "genders",
    ]
    .into_iter()
    .filter_map(|k| {
        v.get(k)
            .filter(|x| !x.is_null() && x.as_array().is_none_or(|a| !a.is_empty()))
            .map(|x| format!("{k}={}", compact(x)))
    })
    .collect();
    format!(
        "{selection} {side}{}",
        if filters.is_empty() {
            String::new()
        } else {
            format!("; {}", filters.join("; "))
        }
    )
}
fn variant_explanation(variant: &str) -> &'static str {
    match variant {
        "NORMAL" => "Variante NORMAL confirmada.",
        "SPECIAL" => "Variante SPECIAL confirmada.",
        "PUBLISHED_UNSPECIFIED" => {
            "PUBLISHED_UNSPECIFIED conserva la variante publicada sin inventar Normal/Special."
        }
        _ => "La variante no está identificada en esta consulta.",
    }
}
fn run() -> AppResult<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 3 && !(args.len() == 4 && args[3] == "--prepare") {
        return Err(
            "Usage: cc_review <package-root> <catalogue.sqlite> <output-directory> [--prepare]"
                .into(),
        );
    }
    let root = Path::new(&args[0]);
    let db = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    if args.len() == 4 && db.exists() {
        return Err(
            "Refusing to prepare an existing database; use a fresh isolated profile".into(),
        );
    }
    println!("Verifying package checksums and schema...");
    let package = persistence::package::load(root, &root.join("catalogue.json"))?;
    fs::create_dir_all(output)?;
    if args.len() == 4 {
        println!("Installing into the NEW isolated profile...");
        let installed = persistence::package::apply(db, root, &root.join("catalogue.json"))?;
        fs::write(
            output.join("installation.json"),
            serde_json::to_string_pretty(&installed)?,
        )?;
    }
    println!("Reading the isolated SQLite snapshot and checking package parity...");
    let before = digest(db)?;
    let repository = SqliteCatalogue::open_readonly(db)?;
    let snapshot = repository.snapshot()?.ok_or("Empty catalogue")?;
    let actual = definitions(&snapshot)?;
    let expected = definitions(package.snapshot())?;
    if actual != expected {
        let differences: Vec<_> = expected
            .iter()
            .filter(|(id, v)| actual.get(*id) != Some(*v))
            .map(|(id, v)| json!({"id": id, "installed": actual.get(id), "package": v}))
            .collect();
        fs::write(
            output.join("parity-differences.json"),
            serde_json::to_string_pretty(&differences)?,
        )?;
        return Err(
            "Content differs from the verified package; see parity-differences.json".into(),
        );
    }
    for (label, a, b) in [
        (
            "stats",
            unordered_collections(
                serde_json::to_value(&snapshot.stats)?,
                &["stats", "statuses", "relationships"],
            ),
            unordered_collections(
                serde_json::to_value(&package.snapshot().stats)?,
                &["stats", "statuses", "relationships"],
            ),
        ),
        (
            "assets",
            unordered_collections(
                serde_json::to_value(&snapshot.assets)?,
                &["assets", "entity_assets"],
            ),
            unordered_collections(
                serde_json::to_value(&package.snapshot().assets)?,
                &["assets", "entity_assets"],
            ),
        ),
        (
            "info",
            serde_json::to_value(&snapshot.info)?,
            serde_json::to_value(&package.snapshot().info)?,
        ),
    ] {
        if a != b {
            fs::write(
                output.join("parity-differences.json"),
                serde_json::to_string_pretty(
                    &json!({"component": label, "installed": a, "package": b}),
                )?,
            )?;
            return Err(format!(
                "Installed {label} differs from the verified package; see parity-differences.json"
            )
            .into());
        }
    }
    if !snapshot.archived.is_empty() {
        return Err("Archived entries in the review profile".into());
    }
    println!("Querying real Rust CC capabilities (BASE and MAX)...");
    let mut counts = BTreeMap::<String, usize>::new();
    let mut modes: BTreeMap<String, usize> = [
        ("RATE_BASED".into(), 0),
        ("DIRECT".into(), 0),
        ("UNKNOWN".into(), 0),
    ]
    .into_iter()
    .collect();
    let mut identities = Vec::new();
    for s in &snapshot.stats.statuses {
        if s.is_cc() {
            identities.push(serde_json::to_value(s)?);
        }
    }
    let mut extracted_total = 0;
    for c in &snapshot.contents {
        let Content::NinjaDefinition(n) = c else {
            continue;
        };
        *counts.entry("ninjas".into()).or_default() += 1;
        *counts.entry("source_skills".into()).or_default() += n.skills.len();
        for skill in &n.skills {
            let cc: Vec<_> = skill
                .effects
                .iter()
                .filter_map(|e| e.cc_attempt.as_ref())
                .collect();
            *counts.entry("skills_with_cc".into()).or_default() += usize::from(!cc.is_empty());
            *counts.entry("applications".into()).or_default() += cc.len();
            *counts.entry("or_groups".into()).or_default() += skill.cc_choice_groups.len();
            for a in cc {
                let mode = serde_json::to_value(&a.application)?;
                *modes.entry(text(&mode["type"]).into()).or_default() += 1;
            }
        }
        extracted_total += ninja_signals(n, &Stage::default(), &snapshot.stats)?
            .atoms
            .iter()
            .filter(|a| a.axis == Axis::CcApplication)
            .count();
    }
    counts.insert("cc_identities".into(), identities.len());
    counts.insert("engine_extracted_applications".into(), extracted_total);
    let index = DiscoveryIndex::build(Arc::new(snapshot.clone()));
    let mut rows = Vec::new();
    let mut raw = Vec::new();
    let mut report = String::from("# Hito A: diagnóstico real de CC para revisión manual\n\n");
    writeln!(
        report,
        "Generado por `cc_review` desde SQLite en modo de solo lectura. El paquete se verifica mediante sus checksums y su contenido se compara con el catálogo instalado antes de consultar. Las aplicaciones siguientes proceden de `DiscoveryIndex::explain`, usando el extractor real de Rust; no se leen las expectativas de la auditoría.\n"
    )?;
    writeln!(
        report,
        "- Paquete: `{}` / `{}`.\n- Directorio del paquete: `{}`.\n- Catálogo consultado: `{}`.\n- SHA-256 de integrity.json: `{}`.\n- SHA-256 de SQLite antes/después de consultar: `{}`.\n",
        snapshot.info.id,
        snapshot.info.version,
        root.display(),
        db.display(),
        digest(&root.join("integrity.json"))?,
        before
    )?;
    writeln!(
        report,
        "## Cobertura observada\n\n```json\n{}\n```\n\nModalidades: `{}`.\n",
        serde_json::to_string_pretty(&counts)?,
        compact(&json!(modes))
    )?;
    report.push_str("Se deduplican únicamente las proyecciones idénticas de una misma aplicación que aparecen en varias secciones de la explicación: entidad + effect_id + action_index. Dos intentos de Charm diferentes se conservan. BASE y MAX se consultan por separado. Una tasa base y un peso de selección OR no son probabilidades finales de entrada. DIRECT no implica base 100.\n\n");
    report.push_str("La comparación con el paquete permite únicamente cambiar el orden de las colecciones de identidades (estadísticas, estados, relaciones y assets); todos los valores y las secuencias internas se comparan íntegramente.\n\n");
    for name in NAMES {
        let n = snapshot
            .contents
            .iter()
            .find_map(|c| match c {
                Content::NinjaDefinition(n) if n.name == name => Some(n),
                _ => None,
            })
            .ok_or_else(|| format!("Missing review ninja: {name}"))?;
        let mut by_stage = Vec::new();
        for (label, stage) in [("BASE", Some(Stage::default())), ("MAX", None)] {
            let response = serde_json::to_value(index.explain(&ExplainRequest {
                id: n.id.clone(),
                stage,
                tier: Tier::Potential,
                lens: None,
                reference_stage: None,
            })?)?;
            let mut cc = BTreeMap::new();
            collect_cc(&response, &mut cc)?;
            let mut apps: Vec<_> = cc.into_values().collect();
            apps.sort_by_key(|a| {
                n.skills.iter().enumerate().find_map(|(si, s)| {
                    s.effects
                        .iter()
                        .position(|e| Some(e.id.0.as_str()) == a["effect_id"].as_str())
                        .map(|ei| (si, ei))
                })
            });
            raw.push(json!({"ninja": name, "query_stage": label, "response": response}));
            by_stage.push(json!({"query_stage": label, "applications": apps}));
        }
        writeln!(
            report,
            "## {}\n\nID: `{}`. Rol registrado: `{}`. Aplicaciones BASE: **{}**; MAX: **{}**.\n",
            n.name,
            n.id.0,
            compact(&serde_json::to_value(n.role)?),
            by_stage[0]["applications"].as_array().unwrap().len(),
            by_stage[1]["applications"].as_array().unwrap().len()
        )?;
        report.push_str("| Estado canónico | Modalidad / base | Objetivo y selector | Rondas | Relación | Variante | Limpieza / función |\n|---|---|---|---:|---|---|---|\n");
        let apps = by_stage[0]["applications"].as_array().unwrap();
        let mut group_names = BTreeMap::<String, String>::new();
        for a in apps {
            if let Some(id) = a["choice_group"]["id"].as_str() {
                let next = format!("OR {}", group_names.len() + 1);
                group_names.entry(id.into()).or_insert(next);
            }
        }
        for a in apps {
            let mode = &a["attempt"]["application"];
            let base = mode
                .get("base_points")
                .map(compact)
                .unwrap_or_else(|| "sin tasa numérica".into());
            let relation = a["choice_group"]["id"]
                .as_str()
                .map(|id| {
                    let alt = text(&a["attempt"]["choice"]["alternative_id"]);
                    let weight = a["choice_group"]["alternatives"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|x| text(&x["id"]) == alt)
                        .map(|x| compact(&x["weight"]))
                        .unwrap_or_else(|| "UNKNOWN".into());
                    format!("{}; peso {}%", group_names[id], weight)
                })
                .unwrap_or_else(|| "Intento independiente (AND)".into());
            let relation = match a["proc"].as_f64() {
                Some(p) => format!("{relation}; proc previo {p}%"),
                None => relation,
            };
            writeln!(
                report,
                "| `{}` | {} / {} | `{}` | {} | {} | {} | {} / {} |",
                text(&a["status_id"]),
                text(&mode["type"]),
                base,
                target_label(&a["target"]),
                a["duration_rounds"],
                relation,
                text(&a["attempt"]["variant"]),
                text(&a["removal_policy"]),
                text(&a["control_function"])
            )?;
        }
        report.push('\n');
        for (i, a) in apps.iter().enumerate() {
            let skill_id = text(&a["unit"]["ability"]["skill_id"]);
            let skill = n
                .skills
                .iter()
                .find(|s| s.id == skill_id)
                .ok_or("Unknown skill in query")?;
            writeln!(
                report,
                "### Aplicación {}: {} — {}\n\nHabilidad: **{}** (`{}`). Efecto: `{}`, acción `{}`. Disparador: `{}`. Etapa consultada: `{}`; origen: `{}`.\n",
                i + 1,
                text(&a["status_id"]),
                text(&a["attempt"]["application"]["type"]),
                skill.name,
                skill.id,
                text(&a["effect_id"]),
                a["action_index"],
                text(&a["trigger"]),
                text(&a["stage"]),
                text(&a["attempt"]["stage_origin"])
            )?;
            writeln!(
                report,
                "- Comprobación: `{}`.\n- Condiciones: `{}`.\n- Proc previo: `{}`; ámbito: `{}`.\n- Contexto del selector: `{}`.\n- Propiedades asociadas al estado: `{}`.\n",
                text(&a["attempt"]["attempt_scope"]),
                compact(&a["conditions"]),
                compact(&a["proc"]),
                compact(&a["proc_scope"]),
                compact(&a["attempt"]["target_context"]),
                compact(&a["attempt"]["source_properties"])
            )?;
            if !a["choice_group"].is_null() {
                writeln!(
                    report,
                    "Selector completo devuelto por Rust: `{}`.\n",
                    compact(&a["target"])
                )?;
                writeln!(
                    report,
                    "Grupo de elección consultado (selección por activación; grupos independientes):\n\n```json\n{}\n```\n",
                    serde_json::to_string_pretty(&a["choice_group"])?
                )?;
            }
            let mut uncertain = Vec::new();
            unknowns(a, "cc", &mut uncertain);
            writeln!(
                report,
                "Incertidumbres explícitas: {}. {} Los campos opcionales ausentes no equivalen a una mecánica confirmada.\n",
                if uncertain.is_empty() {
                    "ninguna marcada en esta aplicación".into()
                } else {
                    uncertain.join("; ")
                },
                variant_explanation(text(&a["attempt"]["variant"]))
            )?;
            writeln!(
                report,
                "Fuentes y grado de certeza devueltos por el motor:\n\n```json\n{}\n```\n",
                serde_json::to_string_pretty(&a["attempt"]["evidence"])?
            )?;
        }
        let max_stages: std::collections::BTreeSet<_> = by_stage[1]["applications"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| text(&a["stage"]))
            .collect();
        writeln!(
            report,
            "Etapas efectivas de la consulta MAX: `{}`. El detalle de ambas consultas está en [cc-diagnostic.json](cc-diagnostic.json); las respuestas sin reducir están en [cc-query-responses.json](cc-query-responses.json).\n",
            max_stages.into_iter().collect::<Vec<_>>().join(", ")
        )?;
        rows.push(json!({"ninja": name, "entity_id": n.id, "role": n.role, "queries": by_stage}));
    }
    drop(repository);
    if digest(db)? != before {
        return Err("Read-only diagnosis changed the database".into());
    }
    fs::write(
        output.join("cc-diagnostic.json"),
        serde_json::to_string_pretty(&json!({
            "package": snapshot.info, "database": db, "database_sha256": before,
            "integrity_sha256": digest(&root.join("integrity.json"))?,
            "counts": counts, "modes": modes, "cc_identities": identities, "ninjas": rows,
        }))?,
    )?;
    fs::write(
        output.join("cc-query-responses.json"),
        serde_json::to_string_pretty(&raw)?,
    )?;
    fs::write(output.join("cc-diagnostic.md"), report)?;
    println!(
        "Read-only Rust diagnosis complete: {}",
        output.join("cc-diagnostic.md").display()
    );
    Ok(())
}
