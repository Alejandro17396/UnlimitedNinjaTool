# Start Here â€” Next Implementation Session

**2026-11-30 · Comparador de formaciones cerrado por petición del usuario.**
Equipo usa los miembros configurados, Según perfil conserva la exploración de
receptores hipotéticos y Abrir en Builder mantiene la identidad de la formación
guardada. El alcance sigue siendo talentos. Consultar el detalle y el ejecutable
de prueba en [el estado actual](docs/CURRENT-STATE.md).
El usuario iniciará las siguientes modificaciones en un chat nuevo.

**2026-11-15 · Integración de Impacto en Acumulado aceptada y cerrada.** Individual
es la vista inicial. Acumulado permite elegir Estadísticas o Capas de daño y recuperar
la vista breve con Solo capas de daño. El [registro de cierre](docs/CURRENT-STATE.md)
recoge las pruebas y el ejecutable de esta versión.

**2026-10-17: Formation Comparison V1 manually accepted and closed for now.**

Talents-only Formation comparison is complete on the common Ninja/Equipment/Accessories
Comparison engine: immutable Builder/Saved captures, Package Nature baseline, shared-profile
inspector, Applied, explicit Members, raw Effects & Actions and compact Ninja inspection.
Nature baseline deltas remain available beside qualified additions; genuine numeric UNKNOWN
stays protected. Control Offense shows separate components, without a new composite axis.
Saved Formations retain opponent context through SQLite migration 006.
Full Formation, combat simulation, final stats and scores remain outside this closure.
See [closure and validation](docs/reports/2026-10-17-formation-comparison-closure.md).


**2026-10-11: Android roadmap documented; no implementation started.**
Read [docs/ANDROID-PLAN.md](docs/ANDROID-PLAN.md) for the parent plan, task IDs, dependencies,
acceptance criteria and resumption procedure. Android tooling is installed; no Android native
project or APK has been generated. The next unit, only when the user requests implementation,
is **AND-0.1**. Check the plan, latest Android report, Git history and working tree together;
do not infer Android completion from the latest unrelated commit.

**2026-10-10: catalogue exchange, AI guide and Windows distribution accepted for closure.**
Full-catalogue Windows ZIP now prepared for distribution: 185 definitions / 1075 media records,
automatic first-run initialization, existing profiles preserved. Original 11-definition trial ZIP
retained byte for byte. See [new delivery](docs/reports/2026-10-10-full-catalogue-distribution.md).
An application ZIP with the reference catalogue was prepared for the user's laptop trial;
see [delivery and steps](docs/reports/2026-10-10-laptop-catalogue-trial.md). Full-catalogue
first-run distribution is now available in the separate full ZIP above.
The usual release executable provides Manage Game Data → Updates: full catalogue export,
verified import/preview/confirmation, conservative local conflict handling and AI guide export.
The guide follows EN/ES, with English as the base. Choose a destination folder; no entry selection.
See [usage and verification](docs/reports/2026-10-10-catalogue-exchange.md).
The user authorized the closing commit. Technical verification is complete; further tests
on friends' computers remain field feedback. No online publication is requested.

