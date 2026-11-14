import type { PlayerTerm, PlayerViews, RecordedGrant } from "./comparisonApi";
import type { ScenarioGroup } from "./playerScenarioSummary";

export type StatTheme = "all" | "offense" | "defense" | "control" | "utility";
export type RecordedPair = { a?: RecordedGrant; b?: RecordedGrant };
export type TableEntry = ScenarioGroup | RecordedPair;

// Search facets from the catalogue and strategic axes. A negative value still
// concerns the same aspect of the matchup (and need not be an advantage).
const outgoing = new Set([
  "attack",
  "physical_attack",
  "strategy_attack",
  "damage_rate",
  "final_damage",
  "ignore_defense",
  "crit_rate",
  "crit_damage",
  "penetration_damage",
  "dot_damage",
  "attack_reduction_resistance",
  "hit_rate",
  "s_attack",
  "s_crit",
  "s_block_resistance",
  "defense_shield_resistance",
]);
const protection = new Set([
  "hp",
  "power",
  "physical_defense",
  "strategy_defense",
  "avoid_injury",
  "final_damage_reduction",
  "final_damage_received",
  "resistance_to_ignore_defense",
  "weaken_enemy_attack",
  "crit_resistance",
  "crit_damage_resistance",
  "penetration_damage_resistance",
  "physical_defense_shield",
  "strategy_defense_shield",
  "block_rate",
  "dodge_rate",
  "counter_rate",
  "s_block",
  "s_crit_resistance",
  "s_block_damage_resistance",
  "reflect_resistance",
]);
export function matchesTheme(
  stat: string,
  enemy: boolean,
  theme: StatTheme,
): boolean {
  if (theme === "all") return true;
  switch (stat) {
    case "basis:DAMAGE_AVOID_DEFENSE":
    case "basis:FINAL_DAMAGE_DEFENSE":
      return theme === "defense";
    case "basis:DAMAGE_AVOID_OFFENSE":
    case "basis:FINAL_DAMAGE_OFFENSE":
      return theme === "offense";
  }
  if (!stat.startsWith("stat:")) return false;
  const id = stat.slice(5);
  const offense = enemy ? "defense" : "offense";
  const defense = enemy ? "offense" : "defense";
  if (outgoing.has(id)) return theme === offense;
  if (protection.has(id)) return theme === defense;
  switch (id) {
    case "force":
    case "chakra":
      return theme === "offense" || theme === "defense";
    case "control_rate":
      return theme === "control" || (enemy && theme === "defense");
    case "control_resistance":
    case "cc_resistance":
    case "seal_resistance":
    case "disable_resistance":
      return theme === "control" || (!enemy && theme === "defense");
    case "healing_rate":
      return theme === "utility" || theme === defense;
    case "speed":
    case "agility":
    case "punch_rate":
    case "aid_rate":
      return theme === "utility";
    default:
      return false;
  }
}

function sourceKey(term: PlayerTerm) {
  const {
    stat,
    operation,
    target,
    source,
    activation,
    stacking,
    qualifiers,
    cap,
    value,
  } = term;
  return JSON.stringify([
    stat,
    operation,
    target,
    source.origin,
    source.ninja_id,
    source.build_source,
    source.piece_id,
    source.ability,
    source.effect_id,
    source.lineage,
    source.action_index,
    activation,
    stacking,
    qualifiers,
    cap,
    value,
  ]);
}
export function tableRows(
  entries: TableEntry[],
  views: PlayerViews,
  owners: readonly string[],
) {
  const keys = [views.a.map(sourceKey), views.b.map(sourceKey)];
  const occurrences = new Map<string, number>();
  return entries.map((entry) => {
    let stat: string,
      enemy = false,
      identity: unknown;
    if ("cases" in entry) {
      const first = entry.cases[0];
      stat = first.stat;
      enemy = entry.audience === "ENEMIES";
      const sources = (["a", "b"] as const)
        .map((side, i) => {
          const ids = new Set(
            entry.coverage.flatMap((r) =>
              r[side].parts.map((index) => keys[i][index]),
            ),
          );
          return JSON.stringify([owners[i], [...ids].sort()]);
        })
        .sort();
      identity = [
        "values",
        stat,
        first.operation,
        entry.audience,
        sources,
        entry.coverage
          .map((r) => JSON.stringify([r.audience, r.context]))
          .sort(),
      ];
    } else {
      stat = (entry.a ?? entry.b)!.stat;
      identity = [
        "documented",
        (["a", "b"] as const)
          .map((s, i) => JSON.stringify([owners[i], entry[s]]))
          .sort(),
      ];
    }
    const base = JSON.stringify(identity);
    // Only indistinguishable repeated occurrences need a tie-breaker. Assign it
    // before thematic filtering, hiding or pagination, never from the screen position.
    const occurrence = occurrences.get(base) ?? 0;
    occurrences.set(base, occurrence + 1);
    return { entry, stat, enemy, id: JSON.stringify([base, occurrence]) };
  });
}
