import {
  act,
  render,
  screen,
  waitFor,
  within,
  renderHook,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import { collectionPool } from "./collectionsFixtures";
import { useState } from "react";
import { ComparisonProvider } from "./Comparison";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import { setLocale } from "./i18n";
import {
  NinjaGenerator,
  emptyNinjaGeneratorSession,
  useNinjaGenerator,
} from "./NinjaGenerator";
import {
  ninjaGeneratorApi,
  countText,
  projectionText,
  type NinjaGeneratorOptions,
  type NinjaSearch,
  type NinjaQuery,
  type BuildFamily,
  type ProfilePage,
  type ConcretePage,
} from "./ninjaGeneratorApi";
import type { NinjaBuild, NinjaBuildDraft } from "./api";
import App from "./App";
import { concretePresentation } from "./ninjaConcreteFixtures";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async () => []),
  convertFileSrc: (id: string) => id,
}));
vi.mock("./NinjaBuilder", async (original) => ({
  ...(await original<typeof import("./NinjaBuilder")>()),
  NinjaBuilder: ({
    session,
  }: {
    session: import("./NinjaBuilder").NinjaSession;
  }) => <pre data-testid="opened-ninja-draft">{JSON.stringify(session)}</pre>,
}));
vi.mock("./ninjaGeneratorApi", async (original) => ({
  ...(await original<typeof import("./ninjaGeneratorApi")>()),
  ninjaGeneratorApi: {
    options: vi.fn(),
    start: vi.fn(),
    advance: vi.fn(),
    cancel: vi.fn(async () => response),
    applyOrder: vi.fn(),
    families: vi.fn(),
    profiles: vi.fn(),
    concrete: vi.fn(),
    inspect: vi.fn(),
  },
}));
vi.mock("./Media", () => ({
  Media: ({ name }: { name: string }) => <span>{name} portrait</span>,
}));
vi.mock("./NinjaResults", () => ({
  NinjaResults: () => (
    <div>Read-only static summary and conditional effects</div>
  ),
}));
const exact = (value: string) => ({ status: "EXACT" as const, value });
const work = { preparation: 0, states: 0, transitions: 0 };
const runningProgress: NonNullable<NinjaSearch["progress"]> = {
  status: "RUNNING",
  total_contexts: 2,
  pending_contexts: 1,
  partial_contexts: 1,
  completed_contexts: 0,
  solved_contexts: 0,
  unresolved_contexts: 0,
  batches: 1,
  statistics: {
    relation_evaluations: 0,
    relation_cache_hits: 0,
    avoided_transitions: 0,
    peak_live_units: 0,
  },
};
const o: NinjaGeneratorOptions = {
  ninjas: [
    {
      id: "n1",
      name: "Ninja One",
      role: "ASSAULTER",
      combat_type: "TAIJUTSU",
      portrait_id: null,
      awakenings: ["BASE", "AW1"],
    },
    {
      id: "n2",
      name: "Ninja Two",
      role: "SUPPORT",
      combat_type: "GENJUTSU",
      portrait_id: null,
      awakenings: ["BASE"],
    },
  ],
  stats: [
    {
      stat_id: "stat:damage_rate",
      label: "Damage Rate",
      kinds: [
        { id: "ADD_PERCENT_POINTS|ADDITIVE", label: "Percent", unit: "%" },
      ],
    },
  ],
  equipment: {
    candidates: [{ set_id: "e", piece_id: "weapon", stage: "BASE" }],
  },
  accessories: {
    candidates: [{ set_id: "a", piece_id: "ring", stage: "BASE" }],
  },
  compositions: [[6], [4, 2], [2, 2, 2], [5, 1]],
  natures: ["FIRE", "WATER", "NONE"],
  equipment_sets: { e: "Equipment" },
  accessory_sets: { a: "Accessories" },
};
const context = {
  character_id: "n1",
  awakening_stage: "AW1",
  nature: "FIRE" as const,
};
const build: NinjaBuildDraft = {
  profile: context,
  equipment: Object.fromEntries(
    ["weapon", "armor", "headband", "cloak", "boots", "belt"].map(
      (piece_id) => [piece_id, { set_id: "e", piece_id, stage: "R1" }],
    ),
  ) as NinjaBuildDraft["equipment"],
  accessories: Object.fromEntries(
    [
      "headband",
      "necklace",
      "pendant",
      "amulet",
      "bangle",
      "bracelet",
      "gloves",
      "ring",
    ].map((piece_id) => [piece_id, { set_id: "a", piece_id, stage: "BASE" }]),
  ) as NinjaBuildDraft["accessories"],
};
const response: NinjaSearch = {
  session_id: "s1",
  ninjas: [
    {
      ninja_id: "n1",
      role: "ASSAULTER",
      combat_type: "TAIJUTSU",
      families: exact("1"),
      concrete_builds: exact("824149017292202950707380224"),
      eligible_contexts: 2,
      baseline_satisfied_contexts: 2,
    },
  ],
  preflight: [],
  dimensions: [],
  work,
};
const family: BuildFamily = {
  id: 0,
  context,
  equipment: "Any compatible loadout",
  accessories: "Any valid loadout",
  universal: true,
  concrete_builds: exact("824149017292202950707380224"),
  combined_profiles: { status: "PENDING", value: null },
};
const domain = {
  signature: { sets: [{ set_id: "e", pieces: 6, slots: null, bonuses: [] }] },
  contributions: [],
  concrete_count: "2",
};
const profiles: ProfilePage = {
  offset: 0,
  items: [
    {
      id: 0,
      context,
      baseline: [],
      equipment: domain,
      accessories: { ...domain, signature: { sets: [] } },
      total: [],
      concrete_count: "2",
    },
  ],
  count: exact("1"),
  has_more: false,
  issue: null,
  work,
};
const concrete: ConcretePage = {
  offset: "0",
  items: [build],
  count: exact("1"),
  has_more: false,
  work,
  presentation: [concretePresentation(build)],
};
const opened = vi.fn();
function Harness({ detailedView = true }: { detailedView?: boolean } = {}) {
  const [s, update] = useState<ReturnType<typeof emptyNinjaGeneratorSession>>(
    () => ({ ...emptyNinjaGeneratorSession(), detailedView }),
  );
  const c = useNinjaGenerator(update);
  const [view, setView] = useState("generator");
  return view === "generator" ? (
    <NinjaGenerator
      session={s}
      update={update}
      controller={c}
      hasBuilderDraft={false}
      onOpenInBuilder={(b) => {
        opened(b);
        setView("builder");
      }}
    />
  ) : (
    <>
      <h2>Builder draft</h2>
      <button onClick={() => setView("generator")}>Return to Generator</button>
    </>
  );
}
beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(invoke).mockReset().mockResolvedValue([]);
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(o);
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue(response);
  vi.mocked(ninjaGeneratorApi.advance).mockReset();
  vi.mocked(ninjaGeneratorApi.cancel).mockReset().mockResolvedValue(response);
  vi.mocked(ninjaGeneratorApi.families).mockResolvedValue([family]);
  vi.mocked(ninjaGeneratorApi.profiles).mockResolvedValue(profiles);
  vi.mocked(ninjaGeneratorApi.concrete).mockResolvedValue(concrete);
  vi.mocked(ninjaGeneratorApi.inspect).mockResolvedValue({} as NinjaBuild);
});

it("combines Source, Role and Manual, sends three independent sources, and keeps the original Ninja session", async () => {
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "list_collections")
      return [{ id: 7, name: "Owned", usable_count: 2, member_count: 2 }];
    const domain = (args as { domain: string }).domain;
    return {
      ...collectionPool().info,
      entities: domain === "NINJA" ? ["n1", "n2"] : ["set:owned"],
    };
  });
  const user = userEvent.setup();
  render(<Harness />);
  const generate = await screen.findByRole("button", {
    name: "Generate complete builds",
  });
  for (const noun of ["Ninjas", "Equipment", "Accessories"]) {
    const select = screen.getByRole("combobox", {
      name: `${noun} Candidate source`,
    });
    await waitFor(() =>
      expect(
        within(select).getByRole("option", { name: /Collection: Owned/ }),
      ).toBeInTheDocument(),
    );
    await user.selectOptions(select, "C:7");
  }
  await user.selectOptions(screen.getByLabelText("Ninja role"), "SUPPORT");
  await user.click(screen.getByLabelText("Restrict to a manual selection"));
  expect(generate).toBeDisabled();
  expect(screen.queryByLabelText("Ninja One")).toBeNull();
  await user.click(screen.getByLabelText("Ninja Two"));
  await waitFor(() => expect(generate).toBeEnabled());
  await user.click(generate);
  expect(ninjaGeneratorApi.start).toHaveBeenCalledExactlyOnceWith(
    expect.objectContaining({
      ninjas: {
        source: { type: "COLLECTION", id: 7 },
        roles: ["SUPPORT"],
        manual: ["n2"],
        awakenings: ["BASE"],
        natures: ["NONE"],
      },
      equipment_candidates: { type: "COLLECTION", id: 7 },
      accessory_candidates: { type: "COLLECTION", id: 7 },
      compositions: [[6]],
    }),
  );
  await screen.findByRole("button", { name: "View families" });
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Ninjas Candidate source" }),
    "ALL",
  );
  await user.click(screen.getByRole("button", { name: "View families" }));
  expect(ninjaGeneratorApi.families).toHaveBeenCalledExactlyOnceWith(
    "s1",
    "n1",
    0,
  );
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
});
function serveNinjas(count: number) {
  const ninjas = Array.from({ length: Math.max(1, count) }, (_, i) => ({
    ...o.ninjas[0],
    id: `n${String(i + 1).padStart(3, "0")}`,
    name: `Ninja ${String(i + 1).padStart(3, "0")}`,
  }));
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue({ ...o, ninjas });
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    ninjas: ninjas
      .slice(0, count)
      .map((n) => ({ ...response.ninjas[0], ninja_id: n.id })),
  });
}

