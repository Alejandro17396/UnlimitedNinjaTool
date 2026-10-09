//! Read-only diagnostic of the generated package through the real discovery engine.
use application::{catalogue::*, strategic_discovery::*};
use serde_json::json;
use std::{path::Path, sync::Arc};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let output = std::env::args()
        .nth(1)
        .ok_or("Usage: control_review <new-output-directory-inside-target>")?;
    let output = std::path::absolute(output)?;
    // Diagnostic output only; never accepts a personal profile/database or overwrites an old report.
    std::fs::create_dir_all(root.join("target"))?;
    let parent = output
        .parent()
        .ok_or("Output needs a parent directory")?
        .canonicalize()?;
    if !parent.starts_with(root.join("target").canonicalize()?) || output.exists() {
        return Err("Output must be a new directory inside this workspace's target".into());
    }
    let output = parent.join(output.file_name().ok_or("Output needs a directory name")?);
    let package = root.join("data/intake/package");
    let snapshot = load_catalogue(&package, &package.join("catalogue.json"))?
        .snapshot()
        .clone();
    let index = DiscoveryIndex::build(Arc::new(snapshot));
    let mut results = Vec::new();
    let mut md = String::from(
        "# Control — diagnóstico del motor Rust\n\nConsultas reales del paquete generado. No se calcula velocidad final ni probabilidad final de CC. Cada pareja potencial requiere usar realmente ambos ninjas; no se presupone una formación.\n\n",
    );
    for stage in ["BASE", "MAX"] {
        let request: DiscoveryRequest = serde_json::from_value(
            json!({"profiles":["CONTROL"],"kind":"NINJA","stage":stage,"control":{"order":"NAME"}}),
        )?;
        let response = index.discover(&request, &CurrentStages::default())?;
        md.push_str(&format!("## {stage}\n\nCatálogo: `{}`. Ninjas evaluados: {}; resultados: {}. Aplicadores: {}; solo apoyos: {}.\n\n",response.catalogue,response.evaluated,response.results.len(),response.results.iter().filter(|c|c.control.as_ref().is_some_and(|r|r.dealer)).count(),response.results.iter().filter(|c|c.control.as_ref().is_some_and(|r|!r.dealer && r.support)).count()));
        for card in response.results.iter().filter(|c| {
            matches!(
                c.entity.name.as_str(),
                "Shikamaru Nara"
                    | "Mitarashi Anko"
                    | "Baryon Naruto"
                    | "Kamado Nezuko"
                    | "Hotaru"
                    | "Terumi Mei"
                    | "Kurotsuchi"
                    | "Daiguren Toshiro"
            )
        }) {
            let c = card.control.as_ref().unwrap();
            md.push_str(&format!("### {} · {}\n\nDealer: {}; apoyo/aumento propio: {}; rol: {:?}; indicador Supporter: {}.\n\n",card.entity.name,card.stage.0,c.dealer,c.support,c.role,c.supporter_speed_advantage));
            for u in &c.units {
                md.push_str(&format!("- {}: {} intentos sin proc, {} posibles; {} globales, {} globales no limpiables; {} grupos OR independientes.\n",u.ability_name.as_deref().unwrap_or(&u.unit),u.attempts_without_proc,u.possible_attempts,u.global_attempts,u.persistent_global_attempts,u.choice_groups));
            }
            md.push_str("\n| Estado | Aplicación | Objetivo | Duración | Relación | Variante | Limpieza |\n|---|---|---|---|---|---|---|\n");
            for a in &c.applications {
                let application = match &a.attempt.application {
                    domain::CcApplicationMode::RateBased { base_points } => {
                        format!("RATE_BASED {base_points}")
                    }
                    domain::CcApplicationMode::Direct => "DIRECT".into(),
                    domain::CcApplicationMode::Unknown { reason } => format!("UNKNOWN: {reason}"),
                };
                let relation = a
                    .attempt
                    .choice
                    .as_ref()
                    .map(|g| format!("OR {} · {}", g.group_id, g.alternative_id))
                    .unwrap_or("AND independiente".into());
                md.push_str(&format!("| {} | {}{} | {:?} {:?}, n={:?}, roles={:?}, naturaleza={:?}, HP={:?} | {} rondas | {} | {:?} | {:?} |\n",a.status_name,application,a.atom.availability.chance.map(|p|format!("; proc {p}% {:?}",a.atom.availability.chance_scope)).unwrap_or_default(),a.target.side,a.target.selection,a.target.quantity,a.target.roles,a.target.natures,a.target.ranking_key,a.duration_rounds,relation,a.attempt.variant,a.removal_policy));
                if let Some(ctx) = &a.attempt.target_context {
                    md.push_str(&format!("\nContexto conservado: {ctx:?}.\n\n"));
                }
            }
            md.push_str("\nAportes de Control (no se suman tasas de aplicaciones):\n\n");
            for p in &c.contributions {
                md.push_str(&format!(
                    "- {:?} {:?}: {:?}; destino {:?}; compatibilidad {:?}; activación {}.\n",
                    p.atom.signal.stat(),
                    p.atom.value,
                    p.atom.unit,
                    p.atom.recipients.selector,
                    p.compatibility,
                    p.atom.availability.trigger
                ));
            }
            md.push_str(&format!("\nAgility de ficha/crecimiento: {:?}. Modificadores de apertura independientes:\n\n",c.agility));
            for p in &c.opening_modifiers {
                md.push_str(&format!("- {:?} {:?}; elegible antes de habilidad: {}; compatibilidad {:?}; destino {:?}; {}.\n",p.atom.signal.stat(),p.atom.value,p.opening,p.compatibility,p.atom.recipients.selector,p.atom.availability.trigger));
            }
            md.push_str("\nLos counters completos, condiciones y procedencia están en el JSON y en el panel «Por qué». No se presupone que estén activos en el rival.\n\n");
        }
        results.push(response);
    }
    std::fs::create_dir(&output)?;
    std::fs::write(
        output.join("control-diagnostic.json"),
        serde_json::to_vec_pretty(&results)?,
    )?;
    std::fs::write(output.join("control-diagnostic.md"), md)?;
    println!("Control diagnostic: {}", output.display());
    Ok(())
}
