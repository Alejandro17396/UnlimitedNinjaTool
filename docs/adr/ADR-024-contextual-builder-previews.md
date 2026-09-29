# ADR-024 — Contextual Builder Previews (M5C.1)

Status: accepted and closed with M5C.1, 2026-09-29 (transversal refinement of the Equipment and Accessory builders; user visual acceptance recorded).

## Decision

Add a fast-feedback layer to both builders without replacing the result tabs (Active Bonuses, Static Summary, Conditional Effects, Detailed Ledger, Technical remain the full audit). Two distinct previews open from the image or placeholder of a piece:

- **Library preview** — catalogue information only. It shows the piece, its set, type or slot (and family), the stage chosen inside the preview (default: the first recorded stage; independent of the build), the piece stats at that stage and the recorded bonuses of that set at that stage (`display_text`, with `source_text` and editorial notes through the existing "Original source" disclosure). Equipment shows 2/4/6-piece; Accessories show the pair bonus of the piece's family and the 8-piece bonus. It never marks anything active or inactive.
- **Current Loadout preview** — build-aware. It shows the piece's own contribution and the state of the bonuses it takes part in for the current build: for Equipment the set of that piece only (`Set · n/6` and the 2/4/6 thresholds), for Accessories its pair and its set's 8-piece bonus.

## Where the rules live

All states come from Rust. `engine::equipment_build` and `engine::accessory_build` return `piece_previews` (per equipped piece, slot order) next to the existing results: `PreviewState { Active, Incomplete, Blocked, Unavailable }`, progress counts, the effective stage, the really granted bonus (`active`) and a `potential` bonus. `application::preview` maps them (plus `SetPreviewDto` catalogue records added additively to the options DTOs) into `PiecePreviewDto`/`BonusProgressDto`. React only opens, pins and renders; it never counts pieces, decides activation, compatibility, mixed-stage resolution or whether `UNSPECIFIED` qualifies. The catalogue lookup by set id and stage in the Library preview is a join on identifiers, not a rule.

## State semantics

- `ACTIVE`: the engine selected the bonus for the build; `effective_stage` is the granted stage and `active` the real bonus. When the inspected piece is above that stage, a note names the pieces that bound it (`Effective stage limited by Necklace (BASE)`).
- `INCOMPLETE`: progress exists but pieces are missing (an accessory pair with the partner slot empty; an equipment threshold not yet reached; an 8-piece with only pieces of that set and fewer than eight).
- `BLOCKED`: the configuration prevents the bonus: an accessory pair whose two pieces are from different sets (`2/2`, "Incompatible sets: A and B"), or an 8-piece bonus while any piece of another set is equipped (`Requires all eight pieces from A; other sets equipped: B`). Equipment sets are independent and never produce it.
- `UNAVAILABLE`: the requirement is met but the catalogue records no bonus for that stage combination.

Counts: an accessory pair counts pieces in its two slots whatever their set (so a blocked pair reads `2/2`); the full-set count is the pieces of the inspected piece's own set out of eight; an equipment threshold shows `min(pieces of the set, threshold)` and the set header `Set · pieces/6`.

## Potential vs active

A `potential` bonus is the recorded bonus at the **inspected piece's own stage** for a requirement not yet met. It is labelled `Potential bonus · <stage>` with a dashed amber marker and the note that it is not active, not part of the build and granted at that stage only if every required piece is at that stage or higher. Active bonuses use a solid green marker and `Active bonus · <effective stage>`. Potential bonuses are never in the ledger, the summary or Active Bonuses. If nothing is recorded at that stage the preview says so instead of inventing one; `UNSPECIFIED` stays `Stage not recorded` and is never shown as BASE.

## Interaction

The existing `DetailsPopover`/`PopoverProvider` pattern is reused unchanged in behaviour: hover opens a temporary preview, leaving closes it after a short delay that removes flicker between trigger and panel, click pins, clicking another trigger replaces the pin, Escape or an outside click closes it, focus opens it from the keyboard, and the panel content is interactive. Each builder has its own provider scope, so Library and Loadout previews share one visible popover. `DetailsPopover` gained optional `panelClassName` and `panelSize`; `LoadoutSlotCard` an optional `preview` (empty slots have no trigger) and `formatStage`. While a newer selection is still being evaluated, a preview whose piece or stage no longer matches shows `Updating preview...` instead of stale data. The image or the placeholder is the trigger.

## Boundaries

No semantic filters, persistence, saved builds, Ninja Builder, Equipment + Accessories combination, optimizer, ScenarioEvaluator, assets, pack change or SQL migration. The `raw` Technical structure grows additively with `piece_previews`; existing ledger, summary and active-bonus outputs are unchanged.

## Possible future refinement (not implemented, not authorized)

In the Equipment Current Loadout the user may later want to switch between two previews: a **Set preview** (today's behaviour, centred on the inspected piece's set) and a **Build preview** (a global view of every bonus currently active across all sets of the build). It is recorded as an idea to revisit after more real use of the application. No toggle exists and the current behaviour was accepted as is; `Active Bonuses` remains the global view. If it is ever built, the same rule applies: the global state must come from Rust DTOs, not from React.
