# Comparison — player-controlled contributions A/B

Implemented 2026-10-14; accepted for commit with Formation Comparison on 2026-10-17.
See [closure](reports/2026-10-17-formation-comparison-closure.md). This feature compares the contributions of Ninja,
Equipment and Accessories choices. It neither calculates final game stats nor models other
external stat sources. There is no overall score, winner, expected proc value or combat simulation.

## Architecture

- `engine::comparison`: shared facts, `NumericComparisonKey`, cells, numeric differences and a
  single semantic multiset difference algorithm. Components, bonuses, immunity capabilities and
  documentation use that same semantic algorithm.
- `engine::comparison::adapters`: Equipment first, Accessories using the same gear machinery,
  then Ninja composition. The adapters consume canonical evaluator results. They do not choose
  bonus stages, resolve pairs, activate conditions or reproduce game formulas.
- `application::comparison`: source resolution, Library materialization, capture, validation,
  presentation and coherent A/B evaluation over one `CatalogueSnapshot`.
- `src-tauri::comparison`: two read-only commands, `capture_comparison` and `evaluate_comparison`.
  They use `SharedSnapshot` and blocking compute, without a Generator gate. Ordinary captures do
  not require a usable user-data connection. Only capturing a Saved source reads user data.
- `Comparison.tsx`: one provider/session, one source picker and one set of result views.
  `ComparisonActions.tsx` supplies the lightweight entry buttons and context, including Library
  piece popovers, without a circular dependency on the result renderer.

Existing manual loadouts and `ManualNinjaBuild` remain the recipes for builds. The existing
`indexed_effects` helper is shared inside engine; no awakening provenance rule is duplicated.
`CatalogueIdentity` and `NinjaAbility` also support deserialization for typed captured metadata.
Large recipe/source variants use boxes internally, without changing their JSON shape.

## Sources and immutable selections

`Source` is either a recipe or a Saved ID with its domain. Capturing a Saved source reads the
stored selections directly, including broken references; it does not apply/load them into a
Builder and does not update timestamps or saved rows.

`SelectionSnapshot` holds concrete copied selections, name, origin, capture time and catalogue
identity. A Library source also retains its original `catalogue_recipe`, independently of the
concrete build recipe. Therefore a **Library definition** at R1/R2 or an awakening remains a
Library source: source type BASE is not the progression stage BASE.

A Library Equipment set becomes one selection per each of its six slots. Ambiguous alternatives
must be explicitly chosen. Weapon alternatives and other slot alternatives are never summed.
An individual Library Equipment piece becomes a one-slot partial loadout. A Library Accessory
set becomes its eight concrete pieces. A Library Ninja becomes a gearless build with the chosen
awakening, Nature NONE and no invented opponent. Only recorded stages are offered.

Library materialization happens once, at capture. Adding a new alternative to the catalogue
does not change the captured selections. The frontend clones the source before its first await;
the backend returns values, not live references to a Builder or Saved record.

On Game Data writes, App invalidates the comparison evaluation. Both captured recipes are then
evaluated together against the new shared snapshot. The selections stay fixed; derived
contributions can change with catalogue mechanics. The UI identifies the current revision and
notifies when it differs from the capture revision. Obsolete asynchronous responses cannot
replace the newest answer.

## Numeric contract

The key preserves canonical stat ID, recipient, operation, stacking rule, cap policy and semantic
qualifiers. Qualifiers include the original recipient selector and action metadata; certified
defensive CC equivalents preserve their enemy selector and explicit opponent qualification.
Summaries can consequently be more detailed than the Builder's summary, while their compatible
contributions reproduce its canonical ledger. Numeric parts retain source provenance.

- Flat, added/reduced percentage points, multipliers and different cap/stacking contracts never
  merge simply because their stat IDs agree.
- Multipliers preserve occurrences and order; no additive delta is manufactured for them.
- Additive delta is always B minus A. Percentage deltas use `pp`, not relative improvement.
- A known absent compatible contribution is ABSENT with zero. Missing context/support is UNKNOWN;
  an unreproducible side is UNAVAILABLE. Neither becomes zero.
