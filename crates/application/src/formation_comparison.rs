//! Formation envelope over the existing Comparison contracts and canonical Formation engine.
use crate::{AppResult, catalogue::*, comparison::*, presentation};
use domain::*;
pub use engine::comparison::formation::PackageQuery;
use engine::comparison::{self as common, formation::*};
mod coverage;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Serialize)]
pub struct PackageComparison {
    pub query: PackageQuery,
    pub scope: PackageScope,
    pub a: PackageProfile,
    pub b: PackageProfile,
    pub differences: common::Differences,
    pub control_offense: common::Differences,
}
#[derive(Debug, Serialize)]
pub struct MemberComparison {
    pub a: FormationMemberId,
    pub b: FormationMemberId,
    pub differences: common::Differences,
}
#[derive(Debug, Serialize)]
pub struct FormationDifferences {
    pub coverage: Option<coverage::Coverage>,
    pub package: Vec<PackageComparison>,
    pub query: Option<PackageComparison>,
    pub members: Vec<MemberComparison>,
    pub roster_added: Vec<ContentId>,
    pub roster_removed: Vec<ContentId>,
    pub package_shared: bool,
    pub applied_changed: bool,
}

pub fn evaluate(
    s: &CatalogueSnapshot,
    selection: &SelectionSnapshot,
    formation: &ManualFormation,
) -> AppResult<Item> {
    // Exclusion is deliberate, by value, before validation. Broken excluded gear is not a
    // missing talent source. The original snapshot, including opponent and gear, is untouched.
    let mut talents = formation.clone();
    for m in talents.members.iter_mut().flatten() {
        m.build.equipment = Default::default();
        m.build.accessories = Default::default();
    }
    let issues = crate::formation::formation_issues(s, &talents)?;
    let refused = issues
        .iter()
        .any(|i| i.scope == "FORMATION" || i.code == "UNKNOWN_NINJA");
    let mut facts = common::Facts::new(common::Domain::Formation);
    let mut context = None;
    let mut visual_members = vec![];
    let mut effect_rows = std::collections::BTreeMap::new();
    for (position, m) in formation.members_in_order() {
        let ninja = s.contents.iter().find_map(|c| match c {
            Content::NinjaDefinition(n) if n.id == m.build.profile.character_id => Some(n),
            _ => None,
        });
        visual_members.push(json!({"member_id":m.member_id,"position":position,"character_id":m.build.profile.character_id,"name":ninja.map(|n|n.name.clone()).unwrap_or_else(||m.build.profile.character_id.0.clone()),"asset_id":crate::ninja_build::portrait_of(s,&m.build.profile.character_id),"role":ninja.map(|n|n.role),"profile":m.build.profile}));
        facts.components.push(common::SemanticFact {lineage:format!("roster/{}",m.build.profile.character_id),label:ninja.map(|n|n.name.clone()).unwrap_or_default(),semantics:json!({"character_id":m.build.profile.character_id,"profile":m.build.profile,"role":ninja.map(|n|n.role)}),source:json!({"member_id":m.member_id}),reasons:vec![]});
    }
    if !refused {
        let raw = crate::formation::evaluate_talents_raw(s, &talents)?;
        let mut evaluated = normalize_formation(&raw, &talents, &s.stats);
        facts.evaluable = evaluated.complete;
        for o in &mut evaluated.source_registry {
            let name = visual_members
                .iter()
                .find(|v| v["member_id"] == json!(o.source_member_id))
                .and_then(|v| v["name"].as_str())
                .unwrap_or("");
            let rows = presentation::rows(std::slice::from_ref(&o.effect), name, &s.stats)?;
            let label = rows
                .iter()
                .map(|r| format!("{} {}", r.effect, r.value))
                .collect::<Vec<_>>()
                .join(" · ");
            effect_rows.insert(o.occurrence_ref.clone(), rows);
            let mut semantics = json!(o.effect);
            semantics.as_object_mut().unwrap().remove("id");
            semantics.as_object_mut().unwrap().remove("source_text");
            common::canonical_sets(&mut semantics);
            // Include provider and actual coverage in semantic differences; source-local member
            // IDs and display order are not cross-snapshot mechanical correspondences.
            semantics["provider"] = json!(o.source_actor.character_id);
            semantics["applied_recipients"] = json!(
                o.applied_recipients
                    .iter()
                    .filter_map(|id| formation.member(*id).map(|m| m
                        .build
                        .profile
                        .character_id
                        .clone()))
                    .collect::<Vec<_>>()
            );
            semantics["eligible_candidates"] = json!(
                o.eligible_candidates
                    .iter()
                    .filter_map(|id| formation.member(*id).map(|m| m
                        .build
                        .profile
                        .character_id
                        .clone()))
                    .collect::<Vec<_>>()
            );
            semantics["basis_recipients"] = json!(
                o.basis_recipients
                    .iter()
                    .filter_map(|id| formation.member(*id).map(|m| m
                        .build
                        .profile
                        .character_id
                        .clone()))
                    .collect::<Vec<_>>()
            );
            for k in [
                "applied_recipients",
                "eligible_candidates",
                "basis_recipients",
            ] {
                if let Some(v) = semantics[k].as_array_mut() {
                    v.sort_by_key(Value::to_string);
                }
            }
            let fact = common::SemanticFact {
                lineage: format!(
                    "{}/{:?}/{}",
                    o.source_actor.character_id,
                    o.ability,
                    o.occurrence_ref.rsplit('/').next().unwrap_or("")
                ),
                label,
                semantics,
                source: json!({"origin":"NINJA","ninja_id":o.source_actor.character_id,"source_member_id":o.source_member_id,"effect_id":o.effect.id,"description":name,"occurrence_ref":o.occurrence_ref,"source_text":o.effect.source_text,"terms":o.terms}),
                reasons: o.reasons.clone(),
            };
            // UI rows are keyed by lineage, just like the other Comparison adapters.
            if let Some(rows) = effect_rows.remove(&o.occurrence_ref) {
                effect_rows.insert(fact.lineage.clone(), rows);
            }
            for member in &mut evaluated.applied {
                if o.basis_recipients.contains(&member.member_id)
                    || o.applied_recipients.contains(&member.member_id)
                    || member.pending_refs.contains(&o.occurrence_ref)
                {
                    member.facts.effects.push(fact.clone());
                }
            }
            for term in &o.terms {
                if let EffectAction::AddImmunity {
                    mechanic_id, value, ..
                } = &term.raw_action
                {
                    let mut immunity = fact.clone();
                    immunity.lineage = format!("{}/immunity/{}", fact.lineage, term.action_index);
                    immunity.label = mechanic_id.clone();
                    immunity.semantics = json!({"mechanic_id":mechanic_id,"value":value,"provider":o.source_actor.character_id,"effect":fact.semantics});
                    facts.immunities.push(immunity);
                }
            }
            facts.effects.push(fact);
        }
        for member in &mut evaluated.applied {
            for row in &mut member.facts.numeric {
                for part in &mut row.parts {
                    if let Some(name) = visual_members
                        .iter()
                        .find(|v| v["member_id"] == part.source["source_member_id"])
                        .and_then(|v| v["name"].as_str())
                    {
                        part.source["description"] = json!(name);
                    }
                }
            }
        }
        context = Some(evaluated);
    } else {
        facts.evaluable = false;
    }
    Ok(Item {
        formation: context,
        selection: selection.clone(),
        domain: common::Domain::Formation,
        source_type: "BUILD",
        catalogue: s.identity(),
        facts,
        issues: issues.iter().map(|i| i.message.clone()).collect(),
        equipped: formation.occupied(),
        total: 4,
        can_open: !refused,
        builder_recipe: Some(selection.recipe.clone()),
        metadata: json!({"members":visual_members,"scope":"TALENTS_ONLY","main":"NOT_EVALUATED"}),
        attributes: Value::Null,
        documentary: vec![],
        recorded_prose: vec![],
        effect_rows,
        bonus_rows: Default::default(),
        effect_reasons: Default::default(),
        visual_name: selection.name.clone(),
        asset_id: None,
        visual_slots: Default::default(),
        piece_previews: Default::default(),
        self_nature_options: vec![],
    })
}

