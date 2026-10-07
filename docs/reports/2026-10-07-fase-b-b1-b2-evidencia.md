# Fase B B1/B2 — integración intermedia de evidencia

Fecha: 2026-10-07. Base `a0346ceb3755d3c6f22ef99f9fac195ce8085d95`, rama
`feat/milestone-1-rust-core`; HEAD permanece igual. Entrega implementada, pendiente de revisión
manual completada: **aceptado funcionalmente**. Checkpoint independiente:
`feat(strategy): expose mechanical impact evidence` (resolver hash con Git). Fase B no está completa.
Contrato: [docs/45](../45-strategic-impact-evidence.md).

## Arquitectura y alcance

Nueva capa `application::strategic_impact_evidence`: DTO versionado, proyección preparada de Fase A,
Self, receptor real automático, grupos equivalentes con metadata/provenance completas y escenarios
de rival separados. Se reutiliza el comando de explicación existente, bajo demanda al abrir Why?.
Frontend presenta Mechanical Impact separado de las bandas legacy. No cambia el engine ni el catálogo.

Se incluye el filtro Role para Ninja como restricción posterior al ranking: All idéntico, counts
legacy conservados y aviso del número visible. No restringe receptores Allies ni recalcula bandas.
Contribution y Point of view conservan nombres y comportamiento. Gear no recibe la nueva proyección.
Current mantiene solo la semántica de Awakening; Nature continúa siendo hipótesis BestCompatible.

Rival Unspecified es **provisional de esta iteración**, no una decisión definitiva de Fase B.
Antes de B5/B6 deberá revisarse una política Compatible opponent. Por ahora las suppressions
condicionadas solo aparecen en escenarios Self separados; no hay búsqueda bajo esas condiciones.

## Diez casos comprobados

Tests de aplicación sobre el paquete real, tests de Fase A conservados y explicación por IPC y UI reales
de los diez casos (todos accesibles con Tanking Moderate; no se fuerza su búsqueda Anti-Control).
Valores de MAX / Formation-aware / rival Unspecified:

| Ninja | Evidencia relevante |
|---|---|
| Shodai Hokage | Self DR/AIR140 =70+40+30; Ally70 =40+30; FDR30 separado. |
| Madara Moon's Eye | Self CC70 =45+25 con Fire/Earth/Thunder; baseline45; #1/38 Supports en ese máximo; DR/AIR115, FDR40, HP100, RID30 separado. |
| Orochimaru Akatsuki | DEF50 y Enemy ATK−35 como componentes separados, nunca85; FDR40 y RID20 visibles. |
| Jugo Sage | HP140 en Survivability; FDR Self0, Ally30 bajo requisitos de role. No se modifica su antigua banda Tanking. |
| Jigen | HP105 separado; CC80 con Nature compatible Earth. |
| Utakata | CC Self30 con Water, Ally30 a Water; no mayor valor bruto inventado para Allies. DR/AIR Self65 con rival desconocido; el 105 del diagnóstico necesita un rival cualificado. |
| Neji | Enemy Control Rate−30 → defensive CC+30 certificado. Evidencia correcta aunque la búsqueda Anti-Control siga limitada por el scorer antiguo. |
| Sakon Ukon | Principal CC0; escenario Wind CC30; escenario Fire Enemy ATK−50, sin unirlos. |
| Kakashi Kamui | CC Self80, Support Ally35, Assaulter Ally25; alternativas no ocultadas por el máximo. |
| Karin Guyver | HP85 =60+50−25; AIR100 =75+40−15. Débitos conservados, FDR0 separado. |

No se realiza otra auditoría completa. Los tests verifican además que todos los átomos proceden
del emisor, que la evidencia no muta los 185 perfiles legacy y que la query histórica permanece
Jugo/Utakata. Neji no recibe una banda artificial para hacerlo aparecer.

## Validación

- `cargo test --workspace --offline`: **954 passed /0 failed /26 ignored**. Siete nuevos tests activos
  de aplicación, incluida la distinción entre partes independientes de Nature y mínimos con un débito
  condicionado. Tests de Fase A conservados. Medición opt-in ejecutada aparte.
- `npm test -- --maxWorkers=2`: **33 suites /565 passed /0 failed**, seis tests nuevos de frontend.
  El primer pase concurrente con el workspace tuvo timeouts de tests anteriores; el pase completo
  con concurrencia reducida y los tests afectados vuelven a pasar. No se cambian timeouts/configuración.
