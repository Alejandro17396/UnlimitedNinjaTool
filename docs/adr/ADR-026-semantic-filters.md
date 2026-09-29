# ADR-026 — Semantic filters over existing sets (M5D)

Status: accepted and closed with M5D, 2026-09-30 (implemented 2026-09-29; the Accessory filter-group refinement was part of the acceptance).

## Decision

Add semantic filtering to the Equipment and Accessory Libraries. A query selects **existing set definitions** whose static numeric bonuses satisfy numeric criteria. It is a read-only lookup over the catalogue; it is not a build search.

## Boundary: not an optimizer

Each set is evaluated alone and stage by stage. There is no mixing of sets, no piece combination, no 4+2 or 2+2+2 across sets, no ranking, scoring or "best" result. The evaluation is `sets × registered stages × criteria`; nothing combinatorial exists. The optimizer/combiner is a later, separate phase.

## Where the rules live

All rules are in `engine::semantic_filter` (Rust). React builds the query, keeps the draft/applied state, sends it and renders the answer (ADR-011). No second definition of "static", stage resolution, thresholds, pairs or compatibility was written:

- **Static eligibility** is `grant_effects` → `apply_effect`, the path that produces the manual builders' ledger. Effects that are triggered, chancy, conditional, timed, unsupported (`calculation_support: NONE`, extensions, non-immediate timing) or not aimed at the wearer are excluded exactly as there. `PARTIAL` support counts because the engine counts it.
- **Compatibility** is the Static Summary key (`summarize`: stat, operation, stacking rule, cap policy) after partitioning by recipient. Only additive contributions are summable; multipliers and unknown stacking are not queryable. Flat and percentage points are never combined.
- **Bonuses and stages** come from the existing lookups (`available_stages`/`accessory_progression`, `recorded_set_bonus`, `recorded_pair_bonus`, `recorded_full_bonus`). `UNSPECIFIED` stays unranked and distinct from BASE.

## Semantics

- Equipment scope = threshold 2/4/6 of one set. `BONUS_ONLY` reads that bonus; `CUMULATIVE` adds the same set's lower thresholds up to it. 2-piece: both coincide.
- Accessory scope = Force/Chakra/Agility/Power pair (that pair's bonus) or Full Set: `BONUS_ONLY` = the 8-piece bonus, `CUMULATIVE` = four pairs + 8-piece, same set. An Accessory query is a set of independent **filter groups**, at most one per scope (see below).
- Stage: exact registered stage or any registered stage; every stage is evaluated independently; a stage that lacks a bonus the scope needs is *not evaluable* and never matches (no interpolation, no completion from another stage).
- Criteria: a flat list of `{stat, contribution type (only when the stat has several), comparator >= <= = > <, value}`, combined with ALL or ANY **per set + stage**; criteria are never satisfied by different stages. A stat with no static contribution in the scope never matches.
- Piece stats are outside the scope. Effects that are not static are outside v1 and reported only as a count in the explanation.

## Accessory filter groups and piece projection (refinement after the first visual review)

Accessory zones (Force = Headband + Necklace, ...) are filled separately, so projecting eight pieces for a matching pair was the wrong default. Decisions:

- **Semantic match and piece projection are separate.** Matching is decided by the group's criteria. Projection only chooses which pieces of a matching set become Library candidates and never changes what matches. Pair scopes project `MATCHING_PAIR` (the two slots of the pair) by default and optionally `ENTIRE_MATCHING_SET`; Full Set always projects the eight pieces. The scope -> slots mapping is Rust's (`AccessoryScope::slots` over `ACCESSORY_PAIRS`); React does not know it.
- **Filter groups.** A query is `groups: [{scope, aggregation, stage, match_mode, criteria, projection}]`, at most one per scope (a duplicate scope is rejected). ALL/ANY applies to the criteria inside a group. Between groups there is no boolean operator: each group is an independent search for candidates for one zone, and their projected pieces are united. Several groups of one scope, OR/NOT, nesting and `(A AND B) OR (C AND D)` are deliberately not supported.
- **Union.** `candidate_pieces` unites the groups' pieces by `(set_id, piece_id)`: a piece appears once and keeps a reason (scope, tag, matching stages) per group that projects it.
- **Composition.** `semantic candidates ∩ simple Library filters = visible cards`; the Current Loadout is untouched.
- **Equipment is unchanged**: a matching Equipment set keeps all its pieces as candidates because thresholds 2/4/6 are not independent slot families.

## API

Read-only Tauri commands `filter_equipment_sets(query)` returning `SemanticResultDto` (scope, applied aggregation, evaluated sets, and for each matching set the matching stages with criteria: calculated/required value, comparator, contribution type, contributing bonuses) and `filter_accessory_sets(query)` returning `AccessorySemanticResultDto` (per group: scope identity, unit, applied aggregation and projection, matches with their `piece_ids`; plus the united `candidates` with their reasons). The catalogue-derived choices (scopes, whether aggregation matters, stages, filterable stats with their contribution types) are an additive `semantic` field of the existing options DTOs, so opening a Library runs no query. The frontend maps its neutral `SemanticQuery` to each command in `api.ts`. No SQL, schema, pack or content change.

## UI

`Advanced Filters` sits in the Library toolbar; a temporary drawer from the right edits a **draft**, and only **Apply** replaces the applied query (Cancel/Escape/scrim discard). The Library keeps its width. Equipment: one query with an applied-filters summary (headline, removable chips capped at three plus `+N more`, Edit filters, Clear all, `matching sets · visible pieces`). Accessories: one editor per scope in the drawer, and a summary that is a wrapping row of one card per group plus counters for pair matches, full-set matches and visible pieces. The semantic result is an extra predicate that composes with Search, Set, Kind/Slot (`matching sets ∩ simple filters = visible pieces`); it never touches the Current Loadout. A match tag on each card opens the existing popover pattern with the explanation. Requests use the existing `useEvaluation` pattern (newest wins; stale answers are dropped). Filters are not persisted.

## Consequences

The Library stays a piece library; filtering is by set. Future modes (piece stats, conditional effects, target filters, ScenarioEvaluator-backed queries, ranking) need their own decisions. The `useEvaluation` hook now also clears its result when its input becomes `undefined`.
