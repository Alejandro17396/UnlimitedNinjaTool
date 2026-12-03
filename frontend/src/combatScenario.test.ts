import type { CombatRule, CombatProgram } from "./combatRules";
import { states, type StatusId } from "./combatScenario";
import { describe, expect, it } from "vitest";
import {
  initialChoices,
  resolveOpening,
  type ScenarioUnit,
} from "./combatScenario";
import type { FormationMemberResult } from "./api";
const ninjaIds = {
  shikamaru: "ninja:source_1459202198096580812",
  madara: "ninja:source_1481677300767658074",
  natsu: "ninja:natsu_dragneel",
  orochimaru: "ninja:source_1535242673688944792",
  danzo: "ninja:source_1394654274012840076",
  sesshomaru: "ninja:source_1570387175424528445",
  kyo: "ninja:source_1351945358875557960",
  hayate: "ninja:source_1351945614606205018",
};

function rule(
  id: StatusId,
  side: string,
  points = 0,
  quantity?: number,
  phase: CombatRule["phase"] = "skill",
  roles: string[] = [],
): CombatRule {
  const d = states[id];
  return {
    key: id,
    source: "skill",
    phase,
    identity: id,
    label: d.name,
    action: "apply",
    target: { side, include_self: true, quantity, roles },
    magnitude: points,
    modifiers: Object.fromEntries(d.stats.map((k) => [k, points])),
    turns: 2,
    chance: null,
    shared: false,
    removable: d.removable,
    buff: d.kind === "buff",
    periodic: false,
    condition: null,
    control: false,
  };
}
function clean(
  side: string,
  buff = false,
  phase: CombatRule["phase"] = "skill",
): CombatRule {
  return {
    ...rule("super", side, 0, undefined, phase),
    key: "clean",
    action: buff ? "DISPEL_BUFFS" : "CLEANSE_DEBUFFS",
  };
}
const pool: Partial<Record<keyof typeof ninjaIds, CombatRule[]>> = {
  shikamaru: [
    rule("pyro", "ALLY", 20, undefined, "skill", ["VANGUARD", "ASSAULTER"]),
    rule("defense", "ENEMY", -30),
    clean("ENEMY", true),
  ],
  madara: [
    rule("super", "SELF"),
    rule("shatter", "ALLY", 20, undefined, "skill", ["ASSAULTER"]),
    clean("ENEMY", true),
  ],
  natsu: [
    rule("shatter", "ALLY", 15, undefined, "skill", ["ASSAULTER"]),
    rule("super", "ALLY", 0, 1),
    rule("armor", "ENEMY", -30, 3),
    rule("pain", "ENEMY", 0, 2),
    clean("ALLY"),
  ],
  danzo: [clean("SELF", false, "hitTalent")],
  sesshomaru: [clean("ALLY")],
};
function unit(
  key: keyof typeof ninjaIds,
  rival: boolean,
  rank: number,
  role = "ASSAULTER",
): ScenarioUnit {
  return {
    key,
    id: ninjaIds[key],
    name: key,
    rival,
    rank,
    stage: "AW1",
    role,
    gear: {
      combat_program: {
        rules: pool[key] ?? [],
        pending: [],
        skill_target: {
          side: "ENEMY",
          quantity: ["natsu", "shikamaru", "madara", "orochimaru"].includes(key)
            ? 1
            : null,
        },
      },
    } as unknown as FormationMemberResult,
  };
}
function withGear(
  wearer: ScenarioUnit,
  set: string,
  ...rules: CombatRule[]
): FormationMemberResult {
  const base = wearer.gear?.combat_program ?? { rules: [], pending: [] };
  const program: CombatProgram = {
    ...base,
    rules: [...base.rules, ...rules.map((r) => ({ ...r, source: set }))],
  };
  return { combat_program: program } as unknown as FormationMemberResult;
}
const sakuraAttack = rule("attackDown", "ENEMY", -25, undefined, "hitGear");
const shika = unit("shikamaru", true, 1, "SUPPORT"),
  madara = unit("madara", false, 2, "SUPPORT"),
  natsu = unit("natsu", true, 3, "SUPPORT"),
  kyo = unit("kyo", true, 4),
  danzo = unit("danzo", false, 5),
  sess = {
    ...unit("sesshomaru", false, 6),
    gear: withGear(
      unit("sesshomaru", false, 6),
      "Ward",
      rule("wardDef", "ALLY", 40, undefined, "hitGear"),
    ),
  };
