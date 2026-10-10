import { displayLabel } from "./i18n/presentation";
import {
  useCallback,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import {
  accessoryBuilderApi,
  equipmentBuilderApi,
  errorMessage,
  type AccessoryQuery,
  type Category,
  type NinjaQuery,
  type SemanticOptions,
  type SemanticQuery,
  type Summary,
} from "./api";
import {
  AccessoryFiltersDrawer,
  groupHeadline,
  useAccessoryFilter,
} from "./AccessoryFilters";
import { t, tf, useUiTextState } from "./i18n";
import {
  NinjaFiltersDrawer,
  chipModel,
  criteriaCount,
  matchReasons,
  useNinjaFilter,
} from "./NinjaFilters";
import {
  AdvancedFiltersDrawer,
  DrawerFrame,
  MatchExplanation,
  chipText,
  queryHeadline,
  useSemanticFilter,
} from "./SemanticFilters";

/**
 * Advanced filtering of the Library and of the Collection candidate pickers. It adds no
 * semantics: Ninjas, Equipment sets and Accessory sets are filtered by the same Rust queries as in
 * the Selector and the Builders (Ninja: static effects with their target; Equipment: scope,
 * aggregation, stage, criteria; Accessories: one group per scope, groups united). This layer only
 * keeps the applied query as session state, loads the options, intersects the answer with a list
 * of ids and presents it. A filter decides which candidates are SHOWN; it is never a property of
 * a Collection and nothing here is written to disk.
 */

export type FilterDomain = "NINJA" | "EQUIPMENT" | "ACCESSORY";
export const domainOf: Record<Category, FilterDomain> = {
  Ninjas: "NINJA",
  Equipment: "EQUIPMENT",
  Accessories: "ACCESSORY",
};

/** Everything a list keeps between visits: plain, serializable data (a future preset is a query). */
export interface FilterState {
  ninja?: NinjaQuery;
  equipment?: SemanticQuery;
  accessory?: AccessoryQuery;
  /** Typed `Role` code of the simple Ninja filter; empty means all. */
  role: string;
  /** Typed `Combat Type` code of the simple Ninja filter; empty means all. */
  combat: string;
}
const emptyState = (): FilterState => ({ role: "", combat: "" });
/** The filters of the three domains of one screen, owned by whoever must keep them alive. */
export interface FilterSession {
  states: Record<FilterDomain, FilterState>;
  update: (domain: FilterDomain, patch: Partial<FilterState>) => void;
}
export function useFilterSession(): FilterSession {
  const [states, setStates] = useState<Record<FilterDomain, FilterState>>(
    () => ({
      NINJA: emptyState(),
      EQUIPMENT: emptyState(),
      ACCESSORY: emptyState(),
    }),
  );
  const update = useCallback(
    (domain: FilterDomain, patch: Partial<FilterState>) =>
      setStates((previous) => ({
        ...previous,
        [domain]: { ...previous[domain], ...patch },
      })),
    [],
  );
  return useMemo(() => ({ states, update }), [states, update]);
}

/** Equipment and Accessory options are read once when their list is shown. */
function useOptions(
  enabled: boolean,
  load: () => Promise<SemanticOptions>,
): { options?: SemanticOptions; error: string; retry: () => void } {
  const [options, setOptions] = useState<SemanticOptions>();
  const [error, setError] = useUiTextState();
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (!enabled) return;
    let live = true;
    setError("");
    load()
      .then((o) => {
        if (live) setOptions(o);
      })
      .catch((e) => {
        if (live) setError(() => errorMessage(e));
      });
    return () => {
      live = false;
    };
    // `load` is a module-level API call: the attempt is what asks again.
  }, [enabled, attempt]);
  return { options, error, retry: () => setAttempt((a) => a + 1) };
}

/** An applied criterion or group, removable on its own. */
export interface FilterChip {
  text: string;
  remove: () => void;
}

const stagesText = (labels: string[]) =>
  labels.length > 3
    ? tf("lfStagesMany", { count: labels.length })
    : labels.map((label) => displayLabel(label)).join(", ");

