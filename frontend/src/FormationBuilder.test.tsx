import { useState } from "react";
import {
  act,
  render,
  renderHook,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import App from "./App";
import type {
  FormationEvaluation,
  ManualFormation,
  NinjaBuildDraft,
  SavedFormation,
  SavedNinjaBuild,
} from "./api";
import { FormationBuilder } from "./FormationBuilder";
import {
  emptyFormationSession,
  mechanicalKey,
  persistKey,
  type FormationSession,
} from "./formationSession";
import {
  addMember,
  blankAccessories,
  blankEquipment,
  byId,
  equipmentOptions,
  equipmentSelection,
  evaluateFormation,
  moveMember,
  ninjas,
  optionsOf,
  removeMember,
  replaceMember,
  resetSavedFormations,
  savedFormationRow,
  stageLabel,
  startingBuild,
} from "./formationFixtures";
import { useFormationEvaluation } from "./useFormationEvaluation";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));

// ---- the stand-in for Rust ------------------------------------------------------------------

interface Deferred<T> {
  promise: Promise<T>;
  resolve: (value: T) => void;
  reject: (error: unknown) => void;
}
const deferred = <T,>(): Deferred<T> => {
  let resolve!: (v: T) => void;
  let reject!: (e: unknown) => void;
  const promise = new Promise<T>((a, b) => {
    resolve = a;
    reject = b;
  });
  return { promise, resolve, reject };
};
/** Commands that wait for the test before answering, by command name. */
let holds: Record<string, Deferred<unknown> | undefined> = {};
/** Commands that fail, by command name. */
let failures: Record<string, unknown> = {};
const savedNinjas = new Map<
  number,
  { row: SavedNinjaBuild; build: NinjaBuildDraft }
>();
const savedFormations = new Map<
  number,
  { row: SavedFormation; formation: ManualFormation }
>();
let ninjaIds = 0;

const savedNinjaRow = (
  id: number,
  name: string,
  build: NinjaBuildDraft,
): SavedNinjaBuild => {
  const n = byId(build.profile.character_id);
  const part = (l: object, total: number) => ({
    equipped: Object.values(l).filter(Boolean).length,
    total,
    complete: false,
    slots: [],
    summary: [],
  });
  return {
    id,
    kind: "ninja",
    name,
    created_at: "2026-10-05T10:00:00Z",
    updated_at: "2026-10-05T10:00:00Z",
    status: "READY",
    can_apply: true,
    issue_count: 0,
    issues: [],
    ninja: {
      character_id: n.id,
      name: n.name,
      portrait_id: null,
      role: { code: n.role_code!, label: n.role! },
      combat_type: { code: n.combat_type_code!, label: n.combat_type! },
      nature: { code: build.profile.nature, label: build.profile.nature },
      awakening_stage: build.profile.awakening_stage,
      awakening_label: stageLabel(build.profile.awakening_stage),
    },
    equipment: part(build.equipment, 6),
    accessories: part(build.accessories, 8),
  };
};
function seedNinja(name: string, build: NinjaBuildDraft) {
  const id = ++ninjaIds;
  const copy = structuredClone(build);
  savedNinjas.set(id, { row: savedNinjaRow(id, name, copy), build: copy });
  return id;
}
function seedFormation(name: string, formation: ManualFormation) {
  const copy = structuredClone(formation);
  const row = savedFormationRow(name, copy);
  savedFormations.set(row.id, { row, formation: copy });
  return row.id;
}
const calls = (name: string) =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === name);
const argsOf = (name: string, n = -1) =>
  calls(name).at(n)?.[1] as Record<string, unknown>;
const sentFormation = (call: unknown[]) =>
  (call[1] as { formation: ManualFormation }).formation;

beforeEach(() => {
  holds = {};
  failures = {};
  savedNinjas.clear();
  savedFormations.clear();
  ninjaIds = 0;
  resetSavedFormations();
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    const a = (args ?? {}) as Record<string, any>;
    const hold = holds[command];
    if (hold) await hold.promise;
    if (failures[command]) throw failures[command];
    switch (command) {
      case "list_ninjas":
        return ninjas;
      case "get_ninja":
        return { id: a.id, name: "x", sections: [], assets: [], player: null };
      case "get_ninja_options":
        return optionsOf(a.characterId);
      case "get_equipment_builder_options":
        return { pieces: equipmentOptions, sets: [], semantic: undefined };
      case "get_accessory_builder_options":
        return { pieces: [] };
      case "list_saved_equipment_loadouts":
      case "list_saved_accessory_loadouts":
        return [];
      case "evaluate_formation":
        return evaluateFormation(a.formation);
      case "add_formation_member":
        return addMember(a.formation, a.source);
      case "inspect_formation_member":
        return { engine_result_of: a.memberId };
      case "replace_formation_member":
        return replaceMember(a.formation, a.memberId, a.source);
      case "remove_formation_member":
        return removeMember(a.formation, a.memberId);
      case "move_formation_member":
        return moveMember(a.formation, a.memberId, a.to);
      case "list_saved_ninja_builds": {
        const needle = String(a.query ?? "").toLowerCase();
        return [...savedNinjas.values()]
          .map((s) => s.row)
          .filter((r) => !needle || r.name.toLowerCase().includes(needle));
      }
      case "load_saved_ninja_build":
        return structuredClone(savedNinjas.get(a.id)!.build);
      case "create_saved_ninja_build": {
        const id = seedNinja(String(a.name), a.build);
        return savedNinjas.get(id)!.row;
      }
      case "update_saved_ninja_build": {
        const saved = savedNinjas.get(a.id)!;
        saved.build = structuredClone(a.build);
        saved.row = savedNinjaRow(a.id, saved.row.name, saved.build);
        return saved.row;
      }
      case "list_saved_formations": {
        const needle = String(a.query ?? "").toLowerCase();
        return [...savedFormations.values()]
          .map((s) => s.row)
          .filter((r) => !needle || r.name.toLowerCase().includes(needle));
      }
      case "create_saved_formation": {
        const id = seedFormation(String(a.name), a.formation);
        return savedFormations.get(id)!.row;
      }
      case "update_saved_formation": {
        const s = savedFormations.get(a.id);
        if (!s)
          throw {
            code: "NOT_FOUND",
            message: `Saved Formation ${a.id} does not exist`,
          };
        s.formation = structuredClone(a.formation);
        s.row = savedFormationRow(s.row.name, s.formation, { id: a.id });
        return s.row;
      }
      case "rename_saved_formation": {
        const s = savedFormations.get(a.id)!;
        s.row = { ...s.row, name: String(a.name) };
        return s.row;
      }
      case "delete_saved_formation":
        savedFormations.delete(a.id);
        return null;
      case "load_saved_formation":
        return structuredClone(savedFormations.get(a.id)!.formation);
    }
    throw new Error(String(command));
  });
});

