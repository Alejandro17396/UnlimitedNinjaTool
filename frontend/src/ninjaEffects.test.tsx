import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type {
  Comparator,
  NinjaEffectCriterion,
  NinjaFilterOptions,
  NinjaQuery,
  Summary,
} from "./api";
import { NinjaSelector } from "./NinjaSelector";
import { chipTexts } from "./NinjaFilters";
import {
  atomsOf,
  expandBlock,
  groupAtoms,
  type EffectLine,
} from "./ninjaEffects";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

// The static-effect editor works with blocks (targets x effects, direction and amount in words)
// and sends Rust the same atomic criteria as ever. These tests pin the translation, the grouping
// and what the expanded atoms mean under Match ALL / ANY; the matching itself is Rust's.

const percent = {
  id: "ADD_PERCENT_POINTS|ADDITIVE",
  label: "Percentage points",
  unit: "%",
};
const magnitude = {
  id: "REDUCE_PERCENT_POINTS|ADDITIVE",
  label: "Percentage points reduction",
  unit: "%",
};
const NATURES = ["EARTH", "WATER", "THUNDER", "FIRE"];
const natureTarget = (n: string) => ({
  id: `ALLY:${n}`,
  side: "ALLY" as const,
  nature: n,
  label: `Allies · ${n[0]}${n.slice(1).toLowerCase()}`,
  stat_ids: ["stat:control_resistance", "stat:final_damage_reduction"],
});
const options: NinjaFilterOptions = {
  attributes: [{ code: "FORCE", label: "Force" }],
  targets: [
    {
      id: "SELF",
      side: "SELF",
      nature: null,
      label: "Self",
      stat_ids: ["stat:attack", "stat:control_resistance"],
    },
    {
      id: "SELF:VS:ANY:EARTH",
      side: "SELF",
      nature: null,
      opponent: { role: null, nature: "EARTH" },
      label: "Self · CC vs enemies · Earth",
      stat_ids: ["stat:control_resistance"],
    },
    {
      id: "ALLY",
      side: "ALLY",
      nature: null,
      label: "All allies",
      stat_ids: ["stat:control_resistance", "stat:final_damage_reduction"],
    },
    ...NATURES.map(natureTarget),
    {
      id: "ALLY:VS:ANY:EARTH",
      side: "ALLY",
      nature: null,
      opponent: { role: null, nature: "EARTH" },
      label: "All allies · CC vs enemies · Earth",
      stat_ids: ["stat:control_resistance"],
    },
    {
      id: "ALLY:VS:ANY:WATER",
      side: "ALLY",
      nature: null,
      opponent: { role: null, nature: "WATER" },
      label: "All allies · CC vs enemies · Water",
      stat_ids: ["stat:control_resistance"],
    },
    {
      id: "ENEMY",
      side: "ENEMY",
      nature: null,
      label: "All enemies",
      stat_ids: ["stat:attack", "stat:shield"],
    },
  ],
  stages: [{ stage: "BASE", label: "No awakening" }],
  stats: [
    { stat_id: "stat:attack", label: "Attack", kinds: [percent] },
    {
      stat_id: "stat:control_resistance",
      label: "CC Resistance",
      kinds: [percent],
    },
    {
      stat_id: "stat:final_damage_reduction",
      label: "Final Damage Reduction",
      kinds: [percent],
    },
    // Stores a reduction as a positive magnitude.
    { stat_id: "stat:shield", label: "Shield Break", kinds: [magnitude] },
  ],
};
const line = (over: Partial<EffectLine>): EffectLine => ({
  stat_id: "stat:attack",
  kind: null,
  direction: "INCREASE",
  amount: "AT_LEAST",
  comparator: "GTE",
  value: 30,
  ...over,
});
const atom = (
  side: "SELF" | "ALLY" | "ENEMY",
  nature: string | null,
  stat_id: string,
  comparator: Comparator,
  value: number,
): NinjaEffectCriterion => ({
  target: { side, nature },
  stat_id,
  kind: null,
  comparator,
  value,
});
// The comparison Rust makes (`Comparator::holds`) on the summed, signed contribution.
const holds = (c: Comparator, calculated: number, required: number) => {
  const eps = 1e-9 * Math.max(Math.abs(required), Math.abs(calculated), 1);
  return {
    GTE: calculated >= required - eps,
    LTE: calculated <= required + eps,
    EQ: Math.abs(calculated - required) <= eps,
    GT: calculated > required + eps,
    LT: calculated < required - eps,
  }[c];
};
const satisfies = (
  atoms: NinjaEffectCriterion[],
  value: number | undefined,
  mode: "ALL" | "ANY",
) => {
  const results = atoms.map(
    (a) => value !== undefined && holds(a.comparator, value, a.value),
  );
  return mode === "ALL" ? results.every(Boolean) : results.some(Boolean);
};

