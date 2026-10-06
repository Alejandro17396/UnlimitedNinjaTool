import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App";
import type {
  AccessoryFilterResult,
  NinjaFilterOptions,
  NinjaFilterResult,
  NinjaMatch,
  SemanticOptions,
  SemanticResult,
  SemanticSetMatch,
  Summary,
} from "./api";
import { Collections } from "./Collections";
import type { CandidateEntity, Collection } from "./collectionsApi";
import { useFilterSession } from "./libraryFilters";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));
vi.mock("./Media", () => ({
  Media: ({ name }: { name: string }) => <span>{name} portrait</span>,
}));

// Library and Collections advanced filtering. Rust decides every match; these tests check what is
// asked (the typed query), how the answer is intersected with the list, what survives navigation
// and that a Collection is never altered by a filter.

const ninja = (
  id: string,
  name: string,
  role: string,
  combat: string,
): Summary => ({
  id: `ninja:${id}`,
  name,
  role: role[0] + role.slice(1).toLowerCase(),
  role_code: role,
  combat_type: combat[0] + combat.slice(1).toLowerCase(),
  combat_type_code: combat,
  portrait_id: null,
});
const ninjas = [
  ninja("natsu", "Natsu Dragneel", "ASSAULTER", "NINJUTSU"),
  ninja("nezuko", "Kamado Nezuko", "SUPPORT", "TAIJUTSU"),
  ninja("guard", "Iron Guard", "VANGUARD", "FUSION"),
  ninja("sage", "Sage Support", "SUPPORT", "GENJUTSU"),
];
const kind = { id: "ADD_PERCENT_POINTS|ADDITIVE", label: "Points", unit: "%" };
const ninjaOptions: NinjaFilterOptions = {
  attributes: [{ code: "FORCE", label: "Force" }],
  targets: [
    {
      id: "SELF",
      side: "SELF",
      nature: null,
      label: "Self",
      stat_ids: ["stat:attack", "stat:control_resistance"],
    },
    {
      id: "ALLY:FIRE",
      side: "ALLY",
      nature: "FIRE",
      label: "Allies · Fire",
      stat_ids: ["stat:defense"],
    },
    {
      id: "ENEMY",
      side: "ENEMY",
      nature: null,
      label: "All enemies",
      stat_ids: ["stat:attack"],
    },
  ],
  stages: [{ stage: "BASE", label: "No awakening" }],
  stats: [
    { stat_id: "stat:attack", label: "Attack", kinds: [kind] },
    {
      stat_id: "stat:control_resistance",
      label: "Control Resistance",
      kinds: [kind],
    },
    { stat_id: "stat:defense", label: "Defense", kinds: [kind] },
  ],
};
const ninjaMatch = (id: string, name: string): NinjaMatch => ({
  ninja_id: `ninja:${id}`,
  ninja_name: name,
  attributes: [],
  stages: [
    {
      stage: "BASE",
      stage_label: "No awakening",
      unexpressed_effects: 0,
      effects: [
        {
          target_id: "SELF",
          target_label: "Self",
          stat_id: "stat:control_resistance",
          stat_label: "Control Resistance",
          kind_id: kind.id,
          kind_label: kind.label,
          comparator: "GT",
          comparator_symbol: ">",
          required_text: "0%",
          calculated_text: "12%",
          matched: true,
          contributions: [],
        },
      ],
    },
  ],
});
const ninjaResult = (matches: NinjaMatch[]): NinjaFilterResult => ({
  evaluated_ninjas: ninjas.length,
  unevaluable_ninjas: 0,
  matches,
});

const semanticStat = (id: string, label: string) => ({
  stat_id: id,
  label,
  kinds: [kind],
});
const equipmentOptions: SemanticOptions = {
  scopes: [2, 4, 6].map((n) => ({
    id: String(n),
    label: `${n}-piece`,
    short_label: `${n}-piece`,
    unit: "set",
    aggregation: n > 2,
    projection: false,
  })),
  stages: [
    { stage: "BASE", label: "BASE" },
    { stage: "R1", label: "R1" },
    { stage: "R2", label: "R2" },
  ],
  stats: [semanticStat("stat:attack", "Attack")],
};
const accessoryOptions: SemanticOptions = {
  scopes: [
    {
      id: "FORCE",
      label: "Force pair",
      short_label: "Force",
      unit: "pair",
      aggregation: false,
      projection: true,
    },
    {
      id: "CHAKRA",
      label: "Chakra pair",
      short_label: "Chakra",
      unit: "pair",
      aggregation: false,
      projection: true,
    },
  ],
  stages: equipmentOptions.stages,
  stats: [semanticStat("stat:attack", "Attack")],
};
const setMatch = (id: string, name: string, stages: string[]) =>
  ({
    set_id: id,
    set_name: name,
    stages: stages.map((stage) => ({
      stage,
      stage_label: stage,
      criteria: [],
      ignored_effects: 0,
    })),
  }) as SemanticSetMatch;
