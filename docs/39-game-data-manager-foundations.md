# 39 — Game Data Manager: Foundations & Read-only Audit

Status: **accepted after the user's manual test and closed** (2026-10-06, on HEAD `33ef746`); closure
commit `feat(data): add catalogue foundations and read-only audit` (resolve the hash with Git).
Decision record: [ADR-041](adr/ADR-041-game-data-manager-foundations.md). Analysis this milestone starts
from: the external handoff `C:\IA\IMPLEMENTATION-HANDOFF-Game-Data-Manager.md` (read-only analysis, not
part of the repository).

This is the first milestone of the future **Game Data Manager** (an in-app way to maintain the catalogue).
It prepares the application so that the catalogue can become editable later, and adds one useful,
strictly **read-only** tool: the **Audit**. Nothing in this version creates, edits, duplicates, imports,
exports, archives, restores, deletes or applies catalogue content; no command can write it.

## 1. `catalogue_revision`

`pack_id` / `pack_version` name the package (base) the catalogue was installed from. They do not change
when the catalogue changes locally, so they cannot be the identity of the *effective* catalogue.

- **Storage**: catalogue migration `003_catalogue_revision.sql` (the repository's next number; 001 and
  002 are untouched). Table `catalogue_revision(singleton = 1, revision INTEGER >= 0)`.
- **Initial value**: `0` = no catalogue stored yet; a catalogue that already exists when the migration
  runs is revision `1`. A first run (empty database, then the seed import) therefore also starts at `1`.
- **Semantics**: a monotonic count of *distinct stored catalogue states*. Every committed write that
  changes what is stored (content documents, stats registry, media metadata, pack metadata) is the next
  revision, in the same transaction (`write_catalogue` compares a digest of every stored row before and
  after). Rewriting an identical catalogue keeps the revision. A failed write rolls back with it. It is
  an integer, never a timestamp.
- **Guarantees in the store**: triggers refuse any update that does not increase it and any deletion;
  the primary key refuses a second row.
- **Writers today**: `replace_catalogue` (first run, legacy repair, CLI `import`) and `apply_package`
  (packages). Both go through `write_catalogue`. A future Apply will too.
- **Readers**: `SqliteCatalogue::catalogue_revision()`; every `snapshot()` carries the revision it was
  read at (`CatalogueSnapshot::revision`, same read transaction). A read-only view of a database never
  migrated past 002 (planning) reads revision `0` and `catalogue_revision()` reports it unavailable.
- **`user-data.sqlite` is never touched** (separate file, separate migrations; tested byte for byte).

### Identity of the effective catalogue

`CatalogueIdentity { pack_id, pack_version, revision }`, displayed `pack@version+rN`
(`CatalogueSnapshot::identity()`). Same base and same revision ⇒ same catalogue; another revision ⇒
another catalogue, even with the same base and version.

`CatalogueSnapshot::revision` is `#[serde(skip)]`: the serialized snapshot is the catalogue's *content*
(package baselines and `package_is_current` compare it), the revision is only *where* that content sits
in the store's history.

Every place that used `pack_id`/`pack_version` (or `id@pack_version`) as "the same catalogue" now uses
the identity:

| Where | Before | Now |
|---|---|---|
| Equipment Generator session key | `id@version#count\|query\|pool` | `identity#count\|query\|pool` |
| Accessory Generator session key | same | same as Equipment |
| Ninja Generator session | found by session id; key = query (+ order) | key unchanged (ADR-039); the session is bound to the revision of its snapshot and refused after invalidation (section 2) |
| Single-Stat Maximum `pool.catalogue_revision` | `id@version` | `id@version+rN` |

`pack_version` keeps its meaning (the base package). The legacy repair still recognises archived seed
packs by `pack_id`/`pack_version`, which is correct: it identifies a *package*, not the effective state.

## 2. Invalidation (snapshot and sessions)

The catalogue is still only replaced when the application starts. The runtime write path is prepared and
tested, but **not exposed** to the frontend:

- `SharedSnapshot::invalidate()` drops the shared snapshot; the next read takes the catalogue as stored.
- `SharedSnapshot::write(catalogue, work, after)` is the one way to change the runtime catalogue. It holds
  the snapshot's lock across the write (same lock order as `get`: snapshot, then catalogue, so no
  deadlock), drops the snapshot whatever the outcome, and calls `after(revision)` under the lock.
