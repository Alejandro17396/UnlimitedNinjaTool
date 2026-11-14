import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  CompareButton,
  ComparisonProvider,
  ComparisonView,
} from "./Comparison";
import { emptyLoadout } from "./EquipmentBuilder";
import { emptyAccessoryLoadout } from "./AccessoryBuilder";
import { setLocale } from "./i18n";
import type { BonusProgress, PiecePreview } from "./api";
import { ComparisonReader } from "./ComparisonReader";
import type {
  ComparisonDomain,
  ComparisonItem,
  ComparisonResponse,
  ComparisonSource,
  Recipe,
  SelectionSnapshot,
} from "./comparisonApi";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (s: string) => s,
}));
const call = vi.mocked(invoke);
const identity = { pack_id: "test", pack_version: "1", revision: 1 };
const names = {
  FORMATION: [],
  NINJA: ["Uchiha Hikari", "Orochimaru (Akatsuki)", "Orochimaru (Sannin)"],
  EQUIPMENT: ["Susanoo", "Black Feather", "Azure"],
  ACCESSORY: ["Senju", "Izanami", "Radiance"],
};
const list = (domain: ComparisonDomain) =>
  names[domain].map((name, i) => ({ id: `${domain}:${i}`, name }));
function Harness({ recipe }: { recipe?: Recipe }) {
  return (
    <ComparisonProvider
      revision={1}
      onNavigate={() => {}}
      onOpenInBuilder={() => {}}
      drafts={{
        equipment: emptyLoadout(),
        accessories: emptyAccessoryLoadout(),
      }}
    >
      {recipe && <CompareButton recipe={recipe} />}
      <ComparisonView />
    </ComparisonProvider>
  );
}
beforeEach(() => {
  setLocale("en");
  call.mockReset();
  call.mockImplementation(async (command, args) => {
    if (command === "list_ninjas") return list("NINJA");
    if (command === "list_equipment_sets") return list("EQUIPMENT");
    if (command === "list_accessory_sets") return list("ACCESSORY");
    if (command === "get_ninja_options")
      return { awakening_stages: [{ stage: "BASE" }, { stage: "AW2" }] };
    if (command === "list_comparison_pieces") {
      const { domain } = args as { domain: "EQUIPMENT" | "ACCESSORY" };
      return list(domain).flatMap((item) =>
        ["BASE", "R1", "R2"].map((stage) => ({
          set_id: item.id,
          piece_id: `${item.id}:piece`,
          name: "Piece",
          slot: domain === "EQUIPMENT" ? "WEAPON" : "HEADBAND",
          stage,
        })),
      );
    }
    if (String(command).startsWith("list_saved_"))
      return [
        { id: 8, name: "Recent setup" },
        { id: 2, name: "Alpha setup" },
      ];
    if (command === "capture_comparison") {
      const source = (args as { source: ComparisonSource }).source;
      if (source.kind !== "RECIPE") throw new Error("Unexpected saved capture");
      return {
        recipe: source.recipe,
        catalogue_recipe: null,
        captured_at: "now",
        origin: source.origin,
        name: "Captured",
      } satisfies SelectionSnapshot;
    }
    if (command === "evaluate_comparison")
      return {
        a: null,
        b: null,
        differences: null,
        catalogue: identity,
        stat_labels: {},
      } satisfies ComparisonResponse;
    throw new Error(`Unexpected command ${command}`);
  });
});
async function picker(
  user: ReturnType<typeof userEvent.setup>,
  domain: ComparisonDomain = "NINJA",
) {
  render(<Harness />);
  await user.click(screen.getByRole("button", { name: "Choose an item Left" }));
  const dialog = within(screen.getByRole("dialog"));
  if (domain !== "NINJA")
    await user.selectOptions(
      dialog.getByRole("combobox", { name: "Domain" }),
      domain,
    );
  await waitFor(() =>
    expect(dialog.getByRole("combobox", { name: "Item" })).toBeEnabled(),
  );
  return dialog;
}
it("uses the stages supplied by the catalogue without loading the Ninja Builder", async () => {
  const original = call.getMockImplementation()!;
  call.mockImplementation(async (command, args, opts) =>
    command === "list_ninjas"
      ? list("NINJA").map((row) => ({
          ...row,
          awakening_stages: ["BASE", "AW1"],
        }))
      : original(command, args, opts),
  );
  const user = userEvent.setup();
  const dialog = await picker(user);
  await user.click(dialog.getByRole("option", { name: "Uchiha Hikari" }));
  await user.selectOptions(
    dialog.getByRole("combobox", { name: "Variant / awakening" }),
    "AW1",
  );
  expect(
    dialog.getByRole("button", { name: "Capture selections" }),
  ).toBeEnabled();
  expect(
    call.mock.calls.some(([command]) => command === "get_ninja_options"),
  ).toBe(false);
});

