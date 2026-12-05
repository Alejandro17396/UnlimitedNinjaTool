import { useState } from "react";
import { render, screen, within, waitFor, act } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, afterEach, describe, expect, it, vi } from "vitest";
import { setLocale, useLocale } from "./i18n";
import { ActionsContext } from "./ComparisonActions";
import { invoke } from "@tauri-apps/api/core";
import App from "./App";
import {
  NinjaBuilder,
  emptyNinjaSession,
  type NinjaSession,
} from "./NinjaBuilder";
import type {
  AccessoryLoadout,
  ComposedConditional,
  ComposedContribution,
  Detail,
  EquipmentLoadout,
  NinjaBuild,
  NinjaBuildDraft,
  NinjaOptions,
  SavedLoadout,
  SavedNinjaBuild,
  Summary,
  WeaponRule,
} from "./api";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));
afterEach(() => setLocale("en"));

// ---- a stand-in for the Rust commands ------------------------------------------------------
// It answers what Rust answers (typed Ninja data, weapon rules, issues, the composed result) so
// that these tests exercise the React side of the contract: what is asked, when, and how the
// answer is presented. The real rules are tested in Rust and in the desktop smoke test.

const cap = (s: string) => s[0].toUpperCase() + s.slice(1).toLowerCase();
const ninjas: Summary[] = [
  {
    id: "ninja:natsu",
    name: "Natsu Dragneel",
    role: "Support",
    role_code: "SUPPORT",
    combat_type: "Genjutsu",
    combat_type_code: "GENJUTSU",
    rating: "SSR",
    awakening_stages: ["BASE", "AW1", "AW2"],
    portrait_id: null,
  },
  {
    id: "ninja:shodai",
    name: "Shodai Hokage",
    role: "Assaulter",
    role_code: "ASSAULTER",
    combat_type: "Taijutsu",
    combat_type_code: "TAIJUTSU",
    rating: "SR",
    awakening_stages: ["BASE", "AW1", "AW2", "AW3"],
    portrait_id: null,
  },
  ...Array.from({ length: 12 }, (_, i) => ({
    id: `ninja:filler_${i}`,
    name: `Filler Ninja ${String(i).padStart(2, "0")}`,
    role: "Vanguard",
    role_code: "VANGUARD",
    combat_type: "Ninjutsu",
    combat_type_code: "NINJUTSU",
    rating: null,
    awakening_stages: ["BASE"],
    portrait_id: null,
  })),
];
const stageLabel = (stage: string) =>
  stage === "BASE" ? "No awakening" : `Awakening ${stage.slice(2)}`;
const attributes = (ninja: Summary) => [
  {
    code: "FORCE",
    label: "Force",
    stat_id: "stat:force",
    value: 44000,
    growth: 44,
  },
  {
    code: "CHAKRA",
    label: "Chakra",
    stat_id: "stat:chakra",
    value: 22000,
    growth: 22,
  },
  {
    code: "AGILITY",
    label: "Agility",
    stat_id: "stat:agility",
    value: 42000,
    growth: 42,
  },
  {
    code: "POWER",
    label: "Power",
    stat_id: "stat:power",
    value: ninja.id === "ninja:natsu" ? 400000 : 420000,
    growth: 40,
  },
];
const weaponRules = (ninja: Summary): WeaponRule[] =>
  ["KUNAI", "SHURIKEN", "SCROLL"].map((kind) => {
    const fits =
      (kind === "SCROLL") === (ninja.combat_type_code === "GENJUTSU");
    return {
      kind,
      label: cap(kind),
      compatibility: fits ? "COMPATIBLE" : "INCOMPATIBLE",
      reason: fits
        ? null
        : `${cap(kind)} is incompatible with this ${ninja.combat_type} Ninja`,
    };
  });
const optionsOf = (id: string): NinjaOptions => {
  const ninja = ninjas.find((n) => n.id === id)!;
  return {
    character_id: id,
    name: ninja.name,
    portrait_id: null,
    role: { code: ninja.role_code!, label: ninja.role! },
    combat_type: { code: ninja.combat_type_code!, label: ninja.combat_type! },
    rating: ninja.rating ?? null,
    attributes: attributes(ninja) as NinjaOptions["attributes"],
    awakening_stages: ninja.awakening_stages!.map((stage) => ({
      stage,
      label: stageLabel(stage),
    })),
    natures: ["NONE", "FIRE", "WATER", "EARTH", "WIND", "THUNDER"].map(
      (code) => ({
        code,
        label: cap(code),
      }),
    ),
    weapon_rules: weaponRules(ninja),
  };
};

const kinds = [
  "kunai",
  "shuriken",
  "scroll",
  "armor",
  "headband",
  "cloak",
  "boots",
  "belt",
];
const accessorySlots = [
  "headband",
  "necklace",
  "pendant",
  "amulet",
  "bangle",
  "bracelet",
  "gloves",
  "ring",
];
const equipmentOptions = ["BASE", "R2"].flatMap((stage) =>
  kinds.map((kind) => ({
    set_id: "equipment_set:yin_yang",
    set_name: "Yin-Yang",
    piece_id: `equipment_piece:yin_yang_${kind}`,
    stage,
    slot: ["kunai", "shuriken", "scroll"].includes(kind)
      ? "WEAPON"
      : kind.toUpperCase(),
    weapon_kind: ["kunai", "shuriken", "scroll"].includes(kind)
      ? kind.toUpperCase()
      : null,
    name: cap(kind),
    stats: [{ label: "Recorded stat", value: "82000", growth: null }],
    asset_id: null,
  })),
);
const families = ["FORCE", "CHAKRA", "AGILITY", "POWER"];
const accessoryOptions = accessorySlots.map((slot, i) => ({
  set_id: "accessory_set:senju",
  set_name: "Senju",
  piece_id: `accessory_piece:senju_${slot}`,
  stage: "UNSPECIFIED",
  stage_label: "Stage not recorded",
  slot: slot.toUpperCase(),
  attribute_family: families[i >> 1],
  pair_family: families[i >> 1],
  name: `Senju ${cap(slot)}`,
  stats: [{ label: "Recorded stat", value: "68000", growth: null }],
  asset_id: null,
}));

const percent = {
  id: "ADD_PERCENT_POINTS|ADDITIVE",
  label: "Percentage points",
  unit: "%",
};
const equipmentSemantic = {
  scopes: [
    {
      id: "2",
      label: "2-piece",
      short_label: "2-piece",
      unit: "set",
      aggregation: false,
      projection: false,
    },
  ],
  stages: [
    { stage: "BASE", label: "BASE" },
    { stage: "R2", label: "R2" },
  ],
  stats: [{ stat_id: "stat:attack", label: "Attack", kinds: [percent] }],
};
const filterAnswer = (value: number) => ({
  scope: "2",
  aggregation: "BONUS_ONLY",
  evaluated_sets: 1,
  matches: [
    {
      set_id: "equipment_set:yin_yang",
      set_name: "Yin-Yang",
      stages: [
        {
          stage: "R2",
          stage_label: "R2",
          ignored_effects: 0,
          criteria: [
            {
              stat_id: "stat:attack",
              stat_label: "Attack",
              kind_id: null,
              kind_label: null,
              comparator: "GTE",
              comparator_symbol: ">=",
              required: value,
              required_text: `${value}%`,
              calculated: 12,
              calculated_text: "+12%",
              matched: true,
              contributions: [],
            },
          ],
        },
      ],
    },
  ],
});

const row = (
  id: number,
  origin: "NINJA" | "EQUIPMENT" | "ACCESSORY",
  stat: string,
  value: string,
  source: string,
  flagged = false,
): ComposedContribution => ({
  id: String(id),
  stat,
  value,
  operation: "Add Percent Points",
  cap: "Not specified",
  stacking: "Additive",
  source,
  origin,
  provenance: { origin },
  flagged,
});
const count = (l: object) => Object.values(l).filter(Boolean).length;
const pieceKind = (id: string) => id.split("_").pop()!;

