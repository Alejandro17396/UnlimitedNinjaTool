# M11 — Formation Builder

Status: **ACCEPTED AND CLOSED (2026-10-05)** after the user's manual review, on top of
`68fb297 feat(generator): add ninja generator`. Closure commit: `feat(formation): add Formation Builder`
(resolve its hash with Git). Decisions and rationale: [ADR-036](adr/ADR-036-formation-builder.md).
Numbered M11 because M10 (contextual status help) is the last numbered milestone; the Ninja Generator
and Single-Stat Maximum were closed without a number.

## What it is

A manual workspace of up to four Ninjas, each with its own Nature, Awakening, Equipment and
Accessories, evaluated TOGETHER so that static effects of one member reach the members its selectors
choose. The Main is informative and locked. Nothing is simulated: the result is a provenance ledger of
static contributions (no final stats), exactly like the Ninja Builder but with an ally dimension.

```
MAIN | MEMBER 1 | MEMBER 2 | MEMBER 3 | MEMBER 4        (strip; Main locked, MEMBER n = order)
        selected member -> shared Ninja editor (Nature/Awakening, Equipment, Accessories, results)
```

Rules enforced by Rust: total ≤ 4, Support ≤ 3, Assaulter ≤ 2, Vanguard ≤ 1, one `character_id` once,
`member_id` unique. The Main takes no place from those capacities (it reserves an Assaulter place
conceptually). One to four members, partial gear and the empty workspace are all valid.

## Architecture

| Layer | What |
| --- | --- |
| `domain::formation` | `FormationMemberId(u64)`, `FormationMember`, `ManualFormation { members: [Option<FormationMember>; 4], next_member_id }`, `SavedFormation(Id)`, capacity constants. `ManualNinjaBuild` is reused by value. |
| `engine::formation` | `check_composition` (the one validation), `formation_actor(_id)`, `evaluate_formation -> FormationEvaluation`: per member evaluation as source and recipient, one global ledger (`FormationContribution { source_member_id, recipient_member_id, source: ContributionSource, entry }`), a pending registry, immunities with source/recipient, per-member received ledger, summary split into `SummaryGroup`s and totals/unresolved stats. |
| shared engine primitives | `TargetPolicy` (Formation ALLY-quantity rule), `grant_effects_in` + `BonusOutputs` (gear sees every actor, reports immunities), `evaluate_ninja_as`, `evaluate_equipment_build_in`, `evaluate_accessory_build_in`, `BuildImmunity`, `ninja_actor_with_id`, `relabel_enemy_context`. Old entry points (`evaluate_ninja`, `evaluate_*_build_for`, `grant_effects`, `ninja_actor`) keep their behavior and are wrappers. |
| `application::formation` | `add_member`, `replace_member`, `remove_member`, `move_member` (stateless, return a `ChangeOutcomeDto`), `formation_issues`, `evaluate`, `inspect`, DTOs, `FormationError`. Every operation takes ONE `&CatalogueSnapshot`. |
| `application::saved_formations` | list/get/create/rename/update/duplicate/delete/load with drift validation. |
| `persistence` | user migrations **003** and **004** (`saved_formations`, `saved_formation_members`, `saved_formation_equipment_slots`, `saved_formation_accessory_slots`), `SavedFormationRepository` for SQLite and `InMemoryUserData`. |
| `src-tauri` | `snapshot::SharedSnapshot` (one shared immutable catalogue snapshot; `GeneratorState` and Single-Stat Maximum now use it, Formation never touches Generator state or gate), `formation.rs` commands. |
| `frontend` | `NinjaBuildEditor` (controlled, shared with the Ninja Builder), `ninjaView` (`NinjaBuildView`: the common read model), `FormationBuilder` (host), `FormationStrip`, `FormationDocument` (New/Save/Save As/drawer), `FormationDialogs` (`SaveNinjaDialog`, `ProtectDialog`, `CapacityDialog`), `SavedNinjaPicker`, `formationSession`, `useFormationEvaluation`. |

## Evaluation (what `evaluate_formation` does)

1. Validates the composition (error, never a partial result).
2. One `Actor` per member; actor id from `member_id`; the Main is not an actor.
3. Per member as SOURCE: Ninja talent (awakening resolved by `resolve_ninja`), Equipment bonuses and
   Accessory pair/full bonuses (thresholds, pairs, stages as in the builders) are each applied ONCE against
   all actors through the shared targeting. An incompatible weapon is an issue and the loadout is still
   evaluated; an irreproducible loadout is reported and left out, never coerced.
