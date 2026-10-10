import {
  act,
  render,
  renderHook,
  screen,
  waitFor,
} from "@testing-library/react";
import { useState } from "react";
import { expect, it, vi } from "vitest";
import {
  CombinationPager,
  SearchNotices,
  useGeneratorSearch,
  type GeneratorSearch,
  type SearchApi,
  type SearchPage,
} from "./generatorSearch";
import { allPool } from "./collectionsFixtures";

/** A search whose ranking makes hundreds of thousands of pages (a wide Accessory query). */
const PAGES = 262_256;

type Q = { n: number };
type Session = { search?: GeneratorSearch<Q, SearchPage> };

const answer = (page: number): SearchPage => ({
  session: "s-1",
  page,
  page_size: 10,
  page_count: PAGES,
  total_combinations: PAGES * 10 - 4,
  order_complete: false,
  order: { requested: false, applied: true, reason: null },
  combinations: [],
  counts: { combinations: 0, profiles: 0, variants: 0, complete: true },
  stats: { states_processed: 1, empty_slots: [] },
  pool: allPool(),
});

const progress = (status: "RUNNING" | "CANCELLED" | "COMPLETE", found = 0) => ({
  status,
  phase: status === "COMPLETE" ? ("COMPLETE" as const) : ("SEARCHING" as const),
  batches: 1,
  completed_partitions: 1,
  total_partitions: 4,
  found_combinations: found,
  reason: null,
});
const progressiveAnswer = (
  status: "RUNNING" | "CANCELLED" | "COMPLETE",
  found = 0,
): SearchPage => ({
  ...answer(1),
  progress: progress(status, found),
  total_combinations: found,
  order_complete: status === "COMPLETE",
  page_count: Math.ceil(found / 10),
});
function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((done) => {
    resolve = done;
  });
  return { resolve, promise };
}
it("automatically advances progressive searches and preserves requested ordering while pending", async () => {
  const held = deferred<SearchPage>();
  const advance = vi
    .fn()
    .mockResolvedValueOnce(progressiveAnswer("RUNNING", 12))
    .mockReturnValueOnce(held.promise);
  const api: SearchApi<Q, SearchPage> = {
    start: async () => ({
      ...progressiveAnswer("RUNNING"),
      order: { requested: true, applied: false, reason: null },
    }),
    page: vi.fn(),
    advance,
  };
  const hook = renderHook(() => {
    const [session, update] = useState<Session>({});
    return { session, ...useGeneratorSearch(api, update) };
  });
  let job!: Promise<void>;
  const sort = [
    {
      target: {
        type: "STAT" as const,
        stat_id: "stat:hp",
        kind: "ADD_PERCENT_POINTS|ADDITIVE",
      },
      direction: "DESC" as const,
    },
  ];
  act(() => {
    job = hook.result.current.start({ n: 1 }, 10, undefined, undefined, sort);
  });
  await waitFor(() => expect(advance).toHaveBeenCalledTimes(2));
  expect(hook.result.current.session.search?.sort).toEqual(sort);
  expect(hook.result.current.session.search?.status).toBe("running");
  expect(hook.result.current.session.search?.total).toBe(12);
  await act(async () => {
    held.resolve(progressiveAnswer("COMPLETE", 24));
    await job;
  });
  expect(hook.result.current.session.search?.status).toBe("idle");
  expect(hook.result.current.session.search?.orderComplete).toBe(true);
  expect(Object.keys(hook.result.current.session.search!.pages)).toEqual(["1"]);
});
it("cancel retains partials, ignores an in-flight response, and resumes the same session", async () => {
  const held = deferred<SearchPage>();
  const advance = vi
    .fn()
    .mockReturnValueOnce(held.promise)
    .mockResolvedValueOnce(progressiveAnswer("COMPLETE", 30));
  const cancel = vi.fn(async () => progressiveAnswer("CANCELLED", 12));
  const api: SearchApi<Q, SearchPage> = {
    start: async () => progressiveAnswer("RUNNING", 12),
    page: vi.fn(),
    advance,
    cancel,
  };
  const hook = renderHook(() => {
    const [session, update] = useState<Session>({});
    return { session, ...useGeneratorSearch(api, update) };
  });
  let job!: Promise<void>;
  act(() => {
    job = hook.result.current.start({ n: 1 }, 10);
  });
  await waitFor(() => expect(advance).toHaveBeenCalledTimes(1));
  await act(() =>
    hook.result.current.cancel(hook.result.current.session.search!),
  );
  expect(hook.result.current.session.search?.progress?.status).toBe(
    "CANCELLED",
  );
  await act(async () => {
    held.resolve(progressiveAnswer("RUNNING", 18));
    await job;
  });
  expect(hook.result.current.session.search?.total).toBe(12);
  await act(() =>
    hook.result.current.resume(hook.result.current.session.search!),
  );
  expect(advance).toHaveBeenLastCalledWith({ session: "s-1", resume: true });
  expect(hook.result.current.session.search?.progress?.status).toBe("COMPLETE");
});
it("an advance error cancels the worker and never leaves a false running status", async () => {
  const api: SearchApi<Q, SearchPage> = {
    start: async () => progressiveAnswer("RUNNING", 12),
    page: vi.fn(),
    advance: vi.fn(async () => {
      throw new Error("IPC lost");
    }),
    cancel: vi.fn(async () => progressiveAnswer("CANCELLED", 12)),
  };
  const hook = renderHook(() => {
    const [session, update] = useState<Session>({});
    return { session, ...useGeneratorSearch(api, update) };
  });
  await act(() => hook.result.current.start({ n: 1 }, 10));
  expect(hook.result.current.session.search?.status).toBe("failed");
  expect(hook.result.current.session.search?.progress?.status).toBe(
    "CANCELLED",
  );
  expect(hook.result.current.session.search?.total).toBe(12);
});
it("running partials show pending totals and ordering instead of a work-limit warning", () => {
  const search = {
    generation: 1,
    query: { n: 1 },
    sort: [],
    source: { type: "ALL" },
    session: "s-1",
    pageSize: 10,
    pages: { 1: progressiveAnswer("RUNNING", 12) },
    page: 1,
    requested: 1,
    total: 12,
    pageCount: 2,
    orderComplete: false,
    status: "running",
    progress: progress("RUNNING", 12),
  } as GeneratorSearch<Q, SearchPage>;
  render(
    <>
      <SearchNotices search={search} emptyNotice={null} onRetry={() => {}} />
      <CombinationPager search={search} onPage={() => {}} />
    </>,
  );
  expect(screen.getByText("Search in progress")).toBeInTheDocument();
  expect(screen.getByText(/discovery order/)).toBeInTheDocument();
  expect(screen.queryByTestId("order-partial")).not.toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Next" })).toBeEnabled();
});

