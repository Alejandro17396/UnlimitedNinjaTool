import type { StatusId } from "./combatScenario";

export type Round = 1 | 2;
type Audience =
  | "allies"
  | "enemies"
  | "allySupport"
  | "enemySupport"
  | "allyFront"
  | "enemyFront";
type BeastEffect = {
  action: StatusId | "cleanseAllies" | "dispelEnemies" | "heal";
  audience: Audience;
  points: number;
  rounds?: number;
  count?: number;
};
const effect = (
  action: BeastEffect["action"],
  audience: Audience,
  points = 0,
  rounds?: number,
  count?: number,
): BeastEffect => ({ action, audience, points, rounds, count });
type Skill = { name: string; effects: BeastEffect[]; note?: [string, string] };
type Beast = { name: string; skills: [Skill, Skill] };
export const beasts = {
  scale: {
    name: "Scale Array",
    skills: [
      {
        name: "Silver Ridge Storm Shark",
        effects: [
          effect("cleanseAllies", "allies"),
          effect("drDown", "enemySupport", -35, 2),
          effect("wardDef", "allySupport", 20, 2),
          effect("punchDown", "enemies", -50, 2),
          effect("ccRes", "allies", 25),
        ],
      },
      {
        name: "Armor Breaking Four Seasons",
        effects: [
          effect("heal", "allies", 180),
          effect("attackDown", "enemies", -20, 2),
          effect("wardDef", "allyFront", 30, 2),
          effect("pierceDown", "enemies", -50, 2),
          effect("dispelEnemies", "enemies"),
        ],
      },
    ],
  },
  shape: {
    name: "Shape Array",
    skills: [
      {
        name: "Fantasy Phantom Sound Chains",
        effects: [
          effect("attackUp", "allies", 30, 2),
          effect("airDown", "enemies", -30, 2),
          effect("bleed", "enemies", 100, 2),
          effect("aidDown", "enemies", -50, 2),
          effect("counterDown", "enemies", -30, 2),
          effect("punchUp", "allies", 30, 2),
        ],
      },
      {
        name: "Wind Thunder Dragon Hidden Array",
        effects: [
          effect("controlUp", "allies", 30, 2),
          effect("noHeal", "enemies", 0, 2, 3),
          effect("drUp", "allies", 30, 2),
          effect("defense", "enemyFront", -30, 2),
          effect("noBuff", "enemies", 0, 2),
        ],
      },
    ],
  },
  rose: {
    name: "Dancing Rosefinch",
    skills: [
      {
        name: "Nanming Lihuo",
        effects: [
          effect("punchUp", "allies", 30, 2),
          effect("attackUp", "allies", 30, 2),
          effect("upwind", "enemies", -25, 2, 1),
          effect("corrosion", "enemies", -15, 2, 2),
        ],
      },
      {
        name: "Heavenly Flame Devourer",
        effects: [
          effect("airDown", "enemies", -35, 2),
          effect("bond", "allies", 25, 2, 1),
          effect("pain", "enemies", 0, 1),
          effect("noHeal", "enemies", 0, 2, 3),
          effect("dispelEnemies", "enemies", 0, undefined, 2),
        ],
      },
    ],
  },
  xuan: {
    name: "Seven-Segment Xuanwu",
    skills: [
      {
        name: "Tidal Annihilation",
        effects: [
          effect("drDown", "enemies", -40),
          effect("punchDown", "enemies", -50),
          effect("ccRes", "allies", 25),
          effect("wind", "allies", 5, 2, 2),
          effect("strong", "allies", 20, 2, 1),
          effect("cleanseAllies", "allies"),
        ],
        note: [
          "Strong usa el valor de catálogo (20 %).",
          "Strong uses its catalogue magnitude (20%).",
        ],
      },
      {
        name: "Frostbite Ray",
        effects: [
          effect("heal", "allies", 120),
          effect("drDown", "enemySupport", -30, 2),
          effect("bond", "allies", 30, 2, 1),
          effect("dispelEnemies", "enemies"),
        ],
      },
    ],
  },
  snake: {
    name: "Snake Array",
    skills: [
      {
        name: "Sky Eye Snake Kill",
        effects: [
          effect("snakeReduction", "allies", 40, 2, 1),
          effect("noBuff", "enemies", 0, 2, 3),
          effect("drUp", "allies", 40, 2, 2),
          effect("airDown", "enemies", -40, 2, 2),
        ],
        note: [
          "La fuente dice «DMG reduction». Su equivalencia con reducción de daño final está pendiente y queda fuera de la fórmula.",
          "The source says “DMG reduction”. Its equivalence to Final Damage Reduction is unconfirmed and excluded from damage.",
        ],
      },
      {
        name: "Rock Scorching Bind",
        effects: [
          effect("attackUp", "allies", 40, 2, 2),
          effect("controlDown", "enemies", -50, 2, 2),
          effect("wardAir", "allies", 40, 2, 2),
        ],
        note: [
          "La última línea de la captura está cortada. Su efecto queda pendiente.",
          "The final line in the source is cut off. Its effect is pending.",
        ],
      },
    ],
  },
} satisfies Record<string, Beast>;
export type BeastId = keyof typeof beasts;
export type BeastSetup = {
  own?: BeastId;
  rival?: BeastId;
  rivalFirst: boolean;
};
export function beastOrder(setup: BeastSetup) {
  const sides: ("own" | "rival")[] = setup.rivalFirst
    ? ["rival", "own"]
    : ["own", "rival"];
  return sides.flatMap((side) =>
    setup[side] ? [{ side, id: setup[side]! }] : [],
  );
}
export function beastSkill(id: BeastId, round: Round): Skill {
  return beasts[id].skills[round - 1];
}
export const audiences: Record<Audience, [string, string]> = {
  allies: ["aliados", "allies"],
  enemies: ["enemigos", "enemies"],
  allySupport: ["soportes aliados", "allied supports"],
  enemySupport: ["soportes enemigos", "enemy supports"],
  allyFront: [
    "vanguardia y asaltantes aliados",
    "allied vanguard and assaulters",
  ],
  enemyFront: [
    "vanguardia y asaltantes enemigos",
    "enemy vanguard and assaulters",
  ],
};