function evaluate(build: NinjaBuildDraft): NinjaBuild {
  const ninja = ninjas.find((n) => n.id === build.profile.character_id)!;
  const rules = weaponRules(ninja);
  const weapon = build.equipment.weapon;
  const rule = weapon
    ? rules.find((r) => r.kind === pieceKind(weapon.piece_id).toUpperCase())
    : undefined;
  const issues: NinjaBuild["issues"] =
    rule?.compatibility === "INCOMPATIBLE"
      ? [
          {
            scope: "EQUIPMENT",
            slot: "WEAPON",
            code: "INCOMPATIBLE_WEAPON",
            message: rule.reason!,
          },
        ]
      : [];
  const eq = count(build.equipment);
  const ac = count(build.accessories);
  const ledger: ComposedContribution[] = [
    row(0, "NINJA", "Speed", "+93%", `${ninja.name} · Talent`),
    ...(eq
      ? [
          row(
            1,
            "EQUIPMENT",
            "Strategy Attack",
            "+82000",
            "Yin-Yang R2 Scroll",
            !!issues.length,
          ),
        ]
      : []),
    ...(ac ? [row(2, "ACCESSORY", "Force", "+60%", "Senju Headband")] : []),
  ];
  const conditional: ComposedConditional[] = [
    {
      id: "0",
      origin: "NINJA",
      provenance: { origin: "NINJA" },
      source: `${ninja.name} · Talent`,
      support: "FULL",
      timing: "IMMEDIATE",
      reasons: [
        {
          code: "FORMATION_CONTEXT_REQUIRED",
          category: "FORMATION",
          explanation:
            "Needs allies, enemies or a formation; a single-Ninja build has none.",
        },
      ],
      rows: [],
    },
    ...(eq
      ? [
          {
            id: "1",
            origin: "EQUIPMENT" as const,
            provenance: { origin: "EQUIPMENT" as const },
            source: "Yin-Yang R2 2-piece",
            support: "PARTIAL",
            timing: "IMMEDIATE",
            reasons: [
              {
                code: "SCENARIO_TRIGGER",
                category: "TRIGGER",
                explanation:
                  "Needs an event; nothing is executed without a scenario.",
              },
            ],
            rows: [],
          },
        ]
      : []),
  ];
  const pairs = families.map((family, i) => ({
    family,
    category: cap(family),
    slots: [],
    state: (ac > i * 2 ? "ACTIVE" : "MISSING_PIECES") as
      "ACTIVE" | "MISSING_PIECES",
    active: ac > i * 2,
    reason: ac > i * 2 ? null : "Missing pieces",
    set_id: null,
    set_name: ac > i * 2 ? "Senju" : null,
    stage: null,
    stage_label: ac > i * 2 ? "Stage not recorded" : null,
    support: null,
    bonus: null,
  }));
  return {
    status: issues.length ? "NEEDS_ATTENTION" : "VALID",
    issues,
    ninja: {
      character_id: ninja.id,
      name: ninja.name,
      portrait_id: null,
      role: { code: ninja.role_code!, label: ninja.role! },
      combat_type: { code: ninja.combat_type_code!, label: ninja.combat_type! },
      rating: ninja.rating ?? null,
      nature: { code: build.profile.nature, label: cap(build.profile.nature) },
      awakening: {
        stage: build.profile.awakening_stage,
        label: stageLabel(build.profile.awakening_stage),
      },
      awakening_available: true,
      attributes: attributes(ninja).map((a) => ({
        ...a,
        contributions:
          a.code === "FORCE" && ac
            ? [row(0, "ACCESSORY", "Force", "+60%", "Senju Headband")]
            : [],
      })) as NinjaBuild["ninja"]["attributes"],
      evaluated: true,
      nature_selector_effects:
        ninja.id === "ninja:natsu" && build.profile.awakening_stage !== "BASE"
          ? 1
          : 0,
      static_contributions: 1,
    },
    equipment: {
      equipped: eq,
      total: 6,
      complete: eq === 6,
      evaluated: true,
      slots: [],
      summary: eq
        ? [{ label: null, text: `Yin-Yang ×${eq}`, detail: "R2", state: "SET" }]
        : [],
      active_bonuses:
        eq >= 2
          ? [
              {
                set_id: "equipment_set:yin_yang",
                set_name: "Yin-Yang",
                threshold: 2,
                support: "FULL",
                text: {
                  heading: "2-piece bonus",
                  stage: "R2",
                  rows: [],
                  source_text: null,
                  piece_ids: [],
                },
              },
            ]
          : [],
      previews: [],
    },
    accessories: {
      equipped: ac,
      total: 8,
      complete: ac === 8,
      evaluated: true,
      slots: [],
      summary: [],
      pairs,
      full_set: {
        family: null,
        category: null,
        slots: [],
        state: "MISSING_PIECES",
        active: false,
        reason: `${ac} / 8 pieces equipped`,
        set_id: null,
        set_name: null,
        stage: null,
        stage_label: null,
        support: null,
        bonus: null,
      },
      active_bonuses: [],
      previews: [],
    },
    summary: [
      {
        id: "0",
        stat: "Speed",
        value: "+93%",
        operation: "Add Percent Points",
        cap: "Not specified",
        stacking: "Additive",
        source: "1 contributions",
      },
    ],
    ledger,
    conditional_effects: conditional,
    immunities: [
      {
        mechanic_id: "ALL_CC",
        mechanic: "All Cc",
        value: null,
        source: `${ninja.name} · Talent`,
      },
    ],
    unresolved_stats: [
      {
        stat_id: "stat:physical_attack",
        stat: "Physical Attack",
        reason: "UNRESOLVED_FORMULA",
        explanation:
          "The formula that turns attributes into this stat is not known.",
      },
    ],
    warnings: [],
    raw: { summary: [{ ledger_indices: [0] }] },
  };
}

type Draft = Record<
  string,
  { set_id: string; piece_id: string; stage: string } | null
>;
const savedRow = (
  id: number,
  kind: "equipment" | "accessory",
  name: string,
  loadout: Draft,
): SavedLoadout => {
  const slots = Object.entries(loadout).map(([slot, s]) => ({
    slot: slot.toUpperCase(),
    slot_label: cap(slot),
    selection: s && {
      set_id: s.set_id,
      set_name: "Saved",
      piece_id: s.piece_id,
      piece_name: cap(slot),
      stage: s.stage,
      stage_label: s.stage,
    },
    issue: null,
  }));
  const equipped = slots.filter((s) => s.selection).length;
  return {
    id,
    kind,
    name,
    created_at: "2026-09-30T10:00:00Z",
    updated_at: "2026-09-30T10:00:00Z",
    equipped,
    total: slots.length,
    complete: equipped === slots.length,
    status: "READY",
    can_apply: true,
    issue_count: 0,
    slots,
    summary: [],
  };
};
const equipmentSelection = (kind: string, stage = "R2") => ({
  set_id: "equipment_set:yin_yang",
  piece_id: `equipment_piece:yin_yang_${kind}`,
  stage,
});
const accessorySelection = (slot: string) => ({
  set_id: "accessory_set:senju",
  piece_id: `accessory_piece:senju_${slot}`,
  stage: "UNSPECIFIED",
});
const blankEquipment = (): EquipmentLoadout => ({
  weapon: null,
  armor: null,
  headband: null,
  cloak: null,
  boots: null,
  belt: null,
});
const blankAccessories = (): AccessoryLoadout => ({
  headband: null,
  necklace: null,
  pendant: null,
  amulet: null,
  bangle: null,
  bracelet: null,
  gloves: null,
  ring: null,
});

const saved: Record<"equipment" | "accessory", SavedLoadout[]> = {
  equipment: [],
  accessory: [],
};
// Saved Ninja Builds: the stand-in keeps each stored build next to its DTO, like Rust does.
const savedNinjas = new Map<
  number,
  { row: SavedNinjaBuild; build: NinjaBuildDraft }
>();
let ninjaIds = 0;
const savedNinjaRow = (
  id: number,
  name: string,
  build: NinjaBuildDraft,
  extra: Partial<SavedNinjaBuild> = {},
): SavedNinjaBuild => {
  const ninja = ninjas.find((n) => n.id === build.profile.character_id);
  const part = (loadout: Draft, total: number) => ({
    equipped: Object.values(loadout).filter(Boolean).length,
    total,
    complete: Object.values(loadout).filter(Boolean).length === total,
    slots: Object.entries(loadout).map(([slot, s]) => ({
      slot: slot.toUpperCase(),
      slot_label: cap(slot),
      selection: s && {
        set_id: s.set_id,
        set_name: "Saved",
        piece_id: s.piece_id,
        piece_name: cap(slot),
        stage: s.stage,
        stage_label: s.stage,
      },
      issue: null,
    })),
    summary: Object.values(loadout).some(Boolean)
      ? [
          {
            label: null,
            text: `Saved ×${Object.values(loadout).filter(Boolean).length}`,
            detail: "R2",
            state: "SET" as const,
          },
        ]
      : [],
  });
  return {
    id,
    kind: "ninja",
    name,
    created_at: "2026-09-30T10:00:00Z",
    updated_at: "2026-09-30T10:00:00Z",
    status: "READY",
    can_apply: true,
    issue_count: 0,
    issues: [],
    ninja: {
      character_id: build.profile.character_id,
      name: ninja?.name ?? null,
      portrait_id: null,
      role: ninja ? { code: ninja.role_code!, label: ninja.role! } : null,
      combat_type: ninja
        ? { code: ninja.combat_type_code!, label: ninja.combat_type! }
        : null,
      nature: {
        code: build.profile.nature,
        label: cap(build.profile.nature),
      },
      awakening_stage: build.profile.awakening_stage,
      awakening_label: stageLabel(build.profile.awakening_stage),
    },
    equipment: part(build.equipment, 6),
    accessories: part(build.accessories, 8),
    ...extra,
  };
};
function seedNinja(
  name: string,
  build: NinjaBuildDraft,
  extra: Partial<SavedNinjaBuild> = {},
) {
  const id = ++ninjaIds;
  const copy = structuredClone(build);
  savedNinjas.set(id, {
    row: savedNinjaRow(id, name, copy, extra),
    build: copy,
  });
  return id;
}
const detail: Detail = {
  id: "ninja:natsu",
  name: "Natsu Dragneel",
  sections: [],
  assets: [],
  player: {
    variants: [],
    facts: [],
    prose: [
      { heading: "Talent", name: "Dragon Force", original: null, note: null },
    ],
    pieces: [],
    bonuses: [],
    effects: [],
  },
};
const resolved = (stage: string) => ({
  character_id: "ninja:natsu",
  name: "Natsu Dragneel",
  stage,
  stage_label: stageLabel(stage),
  talent: [
    { ability: { kind: "TALENT" }, label: "Talent", rows: [] },
    ...(stage === "BASE"
      ? []
      : [
          {
            ability: { kind: "TALENT_AWAKENING", stage, group_id: "group:x" },
            label: `Talent Awakening ${stage} · Natsu Talent Awakening`,
            rows: [],
          },
        ]),
  ],
  normal_attack: null,
  skills: [],
  removed_groups: [],
  pending_patches: 0,
});
const calls = (name: string) =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === name);
const lastBuild = () =>
  (calls("evaluate_ninja_build").at(-1)?.[1] as { build: NinjaBuildDraft })
    .build;

