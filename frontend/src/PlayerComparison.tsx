import { useLayoutEffect, useMemo, useRef, useState } from "react";
import { t, tf, locale, type MessageKey } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { Modal } from "./SavedDialogs";
import { ComparisonPagination } from "./ComparisonPagination";
import { layerSummary } from "./playerLayerSummary";
import { DetailsPopover } from "./ItemDetailsPopover";
import {
  usePlayerTableSettings,
  type TableMode as Mode,
} from "./playerTableSettings";
import {
  matchesTheme,
  tableRows,
  type RecordedPair,
  type StatTheme,
  type TableEntry,
} from "./playerStatThemes";
import {
  scenarioVerdict,
  singleScenario,
  summarizeScenarios,
  type ScenarioGroup,
} from "./playerScenarioSummary";
import {
  pairNames,
  quantity,
  recordedBonusEffects,
} from "./comparisonPresentation";
import type {
  ComparisonItem,
  Differences,
  PlayerPredicate,
  PlayerRow,
  PlayerTerm,
  PlayerViews,
  RecordedGrant,
} from "./comparisonApi";

const themes = {
  all: "cmpThemeAll",
  offense: "cmpThemeOffense",
  defense: "cmpThemeDefense",
  control: "cmpThemeControl",
  utility: "cmpThemeUtility",
} as const;
const modes = {
  individual: "cmpIndividual",
  accumulated: "cmpAccumulated",
} as const;
const scopes = {
  ALL: "cmpAllTargets",
  OWN: "cmpSelf",
  ALLIES: "cmpAllies",
  ENEMIES: "cmpEnemies",
} as const;
const layers: Record<string, MessageKey> = {
  "basis:DAMAGE_AVOID_DEFENSE": "cmpImpactDefense",
  "basis:DAMAGE_AVOID_OFFENSE": "cmpImpactOffense",
  "basis:FINAL_DAMAGE_DEFENSE": "cmpFinalDefense",
  "basis:FINAL_DAMAGE_OFFENSE": "cmpFinalOffense",
};
const sides = ["a", "b"] as const;
const noGrants: [RecordedGrant[], RecordedGrant[]] = [[], []];
const readable = (s: string) =>
  displayLabel(
    s
      .replaceAll("_", " ")
      .toLowerCase()
      .replace(/(^|\s)\S/g, (c) => c.toUpperCase()),
  );
