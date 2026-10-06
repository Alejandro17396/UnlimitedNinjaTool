/** Game Data Manager, second milestone: Drafts (New, Edit, Duplicate, Import JSON), the form as a
 * partial editor of the JSON, Validation, Preview, stale revisions and discarding. Data editing is
 * enabled here (the Drafts need it since the third milestone); these tests also check that only
 * reading commands are sent: nothing writes until Apply is confirmed (see GameDataWrites.test). */
import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import { beforeEach, expect, it, vi } from "vitest";
import App from "./App";
import type { Detail } from "./api";
import { DATA_EDITING_KEY } from "./dataEditing";
import { GameDataManager } from "./GameDataManager";
import type {
  Draft,
  DraftEvaluation,
  DraftVocabulary,
  Finding,
} from "./gameDataApi";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));
const mockInvoke = vi.mocked(invoke);

/** Every command the Game Data Manager may send: all of them read. */
const readingCommands = new Set([
  "audit_catalogue",
  "list_ninjas",
  "list_equipment_sets",
  "list_accessory_sets",
  "get_ninja",
  "get_equipment_set",
  "get_accessory_set",
  "new_game_data_draft",
  "edit_game_data_draft",
  "duplicate_game_data_draft",
  "import_game_data_draft",
  "rebase_game_data_draft",
  "evaluate_game_data_draft",
  "get_game_data_vocabulary",
  "list_game_data_entries",
  "get_catalogue_revision",
]);

const staticEffect = {
  id: "effect:natsu:core",
  trigger: "ALWAYS",
  resolution_timing: "IMMEDIATE",
  lifetime: { type: "WHILE_SOURCE_ACTIVE" },
  target: { side: "SELF", selection: "ALL" },
  conditions: [],
  actions: [
    {
      type: "MODIFY_STAT",
      stat_id: "stat:attack",
      operation: "ADD_PERCENT_POINTS",
      value: 20,
      stacking_rule: "ADDITIVE",
    },
  ],
  calculation_support: "FULL",
  source_text: "Attack +20%",
};
const skillEffect = {
  id: "effect:natsu:roar",
  trigger: "ON_SKILL",
  resolution_timing: "IMMEDIATE",
  lifetime: { type: "INSTANT" },
  target: { side: "ENEMY", selection: "ALL" },
  conditions: [],
  actions: [{ type: "DEAL_DAMAGE", basis: "PRIMARY_ATTACK", coefficient: 390 }],
  calculation_support: "PARTIAL",
  documented_mechanics_json: '{"mechanics": [{"raw": "x"}]}',
};
const natsu = {
  schema_version: "0.3",
  kind: "ninja_definition",
  id: "ninja:natsu_dragneel",
  name: "Natsu Dragneel",
  role: "ASSAULTER",
  combat_type: "NINJUTSU",
  franchise: "FAIRY_TAIL",
  catalogue_identity: { namespace: "discord", key: "1" },
  talent: { name: "Dragon Slayer", effects: [staticEffect, skillEffect] },
  talent_awakenings: [
    {
      stage: "AW1",
      operations: [
        { type: "PATCH_SKILL", skill_id: "skill:natsu_roar", patch: { x: 1 } },
      ],
    },
  ],
  skills: [{ id: "skill:natsu_roar", name: "Roar", effects: [] }],
};
const izanami = {
  schema_version: "0.4",
  kind: "equipment_set_definition",
  id: "equipment_set:izanami",
  name: "Izanami",
  progression_stage_of_source: "BASE",
  official_name: "Izanami Set",
  pieces: [
    {
      id: "equipment_piece:izanami_kunai",
      slot: "WEAPON",
      weapon_kind: "KUNAI",
      stats: [{ stat_id: "stat:physical_attack", value: 100 }],
    },
  ],
  set_bonuses: [{ required_pieces: 2, stage: "BASE", effects: [] }],
  variants: [
    {
      stage: "R1",
      piece_stats: [
        {
          piece_id: "equipment_piece:izanami_kunai",
          stats: [{ stat_id: "stat:physical_attack", value: 150 }],
        },
      ],
      set_bonuses: [],
    },
  ],
};
const stored: Record<string, object> = {
  [natsu.id]: natsu,
  [izanami.id]: izanami,
};
const text = (doc: object) => `${JSON.stringify(doc, null, 2)}\n`;
const aiNinja = {
  ...natsu,
  id: "ninja:custom:ai_ninja",
  name: "AI Ninja",
};