beforeEach(() => {
  saved.equipment = [];
  saved.accessory = [];
  savedNinjas.clear();
  ninjaIds = 0;
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    const a = (args ?? {}) as Record<string, unknown>;
    switch (command) {
      case "list_ninjas":
        return ninjas;
      case "get_ninja":
        return detail;
      case "get_ninja_options":
        return optionsOf(a.characterId as string);
      case "get_resolved_ninja":
        return resolved(a.awakeningStage as string);
      case "evaluate_ninja_build":
        return evaluate(a.build as NinjaBuildDraft);
      case "get_equipment_builder_options":
        return {
          pieces: equipmentOptions,
          sets: [],
          semantic: equipmentSemantic,
        };
      case "filter_equipment_sets":
        return filterAnswer(
          (a.query as { criteria: { value: number }[] }).criteria[0].value,
        );
      case "get_accessory_builder_options":
        return { pieces: accessoryOptions };
      case "evaluate_equipment_build":
        return {
          previews: [],
          equipped: [],
          complete: false,
          active_bonuses: [],
          summary: [],
          ledger: [],
          conditional_effects: [],
          raw: {},
        };
      case "list_saved_equipment_loadouts":
        return saved.equipment;
      case "list_saved_accessory_loadouts":
        return saved.accessory;
      case "apply_saved_equipment_loadout":
        return structuredClone(
          equipmentLoadoutOf(saved.equipment.find((r) => r.id === a.id)!),
        );
      case "apply_saved_accessory_loadout":
        return structuredClone(
          accessoryLoadoutOf(saved.accessory.find((r) => r.id === a.id)!),
        );
      case "create_saved_equipment_loadout":
        return savedRow(9, "equipment", String(a.name), a.loadout as Draft);
      case "create_saved_accessory_loadout":
        return savedRow(9, "accessory", String(a.name), a.loadout as Draft);
      case "list_saved_ninja_builds": {
        const needle = String(a.query ?? "").toLowerCase();
        return [...savedNinjas.values()]
          .map((s) => s.row)
          .filter(
            (r) =>
              !needle ||
              r.name.toLowerCase().includes(needle) ||
              (r.ninja.name ?? "").toLowerCase().includes(needle),
          );
      }
      case "create_saved_ninja_build": {
        const id = seedNinja(String(a.name), a.build as NinjaBuildDraft);
        return savedNinjas.get(id)!.row;
      }
      case "load_saved_ninja_build":
        return structuredClone(savedNinjas.get(a.id as number)!.build);
      case "rename_saved_ninja_build": {
        const s = savedNinjas.get(a.id as number)!;
        s.row = { ...s.row, name: String(a.name) };
        return s.row;
      }
      case "update_saved_ninja_build": {
        const s = savedNinjas.get(a.id as number)!;
        s.build = structuredClone(a.build as NinjaBuildDraft);
        s.row = savedNinjaRow(s.row.id, s.row.name, s.build);
        return s.row;
      }
      case "duplicate_saved_ninja_build": {
        const s = savedNinjas.get(a.id as number)!;
        const id = seedNinja(String(a.name), s.build);
        return savedNinjas.get(id)!.row;
      }
      case "delete_saved_ninja_build":
        savedNinjas.delete(a.id as number);
        return null;
    }
    throw new Error(String(command));
  });
});
// Saved rows keep their selections in `stored`; a DTO alone would not round-trip.
const stored = new Map<number, Draft>();
const equipmentLoadoutOf = (r: SavedLoadout) => ({
  ...blankEquipment(),
  ...stored.get(r.id),
});
const accessoryLoadoutOf = (r: SavedLoadout) => ({
  ...blankAccessories(),
  ...stored.get(r.id),
});
function seedSaved(
  kind: "equipment" | "accessory",
  id: number,
  name: string,
  loadout: Draft,
) {
  stored.set(id, loadout);
  saved[kind].push(savedRow(id, kind, name, loadout));
}

function Harness({ initial }: { initial?: NinjaSession }) {
  useLocale();
  const [session, setSession] = useState(initial ?? emptyNinjaSession());
  return (
    <>
      <NinjaBuilder session={session} update={setSession} />
      <pre data-testid="session">{JSON.stringify(session)}</pre>
    </>
  );
}
const session = () =>
  JSON.parse(screen.getByTestId("session").textContent!) as NinjaSession;
type User = ReturnType<typeof userEvent.setup>;
async function pick(user: User, name: string) {
  const trigger =
    screen.queryByRole("button", { name: "Change Ninja" }) ??
    screen.getByRole("button", { name: "Select Ninja" });
  await user.click(trigger);
  const drawer = await screen.findByRole("dialog", { name: "Select a Ninja" });
  await user.click(
    await within(drawer).findByRole(
      "button",
      { name: `Select ${name}` },
      { timeout: 5000 },
    ),
  );
}
async function start(
  user: User,
  ninja = "Natsu Dragneel",
  initial?: NinjaSession,
) {
  render(<Harness initial={initial} />);
  if (!initial?.ninja) await pick(user, ninja);
  await user.click(await screen.findByText("Detailed results"));
  await screen.findByRole("region", { name: "Equipment Library" });
  if (screen.queryByRole("button", { name: "Browse by piece" }))
    await user.click(screen.getByRole("button", { name: "Browse by piece" }));
  await screen.findByRole("region", { name: "Current Loadout" });
  await screen.findByRole("tab", { name: /^Overview/ });
}
const library = (name: string) => screen.getByRole("region", { name });
async function add(user: User, region: string, title: string) {
  const box = within(library(region)).getByRole("searchbox");
  await user.clear(box);
  await user.type(box, title);
  await user.click(
    within(library(region)).getByRole("button", {
      name: new RegExp(`^(Add|Replace) ${title}$`),
    }),
  );
}
/** Equipment pieces have two recorded stages here, so adding one asks for the stage. */
async function equip(user: User, title: string, stage = "R2") {
  await add(user, "Equipment Library", title);
  await user.click(
    await within(library("Equipment Library")).findByRole("button", {
      name: `${stage} ${title}`,
    }),
  );
}
const tab = (name: RegExp | string) => screen.getByRole("tab", { name });

describe("selecting the Ninja", () => {
  it("starts without a Ninja and offers to select one", async () => {
    render(<Harness />);
    expect(
      screen.getByRole("heading", { name: "No Ninja selected" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Select Ninja" }),
    ).toBeInTheDocument();
    // Nothing of the build exists yet: no editors, no results, no evaluation.
    expect(
      screen.queryByRole("tablist", { name: "Ninja Build editors" }),
    ).toBeNull();
    expect(
      screen.queryByRole("region", { name: "Equipment Library" }),
    ).toBeNull();
    expect(calls("evaluate_ninja_build")).toHaveLength(0);
    expect(calls("get_equipment_builder_options")).toHaveLength(0);
  });

  it("searches, filters by typed role and combat type, pages and selects", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    await user.click(screen.getByRole("button", { name: "Select Ninja" }));
    const drawer = await screen.findByRole("dialog", {
      name: "Select a Ninja",
    });
    await within(drawer).findByRole("button", {
      name: "Select Natsu Dragneel",
    });
    // Fourteen Ninjas, eight per page.
    expect(within(drawer).getByText("14 results")).toBeInTheDocument();
    expect(
      within(drawer).getAllByRole("button", { name: /^Select / }),
    ).toHaveLength(8);
    expect(within(drawer).getByText("Page 1 of 2")).toBeInTheDocument();
    await user.click(within(drawer).getByRole("button", { name: "Next" }));
    expect(within(drawer).getByText("Page 2 of 2")).toBeInTheDocument();
    expect(
      within(drawer).getAllByRole("button", { name: /^Select / }),
    ).toHaveLength(6);
    // Search by name.
    await user.type(within(drawer).getByRole("searchbox"), "shodai");
    expect(within(drawer).getByText("1 results")).toBeInTheDocument();
    expect(
      within(drawer).getByRole("button", { name: "Select Shodai Hokage" }),
    ).toBeInTheDocument();
    await user.clear(within(drawer).getByRole("searchbox"));
    // Filters work on the typed codes and show the labels.
    await user.selectOptions(within(drawer).getByLabelText("Role"), "SUPPORT");
    expect(
      within(drawer).getAllByRole("button", { name: /^Select / }),
    ).toHaveLength(1);
    await user.selectOptions(within(drawer).getByLabelText("Role"), "");
    await user.selectOptions(
      within(drawer).getByLabelText("Combat type"),
      "NINJUTSU",
    );
    expect(within(drawer).getByText("12 results")).toBeInTheDocument();
    await user.selectOptions(within(drawer).getByLabelText("Combat type"), "");
    await user.type(within(drawer).getByRole("searchbox"), "nobody");
    expect(
      within(drawer).getByText("No Ninja matches your search."),
    ).toBeInTheDocument();
    await user.clear(within(drawer).getByRole("searchbox"));
    // Each entry shows role, combat type and rating.
    expect(
      within(drawer).getByRole("button", { name: "Select Natsu Dragneel" }),
    ).toHaveTextContent("Support · Genjutsu · SSR");
    await user.click(
      within(drawer).getByRole("button", { name: "Select Natsu Dragneel" }),
    );
    expect(screen.queryByRole("dialog", { name: "Select a Ninja" })).toBeNull();
    expect(
      await screen.findByRole("heading", { name: "Natsu Dragneel" }),
    ).toBeInTheDocument();
    expect(session().ninja).toEqual({
      character_id: "ninja:natsu",
      nature: "NONE",
      awakening_stage: "BASE",
    });
  });

  it("closes the selector with Escape and returns focus to the button", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    const open = screen.getByRole("button", { name: "Select Ninja" });
    await user.click(open);
    await screen.findByRole("dialog", { name: "Select a Ninja" });
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog", { name: "Select a Ninja" })).toBeNull();
    expect(open).toHaveFocus();
    expect(session().ninja).toBeNull();
  });

  it("shows a compact card with identity, registered attributes and growth", async () => {
    const user = userEvent.setup();
    await start(user);
    const card = screen.getByRole("region", { name: "Selected Ninja" });
    expect(
      within(card).getByRole("heading", { name: "Natsu Dragneel" }),
    ).toBeInTheDocument();
    expect(
      within(card).getByText("Support · Genjutsu · SSR"),
    ).toBeInTheDocument();
    const attributes = within(card).getByLabelText("Registered attributes");
    expect(attributes).toHaveTextContent("Force44,000growth 44");
    expect(attributes).toHaveTextContent("Power400,000growth 40");
    expect(attributes).toHaveTextContent("Chakra22,000");
    expect(attributes).toHaveTextContent("Agility42,000");
    // The first evaluation is for this Ninja alone: neutral Nature, no awakening, no pieces.
    await waitFor(() => expect(lastBuild().profile).toEqual(session().ninja));
    expect(lastBuild().equipment).toEqual(blankEquipment());
    expect(lastBuild().accessories).toEqual(blankAccessories());
  });

  it("changes Ninja keeping both loadouts and resetting Nature and Awakening", async () => {
    const user = userEvent.setup();
    await start(user);
    await user.selectOptions(screen.getByLabelText("Nature"), "FIRE");
    await user.selectOptions(screen.getByLabelText("Awakening"), "AW2");
    await equip(user, "Yin-Yang Armor");
    await waitFor(() => expect(session().equipment.armor).not.toBeNull());
    const before = session();
    expect(before.ninja).toEqual({
      character_id: "ninja:natsu",
      nature: "FIRE",
      awakening_stage: "AW2",
    });
    await pick(user, "Shodai Hokage");
    await screen.findByRole("heading", { name: "Shodai Hokage" });
    const after = session();
    expect(after.ninja).toEqual({
      character_id: "ninja:shodai",
      nature: "NONE",
      awakening_stage: "BASE",
    });
    // Nothing was transformed or cleared for the new Ninja.
    expect(after.equipment).toEqual(before.equipment);
    expect(after.accessories).toEqual(before.accessories);
    // Selecting the same Ninja again changes nothing.
    await user.selectOptions(screen.getByLabelText("Nature"), "WATER");
    await pick(user, "Shodai Hokage");
    expect(session().ninja?.nature).toBe("WATER");
  });
});

