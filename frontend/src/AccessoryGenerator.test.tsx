import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import App from "./App";
import { allInfo, allPool, collectionPool } from "./collectionsFixtures";

it("blocks Generate and Maximum when its Collection cannot resolve candidates", async () => {
  const original = vi.mocked(invoke).getMockImplementation()!;
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "list_collections")
      return [{ id: 7, name: "Empty", usable_count: 0, member_count: 2 }];
    if (command === "describe_candidate_source")
      return {
        ...collectionPool().info,
        candidate_count: 0,
        members_usable: 0,
      };
    if (
      command === "get_accessory_generator_options" &&
      (args as { source: { type: string } }).source.type === "COLLECTION"
    )
      throw { code: "POOL_EMPTY", message: "No usable candidates" };
    return original(command, args);
  });
  const user = userEvent.setup();
  await openGenerator(user);
  await user.type(screen.getByLabelText("Value 1"), "50");
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Accessories Candidate source" }),
    "C:7",
  );
  await screen.findByText(/Nothing can be searched from this source/);
  expect(
    screen.getByRole("button", { name: "Generate combinations" }),
  ).toBeDisabled();
  expect(
    screen.getByRole("button", { name: /Find maximum for/ }),
  ).toBeDisabled();
  expect(calls("start_accessory_search")).toHaveLength(0);
});

it("keeps Candidate Source separate from contribution source and freezes Collection pages and variants", async () => {
  const original = vi.mocked(invoke).getMockImplementation()!;
  const pool = collectionPool();
  let deleted = false;
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "list_collections")
      return [{ id: 7, name: "Owned", usable_count: 1, member_count: 2 }];
    if (command === "describe_candidate_source") {
      if (deleted) throw { code: "NOT_FOUND", message: "Deleted Collection" };
      return pool.info;
    }
    if (command === "get_accessory_generator_options") {
      if (
        deleted &&
        (args as { source: { type: string } }).source.type === "COLLECTION"
      )
        throw { code: "NOT_FOUND", message: "Deleted Collection" };
      return { ...options, source: pool.info };
    }
    if (command === "maximize_accessory_stat")
      return {
        status: "EXACT",
        maximum_text: "60%",
        witness: null,
        contributions: [],
        pool: { label: pool.info.label },
        scope_label: "Active Pairs",
      };
    const result = await original(command, args);
    return command === "start_accessory_search"
      ? { ...(result as AccessoryGeneratorPage), pool }
      : result;
  });
  const user = userEvent.setup();
  await openGenerator(user);
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Accessories Candidate source" }),
    "C:7",
  );
  await screen.findByText(/1\/2 members usable/);
  await waitFor(() =>
    expect(screen.getByTestId("pool-scope")).toHaveTextContent(
      "Candidates: Collection: Owned",
    ),
  );
  await waitFor(() =>
    expect(
      screen.getByRole("button", { name: /Find maximum for/ }),
    ).toBeEnabled(),
  );
  await user.click(screen.getByRole("button", { name: /Find maximum for/ }));
  expect(calls("maximize_accessory_stat")[0][1]).toMatchObject({
    request: {
      pool: { COLLECTION: { id: 7 } },
      scope: { source: "SET_BONUSES" },
    },
  });
  generate = serve(37);
  await generateWith(user);
  await waitFor(() => expect(cards().length).toBeGreaterThan(0));
  expect(lastRequest()).toMatchObject({
    source: { type: "COLLECTION", id: 7 },
    query: { source: "SET_BONUSES" },
  });
  deleted = true;
  await user.click(screen.getByRole("button", { name: "Accessory Builder" }));
  await user.click(screen.getByRole("button", { name: "Accessory Generator" }));
  await waitFor(() =>
    expect(screen.getAllByText(/Deleted Collection/).length).toBeGreaterThan(0),
  );
  expect(cards().length).toBeGreaterThan(0);
  expect(
    screen.getByRole("button", { name: "Generate combinations" }),
  ).toBeDisabled();
  expect(screen.queryByTestId("pool-scope")).toBeNull();
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Accessories Candidate source" }),
    "ALL",
  );
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row).length).toBeGreaterThan(0));
  expect(variantRequests()[0].pool).toEqual(pool.frozen);
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() =>
    expect(calls("get_accessory_search_page")).toHaveLength(1),
  );
  expect(lastRequest().pool).toEqual(pool.frozen);
});

it("Maximum respects ActivePairs, source and relevance direction but never thresholds", async () => {
  const original = vi.mocked(invoke).getMockImplementation()!;
  vi.mocked(invoke).mockImplementation(async (command, args) =>
    command === "maximize_accessory_stat"
      ? {
          status: "EXACT",
          maximum_text: "141%",
          witness: null,
          contributions: [],
          pool: { label: "All Accessories" },
          scope_label: "Active Pairs · Set bonuses · Any valid combination",
        }
      : original(command, args),
  );
  const user = userEvent.setup();
  await openGenerator(user);
  const find = () => screen.getByRole("button", { name: /Find maximum for/ });
  expect(calls("maximize_accessory_stat")).toHaveLength(0);
  await user.click(find());
  await screen.findByText("Maximum in current pool: 141%");
  expect(screen.getByLabelText("Value 1")).toHaveValue(null);
  expect(calls("maximize_accessory_stat")[0][1]).toEqual({
    request: {
      objective: { stat_id: "stat:attack", kind_id: PERCENT },
      pool: "ALL",
      scope: {
        source: "SET_BONUSES",
        relevance: "ANY_VALID",
        relevance_criteria: [],
      },
    },
  });
  await user.type(screen.getByLabelText("Value 1"), "50");
  expect(screen.getByText("Maximum in current pool: 141%")).toBeVisible();
  await user.selectOptions(screen.getByLabelText("Comparator 1"), "LTE");
  expect(screen.getByText("Maximum in current pool: 141%")).toBeVisible();
  await user.click(
    within(screen.getByRole("group", { name: "Relevance" })).getByRole(
      "radio",
      { name: /Every set contributes/ },
    ),
  );
  expect(
    screen.queryByText(/Maximum in current pool:/),
  ).not.toBeInTheDocument();
  await user.click(find());
  await screen.findByText("Maximum in current pool: 141%");
  expect(
    (
      calls("maximize_accessory_stat").at(-1)![1] as {
        request: { scope: unknown };
      }
    ).request.scope,
  ).toEqual({
    source: "SET_BONUSES",
    relevance: "EVERY_SET_CONTRIBUTES",
    relevance_criteria: [
      { stat_id: "stat:attack", kind: null, comparator: "LTE" },
    ],
  });
  await user.type(screen.getByLabelText("Value 1"), "1");
  expect(screen.getByText("Maximum in current pool: 141%")).toBeVisible();
  await user.selectOptions(screen.getByLabelText("Comparator 1"), "GTE");
  expect(
    screen.queryByText(/Maximum in current pool:/),
  ).not.toBeInTheDocument();
  await user.click(find());
  await screen.findByText("Maximum in current pool: 141%");
  await user.click(
    within(
      screen.getByRole("group", { name: "Contribution source" }),
    ).getByRole("radio", { name: /Total accessory contribution/ }),
  );
  expect(
    screen.queryByText(/Maximum in current pool:/),
  ).not.toBeInTheDocument();
  expect(calls("maximize_accessory_stat")).toHaveLength(3);
  expect(calls("start_accessory_search")).toHaveLength(0);
});
import type {
  AccessoryGeneratedCombination,
  AccessoryGeneratedLoadout,
  AccessoryGeneratorOptions,
  AccessoryGeneratorPage,
  AccessoryGeneratorQuery,
  AccessoryGeneratorRequest,
  AccessoryPageRequest,
  AccessoryLoadout,
  AccessoryProfileKey,
  AccessoryStageProfile,
  AccessoryVariantsPage,
  AccessoryVariantsRequest,
  BonusStatus,
  PiecePreview,
  VariantsSummary,
} from "./api";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

const PERCENT = "ADD_PERCENT_POINTS|ADDITIVE";
const FLAT = "ADD_FLAT|ADDITIVE";
const attack = {
  stat_id: "stat:attack",
  label: "Attack",
  kinds: [{ id: PERCENT, label: "Percentage points", unit: "%" }],
};
const options: AccessoryGeneratorOptions = {
  source: allInfo("All Accessories"),
  bonus_stats: [
    attack,
    {
      stat_id: "stat:hp",
      label: "HP",
      kinds: [{ id: PERCENT, label: "Percentage points", unit: "%" }],
    },
  ],
  total_stats: [
    attack,
    {
      stat_id: "stat:force",
      label: "Force",
      kinds: [{ id: FLAT, label: "Flat", unit: "" }],
    },
  ],
  pool_scope: "CATALOGUE",
  pool_size: 40,
  set_count: 4,
  search_space: 390625,
  max_criteria: 3,
  sort_bonus: { max_keys: 4, groups: [] },
  sort_total: { max_keys: 4, groups: [] },
  page_size: 2,
  max_page_size: 50,
  variants_page_size: 6,
};
const FAMILIES = ["FORCE", "CHAKRA", "AGILITY", "POWER"] as const;
const LABEL = {
  FORCE: "Force",
  CHAKRA: "Chakra",
  AGILITY: "Agility",
  POWER: "Power",
};
const SLOTS = [
  ["headband", "necklace"],
  ["pendant", "amulet"],
  ["bangle", "bracelet"],
  ["gloves", "ring"],
];
const slotKeys = SLOTS.flat();
const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
const SET_NAMES = ["Izanami", "Radiance", "Guren", "Senju"];
const setId = (name: string) => `accessory_set:${name.toLowerCase()}`;

