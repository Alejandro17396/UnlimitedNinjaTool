import { Fragment, useMemo, useState } from "react";
import type {
  ComparisonResponse,
  FormationVisualMember,
  NumericKey,
  PackageQuery,
} from "./comparisonApi";
import { pairNames, quantity } from "./comparisonPresentation";
import {
  BasisHelp,
  Disclosure,
  FactParts,
  SourceRules,
  statName,
} from "./FormationBreakdown";
import { ComparisonPagination } from "./ComparisonPagination";
import {
  caseValue,
  formationRows,
  outcome,
  type BoardRow,
  type Case,
  type Facet,
  type RosterGroup,
  type Origin,
} from "./formationTableModel";
import { usePlayerTableSettings } from "./playerTableSettings";
import { displayLabel } from "./i18n/presentation";
import { reasonText } from "./FormationPending";
import { t, tf, type MessageKey } from "./i18n";

export const traitLabel = (s: string) =>
  displayLabel(s) !== s
    ? displayLabel(s)
    : displayLabel(s.slice(0, 1).toUpperCase() + s.slice(1).toLowerCase());
const origins: Record<Origin, MessageKey> = {
  exclusive: "fcExclusive",
  aura: "fcAura",
  teammates: "fcMates",
  enemy: "cmpEnemies",
  allies: "cmpAllies",
};
const layers: Record<string, MessageKey> = {
  "basis:DAMAGE_AVOID_OFFENSE": "cmpImpactOffense",
  "basis:DAMAGE_AVOID_DEFENSE": "cmpImpactDefense",
  "basis:FINAL_DAMAGE_OFFENSE": "cmpFinalOffense",
  "basis:FINAL_DAMAGE_DEFENSE": "cmpFinalDefense",
};
const themes = {
  all: "cmpThemeAll",
  offense: "cmpThemeOffense",
  defense: "cmpThemeDefense",
  control: "cmpThemeControl",
  utility: "cmpThemeUtility",
} as const;
function profileList(
  profiles: PackageQuery[],
  enemy: boolean,
  names: Record<string, string> = {},
) {
  // Group Natures only within an otherwise identical conjunction of requirements.
  const byTraits = new Map<string, Set<string>>();
  for (const p of profiles) {
    const q = enemy ? p.opponent : p;
    const label = [
      !enemy && p.character_id && (names[p.character_id] ?? p.character_id),
      q?.role && traitLabel(q.role),
      q?.gender && traitLabel(q.gender),
      !enemy && p.combat_type && traitLabel(p.combat_type),
    ]
      .filter((v): v is string => !!v)
      .join(" · ");
    const values = byTraits.get(label) ?? new Set<string>();
    if (q?.nature) values.add(traitLabel(q.nature));
    byTraits.set(label, values);
  }
  return [...byTraits]
    .map(
      ([traits, ns]) =>
        [traits, [...ns].join(" / ")].filter(Boolean).join(" · ") ||
        t("fcAnyProfile"),
    )
    .join("; ");
}
function Profiles({ c, names }: { c: Case; names?: Record<string, string> }) {
  // Each alternative keeps its ally/opponent pairing. Never flatten two correlated axes.
  const groups = new Map<string, Set<PackageQuery>>();
  for (const w of c.witnesses) {
    const enemy = profileList(w.enemies, true);
    const allies = groups.get(enemy) ?? new Set<PackageQuery>();
    for (const p of w.allies) allies.add(p);
    groups.set(enemy, allies);
  }
  return (
    <ul className="fc-profiles">
      {[...groups].map(([enemy, allies]) => (
        <li key={enemy}>
          {allies.size > 0 &&
            (allies.size > 12 ? (
              <Disclosure
                label={
                  t("cmpAllies") + " · " + allies.size + " " + t("fcProfiles")
                }
              >
                {profileList([...allies], false, names)}
              </Disclosure>
            ) : (
              <>
                {t("cmpAllies")} · {profileList([...allies], false, names)}
              </>
            ))}
          {enemy && (enemy !== t("fcAnyProfile") || !allies.size) && (
            <>
              {" "}
              {allies.size > 0 ? " / " : ""}
              {t("fcOpponent")} · {enemy}
            </>
          )}
        </li>
      ))}
    </ul>
  );
}
const valueText = (n: number | null, k: NumericKey, delta = false) =>
  n === null
    ? "—"
    : k.stat_id in layers
      ? quantity(n, "ADD_FLAT", delta) + " " + t("cmpNominalUnit")
      : quantity(n, k.operation, delta);
