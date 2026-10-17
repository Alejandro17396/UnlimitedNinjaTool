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
  const request = structuredClone(lastRequest());
  const commands = vi.mocked(invoke).mock.calls.length;
  await user.click(screen.getByRole("button", { name: "Español" }));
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
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Equipment Candidate source" }),
    "ALL",
  );
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row).length).toBeGreaterThan(0));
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
  await user.selectOptions(
    screen.getByRole("combobox", { name: "Equipment Candidate source" }),
    "C:7",
  );
  await screen.findByText(/Nothing can be searched from this source/);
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
  const previous = cards().map((c) => c.textContent);
  await user.click(find());
  await screen.findByText("Maximum in current pool: 120%");
  expect(cards().map((c) => c.textContent)).toEqual(previous);
  expect(calls("start_equipment_search")).toHaveLength(1);
  await user.type(screen.getByLabelText("Value 1"), "1");
  expect(screen.getByText("Maximum in current pool: 120%")).toBeVisible();
  await user.click(compositionBox("6"));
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
/** A loadout whose ids carry `n`, so a cursor or a selection can be told apart. */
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
/**
 * What Rust resolved for one piece of a variant: its own stats at its exact stage and the state of
 * the 2/4/6-piece bonuses of its set given how many pieces of the set this variant holds.
 */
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
      text: { stage } as never,
    },
    {
      set_id: "equipment_set:yin_yang",
      set_name: "Yin-Yang",
      threshold: 2,
      support: "FULL",
      text: { stage: "BASE" } as never,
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

/**
 * Combination `n` holds profiles `n * 100 + p`. A profile's key carries that code in its first
 * total, so the variants request can name the profile back; its representative is result
 * `n * 100 + p` and its concrete variants are results `10000 * n + 100 * p + k`.
 */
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
/**
 * The variants of profile `n.p` are `10000 n + 100 p + k` (k counted from 1 in listing order). A
 * variant's stage and set progress depend on k, so what is shown can be told apart: stages cycle
 * `R2, R1, BASE`, and even variants are 4 + 2 (four pieces of Izanami) while odd ones are 2 + 2 + 2.
 */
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

/** What a search or page command asks the fake Rust for: page `page` of a ranking of the query. */
interface SearchAsk {
  query: GeneratorQuery;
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
let generate: (request: SearchAsk) => Promise<GeneratorPage>;
let listVariants: (request: VariantsRequest) => Promise<VariantsPage>;
const builderEvaluation = {
  previews: [],
  equipped: [],
  complete: false,
  active_bonuses: [],
  summary: [],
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
/** Every search and page request sent to Rust, in order. */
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
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  await user.click(within(pageNav(row)).getByRole("button", { name: "Next" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent("Showing 5–8"),
  );
  await user.click(
    within(row.getByRole("listitem", { name: "Variant 6" })).getByRole(
      "button",
      { name: "Add to Compare" },
    ),
  );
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
  await user.type(screen.getByLabelText("Value 1"), value);
  await user.click(
    screen.getByRole("button", { name: "Generate combinations" }),
  );
}
const cards = () =>
  screen.queryAllByRole("listitem", { name: /^Combination \d+$/ });
const profileRows = (card: HTMLElement) =>
  within(card).queryAllByRole("listitem", { name: /^Stage profile \d+$/ });
const variantRequests = () =>
  calls("list_equipment_profile_variants").map(
    (c) => (c[1] as { request: VariantsRequest }).request,
  );
/** Opens the stage profiles of card `c`, then the concrete variants of its profile `p`. */
async function openProfile(
  user: ReturnType<typeof userEvent.setup>,
  c: number,
  p: number,
) {
  const card = cards()[c];
  if (
    within(card)
      .getByRole("button", { name: /stage profiles$/ })
      .getAttribute("aria-expanded") === "false"
  )
    await user.click(
      within(card).getByRole("button", { name: "Show stage profiles" }),
    );
  const selected = () =>
    Number(profileRows(card)[0].getAttribute("aria-label")!.split(" ").at(-1));
  while (selected() < p + 1)
    await user.click(
      within(card).getAllByRole("button", { name: "Next profile" })[0],
    );
  while (selected() > p + 1)
    await user.click(
      within(card).getAllByRole("button", { name: "Previous profile" })[0],
    );
  const row = profileRows(card)[0];
  const toggle = within(row).getByRole("button", {
    name: /concrete variants$/,
  });
  if (toggle.getAttribute("aria-expanded") === "false")
    await user.click(toggle);
  return within(row);
}

it("explains the search, its pool, the three levels and that nothing is ranked", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  expect(screen.getByTestId("pool-scope")).toHaveTextContent(
    "the whole catalogue — 56 pieces at their recorded stages, 352,947 possible loadouts",
  );
  expect(screen.getByText(/no ranking or best build/)).toBeInTheDocument();
  // Nothing runs until the user asks.
  expect(calls("generate_equipment_loadouts")).toHaveLength(0);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  // The three levels are named, not merged into one ambiguous word.
  const levels = screen.getByText(/^Three levels:/);
  expect(levels).toHaveTextContent("structural combination");
  expect(levels).toHaveTextContent("stage profiles");
  expect(levels).toHaveTextContent("concrete variants");
});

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

it("shows one card per structural combination with its sets and its profile and variant counts", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const first = within(cards()[0]);
  // Only the structure: composition, sets and pieces per set, never a stage.
  expect(first.getByText("2 + 2 + 2")).toBeInTheDocument();
  expect(
    first.getByText("Iron Will ×2 · Izanami ×2 · Yin-Yang ×2"),
  ).toBeInTheDocument();
  expect(first.getByTestId("combination-counts")).toHaveTextContent(
    "3 stage profiles · 9 concrete variants",
  );
  // No pieces and no profile are listed until the user goes deeper.
  expect(first.queryAllByText(/^Izanami ·/)).toHaveLength(0);
  expect(profileRows(cards()[0])).toHaveLength(0);
  expect(
    first.getByRole("button", { name: "Show stage profiles" }),
  ).toHaveAttribute("aria-expanded", "false");
  // The total is the ranking's; the page names each level separately.
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "5 Structural Combinations",
  );
  expect(screen.getByTestId("page-counts")).toHaveTextContent(
    "On this page: 6 stage profiles · 18 concrete variants",
  );
});

it("says 'at least' when a scan reached its limit and uses singular forms", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf(
      [
        combinationOf(1, [profileOf(1, 1, { count: 1 })]),
        combinationOf(
          2,
          [
            profileOf(2, 1, { count: 30000, complete: false }),
            profileOf(2, 2, { count: 5, complete: false }),
          ],
          { complete: false, variant_count: 30005 },
        ),
      ],
      {},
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
    "At least 2 stage profiles · at least 30,005 concrete variants",
  );
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "2 Structural Combinations",
  );
  expect(screen.getByTestId("page-counts")).toHaveTextContent(
    "On this page: at least 3 stage profiles · at least 30,006 concrete variants",
  );
  expect(screen.getByText(/reached its limit/)).toBeInTheDocument();
});

