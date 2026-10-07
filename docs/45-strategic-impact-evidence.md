# Strategic Impact — Phase B B1/B2 evidence integration

Status: functionally accepted after manual review. Checkpoint commit: `feat(strategy): expose mechanical impact evidence`
(resolve its hash with Git). **Phase B is not complete.**
Base: `a0346ceb3755d3c6f22ef99f9fac195ce8085d95`, `feat/milestone-1-rust-core`.
Read [Phase A](44-strategic-impact-projection.md), [ADR-046](adr/ADR-046-strategic-impact-projection.md),
[Guided Discovery](43-guided-discovery-ui.md) and the [delivery report](reports/2026-10-07-fase-b-b1-b2-evidencia.md).

## Scope and semantic boundary

B1 defines application evidence contracts; B2 adds lazy Ninja evidence inside existing `Why?`.
The existing query, profile bands, thresholds, breadth, hybrids, lens semantics, ordering and kind
counts remain legacy. Equipment/Accessories retain their existing explanation and search.
No new mechanical bands, threshold mapping, main recipient selector, impact query, Library badges,
eHP, offensive Control formula or team formation search is enabled.

The approved future query contract is Self = all objectives on the same Self context; Allies = all
objectives on one distinct real compatible catalogue recipient/context; Any = that whole query in
Self OR Allies; Self + Allies = independent qualifying evaluations with coexisting witnesses.
Objectives cannot be split between recipients or incompatible contexts. **These queries are not
implemented by B1/B2.** The current evidence panel provides independent maxima per metric and
coherent contexts; it must not be interpreted as a joint multi-objective witness.

## Application contracts and API

`application::strategic_impact_evidence::mechanical_evidence` uses the existing Phase A
`NinjaImpactProjector`, `SignalAtom`, target resolver and counter coverage. No scorer arithmetic changes.
Existing `explain_strategic_profile` returns optional `Explanation.mechanical_impact` for Ninjas;
the field is absent for gear. There is no additional Tauri command or persistence migration.

`ExplainRequest.reference_stage` records `MAX|BASE|CURRENT` separately from the card's effective
stage. It controls whether a role rank is comparable; it does not select Nature. Current still means
Saved Ninja Build awakening when builds agree. A saved Nature is never inferred.

`MechanicalImpactEvidence` carries:

- Model version `ninja-impact-evidence-v1`, catalogue identity/revision, source entity and effective stage.
- Typed recipient modes and evaluation states/reasons, `BestCompatible` Nature policy,
  `Unspecified` opponent policy plus explicit provisional flag, requested legacy Contribution tier.
- Complete Self/Ally contexts, real Actor metadata, equivalent recipient contexts and requirements.
- Independent metric maxima, supporting Nature sets and witness references. Self's shared signed
  parts across Nature contexts form the Nature-independent contribution. This is not the minimum
  total (a Nature-specific debit can lower that) or a guarantee about other contextual conditions.
- Six nominal metrics with basis/channel, signed component breakdown and restrictions; ATK/DEF
  vector components; associated counters and certified coverage without points.
- A shared original-atom registry including provenance, selectors, availability, operation and sign;
  parts, requirements and exclusions reference this registry to avoid copying atoms repeatedly.
- Per-metric Self + Ally pairs with independent values and the same opponent; no sum or band.
- Separate qualified-opponent Self scenarios, excluded Conditional/Event evidence, not-evaluated content.
- MAX-only comparable raw within-role metric ranks, ties/denominator, or an omission reason.
- Timing, recipient/context counts and group counts for diagnostics.

## Real compatible ally resolution

Only active real catalogue Ninjas are candidates, excluding the source. Actors come from
`ninja_actor`: real role, gender, combat type, identity and groups; ordinary catalogue Ninjas are
not the Main. Both actors must be active/alive, have distinct character/actor IDs, share a team
and fit their two named role slots (two Vanguards fail capacity). There is no search for other members.

