//! Manual Accessory evaluation. Pair and 8-piece bonuses resolve their stage with the same
//! progression rule as Equipment (bounded by the lowest required piece); pairs need both
//! required slots from one set, the 8-piece needs all eight from one set.
use super::equipment_build::{
    BuildContribution, BuildSource, BuildSummary, GrantedEffect, equipment_stage_rank,
    grant_effects, progression_order, summarize, unbound_wearer,
};
use super::*;

/// Recorded stages of one accessory set. `ordered` is false when the set has a single stage
/// outside the BASE/Rn family (e.g. `UNSPECIFIED`): it then matches by exact stage only and is
/// never placed in a ranking.
#[derive(Debug, Clone, Serialize)]
pub struct AccessoryProgression {
    pub stages: Vec<Stage>,
    pub ordered: bool,
}
impl AccessoryProgression {
    /// The explicit progression order handed to threshold resolution; empty for unordered sets.
    pub fn order(&self) -> &[Stage] {
        if self.ordered { &self.stages } else { &[] }
    }
}
pub fn accessory_progression(d: &AccessorySetDefinition) -> Result<AccessoryProgression> {
    let mut stages = vec![d.progression_stage_of_source.clone()];
    stages.extend(d.variants.iter().map(|v| v.stage.clone()));
    if stages.iter().all(|s| equipment_stage_rank(s).is_ok()) {
        return Ok(AccessoryProgression {
            stages: progression_order(stages)?,
            ordered: true,
        });
    }
    if stages.len() == 1 {
        return Ok(AccessoryProgression {
            stages,
            ordered: false,
        });
    }
    Err(invalid(format!(
        "Progression of accessory set {} has no known order",
        d.id
    )))
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BonusState {
    Active,
    MissingPieces { missing: Vec<AccessorySlot> },
    DifferentSets { sets: Vec<ContentId> },
    NoBonusRecorded,
}
#[derive(Debug, Clone, Serialize)]
pub struct StatusPiece {
    pub slot: AccessorySlot,
    pub set_id: ContentId,
    pub stage: Stage,
}
#[derive(Debug, Clone, Serialize)]
pub struct PairStatus {
    pub category: AttributeFamily,
    pub slots: [AccessorySlot; 2],
    pub pieces: Vec<StatusPiece>,
    #[serde(flatten)]
    pub state: BonusState,
    /// Set and effective stage of the chosen bonus; present only when active.
    pub set_id: Option<ContentId>,
    pub stage: Option<Stage>,
    pub bonus: Option<PairBonus>,
}
#[derive(Debug, Clone, Serialize)]
pub struct FullSetStatus {
    pub equipped: usize,
    #[serde(flatten)]
    pub state: BonusState,
    pub set_id: Option<ContentId>,
    pub stage: Option<Stage>,
    pub bonus: Option<SetBonus>,
}
#[derive(Debug, Clone, Serialize)]
pub struct AccessoryBuildResult {
    pub loadout: ManualAccessoryLoadout,
    pub pairs: Vec<PairStatus>,
    pub full_set: FullSetStatus,
    pub summary: Vec<BuildSummary>,
    pub ledger: Vec<BuildContribution>,
    pub conditional_effects: Vec<GrantedEffect>,
    pub evaluation: EvaluationResult,
}

pub fn evaluate_accessory_build(
    loadout: &ManualAccessoryLoadout,
    definitions: &[&AccessorySetDefinition],
    stats: &StatCatalogue,
) -> Result<AccessoryBuildResult> {
    let owner = unbound_wearer("accessory");
    let mut out = EvaluationResult::default();
    let mut ledger = vec![];
    let mut conditional_effects = vec![];
    let find = |id: &ContentId| {
        definitions
            .iter()
            .copied()
            .find(|d| d.id == *id)
            .ok_or_else(|| invalid(format!("Unknown accessory set {id}")))
    };
    let mut selected: BTreeMap<AccessorySlot, (ContentId, Stage)> = BTreeMap::new();
    for (slot, selection) in loadout.slots() {
        let Some(s) = selection else {
            continue;
        };
        let d = find(&s.set_id)?;
        let p = d
            .pieces
            .iter()
            .find(|p| p.id == s.piece_id)
            .ok_or_else(|| invalid(format!("Unknown piece {} in {}", s.piece_id, s.set_id)))?;
        if p.slot != slot {
            return Err(invalid("Accessory piece does not match selected slot"));
        }
        if !accessory_progression(d)?.stages.contains(&s.stage) {
            return Err(invalid("Accessory variant is unavailable"));
        }
        let values = d
            .piece_stats_at(&p.id, &s.stage)
            .ok_or_else(|| invalid("Piece stats unavailable"))?;
        let start = out.ledger.len();
        piece_stats(&d.id, &owner, &p.id, values, &mut out);
        let source = BuildSource {
            set_id: d.id.clone(),
            stage: s.stage.clone(),
            piece_id: Some(p.id.clone()),
            threshold: None,
            pair: None,
        };
        ledger.extend(
            out.ledger[start..]
                .iter()
                .cloned()
                .map(|entry| BuildContribution {
                    source: source.clone(),
                    entry,
                }),
        );
        selected.insert(slot, (d.id.clone(), s.stage.clone()));
    }
    // Pair bonuses of every involved set must use canonical slot pairs, otherwise their effects
    // would be silently unreachable.
    for id in selected.values().map(|(id, _)| id).collect::<BTreeSet<_>>() {
        let d = find(id)?;
        for bonus in d
            .pair_bonuses
            .iter()
            .chain(d.variants.iter().flat_map(|v| &v.pair_bonuses))
        {
            let mut key = bonus.required_slots;
            key.sort();
            if !ACCESSORY_PAIRS.iter().any(|(_, slots)| *slots == key) {
                return Err(invalid(format!(
                    "Pair bonus of {id} does not use a canonical accessory pair"
                )));
            }
        }
    }

    let mut pairs = vec![];
    for (category, slots) in ACCESSORY_PAIRS {
        let pieces: Vec<_> = slots
            .iter()
            .filter_map(|slot| {
                selected.get(slot).map(|(set_id, stage)| StatusPiece {
                    slot: *slot,
                    set_id: set_id.clone(),
                    stage: stage.clone(),
                })
            })
            .collect();
        let mut status = PairStatus {
            category,
            slots,
            state: BonusState::NoBonusRecorded,
            set_id: None,
            stage: None,
            bonus: None,
            pieces,
        };
        let missing: Vec<_> = slots
            .iter()
            .copied()
            .filter(|s| !selected.contains_key(s))
            .collect();
        if !missing.is_empty() {
            status.state = BonusState::MissingPieces { missing };
        } else if status.pieces[0].set_id != status.pieces[1].set_id {
            status.state = BonusState::DifferentSets {
                sets: status.pieces.iter().map(|p| p.set_id.clone()).collect(),
            };
        } else {
            let d = find(&status.pieces[0].set_id)?;
            let progression = accessory_progression(d)?;
            let stages: Vec<_> = status.pieces.iter().map(|p| p.stage.clone()).collect();
            let chosen = choose_pair_bonus(
                d.pair_bonuses
                    .iter()
                    .chain(d.variants.iter().flat_map(|v| &v.pair_bonuses)),
                slots,
                &stages,
                progression.order(),
            )?;
            if let Some(bonus) = chosen {
                grant_effects(
                    &d.id,
                    &owner,
                    &bonus.effects,
                    &BuildSource {
                        set_id: d.id.clone(),
                        stage: bonus.stage.clone(),
                        piece_id: None,
                        threshold: Some(2),
                        pair: Some(category),
                    },
                    &mut out,
                    &mut ledger,
                    &mut conditional_effects,
                );
                status.state = BonusState::Active;
                status.set_id = Some(d.id.clone());
                status.stage = Some(bonus.stage.clone());
                status.bonus = Some(bonus.clone());
            }
        }
        pairs.push(status);
    }

    let equipped = selected.len();
    let mut full_set = FullSetStatus {
        equipped,
        state: BonusState::NoBonusRecorded,
        set_id: None,
        stage: None,
        bonus: None,
    };
    let sets: Vec<_> = selected
        .values()
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if equipped < ACCESSORY_FULL_SET_PIECES {
        full_set.state = BonusState::MissingPieces {
            missing: ACCESSORY_PAIRS
                .iter()
                .flat_map(|(_, slots)| slots)
                .copied()
                .filter(|s| !selected.contains_key(s))
                .collect(),
        };
    } else if sets.len() > 1 {
        full_set.state = BonusState::DifferentSets { sets };
    } else {
        let d = find(&sets[0])?;
        let progression = accessory_progression(d)?;
        let stages: Vec<_> = selected.values().map(|(_, s)| s.clone()).collect();
        let chosen = choose_bonus(
            d.full_set_bonus
                .iter()
                .chain(d.variants.iter().filter_map(|v| v.full_set_bonus.as_ref())),
            &stages,
            progression.order(),
        )?;
        if chosen
            .iter()
            .any(|b| b.required_pieces != ACCESSORY_FULL_SET_PIECES)
        {
            return Err(invalid("Unsupported accessory threshold"));
        }
        if let Some(bonus) = chosen.into_iter().next() {
            grant_effects(
                &d.id,
                &owner,
                &bonus.effects,
                &BuildSource {
                    set_id: d.id.clone(),
                    stage: bonus.stage.clone(),
                    piece_id: None,
                    threshold: Some(bonus.required_pieces),
                    pair: None,
                },
                &mut out,
                &mut ledger,
                &mut conditional_effects,
            );
            full_set.state = BonusState::Active;
            full_set.set_id = Some(d.id.clone());
            full_set.stage = Some(bonus.stage.clone());
            full_set.bonus = Some(bonus.clone());
        }
    }
    finish(&mut out, stats)?;
    Ok(AccessoryBuildResult {
        loadout: loadout.clone(),
        pairs,
        full_set,
        summary: summarize(&ledger),
        ledger,
        conditional_effects,
        evaluation: out,
    })
}
