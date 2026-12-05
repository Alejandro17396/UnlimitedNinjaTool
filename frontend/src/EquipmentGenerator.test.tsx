import {
  panel,
  openOrder,
  openProfile,
  goVariant,
  generatorInspectorTests,
} from "./generatorTestHelpers";
import { render, screen, within, waitFor } from "@testing-library/react";

import userEvent from "@testing-library/user-event";

import { beforeEach, afterEach, expect, it, vi } from "vitest";

import { setLocale } from "./i18n";

import { invoke } from "@tauri-apps/api/core";

import App from "./App";

import { allInfo, allPool, collectionPool } from "./collectionsFixtures";

afterEach(() => setLocale("en"));

it("keeps an in-flight search when switching language and displays its answer in the selected language", async () => {
  let release!: () => void;
  generate = (request) =>
    new Promise((resolve) => {
      release = () => resolve(serve(5)(request));
    });
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await screen.findByText("Searching…");
  const commands = vi.mocked(invoke).mock.calls.length;
  await user.click(screen.getByRole("button", { name: "Español" }));
  expect(screen.getByText("Buscando…")).toBeInTheDocument();
  await panel(user, "criteria");
  expect(screen.getByRole("spinbutton", { name: "Valor 1" })).toHaveValue(50);
  expect(vi.mocked(invoke).mock.calls).toHaveLength(commands);
  release();
  await waitFor(() =>
    expect(
      screen.getAllByRole("listitem", { name: /^Combinación \d+$/ }),
    ).toHaveLength(2),
  );
  expect(calls("start_equipment_search")).toHaveLength(1);
});

it("preserves generated results, criteria and their frozen request when toggling EN/ES", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await screen.findByText("Speed");
  const request = structuredClone(lastRequest());
  const commands = vi.mocked(invoke).mock.calls.length;
  await user.click(screen.getByRole("button", { name: "Español" }));
  await panel(user, "criteria");
  expect(screen.getByRole("spinbutton", { name: "Valor 1" })).toHaveValue(50);
  expect(
    screen.getAllByRole("listitem", { name: /^Combinación \d+$/ }),
  ).toHaveLength(2);
  expect(
    screen.getByRole("button", { name: "Generar combinaciones" }),
  ).toBeInTheDocument();
  expect(screen.getByRole("combobox", { name: "Estadística 1" })).toHaveValue(
    "stat:attack",
  );
  expect(lastRequest()).toEqual(request);
  expect(vi.mocked(invoke).mock.calls).toHaveLength(commands);
  await user.click(screen.getByRole("button", { name: "English" }));
  expect(cards()).toHaveLength(2);
  expect(screen.getByLabelText("Value 1")).toHaveValue(50);
  expect(vi.mocked(invoke).mock.calls).toHaveLength(commands);
});

it("uses a Collection for Generate and Maximum and keeps its frozen pool for pages and variants after changing source", async () => {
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
    if (command === "get_equipment_generator_options") {
      if (
        deleted &&
        (args as { source: { type: string } }).source.type === "COLLECTION"
      )
        throw { code: "NOT_FOUND", message: "Deleted Collection" };
      return (args as { source: { type: string } }).source.type === "COLLECTION"
        ? {
            ...options,
            source: pool.info,
            compositions: [{ parts: [6], label: "6" }],
          }
        : options;
    }
    if (command === "maximize_equipment_stat")
      return {
        status: "EXACT",
        maximum_text: "60%",
        witness: null,
        contributions: [],
        pool: { label: pool.info.label },
        scope_label: "6",
      };
    const result = await original(command, args);
    return command === "start_equipment_search"
      ? { ...(result as GeneratorPage), pool }
      : result;
  });
  const user = userEvent.setup();
  await openGenerator(user);
  await panel(user, "scope");
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Equipment Candidate source" }),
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
  expect(calls("maximize_equipment_stat")[0][1]).toMatchObject({
    request: {
      pool: { COLLECTION: { id: 7 } },
      scope: { compositions: [[6]] },
    },
  });
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(lastRequest()).toMatchObject({
    source: { type: "COLLECTION", id: 7 },
    query: { compositions: [[6]] },
  });
  deleted = true;
  await user.click(screen.getByRole("button", { name: "Equipment Builder" }));
  await user.click(screen.getByRole("button", { name: "Equipment Generator" }));
  await waitFor(() =>
    expect(screen.getAllByText(/Deleted Collection/).length).toBeGreaterThan(0),
  );
  expect(cards()).toHaveLength(2);
  expect(
    screen.getByRole("button", { name: "Generate combinations" }),
  ).toBeDisabled();
  expect(screen.queryByTestId("pool-scope")).toBeNull();
  // Form changes are for the next search; this result still belongs to its initial pool.
  await panel(user, "scope");
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Equipment Candidate source" }),
    "ALL",
  );
  await openProfile(user, 0, 0);
  expect(variantRequests()[0].pool).toEqual(pool.frozen);
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() =>
    expect(calls("get_equipment_search_page")).toHaveLength(1),
  );
  expect(lastRequest().pool).toEqual(pool.frozen);
});

it("blocks Generate and Maximum for a Collection with zero usable candidates", async () => {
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
      command === "get_equipment_generator_options" &&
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
    screen.getByRole("combobox", { name: "Equipment Candidate source" }),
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
  expect(calls("start_equipment_search")).toHaveLength(0);
});