const equipmentRows = [
  { id: "equipment_set:izanami", name: "Izanami" },
  { id: "equipment_set:iron_will", name: "Iron Will" },
  { id: "equipment_set:yin_yang", name: "Yin-Yang" },
];
const accessoryRows = [
  { id: "accessory_set:senju", name: "Senju" },
  { id: "accessory_set:uchiha", name: "Uchiha" },
  { id: "accessory_set:hyuga", name: "Hyuga" },
];

let answerNinjas: () => Promise<NinjaFilterResult> | NinjaFilterResult;
let answerEquipment: () => SemanticResult;
let answerAccessories: () => AccessoryFilterResult;
let collection: Collection;
const calls = (name: string) =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === name);
const argsOf = (name: string) =>
  calls(name).at(-1)?.[1] as Record<string, unknown>;

beforeEach(() => {
  answerNinjas = () => ninjaResult([]);
  answerEquipment = () => ({
    scope: "6",
    aggregation: "CUMULATIVE",
    evaluated_sets: 3,
    matches: [],
  });
  answerAccessories = () => ({ groups: [], candidates: [] });
  collection = {
    id: 1,
    domain: "EQUIPMENT",
    name: "Current",
    created_at: "",
    updated_at: "",
    member_count: 1,
    usable_count: 1,
    members: [
      {
        content_id: "equipment_set:izanami",
        name: "Izanami",
        portrait_id: null,
        stage_policy: { type: "ALL_REGISTERED_STAGES" },
        registered_stages: ["BASE", "R1", "R2"],
        usable_stages: ["BASE", "R1", "R2"],
        status: "USABLE",
        issue: null,
        candidate_count: 3,
      },
    ],
  };
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    const a = (args ?? {}) as Record<string, unknown>;
    switch (command) {
      case "list_ninjas":
        return ninjas;
      case "list_equipment_sets":
        return equipmentRows;
      case "list_accessory_sets":
        return accessoryRows;
      case "get_ninja_filter_options":
        return ninjaOptions;
      case "filter_ninjas":
        return answerNinjas();
      case "get_equipment_semantic_options":
        return equipmentOptions;
      case "filter_equipment_sets":
        return answerEquipment();
      case "get_accessory_semantic_options":
        return accessoryOptions;
      case "filter_accessory_sets":
        return answerAccessories();
      case "list_collections":
        return structuredClone(
          [collection].filter((c) => c.domain === a.domain),
        );
      case "list_collection_candidates":
        return a.domain === "NINJA" ? ninjaCandidates : equipmentCandidates;
      case "add_collection_member":
        return collection;
    }
    return {
      id: "x",
      name: "Selected",
      sections: [],
      assets: [],
      player: {
        variants: [],
        facts: [],
        prose: [],
        pieces: [],
        bonuses: [],
        effects: [],
      },
    };
  });
});

const ninjaCandidates: CandidateEntity[] = ninjas.map((n) => ({
  content_id: n.id,
  name: n.name,
  portrait_id: null,
  detail: `${n.role} · ${n.combat_type}`,
  role_code: n.role_code ?? null,
  combat_type_code: n.combat_type_code ?? null,
  stages: [],
}));
const equipmentCandidates: CandidateEntity[] = equipmentRows.map((r) => ({
  content_id: r.id,
  name: r.name,
  portrait_id: null,
  detail: "6 pieces",
  role_code: null,
  combat_type_code: null,
  stages: ["BASE", "R1", "R2"],
}));

