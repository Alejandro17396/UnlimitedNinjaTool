import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import { setLocale } from "./i18n";
import { MechanicalDiscovery, MechanicalWhy } from "./MechanicalDiscovery";
import { DiscoveryEvaluation } from "./DiscoveryEvaluation";
import {
  mechanicalApi,
  decodeMechanicalExplanation,
  type MechanicalExplanation,
  type MechanicalResponse,
  type MechanicalWitness,
  type Envelope,
} from "./mechanicalApi";
import type { DiscoverySession } from "./GuidedDiscovery";
import { useState } from "react";

it("restores shared CC references and atoms losslessly while retaining legacy responses", () => {
  const evidence = {
    policy: "cc-boost-unified-B-v8-20261009",
    score: 60,
    source: { atom: 0 },
  };
  const wire = {
    ...explanation,
    atoms: [{ entity_id: "ninja:test" }],
    cc_evidence: [evidence],
    witnesses: [{ ...witness, cc: { $cc_evidence: 0 } }],
  };
  const decoded = decodeMechanicalExplanation(
    wire as unknown as Parameters<typeof decodeMechanicalExplanation>[0],
  );
  expect(decoded.witnesses[0].cc).toEqual({
    ...evidence,
    source: { atom: { entity_id: "ninja:test" } },
  });
  expect(decoded).not.toHaveProperty("cc_evidence");
  expect(decodeMechanicalExplanation({ ...explanation, atoms: [] })).toEqual(
    explanation,
  );
});

