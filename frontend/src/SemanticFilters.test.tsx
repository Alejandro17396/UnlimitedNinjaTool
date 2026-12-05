import { useState } from "react";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import { setLocale, useLocale } from "./i18n";
import { invoke } from "@tauri-apps/api/core";
import { EquipmentBuilder, emptyLoadout } from "./EquipmentBuilder";
import type {
  AccessoryOption,
  EquipmentOption,
  SemanticOptions,
  SemanticQuery,
  SemanticResult,
  SemanticSetMatch,
} from "./api";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

// The tests stand in for Rust: they only return what the assertions need. React never computes.
const percent = {
  id: "ADD_PERCENT_POINTS|ADDITIVE",
  label: "Percentage points",
  unit: "%",
};
const semantic = (scopes: SemanticOptions["scopes"]): SemanticOptions => ({
  scopes,
  stages: [
    { stage: "BASE", label: "BASE" },
    { stage: "R1", label: "R1" },
    { stage: "R2", label: "R2" },
    { stage: "UNSPECIFIED", label: "Stage not recorded" },
  ],
  stats: [
    {
      stat_id: "stat:attack",
      label: "Attack",
      kinds: [percent],
    },
    {
      stat_id: "stat:crit_rate",
      label: "Crit Rate",
      kinds: [
        percent,
        {
          id: "ADD_PERCENT_POINTS|ADDITIVE|CAN_EXCEED_CAP",
          label: "Percentage points · Can Exceed Cap",
          unit: "%",
        },
      ],
    },
    {
      stat_id: "stat:speed",
      label: "Speed",
      kinds: [{ id: "ADD_FLAT|ADDITIVE", label: "Flat", unit: "" }],
    },
  ],
});
const equipmentSemantic = semantic([
  {
    id: "2",
    label: "2-piece",
    short_label: "2-piece",
    unit: "set",
    aggregation: false,
    projection: false,
  },
  {
    id: "4",
    label: "4-piece",
    short_label: "4-piece",
    unit: "set",
    aggregation: true,
    projection: false,
  },
  {
    id: "6",
    label: "6-piece",
    short_label: "6-piece",
    unit: "set",
    aggregation: true,
    projection: false,
  },
]);
const kinds = [
  "kunai",
  "shuriken",
  "scroll",
  "armor",
  "headband",
  "cloak",
  "boots",
  "belt",
];
const equipmentSets: Record<string, { name: string; stages: string[] }> = {
  izanami: { name: "Izanami", stages: ["BASE", "R2"] },
  iron_will: { name: "Iron Will", stages: ["BASE"] },
  yin_yang: { name: "Yin-Yang", stages: ["BASE"] },
};
const equipmentOptions: EquipmentOption[] = Object.entries(equipmentSets)
  .sort((a, b) => a[1].name.localeCompare(b[1].name))
  .flatMap(([id, set]) =>
    kinds.flatMap((kind) =>
      set.stages.map((stage) => ({
        set_id: `equipment_set:${id}`,
        set_name: set.name,
        piece_id: `equipment_piece:${id}_${kind}`,
        stage,
        slot: (["kunai", "shuriken", "scroll"].includes(kind)
          ? "WEAPON"
          : kind.toUpperCase()) as EquipmentOption["slot"],
        weapon_kind: ["kunai", "shuriken", "scroll"].includes(kind)
          ? kind.toUpperCase()
          : null,
        name: kind[0].toUpperCase() + kind.slice(1),
        stats: [{ label: "Recorded stat", value: "82000", growth: null }],
        asset_id: null,
      })),
    ),
  );
