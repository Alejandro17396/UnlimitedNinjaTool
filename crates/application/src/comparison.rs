//! Read-only capture and comparison use cases. Selections are copied, not linked to builders or
//! saved rows; every evaluation of A/B uses the same immutable catalogue snapshot.
use crate::{AppResult, catalogue::*, presentation, saved_loadouts::SavedKind, user_data::*};
use domain::*;
use engine::comparison::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum Recipe {
    EquipmentBuild {
        loadout: ManualEquipmentLoadout,
    },
    EquipmentSet {
        set_id: ContentId,
        stage: Stage,
        weapon: Option<PieceId>,
        #[serde(default)]
        choices: BTreeMap<EquipmentSlot, PieceId>,
    },
    EquipmentPiece {
        selection: EquipmentSelection,
    },
    AccessoryBuild {
        loadout: ManualAccessoryLoadout,
    },
    AccessorySet {
        set_id: ContentId,
        stage: Stage,
    },
    NinjaBuild {
        build: Box<ManualNinjaBuild>,
    },
    NinjaBase {
        character_id: ContentId,
        awakening_stage: Stage,
    },
    FormationBuild {
        formation: Box<ManualFormation>,
    },
}
impl Recipe {
    pub fn domain(&self) -> Domain {
        match self {
            Self::FormationBuild { .. } => Domain::Formation,
            Self::EquipmentBuild { .. }
            | Self::EquipmentSet { .. }
            | Self::EquipmentPiece { .. } => Domain::Equipment,
            Self::AccessoryBuild { .. } | Self::AccessorySet { .. } => Domain::Accessory,
            _ => Domain::Ninja,
        }
    }
    pub fn source_type(&self) -> &'static str {
        match self {
            Self::EquipmentBuild { .. }
            | Self::AccessoryBuild { .. }
            | Self::NinjaBuild { .. }
            | Self::FormationBuild { .. } => "BUILD",
            _ => "BASE",
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum Source {
    Recipe {
        recipe: Box<Recipe>,
        name: Option<String>,
        origin: String,
    },
    Saved {
        domain: Domain,
        id: i64,
    },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionSnapshot {
    /// Concrete copied selections. A Library set is materialized exactly once, on capture.
    pub recipe: Recipe,
    #[serde(default)]
    pub catalogue_recipe: Option<Recipe>,
    pub name: String,
    pub origin: String,
    pub captured_at: String,
    #[serde(default)]
    pub captured_catalogue: Option<CatalogueIdentity>,
}
#[derive(Debug, Serialize)]
pub struct Item {
    pub formation: Option<engine::comparison::formation::FormationContext>,
    pub selection: SelectionSnapshot,
    pub domain: Domain,
    pub source_type: &'static str,
    pub catalogue: CatalogueIdentity,
    pub facts: Facts,
    pub issues: Vec<String>,
    pub equipped: usize,
    pub total: usize,
    pub can_open: bool,
    pub builder_recipe: Option<Recipe>,
    pub metadata: Value,
    pub attributes: Value,
    pub documentary: Vec<presentation::ProseDto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recorded_prose: Vec<presentation::ProseDto>,
    pub effect_rows: BTreeMap<String, Vec<presentation::EffectRowDto>>,
    pub bonus_rows: BTreeMap<String, Vec<presentation::EffectRowDto>>,
    pub effect_reasons: BTreeMap<String, Vec<crate::ninja_build::ReasonDto>>,
    /// Resolved display data only; never participates in semantic/numeric comparison.
    pub visual_name: String,
    pub asset_id: Option<String>,
    pub visual_slots: BTreeMap<String, VisualSlot>,
    /// The Builders' existing presentation of this evaluation, keyed by domain/slot.
    pub piece_previews: BTreeMap<String, crate::preview::PiecePreviewDto>,
    pub self_nature_options: Vec<SelfNatureOption>,
}
#[derive(Debug, Serialize)]
pub struct VisualSlot {
    pub slot: String,
    pub piece_id: Option<String>,
    pub name: Option<String>,
    pub set_name: Option<String>,
    pub set_id: Option<String>,
    pub stage: Option<String>,
    pub asset_id: Option<String>,
}
fn visual_slots(
    s: &CatalogueSnapshot,
    recipe: Option<&Recipe>,
) -> AppResult<BTreeMap<String, VisualSlot>> {
    let mut slots = BTreeMap::new();
    let (equipment, accessories) = match recipe {
        Some(Recipe::NinjaBuild { build }) => (Some(&build.equipment), Some(&build.accessories)),
        Some(Recipe::EquipmentBuild { loadout }) => (Some(loadout), None),
        Some(Recipe::AccessoryBuild { loadout }) => (None, Some(loadout)),
        _ => (None, None),
    };
    // Reuse the Builders' existing asset lookup and Saved resolution; no image or slot
    // selection rule is introduced here. Missing references keep their diagnostic facts.
    if let Some(loadout) = equipment {
        for slot in loadout.describe(s).slots {
            let selection = slot.selection.as_ref();
            let asset_id = selection.and_then(|v| asset_for(s, &v.piece_id, AssetRole::ItemImage));
            slots.insert(
                format!("EQUIPMENT/{}", slot.slot),
                VisualSlot {
                    slot: slot.slot_label,
                    piece_id: selection.map(|v| v.piece_id.clone()),
                    name: selection.and_then(|v| v.piece_name.clone()),
                    set_name: selection.and_then(|v| v.set_name.clone()),
                    set_id: selection.map(|v| v.set_id.clone()),
                    stage: selection.map(|v| v.stage_label.clone()),
                    asset_id,
                },
            );
        }
    }
    if let Some(loadout) = accessories {
        for slot in loadout.describe(s).slots {
            let selection = slot.selection.as_ref();
            let asset_id = selection.and_then(|v| asset_for(s, &v.piece_id, AssetRole::ItemImage));
            slots.insert(
                format!("ACCESSORY/{}", slot.slot),
                VisualSlot {
                    slot: slot.slot_label,
                    piece_id: selection.map(|v| v.piece_id.clone()),
                    name: selection.and_then(|v| v.piece_name.clone()),
                    set_name: selection.and_then(|v| v.set_name.clone()),
                    set_id: selection.map(|v| v.set_id.clone()),
                    stage: selection.map(|v| v.stage_label.clone()),
                    asset_id,
                },
            );
        }
    }
    Ok(slots)
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub a: Option<SelectionSnapshot>,
    pub b: Option<SelectionSnapshot>,
}
/// Presentation hint for an increase, using the existing strategic vocabulary.
#[derive(Debug, Serialize)]
pub struct StatDirection {
    pub friendly: Option<engine::strategic::Direction>,
    pub enemy: Option<engine::strategic::Direction>,
}

fn direction_for_increase(id: &str, enemy: bool) -> Option<engine::strategic::Direction> {
    let (axis, direction) = engine::strategic::classify_stat(id, enemy, true);
    (axis != engine::strategic::Axis::Unclassified).then_some(direction)
}

#[derive(Debug, Serialize)]
pub struct Response {
    pub recorded_grants: [Vec<engine::comparison::player::RecordedRankedGrant>; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player: Option<engine::comparison::player::Views>,
    pub formation: Option<crate::formation_comparison::FormationDifferences>,
    pub catalogue: CatalogueIdentity,
    pub a: Option<Item>,
    pub b: Option<Item>,
    pub differences: Option<Differences>,
    pub stat_labels: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub stat_directions: BTreeMap<String, StatDirection>,
}
fn equipment<'a>(s: &'a CatalogueSnapshot, id: &ContentId) -> Option<&'a EquipmentSetDefinition> {
    s.contents.iter().find_map(|c| match c {
        Content::EquipmentSetDefinition(d) if d.id == *id => Some(d),
        _ => None,
    })
}
fn accessory<'a>(s: &'a CatalogueSnapshot, id: &ContentId) -> Option<&'a AccessorySetDefinition> {
    s.contents.iter().find_map(|c| match c {
        Content::AccessorySetDefinition(d) if d.id == *id => Some(d),
        _ => None,
    })
}
fn ninja<'a>(s: &'a CatalogueSnapshot, id: &ContentId) -> Option<&'a NinjaDefinition> {
    s.contents.iter().find_map(|c| match c {
        Content::NinjaDefinition(d) if d.id == *id => Some(d),
        _ => None,
    })
}

