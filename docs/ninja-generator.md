# Ninja Generator: final closure report

**2026-10-08 update, manually accepted and closed:** Ninja searches in the
desktop now run cooperatively in resumable batches, with exact relation reuse and explicit
completion/cancellation. The historical closure below describes the original bounded route.
See [the current implementation report](reports/2026-10-08-ninja-generator-progressive-search.md)
for status/count contracts, validation and resource limits. Legacy synchronous engine APIs,
Maximum and lazy refinement retain their existing bounded contracts.

**ACCEPTED AND CLOSED (2026-10-05).** The user accepted the final manual test and authorized
`feat(generator): add ninja generator` (resolve its full hash with Git). No milestone number is
assigned. Implemented against `dea36cb445087897e0083689daad3f99f8cc0865`.
No next work is started. Historical validation rounds below are preserved as evidence; the final
closure section identifies the checks for the exact committed code.
Visible hierarchy: Ninja Result → Build Families → Combined Profiles → Concrete Builds.
Only complete static builds are generated. Requirements retain their predicate and never imply
maximization or sorting by a stat.

## Architecture and decisions

The engine owns a new `ninja_generator` module instead of composing existing Generator pages.
It reuses explicit gear pools, canonical piece/effect/bonus primitives, ContributionKind resolution,
Generic Attack applicability, comparator semantics and the precision projection primitive introduced
by Single-Stat Maximum. It does not reuse Maximum's objective/ranking. Existing Equipment,
Accessory and Maximum solvers and pages remain unchanged.

For each eligible Ninja/Awakening/Nature context:

1. Evaluate the canonical static Ninja baseline; retain requested projections and signed residuals.
2. Prepare compatible local gear choices with exact physical selections and effective bonus metadata.
   Group by coverage mask, requested contributions and mechanical signature.
3. Certify coverage, contribution constraints and conservative lower/upper bounds. A baseline pass
   alone does not prove universal gear acceptance: negative contributions and relevance still matter.
4. If the full predicate holds over the safe envelope, count coverage without expanding structures.
   Otherwise compute exact projected gear distributions through coverage DP.
5. Partition Equipment vectors by identical accepted Accessory-vector sets. These rectangles are
   disjoint; multiplicity is sum(Equipment counts) × sum(Accessory counts).
6. Refine only the selected family into mechanical profiles; recover variants by counted coverage
   graphs/unranking, skipping entire branches rather than enumerating preceding builds.

Restricted queries join contribution states, never a concrete gear Cartesian product. Broad queries
preserve Universe references through the family level. Bounds certify impossibility/universality;
independent maxima never assert simultaneous multi-stat feasibility. Full immutable snapshots keep
conditional metadata/provenance recoverable through exact selections and the canonical inspector.
Conditional activation, HUD formulas and final attribute conversions are absent from acceptance.

## Query and DTO contracts

Definitions: `engine/src/ninja_generator/{query,count,search,index}.rs`, application requests in
`application/src/ninja_generator.rs`, frontend mirrors in `frontend/src/ninjaGeneratorApi.ts`.

| DTO                      | Important fields / meaning                                                                                                                            |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `NinjaGeneratorQuery`    | Explicit `ninjas`, `equipment`, `accessories`, `compositions`, `accessory_scope`, `accessory_source`, `accessory_relevance`, `match_mode`, `criteria` |
| `NinjaPool`              | Ninja IDs, Awakening stages, Natures; unavailable contexts excluded without fallback                                                                  |
| Equipment/Accessory pool | Exact `{set_id,piece_id,stage}` candidates; supports reduced/synthetic pools independently of catalogue All                                           |
| `SearchDto`              | Opaque session ID, identity results, context preflight, resolved dimensions, work counters                                                            |
| `NinjaResult`            | ID/role/type, independently certified family/build counts, eligible/baseline-pass context counts                                                      |
| `PreflightContext`       | Exact context, baseline vector, signed residuals, baseline predicate, status, optional gear-state sizes/issue                                         |
| `BuildFamily`            | Session-local ID, exact context, source summaries, universal flag, concrete count, independent profile count                                          |
| `CombinedProfile`        | ID/context, baseline, Equipment/Accessory profiles, total requested vector, concrete count                                                            |
| `DomainProfile`          | Set/slot signature, effective bonus thresholds/pairs/stages, requested source vector, concrete count                                                  |
| `ProjectionValue`        | Signed decimal-string micro-units and presence; absent differs from explicit zero                                                                     |
| `CertifiedCount`         | `status`, decimal-string `value` or null: EXACT / PENDING / NOT_CERTIFIED / INCOMPLETE                                                                |
| `ProfilePage`            | Offset/items, count, has_more, optional issue and work                                                                                                |
| `ConcretePage`           | Decimal-string offset, exact ManualNinjaBuild items, count, has_more, work and per-item bound presentation read models                                |

