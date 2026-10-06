//! The closed vocabulary of the values the content schema leaves as free strings: the values the
//! engine and the approved catalogue use today. A value outside it still validates and is stored
//! (it simply does not count where the engine only knows these), so the Audit reports it as a
//! Warning, never as an Error, and nothing here is part of `ValidatedCatalogue`. The future effect
//! editor offers exactly these values. Adding one is a reviewed decision: extend the list together
//! with whatever gives the value its meaning (engine rule, registry entry, tests).
use domain::StatCatalogue;

/// `Effect::trigger`. Only `ALWAYS` takes part in the static calculation.
pub const TRIGGERS: &[&str] = &[
    "ALWAYS",
    "ON_SKILL",
    "ON_ATTACKED",
    "ON_NORMAL_ATTACK",
    "ON_BEING_ATTACKED",
    "ON_DEATH",
];
/// `Effect::resolution_timing`. Only `IMMEDIATE` takes part in the static calculation.
pub const RESOLUTION_TIMINGS: &[&str] = &[
    "IMMEDIATE",
    "AFTER_SKILL",
    "AFTER_ATTACKED",
    "AFTER_DAMAGE",
    "AFTER_ATTACK_ACTION",
    "AFTER_BEING_ATTACKED",
];
/// `Condition::type`.
pub const CONDITION_TYPES: &[&str] = &["COMPARE_STAT", "BATTLE_MODE"];
/// `MODIFY_STAT.stacking_rule` the engine evaluates (`MULTIPLY_CURRENT` only with that operation).
pub const STACKING_RULES: &[&str] = &["ADDITIVE", "MULTIPLY_CURRENT"];
/// `ADD_IMMUNITY.mechanic_id` values the catalogue uses. A mechanic the stat registry names (a
/// combat rule, or the status `status:<x>` a `mechanic:<x>` protects from) is known as well.
pub const IMMUNITY_MECHANICS: &[&str] = &[
    "mechanic:blind",
    "mechanic:chaos",
    "mechanic:charm",
    "mechanic:corrosion",
    "mechanic:death_seed",
    "mechanic:disable",
    "mechanic:freeze",
    "mechanic:fury_reduction",
    "mechanic:imprison",
    "mechanic:petrification",
    "mechanic:poisonous_wind",
    "mechanic:s_super_dodge",
    "mechanic:seal",
    "mechanic:sticky_acid",
    "mechanic:super_dodge",
    "mechanic:upwind",
    "mechanic:void",
    "mechanic:weakened_state",
    "mechanic:wind_bound",
];

pub fn known_mechanic(id: &str, stats: &StatCatalogue) -> bool {
    IMMUNITY_MECHANICS.contains(&id)
        || stats.combat_rules.iter().any(|rule| rule.id == id)
        || id.strip_prefix("mechanic:").is_some_and(|name| {
            stats
                .statuses
                .iter()
                .any(|s| s.id == format!("status:{name}"))
        })
}
