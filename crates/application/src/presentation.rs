//! Player-facing read models. Formatting is not evaluation or prose synthesis.
use crate::AppResult;
use domain::*;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct FactDto {
    pub label: String,
    pub value: String,
    pub growth: Option<f64>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ProseDto {
    pub heading: String,
    pub name: String,
    pub original: Option<OriginalText>,
    pub note: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct PieceDto {
    pub id: String,
    pub name: String,
    pub group: String,
    pub stats: Vec<FactDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct BonusDto {
    pub heading: String,
    pub stage: String,
    pub rows: Vec<EffectRowDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct PlayerDto {
    pub facts: Vec<FactDto>,
    pub prose: Vec<ProseDto>,
    pub pieces: Vec<PieceDto>,
    pub bonuses: Vec<BonusDto>,
    pub effects: Vec<EffectRowDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EffectRowDto {
    pub id: String,
    pub effect: String,
    pub value: String,
    pub target: String,
    pub trigger: String,
    pub operation: String,
    pub stacking: String,
    pub cap: String,
    pub chance: String,
    pub duration: String,
    pub source: String,
    pub condition: String,
}
pub fn label(raw: &str) -> String {
    if raw == "UNSPECIFIED" {
        return "Not recorded".into();
    }
    raw.rsplit(':')
        .next()
        .unwrap_or(raw)
        .split('_')
        .filter(|s| !s.is_empty())
        .map(|s| {
            let s = s.to_lowercase();
            let mut c = s.chars();
            c.next()
                .map(|first| first.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
fn enum_label(v: &impl Serialize) -> String {
    label(
        serde_json::to_value(v)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .as_deref()
            .unwrap_or("Unknown"),
    )
}
fn stat_label(id: &StatId, stats: &StatCatalogue) -> String {
    stats
        .stats
        .iter()
        .find(|s| s.id == *id)
        .map(|s| s.display_name.clone())
        .unwrap_or_else(|| label(&id.0))
}
fn fact(label: impl Into<String>, value: impl ToString) -> FactDto {
    FactDto {
        label: label.into(),
        value: value.to_string(),
        growth: None,
    }
}
fn target(t: &TargetSelector) -> String {
    let side = match t.side {
        Side::Self_ => "Self",
        Side::Ally => {
            if t.include_self {
                "Allies including self"
            } else {
                "Allies excluding self"
            }
        }
        Side::Enemy => "Enemies",
    };
    let mut parts = vec![format!(
        "{}{} · {side}",
        enum_label(&t.selection),
        t.quantity.map(|q| format!(" {q}")).unwrap_or_default()
    )];
    for (name, values) in [
        ("Roles", t.roles.iter().map(enum_label).collect::<Vec<_>>()),
        ("Natures", t.natures.iter().map(enum_label).collect()),
        (
            "Combat types",
            t.combat_types.iter().map(enum_label).collect(),
        ),
        (
            "Characters",
            t.character_ids.iter().map(|i| label(&i.0)).collect(),
        ),
        (
            "Groups",
            t.character_group_ids.iter().map(|i| label(&i.0)).collect(),
        ),
    ] {
        if !values.is_empty() {
            parts.push(format!("{name}: {}", values.join(", ")));
        }
    }
    if let Some(main) = t.is_main_character {
        parts.push(format!("Main character: {main}"));
    }
    if let Some(rank) = &t.ranking_key {
        parts.push(format!("Rank: {}", label(rank)));
    }
    if !t.extra.is_empty() {
        parts.push("Additional targeting constraints (see Technical)".into());
    }
    parts.join("; ")
}
fn readable(v: &Value) -> String {
    match v {
        Value::Null => "—".into(),
        Value::String(s) => label(s),
        Value::Array(a) => a.iter().map(readable).collect::<Vec<_>>().join(", "),
        Value::Object(o) => o
            .iter()
            .map(|(k, v)| format!("{}: {}", label(k), readable(v)))
            .collect::<Vec<_>>()
            .join("; "),
        _ => v.to_string(),
    }
}
fn number(n: f64) -> String {
    if n > 0.0 {
        format!("+{n}")
    } else {
        n.to_string()
    }
}
fn rows(effects: &[Effect], source: &str, stats: &StatCatalogue) -> AppResult<Vec<EffectRowDto>> {
    let mut rows = vec![];
    for e in effects {
        for (i, action) in e.actions.iter().enumerate() {
            let (effect, value, operation, stacking, cap) = match action {
                EffectAction::ModifyStat {
                    stat_id,
                    operation,
                    value,
                    stacking_rule,
                    cap_policy,
                    ..
                } => (
                    stat_label(stat_id, stats),
                    match operation {
                        Operation::AddFlat => number(*value),
                        Operation::MultiplyCurrent => format!("×{value}"),
                        Operation::AddPercentPoints => {
                            format!("{}%", number(*value))
                        }
                        Operation::ReducePercentPoints => {
                            format!("Reduce {value}%")
                        }
                    },
                    enum_label(operation),
                    stacking_rule
                        .as_ref()
                        .map(|s| label(s))
                        .unwrap_or("Not specified".into()),
                    cap_policy
                        .as_ref()
                        .map(enum_label)
                        .unwrap_or("Not specified".into()),
                ),
                EffectAction::AddImmunity {
                    mechanic_id, value, ..
                } => (
                    format!("Immunity · {}", label(mechanic_id)),
                    value.map(|v| v.to_string()).unwrap_or("Granted".into()),
                    "Grant immunity".into(),
                    "—".into(),
                    "—".into(),
                ),
                _ => {
                    let v = serde_json::to_value(action)?;
                    let kind = v["type"].as_str().unwrap_or("Effect");
                    let name = v
                        .get("status_id")
                        .and_then(Value::as_str)
                        .map(label)
                        .unwrap_or_else(|| label(kind));
                    let mut parameters = v.as_object().cloned().unwrap_or_default();
                    parameters.remove("type");
                    parameters.remove("status_id");
                    (
                        name,
                        readable(&Value::Object(parameters)),
                        label(kind),
                        "—".into(),
                        "—".into(),
                    )
                }
            };
            rows.push(EffectRowDto {
                id: format!("{source}/{}:{i}", e.id),
                effect,
                value,
                target: target(&e.target),
                trigger: label(&e.trigger),
                operation,
                stacking,
                cap,
                chance: e
                    .chance
                    .map(|c| format!("{c}%"))
                    .unwrap_or("Not specified".into()),
                duration: match e.lifetime {
                    Lifetime::Instant => "Instant".into(),
                    Lifetime::WhileSourceActive => "While source is active".into(),
                    Lifetime::Timed { duration_rounds } => format!("{duration_rounds} rounds"),
                },
                source: source.into(),
                condition: if e.conditions.is_empty() {
                    "None".into()
                } else {
                    readable(&serde_json::to_value(&e.conditions)?)
                },
            });
        }
    }
    Ok(rows)
}
fn prose(
    heading: String,
    name: String,
    original: &Option<OriginalText>,
    extra: &Extensions,
) -> ProseDto {
    ProseDto {
        heading,
        name,
        original: original.clone(),
        note: extra
            .get("source_text")
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}
fn awakenings(
    result: &mut PlayerDto,
    awakenings: &[Awakening],
    heading: &str,
    stats: &StatCatalogue,
) -> AppResult<()> {
    for aw in awakenings {
        let source = format!("{heading} · {}", aw.stage.0);
        result.prose.push(prose(
            heading.into(),
            aw.extra
                .get("name")
                .and_then(Value::as_str)
                .map(|name| format!("{} · {name}", aw.stage.0))
                .unwrap_or_else(|| aw.stage.0.clone()),
            &aw.original_text,
            &aw.extra,
        ));
        for (index, op) in aw.operations.iter().enumerate() {
            match op {
                AwakeningOperation::AddEffectGroup { effects, .. } => {
                    result
                        .effects
                        .extend(rows(effects, &format!("{source} · Added group"), stats)?)
                }
                AwakeningOperation::ReplaceEffectGroup { effects, .. } => result.effects.extend(
                    rows(effects, &format!("{source} · Replacement group"), stats)?,
                ),
                _ => result.effects.push(EffectRowDto {
                    id: format!("{source}/{index}"),
                    effect: match op {
                        AwakeningOperation::RemoveEffectGroup { .. } => "Remove effect group",
                        _ => "Skill modification",
                    }
                    .into(),
                    value: "See original description or Technical details".into(),
                    target: "—".into(),
                    trigger: "Awakening definition".into(),
                    operation: "Definition change; not evaluated".into(),
                    stacking: "—".into(),
                    cap: "—".into(),
                    chance: "—".into(),
                    duration: "—".into(),
                    source: source.clone(),
                    condition: "—".into(),
                }),
            }
        }
    }
    Ok(())
}
pub fn player(content: &Content, stats: &StatCatalogue) -> AppResult<PlayerDto> {
    let mut result = PlayerDto {
        facts: vec![],
        prose: vec![],
        pieces: vec![],
        bonuses: vec![],
        effects: vec![],
    };
    match content {
        Content::NinjaDefinition(d) => {
            result
                .facts
                .push(fact("Role / Formation", enum_label(&d.role)));
            result.facts.push(fact(
                "Combat Type",
                d.combat_type
                    .as_ref()
                    .map(enum_label)
                    .unwrap_or("Not recorded".into()),
            ));
            for (key, attribute) in [
                ("Force", d.base_attributes.as_ref().map(|a| &a.force)),
                ("Chakra", d.base_attributes.as_ref().map(|a| &a.chakra)),
                ("Agility", d.base_attributes.as_ref().map(|a| &a.agility)),
                ("Power", d.base_attributes.as_ref().map(|a| &a.power)),
            ] {
                result.facts.push(FactDto {
                    label: key.into(),
                    value: attribute
                        .map(|a| a.value.to_string())
                        .unwrap_or("Not recorded".into()),
                    growth: attribute.map(|a| a.growth),
                });
            }
            if let Some(r) = &d.rating {
                result.facts.push(fact("Rating", r));
            }
            if let Some(s) = &d.catalog_source {
                result.facts.push(fact("Catalog Source", s));
            }
            result.prose.push(prose(
                "Talent".into(),
                d.talent.name.clone(),
                &d.talent.original_text,
                &d.talent.extra,
            ));
            result
                .effects
                .extend(rows(&d.talent.effects, "Talent · Base", stats)?);
            awakenings(&mut result, &d.talent_awakenings, "Talent Awakening", stats)?;
            for s in &d.skills {
                result.prose.push(prose(
                    "Skill".into(),
                    s.name.clone(),
                    &s.original_text,
                    &s.extra,
                ));
                result.effects.extend(rows(
                    &s.effects,
                    &format!("Skill · {} · Base", s.name),
                    stats,
                )?);
                awakenings(
                    &mut result,
                    &s.awakenings,
                    &format!("Skill Awakening · {}", s.name),
                    stats,
                )?;
            }
        }
        Content::EquipmentSetDefinition(d) => {
            for p in &d.pieces {
                result.pieces.push(PieceDto {
                    id: p.id.0.clone(),
                    name: p
                        .weapon_kind
                        .as_ref()
                        .map(enum_label)
                        .unwrap_or_else(|| enum_label(&p.slot)),
                    group: enum_label(&p.slot),
                    stats: p
                        .stats
                        .iter()
                        .map(|s| fact(stat_label(&s.stat_id, stats), s.value))
                        .collect(),
                });
            }
            for b in &d.set_bonuses {
                let heading = format!("{}-piece bonus", b.required_pieces);
                let r = rows(
                    &b.effects,
                    &format!("{heading} · {}", label(&b.stage.0)),
                    stats,
                )?;
                result.effects.extend(r.clone());
                result.bonuses.push(BonusDto {
                    heading,
                    stage: if b.stage.0 == "UNSPECIFIED" {
                        String::new()
                    } else {
                        b.stage.0.clone()
                    },
                    rows: r,
                });
            }
        }
        Content::AccessorySetDefinition(d) => {
            for p in &d.pieces {
                result.pieces.push(PieceDto {
                    id: p.id.0.clone(),
                    name: p.name.clone(),
                    group: enum_label(&p.attribute_family),
                    stats: p
                        .stats
                        .iter()
                        .map(|s| fact(stat_label(&s.stat_id, stats), s.value))
                        .collect(),
                });
            }
            for b in &d.pair_bonuses {
                let heading = format!(
                    "{} pair · {} / {}",
                    enum_label(&b.category),
                    enum_label(&b.required_slots[0]),
                    enum_label(&b.required_slots[1])
                );
                let r = rows(
                    &b.effects,
                    &format!("{heading} · {}", label(&b.stage.0)),
                    stats,
                )?;
                result.effects.extend(r.clone());
                result.bonuses.push(BonusDto {
                    heading,
                    stage: if b.stage.0 == "UNSPECIFIED" {
                        String::new()
                    } else {
                        b.stage.0.clone()
                    },
                    rows: r,
                });
            }
            if let Some(b) = &d.full_set_bonus {
                let heading = format!("{}-piece full-set bonus", b.required_pieces);
                let r = rows(
                    &b.effects,
                    &format!("{heading} · {}", label(&b.stage.0)),
                    stats,
                )?;
                result.effects.extend(r.clone());
                result.bonuses.push(BonusDto {
                    heading,
                    stage: if b.stage.0 == "UNSPECIFIED" {
                        String::new()
                    } else {
                        b.stage.0.clone()
                    },
                    rows: r,
                });
            }
        }
    }
    Ok(result)
}