it("Maximum ignores threshold, preserves Generate results and invalidates on compositions/stat/kind", async () => {
  const original = vi.mocked(invoke).getMockImplementation()!;
  vi.mocked(invoke).mockImplementation(async (command, args) =>
    command === "maximize_equipment_stat"
      ? {
          status: "EXACT",
          maximum_text: "120%",
          witness: null,
          contributions: [],
          pool: { label: "All Equipment" },
          scope_label: "Standard compositions",
        }
      : original(command, args),
  );
  const user = userEvent.setup();
  await openGenerator(user);
  expect(calls("maximize_equipment_stat")).toHaveLength(0);
  const find = () => screen.getByRole("button", { name: /Find maximum for/ });
  await user.click(find());
  await screen.findByText("Maximum in current pool: 120%");
  expect(screen.getByLabelText("Value 1")).toHaveValue(null);
  expect(calls("maximize_equipment_stat")[0][1]).toEqual({
    request: {
      objective: { stat_id: "stat:attack", kind_id: PERCENT },
      pool: "ALL",
      scope: { compositions: [[6], [4, 2], [2, 2, 2]] },
    },
  });
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await panel(user, "criteria");
  const previous = cards().map((c) => c.textContent);
  await user.click(find());
  await screen.findByText("Maximum in current pool: 120%");
  expect(cards().map((c) => c.textContent)).toEqual(previous);
  expect(calls("start_equipment_search")).toHaveLength(1);
  await user.type(screen.getByLabelText("Value 1"), "1");
  expect(screen.getByText("Maximum in current pool: 120%")).toBeVisible();
  await panel(user, "scope");
  await user.click(compositionBox("6"));
  await panel(user, "criteria");
  expect(
    screen.queryByText(/Maximum in current pool:/),
  ).not.toBeInTheDocument();
  expect(calls("maximize_equipment_stat")).toHaveLength(2);
  await user.click(find());
  await screen.findByText("Maximum in current pool: 120%");
  expect(
    (
      calls("maximize_equipment_stat").at(-1)![1] as {
        request: { scope: unknown };
      }
    ).request.scope,
  ).toEqual({
    compositions: [
      [4, 2],
      [2, 2, 2],
    ],
  });
  await user.selectOptions(screen.getByLabelText("Stat 1"), "stat:hp");
  expect(
    screen.queryByText(/Maximum in current pool:/),
  ).not.toBeInTheDocument();
  await user.click(find());
  await screen.findByText("Maximum in current pool: 120%");
  await user.selectOptions(
    screen.getByLabelText("Contribution type 1"),
    PERCENT,
  );
  expect(
    screen.queryByText(/Maximum in current pool:/),
  ).not.toBeInTheDocument();
});

import type {
  EquipmentLoadout,
  GeneratedCombination,
  GeneratedLoadout,
  GeneratorOptions,
  GeneratorPage,
  GeneratorPageRequest,
  GeneratorQuery,
  GeneratorSearchRequest,
  PiecePreview,
  StageProfile,
  StageProfileKey,
  VariantsPage,
  VariantsRequest,
  VariantsSummary,
} from "./api";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

const PERCENT = "ADD_PERCENT_POINTS|ADDITIVE";

const FLAT = "ADD_FLAT|ADDITIVE";

const options: GeneratorOptions = {
  source: allInfo("All Equipment"),
  stats: [
    {
      stat_id: "stat:attack",
      label: "Attack",
      kinds: [{ id: PERCENT, label: "Percentage points", unit: "%" }],
    },
    {
      stat_id: "stat:hp",
      label: "HP",
      kinds: [
        { id: FLAT, label: "Flat", unit: "" },
        { id: PERCENT, label: "Percentage points", unit: "%" },
      ],
    },
  ],
  compositions: [
    { parts: [6], label: "6" },
    { parts: [4, 2], label: "4 + 2" },
    { parts: [2, 2, 2], label: "2 + 2 + 2" },
  ],
  pool_scope: "CATALOGUE",
  pool_size: 56,
  search_space: 352947,
  max_criteria: 3,
  sort: {
    max_keys: 3,
    groups: [
      {
        group_id: "group:defense",
        label: "Defense",
        stat_ids: ["stat:physical_defense", "stat:strategy_defense"],
        kinds: [{ id: PERCENT, label: "Percentage points", unit: "%" }],
      },
    ],
  },
  page_size: 2,
  max_page_size: 50,
  variants_page_size: 6,
};

const slotNames = ["weapon", "armor", "headband", "cloak", "boots", "belt"];

const loadoutOf = (n: number): EquipmentLoadout =>
  Object.fromEntries(
    slotNames.map((slot) => [
      slot,
      {
        set_id: "equipment_set:izanami",
        piece_id: `equipment_piece:izanami_${slot}_${n}`,
        stage: "R2",
      },
    ]),
  ) as EquipmentLoadout;

const previewsOf = (
  n: number,
  stage: string,
  current: number,
): PiecePreview[] =>
  slotNames.map((slot) => ({
    slot: slot.toUpperCase(),
    piece_id: `equipment_piece:izanami_${slot}_${n}`,
    set_id: "equipment_set:izanami",
    set_name: "Izanami",
    name: `Izanami ${slot[0].toUpperCase() + slot.slice(1)}`,
    stage,
    stage_label: stage,
    contribution: [{ label: "Physical Attack", value: "86500", growth: null }],
    set_progress: { current, required: 6 },
    bonuses: [2, 4, 6].map((threshold) => {
      const active = current >= threshold;
      return {
        kind: "THRESHOLD" as const,
        label: `${threshold}-piece bonus`,
        threshold,
        current,
        required: threshold,
        state: active ? ("ACTIVE" as const) : ("INCOMPLETE" as const),
        reason: active
          ? null
          : `Needs ${threshold - current} more Izanami pieces`,
        note: null,
        effective_stage: active ? stage : null,
        effective_stage_label: active ? stage : null,
        support: active ? "FULL" : null,
        active: active
          ? {
              heading: `${threshold}-piece bonus`,
              stage,
              rows: [],
              source_text: `Izanami ${threshold}-piece effect at ${stage}`,
              piece_ids: [],
            }
          : null,
        potential: null,
      };
    }),
  }));

