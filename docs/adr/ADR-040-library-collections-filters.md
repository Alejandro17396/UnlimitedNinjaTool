# ADR-040 — Library and Collection pickers reuse the Builders' semantic filters; a filter never belongs to a Collection

Date: 2026-10-06. Status: accepted and closed 2026-10-06 (see
[docs/38](../38-library-collections-filters.md)).

## Context

The only filters of the side Library were a name search. Semantic filters existed for Equipment and
Accessory sets (ADR-026), and for Ninjas in the Selector (ADR-030), but only inside Builders. Collections
(ADR-037) are explicit lists of members; their picker only had a name search.

## Decisions

1. **One semantics.** Library and Collection pickers use the same Rust queries and the same wire types as
   the Builders and the Selector. No engine change, no parallel semantics, no new "presence" comparator:
   **Provides** is a UI shortcut for `> 0` (`< 0` for enemies).
2. **A thin frontend layer**, `useLibraryFilter`, composes the existing hooks behind an id-based
   interface (`allows(id)`). The unit is the Ninja id or the SET id. Accessory groups are united (a set
   is listed when any group matches), as in the Builder.
3. **A filter decides what is listed, never what a Collection is.** Members are not filtered, the stage
   a filter matched is information only and never fills a stage policy, and the Collection stores no
   filter.
4. **Application state, not persistence.** Applied queries live in `App` for the session (Library and
   Collection pickers separately, per domain). Nothing is written to SQLite; no migration.
5. **Ninja editor as a drawer** in these lists (the Selector keeps its inline section); Role and Combat
   type are simple facets over the typed codes.
6. **Shared snapshot.** The filter commands evaluate on `SharedSnapshot`; the options of Equipment and
   Accessory filters get their own commands so the Library does not load the builders' pieces.
7. **A future preset is a query.** The applied state is plain serializable query data, so semantic
   presets (Tank, DPS…) can later be `apply(query)` without changing this layer. None is implemented.
