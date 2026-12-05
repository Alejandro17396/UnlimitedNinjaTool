import { useState } from "react";
import { render, screen, within, waitFor, act } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import { setLocale } from "./i18n";
import { invoke } from "@tauri-apps/api/core";
import {
  EquipmentBuilder,
  LIBRARY_PAGE_SIZE,
  emptyLoadout,
} from "./EquipmentBuilder";
import type { EquipmentOption, EquipmentBuild, EquipmentLoadout } from "./api";
import App from "./App";
afterEach(() => setLocale("en"));

it("keeps the equipped draft and filter selections while switching the builder language", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(screen.getByRole("button", { name: "Equipment Builder" }));
  await ready();
  await addWithStage(user, "Izanami Kunai", "R1");
  await waitFor(() => expect(lastLoadout().weapon?.stage).toBe("R1"));
  await user.selectOptions(
    within(library()).getByRole("combobox", { name: "Filter by set" }),
    "Izanami",
  );
  const draft = structuredClone(lastLoadout());
  const commands = vi.mocked(invoke).mock.calls.length;
  await user.click(screen.getByRole("button", { name: "Español" }));
  const spanishLibrary = screen.getByRole("region", {
    name: "Biblioteca de equipamiento",
  });
  expect(within(spanishLibrary).getByRole("searchbox")).toHaveValue(
    "Izanami Kunai",
  );
  expect(
    within(spanishLibrary).getByRole("combobox", {
      name: "Filtrar por conjunto",
    }),
  ).toHaveValue("Izanami");
  expect(
    within(
      screen.getByRole("region", { name: "Configuración actual" }),
    ).getByRole("group", { name: "Arma" }),
  ).toHaveTextContent("Izanami Kunai");
  expect(lastLoadout()).toEqual(draft);
  expect(vi.mocked(invoke).mock.calls).toHaveLength(commands);
  await user.click(screen.getByRole("button", { name: "English" }));
  expect(
    within(library()).getByRole("combobox", { name: "Filter by set" }),
  ).toHaveValue("Izanami");
  expect(lastLoadout()).toEqual(draft);
  expect(vi.mocked(invoke).mock.calls).toHaveLength(commands);
});
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));
const sets: Record<string, { name: string; stages: string[] }> = {
  izanami: { name: "Izanami", stages: ["BASE", "R1", "R2"] },
  iron_will: { name: "Iron Will", stages: ["BASE", "R2"] },
  solo: { name: "Solo Set", stages: ["BASE"] },
};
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
// Same ordering as the Rust DTO: by set and slot, stages ascending within a piece.
const options: EquipmentOption[] = Object.entries(sets).flatMap(([id, set]) =>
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
const empty: EquipmentBuild = {
  previews: [],
  equipped: [],
  complete: false,
  active_bonuses: [],
  summary: [],
  ledger: [],
  conditional_effects: [],
  raw: {},
};
const evaluated = (loadout: EquipmentLoadout): EquipmentBuild => {
  const count = Object.values(loadout).filter(Boolean).length;
  return {
    ...empty,
    equipped: options.slice(0, count),
    complete: count === 6,
  };
};
function Harness() {
  const [value, setValue] = useState(emptyLoadout);
  return <EquipmentBuilder loadout={value} onChange={setValue} />;
}
beforeEach(() => {
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "get_equipment_builder_options") return { pieces: options };
    if (command === "evaluate_equipment_build")
      return evaluated((args as { loadout: EquipmentLoadout }).loadout);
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
    "R2",
  );
  await user.click(within(dialog).getByRole("button", { name: "Equip set" }));
  await waitFor(() =>
    expect(
      Object.values(lastLoadout()).filter(
        (p) => p?.stage === "R2" && p.set_id.endsWith(":izanami"),
      ),
    ).toHaveLength(6),
  );
  expect(
    vi
      .mocked(invoke)
      .mock.calls.filter((c) => c[0] === "evaluate_equipment_build"),
  ).toHaveLength(2);
});
async function ready() {
  await screen.findByRole("region", { name: "Equipment Library" });
  const browse = screen.queryByRole("button", { name: "Browse by piece" });
  if (browse) await userEvent.click(browse);
  const details = await screen.findByText("Detailed results");
  if (!details.closest("details")?.open) await userEvent.click(details);
  await screen.findByText(/\d \/ 6 equipped · /);
}
const library = () => screen.getByRole("region", { name: "Equipment Library" });
const loadoutPanel = () =>
  screen.getByRole("region", { name: "Current Loadout" });
