# ADR-030 — Static filters for the Ninja selector: target-aware criteria (M7)

Status: **accepted and closed 2026-09-30** together with M7, after the user's manual testing of the target and Nature filters.

## Decision

The Ninja selector gets Advanced Filters over **static** information, decided by Rust, over two kinds of criterion:

1. **Own stats**: `attribute + measure (registered value or growth) + comparator + value` over `NinjaDefinition.base_attributes`.
2. **Static effects**: `target + stat + [contribution type] + comparator + value` over the effects the talent always applies.

They combine with `MatchMode` (ALL/ANY) and an optional awakening, and are ANDed by the drawer with the existing simple filters. Nothing is persisted and no pack, table or migration changes.

## Why the Equipment/Accessory filter model is not forced onto Ninjas

M5D's criterion is `stat + comparator + value` over the bonuses of a set that always reach the wearer. A Ninja's static effect has a recipient: itself, its allies (all or by Nature) or its enemies, and `Defense +30%` for allies and `Defense -30%` for enemies are different facts. A criterion therefore carries a **target**. What is reused is the machinery that does not depend on it: `Comparator`, `MatchMode`, `ContributionKind` and its contribution types, `resolve_kind`, the Static Summary rule (`summarize_entries`), the draft/applied and drawer components and `useEvaluation`.

## `TargetScope` is derived, never a flag

`TargetScope { side: SELF|ALLY|ENEMY, nature: Option<Nature> }` is computed from the effect's structured `TargetSelector` by `static_target_scopes`, not from any field added for this screen. It accepts only what the pack's static Ninja effects use: `SELF/ALL`; `ALLY/ALL` with `include_self`, with no restriction or a `natures` list; `ENEMY/ALL`. Everything else (Role, Combat Type, character or group ids, the Main Character, a ranked or limited selection, "allies except self", enemies or self restricted by Nature) is **inexpressible**: the effect never matches a broader target and is counted as `unexpressed_effects`. An effect listing several Natures reaches one scope per Nature.

The UI offers only the targets present in the catalogue's static effects, each with the stats it receives, so the drawer grows with the data and does not assume the pack's four Ninjas.

## Static means what the engine already says

A static Ninja effect is one with `trigger == "ALWAYS"` for which `engine::static_blocker` returns nothing. `static_blocker` is the chain of checks `apply_effect` used inline, extracted without changing behavior; both now call it, so the filter and the evaluator cannot drift apart. The filter adds two restrictions of its own: a `MODIFY_STAT` action with additive stacking (`aggregable`, as M5D) and a target that is expressible. Effects are taken from the resolved talent (`resolve_ninja`), never from the raw definition, so awakening ADD/REPLACE/REMOVE is applied by the same code as the Ninja Builder. The Normal Attack and Skills are not static.

## Summing

Contributions are grouped per target first and then with the Static Summary rule. They are never added across targets, and a Nature-restricted target is never folded into All allies. Values keep their sign; debuffs are negative. No "reduction" magnitude is introduced because the catalogue already has different stats with that name (ADR-005).

## Awakening

`stage: None` evaluates every awakening of every Ninja on its own and a Ninja matches if one awakening satisfies the whole query (for ALL, at the same awakening); `Some(stage)` evaluates only that one. Own stats do not depend on it. Results list only the awakenings that satisfy the query.

## Boundaries

- Read-only commands `get_ninja_filter_options` and `filter_ninjas`; React builds a typed query and renders the answer, and never computes a match, a sum or a target.
- The options are read on first use of the section; the list waits for the answer of an applied query and drops a late answer to an older one.
- Not implemented and deliberately left open: triggers, turns, attacks, chance, stacks, durations, combat states, scenarios, optimization, immunity presence, a per-Nature total including All allies, a rating criterion, persistence of filters.

## Consequences

The next systems (triggered effects, scenarios) can extend `static_blocker` and `TargetScope` instead of adding screen-specific flags, and the same query shape can grow new criteria kinds. The cost is a second query type beside M5D's; sharing the row editors was rejected because a target changes the row.
