mod spill;
use super::projection::{Dimension, relevance};
use super::*;
use crate::{
    Actor, accessory_build as ab,
    accessory_generator::{ContributionSource, Relevance},
    equipment_build as eb,
};
use ::domain::*;
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

pub(crate) const E_SLOTS: [EquipmentSlot; 6] = [
    EquipmentSlot::Weapon,
    EquipmentSlot::Armor,
    EquipmentSlot::Headband,
    EquipmentSlot::Cloak,
    EquipmentSlot::Boots,
    EquipmentSlot::Belt,
];
pub(crate) const A_SLOTS: [AccessorySlot; 8] = [
    AccessorySlot::Headband,
    AccessorySlot::Necklace,
    AccessorySlot::Pendant,
    AccessorySlot::Amulet,
    AccessorySlot::Bangle,
    AccessorySlot::Bracelet,
    AccessorySlot::Gloves,
    AccessorySlot::Ring,
];
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct EffectiveBonus {
    pub threshold: usize,
    pub pair: Option<usize>,
    pub stage: Stage,
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct LocalMechanical {
    pub set_id: ContentId,
    pub pieces: usize,
    /// Accessory ownership by slot; Equipment structure intentionally uses counts, not placement.
    pub slots: Option<u8>,
    pub bonuses: Vec<EffectiveBonus>,
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub struct ProfileSignature {
    pub sets: Vec<LocalMechanical>,
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct DomainProfile {
    pub signature: ProfileSignature,
    pub contributions: ContributionVector,
    pub concrete_count: BigCount,
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) enum Selection {
    Equipment(EquipmentSelection),
    Accessory(AccessorySelection),
}
impl Selection {
    fn key(&self) -> String {
        match self {
            Self::Equipment(s) => format!("{}/{}/{}", s.set_id, s.piece_id, s.stage.0),
            Self::Accessory(s) => format!("{}/{}/{}", s.set_id, s.piece_id, s.stage.0),
        }
    }
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Atom {
    pub mask: u8,
    pub vector: ContributionVector,
    pub magnitude: Vec<i64>,
    pub mechanical: LocalMechanical,
    pub members: Vec<Vec<(usize, Selection)>>,
    /// Order Results payload: the Pareto frontier of the sort values of the members (empty
    /// without sort keys). Never read by anything that decides validity.
    pub sort: Vec<super::rank::Cand>,
}
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct DomainData {
    pub sets: Vec<Vec<Atom>>,
    pub set_ids: Vec<ContentId>,
    pub equipment: bool,
    pub full: u8,
    pub compositions: Vec<Vec<usize>>,
    pub width: usize,
    pub suffix_min: Vec<Vec<i64>>,
    pub suffix_max: Vec<Vec<i64>>,
    pub magnitude: Vec<i64>,
    /// The first sort projection that was not exact (it only costs the order its certification).
    pub sort_error: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub(crate) struct State {
    pub mask: u8,
    pub signature: Vec<usize>,
    pub vector: ContributionVector,
}
impl DomainData {
    pub(crate) fn retained_units(&self) -> usize {
        self.sets
            .iter()
            .flatten()
            .map(|a| 1 + a.vector.len() + a.members.iter().map(Vec::len).sum::<usize>())
            .sum()
    }
    pub fn initial(&self) -> State {
        State {
            mask: 0,
            signature: vec![],
            vector: zero(self.width),
        }
    }
    pub fn after(&self, s: &State, a: &Atom) -> Result<Option<State>> {
        self.after_parts(s, a.mask, &a.vector)
    }
    pub fn after_parts(
        &self,
        s: &State,
        mask: u8,
        vector: &ContributionVector,
    ) -> Result<Option<State>> {
        if s.mask & mask != 0 {
            return Ok(None);
        }
        let mut signature = s.signature.clone();
        if self.equipment && !self.compositions.is_empty() {
            signature.push(mask.count_ones() as usize);
            signature.sort_unstable_by(|a, b| b.cmp(a));
            if !self
                .compositions
                .iter()
                .any(|c| signature.len() <= c.len() && signature.iter().zip(c).all(|(a, b)| a <= b))
            {
                return Ok(None);
            }
        }
        Ok(Some(State {
            mask: s.mask | mask,
            signature,
            vector: add(&s.vector, vector)?,
        }))
    }
    pub fn final_state(&self, s: &State) -> bool {
        s.mask == self.full
            && (self.compositions.is_empty()
                || !self.equipment
                || self.compositions.contains(&s.signature))
    }
    pub fn materialize(
        &self,
        choices: &[(usize, usize)],
    ) -> Result<(ManualEquipmentLoadout, ManualAccessoryLoadout)> {
        let mut e: Vec<Option<EquipmentSelection>> = vec![None; 6];
        let mut a: Vec<Option<AccessorySelection>> = vec![None; 8];
        for (set, (atom, member)) in choices.iter().enumerate() {
            if *atom == usize::MAX {
                continue;
            }
            for (slot, s) in &self.sets[set][*atom].members[*member] {
                match s {
                    Selection::Equipment(s) => e[*slot] = Some(s.clone()),
                    Selection::Accessory(s) => a[*slot] = Some(s.clone()),
                }
            }
        }
        Ok((eq_loadout(&e), ac_loadout(&a)))
    }
    pub fn profile(&self, choices: &[(usize, usize)]) -> Result<ProfileSignature> {
        Ok(ProfileSignature {
            sets: choices
                .iter()
                .enumerate()
                .filter(|(_, (a, _))| *a != usize::MAX)
                .map(|(s, (a, _))| self.sets[s][*a].mechanical.clone())
                .collect(),
        })
    }
}
pub(crate) fn eq_loadout(x: &[Option<EquipmentSelection>]) -> ManualEquipmentLoadout {
    ManualEquipmentLoadout {
        weapon: x[0].clone(),
        armor: x[1].clone(),
        headband: x[2].clone(),
        cloak: x[3].clone(),
        boots: x[4].clone(),
        belt: x[5].clone(),
    }
}
pub(crate) fn ac_loadout(x: &[Option<AccessorySelection>]) -> ManualAccessoryLoadout {
    ManualAccessoryLoadout {
        headband: x[0].clone(),
        necklace: x[1].clone(),
        pendant: x[2].clone(),
        amulet: x[3].clone(),
        bangle: x[4].clone(),
        bracelet: x[5].clone(),
        gloves: x[6].clone(),
        ring: x[7].clone(),
    }
}
/// Evaluate only the local ledger and effective bonuses; Builder previews are recovered later.
/// Selection, piece contribution and effect eligibility use the canonical primitives unchanged.
fn local_entries(
    id: &ContentId,
    owner: &Actor,
    pieces: impl Iterator<Item = (PieceId, Stage, Vec<StatValue>)>,
    bonuses: Vec<(eb::BuildSource, &[Effect])>,
    stats: &StatCatalogue,
) -> Result<Vec<eb::BuildContribution>> {
    let mut out = crate::EvaluationResult::default();
    let mut ledger = vec![];
    let mut conditional = vec![];
    for (piece, stage, values) in pieces {
        let start = out.ledger.len();
        crate::piece_stats(id, owner, &piece, &values, &mut out);
        let source = eb::BuildSource {
            set_id: id.clone(),
            piece_id: Some(piece),
            stage,
            threshold: None,
            pair: None,
        };
        ledger.extend(
            out.ledger[start..]
                .iter()
                .cloned()
                .map(|entry| eb::BuildContribution {
                    source: source.clone(),
                    entry,
                    shared_scope: false,
                }),
        );
    }
    for (source, effects) in bonuses {
        eb::grant_effects(
            id,
            eb::Wearer {
                actor: owner,
                bound: true,
            },
            effects,
            &source,
            &mut out,
            &mut ledger,
            &mut conditional,
        );
    }
    crate::finish(&mut out, stats)?;
    Ok(ledger)
}
fn equipment_local(
    d: &EquipmentSetDefinition,
    x: &[Option<EquipmentSelection>],
    owner: &Actor,
    stats: &StatCatalogue,
) -> Result<(Vec<eb::BuildContribution>, Vec<EffectiveBonus>)> {
    let stages: Vec<_> = x.iter().flatten().map(|s| s.stage.clone()).collect();
    let chosen = eb::select_set_bonuses(d, &stages)?;
    let mechanical = chosen
        .iter()
        .map(|b| EffectiveBonus {
            threshold: b.required_pieces,
            pair: None,
            stage: b.stage.clone(),
        })
        .collect();
    let bonuses = chosen
        .iter()
        .map(|b| {
            (
                eb::BuildSource {
                    set_id: d.id.clone(),
                    piece_id: None,
                    stage: b.stage.clone(),
                    threshold: Some(b.required_pieces),
                    pair: None,
                },
                b.effects.as_slice(),
            )
        })
        .collect();
    let pieces = x.iter().flatten().map(|s| {
        (
            s.piece_id.clone(),
            s.stage.clone(),
            d.piece_stats_at(&s.piece_id, &s.stage)
                .expect("validated candidate")
                .to_vec(),
        )
    });
    Ok((
        local_entries(&d.id, owner, pieces, bonuses, stats)?,
        mechanical,
    ))
}
fn accessory_local(
    d: &AccessorySetDefinition,
    x: &[Option<AccessorySelection>],
    owner: &Actor,
    stats: &StatCatalogue,
) -> Result<(Vec<eb::BuildContribution>, Vec<EffectiveBonus>)> {
    let mut bonuses = vec![];
    let mut mechanical = vec![];
    for (i, (category, slots)) in ACCESSORY_PAIRS.iter().enumerate() {
        if let (Some(left), Some(right)) = (&x[i * 2], &x[i * 2 + 1])
            && let Some(b) =
                ab::select_pair_bonus(d, *slots, &[left.stage.clone(), right.stage.clone()])?
        {
            bonuses.push((
                eb::BuildSource {
                    set_id: d.id.clone(),
                    piece_id: None,
                    stage: b.stage.clone(),
                    threshold: Some(2),
                    pair: Some(*category),
                },
                b.effects.as_slice(),
            ));
            mechanical.push(EffectiveBonus {
                threshold: 2,
                pair: Some(i),
                stage: b.stage.clone(),
            });
        }
    }
    if x.iter().all(Option::is_some) {
        let stages: Vec<_> = x.iter().flatten().map(|s| s.stage.clone()).collect();
        if let Some(b) = ab::select_full_bonus(d, &stages)? {
            bonuses.push((
                eb::BuildSource {
                    set_id: d.id.clone(),
                    piece_id: None,
                    stage: b.stage.clone(),
                    threshold: Some(b.required_pieces),
                    pair: None,
                },
                b.effects.as_slice(),
            ));
            mechanical.push(EffectiveBonus {
                threshold: 8,
                pair: None,
                stage: b.stage.clone(),
            });
        }
    }
    let pieces = x.iter().flatten().map(|s| {
        (
            s.piece_id.clone(),
            s.stage.clone(),
            d.piece_stats_at(&s.piece_id, &s.stage)
                .expect("validated candidate")
                .to_vec(),
        )
    });
    Ok((
        local_entries(&d.id, owner, pieces, bonuses, stats)?,
        mechanical,
    ))
}
fn fold(atoms: Vec<Atom>, rank: Option<&super::rank::RankPlan>) -> Vec<Atom> {
    let mut groups: BTreeMap<(u8, ContributionVector, LocalMechanical), Atom> = BTreeMap::new();
    for mut a in atoms {
        let key = (a.mask, a.vector.clone(), a.mechanical.clone());
        if let Some(old) = groups.get_mut(&key) {
            for (old, n) in old.magnitude.iter_mut().zip(&a.magnitude) {
                *old = (*old).max(*n)
            }
            old.members.append(&mut a.members);
            if let Some(rank) = rank {
                rank.merge(&mut old.sort, &a.sort)
            }
        } else {
            groups.insert(key, a);
        }
    }
    let key = |m: &Vec<(usize, Selection)>| {
        m.iter()
            .map(|(slot, s)| format!("{slot}:{}", s.key()))
            .collect::<Vec<_>>()
    };
    let mut out: Vec<_> = groups.into_values().collect();
    for a in &mut out {
        a.members.sort_by_cached_key(&key)
    }
    out.sort_by_cached_key(|a| key(&a.members[0]));
    out
}
fn suffix(data: &mut DomainData) -> Result<()> {
    data.magnitude = vec![0; data.width];
    for atoms in &data.sets {
        for i in 0..data.width {
            data.magnitude[i] = data.magnitude[i]
                .checked_add(atoms.iter().map(|a| a.magnitude[i]).max().unwrap_or(0))
                .ok_or_else(|| {
                    error(
                        "UNSUPPORTED_PRECISION",
                        "Canonical magnitude envelope overflow",
                    )
                })?;
        }
    }
    let n = data.sets.len();
    data.suffix_min = vec![vec![0; data.width]; n + 1];
    data.suffix_max = data.suffix_min.clone();
    for s in (0..n).rev() {
        for c in 0..data.width {
            let min = data.sets[s]
                .iter()
                .map(|a| a.vector[c].units)
                .min()
                .unwrap_or(0)
                .min(0);
            let max = data.sets[s]
                .iter()
                .map(|a| a.vector[c].units)
                .max()
                .unwrap_or(0)
                .max(0);
            data.suffix_min[s][c] = data.suffix_min[s + 1][c]
                .checked_add(min)
                .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Envelope overflow"))?;
            data.suffix_max[s][c] = data.suffix_max[s + 1][c]
                .checked_add(max)
                .ok_or_else(|| error("UNSUPPORTED_PRECISION", "Envelope overflow"))?;
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_equipment(
    pool: &crate::equipment_pool::EquipmentPool,
    compositions: &[Vec<usize>],
    defs: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
    owner: &Actor,
    dims: &[Dimension],
    budget: &mut Budget,
    sort: Option<&super::rank::SortDims>,
) -> Result<Arc<DomainData>> {
    let mut compositions = crate::stat_maximum::normalize_compositions(compositions)
        .map_err(|e| error("INVALID_SCOPE", e.to_string()))?;
    let all = crate::equipment_generator::possible_compositions(defs.len());
    if all.iter().all(|c| compositions.contains(c)) {
        compositions.clear()
    }
    let mut normalized = BTreeMap::new();
    for s in &pool.candidates {
        budget.step(0)?;
        let d = defs
            .iter()
            .find(|d| d.id == s.set_id)
            .ok_or_else(|| error("INVALID_POOL", "Unknown Equipment set"))?;
        let p = d
            .pieces
            .iter()
            .find(|p| p.id == s.piece_id)
            .ok_or_else(|| error("INVALID_POOL", "Unknown Equipment piece"))?;
        eb::check_equipment_selection(p.slot, s, defs)
            .map_err(|e| error("INVALID_POOL", format!("{e:?}")))?;
        if p.slot == EquipmentSlot::Weapon
            && p.weapon_kind.is_some_and(|k| {
                crate::weapon_compatibility(owner.combat_type, k)
                    != crate::WeaponCompatibility::Compatible
            })
        {
            continue;
        }
        normalized.insert(
            (
                s.set_id.clone(),
                s.piece_id.clone(),
                eb::equipment_stage_rank(&s.stage)?,
            ),
            (p.slot, s.clone()),
        );
    }
    let mut data = DomainData {
        sets: vec![],
        set_ids: vec![],
        equipment: true,
        full: 63,
        compositions,
        width: dims.len(),
        suffix_min: vec![],
        suffix_max: vec![],
        magnitude: vec![],
        sort_error: None,
    };
    for d in defs {
        let options: Vec<Vec<_>> = E_SLOTS
            .iter()
            .map(|slot| {
                normalized
                    .values()
                    .filter(|(p, s)| p == slot && s.set_id == d.id)
                    .map(|(_, s)| s.clone())
                    .collect()
            })
            .collect();
        if options.iter().all(Vec::is_empty) {
            continue;
        }
        struct Local<'a> {
            d: &'a EquipmentSetDefinition,
            stats: &'a StatCatalogue,
            owner: &'a Actor,
            dims: &'a [Dimension],
            options: &'a [Vec<EquipmentSelection>],
            budget: &'a mut Budget,
            atoms: Vec<Atom>,
            compositions: &'a [Vec<usize>],
            sort: Option<&'a super::rank::SortDims>,
            sort_error: Option<String>,
        }
        impl Local<'_> {
            fn walk(
                &mut self,
                depth: usize,
                x: &mut Vec<Option<EquipmentSelection>>,
            ) -> Result<()> {
                self.budget.step(0)?;
                if depth == 6 {
                    let mask = x
                        .iter()
                        .enumerate()
                        .fold(0u8, |m, (i, s)| m | if s.is_some() { 1 << i } else { 0 });
                    let pieces = mask.count_ones() as usize;
                    if pieces == 0
                        || (!self.compositions.is_empty()
                            && !self.compositions.iter().any(|c| c.contains(&pieces)))
                    {
                        return Ok(());
                    }
                    let (ledger, bonuses) = equipment_local(self.d, x, self.owner, self.stats)?;
                    let (vector, magnitude) = super::projection::project_bounded(
                        self.dims,
                        ledger.iter().map(|b| &b.entry),
                    )?;
                    let mechanical = LocalMechanical {
                        set_id: self.d.id.clone(),
                        pieces,
                        slots: None,
                        bonuses,
                    };
                    let members = vec![
                        x.iter()
                            .enumerate()
                            .filter_map(|(i, s)| s.clone().map(|s| (i, Selection::Equipment(s))))
                            .collect(),
                    ];
                    let sort = match self.sort {
                        None => vec![],
                        Some(sort) => vec![match sort.project(ledger.iter().map(|b| &b.entry)) {
                            Ok(c) => c,
                            Err(e) => {
                                self.sort_error.get_or_insert(e.message);
                                super::rank::Cand::ZERO
                            }
                        }],
                    };
                    self.budget
                        .memory((self.atoms.len() + 1).saturating_mul(self.dims.len() + 9))?;
                    self.budget.step(1)?;
                    self.atoms.push(Atom {
                        mask,
                        vector,
                        magnitude,
                        mechanical,
                        members,
                        sort,
                    });
                    return Ok(());
                }
                x[depth] = None;
                self.walk(depth + 1, x)?;
                for s in &self.options[depth] {
                    x[depth] = Some(s.clone());
                    self.walk(depth + 1, x)?
                }
                x[depth] = None;
                Ok(())
            }
        }
        let mut local = Local {
            d,
            stats,
            owner,
            dims,
            options: &options,
            budget,
            atoms: vec![],
            compositions: &data.compositions,
            sort,
            sort_error: None,
        };
        local.walk(0, &mut vec![None; 6])?;
        if data.sort_error.is_none() {
            data.sort_error = local.sort_error.take();
        }
        data.set_ids.push(d.id.clone());
        data.sets.push(fold(local.atoms, sort.map(|s| &s.plan)));
    }
    suffix(&mut data)?;
    Ok(Arc::new(data))
}
pub(crate) struct AccessoryDomainScope {
    pub scope: AccessorySearchScope,
    pub source: ContributionSource,
    pub relevance: Relevance,
    /// The directions `Relevance::EverySetContributes` reads, when they are not the projected
    /// dimensions themselves (Find Maximum projects its objective and reads the form's criteria).
    pub relevance_dims: Option<Vec<Dimension>>,
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_accessories(
    pool: &crate::accessory_pool::AccessoryPool,
    scope: AccessoryDomainScope,
    defs: &[&AccessorySetDefinition],
    stats: &StatCatalogue,
    owner: &Actor,
    dims: &[Dimension],
    budget: &mut Budget,
    sort: Option<&super::rank::SortDims>,
) -> Result<Arc<DomainData>> {
    let AccessoryDomainScope {
        scope,
        source,
        relevance: rule,
        relevance_dims,
    } = scope;
    let relevance_dims: &[Dimension] = relevance_dims.as_deref().unwrap_or(dims);
    let mut normalized = BTreeMap::new();
    for s in &pool.candidates {
        budget.step(0)?;
        let d = defs
            .iter()
            .find(|d| d.id == s.set_id)
            .ok_or_else(|| error("INVALID_POOL", "Unknown Accessory set"))?;
        let p = d
            .pieces
            .iter()
            .find(|p| p.id == s.piece_id)
            .ok_or_else(|| error("INVALID_POOL", "Unknown Accessory piece"))?;
        ab::check_accessory_selection(p.slot, s, defs)
            .map_err(|e| error("INVALID_POOL", format!("{e:?}")))?;
        let position = ab::accessory_progression(d)?
            .stages
            .iter()
            .position(|stage| stage == &s.stage)
            .unwrap();
        normalized.insert(
            (s.set_id.clone(), s.piece_id.clone(), position),
            (p.slot, s.clone()),
        );
    }
    if relevance_dims.is_empty() && rule == Relevance::EverySetContributes {
        return Err(error(
            "INVALID_SCOPE",
            "Every set contributes needs criteria",
        ));
    }
    let mut data = DomainData {
        sets: vec![],
        set_ids: vec![],
        equipment: false,
        full: 255,
        compositions: vec![],
        width: dims.len(),
        suffix_min: vec![],
        suffix_max: vec![],
        magnitude: vec![],
        sort_error: None,
    };
    for d in defs {
        ab::check_canonical_pair_bonuses(d)?;
        let options: Vec<Vec<_>> = A_SLOTS
            .iter()
            .map(|slot| {
                normalized
                    .values()
                    .filter(|(p, s)| p == slot && s.set_id == d.id)
                    .map(|(_, s)| s.clone())
                    .collect()
            })
            .collect();
        if options.iter().all(Vec::is_empty) {
            continue;
        }
        struct Local<'a> {
            d: &'a AccessorySetDefinition,
            stats: &'a StatCatalogue,
            owner: &'a Actor,
            dims: &'a [Dimension],
            options: &'a [Vec<AccessorySelection>],
            budget: &'a mut Budget,
            atoms: Vec<Atom>,
            scope: AccessorySearchScope,
            source: ContributionSource,
            rule: Relevance,
            relevance_dims: &'a [Dimension],
            sort: Option<&'a super::rank::SortDims>,
            sort_error: Option<String>,
        }
        impl Local<'_> {
            fn walk(
                &mut self,
                depth: usize,
                x: &mut Vec<Option<AccessorySelection>>,
            ) -> Result<()> {
                self.budget.step(0)?;
                if depth == 8 {
                    let mask = x
                        .iter()
                        .enumerate()
                        .fold(0u8, |m, (i, s)| m | if s.is_some() { 1 << i } else { 0 });
                    if mask == 0 {
                        return Ok(());
                    }
                    if self.scope == AccessorySearchScope::ActivePairs {
                        for i in 0..4 {
                            let p = (mask >> (2 * i)) & 3;
                            if p != 0 && p != 3 {
                                return Ok(());
                            }
                            if p == 3
                                && ab::select_pair_bonus(
                                    self.d,
                                    ACCESSORY_PAIRS[i].1,
                                    &[
                                        x[2 * i].as_ref().unwrap().stage.clone(),
                                        x[2 * i + 1].as_ref().unwrap().stage.clone(),
                                    ],
                                )?
                                .is_none()
                            {
                                return Ok(());
                            }
                        }
                    }
                    let (ledger, bonuses) = accessory_local(self.d, x, self.owner, self.stats)?;
                    if self.rule == Relevance::EverySetContributes
                        && !relevance(self.relevance_dims, &ledger, self.source)?
                    {
                        return Ok(());
                    }
                    let (vector, magnitude) = super::projection::project_bounded(
                        self.dims,
                        ledger
                            .iter()
                            .filter(|b| {
                                self.source == ContributionSource::TotalAccessory
                                    || b.source.piece_id.is_none()
                            })
                            .map(|b| &b.entry),
                    )?;
                    let mechanical = LocalMechanical {
                        set_id: self.d.id.clone(),
                        pieces: mask.count_ones() as usize,
                        slots: Some(mask),
                        bonuses,
                    };
                    let members = vec![
                        x.iter()
                            .enumerate()
                            .filter_map(|(i, s)| s.clone().map(|s| (i, Selection::Accessory(s))))
                            .collect(),
                    ];
                    let sort = match self.sort {
                        None => vec![],
                        Some(sort) => vec![match sort.project(
                            ledger
                                .iter()
                                .filter(|b| {
                                    self.source == ContributionSource::TotalAccessory
                                        || b.source.piece_id.is_none()
                                })
                                .map(|b| &b.entry),
                        ) {
                            Ok(c) => c,
                            Err(e) => {
                                self.sort_error.get_or_insert(e.message);
                                super::rank::Cand::ZERO
                            }
                        }],
                    };
                    self.budget
                        .memory((self.atoms.len() + 1).saturating_mul(self.dims.len() + 9))?;
                    self.budget.step(1)?;
                    self.atoms.push(Atom {
                        mask,
                        vector,
                        magnitude,
                        mechanical,
                        members,
                        sort,
                    });
                    return Ok(());
                }
                x[depth] = None;
                self.walk(depth + 1, x)?;
                for s in &self.options[depth] {
                    x[depth] = Some(s.clone());
                    self.walk(depth + 1, x)?
                }
                x[depth] = None;
                Ok(())
            }
        }
        let mut local = Local {
            d,
            stats,
            owner,
            dims,
            options: &options,
            budget,
            atoms: vec![],
            scope,
            source,
            rule,
            relevance_dims,
            sort,
            sort_error: None,
        };
        local.walk(0, &mut vec![None; 8])?;
        if data.sort_error.is_none() {
            data.sort_error = local.sort_error.take();
        }
        data.set_ids.push(d.id.clone());
        data.sets.push(fold(local.atoms, sort.map(|s| &s.plan)));
    }
    suffix(&mut data)?;
    Ok(Arc::new(data))
}
#[derive(Clone)]
pub(crate) struct DistributionEntry {
    pub count: BigCount,
    pub first: Vec<usize>,
}
fn coarse_choices(atoms: &[Atom]) -> BTreeMap<(u8, ContributionVector), (&Atom, BigCount, usize)> {
    let mut coarse: BTreeMap<(u8, ContributionVector), (&Atom, BigCount, usize)> = BTreeMap::new();
    for (i, a) in atoms.iter().enumerate() {
        let e = coarse
            .entry((a.mask, a.vector.clone()))
            .or_insert((a, BigCount::zero(), i + 1));
        e.1.add(&BigCount::from_usize(a.members.len()));
        e.2 = e.2.min(i + 1);
    }
    coarse
}

pub(crate) fn distribution(
    data: &DomainData,
    budget: &mut Budget,
) -> Result<BTreeMap<ContributionVector, DistributionEntry>> {
    let mut dp = HashMap::from([(
        data.initial(),
        DistributionEntry {
            count: BigCount::one(),
            first: vec![],
        },
    )]);
    for atoms in &data.sets {
        let coarse = coarse_choices(atoms);
        let mut next = HashMap::<State, DistributionEntry>::new();
        let previous_units = dp.len();
        for (s, p) in dp {
            let mut first = p.first.clone();
            first.push(0);
            merge(&mut next, s.clone(), p.count.clone(), first, budget)?;
            for (a, n, index) in coarse.values() {
                let Some(after) = data.after(&s, a)? else {
                    continue;
                };
                budget.step(2)?;
                let mut first = p.first.clone();
                first.push(*index);
                merge(&mut next, after, p.count.product(n), first, budget)?;
                budget.memory(previous_units.saturating_add(next.len()))?;
            }
        }
        dp = next;
    }
    let mut result: BTreeMap<ContributionVector, DistributionEntry> = BTreeMap::new();
    for (s, p) in dp {
        if !data.final_state(&s) {
            continue;
        }
        let e = result.entry(s.vector).or_insert(DistributionEntry {
            count: BigCount::zero(),
            first: p.first.clone(),
        });
        e.count.add(&p.count);
        e.first = e.first.clone().min(p.first);
    }
    Ok(result)
}
/// Cold path for a single context whose DP frontier cannot fit even after cache
/// eviction. Only the current row and its successors pass through Rust memory.
/// SQLite's private temporary database is removed when the connection closes.
pub(super) fn distribution_with_spill(
    data: &DomainData,
    budget: &mut Budget,
    allow_spill: bool,
) -> Result<BTreeMap<ContributionVector, DistributionEntry>> {
    match distribution(data, budget) {
        Err(err) if allow_spill && err.code == "MEMORY_LIMIT" => spill::distribution(data, budget),
        result => result,
    }
}

fn merge(
    dp: &mut HashMap<State, DistributionEntry>,
    key: State,
    count: BigCount,
    first: Vec<usize>,
    budget: &mut Budget,
) -> Result<()> {
    if let Some(old) = dp.get_mut(&key) {
        old.count.add(&count);
        if first < old.first {
            old.first = first
        }
    } else {
        budget.memory(dp.len() + 1)?;
        budget.step(1)?;
        dp.insert(key, DistributionEntry { count, first });
    }
    Ok(())
}
