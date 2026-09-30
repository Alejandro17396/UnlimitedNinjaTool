# Milestone 6 — Ninja Builder

Implemented 2026-09-30 on top of M5E (`c0f4e47`), pack 0.6.0 unchanged. **Accepted by the user after visual review and formally closed 2026-09-30** (commit `feat(builder): close M6 Ninja Builder with Saved Ninja Builds`). Design and rules: [ADR-028](adr/ADR-028-ninja-builder.md). A small follow-up requested after the first implementation, **Save Ninja** (Saved Ninja Builds), is described in the last section and in [ADR-029](adr/ADR-029-saved-ninja-builds.md).

## What it is

The first composed builder, around exactly one Ninja:

```text
Ninja  +  Equipment  +  Accessories
```

The user selects a Ninja, sets its Nature and Awakening, configures Equipment and Accessories (by hand or by applying Saved Loadouts, in two alternative tabs) and reads the evaluation Rust can justify today: registered attributes, static contributions, active bonuses, the ledger with provenance, the effects that need more context and the reason, and validation issues. The Ninja Build is a temporary session draft.

## What it is not

Not a Formation/Main Character builder, not a second Ninja, not an optimizer, recommender or simulator, not a ScenarioEvaluator, and not a source of final stats. No Final Physical/Strategy Attack, Speed or HP exists anywhere in it; attribute-to-stat formulas, Growth, flat/percentage order and cross-source caps remain unknown. No new data, content, asset or pack. (The original M6 also added no table or migration; the Save Ninja follow-up adds one user-data migration, see the last section.)

## Concepts

- `ManualNinjaBuild { profile: ProfileNinja, equipment, accessories }`. `ProfileNinja { character_id, nature, awakening_stage }` already existed and is reused (it gained `PartialEq`/`Eq` and `deny_unknown_fields`). `BASE` is no awakening; Nature `NONE` is a real value. A Ninja is mandatory: the initial state is `No Ninja selected`.
- The Ninja Build has its **own** drafts, separate from the standalone Equipment/Accessory Builders. Saved Loadouts are the copying bridge. See "Session ownership".
- **Valid / Needs attention** is a structured status with concrete issues. **Partial** (3/6, 4/8, only a Ninja) is valid and not an issue.

## Engine (`crates/engine`)

