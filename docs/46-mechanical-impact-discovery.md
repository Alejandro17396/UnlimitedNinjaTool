# Mechanical Impact discovery — accepted Ninja milestone

2026-10-08 closure: user accepted v4 in the DEBUG UI and authorized the accumulated milestone
commit. See [closure and future scope](reports/2026-10-08-mechanical-discovery-closure.md).
Gear navigation remains a reported UX issue; Control offensive and gear mechanical migration
are future work. Historical review-pending statements below describe earlier delivery checkpoints.

2026-10-08 follow-up: model `ninja-mechanical-discovery-v4` evaluates the **Tanking ATK/DEF**
vector by ordinal balance and combination. Two Moderate+ mechanisms reach at least High;
two High+ reach at least Very High. The stronger component drops one band if its counterpart
is absent or over two levels below. Physical/strategy DEF are one mechanism, and positive
classified Minor remains Minor. No scalar sum, population change or offensive Damage migration.
See [approved policy and validation](reports/2026-10-08-defensive-vector-bands.md).
This replaces historical component-max statements below only for the defensive ATK/DEF layer.

2026-10-08 follow-up: approved flexible intensity with mandatory presence and ordinal fulfillment sorting.
Model `ninja-mechanical-discovery-v3` adds optional `match_count`, per-requirement fulfillment and
comparable scalar role positions. The default remains strict All; formulas/populations are unchanged.
See [flexible match contract and review](reports/2026-10-08-mechanical-flexible-match.md).
Historical full-query AND statements below describe the default; explicit K-of-N requires all functions
present and at least K at the minimum within one coherent witness/pair. Current Profiles/gear remain intact.

2026-10-08 follow-up: user approved UX consolidation and dated references in this milestone.
Model `ninja-mechanical-discovery-v2` extends v1 with release-period/benchmark contracts;
mechanical formulas/default normalization remain unchanged. Review pending; no final commit.
See [cohort populations](reports/2026-10-08-mechanical-cohorts.md) and
[UX/cohort delivery](reports/2026-10-08-mechanical-impact-ux-cohorts.md).

2026-10-07. Implemented as a review milestone after functional acceptance of B1/B2; manual review pending.
B1/B2 closure: `8f611c9f7923f6659be0d882d091be8e106ff361`, `feat(strategy): expose mechanical impact evidence`.
Do not commit this next milestone before manual review; retain Current Profiles and gear behavior.

## Approved semantic feedback

Correct Why? evidence does not make legacy discovery mechanically correct. Add a distinct Ninja evaluation
route and a review UI: Mechanical Impact / Current Profiles. Do not patch legacy thresholds or normalization.

Player-controlled choices use BestCompatible, with real recipient metadata and explicit requirements.
Opponent conditions cannot be optimized into general strength. General contribution is the minimum over
a certified exhaustive allowed universe, preserving coherent opponent contexts, selector coverage and signed
operations. Matchup maximum/scenarios remain separate. Coverage is neither frequency weighting nor probability.

Universal Enemy ATK−35 gives floor35. Exhaustive role partitions Vanguard30 / Assaulter30 / Support40
give floor30 and Support matchup40. Fire50 alone has floor0; Fire and Wind cannot be unioned. Derive this
from atoms and selectors; no identity exceptions, role damage assumptions or meta weights.

Mechanical populations use MAX reference, separate Self/Allies and homogeneous certified scalars:
defensive/offensive DR/AIR, defensive/offensive Final Damage, effective defensive Anti-Control. Preserve
zeros, templates, medians, percentiles, ratios and prevalence in a validation report. Review baseline/None copy
explicitly. Do not tune thresholds to result counts. Base/Current compare against the documented reference.

Tanking uses independent layers and takes its best valid layer band, without breadth lift. HP is separate
Survivability and cannot qualify Mitigation. ATK/DEF retains component bands, primary/supporting components
and completeness; never DEF50 + Enemy ATK35 =85. Preserve vector dominance without inventing a total order.
RID and other counters remain robustness without points. Offensive Control stays explicitly legacy.

Queries require all selected profiles on the same recipient/coherent player context. Any = whole Self query
OR whole Ally query. Self + Allies = both full independent queries with coexisting witnesses, no sum/band.
General Tanking order uses band then stable deterministic ordering across incomparable layers, showing primary
layer/breadth. A specific layer may order by its own comparable normalized magnitude.

