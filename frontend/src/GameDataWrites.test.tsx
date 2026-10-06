/** Game Data Manager, third milestone: "Enable data editing", Apply (confirmation, warnings,
 * double-submit, stale refusal, success), images (native picker -> staged -> preview), Archive,
 * Delete with its references, Backups and Restore, and the App refreshing its cached lists after a
 * write. The backend is mocked; the Rust side is tested in `catalogue_apply`, `runtime_write` and
 * the desktop command-path tests. */
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import { beforeEach, expect, it, vi } from "vitest";
import App from "./App";
import { DATA_EDITING_KEY } from "./dataEditing";
import { GameDataManager } from "./GameDataManager";
import type {
  Draft,
  DraftEvaluation,
  GameDataEntry,
  WriteResponse,
} from "./gameDataApi";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string, protocol: string) => `${protocol}://${id}`,
}));
const mockInvoke = vi.mocked(invoke);

const natsuDoc = {
  schema_version: "0.3",
  kind: "ninja_definition",
  id: "ninja:natsu_dragneel",
  name: "Natsu Dragneel",
  role: "ASSAULTER",
};
const text = (doc: object) => `${JSON.stringify(doc, null, 2)}\n`;
const entry = (over: Partial<GameDataEntry>): GameDataEntry => ({
  id: "ninja:natsu_dragneel",
  kind: "ninja_definition",
  name: "Natsu Dragneel",
  origin: "PACKAGE",
  locally_modified: false,
  media_modified: false,
  archived: false,
  archived_at: null,
  modified_at: null,
  restorable: false,
  deletable: false,
  portrait_id: null,
  ...over,
});
const sha = "ab".repeat(32);

let revision = 3;
let entries: GameDataEntry[] = [];
let applyResponse: (draft: Draft) => WriteResponse;
const outcome = (operation: string, name: string): WriteResponse => ({
  outcome: {
    operation: operation as never,
    content_id: "x",
    content_name: name,
    previous_revision: revision,
    revision: revision + 1,
    identity: `test@1+r${revision + 1}`,
    backup: `catalogue-before-${operation.toLowerCase()}-r${revision}-20261006T120000-abc.sqlite`,
    installed_images: 0,
    warnings: 0,
  },
  refusal: null,
});
function evaluate(draft: Draft): DraftEvaluation {
  const doc = JSON.parse(draft.document) as Record<string, unknown>;
  const changed = draft.mode !== "EDIT" || doc.role !== natsuDoc.role;
  const media = draft.media ?? [];
  const warnings =
    draft.mode === "CREATE"
      ? [
          {
            severity: "WARNING" as const,
            code: "NINJA_PORTRAIT_MISSING",
            scope: "NINJA" as const,
            entity_id: null,
            entity_name: null,
            content_id: null,
            path: null,
            message: "The Ninja has no PORTRAIT",
          },
        ]
      : [];
  const stale = draft.base_revision !== revision;
  const noChanges = !changed && media.length === 0;
  return {
    status: stale
      ? "STALE_REVISION"
      : noChanges
        ? "NO_CHANGES"
        : warnings.length
          ? "HAS_WARNINGS"
          : "READY",
    base_revision: draft.base_revision,
    current_revision: revision,
    stale,
    catalogue_identity: `test@1+r${revision}`,
    content_id: String(doc.id),
    name: String(doc.name),
    summary: { errors: 0, warnings: warnings.length, info: 0 },
    issues: warnings,
    change: {
      mode: draft.mode,
      target_id: draft.target_id,
      no_changes: noChanges,
      identical_text: false,
      canonical: true,
      entries:
        changed && draft.mode === "EDIT"
          ? [
              {
                path: "/role",
                change: "CHANGED",
                before: "ASSAULTER",
                after: doc.role,
              },
            ]
          : [],
      before: null,
      after: doc,
      stored_document: draft.document,
      media: media.map((m) => ({
        entity_id: m.entity_id,
        role: m.role,
        change: m.source ? "CHANGED" : "REMOVED",
        before: "asset:p",
        after: m.source ? `asset:user:${sha}` : null,
        staged: m.source?.kind === "STAGED",
      })),
    },
    preview: null,
    media: [
      {
        entity_id: String(doc.id),
        role: "PORTRAIT",
        asset_id: "asset:p",
        relative_path: "images/p.png",
        media_type: "image/png",
        state: "PRESENT",
      },
    ],
    impact: {
      ids: [],
      user_data_checked: true,
      user_data_message: null,
      collections: [],
      saved_ninja_builds: [],
      saved_equipment_loadouts: [],
      saved_accessory_loadouts: [],
      formations: [],
      definitions: [],
    },
  };
}
const draftOf = (over: Partial<Draft>): Draft => ({
  kind: "ninja_definition",
  mode: "EDIT",
  target_id: natsuDoc.id,
  base_revision: revision,
  document: text(natsuDoc),
  origin: "MANUAL",
  origin_label: null,
  import_issues: [],
  ...over,
});

