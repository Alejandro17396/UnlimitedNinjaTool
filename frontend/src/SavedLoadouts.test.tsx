import { useState, type ComponentType } from "react";
import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { EquipmentBuilder, emptyLoadout } from "./EquipmentBuilder";
import { AccessoryBuilder, emptyAccessoryLoadout } from "./AccessoryBuilder";
import type { SavedLoadout, SavedSlot, SavedSummaryLine } from "./api";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

type Sel = { set_id: string; piece_id: string; stage: string } | null;
type Draft = Record<string, Sel>;
const cap = (s: string) => s[0].toUpperCase() + s.slice(1);

/**
 * A stand-in for the Rust commands. It keeps what Rust keeps (identity, timestamps, stored
 * selections) and answers what Rust answers (counts, status, apply), so these tests exercise the
 * React side of the contract: what is asked, when, and how the answer is presented.
 */
class FakeRust {
  rows: {
    id: number;
    name: string;
    created: string;
    updated: string;
    loadout: Draft;
  }[] = [];
  next = 1;
  clock = 0;
  constructor(
    readonly cfg: Config,
    readonly blank: Draft,
  ) {}
  stamp() {
    return `2026-09-30T10:${String(this.clock++).padStart(2, "0")}:00Z`;
  }
  seed(name: string, entries: Entry[]) {
    const at = this.stamp();
    const row = {
      id: this.next++,
      name,
      created: at,
      updated: at,
      loadout: this.cfg.make(entries),
    };
    this.rows.push(row);
    return row;
  }
  dto(row: FakeRust["rows"][number]): SavedLoadout {
    const slots: SavedSlot[] = this.cfg.slots.map((slot) => {
      const s = row.loadout[slot];
      return {
        slot: slot.toUpperCase(),
        slot_label: cap(slot),
        selection: s && {
          set_id: s.set_id,
          set_name: cap(s.set_id.split(":")[1]),
          piece_id: s.piece_id,
          piece_name: cap(slot),
          stage: s.stage,
          stage_label: s.stage,
        },
        issue:
          s && s.stage === "GONE"
            ? {
                code: "STAGE_UNAVAILABLE",
                message: `${cap(slot)}: stage GONE is no longer recorded`,
              }
            : null,
      };
    });
    const equipped = slots.filter((s) => s.selection).length;
    const issues = slots.filter((s) => s.issue).length;
    return {
      id: row.id,
      kind: this.cfg.kind,
      name: row.name,
      created_at: row.created,
      updated_at: row.updated,
      equipped,
      total: this.cfg.slots.length,
      complete: equipped === this.cfg.slots.length,
      status: issues ? "NEEDS_ATTENTION" : "READY",
      can_apply: issues === 0,
      issue_count: issues,
      slots,
      summary: issues ? [] : this.cfg.summary(slots),
    };
  }
  find(id: number) {
    const row = this.rows.find((r) => r.id === id);
    if (!row)
      throw {
        code: "NOT_FOUND",
        message: `Saved loadout ${id} does not exist`,
      };
    return row;
  }
  handle(command: string, a: Record<string, unknown>) {
    const k = this.cfg.kind;
    const occupied = (l: Draft) => Object.values(l).filter(Boolean).length;
    switch (command) {
      case `list_saved_${k}_loadouts`: {
        const q = String(a.query ?? "").toLowerCase();
        return [...this.rows]
          .sort((x, y) => y.updated.localeCompare(x.updated) || y.id - x.id)
          .filter((r) => r.name.toLowerCase().includes(q))
          .map((r) => this.dto(r));
      }
      case `create_saved_${k}_loadout`: {
        const name = String(a.name).trim();
        if (!name)
          throw { code: "INVALID_NAME", message: "Name cannot be empty" };
        if (!occupied(a.loadout as Draft))
          throw { code: "EMPTY_LOADOUT", message: "Equip at least one piece" };
        const at = this.stamp();
        const row = {
          id: this.next++,
          name,
          created: at,
          updated: at,
          loadout: structuredClone(a.loadout as Draft),
        };
        this.rows.push(row);
        return this.dto(row);
      }
      case `rename_saved_${k}_loadout`: {
        const row = this.find(a.id as number);
        row.name = String(a.name).trim();
        row.updated = this.stamp();
        return this.dto(row);
      }
      case `update_saved_${k}_loadout`: {
        const row = this.find(a.id as number);
        row.loadout = structuredClone(a.loadout as Draft);
        row.updated = this.stamp();
        return this.dto(row);
      }
      case `duplicate_saved_${k}_loadout`: {
        const source = this.find(a.id as number);
        const at = this.stamp();
        const row = {
          id: this.next++,
          name: String(a.name ?? `${source.name} (copy)`).trim(),
          created: at,
          updated: at,
          loadout: structuredClone(source.loadout),
        };
        this.rows.push(row);
        return this.dto(row);
      }
      case `delete_saved_${k}_loadout`: {
        const row = this.find(a.id as number);
        this.rows = this.rows.filter((r) => r !== row);
        return undefined;
      }
      case `apply_saved_${k}_loadout`: {
        const row = this.find(a.id as number);
        if (this.dto(row).issue_count)
          throw { code: "NEEDS_ATTENTION", message: "cannot be applied" };
        return structuredClone(row.loadout);
      }
    }
    return undefined;
  }
}
type Entry = [slot: string, set: string, stage: string];
interface Config {
  kind: "equipment" | "accessory";
  title: string;
  noun: string;
  library: string;
  slots: string[];
  make: (entries: Entry[]) => Draft;
  summary: (slots: SavedSlot[]) => SavedSummaryLine[];
  Builder: ComponentType<{ loadout: Draft; onChange: (l: Draft) => void }>;
  blank: () => Draft;
  install: () => void;
  summaryText: string;
  partialEntries: Entry[];
  otherEntries: Entry[];
  fullEntries: Entry[];
}

