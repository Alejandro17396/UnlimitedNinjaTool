# M9.2 — Generator Search Sessions / Cached Ranking

Implemented 2026-10-03 on branch `feat/milestone-1-rust-core` from HEAD `966f416` (`feat(generator): close M9.1 Equipment Generator UX alignment`). **Accepted by the user after manual review and formally closed 2026-10-03** (`feat(generator): close M9.2 Generator search sessions`). The Intake / package / catalogue-update work that lives in the same working tree is a separate, unclosed block and is not part of this closure (see "Separation from the Intake work"). Decisions: [ADR-034](adr/ADR-034-generator-search-sessions.md).

## Problem

Every page of both Generators ran `rank_structures()` again: Generate ranked, sorted, expanded page 1 and threw the ranking away; Next ranked the same list again to expand page 2. Measured over the 185-definition catalogue (release build, this machine), the ranking was 93–99.9 % of the time of every page and expanding a page from known structures cost milliseconds. The catalogue lock was held for the whole computation, and a response whose view had been left was lost.

## What changed

### Engine (`engine::equipment_generator`, `engine::accessory_generator`)

- `EquipmentSolver::rank()` / `AccessorySolver::rank()` run the existing ranking walk (same algorithm, caps and order) and return an opaque `StructuralRanking` (`len`, `is_empty`, `is_complete`, `stats`, `bytes_per_entry`).
- `combinations_slice(&ranking, start, end)` expands exactly the structures at those positions into `GeneratedCombination`s with all their Stage Profiles (`build_combination`; `confirm` and the canonical evaluator keep the same authority). It never ranks. A ranking made for another pool or query shape is refused (`INVALID_CURSOR`).
- `combinations_page(cursor, limit)` is kept as the wrapper (`rank` + the cursor loop it always had) and now reports `total_combinations` in Equipment too. It is the oracle the new path is tested against.
- **Compact ranking:** an entry keeps only the structure and the canonical first loadout as `u16` candidate indices: **36 bytes (Equipment) and 24 bytes (Accessories)** instead of 168. The query vector only decided the position in the order, which the position already carries. No result, order, cap or semantics changed; the DP is untouched.
- Under the existing `reference` test feature, solvers count the ranking walks they ran (`rank_calls`), so tests prove a page is expanded without another one without any production counter.

### Application

