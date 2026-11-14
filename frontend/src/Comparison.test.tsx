import { act, render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  ComparisonProvider,
  ComparisonView,
  CompareButton,
  CompareLibraryButton,
} from "./Comparison";
import {
  type Recipe,
  type SelectionSnapshot,
  type ComparisonResponse,
  type ComparisonItem,
  type NumericDifference,
  type ComparisonSource,
} from "./comparisonApi";
import { emptyLoadout } from "./EquipmentBuilder";
import { emptyAccessoryLoadout } from "./AccessoryBuilder";
import { setLocale } from "./i18n";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (s: string) => s,
}));
const call = vi.mocked(invoke);
const open = vi.fn();
const recipe = (stage = "BASE"): Recipe => ({
  type: "EQUIPMENT_BUILD",
  loadout: {
    ...emptyLoadout(),
    weapon: { set_id: "equipment_set:a", piece_id: "piece:kunai", stage },
  },
});
const identity = { pack_id: "test", pack_version: "1", revision: 1 };
function item(selection: SelectionSnapshot): ComparisonItem {
  return {
    selection,
    domain: "EQUIPMENT",
    source_type: selection.catalogue_recipe ? "BASE" : "BUILD",
    catalogue: identity,
    equipped: 1,
    total: 6,
    can_open: true,
    builder_recipe: selection.recipe,
    issues: [],
    metadata: {},
    attributes: null,
    documentary: [],
    bonus_rows: {},
    effect_rows: {},
  };
}
const key = {
  recipient: "WEARER",
  stat_id: "stat:attack",
  operation: "ADD_PERCENT_POINTS",
  stacking_rule: "ADDITIVE",
  cap_policy: null,
  qualifiers: {},
};
const cell = (value: number) => ({
  state: "APPLIED" as const,
  value,
  parts: [],
});
const numeric: NumericDifference = {
  key,
  a: cell(128),
  b: cell(167),
  delta: 39,
  change: "MODIFIED",
  reason: null,
};
function answer(request: {
  a: SelectionSnapshot | null;
  b: SelectionSnapshot | null;
}): ComparisonResponse {
  return {
    catalogue: identity,
    a: request.a ? item(request.a) : null,
    b: request.b ? item(request.b) : null,
    stat_labels: { "stat:attack": "Attack" },
    differences:
      request.a && request.b
        ? {
            numeric: [
              numeric,
              {
                ...numeric,
                key: { ...key, stat_id: "stat:hp" },
                a: cell(10),
                b: cell(10),
                delta: 0,
                change: "UNCHANGED",
              },
            ],
            effects: [],
            immunities: [],
            documentation: [],
            components: [],
            bonuses: [],
          }
        : null,
  };
}
beforeEach(() => {
  setLocale("en");
  call.mockReset();
  open.mockReset();
  call.mockImplementation(async (command, args) => {
    if (command === "capture_comparison") {
      const source = (args as { source: ComparisonSource }).source;
      if (source.kind === "SAVED")
        return {
          recipe: recipe("R1"),
          catalogue_recipe: null,
          name: "Saved copy",
          origin: "SAVED",
          captured_at: "2026-10-14T10:00:00Z",
        };
      return {
        recipe: source.recipe,
        catalogue_recipe: source.recipe.type.endsWith("SET")
          ? source.recipe
          : null,
        name: source.name ?? "Captured build",
        origin: source.origin,
        captured_at: "2026-10-14T10:00:00Z",
      };
    }
    if (command === "evaluate_comparison")
      return answer(
        (args as { request: Parameters<typeof answer>[0] }).request,
      );
    if (command === "list_equipment_sets")
      return [{ id: "equipment_set:a", name: "Set A" }];
    if (command === "list_comparison_pieces")
      return ["BASE", "R2"].flatMap((stage) =>
        ["kunai", "scroll"].map((weapon) => ({
          set_id: "equipment_set:a",
          piece_id: `piece:${weapon}`,
          stage,
          slot: "WEAPON",
          name: weapon,
        })),
      );
    return [];
  });
});
function Harness({
  r = recipe(),
  revision = 0,
}: {
  r?: Recipe;
  revision?: number;
}) {
  return (
    <ComparisonProvider
      onNavigate={() => {}}
      onOpenInBuilder={open}
      revision={revision}
      drafts={{
        equipment: emptyLoadout(),
        accessories: emptyAccessoryLoadout(),
      }}
    >
      <CompareButton recipe={r} name="Source" />
      <CompareButton recipe={recipe("R2")} name="Other" origin="GENERATOR" />
      <CompareButton saved={{ domain: "EQUIPMENT", id: 7 }} />
      <CompareLibraryButton
        domain="EQUIPMENT"
        id="equipment_set:a"
        stage="R2"
      />
      <ComparisonView />
    </ComparisonProvider>
  );
}
async function addPair(user: ReturnType<typeof userEvent.setup>) {
  await user.click(
    screen.getAllByRole("button", { name: "Add to Compare" })[0],
  );
  await waitFor(() =>
    expect(
      call.mock.calls.filter(([c]) => c === "evaluate_comparison"),
    ).toHaveLength(1),
  );
  await user.click(
    screen.getAllByRole("button", { name: "Add to Compare" })[1],
  );
  await user.click(
    await screen.findByRole("tab", { name: "Technical detail" }),
  );
}
it("captures before await and stays independent of later builder edits", async () => {
  const user = userEvent.setup();
  const r = recipe();
  let release!: (s: SelectionSnapshot) => void;
  const original = call.getMockImplementation()!;
  call.mockImplementation((c, args, options) =>
    c === "capture_comparison"
      ? new Promise((resolve) => {
          release = resolve as typeof release;
        })
      : original(c, args, options),
  );
  const rendered = render(<Harness r={r} />);
  await user.click(
    screen.getAllByRole("button", { name: "Add to Compare" })[0],
  );
  const copied = (
    call.mock.calls.find(([c]) => c === "capture_comparison")![1] as {
      source: { recipe: Recipe };
    }
  ).source.recipe;
  if (r.type !== "EQUIPMENT_BUILD") throw new Error();
  r.loadout.weapon!.stage = "R2";
  rendered.rerender(<Harness r={r} />);
  expect(copied).toEqual(recipe());
  release({
    recipe: copied,
    catalogue_recipe: null,
    name: "Frozen",
    origin: "BUILDER",
    captured_at: "now",
  });
  await screen.findByRole("heading", { name: "Frozen" });
  await waitFor(() =>
    expect(call.mock.calls.some(([c]) => c === "evaluate_comparison")).toBe(
      true,
    ),
  );
  const request = (
    call.mock.calls.find(([c]) => c === "evaluate_comparison")![1] as {
      request: { a: SelectionSnapshot };
    }
  ).request;
  expect(request.a.recipe).toEqual(recipe());
});
it("uses B minus A, defaults to differences, swaps snapshots and clears independently", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  await user.click(screen.getByRole("tab", { name: "Stats" }));
  const panel = within(screen.getByRole("tabpanel", { name: "Stats" }));
  expect(panel.getByText("+39 pp")).toBeInTheDocument();
  expect(panel.queryByText("hp")).not.toBeInTheDocument();
  await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
  expect(panel.getByText("hp")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Swap" }));
  await waitFor(() => {
    const requests = call.mock.calls.filter(
      ([c]) => c === "evaluate_comparison",
    );
    const request = (
      requests.at(-1)![1] as { request: { a: SelectionSnapshot } }
    ).request;
    expect(request.a.name).toBe("Other");
  });
  await user.click(screen.getByRole("button", { name: "Clear Left" }));
  expect(screen.queryByRole("tab", { name: "Stats" })).not.toBeInTheDocument();
  expect(screen.getByRole("heading", { name: "Source" })).toBeInTheDocument();
});
it("ignores a delayed swap response after the pair is swapped back", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  await user.click(screen.getByRole("tab", { name: "Summary" }));
  const original = call.getMockImplementation()!;
  const pending: Array<() => void> = [];
  call.mockImplementation((cmd, args, opts) => {
    if (cmd !== "evaluate_comparison") return original(cmd, args, opts);
    const { request } = args as {
      request: { a: SelectionSnapshot; b: SelectionSnapshot };
    };
    return new Promise((resolve) =>
      pending.push(() => resolve(answer(request))),
    );
  });
  const swap = screen.getByRole("button", { name: "Swap" });
  await user.click(swap);
  await waitFor(() => expect(pending).toHaveLength(1));
  await user.click(swap);
  await waitFor(() => expect(pending).toHaveLength(2));
  expect(screen.queryByRole("table")).not.toBeInTheDocument();
  await act(async () => pending[1]());
  const headers = () =>
    within(screen.getByRole("table"))
      .getAllByRole("columnheader")
      .map((h) => h.textContent);
  expect(headers()).toEqual(["Stat", "Source", "Other", "Difference"]);
  await act(async () => pending[0]());
  expect(headers()).toEqual(["Stat", "Source", "Other", "Difference"]);
});
it("requires explicit replacement when the two snapshots are occupied", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  await user.click(
    screen.getAllByRole("button", { name: "Add to Compare" })[2],
  );
  const dialog = within(await screen.findByRole("dialog"));
  expect(dialog.getByText(/Both positions are occupied/)).toBeInTheDocument();
  await user.click(dialog.getByRole("button", { name: /Replace Other/ }));
  await screen.findByRole("heading", { name: "Saved copy" });
  expect(
    call.mock.calls.some(
      ([c]) =>
        String(c).startsWith("create_") ||
        String(c).startsWith("update_") ||
        String(c).startsWith("load_saved"),
    ),
  ).toBe(false);
});
it("captures the visible Library stage and a single explicit weapon alternative", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await user.click(
    screen.getAllByRole("button", { name: "Add to Compare" })[3],
  );
  const dialog = within(await screen.findByRole("dialog"));
  await waitFor(() =>
    expect(
      dialog.getByRole("combobox", { name: "Variant / awakening" }),
    ).toHaveValue("R2"),
  );
  expect(
    dialog.getByRole("button", { name: "Capture selections" }),
  ).toBeDisabled();
  await user.selectOptions(
    dialog.getByRole("combobox", { name: "Weapon alternative" }),
    "piece:scroll",
  );
  await user.click(dialog.getByRole("button", { name: "Capture selections" }));
  expect(
    call.mock.calls.find(([c]) => c === "capture_comparison")?.[1],
  ).toEqual({
    source: {
      kind: "RECIPE",
      recipe: {
        type: "EQUIPMENT_SET",
        set_id: "equipment_set:a",
        stage: "R2",
        weapon: "piece:scroll",
      },
      name: null,
      origin: "LIBRARY",
    },
  });
});
it("re-evaluates both frozen recipes together after catalogue invalidation and opens a copy", async () => {
  const user = userEvent.setup();
  const rendered = render(<Harness />);
  await addPair(user);
  const callsBefore = call.mock.calls.filter(
    ([c]) => c === "evaluate_comparison",
  );
  const frozen = structuredClone(callsBefore.at(-1)![1]);
  rendered.rerender(<Harness revision={1} />);
  await waitFor(() =>
    expect(
      call.mock.calls.filter(([c]) => c === "evaluate_comparison"),
    ).toHaveLength(callsBefore.length + 1),
  );
  expect(
    call.mock.calls.filter(([c]) => c === "evaluate_comparison").at(-1)![1],
  ).toEqual(frozen);
  await user.click(
    screen.getAllByRole("button", { name: "Open in Builder" })[0],
  );
  const dialog = within(await screen.findByRole("alertdialog"));
  expect(open).not.toHaveBeenCalled();
  await user.click(dialog.getByRole("button", { name: "Open in Builder" }));
  expect(open).toHaveBeenCalledWith(recipe());
});
it("shows unavailable quantities without silently formatting them as zero", async () => {
  const original = call.getMockImplementation()!;
  call.mockImplementation(async (c, args, o) => {
    const value = await original(c, args, o);
    if (c !== "evaluate_comparison") return value;
    const result = value as ComparisonResponse;
    if (result.differences) {
      result.differences.numeric = [
        {
          ...numeric,
          b: { state: "UNAVAILABLE", value: null, parts: [] },
          delta: null,
          reason: "INCOMPLETE_INFORMATION_OR_CONTEXT",
        },
      ];
    }
    return result;
  });
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  await user.click(screen.getByRole("tab", { name: "Stats" }));
  const panel = within(screen.getByRole("tabpanel", { name: "Stats" }));
  expect(panel.getByText("Unavailable")).toBeInTheDocument();
  expect(panel.getByText(/Insufficient information/)).toBeInTheDocument();
  expect(panel.queryByText("0%")).not.toBeInTheDocument();
});