it("opens and closes the stage profiles of a combination", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const card = within(cards()[0]);
  await user.click(card.getByRole("button", { name: "Show stage profiles" }));
  expect(
    card.getByRole("button", { name: "Hide stage profiles" }),
  ).toHaveAttribute("aria-expanded", "true");
  expect(profileRows(cards()[0])).toHaveLength(1);
  expect(
    card.getByText(/None is hidden because another looks better/),
  ).toBeVisible();
  // The other combination stays closed.
  expect(profileRows(cards()[1])).toHaveLength(0);
  await user.click(card.getByRole("button", { name: "Hide stage profiles" }));
  expect(profileRows(cards()[0])).toHaveLength(0);
  // Opening a combination asks Rust for nothing: the profiles were already in the page.
  expect(searchRequests()).toHaveLength(1);
  expect(variantRequests()).toHaveLength(0);
});

it("presents each stage profile with its effective bonuses, criterion totals and variant count", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await user.click(
    within(cards()[0]).getByRole("button", { name: "Show stage profiles" }),
  );
  const base = within(profileRows(cards()[0])[0]);
  // What tells the profiles apart: the effective stage of each active bonus (from Rust)...
  expect(base.getByText("Izanami 2-piece · BASE")).toBeInTheDocument();

  expect(base.getAllByText("Yin-Yang 2-piece · BASE")).toHaveLength(1);
  // ...the totals of the criteria with their contributions...
  expect(base.getByText("Attack")).toBeInTheDocument();
  expect(base.getByText("+50%")).toBeInTheDocument();
  expect(base.getByText(">= 50%")).toBeInTheDocument();
  await user.click(base.getByText("1 contributions"));
  expect(base.getByText(/Izanami 2-piece bonus/)).toBeVisible();
  // ...and how many concrete variants each one stands for.
  expect(base.getByTestId("profile-variants")).toHaveTextContent(
    "3 concrete variants",
  );
  const r1 = await openProfile(user, 0, 1);
  expect(r1.getByText("Izanami 2-piece · R1")).toBeInTheDocument();
  expect(r1.getByTestId("profile-variants")).toHaveTextContent(
    "5 concrete variants",
  );
  const single = await openProfile(user, 0, 2);
  expect(single.getByText("Izanami 2-piece · R2")).toBeInTheDocument();
  expect(single.getByTestId("profile-variants")).toHaveTextContent(
    "1 concrete variant",
  );
  // Nothing here ranks, scores or recommends.
  expect(
    within(
      screen.getByRole("region", { name: "Generated combinations" }),
    ).queryByText(/best|score|recommended|preferred/i),
  ).not.toBeInTheDocument();
  // No concrete variant is on screen yet.
  expect(base.queryAllByText(/^Izanami ·/)).toHaveLength(0);
});

it("states when the variants of a profile trade stats off", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf([
      combinationOf(1, [
        profileOf(1, 1, {
          count: 7,
          representative_is_dominant: false,
          has_tradeoffs: true,
        }),
        profileOf(1, 2, { count: 4 }),
      ]),
    ]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(1));
  await user.click(
    within(cards()[0]).getByRole("button", { name: "Show stage profiles" }),
  );
  const trade = within(profileRows(cards()[0])[0]);
  expect(
    trade.getByText(
      /trade stats off against each other: none is better in every stat/,
    ),
  ).toBeInTheDocument();
  const plain = await openProfile(user, 0, 1);
  expect(plain.queryByText(/trade stats off/)).not.toBeInTheDocument();
});

