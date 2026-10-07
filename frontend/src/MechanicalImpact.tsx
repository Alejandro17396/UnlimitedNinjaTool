import { useState } from "react";
import type {
  EvidenceMaximum,
  EvidenceValue,
  EvidenceWitness,
  ImpactActor,
  ImpactMetric,
  MechanicalImpactEvidence,
  RecipientEvidence,
} from "./strategicApi";

const labels: Record<ImpactMetric, string> = {
  DR_AIR_DEFENSIVE: "DR/AIR differential",
  FINAL_DAMAGE_DEFENSIVE: "Final Damage differential",
  ANTI_CONTROL: "Defensive CC contribution",
  HP_SURVIVABILITY: "HP from kit",
  DR_AIR_OFFENSIVE: "Offensive DR/AIR differential",
  FINAL_DAMAGE_OFFENSIVE: "Offensive Final Damage differential",
};
const signed = (n: number) => `${n > 0 ? "+" : ""}${n}`;
const words = (s: string) => s.toLowerCase().replaceAll("_", " ");
const nature = (s: string) =>
  s === "NONE" ? "Unassigned" : s[0] + s.slice(1).toLowerCase();
function actorText(a: ImpactActor, e: MechanicalImpactEvidence) {
  return `${e.catalogue_names[a.character_id] ?? a.character_id} · ${a.role === "SUPPORT" ? "Supporter" : nature(a.role)} · ${nature(a.nature)}`;
}
function PartDetails({
  value,
  e,
}: {
  value: EvidenceValue;
  e: MechanicalImpactEvidence;
}) {
  return (
    <>
      <p className="mi-breakdown">
        {signed(value.value)}
        {value.parts.length > 0 &&
          ` = ${value.parts.map((p) => signed(p.signed_shift)).join(" ")}`}
      </p>
      <p className="muted">{value.reason}</p>
      <ul>
        {value.parts.map((p, i) => {
          const a = e.atoms[p.atom];
          return (
            <li key={i}>
              <strong>
                {signed(p.signed_shift)} · {a.display.signal}
              </strong>
              <div>{a.display.recipients}</div>
              {p.component === "CERTIFIED_ENEMY_CONTROL_SUPPRESSION" ? (
                <p>
                  Enemy Control Rate {signed(a.display.value ?? 0)} → certified
                  defensive CC {signed(p.signed_shift)}
                </p>
              ) : p.component.includes("ENEMY") &&
                a.display.value !== undefined ? (
                <p>
                  Source: enemy {a.display.signal} {signed(a.display.value)} →
                  nominal differential {signed(p.signed_shift)}
                </p>
              ) : null}
              <small>
                {words(p.component)} · {a.display.availability} ·{" "}
                {a.display.unit}
              </small>
              {a.display.source && (
                <p>
                  <q>{a.display.source}</q>
                </p>
              )}
              <details>
                <summary>Provenance / restrictions</summary>
                <p>
                  {a.atom.provenance.effect_id} · action{" "}
                  {a.atom.provenance.action_index}
                </p>
                {p.restrictions.map((r, j) => (
                  <pre key={j}>{JSON.stringify(r, null, 2)}</pre>
                ))}
              </details>
            </li>
          );
        })}
      </ul>
    </>
  );
}
function Metric({
  maximum: m,
  evidence,
  e,
}: {
  maximum: EvidenceMaximum;
  evidence: RecipientEvidence;
  e: MechanicalImpactEvidence;
}) {
  const [choice, setChoice] = useState(0);
  const index =
    m.witness_indices[Math.min(choice, m.witness_indices.length - 1)];
  const w = evidence.witnesses[index];
  if (!w) return null;
  const value = w.metrics.find((v) => v.metric === m.metric)!;
  const role = m.within_role;
  return (
    <details className="mi-metric">
      <summary>
        <strong>
          {labels[m.metric]} {signed(m.value)}
        </strong>
        <span className="mi-condition">
          {m.natures.length === 6
            ? "Any Nature"
            : `Best with ${m.natures.map(nature).join(" / ")}`}
        </span>
        <span className="mi-condition">
          Recipient: {actorText(w.context.recipient, e)}
        </span>
        {w.requirements
          .filter((r) => value.parts.some((p) => p.atom === r.atom))
          .map((r) => (
            <span key={r.atom} className="mi-condition">
              Requires: {r.description}
            </span>
          ))}
      </summary>
      {m.witness_indices.length > 1 && (
        <label>
          Alternative witness{" "}
          <select
            value={choice}
            onChange={(ev) => setChoice(Number(ev.target.value))}
          >
            {m.witness_indices.map((id, i) => (
              <option key={id} value={i}>
                {actorText(evidence.witnesses[id].context.recipient, e)}
              </option>
            ))}
          </select>
        </label>
      )}
      <p>Witness: {actorText(w.context.recipient, e)}</p>
      {w.requirements.length > 0 && (
        <ul aria-label="Requirements">
          {w.requirements.map((r) => (
            <li key={r.atom}>{r.description}</li>
          ))}
        </ul>
      )}
      <PartDetails value={value} e={e} />
      {m.nature_independent_value !== null && (
        <p>
          Nature-independent contribution: {signed(m.nature_independent_value)}.
          The compatible total remains a Discovery hypothesis.
        </p>
      )}
      {role ? (
        <p
          className="mi-rank"
          title="Raw within-role metric rank at MAX, including zero contributors and ties. No role band."
        >
          {role.rank_first === role.rank_last
            ? `#${role.rank_first}`
            : `Tied #${role.rank_first}–${role.rank_last}`}{" "}
          / {role.total_candidates}{" "}
          {role.role === "SUPPORT"
            ? "Supports"
            : role.role === "VANGUARD"
              ? "Vanguards"
              : "Assaulters"}{" "}
          · Self {labels[m.metric]}
        </p>
      ) : (
        <small>{m.rank_omission_reason}</small>
      )}
    </details>
  );
}
function WitnessDetails({
  w,
  e,
}: {
  w: EvidenceWitness;
  e: MechanicalImpactEvidence;
}) {
  return (
    <div className="mi-context">
      <p>
        <strong>Recipient:</strong> {actorText(w.context.recipient, e)}
      </p>
      <p>
        <strong>Opponent:</strong>{" "}
        {w.context.opponent
          ? actorText(w.context.opponent, e)
          : "Unspecified · only universal suppression counted"}
      </p>
      <p>
        <strong>Requirements:</strong>{" "}
        {w.requirements.length === 0
          ? "No qualified selector required"
          : "Recorded selectors below must be satisfied"}
      </p>
      <ul>
        {w.requirements.map((r) => (
          <li key={r.atom}>{r.description}</li>
        ))}
      </ul>
      <h4>ATK/DEF vector — components, no total</h4>
      {w.attack_defense.length === 0 ? (
        <p>No certified component counted.</p>
      ) : (
        <ul>
          {w.attack_defense.map((p, i) => (
            <li key={i}>
              {e.atoms[p.atom].display.signal}{" "}
              {signed(e.atoms[p.atom].display.value ?? 0)} ·{" "}
              {e.atoms[p.atom].display.recipients}
              <small className="mi-condition">
                {e.atoms[p.atom].display.unit}
              </small>
              {e.atoms[p.atom].display.source && (
                <q>{e.atoms[p.atom].display.source}</q>
              )}
              <details>
                <summary>Provenance / component</summary>
                <p>
                  {words(p.component)} ·{" "}
                  {e.atoms[p.atom].atom.provenance.effect_id} · action{" "}
                  {e.atoms[p.atom].atom.provenance.action_index}
                </p>
              </details>
            </li>
          ))}
        </ul>
      )}
      <h4>Robustness / counters — no added points or band</h4>
      <ul>
        {w.robustness.map((p, i) => (
          <li key={i}>
            {e.atoms[p.atom].display.signal}{" "}
            {e.atoms[p.atom].display.value !== undefined &&
              signed(e.atoms[p.atom].display.value!)}{" "}
            · {words(p.association)}
            <div>{e.atoms[p.atom].display.recipients}</div>
            {e.atoms[p.atom].display.source && (
              <q>{e.atoms[p.atom].display.source}</q>
            )}
            <details>
              <summary>Provenance</summary>
              <p>
                {e.atoms[p.atom].atom.provenance.effect_id} · action{" "}
                {e.atoms[p.atom].atom.provenance.action_index}
              </p>
            </details>
            {p.coverage ? (
              <details>
                <summary>
                  Single-source catalogue coverage · not battle coverage
                </summary>
                <pre>{JSON.stringify(p.coverage, null, 2)}</pre>
              </details>
            ) : (
              <small className="mi-condition">Coverage not certified</small>
            )}
          </li>
        ))}
      </ul>
      <details>
        <summary>
          Excluded from this simultaneous total ({w.excluded.length})
        </summary>
        <ul>
          {w.excluded.map((x, i) => (
            <li key={i}>
              <strong>{words(x.reason)}</strong> ·{" "}
              {e.atoms[x.atom].display.signal}{" "}
              {e.atoms[x.atom].display.value !== undefined &&
                signed(e.atoms[x.atom].display.value!)}
              <div>{e.atoms[x.atom].display.recipients}</div>
              <small>
                {e.atoms[x.atom].display.availability} ·{" "}
                {e.atoms[x.atom].display.availability_note} ·{" "}
                {e.atoms[x.atom].display.unit}
              </small>
              {e.atoms[x.atom].display.source && (
                <p>
                  <q>{e.atoms[x.atom].display.source}</q>
                </p>
              )}
            </li>
          ))}
        </ul>
      </details>
      <details>
        <summary>
          Equivalent real recipient contexts ({w.equivalent_recipients.length})
        </summary>
        <ul>
          {w.equivalent_recipients.map((a, i) => (
            <li key={i}>{actorText(a, e)}</li>
          ))}
        </ul>
      </details>
    </div>
  );
}
function Recipient({
  evidence,
  e,
}: {
  evidence: RecipientEvidence;
  e: MechanicalImpactEvidence;
}) {
  const [context, setContext] = useState(
    evidence.maxima.find((m) => m.metric === "ANTI_CONTROL")
      ?.witness_indices[0] ?? 0,
  );
  if (evidence.witnesses.length === 0)
    return (
      <p>
        No compatible real catalogue recipient. No witness or total invented.
      </p>
    );
  const sections: [string, ImpactMetric[]][] = [
    ["Mitigation — Direct", ["DR_AIR_DEFENSIVE", "FINAL_DAMAGE_DEFENSIVE"]],
    ["Anti-Control", ["ANTI_CONTROL"]],
    ["Survivability — separate from mitigation", ["HP_SURVIVABILITY"]],
    ["Amplification — Direct", ["DR_AIR_OFFENSIVE", "FINAL_DAMAGE_OFFENSIVE"]],
  ];
  return (
    <>
      <p className="muted">
        Each metric has its own compatible witness. Independent maxima may
        require different contexts; they are not one build or a multi-objective
        match.
      </p>
      {sections.map(([heading, metrics]) => (
        <div key={heading} className="mi-section">
          <h4>{heading}</h4>
          {evidence.maxima
            .filter((m) => metrics.includes(m.metric))
            .map((m) => (
              <Metric key={m.metric} maximum={m} evidence={evidence} e={e} />
            ))}
        </div>
      ))}
      <details className="mi-contexts">
        <summary>Coherent context: ATK/DEF, counters and exclusions</summary>
        <label>
          Context{" "}
          <select
            value={context}
            onChange={(ev) => setContext(Number(ev.target.value))}
          >
            {evidence.witnesses.map((w, i) => (
              <option key={i} value={i}>
                {actorText(w.context.recipient, e)}
              </option>
            ))}
          </select>
        </label>
        <WitnessDetails w={evidence.witnesses[context]} e={e} />
      </details>
    </>
  );
}
export function MechanicalImpact({
  evidence: e,
}: {
  evidence: MechanicalImpactEvidence;
}) {
  const [view, setView] = useState("Self");
  return (
    <section className="section mi-panel" aria-label="Mechanical Impact">
      <h3>
        Mechanical Impact <span className="tag">Unbanded evidence</span>
      </h3>
      <p>{e.scope_note}</p>
      <p>
        Stage: <strong>{e.stage}</strong> · Nature assumption:{" "}
        <strong>Best compatible</strong>
      </p>
      <p>
        Opponent: <strong>Unspecified</strong> · provisional policy. Only
        universal suppression enters the main totals.
      </p>
      <p>{e.counted_contribution}</p>
      <p className="notice">
        DR/AIR and Final Damage are nominal points of the differential in the
        applicable segment, not a percentage of final damage avoided.
        Floors/caps require full build and opponent baselines. HP is separate;
        no eHP is calculated.
      </p>
      <div
        role="tablist"
        aria-label="Impact evidence recipient"
        className="gd-segmented"
      >
        {[
          "Self",
          "Compatible ally",
          ...(e.pairs.length ? ["Self + Ally"] : []),
        ].map((v) => (
          <button
            key={v}
            role="tab"
            aria-selected={view === v}
            onClick={() => setView(v)}
          >
            {v}
          </button>
        ))}
      </div>
      <div role="tabpanel" aria-label={view}>
        {view === "Self" ? (
          <Recipient evidence={e.self_evidence} e={e} />
        ) : view === "Compatible ally" ? (
          <>
            <p>
              Best compatible real catalogue recipient per metric. Requirements
              are mandatory. The receiver's own kit is not added; this is not
              whole-team coverage.
            </p>
            <Recipient evidence={e.ally_evidence} e={e} />
          </>
        ) : (
          <>
            <p>
              Each pair below proves coexistence for one metric, with the same
              unspecified opponent. Values remain independent; no sum, combined
              band or multi-objective query is produced.
            </p>
            {e.pairs.map((p, i) => (
              <details key={i}>
                <summary>{labels[p.metric]} · compatible Self + Ally</summary>
                <h4>Self</h4>
                <WitnessDetails
                  w={e.self_evidence.witnesses[p.self_witness]}
                  e={e}
                />
                <PartDetails
                  value={e.self_evidence.witnesses[p.self_witness].metrics.find(
                    (v) => v.metric === p.metric,
                  )!}
                  e={e}
                />
                <h4>Ally</h4>
                <WitnessDetails
                  w={e.ally_evidence.witnesses[p.ally_witness]}
                  e={e}
                />
                <PartDetails
                  value={e.ally_evidence.witnesses[p.ally_witness].metrics.find(
                    (v) => v.metric === p.metric,
                  )!}
                  e={e}
                />
              </details>
            ))}
          </>
        )}
      </div>
      <details className="mi-scenarios">
        <summary>Conditional / alternative scenarios</summary>
        <p>
          These opponent scenarios are alternatives to the main context, never
          combined with each other. Conditional/Event signals remain excluded
          from simultaneous totals even when legacy Contribution is Potential.
        </p>
        {e.opponent_scenarios.map((s, i) => (
          <details key={i}>
            <summary>{s.requirements.join(" · ")}</summary>
            <p>
              Separate Self scenario. Opponent witness:{" "}
              {actorText(s.opponent, e)}
            </p>
            <Recipient evidence={s.self_evidence} e={e} />
          </details>
        ))}
        {e.atoms
          .filter((a) =>
            ["CONDITIONAL", "EVENT"].includes(a.display.availability),
          )
          .map((a, i) => (
            <div key={i} className="mi-excluded">
              <strong>
                {a.display.signal}{" "}
                {a.display.value !== undefined && signed(a.display.value)} ·
                excluded from simultaneous total
              </strong>
              <p>
                {a.display.recipients} · {a.display.availability} ·{" "}
                {a.display.availability_note}
              </p>
              {a.display.source && <q>{a.display.source}</q>}
            </div>
          ))}
        <details>
          <summary>Not evaluated ({e.not_evaluated.length})</summary>
          <ul>
            {e.not_evaluated.map((n, i) => (
              <li key={i}>
                {n.location} · {words(n.reason)} · <q>{n.text}</q>
              </li>
            ))}
          </ul>
        </details>
      </details>
    </section>
  );
}
