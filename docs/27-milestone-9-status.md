# Milestone 9 — Accessory Generator

Implemented 2026-10-01 on top of M8.1 (`7782de7`), pack 0.6.0 unchanged. **Implemented and checked; awaiting the user's manual review. NOT closed, no closure commit.** Design: [ADR-033](adr/ADR-033-accessory-combination-generator.md). The contracts it applies: [ADR-031](adr/ADR-031-equipment-combination-generator.md) and [ADR-032](adr/ADR-032-equipment-generator-state-aggregation.md).

## Purpose

The Accessory Builder's semantic filters answer "which pair (or which full set) gives at least X?" about existing sets. The Accessory Generator answers a different question: **which COMPLETE eight-piece loadouts satisfy my criteria globally?** The results are loadouts of `Headband, Necklace, Pendant, Amulet, Bangle, Bracelet, Gloves, Ring`, with pieces of different sets at different stages, found by an exact constraint solver (no score, no ranking, no "best build").

## Product decisions applied

| Decision | In M9 |
| --- | --- |
| Active pairs only | Every Force, Chakra, Agility and Power pair of a result has both pieces from one set and a really recorded pair bonus. `DifferentSets` and `NoBonusRecorded` pairs are valid in the domain and the Builder but outside this search. No mixed-pair checkbox or placeholder exists. |
| Structural Combination | The set of each of the four pairs, in the order of the families. `Force = A, Chakra = B` is not `Force = B, Chakra = A`; never "A x4, B x2". |
| Full Set | Derived: `[A, A, A, A]` means eight pieces of A and may activate A's full-set bonus (none if A records none). |
| Contribution source | `Set bonuses` (default) or `Total accessory contribution`, a visible choice. |
| Relevance | `Any valid combination` (default) or `Every set used must contribute to at least one requested criterion`, a visible choice that changes the result space. |
| No distribution filters | `4`, `3+1`, `2+2`, `2+1+1`, `1+1+1+1` none wastes a pair bonus; Equipment's Common/Advanced compositions were not copied. |
| Pool | Explicit input (`AccessorySelection`s); today the whole catalogue (`accessory_pool::catalogue_pool`). No Search Pool UI. |

## Step 0: selectors extracted from the evaluator (no behaviour change)

`evaluate_accessory_build_for` chose pair and full-set bonuses inline. They are now `engine::accessory_build::{select_pair_bonus, select_full_bonus, check_canonical_pair_bonuses}`, called by the evaluator and by the generator, so the rule is not duplicated.

Before touching it, `crates/engine/tests/accessory_selectors.rs` asserted what the suite had not: a homogeneous pair, a mixed-stage pair, `DifferentSets`, `NoBonusRecorded`, a bonus recorded only at BASE serving R1 pieces, the full set resolved from the pieces and not from the pair stages, a missing full-set bonus, `UNSPECIFIED`, malformed pair definitions and unknown references. It also fingerprints (FNV-1a) the evaluator's whole answer (every pair, the full set, the summary, the ledger) over the loadouts the real pack's five `(set, stage)` cells can form: **5^8 = 390,625** physical loadouts (a sample of 6,404 in the default run, all of them with `--ignored` in release, 20 s). The digests (`0xe3904e35cc1ed9e4` sample, `0xc246deac0164a8b7` full) were recorded from the evaluator BEFORE the extraction (commit `6af3d8e`) and are identical after (`29bbd59`): **0 discrepancies**. Five further tests check the selectors directly and against the evaluator over every stage assignment of Izanami's eight pieces.

## Architecture: four pair units

The eight slots are four canonical pairs. A pair bonus depends on its two pieces only, so the pairs are independent except for the criteria adding up, the full-set bonus and the listing order. The solver (`engine::accessory_generator`) therefore aggregates **pair units**, not slots (see ADR-033 for the details):