describe("Nature, Awakening and details", () => {
  it("offers every Nature and sends the choice with the build", async () => {
    const user = userEvent.setup();
    await start(user);
    const nature = screen.getByLabelText("Nature");
    expect(
      within(nature)
        .getAllByRole("option")
        .map((o) => o.textContent),
    ).toEqual(["None", "Fire", "Water", "Earth", "Wind", "Thunder"]);
    await user.selectOptions(nature, "WATER");
    await waitFor(() => expect(lastBuild().profile.nature).toBe("WATER"));
    expect(session().ninja?.nature).toBe("WATER");
  });

  it("says whether Nature can change anything, from what Rust reports", async () => {
    const user = userEvent.setup();
    await start(user);
    // At BASE no effect of this Ninja selects by Nature: the UI does not pretend it does.
    expect(
      await screen.findByText(
        /No effect of this Ninja selects targets by Nature/,
      ),
    ).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText("Awakening"), "AW1");
    expect(
      await screen.findByText(
        "1 effect of this Ninja selects targets by Nature.",
      ),
    ).toBeInTheDocument();
  });

  it("offers only the awakening stages of the Ninja, with No awakening first", async () => {
    const user = userEvent.setup();
    await start(user);
    const select = screen.getByLabelText("Awakening");
    expect(
      within(select)
        .getAllByRole("option")
        .map((o) => o.textContent),
    ).toEqual(["No awakening", "Awakening 1", "Awakening 2"]);
    await user.selectOptions(select, "AW2");
    await waitFor(() =>
      expect(lastBuild().profile.awakening_stage).toBe("AW2"),
    );
    await pick(user, "Shodai Hokage");
    await screen.findByRole("heading", { name: "Shodai Hokage" });
    await waitFor(() =>
      expect(
        within(screen.getByLabelText("Awakening"))
          .getAllByRole("option")
          .map((o) => o.textContent),
      ).toEqual(["No awakening", "Awakening 1", "Awakening 2", "Awakening 3"]),
    );
    expect(screen.getByLabelText("Awakening")).toHaveValue("BASE");
  });

  it("flags an awakening the catalogue no longer has instead of hiding it", async () => {
    const user = userEvent.setup();
    const initial = emptyNinjaSession();
    initial.ninja = {
      character_id: "ninja:natsu",
      nature: "NONE",
      awakening_stage: "AW9",
    };
    await start(user, "", initial);
    expect(
      within(screen.getByLabelText("Awakening")).getByRole("option", {
        name: "AW9 (unavailable)",
      }),
    ).toBeInTheDocument();
  });

  it("opens the details drawer with the effects in force at the selected awakening", async () => {
    const user = userEvent.setup();
    await start(user);
    await user.selectOptions(screen.getByLabelText("Awakening"), "AW2");
    const open = screen.getByRole("button", { name: "Ninja details" });
    await user.click(open);
    const drawer = await screen.findByRole("dialog", { name: "Ninja details" });
    await within(drawer).findByText(
      "Talent Awakening AW2 · Natsu Talent Awakening",
    );
    expect(calls("get_resolved_ninja").at(-1)![1]).toEqual({
      characterId: "ninja:natsu",
      awakeningStage: "AW2",
    });
    // The catalogue detail is the catalogue's own view, one tab away.
    await user.click(
      within(drawer).getByRole("tab", { name: "Catalogue data" }),
    );
    expect(await within(drawer).findByText("Dragon Force")).toBeInTheDocument();
    expect(calls("get_ninja").at(-1)![1]).toEqual({ id: "ninja:natsu" });
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog", { name: "Ninja details" })).toBeNull();
    expect(open).toHaveFocus();
  });
});

describe("the two editors", () => {
  it("shows one editor at a time and keeps the other one's state", async () => {
    const user = userEvent.setup();
    await start(user);
    expect(tab(/^Equipment/)).toHaveAttribute("aria-selected", "true");
    expect(
      screen.queryByRole("region", { name: "Accessory Library" }),
    ).toBeNull();
    // Equipment: a search text and one piece.
    await equip(user, "Yin-Yang Belt");
    await waitFor(() => expect(session().equipment.belt).not.toBeNull());
    const belt = session().equipment.belt;
    await user.click(tab(/^Accessories/));
    expect(tab(/^Accessories/)).toHaveAttribute("aria-selected", "true");
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    // Only the active editor is visible: the Equipment one is hidden, not gone.
    expect(
      screen.queryByRole("region", { name: "Equipment Library" }),
    ).toBeNull();
    await add(user, "Accessory Library", "Senju Ring");
    await waitFor(() => expect(session().accessories.ring).not.toBeNull());
    // Back to Equipment: selections, search text and the Ninja are as they were.
    await user.click(tab(/^Equipment/));
    expect(
      within(library("Equipment Library")).getByRole("searchbox"),
    ).toHaveValue("Yin-Yang Belt");
    expect(session().equipment.belt).toEqual(belt);
    expect(session().accessories.ring).not.toBeNull();
    expect(session().ninja?.character_id).toBe("ninja:natsu");
    await user.click(tab(/^Accessories/));
    expect(
      within(library("Accessory Library")).getByRole("searchbox"),
    ).toHaveValue("Senju Ring");
    // Switching tabs neither reloads the options nor evaluates the build again.
    expect(calls("get_equipment_builder_options")).toHaveLength(1);
    expect(calls("get_accessory_builder_options")).toHaveLength(1);
  });

  it("does not evaluate again when only the tab changes", async () => {
    const user = userEvent.setup();
    await start(user);
    await waitFor(() =>
      expect(calls("evaluate_ninja_build").length).toBeGreaterThan(0),
    );
    const before = calls("evaluate_ninja_build").length;
    await user.click(tab(/^Accessories/));
    await user.click(tab(/^Equipment/));
    await user.click(tab(/^Accessories/));
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    expect(calls("evaluate_ninja_build")).toHaveLength(before);
    expect(session().tab).toBe("accessories");
  });

  it("counts the equipped pieces on each tab", async () => {
    const user = userEvent.setup();
    await start(user);
    expect(tab(/^Equipment/)).toHaveTextContent("0/6");
    expect(tab(/^Accessories/)).toHaveTextContent("0/8");
    await equip(user, "Yin-Yang Armor");
    await waitFor(() => expect(tab(/^Equipment/)).toHaveTextContent("1/6"));
  });

  it("equips Equipment and Accessories by hand, evaluating the whole build", async () => {
    const user = userEvent.setup();
    await start(user);
    await equip(user, "Yin-Yang Scroll");
    await waitFor(() => expect(lastBuild().equipment.weapon?.stage).toBe("R2"));
    await user.click(tab(/^Accessories/));
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await add(user, "Accessory Library", "Senju Headband");
    // The only recorded stage is added directly, without a chooser.
    await waitFor(() =>
      expect(lastBuild().accessories.headband).not.toBeNull(),
    );
    expect(lastBuild().equipment.weapon).toEqual(equipmentSelection("scroll"));
    expect(lastBuild().accessories.headband).toEqual(
      accessorySelection("headband"),
    );
    // The embedded editors do not repeat the standalone results.
    expect(screen.queryByText("Complete loadout")).toBeNull();
    expect(screen.queryByText("Incomplete loadout")).toBeNull();
  });
});

