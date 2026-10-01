# Milestone 8.1 — Equipment Generator Scalability

Implemented 2026-10-01 on top of M8 (`041bb79`), pack 0.6.0 unchanged. **Accepted by the user after review and formally closed 2026-10-01** (`feat(generator): close M8.1 Equipment Generator scalability`). The accepted behavior is the one described here, with the production caps unchanged (ranking 8,000,000 states / 80,000,000 transitions). Design: [ADR-032](adr/ADR-032-equipment-generator-state-aggregation.md). The contract it preserves: [ADR-031](adr/ADR-031-equipment-combination-generator.md) and the [M8 report](25-milestone-8-status.md).

## What it is

M8's generator found, counted and grouped results by walking the concrete placements of the six slots (`placements -> evaluate -> Stage Profile -> Structural Combination`). M8.1 keeps **exactly** M8's observable behavior (identities, grouping, the three listing orders, counts, representatives, `has_tradeoffs`, `representative_is_dominant`, pagination, cursors, previews, Open in Equipment Builder, Save as Loadout, structured errors) and changes the strategy to `state aggregation -> exact counts -> Concrete Variants on demand`. No approximation of any kind was introduced (no top-N, beam, heuristic, dominance pruning of query states, sampling or bigger cap); production never falls back to the old solver.

What changed for the user: speed and scale; the technical metric of a search (`states processed`, not `loadouts examined`); and the wording when a search cannot be completed (see "Incomplete searches"). Nothing else on screen changed.

## Why M8 did not scale

The DFS visited `3 * N^6` placements (N = set/stage cells; three weapons in the slot that has them; 411,768 steps for the real catalogue's N = 7), and every request repeated work: the ranking walk (all loadouts of the query) for each page of combinations, one scan per combination shown, and two walks (count, then pick) over the whole profile for each page of six Concrete Variants (about 162,000 placements to show six variants of a 4,050-variant profile). The ranking walk was capped at 20,000,000 placements, reached with a lax query from about N = 14 (five sets): `order_complete = false`, combinations possibly missing. Measured before the change (release, whole catalogue, `Attack >= 40 and Damage rate >= 30`): first page 117.7 ms, 331,086 ranking steps (the figure quoted in the orientation; it was not recorded in the M8 report), windows of variants 8.8-26 ms.

## Architecture (see ADR-032 for the details)

| Part | What it does |
| --- | --- |
| Prepare | Unchanged in spirit: candidates, tallies per criterion, bonuses, plus the cells `(set, stage)`, the classes of equivalent candidates per slot and the classification of each criterion. |
| `CriterionClass` | `None / BonusOnly / DirectPiece / Hybrid`, derived from the pool's real contributions (never from stat names). `BonusOnly` criteria carry no sums in the state. |
| SetTables (`SetMemo`) | Stage histogram -> `select_set_bonuses` -> active bonuses with their effective stages -> tallies. Memoized; the rules are the existing function's. |
| ProfileDp (`Dp::forward`) | Forward over the six slots. State = sorted multiset of cells + interned running sums of the piece-fed criteria (+ touched mask); payload = exact multiplicity and canonically first path. Safe bounds cut hopeless states. Final states -> `PKey` -> profiles, exact counts, per-structure first loadout and best query vector. |
| VariantIndex (`Dp::index_graph`, `extract`) | Backward counts per state and listing group for ONE profile; windows are unranked by skipping whole branches. |
| Witness (`Dp::witness`) | Exact dominant variant on the same graph (tight edges for every contribution at once, canonical order, memoized failures). |
| Reference | `engine::equipment_generator_reference`: M8's solver, frozen (below). |

Production code: `crates/engine/src/equipment_generator.rs` (rewritten). Public surface kept: `EquipmentSolver::{new, combinations_page, variants_window, compare_variants, fast_totals, profile_of, outcomes, pool_size, set_count, search_space}` and all result types. Replaced: `page()` (moved to the oracle), `with_scan_cap`/`with_rank_cap` (now `with_profile_caps`/`with_rank_caps`, in states and transitions). Added: `criterion_classes()` and (with the `reference` feature) `reference()`.

## The M8 solver as oracle

`crates/engine/src/equipment_generator_reference.rs` is the M8 engine as closed, only renamed (`ReferenceSolver`) and made to share the result types. It exists only with the Cargo feature `reference`, which only the engine crate's own tests switch on (a self dev-dependency in `crates/engine/Cargo.toml`); no production crate enables it (checked at closure: `cargo tree` shows the desktop's `engine` with no features, and the debug executable contains no reference-solver code) and nothing calls it at run time; there is no fallback from the production solver to it. It includes the exhaustive flat `page()` (an oracle independent of any grouping). `EquipmentSolver::reference()` rebuilds it from the same query and pool. It stays until M8.1 is closed.

## Differential harness

