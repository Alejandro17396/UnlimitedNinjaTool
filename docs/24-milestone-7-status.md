# Milestone 7 — Ninja selector: Advanced Filters (static)

Implemented 2026-09-30 on top of M6 (`ee816c8`), pack 0.6.0 unchanged. **Accepted by the user after manual testing (target and Nature filters behave as expected) and formally closed 2026-09-30** (commit `feat(builder): close M7 Ninja selector static Advanced Filters`). Design and rules: [ADR-030](adr/ADR-030-ninja-static-filters.md).

## What it is

The Select a Ninja drawer of the Ninja Builder now has a collapsible **Advanced filters** section beside the existing name search, Role and Combat type filters. It answers "which Ninjas have property X?" for **static** information only, and is meant to stay usable when the catalogue has hundreds of Ninjas.

Two kinds of criterion, combined with `Match ALL` / `Match ANY`, and ANDed with name, Role and Combat type:

1. **Own stats**: `Attribute (Force / Chakra / Agility / Power) | Registered or Growth | operator | value`, read from the Ninja's registered attributes as recorded. They are not final stats.
2. **Static effects**: `Target | Stat | [contribution type] | operator | value`, for the effects the talent always applies. The target is part of the criterion, so `Self → CC Resistance`, `All allies → CC Resistance` and `All enemies → Attack` are different questions.

An **Awakening** selector (`Any awakening` or one stage) chooses the awakening at which effects are resolved.

## What it is not

Not an optimizer, ranking, recommender, simulator or ScenarioEvaluator. Nothing that needs a trigger, a turn, an attack received, a chance, stacks, a duration or a combat state is searched. No new data, no new pack, no new table or migration, nothing persisted: the applied filters live only while the drawer is open. No Ninja is combined with another.

## What "static" means here (nothing new is invented)

An effect is a static Ninja effect when the engine already treats it as static: `trigger == ALWAYS` and no blocker from `engine::static_blocker`. That function is the chain of checks `apply_effect` used inline (calculation support, extensions, resolution timing, lifetime, conditions, chance below 100, random/ranked selection), extracted unchanged and now shared by both. On top of it the filter requires a `MODIFY_STAT` action with additive stacking (multipliers and unknown stacking are never summed, so they are not queryable). Only the **talent and its awakenings** are considered; the Normal Attack and Skills fire on events.

Awakenings are resolved by `resolve_ninja`, so a `REPLACE_EFFECT_GROUP` replaces and is never added twice (Natsu: enemy Attack is -12% at Awakening 1 and -30% at Awakening 2, not -42%).

## Targets

The target of each static effect is read from its structured `TargetSelector`. The pack's static Ninja effects use exactly: `SELF/ALL`, `ALLY/ALL` with `include_self` (with or without a `natures` list) and `ENEMY/ALL`. The filter exposes:

| Target | Id | Reached by |
| --- | --- | --- |
| Self | `SELF` | `SELF/ALL` |
| All allies | `ALLY` | `ALLY/ALL`, `include_self`, no restriction |
| Allies · `<Nature>` | `ALLY:FIRE`… | `ALLY/ALL`, `include_self`, `natures` containing that Nature (one effect reaches every Nature it lists) |
| All enemies | `ENEMY` | `ENEMY/ALL` |

