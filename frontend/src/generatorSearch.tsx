import { engineText } from "./i18n/engine-presentation";
import {
  createContext,
  useCallback,
  useContext,
  useRef,
  type Dispatch,
  type SetStateAction,
} from "react";
import { errorMessage, type PageCounts, type SortKey } from "./api";
import {
  ALL_SOURCE,
  type CandidateSource,
  type FrozenPool,
  type ResolvedPool,
} from "./collectionsApi";
import { t, tf, resolveUiText, type UiText } from "./i18n";

/**
 * The lifecycle both Generators share (M9.2): Rust ranks the Structural Combinations of a query
 * once, keeps the ranking as a temporary session and expands one page at a time from it. A search
 * therefore has a known total and page count from its first answer, never a search "still running
 * in the background", and a later page is only the expansion of structures that are already known.
 *
 * A search starts from a Candidate Source (`All` or a Collection). Rust resolves it once and the
 * search FREEZES the pool it used: the first answer carries it (`pool`) and every later request of
 * the search (pages, concrete variants) sends the frozen pool back, so editing, renaming or
 * deleting the Collection afterwards never changes a search that already started.
 *
 * The state of a search lives in the session the application keeps above the views, and the
 * controller below is created by the application too, so a view that is left while its first answer
 * is still being computed does not lose it. This file never ranks, orders or counts anything: it
 * asks for pages, keeps the ones received and shows what Rust answered.
 *
 * A search also has an ORDER (`sort`): the keys Rust ranked its results by. The order is part of
 * the search's identity, never a filter: changing it is another search over the same query and the
 * same frozen pool, so a page of one order can never be shown for another.
 */

/** What both Generators' search commands answer with, whatever the combination looks like. */
export interface SearchPage<C = unknown> {
  /** Opaque identifier of the Rust session the page came from. */
  session: string;
  page: number;
  page_size: number;
  page_count: number;
  /** Structural Combinations in the ranking: exact only when `order_complete`. */
  total_combinations: number;
  order_complete: boolean;
  combinations: C[];
  counts: PageCounts;
  stats: { states_processed: number; empty_slots: string[] };
  /**
   * Whether the listing has the order the request asked for. An order that needs more work than a
   * search may do is not applied (the results keep the default order, never a partial set).
   */
  order: { requested: boolean; applied: boolean; reason: string | null };
  /** The pool the search froze when it started; send `pool.frozen` back with later requests. */
  pool: ResolvedPool;
}

/** `running`: the first answer is being computed; `loading`: a page is being expanded. */
export type SearchStatus = "running" | "loading" | "idle" | "failed";

/** One search of a Generator: its frozen query, the pages received and which one is shown. */
export interface GeneratorSearch<Q, P extends SearchPage> {
  /** Tells a response of an older search from the current one. */
  generation: number;
  query: Q;
  /** The order Rust ranked this search by; empty is the default order. */
  sort: SortKey[];
  /** Why the order asked for was not applied (the listing then has the default order). */
  orderNote?: string;
  /** The pool a re-sort asked for: a retry before the first answer searches exactly this. */
  intendedPool?: FrozenPool;
  /** The Candidate Source this search was started from (provenance; the pool is `pool`). */
  source: CandidateSource;
  /** The pool the search froze, known from its first answer. Never re-resolved. */
  pool?: ResolvedPool;
  /** Opaque; sent back with every page request. */
  session: string;
  pageSize: number;
  /** Pages expanded so far, by number (from 1). Pages never change once received. */
  pages: Record<number, P>;
  /** The page shown. It only changes when the requested page has arrived. */
  page: number;
  /** The page asked for last (the one a retry asks for again). */
  requested: number;
  /** Structural Combinations in the ranking (0 until the first answer arrives). */
  total: number;
  pageCount: number;
  /** The ranking covers the whole query; otherwise it stopped at its work limit. */
  orderComplete: boolean;
  status: SearchStatus;
  error?: UiText;
  /** The first answer's stats: they include what the ranking cost. */
  stats?: P["stats"];
}

export interface SearchApi<Q, P extends SearchPage> {
  start: (request: {
    query: Q;
    sort: SortKey[];
    source: CandidateSource;
    /** Search exactly this pool (a new order over the same results) instead of resolving `source`. */
    pool?: FrozenPool;
    limit: number;
  }) => Promise<P>;
  page: (request: {
    query: Q;
    sort: SortKey[];
    /** The frozen pool of the search, so a rebuilt session keeps its original pool. */
    pool: FrozenPool;
    session: string;
    page: number;
    limit: number;
  }) => Promise<P>;
}

/** The frozen pool of the search a subtree belongs to (concrete variants are asked for it). */
export const SearchPoolContext = createContext<FrozenPool | undefined>(
  undefined,
);
export const useSearchPool = () => useContext(SearchPoolContext);
/** The order the search a subtree belongs to was ranked by (variants are listed under it too). */
export const SearchSortContext = createContext<SortKey[]>([]);
export const useSearchSort = () => useContext(SearchSortContext);