function cellText(row: BoardRow, side: "a" | "b") {
  const values = [
    ...new Set(row.cases.map((c) => caseValue(c, side, row.key))),
  ];
  if (values.length === 1) return valueText(values[0], row.key);
  if (values.includes(null)) return t("fcByProfile");
  const v = values as number[];
  return (
    valueText(Math.min(...v), row.key) +
    " … " +
    valueText(Math.max(...v), row.key)
  );
}
function Reading({
  row,
  result,
}: {
  row: BoardRow;
  result: ComparisonResponse;
}) {
  const names = pairNames(result.a!, result.b!),
    read = outcome(row, result.stat_directions);
  const deltas = row.cases.map((c) => {
    const a = caseValue(c, "a", row.key),
      b = caseValue(c, "b", row.key);
    return a === null || b === null ? null : b - a;
  });
  const fixed = deltas.every((v) => v === deltas[0]);
  if (read === "partial")
    return <strong className="cmp-context">{t("cmpPartialValue")}</strong>;
  if (read === "tie")
    return (
      <span className="cmp-equal">
        {t("cmpTie")}
        {row.different && <small>{t("fcSourceChanged")}</small>}
      </span>
    );
  if (read === "quantity") return <span>{t("cmpAmountOnly")}</span>;
  if (read === "varies")
    return <strong className="cmp-context">{t("fcByProfile")}</strong>;
  const side = read.startsWith("a") ? "a" : "b";
  return (
    <strong className="cmp-advantage">
      {read.endsWith("OrTie")
        ? tf("cmpWinOrTie", { name: names[side] })
        : fixed && deltas[0] !== null
          ? tf("fcAdvantageMargin", {
              name: names[side],
              amount: valueText(Math.abs(deltas[0]), row.key, true).replace(
                /^\+/,
                "",
              ),
            })
          : tf("fcLeadsEveryProfile", { name: names[side] })}
    </strong>
  );
}
function Sources({
  entry,
  item,
  row,
  result,
}: {
  entry: Case["a"];
  item: NonNullable<ComparisonResponse["a"]>;
  row: BoardRow;
  result: ComparisonResponse;
}) {
  return (
    <>
      {" "}
      {entry?.parts.map((p) => (
        <div key={p.ref} className="fc-source">
          <span>
            {p.provider} · {t(origins[p.origin])}
          </span>
          <strong>{valueText(p.value, row.key, true)}</strong>
          <Disclosure label={t("cmpRules")}>
            <FactParts
              item={item}
              labels={result.stat_labels}
              fact={{
                key: row.key,
                value: p.value,
                parts: [p],
              }}
            />
          </Disclosure>
        </div>
      ))}
      {entry?.pending.map((p) => (
        <div className="fc-source" key={p.ref}>
          <span>
            {p.provider} · {t("cmpRecordedOnly")}
          </span>
          <small>{p.reasons.map(reasonText).join(" · ")}</small>
          <Disclosure label={t("cmpRules")}>
            <SourceRules
              source={p.source}
              item={item}
              labels={result.stat_labels}
            />
          </Disclosure>
        </div>
      ))}
    </>
  );
}

