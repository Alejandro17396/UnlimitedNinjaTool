//! Strategic Profiles on the real catalogue (package `2026.10.06-catalogue-fixes`, revision 9).
//! Assertions are semantic (which signal exists, where it is scored, what it is never mixed
//! with); bands that legitimately move when content enters are not frozen.
use domain::*;
use engine::NinjaAbility;
use engine::strategic::*;
use std::collections::BTreeSet;
use std::sync::OnceLock;

struct Catalogue {
    contents: Vec<Content>,
    stats: StatCatalogue,
    index: StrategicIndex,
}
fn load() -> (Vec<Content>, StatCatalogue) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let stats = serde_json::from_slice(&std::fs::read(root.join("stats.json")).unwrap()).unwrap();
    let mut files: Vec<_> = std::fs::read_dir(root.join("content"))
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    files.sort();
    let contents = files
        .iter()
        .map(|f| serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap())
        .collect();
    (contents, stats)
}
fn catalogue() -> &'static Catalogue {
    static CATALOGUE: OnceLock<Catalogue> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        let (contents, stats) = load();
        let index = StrategicIndex::build(
            &StrategicCatalogue::from_contents(&contents, &stats),
            DiscoveryStage::Max,
            StrategicConfig::default(),
        );
        Catalogue {
            contents,
            stats,
            index,
        }
    })
}
fn ninja(name: &str) -> &'static NinjaDefinition {
    catalogue()
        .contents
        .iter()
        .find_map(|c| match c {
            Content::NinjaDefinition(n) if n.name == name => Some(n),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{name}"))
}
fn signals(name: &str) -> &'static EntitySignals {
    catalogue().index.signals(&ninja(name).id).unwrap()
}
fn at(name: &str, stage: &str) -> EntitySignals {
    ninja_signals(ninja(name), &Stage(stage.into()), &catalogue().stats).unwrap()
}
fn profile(name: &str, tier: Tier) -> EntityProfile {
    catalogue()
        .index
        .profile(
            &ninja(name).id,
            &ProfileRequest {
                tier,
                ..Default::default()
            },
        )
        .unwrap()
}
/// Every scored contribution of a profile (axes, rare capabilities and counters).
fn all_contributions(p: &ProfileResult) -> Vec<&ScoredContribution> {
    p.axes
        .iter()
        .flat_map(|a| &a.contributions)
        .chain(&p.rare_capabilities)
        .chain(p.counters.iter().map(|c| &c.contribution))
        .collect()
}
fn stat_atoms<'a>(s: &'a EntitySignals, stat: &str) -> Vec<&'a SignalAtom> {
    s.atoms
        .iter()
        .filter(|a| a.signal.stat().is_some_and(|id| id.0 == stat))
        .collect()
}

#[test]
fn the_whole_catalogue_is_indexed_at_its_maximum_stage() {
    let c = catalogue();
    assert!(c.index.skipped().is_empty(), "{:?}", c.index.skipped());
    assert_eq!(c.index.entities().len(), c.contents.len());
    for entity in c.index.entities() {
        assert_eq!(
            Some(&entity.stage),
            entity.available_stages.last(),
            "{}",
            entity.entity.name
        );
    }
    // Populations never mix entity kinds.
    for population in c.index.populations() {
        for (id, _) in &population.members {
            assert_eq!(
                c.index.signals(id).unwrap().entity.kind,
                population.key.kind
            );
        }
    }
    // Deterministic: a second build gives the same profiles.
    let again = StrategicIndex::build(
        &StrategicCatalogue::from_contents(&c.contents, &c.stats),
        DiscoveryStage::Max,
        StrategicConfig::default(),
    );
    let request = ProfileRequest::default();
    assert_eq!(
        serde_json::to_string(&c.index.profiles(&request)).unwrap(),
        serde_json::to_string(&again.profiles(&request)).unwrap()
    );
}

