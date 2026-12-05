import { useState } from "react";
import { existsSync, readFileSync } from "node:fs";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { AccessoryBuilder, emptyAccessoryLoadout } from "./AccessoryBuilder";
import type {
  AccessoryFilterGroup,
  AccessoryFilterResult,
  AccessoryGroupMatch,
  AccessoryOption,
  AccessoryQuery,
  SemanticOptions,
} from "./api";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

// The tests stand in for Rust. They decide which sets match and which pieces a scope stands for,
// exactly the parts the UI must never decide itself.
const percent = {
  id: "ADD_PERCENT_POINTS|ADDITIVE",
  label: "Percentage points",
  unit: "%",
};
const scope = (
  id: string,
  label: string,
  short: string,
  unit: string,
  aggregation: boolean,
  projection: boolean,
) => ({ id, label, short_label: short, unit, aggregation, projection });
const semantic: SemanticOptions = {
  scopes: [
    scope("FORCE", "Force pair", "Force", "pair", false, true),
    scope("CHAKRA", "Chakra pair", "Chakra", "pair", false, true),
    scope("AGILITY", "Agility pair", "Agility", "pair", false, true),
    scope("POWER", "Power pair", "Power", "pair", false, true),
    scope(
      "FULL_SET",
      "Full Set / 8-piece",
      "Full Set",
      "full set",
      true,
      false,
    ),
  ],
  stages: [
    { stage: "BASE", label: "BASE" },
    { stage: "R1", label: "R1" },
    { stage: "UNSPECIFIED", label: "Stage not recorded" },
  ],
  stats: [
    { stat_id: "stat:attack", label: "Attack", kinds: [percent] },
    { stat_id: "stat:cc", label: "CC Resistance", kinds: [percent] },
    { stat_id: "stat:hp", label: "HP", kinds: [percent] },
  ],
};

const slotKeys = [
  "headband",
  "necklace",
  "pendant",
  "amulet",
  "bangle",
  "bracelet",
  "gloves",
  "ring",
];
const pairSlots: Record<string, string[]> = {
  FORCE: ["headband", "necklace"],
  CHAKRA: ["pendant", "amulet"],
  AGILITY: ["bangle", "bracelet"],
  POWER: ["gloves", "ring"],
};
const sets: Record<string, { name: string; stages: string[] }> = {
  guren: { name: "Guren", stages: ["BASE"] },
  izanami: { name: "Izanami", stages: ["BASE", "R1"] },
  radiance: { name: "Radiance", stages: ["BASE"] },
  senju: { name: "Senju", stages: ["UNSPECIFIED"] },
};
const options: AccessoryOption[] = Object.entries(sets)
  .sort((a, b) => a[1].name.localeCompare(b[1].name))
  .flatMap(([id, set]) =>
    slotKeys.flatMap((slot, i) =>
      set.stages.map((stage) => ({
        set_id: `accessory_set:${id}`,
        set_name: set.name,
        piece_id: `accessory_piece:${id}_${slot}`,
        stage,
        stage_label: stage === "UNSPECIFIED" ? "Stage not recorded" : stage,
        slot: slot.toUpperCase() as AccessoryOption["slot"],
        attribute_family: (["FORCE", "CHAKRA", "AGILITY", "POWER"] as const)[
          Math.floor(i / 2)
        ],
        pair_family: ["FORCE", "CHAKRA", "AGILITY", "POWER"][Math.floor(i / 2)],
        name: `${set.name} ${slot[0].toUpperCase()}${slot.slice(1)}`,
        stats: [{ label: "Recorded stat", value: "68000", growth: null }],
        asset_id: null,
      })),
    ),
  );