const vocabulary: DraftVocabulary = {
  stats: [
    { id: "stat:attack", label: "Attack" },
    { id: "stat:physical_attack", label: "Physical Attack" },
    { id: "stat:hp", label: "HP" },
  ],
  statuses: [],
  immunity_mechanics: [{ id: "mechanic:seal", label: "Seal" }],
  operations: [
    "ADD_FLAT",
    "ADD_PERCENT_POINTS",
    "REDUCE_PERCENT_POINTS",
    "MULTIPLY_CURRENT",
  ],
  stacking_rules: ["ADDITIVE", "MULTIPLY_CURRENT"],
  cap_policies: ["NORMAL_CAP", "CAN_EXCEED_CAP"],
  calculation_supports: ["FULL", "PARTIAL", "NONE"],
  triggers: ["ALWAYS", "ON_SKILL"],
  resolution_timings: ["IMMEDIATE"],
  sides: ["SELF", "ALLY", "ENEMY"],
  selections: ["ALL", "RANDOM", "HIGHEST", "LOWEST"],
  roles: ["VANGUARD", "ASSAULTER", "SUPPORT"],
  combat_types: ["TAIJUTSU", "NINJUTSU", "GENJUTSU"],
  genders: ["MALE", "FEMALE"],
  natures: ["NONE", "FIRE"],
  equipment_slots: ["WEAPON", "ARMOR", "HEADBAND", "CLOAK", "BOOTS", "BELT"],
  weapon_kinds: ["KUNAI", "SHURIKEN", "SCROLL"],
  accessory_slots: ["HEADBAND", "NECKLACE"],
  attribute_families: ["FORCE", "CHAKRA", "AGILITY", "POWER"],
  accessory_pairs: [["FORCE", ["HEADBAND", "NECKLACE"]]],
  character_groups: ["group:ninja:naruto"],
};

const detail = (id: string, name: string): Detail => ({
  id,
  name,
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
});
const issue = (over: Partial<Finding>): Finding => ({
  severity: "WARNING",
  code: "NINJA_PORTRAIT_MISSING",
  scope: "NINJA",
  entity_id: null,
  entity_name: null,
  content_id: null,
  path: null,
  message: "The Ninja has no PORTRAIT",
  ...over,
});

let revision = 3;
const evaluated: Draft[] = [];
/** The backend's evaluation, simplified: the change against the stored definition by field. */
function evaluate(draft: Draft): DraftEvaluation {
  evaluated.push(draft);
  const doc = JSON.parse(draft.document) as Record<string, unknown>;
  const before =
    draft.mode === "EDIT"
      ? (stored[draft.target_id!] as Record<string, unknown>)
      : null;
  const entries = before
    ? [...new Set([...Object.keys(before), ...Object.keys(doc)])]
        .filter((k) => JSON.stringify(before[k]) !== JSON.stringify(doc[k]))
        .map((k) => ({
          path: `/${k}`,
          change: "CHANGED" as const,
          before: before[k],
          after: doc[k],
        }))
    : [];
  const issues: Finding[] =
    doc.name === "BROKEN"
      ? [
          issue({
            severity: "ERROR",
            code: "CONTENT_SCHEMA",
            path: "/role",
            message: '"HEALER" is not one of the roles',
          }),
          issue({}),
        ]
      : draft.mode === "EDIT"
        ? []
        : [issue({})];
  const errors = issues.filter((i) => i.severity === "ERROR").length;
  const warnings = issues.filter((i) => i.severity === "WARNING").length;
  const stale = draft.base_revision !== revision;
  const noChanges = draft.mode === "EDIT" && entries.length === 0;
  return {
    status: errors
      ? "INVALID"
      : stale
        ? "STALE_REVISION"
        : noChanges
          ? "NO_CHANGES"
          : warnings
            ? "HAS_WARNINGS"
            : "READY",
    base_revision: draft.base_revision,
    current_revision: revision,
    stale,
    catalogue_identity: `test@1+r${revision}`,
    content_id: String(doc.id),
    name: String(doc.name),
    summary: { errors, warnings, info: 0 },
    issues,
    change: {
      mode: draft.mode,
      target_id: draft.target_id,
      no_changes: noChanges,
      identical_text: false,
      canonical: true,
      entries,
      before: before,
      after: doc,
      stored_document: draft.document,
    },
    preview: errors ? null : detail(String(doc.id), String(doc.name)),
    media:
      draft.mode === "EDIT"
        ? [
            {
              entity_id: String(doc.id),
              role: "PORTRAIT",
              asset_id: "asset:p",
              relative_path: "images/p.png",
              media_type: "image/png",
              state: "PRESENT",
            },
          ]
        : [
            {
              entity_id: String(doc.id),
              role: "PORTRAIT",
              asset_id: null,
              relative_path: null,
              media_type: null,
              state: "NOT_LINKED",
            },
          ],
    impact: {
      ids: draft.mode === "EDIT" ? [String(doc.id)] : [],
      user_data_checked: true,
      user_data_message: null,
      collections:
        draft.mode === "EDIT"
          ? [
              { id: "1", name: "Team" },
              { id: "2", name: "Fire" },
            ]
          : [],
      saved_ninja_builds:
        draft.mode === "EDIT" ? [{ id: "4", name: "Natsu build" }] : [],
      saved_equipment_loadouts: [],
      saved_accessory_loadouts: [],
      formations: [],
      definitions: [],
    },
  };
}
const makeDraft = (over: Partial<Draft>): Draft => ({
  kind: "ninja_definition",
  mode: "CREATE",
  target_id: null,
  base_revision: revision,
  document: text(aiNinja),
  origin: "MANUAL",
  origin_label: null,
  import_issues: [],
  ...over,
});