#[test]
fn orochimaru_akatsuki_keeps_its_single_target_avoid_injury_as_recorded() {
    let s = signals("Orochimaru (Akatsuki)");
    let ranked: Vec<_> = stat_atoms(s, "stat:avoid_injury")
        .into_iter()
        .filter(|a| a.recipients.scope.class == ScopeClass::AllySelected)
        .collect();
    assert_eq!(ranked.len(), 1);
    let atom = ranked[0];
    assert_eq!(atom.magnitude, Some(50.0));
    assert_eq!(atom.recipients.selector.selection, Selection::Lowest);
    assert_eq!(atom.recipients.selector.quantity, Some(1));
    assert_eq!(
        atom.recipients.selector.ranking_key.as_deref(),
        Some("CURRENT_HP")
    );
    assert_eq!(atom.availability.level, AvailabilityLevel::Conditional);
    assert_eq!(
        atom.availability.blocker.as_deref(),
        Some("RANKING_SELECTOR")
    );
    // Base never reads it, and nothing turns it into a team aura (50 / 5 = 10).
    let base = profile("Orochimaru (Akatsuki)", Tier::Base);
    let tanking = base.profile(StrategicProfile::Tanking);
    assert!(
        all_contributions(tanking)
            .iter()
            .all(|c| c.key.scope.class != ScopeClass::AllySelected)
    );
    for population in catalogue().index.populations() {
        if population.key.axis == Axis::Air && population.key.scope.class == ScopeClass::Team {
            assert!(population.members.iter().all(|(id, _)| id != &s.entity.id));
        }
    }
    // Potential shows it as what it is: +50 to one ally, in its own population.
    let potential = profile("Orochimaru (Akatsuki)", Tier::Potential);
    let single = all_contributions(potential.profile(StrategicProfile::Tanking))
        .into_iter()
        .find(|c| c.key.scope.class == ScopeClass::AllySelected && c.key.axis == Axis::Air)
        .unwrap();
    assert_eq!(single.value, 50.0);
    assert_eq!(single.key.availability, AvailabilityLevel::Conditional);
    // Its Tanking comes from its team auras.
    assert!(tanking.band >= Band::High);
    assert!(tanking.strong_axes.contains(&Axis::EnemyAtkDown));
}

#[test]
fn kurotsuchi_contributes_team_avoid_injury_and_defense() {
    let p = profile("Kurotsuchi", Tier::Base);
    let tanking = p.profile(StrategicProfile::Tanking);
    let team = |axis: Axis| {
        all_contributions(tanking)
            .into_iter()
            .find(|c| c.key.axis == axis && c.key.scope.class == ScopeClass::Team)
            .unwrap()
    };
    let air = team(Axis::Air);
    assert_eq!(air.value, 40.0);
    assert_eq!(air.key.availability, AvailabilityLevel::Static);
    assert_eq!(
        air.atoms()[0].recipients.lenses,
        vec![Lens::Carrier, Lens::Enabler]
    );
    let def = team(Axis::Def);
    assert_eq!(
        def.value, 40.0,
        "Physical and Strategy Defense are not added"
    );
    assert_eq!(def.variants.len(), 2);
    assert_eq!(team(Axis::Hp).value, 30.0);
    assert!(tanking.band >= Band::Moderate);
}

#[test]
fn human_path_pain_gives_team_ignore_defense_at_its_maximum_awakening_only() {
    let max = signals("Human Path Pain");
    assert_eq!(max.stage.0, "AW1");
    let ignore = stat_atoms(max, "stat:ignore_defense");
    assert_eq!(ignore.len(), 1);
    assert_eq!(ignore[0].recipients.scope.class, ScopeClass::Team);
    assert_eq!(ignore[0].magnitude, Some(40.0));
    assert!(matches!(
        &ignore[0].unit,
        SignalUnit::Ninja {
            ability: NinjaAbility::TalentAwakening { stage, .. }
        } if stage.0 == "AW1"
    ));
    let damage = profile("Human Path Pain", Tier::Base);
    let damage = damage.profile(StrategicProfile::Damage);
    assert!(damage.axes.iter().any(|a| a.axis == Axis::IgnoreDef
        && a.contributions[0].value == 40.0
        && a.band >= Band::Moderate));
    // BASE has no Ignore Defense; evaluated on request against the same populations.
    let base = at("Human Path Pain", "BASE");
    assert!(stat_atoms(&base, "stat:ignore_defense").is_empty());
    let base = catalogue()
        .index
        .evaluate(&base, &ProfileRequest::default());
    assert!(
        base.profile(StrategicProfile::Damage)
            .axes
            .iter()
            .all(|a| a.axis != Axis::IgnoreDef)
    );
}

#[test]
fn armored_jiraiya_reflect_resistance_is_a_counter_never_tanking() {
    let p = profile("Armored Jiraiya", Tier::Base);
    let tanking = p.profile(StrategicProfile::Tanking);
    assert!(tanking.axes.iter().all(|a| a.axis != Axis::ReflectRes));
    assert!(tanking.band < Band::High, "{:?}", tanking.band);
    let reflect = tanking
        .counters
        .iter()
        .find(|c| c.contribution.key.axis == Axis::ReflectRes)
        .unwrap();
    assert_eq!(reflect.contribution.value, 170.0);
    // 150 is the template value; only the excess is scored.
    let template = reflect.contribution.normalization.template.unwrap();
    assert_eq!(template.kind, TemplateKind::Mode);
    assert_eq!(template.baseline, 150.0);
    assert!(
        reflect.coverage.is_none(),
        "no confirmed arithmetic, no coverage"
    );
    // His strength is Damage.
    assert!(p.band(StrategicProfile::Damage) >= Band::High);
}

