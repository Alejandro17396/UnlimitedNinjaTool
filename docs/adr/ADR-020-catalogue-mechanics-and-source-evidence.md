# ADR-020 — Catalogue mechanics and source evidence

Status: accepted for Milestone 5A, 2026-09-28.

## Decision

Keep four independent representations on set/pair bonuses: literal `source_text`, optional normalized `display_text`, executable/descriptive `effects`, and typed `editorial_notes` (`field`, `source`, `validation`, `note`). Display falls back to source; Original source reveals evidence and corrections in Overview and popovers. Technical preserves all fields. Izanami BASE source Attack +22% remains literal while display/action use +21%; R1 source +21% remains literal while display/action use +22%. R2 uses the replacement screenshot and +22% throughout.

Content reader still accepts 0.3/0.4: these additive fields do not change existing set layouts. Pack becomes 0.4.0; application version remains separate.

## Mechanics contracts

`DamageAction` validates basis PRIMARY_ATTACK/PHYSICAL_ATTACK/STRATEGY_ATTACK, nonnegative percentage coefficient (240 means 240%) and category NORMAL/PIERCE. NORMAL with STRATEGY_ATTACK already identifies normal direct Strategy damage: no redundant Strategy damage category. Radiance ranks LOWEST CURRENT_HP (absolute current HP), quantity 1. No tie rule is supplied.

APPLY_STATUS has a typed StatusApplication (identity, duration, optional magnitude and removal override). StatusDefinition records identity, aliases, optional default magnitude, removal policy and reusable composition of StatusMechanic operations. Explicit magnitude, including zero, overrides the default. `modifiers` expands parameters for inspection only; it does not execute a scenario. Identity is independent from composition. There are no status-name branches in the evaluator.

The status registry lives in the existing stat catalogue document, so catalogue snapshots, SQLite transactions, backup and reopen carry it together with stats. Unknown legacy Forbid Fury semantics/removal stay absent. Grouped official identities use confirmed aliases; bare Shield is not a global alias because it is ambiguous. Wind Escape is an alias of Wind Release. Incinerate/Burn share identity. Official source classification of a CC is preserved without inventing its detailed action restrictions. DoT special interactions are recorded only where supplied; catalogue support does not claim a combat implementation.

After-skill applications use ON_SKILL + AFTER_SKILL. The confirmed Guren reactions use ON_ATTACKED + AFTER_ATTACK_ACTION, activation_scope PER_ATTACK_ACTION, requires_source_alive true: after the entire attacking action, once for multihit, never after lethal damage to the wearer. Collective chance uses PER_ACTIVATION for these confirmed fixtures. No default rule is imposed on other chance effects. Temporary unnamed Guren modifiers explicitly carry CLEANSABLE removal policy.

## Compatibility and persistence

`stat:control_resistance` is canonical. Exact legacy `stat:cc_resistance` references normalize at content loading and at the engine contribution/query boundary; old stat catalogues collapse the two identifiers into one. Source prose is not transformed. Separate legitimate bonus contributions still add together. Human aliases are not a heuristic parser for ambiguous future text.

SQLite migration remains 001: stats/status registry and content are JSON documents in the existing snapshot tables. Reference 0.3.0 is frozen alongside 0.1/0.2. Desktop startup upgrades only matching archived reference snapshots, backs up first, and preserves custom/newer catalogues. Compatibility readers are used on both sides of the archive comparison. This is not a general merge or arbitrary custom-data migration.

## Deliberate limits

No ScenarioEvaluator, combat simulator, builders or optimizer. New damage/status/event actions are marked PARTIAL; all scenario triggers remain inactive in static evaluation. Unknown rank ties, other timing rules and future chance semantics remain open. New set media is not fabricated: placeholders remain until individually registered assets exist.
