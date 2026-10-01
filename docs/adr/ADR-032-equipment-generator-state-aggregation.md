# ADR-032 — Equipment Generator scalability: state aggregation (M8.1)

Status: **accepted and closed 2026-10-01** (`feat(generator): close M8.1 Equipment Generator scalability`), after a pre-closure review that produced the last-layer pruning and the composition-aware enumeration below. It changes how [ADR-031](ADR-031-equipment-combination-generator.md)'s results are computed, not which results exist.

## Context

M8 found, counted and grouped results by walking the concrete placements of the six slots (`concrete placements -> evaluate -> Stage Profile -> Structural Combination`; Structural Combination and Stage Profile were keys derived at the leaves). Its cost grew with the number of placements, about `3 * N^6` for `N` set/stage cells (three weapons in the weapon slot), and every page repeated walks: the ranking of all combinations for each page of combinations, and two walks over the profile's loadouts for each page of Concrete Variants. The whole real catalogue (N = 7, 352,947 loadouts) made that cheap, but a catalogue of tens of sets would reach the 20,000,000-placement ranking cap (about N = 14 with a lax query) and then `order_complete = false`.

## Decision

Keep M8's semantics exactly and change the strategy: **aggregate states instead of enumerating placements**. M8's placement-first solver is frozen as the test oracle; production has one engine.

### What did not change (the contract)

Structural Combination, Stage Profile and Concrete Variant identity; `4 + 2` against `2 + 2 + 2`; query semantics (ALL/ANY, comparators, the touched mask: a criterion nothing contributes to never matches); the three listing orders; counts; representatives, `has_tradeoffs` and `representative_is_dominant`; pagination, cursors and structured errors; contextual previews; Open in Equipment Builder; Save as Loadout. M8's tests are the oracle (all 56 engine, 16 application, 247 frontend and 13 desktop tests, with the exceptions listed in the M8.1 report).

### Aggregate state

The solver is a dynamic program over the six slots in canonical slot order (weapon, armor, headband, cloak, boots, belt). The state after `d` slots is:

* the **sorted multiset of the `(set, stage)` cells** of the pieces placed so far. It fixes every set's stage histogram and therefore its bonuses; it deliberately forgets which slot holds which piece (the future depends only on the depth and on the state);
* the **running sums of the criteria that piece stats feed** (`f64`, interned and compared by bits) and the **touched mask** of those criteria.

Each state carries an exact **multiplicity** (how many concrete placements collapse into it, `u64`, overflow is an error) and the **canonically first path** (candidate indices, lexicographic = canonical order) that reaches it; the minimum of the two merges is the first path of the merged state. Candidates of one slot that behave identically for the state (same cell, same value for every piece-fed criterion, same mask) fold into a **class** with a multiplicity. They stay distinct Concrete Variants (different piece ids): counting multiplies, unranking walks the candidates.

### Criteria classes

`CriterionClass { None, BonusOnly, DirectPiece, Hybrid }` is **derived from the pool**: a criterion is piece-fed when some candidate's tally touches it and bonus-fed when some set bonus's tally does; no stat name is consulted. `BonusOnly` criteria are not part of the sums in the state: their total comes from the stage histograms through the set bonuses, which makes bonus-only queries a specialization of the same DP (the state is just the cell multiset), not a second solver.

### SetTables