const slot = (name: string) =>
  within(loadoutPanel()).getByRole("group", { name });
const lastLoadout = () => {
  const calls = vi
    .mocked(invoke)
    .mock.calls.filter((c) => c[0] === "evaluate_equipment_build");
  return (calls.at(-1)?.[1] as { loadout: EquipmentLoadout }).loadout;
};
const entries = () =>
  within(library()).queryAllByRole("button", {
    name: /^(Add(?! set to Collection:)|Replace) /,
  });
// Pieces are paged, so tests reach them the way a user does: by searching for the name.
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
const search = () => within(library()).getByRole("searchbox");

it("lists one entry per catalogue piece, never one per stage, in pages", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  // 3 sets x 8 pieces = 24 entries although Izanami alone has 24 stage variants.
  expect(within(library()).getByText("24 results")).toBeInTheDocument();
  expect(entries()).toHaveLength(LIBRARY_PAGE_SIZE);
  expect(
    within(library()).getByText(
      `Page 1 of ${Math.ceil(24 / LIBRARY_PAGE_SIZE)}`,
    ),
  ).toBeInTheDocument();
  await user.click(within(library()).getByRole("button", { name: "Next" }));
  expect(
    within(library()).getByText(
      `Page 2 of ${Math.ceil(24 / LIBRARY_PAGE_SIZE)}`,
    ),
  ).toBeInTheDocument();
  expect(
    within(library()).getByRole("button", { name: "Add Iron Will Kunai" }),
  ).toBeInTheDocument();
});

it("filters by set name and piece kind, case-insensitively, and by filters", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await user.type(search(), "izanami");
  expect(within(library()).getByText("8 results")).toBeInTheDocument();
  expect(entries()).toHaveLength(Math.min(8, LIBRARY_PAGE_SIZE));
  expect(
    within(library()).queryByRole("button", { name: /Iron Will/ }),
  ).not.toBeInTheDocument();
  await user.clear(search());
  await user.type(search(), "Izanami Kunai");
  expect(entries().map((b) => b.getAttribute("aria-label"))).toEqual([
    "Add Izanami Kunai",
  ]);
  await user.clear(search());
  await user.type(search(), "kunai");
  expect(entries()).toHaveLength(3);
  await user.clear(search());
  await user.type(search(), "nothing like this");
  expect(within(library()).getByText(/No pieces match/)).toBeInTheDocument();
  await user.clear(search());
  await user.selectOptions(
    within(library()).getByRole("combobox", { name: "Filter by set" }),
    "Iron Will",
  );
  await user.selectOptions(
    within(library()).getByRole("combobox", { name: "Filter by piece kind" }),
    "Belt",
  );
  expect(entries().map((b) => b.getAttribute("aria-label"))).toEqual([
    "Add Iron Will Belt",
  ]);
});

it("adds a single-stage piece directly and asks for a stage only when several exist", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await add(user, "Solo Set Armor");
  await waitFor(() => expect(lastLoadout().armor?.stage).toBe("BASE"));
  expect(
    within(library()).queryByRole("group", { name: /Choose stage/ }),
  ).not.toBeInTheDocument();
  expect(within(slot("Armor")).getByText("Solo Set Armor")).toBeInTheDocument();

  await add(user, "Izanami Headband");
  const picker = within(library()).getByRole("group", {
    name: "Choose stage for Izanami Headband",
  });
  expect(
    within(picker)
      .getAllByRole("button")
      .map((b) => b.textContent),
  ).toEqual(["BASE", "R1", "R2", "✕"]);
  expect(lastLoadout().headband).toBeNull();
  await user.click(within(picker).getByRole("button", { name: /^R1 / }));
  await waitFor(() =>
    expect(lastLoadout().headband).toEqual({
      set_id: "equipment_set:izanami",
      piece_id: "equipment_piece:izanami_headband",
      stage: "R1",
    }),
  );
  expect(
    within(library()).queryByRole("group", { name: /Choose stage/ }),
  ).not.toBeInTheDocument();
});

