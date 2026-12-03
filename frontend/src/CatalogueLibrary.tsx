import { displayLabel } from "./i18n/presentation";
import { useId, useMemo, useState, type ReactNode } from "react";
import { CollapsibleSection } from "./CollapsibleSection";
import { t, tf } from "./i18n";

export interface LibraryFilter<T> {
  id: string;
  label: string;
  allLabel: string;
  value: (item: T) => string;
}

/**
 * Searchable, filterable, paged list of catalogue entries. It knows nothing about
 * equipment: callers supply search text, optional filters and the entry rendering.
 * Collapsible; presentation only, selection consequences belong to the caller and to Rust.
 * The optional slots let a caller add controls to the toolbar, a summary between the toolbar and
 * the entries (given the number of entries visible after every filter) and one more predicate
 * that composes with the simple filters (for example the sets Rust reported as matching).
 */
export function CatalogueLibrary<T>({
  label,
  items,
  itemKey,
  searchText,
  searchPlaceholder,
  filters = [],
  pageSize = 8,
  renderItem,
  toolbarExtra,
  matchedAction,
  belowControls,
  prefilter,
}: {
  label: string;
  items: T[];
  itemKey: (item: T) => string;
  searchText: (item: T) => string;
  searchPlaceholder?: string;
  filters?: LibraryFilter<T>[];
  pageSize?: number;
  renderItem: (item: T) => ReactNode;
  toolbarExtra?: ReactNode;
  matchedAction?: (matches: T[]) => ReactNode;
  belowControls?: (visible: number) => ReactNode;
  prefilter?: (item: T) => boolean;
}) {
  const id = useId();
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<Record<string, string>>({});
  const [page, setPage] = useState(0);
  const options = useMemo(
    () =>
      filters.map((f) => ({
        filter: f,
        values: [...new Set(items.map(f.value))].sort((a, b) =>
          a.localeCompare(b, "en", { numeric: true }),
        ),
      })),
    [filters, items],
  );
  const tokens = query.toLowerCase().split(/\s+/).filter(Boolean);
  const matches = items.filter(
    (item) =>
      (prefilter?.(item) ?? true) &&
      filters.every(
        (f) => !selected[f.id] || f.value(item) === selected[f.id],
      ) &&
      tokens.every((token) => searchText(item).toLowerCase().includes(token)),
  );
  const count = Math.max(1, Math.ceil(matches.length / pageSize));
  const current = Math.min(page, count - 1);
  return (
    <CollapsibleSection
      className="library"
      label={label}
      summary={`${matches.length} ${t("results")}`}
    >
      <div className="library-controls">
        <label htmlFor={`${id}-search`}>{t("search")}</label>
        <input
          id={`${id}-search`}
          type="search"
          placeholder={searchPlaceholder}
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setPage(0);
          }}
        />
        {options.map(({ filter, values }) => (
          <select
            key={filter.id}
            aria-label={filter.label}
            value={selected[filter.id] ?? ""}
            onChange={(e) => {
              setSelected({ ...selected, [filter.id]: e.target.value });
              setPage(0);
            }}
          >
            <option value="">{filter.allLabel}</option>
            {values.map((v) => (
              <option key={v} value={v}>
                {displayLabel(v)}
              </option>
            ))}
          </select>
        ))}
        {toolbarExtra}
        {matchedAction?.(matches)}
      </div>
      {belowControls?.(matches.length)}
      {!matches.length ? (
        <p className="muted" role="status">
          {t("libNoMatches")}
        </p>
      ) : (
        <ul className="library-grid">
          {matches
            .slice(current * pageSize, (current + 1) * pageSize)
            .map((item) => (
              <li key={itemKey(item)}>{renderItem(item)}</li>
            ))}
        </ul>
      )}
      <div className="pagination">
        <span>
          {matches.length} {t("results")}
        </span>
        <button disabled={current === 0} onClick={() => setPage(current - 1)}>
          {t("previous")}
        </button>
        <span>
          {t("page")} {current + 1} {t("of")} {count}
        </span>
        <button
          disabled={current + 1 >= count}
          onClick={() => setPage(current + 1)}
        >
          {t("next")}
        </button>
      </div>
    </CollapsibleSection>
  );
}

/** Small contextual chooser shown inside a library entry when several stages exist. */
export function StagePicker({
  title,
  stages,
  onPick,
  onCancel,
  formatStage = (stage) => stage,
}: {
  title: string;
  stages: string[];
  onPick: (stage: string) => void;
  onCancel: () => void;
  formatStage?: (stage: string) => string;
}) {
  return (
    <div
      role="group"
      aria-label={tf("libChooseStage", { title })}
      className="stage-picker"
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          e.stopPropagation();
          onCancel();
        }
      }}
    >
      <span>{t("libStage")}</span>
      {stages.map((stage, index) => (
        <button
          key={stage}
          autoFocus={index === 0}
          aria-label={tf("libPickStage", {
            stage: formatStage(stage),
            title,
          })}
          onClick={() => onPick(stage)}
        >
          {formatStage(stage)}
        </button>
      ))}
      <button aria-label={tf("libCancel", { title })} onClick={onCancel}>
        ✕
      </button>
    </div>
  );
}