vi.mock("./mechanicalApi", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./mechanicalApi")>()),
  mechanicalApi: { discover: vi.fn(), explain: vi.fn() },
}));
vi.mock("./GuidedDiscovery", () => ({
  GuidedDiscovery: () => <div>Legacy discovery model</div>,
}));
vi.mock("./GearDiscovery", () => ({
  GearDiscovery: () => <div>Complete set discovery</div>,
}));
vi.mock("./Media", () => ({ Media: () => null }));
const actor = {
  actor_id: "source",
  character_id: "ninja:shodai",
  team: "player",
  role: "SUPPORT",
  nature: "FIRE",
  gender: "MALE",
  combat_type: "NINJUTSU",
  character_group_ids: [],
  is_main_character: false,
  active: true,
  alive: true,
};
const witness: MechanicalWitness = {
  side: "SELF_ONLY",
  recipient: actor,
  recipient_name: "Shodai Hokage",
  equivalent_recipients: [],
  natures: ["FIRE", "EARTH", "THUNDER"],
  values: [
    {
      metric: "DEFENSIVE_DR_AIR",
      general_floor: 140,
      matchup_max: 140,
      band: "EXCEPTIONAL",
      normalization: null,
      state: "Scored",
    },
    {
      metric: "ANTI_CONTROL",
      general_floor: 70,
      matchup_max: 70,
      band: "HIGH",
      normalization: null,
      state: "Scored",
    },
  ],
  profiles: [
    {
      profile: "TANKING",
      band: "EXCEPTIONAL",
      primary_layer: "DR_AIR",
      breadth: "Specialist",
      layers: [
        {
          layer: "DR_AIR",
          band: "EXCEPTIONAL",
          components: ["DEFENSIVE_DR_AIR"],
          independent_strong_components: 1,
        },
      ],
    },
    {
      profile: "ANTI_CONTROL",
      band: "HIGH",
      primary_layer: "ANTI_CONTROL",
      breadth: "Specialist",
      layers: [
        {
          layer: "ANTI_CONTROL",
          band: "HIGH",
          components: ["ANTI_CONTROL"],
          independent_strong_components: 1,
        },
      ],
    },
  ],
  hp_survivability: 100,
  robustness: [],
  requirements: [],
};
const scope = {
  atk_def_reference: "CURRENT" as const,
  release_period: null,
  eligible_ninjas: 81,
  unknown_dates_excluded: 0,
  benchmark: "FULL_CATALOGUE" as const,
  reference_ninjas: 81,
  reference_period: null,
  reference_build_ms: 0,
};
const fulfillment = {
  minimum: "MODERATE" as const,
  required: 1,
  total: 1,
  present: 1,
  met: 1,
  requirements: [
    {
      side: "SELF_ONLY" as const,
      profile: "TANKING" as const,
      layer: null,
      band: "EXCEPTIONAL" as const,
      present: true,
      meets_minimum: true,
    },
  ],
};
const response: MechanicalResponse = {
  scope,
  release_years: [2023, 2025, 2026],
  model_version: "ninja-mechanical-discovery-v1",
  catalogue: "test",
  opponent_policy: "General",
  cards: [
    {
      entity: { id: "ninja:shodai", name: "Shodai Hokage" },
      role: "SUPPORT",
      stage: "AW2",
      portrait_id: null,
      witnesses: [witness],
      coherent_alternatives: 3,
      fulfillment,
      role_positions: [],
    },
  ],
  total: 1,
  evaluated: 81,
  omitted_current: [],
  reference_stage: "MAX",
  counted_contribution: "Static + Compatible setup",
  order_note: "Stable order",
  index_build_ms: 100,
  query_ms: 1,
};
const empty = { value: 0, parts: [] };
const selector = {
  side: "ENEMY",
  roles: [],
  natures: ["FIRE"],
  genders: [],
  combat_types: [],
  character_ids: [],
  character_group_ids: [],
};
const envelope: Envelope = {
  universe: {
    dimensions: ["All Natures"],
    logical_contexts: 6,
    equivalence_classes: 2,
    note: "Not probabilities",
  },
  recipient: actor,
  values: [
    {
      metric: "ANTI_CONTROL",
      general_floor: 0,
      matchup_max: 30,
      floor_scenarios: [0],
      maximum_scenarios: [1],
      positive_classes: 1,
    },
  ],
  scenarios: [
    {
      selectors_matched: [selector],
      members: 1,
      impact: {
        context: { recipient: actor, opponent: actor },
        mitigation: { dr_air: empty, final_damage: empty },
        amplification: { dr_air: empty, final_damage: empty },
        anti_control: empty,
        survivability: { hp: { value: 100, parts: [] } },
        attack_defense: { components: [] },
        excluded: [],
        robustness: [],
      },
    },
  ],
};
const explanation: MechanicalExplanation = {
  fulfillment,
  role_positions: [],
  scope,
  model_version: response.model_version,
  entity: response.cards[0].entity,
  stage: "AW2",
  witnesses: [witness],
  envelopes: [envelope],
  witness_indices: [0],
  matching_witness_indices: [0],
  populations: [],
  elapsed_ms: 1,
  projection_ms: 1,
  ally_resolution_ms: 1,
  real_recipient_contexts_examined: 480,
  contexts_projected: 12,
  scope_note: "No cross-layer sum",
  not_evaluated: [],
};
const session: DiscoverySession = {
  profiles: [],
  minBand: null,
  tier: null,
  stage: null,
  lens: null,
  kind: "NINJA",
  role: "ALL",
  page: 0,
  selected: null,
};
const props = {
  session,
  update: vi.fn(),
  onOpenInLibrary: vi.fn(),
  onAdvancedFilters: vi.fn(),
};
beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(mechanicalApi.discover).mockResolvedValue(response);
  vi.mocked(mechanicalApi.explain).mockResolvedValue(explanation);
});
afterEach(() => setLocale("en"));
it("translates discovery controls and bands without reevaluating the current query", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  await user.selectOptions(screen.getByLabelText("Role"), "VANGUARD");
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({ role: "VANGUARD" }),
    ),
  );
  const calls = vi.mocked(mechanicalApi.discover).mock.calls.length;
  act(() => setLocale("es"));
  expect(screen.getByLabelText("Rol")).toHaveValue("VANGUARD");
  expect(
    screen.getByRole("button", { name: "Alto o superior" }),
  ).toBeInTheDocument();
  expect(screen.getByRole("option", { name: "Catálogo completo" })).toHaveValue(
    "FULL_CATALOGUE",
  );
  expect(
    screen.getByRole("button", { name: "¿Por qué? Shodai Hokage" }),
  ).toBeInTheDocument();
  expect(mechanicalApi.discover).toHaveBeenCalledTimes(calls);
  act(() => setLocale("en"));
  expect(screen.getByLabelText("Role")).toHaveValue("VANGUARD");
  expect(mechanicalApi.discover).toHaveBeenCalledTimes(calls);
});
it("translates card notes, Refine and the open Why without changing evidence or invoking the engine again", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  await user.click(screen.getByRole("button", { name: "Why? Shodai Hokage" }));
  await screen.findByRole("article", { name: "Mechanical Why Shodai Hokage" });
  const calls = [
    vi.mocked(mechanicalApi.discover).mock.calls.length,
    vi.mocked(mechanicalApi.explain).mock.calls.length,
  ];
  const original = structuredClone(explanation);
  act(() => setLocale("es"));
  expect(screen.getAllByText(/Mejor con Fuego \/ Tierra \/ Rayo/)).toHaveLength(
    2,
  );
  expect(screen.getByText("Cómo se evalúa esta consulta")).toBeInTheDocument();
  expect(
    screen.getByRole("article", {
      name: "Explicación mecánica de Shodai Hokage",
    }),
  ).toBeVisible();
  expect(
    screen.getByRole("columnheader", { name: "Mínimo general" }),
  ).toBeInTheDocument();
  expect(
    screen.getByRole("columnheader", { name: "Máximo por enfrentamiento" }),
  ).toBeInTheDocument();
  expect(
    screen.getByLabelText("Caso de destinatario / naturaleza"),
  ).toHaveValue("0");
  expect(
    screen.getAllByText(/Propio ninja Tanqueo — Excepcional/),
  ).toHaveLength(2);
  expect(explanation).toEqual(original);
  act(() => setLocale("en"));
  expect(screen.getByLabelText("Recipient / Nature witness")).toHaveValue("0");
  expect([
    vi.mocked(mechanicalApi.discover).mock.calls.length,
    vi.mocked(mechanicalApi.explain).mock.calls.length,
  ]).toEqual(calls);
});

