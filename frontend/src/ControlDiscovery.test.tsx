import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  ControlFilters,
  ControlSummary,
  applicationText,
  controlTarget,
} from "./ControlDiscovery";
import type {
  ControlApplication,
  ControlAtom,
  ControlReport,
} from "./controlTypes";
const language = vi.hoisted(() => ({ value: "en" as "en" | "es" }));
vi.mock("./i18n", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./i18n")>()),
  get locale() {
    return language.value;
  },
}));

function atom(): ControlAtom {
  return {
    unit: {
      unit: "NINJA",
      ability: { kind: "SKILL", skill_id: "skill:published" },
    },
    stage: "BASE",
    signal: { type: "STATUS" },
    recipients: {
      selector: { side: "ENEMY", selection: "ALL" },
      carrier: { reach: "NO" },
    },
    availability: {
      level: "EVENT",
      trigger: "ON_SKILL",
      resolution_timing: "IMMEDIATE",
      lifetime: { type: "TIMED", duration_rounds: 2 },
    },
    provenance: { effect_id: "effect:first", action_index: 0 },
  };
}
function app(over: Partial<ControlApplication> = {}): ControlApplication {
  return {
    status_id: "status:wind_bound",
    status_name: "Wind Bound",
    function: "TURN_LOSS",
    removal_policy: "UNCLEANSABLE",
    target: { side: "ENEMY", selection: "ALL" },
    duration_rounds: 2,
    atom: atom(),
    choice_group: null,
    attempt: {
      application: { type: "RATE_BASED", base_points: 90 },
      attempt_scope: "PER_TARGET_PER_STATUS_INDEPENDENT",
      variant: "SPECIAL",
      stage_origin: "BASE",
      evidence: [],
    },
    mechanics: [],
    ...over,
  };
}
function report(over: Partial<ControlReport> = {}): ControlReport {
  return {
    dealer: true,
    support: true,
    applications: [app()],
    units: [
      {
        unit: "SKILL:published",
        attempts_without_proc: 1,
        possible_attempts: 1,
        global_attempts: 1,
        persistent_global_attempts: 1,
        choice_groups: 0,
      },
    ],
    contributions: [],
    opening_modifiers: [],
    role: "SUPPORT",
    supporter_speed_advantage: true,
    agility: { value: 1000, growth: 20 },
    paired_dealer: null,
    nature: null,
    protections: [],
    counters: {},
    ...over,
  };
}
afterEach(() => {
  language.value = "en";
});
describe("Control declarative presentation", () => {
  it("keeps legacy UNKNOWN chance unconfirmed rather than presenting a proc", () => {
    const legacy = app({
      attempt: {
        ...app().attempt,
        application: {
          type: "UNKNOWN",
          reason: "Legacy mechanism is not confirmed",
        },
      },
      atom: { ...atom(), availability: { ...atom().availability, chance: 90 } },
    });
    render(
      <ControlSummary report={report({ applications: [legacy] })} details />,
    );
    expect(
      screen.getByText(/Legacy recorded chance 90; meaning unconfirmed/),
    ).toBeVisible();
    expect(
      screen.queryByText(/90% chance of this attempt/),
    ).not.toBeInTheDocument();
  });
  it("shows mechanical function, base points, cleanup and separate opening evidence", () => {
    render(<ControlSummary report={report()} details />);
    expect(screen.getByText(/Wind Bound: base 90 points/)).toHaveTextContent(
      "cannot be cleansed",
    );
    expect(screen.getByText(/Wind Bound: base 90 points/)).toHaveTextContent(
      "prevents acting",
    );
    expect(screen.getByText(/Agility sheet/)).toHaveTextContent("1000");
    expect(screen.getByText(/not a promise to act first/)).toBeVisible();
    expect(
      screen.getByText(/Non-cleansable does not mean irresistible/),
    ).toBeVisible();
    expect(screen.queryByText(/base 180/)).not.toBeInTheDocument();
  });
  it("shows OR exclusivity, independent groups and keeps variants explicit", () => {
    const first = app({
      attempt: {
        ...app().attempt,
        variant: "PUBLISHED_UNSPECIFIED",
        choice: { group_id: "or1", alternative_id: "wind" },
      },
    });
    const second = app({
      status_name: "Seal",
      status_id: "status:seal",
      function: "FORCE_NORMAL",
      atom: { ...atom(), provenance: { effect_id: "second", action_index: 0 } },
      attempt: {
        ...first.attempt,
        choice: { group_id: "or1", alternative_id: "seal" },
      },
    });
    render(
      <ControlSummary
        report={report({
          applications: [first, second],
          units: [
            {
              unit: "SKILL:published",
              attempts_without_proc: 1,
              possible_attempts: 1,
              global_attempts: 1,
              persistent_global_attempts: 1,
              choice_groups: 1,
            },
          ],
        })}
        details
      />,
    );
    expect(screen.getByText("One OR alternative per use")).toBeVisible();
    expect(
      screen.getAllByText(/Published ability; Normal\/Special unspecified/),
    ).toHaveLength(2);
    expect(
      screen.getByText(/different OR groups are independent/),
    ).toBeVisible();
  });
  it("describes one 35% additional direct attempt without fabricating base 100", () => {
    const extra = app({
      status_name: "Charm",
      attempt: {
        ...app().attempt,
        application: { type: "DIRECT" },
        variant: "NORMAL",
        target_context: { exclude_selected_by: "first" },
      },
      atom: {
        ...atom(),
        availability: {
          ...atom().availability,
          chance: 35,
          chance_scope: "PER_ACTIVATION",
        },
      },
    });
    render(
      <ControlSummary
        report={report({
          applications: [extra],
          role: "ASSAULTER",
          supporter_speed_advantage: false,
        })}
        details
      />,
    );
    expect(
      screen.getByText(
        /35% chance of this attempt per skill use; applied once/,
      ),
    ).toBeVisible();
    expect(screen.getByText(/Charm: direct application/)).toBeVisible();
    expect(screen.getByText(/ASSAULTER: remains a real dealer/)).toBeVisible();
    expect(
      screen.queryByText(/base 100/, { selector: "div p:first-child" }),
    ).not.toBeInTheDocument();
  });
  it("support-only and DIRECT incompatibility remain readable", () => {
    render(
      <ControlSummary
        report={report({
          dealer: false,
          applications: [],
          units: [],
          contributions: [
            {
              atom: {
                ...atom(),
                value: 30,
                signal: {
                  type: "STAT",
                  stat_id: "stat:control_rate",
                  operation: "ADD_PERCENT_POINTS",
                },
                recipients: {
                  selector: {
                    side: "ALLY",
                    selection: "ALL",
                    natures: ["WATER"],
                  },
                  carrier: { reach: "NATURES", natures: ["WATER"] },
                },
              },
              opening: true,
              compatibility: "DIRECT_ONLY",
            },
          ],
        })}
        details
      />,
    );
    expect(screen.getByText(/No own CC application/)).toBeVisible();
    expect(screen.getByText(/DIRECT-only dealer/)).toBeVisible();
    expect(screen.getByText(/control rate \+30/)).toBeVisible();
  });
  it("selectors retain rank and restrictions instead of pretending global coverage", () => {
    expect(
      controlTarget({
        side: "ENEMY",
        selection: "HIGHEST",
        quantity: 1,
        ranking_key: "stat:control_resistance",
      }),
    ).toContain("1 enemies with highest stat:control_resistance");
    expect(
      controlTarget({ side: "ENEMY", selection: "ALL", roles: ["ASSAULTER"] }),
    ).toContain("Assaulter");
    expect(applicationText(app())).toContain("90 points");
  });
  it("switches all Control descriptions and filter labels into Spanish", () => {
    language.value = "es";
    render(<ControlSummary report={report()} details />);
    expect(
      screen.getByText(/Wind Bound: tasa base 90 puntos/),
    ).toHaveTextContent("no limpiable");
    expect(screen.getByText("Viabilidad de apertura")).toBeVisible();
    expect(
      screen.getByText(/No limpiable no significa irresistible/),
    ).toBeVisible();
  });
  it("filters send only user intent, never frontend computed rankings", async () => {
    const change = vi.fn();
    const user = userEvent.setup();
    render(
      <ControlFilters
        value={{ function: "ALL", order: "NAME" }}
        dealers={[{ id: "ninja:dealer", name: "Real dealer" }]}
        onChange={change}
      />,
    );
    await user.selectOptions(
      screen.getByLabelText("Control function"),
      "DEALER",
    );
    expect(change).toHaveBeenLastCalledWith({
      function: "DEALER",
      order: "NAME",
    });
    await user.click(screen.getByText("Pairing and state filters"));
    await user.selectOptions(
      screen.getByLabelText("Potential pairing with dealer"),
      "ninja:dealer",
    );
    expect(change).toHaveBeenLastCalledWith({
      function: "ALL",
      order: "NAME",
      dealer_id: "ninja:dealer",
    });
    expect(
      within(screen.getByLabelText("Order by component")).getByText(
        "Name (no composite score)",
      ),
    ).toBeInTheDocument();
  });
});