it("never offers stages that are not recorded and can cancel the stage chooser", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await add(user, "Iron Will Boots");
  const picker = within(library()).getByRole("group", {
    name: "Choose stage for Iron Will Boots",
  });
  expect(within(picker).queryByRole("button", { name: /^R1 / })).toBeNull();
  expect(within(picker).getByRole("button", { name: /^R2 / })).toBeTruthy();
  await user.keyboard("{Escape}");
  expect(
    within(library()).queryByRole("group", { name: /Choose stage/ }),
  ).not.toBeInTheDocument();
  expect(lastLoadout().boots).toBeNull();
});

it("replaces an occupied slot and never holds two weapons", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  await addWithStage(user, "Izanami Kunai", "R2");
  await waitFor(() => expect(lastLoadout().weapon?.stage).toBe("R2"));
  // The other weapons now offer Replace, not Add.
  await user.clear(search());
  await user.type(search(), "Iron Will Shuriken");
  expect(
    within(library()).getByRole("button", {
      name: "Replace Iron Will Shuriken",
    }),
  ).toHaveTextContent("Replace");
  await addWithStage(user, "Iron Will Shuriken", "R2");
  await waitFor(() =>
    expect(lastLoadout().weapon?.piece_id).toBe(
      "equipment_piece:iron_will_shuriken",
    ),
  );
  expect(within(slot("Weapon")).getByText("Iron Will Shuriken")).toBeTruthy();
  expect(within(loadoutPanel()).queryByText("Izanami Kunai")).toBeNull();
  await addWithStage(user, "Izanami Scroll", "BASE");
  await waitFor(() =>
    expect(lastLoadout().weapon?.piece_id).toBe(
      "equipment_piece:izanami_scroll",
    ),
  );
  expect(Object.values(lastLoadout()).filter(Boolean)).toHaveLength(1);
  expect(within(loadoutPanel()).getAllByRole("group")).toHaveLength(6);
  expect(within(loadoutPanel()).queryByText("Iron Will Shuriken")).toBeNull();
});

it("removes individual pieces, changes stage after equipping, and Clear All resets", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  expect(within(slot("Armor")).getByText("Armor — Empty")).toBeTruthy();
  await addWithStage(user, "Izanami Armor", "BASE");
  await addWithStage(user, "Iron Will Belt", "BASE");
  await waitFor(() => expect(lastLoadout().belt?.stage).toBe("BASE"));
  const stage = within(slot("Armor")).getByRole("combobox", {
    name: "Armor stage",
  });
  expect(
    within(stage)
      .getAllByRole("option")
      .map((o) => o.textContent),
  ).toEqual(["BASE", "R1", "R2"]);
  const beltStage = within(slot("Belt")).getByRole("combobox", {
    name: "Belt stage",
  });
  expect(
    within(beltStage)
      .getAllByRole("option")
      .map((o) => o.textContent),
  ).toEqual(["BASE", "R2"]);
  await user.selectOptions(stage, "R2");
  await waitFor(() => expect(lastLoadout().armor?.stage).toBe("R2"));
  expect(lastLoadout().belt?.stage).toBe("BASE");
  expect(
    within(slot("Armor")).getByText("Recorded stat", { exact: false }),
  ).toHaveTextContent("+82000");
  // Same piece, still one entry in the library.
  await user.clear(search());
  await user.type(search(), "Izanami Armor");
  expect(
    within(library()).getByText("Equipped R2", { exact: false }),
  ).toBeInTheDocument();

  await user.click(screen.getByRole("button", { name: "Remove Armor" }));
  await waitFor(() => expect(lastLoadout().armor).toBeNull());
  expect(lastLoadout().belt).not.toBeNull();
  expect(within(slot("Armor")).getByText("Armor — Empty")).toBeTruthy();

  await user.click(screen.getByRole("button", { name: "Clear All" }));
  await waitFor(() => expect(lastLoadout()).toEqual(emptyLoadout()));
  expect(within(slot("Belt")).getByText("Belt — Empty")).toBeTruthy();
});

it("re-evaluates through Rust whenever the loadout changes", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  expect(screen.getByText(/0 \/ 6 equipped · /)).toBeInTheDocument();
  await addWithStage(user, "Izanami Armor", "R2");
  await screen.findByText(/1 \/ 6 equipped · /);
  await add(user, "Solo Set Belt");
  await screen.findByText(/2 \/ 6 equipped · /);
  await user.click(screen.getByRole("button", { name: "Remove Belt" }));
  await screen.findByText(/1 \/ 6 equipped · /);
  expect(
    vi
      .mocked(invoke)
      .mock.calls.filter((c) => c[0] === "evaluate_equipment_build").length,
  ).toBeGreaterThanOrEqual(4);
});

