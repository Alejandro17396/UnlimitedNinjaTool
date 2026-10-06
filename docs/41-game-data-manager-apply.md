# 41 — Game Data Manager: Apply, Recovery, Archive & Assets

Status: **accepted after the user's manual test and closed** (2026-10-06, on HEAD `3aa9bb0`);
closure commit `feat(data): add game data apply, recovery and assets` (resolve the hash with Git). Decision record: [ADR-043](adr/ADR-043-game-data-manager-apply.md). Previous milestones:
[docs/39](39-game-data-manager-foundations.md) (Foundations & read-only Audit) and
[docs/40](40-game-data-manager-drafts.md) (Draft, Import & Preview), both closed.

Third milestone of the Game Data Manager, and the first one that changes the runtime catalogue:

```
Create / Edit / Duplicate / Import JSON / Restore original
  → Draft (+ staged images) → Validate → Preview → Confirm → Backup → Apply
```

plus Archive/Unarchive, Delete of custom content, the Backups list with Restore, image staging
with the native file picker, and the refresh of every view after a write. A person who does not
program can now open the tool, edit or create a Ninja / Equipment set / Accessory set (or import its
JSON), choose its images, validate, preview, apply, see it at once in the Library, the Builders, the
filters and the Generators, and go back with a backup.

## 1. The rule: Apply is the only way from a Draft to the catalogue

Nothing writes while a Draft is edited: no autosave, no partial write from the form, Import JSON
always makes a Draft, staging an image registers nothing, and the frontend never touches SQLite.
Every write command goes through one Rust sequence (`src-tauri/src/game_data.rs` `run_write`):

1. under `GeneratorState::write_catalogue` (shared-snapshot lock, then the catalogue connection),
   read the stored catalogue and the package baseline;
2. **plan the write purely** (`application::catalogue_apply`): check the optimistic lock, validate
   the Draft again individually and in context, build the hypothetical catalogue, validate it as a
   whole — or return a structured refusal;
3. **install the staged images** the plan needs (content-addressed, outside SQL);
4. take the **mandatory labelled backup** (if it fails, nothing is written);
5. **one IMMEDIATE transaction** (`SqliteCatalogue::write_runtime`): check the revision again,
   replace the catalogue rows and the definitions' state, `catalogue_revision + 1`, commit;
6. retention of runtime backups; discard the staged files now installed;
7. the snapshot lock is still held: the shared snapshot is dropped and every Generator session is
   invalidated at the new revision (only when the revision changed);
8. the answer carries the new revision; the frontend refreshes what it cached.

A refusal (step 2 or the lock/no-op check of step 5) or a failure (SQL error → rollback) leaves the
catalogue, the revision and every cache exactly as they were (the shared snapshot is the same
`Arc`, sessions are kept). A backup taken before a failing transaction is kept.

## 2. Optimistic locking and revalidation

- Every Draft carries `base_revision`. Apply requires `base_revision == catalogue_revision`, checked
  twice: in the plan (`STALE_REVISION` refusal) and again inside the transaction
  (`RuntimeWriteError::Stale`). Nothing is merged; the UI says *"Catalogue changed since this Draft
  was created. Revalidate/rebase before applying."* (Preview shows the same text while stale).
- Archive, Delete and Restore backup carry the revision the list was read at
  (`expected_revision`), with the same check.
