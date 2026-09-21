# ADR-013 — Bootstrap the Rust core from JSON fixtures before SQLite/UI

Status: Accepted

## Context

Introducing Rust domain modelling, SQLite, Tauri and React simultaneously would make failures difficult to isolate.

## Decision

The first production milestone consumes the existing validated JSON fixtures directly. SQLite and the Tauri/React vertical slice are added after the Rust evaluator reproduces the agreed fixture expectations.

## Consequences

- faster feedback on domain/schema quality;
- fewer moving parts during the first implementation;
- JSON remains useful as the external game-data exchange format;
- persistence work begins from a tested engine rather than defining behaviour through database structure.
