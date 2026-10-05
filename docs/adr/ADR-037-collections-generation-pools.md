# ADR-037 — Collections as persistent candidate sources and frozen search pools

Date: 2026-10-05. Status: accepted; Collections accepted and closed after manual validation.

## Context

Generators already consume explicit candidate pools and apply their own patterns, semantic criteria,
requirements and relevance. Users need reusable restrictions such as owned or CC candidates, both
to express real constraints and to reduce combinatorial work. Saved Loadouts represent concrete
configurations and cannot represent these reusable candidate sets.

## Decision

Collections belong to user data and store only stable catalogue identities. Equipment/Accessories
membership is a set plus all registered stages or exactly one stage. Ninja membership has no stage
policy. Names are unique per domain with exterior trim and NFC/lowercase/NFC comparison; accents
are significant. Multiple membership is allowed, duplicates within one Collection are prevented.

Candidate Source, persistent Collection, effective pool and generation criteria remain separate.
Application resolves All or one Collection per domain against the shared immutable snapshot, then
expands the allowed set stages into explicit selections before any combinatorial preparation. Engine
continues to receive explicit pools and full semantic definitions, without Collection IDs or persistence.
All continues to use the existing catalogue producer and does not require available user data.

Missing references are kept, reported and excluded from the effective pool until they resolve again.
Zero usable candidates yields `POOL_EMPTY`; a deleted source yields `NOT_FOUND`. There is no implicit
fallback. Ninja restrictions intersect Source, Role and optionally Manual; enabled empty Manual selects
nobody. Equipment and Accessories sources are independent of Ninja Source and existing criteria.

A search freezes its resolved candidates. Equipment/Accessories transport a compact pool of set IDs
and explicit allowed stages to later pages, variants and session reconstruction. Their session identity
includes that pool. Ninja stores the resolved query in its existing session and retains `SESSION_EXPIRED`
behavior. Editing/deleting a Collection is allowed during a search. No membership revision is needed
for correctness. Maximum resolves a current form source or accepts a frozen pool explicitly.

## Consequences

Collections add user migration 005 and their own repository/commands/UI; saved configuration formats
stay separate. Catalogue changes do not silently destroy persistent membership. Frozen searches
depend on the immutable running catalogue and are not persisted across restarts. Rebuilt Equipment/
Accessories pages may show generic frozen provenance; membership correctness does not depend on
the original Collection's name surviving.

V1 supports one Collection per domain and no boolean operations or piece inventory. Future source
expressions can resolve through application into the same explicit-pool contract. Existing solver
ordering, semantics, scopes and caps are unchanged. See [the implementation report](../35-collections-generation-pools.md)
for contracts and validation.
