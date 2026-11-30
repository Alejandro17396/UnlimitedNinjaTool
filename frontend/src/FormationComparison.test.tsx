import { useContext, useState } from "react";
import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  ComparisonProvider,
  ComparisonView,
  CompareButton,
} from "./Comparison";
import { ActionsContext } from "./ComparisonActions";
import { emptyFormation, type ManualFormation } from "./api";
import type {
  ComparisonItem,
  ComparisonResponse,
  ComparisonSource,
  Differences,
  FormationContext,
  FormationVisualMember,
  SelectionSnapshot,
  NumericKey,
  NumericDifference,
} from "./comparisonApi";
import { emptyLoadout as emptyEquipment } from "./EquipmentBuilder";
import { emptyAccessoryLoadout as emptyAccessories } from "./AccessoryBuilder";
import { setLocale } from "./i18n";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (s: string) => s,
}));
vi.setConfig({ testTimeout: 15000 });
const call = vi.mocked(invoke);
const identity = { pack_id: "test", pack_version: "1", revision: 1 };
const differences = (): Differences => ({
  numeric: [],
  profiles: [],
  effects: [],
  immunities: [],
  documentation: [],
  components: [],
  bonuses: [],
});
const open = vi.fn();
let decorate = (r: ComparisonResponse) => r;
function formation(): ManualFormation {
  const f = emptyFormation();
  f.members[0] = {
    member_id: 7,
    build: {
      profile: {
        character_id: "ninja:one",
        nature: "FIRE",
        awakening_stage: "BASE",
      },
      equipment: emptyEquipment(),
      accessories: emptyAccessories(),
    },
  };
  f.members[2] = {
    member_id: 12,
    build: {
      profile: {
        character_id: "ninja:two",
        nature: "WATER",
        awakening_stage: "BASE",
      },
      equipment: emptyEquipment(),
      accessories: emptyAccessories(),
    },
  };
  f.next_member_id = 18;
  return f;
}
function capture(source: ComparisonSource): SelectionSnapshot {
  return {
    recipe:
      source.kind === "RECIPE"
        ? structuredClone(source.recipe)
        : { type: "FORMATION_BUILD", formation: formation() },
    catalogue_recipe: null,
    name: source.kind === "RECIPE" ? (source.name ?? "Draft") : "Saved team",
    origin: source.kind === "RECIPE" ? source.origin : "SAVED_FORMATION:1",
    captured_at: "now",
    captured_catalogue: identity,
  };
}
function item(selection: SelectionSnapshot): ComparisonItem {
  if (selection.recipe.type !== "FORMATION_BUILD") throw new Error();
  const visuals: FormationVisualMember[] =
    selection.recipe.formation.members.flatMap((m) =>
      m
        ? [
            {
              member_id: m.member_id,
              name: m.member_id === 7 ? "Provider" : "Receiver",
              character_id: m.build.profile.character_id,
              asset_id: null,
              role: m.member_id === 7 ? "SUPPORT" : "VANGUARD",
              profile: m.build.profile,
            },
          ]
        : [],
    );
  const context: FormationContext = {
    scope: "TALENTS_ONLY",
    complete: true,
    source_registry: [],
    package: [],
    applied: visuals.map((m) => ({
      member_id: m.member_id,
      actor: {
        character_id: m.character_id,
        nature: m.profile.nature,
        role: m.role!,
      },
      complete: true,
      facts: { evaluable: true, numeric: [], immunities: [] },
      direct_received_ledger: [],
      pending_refs: [],
      qualified_terms: [],
    })),
  };
  return {
    selection,
    domain: "FORMATION",
    source_type: "BUILD",
    catalogue: identity,
    equipped: 2,
    total: 4,
    can_open: true,
    builder_recipe: selection.recipe,
    issues: [],
    metadata: { members: visuals },
    formation: context,
    attributes: null,
    documentary: [],
    effect_rows: {},
    bonus_rows: {},
  };
}
function response(
  a: SelectionSnapshot | null,
  b: SelectionSnapshot | null,
): ComparisonResponse {
  return {
    catalogue: identity,
    a: a ? item(a) : null,
    b: b ? item(b) : null,
    stat_labels: {},
    differences: a && b ? differences() : null,
    formation:
      a && b
        ? {
            package: [],
            query: null,
            members: [7, 12].flatMap((a) =>
              [7, 12].map((b) => ({ a, b, differences: differences() })),
            ),
            roster_added: [],
            roster_removed: [],
            package_shared: true,
            applied_changed: true,
          }
        : null,
  };
}
function Controls({ draft }: { draft: ManualFormation }) {
  const actions = useContext(ActionsContext)!;
  return (
    <>
      {(["a", "b"] as const).map((side) => (
        <button
          key={side}
          onClick={() =>
            actions.capture(
              {
                kind: "RECIPE",
                recipe: { type: "FORMATION_BUILD", formation: draft },
                name: `Draft ${side}`,
                origin: "BUILDER",
              },
              side,
            )
          }
        >
          Capture {side}
        </button>
      ))}
      <CompareButton saved={{ domain: "FORMATION", id: 1 }} />
    </>
  );
}
function Harness({
  draft = formation(),
  revision = 1,
}: {
  draft?: ManualFormation;
  revision?: number;
}) {
  const [f, setF] = useState(draft);
  return (
    <ComparisonProvider
      drafts={{
        formation: f,
        equipment: emptyEquipment(),
        accessories: emptyAccessories(),
      }}
      revision={revision}
      onNavigate={() => {}}
      onOpenInBuilder={open}
    >
      <Controls draft={f} />
      <button
        onClick={() =>
          setF((s) => {
            const f = structuredClone(s);
            f.members[0]!.build.profile.nature = "WATER";
            return f;
          })
        }
      >
        Edit Builder
      </button>
      <ComparisonView />
    </ComparisonProvider>
  );
}
beforeEach(() => {
  setLocale("en");
  call.mockReset();
  open.mockReset();
  decorate = (r) => r;
  call.mockImplementation(async (command, args) => {
    if (command === "capture_comparison")
      return capture((args as { source: ComparisonSource }).source);
    if (command === "evaluate_comparison") {
      const r = (
        args as {
          request: { a: SelectionSnapshot | null; b: SelectionSnapshot | null };
        }
      ).request;
      return decorate(response(r.a, r.b));
    }
    if (command === "list_saved_formations")
      return [{ id: 1, name: "Saved team" }];
    if (command === "get_ninja")
      return {
        player: {
          prose: [
            "Talent",
            "Talent Awakening",
            "Normal Attack",
            "Skill",
            "Special",
          ].map((heading) => ({
            heading,
            name: `${heading} source`,
            original: {
              text: `Original ${heading} text`,
              language: "en",
              provenance: "fixture",
            },
            note: null,
          })),
        },
      };
    if (command === "get_resolved_ninja")
      return {
        talent: [
          { label: "Talent · Base" },
          { label: "Talent Awakening R3 · replacement" },
        ],
        removed_groups: [],
        pending_patches: 0,
      };
    return [];
  });
});
async function pair(user: ReturnType<typeof userEvent.setup>) {
  await user.click(screen.getByRole("button", { name: "Capture a" }));
  await waitFor(() =>
    expect(screen.getByRole("button", { name: "Capture b" })).toBeEnabled(),
  );
  await user.click(screen.getByRole("button", { name: "Capture b" }));
  await screen.findByRole("tab", { name: "Members" });
}
it("captures Builder A then edited B without saving and keeps the full immutable recipes", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(screen.getByRole("button", { name: "Capture a" }));
  await user.click(screen.getByRole("button", { name: "Edit Builder" }));
  await user.click(screen.getByRole("button", { name: "Capture b" }));
  await user.click(await screen.findByText("Formation details"));
  const requests = call.mock.calls.filter(([c]) => c === "evaluate_comparison");
  const r = (
    requests.at(-1)![1] as {
      request: { a: SelectionSnapshot; b: SelectionSnapshot };
    }
  ).request;
  expect(r.a.recipe.type).toBe("FORMATION_BUILD");
  if (
    r.a.recipe.type !== "FORMATION_BUILD" ||
    r.b.recipe.type !== "FORMATION_BUILD"
  )
    throw new Error();
  expect(r.a.recipe.formation.members[0]!.build.profile.nature).toBe("FIRE");
  expect(r.b.recipe.formation.members[0]!.build.profile.nature).toBe("WATER");
  expect(r.a.recipe.formation.members[1]).toBeNull();
  expect(r.a.recipe.formation.next_member_id).toBe(18);
  expect(
    call.mock.calls.every(
      ([c]) => !c.includes("save") && !c.includes("update"),
    ),
  ).toBe(true);
  expect(screen.getByText("Package shared · Applied changed")).toBeVisible();
});
it("requires an explicit pair, allows different roles, swaps choices and invalidates replaced capture", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await pair(user);
  await user.click(screen.getByRole("tab", { name: "Members" }));
  expect(screen.getByText(/Choose both members explicitly/)).toBeVisible();
  let a = screen.getByRole("combobox", { name: "Select member A" }),
    b = screen.getByRole("combobox", { name: "Select member B" });
  await user.click(a);
  await user.click(screen.getByRole("option", { name: "Provider" }));
  await user.click(b);
  await user.click(screen.getByRole("option", { name: "Receiver" }));
  expect(
    screen.queryByText(/Choose both members explicitly/),
  ).not.toBeInTheDocument();
  expect(
    screen.queryByRole("option", { name: /Main/ }),
  ).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Swap" }));
  a = screen.getByRole("combobox", { name: "Select member A" });
  b = screen.getByRole("combobox", { name: "Select member B" });
  expect(a).toHaveValue("Receiver");
  expect(b).toHaveValue("Provider");
  await user.click(screen.getByRole("button", { name: "Capture a" }));
  await waitFor(() =>
    expect(
      screen.getByRole("combobox", { name: "Select member A" }),
    ).toHaveValue(""),
  );
  expect(screen.getByRole("combobox", { name: "Select member B" })).toHaveValue(
    "Provider",
  );
});
it("opens the current saved formation by identity even after its name and nature changed", async () => {
  const latest = formation();
  latest.members[0]!.build.profile.nature = "EARTH";
  const base = call.getMockImplementation()!;
  call.mockImplementation(async (command, args, options) => {
    if (command === "load_saved_formation") return latest;
    if (command === "get_saved_formation")
      return { id: 1, name: "Renamed team" };
    return base(command, args, options);
  });
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(screen.getByRole("button", { name: "Add to Compare" }));
  await screen.findByRole("heading", { name: "Saved team" });
  expect(call.mock.calls.find(([c]) => c === "capture_comparison")![1]).toEqual(
    { source: { kind: "SAVED", domain: "FORMATION", id: 1 } },
  );
  const a = screen.getByRole("article", { name: "A Reference" });
  await user.click(within(a).getByRole("button", { name: "Open in Builder" }));
  expect(open).not.toHaveBeenCalled();
  await user.click(
    within(screen.getByRole("alertdialog")).getByRole("button", {
      name: "Open in Builder",
    }),
  );
  expect(call).toHaveBeenCalledWith("load_saved_formation", { id: 1 });
  expect(call).toHaveBeenCalledWith("get_saved_formation", { id: 1 });
  expect(open).toHaveBeenCalledWith(
    { type: "FORMATION_BUILD", formation: latest },
    { id: 1, name: "Renamed team" },
  );
});
it("keeps the comparison open if the saved formation has been deleted", async () => {
  const base = call.getMockImplementation()!;
  call.mockImplementation(async (command, args, options) => {
    if (command === "load_saved_formation")
      throw { code: "NOT_FOUND", message: "Deleted formation" };
    return base(command, args, options);
  });
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(screen.getByRole("button", { name: "Add to Compare" }));
  await user.click(
    await screen.findByRole("button", { name: "Open in Builder" }),
  );
  const dialog = within(screen.getByRole("alertdialog"));
  await user.click(dialog.getByRole("button", { name: "Open in Builder" }));
  expect(await dialog.findByRole("alert")).toHaveTextContent(
    "Deleted formation",
  );
  expect(open).not.toHaveBeenCalled();
  await user.click(dialog.getByRole("button", { name: "Cancel" }));
  expect(screen.getByRole("heading", { name: "Saved team" })).toBeVisible();
});
it("Team, Members and Effects keep the original five formation views accessible", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await pair(user);
  await user.click(screen.getByText("Formation details"));
  for (const name of [
    "Team",
    "Overview",
    "Package / Synergy",
    "Applied Formation",
    "Members",
    "Effects & conditions",
  ])
    expect(screen.getByRole("tab", { name })).toBeVisible();
  await user.click(screen.getByRole("tab", { name: "Applied Formation" }));
  expect(
    screen.getByText(/values are never added across members/),
  ).toBeVisible();
  expect(
    screen.queryByRole("button", {
      name: /Add member|Replace member|Formation Generator/,
    }),
  ).not.toBeInTheDocument();
});

