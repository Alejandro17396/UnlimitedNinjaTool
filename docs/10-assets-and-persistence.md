# 10 — Milestone 2A and Milestone 2

## 2A model (documented before implementation)

See [ADR-014](adr/ADR-014-explicit-catalogue-assets.md). Example metadata only (these are not supplied media files):

```json
{
  "schema_version": "0.1",
  "assets": [
    {"id":"asset:natsu_portrait","relative_path":"ninjas/natsu/portrait.png","media_type":"image/png"},
    {"id":"asset:natsu_preview","relative_path":"ninjas/natsu/preview.gif","media_type":"image/gif"}
  ],
  "entity_assets": [
    {"entity_id":"ninja:natsu_dragneel","role":"PORTRAIT","asset_id":"asset:natsu_portrait"},
    {"entity_id":"ninja:natsu_dragneel","role":"SKILL_PREVIEW","asset_id":"asset:natsu_preview"}
  ]
}
```

The asset root is deployment configuration, not an absolute machine path persisted in catalogue data. An absent manifest means no assets; do not fabricate media for the five existing fixtures.

2A gate: Serde/schema tests for metadata, roles, multiple references, GIF/video, legacy fixture compatibility, invalid paths and duplicate references. No SQLite work until this gate is green.

2A gate passed: all 25 tests (20 existing + 5 asset tests), formatting and Clippy with warnings denied. No SQLite code was introduced before that result.

## Milestone 2 planned acceptance

Application-owned repository interfaces; SQLite implementation in `persistence`; versioned transactional migrations; validated atomic import of the five fixtures and stats; list/read by stable ID; close/reopen; repeated import; rollback on failure; dangling references rejected; asset metadata round-trip with no binary files in SQLite; exact evaluation/ledger parity against JSON. No Tauri, UI or optimizer in this milestone.

Persistence decisions are recorded before implementation in [ADR-015](adr/ADR-015-transactional-catalogue-repository.md).

## Implemented interface and storage

- `application::catalogue::CatalogueRepository`: list summaries, get a definition by ID and read a consistent complete snapshot.
- `CatalogueWriter`: atomic replacement of a `ValidatedCatalogue` whose fields cannot be mutated by callers after validation.
- `load_catalogue`: reads the declared input files from a manifest such as `data/catalogue.json`; validates all content, stat references, entity IDs and asset associations before touching SQLite. Import manifest v0.1 uses strict Serde fields and portable relative paths. An optional `assets_file` points to an asset manifest; absence produces an empty asset collection.
- `InMemoryCatalogue`: storage-independent implementation for application tests.
- `persistence::SqliteCatalogue`: rusqlite with bundled SQLite; disk or in-memory operation, transactional migrations, foreign keys, and transactional complete-snapshot imports.
- `evaluate_content_case`: shared application evaluation path for JSON and repository data. `evaluate_repository_case` reads one snapshot and selects content by its explicit ID; it does not reload `case.definition` from disk.

SQLite migration 1 creates `catalogue_content`, `catalogue_entities`, `catalogue_assets`, `catalogue_entity_assets` and `catalogue_info`. `catalogue_migrations` records the applied version and migration SQL; a modified or newer history fails explicitly. Asset tables contain only textual metadata and references, never binary media.

Original validated JSON is stored rather than serializing domain objects back into the import contract: Serde introduces optional null/default fields on serialization, while the source schema may require an absent field rather than null. Keeping original documents preserves both their validity and extension data. Retrieval validates those original documents again. SQL ID/type/name columns are checked against the document.

`data/catalogue.json` explicitly names all five original definitions and the stats file. Pack ID/version, import-manifest version, asset-schema version, content-schema version and SQLite migration version are independent. Source fixtures and calculation expectations were not changed.

## Commands and verification

