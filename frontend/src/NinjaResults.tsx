import { displayLabel } from "./i18n/presentation";
import { useMemo, useState, type ReactNode } from "react";
import { errorMessage, type ContributionOrigin, type NinjaBuild } from "./api";
import { contributionColumns } from "./BuildResults";
import { DataTable, type Column } from "./DataTable";
import { t, tf, resolveUiText, type Locale, type UiText } from "./i18n";
import { attributeText } from "./NinjaCard";
import { BonusText } from "./ItemDetailsPopover";
import {
  viewOfNinjaBuild,
  type LedgerRow,
  type NinjaBuildView,
  type SummaryRow,
  type ViewConditional,
} from "./ninjaView";
import { effectColumns } from "./PlayerDetail";
import { Tabs } from "./Tabs";

const originLabel = (origin: ContributionOrigin, language?: Locale) =>
  t(
    origin === "NINJA"
      ? "nbOriginNinja"
      : origin === "EQUIPMENT"
        ? "nbOriginEquipment"
        : "nbOriginAccessory",
    language,
  );

/** Text of a build issue's scope. */
export const scopeLabel = (scope: ContributionOrigin) => originLabel(scope);

function ledgerColumns(formation: boolean): Column<LedgerRow>[] {
  return [
    {
      id: "origin",
      label: t("nbColOrigin"),
      value: (r) => originLabel(r.origin, "en"),
      render: (r) => originLabel(r.origin),
      visible: true,
    },
    ...(formation
      ? [
          {
            id: "from",
            label: t("fbColFrom"),
            value: (r: LedgerRow) =>
              r.scope === "OWN"
                ? t("fbOwn", "en")
                : (r.source_member_name ?? t("fbOwn", "en")),
            render: (r: LedgerRow) =>
              r.scope === "OWN"
                ? t("fbOwn")
                : (r.source_member_name ?? t("fbOwn")),
            visible: true,
          },
        ]
      : []),
    ...contributionColumns.map((c) => ({
      ...c,
      value: (r: LedgerRow) => {
        const text = c.value(r);
        // A piece with an issue stays in the ledger and says so where it is read.
        return c.id === "source" && r.flagged
          ? `${text} · ${t("nbNeedsAttention", "en")}`
          : text;
      },
      render: (r: LedgerRow) => {
        const text = c.render ? c.render(r) : c.value(r);
        return c.id === "source" && r.flagged
          ? `${text} · ${t("nbNeedsAttention")}`
          : text;
      },
    })),
    ...(formation
      ? []
      : [
          {
            id: "scope",
            label: t("nbColScope"),
            value: (r: LedgerRow) =>
              t(r.shared_scope ? "nbScopeShared" : "nbScopeThisNinja", "en"),
            render: (r: LedgerRow) =>
              t(r.shared_scope ? "nbScopeShared" : "nbScopeThisNinja"),
            visible: false,
          },
        ]),
  ];
}

/**
 * The contributions Rust aggregated into one summary row. Alone, they are listed as they are. In a
 * Formation Rust has already split the row by source (own Ninja, Equipment and Accessories, then
 * each ally's), so this only lays the groups out: no number is added here.
 */
