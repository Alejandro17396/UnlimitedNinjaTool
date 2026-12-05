import catalogue from "../../data/reference/stats.json";
import type { BuildCommon, BuildContribution, EquipmentBuildRaw } from "./api";

export type StatResult = Pick<BuildCommon, "summary" | "ledger" | "raw">;
export type Metric = {
  key: string;
  statId: string;
  stat: string;
  category: Category;
  text: string;
  value?: number;
  operation?: string;
  parts: BuildContribution[];
};
export type Category = "wbOff" | "wbDef" | "wbCC" | "wbSpecial";
const categories: Record<Exclude<Category, "wbSpecial">, string[]> = {
  wbOff:
    "attack physical_attack strategy_attack damage_rate final_damage crit_rate crit_damage punch_rate ignore_defense s_attack speed agility force chakra".split(
      " ",
    ),
  wbDef:
    "hp power avoid_injury physical_defense strategy_defense final_damage_reduction resistance_to_ignore_defense weaken_enemy_attack block_rate dodge_rate aid_rate s_block s_block_damage_resistance".split(
      " ",
    ),
  wbCC: "control_rate control_resistance seal_resistance disable_resistance".split(
    " ",
  ),
};
const statByLabel = new Map(catalogue.stats.map((s) => [s.display_name, s.id]));
export function category(id: string): Category {
  const stat = (statByLabel.get(id) ?? id)
    .replace(/^stat:/, "")
    .toLowerCase()
    .replaceAll(" ", "_");
  if (/(control|cc_resistance|seal_resistance|disable_resistance)/.test(stat))
    return "wbCC";
  return (
    (Object.keys(categories) as (keyof typeof categories)[]).find((k) =>
      categories[k].includes(stat),
    ) ?? "wbSpecial"
  );
}
const signed = (n: number) => (n > 0 ? "+" : "") + String(Number(n.toFixed(5)));
function format(n: number, op?: string) {
  if (op === "MULTIPLY_CURRENT") return "×" + n;
  if (op === "REDUCE_PERCENT_POINTS") return "−" + Math.abs(n) + "%";
  return signed(n) + (op === "ADD_PERCENT_POINTS" ? "%" : "");
}
export function metrics(
  summary: BuildContribution[],
  ledger: BuildContribution[],
  raw: EquipmentBuildRaw,
  include: (row: BuildContribution) => boolean = () => true,
): Metric[] {
  const occurrences = new Map<string, number>();
  return summary.flatMap((row, i) => {
    const group = raw.summary?.[i];
    const ids = group?.ledger_indices ?? [];
    const kept = ids.filter((j) => ledger[j] && include(ledger[j]));
    if (ids.length && !kept.length) return [];
    const parts = kept.map((j) => ledger[j]);
    const partial = kept.length !== ids.length;
    // The engine already partitioned by stat, operation, cap and stacking. Only additive
    // groups can contain several entries. For a subtotal use their unrounded native values.
    const values = kept.map((j) => raw.ledger?.[j]?.entry?.value);
    const value = partial
      ? values.every((v): v is number => typeof v === "number")
        ? values.reduce((a, b) => a + b, 0)
        : undefined
      : group?.value;
    if (partial && value === undefined) return [];
    const id = group?.stat_id ?? row.stat;
    const isolated =
      group?.operation === "MULTIPLY_CURRENT" ||
      (!!group?.stacking_rule && group.stacking_rule !== "ADDITIVE");
    const base = JSON.stringify([
      id,
      group?.operation ?? row.operation,
      row.cap,
      row.stacking,
      isolated ? parts[0]?.source : "",
    ]);
    const order = occurrences.get(base) ?? 0;
    occurrences.set(base, order + 1);
    return [
      {
        key: base + order,
        statId: id,
        stat: row.stat,
        category: category(id),
        text: partial ? format(value!, group?.operation) : row.value,
        value,
        operation: group?.operation,
        parts,
      },
    ];
  });
}
export function metricChanges(before: Metric[], after: Metric[]) {
  const previous = new Map(before.map((m) => [m.key, m]));
  const next = new Map(after.map((m) => [m.key, m]));
  return [...new Set([...next.keys(), ...previous.keys()])].flatMap((key) => {
    const a = previous.get(key),
      b = next.get(key);
    if (a?.text === b?.text && a?.value === b?.value) return [];
    const metric = (b ?? a)!;
    const multiplier = metric.operation === "MULTIPLY_CURRENT";
    const delta =
      (!a || a.value !== undefined) &&
      (!b || b.value !== undefined) &&
      !multiplier
        ? (b?.value ?? 0) - (a?.value ?? 0)
        : undefined;
    return [
      {
        key,
        statId: metric.statId,
        stat: metric.stat,
        before: a?.text ?? "—",
        after: b?.text ?? "—",
        delta:
          delta === undefined
            ? ""
            : signed(delta) +
              (metric.operation?.includes("PERCENT_POINTS") ? " pp" : ""),
      },
    ];
  });
}
