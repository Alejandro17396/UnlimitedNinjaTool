# Current state — start here

Last reviewed: **2026-09-28**, against the source, tests and Git history. This is the permanent entry point for continuing development without chat history. Follow linked reports/ADRs for detail; historical milestone reports are not necessarily current status.

## Phase and Git anchors

**Milestone 4.1 — Catalog stabilization & asset/data fixes is implemented and checkpointed, but NOT formally closed.** Native acceptance in the user's Explorer-launched release, including close/reopen, remains pending. No next milestone has been started or agreed.

| Phase | Status |
| --- | --- |
| Milestone 1 | Rust Core, JSON/Serde validation, awakening resolution and Static Evaluator complete. |
| Milestone 2A + 2 | Generic assets, repository interfaces, transactional SQLite/migration and JSON/SQLite ledger parity complete. |
| Milestone 3 | Tauri/React vertical slice complete; committed together with Milestone 4. |
| Milestone 4 | Player catalogue, original prose, explicit media and Structured Effects delivered. Subsequent user-launch defect is tracked in 4.1. |
| Milestone 4.1 | Repair/backup, runtime diagnostics, presentation fixes and regression tests implemented; manual closure check outstanding. |

- Last closed milestone baseline: **`81a2c9bbef80e53215b10b042b2e240b10fa7695`** (M3/M4). This historical baseline has the launch-context defect below; “closed” does not mean bug-free.
- Current implementation checkpoint: **`07f05e16a8e11e9a4e1e54633b84519e19b677b9`** (existing M4.1 work preserved, not a milestone closure).
- M2 baseline: `4bd3d4cb2c861b4b84edc7dd6bd0d2ff99db9e5e`.
- Branch at handoff: `feat/milestone-1-rust-core`. Use `git log -3 --oneline` and `git status` for the latest documentation commit/current checkout. No stash or old chat is needed to recover the implementation.

## Working capabilities and architecture

`React/TypeScript → Tauri commands/DTOs → Rust application → persistence/domain/engine`

| Component | Current responsibility/state |
| --- | --- |
| `crates/domain` | Typed definitions, IDs, actions, awakenings, targets, separate equipment/accessory models, generic assets and optional original prose/catalogue metadata. No I/O. |
| `crates/engine` | Static contributions, awakening group resolution, targeting, loadout validation, bonuses, immunities and provenance ledger. No storage/UI or named-ninja mechanics. |
| `crates/application` | JSON Schema + Serde loading, use cases and repository interfaces. `desktop.rs`: list/detail/demo DTOs and embedded pack. `presentation.rs`: player read models. CLI evaluates JSON cases. |
| `crates/persistence` | SQLite adapter, migration `001_catalogue.sql`, transactional snapshot import/read and consistent backup; import/list/evaluate CLI. No media bytes. |
| `src-tauri` | `unlimited-ninja-desktop` crate: bootstrap, paths, bounded legacy repair, blocking Rust work, seven catalogue/evaluation commands plus `get_runtime_paths`. `media.rs` resolves registered asset IDs. |
| `frontend` | React/TypeScript/Vite, English resources, DTO rendering, `DataTable`, `PlayerDetail`, `Media`, Technical diagnostics. No SQL or gameplay calculations. |
| `data`, `schemas`, `assets` | Natsu, Nezuko, Shodai, Yin-Yang and Senju fixtures; pack 0.2.0, content schema 0.3, eleven explicit registrations in `data/assets.json`. App version 0.1.0 is separate. Unused legacy assets are retained. |
| `tools/desktop-smoke.mjs` | Real Windows executable/WebView2/SQLite tests; isolated data, unrelated working directory, media checks after reopen. Outputs stay under ignored `target/`. |

Implemented/tested behavior:

