import { useMemo, type ReactNode } from "react";
import type {
  ComposedConditional,
  ComposedContribution,
  ContributionOrigin,
  NinjaBuild,
} from "./api";
import { Breakdown, contributionColumns } from "./BuildResults";
import { DataTable, type Column } from "./DataTable";
import { t, tf } from "./i18n";
import { attributeText } from "./NinjaCard";
import { BonusText } from "./ItemDetailsPopover";
import { effectColumns } from "./PlayerDetail";
import { Tabs } from "./Tabs";

const originLabel = (origin: ContributionOrigin) =>
  t(
    origin === "NINJA"
      ? "nbOriginNinja"
      : origin === "EQUIPMENT"
        ? "nbOriginEquipment"
        : "nbOriginAccessory",
  );

/** Text of a build issue's scope. */
export const scopeLabel = (scope: ContributionOrigin) => originLabel(scope);

const ledgerColumns: Column<ComposedContribution>[] = [
  {
    id: "origin",
    label: t("nbColOrigin"),
    value: (r) => originLabel(r.origin),
    visible: true,
  },
  ...contributionColumns.map((c) => ({
    ...c,
    value: (r: ComposedContribution) => {
      const text = c.value(r);
      // A piece with an issue stays in the ledger and says so where it is read.
      return c.id === "source" && r.flagged
        ? `${text} · ${t("nbNeedsAttention")}`
        : text;
    },
  })),
  {
    id: "scope",
    label: t("nbColScope"),
    value: (r) => t(r.shared_scope ? "nbScopeShared" : "nbScopeThisNinja"),
    visible: false,
  },
];

function Section({
  title,
  status,
  children,
}: {
  title: string;
  status?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className="overview-section" aria-label={title}>
      <h3>
        {title} {status}
      </h3>
      {children}
    </section>
  );
}