`crates/engine/tests/equipment_generator_differential.rs` (12 tests in the default suite, 1 extended and ignored) runs `ReferenceSolver` and `EquipmentSolver` over the same query, pool and composition filter and compares, as JSON with the first differing path reported: Structural Combination keys and order; Stage Profile keys and order; query totals; active bonuses; variant counts; representatives (the whole canonical evaluation); `has_tradeoffs`; `representative_is_dominant`; combination cursors for several page sizes; `order_complete`; windows of Concrete Variants (first, middle, last, one past the end, beyond the end; several sizes); the whole listing of small profiles page by page; and structured errors. When the space is small it also checks the exhaustive flat search (count equals the sum of variant counts; the union of every profile's variants equals the flat answer, none listed twice), `fast_totals`, `profile_of` and `compare_variants` on a sample of loadouts.

Corpus: the real catalogue 0.6.0 (seven queries, including Yin-Yang's `Damage Rate -30`, bonus-only flat and percentage criteria, Power as a hybrid, and direct-piece Physical attack/defense with `2 + 2 + 2`, `4 + 2` and `3 + 3` filters); the four synthetic M8 sets (every comparator, ALL/ANY, a criterion nobody contributes to, hybrid physical attack with set D's flat bonus, a negative bonus, composition filters); reduced and non-uniform pools (two sets only, one set at one stage, a slot served by one set, one piece per slot, doubled and reversed pools, random subsets); a pool with an empty slot; weapons with equal and different totals; touched and untouched criteria (a bonus of zero, a triggered-only bonus); thresholds, tolerance and summation orders (0.1 + 0.2 + 0.3 at, inside and outside the tolerance, every comparator); values beyond the fixed-point grid; definitions that fail to evaluate; and a seeded pseudo-random corpus of small definitions (2-3 sets, 1-3 stages, 1-3 weapons, missing slots and missing stage stats, bonuses at 2/4/6 per stage including negative and triggered ones) with random pools and random queries whose thresholds sit at what a random loadout of the pool reaches.

**Size.** The default run is a representative subset that takes about 100 s in a plain debug build (the M8 oracle is slow): from the real catalogue the `2 + 2 + 2` query (also cut into small pages to compare cursors), the Yin-Yang negative-bonus query and one direct-piece query; six synthetic queries; two reduced pools; the numeric fixtures at three values; six random cases. The whole corpus runs with `M81_DIFF_EXTENDED=1`, meant for release: `M81_DIFF_EXTENDED=1 cargo test --release -p engine --test equipment_generator_differential -- --include-ignored` (adds the other real-catalogue queries, every synthetic comparator, all the reduced pools, the full numeric grid, 24 random cases, and the ignored pseudo-random run of 3 seeds x 120 cases). No build profile was changed to make it faster.

Results: the 11 default tests pass (default random corpus: 6 cases, 38 combinations, 248 profiles, 4,372 variants compared). The extended run (`--ignored`, 3 seeds x 120 cases, release; 2,524 s) found **no discrepancy**: seed `0xA11CE` 406 combinations / 2,887 profiles / 137,313 variants, seed `0xBEEF` 707 / 4,436 / 298,873, seed `0xD00DF00D` 531 / 3,102 / 220,322. No test was adjusted to make the new solver fit; the one divergence the harness showed during development was a test whose fixture was meant to be off the six-decimal grid and was not (the grid check was too lax by a relative tolerance; fixed in the solver and the fixture). **Final run, after the composition-aware enumeration:** the whole corpus in release (`M81_DIFF_EXTENDED=1 ... --include-ignored`, 13 tests including the 3-seed pseudo-random run and `every_partition_of_six_agrees_with_m8`) passed in 2,671 s with **no discrepancy**; the default suite (12 tests) passes in about 100 s in debug.

## Numeric representation

M8's `f64`, `Comparator::holds` (relative tolerance 1e-9) and six-decimal keys are untouched. The state keeps piece sums as `f64`, added in slot order exactly as M8 added them, and merges states only when the sums are bit-identical, so merging never changes what M8 would have computed for either path. Bonus tallies are added set by set in set order (M8: in the order the sets first appear in the slots). The two orders agree except for last-bit noise, which can only change an observable when a true total lies within ~1e-15 relative of a decision boundary; with `holds`' tolerance and the six-decimal rounding that cannot happen for values on the six-decimal grid. Evidence: dedicated differential fixtures for thresholds, tolerance, three decimals summed in different orders, positive/negative/zero, touched/untouched and totals that collide after quantization; plus the random corpus. The dominance witness uses six-decimal integers; a candidate contribution that is not on that grid makes dominance **unknown** (reported, never guessed). No content has such values today.

## Incomplete searches (caps, `order_complete`, wording)

Caps are in **distinct states created** and **transitions considered** (ranking 8,000,000 / 80,000,000; one combination or one profile 4,000,000 / 40,000,000). A walk that reaches its cap continues first-slot candidate by first-slot candidate (canonical order) with a fresh budget and keeps only what it completed. `order_complete = false` means a correctness statement: **combinations may be missing and the order shown is partial, not proven**; combinations listed are real combinations of the exact answer (tested), their counts/profiles are from complete walks or marked "at least", dominance is unknown when a walk was cut. The UI notice now says: "The search reached its work limit before it could cover the whole query: combinations may be missing, and the order shown is partial and not final." (M8 said the combinations were "ordered among themselves", which the code never guaranteed: the best vector of a combination found may improve in the part not examined.) A frontend test guards the new text.

## SearchStats, API, DTO and frontend

| Layer | Change |
| --- | --- |
| engine | `SearchStats { pool_size, search_space, states_processed, transitions_considered, states_pruned, oracle_rejections, empty_slots }` (was `steps/evaluated/pruned`). `combinations_page`/`variants_window` keep their signatures; `variants_window` now rejects `limit = 0` with `INVALID_LIMIT` like the application already did. |
| application | `SearchStatsDto { states_processed, transitions_considered, states_pruned, ... }`; `GeneratorPageDto.order_complete` documentation. Nothing else. |
| Tauri | Unchanged (it serializes the DTO). |
| frontend | `SearchStatsDto` type; the status line reads "Searching… N states processed" (`egSearching`); `egOrderPartial` wording. No other screen, flow or DTO changed. |
| pack / data / schema / assets / persistence | Untouched. |

## M8 tests: what changed and why

No assertion about behavior was adapted. Mechanical or unit-of-measure changes only:

* `crates/engine/tests/equipment_generator.rs` (56 tests, all pass): the calls to the exhaustive flat `page()` now go through `solver.reference().unwrap().page(...)` (the flat search is the oracle; it no longer lives in the production solver); `page.stats.steps` of combination pages became `states_processed` (placements no longer exist); the three tests that used placement caps use the new caps: `a_scan_that_reaches_its_cap_says_the_counts_are_at_least` and `a_window_reports_at_least_when_the_scan_reached_its_cap` (`with_profile_caps(24, 1_000_000)`, same assertions: not complete, "at least", no dominance reported) and `a_cursor_of_another_combination_is_refused_and_a_capped_ranking_says_so` (`with_rank_caps(10, 1_000_000)`, same assertion). The "filter cuts the walk" test compares states instead of placements. Measurement tests print states.
* `crates/application/tests/equipment_generator.rs` (16 pass): `stats.pruned` -> `stats.states_pruned`.
* Frontend (`EquipmentGenerator.test.tsx`, 33 tests, 247 in total): the stats fixture, the "Searching…" text and the incomplete-order wording (the old assertion encoded the claim that could not be guaranteed).
* The desktop smoke is unchanged and passes (13/13), including the generator test with the real catalogue: 8 combinations, 41 profiles, 49,359 variants, profile counts `[270, 810, 810, 1350, 2430, 4050]`, the order of the first page, Open in Equipment Builder with six selections compared, Save as Loadout and the state after the builder round trip.

New tests: differential (11, 1 ignored); `equipment_generator_dp.rs` (12: criterion classes from the pool and not from stat names; counting and unranking without enumeration, first/middle/last/partial/beyond windows costing the same; weapons as distinct variants but one state; bonus-only states not bigger than direct-piece states; trade-offs, dominance and ties (first canonical); windows across listing groups and whole listings equal to M8's order; cursors equal to the canonical first loadouts of the exhaustive flat listing; caps: ranking cut -> `order_complete = false`, nothing invented; profile cut -> "at least", dominance unknown, only real variants; invalid windows and profiles keep their codes); `equipment_generator_scale.rs` (1 default test, 3 ignored measurements). Total: **426 Rust tests** (402 + 24), 247 frontend, 13 desktop, 5 Python.

## Parity with the real catalogue (release, this machine)

| Query | M8 first page / all | M8.1 first page / all | Same result |
| --- | --- | --- | --- |
| `Attack >= 40 and Damage rate >= 30` | 117.7 ms / 144.2 ms (331,086 ranking steps) | 7.9 ms / 10.8 ms (2,978 states) | 8 combinations, 41 profiles, 49,359 variants |
| same, only `2 + 2 + 2` | 41.6 / 79.6 ms | 1.9 / 3.3 ms | 1 / 6 / 9,720 (profiles 4,050, 2,430, 810, 1,350, 810, 270) |
| `Attack >= 50` | 69.8 / 108.9 ms | 2.6 / 4.1 ms | 1 / 12 / 38,880 |

Windows of six variants of the biggest profiles: M8 8.8-13.1 ms (first) and 15.7-26.0 ms (last; 162,026 steps for the first window of the 4,050-variant profile); M8.1 0.65-0.78 ms and 0.59-0.77 ms (300-360 states), i.e. a late page costs what the first one does.

## M8 against M8.1 where M8 can still finish (release; outputs compared as JSON: equal in every row)

| sets | cells N | M8 placements (space) | query | M8 first page ms | M8.1 ms | M8 steps | M8.1 states |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 6 | 1.4e5 | bonus-only, 2+2+2 | 14.3 | 0.8 | 52,722 | 467 |
| 3 | 6 | 1.4e5 | hybrid, 4+2 | 14.9 | 1.1 | 70,866 | 1,367 |
| 3 | 6 | 1.4e5 | bonus-only, all | 20.9 | 0.7 | 109,530 | 879 |
| 4 | 7 | 3.5e5 | bonus-only, 2+2+2 | 27.2 | 1.0 | 128,961 | 1,036 |
| 4 | 7 | 3.5e5 | bonus-only, all | 56.4 | 1.0 | 290,661 | 1,072 |
| 5 | 9 | 1.6e6 | bonus-only, 2+2+2 | 70.0 | 2.2 | 368,577 | 2,302 |
| 5 | 9 | 1.6e6 | hybrid, 4+2 | 40.4 | 3.4 | 209,574 | 2,957 |
| 5 | 9 | 1.6e6 | bonus-only, all | 292.0 | 4.0 | 1,410,102 | 3,936 |
| 6 | 12 | 9.0e6 | bonus-only, 2+2+2 | 73.9 | 1.5 | 729,684 | 1,866 |
| 6 | 12 | 9.0e6 | hybrid, 4+2 | 35.7 | 3.4 | 303,228 | 2,761 |
| 6 | 12 | 9.0e6 | bonus-only, all | 1,362.0 | 1.6 | 6,650,676 | 1,877 |

(`cargo test --release -p engine --test equipment_generator_scale scale_m8_against_m81 -- --ignored --nocapture`.) M8 was not run on larger sizes: its space is `3 * N^6` placements (about 1.4e8 at 10 sets, 1.1e10 at 20, 1.4e11 at 30, 7e11 at 40).

## Synthetic catalogues of 10, 20, 30 and 40 sets (release; not part of the pack)

Generator: `scale_sets` in `crates/engine/tests/equipment_generator_scale.rs`; a third of the sets with one stage (BASE), a third with two (BASE, R1), a third with three (BASE, R1, R2); three weapons per set; bonuses at 2/4/6 pieces per stage; every fifth set has a negative Damage rate at four pieces; piece stats vary per set, stage and weapon. Criteria: `BonusOnly` = Attack % and flat Agility (bonuses only); `DirectPiece` = Attack % and Physical defense (pieces only: armor + headband); `Hybrid` = Attack % and flat Power (belt piece and 6-piece bonus); `Lax` = `Attack >= 0`. The Attack threshold is the highest of a fixed list that leaves at least five combinations (a selective query on a big universe). `+` = first two pages only. Pages of five combinations, stateless: every page repeats the ranking.

| case | sets | cells | composition | criteria | combinations | profiles | variants | biggest profile | DP states (page 1) | transitions | pruned | complete | page 1 ms | page 2 ms | page 3 ms | variants p1 ms | middle ms | last ms |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 sets | 10 | 19 | 2+2+2 | BonusOnly >= 90 | 7 | 24 | 22140 | 2430 | 16602 | 75772 | 43756 | yes | 10.2 | 6.0 | - | 0.6 | 0.5 | 0.5 |
| 10 sets | 10 | 19 | 4+2 | BonusOnly >= 80 | 8 | 30 | 21060 | 2970 | 8063 | 43529 | 29549 | yes | 7.0 | 2.7 | - | 0.5 | 0.5 | 0.5 |
| 10 sets | 10 | 19 | all | BonusOnly >= 90 | 9 | 27 | 22680 | 2430 | 18858 | 81852 | 44916 | yes | 11.4 | 8.0 | - | 0.6 | 0.5 | 0.5 |
| 10 sets | 10 | 19 | 2+2+2 | DirectPiece >= 90 | 7 | 133 | 18450 | 990 | 58927 | 202939 | 109761 | yes | 76.3 | 23.3 | - | 0.9 | 0.8 | 0.7 |
| 10 sets | 10 | 19 | 4+2 | Hybrid >= 80 | 8 | 86 | 19320 | 1080 | 10089 | 43529 | 29549 | yes | 15.8 | 2.8 | - | 0.6 | 0.6 | 0.6 |
| 10 sets | 10 | 19 | 2+2+2 | Hybrid >= 90 | 7 | 81 | 20790 | 1170 | 22756 | 75772 | 43756 | yes | 22.8 | 8.3 | - | 0.6 | 0.6 | 0.6 |
| 10 sets | 10 | 19 | 2+2+2 | Lax >= 0 | 100+ | 680 | 1917000 | 33750 | 68941 | 250857 | 93871 | yes | 35.7 | 33.3 | 28.7 | 1.3 | 1.2 | 1.1 |
| 20 sets | 20 | 39 | 2+2+2 | BonusOnly >= 100 | 7 | 9 | 3510 | 810 | 37048 | 171678 | 117662 | yes | 14.0 | 10.5 | - | 1.7 | 1.6 | 1.6 |
| 20 sets | 20 | 39 | 4+2 | BonusOnly >= 80 | 25 | 67 | 34875 | 2970 | 47837 | 239538 | 173362 | yes | 20.8 | 14.3 | 12.7 | 0.8 | 0.7 | 0.6 |
| 20 sets | 20 | 39 | all | BonusOnly >= 100 | 7 | 9 | 3510 | 810 | 37098 | 173628 | 119516 | yes | 15.4 | 11.7 | - | 1.6 | 1.6 | 1.6 |
| 20 sets | 20 | 39 | 2+2+2 | DirectPiece >= 100 | 7 | 50 | 3240 | 234 | 174069 | 592839 | 370816 | yes | 128.3 | 51.0 | - | 5.9 | 5.6 | 5.6 |
| 20 sets | 20 | 39 | 4+2 | Hybrid >= 80 | 25 | 186 | 33090 | 1080 | 56008 | 239538 | 173362 | yes | 41.2 | 18.3 | 16.4 | 0.8 | 0.7 | 0.7 |
| 20 sets | 20 | 39 | 2+2+2 | Hybrid >= 100 | 7 | 27 | 3330 | 270 | 44110 | 171678 | 117662 | yes | 23.0 | 12.8 | - | 1.8 | 1.8 | 1.7 |
| 20 sets | 20 | 39 | 2+2+2 | Lax >= 0 | 100+ | 900 | 3366360 | 33750 | 1385691 | 4699578 | 1737288 | yes | 654.0 | 660.3 | 677.8 | 1.7 | 1.6 | 1.7 |
| 30 sets | 30 | 60 | 2+2+2 | BonusOnly >= 90 | 75 | 131 | 73170 | 2430 | 365067 | 962160 | 492392 | yes | 126.5 | 115.3 | 106.4 | 1.0 | 1.0 | 1.0 |
| 30 sets | 30 | 60 | 4+2 | BonusOnly >= 80 | 17 | 31 | 6885 | 990 | 57225 | 476940 | 402345 | yes | 25.3 | 22.0 | 18.0 | 0.8 | 0.7 | 0.8 |
| 30 sets | 30 | 60 | all | BonusOnly >= 90 | 75 | 131 | 73170 | 2430 | 365160 | 967740 | 497800 | yes | 138.2 | 127.4 | 128.3 | 1.1 | 1.2 | 1.2 |
| 30 sets | 30 | 60 | 2+2+2 | DirectPiece >= 90 | 75 | 666 | 54396 | 648 | 1349692 | 2790660 | 1198099 | yes | 734.3 | 622.9 | 499.6 | 1.5 | 1.4 | 1.5 |
| 30 sets | 30 | 60 | 4+2 | Hybrid >= 80 | 17 | 59 | 5370 | 420 | 62126 | 476940 | 402345 | yes | 27.0 | 23.9 | 19.6 | 0.7 | 0.7 | 0.6 |
| 30 sets | 30 | 60 | 2+2+2 | Hybrid >= 90 | 75 | 364 | 58860 | 1350 | 427873 | 962160 | 492392 | yes | 173.3 | 141.9 | 129.4 | 1.1 | 1.0 | 1.0 |
| 30 sets | 30 | 60 | 2+2+2 | Lax >= 0 | 100+ | 530 | 1301400 | 33750 | 16001085 (cap) | 46248772 | 18588071 | NO | 6525.7 | 6316.2 | 6324.1 | 2.6 | 2.4 | 2.5 |
| 40 sets | 40 | 79 | 2+2+2 | BonusOnly >= 100 | 9 | 9 | 2430 | 270 | 144022 | 586417 | 408205 | yes | 49.1 | 45.2 | - | 1.9 | 1.7 | 1.7 |
| 40 sets | 40 | 79 | 4+2 | BonusOnly >= 80 | 44 | 86 | 22320 | 1350 | 209208 | 1198430 | 946312 | yes | 69.8 | 63.1 | 65.5 | 1.1 | 1.0 | 1.0 |
| 40 sets | 40 | 79 | all | BonusOnly >= 100 | 9 | 9 | 2430 | 270 | 144090 | 591789 | 413453 | yes | 52.0 | 48.8 | - | 1.7 | 1.9 | 1.8 |
| 40 sets | 40 | 79 | 2+2+2 | DirectPiece >= 100 | 9 | 40 | 2070 | 144 | 264467 | 881245 | 576727 | yes | 125.3 | 87.9 | - | 2.2 | 2.1 | 2.4 |
| 40 sets | 40 | 79 | 4+2 | Hybrid >= 80 | 44 | 204 | 20640 | 540 | 226696 | 1198430 | 946312 | yes | 95.2 | 76.3 | 80.8 | 1.3 | 1.3 | 1.1 |
| 40 sets | 40 | 79 | 2+2+2 | Hybrid >= 100 | 9 | 26 | 2430 | 180 | 159757 | 586417 | 408205 | yes | 63.0 | 52.9 | - | 1.8 | 1.9 | 2.1 |
| 40 sets | 40 | 79 | 2+2+2 | Lax >= 0 | 100+ | 1039 | 3384450 | 20250 | 16002050 (cap) | 65801168 | 42219448 | NO | 5932.9 | 5836.4 | 5719.7 | 2.1 | 1.7 | 1.7 |

`cargo test --release -p engine --test equipment_generator_scale scale_table -- --ignored --nocapture` (about 4 minutes). The `Lax` rows list the first two pages of a query whose natural output is huge (every `2 + 2 + 2` of 20 sets is 1,140 combinations, of 30 sets 4,060, and `Attack >= 0` over all compositions is of the order of 1.6 million structures for 30 sets); `scale_lax_query_limit` shows that limit: 10 sets, all compositions: complete in 0.1 s per page; 20 sets: the ranking reaches its cap (`complete = NO`, 11.7 s for the attempt, a partial list of 150+ real combinations); 30 sets: the cap is reached before any first-slot part completes (0 combinations, `complete = NO`, 11.3 s). That is the honest outcome of "give me everything" at that size; the user can restrict the composition (the `2 + 2 + 2` rows) or the criteria.

Peak memory: not measured reliably (the process counters available here returned unusable values). Memory is bounded by the caps: a walk keeps at most two layers of states (about 40 bytes of payload per state plus the hash table), so the ranking cap of 8,000,000 states means on the order of a few hundred MB at worst (an estimate, not a measurement).

### Repeated ranking per page (decision 34)

Page 1, 2 and 3 of the same query cost about the same (e.g. 30 sets, `2 + 2 + 2` bonus-only: 126 / 115 / 106 ms; 40 sets `4+2`: 70 / 63 / 66 ms; real catalogue: 8 ms for everything), because each request recomputes the ranking. For selective queries that is milliseconds to a fraction of a second and it stays **stateless**: no cache, session or invalidation was introduced. It is a real cost only for the heavy cases (30 sets direct-piece: 0.5-0.7 s per page; lax queries, which reach the cap). If that matters in practice it is a separate decision (see "Limits").

## Cap behaviour with realistic queries (pre-closure review, 2026-10-01)

Question: can a reasonable query reach the work cap and return nothing, or a tiny fraction, although valid results exist? Measured with `scale_cap_risk` (ignored, release; pages of 50 combinations; `order_complete` is the ranking's flag) on the synthetic catalogues of 20, 30 and 40 sets, with the code as accepted in the review. The number of combinations a query really has was read from a complete run with a roomy cap.

| sets | query | composition | order_complete | combinations (page 1) | DP states | ms |
|---|---|---|---|---|---|---|
| 20 / 30 / 40 | selective: bonus-only `2+2+2` or `4+2`, direct-piece `2+2+2`, hybrid `4+2` (7 to 75 combinations) | one composition | yes (all 12 cases) | 7-50 | 38k-1.4M | 16-1,440 |
| 20 | bonus-only Attack, every composition, threshold 100 down to 10 | all | yes (all) | 7-50+ | 38k-5.9M | 17-6,970 |
| 30 | same, threshold 100 / 80 | all | yes | 1 / 50+ (482 combinations) | 6k / 1.7M | 4 / 965 |
| 30 | same, threshold 60 / 40 | all | **NO** | 50 (13,383 / 121,747 combinations exist) | 16.0M | 8,729 / 14,693 |
| 30 | the usual compositions (`2+2+2, 4+2, 3+3, 6`), threshold 40 / 20 / 0 | 4 filters | **NO** | 50 (5,001 combinations exist) | 16.0M | about 7,000 |
| 40 | every composition, threshold 100 / 80 | all | yes | 9 / 50+ | 0.15M / 6.0M | 63 / 3,688 |
| 40 | every composition, threshold 60 and below | all | **NO** | 50 or **0** (threshold 40 and below) | 15-16M | 11,600-18,600 |
| 40 | the usual compositions, threshold 40 / 20 / 0 | 4 filters | **NO** | 50 | 16.0M | about 7,000 |
| 20 / 30 / 40 | deliberately lax: `Attack >= 0`, every composition | all | 20: NO, 30 and 40: NO with **0** combinations | 50 / 0 / 0 | 16.0M | 7,500-13,300 |

Classification:

* **Pathological "give me (nearly) everything"**: every composition at 30-40 sets with an Attack threshold of 40-60 has 13,383 to 121,747 Structural Combinations (a filler piece from any of the other sets makes a distinct combination: `2+2+1+1` with two strong sets and any two others), and `Attack >= 0` has about 1.6 million for 30 sets. The output is the limit; reaching the cap there is the natural outcome and the notice is the right answer. Zero results appear only here (40 sets, threshold 40 and below; the lax query at 30 and 40 sets).
* **A real overhead found by the review**: composition-filtered queries with a moderate threshold on 30-40 sets reach the cap although their output is small (30 sets, the usual compositions, `Attack >= 40`: 5,001 combinations exist and the ranking nevertheless reaches 8,000,000 states; `2+2+2` alone at threshold 40: 4,060 possible combinations and 8.27 million states). Cause: the last slot's transitions apply neither the composition filter nor the safe bound, so the final layer holds 90-95 percent of all states (most are loadouts of a composition nobody asked for, or that cannot satisfy the query, and are discarded at finalization). That can happen to a normal query as the catalogue grows (about 30 sets); with the selective queries of the table it does not.

**Answer to the question: yes, in this narrow case** (a moderate threshold plus a composition filter on 30+ sets), and not only for extremely open searches. The result is exact and incomplete (`order_complete = false`, the combinations listed are real), but it can be a small fraction of what exists. Hence the review does not recommend closing M8.1 before the correction below is decided.

**Minimal correction (proposed here, applied in the second round: see "After the last-layer correction")**: apply, at the last slot too, the two predicates the other slots already apply: `composition_allows` (on a complete signature it is exactly `composition_holds`, the test finalization applies) and the safe bound `feasible(DEPTH, ...)` (remaining = 0). It is the removal of one guard (`if depth + 1 < DEPTH`) in `Dp::forward`; no new rule, no approximation, same set of final states that survive finalization. Measured on the prototype (30 sets): the usual compositions at threshold 40 go from the cap (8M+ states) to 673k states, 1.3 s, complete; `2+2+2` bonus-only 8.3M to under 1M; selective direct-piece 1.39M to 109k states (13x fewer); every composition at threshold 60 from the cap to 1.6M states, 5.6 s, complete. What it does not fix: the inherent output cases (121,747 combinations), and 40 sets with the usual compositions, where the 80,000,000-transition cap binds even though the states fit (about 160 million transitions are needed): that is a separate decision on the transition cap value (about 25-30 ns per transition, so roughly 10-12 s per 400 million). It needed the user's go-ahead because it touches the accepted algorithm; it was given and the correction is applied.

## After the last-layer correction (pre-closure review, second round)

The guard `if depth + 1 < DEPTH` in `Dp::forward` was removed, so `composition_allows` and the safe bound `feasible` also discard transitions into the complete state (ADR-032, "The last layer"). Production caps are unchanged (ranking 8,000,000 states / 80,000,000 transitions). Measured with `scale_cap_after_fix` (ignored, release, pages of 50 combinations; "roomy" rows re-run the ranking with a cap of 30,000,000 states / 4,000,000,000 transitions **in the harness only** to learn what completing costs; the "true output" rows page through everything, up to 100,000 combinations).

**A. Normal / selective queries (complete with margin).**

| sets | query | order_complete | DP states | transitions | ms |
|---|---|---|---|---|---|
| 20 | `2+2+2` / `4+2` bonus-only, direct-piece `2+2+2`, hybrid `4+2` (7-25 combinations) | yes (all) | 6k-24k | 0.2M-0.7M | 10-104 |
| 30 | the same four (17 to 50+ combinations) | yes (all) | 11k-109k | 0.6M-4.7M | 18-1,012 |
| 40 | the same four (9-44 combinations) | yes (all) | 11k-31k | 0.7M-1.7M | 26-107 |
| 20 | usual compositions (`2+2+2, 4+2, 3+3, 6`), Attack >= 40 / 20 / 0 | yes | 190k-196k | 5.6M-5.7M | about 390 |
| 30 | usual compositions, Attack >= 40 / 20 / 0 (was: cap, 5,001 combinations exist) | yes | 673k-692k | 30.3M-30.9M | 1,160-1,340 |

**B. Moderately open (every composition).** 20 sets: complete down to Attack >= 40 (1.5M states, 25M transitions, 3.2 s). 30 sets: complete at >= 100 / 80 / 60 (up to 1.6M states, 58M transitions, 5.7 s); Attack >= 40 reaches the cap (it needs 8.5M states and 211M transitions, 26 s, and the query has more than 100,000 combinations). 40 sets: complete at >= 100 / 80 (0.27M states, 16M transitions, 1.8 s); Attack >= 60 reaches the cap (needs 6.8M states, 289M transitions, 30 s; 46,338 combinations); Attack >= 40 needs 26.8M states and 843M transitions (103 s).

**40 sets, usual compositions (the case that still reaches the transition cap).** Query: `Attack >= T` (T = 40, 20 or 0; the three behave alike) plus `Agility >= 50,000`, mode ALL, bonus-only criteria, compositions exactly `2+2+2`, `4+2`, `3+3` and `6`.

| T | combinations that exist | roomy ranking: states / transitions | ranking time | production |
|---|---|---|---|---|
| 40 | 10,882 | 1,479,108 / 87,941,062 | 2.2-2.9 s | cap (80M transitions): `order_complete = false`, 50 listed |
| 20 | 12,205 | 1,532,806 / 90,319,752 | 2.3-3.2 s | the same |
| 0 | 12,220 | 1,532,863 / 90,319,752 | 2.3-3.3 s | the same |

The states fit with a wide margin (1.5M of 8M); only the transition count exceeds the cap, by 10 to 13 percent. Where the transitions go (temporary counters, reverted): of 87.9M transitions considered, **82.3M (94 percent) are discarded by `composition_allows`** (5.4M at the fourth slot, 28.8M at the fifth, 48.2M at the sixth), 0.11M by the safe bound and 5.4M survive and merge into 1.48M states. Cause: every state tries **every candidate class of the slot** (about 60 transitions per state created, on average) although, once the composition is nearly built, only the classes of the sets already present (at most three) can be accepted. That is internal overhead of the enumeration, not output (10-12 thousand combinations): cheap rejections (about 25 ns each, 2-3 s in total) that count against the transition cap. That refactor was made in the third round (next section).

**C. Output-bound.** Every composition at 30 sets with Attack >= 40 (more than 100,000 combinations, needs 211M transitions), at 40 sets with Attack >= 60 (46,338; 289M) and >= 40 (843M, 26.8M states), and the lax control `Attack >= 0` (every composition; millions of combinations): they reach the cap, return `order_complete = false` and say so; for the lax query at 30 and 40 sets the first 50 are not even found (0 listed). Their output is the limit, not a defect of M8.1.

**Result of the correction.** Before: the usual compositions at 30 sets with Attack >= 40 hit the cap although 5,001 combinations exist; now they complete in about 1.2 s. The selective direct-piece query at 30 sets went from 1.39M to 109k states. What the correction does not change: output-bound queries, and the transition-cap overshoot of 10-13 percent on the 40-set usual-compositions queries.

## After the composition-aware enumeration (pre-closure review, third round)

Change (ADR-032, "Composition-aware candidate enumeration"): with wanted compositions a state is extended only by the candidate classes of the sets the composition still admits, instead of by every class with the rejection after the placement. Exactly the transitions that survived before survive now; the ones that were rejected are not generated. Production caps unchanged (ranking 8,000,000 states / 80,000,000 transitions). Measured with `scale_cap_after_fix` (release, pages of 50; "roomy" rows re-run the ranking alone with a harness-only cap).

**The case that reached the cap before** (40 synthetic sets, mode ALL, bonus-only: `Attack >= T` and `Agility >= 50,000`, compositions exactly `2+2+2`, `4+2`, `3+3`, `6`):

| T | combinations | states | ranking transitions before / after | ranking time before / after | `order_complete` before / after |
|---|---|---|---|---|---|
| 40 | 10,882 | 1,479,108 / 1,479,108 | 87.9M / 5.56M | 2.2-2.9 s / 1.5-1.9 s | cap / **yes** |
| 20 | 12,205 | 1,532,806 / 1,532,806 | 90.3M / 5.64M | 2.3-3.2 s / 1.9 s | cap / **yes** |
| 0 | 12,220 | 1,532,863 / 1,532,863 | 90.3M / 5.64M | 2.3-3.3 s / 1.5 s | cap / **yes** |

The states and the output are identical (the result did not change); the transitions fall by 93.7 percent. Before, 94 percent of the transitions were composition rejections (0 by construction now: they are not enumerated); what the safe bound cuts is 2.2 percent of the ranking's transitions, and the first page (ranking plus the profile walks of 50 combinations) reports 6.3M transitions in 2.3-2.7 s. The time falls by about a third only: most of it is creating and merging states, which stays. The earlier estimate of "25 ns per rejected transition" was too high; the rejections were cheap, and what hurt was their weight on the transition cap.

**20 / 30 / 40 sets after the change** (page of 50; every row `order_complete = yes` unless noted):

| sets | selective (7-50 combinations) | usual compositions, `Attack >= 40` |
|---|---|---|
| 20 | 73k-190k transitions (was 0.20M-0.68M), 10-101 ms | 0.91M (was 5.6M), 0.35 s |
| 30 | 89k-1.1M (was 0.58M-4.7M), 15-934 ms | 2.84M (was 30.3M), 0.9 s |
| 40 | 233k-265k (was 0.7M-1.7M), 21-93 ms | 6.33M (was cap), 2.3-2.7 s |

Selective queries: bonus-only `2+2+2` and `4+2`, direct-piece `2+2+2`, hybrid `4+2`.

**Still reaching the cap** (every composition, no filter, so nothing for the enumeration to skip): 30 sets with `Attack >= 40` (more than 100,000 combinations; needs 211M transitions), 40 sets with `Attack >= 60` (46,338 combinations; 289M) and `>= 40` (843M transitions, 26.8M states), and the lax control `Attack >= 0` (millions of combinations; 20 sets: cap with the first 50 found; 30 and 40 sets: 0 listed). All report `order_complete = false`. They are output-bound (class C), not an overhead of the algorithm, and they are not expected to complete.

## Acceptance criteria (the user's list)

* The main work no longer scales with `3 * N^6` placements: the 40-set bonus-only query (7e11 placements) is answered with 1.4e5 states in 49 ms; a 12-set catalogue (5.7e8 placements) with 15,789 states in 14 ms (`a_mid_size_synthetic_catalogue_is_answered_exactly_and_quickly`).
* Variant counting does not enumerate Concrete Variants: counts are sums of multiplicities (`counting_and_unranking_do_not_enumerate_variants`: 9,720 variants from fewer than 20,000 states in the whole page, and a window of the 4,050-variant profile from fewer than 2,000).
* A late page costs what the first one does (same states: first, middle and last windows; 0.6-2.6 ms in every synthetic size even for profiles of 33,750 variants).
* Bonus-only queries use the reduced state (the cell multiset; no sums); direct-piece and hybrid stay exact (differential corpus) and cost more states (e.g. 10 sets `2+2+2`: 16,602 bonus-only against 58,927 direct-piece).
* The synthetic catalogues of tens of sets no longer meet the old placement cap: only the lax cases do, now through the new cap and reported honestly.
* The growth observed is explained by states and by real results (profiles and combinations returned), not by redundant physical permutations: weapon alternatives add multiplicity, not states (`weapons_are_distinct_variants_but_one_state`).

## Checks (2026-10-01, final)

* `cargo test --workspace --no-fail-fast`: 435 tests pass, none fails, 8 ignored (measurements and the extended differential run, which was run in release: see above). New in this milestone: 11 + 1 differential (default), 12 DP, 8 composition-aware enumeration (`equipment_generator_admissible.rs`), 1 scale, plus the M8 suite adapted mechanically (56) and the application tests.
* `npm test`: 247 pass (33 in `EquipmentGenerator.test.tsx`; stats and wording tests updated).
* The five inherited Python reference cases pass through `run_one` (the tracked report was not rewritten).
* `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `npm run format:check`, TypeScript/Vite build (`npm run build`), Tauri debug build (`npm run tauri -- build --debug --no-bundle`).
* `npm run test:desktop` against `target\debug\unlimited-ninja-desktop.exe` with isolated data directories: 13/13 pass. The user's real profile was never opened; the optimized release executable was not built or launched for M8.1.
* Benchmarks: the ignored measurements in `crates/engine/tests/equipment_generator_scale.rs` (`scale_table`, `scale_cap_risk`, `scale_cap_after_fix`, ...) and `measure_real_combinations`, release, this machine.

## Limits that remain

* The ranking aggregates every cell multiset the safe bound lets through, so lax queries over tens of sets reach the cap (and 30 sets with all compositions yields nothing complete). The number of Structural Combinations a lax query has is itself output-bound.
* With every composition wanted (no filter) the work grows with the output: the queries listed under "Still reaching the cap" complete only with caps far above the production ones, and are reported incomplete. The transition cap (80,000,000) was not changed.
* Each page repeats the ranking (no cache by decision); heavy direct-piece queries over 30+ sets take 0.5-0.7 s per page.
* The cap fallback restarts from the first-slot candidates with a fresh budget (twice the cap in the worst case) and keeps only completed parts: it gives less than M8 gave when it is reached.
* Dominance is unknown for candidate contributions off the six-decimal grid (no content has them). There is no separate "unknown" value in the DTO: `has_tradeoffs = false` and `representative_is_dominant = false` together mean unknown (also for an incomplete walk); known, exactly one is true. The screen only prints the trade-off note and never claims there is none.
* Per-request ranking is a recorded limitation for the future (see "Repeated ranking per page"); no cache or session is planned until a real need appears.
* The bound still treats sets independently inside a fresh group (a relaxation, safe but not tight); a tighter bound would prune more.
* Peak memory was not characterized rigorously (the largest runs created 27 million states in a roomy harness cap; a harness that materialized 400,000 combinations at once used about 20 GB, which is why the harness pages at most 100,000).
* The walks restricted to one structure (the profiles of each combination) and `index_graph` still try every candidate class and reject by the structure's counts; they could use an enumeration like the composition-aware one, but they are not a demonstrated bottleneck. Left for the future if a measurement shows one.
* Output-bound queries (every composition wanted over tens of sets: tens or hundreds of thousands, or millions, of Structural Combinations) may reach the caps and return `order_complete = false`. This is not a failure when the output itself is that large: the answer is exact and incomplete, never approximate and apparently complete. No attempt is made to materialize such outputs exhaustively.
* The ranking is recomputed for every request and page; the solver stays stateless (no cache, no session).

## Future work (not part of M8.1)

* **Generator Search Pool**: choose which Equipment Sets take part in the generation (All catalogue / Owned / Custom selection) and persist the choice; it also shrinks the combinatorics when the whole catalogue is not wanted.
* **Relevance mode**: a visible option, default `Any valid combination`, and `Every set must contribute to at least one requested criterion`, which would deliberately change the result space (so never an internal optimization).
* **Common vs Advanced compositions**: `6`, `4+2`, `2+2+2` as the common ones for Equipment; `5+1`, `4+1+1`, `3+3`, `3+2+1`, ... as Advanced (warning about cost); which partitions of six the screen exposes is decided later. The solver and the domain keep supporting all of them.

## Files

`crates/engine/src/equipment_generator.rs` (rewritten), `crates/engine/src/equipment_generator_reference.rs` (new, feature `reference`), `crates/engine/src/lib.rs`, `crates/engine/Cargo.toml` (feature and self dev-dependency), `Cargo.lock`, `crates/engine/tests/{equipment_generator.rs, equipment_generator_admissible.rs, equipment_generator_differential.rs, equipment_generator_dp.rs, equipment_generator_scale.rs, support/mod.rs}`, `crates/application/src/equipment_generator.rs`, `crates/application/tests/equipment_generator.rs`, `frontend/src/{api.ts, EquipmentGenerator.tsx, EquipmentGenerator.test.tsx, i18n/en.ts}`, `docs/26-milestone-8-1-status.md`, `docs/adr/ADR-032-equipment-generator-state-aggregation.md`, `docs/adr/ADR-031-equipment-combination-generator.md` (contradictory status line corrected), `docs/25`, `docs/05`, `docs/06`, `docs/CURRENT-STATE.md`, `START-HERE-NEXT-SESSION.md`, `README.md`.