afterEach(() => setLocale("en"));
it("switches the generator controls and preserves role, nature and mode codes in the query", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("button", { name: "Generate complete builds" });
  await user.selectOptions(screen.getByLabelText("Ninja role"), "ASSAULTER");
  const calls = vi.mocked(ninjaGeneratorApi.options).mock.calls.length;
  act(() => setLocale("es"));
  expect(
    screen.getByRole("heading", { name: "Generador de Ninja" }),
  ).toBeInTheDocument();
  expect(screen.getByLabelText("Rol del Ninja")).toHaveValue("ASSAULTER");
  await user.selectOptions(
    screen.getByLabelText("Cumplimiento de requisitos"),
    "ANY",
  );
  await user.click(screen.getByLabelText("Fuego"));
  await user.click(screen.getByRole("button", { name: "Añadir criterio" }));
  await user.type(screen.getByLabelText("Valor 1"), "30");
  expect(
    screen
      .getAllByRole("option", { name: "Tasa de daño" })
      .some((option) => option.getAttribute("value") === "stat:damage_rate"),
  ).toBe(true);
  expect(ninjaGeneratorApi.options).toHaveBeenCalledTimes(calls);
  await user.click(
    screen.getByRole("button", { name: "Generar configuraciones completas" }),
  );
  await waitFor(() => expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1));
  expect(ninjaGeneratorApi.start).toHaveBeenCalledWith(
    expect.objectContaining({
      match_mode: "ANY",
      criteria: [
        {
          stat_id: "stat:damage_rate",
          kind: null,
          comparator: "GTE",
          value: 30,
        },
      ],
      ninjas: expect.objectContaining({
        roles: ["ASSAULTER"],
        natures: ["NONE", "FIRE"],
      }),
    }),
  );
  await screen.findByRole("button", { name: "Ver familias" });
  act(() => setLocale("en"));
  expect(
    screen.getByRole("button", { name: "View families" }),
  ).toBeInTheDocument();
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
});
function visibleNinjas() {
  return within(document.querySelector<HTMLElement>(".ng-ninjas")!)
    .queryAllByRole("heading")
    .map((h) => h.textContent);
}
it.each([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 30, 81])(
  "paginates %i Ninja Results in groups of ten with honest boundaries",
  async (count) => {
    serveNinjas(count);
    const user = userEvent.setup();
    render(<Harness />);
    await user.click(
      await screen.findByRole("button", { name: "Generate complete builds" }),
    );
    const pager = await screen.findByRole("navigation", {
      name: "Ninja Results pages",
    });
    const pages = Math.ceil(count / 10);
    expect(pager).toHaveTextContent(`Page ${count ? 1 : 0} of ${pages}`);
    expect(visibleNinjas()).toHaveLength(Math.min(count, 10));
    expect(
      within(pager).getByRole("button", { name: "Previous" }),
    ).toBeDisabled();
    expect(within(pager).getByRole("button", { name: "Next" })).toHaveProperty(
      "disabled",
      pages <= 1,
    );
    if (!count)
      expect(
        screen.getByText("No Ninjas with valid builds found for this query."),
      ).toBeVisible();
    for (let page = 1; page < pages; page++) {
      await user.click(within(pager).getByRole("button", { name: "Next" }));
      expect(pager).toHaveTextContent(`Page ${page + 1} of ${pages}`);
      expect(visibleNinjas()).toEqual(
        Array.from(
          { length: Math.min(10, count - page * 10) },
          (_, i) => `Ninja ${String(page * 10 + i + 1).padStart(3, "0")}`,
        ),
      );
    }
    expect(within(pager).getByRole("button", { name: "Next" })).toBeDisabled();
    for (let page = pages - 1; page > 0; page--) {
      await user.click(within(pager).getByRole("button", { name: "Previous" }));
      expect(pager).toHaveTextContent(`Page ${page} of ${pages}`);
    }
    expect(
      within(pager).getByRole("button", { name: "Previous" }),
    ).toBeDisabled();
    expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
    expect(ninjaGeneratorApi.families).not.toHaveBeenCalled();
  },
);
it("resets Ninja pagination on Generate, but preserves page/scopes when returning from a Family", async () => {
  serveNinjas(30);
  vi.mocked(ninjaGeneratorApi.families).mockResolvedValue([
    { ...family, context: { ...context, character_id: "n011" } },
  ]);
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByLabelText("AW1");
  await user.click(screen.getByLabelText("AW1"));
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Accessory scope" }),
    "ALL_COMPLETE",
  );
  await user.click(
    screen.getByRole("button", { name: "Generate complete builds" }),
  );
  const pager = await screen.findByRole("navigation", {
    name: "Ninja Results pages",
  });
  await user.click(within(pager).getByRole("button", { name: "Next" }));
  await user.click(screen.getAllByRole("button", { name: "View families" })[0]);
  await screen.findByText("Equipment: Any compatible loadout");
  expect(ninjaGeneratorApi.families).toHaveBeenCalledExactlyOnceWith(
    "s1",
    "n011",
    0,
  );
  await user.click(screen.getByRole("button", { name: "Ninja Results" }));
  expect(
    screen.getByRole("navigation", { name: "Ninja Results pages" }),
  ).toHaveTextContent("Page 2 of 3");
  expect(visibleNinjas()[0]).toBe("Ninja 011");
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
  await user.click(screen.getByText("Query and scopes"));
  expect(screen.getByLabelText("AW1")).toBeChecked();
  expect(screen.getByRole("combobox", { name: "Accessory scope" })).toHaveValue(
    "ALL_COMPLETE",
  );
  await user.click(
    screen.getByRole("button", { name: "Generate complete builds" }),
  );
  await waitFor(() =>
    expect(
      screen.getByRole("navigation", { name: "Ninja Results pages" }),
    ).toHaveTextContent("Page 1 of 3"),
  );
  expect(visibleNinjas()[0]).toBe("Ninja 001");
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(2);
});
it("groups scopes independently and places Static requirements after all three", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("region", { name: "Ninja scope" });
  const equipment = screen.getByRole("region", { name: "Equipment scope" });
  const accessories = screen.getByRole("region", { name: "Accessory scope" });
  expect(
    within(equipment).getByRole("combobox", {
      name: "Equipment Candidate source",
    }),
  ).toHaveValue("ALL");
  expect(within(equipment).getByLabelText("6")).toBeChecked();
  expect(within(equipment).getByLabelText("4+2")).toBeChecked();
  expect(within(equipment).getByLabelText("2+2+2")).toBeChecked();
  await user.click(
    within(equipment).getByRole("button", { name: /Advanced compositions/ }),
  );
  expect(within(equipment).getByLabelText("5+1")).toBeVisible();
  expect(within(accessories).getByLabelText("Accessory source")).toBeVisible();
  const requirements = screen.getByRole("region", {
    name: "Static requirements",
  });
  expect(
    within(requirements).getByRole("button", {
      name: "Generate complete builds",
    }),
  ).toBeVisible();
  expect(
    accessories.compareDocumentPosition(requirements) &
      Node.DOCUMENT_POSITION_FOLLOWING,
  ).toBeTruthy();
});
it("sends sources, role, scopes and multiselect context with no maximization", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("button", { name: "Generate complete builds" });
  await user.click(screen.getByLabelText("AW1"));
  await user.click(screen.getByLabelText("FIRE"));
  await user.click(screen.getByLabelText("WATER"));
  await user.click(screen.getByLabelText("NONE"));
  await user.selectOptions(screen.getByLabelText("Ninja role"), "SUPPORT");
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Accessory scope" }),
    "ALL_COMPLETE",
  );
  await user.click(
    screen.getByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findByRole("button", { name: "View families" });
  const q = vi.mocked(ninjaGeneratorApi.start).mock.calls[0][0];
  // Source, role and manual selection are separate restrictions; Rust intersects them.
  expect(q.ninjas).toEqual({
    source: { type: "ALL" },
    roles: ["SUPPORT"],
    manual: null,
    awakenings: ["BASE", "AW1"],
    natures: ["FIRE", "WATER"],
  });
  // Each side names its Candidate Source; the pools are resolved (and frozen) by Rust.
  expect(q.equipment_candidates).toEqual({ type: "ALL" });
  expect(q.accessory_candidates).toEqual({ type: "ALL" });
  expect(q.compositions).toEqual([[6], [4, 2], [2, 2, 2]]);
  expect(q.accessory_scope).toBe("ALL_COMPLETE");
  expect(q.criteria).toEqual([]);
  expect(screen.queryByText(/best profile/i)).not.toBeInTheDocument();
});
it("Compare captures the selected concrete Ninja build including Nature and both loadouts", async () => {
  const second = structuredClone(build);
  second.profile.nature = "WATER";
  second.equipment.weapon!.stage = "R2";
  vi.mocked(ninjaGeneratorApi.concrete).mockResolvedValue({
    ...concrete,
    offset: "6",
    items: [build, second],
    presentation: [concretePresentation(build), concretePresentation(second)],
  });
  vi.mocked(invoke).mockImplementation(async (c, args) => {
    if (c === "capture_comparison") {
      const { source } = args as {
        source: { recipe: unknown; name: string; origin: string };
      };
      return {
        recipe: source.recipe,
        catalogue_recipe: null,
        name: source.name,
        origin: source.origin,
        captured_at: "now",
      };
    }
    if (c === "evaluate_comparison")
      return {
        a: null,
        b: null,
        differences: null,
        stat_labels: {},
        catalogue: { pack_id: "test", pack_version: "1", revision: 1 },
      };
    return [];
  });
  const user = userEvent.setup();
  render(
    <ComparisonProvider
      onNavigate={() => {}}
      onOpenInBuilder={() => {}}
      revision={0}
      drafts={{ equipment: build.equipment, accessories: build.accessories }}
    >
      <Harness />
    </ComparisonProvider>,
  );
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "View families" }),
  );
  await user.click(
    screen.getByRole("button", { name: "Explore Combined Profiles" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Request Concrete Builds" }),
  );
  const buttons = await screen.findAllByRole("button", {
    name: "Add to Compare",
  });
  await user.click(buttons[1]);
  await waitFor(() =>
    expect(
      vi.mocked(invoke).mock.calls.filter(([c]) => c === "capture_comparison"),
    ).toHaveLength(1),
  );
  const source = (
    vi
      .mocked(invoke)
      .mock.calls.find(([c]) => c === "capture_comparison")![1] as {
      source: { recipe: unknown };
    }
  ).source;
  expect(source.recipe).toEqual({ type: "NINJA_BUILD", build: second });
  expect(opened).not.toHaveBeenCalled();
});
it("progressively discloses exact context, inspects without opening/mutation, opens exact build and preserves page on return", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "View families" }),
  );
  await screen.findByText("Equipment: Any compatible loadout");
  expect(screen.queryByText("weapon")).not.toBeInTheDocument();
  await user.click(
    screen.getByRole("button", { name: "Explore Combined Profiles" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Request Concrete Builds" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Inspect build" }),
  );
  await screen.findByText("Inspect build · read-only");
  expect(opened).not.toHaveBeenCalled();
  expect(ninjaGeneratorApi.inspect).toHaveBeenCalledWith("s1", 0, 0, "0");
  expect(
    screen.getByText("Read-only static summary and conditional effects"),
  ).toBeVisible();
  await user.click(
    screen.getByRole("button", { name: "Open in Ninja Builder" }),
  );
  expect(opened).toHaveBeenCalledExactlyOnceWith(build);
  await user.click(screen.getByRole("button", { name: "Return to Generator" }));
  expect(screen.getByText("Inspect build · read-only")).toBeVisible();
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
  expect(ninjaGeneratorApi.concrete).toHaveBeenCalledTimes(1);
});
it("keeps visual builds and contextual hovers mounted during inspection and preserves page/scroll on close", async () => {
  const second = structuredClone(build);
  second.equipment.weapon!.stage = "R2";
  vi.mocked(ninjaGeneratorApi.concrete).mockResolvedValue({
    ...concrete,
    offset: "6",
    items: [build, second],
    presentation: [
      concretePresentation(build),
      concretePresentation(second, "99", "POWER"),
    ],
  });
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "View families" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Explore Combined Profiles" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Request Concrete Builds" }),
  );
  await screen.findByText("Concrete Build 7");
  const pane = document.querySelector<HTMLElement>(".ninja-generator")!;
  const cards = Array.from(document.querySelectorAll(".ng-concrete"));
  const tiles = Array.from(
    document.querySelectorAll(".ng-concrete .preview-trigger"),
  );
  expect(tiles).toHaveLength(28);
  pane.scrollTop = 320;
  await user.hover(
    screen.getByRole("button", {
      name: /Concrete Build 8.*Equipment.*Weapon/,
    }),
  );
  expect(
    screen.getByRole("region", {
      name: /Concrete Build 8.*Equipment.*Weapon/,
    }),
  ).toHaveTextContent("Static contribution +99");
  await user.keyboard("{Escape}");
  expect(ninjaGeneratorApi.inspect).not.toHaveBeenCalled();
  await user.click(screen.getAllByRole("button", { name: "Inspect build" })[1]);
  await screen.findByText("Inspect build · read-only");
  expect(ninjaGeneratorApi.inspect).toHaveBeenCalledExactlyOnceWith(
    "s1",
    0,
    0,
    "7",
  );
  expect(pane.scrollTop).toBe(320);
  expect(Array.from(document.querySelectorAll(".ng-concrete"))).toEqual(cards);
  expect(
    Array.from(document.querySelectorAll(".ng-concrete .preview-trigger")),
  ).toEqual(tiles);
  const inspector = screen.getByRole("region", {
    name: "Concrete Build 8 inspector",
  });
  expect(cards[1]).toContainElement(inspector);
  expect(cards[0]).not.toContainElement(inspector);
  expect(
    screen.getAllByRole("button", { name: "Inspect build" })[1],
  ).toHaveAttribute("aria-expanded", "true");
  await user.hover(
    screen.getByRole("button", {
      name: /Concrete Build 8.*Equipment.*Weapon/,
    }),
  );
  expect(
    screen.getByRole("region", {
      name: /Concrete Build 8.*Equipment.*Weapon/,
    }),
  ).toHaveTextContent("Static contribution +99");
  await user.keyboard("{Escape}");
  await user.hover(
    screen.getByRole("button", {
      name: /Concrete Build 8.*Accessories.*Gloves/,
    }),
  );
  expect(
    screen.getByRole("region", {
      name: /Concrete Build 8.*Accessories.*Gloves/,
    }),
  ).toHaveTextContent("Different sets");
  await user.keyboard("{Escape}");
  pane.scrollTop = 0;
  await user.click(screen.getByRole("button", { name: "Close inspector" }));
  expect(
    screen.queryByRole("region", { name: "Concrete Build 8 inspector" }),
  ).not.toBeInTheDocument();
  expect(
    Array.from(document.querySelectorAll(".ng-concrete .preview-trigger")),
  ).toEqual(tiles);
  expect(pane.scrollTop).toBe(320);
  expect(screen.getByText("Concrete Build 7")).toBeVisible();
  expect(screen.getByText("Concrete Build 8")).toBeVisible();
  expect(document.querySelector(".ng-pagination")).toHaveTextContent("Page 2");
  expect(ninjaGeneratorApi.concrete).toHaveBeenCalledTimes(1);
  expect(opened).not.toHaveBeenCalled();
  await user.click(
    screen.getAllByRole("button", { name: "Open in Ninja Builder" })[1],
  );
  expect(opened).toHaveBeenCalledExactlyOnceWith(second);
});
it("keeps uncertified counts unknown and displays absence differently from explicit zero", () => {
  expect(countText({ status: "NOT_CERTIFIED", value: null })).toBe(
    "not certified",
  );
  expect(countText(exact("824149017292202950707380224"))).toBe(
    BigInt("824149017292202950707380224").toLocaleString(),
  );
  expect(projectionText({ units: "0", present: false })).toBe("Absent");
  expect(projectionText({ units: "0", present: true })).toBe("0");
  expect(projectionText({ units: "-500000", present: true })).toBe("-0.5");
});
it("ignores late query and page answers after replacement/navigation", async () => {
  let resolveOld!: (s: NinjaSearch) => void;
  vi.mocked(ninjaGeneratorApi.start)
    .mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveOld = resolve;
        }),
    )
    .mockResolvedValueOnce({ ...response, session_id: "new" });
  const { result } = renderHook(() => {
    const [s, update] = useState(
      () =>
        ({ ...emptyNinjaGeneratorSession(), detailedView: true }) as ReturnType<
          typeof emptyNinjaGeneratorSession
        >,
    );
    return { s, c: useNinjaGenerator(update) };
  });
  const q = {
    ninjas: {
      source: { type: "ALL" },
      roles: [],
      manual: ["n1"],
      awakenings: ["BASE"],
      natures: ["FIRE"],
    },
  } as unknown as NinjaQuery;
  const supportQuery = { ...q, ninjas: { ...q.ninjas, manual: ["n2"] } };
  let old!: Promise<void>;
  await act(async () => {
    old = result.current.c.start(q);
  });
  await act(async () => {
    await result.current.c.start(supportQuery);
  });
  await act(async () => {
    resolveOld(response);
    await old;
  });
  expect(result.current.s.result?.session_id).toBe("new");
  let resolvePage!: (p: ProfilePage) => void;
  vi.mocked(ninjaGeneratorApi.profiles).mockImplementation(
    () =>
      new Promise((resolve) => {
        resolvePage = resolve;
      }),
  );
  let pending!: Promise<void>;
  await act(async () => {
    pending = result.current.c.profiles("new", family, 0);
  });
  act(() => result.current.c.navigate("ninjas"));
  await act(async () => {
    resolvePage(profiles);
    await pending;
  });
  expect(result.current.s.level).toBe("ninjas");
  expect(result.current.s.profiles).toBeUndefined();
  expect(result.current.s.pending).toBe(false);
});
it("clear context selection disables generation instead of falling back", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByText("Awakening");
  await user.click(
    within(screen.getByRole("group", { name: "Awakening" })).getByRole(
      "button",
      { name: "Clear all" },
    ),
  );
  expect(
    screen.getByRole("button", { name: "Generate complete builds" }),
  ).toBeDisabled();
  expect(ninjaGeneratorApi.start).not.toHaveBeenCalled();
});
it("keeps applied scopes stable when the query form changes", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findByRole("button", { name: "View families" });
  await user.click(screen.getByText("Query and scopes"));
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Accessory scope" }),
    "ALL_COMPLETE",
  );
  expect(screen.getByText(/Form changed/)).toBeVisible();
  expect(screen.getByText(/Applied scope:/)).toHaveTextContent("ACTIVE_PAIRS");
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
});
it("App atomically copies the exact ManualNinjaBuild and retains the Generator session on navigation", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(screen.getByRole("button", { name: "Ninja Generator" }));
  await user.click(
    await screen.findByRole("button", { name: "Detailed view" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "View families" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Explore Combined Profiles" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Request Concrete Builds" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Inspect build" }),
  );
  await screen.findByText("Inspect build · read-only");
  await user.click(screen.getByRole("button", { name: "Ninja Builder" }));
  expect(
    JSON.parse(screen.getByTestId("opened-ninja-draft").textContent!).ninja,
  ).toBeNull();
  await user.click(screen.getByRole("button", { name: "Ninja Generator" }));
  await user.click(
    screen.getByRole("button", { name: "Open in Ninja Builder" }),
  );
  const draft = JSON.parse(
    screen.getByTestId("opened-ninja-draft").textContent!,
  );
  expect(draft).toEqual({
    ninja: build.profile,
    equipment: build.equipment,
    accessories: build.accessories,
    tab: "equipment",
  });
  await user.click(screen.getByRole("button", { name: "Ninja Generator" }));
  expect(screen.getByText("Inspect build · read-only")).toBeVisible();
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
  expect(ninjaGeneratorApi.profiles).toHaveBeenCalledTimes(1);
  expect(ninjaGeneratorApi.concrete).toHaveBeenCalledTimes(1);
});

it("ignores an old inspector response after a query replaces the Ninja pool", async () => {
  let resolveInspect!: (r: NinjaBuild) => void;
  vi.mocked(ninjaGeneratorApi.inspect).mockImplementation(
    () =>
      new Promise((resolve) => {
        resolveInspect = resolve;
      }),
  );
  const { result } = renderHook(() => {
    const [s, update] = useState(
      () =>
        ({ ...emptyNinjaGeneratorSession(), detailedView: true }) as ReturnType<
          typeof emptyNinjaGeneratorSession
        >,
    );
    return { s, c: useNinjaGenerator(update) };
  });
  const q = {
    ninjas: {
      source: { type: "ALL" },
      roles: [],
      manual: ["n1"],
      awakenings: ["BASE"],
      natures: ["FIRE"],
    },
  } as unknown as NinjaQuery;
  await act(async () => {
    await result.current.c.start(q);
  });
  let pending!: Promise<void>;
  await act(async () => {
    pending = result.current.c.inspect(
      "s1",
      family.id,
      profiles.items[0].id,
      "0",
      build,
    );
  });
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    session_id: "support-session",
  });
  await act(async () => {
    await result.current.c.start({
      ...q,
      ninjas: { ...q.ninjas, manual: ["n2"] },
    });
  });
  await act(async () => {
    resolveInspect({} as NinjaBuild);
    await pending;
  });
  expect(result.current.s.result?.session_id).toBe("support-session");
  expect(result.current.s.inspected).toBeUndefined();
  expect(result.current.s.concrete).toBeUndefined();
  expect(result.current.s.level).toBe("ninjas");
});