- Known false wearer selectors can establish absence. Conditional/event effects are displayed as
  effects and never promoted to unconditional contributions.
- Ambiguous action metadata is UNKNOWN instead of being assigned an invented scope.
- Floating-point accumulation noise is tolerated at machine scale; whole-unit changes on large
  flat totals remain visible. Values are formatted only after comparison.
- Registered attributes/growth are separate descriptive components, never combined with the
  contributions into a final value.

Conservative V1 boundary: if references prevent reproducing a loadout, numeric comparison of
that side is unavailable, even when another portion of a Ninja could still provide a known
subtotal. Valid portions and broken selections remain inspectable; no incomplete total is
presented as complete. Repairing the selection permits a normal comparison.

## Semantic contract

Effects retain the structured Effect, including conditions, selector extensions, actions, support,
trigger, timing, lifetime, chance, chance scope and CC descriptors. Ninja ability metadata and CC
choice groups remain attached. Original effect IDs and ability/set/pair/stage provenance are kept
separately from the matching key.

Matching consumes occurrences, not a set of names. It first matches exact rules (including
reordered occurrences), then unique occurrences inside a source unit. Gear units identify the
set and threshold/pair; Ninja units identify Talent, awakening group or ability. This permits a
recorded progression variant to modify an effect even when its catalogue effect ID changes.
Repeated ambiguous lineages do not receive an invented modified pairing. Added, Removed,
Modified and Unchanged retain both payloads and changed fields. Evaluation-context reasons are
also compared.

The applied immunity registry combines the Ninja evaluation and the two canonical gear results.
It does not rely on the old Ninja-only `NinjaBuildResult.immunities` aggregate. Immunities stay
capabilities, distinct from CC Resistance and defensive equivalences. Conditional immunity actions
remain in Effects rather than being presented as already applied.

Documentation-only/unsupported evidence, original bonus text, normalized display text and editorial
notes are compared separately as evidence. Nothing is parsed into an executable or numeric effect.
Existing effect presentation, status help, reason explanations and bonus rows are reused.

## UX and integration

There is one active domain per pair. The shared view offers:

- A = reference, B = alternative; Replace A/B, Swap, Clear A/B and Clear both.
- Changes (factual counts and changes), Stats, Effects & Actions and Loadout & Bonuses.
- Only differences initially enabled; shared entries can be shown.
- Static, conditional/unresolved and action/event effect filters; structured rules and provenance
  remain inspectable. Conditions, recipients, chance and duration are visible without turning them
  into a stat.
- Open in Builder copies the concrete recipe to its own draft, with the existing style of
  replacement confirmation. It never saves a build. Broken references disable opening.

Library captures its currently inspected variant, with explicit alternative selection. Equipment
piece popovers also capture that exact piece/stage. The standalone and Ninja Builders capture
their entire drafts. Saved drawers capture stored values without applying them first. The three
Generators offer Compare only for concrete visible variants/builds, not abstract families or
profiles. Generator paging tests verify the exact selections sent to capture.

An entry fills the first empty side. When both sides are occupied, the user chooses A or B to
replace. An incompatible domain requires explicitly starting another pair. Session state survives
navigation and language changes, but not application restart. No new persistence tables exist.

## Verification

Core/application tests cover identity, Swap, compatibility, unknown/unavailable cells, canonical
parity in all three domains, single alternatives, partial/mixed stages, pair/full-set states,
frozen selections across revisions, Saved read-only captures, awakening removal, stage effect-ID
changes and immunity provenance from all three sources. Frontend tests cover immutable capture
before await, replacement, filtering, Swap/Clear, revision refresh, Open in Builder and exact
Generator variants. The native desktop comparison smoke uses real WebView2/IPC/SQLite in an
isolated profile and compares catalogue/user database bytes before and after the workflow.

Commands (Windows sandbox tests use a writable workspace TEMP/TMP):

