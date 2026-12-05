import { Fragment, useState } from "react";
import { useLocale, t } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { category } from "./builderMetrics";
import { NinjaResults } from "./NinjaResults";
import type { NinjaBuildView, SummaryRow } from "./ninjaView";
import type { SummaryGroup } from "./api";

const filters = ["wbAll", "wbOff", "wbDef", "wbCC", "wbSpecial"] as const;
function subtotal(row: SummaryRow, groups: SummaryGroup[]) {
  if (!groups.length) return "—";
  if (groups.length === 1) return groups[0].value;
  const values = groups.map((g) => /^([+−-]?[\d.]+)(%?)$/.exec(g.value));
  if (
    row.stacking.toLowerCase() !== "additive" ||
    !values.every((v) => v && v[2] === values[0]?.[2])
  )
    return groups.map((g) => g.value).join(" / ");
  const sum = Number(
    values
      .reduce((acc, v) => acc + Number(v![1].replace("−", "-")), 0)
      .toFixed(5),
  );
  return (sum > 0 ? "+" : "") + sum + values[0]![2];
}
export function FormationStats({
  view,
  pending,
}: {
  view?: NinjaBuildView;
  pending: boolean;
}) {
  const es = useLocale() === "es";
  const [filter, setFilter] = useState<(typeof filters)[number]>("wbAll");
  const [allies, setAllies] = useState(false);
  const [detail, showDetail] = useState(false);
  const rowKey = (r: SummaryRow) =>
    [r.stat, r.operation, r.cap, r.stacking].join("|");
  const [expanded, expand] = useState<string>();
  const rows = [...(view?.summary ?? [])]
    .sort(
      (a, b) =>
        Number(b.stat === "CC Resistance") - Number(a.stat === "CC Resistance"),
    )
    .filter(
      (r) =>
        (filter === "wbAll" || category(r.stat) === filter) &&
        (!allies || r.groups?.some((g) => !g.own)),
    );
  return (
    <section className="fr-stats" aria-busy={pending}>
      <header>
        <span className="eyebrow">{view?.ninja.name}</span>
        <h2>{es ? "Estadísticas en la formación" : "Stats in formation"}</h2>
      </header>
      <div className="fr-filters">
        {filters.map((f) => (
          <button
            key={f}
            aria-pressed={filter === f}
            onClick={() => setFilter(f)}
          >
            {t(f)}
          </button>
        ))}
      </div>
      <label className="fr-allies">
        <input
          type="checkbox"
          checked={allies}
          onChange={(e) => setAllies(e.target.checked)}
        />
        {es ? "Con aporte aliado" : "With ally contributions"}
      </label>
      <div className="fr-table">
        <table>
          <thead>
            <tr>
              {[
                es ? "Estadística" : "Stat",
                es ? "Propio" : "Own",
                es ? "Aliados" : "Allies",
                "Total",
              ].map((x) => (
                <th key={x}>{x}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => {
              const key = r.id + "|" + rowKey(r),
                open = expanded === key,
                groups = r.groups ?? [];
              return (
                <Fragment key={r.id}>
                  <tr>
                    <th>
                      <button
                        aria-expanded={open}
                        onClick={() => expand(open ? undefined : key)}
                      >
                        {open ? "▾" : "▸"} {displayLabel(r.stat)}
                      </button>
                    </th>
                    <td>
                      {subtotal(
                        r,
                        groups.filter((g) => g.own),
                      )}
                    </td>
                    <td>
                      {subtotal(
                        r,
                        groups.filter((g) => !g.own),
                      )}
                    </td>
                    <td>
                      <strong>{r.value}</strong>
                    </td>
                  </tr>
                  {open && (
                    <tr>
                      <td colSpan={4}>
                        <div className="fr-sources">
                          {groups.map((g) => (
                            <details key={g.source_member_id + g.origin}>
                              <summary>
                                {g.source_member_name} ·{" "}
                                {displayLabel(g.origin)} <b>{g.value}</b>
                              </summary>
                              {g.ledger_indices.map((i) => {
                                const l = view?.ledger[i];
                                return (
                                  l && (
                                    <p key={i}>
                                      {displayLabel(l.source)}{" "}
                                      <strong>{l.value}</strong>
                                    </p>
                                  )
                                );
                              })}
                            </details>
                          ))}
                        </div>
                      </td>
                    </tr>
                  )}
                </Fragment>
              );
            })}
            {!rows.length && (
              <tr>
                <td colSpan={4}>
                  {pending
                    ? t("ebEvaluating")
                    : es
                      ? "Sin aportes para este filtro"
                      : "No contributions match"}
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
      {view && (
        <details
          className="fr-more"
          onToggle={(e) => showDetail(e.currentTarget.open)}
        >
          <summary>
            {es
              ? "Bonos, inmunidades y detalles"
              : "Bonuses, immunities and details"}
          </summary>
          {detail && <NinjaResults result={view} stale={pending} />}
        </details>
      )}
    </section>
  );
}
