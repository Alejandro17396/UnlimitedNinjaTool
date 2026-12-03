//! Formation evaluation (M11): the editable members of a Formation evaluated TOGETHER, as one
//! context. Every member is a real `Actor` (identified by its `member_id`); the Main uses the reserved
//! member identity. Every source (a Ninja's talent, its Equipment bonuses, its
//! Accessory bonuses) is prepared with the rules the single-Ninja build already uses and applied
//! ONCE against the whole set of actors by the shared targeting, so a static effect aimed at allies
//! reaches the allies its selector chooses, and stops reaching them when the selector no longer
//! matches. The result is a provenance ledger with a source member, a recipient member and the full
//! technical origin of every contribution; it is never a set of final stats.
//!
//! Nothing here is positional: `MEMBER 1`-`MEMBER 4` is order, not a mechanical position.
use super::accessory_build::{AccessoryBuildResult, evaluate_accessory_build_in};
use super::equipment_build::{
    BuildSummary, EquipmentBuildResult, evaluate_equipment_build_in, summarize_entries,
};
use super::ninja_build::{
    BuildIssue, ComposedConditional, ContributionSource, NinjaEvaluation, WeaponCheck,
    check_weapon, evaluate_ninja_as, from_builder, from_granted, ninja_actor_with_id,
};
use super::*;

/// The actor of one member: its identity is the member's, never the Ninja's.
pub fn formation_actor_id(member_id: FormationMemberId) -> ActorId {
    format!("formation-member:{member_id}").as_str().into()
}
pub fn formation_actor(
    member_id: FormationMemberId,
    definition: &NinjaDefinition,
    profile: &ProfileNinja,
) -> Actor {
    let mut actor = ninja_actor_with_id(definition, profile, formation_actor_id(member_id));
    actor.is_main_character = member_id == MAIN_MEMBER_ID;
    actor
}

/// What the composition rules need to know of one member (or of a candidate for a position).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompositionEntry {
    pub member_id: FormationMemberId,
    pub character_id: ContentId,
    /// The role the CATALOGUE gives the Ninja; `None` when it does not know it.
    pub role: Option<NinjaRole>,
}
/// A rule of the composition that a set of members breaks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CompositionProblem {
    /// The catalogue has no such Ninja: it is never counted as any role.
    UnknownNinja {
        member_id: FormationMemberId,
        character_id: ContentId,
    },
    DuplicateMemberId {
        member_id: FormationMemberId,
    },
    /// The same `character_id` appears more than once, whatever Nature, Awakening or gear.
    DuplicateCharacter {
        character_id: ContentId,
        member_ids: Vec<FormationMemberId>,
    },
    TooManyMembers {
        count: usize,
        capacity: usize,
    },
    RoleCapacityExceeded {
        role: NinjaRole,
        count: usize,
        capacity: usize,
        member_ids: Vec<FormationMemberId>,
    },
}
/// The one validation of the composition: at most four members, at most three Support, two
/// Assaulter and one Vanguard, and each `character_id` at most once. It judges the members it is
/// given, so a replacement is validated as the Formation without the retired member plus the
/// candidate, never as an intermediate state with both.
pub fn check_composition(entries: &[CompositionEntry]) -> Vec<CompositionProblem> {
    let mut problems = vec![];
    let mut seen_ids = BTreeSet::new();
    for e in entries {
        if !seen_ids.insert(e.member_id) {
            problems.push(CompositionProblem::DuplicateMemberId {
                member_id: e.member_id,
            });
        }
    }
    for e in entries.iter().filter(|e| e.role.is_none()) {
        problems.push(CompositionProblem::UnknownNinja {
            member_id: e.member_id,
            character_id: e.character_id.clone(),
        });
    }
    if entries.len() > FORMATION_MEMBER_SLOTS {
        problems.push(CompositionProblem::TooManyMembers {
            count: entries.len(),
            capacity: FORMATION_MEMBER_SLOTS,
        });
    }
    for &role in NinjaRole::ALL {
        let holders: Vec<_> = entries
            .iter()
            .filter(|e| e.role == Some(role))
            .map(|e| e.member_id)
            .collect();
        let capacity = formation_role_capacity(role);
        if holders.len() > capacity {
            problems.push(CompositionProblem::RoleCapacityExceeded {
                role,
                count: holders.len(),
                capacity,
                member_ids: holders,
            });
        }
    }
    let mut by_character: BTreeMap<&ContentId, Vec<FormationMemberId>> = BTreeMap::new();
    for e in entries {
        by_character
            .entry(&e.character_id)
            .or_default()
            .push(e.member_id);
    }
    for (character_id, member_ids) in by_character {
        if member_ids.len() > 1 {
            problems.push(CompositionProblem::DuplicateCharacter {
                character_id: character_id.clone(),
                member_ids,
            });
        }
    }
    problems
}

