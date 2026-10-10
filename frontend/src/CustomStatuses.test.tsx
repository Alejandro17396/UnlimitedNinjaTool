import { useState } from "react";
import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import {
  setCustomHelpDefinitions,
  recognizeStatuses,
  explainStatus,
} from "./status-help/recognition";
import {
  RuntimeStatusHelp,
  refreshStatusHelp,
  statusHelpDefinition,
} from "./status-help/runtime";
import { StatusText } from "./StatusHelp";
import { StatusesPanel } from "./StatusesPanel";
import {
  statusManagementApi,
  type StatusDraft,
  type StatusEntry,
} from "./statusManagementApi";
import { gameDataApi } from "./gameDataApi";
import { DraftForm, type FormContext } from "./DraftForm";
import { newStatusEffect, setAt, type JsonObject } from "./draftDocument";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string, protocol: string) =>
    `http://${protocol}.localhost/${id}`,
}));
const entry: StatusEntry = {
  id: "status:custom_stormveil",
  name: "Stormveil",
  category: "DEBUFF",
  description: "Reduces Speed and Damage Rate by {value}%.",
  aliases: ["Storm Veil"],
  default_magnitude: 30,
  removal_policy: "CLEANSABLE",
  icon: null,
  custom: true,
};
afterEach(() => {
  setCustomHelpDefinitions([]);
  vi.restoreAllMocks();
});

it("recognizes names/aliases and prefers source magnitudes, including zero, over defaults", () => {
  setCustomHelpDefinitions([statusHelpDefinition(entry)]);
  for (const [source, expected] of [
    ["Applies Stormveil.", 30],
    ["Applies Storm Veil (45%).", 45],
    ["50% chance to apply Stormveil.", 30],
  ] as const) {
    expect(explainStatus(recognizeStatuses(source)[0]).description).toContain(
      `${expected}%`,
    );
  }
  expect(
    explainStatus(
      recognizeStatuses("Stormveil", {
        reference: { status_id: entry.id, magnitude: 0 },
      })[0],
    ).description,
  ).toContain("0%");
  expect(recognizeStatuses("Stormveiling")).toHaveLength(0);
  // A plain description must still expose its default or source-specific strength.
  setCustomHelpDefinitions([
    statusHelpDefinition({ ...entry, description: "Reduces speed." }),
  ]);
  expect(
    explainStatus(recognizeStatuses("Stormveil")[0]).magnitudeNote,
  ).toContain("30%");
  expect(
    explainStatus(
      recognizeStatuses("Stormveil", {
        reference: { status_id: entry.id, magnitude: 0 },
      })[0],
    ).magnitudeNote,
  ).toContain("0%");
});

it("updates already mounted help on edit and removes recognition after restore", async () => {
  setCustomHelpDefinitions([statusHelpDefinition(entry)]);
  render(<StatusText text="Stormveil" />);
  const user = userEvent.setup();
  await user.hover(screen.getByRole("button", { name: "Stormveil" }));
  expect(screen.getByRole("tooltip")).toHaveTextContent("by 30%");
  fireEvent.mouseLeave(screen.getByRole("button", { name: "Stormveil" }));
  fireEvent(window, new Event("test"));
  setCustomHelpDefinitions([
    statusHelpDefinition({
      ...entry,
      description: "Updated: {value}%.",
      default_magnitude: 40,
    }),
  ]);
  await waitFor(() => expect(screen.queryByRole("tooltip")).toBeNull());
  await user.unhover(screen.getByRole("button", { name: "Stormveil" }));
  await user.hover(screen.getByRole("button", { name: "Stormveil" }));
  expect(screen.getByRole("tooltip")).toHaveTextContent("Updated: 40%");
  setCustomHelpDefinitions([]);
  await waitFor(() =>
    expect(screen.queryByRole("button", { name: "Stormveil" })).toBeNull(),
  );
});

it("loads runtime help before content and refreshes it without remounting the app", async () => {
  const list = vi.spyOn(statusManagementApi, "list").mockResolvedValue([entry]);
  function Child() {
    const [value, setValue] = useState(0);
    return <button onClick={() => setValue(value + 1)}>{value}</button>;
  }
  render(
    <RuntimeStatusHelp>
      <Child />
    </RuntimeStatusHelp>,
  );
  await screen.findByRole("button", { name: "0" });
  await userEvent.setup().click(screen.getByRole("button", { name: "0" }));
  list.mockResolvedValue([]);
  refreshStatusHelp();
  await waitFor(() => expect(list).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(recognizeStatuses("Stormveil")).toHaveLength(0));
  expect(screen.getByRole("button", { name: "1" })).toBeVisible();
});

it("surfaces startup load failures and retries rather than silently losing help", async () => {
  vi.spyOn(statusManagementApi, "list")
    .mockRejectedValueOnce(new Error("offline"))
    .mockResolvedValueOnce([entry]);
  render(
    <RuntimeStatusHelp>
      <p>Workspace</p>
    </RuntimeStatusHelp>,
  );
  expect(await screen.findByRole("alert")).toHaveTextContent("offline");
  expect(screen.queryByText("Workspace")).toBeNull();
  await userEvent.setup().click(screen.getByRole("button", { name: "Retry" }));
  expect(await screen.findByText("Workspace")).toBeVisible();
});