const rich: EquipmentBuild = {
  ...empty,
  active_bonuses: [
    {
      set_id: "equipment_set:izanami",
      set_name: "Izanami",
      threshold: 6,
      support: "PARTIAL",
      text: {
        heading: "6-piece bonus",
        stage: "BASE",
        source_text: "Attack +22%",
        display_text: "Attack +21%",
        editorial_notes: [
          {
            field: "attack",
            source: "Screenshot",
            validation: "USER_CONFIRMED",
            note: "Validated correction",
          },
        ],
        rows: [],
        piece_ids: [],
      },
    },
  ],
  summary: [
    {
      id: "0",
      stat: "Attack",
      value: "+21%",
      operation: "Add Percent Points",
      cap: "Normal Cap",
      stacking: "Additive",
      source: "1 contributions",
    },
  ],
  ledger: Array.from({ length: 12 }, (_, i) => ({
    id: String(i),
    stat: `Ledger stat ${i}`,
    value: "+1",
    operation: "Add Flat",
    cap: "Normal Cap",
    stacking: "Additive",
    source: "Izanami BASE Armor",
  })),
  conditional_effects: [
    {
      id: "0",
      source: "Izanami BASE 6-piece bonus",
      support: "PARTIAL",
      timing: "AFTER_SKILL",
      reason: "SCENARIO_TRIGGER",
      rows: [],
    },
  ],
  raw: { ledger: [{ source: "preserved" }] },
};
const tab = (name: RegExp) => screen.getByRole("tab", { name });
const panel = (name: RegExp) => screen.getByRole("tabpanel", { name });

it("presents Rust bonuses, summary, conditional effects, ledger and raw result in tabs", async () => {
  const user = userEvent.setup();
  vi.mocked(invoke).mockImplementation(async (command) =>
    command === "get_equipment_builder_options" ? { pieces: options } : rich,
  );
  render(<Harness />);
  await ready();
  expect(
    screen
      .getAllByRole("tab")
      .map((t) => t.textContent?.replace(/\s+\d+$/, "")),
  ).toEqual([
    "Active Bonuses",
    "Static Summary",
    "Conditional Effects",
    "Detailed Ledger",
    "Technical",
  ]);
  expect(tab(/Active Bonuses/)).toHaveAttribute("aria-selected", "true");
  expect(within(panel(/Active Bonuses/)).getByText("Attack +21%")).toBeTruthy();
  expect(
    within(panel(/Active Bonuses/)).getByText(/Support: PARTIAL/),
  ).toBeTruthy();
  await user.click(screen.getByText("Original source"));
  expect(screen.getByText("Attack +22%")).toBeInTheDocument();
  expect(screen.getByText(/Validated correction/)).toBeInTheDocument();
  await user.click(tab(/Static Summary/));
  expect(within(panel(/Static Summary/)).getByText("+21%")).toBeTruthy();
  await user.click(tab(/Conditional Effects/));
  expect(
    within(panel(/Conditional Effects/)).getByText(/AFTER_SKILL/),
  ).toBeTruthy();
  await user.click(tab(/Detailed Ledger/));
  expect(
    within(panel(/Detailed Ledger/)).getByText("Ledger stat 0"),
  ).toBeTruthy();
  await user.click(tab(/Technical/));
  expect(within(panel(/Technical/)).getByText(/preserved/)).toBeTruthy();
});

it("keeps table paging, disclosures and the active tab when switching tabs or re-evaluating", async () => {
  const user = userEvent.setup();
  vi.mocked(invoke).mockImplementation(async (command) =>
    command === "get_equipment_builder_options" ? { pieces: options } : rich,
  );
  render(<Harness />);
  await ready();
  await user.click(screen.getByText("Original source"));
  await user.click(tab(/Detailed Ledger/));
  await user.click(
    within(panel(/Detailed Ledger/)).getByRole("button", { name: "Next" }),
  );
  expect(
    within(panel(/Detailed Ledger/)).getByText(/Page 2 of 2/),
  ).toBeTruthy();
  await user.click(tab(/Static Summary/));
  await user.click(tab(/Detailed Ledger/));
  expect(
    within(panel(/Detailed Ledger/)).getByText(/Page 2 of 2/),
  ).toBeTruthy();
  await user.click(tab(/Active Bonuses/));
  expect(screen.getByText("Attack +22%")).toBeVisible();
  // A loadout edit reloads results without resetting the selected tab or table state.
  await user.click(tab(/Detailed Ledger/));
  await add(user, "Solo Set Armor");
  await waitFor(() => expect(lastLoadout().armor).not.toBeNull());
  expect(tab(/Detailed Ledger/)).toHaveAttribute("aria-selected", "true");
  expect(
    within(panel(/Detailed Ledger/)).getByText(/Page 2 of 2/),
  ).toBeTruthy();
});

