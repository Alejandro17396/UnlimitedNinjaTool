# Catalogue refinement — Equipment and Accessories

Implemented 2026-09-28 for the user-requested scope. No builder milestone started. See ADR-019 for the compatible schema and upgrade decisions.

## Delivered

- Yin-Yang BASE/R2 selector synchronizes piece stats, original 2/4/6-piece bonus prose and Structured Effects. BASE is the initial player view. Top-level source snapshot remains R2 for existing calculation fixtures.
- BASE records 78,500 piece stats / 785,000 Power; R2 records 86,500 / 865,000. Damage Rate for 2-piece is 20% / 30%, Final DMG for 4-piece 10% / 20%, and Damage Rate for 6-piece 15% / 20%. Other supplied effects match between stages.
- Senju retains its eight images and Force/Chakra/Agility/Power grouping. Pair and full-set originals are transcribed separately; full-set text is not duplicated per piece.
- Human bonus text is independent from structured effects, with an explicit missing-original fallback. Ninja prose is unchanged.
- Self, All allies except self, All enemies and 3 random enemies are readable. Role/nature/other constraints remain visible. The existing engine target behavior is covered by regressions.
- ItemDetailsPopover supports hover, focus, click, Escape and outside dismissal. Escape suppresses immediate hover reopening; scrolling the catalogue closes the detached popup. Equipment piece popovers show their name, stage, stats and complete original 2/4/6-piece bonus text; one Set Details access beside the selector displays the complete selected-stage set bonuses. Accessories show their required pair and full-set bonus. A shared controller keeps at most one visible card: pinned takes priority over hover and pinning another replaces it. Changing variant/view or unmounting a trigger removes stale portals.
- Technical retains internal source values and includes variants. Registered images remain bound by stable IDs; Yin-Yang still uses image placeholders.
- Reference pack 0.3.0 upgrades exact archived reference packs with backup; custom content is preserved. No SQL schema migration.

## Missing data and remaining acceptance

No Yin-Yang R1 values, no registered Yin-Yang piece images, no confirmed Senju progression stage, and no additional Senju stage snapshots. No extrapolation or invented values. Scenario events remain descriptive/unresolved as appropriate; no scenario engine or final HUD formulas added.

Catalogue refinement is accepted by the user and closed with M5A on 2026-09-28. Native Explorer launch/close/reopen completed M4.1 acceptance; see the M4.1 and M5A reports. The checks below record this refinement phase; the M5A report contains later validation and the final source-only bonus rendering correction.

## Validation

- 67 Rust tests pass, including all previous 58. New coverage: variant DTOs, unknown/duplicate/missing data, synthetic future R1/accessory stages, source-text independence, target semantics/formatting, BASE/R2 engine totals and safe 0.2.0 upgrade/reopen/backup/custom preservation.
- 22 frontend tests pass, including the previous 21. Coverage: switching variants across Overview/Structured/Technical, keyboard/mouse popovers, exact pair membership, fallbacks, rapid hover replacement, pinned precedence, complete Equipment bonus text with single-popover replacement, Set Details, and cleanup on unmount.
- Five inherited Python cases pass via `run_one`, without rewriting the tracked reference report.
- cargo check -p unlimited-ninja-desktop, cargo fmt --check and workspace/all-target Clippy with -D warnings pass.
- Frontend Prettier, TypeScript and Vite build pass.
- Tauri debug and optimized release builds (--no-bundle) pass. Release executable: target/release/unlimited-ninja-desktop.exe with sibling assets directory.
- Three real Windows executable/WebView2 tests pass with isolated SQLite and unrelated working directory, including media/reopen, BASE/R2 values/prose/structured rows, item popovers and existing failure cases.
- Native screenshots inspected: correct dark-theme popover, eight Senju images, variant selector and preserved piece layout. Artifacts stay under ignored target/desktop-smoke-*.
- esbuild needed execution outside the restricted sandbox to read the Vite configuration; validation succeeded there. No project workaround or dependency change was needed.
