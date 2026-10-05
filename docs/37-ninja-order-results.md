# Ninja Order Results

Implemented 2026-10-05 on top of `c125361` (`feat/milestone-1-rust-core`), after `3db73ff`
(`feat(generator): add sort results and ninja maximum`). Decisions in
[ADR-039](adr/ADR-039-ninja-order-results.md). **ACCEPTED AND CLOSED (2026-10-06) after the user's manual test; closure commit `feat(ninja): add result ordering` (resolve the hash with Git).**

Generate decides WHICH builds are valid. Order Results decide only HOW the valid results are listed:

- **Ninja Results** (identities) are ranked.
- **Build Families** of an identity are ranked, with the same keys.
- **Combined Profiles** and **Concrete Builds** keep their canonical navigation and order. A top-k order
  of concrete builds is a separate milestone; the UI says so whenever an order is applied.

Nothing about validity can change: which Ninjas and Families are valid, the counts, thresholds,
ALL/ANY, relevance, pools and scopes are identical with and without an order (tests compare the whole
Generate output). With zero keys the behavior, request and session key are exactly the previous ones.

## Semantics

- A key is `{ target, direction }` (`SortKey`, the same type Equipment and Accessories use):
  `Stat` (stat + contribution type) or `Aggregate` (`Defense Highest` = `max(Physical, Strategy
  Defense)`, `Defense Lowest` = `min`, resolved through the catalogue's `group:defense`; no
  `Defense = Physical + Strategy` exists). `ASC` / `DESC`. At most `MAX_SORT_KEYS = 4`.
- **The value of an identity (or Family) is the lexicographically best sort vector that ONE build valid
  for the applied Generate reaches**, over every context of the identity (Awakening, Nature, opponent).
  First key decides, the second breaks its ties, and so on; then the default order (identities: by id;
  Families: by creation) settles ties deterministically. A build that fails the thresholds never
  scores: with `CC >= 130` and `Defense >= 30` a Defense 20 build contributes nothing, whatever its CC.
  Maxima of different keys are never mixed: Defense 50 / CC 100 beats Defense 49 / CC 500 under
  `Defense DESC, CC DESC` (and the independent maxima 50 / 500 are never reported).
- **Absent values go last in both directions and are never zero.** An identity that has a present zero
  is listed before one that has nothing; inside an aggregate a member nothing contributes to counts as 0
  and the aggregate is absent only when every member is.
- A sort stat need not be among the criteria of Generate. A stat that is also a criterion counts the
  same contributions.
- **`NOT_CERTIFIED`.** If an identity has a context Generate could not certify (work budget, precision,
  unknown combat type), or the order cannot project one of its baselines exactly, it has no exact
  ranking: it is listed after every ranked identity (default order among them), shows
  "No exact ranking (not certified)" and is never labelled `Exact`. The same holds for a Family whose
  context baseline cannot be projected. No lower bound is ever used to order.
- **The ranking never invalidates Generate.** If the ranking exceeds its own work budget or reads a
  value off the Ninja 1/64 grid, the order is not applied: every listing keeps the default order,
  `order.applied = false` carries the reason and the UI shows it. No partial ranking is shown.

## Architecture

Engine (`engine::ninja_generator::rank`, new; edits to `domain`, `search`, `maximum` call sites):

- **Payload, not dimensions.** Each gear atom carries, beside (never inside) its criteria vector, the
  Pareto frontier of the sort values of its members (`Atom.sort: Vec<Cand>`; `Cand` = presence flags +
  up to six exact totals). `fold`, coverage, bounds, relevance (criteria only), profiles, `unrank` and
  counts do not read it. A sort-only failure (precision, budget) is recorded beside the data
  (`DomainData.sort_error`, `SortRun.failed`) and never becomes a Generate error.
- **Exact dynamic program.** Lexicographic order on integer vectors is translation invariant (`x >= y`
  implies `x + w >= y + w`), so a program over the gear sets that keeps, per state `(mask, signature,
  criteria vector)`, the best payload is exact (principle of optimality). It runs once per gear
  fingerprint and side (the same sharing Generate has), not per identity or context. A Family is a
  rectangle of valid `(Equipment vector, Accessory vector)` pairs, so its value is found by combining
  the two sides' frontiers on top of the context's baseline, without enumerating pairs. Universal
  Families (no distributions in Generate) use a program with no criteria vector in the state.
- **Presence.** Presence is an OR, not a sum, which breaks translation invariance. Presence flags
  travel with each candidate and only candidates with equal flags dominate each other.