Only Nature varies, over Phase A's six contexts including unassigned Nature. The receiver's kit,
awakening, equipment and accessories are never added. The result means contribution to one
compatible ally; it makes no claim about the whole team.

Receivers are grouped by exact source-selector applicability across all six Natures, including
excluded atoms. One real representative is projected per group; all equivalent real Actors are
retained. Result witnesses merge only identical values **and component/exclusion ledgers**.
Identity/group selectors therefore split groups rather than being generalized away.
The Ninja output role filter never restricts these receiver candidates.

## Provisional opponent and Contribution policies

For **this intermediate delivery**, the main opponent is Unspecified: only universal suppression
can contribute to its totals. Rival Nature/role/gender/group/identity requirements produce separate
Self scenarios with real opponent witnesses and equivalent opponent metadata. Never union scenarios.
Sakon's Fire ATK suppression and Wind defensive CC remain separate.

This is **not a final Phase B decision**. Before B5/B6, review an explicit compatible-opponent policy
so specialized kits can be discovered under their conditions. B1/B2 provides no rival selector or
impact filtering. Alternate-opponent Allies evaluation is also left for that subsequent policy review.

Global Guaranteed / Formation-aware / Potential labels and search behavior remain unchanged.
Mechanical totals admit only tier-eligible simultaneous Static/Formation atoms. Conditional/Event
atoms remain evidence/exclusions even under Potential; no uptime is assumed. The panel states this
distinction and remains independent of legacy Carrier/Enabler/Suppressor lenses.

## Why? and role presentation

The new **Mechanical Impact — Unbanded evidence** panel precedes the existing explanation.
It states effective stage, Nature hypothesis, provisional opponent policy and the search limitation:
“Mechanical evidence is now correct, but impact-based discovery is not enabled yet.”

Tabs: Self | Compatible ally | Self + Ally (when a pair exists). For each metric, the summary
shows nominal value, supporting Nature(s), real representative recipient and applicable requirements.
Expansion exposes breakdown/provenance and alternative witnesses. Independent maxima are explicitly
not one build. A separate coherent-context selector exposes ATK/DEF, counters and exclusions.

Mitigation contains DR/AIR and Final Damage separately; ATK/DEF stays a vector with no aggregate.
Anti-Control shows received CC and certified Enemy Control Rate suppression with the source sign
and projected sign. Survivability shows HP separately. Amplification contains offensive differentials,
without inventing an offensive Control composite. Counters have no points or band lift.
DR/AIR +140 is nominal differential points in the applicable segment, never 140% damage avoided.

The compact Ninja-only Role of result control uses All | Vanguard | Assaulter | Supporter. Backend
filtering occurs after legacy ranking. Default All omits the request property and preserves the
original result exactly. Kind counts/evaluated remain full legacy query counts; a visible notice
gives the role-filtered result count. Individual cards/global ranks and populations are unchanged.

Within-role ranks appear only beside the independent Self metric maximum from the same MAX
cohort, same tier/opponent/Nature policy. Zero contributors and ties are included. Base/Current,
Ally maxima and paired lower witnesses have no rank or new role band. No `Exceptional among Supports`.

## Verification and next boundary

Tests cover serialization, real receivers, metadata, capacity, excluded source/receiver kit,
Nature requirements, incompatible opponents, signed costs, preserved legacy profiles/results/counts,
gear unchanged, role output filtering, lazy loading and frontend rendering. Phase A tests remain.
Real desktop smokes use a debug build and isolated SQLite/WebView2 data; the production catalogue
is applied only inside the ignored test directory.

Manual feedback confirms that correct evidence alone does not fix discovery governed by legacy profiles.
The user authorized a separate Mechanical Impact discovery milestone; see [docs/46](46-mechanical-impact-discovery.md).
The accepted semantic refinement distinguishes player-controlled compatible setups from opponent conditions:
general opponent contribution is a certified minimum over exhaustive coverage, not the best matchup.
The B1/B2 checkpoint contains no new query/scorer behavior. Its unspecified-opponent evidence remains the
intermediate model; the next milestone introduces the separate general envelope and mechanical populations.
