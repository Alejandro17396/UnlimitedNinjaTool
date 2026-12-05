import { useState } from "react";
import { act, render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { AccessoryBuilder, emptyAccessoryLoadout } from "./AccessoryBuilder";
import { EquipmentBuilder, emptyLoadout } from "./EquipmentBuilder";
import type {
  AccessoryLoadout,
  BonusProgress,
  CatalogueBonus,
  PiecePreview,
  SetPreview,
} from "./api";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

const bonus = (label: string, stage: string, text: string) => ({
  heading: label,
  stage,
  rows: [],
  source_text: `Source ${text}`,
  display_text: `Display ${text}`,
  editorial_notes: [],
  piece_ids: [],
});
const catalogue = (
  label: string,
  stage: string,
  family: string | null = null,
  threshold: number | null = null,
): CatalogueBonus => ({
  label,
  family,
  threshold,
  support: "FULL",
  text: bonus(label, stage, `${label} ${stage}`),
});

// ---------------- Equipment mocks
const eqOptions = ["armor", "kunai"].flatMap((kind) =>
  ["BASE", "R1"].map((stage) => ({
    set_id: "equipment_set:izanami",
    set_name: "Izanami",
    piece_id: `equipment_piece:izanami_${kind}`,
    stage,
    slot: kind === "kunai" ? "WEAPON" : "ARMOR",
    weapon_kind: kind === "kunai" ? "KUNAI" : null,
    name: kind === "kunai" ? "Kunai" : "Armor",
    stats: [
      {
        label: "Recorded stat",
        value: stage === "R1" ? "90000" : "80000",
        growth: null,
      },
    ],
    asset_id: kind === "kunai" ? "asset:izanami:kunai" : null,
  })),
);
const eqSets: SetPreview[] = [
  {
    set_id: "equipment_set:izanami",
    set_name: "Izanami",
    stages: ["BASE", "R1"].map((stage) => ({
      stage,
      stage_label: stage,
      bonuses: [2, 4, 6].map((n) =>
        catalogue(`${n}-piece bonus`, stage, null, n),
      ),
    })),
  },
];

// ---------------- Accessory mocks
const accOptions = [
  ...["BASE", "R1"].flatMap((stage) =>
    ["headband", "necklace"].map((slot) => ({
      set_id: "accessory_set:izanami",
      set_name: "Izanami",
      piece_id: `accessory_piece:izanami_${slot}`,
      stage,
      stage_label: stage,
      slot: slot.toUpperCase(),
      attribute_family: "FORCE",
      pair_family: "FORCE",
      name: `Izanami ${slot[0].toUpperCase()}${slot.slice(1)}`,
      stats: [
        {
          label: "Force",
          value: stage === "R1" ? "69500" : "68000",
          growth: null,
        },
      ],
      asset_id: null,
    })),
  ),
  {
    set_id: "accessory_set:senju",
    set_name: "Senju",
    piece_id: "accessory_piece:senju_headband",
    stage: "UNSPECIFIED",
    stage_label: "Stage not recorded",
    slot: "HEADBAND",
    attribute_family: "FORCE",
    pair_family: "FORCE",
    name: "Senju Headband",
    stats: [{ label: "Force", value: "46000", growth: null }],
    asset_id: null,
  },
];
const accSets: SetPreview[] = [
  {
    set_id: "accessory_set:izanami",
    set_name: "Izanami",
    stages: ["BASE", "R1"].map((stage) => ({
      stage,
      stage_label: stage,
      bonuses: [
        catalogue("Force pair", stage, "FORCE"),
        catalogue("Chakra pair", stage, "CHAKRA"),
        catalogue("8-piece bonus", stage, null, 8),
      ],
    })),
  },
  {
    set_id: "accessory_set:senju",
    set_name: "Senju",
    stages: [
      {
        stage: "UNSPECIFIED",
        stage_label: "Stage not recorded",
        bonuses: [
          catalogue("Force pair", "UNSPECIFIED", "FORCE"),
          catalogue("8-piece bonus", "UNSPECIFIED", null, 8),
        ],
      },
    ],
  },
];

// The evaluation stand-in returns whatever preview a test prepared: React must render it as is.
let previews: PiecePreview[] = [];
const build = {
  equipped: [],
  complete: false,
  summary: [],
  ledger: [],
  conditional_effects: [],
  raw: {},
};
beforeEach(() => {
  previews = [];
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command) => {
    switch (command) {
      case "get_equipment_builder_options":
        return { pieces: eqOptions, sets: eqSets };
      case "evaluate_equipment_build":
        return { ...build, active_bonuses: [], previews };
      case "get_accessory_builder_options":
        return { pieces: accOptions, sets: accSets };
      case "evaluate_accessory_build":
        return {
          ...build,
          pairs: [],
          full_set: {},
          active_bonuses: [],
          previews,
        };
      default:
        throw new Error(String(command));
    }
  });
});