```powershell
$env:TEMP = Join-Path (Get-Location) 'target\rust-test-temp'
$env:TMP = $env:TEMP
New-Item -ItemType Directory -Path $env:TEMP -Force | Out-Null
cargo test -p application --test comparison -p engine --test comparison
cargo test --workspace --no-fail-fast
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
npm test -- --maxWorkers=2
npm run build
npm run tauri -- build --debug --no-bundle
node --test --test-name-pattern=comparison tools/desktop-smoke.mjs
```

The sandbox's default temporary directory caused rename failures in existing filesystem tests;
workspace TEMP/TMP avoids that restriction. WebView2 CDP required running the isolated native
smoke outside the sandbox. Neither adjustment changes application behavior or accesses the real
profile. Existing Vite bundle-size and sandbox hard-link-cache notices are build-environment
warnings, not comparison calculations.

Recorded validation on 2026-10-14:

- Core comparison: 5 tests passed; application adapters/capture: 12 tests passed.
- Complete frontend suite: 46 files, 667 tests passed. The six comparison UI tests were also
  rerun after the final presentation/type changes and passed. Tests use the repository's
  `npm test` script, which supplies the jsdom configuration.
- The broad workspace test run passed except for three filesystem targets affected by the
  default sandbox temporary directory. All affected targets were rerun with workspace TEMP/TMP:
  76 tests passed across persistence, catalogue transfer/packages and the desktop library.
- Workspace Clippy with warnings denied, Rust formatting, frontend formatting and diff whitespace
  checks passed. Frontend production assets and the Tauri debug executable built successfully.
- The final isolated real-desktop comparison smoke passed. Screenshots are in
  `target/desktop-smoke-74IQU0`; catalogue and user-data database bytes remained identical.

Implementation refinements: the applied immunity union belongs to the Ninja comparison adapter,
leaving the existing Builder result contract intact. Shared numeric normalization uses the
canonical ledger plus structured Effect metadata rather than Generator ranking signals. This
preserves scope and avoids treating ranking conveniences as executable comparison rules.

## Deliberately outside V1

Persistent/exported comparison documents, more than two sides, comparisons of abstract Generator
families, live Formation replacement analysis and any new condition/scenario evaluator. No overall
score or final-stat calculation is planned as a continuation of this comparator.

## UX pass: identity, changes and progressive disclosure

The capture path from Ninja Builder was verified before changing presentation. It sends the
complete `NINJA_BUILD` recipe (profile/Nature/awakening, Equipment and Accessories). A regression
test covers Base versus a full 14-slot build, canonical contribution parity, and Build versus
Build with a different Nature and a missing weapon. No comparison/evaluator mechanics changed.

Cards now put the game name and portrait/piece image first; A/B are secondary role indicators.
Base Ninja is explicitly described as having no Equipment or Accessories, rather than an
incomplete 0/14 build. Build cards distinguish complete and partial selections; Library gear
uses Library-selection language. Capture timestamps, recipes, IDs and catalogue identifiers
are available under Details instead of dominating the header.

Changes groups numeric changes, effects gained/lost/modified (including immunity changes),
loadout changes and bonus changes. Stats retain compatible quantities, B-minus-A deltas and
source breakdowns, with neutral directional arrows. Effects use compact source/context badges;
both original rules and presentation tables remain available in expandable Details. Empty
categories are omitted when Only differences filters them out. Loadout changes show paired
piece cards with the resolved set/piece name, image, stage and empty-slot state. Bonus cards
reuse the existing preview status badge.

Display-only `visual_name`, `asset_id` and `visual_slots` fields were added to application DTOs.
They do not enter normalized facts or comparison keys. Slot names and missing-reference handling
reuse Saved loadout resolution. Asset lookup was extracted from the existing Builder helpers
into `catalogue::asset_for`, shared by both gear Builders, Ninja portraits and comparison data.
React reuses `Media` (including its `catalogue-asset` URL and fallback), `StatusBadge`, `EffectTable`,
`Tabs` and the existing card/tag/piece-image patterns. No second image loader was introduced.

