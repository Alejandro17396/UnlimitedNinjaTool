# Sort Results (Equipment, Accessories) and Ninja Maximum

Implemented 2026-10-05 on top of `7ae397f` (`feat/milestone-1-rust-core`). Two capabilities that
keep the Generators' meaning intact:

- **Sort Results** decides in what ORDER the already valid results of an Equipment or Accessory
  Generate are listed. It never changes which results are valid, how many there are, or any
  threshold.
- **Ninja Maximum** answers "how much of this stat is possible in the universe I selected?" with a
  certified exact value and a reproducible witness, so thresholds can be chosen from a real range.

Ninja **Sort** (ordering builds of the Ninja Generator by a stat) is deliberately NOT part of this
work: the Ninja space reaches 10^26 builds and a stat order over it is a top-k/optimization problem,
not a table sort. Ninja Maximum was built so a later Ninja Sort can reuse its per-context exact
machinery (see "What was left for later").

Decisions recorded in [ADR-038](adr/ADR-038-sort-results-and-ninja-maximum.md).

## A. Sort Results

### Revalidation before implementing

The audit that preceded this work found, and the implementation confirmed, that Equipment and
Accessories do **not** generate progressively. Generate ranks the WHOLE query once in Rust
(`StructuralRanking`, kept as a session in a `SearchSlot`); pages are expanded from it; React only
holds the pages it visited. Hence the sort is implemented in Rust, over the same ranking walk, and
changing it is another search over the same query and the same frozen pool. Nothing is sorted on the
pages React holds; no results are streamed; no rows move to the frontend.

### Semantics

- With **zero sort keys the behavior is byte-for-byte the previous one** (listing order, tie-breaks,
  counts, search keys, sessions). The old `GeneratorQuery`/`AccessoryGeneratorQuery` are unchanged;
  the order travels beside the query (`sort: SortKey[]`, `#[serde(default)]`) and old requests parse.
- A key is `{ target, direction }`, `direction` `ASC` or `DESC` (`DESC` lists the larger value first).
  Keys compare lexicographically: key 1 first, key 2 breaks its ties, and so on. After the keys come
  the Generator's own order (the vector of its criteria in the order they were defined, with the
  direction their comparators give) and finally the canonical keys it always used (set ids and
  pieces for combinations, the stage-progression keys for profiles and variants). The listing is
  total and deterministic: the same query, pool and order always list the same sequence, whatever
  the order of the pool or the thread timing.
- **Absent values go last whatever the direction.** A loadout nothing contributes to (for the key's
  stat and contribution type) is listed after every loadout that has a value, in `ASC` and in `DESC`.
  This is the convention the criteria order already used.
- **The value of a combination** is the best (lexicographically) value any of its valid loadouts
  reaches, exactly like the existing criteria order; the value of a profile is its own.
- Sort keys are **dimensions, not filters.** They take part in the totals that tell Stage Profiles
  apart (so the order is exact) and are exempt from `satisfied()`, from the pruning bounds and from
  the Accessory relevance rule. A key can name any stat of the criteria on offer (also one that is
  not among the criteria of this Generate) and a contribution type when the stat has several.
- **Defense.** No `Defense = Physical + Strategy` stat exists or was invented. Physical Defense and
  Strategy Defense are selectable on their own. In addition, the catalogue's **display group**
  `group:defense` (Physical and Strategy Defense, already in `stats.json` as a presentation-only
  group) offers two derived ORDER VALUES, resolved through the catalogue and not hard-coded:
  - **Defense Highest** = `max(Physical Defense, Strategy Defense)` of the loadout.
  - **Defense Lowest** = `min(Physical Defense, Strategy Defense)` of the loadout.
  They are values used only to order. Example: A = 50 / 20, B = 40 / 35. `Defense Highest DESC`
  lists A (50) before B (40); `Defense Lowest DESC` lists B (35) before A (20). A member nothing
  contributes to counts as `0` inside the aggregate; the aggregate is absent only when NO member has
  a contribution. An aggregate names the contribution type its members share (the options offer the
  common ones). Nothing is added to the stat catalogue.
- **Profiles can split; results cannot change.** A sort key adds a dimension to the profile
  identity, so two variants equal for the criteria but different for a sort value are different
  profiles. `N stage profiles` can therefore differ from the default order, while the number of
  combinations and of valid loadouts is identical (proved by tests against exhaustive enumeration).
  The UI says so (`sort-profiles-note`) and never suggests the order found new candidates.

### Architecture

- `engine::sort_order` (new): `SortKey`, `SortTarget::{Stat, Aggregate}`, `SortDirection`,
  `AggregateFunction`, the resolution against the definitions (`SortPlan::resolve`), the value
  function and the limits. Equipment and Accessory solvers share it.