/** Which sets/stages match a scope for a given first-criterion value (a stand-in table). */
function matching(g: AccessoryFilterGroup): [string, string[]][] {
  const v = g.criteria[0].value;
  const table: Record<string, [string, string[]][]> = {
    FORCE:
      v > 100
        ? []
        : v > 25
          ? [["izanami", ["R1"]]]
          : [
              ["guren", ["BASE"]],
              ["izanami", ["BASE", "R1"]],
            ],
    CHAKRA:
      v > 30
        ? []
        : [
            ["izanami", ["R1"]],
            ["radiance", ["BASE"]],
          ],
    AGILITY: v > 20 ? [] : [["senju", ["UNSPECIFIED"]]],
    POWER: [["guren", ["BASE"]]],
    FULL_SET: [["izanami", ["BASE", "R1"]]],
  };
  const stage = g.stage;
  return table[g.scope]
    .map(([id, stages]): [string, string[]] => [
      id,
      stage ? stages.filter((s) => s === stage) : stages,
    ])
    .filter(([, stages]) => stages.length > 0);
}
function answer(query: AccessoryQuery): AccessoryFilterResult {
  const candidates = new Map<string, AccessoryFilterResult["candidates"][0]>();
  const groups = query.groups.map((g) => {
    const info = semantic.scopes.find((s) => s.id === g.scope)!;
    const projection = info.projection ? g.projection : "ENTIRE_MATCHING_SET";
    const found = matching(g).map(([id, stages]): AccessoryGroupMatch => {
      const slots =
        projection === "MATCHING_PAIR" ? pairSlots[g.scope] : slotKeys;
      const piece_ids = slots.map((slot) => `accessory_piece:${id}_${slot}`);
      for (const piece of piece_ids) {
        const key = `${id}|${piece}`;
        const reason = {
          scope: g.scope,
          tag: `${info.short_label.toUpperCase()} MATCH`,
          stages: stages.map((stage) => ({
            stage,
            label: stage === "UNSPECIFIED" ? "Stage not recorded" : stage,
          })),
        };
        const known = candidates.get(key);
        if (known) known.reasons.push(reason);
        else
          candidates.set(key, {
            set_id: `accessory_set:${id}`,
            piece_id: piece,
            reasons: [reason],
          });
      }
      return {
        set_id: `accessory_set:${id}`,
        set_name: sets[id].name,
        piece_ids,
        stages: stages.map((stage) => ({
          stage,
          stage_label: stage === "UNSPECIFIED" ? "Stage not recorded" : stage,
          ignored_effects: 1,
          criteria: g.criteria.map((c) => ({
            stat_id: c.stat_id,
            stat_label: "CC Resistance",
            kind_id: null,
            kind_label: null,
            comparator: c.comparator,
            comparator_symbol: ">=",
            required: c.value,
            required_text: `${c.value}%`,
            calculated: 30,
            calculated_text: "+30%",
            matched: true,
            contributions: [
              {
                label: info.label,
                stage,
                stage_label: stage,
                value: "+30%",
              },
            ],
          })),
        })),
      };
    });
    return {
      scope: g.scope,
      scope_label: info.label,
      short_label: info.short_label,
      unit: info.unit,
      aggregation: g.aggregation,
      projection,
      evaluated_sets: 4,
      matches: found,
    } as AccessoryFilterResult["groups"][0];
  });
  return { groups, candidates: [...candidates.values()] };
}
const emptyBuild = {
  previews: [],
  equipped: [],
  complete: false,
  active_bonuses: [],
  summary: [],
  ledger: [],
  conditional_effects: [],
  raw: {},
  pairs: [],
  full_set: {
    family: null,
    category: null,
    slots: [],
    state: "MISSING_PIECES",
    active: false,
    reason: null,
    set_id: null,
    set_name: null,
    stage: null,
    stage_label: null,
    support: null,
    bonus: null,
  },
};
beforeEach(() => {
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    switch (command) {
      case "get_accessory_builder_options":
        return { pieces: options, sets: [], semantic };
      case "evaluate_accessory_build":
        return emptyBuild;
      case "filter_accessory_sets":
        return answer((args as { query: AccessoryQuery }).query);
      default:
        throw new Error(String(command));
    }
  });
});
const queries = () =>
  vi
    .mocked(invoke)
    .mock.calls.filter((c) => c[0] === "filter_accessory_sets")
    .map((c) => (c[1] as { query: AccessoryQuery }).query);

