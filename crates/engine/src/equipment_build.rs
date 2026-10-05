//! Manual Equipment evaluation reuses static actions and threshold resolution.
use super::*;

#[derive(Debug, Clone, Serialize)]
pub struct BuildSource {
    pub set_id: ContentId,
    pub stage: Stage,
    pub piece_id: Option<PieceId>,
    pub threshold: Option<usize>,
    /// Attribute family of an accessory pair bonus; absent for pieces and equipment thresholds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pair: Option<AttributeFamily>,
}
#[derive(Debug, Clone, Serialize)]
pub struct BuildContribution {
    pub source: BuildSource,
    pub entry: LedgerEntry,
    /// The effect also aims at recipients other than the wearer (for example allies including
    /// self); only the wearer's part is a contribution here. Always false without a Ninja.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shared_scope: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct BuildSummary {
    pub stat_id: StatId,
    pub operation: Operation,
    pub value: f64,
    pub stacking_rule: Option<String>,
    pub cap_policy: Option<CapPolicy>,
    pub ledger_indices: Vec<usize>,
}
/// An immunity granted by a bonus, with where it comes from. Its `immunity` names the recipient.
#[derive(Debug, Clone, Serialize)]
pub struct BuildImmunity {
    pub source: BuildSource,
    pub immunity: Immunity,
}
#[derive(Debug, Clone, Serialize)]
pub struct GrantedEffect {
    pub source: BuildSource,
    pub effect: Effect,
    pub reason: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct ActiveEquipmentBonus {
    pub set_id: ContentId,
    pub bonus: SetBonus,
}
/// State of a bonus as seen from one equipped piece (contextual preview). `Blocked` is used
/// when the current configuration prevents the bonus (accessory pieces of different sets);
/// Equipment sets are independent and never produce it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PreviewState {
    Active,
    Incomplete,
    Blocked,
    Unavailable,
}
pub const EQUIPMENT_THRESHOLDS: [usize; 3] = [2, 4, 6];
pub const EQUIPMENT_SET_PIECES: usize = 6;

/// Progress of one cumulative threshold of the inspected piece's set.
#[derive(Debug, Clone, Serialize)]
pub struct ThresholdPreview {
    pub threshold: usize,
    /// Pieces of the set equipped, capped at the threshold (shown as `current/threshold`).
    pub current: usize,
    pub state: PreviewState,
    /// Stage of the bonus really granted; present only when active.
    pub effective_stage: Option<Stage>,
    pub active: Option<SetBonus>,
    /// Recorded bonus at the inspected piece's own stage while the threshold is not reached.
    /// It is a preview only: it is never part of the ledger and its stage is not the build's.
    pub potential: Option<SetBonus>,
}
#[derive(Debug, Clone, Serialize)]
pub struct EquipmentPiecePreview {
    pub slot: EquipmentSlot,
    pub set_id: ContentId,
    pub piece_id: PieceId,
    pub stage: Stage,
    /// Pieces of this piece's set currently equipped.
    pub set_equipped: usize,
    pub thresholds: Vec<ThresholdPreview>,
}
/// The recorded bonus of a set for exactly this threshold and stage.
pub fn recorded_set_bonus<'a>(
    d: &'a EquipmentSetDefinition,
    threshold: usize,
    stage: &Stage,
) -> Option<&'a SetBonus> {
    d.set_bonuses
        .iter()
        .chain(d.variants.iter().flat_map(|v| &v.set_bonuses))
        .find(|b| b.required_pieces == threshold && &b.stage == stage)
}
#[derive(Debug, Clone, Serialize)]
pub struct EquipmentBuildResult {
    pub loadout: ManualEquipmentLoadout,
    pub active_bonuses: Vec<ActiveEquipmentBonus>,
    pub summary: Vec<BuildSummary>,
    pub ledger: Vec<BuildContribution>,
    pub conditional_effects: Vec<GrantedEffect>,
    /// Immunities granted by the active bonuses. Empty for contexts without recipients that can
    /// receive them.
    pub immunities: Vec<BuildImmunity>,
    /// One contextual preview per equipped piece, in slot order.
    pub piece_previews: Vec<EquipmentPiecePreview>,
    pub evaluation: EvaluationResult,
}

