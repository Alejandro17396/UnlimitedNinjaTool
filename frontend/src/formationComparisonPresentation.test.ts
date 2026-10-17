import { expect, it } from "vitest";
import type { NumericKey, QualifiedTerm } from "./comparisonApi";
import {
  compareStatKeys,
  incompleteTerms,
  relatedTerms,
  stableKey,
} from "./formationComparisonPresentation";

const key = (stat: string): NumericKey => ({
  recipient: "PACKAGE_RECEIVER",
  stat_id: stat,
  operation: "ADD_PERCENT_POINTS",
  stacking_rule: "ADDITIVE",
  cap_policy: null,
  qualifiers: {},
});
it("uses catalogue sequence, inserts distinct nominal axes and breaks ties independently of arrival or language", () => {
  const ids = [
    "stat:unknown_z",
    "basis:FINAL_DAMAGE_DEFENSE",
    "stat:hp",
    "stat:chakra",
    "stat:agility",
    "basis:DAMAGE_AVOID_DEFENSE",
    "stat:force",
    "stat:speed",
    "stat:unknown_a",
    "stat:final_damage_reduction",
    "basis:DAMAGE_AVOID_OFFENSE",
    "stat:damage_rate",
    "stat:power",
    "basis:CONTROL_DEFENSE",
    "stat:control_resistance",
  ];
  const sorted = ids
    .map(key)
    .sort(compareStatKeys)
    .map((k) => k.stat_id);
  expect(
    [...ids]
      .reverse()
      .map(key)
      .sort(compareStatKeys)
      .map((k) => k.stat_id),
  ).toEqual(sorted);
  expect(sorted.slice(0, 6)).toEqual([
    "stat:force",
    "stat:chakra",
    "stat:agility",
    "stat:power",
    "stat:speed",
    "stat:hp",
  ]);
  expect(sorted.indexOf("basis:DAMAGE_AVOID_DEFENSE")).toBe(
    sorted.indexOf("basis:DAMAGE_AVOID_OFFENSE") + 1,
  );
  expect(sorted.indexOf("basis:FINAL_DAMAGE_DEFENSE")).toBe(
    sorted.indexOf("stat:final_damage_reduction") + 1,
  );
  expect(sorted.indexOf("basis:CONTROL_DEFENSE")).toBe(
    sorted.indexOf("stat:control_resistance") + 1,
  );
  expect(sorted.slice(-2)).toEqual(["stat:unknown_a", "stat:unknown_z"]);
  const a = { ...key("stat:speed"), qualifiers: { z: 1, a: 2 } };
  const b = { ...key("stat:speed"), qualifiers: { a: 2, z: 1 } };
  expect(stableKey(a)).toBe(stableKey(b));
  expect(compareStatKeys(a, b)).toBe(0);
});
it("explains the engine's exact incomplete guard without treating other keys or dynamic activation as incomplete", () => {
  const speed = key("stat:speed");
  const term = (
    availability: string,
    k: NumericKey | null = speed,
    side = "ALLY",
  ): QualifiedTerm => ({
    availability,
    blocks_nature_baseline: availability === "UNKNOWN",
    key: k,
    contribution_ref: "fixture",
    source: { target: { side } },
    known_value: 40,
    restrictions: ["role"],
  });
  expect(
    incompleteTerms(
      [
        term("QUALIFIED"),
        term("UNKNOWN"),
        term("PENDING_SELECTION"),
        term("DYNAMIC_ACTIVATION"),
        term("QUALIFIED", key("stat:hp")),
        term("UNKNOWN", null, "ENEMY"),
        term("UNKNOWN", null),
      ],
      speed,
    ),
  ).toHaveLength(3);
  expect(
    relatedTerms(
      [
        term("PENDING_SELECTION"),
        term("DYNAMIC_ACTIVATION"),
        term("QUALIFIED", key("stat:hp")),
      ],
      speed,
    ),
  ).toHaveLength(2);
  expect(
    incompleteTerms(
      [
        term("QUALIFIED", { ...speed, operation: "ADD_FLAT" }),
        term("QUALIFIED", { ...speed, recipient: "ENEMY_POLICY" }),
        term("QUALIFIED", { ...speed, cap_policy: "NORMAL_CAP" }),
      ],
      speed,
    ),
  ).toEqual([]);
});

it("baseline incompleteness excludes qualified traits and known non-stat actions but keeps numeric or opaque UNKNOWN", () => {
  const speed = key("stat:speed");
  const term: QualifiedTerm = {
    availability: "QUALIFIED",
    blocks_nature_baseline: false,
    key: speed,
    contribution_ref: "q",
    source: { target: { side: "ALLY" } },
    known_value: 40,
    restrictions: ["role"],
  };
  expect(incompleteTerms([term], speed, true)).toEqual([]);
  expect(
    incompleteTerms(
      [{ ...term, availability: "UNKNOWN", blocks_nature_baseline: true }],
      speed,
      true,
    ),
  ).toHaveLength(1);
  const status = {
    ...term,
    key: null,
    availability: "UNKNOWN",
    source: {
      target: { side: "ALLY" },
      original_action: { type: "APPLY_STATUS" },
    },
  };
  expect(relatedTerms([status], speed)).toHaveLength(1);
  expect(incompleteTerms([status], speed, true)).toEqual([]);
  expect(incompleteTerms([status], speed, false)).toHaveLength(1);
  expect(
    incompleteTerms(
      [
        {
          ...status,
          blocks_nature_baseline: true,
          source: { target: { side: "ALLY" } },
        },
      ],
      speed,
      true,
    ),
  ).toHaveLength(1);
});