BigCount uses arbitrary-precision BigUint; concrete offsets/counts never pass through JS Number.
Bounded structural IDs/offsets/work counters use ordinary integers. Unknown counts are null, not zero.
Partial certification keeps known families navigable but leaves identity aggregates not certified.
Exact zero means certified impossibility. INCOMPLETE is reserved in the contract; current budget
exhaustion reports NOT_CERTIFIED.

Empty requirements are universal; empty context selections have no eligible contexts. Empty
compositions are rejected, not silently All. Accessory source/relevance reuse existing semantics:
EverySetContributes applies its per-element favorable net-contribution rule to the selected source
and requirements. Equipment remains AnyValid.

Combined Profile equivalence includes exact context, displayed Equipment structure/effective bonus
stages, Accessory slot ownership/effective pair/full-bonus state, and exact per-source requested
vector with kind/presence. Equal totals alone do not merge profiles. Unrequested stats do not split
them. Rounded StageProfile keys provide no equivalence proof. Families guarantee the complete
ALL/ANY predicate, not each ANY disjunct, and display no witness stats as invariants.

## API and session lifecycle

| Tauri command                 | Request under `request`                        | Response                                                                               |
| ----------------------------- | ---------------------------------------------- | -------------------------------------------------------------------------------------- |
| get_ninja_generator_options   | none                                           | Ninjas, available stages/Natures, typed stats, All gear pools, compositions, set names |
| start_ninja_search            | {query}                                        | SearchDto                                                                              |
| get_ninja_families            | {session_id,ninja_id,offset,limit}             | BuildFamily[]                                                                          |
| get_ninja_profiles            | {session_id,family_id,offset,limit}            | ProfilePage                                                                            |
| get_ninja_concrete_builds     | {session_id,family_id,profile_id,offset,limit} | ConcretePage                                                                           |
| inspect_generated_ninja_build | {session_id,family_id,profile_id,offset}       | Existing canonical read-only NinjaBuildDto                                             |

Application requests reject unknown fields. Inspector resolves a server-owned variant rather than
trusting a client build. Open in Builder needs no write API: App atomically copies the exact build
to the draft without saving a Ninja.

A separate Ninja SearchSlot owns snapshot, query/pools, prepared domains, baselines, compressed
families and recovered graphs. Profile/concrete DTO caches retain up to 256 pages each; eviction
does not discard indices. Cached profile pages refresh counts after subsequent exhaustion. First
pages require one-item lookahead, not full profile counting. Publication is latest-wins; replaced
IDs return SESSION_EXPIRED instead of restarting. App owns UI state/request serial, rejects stale
answers, and retains context/selection/pages through Builder navigation. Edited forms retain the
applied result/query and display a changed-form message until Generate is requested.

Snapshot capture uses the shared catalogue holder. Heavy work uses spawn_blocking outside its
lock and the shared compute gate. No cancellation API or old-Generator changes were introduced;
stale running work can finish before newer work enters the gate. Sessions are memory-only.

## Precise UX description

The new navigation entry opens a collapsible Query and scopes panel. Ninja pool supports All,
current roles and manual identities. Awakening/Nature have independent checkbox multiselections
with Select all / Clear all. BASE and NONE are visibly checked initially and sent explicitly.
Available stages come from the catalogue. Equipment reuses Standard/Advanced composition controls;
Accessory ActivePairs/AllComplete scope, source/relevance and typed ALL/ANY criteria are explicit.
Initial gear producers are All; reduced pools are supported by the engine/API.

Only the current result level renders detailed cards. Ninja cards show portrait/name/role/type,
counts and baseline summary, with applied requirements above them. Ninja Results include only
identities with at least one found valid Build Family. Exact zero-family candidates remain in
preflight but do not appear in the normal grid. The heading distinguishes, for example, 18 Ninjas
with valid builds from 81 candidate Ninjas; those 18 yield two pages, not nine. There is no optional
zero-results toggle. Counts are compared as BigInt, never JS Number. A successful certified context
also proves membership when other contexts leave the identity aggregate uncertified; unknown
candidates without found families do not masquerade as zero or as valid builds. Empty states
preserve the distinction between exact no results and uncertified counts.

Ninja Results show ten valid identities per page, with Previous / Page X of Y / Next in the results
header; wide layouts show five columns. Paging slices the filtered canonical identity list already
in the session and makes no solver request.
The page survives Family/back and Builder navigation; new Generate resets it to page one.
Select Ninja → ten families;
select Family → five Combined Profiles; request variants → six Concrete Builds. Breadcrumbs keep
selection/pages. Families show exact context/count/source summaries/full-predicate guarantee.
Universal labels read “Any compatible loadout” and “Any valid loadout”; structures stay unexpanded.
Family/Profile numbers are canonical navigation positions, never best-build rankings.

