# Current executable with the committed comparator

The habitual shortcut pointed to `target/release/unlimited-ninja-desktop.exe`, built on
2026-10-10. That executable predates comparator commit `ef00f59` (2026-10-17), so the
installed November catalogue was visible but the Compare navigation was absent.

Built `target/release/unlimited-ninja-current.exe` from a clean archive of exactly `ef00f59`,
without incorporating or modifying the independent working-tree Discovery changes.
Production frontend build/typecheck passed. The four Comparison/Formation Comparison UI
suites passed all 46 tests. Built the optimized native binary with custom-protocol using
the existing target cache and a different output name, preserving the user's open old executable.

The new binary was checked against the habitual profile after consistent catalogue and
user-data backups. Fourteen real desktop checks passed: the November assets and all recorded
stages, set bonuses, awakening replacement, and actual A/B comparison of the two new Ninjas,
Warlord Equipment BASE/R5 and Warlord Accessories BASE/R2. The Compare view was visibly
opened and captured. It is under **TOOLS > Compare** / **Herramientas > Comparar**, beneath
the Generator navigation; scroll the left sidebar if necessary.

All 191 catalogue documents remain unchanged. Every existing personal-data row was compared
on its original columns and remains unchanged, including across any required forward schema
migration. Runtime diagnostics confirm the habitual application profile.

`Unlimited Ninja Tool.lnk` now targets the new binary. `Actualizar-catalogo.lnk` also targets
it and references the validated November package. Prior shortcuts and consistent databases
are retained under `target/current-executable-verification/before/`. Local evidence includes
`verification.json`, `shortcuts.json`, `runtime-paths.json`, `desktop-smoke-report.json` and
`desktop.png` in that directory. No application code was changed for this executable refresh.