it("paginates only valid Ninja identities while keeping all 81 preflight candidates", async () => {
  const ninjas = Array.from({ length: 81 }, (_, i) => ({
    ...o.ninjas[0],
    id: `n${i}`,
    name: `Candidate ${i}`,
  }));
  const validIds = ninjas
    .filter((_, i) => i % 4 === 0)
    .slice(0, 18)
    .map((n) => n.id);
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue({ ...o, ninjas });
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    ninjas: ninjas.map((n) => ({
      ...response.ninjas[0],
      ninja_id: n.id,
      families: exact(
        validIds.includes(n.id)
          ? n.id === validIds[0]
            ? "18446744073709551616"
            : "2"
          : "0",
      ),
      concrete_builds: exact(validIds.includes(n.id) ? "12" : "0"),
    })),
    preflight: ninjas.map((n) => ({
      context: { ...context, character_id: n.id },
      baseline: [],
      baseline_satisfies: false,
      residuals: [],
      status: validIds.includes(n.id) ? "EXACT" : "IMPOSSIBLE",
      equipment_states: 10,
      accessory_states: 67,
      issue: null,
    })),
  });
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  const pager = await screen.findByRole("navigation", {
    name: "Ninja Results pages",
  });
  expect(
    screen.getByText(/81 candidate Ninjas.*81 eligible contexts/),
  ).toHaveTextContent("81 eligible contexts");
  expect(
    screen.getByRole("heading", {
      name: /Ninja Results.*18 Ninjas with valid builds/,
    }),
  ).toBeVisible();
  expect(visibleNinjas()).toEqual(
    validIds.slice(0, 10).map((id) => ninjas.find((n) => n.id === id)!.name),
  );
  expect(pager).toHaveTextContent("Page 1 of 2");
  await user.click(within(pager).getByRole("button", { name: "Next" }));
  expect(visibleNinjas()).toEqual(
    validIds.slice(10).map((id) => ninjas.find((n) => n.id === id)!.name),
  );
  expect(pager).toHaveTextContent("Page 2 of 2");
  expect(within(pager).getByRole("button", { name: "Next" })).toBeDisabled();
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
  expect(ninjaGeneratorApi.families).not.toHaveBeenCalled();
});
it("shows an empty valid-results grid for zero families and restores a Ninja on a new successful query", async () => {
  vi.mocked(ninjaGeneratorApi.start)
    .mockResolvedValueOnce({
      ...response,
      ninjas: [
        {
          ...response.ninjas[0],
          families: exact("0"),
          concrete_builds: exact("0"),
        },
      ],
    })
    .mockResolvedValueOnce({ ...response, session_id: "successful-query" });
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findByText("No Ninjas with valid builds found for this query.");
  expect(visibleNinjas()).toEqual([]);
  expect(screen.getByText(/1 candidate Ninjas/)).toBeVisible();
  expect(
    screen.getByRole("heading", {
      name: /Ninja Results.*0 Ninjas with valid builds/,
    }),
  ).toBeVisible();
  const pager = screen.getByRole("navigation", { name: "Ninja Results pages" });
  expect(pager).toHaveTextContent("Page 0 of 0");
  expect(within(pager).getByRole("button", { name: "Next" })).toBeDisabled();
  expect(
    within(pager).getByRole("button", { name: "Previous" }),
  ).toBeDisabled();
  await user.click(screen.getByText("Query and scopes"));
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Match requirements" }),
    "ANY",
  );
  await user.click(
    screen.getByRole("button", { name: "Generate complete builds" }),
  );
  await waitFor(() => expect(visibleNinjas()).toEqual(["Ninja One"]));
  expect(
    screen.queryByText("No Ninjas with valid builds found for this query."),
  ).not.toBeInTheDocument();
  expect(
    screen.getByRole("heading", {
      name: /Ninja Results.*1 Ninja with valid builds/,
    }),
  ).toBeVisible();
  expect(
    screen.getByRole("navigation", { name: "Ninja Results pages" }),
  ).toHaveTextContent("Page 1 of 1");
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(2);
  expect(ninjaGeneratorApi.families).not.toHaveBeenCalled();
});
it("keeps certified families accessible for a Ninja with other uncertified contexts", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(o);
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    ninjas: o.ninjas.map((n) => ({
      ...response.ninjas[0],
      ninja_id: n.id,
      families: { status: "NOT_CERTIFIED", value: null },
      concrete_builds: { status: "NOT_CERTIFIED", value: null },
    })),
    preflight: [
      {
        context,
        baseline: [],
        baseline_satisfies: false,
        residuals: [],
        status: "EXACT",
        equipment_states: 10,
        accessory_states: 67,
        issue: null,
      },
      {
        context: { ...context, nature: "WATER" },
        baseline: [],
        baseline_satisfies: false,
        residuals: [],
        status: "NOT_CERTIFIED",
        equipment_states: null,
        accessory_states: null,
        issue: "Budget exceeded",
      },
      {
        context: { ...context, character_id: "n2" },
        baseline: [],
        baseline_satisfies: false,
        residuals: [],
        status: "NOT_CERTIFIED",
        equipment_states: null,
        accessory_states: null,
        issue: "Budget exceeded",
      },
    ],
  });
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findByRole("heading", {
    name: /Ninja Results.*1 Ninja with valid builds/,
  });
  expect(visibleNinjas()).toEqual(["Ninja One"]);
  expect(screen.getByText(/not certified Build Families/)).toBeVisible();
  expect(screen.getByRole("button", { name: "View families" })).toBeEnabled();
  expect(screen.getByRole("alert")).toHaveTextContent(
    "Unknown counts are not zero",
  );
});
it("does not present uncertified candidates as valid results or certified impossibility", async () => {
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    ninjas: [
      {
        ...response.ninjas[0],
        families: { status: "NOT_CERTIFIED", value: null },
      },
    ],
  });
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findByText(
    "No certified Build Families found. Some counts remain uncertified.",
  );
  expect(visibleNinjas()).toEqual([]);
  expect(
    screen.queryByText("No Ninjas with valid builds found for this query."),
  ).not.toBeInTheDocument();
});

