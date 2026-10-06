# 40 — Game Data Manager: Draft, Import & Preview

Status: **accepted after the user's manual test and closed** (2026-10-06, on HEAD `5c6c3d0`); closure
commit `feat(data): add game data drafts and preview` (resolve the hash with Git). Fix before closing:
**View** (catalogue tabs) rendered the detail below the whole list, out of sight, so it looked inert; it
now opens the entry in its Library list.
Decision record: [ADR-042](adr/ADR-042-game-data-manager-drafts.md). Previous milestone:
[docs/39](39-game-data-manager-foundations.md) (Foundations & read-only Audit, closed).

Second milestone of the Game Data Manager: the first half of the maintenance flow,

```
JSON / Manual entry → Draft → Validate → Preview
```

**without writing anything**. A Draft shows exactly what an Apply would store, and nothing applies
it: `catalogue.sqlite`, its revision, the package baseline, the media, the stats registry and
`user-data.sqlite` are never written by anything in this milestone (tested byte for byte).

## 1. The Draft (`application::draft`)

```
Draft {
  kind:          ninja_definition | equipment_set_definition | accessory_set_definition
  mode:          CREATE | EDIT | DUPLICATE
  target_id?:    EDIT: the definition replaced · DUPLICATE: the definition copied
  base_revision: the catalogue_revision the Draft was made on
  document:      the complete JSON text of the definition — the ONLY source of truth
  origin:        MANUAL | IMPORT_JSON | IMPORT_ENVELOPE (+ origin_label: the file name)
  import_issues: what the import itself found (unsupported envelope parts, ID already used)
}
```

- **The document is the source of truth.** It is never rebuilt from domain types (which would add
  schema-refused nulls and drop nothing but reorder fields) nor from form fields. The form is a
  partial editor: each control reads one path of the document and writes that path back
  (`frontend/src/draftDocument.ts` `getAt`/`setAt`, which keep every other key and its position).
  Unknown fields (`extra`), evidence (`documented_mechanics_json`), notes, awakenings, complex
  effects survive any number of form edits.
- **Memory only.** A Draft lives in the frontend (`GameDataSession`, held by `App` so it survives
  navigating to other views) and travels to Rust to be evaluated. It is not persisted: closing the
  application discards it.
- Constructors (pure, over the stored catalogue read without validation):
  - `new_draft(kind)`: a minimal valid document with a free custom ID (section 4). Equipment: the
    eight pieces (three weapons, one per weapon kind, and one per other slot). Accessories: the
    eight pieces with their canonical families and the four pair bonuses on the canonical pairs.
  - `edit_draft(id)`: the stored text **verbatim**.
  - `duplicate_draft(id)`: the stored text with new identities (section 4) and the name
    `"<name> (Copy)"`; one-pass rewrite of whole JSON strings, so field order and layout are kept.
  - `import_draft(text, label, as_edit)` (section 3).
  - `rebase_draft(draft)`: the same document on the current revision.

## 2. `base_revision` and stale Drafts

Every Draft carries the revision it was made on. `evaluate` compares it with the stored revision:
different ⇒ `stale`, status **STALE_REVISION** (only errors rank higher), never presented as ready.
The Draft screen explains it ("made on revision r4, catalogue now at r5") and offers **Validate on
the current revision** (rebase: document kept, validated again) and, for an Edit, **Reload from
the catalogue** (discard changes). Nothing is merged automatically. This is the optimistic lock the
future Apply enforces (`base_revision == catalogue_revision`). In this milestone nothing writes, so a
Draft only becomes stale if the catalogue changes outside the application (tests simulate it).

## 3. Import JSON

Import is always **Import → Draft**, never Import → catalogue: read, parse, determine the kind,
create a Draft, validate it, fill the UI.

Accepted:

