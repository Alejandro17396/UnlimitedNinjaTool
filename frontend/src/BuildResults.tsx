import { useMemo, type ReactNode } from "react";
import type { BuildCommon, BuildContribution } from "./api";
import { DataTable, type Column } from "./DataTable";
import { t, tf } from "./i18n";
import { effectColumns } from "./PlayerDetail";
import { Tabs } from "./Tabs";

export const contributionColumns: Column<BuildContribution>[] = [
  { id: "stat", label: t("ebColStat"), value: (r) => r.stat, visible: true },
  {
    id: "value",
    label: t("ebColContribution"),
    value: (r) => r.value,
    visible: true,
  },
  {
    id: "operation",
    label: t("operation"),
    value: (r) => r.operation,
    visible: true,
  },
  { id: "source", label: t("source"), value: (r) => r.source, visible: true },
  { id: "cap", label: t("cap"), value: (r) => r.cap, visible: false },
  {
    id: "stacking",
    label: t("stacking"),
    value: (r) => r.stacking,
    visible: false,
  },
];

/** The contributions Rust aggregated into one summary row, taken from the existing ledger. */
export function Breakdown({
  row,
  result,
}: {
  row: BuildContribution;
  result: Pick<BuildCommon, "raw" | "ledger">;
}) {
  const indices = result.raw.summary?.[Number(row.id)]?.ledger_indices;
  const parts = (indices ?? []).flatMap((i) => result.ledger[i] ?? []);
  if (!parts.length) return <p className="muted">{t("ebBreakdownMissing")}</p>;
  return (
    <div className="breakdown">
      <h4>{t("ebBreakdown")}</h4>
      <ul>
        {parts.map((c) => (
          <li key={c.id}>
            <span>{c.source}</span>
            <b>{c.value}</b>
          </li>
        ))}
      </ul>
    </div>
  );
}

/**
 * The five result views shared by the manual builders. Only the Active Bonuses tab differs
 * between builders, so the caller supplies its content and badge; everything else is Rust output.
 */
export function BuildResultTabs({
  result,
  bonuses,
}: {
  result: BuildCommon;
  bonuses: { count: number; content: ReactNode };
}) {
  const technical = useMemo(
    () => JSON.stringify(result.raw, null, 2),
    [result.raw],
  );
  return (
    <Tabs
      label={t("ebViews")}
      tabs={[
        {
          id: "bonuses",
          label: t("ebTabBonuses"),
          badge: bonuses.count,
          content: bonuses.content,
        },
        {
          id: "summary",
          label: t("ebTabSummary"),
          badge: result.summary.length,
          content: (
            <>
              <p className="muted">{t("ebSummaryHint")}</p>
              <DataTable
                rows={result.summary}
                columns={contributionColumns}
                rowId={(r) => r.id}
                expand={(row) => <Breakdown row={row} result={result} />}
              />
            </>
          ),
        },
        {
          id: "conditional",
          label: t("ebTabConditional"),
          badge: result.conditional_effects.length,
          content: (
            <>
              <p className="muted">{t("ebConditionalHint")}</p>
              {!result.conditional_effects.length && (
                <p>{t("ebNoneGranted")}</p>
              )}
              {result.conditional_effects.map((e) => (
                <article className="bonus-card" key={e.id}>
                  <h3>{e.source}</h3>
                  <p>
                    {tf("ebSupportTiming", {
                      support: e.support,
                      timing: e.timing,
                    })}
                  </p>
                  <DataTable
                    rows={e.rows}
                    columns={effectColumns.map((c) => ({
                      ...c,
                      visible:
                        c.visible || c.id === "chance" || c.id === "duration",
                    }))}
                    rowId={(r) => r.id}
                  />
                  <details>
                    <summary>{t("ebWhyNot")}</summary>
                    <code>{e.reason}</code>
                  </details>
                </article>
              ))}
            </>
          ),
        },
        {
          id: "ledger",
          label: t("ebTabLedger"),
          badge: result.ledger.length,
          content: (
            <DataTable
              rows={result.ledger}
              columns={contributionColumns}
              rowId={(r) => r.id}
            />
          ),
        },
        {
          id: "technical",
          label: t("ebTabTechnical"),
          content: (
            <>
              <h3>{t("ebTechnicalTitle")}</h3>
              <pre>{technical}</pre>
            </>
          ),
        },
      ]}
    />
  );
}