it("reads recorded text immediately and only mounts the requested side and ability at its captured revision", async () => {
  const item = (name: string): ComparisonItem => {
    const recipe: Recipe = {
      type: "NINJA_BUILD",
      build: {
        profile: { character_id: name, awakening_stage: "AW1", nature: "NONE" },
        equipment: emptyLoadout(),
        accessories: emptyAccessoryLoadout(),
      },
    };
    const selection = {
      name,
      origin: "LIBRARY",
      captured_at: "",
      catalogue_recipe: null,
      recipe,
    };
    return {
      ...previewItem(selection, "ACCESSORY", "BASE"),
      domain: "NINJA",
      visual_name: name,
      recorded_prose: [
        {
          heading: "Skill",
          name: name + " skill",
          original: {
            text: "Original " + name,
            provenance: "catalogue",
            language: "en",
          },
          note: null,
        },
      ],
    };
  };
  let finish: (() => void) | undefined;
  call.mockImplementation(async (command) => {
    if (command !== "get_resolved_ninja") throw Error(String(command));
    await new Promise<void>((r) => {
      finish = r;
    });
    return {
      talent: [{ label: "Talent group", rows: [] }],
      removed_groups: [],
      pending_patches: 0,
      skills: [{ skill_id: "s", label: "Selected skill", rows: [] }],
      normal_attack: { label: "Selected attack", rows: [] },
    };
  });
  const user = userEvent.setup();
  render(
    <ComparisonReader
      a={item("Mitsuki")}
      b={item("Susano")}
      cache={new Map()}
    />,
  );
  expect(screen.getByText("Original Mitsuki")).toBeVisible();
  expect(screen.getByText("Original Susano")).toBeVisible();
  expect(call).not.toHaveBeenCalled();
  const left = () => within(screen.getAllByRole("article")[0]);
  const right = () => within(screen.getAllByRole("article")[1]);
  const toggle = () => right().getByRole("button", { name: /effects · AW1/i });
  await user.click(toggle());
  expect(call).toHaveBeenCalledWith("get_resolved_ninja", {
    characterId: "Susano",
    awakeningStage: "AW1",
    expectedRevision: 1,
  });
  await user.click(screen.getByRole("button", { name: "Talent" }));
  finish!();
  expect(toggle()).toHaveAttribute("aria-expanded", "false");
  await user.click(toggle());
  expect(
    await right().findByRole("heading", { name: "Talent group" }),
  ).toBeVisible();
  expect(right().queryByRole("heading", { name: "Selected skill" })).toBeNull();
  await user.click(screen.getByRole("button", { name: "Skill" }));
  await user.click(toggle());
  expect(
    await right().findByRole("heading", { name: "Selected skill" }),
  ).toBeVisible();
  expect(right().queryByRole("heading", { name: "Talent group" })).toBeNull();
  expect(
    right().queryByRole("heading", { name: "Selected attack" }),
  ).toBeNull();
  expect(left().queryByRole("heading", { name: "Selected skill" })).toBeNull();
  await user.click(right().getByRole("button", { name: "Close effects" }));
  expect(toggle()).toHaveFocus();
  expect(toggle()).toHaveAttribute("aria-expanded", "false");
  expect(call).toHaveBeenCalledTimes(1);
});