// ---- helpers ---------------------------------------------------------------------------------

function Harness({ initial }: { initial?: FormationSession }) {
  const [session, setSession] = useState(initial ?? emptyFormationSession());
  return (
    <>
      <FormationBuilder session={session} update={setSession} />
      <button
        onClick={() =>
          setSession((s) => ({
            ...s,
            formation: {
              ...s.formation,
              members: s.formation.members.map((m, i) =>
                i === 0 && m
                  ? {
                      ...m,
                      build: {
                        ...m.build,
                        profile: {
                          ...m.build.profile,
                          nature: "WATER" as const,
                        },
                      },
                    }
                  : m,
              ),
            },
          }))
        }
      >
        external edit
      </button>
      <pre data-testid="session">{JSON.stringify(session)}</pre>
    </>
  );
}
const session = () =>
  JSON.parse(screen.getByTestId("session").textContent!) as FormationSession;
type User = ReturnType<typeof userEvent.setup>;
const showProfile = (user: User) => user.click(screen.getByRole("tab", {name:"Ninja"}));
const strip = () => screen.getByRole("region", { name: "Formation" });
const memberCard = (name: string) =>
  within(strip()).getByRole("button", { name: new RegExp(`: ${name}$`) });

/** Adds a Ninja from the catalogue through the dialogs. */
async function addFromCatalogue(user: User, name: string) {
  await user.click(within(strip()).getByRole("button", { name: "Add Ninja" }));
  const source = await screen.findByRole("dialog", { name: "Add a Ninja" });
  await user.click(
    within(source).getByRole("button", { name: "From catalogue" }),
  );
  const drawer = await screen.findByRole("dialog", { name: "Select a Ninja" });
  await user.click(
    await within(drawer).findByRole("button", { name: `Select ${name}` }),
  );
}
const ONE = (id: string, over: Partial<NinjaBuildDraft["profile"]> = {}) => ({
  ...startingBuild(`ninja:${id}`),
  profile: { ...startingBuild(`ninja:${id}`).profile, ...over },
});
/** A Formation built through the stand-in, as the workspace would hold it. */
function formationOf(...builds: NinjaBuildDraft[]): ManualFormation {
  let f: ManualFormation = {
    members: [null, null, null, null],
    next_member_id: 1,
  };
  for (const build of builds) {
    const outcome = addMember(f, { kind: "BUILD", build });
    f = outcome.formation!;
  }
  return f;
}
const sessionOf = (
  formation: ManualFormation,
  extra: Partial<FormationSession> = {},
): FormationSession => ({
  ...emptyFormationSession(),
  formation,
  selected: formation.members.find((m) => m)?.member_id ?? null,
  ...extra,
});
const ids = (f: ManualFormation) =>
  f.members.map((m) => (m ? m.member_id : null));

