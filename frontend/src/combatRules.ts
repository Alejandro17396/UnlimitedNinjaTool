/** The formation evaluator compiles these instructions from the installed catalogue. */
export interface CombatSelector {
  side: string;
  quantity?: number | null;
  include_self?: boolean;
  roles?: string[];
  natures?: string[];
  genders?: string[];
  combat_types?: string[];
  character_ids?: string[];
  character_group_ids?: string[];
  is_main_character?: boolean | null;
  ranking_key?: unknown;
  unspecified?: boolean;
  hit_targets?: boolean;
}
export interface CombatRule {
  key: string;
  source: string;
  phase:
    "skill" | "normal" | "equipment" | "afterAttack" | "hitGear" | "hitTalent";
  action: "apply" | "changeFury" | "CLEANSE_DEBUFFS" | "DISPEL_BUFFS";
  identity: string;
  label: string;
  target: CombatSelector;
  chance: number | null;
  shared: boolean;
  turns: number | null;
  magnitude: number;
  modifiers: Record<string, number>;
  uncapped_stats?: string[];
  removable: boolean | null;
  buff: boolean;
  control: boolean;
  periodic: boolean;
  basis?: import("./hitApi").Basis | null;
  condition: string | null;
  icon?: string | null;
  description?: string | null;
}
export interface CombatProgram {
  rules: CombatRule[];
  pending: string[];
  skill_target?: CombatSelector | null;
  awake_target?: CombatSelector | null;
  normal_target?: CombatSelector | null;
  gender?: string | null;
  character_groups?: string[];
}
import type { ScenarioUnit, TurnChoice } from "./combatScenario";
export function candidates(
  order: ScenarioUnit[],
  wearer: ScenarioUnit,
  t: CombatSelector,
  attacker?: ScenarioUnit,
) {
  const has = (filter: string[] | undefined, value?: string | null) =>
    !filter?.length ||
    (!!value &&
      filter.some(
        (s) =>
          s.toUpperCase().replace(/^SUPPORTER$/, "SUPPORT") ===
          value.toUpperCase(),
      ));
  return order.filter((u) => {
    const main = u.id.startsWith("main:");
    if (t.side === "ATTACKER" && u !== attacker) return false;
    if (t.side === "SELF" && u !== wearer) return false;
    if (
      t.side === "ALLY" &&
      (u.rival !== wearer.rival || (!t.include_self && u === wearer))
    )
      return false;
    if (t.side === "ENEMY" && u.rival === wearer.rival) return false;
    return (
      has(t.roles, u.role) &&
      has(t.natures, main ? undefined : u.gear?.ninja?.nature.code) &&
      has(t.genders, u.gear?.combat_program?.gender) &&
      has(t.combat_types, u.gear?.ninja?.combat_type?.code) &&
      (!t.character_ids?.length || t.character_ids.includes(u.id)) &&
      (!t.character_group_ids?.length ||
        t.character_group_ids.some((g) =>
          u.gear?.combat_program?.character_groups?.includes(g),
        )) &&
      (t.is_main_character == null || main === t.is_main_character)
    );
  });
}
export function attackSelector(u: ScenarioUnit, turn: TurnChoice) {
  const p = u.gear?.combat_program;
  if (turn.normal) return p?.normal_target;
  if (p?.awake_target && (turn.awakeSkill ?? u.stage !== "BASE"))
    return p.awake_target;
  return p?.skill_target;
}
// Shared state identities allow dispels, immunities and the beast/main rules to interact.
const aliases: Record<string, string> = {
  superarmor: "super",
  position_interchange: "positionInterchange",
  super_dodge: "superDodge",
  painful_will: "pain",
  weakened_state: "weakened",
  pyroblast: "pyro",
  shatter_storm: "shatter",
  dispirited: "spirit",
  chaotic_storm: "chaos",
  armor_break: "armor",
  bond: "bond",
  strong: "strong",
  wind_release: "wind",
  fury_shield: "furyShield",
  freeze: "frozen",
  heal_forbid: "noHeal",
  death_seed: "deathSeed",
  "stat:attack:down": "attackDown",
  "stat:attack:up": "attackUp",
  "stat:damage_rate:up": "drUp",
  "stat:avoid_injury:down": "airDown",
  "stat:avoid_injury:up": "wardAir",
  "stat:final_damage_reduction:up": "wardFinal",
  "stat:control_resistance:up": "ccRes",
  "stat:aid_rate:down": "aidDown",
  "stat:speed:up": "mainSpeed",
  "stat:speed:down": "speedDown",
  "stat:final_damage:down": "finalDamageDown",
  "stat:physical_defense+strategy_defense:down": "defense",
  "stat:physical_defense+strategy_defense:up": "wardDef",
};
export function stateKey(rule: CombatRule) {
  const k = rule.identity.replace(/^status:/, "");
  if (k === "stat:damage_rate:down")
    return rule.removable === false ? "sealed" : "drDown";
  return aliases[k] ?? k;
}