const uxStats = [
  "speed",
  "hp",
  "agility",
  "force",
  "chakra",
  "power",
  "attack",
  "physical_attack",
  "physical_defense",
  "strategy_attack",
  "strategy_defense",
  "unknown_new_stat",
];
const key = (stat: string, recipient = "PACKAGE_RECEIVER"): NumericKey => ({
  stat_id: `stat:${stat}`,
  recipient,
  operation: "ADD_PERCENT_POINTS",
  stacking_rule: "ADDITIVE",
  cap_policy: null,
  qualifiers: { action_metadata: {} },
});

function uxResponse(r: ComparisonResponse): ComparisonResponse {
  if (!r.a || !r.b || !r.formation || !r.differences) return r;
  const source = {
    ninja_id: "ninja:one",
    source_member_id: 7,
    description: "Provider",
    own: false,
    ability: { kind: "TALENT" },
    comparison_basis: "DIRECT",
    target: { side: "ALLY", selection: "ALL", include_self: true },
    original_action: {
      stat_id: "stat:speed",
      operation: "ADD_PERCENT_POINTS",
      value: 118,
    },
    debug_marker: "RAW_DEBUG_ONLY",
  };
  const rows: NumericDifference[] = uxStats.map((stat, i) => ({
    key: key(stat),
    a: {
      state: "APPLIED",
      value: 100 + i,
      parts: [{ value: 100 + i, source }],
    },
    b: {
      state: "APPLIED",
      value: stat === "force" ? 100 + i : 118 + i,
      parts: [{ value: stat === "force" ? 100 + i : 118 + i, source }],
    },
    delta: stat === "force" ? 0 : 18,
    reason: null,
    change: stat === "force" ? "UNCHANGED" : "MODIFIED",
  }));
  r.stat_labels = Object.fromEntries(
    uxStats.map((s) => [
      `stat:${s}`,
      s === "hp"
        ? "HP"
        : s
            .split("_")
            .map((w) => w[0].toUpperCase() + w.slice(1))
            .join(" "),
    ]),
  );
  for (const [item, side] of [
    [r.a, "a"],
    [r.b, "b"],
  ] as const) {
    item.visual_name = `Formation ${side}`;
    item.formation!.applied[0].facts.numeric = rows.map((row) => ({
      key: { ...row.key, recipient: "SELECTED_MEMBER" },
      value: row[side].value!,
      parts: row[side].parts,
    }));
    item.formation!.applied[1].facts.numeric = [];
    item.effect_rows = Object.fromEntries(
      Array.from({ length: 21 }, (_, i) => [
        `effect:${i}`,
        [
          {
            id: `effect:${i}`,
            effect: `Effect ${i}`,
            value: "+20 pp",
            target: "All allies",
            trigger: i % 3 === 0 ? "After skill" : "Always",
            condition: "—",
            duration: "While source is active",
            chance: "—",
            operation: "Add",
            source: "Provider",
            stacking: "Additive",
            cap: "—",
          },
        ],
      ]),
    );
  }
  r.differences.effects = Array.from({ length: 21 }, (_, i) => {
    const fact = {
      lineage: `effect:${i}`,
      label: `Effect ${i}`,
      source,
      semantics: {
        trigger: i % 3 === 0 ? "AFTER_SKILL" : "ALWAYS",
        applied_recipients: ["ninja:one"],
        eligible_candidates: ["ninja:one", "ninja:two"],
      },
      reasons: i % 3 === 1 ? ["RANKING_SELECTOR"] : [],
    };
    return {
      change: i % 2 === 0 ? "UNCHANGED" : "MODIFIED",
      a: fact,
      b: fact,
      changed_fields: [],
    };
  });
  r.formation.package = [
    "FIRE",
    "WATER",
    "EARTH",
    "WIND",
    "THUNDER",
    "NONE",
  ].map((nature) => {
    const profile = {
      query: { nature },
      complete: true,
      valid: true,
      facts: { evaluable: true, numeric: [], immunities: [] },
      residual_terms: [],
    };
    return {
      query: { nature },
      scope: "NATURE_BASELINE",
      control_offense: differences(),
      a: structuredClone(profile),
      b: structuredClone(profile),
      differences: { ...differences(), numeric: structuredClone(rows) },
    };
  });
  const fire = r.formation.package[0];
  fire.a.residual_terms.push({
    contribution_ref: "role-speed",
    source: {
      ...source,
      target: { side: "ALLY", roles: ["SUPPORT"], natures: ["FIRE"] },
    },
    key: key("speed"),
    known_value: 40,
    restrictions: ["role"],
    availability: "QUALIFIED",
    blocks_nature_baseline: false,
  });
  fire.differences.numeric[0].delta = 18;
  fire.differences.numeric[0].reason = null;
  return r;
}
async function uxPair(
  user: ReturnType<typeof userEvent.setup>,
  transform = uxResponse,
) {
  decorate = transform;
  render(<Harness />);
  await pair(user);
  await user.click(screen.getByText("Formation details"));
  // The V1 distribution tests start with all rows visible.
  const only = screen.getByRole("checkbox", { name: "Only differences" });
  if ((only as HTMLInputElement).checked) await user.click(only);
}
const panel = (name: string) => screen.getByRole("tabpanel", { name });

