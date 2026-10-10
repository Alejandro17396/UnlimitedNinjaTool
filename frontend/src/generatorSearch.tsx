import { engineText } from "./i18n/engine-presentation";
import {
  createContext,
  useCallback,
  useContext,
  useEffect,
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
 * continues through cooperative batches. Progressive totals and final ordering stay pending
 * until completion; pages use stable discovery order while the search runs.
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
  progress?: GeneratorProgress;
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

export interface GeneratorProgress {
  status: "RUNNING" | "CANCELLED" | "COMPLETE" | "INCOMPLETE";
  phase: "SEARCHING" | "ORDERING" | "COMPLETE";
  batches: number;
  completed_partitions: number;
  total_partitions: number;
  found_combinations: number;
  reason: string | null;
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
  /** Discovery pages retain their prefix; a partial last page can grow. Final ordering resets them. */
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
  progress?: GeneratorProgress;
  pageLoading?: boolean;
  finalOrderNotice?: boolean;
  error?: UiText;
  /** The first answer's stats: they include what the ranking cost. */
  stats?: P["stats"];
}

export interface SearchApi<Q, P extends SearchPage> {
  advance?: (request: { session: string; resume?: boolean }) => Promise<P>;
  cancel?: (request: { session: string }) => Promise<P>;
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
  const runSerial = useRef(0);
  const latest = useRef<GeneratorSearch<Q, P> | undefined>(undefined);
  const active = useRef<string | undefined>(undefined);
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      runSerial.current++;
      if (active.current && api.cancel)
        void api.cancel({ session: active.current }).catch(() => {});
    };
  }, [api]);
  const patch = useCallback(
    (
      gen: number,
      change: (search: GeneratorSearch<Q, P>) => GeneratorSearch<Q, P>,
    ) =>
      update((session) => {
        if (
          !mounted.current ||
          !session.search ||
          session.search.generation !== gen
        )
          return session;
        const search = change(session.search);
        latest.current = search;
        return { ...session, search };
      }),
    [update],
  );
  const accept = useCallback(
    (gen: number, page: P) => {
      patch(gen, (search) => {
        // Discovery entries only append. Final sorting starts a new listing and invalidates pages.
        const final =
          !!page.progress && page.order_complete && !search.orderComplete;
        const first = !search.pages[1];
        return {
          ...search,
          sort: page.progress || page.order.applied ? search.sort : [],
          orderNote: page.order.reason ?? undefined,
          pool: page.pool,
          session: page.session,
          pages: final || first ? { 1: page } : { ...search.pages, 1: page },
          page: final || first ? 1 : search.page,
          requested: final || first ? 1 : search.requested,
          pageLoading: final ? false : search.pageLoading,
          finalOrderNotice: final || search.finalOrderNotice,
          total: page.total_combinations,
          pageCount: page.page_count,
          orderComplete: page.order_complete,
          progress: page.progress,
          status: page.progress?.status === "RUNNING" ? "running" : "idle",
          error: undefined,
          stats: page.stats,
        };
      });
    },
    [patch],
  );
  const drive = useCallback(
    async (gen: number, serial: number, first: P) => {
      let page = first;
      if (serial !== runSerial.current || !mounted.current) return;
      active.current = page.progress ? page.session : undefined;
      accept(gen, page);
      try {
        while (
          page.progress?.status === "RUNNING" &&
          api.advance &&
          serial === runSerial.current &&
          mounted.current
        ) {
          page = await api.advance({ session: page.session });
          if (serial !== runSerial.current || !mounted.current) return;
          accept(gen, page);
          await new Promise<void>((resolve) => setTimeout(resolve, 0));
          const shown = latest.current;
          if (
            shown &&
            shown.generation === gen &&
            !shown.orderComplete &&
            !shown.pageLoading &&
            shown.pool
          ) {
            const cached = shown.pages[shown.page];
            const wanted = Math.min(
              shown.pageSize,
              shown.total - (shown.page - 1) * shown.pageSize,
            );
            if (
              cached &&
              cached.combinations.length < wanted &&
              shown.page > 1
            ) {
              const refreshed = await api
                .page({
                  query: shown.query,
                  sort: shown.sort,
                  pool: shown.pool.frozen,
                  session: shown.session,
                  page: shown.page,
                  limit: shown.pageSize,
                })
                .catch((error) => {
                  patch(gen, (current) => ({
                    ...current,
                    error: () => errorMessage(error),
                  }));
                  return undefined;
                });
              if (serial !== runSerial.current || !mounted.current) return;
              if (!refreshed) continue;
              patch(gen, (current) =>
                current.orderComplete || current.page !== shown.page
                  ? current
                  : {
                      ...current,
                      pages: { ...current.pages, [shown.page]: refreshed },
                    },
              );
            }
          }
        }
      } catch (error) {
        if (serial !== runSerial.current || !mounted.current) return;
        if (api.cancel) {
          try {
            const stopped = await api.cancel({ session: page.session });
            if (serial !== runSerial.current || !mounted.current) return;
            accept(gen, stopped);
          } catch {
            /* An expired session cannot resume. */
          }
        }
        if (serial === runSerial.current)
          patch(gen, (search) => ({
            ...search,
            status: "failed",
            error: () => errorMessage(error),
            progress:
              search.progress?.status === "RUNNING"
                ? { ...search.progress, status: "CANCELLED" }
                : search.progress,
          }));
      }
    },
    [accept, api, patch],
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
      const serial = ++runSerial.current;
      if (active.current && api.cancel)
        void api.cancel({ session: active.current }).catch(() => {});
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
        await drive(gen, serial, page);
      } catch (error) {
        patch(gen, (search) => ({
          ...search,
          status: "failed",
          error: () => errorMessage(error),
        }));
      }
    },
    [api, update, patch, drive],
  );
  /** Shows page `page`, asking Rust to expand it only if it has not been received yet. */
  const go = useCallback(
    (search: GeneratorSearch<Q, P>, page: number) => {
      if (page < 1 || page > search.pageCount || search.pageLoading) return;
      const gen = search.generation;
      // A page is only asked for after the first answer, which is what carries the frozen pool.
      if (!search.pages[page] && !search.pool) return;
      const cached = search.pages[page];
      const cacheValid =
        cached &&
        (!search.progress ||
          cached.combinations.length >=
            Math.min(
              search.pageSize,
              search.total - (page - 1) * search.pageSize,
            ));
      if (cacheValid) {
        patch(gen, (current) =>
          search.progress && current.orderComplete !== search.orderComplete
            ? current
            : {
                ...current,
                page,
                requested: page,
                error: undefined,
                status: current.status === "failed" ? "idle" : current.status,
              },
        );
        return;
      }
      patch(gen, (current) => ({
        ...current,
        requested: page,
        status: search.progress ? current.status : "loading",
        pageLoading: true,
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
          patch(gen, (current) => {
            // A page requested before final ordering may arrive after it. Never mix both orders.
            if (
              search.progress &&
              current.orderComplete !== search.orderComplete
            )
              return current;
            if (
              search.progress &&
              answer.order_complete !== search.orderComplete
            )
              return { ...current, pageLoading: false };
            return {
              ...current,
              session: answer.session,
              pages: { ...current.pages, [page]: answer },
              page,
              requested: page,
              pageLoading: false,
              total: search.progress
                ? current.total
                : answer.total_combinations,
              pageCount: search.progress
                ? current.pageCount
                : answer.page_count,
              orderComplete: search.progress
                ? current.orderComplete
                : answer.order_complete,
              status: search.progress ? current.status : "idle",
            };
          }),
        )
        .catch((error) =>
          patch(gen, (current) => {
            if (
              search.progress &&
              current.orderComplete !== search.orderComplete
            )
              return current;
            return {
              ...current,
              pageLoading: false,
              status: search.progress ? current.status : "failed",
              error: () => errorMessage(error),
            };
          }),
        );
    },
    [api, patch],
  );
  const cancel = useCallback(
    async (search: GeneratorSearch<Q, P>) => {
      if (!api.cancel) return;
      const serial = ++runSerial.current;
      try {
        const page = await api.cancel({ session: search.session });
        if (serial === runSerial.current && mounted.current)
          accept(search.generation, page);
      } catch (error) {
        if (serial === runSerial.current)
          patch(search.generation, (current) => ({
            ...current,
            status: "failed",
            error: () => errorMessage(error),
            progress: current.progress
              ? { ...current.progress, status: "CANCELLED" }
              : undefined,
          }));
      }
    },
    [api, accept, patch],
  );
  const resume = useCallback(
    async (search: GeneratorSearch<Q, P>) => {
      if (!api.advance) return;
      const serial = ++runSerial.current;
      patch(search.generation, (current) => ({
        ...current,
        status: "running",
        error: undefined,
      }));
      try {
        const page = await api.advance({
          session: search.session,
          resume: true,
        });
        await drive(search.generation, serial, page);
      } catch (error) {
        if (serial === runSerial.current)
          patch(search.generation, (current) => ({
            ...current,
            status: "failed",
            error: () => errorMessage(error),
          }));
      }
    },
    [api, drive, patch],
  );
  return { start, go, cancel, resume };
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
  cancel?: (search: GeneratorSearch<Q, P>) => Promise<void>;
  resume?: (search: GeneratorSearch<Q, P>) => Promise<void>;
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
  const waiting = !!search.pageLoading || (!search.progress && busy(search));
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
              : search.progress
                ? "gsCombinationsFoundOne"
                : "gsCombinationsPartialOne"
            : search.orderComplete
              ? "gsCombinations"
              : search.progress
                ? "gsCombinationsFound"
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
  if (search.progress?.status === "RUNNING") status = t("gsRunning");
  else if (search.progress?.status === "CANCELLED") status = t("gsCancelled");
  else if (search.progress?.status === "INCOMPLETE") status = t("gsIncomplete");
  else if (search.status === "running") status = t("egSearching");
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
      {search.finalOrderNotice && (
        <p className="muted" role="note">
          {t("gsFinalOrderApplied")}
        </p>
      )}
      {search.orderNote && (
        <p role="note" className="notice" data-testid="order-not-applied">
          {engineText(search.orderNote)}
        </p>
      )}
      {search.progress && search.progress.status !== "COMPLETE" && (
        <>
          <p className="muted" role="note">
            {t(
              search.progress.status === "INCOMPLETE"
                ? "gsIncompleteResults"
                : "gsPartialResults",
            )}
          </p>
          <p className="muted" role="note">
            {t(
              search.progress.status === "INCOMPLETE"
                ? "gsOrderIncomplete"
                : "gsOrderPending",
            )}
          </p>
          {search.progress.reason && (
            <p role="note" className="notice">
              {engineText(search.progress.reason)}
            </p>
          )}
        </>
      )}
      {answered && !search.orderComplete && !search.progress && (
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

export function SearchProgress<Q, P extends SearchPage>({
  search,
  controller,
}: {
  search: GeneratorSearch<Q, P>;
  controller: {
    cancel?: (search: GeneratorSearch<Q, P>) => Promise<void>;
    resume?: (search: GeneratorSearch<Q, P>) => Promise<void>;
  };
}) {
  return (
    <>
      {search.progress && (
        <div className="generator-progress" aria-label={t("gsProgressLabel")}>
          <p role="status">
            {tf("gsProgress", {
              complete: count(search.progress.completed_partitions),
              total: count(search.progress.total_partitions),
            })}
          </p>
          {search.progress.phase === "ORDERING" && <p>{t("gsOrdering")}</p>}
          {search.progress.status === "RUNNING" && controller.cancel && (
            <button
              type="button"
              onClick={() => void controller.cancel!(search)}
            >
              {t("gsCancel")}
            </button>
          )}
          {search.progress.status === "CANCELLED" && controller.resume && (
            <>
              <button
                type="button"
                disabled={busy(search)}
                onClick={() => void controller.resume!(search)}
              >
                {t("gsResume")}
              </button>
              <p className="muted">{t("gsResumeNote")}</p>
            </>
          )}
        </div>
      )}
    </>
  );
}
