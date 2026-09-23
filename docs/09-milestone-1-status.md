# 09 — Milestone 1 implementation and Windows environment

Date: 2026-09-21. Architecture/specification remains v0.4; content schema remains v0.3 and calculation-test schema v0.1. No domain or architecture decision was changed.

Follow-up: asset phase 2A and catalogue persistence Milestone 2 are now implemented; see [10 — Assets and persistence](10-assets-and-persistence.md). The report below records the Milestone 1 baseline and its 20 tests; the current workspace has four crates and 38 tests.

## Windows inspection and preparation

| Dependency | Initial state | Result |
| --- | --- | --- |
| Git | 2.35.1.windows.2 available | Reused; repository initialized in the specification directory |
| Rust/Cargo | Absent | Installed via official rustup; stable MSVC 1.98.1, rustfmt and clippy |
| C++ tools | Build Tools 2019 installer reports incomplete/cancelled installation | Existing MSVC 14.29.30133 (compiler 19.29.30148) and Windows SDK 10.0.19041.0 successfully compile and link Rust tests; reused |
| WebView2 | 153.0.4234.48 | Reused |
| Node/npm | Node 18.15.0 / npm 9.5.0 | Updated using official MSI to Node 24.21.0 LTS / npm 11.19.0 |
| winget | Unavailable | Not installed; official Rust/Node installers used |
| Python | 3.11.2 | Reused for reference evaluator; no new Python dependencies |

The first Node MSI attempt returned 1603 because replacing the system installation required Windows administrator elevation (MSI error 1730). The elevated retry succeeded with exit code 0. No reboot was requested. Open a new terminal to pick up Rust's PATH entry.

No mobile SDK, database, frontend framework, Tauri CLI, optimizer dependency or full Visual Studio IDE was installed. React/TypeScript/Tauri project dependencies belong to the subsequent vertical slice. Rust compilation proves the current native tools work for this core; a Tauri application build has not yet been attempted. If that future build detects missing C++ components, repair the existing installation then.

Official setup references: [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), [Rust installation](https://rust-lang.org/tools/install/), [Node.js downloads](https://nodejs.org/en/download).

## Workspace and responsibilities

- `crates/domain`: typed content variants, identifiers, roles/types/natures, separate equipment/accessory slots, actions, awakenings, actors, profile state and stat relationships. No filesystem access.
- `crates/engine`: reusable `evaluate_static` over `EvaluationContext`; awakening resolution; target filters; piece and set contributions; immunities; ledger; cap metadata; unresolved outcomes. No named-content branches.
- `crates/application`: JSON Schema validation, Serde loading and fixture orchestration; debug executable. No storage or UI rules.

Dependencies flow `domain <- engine <- application`; application also uses domain types. Runtime dependencies are Serde/serde_json and JSON Schema validation in application. JSON Schema remote/file resolution features are disabled. The bundled effect schema is also applied to nested skill, awakening and equipment effects because the existing root schema does not attach it everywhere. This strengthens loading without changing JSON contracts.

`Cargo.lock` and `rust-toolchain.toml` record dependency/toolchain versions. The engine takes already loaded domain objects; file paths and test assertions belong to application.

## Evaluation contract

- Awakenings apply in numeric AW order, with add/replace/remove groups. Unknown stages and invalid group operations fail explicitly. PATCH_SKILL payloads are preserved in `ResolvedNinja.pending_skill_patches`; skill modification is deferred as agreed.
- Profile nature remains separate from NinjaDefinition. Shodai's unknown combat type remains `None`; nature `NONE` remains a real enum value.
- Targets combine side, include-self, nature, role, combat type, character IDs, explicit group IDs and main-character flag. Dead/inactive actors do not emit or receive static contributions.
- Equipment and accessories remain separate. Loadouts must group pieces by owner and set; duplicate slots and incompatible known weapon types fail. Legacy equipment test input does not supply combat type, so its compatibility is explicitly reported as unresolved.
- Only one available bonus variant is selected for each threshold. `effective_stage` accepts an explicit stage order and tests BASE/R1/R2 mixed thresholds. `UNSPECIFIED` is not converted to BASE. The current fixture content contains only one snapshot of piece stats: requesting different-stage piece stats fails instead of extrapolating them. Full mixed-stage loadout evaluation needs actual per-stage content in a later data contract revision.
- Pair bonuses require both concrete slots within the same accessory set. Full-set bonuses require their piece threshold.
- Ledger entries retain definition, source actor, effect/piece, target, operation, value, stacking rule and cap policy. Multipliers remain ordered ledger entries and are never added into percentage buckets. Normal cap metadata is preserved without clamping contributions.
- `active_effect_ids` means present after content resolution, preserving the reference assertion semantics. `applied_effects` records effects that contributed; `inactive_effects` preserves scenario/no-target/inactive-source effects; `unresolved_effects` preserves unknown mechanics and their full source effect.
- Talent event counts retain the Python reference scope. Skill effects are separately preserved as `SKILL_SCENARIO`, without inflating those counts.
- Rankings, random choices, chance below 100%, scenario lifetimes/timing, unsupported extensions and nonempty conditions remain unresolved. Current deterministic nature/role conditions are expressed by target filters in the fixtures. There is no agreed JSON contract for other deterministic condition expressions yet; none is invented here.
- Known contributions survive unknown formulas. Final stats are null with `UNRESOLVED_FORMULA` or `FINAL_RESOLVER_DEFERRED`; no final HUD number or mixed-cap formula is fabricated.

The evaluator accepts arbitrary actor slices for testing and static calculation. Full formation/build editors and their persistent invariants are subsequent application work.

## Verification

Run from repository root:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p application -- data/tests/static/senju_full_set.json
python tools/reference_static_evaluator.py
```

20 Rust tests cover the five agreed fixtures, all reference totals/ledger contributions, lossless source-data loading, malformed nested effects, awakening errors, targeting including Nature::None, inactive sources, unsupported mechanics, flat/percentage/multiplier separation, cap metadata, unknown formulas, accessory pairs, duplicate slots, weapon compatibility and mixed-stage bonus selection. The Python reference still passes 5/5 cases.

The CLI writes the complete result as JSON to stdout and assertion status/errors to stderr. Its output can be redirected to a file without mixing status text into JSON. It exits nonzero for invalid content or failed assertions.

## Next work

The next work identified at Milestone 1 was catalogue/persistence integration followed by a minimal Tauri command -> application -> engine -> React path. Catalogue persistence is now complete, after asset phase 2A. The Tauri/React path remains deferred until requested. Preserve the existing JSON fixtures and rule boundaries during that work.
