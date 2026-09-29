# Milestone 5C.1 — Contextual Builder Previews

Implemented 2026-09-29 on top of the closed M5C (`d5c4001`, documentation fix `d7753e0`). **Accepted by the user after visual review and formally closed 2026-09-29** by the commit `feat(builder): close M5C.1 contextual builder previews`. Design and rules: [ADR-024](adr/ADR-024-contextual-builder-previews.md).

## Delivered

- Library preview (Equipment and Accessories): catalogue data independent of the build, with an in-preview stage choice, piece stats, the set's recorded bonuses at that stage, `display_text` and `source_text`/editorial notes through "Original source".
- Current Loadout preview: piece contribution and Rust-resolved states, progress, effective stage, real and potential bonuses. Equipment explains the inspected piece's set only; Accessories explain the piece's pair and its set's 8-piece bonus.
- States `ACTIVE` (green), `INCOMPLETE` (amber), `BLOCKED` (red), `UNAVAILABLE` (grey), always with an icon and text. Potential bonuses are dashed amber and labelled; active bonuses are solid green.
- Shared components: `PiecePreview.tsx` (`LibraryPreview`, `LoadoutPreview`, `StatusBadge`), `DetailsPopover` (extended), `LoadoutSlotCard` (optional preview). The Catalogue's popover system is reused, not duplicated.
- Rust: `PreviewState`, `EquipmentPiecePreview`/`ThresholdPreview`, `AccessoryPiecePreview`/`PairProgress`/`FullSetProgress` in the engine; `application::preview` DTOs (`PiecePreviewDto`, `BonusProgressDto`, `SetPreviewDto`); `previews` on both build DTOs; `sets` on both options DTOs; `pair_family` on accessory options. All additive; no content, pack, schema or SQL change.

## Semantics chosen where the request left room (accepted in the visual review)

- Potential bonus stage = the inspected piece's own stage (the request's single-R1-piece example), never an inferred build stage.
- An accessory pair with an empty partner slot is `INCOMPLETE`; with a partner from another set it is `BLOCKED` (`2/2`).
- The 8-piece bonus of a set is `BLOCKED` as soon as any piece of another set is equipped (it needs all eight slots from one set), `INCOMPLETE` while every equipped piece is of that set and fewer than eight.
- Equipment previews use `Set n/6` and per-threshold `min(n, threshold)/threshold`.
- Equipment preview titles read `Set Piece` (for example `Iron Will Kunai`); stat values keep the existing unformatted numbers.

## Verified behaviour

Rust (`crates/application/tests/builder_previews.rs`, 13 tests): accessory 1/2 incomplete with labelled potential; 2/2 same set active at the shared stage; R1 + BASE active at BASE with the limiting piece named and the R1 bonus never shown as active; different sets blocked with no bonus; 5/8, 8/8 homogeneous BASE/R1 and 7 R1 + 1 BASE active at BASE; other sets blocking the 8-piece; Senju `UNSPECIFIED` never BASE; no potential when nothing is recorded; catalogue previews free of any build state; equipment 1/2/4/6 progress, mixed R2/R1/BASE exactly as Active Bonuses, only the inspected set explained, potential at the piece's stage, and `UNAVAILABLE` for an unrecorded threshold; potential contributions absent from the ledger.

Frontend (`BuilderPreviews.test.tsx`, 16 tests): Equipment and Accessory Library previews and their stage switch, build independence, placeholder and image as triggers, unrecorded stage, hover, pin, replace pin, Escape, outside click, no flicker into the panel, keyboard focus, Loadout states rendered exactly from the DTO (a one-piece build with an `ACTIVE` DTO renders `ACTIVE`, proving React does not recompute), blocked/unavailable text and icon, stale preview notice, empty slots without trigger, one popover across Library and Loadout.

## Validation (2026-09-29)

128 Rust tests (115 + 13), 67 frontend tests (51 + 16), five Python reference cases (run_one), six real desktop tests (a new case drives hover, pin, Escape and the Library/Loadout states through WebView2/IPC/SQLite for both builders; SQLite bytes unchanged), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier and TypeScript/Vite build, Tauri debug and optimized release builds (`target/debug/` and `target/release/unlimited-ninja-desktop.exe`). Release check (closure): the release was launched from an unrelated working directory in an isolated profile (`USERPROFILE`, `LOCALAPPDATA` and `APPDATA` redirected under ignored `target/release-iso/`), so the real user database was never opened. `get_runtime_paths` confirmed the isolated database and the release's sibling `assets`. Through real WebView2/IPC it exercised the Library preview with its stage switch, the incomplete, mixed-stage active and blocked Accessory Loadout previews, pin, pin replacement and Escape, a 7 R1 + 1 BASE full set (`8/8 · BASE`), Senju's eight images and its `Stage not recorded` preview, and the Equipment set preview (`Iron Will · 2/6` without any Izanami text); no page errors. The isolated database was byte-identical after builder use, and the real database (SHA-256 `0F4C285A...`) and profile directory listing were identical before and after. Screenshots `M5C1-*.png` (library preview, loadout incomplete, mixed-stage active, blocked, equipment loadout, equipment library) were inspected under ignored `target/desktop-smoke-*/`.

## Checked in the visual review

Confirmed by the user: popover size and position near the viewport edges (it can cover the trigger's slot card), scroll inside long previews, the amber dashed potential block versus the green active block, `BLOCKED` on the 8-piece when another set is present, narrow-width behaviour, and keyboard focus.

## Possible future refinement (not implemented)

Equipment Current Loadout: an optional **Set preview / Build preview** switch (inspected piece's set versus every bonus active in the whole build). Deferred by the user until after more use of the application; no toggle was added and the accepted behaviour is unchanged. See ADR-024.
