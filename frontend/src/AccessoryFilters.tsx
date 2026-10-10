import { displayLabel } from "./i18n/presentation";
import { useId, useMemo, useRef, useState } from "react";
import type {
  AccessoryFilterGroup,
  AccessoryFilterResult,
  AccessoryGroupMatch,
  AccessoryQuery,
  Aggregation,
  MatchMode,
  PieceReason,
  Projection,
  SemanticOptions,
  SemanticScope,
} from "./api";
import { t, tf } from "./i18n";
import { DetailsPopover } from "./ItemDetailsPopover";
import {
  CriteriaEditor,
  DrawerFrame,
  MatchExplanation,
  blankCriterion,
  chipText,
  newKey,
  validNumber,
  type DraftCriterion,
} from "./SemanticFilters";
import { useAppliedState, type Persisted } from "./useAppliedState";
import { useEvaluation } from "./useEvaluation";

/**
 * Advanced Filters of the Accessory Library. A query is a set of independent filter groups, at
 * most one per scope (Force, Chakra, Agility, Power pair; Full Set). Each group searches
 * candidates for one zone of the loadout with its own stage, criteria and Match ALL/ANY; the
 * candidate pieces of all groups are united by Rust. This file builds the query and renders the
 * answer: which pieces a scope stands for is decided in Rust and never here.
 */

const NO_OPTIONS: SemanticOptions = { scopes: [], stages: [], stats: [] };
const pieceKey = (setId: string, pieceId: string) => `${setId}|${pieceId}`;

export function useAccessoryFilter(
  options: SemanticOptions | undefined,
  run: (query: AccessoryQuery) => Promise<AccessoryFilterResult>,
  persist?: Persisted<AccessoryQuery>,
) {
  const [applied, setApplied] = useAppliedState(persist);
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  // Only the newest request may publish: a late answer to an older query is dropped.
  const evaluation = useEvaluation(applied, run);
  const result = applied ? evaluation.result : undefined;
  const reasons = useMemo(
    () =>
      result
        ? new Map(
            result.candidates.map((c) => [
              pieceKey(c.set_id, c.piece_id),
              c.reasons,
            ]),
          )
        : undefined,
    [result],
  );
  const sets = useMemo(
    () =>
      result
        ? new Set(result.groups.flatMap((g) => g.matches.map((m) => m.set_id)))
        : undefined,
    [result],
  );
  return {
    options: options ?? NO_OPTIONS,
    applied,
    open,
    setOpen,
    trigger,
    /** Replaces the whole applied query (undefined removes it) and closes the drawer. */
    apply: (query: AccessoryQuery | undefined) => {
      setApplied(query);
      setOpen(false);
    },
    removeGroup: (scope: string) => {
      if (!applied) return;
      const groups = applied.groups.filter((g) => g.scope !== scope);
      setApplied(groups.length ? { groups } : undefined);
    },
    clear: () => setApplied(undefined),
    result,
    pending: applied !== undefined && evaluation.pending,
    error: applied ? evaluation.error : undefined,
    retry: evaluation.retry,
    /** Candidates are known only once Rust answers: until then nothing is hidden. */
    allows: (setId: string, pieceId: string) =>
      !reasons || reasons.has(pieceKey(setId, pieceId)),
    /**
     * Whether a SET is listed: it matched in at least one filter group (the groups are united,
     * exactly as for the pieces of the Builder). Sets are kept until Rust answers.
     */
    allowsSet: (setId: string) => !sets || sets.has(setId),
    reasonsFor: (setId: string, pieceId: string): PieceReason[] =>
      reasons?.get(pieceKey(setId, pieceId)) ?? [],
    matchFor: (scope: string, setId: string): AccessoryGroupMatch | undefined =>
      result?.groups
        .find((g) => g.scope === scope)
        ?.matches.find((m) => m.set_id === setId),
  };
}
export type AccessoryFilter = ReturnType<typeof useAccessoryFilter>;

const scopeOf = (options: SemanticOptions, id: string) =>
  options.scopes.find((s) => s.id === id);
// Only the full set has a choice here: its 8-piece bonus alone, or the whole set's total.
const aggregationText = (a: Aggregation) =>
  t(a === "CUMULATIVE" ? "sfaCumulativeShort" : "sfaSpecificShort");
const stageText = (options: SemanticOptions, stage: string | null) =>
  options.stages.find((s) => s.stage === stage)?.label ??
  stage ??
  t("sfAnyStage");
