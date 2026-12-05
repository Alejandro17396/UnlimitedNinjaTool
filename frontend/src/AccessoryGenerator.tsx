import { GeneratorFilters } from "./GeneratorFilters";
import {
  GeneratorBrowser,
  emptyBrowserState,
  type BrowserState,
  type BrowserControls,
} from "./GeneratorBrowser";
import { useLocale } from "./i18n";
import { engineText, sourceLabel } from "./i18n/engine-presentation";
import { displayLabel } from "./i18n/presentation";
import {
  useEffect,
  useCallback,
  useState,
  type Dispatch,
  type SetStateAction,
} from "react";
import {
  accessoryGeneratorApi,
  type AccessoryGeneratedLoadout,
  type AccessoryGeneratorOptions,
  type AccessoryGeneratorPage,
  type AccessoryGeneratorQuery,
  type AccessoryLoadout,
  type ContributionSource,
  type MatchMode,
  type Relevance,
  type SemanticOptions,
  type SortKey,
} from "./api";
import {
  CandidateSourceSelect,
  sourceReady,
  type ResolvedSource,
} from "./CandidateSourceSelect";
import {
  ALL_SOURCE,
  maximumPoolOf,
  type CandidateSource,
  type ResolvedPool,
} from "./collectionsApi";
import {
  CombinationPager,
  SearchNotices,
  SearchProgress,
  SearchSummary,
  busy,
  count,
  firstNumber,
  type GeneratorSearch,
  type GeneratorSearchController,
} from "./generatorSearch";
import { t, tf, resolveUiText, type UiText } from "./i18n";
import { PopoverProvider } from "./PopoverProvider";
import {
  SortOrder,
  describeSort,
  reconcileSort,
  sortTargets,
  toSortKeys,
  type DraftSort,
} from "./SortOrder";
import { occupiedCount, sameSelections } from "./SavedLoadouts";
import {
  CriteriaEditor,
  blankCriterion,
  chipText,
  defaultKind,
  statOf,
  validNumber,
  type DraftCriterion,
} from "./SemanticFilters";
import { useBuilderOptions } from "./useBuilderOptions";
import { StatMaximum } from "./StatMaximum";
import { statMaximumApi } from "./api";

/**
 * The Accessory Generator (M9): finds complete eight-piece Accessory loadouts, with all four pairs
 * active, whose total satisfies the criteria, and presents them at three levels. A structural
 * combination is only the set of each of the four pairs (Force, Chakra, Agility, Power); its stage
 * profiles are the mechanically different results that stages produce inside it (the stage of each
 * pair bonus and of the Full Set bonus that are really active, and what the criteria add up to);
 * every profile stands for its concrete variants, the exact piece and stage of every slot, all of
 * which are kept. Rust decides which results qualify, the grouping into the three levels, their
 * order, every total and count, the order of the concrete variants and where the search resumes;
 * this file only edits the criteria, the contribution source and the relevance mode, asks for pages
 * (of combinations, and of ONE page of concrete variants at a time), follows the cursors and renders
 * what Rust answered, including the contextual preview of each piece of a variant, which is the
 * Accessory Builder's own component fed with Rust's resolution of that exact loadout. It never
 * groups, compares or classifies a contribution. Nothing here is persisted: a loadout is kept only
 * by copying it to the Accessory Builder or to Saved Loadouts.
 */

const COMBINATIONS_PAGE_SIZE = 10;

/**
 * One search: its frozen query, the pages of Structural Combinations Rust expanded from its ranking
 * and which one is shown (see `generatorSearch.tsx`).
 */
export type AccessorySearchState = GeneratorSearch<
  AccessoryGeneratorQuery,
  AccessoryGeneratorPage
>;
export type AccessorySearchController = GeneratorSearchController<
  AccessoryGeneratorQuery,
  AccessoryGeneratorPage,
  AccessoryGeneratorSession
>;
/** Viewer state and visited windows belong to this search, never to another profile/query. */
export const emptyAccessoryGeneratorUi = emptyBrowserState;