| Part | What it does |
| --- | --- |
| Prepare | Candidates per slot, bonuses and their static tallies (`grant_effects`), progression, and for each unit every physical pair of one set with a recorded bonus (`select_pair_bonus`), folded into classes with exact multiplicities. |
| `CriterionClass` | `None / BonusOnly / DirectPiece / Hybrid`, derived from the pool and the contribution source, never from stat names. `BonusOnly` criteria carry no sums. |
| Profile DP (`Dp::forward`) | Over the four units; state = chosen bonus of each unit + interned piece-fed sums + while pure the sorted stage positions of the pieces (what `select_full_bonus` consumes) + the favorable-piece mask when relevance needs it. Payload = exact multiplicity and canonically first path. Safe bounds (exact per criterion, plus the full-set bonus of the one set a prefix still belongs to). |
| Full set | At the last unit a pure state calls `select_full_bonus` with the eight stage labels. Never `min(pair stages)`. |
| VariantIndex | For ONE profile: a small state graph (members as edges, with the stage advancement of the pieces in the key); backward counts per listing group; windows are unranked by skipping whole branches. |
| Witness | Exact dominant variant on that graph, as ADR-032. |
| Reference | `engine::accessory_generator_reference` (feature `reference`): every complete loadout asked to `evaluate_accessory_build_for`; test oracle only. |

Production has no reference solver and no fallback to brute force. Shared with M8.1 (visibility only, no behaviour change): `Resolved`, `Tally`/`tally`, `FullIndex`, `fixed`/`on_grid`/`slack`, `WorkCap` and its constants, the hasher, `progression_level`, `VariantsSummary`, `CriterionClass`, `GeneratorError`, `MAX_CRITERIA`. The Equipment solver itself was not refactored.

## Results, ordering, cursors, counts

`Structural Combination`: best reachable query vector, then the canonical key (the set ids of Force, Chakra, Agility, Power). `Stage Profile`: query vector, then the levels of its active bonuses sorted from the most advanced down (the four pairs and the full set, no family favoured), then a canonical key. `Concrete Variant`: query vector, then the stage levels of the eight pieces sorted from the most advanced down, then the canonical key. `UNSPECIFIED` is level 0, never BASE. The cursor is a complete loadout, inclusive. Counts are exact multiplicities (u64, overflow is an error) and become "at least" when a walk reached a cap; `order_complete = false` says combinations may be missing and the order is partial. SearchStats are `states_processed`, `transitions_considered`, `states_pruned` and, new, `empty_pairs` (a family the pool cannot activate).

## Contribution source and the hybrid fixture

`Set bonuses`: criteria use only the active static effects of the Pair bonuses and the Full Set bonus. `Total accessory contribution`: also the direct stats of the eight pieces, all added with the Static Summary rule. The stats on offer depend on the source.

Synthetic hybrid set (`hybrid()` in the test support, not in the pack): Agility on the Bangle and the Bracelet (68,500 each), `+30,000` in the Chakra pair, `+30,000` in the Agility pair, `+27,000` in the full set; Power on its pieces and `+5,000` in its pair. Result for `[hyb, hyb, hyb, hyb]`: **Set bonuses = 87,000 Agility** (criterion class `BonusOnly`), **Total = 224,000** (`Hybrid`); the ledger parts are 2 pair + 1 full under the bonuses, plus the two pieces under the total; `fast_totals` equals the canonical outcome in both. With only the set bonuses a stat that only pieces feed (`stat:force`) is not on offer and never matches; under the total it is a `DirectPiece` criterion.

## Relevance

Per distinct set, per element (an active pair bonus, the active full-set bonus, each piece under the total), the element's net contribution to each criterion; the set contributes if some element moves some criterion in the direction of its comparator (`=`: any non-zero change). Tests A to E of the specification pass: a set relevant through only one of its two pairs; a set whose only effect would be an inactive 8-piece bonus is irrelevant unless `[C, C, C, C]`; sets that each contribute a part of a threshold none reaches alone; a negative bonus does not make a set relevant for `>=` (and does for `<=`).

## Reference and differential results

| Suite | What | Result |
| --- | --- | --- |
| `accessory_generator_differential` (default, 12 tests) | real pack (bonus-only, total, `CC >= 120` = 9 combinations / 576 variants), synthetic alpha/beta/gamma/delta/epsilon (BASE/R1/R2, UNSPECIFIED, negative bonus, a second Pendant, bonuses recorded at some stages only, a piece without stats, no full set, a triggered effect), every comparator x both modes x both sources x both relevances, hybrid fixture, reduced pools (stages, slots, one set, doubled pool), errors and a seeded random corpus | all equal |
| extended, release (`M9_DIFF_EXTENDED=1 ... --include-ignored`) | the whole synthetic grid plus 3 seeds x 400 random catalogues | **no discrepancy**: default corpus 3 seeds x 300 cases (1,388 combinations, 2,415 profiles, 14,092 variants compared) and the extended run of 3 seeds x 400 (seeds `0xA11CE`, `0xBEEF`, `0xD00DF00D`: 1,764 combinations, 3,058 profiles, 15,523 variants), 30 s in release |

