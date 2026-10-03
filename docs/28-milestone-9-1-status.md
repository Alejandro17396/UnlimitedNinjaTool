# M9.1 — Equipment Generator UX Alignment

Implemented 2026-10-01 from branch `feat/milestone-1-rust-core`, HEAD `31c003c8bd837e5c3f8a5a3bc0bf53f9ac9f7d03` (`feat(generator): close M9 Accessory Generator`). **Accepted by the user after visual review and formally closed on 2026-10-03**, together with the two final corrections described below. Closure commit: `feat(generator): close M9.1 Equipment Generator UX alignment` (resolve its hash with Git). M8, M8.1 and M9 remain closed.

## Orientation and scope

Read the final M8/M8.1/M9 reports and current handoff, both generator views and their tests, and Equipment's API/Application DTOs before editing. Equipment still appended cursor pages of Structural Combinations via Load more, displayed up to ten Stage Profiles with Show more, and requested six Concrete Variants per page. Its representatives already carried requested criterion totals and exact selections but no contextual previews.

The Equipment solver, reference solver, DP, identities, query/composition semantics, query vector ordering, effective stages, representatives, trade-offs, counting, VariantIndex, unranking, caps and completeness are unchanged. Pack 0.6.0, data, assets, schemas, migrations and Tauri command shapes are unchanged. No new sets or Search Pool work.

## Navigation

- Structural Combinations now show one received backend page at a time, keeping the existing backend size (20), cursor and canonical order. Previous / Page X of Y / Next appear above and below. Received pages stay in the session for Previous/Next without another request. Next requests only an unvisited continuation; failure/Stop retain the current page and cursor. Counts remain the backend aggregates of received pages, not an invented global total. Until the last page arrives the page total is a lower bound; incomplete ordering retains lower-bound wording and the existing warning. No Load more accumulation in the rendered list.
- An opened Combination renders **one Stage Profile** with Previous profile / Profile X of N / Next profile above/below. The first inspection starts at Profile 1; navigation replaces it, keeps Rust's order and disables both boundaries. The selected profile is remembered independently per Combination, including hide/reopen and structural-page/Builder navigation.
- The expanded header retains Combination N, composition, compact set/piece context and the backend profile/variant counts. A closed card retains the existing set/piece summary and adds **Criteria · Profile 1**, only the requested outcomes from `profiles[0].representative.criteria`. No stats are computed, sorted or ranked by React. Opening profiles removes this redundant summary; closing restores the first profile's totals, regardless of the inspected selection.
- Concrete Variants request **four per page** via the existing frontend `limit`. First/Previous/Page/Next/Last, exact/lower-bound totals, canonical sequence and direct late-page access remain. The backend default remains six. A last partial page renders only its actual variants.
- A profile's expansion and variant page are remembered by profile ID. Its keyed viewer and effect cleanup prevent another profile's data or pending responses from leaking in. Variant data remains local to the viewer: revisiting an expanded profile re-requests its remembered page, preserving the existing Equipment behavior without introducing a variant cache.
- Only `complete && count == 1` defaults expanded. It remains hideable/reopenable, has no pager, and uses the representative for preview, Open and Save without variants requests. An incomplete count of one stays collapsed/on-demand.
- Navigation adds no scrollIntoView, scrollTo, scrollTop changes or programmatic focus transfer. The user's scroll and the browser's normal layout behavior remain under their control.

## Composition: Standard and Advanced (final review correction)

The Composition control showed every composition the pool allows on one long row. It is now organised in `frontend/src/CompositionFilter.tsx`:

