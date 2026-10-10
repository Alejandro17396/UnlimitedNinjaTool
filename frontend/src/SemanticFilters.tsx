import { displayLabel } from "./i18n/presentation";
import {
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
} from "react";
import { createPortal } from "react-dom";
import type {
  Aggregation,
  Comparator,
  MatchMode,
  SemanticCriterion,
  SemanticOptions,
  SemanticQuery,
  SemanticResult,
  SemanticSetMatch,
  SemanticStat,
} from "./api";
import { t, tf } from "./i18n";
import { DetailsPopover } from "./ItemDetailsPopover";
import { useAppliedState, type Persisted } from "./useAppliedState";
import { useEvaluation } from "./useEvaluation";

/**
 * Advanced (semantic) filters of a Library. Rust decides which sets match, at which stage and
 * how contributions add up; this file only builds a query, keeps the draft/applied state and
 * renders what Rust answered. It never sums, compares or classifies a bonus.
 */

const NO_OPTIONS: SemanticOptions = { scopes: [], stages: [], stats: [] };
export const SYMBOL: Record<Comparator, string> = {
  GTE: ">=",
  LTE: "<=",
  EQ: "=",
  GT: ">",
  LT: "<",
};
export const COMPARATORS = Object.keys(SYMBOL) as Comparator[];
/** Chips shown before the rest collapse into "+N more". */
export const MAX_CHIPS = 3;

export function useSemanticFilter(
  options: SemanticOptions | undefined,
  run: (query: SemanticQuery) => Promise<SemanticResult>,
  persist?: Persisted<SemanticQuery>,
) {
  const [applied, setApplied] = useAppliedState(persist);
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  // Only the newest request may publish: a late answer to an older query is dropped.
  const evaluation = useEvaluation(applied, run);
  const result = applied ? evaluation.result : undefined;
  const bySet = useMemo(
    () =>
      result ? new Map(result.matches.map((m) => [m.set_id, m])) : undefined,
    [result],
  );
  return {
    options: options ?? NO_OPTIONS,
    applied,
    open,
    setOpen,
    trigger,
    /** Replaces the applied query (undefined removes it) and closes the drawer. */
    apply: (query: SemanticQuery | undefined) => {
      setApplied(query);
      setOpen(false);
    },
    removeCriterion: (index: number) => {
      if (!applied) return;
      const criteria = applied.criteria.filter((_, i) => i !== index);
      setApplied(criteria.length ? { ...applied, criteria } : undefined);
    },
    clear: () => setApplied(undefined),
    result,
    pending: applied !== undefined && evaluation.pending,
    error: applied ? evaluation.error : undefined,
    retry: evaluation.retry,
    /** Sets are kept until Rust answers: an unanswered query never hides the Library. */
    allows: (setId: string) => !bySet || bySet.has(setId),
    matchFor: (setId: string) => bySet?.get(setId),
  };
}
export type SemanticFilter = ReturnType<typeof useSemanticFilter>;

export const statOf = (options: SemanticOptions, id: string) =>
  options.stats.find((s) => s.stat_id === id);
export const kindFor = (stat: SemanticStat | undefined, kind: string | null) =>
  stat?.kinds.find((k) => k.id === kind) ??
  (stat?.kinds.length === 1 ? stat.kinds[0] : undefined);
/** `Attack >= 30%`: the reminder of one applied criterion. */
export function chipText(options: SemanticOptions, c: SemanticCriterion) {
  const stat = statOf(options, c.stat_id);
  const unit = kindFor(stat, c.kind)?.unit ?? "";
  return `${displayLabel(stat?.label ?? c.stat_id)} ${SYMBOL[c.comparator]} ${c.value}${unit}`;
}
const aggregationText = (a: Aggregation) =>
  t(a === "CUMULATIVE" ? "sfCumulative" : "sfBonusOnly");
const matchText = (m: MatchMode) =>
  t(m === "ALL" ? "sfMatchAll" : "sfMatchAny");
