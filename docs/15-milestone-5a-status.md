# Milestone 5A — Catalogue Seed Expansion

Implemented, accepted and formally closed 2026-09-28. User-authorized extraction and corrections are the source of the new fixtures. See ADR-020.

## Catalogue

Nine definitions: existing Natsu, Nezuko, Shodai, Yin-Yang BASE/R2, Senju (stage still UNSPECIFIED), plus Izanami BASE/R1/R2, Iron Will BASE/R2, Radiance BASE and Guren BASE. Iron Will R1 is absent. No new piece assets are registered; placeholders are intentional.

Izanami piece values: BASE 77000 / Power 770000; R1/R2 82000 / Power 820000. The 2-piece Avoid Injury progression is 20/25/30%; 4-piece Weaken Enemy Attack is 30/31/33%; validated 6-piece Attack is 21/22/22%. Source errors remain in source_text with editorial notes. The old duplicate R1 image is not used as R2 evidence.

Iron Will piece values: BASE 75500 / Power 755000; R2 83500 / Power 835000. Crit Damage remains distinct from Crit Rate. Strong State grants both confirmed +20% modifiers, with random ally including self.

Radiance attributes: 62500 / Power 625000. Final Damage and CC Resistance are normalized without losing source wording. The full set stores 240% normal Strategy damage after the skill, targeting one enemy with lowest absolute current HP.

Guren attributes: 57500 / Power 575000. Water selectors include the wearer only when Water. Group chance is once per activation. After-attacked reactions wait for the complete attack and require survival. Upwind ALL ENEMIES is wording-based evidence, documented separately. Unnamed Defense and Damage Rate buffs are cleansable.

## Contracts and compatibility

Separate literal source, normalized display, canonical effects and editorial provenance. Overview/popovers show display with expandable original evidence. Technical includes the status registry. Registry compositions include confirmed defaults, explicit overrides, immunity/protection/removal semantics and aliases. Static evaluator does not execute them.

New stats: Ignore Defense, Crit Damage, Healing Rate; Crit Resistance and Final Damage Received support the supplied status compositions. Exact legacy CC Resistance ID consolidates into control_resistance. Final Damage alias is definitive. See ADR-020 for persistence and archive upgrades to pack 0.4.0.

## Validation

- 75 Rust tests pass (including the seven M5A contract tests and the 0.3.0 backup/upgrade/custom-preservation test).
- 25 frontend tests pass, including display/source/provenance and popover evidence.
- Five Python reference cases pass via run_one without regenerating the report. The historical report only migrates the confirmed CC Resistance ID; numeric expectations are unchanged.
- cargo fmt --check and workspace/all-target Clippy with -D warnings pass; Clippy includes the Tauri crate.
- Frontend format check and TypeScript/Vite build pass.
- Tauri debug and release --no-bundle builds pass.
- Three real desktop tests pass with isolated SQLite/WebView2, now exercising all four new sets, Izanami stages and original evidence. Izanami screenshot inspected.
- The final alias-only refinement is covered by Rust checks and the regenerated release; it does not change interaction behavior.

 Coverage includes corrected source/display/action values, stage availability, complete snapshots, typed damage, status aliases/defaults/overrides/removal, group chance and survival timing, legacy stat compatibility, frontend original-evidence interaction, SQLite backup/reopen and custom catalogue preservation.

## Remaining limits

New scenario-dependent actions are marked PARTIAL; no scenario actions are executed. Unknown equal-HP tie breaking, other unconfirmed timing and future chance wording are not invented. Forbid Fury is a retained legacy identity without a confirmed mechanic profile/removal. New set images are absent. M4.1 Explorer-context acceptance is now complete; see its report for native evidence. No builders, optimizer or scenario evaluator were added.

## Git

Branch: `feat/milestone-1-rust-core`. One coherent closure commit, `feat(catalogue): close M4.1 and M5A with expanded seeds and native acceptance`, includes catalogue refinement, M5A, regression tests and the acceptance reports. These changes share DTO/schema/UI/repair files; no artificial split or history rewrite was attempted. Resolve the commit hash through Git. Runtime SQLite files, backups, screenshots and build products are excluded. Archived reference JSON packs are intentional test/repair fixtures.

## Final acceptance — 2026-09-28

The user approved the implementation visually. Native release checks through Explorer verified Izanami BASE/R1/R2, Iron Will BASE/R2 (R1 absent), Radiance/Guren BASE, and Yin-Yang/Senju regressions. Variant selection updates recorded piece stats and bonuses. Overview, piece/Set Details popovers, normalized display, expandable Original source and Izanami editorial correction were inspected, together with Structured Effects and Technical. Replacing a pinned equipment piece left one popup; navigation dismissed it.

The actual Explorer launch, close/reopen and physical SQLite/resource diagnostics complete M4.1 acceptance as well. Existing assets render and absent new-set images remain placeholders. No runtime import was forced.

Acceptance found one presentation defect: React rendered `0` for a source-only bonus with an empty editorial notes array. The condition is now explicitly boolean, with a regression asserting exact source-only output and no empty disclosure. After this frontend-only correction: 25 frontend tests, frontend formatting, TypeScript/Vite and optimized Tauri build passed. The initial build caught a missing `rows` field in the new test fixture; it was corrected before the successful build. esbuild required the same outside-sandbox execution documented previously. Rust/Python suites were not rerun because their code/data were unchanged since the passing results above. The regenerated release was opened again through Explorer: Senju assets and all source-only bonus sections render without the stray zero. Final diff/commit hygiene was checked. No next milestone started.