- Inside Apply the Draft is evaluated again with `draft::evaluate` (the Preview's own code):
  errors → `INVALID` with the issues; an Edit that means what is stored → `NO_CHANGES`; warnings not
  confirmed by the user → `WARNINGS_NOT_CONFIRMED`. Then the hypothetical catalogue
  (`draft::draft_overlay`, the very overlay the Preview showed, now including image changes) must
  pass `ValidatedCatalogue` → otherwise `CATALOGUE_INVALID`.

## 3. Create / Edit / Duplicate / Restore original

- **Create** (New Draft, Import JSON): custom ID (`<kind>:custom:<slug>`), collision checked
  (`DRAFT_ID_IN_USE`), provenance custom, the definition is **appended at the end** of the
  catalogue order (nothing is reordered).
- **Edit**: replaces the stored definition **in its position**. Identities, piece IDs and slots
  and existing stages stay immutable (the M2 errors, checked again at Apply). Any other field is an
  update of the definition. The definition is stamped `modified_at`; an archived one stays archived.
- **Duplicate**: a really new definition: new content, piece, skill and effect IDs (M2), no media
  link copied, provenance custom.
- **Restore original** (`restore_original_draft`): an EDIT Draft whose document is the package
  baseline's canonical document (exactly what the package installed), or the seed's verbatim text
  for content only the seed has, plus image changes that bring back the original image links
  (`MediaSource::Registered`). It goes through Preview/diff, confirmation, backup and Apply like any
  Draft; afterwards the definition equals its original, so "modified locally" clears by
  derivation. Offered only when an original exists and differs (`restorable`); custom content has
  none and an original is never invented.

## 4. Provenance and local state

Provenance stays **derived** (ADR-041 §5): `PACKAGE` when the installed package's baseline has the
ID, `SEED` when only the embedded seed has it, `LOCAL` otherwise — shown in the UI as **Custom**
(the serialized code `LOCAL` is kept: it is an existing contract of the Audit). `locally_modified`
compares the document with its original (canonical form), `media_modified` the image links. A
package definition that is edited keeps origin Package and becomes "Modified locally"; created or
imported content is Custom. The conservative package merge is untouched: an edited definition is a
local edit for `plan_update` (kept, reported as a conflict), as before.

What cannot be derived is stored by **catalogue migration 004** `catalogue_content_state
(content_id, archived, archived_at, modified_at)`: one row per definition that has local state, no
foreign key (every write replaces the content rows; the same transaction keeps the rows of the IDs
that remain and deletes the others). `archived` is part of the revision fingerprint (archiving is
a change of the effective catalogue); the timestamps are not. Package updates and `replace_catalogue`
keep the state of the IDs that remain.

## 5. Archive / Unarchive

Archive is the normal way to remove content, reversible, for Ninjas, Equipment sets and Accessory
sets (whole definitions; pieces are never archived on their own).

- **Stays stored and resolvable by ID**: `CatalogueSnapshot.contents` keeps it, with
  `snapshot.archived` naming it. Saved Builds, Loadouts, Formations, the Builders' drafts, details
  (`get_*`) and the media protocol resolve it as before.
- **Out of every listing and candidate pool**: `CatalogueSnapshot::active()` /
  `ActiveCatalogue` / `SharedSnapshot::get_active` leave it out. Listing commands use the active
  view: Library lists, Builder pickers (Equipment/Accessory options), Library and selector filters,
  Collection candidate pickers and member lists, the Equipment/Accessory/Ninja Generators and both
  Maximum calculations. Resolution commands keep the whole catalogue.
- **Collections**: a member that names an archived definition is kept and reported `ARCHIVED`
  ("Archived (not a candidate)"); it contributes no candidate (also when the pool is resolved
  against the whole catalogue).
- Visible in the Game Data Manager with the filter **Show: Active / Archived / All** and
  **Unarchive**.

## 6. Delete (custom content only)

Hard delete is not a normal operation. `plan_delete` refuses:

- package or seed content (`DELETE_NOT_CUSTOM`: archive it instead);
- any reference: Collections, Saved Ninja Builds, Saved Equipment/Accessory Loadouts, Formations
  (read from `user-data.sqlite`, read only) or another definition's document
  (`DELETE_REFERENCED`, each reference listed); also when the saved data cannot be read.

The UI asks for the references first (`game_data_delete_impact`), shows them, and only enables
"Delete permanently" when nothing refers to the definition. The definition, its state, its image
links and the asset definitions no other link uses are removed; files on disk stay.

## 7. Images (assets)

### Roles

- Ninja: `PORTRAIT`, `STATS_CARD`, `SKILL_PREVIEW` (GIFs are valid).
- Equipment and Accessories: `ITEM_IMAGE` per **piece** (shared by its stages, as the model says).
  No image for pair or full-set bonuses (not part of the model).

The Draft screen's **Images** panel shows every slot of the definition (the Ninja's three roles or
each piece) with the current image, its state (Present / File missing / No image / New image /
Original image / Removed when applied), **Choose image…/Replace…**, **Remove image** and **Undo**.

### Native file picker