it("shows only one profile, starts at 1, preserves Rust order and disables both boundaries", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf([
      combinationOf(
        1,
        Array.from({ length: 23 }, (_, i) => profileOf(1, i + 1, { count: 2 })),
      ),
    ]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(1));
  const card = within(cards()[0]);
  await user.click(card.getByRole("button", { name: "Show stage profiles" }));
  const nav = within(
    card.getAllByRole("navigation", { name: "Stage profile navigation" })[0],
  );
  expect(nav.getByText("Profile 1 of 23")).toBeInTheDocument();
  expect(nav.getByRole("button", { name: "Previous profile" })).toBeDisabled();
  for (let i = 2; i <= 23; i++) {
    await user.click(nav.getByRole("button", { name: "Next profile" }));
    expect(profileRows(cards()[0])).toHaveLength(1);
    expect(profileRows(cards()[0])[0]).toHaveAccessibleName(
      `Stage profile ${i}`,
    );
    expect(nav.getByText(`Profile ${i} of 23`)).toBeInTheDocument();
  }
  expect(nav.getByRole("button", { name: "Next profile" })).toBeDisabled();
  await user.click(nav.getByRole("button", { name: "Previous profile" }));
  expect(nav.getByText("Profile 22 of 23")).toBeInTheDocument();
  await user.click(card.getByRole("button", { name: "Hide stage profiles" }));
  expect(profileRows(cards()[0])).toHaveLength(0);
  await user.click(card.getByRole("button", { name: "Show stage profiles" }));
  expect(profileRows(cards()[0])[0]).toHaveAccessibleName("Stage profile 22");
  expect(variantRequests()).toHaveLength(0);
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
  expect(screen.getAllByText("Page 1 of 3")).toHaveLength(2);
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
  expect(screen.getAllByText("Page 2 of 3")).toHaveLength(2);
  expect(screen.getByTestId("combinations-range")).toHaveTextContent(
    "Showing 3–4 of 5",
  );
  await user.click(screen.getAllByRole("button", { name: "Next" })[0]);
  await waitFor(() => expect(cards()[0]).toHaveAccessibleName("Combination 5"));
  expect(cards()).toHaveLength(1);
  expect(screen.getAllByText("Page 3 of 3")).toHaveLength(2);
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
  expect(screen.getAllByText("Page 1 of 3")).toHaveLength(2);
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
  expect(screen.getAllByText("Page 1 of 3")).toHaveLength(2);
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
  expect(screen.getAllByText("Page 2 of 3")).toHaveLength(2);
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
  expect(screen.getAllByText("Page 1 of 3")).toHaveLength(2);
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

it("lists the combinations and the profiles in the order Rust answered, re-sorting nothing", async () => {
  const user = userEvent.setup();
  // Deliberately not sorted by anything the screen could compute: labels, counts and totals are
  // in an arbitrary order, and the screen must keep exactly the order it received.
  const shaped = (n: number, label: string, profiles: StageProfile[]) =>
    combinationOf(n, profiles, { composition_label: label });
  generate = async () =>
    pageOf([
      shaped(1, "4 + 2", [
        profileOf(1, 7, { count: 1 }),
        profileOf(1, 2, { count: 9 }),
        profileOf(1, 5, { count: 4 }),
      ]),
      shaped(2, "6", [profileOf(2, 1)]),
      shaped(3, "2 + 2 + 2", [profileOf(3, 1)]),
    ]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(3));
  expect(
    cards().map(
      (c) => within(c).getByText(/^(4 \+ 2|6|2 \+ 2 \+ 2)$/).textContent,
    ),
  ).toEqual(["4 + 2", "6", "2 + 2 + 2"]);
  await user.click(
    within(cards()[0]).getByRole("button", { name: "Show stage profiles" }),
  );
  // Profile 1 is the one Rust listed first (1 variant), then 9, then 4: neither by count nor by
  // code; the numbers follow the position in the answer.
  const shown = [];
  for (let i = 0; i < 3; i++) {
    const row = await openProfile(user, 0, i);
    shown.push(row.getByTestId("profile-variants").textContent);
    expect(profileRows(cards()[0])).toHaveLength(1);
    expect(profileRows(cards()[0])[0]).toHaveAccessibleName(
      `Stage profile ${i + 1}`,
    );
  }
  expect(shown).toEqual([
    "1 concrete variant",
    "9 concrete variants",
    "4 concrete variants",
  ]);
});

it("says how each level is ordered, without calling any result best", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  // Combinations: the criteria, then a fixed key; progression does not apply to them.
  const combinationsOrder = screen.getByTestId("combinations-order");
  expect(combinationsOrder).toHaveTextContent(
    "ordered by your criteria, in the order you defined them",
  );
  expect(combinationsOrder).toHaveTextContent(
    "stages and reincarnations never order combinations",
  );
  // Profiles and variants: the criteria, then progression where it applies.
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  expect(screen.getByTestId("profiles-order")).toHaveTextContent(
    "Ordered by your criteria; ties use progression",
  );
  expect(
    row.getByText(/^Ordered by your criteria; ties use progression/),
  ).toBeVisible();
  // None of the words the review rules out anywhere in the results.
  const results = screen.getByRole("region", {
    name: "Generated combinations",
  });
  expect(results.textContent).not.toMatch(
    /\b(best|strongest|optimal|recommended)\b/i,
  );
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

const variantRows = (scope: ReturnType<typeof within>): HTMLElement[] =>
  scope.queryAllByRole("listitem", { name: /^Variant \d+$/ });
const pageNav = (scope: ReturnType<typeof within>) =>
  scope.getByRole("navigation", { name: "Concrete variants pages" });

it("compacts only an inspected combination and summarizes the first canonical profile's requested totals", async () => {
  const user = userEvent.setup();
  const first = profileOf(1, 7, { count: 3 });
  first.representative.criteria[0].calculated_text = "+61%";
  const second = profileOf(1, 2, { count: 9 });
  second.representative.criteria[0].calculated_text = "+99%";
  generate = async () =>
    pageOf([combinationOf(1, [first, second]), combinationOf(2)]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const card = within(cards()[0]);
  const summary = within(card.getByTestId("first-profile-criteria"));
  expect(summary.getByText("Attack")).toBeInTheDocument();
  expect(summary.getByText("+61%")).toBeInTheDocument();
  expect(summary.getByText(">= 50%")).toBeInTheDocument();
  expect(summary.queryByText("+99%")).not.toBeInTheDocument();
  expect(summary.queryByText("HP")).not.toBeInTheDocument();
  expect(summary.queryByText(/contributions/)).not.toBeInTheDocument();
  // Editing the next query never changes the totals returned for the frozen search.
  await user.clear(screen.getByLabelText("Value 1"));
  await user.type(screen.getByLabelText("Value 1"), "80");
  expect(summary.getByText(">= 50%")).toBeInTheDocument();
  await user.click(card.getByRole("button", { name: "Show stage profiles" }));
  expect(card.queryByTestId("first-profile-criteria")).not.toBeInTheDocument();
  expect(card.getByTestId("compact-structure")).toHaveTextContent(
    "Iron Will ×2 · Izanami ×2 · Yin-Yang ×2",
  );
  expect(cards()[0].querySelector(".combination-sets")).toBeNull();
  expect(
    within(cards()[1]).queryByTestId("compact-structure"),
  ).not.toBeInTheDocument();
  expect(
    within(cards()[1]).getByTestId("first-profile-criteria"),
  ).toBeVisible();
  await user.click(card.getAllByRole("button", { name: "Next profile" })[0]);
  expect(
    within(profileRows(cards()[0])[0]).getByText("+99%"),
  ).toBeInTheDocument();
  await user.click(card.getByRole("button", { name: "Hide stage profiles" }));
  expect(
    within(card.getByTestId("first-profile-criteria")).getByText("+61%"),
  ).toBeVisible();
  expect(card.queryByTestId("compact-structure")).not.toBeInTheDocument();
  await user.click(card.getByRole("button", { name: "Show stage profiles" }));
  expect(profileRows(cards()[0])[0]).toHaveAccessibleName("Stage profile 2");
});

it("keeps No contribution and contribution-kind labels in the collapsed requested totals", async () => {
  const user = userEvent.setup();
  const p = profileOf(1, 1);
  p.representative.criteria[0] = {
    ...p.representative.criteria[0],
    stat_id: "stat:hp",
    stat_label: "HP",
    calculated: null,
    calculated_text: null,
    matched: false,
  };
  generate = async () => pageOf([combinationOf(1, [p])]);
  await openGenerator(user);
  await generateWith(user);
  const summary = within(await screen.findByTestId("first-profile-criteria"));
  expect(summary.getByText("No contribution")).toBeInTheDocument();
  expect(summary.getByText(/Percentage points/)).toBeInTheDocument();
});

it("auto-opens only confirmed single variants, reuses previews, and hides/reopens with no N+1 requests", async () => {
  const user = userEvent.setup();
  generate = async () =>
    pageOf([
      combinationOf(1, [profileOf(1, 1, { count: 1 })]),
      combinationOf(2, [profileOf(2, 1, { count: 1, complete: false })], {
        complete: false,
      }),
    ]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(variantRequests()).toHaveLength(0);
  const row = await openProfile(user, 0, 0);
  expect(variantRows(row)).toHaveLength(1);
  expect(row.queryByRole("navigation")).not.toBeInTheDocument();
  await user.click(row.getByRole("button", { name: "Hide concrete variants" }));
  expect(variantRows(row)).toHaveLength(0);
  await user.click(row.getByRole("button", { name: "Show concrete variants" }));
  await user.click(
    row.getByRole("button", {
      name: "Variant 1: Izanami Weapon — contextual preview",
    }),
  );
  expect(
    within(
      await screen.findByRole("region", {
        name: "Variant 1: Izanami Weapon — contextual preview",
      }),
    ).getByText("Izanami · 2/6"),
  ).toBeInTheDocument();
  await user.keyboard("{Escape}");
  expect(variantRequests()).toHaveLength(0);
  await user.click(
    within(cards()[1]).getByRole("button", { name: "Show stage profiles" }),
  );
  const unknown = within(profileRows(cards()[1])[0]);
  expect(
    unknown.getByRole("button", { name: "Show concrete variants" }),
  ).toHaveAttribute("aria-expanded", "false");
  expect(variantRequests()).toHaveLength(0);
  await user.click(
    row.getByRole("button", { name: "Save variant 1 as Loadout" }),
  );
  const dialog = within(await screen.findByRole("dialog"));
  await user.type(dialog.getByRole("textbox"), "Single equipment");
  await user.click(dialog.getByRole("button", { name: "Save" }));
  await waitFor(() =>
    expect(calls("create_saved_equipment_loadout")).toHaveLength(1),
  );
  expect(calls("create_saved_equipment_loadout")[0][1]).toMatchObject({
    loadout: loadoutOf(101),
  });
  await user.click(
    row.getByRole("button", { name: "Open variant 1 in Equipment Builder" }),
  );
  await screen.findByRole("heading", { name: "Equipment Builder" });
  await waitFor(() =>
    expect(calls("evaluate_equipment_build").at(-1)?.[1]).toMatchObject({
      loadout: loadoutOf(101),
    }),
  );
  expect(variantRequests()).toHaveLength(0);
});

it("remembers expansion and variant pages per profile and combination without mixing pending responses", async () => {
  const user = userEvent.setup();
  let release: (page: VariantsPage) => void = () => {};
  listVariants = async (request) => {
    if (
      request.profile.totals[0] === code(1, 1) * 1_000_000 &&
      request.page === 2
    )
      return new Promise((resolve) => {
        release = resolve;
      });
    return serveVariants(40)(request);
  };
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const first = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(first)).toHaveLength(4));
  await user.click(
    within(pageNav(first)).getByRole("button", { name: "Next" }),
  );
  const second = await openProfile(user, 0, 1);
  await waitFor(() => expect(variantRows(second)).toHaveLength(4));
  expect(second.getByTestId("variants-range")).toHaveTextContent(
    "Showing 1–4 of 40",
  );
  release(
    await serveVariants(40)({
      query: lastRequest().query,
      pool: allPool().frozen,
      profile: keyOf(1, 1),
      page: 2,
      limit: 4,
    }),
  );
  await waitFor(() =>
    expect(variantRows(second)[0].getAttribute("aria-label")).toBe("Variant 1"),
  );
  expect(
    second.getByRole("button", { name: "Open variant 1 in Equipment Builder" }),
  ).toBeInTheDocument();
  await user.click(
    second.getByRole("button", { name: "Hide concrete variants" }),
  );
  listVariants = serveVariants(40);
  const back = await openProfile(user, 0, 0);
  await waitFor(() =>
    expect(back.getByTestId("variants-range")).toHaveTextContent(
      "Showing 5–8 of 40",
    ),
  );
  await user.click(
    within(cards()[0]).getAllByRole("button", { name: "Next profile" })[0],
  );
  expect(
    within(profileRows(cards()[0])[0]).getByRole("button", {
      name: "Show concrete variants",
    }),
  ).toBeInTheDocument();
  const other = await openProfile(user, 1, 0);
  await waitFor(() =>
    expect(other.getByTestId("variants-range")).toHaveTextContent(
      "Showing 1–4 of 40",
    ),
  );
});

it("replaces profiles and variant pages without deliberate scroll or focus transfer", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(13);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  const scrollTo = vi.spyOn(window, "scrollTo");
  const elementScroll = vi.fn();
  const previousScroll = HTMLElement.prototype.scrollIntoView;
  HTMLElement.prototype.scrollIntoView = elementScroll;
  const pagers = [
    pageNav(row),
    ...within(cards()[0]).getAllByRole("navigation", {
      name: "Stage profile navigation",
    }),
  ];
  const focus = pagers.map((p) => vi.spyOn(p, "focus"));
  try {
    const variants = within(pageNav(row));
    const next = variants.getByRole("button", { name: "Next" });
    await user.click(next);
    await waitFor(() =>
      expect(row.getByTestId("variants-range")).toHaveTextContent(
        "Showing 5–8",
      ),
    );
    expect(next).toHaveFocus();
    const previous = variants.getByRole("button", { name: "Previous" });
    await user.click(previous);
    await waitFor(() =>
      expect(row.getByTestId("variants-range")).toHaveTextContent(
        "Showing 1–4",
      ),
    );
    expect(previous).toHaveFocus();
    const profiles = within(pagers[1]);
    const nextProfile = profiles.getByRole("button", { name: "Next profile" });
    await user.click(nextProfile);
    expect(nextProfile).toHaveFocus();
    const previousProfile = profiles.getByRole("button", {
      name: "Previous profile",
    });
    await user.click(previousProfile);
    expect(previousProfile).toHaveFocus();
    expect(scrollTo).not.toHaveBeenCalled();
    expect(elementScroll).not.toHaveBeenCalled();
    focus.forEach((spy) => expect(spy).not.toHaveBeenCalled());
  } finally {
    scrollTo.mockRestore();
    focus.forEach((spy) => spy.mockRestore());
    HTMLElement.prototype.scrollIntoView = previousScroll;
  }
});

it("goes from a combination to a profile to its concrete variants, one level at a time", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(4050);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  // Level 1 -> 2: the profiles of the second combination; no variant is asked for yet.
  await user.click(
    within(cards()[1]).getByRole("button", { name: "Show stage profiles" }),
  );
  expect(variantRequests()).toHaveLength(0);
  // Level 2 -> 3: the first four concrete variants of profile 2.
  const row = await openProfile(user, 1, 1);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  // The request names the frozen query, the profile's key unchanged, the page and its size.
  expect(variantRequests()).toEqual([
    {
      query: expect.objectContaining({
        match_mode: "ALL",
        compositions: [[6], [4, 2], [2, 2, 2]],
      }),
      sort: [],
      profile: keyOf(2, 2),
      page: 1,
      limit: 4,
      pool: { type: "ALL" },
    },
  ]);
  expect(row.getByTestId("variants-range")).toHaveTextContent(
    "Showing 1–4 of 4,050",
  );
  expect(variantRows(row).map((r) => r.getAttribute("aria-label"))).toEqual([
    "Variant 1",
    "Variant 2",
    "Variant 3",
    "Variant 4",
  ]);
  // Each variant shows its six exact pieces.
  expect(within(variantRows(row)[0]).getAllByText(/^Izanami ·/)).toHaveLength(
    6,
  );
  // No variant of another profile was asked for.
  expect(variantRequests()).toHaveLength(1);
  await user.click(row.getByRole("button", { name: "Hide concrete variants" }));
  expect(variantRows(row)).toHaveLength(0);
});