beforeEach(() => {
  revision = 3;
  entries = [
    entry({}),
    entry({
      id: "ninja:custom:mine",
      name: "My Ninja",
      origin: "LOCAL",
      deletable: true,
    }),
    entry({
      id: "ninja:old",
      name: "Old Ninja",
      archived: true,
      archived_at: "2026-10-01T00:00:00Z",
    }),
  ];
  applyResponse = () => outcome("EDIT", "Natsu Dragneel");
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
            equipment_sets: 0,
            accessory_sets: 0,
            assets: 0,
            asset_links: 0,
          },
          summary: { errors: 0, warnings: 0, info: 0 },
          findings: [],
        };
      case "list_game_data_entries":
        return args.kind === "ninja_definition" ? entries : [];
      case "get_catalogue_revision":
        return { revision, identity: `test@1+r${revision}` };
      case "get_game_data_vocabulary":
        return {
          stats: [],
          statuses: [],
          immunity_mechanics: [],
          operations: [],
          stacking_rules: [],
          cap_policies: [],
          calculation_supports: [],
          triggers: [],
          resolution_timings: [],
          sides: [],
          selections: [],
          roles: ["ASSAULTER", "SUPPORT"],
          combat_types: [],
          genders: [],
          natures: [],
          equipment_slots: [],
          weapon_kinds: [],
          accessory_slots: [],
          attribute_families: [],
          accessory_pairs: [],
          character_groups: [],
        };
      case "edit_game_data_draft":
        return draftOf({});
      case "new_game_data_draft":
        return draftOf({
          mode: "CREATE",
          target_id: null,
          document: text({ ...natsuDoc, id: "ninja:custom:new", name: "New" }),
        });
      case "evaluate_game_data_draft":
        return evaluate(args.draft as Draft);
      case "apply_game_data_draft": {
        const response = applyResponse(args.draft as Draft);
        if (response.outcome) revision += 1;
        return response;
      }
      case "archive_game_data_entry": {
        revision += 1;
        entries = entries.map((e) =>
          e.id === args.id ? { ...e, archived: Boolean(args.archived) } : e,
        );
        return outcome(
          args.archived ? "ARCHIVE" : "UNARCHIVE",
          "Natsu Dragneel",
        );
      }
      case "game_data_delete_impact":
        return {
          impact: {
            ids: [args.id],
            user_data_checked: true,
            user_data_message: null,
            collections: [{ id: "1", name: "Team" }],
            saved_ninja_builds: [],
            saved_equipment_loadouts: [],
            saved_accessory_loadouts: [],
            formations: [],
            definitions: [],
          },
          deletable: false,
          refusal: {
            code: "DELETE_REFERENCED",
            message: "1 saved record(s) or definition(s) refer to it",
            issues: [],
          },
        };
      case "list_catalogue_backups":
        return [
          {
            file_name: "catalogue-before-edit-r2-20261006T100000-x.sqlite",
            reason: "edit",
            revision: 2,
            created_at: "2026-10-06T10:00:00Z",
            size: 12_000_000,
            operation: "EDIT",
            content_id: "ninja:natsu_dragneel",
            content_name: "Natsu Dragneel",
            pack_id: "test",
            pack_version: "1",
            legacy: false,
          },
        ];
      case "restore_catalogue_backup":
        revision += 1;
        return outcome("RESTORE_BACKUP", String(args.fileName));
      case "pick_game_data_image":
        return {
          sha256: sha,
          media_type: "image/gif",
          extension: "gif",
          size: 2_000_000,
          file_name: "skill.gif",
          staged_file: `${sha}.gif`,
        };
      case "discard_staged_images":
        return undefined;
      case "list_ninjas":
        return [{ id: natsuDoc.id, name: `Natsu r${revision}` }];
      case "get_ninja":
        return {
          id: natsuDoc.id,
          name: "Natsu",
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
      case "get_ninja_filter_options":
        return { roles: [], combat_types: [], effects: [], stats: [] };
    }
    throw new Error(`unexpected ${String(command)}`);
  });
});

