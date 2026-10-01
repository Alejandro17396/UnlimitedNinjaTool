# 06 — Application Architecture v0.1

Status: **accepted v0.4 baseline; Milestones 1, 2A and catalogue persistence 2 implemented**.

Implementation status and current API boundaries: [09 — Milestone 1 status](09-milestone-1-status.md).

Catalogue assets and persistence status: [10 — Assets and persistence](10-assets-and-persistence.md). ADR-014 adds generic external media references; ADR-015 implements the existing SQLite/repository decision without changing game rules.

This document fixes the first production architecture for the Unlimited Ninja Build Tool. It is intentionally conservative: the domain model and calculation engine are isolated from the UI, persistence and Tauri shell so that each layer can evolve independently.

## 1. Architectural goals

1. Keep game rules independent from UI code.
2. Keep the calculation engine executable and testable without Tauri, React or SQLite.
3. Use the same evaluator for manual builders and future optimizers.
4. Make game content data-driven. Ninjas, sets, accessories and statuses must not require hard-coded branches by name.
5. Preserve traceability: every result can expose the contributing sources through the ledger.
6. Avoid premature combat simulation. Static evaluation is the first production target; scenario evaluation comes later.
7. Keep a clear path to high-volume combinatorial search without migrating the domain to another language.

## 2. Technology baseline

- **Desktop shell:** Tauri 2.
- **Frontend:** React + TypeScript.
- **Production core:** Rust.
- **Persistence:** SQLite, accessed from Rust.
- **Game-data exchange:** JSON validated by JSON Schema.
- **Rust serialization:** `serde` / `serde_json` unless implementation proves another choice necessary.
- **Rust tests:** standard Rust test framework; additional libraries only when a concrete need appears.
- **Frontend tests:** to be selected when the first meaningful UI exists.

The frontend must remain presentation-oriented. Game mechanics belong to Rust.

## 3. Top-level dependency direction

```text
React / TypeScript UI
        |
        | Tauri commands + DTOs
        v
Rust application layer
        |
        v
Rust domain + engine
        |
        +--------------------+
        |                    |
        v                    v
Persistence / SQLite     Future optimizers
```

Dependencies flow inward. Domain code does not depend on Tauri, React, SQLite or operating-system APIs.

Current Rust crate dependencies are `engine -> domain`, `application -> engine + domain`, and `persistence -> application + domain`. Repository traits live in application; persistence implements them. The persistence CLI is the temporary composition root, so application has no dependency on SQLite. The conceptual flow above is not a Cargo dependency graph.

## 4. Planned repository layout

```text
unlimited-ninja/
|
|-- Cargo.toml                 # Rust workspace
|-- package.json               # frontend / Tauri scripts when created
|
|-- crates/
|   |-- domain/
|   |-- engine/
|   |-- application/
|   |-- persistence/
|   `-- optimizer/             # add only when optimization work starts
|
|-- frontend/
|   `-- ... React + TypeScript
|
|-- src-tauri/
|   `-- ... Tauri adapter / native shell
|
|-- data/
|   |-- examples/
|   |-- reference/
|   `-- tests/
|
|-- schemas/
|-- docs/
`-- tools/
```

`optimizer/` should not be created merely for symmetry. Add it when the first automatic search feature is implemented.

## 5. Rust crate responsibilities

### 5.1 `domain`

Pure game concepts and identifiers.

Examples:

- `NinjaDefinition`
- `NinjaRole`
- `CombatType`
- `Nature`
- `StatId`
- `StatusDefinition`
- `Effect`
- `EffectAction`
- `Trigger`
- `TargetSelector`
- `Condition`
- `EquipmentSetDefinition`
- `AccessorySetDefinition`
- `NinjaBuild`
- `Formation`
- progression / awakening types

Rules:

- no SQLite;
- no Tauri;
- no UI concepts;
- no file-system access;
- no named-character special cases.

### 5.2 `engine`

Evaluation algorithms over domain objects.

Initial components:

- content/awakening resolution;
- equipment bonus resolution;
- accessory pair/full-set resolution;
- target resolution;
- condition evaluation for supported static conditions;
- effect resolution;
- cap metadata handling;
- contribution ledger generation;
- warning / unsupported-effect reporting.

Initial public capability:

```text
evaluate_static(...)
    -> EvaluationResult