type User = ReturnType<typeof userEvent.setup>;
async function goTo(user: User, name: RegExp) {
  await user.click(
    within(screen.getByRole("navigation", { name: /library/i })).getByRole(
      "button",
      { name },
    ),
  );
}
const library = (name: string) => screen.getByRole("region", { name });

async function applyNinjaEffect(
  user: User,
  stat: string,
  options: { family?: string; toggle?: string[] } = {},
) {
  await user.click(screen.getByRole("button", { name: /^Advanced filters/ }));
  await user.click(
    await screen.findByRole("button", { name: "Add static effect" }),
  );
  if (options.family)
    await user.selectOptions(screen.getByLabelText("Target 1"), options.family);
  for (const label of options.toggle ?? [])
    await user.click(screen.getByRole("checkbox", { name: label }));
  await user.selectOptions(screen.getByLabelText("Stat 1"), stat);
  // "Any amount" is the shortcut for a sign test: > 0 to increase, < 0 to reduce.
  await user.selectOptions(screen.getByLabelText("Amount 1"), "ANY");
  await user.click(screen.getByRole("button", { name: "Apply filters" }));
}

describe("Library / Ninjas", () => {
  it("combines name, Role and Combat Type (typed codes, Fusion included) and clears every filter at once", async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByRole("button", { name: /Natsu Dragneel/ });
    const role = screen.getByLabelText("Role");
    const combat = screen.getByLabelText("Combat type");
    expect(
      within(combat).getByRole("option", { name: "Fusion" }),
    ).toBeInTheDocument();
    await user.selectOptions(role, "SUPPORT");
    expect(library("Ninjas")).toHaveTextContent("2 results");
    await user.selectOptions(combat, "GENJUTSU");
    expect(library("Ninjas")).toHaveTextContent("1 results");
    expect(screen.getByRole("button", { name: /Sage Support/ })).toBeVisible();
    // Fusion has its own value and filters by itself.
    await user.selectOptions(role, "");
    await user.selectOptions(combat, "FUSION");
    expect(screen.getByRole("button", { name: /Iron Guard/ })).toBeVisible();
    expect(library("Ninjas")).toHaveTextContent("1 results");
    // Name and facets restrict the list together.
    await user.selectOptions(combat, "");
    await user.selectOptions(role, "SUPPORT");
    await user.type(screen.getByRole("searchbox"), "kamado");
    expect(library("Ninjas")).toHaveTextContent("1 results");
    // One action removes every criterion; the name search is its own field.
    await user.click(
      screen.getByRole("button", { name: "Clear all filters · 1" }),
    );
    expect(role).toHaveValue("");
    expect(
      screen.queryByRole("button", { name: /Clear all filters/ }),
    ).toBeNull();
    expect(library("Ninjas")).toHaveTextContent("1 results");
    await user.clear(screen.getByRole("searchbox"));
    expect(library("Ninjas")).toHaveTextContent("4 results");
  });

  it("asks for a static effect on its target, treats any amount as > 0 and waits for Rust's answer", async () => {
    let release!: (r: NinjaFilterResult) => void;
    answerNinjas = () => new Promise((resolve) => (release = resolve));
    const user = userEvent.setup();
    render(<App />);
    await screen.findByRole("button", { name: /Natsu Dragneel/ });
    await applyNinjaEffect(user, "Control Resistance");
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(1));
    expect(argsOf("filter_ninjas")).toEqual({
      query: {
        stage: null,
        match_mode: "ALL",
        attributes: [],
        effects: [
          {
            target: { side: "SELF", nature: null },
            stat_id: "stat:control_resistance",
            kind: null,
            comparator: "GT",
            value: 0,
          },
        ],
      },
    });
    // Unanswered: the list is not shown as if nothing had been filtered.
    expect(screen.getByText("Applying filters…")).toBeVisible();
    expect(screen.queryByRole("button", { name: /Natsu Dragneel/ })).toBeNull();
    release(
      ninjaResult([
        ninjaMatch("nezuko", "Kamado Nezuko"),
        ninjaMatch("sage", "Sage Support"),
      ]),
    );
    expect(
      await screen.findByRole("button", { name: /Kamado Nezuko/ }),
    ).toBeVisible();
    expect(screen.queryByRole("button", { name: /Natsu Dragneel/ })).toBeNull();
    expect(library("Ninjas")).toHaveTextContent("2 results");
    // What it gives, as Rust computed it.
    expect(screen.getAllByText(/Self · Control Resistance 12%/)).toHaveLength(
      2,
    );
    expect(
      screen.getByText("Self · Increase Control Resistance (any amount)"),
    ).toBeVisible();
    // The advanced result is ANDed with the simple filters.
    await user.selectOptions(screen.getByLabelText("Role"), "ASSAULTER");
    expect(library("Ninjas")).toHaveTextContent("0 results");
  });

  it("targets allies of a Nature and, for enemies, any amount asks for a reduction (< 0)", async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByRole("button", { name: /Natsu Dragneel/ });
    await applyNinjaEffect(user, "Defense", {
      family: "ALLY",
    });
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(1));
    expect(
      (argsOf("filter_ninjas").query as { effects: unknown[] }).effects,
    ).toEqual([
      {
        target: { side: "ALLY", nature: "FIRE" },
        stat_id: "stat:defense",
        kind: null,
        comparator: "GT",
        value: 0,
      },
    ]);
    await user.click(
      screen.getByRole("button", { name: /Edit filters|Advanced filters/ }),
    );
    await user.click(
      await screen.findByRole("button", { name: "Add static effect" }),
    );
    await user.selectOptions(screen.getByLabelText("Target 2"), "ENEMY");
    await user.selectOptions(screen.getByLabelText("Amount 2"), "ANY");
    await user.click(screen.getByRole("button", { name: "Apply filters" }));
    await waitFor(() => expect(calls("filter_ninjas")).toHaveLength(2));
    expect(
      (argsOf("filter_ninjas").query as { effects: { comparator: string }[] })
        .effects[1],
    ).toMatchObject({
      target: { side: "ENEMY", nature: null },
      comparator: "LT",
      value: 0,
    });
  });

  it("keeps the filters while the user navigates and writes nothing to disk", async () => {
    answerNinjas = () => ninjaResult([ninjaMatch("nezuko", "Kamado Nezuko")]);
    const user = userEvent.setup();
    render(<App />);
    await screen.findByRole("button", { name: /Natsu Dragneel/ });
    await user.selectOptions(screen.getByLabelText("Role"), "SUPPORT");
    await applyNinjaEffect(user, "Control Resistance");
    await screen.findByText("Self · Increase Control Resistance (any amount)");
    expect(library("Ninjas")).toHaveTextContent("1 results");

    await goTo(user, /Equipment/);
    await screen.findByRole("button", { name: /Izanami/ });
    // The Equipment list has its own, empty, filters.
    expect(
      screen.queryByText("Self · Increase Control Resistance (any amount)"),
    ).not.toBeInTheDocument();
    await goTo(user, /Ninjas/);
    expect(
      await screen.findByText(
        "Self · Increase Control Resistance (any amount)",
      ),
    ).toBeVisible();
    expect(screen.getByLabelText("Role")).toHaveValue("SUPPORT");
    expect(
      await screen.findByRole("button", { name: /Kamado Nezuko/ }),
    ).toBeVisible();
    expect(library("Ninjas")).toHaveTextContent("1 results");
    expect(
      vi
        .mocked(invoke)
        .mock.calls.some((c) =>
          /save|collection|user_data/i.test(String(c[0])),
        ),
    ).toBe(false);

    await user.click(
      screen.getByRole("button", { name: "Clear all filters · 2" }),
    );
    expect(library("Ninjas")).toHaveTextContent("4 results");
    expect(
      screen.queryByText("Self · Increase Control Resistance (any amount)"),
    ).toBeNull();
  });
});