**2026-10-10: Spanish interface translation closed; game-content translations deferred.**
Implementation is committed as `32f4c1a`: interface, filter statistics, generators,
Ninja discovery cards, Refine/Why and known engine presentation messages; TANKING is
Tanqueo. See [current pending translations and resumption order](docs/reports/2026-10-08-ui-language-first-layer.md#pendientes-actuales-y-punto-de-continuaci%C3%B3n).
Next work, only when the user resumes it: translated game descriptions for ninja
talents/passives/skills/awakenings, equipment/accessory bonuses and status help.
Further Game Data Manager translation remains deferred. Preserve canonical English
content and engine identifiers; establish linked Spanish content with English fallback
before translating at scale. Earlier pending-interface entries below are historical.

**2026-10-10: unified Guided Discovery for complete sets manually accepted and closed.**
Ninjas retain their existing evaluation; Equipment and Accessories use complete sets
at maximum recorded refinement, state-application filters and the shared band legend.
Weaken Enemy Attack totals count toward tanking; ATK/DEF magnitude guards and the
geometric tie-break place Flamvell and Yaksa above Sand Burial in that layer.
See [implementation and validation](docs/reports/2026-10-10-guided-discovery-complete-sets.md). Earlier EN/ES work stays separate.


**2026-10-10: all 104 status/help entries are searchable and editable; manually accepted and closed.**
Help-only originals such as Attack Reduction now appear in GDM; edits keep their
existing identity and image without inferred mechanics. Native search/edit/restart
verification passed. See the help-only status editing report for validation.

**2026-10-10: editing original statuses enabled; manually accepted and closed.**
Existing GDM states can now be edited with their current description/image preloaded.
Status IDs remain immutable and original mechanics/control functions are preserved.
Original deletion and removal-policy unification are deferred at the user's request.
See [original editing and validation](docs/reports/2026-10-10-original-status-editing.md). Earlier unrelated EN/ES changes stay outside this commit.



**2026-10-10: custom status registration implemented; manually accepted and closed.**

Game Data Manager has a Statuses tab for descriptive custom states: name, aliases,

description, icon, default percentage and removal policy. Ninja/Equipment/Accessories

drafts can reference them; library help uses explicit source strength or the default.

No mechanics or combat calculations are inferred. Normal revision checks, backups,

reference-protected deletion and restoration apply. See [implementation and validation](docs/reports/2026-10-10-custom-status-management.md).

This feature is committed separately from the earlier uncommitted EN/ES work.



**2026-10-10: normal release executable and Explorer profile updated.**

User requested Hito B in the everyday app, not only review launchers. Existing normal shortcut

now runs the rebuilt `target/release/unlimited-ninja-desktop.exe`. Conservative backed-up

package installation reached the physical Explorer profile: 81 ninjas / 89 skills / 93 CC

applications, zero conflicts; saved builds/collections database byte-identical.

See [normal deployment](docs/reports/2026-10-10-hito-b-ejecutable-habitual.md). Unrelated EN/ES work remains uncommitted.



**2026-10-10: Hito B manually accepted and closed; commit authorized.**

Application B v6 and unified Boost B v8 are integrated in the original Mechanical Impact.

One original minimum (Minor/Moderate/High/Very High) controls all five profiles;

original badges, Match and mixed-query semantics are shared. No hidden CC overrides.

The final isolated review was accepted by the user. See [closure and validation](docs/reports/2026-10-10-control-hito-b-cierre.md).

Unrelated EN/ES work stays uncommitted; executables, profiles and generated diagnostics are excluded.

Earlier pending-review/calibration/per-profile UI entries below are historical and superseded.



**2026-10-09: Mechanical Impact original minimum corrected; manual review pending, no commit.**

One visible minimum controls all five profiles; no per-profile UI or automatic CC overrides.

Minor is in the original selector. Original badges/colors are shared by cards and Why.

Application B v6 / Boost B v8 and Current Profiles are unchanged. Use the updated

`Revisar-Control-Hito-B.cmd` (`-CommonMinimum`) for a fresh isolated build; leave the old window intact.

Final focused validation passed on 2026-10-10: 20 frontend tests, one real-package Rust test,

Clippy/application, TypeScript/Vite and WebView2 EN/ES. Application 32/18/7, Boost Very High 0;

Damage + Application Very High Match All 0, K=1 16. No commit.

Read [focused correction](docs/reports/2026-10-09-mechanical-impact-minimo-comun-correccion.md). Earlier per-profile UI instructions below are superseded.



**2026-10-09: final CC policies approved and integrated; manual review pending, no commit.**

Production Rust/Tauri/Mechanical Impact runs Application B v6 and unified Boost B v8.

All five profiles share discovery, independent minima and explanations; CC Minor is accessible.

MAX/BASE/CURRENT parity passes for all 47 applicators and 34 MAX boosters.

Boost comparative bands are separate from CONFIRMED/CONDITIONAL/NO/UNKNOWN contextual evidence.

Use `Revisar-Control-Hito-B.cmd` for a fresh isolated DEBUG profile; never launch the binary directly

against the usual profile for this review. Read [final integration report](docs/reports/2026-10-09-cc-mechanical-impact-integracion-definitiva.md)

and [production technical contract](docs/48-mechanical-cc-components.md).

Final validation: 47/34 production-oracle parity; Rust 1,028 passed (28 pre-existing ignored),

final affected suites 27 passed, frontend 618 passed, Tauri 58 passed, Python 50 passed.

Final isolated Tauri/WebView2 EN/ES check passed, including mixed Nezuko Why.

Await the user's manual review before commit or Hito B closure. Hito A and unrelated EN/ES work

are preserved. Earlier unauthorized/calibration entries below are historical and superseded.





**2026-10-09: unified CC Boost reference proposed; final band integration still unauthorized.**

Read [common Boost proposal](docs/reports/2026-10-09-cc-boost-referencia-comun-propuesta.md)

and [generated inventory](docs/reports/2026-10-09-cc-boost-referencia-comun-resultados.md).

Application B v6 remains provisionally approved and unchanged. Boost's old AVAILABLE25 /

POTENTIAL9 separate references are superseded: all 34 sources share a MAX reference,

with mechanical eligibility, target existence and temporal activation recorded separately.

Experimental v8 retains 65/25/10, proposes a decomposed coverage component and smooths

the Boost final Score rank. 18 new + 16 frozen tests pass; two outputs are byte-identical.

Review coverage subweights, contextual minima and residual near-boundary sensitivity before

integration. Formation requires an Assaulter and Supporter; Vanguard is optional. No commit,

catalogue/personal data edits or production Rust/Tauri/frontend changes in this iteration.



**2026-10-09: B weights approved; focused experimental verification, integration not authorized yet.**

Read [focused B verification](docs/reports/2026-10-09-cc-B-comprobaciones-focalizadas.md) and its generated results.

The proposed v6 changes permit a DIRECT primary focus, retain whole OR groups and disjoint

complements, reserve the X budget uniformly, enable statistically robust Exceptional tails,

separate AVAILABLE/POTENTIAL Boost references and smooth tiny numeric tie breaks. Review the

reported actual band changes before integration. 16 focal + 16 original tests pass; v6 JSON

reproduces byte for byte. No Rust/Tauri/frontend/catalogue edits or commit.



**2026-10-09: adaptive CC mathematical exploration delivered; five-profile structure approved.**

The user rejected permanent mechanical band gates and requested adaptive statistical scoring.

Read [mathematical proposal and simulation](docs/reports/2026-10-09-cc-adaptativo-propuesta-simulacion.md)

and [complete experimental score inventory](docs/reports/2026-10-09-cc-adaptativo-inventario-experimental.md).

Experimental policy `cc-adaptive-composite-experiment-v4-20261009` is tools-only, not integrated.

Three weight scenarios cover all 47 dealers / 34 Max boosters, Base/Max, synthetic evolution,

ties, low dispersion, small cohorts and period references. A capacity frontier preserves whole

OR slots, avoids diluting existing control when a skill gains extra effects, and retains all

original applications/complements. Role/growth/Speed remain separate, DIRECT has no fake rate.

16 experiment tests pass. Rust/frontend/Hito A remain unchanged. Await review of weights,

normalization, frontier/DIRECT, statistical stability and contextual potential before final bands.

The fixed gates in earlier drafts below are superseded; do not implement them. No commit.



**2026-10-09: Mechanical Impact five-profile structural adaptation complete; CC calibration pending.**

Read [implementation and draft classification proposal](docs/reports/2026-10-09-mechanical-cc-componentes-calibracion.md),

[all-candidate Rust diagnostic](docs/reports/2026-10-09-mechanical-cc-diagnostico-catalogo.md) and

[technical contract and validation](docs/48-mechanical-cc-components.md).

CC Application and CC Boost are independent requirements in Mechanical Impact, with natural

Self/other-ally scopes. No third main Control evaluator. CC bands remain explicitly unclassified;

no provisional gates/weights are implemented. Numeric bands remain unchanged, with the approved

Anti-Control Layer panic correction. Hinata clarification is resolved: The Last +30 compatible

Control Rate, Soccer Star enemy highest-resistance âˆ’5 restricted potential; no +35 and no data edits.

47 actual dealers / 34 potential Max boosters, 25 with compatible pre-skill points. Hito A's

93 applications / 18 states / nine OR groups remain intact. Final affected Rust 34, frontend 614,

Clippy/formats/build and real isolated desktop checks pass; see the full-run detail in document 48.

Await product approval of the draft bands, condition treatment and initiative significance before

final ranking/manual closure. No commit; preserve all independent EN/ES changes. Prior Hito B

separate-view delivery below is historical and superseded by this authorized adaptation.



**2026-10-09: Control Guided Discovery Hito B implemented; user review pending, no commit.**

Hito A is closed at `5442c532700a3c3d359fc352236b6be895eec205`. Read

[Control architecture, component orders, context eligibility and isolated review](docs/47-control-guided-discovery.md).

Read [delivery and final validation](docs/reports/2026-10-09-control-hito-b-implementacion.md).

The new Ninja view reuses DiscoveryIndex/signals/stages/cards/Why and separates real dealers,

supports, CC topology, cleanup/prevention and opening evidence. Other profile/gear results remain

legacy. No simulator, final probability or unknown Speed formula. Launch `Revisar-Control-Hito-B.cmd`

for a fresh isolated package/profile. Preserve unrelated EN/ES work and wait for manual feedback.

Historical instructions below to defer Hito B are superseded by the user's explicit authorization.



**2026-10-09: declarative CC Hito A closed after manual approval.**

Read [delivery and contract](docs/reports/2026-10-09-cc-hito-a-implementacion.md).

Read [closure and final validation](docs/reports/2026-10-09-cc-hito-a-cierre.md).

Complete coverage: 81 ninjas / 89 source skills, 51 with CC, 93 applications (72 RATE_BASED,

21 DIRECT), 9 independent OR groups and 18 CC identities. The Intake package regenerates

idempotently. User accepted the isolated manual review and authorized the Hito A commit.

No personal database update or Hito B authorization. Keep the separate

EN/ES work. Control ranking and tactical speed assessment remain future work.

Final validation: 996 workspace Rust + 4 diagnostic, 97 Python, 601 workspace frontend;

28 existing ignored. Exported commit: TypeScript, 16 frontend tests and core Rust all-targets

pass without the pending EN/ES. Final desktop queries and Hotaru EN/ES presentation pass.

Runtime seed and Intake share

generated Nezuko without a source/output cycle. Review executable:

`src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`.

Hotaru's single 35% additional-attempt proc is explained in EN/ES without changing data.

Diagnostic explanations follow each actual skill variant. Commit title:

`feat(cc): structure and validate declarative ninja control capabilities` (resolve with Git).



**2026-10-08: exact Ninja Generator fix manually accepted and closed.**

Read [implementation, validation and reproduction](docs/reports/2026-10-08-ninja-generator-progressive-search.md).

The user authorized the full fix after the diagnosis: equivalent calculation reuse,

continuation in batches, cancellation/resume and honest completion. The original query

certifies 490/490 contexts and finds 15 ninjas; all 81 individual queries match All.

Review binary: `target/debug/unlimited-ninja-desktop.exe`. Preserve the separate pending EN/ES changes.

User authorizes closure: `fix(generator): complete exact ninja searches in resumable batches`

(resolve its hash with Git). No further work is started. EN/ES remains pending separately.



**2026-10-08: first shared UI language layer EN / ES implemented; manual review pending.**

User authorized translating existing shared resources, preserving English game content and

leaving inline/unprepared screens for later feedback. Read

[delivery and explicit pending areas](docs/reports/2026-10-08-ui-language-first-layer.md).

HEAD remains `f1cfc2c` (`feat(strategy): add selectable ATK/DEF reference calibration`);

the language implementation is uncommitted. Do not commit or extend its scope before user review.

Topbar selector persists the UI preference; switching retains live state and does not rerun IPC.

1,418 Spanish keys; 57 explicitly preserved keys/formats; English dictionaries and Rust unchanged.

Validation: 590 distinct frontend cases covered (588 full suite, final targeted tests including

two additional cases), TypeScript/formats/build pass; five real desktop regressions pass.

Review executable: `src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`,

rebuilt 2026-10-08 06:55:34 Europe/Madrid. Wait for the user's manual observations.



**2026-10-08: user accepted ATK/DEF calibration selector v5 and authorized its commit.**

Closure title: `feat(strategy): add selectable ATK/DEF reference calibration`.

Above accepted checkpoint `9aebada`, Current (default) / Adjusted 25% zeros for defensive

ATK/DEF only. Read [review delivery](docs/reports/2026-10-08-atk-def-reference-calibration.md).

Preserve reference compatibility, real templates/confidence, legacy and all scalar layers.

Validation: 980 Rust, 577 frontend verified (isolated retry for a prior timeout), Clippy,

TypeScript/formats/DEBUG build/real smoke pass. No functional changes during this closure.

Do not start other backlog items without a new scope from the user.



**2026-10-08: user accepted and authorized closing Ninja Mechanical Impact v4.**

Closure commit title: `feat(strategy): close Ninja mechanical impact discovery`; B1/B2 remains

the separate checkpoint `8f611c9`. Read

[closure and future backlog](docs/reports/2026-10-08-mechanical-discovery-closure.md) first.

The accumulated Ninja milestone, UX/cohorts, K-of-N, recipient labels and defensive vector policy

are accepted. Han High for a compatible Jinchuriki recipient is valid; no coverage penalty.

Validation: 977 Rust / 576 frontend passed, Clippy/TypeScript/formats/DEBUG build/real smoke passed.

Executable: `src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`, 04:21:21 Europe/Madrid.



Next scope is not authorized yet. Pending: offensive Control certification; Equipment/Accessories

mechanical contracts/migration; navigation feedback still open (gear switches to Current Profiles

and leaves Mechanical Impact disabled until returning to Ninjas); future Damage review, readable

requirements/coverage, baseline copy, Contribution contract and explicit matchup mode. Preserve

legacy and current gear behavior. No automatic new chat or implementation of these follow-ups.



## Historical session notes â€” acceptance/closure above supersedes pending-review/commit states



Latest authorized change: defensive ATK/DEF vector band policy, model v4. Read

[delivery](docs/reports/2026-10-08-defensive-vector-bands.md). Apply only to Tanking: absence

or gap>2 lowers the stronger band once; both Moderate+ guarantee High; both High+ guarantee

Very High. DEF physical/strategy are one mechanism; no percentages summed. Component populations

and bands, scalar layers, Damage, legacy and gear unchanged. No final commit before user review.

Historical v3 counts/checks below are superseded where defensive vector classification participates.

DEBUG review executable rebuilt 2026-10-08 04:21:21 Europe/Madrid at the same established path.

Validation v4 complete: 977 Rust and 576 frontend tests pass; Clippy, TypeScript, formatting,

DEBUG build and real Mechanical discovery smoke pass. User's next action is manual UI review.



Final manual display feedback addressed: every Mechanical Impact profile badge carries Self/Ally,

including cards and Why. User accepted other behavior; engine/contracts/order/populations unchanged.

No final commit; retain the established review executable path.



## Flexible match â€” manual review pending (2026-10-08)



User authorized dynamic At least K (down to 1), mandatory presence of ALL selected functions,

and ordering by how many requirements are stronger. Read

[delivery](docs/reports/2026-10-08-mechanical-flexible-match.md). Model v3 adds match_count null=All,

fulfillment DTOs, Very High minimum and scalar role positions only when the displayed witness equals

its own MAX benchmark value. Complete query witnesses/pairs remain coherent; no new bands or stat sums.

High / Tanking+Anti-Control / Self+Allies / ATK-DEF: counts All=0, K3=2, K2=8, K1=19.

All selected contributions must be general positive, including lower/unbanded values; HP/counters/matchups

do not substitute. Current Profiles/gear unchanged. No final commit before manual review.

973 Rust and 576 frontend tests pass; Clippy, TypeScript, formats, DEBUG build and three desktop smokes pass.

Use `src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe` rebuilt 2026-10-08 01:46:00.



## UX + release cohorts â€” manual review pending (2026-10-08)



The user approved both UX consolidation and date-based reference populations as the close-out scope of the

current Ninja milestone. They explicitly excluded growth from evaluation; Control offensive certification

and gear mechanical migration belong to a subsequent chat/milestone. Do not start those here.

Read [delivery](docs/reports/2026-10-08-mechanical-impact-ux-cohorts.md),

[cohort populations](docs/reports/2026-10-08-mechanical-cohorts.md) and updated [docs46](docs/46-mechanical-impact-discovery.md).

Shared navigation restores Ninja model/filters after gear; compact list/Why panels share the Current Profiles

arrangement. Band legend/palette is ordinal and distinct. New date interval selects emitters; benchmark mode

selects global or period MAX populations. Role is output-only; ally pool and nominal kit values are unchanged.

Empty/small/unknown-date cases remain explicit. Source proofs are shared and dated reference cache is bounded.

DEBUG remains `src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe`.

Everything after **`8f611c9f7923f6659be0d882d091be8e106ff361`** remains uncommitted pending this UI review.



## Mechanical Impact discovery â€” implemented for manual review (2026-10-07)



HEAD/checkpoint B1/B2: **`8f611c9f7923f6659be0d882d091be8e106ff361`**; branch `feat/milestone-1-rust-core`.

The user accepted B1/B2 and authorized this separate mechanical discovery milestone. Its working-tree

changes are **not committed**. Do not commit or start definitive migration until the user reviews the UI.

Read [docs/46](docs/46-mechanical-impact-discovery.md), [population report](docs/reports/2026-10-07-mechanical-impact-populations.md),

[delivery report](docs/reports/2026-10-07-mechanical-impact-discovery.md) and [CURRENT-STATE](docs/CURRENT-STATE.md).



Use **`src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe`** for manual testing.

Manual feedback about clipped cards is addressed with vertical scrolling plus existing8-card pagination;

the same executable path is rebuilt. Use native wheel scrolling in the desktop regression, not only locator scrollIntoView.

Ninja defaults to Mechanical Impact in this review build; Current Profiles remains available, with original

Contribution/lenses/thresholds/search semantics. Gear and offensive Control stay legacy.

Mechanical queries use real compatible catalogue recipients, coherent complete AND/OR contexts,

general enemy floors and separate matchups, new MAX populations, best independent layers and ATK/DEF vectors.

HP/counters do not lift mitigation. Current is awakening only; Nature is a hypothesis, never inferred from saved builds.

Library badges, full formations, offensive Control formula, opponent BestCompatible selector and final migration remain pending.

None/template policy is visible in the report, without automatic baseline promotion. No tuning by named Ninja.



## Historical B1/B2 checkpoint



## Strategic Impact Phase B â€” B1/B2 functionally accepted; checkpoint authorized (2026-10-07)



The user authorized **B1+B2 only**. B1/B2 base `a0346ceb3755d3c6f22ef99f9fac195ce8085d95`,

`feat/milestone-1-rust-core`. Read [docs/45](docs/45-strategic-impact-evidence.md), the

[intermediate report](docs/reports/2026-10-07-fase-b-b1-b2-evidencia.md) and top of

[CURRENT-STATE](docs/CURRENT-STATE.md). Ninja Why? now loads unbanded Mechanical Impact evidence;

search/Contribution/bands/counts/lenses remain legacy. Real compatible catalogue receivers,

explicit Nature hypothesis, signed provenance, separate HP/ATK-DEF/counters, provisional unspecified

opponent with separate Self rival scenarios. Output-only Ninja Role filter is included.



Manual review binary: `src-tauri\target\b1b2-debug\debug\unlimited-ninja-desktop.exe`.

Tests/smokes and measurements: delivery report; automated smokes use isolated data.

B1/B2 accepted after manual review and committed as `8f611c9`; current work is the separate review milestone above.

Before B5/B6, the user wants to revisit an explicit compatible-opponent policy; do not treat

Unspecified as the definitive Phase B decision. No impact thresholds/queries or Library badges yet.



## Strategic impact projection â€” Phase A accepted, closed and committed (2026-10-07)



Phase A is accepted and closed over `087135d04df4f88c4847a0525dfd3695603e3852`.

Closure commit: `feat(strategy): add strategic impact projection` (resolve its hash with Git).

Read [docs/44](docs/44-strategic-impact-projection.md), [ADR-046](docs/adr/ADR-046-strategic-impact-projection.md),

the [closure report](docs/reports/2026-10-07-fase-a-proyeccion-estrategica.md), and the top of

[CURRENT-STATE](docs/CURRENT-STATE.md). This parallel receiver/context projection has no new bands:

Self / one supplied Ally; coherent Nature/opponent; nominal composites; HP separate; ATK/DEF vector;

robustness, role filter/raw ranks and future Self AND Allies witnesses. Production Guided Discovery

and thresholds are unchanged. The four historical diagnostic MD/JSON reports are versioned intact.



This Phase A handoff is historical; the later B1/B2 authorization and stopping boundary above apply.

Do not create Team queries, search formations or substitute scoring.



## Guided Discovery UI â€” CLOSED AND COMMITTED (2026-10-06)



The current handoff is the top block of [docs/CURRENT-STATE.md](docs/CURRENT-STATE.md) (this file is older). Read

[docs/43](docs/43-guided-discovery-ui.md) and [ADR-045](docs/adr/ADR-045-guided-discovery-ui.md): the UI over the Strategic

Signals Engine (sidebar LIBRARY -> Guided Discovery), presentation only, cached index per catalogue revision, Current from

Saved Ninja Builds. Manual test plan: docs/43 Â§16 (the user will test in more detail later). Backlog: compact Strategic Profiles summary in the

Library detail (docs/43 Â§17), not started. Never commit or start another milestone unprompted.



## Strategic Signals Engine â€” ACCEPTED AND CLOSED (2026-10-06)



Strategic Profiles v1 engine: [docs/42](docs/42-strategic-signals-engine.md), [ADR-044](docs/adr/ADR-044-strategic-signals-engine.md).



## Ninja Order Results â€” ACCEPTED AND CLOSED (2026-10-06)



**2026-10-06 â€” Ninja Order Results ACCEPTED AND CLOSED (identities and Build Families)** after the user's manual test; closure commit `feat(ninja): add result ordering` (resolve the hash with Git). No next work is started.

Read [docs/37](37-ninja-order-results.md) and [ADR-039](adr/ADR-039-ninja-order-results.md). Based on HEAD

`c125361` (after `3db73ff`). Generate decides which builds are valid; the order only decides how Ninja

Results (identities) and Build Families are listed, never what is valid or how many (tests compare the

whole Generate output with and without an order). The value of an identity/Family is the

lexicographically best sort vector ONE valid build reaches, over all its contexts; absent goes last in

both directions; `Defense Highest/Lowest` keep the Equipment meaning; `MAX_SORT_KEYS = 4`. Rust-only:

`engine::ninja_generator::rank` carries the values as a payload beside the validity vectors (exact

dynamic program over an ordered group, presence flags, Pareto frontiers for aggregates) with its own

budget (`SortLimits`, including dominance comparisons). A ranking that exceeds the budget or reads a

value off the 1/64 grid is NOT applied (default order + reason); a context Generate could not certify

leaves its identity `NOT_CERTIFIED` for the order (listed last, never `Exact`). Apply order searches

again over the session's frozen query and pools (no Collection read, edited form ignored); the order is

part of the session key only when keys exist. Combined Profiles and Concrete Builds stay canonical (the

UI says so); no Top-K, no cancellation, no "Open best". Measured cost: about one Generate (1.05x-1.5x;

81 Ninjas 6.6 s -> 7.6 s), independent of the number of keys; memory roughly doubles Generate's.

Validation: Rust 772 passed / 20 ignored, frontend 467 passed, Clippy/fmt/TypeScript/Prettier clean,

DEBUG build, new real-IPC smoke `tools/ninja-sort-ui-smoke.mjs` passed.



## Sort Results and Ninja Maximum â€” IMPLEMENTED and committed, awaiting visual acceptance (2026-10-05)



Implemented on top of HEAD `7ae397f` in the same working tree; committed as an implementation commit

(resolve the hash with Git); acceptance and the closure commit are separate steps after the user's

visual review. Read [docs/36-sort-results-and-ninja-maximum.md](docs/36-sort-results-and-ninja-maximum.md)

and [ADR-038](docs/adr/ADR-038-sort-results-and-ninja-maximum.md): Rust-owned order that travels with

the Equipment/Accessory query (never a filter; zero keys = previous behavior; `MAX_SORT_KEYS = 4`),

Defense Highest/Lowest from `group:defense`, and an exact Ninja Maximum on the 1/64 grid with a

canonically re-evaluated witness. Do not start Ninja Sort or any next feature; wait for the user.

Validation: Rust 749 passed / 19 ignored, frontend 458 passed, Clippy/fmt/TypeScript/Prettier,

DEBUG build, Ninja UI smoke and 18 of 20 desktop smokes. The 2 failing desktop smokes (Save Ninja

migration history `[1,2,3,4]` vs Collections migration 005; Formation Builder ambiguous

`getByLabel("Nature")` vs "Enemy nature") fail identically at HEAD and are a separate fix.





## Collections / Generation Pools â€” ACCEPTED AND CLOSED (2026-10-05)



This feature continues Sonnet's work from HEAD `5a54add` in the same working tree on

`feat/milestone-1-rust-core`. Closure commit: `feat(collections): add generation pools`

(resolve the full hash with Git).

Read [docs/35-collections-generation-pools.md](docs/35-collections-generation-pools.md) and

[ADR-037](docs/adr/ADR-037-collections-generation-pools.md). User data migration 005 stores references

and all/exact set stages. Application resolves sources; engine keeps explicit pools. Missing references

are preserved; empty/deleted sources never fall back to All. Equipment/Accessories searches freeze

pools through pagination, variants and rebuild. Ninja uses Source âˆ© Role âˆ© Manual and retains

SESSION_EXPIRED. Do not add membership revision, boolean Collection operations or piece inventory.

Validation is green: Rust 681 passed / 15 ignored, frontend 435 passed, Clippy/fmt/TypeScript/Prettier,

DEBUG build and three real desktop smokes. See the report for details and the local evidence location.



The user completed manual testing without blockers and authorized closure. Further Library filters

and member-to-detail navigation are separate future UX work. No next feature is started; wait for the

user. Do not reset, stash, clean, discard the implementation or open the real user profile during

validation. Desktop smokes must use a freshly built debug binary with isolated test data. Earlier closed milestone notes below

are historical and their statements about no next feature predate Collections.



**2026-10-05 - M11 Formation Builder ACCEPTED AND CLOSED** by `feat(formation): add Formation Builder` (resolve the hash with Git; base `68fb297`). Read [docs/34-formation-builder.md](docs/34-formation-builder.md) and

[ADR-036](docs/adr/ADR-036-formation-builder.md) first. Rust owns the Formation rules (capacities,

identity, evaluation, provenance, drift); React presents. The Main is informative and locked and is not an

actor. No next milestone is started; wait for the user.



**2026-10-05 - Ninja Generator ACCEPTED AND CLOSED.** The user accepted the final manual test

and authorized closure with `feat(generator): add ninja generator` (resolve the full hash with

Git; no milestone number assigned). Base: `dea36cb445087897e0083689daad3f99f8cc0865`.

Read the [final architecture, API, UX, measurements, validation and limitations](docs/ninja-generator.md).

This is complete; no next feature or milestone has started. Earlier scope statements below are

historical and do not reopen Intake, Generic Attack applicability or Single-Stat Maximum.



- Complete builds only: Ninja/Awakening/Nature + six Equipment + eight Accessories. Explicit pools

  and scopes, Awakening/Nature multiselection, one Ninja Result per identity, exact-context families.

- Exact compressed families and arbitrary-precision decimal-string counts, requested-dimension

  Combined Profiles, lazy concrete recovery and real weapon compatibility; canonical order with

  no optimization inferred from requirements. Unknown/incomplete counts remain explicit.

- Master-detail results: Ninja -> Family -> Combined Profile -> Concrete Build. Preflight retains

  every candidate; the grid contains only identities with found valid families and paginates those

  identities ten at a time. Already certified context families remain accessible if other contexts

  leave an identity's total unknown.

- Concrete builds keep all fourteen image tiles and bound shared hovers visible during inline,

  read-only Inspect. Open in Ninja Builder copies the exact context/gear into a draft, never saves

  a Ninja. Selection, page, context and scroll survive inspecting/back/Builder navigation.

- SUPPORT diagnosis is closed without a special solver patch: All/Support/manual agree, all 64

  Scroll candidates survive binding, mixed-role family recovery/counts and reduced-pool brute

  force pass. Keep these regression tests and late-session-response protection.

- Static contributions only: no final HUD stats, Agility-to-Speed or unknown formulas; no scenario

  evaluator/conditional buff activation, Ninja Maximum, Owned/Wishlist/Inventory, Formation,

  multi-objective optimization or Pareto. Full snapshot/effect metadata and provenance remain

  recoverable for later scenario/formation work. Session caches are memory-only; numerical and

  work/retention limits are reported honestly in the report.

- The accepted executable is `target/debug/unlimited-ninja-desktop.exe`, rebuilt after the final

  valid-results cleanup. The ordinary release binary/profile was not updated for this milestone.

  The final native smoke covers unchanged Concrete Builds/Inspect/navigation/Tauri; only the

  frontend valid-results filtering/pagination followed it, covered by the complete frontend suite.



**Previous closure - Single-Stat Maximum (2026-10-04).**



**2026-10-04 â€” Single-Stat Maximum ACCEPTED AND CLOSED.** The user manually tested and accepted the functionality, then authorized this final review and commit. Closure commit: `feat(generator): add single-stat maximum` (resolve with Git); no milestone number assigned. Equipment respects current pool/compositions; Accessories respects ActivePairs, source and relevance without thresholds. Checked exact decimal optimization, canonical Builder witness and compact Find maximum action preserve Generate and its requirements. See [final architecture, API, measurements, validation and limitations](docs/single-stat-maximum.md). All 30 files belong to this feature or its documentation/tests; closure changes are documentation only after the successful suite and manual acceptance. **Ninja Maximum, Ninja Generator, multi-stat optimization, Owned/Wishlist/Custom Pool UI, inventory and Formation remain outside scope.** No next work is started; wait for the user. This closure supersedes the historical handoff below. The normal release executable and real profile were not updated by Single-Stat Maximum.



**Historical handoff â€” before Single-Stat Maximum, 2026-10-04.** Git was clean on `feat/milestone-1-rust-core`. Commits of the day, oldest first: `560d563` Intake closure (import, package, conservative updates, `display_text` normalization), `d73a3b2` docs path cleanup, `b3b8ed1` generic Attack applicability ([docs/32](docs/32-generic-attack-applicability.md)), `8b23414` M10 status help ([docs/33](docs/33-milestone-10-status-help.md)), `a3d7817` CC Resistance stat-versus-state correction and Guard. No milestone was open or authorized at that point.



- **User's real profile** (`%LOCALAPPDATA%\com.unlimitedninja.catalogue`): package `2026.10.04-display-text` plus the Guard update is installed (backups `catalogue-before-display-text-20261004.sqlite` and `catalogue-before-guard-wording-20261004.sqlite`; `user-data.sqlite` byte-identical). `target/release/unlimited-ninja-desktop.exe` was rebuilt after the last commit. Never install a package or open the optimized release against the real profile without the user's authorization.

- **Open items, all waiting on the user:** (1) **Reanimated Accessories FORCE** (`decrease enemies Immune Control Rate by 25%`): unchanged and unlinked; the user suspects it may raise allies' CC and will confirm in the game before it is reworded or linked to the CC Resistance reduction icon. (2) The minus-mark icon is registered as `CC Resistance reduction` per the user's observation, while the Intake manifest called it the historical CC Resistance buff, and the increase state is assumed cleansable: confirm if anything looks wrong. (3) Bubbles Technique `immune control rate` binding still needs contextual review (M10 deferral). (4) 11 accepted `display_text` exceptions (S.Block, Disable/Seal, ally CC Rate) and 6 Susano line breaks stay literal by decision ([docs/29](docs/29-intake-import-status.md)).

- **How the pieces fit:** the Intake (`tools/intake_pipeline.py`, decisions in `data/intake/`) generates `data/intake/package/`; the app only shows what is installed in the profile catalogue, so a data change needs `plan-package`/`apply-package` (CLI `persistence`) on a copy first, then the profile. Hover help is frontend-only (`frontend/src/status-help/`); the stat-versus-state rule lives in `recognition.ts`. Validation commands are in the Validation section below.



**2026-10-04 (correction after the Intake and M10 closures):** the CC Resistance stat is no longer shown as a state in hovers (general segment rule in `frontend/src/status-help/recognition.ts`), the icon with the minus mark is registered as `CC Resistance reduction` and the increase shares the CC-free icon, Guard reads `CC Resistance +25% for 2 rounds` with the increase state, and Guard/Reanimated no longer bind Immune Control to CC-free State. **Reanimated is intentionally unchanged until the user confirms its in-game effect.** See [docs/33-milestone-10-status-help.md](docs/33-milestone-10-status-help.md) and [docs/29-intake-import-status.md](docs/29-intake-import-status.md).



**2026-10-04 â€” M10 Contextual Status Help ACCEPTED AND CLOSED.** Closure commit: `feat(status-help): close M10 contextual status help` (resolve with Git). The user accepted the UI and explicitly requested the final passive CC Resistance correction in Izanami/Guren plus closure. English help remains across Libraries, Builders and Generators, including embedded help inside existing cards; debug/release rebuilt. Read [docs/33](docs/33-milestone-10-status-help.md) and [ADR-035](docs/adr/ADR-035-contextual-status-help.md). Guard/Reanimated and broader terminology/modifier-context review were deliberately left for another task; the report identifies the presentation bindings and current Intake evidence. Preserve the completed feature and scoped passive fix. Intake stays read-only; no real-profile installation or gameplay change. No next milestone/audit is started here.



**2026-10-03 â€” Library pagination accepted and closed:** the user manually tested and approved the six-entry pages in the three main libraries, global search and session-preserved lists/query/page/selection, without catalogue-list scrolling. Read [docs/30-library-pagination-status.md](docs/30-library-pagination-status.md). Closure commit: `feat(catalogue): close library pagination follow-up` (resolve with Git). Use the release executable or existing normal shortcut. Pre-existing Intake/M9.1 work remains outside this closure; no new milestone is started.



**2026-10-03 follow-up:** the ordinary Explorer profile is now imported as well; Codex's virtualized AppData had masked the initial discrepancy. All 81 ninjas include typed release year/month and the Overview shows Release Year. The normal executable is `target/release/unlimited-ninja-desktop.exe`; saved user data remains byte-identical. Read the correction at the top of [docs/29-intake-import-status.md](docs/29-intake-import-status.md) before choosing a physical database. Desktop maintenance requires explicit package/report arguments; normal launch performs no package install. Intake remains read-only.



**2026-10-03 â€” Authorized Intake import completed:** installed catalogue = 81 Ninjas + 55 Equipment sets + 49 Accessory sets. Read [docs/29-intake-import-status.md](docs/29-intake-import-status.md) for the six batches, stable identities, portable JSON/media package, conservative updates, evidence and remaining calculation limits. Intake remains read-only. Embedded seed stays 0.6.0; new installations require the generated package. The import is now committed as part of the closed Intake block (see the 2026-10-04 entry below); M9.1, described below, was closed separately by its own commit. Older authorization/status statements are historical for this import.





**2026-10-04 â€” Intake CERRADO (un Ãºnico commit `feat(intake): close initial Intake import, package updates and display normalization`; resolver su hash con Git).** Incluye la importaciÃ³n, el paquete y su actualizaciÃ³n conservadora, las fechas de lanzamiento y la normalizaciÃ³n de `display_text`; ver el estado de cierre al principio de [docs/29-intake-import-status.md](docs/29-intake-import-status.md). Las 11 excepciones de display y los 6 saltos dudosos de Susano estÃ¡n aceptados y documentados allÃ­; la aplicabilidad del Attack genÃ©rico era trabajo posterior al Intake y ya estÃ¡ **resuelta** por una correcciÃ³n independiente (`fix(filters): apply generic Attack to physical and strategy requirements`; ver [docs/32](docs/32-generic-attack-applicability.md)), que no reabre el Intake. Detalle de la Ãºltima correcciÃ³n: El Intake copiaba `source_text` a `display_text`; ahora `display_text` sustituye solo las etiquetas con evidencia del manifest por el `display_name` del registro de stats (325 de 421 bonuses, 464 clÃ¡usulas; 11 pendientes revisables, todas con matiz mecÃ¡nico real; `Defense` genÃ©rico como grupo de display; Senju y Yin-Yang reciben `display_text` en los ejemplos; **seis `MODIFY_STAT control_resistance` aÃ±adidos** a Summoning y Amenonuhoko por decisiÃ³n). `source_text`, effects, IDs, stats y assets quedan idÃ©nticos. Paquete `2026.10.04-display-text` regenerado en `data/intake/package`, **aÃºn no aplicado a ningÃºn perfil**. Ver la secciÃ³n inicial de [docs/29-intake-import-status.md](docs/29-intake-import-status.md). Los Ninjas no tienen `display_text`.

**Read [docs/CURRENT-STATE.md](docs/CURRENT-STATE.md) first, starting with its "Handoff summary".** It is the maintained handoff entry point.



**Latest closure (2026-10-03): M9.2 â€” Generator Search Sessions / Cached Ranking is accepted and formally closed** by `feat(generator): close M9.2 Generator search sessions` (resolve its hash with Git). Read [docs/31-milestone-9-2-status.md](docs/31-milestone-9-2-status.md) and [ADR-034](docs/adr/ADR-034-generator-search-sessions.md). Base: HEAD `966f416` (M9.1 closure). Equipment and Accessory Generators rank once per search, keep the ranking as a temporary Rust session and expand pages from it; totals and `Page X of Y` come from the first answer; no Generator command holds the catalogue lock; the controller lives in `App`. Known limits: a very wide query ranks for seconds (about a minute for the widest every-composition Equipment query tried by hand), one ranking at a time; a ranking over its work limit is partial and flagged; the page total can be very large. No other work is started; wait for the user's next objective.



**Previous closure (2026-10-03): M9.1 â€” Equipment Generator UX Alignment is accepted and formally closed** by `feat(generator): close M9.1 Equipment Generator UX alignment` (resolve its hash with Git). Read [docs/28-milestone-9-1-status.md](docs/28-milestone-9-1-status.md). Equipment: existing structural cursor pages (20/page) replace the visible page and retain visited pages; one Stage Profile in canonical order, compact expanded header, requested Profile 1 totals only when closed; four Concrete Variants/page with independent remembered profile expansion/page, no deliberate scroll/focus; confirmed singleton representatives include existing Builder previews. Two final corrections belong to the closure: `Composition` is `Standard compositions` (`6`, `4 + 2`, `2 + 2 + 2`, selected by default) plus a collapsible `Advanced compositions` section (the pool's other compositions, with a search-space warning; the query always carries the concrete selection and an empty one is never sent), and the Equipment Builder Library hover preview opens on the lowest registered stage that satisfies the active filters. No new DTO fields/commands, engine/DP/reference or gameplay changes. M8/M8.1/M9 remain closed. No new sets, Search Pool or other milestone is started; wait for the user's next objective.



**Latest update (2026-10-01): M9 â€” Accessory Generator is accepted and formally closed**, including implementation and every UX follow-up, by `feat(generator): close M9 Accessory Generator`. Resolve its hash with `git log`; the closure includes all previously uncommitted accepted rounds. **The authorized M9.1 UX follow-up is accepted and closed as described above; no later work is authorized.** Read [docs/27-milestone-9-status.md](docs/27-milestone-9-status.md) and [ADR-033](docs/adr/ADR-033-accessory-combination-generator.md) before changing it.



**Accepted UX invariants:** 10 Structural Combinations/page with Previous / Page X of Y / Next above/below and no Load more; exact global structural count only with `order_complete`, otherwise At least N / Search incomplete; page-scoped profile/variant aggregates. Collapsed card = four-family grid + Full Set/counts + **Criteria Â· Profile 1** from existing canonical DTOs; expanded card = compact structural context and no redundant grid/summary. One Stage Profile and one Concrete Variant visible with Previous/Next, disabled boundaries, original ordering, independent remembered session selections/expansion and cached six-item backend windows. Confirmed single variant defaults open but Hide/Show remains; reuse representative/previews, no N+1. **No deliberate navigation scroll or focus transfer.** Preserve compact independent accessible Search settings, granular profile/physical-piece information, visible-variant Open in Accessory Builder and Save as Accessory Loadout.



**Architecture:** exact solver over four active pair units, classes with exact multiplicities and DP, Full Set resolved from the eight piece stages by shared selectors, counts/unranking per profile and exact dominance witness; `accessory_generator_reference` is a test oracle only. Contribution source and Relevance remain explicit query dimensions. Pack **0.6.0**, data/assets/schemas and user-data migrations unchanged. Closure checks: 278 frontend tests, 31 relevant Rust tests, fmt/workspace Clippy, Prettier/TypeScript/build, Tauri debug and isolated M9 desktop smoke pass. Detailed historical differential/scale evidence remains in the report.



**Future work is documented only:** mixed/inactive pairs as Advanced with loss-of-pair-bonus/search-space warning; shared Generator Search Pool (All catalogue / Owned / Custom); Accessory set-number/distribution filters if needed. Do not implement any of them without a new user instruction.



**Previous update (2026-10-01): M8.1 â€” Equipment Generator Scalability is accepted and formally closed**, commit `feat(generator): close M8.1 Equipment Generator scalability`; the working tree was clean after it. Read [docs/26-milestone-8-1-status.md](docs/26-milestone-8-1-status.md) and [ADR-032](docs/adr/ADR-032-equipment-generator-state-aggregation.md) first. M8's observable behavior is unchanged; the engine aggregates states (stage-histogram multiset + piece-fed sums, exact multiplicities; with wanted compositions only the admitted sets' classes are enumerated), counts and unranks Concrete Variants without enumerating them, finds the dominant variant by an exact witness search and reports work in states/transitions (`order_complete = false` still means combinations may be missing: exact and incomplete). M8's placement-first solver is kept only as the test oracle (`engine::equipment_generator_reference`, Cargo feature `reference`, enabled only by the engine's own tests; no production path or fallback). Production caps: ranking 8,000,000 states / 80,000,000 transitions. Recorded limits: output-bound queries (every composition over tens of sets) may reach the caps; structure-restricted walks and `index_graph` are not composition-aware (no bottleneck demonstrated); the ranking is repeated per request; peak memory not characterized. Future work, not started: Generator Search Pool, relevance mode (`Every set must contribute...`, a visible option, never hidden pruning) and Common vs Advanced compositions.