Real-desktop tests now also load a seeded full Ninja Build, compare it to Library Base, open its
copy in Ninja Builder, change Nature and capture that draft back into Compare. They verify all
14 visual slots and byte-identical databases after the read-only comparison workflow. The
Saved fixture is created before taking those database baselines.

UX validation: all 46 frontend files / 671 tests passed (nine comparison UI tests plus the new
Ninja Builder capture test). Application comparison: 13 tests passed. The additional Equipment,
Accessory, Ninja Build, preview and engine comparison regression run passed 90 tests. Workspace
Clippy, formatting and whitespace checks passed. The final Tauri debug executable was rebuilt;
both real-desktop comparison tests passed. Final screenshots are under
`target/desktop-smoke-VWqM7z`, including Base-versus-Build and Build-versus-Build Ninja views.

## Contribution profiles: coverage and recipient distribution (2026-10-15)

The original received-ledger comparison required an exactly equal `NumericComparisonKey`,
including the complete target and selected opponent context. Formation/context reasons also
populated a stat-wide unknown marker. It could therefore show UNKNOWN for an absent received
ledger row even when the catalogue explicitly supplied the amount and recipient eligibility.
That ledger still has its original meaning; it is now a secondary expandable view in Stats.

`engine::comparison::profiles` adds a common symbolic profile beside that ledger. Each literal
ModifyStat action retains its mechanical key, registered magnitude, stable eligibility,
recipient selector and source/action provenance. Base piece ledger entries and derived defensive
equivalents fill the remaining cases without counting literal effects twice. No evaluator,
Ninja definition, game formula, formation ranking or combat calculation was changed.

Recipients, strategic Recipients/SignalAtom/Availability and ContributionSource were reviewed.
SignalAtom is useful evidence for the distinction between carrier and enabler, but its strategic
signed values, scoring roles and magnitude classification are not numeric comparison rules.
Profiles consume the canonical resolved Effects, canonical blocker/action-metadata support and
ledger instead. Trigger, chance, condition, timing and lifetime blockers still exclude dynamic
activation. A ranked/random/limited selection is represented as recipient membership, without
choosing an actor, assuming a population size or calculating an expected value.

Eligibility preserves Nature, role, combat type, gender, character/group restrictions and main
character flags. Sets are normalized; unrestricted versus restricted, equal, partial-overlap and
disjoint policies retain their known magnitudes. Coverage details contain Shared/A-only/B-only
axis values and unrestricted flags. Coverage is a conjunction across attributes, with the
domain's alternatives inside each attribute. A disjoint flag is asserted only when a known
attribute proves disjointness; different character groups alone do not prove it.

Distribution uses symbolic membership regions. Known containment (all allies versus a ranked
subset, including/excluding self, self and enemy scope) prunes impossible combinations. Multiple
compatible sources accumulate inside each relevant region with their original parts. For
Highest HP versus Highest Attack, both/HP-only/Attack-only regions are assumptions, marked
Scenario dependent, rather than a claim about actual Ninjas. Ranked selectors retain the
eligible population they rank within. Separate unspecified/random choices carry an effect-level
choice identity, so unrelated effects are never assumed to choose the same recipient. Actions
of one effect keep their common recipient choice.

If eligibility varies among sources on a side, it is partitioned before summing; for example
20 unrestricted plus 15 Fire becomes 35 for Fire and 20 outside that coverage. Known contradictory
attribute intersections are removed. These are conditional descriptions of membership, not
dynamic activation conditions and not a resolved Formation.

Only canonically supported additive mechanics aggregate. An omitted additive stacking rule
shares the canonical ADDITIVE contract; operations, cap policies and action metadata otherwise
remain separate. Multipliers and unsupported policies keep their recorded amounts/source lists
without an additive delta. Immunities remain categorical. Ordinary CC Resistance and certified
defensive equivalents retain distinct provenance (their comparison dimension is unified below).
A derived equivalence's enemy qualification does not turn its recipient into
an enemy; insufficient opponent context and broken references still withhold a comparable total.