function rosterValues(groups: RosterGroup[]) {
  const counts = new Map<number | null, number>();
  for (const group of groups)
    counts.set(
      group.value,
      (counts.get(group.value) ?? 0) + group.members.length,
    );
  return [...counts].sort(([a], [b]) => (b ?? -Infinity) - (a ?? -Infinity));
}
function RosterCell({
  groups,
  stat,
}: {
  groups: RosterGroup[];
  stat: NumericKey;
}) {
  const total = groups.reduce((count, g) => count + g.members.length, 0);
  if (!total) return <>—</>;
  return (
    <>
      {rosterValues(groups).map(([value, count]) => (
        <div key={String(value)}>
          {valueText(value, stat)}{" "}
          <small>{tf("fcMemberCount", { count, total })}</small>
        </div>
      ))}
    </>
  );
}
function RosterReading({
  row,
  result,
}: {
  row: BoardRow;
  result: ComparisonResponse;
}) {
  const { a, b, differentOpponents } = row.roster!;
  if (!a.length || !b.length) return <>{t("fcNoReceivers")}</>;
  if (differentOpponents) return <>{t("fcDifferentOpponent")}</>;
  const partial = [...a, ...b].some(
    (g) => g.incomplete || g.entry?.pending.length,
  );
  const left = rosterValues(a),
    right = rosterValues(b);
  if (left.length !== 1 || right.length !== 1)
    return (
      <>
        {t("fcVariesByMember")}
        {partial && <small>{t("cmpPartialValue")}</small>}
      </>
    );
  const av = left[0][0],
    bv = right[0][0];
  if (av === null || bv === null)
    return <>{t(partial ? "cmpPartialValue" : "cmpAmountOnly")}</>;
  if (partial)
    return (
      <>
        {t("cmpPartialValue")}
        {row.key.operation !== "MULTIPLY_CURRENT" && (
          <small>
            {t("fcSubtotalDelta")} · {valueText(bv - av, row.key, true)}
          </small>
        )}
      </>
    );
  return (
    <Reading
      row={{
        ...row,
        cases: [
          { a: a[0].entry, b: b[0].entry, witnesses: [], partial: false },
        ],
      }}
      result={result}
    />
  );
}
function RosterBreakdown({
  row,
  result,
}: {
  row: BoardRow;
  result: ComparisonResponse;
}) {
  const names = pairNames(result.a!, result.b!);
  return (
    <div className="fc-breakdown">
      <BasisHelp id={row.key.stat_id} />
      <div className="comparison-columns">
        {(["a", "b"] as const).map((side) => (
          <section key={side}>
            <b>{names[side]}</b>
            {row.roster![side].map((group) => (
              <section key={group.members[0].member_id} className="fc-case">
                <strong>{valueText(group.value, row.key)}</strong>
                <ul>
                  {group.members.map((m) => (
                    <li key={m.member_id}>
                      {m.name} · {traitLabel(m.profile.nature)}
                      {m.role && " · " + traitLabel(m.role)}
                      {row.key.recipient !== "allies" &&
                        m.profile.opponent &&
                        " · " +
                          t("fcOpponent") +
                          " · " +
                          [
                            m.profile.opponent.nature,
                            m.profile.opponent.role,
                            m.profile.opponent.gender,
                          ]
                            .filter((x): x is string => !!x)
                            .map(traitLabel)
                            .join(" / ")}
                    </li>
                  ))}
                </ul>
                {group.incomplete && <small>{t("fcMissingSources")}</small>}
                <Sources
                  entry={group.entry}
                  item={result[side]!}
                  row={row}
                  result={result}
                />
              </section>
            ))}
          </section>
        ))}
      </div>
    </div>
  );
}
function Breakdown({
  row,
  result,
  members,
}: {
  row: BoardRow;
  result: ComparisonResponse;
  members: boolean;
}) {
  const names = pairNames(result.a!, result.b!);
  return (
    <div className="fc-breakdown">
      <BasisHelp id={row.key.stat_id} />
      <ComparisonPagination
        items={row.cases}
        reset={row.id}
        size={6}
        label={t("cmpCoverageCases")}
      >
        {(page) =>
          page.map((c) => {
            const a = caseValue(c, "a", row.key),
              b = caseValue(c, "b", row.key);
            return (
              <section className="fc-case" key={row.cases.indexOf(c)}>
                {!members && (
                  <Profiles
                    c={c}
                    names={result.formation?.coverage?.recipient_names}
                  />
                )}
                {c.opponentMismatch && (
                  <small>{t("fcDifferentOpponent")}</small>
                )}
                <small>
                  {c.partial
                    ? t("fcNoFullDelta")
                    : t("fcDeltaBA") +
                      " · " +
                      valueText(
                        a !== null && b !== null ? b - a : null,
                        row.key,
                        true,
                      )}
                </small>
                <div className="comparison-columns">
                  {(["a", "b"] as const).map((side) => {
                    const entry = c[side],
                      item = result[side]!;
                    return (
                      <section key={side}>
                        <b>
                          {names[side]} ·{" "}
                          {valueText(caseValue(c, side, row.key), row.key)}
                        </b>
                        <Sources
                          entry={entry}
                          item={item}
                          row={row}
                          result={result}
                        />
                      </section>
                    );
                  })}
                </div>
              </section>
            );
          })
        }
      </ComparisonPagination>
    </div>
  );
}