- **Aggregates.** `Highest/Lowest` are not additive, so a state keeps the Pareto frontier. Dominance
  (`RankPlan::dominates`): the leading run of `Stat` keys is a plain lexicographic chain (once it
  differs, nothing added later can undo it); between the first and the last aggregate each key's
  coordinates are compared component by component in the direction the key wants (the same
  coordinate asked in opposite directions is therefore never pruned); the trailing run of `Stat` keys
  is a chain again. A pure `Stat` order keeps one candidate per presence pattern.
- **Budget.** `SortLimits` (separate from `SearchLimits`): states, transitions and candidate
  combinations; exhaustion fails only the ranking.
- API: `NinjaSearch::build_sorted(.., sort, limits, sort_limits)` (`build` delegates with no keys),
  `NinjaResult.rank` / `BuildFamily.rank` (`Rank { exact, values }`), `NinjaSearch.order`
  (`OrderOutcome`), `families()` lists in the ranked order while `BuildFamily.id` stays the stable
  session id. The ranked witness is not retained: exactness is proven against complete enumeration.

Application: `start_resolved_sorted` / `start_sorted`, `apply_order` (searches again over the session's
frozen explicit query, its sources and its catalogue snapshot: no Collection is read again, the edited
form is not used; a replaced session is `SESSION_EXPIRED`), `session_key` (`|sort:<json>` only when
keys exist), `SearchDto.order` / `ranks`, `families_ranked`, `Options.sort`. Tauri: `start_ninja_search`
takes `sort`, new `apply_ninja_order`, `get_ninja_families` returns ranked Families.

Frontend: the shared `SortOrder` panel ("Order results", "Add sort", ASC/DESC, "Apply order",
"Reset to default") at Ninja Results, inherited by Families; editing a selector never searches. Ninja
cards and Family cards show the value they are ordered by (`#position · Damage Rate: +440% · Exact`),
or "No exact ranking (not certified)". Lower levels carry a note that they keep their canonical
order, and Families are numbered by rank position instead of by id while an order is applied. React
never sorts: it pages the lists Rust answers in order.

## Measurements

Real catalogue (Intake: 81 Ninjas, 55 Equipment sets, 49 Accessory sets), release build, Windows, all
Equipment compositions, `ALL_COMPLETE` Accessories, `TOTAL_ACCESSORY`, `ANY_VALID`, `ALL`; harness
`crates/engine/tests/ninja_sort_measurements.rs` (opt-in: `--release --ignored --nocapture`). Every row
is the same query once without an order (Generate) and once with it; times are one run each. Peak memory
is the cumulative process peak working set (not isolated per case). "Frontier" is the largest set of
candidates any state kept; "compar." the dominance comparisons the ranking made.

| Universe · requirement | Generate | 1 key (pct / flat) | 2 keys | 3 keys | 4 keys | Defense Highest / Lowest (pct, flat) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 Ninja BASE/NONE · none | 1.31 s | 1.39 / 1.78 s | 1.84 s | 1.88 s | 1.97 s | 1.82–1.91 s |
| 1 Ninja · Damage Rate >= 90 | 2.16 s | 2.50 / 2.53 s | 2.51 s | 2.59 s | 2.57 s | 2.49–2.58 s |
| 81 Ninjas BASE/NONE · none | 6.56 s | 7.61 / 7.51 s | 7.60 s | 7.61 s | 7.60 s | 7.40–7.46 s |
| 81 Ninjas · Damage Rate >= 90 | 8.73 s | 9.85 / 10.07 s | 10.04 s | 9.91 s | 9.89 s | 9.14–9.93 s |
| 10 Ninjas, every Awakening x Nature (895 contexts for 81) · none | 32.5 s | 35.7 / 34.6 s | 35.3 s | 35.0 s | 35.5 s | 25.6–35.0 s |
| 10 Ninjas, every Awakening x Nature · Damage Rate >= 90 | 30.8 s | 36.1 / 36.2 s | 38.6 s | 37.4 s | 37.3 s | 36.7–39.8 s |

- **Cost: about one Generate (1.05x-1.5x on a small universe, 1.1x-1.3x on wide ones), and it does not
  grow with the number of keys** (0..4: the 4-key order costs the same as the 1-key one within noise).
  The ranking runs once per gear fingerprint and side, as Generate's preparation does, not once per
  identity: 81 identities cost 7.6 s, not 81 Maximum runs.
