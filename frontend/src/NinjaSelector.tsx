import { displayLabel } from "./i18n/presentation";
import { useEffect, useMemo, useState, type RefObject } from "react";
import { api, errorMessage, type Summary } from "./api";
import { t, tf, useUiTextState } from "./i18n";
import { Media } from "./Media";
import {
  MAX_REASON_LINES,
  NinjaAdvancedFilters,
  NinjaFilterSummary,
  matchReasons,
  useNinjaFilter,
} from "./NinjaFilters";
import { DrawerFrame } from "./SemanticFilters";

/** Ninjas per page of the selector: the catalogue may hold hundreds. */
export const NINJA_PAGE_SIZE = 8;

/** The display names of the typed values present in the catalogue, in first-seen order. */
function choices(
  rows: Summary[],
  code: (row: Summary) => string | null | undefined,
  label: (row: Summary) => string | null | undefined,
) {
  const seen = new Map<string, string>();
  for (const row of rows) {
    const value = code(row);
    if (value && !seen.has(value)) seen.set(value, label(row) ?? value);
  }
  return [...seen.entries()].sort((a, b) => a[1].localeCompare(b[1]));
}

/**
 * Drawer to pick the Ninja of a build. It is built for a catalogue much larger than today's:
 * search by name, simple Role and Combat type filters (by the typed codes Rust provides, never by
 * display text) and pages. Choosing a Ninja is the only thing it does; what it means for the
 * build is decided by the Ninja Builder.
 */
export function NinjaSelector({
  current,
  trigger,
  onSelect,
  onClose,
}: {
  current: string | null;
  trigger: RefObject<HTMLButtonElement | null>;
  onSelect: (ninja: Summary) => void;
  onClose: () => void;
}) {
  const [rows, setRows] = useState<Summary[]>();
  const [error, setError] = useUiTextState();
  const [attempt, setAttempt] = useState(0);
  const [query, setQuery] = useState("");
  const [role, setRole] = useState("");
  const [combat, setCombat] = useState("");
  const [page, setPage] = useState(0);
  const advanced = useNinjaFilter();
  useEffect(() => {
    let live = true;
    setRows(undefined);
    setError("");
    api
      .list("Ninjas")
      .then((data) => {
        if (live) setRows(data);
      })
      .catch((e) => {
        if (live) setError(() => errorMessage(e));
      });
    return () => {
      live = false;
    };
  }, [attempt]);
  const roles = useMemo(
    () =>
      choices(
        rows ?? [],
        (r) => r.role_code,
        (r) => r.role,
      ),
    [rows],
  );
  const combats = useMemo(
    () =>
      choices(
        rows ?? [],
        (r) => r.combat_type_code,
        (r) => r.combat_type,
      ),
    [rows],
  );
  const needle = query.trim().toLocaleLowerCase();
  // The simple filters and the advanced query are ANDed; the advanced answer comes from Rust.
  const matches = (rows ?? []).filter(
    (r) =>
      r.name.toLocaleLowerCase().includes(needle) &&
      (!role || r.role_code === role) &&
      (!combat || r.combat_type_code === combat) &&
      advanced.allows(r.id),
  );
  const pages = Math.max(1, Math.ceil(matches.length / NINJA_PAGE_SIZE));
  const shown = Math.min(page, pages - 1);
  return (
    <DrawerFrame
      title={t("nbSelectorTitle")}
      closeLabel={t("nbSelectorClose")}
      initialFocus="input"
      className="ninja-selector"
      trigger={trigger}
      onClose={onClose}
    >
      <div className="drawer-fields">
        <label htmlFor="ninja-search">{t("nbSearchNinja")}</label>
        <input
          id="ninja-search"
          type="search"
          placeholder={t("searchHint")}
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setPage(0);
          }}
        />
        <label htmlFor="ninja-role">{t("nbFilterRole")}</label>
        <select
          id="ninja-role"
          value={role}
          onChange={(e) => {
            setRole(e.target.value);
            setPage(0);
          }}
        >
          <option value="">{t("filterRole")}</option>
          {roles.map(([code, label]) => (
            <option key={code} value={code}>
              {displayLabel(label)}
            </option>
          ))}
        </select>
        <label htmlFor="ninja-combat">{t("nbFilterCombat")}</label>
        <select
          id="ninja-combat"
          value={combat}
          onChange={(e) => {
            setCombat(e.target.value);
            setPage(0);
          }}
        >
          <option value="">{t("filterCombat")}</option>
          {combats.map(([code, label]) => (
            <option key={code} value={code}>
              {displayLabel(label)}
            </option>
          ))}
        </select>
      </div>
      <NinjaAdvancedFilters
        filter={{
          ...advanced,
          apply: (q) => {
            setPage(0);
            advanced.apply(q);
          },
          clear: () => {
            setPage(0);
            advanced.clear();
          },
        }}
      />
      <NinjaFilterSummary filter={advanced} />
      {error && (
        <div role="alert" className="error">
          {error}{" "}
          <button onClick={() => setAttempt((a) => a + 1)}>{t("retry")}</button>
        </div>
      )}
      {!rows && !error && <p role="status">{t("nbLoadingNinjas")}</p>}
      {rows && advanced.ready && !advanced.error && (
        <>
          <p className="count" role="status">
            {matches.length} {t("results")}
          </p>
          <ul className="entity-list">
            {matches
              .slice(shown * NINJA_PAGE_SIZE, (shown + 1) * NINJA_PAGE_SIZE)
              .map((ninja) => {
                const found = advanced.matchFor(ninja.id);
                const reasons =
                  found && advanced.applied
                    ? matchReasons(found, advanced.applied)
                    : [];
                return (
                  <li key={ninja.id}>
                    <button
                      aria-label={tf("nbSelectAction", { name: ninja.name })}
                      aria-pressed={current === ninja.id}
                      onClick={() => onSelect(ninja)}
                    >
                      <Media
                        id={ninja.portrait_id}
                        name={ninja.name}
                        className="avatar"
                      />
                      <span>
                        <strong>{ninja.name}</strong>
                        <small>
                          {[
                            ninja.role ? displayLabel(ninja.role) : ninja.role,
                            ninja.combat_type
                              ? displayLabel(ninja.combat_type)
                              : ninja.combat_type,
                            ninja.rating,
                          ]
                            .filter(Boolean)
                            .join(" · ")}
                        </small>
                        {reasons.length > 0 && (
                          <span className="match-reasons">
                            {reasons.slice(0, MAX_REASON_LINES).map((line) => (
                              <small key={line}>{line}</small>
                            ))}
                            {reasons.length > MAX_REASON_LINES && (
                              <small>
                                {tf("nfReasonMore", {
                                  count: reasons.length - MAX_REASON_LINES,
                                })}
                              </small>
                            )}
                          </span>
                        )}
                      </span>
                      <span aria-hidden="true">
                        {current === ninja.id ? "✓" : "›"}
                      </span>
                    </button>
                  </li>
                );
              })}
          </ul>
          {!matches.length && <p className="empty">{t("nbNoNinjaMatches")}</p>}
          <div className="pagination">
            <button disabled={shown === 0} onClick={() => setPage(shown - 1)}>
              {t("previous")}
            </button>
            <span>
              {t("page")} {shown + 1} {t("of")} {pages}
            </span>
            <button
              disabled={shown + 1 >= pages}
              onClick={() => setPage(shown + 1)}
            >
              {t("next")}
            </button>
          </div>
        </>
      )}
    </DrawerFrame>
  );
}