describe("editor state that belongs to a tab", () => {
  it("keeps the applied Advanced Filters and the simple filters when switching tabs", async () => {
    const user = userEvent.setup();
    await start(user);
    const lib = () => library("Equipment Library");
    await user.selectOptions(
      within(lib()).getByLabelText("Filter by piece kind"),
      "Belt",
    );
    await user.click(
      within(lib()).getByRole("button", { name: /^Advanced Filters/ }),
    );
    const drawer = await screen.findByRole("dialog", {
      name: "Advanced filters",
    });
    await user.clear(within(drawer).getByLabelText("Value 1"));
    await user.type(within(drawer).getByLabelText("Value 1"), "10");
    await user.click(within(drawer).getByRole("button", { name: "Apply" }));
    await screen.findByRole("region", { name: "Applied advanced filters" });
    expect(calls("filter_equipment_sets")).toHaveLength(1);
    await user.click(tab(/^Accessories/));
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await user.click(tab(/^Equipment/));
    // The same filters, the same answer: nothing was asked again.
    expect(
      screen.getByRole("region", { name: "Applied advanced filters" }),
    ).toBeInTheDocument();
    expect(within(lib()).getByLabelText("Filter by piece kind")).toHaveValue(
      "Belt",
    );
    expect(
      within(lib()).getByRole("button", { name: /^Advanced Filters · 1/ }),
    ).toBeInTheDocument();
    expect(calls("filter_equipment_sets")).toHaveLength(1);
  });

  it("pages keep their place while the other tab is used", async () => {
    const user = userEvent.setup();
    await start(user);
    await user.click(
      within(library("Equipment Library")).getByRole("button", {
        name: "Next",
      }),
    );
    expect(
      within(library("Equipment Library")).getByText("Page 2 of 2"),
    ).toBeInTheDocument();
    await user.click(tab(/^Accessories/));
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await user.click(tab(/^Equipment/));
    expect(
      within(library("Equipment Library")).getByText("Page 2 of 2"),
    ).toBeInTheDocument();
  });
});

describe("weapon compatibility", () => {
  it("equips a whole set with the ninja's compatible weapon even when searching for a different weapon", async () => {
    const user = userEvent.setup();
    await start(user);
    await user.type(
      within(library("Equipment Library")).getByRole("searchbox"),
      "Yin-Yang Kunai",
    );
    await user.click(screen.getByRole("button", { name: "Equip full set" }));
    const dialog = await screen.findByRole("dialog", {
      name: "Equip full set",
    });
    await user.click(within(dialog).getByRole("button", { name: "Equip set" }));
    await waitFor(() =>
      expect(session().equipment.weapon?.piece_id).toMatch(/scroll$/),
    );
    expect(Object.values(session().equipment).filter(Boolean)).toHaveLength(6);
  });
  it("shows an incompatible weapon, labels it and does not let it be added", async () => {
    const user = userEvent.setup();
    await start(user); // Natsu is Genjutsu: Scroll only.
    const box = within(library("Equipment Library")).getByRole("searchbox");
    await user.type(box, "Yin-Yang Kunai");
    const add = await within(library("Equipment Library")).findByRole(
      "button",
      {
        name: "Add Yin-Yang Kunai",
      },
    );
    expect(add).toBeDisabled();
    expect(
      within(library("Equipment Library")).getByText("Incompatible"),
    ).toBeInTheDocument();
    expect(
      within(library("Equipment Library")).getByText(
        "Kunai is incompatible with this Genjutsu Ninja",
      ),
    ).toBeInTheDocument();
    await user.click(add);
    expect(session().equipment.weapon).toBeNull();
    // A compatible weapon is added as usual.
    await user.clear(box);
    await user.type(box, "Yin-Yang Scroll");
    expect(
      within(library("Equipment Library")).getByRole("button", {
        name: "Add Yin-Yang Scroll",
      }),
    ).toBeEnabled();
    expect(
      within(library("Equipment Library")).queryByText("Incompatible"),
    ).toBeNull();
  });

  it("keeps and flags an incompatible weapon after the Ninja changes", async () => {
    const user = userEvent.setup();
    await start(user);
    await equip(user, "Yin-Yang Scroll");
    await waitFor(() => expect(session().equipment.weapon).not.toBeNull());
    expect(screen.queryByRole("region", { name: "Build issues" })).toBeNull();
    const weapon = session().equipment.weapon;
    await pick(user, "Shodai Hokage"); // Taijutsu: no Scroll.
    const issues = await screen.findByRole("region", { name: "Build issues" });
    expect(within(issues).getByText("Needs attention")).toBeInTheDocument();
    expect(
      within(issues).getByText(
        "Scroll is incompatible with this Taijutsu Ninja",
      ),
    ).toBeInTheDocument();
    // Exactly the same weapon, untouched.
    expect(session().equipment.weapon).toEqual(weapon);
    const slot = within(
      screen.getByRole("region", { name: "Current Loadout" }),
    ).getByRole("group", {
      name: "Weapon",
    });
    expect(within(slot).getByText("Yin-Yang Scroll")).toBeInTheDocument();
    expect(
      within(slot).getByText("Scroll is incompatible with this Taijutsu Ninja"),
    ).toBeInTheDocument();
    // The ledger marks the rows of that piece.
    await user.click(screen.getByRole("tab", { name: /^Detailed Ledger/ }));
    const ledger = screen.getByRole("tabpanel", { name: /Detailed Ledger/ });
    expect(
      within(ledger).getByText(/Yin-Yang R2 Scroll · Needs attention/),
    ).toBeInTheDocument();
    // Correcting it by hand (a Kunai) clears the issue; nothing was done for the user.
    await user.clear(
      within(library("Equipment Library")).getByRole("searchbox"),
    );
    await user.type(
      within(library("Equipment Library")).getByRole("searchbox"),
      "Yin-Yang Kunai",
    );
    await user.click(
      within(library("Equipment Library")).getByRole("button", {
        name: "Replace Yin-Yang Kunai",
      }),
    );
    await user.click(
      await within(library("Equipment Library")).findByRole("button", {
        name: "R2 Yin-Yang Kunai",
      }),
    );
    await waitFor(() =>
      expect(screen.queryByRole("region", { name: "Build issues" })).toBeNull(),
    );
    expect(session().equipment.weapon?.piece_id).toBe(
      "equipment_piece:yin_yang_kunai",
    );
  });
});

describe("Saved Loadouts", () => {
  it("applies a Saved Equipment Loadout to the Equipment draft only", async () => {
    const user = userEvent.setup();
    seedSaved("equipment", 1, "Kunai set", {
      ...blankEquipment(),
      weapon: equipmentSelection("kunai"),
      armor: equipmentSelection("armor"),
    });
    await start(user);
    // Some Accessories first: they must survive.
    await user.click(tab(/^Accessories/));
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await add(user, "Accessory Library", "Senju Ring");
    await waitFor(() => expect(session().accessories.ring).not.toBeNull());
    const accessories = session().accessories;
    await user.click(tab(/^Equipment/));
    await user.click(screen.getByRole("button", { name: "Saved loadouts" }));
    const drawer = await screen.findByRole("dialog", {
      name: "Saved Equipment Loadouts",
    });
    await user.click(
      await within(drawer).findByRole("button", { name: "Apply Kunai set" }),
    );
    await waitFor(() =>
      expect(session().equipment.weapon).toEqual(equipmentSelection("kunai")),
    );
    expect(session().equipment.armor).toEqual(equipmentSelection("armor"));
    expect(session().accessories).toEqual(accessories);
    // A Kunai on a Genjutsu Ninja is allowed in, inspected and flagged; the saved row is untouched.
    const issues = await screen.findByRole("region", { name: "Build issues" });
    expect(
      within(issues).getByText(
        "Kunai is incompatible with this Genjutsu Ninja",
      ),
    ).toBeInTheDocument();
    expect(
      vi
        .mocked(invoke)
        .mock.calls.filter((c) =>
          /^(create|update|rename|delete)_saved_/.test(String(c[0])),
        ),
    ).toHaveLength(0);
  });

  it("applies a Saved Accessory Loadout to the Accessory draft only", async () => {
    const user = userEvent.setup();
    seedSaved("accessory", 2, "Force pair", {
      ...blankAccessories(),
      headband: accessorySelection("headband"),
      necklace: accessorySelection("necklace"),
    });
    await start(user);
    await equip(user, "Yin-Yang Armor");
    await waitFor(() => expect(session().equipment.armor).not.toBeNull());
    const equipment = session().equipment;
    await user.click(tab(/^Accessories/));
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await user.click(screen.getByRole("button", { name: "Saved loadouts" }));
    const drawer = await screen.findByRole("dialog", {
      name: "Saved Accessory Loadouts",
    });
    await user.click(
      await within(drawer).findByRole("button", { name: "Apply Force pair" }),
    );
    await waitFor(() =>
      expect(session().accessories.necklace).toEqual(
        accessorySelection("necklace"),
      ),
    );
    expect(session().accessories.headband).toEqual(
      accessorySelection("headband"),
    );
    expect(session().equipment).toEqual(equipment);
  });

  it("saves only the sub-loadout of the tab it is used in", async () => {
    const user = userEvent.setup();
    await start(user);
    await equip(user, "Yin-Yang Armor");
    await waitFor(() => expect(session().equipment.armor).not.toBeNull());
    await user.click(screen.getByRole("button", { name: "Save current" }));
    await user.type(await screen.findByLabelText("Name"), "My armor");
    await user.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() =>
      expect(calls("create_saved_equipment_loadout")).toHaveLength(1),
    );
    const args = calls("create_saved_equipment_loadout")[0][1] as Record<
      string,
      unknown
    >;
    expect(Object.keys(args).sort()).toEqual(["loadout", "name"]);
    expect(args.loadout).toEqual(session().equipment);
    // Accessories tab: the same, with its own loadout.
    await user.click(tab(/^Accessories/));
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await add(user, "Accessory Library", "Senju Ring");
    await waitFor(() => expect(session().accessories.ring).not.toBeNull());
    await user.click(screen.getByRole("button", { name: "Save current" }));
    await user.type(await screen.findByLabelText("Name"), "My ring");
    await user.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() =>
      expect(calls("create_saved_accessory_loadout")).toHaveLength(1),
    );
    const accessory = calls("create_saved_accessory_loadout")[0][1] as Record<
      string,
      unknown
    >;
    expect(accessory.loadout).toEqual(session().accessories);
    // Saving never writes the build itself.
    expect(
      vi
        .mocked(invoke)
        .mock.calls.filter(
          (c) =>
            /ninja_build/.test(String(c[0])) &&
            /save|create/.test(String(c[0])),
        ),
    ).toHaveLength(0);
  });
});