- **Stat percentage vs flat:** no difference in states (the payload is not a dimension: 16,064 states
  for 1 Ninja whatever the keys), unlike Equipment Sort where flat keys multiply states.
- **Frontiers.** One `Stat` key or several in one direction keep 1-8 candidates per state (the count is
  presence patterns); `Defense Highest/Lowest` in one direction: 2-6; with two more keys: 9-47. Asking
  the same Defense members in OPPOSITE directions keeps the whole (Physical, Strategy) frontier:
  `Lowest flat DESC + Physical Defense flat ASC` 202-276 candidates (1.2e8-1.2e9 comparisons, 1.4x-1.95x
  Generate), `Highest flat DESC + Lowest flat ASC` 3,000-11,500 candidates (more than 3e9 comparisons;
  498 s, 76x Generate, before the comparison budget existed).
- **Wide universes.** Generate itself exhausts its own budget there (9/10 identities certified without
  a requirement; 27/81 of the 81 with `Damage Rate >= 90`, 2,000,000 states). The order ranks exactly the
  identities Generate certified and lists the rest as `NOT_CERTIFIED`; the ranking work was 1.13 M
  states, 13 M transitions and 24 M candidate combinations at most.
- **Memory.** The sort payload of every atom lives with the prepared gear data: peak working set
  97 -> 179 MiB (1 Ninja), 273 -> 543 MiB (81 Ninjas), 1.5 -> 2.9 GiB (every Awakening/Nature). That is
  roughly twice Generate. It was not optimized (see Limits).

### Budget

`SortLimits` (separate from `SearchLimits`; exceeding it only means "not applied"): 2,000,000 states,
20,000,000 transitions, 40,000,000 candidate combinations, 2,000,000,000 dominance comparisons. Observed
maxima of the orders a person composes: 1.13 M states, 13 M transitions, 24 M candidates and 2.7e7
comparisons (so 1.5-1.8x of margin on the first three, 70x on comparisons). The comparison budget is
the one that protects the time: with the candidate count alone, the 5,000-entry frontier above ran for
498 s; with it the same order stops after 3.0e9 comparisons (about 13 s over Generate) and is reported
as not applied, and the heaviest order that is still exact (1.2e9 comparisons) costs 1.95x Generate.
The limit is 2e9 (about nine seconds of comparisons). It was set from these runs and not raised to hide
expensive cases.

## Tests

- Engine `ninja_generator_sort.rs`: every ranking is checked against the canonical evaluator (each
  Family's enumerated builds are evaluated one by one; Family value, identity value, Family listing and
  identity listing must equal the oracle's) for zero keys, Stat ASC/DESC (percentage and flat), a stat
  outside and inside the criteria, multi-key lexicographic orders, the Defense 50/100 vs 49/500 case,
  thresholds deciding validity, Physical/Strategy Defense, Highest/Lowest in every position and with
  opposite directions, Pareto frontiers, missing at the end in both directions and present zero,
  Awakening/Nature/opponent contexts, scope/source/relevance/ALL-ANY, reversed pools, key independence
  from Generate (relevance, validity), unsupported precision of a sort value (gear and baseline),
  exhausted sort budgets, identities Generate could not certify, the four-key limit and invalid orders.
  A deliberate mutation of the dominance relation is caught by these tests.
- Application `ninja_sort_sessions.rs`: zero keys, session keys, Generate identical with an order,
  profiles and concrete builds canonical, orders in both directions, Apply order over the frozen query
  and pools (Collection deleted afterwards), Reset, stale sessions, JSON contract.
- Frontend `NinjaGenerator.test.tsx`: no keys, composing without searching, Generate with keys, Apply
  over the frozen query (edited form ignored), Rust order respected, Reset, NOT_CERTIFIED, order not
  applied, ranked Families, canonical Profiles/Builds, four-key limit.
- Real desktop smoke `tools/ninja-sort-ui-smoke.mjs` (opt-in, real IPC).

## Limits and risks

- Applying an order costs about one Generate (it searches again); it cannot be cancelled (a transversal
  concern, deliberately not added here).
- The ranking holds the sort payload of every gear atom while the search lives, so memory grows (see
  Measurements).
- Frontiers can grow with flat stats ordered in opposite directions over the same members; the budget
  turns that into "not applied", never into a partial ranking.
- Profiles/Builds are not ranked, so "the best build of a Family" is not reachable from the UI.
  No "Open best" action exists; the ranked witness is not retained.
