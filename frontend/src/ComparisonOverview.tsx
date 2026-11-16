import { Fragment, useEffect, useState, type ReactNode } from "react";
import type {
  ComparisonItem,
  Differences,
  NumericDifference,
  StatDirections,
} from "./comparisonApi";
import {
  audience,
  pairNames,
  quantity,
  readDifference,
  recordedBonusEffects,
} from "./comparisonPresentation";
import { t, tf } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { ComparisonPagination } from "./ComparisonPagination";
import { PlayerComparison } from "./PlayerComparison";
import type { PlayerViews, RecordedGrant } from "./comparisonApi";
import { Modal } from "./SavedDialogs";
import { setCombatEffects, type CombatEntry } from "./setCombatEffects";

const scopes = {
  self: "cmpWearer",
  allies: "cmpAllies",
  enemy: "cmpEnemies",
} as const;
type Scope = keyof typeof scopes;
type EventNote = CombatEntry;
function eventNotes(
  d: Differences,
  side: "a" | "b",
  item: ComparisonItem,
): EventNote[] {
  if (item.domain === "ACCESSORY" || item.domain === "EQUIPMENT")
    return setCombatEffects(d, side, item);
  const notes: EventNote[] = [];
  for (const difference of d.effects) {
    const f = difference[side];
    if (!f) continue;
    const row = item.effect_rows[f.lineage]?.[0];
    const conditional =
      f.semantics?.trigger !== "ALWAYS" ||
      f.reasons.length ||
      (row &&
        [row.condition, row.chance].some(
          (v) => v && !["None", "Not specified", "—", "100%"].includes(v),
        ));
    if (!conditional) continue;
    const context = [
      row?.trigger,
      row?.target,
      row?.chance,
      row?.duration,
      row?.condition,
    ]
      .filter(
        (v): v is string =>
          !!v &&
          !["—", "None", "Not specified", "While source is active"].includes(v),
      )
      .map((v) => displayLabel(v));
    notes.push({
      text: row
        ? [
            displayLabel(row.effect),
            row.value === "—" || row.status_help ? "" : displayLabel(row.value),
          ]
            .filter(Boolean)
            .join(" ")
        : displayLabel(f.label),
      context: context.join(" · "),
      evidence: f.reasons.some((r) => r !== "SCENARIO_TRIGGER")
        ? "cmpConditional"
        : undefined,
    });
  }
  // Active bonus evidence is delivered separately from executable actions.
  for (const difference of d.bonuses) {
    const f = difference[side];
    if (f)
      for (const doc of recordedBonusEffects(f))
        notes.push({
          text: doc.text,
          context: f.label,
          evidence: doc.unregistered ? "cmpRecordedOnly" : "cmpSeeSource",
        });
  }
  for (const doc of item.documentary)
    if (doc.note)
      notes.push({
        text: doc.note,
        context: doc.heading,
        evidence: "cmpRecordedOnly",
      });
  return notes;
}
export function CombatNotes({
  d,
  a,
  b,
  full = false,
  onMore,
}: {
  d: Differences;
  a: ComparisonItem;
  b: ComparisonItem;
  full?: boolean;
  onMore?: () => void;
}) {
  const names = pairNames(a, b);
  return (
    <aside className="cmp-board cmp-combat">
      <h3>{t("cmpCombat")}</h3>
      {(["a", "b"] as const).map((side) => {
        const notes = eventNotes(d, side, side === "a" ? a : b);
        const body = (subset: EventNote[]) => (
          <ul>
            {subset.map((note, i) => (
              <li key={i}>
                <span aria-hidden="true">◇</span>
                <div>
                  {note.evidence && (
                    <b className="cmp-recorded">{t(note.evidence)} · </b>
                  )}
                  {note.text}
                  {note.context && <small>{note.context}</small>}
                  {note.bonus && <small>{note.bonus}</small>}
                  {!!note.gaps?.length && (
                    <small>
                      {t("ceMissing")} · {note.gaps.join(", ")}
                    </small>
                  )}
                  {(!!note.source?.length || !!note.parameters?.length) && (
                    <details>
                      <summary>{t("ceSource")}</summary>
                      {note.parameters?.map((p) => (
                        <small key={p}>{p}</small>
                      ))}
                      {note.source?.map((s) => (
                        <p key={s} lang="en" style={{ whiteSpace: "pre-line" }}>
                          {s}
                        </p>
                      ))}
                      {!!note.references?.length && (
                        <small>{note.references.join(" · ")}</small>
                      )}
                      {note.records && (
                        <details>
                          <summary>{t("ceRecords")}</summary>
                          <pre
                            style={{
                              whiteSpace: "pre-wrap",
                              overflowWrap: "anywhere",
                            }}
                          >
                            {JSON.stringify(note.records, null, 2)}
                          </pre>
                        </details>
                      )}
                    </details>
                  )}
                </div>
              </li>
            ))}
          </ul>
        );
        // Reserve a preview line for documentary evidence even on action-heavy kits.
        const actions = notes.filter(
          (note) => note.evidence !== "cmpSeeSource",
        );
        const sample = (actions.length ? actions : notes).slice(0, 2);
        const evidence = notes.find((n) => n.evidence === "cmpRecordedOnly");
        if (evidence && !sample.includes(evidence)) sample[1] = evidence;
        return (
          <section key={side}>
            <h4>{names[side]}</h4>
            {notes.length ? (
              full ? (
                <ComparisonPagination
                  reset={names[side]}
                  items={notes}
                  size={6}
                  label={names[side]}
                >
                  {body}
                </ComparisonPagination>
              ) : (
                body(sample)
              )
            ) : (
              <p>{t("cmpNoCombat")}</p>
            )}
            {!full && notes.length > sample.length && (
              <small>
                {tf("cmpMoreNotes", { n: notes.length - sample.length })}
              </small>
            )}
          </section>
        );
      })}
      {onMore && <button onClick={onMore}>{t("cmpAllCombat")} ›</button>}
    </aside>
  );
}

