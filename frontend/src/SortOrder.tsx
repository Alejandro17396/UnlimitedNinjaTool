import { displayLabel } from "./i18n/presentation";
import type {
  SemanticKind,
  SemanticStat,
  SortDirection,
  SortGroup,
  SortKey,
  SortOptions,
  SortValue,
} from "./api";
import { CollapsibleSection } from "./CollapsibleSection";
import { newKey } from "./SemanticFilters";
import { t, tf } from "./i18n";

/**
 * Order results (Sort Results). Generate decides WHICH loadouts are valid; this only decides the
 * order in which the valid ones are listed. It never edits the criteria and never searches for
 * other results: Rust ranks the same query over the same pool again with the new order (the order
 * needs the whole ranking, so it cannot be done on the pages the screen holds). The user composes
 * the order first and applies it explicitly, because applying it ranks again.
 *
 * Everything an order may name is offered by Rust: the stats of the criteria on offer, and the
 * aggregates of the catalogue's display groups (`Defense` Highest / Lowest). This file only edits
 * the rows and sends the keys; it never orders anything.
 */

/** One row of the order being composed. `target` is `S:<stat>`, `H:<group>` or `L:<group>`. */
export interface DraftSort {
  key: number;
  target: string;
  kind: string | null;
  direction: SortDirection;
}

interface Target {
  id: string;
  label: string;
  kinds: SemanticKind[];
}
/** Every value an order can name: the stats, then the Highest/Lowest of each group. */
export function sortTargets(
  stats: SemanticStat[],
  groups: SortGroup[],
): Target[] {
  return [
    ...stats.map((s) => ({
      id: `S:${s.stat_id}`,
      label: s.label,
      kinds: s.kinds,
    })),
    ...groups.flatMap((g) => [
      {
        id: `H:${g.group_id}`,
        label: tf("soHighest", { group: displayLabel(g.label) }),
        kinds: g.kinds,
      },
      {
        id: `L:${g.group_id}`,
        label: tf("soLowest", { group: displayLabel(g.label) }),
        kinds: g.kinds,
      },
    ]),
  ];
}
const targetOf = (targets: Target[], id: string) =>
  targets.find((x) => x.id === id);
/** A single type is implied for a stat; an aggregate always names the type its members share. */
const defaultKindOf = (target: Target | undefined) =>
  !target
    ? null
    : target.id.startsWith("S:")
      ? target.kinds.length > 1
        ? target.kinds[0].id
        : null
      : (target.kinds[0]?.id ?? null);

export function blankSort(targets: Target[]): DraftSort {
  const first = targets[0];
  return {
    key: newKey(),
    target: first?.id ?? "",
    kind: defaultKindOf(first),
    direction: "DESC",
  };
}
export function toSortKeys(rows: DraftSort[]): SortKey[] {
  return rows.map((r) => {
    const [mode, ...rest] = r.target.split(":");
    const id = rest.join(":");
    return {
      direction: r.direction,
      target:
        mode === "S"
          ? { type: "STAT", stat_id: id, kind: r.kind }
          : {
              type: "AGGREGATE",
              group_id: id,
              function: mode === "H" ? "HIGHEST" : "LOWEST",
              kind: r.kind,
            },
    };
  });
}
/** Draft rows that mean `keys` (the order a search was ranked by). */
export function draftFromKeys(keys: SortKey[]): DraftSort[] {
  return keys.map((k) => ({
    key: newKey(),
    direction: k.direction,
    kind: k.target.kind,
    target:
      k.target.type === "STAT"
        ? `S:${k.target.stat_id}`
        : `${k.target.function === "HIGHEST" ? "H" : "L"}:${k.target.group_id}`,
  }));
}
export const sameSort = (a: SortKey[], b: SortKey[]) =>
  JSON.stringify(a) === JSON.stringify(b);
/** Rows that still name something on offer (the source of an Accessory search can change it). */
export function reconcileSort(
  rows: DraftSort[],
  targets: Target[],
): DraftSort[] {
  return rows
    .filter((r) => targetOf(targets, r.target))
    .map((r) => {
      const target = targetOf(targets, r.target);
      return target?.kinds.some((k) => k.id === r.kind) ||
        (target?.id.startsWith("S:") && target.kinds.length <= 1)
        ? r
        : { ...r, kind: defaultKindOf(target) };
    });
}
/** `Defense Lowest ↓, CC Resistance ↓`, as text. */
export function describeSort(keys: SortKey[], targets: Target[]): string {
  return keys
    .map((k) => {
      const id =
        k.target.type === "STAT"
          ? `S:${k.target.stat_id}`
          : `${k.target.function === "HIGHEST" ? "H" : "L"}:${k.target.group_id}`;
      const target = targetOf(targets, id);
      const kind = target?.kinds.find((x) => x.id === k.target.kind);
      const name =
        displayLabel(target?.label ?? id) +
        (kind && target && target.kinds.length > 1
          ? ` (${displayLabel(kind.label)})`
          : "");
      return `${name} ${k.direction === "DESC" ? "↓" : "↑"}`;
    })
    .join(", ");
}

