import { useState } from "react";
import type { Bonus, Detail, Piece } from "../api";
import { CompareButton } from "../ComparisonActions";
import { t, useLocale } from "../i18n";
import { displayLabel } from "../i18n/presentation";
import { BonusText, ItemDetailsPopover } from "../ItemDetailsPopover";
import { Media, Modal } from "../Media";
import { StatusText } from "../StatusHelp";
import {
  projectStatusMentions,
  recognizeStatuses,
  useStatusHelpVersion,
} from "../status-help/recognition";
import {
  metrics,
  narrative,
  otherRows,
  ruleSignature,
  type Metric,
} from "./bonuses";
import "./reader.css";

export const stageName = (s: string) => (s === "BASE" ? "Base" : s);
export function bonusName(name: string) {
  if (name === "8-piece full-set bonus") return t("setEight");
  return displayLabel(name.split(" · ")[0]);
}
function Rack({
  detail,
  equipment,
  stage,
}: {
  detail: Detail;
  equipment: boolean;
  stage?: string;
}) {
  const { pieces, bonuses } = detail.player;
  return (
    <div className="set-rack" data-popover-anchor>
      {[...new Set(pieces.map((p) => p.group))].map((group) => (
        <div key={group} className="set-slot">
          <div>
            {pieces
              .filter((p) => p.group === group)
              .map((p) => (
                <ItemDetailsPopover
                  key={p.id}
                  piece={p}
                  stage={stage}
                  bonuses={
                    equipment
                      ? bonuses
                      : bonuses.filter((b) => b.piece_ids.includes(p.id))
                  }
                  actions={
                    equipment && stage ? (
                      <CompareButton
                        recipe={{
                          type: "EQUIPMENT_PIECE",
                          selection: {
                            set_id: detail.id,
                            piece_id: p.id,
                            stage,
                          },
                        }}
                        name={detail.name + " · " + p.name}
                        origin="LIBRARY"
                      />
                    ) : undefined
                  }
                >
                  <Media
                    name={p.name}
                    className="piece-image"
                    id={
                      detail.assets.find(
                        (a) => a.entity_id === p.id && a.role === "ITEM_IMAGE",
                      )?.asset_id
                    }
                  />
                </ItemDetailsPopover>
              ))}
          </div>
          <span>{displayLabel(group)}</span>
        </div>
      ))}
    </div>
  );
}
function PieceStats({
  detail,
  stage,
  close,
}: {
  detail: Detail;
  stage?: string;
  close: () => void;
}) {
  const versions = detail.player.variants.length
    ? detail.player.variants
    : [{ stage: stage ?? "", pieces: detail.player.pieces }];
  const pieces = new Map<string, Piece>();
  for (const v of versions) for (const p of v.pieces) pieces.set(p.id, p);
  return (
    <Modal title={t("setStats") + " · " + detail.name} onClose={close}>
      <div className="set-stats-scroll">
        <table>
          <thead>
            <tr>
              <th>{t("setPiece")}</th>
              {versions.map((v) => (
                <th
                  key={v.stage}
                  className={v.stage === stage ? "set-active-stage" : ""}
                >
                  {stageName(v.stage) || t("stageNotRecorded")}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {Array.from(pieces, ([id, p]) => (
              <tr key={id}>
                <th scope="row">{p.name}</th>
                {versions.map((v) => (
                  <td
                    key={v.stage}
                    className={v.stage === stage ? "set-active-stage" : ""}
                  >
                    {v.pieces
                      .find((item) => item.id === id)
                      ?.stats.map((stat) => (
                        <div key={stat.label}>
                          {displayLabel(stat.label)} <b>{stat.value}</b>
                        </div>
                      )) ?? "—"}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </Modal>
  );
}
function Changes({
  value,
  previous,
  percent,
  compare,
}: {
  value?: number;
  previous?: number;
  percent: boolean;
  compare: boolean;
}) {
  const lang = useLocale();
  const format = (n: number) =>
    new Intl.NumberFormat(lang, {
      signDisplay: "exceptZero",
      maximumFractionDigits: 6,
    }).format(n) + (percent ? "%" : "");
  if (!compare || value === previous)
    return <b>{value === undefined ? "—" : format(value)}</b>;
  return (
    <>
      <span className="set-before">
        {previous === undefined ? t("setNew") : format(previous)} →{" "}
      </span>
      <b className={(value ?? 0) >= (previous ?? 0) ? "set-up" : "set-down"}>
        {value === undefined ? t("setRemoved") : format(value)}
      </b>
    </>
  );
}
function MetricList({
  current,
  baseline,
  compare,
  only,
  total,
}: {
  current: Bonus[];
  baseline: Bonus[];
  compare: boolean;
  only: boolean;
  total: boolean;
}) {
  const now = metrics(current),
    before = metrics(baseline);
  const keys = [...new Set([...now.keys(), ...(compare ? before.keys() : [])])];
  if (total)
    keys.sort((a, b) => {
      const rank = (key: string) =>
        (now.get(key) ?? before.get(key))?.statId === "stat:attack" ? 0 : 1;
      return rank(a) - rank(b);
    });
  const visible = keys.filter(
    (k) => !only || now.get(k)?.value !== before.get(k)?.value,
  );
  if (!visible.length)
    return total ? (
      <p className="muted">{t(only ? "setUnchanged" : "setNoTotals")}</p>
    ) : null;
  return (
    <div className={total ? "set-totals" : "set-metrics"}>
      {visible.map((k) => {
        const n = now.get(k),
          b = before.get(k),
          m = (n ?? b) as Metric;
        const amount = (
          <Changes
            value={n?.value}
            previous={b?.value}
            percent={m.percent}
            compare={compare}
          />
        );
        const label =
          displayLabel(m.label) +
          (m.cap === "Can Exceed Cap" ? " (" + displayLabel(m.cap) + ")" : "");
        if (!total)
          return (
            <span key={k}>
              {label} {amount}
            </span>
          );
        return (
          <details key={k}>
            <summary>
              <span>{label}</span> <span>{amount}</span>
            </summary>
            {[
              ...new Set([
                ...(n?.parts.keys() ?? []),
                ...(b?.parts.keys() ?? []),
              ]),
            ].map((h) => (
              <div className="set-contributor" key={h}>
                {bonusName(h)}{" "}
                <span>
                  <Changes
                    value={n?.parts.get(h)}
                    previous={b?.parts.get(h)}
                    percent={m.percent}
                    compare={compare}
                  />
                </span>
              </div>
            ))}
          </details>
        );
      })}
    </div>
  );
}
function Passage({ bonus, text }: { bonus: Bonus; text: string }) {
  useStatusHelpVersion();
  const source = bonus.display_text ?? bonus.source_text ?? "";
  const projected = projectStatusMentions(
    text,
    source,
    recognizeStatuses(source),
  );
  return (
    <p className="set-passage">
      <StatusText
        text={text}
        sourceMentions={projected.length ? projected : recognizeStatuses(text)}
      />
    </p>
  );
}
function Rules({ bonus }: { bonus: Bonus }) {
  return (
    <ul>
      {otherRows(bonus).map((r) => (
        <li key={r.id}>
          <StatusText
            text={r.effect}
            reference={r.status_help ?? undefined}
            effectRowId={r.id}
          />{" "}
          ·{" "}
          {[r.value, r.target, r.trigger, r.chance, r.duration, r.condition]
            .filter((v) => v && !["—", "None", "Not specified"].includes(v))
            .map((v) => displayLabel(v))
            .join(" · ")}
        </li>
      ))}
    </ul>
  );
}
export function BonusReading({
  current,
  base,
  total,
  compare,
  only,
  showSource = true,
}: {
  current?: Bonus;
  base?: Bonus;
  total: boolean;
  compare: boolean;
  only: boolean;
  showSource?: boolean;
}) {
  const es = useLocale() === "es";
  const bonus = (current ?? base)!;
  const text = narrative(current, es),
    previous = narrative(base, es);
  const changedText = compare && text !== previous;
  const changedRules =
    compare && ruleSignature(current) !== ruleSignature(base);
  const showText =
    (!only || changedText) && Boolean(text || (compare && previous));
  const showRules =
    (only && changedRules && !changedText) ||
    (!text && otherRows(current).length > 0 && (!only || changedRules));
  const n = metrics(current ? [current] : []),
    b = metrics(base ? [base] : []);
  const changedStats = [...new Set([...n.keys(), ...b.keys()])].some(
    (k) => n.get(k)?.value !== b.get(k)?.value,
  );
  if (
    (total && !showText && !showRules) ||
    (only && !changedStats && !showText && !showRules)
  )
    return null;
  return (
    <article className="bonus-card set-bonus">
      <h3>{bonusName(bonus.heading)}</h3>
      <div>
        {!total && (
          <MetricList
            current={current ? [current] : []}
            baseline={base ? [base] : []}
            compare={compare}
            only={only}
            total={false}
          />
        )}
        {showText && (
          <>
            {changedText && previous && base && (
              <div className="set-before">
                <small>Base</small>
                <Passage bonus={base} text={previous} />
              </div>
            )}
            {text && current ? (
              <Passage bonus={current} text={text} />
            ) : (
              <span>{t("setRemoved")}</span>
            )}
          </>
        )}
        {showRules && (
          <>
            {changedRules && only && base && (
              <div className="set-before">
                <small>Base</small>
                <Rules bonus={base} />
              </div>
            )}
            {current && <Rules bonus={current} />}
          </>
        )}
        {showSource && !total && current && (
          <details className="set-source">
            <summary>{t("setSource")}</summary>
            <BonusText bonus={current} />
          </details>
        )}
      </div>
    </article>
  );
}

export function SetReader({
  detail,
  stage,
  equipment,
  total,
  setTotal,
  changes,
}: {
  detail: Detail;
  stage?: string;
  equipment: boolean;
  total: boolean;
  setTotal: (v: boolean) => void;
  changes: boolean;
}) {
  const [stats, setStats] = useState(false);
  const base = detail.player.variants.find((v) => v.stage === "BASE");
  const compare = Boolean(base && stage && stage !== "BASE"),
    only = compare && changes;
  const bonuses = detail.player.bonuses,
    baseline = compare && base ? base.bonuses : [];
  const headings = [
    ...new Set([...bonuses, ...baseline].map((b) => b.heading)),
  ];
  const es = useLocale() === "es";
  const changed = (h: string) => {
    const n = bonuses.find((b) => b.heading === h),
      b = baseline.find((b) => b.heading === h);
    if (
      !n ||
      !b ||
      narrative(n, es) !== narrative(b, es) ||
      ruleSignature(n) !== ruleSignature(b)
    )
      return true;
    const x = metrics([n]),
      y = metrics([b]);
    return [...new Set([...x.keys(), ...y.keys()])].some(
      (k) => x.get(k)?.value !== y.get(k)?.value,
    );
  };
  const visible = headings.filter((h) => !only || changed(h));
  const other = visible.filter((h) => {
    const n = bonuses.find((b) => b.heading === h),
      b = baseline.find((b) => b.heading === h);
    return only
      ? narrative(n, es) !== narrative(b, es) ||
          ruleSignature(n) !== ruleSignature(b)
      : Boolean(
          narrative(n, es) ||
          otherRows(n).length ||
          (compare && narrative(b, es)),
        );
  });
  return (
    <div className="set-reader">
      <Rack detail={detail} equipment={equipment} stage={stage} />
      <div className="set-tools">
        <div className="set-switch">
          <button aria-pressed={!total} onClick={() => setTotal(false)}>
            {t("setByBonus")}
          </button>
          <button aria-pressed={total} onClick={() => setTotal(true)}>
            {t("setTotal")}
          </button>
        </div>
        <button className="set-piece-stats" onClick={() => setStats(true)}>
          {t("setStats")}
        </button>
      </div>
      {total && (
        <>
          <p className="set-caption">{t("setSummary")}</p>
          <MetricList
            current={bonuses}
            baseline={baseline}
            compare={compare}
            only={only}
            total
          />
          {other.length > 0 && <h3>{t("setOther")}</h3>}
        </>
      )}
      {(total ? other : visible).map((h) => (
        <BonusReading
          key={h}
          current={bonuses.find((b) => b.heading === h)}
          base={baseline.find((b) => b.heading === h)}
          total={total}
          compare={compare}
          only={only}
        />
      ))}
      {!total && only && !visible.length && (
        <p className="muted">{t("setUnchanged")}</p>
      )}
      {Boolean(detail.player.editorial_notes?.length) && (
        <section className="editorial-notes" aria-label={t("editorialNotes")}>
          <details>
            <summary>{t("editorialNotes")}</summary>
            {detail.player.editorial_notes?.map((n, i) => (
              <p key={i}>
                {n.note}{" "}
                <small>
                  {n.source} · {n.validation}
                </small>
              </p>
            ))}
          </details>
        </section>
      )}
      {stats && (
        <PieceStats
          detail={detail}
          stage={stage}
          close={() => setStats(false)}
        />
      )}
    </div>
  );
}
