# ADR-031 — Equipment Combination Generator (M8)

Status: **accepted and closed 2026-10-01** (`041bb79`). It was implemented 2026-09-30 and revised four times after manual tests (combination families, then Structural Combination / Stage Profile / Concrete Variant, then ordered and paginated variants with contextual previews, then one listing order per level) before the user accepted it. Its results, identities and orders are the contract that [ADR-032](ADR-032-equipment-generator-state-aggregation.md) (M8.1) preserves while replacing how they are computed; where this ADR describes the placement walk, the step budget or `budget_exhausted`, ADR-032 is the current design.

## Decision

Add an **exact constraint solver** that answers "which complete six-piece Equipment loadouts satisfy these static criteria?". It is not an optimizer: there is no score, weight, ranking, Pareto front, "best build" or heuristic, and nothing valid is ever dropped. Its contract is `criteria + candidate pool -> solver -> loadouts`.

## The candidate pool is an input

`engine::equipment_generator::EquipmentSolver::new(query, pool, definitions, stats)` receives the pool as `&[EquipmentSelection]` (set, piece, stage). The solver never reads a catalogue or repository and does not know how the pool was made. Every entry is checked with `check_equipment_selection` (the check the builders and Saved Loadouts share); an invalid entry is an `INVALID_POOL` error naming its index, never silently skipped or coerced. Duplicates are ignored. Any subset is legal: a slot without candidates simply has no complete loadout (`stats.empty_slots` says which).

`engine::equipment_pool::catalogue_pool` is one producer (every set × registered stage × piece that the shared check accepts) and lives apart from the solver. M8's UI and application use it, so the search covers the whole catalogue. A future "Owned Equipment" inventory, a selected/custom pool or any other scope would be another producer; the solver, its cursor and its results would not change. No inventory, table, UI or `ownedSetIds` exists in M8.

Criteria are resolved against the **definitions**, not the pool (`generator_contribution_kinds`), so a criterion means the same whatever candidates are searched (a stat with two contribution types must name one even on a pool where only one occurs).

## Criteria and totals

The vocabulary is `semantic_filter`'s: `Criterion { stat_id, kind?, comparator, value }`, `Comparator::holds`, `MatchMode` ALL/ANY, `ContributionKind`, `resolve_kind`. Each criterion is checked against the aggregate of the WHOLE loadout for its stat and contribution type: piece stats at their stage plus every bonus the pieces activate, added with the Static Summary rule (`aggregable` entries of one stat, operation, stacking rule and cap policy). Flat and percentage never meet, multipliers and unknown stacking are not queryable, and a criterion with no contribution at all in a loadout never matches (the M5D rule). Kinds now include piece stats (kind `ADD_FLAT|ADDITIVE`), which M5D excluded. No constraint per set, subset or slot exists.

## Context

Standalone/unbound, exactly the Equipment Builder's semantics (`Wearer::unbound`): effects that need a Ninja, Role, Nature or formation stay unresolved and are not counted; triggers, chance, turns and stacks are never searched. No Ninja selector, no `check_weapon`: every weapon class is a candidate.

## No fourth implementation of "what a set gives"

The fast path pre-computes, once per candidate and per bonus, the ledger entries the canonical code produces (`piece_stats`, `grant_effects`) reduced to one number per criterion, and per loadout it only adds them. Which bonuses a set grants is `select_set_bonuses(definition, stages)`, extracted from `evaluate_equipment_build_for`, which now calls it too (`choose_bonus`, `effective_stage`, progression order and the 2/4/6 check stay where they were). The N-th-highest-stage rule is therefore not re-derived; the per-set result is only memoized by the multiset of stages.

`evaluate_equipment_build_for` stays the oracle: every loadout that is returned (and the extra one that proves `has_more`) is re-evaluated with it and its criteria are re-checked over its ledger; the outcome and totals shown come from that evaluation. A disagreement is counted (`oracle_rejections`) and the loadout is not returned; tests assert it is zero. Parity tests compare the fast totals with the canonical Static Summary on the whole space of a synthetic dataset (15,625 loadouts) and on a sample of the real catalogue.

## Order, cursor and paging

Candidates of each slot (weapon, armor, headband, cloak, boots, belt) are sorted by `(set id, piece id, stage rank)` and the search is a depth-first walk over them. That is the canonical result order (a fixed arbitrary order, not a ranking), independent of the pool's input order. The loadout's canonical key is its six selections.

