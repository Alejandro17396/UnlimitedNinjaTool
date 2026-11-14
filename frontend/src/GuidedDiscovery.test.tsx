import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import { useCallback, useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App";
import { mechanicalFixture } from "./mechanicalImpactFixtures";
import {
  GuidedDiscovery,
  emptyDiscoverySession,
  type DiscoverySession,
} from "./GuidedDiscovery";
import type {
  ContributionView,
  DiscoveryCard,
  DiscoveryOptions,
  DiscoveryRequest,
  DiscoveryResponse,
  Explanation,
  ProfileView,
} from "./strategicApi";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));
vi.mock("./Media", () => ({
  Media: ({ name }: { name: string }) => <span>{name} portrait</span>,
}));
const mockInvoke = vi.mocked(invoke);

const options: DiscoveryOptions = {
  profiles: ["TANKING", "DAMAGE", "CONTROL", "ANTI_CONTROL"],
  min_bands: ["MODERATE", "HIGH"],
  default_min_band: "MODERATE",
  hybrid_min_band: "HIGH",
  tiers: ["GUARANTEED", "BASE", "POTENTIAL"],
  default_tier: "BASE",
  lenses: ["CARRIER", "ENABLER", "SUPPRESSOR"],
  stages: ["BASE", "CURRENT", "MAX"],
  default_stage: "MAX",
  kinds: ["NINJA", "EQUIPMENT", "ACCESSORY"],
};
const card = (over: Partial<DiscoveryCard> = {}): DiscoveryCard => ({
  entity: { kind: "NINJA", id: "ninja:hashirama", name: "Hashirama-Madara" },
  subtitle: "Assaulter · Taijutsu",
  stage: "AW1",
  stage_source: "MAX",
  selected: [{ profile: "TANKING", band: "VERY_HIGH" }],
  bottleneck: "VERY_HIGH",
  profiles: [
    {
      profile: "TANKING",
      band: "VERY_HIGH",
      shape: "SPECIALIST",
      peak_axis: "Defense",
      breadth_lift: false,
      peak_availability: "STATIC",
      selected: true,
    },
    {
      profile: "DAMAGE",
      band: "VERY_HIGH",
      shape: "SPECIALIST",
      peak_axis: "Damage Rate",
      breadth_lift: false,
      selected: false,
    },
    { profile: "CONTROL", band: "NONE", breadth_lift: false, selected: false },
    {
      profile: "ANTI_CONTROL",
      band: "MODERATE",
      breadth_lift: false,
      selected: false,
    },
  ],
  hybrid: { profiles: ["TANKING", "DAMAGE"], label: "Tanking / Damage hybrid" },
  highlights: [
    {
      kind: "RARE_CAPABILITY",
      profile: "TANKING",
      label: "Defense Shield",
      value: 60,
      band: "NONE",
    },
  ],
  not_evaluated: 2,
  ...over,
});
const response = (
  request: DiscoveryRequest,
  results: DiscoveryCard[],
  over: Partial<DiscoveryResponse> = {},
): DiscoveryResponse => ({
  catalogue: "pack@1+r9",
  kind: request.kind,
  stage: request.stage,
  min_band: request.min_band,
  counts: [
    { kind: "NINJA", matches: request.kind === "NINJA" ? results.length : 3 },
    { kind: "EQUIPMENT", matches: 7 },
    { kind: "ACCESSORY", matches: 5 },
  ],
  evaluated: 81,
  results,
  ...over,
});
const contribution = (
  over: Partial<ContributionView> = {},
): ContributionView => ({
  axis: "DEF",
  axis_label: "Defense",
  signal: "Physical Defense",
  value: 80,
  band: "VERY_HIGH",
  recipients: "Self",
  scope: "SELF",
  availability: "STATIC",
  unit: "Talent",
  population: "Ninjas · talent & awakenings · Defense to self · static",
  normalization: {
    outcome: "SCORED",
    n: 7,
    universe: 81,
    median: 30,
    raw_percentile: 0.93,
    shrunk_percentile: 0.85,
    ratio_to_median: 2.67,
    band_by_percentile: "VERY_HIGH",
    band_by_ratio: "EXCEPTIONAL",
    outlier: true,
  },
  parts: [
    { value: 80, unit: "Talent", source: "Increases own defense by 80%" },
  ],
  alternatives: 1,
  ...over,
});
const profileView = (over: Partial<ProfileView>): ProfileView => ({
  profile: "TANKING",
  band: "NONE",
  peak_band: "NONE",
  breadth_lift: false,
  axes: [],
  rare_capabilities: [],
  counters: [],
  categorical_counters: [],
  capabilities: [],
  penalties: [],
  unscored: [],
  channels: [],
  ...over,
});
const explanation: Explanation = {
  catalogue: "pack@1+r9",
  entity: { kind: "NINJA", id: "ninja:hashirama", name: "Hashirama-Madara" },
  subtitle: "Assaulter · Taijutsu",
  stage: "AW1",
  available_stages: ["BASE", "AW1"],
  tier: "BASE",
  hybrid: { profiles: ["TANKING", "DAMAGE"], label: "Tanking / Damage hybrid" },
  profiles: [
    profileView({
      profile: "TANKING",
      band: "VERY_HIGH",
      peak_band: "VERY_HIGH",
      peak_axis: "Defense",
      shape: { kind: "SPECIALIST", axes: ["Defense"] },
      axes: [
        {
          axis: "DEF",
          label: "Defense",
          band: "VERY_HIGH",
          contributions: [contribution()],
        },
      ],
      rare_capabilities: [
        contribution({
          axis: "SHIELD",
          axis_label: "Defense Shield",
          signal: "Physical Shield",
          value: 60,
          band: "NONE",
          recipients: "All allies including self; Roles: Vanguard",
          scope: "TEAM_QUALIFIED",
          availability: "FORMATION",
          normalization: {
            outcome: "RARE_CAPABILITY",
            n: 2,
            universe: 81,
            median: 65,
            raw_percentile: 0.25,
            outlier: false,
          },
        }),
      ],
      counters: [
        {
          contribution: contribution({
            axis: "RESIST_IGNORE_DEF",
            axis_label: "Resist Ignore Defense",
            signal: "Resistance to Ignore Defense",
            value: 40,
            band: "HIGH",
            recipients: "All allies including self",
            scope: "TEAM",
          }),
          coverage: {
            against: "Ignore Defense",
            rule: "nets point for point",
            entries: [
              {
                population: "Ninjas · talent · Ignore Defense to all allies",
                n: 9,
                neutralized: 8,
                fraction: 0.89,
                max_source: 45,
              },
            ],
          },
        },
      ],
      channels: [
        {
          channel: "DIRECT",
          band: "VERY_HIGH",
          axes: ["Defense"],
          unverified: [],
        },
        {
          channel: "PIERCE",
          band: "NONE",
          axes: [],
          unverified: ["Defense Shield"],
        },
      ],
    }),
    profileView({ profile: "DAMAGE", band: "VERY_HIGH" }),
    profileView({ profile: "CONTROL" }),
    profileView({ profile: "ANTI_CONTROL", band: "MODERATE" }),
  ],
  carrier: {
    context: "NINJA_TALENT",
    totals: [
      {
        stat: "Physical Defense",
        axis_label: "Defense",
        family: "TANKING",
        guaranteed: 115,
        best: 115,
        best_natures: [],
        parts: [
          {
            value: 80,
            recipients: "Self",
            scope: "SELF",
            availability: "STATIC",
            reach: "ALWAYS",
            natures: [],
            band: "VERY_HIGH",
            unit: "Talent",
          },
          {
            value: 35,
            recipients: "All allies including self",
            scope: "TEAM",
            availability: "STATIC",
            reach: "ALWAYS",
            natures: [],
            band: "MODERATE",
            unit: "Awakening AW1",
          },
        ],
      },
    ],
    not_added: [],
  },
  tempo: [
    contribution({ axis: "SPEED", axis_label: "Speed", signal: "Speed" }),
  ],
  not_evaluated: [
    {
      reason: "UNCOVERED_SOURCE_TEXT",
      location: "AW1",
      text: "Every 10% self hp loss increases damage",
    },
  ],
  outside_request: 3,
};