Each case compares: combination keys and order, profile keys and order, pair stages, full-set stage, totals, variant counts, representatives, trade-offs and dominance, the whole listing of Concrete Variants through arbitrary windows (first, middle, last, one past the end, beyond), cursors for several page sizes, completeness and the error codes.

## Caps and completeness

The baseline caps of M8.1 are unchanged (ranking 8,000,000 states / 80,000,000 transitions; one combination or profile 4,000,000 / 40,000,000). Reaching a cap never gives an approximate answer: the walk continues first-candidate by first-candidate and keeps only completed parts; combinations listed are real; counts are lower bounds; dominance is unknown. Tests lower the caps and check those invariants (the same query at eight cap levels).

## Benchmarks (release, this machine; synthetic catalogues, not part of the pack)

Catalogue generator: `scale_sets` (a third of the sets with one stage, a third with two, a third with three; pair bonuses at every stage; every set has a full-set bonus). Pages of five combinations, stateless (every page repeats the ranking). `+` = first two pages only. The selective thresholds are the highest of a fixed list that leaves at least five combinations.

#### 10 sets (19 cells per slot, 1.70e10 physical loadouts)

| case | combinations | profiles | variants | states | transitions | pruned | complete | page 1 ms | page 2 ms | variants first / middle / last ms |
|---|---|---|---|---|---|---|---|---|---|---|
| bonus-only selective | 10+ | 61 | 2475 | 1185 | 6527 | 4566 | yes | 3.1 | 2.3 | 0.43 / 0.38 / 0.34 |
| bonus-only, every set contributes | 10+ | 61 | 2475 | 1185 | 6527 | 4566 | yes | 3.3 | 2.3 | 0.50 / 0.38 / 0.43 |
| total, direct piece + bonus | 10+ | 135 | 2053 | 2741 | 8592 | 4134 | yes | 5.9 | 5.9 | 0.45 / 0.38 / 0.32 |
| total, hybrid (agility) | 10+ | 78 | 344 | 927 | 6976 | 5897 | yes | 3.2 | 3.7 | 0.49 / 0.30 / 0.34 |
| total, hybrid, every set contributes | 10+ | 78 | 344 | 927 | 6976 | 5897 | yes | 3.3 | 3.7 | 0.42 / 0.29 / 0.36 |
| full set only (final damage reduction) | 8 | 198 | 13638 | 3310 | 10601 | 5343 | yes | 10.4 | 11.0 | 0.61 / 0.50 / 0.44 |
| moderately open (attack >= 40) | 10+ | 333 | 15867 | 61767 | 180459 | 74785 | yes | 43.3 | 39.0 | 0.57 / 0.59 / 0.58 |
| deliberately lax (attack >= 0) | 10+ | 333 | 15867 | 142714 | 243637 | 0 | yes | 86.3 | 72.3 | 0.41 / 0.34 / 0.33 |

#### 20 sets (39 cells per slot, 5.35e12 physical loadouts)

| case | combinations | profiles | variants | states | transitions | pruned | complete | page 1 ms | page 2 ms | variants first / middle / last ms |
|---|---|---|---|---|---|---|---|---|---|---|
| bonus-only selective | 10+ | 23 | 635 | 593 | 17269 | 16331 | yes | 1.4 | 1.6 | 0.38 / 0.36 / 0.34 |
| bonus-only, every set contributes | 10+ | 23 | 635 | 593 | 17269 | 16331 | yes | 1.5 | 1.7 | 0.43 / 0.37 / 0.33 |
| total, direct piece + bonus | 10+ | 102 | 1548 | 17691 | 64767 | 35652 | yes | 13.0 | 13.4 | 0.43 / 0.35 / 0.31 |
| total, hybrid (agility) | 10+ | 51 | 208 | 638 | 8231 | 7491 | yes | 2.5 | 2.1 | 0.39 / 0.32 / 0.33 |
| total, hybrid, every set contributes | 10+ | 51 | 208 | 638 | 8231 | 7491 | yes | 3.9 | 2.4 | 0.45 / 0.31 / 0.36 |
| full set only (final damage reduction) | 10 | 295 | 20455 | 5192 | 44058 | 36216 | yes | 13.7 | 21.1 | 0.46 / 0.45 / 0.40 |
| moderately open (attack >= 40) | 10+ | 249 | 8379 | 1042852 | 3022899 | 1288370 | yes | 736.9 | 722.0 | 0.45 / 0.40 / 0.36 |
| deliberately lax (attack >= 0) | 10+ | 276 | 9000 | 2380182 | 3957477 | 0 | yes | 1496.1 | 1578.7 | 0.56 / 0.34 / 0.54 |

