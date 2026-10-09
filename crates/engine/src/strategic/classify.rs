//! Signal classification: catalogue vocabulary (stat, mechanic, status) -> family, axis, role and
//! direction. These tables map *vocabulary*, never entities: membership of a profile is always
//! derived from each entity's structured effects. The mapping and its justification are the
//! signal matrix of docs/42 (from the Strategic Profiles analysis, §5).
use super::model::*;
use ChannelEvidence::{Applies as Y, DoesNotApply as N, Unknown as U};
use domain::*;
use serde::{Deserialize, Serialize};

/// A strategic axis. Each axis belongs to exactly one family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Axis {
    // Tanking (core)
    EnemyAtkDown,
    WeakenEnemyAtk,
    Def,
    Air,
    EnemyDrDown,
    Fdr,
    EnemyFdDown,
    FdReceivedDown,
    CritDef,
    SpecialDef,
    Shield,
    EnemyDotDown,
    Hp,
    Sustain,
    Aid,
    // Tanking (counters / capabilities)
    ResistIgnoreDef,
    PierceRes,
    ReflectRes,
    DebuffImmunity,
    ProtectionStatus,
    Heal,
    // Damage (core)
    Atk,
    EnemyDefDown,
    IgnoreDef,
    Dr,
    EnemyAirDown,
    Fd,
    EnemyFdrDown,
    EnemyFdReceivedUp,
    Crit,
    SpecialHit,
    Pierce,
    Dot,
    // Damage (counters / capabilities)
    AtkReductionResist,
    ShieldBypass,
    ProtectionBypass,
    AntiSustain,
    AntiAid,
    DirectHit,
    PierceHit,
    DotApplication,
    Dispel,
    // Control v1 = CC Support / Enablement
    CcRate,
    EnemyCcResDown,
    /// Structured CC application: listed, never scored in v1.
    CcApplication,
    // Anti-Control
    CcRes,
    EnemyCcRateDown,
    CcResSpecific,
    CcImmunity,
    CcFreeGrant,
    Cleanse,
    // Tempo (secondary)
    Speed,
    EnemySpeedDown,
    Punch,
    EnemyPunchDown,
    Fury,
    FuryReductionImmunity,
    // Out of every profile
    AtkDefAttribute,
    /// Statuses that forbid buffs, healing or fury (Painful Will, Heal Forbid, Weakened State's
    /// prevention...): never Control in v1.
    NegativeUtility,
    /// Any other status application; the stats it carries are their own atoms.
    StatusApplication,
    Cost,
    Unclassified,
}
use Axis::*;

