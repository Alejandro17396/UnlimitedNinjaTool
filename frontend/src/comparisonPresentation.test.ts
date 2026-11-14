import { describe, expect, it } from "vitest";
import {
  readDifference,
  recordedBonusEffects,
  quantity,
} from "./comparisonPresentation";
import type {
  NumericDifference,
  Projection,
  SemanticFact,
  StatDirections,
} from "./comparisonApi";

const projection: Projection = {
  status: "COMPARABLE",
  audience: "SELF_ONLY",
  label: "Self",
  included: [{ side: "SELF", selection: "ALL", quantity: null }],
  excluded: [],
  included_labels: ["Self"],
  excluded_labels: [],
  coverage_included: [],
  coverage_excluded: [],
  coverage: { a: [{}], b: [], axes: [], different: false, disjoint: false },
  different_distribution: false,
};
const directions: StatDirections = {
  "stat:crit_rate": { friendly: "BENEFIT", enemy: "PENALTY" },
  "stat:s_attack": { friendly: "BENEFIT", enemy: "PENALTY" },
  "stat:attack": { friendly: "BENEFIT", enemy: "PENALTY" },
};
function row(stat: string, amount: number): NumericDifference {
  return {
    key: {
      stat_id: stat,
      recipient: "FRIENDLY",
      operation: "ADD_PERCENT_POINTS",
      cap_policy: null,
      stacking_rule: "ADDITIVE",
      qualifiers: { action_metadata: {}, unsupported_effect_metadata: {} },
    },
    projection,
    a: { state: "APPLIED", value: amount, parts: [] },
    b: { state: "ABSENT", value: 0, parts: [] },
    delta: -amount,
    reason: null,
    change: "REMOVED",
  };
}
describe("player interpretation of engine rows", () => {
  it.each([
    ["stat:crit_rate", 20],
    ["stat:s_attack", 35],
  ] as const)(
    "shows a certified positive contribution against confirmed absence for %s",
    (stat, value) => {
      const r = row(stat, value);
      expect(readDifference(r, directions)).toEqual({
        kind: "advantage",
        winner: "a",
      });
      expect(
        readDifference({ ...r, a: r.b, b: r.a, delta: value }, directions),
      ).toEqual({ kind: "advantage", winner: "b" });
      expect(readDifference(r, {}).kind).toBe("quantity");
    },
  );
  it("uses the engine's recipient direction and never extrapolates an unknown enemy policy", () => {
    const r = row("stat:attack", -30);
    r.key.recipient = "ENEMY";
    expect(readDifference(r, directions)).toEqual({
      kind: "advantage",
      winner: "a",
    });
    expect(
      readDifference(r, { "stat:attack": { friendly: "BENEFIT", enemy: null } })
        .kind,
    ).toBe("quantity");
  });
  it("keeps ties, scoped magnitudes, separate scenarios and incomplete subtotals distinct", () => {
    const r = row("stat:crit_rate", 20);
    expect(readDifference({ ...r, b: r.a, delta: 0 }, directions).kind).toBe(
      "equal",
    );
    expect(
      readDifference(
        {
          ...r,
          projection: {
            ...projection,
            coverage_included: [{ natures: ["FIRE"] }],
          },
        },
        directions,
      ).kind,
    ).toBe("quantity");
    expect(
      readDifference(
        {
          ...r,
          projection: { ...projection, status: "DIFFERENT_DISTRIBUTION" },
        },
        directions,
      ).kind,
    ).toBe("context");
    for (const value of [null, 12])
      expect(
        readDifference(
          { ...r, b: { value, state: "UNKNOWN", parts: [] }, delta: null },
          directions,
        ).kind,
      ).toBe("unknown");
    expect(quantity(null, "ADD_PERCENT_POINTS")).toBe("—");
    expect(quantity(0, "ADD_PERCENT_POINTS")).toBe("0%");
  });
  it("reads documentary provenance only from active bonuses and keeps source-only distinct from unregistered", () => {
    const source = {
      effects: [
        { raw_text: "Original text", application_mapping: "NOT_REGISTERED" },
        { raw_text: "Other source" },
      ],
    };
    const f: SemanticFact = {
      label: "Six pieces",
      lineage: "test",
      reasons: [],
      source: {},
      semantics: {
        state: "ACTIVE",
        active: { documented_mechanics_json: JSON.stringify(source) },
      },
    };
    expect(recordedBonusEffects(f)).toEqual([
      { text: "Original text", unregistered: true },
      { text: "Other source", unregistered: false },
    ]);
    expect(
      recordedBonusEffects({
        ...f,
        semantics: { ...f.semantics, state: "INCOMPLETE" },
      }),
    ).toEqual([]);
    expect(
      recordedBonusEffects({
        ...f,
        semantics: {
          state: "ACTIVE",
          active: { documented_mechanics_json: "invalid" },
        },
      }),
    ).toEqual([]);
  });
});
