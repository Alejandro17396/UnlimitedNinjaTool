# Milestone 3 — First Vertical Slice

Implemented on Windows on 2026-09-23. The end-to-end path is:

`React → Tauri commands → application queries/evaluation → persistence → SQLite`

Results travel back as presentation DTOs. Domain rules and calculations remain entirely in Rust. ADR-016 records the desktop bootstrap/transport decisions; no domain schema or SQLite migration changed.

## Workspace and entry points

- `crates/domain`: unchanged domain and generic asset types.
- `crates/engine`: unchanged awakening resolution and Static Evaluator.
- `crates/application/src/desktop.rs`: storage-independent list/detail use cases, explicit summaries, structured presentation fields, asset-reference DTOs and an explicit ledger DTO. The embedded seed is checked against `data/catalogue.json` in a regression test.
- `crates/persistence`: unchanged SQLite adapter and migration 001.
- `src-tauri`: desktop composition, first-run bootstrap and seven asynchronous commands. SQLite work runs on the blocking executor, serialized through a mutex. Database initialization failures are retained as renderable errors.
- `frontend`: React/TypeScript UI and Vitest tests. Searching filters names only; it does not evaluate game mechanics. Selection changes discard stale detail responses.
- `tools/desktop-smoke.mjs`: repeatable tests against the actual Windows executable and WebView2, without mocked IPC or an extra browser installation.

The commands are `list_ninjas`, `get_ninja`, `list_equipment_sets`, `get_equipment_set`, `list_accessory_sets`, `get_accessory_set`, and `evaluate_demo`. Get commands take an explicit `id`; an ID belonging to another catalogue kind is also `NOT_FOUND`. There are no write, SQL, filesystem or arbitrary evaluation-input commands exposed to React.

Detail DTOs select the principal fields of each entity kind. `FieldDto` is a labelled tree: scalar/null values or child fields. The frontend renders this tree without interpreting actions, targets, awakenings or thresholds. Sets display source stage, pieces, stats and bonuses; ninjas display role, combat type, talent, awakenings and skills. Asset references preserve explicit entity/asset IDs, roles, media types and relative paths; media remains unresolved and placeholders are shown.

## Run on Windows

Prerequisites remain Rust/MSVC, the Windows SDK, Node/npm and WebView2. No mobile SDK is required. Dependency versions are pinned by `Cargo.lock` and `package-lock.json`.

```powershell
npm ci
npm run tauri -- dev
```

Tauri starts Vite and the desktop runtime. `npm run dev` alone opens only the presentation layer; it cannot access SQLite without Tauri.

To build an executable containing the frontend (no Vite server needed):

```powershell
npm run tauri -- build --no-bundle
.\target\release\unlimited-ninja-desktop.exe
```

For the desktop smoke tests use the embedded-frontend debug build:

```powershell
npm run tauri -- build --debug --no-bundle
npm run test:desktop
```

The Windows application icon is generated from `src-tauri/icons/source.svg`; only the Windows icon resources are included. Installers and signing are not part of this milestone.

## Persistent data and failure behavior

The normal database path is `%LOCALAPPDATA%\com.unlimitedninja.catalogue\catalogue.sqlite`.

When absent, the executable validates its five embedded definitions and stat catalogue, imports them transactionally into a temporary sibling database, and atomically publishes it without overwriting an existing file. Competing initializations cannot replace the winner's catalogue. Subsequent launches validate and use the existing database. They do not reseed, synchronize or update it. The app can run outside the repository.

`NOT_FOUND`, `DATABASE_UNAVAILABLE` and `INVALID_DATA` cross IPC as structured errors and appear in the UI. Corrupt data is never silently repaired or replaced. Query failures can be retried; after fixing an initialization failure externally, restart the application to reopen its connection.

Only debug builds honor `UNLIMITED_NINJA_TEST_DATA_DIR`, for isolated automated tests. Release builds always use the application data directory. The smoke runner sets a separate WebView2 profile and an ephemeral loopback debugging port for its child processes only, closes them afterwards, and retains screenshots/logs/databases under ignored `target/desktop-smoke-*`. Normal launches do not enable this debugging port. The method follows the [official Playwright WebView2 testing guide](https://playwright.dev/docs/webview2).

## Evaluation demonstration

Open Static Evaluator and select **Ejecutar evaluación**. Rust runs the existing Natsu AW2 case against the current SQLite definition and stats, including its actors and assertions. The screen shows 29 ledger contributions for the reference catalogue, source/actor/effect/piece provenance, operation, value, stacking and cap metadata. Additional sections preserve totals, immunities, active/applied/inactive/unresolved effects, excluded triggers, caps, warnings and unresolved final stats.

The transport ledger is tested for exact JSON equality with the existing JSON-loaded core result. Assertions describe whether the current catalogue still matches the reference case; a changed catalogue can display assertion failures without concealing the returned ledger. These are contributions, not invented final HUD values.

## Validation

```powershell
cargo test --workspace
python tools/reference_static_evaluator.py
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
npm test
npm run format:check
npm run build
npm run tauri -- build --debug --no-bundle
npm run test:desktop
```

- 48 Rust tests: all previous 38, plus two presentation/bootstrap tests and eight desktop service/bootstrap/error/parity tests.
- Nine Vitest tests: navigation/get commands, search, empty results, unavailable/invalid data, not found, stale requests, exact received ledger display and evaluation errors.
- Three real executable smoke tests: complete catalogue/evaluator traversal plus reopen with byte-identical SQLite; corrupt SQLite preserved with a rendered error; unavailable database directory with a rendered error. No JavaScript page errors in these runs.
- All five inherited Python cases pass. The generated reference report can change ledger ordering because Python iterates sets; that incidental output is not included as a source change.
- Formatting, warning-free Clippy, frontend typecheck/build and both debug and optimized release Tauri executable builds pass. The diff was reviewed; generated databases, WebView profiles, captures and build output are excluded from Git. This implementation remained uncommitted until the combined Milestone 4 closure; see `12-milestone-4-status.md` for current UI, media and validation status.

## Deliberate limits

No builders, drag and drop, profiles, saved builds, optimizer, ScenarioEvaluator, combat simulation, administrative editing, online updates, thumbnails, media cache/importer or asset manager. Unknown game formulas and other Milestone 1 evaluator limitations remain unchanged. This milestone proves the stack and read-only catalogue/evaluation flow; it does not claim to complete the product UI.