```

Later:

```text
evaluate_scenario(...)
```

The engine does not know how a result is displayed.

### 5.3 `application`

Use cases and orchestration.

Examples:

- load catalogue;
- evaluate a temporary build;
- create/save/duplicate a loadout;
- evaluate a formation;
- import a validated game-data pack;
- load profile preferences.

This layer coordinates the domain/engine and repositories. It does not contain low-level SQL or React code.

### 5.4 `persistence`

SQLite implementation and repository adapters.

Conceptual split:

**Game data**
- ninjas;
- equipment;
- accessories;
- statuses;
- character groups;
- stat definitions;
- other reference content.

**User data**
- profiles;
- profile ninjas;
- saved equipment loadouts;
- saved accessory loadouts;
- ninja builds;
- formations;
- display preferences.

Updating game data must not delete user data.

M5E implements the first user data: Saved Equipment and Accessory Loadouts, in a separate SQLite file (`user-data.sqlite`) with its own migrations (`user_migrations`), connection (`UserDataState`) and repository contract (`SavedLoadoutRepository`). The split above is therefore physical, not only conceptual: catalogue import/repair/backup never open the user file and the user tables hold no foreign key to the catalogue. See ADR-027.

Milestone 2 stores validated original content JSON with indexed IDs/types/names, a registered ninja/piece entity table, asset metadata and explicit associations, plus the stat catalogue and pack metadata. Full catalogue replacement and schema migrations are transactional. Only catalogue-owned tables are replaced; no user persistence feature is implemented yet. See ADR-015 for the snapshot contract.

### 5.5 `optimizer` — future

Automatic search lives in Rust and calls the same domain/engine code as manual evaluation.

Likely future algorithms include exact enumeration, pruning, Pareto-front filtering, dynamic programming, branch-and-bound and only later approximate heuristics if required.

The optimizer must not duplicate calculation rules.

M8 delivered the first step as a constraint solver rather than an optimizer: `engine::equipment_generator` (ADR-031). It lives in the engine crate, not in a separate `optimizer` crate, because it only reuses engine primitives; M8.1 and M9 keep their exact generators in the engine crate; a future split requires a concrete shared boundary, not a milestone number.

## 6. Tauri boundary

`src-tauri` is an adapter, not the game engine.

Typical command flow:

```text
React event
 -> invoke("evaluate_build", DTO)
 -> Tauri command
 -> application service
 -> engine
 -> result DTO
 -> React renders result
```

Tauri commands should remain thin. A command may validate transport-level data and call an application service; it should not contain mechanics such as set-bonus rules.

## 7. Frontend boundary

React owns:

- navigation;
- catalogue presentation;
- filters and search;
- forms;
- drag/drop or slot selection;
- build editor state that has not yet been committed;
- rendering calculation results;
- choosing summary/detail/audit views.

React does **not** own:

- 2/4/6 set-bonus calculation;
- accessory pair/full-set rules;
- awakening replacement/cancellation;
- target resolution;
- stat stacking rules;
- cap logic;
- formation aura calculation;
- optimization.

The frontend may perform harmless presentation transformations, but no authoritative game-rule calculation.

## 8. DTOs vs domain objects

The Tauri boundary should use explicit transport DTOs rather than exposing every internal Rust struct directly by accident.

Reasons:

- domain refactors should not automatically break the UI protocol;
- transport validation can differ from internal invariants;
- versioning becomes possible;
- UI receives only what it needs.

Initially DTOs can closely mirror domain structures to avoid unnecessary mapping complexity.

## 9. JSON content flow

Early implementation:

```text
JSON fixtures
 -> JSON Schema validation
 -> serde deserialization
 -> domain objects
 -> engine
```

Production catalogue later:

```text
versioned data pack
 -> validate
 -> import
 -> SQLite
 -> repositories
 -> domain objects