const resultOf = (
  n: number,
  stage = "R2",
  variant?: { current: number },
): GeneratedLoadout => ({
  loadout: loadoutOf(n),
  key: `result-${n}`,
  sort_values: [],
  slots: slotNames.map((slot) => ({
    set_id: "equipment_set:izanami",
    set_name: "Izanami",
    piece_id: `equipment_piece:izanami_${slot}_${n}`,
    stage,
    slot: (slot === "weapon" ? "WEAPON" : slot.toUpperCase()) as never,
    weapon_kind: null,
    name: slot[0].toUpperCase() + slot.slice(1),
    stats: [],
    asset_id: null,
  })),
  composition: [
    { set_id: "equipment_set:izanami", set_name: "Izanami", pieces: 2 },
    { set_id: "equipment_set:yin_yang", set_name: "Yin-Yang", pieces: 2 },
    { set_id: "equipment_set:iron_will", set_name: "Iron Will", pieces: 2 },
  ],
  composition_label: "2 + 2 + 2",
  bonuses: [
    {
      set_id: "equipment_set:izanami",
      set_name: "Izanami",
      threshold: 2,
      support: "FULL",
      text: { stage, rows: [] } as never,
    },
    {
      set_id: "equipment_set:yin_yang",
      set_name: "Yin-Yang",
      threshold: 2,
      support: "FULL",
      text: { stage: "BASE", rows: [] } as never,
    },
  ],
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
      calculated: 50,
      calculated_text: "+50%",
      matched: true,
      contributions: [
        {
          label: "Izanami 2-piece bonus",
          stage,
          stage_label: stage,
          value: "+20%",
        },
      ],
    },
  ],
  previews: variant ? previewsOf(n, stage, variant.current) : [],
});

const stats = (over: Partial<GeneratorPage["stats"]> = {}) => ({
  pool_size: 56,
  search_space: 352947,
  states_processed: 7,
  transitions_considered: 10,
  states_pruned: 1,
  empty_slots: [],
  elapsed_ms: 1,
  ...over,
});

const code = (n: number, p: number) => n * 100 + p;

const keyOf = (n: number, p: number): StageProfileKey => ({
  sets: [
    { set_id: "equipment_set:iron_will", pieces: 2 },
    { set_id: "equipment_set:izanami", pieces: 2 },
    { set_id: "equipment_set:yin_yang", pieces: 2 },
  ],
  bonuses: [{ set_id: "equipment_set:izanami", threshold: 2, stage: "R2" }],
  totals: [code(n, p) * 1_000_000],
});

const profileOf = (
  n: number,
  p: number,
  summary: Partial<VariantsSummary> = {},
  stage = "R2",
): StageProfile => ({
  id: `profile-${n}-${p}`,
  key: keyOf(n, p),
  variants: {
    count: 3,
    complete: true,
    has_tradeoffs: false,
    representative_is_dominant: true,
    ...summary,
  },
  representative: resultOf(
    code(n, p),
    stage,
    summary.count === 1 && summary.complete !== false
      ? { current: 2 }
      : undefined,
  ),
});

const combinationOf = (
  n: number,
  profiles: StageProfile[] = [
    profileOf(n, 1, {}, "BASE"),
    profileOf(n, 2, { count: 5 }, "R1"),
    profileOf(n, 3, { count: 1 }),
  ],
  over: Partial<GeneratedCombination> = {},
): GeneratedCombination => ({
  id: `combination-${n}`,
  sets: [
    { set_id: "equipment_set:iron_will", set_name: "Iron Will", pieces: 2 },
    { set_id: "equipment_set:izanami", set_name: "Izanami", pieces: 2 },
    { set_id: "equipment_set:yin_yang", set_name: "Yin-Yang", pieces: 2 },
  ],
  composition_label: "2 + 2 + 2",
  profiles,
  profile_count: profiles.length,
  variant_count: profiles.reduce((sum, p) => sum + p.variants.count, 0),
  complete: true,
  ...over,
});

const pageOf = (
  combinations: GeneratedCombination[],
  over: Partial<GeneratorPage> = {},
): GeneratorPage => ({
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
  pool: allPool("All Equipment"),
  ...over,
});

const STAGES = ["R2", "R1", "BASE"];

const variantOf = (base: number, k: number) =>
  resultOf(base + k, STAGES[k % 3], { current: k % 2 === 0 ? 4 : 2 });

