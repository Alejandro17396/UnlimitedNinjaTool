import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { beforeEach, expect, it, vi } from "vitest";
import { GearDiscovery } from "./GearDiscovery";
import {
  emptyDiscoverySession,
  type DiscoverySession,
} from "./GuidedDiscovery";
import {
  gearApi,
  gearRequest,
  emptyGearSession,
  type GearCard,
  type GearExplanation,
} from "./gearApi";
import { setLocale } from "./i18n";

vi.mock("./gearApi", async (original) => ({
  ...(await original<typeof import("./gearApi")>()),
  gearApi: { discover: vi.fn(), explain: vi.fn() },
}));
vi.mock("./Media", () => ({ Media: () => null }));
const library = vi.fn();
const advanced = vi.fn();
const card: GearCard = {
  entity: { kind: "EQUIPMENT", id: "equipment_set:example", name: "Example" },
  stage: "R1",
  portrait_id: null,
  met: 1,
  total: 1,
  required: 1,
  wearer: "Compatible Ninja",
  nature: "NONE",
  requirements: [
    {
      profile: "TANKING",
      side: "WEARER",
      band: "EXCEPTIONAL",
      present: true,
      meets_minimum: true,
      layer: "DR_AIR",
      value: 60,
      normalization: null,
      distinct_states: 0,
      nonremovable_states: 0,
      provisional: false,
    },
  ],
};
const explanation: GearExplanation = {
  model: "complete-set-discovery-v1",
  catalogue: "test",
  card,
  values: [],
  layers: [],
  control_rate: 0,
  hp_survivability: 40,
  states: [],
  notes: [],
  numerical_evidence: {},
};
function Harness({ initial = emptyGearSession() }) {
  const [session, setSession] = useState<DiscoverySession>({
    ...emptyDiscoverySession(),
    gear: { EQUIPMENT: initial },
  });
  return (
    <GearDiscovery
      session={session}
      update={(patch) => setSession((s) => ({ ...s, ...patch }))}
      kind="EQUIPMENT"
      onOpenInLibrary={library}
      onAdvancedFilters={advanced}
    />
  );
}
beforeEach(() => {
  setLocale("en");
  vi.clearAllMocks();
  vi.mocked(gearApi.discover).mockResolvedValue({
    model: "test",
    catalogue: "test",
    kind: "EQUIPMENT",
    evaluated: 55,
    total: 1,
    cards: [card],
    unclassified_states: 0,
  });
  vi.mocked(gearApi.explain).mockResolvedValue(explanation);
});

it("omits dormant state destination and numerical layer from the engine request", () => {
  expect(
    gearRequest("EQUIPMENT", { ...emptyGearSession(), destination: "ENEMIES" }),
  ).not.toHaveProperty("state_destination");
  expect(
    gearRequest("ACCESSORY", {
      ...emptyGearSession(),
      profiles: ["ANTI_CONTROL"],
      layer: "FINAL_DAMAGE",
    }),
  ).toMatchObject({ kind: "ACCESSORY", layer: null });
});
it("has full MAX sets only and enables destination exclusively for state applications", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("heading", { name: "Example" });
  expect(screen.queryByLabelText("Stage")).not.toBeInTheDocument();
  expect(
    screen.queryByRole("checkbox", { name: "CC Application" }),
  ).not.toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Enemies" })).toBeDisabled();
  expect(gearApi.discover).toHaveBeenLastCalledWith(
    expect.not.objectContaining({ state_destination: expect.anything() }),
  );
  await user.click(screen.getByRole("checkbox", { name: "State Application" }));
  await user.click(screen.getByRole("button", { name: "Enemies" }));
  await waitFor(() =>
    expect(gearApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({
        profiles: ["TANKING", "STATE_APPLICATION"],
        state_destination: "ENEMIES",
      }),
    ),
  );
  await user.click(screen.getByRole("checkbox", { name: "State Application" }));
  await waitFor(() =>
    expect(gearApi.discover).toHaveBeenLastCalledWith(
      expect.not.objectContaining({ state_destination: expect.anything() }),
    ),
  );
  expect(screen.getByRole("button", { name: "Enemies" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
});
it("counts both state sides separately and clamps Match after profile changes", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("heading", { name: "Example" });
  await user.click(screen.getByRole("checkbox", { name: "State Application" }));
  await user.click(screen.getByRole("button", { name: "Both sides" }));
  expect(screen.getByLabelText("Match")).toHaveTextContent("All (3)");
  await user.selectOptions(screen.getByLabelText("Match"), "2");
  await user.click(screen.getByRole("checkbox", { name: "State Application" }));
  expect(screen.getByLabelText("Match")).toHaveValue("ALL");
});
it("explains the selected profile bands and routes Library links to the correct category", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("heading", { name: "Example" });
  expect(screen.getByText("Wearer · Tanking — Exceptional")).toBeVisible();
  await user.click(screen.getByRole("button", { name: "Why? Example" }));
  const why = await screen.findByRole("article", { name: "Why Example" });
  expect(
    within(why).getByText(/Maximum recorded refinement/),
  ).toHaveTextContent("R1");
  expect(gearApi.explain).toHaveBeenCalledWith(
    card.entity.id,
    expect.objectContaining({ kind: "EQUIPMENT", profiles: ["TANKING"] }),
  );
  await user.click(screen.getByRole("button", { name: "Open in Library →" }));
  expect(library).toHaveBeenCalledWith("Equipment", card.entity.id);
  await user.click(screen.getByRole("button", { name: "Advanced Filters →" }));
  expect(advanced).toHaveBeenCalledWith("Equipment");
});
it("ignores a stale Why response when the query changes", async () => {
  let resolve!: (value: GearExplanation) => void;
  vi.mocked(gearApi.explain).mockReturnValue(
    new Promise((r) => {
      resolve = r;
    }),
  );
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("heading", { name: "Example" });
  await user.click(screen.getByRole("button", { name: "Why? Example" }));
  await user.click(screen.getByRole("button", { name: "High or better" }));
  await act(async () => resolve(explanation));
  expect(
    screen.queryByRole("article", { name: "Why Example" }),
  ).not.toBeInTheDocument();
});
it("retains filters when changing language without querying again", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("heading", { name: "Example" });
  await user.selectOptions(screen.getByLabelText("Layer"), "FINAL_DAMAGE");
  const calls = vi.mocked(gearApi.discover).mock.calls.length;
  act(() => setLocale("es"));
  expect(
    screen.getByRole("heading", { name: "Descubrimiento guiado" }),
  ).toBeVisible();
  expect(screen.getByLabelText("Capa")).toHaveValue("FINAL_DAMAGE");
  expect(
    screen.getByRole("checkbox", { name: "Aplicación de estados" }),
  ).toBeVisible();
  expect(gearApi.discover).toHaveBeenCalledTimes(calls);
});
it("does not query an empty selection", async () => {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("heading", { name: "Example" });
  const calls = vi.mocked(gearApi.discover).mock.calls.length;
  await user.click(screen.getByRole("checkbox", { name: "Tanking" }));
  expect(screen.getByText("Select at least one profile.")).toBeVisible();
  expect(gearApi.discover).toHaveBeenCalledTimes(calls);
});
it("does not query an inactive category", () => {
  render(
    <GearDiscovery
      session={emptyDiscoverySession()}
      update={vi.fn()}
      kind="ACCESSORY"
      active={false}
      onOpenInLibrary={library}
      onAdvancedFilters={advanced}
    />,
  );
  expect(gearApi.discover).not.toHaveBeenCalled();
});
