import { engineText } from "./i18n/engine-presentation";
import { uiText, uiFormat, displayLabel } from "./i18n/presentation";
import { useUiTextState, useLocale } from "./i18n";
import { useEffect, useRef, useState, type ComponentProps } from "react";
import { GuidedDiscovery } from "./GuidedDiscovery";
import { Media } from "./Media";
import { MechanicalBand, mechanicalBandLabel as band } from "./MechanicalBand";
import { MechanicalCcEvidence, ccProfileLabel } from "./MechanicalCcEvidence";
import { controlText as x } from "./ControlDiscovery";
import { errorMessage } from "./api";
import {
  mechanicalApi,
  mechanicalRequirementCount,
  isCcProfile,
  usesMechanicalLayer,
  type MechanicalFulfillment,
  type MechanicalRolePosition,
  type MechanicalProfile,
  type MechanicalLayer,
  type MechanicalRequest,
  type MechanicalResponse,
  type MechanicalExplanation,
  type MechanicalWitness,
  type Envelope,
  type Atom,
  type Selector,
  type MechanicalScope,
  type ReleasePeriod,
} from "./mechanicalApi";

export const metricLabels: Record<string, string> = {
  DEFENSIVE_DR_AIR: "Defensive DR/AIR",
  OFFENSIVE_DR_AIR: "Offensive DR/AIR",
  DEFENSIVE_FINAL_DAMAGE: "Defensive Final Damage",
  OFFENSIVE_FINAL_DAMAGE: "Offensive Final Damage",
  ANTI_CONTROL: "Anti-Control",
  DEFENSE_PHYSICAL: "Physical DEF",
  DEFENSE_STRATEGY: "Strategy DEF",
  ENEMY_ATTACK: "Enemy ATK suppression",
  WEAKEN_ENEMY_ATTACK: "Weaken Enemy Attack",
  ATTACK: "ATK",
  ENEMY_DEFENSE_PHYSICAL: "Enemy physical DEF suppression",
  ENEMY_DEFENSE_STRATEGY: "Enemy strategy DEF suppression",
};
const profileLabels = {
  get TANKING() {
    return displayLabel("Tanking");
  },
  get DAMAGE() {
    return displayLabel("Damage");
  },
  get ANTI_CONTROL() {
    return displayLabel("Anti-Control");
  },
  get CC_APPLICATION() {
    return ccProfileLabel("CC_APPLICATION");
  },
  get CC_BOOST() {
    return ccProfileLabel("CC_BOOST");
  },
};
function Fulfillment({ f }: { f: MechanicalFulfillment }) {
  const below = f.requirements.filter(
    (r) =>
      !r.meets_minimum &&
      r.evidence_state !== "CONDITIONAL" &&
      !r.calibration_pending,
  );
  return (
    <section
      className="mechanical-fulfillment"
      aria-label={uiText("Query fulfillment")}
    >
      <strong>
        {f.met}/{f.total}{" "}
        {f.requirements.some((r) => r.minimum && r.minimum !== f.minimum)
          ? x("meet their respective minima", "cumplen sus mínimos respectivos")
          : uiFormat("at {level}+", { level: band(f.minimum) })}{" "}
        · {f.present}/{f.total} {uiText("contributions present")}
      </strong>
      {f.requirements.some((r) => r.evidence_state === "CONDITIONAL") && (
        <p>
          {x(
            "Conditional CC Boost: comparative band available, but the contextual minimum is not confirmed.",
            "Potenciación CC condicionada: tiene banda comparativa, pero el mínimo contextual no está confirmado.",
          )}
        </p>
      )}
      {f.requirements.some((r) => r.minimum && r.minimum !== f.minimum) && (
        <p>
          {f.requirements
            .map(
              (r) =>
                `${profileLabels[r.profile]}: ${band(r.minimum ?? f.minimum)}+`,
            )
            .join(" · ")}
        </p>
      )}
      {below.length > 0 && (
        <p>
          {uiText("Below minimum:")}{" "}
          {below
            .map(
              (r) =>
                `${r.side === "SELF_ONLY" ? uiText("Self") : uiText("Ally")} ${profileLabels[r.profile]} (${band(r.band)})`,
            )
            .join("; ")}
        </p>
      )}
    </section>
  );
}
function RolePosition({ position }: { position: MechanicalRolePosition }) {
  const role =
    position.role === "SUPPORT"
      ? uiText("Supports")
      : position.role === "VANGUARD"
        ? uiText("Vanguards")
        : uiText("Assaulters");
  return (
    <small className="mechanical-role-position">
      {position.rank_first === position.rank_last
        ? `#${position.rank_first}`
        : uiFormat("Tied #{first}–{last}", {
            first: position.rank_first,
            last: position.rank_last,
          })}{" "}
      / {position.total_candidates} {role} ·{" "}
      {position.side === "SELF_ONLY" ? uiText("Self") : uiText("Allies")}{" "}
      {uiText(metricLabels[position.metric])} {uiText("· MAX benchmark")}
    </small>
  );
}
const layerLabels = {
  DR_AIR: "DR/AIR",
  FINAL_DAMAGE: "Final Damage",
  ATTACK_DEFENSE: "ATK/DEF vector",
  ANTI_CONTROL: "Defensive CC",
};
const label = (s: string) =>
  uiText(
    displayLabel(
      s === "NONE"
        ? "Unassigned"
        : s === "SUPPORT"
          ? "Supporter"
          : s
              .toLowerCase()
              .replaceAll("_", " ")
              .replace(/^./, (c) => c.toUpperCase()),
    ),
  );