#### 30 sets (60 cells per slot, 1.68e14 physical loadouts)

| case | combinations | profiles | variants | states | transitions | pruned | complete | page 1 ms | page 2 ms | variants first / middle / last ms |
|---|---|---|---|---|---|---|---|---|---|---|
| bonus-only selective | 10+ | 16 | 2964 | 4054 | 149864 | 142479 | yes | 9.3 | 7.4 | 0.66 / 0.39 / 0.35 |
| bonus-only, every set contributes | 10+ | 16 | 2964 | 4054 | 149864 | 142479 | yes | 8.5 | 7.3 | 0.41 / 0.36 / 0.34 |
| total, direct piece + bonus | 10+ | 73 | 1937 | 106349 | 578077 | 402189 | yes | 88.2 | 90.0 | 0.75 / 0.57 / 0.50 |
| total, hybrid (agility) | 10+ | 52 | 267 | 1222 | 34169 | 32753 | yes | 4.5 | 3.9 | 0.66 / 0.41 / 0.62 |
| total, hybrid, every set contributes | 10+ | 52 | 267 | 1222 | 34169 | 32753 | yes | 3.9 | 4.3 | 0.51 / 0.30 / 0.36 |
| full set only (final damage reduction) | 10+ | 295 | 20455 | 6751 | 103942 | 93936 | yes | 21.0 | 32.5 | 0.90 / 0.73 / 0.72 |
| moderately open (attack >= 40) | 10+ | 294 | 12020 | 5923683 | 18394758 | 8522162 | yes | 4720.6 | 4617.6 | 0.59 / 0.38 / 0.50 |
| deliberately lax (attack >= 0) | 10+ | 330 | 12636 | 16003752 | 26828012 | 0 | NO | 8204.5 | 8623.9 | 0.54 / 0.35 / 0.38 |

#### 40 sets (79 cells per slot, 1.52e15 physical loadouts)

| case | combinations | profiles | variants | states | transitions | pruned | complete | page 1 ms | page 2 ms | variants first / middle / last ms |
|---|---|---|---|---|---|---|---|---|---|---|
| bonus-only selective | 10+ | 25 | 2541 | 12767 | 407612 | 384628 | yes | 23.7 | 23.0 | 0.45 / 0.36 / 0.33 |
| bonus-only, every set contributes | 10+ | 25 | 2541 | 12767 | 407612 | 384628 | yes | 24.7 | 24.0 | 0.75 / 0.50 / 0.37 |
| total, direct piece + bonus | 10+ | 74 | 860 | 278995 | 1372810 | 910854 | yes | 251.5 | 258.4 | 0.71 / 0.42 / 0.43 |
| total, hybrid (agility) | 10+ | 62 | 298 | 3363 | 107153 | 103416 | yes | 7.9 | 8.1 | 0.64 / 0.39 / 0.42 |
| total, hybrid, every set contributes | 10+ | 62 | 298 | 3363 | 107153 | 103416 | yes | 8.6 | 8.4 | 0.48 / 0.40 / 0.56 |
| full set only (final damage reduction) | 10+ | 295 | 20455 | 8393 | 188497 | 176227 | yes | 23.1 | 33.3 | 0.61 / 0.60 / 0.66 |
| moderately open (attack >= 40) | 10+ | 177 | 3889 | 16001821 | 46461971 | 19925451 | NO | 10549.7 | 10127.6 | 0.61 / 0.41 / 0.49 |
| deliberately lax (attack >= 0) | 10+ | 180 | 3952 | 16001848 | 26636359 | 0 | NO | 9493.4 | 9252.0 | 0.90 / 0.56 / 0.55 |

#### 60 sets (120 cells per slot, 4.30e16 physical loadouts)