/// An internal contribution recipient, never a Ninja definition. Filters are gated by `grant_effects`.
pub(crate) fn unbound_wearer(kind: &str) -> Actor {
    Actor {
        gender: None,
        actor_id: format!("{kind}:wearer").as_str().into(),
        team: "wearer".into(),
        character_id: format!("{kind}:unbound").as_str().into(),
        role: NinjaRole::Support,
        combat_type: None,
        nature: Nature::None,
        character_group_ids: vec![],
        is_main_character: false,
        active: true,
        alive: true,
    }
}

/// Who receives a bonus's contributions. `bound` is false for the internal recipient of a
/// standalone builder and true for the real Ninja of a Ninja Build.
#[derive(Clone, Copy)]
pub(crate) struct Wearer<'a> {
    pub actor: &'a Actor,
    pub bound: bool,
}
impl<'a> Wearer<'a> {
    pub(crate) fn unbound(actor: &'a Actor) -> Self {
        Self {
            actor,
            bound: false,
        }
    }
}

/// Applies the effects of one active bonus for the wearer, extending the provenance ledger and
/// the granted (conditional or context-dependent) effects. An unbound wearer (`bound` false) is
/// an internal recipient: only effects aimed at the wearer alone can contribute. A bound wearer is
/// a real Ninja (M6): its role, combat type and Nature are real context, so selectors are
/// evaluated against it by the same `apply_effect` as Ninja effects; an effect that needs other
/// actors keeps reporting that it needs a formation.
pub(crate) fn grant_effects(
    set_id: &ContentId,
    wearer: Wearer<'_>,
    effects: &[Effect],
    source: &BuildSource,
    out: &mut EvaluationResult,
    ledger: &mut Vec<BuildContribution>,
    conditional_effects: &mut Vec<GrantedEffect>,
) {
    grant_effects_in(
        set_id,
        wearer,
        None,
        effects,
        source,
        out,
        BonusOutputs {
            ledger,
            conditional_effects,
            immunities: &mut vec![],
        },
    );
}
/// Where the contributions, the pending effects and the immunities of a bonus are collected.
pub(crate) struct BonusOutputs<'a> {
    pub ledger: &'a mut Vec<BuildContribution>,
    pub conditional_effects: &'a mut Vec<GrantedEffect>,
    pub immunities: &'a mut Vec<BuildImmunity>,
}
/// `grant_effects` for a wearer inside a Formation (M11) when `formation` lists every actor, and
/// also reporting the immunities the effects grant. Without `formation` the wearer is the only
/// actor an effect can see.
pub(crate) fn grant_effects_in(
    set_id: &ContentId,
    wearer: Wearer<'_>,
    formation: Option<&[Actor]>,
    effects: &[Effect],
    source: &BuildSource,
    out: &mut EvaluationResult,
    sink: BonusOutputs<'_>,
) {
    let BonusOutputs {
        ledger,
        conditional_effects,
        immunities,
    } = sink;
    let Wearer {
        actor: owner,
        bound,
    } = wearer;
    let actors = formation.unwrap_or(std::slice::from_ref(owner));
    let policy = TargetPolicy {
        formation: formation.is_some(),
    };
    for effect in effects {
        let start = out.ledger.len();
        let immunity_start = out.immunities.len();
        let unresolved = out.unresolved_effects.len();
        let inactive = out.inactive_effects.len();
        let t = &effect.target;
        // No fabricated nature, role or ally/enemy context can produce static contributions.
        let wearer_only = t.side == Side::Self_
            && t.roles.is_empty()
            && t.natures.is_empty()
            && t.combat_types.is_empty()
            && t.character_ids.is_empty()
            && t.character_group_ids.is_empty()
            && t.is_main_character.is_none();
        if effect.trigger == "ALWAYS" && !wearer_only && !bound {
            out.active_effect_ids.insert(effect.id.clone());
            out.unresolved_effects.push(record(
                set_id,
                owner,
                effect,
                "NINJA_OR_FORMATION_CONTEXT_REQUIRED",
            ));
        } else {
            apply_effect_with(set_id, owner, actors, effect, out, policy);
            if bound {
                if formation.is_some() {
                    relabel_enemy_context(&mut out.inactive_effects[inactive..]);
                } else {
                    relabel_formation_context(&mut out.inactive_effects[inactive..]);
                }
            }
        }
        immunities.extend(
            out.immunities[immunity_start..]
                .iter()
                .cloned()
                .map(|immunity| BuildImmunity {
                    source: source.clone(),
                    immunity,
                }),
        );
        ledger.extend(
            out.ledger[start..]
                .iter()
                .cloned()
                .map(|entry| BuildContribution {
                    source: source.clone(),
                    entry,
                    shared_scope: t.side != Side::Self_,
                }),
        );
        let reasons: BTreeSet<_> = out.unresolved_effects[unresolved..]
            .iter()
            .chain(&out.inactive_effects[inactive..])
            .map(|r| r.reason.clone())
            .collect();
        if !reasons.is_empty() {
            conditional_effects.push(GrantedEffect {
                source: source.clone(),
                effect: effect.clone(),
                reason: reasons.into_iter().collect::<Vec<_>>().join(", "),
            });
        }
    }
}