describe("the composed result", () => {
  async function built(user: User) {
    await start(user);
    await equip(user, "Yin-Yang Scroll");
    await user.click(tab(/^Accessories/));
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await add(user, "Accessory Library", "Senju Headband");
    await waitFor(() => expect(session().accessories.headband).not.toBeNull());
    await waitFor(() => expect(session().equipment.weapon).not.toBeNull());
    await screen.findByText(/Yin-Yang ×1/);
  }

  it("has its own views: Overview, Static Contributions, context, ledger and technical", async () => {
    const user = userEvent.setup();
    await start(user);
    const results = screen.getByRole("region", { name: "Ninja Build results" });
    expect(
      within(results)
        .getAllByRole("tab")
        .map((t) => t.textContent?.replace(/\s*\d+$/, "")),
    ).toEqual([
      "Overview",
      "Static Contributions",
      "Conditional / Requires Context",
      "Detailed Ledger",
      "Technical",
    ]);
    expect(
      within(results).getByRole("tab", { name: /^Overview/ }),
    ).toHaveAttribute("aria-selected", "true");
  });

  it("reads the build in the Overview without combining anything", async () => {
    const user = userEvent.setup();
    await built(user);
    const overview = screen.getByRole("tabpanel", { name: /Overview/ });
    expect(within(overview).getByText("Valid")).toBeInTheDocument();
    const ninja = within(overview).getByRole("region", { name: "Ninja" });
    expect(within(ninja).getByText("Natsu Dragneel")).toBeInTheDocument();
    expect(within(ninja).getByText("No awakening")).toBeInTheDocument();
    // Registered value and static contribution side by side, never a sum.
    const force = within(ninja).getByRole("row", { name: /Force/ });
    expect(within(force).getByText("44,000")).toBeInTheDocument();
    expect(within(force).getByText("+60%")).toBeInTheDocument();
    expect(overview).not.toHaveTextContent("70,400");
    expect(overview).not.toHaveTextContent("70400");
    // Equipment and Accessories: slots, partial, bonus and pair states.
    const equipment = within(overview).getByRole("region", {
      name: "Equipment",
    });
    expect(equipment).toHaveTextContent("1 / 6 equipped");
    expect(equipment).toHaveTextContent("Partial");
    expect(equipment).toHaveTextContent("Yin-Yang ×1");
    const accessories = within(overview).getByRole("region", {
      name: "Accessories",
    });
    expect(accessories).toHaveTextContent("1 / 8 equipped");
    expect(within(accessories).getByText("Force pair")).toBeInTheDocument();
    expect(within(accessories).getByText("8-piece bonus")).toBeInTheDocument();
    // No final stat is offered; what is missing is named.
    await user.click(within(overview).getByText("Final values not calculated"));
    expect(within(overview).getByText("Physical Attack")).toBeInTheDocument();
    expect(overview).not.toHaveTextContent(/Final (Physical|Strategy) Attack/);
  });

  it("is valid with partial loadouts and has no issue banner", async () => {
    const user = userEvent.setup();
    await built(user);
    expect(screen.queryByRole("region", { name: "Build issues" })).toBeNull();
    expect(
      screen.getByRole("tabpanel", { name: /Overview/ }),
    ).toHaveTextContent("Partial");
  });

  it("lists static groups with the contributions that form them", async () => {
    const user = userEvent.setup();
    await built(user);
    await user.click(
      screen.getByRole("tab", { name: /^Static Contributions/ }),
    );
    const panel = screen.getByRole("tabpanel", {
      name: /Static Contributions/,
    });
    expect(within(panel).getByText("+93%")).toBeInTheDocument();
    await user.click(within(panel).getByRole("button", { name: "Expand row" }));
    expect(
      within(panel).getByText("Contributions forming this total"),
    ).toBeInTheDocument();
    expect(
      within(panel).getByText("Natsu Dragneel · Talent"),
    ).toBeInTheDocument();
  });

  it("keeps what needs context, with its reason, explanation and origin", async () => {
    const user = userEvent.setup();
    await built(user);
    await user.click(screen.getByRole("tab", { name: /^Conditional/ }));
    const panel = screen.getByRole("tabpanel", { name: /Conditional/ });
    expect(
      within(panel).getByRole("region", { name: "Ninja" }),
    ).toBeInTheDocument();
    expect(
      within(panel).getByRole("region", { name: "Equipment" }),
    ).toBeInTheDocument();
    expect(
      within(panel).getByText("FORMATION_CONTEXT_REQUIRED"),
    ).toBeInTheDocument();
    expect(
      within(panel).getByText(
        /Needs allies, enemies or a formation; a single-Ninja build has none/,
      ),
    ).toBeInTheDocument();
    expect(within(panel).getByText("SCENARIO_TRIGGER")).toBeInTheDocument();
  });

  it("shows every contribution with its origin and provenance in the ledger", async () => {
    const user = userEvent.setup();
    await built(user);
    await user.click(screen.getByRole("tab", { name: /^Detailed Ledger/ }));
    const panel = screen.getByRole("tabpanel", { name: /Detailed Ledger/ });
    const rows = within(panel).getAllByRole("row").slice(1);
    const origins = rows.map(
      (r) => within(r).getAllByRole("cell")[0].textContent,
    );
    expect(origins).toEqual(["Ninja", "Equipment", "Accessories"]);
    expect(
      within(panel).getByText("Natsu Dragneel · Talent"),
    ).toBeInTheDocument();
    expect(within(panel).getByText("Yin-Yang R2 Scroll")).toBeInTheDocument();
    expect(within(panel).getByText("Senju Headband")).toBeInTheDocument();
  });

  it("translates an open ledger while preserving its sort, columns, row size and calculation", async () => {
    const user = userEvent.setup();
    await built(user);
    await user.click(screen.getByRole("tab", { name: /^Detailed Ledger/ }));
    const panel = screen.getByRole("tabpanel", { name: /Detailed Ledger/ });
    await user.click(within(panel).getByRole("button", { name: "Origin" }));
    await user.selectOptions(
      within(panel).getByRole("combobox", { name: /Rows per page/ }),
      "25",
    );
    const sources = () =>
      within(panel)
        .getAllByRole("row")
        .slice(1)
        .map((row) => within(row).getAllByRole("cell")[4].textContent);
    const before = sources();
    const commands = vi.mocked(invoke).mock.calls.length;
    act(() => setLocale("es"));
    expect(
      screen.getByRole("tab", { name: /^Registro detallado/ }),
    ).toHaveAttribute("aria-selected", "true");
    expect(
      within(panel).getByRole("columnheader", { name: /Origen/ }),
    ).toHaveAttribute("aria-sort", "ascending");
    expect(
      within(panel).getByRole("combobox", { name: /Filas por página/ }),
    ).toHaveValue("25");
    expect(sources()).toEqual(before);
    expect(vi.mocked(invoke).mock.calls).toHaveLength(commands);
  });

  it("keeps the raw Rust result in Technical", async () => {
    const user = userEvent.setup();
    await start(user);
    await user.click(screen.getByRole("tab", { name: /^Technical/ }));
    expect(
      screen.getByRole("tabpanel", { name: /Technical/ }),
    ).toHaveTextContent("ledger_indices");
  });
});

