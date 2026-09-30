# ADR-028 — Ninja Builder: one Ninja with its own Equipment and Accessories (M6)

Status: **accepted and closed 2026-09-30** together with M6. Saved Ninja Builds were deliberately left out of this first implementation and were added as a small follow-up: [ADR-029](ADR-029-saved-ninja-builds.md).

## Decision

Add a composed builder around exactly **one Ninja**. The user selects a Ninja, configures its Equipment and Accessories by hand or by applying Saved Loadouts, and Rust evaluates the combination. The Ninja Build is a **temporary session draft**: it survives navigating to another view, not a restart, and nothing persists it. This decision adds no table, migration or user-data file; the reference pack stays 0.6.0 and `data/` is untouched. (ADR-029 later added an explicit **Save Ninja** that stores a copy; the draft itself is still never written.)

The evaluation reports what is known and never invents a final stat. Attribute-to-stat formulas, the meaning of Growth, the order of flat and percentage contributions and cross-source cap/stacking rules are still unknown (see [04](../04-open-questions.md)), so the result is a provenance ledger with its Static Summary, the states of the bonuses, the effects that need more context and the reason each needs it.

## The draft: `ManualNinjaBuild`

```text
ManualNinjaBuild { profile: ProfileNinja, equipment: ManualEquipmentLoadout, accessories: ManualAccessoryLoadout }
ProfileNinja     { character_id, nature, awakening_stage }
```

- `ProfileNinja` already existed in `domain` (unused) with exactly these fields and is **reused**, not replaced. It only gained `PartialEq`/`Eq` and `deny_unknown_fields`. The field is still called `character_id`: it is the identity that an `Actor` and an effect's `character_ids` use. Nature is the build's choice (ADR-002), `NONE` is a real value, and `BASE` means no awakening.
- The two loadouts are the structures of M5B/M5C by value, never duplicated types. A Ninja is **mandatory**: `ManualNinjaBuild` cannot be built without a profile, and the UI shows `No Ninja selected` with a `Select Ninja` action until one is chosen. Equipment + Accessories without a Ninja is what the standalone builders are for.
- `WeaponKind::ALL`, `Nature::ALL` (and `ALL` on every domain enumeration) list the values in declaration order so that DTOs are exhaustive without a second list.

## State ownership

The Ninja Build has **its own** Equipment and Accessory drafts. It does not reuse the drafts of the standalone Equipment/Accessory Builders, in either direction: editing one workspace never changes the other silently. Saved Loadouts (M5E) are the explicit bridge: find a combination in a standalone builder, `Save current`, then `Apply` it in the Ninja Builder's tab. Applying is copy-on-apply exactly as in ADR-027 and replaces only the sub-draft of that tab; `Save current` inside the Ninja Builder saves only that tab's sub-loadout, never the build.

The app holds the session object (`NinjaSession`: profile, both loadouts, active tab) in `App.tsx`, next to the standalone drafts. Saved Ninja Builds (ADR-029) **copy** this draft and do not reference Saved Loadout rows (ADR-027).

## One Actor, one authoritative construction

`engine::ninja_build::ninja_actor(definition, profile)` is the only place that turns a definition and its profile into an `Actor`: identity, role, combat type (unknown stays unknown), Nature, one team, active and alive. Nothing is invented about the rest: no groups (the catalogue records no membership), no main-character flag, no allies, no enemies. Nothing in React builds actors.

## Composition, not reimplementation

`engine::ninja_build::evaluate_ninja_build` (used by `application::ninja_build::evaluate_build`) composes existing pieces:

- `resolve_ninja` for the selected awakening (Rust-authoritative; React never rebuilds ADD/REPLACE/REMOVE/PATCH).
- `evaluate_static` for the Ninja's own effects with its actor.
- `evaluate_equipment_build_for` / `evaluate_accessory_build_for`: the builders' own evaluators, now taking an optional wearer (`evaluate_equipment_build`/`evaluate_accessory_build` call them with none and behave exactly as before).
- `check_equipment_selection`/`check_accessory_selection` through `SavedKind::describe` (the check Saved Loadouts use) for stale references.
- `summarize_entries`, the Static Summary rule, now over bare ledger entries (`summarize` is a thin wrapper).

A test compares the composed totals with one `evaluate_static` run for the same actor and pieces.

### Bound wearer and single-actor semantics

