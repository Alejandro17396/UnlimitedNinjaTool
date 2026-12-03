import { useState } from "react";
import type { PvpStats } from "./api";
import { Modal } from "./SavedDialogs";
import { t, useLocale, type MessageKey } from "./i18n";
import "./pvp.css";

const fields: [Exclude<keyof PvpStats, "needs_review">, MessageKey][] = [
  ["speed", "pvpSpeed"],
  ["hp", "pvpHp"],
  ["physical_attack", "pvpPatk"],
  ["strategy_attack", "pvpSatk"],
  ["physical_defense", "pvpPdef"],
  ["strategy_defense", "pvpSdef"],
  ["initial_fury", "pvpFury"],
  ["damage_rate_bps", "pvpDr"],
  ["avoid_injury_bps", "pvpAir"],
  ["aid_rate_bps", "pvpAid"],
  ["crit_rate_bps", "pvpCrit"],
  ["counter_rate_bps", "pvpCounter"],
  ["punch_rate_bps", "pvpPunch"],
  ["control_resistance_bps", "pvpCcRes"],
];

export function reviewPvp(pvp: PvpStats | undefined) {
  return pvp && { ...pvp, needs_review: true };
}
export function samePvp(a?: PvpStats, b?: PvpStats) {
  return (
    Boolean(a?.needs_review) === Boolean(b?.needs_review) &&
    fields.every(([key]) => a?.[key] === b?.[key])
  );
}

function PercentReading({
  reading,
  onChange,
}: {
  reading?: number;
  onChange: (reading?: number) => void;
}) {
  const locale = useLocale();
  const [draft, setDraft] = useState<string>();
  const formatted =
    reading === undefined
      ? ""
      : (reading / 100).toLocaleString(locale, { useGrouping: false });
  return (
    <input
      type="text"
      inputMode="decimal"
      value={draft ?? formatted}
      onBlur={() => setDraft(undefined)}
      onChange={(event) => {
        const text = event.currentTarget.value;
        if (!/^\d*(?:[.,]\d{0,2})?$/.test(text)) return;
        const [whole, fraction = ""] = text.split(/[.,]/);
        const points = Number(whole + fraction.padEnd(2, "0"));
        if (!Number.isSafeInteger(points)) return;
        setDraft(text);
        onChange(/\d/.test(text) ? points : undefined);
      }}
    />
  );
}

export function PvpEditor({
  value,
  onChange,
  memberName,
  inline,
}: {
  value?: PvpStats;
  onChange: (next?: PvpStats) => void;
  memberName?: string;
  inline?: boolean;
}) {
  const [open, setOpen] = useState(false);
  const content = (
    <>
      <p className="muted">{t("pvpHint")}</p>
      <div className="pvp-fields">
        {fields.map(([key, label]) => {
          const reading = value?.[key];
          const update = (result?: number) => {
            const next = { ...value };
            if (result === undefined) delete next[key];
            else next[key] = result;
            onChange(
              fields.some(([k]) => next[k] !== undefined) ? next : undefined,
            );
          };
          return (
            <label key={key}>
              {t(label)}
              {key.endsWith("_bps") ? (
                <PercentReading reading={reading} onChange={update} />
              ) : (
                <input
                  type="number"
                  min="0"
                  max={Number.MAX_SAFE_INTEGER}
                  step={1}
                  value={reading ?? ""}
                  onChange={(e) => {
                    const input = e.currentTarget;
                    if (!input.validity.valid) return;
                    update(
                      input.value === "" ? undefined : input.valueAsNumber,
                    );
                  }}
                />
              )}
            </label>
          );
        })}
      </div>
      {value?.needs_review && (
        <p className="pvp-review-note">
          {t("pvpReview")}{" "}
          <button onClick={() => onChange({ ...value, needs_review: false })}>
            {t("pvpConfirm")}
          </button>
        </p>
      )}
    </>
  );
  if (inline) return content;
  if (memberName === undefined)
    return (
      <details className="pvp-panel">
        <summary>{t("pvpCard")}</summary>
        {content}
      </details>
    );
  const title = `${t("pvpCard")} · ${memberName}`;
  return (
    <>
      <button
        type="button"
        aria-haspopup="dialog"
        onClick={() => setOpen(true)}
      >
        {title}
      </button>
      {value?.needs_review && !open && (
        <small className="pvp-review-note">{t("pvpReview")}</small>
      )}
      {open && (
        <Modal role="dialog" title={title} onCancel={() => setOpen(false)}>
          {content}
          <div className="modal-actions">
            <button onClick={() => setOpen(false)}>{t("close")}</button>
          </div>
        </Modal>
      )}
    </>
  );
}