function EquipmentHarness() {
  const [value, setValue] = useState(emptyLoadout);
  return <EquipmentBuilder loadout={value} onChange={setValue} />;
}
function AccessoryHarness({ initial }: { initial?: AccessoryLoadout }) {
  const [value, setValue] = useState(initial ?? emptyAccessoryLoadout());
  return <AccessoryBuilder loadout={value} onChange={setValue} />;
}
const libraryTrigger = (title: string) =>
  screen.getByRole("button", { name: `${title} — Library preview` });
const panel = (title: string, kind = "Library") =>
  screen.getByRole("region", { name: `${title} — ${kind} preview` });
async function add(
  user: ReturnType<typeof userEvent.setup>,
  library: HTMLElement,
  title: string,
  stage?: string,
) {
  const search = within(library).getByRole("searchbox");
  await user.clear(search);
  await user.type(search, title);
  await user.click(
    within(library).getByRole("button", {
      name: new RegExp(`^(Add|Replace) ${title}$`),
    }),
  );
  if (stage)
    await user.click(
      within(library).getByRole("button", { name: `${stage} ${title}` }),
    );
}

// ---------------------------------------------------------------- Library previews
it("Equipment Library preview shows the piece, set, type, chosen stage, stats and bonuses", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  await screen.findByRole("region", { name: "Equipment Library" });
  await user.hover(libraryTrigger("Izanami Armor"));
  const p = panel("Izanami Armor");
  expect(p).toHaveTextContent("Izanami Armor");
  expect(p).toHaveTextContent("Set: Izanami · Type: Armor");
  expect(p).toHaveTextContent("Recorded stat +80000");
  for (const n of [2, 4, 6])
    expect(p).toHaveTextContent(`Display ${n}-piece bonus BASE`);
  // Source text stays reachable through the existing "Original source" disclosure.
  expect(within(p).getAllByText("Original source")).toHaveLength(3);
  expect(within(p).getByText("Source 2-piece bonus BASE")).toBeInTheDocument();
  // The stage shown is selectable and drives stats and bonuses together.
  expect(within(p).getByText("BASE", { selector: ".tag" })).toBeInTheDocument();
  await user.click(within(p).getByRole("button", { name: "R1" }));
  expect(within(p).getByText("R1", { selector: ".tag" })).toBeInTheDocument();
  expect(p).toHaveTextContent("Recorded stat +90000");
  expect(p).toHaveTextContent("Display 4-piece bonus R1");
  expect(p).not.toHaveTextContent("Display 4-piece bonus BASE");
});

it("Library previews never depend on the current build", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  const library = await screen.findByRole("region", {
    name: "Equipment Library",
  });
  await add(user, library, "Izanami Armor", "R1");
  await user.clear(within(library).getByRole("searchbox"));
  await user.hover(libraryTrigger("Izanami Armor"));
  const p = panel("Izanami Armor");
  // Default stage is the first recorded one, not the equipped R1; no build vocabulary appears.
  expect(within(p).getByText("BASE", { selector: ".tag" })).toBeInTheDocument();
  for (const text of [
    "ACTIVE",
    "INCOMPLETE",
    "Potential",
    "Active bonus",
    "/6",
  ])
    expect(p).not.toHaveTextContent(text);
});

