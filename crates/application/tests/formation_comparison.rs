use application::{
    catalogue::*, comparison::*, desktop::reference_catalogue, formation_comparison::PackageQuery,
    user_data::*,
};
use domain::*;
use engine::comparison::Change;
use serde_json::json;

fn catalogue() -> CatalogueSnapshot {
    let mut s = reference_catalogue().unwrap().snapshot().clone();
    let source = s
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) => Some(n.clone()),
            _ => None,
        })
        .unwrap();
    for (id, role) in [
        ("test:support", NinjaRole::Support),
        ("test:vanguard", NinjaRole::Vanguard),
    ] {
        let mut n = source.clone();
        n.id = id.into();
        n.name = id.into();
        n.role = role;
        s.contents.push(Content::NinjaDefinition(n));
    }
    s
}
fn draft(s: &CatalogueSnapshot) -> ManualFormation {
    let mut f = ManualFormation::default();
    for (i, n) in s
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(n) if n.role == NinjaRole::Support => Some(n),
            _ => None,
        })
        .take(2)
        .enumerate()
    {
        f.members[i * 2] = Some(FormationMember {
            member_id: FormationMemberId(i as u64 + 4),
            build: ManualNinjaBuild {
                pvp: None,
                profile: ProfileNinja {
                    character_id: n.id.clone(),
                    nature: Nature::Fire,
                    awakening_stage: Stage::default(),
                    opponent: Some(OpponentScope {
                        nature: Some(Nature::Water),
                        gender: None,
                        role: None,
                    }),
                },
                equipment: Default::default(),
                accessories: Default::default(),
            },
        });
    }
    f.next_member_id = 20;
    f
}
fn cap(s: &CatalogueSnapshot, f: &ManualFormation) -> SelectionSnapshot {
    capture(
        s,
        Source::Recipe {
            recipe: Box::new(Recipe::FormationBuild {
                formation: Box::new(f.clone()),
            }),
            name: Some("Draft team".into()),
            origin: "BUILDER".into(),
        },
        &InMemoryUserData::default(),
        "2026-10-16T12:00:00Z",
    )
    .unwrap()
}
#[test]
fn draft_and_saved_snapshots_keep_the_complete_recipe_by_value_without_writes() {
    let s = catalogue();
    let mut f = draft(&s);
    let a = cap(&s, &f);
    let mut user = InMemoryUserData::default();
    let saved = user.create_formation("Saved", &f, "now").unwrap();
    let b = capture(
        &s,
        Source::Saved {
            domain: engine::comparison::Domain::Formation,
            id: saved.id.0,
        },
        &user,
        "then",
    )
    .unwrap();
    f.members[0].as_mut().unwrap().build.profile.nature = Nature::Water;
    user.replace_formation(saved.id, &f, "later").unwrap();
    assert_eq!(json!(a.recipe), json!(b.recipe));
    let Recipe::FormationBuild { formation } = a.recipe.clone() else {
        panic!()
    };
    assert_eq!(formation.next_member_id, 20);
    assert_eq!(formation.members[1], None);
    assert!(
        formation.members[0]
            .as_ref()
            .unwrap()
            .build
            .profile
            .opponent
            .is_some()
    );
    let before = json!(user.list_formations().unwrap());
    let result = compare(
        &s,
        &Request {
            a: Some(a),
            b: Some(b),
        },
    )
    .unwrap();
    assert!(
        result
            .formation
            .unwrap()
            .package
            .iter()
            .flat_map(|p| &p.differences.numeric)
            .all(|r| r.delta == Some(0.) || r.delta.is_none())
    );
    assert_eq!(before, json!(user.list_formations().unwrap()));
}
#[test]
fn both_sides_reevaluate_their_recipes_under_one_catalogue_revision() {
    let mut s = catalogue();
    let f = draft(&s);
    let a = cap(&s, &f);
    s.revision += 4;
    let r = compare(
        &s,
        &Request {
            a: Some(a.clone()),
            b: Some(a),
        },
    )
    .unwrap();
    assert_eq!(
        r.a.as_ref().unwrap().catalogue,
        r.b.as_ref().unwrap().catalogue
    );
    assert_eq!(r.catalogue.revision, s.revision);
    assert!(r.a.unwrap().selection.captured_catalogue.unwrap().revision < s.revision);
}
#[test]
fn excluded_gear_is_preserved_even_when_broken_and_never_enters_the_scope() {
    let s = catalogue();
    let mut f = draft(&s);
    let clean = cap(&s, &f);
    f.members[0].as_mut().unwrap().build.equipment.weapon = Some(EquipmentSelection {
        set_id: "missing:set".into(),
        piece_id: "missing:piece".into(),
        stage: Stage("R8".into()),
    });
    let captured = cap(&s, &f);
    let item = evaluate_item(&s, &captured).unwrap();
    assert_eq!(
        json!(item.selection.recipe),
        json!(Recipe::FormationBuild {
            formation: Box::new(f)
        })
    );
    let r = compare(
        &s,
        &Request {
            a: Some(clean),
            b: Some(captured),
        },
    )
    .unwrap();
    assert!(item.issues.is_empty());
    assert!(r.formation.unwrap().package_shared);
    assert!(
        item.formation
            .unwrap()
            .source_registry
            .iter()
            .all(|o| matches!(
                o.ability,
                engine::NinjaAbility::Talent | engine::NinjaAbility::TalentAwakening { .. }
            ))
    );
}
#[test]
fn invalid_saved_composition_is_captured_but_not_silently_repaired_or_evaluated() {
    let s = catalogue();
    let mut f = draft(&s);
    f.members[2].as_mut().unwrap().build.profile.character_id = "missing:ninja".into();
    let mut user = InMemoryUserData::default();
    let saved = user.create_formation("Broken", &f, "now").unwrap();
    let a = capture(
        &s,
        Source::Saved {
            domain: engine::comparison::Domain::Formation,
            id: saved.id.0,
        },
        &user,
        "then",
    )
    .unwrap();
    let item = evaluate_item(&s, &a).unwrap();
    assert!(item.formation.is_none());
    assert!(!item.facts.evaluable);
    assert!(!item.can_open);
    assert_eq!(
        json!(item.selection.recipe),
        json!(Recipe::FormationBuild {
            formation: Box::new(f)
        })
    );
}
#[test]
fn impossible_identity_profiles_do_not_produce_a_guaranteed_delta() {
    let s = catalogue();
    let f = draft(&s);
    let a = cap(&s, &f);
    let id = f.members[0]
        .as_ref()
        .unwrap()
        .build
        .profile
        .character_id
        .clone();
    let r = compare_with_query(
        &s,
        &Request {
            a: Some(a.clone()),
            b: Some(a),
        },
        Some(PackageQuery {
            character_id: Some(id),
            role: Some(NinjaRole::Vanguard),
            ..Default::default()
        }),
    )
    .unwrap();
    let q = r.formation.unwrap().query.unwrap();
    assert!(!q.a.valid);
    assert!(q.differences.numeric.iter().all(|r| r.delta.is_none()));
}
#[test]
fn member_pairs_select_applied_profiles_even_for_distinct_roles_and_swap() {
    let s = catalogue();
    let mut f = draft(&s);
    let v = s
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.role == NinjaRole::Vanguard => Some(n),
            _ => None,
        })
        .unwrap();
    f.members[3] = Some(FormationMember {
        member_id: FormationMemberId(19),
        build: ManualNinjaBuild {
            pvp: None,
            profile: ProfileNinja {
                character_id: v.id.clone(),
                nature: Nature::Water,
                awakening_stage: Stage::default(),
                opponent: None,
            },
            equipment: Default::default(),
            accessories: Default::default(),
        },
    });
    let a = cap(&s, &f);
    f.members[0].as_mut().unwrap().build.profile.nature = Nature::Water;
    let b = cap(&s, &f);
    let r = compare(
        &s,
        &Request {
            a: Some(a.clone()),
            b: Some(b.clone()),
        },
    )
    .unwrap();
    let reversed = compare(
        &s,
        &Request {
            a: Some(b),
            b: Some(a),
        },
    )
    .unwrap();
    let d = r.formation.unwrap();
    assert_eq!(d.members.len(), 9);
    let pair = d
        .members
        .iter()
        .find(|p| p.a == FormationMemberId(19) && p.b == FormationMemberId(4))
        .unwrap();
    let reverse = reversed
        .formation
        .unwrap()
        .members
        .into_iter()
        .find(|p| p.b == FormationMemberId(19) && p.a == FormationMemberId(4))
        .unwrap();
    for row in &pair.differences.numeric {
        assert_eq!(row.key.recipient, "SELECTED_MEMBER");
        if let Some(delta) = row.delta {
            let opposite = reverse
                .differences
                .numeric
                .iter()
                .find(|r| r.key == row.key)
                .unwrap();
            assert_eq!(opposite.delta, Some(-delta));
        }
    }
    assert!(
        r.a.unwrap()
            .formation
            .unwrap()
            .applied
            .iter()
            .all(|m| !m.actor.is_main_character)
    );
}
#[test]
fn reordering_and_local_identity_changes_are_not_roster_or_package_changes() {
    let s = catalogue();
    let mut f = draft(&s);
    let a = cap(&s, &f);
    f.members.swap(0, 2);
    for (i, m) in f.members.iter_mut().flatten().enumerate() {
        m.member_id = FormationMemberId(10 + i as u64);
    }
    let b = cap(&s, &f);
    let d = compare(
        &s,
        &Request {
            a: Some(a),
            b: Some(b),
        },
    )
    .unwrap()
    .formation
    .unwrap();
    assert!(d.roster_added.is_empty() && d.roster_removed.is_empty());
    assert!(d.package_shared);
    assert!(!d.applied_changed);
}
#[test]
fn shared_coverage_intersects_natures_and_roles_on_both_sides_and_keeps_pending_actions() {
    let mut s = catalogue();
    let formation = draft(&s);
    let members: Vec<_> = formation.members.iter().flatten().collect();
    assert_eq!(members.len(), 2);
    for (index, m) in members.iter().enumerate() {
        let n = s
            .contents
            .iter_mut()
            .find_map(|c| match c {
                Content::NinjaDefinition(n) if n.id == m.build.profile.character_id => Some(n),
                _ => None,
            })
            .unwrap();
        let effect = |id: &str, target: serde_json::Value, stat: &str, value: f64| {
            json!({
                "id":id,"trigger":"ALWAYS","resolution_timing":"IMMEDIATE","lifetime":{"type":"WHILE_SOURCE_ACTIVE"},
                "target":target,"conditions":[],"calculation_support":"FULL",
                "actions":[{"type":"MODIFY_STAT","stat_id":stat,"operation":"ADD_PERCENT_POINTS","value":value}]
            })
        };
        let target = if index == 0 {
            json!({"side":"ALLY","selection":"ALL","quantity":5,"include_self":true,"natures":["FIRE","EARTH","THUNDER"]})
        } else {
            json!({"side":"ALLY","selection":"ALL","include_self":true,"natures":["FIRE","EARTH","WATER"],"roles":["SUPPORT"]})
        };
        let mut es = vec![effect(
            "test:shared",
            target,
            "stat:damage_rate",
            if index == 0 { 30. } else { 40. },
        )];
        if index == 0 {
            es.push(effect(
                "test:exclusive",
                json!({"side":"SELF","selection":"ALL","include_self":true}),
                "stat:damage_rate",
                75.,
            ));
            let mut conditional = effect(
                "test:conditional",
                json!({"side":"ALLY","selection":"ALL","include_self":true}),
                "stat:damage_rate",
                100.,
            );
            conditional["trigger"] = json!("AFTER_SKILL");
            es.push(conditional);
            es.push(effect(
                "test:rival",
                json!({"side":"ENEMY","selection":"ALL","roles":["ASSAULTER"]}),
                "stat:damage_rate",
                -40.,
            ));
        }
        n.talent.effects = serde_json::from_value(json!(es)).unwrap();
    }
    let mut rival = formation.clone();
    rival.members[2] = None;
    let r = compare(
        &s,
        &Request {
            a: Some(cap(&s, &formation)),
            b: Some(cap(&s, &rival)),
        },
    )
    .unwrap();
    let report = r.formation.as_ref().unwrap().coverage.as_ref().unwrap();
    let registry =
        &r.a.as_ref()
            .unwrap()
            .formation
            .as_ref()
            .unwrap()
            .source_registry;
    let values = |refs: &[String]| {
        refs.iter()
            .map(|id| {
                registry
                    .iter()
                    .flat_map(|o| &o.terms)
                    .find_map(|t| {
                        if &t.contribution_ref == id {
                            json!(t.raw_action)["value"].as_f64()
                        } else {
                            None
                        }
                    })
                    .unwrap()
            })
            .sum::<f64>()
    };
    for (nature, role, left, right) in [
        (Nature::Fire, NinjaRole::Support, 70., 30.),
        (Nature::Earth, NinjaRole::Support, 70., 30.),
        (Nature::Water, NinjaRole::Support, 40., 0.),
        (Nature::Thunder, NinjaRole::Support, 30., 30.),
        (Nature::Fire, NinjaRole::Vanguard, 30., 30.),
        (Nature::Wind, NinjaRole::Support, 0., 0.),
    ] {
        let group = report
            .allies
            .iter()
            .find(|g| {
                g.profiles
                    .iter()
                    .any(|q| q.nature == Some(nature) && q.role == Some(role))
            })
            .unwrap();
        assert_eq!(
            (values(&group.a.confirmed), values(&group.b.confirmed)),
            (left, right)
        );
        assert_eq!(group.a.pending.len(), 1);
        assert!(
            group.a.pending[0]
                .restrictions
                .contains(&"AFTER_SKILL".to_string())
        );
    }
    assert!(report.enemies.iter().any(|g| {
        g.a.confirmed.len() == 1
            && g.profiles
                .iter()
                .all(|q| q.opponent.unwrap().role == Some(NinjaRole::Assaulter))
    }));
    let receiver = &r.a.as_ref().unwrap().formation.as_ref().unwrap().applied[0];
    let dr = receiver
        .facts
        .numeric
        .iter()
        .find(|row| row.key.stat_id.0 == "basis:DAMAGE_AVOID_OFFENSE")
        .unwrap();
    assert_eq!(dr.value, Some(145.));
    assert_eq!(dr.parts.len(), 3);
}

