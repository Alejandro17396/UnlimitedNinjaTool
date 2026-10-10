import { displayLabel } from "./i18n/presentation";
import "./controlDiscovery.css";
import { locale } from "./i18n";
import type { CcCapability } from "./ccTypes";
import type {
  ControlApplication,
  ControlAtom,
  ControlContribution,
  ControlQuery,
  ControlReport,
} from "./controlTypes";

/** Scoped bilingual presentation: no catalogue parsing, scoring, or simulation in the view. */
export const controlText = (
  en: string,
  es: string,
  language: "en" | "es" = locale,
) => (language === "es" ? es : en);
const x = controlText;
export const controlHelp = () =>
  x(
    "Discover real CC dealers and compatible supports. Components are kept separate; no final success probability or Speed formula is assumed.",
    "Descubre aplicadores reales de CC y apoyos compatibles. Los componentes se mantienen separados; no se presupone una probabilidad final ni una fórmula de Velocidad.",
  );
export function controlTarget(t: CcCapability["target"]): string {
  if (t.side === "SELF") return x("self", "propio ninja");
  const side =
    t.side === "ALLY" ? x("allies", "aliados") : x("enemies", "enemigos");
  let result =
    t.selection === "ALL"
      ? x(`all ${side}`, `todos los ${side}`)
      : t.selection === "RANDOM"
        ? x(
            `${t.quantity ?? "?"} random ${side}`,
            `${t.quantity ?? "?"} ${side} aleatorios`,
          )
        : x(
            `${t.quantity ?? "?"} ${side} with ${t.selection === "HIGHEST" ? "highest" : "lowest"} ${t.ranking_key ?? "unknown stat"}`,
            `${t.quantity ?? "?"} ${side} con ${t.selection === "HIGHEST" ? "mayor" : "menor"} ${t.ranking_key ?? "atributo desconocido"}`,
          );
  const names: Record<string, string> = {
    VANGUARD: x("Vanguard", "Vanguardia"),
    ASSAULTER: x("Assaulter", "Asaltante"),
    SUPPORT: x("Supporter", "Soporte"),
    MALE: x("male", "masculino"),
    FEMALE: x("female", "femenino"),
    FIRE: x("Fire", "Fuego"),
    WATER: x("Water", "Agua"),
    EARTH: x("Earth", "Tierra"),
    WIND: x("Wind", "Viento"),
    THUNDER: x("Thunder", "Rayo"),
    NONE: x("unassigned", "sin naturaleza"),
  };
  const qualifiers = [
    "roles",
    "natures",
    "genders",
    "combat_types",
    "character_ids",
    "character_group_ids",
  ].flatMap((key) =>
    Array.isArray(t[key]) ? (t[key] as string[]).map((v) => names[v] ?? v) : [],
  );
  if (qualifiers.length) result += ` · ${qualifiers.join(" / ")}`;
  if (t.is_main_character != null)
    result += t.is_main_character
      ? x(" · main character", " · personaje principal")
      : x(" · excludes main character", " · excluye personaje principal");
  if (t.side === "ALLY")
    result += t.include_self
      ? x(" · includes source", " · incluye al emisor")
      : x(" · excludes source", " · excluye al emisor");
  return result;
}
const functions = () => ({
  TURN_LOSS: x("prevents acting", "impide actuar"),
  FORCE_NORMAL: x(
    "forces Normal Skill; normal attacks remain possible",
    "fuerza Normal Skill; permite ataques normales",
  ),
  SELF_ATTACK: x("causes self-attack", "provoca autoataque"),
});
export function applicationText(a: ControlApplication): string {
  const mode = a.attempt.application;
  const rate =
    mode.type === "RATE_BASED"
      ? x(
          `base ${mode.base_points} points · RATE_BASED`,
          `tasa base ${mode.base_points} puntos · RATE_BASED`,
        )
      : mode.type === "DIRECT"
        ? x("direct application · DIRECT", "aplicación directa · DIRECT")
        : x(
            "unknown application mechanism",
            "mecanismo de aplicación desconocido",
          );
  const removal =
    a.removal_policy === "UNCLEANSABLE"
      ? x("cannot be cleansed", "no limpiable")
      : a.removal_policy === "CLEANSABLE"
        ? x("can be cleansed", "limpiable")
        : x("cleanup not confirmed", "limpieza no confirmada");
  return `${a.status_name}: ${rate} · ${controlTarget(a.target)} · ${a.duration_rounds} ${x("rounds", "rondas")} · ${removal} · ${a.function ? functions()[a.function] : x("function unknown", "función desconocida")}`;
}
const skillLabel = (atom: ControlAtom) =>
  `${atom.unit.ability?.skill_id ?? x("talent", "talento")} · ${atom.stage}`;