/**
 * Starts searches and moves between their pages. Create it where the session lives (the
 * application), not in a view: a response always lands in the session, mounted view or not.
 */
export function useGeneratorSearch<
  Q,
  P extends SearchPage,
  S extends { search?: GeneratorSearch<Q, P> },
>(api: SearchApi<Q, P>, update: Dispatch<SetStateAction<S>>) {
  const generation = useRef(0);
  const patch = useCallback(
    (
      gen: number,
      change: (search: GeneratorSearch<Q, P>) => GeneratorSearch<Q, P>,
    ) =>
      update((session) =>
        session.search && session.search.generation === gen
          ? { ...session, search: change(session.search) }
          : session,
      ),
    [update],
  );
  /**
   * Generate: the latest search wins, whatever the previous one was doing. `sort` is the order of
   * the listing; with `pool` the same results are searched in another order over exactly that pool.
   */
  const start = useCallback(
    async (
      query: Q,
      pageSize: number,
      fresh?: (session: S) => S,
      source: CandidateSource = ALL_SOURCE,
      sort: SortKey[] = [],
      pool?: FrozenPool,
    ) => {
      const gen = ++generation.current;
      update((session) => ({
        ...(fresh ? fresh(session) : session),
        search: {
          generation: gen,
          query,
          sort,
          intendedPool: pool,
          source,
          session: "",
          pageSize,
          pages: {},
          page: 1,
          requested: 1,
          total: 0,
          pageCount: 0,
          orderComplete: true,
          status: "running",
        },
      }));
      try {
        const page = await api.start({
          query,
          sort,
          source,
          pool,
          limit: pageSize,
        });
        patch(gen, (search) => ({
          ...search,
          // The order the listing really has: an order that could not be applied leaves none.
          sort: page.order.applied ? search.sort : [],
          orderNote: page.order.reason ?? undefined,
          pool: page.pool,
          session: page.session,
          pages: { 1: page },
          page: 1,
          requested: 1,
          total: page.total_combinations,
          pageCount: page.page_count,
          orderComplete: page.order_complete,
          status: "idle",
          error: undefined,
          stats: page.stats,
        }));
      } catch (error) {
        patch(gen, (search) => ({
          ...search,
          status: "failed",
          error: () => errorMessage(error),
        }));
      }
    },
    [api, update, patch],
  );
  /** Shows page `page`, asking Rust to expand it only if it has not been received yet. */
  const go = useCallback(
    (search: GeneratorSearch<Q, P>, page: number) => {
      const gen = search.generation;
      // A page is only asked for after the first answer, which is what carries the frozen pool.
      if (!search.pages[page] && !search.pool) return;
      if (search.pages[page]) {
        patch(gen, (current) => ({
          ...current,
          page,
          requested: page,
          error: undefined,
          status: current.status === "failed" ? "idle" : current.status,
        }));
        return;
      }
      patch(gen, (current) => ({
        ...current,
        requested: page,
        status: "loading",
        error: undefined,
      }));
      api
        .page({
          query: search.query,
          sort: search.sort,
          pool: search.pool!.frozen,
          session: search.session,
          page,
          limit: search.pageSize,
        })
        .then((answer) =>
          patch(gen, (current) => ({
            ...current,
            // A session Rust had to rebuild comes back with its own identifier.
            session: answer.session,
            pages: { ...current.pages, [page]: answer },
            page,
            requested: page,
            total: answer.total_combinations,
            pageCount: answer.page_count,
            orderComplete: answer.order_complete,
            status: "idle",
          })),
        )
        .catch((error) =>
          patch(gen, (current) => ({
            ...current,
            status: "failed",
            error: () => errorMessage(error),
          })),
        );
    },
    [api, patch],
  );
  return { start, go };
}
/** What a view receives from the application to start searches and move between pages. */
export interface GeneratorSearchController<
  Q,
  P extends SearchPage,
  S extends { search?: GeneratorSearch<Q, P> },
> {
  /** `fresh` resets whatever the view kept for the previous search in the same update. */
  start: (
    query: Q,
    pageSize: number,
    fresh?: (session: S) => S,
    source?: CandidateSource,
    sort?: SortKey[],
    pool?: FrozenPool,
  ) => Promise<void>;
  go: (search: GeneratorSearch<Q, P>, page: number) => void;
}

/** Whether a page is on its way (Generate or Next/Previous): navigation waits for it. */
export const busy = (search: { status: SearchStatus }) =>
  search.status === "running" || search.status === "loading";

// -- Presentation shared by both Generators ------------------------------------------------------------

export const count = (n: number) => n.toLocaleString("en-US");
export const upper = (text: string) =>
  text.charAt(0).toUpperCase() + text.slice(1);