#[test]
fn fuu_and_hayate_resist_defense_shields_as_a_counter_from_aw1() {
    for name in ["7-tail Fuu", "Hayate&Yugao"] {
        let p = profile(name, Tier::Base);
        let damage = p.profile(StrategicProfile::Damage);
        assert!(
            damage.axes.iter().all(|a| a.axis != Axis::ShieldBypass),
            "{name}"
        );
        let counter = damage
            .counters
            .iter()
            .find(|c| c.contribution.key.axis == Axis::ShieldBypass)
            .unwrap();
        assert_eq!(counter.contribution.value, 25.0);
        assert_eq!(counter.contribution.key.scope.class, ScopeClass::SelfOnly);
        // Coverage against every Defense Shield population (points against points).
        let coverage = counter.coverage.as_ref().unwrap();
        assert_eq!(coverage.against, Axis::Shield);
        assert!(!coverage.entries.is_empty());
        for entry in &coverage.entries {
            assert_eq!(entry.population.axis, Axis::Shield);
            assert!(entry.neutralized <= entry.n);
        }
        let base = at(name, "BASE");
        assert!(stat_atoms(&base, "stat:defense_shield_resistance").is_empty());
    }
}

#[test]
fn sarada_keeps_the_main_character_scope_apart() {
    let s = signals("Uchiha Sarada");
    let rid = stat_atoms(s, "stat:resistance_to_ignore_defense");
    assert_eq!(rid.len(), 2);
    let team = rid
        .iter()
        .find(|a| a.recipients.scope.class == ScopeClass::Team)
        .unwrap();
    let main = rid
        .iter()
        .find(|a| a.recipients.selector.is_main_character == Some(true))
        .unwrap();
    assert_eq!(team.magnitude, Some(40.0));
    assert_eq!(main.magnitude, Some(40.0));
    assert_eq!(main.recipients.scope.class, ScopeClass::TeamQualified);
    assert_eq!(
        main.recipients.scope.qualifiers,
        vec![Qualifier::MainCharacter]
    );
    assert_eq!(
        main.recipients.scope.qualification(),
        Some(Qualification::Identity)
    );
    assert_eq!(main.availability.level, AvailabilityLevel::Formation);
    // Sarada is not the main character: she only enables it.
    assert_eq!(main.recipients.lenses, vec![Lens::Enabler]);
    let p = profile("Uchiha Sarada", Tier::Base);
    let counters: Vec<_> = p
        .profile(StrategicProfile::Tanking)
        .counters
        .iter()
        .filter(|c| c.contribution.key.axis == Axis::ResistIgnoreDef)
        .collect();
    assert_eq!(counters.len(), 2);
    assert!(
        counters.iter().all(|c| c.contribution.value == 40.0),
        "never 80"
    );
    assert!(counters.iter().all(|c| c.coverage.is_some()));
}

#[test]
fn jigen_targets_the_hashirama_madara_group() {
    let s = signals("Otsutsuki Jigen");
    let group: Vec<_> = stat_atoms(s, "stat:avoid_injury")
        .into_iter()
        .filter(|a| !a.recipients.selector.character_group_ids.is_empty())
        .collect();
    assert_eq!(group.len(), 1);
    let atom = group[0];
    assert_eq!(
        atom.recipients.selector.character_group_ids,
        vec![GroupId::from("group:ninja:hashirama_madara")]
    );
    assert_eq!(atom.magnitude, Some(20.0));
    assert_eq!(atom.recipients.scope.qualifiers, vec![Qualifier::Group]);
    assert_eq!(atom.availability.level, AvailabilityLevel::Formation);
    assert_eq!(atom.recipients.lenses, vec![Lens::Enabler]);
    // The group is the real Hashirama-Madara's.
    assert!(
        ninja("Hashirama-Madara")
            .character_group_ids
            .contains(&GroupId::from("group:ninja:hashirama_madara"))
    );
    let base = at("Otsutsuki Jigen", "BASE");
    assert!(
        base.atoms
            .iter()
            .all(|a| a.recipients.selector.character_group_ids.is_empty())
    );
}