Profiles show named structures/effective bonuses and requested dimensions only, with a Ninja /
Equipment / Accessories / Total table, kind and presence. Concrete cards show fourteen selections
as image tiles with exact stages. Equipment uses six responsive columns; Accessories retains
Force/Chakra/Agility/Power groups with actual active/inactive pair states. Images use Media and
the shared DetailsPopover/LoadoutPreview, bound to the real Ninja context. Technical piece IDs
are kept out of the normal cards. Inspect build stays inside Generator as an inline panel below
the selected card's actions; all visual piece tiles/hovers remain mounted. It embeds the existing
read-only NinjaResults tabs for active/static bonuses, summary, conditional effects and
ledger/provenance, with no editing/save actions. Close removes only that panel and restores the
captured concrete scroll position. Only Concrete Builds offer Open in Ninja Builder. Existing draft replacement uses its confirmation; accepting copies the entire
context and both gear sides. Returning retains Generator state. No Family-level Open action exists.

## Validation

Engine tests use an independent small-pool brute-force oracle through the full canonical Ninja
evaluator; they compare complete lazy membership/counts and assert disjoint partitions. Coverage:
pools/multiselect/unavailable stage, weapon compatibility, ALL/ANY, signed residuals, baseline plus
relevance/source, Generic Attack, cap/kind separation, absent/explicit zero, negative/nonmonotonic
bonuses, Standard/advanced compositions, both Accessory scopes, universal/impossible predicates,
counts above u64, original epsilon, requested-only exact profile subdivision and honest limits.

Application tests cover own-session reuse/caching, exact complete builds, canonical read-only
inspection with conditional provenance, unchanged snapshot/repository and replaced session IDs.
Frontend tests cover multiselect queries, progressive disclosure, BigInt/presence, late query/page
answers, clear context selections, inspector without draft mutation, exact App draft copying,
return navigation and edited-form/applied-query separation.

Reproduce from repository root:

```powershell
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo fmt --all -- --check
npx vitest run --config frontend/vite.config.ts --configLoader runner --maxWorkers 1
npx tsc -p frontend/tsconfig.json
npx vite build --config frontend/vite.config.ts --configLoader runner
npm run format:check
cargo test -p engine --release --test ninja_generator_measurements --offline -- --ignored --nocapture
```

Vite runner avoids the bundled-config temporary-path issue in this sandbox. Measurements are
opt-in; there are no machine-dependent time assertions.

Initial milestone results: workspace Rust regression passed; Ninja-specific engine tests 12/12 and application
integration 1/1 (including refresh of a cached pending count after certification). Frontend 362/362
across 18 files, including seven Ninja Generator tests. Clippy all targets with warnings denied,
Rust/Prettier formatting, TypeScript and the production Vite build passed. An initial concurrent
frontend run timed out in three existing Equipment/Accessory tests at their unchanged five-second
timeout while Rust compiled; the complete one-worker rerun passed without changing those tests.
Vite still reports its nonfatal bundle-size warning (724.43 kB main JS chunk).

## Real catalogue measurements

Windows release build, Intake: 81 Ninjas / 55 Equipment sets / 49 Accessory sets. BASE/NONE,
all Equipment compositions, AllComplete Accessories, TotalAccessory, AnyValid, ALL. Subset is
the first three catalogue identities; small pools additionally use the first three sets per gear
side. UI defaults are narrower. Counts below concern these exact benchmark queries only.

All family/concrete counts below are certified. E/A states count complete requested projections,
not physical loadouts; universes bypass them. Profile timing builds the first five profiles plus
lookahead of the first canonical family, not its entire index; its count remained PENDING in every
case. Concrete timing recovers six builds of its first profile. Warm repeats engine unranking;
the application additionally caches the DTO page.