Projection is bounded to eight distinct selector/eligibility predicates per mechanical group.
Beyond that limit, source amounts remain visible and the row explicitly declines a combined
projection/delta. It does not silently turn the sources into zero or invent one recipient.

Stats and Changes use the shared `differences.profiles` rows, with Comparable, Different coverage,
Different distribution, Scenario dependent, Not comparable and Unavailable labels. Details retain
coverage predicates and source breakdowns. The canonical `differences.numeric` received ledger
is unchanged and expandable below the profile view. All deltas remain B minus A: A=35/B=30 is
-5 pp; A=20/B=30 is +10 pp, without any judgement about which value is better.

Validation includes all requested coverage/distribution cases, overlapping eligibility within a
side, default additive stacking, independent unspecified/random selections, unavailable data,
defensive equivalence scope and dynamic activation exclusions. A real Intake regression verifies
Orochimaru (Akatsuki)'s 20 versus Hikari's 45 at captured Nature NONE: profile delta +25 pp with
different coverage. The small reference fixture does not include these definitions; that test
explicitly loads their actual Intake records and stat catalogue. Frontend tests verify that
known profiles are primary, received-ledger UNKNOWN is secondary, and totals retain their parts.

Final validation for this pass: 14 engine profile tests, 14 application comparison tests and five
existing engine comparison tests passed. The broader Builder/preview regression run also passed
(104 tests at that run; the additional independent-choice test subsequently passed in the final
profile suite). All 46 frontend files / 674 tests passed, and the 12 comparison UI tests were
rerun after the last presentation change. Workspace Clippy with warnings denied, formatting,
whitespace checks and the Tauri debug build passed. All three native comparison tests passed
on the final executable, with byte-identical catalogue/user databases after comparison workflows.
Screenshots: `target/desktop-smoke-UWzVaA`, including `comparison-profile-natures.png`.

## Defensive comparison dimensions and configurable Self coverage (2026-10-15)

The Orochimaru (Akatsuki) investigation found no duplicated catalogue buff or duplicate canonical
CC Resistance entry. The original action is ADD_PERCENT_POINTS -25 Control Rate, ALL enemies.
`defensive::control_rate_reduction` recognizes it; `defensive::derive` emits one universal
`DefensiveEquivalence` and one positive +25 CC Resistance ledger entry per friendly recipient.
The single-Ninja evaluator has only its own actor, explaining the previous +25 Self row.
`apply_opponent_context` skips universal equivalents and does not add that entry again.
The presentation problem came from separately displaying the literal enemy action's profile
and the defensive ledger fallback. The original effect must remain, but is not a second
independent numeric advantage.

The comparison profile now reuses `control_rate_reduction` and `opponent_is_covered` to normalize
certified reductions into the same additive CC Resistance dimension as direct friendly buffs.
Both canonical signed forms are supported. Original action, original enemy selector, source,
and qualification remain in the source breakdown and unchanged Effects & Actions. Deduplication
also covers a received equivalent or literal enemy ledger occurrence of that same action.
The raw canonical ledger remains a secondary inspection view, not an additional contribution
to the primary profile. Source badges distinguish direct contribution from defensive equivalent.

Universal enemy reduction has unrestricted friendly-team coverage; scoped reductions retain
their enemy qualification and explicit opponent context. Insufficient opponent context is still
unknown, never broadened to unrestricted protection. The project currently certifies this one
numeric defensive mapping; categorical immunities and protection/bypass mechanics are not
invented as numeric equivalents. No evaluator, Ninja definition, catalogue data or persistence
schema was changed in this pass.

The Ninja adapter retains its canonical actor. Comparison-only Self eligibility clones that
actor for each Nature and reuses `target_candidates` for stable selector/attribute matching.
It never resolves HP ranking, assigns a Nature to the captured build, or changes the canonical
received ledger. Eligibility states distinguish guaranteed, configurable, scenario dependent,
impossible and unknown. A restricted buff from Hikari can therefore be eligible for Self with
Water, Earth or Thunder while Nature NONE in the captured base recipe remains ineligible.
Unknown stable traits and unsupported qualification remain unknown rather than impossible.