it("uses Current by default and carries Adjusted into results and lazy Why", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  expect(screen.getByLabelText("ATK/DEF reference")).toHaveValue("CURRENT");
  expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
    expect.objectContaining({ atk_def_reference: "CURRENT" }),
  );
  await user.click(screen.getByRole("button", { name: "Why? Shodai Hokage" }));
  await screen.findByRole("article", { name: "Mechanical Why Shodai Hokage" });
  const adjustedScope = { ...scope, atk_def_reference: "ADJUSTED_25" as const };
  vi.mocked(mechanicalApi.discover).mockResolvedValue({
    ...response,
    scope: adjustedScope,
  });
  vi.mocked(mechanicalApi.explain).mockResolvedValue({
    ...explanation,
    scope: adjustedScope,
  });
  await user.selectOptions(
    screen.getByLabelText("ATK/DEF reference"),
    "ADJUSTED_25",
  );
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({ atk_def_reference: "ADJUSTED_25" }),
    ),
  );
  expect(
    screen.queryByRole("article", { name: "Mechanical Why Shodai Hokage" }),
  ).not.toBeInTheDocument();
  await screen.findByText(/ATK\/DEF reference: Adjusted/);
  await user.click(screen.getByRole("button", { name: "Why? Shodai Hokage" }));
  await screen.findByRole("article", { name: "Mechanical Why Shodai Hokage" });
  expect(mechanicalApi.explain).toHaveBeenLastCalledWith(
    "ninja:shodai",
    "AW2",
    expect.objectContaining({ atk_def_reference: "ADJUSTED_25" }),
  );
  expect(screen.getAllByText(/ATK\/DEF reference: Adjusted/)).toHaveLength(2);
  vi.mocked(mechanicalApi.discover).mockResolvedValue(response);
  await user.selectOptions(
    screen.getByLabelText("ATK/DEF reference"),
    "CURRENT",
  );
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({ atk_def_reference: "CURRENT" }),
    ),
  );
  await waitFor(() =>
    expect(
      screen.queryByText(/ATK\/DEF reference: Adjusted/),
    ).not.toBeInTheDocument(),
  );
});
it("loads the mechanical model and waits for Why to request heavy evidence", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  expect(mechanicalApi.explain).not.toHaveBeenCalled();
  expect(screen.getByText(/Primary: DR\/AIR/)).toBeVisible();
  expect(screen.getByText("Self Tanking — Exceptional")).toBeVisible();
  expect(screen.getByText("Self Tanking — Exceptional")).toHaveClass(
    "gd-band",
    "gd-band-exceptional",
  );
  expect(screen.getByText(/Best with Fire \/ Earth \/ Thunder/)).toBeVisible();
  await user.click(screen.getByRole("button", { name: "Why? Shodai Hokage" }));
  expect(
    await screen.findByRole("article", {
      name: "Mechanical Why Shodai Hokage",
    }),
  ).toBeVisible();
  expect(mechanicalApi.explain).toHaveBeenCalledWith(
    "ninja:shodai",
    "AW2",
    expect.objectContaining({ profiles: ["TANKING"], impact: "ANY" }),
  );
  expect(screen.getByText(/Survivability: HP \+100/)).toBeVisible();
  expect(screen.getAllByText("Self Tanking — Exceptional")).toHaveLength(2);
});