it("ignores late results after editing and exposes evaluation errors with retry", async () => {
  const user = userEvent.setup();
  let resolveOld!: (value: EquipmentBuild) => void;
  let evaluations = 0;
  vi.mocked(invoke).mockImplementation((command) => {
    if (command === "get_equipment_builder_options")
      return Promise.resolve({ pieces: options });
    evaluations++;
    if (evaluations === 1)
      return new Promise((resolve) => {
        resolveOld = resolve;
      });
    if (evaluations === 2)
      return Promise.reject({
        code: "INVALID_DATA",
        message: "Unavailable variant",
      });
    return Promise.resolve(empty);
  });
  render(<Harness />);
  await screen.findByRole("region", { name: "Equipment Library" });
  await user.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  await addWithStage(user, "Izanami Kunai", "R2");
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "Unavailable variant",
  );
  await act(async () => resolveOld({ ...empty, complete: true }));
  expect(screen.queryByText(/Complete loadout/)).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Retry" }));
  await user.click(await screen.findByText("Detailed results"));
  await screen.findByText(/0 \/ 6 equipped · /);
  expect(screen.queryByRole("alert")).not.toBeInTheDocument();
});

it("keeps temporary selections when navigating back, without storage", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(screen.getByRole("button", { name: "Equipment Builder" }));
  await ready();
  await addWithStage(user, "Izanami Kunai", "R2");
  await user.click(screen.getByRole("button", { name: /01\s*Ninjas/ }));
  await user.click(screen.getByRole("button", { name: "Equipment Builder" }));
  await ready();
  expect(within(slot("Weapon")).getByText("Izanami Kunai")).toBeInTheDocument();
  expect(
    within(slot("Weapon")).getByRole("combobox", { name: "Weapon stage" }),
  ).toHaveValue("R2");
});

const evaluations = () =>
  vi
    .mocked(invoke)
    .mock.calls.filter((c) => c[0] === "evaluate_equipment_build").length;
const header = (name: RegExp) => screen.getByRole("button", { name });

it("starts with both sections expanded and collapses each independently without losing state", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await ready();
  expect(header(/Equipment Library/)).toHaveAttribute("aria-expanded", "true");
  expect(header(/Current Loadout/)).toHaveAttribute("aria-expanded", "true");
  expect(header(/Equipment Library/)).toHaveTextContent("24 results");
  expect(header(/Current Loadout/)).toHaveTextContent("0 / 6 equipped");

  await addWithStage(user, "Izanami Armor", "R1");
  await waitFor(() => expect(lastLoadout().armor?.stage).toBe("R1"));

  await user.clear(search());
  await user.type(search(), "izanami");
  await user.click(within(library()).getByRole("button", { name: "Next" }));
  await user.selectOptions(
    within(library()).getByRole("combobox", { name: "Filter by piece kind" }),
    "Kunai",
  );
  const before = evaluations();

  // Collapse the library only: its body disappears, the loadout stays usable.
  await user.click(header(/Equipment Library/));
  expect(header(/Equipment Library/)).toHaveAttribute("aria-expanded", "false");
  expect(header(/Equipment Library/)).toHaveTextContent("results");
  expect(screen.queryByRole("searchbox")).not.toBeInTheDocument();
  expect(header(/Current Loadout/)).toHaveAttribute("aria-expanded", "true");
  expect(within(slot("Armor")).getByText("Izanami Armor")).toBeVisible();

  // Collapse the loadout as well; the header still summarizes it.
  await user.click(header(/Current Loadout/));
  expect(header(/Current Loadout/)).toHaveAttribute("aria-expanded", "false");
  expect(header(/Current Loadout/)).toHaveTextContent("1 / 6 equipped");
  expect(
    within(loadoutPanel()).queryByRole("group", { name: "Armor" }),
  ).not.toBeInTheDocument();
  // Results stay available immediately after the collapsed sections.
  expect(screen.getByRole("tablist")).toBeVisible();

  await user.click(header(/Equipment Library/));
  await user.click(header(/Current Loadout/));
  // Query, filter, page, equipment and stage survive; nothing was re-evaluated.
  expect(search()).toHaveValue("izanami");
  expect(
    within(library()).getByRole("combobox", { name: "Filter by piece kind" }),
  ).toHaveValue("Kunai");
  expect(within(library()).getByText(/Page 1 of 1/)).toBeInTheDocument();
  expect(
    within(slot("Armor")).getByRole("combobox", { name: "Armor stage" }),
  ).toHaveValue("R1");
  expect(evaluations()).toBe(before);
});