it("no longer accumulates variants: there is no Load more variants, only pages that replace each other", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(4050);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  expect(
    screen.queryByRole("button", { name: /Load more variants/ }),
  ).not.toBeInTheDocument();
  const nav = within(pageNav(row));
  // The page indicator and the totals: page 1 of 1,013, 4,050 concrete variants.
  expect(nav.getByText("Page 1 of 1,013")).toBeInTheDocument();
  expect(row.getByTestId("variants-range")).toHaveTextContent(
    "Showing 1–4 of 4,050",
  );
  expect(nav.getByRole("button", { name: "Previous" })).toBeDisabled();
  expect(nav.getByRole("button", { name: "First" })).toBeDisabled();
  // Next replaces the four rows; they never pile up.
  await user.click(nav.getByRole("button", { name: "Next" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent(
      "Showing 5–8 of 4,050",
    ),
  );
  expect(variantRows(row)).toHaveLength(4);
  expect(variantRows(row).map((r) => r.getAttribute("aria-label"))).toEqual([
    "Variant 5",
    "Variant 6",
    "Variant 7",
    "Variant 8",
  ]);
  expect(nav.getByText("Page 2 of 1,013")).toBeInTheDocument();
  expect(variantRequests().map((r) => r.page)).toEqual([1, 2]);
  // Previous goes back; Last and First jump without rendering a button per page.
  await user.click(nav.getByRole("button", { name: "Previous" }));
  await waitFor(() =>
    expect(nav.getByText("Page 1 of 1,013")).toBeInTheDocument(),
  );
  await user.click(nav.getByRole("button", { name: "Last" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent(
      "Showing 4,049–4,050 of 4,050",
    ),
  );
  expect(variantRows(row)).toHaveLength(2);
  expect(nav.getByRole("button", { name: "Next" })).toBeDisabled();
  expect(nav.getByRole("button", { name: "Last" })).toBeDisabled();
  expect(within(pageNav(row)).getAllByRole("button")).toHaveLength(4);
  await user.click(nav.getByRole("button", { name: "First" }));
  await waitFor(() =>
    expect(nav.getByText("Page 1 of 1,013")).toBeInTheDocument(),
  );
  expect(variantRows(row)).toHaveLength(4);
});

it("shows the variants in exactly the order Rust answered", async () => {
  const user = userEvent.setup();
  // A listing whose stages are not monotonic: whatever Rust lists first is shown first.
  const stagesInOrder = ["BASE", "R2", "R1", "R2"];
  listVariants = async (request) => ({
    ...(await serveVariants(30)(request)),
    variants: stagesInOrder.map((stage, i) => resultOf(500 + i, stage)),
  });
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  const shown = variantRows(row).map(
    (r) =>
      within(r)
        .getAllByText(/^Izanami ·/)[0]
        .querySelector(".tag")!.textContent,
  );
  expect(shown).toEqual(stagesInOrder);
  // The wording explains a listing order and never calls anything the best.
  expect(row.getByText(/A listing order, not a verdict/)).toBeInTheDocument();
  expect(
    row.getByText(
      /Ordered by your criteria; ties use progression: more pieces/,
    ),
  ).toBeInTheDocument();
  expect(
    within(
      screen.getByRole("region", { name: "Generated combinations" }),
    ).queryByText(/best|strongest|optimal|recommended/i),
  ).not.toBeInTheDocument();
});

it("says 'at least' and disables Last when the variant count is not exact", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(1000, false);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  expect(row.getByTestId("variants-range")).toHaveTextContent(
    "Showing 1–4 of at least 1,000",
  );
  const nav = within(pageNav(row));
  expect(nav.getByText("Page 1 of at least 250")).toBeInTheDocument();
  expect(nav.getByRole("button", { name: "Last" })).toBeDisabled();
  expect(nav.getByRole("button", { name: "Next" })).toBeEnabled();
});

it("a profile whose variants fit in one page shows them without navigation", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(4);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  expect(row.getByTestId("variants-range")).toHaveTextContent(
    "Showing 1–4 of 4",
  );
  expect(
    row.queryByRole("navigation", { name: "Concrete variants pages" }),
  ).not.toBeInTheDocument();
});

it("starts every profile on page 1 and every new search from scratch", async () => {
  const user = userEvent.setup();
  const totals: Record<string, number> = {};
  listVariants = (request) => {
    const id = request.profile.totals[0]! / 1_000_000;
    return serveVariants(totals[id] ?? 4050)(request);
  };
  totals[code(1, 2)] = 20;
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  // A profile with thousands of variants, taken to a late page...
  const big = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(big)).toHaveLength(4));
  await user.click(within(pageNav(big)).getByRole("button", { name: "Last" }));
  await waitFor(() =>
    expect(
      within(pageNav(big)).getByText("Page 1,013 of 1,013"),
    ).toBeInTheDocument(),
  );
  // ...does not leave another profile on "Page 1,013": it starts on page 1 of its own 4 pages.
  const small = await openProfile(user, 0, 1);
  await waitFor(() => expect(variantRows(small)).toHaveLength(4));
  expect(within(pageNav(small)).getByText("Page 1 of 5")).toBeInTheDocument();
  expect(variantRequests().at(-1)).toMatchObject({
    profile: keyOf(1, 2),
    page: 1,
  });
  // A new generation forgets every page and everything that was open.
  await user.click(
    screen.getByRole("button", { name: "Generate combinations" }),
  );
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(profileRows(cards()[0])).toHaveLength(0);
  const again = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(again)).toHaveLength(4));
  expect(
    within(pageNav(again)).getByText("Page 1 of 1,013"),
  ).toBeInTheDocument();
});