function NinjaBreakdown({
  row,
  result,
}: {
  row: SummaryRow;
  result: NinjaBuildView;
}) {
  const part = (i: number) => result.ledger[i];
  if (row.groups?.length) {
    const own = row.groups.filter((g) => g.own);
    const allies = new Map<number, typeof own>();
    for (const g of row.groups.filter((g) => !g.own))
      allies.set(g.source_member_id, [
        ...(allies.get(g.source_member_id) ?? []),
        g,
      ]);
    const list = (groups: typeof own) => (
      <ul>
        {groups.map((g) => (
          <li key={`${g.source_member_id}-${g.origin}`}>
            <span>{originLabel(g.origin)}</span>
            <b>{g.value}</b>
            <ul className="breakdown-parts">
              {g.ledger_indices.flatMap((i) =>
                part(i) ? (
                  <li key={i}>
                    <span>{part(i).source}</span>
                    <b>{part(i).value}</b>
                  </li>
                ) : (
                  []
                ),
              )}
            </ul>
          </li>
        ))}
      </ul>
    );
    return (
      <div className="breakdown formation-breakdown">
        <h4>{t("ebBreakdown")}</h4>
        {own.length > 0 && (
          <section aria-label={t("fbOwn")}>
            <h5>{t("fbOwn")}</h5>
            {list(own)}
          </section>
        )}
        {allies.size > 0 && (
          <section aria-label={t("fbFormationGroup")}>
            <h5>{t("fbFormationGroup")}</h5>
            {[...allies.entries()].map(([id, groups]) => (
              <div key={id} className="breakdown-ally">
                <h6>{groups[0].source_member_name}</h6>
                {list(groups)}
              </div>
            ))}
          </section>
        )}
      </div>
    );
  }
  const parts = row.ledger_indices.flatMap((i) => result.ledger[i] ?? []);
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

function Overview({ result }: { result: NinjaBuildView }) {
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
          {t("nbNature")}: <strong>{displayLabel(ninja.nature.label)}</strong> ·{" "}
          {t("nbAwakening")}:{" "}
          <strong>{displayLabel(ninja.awakening.label)}</strong>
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
                  <th scope="row">{displayLabel(a.label)}</th>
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
            {result.context === "FORMATION" &&
              result.immunities.some((i) => i.scope === "FORMATION") && (
                <span className="muted">
                  {" · "}
                  {tf("fbImmunitiesFromAllies", {
                    count: result.immunities.filter(
                      (i) => i.scope === "FORMATION",
                    ).length,
                  })}
                </span>
              )}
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

/** The engine's result for a Formation member is large, so it is only asked for when wanted. */
function TechnicalOnDemand({ load }: { load: () => Promise<unknown> }) {
  const [state, setState] = useState<
    { text: string } | { error: UiText } | "loading" | undefined
  >();
  return (
    <>
      {state === undefined && (
        <button
          type="button"
          onClick={() => {
            setState("loading");
            load()
              .then((value) =>
                setState({ text: JSON.stringify(value, null, 2) }),
              )
              .catch((e) => setState({ error: () => errorMessage(e) }));
          }}
        >
          {t("fbShowTechnical")}
        </button>
      )}
      {state === "loading" && <p role="status">{t("ebEvaluating")}</p>}
      {state && typeof state === "object" && "error" in state && (
        <p role="alert" className="error">
          {resolveUiText(state.error)}
        </p>
      )}
      {state && typeof state === "object" && "text" in state && (
        <pre>{state.text}</pre>
      )}
    </>
  );
}

function ConditionalCard({ effect }: { effect: ViewConditional }) {
  return (
    <article className="bonus-card conditional-card">
      <h4>
        {effect.source}{" "}
        <span className="tag">{originLabel(effect.origin)}</span>
        {effect.scope === "ALLY" && (
          <span className="tag">{effect.source_member_name}</span>
        )}
      </h4>
      {effect.scope === "ALLY" && (
        <p className="muted">{t("fbAllyPendingNote")}</p>
      )}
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
  result: NinjaBuildView | NinjaBuild;
  stale: boolean;
}) {
  // A single-Ninja build is presented through the same view a Formation member has.
  const view = useMemo(
    () => ("context" in result ? result : viewOfNinjaBuild(result)),
    [result],
  );
  return <ViewResults result={view} stale={stale} />;
}
function ViewResults({
  result,
  stale,
}: {
  result: NinjaBuildView;
  stale: boolean;
}) {
  const formation = result.context === "FORMATION";
  const technical = useMemo(
    () => JSON.stringify(result.technical, null, 2),
    [result.technical],
  );
  const grouped = useMemo(
    () =>
      (["NINJA", "EQUIPMENT", "ACCESSORY"] as const).map((origin) => ({
        origin,
        items: result.conditional_effects.filter(
          (c) => c.origin === origin && c.scope !== "ALLY",
        ),
      })),
    [result.conditional_effects],
  );
  const allyPending = useMemo(
    () => result.conditional_effects.filter((c) => c.scope === "ALLY"),
    [result.conditional_effects],
  );
  const columns = ledgerColumns(formation);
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
                {!!result.defensive_equivalences?.length && (
                  <section>
                    <h3>{t("nbDefensiveEquivalences")}</h3>
                    <ul>
                      {result.defensive_equivalences.map((e, i) => (
                        <li key={i}>
                          {e.source}: CC Resistance +{e.value}% ·{" "}
                          {e.enemy_scope} ·{" "}
                          {t(
                            e.counted ? "nbDefenseCounted" : "nbDefenseScoped",
                          )}
                        </li>
                      ))}
                    </ul>
                  </section>
                )}
                <DataTable
                  rows={result.summary}
                  columns={contributionColumns}
                  rowId={(r) => r.id}
                  expand={(row) => <NinjaBreakdown row={row} result={result} />}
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
                <p className="muted">
                  {t(formation ? "fbContextHint" : "nbContextHint")}
                </p>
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
                {allyPending.length > 0 && (
                  <section aria-label={t("fbAllyPending")}>
                    <h3>
                      {t("fbAllyPending")}{" "}
                      <span className="tab-badge">{allyPending.length}</span>
                    </h3>
                    {allyPending.map((effect) => (
                      <ConditionalCard
                        key={`${effect.scope}-${effect.id}`}
                        effect={effect}
                      />
                    ))}
                  </section>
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
                <p className="muted">
                  {t(formation ? "fbLedgerHint" : "nbLedgerHint")}
                </p>
                <DataTable
                  rows={result.ledger}
                  columns={columns}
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
                {result.technical === undefined && result.loadTechnical ? (
                  <TechnicalOnDemand load={result.loadTechnical} />
                ) : (
                  <pre>{technical}</pre>
                )}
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
