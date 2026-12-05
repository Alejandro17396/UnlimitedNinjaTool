import { expect, it } from "vitest";
import type { BuildContribution, EquipmentBuildRaw } from "./api";
import { category, metrics, metricChanges } from "./builderMetrics";

it("keeps the engine's group boundaries and original indices when excluding ninja contributions", () => {
  const part = (source: string, value: string): BuildContribution => ({
    id: source,
    stat: "Avoid Injury Rate",
    value,
    operation: "Add percent points",
    cap: "None",
    stacking: "Additive",
    source,
  });
  const ledger = [
    part("Madara", "+75%"),
    part("Ashura", "+30%"),
    part("Izanami", "+25%"),
  ];
  const summary = [part("3 contributions", "+130%")];
  const raw: EquipmentBuildRaw = {
    summary: [
      {
        stat_id: "stat:avoid_injury",
        operation: "ADD_PERCENT_POINTS",
        value: 130,
        ledger_indices: [0, 1, 2],
      },
    ],
    ledger: [75, 30, 25].map((value) => ({ entry: { value } })),
  };
  const full = metrics(summary, ledger, raw);
  const gear = metrics(summary, ledger, raw, (row) => row.source !== "Madara");
  expect(gear[0]).toMatchObject({
    text: "+55%",
    category: "wbDef",
    parts: ledger.slice(1),
  });
  expect(metricChanges(full, gear)[0]).toMatchObject({
    before: "+130%",
    after: "+55%",
    delta: "-75 pp",
  });
  expect(metrics(summary, ledger, raw, () => false)).toEqual([]);
});

it("keeps separate multipliers in the comparison", () => {
  const row: BuildContribution = {
    id: "0",
    stat: "Attack",
    value: "×2",
    operation: "Multiply current",
    cap: "None",
    stacking: "Separate",
    source: "First set",
  };
  const ledger = [row, { ...row, source: "Second set" }];
  const groups = ledger.map((_, i) => ({
    stat_id: "stat:attack",
    operation: "MULTIPLY_CURRENT",
    value: 2,
    ledger_indices: [i],
  }));
  const result = metrics(ledger, ledger, { summary: groups });
  expect(result).toHaveLength(2);
  expect(metricChanges(result, result.slice(1))).toMatchObject([
    { after: "—", before: "×2", delta: "" },
  ]);
});

it("groups the formation display label and the raw Avoid Injury stat under defense", () => {
  expect(category("Avoid Injury Rate")).toBe("wbDef");
  expect(category("stat:avoid_injury")).toBe("wbDef");
});