it("previews a piece of a variant with its exact stats, set and bonus states", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  const before = vi.mocked(invoke).mock.calls.length;
  // Variant 1 (odd: 2 + 2 + 2, Izanami at 2 pieces, stage R1): hover its first piece.
  await user.hover(
    screen.getAllByRole("button", {
      name: "Variant 1: Izanami Weapon — contextual preview",
    })[0],
  );
  const panel = await screen.findByRole("region", {
    name: "Variant 1: Izanami Weapon — contextual preview",
  });
  const preview = within(panel);
  expect(preview.getByText("Izanami Weapon")).toBeInTheDocument();
  expect(preview.getByText("R1")).toBeInTheDocument();
  // Direct stats of that piece at its exact stage.
  expect(preview.getByText("Piece contribution")).toBeInTheDocument();
  expect(preview.getByText("Physical Attack")).toBeInTheDocument();
  expect(preview.getByText("+86500")).toBeInTheDocument();
  // The set and how far this variant takes it.
  expect(preview.getByText("Izanami · 2/6")).toBeInTheDocument();
  // Active in green, not reached in grey: the Equipment Builder's own states and classes.
  const two = preview.getByRole("region", { name: "2-piece bonus" });
  expect(two).toHaveClass("state-active");
  expect(within(two).getByText("ACTIVE")).toBeInTheDocument();
  expect(within(two).getByText("Active bonus · R1")).toBeInTheDocument();
  expect(
    within(two).getByText(/Izanami 2-piece effect at R1/),
  ).toBeInTheDocument();
  const four = preview.getByRole("region", { name: "4-piece bonus" });
  expect(four).toHaveClass("state-incomplete");
  expect(within(four).getByText("INCOMPLETE")).toBeInTheDocument();
  expect(
    within(four).getByText("Needs 2 more Izanami pieces"),
  ).toBeInTheDocument();
  expect(preview.getByRole("region", { name: "6-piece bonus" })).toHaveClass(
    "state-incomplete",
  );
  // Previewing asks Rust for nothing: it is what came with the variant.
  expect(vi.mocked(invoke).mock.calls.length).toBe(before);
});