#[test]
fn hashirama_madara_defense_peak_shields_and_unevaluated_text() {
    let p = profile("Hashirama-Madara", Tier::Base);
    let tanking = p.profile(StrategicProfile::Tanking);
    let def = tanking.axes.iter().find(|a| a.axis == Axis::Def).unwrap();
    let own = def
        .contributions
        .iter()
        .find(|c| c.key.scope.class == ScopeClass::SelfOnly)
        .unwrap();
    assert_eq!(own.value, 80.0);
    let population = catalogue().index.population(&own.key).unwrap();
    assert_eq!(
        population.stats.values.last(),
        Some(&80.0),
        "the catalogue maximum"
    );
    assert!(own.band >= Band::High);
    // Physical shield to Vanguards/Assaulters and Strategy shield to Supporters: 60, never 120.
    let shield = all_contributions(tanking)
        .into_iter()
        .find(|c| c.key.axis == Axis::Shield)
        .unwrap();
    assert_eq!(shield.value, 60.0);
    assert_eq!(shield.variants.len(), 2);
    assert_eq!(shield.key.scope.class, ScopeClass::TeamQualified);
    // The lost-HP scaling is not evaluated, and it is said so; the title line is not text.
    assert!(p.not_evaluated.iter().any(|n| {
        n.reason == NotEvaluatedReason::UncoveredSourceText && n.text.starts_with("Every 10%")
    }));
    assert!(
        p.not_evaluated
            .iter()
            .all(|n| n.text != "The Power of Konoha Village")
    );
    assert!(p.band(StrategicProfile::Damage) >= Band::High);
}

#[test]
fn chojuro_shield_is_a_capability_and_his_control_is_enablement() {
    let p = profile("6th Mizukage Chojuro", Tier::Base);
    let tanking = p.profile(StrategicProfile::Tanking);
    let shield = all_contributions(tanking)
        .into_iter()
        .find(|c| c.key.axis == Axis::Shield)
        .unwrap();
    assert_eq!(shield.value, 70.0);
    assert!(shield.normalization.is_rare());
    for channel in &tanking.channels {
        assert!(channel.unverified_axes.contains(&Axis::Shield));
    }
    let control = p.profile(StrategicProfile::Control);
    let cc = all_contributions(control)
        .into_iter()
        .find(|c| c.key.axis == Axis::EnemyCcResDown)
        .unwrap();
    assert_eq!(cc.value, 30.0);
    assert_eq!(cc.key.availability, AvailabilityLevel::Formation);
    assert!(!cc.atoms()[0].recipients.selector.natures.is_empty());
    // DoT +30 to Vanguards is kept with its qualifier and its DoT channel.
    let dot = all_contributions(p.profile(StrategicProfile::Damage))
        .into_iter()
        .find(|c| c.key.axis == Axis::Dot)
        .unwrap();
    assert_eq!(dot.value, 30.0);
    assert_eq!(
        dot.atoms()[0].channels.unwrap().on(DamageChannel::Dot),
        ChannelEvidence::Applies
    );
}

#[test]
fn control_v1_scores_only_enablement_and_leaves_utilities_out() {
    let c = catalogue();
    let request = ProfileRequest {
        tier: Tier::Potential,
        ..Default::default()
    };
    let mut cc_applications = 0;
    for p in c.index.profiles(&request) {
        let control = p.profile(StrategicProfile::Control);
        for axis in &control.axes {
            assert!(
                matches!(axis.axis, Axis::CcRate | Axis::EnemyCcResDown),
                "{:?}",
                axis.axis
            );
        }
        cc_applications += control
            .capabilities
            .iter()
            .filter(|a| a.axis == Axis::CcApplication)
            .count();
        for profile in &p.profiles {
            for atom in profile
                .capabilities
                .iter()
                .chain(&profile.categorical_counters)
            {
                if let Signal::Status { status_id, .. } = &atom.signal {
                    assert!(
                        ![
                            "status:painful_will",
                            "status:heal_forbid",
                            "status:fury_forbid"
                        ]
                        .contains(&status_id.as_str()),
                        "{status_id} in {:?}",
                        profile.profile
                    );
                }
            }
        }
    }
    // Structured CC application exists (Ninja skill, Amegakure Freeze) and stays a capability.
    assert!(cc_applications >= 1);
    // Prevention statuses are utilities.
    let utilities: BTreeSet<String> = c
        .index
        .profiles(&request)
        .iter()
        .flat_map(|p| p.utilities.iter())
        .filter_map(|a| match &a.signal {
            Signal::Status { status_id, .. } if a.axis == Axis::NegativeUtility => {
                Some(status_id.clone())
            }
            _ => None,
        })
        .collect();
    assert!(utilities.contains("status:painful_will"));
    assert!(utilities.contains("status:heal_forbid"));
}