`tauri-plugin-dialog` 2.7.0, called **from Rust only** (`pick_game_data_image`, on a blocking
thread): the webview gets no dialog permission and never sees or sends a path; no capabilities
file was needed. Pinned to 2.7.0: newer 2.x releases require `tauri` 2.12, while the project is on
2.11.6 with `@tauri-apps/api` 2.11 (the CLI's version check); the lockfile only adds new crates. A
debug-only hook `UNLIMITED_NINJA_TEST_PICK_FILE` (a text file holding the path to "choose") lets the
desktop smokes drive it; release builds do not have it.

### Staging (`src-tauri/src/assets_staging.rs`)

`Select → Stage → Preview → Draft → Apply`. Staging:

- reads a **regular file only** (links and folders refused), at most **64 MiB** (checked from the
  metadata before reading and again while reading): the largest real image is a 24.9 MB Skill
  Preview GIF (installed package: 1069 files, 926 MB), so 64 MiB leaves room for longer animations
  without loading arbitrary files into memory;
- detects the type **from the bytes** (`sniff_media_type`: PNG, JPEG, GIF, WebP — what the media
  protocol serves); the file name and extension are never trusted (a PNG named `.gif` is a PNG);
- computes **SHA-256** and names the file `<sha256>.<ext>` (`png`, `jpg`, `gif`, `webp`);
- writes it to `<data>/staging/` (created on demand). Nothing is registered: the Draft names the
  hash (`MediaSource::Staged`).

The Preview validates staged images like installed ones (the probe looks in the staging folder for
`user/<name>` paths not installed yet): missing file → `ASSET_FILE_MISSING`, wrong signature →
`ASSET_SIGNATURE_MISMATCH`, plus `DRAFT_MEDIA_ENTITY_UNKNOWN`, `DRAFT_MEDIA_ROLE_INCOMPATIBLE`,
`DRAFT_MEDIA_INVALID`, `DRAFT_MEDIA_ASSET_UNKNOWN`/`_CONFLICT` — all errors, so Apply refuses. The
staged image is shown through `catalogue-asset://staged/<sha256>.<ext>` (strict name check, staging
folder or installed user media only).

### Persistence

At Apply, before the transaction, each staged file is copied to `<data>/assets/user/<sha256>.<ext>`
(re-hashed; `persist_noclobber`; an existing file must hold the same bytes) and registered as
`asset:user:<sha256>` with its `EntityAssetRef`. Same bytes = same file = same asset. Replacing an
image is a new asset/hash and a new link; the previous bytes are never overwritten, and an asset
definition left without links is dropped from the manifest (its file stays). Nothing is written to
`bundle.resources` or the executable's folder. If the transaction fails after the copy, the file is
an unreferenced orphan (harmless, reported by the Audit as unregistered); a catalogue never points
to a file that does not exist (the plan probes it).

### Cancelling

Closing/discarding a Draft, Undo or replacing a staged image discards its staged file
(`discard_staged_images`, staging folder only, hash names only). Applied staged files are discarded
after the copy. The staging folder is **emptied at start-up** (Drafts live in memory, so no staged
file can be needed after a restart). Asset GC of installed files is out of scope.

## 8. Backups

- **Mandatory before every effective write**: Create, Edit, Duplicate, Restore original, Archive,
  Unarchive, Delete and Restore backup (`pre-restore`). If it cannot be taken, nothing is written.
- **Where**: `<data>/backups/` (created on demand). Package installations and the legacy repair keep
  writing to the data folder itself, as before.
- **Name**: `catalogue-before-<reason>-r<revision>-<UTC yyyyMMddTHHmmss>-<unique>.sqlite`
  (reason: `create`, `edit`, `duplicate`, `restore-original`, `archive`, `unarchive`, `delete`,
  `pre-restore`, plus the existing `package`, `m4-1`); a **sidecar** `<backup>.json` holds reason,
  revision, time, base pack/version, operation and the definition's ID and name. If the sidecar
  cannot be written the backup is removed and the write does not happen.
- **Backups tab**: date, revision, reason/operation, entry, size, data-folder marker, Restore (with
  data editing on). Legacy backups in the data folder are listed and restorable.

### Retention (simple and explicit)

After each successful write, in `<data>/backups/` only: keep the **10 newest**, plus the **newest of
each of the 7 most recent days that have a backup**, plus the backup just taken and, during a
Restore, the pre-restore backup and the restored source. Never removes the newest backup, never
touches backups in the data folder (package installations, repairs, older versions). Each backup
is about the size of the catalogue (≈12 MB on the real profile), so at most ~17 runtime backups.

## 9. Restore backup

`restore_catalogue_backup(file_name, expected_revision)`; the frontend names a backup by its plain
file name only (no path). Under the write lock:

1. revision check (`STALE_REVISION` if the list is outdated);
2. backup of the current state (`pre-restore`);
3. `SqliteCatalogue::restore_from`: the backup is copied to a temporary file (the backup itself is
   never modified), migrated there to the current schema, read and validated as a whole, and its
   revision raised to `max(current, backup) + 1`; only then is it copied into the live database with
   SQLite's backup API (all pages at once); migrations re-checked;
4. shared snapshot and every Generator session invalidated; the frontend refreshes.

`user-data.sqlite` is never touched. Media stay additive: the restored catalogue links what it
linked then. **Semantics chosen**: a restore is a **new revision** (current + 1), never a return to
an old number, so every earlier session/result stays unservable.

## 10. `catalogue_revision`

Exactly +1 per effective write: Create, Edit with a real change, Duplicate, Restore original,
Archive, Unarchive, Delete, Restore backup. No revision for: validate, preview, an Edit without
changes (refused `NO_CHANGES`), selecting/cancelling an image, opening the tool, a refused or failed
write. Exception, documented: a Restore backup is always a new revision, even if the backup's
content equals the current one.

## 11. Cache invalidation and frontend refresh

- **Rust**: `SharedSnapshot::write` reads the revision before and after the work; when it changed it
  drops the shared snapshot (both views) and calls `GeneratorState::invalidate(revision)` (revision
  floor: no session of an older revision is published or served again, `CATALOGUE_CHANGED`). A
  refused/failed write invalidates nothing. Every other read (Library lists, details, builder
  options, saved data) reads the store directly, so it sees the new revision at once. Tested: after
  Apply the Generators' snapshot is a new `Arc` at the new revision; after a refusal it is the same
  `Arc`.
- **Frontend**: every write answers with the new revision; the Game Data Manager reloads its lists
  and shows *"The catalogue changed from revision N to revision N+1"* with the backup name, and calls
  `App.onCatalogueChanged`, which drops what the App caches from the catalogue: the three Library
  lists, the Equipment/Accessory Generator options, searches and open rows, and the Ninja
  Generator's options, results and navigation. Inputs are kept (criteria, filters, builder drafts,
  selections). The other views are not mounted while the Game Data Manager writes, so they read the
  new catalogue when opened (Builders, filters, Collections, Formation, Maximum). No restart needed;
  tested in the frontend (the Library list is read again, no revision-3 list reused) and in the
  desktop smoke (Library, Ninja Builder selector, Equipment/Accessory Builder libraries).
