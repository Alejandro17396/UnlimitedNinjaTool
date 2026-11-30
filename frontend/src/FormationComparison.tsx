import { useState } from "react";
import { SemanticRows } from "./Comparison";
import type { Side } from "./ComparisonActions";
import type {
  ComparisonItem,
  ComparisonResponse,
  FormationContext,
  FormationVisualMember,
  NumericKey,
  PackageComparison,
  PackageQuery,
  QualifiedTerm,
} from "./comparisonApi";
import { Tabs } from "./Tabs";
import { Media } from "./Media";
import { FormationBoard, traitLabel } from "./FormationBoard";
import { FormationPending } from "./FormationPending";
import { NinjaQuickInspect } from "./NinjaQuickInspect";
import { ComparisonPagination } from "./ComparisonPagination";
import {
  Disclosure,
  FormationNumericRows,
  QualifiedTerms,
  FactParts,
  Technical,
  signed,
  statName,
  BasisHelp,
} from "./FormationBreakdown";
import { compareStatKeys, stableKey } from "./formationComparisonPresentation";
import { SearchableCombobox } from "./SearchableCombobox";
import { t } from "./i18n";
import { displayLabel } from "./i18n/presentation";

export const visualMembers = (item: ComparisonItem): FormationVisualMember[] =>
  (item.metadata.members as FormationVisualMember[] | undefined) ?? [];
export function FormationRoster({
  item,
  selected,
  onSelect,
}: {
  item: ComparisonItem;
  selected?: number | null;
  onSelect?: (id: number) => void;
}) {
  const members = visualMembers(item);
  const recipe = item.selection.recipe;
  const positions = Array.from({ length: 4 }, (_, i) =>
    members.find(
      (m, index) =>
        (m.position ??
          (recipe.type === "FORMATION_BUILD"
            ? recipe.formation.members.findIndex(
                (slot) => slot?.member_id === m.member_id,
              )
            : index)) === i,
    ),
  );
  return (
    <ul className="fc-roster">
      {positions.map((m, i) => (
        <li key={i}>
          {m ? (
            <>
              <button
                type="button"
                className="fc-portrait"
                disabled={!onSelect}
                aria-pressed={selected === m.member_id}
                aria-label={[
                  t("fcComparisonDetail"),
                  i + 1,
                  m.name,
                  traitLabel(m.profile.nature),
                ].join(" · ")}
                onClick={() => onSelect?.(m.member_id)}
              >
                <span className="fc-face">
                  <Media id={m.asset_id} name={m.name} className="portrait" />
                  <span>{i + 1}</span>
                </span>
                <b>{m.name}</b>
                <small>{traitLabel(m.profile.nature)}</small>
              </button>
              <div className="fc-slot-meta">
                <small>
                  {traitLabel(m.role ?? "")} · {m.profile.awakening_stage}
                </small>
                <NinjaQuickInspect member={m} compact />
              </div>
            </>
          ) : (
            <div className="fc-empty">
              <span>{i + 1}</span>
              <small>{t("fcEmptySlot")}</small>
            </div>
          )}
        </li>
      ))}
    </ul>
  );
}