#[test]
fn text_is_reported_never_turned_into_effects() {
    let c = catalogue();
    let text_only_skills: usize = c
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(n) => Some(n),
            _ => None,
        })
        .flat_map(|n| n.normal_attack.iter().map(|a| a.as_ref()).chain(&n.skills))
        .filter(|s| s.effects.is_empty())
        .count();
    let reported: usize = c
        .index
        .entities()
        .iter()
        .flat_map(|e| &e.not_evaluated)
        .filter(|n| n.reason == NotEvaluatedReason::SkillTextOnly)
        .count();
    assert_eq!(reported, text_only_skills);
    for entity in c.index.entities() {
        for n in &entity.not_evaluated {
            assert_eq!(n.availability, AvailabilityLevel::TextOnly);
        }
        for atom in &entity.atoms {
            assert_ne!(atom.availability.level, AvailabilityLevel::TextOnly);
        }
    }
    // Pending gear mechanics are visible as editorial notes.
    assert!(
        c.index
            .entities()
            .iter()
            .filter(|e| e.entity.kind != EntityKind::Ninja)
            .flat_map(|e| &e.not_evaluated)
            .any(|n| n.reason == NotEvaluatedReason::EditorialNote)
    );
}

#[test]
fn awakening_replacement_and_removal_come_from_resolve_ninja() {
    // Shodai Hokage AW3 removes AW2's group; Natsu AW2 replaces AW1's.
    let shodai = at("Shodai Hokage", "AW3");
    assert!(shodai.atoms.iter().all(|a| !matches!(
        &a.unit,
        SignalUnit::Ninja { ability: NinjaAbility::TalentAwakening { group_id, .. } }
            if group_id.0 == "group:shodai_aw2"
    )));
    let natsu = at("Natsu Dragneel", "AW2");
    for atom in &natsu.atoms {
        if let SignalUnit::Ninja {
            ability: NinjaAbility::TalentAwakening { stage, group_id },
        } = &atom.unit
            && group_id.0 == "group:natsu_talent_awakening"
        {
            assert_eq!(stage.0, "AW2");
        }
    }
    // Every atom of every stage comes from an effect `resolve_ninja` keeps for that stage.
    for c in &catalogue().contents {
        let Content::NinjaDefinition(n) = c else {
            continue;
        };
        for stage in ninja_stages(n).unwrap() {
            let resolved = engine::resolve_ninja(n, &stage).unwrap();
            let mut ids: BTreeSet<&EffectId> = resolved.effects.iter().map(|e| &e.id).collect();
            ids.extend(
                resolved
                    .normal_attack
                    .iter()
                    .flat_map(|a| &a.effects)
                    .chain(resolved.skills.iter().flat_map(|s| &s.effects))
                    .map(|e| &e.id),
            );
            let s = ninja_signals(n, &stage, &catalogue().stats).unwrap();
            assert!(
                s.atoms
                    .iter()
                    .all(|a| ids.contains(&a.provenance.effect_id)),
                "{} {}",
                n.name,
                stage.0
            );
        }
    }
}

#[test]
fn equipment_units_are_cumulative_and_accessory_pairs_are_separate() {
    let c = catalogue();
    for entity in c.index.entities() {
        match entity.entity.kind {
            EntityKind::Equipment => {
                let effects = |pieces: usize| -> BTreeSet<EffectId> {
                    entity
                        .atoms
                        .iter()
                        .filter(|a| a.unit.class() == UnitClass::EquipmentSet { pieces })
                        .map(|a| a.provenance.effect_id.clone())
                        .collect()
                };
                assert!(effects(2).is_subset(&effects(4)), "{}", entity.entity.name);
                assert!(effects(4).is_subset(&effects(6)), "{}", entity.entity.name);
            }
            EntityKind::Accessory => {
                for atom in &entity.atoms {
                    if let SignalUnit::AccessoryPair { family, slots, .. } = &atom.unit {
                        assert!(ACCESSORY_PAIRS.contains(&(*family, *slots)));
                    }
                }
            }
            EntityKind::Ninja => {}
        }
    }
    // Equipment Pain: Defense with 6 pieces is the 2 + 4 + 6 bonuses, cumulative.
    let pain = c
        .index
        .entities()
        .iter()
        .find(|e| e.entity.kind == EntityKind::Equipment && e.entity.name == "Pain")
        .unwrap();
    let p = c.index.evaluate(pain, &ProfileRequest::default());
    let def6 = p
        .profile(StrategicProfile::Tanking)
        .axes
        .iter()
        .find(|a| a.axis == Axis::Def)
        .unwrap()
        .contributions
        .iter()
        .find(|c| c.key.unit == UnitClass::EquipmentSet { pieces: 6 })
        .unwrap();
    let thresholds: BTreeSet<usize> = def6
        .atoms()
        .iter()
        .map(|a| match a.unit {
            SignalUnit::EquipmentSet {
                bonus_threshold, ..
            } => bonus_threshold,
            _ => 0,
        })
        .collect();
    assert!(thresholds.len() > 1, "{thresholds:?}");
    assert_eq!(
        def6.value,
        def6.atoms()
            .iter()
            .map(|a| a.magnitude.unwrap())
            .sum::<f64>()
    );
    // Gear is benchmarked against gear of the same unit only.
    assert_eq!(def6.key.kind, EntityKind::Equipment);
}