- No Tauri event: the app has no capability file, so the refresh follows the write's own answer
  (single window).

## 12. UI

- **Enable data editing** (header of the tool): off by default; Audit and View stay available; New
  Draft, Import JSON, Edit/Duplicate Draft, Restore original, Archive/Unarchive, Delete, image
  choice, Apply and Restore backup are hidden while off. The first activation shows a warning that
  explains backups and must be confirmed. Stored as a **user preference** in the webview's local
  storage (per profile; not catalogue data); not a password.
- **Catalogue tabs**: badges Package/Seed/Custom, Modified locally, Images changed, Archived; detail
  with origin, last change, archive date; actions as above; Show Active/Archived/All.
- **Draft**: new **Images** panel; **Apply…** appears in the Preview only when data editing is on and
  the Draft is valid, not stale and changes something (otherwise the reason is shown). The
  confirmation summarizes operation, entry, revision N → N+1, changed fields, image changes,
  impact and warnings (a "I have reviewed the warnings" checkbox is required when there are any);
  errors never reach it. Double submit is prevented (button disabled and an in-flight guard). On
  success the Draft closes and the result banner shows the new revision and the backup.
- **Backups** tab (section 8).
- Validation requests now drop late answers for older versions of the Draft and re-validate once the
  running one ends (found by the desktop smoke: the Preview could stay "not validated").

## 13. Commands (Tauri)

New: `list_game_data_entries(kind?)`, `get_catalogue_revision()`,
`restore_original_game_data_draft(id)`, `apply_game_data_draft(draft, confirm_warnings)`,
`archive_game_data_entry(id, archived, expected_revision)`, `game_data_delete_impact(id)`,
`delete_game_data_entry(id, expected_revision)`, `list_catalogue_backups()`,
`restore_catalogue_backup(file_name, expected_revision)`, `pick_game_data_image()`,
`discard_staged_images(files)`. Writes answer `{outcome | refusal}`; storage failures are errors
(`BACKUP_FAILED`, `WRITE_FAILED`, `RESTORE_FAILED`, `DATABASE_UNAVAILABLE`). `evaluate_game_data_draft`
now also sees staged images. `Draft.media` is new and optional (older Drafts deserialize).

