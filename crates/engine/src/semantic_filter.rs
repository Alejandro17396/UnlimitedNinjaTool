//! Semantic filtering (M5D). It answers "which EXISTING sets have property X?": each Equipment or
//! Accessory set definition is evaluated on its own, per registered stage. Nothing here combines
//! pieces or bonuses of different sets and nothing searches combinations (this is not an optimizer).
//!
//! Only contributions that the static engine itself treats as static take part: the bonus effects
//! are run through `grant_effects` (the same path the manual builders use), so triggers, chance,
//! conditions, lifetimes, unsupported timing/extensions and the like are excluded exactly as they
//! are excluded from the builders' ledger. Effects aimed at anyone but the wearer are
//! context-dependent there and are ignored here too. Compatible contributions are grouped with
//! `summarize`, the builders' Static Summary rule (same recipient, stat, operation, stacking rule
//! and cap policy). Piece stats are never part of a set query.
use super::accessory_build::{accessory_progression, recorded_full_bonus, recorded_pair_bonus};
use super::equipment_build::{
    BuildContribution, BuildSource, EQUIPMENT_THRESHOLDS, Wearer, available_stages, grant_effects,
    recorded_set_bonus, summarize, unbound_wearer,
};
use super::*;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Comparator {
    Gte,
    Lte,
    Eq,
    Gt,
    Lt,
}
impl Comparator {
    /// Tolerates floating-point noise from summing decimal bonuses.
    pub fn holds(self, calculated: f64, required: f64) -> bool {
        let epsilon = 1e-9 * required.abs().max(calculated.abs()).max(1.0);
        match self {
            Comparator::Gte => calculated >= required - epsilon,
            Comparator::Lte => calculated <= required + epsilon,
            Comparator::Eq => (calculated - required).abs() <= epsilon,
            Comparator::Gt => calculated > required + epsilon,
            Comparator::Lt => calculated < required - epsilon,
        }
    }
    pub fn symbol(self) -> &'static str {
        match self {
            Comparator::Gte => ">=",
            Comparator::Lte => "<=",
            Comparator::Eq => "=",
            Comparator::Gt => ">",
            Comparator::Lt => "<",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MatchMode {
    All,
    Any,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Aggregation {
    BonusOnly,
    Cumulative,
}

/// Class of a contribution that may be summed with others: the Static Summary grouping key
/// (minus stat and recipient). Flat, percentage points and differing cap/stacking never merge.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ContributionKind {
    pub operation: Operation,
    pub stacking_rule: Option<String>,
    pub cap_policy: Option<CapPolicy>,
}
impl ContributionKind {
    pub(crate) fn of(entry: &LedgerEntry) -> Self {
        Self {
            operation: entry.operation,
            stacking_rule: entry.stacking_rule.clone(),
            cap_policy: entry.cap_policy,
        }
    }
    /// Opaque, stable identifier used by queries.
    pub fn id(&self) -> String {
        let operation = match self.operation {
            Operation::AddFlat => "ADD_FLAT",
            Operation::AddPercentPoints => "ADD_PERCENT_POINTS",
            Operation::ReducePercentPoints => "REDUCE_PERCENT_POINTS",
            Operation::MultiplyCurrent => "MULTIPLY_CURRENT",
        };
        let mut id = operation.to_string();
        if let Some(stacking) = &self.stacking_rule {
            id.push_str(&format!("|{stacking}"));
        }
        if let Some(cap) = self.cap_policy {
            id.push_str(match cap {
                CapPolicy::NormalCap => "|NORMAL_CAP",
                CapPolicy::CanExceedCap => "|CAN_EXCEED_CAP",
            });
        }
        id
    }
}
/// Only additive contributions have a meaningful sum. Multipliers keep their order in the ledger
/// and unknown stacking is never assumed additive, so neither is queryable.
pub(crate) fn aggregable(entry: &LedgerEntry) -> bool {
    entry.operation != Operation::MultiplyCurrent
        && entry
            .stacking_rule
            .as_deref()
            .is_none_or(|s| s == "ADDITIVE")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub stat_id: StatId,
    /// Contribution type (`ContributionKind::id`); required only when the stat has several.
    #[serde(default)]
    pub kind: Option<String>,
    pub comparator: Comparator,
    pub value: f64,
}
/// One static contribution that took part in a total.
#[derive(Debug, Clone, Serialize)]
pub struct ContributionPart {
    pub source: BuildSource,
    pub effect_id: Option<EffectId>,
    pub value: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct CriterionOutcome {
    pub criterion: Criterion,
    /// Resolved contribution type; absent when the content has no such contribution at all.
    pub kind: Option<ContributionKind>,
    /// Sum of the compatible contributions; absent when the scope has none (never matches).
    pub calculated: Option<f64>,
    pub matched: bool,
    pub parts: Vec<ContributionPart>,
}
#[derive(Debug, Clone, Serialize)]
pub struct StageOutcome {
    pub stage: Stage,
    /// False when the stage does not record every bonus the scope needs; it then never matches.
    pub evaluable: bool,
    pub missing: Vec<String>,
    pub matched: bool,
    pub criteria: Vec<CriterionOutcome>,
    /// Effects of the scope's bonuses that were not counted because they are not static.
    pub ignored_effects: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct SetOutcome {
    pub set_id: ContentId,
    pub stages: Vec<StageOutcome>,
}
impl SetOutcome {
    pub fn matched_stages(&self) -> impl Iterator<Item = &StageOutcome> {
        self.stages.iter().filter(|s| s.matched)
    }
    pub fn matches(&self) -> bool {
        self.stages.iter().any(|s| s.matched)
    }
}

/// A bonus of the queried scope, with the provenance of its contributions.
struct ScopeBonus<'a> {
    source: BuildSource,
    effects: &'a [Effect],
}
struct Group {
    recipient: ActorId,
    stat: StatId,
    kind: ContributionKind,
    value: f64,
    parts: Vec<ContributionPart>,
}
/// What a criterion on `stat` totals for each recipient: the groups of the same contribution type
/// whose stat counts toward the requirement (`contribution_applies_to_requirement`) are added.
/// Read-only: no group is consumed, so every criterion sees the full ledger.
fn requirement_groups(groups: &[Group], stat: &str, kind: Option<&ContributionKind>) -> Vec<Group> {
    let mut result: Vec<Group> = vec![];
    for group in groups {
        if Some(&group.kind) != kind || !contribution_applies_to_requirement(&group.stat.0, stat) {
            continue;
        }
        match result.iter_mut().find(|g| g.recipient == group.recipient) {
            Some(total) => {
                total.value += group.value;
                total.parts.extend(group.parts.iter().cloned());
            }
            None => result.push(Group {
                recipient: group.recipient.clone(),
                stat: StatId(stat.to_string()),
                kind: group.kind.clone(),
                value: group.value,
                parts: group.parts.clone(),
            }),
        }
    }
    result
}

/// Static contributions of some bonuses, through the same rule as the builders' ledger.
fn static_contributions(
    owner_kind: &str,
    set_id: &ContentId,
    bonuses: &[ScopeBonus<'_>],
) -> (Vec<BuildContribution>, usize) {
    let owner = unbound_wearer(owner_kind);
    let mut out = EvaluationResult::default();
    let mut ledger = vec![];
    let mut conditional = vec![];
    for bonus in bonuses {
        grant_effects(
            set_id,
            Wearer::unbound(&owner),
            bonus.effects,
            &bonus.source,
            &mut out,
            &mut ledger,
            &mut conditional,
        );
    }
    ledger.retain(|c| aggregable(&c.entry));
    (ledger, conditional.len())
}
/// Groups by recipient first, then with the Static Summary rule, so contributions to different
/// recipients are never added together.
fn groups(ledger: &[BuildContribution]) -> Vec<Group> {
    let recipients: BTreeSet<&ActorId> = ledger.iter().map(|c| &c.entry.actor_id).collect();
    let mut result = vec![];
    for recipient in recipients {
        let own: Vec<BuildContribution> = ledger
            .iter()
            .filter(|c| &c.entry.actor_id == recipient)
            .cloned()
            .collect();
        for summary in summarize(&own) {
            let members = summary.ledger_indices.iter().map(|i| &own[*i]);
            result.push(Group {
                recipient: recipient.clone(),
                stat: summary.stat_id.clone(),
                kind: ContributionKind {
                    operation: summary.operation,
                    stacking_rule: summary.stacking_rule.clone(),
                    cap_policy: summary.cap_policy,
                },
                value: summary.value,
                parts: members
                    .map(|c| ContributionPart {
                        source: c.source.clone(),
                        effect_id: c.entry.source_effect_id.clone(),
                        value: c.entry.value,
                    })
                    .collect(),
            });
        }
    }
    result
}

pub(crate) type Kinds = BTreeMap<StatId, BTreeSet<ContributionKind>>;
fn collect_kinds(kinds: &mut Kinds, ledger: &[BuildContribution]) {
    collect_entry_kinds(kinds, ledger.iter().map(|c| &c.entry));
}
pub(crate) fn collect_entry_kinds<'a>(
    kinds: &mut Kinds,
    entries: impl Iterator<Item = &'a LedgerEntry>,
) {
    for e in entries {
        kinds
            .entry(e.stat_id.clone())
            .or_default()
            .insert(ContributionKind::of(e));
    }
}
/// Every stat/contribution type that at least one recorded bonus contributes statically.
pub fn equipment_contribution_kinds(definitions: &[&EquipmentSetDefinition]) -> Result<Kinds> {
    let mut kinds = Kinds::new();
    for d in definitions {
        for stage in available_stages(d)? {
            for threshold in EQUIPMENT_THRESHOLDS {
                if let Some(b) = recorded_set_bonus(d, threshold, &stage) {
                    let bonus = ScopeBonus {
                        source: equipment_source(&d.id, &stage, threshold),
                        effects: &b.effects,
                    };
                    collect_kinds(
                        &mut kinds,
                        &static_contributions("equipment", &d.id, &[bonus]).0,
                    );
                }
            }
        }
    }
    Ok(kinds)
}
pub fn accessory_contribution_kinds(definitions: &[&AccessorySetDefinition]) -> Result<Kinds> {
    let mut kinds = Kinds::new();
    for d in definitions {
        for stage in accessory_progression(d)?.stages {
            let all =
                accessory_bonuses(d, &stage, AccessoryScope::FullSet, Aggregation::Cumulative);
            for bonus in all.bonuses {
                collect_kinds(
                    &mut kinds,
                    &static_contributions("accessory", &d.id, &[bonus]).0,
                );
            }
        }
    }
    Ok(kinds)
}

/// Whether one aggregable contribution (its stat and contribution type) takes part in the total of
/// a criterion on `required` with contribution type `kind`. The single applicability rule the
/// generators' tallies and outcomes share with the filters; it only reads, so one contribution can
/// serve any number of criteria without being consumed.
pub(crate) fn counts_toward(
    contribution_stat: &StatId,
    contribution_kind: &ContributionKind,
    required: &StatId,
    kind: Option<&ContributionKind>,
) -> bool {
    kind == Some(contribution_kind)
        && contribution_applies_to_requirement(&contribution_stat.0, &required.0)
}

/// The contribution types a requirement on each stat can be compared against: the stat's own and
/// those of the generic stats that count toward it (`Attack` also feeds Physical and Strategy
/// Attack requirements). Every stat keeps its own entry, so nothing else changes.
pub fn requirement_kinds(kinds: &Kinds) -> Kinds {
    let mut result = Kinds::new();
    for (stat, list) in kinds {
        for served in requirement_stats_served_by(&stat.0) {
            result
                .entry(StatId(served.to_string()))
                .or_default()
                .extend(list.iter().cloned());
        }
    }
    result
}

pub(crate) fn resolve_kind(
    kinds: &Kinds,
    criterion: &Criterion,
    stats: &StatCatalogue,
) -> Result<Option<ContributionKind>> {
    let stat = StatId(canonical_stat_id(&criterion.stat_id.0).to_string());
    if !stats.stats.iter().any(|s| s.id == stat) {
        return Err(invalid(format!("Unknown stat {}", criterion.stat_id)));
    }
    let available = requirement_kinds(kinds).remove(&stat);
    match (&criterion.kind, available) {
        // An unnamed type keeps resolving to the stat's own single type, as before generic stats
        // counted toward it; only a stat with no single own type takes the pooled ones.
        (None, Some(_)) if kinds.get(&stat).is_some_and(|own| own.len() == 1) => {
            Ok(kinds[&stat].iter().next().cloned())
        }
        (_, None) => Ok(None),
        (Some(id), Some(list)) => list
            .iter()
            .find(|k| k.id() == *id)
            .cloned()
            .map(Some)
            .ok_or_else(|| invalid(format!("Unknown contribution type {id} for {stat}"))),
        (None, Some(list)) if list.len() == 1 => Ok(list.into_iter().next()),
        (None, Some(_)) => Err(invalid(format!(
            "{stat} has several contribution types; the criterion must name one"
        ))),
    }
}
/// Shared query validation: a query needs criteria with finite values.
pub(crate) fn validate(criteria: &[Criterion]) -> Result<()> {
    if criteria.is_empty() {
        return Err(invalid("A semantic query needs at least one criterion"));
    }
    if criteria.iter().any(|c| !c.value.is_finite()) {
        return Err(invalid("Criterion values must be finite numbers"));
    }
    Ok(())
}

fn evaluate_stage(
    owner_kind: &str,
    set_id: &ContentId,
    stage: &Stage,
    scope: ScopeBonuses<'_>,
    criteria: &[(Criterion, Option<ContributionKind>)],
    mode: MatchMode,
) -> StageOutcome {
    if !scope.missing.is_empty() {
        return StageOutcome {
            stage: stage.clone(),
            evaluable: false,
            missing: scope.missing,
            matched: false,
            criteria: vec![],
            ignored_effects: 0,
        };
    }
    let (ledger, ignored_effects) = static_contributions(owner_kind, set_id, &scope.bonuses);
    let groups = groups(&ledger);
    let outcomes: Vec<CriterionOutcome> = criteria
        .iter()
        .map(|(criterion, kind)| {
            let stat = canonical_stat_id(&criterion.stat_id.0);
            let candidates = requirement_groups(&groups, stat, kind.as_ref());
            let chosen = candidates
                .iter()
                .find(|g| criterion.comparator.holds(g.value, criterion.value))
                .or(candidates.first());
            CriterionOutcome {
                criterion: criterion.clone(),
                kind: kind.clone(),
                calculated: chosen.map(|g| g.value),
                matched: chosen
                    .is_some_and(|g| criterion.comparator.holds(g.value, criterion.value)),
                parts: chosen.map(|g| g.parts.clone()).unwrap_or_default(),
            }
        })
        .collect();
    let matched = match mode {
        MatchMode::All => outcomes.iter().all(|o| o.matched),
        MatchMode::Any => outcomes.iter().any(|o| o.matched),
    };
    StageOutcome {
        stage: stage.clone(),
        evaluable: true,
        missing: vec![],
        matched,
        criteria: outcomes,
        ignored_effects,
    }
}
struct ScopeBonuses<'a> {
    bonuses: Vec<ScopeBonus<'a>>,
    /// Bonuses the scope needs but the stage does not record; stages are never interpolated.
    missing: Vec<String>,
}

fn equipment_source(set_id: &ContentId, stage: &Stage, threshold: usize) -> BuildSource {
    BuildSource {
        set_id: set_id.clone(),
        stage: stage.clone(),
        piece_id: None,
        threshold: Some(threshold),
        pair: None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquipmentSemanticQuery {
    /// 2, 4 or 6: the threshold of ONE Equipment set.
    pub threshold: usize,
    pub aggregation: Aggregation,
    /// Exact registered stage; absent means every registered stage, each evaluated on its own.
    #[serde(default)]
    pub stage: Option<Stage>,
    pub match_mode: MatchMode,
    pub criteria: Vec<Criterion>,
}
/// Bonuses of one Equipment set at one exact stage: the threshold's own bonus, plus every lower
/// threshold's when cumulative (the 2-piece scope is the same either way).
fn equipment_bonuses<'a>(
    d: &'a EquipmentSetDefinition,
    stage: &Stage,
    threshold: usize,
    aggregation: Aggregation,
) -> ScopeBonuses<'a> {
    let wanted: Vec<usize> = EQUIPMENT_THRESHOLDS
        .into_iter()
        .filter(|t| match aggregation {
            Aggregation::BonusOnly => *t == threshold,
            Aggregation::Cumulative => *t <= threshold,
        })
        .collect();
    let mut scope = ScopeBonuses {
        bonuses: vec![],
        missing: vec![],
    };
    for t in wanted {
        match recorded_set_bonus(d, t, stage) {
            Some(b) => scope.bonuses.push(ScopeBonus {
                source: equipment_source(&d.id, stage, t),
                effects: &b.effects,
            }),
            None => scope.missing.push(format!("{t}-piece bonus")),
        }
    }
    scope
}
/// Evaluates every Equipment set on its own. No piece or bonus of one set ever meets another.
pub fn semantic_filter_equipment(
    query: &EquipmentSemanticQuery,
    definitions: &[&EquipmentSetDefinition],
    stats: &StatCatalogue,
) -> Result<Vec<SetOutcome>> {
    if !EQUIPMENT_THRESHOLDS.contains(&query.threshold) {
        return Err(invalid("Unsupported equipment threshold"));
    }
    validate(&query.criteria)?;
    let kinds = equipment_contribution_kinds(definitions)?;
    let criteria = resolve_criteria(&kinds, &query.criteria, stats)?;
    let mut result = vec![];
    for d in definitions {
        let mut stages = vec![];
        for stage in available_stages(d)? {
            if query.stage.as_ref().is_some_and(|wanted| *wanted != stage) {
                continue;
            }
            let scope = equipment_bonuses(d, &stage, query.threshold, query.aggregation);
            stages.push(evaluate_stage(
                "equipment",
                &d.id,
                &stage,
                scope,
                &criteria,
                query.match_mode,
            ));
        }
        result.push(SetOutcome {
            set_id: d.id.clone(),
            stages,
        });
    }
    Ok(result)
}
fn resolve_criteria(
    kinds: &Kinds,
    criteria: &[Criterion],
    stats: &StatCatalogue,
) -> Result<Vec<(Criterion, Option<ContributionKind>)>> {
    criteria
        .iter()
        .map(|c| Ok((c.clone(), resolve_kind(kinds, c, stats)?)))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccessoryScope {
    Force,
    Chakra,
    Agility,
    Power,
    FullSet,
}
impl AccessoryScope {
    fn family(self) -> Option<AttributeFamily> {
        match self {
            AccessoryScope::Force => Some(AttributeFamily::Force),
            AccessoryScope::Chakra => Some(AttributeFamily::Chakra),
            AccessoryScope::Agility => Some(AttributeFamily::Agility),
            AccessoryScope::Power => Some(AttributeFamily::Power),
            AccessoryScope::FullSet => None,
        }
    }
    /// The slots a pair scope stands for, from the canonical pairs (ADR-007). Absent for the full set.
    pub fn slots(self) -> Option<[AccessorySlot; 2]> {
        let family = self.family()?;
        ACCESSORY_PAIRS
            .iter()
            .find(|(f, _)| *f == family)
            .map(|(_, slots)| *slots)
    }
}
/// Which pieces of a matching set the Library projects. It never changes what matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Projection {
    /// Only the two pieces of the pair that was queried.
    #[default]
    MatchingPair,
    /// All eight pieces of the set whose pair matched.
    EntireMatchingSet,
}
/// One independent search for candidates of one zone of the Accessory loadout: its own scope,
/// stage, criteria and ALL/ANY. A query holds at most one group per scope.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessoryFilterGroup {
    pub scope: AccessoryScope,
    /// Only meaningful for the full set; a pair scope always reads that pair's bonus.
    pub aggregation: Aggregation,
    #[serde(default)]
    pub stage: Option<Stage>,
    pub match_mode: MatchMode,
    pub criteria: Vec<Criterion>,
    /// Pair scopes only; a full set always projects its eight pieces.
    #[serde(default)]
    pub projection: Projection,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessorySemanticQuery {
    pub groups: Vec<AccessoryFilterGroup>,
}
/// Result of one filter group: the semantic matches and, separately, the pieces they project.
#[derive(Debug, Clone, Serialize)]
pub struct GroupOutcome {
    pub scope: AccessoryScope,
    /// The aggregation actually applied (a pair reads one bonus).
    pub aggregation: Aggregation,
    /// The projection actually applied (a full set always projects the whole set).
    pub projection: Projection,
    pub sets: Vec<SetOutcome>,
    /// Candidate pieces of every matching set, in the set's piece order.
    pub pieces: BTreeMap<ContentId, Vec<PieceId>>,
}
/// Why a piece is a candidate: one entry per filter group that projects it.
#[derive(Debug, Clone, Serialize)]
pub struct PieceReason {
    pub scope: AccessoryScope,
    pub stages: Vec<Stage>,
}
#[derive(Debug, Clone, Serialize)]
pub struct CandidatePiece {
    pub set_id: ContentId,
    pub piece_id: PieceId,
    pub reasons: Vec<PieceReason>,
}
/// Union of the groups' projections. A piece is identified by set and piece id, appears once,
/// and keeps every reason that made it a candidate. No group constrains another.
pub fn candidate_pieces(groups: &[GroupOutcome]) -> Vec<CandidatePiece> {
    let mut result: Vec<CandidatePiece> = vec![];
    for group in groups {
        for set in group.sets.iter().filter(|s| s.matches()) {
            let stages: Vec<Stage> = set.matched_stages().map(|s| s.stage.clone()).collect();
            for piece in group.pieces.get(&set.set_id).into_iter().flatten() {
                let reason = PieceReason {
                    scope: group.scope,
                    stages: stages.clone(),
                };
                match result
                    .iter_mut()
                    .find(|c| c.set_id == set.set_id && c.piece_id == *piece)
                {
                    Some(existing) => existing.reasons.push(reason),
                    None => result.push(CandidatePiece {
                        set_id: set.set_id.clone(),
                        piece_id: piece.clone(),
                        reasons: vec![reason],
                    }),
                }
            }
        }
    }
    result
}
/// Pair: that pair's bonus. Full set: the 8-piece bonus, plus the four pairs when cumulative.
fn accessory_bonuses<'a>(
    d: &'a AccessorySetDefinition,
    stage: &Stage,
    scope: AccessoryScope,
    aggregation: Aggregation,
) -> ScopeBonuses<'a> {
    let mut result = ScopeBonuses {
        bonuses: vec![],
        missing: vec![],
    };
    let full_set = scope == AccessoryScope::FullSet;
    for (family, slots) in ACCESSORY_PAIRS {
        let wanted = match scope.family() {
            Some(f) => f == family,
            None => aggregation == Aggregation::Cumulative,
        };
        if !wanted {
            continue;
        }
        match recorded_pair_bonus(d, slots, stage) {
            Some(b) => result.bonuses.push(ScopeBonus {
                source: BuildSource {
                    set_id: d.id.clone(),
                    stage: stage.clone(),
                    piece_id: None,
                    threshold: Some(2),
                    pair: Some(family),
                },
                effects: &b.effects,
            }),
            None => result.missing.push(format!("{family:?} pair bonus")),
        }
    }
    if full_set {
        match recorded_full_bonus(d, stage) {
            Some(b) => result.bonuses.push(ScopeBonus {
                source: BuildSource {
                    set_id: d.id.clone(),
                    stage: stage.clone(),
                    piece_id: None,
                    threshold: Some(b.required_pieces),
                    pair: None,
                },
                effects: &b.effects,
            }),
            None => result.missing.push("8-piece bonus".into()),
        }
    }
    result
}
/// Evaluates every Accessory set on its own, once per filter group. A pair never mixes pieces of
/// different sets and no group's result depends on another's.
pub fn semantic_filter_accessories(
    query: &AccessorySemanticQuery,
    definitions: &[&AccessorySetDefinition],
    stats: &StatCatalogue,
) -> Result<Vec<GroupOutcome>> {
    if query.groups.is_empty() {
        return Err(invalid("A semantic query needs at least one filter group"));
    }
    let mut seen = BTreeSet::new();
    for group in &query.groups {
        if !seen.insert(format!("{:?}", group.scope)) {
            return Err(invalid("A scope can have only one filter group"));
        }
        validate(&group.criteria)?;
    }
    let kinds = accessory_contribution_kinds(definitions)?;
    let mut outcomes = vec![];
    for group in &query.groups {
        let criteria = resolve_criteria(&kinds, &group.criteria, stats)?;
        let aggregation = if group.scope == AccessoryScope::FullSet {
            group.aggregation
        } else {
            Aggregation::BonusOnly
        };
        let projection = if group.scope == AccessoryScope::FullSet {
            Projection::EntireMatchingSet
        } else {
            group.projection
        };
        let mut sets = vec![];
        let mut pieces = BTreeMap::new();
        for d in definitions {
            let mut stages = vec![];
            for stage in accessory_progression(d)?.stages {
                if group.stage.as_ref().is_some_and(|wanted| *wanted != stage) {
                    continue;
                }
                let bonuses = accessory_bonuses(d, &stage, group.scope, aggregation);
                stages.push(evaluate_stage(
                    "accessory",
                    &d.id,
                    &stage,
                    bonuses,
                    &criteria,
                    group.match_mode,
                ));
            }
            let outcome = SetOutcome {
                set_id: d.id.clone(),
                stages,
            };
            if outcome.matches() {
                let slots = group.scope.slots();
                let projected = d
                    .pieces
                    .iter()
                    .filter(|p| match (projection, slots) {
                        (Projection::MatchingPair, Some(pair)) => pair.contains(&p.slot),
                        _ => true,
                    })
                    .map(|p| p.id.clone())
                    .collect();
                pieces.insert(d.id.clone(), projected);
            }
            sets.push(outcome);
        }
        outcomes.push(GroupOutcome {
            scope: group.scope,
            aggregation,
            projection,
            sets,
            pieces,
        });
    }
    Ok(outcomes)
}