const emptyBuild = {
  previews: [],
  equipped: [],
  complete: false,
  active_bonuses: [],
  summary: [],
  ledger: [],
  conditional_effects: [],
  raw: {},
};
function setMatch(
  id: string,
  name: string,
  stages: string[],
  query: SemanticQuery,
): SemanticSetMatch {
  return {
    set_id: id,
    set_name: name,
    stages: stages.map((stage) => ({
      stage,
      stage_label: stage === "UNSPECIFIED" ? "Stage not recorded" : stage,
      ignored_effects: 2,
      criteria: query.criteria.map((c) => ({
        stat_id: c.stat_id,
        stat_label: c.stat_id === "stat:attack" ? "Attack" : "Crit Rate",
        kind_id: c.kind,
        kind_label: c.kind ? "Percentage points · Can Exceed Cap" : null,
        comparator: c.comparator,
        comparator_symbol: ">=",
        required: c.value,
        required_text: `${c.value}%`,
        calculated: 52,
        calculated_text: "+52%",
        matched: true,
        contributions: [
          { label: "2-piece bonus", stage, stage_label: stage, value: "+17%" },
          { label: "4-piece bonus", stage, stage_label: stage, value: "+15%" },
          { label: "6-piece bonus", stage, stage_label: stage, value: "+20%" },
        ],
      })),
    })),
  };
}
/** Value >= 100: nobody; >= 50: only Izanami at R2 (or Guren); otherwise two sets. */
function equipmentAnswer(query: SemanticQuery): SemanticResult {
  const value = query.criteria[0].value;
  const matches =
    value >= 100
      ? []
      : value >= 50
        ? [setMatch("equipment_set:izanami", "Izanami", ["R2"], query)]
        : [
            setMatch("equipment_set:iron_will", "Iron Will", ["BASE"], query),
            setMatch("equipment_set:izanami", "Izanami", ["BASE", "R2"], query),
          ];
  return {
    scope: query.scope,
    aggregation: query.aggregation,
    evaluated_sets: 3,
    matches,
  };
}
type Pending = { query: SemanticQuery; resolve: (r: SemanticResult) => void };
let deferred: Pending[] | null = null;
beforeEach(() => {
  deferred = null;
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    const query = (args as { query?: unknown } | undefined)?.query as
      | (Record<string, unknown> & { criteria: SemanticQuery["criteria"] })
      | undefined;
    switch (command) {
      case "get_equipment_builder_options":
        return {
          pieces: equipmentOptions,
          sets: [],
          semantic: equipmentSemantic,
        };
      case "evaluate_equipment_build":
        return emptyBuild;
      case "filter_equipment_sets": {
        const q = {
          scope: String(query!.threshold),
          aggregation: query!.aggregation,
          stage: query!.stage,
          match_mode: query!.match_mode,
          criteria: query!.criteria,
        } as SemanticQuery;
        if (deferred)
          return new Promise<SemanticResult>((resolve) =>
            deferred!.push({ query: q, resolve }),
          );
        return equipmentAnswer(q);
      }
      default:
        throw new Error(String(command));
    }
  });
});
const filterCalls = (command = "filter_equipment_sets") =>
  vi
    .mocked(invoke)
    .mock.calls.filter((c) => c[0] === command)
    .map((c) => (c[1] as { query: Record<string, unknown> }).query);

function EquipmentHarness() {
  useLocale();
  const [loadout, setLoadout] = useState(emptyLoadout);
  return <EquipmentBuilder loadout={loadout} onChange={setLoadout} />;
}
const library = (name = "Equipment Library") =>
  screen.getByRole("region", { name });
const openButton = () =>
  within(library()).getByRole("button", { name: /^Advanced Filters/ });
const drawer = () => screen.getByRole("dialog", { name: "Advanced filters" });
const summary = () =>
  screen.getByRole("region", { name: "Applied advanced filters" });
const pieces = (name = "Equipment Library") =>
  within(library(name)).queryAllByRole("button", { name: /^(Add|Replace) / });
async function ready(name = "Equipment Library") {
  await screen.findByRole("region", { name });
  const browse = screen.queryByRole("button", { name: "Browse by piece" });
  if (browse) await userEvent.click(browse);
  await within(library(name)).findAllByText(/\d+ results/);
}
async function open(user: ReturnType<typeof userEvent.setup>) {
  await user.click(openButton());
  return drawer();
}
async function setValue(
  user: ReturnType<typeof userEvent.setup>,
  n: number,
  value: string,
) {
  const input = within(drawer()).getByLabelText(`Value ${n}`);
  await user.clear(input);
  await user.type(input, value);
}
async function apply(
  user: ReturnType<typeof userEvent.setup>,
  value: string,
  scope?: string,
) {
  await open(user);
  if (scope)
    await user.selectOptions(within(drawer()).getByLabelText("Scope"), scope);
  await setValue(user, 1, value);
  await user.click(within(drawer()).getByRole("button", { name: "Apply" }));
  await screen.findByRole("region", { name: "Applied advanced filters" });
}
const visibleSets = (name = "Equipment Library") =>
  new Set(
    within(library(name))
      .getAllByRole("article")
      .map((a) => a.querySelector("strong")!.textContent!.split(" ")[0]),
  );