function Panel({ editing = true }: { editing?: boolean }) {
  const [draft, setDraft] = useState<StatusDraft | null>(null);
  return (
    <StatusesPanel
      editing={editing}
      draft={draft}
      setDraft={setDraft}
      onWritten={vi.fn()}
    />
  );
}
function mockPanel() {
  vi.spyOn(statusManagementApi, "list").mockResolvedValue([entry]);
  vi.spyOn(gameDataApi, "revision").mockResolvedValue({
    revision: 7,
    identity: "test@1+r7",
  });
  vi.spyOn(statusManagementApi, "validate").mockResolvedValue(null);
}

it("requires editing and validation before applying and shows a percentage preview", async () => {
  mockPanel();
  const save = vi.spyOn(statusManagementApi, "save").mockResolvedValue({
    refusal: { code: "INVALID", message: "server refusal", issues: [] },
    outcome: null,
  });
  render(<Panel />);
  const user = userEvent.setup();
  await waitFor(() =>
    expect(screen.getByRole("button", { name: "New status" })).toBeEnabled(),
  );
  await user.click(screen.getByRole("button", { name: "New status" }));
  await user.type(screen.getByLabelText("Status name"), "Fresh");
  await user.clear(screen.getByLabelText("Status ID"));
  await user.type(screen.getByLabelText("Status ID"), "status:custom_fresh");
  fireEvent.change(screen.getByLabelText("Description"), {
    target: { value: "Reduces Speed by {value}%." },
  });
  await user.type(screen.getByLabelText("Default strength (%)"), "30");
  expect(screen.getByLabelText("Help preview")).toHaveTextContent(
    "Reduces Speed by 30%.",
  );
  expect(screen.getByRole("button", { name: "Apply status" })).toBeDisabled();
  await user.click(screen.getByRole("button", { name: "Validate status" }));
  await waitFor(() =>
    expect(screen.getByRole("button", { name: "Apply status" })).toBeEnabled(),
  );
  await user.click(screen.getByRole("button", { name: "Apply status" }));
  await user.click(
    within(screen.getByRole("alertdialog")).getByRole("button", {
      name: "Apply status",
    }),
  );
  expect(save).toHaveBeenCalledWith(
    expect.objectContaining({ default_magnitude: 30, base_revision: 7 }),
  );
  expect(await screen.findByRole("alert")).toHaveTextContent("server refusal");
});

it("keeps originals read-only and lists references that block custom deletion", async () => {
  mockPanel();
  vi.spyOn(statusManagementApi, "list").mockResolvedValue([
    entry,
    { ...entry, id: "status:seal", name: "Seal", custom: false },
  ]);
  vi.spyOn(statusManagementApi, "references").mockResolvedValue([
    { id: "ninja:custom_test", name: "New Ninja" },
  ]);
  render(<Panel />);
  const user = userEvent.setup();
  await user.click(await screen.findByRole("button", { name: /Seal/ }));
  expect(screen.queryByRole("button", { name: "Edit status" })).toBeNull();
  await user.click(screen.getByRole("button", { name: /Stormveil/ }));
  await user.click(screen.getByRole("button", { name: "Delete status" }));
  const dialog = await screen.findByRole("alertdialog");
  expect(dialog).toHaveTextContent("New Ninja");
  expect(
    within(dialog).getByRole("button", { name: "Delete status" }),
  ).toBeDisabled();
});

it("offers status applications in the content form and preserves advanced fields", async () => {
  setCustomHelpDefinitions([statusHelpDefinition(entry)]);
  const effect = newStatusEffect({}, entry.id);
  effect.conditions = [{ type: "custom_unknown", note: "keep" }];
  effect.extra = { keep: true };
  const doc: JsonObject = {
    id: "ninja:custom_test",
    name: "Test",
    talent: { name: "Talent", effects: [effect] },
    skills: [],
    nature: "FIRE",
  };
  function Form() {
    const [document, setDocument] = useState(doc);
    const ctx: FormContext = {
      document,
      original: null,
      mode: "CREATE",
      kind: "ninja_definition",
      vocabulary: {
        statuses: [{ id: entry.id, label: entry.name }],
      } as FormContext["vocabulary"],
      set: (path, value) =>
        setDocument(setAt(document, path, value) as JsonObject),
    };
    return (
      <>
        <DraftForm ctx={ctx} />
        <output data-testid="document">{JSON.stringify(document)}</output>
      </>
    );
  }
  render(<Form />);
  fireEvent.change(
    screen.getByLabelText("Application strength (%) — empty uses default"),
    { target: { value: "45" } },
  );
  expect(screen.getByTestId("document")).toHaveTextContent('"magnitude":45');
  expect(screen.getByTestId("document")).toHaveTextContent(
    '"extra":{"keep":true}',
  );
  expect(screen.getByTestId("document")).toHaveTextContent("custom_unknown");
  fireEvent.change(screen.getByLabelText("Duration (rounds)"), {
    target: { value: "3" },
  });
  expect(screen.getByTestId("document")).toHaveTextContent(
    '"duration_rounds":3',
  );
});
