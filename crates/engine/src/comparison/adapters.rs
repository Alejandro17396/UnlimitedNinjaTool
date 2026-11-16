//! Domain-specific extraction over the canonical results. Shared normalization lives in Facts.
use super::*;
use crate::{
    accessory_build::AccessoryBuildResult,
    equipment_build::{BuildContribution, EquipmentBuildResult, GrantedEffect},
    ninja_build::{ContributionSource, NinjaBuildResult},
};

fn semantic(lineage: String, label: String, semantics: Value, source: Value) -> SemanticFact {
    SemanticFact {
        lineage,
        label,
        semantics,
        source,
        reasons: vec![],
    }
}
fn bonus_evidence(
    f: &mut Facts,
    lineage: &str,
    label: &str,
    text: Option<&str>,
    display: Option<&str>,
    notes: &[EditorialNote],
    source: Value,
) {
    if text.is_some() || display.is_some() || !notes.is_empty() {
        f.documentation.push(semantic(
            lineage.into(),
            label.into(),
            json!({"source_text":text,"display_text":display,"editorial_notes":notes}),
            source,
        ));
    }
}
fn bonus_mechanics(mut value: Value) -> Value {
    fn strip(v: &mut Value) {
        if let Some(o) = v.as_object_mut() {
            for key in ["source_text", "display_text", "editorial_notes"] {
                o.remove(key);
            }
            if let Some(effects) = o.get_mut("effects").and_then(Value::as_array_mut) {
                for e in effects {
                    if let Some(fields) = e.as_object_mut() {
                        fields.remove("id");
                        fields.remove("source_text");
                    }
                    canonical_sets(e);
                }
            }
            // Never strip identities inside opaque conditions/actions or CC metadata.
            for key in ["active", "bonus"] {
                if let Some(child) = o.get_mut(key) {
                    strip(child);
                }
            }
        }
    }
    strip(&mut value);
    value
}
fn scope(entry: &LedgerEntry, effects: &[Effect]) -> Value {
    let target = effects
        .iter()
        .find(|e| Some(&e.id) == entry.source_effect_id.as_ref())
        .map(|e| &e.target);
    let mut value = json!({"target":target,"action_metadata":action_qualifiers(entry,effects)});
    canonical_sets(&mut value);
    value
}
fn contributions(
    facts: &mut Facts,
    ledger: &[BuildContribution],
    bonuses: &[(BuildSource, Vec<Effect>)],
    origin: &str,
) {
    for c in ledger {
        let effects = bonuses
            .iter()
            .find(|(s, _)| json!(s) == json!(c.source))
            .map(|(_, e)| e.as_slice())
            .unwrap_or(&[]);
        facts.contribute(
            &c.entry,
            json!({"origin":origin,"build_source":c.source,"effect_id":c.entry.source_effect_id}),
            scope(&c.entry, effects),
        );
    }
}
fn effects(
    facts: &mut Facts,
    source: &BuildSource,
    all: &[Effect],
    pending: &[GrantedEffect],
    origin: &str,
) {
    for (index, e) in all.iter().enumerate() {
        let reasons = pending
            .iter()
            .filter(|g| {
                g.effect.id == e.id && serde_json::to_value(&g.source).unwrap() == json!(source)
            })
            .flat_map(|g| g.reason.split(", ").map(str::to_owned))
            .collect();
        facts.effect(
            gear_lineage(origin, source, index),
            e.id.to_string(),
            e,
            json!({"origin":origin,"build_source":source}),
            reasons,
        );
    }
}
fn equipment_into(f: &mut Facts, result: &EquipmentBuildResult) {
    for i in &result.immunities {
        f.immunities.push(semantic(format!("EQUIPMENT/{}/{}/{:?}/{:?}",i.source.set_id,i.immunity.mechanic_id,i.source.threshold,i.source.pair),i.immunity.mechanic_id.clone(),json!({"mechanic_id":i.immunity.mechanic_id,"value":i.immunity.value,"recipient":"SELF"}),json!({"origin":"EQUIPMENT","build_source":i.source})));
    }
    let bonuses: Vec<_> = result
        .active_bonuses
        .iter()
        .map(|a| {
            (
                BuildSource {
                    set_id: a.set_id.clone(),
                    stage: a.bonus.stage.clone(),
                    piece_id: None,
                    threshold: Some(a.bonus.required_pieces),
                    pair: None,
                },
                a.bonus.effects.clone(),
            )
        })
        .collect();
    contributions(f, &result.ledger, &bonuses, "EQUIPMENT");
    for (slot, selection) in result.loadout.slots() {
        f.components.push(semantic(
            format!("EQUIPMENT/{}", json!(slot).as_str().unwrap()),
            format!("{slot:?}"),
            json!(selection),
            json!({"origin":"EQUIPMENT"}),
        ));
    }
    // Contextual threshold states include inactive/unavailable bonuses, not merely active ones.
    let mut seen = std::collections::BTreeSet::new();
    for preview in &result.piece_previews {
        for t in &preview.thresholds {
            let key = format!("EQUIPMENT/{}/{}", preview.set_id, t.threshold);
            if seen.insert(key.clone()) {
                f.bonuses.push(semantic(key,format!("{} · {} pieces",preview.set_id,t.threshold),bonus_mechanics(json!({"state":t.state,"effective_stage":t.effective_stage,"active":t.active,"current":t.current})),json!({"origin":"EQUIPMENT","set_id":preview.set_id})));
            }
        }
    }
    for active in &result.active_bonuses {
        let source = BuildSource {
            set_id: active.set_id.clone(),
            stage: active.bonus.stage.clone(),
            piece_id: None,
            threshold: Some(active.bonus.required_pieces),
            pair: None,
        };
        bonus_evidence(
            f,
            &format!(
                "EQUIPMENT/{}/{}",
                active.set_id, active.bonus.required_pieces
            ),
            "Equipment bonus documentation",
            active.bonus.source_text.as_deref(),
            active.bonus.display_text.as_deref(),
            &active.bonus.editorial_notes,
            json!({"origin":"EQUIPMENT","build_source":source}),
        );
        effects(
            f,
            &source,
            &active.bonus.effects,
            &result.conditional_effects,
            "EQUIPMENT",
        );
    }
}
pub fn normalize_equipment(result: &EquipmentBuildResult) -> Facts {
    let mut f = Facts::new(Domain::Equipment);
    equipment_into(&mut f, result);
    f
}
fn accessory_into(f: &mut Facts, result: &AccessoryBuildResult) {
    for i in &result.immunities {
        f.immunities.push(semantic(format!("ACCESSORY/{}/{}/{:?}/{:?}",i.source.set_id,i.immunity.mechanic_id,i.source.threshold,i.source.pair),i.immunity.mechanic_id.clone(),json!({"mechanic_id":i.immunity.mechanic_id,"value":i.immunity.value,"recipient":"SELF"}),json!({"origin":"ACCESSORY","build_source":i.source})));
    }
    let mut bonuses = vec![];
    for p in &result.pairs {
        if let (Some(b), Some(id), Some(stage)) = (&p.bonus, &p.set_id, &p.stage) {
            bonuses.push((
                BuildSource {
                    set_id: id.clone(),
                    stage: stage.clone(),
                    piece_id: None,
                    threshold: Some(2),
                    pair: Some(p.category),
                },
                b.effects.clone(),
            ));
        }
    }
    if let (Some(b), Some(id), Some(stage)) = (
        &result.full_set.bonus,
        &result.full_set.set_id,
        &result.full_set.stage,
    ) {
        bonuses.push((
            BuildSource {
                set_id: id.clone(),
                stage: stage.clone(),
                piece_id: None,
                threshold: Some(8),
                pair: None,
            },
            b.effects.clone(),
        ));
    }
    contributions(f, &result.ledger, &bonuses, "ACCESSORY");
    for (slot, selection) in result.loadout.slots() {
        f.components.push(semantic(
            format!("ACCESSORY/{}", json!(slot).as_str().unwrap()),
            format!("{slot:?}"),
            json!(selection),
            json!({"origin":"ACCESSORY"}),
        ));
    }
    for pair in &result.pairs {
        f.bonuses.push(semantic(
            format!("ACCESSORY/PAIR/{:?}", pair.category),
            format!("{:?} pair", pair.category),
            bonus_mechanics(json!(pair)),
            json!({"origin":"ACCESSORY"}),
        ));
        if let (Some(bonus), Some(set_id), Some(stage)) = (&pair.bonus, &pair.set_id, &pair.stage) {
            let source = BuildSource {
                set_id: set_id.clone(),
                stage: stage.clone(),
                piece_id: None,
                threshold: Some(2),
                pair: Some(pair.category),
            };
            bonus_evidence(
                f,
                &format!("ACCESSORY/PAIR/{:?}", pair.category),
                "Accessory pair documentation",
                bonus.source_text.as_deref(),
                bonus.display_text.as_deref(),
                &bonus.editorial_notes,
                json!({"origin":"ACCESSORY","build_source":source}),
            );
            effects(
                f,
                &source,
                &bonus.effects,
                &result.conditional_effects,
                "ACCESSORY",
            );
        }
    }
    f.bonuses.push(semantic(
        "ACCESSORY/FULL_SET".into(),
        "8-piece bonus".into(),
        bonus_mechanics(json!(result.full_set)),
        json!({"origin":"ACCESSORY"}),
    ));
    if let (Some(bonus), Some(set_id), Some(stage)) = (
        &result.full_set.bonus,
        &result.full_set.set_id,
        &result.full_set.stage,
    ) {
        let source = BuildSource {
            set_id: set_id.clone(),
            stage: stage.clone(),
            piece_id: None,
            threshold: Some(8),
            pair: None,
        };
        bonus_evidence(
            f,
            "ACCESSORY/FULL_SET",
            "Accessory set documentation",
            bonus.source_text.as_deref(),
            bonus.display_text.as_deref(),
            &bonus.editorial_notes,
            json!({"origin":"ACCESSORY","build_source":source}),
        );
        effects(
            f,
            &source,
            &bonus.effects,
            &result.conditional_effects,
            "ACCESSORY",
        );
    }
}
pub fn normalize_accessories(result: &AccessoryBuildResult) -> Facts {
    let mut f = Facts::new(Domain::Accessory);
    accessory_into(&mut f, result);
    f
}
/// Equipment and Accessories retain their canonical wearer evaluation and immunity actions.
/// Their ledgers are read once; the composed ledger is not counted again.
pub fn normalize_ninja(result: &NinjaBuildResult, profile: &ProfileNinja) -> Facts {
    let mut f = Facts::new(Domain::Ninja);
    f.opponent = profile.opponent;
    f.self_actor = Some(result.actor.clone());
    f.components.push(semantic("NINJA/TRAITS".into(),"Role / combat type / recipient traits".into(),json!({"role":result.actor.role,"combat_type":result.actor.combat_type,"gender":result.actor.gender,"character_group_ids":result.actor.character_group_ids}),json!({"origin":"NINJA"})));
    if let Some(e) = &result.equipment {
        equipment_into(&mut f, e);
    } else {
        f.evaluable = false;
    }
    if let Some(a) = &result.accessories {
        accessory_into(&mut f, a);
    } else {
        f.evaluable = false;
    }
    f.components.push(semantic(
        "NINJA/PROFILE".into(),
        "Ninja / awakening / nature / opponent".into(),
        json!(profile),
        json!({"origin":"NINJA"}),
    ));
    if let Some(n) = &result.ninja {
        for i in &n.immunities {
            f.immunities.push(semantic(format!("NINJA/{}/{}/{}",i.provenance.ninja_id,i.provenance.effect_id,i.mechanic_id),i.mechanic_id.clone(),json!({"mechanic_id":i.mechanic_id,"value":i.value,"recipient":"SELF"}),json!({"origin":"NINJA","ninja_id":i.provenance.ninja_id,"effect_id":i.provenance.effect_id})));
        }
        let indexed = crate::ninja_build::indexed_effects(&n.resolved);
        if !n.resolved.unquantified_self_attributes.is_empty() {
            let target: TargetSelector =
                serde_json::from_value(json!({"side":"SELF","selection":"ALL"}))
                    .expect("valid self selector");
            for stat in &n.resolved.unquantified_self_attributes {
                let key = NumericComparisonKey {
                    recipient: "SELF".into(),
                    stat_id: stat.clone(),
                    operation: Operation::AddPercentPoints,
                    stacking_rule: Some("ADDITIVE".into()),
                    cap_policy: None,
                    qualifiers: json!({"target":target,"action_metadata":{}}),
                };
                f.contribute_part(key, Part { value: None, source: json!({
                    "origin":"NINJA", "ability":crate::NinjaAbility::Talent, "ninja_id":profile.character_id,
                    "target":target, "description":"Base talent · magnitude unspecified in source"
                }) });
            }
        }
        let all: Vec<_> = indexed.iter().map(|(e, _)| (*e).clone()).collect();
        for c in &n.ledger {
            let mut qualifiers = scope(&c.entry, &all);
            if let Some(equivalence) = n.evaluation.defensive_equivalences.iter().find(|e| {
                Some(&e.source_effect_id) == c.entry.source_effect_id.as_ref()
                    && c.entry.stat_id.0 == "stat:control_resistance"
            }) {
                qualifiers["defensive_equivalence"] = json!(equivalence.enemy_target);
                if !equivalence.universal {
                    qualifiers["opponent"] = json!(profile.opponent);
                }
            }
            f.contribute(&c.entry, json!(c.source), qualifiers);
        }
        let mut occurrences = std::collections::BTreeMap::<String, usize>::new();
        for (e, ability) in indexed {
            let unit = match &ability {
                crate::NinjaAbility::Talent => "TALENT".into(),
                crate::NinjaAbility::TalentAwakening { group_id, .. } => {
                    format!("AWAKENING/{group_id}")
                }
                crate::NinjaAbility::NormalAttack { skill_id } => {
                    format!("NORMAL_ATTACK/{skill_id}")
                }
                crate::NinjaAbility::Skill { skill_id } => format!("SKILL/{skill_id}"),
            };
            let ordinal = occurrences.entry(unit.clone()).or_default();
            let reasons = n
                .conditional
                .iter()
                .find(|c| matches!(&c.source,ContributionSource::Ninja(p) if p.effect_id==e.id))
                .map(|c| c.reasons.clone())
                .unwrap_or_default();
            let provenance = json!(ContributionSource::Ninja(
                crate::ninja_build::NinjaProvenance {
                    ninja_id: profile.character_id.clone(),
                    ability: ability.clone(),
                    effect_id: e.id.clone()
                }
            ));
            f.effect(
                format!("NINJA/{}/{unit}/{ordinal}", profile.character_id),
                e.id.to_string(),
                e,
                provenance,
                reasons,
            );
            *ordinal += 1;
            let groups = match &ability {
                crate::NinjaAbility::NormalAttack { .. } => n
                    .resolved
                    .normal_attack
                    .as_ref()
                    .map(|s| s.cc_choice_groups.as_slice()),
                crate::NinjaAbility::Skill { skill_id } => n
                    .resolved
                    .skills
                    .iter()
                    .find(|s| s.id == *skill_id)
                    .map(|s| s.cc_choice_groups.as_slice()),
                _ => None,
            };
            if let Some(groups) = groups.filter(|g| !g.is_empty()) {
                f.effects.last_mut().unwrap().semantics["cc_choice_groups"] = json!(groups);
            }
            let ability_metadata = match &ability {
                crate::NinjaAbility::NormalAttack { .. } => {
                    n.resolved.normal_attack.as_ref().map(|s| &s.extra)
                }
                crate::NinjaAbility::Skill { skill_id } => n
                    .resolved
                    .skills
                    .iter()
                    .find(|s| s.id == *skill_id)
                    .map(|s| &s.extra),
                _ => None,
            };
            if let Some(metadata) = ability_metadata.filter(|m| !m.is_empty()) {
                f.effects.last_mut().unwrap().semantics["ability_metadata"] = json!(metadata);
            }
        }
    } else {
        f.evaluable = false;
    }
    f
}
