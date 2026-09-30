# ADR-029 — Saved Ninja Builds: "Save Ninja" in the Ninja Builder (M6.1, small adjustment)

Status: **accepted and closed 2026-09-30** together with M6. It is the one capability ADR-028 left open ("Saved Ninja Builds"), delivered as the smallest change that follows the existing Saved Loadout pattern. No optimization, combat or architecture change.

## Decision

The Ninja Builder gets an explicit **Save Ninja** action and a **Saved Ninjas** drawer. A **Saved Ninja Build** is a user-owned **copy** of the whole `ManualNinjaBuild` draft:

```text
SavedNinjaBuild { id, name, created_at, updated_at, build: ManualNinjaBuild }
ManualNinjaBuild { profile: { character_id, nature, awakening_stage }, equipment, accessories }
```

It is user data. It lives in `user-data.sqlite` (ADR-027), never in the catalogue: saving a Ninja never modifies the Ninja's definition, the Equipment/Accessory definitions it refers to, the pack (0.6.0) or `data/`. Only what the user configured is stored, **by value**: the Ninja id, Nature, awakening stage and each occupied slot's `set_id`, `piece_id` and `stage`. Nothing derived from the catalogue is stored (no name, stat, bonus, image, result or status).

## Reuse, not a parallel system

Everything follows ADR-027 and reuses its pieces:

| Concern | Saved Loadouts (M5E) | Saved Ninja Builds (M6.1) |
| --- | --- | --- |
| Storage file, connection, `migrate` history | `user-data.sqlite`, `user_migrations` | the same; **migration 002** added (001 stays immutable) |
| Name rules | `normalize_name` (trimmed, non-empty, ≤ 80, may repeat) | the same function |
| Identity / timestamps | opaque `INTEGER AUTOINCREMENT`, RFC 3339 UTC, `format_rfc3339` | the same; own id type `SavedNinjaBuildId` |
| Operations | list, get, create, rename, update from current, duplicate, delete, apply | the same eight (`apply` is `load`) |
| Copy semantics | copy-on-apply, no live link | copy-on-load, no live link |
| Validation | `check_*_selection` via `SavedKind::describe` | the same `describe` for both loadouts, plus the Ninja and awakening checks |
| Weapon rule | — | one engine function, `ninja_build::check_weapon`, now also used by `evaluate_ninja_build` |
| UI | `SavedLoadouts.tsx`, `DrawerFrame`, dialogs, card menu | `SavedNinjaBuilds.tsx`; dialogs, `DrawerFrame` and the card menu were extracted to `SavedDialogs.tsx` and are shared |
| Errors | `UserDataError` → command codes | new variants `BuildNotFound`, `InvalidBuild`, `BuildNeedsAttention` → `NOT_FOUND`, `INVALID_BUILD`, `NEEDS_ATTENTION` |

The repository contract `SavedNinjaBuildRepository` uses `_build`-suffixed methods so that `SqliteUserData` and `InMemoryUserData` implement both contracts without ambiguity, and an in-memory implementation exists for the application tests; a test checks that both implementations agree.

## Schema (user migration 002)

`saved_ninja_builds` (`id`, `name`, `created_at`, `updated_at`, `character_id`, `nature` with a CHECK on the six Natures, `awakening_stage`), `saved_ninja_build_equipment_slots` and `saved_ninja_build_accessory_slots` (`build_id`, `slot`, `set_id`, `piece_id`, `stage`, primary key `(build_id, slot)`, `ON DELETE CASCADE` to its own build only). Slot names are checked per kind. As in 001, selections are normalized rows, a partial loadout simply has fewer rows, and the database enforces one piece per slot.

There is **no foreign key to the catalogue and none to `saved_equipment_loadouts`/`saved_accessory_loadouts`**. A Saved Ninja Build is a copy (ADR-027 "Ninja Builds copy on apply"): editing or deleting a Saved Loadout never changes it and deleting it never changes a Saved Loadout. A test pins the only foreign keys (slot → its own build).