- `EquipmentSolver::new_sorted` / `AccessorySolver::new_sorted` (`new` delegates with no keys). The
  solver's dimension list is the criteria followed by the extra sort dimensions (`filters` marks the
  boundary); the order vector is the sort values followed by the criteria vector. `rank_exact()`
  returns `None` instead of a partial ranking when the work cap is reached.
- Application: `SearchRequest`/`SearchPageRequest`/`VariantsRequest` carry `sort`; the session key
  (`search_key`) appends `|sort:<json>` only when keys exist, so another order is another session
  and a page of one order is never served for another; a session that no longer exists is rebuilt
  in its order. `SearchRequest.pool` lets Apply order search **exactly the pool a search froze**
  (no Collection is read again). The first answer carries `order { requested, applied, reason }`.
- The options carry `sort { max_keys, groups[] }` (equipment) and `sort_bonus`/`sort_total`
  (accessories, as the criteria depend on the contribution source).
- Frontend: one shared `SortOrder` panel ("Order results"), `SortValues` (what the order read,
  next to the criteria totals) and a `SearchSortContext` so concrete variants are asked in the
  order of their search. The panel composes rows (stat or aggregate, contribution type, direction,
  up/down/remove), **Apply order** re-ranks the results on screen over the applied query and the
  frozen pool (never the unapplied form edits), **Reset to default** returns to the default order,
  and nothing searches until one of those buttons is pressed. The next Generate uses the composed order too.
- An order that **needs more work than a ranking may do** is not applied partially: the application
  falls back to the default order (complete results), reports `order.applied = false` with a reason,
  and the screen tells the user and asks pages/variants in the real (default) order.

### Limits and the measurements behind them

`MAX_SORT_KEYS = 4`, `MAX_SORT_DIMS = 6` (extra dimensions after reusing those of the criteria; an
aggregate adds one per member), separate from `MAX_CRITERIA = 12`. Measured on the production
catalogue (release, `application/tests/sort_measurements.rs`, ranking time in ms, always the full
ranking of the query):

| Query | no sort | PhysDef % DESC | Defense Lowest % DESC | + CC Res % DESC | Highest, Lowest, Speed, Power (4 keys) | 4 flat piece stats |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Equipment · Damage Rate >= 100 | 11.3 | 11.0 | 11.2 | 10.8 | 12.9 | 35.0 |
| Equipment · Attack >= 0 | 348 | 341 | 357 | 330 | 757 | 3,801 |
| Equipment · Speed Flat >= 0 | 489 | 499 | 503 | 507 | 715 | 3,516 |
| Equipment · Physical Attack Flat >= 0 | 1,319 | 1,293 | 1,282 | 1,298 | 3,623 | 3,562 |
| Accessories SetBonuses · CC Res >= 60 (1.49 M structures) | 2,722 | 3,183 | 3,226 | 3,168 | 3,173 | — |
| Accessories Total · CC Res >= 60 | 3,067 | 3,106 | 3,196 | 3,190 | 3,288 | 14,238 (4 flat piece stats) |
| Accessories · CC Res >= 100 (62,720 structures) | 147 | 137 | 148 | 136 | 148 | — |

- **A key fed only by set bonuses (every percentage stat) costs nothing**: the states the ranking
  tells apart do not change (identical state counts).
- **A key fed by the pieces (flat stats) multiplies those states**, and several of them can exceed
  the ranking's work cap (8 M states): `Defense Highest/Lowest` over FLAT defense (two piece-fed
  dimensions) on `Attack >= 0` reached the cap and ran 13.3 s before giving up. That is a property
  of the data, not of the number of keys, so the key count is not what protects the search. What
  protects it is the rule above: a sort whose ranking exceeds the cap is never applied partially —
  the results keep the default order and the reason is shown.
- Four keys cover every order a person composes in practice and keep the worst admitted request
  within one extra ranking (plus one default ranking in the fallback case). A smaller cap would not
  have prevented the expensive cases (two flat dimensions already reach it).
- `MAX_CRITERIA` is untouched; the sort limit is independent.
- Memory: the transient per-structure order vector grows from 12 to 16 entries (the sort keys); the
  session keeps the same compact `RankedStructure` (no change to retained bytes).

## B. Ninja Maximum

### Semantics

"Within the universe I selected, what is the exact maximum of this stat?" Per context
(Ninja identity, Awakening, Nature, opponent) the best total is the Ninja baseline plus the best
Equipment total plus the best Accessory total, found on the exact distributions the Generator
already builds (single dimension, so independent sides add exactly); the maximum is the best context.

