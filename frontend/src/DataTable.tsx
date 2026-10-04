import { Fragment, useMemo, useState, type ReactNode } from "react";
import { t } from "./i18n";
export interface Column<T> {
  id: string;
  label: string;
  value: (row: T) => string | number;
  /** Rich presentation does not alter the string/number used for sorting. */
  render?: (row: T) => ReactNode;
  visible?: boolean;
}
export function DataTable<T>({
  rows,
  columns,
  rowId,
  expand,
}: {
  rows: T[];
  columns: Column<T>[];
  rowId: (row: T) => string;
  expand?: (row: T) => ReactNode;
}) {
  const [visible, setVisible] = useState(() =>
    columns.filter((c) => c.visible !== false).map((c) => c.id),
  );
  const [sort, setSort] = useState<{ id: string; direction: 1 | -1 }>();
  const [size, setSize] = useState(10);
  const [page, setPage] = useState(0);
  const [expanded, setExpanded] = useState<string>();
  const sorted = useMemo(() => {
    const column = columns.find((c) => c.id === sort?.id);
    if (!column || !sort) return rows;
    return [...rows].sort(
      (a, b) =>
        String(column.value(a)).localeCompare(String(column.value(b)), "en", {
          numeric: true,
        }) * sort.direction,
    );
  }, [rows, columns, sort]);
  const count = Math.max(1, Math.ceil(rows.length / size));
  const current = Math.min(page, count - 1);
  const selected = columns.filter((c) => visible.includes(c.id));
  return (
    <div className="data-table">
      <div className="table-controls">
        <details>
          <summary>{t("columns")}</summary>
          <div className="column-picker">
            {columns.map((c) => (
              <label key={c.id}>
                <input
                  type="checkbox"
                  checked={visible.includes(c.id)}
                  disabled={visible.length === 1 && visible[0] === c.id}
                  onChange={() =>
                    setVisible((v) =>
                      v.includes(c.id)
                        ? v.filter((id) => id !== c.id)
                        : [...v, c.id],
                    )
                  }
                />
                {c.label}
              </label>
            ))}
          </div>
        </details>
        <label>
          {t("rowsPerPage")}{" "}
          <select
            value={size}
            onChange={(e) => {
              setSize(Number(e.target.value));
              setPage(0);
            }}
          >
            {[10, 25, 50].map((n) => (
              <option key={n}>{n}</option>
            ))}
          </select>
        </label>
      </div>
      <div className="table-scroll">
        <table>
          <thead>
            <tr>
              {expand && <th>{t("expand")}</th>}
              {selected.map((c) => (
                <th
                  key={c.id}
                  aria-sort={
                    sort?.id === c.id
                      ? sort.direction === 1
                        ? "ascending"
                        : "descending"
                      : "none"
                  }
                >
                  <button
                    onClick={() => {
                      setSort({
                        id: c.id,
                        direction:
                          sort?.id === c.id && sort.direction === 1 ? -1 : 1,
                      });
                      setPage(0);
                    }}
                  >
                    {c.label}
                    {sort?.id === c.id
                      ? sort.direction === 1
                        ? " ↑"
                        : " ↓"
                      : ""}
                  </button>
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {sorted.slice(current * size, (current + 1) * size).map((row) => (
              <Fragment key={rowId(row)}>
                <tr>
                  {expand && (
                    <td>
                      <button
                        aria-label={t("expand")}
                        aria-expanded={expanded === rowId(row)}
                        onClick={() =>
                          setExpanded(
                            expanded === rowId(row) ? undefined : rowId(row),
                          )
                        }
                      >
                        +
                      </button>
                    </td>
                  )}
                  {selected.map((c) => (
                    <td key={c.id}>
                      {c.render ? c.render(row) : c.value(row)}
                    </td>
                  ))}
                </tr>
                {expand && expanded === rowId(row) && (
                  <tr>
                    <td colSpan={selected.length + 1}>{expand(row)}</td>
                  </tr>
                )}
              </Fragment>
            ))}
          </tbody>
        </table>
      </div>
      {!rows.length && <p>{t("noEffects")}</p>}
      <div className="pagination">
        <span>
          {rows.length} {t("results")}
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
    </div>
  );
}
