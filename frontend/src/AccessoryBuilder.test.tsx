import { useState } from "react";
import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  ACCESSORY_PAGE_SIZE,
  AccessoryBuilder,
  emptyAccessoryLoadout,
} from "./AccessoryBuilder";
import type {
  AccessoryBuild,
  AccessoryLoadout,
  AccessoryOption,
  AccessorySlotKey,
  BonusStatus,
} from "./api";
import App from "./App";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

const sets: Record<string, { name: string; stages: string[] }> = {
  izanami: { name: "Izanami", stages: ["BASE", "R1"] },
  senju: { name: "Senju", stages: ["UNSPECIFIED"] },
  radiance: { name: "Radiance", stages: ["BASE"] },
};
const slotKeys: AccessorySlotKey[] = [
  "headband",
  "necklace",
  "pendant",
  "amulet",
  "bangle",
  "bracelet",
  "gloves",
  "ring",
];
const familyOf = (i: number) =>
  (["FORCE", "CHAKRA", "AGILITY", "POWER"] as const)[Math.floor(i / 2)];
const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
// Same ordering as the Rust DTO: by set and slot, stages ascending within a piece.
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
        attribute_family: familyOf(i),
        pair_family: familyOf(i),
        name: `${set.name} ${cap(slot)}`,
        stats: [{ label: "Recorded stat", value: "68000", growth: null }],
        asset_id: null,
      })),
    ),
  );
const status = (over: Partial<BonusStatus>): BonusStatus => ({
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
  ...over,
});
const bonusText = (stage: string, heading: string) => ({
  heading,
  stage,
  rows: [],
  source_text: `Source ${stage}`,
  display_text: `Display ${stage}`,
  editorial_notes: [],
  piece_ids: [],
});
// A stand-in for Rust: it only fabricates what the assertions need (lowest stage of a same-set pair).
const rank = (stage: string) => (stage === "R1" ? 1 : 0);
const evaluated = (loadout: AccessoryLoadout): AccessoryBuild => {
  const count = Object.values(loadout).filter(Boolean).length;
  const pairs = (
    [
      ["FORCE", "Force", "headband", "necklace"],
      ["CHAKRA", "Chakra", "pendant", "amulet"],
      ["AGILITY", "Agility", "bangle", "bracelet"],
      ["POWER", "Power", "gloves", "ring"],
    ] as const
  ).map(([family, category, a, b]) => {
    const [x, y] = [loadout[a], loadout[b]];
    const base = { family, category, slots: [cap(a), cap(b)] };
    if (!x || !y)
      return status({
        ...base,
        reason: `Missing ${[!x && cap(a), !y && cap(b)].filter(Boolean).join(" and ")}`,
      });
    if (x.set_id !== y.set_id)
      return status({
        ...base,
        state: "DIFFERENT_SETS",
        reason: "Pieces belong to different sets: A and B",
      });
    const stage = rank(x.stage) <= rank(y.stage) ? x.stage : y.stage;
    return status({
      ...base,
      state: "ACTIVE",
      active: true,
      set_id: x.set_id,
      set_name: x.set_id.split(":")[1],
      stage,
      stage_label: stage === "UNSPECIFIED" ? "Stage not recorded" : stage,
      bonus: bonusText(stage, `${category} pair`),
    });
  });
  return {
    previews: [],
    equipped: options.slice(0, count),
    complete: count === 8,
    pairs,
    full_set: status({
      reason: `${count} / 8 pieces equipped`,
    }),
    active_bonuses: pairs
      .filter((p) => p.active)
      .map((p) => ({
        kind: "PAIR" as const,
        category: p.category,
        set_id: p.set_id!,
        set_name: p.set_name!,
        stage: p.stage!,
        stage_label: p.stage_label!,
        support: "PARTIAL",
        text: p.bonus!,
      })),
    summary: [],
    ledger: [],
    conditional_effects: [
      {
        id: "0",
        source: "Izanami BASE Force pair",
        support: "PARTIAL",
        timing: "AFTER_SKILL",
        reason: "EVENT_TRIGGER_NOT_EXECUTED",
        rows: [
          {
            id: "r",
            effect: "Apply Bond State",
            value: "20",
            target: "All allies including self",
            trigger: "On skill",
            operation: "—",
            stacking: "—",
            cap: "—",
            chance: "40% · per target",
            duration: "2 rounds",
            source: "Izanami",
            condition: "—",
          },
        ],
      },
    ],
    raw: {},
  };
};
function Harness({ initial }: { initial?: AccessoryLoadout }) {
  const [value, setValue] = useState(initial ?? emptyAccessoryLoadout());
  return <AccessoryBuilder loadout={value} onChange={setValue} />;
}
beforeEach(() => {
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "get_accessory_builder_options") return { pieces: options };
    if (command === "evaluate_accessory_build")
      return evaluated((args as { loadout: AccessoryLoadout }).loadout);
    if (command === "get_equipment_builder_options") return { pieces: [] };
    if (command === "evaluate_equipment_build")
      return {
        equipped: [],
        complete: false,
        active_bonuses: [],
        summary: [],
        ledger: [],
        conditional_effects: [],
        raw: {},
      };
    if (command === "list_ninjas") return [];
    throw new Error(String(command));
  });
});
it("equips every compatible slot from a filtered set in one change", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await user.type(within(library()).getByRole("searchbox"), "Izanami");
  await user.click(
    within(library()).getByRole("button", { name: "Equip full set" }),
  );
  const dialog = await screen.findByRole("dialog", { name: "Equip full set" });
  await user.selectOptions(
    within(dialog).getByRole("combobox", { name: "Stage" }),
    "R1",
  );
  await user.click(within(dialog).getByRole("button", { name: "Equip set" }));
  await waitFor(() =>
    expect(
      Object.values(lastLoadout()).filter(
        (p) => p?.stage === "R1" && p.set_id.endsWith(":izanami"),
      ),
    ).toHaveLength(8),
  );
  expect(
    vi
      .mocked(invoke)
      .mock.calls.filter((c) => c[0] === "evaluate_accessory_build"),
  ).toHaveLength(2);
});
async function ready() {
  await screen.findByRole("region", { name: "Accessory Library" });
  const browse = screen.queryByRole("button", { name: "Browse by piece" });
  if (browse) await userEvent.click(browse);
  const details = await screen.findByText("Detailed results");
  if (!details.closest("details")?.open) await userEvent.click(details);
  await screen.findByText(/\d \/ 8 equipped · /);
}
const library = () => screen.getByRole("region", { name: "Accessory Library" });
const loadoutPanel = () =>
  screen.getByRole("region", { name: "Current Loadout" });