type Handler = (request: DiscoveryRequest) => DiscoveryResponse;
let discover: Handler;
let requests: DiscoveryRequest[];
let explains: unknown[];
let includeMechanical = false;
beforeEach(() => {
  requests = [];
  explains = [];
  includeMechanical = false;
  discover = (r) => response(r, [card()]);
  mockInvoke.mockReset();
  mockInvoke.mockImplementation(async (command, args) => {
    const a = args as Record<string, unknown> | undefined;
    if (command === "get_strategic_discovery_options") return options;
    if (command === "discover_mechanical_impact")
      return {
        total: 0,
        evaluated: 81,
        cards: [],
        release_years: [],
        omitted_current: [],
        order_note: "Stable order",
        scope: {
          eligible_ninjas: 81,
          unknown_dates_excluded: 0,
          benchmark: "FULL_CATALOGUE",
          reference_ninjas: 81,
          release_period: null,
          reference_period: null,
          atk_def_reference: "CURRENT",
          reference_build_ms: 0,
        },
      };
    if (command === "discover_strategic_profiles") {
      const request = a!.request as DiscoveryRequest;
      requests.push(request);
      return discover(request);
    }
    if (command === "explain_strategic_profile") {
      explains.push(a!.request);
      return includeMechanical
        ? { ...explanation, mechanical_impact: mechanicalFixture }
        : explanation;
    }
    if (command === "list_ninjas") return [];
    if (command === "list_equipment_sets") return [];
    if (command === "list_accessory_sets") return [];
    if (command === "list_collections") return [];
    if (command === "get_ninja_filter_options")
      return { stats: [], targets: [], awakenings: [], roles: [], combats: [] };
    throw new Error(`unexpected ${command}`);
  });
});