- TypeScript y Vite: pasan dentro de `npm run tauri -- build --debug --no-bundle`.
- `cargo clippy --workspace --all-targets --offline -- -D warnings`, rustfmt, Prettier y diff-check: limpios.
- Tauri DEBUG ejecutable generado en el directorio separado indicado abajo. Vite conserva el aviso
  de chunk grande (~956 kB de JS antes de gzip); no bloquea la build y no se amplía alcance para dividirlo.
- Dos smokes relevantes **2/2 passed**: Guided Discovery existente y nuevo B1/B2 sobre paquete real.
  IPC + UI de diez casos, Role/post-ranking, gear sin evidencia, resultados idénticos antes/después,
  SQLite de catálogo y usuario idénticos byte a byte; sin errores JavaScript.
- Engine, catálogo, dependencias/lockfiles e informes diagnósticos históricos permanecen sin cambios.

Logs reproducibles: `target/b1b2-*.log`. Capturas y mediciones finales:
`target/desktop-smoke-Hyb0sp/`, incluido `mechanical-impact-observations.json`, `mechanical-context.png`
y diez capturas por Ninja. Se inspeccionaron visualmente las capturas de Context, Madara y Neji:
Nature y requisito visibles junto al valor, separación de capas y flecha de certificación correctas;
los detalles largos requieren scroll. Refine puede plegarse. Role usa una fila compacta dentro de Refine.
Perfiles/smokes ignorados; no se abre ni escribe el perfil instalado del usuario, cuya app anterior sigue abierta.

## Rendimiento

Medición DEBUG de la build por IPC real, índice ya caliente, con provenance y serialización completa.
No es un benchmark release; había otros tests en la máquina. El roundtrip medido desde Playwright
incluye IPC y transporte CDP de automatización; no incluye el render React y no es una medida aislada
del tiempo que percibe el jugador. El tiempo de evidencia/Allies es medido dentro de Rust.

| Caso | Roundtrip IPC/CDP ms | Evidencia ms | Allies ms | Receptores / contextos lógicos | Contextos proyectados | Payload bytes |
|---|---:|---:|---:|---:|---:|---:|
| Shodai | 209.5 | 79.6 | 45.4 | 80 /480 | 18 | 231543 |
| Madara | 168.9 | 51.5 | 12.0 | 80 /480 | 6 | 233221 |
| Orochimaru | 155.5 | 57.2 | 13.6 | 80 /480 | 6 | 219223 |
| Jugo | 129.7 | 29.4 | 11.8 | 68 /408 | 6 | 183426 |
| Jigen | 265.4 | 115.8 | 63.0 | 80 /480 | 18 | 277514 |
| Utakata | 230.7 | 93.0 | 35.2 | 80 /480 | 18 | 309302 |
| Neji | 129.7 | 41.4 | 9.5 | 80 /480 | 6 | 188118 |
| Sakon | 189.6 | 64.5 | 11.9 | 80 /480 | 6 | 301239 |
| Kakashi | 195.9 | 79.5 | 35.8 | 80 /480 | 12 | 267398 |
| Karin | 129.7 | 30.9 | 10.4 | 68 /408 | 6 | 208442 |

El payload es **todo Why?**, incluida la explicación legacy. La agrupación exacta reduce las
proyecciones de 408–480 a 6–18 sin perder los Actors reales. Sakon examina 486 contextos de rival
y conserva dos escenarios; Utakata 486 y uno. Los otros ocho casos no necesitan escenarios de rival.
No se precalculan breakdowns de todas las cards. Índice/catálogo frío en la medición de aplicación:
~1.16 s; Why? caliente de cuatro casos ~39–105 ms sin IPC. JSON detallado y timings están en los logs.

Reproducción desde raíz (DEBUG existente):

```powershell
cargo test --workspace --offline
npm test -- --maxWorkers=2
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo fmt --all -- --check
npm run format:check
git diff --check
cargo test -p application --test strategic_impact_evidence --offline -- --ignored --nocapture
$env:CARGO_TARGET_DIR = "$PWD/src-tauri/target/b1b2-debug"
npm run tauri -- build --debug --no-bundle
$env:UNLIMITED_NINJA_SMOKE_DEBUG_EXECUTABLE = "$PWD/src-tauri/target/b1b2-debug/debug/unlimited-ninja-desktop.exe"
node --test --test-name-pattern='Guided Discovery|B1 B2' tools/desktop-smoke.mjs
```

