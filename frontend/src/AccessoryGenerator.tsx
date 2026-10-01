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
  type PageCounts,
  type Relevance,
  type SemanticOptions,
} from "./api";
import { CollapsibleSection } from "./CollapsibleSection";
import { count, profilesText, upper, variantsText } from "./EquipmentGenerator";
import { t, tf } from "./i18n";
import { DetailsPopover } from "./ItemDetailsPopover";
import { Media } from "./Media";
import { LoadoutPreview } from "./PiecePreview";
import { PopoverProvider } from "./PopoverProvider";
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

/** One visible page and cached visited pages. The query is frozen when the search starts. */
export interface AccessorySearchState {
  query: AccessoryGeneratorQuery;
  results: AccessoryGeneratedCombination[];
  page: number;
  requestedPage: number;
  pages: AccessoryGeneratorPage[];
  totalCombinations: number;
  /** Counts of the visible page only, supplied by Rust. */
  counts: PageCounts;
  /** Where to continue; `null` once the whole pool has been examined. */
  cursor: AccessoryLoadout | null;
  status: "running" | "idle" | "failed";
  done: boolean;
  /** Rust ordered every combination of the query (false: its search limit was reached). */
  orderComplete: boolean;
  /** Aggregate states processed so far (every page adds its own). */
  states: number;
  emptySlots: string[];
  emptyPairs: string[];
  error?: string;
}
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
const emptyAccessoryGeneratorUi = (): AccessoryGeneratorUi => ({
  combinations: {},
  profiles: {},
});

