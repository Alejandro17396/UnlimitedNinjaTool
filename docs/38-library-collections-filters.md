# 38 — Library & Collections Advanced Filtering

Status: accepted and closed 2026-10-06 (based on HEAD `8b78268`).
Decision record: [ADR-040](adr/ADR-040-library-collections-filters.md).

## What it is

The side **Library** (Ninjas, Equipment, Accessories) and the member pickers of **Collections** can be
narrowed by the same semantic filters the Builders and the Ninja Selector already have:

| List | Query | Rust command |
| --- | --- | --- |
| Ninjas | `NinjaQuery` (own stats, static effects with their target, immunities, awakening, Match ALL/ANY) | `filter_ninjas` |
| Equipment sets | `SemanticQuery` (scope 2/4/6, aggregation, stage, criteria, Match ALL/ANY) | `filter_equipment_sets` |
| Accessory sets | `AccessoryQuery` (one group per scope; groups are **united**) | `filter_accessory_sets` |

Nothing new was added to the engine: the answer to "which entities match, at which stage, and why" is
still Rust's. A list shows `name AND simple facets AND advanced answer`.

## Behaviour

- **Controls** under the search box: Role and Combat type (Ninjas only; from the typed codes, so Fusion
  and any future value appear by themselves), **Advanced filters · n**, **Clear all filters · n**, the
  applied criteria as removable chips and the state of the query. The drawer is the Builders' own
  (Equipment/Accessories) or, for Ninjas, the Selector's editor in a side drawer (the list pane is too
  narrow for its rows).
- **Static effects of a Ninja** keep their target (Self, All allies, Allies · Nature, All enemies, the
  CC-vs-enemies variants) because the engine already resolves them per target; every stat that some
  Ninja gives statically is offered.
- **Static-effect blocks** (`ninjaEffects.ts`). The editor works with blocks (several targets of one
  family x several effect lines) and Rust still receives the atomic criteria: `targets x lines`, one or
  two atoms per line. `groupAtoms` rebuilds the blocks from the atoms deterministically, so editing,
  chips and removal are driven by the query. Receiver Nature (`Allies · Earth`) and enemy qualifier
  (`CC vs enemies · Earth`) are different families and controls and are never merged. Match ALL means
  every generated atom in the same awakening; Match ANY means one is enough. Nested expressions such as
  `(Earth OR Water) AND CC` are not supported.
- **Direction / amount in words.** Increase|Reduce x any amount|at least|exactly|at most + a
  non-negative value is translated to the signed comparison (Reduce at least 30 = `LTE -30`). A
  contribution type whose id starts with `REDUCE_` already stores a positive magnitude, so no sign is
  flipped and "Increase" is disabled for it. "At most" is two atoms (the bound plus a sign test) and is
  therefore refused under Match ANY. A "signed value (advanced)" direction keeps any raw comparison.
- **Unanswered queries never show the unfiltered list**: with a query applied the list waits for Rust.
  A failed query shows the error and Retry.
- **Accessories** also expose the existing full-set evaluation in plain words: *Specific bonus* (the
  8-piece bonus alone) or *Full set cumulative* (the four pair bonuses plus the 8-piece bonus of the same
  stage, same stat and contribution type). It already lived in Rust (`accessory_bonuses`, tested); only
  the UX names changed.
- **Accessories**: a set is listed when it matches in **at least one** group (the Builder's union). The
  pieces-projection selector is hidden here (whole sets are listed) and the groups ask for the entire set.
- **Reasons**: Ninjas show what they give (as in the Selector); sets show the stages that matched
  (`Matches at R1, R2`; Accessories per group). Selecting a set in the Library also shows the full audit
  of the match ("Why it matches"). A matched stage is **information only**: it never touches a stage
  policy.
- **Collections**: the filter only decides which **candidates** are listed. Members are never filtered,
  "already a member" still shows, `addMember` and the stage policy are unchanged, and the Collection
  stores nothing about the filter. A short note says so while a filter is active.
- **Collections layout** (same for Ninjas, Equipment and Accessories): `Collections (n) | Members (n) |
  Available <kind> (n)`, three zones of fixed height; the page itself does not scroll. Every list is
  paged by the shared `Pager`/`usePaging` (8 rows): the Collections, the members of the selected
  Collection and the filtered catalogue ("Available Equipment (17 of 30)"). Paging is presentation
  only: membership comes from the Collection, so `Add`/`Member` is right on any page; a changed
  search or filter returns the catalogue to its first page and a removed last row never leaves an
  invalid page. The catalogue belongs to the domain (its search, filters and page survive selecting
  another Collection). Below 1100 px the zones stack and the page scrolls.
- **Persistence**: filters are application state (`useFilterSession` in `App`) kept while the user
  navigates between views and lost when the app closes. The Library and the Collection pickers have
  separate sessions, one per domain. Nothing is written to SQLite; no migration; the Collection schema
  is untouched.

## Architecture

- `frontend/src/libraryFilters.tsx`: `useLibraryFilter(domain, session)` composes the existing hooks
  (`useNinjaFilter`, `useSemanticFilter`, `useAccessoryFilter`) behind one interface (`allows(id)`,
  `facetsAllow`, `reasons(id)`, `chips`, `explanation(id)`, `clearAll`, `signature`, `drawer()`), and
  `LibraryFilterBar` renders it. The three hooks only gained an optional `persist` argument
  (`useAppliedState`) so their applied query can live in the session; Builders do not pass it and behave
  as before. `useAccessoryFilter.allowsSet` is the set-level counterpart of the piece-level `allows`.
- The applied query is plain serializable data (`FilterState`), not UI state: a future preset is just
  `apply(query)`.
- Rust: `query_*_in(&CatalogueSnapshot, …)` and `ninja_filter_options_in` are the bodies of the existing
  repository functions (kept as wrappers). New `src-tauri/src/library_filters.rs` hosts the six filter
  commands over the shared snapshot and adds `get_equipment_semantic_options` /
  `get_accessory_semantic_options` (options alone, without the builders' pieces and previews).
  `CandidateEntityDto` gained `role_code` / `combat_type_code` (Ninjas) for the picker's facets.

## Performance

The filter commands used to re-read and re-validate the whole catalogue from SQLite on every call
(`repository.snapshot()`). They now use `SharedSnapshot` like Collections and the Generators (read once,
no catalogue lock). `ninja_filter_catalogue` is still recomputed per query (81 Ninjas, not measured as a
problem); caching it was left out of scope.

## Out of scope (unchanged)

Tank/DPS/Support/Hybrid/Anti-CC archetypes, semantic or custom presets, saved filter profiles, "Add all
results", persistence of filters in SQLite.

## Tests

Rust: `ninja_filter.rs` and `semantic_filter.rs` (snapshot variants and standalone options equal the
repository/Builder answers), `collections.rs` (candidate codes). Frontend: `libraryFilters.test.tsx`
(facets, static-effect query shape, Provides, awaiting Rust, navigation persistence, Equipment, Accessories
union and hidden projection, Collections candidates only, Ninja facets in Collections, stage not copied
into the policy). Desktop: one real-IPC smoke in `tools/desktop-smoke.mjs`.
