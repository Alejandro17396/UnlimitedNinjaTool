import { useState, type ReactNode } from "react";
import type {
  ComparisonItem,
  NumericDifference,
  NumericFact,
  NumericKey,
  QualifiedTerm,
} from "./comparisonApi";
import { NinjaQuickInspect } from "./NinjaQuickInspect";
import { pairNames } from "./comparisonPresentation";
import { ComparisonPagination } from "./ComparisonPagination";
import {
  compareStatKeys,
  incompleteTerms,
  relatedTerms,
} from "./formationComparisonPresentation";
import { t } from "./i18n";
import { displayLabel } from "./i18n/presentation";

export const signed = (n: number) =>
  `${n > 0 ? "+" : ""}${new Intl.NumberFormat(undefined, { maximumFractionDigits: 6 }).format(n)}`;
export const statName = (id: string, labels: Record<string, string>) =>
  displayLabel(
    labels[id] ?? id.replace(/^(stat|basis):/, "").replaceAll("_", " "),
  );
export const amount = (n: number | null, key: NumericKey) =>
  n === null
    ? "—"
    : `${signed(n)}${key.stat_id.startsWith("basis:") ? " pp nominal" : key.operation.includes("PERCENT_POINTS") ? " pp" : key.operation === "MULTIPLY_CURRENT" ? " ×" : ""}`;
export function BasisHelp({ id }: { id: string }) {
  const help = {
    "basis:DAMAGE_AVOID_OFFENSE": "fcDamageAvoidOffenseHelp",
    "basis:DAMAGE_AVOID_DEFENSE": "fcDamageAvoidDefenseHelp",
    "basis:FINAL_DAMAGE_OFFENSE": "fcFinalDamageOffenseHelp",
    "basis:FINAL_DAMAGE_DEFENSE": "fcFinalDamageDefenseHelp",
    "basis:CONTROL_DEFENSE": "fcControlDefenseHelp",
  } as const;
  const key = help[id as keyof typeof help];
  return key ? (
    <Disclosure label={t("fcAboutBasis")}>
      <small>{t(key)}</small>
      <small>{t("fcNominalHelp")}</small>
    </Disclosure>
  ) : null;
}
export function Technical({ value }: { value: unknown }) {
  return (
    <Disclosure className="formation-technical" label={t("fcTechnical")}>
      <pre>{JSON.stringify(value, null, 2)}</pre>
    </Disclosure>
  );
}
/** Keep large provenance trees out of the DOM until requested. */
export function Disclosure({
  label,
  children,
  className,
}: {
  label: ReactNode;
  children: ReactNode;
  className?: string;
}) {
  const [open, setOpen] = useState(false);
  return (
    <details
      className={className}
      onToggle={(e) => setOpen(e.currentTarget.open)}
    >
      <summary>{label}</summary>
      {open && children}
    </details>
  );
}
const object = (v: unknown): Record<string, unknown> =>
  v && typeof v === "object" ? (v as Record<string, unknown>) : {};
const human = (v: unknown): string =>
  Array.isArray(v)
    ? v.map(human).join(" OR ")
    : typeof v === "string"
      ? displayLabel(
          v
            .replace(/^(stat|ninja|group|mechanic|status):/, "")
            .replaceAll("_", " "),
        )
      : typeof v === "number"
        ? String(v)
        : "";

export function Provider({
  source,
  item,
}: {
  source: Record<string, unknown>;
  item: ComparisonItem;
}) {
  const members = (item.metadata.members ??
    []) as import("./comparisonApi").FormationVisualMember[];
  const member =
    members.find((m) => m.member_id === source.source_member_id) ??
    members.find((m) => m.character_id === source.ninja_id);
  return member ? (
    <NinjaQuickInspect member={member} />
  ) : (
    <b>{String(source.description ?? source.ninja_id ?? "")}</b>
  );
}