Each Self Nature option applies ONE Nature across ALL stats and sources. The UI provides an
expandable whole-Ninja contribution vector for that option. Per-row Self eligibility also
requires a shared compatible Nature across all aggregated sources. Disjoint Nature policies
are partitioned instead of summed into an impossible Self total. Ranked/limited recipients
remain potential contributions and are never labelled a guaranteed selected recipient.

Primary Stats and Changes group recipient/scenario rows under their mechanical stat dimension.
Changes counts dimensions, not membership rows. Orochimaru's Avoid Injury Rate is one group:
baseline (not the selected lowest-current-HP ally) 75 versus Hikari 80, and selected Self 125
versus 80. These are alternatives with deltas +5 pp and -45 pp under the existing B-minus-A
contract, not two independent stats. Human scenario labels replace selector algebra in the
normal view. Full selectors, coverage and source parts remain in Details; other recipients
are available in a separate expandable part of the same group.

Regression coverage includes both reduction encodings, normalized/received/raw-source
deduplication, unrestricted versus Nature-restricted protection, scoped opponent qualification,
configurable Self, shared Nature across incompatible sources/stats, unknown traits, excluded
Self, dynamic activation exclusions and both lowest-HP Self scenarios. The application test
loads the actual Intake definitions and also checks the canonical defensive evidence directly.

Validation: 19 engine profile tests, five common engine comparison tests and 14 application
comparison tests passed. The canonical Ninja semantics / Ninja Build / Equipment Build /
Accessory Build / preview regression selection passed another 84 tests. All 46 frontend files
and 677 tests passed; the 15 comparison UI tests passed again after the final presentation
changes. Production frontend build, workspace Clippy with warnings denied, Rust/Prettier
formatting and whitespace checks passed. All three comparison desktop tests passed on native
WebView2, including the actual Intake pair, zero CC magnitude delta, two grouped Avoid scenarios,
raw effect evidence and byte-identical catalogue/user databases after comparison.

The normal debug executable was open in a user session, so it could not be overwritten. That
checkpoint used `target/debug/unlimited-ninja-comparison.exe` (custom-protocol,
embedded production frontend, same app code). It was built with `cargo rustc -p
unlimited-ninja-desktop --bin unlimited-ninja-desktop --features custom-protocol -- -o
target/debug/unlimited-ninja-comparison.exe` after `npm run build`, using the existing target
cache. Native tests selected it through `UNLIMITED_NINJA_SMOKE_DEBUG_EXECUTABLE`; the open user
application was left running. Screenshots are under `target/desktop-smoke-kW5DuZ`, especially
`comparison-cc-equivalent.png` and `comparison-lowest-hp-scenarios.png`. No commit or staging.

## Thumbnail previews and searchable Item selection

Compare now uses the same `DetailsPopover`, `PopoverProvider` and `LoadoutPreview` as the manual
Builders. The existing 34-by-34 header miniatures keep their size. The shared thumbnail wrapper
also enables the same preview in Loadout & Bonuses, including a Ninja's equipped components.
Hover, keyboard focus, pinning, Escape and viewport placement all remain the canonical behavior.

The application response includes the existing `PiecePreviewDto` keyed by domain/slot, plus a
piece identity in visual metadata. It presents the already evaluated captured loadout through
the Builders' DTO helpers, using the very same `CatalogueSnapshot` as the comparison. No new
evaluation, game rule, asynchronous lookup against a live Builder, or preview-specific bonus
calculation is introduced. Equipment thresholds and Accessory pair/full-set effective stages,
states, contributions and source text are rendered unchanged. Set/piece/stage identity is checked
before exposing a preview. Unresolvable references retain their diagnostics instead of borrowing
another piece's information.

