# ADR-043 — Apply is the one runtime write: planned purely, backed up, one locked transaction; archive is stored state; images are staged and content-addressed

Date: 2026-10-06. Status: accepted and closed 2026-10-06 (see
[docs/41](../41-game-data-manager-apply.md)).

## Context

The Game Data Manager could prepare, validate and preview Drafts (ADR-042) but nothing applied
them. This milestone is the first time the UI changes the runtime catalogue, so it must be
impossible to write partially, to overwrite a newer catalogue silently, to lose the previous state,
or to serve results of an older catalogue afterwards. It also needs reversible removal (Archive),
a restricted hard delete, a way back to the original version and to an earlier backup, and images
chosen by the user.

## Decisions

1. **One write sequence for every operation** (Apply of Create/Edit/Duplicate/Restore original,
   Archive, Unarchive, Delete, Restore backup), run under `GeneratorState::write_catalogue`:
   pure plan → install staged images → mandatory labelled backup → one IMMEDIATE transaction
   (`write_runtime`) → retention → invalidation. A plan is either a structured refusal or the
   complete catalogue to store, validated as a whole.
2. **Optimistic lock, twice, never merged**: `base_revision` (Drafts) / `expected_revision`
   (Archive, Delete, Restore) must equal `catalogue_revision` in the plan and again inside the
   transaction. Stale → refused with "Catalogue changed since this Draft was created.
   Revalidate/rebase before applying."
3. **Apply re-runs the Preview's evaluation** (`draft::evaluate`) and stores exactly the Preview's
   overlay (`draft::draft_overlay`); errors block, warnings need the user's confirmation, an Edit
   without changes is refused; new definitions go at the end, edits stay in place.
4. **Invalidate only when the revision moved**: `SharedSnapshot::write` compares the revision
   before and after; a refused or rolled-back write keeps the shared snapshot and every session.
5. **Provenance stays derived** (ADR-041 §5; custom keeps the code `LOCAL`, shown as "Custom");
   **archive and `modified_at` are stored** in catalogue migration 004
   (`catalogue_content_state`), without a foreign key, kept for the IDs that remain on every write.
   `archived` counts for the revision; timestamps do not.
6. **Archive = out of listings and pools, still resolvable**: snapshots keep archived contents and
   name them; listing/pool commands use the active view (`CatalogueSnapshot::active`,
   `ActiveCatalogue`, `SharedSnapshot::get_active`), resolution commands the whole catalogue. A
   Collection member that names archived content is kept and reported `ARCHIVED`.
7. **Delete only unreferenced custom content**; package/seed content is archived. References
   (saved data, other definitions) are shown first and block the delete.
8. **Restore original = an EDIT Draft built from the package baseline (or the seed)**, including its
   image links; offered only when such an original exists and differs; never invented.
9. **Backups**: `<data>/backups/catalogue-before-<reason>-r<rev>-<UTC time>-<unique>.sqlite` + JSON
   sidecar; retention keeps the 10 newest + the newest of each of the 7 most recent days with one,
   never the newest, never the protected ones, never data-folder backups. **Restore backup** first
   backs up the current state, restores a migrated, validated temporary copy with SQLite's backup
   API and makes it the next revision (never an older number). `user-data.sqlite` is never part of
   any of this.
10. **Images**: native picker from Rust only (`tauri-plugin-dialog` 2.7.0, no webview permission);
    staging checks a regular file ≤ 64 MiB, detects the type by signature, names it by SHA-256 and
    registers nothing; Apply copies staged files to `<data>/assets/user/<sha256>.<ext>` before the
    transaction (`asset:user:<sha256>`), never overwriting bytes; the staging folder is emptied at
    start-up.
11. **Frontend refresh from the write's answer** (no Tauri event, no capability file): the App drops
    its cached catalogue lists and Generator results; views read again when shown.
12. **"Enable data editing"** is a per-profile UI preference (off by default, first activation
    confirmed), not catalogue data and not an authorization.

## Consequences

- Every effective write is exactly one new revision with one backup before it; a failure changes
  nothing (orphaned image files at most).
- The previous state is always recoverable from the Backups tab; the original version of package or
  seed content from Restore original.
- Older builds cannot open a catalogue migrated to 004 (as with every catalogue migration).
- Export JSON, update packs, asset GC, per-entity history and the complete-catalogue distribution
  remain open.
