# ADR-036 — Formation Builder (M11): a manual workspace evaluated as one context

Date: 2026-10-05. Status: accepted; M11 accepted and closed (2026-10-05).

## Context

The Ninja Builder (ADR-028) evaluates one Ninja with its Equipment and Accessories. The engine's
static evaluator already takes many actors, and the targeting rules (`target_candidates`, `apply_effect`)
already resolve SELF/ALLY, `include_self`, role, Nature, combat type and identity. What was missing
was a composition that builds all the actors and evaluates every source against all of them, and the
user-facing workspace around it. Earlier documents modelled a Formation as "Main Character + 4 Special
Ninjas" with the Main as an actor; ADR-028 recorded "Formation Builder, Main Character, more than one
Ninja" as out of scope and ADR-029 recorded "no Formation or second Ninja". Those decisions were right
for their milestones and stay as written; this ADR supersedes them only for what it describes.

## Decision

**A Formation is a manual workspace of up to four members.** `ManualFormation` holds four optional
positions, each a `FormationMember { member_id, build: ManualNinjaBuild }`; the build is the same
structure the Ninja Builder edits and Saved Ninja Builds store (no second representation). The Main is
informative and locked: it is **not** a member, has no build, creates no actor and is neither a source
nor a recipient. It reserves, conceptually, an Assaulter place, so the four editable positions have
their own capacities: total ≤ 4, Support ≤ 3, Assaulter ≤ 2, Vanguard ≤ 1. A `character_id` appears at
most once (different definitions with different ids are different Ninjas, even variants of one
character); there are no rules by name, skin or family.

**Identity.** `member_id` is an opaque `u64` independent of `character_id` and of the position. The
document carries `next_member_id`; every identity issued is below it and is never reused inside the
document, so replacing a member (a new instance) can never be confused with the member it replaced.
The counter is stored with the Saved Formation (user migration 004; a save never lowers it), so an identity
issued before a save is never issued again after loading it. A row written before 004 can only continue above
the highest identity it holds.
`MEMBER 1-4` is order, presentation and persistence, never a mechanical position.

**Rust validates, React presents.** One validation (`engine::formation::check_composition`) judges the
final state: capacities with the roles of the catalogue (a role is never sent by React, and an unknown
Ninja is never counted as one), identity and uniqueness of `member_id`. Add, Replace, `evaluate`, Save
and Load all use it. A replacement is validated as the Formation without the retired member plus the
candidate, never as an intermediate five-member state. When a Ninja does not fit, Rust says why and
which members could leave for it to fit; that list is a suggestion and nothing is removed until the user
chooses. Composition changes are atomic: a rejected one leaves the Formation exactly as it was.

**One evaluation for the whole Formation.** `engine::formation::evaluate_formation` builds one `Actor`
per member (identity from `member_id`), prepares each source with the rules the single-Ninja build already
has (awakening resolution, weapon check as an issue, stages, thresholds, pairs) and applies each source
ONCE against all actors through the shared targeting. The shared primitives were generalized, not
duplicated: `grant_effects` gained a Formation-aware variant that gives the wearer's bonuses the whole set
of actors and reports the immunities they grant; `evaluate_ninja_as`, `evaluate_equipment_build_in` and
`evaluate_accessory_build_in` take the actors; the old entry points keep their contract and are wrappers.
`evaluate_ninja_build`, the standalone builders, the Generators, the filters and Single-Stat Maximum keep
their behavior (their suites pass unchanged).

**Provenance has a source member, a recipient member and the technical origin.** Each contribution
carries both members plus the builders' `ContributionSource` unchanged (Ninja ability and effect;
Equipment set, stage, piece, threshold; Accessory set, piece, pair or full set) and the ledger entry's own
`source_effect_id`. The ledger is distributed by recipient BEFORE `summarize_entries`, which does not group
by actor. Each summary row is partitioned by Rust into groups (own Ninja, Equipment, Accessories, then each
ally's); a group is a sum inside one compatible row, so flat values, percentage points, stacking rules, caps
and multipliers are never mixed and React adds nothing. Pending effects live in one registry the members
refer to; an ally's pending effect aimed at allies is referenced by the members its selector could choose,
without saying they receive it. Immunities carry source and recipient and cover Ninja, Equipment and
Accessories.

**The static frontier does not move.** Only what the evaluator certifies as static is applied. In a
Formation the Main and the empty positions are real allies that are not modeled, so an ALLY selection of
`quantity` N is certified **only if N covers every ally that could exist** (five with the Main, four when
the source does not include itself); otherwise it is pending (`QUANTITY_SELECTION`). With the catalogue
(quantities 1-3) none is certified; the single-Ninja build keeps its own rule. Selectors that find no
member keep the effect with `NO_TARGETS`; with no enemy actors an enemy effect is `ENEMY_CONTEXT_REQUIRED`.
Triggers, chance, HP, turns, random, ranking, Skills, Normal Attack, Position Interchange, positions and
unknown formulas stay pending. Nothing is simulated and no final stat is produced.

**Persistence.** Saved Formations are user data (migrations 003 and 004, append-only; no foreign key to the
catalogue, to Saved Ninja Builds or to Saved Loadouts): four tables (`saved_formations`,
`saved_formation_members`, `saved_formation_equipment_slots`, `saved_formation_accessory_slots`). SQL
enforces one Ninja per Formation, one member per position, four positions and the Nature/slot checks;
capacities are not stored (they are a catalogue fact validated by Rust on every read). A save or update is
one transaction. The in-memory and SQLite adapters share the contract. Documents follow a document
semantic: a new one asks a name and creates, a loaded one updates THAT identity (a deleted one is never
silently created again), Save As creates another. Partial Formations (one to four members, partial gear)
and the empty workspace are valid; `NEEDS_ATTENTION` depends on issues, never on completeness. On load
Rust revalidates identities, capacities, references and stages with the CURRENT catalogue: a missing
reference or a broken capacity keeps the Saved Formation, explains member and slot and blocks the load
(nothing is replaced or rewritten); an incompatible weapon is kept and reported as everywhere else.

**Frontend.** `NinjaBuildEditor` is a controlled editor extracted from the Ninja Builder (Nature,
Awakening, the Equipment and Accessory editors with their Saved Loadouts, results). It evaluates nothing,
decides no capacity and knows nothing of saving a Formation. It reads a `NinjaBuildView`, the common read
model of a lone Ninja and of one Formation member. The Formation host owns the strip, the selection by
`member_id`, the document, the add/replace/remove flows and one evaluation hook keyed by what is
mechanical. The Library options are loaded once for the workspace. Destroying a member's whole
configuration always offers Cancel / continue without saving / Save Ninja Build and continue, and only
continues if the save succeeded and the document epoch, operation and member's build are still the ones
captured; Rust validates the result again before anything changes. A late answer (an evaluation, a save,
a load) never touches another document or another member.

**One shared catalogue snapshot.** The read-only features (Formation, the Generators, Single-Stat
Maximum) share one immutable `Arc<CatalogueSnapshot>` held by a state that knows no feature
(`SharedSnapshot`); Formation takes no Generator gate, so editing a Formation never waits behind a heavy
search.

## Consequences

Evaluating a Formation of four with complete gear on the real catalogue costs a few milliseconds (see the
report), so every mechanical edit re-evaluates the whole Formation and there is no incremental cache. The
payload of an evaluation leaves out each member's engine result (about 260 KiB each); Technical asks for
it on demand. Formation Generator, optimization, enemies, scenarios, positions, an editable Main and
final-stat formulas remain outside this decision.