function Rules({
  source,
  item,
}: {
  source: Record<string, unknown>;
  item: ComparisonItem;
}) {
  const occurrence = item.formation?.source_registry.find(
    (o) => o.occurrence_ref === source.occurrence_ref,
  );
  // The application indexes effect rows by semantic lineage (provider / ability / index).
  const rows = occurrence
    ? (item.effect_rows[occurrence.occurrence_ref] ??
      Object.entries(item.effect_rows).find(
        ([lineage]) =>
          lineage.startsWith(`${occurrence.source_actor.character_id}/`) &&
          lineage.endsWith(`/${occurrence.occurrence_ref.split("/").at(-1)}`),
      )?.[1])
    : undefined;
  const target = object(source.target ?? occurrence?.effect.target);
  const ability = object(source.ability);
  const origin = String(ability.kind ?? "TALENT").includes("AWAKENING")
    ? `${t("fcTalentAwakening")} ${human(ability.stage)}`
    : t("fcTalent");
  const coverage =
    rows?.[0]?.target ||
    [
      target.side,
      ...[
        "natures",
        "roles",
        "genders",
        "combat_types",
        "character_ids",
        "character_group_ids",
      ].map((k) =>
        Array.isArray(target[k]) && (target[k] as unknown[]).length
          ? `${human(k)}: ${human(target[k])}`
          : "",
      ),
      target.include_self === false && target.side === "ALLY"
        ? t("fcExcludeSelf")
        : "",
      target.selection !== "ALL" ? target.selection : "",
    ]
      .filter(Boolean)
      .map(human)
      .join(" · ");
  return (
    <>
      <small>
        {[
          typeof source.own === "boolean"
            ? t(source.own ? "fcOwn" : "fcAllies")
            : "",
          origin,
          t(
            source.comparison_basis === "CERTIFIED_EQUIVALENT"
              ? "fcCertifiedEquivalent"
              : source.comparison_basis === "RAW" && target.side === "ENEMY"
                ? "fcRawEnemyPolicy"
                : "fcDirect",
          ),
        ]
          .filter(Boolean)
          .join(" · ")}
      </small>
      {coverage && (
        <small>
          {t("fcEligibility")}: {coverage}
        </small>
      )}
      {rows?.[0] &&
        ["condition", "trigger", "chance", "duration"].map((k) => {
          const value = rows[0][k as "condition"];
          return value &&
            ![
              "—",
              "None",
              "Not specified",
              "Always",
              "While source is active",
            ].includes(value) ? (
            <small key={k}>
              {t(k as "condition")}: {displayLabel(value)}
            </small>
          ) : null;
        })}
      {!rows?.length && occurrence && (
        <>
          {!!(occurrence.effect.conditions as unknown[] | undefined)
            ?.length && (
            <small>
              {t("condition")}: {t("fcUnresolvedCondition")}
            </small>
          )}
          {occurrence.effect.trigger !== "ALWAYS" && (
            <small>
              {t("trigger")}: {human(occurrence.effect.trigger)}
            </small>
          )}
        </>
      )}
    </>
  );
}

function RawMechanism({
  source,
  labels,
}: {
  source: Record<string, unknown>;
  labels: Record<string, string>;
}) {
  const raw = object(source.original_action);
  return raw.stat_id ? (
    <small>
      {statName(String(raw.stat_id), labels)} · {human(raw.operation)} ·{" "}
      {signed(Number(raw.value))}
    </small>
  ) : raw.mechanic_id ? (
    <small>
      {t("cmpImmunities")}: {human(raw.mechanic_id)}
    </small>
  ) : raw.type ? (
    <small>
      {human(raw.type)}
      {raw.status_id ? ` · ${human(raw.status_id)}` : ""}
    </small>
  ) : null;
}
export function SourceRules({
  source,
  item,
  labels,
}: {
  source: Record<string, unknown>;
  item: ComparisonItem;
  labels: Record<string, string>;
}) {
  return (
    <>
      <RawMechanism source={source} labels={labels} />
      <Rules source={source} item={item} />
      <Technical value={source} />
    </>
  );
}
export function FactParts({
  fact,
  item,
  labels,
}: {
  fact: NumericFact;
  item: ComparisonItem;
  labels: Record<string, string>;
}) {
  return (
    <div className="formation-source-list">
      {fact.parts.map((p, i) => {
        return (
          <article className="formation-source" key={i}>
            <Provider source={p.source} item={item} />
            <strong>
              {amount(p.value, fact.key)} {statName(fact.key.stat_id, labels)}
            </strong>
            <SourceRules source={p.source} item={item} labels={labels} />
          </article>
        );
      })}
    </div>
  );
}