export function ControlFilters({
  value,
  onChange,
  dealers,
}: {
  value: ControlQuery;
  onChange: (v: ControlQuery) => void;
  dealers: { id: string; name: string }[];
}) {
  const change = (v: Partial<ControlQuery>) => onChange({ ...value, ...v });
  return (
    <section
      className="section control-filters"
      aria-label={x("Control filters", "Filtros de Control")}
    >
      <div className="control-primary">
        <label>
          {x("Find a Control candidate", "Buscar un candidato de Control")}
          <input
            type="search"
            value={value.search ?? ""}
            onChange={(e) => change({ search: e.target.value })}
            placeholder={x("Ninja name", "Nombre del ninja")}
          />
        </label>
        <label>
          {x("Control function", "Función de Control")}
          <select
            value={value.function}
            onChange={(e) =>
              change({ function: e.target.value as ControlQuery["function"] })
            }
          >
            <option value="ALL">
              {x("Dealers and supports", "Aplicadores y apoyos")}
            </option>
            <option value="DEALER">
              {x("CC Dealers", "Aplicadores de CC")}
            </option>
            <option value="SUPPORT">
              {x(
                "CC Supports (including self boosts)",
                "Apoyos de CC (incluye aumentos propios)",
              )}
            </option>
            <option value="BOTH">
              {x("Both functions", "Ambas funciones")}
            </option>
          </select>
        </label>
        <label>
          {x("Order by component", "Ordenar por componente")}
          <select
            value={value.order}
            onChange={(e) =>
              change({ order: e.target.value as ControlQuery["order"] })
            }
          >
            <option value="NAME">
              {x(
                "Name (no composite score)",
                "Nombre (sin puntuación conjunta)",
              )}
            </option>
            <option value="PERSISTENT_GLOBAL">
              {x(
                "Global non-cleansable attempts",
                "Intentos globales no limpiables",
              )}
            </option>
            <option value="COVERAGE">
              {x("Global attempts", "Intentos globales")}
            </option>
            <option value="OPENING_ROLE">
              {x(
                "Supporter opening indicator",
                "Indicador de apertura Supporter",
              )}
            </option>
          </select>
        </label>
      </div>
      <details className="control-advanced">
        <summary>
          {x("Pairing and state filters", "Combinación y filtros de estado")}
        </summary>
        <div className="dsc-refine-grid">
          <label>
            {x(
              "Potential pairing with dealer",
              "Combinación potencial con aplicador",
            )}
            <select
              value={value.dealer_id ?? ""}
              onChange={(e) => change({ dealer_id: e.target.value || null })}
            >
              <option value="">
                {x(
                  "Own applications / recipient requirements",
                  "Aplicaciones propias / requisitos del destinatario",
                )}
              </option>
              {dealers.map((d) => (
                <option key={d.id} value={d.id}>
                  {d.name}
                </option>
              ))}
            </select>
          </label>
          <label>
            {x("Dealer chakra nature", "Naturaleza de chakra del aplicador")}
            <select
              value={value.nature ?? ""}
              onChange={(e) => change({ nature: e.target.value || null })}
            >
              <option value="">
                {x(
                  "Unspecified (qualified auras are potential)",
                  "Sin especificar (auras cualificadas potenciales)",
                )}
              </option>
              {["NONE", "FIRE", "WATER", "EARTH", "WIND", "THUNDER"].map(
                (n) => (
                  <option key={n} value={n}>
                    {n}
                  </option>
                ),
              )}
            </select>
          </label>
          <label>
            {x("State function", "Función del estado")}
            <select
              value={value.state_function ?? ""}
              onChange={(e) =>
                change({
                  state_function: (e.target.value ||
                    null) as ControlQuery["state_function"],
                })
              }
            >
              <option value="">
                {x("All functions", "Todas las funciones")}
              </option>
              {Object.entries(functions()).map(([v, label]) => (
                <option key={v} value={v}>
                  {label}
                </option>
              ))}
            </select>
          </label>
          <label>
            {x("Application mechanism", "Mecanismo de aplicación")}
            <select
              value={value.application ?? ""}
              onChange={(e) =>
                change({
                  application: (e.target.value ||
                    null) as ControlQuery["application"],
                })
              }
            >
              <option value="">
                {x("All mechanisms", "Todos los mecanismos")}
              </option>
              <option value="RATE_BASED">RATE_BASED</option>
              <option value="DIRECT">DIRECT</option>
            </select>
          </label>
          <label>
            <input
              type="checkbox"
              checked={value.persistent_only ?? false}
              onChange={(e) => change({ persistent_only: e.target.checked })}
            />
            {x("Has non-cleansable CC", "Tiene CC no limpiable")}
          </label>
          <label>
            <input
              type="checkbox"
              checked={value.global_only ?? false}
              onChange={(e) => change({ global_only: e.target.checked })}
            />
            {x("Has global CC", "Tiene CC global")}
          </label>
        </div>
        <small>
          {x(
            "Ordering compares one component, then name. State filters must match the same application (including a possible OR branch). Counts are selected attempts per ability, never simultaneous abilities or final successes. Pairing describes eligibility if used together, not a saved formation. Tier/lens and minimum band govern only the other selected profiles.",
            "La ordenación compara un componente y después el nombre. Los filtros de estado deben coincidir en la misma aplicación (incluye ramas OR posibles). Los recuentos son intentos seleccionados por habilidad, nunca habilidades simultáneas ni éxitos finales. La combinación describe compatibilidad si se usan juntos, no una formación guardada. Nivel de disponibilidad, perspectiva y banda mínima afectan solo a los otros perfiles seleccionados.",
          )}
        </small>
      </details>
    </section>
  );
}