describe("direction and amount become the signed comparison", () => {
  const cases: [Partial<EffectLine>, [Comparator, number][]][] = [
    [{ direction: "INCREASE", amount: "AT_LEAST" }, [["GTE", 30]]],
    [{ direction: "INCREASE", amount: "EXACTLY" }, [["EQ", 30]]],
    [{ direction: "INCREASE", amount: "ANY" }, [["GT", 0]]],
    [{ direction: "REDUCE", amount: "AT_LEAST" }, [["LTE", -30]]],
    [{ direction: "REDUCE", amount: "EXACTLY" }, [["EQ", -30]]],
    [{ direction: "REDUCE", amount: "ANY" }, [["LT", 0]]],
    [
      { direction: "INCREASE", amount: "AT_MOST" },
      [
        ["LTE", 30],
        ["GT", 0],
      ],
    ],
    [
      { direction: "REDUCE", amount: "AT_MOST" },
      [
        ["GTE", -30],
        ["LT", 0],
      ],
    ],
    [{ direction: "SIGNED", comparator: "LT", value: -5 }, [["LT", -5]]],
  ];
  it.each(cases)("%j", (over, expected) => {
    expect(
      atomsOf(line(over), false).map((a) => [a.comparator, a.value]),
    ).toEqual(expected);
  });
  it("never flips the sign of a contribution type that stores a magnitude", () => {
    expect(
      atomsOf(line({ direction: "REDUCE", amount: "AT_LEAST" }), true),
    ).toEqual([{ comparator: "GTE", value: 30 }]);
    expect(atomsOf(line({ direction: "REDUCE", amount: "ANY" }), true)).toEqual(
      [{ comparator: "GT", value: 0 }],
    );
  });
  it("Reduce Attack by at least 30% excludes -25%, includes -30% and larger reductions", () => {
    const atoms = expandBlock(options, {
      targets: ["ENEMY"],
      lines: [{ line: line({ direction: "REDUCE", amount: "AT_LEAST" }) }],
    });
    expect(atoms).toEqual([
      {
        target: { side: "ENEMY", nature: null },
        stat_id: "stat:attack",
        kind: null,
        comparator: "LTE",
        value: -30,
      },
    ]);
    const hit = (v: number) => satisfies(atoms, v, "ALL");
    expect([-25, -29.99, 0, 10].map(hit)).toEqual([false, false, false, false]);
    expect([-30, -35, -80].map(hit)).toEqual([true, true, true]);
    // A missing contribution never matches.
    expect(satisfies(atoms, undefined, "ALL")).toBe(false);
  });
  it("Reduce at most excludes buffs and no change, which a bare comparison would let in", () => {
    const atoms = atomsOf(
      line({ direction: "REDUCE", amount: "AT_MOST" }),
      false,
    ).map((a) => ({
      ...a,
      target: { side: "ENEMY" as const, nature: null },
      stat_id: "stat:attack",
      kind: null,
    }));
    const hit = (v: number) => satisfies(atoms, v, "ALL");
    expect([-10, -30].map(hit)).toEqual([true, true]);
    expect([-31, 0, 5].map(hit)).toEqual([false, false, false]);
    // Under ANY the two conditions would be alternatives and let everything in: it is refused.
    expect(satisfies(atoms, 5, "ANY")).toBe(true);
  });
});

