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
