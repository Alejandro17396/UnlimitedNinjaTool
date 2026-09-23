# Start Here — Next Implementation Session

Milestone 1, asset phase 2A and catalogue persistence Milestone 2 have been implemented and checked on Windows. Start with `docs/10-assets-and-persistence.md`, ADR-014 and ADR-015, then `docs/06-application-architecture.md`. `docs/09-milestone-1-status.md` preserves the original core/environment report.

1. Open a new terminal so Rust and the updated Node.js are on PATH.
2. Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
3. Inspect a ledger with `cargo run -p application -- data/tests/static/senju_full_set.json`.
4. Review the documented boundaries: mixed-stage stat values, scenario conditions, PATCH_SKILL and final HUD formulas remain explicit limitations.
5. Import a local catalogue using `cargo run -p persistence -- import target/catalogue.sqlite data/catalogue.json`, list with `cargo run -p persistence -- list target/catalogue.sqlite`, and evaluate it using the commands in README.
6. Milestone 2A/2 was formally reviewed and validated for closure on 2026-09-23. Start from its closure commit; inspect `git status` before new work.
7. Continue only with the next requested scope. Tauri/React, thumbnails, asset management, user-profile persistence and optimizers have not been started.

## Original bootstrap checklist (completed for current fixtures)

Goal: begin **Milestone 1 — Rust Core** without touching meaningful UI yet.

1. Read `docs/06-application-architecture.md`.
2. Follow `docs/08-windows-bootstrap-checklist.md` to inspect/install prerequisites.
3. Initialize Git/project directory if needed.
4. Create Rust workspace and `domain`, `engine`, `application` crates.
5. Copy/use the existing `data/`, `schemas/` and `docs/` from this package.
6. Implement deserialization of the five current fixtures.
7. Port current fixture expectations to Rust tests.
8. Implement only enough static/awakening resolution to make those tests pass correctly.
9. Run `cargo fmt --check`, `cargo clippy --workspace --all-targets`, and `cargo test --workspace`.
10. Only after this milestone is stable, add SQLite/Tauri/React vertical-slice work.

Important: do not install mobile SDKs and do not build the optimizer yet.