El smoke de paquete real necesita `target/debug/persistence.exe`, construido por el workspace.
Si falta: `cargo build -p persistence --offline` antes de establecer el directorio alternativo.

## Plan exacto de prueba manual

1. Cierra la instancia anterior cuando quieras probar y ejecuta
   `src-tauri\target\b1b2-debug\debug\unlimited-ninja-desktop.exe` desde el repositorio. Esta build usa
   el perfil normal cuando la abres tú; los smokes automatizados usan otro perfil aislado.
2. LIBRARY → Guided Discovery. Ninja, Tanking, Moderate or better, Max, Formation-aware,
   Point of view All, Role All. Los resultados/bandas antiguos deben conservarse.
3. Busca Madara/Shodai/Utakata/Karin en las páginas de resultados y abre Why?. En Mechanical Impact,
   expande las métricas; comprueba Nature junto al número, breakdown firmado y provenance.
   Los detalles largos hacen scroll en el panel derecho. Puedes plegar Refine para ganar espacio.
4. Cambia entre Self y Compatible ally. Cada valor corresponde a un receptor real con requisitos;
   abre alternativas/coherent context para role/Nature distintos. En Self + Ally comprueba dos
   valores independientes y ningún total o banda conjunta.
5. Revisa HP en Survivability y ATK/DEF/counters en Coherent context. Para Sakon abre Conditional /
   alternative scenarios: Fire y Wind son alternativas. Potential no introduce Conditional/Event
   en los totales nuevos aunque sí afecte al scorer legacy.
6. Role Supporter limita las cards, mantiene bandas/orden y muestra counts legacy con un aviso del
   número filtrado. No cambia el conjunto de receptores compatibles. Base/Current omiten rank no comparable.
7. Equipment/Accessories deben conservar controles legacy, sin Role ni Mechanical Impact.
8. No encontrar Neji bajo Anti-Control es una limitación esperada: impacto no filtra todavía. Prueba
   su explicación mediante otro perfil que lo liste; no se alteró la búsqueda para forzar su aparición.

## Límites y trabajo posterior

Esta entrega muestra máximos independientes por métrica, y parejas por una métrica; no implementa
la futura conjunción de varios objetivos ni sus thresholds. Solo hay escenarios de rival para Self,
no optimización de aliados bajo otro rival. No se añaden bandas/eHP/pesos, offensive Control,
formaciones completas ni badges Library. El payload completo conserva todas las identidades/contextos
equivalentes; es mayor que la explicación antigua y se carga solo para el Ninja seleccionado.

Feedback manual: la evidencia funciona; la búsqueda legacy sigue siendo la limitación prevista.
El usuario autoriza cerrar B1/B2 en un commit independiente y comenzar un milestone separado de discovery
mecánico, sin commit final antes de su nueva prueba. Se incorpora [la nueva semántica](../46-mechanical-impact-discovery.md):
requisitos propios BestCompatible; mínimos generales certificados para rival, matchups aparte, poblaciones
mecánicas separadas Self/Allies, capas independientes y sin lift por breadth ni suma de ATK/DEF/HP.
Este checkpoint no implementa funcionalidad del nuevo scorer.

## Archivos

- `crates/application/src/strategic_impact_evidence.rs`, `lib.rs`, `strategic_discovery.rs`.
- `crates/application/tests/strategic_impact_evidence.rs`, `strategic_discovery.rs`.
- `frontend/src/MechanicalImpact.tsx`, `MechanicalImpact.test.tsx`, `mechanicalImpactFixtures.ts`.
- `frontend/src/GuidedDiscovery.tsx`, `GuidedDiscovery.test.tsx`, `strategicApi.ts`, `style.css`.
- `src-tauri/src/strategic.rs`: solo adaptación de un literal de test al DTO extendido.
- `tools/desktop-smoke.mjs`: smoke existente ampliado y nuevo smoke del paquete real.
- `docs/45-strategic-impact-evidence.md`, este informe, `docs/CURRENT-STATE.md`,
  `START-HERE-NEXT-SESSION.md`, referencias intermedias en `docs/43` y `docs/44`.