**Candidate restrictions (they DO limit it):** Ninja source ∩ role ∩ manual selection, Awakenings,
Natures, `OpponentScope` (carried into every context and the witness), Equipment and Accessory pools
(All or Collections, resolved once to explicit pools by the Generator's own `resolve_query`),
Equipment compositions (explicit; an empty selection is refused), Accessory scope
(ActivePairs/AllComplete), Accessory contribution source (SetBonuses/TotalAccessory) and the
relevance rule.

**What does NOT limit it:** the thresholds, ALL/ANY, the other criteria and any order of the
Generate. The request type has no place for them and `deny_unknown_fields` rejects them. The form
simply never sends them.

**Relevance.** `EVERY_SET_CONTRIBUTES` reads the *directions* of the criteria the form names
(thresholds ignored), exactly as the Equipment/Accessory Maximum. If none is usable it reads **the
objective itself, maximizing** (`relevance_basis: OBJECTIVE`, shown to the user); with
`ANY_VALID` there is no relevance (`NOT_APPLICABLE`). Covered by tests against an independent oracle.

**Exactness.** Only `EXACT` carries a value and a witness. Statuses: `NO_VALID_LOADOUT` (no
eligible context, or a side that cannot be filled), `NO_COMPATIBLE_CONTRIBUTION` (complete builds
exist but none has a contribution), `UNSUPPORTED_OBJECTIVE` (unknown stat/type, precision, an
unknown combat type that prevents weapon compatibility, overflow) and `WORK_LIMIT_EXCEEDED`. Any
context that cannot be examined makes the whole universe uncertified: no incumbent is ever shown
as the maximum.

**Numeric contract: the Ninja engine's own, not the Equipment Maximum's.** Amounts are exact integer
units at 10^-6 (`ExactAmount`, a decimal string on the wire) but every projected primitive must lie
on the Ninja engine's binary grid (multiples of 1/64): `0.015625` is exact, `0.1` is a valid
six-decimal value for the Equipment Maximum and an **unsupported objective** here, never rounded.
Overflow of the checked 64-bit range is also unsupported. The result says
`precision: NINJA_BINARY_GRID_1_64` and the panel states it.

**Witness.** `ManualNinjaBuild` (Ninja, Awakening, Nature, opponent, six Equipment, eight
Accessories): the canonical first state of each winning side, **re-evaluated by the canonical Ninja
evaluator** (`evaluate_ninja_build`). The composed total (with the Accessory source rule) must equal
the exact maximum, the build must have no issues and its composition must belong to the scope;
otherwise it is an error (`EVALUATION_FAILED`), never a certified maximum. The result also carries
the breakdown Ninja + Equipment + Accessories and the contributions that make the value. Ties: the
earlier context in canonical order (identity, Awakening in the Ninja's own order, Nature) keeps the
maximum; inside a context the canonically first pair of states wins. Pool order never matters.

**Open in Builder.** The panel's "Open maximum in Ninja Builder" copies the witness with the
Generator's existing confirmation when a different Builder draft is there.

### Architecture

- `engine::ninja_generator::maximum` (new, own implementation: the Ninja engine needs its own
  preparation, projection and numeric contract). It reuses `prepare_equipment`,
  `prepare_accessories`, `distribution` and the projection primitives. The only edits to existing
  engine code: `AccessoryDomainScope.relevance_dims` (the relevance may read directions that are not
  the projected dimension) and `fingerprint` visible to the module.
- It shares only presentation vocabulary with the Equipment/Accessory Maximum (`MaximumStatus`,
  `ExactAmount`, `MaximumWork`, `SingleStatObjective`); those solvers were not touched.
- No coverage count, no rectangles, no families, no enumeration, no materialization of builds: only
  the distributions of the two sides and the witness path.
- `application::ninja_maximum`: `NinjaMaximumRequest { objective, scope }` (a Generator query with
  Candidate Sources, without criteria), `resolve_scope` (the Generator's resolution), `maximize` →
  `NinjaMaximumDto` (exact units string, text, witness + the Ninja Builder's own read-only
  evaluation, breakdown, contributions, scope label, sources, universe, relevance basis, precision,
  work, elapsed). Tauri `maximize_ninja_stat` runs on a blocking thread behind the same compute gate
  as the Generators (never two heavy calculations at once) and never touches a search session.
- Frontend: `NinjaMaximum` beside each criterion row (like the other Generators). It never writes
  a threshold, never replaces results and never runs on a selector change. The component is
  remounted with a key made of the objective and the universe (never the thresholds), so a finished
  or in-flight answer cannot survive a change of universe.

### Measurements (production catalogue, release, `application/tests/ninja_maximum_measurements.rs`)

| Universe | status | maximum | contexts | time |
| --- | --- | ---: | ---: | ---: |
| CC Resistance %, 81 Ninjas, BASE/NONE, Total, ActivePairs, AnyValid | Exact | 271 % | 81 | 1.26 s |
| same, SetBonuses + AllComplete | Exact | 271 % | 81 | 6.07 s |
| same as the first, Every set contributes (objective) | Exact | 271 % | 81 | 1.79 s |
| Damage Rate %, same universe | Exact | 440 % | 81 | 1.82 s |
| Speed flat, same universe | Exact | 86,500 | 81 | 1.91 s |
| CC Resistance %, SUPPORT only, every Awakening × every Nature | Exact | 261 % | 492 | 3.00 s |
| CC Resistance %, 81 Ninjas, every Awakening × every Nature (895 contexts) | WORK_LIMIT_EXCEEDED | — | 167 examined | 9.6 s |
| (reference) Generate, 81 Ninjas, BASE/NONE, no requirement | — | — | — | 1.63 s |

Maximum does not count or recover builds, so it costs about what the Generator's preparation costs.
The widest universe (every Awakening and Nature of 81 Ninjas) exceeds the default work budget
(2 M preparation steps: the gear states of each context that differs in role/nature/identity
effects have to be prepared) and says so, naming how many contexts were examined and advising to
narrow the selection; the budget was not raised to hide it (the Generator has the same limit).

## Tests

- Engine (`equipment_generator_sort.rs`, `accessory_generator_sort.rs`): zero-sort identity,
  one stat DESC/ASC, a stat inside and outside the criteria, multi-sort with ties on the first key,
  complete ties settled canonically and deterministically (also with the pool reversed), the worked
  Defense Highest/Lowest example in both generators, aggregates with absent members, absent values
  last in both directions, profiles split while results and counts are unchanged, sort dimensions
  never filter (ALL/ANY, selective queries, relevance), profile order and variant windows under the
  order, error codes, limits, serialization of old queries and unknown fields, slicing. All against
  an independent brute-force oracle over the canonical evaluator.
- Application (`sort_sessions.rs`): old requests, the same results in another order (and as the
  engine over the explicit pool), session keys, wrong-order pages, rebuild in the right order,
  variants, frozen-pool re-sort with a Collection edited afterwards, the work-cap fallback, options.
- Frontend: `SortOrder.test.tsx`, Equipment/Accessory generator tests (compose without searching,
  explicit apply over the applied query and frozen pool, reset, limits, sort values, not-applied
  notice, pages and variants carry the order, source change drops unavailable rows),
  `NinjaGenerator.test.tsx` (maximum without requirements, invalidation, relevance directions,
  statuses, open in builder with the replace protection).
- Ninja Maximum (`engine/tests/ninja_maximum.rs`): exhaustive oracle for six stats × sources ×
  scopes, relevance (named criteria and objective fallback), thresholds absent and the boundary
  against the Generator, candidate restrictions, determinism with reversed pools, negative maxima,
  every domain status, work limits, unknown combat type, the 1/64 precision (supported value,
  `0.1`, overflow), opponent. Application: `ninja_maximum.rs` (exact units, witness evaluated by the
  Builder, boundary against Generate for catalogue stats, Collections, opponent).
- Real desktop smoke: Sort Results re-rank and reset over real IPC, Ninja Maximum and its witness
  in the Ninja Builder, catalogue bytes unchanged.
- Final validation: Rust workspace 749 passed / 19 ignored, frontend 458 passed (24 files), Clippy, fmt, TypeScript and Prettier clean, `git diff --check` clean. Desktop smokes: the new one and 17 existing ones pass; two existing smokes (Save Ninja migration history, Formation Builder `getByLabel("Nature")`) were already failing at HEAD and are untouched. The opt-in Ninja Generator UI smoke passes.

## Risks and limits that remain

- A sort fed by several flat piece stats can exceed the ranking cap: it falls back to the default
  order (reported), after spending up to one capped ranking (seconds). It cannot be cancelled.
- Applying an order re-ranks the whole query (as expensive as a Generate), by design.
- Ninja Maximum over every Awakening and Nature of the whole catalogue exceeds the default work
  budget. It is not cancellable while running.
- Profile counts differ between orders (by design, explained in the UI).
- Defense aggregates exist only because the catalogue declares `group:defense`; another group would
  be offered the same way if added to `display_groups`.

## What was left for later

Ninja Sort (identities and Build Families were implemented afterwards: see [docs/37](37-ninja-order-results.md); concrete builds still need top-k). The per-context exact distributions and `ExactAmount` machinery of Ninja Maximum are the
natural base for ordering Ninja identities/families by a certified best value, but a stat order over
concrete builds needs ranked unranking (top-k) and was not designed here.
