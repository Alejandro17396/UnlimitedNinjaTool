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
import { beforeEach, expect, it, vi } from "vitest";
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
function Harness() {
  const [s, update] = useState(emptyNinjaGeneratorSession);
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
    const [s, update] = useState(emptyNinjaGeneratorSession);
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
    const [s, update] = useState(emptyNinjaGeneratorSession);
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
