import { displayLabel } from "./i18n/presentation";
import {
  useCallback,
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
} from "react";
import {
  errorMessage,
  ninjaFilterApi,
  type Comparator,
  type MatchMode,
  type NinjaFilterOptions,
  type NinjaMatch,
  type NinjaQuery,
} from "./api";
import { t, tf, useUiTextState } from "./i18n";
import {
  COMPARATORS,
  DrawerFrame,
  SYMBOL,
  defaultKind,
  kindFor,
  newKey,
  statOf,
  validNumber,
} from "./SemanticFilters";
import {
  FAMILIES,
  commonStats,
  expandBlock,
  groupAtoms,
  isMagnitudeKind,
  lineText,
  resolvedKind,
  targetsOfFamily,
  targetsText,
  type Amount,
  type Direction,
  type Family,
} from "./ninjaEffects";
import { useAppliedState, type Persisted } from "./useAppliedState";
import { useEvaluation } from "./useEvaluation";

/**
 * Advanced (static) filters of the Ninja selector. Rust decides which Ninjas match, at which
 * awakening and how contributions add up; this file only builds a query, keeps the draft/applied
 * state and renders what Rust answered. A static effect is always `target | stat | comparator |
 * value`: the target is part of the criterion because the same stat means something different
 * for the Ninja, its allies and its enemies.
 */

/** Chips shown before the rest collapse into "+N more". */
const MAX_CHIPS = 4;
/** Reason lines shown under a Ninja before the rest collapse. */
export const MAX_REASON_LINES = 3;

export function useNinjaFilter(persist?: Persisted<NinjaQuery>) {
  const [options, setOptions] = useState<NinjaFilterOptions>();
  const [optionsError, setOptionsError] = useUiTextState();
  const [applied, setApplied] = useAppliedState(persist);
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const requested = useRef(false);
  const live = useRef(true);
  useEffect(() => {
    live.current = true;
    return () => {
      live.current = false;
    };
  }, []);
  /** The options are read the first time the section is opened, not when the drawer opens. */
  const loadOptions = useCallback(() => {
    if (requested.current) return;
    requested.current = true;
    setOptionsError("");
    ninjaFilterApi
      .options()
      .then((o) => {
        if (live.current) setOptions(o);
      })
      .catch((e) => {
        requested.current = false;
        if (live.current) setOptionsError(() => errorMessage(e));
      });
  }, []);
  // A query that outlived the view (kept by the caller) needs the options to be read again.
  useEffect(() => {
    if (applied) loadOptions();
  }, [applied, loadOptions]);
  // Only the newest request may publish: a late answer to an older query is dropped.
  const evaluation = useEvaluation(applied, ninjaFilterApi.filter);
  const result = applied ? evaluation.result : undefined;
  const byId = useMemo(
    () =>
      result ? new Map(result.matches.map((m) => [m.ninja_id, m])) : undefined,
    [result],
  );
  return {
    options,
    optionsError,
    loadOptions,
    /** Whether the editor section is expanded; Apply collapses it so the answer is in view. */
    open,
    /** Opener of the drawer variant: focus returns to it when the drawer closes. */
    trigger,
    setOpen: (next: boolean) => {
      setOpen(next);
      if (next) loadOptions();
    },
    applied,
    apply: (query: NinjaQuery) => {
      setApplied(query);
      setOpen(false);
    },
    clear: () => setApplied(undefined),
    /** Removes the criteria a chip stands for (indices into the applied query's arrays). */
    removeParts: (part: ChipRemoval) => {
      const q = applied;
      if (!q) return;
      const attributes = q.attributes.filter(
        (_, i) => !part.attributes.includes(i),
      );
      const effects = q.effects.filter((_, i) => !part.effects.includes(i));
      const immunities = (q.immunities ?? []).filter(
        (_, i) => !part.immunities.includes(i),
      );
      setApplied(
        attributes.length || effects.length || immunities.length
          ? {
              ...q,
              attributes,
              effects,
              ...(q.immunities ? { immunities } : {}),
            }
          : undefined,
      );
    },
    result,
    pending: applied !== undefined && evaluation.pending,
    error: applied ? evaluation.error : undefined,
    retry: evaluation.retry,
    /** With a query applied, the list waits for Rust's answer: an unanswered query shows nothing. */
    ready: applied === undefined || result !== undefined,
    allows: (id: string) => applied === undefined || (byId?.has(id) ?? false),
    matchFor: (id: string) => byId?.get(id),
  };
}
export type NinjaFilter = ReturnType<typeof useNinjaFilter>;