fn carrier_total<'a>(p: &'a EntityProfile, stat: &str) -> &'a CarrierTotal {
    p.carrier
        .totals
        .iter()
        .find(|t| t.stat_id.0 == stat)
        .unwrap_or_else(|| panic!("{stat}"))
}

#[test]
fn hashirama_madara_receives_defense_115_with_its_breakdown() {
    let p = profile("Hashirama-Madara", Tier::Base);
    assert_eq!(p.carrier.context, "NINJA_TALENT");
    for stat in ["stat:physical_defense", "stat:strategy_defense"] {
        let def = carrier_total(&p, stat);
        assert_eq!(def.guaranteed, 115.0, "{stat}");
        assert_eq!(def.best, 115.0);
        assert!(def.best_natures.is_empty());
        assert_eq!(def.axis, Axis::Def);
        let mut parts: Vec<(f64, ScopeClass)> =
            def.parts.iter().map(|p| (p.value, p.scope.class)).collect();
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(
            parts,
            vec![(35.0, ScopeClass::Team), (80.0, ScopeClass::SelfOnly)]
        );
        // Each part keeps its own population and band.
        let own = def.parts.iter().find(|p| p.value == 80.0).unwrap();
        let contribution = own.contribution.as_ref().unwrap();
        assert!(contribution.population.contains("· SELF ·"));
        assert!(contribution.band >= Band::High);
    }
    // The populations are untouched: Defense to self stays 80 (never 115).
    let tanking = p.profile(StrategicProfile::Tanking);
    let own = tanking
        .axes
        .iter()
        .flat_map(|a| &a.contributions)
        .find(|c| c.key.axis == Axis::Def && c.key.scope.class == ScopeClass::SelfOnly)
        .unwrap();
    assert_eq!(own.value, 80.0);
    let mut def_values: Vec<f64> = catalogue()
        .index
        .populations()
        .filter(|pop| pop.key.axis == Axis::Def)
        .flat_map(|pop| &pop.members)
        .filter(|(id, _)| id == &p.entity.id)
        .map(|(_, v)| *v)
        .collect();
    def_values.sort_by(f64::total_cmp);
    assert_eq!(def_values, vec![35.0, 80.0]);
    // Avoid Injury: 70 to itself; +40 more only with a Water, Fire or Earth build.
    let air = carrier_total(&p, "stat:avoid_injury");
    assert_eq!(air.guaranteed, 70.0);
    assert_eq!(air.best, 110.0);
    let mut natures = air.best_natures.clone();
    natures.sort();
    assert_eq!(natures, vec![Nature::Fire, Nature::Water, Nature::Earth]);
    assert_eq!(air.with_nature(Nature::Wind), 70.0);
    // The Guaranteed tier leaves formation-qualified parts out.
    let guaranteed = profile("Hashirama-Madara", Tier::Guaranteed);
    let air = carrier_total(&guaranteed, "stat:avoid_injury");
    assert_eq!((air.guaranteed, air.best), (70.0, 70.0));
}

