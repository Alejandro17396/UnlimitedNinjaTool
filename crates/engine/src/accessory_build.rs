//! Manual Accessory evaluation. Pair and 8-piece bonuses resolve their stage with the same
//! progression rule as Equipment (bounded by the lowest required piece); pairs need both
//! required slots from one set, the 8-piece needs all eight from one set.
use super::equipment_build::{
    BonusOutputs, BuildContribution, BuildImmunity, BuildSource, BuildSummary, GrantedEffect,
    PreviewState, SelectionIssue, Wearer, equipment_stage_rank, grant_effects_in,
    progression_order, summarize, unbound_wearer,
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
/// Progress of the pair containing the inspected piece. `potential` is the bonus recorded at the
/// inspected piece's own stage while the pair is incomplete: a preview, never part of the ledger.
#[derive(Debug, Clone, Serialize)]
pub struct PairProgress {
    pub category: AttributeFamily,
    pub slots: [AccessorySlot; 2],
    /// Pieces equipped in the pair's two slots, whatever their set.
    pub current: usize,
    pub required: usize,
    pub state: PreviewState,
    /// Sets of the other pieces of the pair when blocked (excluding the inspected piece's set).
    pub other_sets: Vec<ContentId>,
    /// When active below the inspected piece's own stage: slots of the pieces bounding the stage.
    pub limiting_slots: Vec<AccessorySlot>,
    pub effective_stage: Option<Stage>,
    pub active: Option<PairBonus>,
    pub potential: Option<PairBonus>,
}
/// Progress of the inspected piece's set toward the 8-piece bonus; only pieces of that set count.
#[derive(Debug, Clone, Serialize)]
pub struct FullSetProgress {
    pub current: usize,
    pub required: usize,
    pub state: PreviewState,
    /// Sets of the other equipped pieces; any of them blocks this set's 8-piece bonus.
    pub other_sets: Vec<ContentId>,
    pub limiting_slots: Vec<AccessorySlot>,
    pub effective_stage: Option<Stage>,
    pub active: Option<SetBonus>,
    pub potential: Option<SetBonus>,
}
#[derive(Debug, Clone, Serialize)]
pub struct AccessoryPiecePreview {
    pub slot: AccessorySlot,
    pub set_id: ContentId,
    pub piece_id: PieceId,
    pub stage: Stage,
    pub pair: PairProgress,
    pub full_set: FullSetProgress,
}
/// The pair bonus an Accessory set grants for the stages of the two pieces in `slots` (a canonical
/// pair, sorted as `ACCESSORY_PAIRS` lists it): the highest recorded bonus stage that both pieces
/// reach, i.e. bounded by the lower-ranked piece. `None` when no recorded stage is reached
/// (`NoBonusRecorded`). The single rule of the Accessory Builder, the Ninja Build and the Accessory
/// generator; the pieces must be of this set, which the caller decides.
pub fn select_pair_bonus<'a>(
    d: &'a AccessorySetDefinition,
    slots: [AccessorySlot; 2],
    stages: &[Stage],
) -> Result<Option<&'a PairBonus>> {
    let progression = accessory_progression(d)?;
    choose_pair_bonus(
        d.pair_bonuses
            .iter()
            .chain(d.variants.iter().flat_map(|v| &v.pair_bonuses)),
        slots,
        stages,
        progression.order(),
    )
}
/// The 8-piece bonus an Accessory set grants for the stages of its eight pieces: the highest
/// recorded stage that every piece reaches. Independent of the pair stages (their recorded stages
/// may differ from the full set's). `None` when the set records no bonus the pieces reach; a
/// recorded bonus that does not need eight pieces is an error.
pub fn select_full_bonus<'a>(
    d: &'a AccessorySetDefinition,
    stages: &[Stage],
) -> Result<Option<&'a SetBonus>> {
    let progression = accessory_progression(d)?;
    let chosen = choose_bonus(
        d.full_set_bonus
            .iter()
            .chain(d.variants.iter().filter_map(|v| v.full_set_bonus.as_ref())),
        stages,
        progression.order(),
    )?;
    if chosen
        .iter()
        .any(|b| b.required_pieces != ACCESSORY_FULL_SET_PIECES)
    {
        return Err(invalid("Unsupported accessory threshold"));
    }
    Ok(chosen.into_iter().next())
}
/// Pair bonuses must name a canonical pair, otherwise their effects would be silently unreachable.
pub fn check_canonical_pair_bonuses(d: &AccessorySetDefinition) -> Result<()> {
    for bonus in d
        .pair_bonuses
        .iter()
        .chain(d.variants.iter().flat_map(|v| &v.pair_bonuses))
    {
        let mut key = bonus.required_slots;
        key.sort();
        if !ACCESSORY_PAIRS.iter().any(|(_, slots)| *slots == key) {
            return Err(invalid(format!(
                "Pair bonus of {} does not use a canonical accessory pair",
                d.id
            )));
        }
    }
    Ok(())
}
pub fn recorded_pair_bonus<'a>(
    d: &'a AccessorySetDefinition,
    key: [AccessorySlot; 2],
    stage: &Stage,
) -> Option<&'a PairBonus> {
    d.pair_bonuses
        .iter()
        .chain(d.variants.iter().flat_map(|v| &v.pair_bonuses))
        .find(|b| {
            let mut slots = b.required_slots;
            slots.sort();
            slots == key && &b.stage == stage
        })
}
pub fn recorded_full_bonus<'a>(
    d: &'a AccessorySetDefinition,
    stage: &Stage,
) -> Option<&'a SetBonus> {
    d.full_set_bonus
        .iter()
        .chain(d.variants.iter().filter_map(|v| v.full_set_bonus.as_ref()))
        .find(|b| &b.stage == stage)
}

