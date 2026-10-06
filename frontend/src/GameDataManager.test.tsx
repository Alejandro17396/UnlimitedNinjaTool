import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import { beforeEach, expect, it, vi } from "vitest";
import App from "./App";
import type { Detail } from "./api";
import { GameDataManager, libraryCategory } from "./GameDataManager";
import type { AuditReport, Finding } from "./gameDataApi";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));
const mockInvoke = vi.mocked(invoke);

const finding = (over: Partial<Finding>): Finding => ({
  severity: "WARNING",
  code: "TARGET_GROUP_UNKNOWN",
  scope: "NINJA",
  entity_id: "ninja:natsu_dragneel",
  entity_name: "Natsu Dragneel",
  content_id: "ninja:natsu_dragneel",
  path: "/talent/effects/0/target/character_group_ids/0",
  message:
    "Targets group group:ninja:nobody, which no Ninja of the catalogue belongs to",
  ...over,
});
const findings: Finding[] = [
  finding({
    severity: "ERROR",
    code: "ASSET_FILE_MISSING",
    scope: "ASSET",
    entity_id: "asset:izanami:kunai",
    entity_name: "Izanami",
    content_id: "equipment_set:izanami",
    path: "images/equipment/izanami-kunai.jpg",
    message: "The registered file exists in no media root",
  }),
  finding({}),
  finding({
    code: "PIECE_IMAGE_MISSING",
    scope: "ACCESSORY",
    entity_id: "accessory_piece:senju_ring",
    entity_name: "Senju",
    content_id: "accessory_set:senju",
    path: null,
    message: "Piece accessory_piece:senju_ring has no ITEM_IMAGE",
  }),
  finding({
    severity: "INFO",
    code: "CATALOGUE_SUMMARY",
    scope: "CATALOGUE",
    entity_id: null,
    entity_name: null,
    content_id: null,
    path: null,
    message: "unlimited-ninja-test@1+r3: 2 Ninjas",
  }),
];
const report = (list: Finding[] = findings): AuditReport => ({
  catalogue: {
    pack_id: "unlimited-ninja-test",
    pack_version: "1",
    revision: 3,
    identity: "unlimited-ninja-test@1+r3",
    valid: true,
    ninjas: 2,
    equipment_sets: 1,
    accessory_sets: 1,
    assets: 9,
    asset_links: 9,
  },
  summary: {
    errors: list.filter((f) => f.severity === "ERROR").length,
    warnings: list.filter((f) => f.severity === "WARNING").length,
    info: list.filter((f) => f.severity === "INFO").length,
  },
  findings: list,
});

beforeEach(() => {
  mockInvoke.mockReset();
  mockInvoke.mockImplementation(async (command) => {
    if (command === "audit_catalogue") return report();
    throw new Error(`unexpected ${command}`);
  });
});

const list = () => screen.getByRole("list", { name: "Findings" });
const rows = () => within(list()).getAllByRole("button");

it("runs the Audit when opened and shows the catalogue and the counters", async () => {
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  expect(
    await screen.findByText("Catalogue unlimited-ninja-test@1+r3"),
  ).toBeVisible();
  expect(screen.getByTestId("audit-catalogue")).toHaveTextContent(
    "2 Ninjas · 1 Equipment sets · 1 Accessory sets · 9 images",
  );
  expect(screen.getByTestId("audit-catalogue")).toHaveTextContent("revision 3");
  expect(screen.getByTestId("count-ERROR")).toHaveTextContent("1");
  expect(screen.getByTestId("count-WARNING")).toHaveTextContent("2");
  expect(screen.getByTestId("count-INFO")).toHaveTextContent("1");
  expect(rows()).toHaveLength(4);
  expect(screen.getByText("4 of 4 findings")).toBeVisible();
  expect(mockInvoke).toHaveBeenCalledTimes(1);
  expect(mockInvoke).toHaveBeenCalledWith("audit_catalogue");
});