#[test]
fn collective_identity_witnesses_use_catalogue_traits_and_exclude_the_emitter() {
    let mut s = catalogue();
    let f = draft(&s);
    let ids: Vec<_> = f
        .members
        .iter()
        .flatten()
        .map(|m| m.build.profile.character_id.clone())
        .collect();
    let group: GroupId = "group:test-receivers".into();
    for n in s.contents.iter_mut().filter_map(|c| match c {
        Content::NinjaDefinition(n) => Some(n),
        _ => None,
    }) {
        n.talent.effects.clear();
        if ids.contains(&n.id) {
            n.gender = Some(Gender::Female);
            n.combat_type = Some(CombatType::Genjutsu);
            n.character_group_ids = vec![group.clone()];
        }
        if n.id == ids[0] {
            n.talent.effects=serde_json::from_value(json!([{
                "id":"test:other","trigger":"ALWAYS","resolution_timing":"IMMEDIATE",
                "lifetime":{"type":"WHILE_SOURCE_ACTIVE"},"conditions":[],"calculation_support":"FULL",
                "target":{"side":"ALLY","selection":"ALL","include_self":false,"roles":["SUPPORT"],
                    "genders":["FEMALE"],"combat_types":["GENJUTSU"],"character_group_ids":[group]},
                "actions":[{"type":"MODIFY_STAT","stat_id":"stat:speed","operation":"ADD_PERCENT_POINTS","value":15}]
            }])).unwrap();
        }
    }
    let capture = cap(&s, &f);
    let r = compare(
        &s,
        &Request {
            a: Some(capture.clone()),
            b: Some(capture),
        },
    )
    .unwrap();
    let coverage = r.formation.unwrap().coverage.unwrap();
    for (i, id) in ids.iter().enumerate() {
        let g = coverage
            .allies
            .iter()
            .find(|g| {
                g.profiles
                    .iter()
                    .any(|q| q.character_id.as_ref() == Some(id))
            })
            .unwrap();
        assert_eq!(g.a.confirmed.len(), usize::from(i == 1));
        assert_eq!(g.a.confirmed, g.b.confirmed);
        assert!(g.a.pending.is_empty());
    }
    assert!(
        coverage
            .allies
            .iter()
            .filter(|g| !g.a.confirmed.is_empty())
            .flat_map(|g| &g.profiles)
            .all(|q| q.gender == Some(Gender::Female)
                && q.combat_type == Some(CombatType::Genjutsu)
                && q.character_group_ids.as_ref().unwrap().contains(&group)
                && q.character_id.as_ref() != Some(&ids[0]))
    );
}

