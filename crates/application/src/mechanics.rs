//! Validation and identifier compatibility, independent from scenario execution.
use crate::AppResult;
use domain::*;
use serde_json::Value;
use std::collections::BTreeSet;

pub fn normalize_ids(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            if let Some(Value::String(id)) = fields.get_mut("stat_id") {
                *id = canonical_stat_id(id).to_owned();
            }
            for child in fields.values_mut() {
                normalize_ids(child);
            }
        }
        Value::Array(values) => {
            for child in values {
                normalize_ids(child);
            }
        }
        _ => {}
    }
}

pub fn parse_stats(text: &str) -> AppResult<StatCatalogue> {
    let mut result: StatCatalogue = serde_json::from_str(text)?;
    // Exact legacy identifier compatibility; never match translated prose heuristically.
    let has_canonical = result
        .stats
        .iter()
        .any(|s| s.id.0 == "stat:control_resistance");
    if has_canonical {
        result.stats.retain(|s| s.id.0 != "stat:cc_resistance");
    }
    for stat in &mut result.stats {
        stat.id = canonical_stat_id(&stat.id.0).into();
    }
    for relation in &mut result.relationships {
        relation.from = canonical_stat_id(&relation.from.0).into();
        relation.to = canonical_stat_id(&relation.to.0).into();
    }
    let stats: BTreeSet<_> = result.stats.iter().map(|s| &s.id).collect();
    let mut names = BTreeSet::new();
    for status in &result.statuses {
        if status.control_function.is_some() && !status.is_cc() {
            return Err("CC function on non-CC status".into());
        }
        for name in std::iter::once(&status.id).chain(status.aliases.iter()) {
            if name.trim().is_empty() || !names.insert(name.to_lowercase()) {
                return Err("Empty or conflicting status identity/alias".into());
            }
        }
        if status
            .default_magnitude
            .is_some_and(|v| !v.is_finite() || v < 0.0)
        {
            return Err("Invalid status default magnitude".into());
        }
        for mechanic in &status.mechanics {
            if let StatusMechanic::ModifyStat { stat_id, scale, .. } = mechanic
                && (!stats.contains(stat_id) || !scale.is_finite())
            {
                return Err("Invalid status stat modifier".into());
            }
        }
    }
    Ok(result)
}