The options are read from the catalogue, so only targets that some Ninja statically reaches are offered, each with the stats it really receives (choosing a target changes the offered stats). A selector with a Role, Combat Type, a specific Ninja or group, the Main Character, a ranked or limited selection, "allies except self", or enemies/self restricted by Nature is **not expressible**: it never matches a broader target (Jigen's Awakening 1 effect for Hashirama & Madara does not count as "All allies") and is reported as `unexpressed_effects` in the audit trail. Contributions to different targets are never added together, and Nature-restricted allies are never folded into All allies.

## Values and signs

Values are compared as recorded and signed: a debuff is negative (`All enemies · Attack <= -15%`). The label "Attack reduction" is deliberately not used for the stat `Attack` on enemies: in the catalogue it is a different concept (`stat:attack_reduction_resistance` and `stat:weaken_enemy_attack`, ADR-005). Compatible contributions to one target and stat are summed with the builders' Static Summary rule (`summarize_entries`: same operation, stacking rule and cap policy); the result lists every contribution with its origin (`Talent`, `Talent Awakening AW2`).

## Awakenings

`Any awakening` evaluates each awakening on its own (a Ninja matches if some awakening satisfies the whole query; effect criteria of an `ALL` query must hold at the same awakening). A fixed awakening evaluates only that one. Own stats do not depend on the awakening. The list shows why a Ninja is listed, grouping awakenings that show the same thing (`No awakening / Awakening 1: Self · CC Resistance +55%`).

## Engine (`crates/engine/src/ninja_filter.rs`)

- `TargetScope { side, nature }` (`id()`: `SELF`, `ALLY`, `ALLY:FIRE`, `ENEMY`), `static_target_scopes(&TargetSelector)`.
- `NinjaSemanticQuery { stage, match_mode, attributes, effects }`, `AttributeCriterion`, `EffectCriterion`; strict (`deny_unknown_fields`).
- `semantic_filter_ninjas(query, definitions, stats) -> Vec<NinjaOutcome>`: each Ninja on its own, per awakening; `ninja_filter_catalogue(definitions)`: kinds, targets with their stats and awakenings that the options are built from.
- Reuses `Comparator`, `MatchMode`, `ContributionKind`, `resolve_kind`, `aggregable` (made `pub(crate)` in `semantic_filter.rs`), `summarize_entries`, `resolve_ninja`, `available_awakening_stages`. `lib.rs` gained `static_blocker`.
- Validation: at least one criterion, finite values, a Nature only on allies, a known awakening label, a known stat. A stat that no Ninja gives statically is a valid query with no match. A Ninja whose awakening labels the engine cannot resolve (the pack has none) is reported as unevaluable and only fails effect queries.

## Application and commands

- `crates/application/src/ninja_filter.rs`: `ninja_filter_options` (`NinjaFilterOptionsDto`: attributes, targets with labels and stats, awakenings, stats with contribution types) and `query_ninjas` (`NinjaFilterResultDto`: matches sorted by name, with per-awakening criterion results, calculated totals as text and origins).
- Two read-only Tauri commands: `get_ninja_filter_options` and `filter_ninjas` (32 registered commands in total). The options are requested the first time the section is opened, not when the drawer opens.

## Interface

- `Advanced filters` (a `<details>` section above the list; collapsed by default, `Advanced filters · n` when criteria are applied). Rows for **Own stats** and **Static effects**, `Add own stat`, `Add static effect`, `Awakening`, `Match`, `Apply filters`, `Clear filters`. Draft/applied state as in M5D: nothing is asked until Apply, an empty or non-numeric criterion cannot be applied.
- **Apply collapses the editor**, and the applied filters remain visible as chips (removable), a headline (`Awakening 1 · Match ANY criterion`), the count of matching Ninjas and `Edit filters` to reopen the same draft.
- The list waits for Rust's answer (an unanswered query never shows the unfiltered list as if it were the answer), drops a late answer to an older query, shows an error with `Retry`, and keeps working with pages of eight (page returns to 1 when the query changes). Simple filters never re-ask Rust.
- Reuses `DrawerFrame`, the draft/applied pattern, the chip, summary and criterion-row styles and `useEvaluation` of M5D; the row editors are new because a static-effect criterion has a target.

## Verified (2026-09-30)

- Rust: 329 in total (`--no-fail-fast`; 301 before). New: `crates/engine/tests/ninja_filter.rs` (22: Self vs All allies vs All enemies for the same stat, debuffs as negative values, Nature-restricted allies never leaking into All allies, contributions to different targets never added, summing with origin, awakening replacement not double-counted, per-awakening evaluation, absent/bad awakening, inexpressible targets reported, ranked selections not static, triggers/chance/timing/lifetime/conditions/quantity/support excluded, skills and Normal Attack not static, non-additive stacking not queryable, attributes and growth, missing attributes, ALL/ANY across attributes and effects, same-awakening rule, validation, unresolvable awakening labels, strict wire shape, offered targets exactly those of the data, target derivation from the selector) and `crates/application/tests/ninja_filter.rs` (6: options, audit trail, awakening origins, attributes, wire shape, empty catalogue).
- Frontend: 214 in total (191 before; 23 new in `NinjaSelector.test.tsx`): collapsed and lazy, retry of options, typed query for target + stat + comparator + value, Nature target, stats constrained by target, unit, own stats, several criteria with awakening and ALL/ANY, AND with name/Role/Combat type without re-asking Rust, paging and page reset, selecting from the filtered list, chips and re-asking, Clear, collapse-on-apply and Edit, re-editing, validation, pending, late answers, failure and retry, unevaluable note, reason lines and chip wording. The 191 earlier tests pass unchanged.
- Desktop: 12 real WebView2/IPC/SQLite tests (11 before). The new one searches the real catalogue through the selector: Self CC Resistance >= 50% (Jigen, Shodai), All allies >= 25% (Natsu), All enemies Attack <= -30% (all four, Natsu at Awakening 2 only), Awakening 1 (three), an own stat with `Match ANY`, Role on top, chip removal, selecting from the list, a clean reopen, no console errors and `catalogue.sqlite` byte-identical.
- `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier, TypeScript and Vite build, Tauri debug build. The five inherited Python reference cases were re-run at closure (see Closure checks). No optimized release was built or launched and the user's real profile was not opened.
- Screenshots (ignored `target/desktop-smoke-*/`): `M7-selector-advanced.png`, `M7-selector-editor.png`.

## Closure (2026-09-30)

The user tested M7 manually and accepted it as it is, asking to close it without adding functionality.

- **Final checks:** see "Closure checks" below.
- **Scope check:** the closure diff touches no `data/`, `schemas/`, `assets/` or fixtures; the pack stays 0.6.0; the persistent catalogue was not opened by the closure checks.
- **Explicitly outside M7 (debt):** filters over triggered effects (after attacking or being attacked), turn durations, stacks, probabilities and combat-state effects; immunity presence; a per-Nature total that includes All allies; a Rating criterion; remembering filters between openings; measuring the selector with hundreds of real Ninjas; skill awakenings and `PATCH_SKILL` execution; a runtime smoke of the optimized release (it ignores the test data-directory override, see M6); Formation Builder and everything listed as outside M6.

## Decisions taken where the request left room

- **Target model.** `Self`, `All allies`, `Allies · <Nature>`, `All enemies`, derived structurally; nothing else is offered until the data uses it.
- **Nature-restricted allies** are their own targets and are not summed with All allies. "What does a Fire ally receive in total" (All allies + Fire) is a possible future refinement, not done.
- **Signed values** rather than an "Attack reduction" magnitude (see above).
- **Static effects are `MODIFY_STAT` only.** Immunities (`ADD_IMMUNITY`) are static effects too but have no value to compare; searching for their presence is a possible follow-up, not included.
- **Rating** is not a criterion (it is a label, not a comparable number); the existing simple filters are unchanged.
- **State** lives in the drawer (`useNinjaFilter`) and is not remembered across openings, like the simple filters.
- **Awakening in the query** is one selector for the whole query, as Equipment's stage.

## Limits

- Only the talent and its awakenings; skill awakenings and `PATCH_SKILL` are not executed (unchanged).
- Only effects whose target is expressible (see above) and additive stat modifications.
- The client still downloads the list of Ninjas once and pages it; the advanced answer is computed by Rust for the whole catalogue. Performance with hundreds of Ninjas has not been measured with real data (the pack has four): one resolution per Ninja and awakening, no I/O.
- Registered attributes are compared as recorded; how attributes, growth and every source become final stats is still unknown ([04](04-open-questions.md)).

### Closure checks (2026-09-30)

- 329 Rust tests (`cargo test --workspace --no-fail-fast`), `cargo fmt --check`, warning-free workspace/all-target Clippy (`-D warnings`).
- 214 frontend tests, Prettier (`format:check`), TypeScript and Vite build.
- Five inherited Python reference cases, run through `run_one` (`data/tests/reference-test-report.json` was not rewritten).
- Twelve real Windows desktop tests against the rebuilt debug executable and isolated data directories.
- Tauri optimized release build (compiles; same sources). It was **not launched**: the optimized executable ignores the test data-directory override (see M6), so no release smoke was run.
- `data/`, `schemas/`, `assets/` and fixtures have no changes; the persistent `catalogue.sqlite` in the user profile keeps its earlier modification time (2026-09-29) and was never opened by the checks. The temporary renamed `unlimited-ninja-desktop.running-*.exe` was deleted once it was no longer locked.