- **A. The simple canonical document**: one definition exactly as the catalogue stores it (what the
  intake package's `content/*.json` contain, what an AI can produce from the schema). Kept verbatim.
- **B. The versioned envelope** (contract prepared):

  ```json
  { "format": "unlimited-ninja/entry", "version": "1", "kind": "ninja_definition",
    "entry": { …the canonical document… }, "assets": [], "registry_additions": [] }
  ```

  `entry` is kept as its exact text (`serde_json::RawValue`). Non-empty `assets` →
  `IMPORT_ASSETS_NOT_SUPPORTED`, non-empty `registry_additions` →
  `IMPORT_REGISTRY_ADDITIONS_NOT_SUPPORTED` (warnings: ignored, nothing added; a stat or status the
  entry needs and the registry lacks stays an error), unknown envelope fields →
  `IMPORT_ENVELOPE_FIELD_IGNORED`. No update packs.

Refused (no Draft, the reason shown): `IMPORT_JSON_INVALID` (syntax, with line/column),
`IMPORT_NOT_A_DOCUMENT`, `IMPORT_KIND_UNKNOWN`, `IMPORT_ENVELOPE_INVALID`, `IMPORT_FORMAT_UNKNOWN`,
`IMPORT_VERSION_UNSUPPORTED`, `IMPORT_ENTRY_MISSING`, `IMPORT_KIND_MISMATCH`. Valid JSON of a known
kind that the schema refuses **is** a Draft (status Invalid), to be fixed in the JSON editor.

An imported document whose ID already exists is a CREATE with `IMPORT_ID_EXISTS` (info) and
`DRAFT_ID_IN_USE` (error); the Draft screen offers **Import as an edit of the existing definition**
(`as_edit`), which makes it an EDIT of that definition (then its diff shows what the import would
change).

UI: paste into a textarea and/or choose a `.json` file (`<input type=file>`, read in memory by the
webview; no native file picker, nothing copied).

## 4. IDs

Custom content uses the kind prefix plus a `custom` segment, the form every ID convention and
listing already accepts (docs/39 §6 `ID_CONVENTION`) and that no package uses:
`ninja:custom:<slug>`, `equipment_set:custom:<slug>`, `equipment_piece:custom:<slug>_<slot>`,
`accessory_piece:custom:<slug>_<slot>`, `skill:custom:<slug>:<n>`, `normal_attack:custom:<slug>:<n>`,
`effect:custom:<slug>:<n>`. Proposals are unique against every content, piece, skill and effect ID of
the catalogue (`_2`, `_3`… otherwise).

- **CREATE / DUPLICATE**: the ID stays editable until Apply. `DRAFT_ID_IN_USE` (error) when the
  content ID is taken; `ENTITY_ID_DUPLICATE` (error, from the Audit) when a piece ID is;
  `DRAFT_ID_NOT_CUSTOM` (warning) for content/piece IDs without the custom segment;
  `DRAFT_INTERNAL_ID_IN_USE` (warning) for a skill or effect ID another definition uses (e.g. an AI
  copy of an existing Ninja).
- **DUPLICATE** remaps the content ID, every piece ID, skill/normal-attack ID and effect ID (each
  distinct old ID to one new ID: an effect repeated across stage variants stays one effect; a
  `PATCH_SKILL` naming the skill follows it; a target naming the definition itself follows it).
  Character groups and awakening effect-group IDs are shared meanings, kept. Media links are not
  copied (the copy's images are pending). Tested on all 185 package definitions.
- **EDIT**: identities are immutable and the form shows them read-only. Errors if a Draft changes
  them anyway (e.g. in JSON): `DRAFT_ID_IMMUTABLE`, `DRAFT_PIECE_ID_IMMUTABLE`,
  `DRAFT_PIECE_SLOT_IMMUTABLE` (loadouts place pieces by slot), `DRAFT_STAGE_IMMUTABLE` (a set's
  source/variant stage or a Ninja's awakening stage removed or renamed), `DRAFT_KIND_MISMATCH`.
  Adding stages, pieces' stats, bonuses or effects is allowed.

## 5. Validation (two levels, `ValidationIssue`)

`evaluate(draft, env)` (pure; `env` = stored catalogue, package baseline, seed, media roots, user-data
references):

1. **Individual**: JSON syntax (`DRAFT_JSON_INVALID`, `DRAFT_NOT_A_DOCUMENT`), kind/ID, then
   `content_issues` — exactly what `parse_content` (and so the store) accepts, with every schema
   error located (`CONTENT_SCHEMA` + JSON pointer, `CONTENT_ACTION_INVALID`,
   `CONTENT_VARIANTS_INVALID`…).
2. **In context** (when 1 passes): the M1 `audit()` over an **overlay** `StoredCatalogue` in memory
   (the stored documents with the Draft substituted for an Edit, appended for a Create/Duplicate;
   a definition holding a taken ID is left out so its findings do not pollute the Draft's), filtered
   to the Draft's own definition and pieces. This reuses every check: unknown stat/status
   (`CONTENT_REFERENCE_INVALID`), duplicate entity IDs, slot/family/pair/weapon-kind invariants,
   bonus stages and thresholds, awakening resolution, vocabulary warnings, dangling targets, effect
   ID duplicates, ID convention, release date, missing portrait/piece images, display texts,
   editorial notes, provenance (`CONTENT_LOCALLY_MODIFIED`: the Edit would make it differ from its
   package). Media probes are limited to the Draft's own files (header bytes). Whatever makes the
   whole overlay refuse without being attributed to the Draft → `DRAFT_CATALOGUE_INVALID`.

Status, in this order: **INVALID** (any error) > **STALE_REVISION** > **NO_CHANGES** (an Edit that
means what is stored) > **HAS_WARNINGS** > **READY**. Errors block Ready; warnings and info never do.
The frontend adds "Not validated" while the document differs from the evaluated one.

## 6. Canonical round-trip (the docs/39 §9 TODO, resolved)

Definition: **two documents are the same definition exactly when their canonical forms are equal**,
the canonical form being `canonical_document(parse_content(text))` — the rule package updates and
provenance already compare with. Consequences:

- formatting, field order, a `null` where the schema allows absence, and the empty defaults serde
  writes or omits (`include_self: false`, `roles: []`, `variants: []`) are never changes; any value
  that means something is (numbers are compared as numbers: `60` = `60.0`);
- `compare_documents(before, after)` returns `no_changes`, `identical_text`, `canonical` and the
  field-by-field `entries` (JSON pointer, ADDED/REMOVED/CHANGED, before, after). Documents that do
  not validate are compared raw (`null` = absent) and flagged.

And the TODO itself: a Draft never serializes domain types to produce its document (the stored or
imported text is kept; the form writes paths into it; Create writes a literal template; Duplicate
rewrites strings in the text), so it never writes the three schema-accepted nulls
(`cap_policy`, `ADD_IMMUNITY.value`, `weapon_kind`) nor reorders anything. Minimal text changes: an
untouched Edit is the stored text byte for byte; the first form edit re-prints the document with
2-space indentation in its own field order (semantically identical except the edited path).

Tested on **all 196 real definitions** (185 package + 11 seed): the stored text, a re-printed copy
with other formatting, and the canonical form itself are all `no_changes`; an Edit opened and
validated in the desktop is "No changes".

## 7. Preview

`DraftEvaluation` carries:

- **Change**: CREATE → "New definition <id>"; DUPLICATE → "New definition <id>, based on <source>";
  EDIT → "No changes" or the table of changed fields (path, before, after). The canonical before/after
  documents and **the exact text an Apply would store** (`stored_document`) are included.
- **Visual preview**: `desktop::catalogue_detail` (the Library's own detail, `DetailDto`) over an
  `InMemoryCatalogue` built from the overlay — the Draft, never the stored entity. The frontend
  renders it with the Library's view (`EntityDetailView`, extracted from `App.tsx`; Ninja facts,
  prose, effects; set pieces, bonuses, variants), labelled "Draft preview — not applied". Absent when
  the Draft does not validate.
- **Media**: per entity of the Draft, each linked image (role, asset, path, PRESENT/FILE_MISSING) and
  the expected ones not linked (Ninja PORTRAIT, piece ITEM_IMAGE) as **pending**. No staging.

## 8. Impact

For an Edit: what already refers to the definition (its content ID and its pieces' IDs), counted from
the saved data (`user_data_references`: Collections, Saved Ninja Builds, Saved Equipment/Accessory
Loadouts, Formations — each record's selections serialized and searched for those IDs) and from other
definitions (e.g. `target.character_ids`). Shown as "Referenced by: N Collections · N Saved Ninja
Builds · …" with the names. Informative only: identities and stages cannot change in a Draft, so these
references keep resolving. A new definition has no references. Unreadable user data is reported, not
fatal.

## 9. UI (Tools → Manage Game Data)

Tabs **Audit | Ninjas | Equipment | Accessories**. The Audit is unchanged (it is the default tab and
still runs when the tool opens). Each catalogue tab: search by name/ID, list, and for the selected
entry **View** (opens the entry read-only in its Library list, the navigation the Audit's "Open in
Library" uses; the tool keeps its tab, selection and any open Draft), **Edit Draft**, **Duplicate
Draft**; plus **New Draft**
and **Import JSON**. No Apply, Delete, Archive, Restore, Export or Import Update Pack exists.

The Draft screen: header (mode · kind, name, ID, "Made on revision N", edited/copied/imported from),
status, **Validate**, **Close Draft** (asks "Discard this Draft?" when the document changed), the
notice that Drafts are not applied, the stale banner, and the panels:

- **Form** (section 10);
- **JSON**: the complete document in a textarea; syntax errors are shown while typing and the Draft
  keeps its last valid version until the text parses again; **Format JSON**; no editor dependency;
- **Validation**: errors, warnings and info with code, location and message; the tab shows
  `(errors/warnings)`;
- **Preview**: change, impact, images, visual preview, stored document.

Validation runs when a Draft opens, on **Validate**, and when Validation/Preview is shown after a
change. An evaluation takes about 1.3 s in a debug build on the 185-definition catalogue.

## 10. Form fields (partial editor; everything else via JSON)

- **Ninja**: ID (Create/Duplicate only), name, role, combat type, gender, rating, release year/month,
  character groups, base attributes (value/growth ×4, add/remove), biography, talent name and original
  text, each skill's name and original text, effects of the talent, skills and normal attack.
- **Equipment**: ID, name, source stage (read-only for an existing stage); a **stage selector**
  (source stage + variants; **Add stage** creates a variant that starts with a COPY of the source
  stats, said explicitly); per piece: ID and slot (read-only when existing in an Edit), weapon kind,
  stats at the selected stage (stat from the registry + value; add/remove; record stats for a piece a
  variant lacks); bonuses at the stage: required pieces, source text, display text, effects;
  add/remove bonus.
- **Accessories**: as Equipment, with piece name and attribute family; pair bonuses (family; the
  pair's two slots follow the family's canonical pair), full set bonus (add/remove, required pieces,
  texts, effects).

### Effects

Visual editing only for **static, structurally simple** effects: `trigger ALWAYS`, `IMMEDIATE`,
`WHILE_SOURCE_ACTIVE`, no conditions, no chance, target `selection ALL` with only side, include
self and roles, and actions all `MODIFY_STAT` (stat from the registry, operation, value, stacking
rule, cap policy) or `ADD_IMMUNITY` (mechanic from the reviewed vocabulary + registry, optional
value), plus calculation support and the effect's source text. Add/remove actions and effects
(**Add static effect** creates a custom effect ID). Every other effect (dynamic triggers,
`PATCH_SKILL`, conditions, `APPLY_STATUS`/`DEAL_DAMAGE`…, character/group targets, timed lifetimes,
unknown fields) is shown **read-only** with the reasons ("Advanced effect (trigger ON_SKILL, …)"),
kept exactly as it is, and editable in JSON. Awakening operations are JSON-only. No prose parser.

The stats/status registry is not editable; an unknown stat or status is an error, never added.

## 11. Commands (Tauri, all read-only)

`new_game_data_draft(kind)`, `edit_game_data_draft(id)`, `duplicate_game_data_draft(id)`,
`import_game_data_draft(text, label, as_edit)` → `{draft | issues}`, `rebase_game_data_draft(draft)`,
`evaluate_game_data_draft(draft)`, `get_game_data_vocabulary()`. They read the stored catalogue
(`stored_catalogue`), the baseline, the seed, media headers and user data; none uses the write path
(`GeneratorState::write_catalogue` stays unexposed).

## 12. Safety

- Rust (Tauri): `drafts_never_write_the_catalogue_the_user_data_or_the_media` runs import, form-like
  edit, validate, preview, Edit/Duplicate/New of every kind, a stale Draft and its rebase through the
  command paths on an isolated profile: `catalogue.sqlite` and `user-data.sqlite` byte-identical, the
  profile's file list unchanged, revision still 1, no `assets` folder created.
- Desktop smoke "Game Data Manager Drafts (Import JSON, edit, validate, preview, cancel) write
  nothing": the AI flow end to end on a fresh profile with real IPC, then the files are compared byte
  for byte, the Audit still shows `+r1` and the Library still shows the original Ninja only.
- Frontend: every command sent by the Draft tests belongs to the read-only list; no button named
  Apply/Delete/Archive/Restore/Save/Export exists in any panel.

## 13. Limitations

- Drafts are in memory only (lost when the application closes); one Draft at a time.
- A stale Draft only arises when the catalogue changes outside the running application (nothing
  writes in it yet).
- The form does not cover awakenings, normal-attack fields other than effects, editorial notes,
  `catalog_source`/`franchise`/`notes`/`catalogue_identity`, effect lifetimes/conditions/targets
  beyond side/include self/roles; they are kept and editable in JSON.
- Removing a stage or a piece is not offered by the form (and is an error in an Edit).
- The first form edit re-prints the whole document (2-space indentation): same meaning, different
  text (the Preview's diff is semantic).
- Impact counts references by ID; it does not judge whether a reference would still resolve after
  the change (identities cannot change, so they do).
- Media: shown and checked, never staged (no file picker, no copy, no hashing, no writes to `assets`).

## 14. Deferred (next milestones)

*Item 1 (Apply, Backup/Restore, Archive, runtime write) and item 3 (asset staging) are implemented by
[docs/41](41-game-data-manager-apply.md) (awaiting the user's manual test).*

1. **Apply + Backup/Restore + Archive + runtime write** (next): optimistic lock on `base_revision`,
   `backup_with_reason("apply")`, one transaction through `write_catalogue` run by
   `GeneratorState::write_catalogue`, frontend cache refresh, "Enable data editing", backup list and
   restore, Archive/Restore (migration 004), hard delete of custom content.
2. Complete manual editing (awakenings, advanced effects on the closed vocabulary), Export JSON.
3. Asset staging/selection (file picker, copy, hashing, `<data>/assets`).
4. Later: stats/status registry updates, update packs, local/upstream conflict resolution, change
   history, asset GC, online sync. No prose/AI parser.

### Distribution TODO (unchanged, NOT solved)

A new public installation must start with the complete official catalogue without any manual CLI
step (today a first run installs the 11-definition seed).

## 15. Files

- Rust: `crates/application/src/draft.rs` (new), `crates/application/src/lib.rs`,
  `crates/application/Cargo.toml` (`serde_json` feature `raw_value`), `src-tauri/src/game_data.rs`,
  `src-tauri/src/lib.rs`.
- Frontend: `DraftEditor.tsx`, `DraftForm.tsx`, `draftDocument.ts`, `EntityDetailView.tsx` (extracted
  from `App.tsx`), `GameDataManager.tsx`, `gameDataApi.ts`, `i18n/gameData.ts`, `App.tsx`, `style.css`.
- Tests: `crates/application/tests/drafts.rs` (19), `src-tauri/src/game_data.rs` (safety test),
  `frontend/src/draftDocument.test.ts`, `frontend/src/GameDataDrafts.test.tsx`,
  `frontend/src/GameDataManager.test.tsx` (guard updated: Edit/Import exist now, no write action
  does), smoke in `tools/desktop-smoke.mjs`.

## 16. Validation

- Rust `cargo test --workspace --no-fail-fast`: **829 passed, 0 failed, 21 ignored** (809 / 21 before):
  19 new in `crates/application/tests/drafts.rs`, 1 new safety test in `src-tauri/src/game_data.rs`.
- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check`: clean.
- Frontend `npm test`: **534 passed** (516 before); TypeScript, Prettier (`format:check`) and
  `npm run build`: clean.
- DEBUG build (`npm run tauri -- build --debug --no-bundle`); `npm run test:desktop`: **23/23** (new:
  "Game Data Manager Drafts (Import JSON, edit, validate, preview, cancel) write nothing");
  `tools/ninja-generator-ui-smoke.mjs` and `tools/ninja-sort-ui-smoke.mjs`: passed.
- `git diff --check`: clean. No test opens the real profile (isolated temp profiles only).