**Previous update (2026-10-01): M8 â€” Equipment Combination Generator is accepted and formally closed**, commit `feat(builder): close M8 Equipment Combination Generator`; the working tree was clean after it. At that point **the next planned milestone was M8.1 â€” Equipment Generator Scalability** (now closed) (goal: a flow closer to Structural Combination -> Stage Profile -> Concrete Variant on demand, keeping M8's observable behavior and tests as the equivalence oracle); do not begin it, or M9 (Accessory Combination Generator, only after M8.1), without the user's go-ahead. **Known, accepted limitation:** the generator is placement-first: it enumerates concrete loadouts by DFS to discover, count and group results (`rank_structures`, `scan_combination` and `variants_window` walk placements again), combinations and profiles are keys derived at the leaves, and DTOs/evaluations are lazy; the real catalogue makes it cheap, the ranking walk is capped at 20,000,000 placements and reaching it sets `order_complete = false` (possibly missing Structural Combinations; the UI says so). Raising the cap is not the solution. The investigation (classes of criteria, counting versus enumeration, candidate techniques) is summarized in the M8 report, sections "Known limitation" and "Next milestone". The M8 description follows. It is an exact constraint solver (no score, ranking or best build) that finds complete six-piece Equipment loadouts whose aggregated static totals satisfy criteria; `criteria + candidate pool -> solver` (the pool is an explicit input; the UI uses the whole catalogue, Owned Equipment is future work); standalone/unbound; a Rust-decided listing order per level (query criteria, then progression where it applies, then a canonical key) with an inclusive cursor; every returned loadout is confirmed by `evaluate_equipment_build_for`. Results have three levels (Structural Combination -> Stage Profile -> Concrete Variant, all counted by Rust, nothing ranked or pruned as dominated; plus a composition filter that is part of the search); Concrete Variants are listed six to a page in a Rust-decided order with the builder's contextual preview on each piece; read the M8 report (including its four revisions) and ADR-031 first.



**Update (2026-09-30, later): M7 â€” Ninja selector Advanced Filters (static) is accepted and formally closed**, commit `feat(builder): close M7 Ninja selector static Advanced Filters`; the working tree was clean after it. Nothing is started: the user will define the next work separately (M8 is not defined). Do not start anything without their go-ahead. The Select a Ninja drawer has a collapsible Advanced filters section: own stats (registered attribute or growth) and static effects as `Target | Stat | Operator | Value` (Self, All allies, Allies Â· Nature, All enemies, derived from the structured `TargetSelector`), an awakening and ALL/ANY, ANDed with the simple filters; static information only, nothing persisted, pack stays 0.6.0. Read [docs/24-milestone-7-status.md](docs/24-milestone-7-status.md) and [ADR-030](docs/adr/ADR-030-ninja-static-filters.md) first.



State before M7 (2026-09-30, after M6 was closed):



- **M6 â€” Ninja Builder (with Saved Ninja Builds) is accepted and formally closed (2026-09-30)**, commit `feat(builder): close M6 Ninja Builder with Saved Ninja Builds`; the working tree was clean after it. Nothing is started: the user will define the next work separately (first, an improvement of the Ninja selector and its advanced filters). Do not start anything without their go-ahead. A small follow-up inside M6 added **Save Ninja** (Saved Ninja Builds, [ADR-029](docs/adr/ADR-029-saved-ninja-builds.md)): an explicit copy of the whole draft in `user-data.sqlite` (user migration 002), loaded back by copy, reusing the Saved Loadout rules and UI pieces. Read [docs/23-milestone-6-status.md](docs/23-milestone-6-status.md) and [ADR-028](docs/adr/ADR-028-ninja-builder.md) first. One mandatory Ninja + Equipment + Accessories in alternative `Equipment | Accessories` tabs; its own session draft (`ManualNinjaBuild`, separate from the standalone builders; Saved Loadouts are the copying bridge); Nature and Awakening; a typed, scalable Ninja selector; one Rust-built Actor; one weapon-compatibility rule (an incompatible weapon is reported and kept, never corrected); composed evaluation with NINJA/EQUIPMENT/ACCESSORY provenance, `Valid`/`Needs attention`, partial builds valid, and no final stats. Only Save Ninja writes user data; no pack change. Test only through the debug executable and its isolated data directory (`npm run test:desktop`); never open the user's real profile. The optimized release ignores the test data-directory override, so never launch it from automation.



- **M5E â€” Saved Equipment & Accessory Loadouts is accepted and formally closed (2026-09-30)**, commit `feat(builder): close M5E saved Equipment and Accessory loadouts`; the working tree was clean after it. M6 was then closed (see above). It persists the builders' drafts as user data in a separate `user-data.sqlite` (own migrations, connection and repository; no foreign keys to the catalogue; pack stays 0.6.0). Read [docs/22-milestone-5e-status.md](docs/22-milestone-5e-status.md) and [ADR-027](docs/adr/ADR-027-saved-loadouts-and-user-data.md) first. Reusable by a future Ninja Builder through `application::saved_loadouts` (list/search/get/validate/apply, copy on apply). Recorded future direction, not implemented: in the Ninja Builder, Equipment and Accessories will be alternative tabs, and switching tabs never discards the other configuration. Test only through the debug executable and its isolated data directory (`npm run test:desktop`); never open the user's real profile, which now also contains `user-data.sqlite` once the app has run.



State before M5E (2026-09-29):



- **Pack 0.6.0 is accepted and closed (2026-09-29)**, commit `feat(catalogue): close pack 0.6.0 with Jigen, Normal Attack and real assets`. It added Otsutsuki Jigen, the structured Normal Attack concept (`NinjaDefinition.normal_attack`), Nezuko/Shodai Stats Card data, the Control/Reflect resistance normalization, DoT `basis`/`timing`, 57 approved images (68 registered assets), the Senju WebP correction and the permanent asset integrity test. Read [docs/20-pack-0-6-0-status.md](docs/20-pack-0-6-0-status.md) and [ADR-025](docs/adr/ADR-025-normal-attack-resistance-stats-dot-contract-and-pack-0-6-0.md) first; The working tree is clean after the closure commit. **M5D â€” Semantic Filters for Equipment and Accessories is accepted and formally closed (2026-09-30)**, commit `feat(builder): close M5D semantic filters for Equipment and Accessories`. The working tree is clean after it. Nothing after M5D has started or been decided: wait for the user's go-ahead and objective.



- Milestones up to and including 4.1, 5A, **5B (Equipment Builder)** and **5C (Accessory Builder)** are formally closed. Izanami Accessories BASE/R1, typed `ChanceScope` (`PER_ACTIVATION` / `PER_TARGET`) and reference **pack 0.5.0** are accepted and committed (`caba37d`); they are not a milestone.

- **M5C â€” Manual Accessory Builder is accepted and formally closed (2026-09-29)**, commit `feat(builder): close M5C manual Accessory Builder`. Nothing after it has started: do not begin the next roadmap phase (advanced semantic filters, saved combinations, Ninja Builder, build combination/optimization) without the user's go-ahead and objective. Details: [docs/18-milestone-5c-status.md](docs/18-milestone-5c-status.md) and [ADR-023](docs/adr/ADR-023-manual-accessory-builder.md).

- **M5C.1 â€” Contextual Builder Previews is accepted and formally closed (2026-09-29)**, commit `feat(builder): close M5C.1 contextual builder previews` (see [docs/19-milestone-5c1-status.md](docs/19-milestone-5c1-status.md) and [ADR-024](docs/adr/ADR-024-contextual-builder-previews.md)). A possible future Equipment refinement (Set preview / Build preview switch) is recorded there and is not started. M5D (semantic filters) was then accepted and closed; nothing after it has started.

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

8. Catalogue pack 0.6.0 contains eleven definitions, typed damage/status/chance-scope contracts and separate source/display/editorial text (Izanami Equipment BASE/R1/R2, Iron Will BASE/R2, Radiance/Guren BASE, Izanami Accessories BASE/R1, Jigen with a normal attack). 68 explicit local assets. Do not regenerate prose from effects or infer relationships from filenames. Keep the executable with its bundled assets directory. ADR-018/019/020/022 also permit bounded startup upgrades of exact archived 0.1.0-0.5.0 catalogues to 0.6.0, with a consistent backup (opening the release with the real profile upgrades the user database). Check Technical runtime paths: Codex launches may see package-redirected AppData rather than the userâ€™s normal database.

9. Continue only with the next requested scope. Thumbnails, asset management, user-profile persistence, the Accessory/Ninja/Formation builders and optimizers have not been started. Preserve Rust-only game logic and the read-only command boundary.



## Original bootstrap checklist (completed for current fixtures)



Goal: begin **Milestone 1 â€” Rust Core** without touching meaningful UI yet.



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