- `ninja_build.rs`: `ninja_actor` (the one construction of the Ninja's `Actor`), `evaluate_ninja` (resolve + `evaluate_static` with provenance), `evaluate_ninja_build` (composition), `ContributionSource`, `NinjaProvenance`, `ComposedContribution`, `ComposedConditional`, `BuildIssue`, `WeaponMismatch`.
- `lib.rs`: `available_awakening_stages`, `weapon_compatibility`/`WeaponCompatibility` (used by `evaluate_static` and by the Ninja Build), `NinjaAbility` and `RemovedGroup`, `ResolvedNinja.effect_origins`/`removed_groups`, and `relabel_formation_context` (`NO_TARGETS` on a non-`SELF` side becomes `FORMATION_CONTEXT_REQUIRED`).
- `equipment_build.rs`/`accessory_build.rs`: `evaluate_*_build_for(..., wearer: Option<&Actor>)` (the existing functions call it with `None`), `Wearer { actor, bound }` for `grant_effects`, `summarize_entries`, and `BuildContribution.shared_scope` (serialized only when true, so the standalone output is unchanged).
- `domain`: `ManualNinjaBuild`, `ALL` on every enumeration.

## Application (`crates/application/src/ninja_build.rs`) and commands

- `ninja_options` → `NinjaOptionsDto`: typed role/combat type, rating, the four registered attributes with growth, the valid awakening stages (`No awakening`, `Awakening 1`...), the six Natures and one weapon rule per kind.
- `resolved_ninja` → `ResolvedNinjaDto`: the talent effects in force grouped by origin (`Talent`, `Talent Awakening AW2 · <group>`), Normal Attack and Skills as recorded, removed groups and the number of preserved, unapplied `PATCH_SKILL` operations.
- `evaluate_build` → `NinjaBuildDto` (see ADR-028). It reuses `equipment_build::build_dto` / `accessory_build::build_dto` (the standalone presentation, now split from its evaluation) for the Equipment and Accessory parts, so both builders read the same engine result the same way.
- `list_ninjas` (`SummaryDto`) gained `role_code`, `combat_type_code`, `rating` and `awakening_stages`; the display labels stay. The fields do not appear for sets.
- Tauri: `get_ninja_options`, `get_resolved_ninja`, `evaluate_ninja_build`: read-only, like the other builder commands. The application now has 25 builder/saved commands.

## Session ownership and navigation

`App.tsx` holds `NinjaSession` (profile or `null`, Equipment and Accessory drafts, active tab) beside the standalone drafts. It survives navigating to Ninjas/Equipment/Evaluator and back, including the open tab; it does not survive a restart and is never written to `user-data.sqlite` by itself (a desktop test checks that an unsaved build leaves `saved_ninja_builds` empty). Only the explicit **Save Ninja** action copies it there. Sidebar: `Ninja Builder` is the first entry under Builders; the top bar shows `Temporary build`.

## Interface

- **Empty state**: `No Ninja selected` and `Select Ninja`.
- **Selector drawer**: search by name, Role and Combat type filters (typed codes), portrait, role, combat type and rating, pages of eight, Escape/focus handling shared with the other drawers.
- **Card**: portrait, name, role · combat type · rating, Force/Chakra/Agility/Power with growth, `Change Ninja`, `Ninja details`, the Nature selector (with a line saying whether any effect of this Ninja selects by Nature) and the Awakening selector (only this Ninja's stages; an unavailable stage is shown as `AW9 (unavailable)`, not hidden).
- **Details drawer**: `In force: <awakening>` (resolved by Rust) and `Catalogue data` (the catalogue's own `PlayerDetail`).
- **Issues banner**: `Needs attention · n issues` with the concrete messages, above the editors, only when there are issues.
- **Tabs `Equipment 3/6 | Accessories 2/8`**: one editor visible at a time. Each editor is the standalone Library + Current Loadout (+ Advanced Filters, pair states, contextual previews) with `Saved loadouts`, `Save current` and `Clear All` in its toolbar; there is no second results panel inside them.
- **Results** (`Ninja Build results`): Overview, Static Contributions, Conditional / Requires Context, Detailed Ledger, Technical.
- Responsive: the card reflows to two columns below 1050px and one below 700px; no horizontal overflow was found at 1500, 640 and 420px in the real app.

## Weapons

Manual selection: an incompatible weapon is visible, labelled `Incompatible` with its reason, and cannot be added or replaced. Indirect paths (changing the Ninja, applying a Saved Equipment Loadout for another kind of Ninja): the draft is kept exactly and the build is `Needs attention` (`Scroll is incompatible with this Taijutsu Ninja`); the slot and the ledger rows of that piece are marked; nothing is deleted, replaced or corrected, and the Saved Loadout is not modified.

## Overview, Static Contributions and what is listed

- **Overview**: status; the Ninja (identity, Nature, Awakening) with a table `Attribute | Registered | Growth | Static contributions` (the registered value and the contributions to the same stat are side by side, never added); Equipment (`n / 6 · Partial|Complete`, set summary, active bonuses with stage); Accessories (`n / 8`, the four pairs and the 8-piece bonus with state and stage); static contributions, immunities and `Final values not calculated` (the stats the ledger touches and why).
- **Static Contributions**: the Static Summary over every source (only compatible operation/stacking/cap groups), each row expandable to the contributions that form it.
- **Conditional / Requires Context**: grouped by Ninja, Equipment and Accessories; every effect with its reasons (`code`, category, explanation), support, timing and structured rows: triggers, chance, random/ranked/limited selection, non-static timing, formation-dependent targets, Normal Attack and Skill actions, partial/unsupported support.
- **Detailed Ledger**: every contribution with `Origin`, stat, contribution, operation, source, cap, stacking and scope; a flagged piece is marked `Needs attention`.

## Verified (2026-09-30)

- Rust (279 in total, `--no-fail-fast`; 244 before M6): `crates/engine/tests/ninja_build.rs` (18: actor, awakening stages, resolution origins and removed groups, the weapon rule, single-Ninja semantics and formation reasons, Normal Attack and trigger contexts, Nature only through Nature selectors, Ninja provenance, Equipment/Accessory joining the Ninja with their own provenance, composed totals equal to one `evaluate_static` run, Static Summary never mixing flat/percent, partial loadouts, compatible/incompatible weapons for every combat type, unavailable awakening, switching Ninja without coercion, no stage fallback, standalone builders unchanged, a synthetic set proving how a real wearer resolves Nature/combat-type/ally/enemy selectors), `crates/application/tests/ninja_build.rs` (16: typed list, options, resolved effects, valid/partial builds, incompatible weapon, switching Ninja, stale references per slot, unavailable awakening, provenance, parity with the standalone DTOs, attributes beside contributions, conditional reasons, Nature, stable serialization and draft wire form, read-only catalogue) and one desktop-crate test (Ninja commands read the catalogue and create no user data).
- Frontend (178; 148 before M6, all unchanged and passing): `NinjaBuilder.test.tsx` (30): empty state, selector search/filters/pages/Escape, compact card, Nature and Awakening selectors and their honesty note, unavailable awakening, details drawer, changing Ninja (loadouts kept, Nature/Awakening reset), one editor visible at a time with both sub-loadouts, search and pages and applied Advanced Filters preserved, no new evaluation on tab change, tab counts, manual Equipment/Accessory selection, weapon blocked/labelled, weapon kept and flagged after a Ninja change and corrected by hand, Saved Equipment/Accessory apply touching only its draft (incompatible preset kept and flagged, nothing written), Save current saving only the sub-loadout, composed views (Overview without sums, Static, Context, Ledger with origins, Technical), partial builds, navigating away and back, and separation from the standalone drafts.
- Desktop (`tools/desktop-smoke.mjs`, ten tests, real WebView2/IPC/SQLite, isolated data directory): the new one makes a Kunai and a Power pair as Saved Loadouts in the standalone builders, selects Natsu through the selector, sets Fire and Awakening 2, checks that a Kunai cannot be added, equips a Scroll, Armor and Headband, equips Senju Headband and Necklace, switches tabs and finds both intact, reads the Overview/Static/Context/Ledger, applies the Kunai loadout (Needs attention, nothing corrected), corrects it, applies the Accessory loadout (Accessories only), changes to Shodai (Nature/Awakening reset, Scroll flagged), corrects it, leaves the builder and returns, finds the standalone drafts untouched, verifies `catalogue.sqlite` unchanged and no ninja table in `user-data.sqlite`, restarts and finds `No Ninja selected`.
- `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier, TypeScript and Vite build, five Python reference cases (run through `run_one`), Tauri debug build. No optimized release was built or launched for M6 and the user's real profile was not opened.
- Screenshots (ignored `target/desktop-smoke-*/`): `M6-ninja-overview.png`, `M6-ninja-needs-attention.png`.

## Decisions taken where the request left room

- `ProfileNinja` is reused with `character_id`; no rename.
- Effects that select this Ninja apply to it even if they also aim at others (`shared_scope`), and equipment/accessory effects follow the same rule inside a Ninja Build; otherwise `FORMATION_CONTEXT_REQUIRED`. This is what makes Nature meaningful (Nezuko's and Natsu's awakening selectors) without inventing actors.
- A part with an unreproducible selection is not evaluated (`evaluated: false`) and the other part still is; an incompatible weapon is evaluated as chosen, flagged and reported.
- `list_ninjas` is tolerant: a Ninja with an awakening label the engine does not know lists without stages and fails only when selected.
- Awakening stages: `BASE` plus recorded talent awakenings; skill awakenings add none and are not applied (unchanged behavior).
- The issue list sits above the editors, not inside Overview, so it is visible while editing.
- A warning, not an issue, when the combat type is unknown.

## Limits

- Single Ninja. Allies, enemies, positions, groups and the Main Character are not modeled; effects that need them say `FORMATION_CONTEXT_REQUIRED`.
- The unsaved draft is lost on restart; Save Ninja is the way to keep a configuration.
- Only English resources. Skill awakenings and `PATCH_SKILL` are preserved, not executed.
- Attribute-to-stat formulas, Growth, flat/percentage order and cross-source caps stay open questions ([04](04-open-questions.md)); the composed totals are contribution groups, not stats.

## Save Ninja (Saved Ninja Builds, small follow-up to M6)

Requested after the first M6 implementation, before acceptance, and closed together with M6. The Ninja Builder can now keep the configuration it is editing. Design and rules: [ADR-029](adr/ADR-029-saved-ninja-builds.md).

- **What is saved:** a copy of the whole draft (`ManualNinjaBuild`): the Ninja, its Nature and awakening, and the current Equipment and Accessories selections (partial or complete). By value, in `user-data.sqlite`, through user **migration 002** (`saved_ninja_builds` plus one slot table per loadout; no foreign key to the catalogue or to Saved Loadouts). The Ninja's definition, the pieces' definitions, the pack and `data/` are never modified.
- **Reuse:** the same rules, identity/timestamp conventions, errors, copy semantics and UI as Saved Loadouts. The dialogs, drawer frame and card menu moved to `SavedDialogs.tsx` and are shared; `SavedNinjaBuilds.tsx` is the Ninja drawer. One engine function, `ninja_build::check_weapon`, now serves both `evaluate_ninja_build` and the validation of a saved build. Nothing is a parallel system.
- **UI:** a toolbar above the Ninja card with **Saved Ninjas** (always enabled, so a saved Ninja can be loaded from the empty state) and **Save Ninja** (disabled until a Ninja is selected). Save asks for a name; the drawer lists each saved Ninja (portrait, name, role and combat type, Nature and Awakening, Equipment and Accessories counts and summaries, issues) with Load and a More menu (Rename, Update from current, Duplicate, Delete, confirmed where it replaces or removes something). Load asks before replacing a different Ninja Build and restores Ninja, Nature, Awakening, Equipment and Accessories (the open tab stays).
- **Validation:** Rust checks the stored Ninja, awakening, pieces and weapon against the current catalogue. Saving or updating refuses references the catalogue cannot reproduce; an incompatible weapon is saved as it is (that draft is legitimate). A stored build with a missing reference is kept exactly, flagged `Needs attention` with its causes, and cannot be loaded; a build whose only problem is an incompatible weapon can be loaded and the builder reports it. Nothing falls back or is rewritten.
- **Commands:** `list/get/create/rename/update/duplicate/delete_saved_ninja_build` and `load_saved_ninja_build` (errors `INVALID_BUILD`, `NOT_FOUND`, `NEEDS_ATTENTION`). Listing, getting and loading never write.
- **Verified 2026-09-30:** 301 Rust tests (22 new: 11 application, 9 persistence including an in-place upgrade from an M5E database and a check that both repositories agree, 2 desktop crate), 191 frontend tests (13 new), five Python cases, 11 real desktop tests (the new one saves, changes the draft, loads it back, updates, duplicates, restarts, loads and deletes through real WebView2/IPC/SQLite and checks `catalogue.sqlite` byte-identical and no Saved Loadout created), `cargo fmt --check`, Clippy `-D warnings`, Prettier, TypeScript/Vite build and the Tauri debug build. No release build; the user's real profile was not opened. Screenshot: ignored `target/desktop-smoke-*/M6-1-saved-ninjas.png`.
- **Not included:** anything beyond saving and restoring a single-Ninja configuration: no comparison, optimization, ranking, simulation, final stats, Formation, tags/folders/versions, sharing, import/export, repair editor or automatic backup of `user-data.sqlite`.

## Closure (2026-09-30)

The user reviewed M6 and the Save Ninja follow-up, accepted the behavior as it is and asked to close M6 without adding functionality.

- **Final checks:** 301 Rust tests, 191 frontend tests, five Python reference cases, eleven real desktop tests (debug executable, isolated data directories), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier, TypeScript and Vite build, Tauri debug build and Tauri optimized release build (compiles; same sources).
- **Release smoke not done:** the optimized executable does not honor `UNLIMITED_NINJA_TEST_DATA_DIR` (a debug-build facility). A first attempt with `USERPROFILE`/`LOCALAPPDATA`/`APPDATA` redirected never exposed the WebView2 debugging port; a second, without redirection, started the release against the default profile for under a second before the test failed on a missing file in its test directory. Nothing was written: the real `catalogue.sqlite` and `user-data.sqlite` keep their earlier modification times (the user's own debug instance was running against that profile, so a hash could not be taken). Do not repeat this: a release smoke needs a profile redirection that is proven safe first.
- **Scope check:** the closure diff touches no `data/`, `schemas/`, `assets/` or fixtures; the pack stays 0.6.0. The Python reference evaluator rewrites the tracked `data/tests/reference-test-report.json` when run; it was restored.
- **Explicitly outside M6 (debt):**
  - Improvements to the Ninja selector and its advanced filters (implemented afterwards as M7, accepted and closed 2026-09-30: [24](24-milestone-7-status.md); at the closure of M6 the selector had search, Role and Combat type filters and pages of eight).
  - Formation Builder, Main Character, more than one Ninja, group membership of the Ninja.
  - Attribute-to-stat formulas, Growth, flat/percentage order and cross-source caps (so no final stats), skill awakenings and `PATCH_SKILL` execution.
  - Automatic backup, export or repair editor for `user-data.sqlite`; a runtime smoke of the optimized release (above).
  - A brief moment after choosing a Ninja, while its weapon rules load, in which an incompatible weapon could be added; Rust flags it anyway.
  - A `list_ninjas` row whose awakening label the engine does not know is listed without stages and fails only when selected.