/** What the order read from one loadout, next to its criteria totals. */
export function SortValues({ values }: { values: SortValue[] }) {
  if (!values.length) return null;
  return (
    <ul className="generated-criteria sort-values" aria-label={t("soValues")}>
      {values.map((v, i) => (
        <li key={i} className="matched">
          <span>{displayLabel(v.label)}</span>
          <strong>{v.text ?? t("egNoContribution")}</strong>
          <span className="muted">{t("soOrderTag")}</span>
        </li>
      ))}
    </ul>
  );
}

export function SortOrder({
  stats,
  options,
  rows,
  onChange,
  applied,
  hasResults,
  busy,
  onApply,
  onReset,
  note,
  inline = false,
}: {
  inline?: boolean;
  stats: SemanticStat[];
  options: SortOptions;
  rows: DraftSort[];
  onChange: (rows: DraftSort[]) => void;
  /** The order the results on screen were ranked by (empty: the default order). */
  applied: SortKey[];
  hasResults: boolean;
  /** A search is running: ranking again waits for it. */
  busy: boolean;
  /** Ranks the results on screen again with `rows`, over the same query and the same pool. */
  onApply: () => void;
  /** Back to the default order. */
  onReset: () => void;
  /** What an applied order does not do, when it differs from the Equipment/Accessory one. */
  note?: string;
}) {
  const targets = sortTargets(stats, options.groups);
  const change = (key: number, patch: Partial<DraftSort>) =>
    onChange(rows.map((r) => (r.key === key ? { ...r, ...patch } : r)));
  const move = (index: number, by: -1 | 1) => {
    const next = [...rows];
    [next[index], next[index + by]] = [next[index + by], next[index]];
    onChange(next);
  };
  const draft = toSortKeys(rows);
  const changed = !sameSort(draft, applied);
  const tooMany = rows.length > options.max_keys;
  const summary = applied.length
    ? describeSort(applied, targets)
    : t("soDefault");
  const controls = (
    <>
      <p className="muted">{t("soHint")}</p>
      <ol className="sort-list">
        {rows.map((r, index) => {
          const n = index + 1;
          const target = targetOf(targets, r.target);
          return (
            <li
              key={r.key}
              className="criterion-row sort-row"
              role="group"
              aria-label={tf("soKey", { n })}
            >
              <select
                aria-label={`${t("soValue")} ${n}`}
                value={r.target}
                onChange={(e) => {
                  const next = targetOf(targets, e.target.value);
                  change(r.key, {
                    target: e.target.value,
                    kind: defaultKindOf(next),
                  });
                }}
              >
                {targets.map((x) => (
                  <option key={x.id} value={x.id}>
                    {displayLabel(x.label)}
                  </option>
                ))}
              </select>
              {target && target.kinds.length > 1 && (
                <select
                  aria-label={`${t("sfKind")} ${n}`}
                  value={r.kind ?? target.kinds[0].id}
                  onChange={(e) => change(r.key, { kind: e.target.value })}
                >
                  {target.kinds.map((k) => (
                    <option key={k.id} value={k.id}>
                      {displayLabel(k.label)}
                    </option>
                  ))}
                </select>
              )}
              <select
                aria-label={`${t("soDirection")} ${n}`}
                value={r.direction}
                onChange={(e) =>
                  change(r.key, { direction: e.target.value as SortDirection })
                }
              >
                <option value="DESC">{t("soDesc")}</option>
                <option value="ASC">{t("soAsc")}</option>
              </select>
              <button
                type="button"
                aria-label={tf("soUp", { n })}
                disabled={index === 0}
                onClick={() => move(index, -1)}
              >
                ↑
              </button>
              <button
                type="button"
                aria-label={tf("soDown", { n })}
                disabled={index === rows.length - 1}
                onClick={() => move(index, 1)}
              >
                ↓
              </button>
              <button
                type="button"
                aria-label={tf("soRemove", { n })}
                onClick={() => onChange(rows.filter((x) => x.key !== r.key))}
              >
                ✕
              </button>
            </li>
          );
        })}
      </ol>
      {tooMany && (
        <p className="muted" role="status">
          {tf("soTooMany", { max: options.max_keys })}
        </p>
      )}
      <div className="generator-actions">
        <button
          type="button"
          disabled={!targets.length || rows.length >= options.max_keys}
          onClick={() => onChange([...rows, blankSort(targets)])}
        >
          {t("soAdd")}
        </button>
        <button
          type="button"
          className="primary"
          disabled={!hasResults || busy || !changed || tooMany}
          onClick={onApply}
        >
          {t("soApply")}
        </button>
        <button
          type="button"
          disabled={busy || (!rows.length && !applied.length)}
          onClick={onReset}
        >
          {t("soReset")}
        </button>
      </div>
      <p className="muted" role="status" data-testid="sort-status">
        {!hasResults
          ? t("soNoResults")
          : changed
            ? t("soPending")
            : applied.length
              ? tf("soApplied", { order: summary })
              : t("soDefaultApplied")}
      </p>
      {applied.length > 0 && hasResults && (
        <p className="muted" data-testid="sort-profiles-note">
          {note ?? t("soProfilesNote")}
        </p>
      )}
    </>
  );
  return inline ? (
    controls
  ) : (
    <CollapsibleSection
      label={t("soTitle")}
      className="sort-order"
      summary={summary}
      defaultExpanded={false}
    >
      {controls}
    </CollapsibleSection>
  );
}
