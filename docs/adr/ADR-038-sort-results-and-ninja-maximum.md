# ADR-038 — Sort Results are Rust-owned orders, never filters; Ninja Maximum is its own exact engine

Date: 2026-10-05. Status: accepted (implementation 2026-10-05; see
[docs/36](../36-sort-results-and-ninja-maximum.md)).

## Context

Equipment and Accessory Generate rank every Structural Combination of a query once, in Rust, and keep
the ranking as the Generator's session; React holds only the pages it visited. Users asked to reorder
valid results by a stat without touching the thresholds, and to learn the range of a stat in the Ninja
Generator before choosing thresholds.

## Decisions

1. **Sort is a property of the search, owned by Rust.** An order is a list of keys (stat or an
   aggregate of a catalogue display group, plus a direction) that travels beside the query. It is part
   of the session key, the rebuild, the pages and the variants. Changing it re-ranks the same query over
   the same frozen pool; the pages React holds are never sorted. No streaming and no provisional
   ranking exist because the ranking is complete before the first page.
2. **Generate and Sort stay separate.** Sort keys are extra dimensions: they split Stage Profiles (the
   identity must carry what the order reads) but are exempt from satisfaction, pruning and relevance, so
   they can never change which loadouts are valid or how many. Zero keys is the previous behavior,
   exactly. Absent values go last in both directions.
3. **Aggregates are order values, not stats.** `Defense Highest/Lowest` are `max/min` of the members of
   the catalogue's `group:defense`; no stat `Defense = Physical + Strategy` exists. A member without a
   contribution counts as 0 inside an aggregate.
4. **The sort limit is separate from the criteria limit** (`MAX_SORT_KEYS = 4`, `MAX_SORT_DIMS = 6`), and
   it is NOT what protects the search: set-bonus-fed keys are free, piece-fed (flat) keys multiply
   states and can exceed the ranking cap whatever the key count. A sort that cannot finish within the
   cap is not applied partially; the results keep the default order and say so.
5. **Ninja Maximum is its own engine with the Ninja numeric contract.** It reuses the Ninja gear
   preparation and exact distributions, not the Equipment/Accessory Maximum solvers, and shares only
   result vocabulary. Candidate restrictions limit it, requirements never do. `EVERY_SET_CONTRIBUTES`
   reads the form criteria's directions, or the objective itself when there are none. Precision is the
   Ninja engine's binary grid (1/64): off-grid values are unsupported, never rounded. A witness is a
   `ManualNinjaBuild` re-evaluated by the canonical evaluator; a mismatch is an error.
6. **Ninja Sort is out of scope**: ordering 10^26 builds by a stat is top-k optimization.

## Consequences

Re-sorting costs a Generate. Profile counts can differ between orders. Equipment/Accessory Maximum,
the search-session contract and the default listing order are unchanged. Ninja Maximum over the whole
catalogue's every Awakening and Nature exceeds the default work budget and says so.