afterEach(() => setLocale("en"));
it("translates a selected stat and scope without changing the filter sent to Rust", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  const d = await open(user);
  const stat = within(d).getByLabelText("Stat 1");
  await user.selectOptions(stat, "stat:crit_rate");
  const kind = within(d).getByLabelText("Contribution type 1");
  await user.selectOptions(kind, "ADD_PERCENT_POINTS|ADDITIVE|CAN_EXCEED_CAP");
  await user.selectOptions(within(d).getByLabelText("Scope"), "6");
  await setValue(user, 1, "30");
  const calls = vi.mocked(invoke).mock.calls.length;
  act(() => setLocale("es"));
  expect(stat).toHaveValue("stat:crit_rate");
  expect(
    within(stat).getByRole("option", { name: "Probabilidad de crítico" }),
  ).toHaveProperty("selected", true);
  expect(kind).toHaveValue("ADD_PERCENT_POINTS|ADDITIVE|CAN_EXCEED_CAP");
  expect(
    within(kind).getByRole("option", {
      name: "Puntos porcentuales · Puede superar el límite",
    }),
  ).toHaveProperty("selected", true);
  expect(within(d).getByRole("option", { name: "6 piezas" })).toHaveProperty(
    "selected",
    true,
  );
  expect(vi.mocked(invoke).mock.calls).toHaveLength(calls);
  await user.click(within(d).getByRole("button", { name: "Aplicar" }));
  await waitFor(() => expect(filterCalls()).toHaveLength(1));
  expect(filterCalls()[0]).toMatchObject({
    threshold: 6,
    criteria: [
      {
        stat_id: "stat:crit_rate",
        kind: "ADD_PERCENT_POINTS|ADDITIVE|CAN_EXCEED_CAP",
        comparator: "GTE",
        value: 30,
      },
    ],
  });
  expect(
    screen.getByText("Probabilidad de crítico >= 30%"),
  ).toBeInTheDocument();
  act(() => setLocale("en"));
  expect(screen.getByText("Crit Rate >= 30%")).toBeInTheDocument();
  expect(filterCalls()).toHaveLength(1);
});

it("adds an Advanced Filters button to the toolbar without touching the simple filters", async () => {
  render(<EquipmentHarness />);
  await ready();
  const lib = library();
  expect(within(lib).getByRole("searchbox")).toBeInTheDocument();
  expect(within(lib).getByLabelText("Filter by set")).toBeInTheDocument();
  expect(
    within(lib).getByLabelText("Filter by piece kind"),
  ).toBeInTheDocument();
  // No new simple selector: Search, Set and Kind only.
  expect(within(lib).getAllByRole("combobox")).toHaveLength(2);
  expect(openButton()).toHaveTextContent("Advanced Filters");
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(
    screen.queryByRole("region", { name: "Applied advanced filters" }),
  ).toBeNull();
  expect(within(lib).getByText("24 results")).toBeInTheDocument();
  expect(filterCalls()).toHaveLength(0);
});

it("opens the drawer as a dialog and closes it with the close button, Cancel and Escape", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await open(user);
  const d = drawer();
  expect(d).toHaveAttribute("aria-modal", "true");
  for (const label of ["Scope", "Stage", "Match"])
    expect(within(d).getByLabelText(label)).toBeInTheDocument();
  expect(within(d).getByLabelText("Scope")).toHaveFocus();
  await user.click(
    within(d).getByRole("button", { name: "Close advanced filters" }),
  );
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(openButton()).toHaveFocus();
  await open(user);
  await user.click(within(drawer()).getByRole("button", { name: "Cancel" }));
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  await open(user);
  await user.keyboard("{Escape}");
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  // Nothing was queried or applied.
  expect(filterCalls()).toHaveLength(0);
  expect(
    screen.queryByRole("region", { name: "Applied advanced filters" }),
  ).toBeNull();
});