/** Counts as Rust reports them: exact, or "at least" when its search reached its limit. */
export const profilesText = (n: number, complete: boolean) =>
  tf(
    complete
      ? n === 1
        ? "egProfilesOne"
        : "egProfilesMany"
      : "egProfilesAtLeast",
    { count: count(n) },
  );
export const variantsText = (n: number, complete: boolean) =>
  tf(
    complete
      ? n === 1
        ? "egVariantsOne"
        : "egVariantsCount"
      : "egVariantsAtLeast",
    { count: count(n) },
  );

/** Previous / Page X of Y / Next: the page count comes with the first answer. */
export function CombinationPager<Q, P extends SearchPage>({
  search,
  onPage,
}: {
  search: GeneratorSearch<Q, P>;
  onPage: (page: number) => void;
}) {
  if (search.total === 0) return null;
  const waiting = busy(search);
  return (
    <div
      className="variants-pages"
      role="navigation"
      aria-label={t("agCombinationPages")}
    >
      <button
        type="button"
        disabled={waiting || search.page <= 1}
        onClick={() => onPage(search.page - 1)}
      >
        {t("egPreviousPage")}
      </button>
      <span className="page-indicator" aria-live="polite">
        {tf("egPageOf", {
          page: count(search.page),
          pages: count(search.pageCount),
        })}
      </span>
      <button
        type="button"
        disabled={waiting || search.page >= search.pageCount}
        onClick={() => onPage(search.page + 1)}
      >
        {t("egNextPage")}
      </button>
    </div>
  );
}

/** The total of the ranking, which part of it is shown and what the page holds. */
export function SearchSummary<Q, P extends SearchPage>({
  search,
}: {
  search: GeneratorSearch<Q, P>;
}) {
  const shown = search.pages[search.page];
  if (!shown && search.total === 0) return null;
  const from = firstNumber(search);
  return (
    <p className="generator-counts" data-testid="result-counts">
      <strong>
        {tf(
          search.total === 1
            ? search.orderComplete
              ? "gsCombinationsOne"
              : "gsCombinationsPartialOne"
            : search.orderComplete
              ? "gsCombinations"
              : "gsCombinationsPartial",
          { count: count(search.total) },
        )}
      </strong>
      {shown && shown.combinations.length > 0 && (
        <>
          <span className="muted" data-testid="combinations-range">
            {tf("egVariantsShowing", {
              from: count(from),
              to: count(from + shown.combinations.length - 1),
              total: count(search.total),
            })}
          </span>
          <span className="muted" data-testid="page-counts">
            {tf("agPageCounts", {
              profiles: profilesText(
                shown.counts.profiles,
                shown.counts.complete,
              ),
              variants: variantsText(
                shown.counts.variants,
                shown.counts.complete,
              ),
            })}
          </span>
          {!shown.counts.complete && (
            <small className="muted"> {t("egCountsAtLeast")}</small>
          )}
        </>
      )}
    </p>
  );
}

/**
 * What the search is doing and what its answer means. A ranking that stopped at its work limit
 * never says the whole pool was searched, and an empty one says it could not confirm anything, not
 * that nothing exists. `emptyNotice` is the Generator's own reason for a pool that cannot form a
 * loadout at all.
 */
export function SearchNotices<Q, P extends SearchPage>({
  search,
  emptyNotice,
  onRetry,
}: {
  search: GeneratorSearch<Q, P>;
  emptyNotice: string | null;
  onRetry: () => void;
}) {
  const answered = search.total > 0 || search.pages[1] !== undefined;
  let status = "";
  if (search.status === "running") status = t("egSearching");
  else if (search.status === "loading") status = t("egLoadingDetails");
  else if (search.status === "idle" && answered) {
    if (!search.orderComplete) {
      if (search.total === 0) status = t("gsPartialEmpty");
    } else if (search.total > 0) status = t("egFoundAll");
    else status = emptyNotice ?? t("egNoResults");
  }
  return (
    <>
      <p role="status" className="generator-status">
        {status}
      </p>
      {search.orderNote && (
        <p role="note" className="notice" data-testid="order-not-applied">
          {engineText(search.orderNote)}
        </p>
      )}
      {answered && !search.orderComplete && (
        <p role="note" className="notice" data-testid="order-partial">
          {t("egOrderPartial")}
        </p>
      )}
      {search.error && (
        <div role="alert" className="error">
          {engineText(resolveUiText(search.error))}
        </div>
      )}
      {search.status === "failed" && (
        <button type="button" onClick={onRetry}>
          {t("retry")}
        </button>
      )}
    </>
  );
}

/** The number of the first combination of the page shown (combinations are numbered across pages). */
export const firstNumber = (search: { page: number; pageSize: number }) =>
  (search.page - 1) * search.pageSize + 1;
