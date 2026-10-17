import { CompareButton } from "./Comparison";
import {
  engineText,
  sourceLabel,
  contributionLabel,
} from "./i18n/engine-presentation";
import { displayLabel } from "./i18n/presentation";
import {
  useEffect,
  useCallback,
  useRef,
  useState,
  type Dispatch,
  type MouseEvent,
  type SetStateAction,
} from "react";
import {
  accessoryGeneratorApi,
  errorMessage,
  savedAccessoryApi,
  type AccessoryGeneratedCombination,
  type AccessoryGeneratedLoadout,
  type AccessoryGeneratorOptions,
  type AccessoryGeneratorPage,
  type AccessoryGeneratorQuery,
  type AccessoryLoadout,
  type AccessoryStageProfile,
  type AccessoryVariantsPage,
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
import { CollapsibleSection } from "./CollapsibleSection";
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
  SearchPoolContext,
  SearchSortContext,
  SearchSummary,
  busy,
  count,
  firstNumber,
  profilesText,
  upper,
  useSearchPool,
  useSearchSort,
  variantsText,
  type GeneratorSearch,
  type GeneratorSearchController,
} from "./generatorSearch";
import { t, tf, useUiTextState, resolveUiText, type UiText } from "./i18n";
import { DetailsPopover } from "./ItemDetailsPopover";
import { Media } from "./Media";
import { LoadoutPreview } from "./PiecePreview";
import { PopoverProvider } from "./PopoverProvider";
import {
  SortOrder,
  SortValues,
  describeSort,
  reconcileSort,
  sortTargets,
  toSortKeys,
  type DraftSort,
} from "./SortOrder";
import { ConfirmDialog, NameDialog } from "./SavedDialogs";
import { occupiedCount, sameSelections } from "./SavedLoadouts";
import {
  CriteriaEditor,
  SYMBOL,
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
interface AccessoryGeneratorUi {
  combinations: Record<string, { open: boolean; profile: number }>;
  profiles: Record<
    string,
    {
      open: boolean;
      variant: number;
      windows: Record<number, AccessoryVariantsPage>;
    }
  >;
}
export const emptyAccessoryGeneratorUi = (): AccessoryGeneratorUi => ({
  combinations: {},
  profiles: {},
});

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
  ui: AccessoryGeneratorUi;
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
    <fieldset className="generator-choice">
      <legend>{legend}</legend>
      {choices.map((c) => (
        <label
          key={c.value}
          className={
            value === c.value
              ? "generator-choice-option selected"
              : "generator-choice-option"
          }
        >
          <input
            type="radio"
            name={name}
            value={c.value}
            checked={value === c.value}
            aria-label={c.label}
            aria-describedby={`${name}-${c.value}-hint`}
            onChange={() => onChange(c.value)}
          />
          <span>
            <b>{c.label}</b>
            <small id={`${name}-${c.value}-hint`} className="muted">
              {c.hint}
            </small>
          </span>
        </label>
      ))}
    </fieldset>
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
    (change: (ui: AccessoryGeneratorUi) => AccessoryGeneratorUi) =>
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
        className="equipment-generator accessory-generator"
        aria-label={t("AccessoryGenerator")}
      >
        <header className="builder-heading">
          <div>
            <span className="eyebrow">{t("agEyebrow")}</span>
            <h1>{t("AccessoryGenerator")}</h1>
            <p className="muted">{t("agIntro")}</p>
          </div>
        </header>
        <p className="notice">{t("agNotice")}</p>
        <CandidateSourceSelect
          domain="ACCESSORY"
          noun={t("coNounAccessories")}
          value={session.candidates}
          onChange={(candidates) => update((s) => ({ ...s, candidates }))}
          onResolved={setResolved}
        />
        {options.error && (
          <div role="alert" className="error">
            {engineText(options.error)}{" "}
            <button onClick={options.retry}>{t("retry")}</button>
          </div>
        )}
        {!data && !options.error && <p role="status">{t("agLoading")}</p>}
        {data && semantic && (
          <>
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
            <CollapsibleSection
              label={t("egCriteria")}
              className="generator-criteria"
              summary={tf(
                session.criteria.length === 1
                  ? "egCriterionCount"
                  : "egCriteriaCount",
                { count: session.criteria.length },
              )}
            >
              <p className="muted">{t("agCriteriaHint")}</p>
              <section
                className="generator-search-settings"
                aria-labelledby="accessory-search-settings"
              >
                <h3 id="accessory-search-settings">{t("agSearchSettings")}</h3>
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
                  onChange={(relevance) => update((s) => ({ ...s, relevance }))}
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
              {session.notice && (
                <p role="status" className="muted">
                  {engineText(resolveUiText(session.notice))}
                </p>
              )}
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
                    stat?.kinds.find((k) => k.id === c.kind) ?? stat?.kinds[0];
                  if (!stat || !kind) return null;
                  const objective = { stat_id: c.stat_id, kind_id: kind.id };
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
              <div className="generator-actions">
                <button
                  type="button"
                  className="primary"
                  disabled={!valid || tooMany || !sourceOk}
                  onClick={() =>
                    controller.start(
                      toQuery(session),
                      COMBINATIONS_PAGE_SIZE,
                      (s) => ({ ...s, ui: emptyAccessoryGeneratorUi() }),
                      session.candidates,
                      toSortKeys(session.sort),
                    )
                  }
                >
                  {t("egGenerate")}
                </button>
              </div>
            </CollapsibleSection>
            <SortOrder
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
            <Results
              options={data}
              search={session.search}
              controller={controller}
              builderDraft={builderDraft}
              onOpenInBuilder={onOpenInBuilder}
              ui={session.ui}
              setUi={setUi}
            />
          </>
        )}
      </section>
    </PopoverProvider>
  );
}

