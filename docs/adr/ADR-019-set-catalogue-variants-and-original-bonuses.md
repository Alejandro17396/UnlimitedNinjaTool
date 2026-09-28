# ADR-019 — Set catalogue variants and original bonus text

Status: accepted for the user-requested catalogue refinement, 2026-09-28.

## Data contract

Content schema 0.4 accepts previous 0.3 documents. `SetBonus` and `PairBonus` have optional, nonblank `source_text`, stored independently from `effects`. The text is literal English from the supplied screenshots, with line wrapping normalized; it is never reconstructed from effects. Ninja original_text/source_text conventions remain unchanged.

The existing top-level `pieces` and bonuses remain the source snapshot identified by `progression_stage_of_source`. Additional `variants` contain an explicit `stage`, `piece_stats` references to stable piece IDs, and their own complete bonus collections. Equipment variants have `set_bonuses`; accessory variants have `pair_bonuses` and optional `full_set_bonus`. Each bonus has its own stage, text and effects. Slots, piece names and media identity stay on the piece definition and are not duplicated per stage.

A variant must record each defined piece exactly once. Duplicate stages/IDs/stats, unknown pieces and inconsistent bonus stages are rejected. Missing stage data is never inherited or extrapolated. The engine reads exact recorded stage stats; with an explicit progression order it uses the existing highest-qualified bonus algorithm. Without an order, homogeneous snapshots match only their exact stage. Random selection and ON_SKILL effects remain unresolved/scenario-only as before.

Yin-Yang's previous numeric snapshot is now explicitly R2. BASE is an additional snapshot; the player selector lists BASE first. R1 is representable but absent from shipped data. Senju remains UNSPECIFIED because its screenshot does not confirm a progression stage.

## Presentation

Rust supplies complete per-stage player DTOs: pieces, source_text, bonus-to-piece references and structured rows. React selects a DTO; it never computes stage stats or bonuses. Overview displays original bonus prose and a missing-text fallback. Structured Effects retains its configurable table. Technical retains the original source snapshot and exposes all additional variants.

Targets reflect side before selection: SELF/ALL renders Self, allies excluding self render All allies except self, and RANDOM/3/ENEMY renders 3 random enemies. Filters remain visible. These are presentation changes, not changes to target resolution.

Presentation follow-up: Equipment piece popovers show piece name/stage/stats and complete original 2/4/6-piece bonus text; a single Set Details control beside the selector displays bonus source_text. Accessories keep pair/full-set context. A shared React controller permits at most one visible popover, prioritizes pinned over hover and replaces pinned ownership on another click. Escape/outside-click dismiss, and variant/view changes or trigger unmounts clear stale ownership. No schema/domain change was needed for this interaction refinement. Pair membership comes from explicit required slots mapped to piece IDs in Rust. The portal stays within the viewport and has a scrollable maximum height. No gameplay information is stored on individual piece copies.

## Existing installations

Pack version becomes 0.3.0; SQLite migration remains 001, app version remains 0.1.0. Startup may upgrade only an exact archived reference 0.1.0 or 0.2.0 pack after creating a SQLite backup. The 0.2.0 baseline includes frozen documents, stats and assets from the preceding checkout. Modified, custom and newer packs remain untouched; backup failure prevents replacement. This extends ADR-018's bounded mechanism, not a general updater. The existing catalogue-before-m4-1-*.sqlite backup naming remains compatible.

The prior Explorer-context acceptance gap is still explicitly pending. Automated isolated desktop runs do not close it.