export function useLibraryFilter(domain: FilterDomain, session: FilterSession) {
  const state = session.states[domain];
  const patch = (next: Partial<FilterState>) => session.update(domain, next);
  const ninja = useNinjaFilter({
    value: state.ninja,
    set: (q) => patch({ ninja: q }),
  });
  // Equipment and Accessory options are read the first time the drawer opens or a kept query
  // needs them, like the Ninja options: the Library does not pay for filters nobody uses.
  const [wanted, setWanted] = useState(false);
  const equipmentOptions = useOptions(
    domain === "EQUIPMENT" && (wanted || state.equipment !== undefined),
    equipmentBuilderApi.semanticOptions,
  );
  const equipment = useSemanticFilter(
    equipmentOptions.options,
    equipmentBuilderApi.filter,
    { value: state.equipment, set: (q) => patch({ equipment: q }) },
  );
  const accessoryOptions = useOptions(
    domain === "ACCESSORY" && (wanted || state.accessory !== undefined),
    accessoryBuilderApi.semanticOptions,
  );
  const accessory = useAccessoryFilter(
    accessoryOptions.options,
    accessoryBuilderApi.filter,
    { value: state.accessory, set: (q) => patch({ accessory: q }) },
  );

  const facetCount = (state.role ? 1 : 0) + (state.combat ? 1 : 0);
  const advancedCount =
    domain === "NINJA"
      ? criteriaCount(state.ninja)
      : domain === "EQUIPMENT"
        ? (state.equipment?.criteria.length ?? 0)
        : (state.accessory?.groups.length ?? 0);
  const applied =
    domain === "NINJA"
      ? state.ninja !== undefined
      : domain === "EQUIPMENT"
        ? state.equipment !== undefined
        : state.accessory !== undefined;
  const live =
    domain === "NINJA" ? ninja : domain === "EQUIPMENT" ? equipment : accessory;
  // With a query applied the list waits for Rust's answer: an unanswered query shows nothing.
  const ready = !applied || live.result !== undefined;
  const optionsState =
    domain === "EQUIPMENT"
      ? equipmentOptions
      : domain === "ACCESSORY"
        ? accessoryOptions
        : undefined;
  // A failed query hides the list (it cannot be trusted); failed options only hide the editor.
  const error = applied ? live.error : undefined;
  const optionsError =
    (domain === "NINJA" ? ninja.optionsError : optionsState?.error) || "";
  const retryOptions = () => {
    if (domain === "NINJA") ninja.loadOptions();
    else optionsState?.retry();
  };
  const setOpen = (next: boolean) => {
    if (next) setWanted(true);
    live.setOpen(next);
  };

  let chips: FilterChip[] = [];
  let headline = "";
  if (domain === "NINJA" && state.ninja && ninja.options) {
    chips = chipModel(ninja.options, state.ninja).map((chip) => ({
      text: chip.text,
      remove: () => ninja.removeParts(chip.remove),
    }));
    const stage =
      ninja.options.stages.find((s) => s.stage === state.ninja?.stage)?.label ??
      t("nfAnyAwakening");
    headline = [
      ...(state.ninja.effects.length ? [displayLabel(stage)] : []),
      t(state.ninja.match_mode === "ALL" ? "nfMatchAll" : "nfMatchAny"),
    ].join(" · ");
  } else if (domain === "EQUIPMENT" && state.equipment) {
    const options = equipment.options;
    chips = state.equipment.criteria.map((c, index) => ({
      text: chipText(options, c),
      remove: () => equipment.removeCriterion(index),
    }));
    headline = options.scopes.length
      ? queryHeadline(options, state.equipment)
      : "";
  } else if (domain === "ACCESSORY" && state.accessory) {
    const options = accessory.options;
    chips = state.accessory.groups.map((g) => {
      const scope = options.scopes.find((s) => s.id === g.scope);
      return {
        text: `${displayLabel(scope?.short_label ?? g.scope)}: ${g.criteria.map((c) => chipText(options, c)).join(", ")}`,
        remove: () => accessory.removeGroup(g.scope),
      };
    });
  }

  return {
    domain,
    state,
    role: state.role,
    combat: state.combat,
    setRole: (role: string) => patch({ role }),
    setCombat: (combat: string) => patch({ combat }),
    advancedCount,
    /** Everything that narrows the list: advanced criteria plus the simple Ninja facets. */
    activeCount: advancedCount + facetCount,
    ready,
    error,
    retry: live.retry,
    optionsError,
    retryOptions,
    chips,
    headline,
    /** Changes whenever the applied filters change (a list goes back to its first page). */
    signature: JSON.stringify(state),
    open: live.open,
    setOpen,
    trigger: live.trigger,
    clearAll: () =>
      patch({
        ninja: undefined,
        equipment: undefined,
        accessory: undefined,
        role: "",
        combat: "",
      }),
    /** The Rust answer for one id (always true while no advanced query is applied). */
    allows: (id: string) =>
      domain === "NINJA"
        ? ninja.allows(id)
        : domain === "EQUIPMENT"
          ? equipment.allows(id)
          : accessory.allowsSet(id),
    /** Role / Combat Type, from the typed codes (never from display text). */
    facetsAllow: (role?: string | null, combat?: string | null) =>
      (!state.role || role === state.role) &&
      (!state.combat || combat === state.combat),
    /**
     * Why an entry is listed, as Rust computed it. For a set the stage is information only: it
     * is never copied into a Collection's stage policy.
     */
    reasons: (id: string): string[] => {
      if (domain === "NINJA") {
        const found = ninja.matchFor(id);
        return found && state.ninja ? matchReasons(found, state.ninja) : [];
      }
      if (domain === "EQUIPMENT") {
        const found = equipment.matchFor(id);
        return found
          ? [
              tf("lfMatchesAt", {
                stages: stagesText(found.stages.map((s) => s.stage_label)),
              }),
            ]
          : [];
      }
      return (accessory.result?.groups ?? []).flatMap((g) => {
        const found = g.matches.find((m) => m.set_id === id);
        return found
          ? [
              tf("lfGroupMatchesAt", {
                scope: displayLabel(g.short_label),
                stages: stagesText(found.stages.map((s) => s.stage_label)),
              }),
            ]
          : [];
      });
    },
    drawer: (): ReactNode =>
      domain === "NINJA" ? (
        <NinjaFiltersDrawer filter={ninja} />
      ) : !optionsState?.options ? (
        live.open && (
          <DrawerFrame
            trigger={live.trigger}
            onClose={() => live.setOpen(false)}
          >
            {optionsState?.error ? (
              <div role="alert" className="error">
                {optionsState.error}{" "}
                <button type="button" onClick={retryOptions}>
                  {t("retry")}
                </button>
              </div>
            ) : (
              <p role="status">{t("lfLoadingOptions")}</p>
            )}
          </DrawerFrame>
        )
      ) : domain === "EQUIPMENT" ? (
        <AdvancedFiltersDrawer filter={equipment} />
      ) : (
        <AccessoryFiltersDrawer
          filter={accessory}
          showProjection={false}
          intro={t("lfAccessoryIntro")}
        />
      ),
    /** The full audit of a set's match, for a detail pane (sets only). */
    explanation: (id: string): ReactNode => {
      if (domain === "EQUIPMENT") {
        const found = equipment.matchFor(id);
        return found ? (
          <MatchExplanation
            options={equipment.options}
            match={found}
            headline={
              state.equipment &&
              queryHeadline(equipment.options, state.equipment)
            }
          />
        ) : null;
      }
      if (domain === "ACCESSORY") {
        const parts = (accessory.result?.groups ?? []).flatMap((g) => {
          const found = g.matches.find((m) => m.set_id === id);
          const group = state.accessory?.groups.find(
            (x) => x.scope === g.scope,
          );
          return found
            ? [
                <MatchExplanation
                  key={g.scope}
                  options={accessory.options}
                  match={found}
                  headline={group && groupHeadline(accessory.options, group)}
                />,
              ]
            : [];
        });
        return parts.length ? parts : null;
      }
      return null;
    },
  };
}
export type LibraryFilter = ReturnType<typeof useLibraryFilter>;