describe("Library / Equipment", () => {
  it("sends the Builder's query, lists only the matching sets with their stages and explains the match", async () => {
    answerEquipment = () => ({
      scope: "6",
      aggregation: "CUMULATIVE",
      evaluated_sets: 3,
      matches: [
        setMatch("equipment_set:izanami", "Izanami", ["R1", "R2"]),
        setMatch("equipment_set:iron_will", "Iron Will", ["BASE"]),
      ],
    });
    const user = userEvent.setup();
    render(<App />);
    await goTo(user, /Equipment/);
    await screen.findByRole("button", { name: /Yin-Yang/ });
    await user.click(screen.getByRole("button", { name: "Advanced filters" }));
    await user.selectOptions(await screen.findByLabelText("Scope"), "6");
    await user.type(screen.getByLabelText("Value 1"), "10");
    await user.click(screen.getByRole("button", { name: "Apply" }));
    await waitFor(() => expect(calls("filter_equipment_sets")).toHaveLength(1));
    expect(argsOf("filter_equipment_sets")).toEqual({
      query: {
        threshold: 6,
        aggregation: "CUMULATIVE",
        stage: null,
        match_mode: "ALL",
        criteria: [
          {
            stat_id: "stat:attack",
            kind: null,
            comparator: "GTE",
            value: 10,
          },
        ],
      },
    });
    expect(await screen.findByText("Matches at R1, R2")).toBeVisible();
    expect(screen.getByText("Matches at BASE")).toBeVisible();
    expect(screen.queryByRole("button", { name: /Yin-Yang/ })).toBeNull();
    expect(library("Equipment")).toHaveTextContent("2 results");
    // Name and filter restrict the list together.
    await user.type(screen.getByRole("searchbox"), "iron");
    expect(library("Equipment")).toHaveTextContent("1 results");
    await user.clear(screen.getByRole("searchbox"));
    // Selecting a result shows why it matches, without touching anything else.
    await user.click(screen.getByRole("button", { name: /Izanami/ }));
    expect(await screen.findByText("Why it matches")).toBeVisible();
    await user.click(
      screen.getByRole("button", { name: "Clear all filters · 1" }),
    );
    expect(library("Equipment")).toHaveTextContent("3 results");
  });
});

