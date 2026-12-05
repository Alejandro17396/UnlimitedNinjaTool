# Current state — start here

**2026-12-05 · Soporte de escritorio para Windows y macOS**

La rama `codex/macos-universal` incorpora un DMG universal para macOS 14 o
posterior y conserva el ZIP de Windows x64. El mismo DMG arrancó y reabrió un
perfil con el catálogo completo en runners macOS 15 de Intel y Apple Silicon.
Queda pendiente la prueba de instalación desde una descarga en un Mac físico.
Los cambios de escritorio deben tener en cuenta ambas plataformas desde el
inicio. [Guía de desarrollo](07-development-workflow.md#desktop-compatibility) ·
[Verificación del DMG](https://github.com/Alejandro17396/UnlimitedNinjaTool/actions/runs/47551831583)

**2026-12-03 · Combate PvP aceptado y cerrado**

El usuario probó y aceptó la pantalla de combate. El commit `64e8807` recoge el simulador, el motor de estados y la edición de formaciones desde PvP. El catálogo incorpora los ocho accesorios Yin-Yang en Base y R1. Las cuatro parejas reaccionan cuando golpean al portador y el conjunto completo debilita el ataque enemigo contra él. [Motor de estados](52-motor-de-estados-pvp.md) · [Paquete Yin-Yang](../data/intake/2026-12-02-yin-yang/package/catalogue.json)

En el cierre pasaron 19 pruebas del motor y 30 de interfaz y lógica PvP. El validador del catálogo confirmó una definición y ocho imágenes en el paquete. La siguiente revisión de interfaces generales se tratará en otro chat.

**2026-11-30 · Primer golpe PvP entre dos formaciones**

En Formación, **Probar golpe** enfrenta el borrador con una formación guardada y permite atacar desde ambos bandos. La estimación identifica el componente de la habilidad, los datos PvP necesarios y la vida restante cuando se conocen los HP del objetivo. **Equipar set completo** aplica una etapa a las ranuras compatibles en los editores de equipo y accesorios. Las pruebas incluyen el cambio de Danzo a Kakashi como defensor y un encuentro en WebView2 con una base de datos temporal. [Cálculo y alcance](51-calculadora-combate-pvp.md#primer-golpe-de-la-fase-2)

**2026-11-30 · Primera entrega PvP para revisión**

Los constructores de ninja y formación permiten introducir y guardar la ficha PvP por configuración. El constructor de formación calcula la velocidad de apertura de los miembros presentes, con un rival guardado opcional. La migración 007 conserva las configuraciones antiguas con lecturas vacías. La validación focalizada reproduce 352.396.600,64 de Speed para Danzo con sus cuatro auras y comprueba la persistencia tras reabrir SQLite. El daño y la asistencia forman parte de las siguientes entregas. [Alcance, mecánicas y hoja de ruta](51-calculadora-combate-pvp.md)

El ejecutable de esta revisión está en `target/release/unlimited-ninja-desktop.exe` (SHA-256 `FD2C47C68EF60809E61E59D757F73E43C9FD8FC42331C3D7763CFABCE1F49B89`). Pasaron las pruebas focalizadas de persistencia, velocidad e interfaz. La suite Rust completa dio 1.169 pruebas pasadas, 29 ignoradas y siete fallos. Los siete se reprodujeron en el código anterior a PvP con las mismas aserciones: dos de análisis estratégico en application, tres de evidencia del catálogo en engine y dos de reparación de catálogos históricos en escritorio. La aceptación manual de la nueva pantalla queda pendiente.

**2026-11-30 · Comparador de formaciones cerrado por petición del usuario**

Formaciones vuelve a Iniciar comparación. La interfaz ofrece Equipo, Miembros y
Efectos y condiciones, selección independiente por retrato, tablas compactas,
filtros, paginación, ocultación de filas, fuentes y equivalencias DR/AIR y daño final.
Package, el inspector de requisitos, Formación aplicada e inmunidades siguen accesibles.
El alcance del cálculo es talentos y despertares.

Equipo abre en Miembros configurados y agrupa las aportaciones compartidas que
reciben los miembros reales. Según perfil permite explorar el mismo receptor
hipotético en ambas formaciones. El caso CC Resist Formation / CC Resist Madara
da 50 % / 105 % de defensa física compartida para cuatro miembros. Al cambiar
un receptor de Fuego a Viento o Sin naturaleza, el segundo equipo muestra
105 % para tres miembros y 85 % para uno. Los efectos condicionados conservan
sus fuentes fuera del subtotal confirmado.

Abrir una formación guardada en Builder carga su identidad y su versión guardada.
Guardar actualiza ese documento. La comparación conserva sus capturas hasta
que se vuelva a seleccionar la formación.

Ejecutable de prueba entregado y comprobado por SHA-256
`target/pruebas-formaciones/6919D683A861/unlimited-ninja-desktop.exe`.
Se conservan las pruebas de escritorio para los perfiles compartidos, la selección
de miembros, la apertura y guardado del mismo documento y el caso de defensa física.
En el cierre del 30 de noviembre pasaron 111 pruebas de interfaz y 44 pruebas Rust
de comparación de formaciones, la compilación de producción, la comprobación de
formato de los archivos de interfaz afectados y la revisión de espacios de Git.
Las tres pruebas de escritorio pasaron durante la entrega del 17 de noviembre.
La consulta posterior sobre la suma de equipamiento y accesorios de Sesshomaru
se resolvió como cálculo y mensaje para el usuario. Esa vista de Builder queda
como posible trabajo futuro, pendiente de una petición de implementación.

**2026-11-15 · Impacto en Acumulado, aceptado y cerrado**

Acumulado ofrece las lecturas Estadísticas y Capas de daño. La tabla mixta sustituye
una comparación original cuando la capa explica sus aportaciones y su cobertura.
El desglose permite volver a las cifras originales. Solo capas de daño recupera
la tabla breve y Enemigos muestra los efectos aplicados al rival.

Pasaron 739 pruebas de interfaz, 42 pruebas Rust de comparación y dos pruebas de
escritorio con Mitsuki y Susano en AW1 y con Naruto (6-tails mode) y Sesshomaru.
El ejecutable optimizado de esta entrega es `target/release/unlimited-ninja-damage-layers.exe`.

**2026-11-14 · Cierre de la fase de comparadores**

Individual, Acumulado e Impacto en combate están disponibles para ninjas, equipamiento
y accesorios. La tabla combina destinatarios, tema y Solo diferencias antes de ocultar
filas y paginar. Las ocultaciones se conservan al intercambiar los lados y se reinician
al seleccionar otra pareja. Cada modo y cada opción de condiciones tiene su propia lista.
El botón de ayuda explica los modos y las condiciones en español e inglés. Los cálculos,
las fuentes y los desgloses se pueden consultar desde la comparación.

Pasaron 735 pruebas de interfaz en 53 archivos. La prueba de escritorio con Naruto
(6-tails mode) y Sesshomaru verificó los tres modos, el intercambio, la recuperación
de filas y el uso con teclado. Se revisaron capturas a 1440 y 780 píxeles. El ejecutable
optimizado quedó en `target/release/unlimited-ninja-desktop.exe`. El acceso directo
habitual apuntaba a `target/release/unlimited-ninja-current.exe` al cerrar esta fase.
La siguiente intervención partirá del caso concreto que indique el jugador.

**2026-10-17: Formation Comparison V1 manually accepted and closed for now.**

Talents-only Formation comparison is complete on the common Ninja/Equipment/Accessories
Comparison engine: immutable Builder/Saved captures, Package Nature baseline, shared-profile
inspector, Applied, explicit Members, raw Effects & Actions and compact Ninja inspection.
Nature baseline deltas remain available beside qualified additions; genuine numeric UNKNOWN
stays protected. Control Offense shows separate components, without a new composite axis.
Saved Formations retain opponent context through SQLite migration 006.
Full Formation, combat simulation, final stats and scores remain outside this closure.
See [closure and validation](reports/2026-10-17-formation-comparison-closure.md).


**2026-10-11: Android master plan documented; application implementation not started.**
The user requested a resumable phase/task guide, not application changes. See
[ANDROID-PLAN.md](ANDROID-PLAN.md) for scope, dependencies, acceptance criteria, the progress
board and commit/report handoff rules. Android tools were installed and checked locally;
no native Android project, APK or application validation exists yet. All implementation
units remain pending; the next unit, when requested, is **AND-0.1**. Preserve Windows behavior
and the pre-existing unrelated working-tree changes. This handoff adds documentation only.

**2026-10-10: full-catalogue Windows x64 distribution accepted for closure.**
The CATALOGO-COMPLETO ZIP contains the current 185 definitions and 1075 media records and
initializes a new profile automatically. Existing profiles and personal data remain intact.
The original 11-definition trial ZIP is preserved unchanged; its laptop/PC test was accepted.
Shared image destinations are now installed once. See [delivery and verification](reports/2026-10-10-full-catalogue-distribution.md).

**2026-10-10: Windows x64 trial ZIP prepared for the user's laptop.**
The current release executable and its 68 reference media files are packaged without personal
data or the full exported catalogue. A new profile starts from 11 definitions; the user imports
their `.uncatalogue`, applies and reopens. The later full-catalogue ZIP is documented above.
See [delivery and validation](reports/2026-10-10-laptop-catalogue-trial.md).

**2026-10-10: offline catalogue exchange and AI guide accepted for closure.**
Manage Game Data → Updates exports the full catalogue and images to a selected `.uncatalogue`
file, previews imports, preserves local conflicts and personal data, and applies compatible
changes with confirmation and backup. Received packages are remembered. The guide export
includes examples, schema and current vocabulary. Instructions and filenames follow the
interface language: English by default, Spanish for ES. The picker selects the output folder;
no catalogue entry selection is needed. The later full-catalogue ZIP is documented above.
See [implementation and validation](reports/2026-10-10-catalogue-exchange.md) and
[ADR-047](adr/ADR-047-offline-catalogue-exchange.md). The user authorized the closing commit;
technical verification is complete and further tests on friends' computers remain field feedback.
No online publication is requested.

**2026-10-10: unified Guided Discovery for complete sets manually accepted and closed.**
Ninjas retain their existing evaluation; Equipment and Accessories use complete sets
at maximum recorded refinement, state-application filters and the shared band legend.
Weaken Enemy Attack totals count toward tanking; ATK/DEF magnitude guards and the
geometric tie-break place Flamvell and Yaksa above Sand Burial in that layer.
See [implementation and validation](reports/2026-10-10-guided-discovery-complete-sets.md). Earlier EN/ES work stays separate.


**2026-10-10: all 104 status/help entries are searchable and editable; manually accepted and closed.**
Help-only originals such as Attack Reduction now appear in GDM; edits keep their
existing identity and image without inferred mechanics. Native search/edit/restart
verification passed. See the help-only status editing report for validation.

**2026-10-10: editing original statuses enabled; manually accepted and closed.**
Existing GDM states can now be edited with their current description/image preloaded.
Status IDs remain immutable and original mechanics/control functions are preserved.
Original deletion and removal-policy unification are deferred at the user's request.
See [original editing and validation](reports/2026-10-10-original-status-editing.md). Earlier unrelated EN/ES changes stay outside this commit.



**2026-10-10: custom status registration implemented; manually accepted and closed.**

Game Data Manager has a Statuses tab for descriptive custom states: name, aliases,

description, icon, default percentage and removal policy. Ninja/Equipment/Accessories

drafts can reference them; library help uses explicit source strength or the default.

No mechanics or combat calculations are inferred. Normal revision checks, backups,

reference-protected deletion and restoration apply. See [implementation and validation](reports/2026-10-10-custom-status-management.md).

This feature is committed separately from the earlier uncommitted EN/ES work.



**2026-10-10: normal release executable and Explorer profile updated.**

User requested Hito B in the everyday app, not only review launchers. Existing normal shortcut

now runs the rebuilt `target/release/unlimited-ninja-desktop.exe`. Conservative backed-up

package installation reached the physical Explorer profile: 81 ninjas / 89 skills / 93 CC

applications, zero conflicts; saved builds/collections database byte-identical.

See [normal deployment](reports/2026-10-10-hito-b-ejecutable-habitual.md). Unrelated EN/ES work remains uncommitted.



**2026-10-10: Hito B manually accepted and closed; commit authorized.**

Application B v6 and unified Boost B v8 are integrated in the original Mechanical Impact.

One original minimum (Minor/Moderate/High/Very High) controls all five profiles;

original badges, Match and mixed-query semantics are shared. No hidden CC overrides.

The final isolated review was accepted by the user. See [closure and validation](reports/2026-10-10-control-hito-b-cierre.md).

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

Read [focused correction](reports/2026-10-09-mechanical-impact-minimo-comun-correccion.md). Earlier per-profile UI instructions below are superseded.



**2026-10-09 — Final CC policies approved and integrated; manual review pending, no commit.**

Application B v6 and unified Boost B v8 run in production Rust/Tauri/Mechanical Impact.

Five independent profiles now have actual CC bands and per-profile minima down to Minor.

Boost has one MAX reference and separate CONFIRMED/CONDITIONAL/NO/UNKNOWN contextual proof;

conditional admission is explicit and never certifies the minimum. Python remains a test oracle.

Read [final integration](reports/2026-10-09-cc-mechanical-impact-integracion-definitiva.md)

and [technical contract](48-mechanical-cc-components.md). MAX/BASE/CURRENT

parity and synthetic evolution are verified; final delivery records desktop and suite results.

Use `Revisar-Control-Hito-B.cmd` for the new `control-adaptive-review` DEBUG build with a

fresh isolated profile. Final real desktop EN/ES verification passed (47 Application / 34 Boost,

28 confirmed / 6 conditional). All catalogue hashes preserved; index empty. Await the user's manual approval before commit or closure. Hito A,

personal profiles and unrelated EN/ES work remain unchanged. All earlier “not authorized” /

“calibration pending” sections below are historical and superseded by this authorization.





**2026-10-09 — CC Boost common-reference experiment delivered; not integrated.**

See [proposal](reports/2026-10-09-cc-boost-referencia-comun-propuesta.md) and

[generated 34-source inventory](reports/2026-10-09-cc-boost-referencia-comun-resultados.md).

Separate AVAILABLE/POTENTIAL band populations below are historical and superseded for Boost.

Application B v6 stays provisionally approved and untouched. All Boost sources share MAX

references; conditions decide contextual feasibility, never a second statistical band.

MAX yields 16 High / 9 Moderate / 9 Minor. Assaulter/Supporter targets are structurally

guaranteed, Vanguard optional; Jigen remains event-gated. Coverage subweights, Boost-only

Score smoothing and confirmed-minimum semantics need approval. 18 new + 16 frozen tests

pass; reproduction is byte-identical. No definitive integration, catalogue edits or commit.



**2026-10-09 — B weights approved; focused v6 adjustments proposed outside the application.**

Read [focused verification](reports/2026-10-09-cc-B-comprobaciones-focalizadas.md).

DIRECT may be the primary focus in a mixed skill, whole OR groups remain intact, balanced

synthetics reach Exceptional, and potential Boost cannot certify an available minimum or

alter available references. Local numeric smoothing addresses tiny tie-breaking jumps.

Actual before/after bands, 32 passing experiment tests and deterministic reproduction are documented.

Await approval of adjustments before

integrating definitive CC bands. Hito A, prior Hito B and pending EN/ES changes are preserved.



**2026-10-09 — Five-profile structure approved; adaptive CC scoring explored outside the app.**

The user requires statistical composite bands, not fixed CC-count/rate/boost gates. Read

[the mathematical proposal](reports/2026-10-09-cc-adaptativo-propuesta-simulacion.md) and

[all-source experimental scores](reports/2026-10-09-cc-adaptativo-inventario-experimental.md).

Tools-only v4 compares three weight scenarios over actual Rust data, with adaptive references,

synthetic evolution, period tests, ties, small cohorts and contrast/stability sensitivity.

The capacity frontier keeps OR groups intact and all original effects visible, avoiding

non-monotonic dilution from additional CC and overcounting global coverage. 16 tests pass.

No definitive bands are integrated; existing CC diagnostics and numeric profiles remain intact.

Hito A, personal data, pending EN/ES work and HEAD `5442c532700a3c3d359fc352236b6be895eec205`

are unchanged. No commit. Review policy choices before implementing final classification.

Earlier mechanical threshold drafts are historical and superseded by this adaptive proposal.



**2026-10-09 — Mechanical Impact structural CC adaptation implemented; calibration awaiting approval.**

Five independent profiles now share Mechanical Impact: Tanking, Damage, Anti-Control,

CC Application and CC Boost. Natural Self/other-ally scopes, optional per-profile minima,

coherent mixed contexts, explanations and statistical component diagnostics are implemented.

CC bands are explicitly pending, never invented or certified by diagnostic preview. Layer only

affects Tanking/Damage; the Anti-Control Attack/Defense panic is corrected. Current Profiles

remains legacy and the separate Control evaluator is no longer a main navigation choice.

See [implementation, distributions and draft bands](reports/2026-10-09-mechanical-cc-componentes-calibracion.md),

[complete real diagnostic](reports/2026-10-09-mechanical-cc-diagnostico-catalogo.md) and

[technical contract, tests and safe review](48-mechanical-cc-components.md).

47 dealers / 34 Max boost sources (25 positive pre-skill, nine contextual); Hinata variants are

confirmed separately, with Soccer Star's documented −5 enemy-ranked reduction recognized as

restricted potential. No catalogue correction. 93 applications / 18 states / nine OR groups intact.

Final 614 frontend and 34 affected Rust tests, checks/build and isolated real desktop pass;

document 48 distinguishes the earlier full 1,018-test Rust run from final targeted verification.

Review the proposed calibration before implementing definitive bands or closing Hito B.

HEAD remains `5442c532700a3c3d359fc352236b6be895eec205`; no commit or personal database change.

Preserve unrelated EN/ES work. The separate-view Hito B status below is historical.



**2026-10-09 — Control Guided Discovery Hito B implemented; manual review pending, no commit.**

Hito A remains closed at `5442c532700a3c3d359fc352236b6be895eec205`. The authorized Hito B

reuses DiscoveryIndex/signals/stages and Guided Discovery for CC dealers and compatible supports.

AND/OR/procs stay declarative; Control orders explicit components, without a fused score.

Opening separates role, Agility and Speed; no combat simulation or invented Speed formula.

See [technical contract and isolated review](47-control-guided-discovery.md).

See [delivery, coverage and validation](reports/2026-10-09-control-hito-b-implementacion.md).

Review launcher: `Revisar-Control-Hito-B.cmd`; DEBUG binary in `src-tauri/target/control-review`.

Preserve unrelated pending EN/ES work. Do not commit until the user's manual review/approval.

The earlier “Do not activate Hito B” below is historical, superseded by this authorization.



**2026-10-09 — Declarative CC Hito A closed after manual approval.**

User authorized the complete approved Hito A. Intake now generates 93 nominal CC applications

in 51 of 89 source skills / 81 ninjas: 72 RATE_BASED, 21 DIRECT, 9 independent OR groups,

18 canonical CC identities. Rust/schema/query DTOs and typed help share the declarative contract.

Read [implementation and validation](reports/2026-10-09-cc-hito-a-implementacion.md) and

[closure, final checks and scope of the commit](reports/2026-10-09-cc-hito-a-cierre.md).

Final closure: 996 workspace Rust + 4 diagnostic tests pass (28 existing ignored),

97 Python and 601 workspace frontend tests pass; the exported commit passes TypeScript,

16 presentation/catalogue tests and core Rust all-target checks independently of EN/ES.

Final desktop queries and Hotaru EN/ES presentation pass; no review SQLite changes.

Runtime seed shares generated

Nezuko; authored seed inputs remain separate. Six batches and tracked legacy updates

retain all 93 applications and are idempotent. Review binary:

`src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`.

Do not activate Hito B, Control dealer rankings, speed formulas or combat simulation.

Manual isolated-profile review passed, including Hotaru and immunity help. Final presentation

clarifies its single 35% additional-attempt proc in EN/ES; diagnostic variant explanations

match NORMAL/SPECIAL/PUBLISHED_UNSPECIFIED. Commit title:

`feat(cc): structure and validate declarative ninja control capabilities` (resolve with Git).

Preserve the separate pending EN/ES changes. No personal database was modified.



**2026-10-08 — Ninja Generator exact progressive search accepted and closed.**

User authorized safe equivalent-context reuse, resumable batches and explicit completeness.

The original CC250/Attack50/Weaken40 query now certifies all 490 contexts and finds 15 ninjas;

Jigen and Danzo each retain 18 families / 30,061,878 concrete builds. All 81 individual queries

match All. No exceptions, approximation or changes to canonical acceptance rules.

See [architecture, validation, performance and remaining limits](reports/2026-10-08-ninja-generator-progressive-search.md).

User validated the manual test and authorized closure:

`fix(generator): complete exact ninja searches in resumable batches` (resolve its hash with Git).

Review executable: `target/debug/unlimited-ninja-desktop.exe`. Preserve the separate

uncommitted EN/ES implementation; no unrelated backlog work is authorized.



**2026-10-08 — Shared interface language EN / ES implemented; user review pending.**

Authorized scope: existing UI dictionaries and shared presentation only, no completion of

every screen. Topbar EN / ES selector persists the preference and changes live presentation

without clearing state or rerunning searches/evaluations. Added 1,418 Spanish resources;

57 keys/formats intentionally preserved. English dictionaries, game content, Rust and IPC

contracts unchanged. HEAD is still `f1cfc2c`; this delivery is uncommitted.

See [delivery, validation, executable and translation backlog](reports/2026-10-08-ui-language-first-layer.md).

590 distinct frontend cases verified across the full suite and final targeted additions;

TypeScript/Prettier/frontend build/Tauri DEBUG build and five real desktop tests pass.

Review executable remains `src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`,

rebuilt 2026-10-08 06:55:34 Europe/Madrid. Wait for manual feedback; no automatic commit,

inline text migration, game-content translation or mechanical follow-up work.



**2026-10-08 — ATK/DEF reference Current / Adjusted 25%, model v5, manually accepted.**

User authorizes closure above v4 `9aebada`: `feat(strategy): add selectable ATK/DEF reference calibration`.

Current remains default; accepting the selector does not make Adjusted the default calibration.

Only six defensive vector reference populations change; scalar layers, Damage, legacy and gear

keep their calculations. Full catalogue/Selected period, Match, cards and lazy Why use the same policy.

See [contract, results and review instructions](reports/2026-10-08-atk-def-reference-calibration.md).

980 Rust tests, 577 frontend tests validated (one prior timeout passed on isolated retry),

Clippy/TypeScript/formats/DEBUG build/real smoke pass. The accepted v4 checkpoint below remains historical truth.



**2026-10-08 — Ninja Mechanical Impact v4 accepted and closed by explicit user authorization.**

Closure commit: `feat(strategy): close Ninja mechanical impact discovery`, above independent

B1/B2 checkpoint `8f611c9`. No functional changes during closure. See

[closure, acceptance and explicit backlog](reports/2026-10-08-mechanical-discovery-closure.md).

977 Rust and 576 frontend tests, Clippy/TypeScript/formats/DEBUG build/real smoke pass.

Han's specialized compatible contribution remains valid High; no coverage penalty added.

Next work is NOT started: offensive Control, Equipment/Accessories mechanical migration,

and the reported confusing Kind/Evaluation transition (gear forces Current Profiles while

Mechanical Impact remains visible/disabled). Gear retains its legacy behavior.

User will authorize the next scope separately; do not open another chat or remove legacy automatically.



## Historical progress notes — closure above supersedes pending-review/commit states



**2026-10-08 — ATK/DEF Tanking ordinal balance/combination, model v4; review pending, no commit.**

User approved counterpart penalty (absence or gap>2), two Moderate+ → at least High, two High+

→ at least Very High. DEF channels form one mechanism. Applies to coherent Tanking witnesses

and real filtering/sorting; no component population/threshold or Damage/legacy/gear change.

Read [policy and delivery](reports/2026-10-08-defensive-vector-bands.md).

Validation v4: Rust 977 passed / 0 failed / 26 ignored; frontend 576 passed; Clippy,

TypeScript, formats, bundled DEBUG build and real Mechanical discovery smoke pass.

Review executable at the established path rebuilt 2026-10-08 04:21:21 Europe/Madrid.

Historical v3 counts/checks below predate this new defensive classification.



Latest manual feedback accepts the model; final display correction labels every Mechanical profile badge

with Self or Ally in cards and Why so recipient remains explicit while scrolling. Frontend-only;

no mechanical/query/band/order change. No final commit.



**2026-10-08 — flexible match and ordinal ordering implemented; manual review pending, no final commit.**

Read [flexible matching delivery](reports/2026-10-08-mechanical-flexible-match.md).

Ninja model v3: All or At least K of N; every selected contribution must remain positive in one coherent

context/pair. Cards/Why expose fulfillment and below-minimum requirements. Very High+ minimum added;

ordering uses met count then counts of ordinal bands, no weighted sums. Comparable Anti-Control role

positions are secondary, never a role band or a rank of a lower joint value. Legacy/gear/populations unchanged.

Validation: 973 Rust tests, 576 frontend tests, Clippy/TypeScript/formats/DEBUG build and three real

desktop smokes pass. Same manual executable rebuilt at 2026-10-08 01:46:00 Europe/Madrid.



**2026-10-08 — UX + release cohorts implemented for manual review; no final commit.**

User authorized finishing the current Ninja milestone with these two steps; offensive Control and gear

mechanical migration remain deferred to a later chat. Growth is explicitly outside the comparison model.

- Common Kind/Evaluation navigation; Ninja model/filters retained when visiting gear; old compact split-panel layout restored.

- Ordered band legend: Minor gray, Moderate blue, High turquoise, Very High violet, Exceptional gold.

- Ninja release year/month filter plus Full catalogue / Selected period benchmark; dated references use MAX and all original normalization defaults.

- Release/role filters never restrict compatible allies. Unknown dates are explicit; all81 current Ninja dates are complete.

Read [UX/cohort delivery](reports/2026-10-08-mechanical-impact-ux-cohorts.md) and

[period population report](reports/2026-10-08-mechanical-cohorts.md). Model `ninja-mechanical-discovery-v2`.

Use the same manual DEBUG: `src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe`.

HEAD remains checkpoint **`8f611c9f7923f6659be0d882d091be8e106ff361`**. Await manual review before committing or opening future migration work.



## Initial mechanical review delivery (2026-10-07)



**2026-10-07 — Mechanical Impact discovery: review milestone implemented; manual review pending, no final commit.**

Checkpoint B1/B2 is **`8f611c9f7923f6659be0d882d091be8e106ff361`** (`feat(strategy): expose mechanical impact evidence`).

New work stays above that checkpoint on `feat/milestone-1-rust-core`. Do not commit it before the user's UI review.

Read [docs/46](46-mechanical-impact-discovery.md), the [mechanical population report](reports/2026-10-07-mechanical-impact-populations.md)

and the [review delivery report](reports/2026-10-07-mechanical-impact-discovery.md).

- Ninja review evaluation: Mechanical Impact / Current Profiles. Gear and offensive Control remain legacy.

- New general opponent floor over exact selector classes, with separate matchup maxima/scenarios. No enemy meta weights or best-opponent assumption.

- Self/real compatible Ally/whole-query Any/coexisting Self+Allies; context-coherent AND. Nature remains a controlled discovery hypothesis.

- MAX effective populations separated by side/metric. Tanking/Damage best independent layer; no breadth lift, HP points or vector sum.

- New Why? is lazy, with registry-shared atoms, exact equivalent Nature grouping, provenance/debits and alternatives that are explicitly distinguished from query matches.

- Manual-review correction: Mechanical Impact has a viewport-bounded vertical scroll area; the existing8-card pagination is reachable in short windows. Evaluation remains above the scrolling content.

- Role output filter does not change populations/bands or ally candidates. No role power bands or misleading ranks.

- Template/None policy remains conservative and explicitly documented; no tuning by Ninja or result count.

**Manual executable:** `src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe`.

The delivery report records final checks, smokes, screenshots and performance. Phase B is not declared complete.



## Historical B1/B2 checkpoint



**2026-10-07 — Strategic Impact Phase B: B1/B2 evidence integration functionally accepted; checkpoint authorized.**

B1/B2 base: `a0346ceb3755d3c6f22ef99f9fac195ce8085d95`, branch `feat/milestone-1-rust-core`.

Read [docs/45](45-strategic-impact-evidence.md) and the [intermediate report](reports/2026-10-07-fase-b-b1-b2-evidencia.md).

- Application evidence DTO v1; real compatible catalogue ally excluding source/receiver kit,

  exact applicability groups, complete witnesses, requirements, provenance, signed components and exclusions.

- Ninja Why? loads Mechanical Impact on demand: Self / compatible ally / per-metric Self + Ally.

  Nominal metrics remain unbanded; HP separate; ATK/DEF vector; counters without points.

- Search remains legacy: no threshold/band/breadth/hybrid/query/rank/count change. Contribution

  controls and lenses stay legacy. Role filters only Ninja output, default All identical; ally pool unaffected.

- Opponent Unspecified is **provisional for B1/B2**; qualified rival effects are separate Self scenarios.

  Revisit explicit compatible-opponent policy before future B5/B6. No impact-based discovery enabled yet.

- Current selects awakening only; saved Nature is never inferred. Gear and Library badges unchanged.

Executable for manual review: `src-tauri\target\b1b2-debug\debug\unlimited-ninja-desktop.exe` (separate

directory because the previous debug executable belongs to the user's open app). Isolated smokes only.

Validation: **Rust 954 passed /26 ignored; frontend 565 passed; real Guided Discovery smokes 2/2**;

TypeScript, Clippy, rustfmt, Prettier, diff-check and Tauri DEBUG pass. Warm Why? IPC/CDP roundtrip 130–265 ms;

evidence 29–116 ms, payload 183–309 kB. Ten-case UI captures: `target/desktop-smoke-Hyb0sp/`.

B1/B2 manual review passed and checkpoint was committed as `8f611c9`; current authorized work is the separate review milestone above.



**2026-10-07 — Strategic impact projection, Phase A: ACCEPTED, CLOSED AND COMMITTED.**

Closure commit: `feat(strategy): add strategic impact projection` (resolve its hash with Git).

Based on `087135d04df4f88c4847a0525dfd3695603e3852`; read [docs/44](44-strategic-impact-projection.md),

[ADR-046](adr/ADR-046-strategic-impact-projection.md) and the [closure report](reports/2026-10-07-fase-a-proyeccion-estrategica.md).

- `engine::strategic::impact`: prepared Ninja projectors reuse SignalAtoms; Self / one actual Ally,

  Fixed or BestCompatible Nature, fixed/unknown opponent, coherent contexts and exclusion evidence.

  Nominal Direct DR/AIR and Final Damage, certified defensive CC; HP separate Survivability;

  ATK/DEF vector and associated robustness with existing certified counter coverage, no new bands.

- `application::strategic_impact`: active snapshot/Arc scorer cache, raw within-role ranks incl. zeros,

  role filter without re-normalization; legacy Ninja query preserved. Self AND Allies returns

  compatible witness pairs, no union/band or formation search.

- No UI/Tauri, thresholds, hybrid/breadth, catalogue, dependencies or persistence changes.

  Historical audits/simulation MD/JSON preserved and versioned as reproducible evidence.

  Phase B was not started at that closure; the subsequent authorized B1/B2 delivery is recorded above.

Validation: Rust workspace **947 passed /0 failed /25 ignored**, 31 new active tests; Clippy

`--workspace --all-targets -D warnings`, fmt and diff check clean. All 81 legacy profiles identical

to the simulation JSON. Release: prepare81 3.48 ms; Self81 ×6 Natures 8.30 ms (0.102 ms/Ninja),

Allies80 ×6 Natures 6.92 ms. See the closure report for scope, exclusions and real cases.



The following blocks document the previously committed milestones.



**2026-10-06 — Guided Discovery UI (Strategic Profiles): CLOSED AND COMMITTED** (closure commit

`feat(strategy): add guided discovery UI`; resolve the hash with Git; the user will run a more detailed manual test later). Read [docs/43](43-guided-discovery-ui.md) and [ADR-045](adr/ADR-045-guided-discovery-ui.md). Based on HEAD

`a15bf54` (Strategic Signals Engine closure, tree was clean). No engine, catalogue, persistence or Collections change.

- `application::strategic_discovery` (presentation over `engine::strategic`): `DiscoveryIndex` (MAX populations + BASE signals

  + cached other stages), `discover` (engine `match_profile` + `rank_matches` -> cards), `explain` (EntityProfile -> Why?),

  `CurrentStages` (Current = awakening of the user's Saved Ninja Builds, only when they agree; ambiguous/missing/unavailable

  are listed, never Max; sets have no Current — user decision), `options` (engine defaults).

- Tauri `src-tauri/src/strategic.rs`: `StrategicState` caches one index per catalogue identity `pack@version+rN` (rebuilt

  after a runtime write moves the revision); commands `get_strategic_discovery_options`, `discover_strategic_profiles`,

  `explain_strategic_profile` (read-only).

- Frontend: `GuidedDiscovery.tsx`, `strategicApi.ts`, `i18n/discovery.ts` (`dsc*` keys — `gd*` belongs to the Game Data

  Manager), entry at the top of the sidebar's LIBRARY group, Library link, Open in Library, Advanced filters link.

  Controls: profile chips (AND), Moderate/High, Awakening/stage Base|Current|Max (default Max), Contribution

  Guaranteed|Formation-aware|Potential (engine BASE default = Formation-aware), Point of view All|Carrier|Enabler|Suppressor,

  kind Ninjas|Equipment|Accessories with counts. Why?: axes + contributions + how they compare, channels with unverified

  axes, rare capabilities and counters (coverage) apart, carrier totals, Tempo secondary, not evaluated.

- Measured (real package): index 0.22 s release / 1.1 s debug once per revision; query 23 ms / 110 ms; Why? ~1 ms.

Validation: Rust workspace 916 passed / 0 failed / 24 ignored (was 901 / 23); frontend 559 passed (12 new); desktop smokes 25/25 (new Guided Discovery real-IPC smoke); Clippy `-D warnings`, rustfmt, TypeScript, Prettier clean; Tauri DEBUG build

`target\debug\unlimited-ninja-desktop.exe`. Manual smoke plan: docs/43 §16. Backlog (not started): compact Strategic Profiles summary in the Library detail (docs/43 §17).

No next milestone is started; wait for the user.



**2026-10-06 — Strategic Signals Engine (Strategic Profiles v1): ACCEPTED AND CLOSED** (closure commit

`feat(strategy): add strategic signals engine`; resolve the hash with Git).

Read [docs/42](42-strategic-signals-engine.md) and [ADR-044](adr/ADR-044-strategic-signals-engine.md); the

specification/handoff it implements is `C:\IA\STRATEGIC-PROFILES-ANALYSIS.md` (unchanged). Based on HEAD `960d529`

(tree was clean). Domain/application only: no UI, no Tauri command, no frontend, no persistence or catalogue change.

- `engine::strategic` (`crates/engine/src/strategic/`): `SignalAtom` extraction for Ninjas (`resolve_ninja`, MAX by default,

  any stage on request), Equipment (2/4/6 cumulative via `choose_bonus`) and Accessories (pairs / 8-piece via

  `select_pair_bonus`/`select_full_bonus`); availability STATIC / FORMATION / CONDITIONAL / EVENT (via `static_blocker`) and

  TEXT_ONLY records; scope classes + lenses Carrier/Enabler/Suppressor (carrier via `target_candidates`); catalogue-relative

  populations (kind × unit × axis × stat family × operation × scope class + qualification × availability), mid-rank ECDF with

  shrinkage n0 = 3, ratio-to-median guard, mode/median templates, rare capabilities (n ≤ 3), bands NONE…EXCEPTIONAL

  (all thresholds in `StrategicConfig`); peak-dominated profiles (breadth +1 band max), shapes, hybrids, Damage channels

  with unverified axes, counters with coverage (RID vs Ignore Defense, shield resistance vs shields), multi-profile AND

  queries (Moderate default, configurable). Profiles: TANKING, DAMAGE, CONTROL (CC enablement only), ANTI_CONTROL; Tempo

  secondary; nothing stored.

- `application::strategic_profiles`: `strategic_index`, `strategic_profile`, `strategic_profile_at`, `strategic_query` over

  the active catalogue.

- Manual review without UI: `cargo test -p engine --test strategic_report -- --ignored --nocapture`

  (`SP_FILTER="Name;Other"` for the "Why?" detail, `SP_TIER=GUARANTEED|BASE|POTENTIAL`).

- Review round 1 (same day): **effective carrier totals** (`EntityProfile.carrier`, docs/42 §7.1): what the unit

  itself receives from its own simultaneous static signals per exact stat/operation/cap (Hashirama-Madara DEF

  +115 = 80 SELF + 35 TEAM; AIR 70, or 110 with a Fire/Water/Earth build), one Nature at a time via

  `CarrierReach` (from `target_candidates`), unbanded, populations untouched; equals `evaluate_static` for all

  81 Ninjas x 6 Natures (test). Thresholds made explicit: query filter `DEFAULT_QUERY_MIN_BAND` = MODERATE vs

  hybrid label `DEFAULT_HYBRID_MIN_BAND` = HIGH (unchanged). Hybrid sanity check in docs/42 §10.2: 39/81 Ninjas,

  17/55 Equipment, 15/49 Accessories; 36 High+ axes are exactly their population median (tie-heavy

  distributions).

- Review round 2 (user decision): **the median value is never High** — `BandThresholds::by_ratio` needs

  `ratio > 1.0` for High (other bounds, ECDF and `DEFAULT_HYBRID_MIN_BAND` = High unchanged). 33 bands moved

  High -> Moderate (31 Ninja, 2 Equipment Control); hybrids 71 -> 50 (Ninja 20/81, Equipment 15/55, Accessory

  15/49); docs/42 §10.2.

- Deviations from the analysis listed in docs/42 §17 (qualification classes instead of per-qualifier populations, raw-value

  magnitude guard for templates, anti-sustain/anti-aid/specific CC resistance as counters, event hits unscored, Guaranteed tier).

Validation: Rust workspace 901 passed / 0 failed / 23 ignored (was 859 / 22 before this milestone); Clippy (`--workspace --all-targets -D warnings`), rustfmt and `git diff --check` clean.

suites not affected (no file there changed) and not rerun.

**Next:** Guided Discovery UI — closed (see the block above).



**2026-10-06 — Validated Ninja catalogue INSTALLED on the real profile.**

The user explicitly authorized deployment of the two validated passes from `7ae397f`, closed the

app and authorized reopening it. See [the installation record](reports/2026-10-06-instalacion-catalogo-ninjas.md).

The unchanged package `2026.10.05-ninja-semantics-2` was applied with the current conservative

Rust package CLI after a successful trial on a consistent real-profile copy: 81 Ninja definitions

updated, 185 total definitions, 1075 registered assets, zero conflicts, revision **7 -> 8**.

Mandatory pre-update backup created in the real profile; catalogue content state preserved,

user-data.sqlite byte-identical before/after/reopen, repeated installation a byte-identical no-op.

Windows package redirection was explicitly avoided using the existing Explorer window's launch

context. The reopened app's database handles confirm the physical real profile under

`C:\Users\Alex\AppData\Local\com.unlimitedninja.catalogue`; version/revision were checked read-only.

No parser/model changes, no full test-suite rerun. The 44/50 resolved fragments, all six pending

fragments and Miko Shion/Hayate&Yugao decisions remain exactly as documented; do not resolve them

without a separate user request. Historical NOT INSTALLED statements below describe the earlier

closure and are superseded by this explicitly authorized installation. Public distribution TODO

remains separate; no Game Data Manager feature was added.



**2026-10-06 — Catalogue static-clause fixes before Strategic Profiles: ACCEPTED, INSTALLED AND CLOSED**

(closure commit `fix(catalogue): structure static clauses before strategic profiles`; resolve the hash with Git).

Package `2026.10.06-catalogue-fixes` regenerated with the normal Intake pipeline: 11 Ninja definitions gain

effects (Kurotsuchi, Urashiki, Menma, Hiruko, Danzo, Sai, Human Path Pain AW1, 7-tail Fuu AW1, Hayate&Yugao AW1,

Orochimaru (Akatsuki) lowest-HP ally) or a corrected target (Jigen AW1 -> `group:ninja:hashirama_madara`); new stat

`stat:defense_shield_resistance` + rule `mechanic:defense_shield_resistance` (user-confirmed: points subtracted

from the shield coefficient, sources additive, no floor). No existing effect changed; Uchiha Sarada was already

correct (`is_main_character`). Rules in [docs/36](36-ninja-catalogue-semantics.md). Installed on the real profile

with the authorized canonical `persistence apply-package` after an identical trial on a copy: revision **8 -> 9**,

1 added / 11 updated / 2425 unchanged / 0 conflicts, mandatory backup

`catalogue-before-package-r8-20261006T171047-DKYbuo.sqlite`, user-data byte-identical, Audit 0 errors

(warnings 89 -> 87: Jigen's `TARGET_CHARACTER_UNKNOWN` and Orochimaru's pending note resolved). The Strategic

Profiles analysis outside the repo (`C:\IA\STRATEGIC-PROFILES-ANALYSIS.md`) was regenerated on revision 9.

Strategic Profiles itself is NOT started; Control/CC application stays a separate future task.



**2026-10-06 — Game Data Manager: Apply, Recovery, Archive & Assets ACCEPTED AND CLOSED** after the user's manual test (third Game Data Manager milestone, on HEAD `3aa9bb0`); closure commit `feat(data): add game data apply, recovery and assets` (resolve the hash with Git). No next work is started.

Read [docs/41](41-game-data-manager-apply.md) and [ADR-043](adr/ADR-043-game-data-manager-apply.md). Summary:

- `Draft -> Validate -> Preview -> Confirm -> Backup -> Apply` is the only way from a Draft to the catalogue: one Rust sequence (`game_data::run_write` under `GeneratorState::write_catalogue`): pure plan (`application::catalogue_apply`: optimistic lock on `base_revision`, the Draft evaluated again, the Preview's overlay validated as a whole) -> staged images installed -> mandatory labelled backup -> one IMMEDIATE transaction (`SqliteCatalogue::write_runtime`, lock checked again, revision + 1) -> retention -> snapshot/sessions invalidated (only when the revision moved). Refusals are structured (`STALE_REVISION`, `INVALID`, `NO_CHANGES`, `WARNINGS_NOT_CONFIRMED`, `CATALOGUE_INVALID`, `DELETE_*`) and change nothing.

- Create (appended), Edit (in place, identities immutable), Duplicate, Restore original (EDIT Draft from the package baseline or seed, with its image links; never invented), Archive/Unarchive (catalogue migration 004 `catalogue_content_state`: archived + modified_at; archived content stays resolvable by ID, out of every listing/pool via `CatalogueSnapshot::active`/`ActiveCatalogue`/`SharedSnapshot::get_active`; Collection members `ARCHIVED`), Delete only of unreferenced custom content. Provenance stays derived (custom = `LOCAL`, shown "Custom").

- Backups in `<data>/backups/` (`catalogue-before-<reason>-r<rev>-<UTC>-<unique>.sqlite` + JSON sidecar; keep 10 newest + newest of each of the 7 latest days; data-folder backups never pruned); Backups tab with Restore (pre-restore backup, migrated validated copy restored with SQLite's backup API as the next revision; user data never touched).

- Images: native picker from Rust only (`tauri-plugin-dialog` pinned 2.7.0 to stay on tauri 2.11.6), staging by signature/SHA-256/64 MiB in `<data>/staging` (emptied at start), installed at Apply as `<data>/assets/user/<sha256>.<ext>` = `asset:user:<sha256>`; Images panel in the Draft (Ninja PORTRAIT/STATS_CARD/SKILL_PREVIEW, piece ITEM_IMAGE).

- Accepted follow-up: pending editorial notes are shown as recorded (each note field by field, Open in JSON) and named "Unmodeled mechanics pending review" with an explanation; the code `EDITORIAL_NOTES_PENDING` and its Warning severity are unchanged.

- UI: "Enable data editing" (per-profile preference, off by default, first activation confirmed), entry badges and Show Active/Archived/All, Apply confirmation in Preview (summary, warnings checkbox, double-submit guard), result banner (revision N -> N+1, backup), Backups tab; the App drops its cached lists/Generator results after every write (no restart).

Validation: Rust 852 passed / 22 ignored (workspace), Clippy and rustfmt clean, real-profile COPY migrated and written/restored (ignored test), frontend 547 passed, TypeScript, Prettier, build, DEBUG build, desktop smokes 24/24 (new end-to-end writes smoke) plus both Ninja Generator UI smokes, native picker checked by hand on an isolated profile, `git diff --check` clean. Debug exe: `target\debug\unlimited-ninja-desktop.exe`.

**TODO kept:** Export JSON, update packs, asset GC, per-entity history; **Distribution TODO (not solved):** a new public installation must include the complete official catalogue without any manual CLI step.



**2026-10-06 — Game Data Manager: Draft, Import & Preview ACCEPTED AND CLOSED** after the user's manual test (second Game Data Manager milestone, on HEAD `5c6c3d0`); closure commit `feat(data): add game data drafts and preview` (resolve the hash with Git). No next work is started.

Read [docs/40](40-game-data-manager-drafts.md) and [ADR-042](adr/ADR-042-game-data-manager-drafts.md). Summary:

- Flow `JSON / Manual entry -> Draft -> Validate -> Preview`, and NOTHING applies it: no command writes `catalogue.sqlite`, the revision, the baseline, media, the registry or `user-data.sqlite` (Rust safety test byte for byte + desktop smoke).

- `application::draft`: `Draft {kind, mode CREATE|EDIT|DUPLICATE, target_id, base_revision, document (complete JSON text = only source of truth), origin}`; `new_draft`, `edit_draft` (stored text verbatim), `duplicate_draft` (all identities remapped, custom IDs), `import_draft` (simple canonical document or envelope `unlimited-ninja/entry` v1; assets/registry_additions reported as not available), `rebase_draft`, `evaluate` (individual `content_issues` + the Audit over an in-memory overlay filtered to the Draft; immutability of IDs/piece slots/stages in Edit; statuses INVALID > STALE_REVISION > NO_CHANGES > HAS_WARNINGS > READY), `compare_documents` (canonical diff), preview = Library `catalogue_detail` over `InMemoryCatalogue`, media (pending images), impact (saved data + other definitions), `draft_vocabulary`.

- Canonical round-trip defined (docs/40 §6; resolves the docs/39 §9 TODO): no spurious diffs on all 196 real definitions; an unchanged Edit is "No changes".

- UI: Manage Game Data tabs Audit | Ninjas | Equipment | Accessories (list/search, View, New/Edit/Duplicate Draft, Import JSON pasted or from a .json file); Draft screen Form | JSON | Validation | Preview, stale banner with re-base/reload, discard confirmation; the form is a partial editor of the JSON (Ninja simple fields, set pieces/stats per stage/bonuses, visual editor only for static MODIFY_STAT/ADD_IMMUNITY effects; everything else read-only and preserved). View opens the entry in its Library list. No Apply/Delete/Archive/Restore/Export. Drafts are in memory only.

Validation: Rust 829 passed / 21 ignored (workspace), Clippy and rustfmt clean, frontend 534 passed, TypeScript, Prettier, build, DEBUG build, desktop smokes 23/23 plus both Ninja Generator UI smokes, `git diff --check` clean.

**Next milestone (not started):** Apply + Backup/Restore + Archive + runtime write (+ complete manual editing, assets later). **Distribution TODO (not solved):** a new public installation must include the complete official catalogue without any manual CLI step.



**2026-10-06 — Game Data Manager: Foundations & Read-only Audit ACCEPTED AND CLOSED** after the user's manual test; closure commit `feat(data): add catalogue foundations and read-only audit` (resolve the hash with Git). No next work is started.

Read [docs/39](39-game-data-manager-foundations.md) and [ADR-041](adr/ADR-041-game-data-manager-foundations.md). Based on HEAD `33ef746`. Summary:

- Catalogue migration 003: monotonic `catalogue_revision` (0 = empty, existing catalogue = 1, +1 per committed write that changes the stored rows, triggers refuse lowering/removing it). `pack_id`/`pack_version` keep naming the base; the effective identity is `pack@version+rN` (`CatalogueSnapshot::identity`, revision not serialized). Equipment/Accessory session keys and Maximum's `catalogue_revision` use it.

- Runtime write path prepared, NOT exposed: `GeneratorState::write_catalogue` -> `SharedSnapshot::write` (snapshot lock held, snapshot dropped) -> `DesktopState::with_mut`; every Generator slot is invalidated with a revision floor (`CATALOGUE_CHANGED`). No command writes catalogue content.

- `ValidationIssue` (severity/code/scope/entity/content/path/message); `content_issues` = `parse_content` with typed issues; `ValidatedCatalogue::new` split into reusable checks with identical messages. Provenance derived (package baseline / seed / local, locally modified); archived deferred to migration 004 (Archive milestone).

- Read-only Audit (`application::catalogue_audit`) + command `audit_catalogue` + view **Tools -> Manage Game Data** (counters, severity/area/issue-type filters, search, detail with the pending notes' recorded text, Open in Library; pending editorial notes listed last within Warnings). `backup_with_reason` (package and repair use it). `canonical_value`/`canonical_document` public, round-trip pinned on 196 real documents.

- Audit of a COPY of the real profile: 0 errors, 115 warnings (114 pending editorial notes, 1 dangling `ninja:hashirama_madara`), all 1075 images present and matching; real profile never opened by tests.

Validation: Rust 809 passed / 21 ignored (workspace), Clippy and rustfmt clean, frontend 516 passed, TypeScript, Prettier, build, DEBUG build, desktop smokes 22/22 plus both Ninja Generator UI smokes passed, `git diff --check` clean.

**Future distribution requirement (not solved):** a new public distribution must start with the complete, current official catalogue; going from the reduced seed to the full catalogue by running CLI/scripts by hand is not acceptable.



**2026-10-06 — Library & Collections Advanced Filtering ACCEPTED AND CLOSED** after the user's manual test; closure commit `feat(library): add advanced filtering and collection editor` (resolve the hash with Git). No next work is started; fine spacing of the Collections panels is left for a future polish pass.

Read [docs/38](38-library-collections-filters.md) and [ADR-040](adr/ADR-040-library-collections-filters.md).

Based on HEAD `8b78268`. Summary:

- The side Library (Ninjas, Equipment, Accessories) and the Collection member pickers reuse the Builders' semantic filters (no engine change); filters only decide which candidates are listed, never what a Collection is.

- Ninja: Role and Combat Type facets; static effects with their target as blocks (several receiver Natures x several effects, expanded to the atomic criteria Rust evaluates, regrouped deterministically from the query); Increase/Reduce + any/at least/at most/exactly in words (translated to the signed comparison, `REDUCE_*` kinds keep their positive magnitude; "at most" refused under Match ANY); receiver Nature and enemy Nature are separate controls.

- Equipment: scope/aggregation (bonus only or cumulative)/stage/criteria. Accessories: groups united, plus the full-set evaluation named *Specific bonus* or *Full set cumulative* (already in Rust).

- Filters are application state kept while navigating (Library and Collection pickers separately, per domain), never saved; **Clear all filters** removes every criterion at once.

- Collections is a three-zone editor `Collections | Members | Available catalogue`; the three lists are paged (shared `Pager`), the catalogue pages the filtered results.

- Rust: filter commands in `src-tauri/src/library_filters.rs` over `SharedSnapshot`, option-only commands for Equipment/Accessories, `CandidateEntityDto` role/combat codes.

Validation: Rust 775 passed / 20 ignored (no Rust change after that run), Clippy, frontend 508 passed, TypeScript, Prettier, build, DEBUG build and 21/21 real-IPC desktop smokes passed.



**2026-10-06 — Ninja Order Results ACCEPTED AND CLOSED (identities and Build Families)** after the user's manual test; closure commit `feat(ninja): add result ordering` (resolve the hash with Git). No next work is started.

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



**2026-10-05 — Sort Results (Equipment, Accessories) and Ninja Maximum IMPLEMENTED and committed as an

implementation commit; awaiting the user's visual acceptance.** Read [docs/36](36-sort-results-and-ninja-maximum.md) and

[ADR-038](adr/ADR-038-sort-results-and-ninja-maximum.md). Sort is a Rust-owned order that travels with

the query (session key, rebuild, pages, variants, frozen pools); it adds extra dimensions that are

exempt from satisfaction, pruning and relevance, so valid results and counts never change (stage

profiles may split). Zero keys is the previous behavior exactly; absent values go last. `Defense

Highest/Lowest` are max/min over the catalogue's `group:defense` (no `Defense = Physical + Strategy`

stat exists). Limits: `MAX_SORT_KEYS = 4`, `MAX_SORT_DIMS = 6`; a sort whose ranking exceeds the work

cap is never applied partially (default order + reason). Ninja Maximum is its own exact engine on the

Ninja 1/64 grid: candidate restrictions limit it, thresholds/ALL-ANY/other criteria never do, a

witness is re-evaluated by the canonical evaluator, and it opens in the Ninja Builder (draft

protected). Equipment/Accessory Maximum, default Generate and the search-session contract are

unchanged. No Ninja Sort.

Validation: Rust 749 passed / 19 ignored (workspace), frontend 458 passed, Clippy/fmt/TypeScript/

Prettier clean, `git diff --check` clean, DEBUG build, Ninja Generator UI smoke passed, desktop smoke

18 of 20 passed (including the new Sort/Ninja Maximum smoke). The 2 failures were already failing at

HEAD and are unrelated to this work: the Save Ninja smoke expects migration history `[1,2,3,4]` but

Collections added migration 005, and the Formation Builder smoke uses an ambiguous `getByLabel("Nature")`

that now also matches "Enemy nature". They were left untouched (foreign to this milestone).





**2026-10-05 — Second Ninja semantics pass ACCEPTED AND CLOSED for now.**

The [second audit](reports/2026-10-05-segunda-tanda-ninjas.md) checks each of the original 50

fragments: 44 resolved (39 automatically, 5 with curated lists), 5 pending ID/membership decisions

and one insufficient `150% rate`. Gender and group membership are structured per Ninja ID;

Jinchuriki has precisely the five confirmed members. Enemy Attack immunity is bearer-local,

Penetration Resistance is multiplicative, Special Crit/Block are separate stats, and Counter/Aid

use the confirmed rules. Attacked cleanse events retain permanent immunities separately.

The full 81-Ninja package is regenerated; all original/source evidence and 104 gear definitions

remain intact, 34 real Chakra actions remain and false Chakra stays at zero. Miko Shion's

special-damage reductions and Hayate&Yugao's gender classification are separate decision items.

No real profiles or running application are updated. Final validation is recorded in the audit.

The user accepted this pass as sufficiently closed. Do not investigate or resolve its pending

items in this session or automatically in a continuation; they require a separate user request.

The regenerated package is validated but **NOT INSTALLED on real profiles**. Do not install it,

modify profiles, restart, or modify the running application without subsequent authorization.

Validation: Rust 697 passed / 15 existing ignored; Python 81 passed; frontend 439 passed,

with 23 targeted tests repeated on the final package; Clippy, TypeScript and build passed.

An isolated import and byte-identical repeated import passed. Original/source text remains intact.



The six pending fragments retain the audit's exact decisions:



- #25 **Pain Animal Path**: 150% rate no identifica la estadística; no se presume Reflect Resistance.

- #33 **Kawaki**: Yasaka Itachi no figura en los 81 ninjas; la lista conserva sus cinco miembros inequívocos.

- #35 **Uzumaki Kushina (Summer)**: Falta confirmar qué versiones de Naruto cuenta el juego.

- #37 **Kyūbi Minato**: Falta confirmar qué versiones de Kushina cuenta el juego.

- #38 **Kyūbi Minato**: Falta confirmar qué versiones de Naruto cuenta el juego.

- #42 **Indra&Ashura**: Falta confirmar si 7th Hokage & Final Sasuke corresponde a 7th hokage & shadow.



Separate decision items retain the audit's exact findings:



- **Miko Shion**: Reducción explícita de daño recibido S.Crit/S.Block por rol. Falta confirmar si se unifica con Resistance o si conserva la identidad Damage Resistance ya existente para S.Block. No se fusiona silenciosamente. Fuente: `Reduces s.block damage received by vanguard/assaulters/supporters by 15/20/25%.`

- **Miko Shion**: Reducción explícita de daño recibido S.Crit/S.Block por rol. Falta confirmar si se unifica con Resistance o si conserva la identidad Damage Resistance ya existente para S.Block. No se fusiona silenciosamente. Fuente: `Reduces s.crit damage received by vanguard/assaulters/supporters by 10/15/20%.`

- **Hayate&Yugao**: Ninja doble con integrantes de géneros diferentes. Clasificación de juego no confirmada: gender ausente y no satisface MALE/FEMALE hasta decisión.



Closure scope review: the user explicitly authorized one combined closure commit of both

validated Ninja semantics passes, including first-pass Chakra/CC normalization, defensive CC

equivalences, second-pass mechanics/selectors, regenerated catalogue, historical audits and

regressions. Closure commit message: `fix(catalogue): close validated ninja semantics passes`

(resolve the full hash with Git). The existing validation is accepted; do not rerun the full

suite for this closure. Pending decisions remain unchanged. The package is still NOT INSTALLED

on real profiles, and the running application has not been modified or restarted. No further

development follows this commit; wait for a separate user request.



The first pass below remains a historical validation record.



**2026-10-05 — Ninja catalogue semantics correction.**

User-approved parser/model corrections and full 81-Ninja regeneration are recorded in

[the before/after audit](reports/2026-10-05-correccion-semantica-ninjas.md).

Nature-qualified Chakra is separated from the actual Chakra stat; inactive Nature is NONE.

Compound modifiers, role ellipses, CC translations, categorical immunities, shield points,

Crit Damage Resistance, Continuous Recovery and typed DoT Damage are structured at conversion.

Enemy Control Rate remains literal and the shared engine derives defensive CC once, retaining

opponent qualifiers. Builders and the Ninja Generator expose optional opponent role/nature;

Advanced Filters expose scoped CC and categorical immunities. Formation Generator is still future work.

Ambiguous/new families remain explicit in `report.json.semantic_issues` and the audit for decision.

Validation: Rust 688 passed / 15 existing ignored measurements, frontend 438 passed, Python 70

passed; Clippy/fmt, TypeScript, Prettier and production frontend build passed. All 81 Ninjas are

evaluated across their available awakenings and six Natures. The package validates normally and

its installation/repeat were tested on an isolated catalogue copy. Live profiles were not updated.

Historical accepted milestone notes below are unchanged.



**2026-10-05 — Collections / Generation Pools ACCEPTED AND CLOSED.**

Continued Sonnet's work from `5a54add` on `feat/milestone-1-rust-core`.

Closure commit: `feat(collections): add generation pools` (resolve the full hash with Git).

Read [the report](35-collections-generation-pools.md) and [ADR-037](adr/ADR-037-collections-generation-pools.md).

Collections are independent user data (migration 005), with set-level all/exact stage policies,

preserved missing references and no silent fallback. Application resolves sources before generation;

Equipment/Accessories freeze pools for pages, variants and reconstruction; Ninja intersects Source,

Role and Manual and keeps its existing session-expiry behavior. All retains the catalogue pool.

The user accepted creation, domain separation, Library additions, membership management, Generator

sources and general UI behavior. Further Library filters and member-to-detail navigation are separate

future UX work. No next feature is started; wait for the user.

Automated validation: Rust **681 passed / 15 ignored**, frontend **435 passed**, Clippy/fmt,

TypeScript, Prettier and DEBUG build passed; **3 real desktop smokes passed** with isolated profiles.

Historical milestone closure notes below remain historical.



**2026-10-05 - M11 Formation Builder ACCEPTED AND CLOSED** by `feat(formation): add Formation Builder` (resolve the full hash with Git; base `68fb297`).

Read the

[M11 report](34-formation-builder.md) and [ADR-036](adr/ADR-036-formation-builder.md). A manual workspace

of up to four Ninjas (the Main is informative and locked: not a member, no build, no actor, neither source

nor recipient) evaluated together by `engine::formation::evaluate_formation`: total <= 4, Support <= 3,

Assaulter <= 2, Vanguard <= 1, one `character_id` once, `member_id` independent of the Ninja. Provenance has

source member, recipient member and the builders' technical origin; summaries are split by recipient and by

source. ALLY effects with `quantity` stay pending (`QUANTITY_SELECTION`) unless they cover every ally that

could exist. Saved Formations (user migrations **003**/**004**, document semantics: Save creates or updates the same

identity, Save As creates another) are independent of Saved Ninja Builds. `NinjaBuildEditor` is shared with

the Ninja Builder; the catalogue snapshot is shared through `SharedSnapshot`. Replace/Remove always offer

Cancel / without saving / Save Ninja Build and continue. The Saved Formation stores its identity counter

(migration 004), so a member identity is never issued again after saving and loading. Out of M11 and not

started: Formation Generator, scenarios/triggers, enemies, an editable Main or Main as actor, mechanical

positions, ALLY `quantity` certification, and the data problems of some Ninja definitions found in the manual

review (catalogue data). No next milestone is started; wait for the user.



**2026-10-05 - Ninja Generator ACCEPTED AND CLOSED.** The user accepted the final manual test

and authorized closure with `feat(generator): add ninja generator` (resolve the full hash with

Git; no milestone number assigned). Base: `dea36cb445087897e0083689daad3f99f8cc0865`.

Read the [final architecture, API, UX, measurements, validation and limitations](ninja-generator.md).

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



**2026-10-04 — Single-Stat Maximum ACCEPTED AND CLOSED.** The user manually tested and accepted the functionality, then authorized this final review and commit. Closure commit: `feat(generator): add single-stat maximum` (resolve with Git); no milestone number assigned. Equipment respects current pool/compositions; Accessories respects ActivePairs, source and relevance without thresholds. Checked exact decimal optimization, canonical Builder witness and compact Find maximum action preserve Generate and its requirements. See [final architecture, API, measurements, validation and limitations](single-stat-maximum.md). All 30 files belong to this feature or its documentation/tests; closure changes are documentation only after the successful suite and manual acceptance. **Ninja Maximum, Ninja Generator, multi-stat optimization, Owned/Wishlist/Custom Pool UI, inventory and Formation remain outside scope.** No next work is started; wait for the user. This closure supersedes the historical handoff below. The normal release executable and real profile were not updated by Single-Stat Maximum.



**Historical handoff — before Single-Stat Maximum, 2026-10-04.** Git was clean on `feat/milestone-1-rust-core`. Commits of the day, oldest first: `560d563` Intake closure (import, package, conservative updates, `display_text` normalization), `d73a3b2` docs path cleanup, `b3b8ed1` generic Attack applicability ([docs/32](32-generic-attack-applicability.md)), `8b23414` M10 status help ([docs/33](33-milestone-10-status-help.md)), `a3d7817` CC Resistance stat-versus-state correction and Guard. No milestone was open or authorized at that point.



- **User's real profile** (`%LOCALAPPDATA%\com.unlimitedninja.catalogue`): package `2026.10.04-display-text` plus the Guard update is installed (backups `catalogue-before-display-text-20261004.sqlite` and `catalogue-before-guard-wording-20261004.sqlite`; `user-data.sqlite` byte-identical). `target/release/unlimited-ninja-desktop.exe` was rebuilt after the last commit. Never install a package or open the optimized release against the real profile without the user's authorization.

- **Open items, all waiting on the user:** (1) **Reanimated Accessories FORCE** (`decrease enemies Immune Control Rate by 25%`): unchanged and unlinked; the user suspects it may raise allies' CC and will confirm in the game before it is reworded or linked to the CC Resistance reduction icon. (2) The minus-mark icon is registered as `CC Resistance reduction` per the user's observation, while the Intake manifest called it the historical CC Resistance buff, and the increase state is assumed cleansable: confirm if anything looks wrong. (3) Bubbles Technique `immune control rate` binding still needs contextual review (M10 deferral). (4) 11 accepted `display_text` exceptions (S.Block, Disable/Seal, ally CC Rate) and 6 Susano line breaks stay literal by decision ([docs/29](29-intake-import-status.md)).

- **How the pieces fit:** the Intake (`tools/intake_pipeline.py`, decisions in `data/intake/`) generates `data/intake/package/`; the app only shows what is installed in the profile catalogue, so a data change needs `plan-package`/`apply-package` (CLI `persistence`) on a copy first, then the profile. Hover help is frontend-only (`frontend/src/status-help/`); the stat-versus-state rule lives in `recognition.ts`. Validation commands are in the Validation section below.



**2026-10-04 (correction after the Intake and M10 closures):** the CC Resistance stat is no longer shown as a state in hovers (general segment rule in `status-help/recognition.ts`), the icon with the minus mark is registered as `CC Resistance reduction` and the increase shares the CC-free icon, Guard reads `CC Resistance +25% for 2 rounds` with the increase state, and Guard/Reanimated no longer bind Immune Control to CC-free State. **Reanimated is intentionally unchanged until the user confirms its in-game effect.** See [docs/33](33-milestone-10-status-help.md) and [docs/29](29-intake-import-status.md).



**2026-10-04 — M10 Contextual Status Help ACCEPTED AND CLOSED.** The user manually reviewed the UI and explicitly requested closure after correcting passive CC Resistance in Izanami/Guren. English status help covers Libraries, all Builders and both Generators; ordinary tooltips and stable embedded explanations preserve source text and applied-state help. Baseline `b3b8ed1`; closure commit `feat(status-help): close M10 contextual status help` (resolve with Git). Frontend 341/341 and isolated desktop validation passed; debug and normal release executables rebuilt. Intake/profile/catalogue/evaluator untouched. Read [M10 report and next-agent deferrals](33-milestone-10-status-help.md) and [ADR-035](adr/ADR-035-contextual-status-help.md). Guard/Reanimated `Immune Control` associations were deferred at closure; Guard was resolved afterwards and Reanimated is still pending the user's in-game check (see the correction note above); preserve M10's shared behavior. No further audit or milestone started.



**2026-10-03 — Library pagination accepted and closed:** the user approved the three main libraries after manual testing. Six entries/page, Previous/Next, global name filtering before pagination, session-preserved lists/search/page/selection and no catalogue-list scrolling; details still scroll. Frontend 288/288 and desktop 15/15 pass; debug/release are rebuilt. See [the pagination report](30-library-pagination-status.md). Closure commit: `feat(catalogue): close library pagination follow-up` (resolve its hash with Git). Existing Intake/M9.1 changes are preserved outside this closure; no new work is started.



**2026-10-03 follow-up:** Explorer launch was reproduced with the old four-ninja catalogue; the import had initially reached Codex's virtualized AppData only. The ordinary Windows profile now has the full 185 definitions, with unchanged user-data SHA-256. All 81 ninjas now have typed optional `release_year`/`release_month` from the release index, independently of source-message dates; years are 2020–2026. See the correction at the top of [the import report](29-intake-import-status.md). Use `target/release/unlimited-ninja-desktop.exe` for normal launch. Explicit desktop maintenance arguments allow package application in that launch context; ordinary launch does not install a package. Closed by the Intake commit (see the 2026-10-04 entry below).



**Latest authorized work (2026-10-03): initial Intake import completed in six mixed batches.** The installed catalogue contains **81 Ninjas, 55 Equipment sets and 49 Accessory sets (185 definitions, 174 additions)**. Intake was read-only; existing IDs/definitions and the seven saved builds were preserved. Portable package, conservative update API/CLI and media overlay: see [import report and reproduction](29-intake-import-status.md). The embedded reference seed remains 0.6.0/11 definitions; new profiles need the generated package. Closed by the Intake commit (see the 2026-10-04 entry below). The M9.1 UX work below was accepted and closed separately by its own commit; it is not part of this import. This dated authorization supersedes the older "no further work authorized" statements for this import only.





**2026-10-04 — Intake CERRADO (un único commit `feat(intake): close initial Intake import, package updates and display normalization`; resolver su hash con Git).** Incluye la importación, el paquete y su actualización conservadora, las fechas de lanzamiento y la normalización de `display_text`; ver el estado de cierre al principio de [docs/29](29-intake-import-status.md). Las 11 excepciones de display y los 6 saltos dudosos de Susano están aceptados y documentados allí; la aplicabilidad del Attack genérico era trabajo posterior al Intake y ya está **resuelta** por una corrección independiente (`fix(filters): apply generic Attack to physical and strategy requirements`; ver [docs/32](32-generic-attack-applicability.md)), que no reabre el Intake. Detalle de la última corrección: El Intake copiaba `source_text` a `display_text`; ahora `display_text` sustituye solo las etiquetas con evidencia del manifest por el `display_name` del registro de stats (325 de 421 bonuses, 464 cláusulas; 11 pendientes revisables, todas con matiz mecánico real; `Defense` genérico como grupo de display; Senju y Yin-Yang reciben `display_text` en los ejemplos; **seis `MODIFY_STAT control_resistance` añadidos** a Summoning y Amenonuhoko por decisión). `source_text`, effects, IDs, stats y assets quedan idénticos. Paquete `2026.10.04-display-text` regenerado en `data/intake/package`, **aún no aplicado a ningún perfil**. Ver la sección inicial de [docs/29-intake-import-status.md](29-intake-import-status.md). Los Ninjas no tienen `display_text`.

Last reviewed: **2026-10-05**, against the final Ninja Generator source, tests and Git history. This is the permanent entry point for continuing development without chat history. Follow linked reports/ADRs for detail; historical milestone reports are not necessarily current status.



**M9.1 — Equipment Generator UX Alignment accepted and formally closed (2026-10-03)** after the user's visual review, including two final corrections: `Composition` is now `Standard compositions` (`6`, `4 + 2`, `2 + 2 + 2`, selected by default, with a group checkbox that can be indeterminate) plus a collapsible `Advanced compositions` section holding the other compositions the pool offers (free to combine, with a plain-text warning about search space and time), and the Equipment Builder's Library hover preview now opens on the lowest registered stage that satisfies the active filters (the stage named by `MATCH`), still switchable by hand. Closure commit: `feat(generator): close M9.1 Equipment Generator UX alignment` (resolve its hash with Git). Equipment pages Structural Combinations over its existing cursor API (20/page), shows one Stage Profile, compacts open headers, shows requested Profile 1 totals on closed cards and requests four Concrete Variants/page; confirmed singleton representatives carry the existing previews to avoid N+1. The query always carries the concrete compositions selected (an empty selection cannot be searched); engine/DP/reference/identities/order/counting/caps and the generation contract are unchanged. See [M9.1 report](28-milestone-9-1-status.md). No further work is authorized.

**M9.2 — Generator Search Sessions / Cached Ranking accepted and formally closed (2026-10-03)** after the user's manual review, including deliberately wide queries (Equipment with every composition and a loose criterion, Accessory with loose criteria and hundreds of thousands of pages). Closure commit: `feat(generator): close M9.2 Generator search sessions` (resolve its hash with Git). Both Generators rank the Structural Combinations of a query once (`rank`), keep the compact ranking (36 B Equipment / 24 B Accessory per combination) as a temporary Rust search session (one per Generator, latest request wins, one ranking at a time through a shared `ComputeGate`) and expand each page from it (`combinations_slice`) without ranking again; the page total and `Page X of Y` are known from the first answer; the Generator commands no longer hold `DesktopState`; the search controller lives in `App`, so an answer is not lost when the view is left. Measured: a page after the first costs 6-21 ms instead of repeating the ranking (113 ms to 8.6 s). Known limits (documented, accepted): the first answer of a very wide query takes as long as its ranking (seconds; about a minute for the widest every-composition Equipment query tried by hand) with a transient memory peak of up to ~1.6 GB, one ranking at a time; a ranking that reaches its work limit is partial and flagged; the page total can be very large and the pager stays Previous / Next. See [M9.2 report](31-milestone-9-2-status.md) and [ADR-034](adr/ADR-034-generator-search-sessions.md). No further work is authorized.





**M9 — Accessory Generator accepted and formally closed (2026-10-01)** after the user's final manual review, including every UX follow-up. Closure commit: `feat(generator): close M9 Accessory Generator` (resolve its hash with Git). Pack remains **0.6.0**; the authorized M9.1 UX follow-up is described above. See [M9 report](27-milestone-9-status.md) and [ADR-033](adr/ADR-033-accessory-combination-generator.md).



**Accepted Accessory UX to preserve:** Structural Combinations 10/page with controls above/below, exact ranking total only with `order_complete`, otherwise honest incomplete wording, page-scoped profile/variant aggregates; collapsed grid and **Criteria · Profile 1** from existing canonical DTOs, compact header without redundant grid/summary when expanded; one Stage Profile and one Concrete Variant visible with Previous/Next, session selections/cache, six-item backend windows; confirmed singleton auto-open/hide/show from representative/previews without N+1; **no navigation auto-scroll/focus transfer**; compact independent Search settings radio groups. All detailed bonus/piece information and visible-variant Open/Save remain. The closure includes all accepted UX work; do not revert these decisions in a future session.



## Handoff summary — read this first (2026-10-05)



| Topic | State |

| --- | --- |

| Git | Latest closure: **Ninja Generator**, `feat(generator): add ninja generator` (2026-10-05; resolve hash with Git). Previous closure: Single-Stat Maximum, `dea36cb445087897e0083689daad3f99f8cc0865`. Branch `feat/milestone-1-rust-core`; no next work started. |

| Latest closure | **Ninja Generator**, accepted and closed. Explicit pools/context multiselection, exact compressed families/counts, requested-dimension profiles and lazy compatible complete builds. Valid-result identity grid (10/page), visual pieces/shared hovers, inline read-only inspection and exact Builder draft opening with preserved navigation. See [final report](ninja-generator.md); static-only scope and deferred features are explicit. |

| Previous milestone closure (M9.1) | **M9.1 — Equipment Generator UX Alignment**, accepted and closed 2026-10-03, [report](28-milestone-9-1-status.md). One visible Stage Profile, compact open structure, requested Profile 1 criteria summary when closed, four Concrete Variants/page and confirmed singleton auto-open/hide without IPC; existing 20-item structural cursor pages replace the visible page and received pages are reusable; session state and Open/Save remain. `Composition` = `Standard compositions` (`6`, `4 + 2`, `2 + 2 + 2`, selected by default) + collapsible `Advanced compositions` (the other compositions of the pool, with a search-space warning; an empty selection is never sent). The Equipment Builder Library hover preview opens on the lowest matching registered stage. Minimal Application preview presentation only; engine unchanged. |

| Historical closure (M9.2) | **M9.2 — Generator Search Sessions / Cached Ranking**, accepted and closed 2026-10-03, [report](31-milestone-9-2-status.md), [ADR-034](adr/ADR-034-generator-search-sessions.md). Engine: `rank()` + `combinations_slice()` over a compact `StructuralRanking`, `combinations_page()` kept as the cursor wrapper/oracle. Application: `search_session` (`SearchSlot`, `ComputeGate`, `SearchPageDto`), `EquipmentSearch`/`AccessorySearch`, `start_search`/`search_page`. Tauri: `generators.rs` (shared snapshot, new search/page commands, no catalogue lock). Frontend: `generatorSearch.tsx` shared lifecycle in `App`; exact `Page X of Y` from the first answer; Stop/Load more removed. Supersedes the M8.1 note that the ranking is repeated per request. |

| Previous milestone closure | **M9 — Accessory Generator** (2026-10-01, [report](27-milestone-9-status.md), [ADR-033](adr/ADR-033-accessory-combination-generator.md)): an exact constraint solver for COMPLETE eight-piece Accessory loadouts with the four pairs active (`engine::accessory_generator`), as Structural Combination (the set of Force, Chakra, Agility and Power, in that order; the Full Set is derived from `[A, A, A, A]`) -> Stage Profile (the stage of each pair bonus and of the full-set bonus, resolved by the shared selectors `select_pair_bonus` / `select_full_bonus` extracted from the evaluator, plus the query totals) -> Concrete Variant (the exact `ManualAccessoryLoadout`, supporting several pieces per `(set, slot)`). The unit is the PAIR (four independent pair units, classes with exact multiplicities, a full-set tracker of the piece stages, backward counts and unranking per profile, exact dominance witness), with a visible Contribution source (`Set bonuses` default / `Total accessory contribution`) and a visible Relevance mode (`Any valid combination` default / `Every set contributes`, comparator-aware, per distinct set). Mixed/inactive pairs are outside this search (future work, Advanced). Independent exhaustive reference + differential suite (0 discrepancies), scale harness up to 60 synthetic sets, view **Accessory Generator** with Open in Accessory Builder and Save as Accessory Loadout. Pack stays 0.6.0. |

| Previous milestone closure | **M8.1 — Equipment Generator Scalability**, implemented and accepted by the user after review, closed 2026-10-01. Same results, order, counts, representatives, cursors, pages and UX as M8, computed by aggregating states instead of enumerating concrete placements (ADR-032, `docs/26-milestone-8-1-status.md`): a dynamic program over the six slots (state = the multiset of `(set, stage)` cells + the running sums of the piece-fed criteria, exact multiplicities); with wanted compositions a state is extended only by the classes of the sets the composition still admits; variant counting and windows no longer enumerate variants (backward counts and unranking); the dominance witness is an exact search on the same graph; work caps are in states and transitions (ranking 8,000,000 / 80,000,000, one combination or profile 4,000,000 / 40,000,000) and `order_complete = false` still means combinations may be missing (exact and incomplete, never approximate). M8's solver is frozen as the test oracle (`engine::equipment_generator_reference`, Cargo feature `reference`, enabled only by the engine crate's own tests; no production path, no fallback). Main result: 40 synthetic sets with the usual compositions and `Attack >= 40` went from 87.9 million to 5.56 million ranking transitions (same 10,882 combinations, from the cap to complete); the 40-set bonus-only query that M8 could not approach is answered with 1.4e5 states. Known, recorded limits: queries with every composition over tens of sets can have output-bound sizes and reach the caps; the structure-restricted walks and `index_graph` could use a composition-aware enumeration if they ever show a bottleneck; the ranking is repeated per request (stateless, no cache); peak memory was not characterized rigorously. Pack stays 0.6.0. |

| Previous milestone closure | **M8 — Equipment Combination Generator**, implemented 2026-09-30, accepted by the user after manual testing and closed 2026-10-01. A new **Equipment Generator** view: an exact constraint solver that finds complete six-piece Equipment loadouts whose aggregated static totals satisfy criteria (ALL/ANY), for any distribution of the six slots between sets (`6`, `4 + 2`, `2 + 2 + 2`, `3 + 3`...). It is not an optimizer: no score, ranking or "best build". `criteria + candidate pool -> solver`: the pool is an explicit input (`EquipmentSelection`s, each validated by `check_equipment_selection`); the application and UI use the whole catalogue as the pool (`engine::equipment_pool::catalogue_pool`); an Owned Equipment inventory is future work and would be another pool producer. Standalone/unbound like the Equipment Builder (no Ninja, no weapon compatibility). A Rust-decided listing order at each level (the query's criteria in the order defined, then progression where it applies, then a canonical key; combinations only by their best reachable query vector and a canonical structural key), inclusive cursor, exact `has_more`, safe pruning only; every returned loadout is confirmed by `evaluate_equipment_build_for`. **Results have three levels, all decided by Rust**: a *Structural Combination* (only which sets take part and how many pieces each gives, sorted by set id; BASE/R1/R2 are not part of it), its *Stage Profiles* (the mechanically different results stages produce: the bonuses really active at their effective stage by `select_set_bonuses` plus the totals of the criteria asked, so direct piece stats the query reads are part of the identity) and their *Concrete Variants* (the exact piece and stage per slot), all kept and listed on demand six to a page in Rust's listing order (the query's criteria in the order defined, then piece-stage progression, then a canonical key; `variants_window`, no accumulation, nothing ranked; combinations are ordered by the best query vector their profiles reach then a canonical structural key, never by stage, and profiles by query vector, effective-stage progression and a canonical key), each piece with the Equipment Builder's own contextual preview of that exact loadout. Counts are explicit at each level (`structural combinations`, `stage profiles`, `concrete variants`; "at least" when a scan reached its cap). The representative of a profile is a variant at least as good as every other in every static contribution if one exists, otherwise trade-offs are reported and nothing is ranked; no dominance pruning; a composition filter (`2 + 2 + 2`, `4 + 2`... derived from the pool, multi-select) is part of the search and its pages. Three read-only commands (`get_equipment_generator_options`, `generate_equipment_loadouts`, `list_equipment_profile_variants`); the variant shown opens in the Equipment Builder (a copy) or is saved with the existing Saved Loadouts. **Known limitation at M8's closure (solved by M8.1):** the search was placement-first: it enumerates concrete loadouts by DFS to discover, count and group results, `rank_structures`, `scan_combination` and `variants_window` walk them again, and Structural Combination and Stage Profile are keys derived at the leaves, not generated entities, while DTOs and canonical evaluations are materialized lazily. The cost is low for the present catalogue (about 0.15 s in release for the whole example query). The ranking walk is capped at 20,000,000 placements: reaching it sets `order_complete = false`, the search may be incomplete and valid Structural Combinations may be missing, and the UI says so; raising the cap is not the solution. Pack stays 0.6.0. See the [M8 report](25-milestone-8-status.md) and [ADR-031](adr/ADR-031-equipment-combination-generator.md). |

| Earlier milestone closure | **M7 — Ninja selector Advanced Filters (static)**, implemented, accepted by the user after manual testing (target and Nature filters) and closed 2026-09-30. The Select a Ninja drawer has a collapsible Advanced filters section: own stats (registered attribute or growth) and static effects as `Target | Stat | Operator | Value` (targets Self, All allies, Allies · Nature and All enemies, derived from the structured `TargetSelector`; an inexpressible target never matches a broader one), an awakening and ALL/ANY, ANDed with name, Role and Combat type. Static means what the engine already says (`static_blocker` was extracted from `apply_effect` and is shared); triggers, turns, attacks, chance, stacks and combat states are not searched. Two read-only commands (`get_ninja_filter_options`, `filter_ninjas`); nothing persisted; pack stays 0.6.0. See the [M7 report](24-milestone-7-status.md) and [ADR-030](adr/ADR-030-ninja-static-filters.md). |

| Previous milestone closure | **M6 — Ninja Builder** (with Saved Ninja Builds), implemented, accepted by the user after visual review and closed 2026-09-30. One Ninja (mandatory) + Equipment + Accessories in alternative `Equipment | Accessories` tabs, with its own session draft (`ManualNinjaBuild`, separate from the standalone builders; Saved Loadouts are the copying bridge), Nature and Awakening, a typed Ninja selector, Rust-built Actor, weapon compatibility, composed evaluation with NINJA/EQUIPMENT/ACCESSORY provenance, `Valid`/`Needs attention`, and no final stats. Pack stays 0.6.0. The draft is session-only; **Save Ninja** (a small follow-up, [ADR-029](adr/ADR-029-saved-ninja-builds.md)) stores an explicit copy of the whole draft in `user-data.sqlite` (user migration 002) and loads it back by copy. See the [M6 report](23-milestone-6-status.md) and [ADR-028](adr/ADR-028-ninja-builder.md). |

| Previous milestone closure | **M5E — Saved Equipment & Accessory Loadouts**, accepted by the user and closed 2026-09-30: the builders' drafts can be saved, searched, applied (copy, no live link), renamed, updated from the current draft, duplicated and deleted. They are the first user data and live in their own `user-data.sqlite` (own migrations, connection and repository; no foreign key to the catalogue; catalogue import/repair/backup never open it). Complete/Partial, at least one piece, names trimmed, non-empty, at most 80 characters and repeatable, stale loadouts kept as `Needs attention` and never coerced or partially applied. Pack stays 0.6.0; `Temporary build` and the neutral footer `Persistent catalogue` stay. See the [M5E report](22-milestone-5e-status.md) and [ADR-027](adr/ADR-027-saved-loadouts-and-user-data.md).

| Closed milestones | **M11 — Formation Builder** (2026-10-05, `feat(formation): add Formation Builder`, [report](34-formation-builder.md), [ADR-036](adr/ADR-036-formation-builder.md)), M1, M2A + M2, M3, M4, M4.1, catalogue refinement, M5A, **M5B (Equipment Builder)**, **M5C (Accessory Builder)**, **M5C.1 (Contextual Builder Previews)**, **M5D (Semantic Filters for Equipment and Accessories)**, **M5E (Saved Equipment & Accessory Loadouts)**, **M6 (Ninja Builder with Saved Ninja Builds)**, **M7 (Ninja selector Advanced Filters, static)**, **M8 (Equipment Combination Generator)**, **M8.1 (Equipment Generator Scalability)**, **M9 (Accessory Generator)** and **M9.1 (Equipment Generator UX Alignment)**. |

| Accepted, not a milestone | **Izanami Accessories BASE/R1** in the catalogue, typed **`ChanceScope`** (`PER_ACTIVATION` / `PER_TARGET`) and reference **pack 0.5.0**. |

| Reference pack | **0.6.0** (accepted and closed): eleven definitions (four ninjas: Natsu, Nezuko, Shodai, **Otsutsuki Jigen**; three Equipment sets: Yin-Yang, Izanami, Iron Will; four Accessory sets: Senju, Radiance, Guren, Izanami) and **68 registered assets** (was 11). Databases matching the archived 0.1.0-0.5.0 packs upgrade with a backup; anything else is preserved. 0.5.0 is frozen as `src-tauri/fixtures/reference-0.5.0.json`. |

| Accepted, not a milestone | **Pack 0.6.0**, accepted after the user's visual review and closed 2026-09-29: Otsutsuki Jigen, the structured **Normal Attack** concept, Nezuko/Shodai Stats Card data, Control/Reflect resistance normalization (new `stat:reflect_resistance` and `stat:attack_reduction_resistance`), DoT `basis`/`timing`, 57 approved images, the Senju WebP correction and the permanent asset integrity test. See [pack 0.6.0 report](20-pack-0-6-0-status.md) and [ADR-025](adr/ADR-025-normal-attack-resistance-stats-dot-contract-and-pack-0-6-0.md). |

| Previous milestone closure | **M5D — Semantic Filters for Equipment and Accessories**, accepted by the user and closed 2026-09-30: Advanced Filters drawer (draft/applied), applied-filters summary, match explanation and read-only Rust queries over existing sets (`filter_equipment_sets`, `filter_accessory_sets`). Equipment: one query (threshold 2/4/6, bonus only or cumulative, stage, criteria, Match ALL/ANY). Accessories: independent filter groups, at most one per scope; a pair projects only its two slots by default (optionally the entire set), a full set always eight; groups are united and deduplicated in Rust with every match reason kept; ALL/ANY only inside a group. Semantic filtering only: no optimizer, no mixing of sets, no ranking, no persistence, no query language. Pack stays 0.6.0. See the [M5D report](21-milestone-5d-status.md) and [ADR-026](adr/ADR-026-semantic-filters.md). Previous closure: M5C.1, [report](19-milestone-5c1-status.md) and [ADR-024](adr/ADR-024-contextual-builder-previews.md). |

| Possible future refinement (not started) | Equipment Current Loadout: an optional **Set preview / Build preview** switch (inspected piece's set versus all active bonuses of the build). Deferred by the user until after more use; no toggle exists. See ADR-024. |

| Next step | **M9, M9.1, M9.2 and the Intake block are accepted and closed. Wait for the user to define the next objective; do not start another milestone.** Future work only: mixed/inactive Accessory pairs as Advanced (loss of pair bonuses and potentially much larger search space), shared Generator Search Pool (All catalogue / Owned / Custom), Accessory set-number/distribution filters. Equipment-specific relevance and Common vs Advanced compositions from ADR-032 remain separate future decisions. **Generic Attack applicability is resolved** by a later, independent correction (`fix(filters): apply generic Attack to physical and strategy requirements`, see [docs/32](32-generic-attack-applicability.md)): `Attack` counts toward Physical and Strategy Attack requirements (always per contribution type) in the semantic filters, the Ninja Filter and both generators, without changing the ledger, the catalogue or the Intake. |

| Does not exist yet | Main Character editing, Formation Generator/optimizer, profiles (Saved Equipment/Accessory Loadouts exist since M5E, a single-Ninja session build since M6 and Saved Ninja Builds since the Save Ninja follow-up), backup/export of user data, final HUD stats, ScenarioEvaluator, ranking/"best build" optimizer, a Ninja generator, mixed/inactive pairs in the Accessory Generator, an owned-Equipment inventory. |

| Pending and outside every closure so far | Images for content that does not exist yet (the catalogue still has no other definitions; Hashirama & Madara is only a reserved reference). Semantic filters over conditional/triggered effects, statuses, targets or piece stats: not part of M5D. A runtime smoke of the optimized release executable: it ignores the `UNLIMITED_NINJA_TEST_DATA_DIR` override (a debug-build facility), so launching it from automation would open the real profile; it needs a profile redirection that is proven safe first. Ninja selector filters over triggered effects, statuses, immunity presence, a per-Nature total including All allies and a Rating criterion: outside M7 (see the M7 report, "Limits"). A runtime smoke of the optimized release is still open (see above). |



### Notes for the next session



- The user reviews visually before acceptance and asks for commits explicitly. Implementation, acceptance and the closure commit are separate steps. Never commit before acceptance; never start the next milestone unprompted.

- `docs/CURRENT-STATE.md` (this file) is the handoff entry point. Detail lives in [ADR-022](adr/ADR-022-typed-chance-scope-and-izanami-accessories.md) and [Izanami report](17-izanami-accessories-status.md) (latest), [M5C](18-milestone-5c-status.md) with [ADR-023](adr/ADR-023-manual-accessory-builder.md) (latest closure) and [M5B](16-milestone-5b-status.md) with [ADR-021](adr/ADR-021-manual-equipment-builder.md) (the builder pattern M5C followed).

- The user launches the app themself. Opening the optimized release with the real Windows profile upgrades their SQLite catalogue (with a `catalogue-before-m4-1-*.sqlite` backup). Test through the debug executable and its isolated data directory (`npm run test:desktop`) unless the user asks otherwise. Rebuild the debug executable first (`npm run tauri -- build --debug --no-bundle`); if that build fails once without a clear cause, retry it.

- Windows/PowerShell 5.1 pitfalls seen in practice: `Set-Content -Encoding utf8` writes a BOM (write commit messages and data files with .NET `UTF8Encoding($false)` and pass `git commit -F file`); a helper function named `R` collides with the `r` alias; `node` is not on the Git Bash PATH; use `cargo test --workspace --no-fail-fast` to see every failure. Git reports LF/CRLF normalization warnings because of `core.autocrlf`; they are expected.

- Do not commit incidental changes to `data/tests/reference-test-report.json`. Run the Python cases through `run_one` (see Validation) rather than the script's `main()`.



### M5C — Manual Accessory Builder (accepted and closed 2026-09-29)



Follows the M5B pattern (temporary session loadout, read-only Tauri commands `get_accessory_builder_options`/`evaluate_accessory_build`, Rust-owned rules, ledger provenance, no persistence). Eight slots grouped as four pairs: Force = Headband + Necklace, Chakra = Pendant + Amulet, Agility = Bangle + Bracelet, Power = Gloves + Ring, plus the 8-piece bonus. Confirmed rules (2026-09-29): stages resolve like Equipment (bounded by the lowest-stage required piece), a pair needs both pieces from one set and the 8-piece all eight from one set, `UNSPECIFIED` is matched exactly and never treated as BASE, no other mixed-stage rule is invented. Only Accessory contributions are evaluated: no Equipment + Accessory, Ninja or Formation combination. Results reuse the five tabs; the DTO reports Force/Chakra/Agility/Power/8-piece status. Pack stays 0.5.0. New images and advanced semantic filters remain out of scope.



## Izanami accessories, typed chance scope and pack 0.5.0 — accepted and closed



Accepted by the user on 2026-09-29 after visual review (values, bonuses, R1 variant, editorial notes and chance-scope presentation); committed as `caba37d feat(catalogue): add Izanami accessories, typed ChanceScope and pack 0.5.0`. Not a milestone; M5C (Manual Accessory Builder) was implemented and closed afterwards. `accessory_set:izanami` (BASE + R1, R1 piece stats 69500/695000 corrected against the stale Discord capture and recorded as editorial provenance) joins the reference pack, now **0.5.0** with ten definitions. `Effect.chance_scope` is a typed optional `ChanceScope` (`PER_ACTIVATION` / `PER_TARGET`); Bond and Strong use `PER_TARGET`, the confirmed Guren effects keep `PER_ACTIVATION`, unconfirmed legacy chances stay unscoped, and the Chance cell shows `40% · per target` / `40% · per activation`. Databases that exactly match the archived 0.4.0 pack upgrade with a backup; custom ones are preserved. Nothing executes dice or ScenarioEvaluator. See [status](17-izanami-accessories-status.md) and [ADR-022](adr/ADR-022-typed-chance-scope-and-izanami-accessories.md).



## Milestone 5B — accepted and closed



Manual Equipment Builder v1 is accepted and formally closed (2026-09-29) after the user's final visual review of the revised UX. Baseline `0014717`; the closure commit is `e8fe207 feat(builder): close M5B manual Equipment Builder`. See [M5B report](16-milestone-5b-status.md) and [ADR-021](adr/ADR-021-manual-equipment-builder.md). A catalogue-first, collapsible Equipment Library (search, Add/Replace, stage chooser) feeds six temporary slots (3x2 grid) that read existing Equipment snapshots; results are shown in tabs; Rust resolves mixed-stage 2/4/6 bonuses, static contributions and granted conditional effects. React only maintains selections and renders results. No builds are persisted and no other builder has started.



## Milestone 5A — accepted and closed



Catalogue Seed Expansion is accepted and formally closed (2026-09-28). The user reviewed the implementation visually; final native acceptance and the coherent M4.1/M5A closure are recorded in the reports below. See [M5A report](15-milestone-5a-status.md) and [ADR-020](adr/ADR-020-catalogue-mechanics-and-source-evidence.md). Nine definitions: three ninjas, three equipment sets and three accessory sets. Izanami BASE/R1/R2, Iron Will BASE/R2, Radiance BASE and Guren BASE are added. Iron Will R1 is absent. Source/display/effects/editorial evidence remain separate; typed damage and a declarative status registry preserve validated mechanics without executing scenarios.



## Phase and Git anchors



**Milestones through M9.2 are formally closed.** Latest: M9.2 Generator Search Sessions / Cached Ranking accepted 2026-10-03; M9.1 Equipment Generator UX Alignment accepted 2026-10-03; M9 Accessory Generator accepted after final manual review 2026-10-01; M8.1 Equipment Generator Scalability and M8 are also closed. Earlier native/catalogue and builder acceptance records remain in their reports. No new objective or milestone is started; await the user's instructions.



| Phase | Status |

| --- | --- |

| Milestone 1 | Rust Core, JSON/Serde validation, awakening resolution and Static Evaluator complete. |

| Milestone 2A + 2 | Generic assets, repository interfaces, transactional SQLite/migration and JSON/SQLite ledger parity complete. |

| Milestone 3 | Tauri/React vertical slice complete; committed together with Milestone 4. |

| Milestone 4 | Player catalogue, original prose, explicit media and Structured Effects delivered. Subsequent user-launch defect is tracked in 4.1. |

| Milestone 4.1 | Repair/backup, runtime diagnostics, presentation fixes and regression tests implemented; Explorer-context acceptance passed; formally closed. |

| Milestone 5A | Catalogue expansion, independent display/source/editorial data and confirmed mechanics registry accepted and closed; see M5A report. |

| Milestone 5B | Manual Equipment Builder (catalogue-first, collapsible sections, tabbed results) accepted and formally closed 2026-09-29. |

| Izanami accessories + `ChanceScope` + pack 0.5.0 | Not a milestone. Accepted and committed (`caba37d`), 2026-09-29. |

| Milestone 5C | Manual Accessory Builder accepted and formally closed 2026-09-29 (`feat(builder): close M5C manual Accessory Builder`). |

| Milestone 5C.1 | Contextual Builder Previews (Library and Current Loadout, both builders) accepted and formally closed 2026-09-29 (`feat(builder): close M5C.1 contextual builder previews`). |

| Milestone 5D | Semantic Filters for Equipment and Accessories accepted and formally closed 2026-09-30 (`feat(builder): close M5D semantic filters for Equipment and Accessories`). |

| Milestone 5E | Saved Equipment & Accessory Loadouts (user data in `user-data.sqlite`) accepted and formally closed 2026-09-30 (`feat(builder): close M5E saved Equipment and Accessory loadouts`). |

| Milestone 6 | Ninja Builder with Saved Ninja Builds accepted and formally closed 2026-09-30. |

| Milestone 7 | Ninja selector Advanced Filters (static) accepted and formally closed 2026-09-30 (`feat(builder): close M7 Ninja selector static Advanced Filters`). |

| Milestone 8 | Equipment Combination Generator accepted and formally closed 2026-10-01 (`feat(builder): close M8 Equipment Combination Generator`); known scalability debt moved to M8.1. |

| Milestone 8.1 | Equipment Generator Scalability accepted and formally closed 2026-10-01 (`feat(generator): close M8.1 Equipment Generator scalability`). |

| Milestone 9 | Accessory Generator accepted and formally closed 2026-10-01 (`feat(generator): close M9 Accessory Generator`), including all manually accepted UX rounds. |

| Milestone 9.1 | Equipment Generator UX Alignment accepted and formally closed 2026-10-03 (`feat(generator): close M9.1 Equipment Generator UX alignment`), including the Standard/Advanced compositions and the matching-stage Library preview corrections. |

| Milestone 9.2 | Generator Search Sessions / Cached Ranking accepted and formally closed 2026-10-03 (`feat(generator): close M9.2 Generator search sessions`): one ranking per search kept as a temporary Rust session, pages expanded from it, exact `Page X of Y` from the first answer, no catalogue lock during Generator work. |

| Pack 0.6.0 | Not a milestone. Jigen, Normal Attack, resistance normalization, DoT contract, 68 assets, Senju WebP correction and the asset integrity test accepted and closed 2026-09-29 (`feat(catalogue): close pack 0.6.0 with Jigen, Normal Attack and real assets`). |

| Catalogue refinement | Equipment/Accessories original bonuses, BASE/R2 variants, readable targets and item popovers implemented; accepted and closed. |



- Latest milestone anchor: `feat(generator): close M9 Accessory Generator`; resolve with `git log`. Intermediate M9 anchors remain `08d03ef` (pre-review docs), `77427dc` (view/commands/DTO), `f35d542` (pair solver), `29bbd59` (selector extraction), `6af3d8e` (characterization).

- Historical M3/M4 closure baseline: **`81a2c9bbef80e53215b10b042b2e240b10fa7695`** (M3/M4). This historical baseline has the launch-context defect below; “closed” does not mean bug-free.

- Historical M4.1 implementation checkpoint: **`07f05e16a8e11e9a4e1e54633b84519e19b677b9`** (existing M4.1 work preserved, not a milestone closure).

- M2 baseline: `4bd3d4cb2c861b4b84edc7dd6bd0d2ff99db9e5e`.

- Branch at handoff: `feat/milestone-1-rust-core`. Use `git log -3 --oneline` and `git status` for the latest documentation commit/current checkout. No stash or old chat is needed to recover the implementation. The coherent closure commit is titled `feat(catalogue): close M4.1 and M5A with expanded seeds and native acceptance`; resolve its hash with Git. M5B is closed by `e8fe207` and Izanami accessories by `caba37d`; a documentation handoff commit follows. M5C is closed by `feat(builder): close M5C manual Accessory Builder`; await the user's go-ahead for the next phase.



## Working capabilities and architecture



`React/TypeScript → Tauri commands/DTOs → Rust application → persistence/domain/engine`



| Component | Current responsibility/state |

| --- | --- |

| `crates/domain` | (M6.1) `SavedNinjaBuild { id, name, created_at, updated_at, build: ManualNinjaBuild }` and `SavedNinjaBuildId`. (M6) `ManualNinjaBuild { profile: ProfileNinja, equipment, accessories }` (`ProfileNinja` reused) and `ALL` on every enumeration. (M5E) `SavedLoadout<L>`, `SavedLoadoutId`, `SavedLoadoutKind`: user-owned saved loadouts, never catalogue content. Typed definitions, IDs, actions, awakenings, targets, typed `ChanceScope`, separate equipment/accessory models, generic assets, original prose/catalogue metadata and typed set variants with stage-specific piece stats. No I/O. |

| `crates/engine` | (M9) `accessory_generator` (`AccessorySolver`, `AccessoryGeneratorQuery { match_mode, criteria, source, relevance }`: pair-unit aggregation, see ADR-033), `accessory_pool::catalogue_pool`, `accessory_build::{select_pair_bonus, select_full_bonus, check_canonical_pair_bonuses}` extracted from the evaluator unchanged in behaviour, and the exhaustive test oracle `accessory_generator_reference` (feature `reference`). (M8.1) `equipment_generator` is now a state-aggregation solver (ADR-032: DP over the six slots, composition-aware class enumeration, `CriterionClass`, `SetMemo`, `Dp::forward/index_graph/extract/witness`, work caps in states and transitions, `SearchStats { states_processed, transitions_considered, states_pruned }`); `equipment_generator_reference` (Cargo feature `reference`, enabled only by the engine's own tests) is M8's placement-first solver kept as the test oracle. (M8) `equipment_generator` (`EquipmentSolver`, `GeneratorQuery`, `GeneratorError`: exact search over an explicit candidate pool, listing order per level (query vector, progression, canonical key; one ranking walk for the combinations, `order_complete`), inclusive cursor, safe bounds, canonical confirmation), `equipment_pool::catalogue_pool` and `equipment_build::select_set_bonuses` (the bonus choice extracted from `evaluate_equipment_build_for`, shared). (M6) `ninja_build` (`ninja_actor`, `evaluate_ninja`, `evaluate_ninja_build`, `ContributionSource`/`NinjaProvenance`), `weapon_compatibility`, `available_awakening_stages`, `ResolvedNinja.effect_origins`/`removed_groups`, `evaluate_equipment_build_for`/`evaluate_accessory_build_for` (real wearer), `summarize_entries`. (M5E) `SelectionIssue` and `check_equipment_selection`/`check_accessory_selection`, the one check shared by the evaluators and Saved Loadouts. Static contributions, awakening group resolution, targeting, loadout validation, bonuses, immunities and provenance ledger. Exact recorded per-stage piece stats; `semantic_filter` (M5D) evaluates existing sets per stage over the same `grant_effects`/`summarize` path; no storage/UI or named-ninja mechanics. |

| `crates/application` | (M9) `accessory_generator` (`generator_options`, `generate`, `variants`; variants reuse the Accessory Builder's pair status, active bonuses and previews). (M8) `equipment_generator` (`generator_options`, `generate`, `GeneratorPageDto`; page 20, at most 50; `order_complete`) and `active_bonus_dtos`, extracted from the Equipment build presentation. (M6.1) `saved_ninja_builds` (list, get, create, rename, update from current, duplicate, delete, load, validation against the catalogue) and the `user_data::SavedNinjaBuildRepository` port with its in-memory implementation. (M6) `ninja_build`: `ninja_options`, `resolved_ninja`, `evaluate_build` and their DTOs; `build_dto` split out of the Equipment and Accessory evaluations; typed `list_ninjas` fields. (M5E) `user_data` (repository contract, errors, RFC 3339 clock, in-memory implementation) and `saved_loadouts` (generic services and DTOs; `saved_equipment`/`saved_accessory` per kind). JSON Schema + Serde loading, use cases and repository interfaces. `desktop.rs`: list/detail/demo DTOs and embedded pack. `presentation.rs`: player read models. `semantic_filter.rs`: M5D read-only queries and DTOs. CLI evaluates JSON cases. |

| `crates/persistence` | (M6.1) user migration `002_saved_ninja_builds.sql` (`saved_ninja_builds` plus one slot table per loadout; no foreign key to the catalogue or to Saved Loadouts) and `SavedNinjaBuildRepository` for `SqliteUserData`. (M5E) `SqliteUserData` with its own `migrations/user/` and `user_migrations` history, over the shared `migrate` runner. SQLite adapter, migration `001_catalogue.sql`, transactional snapshot import/read and consistent backup; import/list/evaluate CLI. No media bytes. |

| `src-tauri` | (M9) `get_accessory_generator_options`, `generate_accessory_loadouts`, `list_accessory_profile_variants` (read-only, same error codes). (M8) `get_equipment_generator_options` and `generate_equipment_loadouts` (read-only; codes `INVALID_CRITERIA`, `INVALID_LIMIT`, `INVALID_CURSOR`, `INVALID_POOL`, `EVALUATION_FAILED`). (M6.1) the eight `*_saved_ninja_build` commands (`INVALID_BUILD`, `NOT_FOUND`, `NEEDS_ATTENTION`). (M6) `get_ninja_options`, `get_resolved_ninja`, `evaluate_ninja_build` (read-only). (M5E) `UserDataState`, `open_user_data` and eight Saved Loadout commands per kind (one macro); `get_runtime_paths` also reports `user_data`. `unlimited-ninja-desktop` crate: bootstrap, paths, bounded legacy repair, blocking Rust work, catalogue/evaluation commands, `get_runtime_paths` and six read-only builder commands: `get_equipment_builder_options`/`evaluate_equipment_build`, `get_accessory_builder_options`/`evaluate_accessory_build` and the two M5D semantic queries `filter_equipment_sets`/`filter_accessory_sets`. `media.rs` resolves registered asset IDs. |

| `frontend` | (M9) `AccessoryGenerator.tsx` (session draft in `App`; compact independent Search settings; 10 structures/page with ranking total and page aggregates; collapsed four-family grid plus Profile 1 criteria summary, expanded compact header; one profile/variant with Previous/Next, no auto-scroll; confirmed singleton representative/previews; cached six-item backend windows; reuses `CriteriaEditor`, dialogs and previews). (M8) `EquipmentGenerator.tsx` (session draft in `App`; reuses `CriteriaEditor`, `CollapsibleSection`, `NameDialog`, `ConfirmDialog`). (M6.1) `SavedNinjaBuilds.tsx` (Save Ninja and the Saved Ninjas drawer) and `SavedDialogs.tsx` (dialogs, card actions and helpers shared with Saved Loadouts). (M6) `NinjaBuilder` (session draft, tabs), `NinjaSelector`, `NinjaCard`, `NinjaDetails`, `NinjaResults`; `EquipmentEditor`/`AccessoryEditor` split out of the standalone builders with `useBuilderOptions`, `BuilderActions` and `selections.ts`; `Tabs` can be controlled. (M5E) `SavedLoadouts.tsx` (header actions, drawer, dialogs, toast) used by both builders. React/TypeScript/Vite, English resources, DTO rendering, `DataTable`, `PlayerDetail`, `ItemDetailsPopover`, `EquipmentBuilder` and `AccessoryBuilder` with reusable `CatalogueLibrary`/`CollapsibleSection`/`LoadoutSlotCard`/`Tabs`/`useEvaluation`, `SemanticFilters` (M5D drawer, summary and match explanation), variant selection, `Media`, Technical diagnostics. No SQL or gameplay calculations. |

| `data`, `schemas`, `assets` | Natsu, Nezuko, Shodai, Otsutsuki Jigen, Yin-Yang, Senju, Izanami (Equipment), Iron Will, Radiance, Guren and Izanami (Accessories) fixtures; pack 0.6.0, content reader 0.3/0.4 (set fixtures 0.4), 68 explicit registrations in `data/assets.json`. App version 0.1.0 is separate. Unused legacy assets are retained. |

| `tools/desktop-smoke.mjs` | Real Windows executable/WebView2/SQLite tests; isolated data, unrelated working directory, media checks after reopen. Outputs stay under ignored `target/`. |



Implemented/tested behavior:



- Read-only ninja/equipment/accessory catalogue navigation, name search and detail from SQLite; typed missing-entity/database/invalid-data errors.

- Overview with original Talent/Skill/awakening text; configurable, sortable, paginated Structured Effects (10/25/50 rows, only current page mounted); separate, initially collapsed Technical inspector.

- Natsu attributes/growth, SSR/Other metadata, portrait, expandable Stats Card and GIF on demand. Nezuko, Shodai and Jigen have their Stats Card attributes, rating, source, recorded prose and real images (pack 0.6.0). Jigen shows a separate **Normal Attack** section (Sealed Cauldron) between Talent and Skill.

- Eight Senju images grouped by attribute, piece stats and pair/full-set bonuses. Yin-Yang has eight pieces and explicit BASE/R2 snapshots, original 2/4/6-piece bonus text and (since pack 0.6.0) real piece images. Senju pair/full-set text is also recorded.

- Variant selection changes stats, original prose and structured rows together; R1 is absent until recorded. Item popovers open by hover/focus/click. Equipment piece popovers show name, stage, stats and complete original 2/4/6-piece bonus text; a single Set Details control beside the variant selector shows full set bonuses. Accessories retain pair/full-set context. A shared controller allows only one visible card, with pinned cards taking priority over hover; pinning another replaces it. Targets render Self, All allies except self, All enemies and 3 random enemies while preserving filters.

- M5D Semantic Filters: `6-piece · Cumulative · Attack >= 50%`-style queries over individual Equipment/Accessory sets, per registered stage, with an explainable result (calculated total, contributing bonuses); the Equipment Library shows a matching set's pieces and Accessories show the candidate pieces of each filter group, with `MATCH` tags that open the explanation. See the [M5D report](21-milestone-5d-status.md).

- Rust Natsu AW2 evaluation demo and ledger; persistent import/reopen and exact JSON/SQLite evaluation parity. Catalogue rows remain individual mechanics, not aggregated build totals.



Native acceptance now complements automated coverage: the Explorer-launched release resolves the user database and resources correctly across close/reopen.



## Decisions to preserve



- User data is not reference data (ADR-027): Saved Loadouts live in `user-data.sqlite` with their own migrations, connection and repository, hold `set_id`/`piece_id`/`stage` by value (no foreign key to the catalogue, nothing derived from it) and are validated in Rust on every list/apply. Catalogue import, repair and backup never open that file. Applying copies (no live link); nothing is saved without an explicit action; a stale loadout is kept and flagged `Needs attention`, never coerced. Future Ninja Builds must copy on apply, not reference these rows.

- The Ninja Build (ADR-028) is a temporary session draft with its own Equipment and Accessory drafts, never the standalone builders' and persisted only by the explicit Save Ninja (Saved Ninja Builds, ADR-029, which copy it). It produces no final stat: registered attributes and static contributions are shown side by side, never added; an incompatible weapon is reported and kept, never corrected; partial is valid, an issue is `Needs attention`. One Actor is built by one function; with a single Ninja an effect that needs other actors says `FORMATION_CONTEXT_REQUIRED`.

- The Equipment Generator (ADR-031) is an exact constraint solver over an explicit candidate pool, never an optimizer: no score, ranking or best build. The canonical evaluator is the oracle (every returned loadout is confirmed by `evaluate_equipment_build_for`; there is no fourth implementation of what a set grants), results have a fixed listing order per level with an inclusive cursor (never a silent top-N), it is standalone/unbound and only static contributions count. The whole-catalogue pool is just the M8 producer; Owned Equipment will be another one and must not change the solver.

- The Accessory Generator (ADR-033) searches ACTIVE pairs only: the four pairs are valid only when both pieces are of one set and `select_pair_bonus` returns a recorded bonus (a mixed or bonusless pair is valid in the domain and the Builder, outside this search; adding it later is an Advanced option with a warning about cost). Identity = the set of each family in order; the Full Set is derived from `[A, A, A, A]` and resolved by `select_full_bonus` from the eight piece stages, never from the pair stages. Contribution source and Relevance are visible choices of the query; direct/bonus/hybrid is derived from the pool and the source, never from stat names. The reference solver is a test oracle only: no production path or fallback.

- Rust owns game rules; React only presents/navigates. Definitions stay separate from future user configurations, equipment from accessories, profile nature from ninja definitions. See ADR-001/002/003 and ADR-010/011.

- The Static Evaluator emits contributions, not final HUD stats. Preserve unknown formulas, cap metadata and ordered multipliers. Power is distinct from HP; ninja `catalog_source` is editorial metadata, unrelated to mechanical ledger Source.

- Original descriptions are stored independently per Talent/Skill/Awakening with language/provenance. Equipment and accessory bonuses have independent optional `source_text` and `display_text` for each stage, with typed editorial notes for provenance and corrections. Never synthesize prose from effects or interpret prose as executable rules.

- Relationships use explicit `AssetId`/`EntityAssetRef` roles, never filename inference. SQLite stores metadata/references only. **Asset root: `Tauri resource_dir()/assets`**, the EXE's sibling `assets` directory on Windows, independent of working directory. Copy those resources with the EXE.

- Database: `%LOCALAPPDATA%/com.unlimitedninja.catalogue/catalogue.sqlite`, subject to Windows package redirection. Technical shows canonical physical paths; environment variables alone cannot prove which database a process opened.

- `Effect.chance_scope` is typed (`PER_ACTIVATION` one roll per activation, `PER_TARGET` one independent roll per eligible target). It exists only with `chance`, is never defaulted and never inferred from `selection: ALL`; unconfirmed legacy chances stay unscoped. Do not generalize `PER_TARGET` beyond the sets where it was confirmed (Izanami Bond/Strong). Eligibility of dead, removed or inactive allies is unresolved and belongs to a future ScenarioEvaluator.

- Source evidence that is known to be wrong is never silently corrected: literal `source_text` stays, the mechanical value is stored, and the correction is documented as editorial provenance (Izanami R1 piece stats 69500/695000 versus the stale 68000/680000 in the Discord capture).

- Startup seeds absent databases. ADR-018/019/022/025 permit backed-up upgrades only of matching archived reference packs 0.1.0, 0.2.0, 0.3.0, 0.4.0 or 0.5.0 to the current 0.6.0 (definitions, stats and assets checked). Custom/modified/newer packs are preserved. Backups are `catalogue-before-m4-1-*.sqlite` beside the actual database. This is not a general/online updater.



## Resolved launch-context issue and next work



The prior Codex-launched CLI import updated a package-redirected database while the Explorer-launched app used the legacy user catalogue. This incident is closed by the 2026-09-28 Explorer acceptance, not by a helper launch or a fresh test database. Technical showed `C:\Users\Alex\AppData\Local\com.unlimitedninja.catalogue\catalogue.sqlite` and `C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool\target\release\assets` (canonical Windows paths with the extended-length prefix).



All nine entries, supplied equipment variants, normalized/original bonus evidence, editorial corrections, popovers, Structured Effects and Technical were reviewed. Natsu media and recorded ninja prose, eight Senju images and equipment placeholders remained available after reopening. See the M4.1/M5A reports for the exact acceptance scope and checks.



A source-only bonus rendering artifact (a stray `0` for an empty notes array) was found during acceptance and corrected with a frontend regression. No domain/data changes were needed for that correction. The release was rebuilt for final verification.



M5B added the independent manual Equipment Builder and is closed. M5C added the independent manual Accessory Builder and is closed. No other builder or milestone has started.



## Assets workflow (pack 0.6.0)



68 assets are registered (3 Natsu, 8 Senju, 24 Equipment, 24 Accessories and 9 for Nezuko/Shodai/Jigen). To add an image: (1) copy the file under `assets/images/{ninjas,accessories,equipment}` with a normalized name (lowercase ASCII, words joined by `-`, the **real** extension; the schema allows only `[A-Za-z0-9_.-]` segments); (2) add an `AssetDefinition` (`id`, `relative_path`, real `media_type`) and an `EntityAssetRef` (`entity_id`, role, `asset_id`) to `data/assets.json`; the entity must exist in the catalogue, and the image belongs to the stable piece id (never a set or a stage; role `ITEM_IMAGE` for pieces, `PORTRAIT`/`STATS_CARD`/`SKILL_PREVIEW` for ninjas); (3) add one explicit `bundle.resources` entry in `src-tauri/tauri.conf.json` (no glob or folder: `tauri-build` would not re-run for new files and would package unregistered legacy images); (4) because the assets are part of the embedded pack, bump the pack version, freeze the previous one as an archived fixture and extend the bounded repair (the ADR-022/025 pattern); (5) update the SHA-256 table in `src-tauri/src/integrity.rs` and the counts it asserts. `cargo test` then checks existence, real signature versus `media_type`, the resource list, unique `entity_id + role` pairs and the pinned bytes. AssetId conventions: `asset:equipment:<set>:<piece>`, `asset:accessory:<set>:<slot>` (Senju keeps its historical `asset:senju:<slot>`), and `asset:<short-ninja-name>:<role>` for ninjas. The renderer supports PNG, JPEG, GIF and WebP. About 420 legacy images with spaces in their names still sit unregistered under `assets/images`; they are not part of the pack and were not used. Never edit `target/` (stale copies of the pre-0.6.0 `senju-*.jpg` may remain there after a rebuild; delete them or run `cargo clean -p unlimited-ninja-desktop` if in doubt).



## Limits and deliberately deferred work



- `PATCH_SKILL` is preserved, not executed. Scenario triggers, random/ranked choices, nontrivial chance/conditions and unknown mechanics remain unresolved. Unknown final-stat formulas are not invented; see the core report for exact boundaries.

- Piece fixtures contain only recorded snapshots: Yin-Yang BASE/R2, Izanami Equipment BASE/R1/R2, Iron Will BASE/R2, Izanami Accessories BASE/R1 (no R2), Radiance/Guren BASE and Senju at an unknown stage. Yin-Yang R1, Iron Will R1 and additional accessory stages are absent. Unknown stage is not BASE; absent stats are not extrapolated. Unrecorded Nezuko/Shodai attributes and media retain fallbacks.

- Library filters. Simple filters (unchanged): Equipment = Search + Set + Piece kind; Accessories = Search + Set + Slot (the pair family takes part in the Accessory search text but is not a selector). M5D adds Advanced (semantic) Filters to both Libraries: they select existing sets by static numeric bonus contributions (scope, stage, aggregation, criteria) and compose with the simple filters. Not covered: conditional/triggered effects, statuses, targets, piece stats, persistence of filters, ranking or any combination of sets.

- Only English resources/Rust presentation labels exist. Current media renderer supports PNG/JPEG/GIF/WebP; an EXE copied without resources cannot display bundled assets.

- WebView2 test startup has timed out under host load; readiness/navigation waits are bounded. Automated tests are separate from the completed Explorer-context acceptance.

- No Formation/Main Character builder or second Ninja in a build, profiles, backup/export of `user-data.sqlite`, final HUD stats, drag and drop, ranking/best-build optimizers (the M8 generator only finds what satisfies criteria), a Ninja generator, mixed/inactive pairs in the Accessory Generator, an owned-Equipment inventory, ScenarioEvaluator, combat simulator, administrative editor, online datapacks, thumbnail generation, media cache/manager or mass import/conversion. Installer/signing distribution is not delivered.



## Validation and commands



M9.1 closure checks, 2026-10-03: **296 frontend tests** (42 Equipment Generator, 4 new Library-preview tests in `SemanticFilters.test.tsx`), Prettier, explicit TypeScript `--noEmit`, frontend production build, `cargo fmt --check` and workspace/all-target Clippy `-D warnings`, the 16 Equipment Generator application integration tests plus the singleton presentation unit test, and the **15/15** real desktop suite against the Tauri debug executable with isolated app/WebView data. No engine change, so no differential or benchmark rerun. Details and accepted behavior: [M9.1 report](28-milestone-9-1-status.md).



M9 closure checks, 2026-10-01: **278 frontend tests** (31 M9), **31 relevant Rust tests** (22 engine + 9 application), `cargo fmt --check`, workspace/all-target Clippy with `-D warnings`, Prettier, explicit TypeScript `--noEmit`, frontend production build, Tauri debug and targeted real-desktop M9 smoke with isolated app/WebView data pass. Smoke artifacts: `target/desktop-smoke-js1dOd/`. The closure changes documentation only; all accepted code/test bytes remain unchanged. No extended differential/scale/benchmark rerun; their existing evidence remains valid. Final manual acceptance and accepted UX contract: [M9 report](27-milestone-9-status.md).



M9 original implementation checks, 2026-10-01 (historical, before UX rounds): 503 (12 ignored measurements and extended runs) Rust tests (`--no-fail-fast`), 267 frontend tests, 14/14 real desktop tests against the debug executable with isolated data; the exhaustive evaluator digests over the 390,625 loadouts of the pack are unchanged by the selector extraction; the differential suites (default and extended release with 3 seeds x 400 random catalogues) report no discrepancy; `cargo fmt --check`, Clippy `-D warnings`, Prettier, TypeScript/Vite build and the Tauri debug build pass. Details in the [M9 report](27-milestone-9-status.md).



M8.1 closure checks, 2026-10-01 (accepted and closed): 435 Rust tests (`--no-fail-fast`; 402 before M8.1 plus 12 in `equipment_generator_differential.rs`, 12 in `equipment_generator_dp.rs`, 8 in `equipment_generator_admissible.rs` and 1 in `equipment_generator_scale.rs`; eight ignored measurement/extended tests), the whole differential corpus in release (13 tests including 3 seeds x 120 pseudo-random cases) with no discrepancy against the M8 oracle, 247 frontend tests, the five Python cases, 13 real desktop tests against the debug executable with isolated data, `cargo fmt --check`, Clippy `-D warnings`, Prettier, TypeScript/Vite build and the Tauri debug build; the optimized release was not built or launched. Benchmarks and the differential results are in [docs/26](26-milestone-8-1-status.md).



M8 closure checks, 2026-10-01 (accepted and closed): 402 Rust tests (`--no-fail-fast`; 329 before M8 plus 56 in `crates/engine/tests/equipment_generator.rs`, 16 in `crates/application/tests/equipment_generator.rs` and 1 in `src-tauri/src/lib.rs`; two ignored measurement tests), 247 frontend tests (214 plus 33 in `EquipmentGenerator.test.tsx`), 13 real desktop tests (the new one generates structural combinations, pages them, filters by composition, opens their stage profiles and concrete variants, opens the chosen variant in the Equipment Builder, compares the six selections, saves it as a Saved Loadout and checks the catalogue bytes), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier, TypeScript/Vite build and the Tauri debug build. The five Python reference cases pass (run through `run_one`; the tracked report was not rewritten). Optimized release: built with `npm run tauri -- build --no-bundle` (optimized profile, about one minute), compiled cleanly; it was not launched (it ignores the test data-directory override). Performance notes and the scalability limitation in the M8 report.



M6 closure checks, 2026-09-30 (accepted and closed): 301 Rust tests (`--no-fail-fast`), 191 frontend tests, five inherited Python cases, eleven real desktop tests (isolated data directories; the Save Ninja one saves, loads, updates, duplicates, deletes and restarts through real WebView2/IPC/SQLite with `catalogue.sqlite` unchanged), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier, TypeScript/Vite build and the Tauri debug build. The optimized release also builds without warnings; its runtime was not smoke-tested (see the M6 report, "Closure"). The user's real profile was not opened by any test. See the [M6 report](23-milestone-6-status.md).



M6 implementation checks before the Save Ninja follow-up, 2026-09-30: 279 Rust tests (`--no-fail-fast`; 244 before M6 plus 18 in `crates/engine/tests/ninja_build.rs`, 16 in `crates/application/tests/ninja_build.rs` and 1 in `src-tauri/src/lib.rs`), 178 frontend tests (148 unchanged and passing plus 30 in `NinjaBuilder.test.tsx`), five Python reference cases (run through run_one), ten real desktop tests (isolated data dirs; the new one drives the Ninja Builder through real WebView2/IPC/SQLite with `catalogue.sqlite` unchanged and no ninja table in `user-data.sqlite`), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier and TypeScript/Vite build, Tauri debug build (`target/debug/unlimited-ninja-desktop.exe`). No optimized release was built for M6 and the user's real profile was not opened. See the [M6 report](23-milestone-6-status.md).



M5E closure checks, 2026-09-30 (accepted and closed): 244 Rust tests (`--no-fail-fast`; 201 before M5E plus 23 in `crates/application/tests/saved_loadouts.rs`, 2 unit tests in `user_data.rs`, 13 in `crates/persistence/tests/user_data.rs` and 5 in `src-tauri/src/user_data_tests.rs`), 148 frontend tests (99 plus 48 in `SavedLoadouts.test.tsx` and 1 footer test in `App.test.tsx`), five Python reference cases (run through run_one), nine real desktop tests (isolated data dirs; the two new ones drive Saved Equipment and Saved Accessory Loadouts through real WebView2/IPC/SQLite, restart the application and check persistence, with `catalogue.sqlite` bytes unchanged), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier and TypeScript/Vite build, Tauri debug and optimized release builds. The release executable was launched from an unrelated working directory in an isolated profile (redirected `USERPROFILE`/`LOCALAPPDATA`/`APPDATA`; the user's real database and profile were never opened and their listing and catalogue hash were identical before and after): it created a Saved Loadout, was closed and reopened, the loadout persisted and applied, Technical showed `catalogue.sqlite` and `user-data.sqlite` as two files beside each other, and each database held only its own tables (the catalogue no `saved_`/`user_` table, user data no `catalogue_` table). See the [M5E report](22-milestone-5e-status.md).



M5D closure checks, 2026-09-30 (accepted and closed): 201 Rust tests (`--no-fail-fast`; 161 before M5D plus 40 in `crates/application/tests/semantic_filter.rs`), 99 frontend tests (67 plus 19 in `SemanticFilters.test.tsx` and 13 in `AccessoryFilters.test.tsx`), five Python reference cases (run through run_one), seven real desktop tests (isolated data dirs; the new one drives Advanced Filters for Equipment and for Accessories (several filter groups, matching pair vs entire set, full set) through real WebView2/IPC/SQLite with unchanged SQLite bytes), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier and TypeScript/Vite build, Tauri debug build (`target/debug/unlimited-ninja-desktop.exe`). No optimized release was built or launched for M5D and the user's real profile was not opened. See the [M5D report](21-milestone-5d-status.md).



Pack 0.6.0 closure checks (accepted and closed), 2026-09-29: 161 Rust tests (`--no-fail-fast`), 67 frontend tests, five Python reference cases (run through run_one; the report was regenerated only for the Natsu and Nezuko cases), six real desktop tests (isolated data dirs), `cargo fmt --check`, warning-free workspace/all-target Clippy, Prettier and TypeScript/Vite build, Tauri debug and optimized release builds. A COPY of the user's 0.5.0 database upgraded to 0.6.0 with a backup and the real file (SHA-256 `0F4C285A...`) and profile listing were identical before and after; the release ran in an isolated profile and rendered every review screen. See the [pack 0.6.0 report](20-pack-0-6-0-status.md).



M5C.1 closure checks, 2026-09-29: 128 Rust tests (`--no-fail-fast`), 67 frontend tests, five Python reference cases (run through run_one), six real desktop tests (the new one covers hover, pin and the Library/Loadout previews of both builders through WebView2/IPC/SQLite), `cargo fmt --check`, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build, Tauri debug and optimized release builds. The release was launched from an unrelated working directory in an isolated profile (redirected `USERPROFILE`/`LOCALAPPDATA`/`APPDATA`; the real user database was never opened) and exercised through real WebView2/IPC: both builders' previews, mixed-stage states, Senju's eight images; the real database (SHA-256 `0F4C285A...`) and profile listing were identical before and after. User visual acceptance recorded 2026-09-29. See the [M5C.1 report](19-milestone-5c1-status.md).



M5C closure checks, 2026-09-29: 115 Rust tests (`--no-fail-fast`), 51 frontend tests, five Python reference cases (run through run_one), five real desktop tests (the new one covers the Accessory Builder through real WebView2/IPC/SQLite with unchanged SQLite bytes), `cargo fmt --check`, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build, Tauri debug and optimized release builds. The release executable was launched from an unrelated working directory in an isolated profile (redirected `USERPROFILE`/`LOCALAPPDATA`/`APPDATA`, so the real user database was never opened) and exercised through real WebView2/IPC: Accessory Builder (mixed stages, different-set pair, 8-piece, Senju's eight images from the sibling assets directory) and Equipment Builder; the isolated database was unchanged by builder use and the real database/profile directory were byte- and listing-identical before and after. User visual acceptance recorded 2026-09-29. Senju has eight distinct registered images; the smoke check observed nine loaded `<img>` elements only because one Senju image was shown at the same time in Current Loadout and in the Library card. The pack still has 11 assets (8 Senju + 3 Natsu) and M5C did not modify assets. See the [M5C report](18-milestone-5c-status.md).



Izanami accessories closure checks, 2026-09-29: 101 Rust tests (workspace, `--no-fail-fast`), 40 frontend tests, five Python reference cases, four real desktop tests (now covering the new set), `cargo fmt --check`, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build, Tauri debug and release builds. The 0.4.0 to 0.5.0 upgrade was dry-run on a copy of the real user database (9 to 10 definitions, backup created); the original was not touched and the release executable was deliberately not launched against it. User visual acceptance recorded 2026-09-29.



M5B closure checks, 2026-09-29: 86 Rust tests, 38 frontend tests, five Python reference cases (run through run_one; the tracked report was not regenerated) and four real desktop tests pass. cargo fmt, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build pass. Tauri debug and optimized release builds pass. The release executable was launched from an unrelated working directory and exercised through real WebView2/IPC against the user database: media from the sibling assets directory, Equipment Library, mixed progression (2-piece R2 / 4-piece R1 / 6-piece BASE), Static Summary breakdown, conditional effects, Replace, collapse/expand and Clear All; the user SQLite file was byte-identical afterwards. User visual acceptance recorded 2026-09-29. See the M5B report.



M5A: 75 Rust tests, 25 frontend tests and five Python reference cases pass. Rust formatting, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build pass. Tauri debug build passes. Tauri release build and three real desktop tests pass, including all new sets and original evidence. See the M5A report.



**Catalogue refinement checked 2026-09-28:** 67 Rust tests, 22 frontend tests, five Python reference cases, Rust formatting, warning-free workspace/all-target Clippy, frontend formatting and TypeScript/Vite build. Tauri debug/release builds and three real desktop tests passed, including BASE/R2 switching and item popovers. Screenshots were inspected. See the refinement report for detail. All eleven registered media files remain available. The previous documentation-only handoff checks are historical.



**Historical checks, 2026-09-24:** three real desktop tests passed in the final run (112 seconds), debug/release Tauri builds passed, dev-mode portrait rendering was inspected. Those runs predate the catalogue refinement checks above. The Explorer-context acceptance was subsequently completed on 2026-09-28.



PowerShell, from repository root. Requirements: MSVC C++ tools/Windows SDK, WebView2, pinned Rust 1.98.1 + rustfmt/Clippy, Node/npm (Node 24 was used). Check the setup report before installing anything; use the lockfiles.



```powershell

npm ci

npm run tauri -- dev

# npm run dev alone has no Rust/SQLite backend



cargo test --workspace

cargo fmt --check

cargo clippy --workspace --all-targets -- -D warnings

python tools/reference_static_evaluator.py   # rewrites data/tests/reference-test-report.json; prefer run_one, see below

cargo run -p application -- data/tests/static/senju_full_set.json



npm test

npm run format:check

npm run build



cargo check -p unlimited-ninja-desktop

npm run tauri -- build --debug --no-bundle

npm run test:desktop

npm run tauri -- build --no-bundle

.\target\release\unlimited-ninja-desktop.exe



# Disposable development catalogue

cargo run -p persistence -- import target/catalogue.sqlite data/catalogue.json

cargo run -p persistence -- list target/catalogue.sqlite

cargo run -p persistence -- evaluate target/catalogue.sqlite accessory_set:senju data/tests/static/senju_full_set.json

```



To run the Python reference cases without rewriting the tracked report: `python -c "import sys; sys.path.insert(0,'tools'); import reference_static_evaluator as m; ps=sorted(p for p in (m.ROOT/'data/tests').rglob('*.json') if p.name!='reference-test-report.json'); print(sum(bool(m.run_one(p)[2]) for p in ps), 'failures in', len(ps))"`.



Import replaces the full catalogue transactionally; back up real data first. `UNLIMITED_NINJA_TEST_DATA_DIR` is debug-only. Python rewrites `data/tests/reference-test-report.json` and can reorder ledger entries; do not commit incidental generated differences. SQLite files/sidecars, backups, captures, WebView profiles, `target/`, `node_modules/`, `dist/`, generated Tauri schemas and coverage are ignored, not portable project state.



## Reading order and maintenance



1. [M9 report](27-milestone-9-status.md), [ADR-033](adr/ADR-033-accessory-combination-generator.md), then [M8.1 report](26-milestone-8-1-status.md), [ADR-032](adr/ADR-032-equipment-generator-state-aggregation.md), then [M8 report](25-milestone-8-status.md), [ADR-031](adr/ADR-031-equipment-combination-generator.md), then [M7 report](24-milestone-7-status.md), [ADR-030](adr/ADR-030-ninja-static-filters.md), then [M6 report](23-milestone-6-status.md), [ADR-028](adr/ADR-028-ninja-builder.md), then [M5E report](22-milestone-5e-status.md), [ADR-027](adr/ADR-027-saved-loadouts-and-user-data.md), then [M5D report](21-milestone-5d-status.md), [ADR-026](adr/ADR-026-semantic-filters.md), then [Pack 0.6.0 report](20-pack-0-6-0-status.md), [ADR-025](adr/ADR-025-normal-attack-resistance-stats-dot-contract-and-pack-0-6-0.md), then [M5C.1 report](19-milestone-5c1-status.md), [ADR-024](adr/ADR-024-contextual-builder-previews.md), [M5C report](18-milestone-5c-status.md), [ADR-023](adr/ADR-023-manual-accessory-builder.md), then [Izanami accessories](17-izanami-accessories-status.md), [ADR-022](adr/ADR-022-typed-chance-scope-and-izanami-accessories.md), then [Milestone 5B](16-milestone-5b-status.md), [ADR-021](adr/ADR-021-manual-equipment-builder.md), then [Milestone 5A](15-milestone-5a-status.md), [ADR-020](adr/ADR-020-catalogue-mechanics-and-source-evidence.md), then [Catalogue refinement](14-catalogue-refinement-status.md), [ADR-019: variants and originals](adr/ADR-019-set-catalogue-variants-and-original-bonuses.md), [M4.1 diagnosis/acceptance](13-milestone-4-1-status.md), [ADR-018: bounded repair/runtime paths](adr/ADR-018-known-catalogue-repair-and-runtime-paths.md).

2. [Architecture](06-application-architecture.md), [ADR-010: Rust](adr/ADR-010-rust-production-core.md), [ADR-011: UI boundary](adr/ADR-011-thin-tauri-react-boundary.md), [ADR-012: SQLite](adr/ADR-012-sqlite-behind-rust.md).

3. [Assets/persistence](10-assets-and-persistence.md), [ADR-014: explicit assets](adr/ADR-014-explicit-catalogue-assets.md), [ADR-015: transactions](adr/ADR-015-transactional-catalogue-repository.md), [ADR-016: desktop bootstrap](adr/ADR-016-desktop-catalogue-slice.md), [ADR-017: original prose/media](adr/ADR-017-catalogue-presentation-and-local-media.md).

4. [Core limits](09-milestone-1-status.md), [domain](01-domain-model.md), [schema](03-data-schema.md), [open questions](04-open-questions.md), [static calculation](05-static-calculation.md), [ADR-008: ledger](adr/ADR-008-ledger-before-final-resolution.md), [ADR-009: scenarios](adr/ADR-009-static-vs-scenario-effects.md).

5. [M3 run/transport detail](11-milestone-3-status.md), [M4 catalogue detail](12-milestone-4-status.md), [workflow](07-development-workflow.md), [Windows setup](08-windows-bootstrap-checklist.md).



At every milestone/handoff, update this file's review date, phase, capabilities, pending issues, next authorized work, dated validation and commit anchors. Distinguish implementation, automated checks and acceptance/closure. Keep README and START-HERE pointing here; retain detail in milestone reports/ADRs. A clean tree does not mean pending acceptance has passed.
