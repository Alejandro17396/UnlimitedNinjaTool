import { describe, expect, it } from "vitest";
import { projectReadings, type ReadingAnchor } from "./combatInventoryReadings";

describe("PvP inventory reading projection", () => {
  const measured: ReadingAnchor = {
    readings: { damage_rate_bps: 51600, hp: 12345 },
    bonuses: { damage_rate_bps: [2000, 0] },
  };
  it("uses the measured loadout as reference for removing, replacing and restoring set bonuses", () => {
    expect(projectReadings(measured, {})).toEqual({ damage_rate_bps: 49600, hp: 12345 });
    expect(projectReadings(measured, { damage_rate_bps: [4000, 0], aid_rate_bps: [1000, 0] }))
      .toEqual({ damage_rate_bps: 53600, hp: 12345 });
    expect(projectReadings(measured, measured.bonuses)).toEqual(measured.readings);
  });
  it("preserves fixed or unmeasured readings", () => {
    expect(projectReadings({ ...measured, fixed: true }, {})).toEqual(measured.readings);
    expect(projectReadings({ bonuses: {} }, measured.bonuses)).toBeUndefined();
  });
  it("retains measured cap breaks and distinguishes an uncapped critical bonus", () => {
    const reference: ReadingAnchor = { readings: { crit_rate_bps: 11000 }, bonuses: {crit_rate_bps: [0,2000]} };
    expect(projectReadings(reference, {crit_rate_bps:[1000,2000]})?.crit_rate_bps).toBe(11000);
    expect(projectReadings(reference, {crit_rate_bps:[0,3000]})?.crit_rate_bps).toBe(12000);
    expect(projectReadings(reference, {})?.crit_rate_bps).toBe(9000);
  });
});