Inside a Ninja Build the gear's effects are evaluated for the real Ninja (`Wearer { bound: true }`) by the same `apply_effect` as its talent, so role, combat type and Nature selectors are checked against it. The standalone builders keep the unbound recipient (only effects aimed at the wearer alone contribute; everything else needs a Ninja or a formation) and a test pins that.

With a single actor the rule is uniform for Ninja, Equipment and Accessories:

- An effect whose selector **includes this Ninja** contributes to it (for example "all allies including self"). If the effect also aims at other recipients (`side` is not `SELF`) the contribution is marked `shared_scope`: only this Ninja's part is counted.
- An effect aimed at other actors that do not exist (allies except self, enemies, or a selector this Ninja does not satisfy on a non-`SELF` side) is reported with the new reason `FORMATION_CONTEXT_REQUIRED`. `NO_TARGETS` is kept only for effects about this Ninja that its own role/type/Nature does not select. The relabelling is one function applied to the records; `apply_effect` is unchanged for `evaluate_static` users.
- Triggers, chance, random/ranked/limited selection, non-static lifetimes, Normal Attack and Skill actions and partial/unsupported support keep their existing reason codes. They are listed in `conditional_effects` with an explanation and their provenance, never dropped.

Nature therefore changes a result only through effects that select by Nature. The result says how many of the Ninja's resolved effects do (`nature_selector_effects`); when there are none the UI says that the choice changes nothing for this Ninja (Natsu has none at BASE, Nezuko has five).

## Provenance

`ContributionSource` is a tagged enum (`NINJA`, `EQUIPMENT`, `ACCESSORY`). Equipment and Accessory keep the builders' `BuildSource` (set, stage, piece, threshold, pair) unchanged. A Ninja contribution carries `NinjaProvenance { ninja_id, ability, effect_id }` with `ability` = `TALENT`, `TALENT_AWAKENING { stage, group_id }` (the awakening whose ADD/REPLACE defined the group in force), `NORMAL_ATTACK { skill_id }` or `SKILL { skill_id }`. Resolution records this: `ResolvedNinja` gained `effect_origins` (one per effect, same order) and `removed_groups`; the Ninja evaluation finds a ledger row's provenance through its effect id (a duplicate id is reported as a warning). React displays the provenance and never reconstructs it.

## Weapon compatibility

`engine::weapon_compatibility(combat_type, kind)` is the single rule (Taijutsu/Ninjutsu: Kunai or Shuriken; Genjutsu: Scroll; unknown combat type resolves nothing). `evaluate_static` now calls it instead of its inline match, with unchanged behavior. `get_ninja_options` returns one rule per weapon kind (`COMPATIBLE`/`INCOMPATIBLE`/`UNKNOWN` with a reason such as `Scroll is incompatible with this Taijutsu Ninja`).

- **Manual selection:** an incompatible weapon stays visible in the Library, is labelled `Incompatible` with its reason, and its Add/Replace is disabled. Nothing is hidden.
- **Indirect paths** (changing the Ninja while keeping Equipment, or applying a Saved Equipment Loadout made for another kind of Ninja): the draft is kept exactly, never cleared, swapped or coerced. The build becomes `Needs attention` with `INCOMPATIBLE_WEAPON` on slot `WEAPON`, the slot and the ledger rows of that piece are marked, and the user corrects it by hand. The Saved Loadout itself is never modified. An unknown combat type yields a warning, not an issue.

## Validation: Valid, Partial and Needs attention

- `Valid` / `Needs attention` is `NinjaBuildDto.status`, with structured `issues { scope, slot, code, message }` produced in Rust: `AWAKENING_UNAVAILABLE`, `INCOMPATIBLE_WEAPON` and the per-slot selection issues of Saved Loadouts (`UNKNOWN_SET`, `UNKNOWN_PIECE`, `SLOT_MISMATCH`, `WEAPON_KIND_MISMATCH`, `STAGE_UNAVAILABLE`, `STATS_UNAVAILABLE`).
- **Partial is not an issue.** A Ninja alone, 3/6 Equipment and 4/8 Accessories are all `Valid` and evaluated with what exists. `equipped/total/complete` are reported per part.
- A loadout that cannot be reproduced against the catalogue is left out of the evaluation (`evaluated: false`) and reported; it is never corrected, and the other part is still evaluated. A weapon the Ninja cannot use is still evaluated as chosen, flagged and reported.
- An unknown Ninja id is an error (`INVALID_DATA`), not a build issue.

## What it can and cannot calculate