describe("blocks expand to the atoms Rust evaluates", () => {
  const block = {
    targets: ["ALLY:EARTH", "ALLY:WATER", "ALLY:THUNDER"],
    lines: [
      { line: line({ stat_id: "stat:control_resistance", value: 25 }) },
      {
        line: line({
          stat_id: "stat:final_damage_reduction",
          value: 20,
        }),
      },
    ],
  };
  it("multiplies receiver Natures by effects, each effect keeping its own value", () => {
    const atoms = expandBlock(options, block);
    expect(atoms).toHaveLength(6);
    expect(
      atoms.map((a) => [a.target.nature, a.stat_id, a.comparator, a.value]),
    ).toEqual([
      ["EARTH", "stat:control_resistance", "GTE", 25],
      ["EARTH", "stat:final_damage_reduction", "GTE", 20],
      ["WATER", "stat:control_resistance", "GTE", 25],
      ["WATER", "stat:final_damage_reduction", "GTE", 20],
      ["THUNDER", "stat:control_resistance", "GTE", 25],
      ["THUNDER", "stat:final_damage_reduction", "GTE", 20],
    ]);
  });
  it("groups the six atoms back into ONE block of three Natures and two effects", () => {
    const blocks = groupAtoms(options, expandBlock(options, block));
    expect(blocks).toHaveLength(1);
    expect(blocks[0].family).toBe("ALLY");
    expect(blocks[0].targets).toEqual(block.targets);
    expect(blocks[0].lines.map((l) => [l.line.stat_id, l.line.value])).toEqual([
      ["stat:control_resistance", 25],
      ["stat:final_damage_reduction", 20],
    ]);
    // Grouping is deterministic: the same atoms always give the same blocks, and expanding them
    // gives the atoms back (the query stays the source of truth).
    const atoms = expandBlock(options, block);
    expect(groupAtoms(options, [...atoms])).toEqual(groupAtoms(options, atoms));
    const again = groupAtoms(options, atoms)[0];
    expect(
      expandBlock(options, {
        targets: again.targets,
        lines: again.lines,
      }).map((a) => `${a.target.nature}|${a.stat_id}|${a.value}`),
    ).toEqual(atoms.map((a) => `${a.target.nature}|${a.stat_id}|${a.value}`));
  });
  it("keeps differing values apart and reads each atom's chip back to its own atoms", () => {
    const atoms = [
      atom("ALLY", "EARTH", "stat:control_resistance", "GTE", 25),
      atom("ALLY", "WATER", "stat:control_resistance", "GTE", 30),
      atom("ALLY", "EARTH", "stat:final_damage_reduction", "GTE", 20),
    ];
    const blocks = groupAtoms(options, atoms);
    // Earth + Water do not share CC 25/30: three lines in two blocks, none lost.
    const lines = blocks.flatMap((b) => b.lines);
    expect(lines.flatMap((l) => l.atoms).sort()).toEqual([0, 1, 2]);
    expect(lines).toHaveLength(3);
  });
  it("writes one compact chip per line", () => {
    const query: NinjaQuery = {
      stage: null,
      match_mode: "ALL",
      attributes: [],
      effects: expandBlock(options, block),
    };
    expect(chipTexts(options, query)).toEqual([
      "Allies · Earth, Water, Thunder · Increase CC Resistance by at least 25%",
      "Allies · Earth, Water, Thunder · Increase Final Damage Reduction by at least 20%",
    ]);
  });
  it("means every atom under Match ALL and one under Match ANY", () => {
    const atoms = expandBlock(options, block);
    // Only the Earth atoms hold (25 and 20), the others do not exist.
    const value = (a: NinjaEffectCriterion) =>
      a.target.nature === "EARTH" ? 99 : undefined;
    const all = atoms.every((a) => satisfies([a], value(a), "ALL"));
    const any = atoms.some((a) => satisfies([a], value(a), "ALL"));
    expect([all, any]).toEqual([false, true]);
  });
});