impl Axis {
    pub fn family(self) -> SignalFamily {
        match self {
            EnemyAtkDown | WeakenEnemyAtk | Def | Air | EnemyDrDown | Fdr | EnemyFdDown
            | FdReceivedDown | CritDef | SpecialDef | Shield | EnemyDotDown | Hp | Sustain
            | Aid | ResistIgnoreDef | PierceRes | ReflectRes | DebuffImmunity
            | ProtectionStatus | Heal => SignalFamily::Tanking,
            Atk | EnemyDefDown | IgnoreDef | Dr | EnemyAirDown | Fd | EnemyFdrDown
            | EnemyFdReceivedUp | Crit | SpecialHit | Pierce | Dot | AtkReductionResist
            | ShieldBypass | ProtectionBypass | AntiSustain | AntiAid | DirectHit | PierceHit
            | DotApplication | Dispel => SignalFamily::Damage,
            CcRate | EnemyCcResDown | CcApplication => SignalFamily::Control,
            CcRes | EnemyCcRateDown | CcResSpecific | CcImmunity | CcFreeGrant | Cleanse => {
                SignalFamily::AntiControl
            }
            Speed | EnemySpeedDown | Punch | EnemyPunchDown | Fury | FuryReductionImmunity => {
                SignalFamily::Tempo
            }
            AtkDefAttribute => SignalFamily::Attribute,
            NegativeUtility | StatusApplication | Cost => SignalFamily::Utility,
            Unclassified => SignalFamily::Unclassified,
        }
    }
    pub fn role(self) -> AxisRole {
        match self {
            ResistIgnoreDef | PierceRes | ReflectRes | DebuffImmunity | AtkReductionResist
            | ShieldBypass | ProtectionBypass | AntiSustain | AntiAid | CcResSpecific
            | CcImmunity => AxisRole::Counter,
            ProtectionStatus | Heal | DirectHit | PierceHit | DotApplication | Dispel
            | CcApplication | CcFreeGrant | Cleanse => AxisRole::Capability,
            Speed | EnemySpeedDown | Punch | EnemyPunchDown | Fury | FuryReductionImmunity => {
                AxisRole::Secondary
            }
            AtkDefAttribute | NegativeUtility | StatusApplication | Cost => AxisRole::Utility,
            Unclassified => AxisRole::Unclassified,
            _ => AxisRole::Core,
        }
    }
    /// Damage channels the axis acts on (Excel formula + recorded rules). `None` for axes that are
    /// not channel-specific (HP, sustain, Aid: survivability on every channel) or not damage.
    /// Open questions stay `Unknown`: Weaken Enemy Attack vs DoT/Pierce (Q14), shields per source
    /// and vs Pierce (Q2, Q6).
    pub fn channels(self) -> Option<ChannelCoverage> {
        let c = |direct, dot, pierce| {
            Some(ChannelCoverage {
                direct,
                dot,
                pierce,
            })
        };
        match self {
            EnemyAtkDown | Atk => c(Y, Y, Y),
            WeakenEnemyAtk => c(Y, U, U),
            Def | Air | EnemyDrDown | Fdr | EnemyFdDown | FdReceivedDown | CritDef | SpecialDef
            | EnemyDefDown | IgnoreDef | Dr | EnemyAirDown | Fd | EnemyFdrDown
            | EnemyFdReceivedUp | Crit | SpecialHit | DirectHit => c(Y, N, N),
            Shield => c(U, U, U),
            EnemyDotDown | Dot | DotApplication => c(N, Y, N),
            PierceRes | Pierce | PierceHit => c(N, N, Y),
            ResistIgnoreDef => c(Y, N, N),
            _ => None,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            EnemyAtkDown => "Enemy Attack reduction",
            WeakenEnemyAtk => "Weaken Enemy Attack",
            Def => "Defense",
            Air => "Avoid Injury",
            EnemyDrDown => "Enemy Damage Rate reduction",
            Fdr => "Final Damage Reduction",
            EnemyFdDown => "Enemy Final Damage reduction",
            FdReceivedDown => "Final Damage Received reduction",
            CritDef => "Crit defense",
            SpecialDef => "Special defense (block / dodge / s.block)",
            Shield => "Defense Shield",
            EnemyDotDown => "Enemy DoT reduction",
            Hp => "HP",
            Sustain => "Healing rate",
            Aid => "Aid",
            ResistIgnoreDef => "Resist Ignore Defense",
            PierceRes => "Penetration resistance",
            ReflectRes => "Reflect resistance",
            DebuffImmunity => "Debuff immunity",
            ProtectionStatus => "Protection status",
            Heal => "Heal",
            Atk => "Attack",
            EnemyDefDown => "Enemy Defense reduction",
            IgnoreDef => "Ignore Defense",
            Dr => "Damage Rate",
            EnemyAirDown => "Enemy Avoid Injury reduction",
            Fd => "Final Damage",
            EnemyFdrDown => "Enemy Final Damage Reduction reduction",
            EnemyFdReceivedUp => "Enemy Final Damage Received increase",
            Crit => "Crit",
            SpecialHit => "Special hit (s.attack / s.crit / hit)",
            Pierce => "Penetration damage",
            Dot => "DoT damage",
            AtkReductionResist => "Attack reduction resistance",
            ShieldBypass => "Defense Shield resistance",
            ProtectionBypass => "Super Dodge bypass",
            AntiSustain => "Enemy healing reduction",
            AntiAid => "Enemy Aid reduction",
            DirectHit => "Direct damage hit",
            PierceHit => "Penetration hit",
            DotApplication => "DoT application",
            Dispel => "Dispel",
            CcRate => "CC Rate",
            EnemyCcResDown => "Enemy CC Resistance reduction",
            CcApplication => "CC application",
            CcRes => "CC Resistance",
            EnemyCcRateDown => "Enemy CC Rate reduction",
            CcResSpecific => "Specific CC resistance",
            CcImmunity => "CC immunity",
            CcFreeGrant => "CC-free grant",
            Cleanse => "Cleanse",
            Speed => "Speed",
            EnemySpeedDown => "Enemy Speed reduction",
            Punch => "Punch rate",
            EnemyPunchDown => "Enemy Punch rate reduction",
            Fury => "Fury",
            FuryReductionImmunity => "Fury reduction immunity",
            AtkDefAttribute => "Attack/Defense attribute",
            NegativeUtility => "Negative utility",
            StatusApplication => "Status application",
            Cost => "Cost",
            Unclassified => "Unclassified",
        }
    }
}