// -- Ninja Maximum ---------------------------------------------------------------------------------

const maximumResult = (over: Record<string, unknown> = {}) => ({
  status: "EXACT",
  objective: {
    stat_id: "stat:damage_rate",
    kind_id: "ADD_PERCENT_POINTS|ADDITIVE",
  },
  stat_label: "Damage Rate",
  kind_label: "Percent",
  maximum: { units: "230000000" },
  scale: 1000000,
  maximum_text: "230%",
  witness: { build, evaluation: concreteEvaluation() },
  breakdown: { ninja: "+85%", equipment: "+45%", accessories: "+100%" },
  contributions: [
    {
      origin: "NINJA",
      label: "Ninja One · Talent",
      stat: "Damage Rate",
      value: "+85%",
      amount: { units: "85000000" },
    },
  ],
  scope_label: "Ninjas All · Equipment All · Accessories All",
  universe: { ninjas: 2, contexts: 3, examined: 3 },
  relevance_basis: "NOT_APPLICABLE",
  precision: "NINJA_BINARY_GRID_1_64",
  reason: null,
  elapsed_ms: 12,
  ...over,
});
function concreteEvaluation(): NinjaBuild {
  const slot = (label: string, piece: string) => ({
    slot: label.toUpperCase(),
    slot_label: label,
    selection: {
      set_id: "e",
      set_name: "Equipment",
      piece_id: piece,
      piece_name: `${label} piece`,
      stage: "R1",
      stage_label: "R1",
    },
    issue: null,
  });
  return {
    status: "VALID",
    equipment: { slots: [slot("Weapon", "weapon")] },
    accessories: { slots: [slot("Ring", "ring")] },
  } as unknown as NinjaBuild;
}
const maximumCalls = () =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === "maximize_ninja_stat");
function mockMaximum(result: unknown = maximumResult()) {
  vi.mocked(invoke).mockImplementation(async (command) =>
    command === "maximize_ninja_stat" ? result : [],
  );
}
async function addCriterion(user: ReturnType<typeof userEvent.setup>) {
  await screen.findByRole("button", { name: "Generate complete builds" });
  await user.click(screen.getByRole("button", { name: "Add criterion" }));
}
const findMaximum = () =>
  screen.getByRole("button", {
    name: "Find maximum for Damage Rate · Percent",
  });