describe("receiver Nature and enemy Nature are different dimensions", () => {
  it("never merges Allies · Earth with All allies · CC vs enemies · Earth", () => {
    const atoms: NinjaEffectCriterion[] = [
      atom("ALLY", "EARTH", "stat:control_resistance", "GTE", 25),
      {
        target: {
          side: "ALLY",
          nature: null,
          opponent: { role: null, nature: "EARTH" },
        },
        stat_id: "stat:control_resistance",
        kind: null,
        comparator: "GTE",
        value: 25,
      },
    ];
    const blocks = groupAtoms(options, atoms);
    expect(blocks.map((b) => [b.family, b.targets])).toEqual([
      ["ALLY", ["ALLY:EARTH"]],
      ["ALLY_VS", ["ALLY:VS:ANY:EARTH"]],
    ]);
    expect(
      chipTexts(options, {
        stage: null,
        match_mode: "ALL",
        attributes: [],
        effects: atoms,
      }),
    ).toEqual([
      "Allies · Earth · Increase CC Resistance by at least 25%",
      "All allies · CC vs enemies · Earth · Increase CC Resistance by at least 25%",
    ]);
  });
});

describe("reading a query back into lines", () => {
  const read = (...atoms: NinjaEffectCriterion[]) =>
    groupAtoms(options, atoms).flatMap((b) =>
      b.lines.map(({ line: l }) => [l.direction, l.amount, l.value]),
    );
  it("recognises the shapes the editor writes and keeps the rest signed", () => {
    expect(read(atom("ENEMY", null, "stat:attack", "LTE", -30))).toEqual([
      ["REDUCE", "AT_LEAST", 30],
    ]);
    expect(read(atom("ENEMY", null, "stat:attack", "LT", 0))).toEqual([
      ["REDUCE", "ANY", 0],
    ]);
    expect(
      read(
        atom("ENEMY", null, "stat:attack", "GTE", -30),
        atom("ENEMY", null, "stat:attack", "LT", 0),
      ),
    ).toEqual([["REDUCE", "AT_MOST", 30]]);
    // A strict bound with a value has no human wording: it stays a signed comparison.
    expect(read(atom("ENEMY", null, "stat:attack", "LT", -30))).toEqual([
      ["SIGNED", "AT_LEAST", -30],
    ]);
    // A magnitude type is already a reduction.
    expect(read(atom("ENEMY", null, "stat:shield", "GTE", 20))).toEqual([
      ["REDUCE", "AT_LEAST", 20],
    ]);
  });
});

// ---- The editor -------------------------------------------------------------------------------

const ninjas: Summary[] = [
  {
    id: "ninja:natsu",
    name: "Natsu Dragneel",
    role: "Support",
    role_code: "SUPPORT",
    combat_type: "Genjutsu",
    combat_type_code: "GENJUTSU",
    portrait_id: null,
  },
];
const lastQuery = () =>
  (
    vi
      .mocked(invoke)
      .mock.calls.filter((c) => c[0] === "filter_ninjas")
      .at(-1)![1] as {
      query: NinjaQuery;
    }
  ).query;
beforeEach(() => {
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command) => {
    if (command === "list_ninjas") return ninjas;
    if (command === "get_ninja_filter_options") return options;
    if (command === "filter_ninjas")
      return { evaluated_ninjas: 1, unevaluable_ninjas: 0, matches: [] };
    throw new Error(String(command));
  });
});
async function openEditor() {
  const user = userEvent.setup();
  render(
    <NinjaSelector
      current={null}
      trigger={{ current: null }}
      onSelect={vi.fn()}
      onClose={vi.fn()}
    />,
  );
  const drawer = await screen.findByRole("dialog", { name: "Select a Ninja" });
  await within(drawer).findByRole("button", { name: "Select Natsu Dragneel" });
  await user.click(within(drawer).getByText("Advanced filters"));
  await user.click(
    await within(drawer).findByRole("button", { name: "Add static effect" }),
  );
  return { user, drawer };
}