The existing option presentation now also accepts an exact loadout filter for Compare. This
reuses its stat/name/asset mapping while excluding unrelated pieces/stages; an unavailable
uncaptured alternative cannot break the hover of a valid captured selection. The normal Library
options endpoints keep their original full-list behavior. Canonical evaluators are unchanged.

No editable autocomplete existed in the frontend. `SearchableCombobox` provides a reusable
single-selection input/listbox with visible-name, case-insensitive substring filtering, pointer
selection, active-descendant keyboard navigation, Home/End, Enter, Escape and an explicit empty
result. Filtering never substitutes a query for an identifier. Editing clears the previous
selection; capture requires a currently available selected option. Domain/Source changes reset
the combobox, item, stage and piece alternatives, and stale asynchronous lists are withheld.
Library options sort by visible name; saved configurations preserve the repository's deliberate
recent-edit-first ordering.

Validation for this interaction pass: all 47 frontend files / 689 tests passed, including 12 new
comparison interaction tests for all three Library domains, Saved filtering, no results, mouse
and keyboard selection, selection invalidation, Base/R1/R2, all four Accessory pairs and rejecting
a stale piece/stage preview. The 15 application comparison tests and 13 Builder preview tests
passed, plus the 25 Equipment/Accessory Builder regressions. Production frontend build, workspace
Clippy with warnings denied, formatting and whitespace checks passed.

All four native comparison workflows were verified against
`target/debug/unlimited-ninja-comparison-ux.exe`. Three existing workflows passed in
`target/desktop-smoke-yUuTOg`; the new interaction workflow passed in
`target/desktop-smoke-MUn3eB` after correcting its expected full-set label to the canonical
`Izanami full set`. That workflow checks the 34-by-34 size, Scroll R1 / 2-4-6 preview, all four
Accessory pairs and full-set preview, filtered Item selection with Enter, reset on Domain change,
and unchanged catalogue/user databases. Screenshots include `comparison-search-results.png`,
`comparison-equipment-hover.png` and `comparison-accessory-hover.png`. No commit or staging.

## Final technical review (2026-10-16)

The complete feature diff was reviewed, including the new/untracked comparison modules and the
Library, Builder, Generator and Saved integration changes. This pass adds no capability, rule,
layout or image-size change. Cleanup was limited to six unused EN/ES translation keys, localizing
the remaining piece-count UI literal, removing an unused smoke-test binding, and updating the
profile module comment to describe canonical Self eligibility matching accurately. The raw
source/effect details and secondary canonical received ledger are intentional inspection paths,
not abandoned debug components.

Verification evidence is organized as follows:

| Area | Evidence |
| --- | --- |
| Ninja base/base, base/build, build/build, Nature, gear, immunities and awakening | Application comparison tests, canonical Ninja/Builder suites, native Ninja comparison workflow |
| Magnitude/coverage, highest/lowest recipient distribution, additive source breakdown, CC equivalence and conditional exclusions | Engine comparison/profile tests, real Intake application regression, native contribution-profile workflow |
| Equipment sources, progression, mixed stages, 2/4/6 thresholds, weapon/other alternatives, partials and previews | Application comparison and Builder preview tests, canonical Equipment suites, native Builder and comparison workflows |
| Accessories sources, recorded stages, four pairs, 8-piece, partials and previews | Application comparison and Builder preview tests, canonical Accessory suites, native Builder and comparison workflows |
| Three Generator entry points | Frontend regressions capture the visible concrete variant after paging; integration props pass its loadout/build without reconstructing a family |
| Library entry points | Selected Library stage/awakening passes into the picker; piece entry passes its exact piece/stage; capture freezes materialized selections |
| Three Builder entry points | Compare consumes the current loadout/draft; Ninja capture test includes Nature, awakening and both gear loadouts |
| Three Saved entry points | Cards pass their domain and Saved ID; capture reads the saved recipe without applying it or changing timestamps |
| Replace, Swap, Clear, Open in Builder and catalogue invalidation | Frontend comparison/session tests and native read-only comparison workflows |
| Searchable Item | Frontend interaction suite and native keyboard/pointer workflow: names, case, empty results, Domain/Source invalidation and deliberate ordering |
| UI semantics | Existing Base/partial, hidden empty categories, progressive Details, neutral deltas and correct preview identity tests; native screenshots |