| Query                                              | Ninjas / baseline pass | Families | Concrete builds             | E / A states | Search ms | Profiles ms | Concrete / warm ms |
| -------------------------------------------------- | ---------------------- | -------- | --------------------------- | ------------ | --------- | ----------- | ------------------ |
| No requirements, All                               | 81 / 81                | 81       | 824149017292202950707380224 | bypassed     | 5400.90   | 88.79       | 0.227 / 0.134      |
| Damage Rate ≥ 50, All                              | 81 / 81                | 81       | 824149017292202950707380224 | bypassed     | 5647.34   | 103.85      | 0.201 / 0.160      |
| Damage Rate ≥ 90, All                              | 81 / 25                | 184      | 348437097734365006423026070 | 35 / 31      | 7524.20   | 334.63      | 0.162 / 0.090      |
| Damage Rate ≥ 90, Support                          | 38 / 6                 | 102      | 60297321092633213955244586  | 35 / 31      | 1727.08   | 318.90      | 0.110 / 0.089      |
| Damage Rate ≥ 300, subset                          | 3 / 0                  | 42       | 12147584656160              | 35 / 31      | 3714.87   | 279.96      | 0.232 / 0.202      |
| CC Resistance ≥ 120, subset                        | 3 / 0                  | 27       | 468917359356211455049       | 10 / 69      | 4015.27   | 263.79      | 0.129 / 0.121      |
| CC Resistance ≥ 220, subset                        | 3 / 0                  | 6        | 12316010106                 | 10 / 69      | 3955.59   | 276.42      | 0.130 / 0.091      |
| Speed Flat ≥ 80,000, subset                        | 3 / 0                  | 3        | 3738579211506969030426624   | 58 / 1       | 3584.93   | 207.00      | 0.032 / 0.016      |
| DR ≥ 160 + CCR ≥ 200 + Speed Flat ≥ 80,000, subset | 3 / 0                  | 26       | 226356700908                | 2434 / 962   | 8367.72   | 1663.82     | 0.176 / 0.267      |
| DR ≥ 90, small gear pools                          | 3 / 1                  | 3        | 19131876                    | 7 / 1        | 43.65     | 3.08        | 0.020 / 0.008      |

Largest process peak working set: 305,176,576 bytes (291.04 MiB), cumulative high-water across the
sequential engine benchmark including catalogue loading, not isolated per-case or desktop memory.
Old/new sessions can temporarily overlap during publication; full-desktop replacement peak was
not measured. Universal preparation still costs seconds because recoverable local choices and
coverage are prepared, without enumerating structures. Multi-stat search used 1,629,966 state work
units / 13,759,718 valid transitions; first refinement used 511,966 state units. Bottlenecks are
preparation, multi-stat projected states and first recovery graphs; subsequent unranking is cheap.
More contexts/dimensions or finer slot-stat projections may exceed certification budgets.

## Limits and explicit deviation

Default search/refinement budgets: 2 million preparations, 2 million state work units, 20 million
valid transitions. Search exhaustion is sticky. Recovery retention: 1 million memo states per
graph/source-profile index, 2,048 source profiles per such index, 2 million memo states across
the session. Pages allow 1..25 items; profile offsets are bounded at 100,000. These are resource
limits, not a top-N definition of valid builds. Exhaustion leaves exact family concrete counts
intact and marks the profile count not certified. Valid cached pages remain available. State caps
are not a byte-exact memory ceiling.

One numeric limitation goes beyond the requested product design: projected primitive amounts must
be exactly representable on the supported micro-unit and binary grid (multiples of 1/64), and
absolute accumulation envelopes must fit the checked range. This proves grouped sums equal
canonical f64 accumulation regardless of grouping/order, avoiding false exact profile equivalence.
A future projected primitive 0.1 returns UNSUPPORTED_PRECISION, never silent rounding/zero.
Measured current Intake primitives are supported. Arbitrary finite thresholds still use canonical
comparator/epsilon. Supporting arbitrary binary primitive values needs a broader exact accumulator
and proof; this milestone reports that case honestly instead of certifying a rounded answer.

Initial UI produces All gear pools; engine/API accept reduced pools. No gear inventory/editor is
added. General All-Awakening/All-Nature performance and exhaustion of enormous profile indices
are not claimed; the exact all-context CC 230 query measured below is one specific data point. Generic Attack/relevance have differential correctness tests, not extra benchmark
rows. The initial milestone used frontend/component/App tests and production compilation; the
subsequent UI correction below adds native desktop verification. Sessions are not persisted across
restarts.

## UI correction: scrolling, scopes and Ninja pagination

No engine, application, Tauri contract or query semantics changed in this correction. The fixed app
shell uses 100vh with overflow hidden and a 70px header. Ninja Generator lacked a bounded scrolling
flex child, so tall content was clipped by the shell. Its root now uses flex: 1, min-height: 0 and
overflow-y: auto. Every result/detail level shares that root; the sidebar/header stay fixed.

Query and scopes now has three naturally sized scope groups with aligned controls, responsive
columns and full-width Static requirements below. Standard compositions are three equal columns;
Advanced compositions occupies a separate row. Checkbox widths are explicitly restored inside
Ninja Generator to avoid the global full-width input style separating boxes from their labels.

Validation for this correction:

- Ninja Generator frontend suite: 23/23 passed, including all result counts 0 through 11, 30 and 81,
  all pager boundaries, canonical order, no API calls for paging, Family/back retention and new
  Generate reset. Existing inspector, exact Builder draft and late-response tests also pass.
