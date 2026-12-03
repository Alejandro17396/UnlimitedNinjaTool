//! Opt-in measurements of the productive Formation endpoint on the real catalogue (the intake
//! package: 81 Ninjas, 55 Equipment sets, 49 Accessory sets). Wall times are data, never CI
//! assertions: run with `cargo test -p application --release --test formation_measurements --
//! --ignored --nocapture`.
use application::{
    catalogue::*,
    formation::{self, MemberSource},
    ninja_build,
};
use domain::*;
use std::{path::Path, time::Instant};

fn production() -> CatalogueSnapshot {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    load_catalogue(&root, &root.join("catalogue.json"))
        .unwrap()
        .snapshot()
        .clone()
}
fn ninjas(snapshot: &CatalogueSnapshot) -> Vec<&NinjaDefinition> {
    snapshot
        .contents
        .iter()
        .filter_map(|c| match c {
            Content::NinjaDefinition(n) => Some(n),
            _ => None,
        })
        .collect()
}
/// A complete Equipment loadout of the first set with six slots that has a weapon this Ninja can
/// wield, and a complete Accessory loadout of the first set with eight pieces.
fn gear(
    snapshot: &CatalogueSnapshot,
    ninja: &NinjaDefinition,
    skip: usize,
) -> (ManualEquipmentLoadout, ManualAccessoryLoadout) {
    let mut equipment = serde_json::Map::new();
    let mut found = 0;
    'sets: for c in &snapshot.contents {
        let Content::EquipmentSetDefinition(d) = c else {
            continue;
        };
        let mut picked = serde_json::Map::new();
        for slot in EquipmentSlot::ALL {
            let piece = d.pieces.iter().find(|p| {
                p.slot == *slot
                    && p.weapon_kind.is_none_or(|k| {
                        engine::weapon_compatibility(ninja.combat_type, k)
                            == engine::WeaponCompatibility::Compatible
                    })
            });
            let Some(piece) = piece else { continue 'sets };
            picked.insert(
                serde_json::to_value(slot)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_lowercase(),
                serde_json::json!({"set_id": d.id, "piece_id": piece.id,
                    "stage": d.progression_stage_of_source}),
            );
        }
        if found == skip {
            equipment = picked;
            break;
        }
        found += 1;
    }
    let mut accessories = serde_json::Map::new();
    found = 0;
    for c in &snapshot.contents {
        let Content::AccessorySetDefinition(d) = c else {
            continue;
        };
        let mut picked = serde_json::Map::new();
        for slot in AccessorySlot::ALL {
            if let Some(piece) = d.pieces.iter().find(|p| p.slot == *slot) {
                picked.insert(
                    serde_json::to_value(slot)
                        .unwrap()
                        .as_str()
                        .unwrap()
                        .to_lowercase(),
                    serde_json::json!({"set_id": d.id, "piece_id": piece.id,
                        "stage": d.progression_stage_of_source}),
                );
            }
        }
        if picked.len() == AccessorySlot::ALL.len() {
            if found == skip {
                accessories = picked;
                break;
            }
            found += 1;
        }
    }
    (
        serde_json::from_value(equipment.into()).unwrap(),
        serde_json::from_value(accessories.into()).unwrap(),
    )
}
fn median(mut times: Vec<f64>) -> f64 {
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    times[times.len() / 2]
}
fn measure(label: &str, runs: usize, mut work: impl FnMut()) {
    work();
    let times: Vec<f64> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed().as_secs_f64() * 1_000.0
        })
        .collect();
    println!(
        "{label:<58} median {:>8.3} ms  max {:>8.3} ms",
        median(times.clone()),
        times.iter().cloned().fold(0.0, f64::max)
    );
}