| case | combinations | profiles | variants | states | transitions | pruned | complete | page 1 ms | page 2 ms | variants first / middle / last ms |
|---|---|---|---|---|---|---|---|---|---|---|
| bonus-only selective | 10+ | 19 | 369 | 38845 | 1225897 | 1154986 | yes | 74.2 | 74.2 | 0.58 / 0.41 / 0.34 |
| bonus-only, every set contributes | 10+ | 19 | 369 | 38845 | 1225897 | 1154986 | yes | 75.5 | 72.4 | 0.80 / 0.53 / 0.37 |
| total, direct piece + bonus | 10+ | 94 | 1372 | 1225264 | 6795111 | 4712941 | yes | 1227.3 | 1242.4 | 0.72 / 0.53 / 0.50 |
| total, hybrid (agility) | 10+ | 60 | 320 | 11430 | 496275 | 483897 | yes | 30.5 | 28.5 | 0.82 / 0.39 / 0.35 |
| total, hybrid, every set contributes | 10+ | 60 | 320 | 11430 | 496275 | 483897 | yes | 28.5 | 28.9 | 0.50 / 0.43 / 0.59 |
| full set only (final damage reduction) | 10+ | 295 | 20455 | 10935 | 414642 | 398880 | yes | 33.3 | 44.6 | 0.73 / 0.70 / 0.72 |
| moderately open (attack >= 40) | 10+ | 250 | 8208 | 16003061 | 48656922 | 21658911 | NO | 9971.7 | 9501.7 | 0.58 / 0.38 / 0.43 |
| deliberately lax (attack >= 0) | 10+ | 90 | 988 | 16000748 | 26792609 | 0 | NO | 7990.5 | 7947.0 | 0.46 / 0.52 / 0.47 |

`cargo test --release -p engine --test accessory_generator_scale scale_table -- --ignored --nocapture` (about two minutes).

Reading: selective queries, with any criterion class, are answered in milliseconds at 60 sets (4.3e16 physical loadouts) with tens of thousands of states; a late page of variants costs what the first one does (0.3-1 ms). The "full set only" query was the case that exposed an overhead in the first version (it explored mixed prefixes because the full-set bound ignored the prefix); the bound now adds only the full-set bonus of the one set a prefix still belongs to, and it went from 2.4 million states (20 sets) to about 5 thousand. What still reaches the caps is output-bound, as in M8.1: queries whose natural answer has hundreds of thousands of structural combinations (moderately open or lax queries from 30-40 sets). They report `order_complete = false`; the answer is exact and incomplete, never approximate. Mixed pairs are not benchmarked because they are not in M9.

## Application, Tauri and frontend

* `application::accessory_generator`: `generator_options` (stats per source, pool size, sets, search space), `generate`, `variants`; DTOs with the sets per family (`PairSetDto`), profile pair/full chips, variants carrying the Accessory Builder's own `BonusStatusDto`s, active bonuses and contextual previews (a test asserts they are JSON-identical to `evaluate_build` for the same loadout).
* Tauri: `get_accessory_generator_options`, `generate_accessory_loadouts`, `list_accessory_profile_variants` (read-only; the codes `INVALID_CRITERIA`, `INVALID_LIMIT`, `INVALID_CURSOR`, `INVALID_POOL`, `INVALID_PROFILE`, `INVALID_PAGE`, `EVALUATION_FAILED` cross the boundary).
* Frontend: an independent view **Accessory Generator** beside the Equipment Generator. Query panel: criteria (`CriteriaEditor`), Match ALL/ANY, Contribution source, Relevance; changing the source swaps the stats on offer and removes (saying how many) criteria it cannot supply. A combination card shows Force / Chakra / Agility / Power as a 2 x 2 grid with the set of each pair and a **Full Set** badge when a profile has an active full-set bonus; the profiles list the stage of each pair bonus and of the Full Set, the totals with their contributions and the variant count; variants (six per page, First/Previous/Next/Last) reuse the Builder's pair blocks and contextual previews, with **Open in Accessory Builder** (a copy; confirmed first if the builder holds another loadout) and **Save as Accessory Loadout** (the existing Saved Loadouts). The session (criteria, results, what is open, the page of each profile) survives a trip to the builder. No "best", "strongest", "recommended" or "optimal" anywhere.