/** `6-piece · Cumulative · R2 · Match ALL` */
export function queryHeadline(options: SemanticOptions, q: SemanticQuery) {
  const scope = options.scopes.find((s) => s.id === q.scope);
  const stage =
    options.stages.find((s) => s.stage === q.stage)?.label ??
    q.stage ??
    t("sfAnyStage");
  return [
    displayLabel(scope?.label ?? q.scope),
    ...(scope?.aggregation ? [aggregationText(q.aggregation)] : []),
    displayLabel(stage),
    matchText(q.match_mode),
  ].join(" · ");
}

export function AdvancedFiltersButton({
  filter,
  count,
}: {
  filter: Pick<SemanticFilter, "trigger" | "open" | "setOpen">;
  /** Number shown on the button: applied criteria (Equipment) or filter groups (Accessories). */
  count: number;
}) {
  return (
    <button
      ref={filter.trigger}
      type="button"
      className="advanced-filters-button"
      aria-haspopup="dialog"
      aria-expanded={filter.open}
      onClick={() => filter.setOpen(true)}
    >
      {count ? tf("sfAdvancedActive", { count }) : t("sfAdvanced")}
    </button>
  );
}

export interface DraftCriterion {
  key: number;
  stat_id: string;
  kind: string | null;
  comparator: Comparator;
  value: string;
}
interface Draft {
  scope: string;
  aggregation: Aggregation;
  /** Empty means any registered stage. */
  stage: string;
  match_mode: MatchMode;
  criteria: DraftCriterion[];
}
let nextKey = 1;
/** Fresh key for a draft row (rows keep their identity while edited). */
export const newKey = () => nextKey++;
export const defaultKind = (stat: SemanticStat | undefined) =>
  stat && stat.kinds.length > 1 ? stat.kinds[0].id : null;
export function blankCriterion(options: SemanticOptions): DraftCriterion {
  const stat = options.stats[0];
  return {
    key: nextKey++,
    stat_id: stat?.stat_id ?? "",
    kind: defaultKind(stat),
    comparator: "GTE",
    value: "",
  };
}
function initialDraft(
  options: SemanticOptions,
  applied: SemanticQuery | undefined,
): Draft {
  if (applied)
    return {
      scope: applied.scope,
      aggregation: applied.aggregation,
      stage: applied.stage ?? "",
      match_mode: applied.match_mode,
      criteria: applied.criteria.map((c) => ({
        key: nextKey++,
        stat_id: c.stat_id,
        kind: c.kind,
        comparator: c.comparator,
        value: String(c.value),
      })),
    };
  return {
    scope: options.scopes[0]?.id ?? "",
    aggregation: "CUMULATIVE",
    stage: "",
    match_mode: "ALL",
    criteria: options.stats.length ? [blankCriterion(options)] : [],
  };
}
export const validNumber = (text: string) =>
  text.trim() !== "" && Number.isFinite(Number(text));
function toQuery(options: SemanticOptions, draft: Draft): SemanticQuery {
  const scope = options.scopes.find((s) => s.id === draft.scope);
  return {
    scope: draft.scope,
    // Where the choice makes no difference Rust reads the bonus itself.
    aggregation: scope?.aggregation ? draft.aggregation : "BONUS_ONLY",
    stage: draft.stage || null,
    match_mode: draft.match_mode,
    criteria: draft.criteria.map((c) => ({
      stat_id: c.stat_id,
      kind: c.kind,
      comparator: c.comparator,
      value: Number(c.value),
    })),
  };
}

/**
 * Temporary panel from the right edge: scrim, header, scrolling body and footer. Escape and the
 * scrim close it, Tab stays inside and focus returns to `trigger` afterwards. It knows nothing
 * about filters; the caller owns the draft and decides what Apply does.
 */