it("shares the original minimum across profiles and retains Layer and Impact selections", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  await user.selectOptions(screen.getByLabelText("Layer"), "ATTACK_DEFENSE");
  await user.click(screen.getByRole("button", { name: "Very high or better" }));
  await user.click(screen.getByRole("button", { name: "Self + Allies" }));
  await user.click(screen.getByRole("checkbox", { name: "CC Application" }));
  await user.click(screen.getByRole("checkbox", { name: "Tanking" }));
  expect(screen.getByLabelText("Layer")).toBeDisabled();
  expect(screen.getByLabelText("Layer")).toHaveValue("ATTACK_DEFENSE");
  expect(screen.getByRole("button", { name: "Self + Allies" })).toBeEnabled();
  expect(screen.queryByText("Minimums by profile")).not.toBeInTheDocument();
  expect(
    screen.queryByLabelText("Minimum CC_APPLICATION"),
  ).not.toBeInTheDocument();
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({
        profiles: ["CC_APPLICATION"],
        min_band: "VERY_HIGH",
        impact: "SELF_AND_ALLIES",
        layer: "ATTACK_DEFENSE",
      }),
    ),
  );
  await user.click(screen.getByRole("checkbox", { name: "CC Boost" }));
  await user.click(screen.getByRole("checkbox", { name: "Damage" }));
  expect(screen.getByLabelText("Layer")).toBeEnabled();
  expect(screen.getByLabelText("Layer")).toHaveValue("ATTACK_DEFENSE");
  expect(screen.getByRole("combobox", { name: "Match" })).toHaveTextContent(
    "All (4)",
  );
  await user.click(screen.getByRole("button", { name: "High or better" }));
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({
        profiles: ["CC_APPLICATION", "CC_BOOST", "DAMAGE"],
        min_band: "HIGH",
      }),
    ),
  );
  for (const [request] of vi.mocked(mechanicalApi.discover).mock.calls)
    expect(request).not.toHaveProperty("profile_minimums");
  await user.click(screen.getByRole("button", { name: "Why? Shodai Hokage" }));
  await screen.findByRole("article", { name: "Mechanical Why Shodai Hokage" });
  expect(
    vi.mocked(mechanicalApi.explain).mock.lastCall?.[2],
  ).not.toHaveProperty("profile_minimums");
});