function traitList(values: string[]) {
  return values
    .map((v) => (locale === "es" ? displayLabel(v) : readable(v)))
    .join(", ");
}
function predicate(p: PlayerPredicate) {
  const s = p.target;
  return [
    s.roles,
    s.natures,
    s.genders,
    s.combat_types,
    s.character_ids,
    s.character_group_ids,
  ]
    .filter((v): v is string[] => !!v?.length)
    .map(traitList)
    .concat(
      s.is_main_character == null
        ? []
        : [
            displayLabel(
              s.is_main_character ? "Main character" : "Not main character",
            ),
          ],
    )
    .join(" · ");
}
function qualifiedContext(row: PlayerRow) {
  const pieces = (list: PlayerPredicate[], excluded: boolean) =>
    list.flatMap((p) => {
      const name = predicate(p);
      if (!name) return [];
      const group = excluded ? tf("cmpExceptGroup", { group: name }) : name;
      return [
        p.opponent && row.audience !== "ENEMIES"
          ? tf("cmpAgainst", { group })
          : group,
      ];
    });
  return [
    ...pieces(row.context.included, false),
    ...pieces(row.context.excluded, true),
  ].join(" · ");
}
function targetLabel(term: PlayerTerm) {
  const t0 = term.target;
  if (t0.selection === "ALL" && t0.quantity == null && t0.ranking_key == null) {
    const audience =
      t0.side === "SELF"
        ? t("cmpSelf")
        : t0.side === "ENEMY"
          ? t("cmpEnemies")
          : t(t0.include_self ? "cmpAllAllies" : "cmpOtherAllies");
    return [audience, predicate({ target: t0, opponent: false })]
      .filter(Boolean)
      .join(" · ");
  }
  return displayLabel(String(term.source.target_label ?? t0.side));
}
type Entry = { group: ScenarioGroup; row: PlayerRow };
function pairGrants(grants: [RecordedGrant[], RecordedGrant[]]) {
  const rows: RecordedPair[] = grants[0].map((a) => ({ a }));
  for (const b of grants[1]) {
    const match = rows.find(
      (r) =>
        !r.b &&
        r.a?.stat === b.stat &&
        r.a.rank_stat === b.rank_stat &&
        r.a.highest === b.highest,
    );
    if (match) match.b = b;
    else rows.push({ b });
  }
  return rows;
}
function label(stat: string, labels: Record<string, string>) {
  return layers[stat]
    ? t(layers[stat])
    : displayLabel(labels[stat] ?? readable(stat.replace(/^stat:/, "")));
}
function amount(v: number | null, op: string, impact: boolean, delta = false) {
  if (v === null) return "—";
  return impact
    ? new Intl.NumberFormat(locale, { maximumFractionDigits: 6 }).format(v) +
        " " +
        t("cmpNominalUnit")
    : quantity(v, op, delta);
}
function scopeLabel(
  row: PlayerRow,
  mode: Mode,
  views: PlayerViews,
  ninja: boolean,
  audience: ScenarioGroup["audience"] = row.audience,
  includeContext = true,
) {
  if (mode === "individual") {
    const term = views.a[row.a.parts[0]] ?? views.b[row.b.parts[0]];
    return term ? targetLabel(term) : "";
  }
  const ctx = qualifiedContext(row);
  const rolesOnly =
    row.audience === "ENEMIES" &&
    row.context.roles.length > 0 &&
    [...row.context.included, ...row.context.excluded].every((p) => {
      const target = { ...p.target, roles: [] };
      return !predicate({ ...p, target });
    });
  return [
    t(
      audience === "TEAM"
        ? "cmpAllAllies"
        : row.audience === "OWN" && !ninja
          ? "cmpWearer"
          : row.audience === "ALLIES"
            ? "cmpOtherAllies"
            : scopes[row.audience],
    ),
    includeContext && (rolesOnly ? traitList(row.context.roles) : ctx),
  ]
    .filter(Boolean)
    .join(" · ");
}
function conclusion(
  row: PlayerRow,
  names: ReturnType<typeof pairNames>,
  impact: boolean,
) {
  if (row.outcome === "UNKNOWN")
    return t(row.context.proof_limited ? "cmpProofLimit" : "cmpUnknown");
  if (row.outcome === "TIE") return t("cmpTie");
  if (row.operation === "MULTIPLY_CURRENT") return t("cmpFactors");
  if (row.a.value === null || row.b.value === null) return t("cmpAmountOnly");
  const diff = row.b.value - row.a.value;
  if (row.outcome === "QUANTITY")
    return tf("cmpSigned", {
      name: names.b,
      value: amount(diff, row.operation, impact, true),
    });
  const magnitude = amount(Math.abs(diff), row.operation, impact, true).replace(
    /^\+/,
    "",
  );
  const winner = row.outcome === "A" ? "a" : "b";
  const other = winner === "a" ? "b" : "a";
  const strongerReduction =
    row.audience === "ENEMIES" &&
    row[winner].value! < row[other].value! &&
    row[other].value! <= 0;
  return tf(strongerReduction ? "cmpGreaterReduction" : "cmpGreater", {
    name: names[winner],
    amount: magnitude,
  });
}

function varyingContext(group: ScenarioGroup) {
  const traits = new Set<string>();
  for (const r of group.cases) {
    for (const p of [...r.context.included, ...r.context.excluded]) {
      const s = p.target;
      for (const key of [
        "roles",
        "natures",
        "genders",
        "combat_types",
        "character_ids",
        "character_group_ids",
      ] as const)
        if (s[key]?.length) traits.add(key);
      if (s.is_main_character != null) traits.add("main");
      if (p.opponent && group.audience !== "ENEMIES") traits.add("opponent");
    }
  }
  if (traits.size === 1 && traits.has("natures")) return t("cmpByNature");
  if (traits.size === 1 && traits.has("roles")) return t("cmpByRole");
  return t("cmpByCase");
}
function alternatives(cases: PlayerRow[], side: "a" | "b", impact: boolean) {
  const values = [...new Set(cases.flatMap((r) => r[side].value ?? []))].sort(
    (a, b) => a - b,
  );
  const op = cases[0].operation;
  if (values.length <= 1) return amount(values[0] ?? null, op, impact);
  if (values.length > 3)
    return tf("cmpDistinctValues", {
      n: values.length,
      min: amount(values[0], op, impact),
      max: amount(values[values.length - 1], op, impact),
    });
  const numeric = new Intl.NumberFormat(locale, { maximumFractionDigits: 6 });
  return new Intl.ListFormat(locale, { type: "disjunction" }).format(
    values.map((v, i) =>
      i === values.length - 1 ? amount(v, op, impact) : numeric.format(v),
    ),
  );
}
function groupReading(
  group: ScenarioGroup,
  names: ReturnType<typeof pairNames>,
  impact: boolean,
) {
  const r = group.cases[0];
  if (group.cases.length === 1)
    return { outcome: r.outcome, text: conclusion(r, names, impact) };
  const outcome = scenarioVerdict(group);
  if (
    group.coverage.length === group.cases.length &&
    group.cases.every(
      (c) =>
        c.a.value === r.a.value &&
        c.b.value === r.b.value &&
        c.outcome === outcome,
    ) &&
    outcome !== "UNKNOWN"
  )
    return { outcome, text: conclusion(r, names, impact) };
  switch (outcome) {
    case "A":
    case "B":
    case "A_OR_TIE":
    case "B_OR_TIE": {
      const side = outcome === "A" || outcome === "A_OR_TIE" ? "a" : "b";
      return {
        outcome,
        text: tf(
          outcome.endsWith("_OR_TIE") ? "cmpWinOrTie" : "cmpWinsEveryCase",
          { name: names[side] },
        ),
      };
    }
    case "TIE":
      return { outcome, text: t("cmpTie") };
    case "UNKNOWN":
      return { outcome, text: t("cmpCasesUnresolved") };
    case "QUANTITY":
      return { outcome, text: t("cmpAmountOnly") };
    case "CROSSED":
      return { outcome, text: t("cmpDependsOnCase") };
  }
}

