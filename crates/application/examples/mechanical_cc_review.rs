//! Read-only statistical input from the generated package and the same CC adapter used by Mechanical Impact.
use application::{catalogue::*, mechanical_cc, mechanical_discovery::*, strategic_discovery::*};
use domain::*;
use serde_json::json;
use std::{path::Path, sync::Arc};
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let out = std::path::absolute(
        std::env::args()
            .nth(1)
            .ok_or("Usage: mechanical_cc_review <new-output-under-target>")?,
    )?;
    let parent = out.parent().ok_or("Missing parent")?.canonicalize()?;
    if out.exists() || !parent.starts_with(root.join("target").canonicalize()?) {
        return Err("Refusing overwrite or output outside workspace target".into());
    }
    let out = parent.join(out.file_name().ok_or("Missing directory name")?);
    let package = root.join("data/intake/package");
    let snapshot = load_catalogue(&package, &package.join("catalogue.json"))?
        .snapshot()
        .clone();
    let index = DiscoveryIndex::build(Arc::new(snapshot.clone()));
    let mut candidates = vec![];
    for stage in ["BASE", "MAX"] {
        eprintln!("Diagnosing {stage} own capabilities across all six controlled Natures");
        for n in snapshot.contents.iter().filter_map(|c| {
            if let Content::NinjaDefinition(n) = c {
                Some(n)
            } else {
                None
            }
        }) {
            let signals = index.engine().signals(&n.id).ok_or("Missing signals")?;
            let selected = if stage == "BASE" {
                signals.available_stages[0].clone()
            } else {
                signals.stage.clone()
            };
            let contexts: Vec<_> = Nature::ALL
                .iter()
                .map(|nature| mechanical_cc::context(&index, &n.id, &selected, *nature, None))
                .collect::<Result<_, _>>()?;
            candidates.push(json!({"entity": {"id":n.id,"name":n.name},"stage":stage,"resolved_stage":selected,"contexts":contexts}));
        }
    }
    let mut boost = vec![];
    let mut boost_coverage = vec![];
    for stage in ["BASE", "MAX"] {
        eprintln!("Querying Mechanical Impact CC_BOOST at {stage}");
        let q: MechanicalRequest = serde_json::from_value(
            json!({"profiles":["CC_BOOST"],"min_band":"MODERATE","profile_minimums":{"CC_BOOST":"MINOR"},"stage":stage,"include_conditional_cc":true}),
        )?;
        let response = index.discover_mechanical(&q, &CurrentStages::default())?;
        for card in &response.cards {
            let explanation = index.explain_mechanical(&card.entity.id, &card.stage, &q)?;
            let mut recipients: std::collections::BTreeMap<
                ContentId,
                (String, Stage, Vec<Nature>, Vec<Nature>),
            > = std::collections::BTreeMap::new();
            for w in &explanation.witnesses {
                let Some(cc) = &w.cc else { continue };
                if !cc.boost_present {
                    continue;
                }
                let Some(receiver_stage) = &cc.receiver_stage else {
                    continue;
                };
                let r = recipients
                    .entry(w.recipient.character_id.clone())
                    .or_insert_with(|| {
                        (
                            w.recipient_name.clone(),
                            receiver_stage.clone(),
                            vec![],
                            vec![],
                        )
                    });
                r.2.push(w.recipient.nature);
                if cc.boost_points.is_some_and(|p| p > 0.) {
                    r.3.push(w.recipient.nature);
                }
            }
            let rows:Vec<_> = recipients.into_iter().map(|(id,(name,receiver_stage,mut natures,mut ready_natures))| {
                natures.sort();natures.dedup();ready_natures.sort();ready_natures.dedup();
                json!({"id":id,"name":name,"receiver_stage":receiver_stage,"natures":natures,"ready_natures":ready_natures})
            }).collect();
            boost_coverage.push(json!({"entity":card.entity,"stage":stage,"eligible_recipients":rows,"source_nature":explanation.cc_source_nature}));
        }
        boost.push(response);
    }
    std::fs::create_dir(&out)?;
    std::fs::write(
        out.join("mechanical-cc-diagnostic.json"),
        serde_json::to_vec_pretty(
            &json!({"model":MODEL,"cc_policy":mechanical_cc::CC_POLICY,"calibration_approved":true,"candidates":candidates,"boost_queries":boost,"boost_coverage":boost_coverage}),
        )?,
    )?;
    eprintln!("Diagnostic written to {}", out.display());
    Ok(())
}
