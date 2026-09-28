# Milestone 4.1 — Catalog stabilization & asset/data fixes

Implementation: 2026-09-24. **Formally closed on 2026-09-28 after Explorer-context release acceptance and close/reopen.** Existing implementation was checkpointed on 2026-09-28 as `07f05e16a8e11e9a4e1e54633b84519e19b677b9` for a clean, recoverable handoff. See [CURRENT-STATE.md](CURRENT-STATE.md) for current checks and next work. ADR-018 records the cause and narrow repair. No domain/schema or engine changes; Overview, Structured Effects and Technical remain separate and retain their layout.

## Root cause and end-to-end trace

The registered files, eleven AssetDefinitions/EntityAssetRefs, Natsu attributes and all original prose were already committed in Milestone 4. Import/reimport and repository DTO projection retain them. The prior import run from Codex wrote to its Windows package-redirected AppData copy, while the user's Explorer-launched release read the legacy catalogue outside that context. No references were being dropped during reimport; the running app was using another database.

The physical path observed with GetFinalPathNameByHandleW was under `AppData/Local/Packages/OpenAI.Codex_2p2nqsd0c76g0/LocalCache/Local/com.unlimitedninja.catalogue`. Merely printing LOCALAPPDATA concealed the distinction. Even launching the release from the automation helper reproduced that package context. The existing user-opened window visibly showed the legacy values and missing text before changes.

With the legacy database, the repository legitimately returned no assets, no recorded attributes and no originals. Consequently the DTO contained empty references and missing fields; React rendered fallbacks and never requested the absent asset IDs from Tauri. This was not a path inferred from filenames, a frontend calculation problem or a missing media binary.

## Repair and stable paths

The actual desktop process now recognizes only the exact shipped reference pack 0.1.0, comparing all five definitions, stats and the empty manifest with the archived baseline. It creates a consistent SQLite backup named `catalogue-before-m4-1-*.sqlite` beside its own database, then transactionally imports the existing enriched pack 0.2.0. Modified/custom/newer catalogues are preserved; backup failure prevents replacement. Subsequent launches do nothing. No general datapack updater, online system or new write command is introduced.

Asset root remains `Tauri resource_dir()/assets`, which is the executable's sibling `assets` directory on Windows. `images/ninjas/natsu-face.png` is resolved beneath that absolute root by its registered AssetId. Root and containment checks use canonical paths, never the current working directory. The same applies to Stats Card, GIF and all Senju pieces. Media bytes remain external; no media cache or AppData media copy is needed. Distributing just the EXE without its resource directory is not supported.

The optional Technical view now displays the canonical physical database path and asset root, supplied by a narrow Tauri diagnostic command. These paths distinguish redirected launch contexts and identify missing resource deployments without exposing arbitrary file reads.

## Data and presentation

- The original Natsu attributes and four growth rates, Support/Genjutsu, SSR and Other are loaded from SQLite, without React overrides.
- All five Natsu prose sections are present in repository fixtures, as are the three Nezuko and five Shodai sections. No descriptions were invented or recovered from mechanical effects.
- Natsu's three role references, eight Senju piece images and Yin-Yang placeholders retain the existing presentation.
- Structured percentage-point additions display as +20%/-20%, with the unchanged operation available in the optional column. Unspecified stage badges are omitted and raw UNSPECIFIED is absent from the player DTO. Technical keeps exact stored values. No awakening aggregation or engine rule changes.

## Validation

- 58 Rust tests pass: existing suite plus import/reimport/reopen regression for player data and references, known legacy repair/backup/idempotence, custom legacy preservation and backup-failure preservation. Repair preserves the exact evaluation ledger.
- 15 frontend tests pass, including the new runtime-path component; existing table, modal, fallback and original-text checks remain green.
- Three real desktop tests pass in the final run (112 seconds on this host). WebView2 startup now has a bounded 60-second readiness window and waits for DOMContentLoaded; each media file is asserted separately rather than relying on the page load event. The launcher now uses an unrelated working directory. Reopen now checks decoded portrait, Stats Card, GIF and all eight Senju images, recorded values/prose and absence of UNSPECIFIED, in addition to unchanged SQLite bytes. Corrupt and unavailable database cases remain covered.
- Native `tauri dev --no-watch` was launched successfully and its real portrait rendering inspected.
- Five Python reference cases, cargo fmt --check, warning-free Clippy, frontend format/typecheck/build and Tauri debug/release builds pass.
- Native manual verification from the Windows user launch context is recorded below after completion; launches inheriting Codex's package context alone are insufficient to close this incident.

## Native user-context verification

Completed 2026-09-28 using native Computer Use in Windows Explorer. The release executable was double-clicked in its actual `target/release` folder, closed with Alt+F4, confirmed absent from the window list, and double-clicked again. This was not a shell/helper launch inheriting Codex's package context.

Technical displayed these canonical physical locations (with Windows extended-length prefix):

- Database: `C:\Users\Alex\AppData\Local\com.unlimitedninja.catalogue\catalogue.sqlite`.
- Asset root: `C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool\target\release\assets`.

The native app loaded all nine catalogue entries. Checks covered Natsu portrait in list/detail, four attributes/growth, Stats Card expansion and animated Skill Preview, five Natsu prose sections, three Nezuko and five Shodai sections, all eight Senju piece images, Yin-Yang placeholders and BASE/R2 switching, Structured Effects and Technical. Reopening retained catalogue and resource resolution; no manual import or database replacement was performed during acceptance. Backup/upgrade/custom-preservation correctness remains supported by the earlier automated repair tests; no new repair was forced for this check.

The final M5A acceptance also found and fixed a source-only bonus UI artifact; see the M5A report for the regenerated release and final verification. No unresolved launch-context issue remains.

## Scope

No builders, profiles, optimizers, ScenarioEvaluator, combat mechanics, online datapacks, multimedia manager or UI redesign. No asset files were deleted or renamed in this patch. Generated databases/backups/screenshots/build artifacts remain ignored.

## Subsequent catalogue refinement — 2026-09-28

ADR-019 extends the bounded backed-up startup mechanism to exact reference 0.2.0 and targets pack 0.3.0. ADR-020 subsequently targets pack 0.4.0 and adds the exact archived 0.3.0 pack. Final Explorer acceptance above closes the former context gap. See the catalogue refinement report for current capabilities/checks.