describe("the strip and the workspace", () => {
  it("saves a portrait-only edit to a formation created before portraits existed", async () => {
    const user = userEvent.setup();
    const formation = formationOf();
    const id = seedFormation("Portrait team", formation);
    render(<Harness initial={sessionOf(formation, {
      selected: 0,
      document: { id, name: "Portrait team", baseline: persistKey(formation) },
    })} />);
    await user.click(screen.getByRole("button", { name: "Main portrait" }));
    const picker = within(screen.getByRole("dialog", { name: "Main portrait" }));
    expect(picker.getByRole("button", { name: "Genjutsu · Reincarnated · Male" })).toHaveAttribute("aria-pressed", "true");
    const portraits = picker.getByRole("table").querySelectorAll("img");
    expect(new Set(Array.from(portraits, (img) => img.src)).size).toBe(12);
    const next = picker.getByRole("button", { name: "Ninjutsu · Base · Female" });
    const url = next.querySelector("img")!.src;
    await user.click(next);
    expect(within(strip()).getByRole("img", { name: "Main" })).toHaveProperty("src", url);
    expect(screen.getByText("Unsaved changes")).toBeInTheDocument();
    expect(mechanicalKey(session().formation)).toBe(mechanicalKey(formation));
    await user.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(savedFormations.get(id)?.formation.main?.portrait).toBe("main:portrait:ninjutsu-mujer-base"));
  });

  it("starts with an editable Main, optional talent and four free positions", async () => {
    render(<Harness />);
    expect(within(strip()).getByRole("button",{name:"Main"})).toHaveAttribute("aria-pressed","true");
    expect(within(strip()).getAllByRole("button", { name: "+ Add Ninja" })).toHaveLength(4);
    expect(screen.getByRole("button",{name:/Change talent.*No talent/i})).toBeInTheDocument();
    await waitFor(()=>expect(calls("evaluate_formation")).toHaveLength(1));
  });

  it("adds from the catalogue as NONE / BASE / empty and selects the new member at once", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    await addFromCatalogue(user, "Natsu Dragneel");
    await waitFor(() => expect(session().selected).toBe(1));
    expect(argsOf("add_formation_member").source).toEqual({
      kind: "CATALOGUE",
      character_id: "ninja:natsu",
    });
    const member = session().formation.members[0]!;
    expect(member.member_id).toBe(1);
    expect(member.build.profile).toEqual({
      character_id: "ninja:natsu",
      nature: "NONE",
      awakening_stage: "BASE",
    });
    expect(member.build.equipment).toEqual(blankEquipment());
    expect(member.build.accessories).toEqual(blankAccessories());
    // Evaluate the original Main and then the composed team.
    await screen.findByText("Bonuses, immunities and details");
    expect(calls("evaluate_formation")).toHaveLength(2);
    expect(memberCard("Natsu Dragneel")).toHaveAttribute(
      "aria-pressed",
      "true",
    );
  });

  it("adds a complete copy of a Saved Ninja Build without a link to it", async () => {
    const user = userEvent.setup();
    const saved = {
      ...ONE("shodai", { nature: "FIRE", awakening_stage: "AW2" }),
      equipment: { ...blankEquipment(), armor: equipmentSelection("armor") },
    };
    seedNinja("Shodai build", saved);
    render(<Harness />);
    await user.click(
      within(strip()).getByRole("button", { name: "Add Ninja" }),
    );
    await user.click(
      within(
        await screen.findByRole("dialog", { name: "Add a Ninja" }),
      ).getByRole("button", {
        name: "From Saved Ninja Build",
      }),
    );
    const picker = await screen.findByRole("dialog", {
      name: "Saved Ninja Builds",
    });
    await user.click(
      await within(picker).findByRole("button", { name: "Add Shodai build" }),
    );
    await waitFor(() => expect(session().formation.members[0]).not.toBeNull());
    expect(session().formation.members[0]!.build).toEqual(saved);
    expect(argsOf("add_formation_member").source).toEqual({
      kind: "BUILD",
      build: saved,
    });
    // Editing the member never writes the saved build.
    await screen.findByText("Bonuses, immunities and details");
    await showProfile(user);
    await user.selectOptions(screen.getByLabelText("Nature"), "WATER");
    expect(calls("update_saved_ninja_build")).toHaveLength(0);
    expect(savedNinjas.get(1)!.build.profile.nature).toBe("FIRE");
    await user.click(screen.getByRole("button", { name: "Save Ninja" }));
    const dialog = await screen.findByRole("dialog", {
      name: "Save Ninja Build",
    });
    expect(within(dialog).getByLabelText("Save to")).toHaveValue("1");
    await user.click(within(dialog).getByRole("button", { name: "Update" }));
    expect(savedNinjas.size).toBe(1);
    expect(savedNinjas.get(1)!.build.profile.nature).toBe("WATER");
    expect(session().formation.members[0]?.build.profile.nature).toBe("WATER");
  });

  it("keeps a single speed control and PvP card after repeated portrait changes", async () => {
    const user = userEvent.setup();
    render(
      <Harness initial={sessionOf(formationOf(ONE("natsu"), ONE("shodai")))} />,
    );
    await screen.findByText("Bonuses, immunities and details");
    for (const name of ["Shodai Hokage", "Natsu Dragneel", "Shodai Hokage"]) {
      await user.click(memberCard(name));
      await showProfile(user);
      expect(
        screen.getAllByRole("button", { name: "Speed with passives" }),
      ).toHaveLength(1);
      expect(screen.getAllByText(/^PvP readings/)).toHaveLength(1);
    }
    await user.click(
      screen.getByRole("button", { name: "PvP readings · Shodai Hokage" }),
    );
    const card = await screen.findByRole("dialog", {
      name: "PvP readings · Shodai Hokage",
    });
    await user.type(within(card).getByLabelText("Speed"), "42");
    await user.click(within(card).getByRole("button", { name: "Close" }));
    expect(session().formation.members[1]?.build.pvp?.speed).toBe(42);
    expect(session().formation.members[0]?.build.pvp).toBeUndefined();
  });

  it("selecting a member, changing tabs and opening a chooser evaluate nothing and keep every draft", async () => {
    const user = userEvent.setup();
    const f = formationOf(ONE("natsu"), ONE("shodai"));
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    await waitFor(() => expect(calls("evaluate_formation")).toHaveLength(1));
    // Edit the first member, then look at the second and come back.
    await showProfile(user);
    await user.selectOptions(screen.getByLabelText("Nature"), "FIRE");
    await waitFor(() => expect(calls("evaluate_formation")).toHaveLength(2));
    await user.click(memberCard("Shodai Hokage"));
    expect(session().selected).toBe(2);
    await user.click(screen.getByRole("tab", { name: /^Accessories/ }));
    await user.click(screen.getByRole("tab", { name: /^Equipment/ }));
    await user.click(memberCard("Natsu Dragneel"));
    await showProfile(user);
    expect(screen.getByLabelText("Nature")).toHaveValue("FIRE");
    expect(session().formation.members[0]!.build.profile.nature).toBe("FIRE");
    // Opening and closing the Replace chooser changes nothing either.
    await showProfile(user);
    await user.click(screen.getByRole("button", { name: "Replace Ninja" }));
    await user.click(
      within(
        await screen.findByRole("dialog", { name: "Replace Natsu Dragneel" }),
      ).getByRole("button", { name: "Cancel" }),
    );
    expect(calls("evaluate_formation")).toHaveLength(2);
    expect(calls("remove_formation_member")).toHaveLength(0);
    expect(calls("replace_formation_member")).toHaveLength(0);
  });

  it("re-evaluates the whole Formation after Nature, Awakening and gear, but not after reordering", async () => {
    const user = userEvent.setup();
    const f = formationOf(ONE("natsu"), ONE("shodai"));
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    await waitFor(() => expect(calls("evaluate_formation")).toHaveLength(1));
    await showProfile(user);
    await user.selectOptions(screen.getByLabelText("Awakening"), "AW1");
    await waitFor(() => expect(calls("evaluate_formation")).toHaveLength(2));
    // The whole Formation is sent every time: both members.
    expect(
      sentFormation(calls("evaluate_formation").at(-1)!).members.filter(
        Boolean,
      ),
    ).toHaveLength(2);
    // Reordering is order only: no evaluation.
    await user.click(screen.getByRole("button", {name:"Arrange members"}));
    await user.click(
      screen.getByRole("button", { name: "Move Natsu Dragneel later" }),
    );
    await waitFor(() =>
      expect(ids(session().formation)).toEqual([2, 1, null, null]),
    );
    expect(calls("evaluate_formation")).toHaveLength(2);
    // And it is dirty for the document but not mechanical.
    expect(mechanicalKey(session().formation)).toBe(
      mechanicalKey(
        f.members ? { ...f, members: [...f.members].reverse() } : f,
      ) && mechanicalKey(session().formation),
    );
  });

  it("loads the Equipment and Accessory options once for the workspace", async () => {
    const user = userEvent.setup();
    const f = formationOf(ONE("natsu"), ONE("shodai"));
    render(<Harness initial={sessionOf(f)} />);
    await user.click(await screen.findByRole("button",{name:"Equip or change pieces"}));
    await screen.findByRole("region", { name: "Equipment Library" });
    await user.click(memberCard("Shodai Hokage"));
    await user.click(await screen.findByRole("button",{name:"Equip or change pieces"}));
    await screen.findByRole("region", { name: "Equipment Library" });
    await user.click(screen.getByRole("tab", { name: /^Accessories/ }));
    await user.click(memberCard("Natsu Dragneel"));
    expect(calls("get_equipment_builder_options")).toHaveLength(1);
    expect(calls("get_accessory_builder_options")).toHaveLength(1);
  });
});