- Complete frontend regression: 378/378 passed across 18 files (one worker, 207.91 seconds).
- TypeScript, Prettier and the real Tauri Debug executable build passed.
- Manual native desktop query: All Ninjas, BASE/NONE, Standard Equipment, ActivePairs Accessories,
  no requirements: 81 identity results, Page 1 of 9. Wheel scrolling reaches lower cards while the
  sidebar/header stay fixed. Query open and collapsed were inspected.
- `node --test tools/ninja-generator-ui-smoke.mjs`: 1/1 passed (59.81 seconds), using the compiled
  executable, real Tauri IPC and an isolated Intake database, without mocked results. It verifies
  wheel scrolling with content taller than the viewport in query open/collapsed, Ninja Results,
  Family detail, Combined Profiles, Concrete Builds and the inspector; fixed shell coordinates;
  ten cards / two rows of five at 1920px; and page two retained through Family/back. It also checks
  no page errors and byte-identical catalogue contents after inspection.

Reproduce the frontend suite with
`npx vitest run --config frontend/vite.config.ts --configLoader runner frontend/src/NinjaGenerator.test.tsx`.
Build the Debug executable before running the opt-in Windows smoke test; it creates isolated,
ignored artifacts under target/ninja-ui-*. The latest successful run generated screenshots at
`target/ninja-ui-zRjiaC/query-layout.png` and `target/ninja-ui-zRjiaC/ninja-results.png`.

## Concrete Build presentation correction

Only the Concrete Builds presentation and its additive application read model changed in this
round. Solver, query, Families, Combined Profiles, counts and canonical enumeration are unchanged.

`ConcretePageDto` preserves all original page fields and adds `presentation`, one entry per exact
`ManualNinjaBuild` in the same order. Each entry contains described Equipment/Accessory slots,
`asset_id`, canonical Accessory `pair_family`, bound `PiecePreviewDto` values and real
`BonusStatusDto` pair states. Equipment has no pair family. The shared pair status DTO uses human
slot labels; grouping uses canonical slot membership rather than comparing those labels to enum
codes. Media IDs come from the manifest's ItemImage binding, without filename inference.

The existing canonical Ninja Builder evaluator builds these read models against the search
session's immutable snapshot and each concrete item's exact Ninja/Awakening/Nature. Only the
requested concrete page is evaluated; cached pages retain the presentation. Read-model DTOs gain
Clone implementations for that cache without changing their existing serialized contracts.

`NinjaConcretePieces` reuses `Media`, `DetailsPopover`, `LoadoutPreview`, `PopoverProvider` and the
existing Generator/Builder slot and pair styles. Equipment shows six responsive tiles; Accessories
shows FORCE, CHAKRA, AGILITY and POWER with both actual selections and active/inactive status,
including AllComplete mismatches. Tiles show image, slot, piece/set names and the exact stage code;
technical piece IDs remain out of the normal card. A preview is bound to its own build and page.

Inspect build still uses the same read-only evaluator and Open in Ninja Builder still copies the
exact draft. An explicit Close inspector action restores the same concrete page and scroll offset.
Hover previews neither navigate nor invoke inspection.

Validation:

- Complete frontend regression: 382/382 passed across 19 files (one worker, 207.17 seconds).
- Concrete Pieces and Ninja Generator suites: 27/27 passed. Coverage includes 6+8 exact assets,
  BASE/R1/R2, hidden technical IDs, both shared hovers, active/inactive bonuses, distinct previews
  for builds sharing IDs, old-page preview cleanup, inspection scroll restoration and exact
  14-selection Builder draft.
- Application regression passed; the final Ninja Generator application test also passed after
  the pair-family addition. It compares presentation with canonical Ninja Builder evaluation,
  exact manifest binding/stages, cached pages and an AllComplete mixed-set inactive FORCE pair.
- TypeScript, Tauri Debug executable build and Clippy with warnings denied passed.
- Native executable smoke: 1/1 passed (69.95 seconds), real Tauri/WebView2/IPC and an isolated Intake
  catalogue. It checks all 84 catalogue images across six concrete cards actually load, both mouse
  hovers, unchanged scrolling/navigation, inspector closing at the same position and byte-identical
  catalogue data after inspection. Screenshots: `target/ninja-ui-Q1eyt4/concrete-builds.png`,
  `equipment-hover.png` and `accessory-hover.png` in the same directory.
- Manual native desktop review at 1280x882: All Ninjas, BASE/NONE, Standard Equipment, ActivePairs
  and no requirements produced 81 Ninja identities. Kamado Nezuko's first profile has seven exact
  builds, six on page one. All six Equipment and eight Accessory images rendered; both shared
  previews were inspected. Build 2's Belt R2 preview showed its own R2 contribution while set
  bonuses remained BASE. Closing the read-only inspector after scrolling it to the top restored
  the original concrete card position. Several concrete cards remained reachable by wheel scroll.
  Exact Builder opening is covered by component/App tests; the final optional manual Builder click
  was interrupted by user input and was not counted as manual validation.