const serveVariants =
  (total: number, complete = true) =>
  async (request: VariantsRequest): Promise<VariantsPage> => {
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
  query: GeneratorQuery;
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

let generate: (request: SearchAsk) => Promise<GeneratorPage>;

let listVariants: (request: VariantsRequest) => Promise<VariantsPage>;

const builderEvaluation = {
  previews: [],
  equipped: [],
  complete: false,
  active_bonuses: [],
  summary: [{ stat: "Speed", value: "+30%" }],
  ledger: [],
  conditional_effects: [],
  raw: {},
};

beforeEach(() => {
  vi.mocked(invoke).mockReset();
  generate = serve(5);
  listVariants = serveVariants(5);
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "get_equipment_generator_options") return options;
    if (command === "start_equipment_search") {
      const r = (args as { request: GeneratorSearchRequest }).request;
      return generate({ query: r.query, page: 1, limit: r.limit ?? 20 });
    }
    if (command === "get_equipment_search_page") {
      const r = (args as { request: GeneratorPageRequest }).request;
      return generate({
        query: r.query,
        page: r.page,
        limit: r.limit ?? 20,
        session: r.session,
      });
    }
    if (command === "list_equipment_profile_variants")
      return listVariants((args as { request: VariantsRequest }).request);
    if (command === "get_equipment_builder_options") return { pieces: [] };
    if (command === "evaluate_equipment_build") return builderEvaluation;
    if (command === "create_saved_equipment_loadout")
      return { id: 1, name: (args as { name: string }).name };
    if (command === "list_saved_equipment_loadouts") return [];
    if (command === "list_ninjas") return [];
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
        c[0] === "start_equipment_search" ||
        c[0] === "get_equipment_search_page",
    );

const lastRequest = () =>
  (
    searchRequests().at(-1)![1] as {
      request: GeneratorSearchRequest & Partial<GeneratorPageRequest>;
    }
  ).request;

it("retries an expired progressive search as a new search over its frozen pool", async () => {
  const original = vi.mocked(invoke).getMockImplementation()!;
  let first = true;
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (
      command === "advance_equipment_search" ||
      command === "cancel_equipment_search"
    )
      throw {
        code: "INVALID_CURSOR",
        message: "This equipment search expired; generate again",
      };
    const answer = await original(command, args);
    if (command === "start_equipment_search" && first) {
      first = false;
      return {
        ...(answer as GeneratorPage),
        order_complete: false,
        progress: {
          status: "RUNNING",
          phase: "SEARCHING",
          batches: 1,
          completed_partitions: 1,
          total_partitions: 4,
          found_combinations: 5,
          reason: null,
        },
      };
    }
    return answer;
  });
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "expired; generate again",
  );
  await user.click(screen.getByRole("button", { name: "Retry" }));
  await waitFor(() => expect(calls("start_equipment_search")).toHaveLength(2));
  expect(lastRequest().pool).toEqual(allPool().frozen);
  expect(calls("get_equipment_search_page")).toHaveLength(0);
  await screen.findByText("The whole pool was searched.");
});

async function openGenerator(user: ReturnType<typeof userEvent.setup>) {
  render(<App />);
  await user.click(screen.getByRole("button", { name: "Equipment Generator" }));
  await screen.findByTestId("pool-scope");
}

it("Compare captures exactly the visible concrete Equipment variant after paging", async () => {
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
  await goVariant(user, 6);
  await user.click(row.getByRole("button", { name: "Add to Compare" }));
  await screen.findByRole("heading", { name: "Compare" });
  expect(
    (calls("capture_comparison")[0][1] as { source: { recipe: unknown } })
      .source.recipe,
  ).toEqual({
    type: "EQUIPMENT_BUILD",
    loadout: loadoutOf(10000 * 2 + 100 * 1 + 6),
  });
  expect(calls("create_saved_equipment_loadout")).toHaveLength(0);
});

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

const variantRequests = () =>
  calls("list_equipment_profile_variants").map(
    (c) => (c[1] as { request: VariantsRequest }).request,
  );

it("adds and removes criteria, switches ALL/ANY and sends numbers to Rust", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  // The first row is offered; a value is required before generating.
  expect(screen.getByRole("group", { name: "Criterion 1" })).toBeVisible();
  const generateButton = screen.getByRole("button", {
    name: "Generate combinations",
  });
  expect(generateButton).toBeDisabled();
  await user.click(screen.getByRole("button", { name: "Add criterion" }));
  expect(screen.getByRole("group", { name: "Criterion 2" })).toBeVisible();
  await user.click(screen.getByRole("button", { name: "Remove criterion 2" }));
  expect(
    screen.queryByRole("group", { name: "Criterion 2" }),
  ).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Add criterion" }));
  await user.selectOptions(screen.getByLabelText("Stat 2"), "stat:hp");
  // HP has two contribution types: the choice is offered.
  await user.selectOptions(screen.getByLabelText("Contribution type 2"), FLAT);
  await user.selectOptions(screen.getByLabelText("Comparator 2"), "LTE");
  await user.type(screen.getByLabelText("Value 1"), "60");
  await user.type(screen.getByLabelText("Value 2"), "1200.5");
  await user.selectOptions(screen.getByLabelText("Match"), "ANY");
  await user.click(generateButton);
  await screen.findByRole("region", { name: "Generated combinations" });
  expect(lastRequest()).toEqual({
    query: {
      match_mode: "ANY",
      compositions: [[6], [4, 2], [2, 2, 2]],
      criteria: [
        { stat_id: "stat:attack", kind: null, comparator: "GTE", value: 60 },
        { stat_id: "stat:hp", kind: FLAT, comparator: "LTE", value: 1200.5 },
      ],
    },
    // The default order: no sort keys.
    sort: [],
    source: { type: "ALL" },
    limit: 2,
  });
  await panel(user, "criteria");
  // At most the number of criteria Rust allows.
  for (let i = 0; i < 2; i++)
    await user.click(screen.getByRole("button", { name: "Add criterion" }));
  expect(
    screen.getByRole("button", { name: "Generate combinations" }),
  ).toBeDisabled();
  expect(
    screen.getByText("A search takes at most 3 criteria."),
  ).toBeInTheDocument();
});

it("says so when nothing satisfies the criteria", async () => {
  const user = userEvent.setup();
  generate = async () => pageOf([]);
  await openGenerator(user);
  await generateWith(user, "999");
  expect(
    await screen.findByText(
      "No combination of the pool satisfies these criteria.",
    ),
  ).toBeInTheDocument();
  expect(cards()).toHaveLength(0);
  // An exact, complete zero: the ranking has no combination and no page.
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "0 Structural Combinations",
  );
  expect(screen.queryByTestId("order-partial")).not.toBeInTheDocument();
  expect(
    screen.queryByRole("navigation", { name: "Structural combinations pages" }),
  ).not.toBeInTheDocument();
  expect(
    screen.queryByRole("button", { name: /Load more|Continue/ }),
  ).not.toBeInTheDocument();
});