- `GeneratorState::write_catalogue(catalogue, work)` composes it with `GeneratorState::invalidate`: every
  Generator (Equipment, Accessory, Ninja) drops its session in the same step.
- `SearchSlot::invalidate(revision)` drops the session, abandons builds still running (they publish
  nothing) and raises a **revision floor**: a session built from an older revision is never published
  or served again (`CATALOGUE_CHANGED`, a new actionable error code) — this closes the window where a
  request read the old snapshot just before the write.
- `DesktopState::with_mut` gives the write connection; only `SharedSnapshot::write` uses it.

Result: no two consumers silently work with different revisions. A request that already holds a snapshot
keeps its coherent snapshot (which carries its revision); anything served afterwards is of the new one.

Not done (no write exists yet): the **frontend** still caches Library lists for the session ("a fresh app
reads the catalogue again"). The first write milestone must refresh them (a `catalogue-changed` event or
the identity carried in responses).

## 3. Tauri state prepared for mutation

`DesktopState::with_mut` + `SharedSnapshot::write` + `GeneratorState::write_catalogue` (section 2). Tauri
stays a thin boundary: the only new command is `audit_catalogue`, which reads.

## 4. Provenance and content state

Derived, nothing new persisted (`application::provenance::content_provenance`):

- `PACKAGE`: the installed package's baseline has the definition; `locally_modified` when the stored
  one differs from it (canonical comparison, the rule package updates use).
- `SEED`: only the embedded seed has it; `locally_modified` against the seed.
- `LOCAL`: neither has it (custom content).

*(Implemented since by [docs/41](41-game-data-manager-apply.md): catalogue migration 004.)* **Archived is not represented yet.** It needs a stored marker that `write_catalogue` (which deletes and
reinserts every row) and every listing/pool must respect; designing it without its writer and readers
would be speculative. It arrives with its own catalogue migration (004) in the Archive milestone, under
the fixed product decisions (section 9). No existing content is marked archived; Library and Generators
behave exactly as before.

## 5. Typed validation issues