const fullNinja = (): Recipe => ({
  type: "NINJA_BUILD",
  build: {
    profile: {
      character_id: "ninja:source_1535242673688944792",
      nature: "FIRE",
      awakening_stage: "AW2",
    },
    equipment: Object.fromEntries(
      Object.keys(emptyLoadout()).map((slot) => [
        slot,
        {
          set_id: "equipment_set:izanami",
          piece_id: `piece:${slot}`,
          stage: "R1",
        },
      ]),
    ) as ReturnType<typeof emptyLoadout>,
    accessories: Object.fromEntries(
      Object.keys(emptyAccessoryLoadout()).map((slot) => [
        slot,
        {
          set_id: "accessory_set:izanami",
          piece_id: `piece:${slot}`,
          stage: "R1",
        },
      ]),
    ) as ReturnType<typeof emptyAccessoryLoadout>,
  },
});
function NinjaHarness() {
  return (
    <ComparisonProvider
      onNavigate={() => {}}
      onOpenInBuilder={open}
      revision={0}
      drafts={{
        equipment: emptyLoadout(),
        accessories: emptyAccessoryLoadout(),
      }}
    >
      <CompareButton
        recipe={{
          type: "NINJA_BASE",
          character_id: "ninja:source_1535242673688944792",
          awakening_stage: "AW2",
        }}
        name="Base source"
        origin="LIBRARY"
      />
      <CompareButton recipe={fullNinja()} name="Build source" />
      <ComparisonView />
    </ComparisonProvider>
  );
}
function ninjaPresentationMock() {
  const original = call.getMockImplementation()!;
  call.mockImplementation(async (command, args, o) => {
    if (command === "capture_comparison") {
      const source = (args as { source: ComparisonSource }).source;
      if (source.kind === "RECIPE" && source.recipe.type === "NINJA_BASE") {
        const full = fullNinja();
        if (full.type !== "NINJA_BUILD") throw Error();
        return {
          recipe: {
            ...full,
            build: {
              ...full.build,
              equipment: emptyLoadout(),
              accessories: emptyAccessoryLoadout(),
            },
          },
          catalogue_recipe: source.recipe,
          name: source.name,
          origin: source.origin,
          captured_at: "2026-10-14T10:00:00Z",
        };
      }
    }
    const value = await original(command, args, o);
    if (command !== "evaluate_comparison") return value;
    const result = value as ComparisonResponse;
    for (const side of ["a", "b"] as const) {
      const item = result[side];
      if (!item || item.selection.recipe.type !== "NINJA_BUILD") continue;
      item.domain = "NINJA";
      item.visual_name = "Orochimaru";
      item.asset_id = "portrait:orochimaru";
      item.total = 14;
      const build = item.selection.recipe.build;
      item.equipped = [
        ...Object.values(build.equipment),
        ...Object.values(build.accessories),
      ].filter(Boolean).length;
      item.visual_slots = Object.fromEntries([
        ...["equipment", "accessories"].flatMap((domain) =>
          Object.entries(build[domain as "equipment"]).map(
            ([slot, selection]) => [
              `${domain === "equipment" ? "EQUIPMENT" : "ACCESSORY"}/${slot.toUpperCase()}`,
              {
                slot,
                name: selection ? `Izanami ${slot}` : null,
                set_id: selection?.set_id ?? null,
                set_name: selection ? "Izanami" : null,
                asset_id: selection ? `image:${slot}` : null,
                stage: selection?.stage ?? null,
              },
            ],
          ),
        ),
      ]);
    }
    if (result.a && result.b && result.differences) {
      result.differences.components = Object.entries(
        result.b.visual_slots ?? {},
      ).map(([lineage, slot]) => ({
        change: "MODIFIED",
        a: {
          lineage,
          label: slot.slot,
          semantics: null,
          source: {},
          reasons: [],
        },
        b: {
          lineage,
          label: slot.slot,
          semantics: { piece_id: `piece:${slot.slot}` },
          source: {},
          reasons: [],
        },
        changed_fields: ["piece_id"],
      }));
    }
    return result;
  });
}
it("makes the portrait and game identity primary and distinguishes Base Ninja from a complete build", async () => {
  ninjaPresentationMock();
  const user = userEvent.setup();
  render(<NinjaHarness />);
  await addPair(user);
  const a = within(screen.getByRole("article", { name: /^Left ·/ }));
  const b = within(screen.getByRole("article", { name: /^Right ·/ }));
  expect(a.getByRole("heading", { name: "Orochimaru" })).toBeVisible();
  expect(a.getByRole("img", { name: "Orochimaru" })).toHaveAttribute(
    "src",
    "portrait:orochimaru",
  );
  expect(a.getByText("Base Ninja · no Equipment or Accessories")).toBeVisible();
  expect(
    a.queryByText(/0\/14|Partial build|Incomplete loadout/),
  ).not.toBeInTheDocument();
  expect(b.getByText("14/14")).toBeVisible();
  expect(b.getByText(/Complete build/)).toBeVisible();
  expect(b.getByText(/Nature: Fire/)).toBeVisible();
  expect(b.getByText("AW2")).toBeVisible();
  expect(b.getByText(/2026-10-14T/)).not.toBeVisible();
  await user.click(screen.getByRole("tab", { name: "Loadout & Bonuses" }));
  const panel = within(
    screen.getByRole("tabpanel", { name: "Loadout & Bonuses" }),
  );
  // Only differences uses the engine's facts; shared rows are included after opting in.
  expect(panel.queryByText("Bonuses")).not.toBeInTheDocument();
  expect(panel.getByRole("heading", { name: "Equipment" })).toBeVisible();
  expect(panel.getByRole("heading", { name: "Accessories" })).toBeVisible();
  expect(panel.getByRole("img", { name: "Izanami weapon" })).toHaveAttribute(
    "src",
    "image:weapon",
  );
  expect(panel.getByRole("img", { name: "Izanami ring" })).toHaveAttribute(
    "src",
    "image:ring",
  );
});
it("labels only real builds as partial and keeps a Library piece out of incomplete-build language", async () => {
  const original = call.getMockImplementation()!;
  call.mockImplementation(async (c, args, o) => {
    const value = await original(c, args, o);
    if (c !== "evaluate_comparison") return value;
    const result = value as ComparisonResponse;
    if (result.b) result.b.source_type = "BASE";
    return result;
  });
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  const a = within(screen.getByRole("article", { name: /^Left ·/ }));
  const b = within(screen.getByRole("article", { name: /^Right ·/ }));
  expect(a.getByText(/Partial build/)).toBeVisible();
  expect(a.getByText("1/6")).toBeVisible();
  expect(b.getByText("Library selection")).toBeVisible();
  expect(
    b.queryByText(/Partial build|Incomplete loadout/),
  ).not.toBeInTheDocument();
});
it("uses compact effect summaries, preserves expanded rules and hides empty categories", async () => {
  const original = call.getMockImplementation()!;
  call.mockImplementation(async (c, args, o) => {
    const value = await original(c, args, o);
    if (c !== "evaluate_comparison") return value;
    const result = value as ComparisonResponse;
    if (result.differences && result.a && result.b) {
      const fact = {
        lineage: "talent",
        label: "Speed +93%",
        semantics: {
          trigger: "ALWAYS",
          chance_scope: "PER_ACTION",
          condition: { hp_below: 50 },
        },
        source: { origin: "NINJA", description: "Orochimaru Talent" },
        reasons: [],
      };
      result.differences.effects = [
        { change: "REMOVED", a: fact, b: null, changed_fields: [] },
      ];
      result.differences.immunities = [
        {
          change: "UNCHANGED",
          a: { ...fact, label: "Stun immunity" },
          b: { ...fact, label: "Stun immunity" },
          changed_fields: [],
        },
      ];
      result.a.effect_rows = {
        talent: [
          {
            id: "effect:talent",
            effect: "Speed",
            value: "+93%",
            target: "Self",
            trigger: "Always",
            operation: "Add",
            stacking: "Additive",
            cap: "—",
            chance: "40%",
            duration: "2 rounds",
            source: "Orochimaru Talent",
            condition: "HP below 50%",
          },
        ],
      };
    }
    return result;
  });
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  expect(screen.getByRole("heading", { name: "Effects lost" })).toBeVisible();
  expect(
    screen.queryByRole("heading", { name: "Effects gained" }),
  ).not.toBeInTheDocument();
  await user.click(screen.getByRole("tab", { name: "Effects & Actions" }));
  const panel = within(
    screen.getByRole("tabpanel", { name: "Effects & Actions" }),
  );
  expect(
    panel.queryByRole("heading", { name: "Immunities" }),
  ).not.toBeInTheDocument();
  expect(
    panel.queryByText("No entries for this view."),
  ).not.toBeInTheDocument();
  const card = panel.getByRole("article");
  expect(within(card).getByText("Speed +93%")).toBeVisible();
  expect(within(card).getAllByText("40%")[0]).toBeVisible();
  expect(within(card).getAllByText("2 rounds")[0]).toBeVisible();
  const details = card.querySelector("details")!;
  expect(details).not.toHaveAttribute("open");
  await user.click(within(card).getByText("Details"));
  expect(details).toHaveAttribute("open");
  expect(within(card).getByText(/PER_ACTION/)).not.toBeVisible();
  await user.click(within(card).getByText("Structured rules"));
  expect(within(card).getByText(/PER_ACTION/)).toBeVisible();
  await user.click(screen.getByRole("checkbox", { name: "Only differences" }));
  expect(panel.getByRole("heading", { name: "Immunities" })).toBeVisible();
});