/** What the view remembers about what is open, so that leaving it and coming back keeps it. */
interface UiProps {
  ui: AccessoryGeneratorUi;
  setUi: (change: (ui: AccessoryGeneratorUi) => AccessoryGeneratorUi) => void;
}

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
} & UiProps) {
  if (!search) return null;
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
    .join(search.query.match_mode === "ALL" ? " AND " : " OR ");
  const emptySlots = search.stats?.empty_slots ?? [];
  const emptyPairs = search.stats?.empty_pairs ?? [];
  return (
    <section
      className="generator-results"
      role="region"
      aria-label={t("egResults")}
      aria-busy={busy(search)}
    >
      <h2>{t("egResults")}</h2>
      <p className="muted">
        {tf("agResultsFor", {
          query: headline,
          source: sourceText(search.query.source),
          relevance: relevanceText(search.query.relevance),
        })}
      </p>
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
      <SearchProgress search={search} controller={controller} />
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
      {pager}
      <SearchPoolContext.Provider value={search.pool?.frozen}>
        <SearchSortContext.Provider value={search.sort}>
          <ol className="generated-list" start={first}>
            {visible.map((combination, index) => (
              <CombinationCard
                key={combination.id}
                combination={combination}
                query={search.query}
                number={first + index}
                pageSize={options.variants_page_size}
                options={semantic}
                builderDraft={builderDraft}
                onOpenInBuilder={onOpenInBuilder}
                ordered={search.sort.length > 0}
                ui={ui}
                setUi={setUi}
              />
            ))}
          </ol>
        </SearchSortContext.Provider>
      </SearchPoolContext.Provider>
      {pager}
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

/** Fetch only a missing six-variant window. Visited windows live in the session per profile. */
function useVariantsPage(
  profile: AccessoryStageProfile,
  query: AccessoryGeneratorQuery,
  size: number,
  page: number,
  enabled: boolean,
  ui: AccessoryGeneratorUi,
  setUi: UiProps["setUi"],
) {
  const cached = ui.profiles[profile.id]?.windows[page];
  const [state, setState] = useState<{
    page: number;
    status: "idle" | "loading" | "failed";
    error?: UiText;
  }>({ page, status: "idle" });
  const [attempt, setAttempt] = useState(0);
  // The pool the search froze and the order it was ranked by: variants never leave either.
  const pool = useSearchPool();
  const sort = useSearchSort();
  useEffect(() => {
    if (!enabled || cached || !pool) return;
    let current = true;
    setState({ page, status: "loading" });
    accessoryGeneratorApi
      .variants({ query, sort, pool, profile: profile.key, page, limit: size })
      .then((data) => {
        if (!current) return;
        setUi((u) => {
          const previous = u.profiles[profile.id] ?? {
            open: true,
            variant: 1,
            windows: {},
          };
          return {
            ...u,
            profiles: {
              ...u.profiles,
              [profile.id]: {
                ...previous,
                windows: { ...previous.windows, [page]: data },
              },
            },
          };
        });
        setState({ page, status: "idle" });
      })
      .catch((error) => {
        if (current)
          setState({
            page,
            status: "failed",
            error: () => errorMessage(error),
          });
      });
    return () => {
      current = false;
    };
  }, [
    profile.key,
    profile.id,
    query,
    pool,
    page,
    size,
    enabled,
    attempt,
    cached,
    setUi,
  ]);
  const failed = !cached && state.page === page && state.status === "failed";
  return {
    data: cached,
    status: failed ? "failed" : enabled && !cached ? "loading" : "idle",
    error:
      failed && state.error !== undefined
        ? resolveUiText(state.error)
        : undefined,
    retry: () => setAttempt((n) => n + 1),
  };
}

function InspectorNav({
  kind,
  position,
  total,
  exact,
  busy = false,
  onPosition,
}: {
  kind: "profile" | "variant";
  position: number;
  total: number;
  exact: boolean;
  busy?: boolean;
  onPosition: (position: number) => void;
}) {
  return (
    <div
      className="variants-pages inspector-nav"
      role="navigation"
      aria-label={t(
        kind === "profile" ? "agProfileNavigation" : "agVariantNavigation",
      )}
    >
      <button
        type="button"
        disabled={busy || position <= 1}
        onClick={() => onPosition(position - 1)}
      >
        {t(kind === "profile" ? "agPreviousProfile" : "agPreviousVariant")}
      </button>
      <span className="page-indicator" aria-live="polite">
        {tf(
          kind === "profile"
            ? exact
              ? "agProfileOf"
              : "agProfileOfMin"
            : exact
              ? "agVariantOf"
              : "agVariantOfMin",
          { position: count(position), total: count(total) },
        )}
      </span>
      <button
        type="button"
        disabled={busy || position >= total}
        onClick={() => onPosition(position + 1)}
      >
        {t(kind === "profile" ? "agNextProfile" : "agNextVariant")}
      </button>
    </div>
  );
}

/** Compact set summary retains family assignments for mixed structures (identity stays in Rust). */
function structuralSummary(combination: AccessoryGeneratedCombination) {
  const sets = new Map<string, { name: string; families: string[] }>();
  for (const pair of combination.sets) {
    const set = sets.get(pair.set_id) ?? { name: pair.set_name, families: [] };
    set.families.push(pair.family_label);
    sets.set(pair.set_id, set);
  }
  return [...sets.values()]
    .map(
      (set) =>
        tf(set.families.length === 1 ? "agSummaryPair" : "agSummaryPairs", {
          set: set.name,
          count: set.families.length,
        }) + (sets.size > 1 ? ` (${set.families.join(", ")})` : ""),
    )
    .join(" · ");
}

/**
 * A structural combination: the set of each of the four pairs, in a 2 x 2 grid like the Accessory
 * Builder's, with how many stage profiles and concrete variants it holds. A badge says when the
 * eight pieces belong to one set whose Full Set bonus is active in some profile. The stage profiles
 * open on request.
 */
function CombinationCard({
  combination,
  query,
  number,
  pageSize,
  options,
  builderDraft,
  onOpenInBuilder,
  ordered,
  ui,
  setUi,
}: {
  combination: AccessoryGeneratedCombination;
  query: AccessoryGeneratorQuery;
  number: number;
  pageSize: number;
  options: SemanticOptions;
  builderDraft: AccessoryLoadout;
  onOpenInBuilder: (loadout: AccessoryLoadout) => void;
  /** The results were ranked by an order of the user's, not the default one. */
  ordered: boolean;
} & UiProps) {
  const state = ui.combinations[combination.id] ?? {
    open: false,
    profile: 1,
  };
  const change = (next: Partial<typeof state>) =>
    setUi((u) => ({
      ...u,
      combinations: {
        ...u.combinations,
        [combination.id]: {
          ...(u.combinations[combination.id] ?? state),
          ...next,
        },
      },
    }));
  const profiles = combination.profiles;
  const selected = profiles[state.profile - 1];
  const goProfile = (profile: number) => change({ profile });
  const profileNav = () => (
    <InspectorNav
      kind="profile"
      position={state.profile}
      total={profiles.length}
      exact={combination.complete}
      onPosition={goProfile}
    />
  );
  return (
    <li
      className="generated-card combination-card"
      aria-label={tf("egLoadoutTitle", { n: number })}
    >
      <header>
        <h3>
          {tf("egLoadoutTitle", { n: number })}
          {combination.has_full_set && (
            <span className="tag full-set-badge">{t("agFullSetBadge")}</span>
          )}
        </h3>
        {state.open ? (
          <p
            className="compact-structure muted"
            data-testid="compact-structure"
          >
            {structuralSummary(combination)}
          </p>
        ) : (
          <ul className="pair-sets">
            {combination.sets.map((s) => (
              <li key={s.family} className="pair-set">
                <span className="pair-family">
                  {displayLabel(s.family_label)}
                </span>
                <b>{s.set_name}</b>
                <small className="muted">{s.slots.join(" + ")}</small>
              </li>
            ))}
          </ul>
        )}
        {!state.open && profiles[0] && (
          <div
            className="combination-criteria"
            role="group"
            aria-label={t("agFirstProfileCriteria")}
            data-testid="first-profile-criteria"
          >
            <h4>{t("agFirstProfileCriteria")}</h4>
            <ul className="generated-criteria">
              {profiles[0].representative.criteria.map((c, i) => (
                <li key={i} className={c.matched ? "matched" : "unmatched"}>
                  <span>
                    {displayLabel(c.stat_label)}
                    {(statOf(options, c.stat_id)?.kinds.length ?? 0) > 1 &&
                      c.kind_label && (
                        <small className="muted"> · {c.kind_label}</small>
                      )}
                  </span>
                  <strong>{c.calculated_text ?? t("egNoContribution")}</strong>
                  <span className="muted">
                    {SYMBOL[c.comparator]} {c.required_text}
                  </span>
                </li>
              ))}
            </ul>
            <SortValues values={profiles[0].representative.sort_values} />
          </div>
        )}
        <p
          className="muted combination-counts"
          data-testid="combination-counts"
        >
          {upper(profilesText(combination.profile_count, combination.complete))}
          {" · "}
          {variantsText(combination.variant_count, combination.complete)}
        </p>
      </header>
      <button
        type="button"
        aria-expanded={state.open}
        onClick={() => change({ open: !state.open })}
      >
        {state.open ? t("egHideProfiles") : t("egShowProfiles")}
      </button>
      {state.open && (
        <section className="stage-profiles" aria-label={t("egProfilesTitle")}>
          <p className="muted">{t("agProfilesHint")}</p>
          <p className="muted" data-testid="profiles-order">
            {t(ordered ? "soProfilesOrder" : "agProfilesOrder")}
          </p>
          {selected && (
            <>
              {profileNav()}
              <ol className="profile-list" start={state.profile}>
                <ProfileRow
                  key={selected.id}
                  profile={selected}
                  singleSet={combination.single_set}
                  number={state.profile}
                  query={query}
                  pageSize={pageSize}
                  options={options}
                  builderDraft={builderDraft}
                  onOpenInBuilder={onOpenInBuilder}
                  ui={ui}
                  setUi={setUi}
                />
              </ol>
              {profileNav()}
            </>
          )}
        </section>
      )}
    </li>
  );
}

/**
 * One stage profile: what makes it different (the stage of each pair bonus and of the Full Set
 * bonus that are really active, and the totals of the criteria, all decided by Rust) and, on
 * request, one visible concrete variant backed by the six-item windows Rust lists.
 */
function ProfileRow({
  profile,
  singleSet,
  number,
  query,
  pageSize,
  options,
  builderDraft,
  onOpenInBuilder,
  ui,
  setUi,
}: {
  profile: AccessoryStageProfile;
  /** All four pairs belong to one set: the Full Set bonus could exist. */
  singleSet: boolean;
  number: number;
  query: AccessoryGeneratorQuery;
  /** Concrete variants per page. */
  pageSize: number;
  options: SemanticOptions;
  builderDraft: AccessoryLoadout;
  onOpenInBuilder: (loadout: AccessoryLoadout) => void;
} & UiProps) {
  const representative = profile.representative;
  const summary = profile.variants;
  // A lower-bound count of one is not a confirmed singleton.
  const single = summary.complete && summary.count === 1;
  const state = ui.profiles[profile.id] ?? {
    open: single,
    variant: 1,
    windows: {},
  };
  const windowPage = Math.floor((state.variant - 1) / pageSize) + 1;
  const change = (next: Partial<typeof state>) =>
    setUi((u) => ({
      ...u,
      profiles: {
        ...u.profiles,
        [profile.id]: { ...(u.profiles[profile.id] ?? state), ...next },
      },
    }));
  const variants = useVariantsPage(
    profile,
    query,
    pageSize,
    windowPage,
    state.open && !single,
    ui,
    setUi,
  );
  const data = single
    ? {
        variants: [representative],
        total: 1,
        complete: true,
        page: 1,
        page_size: pageSize,
        page_count: 1,
        from: 1,
        to: 1,
      }
    : variants.data;
  const variant = data?.variants[state.variant - (data?.from ?? 1)];
  const known = data ?? Object.values(state.windows)[0];
  const total = known?.total ?? summary.count;
  const exact = known?.complete ?? summary.complete;
  const goVariant = (variant: number) => change({ variant });
  const variantNav = () =>
    !single &&
    total > 1 && (
      <InspectorNav
        kind="variant"
        position={state.variant}
        total={total}
        exact={exact}
        busy={variants.status === "loading"}
        onPosition={goVariant}
      />
    );
  // A catalogue change can invalidate a remembered position; fall back to the last known variant.
  useEffect(() => {
    if (data && state.variant > data.total && data.total > 0)
      change({ variant: data.total });
  }, [data, state.variant]);
  const [dialog, setDialog] = useState<{
    kind: "save" | "replace";
    variant: AccessoryGeneratedLoadout;
    n: number;
  }>();
  const [busy, setBusy] = useState(false);
  const [dialogError, setDialogError] = useUiTextState();
  const [notice, setNotice] = useUiTextState();
  const restore = useRef<HTMLElement | null>(null);
  const close = () => {
    setDialog(undefined);
    setDialogError("");
  };
  const open = (variant: AccessoryGeneratedLoadout) => {
    onOpenInBuilder(copyLoadout(variant.loadout));
    close();
  };
  async function save(name: string) {
    if (!dialog) return;
    setBusy(true);
    try {
      const saved = await savedAccessoryApi.create(
        name,
        dialog.variant.loadout,
      );
      setNotice(() => tf("egSavedNotice", { name: saved.name }));
      close();
    } catch (error) {
      setDialogError(() => errorMessage(error));
    } finally {
      setBusy(false);
    }
  }
  return (
    <li
      className="stage-profile"
      aria-label={tf("egProfileTitle", { n: number })}
    >
      <header>
        <h4>{tf("egProfileTitle", { n: number })}</h4>
        <span className="tag" data-testid="profile-variants">
          {variantsText(summary.count, summary.complete)}
        </span>
      </header>
      <div className="generated-details">
        <h5>{t("agProfileBonuses")}</h5>
        <ul className="generated-bonuses profile-pairs">
          {profile.pairs.map((p) => (
            <li key={p.family}>
              {tf("agPairChip", {
                family: displayLabel(p.family_label),
                set: p.set_name,
                stage: p.stage_label,
              })}
            </li>
          ))}
          {profile.full_set && (
            <li className="full-set-chip">
              {tf("agFullSetChip", {
                set: profile.full_set.set_name,
                stage: profile.full_set.stage_label,
              })}
            </li>
          )}
        </ul>
        {!profile.full_set && singleSet && (
          <p className="muted">{t("agNoFullSet")}</p>
        )}
        <h5>{t("egTotals")}</h5>
        <ul className="generated-criteria">
          {representative.criteria.map((c, i) => (
            <li key={i} className={c.matched ? "matched" : "unmatched"}>
              <span>
                {displayLabel(c.stat_label)}
                {(statOf(options, c.stat_id)?.kinds.length ?? 0) > 1 &&
                  c.kind_label && (
                    <small className="muted"> · {c.kind_label}</small>
                  )}
              </span>
              <strong>{c.calculated_text ?? t("egNoContribution")}</strong>
              <span className="muted">
                {SYMBOL[c.comparator]} {c.required_text}
              </span>
              {c.contributions.length > 0 && (
                <details>
                  <summary>
                    {tf("egContributions", { count: c.contributions.length })}
                  </summary>
                  <ul>
                    {c.contributions.map((p, j) => (
                      <li key={j}>
                        {contributionLabel(p.label)}{" "}
                        <span className="tag">
                          {displayLabel(p.stage_label)}
                        </span>{" "}
                        {p.value}
                      </li>
                    ))}
                  </ul>
                </details>
              )}
            </li>
          ))}
        </ul>
        <SortValues values={representative.sort_values} />
        {summary.has_tradeoffs && <p className="muted">{t("egTradeoffs")}</p>}
      </div>
      <button
        type="button"
        aria-expanded={state.open}
        onClick={() => change({ open: !state.open })}
      >
        {single
          ? state.open
            ? t("agHideVariant")
            : t("agShowVariant")
          : state.open
            ? t("egHideVariants")
            : t("egShowVariants")}
      </button>
      {state.open && (
        <section
          className="generated-variants"
          aria-label={t("egVariantsTitle")}
          aria-busy={variants.status === "loading"}
        >
          <p className="muted">{t("agVariantsHint")}</p>
          <p className="muted">{t("agVariantsOrder")}</p>
          {variants.status === "loading" && !data && (
            <p role="status">{t("egVariantsLoading")}</p>
          )}
          {variants.error && (
            <div role="alert" className="error">
              {engineText(variants.error)}{" "}
              <button type="button" onClick={variants.retry}>
                {t("retry")}
              </button>
            </div>
          )}
          {variant && (
            <p className="variants-range" data-testid="variants-range">
              {tf(exact ? "egVariantsShowing" : "egVariantsShowingMin", {
                from: count(state.variant),
                to: count(state.variant),
                total: count(total),
              })}
            </p>
          )}
          {variantNav()}
          {variant && (
            <ol className="variant-list" start={state.variant}>
              <VariantCard
                key={variant.key}
                variant={variant}
                number={state.variant}
                onOpen={(e) => {
                  restore.current = e.currentTarget;
                  // A different loadout already in the builder is confirmed before it is replaced.
                  if (
                    occupiedCount(builderDraft) === 0 ||
                    sameSelections(builderDraft, variant.loadout)
                  )
                    open(variant);
                  else
                    setDialog({
                      kind: "replace",
                      variant,
                      n: state.variant,
                    });
                }}
                onSave={(e) => {
                  restore.current = e.currentTarget;
                  setDialog({
                    kind: "save",
                    variant,
                    n: state.variant,
                  });
                }}
              />
            </ol>
          )}
          {variantNav()}
          {notice && (
            <span role="status" className="generated-notice">
              {notice}
            </span>
          )}
        </section>
      )}
      {dialog?.kind === "save" && (
        <NameDialog
          title={t("svSaveTitle")}
          intro={tf("svSaveIntro", { count: 8 })}
          initial=""
          confirm={t("svSave")}
          busy={busy}
          error={dialogError}
          restore={restore}
          onCancel={close}
          onSubmit={save}
        />
      )}
      {dialog?.kind === "replace" && (
        <ConfirmDialog
          title={t("agReplaceTitle")}
          body={t("agReplaceBody")}
          confirm={t("egReplace")}
          busy={false}
          error=""
          restore={restore}
          onCancel={close}
          onConfirm={() => open(dialog.variant)}
        />
      )}
    </li>
  );
}

/**
 * One concrete variant: its eight exact pieces in the four pair blocks of the Accessory Builder,
 * each piece with the builder's contextual preview for THIS loadout (hover or focus to look, click
 * to pin), and the actions that hand it to the Accessory Builder or to Saved Loadouts. The status of
 * each pair and the preview content are what Rust resolved for this variant; nothing about
 * activation or stages is decided here.
 */
function VariantCard({
  variant,
  number,
  onOpen,
  onSave,
}: {
  variant: AccessoryGeneratedLoadout;
  /** Position in the whole listing, from 1. */
  number: number;
  onOpen: (e: MouseEvent<HTMLButtonElement>) => void;
  onSave: (e: MouseEvent<HTMLButtonElement>) => void;
}) {
  return (
    <li className="variant" aria-label={tf("egVariantNumber", { n: number })}>
      <header>
        <h5>{tf("egVariantNumber", { n: number })}</h5>
        <div className="generated-actions">
          <CompareButton
            recipe={{ type: "ACCESSORY_BUILD", loadout: variant.loadout }}
            name={tf("egVariantNumber", { n: number })}
            origin="GENERATOR"
          />
          <button
            type="button"
            aria-label={tf("agOpenVariant", { n: number })}
            onClick={onOpen}
          >
            {t("agOpen")}
          </button>
          <button
            type="button"
            aria-label={tf("agSaveVariant", { n: number })}
            onClick={onSave}
          >
            {t("agSaveAs")}
          </button>
        </div>
      </header>
      <div className="variant-pairs">
        {variant.pairs.map((pair) => (
          <div
            key={pair.family}
            role="group"
            aria-label={tf("abPairGroup", { family: pair.category ?? "" })}
            className={pair.active ? "pair-block active" : "pair-block"}
          >
            <header className="pair-heading">
              <h3>{pair.category}</h3>
              <span className="pair-status">
                {pair.active
                  ? tf("abPairActive", {
                      set: pair.set_name ?? "",
                      stage: pair.stage_label ?? "",
                    })
                  : tf("abPairInactive", { reason: engineText(pair.reason) })}
              </span>
            </header>
            <ul className="generated-slots">
              {variant.slots
                .filter((piece) => piece.pair_family === pair.family)
                .map((piece) => {
                  const title = `${piece.set_name} ${piece.name}`;
                  const image = (
                    <Media
                      id={piece.asset_id}
                      name={title}
                      className="piece-image"
                    />
                  );
                  return (
                    <li key={`${piece.set_id}|${piece.piece_id}`}>
                      <DetailsPopover
                        label={tf("agPieceLabel", { n: number, title })}
                        className="preview-trigger"
                        panelClassName="builder-preview"
                        panelSize={{ width: 440, height: 480 }}
                        content={
                          <LoadoutPreview
                            preview={variant.previews.find(
                              (p) => p.slot === piece.slot,
                            )}
                            current={{
                              piece_id: piece.piece_id,
                              stage: piece.stage,
                              title,
                            }}
                          />
                        }
                      >
                        {image}
                      </DetailsPopover>
                      <span className="generated-slot-text">
                        <b>{piece.name}</b>
                        <small>
                          {piece.set_name} ·{" "}
                          <span className="tag">{piece.stage_label}</span>
                        </small>
                      </span>
                    </li>
                  );
                })}
            </ul>
          </div>
        ))}
      </div>
      <p
        className={
          variant.full_set.active ? "full-set-status active" : "full-set-status"
        }
      >
        <strong>{t("abFullSetTitle")}</strong>
        {variant.full_set.active
          ? tf("abPairActive", {
              set: variant.full_set.set_name ?? "",
              stage: variant.full_set.stage_label ?? "",
            })
          : tf("abPairInactive", {
              reason: engineText(variant.full_set.reason),
            })}
      </p>
    </li>
  );
}