const entry = (id: string, name: string, kind: Draft["kind"]) => ({
  id,
  kind,
  name,
  origin: "PACKAGE",
  locally_modified: false,
  media_modified: false,
  archived: false,
  archived_at: null,
  modified_at: null,
  restorable: false,
  deletable: false,
  portrait_id: null,
});
beforeEach(() => {
  revision = 3;
  evaluated.length = 0;
  window.localStorage.setItem(
    DATA_EDITING_KEY,
    JSON.stringify({ enabled: true, acknowledged: true }),
  );
  mockInvoke.mockReset();
  mockInvoke.mockImplementation(async (command, raw) => {
    const args = (raw ?? {}) as Record<string, unknown>;
    switch (command) {
      case "audit_catalogue":
        return {
          catalogue: {
            pack_id: "test",
            pack_version: "1",
            revision,
            identity: `test@1+r${revision}`,
            valid: true,
            ninjas: 2,
            equipment_sets: 1,
            accessory_sets: 0,
            assets: 0,
            asset_links: 0,
          },
          summary: { errors: 0, warnings: 0, info: 0 },
          findings: [],
        };
      case "list_ninjas":
        return [
          { id: natsu.id, name: natsu.name },
          { id: "ninja:kamado_nezuko", name: "Kamado Nezuko" },
        ];
      case "list_equipment_sets":
        return [{ id: izanami.id, name: izanami.name }];
      case "list_accessory_sets":
        return [];
      case "list_game_data_entries":
        return args.kind === "ninja_definition"
          ? [
              entry(natsu.id, natsu.name, "ninja_definition"),
              entry("ninja:kamado_nezuko", "Kamado Nezuko", "ninja_definition"),
            ]
          : args.kind === "equipment_set_definition"
            ? [entry(izanami.id, izanami.name, "equipment_set_definition")]
            : [];
      case "get_catalogue_revision":
        return { revision, identity: `test@1+r${revision}` };
      case "get_ninja":
      case "get_equipment_set":
        return detail(
          String(args.id),
          args.id === natsu.id ? natsu.name : izanami.name,
        );
      case "get_game_data_vocabulary":
        return vocabulary;
      case "edit_game_data_draft": {
        const doc = stored[String(args.id)] as { kind: Draft["kind"] };
        return makeDraft({
          kind: doc.kind,
          mode: "EDIT",
          target_id: String(args.id),
          document: text(doc),
        });
      }
      case "duplicate_game_data_draft": {
        const doc = stored[String(args.id)] as {
          kind: Draft["kind"];
          name: string;
        };
        return makeDraft({
          kind: doc.kind,
          mode: "DUPLICATE",
          target_id: String(args.id),
          document: text({
            ...doc,
            id: `${String(args.id)}_copy`,
            name: `${doc.name} (Copy)`,
          }),
        });
      }
      case "new_game_data_draft":
        return makeDraft({
          kind: args.kind as Draft["kind"],
          document: text({
            schema_version: "0.4",
            kind: args.kind,
            id: "equipment_set:custom:new_set",
            name: "New Equipment Set",
            progression_stage_of_source: "BASE",
            pieces: [],
            set_bonuses: [],
          }),
        });
      case "import_game_data_draft": {
        try {
          const doc = JSON.parse(String(args.text)) as { kind: Draft["kind"] };
          return {
            draft: makeDraft({
              kind: doc.kind,
              document: String(args.text),
              origin: "IMPORT_JSON",
              origin_label: (args.label as string | null) ?? null,
            }),
            issues: [],
          };
        } catch {
          return {
            draft: null,
            issues: [
              issue({
                severity: "ERROR",
                code: "IMPORT_JSON_INVALID",
                scope: "CATALOGUE",
                message: "The text is not valid JSON: EOF while parsing",
              }),
            ],
          };
        }
      }
      case "rebase_game_data_draft":
        return { ...(args.draft as Draft), base_revision: revision };
      case "evaluate_game_data_draft":
        return evaluate(args.draft as Draft);
    }
    throw new Error(`unexpected ${String(command)}`);
  });
});