const signed = (n: number) => `${n > 0 ? "+" : ""}${n}`;
function selector(s: Selector) {
  const parts = [
    s.roles?.length
      ? `${uiText("role")} ${s.roles.map(label).join(" / ")}`
      : "",
    s.natures?.length
      ? `${uiText("Nature")} ${s.natures.map(label).join(" / ")}`
      : "",
    s.genders?.length
      ? `${uiText("gender")} ${s.genders.map(label).join(" / ")}`
      : "",
    s.combat_types?.length
      ? `${uiText("combat")} ${s.combat_types.map(label).join(" / ")}`
      : "",
    s.character_ids?.length ? `ID ${s.character_ids.join(" / ")}` : "",
    s.character_group_ids?.length
      ? `${uiText("groups")} ${s.character_group_ids.join(" / ")}`
      : "",
    s.is_main_character != null
      ? `${uiText("main")} ${uiText(String(s.is_main_character))}`
      : "",
  ].filter(Boolean);
  return parts.length ? parts.join(" · ") : uiText("Universal selector");
}
function NatureNote({ w }: { w: MechanicalWitness }) {
  return (
    <p className="mi-context">
      {w.natures.length === 6
        ? uiText("Any Nature (including unassigned)")
        : uiFormat("Best with {natures}", {
            natures: w.natures.map(label).join(" / "),
          })}{" "}
      {uiText("· discovery assumption")}
    </p>
  );
}
function Witness({
  w,
  profiles,
  layer,
}: {
  w: MechanicalWitness;
  profiles: MechanicalProfile[];
  layer?: MechanicalLayer | null;
}) {
  return (
    <section className="mi-witness">
      <strong>
        {w.side === "SELF_ONLY"
          ? uiText("Self")
          : uiFormat("Compatible ally: {name}", { name: w.recipient_name })}
      </strong>
      <NatureNote w={w} />
      {w.requirements.some(
        (r) => selector(r) !== uiText("Universal selector"),
      ) && (
        <p>
          {uiText("Requires:")}{" "}
          {Array.from(
            new Set(
              w.requirements
                .map(selector)
                .filter((r) => r !== uiText("Universal selector")),
            ),
          ).join("; ")}
        </p>
      )}
      {w.side === "ALLIES" && (
        <p>
          {uiFormat(
            "One real {role} recipient; {count} equivalent catalogue recipients in this selector class. This is not team coverage.",
            {
              role: label(w.recipient.role),
              count: w.equivalent_recipients.length,
            },
          )}
        </p>
      )}
      {w.profiles
        .filter((p) => profiles.includes(p.profile))
        .map((original) => {
          const selectedLayer = usesMechanicalLayer(original.profile)
            ? original.layers.find((l) => l.layer === layer)
            : undefined;
          const p = selectedLayer
            ? {
                ...original,
                band: selectedLayer.band,
                primary_layer: selectedLayer.layer,
              }
            : original;
          return (
            <div key={p.profile}>
              <MechanicalBand band={p.band}>
                {w.side === "SELF_ONLY" ? uiText("Self") : uiText("Ally")}{" "}
                {profileLabels[p.profile]} — {band(p.band)}
              </MechanicalBand>
              <p>
                <strong>
                  {selectedLayer ? uiText("Selected layer") : uiText("Primary")}
                  : {uiText(layerLabels[p.primary_layer])}
                </strong>{" "}
                · {engineText(p.breadth)}
              </p>
              {p.layers
                .filter(
                  (l) =>
                    l.layer === p.primary_layer ||
                    l.band === "HIGH" ||
                    l.band === "VERY_HIGH" ||
                    l.band === "EXCEPTIONAL",
                )
                .map((l) => (
                  <p key={l.layer}>
                    {l.layer !== p.primary_layer
                      ? uiText("Other strong layer: ")
                      : ""}
                    {l.components
                      .map((m) => {
                        const v = w.values.find((v) => v.metric === m)!;
                        return `${uiText(metricLabels[m])} ${signed(v.general_floor)} nominal (${v.general_floor > 0 ? band(v.band) : uiText("No positive general contribution")})`;
                      })
                      .join("; ")}{" "}
                    {l.layer === "ATTACK_DEFENSE"
                      ? uiFormat("· {count} independent High components", {
                          count: l.independent_strong_components,
                        })
                      : ""}
                    {l.layer === "ATTACK_DEFENSE" &&
                      l.primary_component &&
                      uiFormat(
                        " · Primary component: {component}; other vector components are supporting / separate channels.",
                        {
                          component: uiText(metricLabels[l.primary_component]),
                        },
                      )}
                    {l.layer === "ATTACK_DEFENSE" &&
                      p.profile === "TANKING" && (
                        <>
                          {" "}
                          {uiText(
                            "Tanking vector: both mechanisms Moderate+ give at least High; both High+ give at least Very High. The stronger band drops one level when the other mechanism is absent or more than two levels below. DEF channels count as one mechanism; no percentages are summed.",
                          )}
                        </>
                      )}
                  </p>
                ))}
            </div>
          );
        })}
      {w.robustness
        .filter(
          (r) => r.atom.signal.stat_id === "stat:resistance_to_ignore_defense",
        )
        .map((r, i) => (
          <p key={i}>
            {uiText("Robustness: RID ")}
            {signed(r.atom.value ?? 0)} {uiText("· no points or band lift")}
          </p>
        ))}
    </section>
  );
}
function AtomDetail({ a, value }: { a: Atom; value?: number }) {
  return (
    <li>
      <strong>
        {a.signal.stat_id ?? uiText("Counter / capability")}{" "}
        {signed(a.value ?? 0)}
      </strong>{" "}
      · {label(a.availability.level)}
      <div>{selector(a.recipients.selector)}</div>
      {value !== undefined && (
        <p>
          {a.signal.stat_id === "stat:control_rate"
            ? uiFormat(
                "Enemy Control Rate {rate} → certified defensive CC {value}",
                { rate: signed(a.value ?? 0), value: signed(value) },
              )
            : uiFormat("Effective nominal contribution: {value}", {
                value: signed(value),
              })}
        </p>
      )}
      {a.provenance.source_text && (
        <p>
          <q>{a.provenance.source_text}</q>
        </p>
      )}
      <details>
        <summary>{uiText("Provenance / operation")}</summary>
        <pre>{JSON.stringify(a, null, 2)}</pre>
      </details>
    </li>
  );
}
function EnvelopeDetails({ e }: { e: Envelope }) {
  return (
    <>
      <h4>{uiText("General opponent floor / matchup alternatives")}</h4>
      <p>
        {uiFormat(
          "{classes} selector classes from {contexts} logical contexts. Coverage is not a probability.",
          {
            classes: e.universe.equivalence_classes,
            contexts: e.universe.logical_contexts,
          },
        )}
      </p>
      <p>
        {e.universe.dimensions.map((value) => engineText(value)).join("; ") ||
          uiText("No enemy metadata restrictions")}
      </p>
      <details>
        <summary>{uiText("Floor / maximum / coverage proof")}</summary>
        <ul>
          {e.values.map((v) => (
            <li key={v.metric}>
              {uiText(metricLabels[v.metric] ?? label(v.metric))}
              {uiText(": general ")}
              {signed(v.general_floor)} {uiText("· matchup")}{" "}
              {signed(v.matchup_max)} {uiText("· floor scenarios")}{" "}
              {v.floor_scenarios.map((i) => i + 1).join(", ")}{" "}
              {uiText("· positive classes ")}
              {v.positive_classes} / {e.universe.equivalence_classes}
            </li>
          ))}
        </ul>
        <p>{engineText(e.universe.note)}</p>
      </details>
      {e.scenarios.map((s, i) => (
        <details key={i} open={e.scenarios.length === 1}>
          <summary>
            {uiText("Scenario ")}
            {i + 1}:{" "}
            {Array.from(
              new Set(
                s.selectors_matched
                  .map(selector)
                  .filter((x) => x !== uiText("Universal selector")),
              ),
            ).join("; ") || uiText("Other / universal selectors only")}
          </summary>
          <p>
            {uiText(
              "Selectors shown are jointly satisfied in this class. Different scenarios are alternative opponents.",
            )}
          </p>
          {Object.entries({
            "DR/AIR — defensive": s.impact.mitigation.dr_air,
            "Final Damage — defensive": s.impact.mitigation.final_damage,
            "DR/AIR — offensive": s.impact.amplification.dr_air,
            "Final Damage — offensive": s.impact.amplification.final_damage,
            "Anti-Control — certified defensive CC": s.impact.anti_control,
            "Survivability — HP (outside Mitigation)":
              s.impact.survivability.hp,
          }).map(([name, value]) => (
            <section key={name}>
              <h5>
                {uiText(name)}: {signed(value.value)}
              </h5>
              <p>
                {value.parts.map((p) => signed(p.signed_shift)).join(" ")} ={" "}
                {signed(value.value)}{" "}
                {uiText("nominal points in the applicable segment")}
              </p>
              <ul>
                {value.parts.map((p, j) => (
                  <AtomDetail key={j} a={p.atom} value={p.signed_shift} />
                ))}
              </ul>
              {value.parts.some((p) => p.restrictions.length > 0) && (
                <details>
                  <summary>{uiText("Mechanical restrictions / caps")}</summary>
                  <pre>
                    {JSON.stringify(
                      value.parts.map((p) => p.restrictions),
                      null,
                      2,
                    )}
                  </pre>
                </details>
              )}
            </section>
          ))}
          <h5>{uiText("ATK/DEF — components, never a summed scalar")}</h5>
          <ul>
            {s.impact.attack_defense.components.map((p, j) => (
              <AtomDetail key={j} a={p.atom} />
            ))}
          </ul>
          <details>
            <summary>
              {uiText(
                "Scenario robustness / counters — requirements retained, no points",
              )}
            </summary>
            <ul>
              {s.impact.robustness.map((r, j) => (
                <AtomDetail key={j} a={r.atom} />
              ))}
            </ul>
          </details>
          <details>
            <summary>
              {uiText("Conditional / Event / excluded / not evaluated")}
            </summary>
            <ul>
              {s.impact.excluded.map((p, j) => (
                <li key={j}>
                  {label(p.reason)}
                  <ul>
                    <AtomDetail a={p.atom} />
                  </ul>
                </li>
              ))}
            </ul>
          </details>
        </details>
      ))}
    </>
  );
}
export function MechanicalWhy({
  e,
  profiles,
  onClose,
  layer,
}: {
  e: MechanicalExplanation;
  profiles: MechanicalProfile[];
  onClose: () => void;
  layer?: MechanicalLayer | null;
}) {
  useLocale();
  const panel = useRef<HTMLElement>(null);
  useEffect(() => {
    if (panel.current?.closest("[hidden]")) return;
    panel.current?.focus({ preventScroll: true });
  }, []);
  const [index, setIndex] = useState(e.witness_indices[0] ?? 0);
  const w = e.witnesses[index];
  return (
    <article
      ref={panel}
      tabIndex={-1}
      className="gd-explanation"
      aria-label={uiFormat("Mechanical Why {name}", { name: e.entity.name })}
    >
      <button onClick={onClose}>{x("Close Why?", "Cerrar explicación")}</button>
      <h3>
        {e.entity.name} {uiText("· Mechanical Impact")}
      </h3>
      <p>{engineText(e.scope_note)}</p>
      {e.cc_source_nature && (
        <p>
          {x(
            `CC explanation fixes the candidate's build Nature to ${e.cc_source_nature}, chosen by the query. Recipient/Nature alternatives below share that build; the query evaluated the other source builds separately.`,
            `La explicación CC fija la naturaleza de build del candidato en ${label(e.cc_source_nature)}, elegida por la consulta. Las alternativas de destinatario/naturaleza comparten esa build; la consulta evaluó las otras builds propias por separado.`,
          )}
        </p>
      )}
      <Fulfillment f={e.fulfillment} />
      <ScopeNote scope={e.scope} />
      <p>
        {e.model_version} {uiText("· stage ")}
        {e.stage}{" "}
        {uiText("· Opponent: General · Static + Compatible setup counted")}
      </p>
      {e.witness_indices.length === 2 && (
        <p>
          {uiText("Self + Allies: compatible witnesses selected together")}{" "}
          {e.witness_indices
            .map(
              (i) =>
                `${i + 1} (${e.witnesses[i].side === "SELF_ONLY" ? uiText("Self") : uiText("Ally")})`,
            )
            .join(uiText(" and "))}
          {uiText(". Neither values nor bands are added.")}
        </p>
      )}
      <label>
        {uiText("Recipient / Nature witness")}{" "}
        <select
          value={index}
          onChange={(event) => setIndex(Number(event.target.value))}
        >
          {e.witnesses.map((w, i) => (
            <option value={i} key={i}>
              {i + 1}.{" "}
              {w.side === "SELF_ONLY" ? uiText("Self") : w.recipient_name} ·{" "}
              {label(w.recipient.nature)}
            </option>
          ))}
        </select>
      </label>
      <Witness w={w} profiles={profiles} layer={layer} />
      {w.cc && (
        <MechanicalCcEvidence
          cc={{
            ...w.cc,
            application: { ...w.cc.application, counters: e.cc_counters ?? {} },
          }}
          profiles={profiles}
          details
        />
      )}
      {e.role_positions
        .filter(
          (p) =>
            p.side === w.side &&
            p.metric === "ANTI_CONTROL" &&
            w.values.some(
              (v) => v.metric === p.metric && v.general_floor === p.value,
            ),
        )
        .map((p) => (
          <RolePosition key={`${p.side}-${p.metric}`} position={p} />
        ))}
      {!e.matching_witness_indices.includes(index) && (
        <p className="mi-context">
          {uiText(
            "Alternative evidence: this witness does not satisfy the complete current discovery query.",
          )}
        </p>
      )}
      <details>
        <summary>{uiText("Recipient requirements / metadata")}</summary>
        <p>
          {uiText(
            "Requirements for this selected witness; Nature alternatives retain their own contexts.",
          )}
        </p>
        <ul>
          {Array.from(new Set(w.requirements.map(selector))).map((s) => (
            <li key={s}>{s}</li>
          ))}
        </ul>
        <pre>{JSON.stringify(w.recipient, null, 2)}</pre>
      </details>
      <table>
        <caption>
          {uiText(
            "Independent general components (Self / Allies MAX reference)",
          )}
        </caption>
        <thead>
          <tr>
            <th>{uiText("Component")}</th>
            <th>{uiText("General floor")}</th>
            <th>{uiText("Matchup maximum")}</th>
            <th>{uiText("Band / state")}</th>
          </tr>
        </thead>
        <tbody>
          {w.values.map((v) => (
            <tr key={v.metric}>
              <th>{uiText(metricLabels[v.metric])}</th>
              <td>{signed(v.general_floor)}</td>
              <td>{signed(v.matchup_max)}</td>
              <td>
                {v.general_floor <= 0
                  ? uiText("No positive general contribution")
                  : band(v.band)}{" "}
                · {label(v.state)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <p>
        <strong>
          {uiText("Survivability: HP ")}
          {signed(w.hp_survivability)}
        </strong>{" "}
        {uiText("— no eHP calculation; does not change Tanking.")}
      </p>
      <details>
        <summary>
          {uiText("Robustness / counters — no points or band lift")}
        </summary>
        <ul>
          {w.robustness.map((r, i) => (
            <AtomDetail key={i} a={r.atom} />
          ))}
        </ul>
      </details>
      <EnvelopeDetails e={e.envelopes[index]} />
      <details>
        <summary>{uiText("Text / capabilities not evaluated")}</summary>
        <pre>{JSON.stringify(e.not_evaluated, null, 2)}</pre>
      </details>
      <details>
        <summary>{uiText("Population / normalization details")}</summary>
        <pre>
          {JSON.stringify(
            { values: w.values, populations: e.populations },
            null,
            2,
          )}
        </pre>
      </details>
      <p className="muted">
        {uiFormat(
          "Projection {projection} ms · ally resolution {allies} ms · {examined} real recipient/Nature contexts examined → {projected} projections. Explanation loaded on demand.",
          {
            projection: e.projection_ms.toFixed(1),
            allies: e.ally_resolution_ms.toFixed(1),
            examined: e.real_recipient_contexts_examined,
            projected: e.contexts_projected,
          },
        )}
      </p>
    </article>
  );
}
function periodLabel(p: ReleasePeriod | null) {
  const month = (d: { year: number; month: number }) =>
    `${d.year}-${String(d.month).padStart(2, "0")}`;
  return p ? `${month(p.from)} – ${month(p.through)}` : uiText("All time");
}
function ScopeNote({ scope }: { scope: MechanicalScope }) {
  return (
    <p className="mechanical-scope" role="note">
      {uiText("Results: ")}
      {periodLabel(scope.release_period)} · {scope.eligible_ninjas}{" "}
      {uiText("eligible Ninjas. Benchmark:")}{" "}
      {scope.benchmark === "FULL_CATALOGUE"
        ? uiText("Full catalogue")
        : uiFormat("Selected period ({period})", {
            period: periodLabel(scope.reference_period),
          })}{" "}
      · {scope.reference_ninjas}{" "}
      {uiText(
        "Ninjas · MAX reference · allies from full catalogue. ATK/DEF reference:",
      )}{" "}
      {scope.atk_def_reference === "ADJUSTED_25"
        ? uiText("Adjusted · 25% zeros (review calibration)")
        : uiText("Current")}
      .
      {scope.unknown_dates_excluded > 0 &&
        uiFormat(
          " {count} Ninjas with unknown dates excluded from the period.",
          { count: scope.unknown_dates_excluded },
        )}
      {scope.reference_ninjas <= 3 &&
        uiText(
          " Small reference population: some components may remain unbanded.",
        )}
    </p>
  );
}
function CardWitness({
  w,
  profiles,
  layer,
  rolePositions,
}: {
  w: MechanicalWitness;
  profiles: MechanicalProfile[];
  layer: MechanicalLayer | null;
  rolePositions: MechanicalRolePosition[];
}) {
  return (
    <section className="mechanical-card-witness">
      <strong>
        {w.side === "SELF_ONLY"
          ? uiText("Self")
          : uiFormat("Compatible ally: {name}", { name: w.recipient_name })}
      </strong>
      <NatureNote w={w} />
      {w.requirements.some(
        (r) => selector(r) !== uiText("Universal selector"),
      ) && (
        <p className="muted">
          {uiText("Requires:")}{" "}
          {Array.from(
            new Set(
              w.requirements
                .map(selector)
                .filter((s) => s !== uiText("Universal selector")),
            ),
          ).join("; ")}
        </p>
      )}
      {w.profiles
        .filter((p) => profiles.includes(p.profile))
        .map((p) => {
          const primary = p.layers.find(
            (l) =>
              l.layer ===
              (p.profile === "ANTI_CONTROL"
                ? p.primary_layer
                : (layer ?? p.primary_layer)),
          );
          if (!primary)
            return (
              <p key={p.profile} role="status">
                {x(
                  "Re-evaluating the selected layer…",
                  "Reevaluando la capa seleccionada…",
                )}
              </p>
            );
          return (
            <div key={p.profile} className="mechanical-card-profile">
              <MechanicalBand band={primary.band}>
                {w.side === "SELF_ONLY" ? uiText("Self") : uiText("Ally")}{" "}
                {profileLabels[p.profile]} — {band(primary.band)}
              </MechanicalBand>
              <small>
                {uiText("Primary: ")}
                {uiText(layerLabels[primary.layer])} · {engineText(p.breadth)}
              </small>
              <p>
                {primary.components
                  .map(
                    (m) =>
                      `${uiText(metricLabels[m])} ${signed(w.values.find((v) => v.metric === m)!.general_floor)}`,
                  )
                  .join("; ")}{" "}
                {uiText("· nominal")}
              </p>
              {p.layers.some(
                (l) =>
                  l.layer !== primary.layer &&
                  ["HIGH", "VERY_HIGH", "EXCEPTIONAL"].includes(l.band),
              ) && (
                <small>
                  {uiText("Other strong layers:")}{" "}
                  {p.layers
                    .filter(
                      (l) =>
                        l.layer !== primary.layer &&
                        ["HIGH", "VERY_HIGH", "EXCEPTIONAL"].includes(l.band),
                    )
                    .map((l) => uiText(layerLabels[l.layer]))
                    .join(" / ")}
                </small>
              )}
            </div>
          );
        })}
      {profiles.includes("ANTI_CONTROL") &&
        rolePositions
          .filter((p) => p.side === w.side && p.metric === "ANTI_CONTROL")
          .map((p) => (
            <RolePosition key={`${p.side}-${p.metric}`} position={p} />
          ))}
      {w.cc && <MechanicalCcEvidence cc={w.cc} profiles={profiles} />}
      {w.robustness
        .filter(
          (r) => r.atom.signal.stat_id === "stat:resistance_to_ignore_defense",
        )
        .map((r, i) => (
          <small key={i}>
            {uiText("RID ")}
            {signed(r.atom.value ?? 0)} {uiText("· robustness, no band lift")}
          </small>
        ))}
      {w.side === "ALLIES" && (
        <small>
          {uiText("One real compatible recipient; not whole-team coverage.")}
        </small>
      )}
    </section>
  );
}
export function MechanicalDiscovery(
  props: ComponentProps<typeof GuidedDiscovery>,
) {
  useLocale();
  const [q, setQ] = useState<MechanicalRequest>(
    props.session.mechanical ?? {
      profiles: ["TANKING"],
      min_band: "MODERATE",
      impact: "ANY",
      role: "ALL",
      stage: "MAX",
      layer: null,
      release_period: null,
      benchmark: "FULL_CATALOGUE",
      atk_def_reference: "CURRENT",
      match_count: null,
    },
  );
  const [response, setResponse] = useState<MechanicalResponse>();
  const [error, setError] = useUiTextState();
  const [loading, setLoading] = useState(true);
  const [why, setWhy] = useState<MechanicalExplanation>();
  const [whyError, setWhyError] = useUiTextState();
  const [selected, setSelected] = useState<{ id: string; stage: string }>();
  const [page, setPage] = useState(0);
  const list = useRef<HTMLElement>(null);
  useEffect(() => {
    let live = true;
    setLoading(true);
    setError("");
    setWhy(undefined);
    setSelected(undefined);
    setPage(0);
    mechanicalApi
      .discover(q)
      .then((r) => {
        if (live) setResponse(r);
      })
      .catch((e) => {
        if (live) setError(() => errorMessage(e));
      })
      .finally(() => {
        if (live) setLoading(false);
      });
    return () => {
      live = false;
    };
  }, [q]);
  useEffect(() => {
    let live = true;
    setWhy(undefined);
    setWhyError("");
    if (selected)
      mechanicalApi
        .explain(selected.id, selected.stage, q)
        .then((e) => {
          if (live) setWhy(e);
        })
        .catch((e) => {
          if (live) setWhyError(() => errorMessage(e));
        });
    return () => {
      live = false;
    };
  }, [selected, q]);
  function update(patch: Partial<MechanicalRequest>) {
    const next = { ...q, ...patch };
    // Mechanical Impact has one visible minimum for every selected profile.
    delete next.profile_minimums;
    if (patch.profiles) delete next.include_unclassified;
    const count = mechanicalRequirementCount(next);
    if (next.match_count != null && next.match_count >= count)
      next.match_count = null;
    props.update({ mechanical: next });
    setQ(next);
  }
  function changePage(p: number) {
    setPage(p);
    if (list.current) list.current.scrollTop = 0;
  }
  const now = new Date();
  const through = { year: now.getFullYear(), month: now.getMonth() + 1 };
  const year = q.release_period?.from.year;
  function changePeriod(y: string, m = q.release_period?.from.month ?? 1) {
    if (Number(y) === through.year) m = Math.min(m, through.month);
    update(
      y
        ? { release_period: { from: { year: Number(y), month: m }, through } }
        : { release_period: null, benchmark: "FULL_CATALOGUE" },
    );
  }
  const years = response?.release_years.filter((y) => y <= through.year) ?? [];
  const pages = Math.max(1, Math.ceil((response?.total ?? 0) / 8));
  const requirements = mechanicalRequirementCount(q);
  return (
    <section
      className="discovery guided-discovery"
      aria-label={uiText("Mechanical Impact discovery")}
    >
      <header className="dsc-header">
        <div>
          <span className="eyebrow">{x("Ninjas", "Ninjas")}</span>
          <h2>{x("Guided Discovery", "Descubrimiento guiado")}</h2>
        </div>
        <p className="muted gd-intro">
          {uiText(
            "Every selected contribution must be present in a coherent setup. Match controls how many must reach the minimum. HP and counters stay separate.",
          )}
        </p>
      </header>
      <div className="dsc-toolbar mechanical-toolbar">
        <button
          className="gd-link"
          onClick={() => props.onAdvancedFilters("Ninjas")}
        >
          {x("Advanced Filters →", "Filtros avanzados →")}
        </button>
        <div className="dsc-toolbar-row">
          <fieldset className="gd-profiles">
            <legend>{uiText("Profiles · all contributions required")}</legend>
            <div className="gd-chips">
              {(
                [
                  "TANKING",
                  "DAMAGE",
                  "ANTI_CONTROL",
                  "CC_APPLICATION",
                  "CC_BOOST",
                ] as const
              ).map((p) => (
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
                          ? q.profiles.filter((x) => x !== p)
                          : [...q.profiles, p],
                      })
                    }
                  />
                  {profileLabels[p]}
                </label>
              ))}
            </div>
          </fieldset>
          <fieldset className="gd-choice">
            <legend>{uiText("Impact")}</legend>
            {q.profiles.length > 0 && q.profiles.every(isCcProfile) && (
              <small>
                {x(
                  "Fixed CC scopes: Application owns its ability; Boost reaches another ally.",
                  "Ámbitos CC fijos: Aplicación propia; Potenciación a otro aliado.",
                )}
              </small>
            )}
            <div className="gd-segmented">
              {(["ANY", "SELF_ONLY", "ALLIES", "SELF_AND_ALLIES"] as const).map(
                (m) => (
                  <button
                    key={m}
                    type="button"
                    aria-pressed={q.impact === m}
                    onClick={() => update({ impact: m })}
                  >
                    {
                      {
                        ANY: uiText("Any"),
                        SELF_ONLY: displayLabel(uiText("Self")),
                        ALLIES: displayLabel(uiText("Allies")),
                        SELF_AND_ALLIES: uiText("Self + Allies"),
                      }[m]
                    }
                  </button>
                ),
              )}
            </div>
          </fieldset>
          <label className="mechanical-match-control">
            {uiText("Match · ")}
            {requirements}{" "}
            {requirements === 1
              ? uiText("requirement")
              : uiText("requirements")}
            <select
              aria-label={uiText("Match")}
              value={q.match_count ?? "ALL"}
              disabled={requirements <= 1}
              onChange={(e) =>
                update({
                  match_count:
                    e.target.value === "ALL" ? null : Number(e.target.value),
                })
              }
            >
              <option value="ALL">
                {uiText("All (")}
                {requirements})
              </option>
              {Array.from(
                { length: Math.max(0, requirements - 1) },
                (_, i) => requirements - i - 1,
              ).map((k) => (
                <option key={k} value={k}>
                  {uiText("At least ")}
                  {k} {uiText("of")} {requirements}
                </option>
              ))}
            </select>
            <small>
              {uiText("All ")}
              {requirements}
              {uiText(" contributions must exist;")}{" "}
              {q.match_count ?? requirements}
              {uiText(" must reach ")}
              {band(q.min_band)}+.
            </small>
          </label>
        </div>
        <details className="gd-refine" open>
          <summary>{uiText("Refine")}</summary>
          <div className="mechanical-refine-grid">
            <fieldset className="gd-choice mechanical-minimum">
              <legend>{uiText("Minimum")}</legend>
              <div className="gd-segmented">
                {(["MINOR", "MODERATE", "HIGH", "VERY_HIGH"] as const).map(
                  (m) => (
                    <button
                      key={m}
                      type="button"
                      aria-label={`${label(m)} ${uiText("or better")}`}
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
              {uiText("Stage")}{" "}
              <select
                aria-label={uiText("Stage")}
                value={q.stage}
                onChange={(e) =>
                  update({
                    stage: e.target.value as MechanicalRequest["stage"],
                  })
                }
              >
                {["MAX", "BASE", "CURRENT"].map((r) => (
                  <option key={r} value={r}>
                    {label(r)}
                  </option>
                ))}
              </select>
            </label>
            <label>
              {uiText("Layer")}{" "}
              <select
                aria-label={uiText("Layer")}
                disabled={!q.profiles.some(usesMechanicalLayer)}
                value={q.layer ?? "ALL"}
                onChange={(e) =>
                  update({
                    layer:
                      e.target.value === "ALL"
                        ? null
                        : (e.target.value as MechanicalLayer),
                  })
                }
              >
                <option value="ALL">{uiText("Best valid layer")}</option>
                {(["DR_AIR", "FINAL_DAMAGE", "ATTACK_DEFENSE"] as const).map(
                  (l) => (
                    <option key={l} value={l}>
                      {displayLabel(uiText(layerLabels[l]))}
                    </option>
                  ),
                )}
              </select>
            </label>
            <label>
              {uiText("Role")}{" "}
              <select
                aria-label={uiText("Role")}
                value={q.role}
                onChange={(e) =>
                  update({ role: e.target.value as MechanicalRequest["role"] })
                }
              >
                {["ALL", "VANGUARD", "ASSAULTER", "SUPPORTER"].map((r) => (
                  <option key={r} value={r}>
                    {label(r)}
                  </option>
                ))}
              </select>
            </label>
            <label>
              {uiText("Released since")}{" "}
              <select
                aria-label={uiText("Release year")}
                value={year ?? "ALL"}
                onChange={(e) =>
                  changePeriod(e.target.value === "ALL" ? "" : e.target.value)
                }
              >
                <option value="ALL">{uiText("All time")}</option>
                {years.map((y) => (
                  <option key={y} value={y}>
                    {y}
                  </option>
                ))}
              </select>
            </label>
            <label>
              {uiText("Month")}{" "}
              <select
                aria-label={uiText("Release month")}
                disabled={!year}
                value={q.release_period?.from.month ?? 1}
                onChange={(e) =>
                  changePeriod(String(year), Number(e.target.value))
                }
              >
                {Array.from({ length: 12 }, (_, i) => i + 1).map((m) => (
                  <option
                    key={m}
                    value={m}
                    disabled={year === through.year && m > through.month}
                  >
                    {String(m).padStart(2, "0")}
                  </option>
                ))}
              </select>
            </label>
            <label>
              {uiText("Benchmark")}{" "}
              <select
                aria-label={uiText("Benchmark")}
                value={q.benchmark}
                onChange={(e) =>
                  update({
                    benchmark: e.target.value as MechanicalRequest["benchmark"],
                  })
                }
              >
                <option value="FULL_CATALOGUE">
                  {uiText("Full catalogue")}
                </option>
                <option value="SELECTED_PERIOD" disabled={!year}>
                  {uiText("Selected period")}
                </option>
              </select>
            </label>
            <p className="muted">
              {uiText("Opponent: ")}
              <strong>{uiText("General")}</strong>
              {uiText(" · matchups in Why?")}
            </p>
            <label>
              {uiText("ATK/DEF reference")}{" "}
              <select
                aria-label={uiText("ATK/DEF reference")}
                aria-describedby="atk-def-reference-note"
                value={q.atk_def_reference ?? "CURRENT"}
                onChange={(e) =>
                  update({
                    atk_def_reference: e.target
                      .value as MechanicalRequest["atk_def_reference"],
                  })
                }
              >
                <option value="CURRENT">{uiText("Current")}</option>
                <option value="ADJUSTED_25">
                  {uiText("Adjusted · 25% zeros")}
                </option>
              </select>
            </label>
            <p className="muted" id="atk-def-reference-note">
              {uiText(
                "Review calibration for defensive ATK/DEF only. Adjusted uses 75% real contribution weight and 25% zero reference weight. Kit values and requirements stay the same; bands, matches and order can change.",
              )}
            </p>
          </div>
          {q.profiles.includes("CC_BOOST") && (
            <label>
              <input
                type="checkbox"
                checked={q.include_conditional_cc ?? false}
                onChange={(e) =>
                  update({ include_conditional_cc: e.target.checked })
                }
              />
              {x(
                "Include conditional CC Boost candidates (minimum not confirmed)",
                "Incluir potenciadores CC condicionados (mínimo sin confirmar)",
              )}
            </label>
          )}
          <details className="mechanical-policy">
            <summary>{uiText("How this query is evaluated")}</summary>
            <p>
              {uiText(
                "Any evaluates the requirements in Self OR one compatible Ally, never split between sides. Self + Allies counts both sides in a compatible pair. Every selected requirement must have a positive general contribution, even below the minimum. Match relaxes intensity, never presence. Nature is a controllable discovery hypothesis; no values are added.",
              )}
            </p>
            <p>
              {uiText(
                "Static + Compatible setup counted for numerical profiles. CC uses declarative skill capabilities with fixed scopes and adaptive bands. Conditional CC Boost candidates never certify confirmed minima. Individual component bands compare percentile and magnitude; baseline can remain unbanded.",
              )}
            </p>
            <p>
              {uiText(
                "Tanking ATK/DEF evaluates DEF reinforcement and general Enemy ATK suppression together: both Moderate+ give at least High; both High+ give at least Very High. The stronger band drops one level if the other mechanism is absent or more than two levels below. Component bands use the selected reference; positive Minor stays Minor. Damage keeps its existing vector evaluation.",
              )}
            </p>
            <p>
              {uiText(
                "Release dates filter source Ninjas through the current month. Full catalogue uses the full MAX reference; Selected period rebuilds MAX populations using that period. Role does not change benchmarks. Neither setting restricts compatible allies or adds growth stats.",
              )}
            </p>
          </details>
        </details>
      </div>
      <div className="dsc-body mechanical-body">
        <section
          className="gd-pane mechanical-result-list"
          ref={list}
          tabIndex={0}
          aria-label={uiText("Mechanical discovery scroll area")}
        >
          {loading ? (
            <p role="status">{uiText("Evaluating mechanical contexts…")}</p>
          ) : error ? (
            <p role="alert">{engineText(error)}</p>
          ) : (
            response && (
              <>
                <p className="count" role="status">
                  {q.profiles.some(isCcProfile)
                    ? x(
                        `${response.total} matches / ${response.evaluated} evaluated Ninjas`,
                        `${response.total} resultados / ${response.evaluated} ninjas evaluados`,
                      )
                    : x(
                        `${response.total} matches / ${response.evaluated} evaluated Ninjas`,
                        `${response.total} resultados / ${response.evaluated} ninjas evaluados`,
                      )}
                </p>
                <ScopeNote scope={response.scope} />
                <p className="muted mechanical-order">
                  {engineText(response.order_note)}
                </p>
                {response.omitted_current.length > 0 && (
                  <details>
                    <summary>
                      {response.omitted_current.length}
                      {uiText(
                        " Current stages unavailable / ambiguous / missing",
                      )}
                    </summary>
                    <p>{response.omitted_current.join(", ")}</p>
                    <p>
                      {uiText(
                        "Saved Builds supply awakening only, never Nature.",
                      )}
                    </p>
                  </details>
                )}
                {response.total === 0 && (
                  <p className="gd-empty">
                    {uiText(
                      "No Ninjas satisfy this query. You can lower Match or Minimum; every selected contribution must still exist. Check the release period too; small benchmarks can leave positive contributions unbanded.",
                    )}
                  </p>
                )}
                <ul className="gd-results">
                  {response.cards.slice(page * 8, page * 8 + 8).map((c) => (
                    <li
                      className={`gd-card${selected?.id === c.entity.id ? " selected" : ""}`}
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
                            {label(c.role)} · {c.stage}
                            {c.release_year &&
                              ` · ${c.release_year}${c.release_month ? `-${String(c.release_month).padStart(2, "0")}` : uiText(" (month unknown)")}`}
                          </small>
                        </div>
                        <button
                          className="gd-why"
                          aria-pressed={selected?.id === c.entity.id}
                          onClick={() =>
                            setSelected(
                              selected?.id === c.entity.id
                                ? undefined
                                : { id: c.entity.id, stage: c.stage },
                            )
                          }
                        >
                          {uiText("Why? ")}
                          {c.entity.name}
                        </button>
                      </div>
                      <Fulfillment f={c.fulfillment} />
                      {c.witnesses.map((w, i) => (
                        <CardWitness
                          key={i}
                          w={w}
                          profiles={q.profiles}
                          layer={q.layer}
                          rolePositions={c.role_positions}
                        />
                      ))}
                      <button
                        className="gd-link"
                        onClick={() =>
                          props.onOpenInLibrary("Ninjas", c.entity.id)
                        }
                      >
                        {uiText("Open in Library →")}
                      </button>
                    </li>
                  ))}
                </ul>
                <nav
                  aria-label={uiText("Mechanical result pages")}
                  className="mechanical-pager"
                >
                  <button
                    disabled={page === 0}
                    onClick={() => changePage(page - 1)}
                  >
                    {uiText("Previous")}
                  </button>
                  <span>
                    {uiText("Page ")}
                    {page + 1} / {pages}
                  </span>
                  <button
                    disabled={page + 1 >= pages}
                    onClick={() => changePage(page + 1)}
                  >
                    {uiText("Next")}
                  </button>
                </nav>
              </>
            )
          )}
        </section>
        <section
          className="detail-pane dsc-detail"
          aria-label={uiText("Mechanical explanation")}
        >
          {!selected ? (
            <div className="welcome dsc-welcome">
              <span className="seal" aria-hidden="true">
                探
              </span>
              <p>
                {uiText(
                  "Select Why? to inspect the recipient, layers and opponent coverage.",
                )}
              </p>
            </div>
          ) : whyError ? (
            <p role="alert">{whyError}</p>
          ) : !why ? (
            <p role="status">{uiText("Loading Mechanical Why…")}</p>
          ) : (
            <MechanicalWhy
              key={`${why.entity.id}:${JSON.stringify(q)}`}
              e={why}
              profiles={q.profiles}
              layer={q.layer}
              onClose={() => {
                setWhy(undefined);
                setSelected(undefined);
              }}
            />
          )}
        </section>
      </div>
    </section>
  );
}
