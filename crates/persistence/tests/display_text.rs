//! `display_text` of Equipment and Accessory bonuses: the visible wording must name the stats the
//! engine adds, and updating it through the conservative package update must not touch local edits.
use application::{AppResult, catalogue::*};
use persistence::SqliteCatalogue;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package")
}

fn pack() -> AppResult<ValidatedCatalogue> {
    load_catalogue(&root(), &root().join("catalogue.json"))
}

fn json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn is_set(doc: &Value) -> bool {
    matches!(
        doc["kind"].as_str(),
        Some("equipment_set_definition" | "accessory_set_definition")
    )
}

/// Every bonus of a definition (base, variants) with the (stage, scope) the audit report uses.
fn bonuses(doc: &Value) -> Vec<(String, String, &Value)> {
    let mut nodes = vec![doc];
    nodes.extend(doc["variants"].as_array().into_iter().flatten());
    let mut found = vec![];
    for node in nodes {
        for b in node["set_bonuses"].as_array().into_iter().flatten() {
            let scope = format!("set:{}", b["required_pieces"]);
            found.push((b["stage"].as_str().unwrap().to_owned(), scope, b));
        }
        for b in node["pair_bonuses"].as_array().into_iter().flatten() {
            let scope = format!("pair:{}", b["category"].as_str().unwrap());
            found.push((b["stage"].as_str().unwrap().to_owned(), scope, b));
        }
        if let Some(b) = node.get("full_set_bonus").filter(|b| !b.is_null()) {
            found.push((b["stage"].as_str().unwrap().to_owned(), "full".into(), b));
        }
    }
    found
}

/// `Defense` as a word of its own: not the tail of `Physical Defense`, `Strategy Defense` or
/// `Ignore Defense`.
fn names_group(shown: &str, group: &str) -> bool {
    shown.match_indices(group).any(|(at, _)| {
        let before = &shown[..at];
        !["Physical ", "Strategy ", "Ignore "]
            .iter()
            .any(|prefix| before.ends_with(prefix))
    })
}

