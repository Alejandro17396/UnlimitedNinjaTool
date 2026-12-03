use domain::*;
use engine::opening::{OpeningMember, opening_order};

#[test]
fn danzo_opening_and_rival_use_their_own_auras_and_local_member_ids() {
    let definitions: Vec<NinjaDefinition> = [
        include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1394654274012840076.json"),
        include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1481677300767658074.json"),
        include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1535242673688944792.json"),
        include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1570387175424528445.json"),
        include_str!("../../../data/intake/2026-11-13-update/package/content/ninja_source_1351925123506241647.json"),
    ].iter().map(|s| serde_json::from_str(s).unwrap()).collect();
    let members: Vec<_> = definitions
        .iter()
        .enumerate()
        .map(|(index, ninja)| FormationMember {
            member_id: FormationMemberId((index % 4 + 1) as u64),
            build: ManualNinjaBuild {
                profile: ProfileNinja {
                    character_id: ninja.id.clone(),
                    nature: Nature::None,
                    awakening_stage: Stage::default(),
                    opponent: None,
                },
                equipment: Default::default(),
                accessories: Default::default(),
                pvp: (index == 0 || index == 4)
                    .then_some(PvpStats {
                        needs_review: true,
                        speed: Some(if index == 0 { 61_393_136 } else { 500_000_000 }),
                        ..Default::default()
                    })
                    .map(Box::new),
            },
        })
        .collect();
    let inputs: Vec<_> = members
        .iter()
        .zip(&definitions)
        .enumerate()
        .map(|(index, (member, ninja))| OpeningMember {
            member,
            ninja,
            rival: index == 4,
        })
        .collect();
    let own = opening_order(&inputs[..4]).unwrap();
    assert_eq!(own[0].speed, Some(352_396_600.64));
    assert_eq!(own[0].bonuses.len(), 4);
    assert!(own[1..].iter().all(|r| r.speed.is_none()));
    let both = opening_order(&inputs).unwrap();
    assert!(both[0].rival);
    let danzo = &both[1];
    assert_eq!(danzo.speed, Some(61_393_136.0 * 521.0 / 100.0));
    assert!(
        danzo
            .bonuses
            .iter()
            .any(|b| b.rival && b.points == Some(-53.0))
    );
}