describe("Library / Accessories", () => {
  it("unites the groups (a set is listed when any group matches) and hides the pieces projection", async () => {
    const group = (scope: string, label: string, matches: SemanticSetMatch[]) =>
      ({
        scope,
        scope_label: `${label} pair`,
        short_label: label,
        unit: "pair",
        aggregation: "BONUS_ONLY",
        projection: "ENTIRE_MATCHING_SET",
        evaluated_sets: 3,
        matches: matches.map((m) => ({ ...m, piece_ids: [] })),
      }) as AccessoryFilterResult["groups"][number];
    answerAccessories = () => ({
      groups: [
        group("FORCE", "Force", [
          setMatch("accessory_set:senju", "Senju", ["R1"]),
        ]),
        group("CHAKRA", "Chakra", [
          setMatch("accessory_set:uchiha", "Uchiha", ["BASE", "R2"]),
        ]),
      ],
      candidates: [],
    });
    const user = userEvent.setup();
    render(<App />);
    await goTo(user, /Accessories/);
    await screen.findByRole("button", { name: /Hyuga/ });
    // Without a filter there is nothing to explain.
    await user.click(screen.getByRole("button", { name: /Hyuga/ }));
    expect(screen.queryByText("Why it matches")).toBeNull();
    await user.click(screen.getByRole("button", { name: "Advanced filters" }));
    await user.click(
      await screen.findByRole("button", { name: "+ Force pair" }),
    );
    await user.click(screen.getByRole("button", { name: "+ Chakra pair" }));
    expect(screen.queryByLabelText("Results")).toBeNull();
    await user.type(screen.getByLabelText("Force Value 1"), "5");
    await user.type(screen.getByLabelText("Chakra Value 1"), "7");
    await user.click(screen.getByRole("button", { name: "Apply" }));
    await waitFor(() => expect(calls("filter_accessory_sets")).toHaveLength(1));
    const query = argsOf("filter_accessory_sets").query as {
      groups: { scope: string; projection: string }[];
    };
    expect(query.groups.map((g) => [g.scope, g.projection])).toEqual([
      ["FORCE", "ENTIRE_MATCHING_SET"],
      ["CHAKRA", "ENTIRE_MATCHING_SET"],
    ]);
    // Union, exactly as in the Builder: Senju (Force) and Uchiha (Chakra) are listed, Hyuga is not.
    expect(await screen.findByRole("button", { name: /Senju/ })).toBeVisible();
    expect(screen.getByRole("button", { name: /Uchiha/ })).toBeVisible();
    expect(screen.queryByRole("button", { name: /Hyuga/ })).toBeNull();
    expect(screen.getByText("Force: R1")).toBeVisible();
    expect(screen.getByText("Chakra: BASE, R2")).toBeVisible();
    expect(library("Accessories")).toHaveTextContent("2 results");
  });
});