const slot = (name: string) =>
  within(loadoutPanel()).getByRole("group", { name });
const pairBlock = (family: string) =>
  within(loadoutPanel()).getByRole("group", { name: `${family} pair` });
const evaluateCalls = () =>
  vi
    .mocked(invoke)
    .mock.calls.filter((c) => c[0] === "evaluate_accessory_build");
const lastLoadout = () =>
  (evaluateCalls().at(-1)?.[1] as { loadout: AccessoryLoadout }).loadout;
const search = () => within(library()).getByRole("searchbox");
const entries = () =>
  within(library()).queryAllByRole("button", {
    name: /^(Add(?! set to Collection:)|Replace) /,
  });
async function add(user: ReturnType<typeof userEvent.setup>, title: string) {
  await user.clear(search());
  await user.type(search(), title);
  await user.click(
    within(library()).getByRole("button", {
      name: new RegExp(`^(Add|Replace) ${title}$`),
    }),
  );
}
async function addWithStage(
  user: ReturnType<typeof userEvent.setup>,
  title: string,
  stage: string,
) {
  await add(user, title);
  await user.click(
    within(library()).getByRole("button", { name: `${stage} ${title}` }),
  );
}

it("lists one entry per catalogue piece, never one per stage, in pages", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  // 3 sets x 8 pieces although Izanami alone has 16 stage variants.
  expect(within(library()).getByText("24 results")).toBeInTheDocument();
  expect(entries()).toHaveLength(ACCESSORY_PAGE_SIZE);
  expect(
    within(library()).getByText(
      `Page 1 of ${Math.ceil(24 / ACCESSORY_PAGE_SIZE)}`,
    ),
  ).toBeInTheDocument();
  await user.click(within(library()).getByRole("button", { name: "Next" }));
  expect(
    within(library()).getByText(
      `Page 2 of ${Math.ceil(24 / ACCESSORY_PAGE_SIZE)}`,
    ),
  ).toBeInTheDocument();
});