it("knows the page count from the first answer and pages from one ranking without searching again", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  // 5 combinations, 2 per page: three pages, known before any Next, never "at least".
  expect(screen.getAllByText("Page 1 of 3")).toHaveLength(1);
  expect(screen.queryByText(/of at least/i)).not.toBeInTheDocument();
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "5 Structural Combinations",
  );
  expect(screen.getByTestId("combinations-range")).toHaveTextContent(
    "Showing 1–2 of 5",
  );
  expect(screen.getByTestId("page-counts")).toHaveTextContent(
    "On this page: 6 stage profiles · 18 concrete variants",
  );
  expect(screen.getByText("The whole pool was searched.")).toBeInTheDocument();
  expect(
    screen.queryByText("Loading combination details…"),
  ).not.toBeInTheDocument();
  // The first answer is the start of the search; every other page is a page of that session.
  expect(calls("start_equipment_search")).toHaveLength(1);
  expect(calls("get_equipment_search_page")).toHaveLength(0);
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 3"));
  expect(cards()).toHaveLength(2);
  // The request names the session Rust opened, the same query and the page; no cursor.
  expect(lastRequest()).toEqual({
    query: expect.objectContaining({ match_mode: "ALL" }),
    sort: [],
    session: "session-1",
    page: 2,
    limit: 2,
    pool: { type: "ALL" },
  });
  expect(screen.getAllByText("Page 2 of 3")).toHaveLength(1);
  expect(screen.getByTestId("combinations-range")).toHaveTextContent(
    "Showing 3–4 of 5",
  );
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 5"));
  expect(cards()).toHaveLength(1);
  expect(screen.getAllByText("Page 3 of 3")).toHaveLength(1);
  expect(screen.getByTestId("combinations-range")).toHaveTextContent(
    "Showing 5–5 of 5",
  );
  expect(screen.getAllByRole("button", { name: "Next" })[0]).toBeDisabled();
  // Previous reuses the pages already received: the pages are the ones the user saw.
  await user.click(screen.getAllByRole("button", { name: "Previous" })[0]);
  expect(cards().map((c) => c.getAttribute("aria-label"))).toEqual([
    "Combination 3",
    "Combination 4",
  ]);
  await user.click(screen.getAllByRole("button", { name: "Previous" })[0]);
  expect(cards().map((c) => c.getAttribute("aria-label"))).toEqual([
    "Combination 1",
    "Combination 2",
  ]);
  expect(screen.getAllByRole("button", { name: "Previous" })[0]).toBeDisabled();
  expect(searchRequests()).toHaveLength(3);
});

it("keeps the visible page still while the next one loads, says it is loading details and never searches", async () => {
  const user = userEvent.setup();
  let release: () => void = () => {};
  const serving = serve(5);
  generate = (request) =>
    request.page === 2
      ? new Promise((resolve) => {
          release = () => resolve(serving(request));
        })
      : serving(request);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  // The structures are known: this is the expansion of details, not another search.
  expect(
    await screen.findByText("Loading combination details…"),
  ).toBeInTheDocument();
  expect(screen.queryByText("Searching…")).not.toBeInTheDocument();
  // The page the user is reading stays, and the pager waits for the answer.
  expect(cards()[0]).toHaveAccessibleName("Combination 1");
  expect(screen.getAllByText("Page 1 of 3")).toHaveLength(1);
  for (const button of screen.getAllByRole("button", {
    name: /^(Next|Previous)$/,
  }))
    expect(button).toBeDisabled();
  release();
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 3"));
  expect(
    screen.queryByText("Loading combination details…"),
  ).not.toBeInTheDocument();
});

it("reports a failure with its code and retries the same page", async () => {
  const user = userEvent.setup();
  let fail = true;
  const serving = serve(5);
  generate = async (request) => {
    if (fail && request.page === 2) {
      fail = false;
      throw { code: "INVALID_CURSOR", message: "moved" };
    }
    return serving(request);
  };
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  expect(
    await screen.findByText("The search can no longer be continued: moved"),
  ).toBeInTheDocument();
  // What was on screen stays.
  expect(cards()[0]).toHaveAccessibleName("Combination 1");
  expect(cards()).toHaveLength(2);
  await user.click(screen.getByRole("button", { name: "Retry" }));
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 3"));
  expect(cards()).toHaveLength(2);
  expect(lastRequest()).toMatchObject({ page: 2 });
});

it("retries a search whose first answer failed as a new search", async () => {
  const user = userEvent.setup();
  let fail = true;
  const serving = serve(5);
  generate = async (request) => {
    if (fail) {
      fail = false;
      throw { code: "EVALUATION_FAILED", message: "catalogue problem" };
    }
    return serving(request);
  };
  await openGenerator(user);
  await generateWith(user);
  expect(
    await screen.findByText("Evaluation failed: catalogue problem"),
  ).toBeInTheDocument();
  expect(cards()).toHaveLength(0);
  await user.click(screen.getByRole("button", { name: "Retry" }));
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(calls("start_equipment_search")).toHaveLength(2);
  expect(calls("get_equipment_search_page")).toHaveLength(0);
});