it("makes Layer irrelevant to Anti-Control without disabling its Impact", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  await user.click(screen.getByRole("checkbox", { name: "Anti-Control" }));
  await user.click(screen.getByRole("checkbox", { name: "Tanking" }));
  expect(screen.getByLabelText("Layer")).toBeDisabled();
  expect(screen.getByRole("button", { name: "Self + Allies" })).toBeEnabled();
});
it("offers Minor in the original common selector without hidden overrides when switching profiles", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  await user.click(screen.getByRole("button", { name: "Minor or better" }));
  await user.click(screen.getByRole("checkbox", { name: "CC Application" }));
  await user.click(screen.getByRole("checkbox", { name: "CC Boost" }));
  await user.click(
    screen.getByRole("checkbox", {
      name: "Include conditional CC Boost candidates (minimum not confirmed)",
    }),
  );
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({
        profiles: ["TANKING", "CC_APPLICATION", "CC_BOOST"],
        min_band: "MINOR",
        include_conditional_cc: true,
      }),
    ),
  );
  await user.click(screen.getByRole("button", { name: "Very high or better" }));
  await user.click(screen.getByRole("checkbox", { name: "CC Boost" }));
  await user.click(screen.getByRole("checkbox", { name: "Tanking" }));
  await user.click(screen.getByRole("checkbox", { name: "CC Boost" }));
  await user.click(screen.getByRole("checkbox", { name: "CC Application" }));
  expect(
    screen.getByRole("button", { name: "Very high or better" }),
  ).toHaveAttribute("aria-pressed", "true");
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({
        profiles: ["CC_BOOST"],
        min_band: "VERY_HIGH",
      }),
    ),
  );
  for (const [request] of vi.mocked(mechanicalApi.discover).mock.calls)
    expect(request).not.toHaveProperty("profile_minimums");
});