#[test]
fn roster_replacement_reports_inventory_without_pairing_slots() {
    let s = catalogue();
    let mut f = draft(&s);
    let old = f.members[0]
        .as_ref()
        .unwrap()
        .build
        .profile
        .character_id
        .clone();
    let a = cap(&s, &f);
    let replacement = s
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n)
                if n.role == NinjaRole::Support
                    && !f
                        .members
                        .iter()
                        .flatten()
                        .any(|m| m.build.profile.character_id == n.id) =>
            {
                Some(n.id.clone())
            }
            _ => None,
        })
        .unwrap();
    f.members[0].as_mut().unwrap().build.profile.character_id = replacement.clone();
    let b = cap(&s, &f);
    let d = compare(
        &s,
        &Request {
            a: Some(a),
            b: Some(b),
        },
    )
    .unwrap()
    .formation
    .unwrap();
    assert_eq!(d.roster_removed, vec![old]);
    assert_eq!(d.roster_added, vec![replacement]);
}
#[test]
fn same_selection_is_semantically_unchanged_and_no_top_level_numeric_sum_exists() {
    let s = catalogue();
    let a = cap(&s, &draft(&s));
    let r = compare(
        &s,
        &Request {
            a: Some(a.clone()),
            b: Some(a),
        },
    )
    .unwrap();
    let d = r.differences.unwrap();
    assert!(d.numeric.is_empty());
    assert!(d.effects.iter().all(|r| r.change == Change::Unchanged));
}