#[test]
fn carrier_totals_equal_the_engine_static_ledger_for_every_ninja_and_nature() {
    use engine::{EvaluationContext, NinjaSource, evaluate_static, ninja_build::ninja_actor};
    use std::collections::BTreeMap;
    let c = catalogue();
    let mut compared = 0;
    for content in &c.contents {
        let Content::NinjaDefinition(n) = content else {
            continue;
        };
        let p = c.index.profile(&n.id, &ProfileRequest::default()).unwrap();
        let stage = p.stage.clone();
        let resolved = engine::resolve_ninja(n, &stage).unwrap();
        // Enemy-targeted effects only reach the Ninja as a defensive equivalence (engine::defensive),
        // which is the Anti-Control axis "Enemy CC Rate reduction", not something it receives.
        let enemy_effects: BTreeSet<&EffectId> = resolved
            .effects
            .iter()
            .filter(|e| e.target.side == Side::Enemy)
            .map(|e| &e.id)
            .collect();
        for nature in Nature::ALL {
            let actor = ninja_actor(
                n,
                &ProfileNinja {
                    character_id: n.id.clone(),
                    nature: *nature,
                    awakening_stage: stage.clone(),
                    opponent: None,
                },
            );
            let out = evaluate_static(&EvaluationContext {
                actors: std::slice::from_ref(&actor),
                ninjas: &[NinjaSource {
                    definition: n,
                    actor_id: &actor.actor_id,
                    stage: &stage,
                }],
                equipment: &[],
                accessories: &[],
                stats: &c.stats,
            })
            .unwrap();
            let mut engine_totals: BTreeMap<(String, Operation), f64> = BTreeMap::new();
            for e in out.ledger.iter().filter(|e| {
                e.actor_id == actor.actor_id
                    && !e
                        .source_effect_id
                        .as_ref()
                        .is_some_and(|id| enemy_effects.contains(id))
            }) {
                *engine_totals
                    .entry((e.stat_id.0.clone(), e.operation))
                    .or_default() += e.value;
            }
            let mut ours: BTreeMap<(String, Operation), f64> = BTreeMap::new();
            for t in &p.carrier.totals {
                *ours.entry((t.stat_id.0.clone(), t.operation)).or_default() +=
                    t.with_nature(*nature);
            }
            engine_totals.retain(|_, v| v.abs() > 1e-9);
            ours.retain(|_, v| v.abs() > 1e-9);
            assert_eq!(ours, engine_totals, "{} {:?}", n.name, nature);
            compared += 1;
        }
    }
    assert_eq!(compared, 81 * Nature::ALL.len());
}

#[test]
fn carrier_totals_never_add_signals_that_do_not_coexist() {
    // Orochimaru (Akatsuki): +50 Avoid Injury to the lowest-HP ally is never added to itself.
    let base = profile("Orochimaru (Akatsuki)", Tier::Base);
    let air = carrier_total(&base, "stat:avoid_injury");
    assert_eq!((air.guaranteed, air.best), (75.0, 75.0));
    assert!(
        air.parts
            .iter()
            .all(|p| p.availability != AvailabilityLevel::Conditional)
    );
    let potential = profile("Orochimaru (Akatsuki)", Tier::Potential);
    assert_eq!(carrier_total(&potential, "stat:avoid_injury").best, 75.0);
    assert!(potential.carrier.not_added.iter().any(|n| {
        n.reason == NotAddedReason::NotSimultaneous
            && n.atom.recipients.scope.class == ScopeClass::AllySelected
    }));
    // Gear: the largest Equipment unit only (2 and 4 pieces are subsets); Accessory pairs and the
    // 8-piece bonus together.
    let c = catalogue();
    for entity in c.index.entities() {
        let p = c.index.evaluate(entity, &ProfileRequest::default());
        for total in &p.carrier.totals {
            let sum: f64 = total.parts.iter().map(|p| p.value).sum();
            assert!((sum - total.guaranteed).abs() < 1e-9 || !total.best_natures.is_empty());
            for part in &total.parts {
                match entity.entity.kind {
                    EntityKind::Equipment => {
                        assert_eq!(
                            p.carrier.context, "EQUIPMENT_SET_6",
                            "{}",
                            entity.entity.name
                        );
                        assert_eq!(
                            part.atom.unit.class(),
                            UnitClass::EquipmentSet { pieces: 6 }
                        );
                    }
                    EntityKind::Accessory => {
                        assert_eq!(p.carrier.context, "ACCESSORY_8_PIECES");
                        assert!(matches!(
                            part.atom.unit.class(),
                            UnitClass::AccessoryPair | UnitClass::AccessoryFullSet
                        ));
                    }
                    EntityKind::Ninja => {
                        assert_eq!(part.atom.unit.class(), UnitClass::NinjaTalent)
                    }
                }
                assert!(matches!(
                    part.availability,
                    AvailabilityLevel::Static | AvailabilityLevel::Formation
                ));
            }
        }
    }
    // An Accessory stat recorded in a pair and in the 8-piece bonus is received as their sum.
    let summed = c
        .index
        .entities()
        .iter()
        .filter(|e| e.entity.kind == EntityKind::Accessory)
        .flat_map(|e| {
            c.index
                .evaluate(e, &ProfileRequest::default())
                .carrier
                .totals
        })
        .find(|t| {
            t.parts
                .iter()
                .any(|p| p.atom.unit.class() == UnitClass::AccessoryPair)
                && t.parts
                    .iter()
                    .any(|p| p.atom.unit.class() == UnitClass::AccessoryFullSet)
        })
        .expect("some Accessory set repeats a stat in a pair and the full set");
    assert_eq!(
        summed.guaranteed,
        summed.parts.iter().map(|p| p.value).sum::<f64>()
    );
}