// ---- Draft ----------------------------------------------------------------------------------

interface DraftAttribute {
  key: number;
  attribute: string;
  measure: "VALUE" | "GROWTH";
  comparator: Comparator;
  value: string;
}
/** One effect of a block: what the targets receive. `value` is a non-negative amount unless SIGNED. */
interface DraftLine {
  key: number;
  stat_id: string;
  kind: string | null;
  direction: Direction;
  amount: Amount;
  /** Only for the signed (advanced) direction. */
  comparator: Comparator;
  value: string;
}
/** Targets of one family times lines: it expands to the atoms Rust evaluates. */
interface DraftBlock {
  key: number;
  family: Family;
  /** `FilterTarget.id`s: `SELF`, `ALLY`, `ALLY:FIRE`, `ENEMY`, `ALLY:VS:ANY:EARTH`... */
  targets: string[];
  lines: DraftLine[];
}
interface Draft {
  immunities: string[];
  /** Empty means any awakening. */
  stage: string;
  match_mode: MatchMode;
  attributes: DraftAttribute[];
  blocks: DraftBlock[];
}
const statsIn = (options: NinjaFilterOptions) => ({
  scopes: [],
  stages: options.stages,
  stats: options.stats,
});
function blankAttribute(options: NinjaFilterOptions): DraftAttribute {
  return {
    key: newKey(),
    attribute: options.attributes[0]?.code ?? "",
    measure: "VALUE",
    comparator: "GTE",
    value: "",
  };
}
/** Contribution types that store a reduction as a positive magnitude cannot be "increased". */
function allowedDirection(
  options: NinjaFilterOptions,
  line: Pick<DraftLine, "stat_id" | "kind" | "direction">,
): Direction {
  const stat = statOf(statsIn(options), line.stat_id);
  return line.direction === "INCREASE" &&
    isMagnitudeKind(resolvedKind(stat, line.kind)?.id)
    ? "REDUCE"
    : line.direction;
}
function blankLine(
  options: NinjaFilterOptions,
  family: Family,
  targets: string[],
): DraftLine {
  const stat = commonStats(options, targets)[0];
  const line: DraftLine = {
    key: newKey(),
    stat_id: stat?.stat_id ?? "",
    kind: defaultKind(stat),
    direction: family === "ENEMY" ? "REDUCE" : "INCREASE",
    amount: "AT_LEAST",
    comparator: "GTE",
    value: "",
  };
  return { ...line, direction: allowedDirection(options, line) };
}
function blankBlock(options: NinjaFilterOptions): DraftBlock {
  const family =
    FAMILIES.find((f) => targetsOfFamily(options, f).length) ?? "SELF";
  const targets = targetsOfFamily(options, family)
    .slice(0, 1)
    .map((x) => x.id);
  return {
    key: newKey(),
    family,
    targets,
    lines: [blankLine(options, family, targets)],
  };
}
/** After the targets change: lines keep their stat when every target still receives it. */
function reconcile(options: NinjaFilterOptions, block: DraftBlock): DraftBlock {
  const stats = commonStats(options, block.targets);
  return {
    ...block,
    lines: block.lines.map((line) => {
      if (stats.some((s) => s.stat_id === line.stat_id)) return line;
      const stat = stats[0];
      const next = {
        ...line,
        stat_id: stat?.stat_id ?? "",
        kind: defaultKind(stat),
      };
      return { ...next, direction: allowedDirection(options, next) };
    }),
  };
}
function initialDraft(
  options: NinjaFilterOptions,
  applied: NinjaQuery | undefined,
): Draft {
  if (!applied)
    return {
      stage: "",
      match_mode: "ALL",
      attributes: [],
      blocks: [],
      immunities: [],
    };
  return {
    immunities: applied.immunities ?? [],
    stage: applied.stage ?? "",
    match_mode: applied.match_mode,
    attributes: applied.attributes.map((c) => ({
      key: newKey(),
      attribute: c.attribute,
      measure: c.measure,
      comparator: c.comparator,
      value: String(c.value),
    })),
    // The atoms of the applied query are the truth; the blocks are their deterministic grouping.
    blocks: groupAtoms(options, applied.effects).map((b) => ({
      key: newKey(),
      family: b.family,
      targets: b.targets,
      lines: b.lines.map(({ line }) => ({
        key: newKey(),
        stat_id: line.stat_id,
        kind: line.kind,
        direction: line.direction,
        amount: line.amount,
        comparator: line.comparator,
        value:
          line.amount === "ANY" && line.direction !== "SIGNED"
            ? ""
            : String(line.value),
      })),
    })),
  };
}
const toLine = (l: DraftLine) => ({
  line: {
    stat_id: l.stat_id,
    kind: l.kind,
    direction: l.direction,
    amount: l.amount,
    comparator: l.comparator,
    value: l.amount === "ANY" && l.direction !== "SIGNED" ? 0 : Number(l.value),
  },
});
const expandDraft = (options: NinjaFilterOptions, draft: Draft) =>
  draft.blocks.flatMap((b) =>
    expandBlock(options, { targets: b.targets, lines: b.lines.map(toLine) }),
  );
