import { displayLabel, uiText } from "./i18n/presentation";
import { MechanicalBand } from "./MechanicalBand";
import {
  ControlSummary,
  controlTarget,
  controlText as x,
} from "./ControlDiscovery";
import type {
  CcAssessment,
  MechanicalCcContext,
  MechanicalProfile,
} from "./mechanicalApi";

const componentName = (key: string) =>
  ({
    persistence: x("Persistence", "Persistencia"),
    rate: x("Compatible nominal rate", "Tasa nominal compatible"),
    attempts: x("Independent attempts", "Intentos independientes"),
    coverage: x("Coverage and compatibility", "Cobertura y compatibilidad"),
    initiative: x(
      "Relative opening indicators",
      "Indicadores relativos de apertura",
    ),
    duration: x("Duration", "Duración"),
    complement: x("Complementary applications", "Aplicaciones complementarias"),
    magnitude: x("Nominal magnitude", "Magnitud nominal"),
    availability: x(
      "Initial temporal availability",
      "Disponibilidad temporal inicial",
    ),
  })[key] ?? key;

function Assessment({
  a,
  details,
}: {
  a?: CcAssessment | null;
  details: boolean;
}) {
  if (!a)
    return (
      <p>
        {x(
          "Insufficient declarative evidence to assign a band.",
          "Evidencia declarativa insuficiente para asignar banda.",
        )}
      </p>
    );
  return (
    <div className="mechanical-cc-assessment">
      <p>
        <strong>
          {x("Score", "Score")} {a.score.toFixed(2)} ·{" "}
          <MechanicalBand band={a.band} />
        </strong>{" "}
        ·{" "}
        {x(
          "catalogue comparison, not CC success probability",
          "comparación con el catálogo, no probabilidad de éxito del CC",
        )}
      </p>
      {a.boundary_distance < 0.015 && (
        <p className="muted">
          {x(
            "Near a statistical band boundary; catalogue changes may move this band.",
            "Cerca de una frontera estadística; los cambios del catálogo pueden modificar la banda.",
          )}
        </p>
      )}
      {details && (
        <>
          <p>
            {a.policy} · {x("Reference", "Referencia")} {a.reference_stage} · n=
            {a.reference_n} · {x("Relative rank", "Rango relativo")}{" "}
            {(100 * a.percentile).toFixed(2)}%
          </p>
          <table>
            <thead>
              <tr>
                <th>{x("Component", "Componente")}</th>
                <th>{x("Normalized", "Normalizado")}</th>
                <th>{x("Weight", "Peso")}</th>
                <th>{x("Score contribution", "Aporte al Score")}</th>
              </tr>
            </thead>
            <tbody>
              {Object.entries(a.components).map(([k, v]) => (
                <tr key={k}>
                  <td>{componentName(k)}</td>
                  <td>{v.toFixed(4)}</td>
                  <td>{((a.effective_weights[k] ?? 0) * 100).toFixed(2)}%</td>
                  <td>{(a.contributions[k] ?? 0).toFixed(3)}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <details>
            <summary>
              {x(
                "Original component measurements and references",
                "Medidas originales y referencias de los componentes",
              )}
            </summary>
            <table>
              <thead>
                <tr>
                  <th>{x("Measurement", "Medida")}</th>
                  <th>{x("Witness", "Testigo")}</th>
                  <th>
                    {x(
                      "MAX median / cohort size",
                      "Mediana MAX / tamaño de cohorte",
                    )}
                  </th>
                </tr>
              </thead>
              <tbody>
                {Object.entries(a.witness.values).map(([key, value]) => {
                  const ref =
                    a.reference_components[
                      key === "growth"
                        ? `role_growth:${displayLabel(a.witness.role)}`
                        : key
                    ];
                  const labels: Record<string, string> = {
                    persistence: x(
                      "Uncleansable capacity",
                      "Capacidad no limpiable",
                    ),
                    rate: x(
                      "Mean compatible nominal rate (RATE_BASED only)",
                      "Tasa nominal compatible media (solo RATE_BASED)",
                    ),
                    attempts: x(
                      "Independent attempts, branch/proc weighted",
                      "Intentos independientes ponderados por rama/proc",
                    ),
                    coverage: x("Coverage indicator", "Indicador de cobertura"),
                    duration: x("Duration in rounds", "Duración en rondas"),
                    extra: x(
                      "Independent complementary capacity",
                      "Capacidad complementaria independiente",
                    ),
                    complement_mass: x(
                      "Independent complement mass, proc weighted",
                      "Masa de complementos independientes ponderada por proc",
                    ),
                    extra_persistence: x(
                      "Uncleansable complementary capacity",
                      "Capacidad complementaria no limpiable",
                    ),
                    speed_bonus: x(
                      "Pre-skill Speed modifiers (percentage points)",
                      "Modificadores de Velocidad previos (puntos porcentuales)",
                    ),
                    agility_bonus: x(
                      "Pre-skill Agility modifiers (percentage points)",
                      "Modificadores de Agilidad previos (puntos porcentuales)",
                    ),
                    growth: x(
                      "Agility growth (same-role reference)",
                      "Crecimiento de Agilidad (referencia del mismo rol)",
                    ),
                    speed: x(
                      "Pre-skill Speed modifiers",
                      "Modificadores de Velocidad previos a la habilidad",
                    ),
                    agility: x(
                      "Pre-skill Agility modifiers",
                      "Modificadores de Agilidad previos a la habilidad",
                    ),
                    magnitude: x(
                      "Nominal RATE_BASED-compatible points",
                      "Puntos nominales compatibles con RATE_BASED",
                    ),
                    eligible_fraction: x(
                      "Fraction of real compatible RATE_BASED recipients",
                      "Fracción de destinatarios RATE_BASED reales compatibles",
                    ),
                    predicate_breadth: x(
                      "Logical selector breadth, not opponent frequency",
                      "Amplitud lógica del selector, no frecuencia rival",
                    ),
                    selection_extent: x(
                      "Selector extent indicator",
                      "Indicador de extensión del selector",
                    ),
                    target_exists: x(
                      "Structurally guaranteed target",
                      "Objetivo estructuralmente garantizado",
                    ),
                    availability: x(
                      "Initially available indicator",
                      "Indicador de disponibilidad inicial",
                    ),
                  };
                  return (
                    <tr key={key}>
                      <td>{labels[key] ?? key}</td>
                      <td>{value == null ? "—" : value.toFixed(4)}</td>
                      <td>
                        {ref ? `${ref.median.toFixed(4)} / ${ref.n}` : "—"}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
            <p>
              {x(
                "Indicators and logical proportions are not probabilities of enemy composition. Agility and Speed remain separate; initiative is not final battle Speed.",
                "Los indicadores y proporciones lógicas no son probabilidades de composición rival. Agilidad y Velocidad se mantienen separados; la iniciativa no es la Velocidad final del combate.",
              )}
            </p>
          </details>
          <p>
            {x("Score distribution: median", "Distribución del Score: mediana")}{" "}
            {a.reference_scores.median.toFixed(3)} · Q1{" "}
            {a.reference_scores.q1.toFixed(3)} · Q3{" "}
            {a.reference_scores.q3.toFixed(3)} · IQR{" "}
            {a.reference_scores.iqr.toFixed(3)} ·{" "}
            {x("Stability rank", "Rango de estabilidad")}{" "}
            {(100 * a.stability_percentile).toFixed(2)}%
          </p>
          <p>
            {x("Coherent witness", "Testigo coherente")}:{" "}
            {displayLabel(a.witness.source_nature)} ·{" "}
            {a.witness.evidence.ability
              ? displayLabel(a.witness.evidence.ability)
              : ""}{" "}
            · {a.witness.evidence.variant} ·{" "}
            {a.witness.evidence.stage
              ? displayLabel(a.witness.evidence.stage)
              : ""}{" "}
            · {a.witness.role}
          </p>
          {a.witness.evidence.primary && (
            <p>
              {x("Primary focus", "Foco principal")}: {a.witness.evidence.mode}{" "}
              ·{" "}
              {a.witness.evidence.primary.map((p) => p.status_name).join(" / ")}
            </p>
          )}
          {!!a.witness.evidence.complements?.length && (
            <p>
              {x(
                "Independent complements, counted once",
                "Complementos independientes, contados una vez",
              )}
              :{" "}
              {a.witness.evidence.complements
                .map((p) => `${p.status_name} (${p.attempt.application.type})`)
                .join("; ")}
            </p>
          )}
          {a.witness.evidence.mechanism && (
            <p>
              {a.witness.evidence.mechanism === "ENEMY_CC_RES_DOWN"
                ? x(
                    "Enemy CC Resistance reduction",
                    "Reducción de Resistencia al control enemiga",
                  )
                : x(
                    "Ally Control Rate increase",
                    "Aumento de Tasa de control aliado",
                  )}
              : {a.witness.values.magnitude}{" "}
              {x("nominal points", "puntos nominales")} ·{" "}
              {a.witness.evidence.targets?.map(controlTarget).join("; ")}
            </p>
          )}
        </>
      )}
    </div>
  );
}

function constraintNotes(cc: MechanicalCcContext) {
  const contributions = cc.boost?.contributions ?? [];
  const notes = new Set<string>();
  for (const c of contributions) {
    if (c.compatibility === "INCOMPATIBLE" || c.compatibility === "DIRECT_ONLY")
      continue;
    const t = c.atom.recipients.selector;
    if (t.side === "ENEMY") {
      notes.add(
        x(
          "Enemy restrictions remain contextual; no opposing build is assumed.",
          "Las restricciones enemigas siguen siendo contextuales; no se presupone una configuración rival.",
        ),
      );
    } else {
      if (t.natures?.length)
        notes.add(
          x(
            "Ally Nature is a build choice you can prepare.",
            "La naturaleza aliada es una elección de configuración que puedes preparar.",
          ),
        );
      if (
        t.roles?.length ||
        t.genders?.length ||
        [t.character_ids, t.character_group_ids, t.combat_types].some(
          (values) => Array.isArray(values) && values.length > 0,
        )
      )
        notes.add(
          x(
            "Recipient identity or category restricts your choice of teammates.",
            "La identidad o categoría del destinatario limita la elección de compañeros.",
          ),
        );
    }
    if (c.compatibility === "CONDITIONAL" || c.compatibility === "POTENTIAL")
      notes.add(
        x(
          "Conditional eligibility is shown separately and does not add ready nominal points.",
          "La compatibilidad condicionada se muestra separada y no añade puntos nominales disponibles.",
        ),
      );
  }
  return [...notes];
}

export const ccProfileLabel = (p: MechanicalProfile) =>
  p === "CC_APPLICATION"
    ? x("CC Application", "Aplicación de CC")
    : x("CC Boost", "Potenciación de CC");
export function MechanicalCcEvidence({
  cc,
  profiles,
  details = false,
}: {
  cc: MechanicalCcContext;
  profiles: MechanicalProfile[];
  details?: boolean;
}) {
  return (
    <section className="mechanical-cc-evidence">
      {profiles.includes("CC_APPLICATION") && (
        <>
          <strong>
            {ccProfileLabel("CC_APPLICATION")} ·{" "}
            {x("Own ability", "Capacidad propia")} ·{" "}
            {displayLabel(cc.source_nature)}
          </strong>
          <Assessment a={cc.application_assessment} details={details} />
          <ControlSummary
            report={cc.application}
            details={details}
            label={ccProfileLabel("CC_APPLICATION")}
          />
          {cc.opening_comparison && (
            <p>
              {x("Agility growth", "Crecimiento de Agilidad")}:{" "}
              {cc.opening_comparison.growth.value} ·{" "}
              {x(
                "same-role dealer median",
                "mediana de aplicadores del mismo rol",
              )}{" "}
              {cc.opening_comparison.growth.role_median} (
              {cc.opening_comparison.growth.role_peers}{" "}
              {x("peers", "ninjas comparables")}) ·{" "}
              {x("relative percentile", "percentil relativo")}{" "}
              {(100 * cc.opening_comparison.growth.role_percentile).toFixed(1)}.{" "}
              {x(
                "Role and Speed modifiers remain separate; this is not a final initiative calculation.",
                "Rol y modificadores de Velocidad permanecen separados; no es un cálculo de iniciativa final.",
              )}
            </p>
          )}
          {cc.own_rates.map((r) => (
            <p key={`${r.effect_id}:${r.action_index}`}>
              {r.status_id.replace("status:", "")} · {x("Base", "Base")}{" "}
              {r.base_points} +{" "}
              {x("compatible own improvement", "mejora propia compatible")}{" "}
              {r.own_points} = {r.nominal_points}{" "}
              {x(
                "nominal points; not final success probability",
                "puntos nominales; no probabilidad final de éxito",
              )}
            </p>
          ))}
          <p className="muted">
            {x(
              "DIRECT applications receive no Control Rate increase. Ally auras count for this ninja only when their selector includes it.",
              "Las aplicaciones DIRECT no reciben aumento de Tasa de control. Las auras aliadas cuentan para este ninja solo si el selector lo incluye.",
            )}
          </p>
        </>
      )}
      {profiles.includes("CC_BOOST") && cc.boost && (
        <>
          <strong>
            {ccProfileLabel("CC_BOOST")} · {cc.boost.paired_dealer?.name}
            {cc.receiver_stage && ` · ${cc.receiver_stage}`}
          </strong>
          <Assessment a={cc.boost_assessment} details={details} />
          <p>
            {x("Contextual evidence", "Evidencia contextual")}:{" "}
            <strong>{cc.boost_feasibility?.state ?? "UNKNOWN"}</strong> ·{" "}
            {cc.boost_feasibility?.state === "CONFIRMED"
              ? x(
                  "Compatible nominal benefit demonstrated; CC success is not guaranteed.",
                  "Beneficio nominal compatible demostrado; no garantiza el éxito del CC.",
                )
              : x(
                  "Required opponent composition, target overlap or event activation remains unconfirmed.",
                  "La composición rival, coincidencia de objetivos o activación necesaria permanece sin confirmar.",
                )}
          </p>
          {details && (
            <p>
              {cc.boost_feasibility?.reason
                ? uiText(cc.boost_feasibility.reason)
                : ""}
            </p>
          )}
          <p>
            {x(
              "General nominal improvement before the skill",
              "Mejora nominal general antes de la habilidad",
            )}
            : {cc.boost_points ?? "—"}{" "}
            {x(
              "points for a compatible RATE_BASED application; conditional effects remain separate",
              "puntos para una aplicación RATE_BASED compatible; los efectos condicionados permanecen separados",
            )}
            .
          </p>
          <ControlSummary
            report={{ ...cc.boost, applications: [], units: [], dealer: false }}
            details={details}
            label={ccProfileLabel("CC_BOOST")}
          />
          {constraintNotes(cc).map((note) => (
            <p key={note}>{note}</p>
          ))}
          {cc.documented_boosts?.map((e) => (
            <div key={e.source_locator}>
              <p>
                {x(
                  "Documented restricted offensive boost",
                  "Potenciación ofensiva restringida documentada",
                )}
                : −{e.points} {displayLabel("CC Resistance")} ·{" "}
                {controlTarget(e.target)}.{" "}
                {x(
                  "Potential benefit to RATE_BASED applications on that target; no universal own or allied Control Rate increase.",
                  "Beneficio potencial para aplicaciones RATE_BASED sobre ese objetivo; no es un aumento universal de Tasa de control propio ni aliado.",
                )}
              </p>
              {details && (
                <p>
                  {e.source_text} · {e.source_locator} ·{" "}
                  {x("Tie policy", "Regla de desempate")}: {e.tie_policy}
                </p>
              )}
            </div>
          ))}
          <p className="muted">
            {x(
              "This is a controllable pairing hypothesis, not an already active buff or an equipped formation. Own-only increases do not qualify as CC Boost.",
              "Esta es una hipótesis de pareja controlable, no una bonificación ya activa ni una formación equipada. Los aumentos exclusivamente propios no califican como Potenciación de CC.",
            )}
          </p>
        </>
      )}
    </section>
  );
}