/** `Force pair · Any registered stage · Match ALL · Matching pair` */
export function groupHeadline(
  options: SemanticOptions,
  g: AccessoryFilterGroup,
) {
  const scope = scopeOf(options, g.scope);
  return [
    displayLabel(scope?.label ?? g.scope),
    ...(scope?.aggregation ? [aggregationText(g.aggregation)] : []),
    displayLabel(stageText(options, g.stage)),
    t(g.match_mode === "ALL" ? "sfMatchAll" : "sfMatchAny"),
    ...(scope?.projection
      ? [
          t(
            g.projection === "MATCHING_PAIR"
              ? "sfaMatchingPair"
              : "sfaEntireSet",
          ),
        ]
      : []),
  ].join(" · ");
}

interface DraftGroup {
  scope: string;
  aggregation: Aggregation;
  /** Empty means any registered stage. */
  stage: string;
  match_mode: MatchMode;
  projection: Projection;
  criteria: DraftCriterion[];
}
function draftFrom(
  options: SemanticOptions,
  applied: AccessoryQuery | undefined,
): DraftGroup[] {
  return (applied?.groups ?? []).map((g) => ({
    scope: g.scope,
    aggregation: g.aggregation,
    stage: g.stage ?? "",
    match_mode: g.match_mode,
    projection: g.projection,
    criteria: g.criteria.map((c) => ({
      key: newKey(),
      stat_id: c.stat_id,
      kind: c.kind,
      comparator: c.comparator,
      value: String(c.value),
    })),
  }));
}
const newGroup = (options: SemanticOptions, scope: string): DraftGroup => ({
  scope,
  aggregation: "CUMULATIVE",
  stage: "",
  match_mode: "ALL",
  projection: "MATCHING_PAIR",
  criteria: options.stats.length ? [blankCriterion(options)] : [],
});
function toQuery(
  options: SemanticOptions,
  draft: DraftGroup[],
): AccessoryQuery {
  return {
    groups: draft.map((g) => {
      const scope = scopeOf(options, g.scope);
      return {
        scope: g.scope,
        // Where the choice makes no difference Rust reads the bonus itself.
        aggregation: scope?.aggregation ? g.aggregation : "BONUS_ONLY",
        stage: g.stage || null,
        match_mode: g.match_mode,
        criteria: g.criteria.map((c) => ({
          stat_id: c.stat_id,
          kind: c.kind,
          comparator: c.comparator,
          value: Number(c.value),
        })),
        projection: scope?.projection ? g.projection : "ENTIRE_MATCHING_SET",
      };
    }),
  };
}

