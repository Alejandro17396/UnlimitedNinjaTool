# ADR-033 — Accessory Combination Generator: four pair units (M9)

Status: **implemented 2026-10-01, awaiting the user's review; not closed.** It applies the contract of [ADR-031](ADR-031-equipment-combination-generator.md) and the state-aggregation strategy of [ADR-032](ADR-032-equipment-generator-state-aggregation.md) to the Accessory loadout, whose structure is different.

## Decision

Add an **exact constraint solver** that answers "which COMPLETE eight-piece Accessory loadouts, with the four pairs active, satisfy these static criteria?". Like the Equipment generator it is not an optimizer: no score, ranking, Pareto front, "best build" or heuristic, and nothing valid is dropped. Its contract is `criteria + candidate pool -> solver -> loadouts`. It is standalone/unbound (`evaluate_accessory_build_for` without a wearer) and counts only the static contributions the Static Summary counts.

It is **not** a better Accessory Builder filter. The Builder's semantic filters (ADR-026) ask which existing sets have a property on one pair or on the full set, at one uniform stage. The generator asks which whole loadouts, with pieces of different sets and different stages, reach totals globally.

## The unit is the pair, not the slot

The eight slots form four canonical pairs (ADR-007). A pair bonus depends on its two pieces only, so the four pairs are independent except for three things: criteria add up across them, the full-set bonus needs all eight pieces from one set, and the listing order compares the eight pieces together. The solver therefore works on **four pair units**, not eight slots, and not on a multiset of cells like the Equipment DP (whose bonuses depend on piece counts per set, not on slots).

### Active pairs only (M9)

A search covers loadouts in which all four pairs are **active**: both pieces belong to one set and `select_pair_bonus` returns a really recorded bonus for their stages. A pair of two sets (`DifferentSets`) or of one set that records no bonus they reach (`NoBonusRecorded`) is valid in the domain and in the Accessory Builder but is outside this search space. No checkbox, disabled option or hint of a "mixed pairs" mode exists. Future work: **Allow mixed/inactive pairs** as an Advanced option that would warn that mixed pairs do not activate their bonus and that allowing them can greatly increase the search space and time.

### Identities

```text
Structural Combination   Force -> Set, Chakra -> Set, Agility -> Set, Power -> Set
Stage Profile            + the stage of each pair bonus + the Full Set bonus stage (if any)
                         + what each criterion adds up to (fixed point, six decimals)
Concrete Variant         the exact ManualAccessoryLoadout: set, piece_id and stage per slot
```

* The order of the families matters (`Force = A, Chakra = B` is not `Force = B, Chakra = A`: bonuses differ per family). The identity is never reduced to "A x4, B x2": it would lose which pair activates which bonus.
* **Full Set is derived, not a structural type.** `[A, A, A, A]` means the eight pieces belong to A and may activate A's full-set bonus; if A records none, the structure is still valid with `full set = none`.
* **Effective bonus stage** is the stage of the bonus really selected (`select_pair_bonus` / `select_full_bonus`), not the lowest piece label: pieces R1 + R1 with a bonus recorded at BASE only give BASE. The full-set stage is resolved from the stages of the eight pieces and is **not** derived from the four pair stages (they may differ: `7 x R1 + 1 x BASE` gives pairs R1, R1, R1, BASE and a BASE full set).
* A Concrete Variant is identified by `piece_id`: nothing assumes one piece per `(set, slot)` (the schema does not guarantee it). Several candidate pieces for a slot of a set are distinct variants.

### Contribution source

`ContributionSource` is a visible choice of the query (default `SetBonuses`):

* `SET_BONUSES`: criteria are computed only from the active static effects of the Pair bonuses and the Full Set bonus. The direct stats of the eight pieces take no part in satisfaction, the query vector or the totals (they still exist in the evaluation and take part in the representative and the trade-offs).
* `TOTAL_ACCESSORY`: direct piece stats + active Pair bonuses + active Full Set bonus, added with the Static Summary rule. A stat fed by a piece, a pair bonus and the full set adds all of them.

The classification `None / BonusOnly / DirectPiece / Hybrid` of each criterion is **derived from the pool and the source** (what candidate tallies and bonus tallies really touch), never from stat names. In the current pack the four attributes are fed by pieces and the rest by bonuses, but that is an accident of the loaded content, not a rule: the hybrid fixtures (Agility on pieces, in a Pair bonus and in the Full Set) exercise both sources with no code exception. The stats on offer depend on the source (`accessory_generator_kinds`).

### Relevance

`Relevance` is a visible choice (default `AnyValid`). `EverySetContributes` keeps a combination only if **every distinct set used** contributes to at least one requested criterion, **through an effect that is really active in that loadout**:

