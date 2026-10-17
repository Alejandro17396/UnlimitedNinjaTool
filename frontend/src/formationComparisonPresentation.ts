import catalogue from "../../data/reference/stats.json";
import type { NumericKey, QualifiedTerm } from "./comparisonApi";

const order = catalogue.stats.map((s) => s.id);
// Nominal axes sit next to their first raw mechanism, in a fixed documented order.
for (const [anchor, axes] of [
  ["stat:damage_rate", ["DAMAGE_AVOID_OFFENSE", "DAMAGE_AVOID_DEFENSE"]],
  [
    "stat:final_damage_reduction",
    ["FINAL_DAMAGE_OFFENSE", "FINAL_DAMAGE_DEFENSE"],
  ],
  ["stat:control_resistance", ["CONTROL_DEFENSE"]],
] as const)
  order.splice(order.indexOf(anchor) + 1, 0, ...axes.map((a) => `basis:${a}`));

/** Object member order is never part of a mechanical key's presentation identity. */
export function stableKey(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(stableKey).join(",")}]`;
  if (value && typeof value === "object")
    return `{${Object.entries(value)
      .sort(([a], [b]) => a.localeCompare(b, "en"))
      .map(([k, v]) => `${JSON.stringify(k)}:${stableKey(v)}`)
      .join(",")}}`;
  return JSON.stringify(value) ?? "null";
}
export function compareStatKeys(a: NumericKey, b: NumericKey) {
  const rank = (id: string) => {
    const i = order.indexOf(id);
    return i < 0 ? order.length : i;
  };
  return (
    rank(a.stat_id) - rank(b.stat_id) ||
    a.stat_id.localeCompare(b.stat_id, "en") ||
    stableKey(a).localeCompare(stableKey(b), "en")
  );
}
/** Residuals attributable to this exact key; untyped unknown allied actions stay conservative. */
export function relatedTerms(terms: QualifiedTerm[], key: NumericKey) {
  return terms.filter((t) =>
    t.key
      ? stableKey(t.key) === stableKey(key)
      : t.availability === "UNKNOWN" &&
        (t.source.target as { side?: string } | undefined)?.side !== "ENEMY",
  );
}
/** Mirrors the existing Package diff guard for explanation only, never computes a delta. */
export function incompleteTerms(
  terms: QualifiedTerm[],
  key: NumericKey,
  baseline = false,
) {
  return relatedTerms(terms, key).filter((t) => {
    if (!baseline) return ["QUALIFIED", "UNKNOWN"].includes(t.availability);
    // Availability is certified by the contextual adapter, never inferred by the UI.
    return t.blocks_nature_baseline;
  });
}