`application::issue::ValidationIssue { severity: ERROR|WARNING|INFO, code, scope, entity_id, entity_name,
content_id, path, message, details }`. `details` quotes supporting content from the data itself
(for example the text of each pending editorial note), one entry each. Codes are stable SCREAMING_SNAKE_CASE; `path` is a JSON pointer into the
definition (or a media path); `content_id` is the Library entry that holds the entity (a piece's set).
Only `ERROR` blocks (`has_errors`).

Adapters, without rewriting the validators:

- `content_issues(text)` runs exactly the steps of `parse_content` (same schemas, same order) and returns
  `Ok(Content)` for exactly the same documents; otherwise every schema error of the refusing step with its
  pointer. Tested for parity on the 196 real documents and on representative broken ones.
- `ValidatedCatalogue::new` was split into reusable checks (`check_stat_registry`, `content_entities`,
  `check_content_references`, `check_entity_asset`) with **identical messages and order**; the Audit runs
  them item by item.

New warnings never became errors, and `content.schema.json` was not hardened.

## 6. Read-only Audit

`application::catalogue_audit::audit(AuditInput) -> AuditReport`: pure, reads a **stored catalogue
read without validation** (`SqliteCatalogue::stored_catalogue`, so a catalogue that no longer validates
is reported item by item), the package baseline, the embedded seed, the media roots (`MediaFiles`: header
bytes only, registered relative paths only, within their root, links never followed) and the user-data
findings (`audit_user_data`, which reuses the saved lists' own descriptions). It writes nothing.

### Errors

| Code | Meaning |
|---|---|
| `CATALOGUE_INVALID` | `ValidatedCatalogue` refuses the stored catalogue as a whole (its exact message) |
| `PACK_INFO_INVALID`, `STATS_REGISTRY_INVALID`, `ASSET_MANIFEST_INVALID` | pack metadata, stats registry, media manifest |
| `CONTENT_JSON_INVALID`, `CONTENT_ACTION_INVALID`, `CONTENT_SCHEMA`, `CONTENT_STRUCTURE_INVALID`, `CONTENT_VARIANTS_INVALID` | one definition, by `content_issues` (schema errors with their path) |
| `CONTENT_ID_DUPLICATE`, `ENTITY_ID_DUPLICATE` | identities across definitions |
| `CONTENT_REFERENCE_INVALID` | unknown stat or status referenced |
| `ASSET_LINK_UNKNOWN_ENTITY`, `ASSET_LINK_ROLE_INCOMPATIBLE` | media links |
| `AWAKENING_STAGES_INVALID`, `AWAKENING_UNRESOLVABLE` | `engine::available_awakening_stages` / `resolve_ninja` fail (the Library swallows this today) |
| `EQUIPMENT_SLOTS_INVALID` | a non-weapon slot without exactly one piece, or no weapon |
| `EQUIPMENT_WEAPON_KIND_INVALID` | weapon without kind, two weapons of one kind, kind on a non-weapon |
| `ACCESSORY_SLOTS_INVALID`, `ACCESSORY_FAMILY_INVALID`, `ACCESSORY_PAIR_INVALID` | 8 slots once each; piece family = its slot's family; pair bonus = its family's canonical pair (base and variants) |
| `BONUS_STAGE_MISMATCH`, `BONUS_THRESHOLD_DUPLICATE` | base bonuses (the rules variants already enforce) |
| `ASSET_MEDIA_TYPE_UNSUPPORTED`, `ASSET_FILE_MISSING`, `ASSET_FILE_UNREADABLE`, `ASSET_SIGNATURE_MISMATCH` | registered media: servable type, file in a root, readable inside its root, real signature = declared type |

### Warnings (never blocking)

`EFFECT_TRIGGER_UNKNOWN`, `EFFECT_TIMING_UNKNOWN`, `CONDITION_TYPE_UNKNOWN`, `IMMUNITY_MECHANIC_UNKNOWN`,
`STACKING_RULE_UNKNOWN` (closed vocabulary, `application::vocabulary`), `TARGET_SELECTOR_SUSPICIOUS`
(quantity/ranking key with selection ALL), `TARGET_CHARACTER_UNKNOWN`, `TARGET_GROUP_UNKNOWN` (group no
Ninja declares), `CALCULATION_SUPPORT_SUSPICIOUS` (static ALWAYS effect marked NONE; support without
actions; ALWAYS+non-IMMEDIATE marked counted), `EFFECT_ID_DUPLICATE` (within the base or within one stage
variant: variants are never active together), `ID_CONVENTION` (content, piece, skill, effect, group IDs),
`RELEASE_DATE_INCOMPLETE`, `NINJA_PORTRAIT_MISSING`, `PIECE_IMAGE_MISSING`, `DISPLAY_TEXT_MISSING` (set
bonuses, base and variants), `EDITORIAL_NOTES_PENDING` (one per definition; `details` lists every pending
note as recorded: its location, its `note` text and its other fields, nothing reworded),
`EQUIPMENT_WEAPON_KINDS_INCOMPLETE`, `BONUS_THRESHOLD_UNREACHABLE`, `FULL_SET_THRESHOLD_UNEXPECTED`,
`ASSET_UNUSED`, `ASSET_FILES_UNREGISTERED` (only the installed media folder — bundled resources may hold
other files — aggregated with the first paths).

### Info

`CATALOGUE_SUMMARY` (identity, counts), `CALCULATION_COVERAGE` (effects by `calculation_support`, how many
fire ALWAYS), `PROVENANCE_SUMMARY`, `CONTENT_LOCALLY_MODIFIED`, `CONTENT_LOCAL_ONLY`,
`PROVENANCE_UNAVAILABLE`, `USER_DATA_SUMMARY`, `USER_DATA_UNRESOLVED` (saved loadouts/builds/formations
`NEEDS_ATTENTION`, Collection members not usable), `USER_DATA_UNAVAILABLE`.

### Order

Errors, then Warnings, then Info. Within a severity, `EDITORIAL_NOTES_PENDING` (the same documented state
repeated for many definitions) is listed after every other finding, so dangling references, unknown
vocabulary, inconsistencies and media problems are never buried; otherwise the order is area, Library
entry, entity, code, path (deterministic).

### Vocabulary

`application::vocabulary` lists the values the engine and the approved catalogue use for free-string
fields: triggers (6), resolution timings (6), condition types (2), stacking rules (`ADDITIVE`,
`MULTIPLY_CURRENT`) and the 19 immunity mechanics (ranking keys are already a schema enum) (a mechanic the
registry names — combat rule or `status:<x>` — is known too). Adding a value is a reviewed decision. The
real package (185 definitions) and the seed produce **no** vocabulary warning.

### Results on real data

- Repository package `2026.10.05-ninja-semantics-2` (185 definitions): 0 errors; warnings only
  `EDITORIAL_NOTES_PENDING` (84 definitions), `TARGET_GROUP_UNKNOWN` (4: `group:ninja:naruto`,
  `group:ninja:kushina`, `group:ninja:seventh_hokage_final_sasuke`), `TARGET_CHARACTER_UNKNOWN`
  (1: `ninja:hashirama_madara`, targeted by Otsutsuki Jigen).
- A **copy** of the real profile (`unlimited-ninja-intake@2026.10.04-display-text`, migrated by the test to
  `+r1`; media headers read, only read, from the profile's `assets`): 0 errors, 115 warnings
  (114 `EDITORIAL_NOTES_PENDING`, 1 `TARGET_CHARACTER_UNKNOWN`); all 1075 registered images exist and
  match their media type; no unregistered file; 185 definitions from the installed package, 0 modified
  locally; 13 saved records, all resolve.

## 7. UI

Sidebar **Tools → Manage Game Data** (view `GameDataManager`). The tool is the Audit:
runs when opened and on **Refresh audit**; catalogue identity, counts, base package/version/revision and
validity; Errors/Warnings/Info counters that toggle each severity; Area filter (Catalogue, Ninjas,
Equipment, Accessories, Images, Saved data); **Issue type** filter whose options are the codes of the
current report with their counts (e.g. `EDITORIAL_NOTES_PENDING (114)`), never a fixed list; search over
name, IDs, code, path, text and recorded content; list with severity, code, area and entity; detail with
code, area, entity, entity ID, Library entry, location, the full message and, when the finding has it,
the **recorded content** (the pending notes' own text); **Open in Library** navigates to the entry (read-only navigation). Empty, no-match and
command-error (with Retry) states. There is no Fix, Edit, Delete, Archive, Apply, Import or Export action
and no "Enable data editing" toggle (nothing to enable yet).

## 8. Backups (foundations only)

`SqliteCatalogue::backup_with_reason(directory, reason)` = consistent SQLite backup named
`catalogue-before-<reason>-r<revision>-<unique>.sqlite`; kept even if the following write fails; if the
backup fails nothing is kept and the caller must not write; reason is a lowercase slug. Package
installation (`package`) and the legacy repair (`m4-1`) now use it (the `catalogue-before-` prefix is
unchanged). Not built: backup list, restore, retention, periodic backups (Apply/Backup/Restore milestone).

## 9. Canonical JSON (`interchange()`)

`catalogue_update::interchange()` is now public as `canonical_value`, with
`canonical_document(&Content)`. Tested on the 196 real documents (185 package + 11 seed): no field is
lost or changed, unknown fields (`extra`) survive at every level, the canonical document validates again
as the same definition and is a fixed point. It differs from the stored text only by **empty defaults**
(serde writes `include_self: false`/`roles: []`, omits `variants: []`) and by **three optional fields it
writes as `null`**, all accepted by the schema: `MODIFY_STAT.cap_policy` (2 826), `ADD_IMMUNITY.value`
(380), `EquipmentPiece.weapon_kind` on non-weapons (290). It was deliberately not changed: package updates
compare and write with it. **TODO (Draft milestone)**: a Draft keeps the stored/imported text verbatim
(ADR-015) and must not write those nulls when it produces a new document. *Resolved by the Draft milestone:
see [docs/40](40-game-data-manager-drafts.md) §6 (canonical round-trip definition, tested on all 196
real definitions).*

## 10. Product decisions already fixed

- *Archive* is the normal way to remove content; *hard delete* is restricted mainly to custom content.
- Archived content stays resolvable by ID (Saved Builds, Loadouts, Formations, Collections).
- Archived content disappears from normal listings and pools once that feature exists.
- Data editing will be an explicit opt-in (**Enable data editing**), introduced with the first write.
- Every Apply will be: **mandatory backup → one write transaction** (revision + 1, snapshot and sessions
  invalidated through `GeneratorState::write_catalogue`).

## 11. Future architecture: Draft → Validate → Preview → Apply

1. **Draft**: a canonical document in memory (from the form or from Import JSON), plus staged assets,
   `base_revision` = the `catalogue_revision` it was started from.
2. **Validate**: `content_issues` + the catalogue checks as `ValidationIssue`s against the current
   snapshot (errors block, warnings are acknowledged).
3. **Preview**: render with the existing views over an in-memory catalogue with the draft substituted;
   entity diff; impact on saved data (the Audit's user-data descriptions).
4. **Apply**: optimistic lock (`base_revision == catalogue_revision`), `backup_with_reason("apply")`, one
   transaction through `write_catalogue` (revision + 1) run by `GeneratorState::write_catalogue`, then
   refresh the frontend.

## 12. Next milestones (not started)

1. **Draft / Validate / Preview** (+ Import JSON as a draft source, no Apply).
2. **Apply + Backup/Restore + Enable data editing** (first write; frontend cache refresh; backup list,
   restore and retention).
3. **Archive/Restore** (migration 004, listings/pools respect it, resolution by ID kept) and hard delete
   for custom content.
4. Form editing (Ninja/Equipment/Accessory), Duplicate, Export JSON.
5. Assets staging/selection.
6. Later: effect editor on the closed vocabulary, stats/status registry, update packs, conflict
   resolution, asset GC, per-entity history.

Explicitly out of scope here and still not implemented: Draft, Import/Export JSON, Apply, Add/Edit/
Duplicate, Archive/Restore, hard delete, effect/JSON editors, asset staging/file picker, stats/status
registry updates, update packs, conflict resolution, asset GC, per-entity history, prose parser,
installing the full catalogue automatically on a new installation.

### Distribution requirement (future, NOT solved here)

**A new public distribution must start with the complete, current official catalogue.** Depending on
running a CLI or scripts by hand to go from the reduced seed (11 definitions) to the full catalogue is
not acceptable. Today a first run still installs only the embedded seed (see the handoff §3).

## 13. Discrepancies with the handoff found while implementing

- Equipment sets have **8 pieces**, not 6: three `WEAPON` pieces (one per `weapon_kind`) plus one per
  other slot (all 55 package sets and the 3 seed sets). The invariant was adapted.
- `release_year` (1-9999) and `release_month` (1-12) **are** in `content.schema.json` (since `560d563`):
  out of range is already an Error (`CONTENT_SCHEMA`); only an incomplete date is a Warning.
- `target.ranking_key` is a schema enum already (no vocabulary warning needed).
- Skill IDs use `skill:ninja_source_<n>:<k>`: the ID convention accepts `:`-separated segments.

## 14. Files

- Persistence: `crates/persistence/migrations/003_catalogue_revision.sql`, `crates/persistence/src/lib.rs`
  (revision, fingerprint, `stored_catalogue`, `package_baseline`, `backup_with_reason`), `package.rs`.
- Application: `catalogue.rs` (identity, `StoredCatalogue`, extracted checks, in-memory revision),
  `issue.rs`, `catalogue_audit.rs`, `provenance.rs`, `vocabulary.rs`, `lib.rs` (`content_issues`),
  `catalogue_update.rs` (`canonical_value`, `canonical_document`), `search_session.rs` (revision floor,
  `CatalogueChanged`), `equipment_generator.rs`, `accessory_generator.rs`, `ninja_generator.rs`,
  `stat_maximum.rs`.
- Tauri: `snapshot.rs`, `generators.rs` (+ `generators_tests.rs`), `game_data.rs`, `lib.rs`, `media.rs`,
  `repair.rs`, `integrity.rs`.
- Frontend: `GameDataManager.tsx`, `gameDataApi.ts`, `i18n/gameData.ts`, `App.tsx`, `style.css`.
- Tests: `crates/persistence/tests/catalogue_revision.rs`, `crates/application/tests/catalogue_audit.rs`,
  `crates/application/tests/catalogue_foundations.rs`, `frontend/src/GameDataManager.test.tsx`, smoke
  "Game Data Manager audits the catalogue read-only" in `tools/desktop-smoke.mjs`.

## 15. Validation

- Rust `cargo test --workspace --no-fail-fast`: 809 passed, 0 failed, 21 ignored (775 / 20 before; the
  new ignored test is the real-profile-copy migration + Audit, run by hand with
  `UNLIMITED_NINJA_REAL_PROFILE_COPY` and `UNLIMITED_NINJA_REAL_ASSETS`: passed).
- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check`: clean.
- Frontend `npm test`: 516 passed (508 before); TypeScript, Prettier, `npm run build`: clean.
- DEBUG build; `npm run test:desktop`: 22/22 (new: "Game Data Manager audits the catalogue read-only");
  `tools/ninja-generator-ui-smoke.mjs` and `tools/ninja-sort-ui-smoke.mjs`: passed.
- No test opens the real profile; the real files' SHA-256 were identical before and after.