const calls = (command: string) =>
  mockInvoke.mock.calls.filter(([c]) => c === command);
const openNinjas = async () => {
  const user = userEvent.setup();
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  await user.click(
    within(screen.getByRole("tablist", { name: "Game data" })).getByRole(
      "tab",
      { name: "Ninjas" },
    ),
  );
  return user;
};
const editNatsu = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.click(await screen.findByText("Natsu Dragneel"));
  await user.click(screen.getByRole("button", { name: "Edit Draft" }));
  await screen.findByText("Draft · Edit · Ninja");
};

it("data editing is off by default; the first activation warns about backups and is remembered", async () => {
  window.localStorage.removeItem(DATA_EDITING_KEY);
  const user = await openNinjas();
  await user.click(await screen.findByText("Natsu Dragneel"));
  expect(screen.queryByRole("button", { name: "Edit Draft" })).toBeNull();
  expect(screen.queryByRole("button", { name: "Archive" })).toBeNull();
  await user.click(screen.getByRole("button", { name: "Enable data editing" }));
  const dialog = screen.getByRole("alertdialog", {
    name: "Enable data editing?",
  });
  expect(dialog).toHaveTextContent(/backup of the catalogue/);
  await user.click(
    within(dialog).getByRole("button", {
      name: "I understand, enable data editing",
    }),
  );
  expect(screen.getByText("Data editing: on")).toBeVisible();
  expect(screen.getByRole("button", { name: "Edit Draft" })).toBeVisible();
  expect(JSON.parse(window.localStorage.getItem(DATA_EDITING_KEY)!)).toEqual({
    enabled: true,
    acknowledged: true,
  });
  // Off again; on again without the warning (already acknowledged).
  await user.click(
    screen.getByRole("button", { name: "Disable data editing" }),
  );
  expect(screen.queryByRole("button", { name: "Edit Draft" })).toBeNull();
  await user.click(screen.getByRole("button", { name: "Enable data editing" }));
  expect(screen.queryByRole("alertdialog")).toBeNull();
  expect(screen.getByRole("button", { name: "Edit Draft" })).toBeVisible();
});