describe("the session draft", () => {
  async function navigate(user: User, name: RegExp) {
    await user.click(
      within(screen.getByRole("navigation", { name: /library/i })).getByRole(
        "button",
        { name },
      ),
    );
  }
  const builders = () => screen.getByText("Builders").parentElement!;

  it("survives going to another view and coming back", async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(
      within(builders()).getByRole("button", { name: "Ninja Builder" }),
    );
    expect(
      screen.getByRole("heading", { name: "No Ninja selected" }),
    ).toBeInTheDocument();
    await pick(user, "Natsu Dragneel");
    await screen.findByRole("region", { name: "Equipment Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await user.selectOptions(screen.getByLabelText("Nature"), "FIRE");
    await user.selectOptions(screen.getByLabelText("Awakening"), "AW1");
    await equip(user, "Yin-Yang Armor");
    await user.click(tab(/^Accessories/));
    await screen.findByRole("region", { name: "Accessory Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await navigate(user, /Ninjas/);
    await screen.findByRole("searchbox");
    expect(screen.queryByRole("heading", { name: "Ninja Builder" })).toBeNull();
    await user.click(
      within(builders()).getByRole("button", { name: "Ninja Builder" }),
    );
    expect(
      await screen.findByRole("heading", { name: "Natsu Dragneel" }),
    ).toBeInTheDocument();
    expect(screen.getByLabelText("Nature")).toHaveValue("FIRE");
    expect(screen.getByLabelText("Awakening")).toHaveValue("AW1");
    // The editor that was open is open again, and the armor is still equipped.
    expect(tab(/^Accessories/)).toHaveAttribute("aria-selected", "true");
    expect(tab(/^Equipment/)).toHaveTextContent("1/6");
  });

  it("does not share its loadouts with the standalone builders", async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(
      within(builders()).getByRole("button", { name: "Ninja Builder" }),
    );
    await pick(user, "Natsu Dragneel");
    await screen.findByRole("region", { name: "Equipment Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    await equip(user, "Yin-Yang Armor");
    await waitFor(() => expect(tab(/^Equipment/)).toHaveTextContent("1/6"));
    // The standalone Equipment Builder has its own, empty, draft...
    await user.click(
      within(builders()).getByRole("button", { name: "Equipment Builder" }),
    );
    await user.click(
      await screen.findByRole("button", { name: "Browse by piece" }),
    );
    await user.click(await screen.findByText("Detailed results"));
    await screen.findByText("0 / 6 equipped · Incomplete loadout");
    await equip(user, "Yin-Yang Belt");
    await screen
      .findByText("1 / 6 equipped · Incomplete loadout")
      .catch(() => undefined);
    // ... and editing it does not touch the Ninja Build.
    await user.click(
      within(builders()).getByRole("button", { name: "Ninja Builder" }),
    );
    await screen.findByRole("region", { name: "Equipment Library" });
    if (screen.queryByRole("button", { name: "Browse by piece" }))
      await user.click(screen.getByRole("button", { name: "Browse by piece" }));
    expect(tab(/^Equipment/)).toHaveTextContent("1/6");
    expect(lastBuild().equipment.belt).toBeNull();
    expect(lastBuild().equipment.armor).not.toBeNull();
  });
});

// ---- Saved Ninja Builds (M6.1) -----------------------------------------------------------------

const configured = (): NinjaSession => ({
  ninja: {
    character_id: "ninja:natsu",
    nature: "FIRE",
    awakening_stage: "AW2",
  },
  equipment: {
    ...blankEquipment(),
    weapon: equipmentSelection("scroll"),
    armor: equipmentSelection("armor"),
  },
  accessories: {
    ...blankAccessories(),
    headband: accessorySelection("headband"),
  },
  tab: "equipment",
});
it("Compare from Ninja Builder captures its Nature, awakening and both current loadouts", async () => {
  const user = userEvent.setup();
  const capture = vi.fn();
  const session = configured();
  render(
    <ActionsContext.Provider value={{ capture, library: vi.fn(), busy: false }}>
      <NinjaBuilder session={session} update={vi.fn()} />
    </ActionsContext.Provider>,
  );
  await user.click(screen.getByRole("button", { name: "Add to Compare" }));
  expect(capture).toHaveBeenCalledWith({
    kind: "RECIPE",
    recipe: { type: "NINJA_BUILD", build: draftOf(session) },
    name: null,
    origin: "BUILDER",
  });
});
const draftOf = (s: NinjaSession): NinjaBuildDraft => ({
  profile: s.ninja!,
  equipment: s.equipment,
  accessories: s.accessories,
});
const shodaiDraft = (): NinjaBuildDraft => ({
  profile: {
    character_id: "ninja:shodai",
    nature: "EARTH",
    awakening_stage: "AW1",
  },
  equipment: { ...blankEquipment(), belt: equipmentSelection("belt", "BASE") },
  accessories: { ...blankAccessories(), ring: accessorySelection("ring") },
});
const savedCalls = () =>
  vi
    .mocked(invoke)
    .mock.calls.map((c) => c[0])
    .filter((c) => /saved_(equipment|accessory)_loadout/.test(c));
async function openSaved(user: User) {
  await user.click(screen.getByRole("button", { name: "Saved Ninjas" }));
  return screen.findByRole("dialog", { name: "Saved Ninja Builds" });
}

describe("Save Ninja", () => {
  it("loads manual PvP readings and saves edited decimals and zero separately from missing fields", async () => {
    const user = userEvent.setup();
    const loadedId = seedNinja("Tank", {
      ...shodaiDraft(),
      pvp: { speed: 61393136 },
    });
    render(<Harness />);
    const drawer = await openSaved(user);
    await user.click(
      await within(drawer).findByRole("button", { name: "Load Tank" }),
    );
    await user.click(await screen.findByText("PvP readings"));
    expect(screen.getByLabelText("Speed")).toHaveValue(61393136);
    await user.type(screen.getByLabelText("Aid Rate (%)"), "107.1");
    await user.type(screen.getByLabelText("Crit Rate (%)"), "130,5");
    await user.type(screen.getByLabelText("Avoid-Injury Rate (%)"), "485,3");
    await user.type(screen.getByLabelText("Initial fury"), "0");
    await user.click(screen.getByRole("button", { name: "Save Ninja" }));
    const dialog = await screen.findByRole("dialog", { name: "Save Ninja" });
    expect(within(dialog).getByLabelText("Save to")).toHaveValue(
      String(loadedId),
    );
    await user.click(
      await within(dialog).findByRole("button", { name: "Update" }),
    );
    await waitFor(() =>
      expect(calls("update_saved_ninja_build")).toHaveLength(1),
    );
    const sent = calls("update_saved_ninja_build")[0][1] as {
      build: NinjaBuildDraft;
    };
    expect(sent.build.pvp).toEqual({
      speed: 61393136,
      aid_rate_bps: 10710,
      crit_rate_bps: 13050,
      avoid_injury_bps: 48530,
      initial_fury: 0,
    });
    expect(savedNinjas.size).toBe(1);
    await user.click(screen.getByRole("button", { name: "Save Ninja" }));
    const copy = await screen.findByRole("dialog", { name: "Save Ninja" });
    await user.selectOptions(within(copy).getByLabelText("Save to"), "");
    await user.type(within(copy).getByLabelText("Name"), "Tank");
    await user.click(within(copy).getByRole("button", { name: "Save" }));
    await waitFor(() => expect(savedNinjas.size).toBe(2));
    await user.click(screen.getByRole("button", { name: "Save Ninja" }));
    const choose = await screen.findByRole("dialog", { name: "Save Ninja" });
    expect(within(choose).getByLabelText("Save to")).toHaveValue("2");
    await user.selectOptions(
      within(choose).getByLabelText("Save to"),
      String(loadedId),
    );
    await user.click(within(choose).getByRole("button", { name: "Update" }));
    expect(calls("update_saved_ninja_build").at(-1)?.[1]).toMatchObject({
      id: loadedId,
    });
  });
  it("is offered beside the Ninja and disabled until one is selected", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    const save = screen.getByRole("button", { name: "Save Ninja" });
    expect(save).toBeDisabled();
    expect(save).toHaveAttribute("title", "Select a Ninja to save it.");
    // Loading does not need a Ninja: the saved ones are listed from the empty state.
    seedNinja("Tank", shodaiDraft());
    const drawer = await openSaved(user);
    expect(
      await within(drawer).findByRole("button", { name: "Load Tank" }),
    ).toBeEnabled();
    await user.click(within(drawer).getByRole("button", { name: "Load Tank" }));
    // No Ninja was selected, so nothing is replaced and no question is asked.
    await waitFor(() =>
      expect(session().ninja?.character_id).toBe("ninja:shodai"),
    );
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(
      await screen.findByText("Loaded “Tank” into the Ninja Builder."),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Save Ninja" })).toBeEnabled();
  });

  it("saves a copy of the whole draft after an explicit name, and only then", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    await user.click(screen.getByRole("button", { name: "Save Ninja" }));
    const dialog = await screen.findByRole("dialog", { name: "Save Ninja" });
    // What will be saved is stated; the catalogue and Saved Loadouts are not changed.
    expect(dialog).toHaveTextContent("Equipment (2/6)");
    expect(dialog).toHaveTextContent("Accessories (1/8)");
    expect(within(dialog).getByRole("button", { name: "Save" })).toBeDisabled();
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(calls("create_saved_ninja_build")).toHaveLength(0);

    await user.click(screen.getByRole("button", { name: "Save Ninja" }));
    const again = await screen.findByRole("dialog", { name: "Save Ninja" });
    await user.type(within(again).getByLabelText("Name"), "  Fire Natsu ");
    await user.click(within(again).getByRole("button", { name: "Save" }));
    expect(
      await screen.findByText("Saved Ninja “Fire Natsu”."),
    ).toBeInTheDocument();
    expect(calls("create_saved_ninja_build")).toHaveLength(1);
    const sent = calls("create_saved_ninja_build")[0][1] as {
      name: string;
      build: NinjaBuildDraft;
    };
    expect(sent.name).toBe("Fire Natsu");
    // The Ninja, Nature, Awakening, Equipment and Accessories — and nothing else.
    expect(sent.build).toEqual(draftOf(configured()));
    // It saved a build, not a Saved Loadout, and did not touch the session draft.
    expect(savedCalls()).toEqual([]);
    expect(session().ninja).toEqual(configured().ninja);
  });

  it("keeps the saved build even if the draft is edited afterwards (a copy, no link)", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    await user.click(screen.getByRole("button", { name: "Save Ninja" }));
    const dialog = await screen.findByRole("dialog", { name: "Save Ninja" });
    await user.type(within(dialog).getByLabelText("Name"), "Copy test");
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    await screen.findByText("Saved Ninja “Copy test”.");
    await user.selectOptions(screen.getByLabelText("Nature"), "WATER");
    await waitFor(() => expect(session().ninja?.nature).toBe("WATER"));
    expect(savedNinjas.get(1)!.build.profile.nature).toBe("FIRE");
    expect(calls("update_saved_ninja_build")).toHaveLength(0);
  });

  it("reports a refusal where the user acted and saves nothing", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    await user.click(screen.getByRole("button", { name: "Save Ninja" }));
    const dialog = await screen.findByRole("dialog", { name: "Save Ninja" });
    vi.mocked(invoke).mockImplementationOnce(async () => {
      throw {
        code: "INVALID_BUILD",
        message: "Ninja ninja:natsu is no longer in the catalogue",
      };
    });
    await user.type(within(dialog).getByLabelText("Name"), "Nope");
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    expect(await within(dialog).findByRole("alert")).toHaveTextContent(
      "Cannot be saved: Ninja ninja:natsu is no longer in the catalogue",
    );
    expect(savedNinjas.size).toBe(0);
  });
});

describe("loading a saved Ninja", () => {
  it("restores Ninja, Nature, Awakening, Equipment and Accessories after confirming a replacement", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    seedNinja("Tank", shodaiDraft());
    const drawer = await openSaved(user);
    const card = await within(drawer).findByRole("article", { name: "Tank" });
    expect(card).toHaveTextContent("Shodai Hokage");
    expect(card).toHaveTextContent("Assaulter · Taijutsu");
    expect(card).toHaveTextContent("Nature Earth · Awakening 1");
    expect(card).toHaveTextContent("Equipment 1/6");
    expect(card).toHaveTextContent("Accessories 1/8");
    await user.click(within(card).getByRole("button", { name: "Load Tank" }));
    // The draft differs, so replacing it is confirmed first and nothing changes before.
    const confirm = await screen.findByRole("alertdialog", {
      name: "Replace the current Ninja Build?",
    });
    expect(session().ninja?.character_id).toBe("ninja:natsu");
    await user.click(within(confirm).getByRole("button", { name: "Replace" }));
    await waitFor(() => expect(session().ninja).toEqual(shodaiDraft().profile));
    expect(session().equipment).toEqual(shodaiDraft().equipment);
    expect(session().accessories).toEqual(shodaiDraft().accessories);
    // The restored build is evaluated by the same command as any draft.
    await waitFor(() => expect(lastBuild()).toEqual(shodaiDraft()));
    expect(await screen.findByLabelText("Nature")).toHaveValue("EARTH");
    expect(screen.getByLabelText("Awakening")).toHaveValue("AW1");
    expect(tab(/^Equipment/)).toHaveTextContent("1/6");
    expect(tab(/^Accessories/)).toHaveTextContent("1/8");
    // Loading never writes, and never applies a Saved Loadout.
    expect(calls("update_saved_ninja_build")).toHaveLength(0);
    expect(calls("create_saved_ninja_build")).toHaveLength(0);
    expect(savedCalls()).toEqual([]);
  });

  it("does not ask when the draft is already identical, and Cancel keeps it", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    seedNinja("Same", draftOf(configured()));
    seedNinja("Tank", shodaiDraft());
    const drawer = await openSaved(user);
    await user.click(
      await within(drawer).findByRole("button", { name: "Load Same" }),
    );
    expect(
      await screen.findByText("Loaded “Same” into the Ninja Builder."),
    ).toBeInTheDocument();
    expect(screen.queryByRole("alertdialog")).toBeNull();
    // Another build asks, and Cancel leaves the draft as it was.
    const second = await openSaved(user);
    await user.click(
      await within(second).findByRole("button", { name: "Load Tank" }),
    );
    const confirm = await screen.findByRole("alertdialog", {
      name: "Replace the current Ninja Build?",
    });
    await user.click(within(confirm).getByRole("button", { name: "Cancel" }));
    expect(session().ninja).toEqual(configured().ninja);
    expect(session().equipment).toEqual(configured().equipment);
  });

  it("keeps the open editor tab when a build is loaded", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    await user.click(tab(/^Accessories/));
    seedNinja("Tank", shodaiDraft());
    const drawer = await openSaved(user);
    await user.click(
      await within(drawer).findByRole("button", { name: "Load Tank" }),
    );
    await user.click(await screen.findByRole("button", { name: "Replace" }));
    await waitFor(() =>
      expect(session().ninja?.character_id).toBe("ninja:shodai"),
    );
    expect(tab(/^Accessories/)).toHaveAttribute("aria-selected", "true");
  });

  it("lists what needs attention, blocks Load and keeps the other actions", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    seedNinja("Gone", shodaiDraft(), {
      status: "NEEDS_ATTENTION",
      can_apply: false,
      issue_count: 1,
      issues: [
        {
          scope: "NINJA",
          slot: null,
          code: "UNKNOWN_NINJA",
          message: "Ninja ninja:shodai is no longer in the catalogue",
        },
      ],
    });
    const drawer = await openSaved(user);
    const card = await within(drawer).findByRole("article", { name: "Gone" });
    expect(within(card).getByText("Needs attention")).toBeInTheDocument();
    expect(within(card).getByRole("note")).toHaveTextContent(
      "Ninja ninja:shodai is no longer in the catalogue",
    );
    expect(within(card).getByRole("note")).toHaveTextContent(
      "cannot be loaded. It is kept exactly as it was saved.",
    );
    expect(
      within(card).getByRole("button", { name: "Load Gone" }),
    ).toBeDisabled();
    await user.click(
      within(card).getByRole("button", { name: "More actions for Gone" }),
    );
    for (const name of ["Rename", "Duplicate", "Delete"])
      expect(within(card).getByRole("menuitem", { name })).toBeEnabled();
  });

  it("can load a build whose only problem is an incompatible weapon and shows the issue in the builder", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    const mismatched: NinjaBuildDraft = {
      profile: {
        character_id: "ninja:shodai",
        nature: "NONE",
        awakening_stage: "BASE",
      },
      equipment: { ...blankEquipment(), weapon: equipmentSelection("scroll") },
      accessories: blankAccessories(),
    };
    seedNinja("Mismatch", mismatched, {
      status: "NEEDS_ATTENTION",
      can_apply: true,
      issue_count: 1,
      issues: [
        {
          scope: "EQUIPMENT",
          slot: "WEAPON",
          code: "INCOMPATIBLE_WEAPON",
          message: "Scroll is incompatible with this Taijutsu Ninja",
        },
      ],
    });
    const drawer = await openSaved(user);
    const card = await within(drawer).findByRole("article", {
      name: "Mismatch",
    });
    expect(within(card).getByRole("note")).toHaveTextContent(
      "the Ninja Builder will show the same issue",
    );
    await user.click(
      within(card).getByRole("button", { name: "Load Mismatch" }),
    );
    await user.click(await screen.findByRole("button", { name: "Replace" }));
    await waitFor(() => expect(session().equipment.weapon).not.toBeNull());
    // Exactly as saved (the scroll is kept) and reported by the builder, not corrected.
    const issues = await screen.findByRole("region", { name: "Build issues" });
    expect(issues).toHaveTextContent(
      "Scroll is incompatible with this Taijutsu Ninja",
    );
    expect(session().equipment.weapon).toEqual(equipmentSelection("scroll"));
  });
});