const commandsSent = () => new Set(mockInvoke.mock.calls.map(([c]) => c));
const onlyReads = () =>
  [...commandsSent()].forEach((c) => expect(readingCommands).toContain(c));
const openTab = async (
  name: string,
  onOpenInLibrary: (category: string, id: string) => void = () => {},
) => {
  const user = userEvent.setup();
  render(<GameDataManager onOpenInLibrary={onOpenInLibrary} />);
  await user.click(
    within(screen.getByRole("tablist", { name: "Game data" })).getByRole(
      "tab",
      { name },
    ),
  );
  return user;
};
const status = () => screen.getByTestId("draft-status");
const jsonOf = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.click(screen.getByRole("tab", { name: "JSON" }));
  const value = (
    screen.getByLabelText("Draft document (JSON)") as HTMLTextAreaElement
  ).value;
  return JSON.parse(value) as Record<string, any>;
};

it("lists each kind of definition, searches it and views an entry in the Library", async () => {
  const open = vi.fn();
  const user = await openTab("Ninjas", open);
  const list = await screen.findByRole("list", { name: "Ninjas" });
  expect(within(list).getAllByRole("button")).toHaveLength(2);
  await user.type(screen.getByLabelText("Search by name or ID"), "nezu");
  expect(within(list).getAllByRole("button")).toHaveLength(1);
  await user.clear(screen.getByLabelText("Search by name or ID"));
  await user.click(within(list).getByText("Natsu Dragneel"));
  // View is the entry's read-only detail in its Library list (the Audit's navigation).
  await user.click(screen.getByRole("button", { name: "View" }));
  expect(open).toHaveBeenCalledWith("Ninjas", "ninja:natsu_dragneel");
  await user.click(
    within(screen.getByRole("tablist", { name: "Game data" })).getByRole(
      "tab",
      { name: "Equipment" },
    ),
  );
  expect(await screen.findByText("Izanami")).toBeVisible();
  onlyReads();
});