/** A loadout whose ids carry `n`, so a cursor or a selection can be told apart. */
const loadoutOf = (n: number): AccessoryLoadout =>
  Object.fromEntries(
    slotKeys.map((slot) => [
      slot,
      {
        set_id: setId("Izanami"),
        piece_id: `accessory_piece:izanami_${slot}_${n}`,
        stage: "R1",
      },
    ]),
  ) as AccessoryLoadout;

const pairStatus = (
  family: (typeof FAMILIES)[number],
  set: string,
  stage: string,
): BonusStatus => ({
  family,
  category: LABEL[family],
  slots: SLOTS[FAMILIES.indexOf(family)].map(cap),
  state: "ACTIVE",
  active: true,
  reason: null,
  set_id: setId(set),
  set_name: set,
  stage,
  stage_label: stage,
  support: "FULL",
  bonus: null,
});
const fullStatus = (set: string | null, stage: string): BonusStatus => ({
  family: null,
  category: null,
  slots: [],
  state: set ? "ACTIVE" : "DIFFERENT_SETS",
  active: !!set,
  reason: set ? null : "The eight pieces belong to different sets",
  set_id: set ? setId(set) : null,
  set_name: set,
  stage: set ? stage : null,
  stage_label: set ? stage : null,
  support: set ? "FULL" : null,
  bonus: null,
});
/** What Rust resolved for one piece: its own stats and the state of its pair and of the full set. */
const previewsOf = (n: number, stage: string): PiecePreview[] =>
  slotKeys.map((slot) => ({
    slot: slot.toUpperCase(),
    piece_id: `accessory_piece:izanami_${slot}_${n}`,
    set_id: setId("Izanami"),
    set_name: "Izanami",
    name: `Izanami ${cap(slot)}`,
    stage,
    stage_label: stage,
    contribution: [{ label: "Force", value: "69500", growth: null }],
    set_progress: null,
    bonuses: [
      {
        kind: "PAIR" as const,
        label: "Force pair",
        threshold: null,
        current: 2,
        required: 2,
        state: "ACTIVE" as const,
        reason: null,
        note: null,
        effective_stage: stage,
        effective_stage_label: stage,
        support: "FULL",
        active: {
          heading: "Force pair",
          stage,
          rows: [],
          source_text: `Izanami Force pair at ${stage}`,
          piece_ids: [],
        },
        potential: null,
      },
      {
        kind: "FULL_SET" as const,
        label: "Izanami full set",
        threshold: 8,
        current: 8,
        required: 8,
        state: "ACTIVE" as const,
        reason: null,
        note: null,
        effective_stage: stage,
        effective_stage_label: stage,
        support: "FULL",
        active: {
          heading: "8-piece bonus",
          stage,
          rows: [],
          source_text: `Izanami 8-piece at ${stage}`,
          piece_ids: [],
        },
        potential: null,
      },
    ],
  }));
const resultOf = (
  n: number,
  stage = "R1",
  variant = false,
): AccessoryGeneratedLoadout => ({
  loadout: loadoutOf(n),
  key: `result-${n}`,
  sort_values: [],
  slots: slotKeys.map((slot, i) => ({
    set_id: setId("Izanami"),
    set_name: "Izanami",
    piece_id: `accessory_piece:izanami_${slot}_${n}`,
    stage,
    slot: slot.toUpperCase() as never,
    attribute_family: FAMILIES[Math.floor(i / 2)],
    pair_family: FAMILIES[Math.floor(i / 2)],
    name: `Izanami ${cap(slot)}`,
    stage_label: stage,
    stats: [],
    asset_id: null,
  })),
  pairs: FAMILIES.map((f) => pairStatus(f, "Izanami", stage)),
  full_set: fullStatus("Izanami", stage),
  bonuses: [],
  criteria: [
    {
      stat_id: "stat:attack",
      stat_label: "Attack",
      kind_id: PERCENT,
      kind_label: "Percentage points",
      comparator: "GTE",
      comparator_symbol: ">=",
      required: 50,
      required_text: "50%",
      calculated: 55,
      calculated_text: "+55%",
      matched: true,
      contributions: [
        {
          label: "Izanami Force pair",
          stage,
          stage_label: stage,
          value: "+25%",
        },
      ],
    },
  ],
  previews: variant ? previewsOf(n, stage) : [],
});
const stats = (over: Partial<AccessoryGeneratorPage["stats"]> = {}) => ({
  pool_size: 40,
  search_space: 390625,
  states_processed: 7,
  transitions_considered: 10,
  states_pruned: 1,
  empty_slots: [],
  empty_pairs: [],
  elapsed_ms: 1,
  ...over,
});

/**
 * Combination `n` holds profiles `n * 100 + p`. A profile's key carries that code in its first
 * total, so the variants request can name the profile back; its representative is result
 * `n * 100 + p` and its concrete variants are results `10000 * n + 100 * p + k`.
 */
const code = (n: number, p: number) => n * 100 + p;
const keyOf = (n: number, p: number): AccessoryProfileKey => ({
  pairs: FAMILIES.map((family) => ({
    family,
    set_id: setId("Izanami"),
    stage: "R1",
  })),
  full_set: { set_id: setId("Izanami"), stage: "R1" },
  totals: [code(n, p) * 1_000_000],
});
const profileOf = (
  n: number,
  p: number,
  summary: Partial<VariantsSummary> = {},
  stage = "R1",
  over: Partial<AccessoryStageProfile> = {},
): AccessoryStageProfile => ({
  id: `profile-${n}-${p}`,
  key: keyOf(n, p),
  pairs: FAMILIES.map((family) => ({
    family,
    family_label: LABEL[family],
    set_id: setId("Izanami"),
    set_name: "Izanami",
    stage,
    stage_label: stage,
  })),
  full_set: {
    set_id: setId("Izanami"),
    set_name: "Izanami",
    stage,
    stage_label: stage,
  },
  variants: {
    count: 3,
    complete: true,
    has_tradeoffs: false,
    representative_is_dominant: true,
    ...summary,
  },
  representative: resultOf(code(n, p), stage, summary.count === 1),
  ...over,
});
const pairSets = (names: string[]) =>
  FAMILIES.map((family, i) => ({
    family,
    family_label: LABEL[family],
    slots: SLOTS[i].map(cap),
    set_id: setId(names[i]),
    set_name: names[i],
  }));
const combinationOf = (
  n: number,
  profiles: AccessoryStageProfile[] = [
    profileOf(n, 1, {}, "BASE"),
    profileOf(n, 2, { count: 5 }, "R1"),
    profileOf(n, 3, { count: 1 }),
  ],
  over: Partial<AccessoryGeneratedCombination> = {},
): AccessoryGeneratedCombination => ({
  id: `combination-${n}`,
  sets: pairSets(["Izanami", "Radiance", "Izanami", "Guren"]),
  single_set: false,
  has_full_set: false,
  profiles,
  profile_count: profiles.length,
  variant_count: profiles.reduce((sum, p) => sum + p.variants.count, 0),
  complete: true,
  ...over,
});
const pageOf = (
  combinations: AccessoryGeneratedCombination[],
  over: Partial<AccessoryGeneratorPage> = {},
): AccessoryGeneratorPage => ({
  session: "session-1",
  page: 1,
  page_size: Math.max(1, combinations.length),
  page_count: 1,
  total_combinations: combinations.length,
  combinations,
  counts: {
    combinations: combinations.length,
    profiles: combinations.reduce((sum, c) => sum + c.profile_count, 0),
    variants: combinations.reduce((sum, c) => sum + c.variant_count, 0),
    complete: combinations.every((c) => c.complete),
  },
  order_complete: true,
  order: { requested: false, applied: true, reason: null },
  stats: stats(),
  pool: allPool("All Accessories"),
  ...over,
});
const STAGES = ["R1", "BASE", "R1"];
const variantOf = (base: number, k: number) =>
  resultOf(base + k, STAGES[k % 3], true);
const serveVariants =
  (total: number, complete = true) =>
  async (request: AccessoryVariantsRequest): Promise<AccessoryVariantsPage> => {
    const id = request.profile.totals[0]! / 1_000_000;
    const base = 10000 * Math.floor(id / 100) + 100 * (id % 100);
    const size = request.limit ?? 6;
    const page = request.page ?? 1;
    const start = (page - 1) * size;
    const end = Math.max(start, Math.min(start + size, total));
    return {
      variants: Array.from({ length: end - start }, (_, i) =>
        variantOf(base, start + i + 1),
      ),
      total,
      complete,
      page,
      page_size: size,
      page_count: Math.ceil(total / size),
      from: end > start ? start + 1 : 0,
      to: end > start ? end : 0,
      stats: stats(),
    };
  };
/** What a search or page command asks the fake Rust for: page `page` of a ranking of the query. */
interface SearchAsk {
  query: AccessoryGeneratorQuery;
  page: number;
  limit: number;
  /** Absent on the first request of a search (Generate). */
  session?: string;
}
/** Serves a ranking of `total` combinations in order, `limit` to a page, known from the first answer. */
const serve = (total: number) => async (request: SearchAsk) => {
  const limit = request.limit;
  const start = (request.page - 1) * limit;
  const end = Math.min(start + limit, total);
  return pageOf(
    Array.from({ length: Math.max(0, end - start) }, (_, i) =>
      combinationOf(start + i + 1),
    ),
    {
      session: request.session ?? "session-1",
      page: request.page,
      page_size: limit,
      page_count: Math.ceil(total / limit),
      total_combinations: total,
    },
  );
};
let generate: (request: SearchAsk) => Promise<AccessoryGeneratorPage>;
let listVariants: (
  request: AccessoryVariantsRequest,
) => Promise<AccessoryVariantsPage>;
const builderEvaluation = {
  previews: [],
  equipped: [],
  complete: false,
  pairs: [],
  full_set: fullStatus(null, ""),
  active_bonuses: [],
  summary: [],
  ledger: [],
  conditional_effects: [],
  raw: {},
};
beforeEach(() => {
  vi.mocked(invoke).mockReset();
  generate = serve(2);
  listVariants = serveVariants(5);
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "get_accessory_generator_options") return options;
    if (command === "start_accessory_search") {
      const r = (args as { request: AccessoryGeneratorRequest }).request;
      return generate({ query: r.query, page: 1, limit: r.limit ?? 10 });
    }
    if (command === "get_accessory_search_page") {
      const r = (args as { request: AccessoryPageRequest }).request;
      return generate({
        query: r.query,
        page: r.page,
        limit: r.limit ?? 10,
        session: r.session,
      });
    }
    if (command === "list_accessory_profile_variants")
      return listVariants(
        (args as { request: AccessoryVariantsRequest }).request,
      );
    if (command === "get_accessory_builder_options")
      return { pieces: [], sets: [] };
    if (command === "evaluate_accessory_build") return builderEvaluation;
    if (command === "create_saved_accessory_loadout")
      return { id: 1, name: (args as { name: string }).name };
    if (command === "list_saved_accessory_loadouts") return [];
    if (command === "list_collections") return [];
    throw new Error(String(command));
  });
});
const calls = (command: string) =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === command);
/** Every search and page request sent to Rust, in order. */
const searchRequests = () =>
  vi
    .mocked(invoke)
    .mock.calls.filter(
      (c) =>
        c[0] === "start_accessory_search" ||
        c[0] === "get_accessory_search_page",
    );