it("offers scopes, stages and stats exactly as Rust listed them", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  const d = await open(user);
  const options = (label: string) =>
    within(within(d).getByLabelText(label))
      .getAllByRole("option")
      .map((o) => o.textContent);
  expect(options("Scope")).toEqual(["2-piece", "4-piece", "6-piece"]);
  expect(options("Stage")).toEqual([
    "Any registered stage",
    "BASE",
    "R1",
    "R2",
    "Stage not recorded",
  ]);
  expect(options("Stat 1")).toEqual(["Attack", "Crit Rate", "Speed"]);
  expect(options("Comparator 1")).toEqual([">=", "<=", "=", ">", "<"]);
});

it("shows the aggregation mode only where bonus-only and cumulative differ", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  const d = await open(user);
  const scope = within(d).getByLabelText("Scope");
  // The first scope is the 2-piece bonus: both modes are equivalent.
  expect(within(d).queryByLabelText("Aggregation")).toBeNull();
  await user.selectOptions(scope, "4-piece");
  expect(within(d).getByLabelText("Aggregation")).toBeInTheDocument();
  await user.selectOptions(scope, "2-piece");
  expect(within(d).queryByLabelText("Aggregation")).toBeNull();
});

it("asks for a contribution type only for a stat that has several", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  const d = await open(user);
  expect(within(d).queryByLabelText("Contribution type 1")).toBeNull();
  await user.selectOptions(within(d).getByLabelText("Stat 1"), "Crit Rate");
  const kind = within(d).getByLabelText("Contribution type 1");
  expect(within(kind).getAllByRole("option")).toHaveLength(2);
  await user.selectOptions(within(d).getByLabelText("Stat 1"), "Speed");
  expect(within(d).queryByLabelText("Contribution type 1")).toBeNull();
});

it("keeps a draft until Apply, then filters the Library with the query it built", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await open(user);
  await user.selectOptions(within(drawer()).getByLabelText("Scope"), "6-piece");
  await user.selectOptions(within(drawer()).getByLabelText("Stage"), "R2");
  await user.selectOptions(
    within(drawer()).getByLabelText("Aggregation"),
    "Bonus only",
  );
  await user.selectOptions(
    within(drawer()).getByLabelText("Match"),
    "Match ANY",
  );
  await setValue(user, 1, "30");
  // While editing nothing has been sent and the Library is untouched.
  expect(filterCalls()).toHaveLength(0);
  expect(within(library()).getByText("24 results")).toBeInTheDocument();
  await user.click(within(drawer()).getByRole("button", { name: "Apply" }));
  await screen.findByRole("region", { name: "Applied advanced filters" });
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(filterCalls()).toEqual([
    {
      threshold: 6,
      aggregation: "BONUS_ONLY",
      stage: "R2",
      match_mode: "ANY",
      criteria: [
        { stat_id: "stat:attack", kind: null, comparator: "GTE", value: 30 },
      ],
    },
  ]);
  expect(
    within(summary()).getByText("6-piece · Bonus only · R2 · Match ANY"),
  ).toBeInTheDocument();
  expect(openButton()).toHaveTextContent("Advanced Filters · 1");
});

it("sends BONUS_ONLY where the aggregation does not apply and null for any stage", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "10");
  const [query] = filterCalls();
  expect(query).toMatchObject({
    threshold: 2,
    aggregation: "BONUS_ONLY",
    stage: null,
  });
  expect(
    within(summary()).getByText("2-piece · Any registered stage · Match ALL"),
  ).toBeInTheDocument();
});

it("restricts the Library to the matching sets and reports sets separately from pieces", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "30");
  // Two sets match: 16 pieces are candidates, six per page.
  await waitFor(() =>
    expect(within(summary()).getByRole("status")).toHaveTextContent(
      "2 matching sets · 16 visible pieces",
    ),
  );
  expect(within(library()).getByText("16 results")).toBeInTheDocument();
  expect(visibleSets()).toEqual(new Set(["Iron"]));
  await user.click(within(library()).getByRole("button", { name: "Next" }));
  expect(visibleSets()).toEqual(new Set(["Iron", "Izanami"]));
  // Yin-Yang never matched, on no page.
  await user.click(within(library()).getByRole("button", { name: "Next" }));
  expect(visibleSets()).toEqual(new Set(["Izanami"]));
  expect([...visibleSets()].every((set) => set !== "Yin-Yang")).toBe(true);
});