The cursor is a complete `ManualEquipmentLoadout`, INCLUSIVE: "the first loadout at or after this one". It is stateless (no jobs, nothing stored server-side); a cursor that is not a candidate of the pool is `INVALID_CURSOR`. A page asks for `limit + 1` results: the extra one is not returned and becomes `next_cursor`, so a full page states exactly whether more exist (`has_more`) without counting the rest. Each call also has a deterministic **step budget** (candidate placements, `STEP_BUDGET = 500,000`, never wall-clock time). If it runs out before the page is full the page carries `budget_exhausted: true` and a cursor that resumes exactly there; results may be fewer than asked for, even none. There is no silent top-N: every stop is either "the pool is exhausted" (`next_cursor` absent) or a visible, resumable cursor. Pages are at most 50 results (default 20).

## Pruning

Only safe bounds. With `filled` slots placed, each criterion's total is bounded above by the placed piece sum plus the best candidate of every remaining slot plus, for every set, every bonus threshold the pieces left could still reach at its best recorded stage (0 if inactive), and below by the mirror image. A branch is cut only when no completion can satisfy the comparator (a tolerance is added to the bound so floating-point noise can never cut a solution), for ALL when some criterion is impossible and for ANY when all are. A criterion that cannot be bounded is never used to prune. Tests include negative bonuses, a solution whose shape (3 + 3) no rule of thumb would keep, and exhaustive equality with the canonical evaluation.

## UI and integration

A separate view, **Equipment Generator**, not a mode of the Equipment Builder. It reuses `CriteriaEditor` and the draft helpers of the semantic filters, `CollapsibleSection`, `useBuilderOptions`, `Media`, `NameDialog` and `ConfirmDialog`. The session keeps criteria and results while navigating. The frontend follows the cursor (it never sums, orders or compares): if a call only ran out of budget it continues by itself until it has a page, Stop keeps what was found, and "Load more" continues from the returned cursor.