it("filters by severity, area and search", async () => {
  const user = userEvent.setup();
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  await screen.findByText("4 of 4 findings");
  const group = screen.getByRole("group", { name: "Severity" });
  await user.click(within(group).getByRole("button", { name: /Warnings/ }));
  expect(
    within(group).getByRole("button", { name: /Warnings/ }),
  ).toHaveAttribute("aria-pressed", "false");
  expect(rows()).toHaveLength(2);
  expect(screen.queryByText("TARGET_GROUP_UNKNOWN")).toBeNull();
  await user.click(within(group).getByRole("button", { name: /Info/ }));
  expect(rows()).toHaveLength(1);
  expect(within(list()).getByText("ASSET_FILE_MISSING")).toBeVisible();
  await user.click(within(group).getByRole("button", { name: /Warnings/ }));
  await user.click(within(group).getByRole("button", { name: /Info/ }));
  // By area.
  await user.selectOptions(screen.getByLabelText("Area"), "ACCESSORY");
  expect(rows()).toHaveLength(1);
  expect(within(list()).getByText("PIECE_IMAGE_MISSING")).toBeVisible();
  await user.selectOptions(screen.getByLabelText("Area"), "ALL");
  // By entity, ID, code or text.
  await user.type(screen.getByLabelText("Search findings"), "izanami");
  expect(rows()).toHaveLength(1);
  await user.clear(screen.getByLabelText("Search findings"));
  await user.type(screen.getByLabelText("Search findings"), "senju_ring");
  expect(rows()).toHaveLength(1);
  await user.clear(screen.getByLabelText("Search findings"));
  await user.type(screen.getByLabelText("Search findings"), "nothing like it");
  expect(screen.getByText("No finding matches these filters.")).toBeVisible();
  expect(screen.getByText("0 of 4 findings")).toBeVisible();
});

it("shows the selected finding and opens its Library entry", async () => {
  const user = userEvent.setup();
  const open = vi.fn();
  render(<GameDataManager onOpenInLibrary={open} />);
  await screen.findByText("4 of 4 findings");
  const detail = screen.getByRole("complementary", { name: "Finding" });
  expect(detail).toHaveTextContent("Select a finding to see its details.");
  await user.click(within(list()).getByText("ASSET_FILE_MISSING"));
  expect(detail).toHaveTextContent("ASSET_FILE_MISSING");
  expect(detail).toHaveTextContent("Images");
  expect(detail).toHaveTextContent("asset:izanami:kunai");
  expect(detail).toHaveTextContent("equipment_set:izanami");
  expect(detail).toHaveTextContent("images/equipment/izanami-kunai.jpg");
  expect(detail).toHaveTextContent(
    "The registered file exists in no media root",
  );
  await user.click(
    within(detail).getByRole("button", { name: "Open in Library" }),
  );
  expect(open).toHaveBeenCalledWith("Equipment", "equipment_set:izanami");
  // A finding without a Library entry offers no navigation.
  await user.click(within(list()).getByText("CATALOGUE_SUMMARY"));
  expect(
    within(detail).queryByRole("button", { name: "Open in Library" }),
  ).toBeNull();
  expect(libraryCategory("accessory_set:senju")).toBe("Accessories");
  expect(libraryCategory("ninja:x")).toBe("Ninjas");
  expect(libraryCategory("collection:4")).toBeNull();
});

it("refreshes on request and shows an empty Audit", async () => {
  const user = userEvent.setup();
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  await screen.findByText("4 of 4 findings");
  mockInvoke.mockImplementation(async () => report([]));
  await user.click(screen.getByRole("button", { name: "Refresh audit" }));
  expect(
    await screen.findByText("The Audit found nothing to report."),
  ).toBeVisible();
  expect(screen.getByTestId("count-ERROR")).toHaveTextContent("0");
  expect(mockInvoke).toHaveBeenCalledTimes(2);
});

it("reports a failed Audit and retries it", async () => {
  const user = userEvent.setup();
  mockInvoke.mockImplementationOnce(async () => {
    throw { code: "DATABASE_UNAVAILABLE", message: "Catalogue is locked" };
  });
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  const alert = await screen.findByRole("alert");
  expect(alert).toHaveTextContent("Catalogue is locked");
  await user.click(within(alert).getByRole("button", { name: "Retry" }));
  expect(await screen.findByText("4 of 4 findings")).toBeVisible();
  expect(screen.queryByRole("alert")).toBeNull();
});

it("offers no action that could change game data", async () => {
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  await screen.findByText("4 of 4 findings");
  const names = screen.getAllByRole("button").map((b) => b.textContent ?? "");
  // Data editing is off by default: no Draft and no write is offered (see GameDataWrites.test).
  for (const forbidden of [
    /fix/i,
    /delete/i,
    /archive/i,
    /restore/i,
    /apply/i,
    /export/i,
    /save/i,
    /update pack/i,
  ])
    expect(names.filter((n) => forbidden.test(n))).toEqual([]);
  expect(screen.getByText(/Data editing is off/)).toBeVisible();
  // Opening the tool only audits.
  expect(new Set(mockInvoke.mock.calls.map(([command]) => command))).toEqual(
    new Set(["audit_catalogue"]),
  );
});