it("AI flow: imports pasted JSON, edits it in the form, keeps every field, validates, previews and discards", async () => {
  const user = await openTab("Ninjas");
  await user.click(screen.getByRole("button", { name: "Import JSON" }));
  const pasted = text(aiNinja);
  fireEvent.change(screen.getByLabelText("JSON to import"), {
    target: { value: pasted },
  });
  await user.click(
    screen.getByRole("button", { name: "Create Draft from JSON" }),
  );
  // The Draft opens, made on the current revision, and is validated.
  expect(await screen.findByText("Draft · New · Ninja")).toBeVisible();
  expect(screen.getByText("Imported from pasted JSON")).toBeVisible();
  await waitFor(() => expect(status()).toHaveTextContent("Has warnings"));
  expect(mockInvoke).toHaveBeenCalledWith("import_game_data_draft", {
    text: pasted,
    label: null,
    asEdit: false,
  });
  // The form shows the document.
  const name = screen.getByLabelText("Name") as HTMLInputElement;
  expect(name.value).toBe("AI Ninja");
  expect((screen.getByLabelText("Role") as HTMLSelectElement).value).toBe(
    "ASSAULTER",
  );
  // Change a value from the form: the name and the static effect's value.
  await user.clear(name);
  await user.type(name, "AI Ninja Prime");
  const simple = screen.getAllByTestId("simple-effect")[0];
  const value = within(simple).getByLabelText("Value");
  await user.clear(value);
  await user.type(value, "35");
  expect(status()).toHaveTextContent("Not validated");
  // The JSON follows, and nothing else changed: unknown fields, the advanced effect, awakenings.
  const json = await jsonOf(user);
  expect(json.name).toBe("AI Ninja Prime");
  expect(json.talent.effects[0].actions[0].value).toBe(35);
  expect(json.talent.effects[0].source_text).toBe("Attack +20%");
  expect(json.talent.effects[1]).toEqual(skillEffect);
  expect(json.catalogue_identity).toEqual(natsu.catalogue_identity);
  expect(json.franchise).toBe("FAIRY_TAIL");
  expect(json.talent_awakenings).toEqual(natsu.talent_awakenings);
  expect(Object.keys(json)).toEqual(Object.keys(aiNinja));
  // Validate, then Preview: the Draft, not anything stored.
  await user.click(screen.getByRole("button", { name: "Validate" }));
  await waitFor(() => expect(status()).toHaveTextContent("Has warnings"));
  expect(JSON.parse(evaluated.at(-1)!.document).name).toBe("AI Ninja Prime");
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  expect(
    screen.getByText("New definition ninja:custom:ai_ninja."),
  ).toBeVisible();
  const visual = screen.getByRole("region", { name: "Preview" });
  expect(
    within(visual).getByRole("heading", { name: "AI Ninja Prime" }),
  ).toBeVisible();
  expect(screen.getByText("Draft preview — not applied")).toBeVisible();
  expect(screen.getByText("Pending (no image yet)")).toBeVisible();
  expect(
    screen.getByText("A new definition: nothing refers to it yet."),
  ).toBeVisible();
  // Close: the changes are confirmed before they are discarded.
  await user.click(screen.getByRole("button", { name: "Close Draft" }));
  const dialog = screen.getByRole("alertdialog", {
    name: "Discard this Draft?",
  });
  await user.click(
    within(dialog).getByRole("button", { name: "Keep editing" }),
  );
  expect(screen.getByText("Draft · New · Ninja")).toBeVisible();
  await user.click(screen.getByRole("button", { name: "Close Draft" }));
  await user.click(screen.getByRole("button", { name: "Discard changes" }));
  expect(await screen.findByRole("list", { name: "Ninjas" })).toBeVisible();
  expect(screen.queryByText("Draft · New · Ninja")).toBeNull();
  onlyReads();
});

it("imports a chosen .json file and refuses text that is not JSON", async () => {
  const user = await openTab("Ninjas");
  await user.click(screen.getByRole("button", { name: "Import JSON" }));
  fireEvent.change(screen.getByLabelText("JSON to import"), {
    target: { value: "{oops" },
  });
  await user.click(
    screen.getByRole("button", { name: "Create Draft from JSON" }),
  );
  const alert = await screen.findByRole("alert");
  expect(alert).toHaveTextContent("IMPORT_JSON_INVALID");
  expect(alert).toHaveTextContent("not valid JSON");
  expect(screen.queryByTestId("draft-status")).toBeNull();
  const file = new File([text(aiNinja)], "ai-ninja.json", {
    type: "application/json",
  });
  await user.upload(screen.getByLabelText("JSON file"), file);
  expect(await screen.findByText("Loaded ai-ninja.json")).toBeVisible();
  await user.click(
    screen.getByRole("button", { name: "Create Draft from JSON" }),
  );
  expect(await screen.findByText("Imported from ai-ninja.json")).toBeVisible();
  expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe(
    "AI Ninja",
  );
});

it("keeps the last valid Draft while the JSON is temporarily broken", async () => {
  const user = await openTab("Ninjas");
  await user.click(await screen.findByText("Natsu Dragneel"));
  await user.click(screen.getByRole("button", { name: "Edit Draft" }));
  await screen.findByText("Draft · Edit · Ninja");
  await user.click(screen.getByRole("tab", { name: "JSON" }));
  const area = screen.getByLabelText("Draft document (JSON)");
  fireEvent.change(area, { target: { value: '{"name": "Half' } });
  expect(screen.getByTestId("json-error")).toHaveTextContent(
    "The Draft keeps its last valid version",
  );
  expect(screen.getByRole("button", { name: "Format JSON" })).toBeDisabled();
  // The Draft is still the last valid document.
  await user.click(screen.getByRole("tab", { name: "Form" }));
  expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe(
    "Natsu Dragneel",
  );
  // The broken text is still there to be fixed.
  await user.click(screen.getByRole("tab", { name: "JSON" }));
  expect(
    (screen.getByLabelText("Draft document (JSON)") as HTMLTextAreaElement)
      .value,
  ).toBe('{"name": "Half');
  fireEvent.change(screen.getByLabelText("Draft document (JSON)"), {
    target: { value: JSON.stringify({ ...natsu, name: "Natsu Fixed" }) },
  });
  expect(screen.queryByTestId("json-error")).toBeNull();
  await user.click(screen.getByRole("button", { name: "Format JSON" }));
  expect(
    (screen.getByLabelText("Draft document (JSON)") as HTMLTextAreaElement)
      .value,
  ).toBe(text({ ...natsu, name: "Natsu Fixed" }));
  await user.click(screen.getByRole("tab", { name: "Form" }));
  expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe(
    "Natsu Fixed",
  );
});