It reports: the Ninja's registered attributes with their growth; its static effects (self, and selectors that include it) with provenance; piece stats; Equipment 2/4/6 bonuses with their effective stage; Accessory pair and full-set states and stages; the Static Summary of compatible contributions; granted immunities; conditional/contextual effects with reasons; validation issues; and `unresolved_stats`, the stats the ledger touches whose final value is not calculated and why (`UNRESOLVED_FORMULA`/`FINAL_RESOLVER_DEFERRED`).

It does **not**: compute Final Physical/Strategy Attack, Speed or HP; convert attributes into combat stats; apply Growth; add a registered attribute to a contribution to the same stat (they are shown side by side, each in its own unit); combine flat with percentage or additive with multiplicative contributions; resolve caps across sources; or execute triggers, skills, the Normal Attack, damage, DoTs, reactions, turns or any formation behavior.

## Changing the Ninja

Equipment and Accessories are never cleared or transformed. The awakening returns to `BASE` (a stage every Ninja has) and Nature to `NONE`, so a choice made for the previous Ninja does not carry over silently. Re-selecting the current Ninja changes nothing.

## Interface decisions

- **Tabs `Equipment | Accessories`**: alternative editors, never two large editors at once (ADR-027 direction). The active tab lives in the session, so it survives navigation.
- **No embedded standalone builders.** `EquipmentBuilder`/`AccessoryBuilder` were split into `EquipmentEditor`/`AccessoryEditor` (Advanced Filters, Library, Current Loadout over a controlled loadout), `useBuilderOptions` (the options effect both had), `BuilderActions` (Saved Loadouts + Clear All) and `selections.ts` (`selectionOf`/`sameSelection`). The standalone wrappers keep their header, notice, results and exact UX; the Ninja Builder mounts only the editors and reads their contextual previews and pair states from the composed evaluation, so it shows no second set of results. The 148 earlier frontend tests pass unchanged.
- **Tab-local state survives** (search, simple filters, pages, applied Advanced Filters, open chooser): an editor mounts the first time its tab opens and then stays mounted, hidden, because `Tabs` already keeps panels mounted. Editors evaluate nothing; the build is evaluated once, from `(profile, equipment, accessories)`, and changing only the tab does not evaluate again (tested).
- **Ninja selector**: a drawer (`DrawerFrame`) with search by name, Role and Combat type filters on typed codes, portrait, rating and pages of eight; it does not assume four Ninjas. `list_ninjas` gained `role_code`, `combat_type_code`, `rating` and `awakening_stages` next to the display labels; React derives no mechanic from a label.
- **Card and details**: a compact card (portrait, identity, rating, four attributes with growth, Nature, Awakening); the drawer `Ninja details` reuses `PlayerDetail` for the source data and shows the effects in force at the selected awakening (`get_resolved_ninja`).
- **Results panel** (`NinjaResults`): Overview, Static Contributions, Conditional / Requires Context, Detailed Ledger, Technical, reusing `Tabs`, `DataTable`, the contribution columns and the breakdown of `BuildResults`.

## Commands and DTOs

Three read-only commands: `get_ninja_options(characterId)`, `get_resolved_ninja(characterId, awakeningStage)` and `evaluate_ninja_build(build)`. `NinjaBuildDto` carries `status`, `issues`, `ninja` (identity, nature, awakening, attributes with their contributions, `nature_selector_effects`), `equipment`/`accessories` parts (counts, slots, summary, bonus states, previews, `evaluated`), `summary`, `ledger` (builders' row + `origin`, `provenance`, `shared_scope`, `flagged`), `conditional_effects` (with `reasons { code, category, explanation }`), `immunities`, `unresolved_stats`, `warnings` and the raw engine result for Technical.

## Skill awakenings

`resolve_ninja` resolves the Talent and its awakenings; skill awakenings are not applied and `PATCH_SKILL` stays preserved, not executed (unchanged). The selectable stages are `BASE` plus the recorded talent awakenings (`available_awakening_stages`); skill awakenings add none. The details drawer lists Normal Attack and Skills as recorded, marked as not simulated.

## Not in M6

Saved Ninja Builds (added afterwards by ADR-029), Formation Builder, Main Character, more than one Ninja, fabricated allies/enemies, optimizer, automatic generation, rankings, recommendations, combat simulation, a full ScenarioEvaluator, turn order, damage, final HUD formulas, inferring Growth, import/export, cloud, a new pack or content, new tables or migrations.