it("equivalent snapshots with different local member ids have no false applied differences", async () => {
  const user = userEvent.setup();
  await uxPair(user, (r) => {
    r = uxResponse(r);
    if (!r.a?.formation || !r.b?.formation || !r.formation) return r;
    r.b.formation.applied = structuredClone(r.a.formation.applied);
    const visuals = r.b.metadata.members as FormationVisualMember[];
    for (const m of r.b.formation.applied) {
      const old = m.member_id;
      m.member_id += 100;
      Object.assign(m.actor, { actor_id: "formation-member:" + m.member_id });
      const visual = visuals.find((v) => v.member_id === old)!;
      visual.member_id = m.member_id;
      for (const fact of m.facts.numeric)
        for (const p of fact.parts) p.source.source_member_id = 107;
    }
    return r;
  });
  await user.click(screen.getByRole("tab", { name: "Applied Formation" }));
  await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
  expect(
    within(panel("Applied Formation")).getByText("No entries for this view."),
  ).toBeVisible();
});
it("shows named opponent traits in the shared inspector", async () => {
  const user = userEvent.setup();
  await uxPair(user);
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  const pkg = panel("Package / Synergy");
  await user.click(
    within(pkg).getByText("Inspect a shared logical profile", {
      selector: "summary",
    }),
  );
  const options = Array.from(
    pkg.querySelectorAll(
      "select option[value=FIRE],select option[value=VANGUARD],select option[value=FEMALE]",
    ),
  );
  expect(options.length).toBeGreaterThanOrEqual(6);
  for (const option of options) expect(option.textContent?.trim()).toBeTruthy();
});

