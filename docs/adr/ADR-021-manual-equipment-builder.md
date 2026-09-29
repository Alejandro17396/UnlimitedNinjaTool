# ADR-021 — Temporary manual Equipment Builder

Status: accepted and closed with M5B, 2026-09-29 (implemented 2026-09-28; UX revised 2026-09-29).

## Decision

Add `domain::ManualEquipmentLoadout`, separate from the existing borrowed per-set `engine::EquipmentLoadout`. The domain selection has six optional named slots: weapon, armor, headband, cloak, boots, belt. Each contains set_id, stable piece_id and stage. The catalogue piece supplies the slot/weapon_kind; Rust verifies the relation. One weapon field prevents a seventh piece. Empty slots support incremental editing. No ninja, profile or persisted build is created.

`get_equipment_builder_options` reads the validated catalogue snapshot and returns only recorded piece/stage combinations, stats and explicit asset references. `evaluate_equipment_build` accepts selections and returns the application build DTO. Tauri uses its existing blocking repository boundary; both operations only read SQLite. The content schema, SQL migration and reference pack remain unchanged.

React keeps selections during the app session, including navigation away/back, and renders Rust options/results. It builds the same loadout through a catalogue-first flow (searchable Equipment Library, Add/Replace, per-slot stage selector, Remove): the library groups Rust options into one entry per piece, and a slot holds a single selection so placing into an occupied slot replaces it. It can select a recorded option and clear slots. It never counts set thresholds, resolves bonus stages, aggregates contributions or classifies effects. Stale asynchronous responses are discarded; evaluation errors clear the old result and expose Retry. Closing the app loses the draft.

## Engine resolution

Reuse `choose_bonus`, `effective_stage`, `piece_stats`, `apply_effect` and final unresolved-stat metadata from the static engine. Group equipped pieces by set. Known equipment stages use BASE < R1 < R2 < ...; only snapshots actually present in that set enter the order. Unknown stage families and duplicate ranks are rejected rather than assigned a guessed rank.

For each recorded threshold independently, select the highest available bonus stage S with at least N pieces at S or above. All qualified thresholds accumulate, but only one stage per threshold is selected. Equivalently, the Nth-highest equipped rank bounds the available bonus variant. No set-specific branch, missing-stage interpolation or sum across stage variants.

The unbound builder uses an internal contribution recipient (`equipment:wearer`), not a Ninja definition. It does not run weapon/combat compatibility. Static effects that require role, nature, character or formation context are retained as unresolved before applying any placeholder actor fields. Only unconstrained SELF can contribute in this context. The existing ninja-aware evaluator keeps its compatibility checks.

## Results and provenance

The result contains current selections, resolved piece DTOs, active bonus definitions with normalized/original/editorial text and declared support, a safe static summary, a full provenance ledger and granted conditional/unresolved effects. Every ledger contribution carries set, stage and piece or threshold, plus the existing effect ID, operation, stacking and cap metadata. Summary rows refer back to ledger indices.

Only additive contributions with identical canonical stat, operation, stacking rule and cap policy are summed. Flat and percentage-point operations remain separate; MULTIPLY_CURRENT entries retain individual order. No cap is applied and no HUD value is calculated. `raw.evaluation` retains the legacy evaluator diagnostics/totals; consumers use `raw.summary` for the builder's stricter cap/stacking-aware grouping.

A bonus being active does not execute every contained effect. ON_SKILL and other events, unsupported actions, conditions, chance and context-dependent selectors remain granted but unevaluated with the original typed Effect and reason. UI shows their trigger, timing, target, chance, duration/status parameters and declared support. A partially applied mixed action effect can retain its unresolved record while supported static actions have individual ledger entries. Scenario execution remains deferred.

## Boundaries

No build persistence, preset, import/export, recommendations, optimizer, accessory/ninja/formation builder, weapon/ninja compatibility or final-stat formulas. Before Ninja Builder, supply real actor context and agree how to compose build contributions, cap policies and final formulas. Ranking ties and scenario scheduling remain independent open questions; M5B does not invent them.
