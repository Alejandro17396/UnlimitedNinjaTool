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
  type OpponentScope,
} from "./api";
import { t, tf } from "./i18n";
import {
  COMPARATORS,
  SYMBOL,
  defaultKind,
  kindFor,
  newKey,
  statOf,
  validNumber,
} from "./SemanticFilters";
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

export function useNinjaFilter() {
  const [options, setOptions] = useState<NinjaFilterOptions>();
  const [optionsError, setOptionsError] = useState("");
  const [applied, setApplied] = useState<NinjaQuery>();
  const [open, setOpen] = useState(false);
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
        if (live.current) setOptionsError(errorMessage(e));
      });
  }, []);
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
    removeAttribute: (index: number) =>
      setApplied((q) => {
        if (!q) return q;
        const attributes = q.attributes.filter((_, i) => i !== index);
        return attributes.length || q.effects.length || q.immunities?.length
          ? { ...q, attributes }
          : undefined;
      }),
    removeEffect: (index: number) =>
      setApplied((q) => {
        if (!q) return q;
        const effects = q.effects.filter((_, i) => i !== index);
        return effects.length || q.attributes.length || q.immunities?.length
          ? { ...q, effects }
          : undefined;
      }),
    removeImmunity: (index: number) =>
      setApplied((q) => {
        if (!q) return q;
        const immunities = (q.immunities ?? []).filter((_, i) => i !== index);
        return immunities.length || q.attributes.length || q.effects.length
          ? { ...q, immunities }
          : undefined;
      }),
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
interface DraftEffect {
  key: number;
  /** `FilterTarget.id`: `SELF`, `ALLY`, `ALLY:FIRE`, `ENEMY`. */
  target: string;
  stat_id: string;
  kind: string | null;
  comparator: Comparator;
  value: string;
}
interface Draft {
  immunities: string[];
  /** Empty means any awakening. */
  stage: string;
  match_mode: MatchMode;
  attributes: DraftAttribute[];
  effects: DraftEffect[];
}
const targetId = (
  side: string,
  nature: string | null,
  opponent?: OpponentScope | null,
  gender?: string | null,
) =>
  (nature ? `${side}:${nature}` : side) +
  (gender ? `:${gender}` : "") +
  (opponent
    ? `:VS:${opponent.role ?? "ANY"}:${opponent.nature ?? "ANY"}${opponent.gender ? `:${opponent.gender}` : ""}`
    : "");
/** Stats a target really receives, in the options' order. */
function statsFor(options: NinjaFilterOptions, target: string) {
  const ids = options.targets.find((x) => x.id === target)?.stat_ids ?? [];
  return options.stats.filter((s) => ids.includes(s.stat_id));
}
function blankAttribute(options: NinjaFilterOptions): DraftAttribute {
  return {
    key: newKey(),
    attribute: options.attributes[0]?.code ?? "",
    measure: "VALUE",
    comparator: "GTE",
    value: "",
  };
}
function blankEffect(options: NinjaFilterOptions): DraftEffect {
  const target = options.targets[0]?.id ?? "";
  const stat = statsFor(options, target)[0];
  return {
    key: newKey(),
    target,
    stat_id: stat?.stat_id ?? "",
    kind: defaultKind(stat),
    comparator: "GTE",
    value: "",
  };
}
function initialDraft(applied: NinjaQuery | undefined): Draft {
  if (!applied)
    return {
      stage: "",
      match_mode: "ALL",
      attributes: [],
      effects: [],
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
    effects: applied.effects.map((c) => ({
      key: newKey(),
      target: targetId(
        c.target.side,
        c.target.nature,
        c.target.opponent,
        c.target.gender,
      ),
      stat_id: c.stat_id,
      kind: c.kind,
      comparator: c.comparator,
      value: String(c.value),
    })),
  };
}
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
    effects: draft.effects.map((c) => {
      const target = options.targets.find((x) => x.id === c.target);
      return {
        target: {
          side: target?.side ?? "SELF",
          nature: target?.nature ?? null,
          ...(target?.opponent ? { opponent: target.opponent } : {}),
          ...(target?.gender ? { gender: target.gender } : {}),
        },
        stat_id: c.stat_id,
        kind: c.kind,
        comparator: c.comparator,
        value: Number(c.value),
      };
    }),
  };
}