it("a new Generate replaces the search and a late answer of the old one is never published", async () => {
  const user = userEvent.setup();
  const releases: (() => void)[] = [];
  const serving = serve(5);
  let started = 0;
  generate = (request) => {
    // The first Generate is slow: its answer arrives after the second one has been shown.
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
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(calls("start_equipment_search")).toHaveLength(2);
  releases.forEach((release) => release());
  await new Promise((resolve) => setTimeout(resolve, 20));
  // The old answer did not replace the new search: same cards, same session, new criteria.
  expect(cards()).toHaveLength(2);
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 3"));
  expect(lastRequest()).toMatchObject({ session: "new", page: 2 });
  expect(lastRequest().query.criteria[0].value).toBe(60);
});

it("keeps the answer of a search that finishes while another view is open, without searching again", async () => {
  const user = userEvent.setup();
  let release: () => void = () => {};
  const serving = serve(5);
  generate = (request) =>
    request.page === 1 && !request.session
      ? new Promise((resolve) => {
          release = () => resolve(serving(request));
        })
      : serving(request);
  await openGenerator(user);
  await generateWith(user);
  expect(await screen.findByText("Searching…")).toBeInTheDocument();
  // Leave while Rust is still ranking.
  await user.click(screen.getByRole("button", { name: "Equipment Builder" }));
  await screen.findByRole("heading", { name: "Equipment Builder" });
  release();
  await new Promise((resolve) => setTimeout(resolve, 20));
  // Back in the generator: the answer is there, nothing was asked again.
  await user.click(screen.getByRole("button", { name: "Equipment Generator" }));
  await screen.findByTestId("pool-scope");
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(screen.getAllByText("Page 1 of 3")).toHaveLength(1);
  expect(screen.queryByText("Searching…")).not.toBeInTheDocument();
  expect(calls("start_equipment_search")).toHaveLength(1);
  expect(calls("get_equipment_search_page")).toHaveLength(0);
  // And the session keeps working: Next asks for page 2 of the same search.
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 3"));
  expect(calls("start_equipment_search")).toHaveLength(1);
  expect(lastRequest()).toMatchObject({ page: 2, session: "session-1" });
});

it("shows the page the user was on after leaving and coming back, without asking Rust for it", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 3"));
  const before = searchRequests().length;
  await user.click(screen.getByRole("button", { name: "Equipment Builder" }));
  await screen.findByRole("heading", { name: "Equipment Builder" });
  await user.click(screen.getByRole("button", { name: "Equipment Generator" }));
  await screen.findByTestId("pool-scope");
  expect(cards()[0]).toHaveAccessibleName("Combination 3");
  expect(screen.getAllByText("Page 2 of 3")).toHaveLength(1);
  expect(searchRequests()).toHaveLength(before);
});

it("keeps the pages already received unchanged when others arrive", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const pageOne = cards().map((c) => c.textContent);
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 3"));
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 5"));
  await user.click(screen.getAllByRole("button", { name: "Previous" })[0]);
  await user.click(screen.getAllByRole("button", { name: "Previous" })[0]);
  // Same combinations, same content, in the same positions as when first shown.
  expect(cards().map((c) => c.textContent)).toEqual(pageOne);
  expect(cards().map((c) => c.getAttribute("aria-label"))).toEqual([
    "Combination 1",
    "Combination 2",
  ]);
});

it("says the search is partial, never that the whole pool was searched, and still gives exact pages of what it found", async () => {
  const user = userEvent.setup();
  const serving = serve(5);
  generate = async (request) => ({
    ...(await serving(request)),
    order_complete: false,
  });
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  // The page count is that of the ranking actually obtained, stated without "at least".
  expect(screen.getAllByText("Page 1 of 3")).toHaveLength(1);
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "5 Structural Combinations found before the work limit",
  );
  expect(screen.queryByText("The whole pool was searched.")).toBeNull();
  expect(screen.queryByText(/whole pool/)).toBeNull();
  // A separate, explicit warning.
  const warning = screen.getByTestId("order-partial");
  expect(warning).toHaveTextContent("reached its work limit");
  expect(warning).toHaveTextContent("Structural Combinations may be missing");
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 3"));
  expect(screen.queryByText("The whole pool was searched.")).toBeNull();
  expect(screen.getByTestId("order-partial")).toBeInTheDocument();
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

it("warns when the search could not order every combination and keeps the order received", async () => {
  const user = userEvent.setup();
  generate = async () => pageOf([combinationOf(1)], { order_complete: false });
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(1));
  // It must not claim that what was found is ordered: combinations may be missing and the order
  // is partial, not final.
  const note = screen.getByTestId("order-partial");
  expect(note).toHaveTextContent("reached its work limit");
  expect(note).toHaveTextContent("Structural Combinations may be missing");
  expect(note).toHaveTextContent("not final");
  expect(note).not.toHaveTextContent("ordered among themselves");
});

it("does not warn about the order when Rust ordered everything", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(screen.queryByTestId("order-partial")).not.toBeInTheDocument();
});

const advancedCompositions = [
  "5 + 1",
  "4 + 1 + 1",
  "3 + 3",
  "3 + 2 + 1",
  "3 + 1 + 1 + 1",
  "2 + 2 + 1 + 1",
  "2 + 1 + 1 + 1 + 1",
  "1 + 1 + 1 + 1 + 1 + 1",
];

function offerEveryComposition() {
  const answer = vi.mocked(invoke).getMockImplementation()!;
  vi.mocked(invoke).mockImplementation(async (command, args) =>
    command === "get_equipment_generator_options"
      ? {
          ...options,
          compositions: [
            ...options.compositions,
            ...advancedCompositions.map((label) => ({
              label,
              parts: label.split(" + ").map(Number),
            })),
          ],
        }
      : answer(command, args),
  );
}

const compositionGroup = () =>
  screen.getByRole("group", { name: "Composition" });

const compositionBox = (name: string) =>
  within(compositionGroup()).getByRole("checkbox", { name });