const lastRequest = () =>
  (
    searchRequests().at(-1)![1] as {
      request: AccessoryGeneratorRequest & Partial<AccessoryPageRequest>;
    }
  ).request;
const variantRequests = () =>
  calls("list_accessory_profile_variants").map(
    (c) => (c[1] as { request: AccessoryVariantsRequest }).request,
  );

async function openGenerator(user: ReturnType<typeof userEvent.setup>) {
  render(<App />);
  await user.click(screen.getByRole("button", { name: "Accessory Generator" }));
  await screen.findByTestId("pool-scope");
}
async function generateWith(
  user: ReturnType<typeof userEvent.setup>,
  value = "50",
) {
  await user.type(screen.getByLabelText("Value 1"), value);
  await user.click(
    screen.getByRole("button", { name: "Generate combinations" }),
  );
}
const cards = () =>
  screen.queryAllByRole("listitem", { name: /^Combination \d+$/ });
const profileRows = (card: HTMLElement) =>
  within(card).queryAllByRole("listitem", { name: /^Stage profile \d+$/ });
const variantRows = (scope: ReturnType<typeof within>): HTMLElement[] =>
  scope.queryAllByRole("listitem", { name: /^Variant \d+$/ });
const pageNav = (scope: ReturnType<typeof within>) =>
  scope.getAllByRole("navigation", { name: "Concrete variant navigation" })[0];
const profileNavs = (card: HTMLElement) =>
  within(card).getAllByRole("navigation", { name: "Stage profile navigation" });
async function selectProfile(
  user: ReturnType<typeof userEvent.setup>,
  c: number,
  p: number,
) {
  const card = cards()[c];
  const scope = within(card);
  if (scope.queryByRole("button", { name: "Show stage profiles" }))
    await user.click(
      scope.getByRole("button", { name: "Show stage profiles" }),
    );
  while (
    profileRows(card)[0].getAttribute("aria-label") !== `Stage profile ${p + 1}`
  ) {
    const current = Number(
      profileRows(card)[0].getAttribute("aria-label")!.split(" ").at(-1),
    );
    await user.click(
      within(profileNavs(card)[0]).getByRole("button", {
        name: current < p + 1 ? "Next profile" : "Previous profile",
      }),
    );
  }
  return within(profileRows(card)[0]);
}
async function openProfile(
  user: ReturnType<typeof userEvent.setup>,
  c: number,
  p: number,
) {
  const row = await selectProfile(user, c, p);
  const toggle = row.queryByRole("button", { name: "Show concrete variants" });
  if (toggle) await user.click(toggle);
  return row;
}
async function goVariant(
  user: ReturnType<typeof userEvent.setup>,
  row: ReturnType<typeof within>,
  target: number,
) {
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  let current = Number(
    variantRows(row)[0].getAttribute("aria-label")!.split(" ").at(-1),
  );
  while (current !== target) {
    const next = current + (current < target ? 1 : -1);
    await user.click(
      within(pageNav(row)).getByRole("button", {
        name: current < target ? "Next variant" : "Previous variant",
      }),
    );
    await waitFor(() =>
      expect(variantRows(row)[0]).toHaveAttribute(
        "aria-label",
        `Variant ${next}`,
      ),
    );
    current = next;
  }
}

it("explains the search, its pool, active pairs only, the three levels and that nothing is ranked", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  expect(screen.getByTestId("pool-scope")).toHaveTextContent(
    "the whole catalogue — 40 pieces of 4 sets at their recorded stages, 390,625 possible loadouts",
  );
  expect(screen.getByText(/no ranking or best build/)).toBeInTheDocument();
  expect(screen.getByText(/Active pairs only/)).toBeInTheDocument();
  // Nothing about mixed pairs is offered: no checkbox, no disabled option.
  expect(screen.queryByText(/mixed|inactive pairs/i)).not.toBeInTheDocument();
  expect(searchRequests()).toHaveLength(0);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const levels = screen.getByText(/^Three levels:/);
  expect(levels).toHaveTextContent("structural combination");
  expect(levels).toHaveTextContent("Force, Chakra, Agility, Power");
  expect(levels).toHaveTextContent("stage profiles");
  expect(levels).toHaveTextContent("concrete variants");
});

it("asks for the contribution source and the relevance, with their defaults, and sends them to Rust", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  const source = screen.getByRole("group", { name: "Contribution source" });
  const relevance = screen.getByRole("group", { name: "Relevance" });
  expect(
    within(source).getByRole("radio", { name: /Set bonuses/ }),
  ).toBeChecked();
  expect(
    within(relevance).getByRole("radio", { name: /Any valid combination/ }),
  ).toBeChecked();
  await generateWith(user);
  await screen.findByRole("region", { name: "Generated combinations" });
  expect(lastRequest()).toEqual({
    query: {
      match_mode: "ALL",
      criteria: [
        { stat_id: "stat:attack", kind: null, comparator: "GTE", value: 50 },
      ],
      source: "SET_BONUSES",
      relevance: "ANY_VALID",
    },
    // The default order: no sort keys.
    sort: [],
    source: { type: "ALL" },
    limit: 10,
  });
  await user.click(
    within(source).getByRole("radio", { name: /Total accessory contribution/ }),
  );
  await user.click(
    within(relevance).getByRole("radio", {
      name: /Every set contributes/,
    }),
  );
  await user.selectOptions(screen.getByLabelText("Match"), "ANY");
  await user.click(
    screen.getByRole("button", { name: "Generate combinations" }),
  );
  await waitFor(() =>
    expect(lastRequest().query).toMatchObject({
      match_mode: "ANY",
      source: "TOTAL_ACCESSORY",
      relevance: "EVERY_SET_CONTRIBUTES",
    }),
  );
  // The result says what it measured and whether the space was narrowed.
  expect(
    screen.getByText(/Total accessory contribution · Every set contributes/),
  ).toBeInTheDocument();
});

it("offers the stats of the chosen source and drops, saying so, those it cannot supply", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  const stats = () =>
    within(screen.getByLabelText("Stat 1"))
      .getAllByRole("option")
      .map((o) => o.textContent);
  // Set bonuses: pieces' own stats (Force) are not on offer.
  expect(stats()).toEqual(["Attack", "HP"]);
  await user.click(screen.getByRole("button", { name: "Add criterion" }));
  await user.selectOptions(screen.getByLabelText("Stat 2"), "stat:hp");
  await user.click(
    screen.getByRole("radio", { name: /Total accessory contribution/ }),
  );
  expect(stats()).toEqual(["Attack", "Force"]);
  // HP is not a total-source stat in this catalogue: its row is removed, with a notice.
  expect(
    screen.queryByRole("group", { name: "Criterion 2" }),
  ).not.toBeInTheDocument();
  expect(
    screen.getByText(
      "1 criteria named a stat this source cannot supply and were removed.",
    ),
  ).toBeInTheDocument();
  await user.click(screen.getByRole("radio", { name: /Set bonuses/ }));
  expect(stats()).toEqual(["Attack", "HP"]);
});

it("shows one card per structural combination with the set of each pair, never 'A x4'", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const first = within(cards()[0]);
  // Force, Chakra, Agility and Power, each with its set and its two slots.
  const items = first
    .getAllByRole("listitem")
    .filter((li) => li.classList.contains("pair-set"));
  expect(items.map((li) => li.textContent)).toEqual([
    "ForceIzanamiHeadband + Necklace",
    "ChakraRadiancePendant + Amulet",
    "AgilityIzanamiBangle + Bracelet",
    "PowerGurenGloves + Ring",
  ]);
  expect(first.queryByText(/×\d/)).not.toBeInTheDocument();
  expect(first.queryByText("Full Set")).not.toBeInTheDocument();
  expect(first.getByTestId("combination-counts")).toHaveTextContent(
    "3 stage profiles · 9 concrete variants",
  );
  expect(profileRows(cards()[0])).toHaveLength(0);
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "2 Structural Combinations",
  );
  expect(screen.getByTestId("page-counts")).toHaveTextContent(
    "On this page: 6 stage profiles · 18 concrete variants",
  );
});