function Contribution({
  c,
  speed = false,
}: {
  c: ControlContribution;
  speed?: boolean;
}) {
  const a = c.atom;
  const stat =
    a.signal.stat_id?.replace(/^stat:/, "").replaceAll("_", " ") ?? "?";
  const operation =
    a.signal.operation === "ADD_FLAT"
      ? x("flat points", "puntos absolutos")
      : a.signal.operation === "MULTIPLY_CURRENT"
        ? x("multiplier", "multiplicador")
        : x("percentage points", "puntos porcentuales");
  const trigger =
    a.availability.trigger === "ALWAYS"
      ? x("while source active", "mientras el emisor está activo")
      : a.availability.trigger === "ON_SKILL"
        ? x("when using skill", "al usar la habilidad")
        : a.availability.trigger === "ON_NORMAL_ATTACK"
          ? x("when using normal attack", "al usar ataque normal")
          : a.availability.trigger;
  const status: Record<ControlContribution["compatibility"], string> = {
    APPLICABLE: x("recipient-compatible", "compatible con el destinatario"),
    POTENTIAL: x(
      "potential; requirements must be met",
      "potencial; requiere cumplir requisitos",
    ),
    CONDITIONAL: x(
      "conditional / event-dependent",
      "condicionado / depende de un evento",
    ),
    INCOMPATIBLE: x(
      "does not reach this dealer / compatible rate-based state",
      "no alcanza al aplicador / estado compatible con tasa",
    ),
    DIRECT_ONLY: x(
      "DIRECT-only dealer: Control Rate / resistance changes do not boost these applications",
      "aplicador solo DIRECT: Tasa de control / resistencia no mejoran estas aplicaciones",
    ),
  };
  return (
    <li>
      <strong>
        {stat} {a.value != null ? `${a.value > 0 ? "+" : ""}${a.value}` : "?"}
      </strong>{" "}
      · {operation} · {controlTarget(a.recipients.selector)}
      <br />
      {status[c.compatibility]} · {trigger}
      {speed &&
        ` · ${c.opening ? x("eligible before skill", "elegible antes de la habilidad") : x("not counted as initial initiative", "no contado como iniciativa inicial")}`}
      {a.availability.conditions?.length ? (
        <p>
          {x(
            "Activation requirements are retained; not guaranteed.",
            "Se conservan los requisitos de activación; no está garantizado.",
          )}
        </p>
      ) : null}
      <details>
        <summary>{x("Source and requirements", "Fuente y requisitos")}</summary>
        <p>
          {a.provenance.source_text ??
            x("No source wording recorded", "Sin texto fuente registrado")}
        </p>
        <p>
          {skillLabel(a)} · {a.availability.blocker} ·{" "}
          {a.availability.lifetime.type}
          {a.availability.lifetime.duration_rounds != null &&
            ` · ${a.availability.lifetime.duration_rounds} ${x("rounds", "rondas")}`}
        </p>
        {a.availability.conditions?.map((condition, i) => (
          <p key={i}>
            {Object.entries(condition)
              .map(
                ([k, v]) =>
                  `${k}: ${typeof v === "object" ? JSON.stringify(v) : String(v)}`,
              )
              .join(" · ")}
          </p>
        ))}
        {a.unscored_reason && <p>{a.unscored_reason}</p>}
      </details>
    </li>
  );
}
export function ControlSummary({
  report,
  details = false,
  label,
}: {
  report: ControlReport;
  details?: boolean;
  label?: string;
}) {
  const c = report;
  const groups = new Map<string, ControlApplication[]>();
  for (const a of c.applications) {
    const key = `${a.atom.unit.ability?.skill_id}:${a.attempt.variant}:${a.attempt.choice?.group_id ?? a.atom.provenance.effect_id}`;
    groups.set(key, [...(groups.get(key) ?? []), a]);
  }
  return (
    <section
      className="control-summary"
      aria-label={x("Control capabilities", "Capacidades de Control")}
    >
      <p>
        <strong>
          {label ??
            (c.dealer
              ? x("CC Dealer", "Aplicador de CC")
              : x("No own CC application", "Sin aplicación propia de CC"))}
          {!label &&
            c.support &&
            ` · ${x("CC Support / self enablement", "Apoyo de CC / aumento propio")}`}
        </strong>
      </p>
      {c.units.map((u) => (
        <p key={u.unit}>
          {details && `${u.ability_name ?? u.unit.replace(/^SKILL:/, "")} · `}
          {u.attempts_without_proc}{" "}
          {x(
            "independent selected attempts",
            "intentos seleccionados independientes",
          )}{" "}
          · {u.possible_attempts}{" "}
          {x(
            "possible with conditions / procs",
            "posibles con condiciones / procs",
          )}{" "}
          · {u.global_attempts} {x("global", "globales")} ·{" "}
          {u.persistent_global_attempts}{" "}
          {x("global non-cleansable", "globales no limpiables")}
          {u.choice_groups > 0 &&
            ` · ${u.choice_groups} ${x("independent OR groups", "grupos OR independientes")}`}
        </p>
      ))}
      {!details && (
        <p>
          {[...new Set(c.applications.map((a) => a.status_name))].join(" · ")}
          {c.contributions.length > 0 &&
            ` · ${c.contributions.length} ${x("documented support contributions", "aportes de apoyo documentados")}`}
        </p>
      )}
      {!details &&
        c.contributions.slice(0, 2).map((p, i) => (
          <p key={`support-${i}`}>
            <strong>
              {p.atom.signal.stat_id === "stat:control_rate"
                ? displayLabel("Control Rate")
                : x(
                    "Enemy CC Resistance",
                    "Resistencia al control enemiga",
                  )}{" "}
              {p.atom.value != null
                ? `${p.atom.value > 0 ? "+" : ""}${p.atom.value}`
                : "?"}
            </strong>{" "}
            · {controlTarget(p.atom.recipients.selector)} ·{" "}
            {p.compatibility === "DIRECT_ONLY"
              ? x("does not boost DIRECT", "no mejora DIRECT")
              : p.compatibility === "APPLICABLE"
                ? x("recipient-compatible", "compatible con el destinatario")
                : p.compatibility === "INCOMPATIBLE"
                  ? x(
                      "incompatible with this dealer",
                      "incompatible con este aplicador",
                    )
                  : x(
                      "potential / requirements apply",
                      "potencial / sujeto a requisitos",
                    )}
          </p>
        ))}
      {c.dealer && (
        <p>
          {c.supporter_speed_advantage
            ? x(
                "Supporter: favorable role speed scaling indicator",
                "Supporter: indicador favorable por escalado de velocidad del rol",
              )
            : x(
                `${c.role ?? "Unknown role"}: remains a real dealer; opening speed needs build context`,
                `${c.role ?? "Rol desconocido"}: sigue siendo un aplicador real; la velocidad de apertura requiere contexto de build`,
              )}
        </p>
      )}
      {details && (
        <>
          <h3>
            {x("Mechanical application", "Capacidad mecánica de aplicación")}
          </h3>
          <p>
            {x(
              "AND groups make separate checks for each state and target: both, one or neither can land. OR selects one branch (50/50) per skill use; different OR groups are independent. Selection odds are not application odds.",
              "Los grupos AND comprueban cada estado y objetivo por separado: pueden entrar ambos, uno o ninguno. OR selecciona una rama (50/50) por uso; los distintos grupos OR son independientes. La probabilidad de selección no es la de aplicación.",
            )}
          </p>
          <ul>
            {[...groups.entries()].map(([key, as]) => (
              <li key={key}>
                <strong>
                  {as.length > 1
                    ? x(
                        "One OR alternative per use",
                        "Una alternativa OR por uso",
                      )
                    : x("Independent attempt", "Intento independiente")}
                </strong>
                {as.map((a) => (
                  <div key={a.atom.provenance.effect_id}>
                    <p>{applicationText(a)}</p>
                    <small>
                      {a.attempt.variant === "PUBLISHED_UNSPECIFIED"
                        ? x(
                            "Published ability; Normal/Special unspecified",
                            "Habilidad publicada; Normal/Special sin especificar",
                          )
                        : a.attempt.variant}{" "}
                      · {a.ability_name ?? skillLabel(a.atom)} · {a.atom.stage}{" "}
                      · {x("introduced at", "introducido en")}{" "}
                      {a.attempt.stage_origin}
                    </small>
                    {a.atom.availability.chance != null &&
                      a.attempt.application.type !== "UNKNOWN" && (
                        <p>
                          {x(
                            `${a.atom.availability.chance}% chance of this attempt per ${a.atom.availability.chance_scope === "PER_ACTIVATION" ? "skill use" : "target"}; applied once`,
                            `${a.atom.availability.chance}% de probabilidad de este intento por ${a.atom.availability.chance_scope === "PER_ACTIVATION" ? "uso de habilidad" : "objetivo"}; se comprueba una vez`,
                          )}
                        </p>
                      )}
                    {a.attempt.target_context?.exclude_selected_by && (
                      <p>
                        {x(
                          "Selects a different remaining enemy, even if the first selected enemy prevented the status. No immunity reroll.",
                          "Selecciona un enemigo distinto entre los restantes, aunque el primero impidiera el estado. No se vuelve a seleccionar por inmunidad.",
                        )}
                      </p>
                    )}
                    {a.attempt.target_context?.selection_timing ===
                      "AFTER_SKILL_DAMAGE" && (
                      <p>
                        {x(
                          "HP selection uses current absolute HP after skill damage; ties UNKNOWN.",
                          "La selección por HP usa HP actual absoluto tras el daño; desempate UNKNOWN.",
                        )}
                      </p>
                    )}
                    {a.attempt.application.type === "UNKNOWN" && (
                      <p>{a.attempt.application.reason}</p>
                    )}
                    {a.attempt.application.type === "UNKNOWN" &&
                      a.atom.availability.chance != null && (
                        <p>
                          {x(
                            `Legacy recorded chance ${a.atom.availability.chance}; meaning unconfirmed, not treated as base rate or proc.`,
                            `Chance legacy registrado ${a.atom.availability.chance}; significado sin confirmar, no se interpreta como tasa base ni proc.`,
                          )}
                        </p>
                      )}
                    {a.attempt.source_properties?.map((p) => (
                      <p key={p.stat_id}>
                        {p.stat_id} {p.value} ·{" "}
                        {x(
                          "state source property, not opening buff",
                          "propiedad de la fuente del estado, no bonificación de apertura",
                        )}
                      </p>
                    ))}
                    {a.mechanics
                      .filter(
                        (m) =>
                          m.type === "TURN_START" && m.action === "LOSE_HP",
                      )
                      .map((m, i) => (
                        <p key={`state-${i}`}>
                          {x(
                            `Also loses ${m.percent ?? "unknown"}% of ${m.basis === "CURRENT_HP" ? "current" : "documented"} HP at turn start.`,
                            `Además pierde ${m.percent ?? "desconocido"}% de HP ${m.basis === "CURRENT_HP" ? "actual" : "según la base documentada"} al inicio del turno.`,
                          )}
                        </p>
                      ))}
                    <details>
                      <summary>
                        {x("Documented source", "Fuente documentada")}
                      </summary>
                      <p>{a.atom.provenance.source_text}</p>
                      {a.atom.availability.conditions?.map((condition, i) => (
                        <p key={i}>
                          {Object.entries(condition)
                            .map(
                              ([k, v]) =>
                                `${k}: ${typeof v === "object" ? JSON.stringify(v) : String(v)}`,
                            )
                            .join(" · ")}
                        </p>
                      ))}
                      {a.attempt.evidence.map((e, i) => (
                        <p key={i}>
                          {e.source} · {e.locator} · {e.knowledge}
                        </p>
                      ))}
                    </details>
                  </div>
                ))}
              </li>
            ))}
          </ul>
          <h3>{x("Support compatibility", "Compatibilidad de apoyos")}</h3>
          <p>
            {c.paired_dealer
              ? x(
                  `Potential pairing with ${c.paired_dealer.name}; not a confirmed formation.`,
                  `Combinación potencial con ${c.paired_dealer.name}; no es una formación confirmada.`,
                )
              : x(
                  "Own rate-based applications when present; otherwise recipient requirements only. No external support is attributed to this ninja.",
                  "Aplicaciones propias con tasa cuando existen; de lo contrario, solo requisitos del destinatario. No se atribuyen apoyos externos a este ninja.",
                )}
          </p>
          <p>
            {x(
              "Control Rate and compatible resistance reductions use the same nominal point difference for RATE_BASED attempts. DIRECT is not base 100 and receives no fictitious rate boost. Restricted enemy reductions retain their targets and remain contextual.",
              "Tasa de control y reducciones compatibles de resistencia afectan a la misma diferencia nominal de puntos para intentos RATE_BASED. DIRECT no es tasa base 100 ni recibe aumentos ficticios. Las reducciones enemigas restringidas conservan sus objetivos y dependen del contexto.",
            )}
          </p>
          <ul>
            {c.contributions.map((p, i) => (
              <Contribution key={i} c={p} />
            ))}
          </ul>
          <h3>{x("Opening viability", "Viabilidad de apertura")}</h3>
          {c.agility && (
            <p>
              Agility {x("sheet", "de ficha")}: {c.agility.value} ·{" "}
              {x("growth", "crecimiento")}: {c.agility.growth}
            </p>
          )}
          <p>
            {x(
              "Agility and Speed modifiers are separate evidence. Role scaling and the final Speed formula are unknown; this is not a promise to act first. Skill-triggered modifiers cannot improve initial initiative.",
              "Agilidad y los modificadores de Velocidad son evidencias separadas. El escalado del rol y la fórmula final de Velocidad son desconocidos; no se garantiza actuar primero. Los modificadores activados por la habilidad no mejoran la iniciativa inicial.",
            )}
          </p>
          <ul>
            {c.opening_modifiers.map((p, i) => (
              <Contribution key={i} c={p} speed />
            ))}
          </ul>
          {c.paired_dealer && (
            <>
              <h4>
                {x(
                  `This candidate's potential opening contributions to ${c.paired_dealer.name}`,
                  `Aportes potenciales de apertura de este candidato a ${c.paired_dealer.name}`,
                )}
              </h4>
              <p>
                {x(
                  "Only modifiers whose selector can reach the paired dealer are listed. They require using this candidate together with the dealer; no external buff is already attributed to either ninja.",
                  "Solo se listan modificadores cuyo selector puede alcanzar al aplicador elegido. Requieren utilizar ambos ninjas juntos; no se atribuye ninguna bonificación externa ya activa a ninguno.",
                )}
              </p>
              <ul>
                {c.paired_opening_modifiers?.map((p, i) => (
                  <Contribution key={i} c={p} speed />
                ))}
              </ul>
            </>
          )}
          <h3>{x("Cleanup and prevention", "Limpieza y prevención")}</h3>
          <p>
            {x(
              "Non-cleansable does not mean irresistible: immunity or documented protection can prevent application. Cleansable CC can be removed by compatible cleanses. Enemy builds and equipment/accessory protections are not assumed. State relevance remains contextual, not a fixed meta tier.",
              "No limpiable no significa irresistible: inmunidades o protecciones documentadas pueden impedir la aplicación. El CC limpiable puede eliminarse mediante limpieza compatible. No se presuponen configuraciones ni protecciones de equipos/accesorios enemigos. La relevancia del estado depende del contexto, no de un tier inmutable del meta.",
            )}
          </p>
          <details>
            <summary>
              {x(
                "Documented catalogue counters (context required)",
                "Counters documentados del catálogo (requieren contexto)",
              )}
            </summary>
            <p>
              {x(
                "Examples retain the source stage, selector and activation. These candidates are not assumed to be in the enemy team. Cleanse compatibility is not confirmed by a generic cleanse atom.",
                "Los ejemplos conservan etapa, selector y activación. No se presupone que estén en el equipo enemigo. Un efecto genérico de limpieza no confirma compatibilidad.",
              )}
            </p>
            {Object.entries(c.counters).map(([state, items]) => (
              <div key={state}>
                <strong>
                  {c.applications.find((a) => a.status_id === state)
                    ?.status_name ?? state}
                </strong>
                {items.length === 0 ? (
                  <p>
                    {x(
                      "No state-specific counter recorded in the evaluated catalogue; this does not prove immunity is impossible.",
                      "Sin counter específico registrado en el catálogo evaluado; no demuestra que la inmunidad sea imposible.",
                    )}
                  </p>
                ) : (
                  <ul>
                    {items.map((p, i) => (
                      <li key={i}>
                        {p.entity.name} · {p.stage} ·{" "}
                        {p.kind === "IMMUNITY"
                          ? x("immunity", "inmunidad")
                          : p.kind === "SPECIFIC_RESISTANCE"
                            ? x("specific resistance", "resistencia específica")
                            : p.kind === "CC_PROTECTION"
                              ? x("CC protection", "protección de CC")
                              : x(
                                  "cleanse; compatibility unconfirmed",
                                  "limpieza; compatibilidad sin confirmar",
                                )}{" "}
                        · {controlTarget(p.atom.recipients.selector)} ·{" "}
                        {p.atom.availability.trigger}
                        <details>
                          <summary>{x("Source", "Fuente")}</summary>
                          <p>{p.atom.provenance.source_text}</p>
                          <p>{p.atom.availability.level}</p>
                        </details>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            ))}
          </details>
          {c.protections.length > 0 && (
            <details>
              <summary>
                {x(
                  "This candidate's documented protections",
                  "Protecciones documentadas de este candidato",
                )}
              </summary>
              <ul>
                {c.protections.map((p, i) => (
                  <li key={i}>
                    {p.signal.mechanic_id ?? p.signal.stat_id} ·{" "}
                    {controlTarget(p.recipients.selector)} ·{" "}
                    {p.availability.trigger}
                    <p>{p.provenance.source_text}</p>
                  </li>
                ))}
              </ul>
            </details>
          )}
        </>
      )}
    </section>
  );
}