pub fn validate_actions(value: &Value, registry: Option<&[StatusDefinition]>) -> AppResult<()> {
    match value {
        Value::Object(fields) => {
            if let Some(cc) = fields.get("cc_attempt") {
                let descriptor: CcAttempt = serde_json::from_value(cc.clone())?;
                let effect: Effect = serde_json::from_value(value.clone())?;
                validate_cc_effect(&effect, &descriptor, registry)?;
            }
            if fields.contains_key("effects")
                && (fields.contains_key("cc_choice_groups")
                    || fields["effects"].as_array().is_some_and(|effects| {
                        effects.iter().any(|e| e.get("cc_attempt").is_some())
                    }))
            {
                validate_cc_links(fields)?;
            }
            if fields.get("type").and_then(Value::as_str) == Some("APPLY_STATUS") {
                let mut payload = fields.clone();
                payload.remove("type");
                let action: StatusApplication = serde_json::from_value(Value::Object(payload))?;
                if action.status_id.trim().is_empty()
                    || action.duration_rounds == 0
                    || action.magnitude.is_some_and(|v| !v.is_finite() || v < 0.0)
                {
                    return Err("Invalid status application".into());
                }
            }
            if fields.get("type").and_then(Value::as_str) == Some("DEAL_DAMAGE") {
                let mut payload = fields.clone();
                payload.remove("type");
                let action: DamageAction = serde_json::from_value(Value::Object(payload))?;
                if !action.coefficient.is_finite() || action.coefficient < 0.0 {
                    return Err("Invalid damage coefficient".into());
                }
            }
            if let Some(policy) = fields.get("removal_policy") {
                serde_json::from_value::<RemovalPolicy>(policy.clone())?;
            }
            if let Some(id) = fields.get("status_id").and_then(Value::as_str)
                && let Some(registry) = registry.filter(|r| !r.is_empty())
            {
                let definition = registry
                    .iter()
                    .find(|s| s.id == id)
                    .ok_or_else(|| format!("Unknown status {id}"))?;
                let magnitude = fields
                    .get("magnitude")
                    .map(|v| v.as_f64().ok_or("Invalid magnitude"))
                    .transpose()?;
                if magnitude.is_some_and(|v| !v.is_finite() || v < 0.0) {
                    return Err("Invalid status magnitude".into());
                }
                if definition
                    .mechanics
                    .iter()
                    .any(|m| matches!(m, StatusMechanic::ModifyStat { .. }))
                    && definition.magnitude(magnitude).is_none()
                {
                    return Err(format!("Missing magnitude for {id}").into());
                }
                if definition
                    .mechanics
                    .iter()
                    .any(|m| matches!(m, StatusMechanic::DamageOverTime { basis: Some(_), .. }))
                    && definition.magnitude(magnitude).is_none()
                {
                    return Err(format!("Missing coefficient for {id}").into());
                }
            }
            for child in fields.values() {
                validate_actions(child, registry)?;
            }
        }
        Value::Array(values) => {
            for child in values {
                validate_actions(child, registry)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate_cc_effect(
    effect: &Effect,
    cc: &CcAttempt,
    registry: Option<&[StatusDefinition]>,
) -> AppResult<()> {
    let [EffectAction::ApplyStatus { payload }] = effect.actions.as_slice() else {
        return Err("CC descriptor requires exactly one APPLY_STATUS action".into());
    };
    if let Some(registry) = registry.filter(|r| !r.is_empty())
        && !registry
            .iter()
            .any(|s| s.id == payload.status_id && s.is_cc())
    {
        return Err("CC descriptor requires a registered CC identity".into());
    }
    match &cc.application {
        CcApplicationMode::RateBased { base_points }
            if !base_points.is_finite() || *base_points < 0.0 =>
        {
            return Err("Invalid CC base points".into());
        }
        CcApplicationMode::Unknown { reason } if reason.trim().is_empty() => {
            return Err("UNKNOWN CC requires a reason".into());
        }
        _ => {}
    }
    if effect.trigger == "ALWAYS" || effect.target.side != Side::Enemy {
        return Err("CC attempt must declare an enemy event application".into());
    }
    if !matches!(effect.lifetime, Lifetime::Timed { duration_rounds } if duration_rounds == payload.duration_rounds)
    {
        return Err("CC duration and lifetime disagree".into());
    }
    if effect.chance.is_some() && effect.chance_scope.is_none() {
        return Err("CC proc requires explicit chance scope".into());
    }
    if effect
        .chance
        .is_some_and(|c| !c.is_finite() || !(0.0..=100.0).contains(&c))
    {
        return Err("CC proc chance must be between 0 and 100".into());
    }
    if effect.chance.is_none() && effect.chance_scope.is_some() {
        return Err("CC chance scope without proc".into());
    }
    if cc.stage_origin.0.trim().is_empty()
        || cc.evidence.is_empty()
        || cc
            .evidence
            .iter()
            .any(|e| e.source.trim().is_empty() || e.locator.trim().is_empty())
        || cc
            .source_properties
            .iter()
            .any(|p| p.stat_id.0.trim().is_empty() || !p.value.is_finite())
    {
        return Err("Invalid CC evidence, stage or source property".into());
    }
    if let Some(context) = &cc.target_context {
        if context.tie_policy.is_some()
            && !matches!(
                effect.target.selection,
                Selection::Highest | Selection::Lowest
            )
        {
            return Err("CC tie policy requires a ranked selector".into());
        }
        if context.exclude_selected_by.is_some()
            && (effect.target.selection != Selection::Random || effect.target.quantity != Some(1))
        {
            return Err("CC selected-target exclusion requires RANDOM 1".into());
        }
    }
    Ok(())
}

fn validate_cc_links(fields: &serde_json::Map<String, Value>) -> AppResult<()> {
    let effects: Vec<Effect> = serde_json::from_value(fields["effects"].clone())?;
    let groups: Vec<CcChoiceGroup> = fields
        .get("cc_choice_groups")
        .map(|g| serde_json::from_value(g.clone()))
        .transpose()?
        .unwrap_or_default();
    let mut effect_ids = BTreeSet::new();
    for e in &effects {
        if !effect_ids.insert(&e.id) {
            return Err("Duplicate CC skill effect ID".into());
        }
    }
    let mut group_ids = BTreeSet::new();
    for group in &groups {
        if group.id.trim().is_empty()
            || !group_ids.insert(&group.id)
            || group.alternatives.len() != 2
            || group.alternatives[0].id == group.alternatives[1].id
            || group
                .alternatives
                .iter()
                .any(|a| a.id.trim().is_empty() || a.weight != 50.0)
            || group.evidence.is_empty()
            || group
                .evidence
                .iter()
                .any(|e| e.source.trim().is_empty() || e.locator.trim().is_empty())
        {
            return Err("Invalid independent 50/50 CC choice group".into());
        }
        let mut members = vec![];
        for alternative in &group.alternatives {
            let matching: Vec<_> = effects
                .iter()
                .filter(|e| {
                    e.cc_attempt
                        .as_ref()
                        .and_then(|c| c.choice.as_ref())
                        .is_some_and(|c| {
                            c.group_id == group.id && c.alternative_id == alternative.id
                        })
                })
                .collect();
            if matching.len() != 1 {
                return Err("CC alternative must reference exactly one application".into());
            }
            members.push(matching[0]);
        }
        let first = members[0].cc_attempt.as_ref().unwrap();
        let second = members[1].cc_attempt.as_ref().unwrap();
        if first.variant != second.variant
            || first.stage_origin != second.stage_origin
            || serde_json::to_value(&members[0].target)?
                != serde_json::to_value(&members[1].target)?
            || members.iter().any(|e| e.chance.is_some())
        {
            return Err("Inconsistent CC choice activation/selector".into());
        }
    }
    for effect in &effects {
        let Some(cc) = &effect.cc_attempt else {
            continue;
        };
        if let Some(choice) = &cc.choice
            && !groups.iter().any(|g| {
                g.id == choice.group_id
                    && g.alternatives.iter().any(|a| a.id == choice.alternative_id)
            })
        {
            return Err("Dangling CC choice reference".into());
        }
        let mut seen = BTreeSet::new();
        let mut current = effect;
        while let Some(reference) = current
            .cc_attempt
            .as_ref()
            .and_then(|c| c.target_context.as_ref())
            .and_then(|t| t.exclude_selected_by.as_ref())
        {
            if !seen.insert(&current.id) {
                return Err("Cyclic CC selected-target exclusion".into());
            }
            let previous = effects
                .iter()
                .find(|e| e.id == *reference)
                .ok_or("Dangling CC selected-target reference")?;
            let previous_cc = previous
                .cc_attempt
                .as_ref()
                .ok_or("CC exclusion must reference a CC attempt")?;
            if previous_cc.variant != cc.variant || previous_cc.stage_origin != cc.stage_origin {
                return Err("CC exclusion crosses variants/stages".into());
            }
            current = previous;
        }
    }
    Ok(())
}
