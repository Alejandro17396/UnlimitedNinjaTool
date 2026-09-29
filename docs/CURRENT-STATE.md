# Current state — start here

Last reviewed: **2026-09-30**, against the source, tests and Git history. This is the permanent entry point for continuing development without chat history. Follow linked reports/ADRs for detail; historical milestone reports are not necessarily current status.

## Handoff summary — read this first (2026-09-29)

| Topic | State |
| --- | --- |
| Git | Branch `feat/milestone-1-rust-core`. **Pack 0.6.0 is accepted and closed (2026-09-29) by `feat(catalogue): close pack 0.6.0 with Jigen, Normal Attack and real assets` (`9a4fb93`). M5D (Semantic Filters) was then accepted and closed (2026-09-30) by `feat(builder): close M5D semantic filters for Equipment and Accessories`; the working tree is clean after it.** Resolve its hash with `git log -3 --oneline`. The pack commit follows the M5C.1 closure commit `feat(builder): close M5C.1 contextual builder previews`, which follows the M5C closure commit `feat(builder): close M5C manual Accessory Builder` (resolve its hash with `git log -6 --oneline`). Anchors: `0014717` (M4.1 + M5A closure), `e8fe207` (M5B closure), `caba37d` (Izanami accessories + `ChanceScope` + pack 0.5.0), followed by the documentation handoff commit (`git log -7 --oneline`). |
| Closed milestones | M1, M2A + M2, M3, M4, M4.1, catalogue refinement, M5A, **M5B (Equipment Builder)**, **M5C (Accessory Builder)**, **M5C.1 (Contextual Builder Previews)** and **M5D (Semantic Filters for Equipment and Accessories)**. |
| Accepted, not a milestone | **Izanami Accessories BASE/R1** in the catalogue, typed **`ChanceScope`** (`PER_ACTIVATION` / `PER_TARGET`) and reference **pack 0.5.0**. |
| Reference pack | **0.6.0** (accepted and closed): eleven definitions (four ninjas: Natsu, Nezuko, Shodai, **Otsutsuki Jigen**; three Equipment sets: Yin-Yang, Izanami, Iron Will; four Accessory sets: Senju, Radiance, Guren, Izanami) and **68 registered assets** (was 11). Databases matching the archived 0.1.0-0.5.0 packs upgrade with a backup; anything else is preserved. 0.5.0 is frozen as `src-tauri/fixtures/reference-0.5.0.json`. |
| Accepted, not a milestone | **Pack 0.6.0**, accepted after the user's visual review and closed 2026-09-29: Otsutsuki Jigen, the structured **Normal Attack** concept, Nezuko/Shodai Stats Card data, Control/Reflect resistance normalization (new `stat:reflect_resistance` and `stat:attack_reduction_resistance`), DoT `basis`/`timing`, 57 approved images, the Senju WebP correction and the permanent asset integrity test. See [pack 0.6.0 report](20-pack-0-6-0-status.md) and [ADR-025](adr/ADR-025-normal-attack-resistance-stats-dot-contract-and-pack-0-6-0.md). |
| Latest milestone closure | **M5D — Semantic Filters for Equipment and Accessories**, accepted by the user and closed 2026-09-30: Advanced Filters drawer (draft/applied), applied-filters summary, match explanation and read-only Rust queries over existing sets (`filter_equipment_sets`, `filter_accessory_sets`). Equipment: one query (threshold 2/4/6, bonus only or cumulative, stage, criteria, Match ALL/ANY). Accessories: independent filter groups, at most one per scope; a pair projects only its two slots by default (optionally the entire set), a full set always eight; groups are united and deduplicated in Rust with every match reason kept; ALL/ANY only inside a group. Semantic filtering only: no optimizer, no mixing of sets, no ranking, no persistence, no query language. Pack stays 0.6.0. See the [M5D report](21-milestone-5d-status.md) and [ADR-026](adr/ADR-026-semantic-filters.md). Previous closure: M5C.1, [report](19-milestone-5c1-status.md) and [ADR-024](adr/ADR-024-contextual-builder-previews.md). |
| Possible future refinement (not started) | Equipment Current Loadout: an optional **Set preview / Build preview** switch (inspected piece's set versus all active bonuses of the build). Deferred by the user until after more use; no toggle exists. See ADR-024. |
| Next step | None started and none decided. Ideas recorded in earlier reports, each only when the user authorizes it: persistence of manual combinations, Ninja Builder, later combination/optimization of builds, richer semantic queries (several groups of one Accessory scope, boolean logic) only if a real need appears. |
| Does not exist yet | Combination of Equipment and Accessories, Ninja/Formation builders, profiles, saved builds, ScenarioEvaluator, optimizer. |
| Pending and outside every closure so far | Images for content that does not exist yet (the catalogue still has no other definitions; Hashirama & Madara is only a reserved reference). Semantic filters over conditional/triggered effects, statuses, targets or piece stats: not part of M5D. |

### Notes for the next session

- The user reviews visually before acceptance and asks for commits explicitly. Implementation, acceptance and the closure commit are separate steps. Never commit before acceptance; never start the next milestone unprompted.
- `docs/CURRENT-STATE.md` (this file) is the handoff entry point. Detail lives in [ADR-022](adr/ADR-022-typed-chance-scope-and-izanami-accessories.md) and [Izanami report](17-izanami-accessories-status.md) (latest), [M5C](18-milestone-5c-status.md) with [ADR-023](adr/ADR-023-manual-accessory-builder.md) (latest closure) and [M5B](16-milestone-5b-status.md) with [ADR-021](adr/ADR-021-manual-equipment-builder.md) (the builder pattern M5C followed).
- The user launches the app themself. Opening the optimized release with the real Windows profile upgrades their SQLite catalogue (with a `catalogue-before-m4-1-*.sqlite` backup). Test through the debug executable and its isolated data directory (`npm run test:desktop`) unless the user asks otherwise. Rebuild the debug executable first (`npm run tauri -- build --debug --no-bundle`); if that build fails once without a clear cause, retry it.
- Windows/PowerShell 5.1 pitfalls seen in practice: `Set-Content -Encoding utf8` writes a BOM (write commit messages and data files with .NET `UTF8Encoding($false)` and pass `git commit -F file`); a helper function named `R` collides with the `r` alias; `node` is not on the Git Bash PATH; use `cargo test --workspace --no-fail-fast` to see every failure. Git reports LF/CRLF normalization warnings because of `core.autocrlf`; they are expected.
- Do not commit incidental changes to `data/tests/reference-test-report.json`. Run the Python cases through `run_one` (see Validation) rather than the script's `main()`.

### M5C — Manual Accessory Builder (accepted and closed 2026-09-29)

Follows the M5B pattern (temporary session loadout, read-only Tauri commands `get_accessory_builder_options`/`evaluate_accessory_build`, Rust-owned rules, ledger provenance, no persistence). Eight slots grouped as four pairs: Force = Headband + Necklace, Chakra = Pendant + Amulet, Agility = Bangle + Bracelet, Power = Gloves + Ring, plus the 8-piece bonus. Confirmed rules (2026-09-29): stages resolve like Equipment (bounded by the lowest-stage required piece), a pair needs both pieces from one set and the 8-piece all eight from one set, `UNSPECIFIED` is matched exactly and never treated as BASE, no other mixed-stage rule is invented. Only Accessory contributions are evaluated: no Equipment + Accessory, Ninja or Formation combination. Results reuse the five tabs; the DTO reports Force/Chakra/Agility/Power/8-piece status. Pack stays 0.5.0. New images and advanced semantic filters remain out of scope.

## Izanami accessories, typed chance scope and pack 0.5.0 — accepted and closed

Accepted by the user on 2026-09-29 after visual review (values, bonuses, R1 variant, editorial notes and chance-scope presentation); committed as `caba37d feat(catalogue): add Izanami accessories, typed ChanceScope and pack 0.5.0`. Not a milestone; M5C (Manual Accessory Builder) was implemented and closed afterwards. `accessory_set:izanami` (BASE + R1, R1 piece stats 69500/695000 corrected against the stale Discord capture and recorded as editorial provenance) joins the reference pack, now **0.5.0** with ten definitions. `Effect.chance_scope` is a typed optional `ChanceScope` (`PER_ACTIVATION` / `PER_TARGET`); Bond and Strong use `PER_TARGET`, the confirmed Guren effects keep `PER_ACTIVATION`, unconfirmed legacy chances stay unscoped, and the Chance cell shows `40% · per target` / `40% · per activation`. Databases that exactly match the archived 0.4.0 pack upgrade with a backup; custom ones are preserved. Nothing executes dice or ScenarioEvaluator. See [status](17-izanami-accessories-status.md) and [ADR-022](adr/ADR-022-typed-chance-scope-and-izanami-accessories.md).

## Milestone 5B — accepted and closed

Manual Equipment Builder v1 is accepted and formally closed (2026-09-29) after the user's final visual review of the revised UX. Baseline `0014717`; the closure commit is `e8fe207 feat(builder): close M5B manual Equipment Builder`. See [M5B report](16-milestone-5b-status.md) and [ADR-021](adr/ADR-021-manual-equipment-builder.md). A catalogue-first, collapsible Equipment Library (search, Add/Replace, stage chooser) feeds six temporary slots (3x2 grid) that read existing Equipment snapshots; results are shown in tabs; Rust resolves mixed-stage 2/4/6 bonuses, static contributions and granted conditional effects. React only maintains selections and renders results. No builds are persisted and no other builder has started.

## Milestone 5A — accepted and closed

Catalogue Seed Expansion is accepted and formally closed (2026-09-28). The user reviewed the implementation visually; final native acceptance and the coherent M4.1/M5A closure are recorded in the reports below. See [M5A report](15-milestone-5a-status.md) and [ADR-020](adr/ADR-020-catalogue-mechanics-and-source-evidence.md). Nine definitions: three ninjas, three equipment sets and three accessory sets. Izanami BASE/R1/R2, Iron Will BASE/R2, Radiance BASE and Guren BASE are added. Iron Will R1 is absent. Source/display/effects/editorial evidence remain separate; typed damage and a declarative status registry preserve validated mechanics without executing scenarios.

## Phase and Git anchors

**Milestones 4.1, 5A, 5B, 5C, 5C.1 and 5D are formally closed.** On 2026-09-28 the release was opened, closed and reopened through Windows Explorer. Its Technical view confirmed the physical user SQLite path and sibling release assets, and catalogue/media checks passed. Catalogue refinement is accepted. M5B was accepted and closed on 2026-09-29. M5C (Manual Accessory Builder) was accepted and closed on 2026-09-29, M5C.1 the same day and M5D (Semantic Filters) on 2026-09-30. No further phase is started or authorized: await the user's go-ahead and objective. See [refinement status](14-catalogue-refinement-status.md) and [M4.1 acceptance](13-milestone-4-1-status.md).

| Phase | Status |
| --- | --- |
| Milestone 1 | Rust Core, JSON/Serde validation, awakening resolution and Static Evaluator complete. |
| Milestone 2A + 2 | Generic assets, repository interfaces, transactional SQLite/migration and JSON/SQLite ledger parity complete. |
| Milestone 3 | Tauri/React vertical slice complete; committed together with Milestone 4. |
| Milestone 4 | Player catalogue, original prose, explicit media and Structured Effects delivered. Subsequent user-launch defect is tracked in 4.1. |
| Milestone 4.1 | Repair/backup, runtime diagnostics, presentation fixes and regression tests implemented; Explorer-context acceptance passed; formally closed. |
| Milestone 5A | Catalogue expansion, independent display/source/editorial data and confirmed mechanics registry accepted and closed; see M5A report. |
| Milestone 5B | Manual Equipment Builder (catalogue-first, collapsible sections, tabbed results) accepted and formally closed 2026-09-29. |
| Izanami accessories + `ChanceScope` + pack 0.5.0 | Not a milestone. Accepted and committed (`caba37d`), 2026-09-29. |
| Milestone 5C | Manual Accessory Builder accepted and formally closed 2026-09-29 (`feat(builder): close M5C manual Accessory Builder`). |
| Milestone 5C.1 | Contextual Builder Previews (Library and Current Loadout, both builders) accepted and formally closed 2026-09-29 (`feat(builder): close M5C.1 contextual builder previews`). |
| Milestone 5D | Semantic Filters for Equipment and Accessories accepted and formally closed 2026-09-30 (`feat(builder): close M5D semantic filters for Equipment and Accessories`). |
| Pack 0.6.0 | Not a milestone. Jigen, Normal Attack, resistance normalization, DoT contract, 68 assets, Senju WebP correction and the asset integrity test accepted and closed 2026-09-29 (`feat(catalogue): close pack 0.6.0 with Jigen, Normal Attack and real assets`). |
| Catalogue refinement | Equipment/Accessories original bonuses, BASE/R2 variants, readable targets and item popovers implemented; accepted and closed. |

- Historical M3/M4 closure baseline: **`81a2c9bbef80e53215b10b042b2e240b10fa7695`** (M3/M4). This historical baseline has the launch-context defect below; “closed” does not mean bug-free.
- Historical M4.1 implementation checkpoint: **`07f05e16a8e11e9a4e1e54633b84519e19b677b9`** (existing M4.1 work preserved, not a milestone closure).
- M2 baseline: `4bd3d4cb2c861b4b84edc7dd6bd0d2ff99db9e5e`.
- Branch at handoff: `feat/milestone-1-rust-core`. Use `git log -3 --oneline` and `git status` for the latest documentation commit/current checkout. No stash or old chat is needed to recover the implementation. The coherent closure commit is titled `feat(catalogue): close M4.1 and M5A with expanded seeds and native acceptance`; resolve its hash with Git. M5B is closed by `e8fe207` and Izanami accessories by `caba37d`; a documentation handoff commit follows. M5C is closed by `feat(builder): close M5C manual Accessory Builder`; await the user's go-ahead for the next phase.

## Working capabilities and architecture

`React/TypeScript → Tauri commands/DTOs → Rust application → persistence/domain/engine`

| Component | Current responsibility/state |
| --- | --- |
| `crates/domain` | Typed definitions, IDs, actions, awakenings, targets, typed `ChanceScope`, separate equipment/accessory models, generic assets, original prose/catalogue metadata and typed set variants with stage-specific piece stats. No I/O. |
| `crates/engine` | Static contributions, awakening group resolution, targeting, loadout validation, bonuses, immunities and provenance ledger. Exact recorded per-stage piece stats; `semantic_filter` (M5D) evaluates existing sets per stage over the same `grant_effects`/`summarize` path; no storage/UI or named-ninja mechanics. |
| `crates/application` | JSON Schema + Serde loading, use cases and repository interfaces. `desktop.rs`: list/detail/demo DTOs and embedded pack. `presentation.rs`: player read models. `semantic_filter.rs`: M5D read-only queries and DTOs. CLI evaluates JSON cases. |
| `crates/persistence` | SQLite adapter, migration `001_catalogue.sql`, transactional snapshot import/read and consistent backup; import/list/evaluate CLI. No media bytes. |
| `src-tauri` | `unlimited-ninja-desktop` crate: bootstrap, paths, bounded legacy repair, blocking Rust work, catalogue/evaluation commands, `get_runtime_paths` and six read-only builder commands: `get_equipment_builder_options`/`evaluate_equipment_build`, `get_accessory_builder_options`/`evaluate_accessory_build` and the two M5D semantic queries `filter_equipment_sets`/`filter_accessory_sets`. `media.rs` resolves registered asset IDs. |
| `frontend` | React/TypeScript/Vite, English resources, DTO rendering, `DataTable`, `PlayerDetail`, `ItemDetailsPopover`, `EquipmentBuilder` and `AccessoryBuilder` with reusable `CatalogueLibrary`/`CollapsibleSection`/`LoadoutSlotCard`/`Tabs`/`useEvaluation`, `SemanticFilters` (M5D drawer, summary and match explanation), variant selection, `Media`, Technical diagnostics. No SQL or gameplay calculations. |
| `data`, `schemas`, `assets` | Natsu, Nezuko, Shodai, Otsutsuki Jigen, Yin-Yang, Senju, Izanami (Equipment), Iron Will, Radiance, Guren and Izanami (Accessories) fixtures; pack 0.6.0, content reader 0.3/0.4 (set fixtures 0.4), 68 explicit registrations in `data/assets.json`. App version 0.1.0 is separate. Unused legacy assets are retained. |
| `tools/desktop-smoke.mjs` | Real Windows executable/WebView2/SQLite tests; isolated data, unrelated working directory, media checks after reopen. Outputs stay under ignored `target/`. |

Implemented/tested behavior:

- Read-only ninja/equipment/accessory catalogue navigation, name search and detail from SQLite; typed missing-entity/database/invalid-data errors.
- Overview with original Talent/Skill/awakening text; configurable, sortable, paginated Structured Effects (10/25/50 rows, only current page mounted); separate, initially collapsed Technical inspector.
- Natsu attributes/growth, SSR/Other metadata, portrait, expandable Stats Card and GIF on demand. Nezuko, Shodai and Jigen have their Stats Card attributes, rating, source, recorded prose and real images (pack 0.6.0). Jigen shows a separate **Normal Attack** section (Sealed Cauldron) between Talent and Skill.
- Eight Senju images grouped by attribute, piece stats and pair/full-set bonuses. Yin-Yang has eight pieces and explicit BASE/R2 snapshots, original 2/4/6-piece bonus text and (since pack 0.6.0) real piece images. Senju pair/full-set text is also recorded.
- Variant selection changes stats, original prose and structured rows together; R1 is absent until recorded. Item popovers open by hover/focus/click. Equipment piece popovers show name, stage, stats and complete original 2/4/6-piece bonus text; a single Set Details control beside the variant selector shows full set bonuses. Accessories retain pair/full-set context. A shared controller allows only one visible card, with pinned cards taking priority over hover; pinning another replaces it. Targets render Self, All allies except self, All enemies and 3 random enemies while preserving filters.
- M5D Semantic Filters: `6-piece · Cumulative · Attack >= 50%`-style queries over individual Equipment/Accessory sets, per registered stage, with an explainable result (calculated total, contributing bonuses); the Equipment Library shows a matching set's pieces and Accessories show the candidate pieces of each filter group, with `MATCH` tags that open the explanation. See the [M5D report](21-milestone-5d-status.md).
- Rust Natsu AW2 evaluation demo and ledger; persistent import/reopen and exact JSON/SQLite evaluation parity. Catalogue rows remain individual mechanics, not aggregated build totals.

Native acceptance now complements automated coverage: the Explorer-launched release resolves the user database and resources correctly across close/reopen.

## Decisions to preserve

- Rust owns game rules; React only presents/navigates. Definitions stay separate from future user configurations, equipment from accessories, profile nature from ninja definitions. See ADR-001/002/003 and ADR-010/011.
- The Static Evaluator emits contributions, not final HUD stats. Preserve unknown formulas, cap metadata and ordered multipliers. Power is distinct from HP; ninja `catalog_source` is editorial metadata, unrelated to mechanical ledger Source.
- Original descriptions are stored independently per Talent/Skill/Awakening with language/provenance. Equipment and accessory bonuses have independent optional `source_text` and `display_text` for each stage, with typed editorial notes for provenance and corrections. Never synthesize prose from effects or interpret prose as executable rules.
- Relationships use explicit `AssetId`/`EntityAssetRef` roles, never filename inference. SQLite stores metadata/references only. **Asset root: `Tauri resource_dir()/assets`**, the EXE's sibling `assets` directory on Windows, independent of working directory. Copy those resources with the EXE.
- Database: `%LOCALAPPDATA%/com.unlimitedninja.catalogue/catalogue.sqlite`, subject to Windows package redirection. Technical shows canonical physical paths; environment variables alone cannot prove which database a process opened.
- `Effect.chance_scope` is typed (`PER_ACTIVATION` one roll per activation, `PER_TARGET` one independent roll per eligible target). It exists only with `chance`, is never defaulted and never inferred from `selection: ALL`; unconfirmed legacy chances stay unscoped. Do not generalize `PER_TARGET` beyond the sets where it was confirmed (Izanami Bond/Strong). Eligibility of dead, removed or inactive allies is unresolved and belongs to a future ScenarioEvaluator.
- Source evidence that is known to be wrong is never silently corrected: literal `source_text` stays, the mechanical value is stored, and the correction is documented as editorial provenance (Izanami R1 piece stats 69500/695000 versus the stale 68000/680000 in the Discord capture).
- Startup seeds absent databases. ADR-018/019/022/025 permit backed-up upgrades only of matching archived reference packs 0.1.0, 0.2.0, 0.3.0, 0.4.0 or 0.5.0 to the current 0.6.0 (definitions, stats and assets checked). Custom/modified/newer packs are preserved. Backups are `catalogue-before-m4-1-*.sqlite` beside the actual database. This is not a general/online updater.

## Resolved launch-context issue and next work

The prior Codex-launched CLI import updated a package-redirected database while the Explorer-launched app used the legacy user catalogue. This incident is closed by the 2026-09-28 Explorer acceptance, not by a helper launch or a fresh test database. Technical showed `C:\Users\Alex\AppData\Local\com.unlimitedninja.catalogue\catalogue.sqlite` and `C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool\target\release\assets` (canonical Windows paths with the extended-length prefix).

All nine entries, supplied equipment variants, normalized/original bonus evidence, editorial corrections, popovers, Structured Effects and Technical were reviewed. Natsu media and recorded ninja prose, eight Senju images and equipment placeholders remained available after reopening. See the M4.1/M5A reports for the exact acceptance scope and checks.

A source-only bonus rendering artifact (a stray `0` for an empty notes array) was found during acceptance and corrected with a frontend regression. No domain/data changes were needed for that correction. The release was rebuilt for final verification.

M5B added the independent manual Equipment Builder and is closed. M5C added the independent manual Accessory Builder and is closed. No other builder or milestone has started.

## Assets workflow (pack 0.6.0)

68 assets are registered (3 Natsu, 8 Senju, 24 Equipment, 24 Accessories and 9 for Nezuko/Shodai/Jigen). To add an image: (1) copy the file under `assets/images/{ninjas,accessories,equipment}` with a normalized name (lowercase ASCII, words joined by `-`, the **real** extension; the schema allows only `[A-Za-z0-9_.-]` segments); (2) add an `AssetDefinition` (`id`, `relative_path`, real `media_type`) and an `EntityAssetRef` (`entity_id`, role, `asset_id`) to `data/assets.json`; the entity must exist in the catalogue, and the image belongs to the stable piece id (never a set or a stage; role `ITEM_IMAGE` for pieces, `PORTRAIT`/`STATS_CARD`/`SKILL_PREVIEW` for ninjas); (3) add one explicit `bundle.resources` entry in `src-tauri/tauri.conf.json` (no glob or folder: `tauri-build` would not re-run for new files and would package unregistered legacy images); (4) because the assets are part of the embedded pack, bump the pack version, freeze the previous one as an archived fixture and extend the bounded repair (the ADR-022/025 pattern); (5) update the SHA-256 table in `src-tauri/src/integrity.rs` and the counts it asserts. `cargo test` then checks existence, real signature versus `media_type`, the resource list, unique `entity_id + role` pairs and the pinned bytes. AssetId conventions: `asset:equipment:<set>:<piece>`, `asset:accessory:<set>:<slot>` (Senju keeps its historical `asset:senju:<slot>`), and `asset:<short-ninja-name>:<role>` for ninjas. The renderer supports PNG, JPEG, GIF and WebP. About 420 legacy images with spaces in their names still sit unregistered under `assets/images`; they are not part of the pack and were not used. Never edit `target/` (stale copies of the pre-0.6.0 `senju-*.jpg` may remain there after a rebuild; delete them or run `cargo clean -p unlimited-ninja-desktop` if in doubt).

## Limits and deliberately deferred work

- `PATCH_SKILL` is preserved, not executed. Scenario triggers, random/ranked choices, nontrivial chance/conditions and unknown mechanics remain unresolved. Unknown final-stat formulas are not invented; see the core report for exact boundaries.
- Piece fixtures contain only recorded snapshots: Yin-Yang BASE/R2, Izanami Equipment BASE/R1/R2, Iron Will BASE/R2, Izanami Accessories BASE/R1 (no R2), Radiance/Guren BASE and Senju at an unknown stage. Yin-Yang R1, Iron Will R1 and additional accessory stages are absent. Unknown stage is not BASE; absent stats are not extrapolated. Unrecorded Nezuko/Shodai attributes and media retain fallbacks.
- Library filters. Simple filters (unchanged): Equipment = Search + Set + Piece kind; Accessories = Search + Set + Slot (the pair family takes part in the Accessory search text but is not a selector). M5D adds Advanced (semantic) Filters to both Libraries: they select existing sets by static numeric bonus contributions (scope, stage, aggregation, criteria) and compose with the simple filters. Not covered: conditional/triggered effects, statuses, targets, piece stats, persistence of filters, ranking or any combination of sets.
- Only English resources/Rust presentation labels exist. Current media renderer supports PNG/JPEG/GIF/WebP; an EXE copied without resources cannot display bundled assets.
- WebView2 test startup has timed out under host load; readiness/navigation waits are bounded. Automated tests are separate from the completed Explorer-context acceptance.
- No Equipment + Accessory combination, Ninja/Formation builders, profiles, saved builds, drag and drop, optimizers, ScenarioEvaluator, combat simulator, administrative editor, online datapacks, thumbnail generation, media cache/manager or mass import/conversion. Installer/signing distribution is not delivered.

## Validation and commands

M5D closure checks, 2026-09-30 (accepted and closed): 201 Rust tests (`--no-fail-fast`; 161 before M5D plus 40 in `crates/application/tests/semantic_filter.rs`), 99 frontend tests (67 plus 19 in `SemanticFilters.test.tsx` and 13 in `AccessoryFilters.test.tsx`), five Python reference cases (run through run_one), seven real desktop tests (isolated data dirs; the new one drives Advanced Filters for Equipment and for Accessories (several filter groups, matching pair vs entire set, full set) through real WebView2/IPC/SQLite with unchanged SQLite bytes), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier and TypeScript/Vite build, Tauri debug build (`target/debug/unlimited-ninja-desktop.exe`). No optimized release was built or launched for M5D and the user's real profile was not opened. See the [M5D report](21-milestone-5d-status.md).

Pack 0.6.0 closure checks (accepted and closed), 2026-09-29: 161 Rust tests (`--no-fail-fast`), 67 frontend tests, five Python reference cases (run through run_one; the report was regenerated only for the Natsu and Nezuko cases), six real desktop tests (isolated data dirs), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier and TypeScript/Vite build, Tauri debug and optimized release builds. A COPY of the user's 0.5.0 database upgraded to 0.6.0 with a backup and the real file (SHA-256 `0F4C285A...`) and profile listing were identical before and after; the release ran in an isolated profile and rendered every review screen. See the [pack 0.6.0 report](20-pack-0-6-0-status.md).

M5C.1 closure checks, 2026-09-29: 128 Rust tests (`--no-fail-fast`), 67 frontend tests, five Python reference cases (run through run_one), six real desktop tests (the new one covers hover, pin and the Library/Loadout previews of both builders through WebView2/IPC/SQLite), `cargo fmt --check`, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build, Tauri debug and optimized release builds. The release was launched from an unrelated working directory in an isolated profile (redirected `USERPROFILE`/`LOCALAPPDATA`/`APPDATA`; the real user database was never opened) and exercised through real WebView2/IPC: both builders' previews, mixed-stage states, Senju's eight images; the real database (SHA-256 `0F4C285A...`) and profile listing were identical before and after. User visual acceptance recorded 2026-09-29. See the [M5C.1 report](19-milestone-5c1-status.md).

M5C closure checks, 2026-09-29: 115 Rust tests (`--no-fail-fast`), 51 frontend tests, five Python reference cases (run through run_one), five real desktop tests (the new one covers the Accessory Builder through real WebView2/IPC/SQLite with unchanged SQLite bytes), `cargo fmt --check`, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build, Tauri debug and optimized release builds. The release executable was launched from an unrelated working directory in an isolated profile (redirected `USERPROFILE`/`LOCALAPPDATA`/`APPDATA`, so the real user database was never opened) and exercised through real WebView2/IPC: Accessory Builder (mixed stages, different-set pair, 8-piece, Senju's eight images from the sibling assets directory) and Equipment Builder; the isolated database was unchanged by builder use and the real database/profile directory were byte- and listing-identical before and after. User visual acceptance recorded 2026-09-29. Senju has eight distinct registered images; the smoke check observed nine loaded `<img>` elements only because one Senju image was shown at the same time in Current Loadout and in the Library card. The pack still has 11 assets (8 Senju + 3 Natsu) and M5C did not modify assets. See the [M5C report](18-milestone-5c-status.md).

Izanami accessories closure checks, 2026-09-29: 101 Rust tests (workspace, `--no-fail-fast`), 40 frontend tests, five Python reference cases, four real desktop tests (now covering the new set), `cargo fmt --check`, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build, Tauri debug and release builds. The 0.4.0 to 0.5.0 upgrade was dry-run on a copy of the real user database (9 to 10 definitions, backup created); the original was not touched and the release executable was deliberately not launched against it. User visual acceptance recorded 2026-09-29.

M5B closure checks, 2026-09-29: 86 Rust tests, 38 frontend tests, five Python reference cases (run through run_one; the tracked report was not regenerated) and four real desktop tests pass. cargo fmt, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build pass. Tauri debug and optimized release builds pass. The release executable was launched from an unrelated working directory and exercised through real WebView2/IPC against the user database: media from the sibling assets directory, Equipment Library, mixed progression (2-piece R2 / 4-piece R1 / 6-piece BASE), Static Summary breakdown, conditional effects, Replace, collapse/expand and Clear All; the user SQLite file was byte-identical afterwards. User visual acceptance recorded 2026-09-29. See the M5B report.

M5A: 75 Rust tests, 25 frontend tests and five Python reference cases pass. Rust formatting, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build pass. Tauri debug build passes. Tauri release build and three real desktop tests pass, including all new sets and original evidence. See the M5A report.

**Catalogue refinement checked 2026-09-28:** 67 Rust tests, 22 frontend tests, five Python reference cases, Rust formatting, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build. Tauri debug/release builds and three real desktop tests passed, including BASE/R2 switching and item popovers. Screenshots were inspected. See the refinement report for detail. All eleven registered media files remain available. The previous documentation-only handoff checks are historical.

**Historical checks, 2026-09-24:** three real desktop tests passed in the final run (112 seconds), debug/release Tauri builds passed, dev-mode portrait rendering was inspected. Those runs predate the catalogue refinement checks above. The Explorer-context acceptance was subsequently completed on 2026-09-28.

PowerShell, from repository root. Requirements: MSVC C++ tools/Windows SDK, WebView2, pinned Rust 1.98.1 + rustfmt/Clippy, Node/npm (Node 24 was used). Check the setup report before installing anything; use the lockfiles.

```powershell
npm ci
npm run tauri -- dev
# npm run dev alone has no Rust/SQLite backend

cargo test --workspace
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
python tools/reference_static_evaluator.py   # rewrites data/tests/reference-test-report.json; prefer run_one, see below
cargo run -p application -- data/tests/static/senju_full_set.json

npm test
npm run format:check
npm run build

cargo check -p unlimited-ninja-desktop
npm run tauri -- build --debug --no-bundle
npm run test:desktop
npm run tauri -- build --no-bundle
.\target\release\unlimited-ninja-desktop.exe

# Disposable development catalogue
cargo run -p persistence -- import target/catalogue.sqlite data/catalogue.json
cargo run -p persistence -- list target/catalogue.sqlite
cargo run -p persistence -- evaluate target/catalogue.sqlite accessory_set:senju data/tests/static/senju_full_set.json
```

To run the Python reference cases without rewriting the tracked report: `python -c "import sys; sys.path.insert(0,'tools'); import reference_static_evaluator as m; ps=sorted(p for p in (m.ROOT/'data/tests').rglob('*.json') if p.name!='reference-test-report.json'); print(sum(bool(m.run_one(p)[2]) for p in ps), 'failures in', len(ps))"`.

Import replaces the full catalogue transactionally; back up real data first. `UNLIMITED_NINJA_TEST_DATA_DIR` is debug-only. Python rewrites `data/tests/reference-test-report.json` and can reorder ledger entries; do not commit incidental generated differences. SQLite files/sidecars, backups, captures, WebView profiles, `target/`, `node_modules/`, `dist/`, generated Tauri schemas and coverage are ignored, not portable project state.

## Reading order and maintenance

1. [M5D report](21-milestone-5d-status.md), [ADR-026](adr/ADR-026-semantic-filters.md), then [Pack 0.6.0 report](20-pack-0-6-0-status.md), [ADR-025](adr/ADR-025-normal-attack-resistance-stats-dot-contract-and-pack-0-6-0.md), then [M5C.1 report](19-milestone-5c1-status.md), [ADR-024](adr/ADR-024-contextual-builder-previews.md), [M5C report](18-milestone-5c-status.md), [ADR-023](adr/ADR-023-manual-accessory-builder.md), then [Izanami accessories](17-izanami-accessories-status.md), [ADR-022](adr/ADR-022-typed-chance-scope-and-izanami-accessories.md), then [Milestone 5B](16-milestone-5b-status.md), [ADR-021](adr/ADR-021-manual-equipment-builder.md), then [Milestone 5A](15-milestone-5a-status.md), [ADR-020](adr/ADR-020-catalogue-mechanics-and-source-evidence.md), then [Catalogue refinement](14-catalogue-refinement-status.md), [ADR-019: variants and originals](adr/ADR-019-set-catalogue-variants-and-original-bonuses.md), [M4.1 diagnosis/acceptance](13-milestone-4-1-status.md), [ADR-018: bounded repair/runtime paths](adr/ADR-018-known-catalogue-repair-and-runtime-paths.md).
2. [Architecture](06-application-architecture.md), [ADR-010: Rust](adr/ADR-010-rust-production-core.md), [ADR-011: UI boundary](adr/ADR-011-thin-tauri-react-boundary.md), [ADR-012: SQLite](adr/ADR-012-sqlite-behind-rust.md).
3. [Assets/persistence](10-assets-and-persistence.md), [ADR-014: explicit assets](adr/ADR-014-explicit-catalogue-assets.md), [ADR-015: transactions](adr/ADR-015-transactional-catalogue-repository.md), [ADR-016: desktop bootstrap](adr/ADR-016-desktop-catalogue-slice.md), [ADR-017: original prose/media](adr/ADR-017-catalogue-presentation-and-local-media.md).
4. [Core limits](09-milestone-1-status.md), [domain](01-domain-model.md), [schema](03-data-schema.md), [open questions](04-open-questions.md), [static calculation](05-static-calculation.md), [ADR-008: ledger](adr/ADR-008-ledger-before-final-resolution.md), [ADR-009: scenarios](adr/ADR-009-static-vs-scenario-effects.md).
5. [M3 run/transport detail](11-milestone-3-status.md), [M4 catalogue detail](12-milestone-4-status.md), [workflow](07-development-workflow.md), [Windows setup](08-windows-bootstrap-checklist.md).

At every milestone/handoff, update this file's review date, phase, capabilities, pending issues, next authorized work, dated validation and commit anchors. Distinguish implementation, automated checks and acceptance/closure. Keep README and START-HERE pointing here; retain detail in milestone reports/ADRs. A clean tree does not mean pending acceptance has passed.
