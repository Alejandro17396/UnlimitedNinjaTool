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