function profileRow(
  overrides: Partial<NumericDifference> = {},
): NumericDifference {
  return {
    ...numeric,
    ...overrides,
    projection: overrides.projection ?? {
      status: "DIFFERENT_COVERAGE",
      coverage: {
        a: [{}],
        b: [{ natures: ["EARTH"] }],
        different: true,
        disjoint: false,
        axes: [
          {
            axis: "natures",
            shared: ["EARTH"],
            a_only: ["FIRE"],
            b_only: [],
            a_unrestricted: true,
            b_unrestricted: false,
          },
        ],
      },
      different_distribution: false,
      included: [],
      excluded: [],
      coverage_included: [],
      coverage_excluded: [],
      label: "All allies including self",
      included_labels: ["All allies including self"],
      excluded_labels: [],
    },
  };
}
function profileResponse(rows: NumericDifference[]) {
  const original = call.getMockImplementation()!;
  call.mockImplementation(async (c, args, o) => {
    const value = await original(c, args, o);
    if (c !== "evaluate_comparison") return value;
    const result = value as ComparisonResponse;
    if (result.differences) {
      result.differences.profiles = rows;
      result.differences.numeric = [
        {
          ...numeric,
          b: { state: "UNKNOWN", value: null, parts: [] },
          delta: null,
        },
      ];
    }
    return result;
  });
}
it("shows known magnitude and Nature coverage in Changes and Stats instead of replacing it with received-ledger UNKNOWN", async () => {
  const row = profileRow({ a: cell(20), b: cell(45), delta: 25 });
  row.projection!.coverage.disjoint = true;
  row.projection!.coverage.axes[0].shared = [];
  profileResponse([row]);
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  const changes = within(screen.getByRole("tabpanel", { name: "Changes" }));
  expect(changes.getByText("+25 pp")).toBeVisible();
  expect(changes.getByText("Different Nature coverage")).toBeVisible();
  expect(changes.queryByText("Unknown")).not.toBeInTheDocument();
  await user.click(screen.getByRole("tab", { name: "Stats" }));
  const panel = within(screen.getByRole("tabpanel", { name: "Stats" }));
  expect(panel.getByText("20%")).toBeVisible();
  expect(panel.getByText("45%")).toBeVisible();
  expect(panel.getByText("No shared Nature coverage")).toBeVisible();
  expect(panel.getByText("Unknown")).not.toBeVisible();
  await user.click(panel.getAllByText("Sources & breakdown")[0]);
  const detail = within(screen.getByRole("dialog"));
  expect(detail.getByText("Shared")).toBeVisible();
  expect(detail.getByText(/^Only (Source|.*Left)/)).toBeVisible();
  expect(detail.getByText(/^Only (Other|.*Right)/)).toBeVisible();
  await user.keyboard("{Escape}");
  await user.click(panel.getByText("Received by the selected Ninja / wearer"));
  expect(panel.getByText("Unknown")).toBeVisible();
});
it("shows aggregated contribution profiles for selected and other allies with all source parts", async () => {
  const row = profileRow({
    a: {
      ...cell(35),
      parts: [
        {
          value: 20,
          source: { description: "Talent X", target_label: "All allies" },
        },
        {
          value: 15,
          source: {
            description: "Talent Y",
            target_label: "Highest Attack ally",
          },
        },
      ],
    },
    b: cell(30),
    delta: -5,
  });
  row.projection!.status = "DIFFERENT_DISTRIBUTION";
  row.projection!.label = "Highest Attack ally";
  row.projection!.different_distribution = true;
  row.projection!.coverage.different = false;
  const other = structuredClone(row);
  other.a = cell(20);
  other.delta = 10;
  other.projection!.label = "All allies";
  other.projection!.excluded_labels = ["Highest Attack ally"];
  profileResponse([row, other]);
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  await user.click(screen.getByRole("tab", { name: "Stats" }));
  const panel = within(screen.getByRole("tabpanel", { name: "Stats" }));
  expect(panel.getByText("35%")).toBeVisible();
  expect(panel.getByText("20%")).toBeVisible();
  expect(panel.getByText("-5 pp")).toBeVisible();
  expect(panel.getByText("+10 pp")).toBeVisible();
  expect(
    panel.getByText(/All allies · Except: Highest Attack ally/),
  ).toBeVisible();
  await user.click(panel.getAllByText("Sources & breakdown")[0]);
  const detail = within(screen.getByRole("dialog"));
  expect(detail.getByText(/Talent X · All allies/)).toBeVisible();
  expect(detail.getByText(/Talent Y · Highest Attack ally/)).toBeVisible();
});
it("labels unresolved ranked-selector intersections as membership scenarios with known numbers", async () => {
  const row = profileRow({ a: cell(50), b: cell(40), delta: -10 });
  row.projection!.status = "SCENARIO_DEPENDENT";
  row.projection!.label = "Highest HP ally ∩ Highest Attack ally";
  row.projection!.audience = "TEAM";
  row.projection!.included = [
    { side: "ALLY", selection: "HIGHEST", ranking_key: "HP" },
    { side: "ALLY", selection: "HIGHEST", ranking_key: "ATTACK" },
  ];
  row.projection!.coverage.different = false;
  profileResponse([row]);
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  const panel = within(screen.getByRole("tabpanel", { name: "Changes" }));
  expect(panel.getByText("Scenario dependent")).toBeVisible();
  expect(
    panel.getByText(/If both selections reach the same ally/),
  ).toBeVisible();
  expect(panel.getByText("50%")).toBeVisible();
  expect(panel.getByText("40%")).toBeVisible();
  expect(panel.getByText(/These rows are alternatives/)).toBeVisible();
});