it("finds the exact maximum of a stat over the form's universe WITHOUT its requirements, and changes nothing", async () => {
  mockMaximum();
  const user = userEvent.setup();
  render(<Harness />);
  await addCriterion(user);
  // A threshold is typed, but the maximum is asked for the range before choosing one.
  await user.type(screen.getByLabelText("Value 1"), "130");
  await user.click(findMaximum());
  const panel = await screen.findByRole("region", {
    name: "Single-stat maximum",
  });
  expect(
    await within(panel).findByText("Maximum in this universe: 230%"),
  ).toBeInTheDocument();
  expect(
    within(panel).getByTestId("ninja-maximum-breakdown"),
  ).toHaveTextContent("Ninja +85% · Equipment +45% · Accessories +100%");
  expect(within(panel).getByTestId("ninja-maximum-witness")).toHaveTextContent(
    "Reached by Ninja One · AW1 · FIRE",
  );
  expect(within(panel).getByTestId("ninja-maximum-universe")).toHaveTextContent(
    "2 Ninjas · 3 contexts examined",
  );
  expect(within(panel).getByText(/binary grid of 1\/64/)).toBeInTheDocument();
  // The request is the universe and the objective: no threshold, no ALL/ANY, no criteria.
  const { request } = maximumCalls()[0][1] as {
    request: { objective: unknown; scope: Record<string, unknown> };
  };
  expect(request.objective).toEqual({
    stat_id: "stat:damage_rate",
    kind_id: "ADD_PERCENT_POINTS|ADDITIVE",
  });
  expect(request.scope).toEqual({
    ninjas: {
      source: { type: "ALL" },
      roles: [],
      manual: null,
      awakenings: ["BASE"],
      natures: ["NONE"],
    },
    equipment_candidates: { type: "ALL" },
    accessory_candidates: { type: "ALL" },
    compositions: [[6], [4, 2], [2, 2, 2]],
    accessory_scope: "ACTIVE_PAIRS",
    accessory_source: "TOTAL_ACCESSORY",
    accessory_relevance: "ANY_VALID",
    relevance_criteria: [],
  });
  expect(request.scope).not.toHaveProperty("criteria");
  expect(request.scope).not.toHaveProperty("match_mode");
  // It never generates, never writes the threshold and never replaces results.
  expect(ninjaGeneratorApi.start).not.toHaveBeenCalled();
  expect(screen.getByLabelText("Value 1")).toHaveValue(130);
});

it("works before any threshold is typed, and a threshold change keeps the answer while a universe change drops it", async () => {
  mockMaximum();
  const user = userEvent.setup();
  render(<Harness />);
  await addCriterion(user);
  await user.click(findMaximum());
  await screen.findByText("Maximum in this universe: 230%");
  // A threshold, the comparator or ALL/ANY are not part of the universe.
  await user.type(screen.getByLabelText("Value 1"), "9");
  await user.selectOptions(screen.getByLabelText("Comparator 1"), "LTE");
  await user.selectOptions(screen.getByLabelText("Match requirements"), "ANY");
  expect(screen.getByText("Maximum in this universe: 230%")).toBeVisible();
  // Everything that defines the candidates invalidates it.
  for (const change of [
    () => user.click(screen.getByLabelText("AW1")),
    () => user.click(screen.getByLabelText("FIRE")),
    () =>
      user.selectOptions(
        screen.getByRole("combobox", { name: "Accessory scope" }),
        "ALL_COMPLETE",
      ),
    () =>
      user.selectOptions(
        screen.getByRole("combobox", { name: "Accessory source" }),
        "SET_BONUSES",
      ),
    () => user.selectOptions(screen.getByLabelText("Ninja role"), "SUPPORT"),
  ]) {
    await user.click(findMaximum());
    await screen.findByText("Maximum in this universe: 230%");
    await change();
    expect(
      screen.queryByText("Maximum in this universe: 230%"),
    ).not.toBeInTheDocument();
  }
});

it("sends the directions of the criteria only for Every set contributes, and an in-flight answer cannot outlive its universe", async () => {
  let release: (value: unknown) => void = () => {};
  vi.mocked(invoke).mockImplementation(async (command) =>
    command === "maximize_ninja_stat"
      ? new Promise((resolve) => (release = resolve))
      : [],
  );
  const user = userEvent.setup();
  render(<Harness />);
  await addCriterion(user);
  await user.selectOptions(screen.getByLabelText("Comparator 1"), "LTE");
  await user.selectOptions(
    screen.getByLabelText("Accessory relevance"),
    "EVERY_SET_CONTRIBUTES",
  );
  await user.click(findMaximum());
  const request = (
    maximumCalls()[0][1] as {
      request: { scope: { relevance_criteria: unknown } };
    }
  ).request;
  expect(request.scope.relevance_criteria).toEqual([
    { stat_id: "stat:damage_rate", kind: null, comparator: "LTE" },
  ]);
  expect(screen.getByRole("status")).toHaveTextContent(
    "Finding the exact maximum",
  );
  // The universe changes while it is being calculated: the late answer is dropped.
  await user.click(screen.getByLabelText("AW1"));
  release(maximumResult());
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(
    screen.queryByText("Maximum in this universe: 230%"),
  ).not.toBeInTheDocument();
});