/** The generator's session draft: it survives navigation, not an application restart. */
export interface AccessoryGeneratorSession {
  /** Last known options also present an existing search when its Collection is deleted. */
  options?: AccessoryGeneratorOptions;
  match_mode: MatchMode;
  criteria: DraftCriterion[];
  source: ContributionSource;
  relevance: Relevance;
  /** Where the next search takes its candidates from: All (default) or a Collection. */
  candidates: CandidateSource;
  /** The first criterion row is offered once, when the options first arrive. */
  seeded: boolean;
  /** The order being composed (Order results); empty is the default order. */
  sort: DraftSort[];
  /** Said once after the contribution source changed the criteria on offer. */
  notice?: UiText;
  search?: AccessorySearchState;
  /** Per-combination/profile selections, expansion and visited variant windows, kept in session. */
  ui: BrowserState;
}
export const emptyAccessoryGeneratorSession =
  (): AccessoryGeneratorSession => ({
    match_mode: "ALL",
    criteria: [],
    source: "SET_BONUSES",
    relevance: "ANY_VALID",
    candidates: ALL_SOURCE,
    seeded: false,
    sort: [],
    ui: emptyAccessoryGeneratorUi(),
  });

/** The criteria on offer depend on what is measured: bonuses only, or pieces and bonuses. */
const semanticOptionsOf = (
  options: AccessoryGeneratorOptions,
  source: ContributionSource,
): SemanticOptions => ({
  scopes: [],
  stages: [],
  stats: source === "SET_BONUSES" ? options.bonus_stats : options.total_stats,
});
const toQuery = (
  session: AccessoryGeneratorSession,
): AccessoryGeneratorQuery => ({
  match_mode: session.match_mode,
  criteria: session.criteria.map((c) => ({
    stat_id: c.stat_id,
    kind: c.kind,
    comparator: c.comparator,
    value: Number(c.value),
  })),
  source: session.source,
  relevance: session.relevance,
});
const copyLoadout = (loadout: AccessoryLoadout): AccessoryLoadout =>
  JSON.parse(JSON.stringify(loadout));
const sourceText = (source: ContributionSource) =>
  t(source === "SET_BONUSES" ? "agSourceBonuses" : "agSourceTotal");
const relevanceText = (relevance: Relevance) =>
  t(relevance === "ANY_VALID" ? "agRelevanceAny" : "agRelevanceEvery");

/** A radio group of two or three choices, each with its explanation. */
function Choice<T extends string>({
  legend,
  value,
  onChange,
  choices,
  name,
}: {
  legend: string;
  value: T;
  onChange: (value: T) => void;
  choices: { value: T; label: string; hint: string }[];
  name: string;
}) {
  return (
    <label className="gx-mode">
      <span>{legend}</span>
      <select
        name={name}
        value={value}
        onChange={(event) => onChange(event.target.value as T)}
        aria-describedby={name + "-hint"}
      >
        {choices.map((c) => (
          <option key={c.value} value={c.value}>
            {c.label}
          </option>
        ))}
      </select>
      <small id={name + "-hint"}>
        {choices.find((c) => c.value === value)?.hint}
      </small>
    </label>
  );
}