function toQuery(options: NinjaFilterOptions, draft: Draft): NinjaQuery {
  return {
    ...(draft.immunities.length ? { immunities: draft.immunities } : {}),
    stage: draft.stage || null,
    match_mode: draft.match_mode,
    attributes: draft.attributes.map((c) => ({
      attribute: c.attribute,
      measure: c.measure,
      comparator: c.comparator,
      value: Number(c.value),
    })),
    effects: expandDraft(options, draft),
  };
}
/** "At most" is two criteria that must BOTH hold, which only Match ALL can say. */
const needsAll = (l: DraftLine) =>
  l.direction !== "SIGNED" && l.amount === "AT_MOST";
function lineValid(l: DraftLine, match: MatchMode) {
  if (!l.stat_id) return false;
  if (match === "ANY" && needsAll(l)) return false;
  if (l.direction === "SIGNED") return validNumber(l.value);
  return l.amount === "ANY" || (validNumber(l.value) && Number(l.value) >= 0);
}

// ---- Applied query, in words ------------------------------------------------------------------

const measureText = (measure: "VALUE" | "GROWTH") =>
  t(measure === "VALUE" ? "nfMeasureValue" : "nfMeasureGrowth");
export interface ChipRemoval {
  attributes: number[];
  effects: number[];
  immunities: number[];
}
export interface Chip {
  text: string;
  remove: ChipRemoval;
}
/**
 * The applied criteria in words: `Force (Growth) > 42`, and for the static effects one chip per
 * block line, such as `Allies · Earth, Water · Increase CC Resistance by at least 25%`. Each chip
 * knows which criteria of the query it stands for.
 */
export function chipModel(
  options: NinjaFilterOptions,
  query: NinjaQuery,
): Chip[] {
  const none = { attributes: [], effects: [], immunities: [] };
  return [
    ...query.attributes.map((c, index) => ({
      text: `${displayLabel(options.attributes.find((a) => a.code === c.attribute)?.label ?? c.attribute)} (${measureText(c.measure)}) ${SYMBOL[c.comparator]} ${c.value}`,
      remove: { ...none, attributes: [index] },
    })),
    ...groupAtoms(options, query.effects).flatMap((block) =>
      block.lines.map(({ line, atoms }) => ({
        text: `${targetsText(options, block.targets)} · ${lineText(options, line, SYMBOL)}`,
        remove: { ...none, effects: atoms },
      })),
    ),
    ...(query.immunities ?? []).map((id, index) => ({
      text: `${t("nfImmuneTo")} ${options.immunities?.find((i) => i.code === id)?.label ?? id}`,
      remove: { ...none, immunities: [index] },
    })),
  ];
}
export const chipTexts = (options: NinjaFilterOptions, query: NinjaQuery) =>
  chipModel(options, query).map((c) => c.text);

/**
 * Why a Ninja is listed: what it gives, as Rust computed it. Awakenings that show the same thing
 * are grouped into one line; a fixed awakening in the query needs no prefix.
 */