- Read-only ninja/equipment/accessory catalogue navigation, name search and detail from SQLite; typed missing-entity/database/invalid-data errors.
- Overview with original Talent/Skill/awakening text; configurable, sortable, paginated Structured Effects (10/25/50 rows, only current page mounted); separate, initially collapsed Technical inspector.
- Natsu attributes/growth, SSR/Other metadata, portrait, expandable Stats Card and GIF on demand. Nezuko/Shodai have their own recorded prose and placeholders for missing data/media.
- Eight Senju images grouped by attribute, piece stats and pair/full-set bonuses. Yin-Yang has eight piece variants, bonuses and image placeholders.
- Rust Natsu AW2 evaluation demo and ledger; persistent import/reopen and exact JSON/SQLite evaluation parity. Catalogue rows remain individual mechanics, not aggregated build totals.

The user's normal launch context is the remaining acceptance gap, despite automated coverage and earlier desktop observations.

## Decisions to preserve

- Rust owns game rules; React only presents/navigates. Definitions stay separate from future user configurations, equipment from accessories, profile nature from ninja definitions. See ADR-001/002/003 and ADR-010/011.
- The Static Evaluator emits contributions, not final HUD stats. Preserve unknown formulas, cap metadata and ordered multipliers. Power is distinct from HP; ninja `catalog_source` is editorial metadata, unrelated to mechanical ledger Source.
- Original descriptions are stored independently per Talent/Skill/Awakening with language/provenance. Never synthesize prose from effects or interpret prose as executable rules.
- Relationships use explicit `AssetId`/`EntityAssetRef` roles, never filename inference. SQLite stores metadata/references only. **Asset root: `Tauri resource_dir()/assets`**, the EXE's sibling `assets` directory on Windows, independent of working directory. Copy those resources with the EXE.
- Database: `%LOCALAPPDATA%/com.unlimitedninja.catalogue/catalogue.sqlite`, subject to Windows package redirection. Technical shows canonical physical paths; environment variables alone cannot prove which database a process opened.
- Startup seeds absent databases. ADR-018 permits a backed-up repair only of the exact shipped reference pack 0.1.0 to 0.2.0 (frozen definitions, stats, empty assets checked). Custom/modified/newer packs are preserved. Backups are `catalogue-before-m4-1-*.sqlite` beside the actual database. This is not a general/online updater.

## Known issue and immediate next work

The prior CLI import launched from Codex updated a redirected copy under `AppData/Local/Packages/OpenAI.Codex_2p2nqsd0c76g0/LocalCache/Local/…`. The user's Explorer-launched EXE still showed the old catalogue: no asset references, attributes or original descriptions. The source data and media already existed; the importer/React did not drop them. Even helper-launched releases inherited Codex's package context.

The repair is implemented and tested, but **do not close 4.1 until completing these steps in the actual user context**:

1. Have the user open `target/release/unlimited-ninja-desktop.exe` from Explorer (rebuild if needed). The previous Computer Use authorization for Explorer expired, so this check was not completed.
2. Record the canonical database and asset root in Technical. Confirm the intended catalogue/backup if repaired; do not force-import over a custom catalogue.
3. Verify Natsu portrait in list/detail, Stats Card, GIF, four attributes/growth and five prose sections; recorded Nezuko/Shodai text, eight Senju images, Yin-Yang placeholders and Structured Effects.
4. Close and reopen from Explorer and repeat. A fresh test database or a launch inheriting Codex's context does not replace this check.
5. Record evidence in the 4.1 report and this file, review/validate and create a milestone closure commit if successful.

Only then agree the next scope with the user. A first manual loadout/builder slice or more catalogue coverage could be discussed; neither is yet an authorized next milestone.

## Limits and deliberately deferred work