export function AccessoryGenerator({
  session,
  update,
  controller,
  builderDraft,
  onOpenInBuilder,
}: {
  session: AccessoryGeneratorSession;
  update: Dispatch<SetStateAction<AccessoryGeneratorSession>>;
  /** Starts searches and moves between pages; it lives in the application, above this view. */
  controller: AccessorySearchController;
  /** The Accessory Builder's current draft, to avoid replacing it silently. */
  builderDraft: AccessoryLoadout;
  /** Receives a COPY of a loadout; the builder then owns it (no live link). */
  onOpenInBuilder: (loadout: AccessoryLoadout) => void;
}) {
  // The options describe the Candidate Source of the form: another source asks for them again.
  const options = useBuilderOptions(
    () => accessoryGeneratorApi.options(session.candidates),
    JSON.stringify(session.candidates),
  );
  const data = options.data ?? session.options;
  useEffect(() => {
    if (options.data) update((s) => ({ ...s, options: options.data }));
  }, [options.data, update]);
  const es = useLocale() === "es";
  const [editing, setEditing] = useState(!session.search);
  const [resolved, setResolved] = useState<ResolvedSource>();
  // Options that belong to the source on screen (not the previous one still being replaced).
  const current = !options.loading && !options.error;
  const sourceOk = current && sourceReady(resolved, session.candidates);
  const semantic = data && semanticOptionsOf(data, session.source);
  useEffect(() => {
    if (data && !session.seeded)
      update((s) => {
        if (s.seeded) return s;
        const stats = semanticOptionsOf(data, s.source);
        return {
          ...s,
          seeded: true,
          criteria: s.criteria.length
            ? s.criteria
            : stats.stats.length
              ? [blankCriterion(stats)]
              : [],
        };
      });
  }, [data, session.seeded, update]);

  // Changing the source changes which stats exist: criteria that name a stat the new source cannot
  // supply are removed, and the user is told how many.
  const changeSource = (source: ContributionSource) => {
    if (!data) return;
    const stats = semanticOptionsOf(data, source);
    update((s) => {
      const kept = s.criteria
        .filter((c) => statOf(stats, c.stat_id))
        .map((c) => {
          const stat = statOf(stats, c.stat_id);
          const known = stat?.kinds.some((k) => k.id === c.kind);
          return known || stat?.kinds.length === 1
            ? c
            : { ...c, kind: defaultKind(stat) };
        });
      const dropped = s.criteria.length - kept.length;
      return {
        ...s,
        source,
        // An order can only name what the new source offers.
        sort: reconcileSort(
          s.sort,
          sortTargets(
            stats.stats,
            (source === "SET_BONUSES" ? data.sort_bonus : data.sort_total)
              .groups,
          ),
        ),
        criteria: kept,
        notice: dropped
          ? () => tf("agSourceDropped", { count: dropped })
          : undefined,
      };
    });
  };

  const valid =
    session.criteria.length > 0 &&
    session.criteria.every((c) => validNumber(c.value));
  const tooMany = !!data && session.criteria.length > data.max_criteria;
  const setUi = useCallback(
    (change: (ui: BrowserState) => BrowserState) =>
      update((s) => ({ ...s, ui: change(s.ui) })),
    [update],
  );
  // The same query over the same frozen pool, ranked in another order. It never reads the form:
  // the criteria edited since Generate are not applied by changing the order.
  const search = session.search;
  const resort = (keys: SortKey[]) => {
    if (!search?.pool) return;
    void controller.start(
      search.query,
      search.pageSize,
      (s) => ({ ...s, ui: emptyAccessoryGeneratorUi() }),
      search.source,
      keys,
      search.pool.frozen,
    );
  };

  return (
    <PopoverProvider scope="accessory-generator">
      <section
        className="gen-workbench equipment-generator accessory-generator"
        aria-label={t("AccessoryGenerator")}
      >
        <header className="gx-heading">
          <div>
            <h1>{t("AccessoryGenerator")}</h1>
          </div>
        </header>
        {data && (
          <div className="gx-querybar">
            <div className="gx-query-summary">
              <div className="gx-chips">
                <strong>
                  {t(
                    session.match_mode === "ALL" ? "sfMatchAll" : "sfMatchAny",
                  )}
                </strong>
                {session.criteria.map((c) => (
                  <span key={c.key}>
                    {c.value !== ""
                      ? chipText(semantic!, { ...c, value: Number(c.value) })
                      : displayLabel(
                          statOf(semantic!, c.stat_id)?.label ?? c.stat_id,
                        )}
                  </span>
                ))}
              </div>
              <small>
                {session.candidates.type === "ALL"
                  ? t("coWholeCatalogue")
                  : sourceLabel(data.source?.label ?? "")}{" "}
                ·{" "}
                {sourceText(session.source) +
                  " · " +
                  relevanceText(session.relevance)}
                {session.sort.length > 0 && " · " + t("soTitle")}
              </small>
            </div>
            <button
              aria-expanded={editing}
              onClick={() => setEditing(!editing)}
            >
              {editing
                ? es
                  ? "Cerrar filtros"
                  : "Close filters"
                : es
                  ? "Editar filtros"
                  : "Edit filters"}
            </button>
            <div className="generator-actions">
              <button
                type="button"
                className="primary"
                disabled={!valid || tooMany || !sourceOk}
                onClick={() => {
                  setEditing(false);
                  void controller.start(
                    toQuery(session),
                    COMBINATIONS_PAGE_SIZE,
                    (s) => ({ ...s, ui: emptyAccessoryGeneratorUi() }),
                    session.candidates,
                    toSortKeys(session.sort),
                  );
                }}
              >
                {t("egGenerate")}
              </button>
            </div>
          </div>
        )}
        <div className="gx-filterbody" hidden={!editing && !!data}>
          {options.error && (
            <div role="alert" className="error">
              {engineText(options.error)}{" "}
              <button onClick={options.retry}>{t("retry")}</button>
            </div>
          )}
          {!data && !options.error && <p role="status">{t("agLoading")}</p>}

          <GeneratorFilters
            accessory={true}
            count={session.criteria.length}
            sortCount={session.sort.length}
            criteria={
              data &&
              semantic && (
                <>
                  <div className="drawer-fields">
                    <label htmlFor="accessory-generator-match">
                      {t("sfMatchMode")}
                    </label>
                    <select
                      id="accessory-generator-match"
                      value={session.match_mode}
                      onChange={(e) =>
                        update((s) => ({
                          ...s,
                          match_mode: e.target.value as MatchMode,
                        }))
                      }
                    >
                      <option value="ALL">{t("sfMatchAll")}</option>
                      <option value="ANY">{t("sfMatchAny")}</option>
                    </select>
                  </div>
                  <CriteriaEditor
                    options={semantic}
                    criteria={session.criteria}
                    onChange={(criteria) =>
                      update((s) => ({ ...s, criteria, notice: undefined }))
                    }
                    maximumAction={(c) => {
                      const stat = semantic.stats.find(
                        (s) => s.stat_id === c.stat_id,
                      );
                      const kind =
                        stat?.kinds.find((k) => k.id === c.kind) ??
                        stat?.kinds[0];
                      if (!stat || !kind) return null;
                      const objective = {
                        stat_id: c.stat_id,
                        kind_id: kind.id,
                      };
                      const scope = {
                        source: session.source,
                        relevance: session.relevance,
                        relevance_criteria:
                          session.relevance === "EVERY_SET_CONTRIBUTES"
                            ? session.criteria.map(
                                ({ stat_id, kind, comparator }) => ({
                                  stat_id,
                                  kind,
                                  comparator,
                                }),
                              )
                            : [],
                      };
                      return (
                        <StatMaximum
                          key={JSON.stringify([
                            objective,
                            scope,
                            data.pool_identity ?? data.pool_scope,
                            session.candidates,
                          ])}
                          objective={objective}
                          label={stat.label}
                          kindLabel={kind.label}
                          scopeLabel={`${data.source?.label ?? "All Accessories"} · Active Pairs · ${session.source === "SET_BONUSES" ? "Set bonuses" : "Total Accessories"} · ${session.relevance === "ANY_VALID" ? "Any valid combination" : "Every set contributes to the selected criteria"}`}
                          disabled={!sourceOk}
                          calculate={() =>
                            // The pool of the form at this moment, resolved by Rust.
                            statMaximumApi.accessory(
                              objective,
                              scope,
                              maximumPoolOf(session.candidates),
                            )
                          }
                          builderDraft={builderDraft}
                          onOpenInBuilder={onOpenInBuilder}
                        />
                      );
                    }}
                  />
                  {!valid && session.criteria.length > 0 && (
                    <p className="muted" role="status">
                      {t("sfInvalid")}
                    </p>
                  )}
                  {tooMany && (
                    <p className="muted" role="status">
                      {tf("egTooMany", { max: data.max_criteria })}
                    </p>
                  )}

                  <details className="gx-filterhelp">
                    <summary>
                      {es
                        ? "Cómo se evalúan los criterios"
                        : "How criteria work"}
                    </summary>
                    <p>{t("agCriteriaHint")}</p>
                  </details>
                </>
              )
            }
            scope={
              <>
                <CandidateSourceSelect
                  domain="ACCESSORY"
                  noun={t("coNounAccessories")}
                  value={session.candidates}
                  onChange={(candidates) =>
                    update((s) => ({ ...s, candidates }))
                  }
                  onResolved={setResolved}
                />
                {data && semantic && (
                  <>
                    <section
                      className="generator-search-settings"
                      aria-labelledby="accessory-search-settings"
                    >
                      <h3 id="accessory-search-settings">
                        {t("agSearchSettings")}
                      </h3>
                      <Choice<ContributionSource>
                        name="accessory-source"
                        legend={t("agSource")}
                        value={session.source}
                        onChange={changeSource}
                        choices={[
                          {
                            value: "SET_BONUSES",
                            label: t("agSourceBonuses"),
                            hint: t("agSourceBonusesHint"),
                          },
                          {
                            value: "TOTAL_ACCESSORY",
                            label: t("agSourceTotal"),
                            hint: t("agSourceTotalHint"),
                          },
                        ]}
                      />
                      <Choice<Relevance>
                        name="accessory-relevance"
                        legend={t("agRelevance")}
                        value={session.relevance}
                        onChange={(relevance) =>
                          update((s) => ({ ...s, relevance }))
                        }
                        choices={[
                          {
                            value: "ANY_VALID",
                            label: t("agRelevanceAny"),
                            hint: t("agRelevanceAnyHint"),
                          },
                          {
                            value: "EVERY_SET_CONTRIBUTES",
                            label: t("agRelevanceEvery"),
                            hint: t("agRelevanceEveryHint"),
                          },
                        ]}
                      />
                    </section>

                    {current && (
                      <p className="muted" data-testid="pool-scope">
                        {tf("agPool", {
                          source:
                            session.candidates.type === "ALL"
                              ? t("coWholeCatalogue")
                              : sourceLabel(data.source.label),
                          count: count(data.pool_size),
                          sets: count(data.set_count),
                          space: count(data.search_space),
                        })}
                      </p>
                    )}
                  </>
                )}
              </>
            }
            order={
              data &&
              semantic && (
                <SortOrder
                  inline
                  stats={semantic.stats}
                  options={
                    session.source === "SET_BONUSES"
                      ? data.sort_bonus
                      : data.sort_total
                  }
                  rows={session.sort}
                  onChange={(sort) => update((s) => ({ ...s, sort }))}
                  applied={search?.sort ?? []}
                  hasResults={!!search?.pool}
                  busy={!!search && busy(search)}
                  onApply={() => resort(toSortKeys(session.sort))}
                  onReset={() => {
                    update((s) => ({ ...s, sort: [] }));
                    if (search?.pool && search.sort.length) resort([]);
                  }}
                />
              )
            }
          />
          {session.notice && (
            <p role="status" className="muted">
              {engineText(resolveUiText(session.notice))}
            </p>
          )}
        </div>
        {data && (
          <Results
            options={data}
            search={session.search}
            controller={controller}
            builderDraft={builderDraft}
            onOpenInBuilder={onOpenInBuilder}
            ui={session.ui}
            setUi={setUi}
          />
        )}
      </section>
    </PopoverProvider>
  );
}

