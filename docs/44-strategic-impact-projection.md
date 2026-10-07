# 44 — Strategic impact projection, Phase A

Date: 2026-10-07. Status: **accepted by the user, closed and committed**.
Subsequent integration: [Phase B B1/B2](45-strategic-impact-evidence.md) uses this unchanged
projection for Why? evidence only; search remains legacy. That delivery is intermediate and
is functionally accepted, not Phase B completion.
Closure commit: `feat(strategy): add strategic impact projection` (resolve its hash with Git).
Base: `087135d04df4f88c4847a0525dfd3695603e3852`. Decision:
[ADR-046](adr/ADR-046-strategic-impact-projection.md). Evidence:
[second simulation](reports/2026-10-07-simulacion-capas-mecanicas.md), its [reproducible JSON](reports/2026-10-07-simulacion-capas-mecanicas.json),
[previous audit](reports/2026-10-06-auditoria-discovery-adicional.md) and its [JSON evidence](reports/2026-10-06-auditoria-discovery-adicional.json), [docs/42](42-strategic-signals-engine.md)
and [docs/43](43-guided-discovery-ui.md). These diagnostic reports remain historical evidence.

## Purpose and boundary

`engine::strategic::impact` is a parallel, typed, unbanded projection of existing `SignalAtom`s
onto a beneficiary and an optional fixed opponent. It calculates mechanics, applicability and
evidence. The original Strategic Signals Engine still owns all production populations, bands,
thresholds, breadth, hybrids, queries and Guided Discovery results. This milestone adds no UI,
Tauri commands, persistence, catalogue changes, dependencies or formation search.

`Self` means the source Ninja. `Allies` means **one distinct, supplied friendly Actor**; it does
not promise every ally receives the effect. The caller supplies its actual role, gender, group,
identity and other selector metadata. The existing `target_candidates` resolver checks these
attributes. A receiver identical to the source, on another team, inactive or dead is rejected.
The source is the canonical active player Ninja produced by `ninja_actor`.

There is no new `Any` projection. Current `All`/Carrier/Enabler/Suppressor remain on the old
scorer. `ImpactDiscoveryIndex::legacy_ninja_query` provides explicit compatibility, optionally
restricting source role after the original query has scored and ranked its results.

## Public engine API

```rust
let projector = NinjaImpactProjector::new(definition, entity_signals, stats)?;
let projection = projector.project(&ImpactRequest {
    recipient: ImpactRecipient::SelfOnly,
    nature: ImpactNaturePolicy::BestCompatible,
    opponent: None,
    tier: Tier::Base,
})?;
let cc = projection.best_for(ImpactMetric::AntiControl);
// cc.value = 70 for Moon's Eye; cc.natures = Fire, Earth, Thunder.
// cc.context_indices identify the full contexts and original parts proving the value.
```

`project_with_coverage(request, strategic_index)` additionally reuses the existing certified
single-counter catalogue coverage calculation. `project` works without that optional inventory.
Preparation validates Ninja identity and one resolved stage, clones the existing atoms once,
resolves source metadata and certifies applicable CC suppression through `defensive`.

Requests and policies deserialize into closed tagged types. `ImpactRecipient::Ally { actor }`
is the Allies request. Results serialize as `StrategicImpactProjection`, containing entity,
stage, source role, recipient kind, Nature policy, tier and `Vec<ContextImpact>`.

Every `ContextImpact` contains the actual recipient and opponent, mitigation, amplification,
Anti-Control, Survivability, the ATK/DEF vector, robustness and excluded atoms with typed reasons.
Each numeric part retains the **full original atom**: signed value/operation, provenance,
selector, scope, availability, cap policy and channel. No second extraction or NLP inference
creates missing signals.

## Real context versus discovery hypothesis

`Fixed { nature }` evaluates exactly one explicitly chosen Nature, including unassigned `None`.
For Allies the explicit policy supplies the receiver's Nature; other actor attributes stay fixed.
Use the actor's real Nature when requesting a real formation context.