it.each([
  ["ALL", "SET_BONUSES"],
  ["ANY", "SET_BONUSES"],
  ["ALL", "TOTAL_ACCESSORY"],
  ["ANY", "TOTAL_ACCESSORY"],
] as const)(
  "shows only Profile 1 query criteria for %s / %s without extra requests",
  async (mode, source) => {
    const user = userEvent.setup();
    const totalSource = source === "TOTAL_ACCESSORY";
    const secondStat = totalSource ? "stat:force" : "stat:hp";
    const secondLabel = totalSource ? "Force" : "HP";
    const secondUnit = totalSource ? "" : "%";
    const firstAttack = totalSource ? "+655%" : "+55%";
    const secondTotal = mode === "ANY" ? 35 : 20;
    generate = async (request) => {
      expect(request.query).toMatchObject({ match_mode: mode, source });
      expect(request.query.criteria.map((c) => c.stat_id)).toEqual([
        "stat:attack",
        secondStat,
      ]);
      const criteria = request.query.criteria.map((c, i) => ({
        ...resultOf(101).criteria[0],
        stat_id: c.stat_id,
        stat_label: i === 0 ? "Attack" : secondLabel,
        kind_id: i === 1 && totalSource ? FLAT : PERCENT,
        kind_label: i === 1 && totalSource ? "Flat" : "Percentage points",
        comparator: c.comparator,
        comparator_symbol: i === 0 ? ">=" : "<=",
        required: c.value,
        required_text: `${c.value}${i === 0 ? "%" : secondUnit}`,
        calculated: i === 0 ? (totalSource ? 655 : 55) : secondTotal,
        calculated_text: i === 0 ? firstAttack : `+${secondTotal}${secondUnit}`,
        matched: i === 0 || mode === "ALL",
      }));
      const profiles = [
        profileOf(1, 9, { count: 3 }, "BASE", {
          representative: { ...resultOf(109), criteria },
        }),
        profileOf(1, 2, { count: 3 }, "R1", {
          representative: {
            ...resultOf(102),
            criteria: criteria.map((c) => ({
              ...c,
              calculated: 999,
              calculated_text: "+999",
            })),
          },
        }),
      ];
      return pageOf([
        combinationOf(1, profiles),
        combinationOf(
          2,
          profiles.map((p, i) => ({
            ...p,
            id: `profile-2-${i + 1}`,
            key: keyOf(2, i + 1),
          })),
        ),
      ]);
    };
    await openGenerator(user);
    await user.selectOptions(screen.getByLabelText("Match"), mode);
    if (totalSource)
      await user.click(
        screen.getByRole("radio", { name: "Total accessory contribution" }),
      );
    await user.click(screen.getByRole("button", { name: "Add criterion" }));
    await user.selectOptions(screen.getByLabelText("Stat 2"), secondStat);
    await user.selectOptions(screen.getByLabelText("Comparator 2"), "LTE");
    await user.type(screen.getByLabelText("Value 2"), "25");
    const before = vi.mocked(invoke).mock.calls.length;
    await generateWith(user);
    await waitFor(() => expect(cards()).toHaveLength(2));
    for (const card of cards()) {
      const summary = within(card).getByRole("group", {
        name: "Criteria · Profile 1",
      });
      const rows = within(summary).getAllByRole("listitem");
      expect(rows).toHaveLength(2);
      expect(rows[0]).toHaveTextContent(`Attack${firstAttack}>= 50%`);
      expect(rows[0]).toHaveClass("matched");
      expect(rows[1]).toHaveTextContent(
        `${secondLabel}+${secondTotal}${secondUnit}<= 25${secondUnit}`,
      );
      expect(rows[1]).toHaveClass(mode === "ANY" ? "unmatched" : "matched");
      expect(summary).not.toHaveTextContent("999");
      expect(summary).not.toHaveTextContent(
        /best|optimal|recommended|combination stats/i,
      );
      expect(profileRows(card)).toHaveLength(0);
    }
    expect(vi.mocked(invoke).mock.calls).toHaveLength(before + 1);
    expect(variantRequests()).toHaveLength(0);

    // Editing the form does not relabel/recompute totals from the frozen search.
    await user.click(
      screen.getByRole("radio", {
        name: totalSource ? "Set bonuses" : "Total accessory contribution",
      }),
    );
    expect(
      within(cards()[0]).getByTestId("first-profile-criteria"),
    ).toHaveTextContent(
      `${secondLabel}+${secondTotal}${secondUnit}<= 25${secondUnit}`,
    );
    const row = await selectProfile(user, 0, 0);
    expect(
      within(cards()[0]).queryByTestId("first-profile-criteria"),
    ).not.toBeInTheDocument();
    expect(row.getByText(firstAttack)).toBeInTheDocument();
    await selectProfile(user, 0, 1);
    await user.click(
      within(cards()[0]).getByRole("button", { name: "Hide stage profiles" }),
    );
    expect(
      within(cards()[0]).getByTestId("first-profile-criteria"),
    ).toHaveTextContent(firstAttack);
    expect(
      within(cards()[0]).getByTestId("first-profile-criteria"),
    ).not.toHaveTextContent("999");
    expect(variantRequests()).toHaveLength(0);
    expect(searchRequests()).toHaveLength(1);
  },
);

it("keeps a missing query total as No contribution in the first-profile summary", async () => {
  const user = userEvent.setup();
  const missing = {
    ...resultOf(101).criteria[0],
    stat_id: "stat:hp",
    stat_label: "HP",
    required: 25,
    required_text: "25%",
    calculated: null,
    calculated_text: null,
    matched: false,
    contributions: [],
  };
  generate = async () =>
    pageOf([
      combinationOf(1, [
        profileOf(1, 1, {}, "BASE", {
          representative: {
            ...resultOf(101),
            criteria: [resultOf(101).criteria[0], missing],
          },
        }),
      ]),
    ]);
  await openGenerator(user);
  await user.selectOptions(screen.getByLabelText("Match"), "ANY");
  await user.click(screen.getByRole("button", { name: "Add criterion" }));
  await user.selectOptions(screen.getByLabelText("Stat 2"), "stat:hp");
  await user.type(screen.getByLabelText("Value 2"), "25");
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(1));
  const summary = within(cards()[0]).getByTestId("first-profile-criteria");
  const rows = within(summary).getAllByRole("listitem");
  expect(rows).toHaveLength(2);
  expect(rows[1]).toHaveTextContent("HPNo contribution>= 25%");
  expect(rows[1]).toHaveClass("unmatched");
  expect(variantRequests()).toHaveLength(0);
});

it("marks a single-set combination whose Full Set bonus is active", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf([
      combinationOf(1, undefined, {
        sets: pairSets(["Izanami", "Izanami", "Izanami", "Izanami"]),
        single_set: true,
        has_full_set: true,
      }),
      combinationOf(2, [profileOf(2, 1, {}, "BASE", { full_set: null })], {
        sets: pairSets(["Radiance", "Radiance", "Radiance", "Radiance"]),
        single_set: true,
        has_full_set: false,
      }),
    ]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(within(cards()[0]).getByText("Full Set")).toBeInTheDocument();
  expect(within(cards()[1]).queryByText("Full Set")).not.toBeInTheDocument();
  // The four families stay visible even when all four sets are the same.
  expect(within(cards()[0]).getAllByText("Izanami")).toHaveLength(4);
  // A profile of a single set without a Full Set bonus says so; one with it shows the stage.
  await user.click(
    within(cards()[0]).getByRole("button", { name: "Show stage profiles" }),
  );
  expect(
    within(profileRows(cards()[0])[0]).getByText("Full Set · Izanami · BASE"),
  ).toBeInTheDocument();
  await user.click(
    within(cards()[1]).getByRole("button", { name: "Show stage profiles" }),
  );
  expect(
    within(profileRows(cards()[1])[0]).getByText(
      "No Full Set bonus is active.",
    ),
  ).toBeInTheDocument();
});

it("preserves the effective bonuses, totals, contributions and counts while showing one profile", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const base = await selectProfile(user, 0, 0);
  expect(profileRows(cards()[0])).toHaveLength(1);
  for (const family of ["Force", "Chakra", "Agility", "Power"])
    expect(base.getByText(`${family} · Izanami · BASE`)).toBeInTheDocument();
  expect(base.getByText("Full Set · Izanami · BASE")).toBeInTheDocument();
  expect(base.getByText("+55%")).toBeInTheDocument();
  expect(base.getByText(">= 50%")).toBeInTheDocument();
  await user.click(base.getByText("1 contributions"));
  expect(base.getByText(/Izanami Force pair/)).toBeVisible();
  expect(base.getByTestId("profile-variants")).toHaveTextContent(
    "3 concrete variants",
  );
  const r1 = await selectProfile(user, 0, 1);
  for (const family of ["Force", "Chakra", "Agility", "Power"])
    expect(r1.getByText(`${family} · Izanami · R1`)).toBeInTheDocument();
  expect(r1.getByTestId("profile-variants")).toHaveTextContent(
    "5 concrete variants",
  );
  const single = await selectProfile(user, 0, 2);
  expect(single.getByTestId("profile-variants")).toHaveTextContent(
    "1 concrete variant",
  );
  expect(variantRequests()).toHaveLength(0);
});

