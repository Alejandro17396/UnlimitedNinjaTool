import { mainSkill, mainSkillEffects } from "./mainSkills";
import type { FormationMemberResult } from "./api";
import mainTalents from "../../data/reference/main-talents.json";
import {
  attackSelector,
  candidates,
  stateKey,
  type CombatRule,
} from "./combatRules";
import type { BattleOptions } from "./hitApi";
import {
  beasts,
  beastOrder,
  beastSkill,
  type BeastSetup,
  type Round,
} from "./combatBeasts";

type Stat =
  | "speed"
  | "fury"
  | "aid_rate"
  | "counter_rate"
  | "punch_rate"
  | "control_resistance"
  | "attack"
  | "physical_defense"
  | "strategy_defense"
  | "damage_rate"
  | "final_damage"
  | "final_damage_reduction"
  | "avoid_injury"
  | "weaken_enemy_attack";
function state(
  name: string,
  icon: string,
  kind: "buff" | "debuff",
  removable: boolean,
  ...stats: Stat[]
) {
  return { name, icon, kind, removable, stats };
}
export const states = {
  speedDown: state("Speed ↓", "", "debuff", true, "speed"),
  collapse: state("Collapse", "collapse-documented", "debuff", true),
  furyShield: state(
    "Fury Shield",
    "fury-shield-documented",
    "buff",
    true,
    "final_damage",
  ),
  superDodge: state("Super Dodge", "super-dodge-documented", "buff", true),
  dodgeUp: state("Dodge Rate ↑", "", "buff", true),
  destroy: state("Destroy", "", "debuff", true),
  burn: state("Burn", "", "debuff", true),
  deathSeed: state("Seed of Death", "", "debuff", true),
  seedProtection: state("Seed of Death protection", "", "buff", true),
  mainSpeed: state("Speed ↑", "", "buff", true, "speed"),
  stun: state("Stun", "", "debuff", true),
  blind: state("Blind", "", "debuff", true),
  frozen: state("Frozen", "", "debuff", true),
  aidDown: state(
    "Aid Rate ↓",
    "aid-rate-reduction-new",
    "debuff",
    true,
    "aid_rate",
  ),
  counterDown: state(
    "Counter Rate ↓",
    "counter-reduction-doc",
    "debuff",
    true,
    "counter_rate",
  ),
  crit_resistance_reduction: state(
    "Crit Resistance Reduction",
    "crit-resist-reduction-documented",
    "debuff",
    false,
    "counter_rate",
  ),
  punchDown: state(
    "Punch Rate ↓",
    "punch-rate-reduction-doc",
    "debuff",
    true,
    "punch_rate",
  ),
  punchUp: state(
    "Punch Rate ↑",
    "punch-rate-increase-doc",
    "buff",
    true,
    "punch_rate",
  ),
  ccRes: state(
    "CC Resistance ↑",
    "reduce-the-chance-of-being-controlled",
    "buff",
    true,
    "control_resistance",
  ),
  airDown: state(
    "Avoid-Injury ↓",
    "avoid-injury-reduction-doc",
    "debuff",
    true,
    "avoid_injury",
  ),
  corrosion: state(
    "Corrosion",
    "corrosion-doc",
    "debuff",
    false,
    "avoid_injury",
    "final_damage_reduction",
  ),
  upwind: state(
    "Upwind",
    "upwind-state-doc",
    "debuff",
    false,
    "control_resistance",
  ),
  noBuff: state("Buff prohibition", "painful-will-doc", "debuff", true),
  noHeal: state(
    "Healing prohibition",
    "healing-prohibition-new",
    "debuff",
    true,
  ),
  bleed: state("Bleed", "bleed-doc", "debuff", true),
  controlUp: state("Control Rate ↑", "", "buff", true),
  controlDown: state("Control Rate ↓", "", "debuff", true),
  pierceDown: state("Pierce Rate ↓", "", "debuff", true),
  snakeReduction: state("DMG reduction ↑", "", "buff", true),
  pyro: state(
    "Pyroblast",
    "pyroblast-doc",
    "buff",
    false,
    "damage_rate",
    "final_damage",
  ),
  defense: state(
    "Defense ↓",
    "defense-reduction-new",
    "debuff",
    true,
    "physical_defense",
    "strategy_defense",
  ),
  armor: state(
    "Armor Break",
    "armor-break-doc",
    "debuff",
    false,
    "physical_defense",
    "strategy_defense",
  ),
  shatter: state(
    "Shatter Storm",
    "shatter-storm-doc",
    "buff",
    false,
    "attack",
    "physical_defense",
    "strategy_defense",
  ),
  spirit: state(
    "Dispirited State",
    "dispirited-state-doc",
    "debuff",
    false,
    "damage_rate",
    "final_damage",
  ),
  chaos: state(
    "Chaotic Storm",
    "chaotic-storm-doc",
    "debuff",
    false,
    "attack",
    "physical_defense",
    "strategy_defense",
  ),
  strong: state(
    "Strong State",
    "strong-state-doc",
    "buff",
    false,
    "avoid_injury",
    "final_damage_reduction",
  ),
  bond: state(
    "Bond State",
    "bond-state-doc",
    "buff",
    false,
    "avoid_injury",
    "control_resistance",
  ),
  super: state("Superarmor", "superarmor-doc", "buff", false),
  positionInterchange: state(
    "Position Interchange",
    "shielding-state-amenotejikara-position-interchange",
    "buff",
    false,
  ),
  pain: state("Will of Pain", "painful-will-doc", "debuff", true),
  attackDown: state(
    "Attack ↓",
    "attack-reduction-new",
    "debuff",
    true,
    "attack",
  ),
  drDown: state(
    "Damage Rate ↓",
    "damage-rate-reduction-doc",
    "debuff",
    true,
    "damage_rate",
  ),
  finalDamageDown: state("Final Damage ↓", "final-damage-reduction-reduction-new", "debuff", true, "final_damage"),
  drUp: state(
    "Damage Rate ↑",
    "damage-rate-increase-doc",
    "buff",
    true,
    "damage_rate",
  ),
  attackUp: state("Attack ↑", "attack-increase-new", "buff", true, "attack"),
  wind: state(
    "Wind Release",
    "wind-escape-doc",
    "buff",
    false,
    "weaken_enemy_attack",
  ),
  sealed: state(
    "Damage Rate ↓",
    "damage-rate-reduction-uncleansable",
    "debuff",
    false,
    "damage_rate",
  ),
  wardAir: state(
    "Avoid-Injury ↑",
    "avoid-injury-increase-doc",
    "buff",
    true,
    "avoid_injury",
  ),
  wardDef: state(
    "Defense ↑",
    "increase-defense-new",
    "buff",
    true,
    "physical_defense",
    "strategy_defense",
  ),
  wardFinal: state(
    "Final Damage Reduction ↑",
    "final-damage-reduction-increase-doc",
    "buff",
    true,
    "final_damage_reduction",
  ),
};
export type StatusId = keyof typeof states;
export function definition(e: Active) {
  const builtIn = (states as Record<string, ReturnType<typeof state>>)[e.id];
  if (!e.rule) return builtIn;
  return {
    name: builtIn?.name ?? e.rule.label,
    icon: e.rule.icon || builtIn?.icon || "",
    kind: e.rule.buff ? "buff" : "debuff",
    removable: e.rule.removable ?? builtIn?.removable ?? false,
    stats: Object.keys(e.rule.modifiers),
  };
}
function activeModifiers(e: Active): Record<string, number> {
  return (
    e.rule?.modifiers ??
    Object.fromEntries(definition(e).stats.map((k) => [k, e.points]))
  );
}
function isCleanse(r: CombatRule) {
  return r.action === "CLEANSE_DEBUFFS" || r.action === "DISPEL_BUFFS";
}