- `search_session.rs` (shared): `SearchSlot<S>` (at most one `SearchEntry` per Generator: opaque id, key of query + catalogue, the Generator's data), `ComputeGate`, `SearchSuperseded` (`SUPERSEDED`) and the common `SearchPageDto<C, S>` (`session`, `page`, `page_size`, `page_count`, `total_combinations`, `order_complete`, `combinations`, `counts`, `stats`).
  - **Latest request wins:** a start that is replaced while waiting for the gate never builds; one replaced while building publishes nothing.
  - **One ranking at a time:** both Generators share one gate (not `DesktopState`).
  - **Recovery:** a page request carries session id and query; if the session is gone or belongs to another query/catalogue the ranking is rebuilt for the query carried (identical result). A rebuilt session is kept only if the slot is empty, so a late request of an older search cannot displace a newer one.
  - `builds()` counts the rankings a slot built (used by tests).
- `equipment_generator` / `accessory_generator`: `EquipmentSearch` / `AccessorySearch` (owned snapshot `Arc`, pool, query, ranking; the borrowed solver is rebuilt per page in ~3–4 ms), `start_search`, `search_page`, `variants_for_snapshot`, `retained_bytes`. `build_capped` (tests) lowers the ranking cap to provoke partial rankings. The stateless `generate`/`variants` stay (tests, oracle).

### Tauri (`src-tauri/src/generators.rs`)

- `GeneratorState`: one shared `Arc<CatalogueSnapshot>` (read once under the catalogue lock, then shared; the catalogue is only replaced at startup), the two session slots and the gate.
- New commands `start_equipment_search`, `get_equipment_search_page`, `start_accessory_search`, `get_accessory_search_page`; `list_*_profile_variants` moved to the shared snapshot. The old `generate_*_loadouts` commands were removed (their cursor contract no longer has a user). None of the Generator commands holds `DesktopState` while computing, so images, details and Builders keep answering during a long search.

### Frontend

- `generatorSearch.tsx` (shared): `useGeneratorSearch` (start, go, generation-based stale protection, latest search wins), the state type, `CombinationPager`, `SearchSummary`, `SearchNotices` and the count helpers; both Generators use it. The controller is created in `App` next to the session state, so a response always lands in the session, mounted view or not (leaving the Generator while Rust ranks no longer loses the answer or repeats the ranking).
- `Page X of Y` comes from the first answer (`page_count`), exact, never "at least". The structural total is `search.total` from Rust.
- The shown page changes only when the requested one arrives; while it does the pager waits and the status says **`Loading combination details…`** (a first search says `Searching…`). Received pages are kept and never change; Previous/Next over received pages ask nothing.
- `order_complete == false`: the total reads `N Structural Combinations found before the work limit`, the pages are those of that partial ranking, and a separate warning says the work limit was reached and Structural Combinations may be missing. The text "The whole pool was searched." is shown only for a complete ranking (Equipment showed it next to the partial warning before). A partial ranking with no combination says it stopped before confirming any and that this does not mean none exists, not "No combination … satisfies".
- **Removed:** the **Stop** button, "Load more"/"Continue searching" and the "at least" structural pager. With the ranking made once there is nothing to resume; Generate stays available while a search runs and the latest wins (Rust cannot cancel a ranking, so an abandoned one finishes and is discarded). `Retry` repeats the same page, or the search if its first answer failed.

## Measurements (release, 185-definition catalogue copy, this machine)

First page = `start_search` (ranking + page 1); later pages = `search_page` (expansion + DTO, JSON included in the figure noted separately); "before" = the stateless cursor request for page 2 that ranked again. The session retains the ranking plus the owned pool; the transient peak is the DP of the single ranking.

| Query | N (pages) | First page | Page 2 / 3 from the session | Page 2 before | Retained (ranking only) | Transient peak |
|---|---|---|---|---|---|---|
| Equipment Attack≥40 and Damage Rate≥30, standard compositions | 2,631 (132) | 113 ms | 15 / 15 ms | 175 ms | 0.6 MB (0.09 MB) | ~10 MB |
| Equipment Attack≥0, standard | 20,529 (1,027) | 267 ms | 16 / 15 ms | 326 ms | 1.2 MB (0.7 MB) | ~26 MB |
| Equipment Attack≥40, every composition | 113,819 (5,691) | 3,612 ms | 21 / 20 ms | 4,178 ms | 4.4 MB (3.9 MB) | ~72 MB |
| Accessory Attack≥60 (bonuses) | 169,770 (16,977) | 318 ms | 13 / 12 ms | 384 ms | 4.5 MB (3.9 MB) | ~91 MB |
| Accessory Attack≥30 (bonuses) | 1,794,520 (179,452) | 2,772 ms | 18 / 14 ms | 3,025 ms | 41.7 MB (41 MB) | ~790 MB |
| Accessory Attack≥0 (bonuses), **partial** | 2,622,560 (262,256) | 8,613 ms | 20 / 18 ms | 9,227 ms | 60.6 MB (60 MB) | ~1.58 GB |

- A page after the first now costs 6–21 ms (expansion of 10–20 structures, presentation and JSON: 80–490 KB per page, 0.1–0.8 ms to serialize). The last page costs the same as any. Rankings built per session: 1, however many pages are read.
- Retained memory at the previous 168 bytes per entry would have been 0.4 / 3.3 / 18 MB (Equipment) and 27 / 288 / 420 MB (Accessories): the compact entry makes the largest measured session **60 MB**.
- The transient peak of a ranking (up to ~1.6 GB for the widest Accessory queries) is the DP's own and is unchanged; it now happens once per search, never twice at once (compute gate).
- What remains per page is the expansion plus presentation (Equipment also rebuilds its option DTOs for every page; not measured separately). At 6–21 ms no prefetch is warranted.

## Tests

- **Engine** (`equipment_generator_ranking.rs`, `accessory_generator_ranking.rs`, 7 + 6 tests): pages sliced from one ranking equal the cursor walk for several queries and page sizes; one ranking walk serves every page (`rank_calls == 1` while the walk needs one per page); any slice, backwards or repeated, is the same part of the listing; the total equals the listing length; capped rankings are partial, deterministic and equal to the walk under the same cap; a ranking cut before its first candidate has N = 0 and `order_complete = false`, a query nobody satisfies has N = 0 and `order_complete = true`; a ranking of another pool is refused; the entry size is bounded.
- **Application**: `search_session.rs` unit tests (latest wins, a replaced start never builds, rankings of different Generators never run concurrently, session lookup/rebuild, identifiers, failed build keeps the previous session) and `tests/search_sessions.rs` (12 tests; both Generators: Generate creates the session and page 1 with total and page count; pages equal the stateless listing and never rank again; Previous/Next stable; a new Generate replaces the session; a stale page request cannot displace it; a cleared or invented session is rebuilt with identical results; partial ranking and N = 0; Concrete Variants identical from the shared snapshot; plus one test with the real Generators that holds the gate while query A, then query B on the same Generator and an Equipment search are started: nothing ranks while the gate is busy, A is abandoned without ever ranking, B is the visible session and the other Generator ranks once, afterwards).
- **Frontend**: 312 tests (Equipment 49, Accessory 38, `generatorSearch.test.tsx` 2). New/changed: page count from the first answer without "at least"; pages from one session without searching again; `Loading combination details…` while the visible page stays and the pager waits; failure and retry of a page and of a first search; a new Generate replaces the search and a late answer of the old one is not published; the answer of a search that finishes while another view is open is kept and not asked again; leaving and returning keeps the page without a request; pages never change when others arrive; a partial ranking never says "The whole pool was searched." and shows its separate warning; N = 0 partial is not "no combination satisfies".
- **Native**: the Equipment and Accessory Generator desktop tests pass against the debug executable with isolated data (the Equipment one now expects `Page 1 of 2` from the first answer and the new count lines).
- Full Rust workspace (`cargo test --workspace --no-fail-fast`, includes the existing differential suites against the exhaustive oracles): **544 passed, 0 failed, 12 ignored**; `cargo fmt --check`, workspace/all-target Clippy `-D warnings`, Prettier, TypeScript and the frontend build pass.

## Final checks before closure (2026-10-03)

Run after the user's manual acceptance (Equipment with every composition and a loose criterion, taking close to a minute for the first answer; Accessory with loose criteria and hundreds of thousands of pages; navigation correct once the ranking exists).

1. **Page counts of any size.** The frontend keeps `pages: Record<number, Page>` with only the pages received; `pageCount` and `total` are plain numbers; the pager renders Previous, `Page X of Y` and Next, never a control per page. Nothing is allocated per page of the ranking. `generatorSearch.test.tsx` checks it with a 262,256-page ranking (one key after the first answer, three after visiting pages 2 and 262,256, two buttons and one counter in the DOM).
2. **Latest wins, with real rankings.** Race on the 185-definition catalogue copy (release): A = Accessory Attack ≥ 30 (2.8 s), B = Accessory Attack ≥ 60 started 0.3 s later, C = Equipment Attack ≥ 40 (0.1 s alone) started 0.5 s later. A finished at 2.69 s as `SUPERSEDED` and published nothing; B (N = 169,770, 16,977 pages) became the visible session at 3.05 s; C ranked only after both (3.18 s), so the compute gate serialised the three heavy rankings; rankings built: 2 Accessory (A, B), 1 Equipment. The same contract is pinned deterministically by the new test in `search_sessions.rs` and by the slot unit tests.
3. **Navigation during Generate.** A search that finishes while another view is open is stored by the controller in `App`; coming back shows it without asking Rust again (Equipment and Accessory frontend tests count the `start_*`/`get_*_page` calls: 1 and 0).
4. **Partial ranking.** Real case: Accessory Attack ≥ 0 reaches the work limit: `order_complete = false`, N = 2,622,560 over 262,256 pages (the partial ranking only), first answer 8.95 s. The UI never prints "The whole pool was searched." for it, shows the separate work-limit warning and `N Structural Combinations found before the work limit`; N = 0 partial (reproduced with the capped hooks, engine, application and frontend tests) says it stopped before confirming any combination and that this does not mean none exists.
5. **Previous and cache.** Visited pages are served from the frontend cache: tests count the page requests and Previous/Next over received pages add none.

## Known limitations (accepted)

- The first answer of a very wide query costs its whole ranking (seconds; close to a minute for the widest every-composition Equipment query tried by hand), with the DP's transient peak (up to ~1.6 GB for the widest Accessory queries), once per search and never two at once. The solver cannot be cancelled: an abandoned ranking finishes and is discarded.
- A ranking that reaches the work limit is partial: its total and page count describe only what was examined.
- Page totals can be very large (262,256 pages measured) and the pager is only Previous / Next.
- Equipment rebuilds its option DTOs per page (not measured separately; pages cost 6–21 ms).

## Separation from the Intake work

The tree also holds the Intake / package / catalogue-update block (unclosed, untouched here). M9.2 touches three files that also contain Intake hunks, kept apart by hunk: `crates/application/src/lib.rs` (M9.2: `pub mod search_session;`; Intake: `pub mod catalogue_update;`), `src-tauri/src/lib.rs` (M9.2: `mod generators;`, the removed/moved Generator commands, the handler list, `app.manage(GeneratorState)`, `SUPERSEDED` in `from_generator`; Intake: `mod catalogue_install;`, the install arguments, media roots) and `frontend/src/api.ts` (M9.2: search/page types and commands, `SUPERSEDED`; Intake: `release_year`/`release_month` on `Summary`). Everything else of M9.2 is in files the Intake does not touch.

## Files

Engine: `src/equipment_generator.rs`, `src/accessory_generator.rs`, `tests/equipment_generator_ranking.rs`, `tests/accessory_generator_ranking.rs`. Application: `src/search_session.rs`, `src/equipment_generator.rs`, `src/accessory_generator.rs`, `src/lib.rs`, `tests/search_sessions.rs`. Tauri: `src/generators.rs`, `src/lib.rs`. Frontend: `generatorSearch.tsx`, `EquipmentGenerator.tsx`, `AccessoryGenerator.tsx`, `App.tsx`, `api.ts`, `i18n/en.ts` and the two Generator test files. Tools: `tools/desktop-smoke.mjs`. Frontend tests also `generatorSearch.test.tsx`. Docs: this report, ADR-034, `CURRENT-STATE.md`, `START-HERE-NEXT-SESSION.md`.

## Not done (out of scope, as requested)

DP/`RANK_CAP`/work-limit changes, background search, page prefetch, Pause/Continue, cooperative cancellation of the solver, query history or persistence, sending the ranking to the frontend, reordering loaded results, other pager improvements (a 179,452-page total is shown as it is) and changes to Composition or to Concrete Variants.
