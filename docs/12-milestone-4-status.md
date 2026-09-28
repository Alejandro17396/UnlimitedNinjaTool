# Milestone 4 — Catalog UX & Human-readable Content

Implemented and validated on Windows on 2026-09-23. **Correction from Milestone 4.1:** the CLI update described below affected a Windows package-redirected database, not the user’s Explorer-launched database. See `13-milestone-4-1-status.md` and ADR-018 for the diagnosis and bounded repair. ADR-017 records the additive content and local-media decisions. The architecture remains React → Tauri → application → persistence/domain/engine; no game rule or evaluator calculation changed.

## Player catalogue

- English UI controls use `frontend/src/i18n/en.ts` through a typed locale boundary. Adding a locale does not require replacing strings across components. Source prose carries its own language/provenance; Rust presentation labels currently remain English.
- Name search and independently scrolling list/detail panels. Explicit portraits appear in ninja rows and headers; role/combat metadata is available for future filters. There is no catalogue pagination or invented filter logic.
- **Overview** is the default. Ninja facts show recorded values/growth, role/combat type, rating and Catalog Source. Talent, each awakening, each skill and its awakenings show the independently supplied original descriptions.
- Natsu has Force 24500/24.5, Chakra 46000/46, Agility 44500/44.5, Power 400000/40, Support, Genjutsu, SSR and Other. The user's Power field is kept distinct from HP despite the screenshot label. No conversion is inferred.
- Stats Card can be enlarged. Skill Preview mounts the real GIF only inside a modal; closing unmounts it and restores focus. Nezuko and Shodai have their own prose and placeholders, with unrecorded attributes explicitly marked.
- Equipment shows all eight variants/pieces (Kunai, Shuriken, Scroll, Armor, Boots, Headband, Cloak, Belt), their recorded stats and 2/4/6-piece bonuses with stage context. Images remain placeholders.
- Senju shows eight actual images grouped by Force, Chakra, Agility and Power, four named pair bonuses and its full-set bonus.
- **Structured Effects** contains individual action rows formatted in Rust, with source/stage context, not accumulated build totals. Base, added and replacement groups stay separate. Unsupported definition changes link conceptually to original/technical detail rather than pretending to evaluate them.
- `DataTable` supports column toggles, sorting, 10/25/50 rows per page and optional lazy row expansion. Only current-page rows are mounted (tested with 1,000 input rows). Sorting still uses the in-memory dataset; server paging/virtualization is not introduced prematurely.
- **Technical / Developer Details** retains the prior tree and asset references behind a separate tab and collapsed disclosure. The laboratory retains the Rust-produced ledger and breakdown.

## Source content and schema

The initial audit found no complete original descriptions in the fixtures, only three short `source_text` interpretation notes. The user supplied the original prose for Natsu, Nezuko and Shodai during implementation. Each relevant Talent/Skill/Awakening now has `original_text {text, language, provenance}`. Descriptions are preserved as literal text, never generated from actions. Existing interpretation notes remain separate. Missing future descriptions have an explicit fallback.

Optional typed catalogue attributes, rating and catalog_source are additive metadata. Skill awakenings, formerly retained in extension data, now have the existing typed Awakening representation. The content schema stays 0.3, accepts old documents and validates the new fields. The reference pack is 0.2.0. Existing SQLite document storage needs no new migration. Original text changes are explicitly tested not to affect the engine ledger.

## Explicit local media

Directories are `assets/images/accessories`, `assets/images/ninjas` and `assets/images/equipment`. All 433 existing asset-directory files were preserved, with the same total 10,604,553 bytes, including unused/duplicate legacy media. Legacy conversion scripts are preserved but never executed or bundled.

`data/assets.json` explicitly maps Natsu's three AssetIds to PORTRAIT, STATS_CARD and SKILL_PREVIEW and eight Senju piece IDs to ITEM_IMAGE. Runtime code never determines relationships from filenames. Portable relative paths remain metadata; media bytes stay outside SQLite.

Only the eleven selected files are bundled as external Tauri resources. The narrow `catalogue-asset` protocol queries the registered ID, validates canonical path containment under the resource root, and serves PNG/JPEG/GIF/WebP. Invalid IDs, missing files or unsupported media fall back safely. The generic asset model is not restricted to images. No thumbnails, multimedia cache, downloads or processing pipeline were added.

## Run and existing catalogue update

```powershell
npm ci
npm run tauri -- dev
# Optimized executable with embedded frontend and sibling assets directory:
npm run tauri -- build --no-bundle
.\target\release\unlimited-ninja-desktop.exe
```

Keep the executable with its sibling `assets/` directory when copying it elsewhere. Fresh databases import the enriched reference pack once. Existing databases are never automatically replaced.

For this PC, the existing local database was verified to match the old five shipped fixtures exactly, backed up to `target/backups/milestone-3-catalogue.sqlite`, then explicitly imported with the existing transactional CLI:

```powershell
cargo run -p persistence -- import "$env:LOCALAPPDATA/com.unlimitedninja.catalogue/catalogue.sqlite" data/catalogue.json
```

It now contains five definitions and eleven assets at pack version 0.2.0. Future manual imports replace the complete catalogue; close the app and back up the database before using this procedure on another catalogue. This is a development operation, not an online updater.

## Validation and closure

- **54 Rust tests pass**: all 48 from Milestone 3, four player DTO/source/schema/value-format tests and two registered-media tests. Existing JSON/SQLite ledger parity remains green.
- **Five inherited Python cases pass**: Senju full set, Yin-Yang Genjutsu/static-event separation, Natsu AW2 replacement, Nezuko nature targeting and Shodai AW3 cancellation. Incidental generated report ordering is excluded from the diff.
- **14 frontend tests pass**: prior navigation/error/race/ledger cases plus paginated/configurable/expandable table, image fallbacks, modal lifecycle/focus, original-text rendering and English resources.
- **Three real Windows desktop tests pass**, using the actual Tauri executable, WebView2 and SQLite: full traversal including actual image decoding/GIF, originals/placeholders/table/technical disclosure, Rust ledger and byte-identical database reopen; preserved corrupt SQLite with error UI; unavailable database directory with error UI. No page crashes.
- `cargo fmt --check`, warning-free Clippy, Prettier check, TypeScript/Vite build and both debug and optimized Tauri builds pass.

Screenshots, test databases, WebView profiles, backups and compilation output stay under ignored `target/`. Git ignores SQLite databases and sidecars, node_modules, frontend dist, generated Tauri schemas and test coverage. The reviewed closure includes the previously uncommitted Milestone 3 vertical-slice foundation as well as Milestone 4; the previous committed baseline was the Milestone 2 closure.

## Deliberately deferred

No Equipment/Accessory/Ninja/Formation Builder, saved builds, profiles, drag and drop, optimizer, ScenarioEvaluator, combat simulator, administrative editor, online datapack updates or complete media manager. No inferred stat formulas or automatic aggregation of awakening variants. A subsequent milestone requires its own agreed scope; this closure does not start it.