it("previews each variant against its own loadout, not the profile's", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  // Variant 2 is a 4 + 2 (four Izanami pieces, stage BASE): the 4-piece bonus is active there.
  await user.click(
    row.getByRole("button", {
      name: "Variant 2: Izanami Armor — contextual preview",
    }),
  );
  const panel = await screen.findByRole("region", {
    name: "Variant 2: Izanami Armor — contextual preview",
  });
  const preview = within(panel);
  expect(preview.getByText("Izanami · 4/6")).toBeInTheDocument();
  expect(preview.getByRole("region", { name: "4-piece bonus" })).toHaveClass(
    "state-active",
  );
  expect(preview.getByRole("region", { name: "6-piece bonus" })).toHaveClass(
    "state-incomplete",
  );
  expect(preview.getByText("BASE")).toBeInTheDocument();
  // Clicking pins it; Escape closes it.
  await user.keyboard("{Escape}");
  await waitFor(() =>
    expect(
      screen.queryByRole("region", {
        name: "Variant 2: Izanami Armor — contextual preview",
      }),
    ).not.toBeInTheDocument(),
  );
});

it("opens the chosen variant in the Equipment Builder as a copy and keeps what was open when coming back", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(4050);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 1, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  await user.click(within(pageNav(row)).getByRole("button", { name: "Next" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent("Showing 5–8"),
  );
  // Variant 9 of profile 2.1: its exact six selections go to the builder.
  await user.click(
    row.getByRole("button", { name: "Open variant 6 in Equipment Builder" }),
  );
  await screen.findByRole("heading", { name: "Equipment Builder" });
  await waitFor(() =>
    expect(calls("evaluate_equipment_build")).not.toHaveLength(0),
  );
  expect(
    (
      calls("evaluate_equipment_build").at(-1)![1] as {
        loadout: EquipmentLoadout;
      }
    ).loadout,
  ).toEqual(loadoutOf(10000 * 2 + 100 * 1 + 6));
  // Back in the generator: criteria, combinations, the open combination, the open profile and the
  // page of variants are all where they were (and the page is asked for again).
  await user.click(screen.getByRole("button", { name: "Equipment Generator" }));
  await screen.findByTestId("pool-scope");
  expect(cards()).toHaveLength(2);
  expect(screen.getByLabelText("Value 1")).toHaveValue(50);
  expect(profileRows(cards()[1])).toHaveLength(1);
  const back = within(profileRows(cards()[1])[0]);
  await waitFor(() =>
    expect(back.getByTestId("variants-range")).toHaveTextContent(
      "Showing 5–8 of 4,050",
    ),
  );
  expect(variantRequests().at(-1)).toMatchObject({ page: 2 });
  // Nothing was regenerated by the round trip.
  expect(searchRequests()).toHaveLength(1);
});

it("asks before replacing a different loadout of the Equipment Builder", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  const backToGenerator = async () => {
    await user.click(
      screen.getByRole("button", { name: "Equipment Generator" }),
    );
    await screen.findByTestId("pool-scope");
  };
  const again = () => within(profileRows(cards()[0])[0]);
  await user.click(
    row.getByRole("button", { name: "Open variant 1 in Equipment Builder" }),
  );
  await screen.findByRole("heading", { name: "Equipment Builder" });
  await backToGenerator();
  // The same loadout is not a replacement: no question.
  await waitFor(() => expect(variantRows(again())).toHaveLength(4));
  await user.click(
    again().getByRole("button", {
      name: "Open variant 1 in Equipment Builder",
    }),
  );
  await screen.findByRole("heading", { name: "Equipment Builder" });
  await backToGenerator();
  // A different one is confirmed first, and cancelling leaves everything as it was.
  await waitFor(() => expect(variantRows(again())).toHaveLength(4));
  await user.click(
    again().getByRole("button", {
      name: "Open variant 2 in Equipment Builder",
    }),
  );
  const dialog = await screen.findByRole("alertdialog", {
    name: "Replace the Equipment Builder loadout?",
  });
  await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
  expect(
    screen.queryByRole("heading", { name: "Equipment Builder" }),
  ).not.toBeInTheDocument();
  await user.click(
    again().getByRole("button", {
      name: "Open variant 2 in Equipment Builder",
    }),
  );
  await user.click(
    within(
      await screen.findByRole("alertdialog", {
        name: "Replace the Equipment Builder loadout?",
      }),
    ).getByRole("button", { name: "Replace and open" }),
  );
  await screen.findByRole("heading", { name: "Equipment Builder" });
  await waitFor(() =>
    expect(
      (
        calls("evaluate_equipment_build").at(-1)![1] as {
          loadout: EquipmentLoadout;
        }
      ).loadout,
    ).toEqual(loadoutOf(10000 + 100 + 2)),
  );
});