/// Materialize an explicit catalogue preview; no weapon or unavailable stage is guessed.
pub fn materialize(s: &CatalogueSnapshot, r: &Recipe) -> AppResult<Recipe> {
    Ok(match r {
        Recipe::EquipmentSet {
            set_id,
            stage,
            weapon,
            choices,
        } => {
            let d = equipment(s, set_id).ok_or("Equipment set is no longer in the catalogue")?;
            if let (Some(a), Some(b)) = (choices.get(&EquipmentSlot::Weapon), weapon)
                && a != b
            {
                return Err("Conflicting weapon choices".into());
            }
            let mut slots = serde_json::Map::new();
            for slot in EquipmentSlot::ALL {
                let pieces: Vec<_> = d.pieces.iter().filter(|p| p.slot == *slot).collect();
                let chosen = choices.get(slot).or_else(|| {
                    (*slot == EquipmentSlot::Weapon)
                        .then_some(weapon.as_ref())
                        .flatten()
                });
                let p = if let Some(id) = chosen {
                    pieces
                        .iter()
                        .find(|p| p.id == *id)
                        .copied()
                        .ok_or("Selected piece is not an alternative for this slot")?
                } else if pieces.len() == 1 {
                    pieces[0]
                } else {
                    return Err(format!("Choose exactly one piece for {slot:?}").into());
                };
                slots.insert(
                    serde_json::to_value(slot)?.as_str().unwrap().to_lowercase(),
                    json!({"set_id":set_id,"piece_id":p.id,"stage":stage}),
                );
            }
            Recipe::EquipmentBuild {
                loadout: serde_json::from_value(Value::Object(slots))?,
            }
        }
        Recipe::EquipmentPiece { selection } => {
            let d = equipment(s, &selection.set_id)
                .ok_or("Equipment set is no longer in the catalogue")?;
            let p = d
                .pieces
                .iter()
                .find(|p| p.id == selection.piece_id)
                .ok_or("Equipment piece is no longer in the catalogue")?;
            let key = serde_json::to_value(p.slot)?
                .as_str()
                .unwrap()
                .to_lowercase();
            Recipe::EquipmentBuild {
                loadout: serde_json::from_value(json!({key:selection}))?,
            }
        }
        Recipe::AccessorySet { set_id, stage } => {
            let d = accessory(s, set_id).ok_or("Accessory set is no longer in the catalogue")?;
            let mut slots = serde_json::Map::new();
            for slot in AccessorySlot::ALL {
                let pieces: Vec<_> = d.pieces.iter().filter(|p| p.slot == *slot).collect();
                if pieces.len() != 1 {
                    return Err("Catalogue set does not identify one piece for every slot".into());
                }
                slots.insert(
                    serde_json::to_value(slot)?.as_str().unwrap().to_lowercase(),
                    json!({"set_id":set_id,"piece_id":pieces[0].id,"stage":stage}),
                );
            }
            Recipe::AccessoryBuild {
                loadout: serde_json::from_value(Value::Object(slots))?,
            }
        }
        Recipe::NinjaBase {
            character_id,
            awakening_stage,
        } => Recipe::NinjaBuild {
            build: Box::new(ManualNinjaBuild {
                pvp: None,
                profile: ProfileNinja {
                    character_id: character_id.clone(),
                    nature: Nature::None,
                    awakening_stage: awakening_stage.clone(),
                    opponent: None,
                },
                equipment: Default::default(),
                accessories: Default::default(),
            }),
        },
        other => other.clone(),
    })
}
pub fn capture(
    s: &CatalogueSnapshot,
    source: Source,
    user: &(
         impl SavedNinjaBuildRepository
         + SavedLoadoutRepository<ManualEquipmentLoadout>
         + SavedLoadoutRepository<ManualAccessoryLoadout>
         + SavedFormationRepository
     ),
    at: &str,
) -> AppResult<SelectionSnapshot> {
    let (recipe, name, origin) = match source {
        Source::Recipe {
            recipe,
            name,
            origin,
        } => {
            let recipe = *recipe;
            let default = match &recipe {
                Recipe::EquipmentSet { set_id, .. }
                | Recipe::EquipmentPiece {
                    selection: EquipmentSelection { set_id, .. },
                } => equipment(s, set_id).map(|d| d.name.clone()),
                Recipe::AccessorySet { set_id, .. } => accessory(s, set_id).map(|d| d.name.clone()),
                Recipe::NinjaBase { character_id, .. } => {
                    ninja(s, character_id).map(|d| d.name.clone())
                }
                Recipe::NinjaBuild { build } => {
                    ninja(s, &build.profile.character_id).map(|d| d.name.clone())
                }
                _ => None,
            };
            (
                recipe,
                name.or(default).unwrap_or("Captured build".into()),
                origin,
            )
        }
        Source::Saved { domain, id } => match domain {
            Domain::Formation => {
                let saved = user
                    .get_formation(SavedFormationId(id))?
                    .ok_or("Saved Formation no longer exists")?;
                (
                    Recipe::FormationBuild {
                        formation: Box::new(saved.formation),
                    },
                    saved.name,
                    format!("SAVED_FORMATION:{id}"),
                )
            }
            Domain::Equipment => {
                let saved = SavedLoadoutRepository::<ManualEquipmentLoadout>::get(
                    user,
                    SavedLoadoutId(id),
                )?
                .ok_or("Saved loadout no longer exists")?;
                (
                    Recipe::EquipmentBuild {
                        loadout: saved.loadout,
                    },
                    saved.name,
                    "SAVED".into(),
                )
            }
            Domain::Accessory => {
                let saved = SavedLoadoutRepository::<ManualAccessoryLoadout>::get(
                    user,
                    SavedLoadoutId(id),
                )?
                .ok_or("Saved loadout no longer exists")?;
                (
                    Recipe::AccessoryBuild {
                        loadout: saved.loadout,
                    },
                    saved.name,
                    "SAVED".into(),
                )
            }
            Domain::Ninja => {
                let saved = user
                    .get_build(SavedNinjaBuildId(id))?
                    .ok_or("Saved Ninja Build no longer exists")?;
                (
                    Recipe::NinjaBuild {
                        build: Box::new(saved.build),
                    },
                    saved.name,
                    "SAVED".into(),
                )
            }
        },
    };
    let catalogue_recipe = (recipe.source_type() == "BASE").then(|| recipe.clone());
    let recipe = materialize(s, &recipe)?;
    Ok(SelectionSnapshot {
        recipe,
        catalogue_recipe,
        name,
        origin,
        captured_at: at.into(),
        captured_catalogue: Some(s.identity()),
    })
}
fn source_name(s: &CatalogueSnapshot, source: &Value) -> String {
    let origin = source["origin"].as_str().unwrap_or("");
    let id = source
        .pointer("/build_source/set_id")
        .or_else(|| source.pointer("/set_id"))
        .or_else(|| source.pointer("/ninja_id"))
        .and_then(Value::as_str);
    let name = id
        .and_then(|id| {
            s.contents
                .iter()
                .find(|c| entry(c).id.0 == id)
                .map(|c| entry(c).name)
        })
        .unwrap_or_else(|| origin.into());
    let stage = source
        .pointer("/build_source/stage")
        .and_then(Value::as_str)
        .unwrap_or("");
    if let (Some(id), Some(raw)) = (id, source.get("ability"))
        && let (Some(n), Ok(ability)) = (
            ninja(s, &id.into()),
            serde_json::from_value::<engine::NinjaAbility>(raw.clone()),
        )
    {
        return format!(
            "{name} · {}",
            crate::ninja_build::ability_label(&ability, n)
        );
    }
    let piece = source
        .pointer("/build_source/piece_id")
        .and_then(Value::as_str)
        .map(presentation::label);
    let threshold = source
        .pointer("/build_source/threshold")
        .and_then(Value::as_u64);
    let pair = source
        .pointer("/build_source/pair")
        .and_then(Value::as_str)
        .map(presentation::label);
    if let Some(piece) = piece {
        return format!("{name} · {piece} · {stage}");
    }
    if let Some(pair) = pair {
        return format!("{name} · {pair} pair · {stage}");
    }
    if let Some(threshold) = threshold {
        return format!("{name} · {threshold}-piece bonus · {stage}");
    }
    format!("{name} {stage}").trim().into()
}
fn present(
    s: &CatalogueSnapshot,
    f: &mut Facts,
) -> AppResult<BTreeMap<String, Vec<presentation::EffectRowDto>>> {
    let mut rows = BTreeMap::new();
    for p in &mut f.profile_contributions {
        p.part.source["description"] = json!(source_name(s, &p.part.source));
        if let Some(target) = p.part.source.get("target") {
            let target: TargetSelector = serde_json::from_value(target.clone())?;
            p.part.source["target_label"] = json!(presentation::target(&target));
        }
    }
    for n in &mut f.numeric {
        for p in &mut n.parts {
            p.source["description"] = json!(source_name(s, &p.source));
            if let Some(effect) = f.effects.iter().find(|e| {
                e.source["effect_id"] == p.source["effect_id"]
                    && e.source["origin"] == p.source["origin"]
                    && e.source.get("build_source") == p.source.get("build_source")
            }) && let Some(target) = effect.semantics.get("target")
            {
                let target: TargetSelector = serde_json::from_value(target.clone())?;
                p.source["target_label"] = json!(presentation::target(&target));
            }
        }
    }
    for e in &mut f.effects {
        let name = source_name(s, &e.source);
        e.source["description"] = json!(name);
        let mut raw = e.semantics.clone();
        raw["id"] = e
            .source
            .get("effect_id")
            .cloned()
            .unwrap_or(json!(e.lineage));
        let effect: Effect = serde_json::from_value(raw)?;
        let rendered = presentation::rows(&[effect], &name, &s.stats)?;
        e.label = rendered
            .iter()
            .map(|r| format!("{} {}", r.effect, r.value))
            .collect::<Vec<_>>()
            .join(" · ");
        rows.insert(e.lineage.clone(), rendered);
    }
    for c in &mut f.components {
        if let Some(id) = c.semantics.get("set_id").and_then(Value::as_str) {
            c.source["description"] = json!(
                s.contents
                    .iter()
                    .find(|x| entry(x).id.0 == id)
                    .map(|x| entry(x).name)
                    .unwrap_or(id.into())
            );
        }
    }
    for i in &mut f.immunities {
        i.label = presentation::immunity_label(&i.label);
        i.source["description"] = json!(source_name(s, &i.source));
    }
    Ok(rows)
}
pub fn evaluate_item(s: &CatalogueSnapshot, selection: &SelectionSnapshot) -> AppResult<Item> {
    if let Recipe::FormationBuild { formation } = &selection.recipe {
        return crate::formation_comparison::evaluate(s, selection, formation);
    }
    let domain = selection.recipe.domain();
    let mut f = Facts::new(domain);
    let mut issues = vec![];
    let mut equipped = 0;
    let total = match domain {
        Domain::Equipment => 6,
        Domain::Accessory => 8,
        Domain::Ninja => 14,
        Domain::Formation => 4,
    };
    let mut metadata = json!({});
    let mut attributes = Value::Null;
    let mut documentary = vec![];
    let mut recorded_prose = vec![];
    let mut can_open = true;
    let mut piece_previews = BTreeMap::new();
    let recipe = match materialize(s, &selection.recipe) {
        Ok(r) => Some(r),
        Err(e) => {
            issues.push(e.to_string());
            can_open = false;
            None
        }
    };
    let equipments: Vec<_> = s
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::EquipmentSetDefinition(d) => Some(d),
            _ => None,
        })
        .collect();
    let accessories: Vec<_> = s
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::AccessorySetDefinition(d) => Some(d),
            _ => None,
        })
        .collect();
    if let Some(r) = &recipe {
        match r {
            Recipe::EquipmentBuild { loadout } => {
                equipped = loadout.occupied();
                let described = loadout.describe(s);
                issues.extend(
                    described
                        .slots
                        .iter()
                        .filter_map(|s| s.issue.as_ref().map(|i| i.message.clone())),
                );
                if issues.is_empty() {
                    let raw = engine::equipment_build::evaluate_equipment_build(
                        loadout,
                        &equipments,
                        &s.stats,
                    )?;
                    f = normalize_equipment(&raw);
                    piece_previews.extend(
                        crate::equipment_build::build_dto_with(
                            s,
                            &equipments,
                            &crate::equipment_build::selected_options(s, loadout)?,
                            loadout,
                            raw,
                        )?
                        .previews
                        .into_iter()
                        .map(|p| (format!("EQUIPMENT/{}", p.slot), p)),
                    );
                } else {
                    f.components = described
                        .slots
                        .iter()
                        .map(|slot| SemanticFact {
                            lineage: format!("EQUIPMENT/{}", slot.slot),
                            label: slot.slot_label.clone(),
                            semantics: json!(slot.selection),
                            source: json!({}),
                            reasons: slot.issue.iter().map(|i| i.code.clone()).collect(),
                        })
                        .collect();
                    can_open = false;
                }
            }
            Recipe::AccessoryBuild { loadout } => {
                equipped = loadout.occupied();
                let described = loadout.describe(s);
                issues.extend(
                    described
                        .slots
                        .iter()
                        .filter_map(|s| s.issue.as_ref().map(|i| i.message.clone())),
                );
                if issues.is_empty() {
                    let raw = engine::accessory_build::evaluate_accessory_build(
                        loadout,
                        &accessories,
                        &s.stats,
                    )?;
                    f = normalize_accessories(&raw);
                    piece_previews.extend(
                        crate::accessory_build::build_dto_with(
                            s,
                            &accessories,
                            &crate::accessory_build::selected_options(s, loadout)?,
                            loadout,
                            raw,
                        )?
                        .previews
                        .into_iter()
                        .map(|p| (format!("ACCESSORY/{}", p.slot), p)),
                    );
                } else {
                    f.components = described
                        .slots
                        .iter()
                        .map(|slot| SemanticFact {
                            lineage: format!("ACCESSORY/{}", slot.slot),
                            label: slot.slot_label.clone(),
                            semantics: json!(slot.selection),
                            source: json!({}),
                            reasons: slot.issue.iter().map(|i| i.code.clone()).collect(),
                        })
                        .collect();
                    can_open = false;
                }
            }
            Recipe::NinjaBuild { build } => {
                equipped = build.equipment.occupied() + build.accessories.occupied();
                metadata = json!(build.profile);
                let problems = crate::saved_ninja_builds::issues_of(build, s)?;
                can_open = crate::saved_ninja_builds::blocking(&problems).is_empty();
                issues = problems.iter().map(|i| i.message.clone()).collect();
                if let Some(n) = ninja(s, &build.profile.character_id) {
                    recorded_prose = presentation::ninja_prose(n);
                    let e = build.equipment.describe(s);
                    let a = build.accessories.describe(s);
                    let valid_e = e.slots.iter().all(|x| x.issue.is_none());
                    let valid_a = a.slots.iter().all(|x| x.issue.is_none());
                    let raw = engine::ninja_build::evaluate_ninja_build(
                        &engine::ninja_build::NinjaBuildInput {
                            ninja: n,
                            profile: &build.profile,
                            equipment: valid_e.then_some(&build.equipment),
                            accessories: valid_a.then_some(&build.accessories),
                            equipment_sets: &equipments,
                            accessory_sets: &accessories,
                            stats: &s.stats,
                        },
                    )?;
                    f = normalize_ninja(&raw, &build.profile);
                    if let Some(equipment) = raw.equipment {
                        piece_previews.extend(
                            crate::equipment_build::build_dto_with(
                                s,
                                &equipments,
                                &crate::equipment_build::selected_options(s, &build.equipment)?,
                                &build.equipment,
                                equipment,
                            )?
                            .previews
                            .into_iter()
                            .map(|p| (format!("EQUIPMENT/{}", p.slot), p)),
                        );
                    }
                    if let Some(accessory_result) = raw.accessories {
                        piece_previews.extend(
                            crate::accessory_build::build_dto_with(
                                s,
                                &accessories,
                                &crate::accessory_build::selected_options(s, &build.accessories)?,
                                &build.accessories,
                                accessory_result,
                            )?
                            .previews
                            .into_iter()
                            .map(|p| (format!("ACCESSORY/{}", p.slot), p)),
                        );
                    }
                    attributes = json!(n.base_attributes);
                    f.components.push(SemanticFact {
                        lineage: "NINJA/REGISTERED_ATTRIBUTES".into(),
                        label: "Registered attributes / growth (not contributions)".into(),
                        semantics: attributes.clone(),
                        source: json!({"origin":"NINJA"}),
                        reasons: vec![],
                    });
                    if raw.ninja.is_some() {
                        let signals = engine::strategic::extract::ninja_signals(
                            n,
                            &build.profile.awakening_stage,
                            &s.stats,
                        )?;
                        documentary = signals
                            .not_evaluated
                            .iter()
                            .map(|x| presentation::ProseDto {
                                awakening_stage: None,
                                heading: x.location.clone(),
                                name: format!("{:?}", x.reason),
                                original: None,
                                note: Some(x.text.clone()),
                            })
                            .collect();
                        f.documentation.extend(signals.not_evaluated.iter().map(|x|SemanticFact{lineage:format!("NINJA/{}/{}",build.profile.character_id,x.location),label:x.location.clone(),semantics:json!({"text":x.text,"reason":x.reason,"availability":x.availability}),source:json!({"origin":"NINJA","ninja_id":build.profile.character_id}),reasons:vec![]}));
                    }
                    for (origin, described) in [("EQUIPMENT", e), ("ACCESSORY", a)] {
                        for slot in described.slots.iter().filter(|slot| slot.issue.is_some()) {
                            f.components.push(SemanticFact {
                                lineage: format!("{origin}/{}", slot.slot),
                                label: slot.slot_label.clone(),
                                semantics: json!(slot.selection),
                                source: json!({"origin":origin}),
                                reasons: slot.issue.iter().map(|i| i.code.clone()).collect(),
                            });
                        }
                    }
                } else {
                    f.evaluable = false;
                }
            }
            _ => unreachable!(),
        }
    }
    if !can_open {
        f.evaluable = false;
    }
    let effect_rows = present(s, &mut f)?;
    let effect_reasons = f
        .effects
        .iter()
        .map(|e| {
            (
                e.lineage.clone(),
                e.reasons
                    .iter()
                    .map(|r| crate::ninja_build::reason_in(r, false))
                    .collect(),
            )
        })
        .collect();
    let mut bonus_rows = BTreeMap::new();
    for bonus in &mut f.bonuses {
        let name = source_name(s, &bonus.source);
        if let Some(id) = bonus.source.get("set_id").and_then(Value::as_str) {
            bonus.label = bonus.label.replace(id, &name);
        }
        let effects = bonus
            .semantics
            .pointer("/active/effects")
            .or_else(|| bonus.semantics.pointer("/bonus/effects"))
            .and_then(Value::as_array);
        let mut rendered = vec![];
        for (i, raw) in effects.into_iter().flatten().enumerate() {
            let mut raw = raw.clone();
            raw["id"] = json!(format!("{}/{}", bonus.lineage, i));
            let effect: Effect = serde_json::from_value(raw)?;
            rendered.extend(presentation::rows(&[effect], &name, &s.stats)?);
        }
        bonus_rows.insert(bonus.lineage.clone(), rendered);
    }
    let source_type = if selection.catalogue_recipe.is_some() {
        "BASE"
    } else {
        selection.recipe.source_type()
    };
    let visual_slots = visual_slots(s, recipe.as_ref())?;
    let (visual_name, asset_id) = if let Some(Recipe::NinjaBuild { build }) = &recipe {
        (
            ninja(s, &build.profile.character_id)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| "Ninja".into()),
            crate::ninja_build::portrait_of(s, &build.profile.character_id),
        )
    } else {
        let names: std::collections::BTreeSet<_> = visual_slots
            .values()
            .filter_map(|v| v.set_name.clone())
            .collect();
        let name = if names.is_empty() {
            selection.name.clone()
        } else {
            names.into_iter().collect::<Vec<_>>().join(" · ")
        };
        let image = visual_slots.values().find_map(|v| v.asset_id.clone());
        (name, image)
    };
    let self_nature_options = self_nature_options(&f);
    Ok(Item {
        formation: None,
        selection: selection.clone(),
        domain,
        source_type,
        catalogue: s.identity(),
        facts: f,
        issues,
        equipped,
        total,
        can_open,
        builder_recipe: recipe,
        metadata,
        attributes,
        documentary,
        recorded_prose,
        effect_rows,
        bonus_rows,
        effect_reasons,
        visual_name,
        asset_id,
        visual_slots,
        piece_previews,
        self_nature_options,
    })
}
pub fn compare(s: &CatalogueSnapshot, r: &Request) -> AppResult<Response> {
    compare_with_query(s, r, None)
}
pub fn compare_with_query(
    s: &CatalogueSnapshot,
    r: &Request,
    query: Option<engine::comparison::formation::PackageQuery>,
) -> AppResult<Response> {
    if let (Some(a), Some(b)) = (&r.a, &r.b)
        && a.recipe.domain() != b.recipe.domain()
    {
        return Err("INCOMPATIBLE_COMPARISON_DOMAINS".into());
    }
    let a = r.a.as_ref().map(|a| evaluate_item(s, a)).transpose()?;
    let b = r.b.as_ref().map(|b| evaluate_item(s, b)).transpose()?;
    let mut differences = a
        .as_ref()
        .zip(b.as_ref())
        .map(|(a, b)| diff(&a.facts, &b.facts))
        .transpose()?;
    if let Some(d) = &mut differences {
        for row in &mut d.profiles {
            if let Some(p) = &mut row.projection {
                let labels = |selectors: &[Value]| -> AppResult<Vec<String>> {
                    selectors
                        .iter()
                        .map(|v| {
                            let mut selector = v.clone();
                            let choice = selector
                                .as_object_mut()
                                .and_then(|s| s.remove("_comparison_choice"));
                            let t: TargetSelector = serde_json::from_value(selector)?;
                            let label = presentation::target(&t);
                            Ok(match choice {
                                Some(source) => format!("{label} · {}", source_name(s, &source)),
                                None => label,
                            })
                        })
                        .collect()
                };
                p.included_labels = labels(&p.included)?;
                p.excluded_labels = labels(&p.excluded)?;
                p.label = p.included_labels.join(" ∩ ");
            }
        }
    }
    let formation_pair = matches!((&a,&b),(Some(a),Some(b)) if a.domain==Domain::Formation && b.domain==Domain::Formation);
    let a_non_formation = a
        .as_ref()
        .is_some_and(|item| item.domain != Domain::Formation);
    let mut player = a
        .as_ref()
        .zip(b.as_ref())
        .filter(|(a, _)| a.domain != Domain::Formation)
        .map(|(a, b)| engine::comparison::player::compare(&a.facts, &b.facts));
    if let Some(views) = &mut player {
        for term in views.a.iter_mut().chain(&mut views.b) {
            term.source["target_label"] = json!(presentation::target(&term.target));
        }
    }
    let recorded_grants = |item: &Option<Item>| {
        item.iter()
            .flat_map(|item| &item.facts.documentation)
            .filter(|doc| doc.semantics["reason"] == "UNCOVERED_SOURCE_TEXT")
            .filter_map(|doc| {
                engine::comparison::player::recorded_ranked_grant(
                    doc.semantics["text"].as_str()?,
                    &s.stats,
                )
            })
            .collect()
    };
    Ok(Response {
        recorded_grants: [recorded_grants(&a), recorded_grants(&b)],
        player,
        formation: a
            .as_ref()
            .zip(b.as_ref())
            .filter(|(a, b)| a.domain == Domain::Formation && b.domain == Domain::Formation)
            .map(|(a, b)| crate::formation_comparison::compare(s, a, b, query))
            .transpose()?,
        catalogue: s.identity(),
        a,
        b,
        stat_directions: differences
            .as_ref()
            .filter(|_| a_non_formation)
            .into_iter()
            .flat_map(|d| d.profiles.iter().chain(&d.numeric))
            .map(|r| r.key.stat_id.to_string())
            .chain(
                s.stats
                    .stats
                    .iter()
                    .filter(|_| formation_pair)
                    .map(|stat| stat.id.0.clone()),
            )
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .filter_map(|id| {
                let friendly = direction_for_increase(&id, false);
                let enemy = direction_for_increase(&id, true);
                (friendly.is_some() || enemy.is_some())
                    .then_some((id, StatDirection { friendly, enemy }))
            })
            .collect(),
        differences,
        stat_labels: {
            let mut labels: BTreeMap<String, String> = s
                .stats
                .stats
                .iter()
                .map(|x| (x.id.0.clone(), x.display_name.clone()))
                .collect();
            for (id, label) in [
                ("DAMAGE_AVOID_OFFENSE", "Damage/Avoid Offense"),
                ("DAMAGE_AVOID_DEFENSE", "Damage/Avoid Defense"),
                ("FINAL_DAMAGE_OFFENSE", "Final Damage Offense"),
                ("FINAL_DAMAGE_DEFENSE", "Final Damage Defense"),
                ("CONTROL_DEFENSE", "Control Defense"),
            ] {
                labels.insert(format!("basis:{id}"), format!("{label} · nominal pp"));
            }
            labels
        },
    })
}