Each result offers **Open in Equipment Builder** (a copy of the six selections into the builder's draft, confirmed first when the builder holds a different loadout; no live link) and **Save as Loadout** (`create_saved_equipment_loadout`, the existing rules and storage). The generator persists nothing of its own.

## Not in M8

Accessory generator, Ninja Build generator, inventory/Owned Equipment, custom pool UI, per-set or per-slot restrictions, dynamic effects, any score or "best", persisted results, jobs. The engine pieces that are generic in spirit (criteria, pool as input, canonical order, cursor and budget paging, canonical confirmation) are kept concrete to Equipment until M9 needs them.

## Consequences

The bound sums every set independently, so it loosens as sets are added; today's whole space is scanned in about 0.03 s in release even when nothing prunes (see the M8 report). A catalogue that grows by an order of magnitude will want stronger bounds or a composition-by-set search; the cursor and budget contract already tolerate that. A cursor is only meaningful against the same pool and definitions (it is refused, not guessed, otherwise).

## Revision after the first manual test: combination families and variants

The first version returned every concrete `ManualEquipmentLoadout` as a main result. For a query such as `Attack % >= 40` and `Damage Rate % >= 30` that meant thousands of cards that were the same combination (`Iron Will ×2 + Izanami ×2 + Yin-Yang ×2`, the same bonuses and totals) placed in different slots or with a piece stage that changes nothing the query reads. The result model now has two levels: **Combination family → concrete variants**.

**Identity of a family** (`FamilyKey`): the sets and pieces per set, the bonuses that are really active with their effective stage (`select_set_bonuses`), and what each criterion adds up to (fixed point, six decimals; `None` when nothing contributes). Which slot holds which set and any piece stage that changes neither a bonus nor a criterion total are NOT part of it. It is computed from the same pre-computed primitives as the totals, so there is no new rule and it is checked against the canonical evaluator (active bonuses from `active_bonuses`, totals from the Static Summary) in tests. The criteria stay in the identity on purpose: if the query asks for `Physical Attack`, a stage or slot that changes that total makes a different family, and the solver still evaluates the piece stats exactly as before (`page` over concrete loadouts is unchanged and remains the exhaustive check).

**Nothing is deduplicated destructively.** Every concrete loadout is a variant of exactly one family and `variants_page` lists all of them (canonical order, its own inclusive cursor, `limit + 1`, step budget). Tests check that the union of the variants of all families equals the flat exhaustive answer, and that no loadout is in two families.

**Representative.** A family is shown by one variant. The scan that counts the variants (`VariantsSummary.count`, exact unless it reaches its placement cap, then "at least") also keeps each variant's full static contributions (every stat and contribution type of the definitions). If one variant is at least as good as every other in every one of them, it is the representative (`representative_is_dominant`). Otherwise there are trade-offs (`has_tradeoffs`): no variant is called better, nothing is ranked and the representative is simply the first in canonical order. Because the bonuses and the criterion totals are equal inside a family, what differs between variants is piece stats, which are positive, so "higher is better" is safe there.

**Order and cursor of families.** Families come in the canonical order of their FIRST variant. A loadout that satisfies the query starts a family only if it is the first variant of its key; that first variant is found by a depth-first search restricted to the key's composition (pruned by pieces per set, memoized per call). Therefore the cursor is still a complete loadout (inclusive): the first variant of the next family, or where a paused search resumes, and continuing never repeats or skips a family. The budget is still deterministic and visible.

**Composition filter.** `GeneratorQuery.compositions` is a list of structural signatures (pieces per set, largest first; unsorted input is normalized, duplicates ignored, anything that does not divide the six slots is `INVALID_CRITERIA`). It is part of the search: a safe bound cuts a branch when the sets already placed cannot fit any wanted signature, and the exact signature is checked at the leaf, so pages and cursors only ever hold families of those compositions (a test compares the steps of a filtered and an unfiltered walk). The signatures offered to the user are derived (`possible_compositions(number of sets)`), never a fixed list.

**API.** `generate_equipment_loadouts` answers `families` (each with `key`, `variants` summary and the representative as a complete loadout DTO); the new read-only `list_equipment_family_variants` takes the query, a `FamilyKey` and a cursor. A key that does not belong to the query or the pool is `INVALID_FAMILY`.

**UI.** One card per family; "N variants" / "At least N variants"; a note that states a dominant representative or the trade-offs; Show variants loads the concrete variants a page at a time and "Show this variant" makes the card display that loadout. Open in Equipment Builder and Save as Loadout always act on the variant that is shown, never on the search.

Cost: the variants of a family are scanned (up to 200,000 placements) when the family is reported. For the example above (41 families, 49,359 variants) the whole answer takes about 0.35 s in release.

## Second revision: structural combinations, stage profiles, concrete variants

The family model still listed the effective stage of each active bonus as a main result: one real query (`Attack % >= 40 and Damage Rate % >= 30`) gave 41 "families", many of them the same three sets with another BASE/R1/R2 bonus. Results are now three levels and **the family of the first revision is the Stage Profile**, one level below a new Structural Combination.

**Decision.**

1. *Structural Combination*: the sets that take part and the pieces each gives (`CombinationSet { set_id, pieces }`, sorted by set id). No stage, bonus or total belongs to it. It is the main result and the paging unit.
2. *Stage Profile* (`StageProfileKey { sets, bonuses, totals }`, formerly `FamilyKey`): structure + the bonuses that are really active, each with the stage `select_set_bonuses` gives it (the shared N-th-highest-stage rule, never re-derived) + what each criterion adds up to (Static Summary grouping, fixed point, six decimals). It lives inside one combination.
3. *Concrete Variant*: the exact six selections, listed by `variants_page` for one profile.

**Why this identity and not the whole Static Summary.** The Static Summary of a loadout also contains every piece stat, which depends on which slot holds which set. Measured on the real catalogue, identifying a profile by all of it gives 9,412 profiles for the example query (2,052 instead of 6 for `2 + 2 + 2`), reintroducing the slot-assignment noise that the first revision removed. The identity therefore contains the direct piece stats that the query reads (they are part of `totals`, so `Physical Attack` splits `Kunai R2 + Armor R2` from `Headband R2 + Cloak R2` and a threshold on it filters profiles) and does not contain the ones it does not read; those differences are reported, not hidden: a profile states whether no variant is at least as good as every other in every static contribution (`has_tradeoffs`), and every variant stays listable with its real pieces. Two assignments with the same effective bonuses and the same totals are therefore variants of one profile, and two whose bonuses or read totals differ are never merged.

**Filters** decide which loadouts count before anything is grouped; a profile appears only with the variants that satisfy the query. **No dominance pruning**: BASE stays next to R1/R2 (a future "hide dominated stage profiles" option is out of scope). **No ranking** of any kind.

**Algorithm.** The walk over loadouts is unchanged. A loadout that satisfies the query starts a combination only when it is the first satisfying loadout of its structure (`find_first`, memoized per call), so the cursor (a complete loadout, inclusive) continues without repeating or skipping a combination. The profiles, their variant counts and their dominant variant come from ONE scan of the combination's loadouts (`scan_combination`, at most `COMBINATION_SCAN_STEP_CAP = 1,000,000` placements, else counts are "at least" and `complete` is false): each loadout increments the counter of its profile and updates the profile's running maximum of every static contribution (fixed point); a dominant variant is tracked online (valid only while it equals the running maximum). Keys are fixed-size arrays hashed without heap allocation. Nothing per variant is kept; one canonical evaluation is made per profile (its representative) and `evaluate_equipment_build_for` remains the oracle.

**API.** `combinations_page` (replaces `families_page`), `GeneratedCombination { sets, profiles, complete, variant_count }`, `GeneratedProfile { key, representative, variants }`, `profile_of`, `with_scan_cap`, `GeneratorError::InvalidProfile` (`INVALID_PROFILE`). `application`: `CombinationDto`, `StageProfileDto`, `PageCountsDto`, `VariantsRequest.profile`. Tauri: `list_equipment_profile_variants`. The counts (`combinations`, `profiles`, `variants`, `complete`) are Rust's; the UI only adds the counts of successive pages.

**Consequences.** One real query went from 41 main results to 8 structural combinations (41 stage profiles, 49,359 concrete variants), in a third of the time (about 0.11 s in release). A query that reads piece stats can still produce many profiles in one combination; they are returned with the page and shown ten at a time.

## Third revision: ordered, paginated Concrete Variants; previews reuse the builder's

**Order.** Concrete Variants of a Stage Profile are listed by `VariantOrder` then the canonical key: (1) the query's criteria in the order defined (larger first for `>=`/`>`, smaller first for `<=`/`<`, none for `=`, nothing contributed last; no weights, no normalization, no stat the query did not ask for), (2) only after all criteria tie, stage advancement: the domain's `equipment_stage_rank` of the six pieces' stages sorted from most advanced down and compared lexicographically (more pieces at higher stages first; no sum), (3) the six selections in slot order by set id, piece id and stage rank. Criteria tie inside a profile by construction (its key holds every criterion total), so there the order is (2) then (3); (1) stays implemented and tested for any comparison of two loadouts. Profiles and combinations are not reordered by any quality. No wording calls a variant best, strongest, optimal or recommended.

**Windows.** `variants_window(profile, offset, limit)` replaces the cursor listing. A counting walk groups the profile's loadouts by distinct `VariantOrder` (few groups), which gives the total and the groups that cover the window; a second walk in canonical order collects only those loadouts and stops when done; only the window is evaluated canonically. The application answers `page`, `page_size`, `page_count`, `total`, `complete`, `from`, `to` and the variants of that page (six by default, at most 50); a page past the end is empty, page 0 is `INVALID_PAGE`. If the scan reaches its cap the totals are "at least".

**Previews.** A variant's DTO carries the Equipment Builder's `PiecePreviewDto`s, made by the builder's own `piece_previews` from the same engine result (`PiecePreview`, `select_set_bonuses` and the rest are untouched); the frontend uses the builder's `DetailsPopover` and `LoadoutPreview` unchanged. A test asserts they are JSON-identical to `evaluate_build` for the same loadout, so the two views cannot diverge.

**State.** What is open and each profile's page are part of the generator's session draft; a new search clears them.

## Fourth revision: one listing order per level

Each level is listed by what belongs to it, none of it a score: **Structural Combination** by the best reachable query vector, then the canonical structural key; **Stage Profile** by its query vector, then effective-stage progression, then a canonical profile key; **Concrete Variant** by its query vector, then piece-stage progression, then a canonical variant key. The query vector has one entry per criterion in the order defined (larger first for `>=`/`>`, smaller first for `<=`/`<`, no preference for `=`, nothing contributed last) and compares lexicographically. A combination's best reachable vector is the best any of its loadouts reaches; equal vectors are a real tie, settled only by the canonical key (set ids, pieces), so stages, reincarnation, piece counts and numbers of profiles or variants never order combinations. Progression is compared level by level, most advanced first (`progression_level`: the domain's stage rank plus one; `UNSPECIFIED` is level 0, never BASE), never summed. Query criteria always outrank progression. A variant never leaves its profile to gain progression.