const order = [shika, madara, natsu, kyo, danzo, sess];
it("keeps the stronger Crit Resistance Reduction when both skills reach the same target", () => {
  const withReduction = (actor: ScenarioUnit, magnitude: number) => ({
    ...actor,
    gear: withGear(actor, "skill", {
      ...rule("crit_resistance_reduction", "ENEMY", magnitude, 1),
      modifiers: { counter_rate: -magnitude },
    }),
  });
  const units = [withReduction(shika, 30), withReduction(natsu, 20), kyo, danzo, sess];
  const choices = initialChoices();
  const before = () => resolveOpening(units, kyo.key, choices);
  const apps = before().allocations.filter(a => a.effect.id === "crit_resistance_reduction");
  expect(apps).toHaveLength(2);
  const values = () => before().effects[danzo.key].filter(e => e.stat === "counter_rate").map(e => e.points);
  choices.groups[apps[1].key] = [danzo.key];
  expect(values()).toEqual([-20]);
  choices.groups[apps[0].key] = [danzo.key];
  expect(values()).toEqual([-30]);
  choices.groups[apps[1].key] = [];
  expect(values()).toEqual([-30]);
});

it("credits fury only after the caster acts and keeps independent changes through dispels and rounds", () => {
  const withFury = (u: ScenarioUnit) => {
    const change: CombatRule = { ...rule("attackUp", "ALLY", 30), action: "changeFury",
      identity: "fury:change", target: { side: "ALLY", include_self: false }, modifiers: {} };
    return { ...u, gear: withGear(u, "Skill", change,
      { ...change, key: "self", magnitude: 68, target: { side: "SELF" } }) };
  };
  const units = [withFury(shika), madara, withFury(natsu), kyo];
  const choices = initialChoices();
  const at = (key: string) => resolveOpening(units, key, choices);
  expect(at(shika.key).furyChanges).toEqual({});
  expect(at(natsu.key).furyChanges).toMatchObject({ natsu: 30, kyo: 30, shikamaru: 68 });
  const hit = at(kyo.key);
  expect(hit.furyChanges).toMatchObject({ kyo: 60, natsu: 98, shikamaru: 98 });
  expect(hit.active.kyo.some(e => e.id.includes("fury:"))).toBe(false);
  expect(resolveOpening(units, shika.key, choices, undefined, 2, choices).furyChanges.kyo).toBe(60);
  choices.turns.shikamaru = { skip: true };
  expect(at(kyo.key).furyChanges.kyo).toBe(30);
  choices.turns.natsu = { normal: true };
  expect(at(kyo.key).furyChanges.kyo).toBeUndefined();
});
it("keeps a fury loss numerical and respects immunity to fury reduction", () => {
  const loss: CombatRule = { ...rule("attackDown", "ENEMY", -50), action: "changeFury",
    identity: "fury:change", modifiers: {} };
  const caster = { ...shika, gear: withGear(shika, "Test", loss) };
  const immune = { ...danzo, gear: { ...danzo.gear,
    immunities: [{ mechanic_id: "mechanic:fury_reduction", value: 100 }] } as FormationMemberResult };
  const result = resolveOpening([caster, sess, immune], sess.key, initialChoices());
  expect(result.furyChanges).toEqual({ [sess.key]: -50 });
  expect(result.active[sess.key].some(e => e.id.startsWith("fury:"))).toBe(false);
});
describe("level 40 beast openings", () => {
  it("applies Snake's buff prohibition before Xuanwu grants states, then resolves the cleanse", () => {
    const units = [madara, kyo];
    const run = (rivalFirst: boolean) =>
      resolveOpening(units, madara.key, initialChoices(), {
        own: "xuan",
        rival: "snake",
        rivalFirst,
      });
    const blocked = run(true);
    expect(blocked.active.madara.map((e) => e.id)).not.toContain("strong");
    expect(blocked.active.madara.map((e) => e.id)).not.toContain("noBuff");
    expect(
      blocked.allocations.find((g) => g.key.endsWith("/strong"))?.blocked,
    ).toEqual([madara.key]);
    expect(run(false).active.madara.map((e) => e.id)).toEqual(
      expect.arrayContaining(["noBuff", "strong"]),
    );
  });
  it("uses skill order, role and the target's later cleanse before the pinned hit", () => {
    const c = initialChoices();
    const setup = { own: "scale", rival: "shape", rivalFirst: false } as const;
    const run = (rivalFirst: boolean) =>
      resolveOpening(order, shika.key, c, { ...setup, rivalFirst });
    expect(run(false).effects.danzo).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ stat: "aid_rate", points: -50 }),
        expect.objectContaining({ stat: "counter_rate", points: -30 }),
      ]),
    );
    expect(run(true).effects.danzo.some((e) => e.stat === "aid_rate")).toBe(
      false,
    );
    expect(run(false).effects.madara).toContainEqual(
      expect.objectContaining({ stat: "physical_defense", points: 20 }),
    );
    expect(
      run(false).effects.danzo.some((e) => e.stat === "physical_defense"),
    ).toBe(false);
    c.turns.shikamaru = { target: danzo.key };
    expect(
      resolveOpening(order, madara.key, c, setup).active.danzo.some(
        (e) => e.id === "aidDown",
      ),
    ).toBe(false);
  });
  it("replays later first-round skills and carries only surviving states to round two", () => {
    const first = initialChoices(),
      second = initialChoices();
    const units = [kyo, madara, danzo, sess];
    first.groups["beast/rival/rose/1/corrosion"] = [madara.key, sess.key];
    const run = (scale: boolean, rivalFirst: boolean) =>
      resolveOpening(
        units,
        kyo.key,
        second,
        { rival: "rose", own: scale ? "scale" : undefined, rivalFirst },
        2,
        first,
      );
    expect(run(false, false).active.kyo.some((e) => e.id === "attackUp")).toBe(
      false,
    );
    for (const u of units) first.turns[u.key] = { skip: true };
    expect(run(false, false).active.kyo.some((e) => e.id === "attackUp")).toBe(
      true,
    );
    for (const reversed of [true, false]) {
      const report = run(true, reversed);
      expect(report.active.kyo.map((e) => e.id)).toContain("bond");
      expect(report.active.kyo.map((e) => e.id)).not.toContain("attackUp");
      expect(report.active.madara.map((e) => e.id)).toEqual(
        expect.arrayContaining(["corrosion", "airDown"]),
      );
      expect(report.active.danzo.map((e) => e.id)).not.toContain("corrosion");
      expect(report.active.madara.map((e) => e.id)).not.toContain("ccRes");
    }
  });
});
describe("states immediately before a hit", () => {
  it("offers each surviving Sakura reaction once, even with multiple undetermined hits", () => {
    const oro = {
      ...unit("orochimaru", false, 5, "SUPPORT"),
      gear: withGear(
        unit("orochimaru", false, 5),
        "accessory_set:sakura",
        sakuraAttack,
        rule("drDown", "ENEMY", -20, undefined, "hitGear"),
        rule("finalDamageDown", "ENEMY", -25, undefined, "hitGear"),
      ),
    };
    const c = initialChoices();
    const resolve = () =>
      resolveOpening([...order, oro], kyo.key, c, {
        own: "scale",
        rivalFirst: false,
      });
    const offers = () =>
      resolve().allocations.filter(
        (g) =>
          g.source.includes("accessory_set:sakura") &&
          g.eligible.includes(kyo.key),
      );
    const applied = () =>
      resolve().active.kyo.filter((e) =>
        e.source.includes("accessory_set:sakura"),
      );
    expect(offers()).toHaveLength(3);
    for (const g of offers()) c.groups[g.key] = [kyo.key];
    expect(applied().map((e) => e.id)).toEqual([
      "attackDown",
      "drDown",
      "finalDamageDown",
    ]);
    expect(
      resolve().effects.kyo.filter((e) => e.source.includes("sakura")),
    ).toEqual([
      expect.objectContaining({ stat: "attack", points: -25 }),
      expect.objectContaining({ stat: "damage_rate", points: -20 }),
      expect.objectContaining({ stat: "final_damage", points: -25 }),
    ]);
    c.turns.natsu = { skip: true };
    c.turns.madara = { skip: true };
    expect(offers()).toHaveLength(3);
    c.turns.shikamaru = { skip: true };
    expect(offers()).toHaveLength(0);
    expect(resolve().active.madara.map((e) => e.id)).toContain("wardDef");
    c.turns.shikamaru = {};
    expect(resolve().active.madara.map((e) => e.id)).not.toContain("wardDef");
    c.turns.natsu = { target: danzo.key };
    expect(offers()).toHaveLength(0);
    expect(applied()).toHaveLength(0);
    c.turns.natsu = { target: oro.key };
    expect(offers()).toHaveLength(0);
    expect(applied()).toHaveLength(3);
    c.groups["natsu/natsu/super"] = [kyo.key];
    expect(applied()).toHaveLength(0);
  });
  it("applies the active Izanami Agility pair after its wearer's skill, respecting buff blocks and surviving dispels", () => {
    const gearWithPair = withGear(
      sess,
      "Izanami",
      rule("positionInterchange", "SELF", 0, undefined, "equipment"),
    );
    const wearer = { ...sess, gear: gearWithPair };
    const c = initialChoices();
    const run = (units: ScenarioUnit[]) =>
      resolveOpening(units, kyo.key, c).positionInterchange;
    const main = { ...wearer, key: "own:0", id: "main:none", name: "Main" };
    expect(run([main, kyo])).toEqual([main.key]);
    expect(run([madara, wearer, shika, kyo])).toEqual([wearer.key]);
    expect(
      run([
        wearer,
        {
          ...madara,
          gear: withGear(
            madara,
            "Izanami",
            rule("positionInterchange", "SELF", 0, undefined, "equipment"),
          ),
        },
        kyo,
      ]),
    ).toEqual([wearer.key, madara.key]);
    expect(run([madara, kyo, wearer])).toEqual([]);
    c.turns[wearer.key] = { skip: true };
    expect(run([madara, wearer, kyo])).toEqual([]);
    c.turns[wearer.key] = {};
    c.groups["natsu/natsu/pain"] = [wearer.key];
    expect(run([natsu, wearer, madara, kyo])).toEqual([wearer.key]); // Sesshomaru cleanses before his set activates.
    c.groups["natsu/natsu/pain"] = [madara.key];
    expect(
      run([
        natsu,
        {
          ...madara,
          gear: withGear(
            madara,
            "Izanami",
            rule("positionInterchange", "SELF", 0, undefined, "equipment"),
          ),
        },
        kyo,
      ]),
    ).toEqual([]);
    gearWithPair.combat_program!.rules =
      gearWithPair.combat_program!.rules.filter((r) => r.phase !== "equipment");
    expect(run([wearer, kyo])).toEqual([]);
  });
  it("tracks three independent armor targets, including a blocked assignment and a target hit that cleanses only removable effects", () => {
    const c = initialChoices();
    c.turns.natsu = { target: "danzo" };
    c.groups["natsu/natsu/armor"] = ["madara", "danzo", "sesshomaru"];
    c.groups["natsu/natsu/pain"] = ["danzo"];
    const r = resolveOpening(order, "kyo", c);
    expect(
      r.allocations.find((g) => g.key === "natsu/natsu/armor")?.blocked,
    ).toEqual(["madara"]);
    expect(r.active.danzo.map((e) => e.id)).toEqual(["shatter", "armor"]);
    expect(r.active.sesshomaru.map((e) => e.id)).toEqual(
      expect.arrayContaining(["armor", "defense"]),
    );
    expect(r.effects.kyo).toContainEqual({
      stat: "damage_rate",
      points: 20,
      source: "shikamaru · skill · Pyroblast",
    });
  });
  it("applies Pain before Ward even when Ward's wearer skips their turn", () => {
    const c = initialChoices();
    c.turns.natsu = { target: "sesshomaru" };
    c.turns.sesshomaru = { skip: true };
    c.groups["natsu/natsu/pain"] = ["danzo"];
    let r = resolveOpening(order, "kyo", c);
    expect(r.active.danzo.map((e) => e.id)).toContain("pain");
    expect(r.active.danzo.map((e) => e.id)).not.toContain("wardDef");
    expect(r.active.sesshomaru.map((e) => e.id)).toContain("wardDef");
    c.turns.natsu.skip = true;
    r = resolveOpening(order, "kyo", c);
    expect(r.active.sesshomaru.map((e) => e.id)).not.toContain("wardDef");
  });
  it("cleanses Sakura from a previous hit and reapplies it after Natsu only to unprotected enemies", () => {
    const oro = {
      ...unit("orochimaru", false, 5, "SUPPORT"),
      gear: withGear(
        unit("orochimaru", false, 5),
        "accessory_set:sakura",
        sakuraAttack,
      ),
    };
    const c = initialChoices();
    c.turns.shikamaru = { target: oro.key };
    c.turns.natsu = { target: "madara" };
    c.groups["natsu/natsu/super"] = ["kyo"];
    const run = () => resolveOpening([...order, oro], "kyo", c).active;
    expect(run().natsu.map((e) => e.id)).not.toContain("attackDown");
    c.turns.natsu.target = oro.key;
    expect(run().natsu.map((e) => e.id)).toContain("attackDown");
    expect(run().kyo.map((e) => e.id)).not.toContain("attackDown");
  });
  it("carries a possible Sakura application across rounds only while it can survive", () => {
    const oro = {
      ...unit("orochimaru", false, 5, "SUPPORT"),
      gear: withGear(
        unit("orochimaru", false, 5),
        "accessory_set:sakura",
        sakuraAttack,
      ),
    };
    const first = initialChoices(),
      second = initialChoices();
    const units = [shika, natsu, kyo, oro, danzo];
    for (const u of [natsu, kyo, oro, danzo])
      first.turns[u.key] = { skip: true };
    second.turns.natsu = { skip: true };
    first.groups["reaction/orochimaru/attackDown"] = [kyo.key];
    const run = () =>
      resolveOpening(units, kyo.key, second, { rivalFirst: false }, 2, first);
    const offered = () =>
      run().allocations.filter(
        (g) =>
          g.source.includes("accessory_set:sakura") &&
          g.eligible.includes(kyo.key),
      );
    expect(offered()).toHaveLength(1);
    expect(offered()[0].selected).toEqual([kyo.key]);
    second.turns.natsu = { target: danzo.key };
    expect(offered()).toHaveLength(0);
    expect(run().active.kyo.some((e) => e.id === "attackDown")).toBe(false);
    second.turns.natsu = {};
    expect(offered()).toHaveLength(1);
    expect(offered()[0].selected).toEqual([]);
  });
  it("resolves Summoning after a skill and preserves the sealed reduction after allied cleanse", () => {
    const equipped = {
      ...madara,
      gear: withGear(
        madara,
        "Summoning",
        rule("sealed", "ENEMY", -25, undefined, "equipment", ["ASSAULTER"]),
        rule("wind", "ALLY", 10, undefined, "equipment"),
      ),
    };
    const r = resolveOpening(
      [shika, equipped, natsu, kyo, danzo],
      "kyo",
      initialChoices(),
    );
    expect(r.active.kyo.map((s) => s.id)).toContain("sealed");
    expect(r.active.natsu.map((s) => s.id)).not.toContain("sealed");
    expect(r.effects.danzo).toContainEqual(
      expect.objectContaining({ stat: "weaken_enemy_attack", points: 10 }),
    );
  });
});