- **`Standard compositions`** is a group checkbox over `6`, `4 + 2` and `2 + 2 + 2`, which are shown beside it and **selected by default**. Unticking one makes the group checkbox indeterminate; unticking all leaves it unchecked; ticking it selects the missing standard ones, and clicking it when all are selected clears them. Any subset is possible (only `6`, `6` + `4 + 2`, ...).
- **`Advanced compositions`** is a collapsible control (`aria-expanded`) holding every other composition the pool offers (`5 + 1`, `4 + 1 + 1`, `3 + 3`, `3 + 2 + 1`, `3 + 1 + 1 + 1`, `2 + 2 + 1 + 1`, `2 + 1 + 1 + 1 + 1`, `1 + 1 + 1 + 1 + 1 + 1`, as far as the pool's number of sets allows). They combine freely with the standard ones. The section starts open when an advanced composition is selected and its closed label counts them (`· 1 selected`), so a choice is never hidden. Inside it, a plain-text warning (no modal, no confirmation): `Additional compositions can greatly increase the search space and search time.`
- Nothing was removed from the frontend or the engine: the options are still the compositions Rust derived from the pool (`GeneratorOptions.compositions`); the standard ones are only a presentation default.
- **Contract unchanged.** The query always carries the concrete compositions selected, in selection order, and Rust interprets them as before. The session starts with `["6", "4+2", "2+2+2"]` (restricted to what the pool offers when the options first arrive). Because "none selected" would mean "every composition" to Rust, an empty selection is never sent: the control says `Select at least one composition to search.` and Generate is disabled.

## Library hover preview opens on the matching stage (final review correction)

In the Equipment Library an Advanced Filter over `Any registered stage` can match a set at some stages only (for example `MATCH · R2`), but the hover preview used to open on the first registered stage and showed values that contradicted the filter until the user switched stage by hand.

- `LibraryPreview` takes an optional `initialStage`; `EquipmentBuilder` passes the **lowest registered stage that Rust reported as matching** (`firstMatchingStage`: the piece's stages in registration order, first one present in the set's `match.stages`). `MATCH · BASE` opens on BASE; `MATCH · R2` with BASE not matching opens on R2; BASE and R2 both matching opens on BASE; R1 and R2 matching without BASE opens on R1.
- Without an active filter or without a match nothing changes (the first stage). Switching BASE/R1/R2 inside the preview works exactly as before. **Add**, the stage chooser, the filtering and the evaluation are untouched; only the preview's initial state changes. The Ninja Builder mounts the same editor and gets the same behavior. The Accessory Builder is unchanged.

## Minimal presentation change in Application

No DTO fields or commands were added. `present_profile` now populates the existing representative `previews` field **only for a confirmed single variant**, using the already evaluated loadout and the existing Builder presentation function. Other representatives remain preview-free; variant pages are unchanged. A reduced explicit-pool unit test proves the representative is JSON-identical to its unique canonical variant and its previews are JSON-identical to the Equipment Builder's.

## Differences retained from Accessories

Equipment keeps 20 Structural Combinations per backend page rather than ten. Its API has no global structural total, so the frontend does not claim one before fetching the final cursor page. It retains four visible physical assignments rather than one, and First/Last variant-page jumps. Its set/piece structural summary and six-piece cards remain Equipment-specific. Profile selections/expansion/pages are remembered, but multi-variant pages are re-requested on remount rather than cached like Accessory windows. Shared CSS (`.combination-card` rules, previously scoped to `.accessory-generator`) and existing neutral navigation/summary labels provide consistency; no general component refactor or Accessory view rewrite.

## Validation (closure, 2026-10-03)

- `npm test`: **296/296** across 13 files. `EquipmentGenerator.test.tsx` has **42 tests** (the 38 of the first review; the single composition test became five: Standard by default with only the three standard compositions on screen, the concrete query and its pages, the group checkbox states including indeterminate/none/all and the disabled Generate for an empty selection, the collapsible Advanced section with its warning and the exact advanced options, and standard + advanced combined or advanced only). `SemanticFilters.test.tsx` adds four preview tests (no filter → BASE; `MATCH · R2` → R2 and manual switch back to BASE; BASE and R2 both matching → BASE; R1 and R2 matching → R1). The R2 and R1 tests were checked to fail without the change.
- Prettier, explicit TypeScript `--noEmit` and the frontend production build pass; `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
- Application: the 16 Equipment Generator integration tests and the singleton presentation unit test pass; backend six-item defaults remain tested.
- Real desktop suite against `target/debug/unlimited-ninja-desktop.exe` with isolated application/WebView data: **15/15** pass. The Equipment Generator scenario now selects compositions explicitly (the standard ones on screen, the advanced ones under Advanced) and keeps its previous assertions (six profiles replaced in canonical order, four-item pages of 4,050 variants, exact totals, contextual previews, Open/Save and Builder round-trip, 21 structures over pages of 20 + 1); the semantic-filter scenario additionally hovers `Izanami Kunai` under `MATCH · R1` and expects R1 pressed. Catalogue bytes remain identical and only the explicit save creates one user loadout. Captures under `target/` (ignored): `M9-1-compositions.png`, `M9-1-compositions-advanced.png`, `M9-1-preview-matching-stage.png`, `M9-1-equipment-compact-wide/narrow.png`, `M9-1-equipment-structural-pages.png`.
- No M8.1 extended differential or benchmark rerun: engine bytes are unchanged.

## Files

`frontend/src/{CompositionFilter.tsx, EquipmentGenerator.tsx, EquipmentGenerator.test.tsx, EquipmentBuilder.tsx, PiecePreview.tsx, SemanticFilters.test.tsx, api.ts (comments only for this milestone), i18n/en.ts, style.css}`, `crates/application/src/equipment_generator.rs`, `tools/desktop-smoke.mjs`, this report, `docs/CURRENT-STATE.md`, `START-HERE-NEXT-SESSION.md`.

## Known limits recorded, not part of this milestone

Each Structural Combinations page still re-runs the ranking in Rust (stateless cursor), so changing page costs about as much as the first page (milliseconds for the standard compositions, seconds with every composition or for wide Accessory queries), and the page total is only known once the last page has arrived. Preparing a search session that keeps the ranking, exposes the total from the first answer and stops a long search from holding the catalogue connection is future work, to be specified separately; nothing of it is started.