* per set, per *element* (one active pair bonus, the active full-set bonus, and under `TOTAL_ACCESSORY` each piece), the element's net contribution to each criterion; the set contributes when some element moves some criterion in the direction its comparator asks (`>=`, `>` larger; `<=`, `<` smaller; `=` has no monotonic direction, so any non-zero change counts, documented);
* the full-set bonus of C counts only in `[C, C, C, C]`; "C could give CC with a Full Set" is not a contribution in any other structure;
* a set need not reach any threshold on its own; contributing is not satisfying;
* an element that moves a criterion the wrong way does not make its set relevant;
* the source decides which elements exist (pieces count only under the total).

It changes the result space on purpose, so it is a visible option and never a hidden prune: the structural pruning of the walks never looks at it (it is a predicate on final states, and on the canonical ledger when a result is confirmed).

### Algorithm

* **Prepare.** Candidates per slot in canonical order (set id, piece id, stage level). For every set of the pool: `check_canonical_pair_bonuses`, the pair and full-set bonuses with their static tallies (`grant_effects`), the progression. For every unit, every physical pair of two candidates of one set for which `select_pair_bonus` returns a bonus is a **member**; members that behave identically for the aggregate state fold into a **class** with an exact multiplicity (same set, same bonus, same piece contributions to the criteria the pieces feed, what the full set needs to know of their stages and, under `EverySetContributes` with piece-fed criteria, whether a piece moves a criterion favorably).
* **State.** After some units: the bonus chosen for each unit, the interned running sums of the piece-fed criteria (added first piece then second piece, in slot order, as the canonical ledger does), and, only while every unit so far belongs to one set that records a full bonus, the **sorted stage positions of the pieces placed** (`track`): exactly what `select_full_bonus` consumes. Bonus-only criteria carry no sum.
* **Full set.** At the last unit a pure state calls `select_full_bonus` with the eight stage labels (memoized). It never substitutes `min(pair stages)`.
* **Walks.** `forward` over the four units with exact multiplicities and the canonically first path; `Restrict` limits it to one structure or to one set of pair bonuses; caps in states and transitions (ranking 8,000,000 / 80,000,000; one combination or profile 4,000,000 / 40,000,000, the baseline of ADR-032) with the same first-candidate fallback and the same honesty (`order_complete`, `complete`, "at least").
* **Safe bounds.** Per criterion: placed piece sums and chosen bonuses, the best class of every remaining unit (exact, because the units are independent and additive) and the full-set bonus of the one set the prefix still belongs to (zero once two sets are mixed). A state is cut only when no completion can satisfy the query.
* **Counting and unranking.** A profile's variants are indexed on its own small state graph (members as edges, with the stage advancement of the pieces in the key): backward counts per state and per listing group give the total, and a window is unranked by skipping whole branches. A late page costs what the first does.
* **Representative and trade-offs.** The exact witness of ADR-032 over the piece contributions of the profile's graph (tight edges for every contribution at once, canonical order); unknown (both flags false) when the walk was cut or a contribution is off the six-decimal grid.

### Listing order

`Structural Combination`: best reachable query vector, then the canonical key (the set ids of Force, Chakra, Agility, Power). `Stage Profile`: query vector, then progression (the levels of the up to five active bonuses sorted from the most advanced down, so no family is favoured), then a canonical key (levels in family order, then the totals). `Concrete Variant`: query vector, then the stage progression of the eight pieces (levels sorted from the most advanced down, compared lexicographically, never summed; `UNSPECIFIED` is level 0, never BASE), then the canonical key of the eight selections. The cursor is a complete loadout, inclusive: the canonical first loadout of the next combination.

### Reference and differential testing

`engine::accessory_generator_reference` (Cargo feature `reference`, enabled only by the engine crate's own tests; no production crate enables it and nothing calls it at run time, no fallback) enumerates every complete loadout of a pool and asks `evaluate_accessory_build_for` about each: pairs, full set and ledger decide everything; grouping and ordering use plain sorting. The differential suite compares both on the real pack, synthetic sets, a hybrid-stat fixture, reduced pools, missing stages and slots, duplicate pieces, UNSPECIFIED, absent full sets, negative bonuses, every comparator, ALL/ANY, both sources, both relevance modes, errors and a seeded pseudo-random corpus.

### Step 0: the selectors were extracted from the evaluator

`select_pair_bonus`, `select_full_bonus` and `check_canonical_pair_bonuses` now live in `engine::accessory_build` and `evaluate_accessory_build_for` calls them. A digest of the evaluator's whole answer over the 390,625 loadouts of the real pack was recorded before and is identical after (a sample of 6,404 runs in the default suite).

## Not decided here

Allow mixed/inactive pairs; Generator Search Pool (All catalogue / Owned / Custom) shared with Equipment; filters by number of sets or distribution (`4`, `3+1`, `2+2`...; none of them wastes a pair bonus, so Equipment's Common/Advanced compositions were not copied); a stateless ranking per page (as in ADR-032).