export function PlayerComparison({
  views,
  a,
  b,
  d,
  labels,
  grants = noGrants,
  pageSize = 8,
}: {
  views: PlayerViews;
  a: ComparisonItem;
  b: ComparisonItem;
  d: Differences;
  labels: Record<string, string>;
  grants?: [RecordedGrant[], RecordedGrant[]];
  pageSize?: number;
}) {
  const { state, update, owners } = usePlayerTableSettings();
  const { mode, scope, potential, only, theme, layersOnly } = state;
  const board = useRef<HTMLElement>(null);
  const nextFocus = useRef<number | null>(null);
  const [detail, setDetail] = useState<Entry>();
  const [grantDetail, setGrantDetail] = useState<RecordedPair>();
  const names = pairNames(a, b),
    items = { a, b },
    ninja = a.domain === "NINJA",
    damageLayers = mode === "accumulated" && state.damageLayers;
  const policy = potential && ninja;
  const bucket =
    mode +
    (damageLayers ? "/layers" : "") +
    (policy && mode !== "individual" ? "/potential" : "");
  const hidden = state.hidden[bucket] ?? new Set<string>();
  function clearHidden() {
    update({ hidden: { ...state.hidden, [bucket]: new Set() } });
    board.current?.querySelector<HTMLSelectElement>(".cmp-theme")?.focus();
  }
  function resetView() {
    update({
      theme: "all",
      scope: "ALL",
      only: false,
      ...(damageLayers ? { layersOnly: false } : {}),
      hidden: { ...state.hidden, [bucket]: new Set() },
    });
    board.current?.querySelector<HTMLSelectElement>(".cmp-theme")?.focus();
  }
  function hide(id: string, position: number) {
    nextFocus.current = position;
    update({ hidden: { ...state.hidden, [bucket]: new Set([...hidden, id]) } });
  }
  useLayoutEffect(() => {
    if (nextFocus.current === null) return;
    const buttons =
      board.current?.querySelectorAll<HTMLButtonElement>(".cmp-hide");
    const next = buttons?.[Math.min(nextFocus.current, buttons.length - 1)];
    (
      next ?? board.current?.querySelector<HTMLButtonElement>(".cmp-restore")
    )?.focus();
    nextFocus.current = null;
  });
  const pool =
    mode === "individual"
      ? views.individual
      : policy
        ? views.potential
        : views.captured;
  const mixed = useMemo(
    () =>
      damageLayers
        ? layerSummary(
            pool,
            policy ? views.impact_potential : views.impact_captured,
            (policy ? views.potential_links : views.captured_links) ?? [],
            scope,
            layersOnly,
          )
        : undefined,
    [damageLayers, pool, views, policy, scope, layersOnly],
  );
  const summary = useMemo(
    () =>
      mode === "individual"
        ? {
            rows: pool
              .filter((r) => scope === "ALL" || r.audience === scope)
              .map(singleScenario),
            empty: [],
          }
        : (mixed ?? summarizeScenarios(pool, scope, false)),
    [mode, pool, scope, mixed],
  );
  const identifiedRows = useMemo(() => {
    const rows: TableEntry[] = [...summary.rows];
    if (mode === "individual" && (scope === "ALL" || scope === "ALLIES")) {
      rows.push(...pairGrants(grants));
      rows.sort((a, b) =>
        ("cases" in a ? a.cases[0].stat : (a.a ?? a.b)!.stat).localeCompare(
          "cases" in b ? b.cases[0].stat : (b.a ?? b.b)!.stat,
        ),
      );
    }
    return tableRows(rows, views, owners);
  }, [summary, mode, scope, grants, views, owners]);
  const visible = identifiedRows
    .filter((r) => matchesTheme(r.stat, r.enemy, theme))
    .filter(
      ({ entry }) =>
        !only ||
        ("cases" in entry
          ? scenarioVerdict(entry) !== "TIE"
          : !entry.a || !entry.b || entry.a.value !== entry.b.value),
    )
    .filter((r) => !hidden.has(r.id));
  const filtersActive =
    theme !== "all" || scope !== "ALL" || only || (damageLayers && layersOnly);
  const filtered = filtersActive || hidden.size > 0;
  function hideButton(
    id: string,
    name: string,
    target: string,
    position: number,
  ) {
    const text = tf("cmpHideRow", {
      row: [name, target].filter(Boolean).join(" · "),
    });
    return (
      <button
        type="button"
        className="cmp-hide"
        aria-label={text}
        title={text}
        onClick={() => hide(id, position)}
      >
        <svg
          aria-hidden="true"
          viewBox="0 0 24 24"
          width="15"
          height="15"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.7"
        >
          <path d="M2 12s3.7-7 10-7 10 7 10 7-3.7 7-10 7S2 12 2 12Z" />
          <circle cx="12" cy="12" r="3" />
        </svg>
      </button>
    );
  }
  const rankedTarget = (g: RecordedGrant) =>
    tf(g.highest ? "cmpHighestAlly" : "cmpLowestAlly", {
      stat: label(g.rank_stat, labels),
    });
  const row = detail?.row;
  const related = row && mixed ? mixed.related(row) : [];
  const partialLayers =
    mixed?.partial.filter(
      (g) =>
        matchesTheme(g.cases[0].stat, false, theme) &&
        (!only || scenarioVerdict(g) !== "TIE"),
    ) ?? [];
  const openGroup = (group: ScenarioGroup) =>
    setDetail({ group, row: group.cases[0] });
  const evidence = sides.map((s) => {
    const docs = items[s].documentary
      .map((doc) => doc.note)
      .filter(
        (v): v is string =>
          !!v && !grants[s === "a" ? 0 : 1].some((g) => g.text === v),
      );
    const bonuses = d.bonuses.flatMap((r) =>
      r[s]
        ? recordedBonusEffects(r[s]!)
            .filter((b) => b.unregistered)
            .map((b) => b.text)
        : [],
    );
    return [...new Set([...docs, ...bonuses])];
  });
  const additions =
    mode !== "accumulated"
      ? []
      : views.individual.filter((r) => {
          const terms = [
            ...r.a.parts.map((i) => views.a[i]),
            ...r.b.parts.map((i) => views.b[i]),
          ];
          return terms.some(
            (v) =>
              v.conditional ||
              !v.supported ||
              v.operation === "MULTIPLY_CURRENT" ||
              (v.stacking && v.stacking !== "ADDITIVE"),
          );
        });
  return (
    <section ref={board} className="cmp-board cmp-passives">
      <div className="cmp-stat-heading">
        <div className="cmp-help-heading">
          <h3>{t("cmpOnlyStat")}</h3>
          <DetailsPopover
            label={t(ninja ? "cmpTableHelp" : "cmpModeHelp")}
            className="cmp-help-trigger"
            panelClassName="cmp-table-help"
            panelSize={{ width: 330, height: 275 }}
            content={
              <dl>
                {(Object.keys(modes) as Mode[]).map((m) => (
                  <div key={m}>
                    <dt>{t(modes[m])}</dt>
                    <dd>
                      {t(
                        (
                          {
                            individual: "cmpIndividualHelp",
                            accumulated: "cmpAccumulatedHelp",
                          } as const
                        )[m],
                      )}
                    </dd>
                  </div>
                ))}
                <div>
                  <dt>{t("cmpDamageLayers")}</dt>
                  <dd>{t("cmpLayerReadingHelp")}</dd>
                </div>
                {ninja && (
                  <>
                    <div>
                      <dt>{t("cmpCapturedPolicy")}</dt>
                      <dd>{t("cmpAsConfiguredHelp")}</dd>
                    </div>
                    <div>
                      <dt>{t("cmpPotentialPolicy")}</dt>
                      <dd>{t("cmpRequirementsHelp")}</dd>
                    </div>
                  </>
                )}
              </dl>
            }
          >
            <span aria-hidden="true">?</span>
          </DetailsPopover>
        </div>
        <label>
          <input
            type="checkbox"
            checked={only}
            onChange={(e) => update({ only: e.target.checked })}
          />
          {t("cmpOnly")}
        </label>
      </div>
      <div className="cmp-mode-bar">
        <div className="cmp-scope" role="group" aria-label={t("cmpMode")}>
          {(Object.keys(modes) as Mode[]).map((m) => (
            <button
              key={m}
              aria-pressed={mode === m}
              onClick={() => update({ mode: m })}
            >
              {t(modes[m])}
            </button>
          ))}
        </div>
        {mode === "accumulated" && (
          <select
            aria-label={t("cmpReading")}
            value={damageLayers ? "layers" : "stats"}
            onChange={(e) =>
              update({ damageLayers: e.target.value === "layers" })
            }
          >
            <option value="stats">{t("cmpStats")}</option>
            <option value="layers">{t("cmpDamageLayers")}</option>
          </select>
        )}
        {mode !== "individual" && ninja && (
          <select
            aria-label={t("cmpNaturePolicy")}
            value={policy ? "potential" : "captured"}
            onChange={(e) =>
              update({ potential: e.target.value === "potential" })
            }
          >
            <option value="captured">{t("cmpCapturedPolicy")}</option>
            <option value="potential">{t("cmpPotentialPolicy")}</option>
          </select>
        )}
      </div>
      <div className="cmp-table-filters">
        <div className="cmp-scope" role="group" aria-label={t("cmpRecipient")}>
          {(Object.keys(scopes) as (keyof typeof scopes)[]).map((s) => (
            <button
              key={s}
              aria-pressed={scope === s}
              onClick={() => update({ scope: s })}
            >
              {t(
                s === "OWN" && !ninja
                  ? "cmpWearer"
                  : s === "ALLIES" && mode !== "individual"
                    ? "cmpOtherAllies"
                    : scopes[s],
              )}
            </button>
          ))}
        </div>
        {damageLayers && (
          <label className="cmp-theme-label">
            <input
              type="checkbox"
              checked={layersOnly && scope !== "ENEMIES"}
              disabled={scope === "ENEMIES"}
              onChange={(e) => update({ layersOnly: e.target.checked })}
            />
            {t("cmpOnlyLayers")}
          </label>
        )}
        <label className="cmp-theme-label">
          {t("cmpTheme")}{" "}
          <select
            className="cmp-theme"
            value={theme}
            onChange={(e) => update({ theme: e.target.value as StatTheme })}
          >
            {(Object.keys(themes) as StatTheme[]).map((v) => (
              <option key={v} value={v}>
                {t(themes[v])}
              </option>
            ))}
          </select>
        </label>
        {filtered && (
          <div className="cmp-table-reset">
            {hidden.size > 0 && (
              <button
                type="button"
                className="cmp-restore"
                onClick={clearHidden}
              >
                {tf("cmpRestoreHidden", { n: hidden.size })}
              </button>
            )}
            {filtersActive && (
              <button type="button" onClick={resetView}>
                {t("cmpResetView")}
              </button>
            )}
          </div>
        )}
      </div>
      {mode !== "individual" && policy && <small>{t("cmpPerStat")}</small>}
      {mode !== "individual" &&
        ninja &&
        !policy &&
        (scope === "ALL" || scope === "ALLIES") &&
        (damageLayers
          ? (policy ? views.impact_potential : views.impact_captured).concat(
              pool,
            )
          : pool
        ).some(
          (r) =>
            r.audience === "ALLIES" &&
            [...r.context.included, ...r.context.excluded].some(
              (p) => !p.opponent && p.target.natures.length,
            ),
        ) && <small>{t("cmpCapturedRecipients")}</small>}
      {damageLayers && (
        <small>
          {t(scope === "ENEMIES" ? "cmpEnemyLayerHint" : "cmpLayerHint")}
        </small>
      )}
      {visible.length ? (
        <ComparisonPagination
          reset={[
            mode,
            damageLayers,
            damageLayers && layersOnly,
            scope,
            only,
            theme,
            policy,
            a.selection.captured_at,
            b.selection.captured_at,
          ].join("|")}
          items={visible}
          size={pageSize}
          label={t("cmpStats")}
        >
          {(page) => (
            <table className="cmp-quick-table">
              <thead>
                <tr>
                  <th>{t("cmpStat")}</th>
                  <th>{names.a}</th>
                  <th>{names.b}</th>
                  <th>{t("cmpDifference")}</th>
                </tr>
              </thead>
              <tbody>
                {page.map(({ entry, id }, i) => {
                  if (!("cases" in entry)) {
                    const r = entry;
                    const g = (r.a ?? r.b)!;
                    return (
                      <tr key={id}>
                        <th scope="row">
                          {hideButton(
                            id,
                            label(g.stat, labels),
                            rankedTarget(g),
                            i,
                          )}
                          {label(g.stat, labels)}
                          <small>{rankedTarget(g)}</small>
                        </th>
                        {sides.map((s) => (
                          <td key={s}>
                            {r[s]
                              ? quantity(r[s]!.value, "ADD_PERCENT_POINTS")
                              : t("cmpNoMatchingRecord")}
                          </td>
                        ))}
                        <td>
                          <button
                            className="cmp-read"
                            aria-haspopup="dialog"
                            onClick={() => setGrantDetail(r)}
                          >
                            {t("cmpRecordedOnly")}
                          </button>
                        </td>
                      </tr>
                    );
                  }
                  const r = entry.cases[0],
                    impact = !!layers[r.stat],
                    name = label(r.stat, labels);
                  const { text, outcome } = groupReading(entry, names, impact);
                  const varying = entry.cases.some(
                    (c) =>
                      JSON.stringify(c.context) !== JSON.stringify(r.context),
                  );
                  const target = [
                    scopeLabel(r, mode, views, ninja, entry.audience, !varying),
                    varying && varyingContext(entry),
                  ]
                    .filter(Boolean)
                    .join(" · ");
                  const winner =
                    outcome === "A" || outcome === "A_OR_TIE"
                      ? "a"
                      : outcome === "B" || outcome === "B_OR_TIE"
                        ? "b"
                        : null;
                  const conditional =
                    mode === "individual" &&
                    sides.some((s) =>
                      r[s].parts.some((id) => views[s][id].conditional),
                    );
                  return (
                    <tr key={id}>
                      <th scope="row">
                        {hideButton(id, name, target, i)}
                        {name}
                        <small>{target}</small>
                        {conditional && <small>{t("cmpConditionals")}</small>}
                      </th>
                      {sides.map((s) => (
                        <td
                          key={s}
                          className={
                            winner === s
                              ? "cmp-win"
                              : winner
                                ? "cmp-loss"
                                : undefined
                          }
                        >
                          {alternatives(entry.cases, s, impact)}{" "}
                          {r[s].parts.length > 1 &&
                            entry.cases.every(
                              (c) =>
                                c[s].parts.length === r[s].parts.length &&
                                c[s].parts.every(
                                  (part, j) => part === r[s].parts[j],
                                ),
                            ) && (
                              <button
                                className="cmp-count"
                                aria-label={tf("cmpPartsCount", {
                                  n: r[s].parts.length,
                                })}
                                onClick={() => openGroup(entry)}
                              >
                                Σ{r[s].parts.length}
                              </button>
                            )}
                          {entry.cases.some((c) => c[s].unknown) && (
                            <small>
                              {t(
                                entry.cases.every((c) => c[s].value === null)
                                  ? "cmpUnknown"
                                  : "cmpPartialValue",
                              )}
                            </small>
                          )}
                        </td>
                      ))}
                      <td>
                        <button
                          className="cmp-read"
                          aria-haspopup="dialog"
                          aria-label={[
                            name,
                            target,
                            text,
                            t("cmpBreakdown"),
                          ].join(" · ")}
                          onClick={() => openGroup(entry)}
                        >
                          <span
                            aria-hidden="true"
                            className={winner ? "cmp-win" : ""}
                          >
                            {winner
                              ? "↑"
                              : outcome === "TIE"
                                ? "="
                                : outcome === "UNKNOWN"
                                  ? "?"
                                  : "↔"}
                          </span>{" "}
                          {text}
                        </button>
                        {entry.cases.length === 1 &&
                          r.dominance &&
                          r.outcome === r.dominance && (
                            <small>
                              {tf("cmpAtLeastRoles", {
                                name: names[r.dominance === "A" ? "a" : "b"],
                              })}
                            </small>
                          )}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </ComparisonPagination>
      ) : (
        <p role="status">
          {t(filtered ? "cmpFilteredEmpty" : "cmpNoPlayerRows")}
        </p>
      )}
      {summary.empty.length > 0 && (
        <details className="cmp-additions">
          <summary>{t("cmpEmptyCoverage")}</summary>
          {summary.empty.map((r, i) => (
            <button
              key={i}
              className="cmp-read"
              onClick={() => openGroup(singleScenario(r))}
            >
              {label(r.stat, labels)} · {scopeLabel(r, mode, views, ninja)}
            </button>
          ))}
        </details>
      )}
      {partialLayers.length > 0 && (
        <details className="cmp-additions">
          <summary>{t("cmpPartialLayers")}</summary>
          {partialLayers.map((g) => (
            <button
              className="cmp-read"
              key={g.cases[0].stat + g.audience}
              onClick={() => openGroup(g)}
            >
              {label(g.cases[0].stat, labels)} ·{" "}
              {scopeLabel(
                g.cases[0],
                "accumulated",
                views,
                ninja,
                g.audience,
                false,
              )}
            </button>
          ))}
        </details>
      )}
      {mode === "accumulated" &&
        (scope === "ALL" || scope === "ALLIES" || scope === "OWN") &&
        grants.some((g) => g.length > 0) && (
          <div className="cmp-additions">
            <h4>{t("cmpUnassigned")}</h4>
            {sides.flatMap((s, i) =>
              grants[i].map((g, j) => (
                <details key={s + j}>
                  <summary>
                    {names[s]} · {label(g.stat, labels)}{" "}
                    {g.value > 0 ? "+" : ""}
                    {quantity(g.value, "ADD_PERCENT_POINTS")} ·{" "}
                    {tf(g.highest ? "cmpHighestAlly" : "cmpLowestAlly", {
                      stat: label(g.rank_stat, labels),
                    })}
                  </summary>
                  <small>
                    {t("cmpRecordedOnly")} · {g.text}
                  </small>
                </details>
              )),
            )}
          </div>
        )}
      {(additions.length > 0 || evidence.some((e) => e.length)) && (
        <details className="cmp-additions">
          <summary>{t("cmpAdditionalDetails")}</summary>
          {additions.length > 0 && (
            <>
              <h4>{t("cmpRecipientPending")}</h4>
              <ul>
                {additions.map((r, i) => (
                  <li key={i}>
                    <button
                      className="cmp-read"
                      onClick={() => openGroup(singleScenario(r))}
                    >
                      {label(r.stat, labels)} ·{" "}
                      {scopeLabel(r, "individual", views, ninja)}
                    </button>
                  </li>
                ))}
              </ul>
            </>
          )}
          {sides.map(
            (s, i) =>
              evidence[i].length > 0 && (
                <section key={s}>
                  <h4>
                    {names[s]} · {t("cmpRecordedOnly")}
                  </h4>
                  <ul>
                    {evidence[i].map((v, j) => (
                      <li key={j}>{v}</li>
                    ))}
                  </ul>
                </section>
              ),
          )}
        </details>
      )}
      {row && (
        <Modal
          role="dialog"
          title={label(row.stat, labels) + " · " + t("cmpBreakdown")}
          onCancel={() => setDetail(undefined)}
        >
          <div className="cmp-context-body">
            <button
              className="cmp-panel-close"
              onClick={() => setDetail(undefined)}
            >
              {t("cmpClosePanel")}
            </button>
            {detail.group.coverage.length > 1 && (
              <section className="cmp-case-picker">
                <h3>{t("cmpCoverageCases")}</h3>
                {detail.group.coverage.map((c, i) => (
                  <button
                    key={i}
                    aria-pressed={row === c}
                    onClick={() => setDetail({ group: detail.group, row: c })}
                  >
                    <strong>{scopeLabel(c, mode, views, ninja)}</strong>
                    <span>
                      {names.a}{" "}
                      {amount(c.a.value, c.operation, !!layers[c.stat])} ·{" "}
                      {names.b}{" "}
                      {amount(c.b.value, c.operation, !!layers[c.stat])}
                    </span>
                    <span>{conclusion(c, names, !!layers[c.stat])}</span>
                  </button>
                ))}
              </section>
            )}
            <p>
              {scopeLabel(
                row,
                views.individual.includes(row) ? "individual" : mode,
                views,
                ninja,
              )}
            </p>
            {sides.map((s, si) => {
              const cell = row[s],
                nominal = !!layers[row.stat];
              return (
                <section key={s}>
                  <h3>{names[s]}</h3>
                  <strong>
                    {t(nominal ? "cmpLayerTotal" : "cmpReceivedTotal")} ·{" "}
                    {amount(cell.value, row.operation, nominal)}
                  </strong>
                  {cell.unknown && (
                    <p>
                      {t(
                        cell.value === null ? "cmpUnknown" : "cmpPartialValue",
                      )}
                    </p>
                  )}
                  {cell.natures.length > 0 && (
                    <p>
                      {t("cmpWitness")} ·{" "}
                      {cell.natures.length === 6
                        ? t("cmpPotentialAll")
                        : traitList(cell.natures)}
                    </p>
                  )}
                  {row.audience === "OWN" &&
                    ninja &&
                    !views.individual.includes(row) &&
                    !cell.natures.length && (
                      <p>
                        {t("cmpFixedNature")} ·{" "}
                        {traitList([
                          String(items[s].metadata.nature ?? "NONE"),
                        ])}
                      </p>
                    )}
                  <ul>
                    {cell.parts.map((index, j) => {
                      const term = views[s][index],
                        src = term.source;
                      const resolved =
                        typeof src.lineage === "string"
                          ? items[s].effect_rows[src.lineage]?.[
                              Number(src.action_index)
                            ]
                          : undefined;
                      return (
                        <li key={index}>
                          <b>
                            {amount(
                              row.component_values[si][j] ?? term.value,
                              row.operation,
                              nominal,
                            )}
                          </b>{" "}
                          · {label(term.stat, labels)}
                          {nominal && (
                            <> ({amount(term.value, term.operation, false)})</>
                          )}
                          <small>
                            {targetLabel(term)} ·{" "}
                            {displayLabel(
                              String(src.description ?? src.origin ?? ""),
                            )}
                          </small>
                          {resolved && (
                            <small>
                              {[
                                resolved.trigger,
                                resolved.condition,
                                resolved.chance,
                                resolved.duration,
                              ]
                                .filter((v) => v && v !== "—" && v !== "None")
                                .map((v) => displayLabel(v))
                                .join(" · ")}
                            </small>
                          )}
                          {term.cap && <small>{displayLabel(term.cap)}</small>}
                          {typeof src.source_text === "string" && (
                            <small>{src.source_text}</small>
                          )}
                        </li>
                      );
                    })}
                  </ul>
                  {!cell.parts.length && !cell.unknown && (
                    <small>{t("cmpNoneContributed")}</small>
                  )}
                </section>
              );
            })}
            {layers[row.stat] && <small>{t("cmpLimitsNote")}</small>}
            {related.length > 0 && (
              <section className="cmp-case-picker">
                <h3>
                  {t(
                    layers[row.stat]
                      ? "cmpOriginalComparisons"
                      : "cmpRelatedLayers",
                  )}
                </h3>
                {related.map((other, i) => (
                  <button
                    type="button"
                    key={i}
                    onClick={() => openGroup(singleScenario(other))}
                  >
                    <strong>
                      {label(other.stat, labels)} ·{" "}
                      {scopeLabel(other, "accumulated", views, ninja)}
                    </strong>
                    <span>
                      {names.a}{" "}
                      {amount(
                        other.a.value,
                        other.operation,
                        !!layers[other.stat],
                      )}{" "}
                      · {names.b}{" "}
                      {amount(
                        other.b.value,
                        other.operation,
                        !!layers[other.stat],
                      )}
                    </span>
                    <span>
                      {conclusion(other, names, !!layers[other.stat])}
                    </span>
                  </button>
                ))}
              </section>
            )}
          </div>
        </Modal>
      )}
      {grantDetail && (
        <Modal
          title={t("cmpRecordedOnly")}
          role="dialog"
          onCancel={() => setGrantDetail(undefined)}
        >
          <div className="cmp-context-body">
            <button onClick={() => setGrantDetail(undefined)}>
              {t("cmpClosePanel")}
            </button>
            {sides.map((s) => (
              <section key={s}>
                <h3>{names[s]}</h3>
                {grantDetail[s] ? (
                  <>
                    <strong>
                      {label(grantDetail[s]!.stat, labels)} ·{" "}
                      {quantity(grantDetail[s]!.value, "ADD_PERCENT_POINTS")}
                    </strong>
                    <p>{rankedTarget(grantDetail[s]!)}</p>
                    <p>{grantDetail[s]!.text}</p>
                  </>
                ) : (
                  t("cmpNoMatchingRecord")
                )}
              </section>
            ))}
          </div>
        </Modal>
      )}
    </section>
  );
}
