import { useMemo, useState } from "react";
import { openingOrder, savedFormationApi, type ManualFormation } from "./api";
import { t, useLocale } from "./i18n";
import { useEvaluation } from "./useEvaluation";
import { Pager, usePaging } from "./Pager";
import { Modal } from "./SavedDialogs";

export function OpeningPanel({ formation }: { formation: ManualFormation }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button
        type="button"
        aria-haspopup="dialog"
        onClick={() => setOpen(true)}
      >
        {t("pvpOpening")}
      </button>
      {open && (
        <Modal
          title={t("pvpOpening")}
          role="dialog"
          onCancel={() => setOpen(false)}
        >
          <OpeningResult formation={formation} />
          <div className="modal-actions">
            <button onClick={() => setOpen(false)}>{t("close")}</button>
          </div>
        </Modal>
      )}
    </>
  );
}
function OpeningResult({ formation }: { formation: ManualFormation }) {
  const locale = useLocale();
  const number = new Intl.NumberFormat(locale, { maximumFractionDigits: 4 });
  const [id, setId] = useState<number>();
  const list = useEvaluation(true, () => savedFormationApi.list());
  const rival = useEvaluation(id, savedFormationApi.load);
  const input = useMemo(
    () =>
      id !== undefined && (rival.pending || !rival.result || rival.error)
        ? undefined
        : { formation, opponent: id === undefined ? undefined : rival.result },
    [formation, id, rival.result, rival.pending, rival.error],
  );
  const order = useEvaluation(input, openingOrder);
  const rows = !order.pending && input ? order.result : undefined;
  const paging = usePaging(rows ?? [], 4, id);
  return (
    <div className="opening-result">
      <label>
        {t("pvpRival")}{" "}
        <select
          value={id ?? ""}
          onChange={(e) =>
            setId(e.target.value ? Number(e.target.value) : undefined)
          }
        >
          <option value="">{t("pvpSolo")}</option>
          {list.result?.map((f) => (
            <option key={f.id} value={f.id} disabled={!f.can_apply}>
              {f.name}
            </option>
          ))}
        </select>
      </label>
      {[list, rival, order].map(
        (r, i) =>
          r.error && (
            <p key={i} role="alert">
              {r.error} <button onClick={r.retry}>{t("retry")}</button>
            </p>
          ),
      )}
      {(rival.pending || order.pending) && (
        <p role="status">{t("pvpLoading")}</p>
      )}
      {rows?.some((row) => row.speed === null) && <p>{t("pvpPartial")}</p>}
      {paging.slice.map((row) => (
        <article className="pvp-row" key={String(row.rival) + row.member_id}>
          <div>
            <strong>{row.name}</strong>{" "}
            <small>{t(row.rival ? "pvpEnemy" : "pvpMine")}</small>
          </div>
          <div>
            {row.speed === null ? (
              t(row.pvp_speed === null ? "pvpMissing" : "pvpUnknown")
            ) : (
              <>
                <strong>{number.format(row.speed)}</strong>
                {rows?.some(
                  (other) => other !== row && other.speed === row.speed,
                ) && <small> · {t("pvpTie")}</small>}
              </>
            )}
          </div>
          <details>
            <summary>{t("pvpDetails")}</summary>
            <div>
              PvP ·{" "}
              {row.pvp_speed === null
                ? t("pvpMissing")
                : number.format(row.pvp_speed)}
            </div>
            {row.bonuses.map((b, i) => (
              <div key={i}>
                {b.source} ({t(b.rival ? "pvpEnemy" : "pvpMine")}) ·{" "}
                {b.points === null
                  ? t("pvpUnknown")
                  : (b.points >= 0 ? "+" : "") + number.format(b.points) + " %"}
              </div>
            ))}
          </details>
        </article>
      ))}
      <Pager {...paging} onPage={paging.setPage} label={t("pvpOpening")} />
    </div>
  );
}
