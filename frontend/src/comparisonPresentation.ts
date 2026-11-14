import type {
  ComparisonItem,
  NumericDifference,
  SemanticFact,
  StatDirections,
} from "./comparisonApi";
import { locale, t, type MessageKey } from "./i18n";

export const actorName = (item: ComparisonItem) =>
  item.visual_name || item.selection.name;
export const sideLabel = (side: "a" | "b") =>
  t(side === "a" ? "cmpLeft" : "cmpRight");
export function pairNames(a: ComparisonItem, b: ComparisonItem) {
  if (actorName(a) !== actorName(b))
    return { a: actorName(a), b: actorName(b) };
  const describe = (item: ComparisonItem) => {
    const recipe = item.selection.recipe;
    const stages = [
      ...new Set(
        Object.values(item.visual_slots ?? {})
          .filter((s) => s.set_id)
          .map((s) => s.stage)
          .filter(Boolean),
      ),
    ];
    const variant =
      recipe.type === "NINJA_BUILD"
        ? recipe.build.profile.awakening_stage
        : stages.join(" / ");
    const weapon =
      item.domain === "EQUIPMENT"
        ? item.visual_slots?.["EQUIPMENT/WEAPON"]?.name
        : null;
    return [
      actorName(item),
      item.selection.name !== actorName(item) ? item.selection.name : null,
      variant,
      weapon,
    ]
      .filter(Boolean)
      .join(" · ");
  };
  const left = describe(a),
    right = describe(b);
  return left !== right
    ? { a: left, b: right }
    : { a: left + " · " + sideLabel("a"), b: right + " · " + sideLabel("b") };
}
export function quantity(n: number | null, operation: string, delta = false) {
  if (n === null) return "—";
  const value = new Intl.NumberFormat(locale, {
    maximumFractionDigits: 6,
  }).format(Object.is(n, -0) ? 0 : n);
  return `${delta && n > 0 ? "+" : ""}${operation === "MULTIPLY_CURRENT" ? "×" : ""}${value}${operation.includes("PERCENT_POINTS") ? (delta ? " pp" : "%") : ""}`;
}
export function audience(r: NumericDifference) {
  if (r.key.recipient === "ENEMY") return "enemy";
  if (r.projection)
    return r.projection.audience === "SELF_ONLY" ? "self" : "allies";
  return ["SELF", "WEARER"].includes(r.key.recipient) ? "self" : "allies";
}
export type Reading = {
  kind: "unknown" | "context" | "quantity" | "equal" | "advantage";
  reason?: MessageKey;
  winner?: "a" | "b";
};
export function readDifference(
  r: NumericDifference,
  directions?: StatDirections,
): Reading {
  const p = r.projection;
  if (
    [r.a, r.b].some(
      (c) => c.state === "UNKNOWN" || c.state === "UNAVAILABLE",
    ) ||
    p?.status === "UNAVAILABLE"
  )
    return {
      kind: "unknown",
      reason:
        p?.status === "UNAVAILABLE" ||
        [r.a, r.b].some((c) => c.state === "UNAVAILABLE")
          ? "cmpUnavailable"
          : "cmpUnknown",
    };
  if (p && p.status !== "COMPARABLE") {
    const reasons = {
      DIFFERENT_COVERAGE: "cmpCoverageDiff",
      DIFFERENT_DISTRIBUTION: "cmpDistributionDiff",
      SCENARIO_DEPENDENT: "cmpScenarioDependent",
      NOT_COMPARABLE: "cmpNotComparable",
      UNAVAILABLE: "cmpUnavailable",
    } as const;
    return { kind: "context", reason: reasons[p.status] };
  }
  if (r.delta === null)
    return {
      kind: "context",
      reason:
        r.reason === "NON_ADDITIVE_CONTRIBUTION"
          ? "cmpFactors"
          : "cmpNotComparable",
    };
  if (r.a.value === null || r.b.value === null || r.reason)
    return { kind: "unknown", reason: "cmpInsufficient" };
  const annotated = (v: unknown) =>
    v != null && (typeof v !== "object" || Object.keys(v).length > 0);
  const restricted =
    Object.values(r.key.qualifiers).some(annotated) ||
    !p ||
    p.coverage.different ||
    [...p.coverage.a, ...p.coverage.b].some((c) => Object.keys(c).length > 0) ||
    p.coverage.disjoint ||
    p.different_distribution ||
    p.has_defensive_equivalent ||
    p.coverage_included.some((c) => Object.keys(c).length > 0) ||
    p.coverage_excluded.length > 0 ||
    p.excluded.length > 0 ||
    p.included.some((s) => s.selection !== "ALL" || s.quantity != null) ||
    (audience(r) === "self" &&
      [p.self_a, p.self_b].some(
        (s) => s && (s.state !== "GUARANTEED" || !s.current_eligible),
      )) ||
    [r.a, r.b].some((c) =>
      c.parts.some((part) => {
        const target = part.source.target as
          Record<string, unknown> | undefined;
        return (
          target &&
          (target.is_main_character != null ||
            [
              "natures",
              "roles",
              "genders",
              "character_ids",
              "character_group_ids",
              "combat_types",
            ].some((k) => Array.isArray(target[k]) && target[k].length > 0))
        );
      }),
    );
  if (!p && r.delta === 0 && !r.reason) return { kind: "equal" };
  if (restricted) return { kind: "quantity", reason: "cmpScopedAmount" };
  if (r.delta === 0) return { kind: "equal" };
  const direction =
    directions?.[r.key.stat_id]?.[
      audience(r) === "enemy" ? "enemy" : "friendly"
    ];
  if (
    !direction ||
    r.key.cap_policy ||
    !["ADD_FLAT", "ADD_PERCENT_POINTS", "REDUCE_PERCENT_POINTS"].includes(
      r.key.operation,
    )
  )
    return { kind: "quantity", reason: "cmpAmountOnly" };
  // Rust has already signed reductions. A smaller enemy Attack is favorable.
  const rightWins = direction === "BENEFIT" ? r.delta > 0 : r.delta < 0;
  return { kind: "advantage", winner: rightWins ? "b" : "a" };
}
export function recordedBonusEffects(
  f: SemanticFact,
): { text: string; unregistered: boolean }[] {
  const rule = f.semantics;
  if (!rule || rule.state !== "ACTIVE") return [];
  const active = (rule.active ?? rule.bonus) as Record<string, unknown> | null;
  if (typeof active?.documented_mechanics_json !== "string") return [];
  try {
    const parsed: unknown = JSON.parse(active.documented_mechanics_json);
    if (
      !parsed ||
      typeof parsed !== "object" ||
      !("effects" in parsed) ||
      !Array.isArray(parsed.effects)
    )
      return [];
    return parsed.effects.flatMap((e) =>
      typeof e?.raw_text === "string" && e.raw_text.trim()
        ? [
            {
              text: e.raw_text,
              unregistered: e.application_mapping === "NOT_REGISTERED",
            },
          ]
        : [],
    );
  } catch {
    return [];
  }
}