it("shows only Standard compositions, 6, 4 + 2 and 2 + 2 + 2 by default, all selected", async () => {
  const user = userEvent.setup();
  offerEveryComposition();
  await openGenerator(user);
  await panel(user, "scope");
  expect(
    within(compositionGroup())
      .getAllByRole("checkbox")
      .map((box) => box.parentElement!.textContent),
  ).toEqual(["Standard compositions", "6", "4 + 2", "2 + 2 + 2"]);
  for (const name of ["Standard compositions", "6", "4 + 2", "2 + 2 + 2"])
    expect(compositionBox(name)).toBeChecked();
  expect(
    within(compositionGroup()).getByRole("button", {
      name: /Advanced compositions/,
    }),
  ).toHaveAttribute("aria-expanded", "false");
  expect(screen.queryByText("3 + 3")).not.toBeInTheDocument();
  expect(
    screen.queryByText(/Additional compositions can greatly/),
  ).not.toBeInTheDocument();
});

it("sends the concrete compositions selected, standard ones by default and with every page", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await panel(user, "scope");
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(lastRequest().query.compositions).toEqual([[6], [4, 2], [2, 2, 2]]);
  await panel(user, "scope");
  await user.click(compositionBox("6"));
  await user.click(
    screen.getByRole("button", { name: "Generate combinations" }),
  );
  await waitFor(() =>
    expect(lastRequest().query.compositions).toEqual([
      [4, 2],
      [2, 2, 2],
    ]),
  );
  expect(screen.getByText(/4 \+ 2, 2 \+ 2 \+ 2/)).toBeInTheDocument();
  // Every following page keeps the selection: the search is not widened.
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 3"));
  expect(lastRequest().query.compositions).toEqual([
    [4, 2],
    [2, 2, 2],
  ]);
  expect(lastRequest()).toMatchObject({ page: 2 });
});

it("reflects the individual standard choices in Standard compositions (indeterminate, none, all)", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await panel(user, "scope");
  const standard = () =>
    compositionBox("Standard compositions") as HTMLInputElement;
  expect(standard().indeterminate).toBe(false);
  await user.click(compositionBox("4 + 2"));
  expect(standard()).not.toBeChecked();
  expect(standard().indeterminate).toBe(true);
  // Any subset is possible: only 6, then only 6 and 4 + 2.
  await user.click(compositionBox("2 + 2 + 2"));
  expect(standard().indeterminate).toBe(true);
  await user.click(compositionBox("4 + 2"));
  expect(standard().indeterminate).toBe(true);
  await generateWith(user);
  await waitFor(() =>
    expect(lastRequest().query.compositions).toEqual([[6], [4, 2]]),
  );
  await panel(user, "scope");
  // Selecting every standard one checks the group; clicking it clears them all.
  await user.click(compositionBox("2 + 2 + 2"));
  expect(standard()).toBeChecked();
  expect(standard().indeterminate).toBe(false);
  await user.click(standard());
  for (const name of ["6", "4 + 2", "2 + 2 + 2"])
    expect(compositionBox(name)).not.toBeChecked();
  expect(standard().indeterminate).toBe(false);
  // Nothing selected is never sent as "every composition": it cannot be searched.
  expect(
    screen.getByText("Select at least one composition to search."),
  ).toBeInTheDocument();
  expect(
    screen.getByRole("button", { name: "Generate combinations" }),
  ).toBeDisabled();
  // From a partial selection the group selects the missing standard ones.
  await user.click(compositionBox("6"));
  await user.click(standard());
  for (const name of ["6", "4 + 2", "2 + 2 + 2"])
    expect(compositionBox(name)).toBeChecked();
});

it("keeps the advanced compositions behind a collapsible control with a discreet warning", async () => {
  const user = userEvent.setup();
  offerEveryComposition();
  await openGenerator(user);
  await panel(user, "scope");
  const toggle = () =>
    within(compositionGroup()).getByRole("button", {
      name: /Advanced compositions/,
    });
  await user.click(toggle());
  expect(toggle()).toHaveAttribute("aria-expanded", "true");
  // Exactly the advanced ones, from what Rust offered; the warning is plain text, not a dialog.
  expect(
    within(compositionGroup())
      .getAllByRole("checkbox")
      .slice(4)
      .map((box) => box.parentElement!.textContent),
  ).toEqual(advancedCompositions);
  expect(
    screen.getByText(
      "Additional compositions can greatly increase the search space and search time.",
    ),
  ).toBeInTheDocument();
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  await user.click(toggle());
  expect(toggle()).toHaveAttribute("aria-expanded", "false");
  expect(screen.queryByText("3 + 3")).not.toBeInTheDocument();
});

it("combines advanced compositions with the standard ones in the query", async () => {
  const user = userEvent.setup();
  offerEveryComposition();
  await openGenerator(user);
  await panel(user, "scope");
  await user.click(
    within(compositionGroup()).getByRole("button", {
      name: /Advanced compositions/,
    }),
  );
  await user.click(compositionBox("3 + 3"));
  // The advanced choice does not change the standard group and is counted in the closed control.
  expect(compositionBox("Standard compositions")).toBeChecked();
  await user.click(
    within(compositionGroup()).getByRole("button", {
      name: /Advanced compositions/,
    }),
  );
  expect(
    within(compositionGroup()).getByRole("button", {
      name: /Advanced compositions\s*·\s*1 selected/,
    }),
  ).toBeInTheDocument();
  await generateWith(user);
  await waitFor(() =>
    expect(lastRequest().query.compositions).toEqual([
      [6],
      [4, 2],
      [2, 2, 2],
      [3, 3],
    ]),
  );
  await panel(user, "scope");
  // Only an advanced composition is a valid search too.
  await user.click(
    within(compositionGroup()).getByRole("button", {
      name: /Advanced compositions/,
    }),
  );
  await user.click(compositionBox("Standard compositions"));
  await user.click(
    screen.getByRole("button", { name: "Generate combinations" }),
  );
  await waitFor(() =>
    expect(lastRequest().query.compositions).toEqual([[3, 3]]),
  );
});

const defenseLowestDesc = {
  target: {
    type: "AGGREGATE",
    group_id: "group:defense",
    function: "LOWEST",
    kind: PERCENT,
  },
  direction: "DESC",
};