/// `(axis, direction)` of a stat change, from the stat, whether the recipients are enemies and
/// whether the signed value increases the stat. `Unclassified` for vocabulary without a rule.
pub fn classify_stat(stat_id: &str, enemy: bool, increase: bool) -> (Axis, Direction) {
    use Direction::{Benefit as B, Penalty as P};
    // [friendly +, friendly -, enemy -, enemy +]
    type Rule = [Option<(Axis, Direction)>; 4];
    fn standard(up: Axis, enemy_down: Axis) -> Rule {
        [
            Some((up, B)),
            Some((up, P)),
            Some((enemy_down, B)),
            Some((enemy_down, P)),
        ]
    }
    fn own(up: Axis) -> Rule {
        [Some((up, B)), Some((up, P)), None, None]
    }
    let rule: Rule = match domain::canonical_stat_id(stat_id) {
        "stat:attack" | "stat:physical_attack" | "stat:strategy_attack" => {
            standard(Atk, EnemyAtkDown)
        }
        "stat:weaken_enemy_attack" => own(WeakenEnemyAtk),
        "stat:attack_reduction_resistance" => own(AtkReductionResist),
        "stat:physical_defense" | "stat:strategy_defense" => standard(Def, EnemyDefDown),
        "stat:ignore_defense" => own(IgnoreDef),
        "stat:resistance_to_ignore_defense" => own(ResistIgnoreDef),
        "stat:damage_rate" => standard(Dr, EnemyDrDown),
        "stat:avoid_injury" => standard(Air, EnemyAirDown),
        "stat:final_damage" => standard(Fd, EnemyFdDown),
        "stat:final_damage_reduction" => standard(Fdr, EnemyFdrDown),
        "stat:final_damage_received" => [
            Some((FdReceivedDown, P)),
            Some((FdReceivedDown, B)),
            Some((EnemyFdReceivedUp, P)),
            Some((EnemyFdReceivedUp, B)),
        ],
        "stat:crit_rate" | "stat:crit_damage" => standard(Crit, CritDef),
        "stat:crit_resistance" | "stat:crit_damage_resistance" | "stat:counter_rate" => {
            standard(CritDef, Crit)
        }
        "stat:s_attack" | "stat:s_crit" | "stat:hit_rate" => standard(SpecialHit, SpecialDef),
        "stat:s_block_resistance" => own(SpecialHit),
        "stat:s_crit_resistance" | "stat:s_block" | "stat:dodge_rate" | "stat:block_rate" => {
            standard(SpecialDef, SpecialHit)
        }
        "stat:s_block_damage_resistance" => own(SpecialDef),
        "stat:penetration_damage" => standard(Pierce, PierceRes),
        "stat:penetration_damage_resistance" => standard(PierceRes, Pierce),
        "stat:dot_damage" => standard(Dot, EnemyDotDown),
        "stat:physical_defense_shield" | "stat:strategy_defense_shield" => own(Shield),
        "stat:defense_shield_resistance" => own(ShieldBypass),
        "stat:hp" | "stat:power" => own(Hp),
        "stat:healing_rate" => standard(Sustain, AntiSustain),
        "stat:aid_rate" => standard(Aid, AntiAid),
        "stat:reflect_resistance" => own(ReflectRes),
        "stat:control_rate" => standard(CcRate, EnemyCcRateDown),
        "stat:control_resistance" => standard(CcRes, EnemyCcResDown),
        "stat:seal_resistance" | "stat:disable_resistance" => {
            standard(CcResSpecific, EnemyCcResDown)
        }
        "stat:speed" | "stat:agility" => standard(Speed, EnemySpeedDown),
        "stat:punch_rate" => standard(Punch, EnemyPunchDown),
        "stat:force" | "stat:chakra" => own(AtkDefAttribute),
        _ => [None; 4],
    };
    let slot = match (enemy, increase) {
        (false, true) => 0,
        (false, false) => 1,
        (true, false) => 2,
        (true, true) => 3,
    };
    rule[slot].unwrap_or((Unclassified, B))
}

