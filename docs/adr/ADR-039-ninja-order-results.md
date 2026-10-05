# ADR-039 — Ninja Order Results rank identities and Build Families exactly; they never decide validity

Date: 2026-10-05. Status: accepted and closed 2026-10-06 (see
[docs/37](../37-ninja-order-results.md)).

## Context

The Ninja Generator can represent ~10^26 builds, so a stat order over its results cannot be a table
sort: nothing may materialize, enumerate or send them to React. Equipment and Accessory Order Results
(ADR-038) put the sort values in the solver's dimensions, which splits profiles and multiplies states.
That is not an option here, and Ninja Maximum (which ignores thresholds) answers a different question.

## Decisions

1. **Order Results rank two levels exactly: Ninja identities and Build Families.** Combined Profiles and
   Concrete Builds keep their canonical navigation and order (their ordering is a separate top-k
   milestone). The UI says so whenever an order is applied.
2. **The value of an identity or a Family is the lexicographically best sort vector that ONE build valid
   for the applied Generate reaches**, over every context (Awakening, Nature, opponent) of the identity.
   A build outside Generate's valid set never scores. Independent per-key maxima are never combined.
3. **The sort values are a payload, not dimensions.** Gear atoms carry the values the keys read beside
   (never inside) the vectors that decide validity, so `fold`, coverage, bounds, relevance, profiles,
   counts and unranking are byte-for-byte the default ones. Relevance reads only the criteria.
4. **Exactness comes from an ordered group.** Lexicographic order on integer vectors is translation
   invariant, so a dynamic program over the gear sets that keeps the best vector per state is exact, and
   a Family (a rectangle of valid pairs) is ranked by combining the two sides' frontiers without
   enumerating pairs. Presence is not additive, so presence flags travel with each candidate and only
   candidates with equal flags dominate each other: absent is never zero and goes last in both
   directions.
5. **`Defense Highest/Lowest` keep the Equipment/Accessory meaning** (`max/min` of Physical and
   Strategy Defense; no `Defense = Physical + Strategy`). They are not additive, so a state keeps the
   Pareto frontier of its candidates under an exact dominance relation (leading stat keys are a plain
   lexicographic chain, the middle is compared per component in each key's direction, the trailing stat
   keys are a chain again). A coordinate asked in opposite directions is never pruned.
6. **The ranking has its own budget and its own failures, separate from Generate's.** A ranking that
   exceeds its budget or reads a value off the Ninja 1/64 grid is NOT applied (no partial ranking, no
   bound): the listing keeps the default order and says why. A context Generate could not certify, or a
   baseline the order cannot project exactly, leaves its identity (or Family) `NOT_CERTIFIED` for the
   order: listed after every exactly ranked one, in the default order, never shown as `Exact`. A failure
   of the ranking never invalidates Generate.
7. **Apply order searches again over the session's frozen explicit query and pools** (the catalogue
   snapshot the session was built from): no Collection is read again and the edited form is not used.
   The order is part of the session key only when keys exist; zero keys is the previous key and request.
8. **No cancellation and no "Open best" action** in this milestone (both were deliberately deferred).
   `MAX_SORT_KEYS = 4`, as in Equipment and Accessories.

## Consequences

Applying an order costs about one Generate (measured 1.0–1.2× over the same query). Sessions are
replaced by Apply, so profiles and concrete pages are asked again. Ranking an identity whose Generate
was not certified is impossible and says so. The witness of a ranked value is not retained: exactness is
proven against complete enumeration through the canonical evaluator in the test suite.
