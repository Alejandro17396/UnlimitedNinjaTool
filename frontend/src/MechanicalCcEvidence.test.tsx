import { render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { MechanicalCcEvidence } from "./MechanicalCcEvidence";
import type { CcAssessment, MechanicalCcContext } from "./mechanicalApi";

const language = vi.hoisted(() => ({ value: "en" as "en" | "es" }));
vi.mock("./i18n", async (original) => ({
  ...(await original<typeof import("./i18n")>()),
  get locale() {
    return language.value;
  },
}));
vi.mock("./ControlDiscovery", async (original) => ({
  ...(await original<typeof import("./ControlDiscovery")>()),
  ControlSummary: () => <div>Detailed declarative evidence</div>,
}));
const report = {
  dealer: true,
  support: true,
  applications: [],
  units: [],
  contributions: [],
  opening_modifiers: [],
  role: "SUPPORT",
  supporter_speed_advantage: true,
  agility: { value: 46000, growth: 46 },
  paired_dealer: null,
  nature: "WATER",
  protections: [],
  counters: {},
};
const cc: MechanicalCcContext = {
  policy: "pending",
  source_nature: "WATER",
  application: report,
  boost: null,
  boost_present: false,
  recipient_applications: [],
  boost_points: null,
  own_rates: [
    {
      effect_id: "effect:rate",
      action_index: 0,
      status_id: "status:wind_bound",
      base_points: 90,
      own_points: 10,
      nominal_points: 100,
      contributions: [],
    },
  ],
};
afterEach(() => {
  language.value = "en";
});
const assessment: CcAssessment = {
  policy: "cc-boost-unified-B-v8-20261009",
  score: 60.125,
  band: "HIGH",
  confidence: "NORMAL",
  percentile: 0.75,
  tail_percentile: 0.75,
  boundary_distance: 0.005,
  stability_percentile: 0.7,
  components: { magnitude: 0.7, coverage: 0.3, availability: 1 },
  contributions: { magnitude: 45.5, coverage: 7.5, availability: 10 },
  effective_weights: { magnitude: 0.65, coverage: 0.25, availability: 0.1 },
  reference_n: 34,
  reference_stage: "MAX",
  reference_scores: { n: 34, median: 55, q1: 40, q3: 60, iqr: 20 },
  reference_components: {
    growth: { n: 47, median: 39, q1: 35, q3: 43, iqr: 8 },
    "role_growth:SUPPORT": { n: 29, median: 40, q1: 36, q3: 44, iqr: 8 },
  },
  witness: {
    source_nature: "WATER",
    role: "SUPPORT",
    values: { magnitude: 30, growth: 40 },
    evidence: {
      mechanism: "ALLY_CONTROL_RATE_UP",
      targets: [{ side: "ALLY", selection: "ALL", natures: ["WATER"] }],
    },
  },
};
it("shows actual adaptive score, weighted components, reference and conditional evidence independently", () => {
  render(
    <MechanicalCcEvidence
      cc={{
        ...cc,
        boost_present: true,
        boost: report,
        boost_assessment: assessment,
        boost_feasibility: {
          state: "CONDITIONAL",
          reason: "ENEMY_COMPOSITION_NOT_GUARANTEED",
        },
      }}
      profiles={["CC_BOOST"]}
      details
    />,
  );
  expect(screen.getByText(/Score 60.13/)).toHaveTextContent("High");
  expect(screen.getByText("High")).toHaveClass("gd-band", "gd-band-high");
  expect(screen.getByText(/Reference MAX.*n=34/)).toBeVisible();
  expect(screen.getByRole("cell", { name: "65.00%" })).toBeVisible();
  expect(
    screen.getByRole("cell", { name: "40.0000 / 29" }),
  ).toBeInTheDocument();
  expect(
    screen.queryByRole("cell", { name: "39.0000 / 47" }),
  ).not.toBeInTheDocument();
  expect(screen.getByText(/CONDITIONAL/)).toBeVisible();
  expect(screen.getByText(/Near a statistical band boundary/)).toBeVisible();
  expect(screen.queryByText(/Calibration pending/)).not.toBeInTheDocument();
});
it("translates scores and references while preserving the CONFIRMED proof state", () => {
  language.value = "es";
  render(
    <MechanicalCcEvidence
      cc={{
        ...cc,
        boost_present: true,
        boost: report,
        boost_assessment: assessment,
        boost_feasibility: {
          state: "CONFIRMED",
          reason: "STRUCTURAL_ENEMY_RATE_OVERLAP",
        },
      }}
      profiles={["CC_BOOST"]}
      details
    />,
  );
  expect(screen.getByText(/Score 60.13/)).toHaveTextContent("Alto");
  expect(screen.getByText("Alto")).toHaveClass("gd-band", "gd-band-high");
  expect(screen.getByText(/Referencia MAX.*n=34/)).toBeVisible();
  expect(
    screen.getByRole("columnheader", { name: "Aporte al Score" }),
  ).toBeVisible();
  expect(screen.getByText(/CONFIRMED/)).toBeVisible();
});
it("shows a documented ranked resistance reduction without a universal +5 rate claim", () => {
  const evidence: MechanicalCcContext = {
    ...cc,
    own_rates: [],
    boost_points: 0,
    boost_present: true,
    boost: {
      ...report,
      paired_dealer: { id: "ninja:shika", name: "Shikamaru Nara" },
    },
    documented_boosts: [
      {
        stat_id: "stat:control_resistance",
        points: 5,
        target: {
          side: "ENEMY",
          selection: "HIGHEST",
          quantity: 1,
          ranking_key: "stat:control_resistance",
        },
        source_text:
          "Decreases the highest control resistance enemy's control resistance by 5%.",
        source_locator: "talent.documented_mechanics_json/0",
        message_link: null,
        stage_origin: "BASE",
        tie_policy: "UNKNOWN",
      },
    ],
  };
  render(
    <MechanicalCcEvidence cc={evidence} profiles={["CC_BOOST"]} details />,
  );
  expect(
    screen.getByText(/Documented restricted offensive boost/),
  ).toHaveTextContent("−5 CC Resistance");
  expect(
    screen.getByText(/no universal own or allied Control Rate increase/),
  ).toBeVisible();
  expect(screen.queryByText(/90.*5 = 95/)).not.toBeInTheDocument();
});
it("keeps nominal own points separate from DIRECT and reports missing assessment evidence", () => {
  render(<MechanicalCcEvidence cc={cc} profiles={["CC_APPLICATION"]} />);
  expect(screen.getByText(/Base 90.*10 = 100/)).toHaveTextContent(
    "not final success probability",
  );
  expect(
    screen.getByText(/DIRECT applications receive no Control Rate increase/),
  ).toBeVisible();
  expect(screen.getByText(/Insufficient declarative evidence/)).toBeVisible();
});
it("explains controllable ally Nature, actual recipient stage and contextual conditions in Spanish", () => {
  language.value = "es";
  const paired: MechanicalCcContext = {
    ...cc,
    boost_points: 25,
    boost_present: true,
    receiver_stage: "AW1",
    boost: {
      ...report,
      paired_dealer: {
        id: "ninja:shika",
        name: "Shikamaru Nara",
      },
      contributions: [
        {
          compatibility: "APPLICABLE",
          opening: true,
          atom: {
            unit: { unit: "NINJA", ability: { kind: "TALENT" } },
            stage: "BASE",
            signal: { type: "STAT" },
            recipients: {
              selector: { side: "ALLY", selection: "ALL", natures: ["WATER"] },
              carrier: { reach: "NO" },
            },
            availability: {
              level: "STATIC",
              trigger: "ALWAYS",
              resolution_timing: "IMMEDIATE",
              lifetime: { type: "WHILE_SOURCE_ACTIVE" },
            },
            provenance: { effect_id: "effect:aura", action_index: 0 },
          },
        },
      ],
    },
  };
  render(<MechanicalCcEvidence cc={paired} profiles={["CC_BOOST"]} />);
  expect(screen.getByText(/Shikamaru Nara.*AW1/)).toBeVisible();
  expect(
    screen.getByText(/naturaleza aliada es una elección de configuración/),
  ).toBeVisible();
  expect(screen.getByText(/no una bonificación ya activa/)).toBeVisible();
  expect(screen.queryByText(/Capacidad propia/)).not.toBeInTheDocument();
});