const contribution = (id: number, source: string, value: string) => ({
  id: String(id),
  stat: "Attack",
  value,
  operation: "Add Percent Points",
  cap: "Normal Cap",
  stacking: "Additive",
  source,
});
const breakdownResult: EquipmentBuild = {
  ...empty,
  summary: [
    { ...contribution(0, "3 contributions", "+50%") },
    { ...contribution(1, "1 contributions", "+5%"), stat: "Speed" },
  ],
  ledger: [
    contribution(0, "Iron Will R2 2-piece bonus", "+10%"),
    contribution(1, "Izanami R2 2-piece bonus", "+20%"),
    contribution(2, "Yin-Yang R2 2-piece bonus", "+20%"),
    contribution(3, "Izanami BASE Belt", "+5%"),
  ],
  raw: {
    summary: [{ ledger_indices: [0, 1, 2] }, { ledger_indices: [3] }],
  },
};

it("expands a Static Summary row into exactly the ledger contributions Rust aggregated", async () => {
  const user = userEvent.setup();
  vi.mocked(invoke).mockImplementation(async (command) =>
    command === "get_equipment_builder_options"
      ? { pieces: options }
      : breakdownResult,
  );
  render(<Harness />);
  await ready();
  await user.click(tab(/Static Summary/));
  const summary = panel(/Static Summary/);
  const [first, second] = within(summary).getAllByRole("button", {
    name: "Expand row",
  });
  expect(within(summary).queryByText(/Contributions forming/)).toBeNull();
  await user.click(first);
  const items = within(summary).getAllByRole("listitem");
  expect(items.map((i) => i.textContent)).toEqual([
    "Iron Will R2 2-piece bonus+10%",
    "Izanami R2 2-piece bonus+20%",
    "Yin-Yang R2 2-piece bonus+20%",
  ]);
  // The other row's ledger entry is not part of this total.
  expect(within(summary).queryByText("Izanami BASE Belt")).toBeNull();
  await user.click(first);
  await user.click(second);
  expect(
    within(summary)
      .getAllByRole("listitem")
      .map((i) => i.textContent),
  ).toEqual(["Izanami BASE Belt+5%"]);
  // Detailed Ledger still lists every contribution independently.
  await user.click(tab(/Detailed Ledger/));
  expect(
    within(panel(/Detailed Ledger/)).getByText("Iron Will R2 2-piece bonus"),
  ).toBeInTheDocument();
  expect(
    within(panel(/Detailed Ledger/)).getByText("Izanami BASE Belt"),
  ).toBeInTheDocument();
});

it("equips the chosen stage and weapon from the compact set catalogue in one edit", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  const catalogue = await screen.findByRole("region", {
    name: "Equipment Library",
  });
  await user.type(within(catalogue).getByRole("searchbox"), "Izanami");
  expect(catalogue.querySelectorAll(".wb-piece")).toHaveLength(8);
  await user.click(within(catalogue).getByRole("button", { name: "R2" }));
  const weapon = within(catalogue).getByRole("combobox", { name: "Weapon" });
  const scroll = within(weapon).getByRole("option", {
    name: "Scroll",
  }) as HTMLOptionElement;
  await user.selectOptions(weapon, scroll.value);
  await user.click(
    within(catalogue).getByRole("button", { name: "Equip full set" }),
  );
  await waitFor(() =>
    expect(lastLoadout().weapon?.piece_id).toBe(scroll.value),
  );
  expect(
    Object.values(lastLoadout()).filter((p) => p?.stage === "R2"),
  ).toHaveLength(6);
  expect(within(loadoutPanel()).getByText("Izanami Scroll")).toBeVisible();
});
