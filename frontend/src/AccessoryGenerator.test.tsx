import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import App from "./App";
import type {
  AccessoryGeneratedCombination,
  AccessoryGeneratedLoadout,
  AccessoryGeneratorOptions,
  AccessoryGeneratorPage,
  AccessoryGeneratorRequest,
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
const indexOf = (cursor: AccessoryLoadout | null | undefined) =>
  cursor ? Number(cursor.headband!.piece_id.split("_").pop()) : 0;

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
  representative: resultOf(code(n, p), stage),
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
  combinations,
  counts: {
    combinations: combinations.length,
    profiles: combinations.reduce((sum, c) => sum + c.profile_count, 0),
    variants: combinations.reduce((sum, c) => sum + c.variant_count, 0),
    complete: combinations.every((c) => c.complete),
  },
  next_cursor: null,
  has_more: false,
  order_complete: true,
  stats: stats(),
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
const serve = (total: number) => async (request: AccessoryGeneratorRequest) => {
  const start = indexOf(request.cursor);
  const end = Math.min(start + (request.limit ?? 2), total);
  const more = end < total;
  return pageOf(
    Array.from({ length: end - start }, (_, i) => combinationOf(start + i + 1)),
    { next_cursor: more ? loadoutOf(end) : null, has_more: more },
  );
};
let generate: (
  request: AccessoryGeneratorRequest,
) => Promise<AccessoryGeneratorPage>;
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
  generate = serve(5);
  listVariants = serveVariants(5);
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "get_accessory_generator_options") return options;
    if (command === "generate_accessory_loadouts")
      return generate((args as { request: AccessoryGeneratorRequest }).request);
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
    throw new Error(String(command));
  });
});
const calls = (command: string) =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === command);
const lastRequest = () =>
  (
    calls("generate_accessory_loadouts").at(-1)![1] as {
      request: AccessoryGeneratorRequest;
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
  scope.getByRole("navigation", { name: "Concrete variants pages" });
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
  const row = profileRows(card)[p];
  const toggle = within(row).getByRole("button", {
    name: /concrete variants$/,
  });
  if (toggle.getAttribute("aria-expanded") === "false")
    await user.click(toggle);
  return within(row);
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
  expect(calls("generate_accessory_loadouts")).toHaveLength(0);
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
    cursor: null,
    limit: 2,
  });
  await user.click(
    within(source).getByRole("radio", { name: /Total accessory contribution/ }),
  );
  await user.click(
    within(relevance).getByRole("radio", {
      name: /Every set used must contribute/,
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
    screen.getByText(
      /Total accessory contribution · Every set used must contribute/,
    ),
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
    "2 structural combinations · 6 stage profiles · 18 concrete variants",
  );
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

it("presents each stage profile with the stage of every pair bonus, the totals and the variant count", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await user.click(
    within(cards()[0]).getByRole("button", { name: "Show stage profiles" }),
  );
  expect(profileRows(cards()[0])).toHaveLength(3);
  const [base, r1, single] = profileRows(cards()[0]).map((r) => within(r));
  for (const family of ["Force", "Chakra", "Agility", "Power"]) {
    expect(
      base.getByText(new RegExp(`^${family} · Izanami · BASE$`)),
    ).toBeInTheDocument();
    expect(
      r1.getByText(new RegExp(`^${family} · Izanami · R1$`)),
    ).toBeInTheDocument();
  }
  expect(base.getByText("Full Set · Izanami · BASE")).toBeInTheDocument();
  expect(base.getByText("+55%")).toBeInTheDocument();
  expect(base.getByText(">= 50%")).toBeInTheDocument();
  await user.click(base.getByText("1 contributions"));
  expect(base.getByText(/Izanami Force pair/)).toBeVisible();
  expect(base.getByTestId("profile-variants")).toHaveTextContent(
    "3 concrete variants",
  );
  expect(r1.getByTestId("profile-variants")).toHaveTextContent(
    "5 concrete variants",
  );
  expect(single.getByTestId("profile-variants")).toHaveTextContent(
    "1 concrete variant",
  );
  const results = screen.getByRole("region", {
    name: "Generated combinations",
  });
  expect(results.textContent).not.toMatch(
    /\b(best|strongest|optimal|recommended)\b/i,
  );
  // The profiles list needs no request: it came with the page.
  expect(variantRequests()).toHaveLength(0);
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
  const note = screen.getByTestId("order-partial");
  expect(note).toHaveTextContent("combinations may be missing");
  expect(note).toHaveTextContent("partial and not final");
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

it("loads more combinations from the cursor and adds the counts Rust reported", async () => {
  const user = userEvent.setup();
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await user.click(screen.getByRole("button", { name: "Load more" }));
  await waitFor(() => expect(cards()).toHaveLength(4));
  expect(lastRequest().cursor).toEqual(loadoutOf(2));
  expect(screen.getByTestId("result-counts")).toHaveTextContent(
    "4 structural combinations · 12 stage profiles · 36 concrete variants",
  );
  await user.click(screen.getByRole("button", { name: "Load more" }));
  await waitFor(() => expect(cards()).toHaveLength(5));
  expect(screen.getByText("The whole pool was searched.")).toBeInTheDocument();
  expect(
    screen.queryByRole("button", { name: "Load more" }),
  ).not.toBeInTheDocument();
});

it("reports a failure with its code and retries from where it stopped", async () => {
  const user = userEvent.setup();
  let fail = true;
  generate = async (request) => {
    if (fail && request.cursor) {
      fail = false;
      throw { code: "INVALID_CURSOR", message: "moved" };
    }
    return serve(5)(request);
  };
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  await user.click(screen.getByRole("button", { name: "Load more" }));
  expect(
    await screen.findByText("The search can no longer be continued: moved"),
  ).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Retry" }));
  await waitFor(() => expect(cards()).toHaveLength(4));
});

it("goes from a combination to a profile to its concrete variants, six to a page", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(4050);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 1, 1);
  await waitFor(() => expect(variantRows(row)).toHaveLength(6));
  expect(variantRequests()).toEqual([
    {
      query: expect.objectContaining({
        match_mode: "ALL",
        source: "SET_BONUSES",
        relevance: "ANY_VALID",
      }),
      profile: keyOf(2, 2),
      page: 1,
      limit: 6,
    },
  ]);
  expect(row.getByTestId("variants-range")).toHaveTextContent(
    "Showing 1–6 of 4,050",
  );
  const nav = within(pageNav(row));
  expect(nav.getByText("Page 1 of 675")).toBeInTheDocument();
  await user.click(nav.getByRole("button", { name: "Next" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent(
      "Showing 7–12 of 4,050",
    ),
  );
  await user.click(nav.getByRole("button", { name: "Last" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent(
      "Showing 4,045–4,050 of 4,050",
    ),
  );
  expect(variantRequests().map((r) => r.page)).toEqual([1, 2, 675]);
  expect(
    screen.queryByRole("button", { name: /Load more variants/ }),
  ).not.toBeInTheDocument();
});

it("shows each variant as the Accessory Builder's four pair blocks with their Rust status", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(6));
  const first = within(variantRows(row)[0]);
  // Four pair blocks in game order, each active with its set and stage, two pieces each.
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
  // Order Rust gave: stages R1, BASE, R1 ... never re-sorted here.
  expect(
    variantRows(row).map(
      (r) =>
        within(r)
          .getAllByText(/^Izanami ·/)[0]
          .querySelector(".tag")!.textContent,
    ),
  ).toEqual(["BASE", "R1", "R1", "BASE", "R1", "R1"]);
  expect(row.getByText(/A listing order, not a verdict/)).toBeInTheDocument();
});

it("previews a piece of a variant with Rust's resolution of that exact loadout", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(6));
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

it("opens the chosen variant in the Accessory Builder as a copy and keeps the generator when coming back", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(4050);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 1, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(6));
  await user.click(within(pageNav(row)).getByRole("button", { name: "Next" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent("Showing 7–12"),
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
      "Showing 7–12 of 4,050",
    ),
  );
  expect(calls("generate_accessory_loadouts")).toHaveLength(1);
});

it("asks before replacing a different loadout of the Accessory Builder", async () => {
  const user = userEvent.setup();
  listVariants = serveVariants(40);
  await openGenerator(user);
  await generateWith(user);
  await waitFor(() => expect(cards()).toHaveLength(2));
  const row = await openProfile(user, 0, 0);
  await waitFor(() => expect(variantRows(row)).toHaveLength(6));
  await user.click(
    row.getByRole("button", { name: "Open variant 1 in Accessory Builder" }),
  );
  await screen.findByRole("heading", { name: "Accessory Builder" });
  await user.click(screen.getByRole("button", { name: "Accessory Generator" }));
  await screen.findByTestId("pool-scope");
  const again = () => within(profileRows(cards()[0])[0]);
  await waitFor(() => expect(variantRows(again())).toHaveLength(6));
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
  await waitFor(() => expect(variantRows(row)).toHaveLength(6));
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
  await waitFor(() => expect(variantRows(row)).toHaveLength(5));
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
  await waitFor(() => expect(variantRows(row)).toHaveLength(6));
  await user.click(within(pageNav(row)).getByRole("button", { name: "Next" }));
  expect(
    await row.findByText(/Invalid stage profile: stale/),
  ).toBeInTheDocument();
  await user.click(row.getByRole("button", { name: "Retry" }));
  await waitFor(() =>
    expect(row.getByTestId("variants-range")).toHaveTextContent(
      "Showing 7–12 of 40",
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
