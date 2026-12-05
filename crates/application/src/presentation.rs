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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub awakening_stage: Option<String>,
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
    pub source_text: Option<String>,
    pub display_text: Option<String>,
    pub editorial_notes: Vec<EditorialNote>,
    pub piece_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct VariantDto {
    pub stage: String,
    pub pieces: Vec<PieceDto>,
    pub bonuses: Vec<BonusDto>,
    pub effects: Vec<EffectRowDto>,
    /// Stage-level provenance/corrections (e.g. a stale source image); empty when none.
    pub editorial_notes: Vec<EditorialNote>,
}
#[derive(Debug, Clone, Serialize)]
pub struct PlayerDto {
    pub variants: Vec<VariantDto>,
    pub facts: Vec<FactDto>,
    pub prose: Vec<ProseDto>,
    pub pieces: Vec<PieceDto>,
    pub bonuses: Vec<BonusDto>,
    pub effects: Vec<EffectRowDto>,
}
#[derive(Debug, Clone, Serialize)]
pub struct StatusHelpReferenceDto {
    pub status_id: String,
    pub magnitude: Option<f64>,
    pub removal_policy: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct PermanentStatDto {
    pub stat_id: StatId,
    pub value: f64,
    pub percent: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct EffectRowDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permanent_stat: Option<PermanentStatDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc_attempt: Option<CcAttempt>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_help: Option<StatusHelpReferenceDto>,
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
pub(crate) fn stat_label(id: &StatId, stats: &StatCatalogue) -> String {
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
pub(crate) fn immunity_label(mechanic: &str) -> String {
    let name = if mechanic == "mechanic:s_super_dodge" {
        "S-Super Dodge".into()
    } else {
        label(mechanic)
    };
    if engine::combat_mechanics::bypassed_protection(mechanic).is_some() {
        format!("Bypass enemy {name}")
    } else {
        name
    }
}
pub(crate) fn target(t: &TargetSelector) -> String {
    let noun = match t.side {
        Side::Self_ => "self",
        Side::Ally => "allies",
        Side::Enemy => "enemies",
    };
    let mut description = if t.side == Side::Self_ && t.selection == Selection::All {
        "Self".to_owned()
    } else {
        match t.selection {
            Selection::All => t
                .quantity
                .map(|q| format!("Up to {q} {noun} (selection not specified)"))
                .unwrap_or_else(|| format!("All {noun}")),
            Selection::Random => format!(
                "{}random {noun}",
                t.quantity.map(|q| format!("{q} ")).unwrap_or_default()
            ),
            Selection::Highest | Selection::Lowest => format!(
                "{}{} ranked {noun}",
                t.quantity.map(|q| format!("{q} ")).unwrap_or_default(),
                enum_label(&t.selection).to_lowercase()
            ),
        }
    };
    if t.side == Side::Ally {
        description.push_str(if t.include_self {
            " including self"
        } else {
            " except self"
        });
    }
    let mut parts = vec![description];
    for (name, values) in [
        ("Roles", t.roles.iter().map(enum_label).collect::<Vec<_>>()),
        ("Natures", t.natures.iter().map(enum_label).collect()),
        ("Genders", t.genders.iter().map(enum_label).collect()),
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
pub(crate) fn rows(
    effects: &[Effect],
    source: &str,
    stats: &StatCatalogue,
) -> AppResult<Vec<EffectRowDto>> {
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
                    format!("Immunity · {}", immunity_label(mechanic_id)),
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
                        .map(|id| {
                            stats
                                .status(id)
                                .filter(|s| s.help.is_some())
                                .map(|s| s.display_name.clone())
                                .unwrap_or_else(|| label(id))
                        })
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
            let permanent_stat = match action {
                EffectAction::ModifyStat {
                    stat_id,
                    operation,
                    value,
                    stacking_rule,
                    extra,
                    ..
                } if matches!(
                    operation,
                    Operation::AddFlat
                        | Operation::AddPercentPoints
                        | Operation::ReducePercentPoints
                ) && extra.is_empty()
                    && matches!(stacking_rule.as_deref(), None | Some("ADDITIVE"))
                    && e.cc_attempt.is_none()
                    && engine::ninja_filter::is_static(e)
                    && engine::ninja_filter::static_target_scopes(&e.target).as_deref()
                        == Some(&[engine::ninja_filter::TargetScope::SELF]) =>
                {
                    Some(PermanentStatDto {
                        stat_id: stat_id.clone(),
                        value: if *operation == Operation::ReducePercentPoints {
                            -*value
                        } else {
                            *value
                        },
                        percent: *operation != Operation::AddFlat,
                    })
                }
                _ => None,
            };
            rows.push(EffectRowDto {
                permanent_stat,
                cc_attempt: e.cc_attempt.clone().or_else(|| match action {
                    EffectAction::ApplyStatus { payload }
                        if stats.status(&payload.status_id).is_some_and(|s| s.is_cc()) =>
                    {
                        Some(CcAttempt::legacy_unknown())
                    }
                    _ => None,
                }),
                status_help: match action {
                    EffectAction::ApplyStatus { payload } => Some(StatusHelpReferenceDto {
                        status_id: payload.status_id.clone(),
                        magnitude: payload.magnitude,
                        removal_policy: payload
                            .removal_policy
                            .or_else(|| {
                                stats
                                    .status(&payload.status_id)
                                    .and_then(|s| s.removal_policy)
                            })
                            .map(|policy| {
                                match policy {
                                    RemovalPolicy::Cleansable => "CLEANSABLE",
                                    RemovalPolicy::Uncleansable => "UNCLEANSABLE",
                                    RemovalPolicy::Undispellable => "UNDISPELLABLE",
                                    RemovalPolicy::Special => "SPECIAL",
                                }
                                .to_owned()
                            }),
                    }),
                    _ => None,
                },
                id: format!("{source}/{}:{i}", e.id),
                effect,
                value,
                target: target(&e.target),
                trigger: label(&e.trigger),
                operation,
                stacking,
                cap,
                chance: if let Some(cc) = &e.cc_attempt {
                    let application = match &cc.application {
                        CcApplicationMode::RateBased { base_points } => {
                            format!("Base CC: {base_points} points")
                        }
                        CcApplicationMode::Direct => "Direct application".into(),
                        CcApplicationMode::Unknown { .. } => {
                            "CC application mechanism unknown".into()
                        }
                    };
                    match e.chance {
                        Some(c)
                            if matches!(cc.application, CcApplicationMode::Direct)
                                && e.chance_scope == Some(ChanceScope::PerActivation)
                                && e.trigger == "ON_SKILL"
                                && cc.target_context.as_ref().is_some_and(|context| {
                                    context.exclude_selected_by.is_some()
                                }) =>
                        {
                            format!(
                                "{application} · {c}% chance of additional attempt per skill use"
                            )
                        }
                        Some(c) => format!(
                            "{application}; {c}% proc · {}",
                            e.chance_scope
                                .map(|s| enum_label(&s).to_lowercase())
                                .unwrap_or_else(|| "scope unknown".into())
                        ),
                        None => application,
                    }
                } else {
                    match (e.chance, e.chance_scope) {
                        (Some(c), Some(ChanceScope::PerTarget)) => format!("{c}% · per target"),
                        (Some(c), Some(ChanceScope::PerActivation)) => {
                            format!("{c}% · per activation")
                        }
                        (Some(c), None) => format!("{c}%"),
                        (None, _) => "Not specified".into(),
                    }
                },
                duration: match e.lifetime {
                    Lifetime::Instant => "Instant".into(),
                    Lifetime::Unspecified => "Duration unspecified in source".into(),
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
        awakening_stage: None,
        heading,
        name,
        original: original.clone(),
        note: extra
            .get("source_text")
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}
/// The recorded descriptions in catalogue display order. Reading them requires no effect tables.
pub fn ninja_prose(ninja: &NinjaDefinition) -> Vec<ProseDto> {
    let mut result = Vec::new();
    let mut append = |kind: &str,
                      name: &str,
                      text: &Option<OriginalText>,
                      extra: &Extensions,
                      awakenings: &[Awakening]| {
        result.push(prose(kind.into(), name.into(), text, extra));
        let heading = if kind == "Talent" {
            "Talent Awakening".to_owned()
        } else {
            format!("{kind} Awakening · {name}")
        };
        for aw in awakenings {
            let label = aw
                .extra
                .get("name")
                .and_then(Value::as_str)
                .map(|name| format!("{} · {name}", aw.stage.0))
                .unwrap_or_else(|| aw.stage.0.clone());
            result.push(ProseDto {
                awakening_stage: Some(aw.stage.0.clone()),
                ..prose(heading.clone(), label, &aw.original_text, &aw.extra)
            });
        }
    };
    let talent = &ninja.talent;
    append(
        "Talent",
        &talent.name,
        &talent.original_text,
        &talent.extra,
        &ninja.talent_awakenings,
    );
    if let Some(attack) = &ninja.normal_attack {
        append(
            "Normal Attack",
            &attack.name,
            &attack.original_text,
            &attack.extra,
            &attack.awakenings,
        );
    }
    for skill in &ninja.skills {
        append(
            "Skill",
            &skill.name,
            &skill.original_text,
            &skill.extra,
            &skill.awakenings,
        );
    }
    if !talent.unquantified_self_attributes.is_empty() {
        let names = talent
            .unquantified_self_attributes
            .iter()
            .map(|id| label(id.0.strip_prefix("stat:").unwrap_or(&id.0)))
            .collect::<Vec<_>>()
            .join(", ");
        let note = result[0].note.get_or_insert_with(String::new);
        *note = format!(
            "Opening self attributes: {names}. Percentage unspecified in the source. {note}"
        )
        .trim_end()
        .to_owned();
    }
    result
}

fn awakenings(
    result: &mut PlayerDto,
    awakenings: &[Awakening],
    heading: &str,
    stats: &StatCatalogue,
) -> AppResult<()> {
    for aw in awakenings {
        let source = format!("{heading} · {}", aw.stage.0);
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
                    permanent_stat: None,
                    cc_attempt: None,
                    status_help: None,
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
        variants: vec![],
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
            if let Some(year) = d.release_year {
                result.facts.push(fact("Release Year", year.to_string()));
            }
            result.prose = ninja_prose(d);
            result
                .effects
                .extend(rows(&d.talent.effects, "Talent · Base", stats)?);
            awakenings(&mut result, &d.talent_awakenings, "Talent Awakening", stats)?;
            if let Some(a) = &d.normal_attack {
                result.effects.extend(rows(
                    &a.effects,
                    &format!("Normal Attack · {} · Base", a.name),
                    stats,
                )?);
                awakenings(
                    &mut result,
                    &a.awakenings,
                    &format!("Normal Attack Awakening · {}", a.name),
                    stats,
                )?;
            }
            for s in &d.skills {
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
                    source_text: b.source_text.clone(),
                    display_text: b.display_text.clone(),
                    editorial_notes: b.editorial_notes.clone(),
                    piece_ids: d.pieces.iter().map(|p| p.id.0.clone()).collect(),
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
                    source_text: b.source_text.clone(),
                    display_text: b.display_text.clone(),
                    editorial_notes: b.editorial_notes.clone(),
                    piece_ids: d
                        .pieces
                        .iter()
                        .filter(|p| b.required_slots.contains(&p.slot))
                        .map(|p| p.id.0.clone())
                        .collect(),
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
                    source_text: b.source_text.clone(),
                    display_text: b.display_text.clone(),
                    editorial_notes: b.editorial_notes.clone(),
                    piece_ids: d.pieces.iter().map(|p| p.id.0.clone()).collect(),
                    rows: r,
                });
            }
        }
    }
    let mut snapshots: Vec<(String, Content, Vec<EditorialNote>)> = Vec::new();
    match content {
        Content::EquipmentSetDefinition(d) if !d.variants.is_empty() => {
            let mut primary = d.clone();
            primary.variants.clear();
            snapshots.push((
                d.progression_stage_of_source.0.clone(),
                Content::EquipmentSetDefinition(primary),
                vec![],
            ));
            for v in &d.variants {
                let mut snapshot = d.clone();
                snapshot.variants.clear();
                snapshot.progression_stage_of_source = v.stage.clone();
                snapshot.set_bonuses = v.set_bonuses.clone();
                for p in &mut snapshot.pieces {
                    p.stats = v
                        .piece_stats
                        .iter()
                        .find(|s| s.piece_id == p.id)
                        .ok_or("Variant missing piece stats")?
                        .stats
                        .clone();
                }
                snapshots.push((
                    v.stage.0.clone(),
                    Content::EquipmentSetDefinition(snapshot),
                    vec![],
                ));
            }
        }
        Content::AccessorySetDefinition(d) if !d.variants.is_empty() => {
            let mut primary = d.clone();
            primary.variants.clear();
            snapshots.push((
                d.progression_stage_of_source.0.clone(),
                Content::AccessorySetDefinition(primary),
                vec![],
            ));
            for v in &d.variants {
                let mut snapshot = d.clone();
                snapshot.variants.clear();
                snapshot.progression_stage_of_source = v.stage.clone();
                snapshot.pair_bonuses = v.pair_bonuses.clone();
                snapshot.full_set_bonus = v.full_set_bonus.clone();
                for p in &mut snapshot.pieces {
                    p.stats = v
                        .piece_stats
                        .iter()
                        .find(|s| s.piece_id == p.id)
                        .ok_or("Variant missing piece stats")?
                        .stats
                        .clone();
                }
                snapshots.push((
                    v.stage.0.clone(),
                    Content::AccessorySetDefinition(snapshot),
                    v.editorial_notes.clone(),
                ));
            }
        }
        _ => {}
    }
    snapshots.sort_by_key(|(stage, _, _)| match stage.as_str() {
        "BASE" => (0, 0, String::new()),
        s if s.starts_with('R') => (1, s[1..].parse::<u32>().unwrap_or(u32::MAX), s.to_owned()),
        s => (2, 0, s.to_owned()),
    });
    for (stage, snapshot, editorial_notes) in snapshots {
        let dto = player(&snapshot, stats)?;
        result.variants.push(VariantDto {
            stage: if stage == "UNSPECIFIED" {
                "Not recorded".into()
            } else {
                stage
            },
            pieces: dto.pieces,
            bonuses: dto.bonuses,
            effects: dto.effects,
            editorial_notes,
        });
    }
    Ok(result)
}