it("allows the Main to receive one of three Armor Break assignments in a five-ninja formation", () => {
  const main = { ...danzo, key: "own:0", name: "Main", id: "main:none" };
  const oro = unit("orochimaru", false, 7, "SUPPORT");
  const c = initialChoices();
  c.groups["natsu/natsu/armor"] = [main.key, danzo.key, sess.key];
  const result = resolveOpening([...order, main, oro], kyo.key, c);
  const armor = result.allocations.find((a) => a.key === "natsu/natsu/armor")!;
  expect(armor.eligible).toHaveLength(5);
  expect(armor.selected).toHaveLength(3);
  expect(result.active[main.key].map((e) => e.id)).toContain("armor");
});

describe("selected Main skills", () => {
  const main: ScenarioUnit = {
    key: "own-0",
    id: "main:none",
    name: "Indra",
    rival: false,
    stage: "BASE",
    role: "ASSAULTER",
    rank: 1,
  };
  const support = { ...shika, id: "example:support" };
  it("uses the current skill only after the Main acts and selects its role-specific recipients", () => {
    const caster = { ...main, mainSkill: "fire-will" };
    const run = (pinned: string, skip = false) =>
      resolveOpening([caster, support, kyo], pinned, {
        turns: { [main.key]: { skip } },
        groups: {},
      });
    expect(run(main.key).effects[main.key]).toEqual([]);
    const result = run(support.key);
    expect(result.effects[main.key]).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ stat: "attack", points: 30 }),
      ]),
    );
    expect(result.furyChanges[main.key]).toBe(50);
    expect(result.effects[support.key]).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ stat: "speed", points: -25 }),
      ]),
    );
    expect(result.effects[kyo.key]).toEqual([]);
    expect(run(support.key, true).effects[support.key]).toEqual([]);
    expect(
      result.allocations.find((a) => a.label.includes("60%"))?.selected,
    ).toEqual([]);
  });
  it("applies Roll of the End to chosen allies and keeps dodge bypass specific to the pinned attacker", () => {
    const caster = { ...main, mainSkill: "roll-of-the-end" };
    const units = [caster, madara, danzo, sess, kyo];
    const choices = {
      turns: {
        [madara.key]: { skip: true },
        [danzo.key]: { skip: true },
        [sess.key]: { skip: true },
      },
      groups: {
        ["own-0/roll-of-the-end/superDodge"]: [madara.key, danzo.key, sess.key],
      },
    };
    const result = resolveOpening(units, kyo.key, choices);
    expect(result.superDodge).toEqual([madara.key, danzo.key, sess.key]);
    expect(result.effects[main.key]).toContainEqual(
      expect.objectContaining({ stat: "final_damage", points: 30 }),
    );
    const piercing = {
      ...kyo,
      gear: {
        ...kyo.gear,
        immunities: [{ mechanic_id: "mechanic:super_dodge_bypass" }],
      } as unknown as FormationMemberResult,
    };
    expect(
      resolveOpening([...units.slice(0, -1), piercing], kyo.key, choices)
        .superDodge,
    ).toEqual([]);
  });
});