Consequences: combinations are ordered by one ranking walk over the loadouts that satisfy the query (one entry per structure, never a variant) before they are scanned, so the combinations page no longer has a step budget; it has a ranking cap and an `order_complete` flag. The cursor remains a complete loadout, now the canonical first loadout of the next combination in the listing order. This supersedes the canonical order of first variants that the second revision gave combinations and profiles. Rejected: a sum or weighted score of criteria, using progression to break combination ties, a "best profile" concept, and keeping the lazy canonical order (it cannot be globally ordered).

## Known limitation accepted at closure (see M8.1)

The search is placement-first: it enumerates concrete loadouts by DFS to discover, count and group results; Structural Combination and Stage Profile are keys derived at the leaves, while DTOs and canonical evaluations are materialized lazily. `rank_structures`, `scan_combination` and `variants_window` walk placements again (once per page of combinations or variants). The catalogue today makes that cheap (about 0.15 s in release for the whole example query). The ranking walk is capped at 20,000,000 placements; reaching it sets `order_complete = false`, meaning valid Structural Combinations may be missing, and the UI says so. Raising the cap is not the architectural answer. **M8.1 — Equipment Generator Scalability** will study and implement a combination -> profile -> variant-on-demand flow (variant counting by DP, a profile-first path for bonus-only criteria, DP for direct piece stats, lazy enumeration, lazy dominance, no repeated ranking per page) keeping M8's observable behavior and tests as the oracle; the research is summarized in the M8 report. Not decided here: any of those techniques.
