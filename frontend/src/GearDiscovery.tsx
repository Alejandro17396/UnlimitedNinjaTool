import { displayLabel } from "./i18n/presentation";
import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type ComponentProps,
} from "react";
import type { GuidedDiscovery } from "./GuidedDiscovery";
import { useLocale } from "./i18n";
import { controlText as x } from "./ControlDiscovery";
import { errorMessage } from "./api";
import { Media } from "./Media";
import { Pager } from "./Pager";
import { StatusText } from "./StatusHelp";
import { MechanicalBand, mechanicalBandLabel as band } from "./MechanicalBand";
import { metricLabels } from "./MechanicalDiscovery";
import {
  gearApi,
  gearRequest,
  gearRequirementCount,
  emptyGearSession,
  type GearKind,
  type GearSession,
  type GearCard,
  type GearResponse,
  type GearExplanation,
  type GearProfile,
  type GearSide,
  type StateApplication,
} from "./gearApi";
import type { MechanicalLayer } from "./mechanicalApi";

const profiles: GearProfile[] = [
  "TANKING",
  "DAMAGE",
  "ANTI_CONTROL",
  "STATE_APPLICATION",
  "CC_BOOST",
];
const profileLabel = (p: GearProfile) =>
  ({
    TANKING: x("Tanking", "Tanqueo"),
    DAMAGE: x("Damage", "Daño"),
    ANTI_CONTROL: x("Anti-Control", "Anticontrol"),
    CC_BOOST: x("CC Boost", "Potenciación CC"),
    STATE_APPLICATION: x("State Application", "Aplicación de estados"),
  })[p];
const sideLabel = (s: GearSide) =>
  s === "WEARER"
    ? x("Wearer", "Portador")
    : s === "FRIENDLY"
      ? x("Your side", "Tu lado")
      : x("Enemies", "Enemigos");
const layerLabel = (l: string) =>
  ({
    DR_AIR: "DR/AIR",
    FINAL_DAMAGE: displayLabel("Final Damage"),
    ATTACK_DEFENSE: "ATK/DEF",
    ANTI_CONTROL: x("CC Resistance", "Resistencia CC"),
  })[l] ?? l;
const number = (n: number) => String(Math.round(n * 100) / 100);
const removalLabel = (a: StateApplication) =>
  a.removal_policy === "CLEANSABLE"
    ? x("Removable", "Limpiable")
    : a.removal_policy === "UNCLEANSABLE" ||
        a.removal_policy === "UNDISPELLABLE"
      ? x("Nonremovable", "No limpiable")
      : x("Removal unknown", "Limpieza sin determinar");
const triggerLabel = (s: string) =>
  ({
    ON_SKILL: x("On skill", "Al usar la habilidad"),
    ON_ATTACKED: x("When hit", "Al recibir un golpe"),
    ON_ATTACK: x("On attack", "Al atacar"),
  })[s] ?? s;

function Requirements({ card, minimum }: { card: GearCard; minimum: string }) {
  return (
    <>
      <section className="mechanical-fulfillment">
        <strong>
          {card.met}/{card.total} {x("at", "en")} {band(minimum)}+
        </strong>
      </section>
      <div className="gear-requirements">
        {card.requirements.map((r) => (
          <div
            className="mechanical-card-profile"
            key={`${r.profile}:${r.side}`}
          >
            <MechanicalBand band={r.band}>
              {sideLabel(r.side)} · {profileLabel(r.profile)} — {band(r.band)}
            </MechanicalBand>
            <small>
              {r.profile === "STATE_APPLICATION"
                ? x(
                    `${r.distinct_states} distinct states · ${r.nonremovable_states} nonremovable`,
                    `${r.distinct_states} estados distintos · ${r.nonremovable_states} no limpiables`,
                  )
                : r.layer === "ATTACK_DEFENSE"
                  ? layerLabel(r.layer)
                  : `${r.layer ? layerLabel(r.layer) : "Control Rate"} · ${number(r.value ?? 0)} pp`}
              {r.provisional && ` · ${x("Provisional", "Provisional")}`}
            </small>
          </div>
        ))}
      </div>
    </>
  );
}