it("sends role, Current awakening, full AND and Self + Allies as explicit contracts", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  await user.click(screen.getByRole("checkbox", { name: "Anti-Control" }));
  await user.click(screen.getByRole("button", { name: "Self + Allies" }));
  await user.selectOptions(screen.getByLabelText("Role"), "SUPPORTER");
  await user.selectOptions(screen.getByLabelText("Stage"), "CURRENT");
  await user.click(screen.getByRole("button", { name: "High or better" }));
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith({
      profiles: ["TANKING", "ANTI_CONTROL"],
      impact: "SELF_AND_ALLIES",
      role: "SUPPORTER",
      stage: "CURRENT",
      min_band: "HIGH",
      layer: null,
      release_period: null,
      benchmark: "FULL_CATALOGUE",
      atk_def_reference: "CURRENT",
      match_count: null,
    }),
  );
});
it("drops late lazy explanation after changing the query", async () => {
  let resolve!: (e: MechanicalExplanation) => void;
  vi.mocked(mechanicalApi.explain).mockImplementation(
    () =>
      new Promise((r) => {
        resolve = r;
      }),
  );
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  await user.click(screen.getByRole("button", { name: "Why? Shodai Hokage" }));
  await user.click(screen.getByRole("button", { name: "High or better" }));
  resolve(explanation);
  await waitFor(() =>
    expect(
      screen.queryByRole("article", { name: "Mechanical Why Shodai Hokage" }),
    ).not.toBeInTheDocument(),
  );
});
it("offers one unified view with category-specific discovery and no model selector", async () => {
  const user = userEvent.setup();
  const { unmount } = render(<DiscoveryEvaluation {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  expect(
    screen.queryByRole("button", { name: "Mechanical Impact" }),
  ).not.toBeInTheDocument();
  expect(
    screen.queryByRole("button", { name: "Current Profiles" }),
  ).not.toBeInTheDocument();
  expect(screen.queryByText(/calibration is pending/)).not.toBeInTheDocument();
  unmount();
  vi.clearAllMocks();
  render(
    <DiscoveryEvaluation
      {...props}
      session={{ ...session, kind: "EQUIPMENT" }}
    />,
  );
  expect(mechanicalApi.discover).not.toHaveBeenCalled();
  expect(screen.getByText("Complete set discovery")).toBeVisible();
});
it("shows opponent alternatives and floors separately with provenance, not a probability", async () => {
  render(
    <MechanicalWhy e={explanation} profiles={["TANKING"]} onClose={vi.fn()} />,
  );
  expect(screen.getByText(/Coverage is not a probability/)).toBeVisible();
  expect(screen.getByText(/Scenario 1: Nature Fire/)).toBeVisible();
  const user = userEvent.setup();
  await user.click(screen.getByText("Floor / maximum / coverage proof"));
  expect(screen.getByText(/general 0 · matchup \+30/)).toBeVisible();
});

it("retains Ninja mechanical filters across gear navigation with a persistent kind selector", async () => {
  function Harness() {
    const [value, setValue] = useState(session);
    return (
      <DiscoveryEvaluation
        {...props}
        session={value}
        update={(patch) => setValue((prev) => ({ ...prev, ...patch }))}
      />
    );
  }
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  await user.selectOptions(screen.getByLabelText("Layer"), "DR_AIR");
  await user.click(screen.getByRole("button", { name: "High or better" }));
  const calls = vi.mocked(mechanicalApi.discover).mock.calls.length;
  await user.click(screen.getByRole("radio", { name: "Equipment" }));
  expect(screen.getByText("Complete set discovery")).toBeVisible();
  expect(screen.getByRole("radio", { name: "Ninjas" })).toBeVisible();
  expect(
    screen.queryByRole("button", { name: "Mechanical Impact" }),
  ).not.toBeInTheDocument();
  await user.click(screen.getByRole("radio", { name: "Accessories" }));
  await user.click(screen.getByRole("radio", { name: "Ninjas" }));
  expect(screen.getByRole("combobox", { name: "Layer" })).toHaveValue("DR_AIR");
  expect(
    screen.getByRole("button", { name: "High or better" }),
  ).toHaveAttribute("aria-pressed", "true");
  expect(mechanicalApi.discover).toHaveBeenCalledTimes(calls);
  expect(
    screen.getByLabelText("Band order, lowest to highest"),
  ).toHaveTextContent("Exceptional");
});

it("sends an explicit month period and benchmark and resets reference when choosing All time", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  await user.selectOptions(screen.getByLabelText("Release year"), "2025");
  await user.selectOptions(screen.getByLabelText("Release month"), "12");
  await user.selectOptions(
    screen.getByLabelText("Benchmark"),
    "SELECTED_PERIOD",
  );
  const now = new Date();
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({
        benchmark: "SELECTED_PERIOD",
        release_period: {
          from: { year: 2025, month: 12 },
          through: { year: now.getFullYear(), month: now.getMonth() + 1 },
        },
      }),
    ),
  );
  await user.selectOptions(screen.getByLabelText("Release year"), "ALL");
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({
        benchmark: "FULL_CATALOGUE",
        match_count: null,
        release_period: null,
      }),
    ),
  );
  expect(screen.getByLabelText("Release month")).toBeDisabled();
});

it("keeps both pages of thirteen results available in the separate list pane", async () => {
  vi.mocked(mechanicalApi.discover).mockResolvedValue({
    ...response,
    total: 13,
    cards: Array.from({ length: 13 }, (_, i) => ({
      ...response.cards[0],
      entity: { id: `ninja:${i}`, name: `Ninja ${i}` },
    })),
  });
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Ninja 0" });
  await user.click(screen.getByRole("button", { name: "Next" }));
  expect(screen.getByText("Page 2 / 2")).toBeVisible();
  expect(screen.getByRole("heading", { name: "Ninja 12" })).toBeVisible();
  expect(
    screen.queryByRole("heading", { name: "Ninja 0" }),
  ).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Previous" }));
  expect(screen.getByRole("heading", { name: "Ninja 0" })).toBeVisible();
});