function PackageRows({
  profile,
  a,
  b,
  only,
  labels,
  reset,
}: {
  profile: PackageComparison;
  a: ComparisonItem;
  b: ComparisonItem;
  only: boolean;
  labels: Record<string, string>;
  reset: string;
}) {
  const rows = profile.differences.numeric.filter(
    (r) =>
      r.key.stat_id !== "stat:control_rate" &&
      (!only || r.change !== "UNCHANGED"),
  );
  const controlRows = profile.control_offense.numeric
    .filter((r) => !only || r.change !== "UNCHANGED")
    .sort((a, b) => compareStatKeys(a.key, b.key));
  const controlTerm = (term: QualifiedTerm) =>
    (term.key?.stat_id === "stat:control_rate" &&
      term.key.recipient !== "ENEMY_POLICY") ||
    (term.key?.stat_id === "stat:control_resistance" &&
      term.key.recipient === "ENEMY_POLICY");
  const controlTerms = {
    a: profile.a.residual_terms.filter(controlTerm),
    b: profile.b.residual_terms.filter(controlTerm),
  };
  const hasControl =
    controlRows.length > 0 ||
    controlTerms.a.length > 0 ||
    controlTerms.b.length > 0;
  const baseline = profile.scope === "NATURE_BASELINE";
  const residualSignature = (terms: QualifiedTerm[]) =>
    stableKey(
      terms
        .map((term) =>
          stableKey([
            term.source.ninja_id,
            term.source.ability,
            term.source.original_action,
            term.source.target,
            term.source.effect_context,
            term.key,
            term.known_value,
            term.availability,
            [...term.restrictions].sort(),
          ]),
        )
        .sort(),
    );
  const residualChanged =
    residualSignature(profile.a.residual_terms) !==
      residualSignature(profile.b.residual_terms) ||
    !profile.a.valid ||
    !profile.b.valid;
  if (only && !rows.length && !controlRows.length && !residualChanged)
    return <p>{t("cmpNoRows")}</p>;
  return (
    <section className="formation-package-profile">
      <h3>{displayLabel(profile.query.nature ?? t("fcInspector"))}</h3>
      <p title={t("fcBaselineHelp")}>
        {t(baseline ? "fcBaselineHelp" : "fcInspectorHelp")}
      </p>
      {(!profile.a.valid || !profile.b.valid) && (
        <p role="status">{t("fcImpossible")}</p>
      )}
      {(!profile.a.complete || !profile.b.complete) && (
        <p>{t("fcIncomplete")}</p>
      )}
      {(rows.length > 0 || !hasControl) && (
        <ComparisonPagination
          items={[...rows].sort((a, b) => compareStatKeys(a.key, b.key))}
          reset={`${reset}/${only}/${stableKey(profile.query)}`}
          label={t("fcPackageStats")}
        >
          {(page) => (
            <FormationNumericRows
              rows={page}
              a={a}
              b={b}
              labels={labels}
              terms={{
                a: profile.a.residual_terms,
                b: profile.b.residual_terms,
              }}
              incomplete={{ a: !profile.a.complete, b: !profile.b.complete }}
              baseline={baseline}
            />
          )}
        </ComparisonPagination>
      )}
      {hasControl && (
        <section aria-label={t("fcControlOffense")}>
          <h4>{t("fcControlOffense")}</h4>
          <p>{t("fcControlOffenseHelp")}</p>
          <ComparisonPagination
            items={controlRows}
            reset={`${reset}/${only}/${stableKey(profile.query)}`}
            label={t("fcControlComponents")}
          >
            {(page) => (
              <FormationNumericRows
                rows={page}
                a={a}
                b={b}
                labels={{
                  ...labels,
                  "stat:control_resistance": t("fcEnemyCcResistanceReduction"),
                }}
                baseline={baseline}
                rawPolicies
                terms={{
                  a: profile.a.residual_terms,
                  b: profile.b.residual_terms,
                }}
                incomplete={{ a: !profile.a.complete, b: !profile.b.complete }}
              />
            )}
          </ComparisonPagination>
          <p>{t("fcEnemyPolicyHelp")}</p>
          <div className="comparison-columns">
            {(["a", "b"] as const).map((side) => (
              <section key={side}>
                <b>{side.toUpperCase()}</b>
                <QualifiedTerms
                  terms={controlTerms[side]}
                  item={side === "a" ? a : b}
                  labels={labels}
                />
              </section>
            ))}
          </div>
        </section>
      )}
      <div className="comparison-columns">
        {(["a", "b"] as const).map((side) => (
          <section key={side}>
            <b>{side.toUpperCase()}</b>
            <QualifiedTerms
              terms={profile[side].residual_terms.filter(
                (term) => !controlTerm(term),
              )}
              item={side === "a" ? a : b}
              labels={labels}
            />
          </section>
        ))}
      </div>
      {!!profile.differences.immunities.length && (
        <SemanticRows
          rows={profile.differences.immunities.filter(
            (r) => !only || r.change !== "UNCHANGED",
          )}
          a={a}
          b={b}
        />
      )}
    </section>
  );
}