it("compacts only open combinations, pages profiles in Rust order and keeps each combination's selection", async () => {
  const user = userEvent.setup();
  const profiles = ["R2", "BASE", "UNSPECIFIED", "R1", "BASE"].map((stage, i) =>
    profileOf(1, i + 1, { count: 2 }, stage, {
      representative: {
        ...resultOf(code(1, i + 1), stage),
        criteria: [
          {
            ...resultOf(code(1, i + 1), stage).criteria[0],
            calculated_text: `Total ${i + 1}`,
          },
        ],
      },
    }),
  );
  generate = async () =>
    pageOf([
      combinationOf(1, profiles, {
        sets: pairSets(["Izanami", "Izanami", "Izanami", "Izanami"]),
        single_set: true,
        has_full_set: true,
      }),
      combinationOf(2),
    ]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const first = cards()[0];
  expect(first.querySelectorAll(".pair-set")).toHaveLength(4);
  expect(
    within(first).queryByTestId("compact-structure"),
  ).not.toBeInTheDocument();
  await selectProfile(user, 0, 0);
  expect(first.querySelector(".pair-sets")).not.toBeInTheDocument();
  expect(within(first).getByTestId("compact-structure")).toHaveTextContent(
    "Izanami ×4 pairs",
  );
  expect(
    within(first).getByText("Full Set", { exact: true }),
  ).toBeInTheDocument();
  expect(profileNavs(first)).toHaveLength(2);
  for (const nav of profileNavs(first))
    expect(
      within(nav).getByRole("button", { name: "Previous profile" }),
    ).toBeDisabled();
  for (let n = 1; n <= 5; n++) {
    if (n > 1)
      await user.click(
        within(profileNavs(first)[n % 2]).getByRole("button", {
          name: "Next profile",
        }),
      );
    expect(profileRows(first)).toHaveLength(1);
    const row = within(profileRows(first)[0]);
    expect(
      row.getByRole("heading", { name: `Stage profile ${n}` }),
    ).toBeInTheDocument();
    expect(row.getByText(`Total ${n}`)).toBeInTheDocument();
    for (const nav of profileNavs(first))
      expect(within(nav).getByText(`Profile ${n} of 5`)).toBeInTheDocument();
  }
  for (const nav of profileNavs(first))
    expect(
      within(nav).getByRole("button", { name: "Next profile" }),
    ).toBeDisabled();
  await user.click(
    within(profileNavs(first)[1]).getByRole("button", {
      name: "Previous profile",
    }),
  );
  expect(
    within(profileRows(first)[0]).getByText("Total 4"),
  ).toBeInTheDocument();
  await selectProfile(user, 1, 0);
  expect(profileRows(cards()[1])[0]).toHaveAttribute(
    "aria-label",
    "Stage profile 1",
  );
  expect(within(cards()[1]).getByTestId("compact-structure")).toHaveTextContent(
    "Izanami ×2 pairs (Force, Agility) · Radiance ×1 pair (Chakra) · Guren ×1 pair (Power)",
  );
  expect(profileRows(first)[0]).toHaveAttribute(
    "aria-label",
    "Stage profile 4",
  );
  await user.click(
    within(first).getByRole("button", { name: "Hide stage profiles" }),
  );
  expect(profileRows(first)).toHaveLength(0);
  expect(first.querySelectorAll(".pair-set")).toHaveLength(4);
  expect(
    within(first).queryByTestId("compact-structure"),
  ).not.toBeInTheDocument();
  await user.click(
    within(first).getByRole("button", { name: "Show stage profiles" }),
  );
  expect(profileRows(first)[0]).toHaveAttribute(
    "aria-label",
    "Stage profile 4",
  );
  expect(variantRequests()).toHaveLength(0);
  expect(searchRequests()).toHaveLength(1);
});

it("says 'at least' when a scan reached its limit and warns that the order is partial", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf(
      [
        combinationOf(1, [profileOf(1, 1, { count: 1 })]),
        combinationOf(2, [profileOf(2, 1, { count: 30000, complete: false })], {
          complete: false,
          variant_count: 30000,
        }),
      ],
      { order_complete: false },
    );
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(
    within(cards()[0]).getByTestId("combination-counts"),
  ).toHaveTextContent("1 stage profile · 1 concrete variant");
  expect(
    within(cards()[1]).getByTestId("combination-counts"),
  ).toHaveTextContent(
    "At least 1 stage profiles · at least 30,000 concrete variants",
  );
  // A separate, explicit warning; the total is that of the partial ranking, not of the space.
  const note = screen.getByTestId("order-partial");
  expect(note).toHaveTextContent("reached its work limit");
  expect(note).toHaveTextContent("Structural Combinations may be missing");
  expect(note).toHaveTextContent("not final");
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "2 Structural Combinations found before the work limit",
  );
  expect(screen.queryByText("Search incomplete")).not.toBeInTheDocument();
  expect(
    screen.queryByText("The whole pool was searched."),
  ).not.toBeInTheDocument();
  expect(screen.getByTestId("combinations-range")).toHaveTextContent(
    "Showing 1–2 of 2",
  );
  for (const nav of combinationNavs())
    expect(within(nav).getByText("Page 1 of 1")).toBeInTheDocument();
});

it("does not warn about the order when Rust ordered everything and says when nothing satisfies the criteria", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(screen.queryByTestId("order-partial")).not.toBeInTheDocument();
  generate = async () => pageOf([]);
  await user.click(
    screen.getByRole("button", { name: "Generate combinations" }),
  );
  expect(
    await screen.findByText(
      "No combination of the pool satisfies these criteria.",
    ),
  ).toBeInTheDocument();
  expect(cards()).toHaveLength(0);
});

it("explains why no loadout exists when a pair cannot be activated", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf([], { stats: stats({ empty_pairs: ["Chakra"] }) });
  await openGenerator(user);
  await generateWith(user);
  expect(
    await screen.findByText(
      "The pool cannot activate the Chakra pair: no complete loadout of active pairs can be formed.",
    ),
  ).toBeInTheDocument();
});

const combinationNavs = () =>
  screen.getAllByRole("navigation", { name: "Structural combinations pages" });

it("pages 42 structures ten at a time, keeps the backend order and reuses visited pages", async () => {
  const user = userEvent.setup();
  generate = async (request) => {
    const page = await serve(42)(request);
    for (const combination of page.combinations)
      combination.sets[0].set_name = `Force set ${combination.id}`;
    return page;
  };
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(10));
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "42 Structural Combinations",
  );
  expect(screen.getByTestId("combinations-range")).toHaveTextContent(
    "Showing 1–10 of 42",
  );
  expect(screen.getByTestId("page-counts")).toHaveTextContent(
    "On this page: 30 stage profiles · 90 concrete variants",
  );
  expect(combinationNavs()).toHaveLength(2);
  for (const nav of combinationNavs()) {
    expect(within(nav).getByText("Page 1 of 5")).toBeInTheDocument();
    expect(
      within(nav).getByRole("button", { name: "Previous" }),
    ).toBeDisabled();
  }
  expect(
    screen.queryByRole("button", { name: "Load more" }),
  ).not.toBeInTheDocument();
  const seen = cards().map(
    (c) => within(c).getByText(/^Force set /).textContent,
  );
  for (let page = 2; page <= 5; page++) {
    await user.click(
      within(combinationNavs()[page % 2]).getByRole("button", { name: "Next" }),
    );
    await waitFor(() =>
      expect(screen.getByTestId("combinations-range")).toHaveTextContent(
        `Showing ${(page - 1) * 10 + 1}–${Math.min(page * 10, 42)} of 42`,
      ),
    );
    expect(cards()).toHaveLength(page === 5 ? 2 : 10);
    seen.push(
      ...cards().map((c) => within(c).getByText(/^Force set /).textContent),
    );
    expect(screen.getByTestId("result-counts")).toHaveTextContent(
      "42 Structural Combinations",
    );
    for (const nav of combinationNavs())
      expect(within(nav).getByText(`Page ${page} of 5`)).toBeInTheDocument();
  }
  expect(seen).toEqual(
    Array.from({ length: 42 }, (_, i) => `Force set combination-${i + 1}`),
  );
  expect(screen.getByTestId("page-counts")).toHaveTextContent(
    "On this page: 6 stage profiles · 18 concrete variants",
  );
  for (const nav of combinationNavs())
    expect(within(nav).getByRole("button", { name: "Next" })).toBeDisabled();
  const requests = searchRequests().length;
  for (let page = 4; page >= 1; page--) {
    await user.click(
      within(combinationNavs()[0]).getByRole("button", { name: "Previous" }),
    );
    expect(within(cards()[0]).getByText(/^Force set /)).toHaveTextContent(
      `Force set combination-${(page - 1) * 10 + 1}`,
    );
  }
  await user.click(
    within(combinationNavs()[1]).getByRole("button", { name: "Next" }),
  );
  expect(cards()[0]).toHaveAttribute("aria-label", "Combination 11");
  expect(searchRequests()).toHaveLength(requests);
  expect(lastRequest().limit).toBe(10);
});

it("keeps the ranking total and its page count apart from the completeness of the ranking", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf(
      [
        combinationOf(1, [profileOf(1, 1, { count: 2, complete: false })], {
          complete: false,
        }),
      ],
      { total_combinations: 42, page_count: 5 },
    );
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(1));
  expect(
    screen.getByTestId("result-counts").querySelector("strong"),
  ).toHaveTextContent(/^42 Structural Combinations$/);
  expect(screen.getByTestId("page-counts")).toHaveTextContent(
    "On this page: at least 1 stage profiles · at least 2 concrete variants",
  );
  expect(screen.queryByTestId("order-partial")).not.toBeInTheDocument();
  generate = async () =>
    pageOf([combinationOf(1)], {
      total_combinations: 42,
      page_count: 5,
      order_complete: false,
    });
  await user.click(
    screen.getByRole("button", { name: "Generate combinations" }),
  );
  await waitFor(() =>
    expect(
      screen.getByTestId("result-counts").querySelector("strong"),
    ).toHaveTextContent(
      /^42 Structural Combinations found before the work limit$/,
    ),
  );
  // Still five exact pages of the ranking actually obtained.
  for (const nav of combinationNavs())
    expect(within(nav).getByText("Page 1 of 5")).toBeInTheDocument();
  expect(screen.getByTestId("page-counts")).toHaveTextContent(
    "On this page: 3 stage profiles · 9 concrete variants",
  );
  expect(screen.getByTestId("order-partial")).toBeInTheDocument();
});