it("the placeholder or the image acts as the preview trigger", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  await screen.findByRole("region", { name: "Equipment Library" });
  const armor = libraryTrigger("Izanami Armor");
  const placeholder = within(armor).getByRole("img", { name: /Izanami Armor/ });
  expect(placeholder.className).toContain("media-placeholder");
  await user.hover(placeholder);
  expect(panel("Izanami Armor")).toBeInTheDocument();
  await user.unhover(placeholder);
  await waitFor(() =>
    expect(
      screen.queryByRole("region", { name: /Library preview/ }),
    ).toBeNull(),
  );
  const image = within(libraryTrigger("Izanami Kunai")).getByRole("img");
  expect(image.tagName).toBe("IMG");
  await user.hover(image);
  expect(panel("Izanami Kunai")).toBeInTheDocument();
});

it("Accessory Library preview shows slot, family, its own pair and the 8-piece bonus", async () => {
  const user = userEvent.setup();
  render(<AccessoryHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  await screen.findByRole("region", { name: "Accessory Library" });
  await user.hover(libraryTrigger("Izanami Headband"));
  const p = panel("Izanami Headband");
  expect(p).toHaveTextContent("Set: Izanami · Slot: Headband (Force)");
  expect(p).toHaveTextContent("Force +68000");
  expect(p).toHaveTextContent("Display Force pair BASE");
  expect(p).toHaveTextContent("Display 8-piece bonus BASE");
  expect(p).not.toHaveTextContent("Chakra pair");
  await user.click(within(p).getByRole("button", { name: "R1" }));
  expect(p).toHaveTextContent("Force +69500");
  expect(p).toHaveTextContent("Display Force pair R1");
  expect(within(p).getAllByText("Original source").length).toBe(2);
});

it("an unrecorded stage is shown as such, without a stage switch and never as BASE", async () => {
  const user = userEvent.setup();
  render(<AccessoryHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  await screen.findByRole("region", { name: "Accessory Library" });
  await user.hover(libraryTrigger("Senju Headband"));
  const p = panel("Senju Headband");
  expect(
    within(p).getByText("Stage not recorded", { selector: ".tag" }),
  ).toBeInTheDocument();
  expect(within(p).queryByRole("group", { name: "Preview stage" })).toBeNull();
  expect(p).toHaveTextContent("Display Force pair UNSPECIFIED");
  expect(p).not.toHaveTextContent("BASE");
});

// ---------------------------------------------------------------- hover / pin behaviour
it("hover opens temporarily, click pins, another trigger replaces the pin, Escape and outside click close", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  await screen.findByRole("region", { name: "Equipment Library" });
  const armor = libraryTrigger("Izanami Armor");
  const kunai = libraryTrigger("Izanami Kunai");
  const anyPanel = () =>
    screen.queryByRole("region", { name: /Library preview/ });
  // Temporary: closes when the pointer leaves.
  await user.hover(armor);
  expect(anyPanel()).not.toBeNull();
  await user.unhover(armor);
  await waitFor(() => expect(anyPanel()).toBeNull());
  // Pinned: survives leaving the trigger.
  await user.click(armor);
  expect(armor).toHaveAttribute("aria-expanded", "true");
  await user.unhover(armor);
  await new Promise((r) => setTimeout(r, 300));
  expect(panel("Izanami Armor")).toBeInTheDocument();
  // Clicking another trigger changes the pinned preview.
  await user.click(kunai);
  await waitFor(() =>
    expect(
      screen.queryByRole("region", { name: "Izanami Armor — Library preview" }),
    ).toBeNull(),
  );
  expect(panel("Izanami Kunai")).toBeInTheDocument();
  // Escape closes the pinned preview.
  await user.keyboard("{Escape}");
  await waitFor(() => expect(anyPanel()).toBeNull());
  // Clicking outside closes it too.
  await user.click(armor);
  expect(anyPanel()).not.toBeNull();
  await user.click(document.body);
  await waitFor(() => expect(anyPanel()).toBeNull());
});

it("moving from the trigger into the popover does not close it (no flicker)", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  await screen.findByRole("region", { name: "Equipment Library" });
  const armor = libraryTrigger("Izanami Armor");
  await user.hover(armor);
  const p = panel("Izanami Armor");
  await user.unhover(armor);
  await user.hover(p);
  await new Promise((r) => setTimeout(r, 350));
  expect(panel("Izanami Armor")).toBeInTheDocument();
  // Its interactive content stays usable while hovered.
  await user.click(within(p).getByRole("button", { name: "R1" }));
  expect(p).toHaveTextContent("Display 2-piece bonus R1");
  // Focus is inside the panel now, so leaving with the pointer keeps it; an outside click closes it.
  await user.click(document.body);
  await waitFor(() =>
    expect(
      screen.queryByRole("region", { name: /Library preview/ }),
    ).toBeNull(),
  );
});