function GearWhy({
  e,
  minimum,
  close,
}: {
  e: GearExplanation;
  minimum: string;
  close: () => void;
}) {
  const panel = useRef<HTMLElement>(null);
  useEffect(() => {
    panel.current?.focus({ preventScroll: true });
  }, []);
  const selected = e.card.requirements;
  const metrics = new Set(
    e.layers
      .filter((a) => selected.some((r) => r.profile === a.profile))
      .flatMap((a) => a.layers.flatMap((l) => l.components)),
  );
  const destinations = new Set(
    selected
      .filter((r) => r.profile === "STATE_APPLICATION")
      .map((r) => r.side),
  );
  return (
    <article
      className="gd-explanation"
      tabIndex={-1}
      ref={panel}
      aria-label={`${x("Why", "Por qué")} ${e.card.entity.name}`}
    >
      <button onClick={close}>{x("Close Why?", "Cerrar explicación")}</button>
      <h3>{e.card.entity.name}</h3>
      <p>
        {x("Complete set", "Set completo")} ·{" "}
        {x("Maximum recorded refinement", "Refinamiento máximo registrado")} ·{" "}
        {e.card.stage}
      </p>
      <Requirements card={e.card} minimum={minimum} />
      {e.card.atk_def_tie_break && (
        <p>
          {x("ATK/DEF tie-break", "Desempate ATK/DEF")}: √(
          {number(e.card.atk_def_tie_break.defense_ratio)} ×{" "}
          {number(e.card.atk_def_tie_break.suppression_ratio)}) ={" "}
          <strong>{number(e.card.atk_def_tie_break.index)}</strong>.{" "}
          {x(
            "Geometric mean of defense/median and suppression/median, with equal weight. Orders equal bands for Tanking in ATK/DEF; it does not change the band or estimate damage received.",
            "Media geométrica de defensa/mediana y supresión/mediana, con igual peso. Ordena bandas iguales al buscar tanqueo en ATK/DEF; no modifica la banda ni estima daño recibido.",
          )}
        </p>
      )}
      <p>
        {x(
          "Numerical bonuses apply to the wearer. Event-triggered states are evaluated separately.",
          "Las bonificaciones numéricas corresponden al portador. Los estados activados por eventos se valoran por separado.",
        )}
      </p>
      <p>
        {x(
          "Complete totals include all active set bonuses once, at maximum recorded refinement. Physical and strategy defenses are separate channels. Weaken Enemy Attack protects the wearer and contributes to Tanking in ATK/DEF; it does not lower every enemy's stored Attack.",
          "Los totales completos suman una vez todas las bonificaciones activas del set, al máximo refinamiento registrado. Las defensas física y estratégica son canales separados. Weaken Enemy Attack protege al portador y cuenta para tanqueo en ATK/DEF; no modifica el ataque global de los enemigos.",
        )}
      </p>
      <p>
        {x("Compatible wearer example", "Ejemplo de portador compatible")}:{" "}
        {e.card.wearer} · {displayLabel(e.card.nature)}.{" "}
        {x(
          "Restricted bonuses require this compatible context.",
          "Las bonificaciones restringidas requieren un contexto compatible como este.",
        )}
      </p>
      <details open>
        <summary>
          {x("Comparison with this catalogue", "Comparación con este catálogo")}
        </summary>
        <p>
          {x(
            "Each component uses this category's MAX catalogue, its median and percentile. Adding new sets updates the reference. Exceptional is never guaranteed.",
            "Cada componente utiliza el catálogo MAX de esta categoría, su mediana y percentil. Al añadir sets se actualiza la referencia. No se fuerza una valoración Exceptional.",
          )}
        </p>
        {selected.some((r) => r.profile === "TANKING") && (
          <p>
            {x(
              "Tanking ATK/DEF components must satisfy both percentile and magnitude thresholds. An outlier cannot bypass the magnitude threshold for Exceptional.",
              "Los componentes de tanqueo ATK/DEF deben cumplir los umbrales de percentil y magnitud. Un valor atípico no puede saltarse el requisito de magnitud para Exceptional.",
            )}
          </p>
        )}
        <ul>
          {selected.map((r) => (
            <li key={`${r.profile}:${r.side}`}>
              <strong>
                {sideLabel(r.side)} · {profileLabel(r.profile)}
              </strong>
              : {band(r.band)}
              {r.normalization &&
                ` · ${x("Value", "Valor")} ${number(r.normalization.value)} · ${x("Median", "Mediana")} ${number(r.normalization.population_median)} · ${x("Percentile", "Percentil")} ${number(r.normalization.raw_percentile * 100)}`}
            </li>
          ))}
        </ul>
      </details>
      {metrics.size > 0 && (
        <table>
          <caption>
            {x(
              "Independent numerical components",
              "Componentes numéricos independientes",
            )}
          </caption>
          <thead>
            <tr>
              <th>{x("Component", "Componente")}</th>
              <th>{x("General", "General")}</th>
              <th>{x("Band", "Valoración")}</th>
              <th>{x("Catalogue reference", "Referencia del catálogo")}</th>
            </tr>
          </thead>
          <tbody>
            {e.values
              .filter((v) => metrics.has(v.metric))
              .map((v) => (
                <tr key={v.metric}>
                  <td>
                    {v.metric === "WEAKEN_ENEMY_ATTACK"
                      ? x(
                          "Weaken Enemy Attack (wearer suppression)",
                          "Weaken Enemy Attack (supresión contra el portador)",
                        )
                      : v.metric === "ENEMY_ATTACK"
                        ? x(
                            "Enemy ATK reduction (debuff)",
                            "Reducción de ATK enemigo (debuff)",
                          )
                        : metricLabels[v.metric]}
                  </td>
                  <td>{number(v.general_floor)} pp</td>
                  <td>
                    <MechanicalBand band={v.band} />
                  </td>
                  <td>
                    {v.normalization
                      ? `${x("Median", "Mediana")} ${number(v.normalization.population_median)}${v.normalization.n == null ? "" : ` · n=${v.normalization.n}`}${v.normalization.shrunk_percentile == null ? "" : ` · ${x("Adjusted percentile", "Percentil ajustado")} ${number(v.normalization.shrunk_percentile * 100)}%`}${v.normalization.ratio_to_median == null ? "" : ` · ${x("Ratio to median", "Relación con la mediana")} ${number(v.normalization.ratio_to_median)}`}`
                      : "—"}
                  </td>
                </tr>
              ))}
          </tbody>
        </table>
      )}
      <p>
        {x(
          "HP survivability (separate)",
          "Supervivencia por HP (por separado)",
        )}
        : {number(e.hp_survivability)} pp
      </p>
      {destinations.size > 0 && (
        <section className="gear-state-evidence">
          <h4>{x("State applications", "Aplicaciones de estados")}</h4>
          <p>
            {x(
              "Nonremovable states weigh 3; removable states weigh 1. Confirmed activation procs scale that weight. Repeated states and alternative outcomes do not add extra states. CC rates are retained as published and do not represent a final success probability.",
              "Los estados no limpiables pesan 3; los limpiables, 1. La probabilidad de activación confirmada ajusta ese peso. Repeticiones y resultados alternativos no suman estados extra. Las tasas CC se conservan como están publicadas y no representan una probabilidad final de éxito.",
            )}
          </p>
          <ul>
            {e.states
              .filter((s) => destinations.has(s.side))
              .map((s) => (
                <li key={s.locator}>
                  <strong>
                    <StatusText
                      text={s.name}
                      reference={
                        s.status_id
                          ? {
                              status_id: s.status_id,
                              magnitude:
                                typeof s.intensity === "number"
                                  ? s.intensity
                                  : (s.intensity as { value?: number } | null)
                                      ?.value,
                              removal_policy: s.removal_policy,
                            }
                          : undefined
                      }
                    />
                  </strong>{" "}
                  · {sideLabel(s.side)} · {removalLabel(s)}
                  {s.description && (
                    <p className="original-text">{s.description}</p>
                  )}
                  <p>
                    {triggerLabel(s.trigger)}
                    {s.duration_rounds != null &&
                      ` · ${s.duration_rounds} ${x("rounds", "rondas")}`}
                    {s.chance != null &&
                      ` · ${number(s.chance)}% ${s.chance_semantics === "ACTIVATION_PROC" ? x("activation proc", "probabilidad de activación") : x("published CC rate; final chance unresolved", "tasa CC publicada; probabilidad final sin determinar")}`}
                  </p>
                  <p>
                    {x("Contribution", "Contribución")}:{" "}
                    {s.contribution == null
                      ? x("Unclassified", "Sin clasificar")
                      : number(s.contribution)}
                    {s.choice_group &&
                      ` · ${x("Alternative outcome", "Resultado alternativo")}`}
                  </p>
                  {s.source && (
                    <blockquote className="gd-source">
                      <StatusText text={s.source} />
                    </blockquote>
                  )}
                  {s.notes.map((note, i) => (
                    <p className="muted" key={i}>
                      {note}
                    </p>
                  ))}
                  <details>
                    <summary>
                      {x("Target and source", "Destino y fuente")}
                    </summary>
                    <pre>{JSON.stringify(s.target, null, 2)}</pre>
                    <pre>
                      {JSON.stringify(
                        { intensity: s.intensity, mechanics: s.mechanics },
                        null,
                        2,
                      )}
                    </pre>
                    <small>{s.locator}</small>
                  </details>
                </li>
              ))}
          </ul>
        </section>
      )}
      {e.notes.length > 0 && (
        <details>
          <summary>{x("Catalogue notes", "Notas del catálogo")}</summary>
          <ul>
            {e.notes.map((n, i) => (
              <li key={i}>{n}</li>
            ))}
          </ul>
        </details>
      )}
      <details>
        <summary>
          {x(
            "Numerical evidence and conditions",
            "Evidencia numérica y condiciones",
          )}
        </summary>
        <pre>{JSON.stringify(e.numerical_evidence, null, 2)}</pre>
      </details>
    </article>
  );
}