describe("Collections candidates", () => {
  function Harness() {
    const filters = useFilterSession();
    const [shown, setShown] = useState(true);
    return (
      <>
        <button onClick={() => setShown((s) => !s)}>toggle</button>
        {shown && <Collections filters={filters} />}
      </>
    );
  }
  async function openCurrent(user: User) {
    await user.click(screen.getByRole("tab", { name: "Equipment" }));
    await user.click(await screen.findByRole("button", { name: /Current/ }));
    await screen.findByRole("button", { name: "Add Iron Will" });
  }

  it("narrows only the candidates, keeps members and the stage policy intact, and survives leaving the view", async () => {
    answerEquipment = () => ({
      scope: "6",
      aggregation: "CUMULATIVE",
      evaluated_sets: 3,
      matches: [
        setMatch("equipment_set:iron_will", "Iron Will", ["BASE", "R2"]),
      ],
    });
    const user = userEvent.setup();
    render(<Harness />);
    await openCurrent(user);
    await user.click(screen.getByRole("button", { name: "Advanced filters" }));
    await user.type(await screen.findByLabelText("Value 1"), "5");
    await user.click(screen.getByRole("button", { name: "Apply" }));
    await screen.findByText("Matches at BASE, R2");
    // Candidates: only the match. Members: untouched, even though Izanami does not match.
    expect(screen.getByRole("button", { name: "Add Iron Will" })).toBeVisible();
    expect(screen.queryByRole("button", { name: "Add Yin-Yang" })).toBeNull();
    expect(
      screen.getByRole("button", { name: "Remove Izanami" }),
    ).toBeVisible();
    expect(screen.getByText(/members are never filtered/)).toBeVisible();

    // Leaving and coming back to the view keeps the filter.
    await user.click(screen.getByRole("button", { name: "toggle" }));
    await user.click(screen.getByRole("button", { name: "toggle" }));
    await openCurrent(user);
    expect(screen.queryByRole("button", { name: "Add Yin-Yang" })).toBeNull();
    expect(screen.getByText("Attack >= 5%")).toBeVisible();

    // The stage a filter matched is information: adding uses the policy chosen for adding.
    await user.click(screen.getByRole("button", { name: "Add Iron Will" }));
    await waitFor(() => expect(calls("add_collection_member")).toHaveLength(1));
    expect(argsOf("add_collection_member")).toEqual({
      id: 1,
      member: {
        content_id: "equipment_set:iron_will",
        stage_policy: { type: "ALL_REGISTERED_STAGES" },
      },
    });
    // Filtering writes nothing: no Collection was created, renamed or changed by it.
    expect(
      vi
        .mocked(invoke)
        .mock.calls.some((c) =>
          /^(create|rename|delete|set_collection|remove_collection)/.test(
            String(c[0]),
          ),
        ),
    ).toBe(false);

    await user.click(
      screen.getByRole("button", { name: "Clear all filters · 1" }),
    );
    expect(
      await screen.findByRole("button", { name: "Add Yin-Yang" }),
    ).toBeVisible();
  });

  it("filters Ninja candidates by Role from the typed code", async () => {
    collection = {
      ...collection,
      id: 2,
      domain: "NINJA",
      name: "Tank",
      members: [],
      member_count: 0,
      usable_count: 0,
    };
    const user = userEvent.setup();
    render(<Harness />);
    await user.click(await screen.findByRole("button", { name: /Tank/ }));
    await screen.findByRole("button", { name: "Add Natsu Dragneel" });
    await user.selectOptions(screen.getByLabelText("Role"), "SUPPORT");
    expect(
      screen.queryByRole("button", { name: "Add Natsu Dragneel" }),
    ).toBeNull();
    expect(
      screen.getByRole("button", { name: "Add Kamado Nezuko" }),
    ).toBeVisible();
    await user.click(screen.getByRole("button", { name: "Add Kamado Nezuko" }));
    await waitFor(() => expect(calls("add_collection_member")).toHaveLength(1));
    // A Ninja membership is identity only: the filter that found it is not part of it.
    expect(argsOf("add_collection_member")).toEqual({
      id: 2,
      member: { content_id: "ninja:nezuko", stage_policy: null },
    });
  });
});