it("an unchanged Edit is No changes; a change shows its diff, impact and media", async () => {
  const user = await openTab("Ninjas");
  await user.click(await screen.findByText("Natsu Dragneel"));
  await user.click(screen.getByRole("button", { name: "Edit Draft" }));
  await waitFor(() => expect(status()).toHaveTextContent("No changes"));
  expect(screen.getByText("Made on revision 3")).toBeVisible();
  expect(screen.getByText("Edits ninja:natsu_dragneel")).toBeVisible();
  // The ID of an existing definition is not editable.
  expect(screen.getByLabelText("ID")).toHaveAttribute("readonly");
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  expect(screen.getByTestId("no-changes")).toBeVisible();
  expect(screen.getByTestId("impact-line")).toHaveTextContent(
    "Referenced by: 2 Collections · 1 Saved Ninja Builds · 0 Saved Equipment Loadouts · 0 Saved Accessory Loadouts · 0 Formations · 0 other definitions",
  );
  expect(screen.getByText("Present")).toBeVisible();
  // Closing an unchanged Draft needs no confirmation... after a change it does.
  await user.click(screen.getByRole("tab", { name: "Form" }));
  await user.type(screen.getByLabelText("Rating"), "UR");
  expect(status()).toHaveTextContent("Not validated");
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  await waitFor(() => expect(status()).toHaveTextContent("Ready"));
  const diff = screen.getByRole("table", { name: "Change" });
  expect(within(diff).getByText("/rating")).toBeVisible();
  expect(within(diff).getByText("(absent)")).toBeVisible();
  expect(within(diff).getByText("UR")).toBeVisible();
  // The validation panel shows the counts.
  expect(screen.getByRole("tab", { name: "Validation (0/0)" })).toBeVisible();
});

it("New and Duplicate open Drafts of the chosen kind; a clean Draft closes at once", async () => {
  const user = await openTab("Equipment");
  await user.click(await screen.findByRole("button", { name: "New Draft" }));
  expect(await screen.findByText("Draft · New · Equipment set")).toBeVisible();
  expect(mockInvoke).toHaveBeenCalledWith("new_game_data_draft", {
    kind: "equipment_set_definition",
  });
  await user.click(screen.getByRole("button", { name: "Close Draft" }));
  expect(screen.queryByRole("alertdialog")).toBeNull();
  await user.click(await screen.findByText("Izanami"));
  await user.click(screen.getByRole("button", { name: "Duplicate Draft" }));
  expect(
    await screen.findByText("Draft · Duplicate · Equipment set"),
  ).toBeVisible();
  expect(screen.getByText("Copied from equipment_set:izanami")).toBeVisible();
  // A Duplicate has new identities: its ID is editable until applied.
  expect(screen.getAllByLabelText("ID")[0]).not.toHaveAttribute("readonly");
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  expect(
    await screen.findByText(
      "New definition equipment_set:izanami_copy, based on equipment_set:izanami.",
    ),
  ).toBeVisible();
});

it("the set form edits stats per stage and keeps existing identities read-only", async () => {
  const user = await openTab("Equipment");
  await user.click(await screen.findByText("Izanami"));
  await user.click(screen.getByRole("button", { name: "Edit Draft" }));
  await screen.findByText("Draft · Edit · Equipment set");
  const piece = screen.getAllByTestId("draft-piece")[0];
  expect(within(piece).getByLabelText("ID")).toHaveAttribute("readonly");
  expect(within(piece).getByLabelText("Slot")).toBeDisabled();
  expect(within(piece).getByLabelText("Weapon kind")).toHaveValue("KUNAI");
  // The R1 stage shows the R1 stats, and a change goes to the R1 variant.
  await user.selectOptions(screen.getByLabelText("Stage"), "0");
  const stats = within(screen.getAllByTestId("draft-piece")[0]);
  const value = stats.getByLabelText("Value");
  expect(value).toHaveValue("150");
  await user.clear(value);
  await user.type(value, "175");
  const json = await jsonOf(user);
  expect(json.variants[0].piece_stats[0].stats[0].value).toBe(175);
  expect(json.pieces[0].stats[0].value).toBe(100);
  expect(json.official_name).toBe("Izanami Set");
});