it("saves a variant as a Saved Loadout through the existing command", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  await user.click(
    row.getByRole("button", { name: "Save variant 3 as Loadout" }),
  );
  const dialog = await screen.findByRole("dialog", {
    name: "Save current loadout",
  });
  await user.type(within(dialog).getByLabelText("Name"), "  Attack 50  ");
  await user.click(within(dialog).getByRole("button", { name: "Save" }));
  expect(
    await row.findByText("Saved “Attack 50” to Saved Loadouts."),
  ).toBeInTheDocument();
  expect(calls("create_saved_equipment_loadout")).toEqual([
    [
      "create_saved_equipment_loadout",
      { name: "Attack 50", loadout: loadoutOf(10000 + 100 + 3) },
    ],
  ]);
  // Saving never touched the search or the builder.
  expect(calls("evaluate_equipment_build")).toHaveLength(0);
});

it("keeps the dialog and shows the error when a Saved Loadout is refused", async () => {
  const user = userEvent.setup();
  const invokeMock = vi.mocked(invoke);
  const original = invokeMock.getMockImplementation()!;
  invokeMock.mockImplementation(async (command, args) => {
    if (command === "create_saved_equipment_loadout")
      throw { code: "INVALID_NAME", message: "too long" };
    return original(command, args);
  });
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  await user.click(
    row.getByRole("button", { name: "Save variant 1 as Loadout" }),
  );
  const dialog = await screen.findByRole("dialog", {
    name: "Save current loadout",
  });
  await user.type(within(dialog).getByLabelText("Name"), "x");
  await user.click(within(dialog).getByRole("button", { name: "Save" }));
  expect(await within(dialog).findByRole("alert")).toHaveTextContent(
    "too long",
  );
  expect(screen.getByRole("dialog")).toBeInTheDocument();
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
/** Rust offers every composition of the pool; the standard ones come first, as in its listing. */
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
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(lastRequest().query.compositions).toEqual([[6], [4, 2], [2, 2, 2]]);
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

it("keeps 4 + 2 and 2 + 2 + 2 as different combinations, each with its own label", async () => {
  const user = userEvent.setup();
  const fourTwo = combinationOf(2, undefined, {
    composition_label: "4 + 2",
    sets: [
      { set_id: "equipment_set:izanami", set_name: "Izanami", pieces: 4 },
      { set_id: "equipment_set:yin_yang", set_name: "Yin-Yang", pieces: 2 },
    ],
  });
  generate = async () => pageOf([combinationOf(1), fourTwo]);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(within(cards()[0]).getByText("2 + 2 + 2")).toBeInTheDocument();
  expect(
    within(cards()[1]).getByText("Izanami ×4 · Yin-Yang ×2"),
  ).toBeInTheDocument();
  expect(within(cards()[1]).getByText("4 + 2")).toBeInTheDocument();
});

it("lists the profiles and variants that Rust answered and never the ones it did not", async () => {
  const user = userEvent.setup();
  // A filtered query: only two of the four profiles of the combination satisfy it.
  generate = async () =>
    pageOf([
      combinationOf(1, [
        profileOf(1, 2, { count: 21 }),
        profileOf(1, 4, { count: 1 }),
      ]),
    ]);
  await openGenerator(user);
  await generateWith(user, "32.5");
  await waitFor(() => expect(cards()).toHaveLength(1));
  expect(
    within(cards()[0]).getByTestId("combination-counts"),
  ).toHaveTextContent("2 stage profiles · 22 concrete variants");
  await user.click(
    within(cards()[0]).getByRole("button", { name: "Show stage profiles" }),
  );
  expect(profileRows(cards()[0])).toHaveLength(1);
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
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  await user.click(within(pageNav(row)).getByRole("button", { name: "Next" }));
  expect(
    await row.findByText(/Invalid stage profile: stale/),
  ).toBeInTheDocument();
  await user.click(row.getByRole("button", { name: "Retry" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent(
      "Showing 5–8 of 40",
    ),
  );
  expect(variantRequests().map((r) => r.page)).toEqual([1, 2, 2]);
});

it("falls back to the last page when the page asked for no longer exists", async () => {
  const user = userEvent.setup();
  let total = 40;
  listVariants = (request) => serveVariants(total)(request);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(4));
  await user.click(within(pageNav(row)).getByRole("button", { name: "Last" }));
  await waitFor(() =>
    expect(within(pageNav(row)).getByText("Page 10 of 10")).toBeInTheDocument(),
  );
  // The answer now has fewer variants: page 10 is beyond the end.
  total = 20;
  await user.click(row.getByRole("button", { name: "Hide concrete variants" }));
  await user.click(row.getByRole("button", { name: "Show concrete variants" }));
  await waitFor(() =>
    expect(within(pageNav(row)).getByText("Page 5 of 5")).toBeInTheDocument(),
  );
  expect(variantRows(row)).toHaveLength(4);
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
  await user.type(screen.getByLabelText("Value 1"), "9");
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
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row).length).toBeGreaterThan(0));
  expect(variantRequests()[0].sort).toEqual([defenseLowestDesc]);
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

it("shows what the order reads next to the totals of a combination and its profiles", async () => {
  const user = userEvent.setup();
  generate = async (request) => {
    const page = await serve(5)(request);
    for (const c of page.combinations)
      for (const p of c.profiles)
        p.representative.sort_values = [
          { label: "Defense Lowest", text: "+35%" },
        ];
    return page;
  };
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const first = within(
    within(cards()[0]).getByTestId("first-profile-criteria"),
  );
  expect(first.getByText("Defense Lowest")).toBeInTheDocument();
  expect(first.getByText("+35%")).toBeInTheDocument();
  const row = await openProfile(user, 0, 0);
  expect(
    row.getByRole("list", { name: "Values used by the order" }),
  ).toBeInTheDocument();
});