/** What the view remembers about what is open, so that leaving it and coming back keeps it. */
function Results({
  options,
  search,
  controller,
  builderDraft,
  onOpenInBuilder,
  ui,
  setUi,
}: {
  options: AccessoryGeneratorOptions;
  search?: AccessorySearchState;
  controller: AccessorySearchController;
  builderDraft: AccessoryLoadout;
  onOpenInBuilder: (loadout: AccessoryLoadout) => void;
} & BrowserControls) {
  const es = useLocale() === "es";
  if (!search)
    return (
      <p className="gx-empty">
        {es
          ? "Elige los criterios y pulsa Generar combinaciones."
          : "Choose your criteria and generate combinations."}
      </p>
    );
  // Chips read the stats of the source the search was started with, not the form's current one.
  const semantic = semanticOptionsOf(options, search.query.source);
  const visible = search.pages[search.page]?.combinations ?? [];
  const first = firstNumber(search);
  const pager = (
    <CombinationPager
      search={search}
      onPage={(page) => controller.go(search, page)}
    />
  );
  const headline = search.query.criteria
    .map((c) => chipText(semantic, c))
    .join(
      search.query.match_mode === "ALL"
        ? es
          ? " y "
          : " and "
        : es
          ? " o "
          : " or ",
    );
  const emptySlots = search.stats?.empty_slots ?? [];
  const emptyPairs = search.stats?.empty_pairs ?? [];
  return (
    <section
      className="generator-results"
      role="region"
      aria-label={t("egResults")}
      aria-busy={busy(search)}
    >
      <div className="gx-applied">
        <strong>
          {count(search.total)} {es ? "combinaciones" : "combinations"}
          {search.progress && search.progress.status !== "COMPLETE"
            ? " · " + (es ? "parcial" : "partial")
            : ""}
        </strong>
        <span>
          {tf("agResultsFor", {
            query: headline,
            source: sourceText(search.query.source),
            relevance: relevanceText(search.query.relevance),
          })}
        </span>
      </div>
      <details className="gx-method">
        <summary>{es ? "Detalles de la búsqueda" : "Search details"}</summary>
        <FrozenPoolNote pool={search.pool} />
        <p className="muted generator-levels">{t("agLevels")}</p>
        <p className="muted generator-order" data-testid="combinations-order">
          {search.sort.length
            ? tf("soOrderCombinations", {
                order: describeSort(
                  search.sort,
                  sortTargets(
                    semantic.stats,
                    (search.query.source === "SET_BONUSES"
                      ? options.sort_bonus
                      : options.sort_total
                    ).groups,
                  ),
                ),
              })
            : t("agOrderCombinations")}
        </p>
        <SearchSummary search={search} />
      </details>
      <SearchProgress search={search} controller={controller} />
      <details
        className="gx-notices"
        open={
          !!search.error ||
          search.progress?.status === "INCOMPLETE" ||
          search.progress?.status === "CANCELLED" ||
          !visible.length
        }
      >
        <summary>{es ? "Estado y avisos" : "Status and notices"}</summary>
        <SearchNotices
          search={search}
          emptyNotice={
            emptySlots.length
              ? tf("egNoCandidates", { slots: emptySlots.join(", ") })
              : emptyPairs.length
                ? tf("agNoCandidates", { pairs: emptyPairs.join(", ") })
                : null
          }
          onRetry={() =>
            search.pages[1] && !search.progress
              ? controller.go(search, search.requested)
              : controller.start(
                  search.query,
                  search.pageSize,
                  (s) => ({
                    ...s,
                    ui: emptyAccessoryGeneratorUi(),
                  }),
                  search.source,
                  search.sort,
                  search.pool?.frozen ?? search.intendedPool,
                )
          }
        />
      </details>
      {search.pool && (
        <GeneratorBrowser
          key={search.generation + "-" + search.page}
          items={visible}
          first={first}
          pager={pager}
          ui={ui}
          setUi={setUi}
          load={(i, p, page, limit) =>
            accessoryGeneratorApi.variants({
              query: search.query,
              sort: search.sort,
              pool: search.pool!.frozen,
              profile: visible[i].profiles[p].key,
              page,
              limit,
            })
          }
          onUse={(v) =>
            onOpenInBuilder(
              copyLoadout((v as AccessoryGeneratedLoadout).loadout),
            )
          }
          needsConfirm={(v) =>
            occupiedCount(builderDraft) > 0 &&
            !sameSelections(
              builderDraft,
              (v as AccessoryGeneratedLoadout).loadout,
            )
          }
        />
      )}
    </section>
  );
}

/** Where the candidates of the search came from, as Rust froze them when it started. */
function FrozenPoolNote({ pool }: { pool?: ResolvedPool }) {
  if (!pool) return null;
  const info = pool.info;
  return (
    <p className="muted frozen-pool" data-testid="frozen-pool">
      {tf("coFrozenPool", { label: sourceLabel(info.label) })}
      {info.kind === "COLLECTION" &&
        ` · ${tf("coFrozenPoolUsable", {
          usable: info.members_usable,
          total: info.members_total,
        })}`}
      {info.kind === "COLLECTION" && ` · ${t("coFrozenNote")}`}
    </p>
  );
}