it("keeps the current page on a failure and retries the requested page", async () => {
  const user = userEvent.setup();
  let fail = true;
  generate = async (request) => {
    if (fail && request.page === 2) {
      fail = false;
      throw { code: "INVALID_CURSOR", message: "moved" };
    }
    return serve(12)(request);
  };
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(10));
  await user.click(
    within(combinationNavs()[0]).getByRole("button", { name: "Next" }),
  );
  expect(
    await screen.findByText("The search can no longer be continued: moved"),
  ).toBeInTheDocument();
  expect(cards()[0]).toHaveAttribute("aria-label", "Combination 1");
  await user.click(screen.getByRole("button", { name: "Retry" }));
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(cards()[0]).toHaveAttribute("aria-label", "Combination 11");
  expect(lastRequest()).toMatchObject({ page: 2 });
});

it("auto-opens only confirmed single variants and can hide and show them without IPC", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf([
      combinationOf(1, [
        profileOf(1, 1, { count: 1 }),
        profileOf(1, 2, { count: 2 }),
        profileOf(1, 3, { count: 1, complete: false }),
      ]),
    ]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(1));
  await user.click(
    within(cards()[0]).getByRole("button", { name: "Show stage profiles" }),
  );
  const single = within(profileRows(cards()[0])[0]);
  expect(variantRows(single)).toHaveLength(1);
  expect(single.getByRole("button", { name: "Hide variant" })).toHaveAttribute(
    "aria-expanded",
    "true",
  );
  await user.click(single.getByRole("button", { name: "Hide variant" }));
  expect(variantRows(single)).toHaveLength(0);
  await user.click(single.getByRole("button", { name: "Show variant" }));
  expect(variantRows(single)).toHaveLength(1);
  expect(single.getByTestId("variants-range")).toHaveTextContent(
    "Showing 1–1 of 1",
  );
  const before = vi.mocked(invoke).mock.calls.length;
  await user.hover(
    single.getByRole("button", { name: /Variant 1: Izanami Izanami Headband/ }),
  );
  expect(
    await screen.findByRole("region", {
      name: /Variant 1: Izanami Izanami Headband/,
    }),
  ).toBeInTheDocument();
  expect(vi.mocked(invoke).mock.calls.length).toBe(before);
  expect(variantRequests()).toHaveLength(0);
  const multi = await selectProfile(user, 0, 1);
  expect(variantRows(multi)).toHaveLength(0);
  expect(
    multi.getByRole("button", { name: "Show concrete variants" }),
  ).toHaveAttribute("aria-expanded", "false");
  const incomplete = await selectProfile(user, 0, 2);
  expect(variantRows(incomplete)).toHaveLength(0);
  await selectProfile(user, 0, 0);
  expect(variantRows(within(profileRows(cards()[0])[0]))).toHaveLength(1);
  expect(variantRequests()).toHaveLength(0);
});

it("uses labelled radio cards with descriptions and keyboard navigation in independent groups", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  const settings = screen.getByRole("region", { name: "Search settings" });
  const source = within(settings).getByRole("group", {
    name: "Contribution source",
  });
  const relevance = within(settings).getByRole("group", { name: "Relevance" });
  const total = within(source).getByRole("radio", {
    name: "Total accessory contribution",
  });
  expect(total).toHaveAccessibleDescription(
    "Piece stats + active Pair bonuses + active Full Set bonus.",
  );
  await user.click(
    within(source).getByText(
      "Piece stats + active Pair bonuses + active Full Set bonus.",
    ),
  );
  expect(total).toBeChecked();
  expect(
    within(relevance).getByRole("radio", { name: "Any valid combination" }),
  ).toBeChecked();
  total.focus();
  await user.keyboard("{ArrowLeft}");
  expect(
    within(source).getByRole("radio", { name: "Set bonuses" }),
  ).toBeChecked();
  await user.click(
    within(relevance).getByText(
      "Each distinct set used must contribute favorably to at least one requested criterion.",
    ),
  );
  expect(
    within(relevance).getByRole("radio", { name: "Every set contributes" }),
  ).toBeChecked();
});

it("shows one variant in canonical order, crosses backend windows and reuses them in both directions", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(13);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 1, 1);
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  expect(variantRequests()).toEqual([
    {
      query: expect.objectContaining({
        source: "SET_BONUSES",
        relevance: "ANY_VALID",
      }),
      sort: [],
      profile: keyOf(2, 2),
      page: 1,
      limit: 6,
      pool: { type: "ALL" },
    },
  ]);
  expect(
    row.getAllByRole("navigation", { name: "Concrete variant navigation" }),
  ).toHaveLength(2);
  expect(
    within(pageNav(row)).getByRole("button", { name: "Previous variant" }),
  ).toBeDisabled();
  const stages = [];
  for (let n = 1; n <= 13; n++) {
    await goVariant(user, row, n);
    expect(variantRows(row)).toHaveLength(1);
    expect(row.getByTestId("variants-range")).toHaveTextContent(
      `Showing ${n}–${n} of 13`,
    );
    expect(
      within(pageNav(row)).getByText(`Variant ${n} of 13`),
    ).toBeInTheDocument();
    stages.push(
      within(variantRows(row)[0])
        .getAllByText(/^Izanami ·/)[0]
        .querySelector(".tag")!.textContent,
    );
  }
  expect(stages).toEqual(
    Array.from({ length: 13 }, (_, i) => STAGES[(i + 1) % 3]),
  );
  expect(
    within(pageNav(row)).getByRole("button", { name: "Next variant" }),
  ).toBeDisabled();
  expect(variantRequests().map((r) => r.page)).toEqual([1, 2, 3]);
  expect(variantRequests().every((r) => r.limit === 6)).toBe(true);
  await goVariant(user, row, 6);
  await goVariant(user, row, 7);
  await goVariant(user, row, 1);
  expect(variantRequests().map((r) => r.page)).toEqual([1, 2, 3]);
  await user.click(row.getByRole("button", { name: "Hide concrete variants" }));
  await user.click(row.getByRole("button", { name: "Show concrete variants" }));
  expect(variantRows(row)).toHaveLength(1);
  expect(variantRequests()).toHaveLength(3);
});

it("shows the visible variant as the Builder's four pair blocks with their Rust status", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(13);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  const first = within(variantRows(row)[0]);
  const blocks = first
    .getAllByRole("group")
    .filter((g) => g.classList.contains("pair-block"));
  expect(blocks.map((b) => within(b).getByRole("heading").textContent)).toEqual(
    ["Force", "Chakra", "Agility", "Power"],
  );
  for (const block of blocks) {
    expect(block).toHaveClass("active");
    expect(within(block).getAllByText(/^Izanami ·/)).toHaveLength(2);
  }
  expect(first.getByText("8-piece bonus")).toBeInTheDocument();
  expect(first.getAllByText(/^Active · Izanami/).length).toBe(5);
  expect(row.getByText(/A listing order, not a verdict/)).toBeInTheDocument();
});

it("remembers each profile's viewer and windows without mixing other combinations or requesting them again", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(13);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  let row = await openProfile(user, 0, 0);
  await goVariant(user, row, 7);
  const second = await selectProfile(user, 0, 1);
  expect(variantRows(second)).toHaveLength(0);
  row = await openProfile(user, 0, 1);
  await goVariant(user, row, 3);
  const other = await selectProfile(user, 1, 0);
  expect(variantRows(other)).toHaveLength(0);
  row = await selectProfile(user, 0, 0);
  expect(variantRows(row)[0]).toHaveAttribute("aria-label", "Variant 7");
  row = await selectProfile(user, 0, 1);
  expect(variantRows(row)[0]).toHaveAttribute("aria-label", "Variant 3");
  expect(variantRequests().map((r) => [r.profile, r.page])).toEqual([
    [keyOf(1, 1), 1],
    [keyOf(1, 1), 2],
    [keyOf(1, 2), 1],
  ]);
});

it("replaces profiles and variants without scrolling or moving focus to their pagers", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(13);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await selectProfile(user, 0, 0);
  const scrollTo = vi.spyOn(window, "scrollTo");
  const watchPagers = (pagers: HTMLElement[]) =>
    pagers.map((pager) => {
      const scroll = vi.fn();
      pager.scrollIntoView = scroll;
      return { scroll, focus: vi.spyOn(pager, "focus") };
    });
  const profilePagers = profileNavs(cards()[0]);
  const profileSpies = watchPagers(profilePagers);
  const nextProfile = within(profilePagers[1]).getByRole("button", {
    name: "Next profile",
  });
  try {
    await user.click(nextProfile);
    expect(profileRows(cards()[0])).toHaveLength(1);
    expect(profileRows(cards()[0])[0]).toHaveAttribute(
      "aria-label",
      "Stage profile 2",
    );
    expect(nextProfile).toHaveFocus();
    const previousProfile = within(profilePagers[1]).getByRole("button", {
      name: "Previous profile",
    });
    previousProfile.focus();
    await user.keyboard("{Enter}");
    expect(profileRows(cards()[0])[0]).toHaveAttribute(
      "aria-label",
      "Stage profile 1",
    );
    expect(previousProfile).toHaveFocus();

    const row = await openProfile(user, 0, 1);
    await waitFor(() => expect(variantRows(row)).toHaveLength(1));
    const variantPagers = row.getAllByRole("navigation", {
      name: "Concrete variant navigation",
    });
    const variantSpies = watchPagers(variantPagers);
    try {
      const nextVariant = within(variantPagers[1]).getByRole("button", {
        name: "Next variant",
      });
      await user.click(nextVariant);
      expect(variantRows(row)).toHaveLength(1);
      expect(variantRows(row)[0]).toHaveAttribute("aria-label", "Variant 2");
      expect(nextVariant).toHaveFocus();
      const previousVariant = within(variantPagers[1]).getByRole("button", {
        name: "Previous variant",
      });
      previousVariant.focus();
      await user.keyboard("{Enter}");
      expect(variantRows(row)).toHaveLength(1);
      expect(variantRows(row)[0]).toHaveAttribute("aria-label", "Variant 1");
      expect(previousVariant).toHaveFocus();
      for (const spy of [...profileSpies, ...variantSpies]) {
        expect(spy.scroll).not.toHaveBeenCalled();
        expect(spy.focus).not.toHaveBeenCalled();
      }
      expect(scrollTo).not.toHaveBeenCalled();
    } finally {
      variantSpies.forEach((spy) => spy.focus.mockRestore());
    }
  } finally {
    profileSpies.forEach((spy) => spy.focus.mockRestore());
    scrollTo.mockRestore();
  }
});