#[test]
#[ignore = "measurement on the real catalogue"]
fn measure_the_formation_endpoint() {
    let start = Instant::now();
    let snapshot = production();
    println!(
        "catalogue snapshot read: {:.1} ms",
        start.elapsed().as_secs_f64() * 1_000.0
    );
    let all = ninjas(&snapshot);
    let pick = |role: NinjaRole, n: usize| -> Vec<&NinjaDefinition> {
        all.iter()
            .copied()
            .filter(|d| d.role == role)
            .take(n)
            .collect()
    };
    let team: Vec<&NinjaDefinition> = [
        pick(NinjaRole::Support, 2),
        pick(NinjaRole::Assaulter, 1),
        pick(NinjaRole::Vanguard, 1),
    ]
    .concat();
    assert_eq!(team.len(), 4);
    let mut formation = ManualFormation::default();
    for (i, n) in team.iter().enumerate() {
        let (equipment, accessories) = gear(&snapshot, n, i);
        let build = ManualNinjaBuild {
            pvp: None,
            profile: ProfileNinja {
                opponent: None,
                character_id: n.id.clone(),
                nature: Nature::Fire,
                awakening_stage: Stage::default(),
            },
            equipment,
            accessories,
        };
        formation = formation::add_member(&snapshot, &formation, &MemberSource::Build { build })
            .unwrap()
            .formation
            .expect("the team fits");
    }
    println!(
        "team: {}",
        team.iter()
            .map(|n| n.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let evaluation = formation::evaluate(&snapshot, &formation).unwrap();
    let payload = serde_json::to_vec(&evaluation).unwrap();
    println!(
        "ledger rows per member: {:?}; payload {} KiB",
        evaluation
            .members
            .iter()
            .map(|m| m.ledger.len())
            .collect::<Vec<_>>(),
        payload.len() / 1024
    );

    let value = serde_json::to_value(&evaluation).unwrap();
    for field in ["status", "issues", "members", "pending", "warnings"] {
        println!(
            "  payload field {field}: {} KiB",
            serde_json::to_vec(&value[field]).unwrap().len() / 1024
        );
    }
    if let Some(first) = value["members"].as_array().and_then(|m| m.first()) {
        for (k, v) in first.as_object().unwrap() {
            println!(
                "    member field {k}: {} KiB",
                serde_json::to_vec(v).unwrap().len() / 1024
            );
        }
    }
    println!("--- productive endpoint (one shared snapshot, engine + read model)");
    measure("evaluate: complete Formation of four", 30, || {
        formation::evaluate(&snapshot, &formation).unwrap();
    });
    measure("evaluate + serialize (what crosses the IPC)", 30, || {
        serde_json::to_vec(&formation::evaluate(&snapshot, &formation).unwrap()).unwrap();
    });
    let mut changed = formation.clone();
    measure("after a Nature change", 30, || {
        let m = changed.members.iter_mut().flatten().next().unwrap();
        m.build.profile.nature = if m.build.profile.nature == Nature::Fire {
            Nature::Water
        } else {
            Nature::Fire
        };
        formation::evaluate(&snapshot, &changed).unwrap();
    });
    measure("after an Awakening change", 30, || {
        let m = changed.members.iter_mut().flatten().next().unwrap();
        let stages = engine::available_awakening_stages(
            all.iter()
                .find(|n| n.id == m.build.profile.character_id)
                .unwrap(),
        )
        .unwrap();
        let next = stages
            .iter()
            .position(|s| *s == m.build.profile.awakening_stage)
            .map_or(0, |i| (i + 1) % stages.len());
        m.build.profile.awakening_stage = stages[next].clone();
        formation::evaluate(&snapshot, &changed).unwrap();
    });
    measure(
        "after a gear change (Equipment cleared / restored)",
        30,
        || {
            let had = changed
                .members
                .iter_mut()
                .flatten()
                .nth(1)
                .unwrap()
                .build
                .equipment
                .armor
                .take();
            formation::evaluate(&snapshot, &changed).unwrap();
            changed
                .members
                .iter_mut()
                .flatten()
                .nth(1)
                .unwrap()
                .build
                .equipment
                .armor = had;
        },
    );
    let removed =
        formation::remove_member(&formation, formation.members[3].as_ref().unwrap().member_id)
            .unwrap()
            .formation
            .unwrap();
    measure("remove + evaluate the remaining three", 30, || {
        let r =
            formation::remove_member(&formation, formation.members[3].as_ref().unwrap().member_id)
                .unwrap()
                .formation
                .unwrap();
        formation::evaluate(&snapshot, &r).unwrap();
    });
    let leaving = formation.members[3].as_ref().unwrap().build.clone();
    measure("add (validation) + evaluate the four again", 30, || {
        let a = formation::add_member(
            &snapshot,
            &removed,
            &MemberSource::Build {
                build: leaving.clone(),
            },
        )
        .unwrap()
        .formation
        .unwrap();
        formation::evaluate(&snapshot, &a).unwrap();
    });
    measure(
        "composition check alone (add a fifth, rejected)",
        30,
        || {
            formation::add_member(
                &snapshot,
                &formation,
                &MemberSource::Catalogue {
                    character_id: all[0].id.clone(),
                },
            )
            .unwrap();
        },
    );

    println!("--- the alternative the design rejected: four independent Ninja Build calls");
    let mut repository = InMemoryCatalogue::default();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    import_catalogue(
        &mut repository,
        &load_catalogue(&root, &root.join("catalogue.json")).unwrap(),
    )
    .unwrap();
    let builds: Vec<ManualNinjaBuild> = formation
        .members
        .iter()
        .flatten()
        .map(|m| m.build.clone())
        .collect();
    measure("four evaluate_build calls (snapshot per call)", 10, || {
        for b in &builds {
            ninja_build::evaluate_build(&repository, b).unwrap();
        }
    });
}
