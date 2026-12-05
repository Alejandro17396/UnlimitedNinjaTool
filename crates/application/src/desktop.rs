//! Read-only presentation contracts; no transport or storage dependencies.
use crate::{AppResult, CalculationCase, catalogue::*, evaluate_content_case};
use domain::*;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct SummaryDto {
    pub id: String,
    pub name: String,
    pub portrait_id: Option<String>,
    /// Display label; mechanics use `role_code`.
    pub role: Option<String>,
    /// Display label; mechanics use `combat_type_code`.
    pub combat_type: Option<String>,
    /// Typed values of a Ninja (`SUPPORT`, `GENJUTSU`, ...); absent for sets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combat_type_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_year: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_month: Option<u8>,
    /// Awakening stages the Ninja can be resolved at, in order, starting with `BASE`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub awakening_stages: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct FieldDto {
    pub label: String,
    pub value: Option<Value>,
    pub children: Vec<FieldDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct AssetDto {
    pub entity_id: String,
    pub asset_id: String,
    pub role: String,
    pub relative_path: String,
    pub media_type: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct DetailDto {
    pub id: String,
    pub name: String,
    pub sections: Vec<FieldDto>,
    pub assets: Vec<AssetDto>,
    pub player: crate::presentation::PlayerDto,
}
#[derive(Debug, Clone, Serialize)]
pub struct LedgerDto {
    pub source_id: String,
    pub source_actor_id: String,
    pub source_effect_id: Option<String>,
    pub source_piece_id: Option<String>,
    pub actor_id: String,
    pub stat_id: String,
    pub operation: String,
    pub value: f64,
    pub stacking_rule: Option<String>,
    pub cap_policy: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EvaluationDto {
    pub case_id: String,
    pub assertion_failures: Vec<String>,
    pub ledger: Vec<LedgerDto>,
    pub sections: Vec<FieldDto>,
}

fn text(value: &impl Serialize) -> AppResult<String> {
    Ok(serde_json::from_value(serde_json::to_value(value)?)?)
}
fn field(label: impl Into<String>, value: Value) -> FieldDto {
    let label = label.into();
    let children = match &value {
        Value::Object(map) => map.iter().map(|(k, v)| field(k, v.clone())).collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, v)| field(format!("{}", i + 1), v.clone()))
            .collect(),
        _ => {
            return FieldDto {
                label,
                value: Some(value),
                children: vec![],
            };
        }
    };
    FieldDto {
        label,
        value: None,
        children,
    }
}
fn section(label: &str, value: &impl Serialize) -> AppResult<FieldDto> {
    Ok(field(label, serde_json::to_value(value)?))
}

pub fn list_catalogue(
    repository: &impl CatalogueRepository,
    kind: ContentKind,
) -> AppResult<Vec<SummaryDto>> {
    // Validate the consistent snapshot, including stat and asset references, on reads.
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    Ok(list_catalogue_snapshot(&snapshot, kind))
}

pub fn list_catalogue_snapshot(snapshot: &CatalogueSnapshot, kind: ContentKind) -> Vec<SummaryDto> {
    let mut result: Vec<_> = snapshot
        .contents
        .iter()
        .filter_map(|content| {
            let e = entry(content);
            if e.kind != kind {
                return None;
            }
            let ninja = match content {
                Content::NinjaDefinition(n) => Some(n),
                _ => None,
            };
            Some(SummaryDto {
                portrait_id: match content {
                    Content::NinjaDefinition(n) => crate::ninja_build::portrait_of(snapshot, &n.id),
                    Content::EquipmentSetDefinition(set) => equipment_thumbnail(snapshot, set),
                    Content::AccessorySetDefinition(set) => accessory_thumbnail(snapshot, set),
                },
                role: ninja.map(|n| crate::presentation::label(&format!("{:?}", n.role))),
                combat_type: ninja.and_then(|n| {
                    n.combat_type
                        .map(|c| crate::presentation::label(&format!("{c:?}")))
                }),
                role_code: ninja.map(|n| crate::equipment_build::enum_text(&n.role)),
                combat_type_code: ninja.and_then(|n| {
                    n.combat_type
                        .as_ref()
                        .map(crate::equipment_build::enum_text)
                }),
                rating: ninja.and_then(|n| n.rating.clone()),
                release_year: ninja.and_then(|n| n.release_year),
                release_month: ninja.and_then(|n| n.release_month),
                // A Ninja with an awakening label the engine does not know still lists; the
                // Ninja Builder reports the problem for that Ninja when it is selected.
                awakening_stages: ninja
                    .and_then(|n| engine::available_awakening_stages(n).ok())
                    .map(|stages| stages.into_iter().map(|s| s.0).collect())
                    .unwrap_or_default(),
                id: e.id.0,
                name: e.name,
            })
        })
        .collect();
    result.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
    result
}

pub(crate) fn equipment_thumbnail(
    snapshot: &CatalogueSnapshot,
    set: &EquipmentSetDefinition,
) -> Option<String> {
    set_thumbnail(
        snapshot,
        set.pieces
            .iter()
            .find(|p| p.weapon_kind == Some(WeaponKind::Kunai))
            .map(|p| &p.id),
        set.pieces.iter().map(|p| &p.id),
    )
}

pub(crate) fn accessory_thumbnail(
    snapshot: &CatalogueSnapshot,
    set: &AccessorySetDefinition,
) -> Option<String> {
    set_thumbnail(
        snapshot,
        set.pieces
            .iter()
            .find(|p| p.slot == AccessorySlot::Headband)
            .map(|p| &p.id),
        set.pieces.iter().map(|p| &p.id),
    )
}

fn set_thumbnail<'a>(
    snapshot: &CatalogueSnapshot,
    preferred: Option<&PieceId>,
    pieces: impl Iterator<Item = &'a PieceId>,
) -> Option<String> {
    let image = |piece: &PieceId| asset_for(snapshot, &piece.0, AssetRole::ItemImage);
    preferred
        .and_then(image)
        .or_else(|| pieces.filter(|p| Some(*p) != preferred).find_map(image))
}
pub fn catalogue_detail(
    repository: &impl CatalogueRepository,
    kind: ContentKind,
    id: &str,
) -> AppResult<Option<DetailDto>> {
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let Some(content) = snapshot.contents.iter().find(|c| {
        let e = entry(c);
        e.id.0 == id && e.kind == kind
    }) else {
        return Ok(None);
    };
    let summary = entry(content);
    let mut entity_ids = vec![id.to_owned()];
    let mut sections = match content {
        Content::NinjaDefinition(d) => {
            let mut sections = vec![
                section("Role", &d.role)?,
                section("Combat type", &d.combat_type)?,
                section("Talent", &d.talent)?,
                section("Awakenings", &d.talent_awakenings)?,
            ];
            if let Some(attack) = &d.normal_attack {
                sections.push(section("Normal attack", attack)?);
            }
            sections.push(section("Skills", &d.skills)?);
            sections
        }
        Content::EquipmentSetDefinition(d) => {
            entity_ids.extend(d.pieces.iter().map(|p| p.id.0.clone()));
            vec![
                section("Source stage", &d.progression_stage_of_source)?,
                section("Pieces", &d.pieces)?,
                section("Variants", &d.variants)?,
                section("Set bonuses", &d.set_bonuses)?,
            ]
        }
        Content::AccessorySetDefinition(d) => {
            entity_ids.extend(d.pieces.iter().map(|p| p.id.0.clone()));
            vec![
                section("Source stage", &d.progression_stage_of_source)?,
                section("Pieces", &d.pieces)?,
                section("Variants", &d.variants)?,
                section("Pair bonuses", &d.pair_bonuses)?,
                section("Full set bonus", &d.full_set_bonus)?,
            ]
        }
    };
    sections.push(section("Status registry", &snapshot.stats.statuses)?);
    let assets = snapshot
        .assets
        .entity_assets
        .iter()
        .filter(|r| entity_ids.contains(&r.entity_id.0))
        .map(|r| {
            let asset = snapshot
                .assets
                .assets
                .iter()
                .find(|a| a.id == r.asset_id)
                .ok_or("Unresolved asset reference")?;
            Ok(AssetDto {
                entity_id: r.entity_id.0.clone(),
                asset_id: asset.id.as_str().into(),
                role: text(&r.role)?,
                relative_path: asset.relative_path.as_str().into(),
                media_type: asset.media_type.clone(),
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    Ok(Some(DetailDto {
        id: summary.id.0,
        name: summary.name,
        sections,
        assets,
        player: crate::presentation::player(content, &snapshot.stats)?,
    }))
}

pub fn reference_catalogue() -> AppResult<ValidatedCatalogue> {
    ValidatedCatalogue::new(
        PackInfo {
            id: "unlimited-ninja-reference".into(),
            version: "0.6.0".into(),
        },
        [
            include_str!("../../../data/examples/ninjas/natsu_dragneel.json"),
            // Curated CC uses the same generated definition as Intake, not a legacy fork.
            include_str!("../../../data/intake/package/content/ninja_kamado_nezuko.json"),
            include_str!("../../../data/examples/ninjas/shodai_hokage.json"),
            include_str!("../../../data/examples/equipment/yin_yang.json"),
            include_str!("../../../data/examples/accessories/senju.json"),
            include_str!("../../../data/examples/equipment/izanami.json"),
            include_str!("../../../data/examples/equipment/iron_will.json"),
            include_str!("../../../data/examples/accessories/radiance.json"),
            include_str!("../../../data/examples/accessories/guren.json"),
            include_str!("../../../data/examples/accessories/izanami.json"),
            include_str!("../../../data/examples/ninjas/otsutsuki_jigen.json"),
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        include_str!("../../../data/reference/stats.json").into(),
        parse_assets(include_str!("../../../data/assets.json"))?,
    )
}
pub fn demonstration_case() -> AppResult<CalculationCase> {
    crate::parse_case(include_str!(
        "../../../data/tests/static/natsu_aw2_replacement.json"
    ))
}
pub fn evaluate_demonstration(repository: &impl CatalogueRepository) -> AppResult<EvaluationDto> {
    let case = demonstration_case()?;
    let snapshot = repository
        .snapshot()?
        .ok_or("Catalogue has not been imported")?;
    let content = snapshot
        .contents
        .iter()
        .find(|c| entry(c).id.0 == "ninja:natsu_dragneel")
        .ok_or("Natsu demonstration definition is missing")?;
    let result = evaluate_content_case(content, &snapshot.stats, &case)?;
    let ledger = result
        .ledger
        .iter()
        .map(|r| {
            Ok(LedgerDto {
                source_id: r.source_id.0.clone(),
                source_actor_id: r.source_actor_id.0.clone(),
                source_effect_id: r.source_effect_id.as_ref().map(|id| id.0.clone()),
                source_piece_id: r.source_piece_id.as_ref().map(|id| id.0.clone()),
                actor_id: r.actor_id.0.clone(),
                stat_id: r.stat_id.0.clone(),
                operation: text(&r.operation)?,
                value: r.value,
                stacking_rule: r.stacking_rule.clone(),
                cap_policy: r.cap_policy.as_ref().map(text).transpose()?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    Ok(EvaluationDto {
        case_id: case.id.clone(),
        assertion_failures: case.failures(&result),
        ledger,
        sections: vec![
            section("Totals", &result.totals)?,
            section("Immunities", &result.immunities)?,
            section("Active effect IDs", &result.active_effect_ids)?,
            section("Applied effects", &result.applied_effects)?,
            section("Inactive effects", &result.inactive_effects)?,
            section("Unresolved effects", &result.unresolved_effects)?,
            section("Excluded triggers", &result.excluded_triggers)?,
            section("Final stats (unresolved formulas)", &result.final_stats)?,
            section("Normal caps", &result.normal_caps)?,
            section("Warnings", &result.warnings)?,
        ],
    })
}