it("previews a piece of a variant with Rust's resolution of that exact loadout", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  const before = vi.mocked(invoke).mock.calls.length;
  await user.hover(
    screen.getAllByRole("button", {
      name: "Variant 1: Izanami Izanami Headband — contextual preview",
    })[0],
  );
  const panel = await screen.findByRole("region", {
    name: "Variant 1: Izanami Izanami Headband — contextual preview",
  });
  const preview = within(panel);
  expect(preview.getByText("Izanami Headband")).toBeInTheDocument();
  expect(preview.getByText("+69500")).toBeInTheDocument();
  const pair = preview.getByRole("region", { name: "Force pair" });
  expect(pair).toHaveClass("state-active");
  expect(within(pair).getByText("ACTIVE")).toBeInTheDocument();
  expect(preview.getByRole("region", { name: "Izanami full set" })).toHaveClass(
    "state-active",
  );
  // Previewing asks Rust for nothing: it came with the variant.
  expect(vi.mocked(invoke).mock.calls.length).toBe(before);
});

it("Compare captures exactly the visible concrete Accessory variant after paging", async () => {
  const original = vi.mocked(invoke).getMockImplementation()!;
  vi.mocked(invoke).mockImplementation(async (c, args, o) => {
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
    return original(c, args, o);
  });
  const user = userEvent.setup();
  listVariants = serveVariants(4050);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 1, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  await goVariant(user, row, 9);
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent("Showing 9–9"),
  );
  await user.click(row.getByRole("button", { name: "Add to Compare" }));
  await screen.findByRole("heading", { name: "Compare" });
  expect(
    (calls("capture_comparison")[0][1] as { source: { recipe: unknown } })
      .source.recipe,
  ).toEqual({
    type: "ACCESSORY_BUILD",
    loadout: loadoutOf(10000 * 2 + 100 * 1 + 9),
  });
  expect(calls("create_saved_accessory_loadout")).toHaveLength(0);
});
it("opens the chosen variant in the Accessory Builder as a copy and keeps the generator when coming back", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(4050);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 1, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  await goVariant(user, row, 9);
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent("Showing 9–9"),
  );
  await user.click(
    row.getByRole("button", { name: "Open variant 9 in Accessory Builder" }),
  );
  await screen.findByRole("heading", { name: "Accessory Builder" });
  await waitFor(() =>
    expect(calls("evaluate_accessory_build")).not.toHaveLength(0),
  );
  expect(
    (
      calls("evaluate_accessory_build").at(-1)![1] as {
        loadout: AccessoryLoadout;
      }
    ).loadout,
  ).toEqual(loadoutOf(10000 * 2 + 100 * 1 + 9));
  await user.click(screen.getByRole("button", { name: "Accessory Generator" }));
  await screen.findByTestId("pool-scope");
  expect(cards()).toHaveLength(2);
  expect(screen.getByLabelText("Value 1")).toHaveValue(50);
  const back = within(profileRows(cards()[1])[0]);
  await waitFor(() =>
    expect(back.getByTestId("variants-range")).toHaveTextContent(
      "Showing 9–9 of 4,050",
    ),
  );
  expect(searchRequests()).toHaveLength(1);
});

it("asks before replacing a different loadout of the Accessory Builder", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  await user.click(
    row.getByRole("button", { name: "Open variant 1 in Accessory Builder" }),
  );
  await screen.findByRole("heading", { name: "Accessory Builder" });
  await user.click(screen.getByRole("button", { name: "Accessory Generator" }));
  await screen.findByTestId("pool-scope");
  const again = () => within(profileRows(cards()[0])[0]);
  await waitFor(() => expect(variantRows(again())).toHaveLength(1));
  await goVariant(user, again(), 2);
  await user.click(
    again().getByRole("button", {
      name: "Open variant 2 in Accessory Builder",
    }),
  );
  const dialog = await screen.findByRole("alertdialog", {
    name: "Replace the Accessory Builder loadout?",
  });
  await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
  expect(
    screen.queryByRole("heading", { name: "Accessory Builder" }),
  ).not.toBeInTheDocument();
  await user.click(
    again().getByRole("button", {
      name: "Open variant 2 in Accessory Builder",
    }),
  );
  await user.click(
    within(
      await screen.findByRole("alertdialog", {
        name: "Replace the Accessory Builder loadout?",
      }),
    ).getByRole("button", { name: "Replace and open" }),
  );
  await screen.findByRole("heading", { name: "Accessory Builder" });
});

it("saves a variant as an Accessory Loadout through the existing command", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  await goVariant(user, row, 3);
  await user.click(
    row.getByRole("button", { name: "Save variant 3 as Accessory Loadout" }),
  );
  const dialog = await screen.findByRole("dialog", {
    name: "Save current loadout",
  });
  await user.type(within(dialog).getByLabelText("Name"), "  Control 120  ");
  await user.click(within(dialog).getByRole("button", { name: "Save" }));
  expect(
    await row.findByText("Saved “Control 120” to Saved Loadouts."),
  ).toBeInTheDocument();
  expect(calls("create_saved_accessory_loadout")).toEqual([
    [
      "create_saved_accessory_loadout",
      { name: "Control 120", loadout: loadoutOf(10000 + 100 + 3) },
    ],
  ]);
  expect(calls("evaluate_accessory_build")).toHaveLength(0);
});

it("keeps the dialog and shows the error when a Saved Loadout is refused", async () => {
  const user = userEvent.setup();
  const invokeMock = vi.mocked(invoke);
  const original = invokeMock.getMockImplementation()!;
  invokeMock.mockImplementation(async (command, args) => {
    if (command === "create_saved_accessory_loadout")
      throw { code: "INVALID_NAME", message: "too long" };
    return original(command, args);
  });
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  await user.click(
    row.getByRole("button", { name: "Save variant 1 as Accessory Loadout" }),
  );
  const dialog = await screen.findByRole("dialog", {
    name: "Save current loadout",
  });
  await user.type(within(dialog).getByLabelText("Name"), "x");
  await user.click(within(dialog).getByRole("button", { name: "Save" }));
  expect(await within(dialog).findByRole("alert")).toHaveTextContent(
    "too long",
  );
});

it("reports a failed variants request and retries the same page", async () => {
  const user = userEvent.setup();
  let fail = true;
  listVariants = async (request) => {
    if (fail && request.page === 2) {
      fail = false;
      throw { code: "INVALID_PROFILE", message: "stale" };
    }
    return serveVariants(40)(request);
  };
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(1));
  await goVariant(user, row, 6);
  await user.click(
    within(pageNav(row)).getByRole("button", { name: "Next variant" }),
  );
  expect(
    await row.findByText(/Invalid stage profile: stale/),
  ).toBeInTheDocument();
  await user.click(row.getByRole("button", { name: "Retry" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent(
      "Showing 7–7 of 40",
    ),
  );
});

it("keeps the generator reachable beside the Equipment Generator in the navigation", async () => {
  const user = userEvent.setup();
  render(<App />);
  const nav = screen.getByRole("button", { name: "Accessory Generator" });
  expect(nav).toBeInTheDocument();
  expect(
    screen.getByRole("button", { name: "Equipment Generator" }),
  ).toBeInTheDocument();
  await user.click(nav);
  expect(
    await screen.findByRole("heading", { name: "Accessory Generator" }),
  ).toBeVisible();
  expect(nav).toHaveAttribute("aria-current", "page");
});

// -- Search sessions (M9.2) -----------------------------------------------------------------------

it("knows the page count from the first answer and pages from one ranking without searching again", async () => {
  const user = userEvent.setup();
  generate = serve(37);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(10));
  // 37 combinations, 10 to a page: four pages from the first answer, never "at least".
  for (const nav of combinationNavs())
    expect(within(nav).getByText("Page 1 of 4")).toBeInTheDocument();
  expect(screen.queryByText(/of at least/i)).not.toBeInTheDocument();
  expect(screen.getByText("The whole pool was searched.")).toBeInTheDocument();
  expect(calls("start_accessory_search")).toHaveLength(1);
  expect(calls("get_accessory_search_page")).toHaveLength(0);
  await user.click(
    within(combinationNavs()[0]).getByRole("button", { name: "Next" }),
  );
  await waitFor(() =>
    expect(cards()[0]).toHaveAttribute("aria-label", "Combination 11"),
  );
  // The request names the session Rust opened, the same query and the page; no cursor.
  expect(lastRequest()).toEqual({
    query: expect.objectContaining({ source: "SET_BONUSES" }),
    sort: [],
    session: "session-1",
    page: 2,
    limit: 10,
    pool: { type: "ALL" },
  });
  expect(calls("start_accessory_search")).toHaveLength(1);
});

it("keeps the visible page still while the next one loads and calls it loading details, not searching", async () => {
  const user = userEvent.setup();
  let release: () => void = () => {};
  const serving = serve(37);
  generate = (request) =>
    request.page === 2
      ? new Promise((resolve) => {
          release = () => resolve(serving(request));
        })
      : serving(request);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(10));
  await user.click(
    within(combinationNavs()[0]).getByRole("button", { name: "Next" }),
  );
  expect(
    await screen.findByText("Loading combination details…"),
  ).toBeInTheDocument();
  expect(screen.queryByText("Searching…")).not.toBeInTheDocument();
  expect(cards()[0]).toHaveAttribute("aria-label", "Combination 1");
  for (const nav of combinationNavs()) {
    expect(within(nav).getByText("Page 1 of 4")).toBeInTheDocument();
    expect(within(nav).getByRole("button", { name: "Next" })).toBeDisabled();
  }
  release();
  await waitFor(() =>
    expect(cards()[0]).toHaveAttribute("aria-label", "Combination 11"),
  );
  expect(
    screen.queryByText("Loading combination details…"),
  ).not.toBeInTheDocument();
});