`select_set_bonuses(definition, stages)` (the function `evaluate_equipment_build_for` calls) is memoized per set and stage histogram (`SetMemo`): histogram -> active bonuses (with their effective stages) -> bonus tallies. Nothing re-implements `stage_qualifies`, the 2/4/6 rule or the progression helpers. It is resolved lazily, for the final states a walk reaches (as M8's `leaf_eval` did for the leaves it reached), so a malformed definition fails with `EVALUATION_FAILED` when a state that reaches it is evaluated, not when the solver is built.

### ProfileDp

Final states are turned into M8's `PKey` (structure, active bonuses, fixed-point totals), counted and aggregated:

* `rank_structures`: per Structural Combination, the canonical first loadout and the best query vector over its satisfying final states. No concrete loadout is visited; the cursor stays "the canonical first loadout of the next combination".
* `build_combination`: the same walk restricted to one structure, grouped into profiles with exact variant counts (`variant_count` is a sum of multiplicities, never an enumeration).

Pruning uses only provably safe bounds: the piece sums placed plus the best remaining piece per slot, plus the bonuses the remaining pieces could still reach. The bonus part is tighter than M8's: it distributes the remaining pieces between the sets already present (each may add pieces) and "fresh" sets (the best group per set, partitioned without limit: a relaxation, therefore an upper bound). A state is cut only when no completion can satisfy the query; anything uncertain is kept. There is no dominance pruning of query states, top-N, beam, heuristic or sampling.

### VariantIndex

For one Stage Profile the walk keeps its state graph (restricted to the profile's structure) and indexes it backwards: for every state and listing group, how many completions end in a final state of the profile. The listing groups are the distinct `VariantOrder::stages` (the six piece ranks sorted from the most advanced; criteria tie inside a profile). That gives `total` and the group sizes; a window is **unranked** by descending the graph in canonical candidate order and skipping whole branches by their counts. The order is exactly M8's: query vector (constant inside a profile), piece-stage progression compared lexicographically (never summed), canonical path. A page costs the size of the profile's state graph, not of its variants (a late page costs what the first one does).

### Representative and dominance witness

M8 kept, per profile, the componentwise maximum of every static contribution of all its variants and a dominant variant when one reaches that maximum. M8.1 computes it on the graph without any per-variant sum: per contribution (every stat and contribution type of the definitions), the best sum any completion of a state reaches; an edge is *tight* when it keeps a state's best for **every** contribution at once; the first path in canonical order made only of tight edges is the witness (failed states are memoized). It is the canonically first variant that reaches the maximum vector, which is what M8's running comparison also ended on. Without a witness the representative is the profile's canonically first variant, as before. The bonus part is the same for every variant of a profile, so only piece contributions are compared, in fixed point (six decimals).

If any candidate's contribution is not on the six-decimal grid (a value with seven or more decimals), the fixed-point comparison could differ from M8's rounded sums, so dominance is reported **unknown** (`has_tradeoffs = false`, `representative_is_dominant = false`, the representative is the first variant) instead of guessed. No content has such values today.

### Numeric parity

`Comparator::holds` (relative tolerance 1e-9), `f64` and the six-decimal keys (`round(v * 1e6)`) are untouched. What can differ from M8 is the **order of one addition chain**, and only that:

1. **What changed.** M8's `leaf_eval` started each criterion at `0.0`, added the six pieces' values in slot order, and then added, set by set **in the order the sets first appear in the slots** (a path-dependent order), each selected bonus's value (bonuses of one set in threshold order). M8.1 adds the six pieces in the same slot order (the state keeps those `f64` sums and merges only bit-identical ones, so merging never changes what M8 computed for either path) and then adds the bonuses set by set **in set-id order** (same threshold order inside a set). The only difference is therefore the relative order of the bonus contributions of different sets.
2. **Why it can only be last-bit noise.** Floating-point addition is commutative; reordering at most nine addends (three bonuses of at most three sets in a six-piece loadout) changes the result by a few units in the last place (a few times 1e-16 relative to the total), never more. The piece part, which is the large part, is identical.
3. **Why the observable semantics do not change with the current content.** Every numeric value in the three Equipment sets is an integer (31 distinct values, the largest 865,000), so every partial sum is an integer far below 2^53, exactly representable: any summation order gives the same bits, and M8.1's totals equal M8's bit for bit. For fractional values (percentage points such as 12.5, or decimals like 0.1) the argument is: a decision (`holds`, a profile key) can only differ if the exact total lies within those few ulps of a decision boundary, that is of `required -/+ 1e-9 * max(|required|, |total|, 1)` or of a half step of the six-decimal rounding. The second boundary cannot be reached by values on the six-decimal grid (an exact total on the grid is half a step away from it). The first is a property of the criterion's value, which the user types: it could in principle sit within about 1e-15 relative of `total -/+ tolerance`, so a rigorous proof for arbitrary thresholds cannot be given; it needs a threshold equal to a total minus the tolerance to fifteen digits. If it ever mattered, the exact remedy is to carry the first-appearance order of the sets that have bonuses in the state; it was not done because no real case exists.
4. **What protects the claim.** `thresholds_tolerance_and_summation_orders_agree_with_m8` (three sets whose 2-piece bonuses are 0.1, 0.2 and 0.3, so M8 sums them in every slot order, 0.1+0.2+0.3 and 0.3+0.2+0.1 giving different bits; every comparator at the exact total, 1e-10 and 1e-7 above and below it, and at neighbouring values), the touched/untouched and zero fixtures, `values_beyond_the_fixed_point_grid_keep_keys_counts_and_order` (totals that collide after quantization), the real catalogue differential (integers), the synthetic M8 sets (negative bonus, flat and percentage) and the seeded pseudo-random corpus, whose bonus values are scaled by `1 + 0.2 * stage` and are therefore inexact decimals (default: 24 cases; extended: 3 seeds x 120 cases, 1,644 combinations, 10,425 profiles and 656,508 variants compared, zero discrepancies).

### Dominance and the six-decimal grid

The dominance witness compares contributions in six-decimal integers, as M8 compared its rounded sums. If any candidate contribution is not on that grid (a value with seven or more decimals) the integer comparison could differ from M8's rounded `f64` sums, so dominance is reported **unknown** instead of guessed. The DTO has no separate "unknown": `has_tradeoffs = false` and `representative_is_dominant = false` together mean unknown (also what an incomplete walk reports); when the answer is known exactly one of them is true (tested: `has_tradeoffs != representative_is_dominant` for the complete, on-grid profiles of the trade-off fixtures). The screen only ever prints a trade-off note when `has_tradeoffs` is true and never claims that there is none or that a dominant variant exists, so unknown cannot be read as "no trade-off". Documented in the DTO comments and in the M8.1 report. No content has such values today (all current values are integers).

### Work caps

The placement cap is gone. Each walk has a cap on **distinct states created** (memory) and **transitions considered** (time): 8,000,000 and 80,000,000 for the ranking, 4,000,000 and 40,000,000 for one combination or one profile. A walk that reaches its cap does not fall back to anything: it restarts, first-slot candidate by first-slot candidate in canonical order, with a fresh budget, and keeps only the parts it completed (a part cut by the cap is discarded entirely).

What is guaranteed, level by level, when a cap is reached:

* **Complete results proven.** A Structural Combination that is listed was built by its OWN walk restricted to its structure. If that walk completed, its profiles, exact variant counts, representatives and `complete = true` are exact and final, whatever happened to the ranking. Its position in the list is another matter (below).
* **Structural Combinations not examined.** Only the ranking is cut. Combinations whose satisfying loadouts all lie in first-slot candidates not completed are not listed at all: `order_complete = false` says combinations may be missing.
* **Ordering not final.** A listed combination's best query vector (its place in the order) is the best over the completed parts only; a better vector may exist in the part not examined, so even the relative order of the listed ones is not proven. The M8 wording "ordered among themselves" was therefore wrong and is corrected.
* **Partially processed combinations and incomplete profiles.** If the walk of ONE combination is cut, the combination is `complete = false`: its profiles are those found in the completed parts (others may exist), counts are lower bounds, dominance is unknown (both booleans false), and its windows list only real variants of the examined part with `complete = false`.
* **`complete = true` and `order_complete = true` are only set when no cap was reached on the walk the flag describes** (`Forward.complete`), never on partial information; the chunked fallback sets the flag false even when every chunk happened to finish (conservative). Counts are never presented as exact when only a lower bound exists (they carry `complete = false` and the UI says "at least").

Why a capped walk gives **less than M8 gave**: M8's capped DFS stopped at an arbitrary leaf and kept everything it had completed up to there (a canonical prefix, at leaf granularity, with all its work accumulating). The DP's saving comes from merging states across the whole space: when the global walk reaches its cap there is no finished final state at all, the budget it used is spent, and the fallback has to redo the work in canonical slices, each without the sharing between slices and discarding the slice that was cut. Production never switches to the old DFS to recover that, by decision (no silent fallback, no heuristic choice of "promising" parts): the result is exact and incomplete, never approximate and apparently complete.

### The last layer (found in the pre-closure review, corrected afterwards)

The first version of the DP applied the composition filter and the safe bound only while `depth + 1 < DEPTH`, so the transitions into the complete state were never pruned (M8 applied the composition test at the leaf). For composition-filtered queries on tens of sets that made the final layer 90 to 95 percent of all states and the cap bind much earlier than the output size required.

The guard was removed: both predicates now also apply when the last slot is placed. It is pruning only, with no new rule:

* On a complete signature (six pieces, which is what the last slot makes) `composition_allows` is exactly `composition_holds`: compositions are normalised on entry (sorted descending, every part positive, sum equal to the number of slots), so "every placed part is at most the wanted part" with both summing to six forces equality and the same length. `wanted` applies `composition_holds` to every final state anyway.
* `feasible` with no slot left bounds each criterion by the placed sum, a suffix of zero and the bonuses reachable with the pieces already placed (the same bound the earlier layers use for their `remaining = 0` term), with the same tolerance slack as the comparator; it only says "no" when `satisfied` could not hold either.

The observable result is unchanged: the differential suite (default, and the whole corpus in release with the pseudo-random extended run) reports zero discrepancies against the M8 oracle. What changed is the work: see the M8.1 report ("After the last-layer correction").

### Composition-aware candidate enumeration (second pre-closure round)

With wanted compositions the ranking walk no longer extends every state by every candidate class of the slot and lets `composition_allows` reject most of them (94 percent of the transitions of the 40-set, usual-compositions query were such rejections). The classes of each slot are indexed by set (`by_set`, `class_sets`) and a state is extended only by the classes of the sets that the composition still admits (`EquipmentSolver::admissible`).

**Algorithm.** From a state with `placed` = pieces per set so far (sorted cells, already available as `present`):

1. For every set already placed, try one more piece of it: the set is admitted iff `composition_allows(placed with that count + 1)`. One evaluation per placed set (at most five).
2. For a set not placed yet, a new part of one piece: all of them are admitted iff `composition_allows(placed + one new part of 1)`. One evaluation, because the predicate depends on the multiset of counts only, never on which set is new.
3. The classes enumerated are those of the admitted placed sets plus those of every not-placed set that has a class in the slot (the sets with no candidate in the slot simply have no class: physical availability is untouched).

With no wanted composition, or for the walk fixed to one first-slot candidate, the full class list is used as before and the existing post-placement check stays.

**Why it is exact.** `composition_allows(p)` is true iff some wanted signature `s` (sorted descending, positive parts, sum = number of slots) has `len(p) <= len(s)` and `p[i] <= s[i]` for every placed part: then the parts can be grown to `s` with exactly the slots that remain (`s[i] - p[i]` more pieces on part `i`, the rest of `s` as new parts), so a completion into a wanted composition exists, and if no signature satisfies it none does (the parts are sorted, growing a part cannot make a larger part smaller). The filter therefore keeps precisely the transitions the previous code kept after placing the piece and rejected the rest before creating them: the transitions that survive are the same, in a different order. Order does not matter for the results: states are merged by key with a minimum over canonical paths and a sum of multiplicities, both commutative. Nothing in the rule reads the query's criteria, so a set that contributes nothing to any criterion is admitted exactly when its structure fits (A x2 + B x2 already satisfying the query still extends with C, D, E, ... x2). The set of satisfying final states, `SKey`, `PKey`, multiplicities, representatives, orders and cursors cannot change; the first-slot-candidate walk (the cap fallback) keeps its own check.

**Compositions.** It is derived from the normalised wanted signatures, whatever they are: `6`, `5+1`, `4+2`, `4+1+1`, `3+3`, `3+2+1`, `3+1+1+1`, `2+2+2`, `2+2+1+1`, `2+1+1+1+1`, `1+1+1+1+1+1` and any list of them (a part is admitted when any of the wanted compositions can use it). Tested against an independent brute force over every state of six sets and every partition (`the_rule_equals_the_brute_force_definition_for_every_composition_and_state`), and against the M8 oracle (`every_partition_of_six_agrees_with_m8`).

**Statistics.** Transitions into inadmissible classes are not generated, so they are no longer counted in `transitions_considered` nor in `states_pruned`; `states_pruned` is now the transitions cut by the safe bound (and, in the walk restricted to one structure, by that structure).

**Effect.** 40 synthetic sets, `Attack >= 40` and `Agility >= 50,000`, compositions `2+2+2, 4+2, 3+3, 6`: the ranking goes from 87.9 million to 5.56 million transitions (same 1,479,108 states, same 10,882 combinations), about 2.2-2.9 s to 1.5-1.9 s; with the production cap of 80 million transitions it now completes with a wide margin. Most of the remaining time is the creation and merging of states, which this change does not touch. See the M8.1 report.

### SearchStats

`steps`, `evaluated` and `pruned` described placements and loadouts. They are replaced by `states_processed` (distinct aggregate states created), `transitions_considered` and `states_pruned` (transitions cut by a safe bound or, in a walk restricted to one structure, by that structure; classes the wanted compositions do not admit are not enumerated at all). The UI says "states processed", not "loadouts examined".

### The M8 solver as oracle

`engine::equipment_generator_reference` (feature `reference`, enabled only by the engine crate's own tests through a self dev-dependency) is M8's solver as closed: `ReferenceSolver`, including the exhaustive flat `page()`. `EquipmentSolver::reference()` builds it from the same query and pool. The differential suite compares the two on the real catalogue, the synthetic M8 sets, reduced and non-uniform pools, edge fixtures and a seeded pseudo-random corpus.

## Future work recorded here (not part of M8.1, nothing of it is implemented)

* **Generator Search Pool.** A user-chosen set of Equipment Sets that take part in the generation (All catalogue / Owned / Custom selection), persisted. It also reduces the combinatorics naturally when the whole catalogue is not wanted. Own milestone.
* **Relevance mode.** An explicit option next to the default `Any valid combination`: `Every set must contribute to at least one requested criterion`. It would deliberately change the result space, so it must be a visible user option, never an internal optimization (the structural pruning above never looks at the criteria for that reason).
* **Common vs Advanced compositions.** Expose `6`, `4+2` and `2+2+2` as the common ones (the normal forms for Equipment in the current game) and keep `5+1`, `4+1+1`, `3+3`, `3+2+1`, ... as Advanced (with a warning about cost); decide later which partitions of six the screen exposes. The domain and the solver keep supporting all of them; no change to the Composition UI now.

## Not decided here / consequences

* Each request is stateless and repeats the ranking DP (milliseconds on the catalogue; 0.1-0.7 s per page for the heavier synthetic cases, see the report). No cache, session or invalidation was introduced. **Recorded limitation for the future:** if per-page ranking cost ever matters (heavy direct-piece queries over 30+ sets, or the capped lax queries) it needs a design of its own (ordered lazy ranking or a search session); a stopgap cache was deliberately not added.
* The ranking still visits every cell multiset the bound lets through, so its cost grows with the number of sets for lax queries; the number of Structural Combinations itself is output-bound.
* **Final limitations recorded at closure.** (1) Queries with every composition wanted over tens of sets can have tens or hundreds of thousands, or millions, of Structural Combinations; they may reach the caps and report `order_complete = false`, which is not a failure when the output itself is that large. (2) The walks restricted to one structure and `index_graph` still try every candidate class and reject by the structure's counts; a composition-aware enumeration like the one above could help them, but no bottleneck is demonstrated and it is left for the future. (3) The ranking is recomputed per request and page; the solver is stateless. (4) Peak memory was not characterized rigorously. (5) Exhaustive materialization of huge outputs is not attempted. (6) The caps (ranking 8,000,000 states / 80,000,000 transitions; one combination or profile 4,000,000 / 40,000,000) were not changed during the closure.
* The dominance witness needs the six-decimal grid (above).
* The differential suites run in the default profile at a reasonable size, and the extended run is meant for release (`--ignored`); no build profile was changed.