export function ComparisonOverview({
  player,
  recordedGrants,
  d,
  a,
  b,
  labels,
  directions,
  scenario,
  onEffects,
  detail,
}: {
  player?: PlayerViews;
  recordedGrants?: [RecordedGrant[], RecordedGrant[]];
  d: Differences;
  a: ComparisonItem;
  b: ComparisonItem;
  labels: Record<string, string>;
  directions?: StatDirections;
  scenario: (r: NumericDifference) => string;
  onEffects: () => void;
  detail: (row: NumericDifference) => ReactNode;
}) {
  const [scope, setScope] = useState<Scope>("self"),
    [only, setOnly] = useState(false),
    [expanded, setExpanded] = useState<NumericDifference>();
  const [compact, setCompact] = useState(() => window.innerHeight < 730);
  useEffect(() => {
    const change = () => setCompact(window.innerHeight < 730);
    window.addEventListener("resize", change);
    return () => window.removeEventListener("resize", change);
  }, []);
  const names = pairNames(a, b);
  const rows = (d.profiles?.length ? d.profiles : d.numeric).filter(
    (r) => audience(r) === scope && (!only || r.change !== "UNCHANGED"),
  );
  return (
    <>
      <div className="cmp-boards">
        {player ? (
          <PlayerComparison
            views={player}
            a={a}
            b={b}
            d={d}
            labels={labels}
            grants={recordedGrants}
            pageSize={compact ? 5 : 8}
          />
        ) : (
          <section className="cmp-board cmp-passives">
            <div className="cmp-stat-heading">
              <h3>{t("cmpPassive")}</h3>
              <label>
                <input
                  type="checkbox"
                  checked={only}
                  onChange={(e) => setOnly(e.target.checked)}
                />
                {t("cmpOnly")}
              </label>
            </div>
            <div className="cmp-scope">
              {(Object.keys(scopes) as Scope[]).map((s) => (
                <button
                  key={s}
                  aria-pressed={s === scope}
                  onClick={() => {
                    setScope(s);
                    setExpanded(undefined);
                  }}
                >
                  {t(
                    s === "self" && a.domain === "NINJA"
                      ? "cmpSelf"
                      : scopes[s],
                  )}
                </button>
              ))}
            </div>
            {rows.length ? (
              <ComparisonPagination
                items={rows}
                reset={scope + only}
                size={compact ? 5 : 8}
                label={t("cmpStats")}
              >
                {(page) => (
                  <table className="cmp-quick-table">
                    <thead>
                      <tr>
                        <th>{t("cmpStat")}</th>
                        <th>{names.a}</th>
                        <th>{names.b}</th>
                        <th>{t("cmpDifference")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {page.map((r, i) => {
                        const reading = readDifference(r, directions),
                          winner = reading.winner,
                          name = displayLabel(
                            labels[r.key.stat_id] ??
                              r.key.stat_id
                                .replace(/^stat:/, "")
                                .replaceAll("_", " "),
                          );
                        const amount =
                          r.delta === null
                            ? ""
                            : quantity(
                                Math.abs(r.delta),
                                r.key.operation,
                                true,
                              );
                        const symbol = {
                          advantage: "↑",
                          equal: "=",
                          quantity: "↔",
                          context: "◇",
                          unknown: "?",
                        }[reading.kind];
                        const text = winner
                          ? names[winner] +
                            " · " +
                            (r.delta !== null &&
                            (winner === "a" ? r.delta > 0 : r.delta < 0)
                              ? "−" + amount.replace(/^\+/, "")
                              : amount)
                          : reading.kind === "equal"
                            ? t("cmpTie")
                            : t(reading.reason ?? "cmpAmountOnly");
                        return (
                          <Fragment key={i}>
                            <tr>
                              <th scope="row">
                                {name}
                                {(scope !== "self" ||
                                  reading.kind === "context" ||
                                  reading.reason === "cmpScopedAmount") && (
                                  <small>{scenario(r)}</small>
                                )}
                              </th>
                              {(["a", "b"] as const).map((s) => (
                                <td key={s}>
                                  <span
                                    className={
                                      winner
                                        ? winner === s
                                          ? "cmp-win"
                                          : "cmp-loss"
                                        : ""
                                    }
                                  >
                                    {winner && (winner === s ? "↑ " : "↓ ")}
                                  </span>
                                  {quantity(r[s].value, r.key.operation)}
                                  {r[s].value !== null &&
                                    r[s].state === "UNKNOWN" && (
                                      <small>{t("cmpPartialValue")}</small>
                                    )}
                                  {r[s].state === "APPLIED" &&
                                    r.projection?.audience === "SELF_ONLY" &&
                                    r.projection[
                                      s === "a" ? "self_a" : "self_b"
                                    ]?.current_eligible === false && (
                                      <small>{t("cmpIneligibleHere")}</small>
                                    )}
                                  {r[s].state === "ABSENT" && (
                                    <small className="cmp-sr">
                                      {t("cmpNoneContributed")}
                                    </small>
                                  )}
                                  {(r[s].state === "UNKNOWN" ||
                                    r[s].state === "UNAVAILABLE") && (
                                    <small>
                                      {t(
                                        r[s].state === "UNKNOWN"
                                          ? "cmpUnknown"
                                          : "cmpUnavailable",
                                      )}
                                    </small>
                                  )}
                                </td>
                              ))}
                              <td>
                                <button
                                  className="cmp-read"
                                  aria-label={
                                    name +
                                    " · " +
                                    text +
                                    " · " +
                                    t("cmpBreakdown")
                                  }
                                  aria-expanded={expanded === r}
                                  onClick={() =>
                                    setExpanded(expanded === r ? undefined : r)
                                  }
                                >
                                  <span className={"cmp-" + reading.kind}>
                                    {symbol}
                                  </span>{" "}
                                  {text}
                                  {!winner &&
                                    r.delta !== null &&
                                    reading.kind !== "equal" &&
                                    reading.kind !== "unknown" && (
                                      <small>
                                        {tf("cmpSigned", {
                                          name: names.b,
                                          value: quantity(
                                            r.delta,
                                            r.key.operation,
                                            true,
                                          ),
                                        })}
                                      </small>
                                    )}
                                </button>
                              </td>
                            </tr>
                          </Fragment>
                        );
                      })}
                    </tbody>
                  </table>
                )}
              </ComparisonPagination>
            ) : (
              <p className="cmp-empty-rows">{t("cmpNoRows")}</p>
            )}
            {expanded && (
              <Modal
                title={t("cmpBreakdown")}
                role="dialog"
                onCancel={() => setExpanded(undefined)}
              >
                <div className="cmp-context-body">
                  <button onClick={() => setExpanded(undefined)}>
                    {t("cmpClosePanel")}
                  </button>
                  {detail(expanded)}
                </div>
              </Modal>
            )}
          </section>
        )}
        <CombatNotes d={d} a={a} b={b} onMore={onEffects} />
      </div>
      <p className="cmp-legend">
        <span className="cmp-win">↑ {t("cmpAdvantage")}</span>
        <span className="cmp-loss">↓ {t("cmpDisadvantage")}</span>
        <span>= {t("cmpTie")}</span>
        <span>↔ {t("cmpAmountOnly")}</span>
        <span>◇ {t("cmpContext")}</span>
        <span>? {t("cmpUnknown")}</span>
        <span>{t("cmpPpLegend")}</span>
      </p>
    </>
  );
}