it("says why a maximum cannot be certified instead of showing a value", async () => {
  const user = userEvent.setup();
  for (const [status, text] of [
    [
      "WORK_LIMIT_EXCEEDED",
      "The work limit was reached. No exact maximum was certified.",
    ],
    ["UNSUPPORTED_OBJECTIVE", /cannot be calculated exactly/],
    ["NO_COMPATIBLE_CONTRIBUTION", /none has a compatible contribution/],
    ["NO_VALID_LOADOUT", /No complete build exists in this universe/],
  ] as const) {
    mockMaximum(
      maximumResult({
        status,
        maximum: null,
        maximum_text: null,
        witness: null,
        breakdown: null,
        contributions: [],
        reason: "Because of the reason of the day.",
      }),
    );
    const { unmount } = render(<Harness />);
    await addCriterion(user);
    await user.click(findMaximum());
    expect(await screen.findByText(text)).toBeInTheDocument();
    expect(screen.getByText("Because of the reason of the day.")).toBeVisible();
    expect(screen.queryByText(/Maximum in this universe/)).toBeNull();
    expect(screen.queryByRole("button", { name: /Open maximum/ })).toBeNull();
    unmount();
  }
});

it("opens the witness in the Ninja Builder, asking first when a different draft is there", async () => {
  mockMaximum();
  const user = userEvent.setup();
  const view = render(<Harness />);
  await addCriterion(user);
  await user.click(findMaximum());
  await user.click(
    await screen.findByRole("button", {
      name: "Open maximum in Ninja Builder",
    }),
  );
  expect(opened).toHaveBeenCalledTimes(1);
  expect(opened.mock.calls[0][0]).toEqual(build);
  view.unmount();
  // With a Builder draft in place the existing confirmation protects it.
  opened.mockClear();
  const draft = vi.fn();
  render(
    <GeneratorWithDraft
      onOpen={(b) => {
        draft(b);
      }}
    />,
  );
  await addCriterion(user);
  await user.click(findMaximum());
  await user.click(
    await screen.findByRole("button", {
      name: "Open maximum in Ninja Builder",
    }),
  );
  expect(draft).not.toHaveBeenCalled();
  expect(screen.getByText("Replace Ninja Builder draft?")).toBeInTheDocument();
  await user.click(
    screen.getByRole("button", { name: "Open in Ninja Builder" }),
  );
  expect(draft).toHaveBeenCalledWith(build);
});
function GeneratorWithDraft({
  onOpen,
}: {
  onOpen: (b: NinjaBuildDraft) => void;
}) {
  const [s, update] = useState(
    () =>
      ({ ...emptyNinjaGeneratorSession(), detailedView: true }) as ReturnType<
        typeof emptyNinjaGeneratorSession
      >,
  );
  const c = useNinjaGenerator(update);
  return (
    <NinjaGenerator
      session={s}
      update={update}
      controller={c}
      hasBuilderDraft
      onOpenInBuilder={onOpen}
    />
  );
}

