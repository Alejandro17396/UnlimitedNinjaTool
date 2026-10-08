import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { MechanicalImpact } from "./MechanicalImpact";
import { mechanicalFixture } from "./mechanicalImpactFixtures";

describe("Mechanical Impact evidence", () => {
  it("explains certified enemy Control Rate suppression with its original sign", async () => {
    const evidence = structuredClone(mechanicalFixture);
    evidence.atoms[0].display.signal = "Control Rate";
    evidence.atoms[0].display.value = -30;
    const metric = evidence.self_evidence.witnesses[0].metrics.find(
      (m) => m.metric === "ANTI_CONTROL",
    )!;
    metric.value = 30;
    metric.parts = [
      {
        atom: 0,
        component: "CERTIFIED_ENEMY_CONTROL_SUPPRESSION",
        signed_shift: 30,
        restrictions: [],
      },
    ];
    const maximum = evidence.self_evidence.maxima.find(
      (m) => m.metric === "ANTI_CONTROL",
    )!;
    maximum.value = 30;
    maximum.nature_independent_value = 30;
    maximum.within_role = null;
    render(<MechanicalImpact evidence={evidence} />);
    await userEvent
      .setup()
      .click(screen.getByText("Defensive CC contribution +30"));
    expect(
      screen.getByText("Enemy Control Rate -30 → certified defensive CC +30"),
    ).toBeVisible();
  });
  it("keeps compatible Nature beside the value, provenance and rank visible without a band", async () => {
    const user = userEvent.setup();
    render(<MechanicalImpact evidence={mechanicalFixture} />);
    expect(screen.getByText("Best with Fire / Earth / Thunder")).toBeVisible();
    expect(screen.getByText(/Requires: All allies/)).toBeVisible();
    await user.click(screen.getByText("Defensive CC contribution +70"));
    expect(screen.getByText("+70 = +45 +25")).toBeVisible();
    expect(
      screen.getAllByText(/Nature-independent contribution: \+45/)[0],
    ).toBeVisible();
    expect(screen.getByText(/#1 \/ 38 Supports/)).toBeVisible();
    expect(
      screen.getByText(/Current Profiles still uses legacy search/),
    ).toBeVisible();
    expect(
      screen.getByText(/nominal points of the differential/),
    ).toBeVisible();
    expect(screen.queryByText("High")).toBeNull();
    expect(
      screen.getByRole("heading", {
        name: "Survivability — separate from mitigation",
      }),
    ).toBeVisible();
  });
  it("shows one real ally and separate per-metric pairs without combined value", async () => {
    const user = userEvent.setup();
    render(<MechanicalImpact evidence={mechanicalFixture} />);
    await user.click(screen.getByRole("tab", { name: "Compatible ally" }));
    expect(screen.getByText(/receiver's own kit is not added/)).toBeVisible();
    await user.click(screen.getByText("Defensive CC contribution +25"));
    expect(
      screen
        .getAllByText(/Witness: Neji/)
        .some((el) => el.closest("details")?.open),
    ).toBe(true);
    expect(screen.queryByText(/#1 \/ 38/)).toBeNull();
    await user.click(screen.getByRole("tab", { name: "Self + Ally" }));
    expect(
      screen.getByText(/no sum, combined band or multi-objective query/),
    ).toBeVisible();
    expect(screen.queryByText("+95")).toBeNull();
  });
  it("keeps Conditional/Event outside totals and handles no compatible receiver", async () => {
    const user = userEvent.setup();
    render(
      <MechanicalImpact
        evidence={{
          ...mechanicalFixture,
          pairs: [],
          ally_evidence: {
            mode: "ALLIES",
            state: "NO_COMPATIBLE_RECIPIENT",
            reason: "No compatible recipient",
            maxima: [],
            witnesses: [],
          },
        }}
      />,
    );
    expect(screen.queryByRole("tab", { name: "Self + Ally" })).toBeNull();
    await user.click(screen.getByRole("tab", { name: "Compatible ally" }));
    expect(
      screen.getByText(/No compatible real catalogue recipient/),
    ).toBeVisible();
    await user.click(screen.getByText("Conditional / alternative scenarios"));
    expect(screen.getByText(/Conditional AIR \+50 · excluded/)).toBeVisible();
    expect(
      within(
        screen.getByRole("region", { name: "Mechanical Impact" }),
      ).getByText(/never combined with each other/),
    ).toBeVisible();
  });
});