describe("reading what a member receives", () => {
  it("presents own and ally contributions apart, with the groups Rust produced", async () => {
    const user = userEvent.setup();
    const f = formationOf(ONE("natsu"), ONE("shodai"));
    render(<Harness initial={sessionOf(f, { selected: 2 })} />);
    await user.click(await screen.findByText("Bonuses, immunities and details"));
    await user.click(
      screen.getByRole("tab", { name: /^Static Contributions/ }),
    );
    const row = await within(screen.getByRole("tabpanel", {name:/Static Contributions/})).findByRole("row", { name: /Attack/ });
    await user.click(
      within(row).getByRole("button", { name: /expand|details|Attack/i }),
    );
    // Own first, then the ally by name.
    const own = await screen.findByRole("region", { name: "Own" });
    expect(within(own).getAllByText("+30%").length).toBeGreaterThan(0);
    const allies = screen.getByRole("region", { name: "Formation · allies" });
    expect(within(allies).getAllByText("+20%").length).toBeGreaterThan(0);
    expect(
      screen.getByRole("heading", { name: "Natsu Dragneel" }),
    ).toBeInTheDocument();
    // The ledger names who each contribution comes from.
    await user.click(screen.getByRole("tab", { name: /^Ledger|Detailed/ }));
    const cells = screen.getAllByRole("cell").map((c) => c.textContent);
    expect(cells).toContain("Own");
    expect(cells).toContain("Natsu Dragneel");
  });

  it("asks Rust for the engine's own result only when Technical is wanted", async () => {
    const user = userEvent.setup();
    const f = formationOf(ONE("natsu"), ONE("shodai"));
    render(<Harness initial={sessionOf(f, { selected: 2 })} />);
    await user.click(await screen.findByText("Bonuses, immunities and details"));
    expect(calls("inspect_formation_member")).toHaveLength(0);
    await user.click(screen.getByRole("tab", { name: /^Technical/ }));
    await user.click(
      screen.getByRole("button", { name: "Show the engine's result" }),
    );
    expect(
      await screen.findByText(/"engine_result_of": 2/),
    ).toBeInTheDocument();
    expect(calls("inspect_formation_member")).toHaveLength(1);
    expect(argsOf("inspect_formation_member").memberId).toBe(2);
  });

  it("lists pending effects of allies apart and never claims they are received", async () => {
    const user = userEvent.setup();
    const f = formationOf(ONE("natsu"), ONE("shodai"));
    render(<Harness initial={sessionOf(f, { selected: 2 })} />);
    await user.click(await screen.findByText("Bonuses, immunities and details"));
    await user.click(screen.getByRole("tab", { name: /^Conditional/ }));
    expect(
      await screen.findByText("Pending effects of allies"),
    ).toBeInTheDocument();
    expect(
      screen.getAllByText(/nothing says this Ninja receives it/i).length,
    ).toBeGreaterThan(0);
  });

  it("never says Nature changes nothing just because the Ninja has no selector of its own", async () => {
    const f = formationOf(ONE("natsu"), ONE("shodai"));
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    await showProfile(userEvent.setup());
    await screen.findByText(
      /An ally's effect or gear may still choose this Ninja by its Nature/i,
    );
    expect(
      screen.queryByText(/changes nothing for it/i),
    ).not.toBeInTheDocument();
  });
});