it("captures the chosen single piece at the displayed refinement with unavailable artwork", async () => {
  const user = userEvent.setup(),
    dialog = await picker(user, "EQUIPMENT");
  await user.click(dialog.getByRole("option", { name: "Black Feather" }));
  await user.selectOptions(
    dialog.getByRole("combobox", { name: "Variant / awakening" }),
    "R1",
  );
  await user.click(
    dialog.getByRole("checkbox", { name: "Select an individual piece" }),
  );
  expect(
    dialog.getByRole("button", { name: "Capture selections" }),
  ).toBeDisabled();
  await user.click(
    within(
      dialog.getByRole("group", { name: "Select an individual piece" }),
    ).getByRole("button"),
  );
  await user.click(dialog.getByRole("button", { name: "Capture selections" }));
  expect(call).toHaveBeenCalledWith("capture_comparison", {
    source: {
      kind: "RECIPE",
      origin: "LIBRARY",
      name: null,
      recipe: {
        type: "EQUIPMENT_PIECE",
        selection: {
          set_id: "EQUIPMENT:1",
          piece_id: "EQUIPMENT:1:piece",
          stage: "R1",
        },
      },
    },
  });
});
it.each([
  ["NINJA", "oRo", ["Orochimaru (Akatsuki)", "Orochimaru (Sannin)"]],
  ["EQUIPMENT", "bLaCk", ["Black Feather"]],
  ["ACCESSORY", "iZa", ["Izanami"]],
] as const)(
  "filters %s immediately by visible name and captures the chosen identifier",
  async (domain, query, expected) => {
    const user = userEvent.setup();
    const dialog = await picker(user, domain);
    const input = dialog.getByRole("combobox", { name: "Item" });
    await user.type(input, query);
    expect(
      dialog
        .getAllByRole("option")
        .filter((e) => e.closest('[role="listbox"]'))
        .map((e) => e.getAttribute("aria-label")),
    ).toEqual(expected);
    await user.click(dialog.getByRole("option", { name: expected[0] }));
    await waitFor(() =>
      expect(
        dialog.getByRole("button", { name: "Capture selections" }),
      ).toBeEnabled(),
    );
    await user.click(
      dialog.getByRole("button", { name: "Capture selections" }),
    );
    const source = (
      call.mock.calls.find(([c]) => c === "capture_comparison")![1] as {
        source: ComparisonSource;
      }
    ).source;
    expect(source.kind).toBe("RECIPE");
    if (source.kind !== "RECIPE") throw new Error();
    expect(source.recipe).toMatchObject(
      domain === "NINJA"
        ? {
            type: "NINJA_BASE",
            character_id: "NINJA:1",
            awakening_stage: "BASE",
          }
        : domain === "EQUIPMENT"
          ? {
              type: "EQUIPMENT_SET",
              set_id: "EQUIPMENT:1",
              stage: "BASE",
              weapon: "EQUIPMENT:1:piece",
            }
          : { type: "ACCESSORY_SET", set_id: "ACCESSORY:1", stage: "BASE" },
    );
  },
);
it("offers alphabetical Library names with keyboard navigation and Enter; editing clears the previous selection", async () => {
  const user = userEvent.setup();
  const dialog = await picker(user, "EQUIPMENT");
  const input = dialog.getByRole("combobox", { name: "Item" });
  await user.click(input);
  expect(
    within(dialog.getByRole("listbox"))
      .getAllByRole("option")
      .map((e) => e.getAttribute("aria-label")),
  ).toEqual(["Azure", "Black Feather", "Susanoo"]);
  await user.keyboard("{End}{ArrowUp}{Enter}");
  expect(input).toHaveValue("Black Feather");
  expect(input).toHaveAttribute("aria-expanded", "false");
  await waitFor(() =>
    expect(
      dialog.getByRole("button", { name: "Capture selections" }),
    ).toBeEnabled(),
  );
  await user.type(input, "x");
  expect(
    dialog.getByRole("button", { name: "Capture selections" }),
  ).toBeDisabled();
  expect(dialog.getByRole("status")).toHaveTextContent("No matching items.");
  await user.keyboard("{Enter}");
  expect(call.mock.calls.some(([c]) => c === "capture_comparison")).toBe(false);
  await user.keyboard("{Escape}");
  expect(screen.getByRole("dialog")).toBeVisible();
  expect(input).toHaveAttribute("aria-expanded", "false");
});
it("clears query and selection across Domain/Source changes, preserving Saved's recent-first order", async () => {
  const user = userEvent.setup();
  const dialog = await picker(user);
  await user.type(dialog.getByRole("combobox", { name: "Item" }), "oro");
  await user.click(
    dialog.getByRole("option", { name: "Orochimaru (Akatsuki)" }),
  );
  await user.selectOptions(
    dialog.getByRole("combobox", { name: "Domain" }),
    "ACCESSORY",
  );
  await waitFor(() =>
    expect(dialog.getByRole("combobox", { name: "Item" })).toBeEnabled(),
  );
  expect(dialog.getByRole("combobox", { name: "Item" })).toHaveValue("");
  expect(
    dialog.getByRole("button", { name: "Capture selections" }),
  ).toBeDisabled();
  await user.type(dialog.getByRole("combobox", { name: "Item" }), "iza");
  await user.click(dialog.getByRole("option", { name: "Izanami" }));
  await user.selectOptions(
    dialog.getByRole("combobox", { name: "Source" }),
    "saved",
  );
  await waitFor(() =>
    expect(dialog.getByRole("combobox", { name: "Item" })).toBeEnabled(),
  );
  const saved = dialog.getByRole("combobox", { name: "Item" });
  expect(saved).toHaveValue("");
  expect(
    dialog.getByRole("button", { name: "Capture selections" }),
  ).toBeDisabled();
  await user.click(saved);
  expect(
    within(dialog.getByRole("listbox"))
      .getAllByRole("option")
      .map((e) => e.getAttribute("aria-label")),
  ).toEqual(["Recent setup", "Alpha setup"]);
  await user.type(saved, "ALPHA");
  expect(
    within(dialog.getByRole("listbox")).getAllByRole("option"),
  ).toHaveLength(1);
  await user.keyboard("{Enter}");
  expect(saved).toHaveValue("Alpha setup");
  expect(
    dialog.getByRole("button", { name: "Capture selections" }),
  ).toBeEnabled();
  await user.selectOptions(
    dialog.getByRole("combobox", { name: "Source" }),
    "draft",
  );
  await user.selectOptions(
    dialog.getByRole("combobox", { name: "Source" }),
    "library",
  );
  await waitFor(() =>
    expect(dialog.getByRole("combobox", { name: "Item" })).toBeEnabled(),
  );
  expect(dialog.getByRole("combobox", { name: "Item" })).toHaveValue("");
  expect(
    dialog.getByRole("button", { name: "Capture selections" }),
  ).toBeDisabled();
});