it("shows validation errors and warnings and an invalid Draft has no visual preview", async () => {
  const user = await openTab("Ninjas");
  await user.click(screen.getByRole("button", { name: "Import JSON" }));
  fireEvent.change(screen.getByLabelText("JSON to import"), {
    target: { value: text({ ...aiNinja, name: "BROKEN" }) },
  });
  await user.click(
    screen.getByRole("button", { name: "Create Draft from JSON" }),
  );
  await waitFor(() => expect(status()).toHaveTextContent("Invalid"));
  await user.click(screen.getByRole("tab", { name: "Validation (1/1)" }));
  const issues = screen.getByRole("list", { name: "Validation" });
  expect(within(issues).getByText("CONTENT_SCHEMA")).toBeVisible();
  expect(within(issues).getByText(/\/role/)).toBeVisible();
  expect(within(issues).getByText("NINJA_PORTRAIT_MISSING")).toBeVisible();
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  expect(
    screen.getByText(
      "No visual preview: the Draft does not validate. Fix its errors first.",
    ),
  ).toBeVisible();
});

it("a Draft made on an older revision is stale until validated on the current one", async () => {
  const user = await openTab("Ninjas");
  await user.click(await screen.findByText("Natsu Dragneel"));
  await user.click(screen.getByRole("button", { name: "Edit Draft" }));
  await waitFor(() => expect(status()).toHaveTextContent("No changes"));
  revision = 4;
  await user.click(screen.getByRole("button", { name: "Validate" }));
  await waitFor(() => expect(status()).toHaveTextContent("Stale revision"));
  expect(screen.getByTestId("draft-stale")).toHaveTextContent(
    "made on revision 3, but the catalogue is now at revision 4",
  );
  await user.click(
    screen.getByRole("button", { name: "Validate on the current revision" }),
  );
  await waitFor(() => expect(status()).toHaveTextContent("No changes"));
  expect(screen.getByText("Made on revision 4")).toBeVisible();
  expect(screen.queryByTestId("draft-stale")).toBeNull();
  expect(mockInvoke).toHaveBeenCalledWith(
    "rebase_game_data_draft",
    expect.objectContaining({
      draft: expect.objectContaining({ base_revision: 3 }),
    }),
  );
});

it("edits static effects visually and keeps advanced effects read-only", async () => {
  const user = await openTab("Ninjas");
  await user.click(await screen.findByText("Natsu Dragneel"));
  await user.click(screen.getByRole("button", { name: "Edit Draft" }));
  await screen.findByText("Draft · Edit · Ninja");
  const talent = screen.getByRole("region", { name: "Talent · Dragon Slayer" });
  expect(within(talent).getAllByTestId("simple-effect")).toHaveLength(1);
  const advanced = within(talent).getByTestId("advanced-effect");
  expect(advanced).toHaveTextContent(
    /Advanced effect \(.*trigger ON_SKILL.*\)/,
  );
  expect(within(advanced).queryByRole("textbox")).toBeNull();
  // MODIFY_STAT: stat, operation; switch an action to ADD_IMMUNITY; add a static effect.
  const simple = within(talent).getByTestId("simple-effect");
  await user.selectOptions(within(simple).getByLabelText("Stat"), "stat:hp");
  await user.selectOptions(
    within(simple).getByLabelText("Operation"),
    "ADD_FLAT",
  );
  await user.selectOptions(within(simple).getByLabelText("Target"), "ALLY");
  await user.click(within(simple).getByLabelText("Support"));
  await user.click(within(simple).getByRole("button", { name: "Add action" }));
  const actions = within(simple).getAllByTestId("effect-action");
  await user.selectOptions(
    within(actions[1]).getByLabelText("Action"),
    "ADD_IMMUNITY",
  );
  await user.selectOptions(
    within(actions[1]).getByLabelText("Immunity"),
    "mechanic:seal",
  );
  await user.click(
    within(talent).getByRole("button", { name: "Add static effect" }),
  );
  const json = await jsonOf(user);
  const [edited, kept, added] = json.talent.effects;
  expect(edited.actions[0]).toEqual({
    type: "MODIFY_STAT",
    stat_id: "stat:hp",
    operation: "ADD_FLAT",
    value: 20,
    stacking_rule: "ADDITIVE",
  });
  expect(edited.actions[1]).toEqual({
    type: "ADD_IMMUNITY",
    mechanic_id: "mechanic:seal",
  });
  expect(edited.target).toEqual({
    side: "ALLY",
    selection: "ALL",
    roles: ["SUPPORT"],
  });
  expect(edited.id).toBe("effect:natsu:core");
  expect(edited.source_text).toBe("Attack +20%");
  expect(kept).toEqual(skillEffect);
  expect(added.id).toBe("effect:custom:natsu_dragneel:1");
  expect(added.trigger).toBe("ALWAYS");
});