it("Applied navigates one canonical key, supports search, Previous/Next and revalidates Only differences", async () => {
  const user = userEvent.setup();
  await uxPair(user);
  await user.click(screen.getByRole("tab", { name: "Applied Formation" }));
  const applied = panel("Applied Formation");
  const navigator = within(applied).getByRole("navigation", {
    name: "Applied stat navigator",
  });
  const select = within(navigator).getByRole("combobox");
  await user.clear(select);
  await user.type(select, "force");
  await user.click(within(navigator).getByRole("option", { name: "Force" }));
  expect(select).toHaveValue("Force");
  expect(applied.querySelectorAll(".formation-distribution")).toHaveLength(1);
  expect(
    within(navigator).getByRole("button", { name: /Previous/ }),
  ).toBeDisabled();
  await user.click(within(navigator).getByRole("button", { name: /Next/ }));
  expect(select).toHaveValue("Chakra");
  await user.click(within(navigator).getByRole("button", { name: /Previous/ }));
  await user.click(select);
  expect(
    within(navigator)
      .getAllByRole("option")
      .slice(0, 4)
      .map((e) => e.textContent),
  ).toEqual(["Force", "Chakra", "Agility", "Power"]);
  await user.clear(select);
  await user.type(select, "speed");
  expect(within(navigator).getAllByRole("option")).toHaveLength(1);
  await user.click(within(navigator).getByRole("option", { name: "Speed" }));
  expect(within(applied).getByRole("heading", { name: "Speed" })).toBeVisible();
  await user.clear(select);
  await user.type(select, "unfinished search");
  await user.click(within(navigator).getByRole("button", { name: /Next/ }));
  expect(select).toHaveValue("HP");
  await user.click(within(navigator).getByRole("button", { name: /Previous/ }));
  expect(select).toHaveValue("Speed");
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  await user.click(screen.getByRole("tab", { name: "Applied Formation" }));
  expect(select).toHaveValue("Speed");
  await user.clear(select);
  await user.type(select, "force");
  await user.click(within(navigator).getByRole("option", { name: "Force" }));
  await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
  expect(select).toHaveValue("Chakra");
  await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
  expect(select).toHaveValue("Chakra");
  await user.clear(select);
  await user.type(select, "speed");
  await user.click(within(navigator).getByRole("option", { name: "Speed" }));
  await user.click(screen.getByRole("button", { name: "Edit Builder" }));
  await user.click(screen.getByRole("button", { name: "Capture b" }));
  await waitFor(() => expect(select).toHaveValue("Speed"));
});