An existing M5E database is upgraded in place by applying migration 002; its loadouts are untouched (tested from a database created exactly as M5E left it).

## What is saved

The Ninja (one, mandatory), its Nature, its awakening stage, and the current Equipment and Accessories selections, partial or complete. A Ninja alone is a valid save (partial builds are valid, ADR-028). The session tab and the editors' search/filter state are view state, not configuration, and are not saved.

## Save, update, load

- **Save Ninja** always creates a NEW saved build from the current draft after an explicit name (no autosave, no memory of which saved build the draft came from). It is disabled until a Ninja is selected.
- **Update from current** explicitly replaces the stored build with the draft (confirmed); the name and `created_at` stay, `updated_at` moves. **Rename** changes `updated_at`. **Duplicate** creates a new identity (`<name> (copy)`). **Delete** is confirmed and removes the build and its slot rows only.
- **Load** copies the stored build over the whole Ninja Builder draft (Ninja, Nature, Awakening, Equipment, Accessories); the open tab stays. It asks for confirmation only when a different Ninja Build is being edited; with no Ninja selected or an identical draft it does not. The restored draft is an ordinary `ManualNinjaBuild` for the existing `evaluate_ninja_build`: there is no second calculation path and no result is persisted.

## Validation of a saved build

Rust checks every stored reference against the current catalogue each time builds are listed, read or loaded, with the functions the Ninja Builder uses: the Ninja exists (`UNKNOWN_NINJA`), the awakening stage is one of its stages (`AWAKENING_UNAVAILABLE`), each selection is reproducible (`UNKNOWN_SET`, `UNKNOWN_PIECE`, `SLOT_MISMATCH`, `WEAPON_KIND_MISMATCH`, `STAGE_UNAVAILABLE`, `STATS_UNAVAILABLE`) and the weapon fits the Ninja (`INCOMPATIBLE_WEAPON`).

- **Save and Update refuse** a build the current catalogue cannot reproduce (`INVALID_BUILD`); they never store what could not be loaded. A weapon the Ninja cannot use is **not** a reference problem: that draft is legitimately reachable (ADR-028), so it is saved as it is.
- A stored build with a missing reference is kept **exactly as stored**, listed and inspectable with its choices and the concrete causes, flagged `NEEDS_ATTENTION`, and **Load is blocked** (in the UI and in Rust). It never falls back (no awakening → BASE, no other piece, no other Ninja), never loads partially and never rewrites the stored data. Rename, Duplicate and Delete keep working. It recovers by itself if the catalogue gains the reference again (tested).
- A build whose **only** problem is an incompatible weapon can be loaded: the draft is reproduced exactly and the Ninja Builder reports the same `Needs attention` issue there. It is never corrected and the saved build is never modified.

## Commands and DTOs

Eight commands: `list_saved_ninja_builds(query)`, `get_saved_ninja_build`, `create_saved_ninja_build(name, build)`, `rename_saved_ninja_build`, `update_saved_ninja_build(id, build)`, `duplicate_saved_ninja_build`, `delete_saved_ninja_build` and `load_saved_ninja_build` (returns the stored `ManualNinjaBuild`). Each write is one explicit user action and one transaction; list, get and load never write. `SavedNinjaBuildDto` carries the identity, name, timestamps, `status`, `can_apply`, `issues`, the Ninja as the catalogue describes it now (name, portrait, role, combat type; absent if unknown) next to the stored Nature and awakening with their labels, and for each loadout `equipped/total/complete`, slots with their issues and the summary lines computed by Rust. React derives nothing from a label. Search matches the build name and the Ninja's name.

## What it is not

No new optimization, comparison, ranking, recommendation, simulation or final stat; no Formation or second Ninja; no tags, folders, versions, sharing, import/export, cloud sync, repair editor or automatic backup of `user-data.sqlite`; no link between saved builds and Saved Loadouts; no pack change, no catalogue migration, no `data/`/`schemas/`/`assets/` change.