export function AccessoryFiltersDrawer({
  filter,
  showProjection = true,
  intro,
}: {
  filter: AccessoryFilter;
  /**
   * Which pieces of a matching set are shown matters to the Builder's Library only. Where whole
   * sets are listed it is hidden, and the groups ask for the entire matching set.
   */
  showProjection?: boolean;
  /** Replaces the Builder wording of the introduction. */
  intro?: string;
}) {
  if (!filter.open) return null;
  return (
    <DrawerForm filter={filter} showProjection={showProjection} intro={intro} />
  );
}
function DrawerForm({
  filter,
  showProjection,
  intro,
}: {
  filter: AccessoryFilter;
  showProjection: boolean;
  intro?: string;
}) {
  const { options } = filter;
  const [draft, setDraft] = useState(() => draftFrom(options, filter.applied));
  const valid = draft.every(
    (g) =>
      g.criteria.length > 0 && g.criteria.every((c) => validNumber(c.value)),
  );
  const close = () => filter.setOpen(false);
  const order = options.scopes.map((s) => s.id);
  // At most one group per scope, always listed in the loadout's order.
  const add = (scope: string) =>
    setDraft(
      [...draft, newGroup(options, scope)].sort(
        (a, b) => order.indexOf(a.scope) - order.indexOf(b.scope),
      ),
    );
  const change = (scope: string, patch: Partial<DraftGroup>) =>
    setDraft(draft.map((g) => (g.scope === scope ? { ...g, ...patch } : g)));
  return (
    <DrawerFrame
      onClose={close}
      trigger={filter.trigger}
      footer={
        <>
          <button type="button" onClick={() => setDraft([])}>
            {t("sfClear")}
          </button>
          <span className="spacer" />
          <button type="button" onClick={close}>
            {t("sfCancel")}
          </button>
          <button
            type="button"
            className="primary"
            disabled={!valid}
            onClick={() =>
              filter.apply(
                draft.length
                  ? toQuery(
                      options,
                      draft.map((g) =>
                        showProjection
                          ? g
                          : { ...g, projection: "ENTIRE_MATCHING_SET" },
                      ),
                    )
                  : undefined,
              )
            }
          >
            {t("sfApply")}
          </button>
        </>
      }
    >
      <p className="muted">{intro ?? t("sfaIntro")}</p>
      <div className="scope-adders" role="group" aria-label={t("sfScope")}>
        {options.scopes.map((s) => (
          <button
            key={s.id}
            type="button"
            disabled={draft.some((g) => g.scope === s.id)}
            onClick={() => add(s.id)}
          >
            {tf("sfaAddScope", { scope: displayLabel(s.label) })}
          </button>
        ))}
      </div>
      {!draft.length && <p className="muted">{t("sfaNoGroups")}</p>}
      {draft.map((g) => {
        const scope = scopeOf(options, g.scope);
        return scope ? (
          <GroupEditor
            key={g.scope}
            options={options}
            scope={scope}
            group={g}
            showProjection={showProjection}
            onChange={(patch) => change(g.scope, patch)}
            onRemove={() => setDraft(draft.filter((x) => x.scope !== g.scope))}
          />
        ) : null;
      })}
      {!valid && (
        <p className="muted" role="status">
          {t("sfaGroupInvalid")}
        </p>
      )}
    </DrawerFrame>
  );
}
function GroupEditor({
  options,
  scope,
  group,
  showProjection,
  onChange,
  onRemove,
}: {
  options: SemanticOptions;
  scope: SemanticScope;
  group: DraftGroup;
  showProjection: boolean;
  onChange: (patch: Partial<DraftGroup>) => void;
  onRemove: () => void;
}) {
  const id = useId();
  return (
    <section
      className="filter-group"
      role="group"
      aria-label={tf("sfaGroupTitle", { scope: displayLabel(scope.label) })}
    >
      <h3>{displayLabel(scope.label)}</h3>
      <div className="drawer-fields">
        <label htmlFor={`${id}-stage`}>{t("sfStage")}</label>
        <select
          id={`${id}-stage`}
          value={group.stage}
          onChange={(e) => onChange({ stage: e.target.value })}
        >
          <option value="">{t("sfAnyStage")}</option>
          {options.stages.map((s) => (
            <option key={s.stage} value={s.stage}>
              {displayLabel(s.label)}
            </option>
          ))}
        </select>
        {scope.aggregation && (
          <>
            <label htmlFor={`${id}-aggregation`}>{t("sfaEvaluate")}</label>
            <select
              id={`${id}-aggregation`}
              value={group.aggregation}
              onChange={(e) =>
                onChange({ aggregation: e.target.value as Aggregation })
              }
            >
              <option value="CUMULATIVE">{t("sfaCumulativeFull")}</option>
              <option value="BONUS_ONLY">{t("sfaSpecific")}</option>
            </select>
          </>
        )}
        <label htmlFor={`${id}-match`}>{t("sfMatchMode")}</label>
        <select
          id={`${id}-match`}
          value={group.match_mode}
          onChange={(e) =>
            onChange({ match_mode: e.target.value as MatchMode })
          }
        >
          <option value="ALL">{t("sfMatchAll")}</option>
          <option value="ANY">{t("sfMatchAny")}</option>
        </select>
        {scope.projection && showProjection && (
          <>
            <label htmlFor={`${id}-projection`}>{t("sfaResults")}</label>
            <select
              id={`${id}-projection`}
              value={group.projection}
              onChange={(e) =>
                onChange({ projection: e.target.value as Projection })
              }
            >
              <option value="MATCHING_PAIR">{t("sfaMatchingPair")}</option>
              <option value="ENTIRE_MATCHING_SET">{t("sfaEntireSet")}</option>
            </select>
          </>
        )}
      </div>
      {scope.aggregation && <p className="muted">{t("sfaEvaluateNote")}</p>}
      <h4>{t("sfCriteria")}</h4>
      <CriteriaEditor
        options={options}
        criteria={group.criteria}
        labelPrefix={`${scope.short_label} `}
        onChange={(criteria) => onChange({ criteria })}
      />
      <button type="button" className="remove-group" onClick={onRemove}>
        {tf("sfaRemoveGroup", { scope: scope.short_label })}
      </button>
    </section>
  );
}

const count = (
  n: number,
  one: "sfaMatchingPairsOne" | "sfaMatchingFullOne" | "sfaVisibleOne",
  many: "sfaMatchingPairsMany" | "sfaMatchingFullMany" | "sfaVisibleMany",
) => (n === 1 ? t(one) : tf(many, { count: n }));

const matchCount = (n: number, unit: string) =>
  `${n} ${unit}${n === 1 ? "" : "s"}`;