The native tests use an isolated installed catalogue so asset verification does not alter the
ordinary application profile. The ordinary Debug profile observed during review had unavailable
media, including Ninja portraits; its catalogue/media installation was not changed in this round.

## Files changed

New:

- `crates/engine/src/ninja_generator/{mod,count,query,projection,domain,search,index}.rs`
- `crates/engine/tests/{ninja_generator,ninja_generator_measurements}.rs`
- `crates/application/src/ninja_generator.rs`, `crates/application/tests/ninja_generator.rs`
- `frontend/src/{NinjaGenerator.tsx,NinjaGenerator.test.tsx,ninjaGeneratorApi.ts}`
- `docs/ninja-generator.md`
- `tools/ninja-generator-ui-smoke.mjs`
- `frontend/src/{NinjaConcretePieces.tsx,NinjaConcretePieces.test.tsx,ninjaConcreteFixtures.ts}`

Existing dependency/export/command/App/style/navigation wiring:

- `Cargo.lock`, `crates/engine/{Cargo.toml,src/lib.rs}`, `crates/application/src/lib.rs`
- `src-tauri/src/{generators,lib}.rs`
- `frontend/src/{App.tsx,style.css,i18n/en.ts}`
- Read-model cloning only: `crates/application/src/{preview,accessory_build}.rs`

No catalogue/data files, existing Generator solvers, Saved Ninja records or external diagnostics
were modified. The final closure additionally updates CURRENT-STATE.md and the next-session
handoff; only feature source, tests and documentation enter the commit.


## SUPPORT CC Resistance audit and inline inspector (2026-10-05)

No solver correction was justified. The exact reported query was reproduced against the current
Intake catalogue: BASE/AW1/AW2/AW3, FIRE/WATER/EARTH/WIND/THUNDER (excluding NONE), complete gear
pools, Equipment 6/4+2/2+2+2, Accessories ActivePairs / TotalAccessory / EverySetContributes,
ALL, CC Resistance >= 230 percentage points. All 895 eligible contexts reach the solver.
Baseline satisfies 0; certified universes 0. No result in this audit is incomplete/unknown.
Instrumentation ran on an engine copy outside the repository, in release mode.

| Ninja pool | Candidates | Eligible / solver contexts | Satisfiable contexts | Impossible contexts | Time ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| All | 81 | 895 | 476 | 419 | 5,780 |
| Support | 38 | 410 | 16 | 394 | 1,624 |
| Kamado Nezuko | 1 | 10 | 0 | 10 | 1,605 |
| Natsu Dragneel | 1 | 15 | 0 | 15 | 1,586 |
| Otsutsuki Jigen (Assaulter) | 1 | 10 | 10 | 0 | 2,031 |
| Jugo Sage (Vanguard) | 1 | 20 | 20 | 0 | 2,070 |