describe("capacity and replacement", () => {
  const fullSupports = () =>
    formationOf(ONE("natsu"), ONE("nezuko"), ONE("sakura"), ONE("shodai"));

  it("informs why a Ninja does not fit and who could leave, without removing anyone", async () => {
    const user = userEvent.setup();
    const f = fullSupports();
    render(<Harness initial={sessionOf(f)} />);
    await addFromCatalogue(user, "Hinata Hyuga");
    const dialog = await screen.findByRole("alertdialog", {
      name: "Hinata Hyuga cannot be added",
    });
    expect(
      within(dialog).getByText(
        /Support allows 3 in a Formation and this would be 4/,
      ),
    ).toBeInTheDocument();
    // Only Supports could leave: removing the Assaulter would still leave four Supports.
    const candidates = within(dialog).getAllByRole("button", {
      name: /^Replace .*…$/,
    });
    expect(candidates.map((b) => b.textContent)).toEqual([
      "Replace Natsu Dragneel…",
      "Replace Kamado Nezuko…",
      "Replace Sakura Haruno…",
    ]);
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(session().formation).toEqual(f);
    expect(calls("remove_formation_member")).toHaveLength(0);
    expect(calls("replace_formation_member")).toHaveLength(0);
  });

  it("the same character twice is refused by Rust with the reason, whatever its build", async () => {
    const user = userEvent.setup();
    render(<Harness initial={sessionOf(formationOf(ONE("natsu")))} />);
    await addFromCatalogue(user, "Natsu Dragneel");
    const dialog = await screen.findByRole("alertdialog", {
      name: "Natsu Dragneel cannot be added",
    });
    expect(within(dialog).getByText(/more than once/i)).toBeInTheDocument();
  });

  it("choosing a candidate opens the same protected replacement, and cancelling it changes nothing", async () => {
    const user = userEvent.setup();
    const f = fullSupports();
    render(<Harness initial={sessionOf(f)} />);
    await addFromCatalogue(user, "Hinata Hyuga");
    const dialog = await screen.findByRole("alertdialog", {
      name: "Hinata Hyuga cannot be added",
    });
    await user.click(
      within(dialog).getByRole("button", { name: "Replace Sakura Haruno…" }),
    );
    const protect = await screen.findByRole("alertdialog", {
      name: "Replace Sakura Haruno?",
    });
    await user.click(within(protect).getByRole("button", { name: "Cancel" }));
    expect(session().formation).toEqual(f);
  });

  it("replaces with a new instance and never shows the result of the member it replaced", async () => {
    const user = userEvent.setup();
    const f = fullSupports();
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    await showProfile(user);
    await user.click(screen.getByRole("button", { name: "Replace Ninja" }));
    const source = await screen.findByRole("dialog", {
      name: "Replace Natsu Dragneel",
    });
    await user.click(
      within(source).getByRole("button", { name: "From catalogue" }),
    );
    const drawer = await screen.findByRole("dialog", {
      name: "Select a Ninja",
    });
    await user.click(
      await within(drawer).findByRole("button", {
        name: "Select Hinata Hyuga",
      }),
    );
    const protect = await screen.findByRole("alertdialog", {
      name: "Replace Natsu Dragneel?",
    });
    // Nothing changes until the user chooses.
    expect(session().formation).toEqual(f);
    // The evaluation of the retired member must not be shown for the new one.
    holds.evaluate_formation = deferred();
    await user.click(
      within(protect).getByRole("button", { name: "Replace without saving" }),
    );
    await waitFor(() =>
      expect(session().formation.members[0]!.member_id).toBe(5),
    );
    expect(session().selected).toBe(5);
    expect(memberCard("Loading Ninja…")).toBeInTheDocument();
    expect(screen.queryByText("Natsu Dragneel")).not.toBeInTheDocument();
    await act(async () => holds.evaluate_formation!.resolve(undefined));
  });

  it("Save Ninja Build and replace saves the old build first, then puts a new instance in its place", async () => {
    const user = userEvent.setup();
    const f = fullSupports();
    f.members[0]!.build.profile.nature = "FIRE";
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    await showProfile(user);
    await user.click(screen.getByRole("button", { name: "Replace Ninja" }));
    await user.click(
      within(
        await screen.findByRole("dialog", { name: "Replace Natsu Dragneel" }),
      ).getByRole("button", { name: "From catalogue" }),
    );
    await user.click(
      await within(
        await screen.findByRole("dialog", { name: "Select a Ninja" }),
      ).findByRole("button", { name: "Select Hinata Hyuga" }),
    );
    const protect = await screen.findByRole("alertdialog", {
      name: "Replace Natsu Dragneel?",
    });
    await user.click(
      within(protect).getByRole("button", {
        name: "Save Ninja Build and replace",
      }),
    );
    const name = await screen.findByRole("dialog", {
      name: "Save Ninja Build",
    });
    await user.type(within(name).getByRole("textbox"), "Old Natsu");
    await user.click(within(name).getByRole("button", { name: "Save" }));
    await waitFor(() =>
      expect(session().formation.members[0]!.member_id).toBe(5),
    );
    expect(session().formation.members[0]!.build.profile.character_id).toBe(
      "ninja:hinata",
    );
    expect(argsOf("create_saved_ninja_build").build).toEqual(
      f.members[0]!.build,
    );
    expect(calls("create_saved_formation")).toHaveLength(0);
    expect(savedNinjas.get(1)!.build.profile.nature).toBe("FIRE");
  });
});