/** The generator's session draft: it survives navigation, not an application restart. */
export interface AccessoryGeneratorSession {
  match_mode: MatchMode;
  criteria: DraftCriterion[];
  source: ContributionSource;
  relevance: Relevance;
  /** The first criterion row is offered once, when the options first arrive. */
  seeded: boolean;
  /** Said once after the contribution source changed the criteria on offer. */
  notice?: string;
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
    seeded: false,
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

/**
 * Runs the search one page of combinations at a time, from the cursor Rust returned. Rust lists the
 * combinations in a fixed order; visited pages are cached and only the visible page is rendered.
 * Paging never reorders the results. Starting another search, stopping or leaving the view makes every
 * older answer irrelevant.
 */
function useSearch(
  update: Dispatch<SetStateAction<AccessoryGeneratorSession>>,
) {
  const token = useRef(0);
  const publish = (search: AccessorySearchState) =>
    update((session) => ({ ...session, search }));
  const stop = () => {
    token.current++;
    update((session) =>
      session.search?.status === "running"
        ? { ...session, search: { ...session.search, status: "idle" } }
        : session,
    );
  };
  // Leaving the view stops the search but keeps what it found and where it would resume.
  useEffect(() => stop, []);
  async function run(
    previous: AccessorySearchState | undefined,
    query: AccessoryGeneratorQuery,
    requestedPage = 1,
  ) {
    const mine = ++token.current;
    const state: AccessorySearchState = previous
      ? { ...previous, requestedPage, status: "running", error: undefined }
      : {
          query,
          results: [],
          page: 1,
          requestedPage,
          pages: [],
          totalCombinations: 0,
          counts: { combinations: 0, profiles: 0, variants: 0, complete: true },
          cursor: null,
          status: "running",
          done: false,
          orderComplete: true,
          states: 0,
          emptySlots: [],
          emptyPairs: [],
        };
    publish(state);

    try {
      const page = await accessoryGeneratorApi.generate({
        query: state.query,
        cursor: previous?.pages[requestedPage - 2]?.next_cursor ?? null,
        limit: COMBINATIONS_PAGE_SIZE,
      });
      if (mine !== token.current) return;
      publish({
        ...state,
        results: page.combinations,
        page: requestedPage,
        pages: [...state.pages.slice(0, requestedPage - 1), page],
        totalCombinations: page.total_combinations,
        counts: page.counts,
        cursor: page.next_cursor,
        status: "idle",
        done: !page.has_more,
        orderComplete: state.orderComplete && page.order_complete,
        states: state.states + page.stats.states_processed,
        emptySlots: page.stats.empty_slots,
        emptyPairs: page.stats.empty_pairs,
      });
    } catch (error) {
      if (mine === token.current)
        publish({ ...state, status: "failed", error: errorMessage(error) });
    }
  }
  return {
    start: (session: AccessoryGeneratorSession) => {
      // Everything opened for the previous search, and its pages, belongs to it.
      update((s) => ({ ...s, ui: emptyAccessoryGeneratorUi() }));
      return run(undefined, toQuery(session));
    },
    go: (search: AccessorySearchState, page: number) => {
      const cached = search.pages[page - 1];
      if (cached) {
        token.current++;
        publish({
          ...search,
          page,
          requestedPage: page,
          results: cached.combinations,
          counts: cached.counts,
          cursor: cached.next_cursor,
          done: !cached.has_more,
          status: "idle",
          error: undefined,
        });
      } else return run(search, search.query, page);
    },
    stop,
  };
}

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
  builderDraft,
  onOpenInBuilder,
}: {
  session: AccessoryGeneratorSession;
  update: Dispatch<SetStateAction<AccessoryGeneratorSession>>;
  /** The Accessory Builder's current draft, to avoid replacing it silently. */
  builderDraft: AccessoryLoadout;
  /** Receives a COPY of a loadout; the builder then owns it (no live link). */
  onOpenInBuilder: (loadout: AccessoryLoadout) => void;
}) {
  const options = useBuilderOptions(accessoryGeneratorApi.options);
  const data = options.data;
  const search = useSearch(update);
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
        criteria: kept,
        notice: dropped ? tf("agSourceDropped", { count: dropped }) : undefined,
      };
    });
  };

  const running = session.search?.status === "running";
  const valid =
    session.criteria.length > 0 &&
    session.criteria.every((c) => validNumber(c.value));
  const tooMany = !!data && session.criteria.length > data.max_criteria;
  const setUi = useCallback(
    (change: (ui: AccessoryGeneratorUi) => AccessoryGeneratorUi) =>
      update((s) => ({ ...s, ui: change(s.ui) })),
    [update],
  );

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
        {options.error && (
          <div role="alert" className="error">
            {options.error}{" "}
            <button onClick={options.retry}>{t("retry")}</button>
          </div>
        )}
        {!data && !options.error && <p role="status">{t("agLoading")}</p>}
        {data && semantic && (
          <>
            <p className="muted" data-testid="pool-scope">
              {tf("agPool", {
                count: count(data.pool_size),
                sets: count(data.set_count),
                space: count(data.search_space),
              })}
            </p>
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
                  {session.notice}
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
                  disabled={!valid || tooMany || running}
                  onClick={() => search.start(session)}
                >
                  {t("egGenerate")}
                </button>
                {running && (
                  <button type="button" onClick={search.stop}>
                    {t("egStop")}
                  </button>
                )}
              </div>
            </CollapsibleSection>
            <Results
              options={data}
              search={session.search}
              builderDraft={builderDraft}
              onOpenInBuilder={onOpenInBuilder}
              onPage={search.go}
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
  builderDraft,
  onOpenInBuilder,
  onPage,
  ui,
  setUi,
}: {
  options: AccessoryGeneratorOptions;
  search?: AccessorySearchState;
  builderDraft: AccessoryLoadout;
  onOpenInBuilder: (loadout: AccessoryLoadout) => void;
  onPage: (search: AccessorySearchState, page: number) => void;
} & UiProps) {
  if (!search) return null;
  // Chips read the stats of the source the search was started with, not the form's current one.
  const semantic = semanticOptionsOf(options, search.query.source);
  const running = search.status === "running";
  const found = search.results.length;
  const pages = Math.max(
    1,
    Math.ceil(search.totalCombinations / COMBINATIONS_PAGE_SIZE),
  );
  const from = (search.page - 1) * COMBINATIONS_PAGE_SIZE + 1;
  const pagination = found > 0 && (
    <div
      className="variants-pages"
      role="navigation"
      aria-label={t("agCombinationPages")}
    >
      <button
        type="button"
        disabled={running || search.page === 1}
        onClick={() => onPage(search, search.page - 1)}
      >
        {t("egPreviousPage")}
      </button>
      <span className="page-indicator" aria-live="polite">
        {tf(search.orderComplete ? "egPageOf" : "egPageOfAtLeast", {
          page: search.page,
          pages,
        })}
      </span>
      <button
        type="button"
        disabled={running || search.done}
        onClick={() => onPage(search, search.page + 1)}
      >
        {t("egNextPage")}
      </button>
    </div>
  );
  const headline = search.query.criteria
    .map((c) => chipText(semantic, c))
    .join(search.query.match_mode === "ALL" ? " AND " : " OR ");
  return (
    <section
      className="generator-results"
      role="region"
      aria-label={t("egResults")}
      aria-busy={running}
    >
      <h2>{t("egResults")}</h2>
      <p className="muted">
        {tf("agResultsFor", {
          query: headline,
          source: sourceText(search.query.source),
          relevance: relevanceText(search.query.relevance),
        })}
      </p>
      <p className="muted generator-levels">{t("agLevels")}</p>
      <p className="muted generator-order" data-testid="combinations-order">
        {t("agOrderCombinations")}
      </p>
      {search.pages.length > 0 && (
        <p className="generator-counts" data-testid="result-counts">
          <strong>
            {tf(
              search.orderComplete
                ? "agCombinationsCount"
                : "agCombinationsAtLeast",
              { count: count(search.totalCombinations) },
            )}
          </strong>
          {found > 0 && (
            <>
              <span className="muted" data-testid="combinations-range">
                {tf(
                  search.orderComplete
                    ? "egVariantsShowing"
                    : "egVariantsShowingMin",
                  {
                    from: count(from),
                    to: count(from + found - 1),
                    total: count(search.totalCombinations),
                  },
                )}
              </span>
              <span className="muted" data-testid="page-counts">
                {tf("agPageCounts", {
                  profiles: profilesText(
                    search.counts.profiles,
                    search.counts.complete,
                  ),
                  variants: variantsText(
                    search.counts.variants,
                    search.counts.complete,
                  ),
                })}
              </span>
            </>
          )}
        </p>
      )}
      <p role="status" className="generator-status">
        {running
          ? tf("egSearching", { states: count(search.states) })
          : search.status === "failed"
            ? ""
            : !search.orderComplete
              ? t("agSearchIncomplete")
              : search.pages.length > 0
                ? search.totalCombinations
                  ? t("egFoundAll")
                  : search.emptySlots.length
                    ? tf("egNoCandidates", {
                        slots: search.emptySlots.join(", "),
                      })
                    : search.emptyPairs.length
                      ? tf("agNoCandidates", {
                          pairs: search.emptyPairs.join(", "),
                        })
                      : t("egNoResults")
                : ""}
      </p>
      {!search.orderComplete && (
        <p role="note" className="notice" data-testid="order-partial">
          {t("egOrderPartial")}
        </p>
      )}
      {search.error && (
        <div role="alert" className="error">
          {search.error}
        </div>
      )}
      {pagination}
      <ol className="generated-list" start={from}>
        {search.results.map((combination, index) => (
          <CombinationCard
            key={combination.id}
            combination={combination}
            query={search.query}
            number={from + index}
            pageSize={options.variants_page_size}
            options={semantic}
            builderDraft={builderDraft}
            onOpenInBuilder={onOpenInBuilder}
            ui={ui}
            setUi={setUi}
          />
        ))}
      </ol>
      {pagination}
      {search.status === "failed" && (
        <button
          type="button"
          onClick={() => onPage(search, search.requestedPage)}
        >
          {t("retry")}
        </button>
      )}
    </section>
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
    error?: string;
  }>({ page, status: "idle" });
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (!enabled || cached) return;
    let current = true;
    setState({ page, status: "loading" });
    accessoryGeneratorApi
      .variants({ query, profile: profile.key, page, limit: size })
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
          setState({ page, status: "failed", error: errorMessage(error) });
      });
    return () => {
      current = false;
    };
  }, [
    profile.key,
    profile.id,
    query,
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
    error: failed ? state.error : undefined,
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
                <span className="pair-family">{s.family_label}</span>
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
                    {c.stat_label}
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
            {t("agProfilesOrder")}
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
  const [dialogError, setDialogError] = useState("");
  const [notice, setNotice] = useState("");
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
      setNotice(tf("egSavedNotice", { name: saved.name }));
      close();
    } catch (error) {
      setDialogError(errorMessage(error));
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
                family: p.family_label,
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
                {c.stat_label}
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
                        {p.label} <span className="tag">{p.stage_label}</span>{" "}
                        {p.value}
                      </li>
                    ))}
                  </ul>
                </details>
              )}
            </li>
          ))}
        </ul>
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
              {variants.error}{" "}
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
                  : tf("abPairInactive", { reason: pair.reason ?? "" })}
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
          : tf("abPairInactive", { reason: variant.full_set.reason ?? "" })}
      </p>
    </li>
  );
}
