import { expect, it } from "vitest";
import {
  caseValue,
  outcome,
  type BoardRow,
  type Case,
} from "./formationTableModel";
import type { NumericKey, StatDirections } from "./comparisonApi";

const key: NumericKey = {
  recipient: "allies",
  stat_id: "stat:damage_rate",
  operation: "ADD_PERCENT_POINTS",
  stacking_rule: "ADDITIVE",
  cap_policy: null,
  qualifiers: {},
};
const directions: StatDirections = {
  "stat:damage_rate": { friendly: "BENEFIT", enemy: "PENALTY" },
};
function row(values: number[][], partial = false): BoardRow {
  const cell = (n: number) => ({
    id: "damage",
    key,
    parts: [
      {
        ref: "talent",
        provider: "Provider",
        origin: "allies" as const,
        signature: "provider/talent",
        value: n,
        source: {},
        reasons: [],
      },
    ],
    pending: [],
    value: n,
  });
  return {
    id: "damage",
    key,
    different: true,
    cases: values.map(([a, b]) => ({
      a: cell(a),
      b: cell(b),
      partial,
      witnesses: [],
    })),
  };
}
it("evaluates dominance on matched profiles even when one interval has a higher maximum", () => {
  expect(
    outcome(
      row([
        [70, 40],
        [30, 60],
      ]),
      directions,
    ),
  ).toBe("varies");
  expect(
    outcome(
      row([
        [70, 40],
        [30, 30],
        [0, 0],
      ]),
      directions,
    ),
  ).toBe("aOrTie");
  expect(
    outcome(
      row([
        [135, 130],
        [70, 65],
      ]),
      directions,
    ),
  ).toBe("a");
  expect(
    outcome(
      row([
        [70, 70],
        [0, 0],
      ]),
      directions,
    ),
  ).toBe("tie");
});
it("keeps missing or unprojectable contributions outside the known subtotal", () => {
  const r = row([[50, 20]], true);
  const c: Case = r.cases[0];
  c.b!.pending.push(...c.b!.parts.splice(0));
  c.b!.value = 0;
  expect(caseValue(c, "b", r.key)).toBeNull();
  expect(outcome(r, directions)).toBe("partial");
  expect(outcome(row([[50, 20]]))).toBe("quantity");
});
it("uses the receiving side for a reduction and keeps multiplicative factors separate from zero", () => {
  const r = row([[-40, -20]]);
  r.key = { ...key, recipient: "enemy" };
  expect(outcome(r, directions)).toBe("a");
  r.key = { ...key, operation: "MULTIPLY_CURRENT" };
  delete r.cases[0].b;
  expect(caseValue(r.cases[0], "b", r.key)).toBeNull();
  expect(outcome(r, directions)).toBe("quantity");
});