const kinds = ["kunai", "shuriken", "scroll"];
const equipmentSlots = [
  "weapon",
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
const equipmentSets: Record<string, string[]> = {
  izanami: ["BASE", "R1"],
  iron_will: ["BASE", "R2"],
};
const accessorySets: Record<string, string[]> = {
  izanami: ["BASE", "R1"],
  guren: ["BASE"],
};
const equipmentOptions = Object.entries(equipmentSets).flatMap(([id, stages]) =>
  [...kinds, ...equipmentSlots.slice(1)].flatMap((kind) =>
    stages.map((stage) => ({
      set_id: `equipment_set:${id}`,
      set_name: cap(id.replace("_", " ")),
      piece_id: `equipment_piece:${id}_${kind}`,
      stage,
      slot: kinds.includes(kind) ? "WEAPON" : kind.toUpperCase(),
      weapon_kind: kinds.includes(kind) ? kind.toUpperCase() : null,
      name: cap(kind),
      stats: [{ label: "Recorded stat", value: "82000", growth: null }],
      asset_id: null,
    })),
  ),
);
const accessoryOptions = Object.entries(accessorySets).flatMap(([id, stages]) =>
  accessorySlots.flatMap((slot, i) =>
    stages.map((stage) => ({
      set_id: `accessory_set:${id}`,
      set_name: cap(id),
      piece_id: `accessory_piece:${id}_${slot}`,
      stage,
      stage_label: stage,
      slot: slot.toUpperCase(),
      attribute_family: ["FORCE", "CHAKRA", "AGILITY", "POWER"][i >> 1],
      pair_family: ["FORCE", "CHAKRA", "AGILITY", "POWER"][i >> 1],
      name: `${cap(id)} ${cap(slot)}`,
      stats: [{ label: "Recorded stat", value: "68000", growth: null }],
      asset_id: null,
    })),
  ),
);
const emptyBuild = {
  previews: [],
  equipped: [],
  complete: false,
  active_bonuses: [],
  summary: [],
  ledger: [],
  conditional_effects: [],
  raw: {},
};
const noBonus = {
  family: null,
  category: null,
  slots: [],
  state: "MISSING_PIECES",
  active: false,
  reason: null,
  set_id: null,
  set_name: null,
  stage: null,
  stage_label: null,
  support: null,
  bonus: null,
};
const pieceOf = (set: string, slot: string, kind: Config["kind"]) =>
  kind === "equipment"
    ? `equipment_piece:${set}_${slot === "weapon" ? "kunai" : slot}`
    : `accessory_piece:${set}_${slot}`;
const maker =
  (kind: Config["kind"], slots: string[]) =>
  (entries: Entry[]): Draft => {
    const draft: Draft = Object.fromEntries(slots.map((s) => [s, null]));
    for (const [slot, set, stage] of entries)
      draft[slot] = {
        set_id: `${kind}_set:${set}`,
        piece_id: pieceOf(set, slot, kind),
        stage,
      };
    return draft;
  };
const configs: Config[] = [
  {
    kind: "equipment",
    title: "Saved Equipment Loadouts",
    noun: "Equipment",
    library: "Equipment Library",
    slots: equipmentSlots,
    make: maker("equipment", equipmentSlots),
    blank: emptyLoadout as unknown as () => Draft,
    Builder: EquipmentBuilder as unknown as Config["Builder"],
    summary: (slots) => {
      const n = slots.filter((s) => s.selection).length;
      return [
        {
          label: null,
          text: `Izanami ×${n}`,
          detail: "BASE, R1",
          state: "SET",
        },
      ];
    },
    summaryText: "Izanami ×2",
    install: () =>
      vi.mocked(invoke).mockImplementation(async (command) => {
        if (command === "get_equipment_builder_options")
          return { pieces: equipmentOptions };
        if (command === "evaluate_equipment_build") return emptyBuild;
        throw new Error(String(command));
      }),
    partialEntries: [
      ["weapon", "izanami", "R1"],
      ["armor", "izanami", "BASE"],
    ],
    otherEntries: [
      ["cloak", "iron_will", "R2"],
      ["boots", "iron_will", "BASE"],
      ["belt", "iron_will", "BASE"],
    ],
    fullEntries: equipmentSlots.map((s) => [s, "izanami", "BASE"] as Entry),
  },
  {
    kind: "accessory",
    title: "Saved Accessory Loadouts",
    noun: "Accessory",
    library: "Accessory Library",
    slots: accessorySlots,
    make: maker("accessory", accessorySlots),
    blank: emptyAccessoryLoadout as unknown as () => Draft,
    Builder: AccessoryBuilder as unknown as Config["Builder"],
    summary: () => [
      { label: "FORCE", text: "Izanami R1", detail: null, state: "SAME_SET" },
      {
        label: "CHAKRA",
        text: "Guren BASE + Izanami BASE",
        detail: "Different sets: no pair bonus",
        state: "MIXED_SETS",
      },
      { label: "AGILITY", text: "Empty", detail: null, state: "EMPTY" },
      { label: "POWER", text: "Empty", detail: null, state: "EMPTY" },
    ],
    summaryText: "Izanami R1",
    install: () =>
      vi.mocked(invoke).mockImplementation(async (command) => {
        if (command === "get_accessory_builder_options")
          return { pieces: accessoryOptions };
        if (command === "evaluate_accessory_build")
          return { ...emptyBuild, pairs: [], full_set: noBonus };
        throw new Error(String(command));
      }),
    partialEntries: [
      ["headband", "izanami", "R1"],
      ["necklace", "izanami", "R1"],
    ],
    otherEntries: [
      ["pendant", "guren", "BASE"],
      ["amulet", "izanami", "BASE"],
      ["ring", "guren", "BASE"],
    ],
    fullEntries: accessorySlots.map((s) => [s, "izanami", "BASE"] as Entry),
  },
];

let rust: FakeRust;
function install(cfg: Config) {
  cfg.install();
  const base = vi.mocked(invoke).getMockImplementation()!;
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (/_saved_(equipment|accessory)_loadout/.test(command))
      return rust.handle(command, (args ?? {}) as Record<string, unknown>);
    return base(command, args);
  });
}
const writes = () =>
  vi
    .mocked(invoke)
    .mock.calls.filter((c) =>
      /^(create|rename|update|duplicate|delete)_saved_/.test(String(c[0])),
    )
    .map((c) => String(c[0]).split("_")[0]);