```

JSON remains the canonical interchange/update format even after SQLite is introduced.

## 10. Static evaluator output

The engine should return more than final totals.

Conceptual result:

```text
EvaluationResult
- accumulated stat contributions
- ledger entries
- active effects
- inactive/conditional effects
- warnings
- unsupported effects
- cap-related metadata
```

The engine returns complete information. UI preferences determine what is visible by default.

## 11. Ledger presentation

The internal ledger is complete and auditable.

Presentation can expose three levels:

- **Summary:** selected/high-priority stats only.
- **Detailed:** all relevant accumulated stats.
- **Audit:** every contribution with source and operation.

Hiding a stat in the UI never removes it from calculation.

## 12. Unknown formulas

Known relationships such as:

```text
Force   -> Physical Attack / Physical Defense
Chakra  -> Strategy Attack / Strategy Defense
Agility -> Speed
Power   -> HP
```

are stored as known relationships while their mathematical formula remains unknown.

The core may calculate and report independent contributions without fabricating a final derived value.

Example:

```text
Agility +96,000
Speed flat +86,500
Speed +118 percentage points
```

is valid output even before the exact Agility-to-Speed formula is known.

## 13. Error philosophy

Prefer explicit unsupported/unknown results over silent guesses.

Examples:

- unsupported trigger -> warning + preserved source effect;
- unknown formula -> unresolved final value + known contributions;
- invalid content -> fail validation/import with a precise error;
- unknown stat alias -> do not silently create a new mechanic.

## 14. Testing strategy

### Domain / engine unit tests

Small deterministic mechanics such as:

- BASE/R2 mixed-piece threshold resolution;
- accessory pair activation;
- `Nature::None` targeting;
- cap metadata;
- target filters.

### Fixture tests

Real content examples:

- Natsu AW2 replaces AW1;
- Shodai AW3 cancels AW2 only;
- Nezuko nature targeting;
- Yin-Yang static vs ON_SKILL separation;
- Senju full-set contributions.

### Regression tests

Every confirmed game-behaviour bug should become a failing test before the fix whenever practical.

## 15. First implementation milestone

**Milestone 1 — Rust Core** is complete when:

1. Rust workspace builds.
2. Domain types deserialize the current five fixtures.
3. Content/awakening resolution exists in Rust.
4. Static evaluator reproduces the reference expectations.
5. Rust tests cover the existing fixtures and core edge cases.
6. A small CLI/debug entry point can evaluate a fixture and print a ledger.
7. No React, SQLite or Tauri UI is required for those tests.

After Milestone 1, add persistence/catalogue integration, then the minimal Tauri/React vertical slice.

## 16. Implemented vertical slice

Milestone 3 implements this path with `frontend/`, the `src-tauri` composition crate and application-owned presentation queries/DTOs. ADR-016 specifies first-run embedded fixtures, persistent per-app SQLite, read-only commands, typed errors and unresolved media placeholders. See `11-milestone-3-status.md` for the current workspace, launch commands and validation. No game-domain decision changed.

## 17. Player catalogue and local media

Milestone 4 adds application-owned player DTOs in `application::presentation`, alongside the retained technical inspector. Original source prose, catalogue attributes, pieces/bonuses and individual mechanical rows are separate read models. React handles navigation and table presentation only; it does not resolve awakening variants or evaluate a build.

The Tauri `catalogue-asset` protocol resolves registered AssetIds through the repository and restricts file reads to canonical paths within the bundled assets resource directory. It exposes no arbitrary filesystem API. The generic asset domain remains multimedia-capable; this renderer supports existing PNG/JPEG/GIF/WebP files and placeholders for missing or unsupported media. ADR-017 and `12-milestone-4-status.md` document the decisions and current validation. No evaluator or repository interface changes are required.

Milestone 4.1 adds the narrow `get_runtime_paths` diagnostic command (Technical only), exposing canonical database/resource paths. ADR-018 documents the one-time backed-up repair for the exact legacy reference catalogue; this is not a generic updater.

## 18. Set catalogue refinement

ADR-019 adds content 0.4 set variants while preserving 0.3 loading and stable piece/media identity. Rust projects complete stage DTOs; React switches the selected presentation. Bonus source_text is stored independently from effects and rendered literally in Overview/item popovers. Technical includes variant data. No builder, new IPC write command or SQLite migration.

## Milestone 5A catalogue contracts

Domain owns typed damage/status applications and declarative status compositions. Application validates references and confirmed stat-ID compatibility; the existing stat catalogue snapshot carries status definitions through persistence. React displays normalized prose plus expandable original evidence. No event execution was added. See ADR-020.

## M5B: manual builder boundary

React selections -> typed Tauri request -> application catalogue snapshot -> engine Equipment build -> rich application DTO -> React rendering. Domain owns the six-slot transient loadout, engine owns stage/threshold resolution and contributions, application owns labels/assets/evidence DTOs. `get_equipment_builder_options` and `evaluate_equipment_build` use the existing read-only repository boundary. No SQL writes or gameplay rules in React. See ADR-021.

## M5C: manual accessory builder boundary
React selections -> typed Tauri request -> application snapshot -> engine Accessory build -> DTO with pair and 8-piece statuses -> React rendering. Domain owns the eight-slot loadout and canonical pairs; engine owns stage progression, same-set rules, statuses and contributions; application owns labels, assets and evidence. `get_accessory_builder_options` and `evaluate_accessory_build` are read-only. React never counts pieces or decides activation. See ADR-023.

## M5C.1: contextual previews
Engine `piece_previews` (state, progress, effective stage, active and potential bonus per equipped piece) -> `application::preview` DTOs -> React `LibraryPreview`/`LoadoutPreview` inside the existing `DetailsPopover`/`PopoverProvider`. React opens, pins and renders; Rust decides. See ADR-024.

### M5E Saved Loadouts

React actions (Save current, Apply, Rename, Update from current, Duplicate, Delete, search) -> typed Tauri commands (`*_saved_{equipment,accessory}_loadout*`) -> `application::saved_loadouts` (generic over the loadout kind; validates against the catalogue snapshot) -> `SavedLoadoutRepository` (`persistence::SqliteUserData`, separate database). Apply returns the stored selections, which React copies into the builder draft and sends to the existing `evaluate_*_build`; there is no second calculation path and no persisted result. Domain owns `SavedLoadout`/`SavedLoadoutId`, engine owns the shared `check_*_selection`, application owns DTOs, summaries and error semantics, React only presents. The commands are the first writes of the application and only touch `user-data.sqlite`. See ADR-027.

## M6: Ninja Builder boundary

Three read-only commands, `get_ninja_options`, `get_resolved_ninja` and `evaluate_ninja_build`, over `application::ninja_build`. The draft (`NinjaSession`) lives in React for the session; Rust receives it as `ManualNinjaBuild` for every evaluation and keeps nothing. Composition is in `engine::ninja_build` (actor, provenance, issues); application builds the DTOs and reuses the Equipment/Accessory presentation (`build_dto`) and the Saved Loadout selection check (`SavedKind::describe`). React mounts `EquipmentEditor`/`AccessoryEditor` (split out of the standalone builders) inside `Equipment | Accessories` tabs, evaluates the whole build once, and derives no mechanic from a label: roles, combat types, awakening stages and weapon rules arrive typed. See [ADR-028](adr/ADR-028-ninja-builder.md) and the [M6 report](23-milestone-6-status.md).

## M7: Ninja selector filters boundary

Two read-only commands, `get_ninja_filter_options` and `filter_ninjas`, over `application::ninja_filter`. The matching is `engine::ninja_filter` (each Ninja on its own, per awakening, with `TargetScope` derived from the structured `TargetSelector` and the static rule shared with `apply_effect` through `static_blocker`). React (`NinjaFilters.tsx` inside `NinjaSelector.tsx`) builds a typed query, keeps the draft/applied state in the drawer and renders Rust's audit trail; it never computes a match, a sum or a target. Nothing is persisted. See [24](24-milestone-7-status.md) and [ADR-030](adr/ADR-030-ninja-static-filters.md).

## M6.1: Saved Ninja Builds boundary

Eight commands over `application::saved_ninja_builds` (`list/get/create/rename/update/duplicate/delete_saved_ninja_build`, `load_saved_ninja_build`), one write per explicit user action. The port is `user_data::SavedNinjaBuildRepository` (`_build`-suffixed methods so `SqliteUserData` and `InMemoryUserData` also implement `SavedLoadoutRepository`); persistence is user migration 002. Validation reuses `SavedKind::describe` for both loadouts, `available_awakening_stages` and `engine::ninja_build::check_weapon` (shared with `evaluate_ninja_build`). `load` returns the stored `ManualNinjaBuild`, which React copies over the session draft and evaluates with the existing `evaluate_ninja_build`. See [ADR-029](adr/ADR-029-saved-ninja-builds.md).

## M8: Equipment Combination Generator boundary
`criteria + candidate pool -> solver -> loadouts`. `engine::equipment_generator::EquipmentSolver` receives an explicit pool of `EquipmentSelection`s (validated with `check_equipment_selection`) plus the set definitions and never reads a repository; `engine::equipment_pool::catalogue_pool` is the producer the application uses (the whole catalogue) and an Owned Equipment inventory would be another. Contributions come from the builder's own primitives (`piece_stats`, `grant_effects`, `select_set_bonuses`), and every returned loadout is re-evaluated by `evaluate_equipment_build_for`, the oracle. Results have three levels: Structural Combinations (which sets and how many pieces each; the paging unit, in the listing order of the query: the best query vector each reaches, then a canonical structural key, from one ranking walk (`rank_structures`), with an inclusive full-loadout cursor and `order_complete`), their Stage Profiles (the bonuses really active at their effective stage plus the totals of the criteria; counted by one numeric scan that keeps no variant) and the Concrete Variants of one profile (their own paged listing); a composition filter is part of the query. `application::equipment_generator` builds the pool and the DTOs; Tauri exposes `get_equipment_generator_options` and `generate_equipment_loadouts` (read-only); React edits criteria, follows the cursor and copies a result to the Equipment Builder or Saved Loadouts. Nothing is persisted by the generator. See [ADR-031](adr/ADR-031-equipment-combination-generator.md).

M8.1 (ADR-032, closed 2026-10-01) replaced the placement-first walk of M8 by state aggregation inside `engine::equipment_generator`: a dynamic program over the six slots whose state is the multiset of `(set, stage)` cells plus the running sums of the criteria that piece stats feed (`SetMemo` resolves a stage histogram to its bonuses through `select_set_bonuses`; with wanted compositions a state is extended only by the classes of the sets the composition still admits), `rank_structures` and `build_combination` read Structural Combinations, Stage Profiles and exact variant counts off the final states, `variants_window` indexes ONE profile's state graph backwards and unranks the window, and the dominant variant is an exact witness search on the same graph. Work caps are in states and transitions (`order_complete = false` still means combinations may be missing); `SearchStats` reports `states_processed`, `transitions_considered`, `states_pruned`. M8's solver is kept only as the test oracle (`engine::equipment_generator_reference`, Cargo feature `reference`, enabled by the engine crate's own tests). Each request stays stateless and repeats the ranking aggregation (no cache). See the M8.1 report.

## M9: Accessory Generator boundary (accepted and closed 2026-10-01)

`criteria + candidate pool -> solver -> loadouts`, as for Equipment. `engine::accessory_generator::AccessorySolver` receives an explicit pool of `AccessorySelection`s (validated with `check_accessory_selection`); `engine::accessory_pool::catalogue_pool` is one producer. The solver aggregates four pair units (not eight slots), never reads a catalogue and is confirmed by `evaluate_accessory_build_for`. `application::accessory_generator` presents pages (`get_accessory_generator_options`, `generate_accessory_loadouts`, `list_accessory_profile_variants`, all read-only) and reuses the Accessory Builder's presentation of a loadout. The exhaustive `accessory_generator_reference` exists only behind the `reference` Cargo feature, enabled by the engine crate's own tests.

M9's accepted frontend contract pages structures ten at a time and renders one selected profile and one selected physical variant. Rust owns identity, ordering, counts, caps/completeness and all canonical query totals; `total_combinations` exposes the existing ranking length (exact only with `order_complete`). Application retains already-built contextual previews on confirmed singleton representatives, so their default visible variant needs no variants IPC. Collapsed-card criteria use the existing first profile representative outcomes, not a new evaluation; expanded headers omit the redundant summary/grid. Frontend session state caches only visited structure pages and six-item variant windows, with independent selections/expansion per Combination/profile; it does not enumerate variants or recalculate totals. Navigation replaces content without deliberate scroll/focus transfers; Search settings preserves independent accessible source/relevance controls. Open/Save reuse existing Builder and user-data services for the visible loadout. No persistence/schema change. Accepted UX details and validation: [M9 report](27-milestone-9-status.md), [ADR-033](adr/ADR-033-accessory-combination-generator.md).
