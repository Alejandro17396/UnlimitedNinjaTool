# ADR-012 — Access SQLite through Rust repositories

Status: Accepted

## Context

Direct database access from the frontend would couple UI code to storage schema and migrations.

## Decision

SQLite access is implemented behind Rust repository interfaces. React/Tauri consumers use application-level operations rather than SQL.

## Consequences

- storage schema can evolve independently from UI;
- in-memory repositories can be used for tests;
- game-data and user-data concerns can be kept logically separate;
- SQLite integration is deferred until the Rust core fixture milestone is stable.