/// The family population a stat belongs to: twins that are components of one concept (Physical /
/// Strategy Defense, their shields) share a population and are never added together.
pub fn stat_family(stat_id: &str) -> String {
    match domain::canonical_stat_id(stat_id) {
        "stat:physical_defense" | "stat:strategy_defense" => "stat:defense".into(),
        "stat:physical_defense_shield" | "stat:strategy_defense_shield" => {
            "stat:defense_shield".into()
        }
        other => other.into(),
    }
}

/// CC states that are recorded as immunity mechanics but not as statuses. Every CC state that is a
/// status is recognized from its `CC` classification in the catalogue instead.
pub const NON_STATUS_CC_STATES: &[&str] = &[
    "chaos",
    "disable",
    "petrification",
    "paralyze",
    "stun",
    "silence",
    "collapse",
];
/// Immunities that protect the bearer's fury (tempo), not its HP.
pub const TEMPO_IMMUNITIES: &[&str] = &["fury_reduction"];

pub fn status_of<'a>(stats: &'a StatCatalogue, mechanic_id: &str) -> Option<&'a StatusDefinition> {
    let name = mechanic_id.strip_prefix("mechanic:")?;
    let id = format!("status:{name}");
    stats.statuses.iter().find(|s| s.id == id)
}
fn has_classification(status: &StatusDefinition, category: &str) -> bool {
    status
        .mechanics
        .iter()
        .any(|m| matches!(m, StatusMechanic::Classification { category: c } if c == category))
}

/// A categorical immunity: immunity to a protection status is an offensive bypass
/// (`mechanic:super_dodge_bypass`), to a CC state is Anti-Control, to fury reduction is tempo, any
/// other is a debuff immunity. All are counters or secondary, never core.
pub fn classify_immunity(mechanic_id: &str, stats: &StatCatalogue) -> Axis {
    let name = mechanic_id.strip_prefix("mechanic:").unwrap_or(mechanic_id);
    let status = status_of(stats, mechanic_id);
    if status.is_some_and(|s| {
        s.mechanics
            .iter()
            .any(|m| matches!(m, StatusMechanic::Protection { .. }))
    }) {
        ProtectionBypass
    } else if status.is_some_and(|s| has_classification(s, "CC"))
        || NON_STATUS_CC_STATES.contains(&name)
    {
        CcImmunity
    } else if TEMPO_IMMUNITIES.contains(&name) {
        FuryReductionImmunity
    } else {
        DebuffImmunity
    }
}

/// The application of a status, by its recorded mechanics and the side receiving it. The stats a
/// status carries are separate atoms (`Signal::StatusStat`).
pub fn classify_status(status: Option<&StatusDefinition>, enemy: bool) -> (Axis, Direction) {
    use Direction::Benefit as B;
    let Some(status) = status else {
        return (Unclassified, B);
    };
    let any = |f: &dyn Fn(&StatusMechanic) -> bool| status.mechanics.iter().any(f);
    if has_classification(status, "CC") {
        return if enemy {
            (CcApplication, B)
        } else {
            (Unclassified, B)
        };
    }
    if enemy {
        if any(&|m| matches!(m, StatusMechanic::DamageOverTime { .. })) {
            (DotApplication, B)
        } else if any(&|m| matches!(m, StatusMechanic::Prevent { .. })) {
            (NegativeUtility, B)
        } else {
            (StatusApplication, B)
        }
    } else if any(&|m| matches!(m, StatusMechanic::Immunity { mechanic } if mechanic == "ALL_CC")) {
        (CcFreeGrant, B)
    } else if any(&|m| {
        matches!(m, StatusMechanic::Protection { .. })
            || matches!(m, StatusMechanic::Immunity { mechanic } if mechanic == "DEBUFFS")
    }) {
        (ProtectionStatus, B)
    } else {
        (StatusApplication, B)
    }
}