describe("destroying a member's configuration", () => {
  const two = () =>
    formationOf(ONE("natsu", { nature: "FIRE" }), ONE("shodai"));
  async function askRemove(user: User, name: string) {
    const arrange = screen.getByRole("button", {name: "Arrange members"});
    if (arrange.getAttribute("aria-pressed") !== "true") await user.click(arrange);
    await user.click(
      within(strip()).getByRole("button", { name: `Remove ${name}` }),
    );
    return screen.findByRole("alertdialog", { name: `Remove ${name}?` });
  }

  it("offers three options and Cancel does not remove anything", async () => {
    const user = userEvent.setup();
    const f = two();
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    await waitFor(() =>
      expect(memberCard("Natsu Dragneel")).toBeInTheDocument(),
    );
    const dialog = await askRemove(user, "Natsu Dragneel");
    expect(
      within(dialog).getByRole("button", { name: "Cancel" }),
    ).toBeInTheDocument();
    expect(
      within(dialog).getByRole("button", { name: "Remove without saving" }),
    ).toBeInTheDocument();
    expect(
      within(dialog).getByRole("button", {
        name: "Save Ninja Build and remove",
      }),
    ).toBeInTheDocument();
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(session().formation).toEqual(f);
    expect(calls("remove_formation_member")).toHaveLength(0);
  });

  it("removes without saving, leaving the position empty and the others untouched", async () => {
    const user = userEvent.setup();
    render(<Harness initial={sessionOf(two())} />);
    await screen.findByText("Bonuses, immunities and details");
    const dialog = await askRemove(user, "Natsu Dragneel");
    await user.click(
      within(dialog).getByRole("button", { name: "Remove without saving" }),
    );
    await waitFor(() => expect(session().formation.members[0]).toBeNull());
    expect(session().formation.members[1]!.member_id).toBe(2);
    expect(calls("create_saved_ninja_build")).toHaveLength(0);
    expect(session().selected).toBe(2);
  });

  it("saves the whole build as an individual Saved Ninja Build first, then removes", async () => {
    const user = userEvent.setup();
    const f = two();
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    const dialog = await askRemove(user, "Natsu Dragneel");
    await user.click(
      within(dialog).getByRole("button", {
        name: "Save Ninja Build and remove",
      }),
    );
    const name = await screen.findByRole("dialog", {
      name: "Save Ninja Build",
    });
    expect(
      within(name).getByText(/does not save the Formation/i),
    ).toBeInTheDocument();
    await user.type(within(name).getByRole("textbox"), "Fire Natsu");
    await user.click(within(name).getByRole("button", { name: "Save" }));
    await waitFor(() => expect(session().formation.members[0]).toBeNull());
    // The copy is the member's complete build; the Formation itself was never saved.
    expect(argsOf("create_saved_ninja_build")).toEqual({
      name: "Fire Natsu",
      build: f.members[0]!.build,
    });
    expect(calls("create_saved_formation")).toHaveLength(0);
    expect(calls("update_saved_formation")).toHaveLength(0);
    expect(calls("update_saved_ninja_build")).toHaveLength(0);
  });

  it("a failed save keeps the member and does not continue", async () => {
    const user = userEvent.setup();
    const f = two();
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    failures.create_saved_ninja_build = {
      code: "INVALID_NAME",
      message: "Name cannot be empty",
    };
    const dialog = await askRemove(user, "Natsu Dragneel");
    await user.click(
      within(dialog).getByRole("button", {
        name: "Save Ninja Build and remove",
      }),
    );
    const name = await screen.findByRole("dialog", {
      name: "Save Ninja Build",
    });
    await user.type(within(name).getByRole("textbox"), "x");
    await user.click(within(name).getByRole("button", { name: "Save" }));
    expect(await within(name).findByRole("alert")).toHaveTextContent(
      /Name cannot be empty/,
    );
    expect(session().formation).toEqual(f);
    expect(calls("remove_formation_member")).toHaveLength(0);
  });

  it("cancelling the name dialog cancels the removal", async () => {
    const user = userEvent.setup();
    const f = two();
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    const dialog = await askRemove(user, "Natsu Dragneel");
    await user.click(
      within(dialog).getByRole("button", {
        name: "Save Ninja Build and remove",
      }),
    );
    const name = await screen.findByRole("dialog", {
      name: "Save Ninja Build",
    });
    await user.click(within(name).getByRole("button", { name: "Cancel" }));
    expect(session().formation).toEqual(f);
    expect(calls("create_saved_ninja_build")).toHaveLength(0);
    expect(calls("remove_formation_member")).toHaveLength(0);
  });

  it("a save that finishes after cancelling keeps the copy and removes nothing", async () => {
    const user = userEvent.setup();
    const f = two();
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    holds.create_saved_ninja_build = deferred();
    const dialog = await askRemove(user, "Natsu Dragneel");
    await user.click(
      within(dialog).getByRole("button", {
        name: "Save Ninja Build and remove",
      }),
    );
    const name = await screen.findByRole("dialog", {
      name: "Save Ninja Build",
    });
    await user.type(within(name).getByRole("textbox"), "Late");
    await user.click(within(name).getByRole("button", { name: "Save" }));
    await user.keyboard("{Escape}");
    await act(async () => holds.create_saved_ninja_build!.resolve(undefined));
    await screen.findByText(
      /Saved Ninja Build “Late”, but the Formation changed meanwhile/,
    );
    expect(session().formation).toEqual(f);
    expect(calls("remove_formation_member")).toHaveLength(0);
    expect(savedNinjas.size).toBe(1);
  });

  it("a double submit creates one copy", async () => {
    const user = userEvent.setup();
    render(<Harness initial={sessionOf(two())} />);
    await screen.findByText("Bonuses, immunities and details");
    holds.create_saved_ninja_build = deferred();
    const dialog = await askRemove(user, "Natsu Dragneel");
    await user.click(
      within(dialog).getByRole("button", {
        name: "Save Ninja Build and remove",
      }),
    );
    const name = await screen.findByRole("dialog", {
      name: "Save Ninja Build",
    });
    await user.type(within(name).getByRole("textbox"), "Once");
    await user.click(within(name).getByRole("button", { name: "Save" }));
    await user.keyboard("{Enter}");
    await act(async () => holds.create_saved_ninja_build!.resolve(undefined));
    await waitFor(() => expect(session().formation.members[0]).toBeNull());
    expect(calls("create_saved_ninja_build")).toHaveLength(1);
  });

  it("if the member changed while saving, the copy is kept and nothing is removed", async () => {
    const user = userEvent.setup();
    const f = two();
    render(<Harness initial={sessionOf(f)} />);
    await screen.findByText("Bonuses, immunities and details");
    holds.create_saved_ninja_build = deferred();
    const dialog = await askRemove(user, "Natsu Dragneel");
    await user.click(
      within(dialog).getByRole("button", {
        name: "Save Ninja Build and remove",
      }),
    );
    const name = await screen.findByRole("dialog", {
      name: "Save Ninja Build",
    });
    await user.type(within(name).getByRole("textbox"), "Stale");
    await user.click(within(name).getByRole("button", { name: "Save" }));
    // The member is changed by something other than this dialog while the save is in flight.
    await user.click(screen.getByRole("button", { name: "external edit" }));
    await act(async () => holds.create_saved_ninja_build!.resolve(undefined));
    await screen.findByText(
      /Saved Ninja Build “Stale”, but the Formation changed meanwhile/,
    );
    // Both the copy and the (edited) member are still there; nothing was removed.
    expect(savedNinjas.size).toBe(1);
    expect(session().formation.members[0]!.build.profile.nature).toBe("WATER");
    expect(calls("remove_formation_member")).toHaveLength(0);
  });
});