it("searches by set, slot and family and filters by set and slot", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await user.type(search(), "izanami");
  expect(within(library()).getByText("8 results")).toBeInTheDocument();
  await user.clear(search());
  await user.type(search(), "force");
  expect(within(library()).getByText("6 results")).toBeInTheDocument();
  await user.clear(search());
  await user.type(search(), "nothing like this");
  expect(within(library()).getByText(/No pieces match/)).toBeInTheDocument();
  await user.clear(search());
  await user.selectOptions(
    within(library()).getByRole("combobox", { name: "Filter by set" }),
    "Radiance",
  );
  await user.selectOptions(
    within(library()).getByRole("combobox", { name: "Filter by slot" }),
    "Ring",
  );
  expect(entries().map((b) => b.getAttribute("aria-label"))).toEqual([
    "Add Radiance Ring",
  ]);
});

it("adds a single-stage piece directly and offers only recorded stages otherwise", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await add(user, "Radiance Ring");
  await waitFor(() => expect(lastLoadout().ring?.stage).toBe("BASE"));
  expect(
    within(library()).queryByRole("group", { name: /Choose stage/ }),
  ).not.toBeInTheDocument();
  expect(within(slot("Ring")).getByText("Radiance Ring")).toBeInTheDocument();

  await add(user, "Izanami Headband");
  const picker = within(library()).getByRole("group", {
    name: "Choose stage for Izanami Headband",
  });
  expect(
    within(picker)
      .getAllByRole("button")
      .map((b) => b.textContent),
  ).toEqual(["BASE", "R1", "✕"]);
  expect(lastLoadout().headband).toBeNull();
  await user.click(within(picker).getByRole("button", { name: /^R1 / }));
  await waitFor(() =>
    expect(lastLoadout().headband).toEqual({
      set_id: "accessory_set:izanami",
      piece_id: "accessory_piece:izanami_headband",
      stage: "R1",
    }),
  );
  await add(user, "Radiance Pendant");
  await user.keyboard("{Escape}");
  expect(lastLoadout().pendant?.set_id).toBe("accessory_set:radiance");
  expect(
    within(library()).queryByRole("group", { name: /Choose stage/ }),
  ).not.toBeInTheDocument();
});

it("keeps UNSPECIFIED distinct: shown as not recorded, sent unchanged, never as BASE", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await add(user, "Senju Necklace");
  await waitFor(() =>
    expect(lastLoadout().necklace?.stage).toBe("UNSPECIFIED"),
  );
  const card = slot("Necklace");
  expect(within(card).getByRole("combobox")).toBeDisabled();
  expect(within(card).getByRole("combobox")).toHaveDisplayValue(
    "Stage not recorded",
  );
  expect(within(card).queryByText("BASE")).toBeNull();
  await user.clear(search());
  await user.type(search(), "Senju Necklace");
  expect(
    within(library()).getAllByText(/Stage not recorded/).length,
  ).toBeGreaterThan(0);
});

it("replaces an occupied slot, changes stage in place, removes and clears", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await addWithStage(user, "Izanami Necklace", "R1");
  await waitFor(() => expect(lastLoadout().necklace?.stage).toBe("R1"));
  await user.clear(search());
  await user.type(search(), "Radiance Necklace");
  expect(
    within(library()).getByRole("button", {
      name: "Replace Radiance Necklace",
    }),
  ).toBeInTheDocument();
  await add(user, "Radiance Necklace");
  await waitFor(() =>
    expect(lastLoadout().necklace?.set_id).toBe("accessory_set:radiance"),
  );
  expect(within(loadoutPanel()).queryByText("Izanami Necklace")).toBeNull();
  await addWithStage(user, "Izanami Ring", "BASE");
  await waitFor(() => expect(lastLoadout().ring?.stage).toBe("BASE"));
  await user.selectOptions(
    within(slot("Ring")).getByRole("combobox", { name: "Ring stage" }),
    "R1",
  );
  await waitFor(() => expect(lastLoadout().ring?.stage).toBe("R1"));
  expect(lastLoadout().ring?.piece_id).toBe("accessory_piece:izanami_ring");
  await user.click(screen.getByRole("button", { name: "Remove Ring" }));
  await waitFor(() => expect(lastLoadout().ring).toBeNull());
  expect(within(slot("Ring")).getByText("Ring — Empty")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Clear All" }));
  await waitFor(() =>
    expect(Object.values(lastLoadout()).every((v) => v === null)).toBe(true),
  );
});