export function DrawerFrame({
  onClose,
  trigger,
  footer,
  children,
  title = t("sfDrawerTitle"),
  closeLabel = t("sfCloseDrawer"),
  initialFocus = "select",
  className,
}: {
  onClose: () => void;
  trigger: RefObject<HTMLButtonElement | null>;
  footer?: ReactNode;
  children: ReactNode;
  /** Defaults to the Advanced Filters wording; other drawers (Saved Loadouts) name themselves. */
  title?: string;
  closeLabel?: string;
  /** Selector of the control that receives focus when the drawer opens. */
  initialFocus?: string;
  /** Extra class of the panel (a wider drawer, for example). */
  className?: string;
}) {
  const panel = useRef<HTMLElement>(null);
  useEffect(() => {
    const opener = trigger.current;
    panel.current?.querySelector<HTMLElement>(initialFocus)?.focus();
    return () => opener?.focus();
    // Focus moves once, when the drawer opens.
  }, [trigger]);
  function keys(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.stopPropagation();
      onClose();
      return;
    }
    if (e.key !== "Tab") return;
    const items = [
      ...(panel.current?.querySelectorAll<HTMLElement>(
        "select, input, button:not(:disabled)",
      ) ?? []),
    ];
    if (!items.length) return;
    const first = items[0];
    const last = items[items.length - 1];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }
  return createPortal(
    <>
      <div className="drawer-scrim" onClick={onClose} aria-hidden="true" />
      <aside
        ref={panel}
        className={
          className ? `advanced-drawer ${className}` : "advanced-drawer"
        }
        role="dialog"
        aria-modal="true"
        aria-label={title}
        onKeyDown={keys}
      >
        <header className="drawer-header">
          <h2>{title}</h2>
          <button type="button" aria-label={closeLabel} onClick={onClose}>
            ✕
          </button>
        </header>
        <div className="drawer-body">{children}</div>
        {footer && <footer className="drawer-footer">{footer}</footer>}
      </aside>
    </>,
    document.body,
  );
}

/** Advanced Filters of the Equipment Library: one query edited as a draft. */
export function AdvancedFiltersDrawer({ filter }: { filter: SemanticFilter }) {
  if (!filter.open) return null;
  return <DrawerForm filter={filter} />;
}
function DrawerForm({ filter }: { filter: SemanticFilter }) {
  const { options } = filter;
  const id = useId();
  const [draft, setDraft] = useState(() =>
    initialDraft(options, filter.applied),
  );
  const scope = options.scopes.find((s) => s.id === draft.scope);
  const valid = draft.criteria.every((c) => validNumber(c.value));
  const close = () => filter.setOpen(false);
  const change = (patch: Partial<Draft>) => setDraft({ ...draft, ...patch });
  return (
    <DrawerFrame
      onClose={close}
      trigger={filter.trigger}
      footer={
        <>
          <button
            type="button"
            onClick={() =>
              setDraft({ ...initialDraft(options, undefined), criteria: [] })
            }
          >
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
                draft.criteria.length ? toQuery(options, draft) : undefined,
              )
            }
          >
            {t("sfApply")}
          </button>
        </>
      }
    >
      <p className="muted">{t("sfDrawerIntro")}</p>
      <div className="drawer-fields">
        <label htmlFor={`${id}-scope`}>{t("sfScope")}</label>
        <select
          id={`${id}-scope`}
          value={draft.scope}
          onChange={(e) => change({ scope: e.target.value })}
        >
          {options.scopes.map((s) => (
            <option key={s.id} value={s.id}>
              {displayLabel(s.label)}
            </option>
          ))}
        </select>
        <label htmlFor={`${id}-stage`}>{t("sfStage")}</label>
        <select
          id={`${id}-stage`}
          value={draft.stage}
          onChange={(e) => change({ stage: e.target.value })}
        >
          <option value="">{t("sfAnyStage")}</option>
          {options.stages.map((s) => (
            <option key={s.stage} value={s.stage}>
              {displayLabel(s.label)}
            </option>
          ))}
        </select>
        {scope?.aggregation && (
          <>
            <label htmlFor={`${id}-aggregation`}>{t("sfAggregation")}</label>
            <select
              id={`${id}-aggregation`}
              value={draft.aggregation}
              onChange={(e) =>
                change({ aggregation: e.target.value as Aggregation })
              }
            >
              <option value="BONUS_ONLY">{t("sfBonusOnly")}</option>
              <option value="CUMULATIVE">{t("sfCumulative")}</option>
            </select>
          </>
        )}
        <label htmlFor={`${id}-match`}>{t("sfMatchMode")}</label>
        <select
          id={`${id}-match`}
          value={draft.match_mode}
          onChange={(e) => change({ match_mode: e.target.value as MatchMode })}
        >
          <option value="ALL">{t("sfMatchAll")}</option>
          <option value="ANY">{t("sfMatchAny")}</option>
        </select>
      </div>
      <h3>{t("sfCriteria")}</h3>
      <CriteriaEditor
        options={options}
        criteria={draft.criteria}
        onChange={(criteria) => change({ criteria })}
      />
      {!valid && (
        <p className="muted" role="status">
          {t("sfInvalid")}
        </p>
      )}
    </DrawerFrame>
  );
}