describe("managing saved Ninjas", () => {
  it("renames, duplicates and deletes with the Saved Loadouts interaction", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    seedNinja("Tank", shodaiDraft());
    const drawer = await openSaved(user);
    const menu = async (action: string) => {
      const card = await within(drawer).findByRole("article", {
        name: /^(Tank|Bulwark|Tank \(copy\))$/,
      });
      await user.click(
        within(card).getByRole("button", { name: /^More actions for / }),
      );
      await user.click(within(card).getByRole("menuitem", { name: action }));
    };
    await menu("Rename");
    let dialog = await screen.findByRole("dialog", {
      name: "Rename saved Ninja",
    });
    const name = within(dialog).getByLabelText("Name");
    await user.clear(name);
    await user.type(name, "Bulwark");
    await user.click(within(dialog).getByRole("button", { name: "Rename" }));
    expect(
      await screen.findByText("Renamed to “Bulwark”."),
    ).toBeInTheDocument();
    expect(calls("rename_saved_ninja_build")[0][1]).toEqual({
      id: 1,
      name: "Bulwark",
    });

    await menu("Duplicate");
    dialog = await screen.findByRole("dialog", {
      name: "Duplicate saved Ninja",
    });
    expect(within(dialog).getByLabelText("Name")).toHaveValue("Bulwark (copy)");
    await user.click(within(dialog).getByRole("button", { name: "Duplicate" }));
    await screen.findByText("Duplicated as “Bulwark (copy)”.");
    expect(savedNinjas.size).toBe(2);
    expect(savedNinjas.get(2)!.build).toEqual(shodaiDraft());

    await user.click(
      await within(drawer).findByRole("button", {
        name: "More actions for Bulwark (copy)",
      }),
    );
    await user.click(screen.getByRole("menuitem", { name: "Delete" }));
    const confirm = await screen.findByRole("alertdialog", {
      name: "Delete “Bulwark (copy)”?",
    });
    expect(confirm).toHaveTextContent("removes only this saved Ninja");
    await user.click(within(confirm).getByRole("button", { name: "Delete" }));
    await screen.findByText("Deleted “Bulwark (copy)”.");
    expect([...savedNinjas.keys()]).toEqual([1]);
    // No Saved Loadout command was involved and the draft was not touched.
    expect(savedCalls()).toEqual([]);
    expect(session().ninja).toEqual(configured().ninja);
  });

  it("updates a saved Ninja from the current build only after confirming", async () => {
    const user = userEvent.setup();
    await start(user, "Natsu Dragneel", configured());
    seedNinja("Tank", shodaiDraft());
    const drawer = await openSaved(user);
    await user.click(
      await within(drawer).findByRole("button", {
        name: "More actions for Tank",
      }),
    );
    await user.click(
      screen.getByRole("menuitem", { name: "Update from current" }),
    );
    const confirm = await screen.findByRole("alertdialog", {
      name: "Update “Tank”?",
    });
    expect(calls("update_saved_ninja_build")).toHaveLength(0);
    await user.click(within(confirm).getByRole("button", { name: "Update" }));
    await screen.findByText("Updated “Tank” from the current Ninja Build.");
    expect(calls("update_saved_ninja_build")[0][1]).toEqual({
      id: 1,
      build: draftOf(configured()),
    });
    expect(savedNinjas.get(1)!.row.name).toBe("Tank");
  });

  it("disables Update from current without a Ninja and searches by build or Ninja name", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    seedNinja("Tank", shodaiDraft());
    seedNinja("Burst", draftOf(configured()));
    const drawer = await openSaved(user);
    await user.click(
      await within(drawer).findByRole("button", {
        name: "More actions for Tank",
      }),
    );
    expect(
      screen.getByRole("menuitem", { name: "Update from current" }),
    ).toBeDisabled();
    await user.keyboard("{Escape}");
    await user.type(within(drawer).getByRole("searchbox"), "natsu");
    await waitFor(() =>
      expect(
        within(drawer).queryByRole("article", { name: "Tank" }),
      ).toBeNull(),
    );
    expect(
      within(drawer).getByRole("article", { name: "Burst" }),
    ).toBeInTheDocument();
    expect(calls("list_saved_ninja_builds").at(-1)?.[1]).toEqual({
      query: "natsu",
    });
    await user.clear(within(drawer).getByRole("searchbox"));
    await user.type(within(drawer).getByRole("searchbox"), "zzz");
    expect(
      await within(drawer).findByText("No saved Ninjas match your search."),
    ).toBeInTheDocument();
  });

  it("explains an empty list", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    const drawer = await openSaved(user);
    expect(
      await within(drawer).findByText(/No saved Ninjas yet/),
    ).toBeInTheDocument();
  });
});