it("applies a valid Draft after a confirmation that summarizes it, once, and closes it", async () => {
  const changed = vi.fn();
  const user = userEvent.setup();
  render(
    <GameDataManager onOpenInLibrary={() => {}} onCatalogueChanged={changed} />,
  );
  await user.click(screen.getByRole("tab", { name: "Ninjas" }));
  await editNatsu(user);
  await user.selectOptions(screen.getByLabelText("Role"), "SUPPORT");
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  await user.click(await screen.findByRole("button", { name: "Apply…" }));
  const summary = screen.getByRole("alertdialog", {
    name: "Apply this Draft to the catalogue?",
  });
  expect(summary).toHaveTextContent("Edited");
  expect(summary).toHaveTextContent("ninja:natsu_dragneel");
  expect(summary).toHaveTextContent("3 → 4");
  expect(summary).toHaveTextContent("/role");
  expect(summary).toHaveTextContent("A backup of the current catalogue");
  // Double click: one write.
  let release: () => void = () => {};
  const gate = new Promise<void>((resolve) => (release = resolve));
  mockInvoke.mockImplementationOnce(async () => {
    await gate;
    const response = outcome("EDIT", "Natsu Dragneel");
    revision += 1;
    return response;
  });
  const confirm = within(summary).getByRole("button", { name: "Apply" });
  await user.click(confirm);
  await user.click(within(summary).getByRole("button", { name: "Applying…" }));
  release();
  const success = await screen.findByTestId("write-success");
  expect(calls("apply_game_data_draft")).toHaveLength(1);
  expect(success).toHaveTextContent("Edited: Natsu Dragneel");
  expect(success).toHaveTextContent("from revision 3 to revision 4");
  expect(success).toHaveTextContent("catalogue-before-edit-r3-");
  expect(screen.queryByText("Draft · Edit · Ninja")).toBeNull();
  expect(changed).toHaveBeenCalledWith(
    expect.objectContaining({ revision: 4 }),
  );
});

it("warnings must be reviewed before Apply; a stale or refused Apply keeps the Draft and says why", async () => {
  const user = await openNinjas();
  await user.click(await screen.findByRole("button", { name: "New Draft" }));
  await screen.findByText("Draft · New · Ninja");
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  await user.click(await screen.findByRole("button", { name: "Apply…" }));
  const summary = screen.getByRole("alertdialog");
  expect(summary).toHaveTextContent("NINJA_PORTRAIT_MISSING");
  const confirm = within(summary).getByRole("button", { name: "Apply" });
  expect(confirm).toBeDisabled();
  await user.click(
    within(summary).getByLabelText("I have reviewed the warnings"),
  );
  // The catalogue moved meanwhile: refused, nothing written, the Draft stays open.
  applyResponse = () => ({
    outcome: null,
    refusal: {
      code: "STALE_REVISION",
      message:
        "Catalogue changed since this Draft was created. Revalidate/rebase before applying.",
      issues: [],
    },
  });
  await user.click(confirm);
  expect(await screen.findByTestId("write-refusal")).toHaveTextContent(
    "Catalogue changed since this Draft was created. Revalidate/rebase before applying.",
  );
  expect(calls("apply_game_data_draft")[0][1]).toMatchObject({
    confirmWarnings: true,
  });
  expect(screen.getByText("Draft · New · Ninja")).toBeVisible();
  expect(screen.queryByTestId("write-success")).toBeNull();
});

it("chooses an image with the native picker, previews it staged, and applies it with the Draft", async () => {
  const user = await openNinjas();
  await editNatsu(user);
  await user.click(screen.getByRole("tab", { name: "Images" }));
  const slot = await screen.findByTestId("image-slot-SKILL_PREVIEW");
  await user.click(within(slot).getByRole("button", { name: "Choose image…" }));
  await waitFor(() =>
    expect(
      within(slot).getByText("New image (applied with the Draft)"),
    ).toBeVisible(),
  );
  // Previewed from the staging area, not registered as an asset.
  expect(within(slot).getByRole("img")).toHaveAttribute(
    "src",
    `catalogue-asset://staged/${sha}.gif`,
  );
  expect(
    within(slot).getByText(/skill\.gif · image\/gif · 1\.91 MB/),
  ).toBeVisible();
  // Replacing it discards the previous staged file; Undo drops the change.
  await user.click(within(slot).getByRole("button", { name: "Undo" }));
  expect(
    within(slot).queryByText("New image (applied with the Draft)"),
  ).toBeNull();
  expect(calls("discard_staged_images").at(-1)?.[1]).toEqual({
    files: [`${sha}.gif`],
  });
  await user.click(within(slot).getByRole("button", { name: "Choose image…" }));
  await waitFor(() =>
    expect(
      within(slot).getByText("New image (applied with the Draft)"),
    ).toBeVisible(),
  );
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  await user.click(await screen.findByRole("button", { name: "Apply…" }));
  expect(screen.getByTestId("apply-images")).toHaveTextContent(
    "Replaced · Skill preview · ninja:natsu_dragneel",
  );
  await user.click(
    within(screen.getByRole("alertdialog")).getByRole("button", {
      name: "Apply",
    }),
  );
  await screen.findByTestId("write-success");
  const sent = calls("apply_game_data_draft")[0][1] as { draft: Draft };
  expect(sent.draft.media).toEqual([
    {
      entity_id: "ninja:natsu_dragneel",
      role: "SKILL_PREVIEW",
      source: {
        kind: "STAGED",
        sha256: sha,
        media_type: "image/gif",
        extension: "gif",
        size: 2_000_000,
        file_name: "skill.gif",
      },
    },
  ]);
});