it("shows the four pairs as visible blocks with their slots in game order", async () => {
  render(<Harness />);
  await ready();
  const blocks = within(loadoutPanel()).getAllByRole("group", {
    name: /pair$/,
  });
  expect(blocks.map((b) => b.getAttribute("aria-label"))).toEqual([
    "Force pair",
    "Chakra pair",
    "Agility pair",
    "Power pair",
  ]);
  const expected: Record<string, string[]> = {
    Force: ["Headband", "Necklace"],
    Chakra: ["Pendant", "Amulet"],
    Agility: ["Bangle", "Bracelet"],
    Power: ["Gloves", "Ring"],
  };
  for (const [family, names] of Object.entries(expected)) {
    const block = pairBlock(family);
    expect(within(block).getByRole("heading", { name: family })).toBeTruthy();
    expect(
      within(block)
        .getAllByRole("group")
        .map((g) => g.getAttribute("aria-label")),
    ).toEqual(names);
  }
  expect(
    within(loadoutPanel()).getByText(/0 \/ 8 equipped/),
  ).toBeInTheDocument();
});

it("presents the pair and 8-piece states resolved by Rust without deciding them", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await addWithStage(user, "Izanami Headband", "R1");
  await addWithStage(user, "Izanami Necklace", "BASE");
  await waitFor(() =>
    expect(
      within(pairBlock("Force")).getByText(/Active · /),
    ).toBeInTheDocument(),
  );
  // Rust-supplied set and effective stage, not the stage of either piece.
  expect(
    within(pairBlock("Force")).getByText("Active · izanami BASE"),
  ).toBeInTheDocument();
  expect(
    within(pairBlock("Chakra")).getByText(
      "Inactive · Missing Pendant and Amulet",
    ),
  ).toBeInTheDocument();
  await add(user, "Radiance Pendant");
  await addWithStage(user, "Izanami Amulet", "BASE");
  await waitFor(() =>
    expect(
      within(pairBlock("Chakra")).getByText(/different sets/),
    ).toBeInTheDocument(),
  );
  expect(within(pairBlock("Force")).getByText(/Active/)).toBeInTheDocument();
  expect(
    screen.getByText("4 / 8 equipped · Incomplete loadout"),
  ).toBeInTheDocument();
});

it("shows status, active bonuses with set and effective stage, and the five views", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await addWithStage(user, "Izanami Headband", "R1");
  await addWithStage(user, "Izanami Necklace", "BASE");
  const results = () => screen.getByRole("region", { name: "Build results" });
  await waitFor(() =>
    expect(within(results()).getByText(/Bonus status/)).toBeInTheDocument(),
  );
  expect(
    within(results())
      .getAllByRole("tab")
      .map((t) => t.textContent?.replace(/\s+\d+$/, "")),
  ).toEqual([
    "Active Bonuses",
    "Static Summary",
    "Conditional Effects",
    "Detailed Ledger",
    "Technical",
  ]);
  const list = within(results()).getByRole("list");
  expect(within(list).getAllByRole("listitem")).toHaveLength(5);
  expect(within(list).getByText("8-piece bonus")).toBeInTheDocument();
  expect(within(list).getByText("2 / 8 pieces equipped")).toBeInTheDocument();
  const card = within(results()).getByRole("heading", {
    name: /izanami · Force pair/,
  });
  expect(within(card).getByText("BASE")).toBeInTheDocument();
  expect(within(results()).getByText("Display BASE")).toBeInTheDocument();
  // Conditional effects keep chance scope and are not evaluated.
  await user.click(
    within(results()).getByRole("tab", { name: /Conditional Effects/ }),
  );
  expect(within(results()).getByText("40% · per target")).toBeInTheDocument();
  expect(
    within(results()).getByText("EVENT_TRIGGER_NOT_EXECUTED"),
  ).toBeTruthy();
});