function Harness() {
  const [loadout, setLoadout] = useState(emptyAccessoryLoadout);
  return <AccessoryBuilder loadout={loadout} onChange={setLoadout} />;
}
const library = () => screen.getByRole("region", { name: "Accessory Library" });
const drawer = () => screen.getByRole("dialog", { name: "Advanced filters" });
const summary = () =>
  screen.getByRole("region", { name: "Applied advanced filters" });
const group = (name: string) =>
  within(drawer()).getByRole("group", { name: `${name} filter` });
type User = ReturnType<typeof userEvent.setup>;
async function ready() {
  await screen.findByRole("region", { name: "Accessory Library" });
  const browse = screen.queryByRole("button", { name: "Browse by piece" });
  if (browse) await userEvent.click(browse);
  await within(library()).findAllByText(/\d+ results/);
}
async function openDrawer(user: User) {
  await user.click(
    within(library()).getByRole("button", { name: /^Advanced Filters/ }),
  );
  return drawer();
}
async function addScope(user: User, label: string, value: string) {
  await user.click(
    within(drawer()).getByRole("button", { name: `+ ${label}` }),
  );
  const g = group(label);
  const input = within(g).getByRole("spinbutton", { name: /Value 1$/ });
  await user.clear(input);
  await user.type(input, value);
  return g;
}
const apply = (user: User) =>
  user.click(within(drawer()).getByRole("button", { name: "Apply" }));
const cards = () =>
  within(library())
    .queryAllByRole("article")
    .map((a) => a.querySelector("strong")!.textContent!);
/** Applies the filters and waits for the answer to reach the summary. */
async function applyAndWait(user: User, text: RegExp | string) {
  await apply(user);
  await waitFor(() =>
    expect(within(summary()).getByRole("status")).toHaveTextContent(text),
  );
}

it("keeps the simple filters and offers one button per scope only when it has no filter yet", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  expect(within(library()).getAllByRole("combobox")).toHaveLength(2);
  await openDrawer(user);
  const adders = within(drawer()).getAllByRole("button", { name: /^\+ / });
  expect(adders.map((b) => b.textContent)).toEqual([
    "+ Force pair",
    "+ Chakra pair",
    "+ Agility pair",
    "+ Power pair",
    "+ Full Set / 8-piece",
  ]);
  await user.click(adders[0]);
  // A scope has at most one filter group: its button is disabled, the group is edited instead.
  expect(
    within(drawer()).getByRole("button", { name: "+ Force pair" }),
  ).toBeDisabled();
  expect(
    within(drawer()).getAllByRole("group", { name: "Force pair filter" }),
  ).toHaveLength(1);
  await user.click(
    within(drawer()).getByRole("button", { name: "+ Chakra pair" }),
  );
  expect(
    within(drawer()).getAllByRole("group", { name: /pair filter$/ }),
  ).toHaveLength(2);
});

it("shows only the matching pair by default and counts pairs instead of sets", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  const force = await addScope(user, "Force pair", "25");
  expect(within(force).getByLabelText("Results")).toHaveValue("MATCHING_PAIR");
  expect(within(force).getByLabelText("Stage")).toHaveValue("");
  expect(within(force).getByLabelText("Match")).toHaveValue("ALL");
  await applyAndWait(user, "2 matching pairs · 4 visible pieces");
  expect(queries()).toEqual([
    {
      groups: [
        {
          scope: "FORCE",
          aggregation: "BONUS_ONLY",
          stage: null,
          match_mode: "ALL",
          criteria: [
            {
              stat_id: "stat:attack",
              kind: null,
              comparator: "GTE",
              value: 25,
            },
          ],
          projection: "MATCHING_PAIR",
        },
      ],
    },
  ]);
  // Two headbands and two necklaces; the other six pieces of those sets are not candidates.
  expect(within(library()).getByText("4 results")).toBeInTheDocument();
  await user.click(
    within(library())
      .getByRole("button", { name: "Next" })
      .closest("div")!
      .querySelector("button:last-child")!,
  );
  expect(cards().every((c) => /Headband|Necklace/.test(c))).toBe(true);
  expect(within(summary()).getByText(/FORCE/)).toBeInTheDocument();
  expect(within(summary()).getByText(/2 pairs/)).toBeInTheDocument();
});