export function QualifiedTerms({
  terms,
  item,
  labels,
}: {
  terms: QualifiedTerm[];
  item: ComparisonItem;
  labels: Record<string, string>;
}) {
  if (!terms.length) return null;
  return (
    <Disclosure
      className="formation-qualified"
      label={
        <>
          {t("fcQualified")} · {terms.length}
        </>
      }
    >
      <ComparisonPagination
        items={terms}
        reset={JSON.stringify(terms.map((t) => t.contribution_ref))}
        label={t("fcQualified")}
      >
        {(page) =>
          page.map((term, i) => (
            <article
              className="formation-source"
              key={`${term.contribution_ref}/${i}`}
            >
              <Provider source={term.source} item={item} />
              <strong>
                {term.key
                  ? `${amount(term.known_value, term.key)} ${statName(term.key.stat_id, labels)}`
                  : t("cmpEffects")}
              </strong>
              <small>
                {t("fcNotInSubtotal")} · {human(term.availability)}
              </small>
              <RawMechanism source={term.source} labels={labels} />
              <p>
                {t("fcRequires")}:{" "}
                {term.restrictions
                  .map((r) => {
                    const member = (
                      (item.metadata.members ??
                        []) as import("./comparisonApi").FormationVisualMember[]
                    ).find((m) => r.includes(m.character_id));
                    return member
                      ? r.replace(member.character_id, member.name)
                      : human(r);
                  })
                  .join(" AND ")}
              </p>
              <Rules source={term.source} item={item} />
              <Technical value={term} />
            </article>
          ))
        }
      </ComparisonPagination>
    </Disclosure>
  );
}