it("composes with Search, Set and Kind without replacing them", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "30");
  await waitFor(() =>
    expect(within(summary()).getByRole("status")).toHaveTextContent(
      "16 visible",
    ),
  );
  await user.type(within(library()).getByRole("searchbox"), "kunai");
  expect(within(summary()).getByRole("status")).toHaveTextContent(
    "2 matching sets · 2 visible pieces",
  );
  await user.selectOptions(
    within(library()).getByLabelText("Filter by set"),
    "Izanami",
  );
  expect(within(summary()).getByRole("status")).toHaveTextContent(
    "2 matching sets · 1 visible piece",
  );
  // A set the semantic filter rejects stays rejected even when the simple filter selects it.
  await user.selectOptions(
    within(library()).getByLabelText("Filter by set"),
    "Yin-Yang",
  );
  expect(within(library()).getByText(/No pieces match/i)).toBeInTheDocument();
  expect(pieces()).toHaveLength(0);
  await user.selectOptions(
    within(library()).getByLabelText("Filter by set"),
    "",
  );
  await user.clear(within(library()).getByRole("searchbox"));
  await user.selectOptions(
    within(library()).getByLabelText("Filter by piece kind"),
    "Armor",
  );
  expect(within(summary()).getByRole("status")).toHaveTextContent(
    "2 visible pieces",
  );
});

it("keeps the applied filter while paging, collapsing the Library and equipping pieces", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "30");
  await waitFor(() =>
    expect(within(summary()).getByRole("status")).toHaveTextContent(
      "16 visible",
    ),
  );
  await user.click(within(library()).getByRole("button", { name: "Next" }));
  expect(summary()).toBeInTheDocument();
  const heading = within(library()).getByRole("button", {
    name: /Equipment Library/,
  });
  await user.click(heading);
  await user.click(heading);
  expect(summary()).toBeInTheDocument();
  await user.type(within(library()).getByRole("searchbox"), "Iron Will Belt");
  await user.click(
    within(library()).getByRole("button", { name: "Add Iron Will Belt" }),
  );
  expect(summary()).toBeInTheDocument();
  expect(filterCalls()).toHaveLength(1);
});

it("cancel keeps exactly the applied query and Apply replaces it", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "30", "6-piece");
  const before = filterCalls().length;
  await open(user);
  // The draft starts from the applied query.
  expect(within(drawer()).getByLabelText("Scope")).toHaveValue("6");
  expect(within(drawer()).getByLabelText("Value 1")).toHaveValue(30);
  await setValue(user, 1, "50");
  await user.click(
    within(drawer()).getByRole("button", { name: "Add criterion" }),
  );
  await user.selectOptions(within(drawer()).getByLabelText("Stat 2"), "Speed");
  await setValue(user, 2, "20");
  // Still the old query in the Library while editing.
  expect(within(summary()).getByText("Attack >= 30%")).toBeInTheDocument();
  expect(within(summary()).queryByText("Speed >= 20")).toBeNull();
  await user.click(within(drawer()).getByRole("button", { name: "Cancel" }));
  expect(within(summary()).getByText("Attack >= 30%")).toBeInTheDocument();
  expect(within(summary()).queryByText("Speed >= 20")).toBeNull();
  expect(filterCalls()).toHaveLength(before);
  await open(user);
  expect(within(drawer()).getByLabelText("Value 1")).toHaveValue(30);
  expect(within(drawer()).queryByLabelText("Value 2")).toBeNull();
  await setValue(user, 1, "50");
  await user.click(
    within(drawer()).getByRole("button", { name: "Add criterion" }),
  );
  await user.selectOptions(within(drawer()).getByLabelText("Stat 2"), "Speed");
  await setValue(user, 2, "20");
  await user.click(within(drawer()).getByRole("button", { name: "Apply" }));
  await waitFor(() =>
    expect(within(summary()).getByText("Attack >= 50%")).toBeInTheDocument(),
  );
  expect(within(summary()).getByText("Speed >= 20")).toBeInTheDocument();
  expect(filterCalls()).toHaveLength(before + 1);
});

