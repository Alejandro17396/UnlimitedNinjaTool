# Unlimited Ninja Tool

Herramienta de escritorio para consultar ninjas, equipos, accesorios y estados, combinar piezas y simular golpes entre dos formaciones.

**[Windows x64](https://github.com/Alejandro17396/UnlimitedNinjaTool/releases/latest)** · **[DMG universal para macOS](https://github.com/Alejandro17396/UnlimitedNinjaTool/actions/runs/47551831583#artifacts)** · **[Guía de inicio](docs/guides/inicio.md)** · **[English quick start](docs/guides/quick-start.md)**

## Abrir la aplicación

### Windows x64

1. En la publicación, descarga el ZIP cuyo nombre empieza por `UnlimitedNinja-Windows-x64`.
2. Extrae **toda la carpeta** y abre `UnlimitedNinja/unlimited-ninja-desktop.exe`. Conserva los archivos del catálogo y la carpeta de imágenes junto al ejecutable. La interfaz utiliza Microsoft Edge WebView2.

### macOS 14 o posterior

1. Inicia sesión en GitHub y descarga **UnlimitedNinja-macOS-universal** desde [Artifacts de la ejecución verificada](https://github.com/Alejandro17396/UnlimitedNinjaTool/actions/runs/47551831583#artifacts). El mismo DMG sirve para Intel y Apple Silicon.
2. Descomprime el ZIP de GitHub, abre el DMG y arrastra **Unlimited Ninja.app** a **Aplicaciones**. Puedes comprobar el archivo con la suma SHA-256 incluida.
3. Abre la app desde **Aplicaciones**. Por la firma ad hoc, macOS puede pedirte confirmar el primer arranque en **Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente**. [Instrucciones de Apple](https://support.apple.com/es-es/102445)

El DMG arrancó y reabrió el catálogo completo en runners macOS 15 de Intel y Apple Silicon. La instalación desde una descarga en un Mac físico queda pendiente. Los artefactos de Actions caducan. Si el enlace ya no ofrece la descarga, busca una ejecución más reciente de [Desktop builds](https://github.com/Alejandro17396/UnlimitedNinjaTool/actions/workflows/desktop-builds.yml) con las comprobaciones de Apple Silicon e Intel superadas o sigue los pasos de compilación de abajo.

En un perfil nuevo aparecen 83 ninjas, 57 conjuntos de equipo y 52 de accesorios. El gestor muestra 104 estados, incluidas las fichas de ayuda integradas. Tus colecciones y formaciones empiezan vacías. En ambas plataformas, la app vuelve a usar tus datos al instalar otra versión en el mismo perfil.

## Trabajar en tu propia versión

Haz un fork o descarga el código desde **Code → Download ZIP**. La carpeta [distribution/catalogue](distribution/catalogue) contiene los datos iniciales, los estados registrados, las imágenes y las animaciones del catálogo completo. Se incluye en el primer arranque de las compilaciones de escritorio. Las ayudas de estado integradas están en [frontend/src/status-help](frontend/src/status-help).

Instala Node.js 24 con npm y Rust mediante rustup. En Windows, usa la toolchain
MSVC, las herramientas de compilación C++ de Visual Studio y Microsoft Edge
WebView2. En macOS, usa las herramientas de línea de comandos de Xcode.
[Requisitos de Tauri](https://v2.tauri.app/start/prerequisites/)

Desde la raíz del proyecto, en ambas plataformas:

```sh
npm ci
npm run tauri -- dev
```

El código de la interfaz está en [frontend](frontend), el motor en [crates/engine](crates/engine) y la integración de escritorio en [src-tauri](src-tauri).

## Compilaciones de escritorio

Los cambios de escritorio se diseñan para Windows y macOS desde el inicio. La
[guía de desarrollo](docs/07-development-workflow.md#desktop-compatibility) recoge
qué mantener en común y qué verificar en cada plataforma.

El workflow [Desktop builds](.github/workflows/desktop-builds.yml) genera los dos
paquetes a partir del mismo catálogo versionado. Se ejecuta en cambios de
`main`, etiquetas `v*` y pull requests hacia `main`. En tu fork, puedes
habilitar Actions y usar **Desktop builds → Run workflow** para compilar desde
la rama principal. Busca los paquetes y sus sumas SHA-256 en **Artifacts**.

### Generar el ZIP en Windows

```powershell
npm ci
npm run tauri -- build --no-bundle
pwsh -File tools/package-windows-trial.ps1 -BundledCatalogue
```

El ejecutable queda en `target/release/unlimited-ninja-desktop.exe` y el ZIP
con el catálogo completo en `target/distribution/`.

### Generar el DMG universal en macOS

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm ci
npm run tauri -- build --target universal-apple-darwin
```

El DMG queda en `target/universal-apple-darwin/release/bundle/dmg/`.

## Licencia

El código original del proyecto se distribuye bajo la [licencia MIT](LICENSE). Puedes usarlo, modificarlo y distribuir tu propia versión conservando el aviso de licencia. Las imágenes, animaciones, retratos, marcas y demás material de terceros tienen sus propios titulares. La licencia MIT de este proyecto se aplica a las aportaciones originales de sus autores.

---

## Especificación inicial e historial de desarrollo

This revision freezes the first application architecture before production implementation.

**Continuing development? Start with [docs/CURRENT-STATE.md](docs/CURRENT-STATE.md)** for current status, acceptance evidence, architecture, commands and commit anchors.

The requested Android version is planned in [docs/ANDROID-PLAN.md](docs/ANDROID-PLAN.md): phases, task dependencies, acceptance criteria and a resumable progress board. Application implementation has not started; installed tools are recorded separately from functional milestones.

## Added in v0.4

- `docs/06-application-architecture.md`: Rust-core / React-Tauri boundary and crate responsibilities.
- `docs/07-development-workflow.md`: testing, Git and change workflow.
- `docs/08-windows-bootstrap-checklist.md`: ordered setup plan for the first Windows development session.
- ADR-010: Rust production core.
- ADR-011: thin Tauri commands and presentation-oriented React.
- ADR-012: SQLite behind Rust repositories.
- ADR-013: JSON-fixture-first core bootstrap.

## Implementation status

**M10 — Contextual Status Help accepted and closed (2026-10-04).** English explanations and acquired icons appear on discreetly underlined state names across Libraries, Builders and Generators. Existing hover cards reserve help inside the same card. Source magnitudes, confirmed aliases and original text remain distinct; Izanami/Guren passive CC Resistance is plain text. Guard/Reanimated and a broader terminology/context audit are explicitly deferred. Closure commit: `feat(status-help): close M10 contextual status help` (resolve with Git). See [M10 report](docs/33-milestone-10-status-help.md) and [ADR-035](docs/adr/ADR-035-contextual-status-help.md).

**M9 - Accessory Generator accepted and closed (2026-10-01).** An exact solver over four active pair units finds complete eight-piece loadouts satisfying static criteria (ALL/ANY), with explicit Contribution source (Set bonuses / Total accessory contribution) and Relevance (Any valid combination / Every set contributes). Structural Combinations are paged 10 at a time with honest exact/incomplete totals; collapsed cards show the four sets and **Criteria · Profile 1**, expanded headers compact. One Stage Profile and one Concrete Variant are visible with Previous/Next, cached six-item backend windows and no deliberate viewport movement. Confirmed single variants default visible but remain hideable, reusing representative/previews without N+1. Open in Accessory Builder and Save as Accessory Loadout use the visible variant. Compact independent Search settings, all counts/ordering and every manually accepted UX round are retained. Pack remains 0.6.0. See [M9 report](docs/27-milestone-9-status.md) and [ADR-033](docs/adr/ADR-033-accessory-combination-generator.md). No next milestone is started.

**M8.1 - Equipment Generator Scalability accepted and closed (2026-10-01).** Same results, order, counts, representatives, cursors and UX as M8, computed by aggregating states over the six slots instead of enumerating concrete placements (exact, no heuristics; with wanted compositions only the admitted sets are enumerated); variant counting and pages no longer enumerate variants. M8's solver survives only as the test oracle. See [docs/26-milestone-8-1-status.md](docs/26-milestone-8-1-status.md) and [ADR-032](docs/adr/ADR-032-equipment-generator-state-aggregation.md).

**M8 - Equipment Combination Generator accepted and closed (2026-10-01).** A new Equipment Generator view finds complete six-piece Equipment loadouts whose aggregated static totals satisfy criteria (ALL/ANY), for any distribution of the slots between sets, presented as structural combinations (which sets, how many pieces each), their stage profiles and their concrete variants. It is an exact constraint solver over an explicit candidate pool, not an optimizer: no score, ranking or "best build". The UI searches the whole catalogue; results open in the Equipment Builder or are saved as Saved Loadouts. Known limitation, planned as M8.1 (Equipment Generator Scalability): the search enumerates concrete loadouts (cheap for today's catalogue; a 20,000,000-placement cap sets `order_complete = false`). See the [M8 report](docs/25-milestone-8-status.md) and [ADR-031](docs/adr/ADR-031-equipment-combination-generator.md).

**M7 - Ninja selector Advanced Filters accepted and closed (2026-09-30).** Own stats and static effects searched as `Target | Stat | Operator | Value` (Self, All allies, Allies by Nature, All enemies) with an awakening and ALL/ANY, combined with name, Role and Combat type; static information only, no triggers, turns or combat states, nothing persisted. See [docs/24-milestone-7-status.md](docs/24-milestone-7-status.md) and [ADR-030](docs/adr/ADR-030-ninja-static-filters.md).

**M6 - Ninja Builder accepted and closed (2026-09-30).** One Ninja (mandatory) with its own Equipment and Accessories in alternative tabs, a temporary session draft separate from the standalone builders (Saved Loadouts are the copying bridge), Nature and Awakening, a Rust-built Actor, one weapon-compatibility rule, and a composed evaluation with Ninja/Equipment/Accessory provenance. It never produces final stats and saves nothing by itself; **Save Ninja** (a small follow-up, [ADR-029](docs/adr/ADR-029-saved-ninja-builds.md)) stores an explicit copy of the whole build in `user-data.sqlite`. See the [M6 report](docs/23-milestone-6-status.md) and [ADR-028](docs/adr/ADR-028-ninja-builder.md).

**Pack 0.6.0 (accepted and closed 2026-09-29):** Otsutsuki Jigen and the structured Normal Attack concept, Stats Card data for Nezuko and Shodai, normalized Control/Reflect resistances (`stat:reflect_resistance`, `stat:attack_reduction_resistance`), DoT `basis`/`timing`, 57 new images (68 registered assets), the Senju WebP correction and a permanent asset integrity test. See the [pack 0.6.0 report](docs/20-pack-0-6-0-status.md) and [ADR-025](docs/adr/ADR-025-normal-attack-resistance-stats-dot-contract-and-pack-0-6-0.md).

**M5E - Saved Equipment & Accessory Loadouts accepted and closed (2026-09-30).** The builders' drafts can be saved, searched, applied (copy, no live link), renamed, updated from the current draft, duplicated and deleted. They are user data in a separate `user-data.sqlite` with its own migrations, never in the reference catalogue; the pack stays 0.6.0. See the [M5E report](docs/22-milestone-5e-status.md) and [ADR-027](docs/adr/ADR-027-saved-loadouts-and-user-data.md).

**M5D - Semantic Filters for Equipment and Accessories accepted and closed (2026-09-30).** Advanced Filters in both Libraries select existing sets by static numeric bonus contributions (it is not an optimizer). See the [M5D report](docs/21-milestone-5d-status.md) and [ADR-026](docs/adr/ADR-026-semantic-filters.md). **M5C.1 - Contextual Builder Previews accepted and closed (2026-09-29).** **M5C - Manual Accessory Builder accepted and closed (2026-09-29).** M5B (Equipment Builder) is closed; the reference pack is 0.6.0. M5D — Semantic Filters for Equipment and Accessories is closed; no next milestone is started. Start from [docs/CURRENT-STATE.md](docs/CURRENT-STATE.md); see the [M5C report](docs/18-milestone-5c-status.md) and [ADR-023](docs/adr/ADR-023-manual-accessory-builder.md).

**Milestone 5B accepted and closed (2026-09-29):** temporary six-slot Equipment Builder, mixed progression resolved in Rust, static summary/full ledger and conditional effects. No build persistence or other builders. See [M5B report](docs/16-milestone-5b-status.md) and [ADR-021](docs/adr/ADR-021-manual-equipment-builder.md).

**Izanami accessories and typed chance scope (accepted 2026-09-29):** BASE/R1 accessory set with corrected R1 piece stats, typed `ChanceScope` (`PER_ACTIVATION`/`PER_TARGET`), aliases and reference pack 0.5.0 with a backed-up upgrade from 0.4.0. See [status](docs/17-izanami-accessories-status.md) and [ADR-022](docs/adr/ADR-022-typed-chance-scope-and-izanami-accessories.md).

**Milestone 5A accepted and closed (2026-09-28):** nine catalogue definitions, Izanami BASE/R1/R2, Iron Will BASE/R2, Radiance/Guren BASE, normalized display with original evidence, confirmed stat aliases, status registry and validated damage/timing contracts. No scenario evaluator or builders. Reference pack 0.4.0. See [M5A status](docs/15-milestone-5a-status.md) and [ADR-020](docs/adr/ADR-020-catalogue-mechanics-and-source-evidence.md).

**Catalogue refinement implemented (2026-09-28):** Equipment/Accessories original bonus text, Yin-Yang BASE/R2 selection, correct Self/ally/enemy target labels and accessible item popovers. Content reader accepts 0.3/0.4; reference pack was 0.3.0 at that milestone. R1 remains absent until supplied. Exact archived reference catalogues upgrade with backup; custom catalogues remain untouched. See [refinement status](docs/14-catalogue-refinement-status.md) and [ADR-019](docs/adr/ADR-019-set-catalogue-variants-and-original-bonuses.md). M4.1 Explorer-context acceptance passed on 2026-09-28, including close/reopen.

**Milestone 4.1 stabilization:** see [diagnosis, repair and validation status](docs/13-milestone-4-1-status.md) and [ADR-018](docs/adr/ADR-018-known-catalogue-repair-and-runtime-paths.md). The exact legacy reference catalogue is repaired with a backup in the actual desktop process; custom catalogues remain untouched. Technical displays physical runtime paths.

**Milestone 4 — Catalog UX & Human-readable Content implemented:** English player catalogue with original Talent/Skill/awakening prose, Natsu metadata and explicit local media, eight Senju piece images, placeholders, configurable paginated Structured Effects and an opt-in technical inspector. The Rust evaluator remains unchanged. See [Milestone 4 status](docs/12-milestone-4-status.md) and [ADR-017](docs/adr/ADR-017-catalogue-presentation-and-local-media.md).

```powershell
npm ci
npm run tauri -- dev
```

The workspace includes `src-tauri` (`unlimited-ninja-desktop`) and `frontend/`. Checks on 2026-10-01 (M9 closure): 278 frontend tests (31 M9), 31 relevant Rust tests (22 engine + 9 application), frontend formatting/TypeScript/build, Rust fmt/workspace Clippy, Tauri debug and targeted isolated M9 desktop smoke pass; earlier full/differential/scale evidence remains in the M9 report. Checks on 2026-10-01 (M8.1 closure): 435 Rust tests, 247 frontend tests, five inherited Python cases and thirteen real Windows desktop tests pass. Checks on 2026-10-01 (M8 closure): 402 Rust tests, 247 frontend tests, five inherited Python cases and thirteen real Windows desktop tests pass. Checks on 2026-09-30 (M7 closure): 329 Rust tests, 214 frontend tests, five inherited Python cases and twelve real Windows desktop tests pass. Checks on 2026-09-30 (M6 closure): 301 Rust tests, 191 frontend tests, five inherited Python cases and eleven real Windows desktop tests pass. Checks at the M5E closure: 244 Rust tests, 148 frontend tests and five inherited Python cases pass. Nine real Windows desktop tests passed and an isolated optimized-release smoke confirms persistence and the catalogue/user-data separation (M5D closure: 201 Rust, 99 frontend, seven desktop); final Explorer-context release acceptance closes M4.1 and M5A. Other builders, scenarios, optimizers and media management remain deferred. [Milestone 3](docs/11-milestone-3-status.md) documents the persistent desktop vertical slice.

For the optimized executable run `npm run tauri -- build --no-bundle`, then `target/release/unlimited-ninja-desktop.exe`. Keep its sibling `assets/` resources with the executable. Custom catalogues are never automatically replaced. ADR-018/019 permit backed-up upgrades only of exact archived reference packs; see CURRENT-STATE for completed native acceptance and deferred scope.

**Milestone 2A + Milestone 2 implemented:** generic asset metadata/references, application-owned repository interfaces and SQLite catalogue persistence. See [assets and persistence](docs/10-assets-and-persistence.md), [ADR-014](docs/adr/ADR-014-explicit-catalogue-assets.md) and [ADR-015](docs/adr/ADR-015-transactional-catalogue-repository.md). At its closure the workspace contained four crates: `domain`, `engine`, `application`, `persistence`.

Catalogue CLI (run from repository root; `target/` exists after compilation):

```powershell
cargo run -p persistence -- import target/catalogue.sqlite data/catalogue.json
cargo run -p persistence -- list target/catalogue.sqlite
cargo run -p persistence -- evaluate target/catalogue.sqlite accessory_set:senju data/tests/static/senju_full_set.json
```

Import replaces the complete catalogue snapshot transactionally, not a partial merge. Media files stay outside SQLite; the current catalogue (pack 0.6.0) imports eleven definitions and 68 registered assets. The original Milestone 2 pack had zero assets. Synthetic tests exercise explicit ninja/piece references, GIF and video metadata without inventing actual media files.

**Milestone 1 — Rust Core implemented:** workspace with `domain`, `engine` and `application`, JSON Schema validation + Serde loading, awakening resolution, static evaluator and auditable debug CLI. The five agreed cases pass in Rust, including parity with all reference totals and ledger contributions. See [implementation and Windows setup](docs/09-milestone-1-status.md) for scope and limits.

From a new PowerShell terminal in this directory:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p application -- data/tests/static/senju_full_set.json
```

The CLI prints JSON containing totals, ledger, immunities, inactive/unresolved effects and unresolved final stats. It checks the fixture assertions and returns a nonzero exit code on failure. An optional second argument supplies the repository root when running elsewhere.

Rust is pinned in `rust-toolchain.toml`; keep `Cargo.lock` for reproducibility. Python remains the executable reference and is not required to run the Rust core. SQLite is bundled by the Rust dependency. Milestone 2 closed with 38 passing Rust tests, including exact JSON/SQLite evaluation parity; the current suite is described above.

---

## Previous v0.3 material

# Unlimited Ninja Build Tool — Specification v0.3

Especificación viva del dominio, fixtures reales y primeros casos de cálculo ejecutables para validar el modelo antes de implementar la aplicación.

## Estado
- Prioridad: catálogo + constructores manuales + cálculo estático.
- Segundo nivel: cálculo por escenarios (`ON_SKILL`, `ON_ATTACKED`, pérdida de HP, etc.).
- Más adelante: optimizadores de Equipment, Accessories, Ninja Build y Formation.
- Fuera del alcance inicial: simulador completo de combate.

## Cambios v0.3
- Se define formalmente el `StaticEvaluator` como un evaluador de contribuciones trazables, separado del futuro `StatResolver` que calculará valores finales del HUD.
- La clasificación `ATTRIBUTE` / `COMBAT_STAT` se mantiene como taxonomía neutral: no implica una jerarquía matemática base→derivado.
- Fórmulas desconocidas (`FORCE -> Physical Attack`, `AGILITY -> Speed`, etc.) ya no bloquean el cálculo: se preservan las contribuciones y el valor final se marca como no resuelto.
- `Decreases enemies' Attack -X%` se representa como `stat:attack` negativo aplicado a targets enemigos. `WEAKEN_ENEMY_ATTACK` sigue siendo una stat distinta del portador.
- Se añaden cinco casos de prueba ejecutables: Senju, Yin-Yang Equipment, Natsu AW2, Nezuko por naturalezas y Shodai AW3.
- Se añade un evaluator Python de referencia únicamente como especificación ejecutable; no es la implementación final del core.

## Cambios heredados de v0.2
- `FORCE`, `CHAKRA`, `AGILITY` y `POWER` no se etiquetan como “base” frente a stats “derivados”.
- `HP` y `POWER` son stats distintos; `POWER` contribuye a `HP` mediante una fórmula aún desconocida.
- Accessories usan sus ocho slots reales: Headband, Necklace, Pendant, Amulet, Bangle, Bracelet, Gloves y Ring.
- Los pair bonuses declaran los dos slots concretos que los activan.

## Estructura
- `docs/00-product-scope.md`
- `docs/01-domain-model.md`
- `docs/02-mechanics-glossary.md`
- `docs/03-data-schema.md`
- `docs/04-open-questions.md`
- `docs/05-static-calculation.md`
- `docs/adr/`
- `schemas/content.schema.json`
- `schemas/calculation-test.schema.json`
- `data/reference/`
- `data/examples/`
- `data/tests/`
- `tools/reference_static_evaluator.py`

## Fixtures de contenido
1. Natsu Dragneel
2. Kamado Nezuko
3. Shodai Hokage
4. Yin-Yang Equipment
5. Senju Accessories

## Validación actual
- 5/5 fixtures de contenido válidos contra `content.schema.json`.
- 5/5 casos de cálculo válidos contra `calculation-test.schema.json`.
- 5/5 casos pasan el evaluator de referencia.

Ejecutar:

```bash
python tools/reference_static_evaluator.py
```

Los documentos y JSON son la fuente de verdad del proyecto. La memoria del chat es sólo apoyo.
