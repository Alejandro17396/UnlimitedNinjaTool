# Start Here — Next Implementation Session

**Read [docs/CURRENT-STATE.md](docs/CURRENT-STATE.md) first.** It is the maintained handoff entry point. Milestone 4.1 is checkpointed but still awaits native user-context acceptance; a clean Git tree does not close it.

Milestones 1, 2A, 2, 3 and 4 have been implemented and checked on Windows. Start with `docs/13-milestone-4-1-status.md` and ADR-018, then `docs/12-milestone-4-status.md` and ADR-017 (ADR-016 documents the desktop foundation), then the architecture and assets/persistence documents. `docs/09-milestone-1-status.md` preserves the original core/environment report. Inspect `git status` before proceeding; milestone implementation and a closure commit are separate steps.

1. Open a new terminal so Rust and the updated Node.js are on PATH.
2. Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
3. Inspect a ledger with `cargo run -p application -- data/tests/static/senju_full_set.json`.
4. Review the documented boundaries: mixed-stage stat values, scenario conditions, PATCH_SKILL and final HUD formulas remain explicit limitations.
5. Import a local catalogue using `cargo run -p persistence -- import target/catalogue.sqlite data/catalogue.json`, list with `cargo run -p persistence -- list target/catalogue.sqlite`, and evaluate it using the commands in README.
6. Milestone 2A/2 was formally reviewed and validated for closure on 2026-09-23; its commit is the historical baseline before the vertical slice. Inspect the current branch and `git status` before new work.
7. Run the desktop with `npm ci` then `npm run tauri -- dev`. Validate the frontend with `npm test`, `npm run format:check` and `npm run build`; the status document explains the three real executable smoke tests.
8. Catalogue pack 0.2.0 records user-supplied original prose and eleven explicit local assets. Do not regenerate prose from effects or infer relationships from filenames. Keep the executable with its bundled assets directory. ADR-018 also permits the bounded startup repair of the exact shipped 0.1.0 catalogue, with a consistent backup. Check Technical runtime paths: Codex launches may see package-redirected AppData rather than the user’s normal database.
9. Continue only with the next requested scope. Thumbnails, asset management, user-profile persistence, builders and optimizers have not been started. Preserve Rust-only game logic and the read-only command boundary.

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
