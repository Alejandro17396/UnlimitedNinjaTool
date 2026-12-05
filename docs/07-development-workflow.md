# 07 — Development Workflow v0.1

## 1. Working principle

The repository documentation and tests are the project source of truth. Chat history is useful context, but implementation decisions must be recoverable from the repository itself.

## 2. Change workflow

For a normal mechanics change:

1. Identify the game behaviour and evidence/source text.
2. Update the glossary/open questions if semantics are new or uncertain.
3. Add or adjust a fixture/test that expresses the expected behaviour.
4. Change the Rust domain/engine implementation.
5. Run the complete Rust test suite.
6. Update the JSON schema/docs if the data contract changed.
7. Add an ADR only when the decision is architectural and likely to matter later.

For a newly discovered game rule, prefer a regression test before the implementation fix.

### Desktop compatibility

Design desktop changes for **Windows x64** (WebView2) and **macOS 14 or later**
(WKWebView on Intel and Apple Silicon) from the start.

- Keep one Rust core, one React frontend, and shared SQLite migrations and
  catalogue formats. Put OS-specific integration in the Tauri adapter or the
  packaging tools.
- Use Tauri's resource and app-data resolvers and portable relative paths.
  Keep bundled resources read-only and store writable data in the user profile.
  Check new native dependencies for both macOS architectures and Windows x64.
- When a change affects the UI, IPC, or local media, review the WebView2 and
  WKWebView behavior, including the CSP and resource URLs. Exercise the affected
  paths in both environments when available and record any checks still pending.
- Use [Desktop builds](../.github/workflows/desktop-builds.yml) to verify changes
  to native integration or packaging. For a distribution, verify the Windows ZIP
  and the universal DMG with a clean profile. Check that the full catalogue and
  media load, and that data persists after reopening. Verify the same DMG on
  Intel and Apple Silicon.

## 3. No hard-coded named-content mechanics

Forbidden pattern in the engine:

```text
if ninja == "Shodai Hokage" { ... }
```

Named objects belong in data. New mechanics belong in reusable domain operations.

A named fixture in a test is fine because it demonstrates real content.

## 4. Source preservation

Game content should preserve original/source text where practical alongside structured interpretation.

Reason: the wiki/Discord wording can be inconsistent and interpretations may need correction later.

## 5. Formatting and linting

Rust implementation should use standard tooling from the beginning:

```text
cargo fmt
cargo clippy
cargo test
```

Use the same commands locally and in CI. The desktop workflow adds packaging
and native launch checks.

## 6. Git workflow

Start simple:

- `main` should remain buildable/testable;
- use short-lived feature branches for substantial changes;
- commit coherent changes rather than giant mixed commits;
- do not commit generated build directories (`target/`, frontend build output, etc.);
- tag meaningful schema/spec milestones when useful.

No complex branching model is needed for a one-person project.

## 7. Versioning documents and data

Keep separate versions for:

- application release;
- game-data pack;
- schema version.

They are not the same concept.

A game-data update should normally not require an application release unless it introduces an unsupported mechanic or schema change.

## 8. Definition of done for Milestone 1

- clean Rust build;
- `cargo fmt --check` succeeds;
- `cargo clippy` has no unresolved important warnings;
- all Rust tests pass;
- current fixtures deserialize;
- reference test expectations are reproduced;
- debug CLI can print an auditable ledger;
- architecture/docs reflect any important changes discovered during implementation.

## 9. Permanent handoff entry point

Maintain [CURRENT-STATE.md](CURRENT-STATE.md) at every milestone/handoff: current phase, delivered capabilities, known limits/issues, next authorized work, dated validation and commit anchors. Link to detailed reports and ADRs rather than copying them. Keep README and START-HERE pointing to it. Record pending acceptance explicitly; an implementation checkpoint or clean tree does not constitute milestone closure.