function setup() {
  const page = vi.fn(async (request: { page: number }) => answer(request.page));
  const api: SearchApi<Q, SearchPage> = {
    start: async () => answer(1),
    page,
  };
  const hook = renderHook(() => {
    const [session, update] = useState<Session>({});
    return { session, ...useGeneratorSearch(api, update) };
  });
  return { hook, page };
}

it("terminal incomplete searches expose known pages without promising completion or zero results", () => {
  const search = {
    generation: 1,
    query: { n: 1 },
    sort: [],
    source: { type: "ALL" },
    session: "s-1",
    pageSize: 10,
    pages: { 1: progressiveAnswer("RUNNING", 12) },
    page: 1,
    requested: 1,
    total: 12,
    pageCount: 2,
    orderComplete: false,
    status: "idle",
    progress: { ...progress("RUNNING", 12), status: "INCOMPLETE" },
  } as GeneratorSearch<Q, SearchPage>;
  render(
    <>
      <SearchNotices search={search} emptyNotice={null} onRetry={() => {}} />
      <CombinationPager search={search} onPage={() => {}} />
    </>,
  );
  expect(screen.getByText(/Incomplete search/)).toBeInTheDocument();
  expect(
    screen.getByText(/missing results cannot be ruled out/),
  ).toBeInTheDocument();
  expect(
    screen.getByText(/Their global order is not final/),
  ).toBeInTheDocument();
  expect(
    screen.queryByText(/will be available when the search completes/),
  ).not.toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Next" })).toBeEnabled();
});

it("keeps only the pages it has received, however many pages the ranking makes", async () => {
  const { hook, page } = setup();
  await act(() => hook.result.current.start({ n: 1 }, 10));
  const search = () => hook.result.current.session.search!;
  expect(search().pageCount).toBe(PAGES);
  // Nothing proportional to the page count: one received page, one key.
  expect(Object.keys(search().pages)).toEqual(["1"]);

  await act(async () => hook.result.current.go(search(), 2));
  await waitFor(() => expect(search().page).toBe(2));
  await act(async () => hook.result.current.go(search(), PAGES));
  await waitFor(() => expect(search().page).toBe(PAGES));
  expect(Object.keys(search().pages).sort()).toEqual(
    ["1", "2", String(PAGES)].sort(),
  );
  expect(page).toHaveBeenCalledTimes(2);

  // Going back to pages already expanded asks Rust for nothing and keeps the cache as it was.
  for (const back of [2, 1, PAGES, 2]) {
    await act(async () => hook.result.current.go(search(), back));
    expect(search().page).toBe(back);
  }
  expect(page).toHaveBeenCalledTimes(2);
  expect(Object.keys(search().pages)).toHaveLength(3);
});

it("renders a pager of two buttons and a counter, never a control per page", () => {
  const search = {
    generation: 1,
    query: { n: 1 },
    sort: [],
    source: { type: "ALL" },
    pool: allPool(),
    session: "s-1",
    pageSize: 10,
    pages: { 1: answer(1) },
    page: 1,
    requested: 1,
    total: PAGES * 10 - 4,
    pageCount: PAGES,
    orderComplete: false,
    status: "idle",
  } as GeneratorSearch<Q, SearchPage>;
  const { container } = render(
    <CombinationPager search={search} onPage={() => {}} />,
  );
  expect(container.querySelectorAll("button")).toHaveLength(2);
  expect(screen.getByText("Page 1 of 262,256")).toBeInTheDocument();
  expect(container.querySelectorAll("*").length).toBeLessThan(10);
});

