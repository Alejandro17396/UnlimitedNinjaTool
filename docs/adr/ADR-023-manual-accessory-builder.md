# ADR-023 — Temporary manual Accessory Builder

Status: accepted and closed with M5C, 2026-09-29 (implemented the same day; product rules confirmed by the user beforehand).

## Decision

Add `domain::ManualAccessoryLoadout`, the Accessory counterpart of ADR-021's `ManualEquipmentLoadout`: eight optional named slots (headband, necklace, pendant, amulet, bangle, bracelet, gloves, ring), each an `AccessorySelection { set_id, piece_id, stage }` with `deny_unknown_fields`. Slots are unique by construction. Empty slots are legal while editing; no Ninja, profile, Equipment or persisted build is implied. `ACCESSORY_PAIRS` names the four canonical pairs (ADR-007) with their family: Force = Headband + Necklace, Chakra = Pendant + Amulet, Agility = Bangle + Bracelet, Power = Gloves + Ring.

`get_accessory_builder_options` and `evaluate_accessory_build` are read-only Tauri commands over the existing catalogue snapshot; nothing is written to SQLite and there is no content-schema, pack or migration change (pack stays 0.5.0).

## Stage rule (confirmed)

Accessories follow the same progression rule as Equipment: for any bonus that needs several pieces, the effective stage is the highest recorded bonus stage for which every required piece is at that stage or higher. In a `BASE < R1 < R2 < ...` progression the bonus is bounded by the lowest-stage required piece. Examples: Headband R1 + Necklace BASE gives Force pair BASE; 7 Izanami R1 + 1 BASE gives the BASE 8-piece (its text currently equals R1's, but it resolves through the same rule and its own snapshot). The engine reuses `stage_qualifies`/`choose_bonus` and the pair selection that `evaluate_static` already used, now extracted as `choose_pair_bonus` (the static evaluator's behaviour is unchanged). Nothing is hard-coded to BASE/R1: a synthetic R2 stage is tested.

## `UNSPECIFIED`

`UNSPECIFIED` is a distinct stage. `accessory_progression(set)` ranks a set only when every recorded stage is in the BASE/Rn family (reusing `equipment_stage_rank` and the shared `progression_order`). A set with one non-ranked stage (Senju) is *unordered*: it matches by exact stage only, an empty order is passed to threshold resolution, it is never mapped to BASE and no ordinal relation to other stages is invented. A set that mixes an unranked stage with others has no known order and is rejected. Stage validation happens before evaluation: BASE is not accepted for Senju, and UNSPECIFIED is not accepted for a BASE-only set.

## Same-set requirement

A pair needs both required slots equipped and both pieces from the same Accessory Set. The 8-piece bonus needs all eight slots from one set. This is decided in Rust (`evaluate_accessory_build`); React never counts pieces or decides activation.

## Results and statuses

The engine result carries `pairs` (always four, in canonical order) and `full_set`, each with a state tag: `ACTIVE`, `MISSING_PIECES { missing }`, `DIFFERENT_SETS { sets }` or `NO_BONUS_RECORDED`, and, when active, the set, the effective stage and the chosen bonus. There is no "mixed stage undefined" state. The application DTO adds a stable family code, a readable reason, the stage label (Senju: `Stage not recorded`), the bonus text (`source_text`, `display_text`, editorial notes, piece ids) and the support level.

Static contributions, the summary, the ledger and granted conditional effects reuse the M5B machinery: `unbound_wearer`, `grant_effects` (extracted from `equipment_build.rs` without changing its semantics), `summarize`, `BuildSource` (optional `pair` family, absent for Equipment so its JSON is unchanged) and the shared application mapping `map_build`. Only unconstrained SELF `ALWAYS` effects contribute; other `ALWAYS` effects are retained as `NINJA_OR_FORMATION_CONTEXT_REQUIRED`, and event effects (`ON_SKILL`, `ON_ATTACKED`) are granted but never executed. `ChanceScope` is preserved (Guren `PER_ACTIVATION`, Izanami Bond/Strong `PER_TARGET`, no scope invented). No dice, no ScenarioEvaluator. A pair bonus on a non-canonical slot pair is an error rather than being silently unreachable.

## Frontend

`AccessoryBuilder` reuses `CatalogueLibrary`/`StagePicker`, `LoadoutSlotCard`, `CollapsibleSection`, `useEvaluation`, `Media`, `BonusText` and the effect columns. `BuildResults.tsx` extracts the result tabs (Active Bonuses, Static Summary with ledger breakdown, Conditional Effects, Detailed Ledger, Technical) that Equipment previously embedded; the Active Bonuses content is supplied per builder. `LoadoutSlotCard` and `StagePicker` gain an optional `formatStage` display hook. Stage texts come from Rust. The library lists one entry per piece (set + slot) with a stage chooser limited to recorded stages; filters by set and slot; Add/Replace/Remove/Clear All. Current Loadout shows four visible pair blocks (Force, Chakra / Agility, Power), each with its two slot cards and Rust's pair status, plus the 8-piece status; blocks flow 2 x 2 on desktop and collapse to fewer columns on narrow widths (container queries). Library and Loadout are independently collapsible with summaries (`24 results`, `n / 8 equipped`) and keep all state. Strings live in `i18n/en.ts`. The Accessory Builder has its own sidebar entry and session draft.

## Boundaries

No Equipment + Accessory combination, Ninja/Formation context, saved builds, optimizer, advanced semantic filters, new images or catalogue content. The dead/removed/inactive ally eligibility of `PER_TARGET` effects remains a ScenarioEvaluator question. Combining layers (cap and stacking across sources, final-stat formulas) remains deferred as in ADR-021.