it("adds and removes criteria, clears the draft and disables Apply until values are numbers", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await open(user);
  const d = drawer();
  const applyButton = within(d).getByRole("button", { name: "Apply" });
  expect(applyButton).toBeDisabled();
  expect(
    within(d).getByText("Enter a number for every criterion."),
  ).toBeInTheDocument();
  await setValue(user, 1, "12.5");
  expect(applyButton).toBeEnabled();
  await user.click(within(d).getByRole("button", { name: "Add criterion" }));
  expect(within(d).getByLabelText("Value 2")).toBeInTheDocument();
  expect(applyButton).toBeDisabled();
  await user.click(
    within(d).getByRole("button", { name: "Remove criterion 2" }),
  );
  expect(within(d).queryByLabelText("Value 2")).toBeNull();
  expect(applyButton).toBeEnabled();
  await user.click(within(d).getByRole("button", { name: "Clear" }));
  expect(within(d).queryByLabelText("Value 1")).toBeNull();
  // An empty draft applies as "no advanced filter".
  await user.click(applyButton);
  expect(
    screen.queryByRole("region", { name: "Applied advanced filters" }),
  ).toBeNull();
  expect(filterCalls()).toHaveLength(0);
});

it("shows chips, removes one and recomputes, and clears everything without touching other filters", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await open(user);
  await setValue(user, 1, "30");
  await user.click(
    within(drawer()).getByRole("button", { name: "Add criterion" }),
  );
  await user.selectOptions(within(drawer()).getByLabelText("Stat 2"), "Speed");
  await setValue(user, 2, "20");
  await user.click(within(drawer()).getByRole("button", { name: "Apply" }));
  await within(summary()).findByText("Attack >= 30%");
  expect(within(summary()).getByText("Speed >= 20")).toBeInTheDocument();
  await user.type(within(library()).getByRole("searchbox"), "belt");
  await user.click(
    within(summary()).getByRole("button", {
      name: "Remove filter Speed >= 20",
    }),
  );
  await waitFor(() => expect(filterCalls()).toHaveLength(2));
  expect(filterCalls()[1].criteria).toEqual([
    { stat_id: "stat:attack", kind: null, comparator: "GTE", value: 30 },
  ]);
  expect(within(summary()).queryByText("Speed >= 20")).toBeNull();
  // Removing the last chip removes the semantic filter.
  await user.click(
    within(summary()).getByRole("button", {
      name: "Remove filter Attack >= 30%",
    }),
  );
  expect(
    screen.queryByRole("region", { name: "Applied advanced filters" }),
  ).toBeNull();
  expect(within(library()).getByRole("searchbox")).toHaveValue("belt");
  // Clear all: only the semantic filter goes.
  await apply(user, "30");
  await user.selectOptions(
    within(library()).getByLabelText("Filter by set"),
    "Izanami",
  );
  await user.click(
    within(summary()).getByRole("button", { name: "Clear all" }),
  );
  expect(
    screen.queryByRole("region", { name: "Applied advanced filters" }),
  ).toBeNull();
  expect(within(library()).getByRole("searchbox")).toHaveValue("belt");
  expect(within(library()).getByLabelText("Filter by set")).toHaveValue(
    "Izanami",
  );
  expect(within(library()).getByText("1 results")).toBeInTheDocument();
});

it("summarises many criteria with +N more and Edit filters shows the whole definition", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await open(user);
  await setValue(user, 1, "1");
  for (let n = 2; n <= 5; n++) {
    await user.click(
      within(drawer()).getByRole("button", { name: "Add criterion" }),
    );
    await setValue(user, n, String(n));
  }
  await user.click(within(drawer()).getByRole("button", { name: "Apply" }));
  await within(summary()).findByText("Attack >= 1%");
  expect(within(summary()).getAllByRole("listitem")).toHaveLength(4);
  const more = within(summary()).getByRole("button", { name: "+2 more" });
  await user.click(more);
  expect(within(drawer()).getByLabelText("Value 5")).toHaveValue(5);
  await user.click(within(drawer()).getByRole("button", { name: "Cancel" }));
  await user.click(
    within(summary()).getByRole("button", { name: "Edit filters" }),
  );
  expect(within(drawer()).getByLabelText("Value 1")).toHaveValue(1);
});

