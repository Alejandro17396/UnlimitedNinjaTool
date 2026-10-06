# ADR-041 — The effective catalogue has a monotonic revision; runtime writes go through one invalidating path; the Game Data Manager starts read-only

Date: 2026-10-06. Status: accepted and closed 2026-10-06 (see
[docs/39](../39-game-data-manager-foundations.md)).

## Context

The catalogue was treated as immutable after start-up: `SharedSnapshot` cached it forever, `DesktopState`
only lent `&SqliteCatalogue`, and Generator sessions and Maximum answers identified "the same catalogue"
by `pack_id@pack_version`. A future in-app editor (Game Data Manager) changes the catalogue without
changing its package version, so that identity would serve stale sessions and results. Validation
returned strings only, so an audit or a draft could not report structured, located problems.

## Decisions

1. **`catalogue_revision`** (catalogue migration 003): a monotonic integer of distinct stored catalogue
   states, kept in its own single-row table. 0 = nothing stored; a catalogue present at migration time
   is 1. `write_catalogue` increments it, in the same transaction, exactly when the stored rows change;
   triggers refuse lowering or removing it. Never a timestamp. `pack_id`/`pack_version` keep naming the
   base package.
2. **Identity = base pack + version + revision** (`CatalogueIdentity`, `pack@version+rN`). The revision
   travels on `CatalogueSnapshot` but is not serialized (the serialized snapshot stays the content that
   package baselines compare). Generator session keys and Maximum answers use the identity.
3. **One runtime write path, not exposed yet.** `GeneratorState::write_catalogue` → `SharedSnapshot::write`
   → `DesktopState::with_mut`: the write runs under the snapshot's lock (lock order snapshot → catalogue,
   as reads), the snapshot is dropped, and every Generator slot is invalidated at the new revision. A
   slot then refuses to publish or serve any session of an older revision (`CATALOGUE_CHANGED`). No
   command writes catalogue content in this version.
4. **`ValidationIssue`** is the common contract (severity, stable code, scope, entity, Library entry,
   JSON pointer, message). Existing validators are adapted, not rewritten: `content_issues` accepts
   exactly what `parse_content` accepts; `ValidatedCatalogue::new` is split into reusable checks with
   identical messages. Only errors block; new quality rules are warnings and the content schema is not
   hardened.
5. **Provenance is derived** (package baseline / seed / local, locally modified) and nothing new is
   persisted. The archived marker is deferred to the Archive milestone (migration 004), where its writer
   and the listings/pools that must respect it are built together.
6. **The Game Data Manager starts as a read-only Audit** (Tools → Manage Game Data): a pure use case over
   the stored catalogue read without validation, media headers by registered path only, and user-data
   descriptions. No Fix/Edit/Delete/Archive/Apply, and no "Enable data editing" toggle until a write
   exists.
7. **Backups are named by reason and revision** (`backup_with_reason`), the step every Apply will take
   before its transaction; package installation and the legacy repair use it. No retention or restore yet.
8. **Canonical JSON** (`canonical_value`/`canonical_document`, formerly the private `interchange()`) is
   public for comparisons and future drafts; its known differences from stored text (empty defaults and
   three schema-accepted optional nulls) are pinned by tests and left unchanged here, because package
   updates write with it.

## Consequences

- Same base + same revision ⇒ same catalogue; any write that changes it makes every earlier session and
  identity-bearing result distinguishable and unservable.
- The first write milestone only has to call `GeneratorState::write_catalogue` with a backup taken
  first, and refresh the frontend's cached lists.
- A fresh installation still starts with the 11-definition seed: a public distribution must ship the
  complete official catalogue (recorded requirement, not solved here).