describe("the block editor", () => {
  it("selects several receiver Natures and several effects in one block and sends the product", async () => {
    const { user, drawer } = await openEditor();
    await user.selectOptions(within(drawer).getByLabelText("Target 1"), "ALLY");
    for (const label of [
      "Allies · Earth",
      "Allies · Water",
      "Allies · Thunder",
    ])
      await user.click(within(drawer).getByRole("checkbox", { name: label }));
    await user.click(
      within(drawer).getByRole("checkbox", { name: "All allies" }),
    );
    await user.selectOptions(
      within(drawer).getByLabelText("Stat 1"),
      "stat:control_resistance",
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "25");
    await user.click(
      within(drawer).getByRole("button", { name: "Add effect to block 1" }),
    );
    await user.selectOptions(
      within(drawer).getByLabelText("Stat 2"),
      "stat:final_damage_reduction",
    );
    await user.type(within(drawer).getByLabelText("Value 2"), "20");
    // Two effects x three Natures: one block, not six rows.
    expect(
      within(drawer).getAllByRole("group", { name: /^Static effect / }),
    ).toHaveLength(1);
    expect(
      within(drawer).getByText("Expands to 6 criteria for Rust."),
    ).toBeVisible();
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(lastQuery().effects).toHaveLength(6));
    expect(
      lastQuery().effects.map((e) => [
        e.target.nature,
        e.stat_id,
        e.comparator,
        e.value,
      ]),
    ).toEqual([
      ["EARTH", "stat:control_resistance", "GTE", 25],
      ["EARTH", "stat:final_damage_reduction", "GTE", 20],
      ["WATER", "stat:control_resistance", "GTE", 25],
      ["WATER", "stat:final_damage_reduction", "GTE", 20],
      ["THUNDER", "stat:control_resistance", "GTE", 25],
      ["THUNDER", "stat:final_damage_reduction", "GTE", 20],
    ]);
    // Two chips, not six; the applied query is shown as the same block again when edited.
    const summary = within(drawer).getByRole("region", {
      name: "Applied advanced filters",
    });
    expect(
      within(summary).getByText(
        "Allies · Earth, Water, Thunder · Increase CC Resistance by at least 25%",
      ),
    ).toBeVisible();
    // Removing a chip removes exactly its three atoms.
    await user.click(
      within(summary).getByRole("button", {
        name: /^Remove filter Allies · Earth, Water, Thunder · Increase CC Resistance/,
      }),
    );
    await waitFor(() => expect(lastQuery().effects).toHaveLength(3));
    expect(new Set(lastQuery().effects.map((e) => e.stat_id))).toEqual(
      new Set(["stat:final_damage_reduction"]),
    );
    await user.click(
      within(drawer).getByRole("button", { name: "Edit filters" }),
    );
    expect(
      within(drawer).getAllByRole("group", { name: /^Static effect / }),
    ).toHaveLength(1);
    expect(
      within(drawer).getByRole("checkbox", { name: "Allies · Water" }),
    ).toBeChecked();
  });

  it("offers only the stats every selected target receives", async () => {
    const { user, drawer } = await openEditor();
    const stats = () =>
      within(within(drawer).getByLabelText("Stat 1"))
        .getAllByRole("option")
        .map((o) => o.textContent);
    await user.selectOptions(within(drawer).getByLabelText("Target 1"), "ALLY");
    expect(stats()).toEqual(["CC Resistance", "Final Damage Reduction"]);
    await user.selectOptions(
      within(drawer).getByLabelText("Target 1"),
      "ENEMY",
    );
    expect(stats()).toEqual(["Attack", "Shield Break"]);
  });

  it("keeps receiver Nature and enemy Nature as different controls", async () => {
    const { user, drawer } = await openEditor();
    await user.selectOptions(within(drawer).getByLabelText("Target 1"), "ALLY");
    expect(
      within(drawer).getByText(
        "Receivers (Nature of the allies that receive it)",
      ),
    ).toBeVisible();
    await user.selectOptions(
      within(drawer).getByLabelText("Target 1"),
      "ALLY_VS",
    );
    expect(
      within(drawer).getByText(
        "Against enemies of (Role / Nature of the enemy)",
      ),
    ).toBeVisible();
    await user.type(within(drawer).getByLabelText("Value 1"), "30");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(lastQuery().effects).toHaveLength(1));
    expect(lastQuery().effects[0].target).toEqual({
      side: "ALLY",
      nature: null,
      opponent: { role: null, nature: "EARTH" },
    });
  });

  it("writes Reduce Attack by at least 30% as LTE -30 and respects magnitude types", async () => {
    const { user, drawer } = await openEditor();
    await user.selectOptions(
      within(drawer).getByLabelText("Target 1"),
      "ENEMY",
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "30");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(lastQuery().effects).toHaveLength(1));
    expect(lastQuery().effects[0]).toMatchObject({
      stat_id: "stat:attack",
      comparator: "LTE",
      value: -30,
    });
    expect(
      within(drawer).getByText("All enemies · Reduce Attack by at least 30%"),
    ).toBeVisible();
    // A magnitude contribution type is a reduction already: no sign flip, no "Increase".
    await user.click(
      within(drawer).getByRole("button", { name: "Edit filters" }),
    );
    await user.selectOptions(
      within(drawer).getByLabelText("Stat 1"),
      "stat:shield",
    );
    expect(within(drawer).getByLabelText("Direction 1")).toHaveValue("REDUCE");
    expect(
      within(within(drawer).getByLabelText("Direction 1")).getByRole("option", {
        name: "Increase",
      }),
    ).toBeDisabled();
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() =>
      expect(lastQuery().effects[0].stat_id).toBe("stat:shield"),
    );
    expect(lastQuery().effects[0]).toMatchObject({
      comparator: "GTE",
      value: 30,
    });
  });

  it("any amount follows the direction and At most is refused under Match ANY", async () => {
    const { user, drawer } = await openEditor();
    await user.selectOptions(
      within(drawer).getByLabelText("Target 1"),
      "ENEMY",
    );
    await user.selectOptions(within(drawer).getByLabelText("Amount 1"), "ANY");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(lastQuery().effects).toHaveLength(1));
    expect(lastQuery().effects[0]).toMatchObject({
      comparator: "LT",
      value: 0,
    });
    await user.click(
      within(drawer).getByRole("button", { name: "Edit filters" }),
    );
    // At most: two conditions that must both hold, so Match ANY cannot express it.
    await user.selectOptions(
      within(drawer).getByLabelText("Amount 1"),
      "AT_MOST",
    );
    await user.type(within(drawer).getByLabelText("Value 1"), "30");
    expect(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    ).toBeEnabled();
    await user.selectOptions(within(drawer).getByLabelText("Match"), "ANY");
    expect(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    ).toBeDisabled();
    expect(
      within(drawer).getAllByText(/“At most” needs Match ALL/).length,
    ).toBeGreaterThan(0);
    await user.selectOptions(within(drawer).getByLabelText("Match"), "ALL");
    await user.click(
      within(drawer).getByRole("button", { name: "Apply filters" }),
    );
    await waitFor(() => expect(lastQuery().effects).toHaveLength(2));
    expect(lastQuery().effects.map((e) => [e.comparator, e.value])).toEqual([
      ["GTE", -30],
      ["LT", 0],
    ]);
  });

  it("explains Match ALL and Match ANY in terms of the generated criteria", async () => {
    const { user, drawer } = await openEditor();
    expect(
      within(drawer).getByText(/^Match ALL: every generated criterion/),
    ).toBeVisible();
    await user.selectOptions(within(drawer).getByLabelText("Match"), "ANY");
    expect(
      within(drawer).getByText(/^Match ANY: one generated criterion is enough/),
    ).toBeVisible();
  });
});
