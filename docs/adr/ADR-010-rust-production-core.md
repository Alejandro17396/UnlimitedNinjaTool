# ADR-010 — Use Rust for the production domain and calculation core

Status: Accepted

## Context

The application needs a long-lived rule/evaluation core and is expected to gain combinatorial optimizers later. The desktop shell is Tauri, which already uses Rust. TypeScript familiarity is not strong enough to justify a second production implementation or a later engine migration.

## Decision

Implement domain, evaluation engine, application services and future optimizers in Rust. React/TypeScript remains primarily a presentation layer.

## Consequences

- one native language for Tauri backend and engine;
- no planned TypeScript-to-Rust optimizer migration;
- strong domain modelling and exhaustive enums are available;
- Rust learning cost is accepted;
- core can be tested without the UI.
