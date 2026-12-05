import {
  panel,
  openOrder,
  openProfile,
  goVariant,
  generatorInspectorTests,
} from "./generatorTestHelpers";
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
  await panel(user, "scope");
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Accessories Candidate source" }),
    "C:7",
  );
  await screen.findByText(/Nothing can be searched from this source/);
  await panel(user, "criteria");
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
  await panel(user, "scope");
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
  await panel(user, "criteria");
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
  await panel(user, "scope");
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Accessories Candidate source" }),
    "ALL",
  );
  await openProfile(user, 0, 0);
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
  await panel(user, "scope");
  await user.selectOptions(
    screen.getByRole("combobox", { name: /Relevance/ }),
    "EVERY_SET_CONTRIBUTES",
  );
  await panel(user, "criteria");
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
  await panel(user, "scope");
  await user.selectOptions(
    screen.getByRole("combobox", { name: /Contribution source/ }),
    "TOTAL_ACCESSORY",
  );
  await panel(user, "criteria");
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

interface SearchAsk {
  query: AccessoryGeneratorQuery;
  page: number;
  limit: number;
  /** Absent on the first request of a search (Generate). */
  session?: string;
}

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
  summary: [{ stat: "Speed", value: "+30%" }],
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
  await panel(user, "criteria");
  await user.type(screen.getByLabelText("Value 1"), value);
  await user.click(
    screen.getByRole("button", { name: "Generate combinations" }),
  );
}

const cards = () =>
  screen.queryAllByRole("listitem", { name: /^Combination \d+$/ });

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
  expect(combinationNavs()).toHaveLength(1);
  for (const nav of combinationNavs()) {
    expect(within(nav).getByText("Page 1 of 5")).toBeInTheDocument();
    expect(
      within(nav).getByRole("button", { name: "Previous" }),
    ).toBeDisabled();
  }
  expect(
    screen.queryByRole("button", { name: "Load more" }),
  ).not.toBeInTheDocument();
  const seen = cards().map((c) =>
    within(c)
      .getByText(/^Force set /)
      .childNodes[1].textContent?.trim(),
  );
  for (let page = 2; page <= 5; page++) {
    await user.click(
      within(combinationNavs()[0]).getByRole("button", { name: "Next" }),
    );
    await waitFor(() =>
      expect(screen.getByTestId("combinations-range")).toHaveTextContent(
        `Showing ${(page - 1) * 10 + 1}–${Math.min(page * 10, 42)} of 42`,
      ),
    );
    expect(cards()).toHaveLength(page === 5 ? 2 : 10);
    seen.push(
      ...cards().map((c) =>
        within(c)
          .getByText(/^Force set /)
          .childNodes[1].textContent?.trim(),
      ),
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
    within(combinationNavs()[0]).getByRole("button", { name: "Next" }),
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
  await goVariant(user, 9);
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
  await panel(user, "criteria");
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
  await panel(user, "criteria");
  await user.type(screen.getByLabelText("Value 1"), "9");
  await openOrder(user);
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
    (variantRequests().at(-1) as unknown as { sort: unknown[] }).sort,
  ).toHaveLength(1);
  expect(row).toBeTruthy();
});

generatorInspectorTests("Accessory", {
  start: async (user) => {
    await openGenerator(user);
    await generateWith(user);
    await waitFor(() => expect(cards()).toHaveLength(2));
  },
  setMany: () => {
    listVariants = serveVariants(15);
  },
  countReads: () => variantRequests().length,
  loadout: loadoutOf,
  useSingleThenFail: () => {
    generate = async () =>
      pageOf([
        combinationOf(1, [profileOf(1, 1, { count: 1 })]),
        combinationOf(2),
      ]);
    let fail = true;
    const read = serveVariants(10);
    listVariants = async (req) => {
      if (fail) throw { code: "FAILED", message: "Variant unavailable" };
      return read(req);
    };
    return () => {
      fail = false;
    };
  },
});

it("keeps all four family thumbnails when two pairs share a set, and displays only the current piece stage", async () => {
  const user = userEvent.setup();
  const profile = profileOf(1, 1, { count: 1 });
  profile.representative.slots.forEach((piece) => {
    piece.asset_id = piece.piece_id;
  });
  generate = async () =>
    pageOf([
      combinationOf(1, [profile], { sets: pairSets(Array(4).fill("Izanami")) }),
    ]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(1));
  const cells = Array.from(cards()[0].querySelectorAll(".gx-pair-label"));
  expect(cells.map((cell) => cell.getAttribute("data-family"))).toEqual(
    FAMILIES,
  );
  const images = cells.map((cell) =>
    cell.querySelector("img")?.getAttribute("src"),
  );
  expect(images).not.toContain(undefined);
  expect(new Set(images).size).toBe(4);
  expect(document.querySelector(".gx-inspect h2")).toHaveTextContent(
    "Izanami ×8",
  );
  expect(document.querySelectorAll(".gx-tile")).toHaveLength(8);
});

it.each(["ANY", "ALL"])(
  "applies %s to the chosen contribution source and drops unavailable stats on switching back",
  async (mode) => {
    const user = userEvent.setup();
    await openGenerator(user);
    await panel(user, "scope");
    const source = screen.getByRole("combobox", {
      name: /Contribution source/,
    });
    expect(source).toHaveValue("SET_BONUSES");
    await user.selectOptions(source, "TOTAL_ACCESSORY");
    const relevance = screen.getByRole("combobox", { name: /Relevance/ });
    expect(relevance).toHaveValue("ANY_VALID");
    await user.selectOptions(relevance, "EVERY_SET_CONTRIBUTES");
    await panel(user, "criteria");
    await user.selectOptions(screen.getByLabelText("Match"), mode);
    await user.selectOptions(screen.getByLabelText("Stat 1"), "stat:force");
    await generateWith(user);
    await waitFor(() => expect(cards()).toHaveLength(2));
    expect(lastRequest().query).toMatchObject({
      match_mode: mode,
      source: "TOTAL_ACCESSORY",
      relevance: "EVERY_SET_CONTRIBUTES",
      criteria: [expect.objectContaining({ stat_id: "stat:force" })],
    });
    await panel(user, "scope");
    await user.selectOptions(source, "SET_BONUSES");
    await panel(user, "criteria");
    expect(screen.queryByLabelText("Value 1")).toBeNull();
    expect(
      screen.getByRole("button", { name: "Generate combinations" }),
    ).toBeDisabled();
  },
);
