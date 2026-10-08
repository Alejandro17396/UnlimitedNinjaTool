import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import projection from "./cc-mechanics.json";
import { recognizeStatuses, explainStatus } from "./recognition";

describe("canonical mechanical CC help", () => {
  it("resolves all 18 Rust CC identities through their existing help", () => {
    const stats = JSON.parse(
      readFileSync(resolve(process.cwd(), "data/reference/stats.json"), "utf8"),
    ) as {
      statuses: {
        id: string;
        removal_policy: string;
        control_function?: string;
        mechanics: { category?: string }[];
      }[];
    };
    const cc = stats.statuses.filter((s) =>
      s.mechanics.some((m) => m.category === "CC"),
    );
    expect(cc).toHaveLength(18);
    expect(Object.keys(projection)).toHaveLength(18);
    for (const status of cc) {
      const [mention] = recognizeStatuses("Structured CC", {
        reference: { status_id: status.id },
      });
      expect(mention.definition.category).toBe("Crowd control");
      expect(mention.definition.controlFunction).toBe(status.control_function);
      expect(explainStatus(mention).removal).toBe(
        status.removal_policy === "CLEANSABLE"
          ? "Can be cleansed."
          : "Cannot be cleansed.",
      );
    }
  });
  it("keeps distinct identities and source removal overrides", () => {
    const definitions = [
      "chaos",
      "charm",
      "curse",
      "curse_fixation",
      "petrochemical",
      "petrification",
    ].map(
      (id) =>
        recognizeStatuses(id, { reference: { status_id: `status:${id}` } })[0],
    );
    expect(new Set(definitions.map((m) => m.definition.id)).size).toBe(6);
    const [override] = recognizeStatuses("Charm", {
      reference: { status_id: "status:charm", removal_policy: "CLEANSABLE" },
    });
    expect(explainStatus(override).removal).toBe(
      "Can be cleansed in this source.",
    );
  });
});