it("keeps the answer of a search that finishes while another view is open, without searching again", async () => {
  const user = userEvent.setup();
  let release: () => void = () => {};
  const serving = serve(37);
  generate = (request) =>
    request.page === 1 && !request.session
      ? new Promise((resolve) => {
          release = () => resolve(serving(request));
        })
      : serving(request);
  await openGenerator(user);
  await generateWith(user);
  expect(await screen.findByText("Searching…")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Accessory Builder" }));
  await screen.findByRole("heading", { name: "Accessory Builder" });
  release();
  await new Promise((resolve) => setTimeout(resolve, 20));
  await user.click(screen.getByRole("button", { name: "Accessory Generator" }));
  await screen.findByTestId("pool-scope");
  await waitFor(() => expect(cards()).toHaveLength(10));
  expect(screen.queryByText("Searching…")).not.toBeInTheDocument();
  expect(calls("start_accessory_search")).toHaveLength(1);
  expect(calls("get_accessory_search_page")).toHaveLength(0);
  // The session keeps working after the round trip.
  await user.click(
    within(combinationNavs()[0]).getByRole("button", { name: "Next" }),
  );
  await waitFor(() =>
    expect(cards()[0]).toHaveAttribute("aria-label", "Combination 11"),
  );
  expect(calls("start_accessory_search")).toHaveLength(1);
  // Leaving and coming back keeps the page too, without a request.
  const before = searchRequests().length;
  await user.click(screen.getByRole("button", { name: "Accessory Builder" }));
  await screen.findByRole("heading", { name: "Accessory Builder" });
  await user.click(screen.getByRole("button", { name: "Accessory Generator" }));
  await screen.findByTestId("pool-scope");
  expect(cards()[0]).toHaveAttribute("aria-label", "Combination 11");
  expect(searchRequests()).toHaveLength(before);
});

it("a new Generate replaces the search and a late answer of the old one is never published", async () => {
  const user = userEvent.setup();
  const releases: (() => void)[] = [];
  const serving = serve(37);
  let started = 0;
  generate = (request) => {
    if (!request.session && started++ === 0)
      return new Promise((resolve) => {
        releases.push(() => resolve(serving({ ...request, session: "old" })));
      });
    return serving({ ...request, session: request.session ?? "new" });
  };
  await openGenerator(user);
  await user.type(screen.getByLabelText("Value 1"), "50");
  const generateButton = screen.getByRole("button", {
    name: "Generate combinations",
  });
  await user.click(generateButton);
  expect(await screen.findByText("Searching…")).toBeInTheDocument();
  // Generate stays available: the latest search wins.
  expect(generateButton).toBeEnabled();
  await user.clear(screen.getByLabelText("Value 1"));
  await user.type(screen.getByLabelText("Value 1"), "60");
  await user.click(generateButton);
  await waitFor(() => expect(cards()).toHaveLength(10));
  releases.forEach((release) => release());
  await new Promise((resolve) => setTimeout(resolve, 20));
  await user.click(
    within(combinationNavs()[0]).getByRole("button", { name: "Next" }),
  );
  await waitFor(() =>
    expect(cards()[0]).toHaveAttribute("aria-label", "Combination 11"),
  );
  expect(lastRequest()).toMatchObject({ session: "new", page: 2 });
  expect(lastRequest().query.criteria[0].value).toBe(60);
});

it("keeps the pages already received unchanged when others arrive", async () => {
  const user = userEvent.setup();
  generate = serve(37);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(10));
  const pageOne = cards().map((c) => c.textContent);
  for (let page = 2; page <= 3; page++) {
    await user.click(
      within(combinationNavs()[0]).getByRole("button", { name: "Next" }),
    );
    await waitFor(() =>
      expect(cards()[0]).toHaveAttribute(
        "aria-label",
        `Combination ${(page - 1) * 10 + 1}`,
      ),
    );
  }
  for (let page = 3; page > 1; page--)
    await user.click(
      within(combinationNavs()[0]).getByRole("button", { name: "Previous" }),
    );
  expect(cards().map((c) => c.textContent)).toEqual(pageOne);
  expect(searchRequests()).toHaveLength(3);
});

it("does not say that nothing satisfies the criteria when the search stopped before confirming any combination", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf([], { order_complete: false, total_combinations: 0, page_count: 0 });
  await openGenerator(user);
  await generateWith(user);
  expect(
    await screen.findByText(
      "The search reached its work limit before it could confirm any combination. That does not mean that none exists.",
    ),
  ).toBeInTheDocument();
  expect(
    screen.queryByText("No combination of the pool satisfies these criteria."),
  ).not.toBeInTheDocument();
  expect(screen.queryByText(/whole pool/)).toBeNull();
  expect(screen.getByTestId("order-partial")).toBeInTheDocument();
  expect(cards()).toHaveLength(0);
});

it("never says the whole pool was searched when the ranking is partial, on any page", async () => {
  const user = userEvent.setup();
  const serving = serve(37);
  generate = async (request) => ({
    ...(await serving(request)),
    order_complete: false,
  });
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(10));
  expect(screen.queryByText("The whole pool was searched.")).toBeNull();
  expect(screen.getByTestId("order-partial")).toBeInTheDocument();
  await user.click(
    within(combinationNavs()[0]).getByRole("button", { name: "Next" }),
  );
  await waitFor(() =>
    expect(cards()[0]).toHaveAttribute("aria-label", "Combination 11"),
  );
  expect(screen.queryByText("The whole pool was searched.")).toBeNull();
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "37 Structural Combinations found before the work limit",
  );
});

// -- Order results (Sort Results) -----------------------------------------------------------------

const orderPanel = () => screen.getByRole("region", { name: "Order results" });
async function openOrder(user: ReturnType<typeof userEvent.setup>) {
  const heading = within(orderPanel()).getByRole("button", {
    name: /Order results/,
  });
  if (heading.getAttribute("aria-expanded") === "false")
    await user.click(heading);
  return within(orderPanel());
}

it("applies an order to the results on screen over the same query, source and frozen pool", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(calls("start_accessory_search")).toHaveLength(1);
  const order = await openOrder(user);
  await user.click(order.getByRole("button", { name: "Add sort" }));
  // The first stat on offer under the default source (Set bonuses).
  expect(
    (order.getByLabelText("Value to order by 1") as HTMLSelectElement).value,
  ).toBe("S:stat:attack");
  await user.selectOptions(order.getByLabelText("Direction 1"), "ASC");
  expect(calls("start_accessory_search")).toHaveLength(1);
  // Criteria and relevance edited after Generate are not applied by changing the order.
  await user.type(screen.getByLabelText("Value 1"), "9");
  await user.click(order.getByRole("button", { name: "Apply order" }));
  await waitFor(() => expect(calls("start_accessory_search")).toHaveLength(2));
  const request = lastRequest() as unknown as {
    query: { criteria: { value: number }[]; source: string };
    sort: unknown[];
    pool: unknown;
  };
  expect(request.query.criteria[0].value).toBe(50);
  expect(request.query.source).toBe("SET_BONUSES");
  expect(request.pool).toEqual({ type: "ALL" });
  expect(request.sort).toEqual([
    {
      target: { type: "STAT", stat_id: "stat:attack", kind: null },
      direction: "ASC",
    },
  ]);
  await waitFor(() =>
    expect(order.getByTestId("sort-status")).toHaveTextContent(
      "Applied order: Attack ↑",
    ),
  );
  expect(screen.getByTestId("combinations-order")).toHaveTextContent(
    "Attack ↑",
  );
  // Reset goes back to the default order over the same pool.
  await user.click(order.getByRole("button", { name: "Reset to default" }));
  await waitFor(() => expect(calls("start_accessory_search")).toHaveLength(3));
  const reset = lastRequest() as unknown as { sort: unknown[]; pool: unknown };
  expect(reset.sort).toEqual([]);
  expect(reset.pool).toEqual({ type: "ALL" });
});

it("drops the sort rows a contribution source cannot supply, like it does for criteria", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  const source = screen.getByRole("group", { name: "Contribution source" });
  await user.click(
    within(source).getByRole("radio", { name: /Total accessory contribution/ }),
  );
  const order = await openOrder(user);
  await user.click(order.getByRole("button", { name: "Add sort" }));
  await user.selectOptions(
    order.getByLabelText("Value to order by 1"),
    "S:stat:force",
  );
  // Force is only on offer when the pieces take part: back to Set bonuses it disappears.
  await user.click(within(source).getByRole("radio", { name: /Set bonuses/ }));
  expect(order.queryByLabelText("Value to order by 1")).toBeNull();
  // The next Generate sends no order for it.
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect((lastRequest() as unknown as { sort: unknown[] }).sort).toEqual([]);
});

it("keeps the order a search was ranked by for its pages and its variants", async () => {
  const user = userEvent.setup();
  generate = serve(37);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(10));
  const order = await openOrder(user);
  await user.click(order.getByRole("button", { name: "Add sort" }));
  await user.click(order.getByRole("button", { name: "Apply order" }));
  await waitFor(() => expect(calls("start_accessory_search")).toHaveLength(2));
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() =>
    expect(calls("get_accessory_search_page")).toHaveLength(1),
  );
  expect((lastRequest() as unknown as { sort: unknown[] }).sort).toHaveLength(
    1,
  );
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRequests().length).toBeGreaterThan(0));
  expect(
    (variantRequests()[0] as unknown as { sort: unknown[] }).sort,
  ).toHaveLength(1);
  expect(row).toBeTruthy();
});
