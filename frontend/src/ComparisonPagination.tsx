import { useState, type ReactNode } from "react";
import { t } from "./i18n";

/** The catalogue's Previous / page X of Y / Next pattern, over already filtered rows. */
export function ComparisonPagination<T>({
  items,
  reset,
  children,
  size = 8,
  label,
}: {
  items: T[];
  reset: string;
  size?: number;
  label: string;
  children: (page: T[]) => ReactNode;
}) {
  const [position, setPosition] = useState({ reset, page: 0 });
  const pages = Math.max(1, Math.ceil(items.length / size));
  const page = Math.min(
    position.reset === reset ? position.page : 0,
    pages - 1,
  );
  // Commit a revalidated position so widening a filter cannot resurrect an old page.
  if (position.reset !== reset || position.page !== page)
    setPosition({ reset, page });
  return (
    <section aria-label={label}>
      {children(items.slice(page * size, (page + 1) * size))}
      {items.length > size && (
        <nav className="pagination" aria-label={label}>
          <span>
            {items.length} {t("results")}
          </span>
          <button
            disabled={page === 0}
            onClick={() => setPosition({ reset, page: page - 1 })}
          >
            {t("previous")}
          </button>
          <span>
            {t("page")} {page + 1} {t("of")} {pages}
          </span>
          <button
            disabled={page + 1 >= pages}
            onClick={() => setPosition({ reset, page: page + 1 })}
          >
            {t("next")}
          </button>
        </nav>
      )}
    </section>
  );
}
