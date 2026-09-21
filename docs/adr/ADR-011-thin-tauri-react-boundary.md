# ADR-011 — Keep Tauri commands thin and React presentation-oriented

Status: Accepted

## Context

Game logic in UI components would make rules hard to test and duplicate logic between manual builders and optimizers.

## Decision

React owns presentation and user interaction. Tauri commands adapt transport DTOs to Rust application services. Authoritative Unlimited Ninja mechanics live below that boundary in Rust.

## Consequences

- UI can be redesigned without rewriting game rules;
- engine tests do not require a browser/webview;
- frontend must request authoritative recalculation rather than reproduce rules locally.