export function GearDiscovery(
  props: ComponentProps<typeof GuidedDiscovery> & {
    kind: GearKind;
    active?: boolean;
  },
) {
  useLocale();
  const { kind, active = true } = props;
  const [q, setQ] = useState<GearSession>(
    () => props.session.gear?.[kind] ?? emptyGearSession(),
  );
  const serialized = JSON.stringify(gearRequest(kind, q));
  const request = useMemo(
    () => JSON.parse(serialized) as ReturnType<typeof gearRequest>,
    [serialized],
  );
  const [response, setResponse] = useState<GearResponse>();
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [selected, setSelected] = useState<string>();
  const [why, setWhy] = useState<GearExplanation>();
  const [whyError, setWhyError] = useState("");
  const [page, setPage] = useState(0);
  const list = useRef<HTMLElement>(null);
  const count = gearRequirementCount(q);
  const usesStates = q.profiles.includes("STATE_APPLICATION");
  const usesLayer = q.profiles.some((p) => p === "TANKING" || p === "DAMAGE");
  const category = kind === "EQUIPMENT" ? "Equipment" : "Accessories";
  function update(patch: Partial<GearSession>) {
    const next = { ...q, ...patch };
    if (
      next.match_count != null &&
      next.match_count >= gearRequirementCount(next)
    )
      next.match_count = null;
    setQ(next);
    props.update({ gear: { ...props.session.gear, [kind]: next } });
  }
  useEffect(() => {
    if (!active) return;
    let live = true;
    setSelected(undefined);
    setWhy(undefined);
    setPage(0);
    setError("");
    if (request.profiles.length === 0) {
      setLoading(false);
      setResponse(undefined);
      return;
    }
    setLoading(true);
    gearApi
      .discover(request)
      .then((r) => {
        if (live) setResponse(r);
      })
      .catch((e) => {
        if (live) setError(errorMessage(e));
      })
      .finally(() => {
        if (live) setLoading(false);
      });
    return () => {
      live = false;
    };
  }, [request, active]);
  useEffect(() => {
    if (!active) return;
    let live = true;
    setWhy(undefined);
    setWhyError("");
    if (selected)
      gearApi
        .explain(selected, request)
        .then((e) => {
          if (live) setWhy(e);
        })
        .catch((e) => {
          if (live) setWhyError(errorMessage(e));
        });
    return () => {
      live = false;
    };
  }, [selected, request, active]);
  const pages = Math.max(1, Math.ceil((response?.total ?? 0) / 8));
  return (
    <section
      className="discovery guided-discovery gear-discovery"
      aria-label={x(
        "Complete set discovery",
        "Descubrimiento de sets completos",
      )}
    >
      <header className="dsc-header">
        <div>
          <span className="eyebrow">
            {kind === "EQUIPMENT"
              ? x("Equipment", "Equipos")
              : x("Accessories", "Accesorios")}
          </span>
          <h2>{x("Guided Discovery", "Descubrimiento guiado")}</h2>
        </div>
        <p className="muted gd-intro">
          {x(
            "Complete sets at maximum recorded refinement. Numerical bonuses always apply to the wearer.",
            "Sets completos al refinamiento máximo registrado. Las bonificaciones numéricas siempre corresponden al portador.",
          )}
        </p>
        <button
          className="gd-link"
          onClick={() => props.onAdvancedFilters(category)}
        >
          {x("Advanced Filters →", "Filtros avanzados →")}
        </button>
      </header>
      <div className="dsc-toolbar mechanical-toolbar gear-toolbar">
        <div className="dsc-toolbar-row">
          <fieldset className="gd-profiles">
            <legend>
              {x(
                "Profiles · all contributions required",
                "Perfiles · todas las contribuciones requeridas",
              )}
            </legend>
            <div className="gd-chips">
              {profiles.map((p) => (
                <label
                  key={p}
                  className="gd-chip mechanical-profile-chip"
                  data-selected={q.profiles.includes(p)}
                >
                  <input
                    type="checkbox"
                    checked={q.profiles.includes(p)}
                    onChange={() =>
                      update({
                        profiles: q.profiles.includes(p)
                          ? q.profiles.filter((v) => v !== p)
                          : [...q.profiles, p],
                      })
                    }
                  />
                  {profileLabel(p)}
                </label>
              ))}
            </div>
          </fieldset>
          <fieldset
            className="gd-choice gear-destination"
            disabled={!usesStates}
          >
            <legend>{x("State destination", "Destino de los estados")}</legend>
            <div className="gd-segmented">
              {(["ANY", "FRIENDLY", "ENEMIES", "BOTH"] as const).map((d) => (
                <button
                  type="button"
                  key={d}
                  disabled={!usesStates}
                  aria-pressed={q.destination === d}
                  onClick={() => update({ destination: d })}
                >
                  {
                    {
                      ANY: x("Any", "Cualquiera"),
                      FRIENDLY: x("Your side", "Tu lado"),
                      ENEMIES: x("Enemies", "Enemigos"),
                      BOTH: x("Both sides", "Ambos lados"),
                    }[d]
                  }
                </button>
              ))}
            </div>
          </fieldset>
          <label className="mechanical-match-control">
            {x("Match", "Cumplimiento")} · {count}{" "}
            {x("requirements", "requisitos")}
            <select
              aria-label={x("Match", "Cumplimiento")}
              value={q.match_count ?? "ALL"}
              disabled={count <= 1}
              onChange={(e) =>
                update({
                  match_count:
                    e.target.value === "ALL" ? null : Number(e.target.value),
                })
              }
            >
              <option value="ALL">
                {x("All", "Todos")} ({count})
              </option>
              {Array.from(
                { length: Math.max(0, count - 1) },
                (_, i) => count - i - 1,
              ).map((n) => (
                <option key={n} value={n}>
                  {x(`At least ${n} of ${count}`, `Al menos ${n} de ${count}`)}
                </option>
              ))}
            </select>
            <small>
              {x(
                "Every selected contribution must exist.",
                "Cada contribución seleccionada debe existir.",
              )}
            </small>
          </label>
        </div>
        <p className="muted gear-destination-note">
          {usesStates
            ? x(
                "Your side includes wearer and allies. This destination only affects State Application; numerical profiles stay on the wearer.",
                "Tu lado incluye al portador y sus aliados. El destino solo afecta a Aplicación de estados; los perfiles numéricos siguen siendo del portador.",
              )
            : x(
                "Select State Application to choose a destination.",
                "Selecciona Aplicación de estados para elegir su destino.",
              )}
        </p>
        <details className="gd-refine" open>
          <summary>{x("Refine", "Afinar")}</summary>
          <div className="mechanical-refine-grid gear-refine-grid">
            <fieldset className="gd-choice mechanical-minimum">
              <legend>{x("Minimum", "Mínimo")}</legend>
              <div className="gd-segmented">
                {(["MINOR", "MODERATE", "HIGH", "VERY_HIGH"] as const).map(
                  (m) => (
                    <button
                      type="button"
                      key={m}
                      aria-label={`${band(m)} or better`}
                      aria-pressed={q.min_band === m}
                      onClick={() => update({ min_band: m })}
                    >
                      {band(m)}+
                    </button>
                  ),
                )}
              </div>
            </fieldset>
            <label>
              {x("Layer", "Capa")}
              <select
                aria-label={x("Layer", "Capa")}
                value={q.layer ?? "ALL"}
                disabled={!usesLayer}
                onChange={(e) =>
                  update({
                    layer:
                      e.target.value === "ALL"
                        ? null
                        : (e.target.value as MechanicalLayer),
                  })
                }
              >
                <option value="ALL">
                  {x("Best valid layer", "Mejor capa válida")}
                </option>
                {["DR_AIR", "FINAL_DAMAGE", "ATTACK_DEFENSE"].map((l) => (
                  <option key={l} value={l}>
                    {layerLabel(l)}
                  </option>
                ))}
              </select>
            </label>
            <p className="muted gear-complete-note">
              {x("Full set", "Set completo")} ·{" "}
              {kind === "EQUIPMENT" ? "6" : "8"} {x("pieces", "piezas")} · MAX
            </p>
          </div>
        </details>
      </div>
      <div className="dsc-body mechanical-body">
        <section
          ref={list}
          className="gd-pane mechanical-result-list"
          tabIndex={0}
          aria-label={x("Set discovery results", "Resultados de sets")}
        >
          {q.profiles.length === 0 ? (
            <p className="gd-empty">
              {x(
                "Select at least one profile.",
                "Selecciona al menos un perfil.",
              )}
            </p>
          ) : loading ? (
            <p role="status">
              {x("Evaluating complete sets…", "Evaluando sets completos…")}
            </p>
          ) : error ? (
            <p role="alert">{error}</p>
          ) : (
            response && (
              <>
                <p className="mechanical-order">
                  {response.total} {x("results", "resultados")} ·{" "}
                  {response.evaluated} {x("sets evaluated", "sets evaluados")}.{" "}
                  {x(
                    "Ordered by requirements met, then Exceptional, Very High, High…",
                    "Ordenados por requisitos cumplidos, después Exceptional, Very High, High…",
                  )}
                </p>
                {response.total === 0 && (
                  <p className="gd-empty">
                    {x(
                      "No complete sets meet this query. Lower Minimum or Match; every selected contribution must still exist.",
                      "Ningún set completo cumple esta búsqueda. Reduce el mínimo o el cumplimiento; todas las contribuciones seleccionadas deben seguir existiendo.",
                    )}
                  </p>
                )}
                {usesStates && response.unclassified_states > 0 && (
                  <p className="muted">
                    {x(
                      `${response.unclassified_states} sets have state details pending classification. Check catalogue notes in Why?.`,
                      `${response.unclassified_states} sets tienen detalles de estados pendientes de clasificar. Consulta las notas del catálogo en Por qué.`,
                    )}
                  </p>
                )}
                <ul className="gd-results">
                  {response.cards.slice(page * 8, page * 8 + 8).map((c) => (
                    <li
                      className={`gd-card${selected === c.entity.id ? " selected" : ""}`}
                      key={c.entity.id}
                    >
                      <div className="gd-card-head">
                        <Media
                          id={c.portrait_id}
                          name={c.entity.name}
                          className="avatar"
                        />
                        <div className="gd-card-title">
                          <h3>{c.entity.name}</h3>
                          <small>
                            {x("Complete set", "Set completo")} · {c.stage}
                          </small>
                        </div>
                        <button
                          className="gd-why"
                          aria-pressed={selected === c.entity.id}
                          onClick={() =>
                            setSelected(
                              selected === c.entity.id
                                ? undefined
                                : c.entity.id,
                            )
                          }
                        >
                          {x("Why?", "Por qué")} {c.entity.name}
                        </button>
                      </div>
                      <Requirements card={c} minimum={q.min_band} />
                      <button
                        className="gd-link"
                        onClick={() =>
                          props.onOpenInLibrary(category, c.entity.id)
                        }
                      >
                        {x("Open in Library →", "Abrir en Biblioteca →")}
                      </button>
                    </li>
                  ))}
                </ul>
                <Pager
                  page={page}
                  pages={pages}
                  label={x("Set result pages", "Páginas de sets")}
                  onPage={(p) => {
                    setPage(p);
                    if (list.current) list.current.scrollTop = 0;
                  }}
                />
              </>
            )
          )}
        </section>
        <section
          className="detail-pane dsc-detail"
          aria-label={x("Set explanation", "Explicación del set")}
        >
          {!selected ? (
            <div className="welcome dsc-welcome">
              <span className="seal" aria-hidden="true">
                探
              </span>
              <p>
                {x(
                  "Select Why? to see each profile's band, layers and state applications.",
                  "Selecciona Por qué para consultar la valoración de cada perfil, sus capas y sus aplicaciones de estados.",
                )}
              </p>
            </div>
          ) : whyError ? (
            <p role="alert">{whyError}</p>
          ) : !why ? (
            <p role="status">
              {x("Loading explanation…", "Cargando explicación…")}
            </p>
          ) : (
            <GearWhy
              key={`${selected}:${serialized}`}
              e={why}
              minimum={q.min_band}
              close={() => setSelected(undefined)}
            />
          )}
        </section>
      </div>
    </section>
  );
}