Deliberate boundaries remain A/B within one domain, player-controlled contributions rather than
final stats, no automatic winner or combat simulation, and no expected proc values. Formation
ranking/overlap is symbolic; a single Nature must support simultaneous Self contributions.
Unsupported mechanics, insufficient opponent context and broken references remain explicitly
unknown/unavailable. The eight-predicate symbolic projection bound retains source facts without
asserting a combined delta. Only recorded catalogue stages are offered; unavailable R2 or
UNSPECIFIED never becomes BASE. Comparison selections are session-local; Saved storage changes
only through the existing explicit Saved actions.

Final validation commands and results (TEMP/TMP both set to `target/compare-close-temp`):

| Command | Result |
| --- | --- |
| `cargo test --workspace` | 1,120 passed, 0 failed, 29 explicitly ignored; 106 target/doc-test result groups |
| `cargo test -p engine --test comparison --test comparison_profiles` | 24 passed (5 common + 19 profiles), also included in the workspace total |
| Application comparison target in the workspace suite | 15 passed; together with engine, 39 comparison-specific Rust tests |
| `npm test -- --maxWorkers=1` | All 47 files and 689 tests passed, including 27 comparison UI/interaction tests |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo fmt --all --check` | Passed |
| `npm run format:check` | Passed |
| `npm run tauri -- build --debug --no-bundle` | Passed, including its `npm run build` TypeScript/production frontend step |
| `npm run test:desktop` | Full suite completed: 31 passed / 2 failed / 0 skipped (33 tests) |
| `git diff --check` | Passed |

The first full frontend run used two workers while Rust was compiling and reported one 5-second
Accessory Generator test timeout (688 passed / 1 timeout). The entire frontend suite was repeated
after the heavy builds, with one worker and the original timeouts/assertions, and all 689 passed.
No test was weakened or altered to hide a failure. Rust's ignored cases were already marked
opt-in: release benchmarks/extended audits and two tests requiring an explicit copied real
profile. No real profile was used.

All four comparator-native workflows passed on the normal rebuilt executable,
`target/debug/unlimited-ninja-desktop.exe`, including immutable captures, exact previews, complete
Ninja gear, defensive equivalence and lowest-HP scenarios. The full native run and screenshots
are under `target/desktop-smoke-jR9Jp2`; its log is `target/comparison-close-native.log`.

The two native failures are existing startup diagnostics, outside comparison:

- `real desktop renders corrupted SQLite without replacing it` expects `Invalid catalogue data`.
- `real desktop renders unavailable database directory` expects `Database unavailable`.

Both instead display `Status help could not be loaded. [object Object]` from
`frontend/src/status-help/runtime.tsx:74`. `RuntimeStatusHelp` gates children before `App` or the
comparison provider mounts and formats the structured IPC error with `String(e)`. Its blob is
identical to HEAD (`b1fe7fa0aa314102f84004cbe464b450d30db0e9`); `main.tsx` is also unchanged.
The original assertions and this unrelated subsystem were preserved. The comparison feature is
validated; the complete native application gate remains red until that independent diagnostic
bug is addressed. The Vite chunk-size notice and Windows incremental-cache hard-link fallback
are build notices, not new compiler/lint failures.

Working-tree audit compared SHA-256 hashes with the state before this pass. The pre-existing
README, session notes, CURRENT-STATE, Guided Discovery source/tests, Android plan/report and all
catalogue/data/asset files retain their contents. Test databases and screenshots live only in
isolated ignored `target/` profiles. No staging, commit, branch change, catalogue or schema change
was performed. The working tree intentionally contains the comparator and the previously
existing unrelated changes; a comparator commit must select its own file set rather than
stage everything.