it("can project the entire matching set without changing what matches", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  const force = await addScope(user, "Force pair", "25");
  await user.selectOptions(
    within(force).getByLabelText("Results"),
    "Entire matching set",
  );
  await applyAndWait(user, "2 matching pairs · 16 visible pieces");
  expect(queries()[0].groups[0].projection).toBe("ENTIRE_MATCHING_SET");
  expect(within(summary()).getByText(/entire set/)).toBeInTheDocument();
  expect(within(library()).getByText("16 results")).toBeInTheDocument();
});

it("searches several zones independently and unites their pieces once each", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  await addScope(user, "Force pair", "25");
  await addScope(user, "Chakra pair", "30");
  await applyAndWait(user, "4 matching pairs · 8 visible pieces");
  expect(queries()[0].groups.map((g) => g.scope)).toEqual(["FORCE", "CHAKRA"]);
  // One card per group in the summary, and the button counts filters.
  expect(within(summary()).getAllByRole("listitem")).toHaveLength(2);
  expect(
    within(library()).getByRole("button", { name: "Advanced Filters · 2" }),
  ).toBeInTheDocument();
  // Each piece is a single card, whichever group made it a candidate.
  const user2 = user;
  await user2.type(within(library()).getByRole("searchbox"), "Izanami");
  expect(cards().sort()).toEqual([
    "Izanami Amulet",
    "Izanami Headband",
    "Izanami Necklace",
    "Izanami Pendant",
  ]);
  const headband = within(library()).getByRole("button", {
    name: "Izanami Headband — FORCE MATCH",
  });
  expect(headband).toHaveTextContent("FORCE MATCH · BASE, R1");
  expect(
    within(library()).getByRole("button", {
      name: "Izanami Pendant — CHAKRA MATCH",
    }),
  ).toHaveTextContent("CHAKRA MATCH · R1");
  expect(
    within(library()).queryByRole("button", { name: /Izanami Ring/ }),
  ).toBeNull();
});

it("keeps every reason when several groups project the same piece, on one card", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  const force = await addScope(user, "Force pair", "25");
  await user.selectOptions(
    within(force).getByLabelText("Results"),
    "Entire matching set",
  );
  await addScope(user, "Chakra pair", "30");
  await addScope(user, "Full Set / 8-piece", "1");
  await applyAndWait(user, /matching full set/);
  await user.type(within(library()).getByRole("searchbox"), "Izanami Pendant");
  expect(cards()).toEqual(["Izanami Pendant"]);
  for (const tag of ["FORCE MATCH", "CHAKRA MATCH", "FULL SET MATCH"])
    expect(
      within(library()).getByRole("button", {
        name: `Izanami Pendant — ${tag}`,
      }),
    ).toBeInTheDocument();
  expect(within(summary()).getByRole("status")).toHaveTextContent(
    "4 matching pairs · 1 matching full set · 1 visible piece",
  );
});

it("Full Set has no pair projection choice and always projects eight pieces", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  const full = await addScope(user, "Full Set / 8-piece", "1");
  expect(within(full).queryByLabelText("Results")).toBeNull();
  expect(within(full).getByLabelText("Evaluation")).toBeInTheDocument();
  await user.selectOptions(
    within(full).getByLabelText("Evaluation"),
    "CUMULATIVE",
  );
  await applyAndWait(user, "1 matching full set · 8 visible pieces");
  expect(queries()[0].groups[0]).toMatchObject({
    scope: "FULL_SET",
    aggregation: "CUMULATIVE",
    projection: "ENTIRE_MATCHING_SET",
  });
});