pub struct FormationMemberInput<'a> {
    pub member_id: FormationMemberId,
    pub ninja: &'a NinjaDefinition,
    pub profile: &'a ProfileNinja,
    /// `None` when the loadout cannot be reproduced against the catalogue (the caller has already
    /// reported why); it is then left out of the evaluation, never coerced.
    pub equipment: Option<&'a ManualEquipmentLoadout>,
    pub accessories: Option<&'a ManualAccessoryLoadout>,
}
pub struct FormationInput<'a> {
    /// In position order.
    pub members: &'a [FormationMemberInput<'a>],
    pub equipment_sets: &'a [&'a EquipmentSetDefinition],
    pub accessory_sets: &'a [&'a AccessorySetDefinition],
    pub stats: &'a StatCatalogue,
}

/// The kind of source of a contribution, without its identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContributionOrigin {
    Ninja,
    Equipment,
    Accessory,
}
pub fn origin_of(source: &ContributionSource) -> ContributionOrigin {
    match source {
        ContributionSource::Ninja(_) => ContributionOrigin::Ninja,
        ContributionSource::Equipment(_) => ContributionOrigin::Equipment,
        ContributionSource::Accessory(_) => ContributionOrigin::Accessory,
    }
}

/// One contribution with who produced it, who receives it and where it technically comes from.
#[derive(Debug, Clone, Serialize)]
pub struct FormationContribution {
    pub source_member_id: FormationMemberId,
    pub recipient_member_id: FormationMemberId,
    /// The origin as the builders record it: Ninja ability and effect, or Equipment/Accessory set,
    /// stage, piece, threshold or pair.
    pub source: ContributionSource,
    pub entry: LedgerEntry,
}
/// An effect that was not (or not entirely) applied statically, with every reason the engine gave.
/// One registry for the whole Formation: a member refers to entries of it, so an effect is never
/// counted once per member.
#[derive(Debug, Clone, Serialize)]
pub struct FormationConditional {
    pub source_member_id: FormationMemberId,
    pub source: ContributionSource,
    pub effect: Effect,
    pub reasons: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct FormationImmunity {
    pub source_member_id: FormationMemberId,
    pub recipient_member_id: FormationMemberId,
    pub source: ContributionSource,
    pub mechanic_id: String,
    pub value: Option<f64>,
}
/// The part of one summary row that one source contributes. Within a row every contribution has
/// the same stat, operation, stacking rule and cap, so the sum of a group is meaningful; a row of
/// multipliers has one contribution and therefore one group.
#[derive(Debug, Clone, Serialize)]
pub struct SummaryGroup {
    pub source_member_id: FormationMemberId,
    /// The recipient's own contribution (`source_member_id` is the recipient).
    pub own: bool,
    pub origin: ContributionOrigin,
    pub value: f64,
    /// Positions in the member's received ledger.
    pub ledger_indices: Vec<usize>,
}
#[derive(Debug, Clone, Serialize)]
pub struct FormationSummaryRow {
    #[serde(flatten)]
    pub summary: BuildSummary,
    /// Own Ninja, Equipment and Accessories first, then every other source member in position
    /// order with its Ninja, Equipment and Accessories.
    pub groups: Vec<SummaryGroup>,
}

/// The evaluation of one member as a recipient and as a source.
#[derive(Debug, Clone, Serialize)]
pub struct MemberEvaluation {
    pub member_id: FormationMemberId,
    pub actor: Actor,
    /// This member's Ninja as a SOURCE: resolved awakening and its ledger, which names every
    /// recipient. Absent only when the selected awakening is not available for the Ninja.
    pub ninja: Option<NinjaEvaluation>,
    /// This member's Equipment as a SOURCE (previews, active bonuses; the ledger names every
    /// recipient).
    pub equipment: Option<EquipmentBuildResult>,
    pub accessories: Option<AccessoryBuildResult>,
    pub issues: Vec<BuildIssue>,
    /// Indices into `FormationEvaluation::ledger` of the contributions this member RECEIVES, in
    /// ledger order. Every `ledger_indices` of `summary` indexes this list.
    pub received: Vec<usize>,
    /// The Static Summary rule over the received ledger, split by source.
    pub summary: Vec<FormationSummaryRow>,
    /// Indices into `FormationEvaluation::immunities`.
    pub received_immunities: Vec<usize>,
    /// Indices into `FormationEvaluation::conditional` of this member's own pending effects.
    pub own_conditional: Vec<usize>,
    /// Indices of pending effects of OTHER members aimed at allies whose selector matches this
    /// member. They are pending: nothing says this member receives them.
    pub ally_conditional: Vec<usize>,
    /// Totals, unresolved final stats and caps of what this member receives.
    pub evaluation: EvaluationResult,
    pub warnings: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct FormationEvaluation {
    /// In position order.
    pub members: Vec<MemberEvaluation>,
    /// Every contribution of every source, grouped by source member in position order (Ninja,
    /// then Equipment, then Accessories) and in evaluation order inside a source.
    pub ledger: Vec<FormationContribution>,
    pub conditional: Vec<FormationConditional>,
    pub immunities: Vec<FormationImmunity>,
    pub defensive_equivalences: Vec<crate::defensive::DefensiveEquivalence>,
    pub warnings: Vec<String>,
}

struct Prepared {
    ninja: Option<NinjaEvaluation>,
    equipment: Option<EquipmentBuildResult>,
    accessories: Option<AccessoryBuildResult>,
    issues: Vec<BuildIssue>,
    warnings: Vec<String>,
}

/// Evaluates every member as a source against every member as a possible recipient. The members
/// must already satisfy the composition rules; this is checked again and a violation is an error,
/// never a silently partial result.
pub fn evaluate_formation(input: &FormationInput<'_>) -> Result<FormationEvaluation> {
    let entries: Vec<_> = input
        .members
        .iter()
        .filter(|m| !(m.member_id == MAIN_MEMBER_ID && main_definition(&m.ninja.id).is_some()))
        .map(|m| CompositionEntry {
            member_id: m.member_id,
            character_id: m.ninja.id.clone(),
            role: Some(m.ninja.role),
        })
        .collect();
    let problems = check_composition(&entries);
    if !problems.is_empty() {
        return Err(invalid(format!(
            "The Formation breaks its composition rules: {problems:?}"
        )));
    }
    let actors: Vec<Actor> = input
        .members
        .iter()
        .map(|m| formation_actor(m.member_id, m.ninja, m.profile))
        .collect();
    let recipient_of: BTreeMap<&ActorId, FormationMemberId> = actors
        .iter()
        .zip(input.members)
        .map(|(a, m)| (&a.actor_id, m.member_id))
        .collect();
    let position_of: BTreeMap<FormationMemberId, usize> = input
        .members
        .iter()
        .enumerate()
        .map(|(i, m)| (m.member_id, i))
        .collect();
    let recipient = |id: &ActorId| -> Result<FormationMemberId> {
        recipient_of
            .get(id)
            .copied()
            .ok_or_else(|| invalid(format!("Contribution to unknown actor {id}")))
    };

    let mut ledger: Vec<FormationContribution> = vec![];
    let mut conditional: Vec<FormationConditional> = vec![];
    let mut immunities: Vec<FormationImmunity> = vec![];
    let mut defensive_equivalences = vec![];
    let opponents: BTreeMap<ActorId, OpponentScope> = actors
        .iter()
        .zip(input.members)
        .filter_map(|(a, m)| m.profile.opponent.map(|o| (a.actor_id.clone(), o)))
        .collect();
    let mut prepared: Vec<Prepared> = vec![];
    for (member, actor) in input.members.iter().zip(&actors) {
        let source_member_id = member.member_id;
        let mut issues = vec![];
        let mut warnings = vec![];

        let ninja = match available_awakening_stages(member.ninja)?
            .contains(&member.profile.awakening_stage)
        {
            true => Some(evaluate_ninja_as(
                member.ninja,
                member.profile,
                actor,
                &actors,
                input.stats,
                true,
                &opponents,
            )?),
            false => {
                issues.push(BuildIssue::AwakeningUnavailable {
                    stage: member.profile.awakening_stage.clone(),
                });
                None
            }
        };
        let equipment = member
            .equipment
            .map(|loadout| {
                evaluate_equipment_build_in(
                    loadout,
                    input.equipment_sets,
                    input.stats,
                    Some(actor),
                    Some(&actors),
                )
            })
            .transpose()?;
        let accessories = member
            .accessories
            .map(|loadout| {
                evaluate_accessory_build_in(
                    loadout,
                    input.accessory_sets,
                    input.stats,
                    Some(actor),
                    Some(&actors),
                )
            })
            .transpose()?;
        // The weapon is judged by the one compatibility rule; it is reported, never replaced.
        if let Some(loadout) = member.equipment {
            match check_weapon(actor.combat_type, loadout, input.equipment_sets)? {
                WeaponCheck::Incompatible(mismatch) => {
                    issues.push(BuildIssue::IncompatibleWeapon(mismatch))
                }
                WeaponCheck::Unresolved => {
                    warnings.push("Weapon compatibility unresolved: combat type unknown".into())
                }
                WeaponCheck::Compatible => {}
            }
        }

        let conditional_of = |c: ComposedConditional| FormationConditional {
            source_member_id,
            source: c.source,
            effect: c.effect,
            reasons: c.reasons,
        };
        if let Some(n) = &ninja {
            for c in &n.ledger {
                ledger.push(FormationContribution {
                    source_member_id,
                    recipient_member_id: recipient(&c.entry.actor_id)?,
                    source: c.source.clone(),
                    entry: c.entry.clone(),
                });
            }
            conditional.extend(n.conditional.iter().cloned().map(conditional_of));
            for i in &n.immunities {
                immunities.push(FormationImmunity {
                    source_member_id,
                    recipient_member_id: recipient(&i.recipient)?,
                    source: ContributionSource::Ninja(i.provenance.clone()),
                    mechanic_id: i.mechanic_id.clone(),
                    value: i.value,
                });
            }
            warnings.extend(n.evaluation.warnings.iter().cloned());
        }
        if let Some(e) = &equipment {
            let make = from_builder(ContributionSource::Equipment);
            for c in &e.ledger {
                let composed = make(c);
                ledger.push(FormationContribution {
                    source_member_id,
                    recipient_member_id: recipient(&composed.entry.actor_id)?,
                    source: composed.source,
                    entry: composed.entry,
                });
            }
            let granted = from_granted(ContributionSource::Equipment);
            conditional.extend(
                e.conditional_effects
                    .iter()
                    .map(|g| conditional_of(granted(g))),
            );
            for i in &e.immunities {
                immunities.push(FormationImmunity {
                    source_member_id,
                    recipient_member_id: recipient(&i.immunity.actor_id)?,
                    source: ContributionSource::Equipment(i.source.clone()),
                    mechanic_id: i.immunity.mechanic_id.clone(),
                    value: i.immunity.value,
                });
            }
            warnings.extend(e.evaluation.warnings.iter().cloned());
        }
        if let Some(a) = &accessories {
            let make = from_builder(ContributionSource::Accessory);
            for c in &a.ledger {
                let composed = make(c);
                ledger.push(FormationContribution {
                    source_member_id,
                    recipient_member_id: recipient(&composed.entry.actor_id)?,
                    source: composed.source,
                    entry: composed.entry,
                });
            }
            let granted = from_granted(ContributionSource::Accessory);
            conditional.extend(
                a.conditional_effects
                    .iter()
                    .map(|g| conditional_of(granted(g))),
            );
            for i in &a.immunities {
                immunities.push(FormationImmunity {
                    source_member_id,
                    recipient_member_id: recipient(&i.immunity.actor_id)?,
                    source: ContributionSource::Accessory(i.source.clone()),
                    mechanic_id: i.immunity.mechanic_id.clone(),
                    value: i.immunity.value,
                });
            }
            warnings.extend(a.evaluation.warnings.iter().cloned());
        }
        if let Some(n) = &ninja {
            defensive_equivalences.extend(n.evaluation.defensive_equivalences.iter().cloned());
        }
        prepared.push(Prepared {
            ninja,
            equipment,
            accessories,
            issues,
            warnings,
        });
    }

    // Distribution by recipient, always before the summary rule: `summarize_entries` does not
    // group by actor and must never see the contributions of two members together.
    let mut members = vec![];
    let mut all_warnings = vec![];
    for (index, (member, prepared)) in input.members.iter().zip(prepared).enumerate() {
        let member_id = member.member_id;
        let received: Vec<usize> = ledger
            .iter()
            .enumerate()
            .filter(|(_, c)| c.recipient_member_id == member_id)
            .map(|(i, _)| i)
            .collect();
        let summary = summarize_entries(received.iter().map(|&i| &ledger[i].entry))
            .into_iter()
            .map(|summary| {
                let mut groups: Vec<SummaryGroup> = vec![];
                for &position in &summary.ledger_indices {
                    let c = &ledger[received[position]];
                    let origin = origin_of(&c.source);
                    match groups
                        .iter_mut()
                        .find(|g| g.source_member_id == c.source_member_id && g.origin == origin)
                    {
                        Some(group) => {
                            group.value += c.entry.value;
                            group.ledger_indices.push(position);
                        }
                        None => groups.push(SummaryGroup {
                            source_member_id: c.source_member_id,
                            own: c.source_member_id == member_id,
                            origin,
                            value: c.entry.value,
                            ledger_indices: vec![position],
                        }),
                    }
                }
                groups.sort_by_key(|g| (!g.own, position_of[&g.source_member_id], g.origin));
                FormationSummaryRow { summary, groups }
            })
            .collect();
        let received_immunities = immunities
            .iter()
            .enumerate()
            .filter(|(_, i)| i.recipient_member_id == member_id)
            .map(|(i, _)| i)
            .collect();
        let own_conditional = conditional
            .iter()
            .enumerate()
            .filter(|(_, c)| c.source_member_id == member_id)
            .map(|(i, _)| i)
            .collect();
        let ally_conditional = conditional
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                c.source_member_id != member_id
                    && c.effect.target.side == Side::Ally
                    && !target_candidates(
                        &c.effect.target,
                        &actors[position_of[&c.source_member_id]],
                        std::slice::from_ref(&actors[index]),
                    )
                    .is_empty()
            })
            .map(|(i, _)| i)
            .collect();
        let mut evaluation = EvaluationResult::default();
        for &i in &received {
            evaluation.contribute(ledger[i].entry.clone());
        }
        evaluation.warnings = prepared.warnings.clone();
        finish(&mut evaluation, input.stats)?;
        all_warnings.extend(prepared.warnings.iter().cloned());
        members.push(MemberEvaluation {
            member_id,
            actor: actors[index].clone(),
            ninja: prepared.ninja,
            equipment: prepared.equipment,
            accessories: prepared.accessories,
            issues: prepared.issues,
            received,
            summary,
            received_immunities,
            own_conditional,
            ally_conditional,
            evaluation,
            warnings: prepared.warnings,
        });
    }
    Ok(FormationEvaluation {
        members,
        ledger,
        conditional,
        immunities,
        defensive_equivalences,
        warnings: all_warnings,
    })
}