#[derive(Debug, Clone, Serialize)]
pub struct AccessoryBuildResult {
    pub loadout: ManualAccessoryLoadout,
    pub pairs: Vec<PairStatus>,
    pub full_set: FullSetStatus,
    pub summary: Vec<BuildSummary>,
    pub ledger: Vec<BuildContribution>,
    pub conditional_effects: Vec<GrantedEffect>,
    /// Immunities granted by the active pair and full-set bonuses.
    pub immunities: Vec<BuildImmunity>,
    /// One contextual preview per equipped piece, in slot order.
    pub piece_previews: Vec<AccessoryPiecePreview>,
    pub evaluation: EvaluationResult,
}

/// Accessory counterpart of `check_equipment_selection`: exact set, piece, slot and stage or an issue.
pub fn check_accessory_selection<'a>(
    slot: AccessorySlot,
    selection: &AccessorySelection,
    definitions: &[&'a AccessorySetDefinition],
) -> std::result::Result<(&'a AccessorySetDefinition, &'a AccessoryPiece), SelectionIssue> {
    let d = definitions
        .iter()
        .copied()
        .find(|d| d.id == selection.set_id)
        .ok_or(SelectionIssue::UnknownSet)?;
    let p = d
        .pieces
        .iter()
        .find(|p| p.id == selection.piece_id)
        .ok_or(SelectionIssue::UnknownPiece)?;
    if p.slot != slot {
        return Err(SelectionIssue::SlotMismatch);
    }
    let progression = accessory_progression(d).map_err(|_| SelectionIssue::StageUnavailable)?;
    if !progression.stages.contains(&selection.stage) {
        return Err(SelectionIssue::StageUnavailable);
    }
    d.piece_stats_at(&p.id, &selection.stage)
        .ok_or(SelectionIssue::StatsUnavailable)?;
    Ok((d, p))
}