it("explains a match: stage, criteria, calculated total and contributing bonuses", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "50", "6-piece");
  await waitFor(() =>
    expect(within(summary()).getByRole("status")).toHaveTextContent(
      "1 matching set",
    ),
  );
  await user.type(within(library()).getByRole("searchbox"), "Izanami Kunai");
  const tag = await within(library()).findByRole("button", {
    name: "Izanami Kunai — semantic match",
  });
  expect(tag).toHaveTextContent("MATCH · R2");
  await user.click(tag);
  const panel = await screen.findByRole("region", {
    name: "Izanami Kunai — semantic match",
  });
  expect(within(panel).getByText("SEMANTIC MATCH")).toBeInTheDocument();
  expect(within(panel).getByText(/Attack \+52%/)).toBeInTheDocument();
  expect(panel).toHaveTextContent(">= 50%");
  expect(within(panel).getByText("2-piece bonus")).toBeInTheDocument();
  expect(panel).toHaveTextContent("+17%");
  expect(panel).toHaveTextContent("6-piece bonus");
  expect(panel).toHaveTextContent(
    "2 effects that are not static were not counted.",
  );
  // Sets that did not match carry no tag.
  await user.keyboard("{Escape}");
  await user.clear(within(library()).getByRole("searchbox"));
  await user.type(within(library()).getByRole("searchbox"), "Yin-Yang");
  expect(pieces()).toHaveLength(0);
});

it("lists every matching stage in the tag", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "10");
  await user.type(within(library()).getByRole("searchbox"), "Izanami Belt");
  expect(
    await within(library()).findByRole("button", {
      name: "Izanami Belt — semantic match",
    }),
  ).toHaveTextContent("MATCH · BASE, R2");
});

const previewStage = (title: string) =>
  within(
    screen.getByRole("region", { name: `${title} — Library preview` }),
  ).getByText(/^(BASE|R1|R2)$/, { selector: ".tag" }).textContent;
async function hoverPreview(
  user: ReturnType<typeof userEvent.setup>,
  title: string,
) {
  await user.clear(within(library()).getByRole("searchbox"));
  await user.type(within(library()).getByRole("searchbox"), title);
  await user.hover(
    await within(library()).findByRole("button", {
      name: `${title} — Library preview`,
    }),
  );
}

it("opens the hover preview on the stage that justifies MATCH · R2", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "50", "6-piece");
  await hoverPreview(user, "Izanami Kunai");
  expect(
    within(library()).getByRole("button", {
      name: "Izanami Kunai — semantic match",
    }),
  ).toHaveTextContent("MATCH · R2");
  const panel = await screen.findByRole("region", {
    name: "Izanami Kunai — Library preview",
  });
  expect(previewStage("Izanami Kunai")).toBe("R2");
  expect(within(panel).getByRole("button", { name: "R2" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  // The stage can still be changed by hand.
  await user.click(within(panel).getByRole("button", { name: "BASE" }));
  expect(previewStage("Izanami Kunai")).toBe("BASE");
});

it("keeps the first registered stage in the hover preview when no filter is active", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await hoverPreview(user, "Izanami Kunai");
  expect(previewStage("Izanami Kunai")).toBe("BASE");
});

it("keeps BASE as the initial preview stage when BASE and R2 both match", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "10");
  await hoverPreview(user, "Izanami Belt");
  expect(
    within(library()).getByRole("button", {
      name: "Izanami Belt — semantic match",
    }),
  ).toHaveTextContent("MATCH · BASE, R2");
  expect(previewStage("Izanami Belt")).toBe("BASE");
});