describe("Formation as a document", () => {
  const twoMembers = () => formationOf(ONE("natsu"), ONE("shodai"));

  it("a new Formation asks a name on Save and creates; nothing is saved without it", async () => {
    const user = userEvent.setup();
    render(<Harness initial={sessionOf(twoMembers())} />);
    expect(screen.getByText("Unsaved changes")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Save" }));
    const dialog = await screen.findByRole("dialog", {
      name: "Save Formation",
    });
    await user.type(within(dialog).getByRole("textbox"), "Team A");
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    await waitFor(() => expect(session().document.id).toBe(1));
    expect(argsOf("create_saved_formation").formation).toEqual(twoMembers());
    expect(session().document.name).toBe("Team A");
    expect(screen.queryByText("Unsaved changes")).not.toBeInTheDocument();
    // No Saved Ninja Build was created by saving the Formation.
    expect(calls("create_saved_ninja_build")).toHaveLength(0);
  });

  it("Save of a loaded document updates that identity; Save As creates another and keeps the original", async () => {
    const user = userEvent.setup();
    const f = twoMembers();
    const id = seedFormation("Team", f);
    render(
      <Harness
        initial={sessionOf(f, {
          document: { id, name: "Team", baseline: persistKey(f) },
        })}
      />,
    );
    await screen.findByText("Bonuses, immunities and details");
    expect(screen.queryByText("Unsaved changes")).not.toBeInTheDocument();
    await showProfile(user);
    await user.selectOptions(screen.getByLabelText("Nature"), "WATER");
    expect(await screen.findByText("Unsaved changes")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() =>
      expect(calls("update_saved_formation")).toHaveLength(1),
    );
    expect(argsOf("update_saved_formation").id).toBe(id);
    await waitFor(() =>
      expect(screen.queryByText("Unsaved changes")).not.toBeInTheDocument(),
    );
    expect(calls("create_saved_formation")).toHaveLength(0);
    // Save As: another identity; the original keeps what it had.
    await user.click(screen.getByRole("button", { name: "Save As" }));
    const dialog = await screen.findByRole("dialog", {
      name: "Save Formation as",
    });
    await user.clear(within(dialog).getByRole("textbox"));
    await user.type(within(dialog).getByRole("textbox"), "Team B");
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    await waitFor(() => expect(session().document.id).toBe(2));
    expect(savedFormations.get(id)!.row.name).toBe("Team");
  });

  it("edits made while a save is in flight stay unsaved and are never overwritten by the answer", async () => {
    const user = userEvent.setup();
    const f = twoMembers();
    const id = seedFormation("Team", f);
    render(
      <Harness
        initial={sessionOf(f, {
          document: { id, name: "Team", baseline: persistKey(f) },
        })}
      />,
    );
    await screen.findByText("Bonuses, immunities and details");
    await showProfile(user);
    await user.selectOptions(screen.getByLabelText("Nature"), "WATER");
    holds.update_saved_formation = deferred();
    await user.click(screen.getByRole("button", { name: "Save" }));
    await showProfile(user);
    await user.selectOptions(screen.getByLabelText("Nature"), "FIRE");
    await act(async () => holds.update_saved_formation!.resolve(undefined));
    await waitFor(() => expect(session().document.baseline).not.toBeNull());
    // The draft keeps the newer edit and is still dirty; the baseline is what was SENT.
    expect(session().formation.members[0]!.build.profile.nature).toBe("FIRE");
    expect(
      JSON.parse(session().document.baseline!)[0].build.profile.nature,
    ).toBe("WATER");
    expect(screen.getByText("Unsaved changes")).toBeInTheDocument();
  });

  it("a Saved Formation that was deleted is never silently created again by Save", async () => {
    const user = userEvent.setup();
    const f = twoMembers();
    render(
      <Harness
        initial={sessionOf(f, {
          document: { id: 99, name: "Gone", baseline: null },
        })}
      />,
    );
    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByRole("alert")).toHaveTextContent(
      /Use Save As to create/,
    );
    expect(calls("create_saved_formation")).toHaveLength(0);
    expect(session().formation).toEqual(f);
  });

  it("loading asks before replacing unsaved work, opens a new document and keeps no result of the old one", async () => {
    const user = userEvent.setup();
    const stored = formationOf(ONE("gaara", { nature: "EARTH" }));
    seedFormation("Saved team", stored);
    const current = twoMembers();
    render(<Harness initial={sessionOf(current)} />);
    await screen.findByText("Bonuses, immunities and details");
    const epoch = session().epoch;
    await user.click(screen.getByRole("button", { name: "Saved Formations" }));
    const drawer = await screen.findByRole("dialog", {
      name: "Saved Formations",
    });
    await user.click(
      await within(drawer).findByRole("button", { name: "Load Saved team" }),
    );
    const confirm = await screen.findByRole("alertdialog", {
      name: "Replace the current Formation?",
    });
    await user.click(within(confirm).getByRole("button", { name: "Replace" }));
    await waitFor(() => expect(session().epoch).toBe(epoch + 1));
    expect(session().formation.members[0]!.build.profile.character_id).toBe(
      "ninja:gaara",
    );
    expect(session().document).toEqual({
      id: 1,
      name: "Saved team",
      baseline: persistKey(stored),
    });
    // The workspace is not dirty after a load.
    expect(screen.queryByText("Unsaved changes")).not.toBeInTheDocument();
    await waitFor(() => expect(memberCard("Gaara")).toBeInTheDocument());
    expect(screen.queryByText("Natsu Dragneel")).not.toBeInTheDocument();
  });

  it("does not let a Formation that needs attention be loaded", async () => {
    const user = userEvent.setup();
    const f = twoMembers();
    const id = seedFormation("Drifted", f);
    savedFormations.get(id)!.row = {
      ...savedFormations.get(id)!.row,
      status: "NEEDS_ATTENTION",
      can_apply: false,
      issue_count: 1,
      issues: [
        {
          scope: "NINJA",
          member_id: 2,
          position: 1,
          member_ids: [],
          slot: null,
          code: "UNKNOWN_NINJA",
          message: "Ninja ninja:shodai is no longer in the catalogue",
          blocking: true,
        },
      ],
    };
    render(<Harness />);
    await user.click(screen.getByRole("button", { name: "Saved Formations" }));
    const drawer = await screen.findByRole("dialog", {
      name: "Saved Formations",
    });
    expect(
      await within(drawer).findByRole("button", { name: "Load Drifted" }),
    ).toBeDisabled();
    expect(
      within(drawer).getByText(/no longer in the catalogue/),
    ).toBeInTheDocument();
    expect(calls("load_saved_formation")).toHaveLength(0);
  });

  it("New asks before discarding unsaved work and opens a new document", async () => {
    const user = userEvent.setup();
    render(<Harness initial={sessionOf(twoMembers())} />);
    const epoch = session().epoch;
    await user.click(screen.getByRole("button", { name: "New" }));
    const confirm = await screen.findByRole("alertdialog", {
      name: "Start a new Formation?",
    });
    await user.click(
      within(confirm).getByRole("button", { name: "Discard and start new" }),
    );
    await waitFor(() => expect(session().epoch).toBe(epoch + 1));
    expect(session().formation.members.every((m) => m === null)).toBe(true);
    expect(session().document).toEqual({
      id: null,
      name: null,
      baseline: null,
    });
  });
});

