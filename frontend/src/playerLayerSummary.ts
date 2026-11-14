import type { LayerLink, PlayerRow } from "./comparisonApi";
import {
  summarizeScenarios,
  type ScenarioGroup,
  type Scope,
} from "./playerScenarioSummary";

// Keep the two calculation spaces separate: their comparison_group ids are local.
// Use only the engine's proof for replacement. Overlap in parts alone is insufficient.
export function layerSummary(
  stats: PlayerRow[],
  layers: PlayerRow[],
  links: LayerLink[],
  scope: Scope,
  onlyLayers: boolean,
) {
  const originals = summarizeScenarios(stats, scope, false);
  let projected = summarizeScenarios(layers, scope, false);
  const isOriginal = (r: PlayerRow, l: LayerLink) =>
    r.comparison_group === l.original_group && r.audience === l.audience;
  const isLayer = (r: PlayerRow, l: LayerLink) =>
    r.stat === l.layer && r.audience === l.beneficiary;

  // If a layer only partly explains one of its source groups, keep the original
  // block in the mixed table. The nominal result remains inspectable in its drawer.
  const blocked = (g: ScenarioGroup) =>
    g.coverage.some((r) => {
      const matches = links.filter((l) => isLayer(r, l));
      return !matches.length || matches.some((l) => !l.complete);
    });
  const unsplit = projected.rows;
  if (
    !onlyLayers &&
    scope === "ALL" &&
    unsplit.some((g) => g.audience === "TEAM" && blocked(g))
  ) {
    projected = {
      ...projected,
      rows: unsplit.flatMap((g) =>
        g.audience === "TEAM" && blocked(g)
          ? (["OWN", "ALLIES"] as const).flatMap(
              (s) => summarizeScenarios(g.coverage, s, false).rows,
            )
          : [g],
      ),
    };
  }
  const partial = projected.rows.filter(blocked);
  const shown = projected.rows.filter((g) => !partial.includes(g));
  const presented = new Set(shown.flatMap((g) => g.coverage));
  const replaced = new Set<PlayerRow>();
  const retain = new Set<PlayerRow>();
  for (const link of links) {
    for (const [i, j] of link.cases) {
      (link.complete && presented.has(layers[j]) ? replaced : retain).add(
        stats[i],
      );
    }
  }
  const represented = (group: ScenarioGroup) =>
    group.coverage.every(
      (r) =>
        replaced.has(r) &&
        !retain.has(r) &&
        !links.some((l) => !l.complete && isOriginal(r, l)),
    );
  const remaining = originals.rows.flatMap((g) => {
    if (represented(g)) return [];
    // A team-wide original may be covered only for the wearer. Keep just the
    // uncovered audience in that case, without repeating the wearer in All.
    if (g.audience === "TEAM" && g.coverage.some((r) => replaced.has(r))) {
      return (["OWN", "ALLIES"] as const)
        .flatMap((s) => summarizeScenarios(g.coverage, s, false).rows)
        .filter((part) => !represented(part));
    }
    return [g];
  });
  const mixed = scope === "ENEMIES" ? originals.rows : [...shown, ...remaining];

  function related(row: PlayerRow) {
    const fromLayer = layers.includes(row);
    const index = (fromLayer ? layers : stats).indexOf(row);
    if (index < 0) return [];
    const other = fromLayer ? stats : layers;
    const ids = new Set<number>();
    for (const link of links) {
      if (!(fromLayer ? isLayer(row, link) : isOriginal(row, link))) continue;
      let matched = false;
      for (const [i, j] of link.cases) {
        if ((fromLayer ? j : i) !== index) continue;
        ids.add(fromLayer ? i : j);
        matched = true;
      }
      // No comparable region (e.g. proof limit). Offer the whole related
      // comparison with its own scenarios, never label it a matched contribution.
      if (!matched)
        other.forEach((r, i) => {
          if (fromLayer ? isOriginal(r, link) : isLayer(r, link)) ids.add(i);
        });
    }
    return [...ids].map((i) => other[i]);
  }
  return {
    rows: onlyLayers && scope !== "ENEMIES" ? projected.rows : mixed,
    empty:
      onlyLayers && scope !== "ENEMIES"
        ? projected.empty
        : [...originals.empty, ...projected.empty],
    partial: onlyLayers ? [] : partial,
    related,
  };
}