it("closing a Draft discards the images it staged", async () => {
  const user = await openNinjas();
  await editNatsu(user);
  await user.click(screen.getByRole("tab", { name: "Images" }));
  const slot = await screen.findByTestId("image-slot-PORTRAIT");
  await user.click(within(slot).getByRole("button", { name: /Replace/ }));
  await waitFor(() =>
    expect(
      within(slot).getByText("New image (applied with the Draft)"),
    ).toBeVisible(),
  );
  mockInvoke.mockClear();
  await user.click(screen.getByRole("button", { name: "Close Draft" }));
  await waitFor(() =>
    expect(calls("discard_staged_images")[0][1]).toEqual({
      files: [`${sha}.gif`],
    }),
  );
});

it("archives and unarchives with a confirmation, shows archived entries on demand", async () => {
  const user = await openNinjas();
  const list = await screen.findByRole("list", { name: "Ninjas" });
  expect(within(list).queryByText("Old Ninja")).toBeNull();
  await user.selectOptions(screen.getByLabelText("Show"), "ARCHIVED");
  expect(within(list).getByText("Old Ninja")).toBeVisible();
  await user.selectOptions(screen.getByLabelText("Show"), "ACTIVE");
  await user.click(within(list).getByText("Natsu Dragneel"));
  await user.click(screen.getByRole("button", { name: "Archive" }));
  const dialog = screen.getByRole("alertdialog");
  expect(dialog).toHaveTextContent(/keep loading it/);
  await user.click(within(dialog).getByRole("button", { name: "Archive" }));
  expect(await screen.findByTestId("write-success")).toHaveTextContent(
    "Archived",
  );
  expect(calls("archive_game_data_entry")[0][1]).toEqual({
    id: "ninja:natsu_dragneel",
    archived: true,
    expectedRevision: 3,
  });
  // The list is read again: Natsu is archived now.
  await waitFor(() =>
    expect(
      within(screen.getByRole("list", { name: "Ninjas" })).queryByText(
        "Natsu Dragneel",
      ),
    ).toBeNull(),
  );
});

it("Delete is only offered for custom content and shows what refers to it before anything", async () => {
  const user = await openNinjas();
  await user.click(await screen.findByText("Natsu Dragneel"));
  expect(screen.queryByRole("button", { name: "Delete" })).toBeNull();
  await user.click(screen.getByText("My Ninja"));
  await user.click(screen.getByRole("button", { name: "Delete" }));
  const dialog = screen.getByRole("alertdialog");
  expect(
    await within(dialog).findByTestId("delete-references"),
  ).toHaveTextContent("Collection: Team");
  expect(within(dialog).getByTestId("write-refusal")).toBeVisible();
  expect(
    within(dialog).getByRole("button", { name: "Delete permanently" }),
  ).toBeDisabled();
  expect(calls("delete_game_data_entry")).toHaveLength(0);
});