export function FormationBoard({
  result,
  members,
  only,
}: {
  result: ComparisonResponse;
  members?: { a: number; b: number };
  only: boolean;
}) {
  const { state, update, owners } = usePlayerTableSettings();
  const [facet, setFacet] = useState<Facet>("all");
  const [detail, setDetail] = useState<string>();
  const [explore, setExplore] = useState(false);
  const [profile, setProfile] = useState({
    nature: "",
    role: "",
    opponentRole: "",
  });
  const { mode, theme, damageLayers, layersOnly } = state;
  const a = result.a!,
    b = result.b!,
    names = pairNames(a, b);
  const rows = useMemo(
    () =>
      formationRows(
        a,
        b,
        result.formation!,
        {
          individual: mode === "individual",
          layers: damageLayers,
          layersOnly,
          theme,
          facet,
          profile: explore ? profile : undefined,
        },
        members,
      ),
    [
      a,
      b,
      result.formation,
      mode,
      theme,
      damageLayers,
      layersOnly,
      facet,
      profile,
      explore,
      members?.a,
      members?.b,
    ],
  );
  const bucket = JSON.stringify([
    "formation",
    members
      ? [owners[0] + members.a, owners[1] + members.b].sort()
      : explore
        ? "profiles"
        : "team",
    mode,
    mode === "accumulated" && damageLayers,
  ]);
  const hidden = state.hidden[bucket] ?? new Set<string>();
  const hide = (ids: ReadonlySet<string>) =>
    update({ hidden: { ...state.hidden, [bucket]: ids } });
  const shown = rows.filter((r) => (!only || r.different) && !hidden.has(r.id));
  const reset = JSON.stringify([
    bucket,
    theme,
    facet,
    profile,
    layersOnly,
    only,
  ]);
  const title = (row: BoardRow) =>
    layers[row.key.stat_id]
      ? t(layers[row.key.stat_id])
      : statName(row.key.stat_id, result.stat_labels);
  const memberName = (side: "a" | "b") =>
    (result[side]!.metadata.members as FormationVisualMember[]).find(
      (m) => m.member_id === members?.[side],
    )?.name;
  return (
    <section className="cmp-board fc-board">
      {!members && (
        <div className="cmp-scope">
          <div role="group" aria-label={t("cmpRecipient")}>
            <button aria-pressed={!explore} onClick={() => setExplore(false)}>
              {t("fcConfiguredTeam")}
            </button>
            <button aria-pressed={explore} onClick={() => setExplore(true)}>
              {t("fcByProfile")}
            </button>
          </div>
        </div>
      )}
      <p>
        {t(
          members
            ? "fcReceivedHelp"
            : explore
              ? "fcSharedHelp"
              : "fcConfiguredHelp",
        )}
      </p>
      <div className="cmp-scope">
        <div role="group" aria-label={t("cmpMode")}>
          {(["individual", "accumulated"] as const).map((m) => (
            <button
              key={m}
              aria-pressed={mode === m}
              onClick={() => update({ mode: m })}
            >
              {t(m === "individual" ? "cmpIndividual" : "cmpAccumulated")}
            </button>
          ))}
        </div>
        {mode === "accumulated" && (
          <label>
            <input
              type="checkbox"
              checked={damageLayers}
              onChange={(e) => update({ damageLayers: e.target.checked })}
            />
            {t("fcGroupLayers")}
          </label>
        )}
        {mode === "accumulated" && damageLayers && (
          <label>
            <input
              type="checkbox"
              checked={layersOnly}
              onChange={(e) => update({ layersOnly: e.target.checked })}
            />
            {t("cmpOnlyLayers")}
          </label>
        )}
      </div>
      <div className="fc-filters">
        <label>
          {t("cmpTheme")}{" "}
          <select
            value={theme}
            onChange={(e) =>
              update({ theme: e.target.value as keyof typeof themes })
            }
          >
            {Object.entries(themes).map(([k, v]) => (
              <option key={k} value={k}>
                {t(v)}
              </option>
            ))}
          </select>
        </label>
        <label>
          {t(members ? "cmpSource" : "cmpRecipient")}{" "}
          <select
            value={facet}
            onChange={(e) => setFacet(e.target.value as Facet)}
          >
            <option value="all">
              {t(members ? "fcAllOrigins" : "cmpAllTargets")}
            </option>
            {(
              (members
                ? ["exclusive", "aura", "teammates", "enemy"]
                : ["allies", "enemy"]) as Origin[]
            ).map((k) => (
              <option key={k} value={k}>
                {t(origins[k])}
              </option>
            ))}
          </select>
        </label>
        {hidden.size > 0 && (
          <button onClick={() => hide(new Set())}>
            {tf("cmpRestoreHidden", { n: hidden.size })}
          </button>
        )}
      </div>
      {!members && explore && (
        <div className="fc-filters">
          {(["nature", "role", "opponentRole"] as const).map((k) => (
            <label key={k}>
              {k === "nature"
                ? t("cmpNature")
                : k === "role"
                  ? t("fcRole")
                  : t("fcOpponent") + " · " + t("fcRole")}
              <select
                value={profile[k]}
                onChange={(e) =>
                  setProfile({ ...profile, [k]: e.target.value })
                }
              >
                <option value="">{t("cmpAllTargets")}</option>
                {(k === "nature"
                  ? ["FIRE", "WATER", "EARTH", "WIND", "THUNDER", "NONE"]
                  : ["VANGUARD", "ASSAULTER", "SUPPORT"]
                ).map((v) => (
                  <option key={v} value={v}>
                    {traitLabel(v)}
                  </option>
                ))}
              </select>
            </label>
          ))}
        </div>
      )}
      {!a.formation!.complete || !b.formation!.complete ? (
        <p role="status">{t("fcMissingSources")}</p>
      ) : null}
      {!members && explore && !result.formation?.coverage ? (
        <p>{t("fcMissingCoverage")}</p>
      ) : !shown.length ? (
        <p>{t("cmpFilteredEmpty")}</p>
      ) : (
        <ComparisonPagination
          items={shown}
          reset={reset}
          label={t(members ? "fcMembers" : "fcTeam")}
        >
          {(page) => (
            <div className="table-scroll">
              <table className="cmp-quick-table fc-table">
                <thead>
                  <tr>
                    <th>{t("cmpStat")}</th>
                    {(["a", "b"] as const).map((s) => (
                      <th key={s}>
                        {names[s]}
                        {members && <small>{memberName(s)}</small>}
                      </th>
                    ))}
                    <th>{t("cmpDifference")}</th>
                    <th>
                      <span className="cmp-sr">{t("cmpActions")}</span>
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {page.map((r) => {
                    const label = title(r),
                      open = detail === r.id;
                    const example = (
                      r.roster
                        ? [...r.roster.a, ...r.roster.b].map((g) => g.entry)
                        : r.cases.flatMap((c) => [c.a, c.b])
                    ).find((e) => e?.parts.length || e?.pending.length);
                    const src = example?.parts[0] ?? example?.pending[0];
                    return (
                      <Fragment key={r.id}>
                        <tr>
                          <th scope="row">
                            <button
                              className="cmp-read"
                              aria-expanded={open}
                              onClick={() => setDetail(open ? undefined : r.id)}
                            >
                              {label} {open ? "▴" : "▾"}
                            </button>
                            <small>
                              {mode === "individual" && src
                                ? src.provider + " · "
                                : ""}
                              {t(
                                r.key.recipient === "layer"
                                  ? "cmpDamageLayers"
                                  : r.key.recipient === "enemy"
                                    ? "cmpEnemies"
                                    : members
                                      ? "cmpReceivedTotal"
                                      : "cmpAllies",
                              )}
                            </small>
                          </th>
                          {(["a", "b"] as const).map((s) => (
                            <td key={s}>
                              {r.roster ? (
                                <RosterCell groups={r.roster[s]} stat={r.key} />
                              ) : (
                                cellText(r, s)
                              )}
                            </td>
                          ))}
                          <td>
                            {r.roster ? (
                              <RosterReading row={r} result={result} />
                            ) : (
                              <Reading row={r} result={result} />
                            )}
                            {r.cases.length > 1 && (
                              <small>
                                {t("cmpCoverageCases")} · {r.cases.length}
                              </small>
                            )}
                          </td>
                          <td>
                            <button
                              className="cmp-read"
                              aria-label={tf("cmpHideRow", { row: label })}
                              onClick={() => hide(new Set([...hidden, r.id]))}
                            >
                              ×
                            </button>
                          </td>
                        </tr>
                        {open && (
                          <tr>
                            <td colSpan={5}>
                              {r.roster ? (
                                <RosterBreakdown row={r} result={result} />
                              ) : (
                                <Breakdown
                                  row={r}
                                  result={result}
                                  members={!!members}
                                />
                              )}
                            </td>
                          </tr>
                        )}
                      </Fragment>
                    );
                  })}
                </tbody>
              </table>
            </div>
          )}
        </ComparisonPagination>
      )}
    </section>
  );
}