#[test]
fn awakening_resolution_add_replace_remove_and_unknown_sources_are_preserved() {
    let mut s = catalogue();
    let mut f = draft(&s);
    let id = f.members[0]
        .as_ref()
        .unwrap()
        .build
        .profile
        .character_id
        .clone();
    let n = s
        .contents
        .iter_mut()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.id == id => Some(n),
            _ => None,
        })
        .unwrap();
    n.talent.effects.clear();
    let e = |value: f64| json!({"id":"test:awake","trigger":"ALWAYS","resolution_timing":"IMMEDIATE","lifetime":{"type":"WHILE_SOURCE_ACTIVE"},"target":{"side":"ALLY","selection":"ALL","include_self":true},"conditions":[],"actions":[{"type":"MODIFY_STAT","stat_id":"stat:attack","operation":"ADD_PERCENT_POINTS","value":value}],"calculation_support":"FULL"});
    n.talent_awakenings=serde_json::from_value(json!([
        {"stage":"AW1","operations":[{"type":"ADD_EFFECT_GROUP","group_id":"group:test","effects":[e(10.)]}]},
        {"stage":"AW2","operations":[{"type":"REPLACE_EFFECT_GROUP","group_id":"group:test","effects":[e(25.)]}]},
        {"stage":"AW3","operations":[{"type":"REMOVE_EFFECT_GROUP","group_id":"group:test"}]}
    ])).unwrap();
    for (stage, expected) in [
        ("BASE", None),
        ("AW1", Some(10.)),
        ("AW2", Some(25.)),
        ("AW3", None),
    ] {
        f.members[0].as_mut().unwrap().build.profile.awakening_stage = Stage(stage.into());
        let c = evaluate_item(&s, &cap(&s, &f)).unwrap().formation.unwrap();
        let terms: Vec<_> = c
            .source_registry
            .iter()
            .filter(|o| o.source_member_id == FormationMemberId(4))
            .flat_map(|o| &o.terms)
            .collect();
        assert_eq!(
            terms.first().and_then(|t| match t.raw_action {
                EffectAction::ModifyStat { value, .. } => Some(value),
                _ => None,
            }),
            expected
        );
    }
    f.members[0].as_mut().unwrap().build.profile.awakening_stage = Stage("MISSING".into());
    let c = evaluate_item(&s, &cap(&s, &f)).unwrap().formation.unwrap();
    assert!(!c.complete);
    assert_eq!(c.applied.len(), 2);
    assert!(c.applied.iter().all(|m| !m.complete));
}