/** Rows of criteria (stat, optional contribution type, comparator, value) with Add/Remove. */
export function CriteriaEditor({
  options,
  criteria,
  onChange,
  labelPrefix = "",
  maximumAction,
}: {
  options: SemanticOptions;
  criteria: DraftCriterion[];
  onChange: (criteria: DraftCriterion[]) => void;
  /** Distinguishes the controls of several groups in one drawer ("Force "). */
  labelPrefix?: string;
  /** Generator-only action: independent of comparator/value and never offered in filters. */
  maximumAction?: (criterion: DraftCriterion) => ReactNode;
}) {
  const changeCriterion = (key: number, patch: Partial<DraftCriterion>) =>
    onChange(criteria.map((c) => (c.key === key ? { ...c, ...patch } : c)));
  return (
    <>
      {!options.stats.length && <p className="muted">{t("sfNoStats")}</p>}
      <ol className="criteria-list">
        {criteria.map((c, index) => {
          const n = index + 1;
          const stat = statOf(options, c.stat_id);
          return (
            <li
              key={c.key}
              className="criterion-row"
              role="group"
              aria-label={`${labelPrefix}${tf("sfCriterion", { n })}`}
            >
              <select
                aria-label={`${labelPrefix}${t("sfStat")} ${n}`}
                value={c.stat_id}
                onChange={(e) =>
                  changeCriterion(c.key, {
                    stat_id: e.target.value,
                    kind: defaultKind(statOf(options, e.target.value)),
                  })
                }
              >
                {options.stats.map((s) => (
                  <option key={s.stat_id} value={s.stat_id}>
                    {displayLabel(s.label)}
                  </option>
                ))}
              </select>
              {stat && stat.kinds.length > 1 && (
                <select
                  aria-label={`${labelPrefix}${t("sfKind")} ${n}`}
                  value={c.kind ?? stat.kinds[0].id}
                  onChange={(e) =>
                    changeCriterion(c.key, { kind: e.target.value })
                  }
                >
                  {stat.kinds.map((k) => (
                    <option key={k.id} value={k.id}>
                      {displayLabel(k.label)}
                    </option>
                  ))}
                </select>
              )}
              <select
                aria-label={`${labelPrefix}${t("sfComparator")} ${n}`}
                value={c.comparator}
                onChange={(e) =>
                  changeCriterion(c.key, {
                    comparator: e.target.value as Comparator,
                  })
                }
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
                aria-label={`${labelPrefix}${t("sfValue")} ${n}`}
                aria-invalid={!validNumber(c.value)}
                value={c.value}
                onChange={(e) =>
                  changeCriterion(c.key, { value: e.target.value })
                }
              />
              <span className="criterion-unit" aria-hidden="true">
                {kindFor(stat, c.kind)?.unit}
              </span>
              <button
                type="button"
                aria-label={`${labelPrefix}${tf("sfRemoveCriterion", { n })}`}
                onClick={() =>
                  onChange(criteria.filter((x) => x.key !== c.key))
                }
              >
                ✕
              </button>
              {maximumAction?.(c)}
            </li>
          );
        })}
      </ol>
      <button
        type="button"
        aria-label={`${labelPrefix}${t("sfAddCriterion")}`}
        disabled={!options.stats.length}
        onClick={() => onChange([...criteria, blankCriterion(options)])}
      >
        {t("sfAddCriterion")}
      </button>
    </>
  );
}

const plural = (
  count: number,
  one: "sfSetsOne" | "sfPiecesOne",
  many: "sfSetsMany" | "sfPiecesMany",
) => (count === 1 ? t(one) : tf(many, { count }));

