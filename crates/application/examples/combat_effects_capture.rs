//! Export the real A/B panel inputs for catalogue-wide presentation regression checks.
use application::{
    AppResult,
    catalogue::load_catalogue,
    comparison::{Recipe, Request, Source, capture, compare},
    user_data::InMemoryUserData,
};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

fn main() -> AppResult<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("Expected a package directory and output JSONL path".into());
    }
    let path = Path::new(&args[0]);
    let catalogue = load_catalogue(path, &path.join("catalogue.json"))?;
    let s = catalogue.snapshot();
    let user = InMemoryUserData::default();
    let mut out = BufWriter::new(File::create(&args[1])?);
    for content in &s.contents {
        let doc = serde_json::to_value(content)?;
        let equipment = match doc["kind"].as_str() {
            Some("equipment_set_definition") => true,
            Some("accessory_set_definition") => false,
            _ => continue,
        };
        let mut stages = std::collections::BTreeSet::from([doc["progression_stage_of_source"]
            .as_str()
            .unwrap_or("BASE")]);
        for variant in doc["variants"].as_array().into_iter().flatten() {
            stages.insert(variant["stage"].as_str().ok_or("Missing variant stage")?);
        }
        for stage in stages {
            let id = &doc["id"];
            let mut recipe = json!({"set_id":id,"stage":stage,"type":"ACCESSORY_SET"});
            if equipment {
                recipe["type"] = json!("EQUIPMENT_SET");
                let pieces = doc["pieces"].as_array().ok_or("Missing pieces")?;
                recipe["weapon"] = pieces
                    .iter()
                    .find(|p| p["weapon_kind"] == "KUNAI")
                    .or_else(|| pieces.iter().find(|p| p["slot"] == "WEAPON"))
                    .ok_or("Missing weapon")?["id"]
                    .clone();
            }
            let select = |raw| -> AppResult<_> {
                let recipe: Recipe = serde_json::from_value(raw)?;
                capture(
                    s,
                    Source::Recipe {
                        recipe: Box::new(recipe),
                        name: None,
                        origin: "LIBRARY".into(),
                    },
                    &user,
                    "capture",
                )
            };
            let full = select(recipe)?;
            let mut cases = vec![("full", full.clone())];
            if (id == "accessory_set:iron_will" && stage == "R1") || id == "equipment_set:tarrasque"
            {
                let mut raw = serde_json::to_value(&full.recipe)?;
                let slots = raw["loadout"]
                    .as_object_mut()
                    .ok_or("Missing captured loadout")?;
                slots.retain(|slot, _| {
                    matches!(slot.as_str(), "pendant" | "amulet" | "weapon" | "armor")
                });
                cases.push(("pair", select(raw.clone())?));
                raw["loadout"]
                    .as_object_mut()
                    .unwrap()
                    .retain(|slot, _| matches!(slot.as_str(), "pendant" | "weapon"));
                cases.push(("single", select(raw)?));
            }
            for (config, a) in cases {
                let result = compare(
                    s,
                    &Request {
                        a: Some(a.clone()),
                        b: Some(a),
                    },
                )?;
                let item = result.a.ok_or("Missing selection")?;
                let d = result.differences.ok_or("Missing comparison")?;
                if !item.issues.is_empty() {
                    return Err(format!("{id} {stage}: {:?}", item.issues).into());
                }
                let facts = |rows: &[engine::comparison::SemanticDifference]| -> Vec<Value> {
                    rows.iter().map(|r| json!({"a":r.a})).collect()
                };
                writeln!(
                    out,
                    "{}",
                    json!({"id":id,"stage":stage,"config":config,"pieces":item.equipped,
                        "static":{"player":result.player,"numeric":item.facts.numeric,
                                  "differences":d.numeric,"profiles":d.profiles,
                                  "contributions":item.facts.profile_contributions,"components":d.components},
                        "a":{"domain":item.domain,"documentary":item.documentary,"effect_rows":item.effect_rows,
                             "selection":{"name":item.selection.name},"visual_name":item.visual_name,"visual_slots":item.visual_slots},
                        "d":{"effects":facts(&d.effects),"bonuses":facts(&d.bonuses),"documentation":facts(&d.documentation)}
                    })
                )?;
            }
        }
    }
    Ok(())
}