// ---- Applied query, in words ------------------------------------------------------------------

const measureText = (measure: "VALUE" | "GROWTH") =>
  t(measure === "VALUE" ? "nfMeasureValue" : "nfMeasureGrowth");
/** `Power (Registered) >= 450000` and `Self · Control Resistance >= 50%`. */
export function chipTexts(options: NinjaFilterOptions, query: NinjaQuery) {
  return [
    ...query.attributes.map(
      (c) =>
        `${options.attributes.find((a) => a.code === c.attribute)?.label ?? c.attribute} (${measureText(c.measure)}) ${SYMBOL[c.comparator]} ${c.value}`,
    ),
    ...query.effects.map((c) => {
      const target = options.targets.find(
        (x) =>
          x.id ===
          targetId(
            c.target.side,
            c.target.nature,
            c.target.opponent,
            c.target.gender,
          ),
      );
      const stat = statOf(
        { scopes: [], stages: options.stages, stats: options.stats },
        c.stat_id,
      );
      const unit = kindFor(stat, c.kind)?.unit ?? "";
      return `${target?.label ?? c.target.side} · ${stat?.label ?? c.stat_id} ${SYMBOL[c.comparator]} ${c.value}${unit}`;
    }),
    ...(query.immunities ?? []).map(
      (id) =>
        `${t("nfImmuneTo")} ${options.immunities?.find((i) => i.code === id)?.label ?? id}`,
    ),
  ];
}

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
        `${a.attribute_label}${a.measure === "GROWTH" ? ` ${measureText("GROWTH").toLowerCase()}` : ""} ${a.recorded_text}`,
    );
  if (attributes.length) lines.push(attributes.join(" · "));
  const grouped = new Map<string, string[]>();
  for (const stage of match.stages) {
    const text = stage.effects
      .filter((e) => e.matched)
      .map((e) => `${e.target_label} · ${e.stat_label} ${e.calculated_text}`)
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

/** The applied filters between the simple ones and the list, visible with the section closed. */
export function NinjaFilterSummary({ filter }: { filter: NinjaFilter }) {
  const { applied, options } = filter;
  if (!applied || !options) return null;
  const chips = chipTexts(options, applied);
  const remove = (index: number) =>
    index < applied.attributes.length
      ? filter.removeAttribute(index)
      : index < applied.attributes.length + applied.effects.length
        ? filter.removeEffect(index - applied.attributes.length)
        : filter.removeImmunity(
            index - applied.attributes.length - applied.effects.length,
          );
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
        {shown.map((text, index) => (
          <li key={`${text}-${index}`} className="chip">
            <span>{text}</span>
            <button
              type="button"
              aria-label={tf("nfRemoveChip", { chip: text })}
              onClick={() => remove(index)}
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
  const count =
    (filter.applied?.attributes.length ?? 0) +
    (filter.applied?.effects.length ?? 0) +
    (filter.applied?.immunities?.length ?? 0);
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
  const [draft, setDraft] = useState(() => initialDraft(applied));
  const change = (patch: Partial<Draft>) => setDraft({ ...draft, ...patch });
  const rows =
    draft.attributes.length + draft.effects.length + draft.immunities.length;
  const valid =
    draft.attributes.every((c) => validNumber(c.value)) &&
    draft.effects.every((c) => validNumber(c.value));
  const setAttribute = (key: number, patch: Partial<DraftAttribute>) =>
    change({
      attributes: draft.attributes.map((c) =>
        c.key === key ? { ...c, ...patch } : c,
      ),
    });
  const setEffect = (key: number, patch: Partial<DraftEffect>) =>
    change({
      effects: draft.effects.map((c) =>
        c.key === key ? { ...c, ...patch } : c,
      ),
    });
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
              {s.label}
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

      <h3>{t("nfOwnStats")}</h3>
      <p className="muted">{t("nfOwnStatsNote")}</p>
      <ol className="criteria-list">
        {draft.attributes.map((c, index) => {
          const n = index + 1;
          return (
            <li
              key={c.key}
              className="criterion-row"
              role="group"
              aria-label={tf("nfOwnStat", { n })}
            >
              <select
                aria-label={`${t("nfAttribute")} ${n}`}
                value={c.attribute}
                onChange={(e) =>
                  setAttribute(c.key, { attribute: e.target.value })
                }
              >
                {options.attributes.map((a) => (
                  <option key={a.code} value={a.code}>
                    {a.label}
                  </option>
                ))}
              </select>
              <select
                className="criterion-wide"
                aria-label={`${t("nfMeasure")} ${n}`}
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
                n={n}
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
                aria-label={tf("nfRemoveOwnStat", { n })}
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
      <ol className="criteria-list">
        {draft.effects.map((c, index) => {
          const n = index + 1;
          const stats = statsFor(options, c.target);
          const stat = statOf(
            { scopes: [], stages: options.stages, stats: options.stats },
            c.stat_id,
          );
          return (
            <li
              key={c.key}
              className="criterion-row"
              role="group"
              aria-label={tf("nfEffect", { n })}
            >
              <select
                aria-label={`${t("nfTarget")} ${n}`}
                value={c.target}
                onChange={(e) => {
                  const available = statsFor(options, e.target.value);
                  const keep = available.find((s) => s.stat_id === c.stat_id);
                  const next = keep ?? available[0];
                  setEffect(c.key, {
                    target: e.target.value,
                    stat_id: next?.stat_id ?? "",
                    kind: keep ? c.kind : defaultKind(next),
                  });
                }}
              >
                {options.targets.map((x) => (
                  <option key={x.id} value={x.id}>
                    {x.label}
                  </option>
                ))}
              </select>
              <select
                className="criterion-wide"
                aria-label={`${t("nfStat")} ${n}`}
                value={c.stat_id}
                onChange={(e) =>
                  setEffect(c.key, {
                    stat_id: e.target.value,
                    kind: defaultKind(
                      statOf(
                        {
                          scopes: [],
                          stages: options.stages,
                          stats: options.stats,
                        },
                        e.target.value,
                      ),
                    ),
                  })
                }
              >
                {stats.map((s) => (
                  <option key={s.stat_id} value={s.stat_id}>
                    {s.label}
                  </option>
                ))}
              </select>
              {stat && stat.kinds.length > 1 && (
                <select
                  className="criterion-wide"
                  aria-label={`${t("nfKind")} ${n}`}
                  value={c.kind ?? stat.kinds[0].id}
                  onChange={(e) => setEffect(c.key, { kind: e.target.value })}
                >
                  {stat.kinds.map((k) => (
                    <option key={k.id} value={k.id}>
                      {k.label}
                    </option>
                  ))}
                </select>
              )}
              <ComparatorAndValue
                n={n}
                comparator={c.comparator}
                value={c.value}
                unit={kindFor(stat, c.kind)?.unit ?? ""}
                onComparator={(comparator) => setEffect(c.key, { comparator })}
                onValue={(value) => setEffect(c.key, { value })}
              />
              <button
                type="button"
                aria-label={tf("nfRemoveEffect", { n })}
                onClick={() =>
                  change({
                    effects: draft.effects.filter((x) => x.key !== c.key),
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
        disabled={!options.targets.length}
        onClick={() =>
          change({ effects: [...draft.effects, blankEffect(options)] })
        }
      >
        {t("nfAddEffect")}
      </button>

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
      {rows > 0 && !valid && (
        <p className="muted" role="status">
          {t("nfInvalid")}
        </p>
      )}
      <div className="ninja-advanced-actions">
        <button
          type="button"
          onClick={() => {
            setDraft(initialDraft(undefined));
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