it("the keyboard can open the preview from the trigger", async () => {
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  await screen.findByRole("region", { name: "Equipment Library" });
  act(() => libraryTrigger("Izanami Armor").focus());
  expect(panel("Izanami Armor")).toBeInTheDocument();
  await user.keyboard("{Escape}");
  await waitFor(() =>
    expect(
      screen.queryByRole("region", { name: /Library preview/ }),
    ).toBeNull(),
  );
});

// ---------------------------------------------------------------- Current Loadout previews
const row = (over: Partial<BonusProgress>): BonusProgress => ({
  kind: "PAIR",
  label: "Force pair",
  threshold: null,
  current: 1,
  required: 2,
  state: "INCOMPLETE",
  reason: null,
  note: null,
  effective_stage: null,
  effective_stage_label: null,
  support: null,
  active: null,
  potential: null,
  ...over,
});
const accessoryPreview = (
  stage: string,
  stageLabel: string,
  bonuses: BonusProgress[],
): PiecePreview => ({
  slot: "HEADBAND",
  piece_id: "accessory_piece:izanami_headband",
  set_id: "accessory_set:izanami",
  set_name: "Izanami",
  name: "Izanami Headband",
  stage,
  stage_label: stageLabel,
  contribution: [{ label: "Force", value: "69500", growth: null }],
  set_progress: null,
  bonuses,
});
async function inspectHeadband(
  user: ReturnType<typeof userEvent.setup>,
  stage: string,
) {
  render(<AccessoryHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  const library = await screen.findByRole("region", {
    name: "Accessory Library",
  });
  await add(user, library, "Izanami Headband", stage);
  const loadout = screen.getByRole("region", { name: "Current Loadout" });
  const trigger = await within(loadout).findByRole("button", {
    name: "Izanami Headband — Loadout preview",
  });
  await user.hover(trigger);
  return panel("Izanami Headband", "Loadout");
}

it("incomplete pair and full set: contribution, progress and labelled potential bonuses", async () => {
  previews = [
    accessoryPreview("R1", "R1", [
      row({
        reason: "Missing Necklace",
        potential: {
          stage: "R1",
          stage_label: "R1",
          support: "PARTIAL",
          bonus: bonus("Force pair", "R1", "potential force R1"),
        },
      }),
      row({
        kind: "FULL_SET",
        label: "Izanami full set",
        threshold: 8,
        required: 8,
        reason: "Needs 7 more Izanami pieces",
        potential: {
          stage: "R1",
          stage_label: "R1",
          support: "PARTIAL",
          bonus: bonus("Izanami full set", "R1", "potential full R1"),
        },
      }),
    ]),
  ];
  const user = userEvent.setup();
  await inspectHeadband(user, "R1");
  const p = await waitFor(() => {
    const el = panel("Izanami Headband", "Loadout");
    expect(el).toHaveTextContent("Force +69500");
    return el;
  });
  const pair = within(p).getByRole("region", { name: "Force pair" });
  expect(pair).toHaveTextContent("Force pair1/2◐INCOMPLETE");
  expect(pair).toHaveTextContent("Missing Necklace");
  expect(pair).toHaveTextContent("Potential bonus · R1");
  expect(pair).toHaveTextContent("Display potential force R1");
  const full = within(p).getByRole("region", { name: "Izanami full set" });
  expect(full).toHaveTextContent("Izanami full set1/8◐INCOMPLETE");
  // Potential is never presented as active.
  expect(p).not.toHaveTextContent("Active bonus");
  expect(
    within(pair).getByText(/Not active and not part of the build/),
  ).toBeInTheDocument();
});

it("active mixed-stage pair shows the effective stage and the real bonus, from the DTO alone", async () => {
  // One piece is equipped, yet the prepared DTO says ACTIVE: React must not recompute it.
  previews = [
    accessoryPreview("R1", "R1", [
      row({
        current: 2,
        state: "ACTIVE",
        effective_stage: "BASE",
        effective_stage_label: "BASE",
        note: "Effective stage limited by Necklace (BASE)",
        support: "PARTIAL",
        active: bonus("Force pair", "BASE", "real force BASE"),
      }),
    ]),
  ];
  const user = userEvent.setup();
  await inspectHeadband(user, "R1");
  const p = await waitFor(() => {
    const el = panel("Izanami Headband", "Loadout");
    expect(el).toHaveTextContent("ACTIVE");
    return el;
  });
  const pair = within(p).getByRole("region", { name: "Force pair" });
  expect(pair).toHaveTextContent("Force pair2/2 · BASE✓ACTIVE");
  expect(pair).toHaveTextContent("Active bonus · BASE");
  expect(pair).toHaveTextContent("Display real force BASE");
  expect(pair).toHaveTextContent("Effective stage limited by Necklace (BASE)");
  expect(pair).not.toHaveTextContent("Potential");
});

it("blocked and unavailable states use their own label, text and no bonus", async () => {
  previews = [
    accessoryPreview("R1", "R1", [
      row({
        current: 2,
        state: "BLOCKED",
        reason: "Incompatible sets: Izanami and Radiance",
      }),
      row({
        kind: "FULL_SET",
        label: "Izanami full set",
        required: 8,
        state: "UNAVAILABLE",
        reason: "No 8-piece bonus is recorded for this stage combination",
      }),
    ]),
  ];
  const user = userEvent.setup();
  await inspectHeadband(user, "R1");
  const p = await waitFor(() => {
    const el = panel("Izanami Headband", "Loadout");
    expect(el).toHaveTextContent("BLOCKED");
    return el;
  });
  const pair = within(p).getByRole("region", { name: "Force pair" });
  expect(pair).toHaveTextContent("2/2");
  expect(pair).toHaveTextContent("BLOCKED");
  expect(pair).toHaveTextContent("Incompatible sets: Izanami and Radiance");
  expect(pair).not.toHaveTextContent("bonus ·");
  const full = within(p).getByRole("region", { name: "Izanami full set" });
  expect(full).toHaveTextContent("UNAVAILABLE");
  // The state is carried by text and icon, not only by colour.
  expect(pair.querySelector(".status-blocked")).toHaveTextContent("✕BLOCKED");
  expect(full.querySelector(".status-unavailable")).toHaveTextContent(
    "–UNAVAILABLE",
  );
});

it("an unrecorded stage stays unrecorded in the contextual preview", async () => {
  previews = [
    {
      ...accessoryPreview("UNSPECIFIED", "Stage not recorded", [
        row({
          current: 2,
          state: "ACTIVE",
          effective_stage: "UNSPECIFIED",
          effective_stage_label: "Stage not recorded",
          active: bonus("Force pair", "UNSPECIFIED", "senju force"),
        }),
      ]),
      piece_id: "accessory_piece:senju_headband",
      set_id: "accessory_set:senju",
      set_name: "Senju",
      name: "Senju Headband",
    },
  ];
  const user = userEvent.setup();
  render(<AccessoryHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  const library = await screen.findByRole("region", {
    name: "Accessory Library",
  });
  await add(user, library, "Senju Headband");
  const loadout = screen.getByRole("region", { name: "Current Loadout" });
  await user.hover(
    await within(loadout).findByRole("button", {
      name: "Senju Headband — Loadout preview",
    }),
  );
  const p = await waitFor(() => {
    const el = panel("Senju Headband", "Loadout");
    expect(el).toHaveTextContent("ACTIVE");
    return el;
  });
  expect(p).toHaveTextContent("2/2 · Stage not recorded");
  expect(p).not.toHaveTextContent("BASE");
});

it("a preview from an older evaluation is not shown as current", async () => {
  previews = [accessoryPreview("BASE", "BASE", [row({})])];
  const user = userEvent.setup();
  await inspectHeadband(user, "R1");
  const p = panel("Izanami Headband", "Loadout");
  expect(within(p).getByRole("status")).toHaveTextContent(
    "Updating preview...",
  );
  expect(p).not.toHaveTextContent("INCOMPLETE");
});

it("only equipped slots have a loadout preview trigger", async () => {
  previews = [accessoryPreview("R1", "R1", [row({})])];
  const user = userEvent.setup();
  await inspectHeadband(user, "R1");
  const loadout = screen.getByRole("region", { name: "Current Loadout" });
  expect(
    within(loadout).getAllByRole("button", { name: /Loadout preview/ }),
  ).toHaveLength(1);
});

it("Equipment loadout preview explains only the inspected set, as resolved by Rust", async () => {
  const threshold = (n: number, over: Partial<BonusProgress>): BonusProgress =>
    row({
      kind: "THRESHOLD",
      label: `${n}-piece bonus`,
      threshold: n,
      required: n,
      current: Math.min(2, n),
      ...over,
    });
  previews = [
    {
      slot: "ARMOR",
      piece_id: "equipment_piece:izanami_armor",
      set_id: "equipment_set:izanami",
      set_name: "Izanami",
      name: "Armor",
      stage: "BASE",
      stage_label: "BASE",
      contribution: [{ label: "Recorded stat", value: "80000", growth: null }],
      set_progress: { current: 2, required: 6 },
      bonuses: [
        threshold(2, {
          state: "ACTIVE",
          effective_stage: "R2",
          effective_stage_label: "R2",
          active: bonus("2-piece bonus", "R2", "real 2 R2"),
        }),
        threshold(4, {
          reason: "Needs 2 more Izanami pieces",
          potential: {
            stage: "BASE",
            stage_label: "BASE",
            support: "FULL",
            bonus: bonus("4-piece bonus", "BASE", "potential 4 BASE"),
          },
        }),
        threshold(6, { current: 2, reason: "Needs 4 more Izanami pieces" }),
      ],
    },
  ];
  const user = userEvent.setup();
  render(<EquipmentHarness />);
  await userEvent.click(
    await screen.findByRole("button", { name: "Browse by piece" }),
  );
  const library = await screen.findByRole("region", {
    name: "Equipment Library",
  });
  await add(user, library, "Izanami Armor", "BASE");
  const loadout = screen.getByRole("region", { name: "Current Loadout" });
  await user.hover(
    await within(loadout).findByRole("button", {
      name: "Izanami Armor — Loadout preview",
    }),
  );
  const p = await waitFor(() => {
    const el = panel("Izanami Armor", "Loadout");
    expect(el).toHaveTextContent("Izanami · 2/6");
    return el;
  });
  const two = within(p).getByRole("region", { name: "2-piece bonus" });
  expect(two).toHaveTextContent("2-piece bonus2/2 · R2✓ACTIVE");
  expect(two).toHaveTextContent("Active bonus · R2");
  expect(two).toHaveTextContent("Display real 2 R2");
  const four = within(p).getByRole("region", { name: "4-piece bonus" });
  expect(four).toHaveTextContent("4-piece bonus2/4◐INCOMPLETE");
  expect(four).toHaveTextContent("Potential bonus · BASE");
  expect(four).not.toHaveTextContent("Active bonus");
  expect(
    within(p).getByRole("region", { name: "6-piece bonus" }),
  ).toHaveTextContent("2/6◐INCOMPLETE");
  expect(p).toHaveTextContent("Recorded stat +80000");
});

it("Library and Loadout previews share one popover controller: only one is visible", async () => {
  previews = [accessoryPreview("R1", "R1", [row({})])];
  const user = userEvent.setup();
  await inspectHeadband(user, "R1");
  expect(screen.getAllByRole("region", { name: /preview/ })).toHaveLength(1);
  await user.click(libraryTrigger("Izanami Headband"));
  await waitFor(() =>
    expect(
      screen.queryByRole("region", { name: /Loadout preview/ }),
    ).toBeNull(),
  );
  expect(panel("Izanami Headband", "Library")).toBeInTheDocument();
});