function Overview({ result }: { result: NinjaBuild }) {
  const { ninja, equipment, accessories } = result;
  return (
    <>
      <p role="status" className="tag">
        {result.status === "VALID"
          ? t("nbStatusValid")
          : tf(result.issues.length === 1 ? "nbIssueOne" : "nbIssueMany", {
              count: result.issues.length,
            })}
      </p>
      <Section title={t("nbSectionNinja")}>
        <p>
          <strong>{ninja.name}</strong>{" "}
          <span className="muted">
            {[ninja.role.label, ninja.combat_type?.label, ninja.rating]
              .filter(Boolean)
              .join(" · ")}
          </span>
        </p>
        <p>
          {t("nbNature")}: <strong>{ninja.nature.label}</strong> ·{" "}
          {t("nbAwakening")}: <strong>{ninja.awakening.label}</strong>
        </p>
        <p className="muted">{t("nbAttributesHint")}</p>
        <div className="table-scroll">
          <table aria-label={t("nbAttributes")}>
            <thead>
              <tr>
                <th>{t("nbColAttribute")}</th>
                <th>{t("nbColRegistered")}</th>
                <th>{t("nbColGrowth")}</th>
                <th>{t("nbColStaticContributions")}</th>
              </tr>
            </thead>
            <tbody>
              {ninja.attributes.map((a) => (
                <tr key={a.code}>
                  <th scope="row">{a.label}</th>
                  <td className="numeric">{attributeText(a)}</td>
                  <td className="numeric">
                    {a.growth === null ? t("nbNotRecorded") : a.growth}
                  </td>
                  <td>
                    {a.contributions?.length ? (
                      <ul className="plain-list">
                        {a.contributions.map((c) => (
                          <li key={c.id}>
                            <b>{c.value}</b>{" "}
                            <span className="muted">
                              {c.operation} · {c.source}
                            </span>
                          </li>
                        ))}
                      </ul>
                    ) : (
                      <span className="muted">{t("nbNone")}</span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {!ninja.evaluated && (
          <p className="muted">{t("nbNinjaNotEvaluated")}</p>
        )}
      </Section>
      <Section
        title={t("Equipment")}
        status={
          <span className="tag">
            {tf("ebEquippedCount", { count: equipment.equipped })} ·{" "}
            {equipment.complete ? t("nbComplete") : t("nbPartial")}
          </span>
        }
      >
        {equipment.summary.map((line) => (
          <p key={line.text}>
            {line.text}{" "}
            {line.detail && <span className="muted">· {line.detail}</span>}
          </p>
        ))}
        {!equipment.evaluated ? (
          <p className="muted">{t("nbPartNotEvaluated")}</p>
        ) : equipment.active_bonuses.length === 0 ? (
          <p className="muted">{t("ebBonusEmpty")}</p>
        ) : (
          <ul className="status-list">
            {equipment.active_bonuses.map((b) => (
              <li
                className="bonus-status active"
                key={`${b.set_id}/${b.threshold}`}
              >
                <strong>
                  {tf("ebBonusTitle", {
                    set: b.set_name,
                    threshold: b.threshold,
                  })}
                </strong>
                <span className="tag">{b.text.stage}</span>
              </li>
            ))}
          </ul>
        )}
      </Section>
      <Section
        title={t("Accessories")}
        status={
          <span className="tag">
            {tf("abEquippedCount", { count: accessories.equipped })} ·{" "}
            {accessories.complete ? t("nbComplete") : t("nbPartial")}
          </span>
        }
      >
        {!accessories.evaluated ? (
          <p className="muted">{t("nbPartNotEvaluated")}</p>
        ) : (
          <ul className="status-list">
            {[...accessories.pairs, accessories.full_set].flatMap((s) =>
              s ? (
                <li
                  className={s.active ? "bonus-status active" : "bonus-status"}
                  key={s.family ?? "full"}
                >
                  <strong>
                    {s.family
                      ? tf("abPairGroup", { family: s.category ?? s.family })
                      : t("abFullSetTitle")}
                  </strong>
                  <span className="tag">
                    {s.active ? t("abStatusActive") : t("abStatusInactive")}
                  </span>
                  <span className="muted">
                    {s.active
                      ? tf("abStatusDetail", {
                          set: s.set_name ?? "",
                          stage: s.stage_label ?? "",
                        })
                      : s.reason}
                  </span>
                </li>
              ) : (
                []
              ),
            )}
          </ul>
        )}
      </Section>
      <Section
        title={t("nbSectionStatic")}
        status={<span className="tag">{result.summary.length}</span>}
      >
        <p className="muted">{t("nbStaticOverviewHint")}</p>
        {result.immunities.length > 0 && (
          <p>
            {t("nbImmunities")}:{" "}
            {[...new Set(result.immunities.map((i) => i.mechanic))].join(", ")}
          </p>
        )}
        {result.unresolved_stats.length > 0 && (
          <details>
            <summary>{t("nbNotCalculated")}</summary>
            <p className="muted">{t("nbNotCalculatedHint")}</p>
            <ul className="plain-list">
              {result.unresolved_stats.map((s) => (
                <li key={s.stat_id}>
                  <b>{s.stat}</b> <span className="muted">{s.explanation}</span>
                </li>
              ))}
            </ul>
          </details>
        )}
        {result.warnings.length > 0 && (
          <ul className="plain-list">
            {result.warnings.map((w) => (
              <li key={w} className="muted">
                {w}
              </li>
            ))}
          </ul>
        )}
      </Section>
    </>
  );
}

function ConditionalCard({ effect }: { effect: ComposedConditional }) {
  return (
    <article className="bonus-card conditional-card">
      <h4>
        {effect.source}{" "}
        <span className="tag">{originLabel(effect.origin)}</span>
      </h4>
      <p>
        {tf("ebSupportTiming", {
          support: effect.support,
          timing: effect.timing,
        })}
      </p>
      <ul className="plain-list reasons">
        {effect.reasons.map((r) => (
          <li key={r.code}>
            <span className="tag">{r.category}</span> {r.explanation}{" "}
            <code>{r.code}</code>
          </li>
        ))}
      </ul>
      <DataTable
        rows={effect.rows}
        columns={effectColumns.map((c) => ({
          ...c,
          visible: c.visible || c.id === "chance" || c.id === "duration",
        }))}
        rowId={(r) => r.id}
      />
    </article>
  );
}

/**
 * The composed result of a Ninja Build: Overview, Static Contributions, what needs more context,
 * the detailed ledger and the technical result. Every number, state and reason is Rust's; nothing
 * here adds, compares or converts a contribution, and no final stat is ever shown.
 */
export function NinjaResults({
  result,
  stale,
}: {
  result: NinjaBuild;
  stale: boolean;
}) {
  const technical = useMemo(
    () => JSON.stringify(result.raw, null, 2),
    [result.raw],
  );
  const grouped = useMemo(
    () =>
      (["NINJA", "EQUIPMENT", "ACCESSORY"] as const).map((origin) => ({
        origin,
        items: result.conditional_effects.filter((c) => c.origin === origin),
      })),
    [result.conditional_effects],
  );
  return (
    <div className={stale ? "results stale" : "results"}>
      <Tabs
        label={t("nbViews")}
        tabs={[
          {
            id: "overview",
            label: t("overview"),
            content: <Overview result={result} />,
          },
          {
            id: "static",
            label: t("nbTabStatic"),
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
            id: "context",
            label: t("nbTabContext"),
            badge: result.conditional_effects.length,
            content: (
              <>
                <p className="muted">{t("nbContextHint")}</p>
                {!result.conditional_effects.length && (
                  <p>{t("ebNoneGranted")}</p>
                )}
                {grouped.map(
                  ({ origin, items }) =>
                    items.length > 0 && (
                      <section key={origin} aria-label={originLabel(origin)}>
                        <h3>
                          {originLabel(origin)}{" "}
                          <span className="tab-badge">{items.length}</span>
                        </h3>
                        {items.map((effect) => (
                          <ConditionalCard key={effect.id} effect={effect} />
                        ))}
                      </section>
                    ),
                )}
              </>
            ),
          },
          {
            id: "ledger",
            label: t("ebTabLedger"),
            badge: result.ledger.length,
            content: (
              <>
                <p className="muted">{t("nbLedgerHint")}</p>
                <DataTable
                  rows={result.ledger}
                  columns={ledgerColumns}
                  rowId={(r) => r.id}
                />
              </>
            ),
          },
          {
            id: "technical",
            label: t("ebTabTechnical"),
            content: (
              <>
                <h3>{t("ebTechnicalTitle")}</h3>
                <pre>{technical}</pre>
                {result.equipment.active_bonuses.map((b) => (
                  <details key={`${b.set_id}/${b.threshold}`}>
                    <summary>
                      {tf("ebBonusTitle", {
                        set: b.set_name,
                        threshold: b.threshold,
                      })}
                    </summary>
                    <BonusText bonus={b.text} />
                  </details>
                ))}
              </>
            ),
          },
        ]}
      />
    </div>
  );
}