/** The display names of the typed values present in a list, in first-seen order. */
export function facetChoices(
  rows: { code?: string | null; label?: string | null }[],
) {
  const seen = new Map<string, string>();
  for (const row of rows)
    if (row.code && !seen.has(row.code))
      seen.set(row.code, row.label ?? row.code);
  return [...seen.entries()].sort((a, b) => a[1].localeCompare(b[1]));
}
export const summaryFacets = (rows: Summary[]) => ({
  roles: facetChoices(rows.map((r) => ({ code: r.role_code, label: r.role }))),
  combats: facetChoices(
    rows.map((r) => ({ code: r.combat_type_code, label: r.combat_type })),
  ),
});

/**
 * Filter controls under a list's search box: the simple Ninja facets, the Advanced filters
 * button, Clear all, the applied criteria as removable chips and the state of the query.
 */
export function LibraryFilterBar({
  filter,
  roles = [],
  combats = [],
}: {
  filter: LibraryFilter;
  roles?: [string, string][];
  combats?: [string, string][];
}) {
  return (
    <div className="library-filters">
      {filter.domain === "NINJA" && (
        <div className="library-facets">
          <select
            aria-label={t("lfRole")}
            value={filter.role}
            onChange={(e) => filter.setRole(e.target.value)}
          >
            <option value="">{t("filterRole")}</option>
            {roles.map(([code, label]) => (
              <option key={code} value={code}>
                {displayLabel(label)}
              </option>
            ))}
          </select>
          <select
            aria-label={t("lfCombat")}
            value={filter.combat}
            onChange={(e) => filter.setCombat(e.target.value)}
          >
            <option value="">{t("filterCombat")}</option>
            {combats.map(([code, label]) => (
              <option key={code} value={code}>
                {displayLabel(label)}
              </option>
            ))}
          </select>
        </div>
      )}
      <div className="library-filter-actions">
        <button
          ref={filter.trigger}
          type="button"
          className="advanced-filters-button"
          aria-haspopup="dialog"
          aria-expanded={filter.open}
          onClick={() => filter.setOpen(true)}
        >
          {filter.advancedCount
            ? tf("lfAdvancedActive", { count: filter.advancedCount })
            : t("lfAdvanced")}
        </button>
        {filter.activeCount > 0 && (
          <button type="button" onClick={filter.clearAll}>
            {tf("lfClearAllActive", { count: filter.activeCount })}
          </button>
        )}
      </div>
      {filter.chips.length > 0 && (
        <section aria-label={t("lfActive")}>
          {filter.headline && (
            <p className="semantic-headline">
              <strong>{filter.headline}</strong>
            </p>
          )}
          <ul className="chips">
            {filter.chips.map((chip, index) => (
              <li key={`${chip.text}-${index}`} className="chip">
                <span>{chip.text}</span>
                <button
                  type="button"
                  aria-label={tf("sfRemoveChip", { chip: chip.text })}
                  onClick={chip.remove}
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
      {filter.error ? (
        <div role="alert" className="error">
          {filter.error}{" "}
          <button type="button" onClick={filter.retry}>
            {t("retry")}
          </button>
        </div>
      ) : !filter.ready ? (
        <p className="muted" role="status">
          {t("lfApplying")}
        </p>
      ) : filter.optionsError && filter.domain !== "NINJA" ? (
        <div role="alert" className="error">
          {filter.optionsError}{" "}
          <button type="button" onClick={filter.retryOptions}>
            {t("retry")}
          </button>
        </div>
      ) : null}
      {filter.drawer()}
    </div>
  );
}

/** Why an entry is listed: up to three lines, the rest collapsed. */
export function ReasonLines({
  lines,
  max = 3,
}: {
  lines: string[];
  max?: number;
}) {
  if (!lines.length) return null;
  return (
    <span className="match-reasons">
      {lines.slice(0, max).map((line) => (
        <small key={line}>{line}</small>
      ))}
      {lines.length > max && (
        <small>{tf("nfReasonMore", { count: lines.length - max })}</small>
      )}
    </span>
  );
}