All 38 Support identity DTOs (counts and baseline/context summaries) match exactly between All
and Support-only sessions. They are not all zero: Awakened Mitsuki represents 24 families /
27,480,786 concrete builds; Uchiha Madara (Moon's Eye) represents 56 / 3,151,219,524. Controls:
Jigen 64 / 120,919,371,848; Jugo 120 / 2,957,853,040.

Binding and compression audit:

- The full Equipment pool has 512 candidates: 192 weapons and 320 other-slot selections. Each
  weapon kind has 64 (55 BASE, 1 R1, 8 R2). All 64 Scroll candidates survive Support compatibility
  and normalization; 384 distinct selections remain. Assaulter/Vanguard retain 448 selections.
- Compatibility is checked for each candidate with the actual actor, BEFORE local states/families
  are folded. There is no unbound-family representative whose Kunai can discard a Scroll sibling.
  Counts, witnesses and lazy recovery all use these compatible member lists.
- With the selected compositions: Support Equipment coverage = 8,305,344 complete compatible
  loadouts; controls = 16,610,688. These collapse to 10 query contribution states, CC range 0..50.
- Accessories have 402,377 complete relevance-valid loadouts and 67 projected states, CC range
  15..141. These are exact complete-loadout projections with EverySetContributes applied.
- The relation considers 10 x 67 projected contribution pairs per context, rather than concrete
  loadout products. Nezuko and Natsu have no valid pair at 230. Their best baseline is 25, so
  total <= 25 + 50 + 141 = 216. Naraka Path Pain, Miko Shion and Mitsuki have no static CC baseline
  contribution in these contexts, so total <= 191. These bounds are for this single criterion;
  independent stat maxima are not used to assert multi-stat feasibility.
- A recovered Natsu BASE/FIRE witness at 216 has Guren Scroll + Armor (2), Oblivion Headband /
  Cloak / Boots / Belt (4), Yaksa FORCE, Summoning CHAKRA, Sarutobi Attack AGILITY and Summoning
  POWER; all BASE. Canonical evaluation confirms baseline 25, Equipment 50, Accessories 141.
- Nezuko's 25 baseline applies to FIRE/WATER/EARTH; WIND/THUNDER have absent CC, not present zero.
  Natsu has 25 in all 15 eligible contexts. Dynamic/conditional effects are not activated.
- Gear cache fingerprints distinguish weapon class and applicable role/nature/actor selectors.
  Cache ownership is a NinjaSearch instance. Application query identity serializes the full query
  including NinjaPool; new Generate creates a new session. Old session indices expire. Both
  application latest-ticket and frontend serial checks reject old responses.

Permanent regression coverage added (no engine implementation changed):

- Real Intake reduced pools: BASE Guren/Oblivion, all three weapon kinds (16 candidates), plus
  the witness's eight Accessories and two Summoning FORCE alternatives (10 candidates).
  Six identities, the reported multiselect contexts/scopes/relevance, 230 and 216 thresholds;
  full compatible enumeration through canonical evaluators is the independent oracle.
- Generator concrete sets equal brute force in mixed pools, Support-only and manual selections;
  family partitions do not overlap and exact counts equal recovered cardinalities.

| Identity | Reduced-pool builds >= 230 | Reduced-pool builds >= 216 |
| --- | ---: | ---: |
| Kamado Nezuko | 0 | 90 |
| Natsu Dragneel | 0 | 225 |
| Awakened Mitsuki | 180 | 342 |
| Uchiha Madara (Moon's Eye) | 342 | 412 |
| Otsutsuki Jigen | 816 | 1,144 |
| Jugo Sage | 1,240 | 1,880 |

- Synthetic mixed-weapon family: canonical unbound Kunai plus Shuriken/Scroll siblings, BASE/R1,
  identical requested contributions and different unrequested HP, including a duplicate Scroll
  pool entry. Support retains 64 exact concrete builds; controls 128. Each has one family and
  one Combined Profile. Family/profile counts and exhaustive lazy unranking match the oracle;
  no incompatible witness/member appears.
- Application changes the pool from Assaulter/Vanguard to Support and checks new contexts plus
  expiration of old family/profile indices. Frontend tests reject late responses after pool changes,
  including late inspection responses.

The visual regression was a frontend conditional branch replacing concrete cards with textual
selections while inspected. Inspect now appends the existing read-only NinjaResults beneath the
selected card's actions. The same cards, images, piece previews and PopoverProvider stay mounted;
Close removes only the inspector and restores the captured concrete scroll offset. No backend DTO,
query, count, ordering, Builder action, saved record or solver behavior changed. Only the inspected
concrete rank was added to frontend session state to attach the panel to the correct card.


Validation for this round:

- `cargo test -p engine -p application --offline`: 506 passed, 0 failed, 14 existing opt-in tests
  ignored; 45 test/doc-test executables. Targeted Ninja Generator engine differential suite also
  passed all 14 tests after strengthening profile-count/recovery assertions.
- Frontend complete suite: 383 passed across 19 files. TypeScript and focused Prettier checks pass.
- Debug executable rebuilt successfully at `target/debug/unlimited-ninja-desktop.exe`.
- Native Tauri/WebView2 isolated-catalogue regression passed, 60.62 seconds. Six concrete cards,
  all 84 images loaded. During inspection it explicitly verifies the original piece DOM element
  remains mounted, all cards/images persist, Equipment and Accessory hovers remain contextual,
  opening preserves scroll, and closing restores scroll/page. Catalogue bytes remain unchanged.
  Screenshot: `target/ninja-ui-DOWTZW/concrete-inspector.png` (visually reviewed); related original
  concrete and hover captures in the same directory.
- At this historical review round, `git diff --check` passed and the milestone remained
  uncommitted: 11 modified tracked files, 19 new files, 0 staged, based on
  dea36cb445087897e0083689daad3f99f8cc0865. The final closure supersedes that status.

This round touches only NinjaGenerator.tsx, its tests, style.css, Ninja Generator engine/application
regression tests, the native UI smoke, and this diagnostic document. That review round did not
create a commit; the final closure is authorized separately.


## Closed scope and future work

Ninja Generator is complete for its accepted static-only scope. It generates exactly one Ninja
context plus six Equipment and eight Accessories, never a partial/manual build. Ninja pools,
Awakening/Nature selections and gear pools/scopes are explicit query inputs. Visible families are
separate for each exact context. Requirements preserve ALL/ANY, comparator/epsilon, presence,
ContributionKind and Generic Attack applicability; they never introduce an optimization ranking.
Combined Profiles claim invariance only for displayed structures/bonus states and requested exact
source projections. Counts remain arbitrary-precision strings with independent certification
states; valid concrete variants are recovered lazily through disjoint compatible partitions.

The following are deliberately not implemented:

- Final HUD stats, Agility -> final Speed, attribute -> final Attack/Defense or unknown game formulas.
- ScenarioEvaluator, combat simulation or activation of conditional/dynamic buffs, including
  after being attacked, after skill, HP-loss or other trigger scenarios.
- Ninja Maximum (Equipment/Accessory Single-Stat Maximum remain separate and closed).
- Owned, Wishlist, Inventory or a gear-pool editor; the API accepts explicit pools, while the current
  gear UI produces All. Ninja UI supports All, roles and manual identities.
- Formation Builder/Generator, four-position search or evaluation of formation-dependent effects.
- Multi-objective optimization, Pareto or threshold-driven optimization/sorting.

Conditional effects and full source/provenance metadata remain in the immutable snapshot and
exact canonical read models. They can be inspected but are not activated or counted by this
search. Work/retention, supported numeric projection and session lifetime limitations above remain
explicit. No heuristic discards valid solutions to hide combinatorics; unsupported/unresolved work
is reported as not certified rather than zero. No SUPPORT-specific patch exists.
## Final closure validation (2026-10-05)

The final diff was reviewed against the accepted Single-Stat Maximum commit. All 32 files
(13 modified tracked files, 19 new files) belong to Ninja Generator, its narrowly required shared
read-model integration, tests, permanent smoke/measurement tools or the three closure documents.
No catalogue, saved data, schema, existing Generator solver or SUPPORT-specific behavior changed.
The final review corrected formatting and three redundant borrows in new regression tests only;
production behavior remained the version accepted in the user's final manual test.

| Check | Final result |
| --- | --- |
| `cargo test --workspace --offline` | 595 passed, 0 failed, 14 opt-in tests ignored; 58 test/doc-test executables. |
| `cargo test -p engine --test ninja_generator -p application --test ninja_generator --offline` | Final formatted/lint-clean regression files: 14 engine + 1 application tests passed. |
| `npx vitest run --config frontend/vite.config.ts --configLoader runner --maxWorkers 1` | Entire frontend: 387 passed across 19 files, 214.37 seconds. |
| `npx tsc -p frontend/tsconfig.json` | Passed. |
| `cargo fmt --all -- --check` | Passed. |
| `npm run format:check` and separate Prettier check for `tools/ninja-generator-ui-smoke.mjs` | Passed. |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | Passed. |
| `npx vite build --config frontend/vite.config.ts --configLoader runner` | Passed; existing large-main-bundle advisory remains non-fatal. |

An initial parallel frontend run hit the unchanged five-second timeout in an existing Accessory
Generator test while Rust was compiling. No timeout or test semantics were relaxed; the complete
single-worker rerun above passed. Rust lint fixes were confined to the new test oracle.

The last native Tauri/WebView2 smoke is the 60.62-second isolated-catalogue run recorded above:
visual Concrete Builds, contextual Equipment/Accessory previews, inline read-only inspection,
scroll/navigation and exact Builder handoff are the same production code being closed. After
that smoke the only product change was frontend Ninja Results filtering/pagination over found
valid families. The final full frontend suite covers zero/positive/uncertified counts, valid-only
pagination, new queries and retained navigation; the user accepted the final executable manually.
No costly native repeat was required by that scoped change. The debug executable was rebuilt
after the final filter; release executable and real profile were not updated.

Permanent SUPPORT regressions remain: mixed All versus Support versus manual pools, independent
reduced-pool canonical brute force, Scroll/Kunai/Shuriken compatibility, mixed compatible and
incompatible family variants, exact family/profile/concrete counts and lazy recovery, pool/session
replacement and rejection of late responses. The reported 230% impossible cases remain correctly
excluded without a solver patch.

Artifact audit: no tracked path under `target/`, `tmp/`, `temp/`, `dist/`, `frontend/dist/`,
`src-tauri/gen/` or `node_modules/`. The debug executable, screenshots, logs and raw benchmark
outputs remain ignored and are excluded from the commit. Scratch prototypes remain outside the
repository. Only permanent opt-in measurement source and smoke source are included. Closure
commit: `feat(generator): add ninja generator`; resolve the hash from Git history. The two handoff
documents are `docs/CURRENT-STATE.md` and `START-HERE-NEXT-SESSION.md`. No next work is started.
