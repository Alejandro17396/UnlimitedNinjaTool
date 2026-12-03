import { useState } from "react";
import { useLocale } from "./i18n";
import { states, type Active, type Allocation, type StatusId } from "./combatScenario";

type Category = "defensive" | "offensive" | "special";
const categories: Category[] = ["defensive", "offensive", "special"];
const names = {
  defensive: ["Defensivos", "Defensive"],
  offensive: ["Ofensivos", "Offensive"],
  special: ["Especiales", "Special"],
};
const defensive = new Set([
  "hp", "physical_defense", "strategy_defense", "defense", "avoid_injury", "final_damage_received",
  "final_damage_reduction", "counter_rate", "block_rate", "dodge_rate", "aid_rate",
  "resistance_to_ignore_defense", "weaken_enemy_attack", "physical_defense_shield", "strategy_defense_shield",
  "crit_damage_resistance", "penetration_damage_resistance", "s_crit_resistance", "s_block", "s_block_damage_resistance",
]);
const offensive = new Set([
  "attack", "physical_attack", "strategy_attack", "damage_rate", "final_damage", "ignore_defense",
  "defense_shield_resistance", "crit_rate", "crit_damage", "hit_rate", "punch_rate", "s_attack",
  "penetration_damage", "dot_damage", "attack_reduction_resistance", "s_crit", "s_block_resistance",
]);
function categoriesFor({ id, rule }: Allocation["effect"]): Category[] {
  if (rule?.control || rule?.periodic || (rule && rule.action !== "apply")) return ["special"];
  const stats = [...Object.keys(rule?.modifiers ?? {}), ...(states[id as StatusId]?.stats ?? [])];
  const result: Category[] = [];
  if (stats.some(stat => defensive.has(stat)) ||
      ["positionInterchange", "superDodge", "s_super_dodge", "snakeReduction", "dodgeUp"].includes(id)) result.push("defensive");
  if (stats.some(stat => offensive.has(stat)) || id === "pierceDown") result.push("offensive");
  return result.length ? result : ["special"];
}
type Group = {
  id: string;
  name: string;
  categories: Category[];
  active?: Active;
  choices: Allocation[];
};

export function CombatStateChoices({ unitKey, active, groups, choose }: {
  unitKey: string;
  active: Active[];
  groups: Allocation[];
  choose: (key: string, values: string[]) => void;
}) {
  const es = useLocale() === "es";
  const [category, selectCategory] = useState<Category>("defensive");
  const byId = new Map<string, Group>();
  const collect = (effect: Allocation["effect"], fallback: string) => {
    let group = byId.get(effect.id);
    if (!group) {
      let name = states[effect.id as StatusId]?.name ?? effect.rule?.label ?? fallback;
      if (effect.id === "finalDamageDown") name = es ? "Daño final infligido ↓" : "Final Damage dealt ↓";
      if (effect.id === "CLEANSE_DEBUFFS") name = es ? "Limpiar debuffs" : "Cleanse debuffs";
      if (effect.id === "DISPEL_BUFFS") name = es ? "Disipar buffs" : "Dispel buffs";
      group = { id: effect.id, name, categories: categoriesFor(effect), choices: [] };
      byId.set(effect.id, group);
    }
    return group;
  };
  for (const g of groups) {
    if (g.eligible.includes(unitKey)) collect(g.effect, g.label.split(" · ")[0]).choices.push(g);
  }
  for (const e of active) collect(e, e.id).active = e;
  const all = [...byId.values()];
  const visible = all.filter(g => g.categories.includes(category));
  const choice = (g: Allocation, group: Group, single: boolean) => {
    const selected = g.selected.includes(unitKey);
    const labelParts = g.label.split(" · ");
    const base = labelParts.shift();
    const builtin = states[g.effect.id as StatusId];
    if (base !== group.name && base !== g.effect.rule?.label && base !== builtin?.name) labelParts.unshift(base!);
    const counter = g.effect.rule?.modifiers.counter_rate;
    if (counter !== undefined) labelParts.unshift(counter + " % Counter Rate");
    const info = [g.source, ...labelParts.map(s => es && s === "possible hit" ? "golpe posible" : s)];
    if (g.hitBy) info.push((es ? "Golpe de " : "Hit by ") + g.hitBy);
    info.push(g.selected.length + "/" + g.max);
    if (g.required && g.selected.length < g.max) info.push(es ? "pendiente de asignar" : "unassigned");
    if (g.blocked.length) info.push(g.blocked.length + (es ? " bloqueados" : " blocked"));
    return <label key={g.key}>
      <input type="checkbox" checked={selected}
        disabled={g.fixed || (!selected && g.selected.length >= g.max)}
        onChange={() => choose(g.key, g.shared && g.max === g.eligible.length
          ? selected ? [] : g.eligible
          : selected ? g.selected.filter(k => k !== unitKey) : [...g.selected, unitKey])} />
      <span>{single && <strong>{group.name}</strong>}<small>{info.join(" · ")}</small></span>
    </label>;
  };
  const activeInfo = (g: Group) => g.active && <small className="combat-effect-active">
    {es ? "Activo" : "Active"} · {g.active.source}
  </small>;
  return <>
    <div className="combat-tabs combat-state-categories" role="group" aria-label={es ? "Categoría de estados" : "State category"}>
      {categories.map(c => <button key={c} type="button" aria-pressed={category === c} onClick={() => selectCategory(c)}>
        {names[c][es ? 0 : 1]} · {all.filter(g => g.categories.includes(c)).length}
      </button>)}
    </div>
    <div className="combat-choice-list">
      {visible.map(g => <div key={unitKey + "/" + g.id} className="combat-effect-group">
        {g.choices.length > 1 ? <details>
          <summary><strong>{g.name}</strong><small>{g.choices.length} {es ? "aplicaciones posibles" : "possible applications"}</small></summary>
          {g.choices.map(option => choice(option, g, false))}
        </details> : g.choices.length ? choice(g.choices[0], g, true) : <strong>{g.name}</strong>}
        {activeInfo(g)}
      </div>)}
      {!visible.length && <p>{es ? "Sin estados en esta categoría para este golpe." : "No states in this category for this hit."}</p>}
    </div>
  </>;
}
