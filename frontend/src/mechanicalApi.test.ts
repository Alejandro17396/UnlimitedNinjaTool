import { expect, it } from "vitest";
import {
  decodeMechanicalExplanation,
  type MechanicalExplanationWire,
} from "./mechanicalApi";
it("restores shared atoms without losing operation, requirements or signed provenance", () => {
  const atom = {
    value: -30,
    signal: {
      stat_id: "stat:control_rate",
      operation: "REDUCE_PERCENT_POINTS",
    },
    recipients: {
      selector: {
        side: "ENEMY",
        roles: [],
        natures: ["WIND"],
        genders: [],
        combat_types: [],
        character_ids: [],
        character_group_ids: [],
      },
    },
    availability: { level: "FORMATION", trigger: "ALWAYS" },
    provenance: { effect_id: "cc-wind", action_index: 0 },
  };
  const wire = {
    atoms: [atom],
    witnesses: [{ robustness: [{ atom: 0 }] }],
    envelopes: [
      {
        scenarios: [
          {
            impact: {
              anti_control: {
                value: 30,
                parts: [{ atom: 0, signed_shift: 30 }],
              },
            },
          },
        ],
      },
    ],
  } as unknown as MechanicalExplanationWire;
  const decoded = decodeMechanicalExplanation(wire);
  expect(
    decoded.envelopes[0].scenarios[0].impact.anti_control.parts[0].atom,
  ).toEqual(atom);
  expect(decoded.witnesses[0].robustness[0].atom).toEqual(atom);
  expect(
    decoded.envelopes[0].scenarios[0].impact.anti_control.parts[0].signed_shift,
  ).toBe(30);
});