it("browses stable provisional pages, retains them through batches/cancel, then rejects a late discovery page", async () => {
  const held = deferred<SearchPage>();
  const nextBatch = deferred<SearchPage>();
  const latePage = deferred<SearchPage>();
  const make = (
    status: "RUNNING" | "CANCELLED" | "COMPLETE",
    total: number,
    page = 1,
  ): SearchPage => ({
    ...progressiveAnswer(status, total),
    page,
    combinations: Array.from(
      { length: Math.min(10, total - (page - 1) * 10) },
      (_, i) =>
        `${status === "COMPLETE" ? "final" : "found"}-${(page - 1) * 10 + i}`,
    ),
  });
  const api: SearchApi<Q, SearchPage> = {
    start: async () => make("RUNNING", 30),
    advance: vi
      .fn()
      .mockReturnValueOnce(held.promise)
      .mockReturnValueOnce(nextBatch.promise),
    cancel: async () => make("CANCELLED", 40),
    page: vi
      .fn()
      .mockImplementationOnce(async () => make("RUNNING", 30, 2))
      .mockReturnValueOnce(latePage.promise),
  };
  const hook = renderHook(() => {
    const [session, update] = useState<Session>({});
    return { session, ...useGeneratorSearch(api, update) };
  });
  let job!: Promise<void>;
  act(() => {
    job = hook.result.current.start({ n: 1 }, 10);
  });
  await waitFor(() => expect(api.advance).toHaveBeenCalledTimes(1));
  await act(async () =>
    hook.result.current.go(hook.result.current.session.search!, 2),
  );
  await waitFor(() => expect(hook.result.current.session.search?.page).toBe(2));
  const before = hook.result.current.session.search!.pages[2].combinations;
  act(() => held.resolve(make("RUNNING", 40)));
  await waitFor(() => expect(api.advance).toHaveBeenCalledTimes(2));
  expect(hook.result.current.session.search?.page).toBe(2);
  expect(hook.result.current.session.search?.pages[2].combinations).toEqual(
    before,
  );
  act(() => hook.result.current.go(hook.result.current.session.search!, 3));
  expect(hook.result.current.session.search?.pageLoading).toBe(true);
  await act(async () => {
    nextBatch.resolve(make("COMPLETE", 50));
    await job;
  });
  expect(hook.result.current.session.search?.page).toBe(1);
  expect(hook.result.current.session.search?.finalOrderNotice).toBe(true);
  await act(async () => {
    latePage.resolve(make("RUNNING", 40, 3));
  });
  expect(hook.result.current.session.search?.page).toBe(1);
  expect(Object.keys(hook.result.current.session.search!.pages)).toEqual(["1"]);
  expect(hook.result.current.session.search?.status).toBe("idle");
});

it("refreshes a growing last provisional page and permits navigation while cancelled", async () => {
  const held = deferred<SearchPage>();
  const final = deferred<SearchPage>();
  const make = (
    status: "RUNNING" | "CANCELLED" | "COMPLETE",
    total: number,
    page = 1,
  ): SearchPage => ({
    ...progressiveAnswer(status, total),
    page,
    combinations: Array.from(
      { length: Math.min(10, total - (page - 1) * 10) },
      (_, i) => (page - 1) * 10 + i,
    ),
  });
  let total = 12;
  const api: SearchApi<Q, SearchPage> = {
    start: async () => make("RUNNING", 12),
    advance: vi
      .fn()
      .mockReturnValueOnce(held.promise)
      .mockReturnValueOnce(final.promise),
    page: vi.fn(async (r) => make("RUNNING", total, r.page)),
    cancel: async () => make("CANCELLED", total),
  };
  const hook = renderHook(() => {
    const [session, update] = useState<Session>({});
    return { session, ...useGeneratorSearch(api, update) };
  });
  let job!: Promise<void>;
  act(() => {
    job = hook.result.current.start({ n: 1 }, 10);
  });
  await waitFor(() => expect(api.advance).toHaveBeenCalledTimes(1));
  await act(async () =>
    hook.result.current.go(hook.result.current.session.search!, 2),
  );
  await waitFor(() =>
    expect(
      hook.result.current.session.search?.pages[2].combinations,
    ).toHaveLength(2),
  );
  total = 25;
  act(() => held.resolve(make("RUNNING", total)));
  await waitFor(() =>
    expect(
      hook.result.current.session.search?.pages[2].combinations,
    ).toHaveLength(10),
  );
  await act(() =>
    hook.result.current.cancel(hook.result.current.session.search!),
  );
  expect(hook.result.current.session.search?.page).toBe(2);
  await act(async () =>
    hook.result.current.go(hook.result.current.session.search!, 3),
  );
  await waitFor(() => expect(hook.result.current.session.search?.page).toBe(3));
  expect(hook.result.current.session.search?.progress?.status).toBe(
    "CANCELLED",
  );
  await act(async () => {
    final.resolve(make("RUNNING", 30));
    await job;
  });
});