#[test]
fn display_text_names_every_always_stat_or_is_a_reviewed_exception() -> AppResult<()> {
    let package = pack()?;
    let names: BTreeMap<String, String> = package
        .snapshot()
        .stats
        .stats
        .iter()
        .map(|s| (s.id.0.clone(), s.display_name.clone()))
        .collect();
    // (definition, stage, scope, stat id) -> the reviewed reason, consumed when a violation uses it.
    // Two reviewed lists: clauses the Intake pipeline keeps literal on purpose, and hand-written
    // text of curated definitions that predate the Intake.
    let mut allowed: BTreeMap<(String, String, String, String), String> = BTreeMap::new();
    for file in [
        "display-text-exceptions.json",
        "display-text-curated-exceptions.json",
    ] {
        let reviewed = json(&root().join("..").join(file));
        for e in reviewed["exceptions"].as_array().unwrap() {
            assert!(
                !e["reason"].as_str().unwrap_or_default().is_empty(),
                "an exception needs its justification: {e}"
            );
            for id in e["stat_ids"].as_array().unwrap() {
                allowed.insert(
                    (
                        e["definition"].as_str().unwrap().into(),
                        e["stage"].as_str().unwrap().into(),
                        e["scope"].as_str().unwrap().into(),
                        id.as_str().unwrap().into(),
                    ),
                    e["reason"].as_str().unwrap().into(),
                );
            }
        }
    }
    let mut used = BTreeSet::new();
    let mut violations = vec![];
    for document in package.documents() {
        let doc: Value = serde_json::from_str(document).unwrap();
        if !is_set(&doc) {
            continue;
        }
        for (stage, scope, bonus) in bonuses(&doc) {
            let shown = bonus["display_text"]
                .as_str()
                .or_else(|| bonus["source_text"].as_str())
                .unwrap_or_default();
            let always = bonus["effects"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|e| e["trigger"] == "ALWAYS");
            for effect in always {
                for action in effect["actions"].as_array().unwrap() {
                    if action["type"] != "MODIFY_STAT" {
                        continue;
                    }
                    let id = action["stat_id"].as_str().unwrap();
                    if shown.contains(names[id].as_str()) {
                        continue;
                    }
                    // A display group (generic `Defense`) names its members together, and only when
                    // the bonus really contributes every member.
                    let contributes =
                        |member: &str| {
                            bonus["effects"].as_array().unwrap().iter().any(|e| {
                                e["trigger"] == "ALWAYS"
                                    && e["actions"].as_array().unwrap().iter().any(|a| {
                                        a["type"] == "MODIFY_STAT" && a["stat_id"] == member
                                    })
                            })
                        };
                    if package.snapshot().stats.display_groups.iter().any(|g| {
                        g.stat_ids.iter().any(|s| s.0 == id)
                            && g.stat_ids.iter().all(|s| contributes(&s.0))
                            && names_group(shown, &g.display_name)
                    }) {
                        continue;
                    }
                    let key = (
                        doc["id"].as_str().unwrap().to_owned(),
                        stage.clone(),
                        scope.clone(),
                        id.to_owned(),
                    );
                    if allowed.contains_key(&key) {
                        used.insert(key);
                    } else {
                        violations.push(format!("{key:?}: {shown:?}"));
                    }
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "visible text does not name a stat the engine adds (add a justified exception only after review):\n{}",
        violations.join("\n")
    );
    let stale: Vec<_> = allowed.keys().filter(|k| !used.contains(*k)).collect();
    assert!(
        stale.is_empty(),
        "exceptions that are no longer needed: {stale:?}"
    );
    Ok(())
}

/// The package as the previous generation had it: every converted Intake bonus shows its source text
/// and a curated bonus that now has a derived display text had none.
fn before_normalization(package: &ValidatedCatalogue) -> AppResult<ValidatedCatalogue> {
    fn revert(value: &mut Value, curated: bool) {
        match value {
            Value::Object(fields) => {
                if fields.contains_key("stage") && fields.contains_key("display_text") {
                    if curated {
                        fields.remove("display_text");
                    } else {
                        let source = fields["source_text"].clone();
                        fields.insert("display_text".into(), source);
                    }
                }
                for v in fields.values_mut() {
                    revert(v, curated);
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|v| revert(v, curated)),
            _ => {}
        }
    }
    let report = json(&root().join("display-normalization.json"));
    let untouched: BTreeSet<&str> = report["definitions_untouched"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let curated: BTreeSet<&str> = report["definitions_curated_normalized"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let docs = package
        .documents()
        .iter()
        .map(|s| {
            let mut v: Value = serde_json::from_str(s).unwrap();
            if is_set(&v) && !untouched.contains(v["id"].as_str().unwrap()) {
                let is_curated = curated.contains(v["id"].as_str().unwrap());
                revert(&mut v, is_curated);
            }
            v.to_string()
        })
        .collect();
    ValidatedCatalogue::new(
        package.info().clone(),
        docs,
        package.stats_json().into(),
        package.snapshot().assets.clone(),
    )
}

#[test]
fn normalized_display_updates_unedited_definitions_and_conflicts_with_local_edits() -> AppResult<()>
{
    let next = pack()?;
    let previous = before_normalization(&next)?;
    let changed: BTreeSet<String> = previous
        .documents()
        .iter()
        .zip(next.documents())
        .filter(|(a, b)| {
            serde_json::from_str::<Value>(a).unwrap() != serde_json::from_str::<Value>(b).unwrap()
        })
        .map(|(_, b)| {
            format!(
                "content:{}",
                serde_json::from_str::<Value>(b).unwrap()["id"]
                    .as_str()
                    .unwrap()
            )
        })
        .collect();
    assert!(changed.len() > 90, "{}", changed.len());

    // Nothing was edited locally: every changed definition updates, none conflicts.
    let mut repo = SqliteCatalogue::in_memory()?;
    repo.apply_package(&previous)?;
    let plan = repo.plan_package(&next)?;
    assert!(plan.conflicts.is_empty(), "{:?}", plan.conflicts);
    let report = repo.apply_package(&next)?;
    assert!(report.conflicts.is_empty(), "{:?}", report.conflicts);
    assert_eq!(
        report.updated.iter().cloned().collect::<BTreeSet<_>>(),
        changed
    );
    let again = repo.apply_package(&next)?;
    assert!(again.updated.is_empty() && again.conflicts.is_empty());

    // A definition edited locally keeps the edit and is reported as a conflict.
    let mut repo = SqliteCatalogue::in_memory()?;
    repo.apply_package(&previous)?;
    let docs = previous
        .documents()
        .iter()
        .map(|s| {
            let mut v: Value = serde_json::from_str(s).unwrap();
            if v["id"] == "accessory_set:yaksa" {
                v["pair_bonuses"][0]["display_text"] = "My own wording".into();
            }
            v.to_string()
        })
        .collect();
    let local = ValidatedCatalogue::new(
        previous.info().clone(),
        docs,
        previous.stats_json().into(),
        previous.snapshot().assets.clone(),
    )?;
    repo.replace_catalogue(&local)?;
    let report = repo.apply_package(&next)?;
    assert_eq!(report.conflicts, vec!["content:accessory_set:yaksa"]);
    assert_eq!(report.updated.len(), changed.len() - 1);
    let kept = serde_json::to_value(
        repo.get_content(&"accessory_set:yaksa".into())?
            .expect("kept"),
    )?;
    assert_eq!(kept["pair_bonuses"][0]["display_text"], "My own wording");
    assert_eq!(
        kept["pair_bonuses"][0]["source_text"],
        "Decrease enemy CC Rate +46%"
    );
    Ok(())
}

// --- end to end: the structured decision, the Static Summary and the hover ---------------------

const SLOTS: [&str; 8] = [
    "headband", "necklace", "pendant", "amulet", "bangle", "bracelet", "gloves", "ring",
];

fn repository() -> AppResult<application::catalogue::InMemoryCatalogue> {
    let mut repo = application::catalogue::InMemoryCatalogue::default();
    import_catalogue(&mut repo, &pack()?)?;
    Ok(repo)
}

/// The listed slots of one accessory set, all at one stage.
fn loadout(set: &str, slots: &[&str], stage: &str) -> domain::ManualAccessoryLoadout {
    let mut v = serde_json::json!({});
    for slot in slots {
        v[slot] = serde_json::json!({
            "set_id": format!("accessory_set:{set}"),
            "piece_id": format!("accessory_piece:{set}_{slot}"),
            "stage": stage,
        });
    }
    serde_json::from_value(v).unwrap()
}

fn total(dto: &application::accessory_build::AccessoryBuildDto, stat: &str) -> f64 {
    dto.raw
        .summary
        .iter()
        .filter(|s| s.stat_id.0 == stat && s.operation == domain::Operation::AddPercentPoints)
        .map(|s| s.value)
        .sum()
}

fn shown<'a>(
    dto: &'a application::accessory_build::AccessoryBuildDto,
    family: &str,
) -> &'a application::presentation::BonusDto {
    dto.pairs
        .iter()
        .find(|p| {
            p.category
                .as_deref()
                .is_some_and(|c| c.eq_ignore_ascii_case(family))
        })
        .and_then(|p| p.bonus.as_ref())
        .unwrap_or_else(|| {
            panic!(
                "{family} pair is not active: {:?}",
                dto.pairs
                    .iter()
                    .map(|p| (p.category.clone(), p.state, p.reason.clone()))
                    .collect::<Vec<_>>()
            )
        })
}

#[test]
fn decided_cc_resistance_is_structured_summed_displayed_and_sourced() -> AppResult<()> {
    use application::accessory_build::evaluate_build;
    let repo = repository()?;
    // Summoning: four pairs of +30 and the full set +10, all from `Decrease CC Rate`.
    let r = evaluate_build(&repo, &loadout("summoning", &SLOTS, "BASE"))?;
    assert_eq!(total(&r, "stat:control_resistance"), 130.0);
    let row = r
        .summary
        .iter()
        .find(|s| s.stat == "CC Resistance")
        .unwrap();
    assert_eq!(row.value, "+130%");
    for family in ["FORCE", "CHAKRA", "AGILITY", "POWER"] {
        let bonus = shown(&r, family);
        assert!(
            bonus
                .display_text
                .as_deref()
                .unwrap()
                .contains("CC Resistance +30%")
        );
        assert!(
            bonus
                .source_text
                .as_deref()
                .unwrap()
                .contains("Decrease CC Rate +30%")
        );
        assert!(
            !bonus
                .display_text
                .as_deref()
                .unwrap()
                .contains("Decrease CC Rate")
        );
    }
    let full = r.full_set.bonus.as_ref().unwrap();
    assert!(
        full.display_text
            .as_deref()
            .unwrap()
            .contains("CC Resistance +10%")
    );
    assert!(
        full.source_text
            .as_deref()
            .unwrap()
            .contains("Decrease CC Rate +10%")
    );
    // The hover consumes the same bonus DTOs: the main text reads CC Resistance, Original source keeps
    // the literal wording.
    let hovered: Vec<_> = r
        .previews
        .iter()
        .flat_map(|p| &p.bonuses)
        .filter_map(|b| b.active.as_ref())
        .collect();
    assert!(!hovered.is_empty());
    for bonus in hovered {
        assert!(
            bonus
                .display_text
                .as_deref()
                .unwrap()
                .contains("CC Resistance")
        );
        assert!(
            bonus
                .source_text
                .as_deref()
                .unwrap()
                .contains("Decrease CC Rate")
        );
    }
    // Amenonuhoko: one AGILITY pair, +32, beside a skill-triggered clause that stays unstructured text.
    let a = evaluate_build(
        &repo,
        &loadout("amenonuhoko", &["bangle", "bracelet"], "BASE"),
    )?;
    assert_eq!(total(&a, "stat:control_resistance"), 32.0);
    let bonus = shown(&a, "AGILITY");
    assert!(
        bonus
            .display_text
            .as_deref()
            .unwrap()
            .contains("CC Resistance +32%")
    );
    assert!(
        bonus
            .source_text
            .as_deref()
            .unwrap()
            .contains("Decrease CC Rate +32%")
    );
    Ok(())
}

#[test]
fn generic_defense_reads_defense_while_both_defenses_stay_separate_contributions() -> AppResult<()>
{
    use application::accessory_build::evaluate_build;
    let repo = repository()?;
    // Sand Burial CHAKRA pair: source `Strat/Phys Defense +50%`.
    let r = evaluate_build(
        &repo,
        &loadout("sand_burial", &["pendant", "amulet"], "BASE"),
    )?;
    let bonus = shown(&r, "CHAKRA");
    assert!(
        bonus
            .source_text
            .as_deref()
            .unwrap()
            .contains("Strat/Phys Defense +50%")
    );
    let display = bonus.display_text.as_deref().unwrap();
    assert!(display.contains("Defense +50%") && !display.contains("Strat/Phys"));
    // Mechanics unchanged: two contributions, each its own Static Summary row, and a filter on either
    // channel counts the generic wording because it already is both stats.
    assert_eq!(total(&r, "stat:physical_defense"), 50.0);
    assert_eq!(total(&r, "stat:strategy_defense"), 50.0);
    assert!(
        r.summary
            .iter()
            .any(|s| s.stat == "Physical Defense" && s.value == "+50%")
    );
    assert!(
        r.summary
            .iter()
            .any(|s| s.stat == "Strategy Defense" && s.value == "+50%")
    );
    assert!(r.summary.iter().all(|s| s.stat != "Defense"));
    Ok(())
}

#[test]
fn display_groups_are_registered_validated_and_survive_the_update() -> AppResult<()> {
    let next = pack()?;
    let groups = &next.snapshot().stats.display_groups;
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].display_name, "Defense");
    assert_eq!(
        groups[0]
            .stat_ids
            .iter()
            .map(|s| s.0.as_str())
            .collect::<Vec<_>>(),
        ["stat:physical_defense", "stat:strategy_defense"]
    );
    // An installed catalogue keeps the group after the update, and a group over an unknown stat is refused.
    let mut repo = SqliteCatalogue::in_memory()?;
    repo.apply_package(&next)?;
    let stored = repo.snapshot()?.expect("installed");
    assert_eq!(stored.stats.display_groups[0].display_name, "Defense");
    let mut bad: Value = serde_json::from_str(next.stats_json())?;
    bad["display_groups"][0]["stat_ids"][1] = "stat:no_such_stat".into();
    assert!(
        ValidatedCatalogue::new(
            next.info().clone(),
            next.documents().to_vec(),
            bad.to_string(),
            next.snapshot().assets.clone(),
        )
        .is_err()
    );
    Ok(())
}