function ProfileInspector({
  query,
  setQuery,
  a,
  b,
}: {
  query: PackageQuery;
  setQuery: (q: PackageQuery) => void;
  a: ComparisonItem;
  b: ComparisonItem;
}) {
  const [draft, setDraft] = useState(query);
  const field = (
    key: "nature" | "role" | "gender" | "combat_type",
    label: string,
    values: string[],
  ) => (
    <label>
      {label}
      <select
        value={draft[key] ?? ""}
        onChange={(e) =>
          setDraft({ ...draft, [key]: e.target.value || undefined })
        }
      >
        <option value="">{t("fcUnspecified")}</option>
        {values.map((v) => (
          <option key={v} value={v}>
            {traitLabel(v)}
          </option>
        ))}
      </select>
    </label>
  );
  const identities = [
    ...new Map(
      [...visualMembers(a), ...visualMembers(b)].map((m) => [
        m.character_id,
        m,
      ]),
    ).values(),
  ];
  return (
    <details>
      <summary>{t("fcInspector")}</summary>
      <p>{t("fcInspectorHelp")}</p>
      <div className="comparison-picker">
        {field("nature", t("cmpNature"), [
          "FIRE",
          "WATER",
          "EARTH",
          "WIND",
          "THUNDER",
          "NONE",
        ])}
        {field("role", t("fcRole"), ["SUPPORT", "ASSAULTER", "VANGUARD"])}
        {field("gender", t("fcGender"), ["MALE", "FEMALE"])}
        {field("combat_type", t("fcCombat"), [
          "TAIJUTSU",
          "NINJUTSU",
          "GENJUTSU",
        ])}
        <SearchableCombobox
          placeholder={t("cmpSearchItem")}
          label={t("fcIdentity")}
          value={draft.character_id ?? ""}
          options={[
            { value: "", label: t("fcUnspecified") },
            ...identities.map((m) => ({
              value: m.character_id,
              label: m.name,
            })),
          ]}
          onChange={(id) =>
            setDraft({ ...draft, character_id: id || undefined })
          }
        />
        <label>
          {t("fcGroups")}
          <input
            value={draft.character_group_ids?.join(",") ?? ""}
            onChange={(e) =>
              setDraft({
                ...draft,
                character_group_ids: e.target.value
                  ? e.target.value
                      .split(",")
                      .map((s) => s.trim())
                      .filter(Boolean)
                  : undefined,
              })
            }
          />
        </label>
        {(["nature", "role", "gender"] as const).map((key) => (
          <label key={key}>
            {t("fcOpponent")} ·{" "}
            {t(
              key === "nature"
                ? "cmpNature"
                : key === "role"
                  ? "fcRole"
                  : "fcGender",
            )}
            <select
              value={draft.opponent?.[key] ?? ""}
              onChange={(e) =>
                setDraft({
                  ...draft,
                  opponent: {
                    ...draft.opponent,
                    [key]: e.target.value || undefined,
                  },
                })
              }
            >
              <option value="">{t("fcUnspecified")}</option>
              {(key === "nature"
                ? ["FIRE", "WATER", "EARTH", "WIND", "THUNDER", "NONE"]
                : key === "role"
                  ? ["SUPPORT", "ASSAULTER", "VANGUARD"]
                  : ["MALE", "FEMALE"]
              ).map((v) => (
                <option key={v} value={v}>
                  {traitLabel(v)}
                </option>
              ))}
            </select>
          </label>
        ))}
        <button onClick={() => setQuery(structuredClone(draft))}>
          {t("fcQuery")}
        </button>
        <button
          onClick={() => {
            setDraft({});
            setQuery({});
          }}
        >
          {t("cmpClear")}
        </button>
      </div>
    </details>
  );
}

