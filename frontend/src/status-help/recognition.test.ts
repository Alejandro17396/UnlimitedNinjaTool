import { describe, expect, it } from "vitest";
import { readFileSync, existsSync } from "node:fs";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import {
  explainStatus,
  helpDefinitions,
  recognizeStatuses,
} from "./recognition";
import bindings from "./source-bindings.json";
import passiveExclusions from "./passive-stat-exclusions.json";

const root = existsSync(resolve(process.cwd(), "data/status-help"))
  ? process.cwd()
  : resolve(process.cwd(), "..");
const ids = (text: string, heading?: string) =>
  recognizeStatuses(text, { heading }).map((m) => m.definition.id);

describe("evidence-backed state recognition", () => {
  it("does not present Izanami/Guren passive CC Resistance as a battle buff", () => {
    for (const record of passiveExclusions.records) {
      for (const text of record.texts)
        expect(ids(text)).not.toContain(passiveExclusions.helpId);
      for (const action of record.actions) {
        const effectRowId = `Force pair · Base/${action.effectId}:${action.index}`;
        expect(recognizeStatuses("CC Resistance", { effectRowId })).toEqual([]);
      }
    }
    const izanami = passiveExclusions.records.find(
      (r) => r.entityId === "accessory_set:izanami",
    )!;
    expect(ids(izanami.texts[0])).toContain("status:bond");
    const guren = passiveExclusions.records.find(
      (r) => r.entityId === "accessory_set:guren",
    )!;
    expect(ids(guren.texts[0])).toContain("status:cc_free");
    // Guard and Reanimated no longer bind "Immune Control" to the absolute CC-free State.
    for (const binding of bindings.filter((b) =>
      b.evidence.some((e) =>
        ["accessory_set:guard", "accessory_set:reanimated"].includes(
          e.entityId,
        ),
      ),
    ))
      expect(ids(binding.text)).not.toContain("status:cc_free");
    // A Structured Effects label without an Apply Status reference names a stat.
    expect(
      recognizeStatuses("CC Resistance", {
        effectRowId: "Other/effect:other:0",
      }),
    ).toEqual([]);
  });
  it("tells the CC Resistance stat from the CC Resistance state by wording, not by a list of texts", () => {
    const stat = [
      "CC Resistance +46%",
      "CC Resistance by 30%\nAfter being attacked, decrease all enemies' Control Rates by 20%",
      "Agility +35000, Force +35000, CC Resistance +15%.",
      "Avoid Injury Rate +17%\nCC Resistance +30%",
      "CC Resistance +30%. HP +25%.\nAfter using a skill, allies enter Bond State (20%).",
    ];
    for (const text of stat)
      expect(ids(text)).not.toContain("guide:cc-resistance-increase");
    const guard =
      "CC Resistance +30%\nAfter being attacked, increase all allies CC Resistance +25% for 2 rounds";
    const mentions = recognizeStatuses(guard);
    expect(mentions).toHaveLength(1);
    expect(mentions[0].definition.id).toBe("guide:cc-resistance-increase");
    expect(mentions[0].magnitude).toBe(25);
    expect(guard.slice(mentions[0].start)).toMatch(/^CC Resistance \+25%/);
    expect(
      ids("After a skill, allies enter CC Resistance state (20%)"),
    ).toEqual(["guide:cc-resistance-increase"]);
    // A typed Apply Status reference is always the state.
    expect(
      recognizeStatuses("CC Resistance", {
        reference: { status_id: "guide:cc-resistance-increase", magnitude: 25 },
      })[0].magnitude,
    ).toBe(25);
  });
  it("shows the increase with the CC-free icon and registers the minus icon as the reduction", () => {
    const byId = (id: string) => helpDefinitions.find((d) => d.id === id)!;
    const increase = byId("guide:cc-resistance-increase");
    const reduction = byId("guide:reduce-the-chance-of-being-controlled");
    expect(increase.category).toBe("Buff");
    expect(reduction.category).toBe("Debuff");
    expect(increase.icon).toBe(byId("status:cc_free").icon);
    expect(reduction.icon).not.toBe(increase.icon);
    expect(ids("Decrease CC Resistance by 25%")).toEqual([reduction.id]);
    // Reanimated stays unlinked until its effect is confirmed.
    expect(
      ids(
        "Control Rate +20%\nAfter release skill, decrease enemies Immune Control Rate by 25% for 2 rounds",
      ),
    ).toEqual([]);
  });
  it("lists every help alias that is also a stat name, so a new collision cannot appear silently", () => {
    const stats = JSON.parse(
      readFileSync(resolve(root, "data/intake/package/stats.json"), "utf8"),
    ) as { stats: { display_name: string; aliases?: string[] }[] };
    const names = new Set(
      stats.stats.flatMap((s) =>
        [s.display_name, ...(s.aliases ?? [])].map((n) => n.toLowerCase()),
      ),
    );
    const colliding = helpDefinitions
      .flatMap((d) => d.aliases)
      .filter((a) => names.has(a.toLowerCase()));
    expect([...new Set(colliding.map((a) => a.toLowerCase()))].sort()).toEqual(
      passiveExclusions.statLabelAliases.map((a) => a.toLowerCase()).sort(),
    );
  });
  it("matches longest identities without merging related states", () => {
    expect(
      ids(
        "S-Super Dodge, Super Dodge, Orochi Poison, Poison, Curse Fixation, Curse",
      ),
    ).toEqual([
      "status:s_super_dodge",
      "status:super_dodge",
      "status:orochi_poison",
      "status:poison",
      "status:curse_fixation",
      "guide:curse",
    ]);
  });
  it("recognizes confirmed historical aliases and split source lines", () => {
    expect(
      ids(
        "Super Flash; S-Super Flash; Super Armor; Forbidden\nHeal; Wind Escape; Breaking Wind",
      ),
    ).toEqual([
      "status:super_dodge",
      "status:s_super_dodge",
      "status:superarmor",
      "status:heal_forbid",
      "status:wind_release",
      "status:shatter_storm",
    ]);
  });
  it("uses specific evidence for avoid control instead of a global alias", () => {
    const source = bindings.find((b) =>
      b.bindings.some((a) => a.alias === "avoid control"),
    )!;
    expect(ids(source.text)).toContain("status:cc_free");
    expect(
      ids("Immune to 50% avoid control; the highest avoid control ally."),
    ).not.toContain("status:cc_free");
    expect(
      ids("Shield; dispel enemies' buffs; Wind Break; Super Dodger"),
    ).toEqual([]);
  });
  it("skips ability names but includes actual inline awakening effects", () => {
    expect(
      ids("Infinite Tsukuyomi\nIncreases Speed by 20%.", "Infinite Tsukuyomi"),
    ).toEqual([]);
    expect(
      ids(
        "Seal of the Miko\n90% chance to enter Wind Bound.",
        "Seal of the Miko",
      ),
    ).toEqual(["status:wind_bound"]);
    expect(
      ids(
        "Talent Awakening 1: Immune to super dodge and s-super dodge.",
        "Talent Awakening 1: Immune to super dodge and s-super dodge.",
      ),
    ).toEqual(["status:super_dodge", "status:s_super_dodge"]);
  });
  it.each([
    ["Strong state(15%)", "status:strong", 15],
    ["Shatter Storm state (10%)", "status:shatter_storm", 10],
    ["Wind Release 8% for 2 rounds", "status:wind_release", 8],
    ["3 enemies enter (70%) heal reduction state", "status:heal_forbid", 70],
    ["Strong State (0%)", "status:strong", 0],
  ])("uses adjacent source strength in %s", (text, id, value) => {
    const mention = recognizeStatuses(text)[0];
    expect(mention.definition.id).toBe(id);
    expect(mention.magnitude).toBe(value);
    expect(explainStatus(mention).description).toContain(String(value));
  });
  it("does not interpret proc chance or duration as state strength", () => {
    const mention = recognizeStatuses(
      "50% chance to enter Strong State for 2 rounds",
    )[0];
    expect(mention.magnitude).toBeUndefined();
    expect(explainStatus(mention).magnitudeNote).toBe(
      "If no strength is specified: 20%.",
    );
    expect(explainStatus(mention).description).toContain("applying source");
  });
  it("retains typed identity, zero strength and source removal overrides", () => {
    const mention = recognizeStatuses("Untreatment", {
      reference: {
        status_id: "status:heal_forbid",
        magnitude: 70,
        removal_policy: "UNDISPELLABLE",
      },
    })[0];
    expect(explainStatus(mention).description).toBe(
      "Reduces received healing by 70%.",
    );
    expect(explainStatus(mention).removal).toBe(
      "Cannot be removed in this source.",
    );
    expect(
      recognizeStatuses("Strong", {
        reference: { status_id: "status:strong", magnitude: 0 },
      })[0].magnitude,
    ).toBe(0);
  });
  it("distinguishes attacking bypass from receiving Super Dodge", () => {
    const protectedState = recognizeStatuses(
      "Allies enter Super Dodge for 2 rounds",
    )[0];
    const bypass = recognizeStatuses(
      "Immune to 55% control rate, super dodge and s-super dodge.",
    );
    expect(protectedState.qualification).toBeUndefined();
    expect(bypass).toHaveLength(2);
    expect(
      bypass.every((m) => m.qualification?.includes("attacking bypass")),
    ).toBe(true);
  });
  it("documents typed unknown states and special removal without inventing an icon", () => {
    const mention = recognizeStatuses("Unrecorded State", {
      reference: {
        status_id: "status:unrecorded",
        removal_policy: "SPECIAL",
      },
    })[0];
    expect(explainStatus(mention).description).toContain("not been documented");
    expect(explainStatus(mention).removal).toContain("Special removal rules");
    expect(mention.definition.icon).toBeUndefined();
    expect(
      recognizeStatuses("Immunity · Super Dodge")[0].qualification,
    ).toContain("attacking bypass");
    expect(
      helpDefinitions.find((d) => d.id === "status:heal_forbid")?.category,
    ).toBe("Debuff");
  });
  it("keeps skill-only Weakened resistance separate from state magnitude", () => {
    const source = bindings.find((b) =>
      b.bindings.some((a) => a.alias === "Immune Weaken State"),
    )!;
    const mention = recognizeStatuses(source.text).find(
      (m) => m.definition.id === "status:weakened_state",
    )!;
    expect(mention.magnitude).toBeUndefined();
    expect(mention.qualification).toContain("skill-applied");
  });
  it("bundles only real icons and explains iconless states in English", () => {
    for (const d of helpDefinitions) {
      expect(d.description).not.toMatch(
        /USER_CONFIRMED|UNCLEANSABLE|manifest|registry|reutiliza|impide|aumenta/,
      );
      expect(d.description).not.toBe("");
      expect(d.evidence.length).toBeGreaterThan(0);
      for (const icon of d.iconVariants)
        expect(
          existsSync(
            resolve(root, "frontend/src/status-help/icons", icon.file),
          ),
        ).toBe(true);
    }
    for (const name of ["Petrochemical", "Void", "Soul Imprisonment"])
      expect(
        helpDefinitions.find((d) => d.name === name)?.icon,
      ).toBeUndefined();
    expect(helpDefinitions.find((d) => d.name === "Void")).toMatchObject({
      category: "Buff",
      removal: "Cannot be cleansed.",
    });
    expect(
      helpDefinitions.find((d) => d.name === "Void")?.description,
    ).toContain("incoming skill damage");
    expect(
      helpDefinitions.find((d) => d.name === "Soul Imprisonment")?.category,
    ).toBe("Buff");
  });
  it("covers every inventoried state occurrence in the unchanged 185-definition package", () => {
    const inventory = JSON.parse(
      readFileSync(resolve(root, "data/status-help/inventory.json"), "utf8"),
    ) as {
      sources: {
        id: string;
        name: string;
        file: string;
        sha256: string;
        occurrences: { statusId: string; path: string }[];
      }[];
    };
    const missing: string[] = [];
    for (const source of inventory.sources) {
      const bytes = readFileSync(
        resolve(root, "data/intake/package", source.file),
      );
      expect(createHash("sha256").update(bytes).digest("hex")).toBe(
        source.sha256,
      );
      const doc = JSON.parse(bytes.toString());
      for (const occurrence of source.occurrences) {
        const block = occurrence.path.split("/").reduce((v, k) => v[k], doc);
        const text =
          block.original_text?.text ?? block.display_text ?? block.source_text;
        const actual = ids(text, block.original_text ? block.name : undefined);
        if (!actual.includes(occurrence.statusId))
          missing.push(
            `${source.name}/${occurrence.path}: ${occurrence.statusId}`,
          );
      }
    }
    expect(missing).toEqual([]);
    expect(inventory.sources).toHaveLength(185);
  });
});
