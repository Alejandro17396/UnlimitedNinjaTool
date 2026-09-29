# Milestone 5B — Manual Equipment Builder v1

Implemented 2026-09-28, UX revised 2026-09-29; **accepted by the user and formally closed 2026-09-29**. Baseline: `0014717` (M4.1/M5A closure). See [ADR-021](adr/ADR-021-manual-equipment-builder.md).

## Delivered

- Six temporary slots, one Weapon choice (Kunai/Shuriken/Scroll), plus Armor, Headband, Cloak, Boots and Belt. Incomplete loadouts evaluate while editing.
- Existing Yin-Yang BASE/R2, Izanami BASE/R1/R2 and Iron Will BASE/R2. Only recorded options are returned. Iron Will R1 and Yin-Yang R1 remain absent.
- Rust validates set/piece/slot/stage and independently selects the highest qualifying stage for each cumulative 2/4/6 bonus. Existing static action/threshold helpers are reused.
- Application DTOs carry selected pieces, active bonuses with display/source/editorial notes, safe static summary, detailed ledger and granted conditional effects with support/timing. Technical retains the complete engine result and provenance.
- Static summary groups only compatible stat/operation/stacking/cap entries; no flat-plus-percent conversion, cap application or Ninja HUD formula. Scenario effects never alter the static summary.
- Equipment Builder navigation with a catalogue-first flow (UX revision 1, 2026-09-29): a searchable, filterable, paged Equipment Library lists one entry per real piece (set + piece kind; BASE/R1/R2 are variants, not entries); Add places it directly when a single stage is recorded, otherwise a small inline stage chooser offers only recorded stages; Replace overwrites an occupied slot, so there is never a second weapon. Current Loadout keeps the six real slots as compact cards with a stage selector (re-evaluates immediately) and Remove; Clear All resets. Results moved to tabs (Active Bonuses, Static Summary, Conditional Effects, Detailed Ledger, Technical) that keep table/disclosure state. Reusable presentation components: CatalogueLibrary/StagePicker, LoadoutSlotCard, Tabs, useEvaluation. Layout revision 2 (2026-09-29): full-width vertical flow Equipment Library -> Current Loadout (three columns wide, two mid-width, one narrow; row-major Weapon Armor Headband / Cloak Boots Belt) -> result tabs. Library shows `LIBRARY_PAGE_SIZE` (6, two columns) pieces per page. Library and Loadout are independently collapsible (manual, expanded by default; the body stays mounted so search, filters, page, equipment and stages are untouched and nothing is re-evaluated) and their headings keep a summary (`24 results`, `6 / 6 equipped`). Static Summary rows expand to the ledger contributions Rust aggregated for them (via `raw.summary[i].ledger_indices` into the existing ledger; nothing recomputed in React); Detailed Ledger remains the global audit. Builder strings moved to i18n/en.ts (`t`/`tf`). Still Rust, DTOs and the engine unchanged. Session draft survives navigation, not app restart. Late IPC responses cannot overwrite newer selections; errors offer Retry.
- No content/schema-pack or SQL migration. Commands read the existing catalogue; no build is written to SQLite.

## Verified loadouts

| Equipped Izanami stages | 2-piece | 4-piece | 6-piece |
| --- | --- | --- | --- |
| 2 R2 + 4 BASE | R2 | BASE | BASE |
| 4 R2 + 2 BASE | R2 | R2 | BASE |
| 2 R2 + 2 R1 + 2 BASE | R2 | R1 | BASE |
| 6 R2 | R2 | R2 | R2 |

Also covered: 4 Izanami + 2 Iron Will; 2 Yin-Yang + 2 Izanami + 2 Iron Will; single piece; empty build; all three weapon alternatives; missing Iron Will R1; malformed slot/ID; source correction; cap and multiplier separation; no fabricated actor context.

Full Izanami R2 with Kunai produces Physical Attack +82000 flat, Physical Defense +164000 flat, Agility +60000 flat, and Attack +42 percentage points as separate contributions. Its 50% Physical Pierce action remains granted/conditional, not a static contribution. Iron Will Strong State is likewise retained without execution.

## Validation

- 86 Rust tests pass (75 baseline + 11 builder cases).
- 38 frontend tests pass (25 baseline + 13 builder tests after the UX revisions, adding collapse/expand state retention and Static Summary breakdown: search/filter/paging, direct Add and stage chooser, recorded stages only, Replace and weapon exclusivity, Remove, stage change after equipping, Clear All, re-evaluation, tab content and state retention, stale results/Retry, session persistence). The four real desktop tests were rerun against the new flow.
- All five Python reference cases pass via run_one; tracked report unchanged.
- cargo fmt --check, workspace/all-target Clippy with -D warnings, and workspace/Tauri cargo check pass.
- Frontend format and TypeScript/Vite build pass.
- Tauri debug --no-bundle build passes.
- Four real desktop tests pass: the three prior regressions and a new Equipment Builder case through real IPC/SQLite. It verifies case C, Scroll replacement, missing R1, original evidence, Clear All and unchanged SQLite bytes. The mixed-progression screenshot was inspected. Outputs remain under ignored target/.
- Tauri optimized release --no-bundle build passes. Closure check (2026-09-29): the release executable was launched from an unrelated working directory and driven through real WebView2/IPC against the user database. Media loaded from the sibling assets directory; the Equipment Library listed 24 pieces; mixed progression, Static Summary totals and breakdown, conditional effects, Replace, collapse/expand and Clear All worked; no page errors; the user SQLite file was byte-identical afterwards. Release: `target/release/unlimited-ninja-desktop.exe`.

Initial frontend test failures were selector assumptions: broad Equipment matching also found the new builder navigation, and generic group queries included details elements. Queries were narrowed; all tests pass without weakening behavior assertions.

## Deferred / acceptance

Accepted by the user on 2026-09-29 after visual review of the final layout (full-width vertical flow, collapsible Library/Loadout, tabbed results); the layout is kept as is. Closed by the commit `feat(builder): close M5B manual Equipment Builder`. No next builder has begun. Missing equipment images use placeholders. Unbound actor-dependent effects remain unresolved; scenario actions remain PARTIAL where declared. Final formulas, future stage families, Ninja compatibility and scenario rank/timing questions remain deferred as described in ADR-021.
