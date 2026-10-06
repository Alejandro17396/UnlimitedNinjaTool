import { expect, it } from "vitest";
import {
  advancedReasons,
  effectSites,
  formatDocument,
  getAt,
  newStaticEffect,
  parseDocument,
  setAt,
  type JsonObject,
} from "./draftDocument";

const effect = (over: JsonObject = {}): JsonObject => ({
  id: "effect:x:1",
  trigger: "ALWAYS",
  resolution_timing: "IMMEDIATE",
  lifetime: { type: "WHILE_SOURCE_ACTIVE" },
  target: { side: "SELF", selection: "ALL" },
  conditions: [],
  actions: [
    {
      type: "MODIFY_STAT",
      stat_id: "stat:attack",
      operation: "ADD_PERCENT_POINTS",
      value: 20,
      stacking_rule: "ADDITIVE",
    },
  ],
  calculation_support: "FULL",
  ...over,
});

it("writes one path and keeps every other field and their order", () => {
  const doc: JsonObject = {
    kind: "ninja_definition",
    id: "ninja:x",
    name: "X",
    unknown_field: { nested: [1, 2, { deep: true }] },
    talent: { name: "T", effects: [effect()], extra_talent: "kept" },
  };
  const next = setAt(
    doc,
    ["talent", "effects", 0, "actions", 0, "value"],
    25,
  ) as JsonObject;
  expect(getAt(next, ["talent", "effects", 0, "actions", 0, "value"])).toBe(25);
  expect(next.unknown_field).toEqual(doc.unknown_field);
  expect(getAt(next, ["talent", "extra_talent"])).toBe("kept");
  expect(Object.keys(next)).toEqual(Object.keys(doc));
  // The source is not mutated.
  expect(getAt(doc, ["talent", "effects", 0, "actions", 0, "value"])).toBe(20);
  // Removing an optional key, and adding a new one at the end.
  const removed = setAt(next, ["name"], undefined) as JsonObject;
  expect("name" in removed).toBe(false);
  const added = setAt(doc, ["rating"], "UR") as JsonObject;
  expect(Object.keys(added).at(-1)).toBe("rating");
  // Removing an array element.
  const shorter = setAt(doc, ["talent", "effects", 0], undefined);
  expect(getAt(shorter, ["talent", "effects"])).toEqual([]);
});

it("parses and formats documents and says why a text is not one", () => {
  expect(parseDocument('{"a": 1}').value).toEqual({ a: 1 });
  expect(parseDocument('{"a": ').error).toBeTruthy();
  expect(parseDocument("[1]").error).toMatch(/one JSON object/);
  expect(formatDocument({ b: 1, a: [2] })).toBe(
    '{\n  "b": 1,\n  "a": [\n    2\n  ]\n}\n',
  );
});

it("tells static MODIFY_STAT / ADD_IMMUNITY effects from advanced ones", () => {
  expect(advancedReasons(effect())).toEqual([]);
  expect(
    advancedReasons(
      effect({
        actions: [{ type: "ADD_IMMUNITY", mechanic_id: "mechanic:seal" }],
      }),
    ),
  ).toEqual([]);
  expect(
    advancedReasons(
      effect({
        target: {
          side: "ALLY",
          selection: "ALL",
          roles: ["SUPPORT"],
          include_self: true,
        },
      }),
    ),
  ).toEqual([]);
  // A null chance or an empty list is not a reason.
  expect(
    advancedReasons(effect({ chance: null, source_text: "Attack +20%" })),
  ).toEqual([]);
  expect(advancedReasons(effect({ trigger: "ON_SKILL" }))).toContain(
    "trigger ON_SKILL",
  );
  expect(advancedReasons(effect({ chance: 0.3 }))).toContain("chance");
  expect(
    advancedReasons(effect({ conditions: [{ type: "BATTLE_MODE" }] })),
  ).toContain("conditions");
  expect(
    advancedReasons(
      effect({ target: { side: "ENEMY", selection: "HIGHEST", quantity: 1 } }),
    ),
  ).toContain("target selection");
  expect(
    advancedReasons(
      effect({
        target: { side: "ALLY", selection: "ALL", character_ids: ["ninja:a"] },
      }),
    ),
  ).toContain("target character_ids");
  expect(
    advancedReasons(
      effect({ actions: [{ type: "APPLY_STATUS", status_id: "status:seal" }] }),
    ),
  ).toContain("action APPLY_STATUS");
  expect(
    advancedReasons(
      effect({ lifetime: { type: "TIMED", duration_rounds: 2 } }),
    ),
  ).toContain("lifetime");
  expect(advancedReasons(effect({ awakening_group: "g" }))).toContain(
    "field awakening_group",
  );
});

it("lists the effect lists of each kind, per stage for sets", () => {
  const ninja: JsonObject = {
    talent: { name: "T", effects: [] },
    skills: [{ id: "skill:a", name: "A", effects: [] }],
  };
  expect(effectSites(ninja, "ninja_definition").map((s) => s.path)).toEqual([
    ["talent", "effects"],
    ["skills", 0, "effects"],
  ]);
  const set: JsonObject = {
    progression_stage_of_source: "BASE",
    set_bonuses: [{ required_pieces: 2, stage: "BASE", effects: [] }],
    variants: [
      {
        stage: "R1",
        piece_stats: [],
        set_bonuses: [{ required_pieces: 2, stage: "R1", effects: [] }],
      },
    ],
  };
  expect(effectSites(set, "equipment_set_definition", 0)[0].path).toEqual([
    "variants",
    0,
    "set_bonuses",
    0,
    "effects",
  ]);
  const accessory: JsonObject = {
    pair_bonuses: [{ category: "FORCE", stage: "BASE", effects: [] }],
    full_set_bonus: { required_pieces: 8, stage: "BASE", effects: [] },
  };
  expect(effectSites(accessory, "accessory_set_definition")).toHaveLength(2);
});

it("creates new static effects with a custom ID unused in the document", () => {
  const doc: JsonObject = {
    id: "ninja:custom:ai_ninja",
    talent: { effects: [effect({ id: "effect:custom:ai_ninja:1" })] },
  };
  const created = newStaticEffect(doc, "stat:attack");
  expect(created.id).toBe("effect:custom:ai_ninja:2");
  expect(advancedReasons(created)).toEqual([]);
});