it("edits a scope, removes another and Cancel restores the applied filters", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  await addScope(user, "Force pair", "25");
  await addScope(user, "Chakra pair", "30");
  await applyAndWait(user, "4 matching pairs");
  const before = queries().length;
  // Edit Force and remove Chakra in the draft: the Library keeps the applied query meanwhile.
  await openDrawer(user);
  const force = group("Force pair");
  const value = within(force).getByRole("spinbutton", {
    name: "Force Value 1",
  });
  expect(value).toHaveValue(25);
  await user.clear(value);
  await user.type(value, "26");
  await user.click(
    within(drawer()).getByRole("button", { name: "Remove Chakra filter" }),
  );
  expect(
    within(drawer()).queryByRole("group", { name: "Chakra pair filter" }),
  ).toBeNull();
  expect(
    within(drawer()).getByRole("button", { name: "+ Chakra pair" }),
  ).toBeEnabled();
  expect(within(summary()).getAllByRole("listitem")).toHaveLength(2);
  expect(queries()).toHaveLength(before);
  await user.click(within(drawer()).getByRole("button", { name: "Cancel" }));
  expect(within(summary()).getAllByRole("listitem")).toHaveLength(2);
  expect(queries()).toHaveLength(before);
  // Reopen: still the applied values; now Apply the same edit.
  await openDrawer(user);
  expect(
    within(group("Force pair")).getByRole("spinbutton", {
      name: "Force Value 1",
    }),
  ).toHaveValue(25);
  const again = within(group("Force pair")).getByRole("spinbutton", {
    name: "Force Value 1",
  });
  await user.clear(again);
  await user.type(again, "26");
  await user.click(
    within(drawer()).getByRole("button", { name: "Remove Chakra filter" }),
  );
  await applyAndWait(user, "1 matching pair · 2 visible pieces");
  expect(
    queries()
      .at(-1)!
      .groups.map((g) => g.scope),
  ).toEqual(["FORCE"]);
  expect(within(summary()).getAllByRole("listitem")).toHaveLength(1);
});

it("several criteria inside one scope, with ALL or ANY inside that scope only", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  const force = await addScope(user, "Force pair", "25");
  await user.click(
    within(force).getByRole("button", { name: "Force Add criterion" }),
  );
  await user.selectOptions(within(force).getByLabelText("Force Stat 2"), "HP");
  await user.type(within(force).getByLabelText("Force Value 2"), "20");
  await user.selectOptions(within(force).getByLabelText("Match"), "Match ANY");
  await user.selectOptions(within(force).getByLabelText("Stage"), "R1");
  await addScope(user, "Chakra pair", "30");
  await applyAndWait(user, /matching pair/);
  const [forceGroup, chakraGroup] = queries()[0].groups;
  expect(forceGroup).toMatchObject({
    scope: "FORCE",
    match_mode: "ANY",
    stage: "R1",
  });
  expect(forceGroup.criteria).toHaveLength(2);
  // ALL/ANY belongs to the group: Chakra keeps its own.
  expect(chakraGroup).toMatchObject({
    scope: "CHAKRA",
    match_mode: "ALL",
    stage: null,
  });
  const chip = within(summary()).getAllByRole("listitem")[0];
  expect(chip).toHaveTextContent("FORCE · ANY · 2 criteria · R1");
});

it("Apply needs every filter to have valid criteria and an empty draft removes the filter", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  await user.click(
    within(drawer()).getByRole("button", { name: "+ Force pair" }),
  );
  const applyButton = within(drawer()).getByRole("button", { name: "Apply" });
  expect(applyButton).toBeDisabled();
  await user.click(
    within(drawer()).getByRole("button", { name: "Force Remove criterion 1" }),
  );
  expect(applyButton).toBeDisabled();
  await user.click(within(drawer()).getByRole("button", { name: "Clear" }));
  expect(within(drawer()).queryByRole("group", { name: /filter$/ })).toBeNull();
  expect(applyButton).toBeEnabled();
  await user.click(applyButton);
  expect(
    screen.queryByRole("region", { name: "Applied advanced filters" }),
  ).toBeNull();
  expect(queries()).toHaveLength(0);
});