const allNatures = ["NONE", "FIRE", "WATER", "EARTH", "WIND", "THUNDER"];
const selfInfo = (
  state: "GUARANTEED" | "CONFIGURABLE" | "SCENARIO_DEPENDENT",
  selected?: boolean,
) => ({
  state,
  natures:
    state === "CONFIGURABLE" ? ["WATER", "EARTH", "THUNDER"] : allNatures,
  current_nature: "NONE",
  current_eligible: state !== "CONFIGURABLE",
  conditions:
    selected === undefined
      ? []
      : [
          {
            selected,
            selector: {
              side: "ALLY",
              selection: "LOWEST",
              include_self: true,
              ranking_key: "CURRENT_HP",
              quantity: 1,
            },
          },
        ],
});
function ccPresentation(rows: NumericDifference[]) {
  profileResponse(rows);
  const original = call.getMockImplementation()!;
  call.mockImplementation(async (c, args, o) => {
    const value = await original(c, args, o);
    if (c === "evaluate_comparison") {
      const response = value as ComparisonResponse;
      response.stat_labels["stat:control_rate"] = "Control Rate";
      if (response.a) response.a.visual_name = "Orochimaru (Akatsuki)";
      if (response.b) response.b.visual_name = "Uchiha Hikari";
    }
    return value;
  });
}
it("compares one CC defensive dimension with configurable Self coverage and raw-source breakdown", async () => {
  const row = profileRow({
    key: { ...key, stat_id: "stat:control_resistance" },
    a: {
      ...cell(25),
      parts: [
        {
          value: 25,
          source: {
            comparison_basis: "DEFENSIVE_EQUIVALENT",
            description: "Orochimaru Talent",
            target_label: "All enemies",
            original_action: {
              stat_id: "stat:control_rate",
              operation: "ADD_PERCENT_POINTS",
              value: -25,
            },
          },
        },
      ],
    },
    b: cell(25),
    delta: 0,
  });
  row.projection!.has_defensive_equivalent = true;
  row.projection!.audience = "TEAM";
  row.projection!.self_a = selfInfo("GUARANTEED");
  row.projection!.self_b = selfInfo("CONFIGURABLE");
  ccPresentation([row]);
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  await user.click(screen.getByRole("tab", { name: "Stats" }));
  const panel = within(screen.getByRole("tabpanel", { name: "Stats" }));
  const group = within(
    panel.getByRole("region", { name: "CC Resistance equivalent" }),
  );
  expect(group.getAllByText("25%")).toHaveLength(2);
  expect(group.getByText("0 pp")).toBeVisible();
  expect(group.getByText("Defensive equivalent")).toBeVisible();
  expect(group.getByText("Direct contribution")).toBeVisible();
  expect(group.getByText("Self eligible with compatible Nature")).toBeVisible();
  expect(group.getByText(/Water, Earth, Thunder/)).toBeVisible();
  expect(
    group.getByText("Requires assigning a compatible Nature"),
  ).toBeVisible();
  expect(group.queryByText(/Control Rate · -25/)).not.toBeInTheDocument();
  await user.click(group.getByText("Sources & breakdown"));
  expect(
    within(screen.getByRole("dialog")).getByText(
      /Control Rate · -25 pp · All enemies/,
    ),
  ).toBeVisible();
});
it("groups lowest-HP baseline and selected Self as alternatives under one stat", async () => {
  const baseline = profileRow({
    key: { ...key, stat_id: "stat:avoid_injury" },
    a: cell(75),
    b: cell(80),
    delta: 5,
  });
  baseline.projection!.status = "SCENARIO_DEPENDENT";
  baseline.projection!.audience = "SELF_ONLY";
  baseline.projection!.self_a = selfInfo("SCENARIO_DEPENDENT", false);
  baseline.projection!.self_b = selfInfo("GUARANTEED");
  baseline.projection!.coverage.different = false;
  const selected = structuredClone(baseline);
  selected.a = cell(125);
  selected.delta = -45;
  selected.projection!.self_a = selfInfo("SCENARIO_DEPENDENT", true);
  const other = structuredClone(baseline);
  other.projection!.audience = "OTHER_RECIPIENTS";
  other.a = cell(50);
  other.b = cell(0);
  other.delta = -50;
  other.projection!.included = [
    {
      side: "ALLY",
      selection: "LOWEST",
      ranking_key: "CURRENT_HP",
      quantity: 1,
    },
  ];
  ccPresentation([baseline, selected, other]);
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  const changes = within(screen.getByRole("tabpanel", { name: "Changes" }));
  expect(changes.getByText("stat changes").parentElement).toHaveTextContent(
    /^1stat changes$/,
  );
  await user.click(screen.getByRole("tab", { name: "Stats" }));
  const panel = within(screen.getByRole("tabpanel", { name: "Stats" }));
  const groups = panel.getAllByRole("region");
  expect(groups).toHaveLength(1);
  const group = within(groups[0]);
  expect(
    group.getByText(
      "Baseline · Orochimaru (Akatsuki) is not the ally with the lowest current HP",
    ),
  ).toBeVisible();
  expect(
    group.getByText(
      "If Orochimaru (Akatsuki) is the ally with the lowest current HP",
    ),
  ).toBeVisible();
  expect(group.getByText("75%")).toBeVisible();
  expect(group.getByText("125%")).toBeVisible();
  expect(group.getByText("+5 pp")).toBeVisible();
  expect(group.getByText("-45 pp")).toBeVisible();
  expect(group.getByText(/These rows are alternatives/)).toBeVisible();
  expect(group.getByText("50%")).not.toBeVisible();
  await user.click(group.getByText("Other recipients"));
  expect(group.getByText("50%")).toBeVisible();
  expect(group.queryByText(/Rank: Current HP/)).not.toBeInTheDocument();
});
it("shows one shared Nature option across all stats rather than independent Nature assumptions", async () => {
  const row = profileRow();
  ccPresentation([row]);
  const original = call.getMockImplementation()!;
  call.mockImplementation(async (c, args, o) => {
    const value = await original(c, args, o);
    if (c === "evaluate_comparison") {
      const r = value as ComparisonResponse;
      if (r.b)
        r.b.self_nature_options = [
          {
            nature: "FIRE",
            contributions: [
              {
                key: { ...key, stat_id: "stat:control_resistance" },
                value: 25,
                selection_dependent: false,
                source: {},
              },
            ],
          },
          {
            nature: "WATER",
            contributions: [
              { key, value: 30, selection_dependent: false, source: {} },
            ],
          },
        ];
    }
    return value;
  });
  const user = userEvent.setup();
  render(<Harness />);
  await addPair(user);
  const panel = within(screen.getByRole("tabpanel", { name: "Changes" }));
  expect(panel.getByText(/Each Ninja has one Nature at a time/)).toBeVisible();
  await user.click(panel.getByText("Self eligibility by Nature"));
  await user.click(panel.getByText("Fire"));
  expect(panel.getByText(/25% · Self/)).toBeVisible();
  expect(panel.getByText(/30% · Self/)).not.toBeVisible();
  await user.click(panel.getByText("Water"));
  expect(panel.getByText(/30% · Self/)).toBeVisible();
});