export type ScenarioUnit = {
  mainSkill?: string | null;
  portrait?: string | null;
  key: string;
  name: string;
  id: string;
  role?: string | null;
  rival: boolean;
  stage: string;
  gear?: FormationMemberResult;
  rank?: number;
  speed?: number | null;
};
export type TurnChoice = {
  skip?: boolean;
  normal?: boolean;
  target?: string;
  targets?: string[];
  awakeSkill?: boolean;
  dispel?: boolean;
};
export type Choices = {
  turns: Record<string, TurnChoice>;
  groups: Record<string, string[]>;
};
export const initialChoices = (): Choices => ({ turns: {}, groups: {} });
export type Active = {
  ticks?: number;
  casterKey?: string;
  id: string;
  rule?: CombatRule;
  source: string;
  points: number;
  through: number;
};
// An undetermined hit can leave a stat modifier on a recipient. Only modifiers
// still possible at the pinned hit belong in its editor.
type PossibleReaction = {
  effect: Active;
  recipients: Map<string, Round>;
};
function bypassesSuperDodge(unit?: ScenarioUnit) {
  return (
    unit?.gear?.immunities?.some((i) =>
      ["mechanic:super_dodge_bypass", "mechanic:super_dodge"].includes(
        i.mechanic_id,
      ),
    ) ?? false
  );
}
function blockedByState(
  active: Active[],
  id: string,
  buff: boolean,
  bypassDodge = false,
) {
  if (id === "deathSeed" && active.some((e) => e.id === "seedProtection"))
    return true;
  return active.some((e) =>
    buff
      ? e.id === "pain" || e.id === "noBuff" || e.id === "weakened"
      : e.id === "super" || (e.id === "superDodge" && !bypassDodge),
  );
}
function isImmune(u: ScenarioUnit, r: CombatRule, current: Active[]) {
  const immunities = u.gear?.immunities ?? [];
  const needle = r.identity.replace("status:", "mechanic:");
  return (
    immunities.some(
      (i) =>
        i.mechanic_id === needle &&
        (i.value == null || i.value >= 100) &&
        !["mechanic:super_dodge", "mechanic:super_dodge_bypass"].includes(
          needle,
        ),
    ) ||
    (r.control && current.some((e) => e.id === "cc_free"))
  );
}
export type Allocation = {
  key: string;
  effect: { id: string; rule?: CombatRule };
  hitBy?: string;
  label: string;
  source: string;
  eligible: string[];
  selected: string[];
  max: number;
  required: boolean;
  fixed: boolean;
  blocked: string[];
  shared?: boolean;
};
export function hitScope(u: ScenarioUnit, turn: TurnChoice) {
  if (!turn.normal && mainSkill(u.mainSkill)) return "all";
  const target = attackSelector(u, turn);
  if (!target || target.unspecified) return "unspecified";
  if (target.quantity === 1) return "one";
  if (target.quantity || target.ranking_key) return "subset";
  return "all";
}
export function resolveOpening(
  order: ScenarioUnit[],
  pinned: string | undefined,
  choices: Choices,
  setup: BeastSetup = { rivalFirst: false },
  round: Round = 1,
  firstRoundChoices: Choices = initialChoices(),
) {
  const active: Record<string, Active[]> = Object.fromEntries(
    order.map((u) => [u.key, []]),
  );
  const reactions = new Map<string, PossibleReaction>();
  const furyChanges: Record<string, number> = {};
  const previous =
    round === 2
      ? resolveRound(
          order,
          undefined,
          firstRoundChoices,
          setup,
          1,
          active,
          furyChanges,
          reactions,
          true,
        )
      : [];
  if (round === 2)
    for (const unit of order)
      active[unit.key] = active[unit.key].filter((e) =>
        e.ticks ? true : e.through >= round,
      );
  const turnOrder: ScenarioUnit[] = [];
  const current = resolveRound(
    order,
    pinned,
    choices,
    setup,
    round,
    active,
    furyChanges,
    reactions,
    false,
    turnOrder,
  );
  const allocations = [
    ...previous.map((g) => ({
      ...g,
      key: "previous/" + g.key,
      source: "R1 · " + g.source,
    })),
    ...current,
  ];
  for (const [key, { effect, recipients }] of reactions) {
    const eligible = [...recipients.keys()].filter(
      (k) =>
        !active[k].some(
          (e) =>
            e.id === effect.id && Math.abs(e.points) >= Math.abs(effect.points),
        ),
    );
    if (!eligible.length) continue;
    const selected = eligible.filter(
      (k) =>
        choices.groups[key]?.includes(k) ??
        (round === 2 &&
          recipients.get(k) === 1 &&
          firstRoundChoices.groups[key]?.includes(k)),
    );
    allocations.push({
      key,
      effect,
      source: effect.source,
      label: definition(effect).name,
      eligible,
      selected,
      max: eligible.length,
      required: false,
      fixed: false,
      blocked: [],
    });
    for (const k of selected) {
      active[k] = active[k].filter((e) => e.id !== effect.id);
      active[k].push(effect);
    }
  }
  const effects: NonNullable<BattleOptions["effects"]> = {};
  for (const [key, list] of Object.entries(active))
    effects[key] = list.flatMap((e) =>
      Object.entries(activeModifiers(e)).map(([stat, points]) => ({
        stat,
        points,
        source: e.source + " · " + definition(e).name,
        ...(e.rule?.uncapped_stats?.includes(stat) ? {can_exceed_cap: true} : {}),
      })),
    );
  const positionInterchange = order
    .filter((u) => active[u.key].some((e) => e.id === "positionInterchange"))
    .map((u) => u.key);
  const attacker = order.find((unit) => unit.key === pinned);
  const superDodge = bypassesSuperDodge(attacker)
    ? []
    : order
        .filter((unit) => active[unit.key].some((e) => e.id === "superDodge"))
        .map((unit) => unit.key);
  return {
    active,
    furyChanges,
    allocations,
    effects,
    positionInterchange,
    superDodge,
    turnOrder,
  };
}
function resolveRound(
  order: ScenarioUnit[],
  pinned: string | undefined,
  choices: Choices,
  setup: BeastSetup,
  round: Round,
  active: Record<string, Active[]>,
  furyChanges: Record<string, number>,
  reactions: Map<string, PossibleReaction>,
  complete: boolean,
  turnOrder?: ScenarioUnit[],
) {
  const allocations: Allocation[] = [];

  const cleanse = (units: ScenarioUnit[], kind: "buff" | "debuff") => {
    for (const u of units) {
      active[u.key] = active[u.key].filter(
        (e) => !(definition(e).kind === kind && definition(e).removable),
      );
      for (const { effect, recipients } of reactions.values()) {
        const status = definition(effect);
        if (status.kind === kind && status.removable) recipients.delete(u.key);
      }
    }
  };
  let bypassDodge = false;
  const changeFury = (units: ScenarioUnit[], points: number) => {
    const blocked: string[] = [];
    for (const u of units) {
      const immune = points < 0 && u.gear?.immunities?.some(im =>
        im.mechanic_id === "mechanic:fury_reduction" && (im.value == null || im.value >= 100));
      if (immune) blocked.push(u.key);
      else furyChanges[u.key] = (furyChanges[u.key] ?? 0) + points;
    }
    return blocked;
  };
  const add = (
    units: ScenarioUnit[],
    id: string,
    points: number,
    source: string,
    duration = 2,
    rule?: CombatRule,
    casterKey?: string,
  ) => {
    const blocked: string[] = [];
    for (const u of units) {
      const current = active[u.key];
      const immunity =
        id === "deathSeed"
          ? "death_seed"
          : id === "stun" ||
                id === "blind" ||
                id === "frozen" ||
                id === "collapse"
              ? id
              : undefined;
      if (
        blockedByState(
          current,
          id,
          rule?.buff ?? states[id as StatusId]?.kind === "buff",
          bypassDodge,
        ) ||
        (rule && isImmune(u, rule, current)) ||
        (immunity &&
          u.gear?.immunities?.some(
            (im) => im.mechanic_id === "mechanic:" + immunity,
          ))
      ) {
        blocked.push(u.key);
        continue;
      }
      const old = current.findIndex((e) => e.id === id);
      const applied = {
        id,
        rule,
        casterKey,
        ticks: rule?.periodic ? duration : undefined,
        points,
        source,
        through: round + duration - 1,
      };
      if (old < 0) current.push(applied);
      else if (Math.abs(points) >= Math.abs(current[old].points))
        current[old] = applied;
    }
    return blocked;
  };
  const gate = (
    key: string,
    effect: Allocation["effect"],
    label: string,
    source: string,
    units: ScenarioUnit[],
    limit: number,
    required = false,
    defaults: string[] = [],
  ) => {
    const eligible = units.map((u) => u.key),
      max = Math.min(limit, eligible.length);
    const fixed = required && limit >= eligible.length;
    const selected = [
      ...new Set(fixed ? eligible : (choices.groups[key] ?? defaults)),
    ]
      .filter((k) => eligible.includes(k))
      .slice(0, max);
    const entry: Allocation = {
      key,
      effect,
      label,
      source,
      eligible,
      selected,
      max,
      required,
      fixed,
      blocked: [],
    };
    allocations.push(entry);
    return { entry, targets: units.filter((u) => selected.includes(u.key)) };
  };
  for (const { side, id } of beastOrder(setup)) {
    const skill = beastSkill(id, round),
      source = beasts[id].name + " · R" + round;
    for (const effect of skill.effects) {
      const { action, audience, points, count } = effect;
      if (action === "heal") continue; // The hit workspace takes current HP as a scenario input.
      const friendly = audience.startsWith("all");
      const candidates = order.filter((u) => {
        const ally = u.rival === (side === "rival");
        if (ally !== friendly) return false;
        if (audience.endsWith("Support")) return u.role === "SUPPORT";
        if (audience.endsWith("Front"))
          return u.role === "ASSAULTER" || u.role === "VANGUARD";
        return true;
      });
      const selection =
        count === undefined
          ? undefined
          : gate(
              ["beast", side, id, round, action].join("/"),
              { id: action === "dispelEnemies" ? "DISPEL_BUFFS" : action === "cleanseAllies" ? "CLEANSE_DEBUFFS" : action },
              action === "dispelEnemies"
                ? "Dispel"
                : action === "cleanseAllies"
                  ? "Cleanse"
                  : states[action].name,
              source,
              candidates,
              count,
              true,
            );
      const targets = selection?.targets ?? candidates;
      if (action === "cleanseAllies" || action === "dispelEnemies")
        cleanse(targets, action === "cleanseAllies" ? "debuff" : "buff");
      else {
        const blocked = add(
          targets,
          action,
          points,
          source,
          effect.rounds ?? 1,
        );
        if (selection) selection.entry.blocked = blocked;
      }
    }
  }
  const remaining = [...order];
  while (remaining.length) {
    const speed = (v: ScenarioUnit) =>
      (v.speed ?? 0) *
      (1 +
        active[v.key].reduce(
          (sum, e) => sum + (activeModifiers(e).speed ?? 0),
          0,
        ) /
          100);
    remaining.sort((a, b) => speed(b) - speed(a));
    const u = remaining.shift()!;
    turnOrder?.push(u);
    if (u.key === pinned) {
      turnOrder?.push(...remaining);
      break;
    }
    // A one-turn burn ticks before the victim acts, including a skipped action.
    if (u.rank !== undefined)
      active[u.key] = active[u.key].flatMap((e) =>
        e.ticks
          ? e.ticks > 1
            ? [{ ...e, ticks: e.ticks - 1 }]
            : []
          : e.id === "burn"
            ? []
            : [e],
      );
    const turn = choices.turns[u.key] ?? {};
    if (turn.skip || (!pinned && !complete) || u.rank === undefined) continue;
    const allies = order.filter((v) => v.rival === u.rival),
      enemies = order.filter((v) => v.rival !== u.rival);
    bypassDodge = bypassesSuperDodge(u);
    const skill = mainSkill(u.mainSkill);
    if (skill && !turn.normal) {
      const source = u.name + " · " + skill.name;
      for (const effect of mainSkillEffects[skill.id]) {
        const { action, side, role, count, chance } = effect;
        const candidates = (
          side === "self" ? [u] : side === "ally" ? allies : enemies
        ).filter((v) => !role || v.role === role);
        if (action === "cleanse") {
          cleanse(candidates, "debuff");
          continue;
        }
        const selection =
          count !== undefined || chance !== undefined
            ? gate(
                [u.key, skill.id, action].join("/"),
                { id: action },
                (action === "changeFury" ? "Fury" : states[action].name) + (chance ? " · " + chance + "%" : ""),
                source,
                candidates,
                count ?? candidates.length,
                count !== undefined,
              )
            : undefined;
        const blocked = action === "changeFury" ? changeFury(selection?.targets ?? candidates, effect.points) : add(
          selection?.targets ?? candidates,
          action,
          effect.points,
          source,
          effect.rounds,
        );
        if (action === "burn") {
          for (const target of candidates) {
            if (blocked.includes(target.key)) continue;
            const burn = active[target.key].find(
              (e) => e.id === "burn" && e.source === source,
            );
            if (burn) {
              burn.casterKey = u.key;
              burn.through = round + 1;
            }
          }
        }
        if (selection) selection.entry.blocked = blocked;
      }
    }
    const scope = hitScope(u, turn);
    const pool = attackSelector(u, turn);
    const hittable = pool ? candidates(order, u, pool, u) : enemies;
    const isHit = (recipient: ScenarioUnit) =>
      scope === "all" ||
      turn.target === "all" ||
      turn.target === recipient.key ||
      (scope === "one" && hittable.length === 1) ||
      (turn.targets?.includes(recipient.key) ?? false);
    const resolvedHit = hittable.filter(isHit);
    function execute(
      wearer: ScenarioUnit,
      phase: CombatRule["phase"],
      uncertain = false,
    ) {
      const rules = (wearer.gear?.combat_program?.rules ?? []).filter(
        (r) => r.phase === phase,
      );
      // The skill attempts buffs and debuffs before its cleanse. Reactions follow the skill and its gear.
      for (const r of rules.sort(
        (a, b) => Number(isCleanse(a)) - Number(isCleanse(b)),
      )) {
        if (r.chance === 0) continue;
        const targetingHit = r.target.hit_targets;
        const undetermined =
          targetingHit &&
          !resolvedHit.length &&
          !turn.target &&
          !turn.targets?.length;
        const pool = targetingHit
          ? undetermined
            ? hittable
            : resolvedHit
          : order;
        const units = candidates(pool, wearer, r.target, u);
        if (!units.length) continue;
        const id = stateKey(r),
          source = wearer.name + " · " + r.source;
        const key = [u.key, wearer.key, r.key].join("/");
        const chance = r.chance != null && r.chance < 100;
        const reason = [
          r.label,
          chance ? r.chance + "%" : "",
          r.condition,
          r.target.ranking_key ? "Ranked target" : "",
        ]
          .filter(Boolean)
          .join(" · ");
        const limit =
          r.target.quantity ??
          (undetermined
            ? (attackSelector(u, turn)?.quantity ?? units.length)
            : r.target.ranking_key
              ? 1
              : units.length);
        if (
          uncertain &&
          r.action === "apply" &&
          !chance &&
          !r.condition &&
          !r.target.quantity &&
          !r.target.ranking_key
        ) {
          const reactionKey = ["reaction", wearer.key, r.key].join("/");
          const possible = reactions.get(reactionKey) ?? {
            effect: {
              id,
              rule: r,
              source,
              points: r.magnitude,
              through: round + (r.turns ?? 1) - 1,
              casterKey: wearer.key,
            },
            recipients: new Map<string, Round>(),
          };
          for (const v of units)
            if (
              !blockedByState(active[v.key], id, r.buff, bypassDodge) &&
              !isImmune(v, r, active[v.key])
            ) {
              if (!possible.recipients.has(v.key))
                possible.recipients.set(v.key, round);
            }
          reactions.set(reactionKey, possible);
          continue;
        }
        // Uncertain targeted reactions depend on which wearer actually took the hit.

        let targets = units,
          allocation: Allocation | undefined;
        if (
          uncertain ||
          undetermined ||
          chance ||
          r.condition ||
          r.target.quantity ||
          r.target.ranking_key
        ) {
          const result = gate(
            key,
            { id: isCleanse(r) ? r.action : id, rule: r },
            uncertain ? reason + " · possible hit" : reason,
            source,
            units,
            limit,
            !uncertain && !undetermined && !chance && !r.condition,
          );
          allocation = result.entry;
          if (phase === "hitTalent" || phase === "hitGear") allocation.hitBy = u.name;
          targets = result.targets;
          if (chance && r.shared) {
            allocation.shared = true;
            if (!allocation.selected.length) targets = [];
            else if (allocation.selected.length < allocation.max)
              allocation.required = true;
          }
        }
        if (isCleanse(r)) {
          cleanse(targets, r.action === "CLEANSE_DEBUFFS" ? "debuff" : "buff");
          continue;
        }
        const blocked = r.action === "changeFury"
          ? changeFury(targets, r.magnitude)
          : add(targets, id, r.magnitude, source, r.turns ?? 1, r, wearer.key);
        if (allocation) allocation.blocked = blocked;
      }
    }
    execute(u, turn.normal ? "normal" : "skill");
    if (!turn.normal) execute(u, "equipment");
    execute(u, "afterAttack");
    for (const recipient of hittable) {
      bypassDodge = bypassesSuperDodge(recipient);
      const hit = isHit(recipient);
      if (!hit) {
        if (!turn.target && !turn.targets?.length) {
          execute(recipient, "hitTalent", true);
          execute(recipient, "hitGear", true);
        }
        continue;
      }
      execute(recipient, "hitTalent");
      const talent = mainTalents.find((t) => recipient.id === "main:" + t.id);
      if (talent?.reaction) {
        const source = recipient.name + " · " + talent.name;
        const choose = (id: string, label: string, target: ScenarioUnit) => {
          const selection = gate(
            [u.key, recipient.key, talent.id, label].join("/"),
            { id },
            label,
            source,
            [target],
            1,
          );
          selection.entry.hitBy = u.name;
          return selection.targets.length > 0;
        };
        if (talent.reaction.startsWith("cleanse_")) {
          const chance = talent.reaction.split("_")[1];
          if (choose("CLEANSE_DEBUFFS", "Cleanse · " + chance + "%", recipient))
            cleanse([recipient], "debuff");
          if (
            talent.id === "tsunade" &&
            choose("CLEANSE_DEBUFFS", "Cleanse allies on death", recipient)
          )
            cleanse(enemies, "debuff");
        } else if (talent.reaction === "speed_fury") {
          add([recipient], "mainSpeed", 30, source, 1);
          if (choose("changeFury", "Recover 50 Fury · 80%", recipient))
            changeFury([recipient], 50);
        } else {
          const status =
            talent.reaction === "stun_80"
              ? "stun"
              : talent.reaction === "blind_80"
                ? "blind"
                : "frozen";
          const chance = talent.reaction === "freeze_ambiguous" ? "" : " · 80%";
          if (choose(status, states[status].name + chance, u))
            add([u], status, 0, source, 1);
        }
      }
      execute(recipient, "hitGear");
    }
  }
  for (const u of order) {
    const reduc = active[u.key].find((e) => e.id === "defense");
    if (!reduc) continue;
    const { targets } = gate(
      u.key + "/keepDefense",
      { id: reduc.id, rule: reduc.rule },
      "Defense ↓",
      reduc.source,
      [u],
      1,
      false,
      [u.key],
    );
    if (!targets.length)
      active[u.key] = active[u.key].filter((e) => e !== reduc);
  }
  return allocations;
}