it("chips remove a scope, and the simple filters act after the semantic candidates", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  await addScope(user, "Force pair", "25");
  await addScope(user, "Chakra pair", "30");
  await applyAndWait(user, "8 visible pieces");
  await user.selectOptions(
    within(library()).getByLabelText("Filter by slot"),
    "Necklace",
  );
  // Only the necklaces that were already candidates.
  expect(cards().sort()).toEqual(["Guren Necklace", "Izanami Necklace"]);
  expect(within(summary()).getByRole("status")).toHaveTextContent(
    "2 visible pieces",
  );
  await user.selectOptions(
    within(library()).getByLabelText("Filter by slot"),
    "",
  );
  await user.selectOptions(
    within(library()).getByLabelText("Filter by set"),
    "Radiance",
  );
  expect(cards().sort()).toEqual(["Radiance Amulet", "Radiance Pendant"]);
  await user.selectOptions(
    within(library()).getByLabelText("Filter by set"),
    "Senju",
  );
  expect(within(library()).getByText(/No pieces match/i)).toBeInTheDocument();
  await user.selectOptions(
    within(library()).getByLabelText("Filter by set"),
    "",
  );
  await user.click(
    within(summary()).getByRole("button", { name: "Remove Chakra filter" }),
  );
  await waitFor(() => expect(queries()).toHaveLength(2));
  expect(queries()[1].groups.map((g) => g.scope)).toEqual(["FORCE"]);
  await user.click(
    within(summary()).getByRole("button", { name: "Clear all" }),
  );
  expect(
    screen.queryByRole("region", { name: "Applied advanced filters" }),
  ).toBeNull();
  expect(within(library()).getByText("32 results")).toBeInTheDocument();
});

it("the summary is a wrapping row of cards, not a stack", () => {
  const path = ["frontend/src/style.css", "src/style.css"].find(existsSync)!;
  const css = readFileSync(path, "utf8");
  const rule = (selector: string) =>
    css.match(new RegExp(`${selector.replace(".", "\\.")}\\s*{([^}]*)}`))![1];
  expect(rule(".group-chips")).toMatch(/display:\s*flex/);
  expect(rule(".group-chips")).toMatch(/flex-wrap:\s*wrap/);
  expect(rule(".group-chip")).toMatch(/inline-flex/);
});

it("explains a pair match and leaves the Current Loadout alone", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await user.type(within(library()).getByRole("searchbox"), "Radiance Ring");
  await user.click(
    within(library()).getByRole("button", { name: "Add Radiance Ring" }),
  );
  const loadout = () => screen.getByRole("region", { name: "Current Loadout" });
  await within(loadout()).findByText(/1 \/ 8 equipped/);
  await user.clear(within(library()).getByRole("searchbox"));
  await openDrawer(user);
  await addScope(user, "Force pair", "25");
  await applyAndWait(user, "2 matching pairs");
  // Radiance is gone from the Library but stays equipped.
  expect(cards().every((c) => !c.startsWith("Radiance"))).toBe(true);
  expect(within(loadout()).getByText(/1 \/ 8 equipped/)).toBeInTheDocument();
  await user.type(within(library()).getByRole("searchbox"), "Guren Headband");
  const tag = within(library()).getByRole("button", {
    name: "Guren Headband — FORCE MATCH",
  });
  await user.click(tag);
  const panel = await screen.findByRole("region", {
    name: "Guren Headband — FORCE MATCH",
  });
  expect(panel).toHaveTextContent("SEMANTIC MATCH");
  expect(panel).toHaveTextContent(
    "Force pair · BASE".replace("BASE", "Any registered stage"),
  );
  expect(panel).toHaveTextContent("Matching pair");
  expect(panel).toHaveTextContent("+30% >= 25%");
});

it("Escape closes the drawer without applying anything", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await openDrawer(user);
  await addScope(user, "Force pair", "25");
  await user.keyboard("{Escape}");
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(queries()).toHaveLength(0);
  expect(
    screen.queryByRole("region", { name: "Applied advanced filters" }),
  ).toBeNull();
});