#[test]
fn scope_classes_agree_with_the_static_filter_on_plain_targets() {
    use engine::ninja_filter::static_target_scopes;
    for entity in catalogue().index.entities() {
        for atom in &entity.atoms {
            let selector = &atom.recipients.selector;
            let scope = &atom.recipients.scope;
            let plain = matches!(
                scope.class,
                ScopeClass::SelfOnly | ScopeClass::Team | ScopeClass::EnemyTeam
            ) && scope.qualifiers.is_empty();
            let filter = static_target_scopes(selector).filter(|scopes| {
                scopes
                    .iter()
                    .all(|s| s.nature.is_none() && s.gender.is_none() && s.opponent.is_none())
            });
            assert_eq!(
                plain,
                filter.is_some(),
                "{} {:?}",
                entity.entity.name,
                selector
            );
        }
    }
}

#[test]
fn the_query_filter_and_the_hybrid_label_are_different_thresholds() {
    assert_eq!(DEFAULT_QUERY_MIN_BAND, Band::Moderate);
    assert_eq!(DEFAULT_HYBRID_MIN_BAND, Band::High);
    let query = ProfileQuery::new([StrategicProfile::Tanking, StrategicProfile::Damage]);
    assert_eq!(query.min_band, Band::Moderate);
    let parsed: ProfileQuery =
        serde_json::from_value(serde_json::json!({"profiles": ["TANKING", "DAMAGE"]})).unwrap();
    assert_eq!(parsed.min_band, Band::Moderate);
    assert_eq!(StrategicConfig::default().hybrid_min_band, Band::High);
    // An entity can match the default AND query without being a hybrid: Moderate + Moderate.
    let fuu = profile("7-tail Fuu", Tier::Base);
    let bands = (
        fuu.band(StrategicProfile::Tanking),
        fuu.band(StrategicProfile::Damage),
    );
    if bands.0 >= Band::Moderate && bands.0 < Band::High && bands.1 >= Band::Moderate {
        assert!(match_profile(&fuu, &query).unwrap().is_some());
        assert!(fuu.hybrid.is_none());
    }
    let matches = catalogue().index.query(&query).unwrap();
    let hybrids = catalogue()
        .index
        .profiles(&ProfileRequest::default())
        .into_iter()
        .filter(|p| {
            p.hybrid.as_ref().is_some_and(|h| {
                h.profiles.contains(&StrategicProfile::Tanking)
                    && h.profiles.contains(&StrategicProfile::Damage)
            })
        })
        .count();
    assert!(
        matches.len() > hybrids,
        "Moderate AND matches more than High+ hybrids"
    );
}

#[test]
fn multi_profile_queries_on_the_catalogue() {
    let c = catalogue();
    let query = ProfileQuery::new([StrategicProfile::Tanking, StrategicProfile::AntiControl]);
    let moderate = c.index.query(&query).unwrap();
    assert!(!moderate.is_empty());
    for m in &moderate {
        assert_eq!(m.bands.len(), 2);
        assert!(m.bands.iter().all(|b| b.band >= Band::Moderate));
        assert_eq!(m.bottleneck, m.bands.iter().map(|b| b.band).min().unwrap());
    }
    for pair in moderate.windows(2) {
        let key = |m: &QueryMatch| (m.bottleneck, m.band_sum, m.peak);
        assert!(key(&pair[0]) >= key(&pair[1]));
    }
    let high = c
        .index
        .query(&query.clone().with_min_band(Band::High))
        .unwrap();
    let moderate_ids: BTreeSet<_> = moderate.iter().map(|m| &m.entity.id).collect();
    assert!(high.iter().all(|m| moderate_ids.contains(&m.entity.id)));
    assert!(high.len() < moderate.len());
    let ninjas = c
        .index
        .query(&ProfileQuery {
            kinds: vec![EntityKind::Ninja],
            ..query
        })
        .unwrap();
    assert!(ninjas.iter().all(|m| m.entity.kind == EntityKind::Ninja));
    assert!(!ninjas.is_empty());
}