// -- Order Results ---------------------------------------------------------------------------
const PERCENT = "ADD_PERCENT_POINTS|ADDITIVE";
const FLAT = "ADD_FLAT|ADDITIVE";
const orderOptions: NinjaGeneratorOptions = {
  ...o,
  stats: [
    ...o.stats,
    {
      stat_id: "stat:physical_defense",
      label: "Physical Defense",
      kinds: [
        { id: FLAT, label: "Flat", unit: "" },
        { id: PERCENT, label: "Percentage points", unit: "%" },
      ],
    },
    {
      stat_id: "stat:strategy_defense",
      label: "Strategy Defense",
      kinds: [
        { id: FLAT, label: "Flat", unit: "" },
        { id: PERCENT, label: "Percentage points", unit: "%" },
      ],
    },
  ],
  sort: {
    max_keys: 4,
    groups: [
      {
        group_id: "group:defense",
        label: "Defense",
        stat_ids: ["stat:physical_defense", "stat:strategy_defense"],
        kinds: [
          { id: FLAT, label: "Flat", unit: "" },
          { id: PERCENT, label: "Percentage points", unit: "%" },
        ],
      },
    ],
  },
};
const damageDesc = {
  target: { type: "STAT" as const, stat_id: "stat:damage_rate", kind: null },
  direction: "DESC" as const,
};
const lowestAsc = {
  target: {
    type: "AGGREGATE" as const,
    group_id: "group:defense",
    function: "LOWEST" as const,
    kind: FLAT,
  },
  direction: "ASC" as const,
};
const twoNinjas = [
  { ...response.ninjas[0], ninja_id: "n2", role: "SUPPORT" },
  { ...response.ninjas[0], ninja_id: "n1" },
];
const ranked = (
  order: { applied_sort: (typeof damageDesc)[]; labels: string[] },
  extra: Partial<NinjaSearch> = {},
): NinjaSearch => ({
  ...response,
  session_id: "s2",
  ninjas: twoNinjas,
  order: {
    requested: true,
    applied: true,
    reason: null,
    uncertified_ninjas: 0,
    ...order,
  },
  ranks: {
    n2: { exact: true, values: [{ label: "Damage Rate", text: "+440%" }] },
    n1: { exact: true, values: [{ label: "Damage Rate", text: "+271%" }] },
  },
  ...extra,
});
async function openOrder(user: ReturnType<typeof userEvent.setup>) {
  await user.click(screen.getByRole("button", { name: /Order results/ }));
  return within(screen.getByRole("region", { name: "Order results" }));
}
async function compose(
  user: ReturnType<typeof userEvent.setup>,
  panel: ReturnType<typeof within>,
  n: number,
  target: string,
  direction: "ASC" | "DESC",
) {
  await user.click(panel.getByRole("button", { name: "Add sort" }));
  await user.selectOptions(
    panel.getByLabelText(`Value to order by ${n}`),
    target,
  );
  await user.selectOptions(panel.getByLabelText(`Direction ${n}`), direction);
}
it("keeps the default order exactly as before when no sort key exists", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(orderOptions);
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findByRole("button", { name: "View families" });
  // The request is exactly the one a search always had (no second argument).
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
  expect(vi.mocked(ninjaGeneratorApi.start).mock.calls[0]).toHaveLength(1);
  expect(screen.queryByTestId("ng-rank")).toBeNull();
  expect(screen.queryByTestId("ng-order-note")).toBeNull();
  expect(screen.getByText(/canonical order$/)).toBeVisible();
  const panel = await openOrder(user);
  expect(panel.getByTestId("sort-status")).toHaveTextContent("Default order");
});
it("composes an order without searching, sends it with the next Generate and ranks only on Apply", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(orderOptions);
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("button", { name: "Generate complete builds" });
  const panel = await openOrder(user);
  expect(panel.getByTestId("sort-status")).toHaveTextContent("No results yet");
  await compose(user, panel, 1, "S:stat:damage_rate", "DESC");
  await compose(user, panel, 2, "L:group:defense", "ASC");
  // Editing selectors never searches.
  expect(ninjaGeneratorApi.start).not.toHaveBeenCalled();
  expect(ninjaGeneratorApi.applyOrder).not.toHaveBeenCalled();
  expect(panel.getByRole("button", { name: "Apply order" })).toBeDisabled();
  await user.click(
    screen.getByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findByRole("button", { name: "View families" });
  expect(ninjaGeneratorApi.start).toHaveBeenCalledExactlyOnceWith(
    expect.anything(),
    [damageDesc, lowestAsc],
  );
  expect(ninjaGeneratorApi.applyOrder).not.toHaveBeenCalled();
});
it("ranks Ninja Results in Rust: the order and values it answers are shown, React never sorts", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue({
    ...orderOptions,
    ninjas: [
      { ...o.ninjas[0], id: "n1", name: "Ninja One" },
      { ...o.ninjas[1], id: "n2", name: "Ninja Two" },
    ],
  });
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    ninjas: [
      { ...response.ninjas[0], ninja_id: "n1" },
      { ...response.ninjas[0], ninja_id: "n2", role: "SUPPORT" },
    ],
  });
  vi.mocked(ninjaGeneratorApi.applyOrder).mockResolvedValue(
    ranked({ applied_sort: [damageDesc], labels: ["Damage Rate"] }),
  );
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findAllByRole("button", { name: /View families/ });
  expect(visibleNinjas()).toEqual(["Ninja One", "Ninja Two"]);
  // Edit the form AFTER Generate: Apply order must not use it.
  await user.click(screen.getByText("Query and scopes"));
  await user.click(screen.getByLabelText("AW1"));
  const panel = await openOrder(user);
  await compose(user, panel, 1, "S:stat:damage_rate", "DESC");
  expect(ninjaGeneratorApi.applyOrder).not.toHaveBeenCalled();
  await user.click(panel.getByRole("button", { name: "Apply order" }));
  expect(ninjaGeneratorApi.applyOrder).toHaveBeenCalledExactlyOnceWith("s1", [
    damageDesc,
  ]);
  await waitFor(() =>
    expect(visibleNinjas()).toEqual(["Ninja Two", "Ninja One"]),
  );
  // The panel recognises the order Rust echoed (its own field order) as the one just composed.
  expect(screen.getByTestId("sort-status")).toHaveTextContent(
    "Applied order: Damage Rate ↓",
  );
  const values = screen.getAllByTestId("ng-rank").map((e) => e.textContent);
  expect(values[0]).toContain("#1");
  expect(values[0]).toContain("Damage Rate: +440%");
  expect(values[0]).toContain("Exact");
  expect(values[1]).toContain("#2");
  expect(screen.getByTestId("ng-order-note")).toHaveTextContent(
    "Combined Profiles and Concrete Builds keep their canonical order",
  );
  expect(screen.getByText(/ranked Ninjas and Build Families$/)).toBeVisible();
  // The changed form is still announced: these results use the previous query.
  expect(screen.getByText(/Form changed/)).toBeVisible();
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
});
it("resets to the default order with one request and no ranking text", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(orderOptions);
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue(
    ranked({ applied_sort: [damageDesc], labels: ["Damage Rate"] }),
  );
  vi.mocked(ninjaGeneratorApi.applyOrder).mockResolvedValue({
    ...response,
    session_id: "s3",
    order: {
      requested: false,
      applied: true,
      reason: null,
      applied_sort: [],
      labels: [],
      uncertified_ninjas: 0,
    },
  });
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findAllByTestId("ng-rank");
  const panel = await openOrder(user);
  await user.click(panel.getByRole("button", { name: "Reset to default" }));
  expect(ninjaGeneratorApi.applyOrder).toHaveBeenCalledExactlyOnceWith(
    "s2",
    [],
  );
  await waitFor(() => expect(screen.queryByTestId("ng-rank")).toBeNull());
  expect(screen.queryByTestId("ng-order-note")).toBeNull();
  expect(screen.getByText(/canonical order$/)).toBeVisible();
});
it("never presents an identity without a certified ranking as exact", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(orderOptions);
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue(
    ranked(
      { applied_sort: [damageDesc], labels: ["Damage Rate"] },
      {
        order: {
          requested: true,
          applied: true,
          reason: null,
          applied_sort: [damageDesc],
          labels: ["Damage Rate"],
          uncertified_ninjas: 1,
        },
        ranks: {
          n2: {
            exact: true,
            values: [{ label: "Damage Rate", text: "+440%" }],
          },
          n1: { exact: false, values: [] },
        },
      },
    ),
  );
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  const lines = (await screen.findAllByTestId("ng-rank")).map(
    (e) => e.textContent,
  );
  expect(lines[0]).toContain("Exact");
  expect(lines[1]).toContain("No exact ranking (not certified)");
  expect(lines[1]).not.toContain("Exact ·");
  expect(lines[1]).not.toMatch(/#\d/);
  expect(screen.getByTestId("ng-order-uncertified")).toHaveTextContent(
    "1 Ninja has no exact ranking",
  );
});
it("says so, and lists the default order, when the order could not be applied", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(orderOptions);
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    order: {
      requested: true,
      applied: false,
      reason: "This order needs more work than a search may do.",
      applied_sort: [],
      labels: ["Damage Rate"],
      uncertified_ninjas: 0,
    },
  });
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  expect(await screen.findByTestId("ng-order-not-applied")).toHaveTextContent(
    "This order needs more work than a search may do.",
  );
  expect(screen.queryByTestId("ng-rank")).toBeNull();
  expect(screen.getByText(/canonical order$/)).toBeVisible();
});
it("ranks Families too, inherits the order, and keeps Profiles and Builds canonical", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(orderOptions);
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue(
    ranked({ applied_sort: [damageDesc], labels: ["Damage Rate"] }),
  );
  vi.mocked(ninjaGeneratorApi.families).mockResolvedValue([
    {
      ...family,
      id: 7,
      rank: { exact: true, values: [{ label: "Damage Rate", text: "+440%" }] },
    },
    {
      ...family,
      id: 3,
      rank: { exact: true, values: [{ label: "Damage Rate", text: "+271%" }] },
    },
  ]);
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await user.click(
    (await screen.findAllByRole("button", { name: "View families" }))[0],
  );
  await screen.findByText("Build Family #1");
  // Ranked positions, not session ids; the value each Family is ordered by.
  expect(screen.getByText("Build Family #2")).toBeVisible();
  expect(screen.queryByText("Build Family 8")).toBeNull();
  expect(screen.getByTestId("ng-families-ranked")).toHaveTextContent(
    "Damage Rate ↓",
  );
  const lines = screen.getAllByTestId("ng-rank").map((e) => e.textContent);
  expect(lines[0]).toContain("Damage Rate: +440%");
  expect(lines[1]).toContain("Damage Rate: +271%");
  // The order is composed at Ninja Results, not inside a Family.
  expect(screen.queryByRole("button", { name: /Order results/ })).toBeNull();
  await user.click(
    screen.getAllByRole("button", { name: "Explore Combined Profiles" })[1],
  );
  expect(ninjaGeneratorApi.profiles).toHaveBeenCalledWith("s2", 3, 0);
  await screen.findByTestId("ng-profiles-canonical");
  expect(screen.getByRole("button", { name: /Family #2/ })).toBeVisible();
  await user.click(
    screen.getByRole("button", { name: "Request Concrete Builds" }),
  );
  await screen.findByTestId("ng-concrete-canonical");
  // Back at Ninja Results the panel is there again.
  await user.click(screen.getByRole("button", { name: "Ninja Results" }));
  expect(screen.getByRole("button", { name: /Order results/ })).toBeVisible();
});
it("keeps the canonical Family numbers when no order is applied", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(orderOptions);
  vi.mocked(ninjaGeneratorApi.families).mockResolvedValue([
    { ...family, id: 7 },
  ]);
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "View families" }),
  );
  await screen.findByText("Build Family 8");
  expect(screen.queryByTestId("ng-rank")).toBeNull();
  expect(screen.queryByTestId("ng-families-ranked")).toBeNull();
  await user.click(
    screen.getByRole("button", { name: "Explore Combined Profiles" }),
  );
  await screen.findByText(/Combined Profiles ·/);
  expect(screen.queryByTestId("ng-profiles-canonical")).toBeNull();
});
it("limits an order to four keys", async () => {
  vi.mocked(ninjaGeneratorApi.options).mockResolvedValue(orderOptions);
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("button", { name: "Generate complete builds" });
  const panel = await openOrder(user);
  for (let i = 0; i < 4; i++)
    await user.click(panel.getByRole("button", { name: "Add sort" }));
  expect(panel.getByRole("button", { name: "Add sort" })).toBeDisabled();
});

it("automatically advances exact batches and distinguishes pending contexts from no solutions", async () => {
  let finish: (value: NinjaSearch) => void = () => {};
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    ninjas: [],
    progress: runningProgress,
  });
  vi.mocked(ninjaGeneratorApi.advance).mockImplementation(
    () =>
      new Promise((resolve) => {
        finish = resolve;
      }),
  );
  render(<Harness />);
  const user = userEvent.setup();
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  expect(await screen.findByText("Search in progress")).toBeVisible();
  expect(
    screen.getByText("No builds found yet. The search has not finished."),
  ).toBeVisible();
  expect(
    screen.queryByText("No Ninjas with valid builds found for this query."),
  ).not.toBeInTheDocument();
  await waitFor(() =>
    expect(ninjaGeneratorApi.advance).toHaveBeenCalledWith("s1"),
  );
  await act(async () =>
    finish({
      ...response,
      progress: {
        ...runningProgress,
        status: "COMPLETE",
        pending_contexts: 0,
        partial_contexts: 0,
        completed_contexts: 2,
        solved_contexts: 2,
      },
    }),
  );
  expect(await screen.findByText("Search complete")).toBeVisible();
  expect(
    screen.queryByRole("button", { name: "Cancel search" }),
  ).not.toBeInTheDocument();
});