fn canonical_query(s: &CatalogueSnapshot, mut q: PackageQuery) -> (PackageQuery, bool) {
    if let Some(id) = &q.character_id {
        let n = s.contents.iter().find_map(|c| match c {
            Content::NinjaDefinition(n) if n.id == *id => Some(n),
            _ => None,
        });
        let Some(n) = n else {
            return (q, false);
        };
        if q.role.is_some_and(|r| r != n.role)
            || q.gender.is_some_and(|g| Some(g) != n.gender)
            || q.combat_type.is_some_and(|c| Some(c) != n.combat_type)
            || q.character_group_ids
                .as_ref()
                .is_some_and(|groups| groups != &n.character_group_ids)
        {
            return (q, false);
        }
        q.role = Some(n.role);
        q.gender = n.gender;
        q.combat_type = n.combat_type;
        q.character_group_ids = Some(n.character_group_ids.clone());
    }
    (q, true)
}
fn query_pair(
    a: &FormationContext,
    b: &FormationContext,
    q: PackageQuery,
    valid: bool,
    scope: PackageScope,
) -> AppResult<PackageComparison> {
    let mut pa = query_package(&a.source_registry, q.clone(), a.complete);
    let mut pb = query_package(&b.source_registry, q.clone(), b.complete);
    pa.valid = valid;
    pb.valid = valid;
    if !valid {
        pa.facts.evaluable = false;
        pb.facts.evaluable = false;
    }
    let differences = package_diff_for(&pa, &pb, scope)?;
    let control_offense = control_offense_diff(&pa, &pb, &differences)?;
    Ok(PackageComparison {
        query: q,
        scope,
        a: pa,
        b: pb,
        differences,
        control_offense,
    })
}
pub fn compare(
    s: &CatalogueSnapshot,
    a: &Item,
    b: &Item,
    query: Option<PackageQuery>,
) -> AppResult<FormationDifferences> {
    let ids = |i: &Item| -> Vec<ContentId> {
        i.metadata["members"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["character_id"].as_str().map(Into::into))
            .collect()
    };
    let ai = ids(a);
    let bi = ids(b);
    let mut out = FormationDifferences {
        coverage: None,
        package: vec![],
        query: None,
        members: vec![],
        roster_added: bi.iter().filter(|id| !ai.contains(id)).cloned().collect(),
        roster_removed: ai.iter().filter(|id| !bi.contains(id)).cloned().collect(),
        package_shared: false,
        applied_changed: false,
    };
    if let (Some(a), Some(b)) = (&a.formation, &b.formation) {
        out.coverage = Some(coverage::compare_coverage(s, a, b));
        for n in NATURES {
            out.package.push(query_pair(
                a,
                b,
                PackageQuery {
                    nature: Some(n),
                    ..Default::default()
                },
                true,
                PackageScope::NatureBaseline,
            )?);
        }
        if let Some(q) = query {
            let (q, valid) = canonical_query(s, q);
            out.query = Some(query_pair(a, b, q, valid, PackageScope::LogicalProfile)?);
        }
        for ma in &a.applied {
            for mb in &b.applied {
                let mut differences = common::diff(&ma.facts, &mb.facts)?;
                for r in &mut differences.numeric {
                    if !ma.complete || !mb.complete {
                        r.delta = None;
                        r.reason = Some("KNOWN_SUBTOTAL_BUT_INCOMPLETE".into());
                        for cell in [&mut r.a, &mut r.b] {
                            if !cell.parts.is_empty() {
                                cell.value = cell.parts.iter().map(|p| p.value).sum();
                                cell.state = common::State::Unknown;
                            }
                        }
                    }

                    if [&ma.qualified_terms, &mb.qualified_terms]
                        .iter()
                        .any(|terms| {
                            terms.iter().any(|t| {
                                matches!(t.availability, "UNKNOWN" | "QUALIFIED")
                                    && t.key.as_ref().map_or_else(
                                        || {
                                            t.availability == "UNKNOWN"
                                                && t.source["target"]["side"] != "ENEMY"
                                        },
                                        |k| {
                                            k.recipient != "ENEMY_POLICY"
                                                && k.stat_id == r.key.stat_id
                                        },
                                    )
                            })
                        })
                    {
                        r.delta = None;
                        r.reason = Some("KNOWN_SUBTOTAL_BUT_INCOMPLETE".into());
                    }
                    if r.change == common::Change::Unchanged
                        && parts_signature(&r.a.parts) != parts_signature(&r.b.parts)
                    {
                        r.change = common::Change::Modified;
                    }
                }
                out.members.push(MemberComparison {
                    a: ma.member_id,
                    b: mb.member_id,
                    differences,
                });
            }
        }
        let signature = |c: &FormationContext| {
            let mut terms:Vec<_>=c.source_registry.iter().map(|o| {
                let mut effect=json!(o.effect);
                effect.as_object_mut().unwrap().remove("id");
                effect.as_object_mut().unwrap().remove("source_text");
                common::canonical_sets(&mut effect);
                json!({"provider":o.source_actor.character_id,"ability":o.ability,"effect":effect,"self_nature":if o.effect.target.side==Side::Self_ {Some(o.source_actor.nature)} else {None}}).to_string()
            }).collect();
            terms.sort();
            terms
        };
        out.package_shared = signature(a) == signature(b);
        let distribution = |c: &FormationContext| {
            let mut values:Vec<_>=c.applied.iter().map(|m| {
                let mut numeric:Vec<_>=m.facts.numeric.iter().map(|r|json!({"key":r.key,"value":r.value}).to_string()).collect();numeric.sort();
                let mut immunities:Vec<_>=m.facts.immunities.iter().map(|f|f.semantics.to_string()).collect();immunities.sort();
                json!({"ninja":m.actor.character_id,"nature":m.actor.nature,"numeric":numeric,"immunities":immunities}).to_string()
            }).collect();
            values.sort();
            values
        };
        out.applied_changed = distribution(a) != distribution(b);
    }
    Ok(out)
}