it("Package has six Nature tabs, row pagination and keeps its selected Nature through controls", async () => {
  const user = userEvent.setup();
  await uxPair(user);
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  const pkg = panel("Package / Synergy");
  const nature = within(pkg).getByRole("tablist", { name: "Nature" });
  expect(
    within(nature)
      .getAllByRole("tab")
      .map((t) => t.textContent),
  ).toEqual(["Fire", "Water", "Earth", "Wind", "Thunder", "None"]);
  expect(within(pkg).getByRole("tabpanel", { name: "Fire" })).toBeVisible();
  expect(within(pkg).queryByRole("tabpanel", { name: "Water" })).toBeNull();
  await user.click(within(nature).getByRole("tab", { name: "Water" }));
  const water = within(pkg).getByRole("tabpanel", { name: "Water" });
  const pages = within(water).getByRole("navigation", {
    name: "Package stats",
  });
  expect(pages).toHaveTextContent("Page 1 of 2");
  expect(within(water).getAllByRole("row")).toHaveLength(9);
  await user.click(within(pages).getByRole("button", { name: "Next" }));
  expect(pages).toHaveTextContent("Page 2 of 2");
  await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
  expect(within(nature).getByRole("tab", { name: "Water" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  expect(pages).toHaveTextContent("Page 1 of 2");
  await user.click(screen.getByRole("button", { name: "Edit Builder" }));
  await user.click(screen.getByRole("button", { name: "Capture b" }));
  await waitFor(() =>
    expect(within(nature).getByRole("tab", { name: "Water" })).toHaveAttribute(
      "aria-selected",
      "true",
    ),
  );
});

it("Overview paginates long changes without hiding the summary and resets when Only differences changes", async () => {
  const user = userEvent.setup();
  await uxPair(user);
  const overview = panel("Overview");
  const pages = within(overview).getByRole("navigation", {
    name: "Overview changes",
  });
  expect(pages).toHaveTextContent("Page 1 of 3");
  expect(overview.querySelectorAll(".comparison-difference")).toHaveLength(8);
  await user.click(within(pages).getByRole("button", { name: "Next" }));
  expect(pages).toHaveTextContent("Page 2 of 3");
  expect(
    within(overview).getByText("Package shared · Applied changed"),
  ).toBeVisible();
  await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
  expect(pages).toHaveTextContent("Page 1 of 2");
  expect(
    within(overview).getAllByText("Effect 1", { exact: true })[0],
  ).toBeVisible();
});

it("Effects paginates filtered occurrences and revalidates filters, Only differences and new captures", async () => {
  const user = userEvent.setup();
  await uxPair(user);
  await user.click(screen.getByRole("tab", { name: "Effects & conditions" }));
  let effects = panel("Effects & conditions");
  let pages = within(effects).getByRole("navigation", {
    name: "Effects & Actions",
  });
  await user.click(within(pages).getByRole("button", { name: "Next" }));
  await user.click(within(pages).getByRole("button", { name: "Next" }));
  expect(pages).toHaveTextContent("Page 3 of 3");
  expect(effects.querySelectorAll(".comparison-difference")).toHaveLength(5);
  await user.selectOptions(
    within(effects).getByRole("combobox", { name: "Filter effects" }),
    "pending",
  );
  expect(
    within(effects).queryByRole("navigation", { name: "Effects & Actions" }),
  ).toBeNull();
  expect(effects.querySelectorAll(".comparison-difference")).toHaveLength(7);
  expect(
    within(effects).getAllByText("Effect 1", { exact: true })[0],
  ).toBeVisible();
  await user.selectOptions(
    within(effects).getByRole("combobox", { name: "Filter effects" }),
    "all",
  );
  pages = within(effects).getByRole("navigation", {
    name: "Effects & Actions",
  });
  expect(pages).toHaveTextContent("Page 1 of 3");
  await user.click(within(pages).getByRole("button", { name: "Next" }));
  await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
  expect(pages).toHaveTextContent("Page 1 of 2");
  await user.click(within(pages).getByRole("button", { name: "Next" }));
  await user.click(screen.getByRole("button", { name: "Edit Builder" }));
  await user.click(screen.getByRole("button", { name: "Capture b" }));
  await waitFor(() =>
    expect(
      within(panel("Effects & conditions")).getByRole("navigation", {
        name: "Effects & Actions",
      }),
    ).toHaveTextContent("Page 1 of 2"),
  );
});

it("Applied shows the recorded recipient count and human contribution cards, with technical JSON closed separately", async () => {
  const user = userEvent.setup();
  await uxPair(user);
  await user.click(screen.getByRole("tab", { name: "Applied Formation" }));
  const applied = panel("Applied Formation");
  expect(within(applied).getAllByText(/1 \/ 2 members/)).toHaveLength(2);
  expect(within(applied).getAllByText("Recipients")).toHaveLength(2);
  await user.click(within(applied).getAllByText("Sources & breakdown")[0]);
  expect(
    within(applied).getByText(/Received from allies · Talent · Direct/),
  ).toBeVisible();
  const technical = within(applied)
    .getAllByText("Technical details")[0]
    .closest("details")!;
  expect(technical).not.toHaveAttribute("open");
  expect(technical.querySelector("pre")).toBeNull();
  await user.click(within(technical).getByText("Technical details"));
  expect(technical.querySelector("pre")).toBeVisible();
  expect(technical).toHaveTextContent("RAW_DEBUG_ONLY");
});

it("Package shows the Nature baseline delta and the omitted qualified term separately", async () => {
  const user = userEvent.setup();
  await uxPair(user);
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  const fire = within(panel("Package / Synergy")).getByRole("tabpanel", {
    name: "Fire",
  });
  await user.click(
    within(
      within(fire).getByRole("navigation", { name: "Package stats" }),
    ).getByRole("button", { name: "Next" }),
  );
  const row = within(fire)
    .getByRole("rowheader", { name: /^Speed/ })
    .closest("tr")!;
  expect(row).toHaveTextContent("Nature baseline");
  expect(row).toHaveTextContent("+ additional qualified contributions");
  expect(row).toHaveTextContent("+18 pp");
  expect(row).not.toHaveTextContent("No full delta");
  await user.click(within(row).getByText("Sources & breakdown"));
  await user.click(
    within(row).getByText(/Qualified terms and pending activation/),
  );
  expect(within(row).getByText(/Requires: role/)).toBeVisible();
  expect(within(row).getByText(/roles: Support/i)).toBeVisible();
  expect(within(row).getByText(/\+40 pp Speed/)).toBeVisible();
  for (const pre of row.querySelectorAll("pre")) expect(pre).not.toBeVisible();
});

it("Ninja quick inspect reuses original prose and awakening read models from headers, Applied and member cards", async () => {
  const user = userEvent.setup();
  await uxPair(user);
  const header = screen.getByRole("article", { name: "A Reference" });
  await user.click(
    within(header).getByRole("button", { name: "Inspect Ninja: Provider" }),
  );
  const inspect = await screen.findByRole("region", {
    name: "Inspect Ninja: Provider",
  });
  for (const name of [
    "Talent",
    "Talent Awakening",
    "Skill",
    "Normal Attack",
    "Special",
  ])
    expect(
      await within(inspect).findByText(`Original ${name} text`),
    ).toBeVisible();
  expect(inspect).toHaveTextContent("Captured awakening: BASE");
  await user.click(
    within(inspect).getByText("Active talent groups at captured awakening"),
  );
  expect(
    await within(inspect).findByText("Talent Awakening R3 · replacement"),
  ).toBeVisible();
  expect(call).toHaveBeenCalledWith("get_ninja", { id: "ninja:one" });
  expect(call).toHaveBeenCalledWith("get_resolved_ninja", {
    characterId: "ninja:one",
    awakeningStage: "BASE",
  });
  await user.keyboard("{Escape}");
  await user.click(screen.getByRole("tab", { name: "Applied Formation" }));
  expect(
    within(panel("Applied Formation")).getAllByRole("button", {
      name: "Inspect Ninja: Provider",
    }),
  ).toHaveLength(2);
  await user.click(screen.getByRole("tab", { name: "Members" }));
  await user.click(screen.getByRole("combobox", { name: "Select member A" }));
  await user.click(screen.getByRole("option", { name: "Provider" }));
  expect(
    within(panel("Members")).getByRole("button", {
      name: "Inspect Ninja: Provider",
    }),
  ).toBeVisible();
});

it("a new comparison revalidates a missing Applied key and handles an empty Only differences collection", async () => {
  const user = userEvent.setup();
  await uxPair(user, (r) => {
    r = uxResponse(r);
    const recipe = r.b?.selection.recipe;
    if (
      recipe?.type === "FORMATION_BUILD" &&
      recipe.formation.members[0]?.build.profile.nature === "WATER"
    ) {
      for (const item of [r.a, r.b])
        if (item?.formation)
          for (const m of item.formation.applied) m.facts.numeric = [];
    }
    return r;
  });
  await user.click(screen.getByRole("tab", { name: "Applied Formation" }));
  let applied = panel("Applied Formation");
  expect(
    within(applied).getByRole("combobox", { name: "Search / select stat" }),
  ).not.toBeDisabled();
  await user.click(screen.getByRole("button", { name: "Edit Builder" }));
  await user.click(screen.getByRole("button", { name: "Capture b" }));
  await waitFor(() =>
    expect(
      within(panel("Applied Formation")).getByRole("combobox", {
        name: "Search / select stat",
      }),
    ).toBeDisabled(),
  );
  applied = panel("Applied Formation");
  expect(applied.querySelectorAll(".formation-distribution")).toHaveLength(0);
  for (const button of within(
    within(applied).getByRole("navigation"),
  ).getAllByRole("button"))
    expect(button).toBeDisabled();
  expect(within(applied).getByText("No entries for this view.")).toBeVisible();
});

it("Package breaks a certified basis into direct AIR and enemy suppression without showing raw JSON", async () => {
  const user = userEvent.setup();
  await uxPair(user, (r) => {
    r = uxResponse(r);
    if (!r.formation) return r;
    r.stat_labels["basis:DAMAGE_AVOID_DEFENSE"] = "Damage/Avoid Defense";
    const p = r.formation.package[0];
    const template = structuredClone(p.differences.numeric[0]);
    template.key = { ...template.key, stat_id: "basis:DAMAGE_AVOID_DEFENSE" };
    template.a.value = 75;
    const source = template.a.parts[0].source;
    template.a.parts = [
      {
        value: 40,
        source: {
          ...source,
          comparison_basis: "DIRECT",
          original_action: {
            stat_id: "stat:avoid_injury",
            operation: "ADD_PERCENT_POINTS",
            value: 40,
          },
        },
      },
      {
        value: 35,
        source: {
          ...source,
          comparison_basis: "CERTIFIED_EQUIVALENT",
          original_action: {
            stat_id: "stat:damage_rate",
            operation: "REDUCE_PERCENT_POINTS",
            value: 35,
          },
          target: { side: "ENEMY", selection: "ALL" },
        },
      },
    ];
    template.b.value = 75;
    template.b.parts = [
      {
        value: 75,
        source: {
          ...source,
          comparison_basis: "DIRECT",
          original_action: {
            stat_id: "stat:avoid_injury",
            operation: "ADD_PERCENT_POINTS",
            value: 75,
          },
        },
      },
    ];
    template.delta = 0;
    template.reason = null;
    p.differences.numeric = [template];
    p.a.residual_terms = [
      {
        contribution_ref: "dynamic-basis",
        source: {
          ...source,
          original_action: {
            type: "MODIFY_STAT",
            stat_id: "stat:avoid_injury",
            operation: "ADD_PERCENT_POINTS",
            value: 5,
          },
        },
        key: template.key,
        known_value: 5,
        restrictions: ["AFTER_ACTION"],
        availability: "DYNAMIC_ACTIVATION",
        blocks_nature_baseline: false,
      },
      {
        contribution_ref: "qualified-immunity",
        source: {
          ...source,
          original_action: {
            type: "ADD_IMMUNITY",
            mechanic_id: "mechanic:stun",
          },
        },
        key: null,
        known_value: null,
        restrictions: ["Self: ninja:one"],
        availability: "QUALIFIED",
        blocks_nature_baseline: false,
      },
    ];
    return r;
  });
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  const fire = within(panel("Package / Synergy")).getByRole("tabpanel", {
    name: "Fire",
  });
  expect(fire).toHaveTextContent("+75 pp nominal");
  expect(fire).toHaveTextContent("Nature baseline delta");
  expect(fire).toHaveTextContent(
    "+ conditional contributions outside subtotal",
  );
  await user.click(within(fire).getByText("Sources & breakdown"));
  expect(within(fire).getByText(/Certified equivalent/)).toBeVisible();
  expect(
    within(fire).getByText(/\+40 pp nominal Damage\/Avoid Defense/),
  ).toBeVisible();
  expect(
    within(fire).getByText(/\+35 pp nominal Damage\/Avoid Defense/),
  ).toBeVisible();
  expect(within(fire).getAllByText(/avoid injury/i)[0]).toBeVisible();
  expect(within(fire).getByText(/damage rate/i)).toBeVisible();
  await user.click(
    within(fire).getAllByText(/Qualified terms and pending activation/)[0],
  );
  expect(within(fire).getByText(/Requires: AFTER ACTION/)).toBeVisible();
  await user.click(
    within(fire)
      .getAllByText(/Qualified terms and pending activation/)
      .at(-1)!,
  );
  expect(within(fire).getByText(/Immunities: stun/i)).toBeVisible();
  expect(fire.querySelectorAll("pre")).toHaveLength(0);
});

it("Nature baseline shows 468/468 as 0 and 165/155 as -10 with qualified additions visible", async () => {
  const user = userEvent.setup();
  await uxPair(user, (r) => {
    r = uxResponse(r);
    if (!r.formation) return r;
    const p = r.formation.package[2];
    const template = r.formation.package[0].differences.numeric[0];
    p.differences.numeric = [
      {
        ...structuredClone(template),
        key: key("speed"),
        a: { ...template.a, value: 468 },
        b: { ...template.b, value: 468 },
        delta: 0,
        reason: null,
        change: "MODIFIED",
      },
      {
        ...structuredClone(template),
        key: key("hp"),
        a: { ...template.a, value: 165 },
        b: { ...template.b, value: 155 },
        delta: -10,
        reason: null,
        change: "MODIFIED",
      },
    ];
    for (const [side, value] of [
      ["a", 40],
      ["b", 93],
    ] as const)
      p[side].residual_terms = [
        { ...r.formation.package[0].a.residual_terms[0], known_value: value },
      ];
    return r;
  });
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  await user.click(screen.getByRole("tab", { name: "Earth" }));
  const earth = screen.getByRole("tabpanel", { name: "Earth" });
  const speed = within(earth)
    .getByRole("rowheader", { name: /^Speed/ })
    .closest("tr")!;
  expect(within(speed).getAllByText("+468 pp")).toHaveLength(2);
  expect(within(speed).getAllByRole("cell").at(-1)).toHaveTextContent("0 pp");
  expect(speed).toHaveTextContent("+ additional qualified contributions");
  expect(earth).not.toHaveTextContent("No full delta");
  expect(earth).not.toHaveTextContent("confirmed");
  expect(
    within(earth).getByRole("rowheader", { name: /^HP/ }).closest("tr"),
  ).toHaveTextContent("-10 pp");
  await user.click(within(speed).getByText("Sources & breakdown"));
  for (const entry of within(speed).getAllByText(
    /Qualified terms and pending activation/,
  ))
    await user.click(entry);
  expect(within(speed).getByText(/\+40 pp Speed/)).toBeVisible();
  expect(within(speed).getByText(/\+93 pp Speed/)).toBeVisible();
});

it("genuine numeric UNKNOWN still has no baseline delta and explains the unresolved contribution", async () => {
  const user = userEvent.setup();
  await uxPair(user, (r) => {
    r = uxResponse(r);
    if (!r.formation) return r;
    const p = r.formation.package[0];
    p.differences.numeric = [p.differences.numeric[0]];
    p.differences.numeric[0].delta = null;
    p.differences.numeric[0].reason = "KNOWN_SUBTOTAL_BUT_INCOMPLETE";
    p.a.residual_terms[0].availability = "UNKNOWN";
    p.a.residual_terms[0].blocks_nature_baseline = true;
    p.a.residual_terms[0].restrictions = ["CALCULATION_SUPPORT_NONE"];
    return r;
  });
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  const fire = screen.getByRole("tabpanel", { name: "Fire" });
  expect(fire).toHaveTextContent(
    "Baseline cannot be certified: unresolved numeric contribution",
  );
  expect(fire).toHaveTextContent("Baseline delta unavailable");
  const row = within(fire)
    .getByRole("rowheader", { name: /^Speed/ })
    .closest("tr")!;
  expect(within(row).getAllByRole("cell").at(-1)).not.toHaveTextContent("0 pp");
});

it("Control Offense groups separate raw components, deltas and enemy coverage without a combined basis", async () => {
  const user = userEvent.setup();
  await uxPair(user, (r) => {
    r = uxResponse(r);
    if (!r.formation) return r;
    const p = r.formation.package[0];
    const template = p.differences.numeric[0];
    const rate = {
      ...structuredClone(template),
      key: key("control_rate"),
      a: { ...template.a, value: 40 },
      b: { ...template.b, value: 25 },
      delta: -15,
      reason: null,
    };
    const reduction = {
      ...structuredClone(template),
      key: {
        ...key("control_resistance"),
        recipient: "ENEMY_POLICY",
        qualifiers: {
          comparison: "RAW_ENEMY_POLICY",
          enemy_coverage: {
            side: "ENEMY",
            selection: "ALL",
            natures: ["WATER"],
          },
        },
      },
      a: { ...template.a, value: -20 },
      b: { ...template.b, value: -35 },
      delta: -15,
      reason: null,
    };
    p.differences.numeric.push(rate);
    p.control_offense.numeric = [rate, reduction];
    r.stat_labels["stat:control_rate"] = "Control Rate";
    return r;
  });
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  const group = screen.getByRole("region", { name: "Control Offense" });
  expect(group).toHaveTextContent("Control Rate");
  expect(group).toHaveTextContent("Enemy CC Resistance reduction");
  expect(group).toHaveTextContent("+40 pp");
  expect(group).toHaveTextContent("+25 pp");
  expect(group).toHaveTextContent("-20 pp");
  expect(group).toHaveTextContent("-35 pp");
  expect(within(group).getAllByText("-15 pp")).toHaveLength(2);
  expect(group).toHaveTextContent(/natures: water/i);
  expect(group).toHaveTextContent("exact CC success formula is not certified");
  expect(group).not.toHaveTextContent("+60");
  expect(group).not.toHaveTextContent("basis:CONTROL_OFFENSE");
  expect(
    within(screen.getByRole("tabpanel", { name: "Fire" })).getAllByRole(
      "rowheader",
      { name: /^Control Rate/ },
    ),
  ).toHaveLength(1);
});

it("known numeric baseline stays comparable with explicitly non-stat UNKNOWN effects and a separate warning", async () => {
  const user = userEvent.setup();
  await uxPair(user, (r) => {
    r = uxResponse(r);
    if (!r.formation) return r;
    const p = r.formation.package[0];
    p.differences.numeric = [p.differences.numeric[0]];
    const term = p.a.residual_terms[0];
    term.key = null;
    term.known_value = null;
    term.availability = "UNKNOWN";
    term.blocks_nature_baseline = false;
    term.source.original_action = {
      type: "APPLY_STATUS",
      status_id: "status:stun",
    };
    term.restrictions = ["ACTION_NOT_EVALUATED_STATICALLY"];
    return r;
  });
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  const fire = screen.getByRole("tabpanel", { name: "Fire" });
  expect(fire).toHaveTextContent(
    "+ additional effects not evaluated numerically",
  );
  expect(fire).toHaveTextContent("+18 pp");
  expect(fire).not.toHaveTextContent("Baseline delta unavailable");
});

it("nominal help explains all five distinct bases and anti-control without inventing final percentages", async () => {
  const user = userEvent.setup();
  const ids = [
    "DAMAGE_AVOID_OFFENSE",
    "DAMAGE_AVOID_DEFENSE",
    "FINAL_DAMAGE_OFFENSE",
    "FINAL_DAMAGE_DEFENSE",
    "CONTROL_DEFENSE",
  ];
  await uxPair(user, (r) => {
    r = uxResponse(r);
    if (!r.formation) return r;
    const p = r.formation.package[0];
    const row = p.differences.numeric[0];
    p.differences.numeric = ids.map((id) => ({
      ...structuredClone(row),
      key: { ...row.key, stat_id: `basis:${id}` },
    }));
    return r;
  });
  await user.click(screen.getByRole("tab", { name: "Package / Synergy" }));
  await user.click(screen.getByText("Nominal pp"));
  const fire = screen.getByRole("tabpanel", { name: "Fire" });
  for (const disclosure of within(fire).getAllByText(
    "About this nominal basis",
  ))
    await user.click(disclosure);
  expect(
    within(fire).getAllByText(/not percentages of final damage/),
  ).toHaveLength(5);
  expect(fire).toHaveTextContent(
    "Comparative Damage/Avoid offensive dimension",
  );
  expect(fire).toHaveTextContent(
    "Comparative Damage/Avoid defensive dimension",
  );
  expect(fire).toHaveTextContent(
    "Comparative Final Damage offensive dimension",
  );
  expect(fire).toHaveTextContent(
    "Comparative Final Damage defensive dimension",
  );
  expect(fire).toHaveTextContent(
    "Comparative anti-control dimension, not necessarily the name of a game stat",
  );
  expect(fire).toHaveTextContent("Immunities remain separate");
});