it("lists the backups and restores one deliberately", async () => {
  const user = userEvent.setup();
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  await user.click(screen.getByRole("tab", { name: "Backups" }));
  const table = await screen.findByRole("table", { name: "Backups" });
  expect(table).toHaveTextContent("2026-10-06 10:00:00 UTC");
  expect(table).toHaveTextContent("EDIT");
  expect(table).toHaveTextContent("11.4 MB");
  await user.click(within(table).getByRole("button", { name: "Restore" }));
  const dialog = screen.getByRole("alertdialog", {
    name: "Restore this backup?",
  });
  expect(dialog).toHaveTextContent(/current catalogue is backed up first/);
  expect(dialog).toHaveTextContent(/saved builds, loadouts, formations/);
  await user.click(within(dialog).getByRole("button", { name: "Restore" }));
  expect(await screen.findByTestId("write-success")).toHaveTextContent(
    "Backup restored",
  );
  expect(calls("restore_catalogue_backup")[0][1]).toEqual({
    fileName: "catalogue-before-edit-r2-20261006T100000-x.sqlite",
    expectedRevision: 3,
  });
});

it("after an Apply the Library reads the catalogue again in the same run", async () => {
  const user = userEvent.setup();
  render(<App />);
  expect(await screen.findByText("Natsu r3")).toBeVisible();
  expect(calls("list_ninjas")).toHaveLength(1);
  await user.click(screen.getByRole("button", { name: "Manage Game Data" }));
  await user.click(
    within(screen.getByRole("tablist", { name: "Game data" })).getByRole(
      "tab",
      { name: "Ninjas" },
    ),
  );
  await editNatsu(user);
  await user.selectOptions(screen.getByLabelText("Role"), "SUPPORT");
  await user.click(screen.getByRole("tab", { name: "Preview" }));
  await user.click(await screen.findByRole("button", { name: "Apply…" }));
  await user.click(
    within(screen.getByRole("alertdialog")).getByRole("button", {
      name: "Apply",
    }),
  );
  await screen.findByTestId("write-success");
  await user.click(screen.getByRole("button", { name: /Ninjas$/ }));
  // No stale list from revision 3 is reused: the list is read again (revision 4).
  expect(await screen.findByText("Natsu r4")).toBeVisible();
  expect(screen.queryByText("Natsu r3")).toBeNull();
  expect(calls("list_ninjas")).toHaveLength(2);
});