const calls = (name: string) =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === name);
const draft = () =>
  JSON.parse(screen.getByTestId("draft").textContent!) as Draft;

describe.each(configs)("Saved $noun Loadouts", (cfg) => {
  function Harness({ initial }: { initial: Draft }) {
    const [value, setValue] = useState(initial);
    return (
      <>
        <cfg.Builder loadout={value} onChange={setValue} />
        <pre data-testid="draft">{JSON.stringify(value)}</pre>
      </>
    );
  }
  async function show(
    entries: Entry[] = [],
    seed: (r: FakeRust) => void = () => {},
  ) {
    seed(rust);
    const user = userEvent.setup();
    render(<Harness initial={cfg.make(entries)} />);
    await screen.findByRole("region", { name: cfg.library });
    return user;
  }
  const saveButton = () => screen.getByRole("button", { name: "Save current" });
  async function openDrawer(user: ReturnType<typeof userEvent.setup>) {
    await user.click(screen.getByRole("button", { name: "Saved loadouts" }));
    const drawer = await screen.findByRole("dialog", { name: cfg.title });
    await within(drawer).findByRole("searchbox");
    return drawer;
  }
  const card = (drawer: HTMLElement, name: string) =>
    within(drawer).getByRole("article", { name });
  async function action(
    user: ReturnType<typeof userEvent.setup>,
    article: HTMLElement,
    item: string,
  ) {
    await user.click(
      within(article).getByRole("button", { name: /^More actions for / }),
    );
    await user.click(screen.getByRole("menuitem", { name: item }));
  }
  const modal = (name: string) =>
    screen.queryByRole("dialog", { name }) ??
    screen.getByRole("alertdialog", { name });

  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    rust = new FakeRust(cfg, cfg.make([]));
    install(cfg);
  });

  it("offers the Saved loadouts drawer and Save current without loading anything on open", async () => {
    await show();
    expect(
      screen.getByRole("button", { name: "Saved loadouts" }),
    ).toBeInTheDocument();
    expect(saveButton()).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: /^Advanced Filters/ }),
    ).toBeInTheDocument();
    expect(
      vi.mocked(invoke).mock.calls.filter((c) => /saved/.test(String(c[0]))),
    ).toHaveLength(0);
  });

  it("enables Save current only when at least one piece is equipped", async () => {
    await show();
    expect(saveButton()).toBeDisabled();
    expect(saveButton()).toHaveAttribute(
      "title",
      "Equip at least one piece to save it.",
    );
  });
  it("enables Save current with one piece", async () => {
    await show([cfg.partialEntries[0]]);
    expect(saveButton()).toBeEnabled();
  });

  it("saves the current loadout as a new one after asking for a name", async () => {
    const user = await show(cfg.partialEntries);
    await user.click(saveButton());
    const dialog = modal("Save current loadout");
    expect(
      within(dialog).getByText(/Saves the 2 equipped pieces/),
    ).toBeVisible();
    const confirm = within(dialog).getByRole("button", { name: "Save" });
    expect(confirm).toBeDisabled();
    await user.type(within(dialog).getByRole("textbox"), "  Speed Test  ");
    await user.click(confirm);
    expect(await screen.findByText("Saved “Speed Test”.")).toBeInTheDocument();
    expect(calls(`create_saved_${cfg.kind}_loadout`)).toEqual([
      [
        `create_saved_${cfg.kind}_loadout`,
        { name: "Speed Test", loadout: cfg.make(cfg.partialEntries) },
      ],
    ]);
    expect(rust.rows).toHaveLength(1);
    // The draft is unchanged and the dialog is gone.
    expect(draft()).toEqual(cfg.make(cfg.partialEntries));
    expect(
      screen.queryByRole("dialog", { name: "Save current loadout" }),
    ).toBeNull();
    const drawer = await openDrawer(user);
    const article = card(drawer, "Speed Test");
    expect(
      within(article).getByText(`2/${cfg.slots.length} · Partial`),
    ).toBeInTheDocument();
  });

  it("validates the name and keeps the dialog open when Rust refuses", async () => {
    const user = await show(cfg.partialEntries);
    await user.click(saveButton());
    const dialog = modal("Save current loadout");
    const input = within(dialog).getByRole("textbox");
    await user.type(input, "x");
    await user.clear(input);
    expect(within(dialog).getByText("Enter a name.")).toBeInTheDocument();
    await user.type(input, "   ");
    expect(within(dialog).getByRole("button", { name: "Save" })).toBeDisabled();
    // Rust refusal stays visible where the user acted.
    vi.mocked(invoke).mockImplementationOnce(async () => {
      throw { code: "INVALID_LOADOUT", message: "Armor: something changed" };
    });
    await user.clear(input);
    await user.type(input, "Broken");
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    expect(
      await within(dialog).findByText(
        /Cannot be saved: Armor: something changed/,
      ),
    ).toBeInTheDocument();
    expect(rust.rows).toHaveLength(0);
    await user.keyboard("{Escape}");
    expect(
      screen.queryByRole("dialog", { name: "Save current loadout" }),
    ).toBeNull();
  });

  it("lists saved loadouts with Complete/Partial counts and the summary computed by Rust", async () => {
    const user = await show([], (r) => {
      r.seed("Full one", cfg.fullEntries);
      r.seed("Partial one", cfg.partialEntries);
    });
    const drawer = await openDrawer(user);
    const total = cfg.slots.length;
    expect(
      within(card(drawer, "Full one")).getByText(
        `${total}/${total} · Complete`,
      ),
    ).toBeInTheDocument();
    const partial = card(drawer, "Partial one");
    expect(
      within(partial).getByText(`2/${total} · Partial`),
    ).toBeInTheDocument();
    expect(within(partial).getByText(cfg.summaryText)).toBeInTheDocument();
    expect(within(partial).getByText(/Updated /)).toBeInTheDocument();
    // Most recently updated first.
    expect(
      within(drawer)
        .getAllByRole("article")
        .map((a) => within(a).getAllByText(/one$/)[0].textContent),
    ).toEqual(["Partial one", "Full one"]);
  });

  it("shows the pair summary of Accessories without claiming a bonus", async () => {
    if (cfg.kind !== "accessory") return;
    const user = await show([], (r) => r.seed("Pairs", cfg.partialEntries));
    const drawer = await openDrawer(user);
    const article = card(drawer, "Pairs");
    expect(within(article).getByText("FORCE")).toBeInTheDocument();
    expect(
      within(article).getByText("Guren BASE + Izanami BASE"),
    ).toBeInTheDocument();
    expect(
      within(article).getByText("Different sets: no pair bonus"),
    ).toBeInTheDocument();
    expect(within(article).queryByText(/active/i)).toBeNull();
  });

  it("searches by name through Rust and reports an empty result", async () => {
    const user = await show([], (r) => {
      r.seed("Jigen Speed Test", cfg.partialEntries);
      r.seed("Iron Will 4+2", cfg.fullEntries);
    });
    const drawer = await openDrawer(user);
    expect(within(drawer).getAllByRole("article")).toHaveLength(2);
    await user.type(within(drawer).getByRole("searchbox"), "IRON");
    await waitFor(() =>
      expect(within(drawer).getAllByRole("article")).toHaveLength(1),
    );
    expect(card(drawer, "Iron Will 4+2")).toBeInTheDocument();
    expect(calls(`list_saved_${cfg.kind}_loadouts`).at(-1)![1]).toEqual({
      query: "IRON",
    });
    await user.clear(within(drawer).getByRole("searchbox"));
    await user.type(within(drawer).getByRole("searchbox"), "zzz");
    expect(
      await within(drawer).findByText("No saved loadouts match your search."),
    ).toBeInTheDocument();
  });

  it("explains an empty drawer", async () => {
    const user = await show();
    const drawer = await openDrawer(user);
    expect(
      within(drawer).getByText(/No saved .* loadouts yet/),
    ).toBeInTheDocument();
  });

  it("applies the exact saved snapshot to an empty draft without confirmation", async () => {
    const user = await show([], (r) =>
      r.seed("Partial one", cfg.partialEntries),
    );
    const drawer = await openDrawer(user);
    await user.click(
      within(card(drawer, "Partial one")).getByRole("button", {
        name: "Apply Partial one",
      }),
    );
    await waitFor(() => expect(draft()).toEqual(cfg.make(cfg.partialEntries)));
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(screen.queryByRole("dialog", { name: cfg.title })).toBeNull();
    expect(
      screen.getByText("Applied “Partial one” to the current loadout."),
    ).toBeInTheDocument();
    expect(writes()).toEqual([]);
  });

  it("asks before replacing a different draft, and replaces it entirely (empty slots stay empty)", async () => {
    const user = await show(cfg.otherEntries, (r) =>
      r.seed("Partial one", cfg.partialEntries),
    );
    const drawer = await openDrawer(user);
    const apply = () =>
      user.click(
        within(card(drawer, "Partial one")).getByRole("button", {
          name: "Apply Partial one",
        }),
      );
    await apply();
    const dialog = await screen.findByRole("alertdialog", {
      name: "Replace current loadout?",
    });
    expect(
      within(dialog).getByText(
        `Applying “Partial one” will replace your current ${cfg.noun} selections.`,
      ),
    ).toBeInTheDocument();
    // Cancel changes nothing and keeps the drawer.
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(draft()).toEqual(cfg.make(cfg.otherEntries));
    expect(screen.getByRole("dialog", { name: cfg.title })).toBeInTheDocument();
    await apply();
    await user.click(
      within(await screen.findByRole("alertdialog")).getByRole("button", {
        name: "Replace",
      }),
    );
    // Exactly the saved partial loadout: the other slots were cleared, not merged.
    await waitFor(() => expect(draft()).toEqual(cfg.make(cfg.partialEntries)));
    expect(screen.queryByRole("dialog", { name: cfg.title })).toBeNull();
    expect(writes()).toEqual([]);
  });

  it("does not ask when applying would lose nothing", async () => {
    const user = await show(cfg.partialEntries, (r) =>
      r.seed("Same", cfg.partialEntries),
    );
    const drawer = await openDrawer(user);
    await user.click(
      within(card(drawer, "Same")).getByRole("button", { name: "Apply Same" }),
    );
    await waitFor(() =>
      expect(
        screen.getByText("Applied “Same” to the current loadout."),
      ).toBeVisible(),
    );
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("keeps the draft and the saved loadout independent after Apply", async () => {
    const user = await show([], (r) => r.seed("Original", cfg.partialEntries));
    let drawer = await openDrawer(user);
    await user.click(
      within(card(drawer, "Original")).getByRole("button", {
        name: "Apply Original",
      }),
    );
    await waitFor(() => expect(draft()).toEqual(cfg.make(cfg.partialEntries)));
    // Edit the draft: nothing is written and the saved loadout is exactly as before.
    const first = cfg.partialEntries[0][0];
    await user.click(
      screen.getByRole("button", { name: `Remove ${cap(first)}` }),
    );
    expect(draft()[first]).toBeNull();
    expect(writes()).toEqual([]);
    expect(rust.rows[0].loadout).toEqual(cfg.make(cfg.partialEntries));
    // Applying again restores the stored loadout, replacing the edited draft.
    drawer = await openDrawer(user);
    await user.click(
      within(card(drawer, "Original")).getByRole("button", {
        name: "Apply Original",
      }),
    );
    await user.click(
      within(await screen.findByRole("alertdialog")).getByRole("button", {
        name: "Replace",
      }),
    );
    await waitFor(() => expect(draft()).toEqual(cfg.make(cfg.partialEntries)));
  });

  it("renames explicitly", async () => {
    const user = await show([], (r) => r.seed("Old name", cfg.partialEntries));
    const drawer = await openDrawer(user);
    await action(user, card(drawer, "Old name"), "Rename");
    const dialog = modal("Rename loadout");
    const input = within(dialog).getByRole("textbox");
    expect(input).toHaveValue("Old name");
    await user.clear(input);
    await user.type(input, "  New name ");
    await user.click(within(dialog).getByRole("button", { name: "Rename" }));
    expect(
      await screen.findByText("Renamed to “New name”."),
    ).toBeInTheDocument();
    expect(calls(`rename_saved_${cfg.kind}_loadout`)[0][1]).toEqual({
      id: 1,
      name: "New name",
    });
    expect(
      await within(drawer).findByRole("article", { name: "New name" }),
    ).toBeInTheDocument();
    expect(
      within(drawer).queryByRole("article", { name: "Old name" }),
    ).toBeNull();
  });

  it("updates from the current loadout only after an explicit confirmation", async () => {
    const user = await show(cfg.otherEntries, (r) =>
      r.seed("Keep me", cfg.partialEntries),
    );
    const drawer = await openDrawer(user);
    await action(user, card(drawer, "Keep me"), "Update from current");
    const dialog = screen.getByRole("alertdialog", {
      name: "Update “Keep me”?",
    });
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(writes()).toEqual([]);
    expect(rust.rows[0].loadout).toEqual(cfg.make(cfg.partialEntries));
    await action(user, card(drawer, "Keep me"), "Update from current");
    await user.click(
      within(screen.getByRole("alertdialog")).getByRole("button", {
        name: "Update",
      }),
    );
    expect(
      await screen.findByText("Updated “Keep me” from the current loadout."),
    ).toBeInTheDocument();
    expect(writes()).toEqual(["update"]);
    expect(rust.rows[0].loadout).toEqual(cfg.make(cfg.otherEntries));
    expect(
      await within(drawer).findByText(`3/${cfg.slots.length} · Partial`),
    ).toBeInTheDocument();
    // The current draft is untouched by the update.
    expect(draft()).toEqual(cfg.make(cfg.otherEntries));
  });

  it("cannot update from an empty draft", async () => {
    const user = await show([], (r) => r.seed("Saved", cfg.partialEntries));
    const drawer = await openDrawer(user);
    await user.click(
      within(card(drawer, "Saved")).getByRole("button", {
        name: /^More actions for /,
      }),
    );
    expect(
      screen.getByRole("menuitem", { name: "Update from current" }),
    ).toBeDisabled();
  });

  it("duplicates into an independent loadout with a proposed name", async () => {
    const user = await show([], (r) => r.seed("Source", cfg.partialEntries));
    const drawer = await openDrawer(user);
    await action(user, card(drawer, "Source"), "Duplicate");
    const dialog = modal("Duplicate loadout");
    expect(within(dialog).getByRole("textbox")).toHaveValue("Source (copy)");
    await user.click(within(dialog).getByRole("button", { name: "Duplicate" }));
    expect(
      await screen.findByText("Duplicated as “Source (copy)”."),
    ).toBeInTheDocument();
    expect(
      await within(drawer).findByRole("article", { name: "Source (copy)" }),
    ).toBeInTheDocument();
    expect(card(drawer, "Source")).toBeInTheDocument();
    expect(rust.rows.map((r) => r.id)).toEqual([1, 2]);
  });

  it("deletes only after confirmation and never touches the current loadout", async () => {
    const user = await show(cfg.otherEntries, (r) => {
      r.seed("Doomed", cfg.partialEntries);
      r.seed("Survivor", cfg.fullEntries);
    });
    const drawer = await openDrawer(user);
    await action(user, card(drawer, "Doomed"), "Delete");
    const dialog = screen.getByRole("alertdialog", {
      name: "Delete “Doomed”?",
    });
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(writes()).toEqual([]);
    expect(rust.rows).toHaveLength(2);
    await action(user, card(drawer, "Doomed"), "Delete");
    await user.click(
      within(screen.getByRole("alertdialog")).getByRole("button", {
        name: "Delete",
      }),
    );
    expect(await screen.findByText("Deleted “Doomed”.")).toBeInTheDocument();
    await waitFor(() =>
      expect(
        within(drawer).queryByRole("article", { name: "Doomed" }),
      ).toBeNull(),
    );
    expect(card(drawer, "Survivor")).toBeInTheDocument();
    expect(draft()).toEqual(cfg.make(cfg.otherEntries));
  });

  it("keeps loadouts with the same name apart and acts on the one chosen", async () => {
    const user = await show([], (r) => {
      r.seed("Twin", cfg.partialEntries);
      r.seed("Twin", cfg.fullEntries);
    });
    const drawer = await openDrawer(user);
    const articles = within(drawer).getAllByRole("article");
    expect(articles).toHaveLength(2);
    // Same visible name, unambiguous accessible names (time of the last update).
    const applyNames = within(drawer)
      .getAllByRole("button", { name: /^Apply / })
      .map((b) => b.getAttribute("aria-label"));
    expect(new Set(applyNames).size).toBe(2);
    // Deleting the second one leaves the first.
    await action(user, articles[0], "Delete");
    await user.click(
      within(screen.getByRole("alertdialog")).getByRole("button", {
        name: "Delete",
      }),
    );
    await waitFor(() => expect(rust.rows).toHaveLength(1));
    expect(calls(`delete_saved_${cfg.kind}_loadout`)[0][1]).toEqual({ id: 2 });
    expect(rust.rows[0].id).toBe(1);
  });

  it("presents a loadout that needs attention, keeps it and blocks Apply", async () => {
    const user = await show(cfg.otherEntries, (r) => {
      const [slot, set] = cfg.partialEntries[0];
      r.seed("Stale one", [[slot, set, "GONE"], cfg.partialEntries[1]]);
    });
    const drawer = await openDrawer(user);
    const article = card(drawer, "Stale one");
    expect(within(article).getByText("Needs attention")).toBeInTheDocument();
    expect(
      within(article).getAllByText(/stage GONE is no longer recorded/).length,
    ).toBeGreaterThan(0);
    expect(within(article).getByRole("note")).toBeInTheDocument();
    // It is inspectable exactly as saved (pieces open by default) and Apply is blocked.
    expect(
      within(article).getByText(/GONE/, { selector: "span" }),
    ).toBeVisible();
    const apply = within(article).getByRole("button", {
      name: "Apply Stale one",
    });
    expect(apply).toBeDisabled();
    await user.click(apply);
    expect(calls(`apply_saved_${cfg.kind}_loadout`)).toHaveLength(0);
    expect(draft()).toEqual(cfg.make(cfg.otherEntries));
    // The other actions still work on it.
    await action(user, article, "Duplicate");
    await user.click(
      within(modal("Duplicate loadout")).getByRole("button", {
        name: "Duplicate",
      }),
    );
    await waitFor(() => expect(rust.rows).toHaveLength(2));
    expect(rust.rows[1].loadout).toEqual(rust.rows[0].loadout);
  });

  it("surfaces Rust's refusal to apply as an error, never a partial apply", async () => {
    const user = await show(cfg.otherEntries, (r) =>
      r.seed("Fine", cfg.partialEntries),
    );
    const drawer = await openDrawer(user);
    vi.mocked(invoke).mockImplementationOnce(async () => {
      throw { code: "NEEDS_ATTENTION", message: "Armor: piece is gone" };
    });
    await user.click(
      within(card(drawer, "Fine")).getByRole("button", { name: "Apply Fine" }),
    );
    expect(
      await within(drawer).findByText(/Needs attention: Armor: piece is gone/),
    ).toBeInTheDocument();
    expect(draft()).toEqual(cfg.make(cfg.otherEntries));
  });

  it("limits names to 80 characters in every name dialog, including the proposed copy name", async () => {
    const longName = "n".repeat(80);
    const user = await show(cfg.partialEntries, (r) =>
      r.seed(longName, cfg.partialEntries),
    );
    await user.click(saveButton());
    expect(
      within(modal("Save current loadout")).getByRole("textbox"),
    ).toHaveAttribute("maxlength", "80");
    await user.keyboard("{Escape}");
    const drawer = await openDrawer(user);
    await action(user, card(drawer, longName), "Duplicate");
    const proposed = within(modal("Duplicate loadout")).getByRole("textbox");
    expect(proposed).toHaveAttribute("maxlength", "80");
    expect((proposed as HTMLInputElement).value.length).toBeLessThanOrEqual(80);
    expect((proposed as HTMLInputElement).value).toMatch(/\(copy\)$/);
  });

  it("closes the drawer with Escape and a dialog without closing the drawer", async () => {
    const user = await show([], (r) => r.seed("Esc", cfg.partialEntries));
    const drawer = await openDrawer(user);
    await action(user, card(drawer, "Esc"), "Delete");
    expect(screen.getByRole("alertdialog")).toBeInTheDocument();
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(screen.getByRole("dialog", { name: cfg.title })).toBeInTheDocument();
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog", { name: cfg.title })).toBeNull();
    // Focus returns to the button that opened it.
    expect(
      screen.getByRole("button", { name: "Saved loadouts" }),
    ).toHaveFocus();
  });

  it("leaves the Advanced Filters of the builder working next to the saved actions", async () => {
    const user = await show(cfg.partialEntries);
    await user.click(screen.getByRole("button", { name: /^Advanced Filters/ }));
    expect(
      await screen.findByRole("dialog", { name: "Advanced filters" }),
    ).toBeInTheDocument();
    expect(screen.queryByRole("dialog", { name: cfg.title })).toBeNull();
  });
});