- `PATCH_SKILL` is preserved, not executed. Scenario triggers, random/ranked choices, nontrivial chance/conditions and unknown mechanics remain unresolved. Unknown final-stat formulas are not invented; see the core report for exact boundaries.
- Piece fixtures are snapshots, not complete per-stage stat tables. Unknown stage is not BASE; absent stats are not extrapolated. Unrecorded Nezuko/Shodai attributes and media retain fallbacks.
- Only English resources/Rust presentation labels exist. Current media renderer supports PNG/JPEG/GIF/WebP; an EXE copied without resources cannot display bundled assets.
- WebView2 test startup has timed out under host load; readiness/navigation waits are bounded. A passing test does not prove the user-context incident is closed.
- No Equipment/Accessory/Ninja/Formation builders, profiles, saved builds, drag and drop, optimizers, ScenarioEvaluator, combat simulator, administrative editor, online datapacks, thumbnail generation, media cache/manager or mass import/conversion. Installer/signing distribution is not delivered.

## Validation and commands

**Rechecked 2026-09-28:** 58 Rust tests, 15 frontend tests, five Python cases, Rust formatting, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build. All eleven media files exist; the archived repair baseline matches its source commit. No new implementation changes were made during this handoff.

**Historical checks, 2026-09-24:** three real desktop tests passed in the final run (112 seconds), debug/release Tauri builds passed, dev-mode portrait rendering was inspected. Native builds/runs were not repeated for this documentation handoff. User-context acceptance remains pending.

PowerShell, from repository root. Requirements: MSVC C++ tools/Windows SDK, WebView2, pinned Rust 1.98.1 + rustfmt/Clippy, Node/npm (Node 24 was used). Check the setup report before installing anything; use the lockfiles.

```powershell
npm ci
npm run tauri -- dev
# npm run dev alone has no Rust/SQLite backend

cargo test --workspace
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
python tools/reference_static_evaluator.py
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

Import replaces the full catalogue transactionally; back up real data first. `UNLIMITED_NINJA_TEST_DATA_DIR` is debug-only. Python rewrites `data/tests/reference-test-report.json` and can reorder ledger entries; do not commit incidental generated differences. SQLite files/sidecars, backups, captures, WebView profiles, `target/`, `node_modules/`, `dist/`, generated Tauri schemas and coverage are ignored, not portable project state.

## Reading order and maintenance

1. [M4.1 diagnosis/acceptance](13-milestone-4-1-status.md), [ADR-018: bounded repair/runtime paths](adr/ADR-018-known-catalogue-repair-and-runtime-paths.md).
2. [Architecture](06-application-architecture.md), [ADR-010: Rust](adr/ADR-010-rust-production-core.md), [ADR-011: UI boundary](adr/ADR-011-thin-tauri-react-boundary.md), [ADR-012: SQLite](adr/ADR-012-sqlite-behind-rust.md).
3. [Assets/persistence](10-assets-and-persistence.md), [ADR-014: explicit assets](adr/ADR-014-explicit-catalogue-assets.md), [ADR-015: transactions](adr/ADR-015-transactional-catalogue-repository.md), [ADR-016: desktop bootstrap](adr/ADR-016-desktop-catalogue-slice.md), [ADR-017: original prose/media](adr/ADR-017-catalogue-presentation-and-local-media.md).
4. [Core limits](09-milestone-1-status.md), [domain](01-domain-model.md), [schema](03-data-schema.md), [open questions](04-open-questions.md), [static calculation](05-static-calculation.md), [ADR-008: ledger](adr/ADR-008-ledger-before-final-resolution.md), [ADR-009: scenarios](adr/ADR-009-static-vs-scenario-effects.md).
5. [M3 run/transport detail](11-milestone-3-status.md), [M4 catalogue detail](12-milestone-4-status.md), [workflow](07-development-workflow.md), [Windows setup](08-windows-bootstrap-checklist.md).

At every milestone/handoff, update this file's review date, phase, capabilities, pending issues, next authorized work, dated validation and commit anchors. Distinguish implementation, automated checks and acceptance/closure. Keep README and START-HERE pointing here; retain detail in milestone reports/ADRs. A clean tree does not mean pending acceptance has passed.
