import { CombatStateChoices } from "./CombatStateChoices";
import { attackSelector, candidates } from "./combatRules";
import { useLayoutEffect, useRef, useState } from "react";
import { t, useLocale } from "./i18n";
import { DetailsPopover } from "./ItemDetailsPopover";
import { Media } from "./Media";
import {
  hitScope,
  definition,
  states,
  type Choices,
  type Active,
  type ScenarioUnit,
  type Allocation,
  type TurnChoice,
} from "./combatScenario";
const icons = import.meta.glob<string>("./status-help/icons/*.png", {
  eager: true,
  query: "?url",
  import: "default",
});
const imageFor = (prefix: string) =>
  Object.entries(icons).find(([path]) =>
    path.split("/").pop()?.startsWith(prefix),
  )?.[1];
const iconMap = Object.fromEntries(
  Object.entries(states).map(([id, s]) => [
    id,
    s.icon ? imageFor(s.icon) : undefined,
  ]),
);
const statNames: Record<string, string[]> = {
  speed: ["velocidad", "speed"],
  fury: ["furia", "fury"],
  aid_rate: ["Aid Rate", "Aid Rate"],
  counter_rate: ["Counter Rate", "Counter Rate"],
  punch_rate: ["Punch Rate", "Punch Rate"],
  control_resistance: ["resistencia al CC", "CC resistance"],
  attack: ["ataque", "attack"],
  physical_defense: ["defensa física", "physical defense"],
  strategy_defense: ["defensa estratégica", "strategy defense"],
  damage_rate: ["Damage Rate", "Damage Rate"],
  final_damage: ["daño final", "final damage"],
  final_damage_reduction: [
    "mitigación del daño final recibido",
    "final damage mitigation when hit",
  ],
  avoid_injury: ["Avoid-Injury", "Avoid-Injury"],
  weaken_enemy_attack: ["reducción de ataque enemigo", "weaken enemy attack"],
};
export function StateStrip({
  items,
  edit,
  name,
}: {
  items: Active[];
  edit: () => void;
  name: string;
}) {
  const es = useLocale() === "es";
  const [offset, setOffset] = useState(0);
  const length = items.length;
  const scrollable = length > 5;
  const first = scrollable ? offset % length : 0;
  const visible = scrollable
    ? Array.from({ length: 5 }, (_, i) => items[(first + i) % length])
    : items;
  const stateLabel = es
    ? length === 1
      ? "estado"
      : "estados"
    : length === 1
      ? "state"
      : "states";
  const step = (direction: number) =>
    setOffset((i) => (i + direction + length) % length);
  return (
    <span className="combat-state-strip">
      <small className="combat-state-count" aria-live="polite">
        {length} {stateLabel}
      </small>
      {scrollable && (
        <button
          aria-label={es ? "Estados anteriores" : "Previous states"}
          onClick={() => step(-1)}
        >
          ‹
        </button>
      )}
      {visible.map((e) => {
        const s = definition(e);
        const icon = (s.icon && imageFor(s.icon.split("/").pop()!)) || iconMap[e.id];
        const note =
          e.id === "positionInterchange"
            ? es
              ? "Durante 2 rondas, el daño directo de habilidad contra el portador queda en 5. S.Crit, S.Block, penetración, daño periódico y Poisonous Wind atraviesan la protección."
              : "For 2 rounds, direct skill hits on the wearer deal 5 damage. S.Crit, S.Block, Pierce, damage over time and Poisonous Wind bypass this protection."
            : e.id === "super"
              ? es
                ? "Impide recibir debuffs nuevos."
                : "Blocks incoming debuffs."
              : e.id === "pain" || e.id === "noBuff"
                ? es
                  ? "Impide recibir buffs nuevos."
                  : "Blocks incoming buffs."
                : !s.stats.length
                  ? (e.rule?.description || s.name) +
                    (e.points ? " · " + Math.abs(e.points) + " %" : "")
                  : s.stats
                      .map(
                        (stat) =>
                          ((e.rule?.modifiers[stat] ?? e.points) > 0
                            ? "+"
                            : "") +
                          (e.rule?.modifiers[stat] ?? e.points) +
                          (stat === "fury" ? " " : "% ") +
                          (statNames[stat]?.[es ? 0 : 1] ?? stat),
                      )
                      .join(" · ");
        return (
          <DetailsPopover
            key={e.id}
            label={s.name + " · " + e.source}
            className="combat-status-icon"
            panelSize={{ width: 310, height: 150 }}
            content={
              <div className="combat-status-tip">
                <strong>{s.name}</strong>
                <p>{note}</p>
                <small>
                  {e.source} ·{" "}
                  {s.removable
                    ? es
                      ? "Limpiable"
                      : "Removable"
                    : es
                      ? "No limpiable"
                      : "Unremovable"}
                </small>
              </div>
            }
          >
            {icon ? (
              <img src={icon} alt={s.name} />
            ) : (
              <span aria-label={s.name}>
                {s.name
                  .split(" ")
                  .map((w) => w[0])
                  .join("")}
              </span>
            )}
          </DetailsPopover>
        );
      })}
      {scrollable && (
        <button
          aria-label={es ? "Estados siguientes" : "Next states"}
          onClick={() => step(1)}
        >
          ›
        </button>
      )}
      <button
        type="button"
        className="combat-state-edit"
        aria-label={(es ? "Editar estados de " : "Edit states for ") + name}
        onClick={edit}
      >
        {es ? "Editar" : "Edit"}
      </button>
    </span>
  );
}
export function Opening({
  order,
  pinned,
  choices,
  update,
  partial,
  enabled,
  setEnabled,
  editStates,
}: {
  order: ScenarioUnit[];
  pinned?: string;
  choices: Choices;
  update: (id: string, delta: TurnChoice) => void;
  partial: boolean;
  enabled: boolean;
  setEnabled: (v: boolean) => void;
  editStates: (key: string) => void;
}) {
  const es = useLocale() === "es",
    [open, setOpen] = useState(true),
    [editing, setEditing] = useState("");
  const u = order.find((f) => f.key === editing),
    turn = u ? (choices.turns[u.key] ?? {}) : {};
  const pinnedIndex = order.findIndex((f) => f.key === pinned);
  const earlier = u && order.indexOf(u) < pinnedIndex;
  const scope = u && hitScope(u, turn);
  const selector = u && attackSelector(u, turn);
  const enemies =
    u && selector
      ? candidates(order, u, selector, u)
      : order.filter((v) => v.rival !== u?.rival);
  return (
    <section className="combat-opening">
      <div className="opening-heading">
        <button
          className="opening-toggle"
          aria-expanded={open}
          onClick={() => {
            setOpen(!open);
            setEditing("");
          }}
        >
          {open ? "▾" : "▸"} {t("battleOrder")}
        </button>
        <label>
          <input
            type="checkbox"
            checked={enabled}
            onChange={(e) => setEnabled(e.target.checked)}
          />
          {es ? "Aplicar estados al golpe" : "Apply states to hit"}
        </label>
      </div>
      {open && (
        <>
          <div className="combat-timeline">
            {order.map((f, index) => {
              const phase =
                f.key === pinned
                  ? "pinned"
                  : choices.turns[f.key]?.skip
                    ? "skip"
                    : f.rank === undefined || pinnedIndex < 0
                      ? "unknown"
                      : index < pinnedIndex
                        ? "acted"
                        : "later";
              const label = {
                pinned: "◆ " + t("battlePinned"),
                skip: es ? "× Omite turno" : "× Skips turn",
                acted: es ? "✓ Actuó" : "✓ Acted",
                later: es ? "Después" : "Later",
                unknown: t("pvpUnknown"),
              }[phase];
              return (
                <button
                  key={f.key}
                  data-turn={f.key}
                  data-side={f.rival ? "rival" : "own"}
                  data-phase={phase}
                  aria-pressed={editing === f.key}
                  onClick={() => setEditing(editing === f.key ? "" : f.key)}
                  title={[
                    f.name,
                    t(f.rival ? "pvpEnemy" : "pvpMine"),
                    f.speed?.toLocaleString(es ? "es" : "en") ??
                      t("pvpUnknown"),
                  ].join(" · ")}
                >
                  <span className="combat-turn-heading" aria-hidden="true">
                    <Media
                      id={f.portrait}
                      name={f.name}
                      className="combat-turn-portrait"
                    />
                    <b data-medal={f.rank}>{f.rank ?? "?"}</b>
                  </span>
                  <span className="combat-turn-name">{f.name}</span>
                  <small className="combat-turn-phase">{label}</small>
                </button>
              );
            })}
          </div>
          {partial && <small>{t("pvpPartial")}</small>}
          {order.some(
            (f, i) =>
              f.rank !== undefined && i > 0 && order[i - 1].rank === f.rank,
          ) && (
            <small>
              {es
                ? "Empate de velocidad. El escenario usa el orden mostrado."
                : "Speed tie. The scenario uses the displayed order."}
            </small>
          )}
          {u && (
            <div className="combat-turn-editor">
              <strong>{u.name}</strong>
              {u.key === pinned ? (
                <small>{t("battlePinned")}</small>
              ) : (
                <>
                  <label>
                    <input
                      type="checkbox"
                      checked={!turn.skip}
                      onChange={(e) =>
                        update(u.key, { skip: !e.target.checked })
                      }
                    />
                    {es ? "Usa su habilidad" : "Uses skill"}
                  </label>
                  {!turn.skip && (
                    <>
                      {u.gear?.combat_program?.awake_target && !turn.normal && (
                        <label>
                          <input
                            type="checkbox"
                            checked={turn.awakeSkill ?? u.stage !== "BASE"}
                            onChange={(e) =>
                              update(u.key, {
                                awakeSkill: e.target.checked,
                                target: undefined,
                              })
                            }
                          />
                          {es ? "Habilidad despertada" : "Awakened skill"}
                        </label>
                      )}
                      {u.gear?.combat_program?.normal_target && (
                        <label>
                          <input
                            type="checkbox"
                            checked={!!turn.normal}
                            onChange={(e) =>
                              update(u.key, {
                                normal: e.target.checked,
                                target: undefined,
                                targets: undefined,
                              })
                            }
                          />
                          {es ? "Ataque normal" : "Normal attack"}
                        </label>
                      )}
                      {scope === "subset" ? (
                        <span>
                          {enemies.map((v) => (
                            <label key={v.key}>
                              <input
                                type="checkbox"
                                checked={turn.targets?.includes(v.key) ?? false}
                                disabled={
                                  !turn.targets?.includes(v.key) &&
                                  (turn.targets?.length ?? 0) >=
                                    (attackSelector(u, turn)?.quantity ??
                                      enemies.length)
                                }
                                onChange={(e) =>
                                  update(u.key, {
                                    targets: e.target.checked
                                      ? [...(turn.targets ?? []), v.key]
                                      : turn.targets?.filter(
                                          (k) => k !== v.key,
                                        ),
                                  })
                                }
                              />
                              {v.name}
                            </label>
                          ))}
                        </span>
                      ) : scope === "all" ? (
                        <small>
                          {es ? "Golpea a todos" : "Hits all enemies"}
                        </small>
                      ) : (
                        <label>
                          {t("hitTarget")}{" "}
                          <select
                            value={
                              scope === "one" && enemies.length === 1
                                ? enemies[0].key
                                : (turn.target ?? "")
                            }
                            disabled={scope === "one" && enemies.length === 1}
                            onChange={(e) =>
                              update(u.key, { target: e.target.value })
                            }
                          >
                            <option value="">{t("battleUndecided")}</option>
                            {scope === "unspecified" && (
                              <option value="all">
                                {es ? "Todos" : "All"}
                              </option>
                            )}
                            {enemies.map((v) => (
                              <option key={v.key} value={v.key}>
                                {v.name}
                              </option>
                            ))}
                          </select>
                        </label>
                      )}
                    </>
                  )}
                  {!earlier && (
                    <small>
                      {es
                        ? "Actúa después del golpe fijado."
                        : "Acts after the pinned hit."}
                    </small>
                  )}
                </>
              )}
              {enabled && (
                <button onClick={() => editStates(u.key)}>
                  {es ? "Estados antes del golpe" : "States before hit"}
                </button>
              )}
              <button onClick={() => setEditing("")}>{t("close")}</button>
            </div>
          )}
        </>
      )}
    </section>
  );
}
export function StateEditor({
  unit,
  team,
  navigate,
  active,
  groups,
  choose,
  close,
}: {
  unit: ScenarioUnit;
  team: ScenarioUnit[];
  navigate: (key: string) => void;
  active: Active[];
  groups: Allocation[];
  choose: (key: string, values: string[]) => void;
  close: () => void;
}) {
  const es = useLocale() === "es";
  const position = team.findIndex((f) => f.key === unit.key);
  const panel = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    // Reveal the inline editor even if the stat sheets below it were scrolled.
    panel.current?.closest(".combat-lower")?.scrollTo({ top: 0 });
  }, [unit.key]);
  const title =
    (es ? "Estados antes del golpe" : "States before hit") + " · " + unit.name;
  const arrow = (step: number) => (
    <button
      type="button"
      disabled={team.length < 2}
      aria-label={t(step < 0 ? "battlePrevNinja" : "battleNextNinja")}
      onClick={() =>
        navigate(team[(position + step + team.length) % team.length].key)
      }
    >
      {step < 0 ? "‹" : "›"}
    </button>
  );
  return (
    <section ref={panel} className="combat-inline-editor" aria-label={title}>
      <div className="combat-editor-heading">
        {arrow(-1)}
        <strong>{title}</strong>
        {arrow(1)}
        <small>
          {t(unit.rival ? "pvpEnemy" : "pvpMine")} · {position + 1}/
          {team.length}
        </small>
        <button className="combat-editor-close" onClick={close}>
          {t("close")}
        </button>
      </div>
      <CombatStateChoices unitKey={unit.key} active={active} groups={groups} choose={choose} />
    </section>
  );
}