const pendingNote = {
  field: "effects",
  source: "Intake + user import policy, 2026-10-03",
  validation: "Source retained; pending mechanics excluded from static totals",
  note: "Pending combat mechanics: Phy/Str. DEF +20%\nAfter be attacked, there has 30% chance to disperse ally Support debuff",
};
const notedDoc = {
  ...natsuDoc,
  talent: { name: "Dragon", effects: [], editorial_notes: [pendingNote] },
};
const pendingFinding = {
  severity: "WARNING" as const,
  code: "EDITORIAL_NOTES_PENDING",
  scope: "NINJA" as const,
  entity_id: natsuDoc.id,
  entity_name: natsuDoc.name,
  content_id: natsuDoc.id,
  path: "/talent/editorial_notes/0",
  message: "1 editorial note of this definition mention pending work",
  details: ["/talent/editorial_notes/0\n" + pendingNote.note],
  records: [{ path: "/talent/editorial_notes/0", value: pendingNote }],
};
/** The backend with a definition that has a pending editorial note (Audit and Draft). */
function withPendingNote() {
  const base = mockInvoke.getMockImplementation()!;
  mockInvoke.mockImplementation(async (command, raw) => {
    if (command === "audit_catalogue") {
      const audit = (await base(command, raw)) as { findings: unknown[] };
      return {
        ...audit,
        summary: { errors: 0, warnings: 1, info: 0 },
        findings: [pendingFinding],
      };
    }
    if (command === "edit_game_data_draft")
      return draftOf({ document: text(notedDoc) });
    if (command === "evaluate_game_data_draft") {
      const evaluation = evaluate((raw as { draft: Draft }).draft);
      return {
        ...evaluation,
        status: "NO_CHANGES",
        summary: { errors: 0, warnings: 1, info: 0 },
        issues: [pendingFinding],
      };
    }
    return base(command, raw);
  });
}
const expectNoteShown = (within_: ReturnType<typeof within>) => {
  const entry = within_.getByTestId("recorded-entry");
  expect(entry).toHaveTextContent("/talent/editorial_notes/0");
  // Every recorded field, separately, as recorded: nothing summarized.
  const fields = Object.fromEntries(
    within(entry)
      .getAllByRole("term")
      .map((dt) => [dt.textContent, dt.nextElementSibling?.textContent]),
  );
  expect(fields).toEqual(pendingNote);
  // The note comes first.
  expect(within(entry).getAllByRole("term")[0]).toHaveTextContent("note");
  return entry;
};
const expectJsonFocused = () => {
  expect(screen.getByRole("tab", { name: "JSON" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  expect(screen.getByTestId("json-focus")).toHaveTextContent(
    "Affected entry: /talent/editorial_notes/0",
  );
  const area = screen.getByLabelText(
    "Draft document (JSON)",
  ) as HTMLTextAreaElement;
  expect(area.value.slice(area.selectionStart, area.selectionEnd)).toBe(
    JSON.stringify(pendingNote.note),
  );
};

it("the Audit shows each pending editorial note field by field and opens it in the JSON", async () => {
  withPendingNote();
  const user = userEvent.setup();
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  await user.click(
    await screen.findByText("Unmodeled mechanics pending review"),
  );
  const detail = screen.getByRole("complementary", { name: "Finding" });
  // A readable name and a stable explanation; the code itself is kept.
  expect(within(detail).getByTestId("issue-help")).toHaveTextContent(
    "Some source mechanics are preserved but not yet modeled and may be excluded from calculations.",
  );
  expect(within(detail).getByText("EDITORIAL_NOTES_PENDING")).toBeVisible();
  const entry = expectNoteShown(within(detail));
  await user.click(within(entry).getByRole("button", { name: "Open in JSON" }));
  await screen.findByText("Draft · Edit · Ninja");
  expectJsonFocused();
  // Nothing was written: only reads.
  expect(calls("apply_game_data_draft")).toHaveLength(0);
});

it("with data editing off the Audit still shows the notes, without Open in JSON", async () => {
  window.localStorage.removeItem(DATA_EDITING_KEY);
  withPendingNote();
  const user = userEvent.setup();
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  await user.click(
    await screen.findByText("Unmodeled mechanics pending review"),
  );
  const detail = screen.getByRole("complementary", { name: "Finding" });
  const entry = expectNoteShown(within(detail));
  expect(
    within(entry).queryByRole("button", { name: "Open in JSON" }),
  ).toBeNull();
});

it("the Draft's Validation shows the pending notes and Open in JSON selects the note", async () => {
  withPendingNote();
  const user = await openNinjas();
  await editNatsu(user);
  await user.click(screen.getByRole("tab", { name: /^Validation/ }));
  const issues = await screen.findByRole("list", { name: "Validation" });
  expect(
    within(issues).getByText("Unmodeled mechanics pending review"),
  ).toBeVisible();
  expect(within(issues).getByTestId("issue-help")).toHaveTextContent(
    "Some source mechanics are preserved but not yet modeled and may be excluded from calculations.",
  );
  expect(within(issues).getByText(/EDITORIAL_NOTES_PENDING/)).toBeVisible();
  const entry = expectNoteShown(within(issues));
  await user.click(within(entry).getByRole("button", { name: "Open in JSON" }));
  expectJsonFocused();
  await user.click(screen.getByRole("button", { name: "Hide" }));
  expect(screen.queryByTestId("json-focus")).toBeNull();
});