export function matchReasons(match: NinjaMatch, applied: NinjaQuery): string[] {
  const lines: string[] = [];
  const attributes = match.attributes
    .filter((a) => a.matched && a.recorded_text !== null)
    .map(
      (a) =>
        `${displayLabel(a.attribute_label)}${a.measure === "GROWTH" ? ` ${measureText("GROWTH").toLowerCase()}` : ""} ${a.recorded_text}`,
    );
  if (attributes.length) lines.push(attributes.join(" · "));
  const grouped = new Map<string, string[]>();
  for (const stage of match.stages) {
    const text = stage.effects
      .filter((e) => e.matched)
      .map(
        (e) =>
          `${displayLabel(e.target_label)} · ${displayLabel(e.stat_label)} ${e.calculated_text}`,
      )
      .join(" · ");
    if (text)
      grouped.set(text, [...(grouped.get(text) ?? []), stage.stage_label]);
  }
  for (const [text, stages] of grouped) {
    if (applied.stage) {
      lines.push(text);
      continue;
    }
    const label =
      stages.length <= 2
        ? stages.join(" / ")
        : tf("nfAnyOfStages", { first: stages[0], count: stages.length - 1 });
    lines.push(`${label}: ${text}`);
  }
  return lines;
}

/** Number of criteria of a query: own stats, static effects and immunities. */
export const criteriaCount = (query: NinjaQuery | undefined) =>
  (query?.attributes.length ?? 0) +
  (query?.effects.length ?? 0) +
  (query?.immunities?.length ?? 0);
/** The applied filters between the simple ones and the list, visible with the section closed. */
export function NinjaFilterSummary({ filter }: { filter: NinjaFilter }) {
  const { applied, options } = filter;
  if (!applied || !options) return null;
  const chips = chipModel(options, applied);
  const shown = chips.slice(0, MAX_CHIPS);
  const hidden = chips.length - shown.length;
  const stage =
    options.stages.find((s) => s.stage === applied.stage)?.label ??
    t("nfAnyAwakening");
  return (
    <section className="semantic-summary" aria-label={t("nfApplied")}>
      <p className="semantic-headline">
        <strong>
          {[
            ...(applied.effects.length ? [stage] : []),
            t(applied.match_mode === "ALL" ? "nfMatchAll" : "nfMatchAny"),
          ].join(" · ")}
        </strong>
      </p>
      <ul className="chips">
        {shown.map((chip, index) => (
          <li key={`${chip.text}-${index}`} className="chip">
            <span>{chip.text}</span>
            <button
              type="button"
              aria-label={tf("nfRemoveChip", { chip: chip.text })}
              onClick={() => filter.removeParts(chip.remove)}
            >
              ×
            </button>
          </li>
        ))}
        {hidden > 0 && (
          <li className="chip">
            <span>{tf("nfMore", { count: hidden })}</span>
          </li>
        )}
      </ul>
      <div className="semantic-actions">
        <button type="button" onClick={() => filter.setOpen(true)}>
          {t("nfEdit")}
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
          {filter.result.matches.length === 1
            ? t("nfMatchCountOne")
            : tf("nfMatchCount", { count: filter.result.matches.length })}
          {filter.pending && ` · ${t("nfApplying")}`}
          {filter.result.unevaluable_ninjas > 0 &&
            applied.effects.length > 0 &&
            ` · ${tf("nfUnevaluable", { count: filter.result.unevaluable_ninjas })}`}
        </p>
      ) : (
        <p className="muted" role="status">
          {t("nfApplying")}
        </p>
      )}
    </section>
  );
}

// ---- The collapsible editor -------------------------------------------------------------------

/** Collapsible "Advanced filters" section of the selector: one query edited as a draft. */
export function NinjaAdvancedFilters({ filter }: { filter: NinjaFilter }) {
  const section = useRef<HTMLDetailsElement>(null);
  // Reopened from the summary: bring the editor into view.
  useEffect(() => {
    if (filter.open) section.current?.scrollIntoView?.({ block: "nearest" });
  }, [filter.open]);
  const count = criteriaCount(filter.applied);
  return (
    <details
      ref={section}
      className="ninja-advanced"
      open={filter.open}
      onToggle={(e) => {
        const next = (e.currentTarget as HTMLDetailsElement).open;
        if (next !== filter.open) filter.setOpen(next);
      }}
    >
      <summary>
        {count ? tf("nfAdvancedActive", { count }) : t("nfAdvanced")}
      </summary>
      {filter.optionsError && (
        <div role="alert" className="error">
          {filter.optionsError}{" "}
          <button type="button" onClick={filter.loadOptions}>
            {t("retry")}
          </button>
        </div>
      )}
      {!filter.options && !filter.optionsError && (
        <p role="status">{t("nfLoading")}</p>
      )}
      {filter.options && (
        <AdvancedForm
          options={filter.options}
          applied={filter.applied}
          onApply={filter.apply}
          onClear={filter.clear}
        />
      )}
    </details>
  );
}

