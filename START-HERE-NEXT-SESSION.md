# Start Here — Next Implementation Session

**Read [docs/CURRENT-STATE.md](docs/CURRENT-STATE.md) first, starting with its "Handoff summary".** It is the maintained handoff entry point.

State at handoff (2026-09-30):

- **M5E — Saved Equipment & Accessory Loadouts is accepted and formally closed (2026-09-30)**, commit `feat(builder): close M5E saved Equipment and Accessory loadouts`; the working tree is clean after it. The next planned milestone is **M6 — Ninja Builder**: it is NOT started, so wait for the user's go-ahead and objective. It persists the builders' drafts as user data in a separate `user-data.sqlite` (own migrations, connection and repository; no foreign keys to the catalogue; pack stays 0.6.0). Read [docs/22-milestone-5e-status.md](docs/22-milestone-5e-status.md) and [ADR-027](docs/adr/ADR-027-saved-loadouts-and-user-data.md) first. Reusable by a future Ninja Builder through `application::saved_loadouts` (list/search/get/validate/apply, copy on apply). Recorded future direction, not implemented: in the Ninja Builder, Equipment and Accessories will be alternative tabs, and switching tabs never discards the other configuration. Test only through the debug executable and its isolated data directory (`npm run test:desktop`); never open the user's real profile, which now also contains `user-data.sqlite` once the app has run.

State before M5E (2026-09-29):

- **Pack 0.6.0 is accepted and closed (2026-09-29)**, commit `feat(catalogue): close pack 0.6.0 with Jigen, Normal Attack and real assets`. It added Otsutsuki Jigen, the structured Normal Attack concept (`NinjaDefinition.normal_attack`), Nezuko/Shodai Stats Card data, the Control/Reflect resistance normalization, DoT `basis`/`timing`, 57 approved images (68 registered assets), the Senju WebP correction and the permanent asset integrity test. Read [docs/20-pack-0-6-0-status.md](docs/20-pack-0-6-0-status.md) and [ADR-025](docs/adr/ADR-025-normal-attack-resistance-stats-dot-contract-and-pack-0-6-0.md) first; The working tree is clean after the closure commit. **M5D — Semantic Filters for Equipment and Accessories is accepted and formally closed (2026-09-30)**, commit `feat(builder): close M5D semantic filters for Equipment and Accessories`. The working tree is clean after it. Nothing after M5D has started or been decided: wait for the user's go-ahead and objective.

- Milestones up to and including 4.1, 5A, **5B (Equipment Builder)** and **5C (Accessory Builder)** are formally closed. Izanami Accessories BASE/R1, typed `ChanceScope` (`PER_ACTIVATION` / `PER_TARGET`) and reference **pack 0.5.0** are accepted and committed (`caba37d`); they are not a milestone.
- **M5C — Manual Accessory Builder is accepted and formally closed (2026-09-29)**, commit `feat(builder): close M5C manual Accessory Builder`. Nothing after it has started: do not begin the next roadmap phase (advanced semantic filters, saved combinations, Ninja Builder, build combination/optimization) without the user's go-ahead and objective. Details: [docs/18-milestone-5c-status.md](docs/18-milestone-5c-status.md) and [ADR-023](docs/adr/ADR-023-manual-accessory-builder.md).
- **M5C.1 — Contextual Builder Previews is accepted and formally closed (2026-09-29)**, commit `feat(builder): close M5C.1 contextual builder previews` (see [docs/19-milestone-5c1-status.md](docs/19-milestone-5c1-status.md) and [ADR-024](docs/adr/ADR-024-contextual-builder-previews.md)). A possible future Equipment refinement (Set preview / Build preview switch) is recorded there and is not started. M5D (semantic filters) was then accepted and closed; nothing after it has started.
- The image batch is part of pack 0.6.0 (see "Assets workflow" in CURRENT-STATE). Read [docs/21-milestone-5d-status.md](docs/21-milestone-5d-status.md) and [ADR-026](docs/adr/ADR-026-semantic-filters.md) for M5D (semantic filters over existing sets: not an optimizer, static numeric bonus contributions only, drawer with draft/applied state, Accessory filter groups with pair projection, six read-only builder commands). Ideas recorded for later, each only when the user authorizes it: persistence of manual combinations, Ninja Builder, later combination/optimization of builds.
- Read next: the M5C report and ADR-023, then [ADR-022](docs/adr/ADR-022-typed-chance-scope-and-izanami-accessories.md) and [docs/17-izanami-accessories-status.md](docs/17-izanami-accessories-status.md), then the M5B report and ADR-021 (the builder pattern M5C should reuse).

Milestones 1, 2A, 2, 3 and 4 have been implemented and checked on Windows. Start with `docs/15-milestone-5a-status.md` and ADR-020, then `docs/14-catalogue-refinement-status.md` and ADR-019, then `docs/13-milestone-4-1-status.md` and ADR-018, then `docs/12-milestone-4-status.md` and ADR-017 (ADR-016 documents the desktop foundation), then the architecture and assets/persistence documents. `docs/09-milestone-1-status.md` preserves the original core/environment report. Inspect `git status` before proceeding; milestone implementation and a closure commit are separate steps.

1. Open a new terminal so Rust and the updated Node.js are on PATH.
2. Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
3. Inspect a ledger with `cargo run -p application -- data/tests/static/senju_full_set.json`.
4. Review the documented boundaries: unrecorded stage stats, scenario conditions, PATCH_SKILL and final HUD formulas remain explicit limitations.
5. Import a local catalogue using `cargo run -p persistence -- import target/catalogue.sqlite data/catalogue.json`, list with `cargo run -p persistence -- list target/catalogue.sqlite`, and evaluate it using the commands in README.
6. Milestone 2A/2 was formally reviewed and validated for closure on 2026-09-23; its commit is the historical baseline before the vertical slice. Inspect the current branch and `git status` before new work.
7. Run the desktop with `npm ci` then `npm run tauri -- dev`. Validate the frontend with `npm test`, `npm run format:check` and `npm run build`; four real executable smoke tests exist (rebuild the debug executable before `npm run test:desktop`).
8. Catalogue pack 0.6.0 contains eleven definitions, typed damage/status/chance-scope contracts and separate source/display/editorial text (Izanami Equipment BASE/R1/R2, Iron Will BASE/R2, Radiance/Guren BASE, Izanami Accessories BASE/R1, Jigen with a normal attack). 68 explicit local assets. Do not regenerate prose from effects or infer relationships from filenames. Keep the executable with its bundled assets directory. ADR-018/019/020/022 also permit bounded startup upgrades of exact archived 0.1.0-0.5.0 catalogues to 0.6.0, with a consistent backup (opening the release with the real profile upgrades the user database). Check Technical runtime paths: Codex launches may see package-redirected AppData rather than the user’s normal database.
9. Continue only with the next requested scope. Thumbnails, asset management, user-profile persistence, the Accessory/Ninja/Formation builders and optimizers have not been started. Preserve Rust-only game logic and the read-only command boundary.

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