pub fn evaluate_accessory_build(
    loadout: &ManualAccessoryLoadout,
    definitions: &[&AccessorySetDefinition],
    stats: &StatCatalogue,
) -> Result<AccessoryBuildResult> {
    evaluate_accessory_build_for(loadout, definitions, stats, None)
}
/// `wearer` is the real Ninja of a Ninja Build; without one the contributions go to an internal
/// unbound recipient (the standalone builder).
pub fn evaluate_accessory_build_for(
    loadout: &ManualAccessoryLoadout,
    definitions: &[&AccessorySetDefinition],
    stats: &StatCatalogue,
    wearer: Option<&Actor>,
) -> Result<AccessoryBuildResult> {
    evaluate_accessory_build_in(loadout, definitions, stats, wearer, None)
}
/// The Accessory counterpart of `evaluate_equipment_build_in`.
pub fn evaluate_accessory_build_in(
    loadout: &ManualAccessoryLoadout,
    definitions: &[&AccessorySetDefinition],
    stats: &StatCatalogue,
    wearer: Option<&Actor>,
    formation: Option<&[Actor]>,
) -> Result<AccessoryBuildResult> {
    let owner = wearer
        .cloned()
        .unwrap_or_else(|| unbound_wearer("accessory"));
    let bound = wearer.is_some();
    let mut out = EvaluationResult::default();
    let mut ledger = vec![];
    let mut conditional_effects = vec![];
    let mut immunities = vec![];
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
        let (d, p) = check_accessory_selection(slot, s, definitions).map_err(|issue| {
            invalid(issue.evaluation_message("Accessory", &s.set_id, &s.piece_id))
        })?;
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
                    shared_scope: false,
                }),
        );
        selected.insert(slot, (d.id.clone(), s.stage.clone()));
    }
    // Pair bonuses of every involved set must use canonical slot pairs, otherwise their effects
    // would be silently unreachable.
    for id in selected.values().map(|(id, _)| id).collect::<BTreeSet<_>>() {
        check_canonical_pair_bonuses(find(id)?)?;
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
            let stages: Vec<_> = status.pieces.iter().map(|p| p.stage.clone()).collect();
            if let Some(bonus) = select_pair_bonus(d, slots, &stages)? {
                grant_effects_in(
                    &d.id,
                    Wearer {
                        actor: &owner,
                        bound,
                    },
                    formation,
                    &bonus.effects,
                    &BuildSource {
                        set_id: d.id.clone(),
                        stage: bonus.stage.clone(),
                        piece_id: None,
                        threshold: Some(2),
                        pair: Some(category),
                    },
                    &mut out,
                    BonusOutputs {
                        ledger: &mut ledger,
                        conditional_effects: &mut conditional_effects,
                        immunities: &mut immunities,
                    },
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
        let stages: Vec<_> = selected.values().map(|(_, s)| s.clone()).collect();
        if let Some(bonus) = select_full_bonus(d, &stages)? {
            grant_effects_in(
                &d.id,
                Wearer {
                    actor: &owner,
                    bound,
                },
                formation,
                &bonus.effects,
                &BuildSource {
                    set_id: d.id.clone(),
                    stage: bonus.stage.clone(),
                    piece_id: None,
                    threshold: Some(bonus.required_pieces),
                    pair: None,
                },
                &mut out,
                BonusOutputs {
                    ledger: &mut ledger,
                    conditional_effects: &mut conditional_effects,
                    immunities: &mut immunities,
                },
            );
            full_set.state = BonusState::Active;
            full_set.set_id = Some(d.id.clone());
            full_set.stage = Some(bonus.stage.clone());
            full_set.bonus = Some(bonus.clone());
        }
    }
    let mut piece_previews = vec![];
    for (slot, selection) in loadout.slots() {
        let Some(s) = selection else {
            continue;
        };
        let (set_id, stage) = &selected[&slot];
        let d = find(set_id)?;
        let (index, (category, pair_slots)) = ACCESSORY_PAIRS
            .iter()
            .enumerate()
            .find(|(_, (_, slots))| slots.contains(&slot))
            .expect("every accessory slot belongs to a canonical pair");
        let status = &pairs[index];
        let mut pair = PairProgress {
            category: *category,
            slots: *pair_slots,
            current: status.pieces.len(),
            required: 2,
            state: PreviewState::Unavailable,
            other_sets: vec![],
            limiting_slots: vec![],
            effective_stage: None,
            active: None,
            potential: None,
        };
        match &status.state {
            BonusState::Active => {
                pair.state = PreviewState::Active;
                pair.effective_stage = status.stage.clone();
                pair.active = status.bonus.clone();
                if status.stage.as_ref() != Some(stage) {
                    pair.limiting_slots = status
                        .pieces
                        .iter()
                        .filter(|p| Some(&p.stage) == status.stage.as_ref())
                        .map(|p| p.slot)
                        .collect();
                }
            }
            BonusState::MissingPieces { .. } => {
                pair.state = PreviewState::Incomplete;
                pair.potential = recorded_pair_bonus(d, *pair_slots, stage).cloned();
            }
            BonusState::DifferentSets { .. } => {
                pair.state = PreviewState::Blocked;
                pair.other_sets = status
                    .pieces
                    .iter()
                    .filter(|p| &p.set_id != set_id)
                    .map(|p| p.set_id.clone())
                    .collect();
            }
            BonusState::NoBonusRecorded => {}
        }
        let same_set = selected.values().filter(|(id, _)| id == set_id).count();
        let other_sets: Vec<ContentId> = selected
            .values()
            .map(|(id, _)| id)
            .filter(|id| *id != set_id)
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let mut full = FullSetProgress {
            current: same_set,
            required: ACCESSORY_FULL_SET_PIECES,
            state: PreviewState::Unavailable,
            other_sets: vec![],
            limiting_slots: vec![],
            effective_stage: None,
            active: None,
            potential: None,
        };
        if matches!(full_set.state, BonusState::Active) && full_set.set_id.as_ref() == Some(set_id)
        {
            full.state = PreviewState::Active;
            full.effective_stage = full_set.stage.clone();
            full.active = full_set.bonus.clone();
            if full_set.stage.as_ref() != Some(stage) {
                full.limiting_slots = selected
                    .iter()
                    .filter(|(_, (id, st))| id == set_id && Some(st) == full_set.stage.as_ref())
                    .map(|(slot, _)| *slot)
                    .collect();
            }
        } else if !other_sets.is_empty() {
            full.state = PreviewState::Blocked;
            full.other_sets = other_sets;
        } else if same_set < ACCESSORY_FULL_SET_PIECES {
            full.state = PreviewState::Incomplete;
            full.potential = recorded_full_bonus(d, stage).cloned();
        }
        piece_previews.push(AccessoryPiecePreview {
            slot,
            set_id: set_id.clone(),
            piece_id: s.piece_id.clone(),
            stage: stage.clone(),
            pair,
            full_set: full,
        });
    }
    finish(&mut out, stats)?;
    Ok(AccessoryBuildResult {
        loadout: loadout.clone(),
        pairs,
        full_set,
        summary: summarize(&ledger),
        ledger,
        conditional_effects,
        immunities,
        piece_previews,
        evaluation: out,
    })
}
