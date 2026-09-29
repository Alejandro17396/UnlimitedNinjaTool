# Milestone 5C — Manual Accessory Builder v1

Implemented 2026-09-29 on top of `3eadc21`; **accepted by the user after visual review and formally closed 2026-09-29** by the commit `feat(builder): close M5C manual Accessory Builder`. Design and rules: [ADR-023](adr/ADR-023-manual-accessory-builder.md). It follows the M5B pattern ([M5B report](16-milestone-5b-status.md), [ADR-021](adr/ADR-021-manual-equipment-builder.md)).

## Delivered

- Eight temporary slots (Headband, Necklace, Pendant, Amulet, Bangle, Bracelet, Gloves, Ring). Each selection carries set, piece and stage. Incomplete loadouts evaluate while editing.
- Recorded options only: Senju (`UNSPECIFIED`), Radiance (BASE), Guren (BASE), Izanami (BASE, R1) — 32 pieces, 40 piece/stage combinations. No R2 is offered for Izanami.
- Rust validates set, piece, slot and stage, then resolves the four pairs and the 8-piece bonus: same set required, stage bounded by the lowest-stage required piece, `UNSPECIFIED` matched exactly and never treated as BASE.
- The DTO reports the state of Force, Chakra, Agility, Power and 8-piece: active, set, effective stage, chosen bonus with `source_text`/`display_text`/editorial notes, or the reason it is inactive (missing pieces, different sets, no bonus recorded).
- Same five result views as M5B; static summary with provenance breakdown, no caps or flat/percent conversion, conditional effects granted but not executed. `PER_ACTIVATION` (Guren) and `PER_TARGET` (Izanami Bond/Strong) are shown as before.
- UI: Accessory Library → Current Loadout (four pair blocks, 2 x 2 on desktop, each showing family, slots, pieces, stage controls and the pair's status; the 8-piece status below) → tabbed results. Sidebar entry "Accessory Builder"; session draft survives navigation, not restart.
- No content, schema, pack (still 0.5.0) or SQL migration change; commands are read-only.
- Refactors kept behaviour: `choose_pair_bonus` (from `evaluate_static`), `grant_effects`/`unbound_wearer`/`progression_order` (from the Equipment build), `map_build`/`support_of` (application), `BuildResults.tsx` (frontend).

## Verified scenarios (Rust)

| Loadout (Izanami unless stated) | Result |
| --- | --- |
| Headband BASE + Necklace BASE | Force pair BASE |
| Headband R1 + Necklace R1 | Force pair R1 |
| Headband R1 + Necklace BASE (either order) | Force pair BASE; piece stats keep their own stage |
| Izanami Headband + Radiance Necklace | no Force pair (`DIFFERENT_SETS`) |
| 8 BASE / 8 R1 | 8-piece BASE / R1 |
| 7 R1 + 1 BASE | 8-piece BASE; the three pairs without the BASE piece stay R1 |
| 8 Senju `UNSPECIFIED` | all pairs and the 8-piece at `UNSPECIFIED`, never BASE |
| Senju with BASE, Radiance with `UNSPECIFIED`, Izanami with R2 | rejected |
| Synthetic R2 stage (test only) | same rule: R2/R1 gives R1, 5 R2 + 3 R1 gives R1, 8 R2 gives R2 |

Also covered: wrong slot, unknown set/piece, piece of another set, Equipment id, malformed loadout JSON (unknown slot, duplicate key, extra field), empty build, unchanged catalogue snapshot, ledger provenance (`Izanami BASE Force pair`, `Izanami R1 8-piece bonus`, `Senju (stage not recorded) Force pair`), traceable summary, no fabricated actor context, non-canonical pair bonus error.

## Validation (2026-09-29)

- 115 Rust tests (101 previous + 14 in `crates/application/tests/accessory_build.rs`); all Equipment, static evaluator, presentation and repair tests unchanged and passing.
- 51 frontend tests (40 + 11 in `AccessoryBuilder.test.tsx`; the Equipment navigation test no longer asserts that the Accessory entry is absent).
- Five Python reference cases pass through `run_one`; the tracked report is untouched.
- Five real desktop tests pass (a new Accessory case drives real WebView2/IPC/SQLite: mixed stages, different-set pair, 7 R1 + 1 BASE, summary total, per-target chance, stage change re-resolving the 8-piece, collapse, Senju, Clear All, unchanged SQLite bytes). Screenshots `M5C-*.png` were inspected under ignored `target/`.
- `cargo fmt --check`, warning-free workspace/all-target Clippy, frontend Prettier and TypeScript/Vite build pass; Tauri debug and optimized release builds pass. Release check (closure): the optimized `target/release/unlimited-ninja-desktop.exe` was launched from an unrelated working directory in an isolated profile (`USERPROFILE`, `LOCALAPPDATA` and `APPDATA` redirected under ignored `target/release-iso/`; `dirs::data_local_dir()` honours this, checked with a probe), so the real user database was never opened. `get_runtime_paths` confirmed the isolated database and the release's sibling `assets`. Through real WebView2/IPC it exercised the Accessory Builder (32-piece library, R1 + BASE pair giving BASE, different-set pair inactive, 7 R1 + 1 BASE giving the BASE 8-piece, Static Summary Power +1390000, per-target chance, stage change re-resolving the 8-piece to R1, Senju 8-piece with its eight images loaded from the sibling assets, Clear All) and, as a regression, the Equipment Builder mixed progression; no page errors. Senju has eight distinct registered images; the smoke check observed nine loaded `<img>` elements only because one Senju image was shown at the same time in Current Loadout and in the Library card. The pack still has 11 assets (8 Senju + 3 Natsu) and M5C did not modify assets. The isolated database was byte-identical after builder use, and the real database (SHA-256) and profile directory listing were identical before and after.

## Pending / not in scope

Accepted 2026-09-29; the truncated "Stage not r…" label on the disabled stage selector of single-stage pieces was reviewed and accepted as a cosmetic detail. Missing images use placeholders (Senju keeps its eight registered images). Equipment + Accessory combination, Ninja/Formation context, saved builds, optimizer and advanced semantic filters remain later phases in that order, none started.
