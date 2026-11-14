import type { PlayerRow } from "./comparisonApi";

export type Scope = "ALL" | PlayerRow["audience"];
export type ScenarioGroup = {
  audience: PlayerRow["audience"] | "TEAM";
  // Shown cases and the original coverage (including confirmed empty regions).
  cases: PlayerRow[];
  coverage: PlayerRow[];
};

const sides = ["a", "b"] as const;
function known(r: PlayerRow) {
  return (
    !r.context.proof_limited &&
    r.outcome !== "UNKNOWN" &&
    sides.every(
      (s) =>
        !r[s].unknown && r[s].value !== null && Number.isFinite(r[s].value),
    )
  );
}
function emptyRegion(r: PlayerRow) {
  return (
    known(r) &&
    r.outcome === "TIE" &&
    sides.every((s) => r[s].value === 0 && !r[s].parts.length)
  );
}
export function singleScenario(row: PlayerRow): ScenarioGroup {
  return { audience: row.audience, cases: [row], coverage: [row] };
}
function sameForTeam(own: PlayerRow[], allies: PlayerRow[]) {
  if (!own.length || own.length !== allies.length) return false;
  const byContext = new Map(allies.map((r) => [JSON.stringify(r.context), r]));
  if (byContext.size !== allies.length) return false;
  return own.every((r) => {
    const other = byContext.get(JSON.stringify(r.context));
    return (
      other &&
      known(r) &&
      known(other) &&
      r.shared_recipient_scope &&
      other.shared_recipient_scope &&
      r.outcome === other.outcome &&
      sides.every(
        (s, i) =>
          r[s].value === other[s].value &&
          JSON.stringify(r[s].parts) === JSON.stringify(other[s].parts) &&
          JSON.stringify(r.component_values[i]) ===
            JSON.stringify(other.component_values[i]),
      )
    );
  });
}

/** Consume one original view at a time. A group id is local to that view and keeps
 * different cap policies, units and calculation scopes from being conflated. */
export function summarizeScenarios(
  pool: PlayerRow[],
  scope: Scope,
  only: boolean,
) {
  const groups = new Map<string, PlayerRow[]>();
  pool.forEach((r, i) => {
    if (scope !== "ALL" && r.audience !== scope) return;
    const key = JSON.stringify([
      r.stat,
      r.operation,
      r.comparison_group ?? `row-${i}`,
    ]);
    const bucket = groups.get(key);
    if (bucket) bucket.push(r);
    else groups.set(key, [r]);
  });
  const rows: ScenarioGroup[] = [],
    empty: PlayerRow[] = [];
  function collect(coverage: PlayerRow[], audience: ScenarioGroup["audience"]) {
    if (!coverage.length) return;
    const cases = coverage.filter((r) => !emptyRegion(r));
    if (!cases.length) {
      empty.push(...coverage);
      return;
    }
    // Filter after grouping so a tie cannot turn weak dominance into a strict win.
    if (only && cases.every((r) => r.outcome === "TIE" && known(r))) return;
    rows.push({ cases, coverage, audience });
  }
  for (const group of groups.values()) {
    const own = group.filter((r) => r.audience === "OWN");
    const allies = group.filter((r) => r.audience === "ALLIES");
    if (scope === "ALL" && sameForTeam(own, allies))
      collect([...own, ...allies], "TEAM");
    else {
      collect(own, "OWN");
      collect(allies, "ALLIES");
    }
    collect(
      group.filter((r) => r.audience === "ENEMIES"),
      "ENEMIES",
    );
  }
  return { rows, empty };
}

export function scenarioVerdict(group: ScenarioGroup) {
  // An empty region is still a tie there. For a single active case the UI explicitly
  // names that narrower scope. For a multi-case conclusion all valid cases count.
  const results = group.coverage;
  if (results.some((r) => !known(r))) return "UNKNOWN";
  const outcomes = new Set(results.map((r) => r.outcome));
  if (outcomes.size === 1) return results[0].outcome;
  if (outcomes.has("QUANTITY")) return "QUANTITY";
  if (outcomes.has("A") && outcomes.has("B")) return "CROSSED";
  return outcomes.has("A") ? "A_OR_TIE" : "B_OR_TIE";
}