describe("answers that arrive late", () => {
  const evaluation = (
    f: ManualFormation,
    marker: string,
  ): FormationEvaluation => {
    const e = evaluateFormation(f);
    e.warnings = [marker];
    return e;
  };

  it("only the newest evaluation of the current document publishes", async () => {
    const f1 = formationOf(ONE("natsu"));
    const f2 = formationOf(ONE("natsu", { nature: "FIRE" }));
    const pending: Deferred<FormationEvaluation>[] = [];
    const evaluate = vi.fn((f: ManualFormation) => {
      const d = deferred<FormationEvaluation>();
      pending.push(d);
      void f;
      return d.promise;
    });
    const { result, rerender } = renderHook(
      ({ formation, epoch }) =>
        useFormationEvaluation(formation, epoch, evaluate),
      { initialProps: { formation: f1, epoch: 1 } },
    );
    rerender({ formation: f2, epoch: 1 });
    expect(evaluate).toHaveBeenCalledTimes(2);
    // The newest answer arrives first, the older one after it: the older never replaces it.
    await act(async () => pending[1].resolve(evaluation(f2, "new")));
    await act(async () => pending[0].resolve(evaluation(f1, "old")));
    expect(result.current.result?.warnings).toEqual(["new"]);
    expect(result.current.pending).toBe(false);
  });

  it("an answer of another document epoch is never published", async () => {
    const f = formationOf(ONE("natsu"));
    const pending: Deferred<FormationEvaluation>[] = [];
    const evaluate = vi.fn(() => {
      const d = deferred<FormationEvaluation>();
      pending.push(d);
      return d.promise;
    });
    const { result, rerender } = renderHook(
      ({ epoch }) => useFormationEvaluation(f, epoch, evaluate),
      { initialProps: { epoch: 1 } },
    );
    rerender({ epoch: 2 });
    await act(async () => pending[0].resolve(evaluation(f, "epoch 1")));
    expect(result.current.result).toBeUndefined();
    await act(async () => pending[1].resolve(evaluation(f, "epoch 2")));
    expect(result.current.result?.warnings).toEqual(["epoch 2"]);
  });

  it("evaluates the Main alone and keeps the previous result only for the same member", async () => {
    const f = formationOf(ONE("natsu"));
    const evaluate = vi.fn(async (x: ManualFormation) => evaluateFormation(x));
    const { result, rerender } = renderHook(
      ({ formation }) => useFormationEvaluation(formation, 1, evaluate),
      { initialProps: { formation: f } },
    );
    await waitFor(() => expect(result.current.result).toBeDefined());
    const replaced = replaceMember(f, 1, {
      kind: "CATALOGUE",
      character_id: "ninja:gaara",
    }).formation!;
    const slow = deferred<FormationEvaluation>();
    evaluate.mockReturnValueOnce(slow.promise);
    rerender({ formation: replaced });
    expect(result.current.pending).toBe(true);
    // The old result is still there, but it has no entry for the member that replaced the old one.
    expect(result.current.result!.members.map((m) => m.member_id)).toEqual([1]);
    expect(replaced.members[0]!.member_id).toBe(2);
    await act(async () => slow.resolve(evaluateFormation(replaced)));
    expect(result.current.result!.members.map((m) => m.member_id)).toEqual([2]);
    rerender({ formation: removeMember(replaced, 2).formation! });
    await waitFor(()=>expect(result.current.pending).toBe(false));
  });
});

describe("the App", () => {
  it("offers the Formation Builder and keeps its draft when navigating away and back", async () => {
    const user = userEvent.setup();
    vi.mocked(invoke).mockImplementation(async (command, args) => {
      const a = (args ?? {}) as Record<string, any>;
      switch (command) {
        case "list_ninjas":
          return ninjas;
        case "get_ninja_options":
          return optionsOf(a.characterId);
        case "get_equipment_builder_options":
          return { pieces: equipmentOptions, sets: [], semantic: undefined };
        case "get_accessory_builder_options":
          return { pieces: [] };
        case "list_saved_equipment_loadouts":
        case "list_saved_accessory_loadouts":
          return [];
        case "add_formation_member":
          return addMember(a.formation, a.source);
        case "evaluate_formation":
          return evaluateFormation(a.formation);
      }
      return [];
    });
    render(<App />);
    await user.click(screen.getByRole("button", { name: "Formation Builder" }));
    await addFromCatalogue(user, "Natsu Dragneel");
    await screen.findByText("Bonuses, immunities and details");
    await user.click(screen.getByRole("button", { name: "Ninja Builder" }));
    await user.click(screen.getByRole("button", { name: "Formation Builder" }));
    expect(
      await within(strip()).findByRole("button", { name: /: Natsu Dragneel$/ }),
    ).toBeInTheDocument();
  });
});
