# ADR-045 — Guided Discovery presents the Strategic Signals Engine; it scores nothing and stores nothing

Date: 2026-10-06. Status: accepted and committed (see
[docs/43](../43-guided-discovery-ui.md)).

## Context

The Strategic Signals Engine (ADR-044) derives Tanking / Damage / Control / Anti-Control profiles
with everything needed to explain them, but had no UI. Players who do not know every stat need a
simple way to ask "what serves Tanking + Anti-Control?" and to understand the answer, without
replacing the Library's Advanced filters or touching Collections.

## Decisions

1. **Presentation layer only.** `application::strategic_discovery` projects the engine's
   `QueryMatch` / `EntityProfile` into cards and an explanation (labels, recipients in words via the
   existing presenters). Bands, thresholds, AND, ordering, shapes, hybrids, coverage and carrier
   totals are the engine's; TypeScript only renders. Control defaults come from Rust options.
2. **One cached index per catalogue identity.** `src-tauri::strategic::StrategicState` keeps a
   `DiscoveryIndex` keyed by `pack@version+rN` from the shared active snapshot; runtime catalogue
   writes move the revision (`SharedSnapshot::write`) and the next command rebuilds it. No new
   persistence.
3. **Stage choice evaluates against MAX populations** (docs/42 §13): Base / Current / Max change the
   entity's signals, never the benchmark.
4. **Current = Saved Ninja Builds, only when they agree** (user decision). No owned roster exists, so
   no second source of truth is invented: ambiguous, missing or unavailable stages are reported and
   not evaluated (never a silent Max); sets have no Current.
5. **Two dimensions, two names.** Stage `Base | Current | Max` vs contribution tier
   `Guaranteed | Formation-aware | Potential` (engine `GUARANTEED | BASE | POTENTIAL`, default BASE).
6. **Kind is a single choice** with per-kind match counts; incompatible benchmarks are never mixed in
   one list.
7. **Counters, rare capabilities, unverified channels, conditional signals and not-evaluated text**
   are shown apart from the profile level, so the UI never implies exhaustiveness or turns a
   situational stat into a profile.
8. **Location**: a Guided Discovery entry at the top of the Library group, with links to and from
   the Library (Advanced filters) and Open in Library; no navigation restructure.

## Consequences

* New content or a catalogue write changes results by itself (one index rebuild per revision).
* Every query evaluates all entities to fill the kind counts (≈ 23 ms release / 110 ms debug on the
  current catalogue); revisit only if the catalogue grows by an order of magnitude.
* Current is limited to Ninjas with consistent Saved Ninja Builds until an owned roster exists.