function Applied({
  a,
  b,
  only,
  labels,
}: {
  a: ComparisonItem;
  b: ComparisonItem;
  only: boolean;
  labels: Record<string, string>;
}) {
  const keys = [
    ...new Map(
      [...a.formation!.applied, ...b.formation!.applied].flatMap((m) =>
        m.facts.numeric.map((r) => [stableKey(r.key), r.key] as const),
      ),
    ).entries(),
  ].sort(([, a], [, b]) => compareStatKeys(a, b));
  const rowFor = (m: FormationContext["applied"][number], id: string) =>
    m.facts.numeric.find((r) => stableKey(r.key) === id);
  const signature = (item: ComparisonItem, id: string) =>
    stableKey(
      item
        .formation!.applied.map((m) => [
          m.actor.character_id,
          rowFor(m, id)?.value,
          rowFor(m, id)
            ?.parts.map((p) =>
              stableKey([
                p.value,
                p.source.ninja_id,
                p.source.ability,
                p.source.effect_context,
                p.source.original_action,
                p.source.target,
                p.source.own,
              ]),
            )
            .sort(),
        ])
        .sort((a, b) => stableKey(a[0]).localeCompare(stableKey(b[0]))),
    );
  const available = keys.filter(
    ([id]) => !only || signature(a, id) !== signature(b, id),
  );
  const [selection, setSelection] = useState<{
    id: string;
    key: NumericKey;
  } | null>(null);
  // If a filter removes the key, choose the next canonical key; at the end use the last.
  const selected =
    available.find(([id]) => id === selection?.id) ??
    (selection
      ? (available.find(([, key]) => compareStatKeys(key, selection.key) > 0) ??
        available.at(-1))
      : available[0]);
  if (selected && selection?.id !== selected[0])
    setSelection({ id: selected[0], key: selected[1] });
  if (!selected && selection) setSelection(null);
  const index = available.findIndex(([id]) => id === selected?.[0]);
  const choose = (id: string) => {
    const key = available.find(([k]) => k === id)?.[1];
    if (key) setSelection({ id, key });
  };
  const duplicates = (key: NumericKey) =>
    available.filter(([, k]) => k.stat_id === key.stat_id).length > 1;
  const label = (key: NumericKey) =>
    statName(key.stat_id, labels) +
    (duplicates(key)
      ? ` · ${key.operation} · ${key.recipient} · ${key.stacking_rule ?? ""} · ${key.cap_policy ?? ""} · #${available.filter(([, k]) => k.stat_id === key.stat_id).findIndex(([id]) => id === stableKey(key)) + 1}`
      : "");
  return (
    <>
      <p>{t("fcAppliedHelp")}</p>
      <nav
        className="formation-stat-navigator"
        aria-label={t("fcStatNavigator")}
      >
        <button
          disabled={index <= 0}
          onClick={() => choose(available[index - 1][0])}
        >
          ← {t("previous")}
        </button>
        <SearchableCombobox
          label={t("fcSelectStat")}
          placeholder={t("cmpSearchItem")}
          value={selected?.[0] ?? ""}
          queryResetKey={selected?.[0] ?? ""}
          options={available.map(([id, key]) => ({
            value: id,
            label: label(key),
          }))}
          onChange={choose}
          disabled={!available.length}
        />
        <span>
          {available.length ? index + 1 : 0} / {available.length}
        </span>
        <button
          disabled={index < 0 || index >= available.length - 1}
          onClick={() => choose(available[index + 1][0])}
        >
          {t("next")} →
        </button>
      </nav>
      {!available.length && <p>{t("cmpNoRows")}</p>}
      {selected &&
        [selected].map(([id, key]) => {
          const row = (m: FormationContext["applied"][number]) => rowFor(m, id);
          return (
            <section className="formation-distribution" key={id}>
              <h3>{statName(key.stat_id, labels)}</h3>
              <BasisHelp id={key.stat_id} />
              <div className="comparison-columns">
                {([a, b] as const).map((item, i) => (
                  <section key={i}>
                    <h4>
                      {i === 0 ? "A" : "B"} · {item.visual_name}
                    </h4>
                    <p>
                      <span title={t("fcRecipientsHelp")}>
                        {t("fcRecipients")}
                      </span>
                      :{" "}
                      {`${item.formation!.applied.filter((m) => !!row(m)).length} / ${item.formation!.applied.length} ${t("fcMembersUnit")}`}
                    </p>
                    <ul>
                      {item.formation!.applied.map((m) => {
                        const visual = visualMembers(item).find(
                          (v) => v.member_id === m.member_id,
                        )!;
                        const fact = row(m);
                        const incomplete =
                          !m.complete ||
                          m.qualified_terms.some(
                            (t) =>
                              ["UNKNOWN", "QUALIFIED"].includes(
                                t.availability,
                              ) &&
                              (!t.key ||
                                (t.key.recipient !== "ENEMY_POLICY" &&
                                  t.key.stat_id === key.stat_id)),
                          );
                        return (
                          <li key={m.member_id}>
                            <div>
                              <NinjaQuickInspect member={visual} />
                              <small>
                                {displayLabel(m.actor.nature)} ·{" "}
                                {displayLabel(m.actor.role)}
                              </small>
                              <strong>
                                {fact?.value != null
                                  ? signed(fact.value)
                                  : fact || incomplete
                                    ? "—"
                                    : "0"}
                                {key.stat_id.startsWith("basis:")
                                  ? " pp nominal"
                                  : key.operation.includes("PERCENT_POINTS")
                                    ? " pp"
                                    : ""}
                              </strong>
                              <small>
                                {incomplete
                                  ? t("fcIncomplete")
                                  : fact
                                    ? t("fcApplied")
                                    : t("cmpAbsent")}
                              </small>
                              {fact && (
                                <Disclosure label={t("cmpBreakdown")}>
                                  <FactParts
                                    fact={fact}
                                    item={item}
                                    labels={labels}
                                  />
                                </Disclosure>
                              )}
                            </div>
                          </li>
                        );
                      })}
                    </ul>
                  </section>
                ))}
              </div>
            </section>
          );
        })}
      <div className="comparison-columns">
        {[a, b].map((item, i) => (
          <section key={i}>
            <b>{i === 0 ? "A" : "B"}</b>
            {item.formation!.applied.map((m) => (
              <details key={m.member_id}>
                <summary>
                  {
                    visualMembers(item).find((v) => v.member_id === m.member_id)
                      ?.name
                  }{" "}
                  · {t("fcPending")} {m.pending_refs.length} ·{" "}
                  {t("cmpImmunities")} {m.facts.immunities.length}
                </summary>
                <ul>
                  {m.facts.immunities.map((f, j) => (
                    <li key={j}>
                      {f.label}
                      <Technical value={f.source} />
                    </li>
                  ))}
                </ul>
                <QualifiedTerms
                  terms={m.qualified_terms}
                  item={item}
                  labels={labels}
                />
                <Technical value={m.pending_refs} />
              </details>
            ))}
          </section>
        ))}
      </div>
    </>
  );
}
export function FormationComparison({
  result,
  only,
  active,
  setActive,
  members,
  selectMember,
  query,
  setQuery,
}: {
  result: ComparisonResponse;
  only: boolean;
  active: string;
  setActive: (s: string) => void;
  members: { a: number | null; b: number | null };
  selectMember: (side: Side, id: number | null) => void;
  query: PackageQuery;
  setQuery: (q: PackageQuery) => void;
}) {
  const [effectFilter, setEffectFilter] = useState("all");
  const [nature, setNature] = useState("FIRE");
  const a = result.a!,
    b = result.b!,
    d = result.formation!;
  const reset = stableKey([a.selection, b.selection, result.catalogue]);
  if (!a.formation || !b.formation) return <p>{t("cmpUnavailable")}</p>;
  const pair = d.members.find((p) => p.a === members.a && p.b === members.b);
  const visible = <T extends { change: string }>(rows: T[]) =>
    rows.filter((r) => !only || r.change !== "UNCHANGED");
  const identities = [...visualMembers(a), ...visualMembers(b)];
  const name = (id: string) =>
    identities.find((m) => m.character_id === id)?.name ?? id;
  const tabs = [
    {
      id: "overview",
      label: t("fcOverview"),
      content: (
        <>
          <p>
            {t("fcTalentsOnly")} · {t("fcMain")}
          </p>
          <div className="comparison-columns">
            {[a, b].map((item, i) => (
              <section key={i}>
                <h3>{item.visual_name}</h3>
                <small>
                  {visualMembers(item)
                    .map((m) => m.name)
                    .join(" · ")}
                </small>
                <p>
                  {t("fcPending")}:{" "}
                  {
                    item.formation!.source_registry.filter(
                      (o) => o.reasons.length > 0,
                    ).length
                  }
                </p>
              </section>
            ))}
          </div>
          <p>
            {t("fcAdded")}: {d.roster_added.map(name).join(", ") || "—"}
          </p>
          <p>
            {t("fcRemoved")}: {d.roster_removed.map(name).join(", ") || "—"}
          </p>
          <p>
            {d.package_shared ? t("fcPackageShared") : t("fcPackageChanged")} ·{" "}
            {d.applied_changed ? t("fcAppliedChanged") : t("fcAppliedShared")}
          </p>
          <ComparisonPagination
            items={[
              ...visible(result.differences?.components ?? []).map((row) => ({
                row,
                effects: false,
              })),
              ...visible(result.differences?.effects ?? []).map((row) => ({
                row,
                effects: true,
              })),
            ]}
            reset={`${reset}/${only}`}
            label={t("fcOverviewChanges")}
          >
            {(page) =>
              page.map(({ row, effects }) => (
                <SemanticRows
                  key={`${effects}/${row.a?.lineage ?? ""}/${row.b?.lineage ?? ""}`}
                  rows={[row]}
                  a={a}
                  b={b}
                  effects={effects}
                />
              ))
            }
          </ComparisonPagination>
        </>
      ),
    },
    {
      id: "package",
      label: t("fcPackage"),
      content: (
        <>
          <p>
            {d.package_shared ? t("fcPackageShared") : t("fcPackageChanged")}
          </p>
          <p>{t("fcPackageHelp")}</p>
          <p className="notice">{t("fcNominalHelp")}</p>
          <Disclosure label={t("fcNominalPp")}>
            <p>{t("fcNominalHelp")}</p>
          </Disclosure>
          <ProfileInspector query={query} setQuery={setQuery} a={a} b={b} />
          {d.query && Object.keys(query).length > 0 && (
            <PackageRows
              reset={reset}
              profile={d.query}
              a={a}
              b={b}
              only={false}
              labels={result.stat_labels}
            />
          )}
          <Tabs
            label={t("cmpNature")}
            active={
              d.package.some((p) => p.query.nature === nature)
                ? nature
                : d.package[0]?.query.nature
            }
            onActive={setNature}
            tabs={[...d.package]
              .sort(
                (a, b) =>
                  ["FIRE", "WATER", "EARTH", "WIND", "THUNDER", "NONE"].indexOf(
                    a.query.nature!,
                  ) -
                  ["FIRE", "WATER", "EARTH", "WIND", "THUNDER", "NONE"].indexOf(
                    b.query.nature!,
                  ),
              )
              .map((p) => ({
                id: p.query.nature!,
                label: displayLabel(
                  p.query.nature![0] + p.query.nature!.slice(1).toLowerCase(),
                ),
                content:
                  p.query.nature ===
                  (d.package.some((p) => p.query.nature === nature)
                    ? nature
                    : d.package[0]?.query.nature) ? (
                    <PackageRows
                      reset={reset}
                      profile={p}
                      a={a}
                      b={b}
                      only={only}
                      labels={result.stat_labels}
                    />
                  ) : null,
              }))}
          />
        </>
      ),
    },
    {
      id: "applied",
      label: t("fcApplied"),
      content: <Applied a={a} b={b} only={only} labels={result.stat_labels} />,
    },
    {
      id: "members",
      label: t("fcMembers"),
      content: (
        <>
          <p>{t("fcMemberHelp")}</p>
          <div className="comparison-columns">
            {(["a", "b"] as const).map((side) => {
              const item = side === "a" ? a : b;
              return (
                <section key={side}>
                  <SearchableCombobox
                    placeholder={t("cmpSearchItem")}
                    label={`${t("fcSelectMember")} ${side.toUpperCase()}`}
                    value={members[side] === null ? "" : String(members[side])}
                    options={item.formation!.applied.map((m) => ({
                      value: String(m.member_id),
                      label:
                        visualMembers(item).find(
                          (v) => v.member_id === m.member_id,
                        )?.name ?? m.actor.character_id,
                    }))}
                    onChange={(id) =>
                      selectMember(side, id ? Number(id) : null)
                    }
                  />
                  {visualMembers(item)
                    .filter((m) => m.member_id === members[side])
                    .map((m) => (
                      <div key={m.member_id}>
                        <NinjaQuickInspect member={m} />
                        <small>
                          {[
                            traitLabel(m.profile.nature),
                            traitLabel(m.role ?? ""),
                            m.profile.awakening_stage,
                          ].join(" · ")}{" "}
                          · {t("fcOpponentScope")} ·{" "}
                          {[
                            m.profile.opponent?.nature,
                            m.profile.opponent?.role,
                            m.profile.opponent?.gender,
                          ]
                            .filter((v): v is NonNullable<typeof v> => !!v)
                            .map(traitLabel)
                            .join(" · ") || t("fcUnspecified")}
                        </small>
                      </div>
                    ))}
                </section>
              );
            })}
          </div>
          {pair ? (
            <>
              <FormationBoard
                result={result}
                only={only}
                members={{ a: pair.a, b: pair.b }}
              />
              <Disclosure label={t("fcMemberDetails")}>
                <FormationNumericRows
                  rows={visible(pair.differences.numeric)}
                  a={a}
                  b={b}
                  labels={result.stat_labels}
                />
                <SemanticRows
                  rows={visible(pair.differences.immunities)}
                  a={a}
                  b={b}
                />
                <SemanticRows
                  rows={visible(pair.differences.effects)}
                  a={a}
                  b={b}
                  effects
                />
                <div className="comparison-columns">
                  {(["a", "b"] as const).map((side) => {
                    const item = side === "a" ? a : b;
                    const m = item.formation!.applied.find(
                      (m) => m.member_id === members[side],
                    );
                    return m ? (
                      <section key={side}>
                        <h4>
                          {side.toUpperCase()} · {t("fcPending")}
                        </h4>
                        <QualifiedTerms
                          terms={m.qualified_terms}
                          item={item}
                          labels={result.stat_labels}
                        />
                      </section>
                    ) : null;
                  })}
                </div>
              </Disclosure>
            </>
          ) : (
            <p>{t("fcChoosePair")}</p>
          )}
        </>
      ),
    },
    {
      id: "effects",
      label: t("fcEffectsConditions"),
      content: (
        <>
          {active === "effects" && <FormationPending result={result} />}
          <label>
            {t("cmpEffects")}
            <select
              aria-label={t("fcEffectFilter")}
              value={effectFilter}
              onChange={(e) => setEffectFilter(e.target.value)}
            >
              {["all", "static", "pending", "events"].map((v) => (
                <option key={v} value={v}>
                  {t(
                    (
                      {
                        all: "cmpAll",
                        static: "cmpStatic",
                        pending: "cmpConditional",
                        events: "cmpActions",
                      } as const
                    )[v as "all"],
                  )}
                </option>
              ))}
            </select>
          </label>
          <ComparisonPagination
            items={visible(result.differences?.effects ?? []).filter(
              (r) =>
                effectFilter === "all" ||
                [r.a, r.b].some(
                  (f) =>
                    f &&
                    (effectFilter === "events"
                      ? f.semantics?.trigger !== "ALWAYS"
                      : effectFilter === "pending"
                        ? f.reasons.length > 0
                        : f.semantics?.trigger === "ALWAYS" &&
                          f.reasons.length === 0),
                ),
            )}
            reset={`${reset}/${only}/${effectFilter}`}
            label={t("cmpEffects")}
          >
            {(page) => <SemanticRows rows={page} a={a} b={b} effects />}
          </ComparisonPagination>
          {!!result.differences?.immunities.length && (
            <Disclosure label={t("cmpImmunities")}>
              <ComparisonPagination
                items={visible(result.differences.immunities)}
                reset={reset + "/" + only}
                label={t("cmpImmunities")}
              >
                {(page) => <SemanticRows rows={page} a={a} b={b} />}
              </ComparisonPagination>
            </Disclosure>
          )}
          <div className="comparison-columns">
            {[a, b].map((item, i) => (
              <details key={i}>
                <summary>
                  {i === 0 ? "A" : "B"} · {t("fcRegistry")}
                </summary>
                <ComparisonPagination
                  items={item.formation!.source_registry}
                  reset={`${reset}/${only}`}
                  label={t("fcRegistry")}
                >
                  {(page) =>
                    page.map((o) => (
                      <details key={o.occurrence_ref}>
                        <summary>
                          {name(o.source_actor.character_id)} ·{" "}
                          {String(o.effect.id)} · {t("fcRecipients")}{" "}
                          {o.applied_recipients.length}/{item.equipped}
                        </summary>
                        <p>
                          {t("fcRecipients")}:{" "}
                          {o.applied_recipients
                            .map(
                              (id) =>
                                visualMembers(item).find(
                                  (m) => m.member_id === id,
                                )?.name ?? id,
                            )
                            .join(", ") || "—"}
                        </p>
                        <p>
                          {t("fcPending")}: {o.reasons.join(" · ") || "—"}
                        </p>
                        <Technical value={o} />
                      </details>
                    ))
                  }
                </ComparisonPagination>
              </details>
            ))}
          </div>
        </>
      ),
    },
  ];
  const advancedTabs = tabs.slice(0, 3);
  const advancedOpen = advancedTabs.some((tab) => tab.id === active);
  return (
    <Tabs
      label={t("FormationBuilder")}
      tabs={[
        {
          id: "team",
          label: t("fcTeam"),
          content: (
            <>
              <FormationBoard result={result} only={only} />
              <button className="cmp-read" onClick={() => setActive("effects")}>
                {t("fcPendingActions")} ›
              </button>
              <details className="fc-advanced" open={advancedOpen}>
                <summary
                  onClick={(e) => {
                    e.preventDefault();
                    setActive(advancedOpen ? "team" : "overview");
                  }}
                >
                  {t("fcAdvanced")}
                </summary>
                {advancedOpen && (
                  <Tabs
                    label={t("fcAdvanced")}
                    tabs={advancedTabs}
                    active={active}
                    onActive={setActive}
                  />
                )}
              </details>
            </>
          ),
        },
        ...tabs.slice(3),
      ]}
      active={active === "effects" || active === "members" ? active : "team"}
      onActive={setActive}
    />
  );
}