#[test]
fn nature_baseline_and_logical_profile_have_explicit_scopes_and_share_raw_control_components() {
    let mut s = catalogue();
    let mut f = draft(&s);
    f.members[2] = None;
    let member = f.members[0].as_mut().unwrap();
    member.build.profile.nature = Nature::Earth;
    let id = member.build.profile.character_id.clone();
    let n = s
        .contents
        .iter_mut()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.id == id => Some(n),
            _ => None,
        })
        .unwrap();
    let action = |stat: &str, value| json!({"type":"MODIFY_STAT","stat_id":format!("stat:{stat}"),"operation":"ADD_PERCENT_POINTS","value":value,"stacking_rule":"ADDITIVE"});
    let effect = |target, actions| json!({"id":"test:package","trigger":"ALWAYS","resolution_timing":"IMMEDIATE","lifetime":{"type":"WHILE_SOURCE_ACTIVE"},"target":target,"conditions":[],"actions":actions,"calculation_support":"FULL"});
    n.talent.effects=serde_json::from_value(json!([
        effect(json!({"side":"ALLY","selection":"ALL","include_self":true}),json!([action("speed",468.),action("control_rate",40.)])),
        effect(json!({"side":"ALLY","selection":"ALL","include_self":true,"natures":["EARTH"],"roles":["SUPPORT"]}),json!([action("speed",40.)])),
        effect(json!({"side":"ENEMY","selection":"ALL","natures":["WATER"]}),json!([action("control_resistance",-20.)]))
    ])).unwrap();
    n.talent_awakenings.clear();
    let a = cap(&s, &f);
    let result = compare_with_query(
        &s,
        &Request {
            a: Some(a.clone()),
            b: Some(a),
        },
        Some(PackageQuery {
            nature: Some(Nature::Earth),
            role: Some(NinjaRole::Support),
            ..Default::default()
        }),
    )
    .unwrap();
    let formation = result.formation.unwrap();
    let baseline = formation
        .package
        .iter()
        .find(|p| p.query.nature == Some(Nature::Earth))
        .unwrap();
    assert_eq!(json!(baseline.scope), "NATURE_BASELINE");
    let speed = baseline
        .differences
        .numeric
        .iter()
        .find(|r| r.key.stat_id.0 == "stat:speed")
        .unwrap();
    assert_eq!((speed.a.value, speed.delta), (Some(468.), Some(0.)));
    assert!(
        !baseline
            .a
            .residual_terms
            .iter()
            .find(|t| t.key.as_ref().is_some_and(|k| k.stat_id.0 == "stat:speed"))
            .unwrap()
            .blocks_nature_baseline
    );
    let query = formation.query.unwrap();
    assert_eq!(json!(query.scope), "LOGICAL_PROFILE");
    assert_eq!(
        query
            .differences
            .numeric
            .iter()
            .find(|r| r.key.stat_id.0 == "stat:speed")
            .unwrap()
            .a
            .value,
        Some(508.)
    );
    assert_eq!(baseline.control_offense.numeric.len(), 2);
    assert_eq!(
        baseline
            .control_offense
            .numeric
            .iter()
            .find(|r| r.key.recipient == "ENEMY_POLICY")
            .unwrap()
            .a
            .value,
        Some(-20.)
    );
    assert!(
        baseline
            .control_offense
            .numeric
            .iter()
            .all(|r| !r.key.stat_id.0.starts_with("basis:"))
    );
}