it("cancel preserves certified families without declaring the identity complete and resume keeps the session", async () => {
  let late: (value: NinjaSearch) => void = () => {};
  const partial = {
    ...response,
    progress: {
      ...runningProgress,
      completed_contexts: 1,
      solved_contexts: 1,
      partial_contexts: 0,
    },
    ninjas: [
      {
        ...response.ninjas[0],
        families: { status: "PENDING" as const, value: null },
        concrete_builds: { status: "PENDING" as const, value: null },
        found_families: "1",
        found_concrete_builds: "42",
      },
    ],
  };
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue(partial);
  vi.mocked(ninjaGeneratorApi.advance).mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        late = resolve;
      }),
  );
  vi.mocked(ninjaGeneratorApi.cancel).mockResolvedValue({
    ...partial,
    progress: { ...partial.progress, status: "CANCELLED" },
  });
  render(<Harness />);
  const user = userEvent.setup();
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await waitFor(() => expect(ninjaGeneratorApi.advance).toHaveBeenCalled());
  expect(
    screen.getByText(
      "Found so far: 1 families · 42 builds. Final counts are pending.",
    ),
  ).toBeVisible();
  await user.click(screen.getByRole("button", { name: "Cancel search" }));
  expect(
    await screen.findByText("Search cancelled · partial results"),
  ).toBeVisible();
  await act(async () =>
    late({ ...response, progress: { ...runningProgress, status: "COMPLETE" } }),
  );
  expect(screen.queryByText("Search complete")).not.toBeInTheDocument();
  vi.mocked(ninjaGeneratorApi.advance).mockResolvedValueOnce({
    ...response,
    progress: {
      ...runningProgress,
      status: "COMPLETE",
      pending_contexts: 0,
      partial_contexts: 0,
      completed_contexts: 2,
      solved_contexts: 2,
    },
  });
  await user.click(screen.getByRole("button", { name: "Resume search" }));
  expect(await screen.findByText("Search complete")).toBeVisible();
  expect(ninjaGeneratorApi.advance).toHaveBeenLastCalledWith("s1", true);
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
});

it("shows resource-limited results as incomplete with the specific reason", async () => {
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    reason: "Retained-state memory limit reached",
    progress: {
      ...runningProgress,
      status: "INCOMPLETE",
      pending_contexts: 0,
      partial_contexts: 0,
      completed_contexts: 1,
      solved_contexts: 1,
      unresolved_contexts: 1,
    },
  });
  render(<Harness />);
  const user = userEvent.setup();
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  expect(await screen.findByText("Search incomplete")).toBeVisible();
  expect(screen.getByRole("alert")).toHaveTextContent(
    "Retained-state memory limit reached",
  );
  expect(ninjaGeneratorApi.advance).not.toHaveBeenCalled();
});

it("a newer search rejects late batch responses from an older session", async () => {
  let late: (value: NinjaSearch) => void = () => {};
  vi.mocked(ninjaGeneratorApi.start)
    .mockResolvedValueOnce({ ...response, progress: runningProgress })
    .mockResolvedValueOnce({
      ...response,
      session_id: "s2",
      progress: { ...runningProgress, status: "COMPLETE" },
    });
  vi.mocked(ninjaGeneratorApi.advance).mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        late = resolve;
      }),
  );
  render(<Harness />);
  const user = userEvent.setup();
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await waitFor(() => expect(ninjaGeneratorApi.advance).toHaveBeenCalled());
  await user.click(
    screen.getByRole("button", { name: "Generate complete builds" }),
  );
  expect(await screen.findByText("Search complete")).toBeVisible();
  await act(async () =>
    late({ ...response, session_id: "s1", progress: runningProgress }),
  );
  expect(screen.queryByText("Search in progress")).not.toBeInTheDocument();
  expect(ninjaGeneratorApi.advance).toHaveBeenCalledTimes(1);
});

it("an interrupted IPC batch parks the worker and exposes resume instead of a running label", async () => {
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    progress: runningProgress,
  });
  vi.mocked(ninjaGeneratorApi.advance).mockRejectedValue({
    code: "IPC_INTERRUPTED",
    message: "IPC interrupted",
  });
  vi.mocked(ninjaGeneratorApi.cancel).mockResolvedValue({
    ...response,
    progress: { ...runningProgress, status: "CANCELLED" },
  });
  render(<Harness />);
  const user = userEvent.setup();
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  expect(
    await screen.findByText("Search cancelled · partial results"),
  ).toBeVisible();
  expect(screen.getByRole("button", { name: "Resume search" })).toBeEnabled();
  expect(screen.getByRole("alert")).toHaveTextContent("IPC interrupted");
});

it("a lost cancellation response leaves the search incomplete instead of falsely running", async () => {
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    progress: runningProgress,
  });
  vi.mocked(ninjaGeneratorApi.advance).mockImplementation(
    () => new Promise(() => {}),
  );
  vi.mocked(ninjaGeneratorApi.cancel).mockRejectedValue({
    code: "SESSION_EXPIRED",
    message: "Session replaced",
  });
  render(<Harness />);
  const user = userEvent.setup();
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await user.click(
    await screen.findByRole("button", { name: "Cancel search" }),
  );
  expect(await screen.findByText("Search incomplete")).toBeVisible();
  expect(screen.queryByText("Search in progress")).not.toBeInTheDocument();
  expect(
    screen
      .getAllByRole("alert")
      .some((el) => el.textContent?.includes("Session replaced")),
  ).toBe(true);
});

it("exposes context failure reasons for a ninja that has no certified families to navigate", async () => {
  const issue =
    "This Ninja has no registered combat type; weapon compatibility cannot be certified";
  vi.mocked(ninjaGeneratorApi.start).mockResolvedValue({
    ...response,
    ninjas: [
      {
        ...response.ninjas[0],
        families: { status: "NOT_CERTIFIED", value: null },
        concrete_builds: { status: "NOT_CERTIFIED", value: null },
        found_families: "0",
        found_concrete_builds: "0",
      },
    ],
    preflight: [
      {
        context,
        baseline: [],
        baseline_satisfies: false,
        residuals: [],
        status: "NOT_CERTIFIED",
        equipment_states: null,
        accessory_states: null,
        issue,
      },
    ],
    progress: {
      ...runningProgress,
      status: "INCOMPLETE",
      pending_contexts: 0,
      partial_contexts: 0,
      completed_contexts: 0,
      unresolved_contexts: 1,
    },
  });
  render(<Harness />);
  const user = userEvent.setup();
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await user.click(await screen.findByText("Ninjas with unresolved contexts"));
  expect(screen.getByText(new RegExp(issue))).toBeVisible();
  expect(
    screen.queryByRole("button", { name: "View families" }),
  ).not.toBeInTheDocument();
});

it("jumps by exact rank and expands the native contributions of the selected build", async () => {
  const user = userEvent.setup();
  const last = "9007199254741103";
  vi.mocked(ninjaGeneratorApi.profiles).mockImplementation(
    async (_sid, _fid, offset) => ({
      ...profiles,
      offset,
      count: exact("1792"),
      has_more: offset + 5 < 1792,
      items: Array.from({ length: Math.min(5, 1792 - offset) }, (_, i) => ({
        ...profiles.items[0],
        id: offset + i,
        concrete_count: last,
      })),
    }),
  );
  vi.mocked(ninjaGeneratorApi.concrete).mockImplementation(
    async (_s, _f, _p, offset) => ({
      ...concrete,
      offset,
      count: exact(last),
      items: Array.from({ length: 6 }, () => build),
      presentation: Array.from({ length: 6 }, () =>
        concretePresentation(build),
      ),
    }),
  );
  const base = {
    stat: "CC Resistance",
    operation: "ADD_PERCENT_POINTS",
    stacking: "ADDITIVE",
    cap: "",
    id: "0",
    source: "",
    value: "+220%",
  };
  vi.mocked(ninjaGeneratorApi.inspect).mockImplementation(
    async (_s, _f, _p, rank) =>
      ({
        summary: [base],
        ledger: [
          { ...base, source: "Talent", value: "+175%" },
          { ...base, source: "Set " + rank, value: "+45%" },
        ],
        raw: {
          summary: [
            { stat_id: "stat:control_resistance", ledger_indices: [0, 1] },
          ],
        },
      }) as NinjaBuild,
  );
  render(<Harness detailedView={false} />);
  await user.click(
    await screen.findByRole("button", { name: "Generate complete builds" }),
  );
  await screen.findByRole("button", { name: "Go to last · Bonus profile" });
  const profileField = await screen.findByRole("textbox", {
    name: "Go to · Bonus profile",
  });
  await user.clear(profileField);
  await user.type(profileField, "1700{Enter}");
  await waitFor(() =>
    expect(ninjaGeneratorApi.profiles).toHaveBeenCalledWith("s1", 0, 1695),
  );
  const variant = await screen.findByRole("textbox", {
    name: "Go to · Variant",
  });
  await waitFor(() =>
    expect(
      screen.getByRole("button", { name: "Go to last · Variant" }),
    ).toBeEnabled(),
  );
  await user.clear(variant);
  await user.type(variant, last + "{Enter}");
  await waitFor(() =>
    expect(ninjaGeneratorApi.inspect).toHaveBeenCalledWith(
      "s1",
      0,
      1699,
      "9007199254741102",
    ),
  );
  await user.click(screen.getByRole("button", { name: "All stats" }));
  await user.click(
    await screen.findByText("CC Resistance", { selector: "summary span" }),
  );
  expect(screen.getByText("Set 9007199254741102")).toBeVisible();
  expect(screen.getByText("+175%")).toBeVisible();
  expect(screen.getByText("+45%")).toBeVisible();
  const current = screen.getByRole("textbox", { name: "Go to · Variant" });
  await user.clear(current);
  await user.type(current, "0{Enter}");
  expect(current).toHaveAttribute("aria-invalid", "true");
  expect(ninjaGeneratorApi.start).toHaveBeenCalledTimes(1);
});