/**
 * The same editor as a side drawer, for the Library and the Collection pickers, where the list
 * pane is too narrow for rows of four or five controls. The query it builds is the Selector's.
 */
export function NinjaFiltersDrawer({ filter }: { filter: NinjaFilter }) {
  if (!filter.open) return null;
  return (
    <DrawerFrame
      className="ninja-selector"
      trigger={filter.trigger}
      onClose={() => filter.setOpen(false)}
    >
      {filter.optionsError && (
        <div role="alert" className="error">
          {filter.optionsError}{" "}
          <button type="button" onClick={filter.loadOptions}>
            {t("retry")}
          </button>
        </div>
      )}
      {!filter.options && !filter.optionsError && (
        <p role="status">{t("nfLoading")}</p>
      )}
      {filter.options && (
        <AdvancedForm
          options={filter.options}
          applied={filter.applied}
          onApply={filter.apply}
          onClear={filter.clear}
        />
      )}
    </DrawerFrame>
  );
}

function AdvancedForm({
  options,
  applied,
  onApply,
  onClear,
}: {
  options: NinjaFilterOptions;
  applied: NinjaQuery | undefined;
  onApply: (query: NinjaQuery) => void;
  onClear: () => void;
}) {
  const id = useId();
  const [draft, setDraft] = useState(() => initialDraft(options, applied));
  const change = (patch: Partial<Draft>) => setDraft({ ...draft, ...patch });
  const lines = draft.blocks.reduce((sum, b) => sum + b.lines.length, 0);
  const rows = draft.attributes.length + lines + draft.immunities.length;
  const atomCount = expandDraft(options, draft).length;
  const blocksValid = draft.blocks.every(
    (b) =>
      b.targets.length > 0 &&
      b.lines.length > 0 &&
      b.lines.every((l) => lineValid(l, draft.match_mode)),
  );
  const valid =
    draft.attributes.every((c) => validNumber(c.value)) && blocksValid;
  const anyAtMost =
    draft.match_mode === "ANY" &&
    draft.blocks.some((b) => b.lines.some(needsAll));
  const setAttribute = (key: number, patch: Partial<DraftAttribute>) =>
    change({
      attributes: draft.attributes.map((c) =>
        c.key === key ? { ...c, ...patch } : c,
      ),
    });
  const setBlock = (key: number, next: (block: DraftBlock) => DraftBlock) =>
    change({
      blocks: draft.blocks.map((b) => (b.key === key ? next(b) : b)),
    });
  const setLine = (block: DraftBlock, key: number, patch: Partial<DraftLine>) =>
    setBlock(block.key, (b) => ({
      ...b,
      lines: b.lines.map((l) => (l.key === key ? { ...l, ...patch } : l)),
    }));
  const withStat = (line: DraftLine, stat_id: string): DraftLine => {
    const stat = statOf(statsIn(options), stat_id);
    const next = { ...line, stat_id, kind: defaultKind(stat) };
    return { ...next, direction: allowedDirection(options, next) };
  };
  let n = 0;
  return (
    <div className="ninja-advanced-body">
      <p className="muted">{t("nfIntro")}</p>
      <div className="drawer-fields">
        <label htmlFor={`${id}-stage`}>{t("nfAwakening")}</label>
        <select
          id={`${id}-stage`}
          value={draft.stage}
          onChange={(e) => change({ stage: e.target.value })}
        >
          <option value="">{t("nfAnyAwakening")}</option>
          {options.stages.map((s) => (
            <option key={s.stage} value={s.stage}>
              {displayLabel(s.label)}
            </option>
          ))}
        </select>
        <label htmlFor={`${id}-match`}>{t("nfMatch")}</label>
        <select
          id={`${id}-match`}
          value={draft.match_mode}
          onChange={(e) => change({ match_mode: e.target.value as MatchMode })}
        >
          <option value="ALL">{t("nfMatchAll")}</option>
          <option value="ANY">{t("nfMatchAny")}</option>
        </select>
      </div>
      <p className="muted">{t("nfAwakeningNote")}</p>
      <p className="muted">
        {t(draft.match_mode === "ALL" ? "nfMatchAllNote" : "nfMatchAnyNote")}
      </p>

      <h3>{t("nfOwnStats")}</h3>
      <p className="muted">{t("nfOwnStatsNote")}</p>
      <ol className="criteria-list">
        {draft.attributes.map((c, index) => {
          const k = index + 1;
          return (
            <li
              key={c.key}
              className="criterion-row"
              role="group"
              aria-label={tf("nfOwnStat", { n: k })}
            >
              <select
                aria-label={`${t("nfAttribute")} ${k}`}
                value={c.attribute}
                onChange={(e) =>
                  setAttribute(c.key, { attribute: e.target.value })
                }
              >
                {options.attributes.map((a) => (
                  <option key={a.code} value={a.code}>
                    {displayLabel(a.label)}
                  </option>
                ))}
              </select>
              <select
                className="criterion-wide"
                aria-label={`${t("nfMeasure")} ${k}`}
                value={c.measure}
                onChange={(e) =>
                  setAttribute(c.key, {
                    measure: e.target.value as "VALUE" | "GROWTH",
                  })
                }
              >
                <option value="VALUE">{t("nfMeasureValue")}</option>
                <option value="GROWTH">{t("nfMeasureGrowth")}</option>
              </select>
              <ComparatorAndValue
                n={k}
                comparator={c.comparator}
                value={c.value}
                unit=""
                onComparator={(comparator) =>
                  setAttribute(c.key, { comparator })
                }
                onValue={(value) => setAttribute(c.key, { value })}
              />
              <button
                type="button"
                aria-label={tf("nfRemoveOwnStat", { n: k })}
                onClick={() =>
                  change({
                    attributes: draft.attributes.filter((x) => x.key !== c.key),
                  })
                }
              >
                ✕
              </button>
            </li>
          );
        })}
      </ol>
      <button
        type="button"
        disabled={!options.attributes.length}
        onClick={() =>
          change({ attributes: [...draft.attributes, blankAttribute(options)] })
        }
      >
        {t("nfAddOwnStat")}
      </button>

      <h3>{t("nfStaticEffects")}</h3>
      <p className="muted">{t("nfStaticEffectsNote")}</p>
      {!options.targets.length && <p className="muted">{t("nfNoEffects")}</p>}
      <ol className="criteria-list effect-blocks">
        {draft.blocks.map((block, blockIndex) => {
          const b = blockIndex + 1;
          const familyTargets = targetsOfFamily(options, block.family);
          const stats = commonStats(options, block.targets);
          const vs = block.family === "SELF_VS" || block.family === "ALLY_VS";
          return (
            <li
              key={block.key}
              className="effect-block"
              role="group"
              aria-label={tf("nfEffect", { n: b })}
            >
              <div className="effect-block-head">
                <select
                  aria-label={`${t("nfTarget")} ${b}`}
                  value={block.family}
                  onChange={(e) => {
                    const family = e.target.value as Family;
                    const targets = targetsOfFamily(options, family)
                      .slice(0, 1)
                      .map((x) => x.id);
                    // A new family restarts the direction in its natural sense (enemies are
                    // reduced, the rest increased); signed lines are the user's own and stay.
                    setBlock(block.key, (x) =>
                      reconcile(options, {
                        ...x,
                        family,
                        targets,
                        lines: x.lines.map((l) =>
                          l.direction === "SIGNED"
                            ? l
                            : {
                                ...l,
                                direction: allowedDirection(options, {
                                  ...l,
                                  direction:
                                    family === "ENEMY" ? "REDUCE" : "INCREASE",
                                }),
                              },
                        ),
                      }),
                    );
                  }}
                >
                  {FAMILIES.filter(
                    (f) =>
                      f === block.family || targetsOfFamily(options, f).length,
                  ).map((f) => (
                    <option key={f} value={f}>
                      {t(FAMILY_LABEL[f])}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  aria-label={tf("nfRemoveBlock", { n: b })}
                  onClick={() =>
                    change({
                      blocks: draft.blocks.filter((x) => x.key !== block.key),
                    })
                  }
                >
                  ✕
                </button>
              </div>
              {familyTargets.length > 1 && (
                <fieldset className="effect-targets">
                  <legend>{t(vs ? "nfOpponents" : "nfReceivers")}</legend>
                  {familyTargets.map((x) => (
                    <label key={x.id} className="check">
                      <input
                        type="checkbox"
                        checked={block.targets.includes(x.id)}
                        onChange={(e) =>
                          setBlock(block.key, (cur) =>
                            reconcile(options, {
                              ...cur,
                              targets: familyTargets
                                .filter((y) =>
                                  y.id === x.id
                                    ? e.target.checked
                                    : cur.targets.includes(y.id),
                                )
                                .map((y) => y.id),
                            }),
                          )
                        }
                      />
                      {displayLabel(x.label)}
                    </label>
                  ))}
                </fieldset>
              )}
              {!block.targets.length && (
                <p className="muted" role="status">
                  {t("nfNoTarget")}
                </p>
              )}
              <ol className="criteria-list">
                {block.lines.map((line) => {
                  n += 1;
                  const k = n;
                  const stat = statOf(statsIn(options), line.stat_id);
                  const kind = resolvedKind(stat, line.kind);
                  const magnitude = isMagnitudeKind(kind?.id);
                  const signed = line.direction === "SIGNED";
                  return (
                    <li
                      key={line.key}
                      className="criterion-row"
                      role="group"
                      aria-label={tf("nfEffectLine", { n: k })}
                    >
                      <select
                        className="criterion-wide"
                        aria-label={`${t("nfStat")} ${k}`}
                        value={line.stat_id}
                        onChange={(e) =>
                          setLine(
                            block,
                            line.key,
                            withStat(line, e.target.value),
                          )
                        }
                      >
                        {stats.map((s) => (
                          <option key={s.stat_id} value={s.stat_id}>
                            {displayLabel(s.label)}
                          </option>
                        ))}
                      </select>
                      {stat && stat.kinds.length > 1 && (
                        <select
                          className="criterion-wide"
                          aria-label={`${t("nfKind")} ${k}`}
                          value={line.kind ?? stat.kinds[0].id}
                          onChange={(e) =>
                            setLine(block, line.key, {
                              kind: e.target.value,
                              direction: allowedDirection(options, {
                                ...line,
                                kind: e.target.value,
                              }),
                            })
                          }
                        >
                          {stat.kinds.map((x) => (
                            <option key={x.id} value={x.id}>
                              {displayLabel(x.label)}
                            </option>
                          ))}
                        </select>
                      )}
                      <select
                        aria-label={`${t("nfDirection")} ${k}`}
                        value={line.direction}
                        onChange={(e) =>
                          setLine(block, line.key, {
                            direction: e.target.value as Direction,
                          })
                        }
                      >
                        <option value="INCREASE" disabled={magnitude}>
                          {t("nfIncrease")}
                        </option>
                        <option value="REDUCE">{t("nfReduce")}</option>
                        <option value="SIGNED">{t("nfSigned")}</option>
                      </select>
                      {signed ? (
                        <ComparatorAndValue
                          n={k}
                          comparator={line.comparator}
                          value={line.value}
                          unit={kind?.unit ?? ""}
                          onComparator={(comparator) =>
                            setLine(block, line.key, { comparator })
                          }
                          onValue={(value) =>
                            setLine(block, line.key, { value })
                          }
                        />
                      ) : (
                        <>
                          <select
                            aria-label={`${t("nfAmount")} ${k}`}
                            value={line.amount}
                            onChange={(e) =>
                              setLine(block, line.key, {
                                amount: e.target.value as Amount,
                              })
                            }
                          >
                            <option value="ANY">{t("nfAnyAmount")}</option>
                            <option value="AT_LEAST">
                              {t("nfAtLeastOpt")}
                            </option>
                            <option
                              value="AT_MOST"
                              disabled={draft.match_mode === "ANY"}
                              title={
                                draft.match_mode === "ANY"
                                  ? t("nfAtMostNeedsAll")
                                  : undefined
                              }
                            >
                              {t("nfAtMostOpt")}
                            </option>
                            <option value="EXACTLY">{t("nfExactlyOpt")}</option>
                          </select>
                          {line.amount !== "ANY" && (
                            <>
                              <input
                                type="number"
                                min="0"
                                step="any"
                                inputMode="decimal"
                                aria-label={`${t("nfValue")} ${k}`}
                                aria-invalid={
                                  !lineValid(line, draft.match_mode)
                                }
                                value={line.value}
                                onChange={(e) =>
                                  setLine(block, line.key, {
                                    value: e.target.value,
                                  })
                                }
                              />
                              <span
                                className="criterion-unit"
                                aria-hidden="true"
                              >
                                {kind?.unit ?? ""}
                              </span>
                            </>
                          )}
                        </>
                      )}
                      <button
                        type="button"
                        aria-label={tf("nfRemoveEffect", { n: k })}
                        onClick={() =>
                          change({
                            blocks: draft.blocks
                              .map((x) =>
                                x.key === block.key
                                  ? {
                                      ...x,
                                      lines: x.lines.filter(
                                        (y) => y.key !== line.key,
                                      ),
                                    }
                                  : x,
                              )
                              .filter((x) => x.lines.length > 0),
                          })
                        }
                      >
                        ✕
                      </button>
                    </li>
                  );
                })}
              </ol>
              <button
                type="button"
                aria-label={tf("nfAddLine", { n: b })}
                disabled={!stats.length}
                onClick={() =>
                  setBlock(block.key, (x) => ({
                    ...x,
                    lines: [
                      ...x.lines,
                      blankLine(options, x.family, x.targets),
                    ],
                  }))
                }
              >
                {t("nfAddLineShort")}
              </button>
            </li>
          );
        })}
      </ol>
      <button
        type="button"
        disabled={!options.targets.length}
        onClick={() =>
          change({ blocks: [...draft.blocks, blankBlock(options)] })
        }
      >
        {t("nfAddEffect")}
      </button>
      {atomCount > 0 && (
        <p className="muted" role="status">
          {tf(atomCount === 1 ? "nfExpandsOne" : "nfExpands", {
            count: atomCount,
          })}
        </p>
      )}

      {!!options.immunities?.length && (
        <fieldset>
          <legend>{t("nfImmunities")}</legend>
          {options.immunities.map((immunity) => (
            <label key={immunity.code} className="check">
              <input
                type="checkbox"
                checked={draft.immunities.includes(immunity.code)}
                onChange={(e) =>
                  change({
                    immunities: e.target.checked
                      ? [...draft.immunities, immunity.code]
                      : draft.immunities.filter((id) => id !== immunity.code),
                  })
                }
              />
              {immunity.label}
            </label>
          ))}
        </fieldset>
      )}
      {anyAtMost && (
        <p className="muted" role="status">
          {t("nfAtMostNeedsAll")}
        </p>
      )}
      {rows > 0 && !valid && !anyAtMost && (
        <p className="muted" role="status">
          {t("nfInvalid")}
        </p>
      )}
      <div className="ninja-advanced-actions">
        <button
          type="button"
          onClick={() => {
            setDraft(initialDraft(options, undefined));
            onClear();
          }}
        >
          {t("nfClear")}
        </button>
        <span className="spacer" />
        <button
          type="button"
          className="primary"
          disabled={!rows || !valid}
          onClick={() => onApply(toQuery(options, draft))}
        >
          {t("nfApply")}
        </button>
      </div>
    </div>
  );
}
const FAMILY_LABEL = {
  SELF: "nfFamilySelf",
  ALLY: "nfFamilyAlly",
  ENEMY: "nfFamilyEnemy",
  SELF_VS: "nfFamilySelfVs",
  ALLY_VS: "nfFamilyAllyVs",
} as const;

function ComparatorAndValue({
  n,
  comparator,
  value,
  unit,
  onComparator,
  onValue,
}: {
  n: number;
  comparator: Comparator;
  value: string;
  unit: string;
  onComparator: (comparator: Comparator) => void;
  onValue: (value: string) => void;
}) {
  return (
    <>
      <select
        aria-label={`${t("nfComparator")} ${n}`}
        value={comparator}
        onChange={(e) => onComparator(e.target.value as Comparator)}
      >
        {COMPARATORS.map((k) => (
          <option key={k} value={k}>
            {SYMBOL[k]}
          </option>
        ))}
      </select>
      <input
        type="number"
        step="any"
        inputMode="decimal"
        aria-label={`${t("nfValue")} ${n}`}
        aria-invalid={!validNumber(value)}
        value={value}
        onChange={(e) => onValue(e.target.value)}
      />
      <span className="criterion-unit" aria-hidden="true">
        {unit}
      </span>
    </>
  );
}