it("opens on the lowest matching stage when BASE does not match and R1 and R2 do", async () => {
  const user = userEvent.setup();
  const answer = vi.mocked(invoke).getMockImplementation()!;
  const crystalis = ["BASE", "R1", "R2"].map((stage): EquipmentOption => ({
    ...equipmentOptions[0],
    set_id: "equipment_set:crystalis",
    set_name: "Crystalis",
    piece_id: "equipment_piece:crystalis_belt",
    stage,
    slot: "BELT",
    weapon_kind: null,
    name: "Belt",
  }));
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "get_equipment_builder_options")
      return {
        pieces: [...equipmentOptions, ...crystalis],
        sets: [],
        semantic: equipmentSemantic,
      };
    if (command === "filter_equipment_sets") {
      const q = (args as { query: { criteria: SemanticQuery["criteria"] } })
        .query;
      return {
        scope: "6",
        aggregation: "CUMULATIVE",
        evaluated_sets: 1,
        matches: [
          setMatch("equipment_set:crystalis", "Crystalis", ["R1", "R2"], {
            criteria: q.criteria,
          } as SemanticQuery),
        ],
      };
    }
    return answer(command, args);
  });
  render(<EquipmentHarness />);
  await ready();
  await apply(user, "20");
  await hoverPreview(user, "Crystalis Belt");
  expect(
    within(library()).getByRole("button", {
      name: "Crystalis Belt — semantic match",
    }),
  ).toHaveTextContent("MATCH · R1, R2");
  expect(previewStage("Crystalis Belt")).toBe("R1");
});

it("leaves the Current Loadout alone when the filter hides an equipped piece", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  await user.type(within(library()).getByRole("searchbox"), "Iron Will Belt");
  await user.click(
    within(library()).getByRole("button", { name: "Add Iron Will Belt" }),
  );
  const loadoutPanel = () =>
    screen.getByRole("region", { name: "Current Loadout" });
  await within(loadoutPanel()).findByText("1 / 6 equipped", { exact: false });
  await user.clear(within(library()).getByRole("searchbox"));
  const evaluations = () =>
    vi
      .mocked(invoke)
      .mock.calls.filter((c) => c[0] === "evaluate_equipment_build").length;
  await waitFor(() => expect(evaluations()).toBeGreaterThan(0));
  await apply(user, "50");
  await waitFor(() =>
    expect(within(summary()).getByRole("status")).toHaveTextContent(
      "1 matching set",
    ),
  );
  // Iron Will is gone from the Library but still equipped.
  expect(visibleSets()).toEqual(new Set(["Izanami"]));
  expect(
    within(loadoutPanel()).getByText("1 / 6 equipped", { exact: false }),
  ).toBeInTheDocument();
  expect(
    within(loadoutPanel()).getByText(/Iron Will Belt/),
  ).toBeInTheDocument();
});

it("ignores a late answer to an older query", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  deferred = [];
  await apply(user, "10");
  expect(within(summary()).getByRole("status")).toHaveTextContent(
    "Applying filters...",
  );
  // Nothing hides the Library while Rust has not answered.
  expect(within(library()).getByText("24 results")).toBeInTheDocument();
  await open(user);
  await setValue(user, 1, "50");
  await user.click(within(drawer()).getByRole("button", { name: "Apply" }));
  await waitFor(() => expect(deferred).toHaveLength(2));
  const [older, newer] = deferred!;
  await act(async () => newer.resolve(equipmentAnswer(newer.query)));
  await waitFor(() =>
    expect(within(summary()).getByRole("status")).toHaveTextContent(
      "1 matching set",
    ),
  );
  await act(async () => older.resolve(equipmentAnswer(older.query)));
  expect(within(summary()).getByRole("status")).toHaveTextContent(
    "1 matching set",
  );
  expect(within(summary()).getByText("Attack >= 50%")).toBeInTheDocument();
  expect(visibleSets()).toEqual(new Set(["Izanami"]));
});

it("reports a failed query with Retry and keeps the Library usable", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await ready();
  const original = vi.mocked(invoke).getMockImplementation()!;
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "filter_equipment_sets") throw new Error("boom");
    return original(command, args);
  });
  await apply(user, "30");
  expect(await within(summary()).findByRole("alert")).toBeInTheDocument();
  expect(within(library()).getByText("24 results")).toBeInTheDocument();
  vi.mocked(invoke).mockImplementation(original);
  await user.click(within(summary()).getByRole("button", { name: "Retry" }));
  await waitFor(() =>
    expect(within(summary()).getByRole("status")).toHaveTextContent(
      "2 matching sets",
    ),
  );
});