function bonus(
  label: string,
  stage: string,
  kind: BonusProgress["kind"],
  required: number,
): BonusProgress {
  return {
    kind,
    label,
    threshold: required,
    current: required,
    required,
    state: "ACTIVE",
    reason: null,
    note: null,
    effective_stage: stage,
    effective_stage_label: stage,
    support: "FULL",
    potential: null,
    active: {
      heading: label,
      stage,
      rows: [],
      source_text: `${label} ${stage} source`,
      display_text: null,
      editorial_notes: [],
      piece_ids: [],
    },
  };
}
function previewItem(
  selection: SelectionSnapshot,
  domain: "EQUIPMENT" | "ACCESSORY",
  stage: string,
): ComparisonItem {
  const item: ComparisonItem = {
    selection,
    domain,
    catalogue: identity,
    source_type: "BUILD",
    equipped: domain === "EQUIPMENT" ? 6 : 8,
    total: domain === "EQUIPMENT" ? 6 : 8,
    can_open: true,
    builder_recipe: selection.recipe,
    issues: [],
    metadata: {},
    attributes: null,
    documentary: [],
    bonus_rows: {},
    effect_rows: {},
    visual_name: domain === "EQUIPMENT" ? "Black Feather" : "Izanami",
    visual_slots: {},
    piece_previews: {},
  };
  const slots =
    domain === "EQUIPMENT"
      ? ["ARMOR", "BELT", "BOOTS", "HELMET", "WEAPON", "CLOAK"]
      : [
          "HEADBAND",
          "NECKLACE",
          "PENDANT",
          "AMULET",
          "BRACELET",
          "BANGLE",
          "RING",
          "EARRING",
        ];
  slots.forEach((slot, i) => {
    const lineage = `${domain}/${slot}`;
    const piece_id = `${domain}:piece${i}`;
    const set_id = `${domain}:set`;
    const name = slot.toLowerCase();
    item.visual_slots![lineage] = {
      slot,
      name,
      set_id,
      piece_id,
      set_name: item.visual_name!,
      stage,
      asset_id: null,
    };
    item.piece_previews![lineage] = {
      slot,
      piece_id,
      set_id,
      name,
      set_name: item.visual_name!,
      stage,
      stage_label: stage,
      contribution: [
        {
          label: "Recorded stat",
          value: stage === "BASE" ? "11" : stage === "R1" ? "22" : "33",
          growth: null,
        },
      ],
      set_progress: null,
      bonuses:
        domain === "EQUIPMENT"
          ? [2, 4, 6].map((n) =>
              bonus(`${n}-piece bonus`, stage, "THRESHOLD", n),
            )
          : [
              bonus(
                `${["Force", "Chakra", "Agility", "Power"][Math.floor(i / 2)]} pair`,
                stage,
                "PAIR",
                2,
              ),
              bonus("8-piece bonus", stage, "FULL_SET", 8),
            ],
    };
  });
  return item;
}
it.each(["BASE", "R1", "R2"])(
  "opens canonical Equipment previews at captured %s, with matching piece/stats/2-4-6 bonuses",
  async (stage) => {
    const user = userEvent.setup();
    const original = call.getMockImplementation()!;
    call.mockImplementation(async (command, args, opts) => {
      if (command !== "evaluate_comparison")
        return original(command, args, opts);
      const selection = (args as { request: { a: SelectionSnapshot } }).request
        .a;
      return {
        a: previewItem(selection, "EQUIPMENT", stage),
        b: null,
        differences: null,
        catalogue: identity,
        stat_labels: {},
      };
    });
    render(
      <Harness recipe={{ type: "EQUIPMENT_BUILD", loadout: emptyLoadout() }} />,
    );
    await user.click(screen.getByRole("button", { name: "Add to Compare" }));
    const trigger = await screen.findByRole("button", {
      name: "Black Feather · weapon — Loadout preview",
    });
    await user.hover(trigger);
    const panel = within(
      await screen.findByRole("region", {
        name: "Black Feather · weapon — Loadout preview",
      }),
    );
    expect(panel.getByText("weapon", { exact: true })).toBeVisible();
    expect(panel.getByText(stage, { exact: true })).toBeVisible();
    expect(
      panel.getByText(
        stage === "BASE" ? "+11" : stage === "R1" ? "+22" : "+33",
      ),
    ).toBeVisible();
    for (const n of [2, 4, 6])
      expect(panel.getByText(`${n}-piece bonus ${stage} source`)).toBeVisible();
    expect(trigger.querySelector(".piece-image")).toBeTruthy();
    expect(
      call.mock.calls.some(
        ([c]) =>
          c === "get_equipment_builder_options" ||
          c === "list_comparison_pieces" ||
          c === "evaluate_equipment_build",
      ),
    ).toBe(false);
  },
);
it.each(["BASE", "R1", "R2"])(
  "opens canonical Accessory %s previews for each pair and the full set",
  async (stage) => {
    const user = userEvent.setup();
    const original = call.getMockImplementation()!;
    call.mockImplementation(async (command, args, opts) => {
      if (command !== "evaluate_comparison")
        return original(command, args, opts);
      const selection = (args as { request: { a: SelectionSnapshot } }).request
        .a;
      return {
        a: previewItem(selection, "ACCESSORY", stage),
        b: null,
        differences: null,
        catalogue: identity,
        stat_labels: {},
      };
    });
    render(
      <Harness
        recipe={{ type: "ACCESSORY_BUILD", loadout: emptyAccessoryLoadout() }}
      />,
    );
    await user.click(screen.getByRole("button", { name: "Add to Compare" }));
    for (const [slot, family] of [
      ["headband", "Force"],
      ["pendant", "Chakra"],
      ["bracelet", "Agility"],
      ["ring", "Power"],
    ]) {
      const label = `Izanami · ${slot} — Loadout preview`;
      const trigger = await screen.findByRole("button", { name: label });
      await user.hover(trigger);
      const panel = within(await screen.findByRole("region", { name: label }));
      expect(panel.getByText(`${family} pair ${stage} source`)).toBeVisible();
      expect(panel.getByText(`8-piece bonus ${stage} source`)).toBeVisible();
      expect(
        panel.getByText(
          stage === "BASE" ? "+11" : stage === "R1" ? "+22" : "+33",
        ),
      ).toBeVisible();
      fireEvent.keyDown(document, { key: "Escape" });
      await user.unhover(trigger);
    }
  },
);