`BestCompatible` produces six independent contexts: None, Fire, Water, Earth, Wind, Thunder.
Only the recipient's Nature varies. `best_for(metric)` finds the maximum **of that one metric**,
returning all tied Nature choices and witness indices. It never unions effects from exclusive
Natures. Two metrics' separate maxima are not evidence that both occur in one build; inspect
or predicate-test a complete `ContextImpact` for a multi-metric question.

An opponent is either a supplied fixed enemy Actor or absent. Absence admits universal enemy
selectors only; qualified Nature/role/gender/group/character/main/combat selectors remain
`OpponentContextRequired`. No convenient rival is guessed. With an opponent, every suppression
in a composite must apply to that same opponent. Sakon & Ukon's Fire attack reduction and Wind
control reduction therefore never coexist against a single rival.

This is kit contribution to one receiver, not a full formation evaluation. No four-member
search or catalogued-receiver enumeration occurs in the engine projection.

## Availability, selectors and operations

The requested legacy tier first determines admission. Only simultaneous STATIC and FORMATION
atoms can enter the numeric/vector/robustness result; CONDITIONAL and EVENT atoms remain excluded
even for Potential. Formation signals require the actual compatible receiver and, where needed,
opponent. Main-character membership is never assumed.

Only deterministic `ALL` selectors with supported metadata are accepted. Random/ranked/quantity
selectors, conditions, chances, unresolved selection/stacking extensions and unsupported source
units are retained as exclusions. Existing selection rules govern Nature, role, gender, group,
character ID, main character and combat type. `include_self` permits candidacy; it does not
bypass another qualifier.

Composites use additive percent-point atoms only. Signed extraction already represents
`ReducePercentPoints` negatively; it is not negated twice. Friendly penalties and enemy buffs
reduce the nominal result. Duplicate provenance (including source unit instance, effect,
action, via-status and signal identity) is counted once. Distinct real clauses remain distinct.
Flat ATK/DEF changes are retained in the vector with their units. Multipliers and operations
without a certified interpretation remain excluded rather than being converted to points.

## Mechanical layers

| Result | Compatible nominal components |
|---|---|
| Defensive DR/AIR | received AIR + applicable Enemy Damage Rate suppression |
| Offensive DR/AIR | received Damage Rate + applicable Enemy AIR suppression |
| Defensive Final Damage | received FDR + applicable Enemy Final Damage Increase suppression |
| Offensive Final Damage | received Final Damage Increase + applicable Enemy FDR suppression |
| Defensive Anti-Control | received CC Resistance + certified applicable Enemy Control Rate suppression |
| Survivability | received literal HP percent-point changes, including debits |

DR/AIR and Final Damage describe the **Direct** channel only. DoT, Pierce and Reflect are not
inferred from these nominal values. A value such as `70 = 40 AIR + 30 Enemy DR suppression` is
a shift in the applicable mechanical segment, **not 70% final damage avoided**. Other factors,
absolute stats, initial enemy values and battle rules still matter.

Parts expose known `StatFloorZero` and `CatalogueCap` restrictions, including the original cap
policy. A full enemy suppression requires enough initial enemy stat; catalogue caps require
the receiver's full baseline/build. The projection does not clamp a kit-only number or assume
an absolute baseline. No floor is invented for a final differential. These restrictions limit
the interpretation of the nominal number, rather than falsely certifying realized damage.

The current catalogue has an offensive Enemy FDR counterpart but no structured defensive
Enemy Final Damage Increase counterpart. The latter remains zero/absent; no counterpart is
invented. Synthetic tests cover its supported additive interpretation.

CC suppression must be certified by `defensive::control_rate_reduction` and satisfy that
engine's `opponent_is_covered` restriction. Its stricter limitations (for example group-specific
CC suppression) stay explicit. The general CC success formula/cap remains unresolved and is
tagged on CC parts. **Offensive Control Rate + Enemy CC Resistance is not composed.**

### ATK/DEF vector

`attack_defense.components` retains Attack/Physical Defense/Strategy Defense reinforcement,
enemy Attack/Defense changes, Weaken Enemy Attack and Ignore Defense. It has **no total and no
band**. Orochimaru's physical DEF +50 and enemy ATK -35 are two components, never 85. Resistance
to Ignore Defense is associated robustness. Absolute stats and complete Ignore/Resist rules
would be needed before producing a single mechanical magnitude. The simulation's ATK/DEF band
proxy is deliberately not production mechanics.