/// Known progression family only; unknown labels require an explicit future policy.
pub fn equipment_stage_rank(stage: &Stage) -> Result<u32> {
    if stage.0 == "BASE" {
        return Ok(0);
    }
    stage
        .0
        .strip_prefix('R')
        .and_then(|n| n.parse().ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| invalid(format!("Unsupported equipment progression: {}", stage.0)))
}
pub fn available_stages(d: &EquipmentSetDefinition) -> Result<Vec<Stage>> {
    let mut stages = vec![d.progression_stage_of_source.clone()];
    stages.extend(d.variants.iter().map(|v| v.stage.clone()));
    progression_order(stages)
}
/// Orders stages of the BASE < R1 < R2 ... family; unknown labels and duplicate ranks are errors.
pub fn progression_order(stages: Vec<Stage>) -> Result<Vec<Stage>> {
    let mut ranked = stages
        .into_iter()
        .map(|s| Ok((equipment_stage_rank(&s)?, s)))
        .collect::<Result<Vec<_>>>()?;
    ranked.sort_by_key(|(r, _)| *r);
    if ranked.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(invalid("Duplicate equipment progression rank"));
    }
    Ok(ranked.into_iter().map(|(_, s)| s).collect())
}

/// Preserve cap/stacking boundaries. Multipliers and unknown stacking remain individual.
pub fn summarize(ledger: &[BuildContribution]) -> Vec<BuildSummary> {
    summarize_entries(ledger.iter().map(|c| &c.entry))
}
/// The same grouping rule over bare ledger entries, for ledgers that carry other provenance
/// types (the Ninja Build's composed ledger). `ledger_indices` index the iterated sequence.
pub fn summarize_entries<'a>(entries: impl Iterator<Item = &'a LedgerEntry>) -> Vec<BuildSummary> {
    let mut result: Vec<BuildSummary> = vec![];
    for (index, e) in entries.enumerate() {
        let additive = e.operation != Operation::MultiplyCurrent
            && e.stacking_rule.as_deref().is_none_or(|s| s == "ADDITIVE");
        if let Some(group) = result.iter_mut().find(|g| {
            additive
                && g.stat_id == e.stat_id
                && g.operation == e.operation
                && g.stacking_rule == e.stacking_rule
                && g.cap_policy == e.cap_policy
        }) {
            group.value += e.value;
            group.ledger_indices.push(index);
        } else {
            result.push(BuildSummary {
                stat_id: e.stat_id.clone(),
                operation: e.operation,
                value: e.value,
                stacking_rule: e.stacking_rule.clone(),
                cap_policy: e.cap_policy,
                ledger_indices: vec![index],
            });
        }
    }
    result
}

