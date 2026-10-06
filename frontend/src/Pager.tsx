import { useEffect, useState } from "react";
import { t } from "./i18n";

/**
 * Presentation-only paging shared by lists that must not grow with their content. It never
 * changes which items exist or their state: it only decides which slice of an already filtered
 * list is on screen, and always corrects the page when the number of pages changes.
 */
export function usePaging<T>(items: T[], size: number, resetOn?: unknown) {
  const [requested, setPage] = useState(0);
  const pages = Math.max(1, Math.ceil(items.length / size));
  const page = Math.min(Math.max(requested, 0), pages - 1);
  // A different search or filter is a different list: it starts on its first page.
  useEffect(() => setPage(0), [resetOn]);
  return {
    page,
    pages,
    setPage,
    total: items.length,
    slice: items.slice(page * size, (page + 1) * size),
  };
}

/** Previous / Next with "Page n of m"; renders nothing while everything fits one page. */
export function Pager({
  page,
  pages,
  onPage,
  label,
}: {
  page: number;
  pages: number;
  onPage: (page: number) => void;
  /** Names the group for assistive technology (`Members pages`). */
  label: string;
}) {
  if (pages <= 1) return null;
  return (
    <div className="pager" role="group" aria-label={label}>
      <span aria-live="polite" aria-atomic="true">
        {t("page")} {page + 1} {t("of")} {pages}
      </span>
      <div>
        <button
          type="button"
          disabled={page === 0}
          onClick={() => onPage(page - 1)}
        >
          {t("previous")}
        </button>
        <button
          type="button"
          disabled={page + 1 >= pages}
          onClick={() => onPage(page + 1)}
        >
          {t("next")}
        </button>
      </div>
    </div>
  );
}