## Scope and acceptance

Ninja review controls: Evaluation, Tanking/Damage/Anti-Control, Any/Self/Allies/Self + Allies,
All/Vanguard/Assaulter/Supporter, Opponent General, Moderate+/High+. Current Profiles remains available;
Equipment/Accessories and offensive Control remain legacy. Matchups appear in Why?, no large rival selector.

Validate real atoms for Shodai, Madara, Orochimaru, Awakened Mitsuki, Sakon, Utakata, Jugo, Neji, Jigen,
Kakashi and Karin. Shodai enters through DR/AIR; Jugo cannot enter only from HP; Neji must become discoverable
through certified defensive CC; Mitsuki uses exhaustive floor rather than favorable role maximum; Sakon remains
situational; Orochimaru's two independent ATK/DEF components and RID remain visible. If the general rules do not
produce an expected result, report it rather than tuning by name.

Add synthetic envelope coverage/operations/debit tests, population and coherent AND/pair tests, preserved
legacy/gear tests, UI tests and isolated real desktop smokes. Deliver architecture, populations, band thresholds,
Moderate+/High+ counts, anomalies, performance, debug executable, visual model comparison and manual instructions.
Stop for review; no definitive migration or deletion of the legacy scorer.

## Implemented contracts and coverage universe

`engine::strategic::impact::NinjaImpactProjector::general_envelope` extends the prepared Phase A
projector without changing `project()` or its Unspecified semantics. It requires a fixed player Nature.
The application enumerates compatible player choices outside the enemy minimum: **max(player) min(enemy)**.
The full query runs against one fixed recipient/context, not independent per-profile maxima.

General is the minimum of the certified nominal metric over exact selector equivalence classes.
The universe is an explicitly conservative set of active/alive enemy Actors: all3 roles, all6 Natures
(including None), unspecified/Male/Female gender, unspecified/all3 combat types, both main flags,
every referenced identity plus Other, and all combinations of referenced group membership including none.
Only dimensions referenced by admitted simultaneous enemy selectors are expanded; unused dimensions
cannot affect applicability. This is not the observed catalogue enemy distribution. Identity/group
correlations are not guessed. Gender Male/Female alone does not cover unspecified gender.

Classes group identical selector truth masks, with full representative contexts, matched selectors,
logical class sizes, original operations/debits, exclusions and provenance. Metric floors/maxima record
their scenario witnesses. Vector components obtain separate floors; there is no vector scalar.
Class sizes never weight potency or represent probabilities. Fire/Wind remain separate classes.
Unsupported conditions/operations/events are excluded as Phase A evidence, never certified by coverage.
The exact proof budget is32768 logical combinations and15 distinct group predicates: failure reports
an error, never an optimistic fallback. A future catalogue may need a symbolic solver beyond this budget.

## Application / desktop / frontend

`application::mechanical_discovery` has version `ninja-mechanical-discovery-v1`, requests for
profiles/minimum/impact/role/stage/optional layer, coherent witnesses, layer/component assessments,
populations, cards, explanations and diagnostics. The catalogue identity invalidates the cached MAX
index; Base/Current source contexts are cached by ID/stage against that unchanged reference.
Current resolves awakening only and omits missing/ambiguous/unavailable stages.

Automatic Allies reuses actual active Ninja metadata, excludes source, checks basic two-actor role
capacity, and varies only Nature. Equivalent receivers have identical selector applicability across
all Natures, including excluded evidence. Their own kit is never evaluated. Full-query AND is evaluated
before selecting a witness. Any is a complete Self OR complete Ally query. Self+Allies selects two full,
coexisting matches, without magnitudes/bands being added or formations being generated.

Band is the best valid layer. Breadth counts High layers separately; ATK/DEF reports component bands,
primary/supporting components and independent strong mechanisms (physical/strategy DEF are channels
of one mechanism). HP/counters never lift bands. Within coherent context choices, comparable scalar
maxima and vector/Pareto dominance are preferred without sums. Result ordering groups by required band,
then stable name/ID; a selected scalar layer orders within its recipient population by that same magnitude.
Comparable ATK/DEF vector dominance is respected with a stable topological order. Incomparable layers/vectors
have no invented absolute power rank. Role only filters emitted entities, with the ally universe unchanged.
Role ranks are omitted from this milestone and the explanation states why independent maxima cannot label
a complete joint witness.

