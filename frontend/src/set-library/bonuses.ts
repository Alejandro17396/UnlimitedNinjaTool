import type { Bonus, EffectRow } from "../api";
import { sakuraPowerText } from "../sakuraPower";
import readings from "./conditional-readings.json";

export interface Metric {
  statId: string;
  label: string;
  percent: boolean;
  value: number;
  cap: string;
  parts: Map<string, number>;
}

export function metrics(bonuses: Bonus[]) {
  const result = new Map<string, Metric>();
  for (const bonus of bonuses) {
    for (const row of bonus.rows) {
      const stat = row.permanent_stat;
      if (!stat) continue;
      const key = JSON.stringify([
        stat.stat_id,
        row.operation,
        row.cap,
        row.stacking,
      ]);
      const metric = result.get(key) ?? {
        statId: stat.stat_id,
        label: row.effect,
        percent: stat.percent,
        value: 0,
        cap: row.cap,
        parts: new Map<string, number>(),
      };
      metric.value += stat.value;
      metric.parts.set(
        bonus.heading,
        (metric.parts.get(bonus.heading) ?? 0) + stat.value,
      );
      result.set(key, metric);
    }
  }
  return result;
}

const translations: Record<string, string[]> = readings;
const aliases: Record<string, string[]> = {
  "stat:control_resistance": [
    "decrease the success rate of enemy's control skills",
    "cc resistance",
  ],
  "stat:control_rate": ["increase the success rate of control skills"],
  "stat:weaken_enemy_attack": ["weaken enemy's atk"],
  "stat:weaken_enemy_defense": ["weaken enemy's def"],
  "stat:avoid_injury": ["damage taken reduction", "avoid injury rate"],
};
const normalize = (s: string) =>
  s
    .toLowerCase()
    .replace(/[-’]/g, (c) => (c === "’" ? "'" : " "))
    .trim();
function renderedAsMetric(clause: string, rows: EffectRow[]) {
  const simple = /^(.+?)\s*([+-]\s*\d+(?:\.\d+)?)(%)?$/.exec(clause);
  if (!simple) return false;
  return rows.some((row) => {
    const stat = row.permanent_stat;
    return (
      stat &&
      stat.percent === Boolean(simple[3]) &&
      stat.value === Number(simple[2].replace(/\s/g, "")) &&
      [row.effect, ...(aliases[stat.stat_id] ?? [])].some(
        (label) => normalize(label) === normalize(simple[1]),
      )
    );
  });
}

/** Leave unrecognised clauses readable, including source-only catalogue records. */
export function narrative(bonus: Bonus | undefined, spanish: boolean): string {
  if (!bonus) return "";
  const source = bonus.display_text ?? bonus.source_text ?? "";
  const text = bonus.rows.some((r) =>
    r.id.includes("/effect:intake:accessory_set_sakura:"),
  )
    ? sakuraPowerText(source)
    : source;
  const conditional = text.search(/\b(?:After|When|Upon|If|Before|On hit)\b/i);
  const prefix = conditional < 0 ? text : text.slice(0, conditional);
  const suffix = conditional < 0 ? "" : text.slice(conditional).trim();
  const remaining = prefix
    .split(/(?:\r?\n|,\s*|\.\s+|;\s*)/)
    .map((s) => s.trim().replace(/\.$/, ""))
    .filter((s) => s && !renderedAsMetric(s, bonus.rows));
  if (suffix) remaining.push(translations[suffix]?.[spanish ? 0 : 1] ?? suffix);
  return remaining.join("\n");
}

export function otherRows(bonus?: Bonus) {
  return (bonus?.rows ?? []).filter((row) => !row.permanent_stat);
}
export function ruleSignature(bonus?: Bonus) {
  return JSON.stringify(
    otherRows(bonus)
      .map((r) => [
        r.effect,
        r.value,
        r.target,
        r.trigger,
        r.operation,
        r.chance,
        r.duration,
        r.condition,
        r.stacking,
        r.cap,
        r.status_help,
        r.cc_attempt,
      ])
      .map((r) => JSON.stringify(r))
      .sort(),
  );
}