it("offers dynamic match counts down to one, preserves All and resets impossible counts", async () => {
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  expect(screen.getByLabelText("Match")).toBeDisabled();
  await user.click(screen.getByRole("checkbox", { name: "Anti-Control" }));
  await user.click(screen.getByRole("button", { name: "Self + Allies" }));
  expect(screen.getByRole("option", { name: "All (4)" })).toBeInTheDocument();
  await user.selectOptions(screen.getByLabelText("Match"), "3");
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({ match_count: 3 }),
    ),
  );
  await user.selectOptions(screen.getByLabelText("Match"), "2");
  await user.selectOptions(screen.getByLabelText("Match"), "1");
  expect(
    screen.getByText(/All 4 contributions must exist; 1 must reach Moderate\+/),
  ).toBeVisible();
  await user.selectOptions(screen.getByLabelText("Match"), "3");
  await user.click(screen.getByRole("button", { name: "Self" }));
  expect(screen.getByLabelText("Match")).toHaveValue("ALL");
  await user.click(screen.getByRole("checkbox", { name: "Damage" }));
  await user.click(screen.getByRole("button", { name: "Self + Allies" }));
  expect(screen.getByRole("option", { name: "All (6)" })).toBeInTheDocument();
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({ match_count: null }),
    ),
  );
  await user.click(screen.getByRole("button", { name: "Very high or better" }));
  await waitFor(() =>
    expect(mechanicalApi.discover).toHaveBeenLastCalledWith(
      expect.objectContaining({ min_band: "VERY_HIGH" }),
    ),
  );
});

it("shows fulfillment, below-minimum contributions and comparable role context in cards and Why", async () => {
  const f = {
    ...fulfillment,
    minimum: "HIGH" as const,
    required: 1,
    total: 2,
    present: 2,
    met: 1,
    requirements: [
      fulfillment.requirements[0],
      {
        side: "SELF_ONLY" as const,
        profile: "ANTI_CONTROL" as const,
        layer: null,
        band: "MODERATE" as const,
        present: true,
        meets_minimum: false,
      },
    ],
  };
  const position = {
    side: "SELF_ONLY" as const,
    metric: "ANTI_CONTROL" as const,
    role: "SUPPORT",
    value: 70,
    rank_first: 1,
    rank_last: 1,
    total_candidates: 38,
  };
  vi.mocked(mechanicalApi.discover).mockResolvedValue({
    ...response,
    cards: [
      { ...response.cards[0], fulfillment: f, role_positions: [position] },
    ],
  });
  vi.mocked(mechanicalApi.explain).mockResolvedValue({
    ...explanation,
    fulfillment: f,
    role_positions: [position],
  });
  const user = userEvent.setup();
  render(<MechanicalDiscovery {...props} />);
  await screen.findByRole("heading", { name: "Shodai Hokage" });
  expect(
    screen.getByText("1/2 at High+ · 2/2 contributions present"),
  ).toBeVisible();
  expect(
    screen.getByText(/Below minimum: Self Anti-Control \(Moderate\)/),
  ).toBeVisible();
  await user.click(screen.getByRole("checkbox", { name: "Anti-Control" }));
  expect(
    await screen.findByText(/#1 \/ 38 Supports · Self Anti-Control/),
  ).toBeVisible();
  await user.click(screen.getByRole("button", { name: "Why? Shodai Hokage" }));
  await screen.findByRole("article", { name: "Mechanical Why Shodai Hokage" });
  expect(
    screen.getAllByText("1/2 at High+ · 2/2 contributions present"),
  ).toHaveLength(2);
  expect(screen.getAllByText(/#1 \/ 38 Supports/)).toHaveLength(2);
});