/** Compact reminder between the toolbar and the entries; the full form lives in the drawer. */
export function SemanticSummary({
  filter,
  visible,
}: {
  filter: SemanticFilter;
  visible: number;
}) {
  const { applied, options } = filter;
  if (!applied) return null;
  const shown = applied.criteria.slice(0, MAX_CHIPS);
  const hidden = applied.criteria.length - shown.length;
  return (
    <section className="semantic-summary" aria-label={t("sfSummaryLabel")}>
      <p className="semantic-headline">
        <strong>{queryHeadline(options, applied)}</strong>
      </p>
      <ul className="chips">
        {shown.map((c, index) => {
          const text = chipText(options, c);
          return (
            <li key={`${text}-${index}`} className="chip">
              <span>{text}</span>
              <button
                type="button"
                aria-label={tf("sfRemoveChip", { chip: text })}
                onClick={() => filter.removeCriterion(index)}
              >
                ×
              </button>
            </li>
          );
        })}
        {hidden > 0 && (
          <li>
            <button
              type="button"
              className="chip-more"
              onClick={() => filter.setOpen(true)}
            >
              {tf("sfMore", { count: hidden })}
            </button>
          </li>
        )}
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
          {tf("sfCounts", {
            sets: plural(
              filter.result.matches.length,
              "sfSetsOne",
              "sfSetsMany",
            ),
            pieces: plural(visible, "sfPiecesOne", "sfPiecesMany"),
          })}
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

/** The audit of one set's match: stages, criteria, calculated totals and contributing bonuses. */
export function MatchExplanation({
  options,
  match,
  headline,
}: {
  options: SemanticOptions;
  match: SemanticSetMatch;
  headline?: string;
}) {
  return (
    <div className="preview match-explanation">
      <span className="eyebrow">{t("sfMatchEyebrow")}</span>
      <div className="preview-title">
        <strong>{match.set_name}</strong>
      </div>
      {headline && <p className="preview-meta">{headline}</p>}
      <p className="preview-meta">{t("sfMatchNote")}</p>
      {match.stages.map((stage) => (
        <section key={stage.stage}>
          <h4>{displayLabel(stage.stage_label)}</h4>
          {stage.criteria.map((c, index) => {
            const stat = statOf(options, c.stat_id);
            const detail =
              stat && stat.kinds.length > 1 && c.kind_label
                ? ` (${displayLabel(c.kind_label ?? "")})`
                : "";
            return (
              <div key={index} className="match-criterion">
                <p>
                  <span
                    className={c.matched ? "match-met" : "match-unmet"}
                    aria-label={t(
                      c.matched ? "sfCriterionMet" : "sfCriterionNotMet",
                    )}
                  >
                    {c.matched ? "✓" : "✕"}
                  </span>{" "}
                  <b>
                    {displayLabel(c.stat_label)}
                    {detail} {c.calculated_text ?? "—"}
                  </b>{" "}
                  {c.comparator_symbol} {c.required_text}
                </p>
                {c.contributions.length > 0 && (
                  <ul className="match-parts" aria-label={t("sfContributions")}>
                    {c.contributions.map((p, i) => (
                      <li key={i}>
                        {p.label} <b>{p.value}</b>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            );
          })}
          {stage.ignored_effects > 0 && (
            <p className="muted">
              {stage.ignored_effects === 1
                ? t("sfIgnoredOne")
                : tf("sfIgnoredMany", { count: stage.ignored_effects })}
            </p>
          )}
        </section>
      ))}
    </div>
  );
}

/** Tag on a library entry whose set matched; it opens the audit of that match. */
export function MatchBadge({
  filter,
  match,
  title,
}: {
  filter: SemanticFilter;
  match: SemanticSetMatch;
  title: string;
}) {
  const { applied, options } = filter;
  const stages = match.stages.map((s) => displayLabel(s.stage_label));
  const tag =
    stages.length > 3
      ? tf("sfMatchTagMany", { count: stages.length })
      : tf("sfMatchTag", { stages: stages.join(", ") });
  return (
    <DetailsPopover
      label={tf("sfMatchLabel", { title })}
      className="match-trigger"
      panelClassName="builder-preview"
      panelSize={{ width: 440, height: 480 }}
      content={
        <MatchExplanation
          options={options}
          match={match}
          headline={applied && queryHeadline(options, applied)}
        />
      }
    >
      <span className="tag match-tag">
        <span aria-hidden="true">✓</span> {tag}
      </span>
    </DetailsPopover>
  );
}