/** Formation uses common numeric diffs unchanged, with contextual human provenance. */
export function FormationNumericRows({
  rows,
  a,
  b,
  labels,
  terms,
  incomplete,
  baseline = false,
  rawPolicies = false,
}: {
  rows: NumericDifference[];
  a: ComparisonItem;
  b: ComparisonItem;
  labels: Record<string, string>;
  terms?: { a: QualifiedTerm[]; b: QualifiedTerm[] };
  incomplete?: { a: boolean; b: boolean };
  baseline?: boolean;
  rawPolicies?: boolean;
}) {
  if (!rows.length) return <p>{t("cmpNoRows")}</p>;
  return (
    <div className="table-scroll">
      <table className="comparison-stats">
        <thead>
          <tr>
            <th>{t("cmpStat")}</th>
            <th>{pairNames(a, b).a}</th>
            <th>{pairNames(a, b).b}</th>
            <th>{t("cmpDelta")}</th>
          </tr>
        </thead>
        <tbody>
          {[...rows]
            .sort((a, b) => compareStatKeys(a.key, b.key))
            .map((r) => {
              const residual = {
                a: relatedTerms(terms?.a ?? [], r.key),
                b: relatedTerms(terms?.b ?? [], r.key),
              };
              const unknown = (side: "a" | "b") =>
                incomplete?.[side] ||
                incompleteTerms(residual[side], r.key, baseline).length > 0;
              const conditional = (side: "a" | "b") =>
                residual[side].some((t) =>
                  ["PENDING_SELECTION", "DYNAMIC_ACTIVATION"].includes(
                    t.availability,
                  ),
                );
              return (
                <tr key={JSON.stringify(r.key)}>
                  <th scope="row">
                    {statName(r.key.stat_id, labels)}
                    <BasisHelp id={r.key.stat_id} />
                    <small>
                      {rawPolicies && r.key.recipient === "ENEMY_POLICY"
                        ? t("fcRawEnemyPolicy")
                        : human(r.key.operation)}
                      {r.key.recipient === "ENEMY_POLICY"
                        ? ` · ${t("cmpEnemyRecipients")}`
                        : ""}
                    </small>
                    {rawPolicies && r.key.recipient === "ENEMY_POLICY" && (
                      <small>
                        {Object.entries(object(r.key.qualifiers.enemy_coverage))
                          .filter(
                            ([k, v]) =>
                              [
                                "selection",
                                "natures",
                                "roles",
                                "genders",
                                "combat_types",
                                "character_ids",
                                "character_group_ids",
                              ].includes(k) &&
                              (Array.isArray(v) ? v.length : !!v),
                          )
                          .map(([k, v]) => `${human(k)}: ${human(v)}`)
                          .join(" · ")}
                      </small>
                    )}
                    <Disclosure label={t("cmpBreakdown")}>
                      <p>
                        {t("stacking")}:{" "}
                        {human(r.key.stacking_rule) || t("noData")} · {t("cap")}
                        : {human(r.key.cap_policy) || t("noData")}
                      </p>
                      <div className="comparison-columns">
                        {(["a", "b"] as const).map((side) => (
                          <section key={side}>
                            <b>{side.toUpperCase()}</b>
                            <FactParts
                              fact={{
                                key: r.key,
                                value: r[side].value ?? 0,
                                parts: r[side].parts,
                              }}
                              item={side === "a" ? a : b}
                              labels={labels}
                            />
                            <QualifiedTerms
                              terms={residual[side]}
                              item={side === "a" ? a : b}
                              labels={labels}
                            />
                            {incomplete?.[side] && (
                              <p>{t("fcMissingSources")}</p>
                            )}
                          </section>
                        ))}
                      </div>
                      <Technical value={{ key: r.key, reason: r.reason }} />
                    </Disclosure>
                  </th>
                  {(["a", "b"] as const).map((side) => (
                    <td key={side}>
                      {amount(r[side].value, r.key)}{" "}
                      {baseline &&
                        !(
                          rawPolicies && r.key.recipient === "ENEMY_POLICY"
                        ) && <small>{t("fcNatureBaseline")}</small>}
                      {!baseline &&
                        (unknown(side) || conditional(side)) &&
                        r[side].value !== null && (
                          <span>{t("fcConfirmed")}</span>
                        )}
                      {baseline &&
                        residual[side].some(
                          (t) => t.availability === "QUALIFIED",
                        ) && <small>{t("fcAdditionalQualified")}</small>}
                      {baseline &&
                        residual[side].some(
                          (t) =>
                            t.availability === "UNKNOWN" &&
                            !incompleteTerms([t], r.key, true).length,
                        ) && <small>{t("fcAdditionalUninterpreted")}</small>}
                      {unknown(side) && (
                        <small>
                          {incompleteTerms(residual[side], r.key, baseline)
                            .length
                            ? t(
                                baseline
                                  ? "fcBaselineUnknown"
                                  : "fcAdditionalQualified",
                              )
                            : t("fcMissingSources")}
                        </small>
                      )}
                      {conditional(side) && (
                        <small>{t("fcAdditionalConditional")}</small>
                      )}
                      {r[side].state !== "APPLIED" &&
                        !(
                          (unknown(side) || conditional(side)) &&
                          r[side].state === "ABSENT"
                        ) && (
                          <small>
                            {t(
                              r[side].state === "ABSENT"
                                ? "cmpAbsent"
                                : r[side].state === "UNKNOWN"
                                  ? "cmpUnknown"
                                  : "cmpUnavailable",
                            )}
                          </small>
                        )}
                    </td>
                  ))}
                  <td>
                    {r.delta === null &&
                    r.reason === "KNOWN_SUBTOTAL_BUT_INCOMPLETE" ? (
                      <Disclosure
                        label={
                          <span
                            title={t(
                              baseline && r.key.recipient !== "ENEMY_POLICY"
                                ? "fcNoBaselineDeltaHelp"
                                : "fcNoFullDeltaHelp",
                            )}
                          >
                            {t(
                              baseline && r.key.recipient !== "ENEMY_POLICY"
                                ? "fcNoBaselineDelta"
                                : "fcNoFullDelta",
                            )}
                          </span>
                        }
                      >
                        <small>
                          {t(
                            baseline && r.key.recipient !== "ENEMY_POLICY"
                              ? "fcNoBaselineDeltaHelp"
                              : "fcNoFullDeltaHelp",
                          )}
                        </small>
                      </Disclosure>
                    ) : (
                      <>
                        {amount(r.delta, r.key)}
                        {r.delta !== null &&
                          (conditional("a") || conditional("b")) && (
                            <small
                              title={t(
                                baseline
                                  ? "fcBaselineHelp"
                                  : "fcSubtotalDeltaHelp",
                              )}
                            >
                              {t(
                                baseline
                                  ? "fcBaselineDelta"
                                  : "fcSubtotalDelta",
                              )}
                            </small>
                          )}
                        {r.reason && (
                          <small>
                            {t(
                              r.reason === "NON_ADDITIVE_CONTRIBUTION"
                                ? "cmpNonAdditive"
                                : "cmpInsufficient",
                            )}
                          </small>
                        )}
                      </>
                    )}
                  </td>
                </tr>
              );
            })}
        </tbody>
      </table>
    </div>
  );
}

export function HumanFormationValue({
  value,
}: {
  value: Record<string, unknown> | null;
}): ReactNode {
  const profile = object(value?.profile);
  return (
    <p>
      {[
        value?.role,
        profile.nature,
        profile.awakening_stage,
        value?.mechanic_id,
        value?.value,
      ]
        .map(human)
        .filter(Boolean)
        .join(" · ") || "—"}
    </p>
  );
}