it("offers Apply only in the Preview of a valid Draft that changes something; editing a Draft writes nothing", async () => {
  const user = await openTab("Ninjas");
  await user.click(await screen.findByText("Natsu Dragneel"));
  const names = () =>
    screen.getAllByRole("button").map((b) => b.textContent ?? "");
  await user.click(screen.getByRole("button", { name: "Edit Draft" }));
  await screen.findByText("Draft · Edit · Ninja");
  for (const tab of ["Form", "Images", "JSON", "Validation"]) {
    await user.click(screen.getByRole("tab", { name: new RegExp(`^${tab}`) }));
    expect(names().filter((n) => /^apply/i.test(n))).toEqual([]);
  }
  // Unchanged: nothing to apply.
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  expect(await screen.findByTestId("apply-unavailable")).toHaveTextContent(
    "Nothing to apply",
  );
  // Changed and valid: Apply is offered (it still asks for confirmation).
  await user.click(screen.getByRole("tab", { name: "Form" }));
  await user.type(screen.getByLabelText("Rating"), "UR");
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  expect(await screen.findByRole("button", { name: "Apply…" })).toBeVisible();
  expect(
    screen.getByText(/A Draft changes nothing until you apply it/),
  ).toBeVisible();
  onlyReads();
});

it("with data editing off, entries can be audited and viewed but no Draft or write is offered", async () => {
  window.localStorage.removeItem(DATA_EDITING_KEY);
  const user = await openTab("Ninjas");
  await user.click(await screen.findByText("Natsu Dragneel"));
  expect(screen.getByRole("button", { name: "View" })).toBeVisible();
  const forbidden =
    /draft|import|apply|delete|archive|restore|save|export|update pack/i;
  expect(
    screen
      .getAllByRole("button")
      .map((b) => b.textContent ?? "")
      .filter((n) => forbidden.test(n)),
  ).toEqual([]);
  expect(screen.getByText("Data editing: off")).toBeVisible();
  onlyReads();
});

it("View opens the entry in the Library", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(screen.getByRole("button", { name: "Manage Game Data" }));
  await user.click(
    within(screen.getByRole("tablist", { name: "Game data" })).getByRole(
      "tab",
      { name: "Equipment" },
    ),
  );
  await user.click(await screen.findByText("Izanami"));
  await user.click(screen.getByRole("button", { name: "View" }));
  expect(await screen.findByRole("heading", { name: "Izanami" })).toBeVisible();
  await waitFor(() =>
    expect(
      screen.getByRole("button", { name: "Manage Game Data" }),
    ).not.toHaveAttribute("aria-current"),
  );
  // Back in the tool, the tab and the selection are where they were.
  await user.click(screen.getByRole("button", { name: "Manage Game Data" }));
  expect(
    within(screen.getByRole("tablist", { name: "Game data" })).getByRole(
      "tab",
      { name: "Equipment" },
    ),
  ).toHaveAttribute("aria-selected", "true");
  onlyReads();
});

it("keeps the open Draft while the user visits other views", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(screen.getByRole("button", { name: "Manage Game Data" }));
  await user.click(
    within(screen.getByRole("tablist", { name: "Game data" })).getByRole(
      "tab",
      { name: "Ninjas" },
    ),
  );
  await user.click(await screen.findByText("Natsu Dragneel"));
  await user.click(screen.getByRole("button", { name: "Edit Draft" }));
  await screen.findByText("Draft · Edit · Ninja");
  await user.type(screen.getByLabelText("Rating"), "UR");
  await user.click(screen.getByRole("button", { name: /^\d+Collections$/ }));
  await waitFor(() =>
    expect(screen.queryByText("Draft · Edit · Ninja")).toBeNull(),
  );
  await user.click(screen.getByRole("button", { name: "Manage Game Data" }));
  expect(await screen.findByText("Draft · Edit · Ninja")).toBeVisible();
  expect((screen.getByLabelText("Rating") as HTMLInputElement).value).toBe(
    "UR",
  );
});