4. The ledger is distributed by recipient before `summarize_entries`; each summary row is partitioned into
   groups (own Ninja/Equipment/Accessories, then each ally's Ninja/Equipment/Accessories).
5. Pending effects are registered once; each member references its own and the allies' pending effects
   whose selector could choose it.

Reasons are distinguished: `NO_TARGETS` (known selector, nobody matches), `ENEMY_CONTEXT_REQUIRED`,
`QUANTITY_SELECTION`, `RANKING_SELECTOR`, `RANDOM_SELECTOR`, `SCENARIO_TRIGGER`, `CHANCE`, timing,
condition, unsupported. The single-Ninja build keeps `FORMATION_CONTEXT_REQUIRED` and its own wording.

**ALLY + `quantity` (decision of 2026-10-05).** In a Formation the Main and the empty positions are
allies that are not modeled, so a selection of only some allies is never certified from the modeled
candidates: it is certified only if `quantity` covers every ally that could exist (five, or four when the
source does not include itself). The catalogue has quantities 1-3 on ALLY effects, so all of them stay
`QUANTITY_SELECTION`. The single-Ninja build keeps its rule (a selection that covers the only actor applies).

## API (Tauri)

`evaluate_formation(formation)`, `inspect_formation_member(formation, member_id)` (Technical on demand),
`add_formation_member(formation, source)`, `replace_formation_member(formation, member_id, source)`,
`remove_formation_member`, `move_formation_member`, and the eight saved commands
`list|get|create|rename|update|duplicate|delete|load_saved_formation(s)`. `source` is
`{kind: "CATALOGUE", character_id}` (Rust builds NONE / BASE / empty) or `{kind: "BUILD", build}` (a complete
copy, e.g. a loaded Saved Ninja Build). Errors keep their codes: `INVALID_FORMATION`, `MEMBER_NOT_FOUND`,
`NOT_FOUND`, `NEEDS_ATTENTION`, `INVALID_NAME`.

DTOs: `ChangeOutcomeDto { status: ACCEPTED | UNCHANGED | REJECTED, formation?, member_id?, issues,
replace_candidates }`; `FormationEvaluationDto { status, issues, members, pending, warnings }`;
`FormationMemberDto { member_id, position, status, issues, ninja, equipment, accessories, summary (with
groups), ledger (received, with source/recipient/scope), immunities, own_pending, ally_pending,
unresolved_stats, warnings }`; `SavedFormationDto`.

## Persistence

Migrations 003 and 004 are append-only (001/002 unchanged; user history is now 1, 2, 3, 4). 004 adds `saved_formations.next_member_id`, the document's identity counter. Members are stored by value
with identity and display position; SQL enforces one Ninja per Formation, one member per position, four
positions, Nature and slot checks; capacities are never stored. No foreign key leaves the Formation's
tables. Writes are single transactions. Load revalidates identities, capacities (with the roles of the
current catalogue), references and stages: a missing reference or a broken capacity gives `NEEDS_ATTENTION`
(member and slot named), keeps the Saved Formation and blocks the load; nothing is replaced or rewritten.

## UX

- **Strip** with the locked Main and four positions; each member shows portrait, name, role, Nature,
  Awakening, gear counts, `Needs attention` and `Evaluating…`. Member name/portrait/role come from Rust's
  last answer for THAT member (a member just added shows `Loading Ninja…` until it arrives).
  ◀ ▶ reorder (order only), ✕ remove.
- **Add Ninja** (always available): From catalogue (selector) or From Saved Ninja Build (a picker separate
  from the management drawer; the copy is complete and unlinked). Rust places it in the first free
  position and it is selected at once.
- **No fit**: a dialog gives Rust's reasons and, when some member leaving would make it valid, the candidates;
  choosing one opens that member's protected replacement. Nothing is removed by looking.
- **Replace / Remove**: Cancel / Replace|Remove without saving / Save Ninja Build and replace|remove. The
  save is one explicit `create_saved_ninja_build` of the member's captured build; Cancel, failure, a late
  answer after closing, a double submit and a changed member never continue the destructive action and never
  delete a copy that was made. Rust validates the result again before anything changes.
- **Document**: `Untitled Formation` / name, `Unsaved changes`, New, Saved Formations (load/rename/duplicate/
  delete), Save, Save As. No autosave. Saving a Formation never creates Saved Ninja Builds.
- **Editor**: the Ninja Builder's, for the selected member. In a Formation the Nature hint never says Nature
  changes nothing because the Ninja has no selector of its own (allies and gear can select it). Results show
  `From` (own or the ally), the groups Rust produced in each breakdown, pending effects of allies apart and
  never claimed as received, and Technical on demand.

## Asynchrony

`epoch` (document) + `mechanicalKey` (what is mechanical) + operation token + `member_id`. A late evaluation
publishes only if its epoch and key are current; the previous result stays visible while a new one is computed
but a member added or replaced has no entry in it. Add/Replace/Remove/Move answers are dropped if the
operation was superseded, the epoch changed or the Formation changed. Save records exactly the snapshot SENT
as the baseline, so edits made in flight stay unsaved; a late answer of another document is not associated.

## Deviations from the consolidated design

- `member_id` is a `u64` issued from `next_member_id` carried by the document (the design left the encoding
  open). Closure review finding: deriving the counter from the members present on load could issue again the
  identity of a member that had already left, so the counter is persisted (migration 004; a save never lowers
  it, a row written before 004 falls back to "above every identity present"). Tested in SQLite and in memory.
- An evaluation leaves out each member's engine result (≈ 260 KiB each); `inspect_formation_member`
  produces it for Technical (the design had `technical information` inside the evaluation).
- `GeneratorState` no longer owns the snapshot: `SharedSnapshot` does, and Single-Stat Maximum reads it too.
- Reordering is implemented (◀ ▶ through `move_formation_member`).
- The empty workspace is saveable (no policy was added for or against it).
- `Modal` also listens for Escape when its focused button was disabled (a save in flight), so cancelling
  during busy always works.

## Tests

Final run on the working tree (debug executable rebuilt):

- `cargo test --workspace --no-fail-fast -j 1`: **654 passed, 0 failed** (61 suites). New: engine `formation.rs`
  (23: composition, capacities, identity, one-member equivalence with the Ninja Build, SELF/ALLY/`include_self`,
  Nature/role/combat type/identity/combined selectors, ALLY quantity, pending reasons, Awakening
  ADD/REPLACE/REMOVE, gear and Accessory auras with provenance, same set on two members, immunities of every
  origin, summaries/groups/caps, reordering), application `formation.rs` (23: add/replace/remove/move, final-state
  validation, candidates, copy-on-add, partial/empty, DTO groups, saved documents, drift, role drift),
  persistence `user_data.rs` (+12: round trip, migrations 003 and 004 from older databases, the persisted identity counter, SQL invariants, localized
  delete, rollback, in-memory/SQLite equivalence) and `src-tauri` (+3: error codes across the boundary, shared
  snapshot, survival of the real repair/replaced catalogue). The existing Ninja Generator, filters,
  Single-Stat Maximum, builders and persistence suites pass unchanged after the engine refactor.
- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check`: clean.
- Frontend (`npm test`): **421 passed, 0 failed** (20 files), 34 of them new in `FormationBuilder.test.tsx`
  (strip, add from catalogue/Saved Ninja Build, no evaluation on select/tab/chooser/reorder, shared options,
  own/ally reading, capacity dialog, three-option protection with failed/cancelled/late/double/stale saves,
  document Save/Save As/Load/New, saved-then-deleted, late evaluations by epoch/key/member). The existing
  Ninja Builder and Generator suites pass unchanged through the extracted editor.
- Desktop (`npm run test:desktop`, debug executable, isolated data directory): **18/18**, including the new
  Formation smoke (compose, refuse a duplicate, ally contribution, protected remove with Save Ninja Build,
  Save Formation, restart, load). Two existing smokes were adjusted for effects of this milestone: the user
  migration history is now `[1, 2, 3, 4]`, and the sidebar now scrolls (`overflow-y: auto`) because the new
  navigation entry pushed the last link out of a short window.
- `npm run format:check` passes except `frontend/src/NinjaGenerator.tsx`, which already failed at `68fb297`.


## Measurements

`cargo test -p application --release --test formation_measurements -- --ignored --nocapture` on the real
catalogue (intake package: 81 Ninjas, 55 Equipment sets, 49 Accessory sets; team Nezuko, Natsu, Jigen, Jugo,
complete 6 + 8 pieces each; informative, never asserted):

```
catalogue snapshot read (once, shared)                       ~170 ms
evaluate: complete Formation of four                         median  5.7 ms (max 6.4)
evaluate + serialize (what crosses the IPC)                  median  6.1 ms; payload ~509 KiB
after a Nature change                                        median  5.8 ms
after an Awakening change                                    median  6.5 ms
after a gear change                                          median  5.7 ms
remove + evaluate the remaining three                        median  4.7 ms
add (validation) + evaluate the four again                   median  6.2 ms
composition check alone (a fifth Ninja, rejected)            median  0.02 ms
four independent evaluate_build calls (a snapshot each)      median 21.3 ms   (the rejected design)
```

There is no N+1: the catalogue is read once and shared, and the piece options of the whole catalogue are built
once per evaluation instead of once per loadout. The first version put each member's engine result (~265 KiB
each) in the answer (1.46 MiB, 11 ms); moving it to `inspect_formation_member` more than halved both.

## Limitations and not implemented

Accepted for v1 by the user: ALLY + `quantity` stays pending; the deviations listed above. Known data problems of
some Ninja definitions found during the manual review are catalogue data, outside M11 and not corrected here.


- Static contributions only. No final stats, no scenario evaluation, no triggers/chance/HP/turns/random/
  ranking/enemies/Skills/Normal Attack, no Position Interchange or mechanical positions, no Formation
  Generator or optimizer, no editable Main, no groups by franchise (the catalogue records none).
- The ALLY-quantity rule is conservative by decision; every quantity effect of the catalogue stays pending.
- A member's name/portrait appear after the first answer for it (one flash of `Loading Ninja…`).
- Technical for a member evaluates the Formation again (nothing is cached).
- No drag and drop; the Generator's Open in Ninja Builder is unchanged and has no Formation counterpart.
- The optimized release was not rebuilt or launched (it ignores the test profile override); validation uses
  the debug executable and its isolated data directory.
- `frontend/src/NinjaGenerator.tsx` already fails `prettier --check` at `68fb297`; it was left untouched.