/// Why a stored selection cannot be reproduced against the current catalogue. The builders'
/// evaluation and the Saved Loadouts share this single check so that both refuse exactly the same
/// selections; nothing is ever coerced to another stage or piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SelectionIssue {
    UnknownSet,
    UnknownPiece,
    SlotMismatch,
    WeaponKindMismatch,
    StageUnavailable,
    StatsUnavailable,
}
impl SelectionIssue {
    /// The evaluation error text; `noun` is `Equipment` or `Accessory`.
    pub(crate) fn evaluation_message(
        self,
        noun: &str,
        set_id: &ContentId,
        piece_id: &PieceId,
    ) -> String {
        match self {
            Self::UnknownSet => format!("Unknown {} set {set_id}", noun.to_lowercase()),
            Self::UnknownPiece => format!("Unknown piece {piece_id} in {set_id}"),
            Self::SlotMismatch => format!("{noun} piece does not match selected slot"),
            Self::WeaponKindMismatch => {
                "Weapon kind must be present only in the weapon slot".into()
            }
            Self::StageUnavailable => format!("{noun} variant is unavailable"),
            Self::StatsUnavailable => "Piece stats unavailable".into(),
        }
    }
}
/// The set and piece a selection refers to, if the current catalogue can reproduce it exactly.
pub fn check_equipment_selection<'a>(
    slot: EquipmentSlot,
    selection: &EquipmentSelection,
    definitions: &[&'a EquipmentSetDefinition],
) -> std::result::Result<(&'a EquipmentSetDefinition, &'a EquipmentPiece), SelectionIssue> {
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
    if (slot == EquipmentSlot::Weapon) != p.weapon_kind.is_some() {
        return Err(SelectionIssue::WeaponKindMismatch);
    }
    let stages = available_stages(d).map_err(|_| SelectionIssue::StageUnavailable)?;
    if !stages.contains(&selection.stage) {
        return Err(SelectionIssue::StageUnavailable);
    }
    d.piece_stats_at(&p.id, &selection.stage)
        .ok_or(SelectionIssue::StatsUnavailable)?;
    Ok((d, p))
}

/// The bonuses one Equipment set grants for the stages of its equipped pieces (one entry per
/// piece, in any order): for each recorded threshold the highest stage that enough pieces reach,
/// lower thresholds accumulating. The single rule of the builder, the Ninja Build and the
/// Equipment generator.
pub(crate) fn select_set_bonuses<'a>(
    d: &'a EquipmentSetDefinition,
    stages: &[Stage],
) -> Result<Vec<&'a SetBonus>> {
    let order = available_stages(d)?;
    let selected = choose_bonus(
        d.set_bonuses
            .iter()
            .chain(d.variants.iter().flat_map(|v| &v.set_bonuses)),
        stages,
        &order,
    )?;
    for bonus in &selected {
        if !EQUIPMENT_THRESHOLDS.contains(&bonus.required_pieces) {
            return Err(invalid("Unsupported equipment threshold"));
        }
    }
    Ok(selected)
}