## Numeric semantics

`Comparator::holds`, the tolerance and the six-decimal keys are untouched. Piece sums are added first piece then second piece in slot order, pair after pair, as the canonical ledger does, and the bonuses of the four units and then the full set after them; merging states requires bit-identical sums. A tally sums the entries of one bonus before the bonuses are added (the canonical ledger adds entry by entry); for integers (all current content) the result is identical, and the differential corpus includes decimals.

## Checks (2026-10-01)

* `cargo test --workspace --no-fail-fast`: **503 tests pass**, none fails, 12 ignored (435 at the M8.1 closure plus 68: 17 in `accessory_selectors.rs`, 22 behavior, 12 differential, 6 state-aggregation, 1 scale, 1 overflow unit test, 9 application and 1 Tauri; the ignored ones are measurements and the extended runs, which were run in release, see above).
* `npm test`: **267 pass** (247 plus 20 in `AccessoryGenerator.test.tsx`).
* The five inherited Python reference cases pass (through `run_one`; the tracked report was not rewritten).
* `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `npm run format:check`, `npm run build` (TypeScript/Vite), `npm run tauri -- build --debug --no-bundle`.
* `npm run test:desktop` against `target\debug\unlimited-ninja-desktop.exe` with isolated data directories: **14/14 pass**, including the new one (real WebView2/IPC/SQLite: 9 combinations, 64 stage profiles and 576 concrete variants for `Control Resistance >= 120`, the Full Set badge, the 81-variant profile paged 6 at a time, a hover preview, Open in Accessory Builder with the eight selections compared, the round trip, Save as Accessory Loadout, the total accessory contribution with relevance, an empty answer, `catalogue.sqlite` byte-identical and exactly one saved accessory loadout in `user-data.sqlite`).
* The user's real profile was never opened and no running instance was touched; the optimized release executable was not built or launched for M9.


## Limits and decisions that surprised

* A pair of one set that records no bonus its pieces reach is not "active" and is outside the search, even though both pieces are of that set: it is treated like a mixed pair. The Structural Combination therefore has exactly one set per family (never "none").
* Queries whose natural answer is huge (see Benchmarks) reach the caps; ranking per page is stateless, as in M8.1.
* Profiles whose variants differ in piece stats the criteria do not read report `has_tradeoffs` (a synthetic fixture exercises it; the real pack has none because a higher stage raises every piece stat).
* The relevance rule is element-wise (an element is one pair bonus, the full-set bonus or one piece); a set whose positive and negative elements cancel still contributes through the positive one. Documented here and in ADR-033.
* A multiplicity overflow (`u64`) is an error, covered by a unit test that raises the multiplicities; with real candidates it needs thousands of pieces per slot.
* The pair-unit tables are built from the candidates of each slot, so a pool with a missing piece (a future "Owned" pool) is handled naturally; the solver never assumes eight pieces per set or one per `(set, slot)`.

## Future work (not part of M9)

* **Mixed/inactive pairs** as an Advanced option, warning that mixed pairs do not activate their pair bonus and that allowing them can greatly increase the search space and time.
* **Generator Search Pool** shared by Equipment and Accessories: All catalogue / Owned / Custom.
* Filters by number of sets or distribution if the volume of results ever needs them.

## Files

`crates/engine/src/{accessory_build.rs, accessory_generator.rs, accessory_generator_reference.rs, accessory_pool.rs, equipment_generator.rs (visibility), lib.rs}`, `crates/engine/tests/{accessory_selectors.rs, accessory_generator.rs, accessory_generator_differential.rs, accessory_generator_dp.rs, accessory_generator_scale.rs, accessory_support/mod.rs}`, `crates/application/src/{accessory_generator.rs, accessory_build.rs (visibility), lib.rs}`, `crates/application/tests/accessory_generator.rs`, `src-tauri/src/lib.rs`, `frontend/src/{AccessoryGenerator.tsx, AccessoryGenerator.test.tsx, App.tsx, EquipmentGenerator.tsx (exports), api.ts, i18n/en.ts, style.css}`, `tools/desktop-smoke.mjs`, `docs/27-milestone-9-status.md`, `docs/adr/ADR-033-accessory-combination-generator.md`, `docs/CURRENT-STATE.md`, `README.md`, `START-HERE-NEXT-SESSION.md`, `docs/05`, `docs/06`.