it("keeps a one-turn burn until each victim's turn, including across rounds and skipped turns", () => {
  const main: ScenarioUnit = {
    key: "own-0",
    id: "main:none",
    mainSkill: "s-ability-dragon-flame",
    name: "Ulises",
    rival: false,
    rank: 2,
    stage: "BASE",
    role: "ASSAULTER",
  };
  const early = { ...kyo, id: "example:early", key: "early", rank: 1 };
  const late = { ...kyo, id: "example:late", key: "late", rank: 3 };
  const last = { ...kyo, id: "example:last", key: "last", rank: 4 };
  const order = [early, main, late, last];
  const choices = initialChoices();
  choices.turns.late = { skip: true };
  const first = resolveOpening(order, late.key, choices);
  expect(first.active.late.find((e) => e.id === "burn")?.casterKey).toBe(
    main.key,
  );
  expect(
    resolveOpening(order, last.key, choices).active.late.some(
      (e) => e.id === "burn",
    ),
  ).toBe(false);
  const next = resolveOpening(order, early.key, choices, undefined, 2, choices);
  expect(next.active.early.find((e) => e.id === "burn")?.casterKey).toBe(
    main.key,
  );
  expect(next.active.late.some((e) => e.id === "burn")).toBe(false);
  choices.turns[main.key] = { skip: true };
  expect(
    resolveOpening(order, late.key, choices).active.late.some(
      (e) => e.id === "burn",
    ),
  ).toBe(false);
});