### Survivability

HP lives only in `survivability.hp`, never mitigation. Literal own and compatible aura HP are
combined with penalties and original provenance. Power is not silently converted into HP.
Jugo's HP140 and Jigen's HP105 do not imply a higher DR/AIR or Final Damage result. There is no
eHP, survival duration or guaranteed survival calculation.

### Robustness and channels

Robustness is a list of independent original atoms, with value, scope and selector preserved:
RID → ATK/DEF; attack reduction resistance → offensive Attack; Pierce/Reflect resistance → their
separate channels; CC immunity → categorical Anti-Control; specific CC/debuff immunity → their
specific capability; protection bypass/anti-sustain/anti-aid → the corresponding offensive family.
Defense Shield Resistance is **offensive shield bypass**, not a defensive reinforcement.

Only existing certified RID-versus-Ignore and shield-bypass-versus-shields catalogue coverage is
attached. Unknown coverage is `None`. This inventory reference is not battle coverage against
the fixed rival and independent counters are never summed. Counters cannot lift any numeric
mitigation value or band; this layer creates no bands at all.

## Application API and role context

`application::strategic_impact::ImpactDiscoveryIndex` prepares projectors from the active snapshot
and an `Arc<StrategicIndex>`. `build(snapshot, stage)` builds the legacy index; `from_scorer`
shares an existing one. Its contract requires that scorer to come from the **same snapshot**;
unknown/archived sources are rejected. Caller-owned caches must rebuild on identity/revision
or stage policy changes. This new index is not wired into current Guided Discovery.

`project(id, request)` resolves one Ninja. `discover(ImpactDiscoveryRequest)` resolves all active
Ninjas against that one beneficiary/context; role filter All/Vanguard/Assaulter/Supporter only
restricts output. It does not change global scorer bands or secondary denominators.

Each of the six additive metrics gets a `RoleImpactPosition`: source role, raw value,
`rank_first`, `rank_last` for ties, `total_candidates`, `raw_midrank_percentile` in [0,1].
The cohort includes **zero contributors**, compares the same request/stage policy, and uses
each metric's coherent best value if BestCompatible was requested. It is not a normalized
role band. Percentile = (strictly below + half of tied) / cohort size. Madara CC70 is #1 / 38
Supports; a fixed allied Neji removes Neji himself as a source, giving 80 comparable Ninjas
and 37 Supports. Selectors qualifying a narrower ally population do not create a new benchmark.

The application pass computes all roles before filtering, then raw positions (quadratic in
source count, six metrics; current catalogue 81). This is a transparent small-catalogue ranking,
not a combinatorial formation algorithm. The engine cost per source is six atom/selector passes
plus evidence copying. Release/debug timings and reproduction commands are in the closure report.

## Future Self AND Allies

`self_projection.self_and_allies(&allies_projection, self_predicate, ally_predicate)` returns
witness pairs. It checks Self/Allies kinds, same source/stage/tier/role and **same entire opponent
context**, then evaluates each predicate on one complete result. Distinct receivers can have
different Natures. At most 6 × 6 existing context pairs are inspected, no signal mixing, third
band or generated formation. Future `at least X in Self AND at least X in Allies` belongs here
after Phase B defines independently validated bands and the allied receiver UI/context.

## Open limitations and validation

Kit-only nominal sums do not execute floors/caps against unknown absolute build values. General
CC success, offensive Control equivalence, eHP, full Ignore/Resist interaction, channel-specific
damage and conditional/event timelines remain open. Unknown/ranked selectors and multipliers
remain evidence, not estimates. Allies is one supplied receiver, not a quantified team property.
Separate best-for-metric values must never be merged into a claimed single build.

Tests: `strategic_impact` synthetic invariants in engine; `strategic_impact_catalogue` real
catalogue fixtures and opt-in timings; application `strategic_impact` tests preserve old results,
role positions and active-snapshot boundaries. The all-catalogue regression checks direct
CC/HP/AIR against existing Carrier totals for 81 Ninjas × 6 Natures and unchanged old profiles.
See [implementation closure](reports/2026-10-07-fase-a-proyeccion-estrategica.md) for exact results.