function Harness({
  initial,
  onLibrary = () => {},
  onAdvanced = () => {},
}: {
  initial?: Partial<DiscoverySession>;
  onLibrary?: (category: string, id: string) => void;
  onAdvanced?: (category: string) => void;
}) {
  const [session, setSession] = useState<DiscoverySession>(() => ({
    ...emptyDiscoverySession(),
    ...initial,
  }));
  const update = useCallback(
    (patch: Partial<DiscoverySession>) =>
      setSession((s) => ({ ...s, ...patch })),
    [],
  );
  return (
    <GuidedDiscovery
      session={session}
      update={update}
      onOpenInLibrary={onLibrary}
      onAdvancedFilters={onAdvanced}
    />
  );
}
const last = () => requests[requests.length - 1];
const chip = (name: RegExp) => screen.getByRole("button", { name });
async function start() {
  const user = userEvent.setup();
  render(<Harness />);
  await screen.findByRole("button", { name: /Tanking/ });
  return user;
}

describe("Guided Discovery", () => {
  it("loads mechanical evidence only after Why is opened", async () => {
    includeMechanical = true;
    const user = await start();
    await user.click(chip(/Tanking/));
    await screen.findByText("Hashirama-Madara");
    expect(explains).toHaveLength(0);
    expect(
      screen.queryByRole("region", { name: "Mechanical Impact" }),
    ).toBeNull();
    await user.click(
      screen.getByRole("button", { name: "Why is Hashirama-Madara listed?" }),
    );
    expect(
      await screen.findByRole("region", { name: "Mechanical Impact" }),
    ).toBeVisible();
    expect(explains).toHaveLength(1);
  });

  it("sends a source role restriction only for Ninja and preserves legacy Contribution names", async () => {
    const user = await start();
    await user.click(chip(/Tanking/));
    await screen.findByText("Hashirama-Madara");
    await user.click(
      within(
        screen.getByRole("radiogroup", { name: "Role of result" }),
      ).getByRole("radio", { name: "Supporter" }),
    );
    await waitFor(() => expect(last().role).toBe("SUPPORTER"));
    expect(
      screen.getByRole("radio", { name: "Formation-aware" }),
    ).toBeVisible();
    await user.click(screen.getByRole("radio", { name: /Equipment · 7/ }));
    await waitFor(() => expect(last().kind).toBe("EQUIPMENT"));
    expect(last().role).toBeUndefined();
    expect(
      screen.queryByRole("radiogroup", { name: "Role of result" }),
    ).toBeNull();
  });
  it("asks for a profile before querying", async () => {
    await start();
    expect(
      screen.getByText("Choose one or more profiles to start."),
    ).toBeVisible();
    expect(requests).toHaveLength(0);
    // Tempo is never a profile chip.
    expect(screen.queryByRole("button", { name: /Tempo/ })).toBeNull();
  });

  it("selects and deselects chips and queries with the engine defaults (AND)", async () => {
    const user = await start();
    await user.click(chip(/Tanking/));
    await screen.findByText("Hashirama-Madara");
    expect(last()).toEqual({
      profiles: ["TANKING"],
      min_band: "MODERATE",
      tier: "BASE",
      lens: null,
      stage: "MAX",
      kind: "NINJA",
    });
    expect(chip(/Tanking/)).toHaveAttribute("aria-pressed", "true");
    await user.click(chip(/Damage/));
    await waitFor(() => expect(last().profiles).toEqual(["TANKING", "DAMAGE"]));
    expect(
      await screen.findByText(
        /reach Tanking and Damage \(Moderate or better\)/,
      ),
    ).toBeVisible();
    await user.click(chip(/Tanking/));
    await waitFor(() => expect(last().profiles).toEqual(["DAMAGE"]));
    expect(chip(/Tanking/)).toHaveAttribute("aria-pressed", "false");
    await user.click(chip(/Damage/));
    expect(
      await screen.findByText("Choose one or more profiles to start."),
    ).toBeVisible();
  });

  it("explains Control dealers and supports and sends the declarative query", async () => {
    const user = await start();
    expect(chip(/^Control$/).getAttribute("title")).toMatch(
      /Discover real CC dealers and compatible supports/,
    );
    await user.click(chip(/^Control$/));
    expect(screen.getByLabelText("Control function")).toBeVisible();
    await waitFor(() => expect(last().control?.function).toBe("ALL"));
    await user.selectOptions(
      screen.getByLabelText("Control function"),
      "DEALER",
    );
    await waitFor(() => expect(last().control?.function).toBe("DEALER"));
  });

  it("sends Moderate/High, stage, contribution tier, point of view and kind", async () => {
    const user = await start();
    await user.click(chip(/Tanking/));
    await screen.findByText("Hashirama-Madara");
    await user.click(screen.getByRole("radio", { name: "High or better" }));
    await waitFor(() => expect(last().min_band).toBe("HIGH"));
    await user.click(screen.getByRole("radio", { name: "Base" }));
    await waitFor(() => expect(last().stage).toBe("BASE"));
    await user.click(screen.getByRole("radio", { name: "Potential" }));
    await waitFor(() => expect(last().tier).toBe("POTENTIAL"));
    // The two "Base" concepts are named differently: the tier is Formation-aware.
    expect(
      screen.getByRole("radio", { name: "Formation-aware" }),
    ).toBeVisible();
    await user.click(screen.getByRole("radio", { name: "Carrier" }));
    await waitFor(() => expect(last().lens).toBe("CARRIER"));
    await user.click(
      within(
        screen.getByRole("radiogroup", { name: "Point of view" }),
      ).getByRole("radio", { name: "All" }),
    );
    await waitFor(() => expect(last().lens).toBeNull());
    await user.click(screen.getByRole("radio", { name: /Equipment · 7/ }));
    await waitFor(() => expect(last().kind).toBe("EQUIPMENT"));
  });

  it("shows cards with bands, shape, hybrid and rare badges, without every stat", async () => {
    const user = await start();
    await user.click(chip(/Tanking/));
    const item = (await screen.findByText("Hashirama-Madara")).closest("li")!;
    const c = within(item);
    expect(c.getByText("Tanking · Very High")).toBeVisible();
    expect(c.getByText("Specialist · Defense")).toBeVisible();
    expect(c.getByText("Tanking / Damage hybrid")).toBeVisible();
    expect(c.getByText("Rare: Defense Shield")).toBeVisible();
    expect(
      c.getByText(/Damage Very High · Anti-Control Moderate/),
    ).toBeVisible();
    expect(c.queryByText(/Control —/)).toBeNull();
    expect(c.getByText("2 text lines not evaluated")).toBeVisible();
  });

  it("renders an empty state instead of zero-valued results", async () => {
    discover = (r) => response(r, []);
    const user = await start();
    await user.click(chip(/Anti-Control/));
    expect(
      await screen.findByText(
        "No Ninjas reach Anti-Control at Moderate or better.",
      ),
    ).toBeVisible();
    expect(screen.queryByRole("button", { name: /Why is/ })).toBeNull();
  });

  it("explains Current: unsupported kinds, missing and ambiguous Ninjas", async () => {
    discover = (r) =>
      r.kind === "NINJA"
        ? response(r, [card({ stage: "BASE", stage_source: "SAVED_BUILD" })], {
            current: {
              kind_supported: true,
              resolved: 1,
              missing: [{ id: "n:2", name: "Kurotsuchi" }],
              ambiguous: [
                { id: "n:3", name: "Jigen", stages: ["BASE", "AW1"] },
              ],
              unavailable: [],
            },
          })
        : response(r, [], {
            current: {
              kind_supported: false,
              resolved: 0,
              missing: [],
              ambiguous: [],
              unavailable: [],
            },
          });
    const user = await start();
    await user.click(chip(/Tanking/));
    await screen.findByText("Hashirama-Madara");
    await user.click(screen.getByRole("radio", { name: "Current" }));
    expect(
      await screen.findByText(/1 Ninjas evaluated at their saved awakening/),
    ).toBeVisible();
    expect(
      screen.getByText("1 without a saved build (not listed)"),
    ).toBeVisible();
    expect(
      screen.getByText(/1 with saved builds at different awakenings/),
    ).toBeVisible();
    expect(screen.getByText(/BASE · from saved builds/)).toBeVisible();
    await user.click(screen.getByRole("radio", { name: /Equipment/ }));
    expect(
      await screen.findByText(
        "Equipment have no stored current stage. Choose Base or Max.",
      ),
    ).toBeVisible();
  });

  it("opens and closes Why? with counters, rare capabilities, carrier and not-evaluated apart", async () => {
    const library = vi.fn();
    const user = userEvent.setup();
    render(<Harness onLibrary={library} />);
    await user.click(await screen.findByRole("button", { name: /Tanking/ }));
    await user.click(
      await screen.findByRole("button", {
        name: "Why is Hashirama-Madara listed?",
      }),
    );
    const panel = await screen.findByRole("article", { name: "Why?" });
    expect(explains[0]).toEqual({
      id: "ninja:hashirama",
      stage: "AW1",
      tier: "BASE",
      lens: null,
      reference_stage: "MAX",
    });
    const p = within(panel);
    expect(p.getByRole("heading", { name: "Hashirama-Madara" })).toBeVisible();
    // The axis, its contribution and how it compares.
    const axis = p.getByRole("region", { name: "Defense" });
    expect(within(axis).getByText("+80")).toBeVisible();
    expect(within(axis).getByText(/7 of 81 units have it/)).toBeInTheDocument();
    // Rare capabilities and counters are separate blocks, not axes.
    expect(p.getByText("Rare capabilities (1)")).toBeVisible();
    expect(p.getByText("Counters (1)")).toBeVisible();
    expect(
      p.queryByRole("region", { name: "Resist Ignore Defense" }),
    ).toBeNull();
    expect(
      p.getByText(
        /Neutralizes 8 of 9 sources · Ninjas · talent · Ignore Defense/,
      ),
    ).toBeVisible();
    // Channels keep unverified axes as unverified.
    expect(p.getByText(/Unverified: Defense Shield/)).toBeInTheDocument();
    // Carrier totals with their breakdown.
    expect(p.getByText(/Physical Defense \+115/)).toBeInTheDocument();
    expect(p.getByText(/\+35 · All allies including self/)).toBeInTheDocument();
    expect(p.getByText("Not evaluated (1)")).toBeInTheDocument();
    expect(p.getByText("Tempo (secondary)")).toBeInTheDocument();
    await user.click(p.getByRole("button", { name: "Open in Library" }));
    expect(library).toHaveBeenCalledWith("Ninjas", "ninja:hashirama");
    await user.click(p.getByRole("button", { name: "Close" }));
    expect(screen.queryByRole("article", { name: "Why?" })).toBeNull();
  });

  it("asks Why? again with the lens and opens the carrier block for Carrier", async () => {
    const user = await start();
    await user.click(chip(/Tanking/));
    await user.click(
      await screen.findByRole("button", {
        name: "Why is Hashirama-Madara listed?",
      }),
    );
    await screen.findByRole("article", { name: "Why?" });
    await user.click(screen.getByRole("radio", { name: "Carrier" }));
    await waitFor(() =>
      expect(explains[explains.length - 1]).toMatchObject({ lens: "CARRIER" }),
    );
  });

  it("renders backend errors with a retry", async () => {
    let fail = true;
    discover = (r) => {
      if (fail) throw { code: "INVALID_DATA", message: "boom" };
      return response(r, [card()]);
    };
    const user = await start();
    await user.click(chip(/Tanking/));
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("Guided Discovery could not be computed.");
    fail = false;
    await user.click(within(alert).getByRole("button", { name: "Retry" }));
    expect(await screen.findByText("Hashirama-Madara")).toBeVisible();
  });

  it("links to the Library's Advanced filters for the current kind", async () => {
    const advanced = vi.fn();
    const user = userEvent.setup();
    render(<Harness onAdvanced={advanced} />);
    await user.click(
      await screen.findByRole("button", { name: /Use Advanced filters/ }),
    );
    expect(advanced).toHaveBeenCalledWith("Ninjas");
  });
});

describe("Guided Discovery in the application", () => {
  it("lives in the Library group and keeps Advanced filters and Collections reachable", async () => {
    const user = userEvent.setup();
    render(<App />);
    const library = screen.getByRole("navigation", { name: "LIBRARY" });
    // From a Library list to Guided Discovery and back.
    await user.click(
      await screen.findByRole("button", { name: /Try Guided Discovery/ }),
    );
    expect(
      await screen.findByRole("heading", { name: "Guided Discovery" }),
    ).toBeVisible();
    await user.selectOptions(screen.getByLabelText("Layer"), "DR_AIR");
    await user.click(
      screen.getByRole("button", { name: /Advanced Filters →/ }),
    );
    expect(
      await screen.findByRole("button", { name: "Advanced filters" }),
    ).toBeVisible();
    // The discovery filters survive leaving and remounting the view.
    const before = requests.length;
    await user.click(
      within(library).getByRole("button", { name: /Guided Discovery/ }),
    );
    expect(screen.getByLabelText("Layer")).toHaveValue("DR_AIR");
    expect(requests.length).toBe(before);
    expect(
      within(library).getByRole("button", { name: /Collections/ }),
    ).toBeVisible();
  });
});