it("composes an order without searching and applies it explicitly over the same query and the same pool", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(calls("start_equipment_search")).toHaveLength(1);
  const order = await openOrder(user);
  // Nothing is asked for until the order is applied: composing it is free.
  await user.click(order.getByRole("button", { name: "Add sort" }));
  await user.selectOptions(
    order.getByLabelText("Value to order by 1"),
    "L:group:defense",
  );
  await user.selectOptions(order.getByLabelText("Direction 1"), "DESC");
  expect(calls("start_equipment_search")).toHaveLength(1);
  expect(calls("get_equipment_search_page")).toHaveLength(0);
  expect(order.getByTestId("sort-status")).toHaveTextContent(
    "This order is not applied yet",
  );
  // The criteria are edited after Generate: applying the order does NOT apply that edit.
  await panel(user, "criteria");
  await user.type(screen.getByLabelText("Value 1"), "9");
  await openOrder(user);
  await user.click(order.getByRole("button", { name: "Apply order" }));
  await waitFor(() => expect(calls("start_equipment_search")).toHaveLength(2));
  const request = lastRequest();
  expect(request.query.criteria[0].value).toBe(50);
  expect(request.sort).toEqual([defenseLowestDesc]);
  // Exactly the pool the first answer froze, never a Collection read again.
  expect(request.pool).toEqual({ type: "ALL" });
  await waitFor(() =>
    expect(order.getByTestId("sort-status")).toHaveTextContent(
      "Applied order: Defense Lowest ↓",
    ),
  );
  expect(screen.getByTestId("combinations-order")).toHaveTextContent(
    "Defense Lowest ↓",
  );
  expect(screen.getByTestId("sort-profiles-note")).toBeInTheDocument();
  // Pages and variants of this search carry the order they were ranked by.
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() =>
    expect(calls("get_equipment_search_page")).toHaveLength(1),
  );
  expect(lastRequest().sort).toEqual([defenseLowestDesc]);
  await openProfile(user, 0, 0);
  expect(variantRequests().at(-1)?.sort).toEqual([defenseLowestDesc]);
});

it("resets to the default order with one explicit action and never before", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const order = await openOrder(user);
  await user.click(order.getByRole("button", { name: "Add sort" }));
  await user.click(order.getByRole("button", { name: "Apply order" }));
  await waitFor(() => expect(calls("start_equipment_search")).toHaveLength(2));
  expect(lastRequest().sort).toHaveLength(1);
  await user.click(order.getByRole("button", { name: "Reset to default" }));
  await waitFor(() => expect(calls("start_equipment_search")).toHaveLength(3));
  expect(lastRequest().sort).toEqual([]);
  expect(lastRequest().pool).toEqual({ type: "ALL" });
  expect(order.queryByLabelText("Value to order by 1")).toBeNull();
  await waitFor(() =>
    expect(order.getByTestId("sort-status")).toHaveTextContent(
      "Default order: your criteria",
    ),
  );
  expect(screen.queryByTestId("sort-profiles-note")).toBeNull();
  // With nothing to reset the button is off, and nothing was searched again.
  expect(
    order.getByRole("button", { name: "Reset to default" }),
  ).toBeDisabled();
});

it("sends the composed order with the next Generate and limits its keys to what Rust offers", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  const order = await openOrder(user);
  for (let i = 0; i < 3; i++)
    await user.click(order.getByRole("button", { name: "Add sort" }));
  // The options say three keys at most.
  expect(order.getByRole("button", { name: "Add sort" })).toBeDisabled();
  await user.click(order.getByRole("button", { name: "Remove sort key 3" }));
  await user.click(order.getByRole("button", { name: "Remove sort key 2" }));
  // No results yet: Apply is off and the order waits for Generate.
  expect(order.getByRole("button", { name: "Apply order" })).toBeDisabled();
  expect(order.getByTestId("sort-status")).toHaveTextContent("No results yet");
  await user.selectOptions(order.getByLabelText("Direction 1"), "ASC");
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(lastRequest().sort).toEqual([
    {
      target: { type: "STAT", stat_id: "stat:attack", kind: null },
      direction: "ASC",
    },
  ]);
  await openOrder(user);
  // Priorities move with the arrows.
  await user.click(order.getByRole("button", { name: "Add sort" }));
  await user.selectOptions(
    order.getByLabelText("Value to order by 2"),
    "H:group:defense",
  );
  await user.click(order.getByRole("button", { name: "Move sort key 2 up" }));
  expect(
    (order.getByLabelText("Value to order by 1") as HTMLSelectElement).value,
  ).toBe("H:group:defense");
});

it("keeps the default order and says so when Rust could not apply the order asked for", async () => {
  const user = userEvent.setup();
  const original = vi.mocked(invoke).getMockImplementation()!;
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    const result = await original(command, args);
    const request = (args as { request?: GeneratorSearchRequest }).request;
    return command === "start_equipment_search" && request?.sort?.length
      ? {
          ...(result as GeneratorPage),
          order: {
            requested: true,
            applied: false,
            reason: "This order needs more work than a search may do.",
          },
        }
      : result;
  });
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const order = await openOrder(user);
  await user.click(order.getByRole("button", { name: "Add sort" }));
  await user.click(order.getByRole("button", { name: "Apply order" }));
  expect(await screen.findByTestId("order-not-applied")).toHaveTextContent(
    "needs more work",
  );
  // Pages and variants are then asked for in the order the listing really has: the default one.
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() =>
    expect(calls("get_equipment_search_page")).toHaveLength(1),
  );
  expect(lastRequest().sort).toEqual([]);
  expect(screen.queryByTestId("sort-profiles-note")).toBeNull();
});

generatorInspectorTests("Equipment", {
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