/** One card per filter group; they wrap across the available width. */
function GroupChip({
  filter,
  group,
}: {
  filter: AccessoryFilter;
  group: AccessoryFilterGroup;
}) {
  const { options } = filter;
  const scope = scopeOf(options, group.scope);
  const answer = filter.result?.groups.find((g) => g.scope === group.scope);
  const definition = group.criteria.map((c) => chipText(options, c)).join(", ");
  const parts = [
    ...(scope?.aggregation ? [aggregationText(group.aggregation)] : []),
    group.criteria.length === 1
      ? chipText(options, group.criteria[0])
      : tf("sfaChipCriteria", {
          mode: group.match_mode,
          count: group.criteria.length,
        }),
    stageText(options, group.stage),
    ...(answer ? [matchCount(answer.matches.length, answer.unit)] : []),
    ...(scope?.projection && group.projection === "ENTIRE_MATCHING_SET"
      ? [t("sfaProjectionSet")]
      : []),
  ];
  return (
    <li
      className="group-chip"
      title={tf("sfaChipTitle", {
        scope: groupHeadline(options, group),
        definition,
      })}
    >
      <span>
        <b>{(scope?.short_label ?? group.scope).toUpperCase()}</b>
        {parts.map((p) => ` · ${p}`).join("")}
      </span>
      <button
        type="button"
        aria-label={tf("sfaRemoveChip", { scope: scope?.short_label ?? "" })}
        onClick={() => filter.removeGroup(group.scope)}
      >
        ×
      </button>
    </li>
  );
}

/** Reminder between the toolbar and the pieces: group cards, actions and the counters. */
export function AccessoryFilterSummary({
  filter,
  visible,
}: {
  filter: AccessoryFilter;
  visible: number;
}) {
  const { applied, options } = filter;
  if (!applied) return null;
  const matches = (unit: string) =>
    filter.result?.groups
      .filter((g) => g.unit === unit)
      .reduce((sum, g) => sum + g.matches.length, 0) ?? 0;
  const has = (pair: boolean) =>
    applied.groups.some(
      (g) => scopeOf(options, g.scope)?.unit === (pair ? "pair" : "full set"),
    );
  const counters = [
    ...(has(true)
      ? [count(matches("pair"), "sfaMatchingPairsOne", "sfaMatchingPairsMany")]
      : []),
    ...(has(false)
      ? [
          count(
            matches("full set"),
            "sfaMatchingFullOne",
            "sfaMatchingFullMany",
          ),
        ]
      : []),
    count(visible, "sfaVisibleOne", "sfaVisibleMany"),
  ];
  return (
    <section className="semantic-summary" aria-label={t("sfSummaryLabel")}>
      <ul className="group-chips">
        {applied.groups.map((g) => (
          <GroupChip key={g.scope} filter={filter} group={g} />
        ))}
      </ul>
      <div className="semantic-actions">
        <button type="button" onClick={() => filter.setOpen(true)}>
          {t("sfEdit")}
        </button>
        <button type="button" onClick={filter.clear}>
          {t("sfClearAll")}
        </button>
      </div>
      {filter.error ? (
        <div role="alert" className="error">
          {filter.error}{" "}
          <button type="button" onClick={filter.retry}>
            {t("retry")}
          </button>
        </div>
      ) : filter.result ? (
        <p className="semantic-counts" role="status">
          {counters.join(" · ")}
          {filter.pending && ` · ${t("sfApplying")}`}
        </p>
      ) : (
        <p className="muted" role="status">
          {t("sfApplying")}
        </p>
      )}
    </section>
  );
}

/** Reasons on a library card: one compact tag per filter group that projects the piece. */
export function PieceMatchBadges({
  filter,
  setId,
  pieceId,
  title,
}: {
  filter: AccessoryFilter;
  setId: string;
  pieceId: string;
  title: string;
}) {
  const { applied, options } = filter;
  return (
    <>
      {filter.reasonsFor(setId, pieceId).map((reason) => {
        const match = filter.matchFor(reason.scope, setId);
        const group = applied?.groups.find((g) => g.scope === reason.scope);
        const stages = reason.stages.map((s) => s.label);
        const tag = `${reason.tag} · ${
          stages.length > 3 ? `${stages.length} stages` : stages.join(", ")
        }`;
        return (
          <DetailsPopover
            key={reason.scope}
            label={`${title} — ${reason.tag}`}
            className="match-trigger"
            panelClassName="builder-preview"
            panelSize={{ width: 440, height: 480 }}
            content={
              match ? (
                <MatchExplanation
                  options={options}
                  match={match}
                  headline={group && groupHeadline(options, group)}
                />
              ) : (
                <p className="muted">{t("sfApplying")}</p>
              )
            }
          >
            <span className="tag match-tag">
              <span aria-hidden="true">✓</span> {tag}
            </span>
          </DetailsPopover>
        );
      })}
    </>
  );
}
