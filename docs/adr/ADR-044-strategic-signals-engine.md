# ADR-044 — Strategic profiles are derived from signal atoms against catalogue-relative populations; nothing is stored

Date: 2026-10-06. Status: accepted and closed 2026-10-06 (see
[docs/42](../42-strategic-signals-engine.md)).

## Context

Guided Discovery needs to say which Ninjas, Equipment and Accessories are strong at Tanking,
Damage, Control or Anti-Control, explain why, and keep being right when content is added. The
analysis (`C:\IA\STRATEGIC-PROFILES-ANALYSIS.md`, revision 9) showed that the catalogue supports
Tanking, Damage and Anti-Control, and Control only as enablement; that distributions are discrete
with massive ties (MAD = 0); that template stats and situational counters mislead naive scoring
(Reflect Resistance 170 once made Armored Jiraiya an "exceptional tank"); and that many mechanical
questions are open.

## Decisions

1. **Domain layer first, no UI**: `engine::strategic` (pure, deterministic) + thin
   `application::strategic_profiles` use cases. No Tauri command, frontend, persistence or catalogue
   change in this milestone.
2. **No membership is stored.** The unit is the `SignalAtom` (one action × one selector, with
   unit, stage, signal, axis, direction, value, complete recipients, availability, channels,
   provenance); profiles are recomputed from atoms and populations every time.
3. **Reuse the engine's rules**: `resolve_ninja` for stages, `static_blocker` for availability,
   `target_candidates` for the carrier lens, `choose_bonus` / `select_pair_bonus` /
   `select_full_bonus` for gear units. Classification tables map vocabulary, never entities.
4. **Four profiles; Control v1 = CC enablement** (Control Rate, enemy CC Resistance reductions).
   CC application is a capability; negative utilities (Painful Will, Heal Forbid, Forbid Fury,
   Weakened State's prevention) are out of Control. Tempo is secondary (normalized, no profile).
5. **Situational counters are apart** from the core score and get coverage only where the
   arithmetic is confirmed point for point (RID vs Ignore Defense, Defense Shield resistance vs
   shields).
6. **Compatible populations**: kind × unit × axis × stat family × operation × scope class
   (+ qualification class: category / identity / extension) × availability. Never divided by team
   size; single-target selections keep their own population and selector.
7. **Normalization**: rare capability (n ≤ 3, no percentile) → template (mode share ≥ 60 % or
   prevalence ≥ 80 % of the universe: score the excess) → mid-rank ECDF shrunk with n0 = 3 →
   band = min(percentile band, ratio-to-median band) with a Tukey-outlier exception for
   Exceptional. **The median value is never High** (user decision): the ratio band reaches High
   only with `ratio > 1.0`, so a value equal to its population's median is at most Moderate however
   its ties rank it (this removed 33 High bands and brought hybrids from 71 to 50). All thresholds in `StrategicConfig` / `NormalizationConfig` / `BandThresholds`.
8. **Peak-dominated profiles**: breadth lifts one band at most (≥ 4 core axes High+); shape
   (specialist / dual / generalist / peak) and hybrids (≥ 2 profiles High+) are derived.
9. **Availability tiers** Guaranteed / Base (default, formation-qualified included and labelled) /
   Potential (conditional and event at nominal magnitude, never summed into static values);
   text-only content is reported, never invented.
10. **Discovery at MAX**; any stage of one entity can be evaluated against the discovery
    populations. Equipment 2/4/6 cumulative and Accessory pair / full set are separate benchmarks.
11. **Explainability is part of the result**: every contribution keeps its atoms, variants,
    population, n, percentiles, ratio, template, partial bands; profiles keep axes, shape, rare
    capabilities, counters, channels, capabilities, penalties and not-evaluated text.
12. **Multi-profile queries** are AND with a configurable minimum band (`DEFAULT_QUERY_MIN_BAND`
    = Moderate), ordered by bottleneck, sum, peak. This filter is independent of the **hybrid
    label** threshold (`DEFAULT_HYBRID_MIN_BAND` = High).
13. **Effective carrier totals are derived, not populations**: what the unit itself receives is
    added per exact stat + operation + cap policy after normalization, only for static atoms of one
    coexistence context (Ninja talent in force; largest Equipment unit; Accessory pairs + full set)
    and one Nature at a time (each atom records its `CarrierReach` from `target_candidates`).
    Parts keep their own populations and bands; totals are unbanded. They equal the engine's
    `evaluate_static` ledger for the Ninja itself (tested on every Ninja × Nature).

## Consequences

* New content changes populations and therefore other entities' bands; tests assert semantics on
  real data, not frozen bands, and pin the arithmetic on synthetic populations.
* Open mechanical questions stay open: no inter-axis weights, no shield/penetration/floor
  formulas, unknown channel effects are reported as unverified.
* Deviations from the analysis (qualification classes, raw-value magnitude guard for templates,
  counters for anti-sustain/anti-aid/specific CC resistance, unscored event hits, the Guaranteed
  tier) are listed in docs/42 §17.