## 14. Not done in this milestone (scope kept)

- Export JSON: not added (not needed to close; the canonical document is ready for it — next).
- No prose/AI parser, no universal effect editor (the form still edits static `MODIFY_STAT` /
  `ADD_IMMUNITY` and keeps complex effects intact, JSON for the rest), no stats/status registry
  editing, no update packs, no conflict resolution UI, no package signing, no online sync, no
  per-entity history, no asset GC.
- Removing a stage or a piece is still not offered (an error in an Edit).

## 15. Limitations

- One Draft at a time, in memory; a crash leaves staged files, removed at the next start.
- Restore original restores the definition and its image links, not the stats/status registry.
- A loadout loaded into a Builder that uses an archived set still evaluates, but the Builder's
  picker does not offer that set (archived content is not a candidate).
- An archived Collection member is reported without its name (the active catalogue does not list it).
- Runtime backups are complete catalogue copies (≈12 MB each on the real profile).
- Enabling data editing is a UI protection, not an authorization (the commands do not check it).
- Changing an ID in the JSON editor (not the form) of a new definition does not move its image
  changes; validation reports `DRAFT_MEDIA_ENTITY_UNKNOWN`.

## 16. TODO (recorded)

- **Release/distribution**: a new public installation must start with the complete official
  catalogue without CLI/scripts (unchanged, not solved).
- Export JSON of an entity (with its images); update packs; asset GC; per-entity history.
- After the user's manual test on the real profile, older builds cannot open it (catalogue
  migration 004), as with every catalogue migration.

## 17. Files

- Persistence: `migrations/004_content_state.sql`, `src/lib.rs` (`write_runtime`,
  `RuntimeWriteError`, `backup_labelled`, `restore_from`, state rows, fingerprint), `src/backups.rs`.
- Application: `catalogue.rs` (`ContentState`, `StoredCatalogue.states`, `CatalogueSnapshot.archived`,
  `active()`, `ActiveCatalogue`), `draft.rs` (`Draft.media`, `MediaSource`, `DraftMediaChange`,
  `draft_overlay`, media validation and summary, `restore_original_draft`,
  `definitions_referencing`), `catalogue_apply.rs` (new: plans, `GameDataEntry`),
  `candidate_source.rs` (`ARCHIVED`), `collections.rs` (doc), `lib.rs`.
- Tauri: `game_data.rs` (write commands), `game_data_tests.rs` (new), `assets_staging.rs` (new),
  `snapshot.rs` (two views, invalidate only on change), `generators.rs`, `collections.rs`,
  `library_filters.rs`, `stat_maximum.rs`, `lib.rs` (plugin, protocol `staged/`, setup, commands),
  `Cargo.toml` (`tauri-plugin-dialog` = 2.7.0), `Cargo.lock` (new crates only),
  `user_data_tests.rs` (active view).
- Frontend: `gameDataApi.ts`, `GameDataManager.tsx`, `DraftEditor.tsx`, `dataEditing.ts` (new),
  `RefusalBox.tsx` (new), `App.tsx`, `AccessoryGenerator.tsx` (export), `collectionsApi.ts`,
  `i18n/gameData.ts`, `i18n/collections.ts`, `style.css`.
- Tests: `crates/application/tests/catalogue_apply.rs` (new), `crates/persistence/tests/runtime_write.rs`
  (new), `crates/persistence/tests/catalogue.rs` and `catalogue_revision.rs` (migration count 4),
  `src-tauri/src/game_data_tests.rs`, `assets_staging.rs` tests,
  `frontend/src/GameDataWrites.test.tsx` (new), `GameDataDrafts.test.tsx`,
  `GameDataManager.test.tsx`, `tools/desktop-smoke.mjs` (new smoke; Drafts and Audit smokes adapted).

## 18. Validation