pub fn evaluate_equipment_build(
    loadout: &ManualEquipmentLoadout,
    definitions: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
) -> Result<EquipmentBuildResult> {
    evaluate_equipment_build_for(loadout, definitions, stats, None)
}
/// `wearer` is the real Ninja of a Ninja Build; without one the contributions go to an internal
/// unbound recipient (the standalone builder).
pub fn evaluate_equipment_build_for(
    loadout: &ManualEquipmentLoadout,
    definitions: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
    wearer: Option<&Actor>,
) -> Result<EquipmentBuildResult> {
    evaluate_equipment_build_in(loadout, definitions, stats, wearer, None)
}
/// `formation` is every actor of a Formation, the wearer included (M11): the wearer's bonuses are
/// then evaluated against all of them, so a static effect aimed at allies reaches them. The
/// ledger of the result contains the contributions to every recipient, each entry naming its own.
pub fn evaluate_equipment_build_in(
    loadout: &ManualEquipmentLoadout,
    definitions: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
    wearer: Option<&Actor>,
    formation: Option<&[Actor]>,
) -> Result<EquipmentBuildResult> {
    let owner = wearer
        .cloned()
        .unwrap_or_else(|| unbound_wearer("equipment"));
    let bound = wearer.is_some();
    let mut out = EvaluationResult::default();
    let mut ledger = vec![];
    let mut groups: BTreeMap<ContentId, Vec<Stage>> = BTreeMap::new();
    let mut placed: Vec<(EquipmentSlot, ContentId, PieceId, Stage)> = vec![];
    let find = |id: &ContentId| {
        definitions
            .iter()
            .copied()
            .find(|d| d.id == *id)
            .ok_or_else(|| invalid(format!("Unknown equipment set {id}")))
    };
    for (slot, selection) in loadout.slots() {
        let Some(s) = selection else {
            continue;
        };
        let (d, p) = check_equipment_selection(slot, s, definitions).map_err(|issue| {
            invalid(issue.evaluation_message("Equipment", &s.set_id, &s.piece_id))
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
        groups
            .entry(d.id.clone())
            .or_default()
            .push(s.stage.clone());
        placed.push((slot, d.id.clone(), p.id.clone(), s.stage.clone()));
    }
    let mut active_bonuses = vec![];
    let mut conditional_effects = vec![];
    let mut immunities = vec![];
    for (id, stages) in groups {
        let d = find(&id)?;
        for bonus in select_set_bonuses(d, &stages)? {
            let source = BuildSource {
                set_id: id.clone(),
                stage: bonus.stage.clone(),
                piece_id: None,
                threshold: Some(bonus.required_pieces),
                pair: None,
            };
            grant_effects_in(
                &id,
                Wearer {
                    actor: &owner,
                    bound,
                },
                formation,
                &bonus.effects,
                &source,
                &mut out,
                BonusOutputs {
                    ledger: &mut ledger,
                    conditional_effects: &mut conditional_effects,
                    immunities: &mut immunities,
                },
            );
            active_bonuses.push(ActiveEquipmentBonus {
                set_id: id.clone(),
                bonus: bonus.clone(),
            });
        }
    }
    let mut piece_previews = vec![];
    for (slot, set_id, piece_id, stage) in &placed {
        let d = find(set_id)?;
        let set_equipped = placed.iter().filter(|q| &q.1 == set_id).count();
        let thresholds = EQUIPMENT_THRESHOLDS
            .iter()
            .map(|&threshold| {
                let active = active_bonuses
                    .iter()
                    .find(|a| &a.set_id == set_id && a.bonus.required_pieces == threshold)
                    .map(|a| a.bonus.clone());
                let (state, potential) = if set_equipped < threshold {
                    (
                        PreviewState::Incomplete,
                        recorded_set_bonus(d, threshold, stage).cloned(),
                    )
                } else if active.is_some() {
                    (PreviewState::Active, None)
                } else {
                    (PreviewState::Unavailable, None)
                };
                ThresholdPreview {
                    threshold,
                    current: set_equipped.min(threshold),
                    state,
                    effective_stage: active.as_ref().map(|b| b.stage.clone()),
                    active,
                    potential,
                }
            })
            .collect();
        piece_previews.push(EquipmentPiecePreview {
            slot: *slot,
            set_id: set_id.clone(),
            piece_id: piece_id.clone(),
            stage: stage.clone(),
            set_equipped,
            thresholds,
        });
    }
    finish(&mut out, stats)?;
    Ok(EquipmentBuildResult {
        loadout: loadout.clone(),
        active_bonuses,
        summary: summarize(&ledger),
        ledger,
        conditional_effects,
        immunities,
        piece_previews,
        evaluation: out,
    })
}