it("is reached from Tools in the sidebar and navigates to the Library", async () => {
  const user = userEvent.setup();
  const natsu = { id: "ninja:natsu_dragneel", name: "Natsu Dragneel" };
  const detail: Detail = {
    ...natsu,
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
  mockInvoke.mockImplementation(async (command) => {
    if (command === "audit_catalogue") return report();
    if (command === "list_ninjas") return [natsu];
    if (command === "list_equipment_sets" || command === "list_accessory_sets")
      return [];
    return detail;
  });
  render(<App />);
  await user.click(screen.getByRole("button", { name: "Manage Game Data" }));
  expect(
    screen.getByRole("heading", { name: "Game Data Manager" }),
  ).toBeVisible();
  await screen.findByText("4 of 4 findings");
  await user.click(within(list()).getByText("TARGET_GROUP_UNKNOWN"));
  await user.click(screen.getByRole("button", { name: "Open in Library" }));
  expect(
    await screen.findByRole("heading", { name: "Natsu Dragneel" }),
  ).toBeVisible();
  await waitFor(() =>
    expect(
      screen.getByRole("button", { name: "Manage Game Data" }),
    ).not.toHaveAttribute("aria-current"),
  );
});

it("filters by issue type with counts taken from the report and shows the notes' content", async () => {
  const user = userEvent.setup();
  const note = (id: string, name: string, details: string[]) =>
    finding({
      code: "EDITORIAL_NOTES_PENDING",
      entity_id: id,
      entity_name: name,
      content_id: id,
      path: "/pair_bonuses/0/editorial_notes/0",
      message: `${details.length} editorial notes of this definition mention pending work`,
      details,
    });
  const pending = [
    "/pair_bonuses/0/editorial_notes/0\nPending combat mechanics: Phy/Str. DEF +20%\nfield: effects\nsource: Intake\nvalidation: Source retained",
    "/pair_bonuses/1/editorial_notes/0\nPending combat mechanics: disperse ally Support debuff\nfield: effects",
  ];
  const list5 = [
    finding({}),
    note("accessory_set:a", "Set A", pending),
    note("accessory_set:b", "Set B", [pending[0]]),
  ];
  mockInvoke.mockImplementation(async () => report(list5));
  render(<GameDataManager onOpenInLibrary={() => {}} />);
  await screen.findByText("3 of 3 findings");
  const types = screen.getByLabelText("Issue type");
  // The options are this report's codes, in report order, with their counts.
  expect(
    within(types)
      .getAllByRole("option")
      .map((o) => o.textContent),
  ).toEqual([
    "All issue types",
    "TARGET_GROUP_UNKNOWN (1)",
    "Unmodeled mechanics pending review (2)",
  ]);
  await user.selectOptions(types, "TARGET_GROUP_UNKNOWN");
  expect(rows()).toHaveLength(1);
  expect(within(list()).getByText("TARGET_GROUP_UNKNOWN")).toBeVisible();
  await user.selectOptions(types, "EDITORIAL_NOTES_PENDING");
  expect(rows()).toHaveLength(2);
  await user.click(within(list()).getByText(/Set A/));
  const detail = screen.getByRole("complementary", { name: "Finding" });
  const notes = within(detail).getByRole("region", {
    name: "Recorded content",
  });
  const items = within(notes).getAllByRole("listitem");
  expect(items).toHaveLength(2);
  expect(items[0]).toHaveTextContent("Phy/Str. DEF +20%");
  expect(items[0]).toHaveTextContent("validation: Source retained");
  expect(items[1]).toHaveTextContent("disperse ally Support debuff");
  // The notes' text is searchable too.
  await user.selectOptions(types, "ALL");
  await user.type(screen.getByLabelText("Search findings"), "disperse");
  expect(rows()).toHaveLength(1);
  // A finding without recorded content shows none.
  await user.clear(screen.getByLabelText("Search findings"));
  await user.click(within(list()).getByText("TARGET_GROUP_UNKNOWN"));
  expect(
    within(detail).queryByRole("region", { name: "Recorded content" }),
  ).toBeNull();
  // A refreshed report brings its own types; a type it no longer has falls back to all.
  await user.selectOptions(types, "EDITORIAL_NOTES_PENDING");
  mockInvoke.mockImplementation(async () => report([finding({})]));
  await user.click(screen.getByRole("button", { name: "Refresh audit" }));
  await screen.findByText("1 of 1 findings");
  expect(screen.getByLabelText("Issue type")).toHaveValue("ALL");
  expect(
    within(screen.getByLabelText("Issue type"))
      .getAllByRole("option")
      .map((o) => o.textContent),
  ).toEqual(["All issue types", "TARGET_GROUP_UNKNOWN (1)"]);
});