- Rust `cargo test --workspace --no-fail-fast`: **852 passed, 0 failed, 22 ignored** (829 / 21
  before). New: `crates/application/tests/catalogue_apply.rs` (10: Edit in place, stale/invalid/
  no-change refusals, warnings confirmation and Create at the end, Duplicate identities, images
  content-addressed/replaced/shared, invalid image changes, archive vs listings/pools/resolution and
  Collections `ARCHIVED`, custom-only unreferenced Delete, Restore original from seed and package
  baseline), `crates/persistence/tests/runtime_write.rs` (6 + 1 ignored: migration 004, locked
  transaction and monotonic revision, rollback on SQL failure, archive state across package updates,
  labelled backups/listing/locate/retention, restore as the next revision leaving backup and user
  data intact), `persistence::backups` (1), `src-tauri` `assets_staging` (4: signature not
  extension, unsupported/wrong signature/size/links, install once with hash check, discard, start-up
  clean) and `game_data_tests` (2: the whole command path — Create with a staged Portrait, stale and
  invalid refusals without invalidation, Archive with a saved build still loading, Restore backup,
  Delete; backup failure, SQL failure and a missing staged image changing nothing). Adjusted: the
  migration count (4) in two persistence tests, the shared-snapshot test (Generators read the active
  view). The desktop crate was run again after the last change (dialog parent): 56 passed.
- **Copy of the real profile** (ignored test, `UNLIMITED_NINJA_REAL_PROFILE_COPY` on a fresh copy in a
  temporary folder; the real profile was only copied, never opened): migration 004 keeps revision 1
  and every document and asset; archive → r2; restore of the backup → r3 with the original
  documents; user data byte-identical. 185 definitions.
- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check`: clean.
- Frontend `npm test`: **544 passed** (534 before): `GameDataWrites.test.tsx` (9 new: editing switch
  and first-activation warning, Apply summary and single submit, warnings checkbox and stale
  refusal, native picker → staged preview → Apply payload, staged files discarded on close, archive
  with the archived filter, Delete references blocking, Backups list and Restore, Library read again
  after Apply), `GameDataDrafts.test.tsx` (editing enabled; Apply only in a valid Preview; nothing
  offered with editing off), `GameDataManager.test.tsx`. TypeScript, Prettier (`format:check`) and
  `npm run build`: clean.
- DEBUG build (`npm run tauri -- build --debug --no-bundle`, Tauri version check passed);
  `npm run test:desktop`: **24/24** (new: "Game Data Manager applies, archives, restores and deletes
  with images, and every view sees it at once": Import JSON Ninja + disguised PNG portrait →
  Apply r2, image installed by hash, Library list with the portrait and Ninja Builder selector at
  once; Equipment duplicate with an ITEM_IMAGE → r3, Equipment Builder library; Accessory duplicate
  → r4; Edit Natsu's rating → r5, Ninja Builder shows UR, Restore backup → r6 back to SSR; Archive →
  r7, out of the Library and the selector while the Builder's Natsu keeps resolving; Unarchive → r8;
  Delete the custom Ninja → r9; Audit `+r9` with 0 errors; user data byte-identical; 8 runtime
  backups); the Audit and Drafts smokes adapted to data editing.
  `tools/ninja-generator-ui-smoke.mjs` and `tools/ninja-sort-ui-smoke.mjs`: passed.
- Native picker: opened by hand on an isolated profile from the Images panel (a standard Windows
  file dialog "Choose an image", owned by the application window); the smokes answer it through
  the debug-only hook.
- `git diff --check`: clean. No test opened the real profile.

## 19. Follow-up: pending editorial notes shown as recorded

`EDITORIAL_NOTES_PENDING` stays a **Warning** (severity unchanged until real examples are reviewed). The finding now also carries each pending note **untouched** with its JSON pointer (`ValidationIssue.records`, added beside the existing `details` text). The Audit detail and the Draft's Validation list show every note field by field (`note` first, then `field`, `source`, `validation`…, line breaks kept), and **Open in JSON** (Draft Validation; from the Audit with data editing on, it opens an Edit Draft) switches to the JSON panel, names the affected path and selects the note's text. No editor for editorial notes; Apply, persistence, revision, Archive and assets unchanged. Tests: Audit records pinned against the 185 package definitions; frontend 547 (3 new).

**Presentation only (accepted):** the UI names the finding **"Unmodeled mechanics pending review"** and explains it: *"Some source mechanics are preserved but not yet modeled and may be excluded from calculations."* (`frontend/src/issueLabels.ts`). The code `EDITORIAL_NOTES_PENDING` is unchanged in the data, the filters and the search, and stays visible as secondary text and in the detail's Code row; the severity stays Warning.