const header = (name: RegExp) => screen.getByRole("button", { name });
it("collapse is presentation only: nothing is cleared or re-evaluated", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  expect(header(/Accessory Library/)).toHaveAttribute("aria-expanded", "true");
  expect(header(/Current Loadout/)).toHaveAttribute("aria-expanded", "true");
  expect(header(/Accessory Library/)).toHaveTextContent("24 results");
  expect(header(/Current Loadout/)).toHaveTextContent("0 / 8 equipped");
  await addWithStage(user, "Izanami Headband", "R1");
  await user.clear(search());
  await user.type(search(), "Senju");
  await user.selectOptions(
    within(library()).getByRole("combobox", { name: "Filter by slot" }),
    "Ring",
  );
  await waitFor(() => expect(lastLoadout().headband?.stage).toBe("R1"));
  const calls = evaluateCalls().length;
  await user.click(header(/Accessory Library/));
  expect(header(/Accessory Library/)).toHaveAttribute("aria-expanded", "false");
  expect(header(/Accessory Library/)).toHaveTextContent("1 results");
  expect(screen.queryByRole("searchbox")).not.toBeInTheDocument();
  expect(header(/Current Loadout/)).toHaveAttribute("aria-expanded", "true");
  await user.click(header(/Current Loadout/));
  expect(header(/Current Loadout/)).toHaveAttribute("aria-expanded", "false");
  expect(header(/Current Loadout/)).toHaveTextContent("1 / 8 equipped");
  expect(
    within(loadoutPanel()).queryByRole("group", { name: "Headband" }),
  ).not.toBeInTheDocument();
  await user.click(header(/Accessory Library/));
  await user.click(header(/Current Loadout/));
  expect(search()).toHaveValue("Senju");
  expect(
    within(library()).getByRole("combobox", { name: "Filter by slot" }),
  ).toHaveValue("Ring");
  expect(
    within(slot("Headband")).getByRole("combobox", { name: "Headband stage" }),
  ).toHaveValue("R1");
  expect(evaluateCalls()).toHaveLength(calls);
});

it("reports evaluation failures and offers Retry", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  vi.mocked(invoke).mockImplementation(async (command) => {
    if (command === "evaluate_accessory_build")
      throw {
        code: "INVALID_DATA",
        message: "Accessory variant is unavailable",
      };
    return { pieces: options };
  });
  await add(user, "Radiance Ring");
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "Accessory variant is unavailable",
  );
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "evaluate_accessory_build")
      return evaluated((args as { loadout: AccessoryLoadout }).loadout);
    return { pieces: options };
  });
  await user.click(
    within(screen.getByRole("alert")).getByRole("button", { name: "Retry" }),
  );
  await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
});

it("is reachable from the navigation and keeps its draft while switching views", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(screen.getByRole("button", { name: "Accessory Builder" }));
  await ready();
  await add(user, "Radiance Ring");
  await waitFor(() => expect(lastLoadout().ring?.stage).toBe("BASE"));
  await user.click(screen.getByRole("button", { name: "Equipment Builder" }));
  expect(
    screen.queryByRole("region", { name: "Accessory Library" }),
  ).toBeNull();
  await user.click(screen.getByRole("button", { name: "Accessory Builder" }));
  await ready();
  expect(within(slot("Ring")).getByText("Radiance Ring")).toBeInTheDocument();
});

it("shows all eight slots of a set together and equips the displayed stage", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  const catalogue = await screen.findByRole("region", {
    name: "Accessory Library",
  });
  await user.type(within(catalogue).getByRole("searchbox"), "Izanami");
  expect(catalogue.querySelectorAll(".wb-piece")).toHaveLength(8);
  await user.click(within(catalogue).getByRole("button", { name: "R1" }));
  await user.click(
    within(catalogue).getByRole("button", { name: "Equip full set" }),
  );
  await waitFor(() =>
    expect(
      Object.values(lastLoadout()).filter((p) => p?.stage === "R1"),
    ).toHaveLength(8),
  );
  expect(within(loadoutPanel()).getByText("Izanami Ring")).toBeVisible();
});