From repository root:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p persistence -- import target/catalogue.sqlite data/catalogue.json
cargo run -p persistence -- list target/catalogue.sqlite
cargo run -p persistence -- evaluate target/catalogue.sqlite accessory_set:senju data/tests/static/senju_full_set.json
```

`import` accepts an optional final repository-root argument; its manifest filename is relative to that root. The database path is relative to the current directory. `evaluate` takes an explicit content ID and a calculation-case file, emits JSON to stdout and assertion status to stderr, and exits nonzero on failure. The existing `cargo run -p application -- <case>` JSON-only command is unchanged.

38 Rust tests pass: the 20 Milestone 1 tests; 5 asset model/schema tests; 5 application catalogue-validation/repository tests; and 8 SQLite tests. The SQLite tests cover disk reopen, all five document round-trips, repeated import, exact complete evaluation and ordered-ledger parity for all five cases, asset metadata round-trip, injected mid-write failure rollback, preservation of unrelated user data, rejection of incompatible migration histories, migration rollback, and stable asset IDs through path changes. One test can exercise multiple related assertions. Formatting and Clippy with warnings denied pass.

The CLI was also exercised against `target/catalogue.sqlite`: five definitions imported, listed, and Senju evaluated with byte-identical JSON output to the original application CLI. Generated databases/results under `target/` are not source files.

## Limits and next work

This is a complete-snapshot catalogue API: omitted catalogue entries and asset references disappear on successful replacement. It is not an incremental import/merge API. It does not modify unrelated tables or external media files. Pack versions are recorded, not ordered or used to reject downgrades.

Catalogue lists currently expose ID/type/name; full content is read by ID. This does not yet provide advanced search, user profiles, builds, saved formations, media lookup/rendering, thumbnails, asset copying or file-existence checks. Media paths are lexically validated, not resolved through symlinks. Unknown status/group/scenario semantics remain preserved rather than requiring nonexistent complete reference catalogues. All Milestone 1 calculation limitations remain.

No game-domain rule or important existing domain decision changed. Next possible work is the minimal Tauri/React catalogue/evaluation slice, only when requested.

## Formal closure — 2026-09-23

Reviewed all Milestone 2A/2 changes, including new source, tests, schemas, dependency lockfile and documentation. Revalidated all 38 Rust tests, the five Python reference cases, `cargo fmt --check` and Clippy with `-D warnings`. No Milestone 3 work is included.

`.gitignore` excludes build directories, temporary files, development/test SQLite databases (`.sqlite`, `.sqlite3`, `.db`) and their journal/WAL/SHM sidecars, including outside `target/`. Generated databases and build output are not part of the closure commit. SQL migration sources use LF via `.gitattributes` so their embedded text remains stable across Git checkouts on Windows.

## Catalogue refinement follow-up

Content 0.4 variants and original bonus text round-trip through the existing original-JSON storage and migration 001. Stable piece IDs keep assets shared across stages. Pack 0.3.0 is embedded for fresh installations. ADR-019 extends startup backup/upgrade to exact frozen 0.2.0 reference packs; custom content remains untouched.

## Milestone 5A

Pack 0.4.0 contains nine definitions and the same eleven asset registrations. New sets use placeholders. Status definitions persist in stats_document; display/editorial fields persist in content JSON. No SQL table migration. Matching archived reference packs 0.1/0.2/0.3 upgrade with backup; custom packs remain untouched. Legacy CC Resistance references normalize compatibly on read; source text is never rewritten. See ADR-020.

## M5B persistence boundary

Manual Equipment builds are temporary session selections only. Builder commands read existing snapshots and explicit AssetId references; no build table, migration, import or startup repair change. Native desktop coverage checks unchanged SQLite bytes after edits and Clear All. Existing images/placeholders use the same media component/protocol.

## Pack 0.5.0

Ten definitions (adds `accessory_set:izanami`) and the same eleven asset registrations; no image is registered for the new pieces. No SQL migration. `src-tauri/fixtures/reference-0.4.0.json` freezes the previous pack; an exact 0.4.0 catalogue upgrades with a consistent backup and full import, anything else is preserved. See ADR-022.

## M5C persistence boundary
Manual Accessory builds are temporary session selections only. The commands read existing snapshots and AssetId references; there is no build table, migration, import or startup-repair change and the reference pack stays 0.5.0. Native desktop coverage checks unchanged SQLite bytes. Senju's eight registered images are shown; all other accessories use placeholders.

## Pack 0.6.0 assets (ADR-025)

The reference pack is 0.6.0: eleven definitions and **68 assets / 68 entity references** (was 11/11). 57 files from the user's reviewed batch were added, byte for byte; the eight Senju images, which were WebP data named `.jpg` and declared `image/jpeg`, became `senju-<slot>.webp` / `image/webp` with the same AssetIds and references. New AssetIds: `asset:equipment:<set>:<piece>` (24), `asset:accessory:<set>:<slot>` (24) and short-name ninja assets `asset:nezuko:*`, `asset:shodai:*`, `asset:jigen:*` (portrait, stats_card, skill_preview). Piece images belong to the stable piece, not to BASE/R1/R2. `bundle.resources` remains an explicit list with exactly one entry per registered asset; the permanent test `src-tauri/src/integrity.rs` checks existence, real signature versus `media_type`, the resource list, unique `entity_id + role` pairs and the reviewed SHA-256 of every registered file. The archived `reference-0.5.0.json` lets the existing bounded repair upgrade an exact 0.5.0 catalogue (backup first, transactional import); no asset-only path exists.

## M5E user data boundary

Saved Loadouts are stored in `user-data.sqlite` beside `catalogue.sqlite` (`app_local_data_dir`, or the debug `UNLIMITED_NINJA_TEST_DATA_DIR`). It is a separate database, not a set of tables inside the catalogue: `SqliteUserData` has its own connection, `migrations/user/001_saved_loadouts.sql` and its own history table `user_migrations`, independent of the pack version and of `catalogue_migrations` (both use the shared `migrate` runner, which refuses a modified or newer history untouched). Tables: `saved_equipment_loadouts`, `saved_equipment_loadout_slots`, `saved_accessory_loadouts`, `saved_accessory_loadout_slots`; no foreign key or copy of catalogue data. `replace_catalogue`, the bounded repair of archived packs and its `catalogue-before-m4-1-*.sqlite` backup never open the user file, and the backup does not copy it, so a future 0.6 -> 0.7 pack cannot remove loadouts (tests replay the real repair, a replaced and a custom catalogue and check the file is byte-identical). Backup/export of user data is not part of M5E. Pack stays 0.6.0. See ADR-027 and the M5E report.