New read-only desktop commands: `discover_mechanical_impact`, `explain_mechanical_impact`,
`get_mechanical_populations`. Explanation is lazy. Identical Nature contexts group only when their full
parts, provenance, counters and exclusions coincide; equivalent receiver metadata is retained.
The wire explanation shares full atoms in an `atoms` registry and uses numeric atom references elsewhere.
Rust/TypeScript lossless round-trip tests cover this encoding. Contexts with incompatible opponents are
never folded together. Matching witness indices distinguish accepted query witnesses from alternative evidence.

The review UI defaults Ninja to Mechanical Impact and allows Current Profiles comparison. Mechanical
controls have a separate fixed simultaneous contribution policy; legacy Guaranteed/Formation-aware/Potential
and All/Carrier/Enabler/Suppressor retain their behavior in Current Profiles. Gear remains Current Profiles.
Offensive Control is explicitly not migrated. Library badges and full formation discovery remain out of scope.

## Statistical review

See [real populations / acceptance report](reports/2026-10-07-mechanical-impact-populations.md)
and its [81-row-per-population JSON](reports/2026-10-07-mechanical-impact-populations.json).
The initial new model uses the existing mathematical normalization defaults explicitly over new homogeneous
effective populations, without importing legacy bands or tuning parameters/counts. All zero/debit source
rows remain visible; positive contributors define magnitude median/ECDF, with81 as prevalence denominator.
All-source medians/quantiles are also reported. Positive values at/below template remain None under this policy,
but the new UI calls them baseline/unbanded rather than absent contribution. This remains reviewable policy,
not a silent change to templates. Mechanical Impact is a review model, not a completed Phase B migration.

## UX consolidation and date references (2026-10-08)

Use the compact Current Profiles arrangement for both routes: common persistent Kind/Evaluation navigation,
profile chips/refinements, independently scrolling result list and Why panel. Mechanical controls and evidence
retain their own semantics. Ninja mechanical filters remain mounted/retained when changing to gear or Current
Profiles. Gear still uses legacy evaluation; selecting Ninja restores the last chosen Ninja evaluation.
The band legend explicitly orders Minor / Moderate / High / Very High / Exceptional; colors are gray / blue /
turquoise / violet / gold respectively. Colors/text do not affect evaluation.

`MechanicalRequest.release_period` is optional: inclusive `from`/`through` year/month, validated and ordered.
The UI offers All time or a release year/month and submits the user's current month as `through`.
Partial/unknown dates remain visible in All time, are excluded from dated queries and counted explicitly.
All81 real Ninja definitions currently have full year/month. `benchmark` defaults to `FULL_CATALOGUE`;
`SELECTED_PERIOD` requires an explicit interval. Returning to All time resets to FULL_CATALOGUE.

Date selects source entities. Full catalogue keeps the same band/witness assessment against81 MAX emitters.
Selected period derives22 new populations from MAX values of source emitters in that interval, preserving
all zero/debit rows, templates, prevalence, medians, quantiles, ratio/ECDF normalization and default parameters.
Role does not restrict either reference. Base/Current still compare against MAX, now explicitly identifying
the selected reference. All allies remain real compatible catalogue receivers, without their own kit, and
their universe is not filtered by release date. Neither dates nor growth enter nominal metric calculations.

`MechanicalScope` accompanies cards/query explanations: release interval, eligible source count, missing dates,
reference mode/period/count/build cost. The optional request on `get_mechanical_populations` exposes the exact
reference used; old calls without a request still return the global reference. No reinterpretation of legacy
requests or gear. Version2 defaults reproduce the v1 global results.

MAX source contexts retain immutable shared `Arc<GeneralOpponentEnvelope>` proofs. Four cached date-reference
matrices per catalogue identity bound memory; each query regrades summaries without mutating the global source
or reprojecting its kit. Source Base/Current caches are shared across references. Empty/small cohorts remain
explicitly empty/unbanded where appropriate; no threshold adjustment to compensate.

Control offensive certification and gear mechanical migration are deferred to a later chat/milestone.
No growth comparison, eHP, meta weights, Library badges, formation search or final legacy removal is included.
