import { useState } from "react";
import {
  audiences,
  beasts,
  beastOrder,
  beastSkill,
  type BeastId,
  type BeastSetup,
  type Round,
} from "./combatBeasts";
import { states } from "./combatScenario";
import { useLocale } from "./i18n";

const skillLabels: Partial<Record<keyof typeof states, [string, string]>> = {
  wardDef: [
    "Defensa física y estratégica ↑",
    "Physical and strategy defense ↑",
  ],
  defense: [
    "Defensa física y estratégica ↓",
    "Physical and strategy defense ↓",
  ],
  attackUp: ["Ataque físico y estratégico ↑", "Physical and strategy attack ↑"],
  attackDown: [
    "Ataque físico y estratégico ↓",
    "Physical and strategy attack ↓",
  ],
  ccRes: ["Resistencia al CC ↑", "CC resistance ↑"],
  noBuff: ["Impide recibir buffs", "Prevents receiving buffs"],
  noHeal: ["Impide recibir curación", "Prevents healing"],
};

export function BeastPicker({
  side,
  setup,
  change,
}: {
  side: "own" | "rival";
  setup: BeastSetup;
  change: (id?: BeastId) => void;
}) {
  const es = useLocale() === "es";
  return (
    <label className="combat-selector combat-beast-picker">
      <span>{es ? "Bestia" : "Beast"}</span>
      <select
        aria-label={
          side === "own"
            ? es
              ? "Bestia propia"
              : "My beast"
            : es
              ? "Bestia rival"
              : "Opposing beast"
        }
        value={setup[side] ?? ""}
        onChange={(event) =>
          change((event.target.value || undefined) as BeastId | undefined)
        }
      >
        <option value="">{es ? "Sin bestia" : "No beast"}</option>
        {Object.entries(beasts).map(([id, b]) => (
          <option key={id} value={id}>
            {b.name}
          </option>
        ))}
      </select>
    </label>
  );
}
export function BeastOpening({
  setup,
  round,
  setRound,
  swap,
}: {
  setup: BeastSetup;
  round: Round;
  setRound: (r: Round) => void;
  swap: () => void;
}) {
  const es = useLocale() === "es",
    [open, setOpen] = useState(true),
    [skills, showSkills] = useState(false);
  const order = beastOrder(setup);
  if (!order.length && round === 1) return null;
  const sideName = (side: string) =>
    side === "own" ? (es ? "Propia" : "Mine") : es ? "Rival" : "Opponent";
  return (
    <section className="combat-beast-opening">
      <div className="combat-beast-line">
        <button aria-expanded={open} onClick={() => setOpen(!open)}>
          {open ? "▾" : "▸"} {es ? "Bestias" : "Beasts"}
        </button>
        <small>
          {es ? "Ronda" : "Round"} {round} ·{" "}
          {order
            .map((b) => beasts[b.id].name + " (" + sideName(b.side) + ")")
            .join(" → ") || (es ? "Sin bestia" : "No beast")}
        </small>
      </div>
      {open && (
        <>
          <div className="combat-beast-line">
            {([1, 2] as const).map((r) => (
              <button
                key={r}
                aria-pressed={round === r}
                onClick={() => setRound(r)}
              >
                {es ? "Ronda" : "Round"} {r}
              </button>
            ))}
            {order.length === 2 && (
              <button onClick={swap}>
                {es ? "Invertir orden" : "Swap beast order"}
              </button>
            )}
            {order.length > 0 && (
              <button
                aria-expanded={skills}
                onClick={() => showSkills(!skills)}
              >
                {es ? "Habilidades de la ronda" : "Round skills"}
              </button>
            )}
          </div>
          {round === 2 && (
            <small>
              {es
                ? "Se conservan los estados vigentes de la ronda 1. Los HP previos al golpe se ajustan manualmente."
                : "Surviving round 1 states carry over. Adjust pre-hit HP manually."}
            </small>
          )}
          {skills && (
            <div className="combat-beast-skills">
              {order.map(({ id, side }) => {
                const skill = beastSkill(id, round);
                return (
                  <div key={side}>
                    <strong>{skill.name}</strong>
                    <small>
                      {beasts[id].name} · {sideName(side)} ·{" "}
                      {es ? "Nivel" : "Level"} 40
                    </small>
                    <ul>
                      {skill.effects.map((e) => {
                        const label =
                          e.action === "heal"
                            ? es
                              ? "Curación (HP manuales)"
                              : "Heal (manual HP)"
                            : e.action === "cleanseAllies"
                              ? es
                                ? "Limpia debuffs disipables"
                                : "Cleanse removable debuffs"
                              : e.action === "dispelEnemies"
                                ? es
                                  ? "Disipa buffs disipables"
                                  : "Dispel removable buffs"
                                : (skillLabels[e.action]?.[es ? 0 : 1] ??
                                  states[e.action].name);
                        const duration = e.rounds
                          ? " · " +
                            e.rounds +
                            " " +
                            (es ? "ronda(s)" : "round(s)")
                          : e.action === "heal" ||
                              e.action === "cleanseAllies" ||
                              e.action === "dispelEnemies"
                            ? ""
                            : es
                              ? " · duración sin confirmar, solo esta ronda"
                              : " · duration unknown, this round only";
                        return (
                          <li key={e.action}>
                            {label}{" "}
                            {e.points !== 0 && Math.abs(e.points) + " %"} ·{" "}
                            {e.count
                              ? e.count + (es ? " al azar · " : " random · ")
                              : ""}
                            {audiences[e.audience][es ? 0 : 1]}
                            {duration}
                          </li>
                        );
                      })}
                    </ul>
                    {skill.note && <small>{skill.note[es ? 0 : 1]}</small>}
                  </div>
                );
              })}
            </div>
          )}
        </>
      )}
    </section>
  );
}