it("does not open a preview belonging to a different captured piece or stage", async () => {
  const user = userEvent.setup();
  const original = call.getMockImplementation()!;
  call.mockImplementation(async (command, args, opts) => {
    if (command !== "evaluate_comparison") return original(command, args, opts);
    const selection = (args as { request: { a: SelectionSnapshot } }).request.a;
    const a = previewItem(selection, "EQUIPMENT", "R2");
    a.piece_previews!["EQUIPMENT/WEAPON"].stage = "BASE";
    a.piece_previews!["EQUIPMENT/WEAPON"].stage_label = "BASE";
    a.piece_previews!["EQUIPMENT/ARMOR"].piece_id = "another:armor";
    return {
      a,
      b: null,
      differences: null,
      catalogue: identity,
      stat_labels: {},
    };
  });
  render(
    <Harness recipe={{ type: "EQUIPMENT_BUILD", loadout: emptyLoadout() }} />,
  );
  await user.click(screen.getByRole("button", { name: "Add to Compare" }));
  const card = within(await screen.findByRole("article", { name: /^Left ·/ }));
  await screen.findByRole("heading", { name: "Black Feather" });
  expect(
    card.queryByRole("button", { name: /weapon — Loadout preview/ }),
  ).not.toBeInTheDocument();
  expect(
    card.queryByRole("button", { name: /armor — Loadout preview/ }),
  ).not.toBeInTheDocument();
  await user.hover(
    card.getByRole("button", { name: /belt — Loadout preview/ }),
  );
  expect(
    screen.getByRole("region", { name: /belt — Loadout preview/ }),
  ).toBeVisible();
});
