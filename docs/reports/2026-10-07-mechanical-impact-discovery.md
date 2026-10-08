# Mechanical Impact Discovery — entrega para revisión

2026-10-07. Rama `feat/milestone-1-rust-core`. Milestone implementado para prueba manual;
**sin commit final, sin migración definitiva y sin declarar Fase B completa**.

## Checkpoint y aislamiento

B1/B2 aceptado funcionalmente y cerrado en commit independiente
`8f611c9f7923f6659be0d882d091be8e106ff361` — `feat(strategy): expose mechanical impact evidence`.
Antes de las nuevas funciones, el árbol quedó limpio sobre ese commit. Su documentación incorpora
el feedback recibido sobre requisitos controlables, cobertura del rival y limitaciones del discovery legacy.
El nuevo modelo, sus tests y esta documentación quedan en working tree para revisión.
No se modifican catálogo, lockfiles, thresholds legacy, normalización legacy ni sus poblaciones.

## Arquitectura y contratos

- Engine: `strategic::impact::envelope` añade `NinjaImpactProjector::general_envelope`.
  Phase A `project()` mantiene su semántica. La envolvente conserva clases de rival, operaciones,
  débitos, selectors, provenance, exclusiones y witnesses del mínimo/máximo de cada métrica.
- Application: `mechanical_discovery`, versión `ninja-mechanical-discovery-v1`.
  Request: perfiles Tanking/Damage/Anti-Control, Moderate/High, Any/Self/Allies/Self+Allies,
  role de salida, Max/Base/Current y capa opcional. El rival es General en esta revisión.
  Respuestas tipadas incluyen fuente/etapa, destinatarios reales, Natures compatibles, requisitos,
  métricas general/matchup, component/layer bands, breadth, estados, poblaciones y diagnósticos.
- DTOs principales: `MechanicalRequest`, `MechanicalResponse`, `MechanicalWitness`,
  `MechanicalExplanation`, `MechanicalPopulation`; engine `GeneralOpponentEnvelope`,
  `EnvelopeValue`, `OpponentClass`, `OpponentUniverse`.
- Desktop read-only: `discover_mechanical_impact`, `explain_mechanical_impact`,
  `get_mechanical_populations`. Comparten el índice MAX cacheado e invalidado por identidad
  de catálogo; Base/Current se evalúan contra esa referencia. Current resuelve Awakening,
  sin inferir Nature de una Saved Build.
- Frontend: `DiscoveryEvaluation` separa Mechanical Impact de Current Profiles.
  `MechanicalDiscovery` contiene búsqueda, cards y Why? propios; `mechanicalApi` mantiene
  contratos y decodifica la explicación con registry compartido de atoms originales.
  Why? es lazy; las cards no incorporan todos los breakdowns.

Allies usa exclusivamente Ninja reales activos, metadata real, exclusión del emisor y compatibilidad
básica de dos actores por capacidad de role. Solo varía Nature; no añade el kit del receptor.
Agrupa receptores de idéntica aplicabilidad, conservando su metadata completa y todas las evidencias.

Self exige la query completa en un contexto propio. Allies exige la query completa para un receptor.
Any es una query completa Self OR una query completa Allies. Self+Allies exige ambas de manera independiente,
con witnesses que coexisten, sin sumar magnitudes ni crear banda conjunta. Los máximos independientes de
las poblaciones no son utilizados como witness de una query AND. Why? señala alternativas que no cumplen
la query completa. Nature sigue siendo hipótesis controlable, visible junto al resultado.

## General floor y matchup

Para cada contexto propio fijo: `general_floor(metric) = min_enemy metric(context, enemy)`;
`matchup_max(metric) = max_enemy metric(context, enemy)`. La elección controlable del jugador se realiza
fuera de ese mínimo: `max(player choice) min(enemy)`. No se selecciona automáticamente el mejor rival.

El universo conservador considera actores enemigos activos/vivos: tres roles, seis Natures incluyendo
None, gender sin especificar/Male/Female, combat type sin especificar/los tres tipos, ambos flags main,
identidades mencionadas más Other y todas las combinaciones de groups mencionados incluyendo ninguno.
Solo se expanden dimensiones referenciadas por selectors admitidos al total simultáneo. Las clases son
exactas por máscara de aplicabilidad; sus tamaños describen cobertura lógica, **no probabilidades**.
No se infieren correlaciones identidad/group ni se ponderan roles por daño/meta/frecuencia del catálogo.

Una partición exhaustiva role30/30/40 certifica floor30 y máximo40 en Support. Fire50 solo certifica
floor0 y matchup50 Fire. Universal20 más Fire30 adicional conserva floor20 y Fire50 bajo operaciones
compatibles. Fire y Wind nunca se unen. Gender/group incompletos mantienen gaps en cobertura.
Se conservan penalizaciones y operaciones originales. Componentes ATK/DEF tienen floors independientes.
El presupuesto exacto es32768 combinaciones lógicas/15 predicates de group; excederlo devuelve error
explícito, sin fallback optimista. Conditional/Event y operaciones no certificadas siguen como exclusiones.

## Bandas, poblaciones y orden

Ver [informe de poblaciones y once acceptance cases](2026-10-07-mechanical-impact-populations.md)
y [dataset íntegro](2026-10-07-mechanical-impact-populations.json): 22 poblaciones nuevas de81 emisores,
separadas por receptor y magnitud efectiva. Incluyen cinco escalares certificados y seis componentes
ATK/DEF por lado. DR/AIR y Final Damage tienen poblaciones ofensivas y defensivas; Anti-Control es defensivo.
HP no tiene banda de Mitigation. No se reutilizan poblaciones de stats de origen.

Se adopta explícitamente la matemática configurable de normalización sobre estas nuevas poblaciones,
sin ajustar sus defaults: percentiles .35/.60/.80/.93; ratios .75/1/1.25/1.6; High exige ratio>1;
shrinkage n0=3; rare≤3; template modal≥.60 o prevalencia≥.80; Tukey1.5/unlock outlier para Exceptional.
Las81 filas, ceros/débitos, mediana global y percentiles se conservan. Median de ratio/ECDF se calcula
en contribuyentes positivos; prevalencia mantiene denominador81. El informe muestra mínimos observados
que califican, no nuevos thresholds absolutos. Base/Current no reconstruyen benchmarks.

Cada capa toma la mejor banda válida de sus componentes; Tanking/Damage toman su mejor capa sin lift.
ATK/DEF permanece vectorial: DEF y Enemy ATK son mecanismos independientes; DEF física/estratégica son
canales del mismo mecanismo. Se muestran componente primario, secundarios y completitud, sin suma85.
RID/counters y HP no aportan puntos. Breadth cuenta capas High por separado y no modifica bandas.
La elección de witness respeta magnitudes comparables/dominancia sin sumar capas; orden general agrupa
por banda y usa nombre/ID estable en lo incomparable. Con capa escalar elegida se ordena por esa magnitud
en su lado; vectores comparables respetan dominancia. No se presenta ranking absoluto entre capas.
Role filtra únicamente emisores; no cambia referencias ni receptores. No hay segunda banda/rank por role.

| Perfil | Impact | Moderate+ | High+ |
|---|---|---:|---:|
| Tanking | Any | 46 | 25 |
| Tanking | Self | 44 | 23 |
| Tanking | Allies | 45 | 25 |
| Tanking | Self+Allies | 43 | 23 |
| Damage | Any | 48 | 25 |
| Damage | Self | 41 | 15 |
| Damage | Allies | 45 | 23 |
| Damage | Self+Allies | 38 | 13 |
| Anti-Control | Any | 52 | 19 |
| Anti-Control | Self | 38 | 17 |
| Anti-Control | Allies | 27 | 4 |
| Anti-Control | Self+Allies | 13 | 2 |

MAX, RoleAll, General, sin capa específica. Tanking+Anti-Control/High/Any devuelve9 resultados:
Hashirama-Madara, Hinata (Soccer Star), 5-tail Han, Hyūga Neji, Kakashi (Kamui), Shodai,
Madara Moon's Eye, Utakata y Uzumaki Boruto. La misma selección visible Current Profiles devuelve2:
Jugo Sage y Utakata. Los modelos son comparables desde el selector; sus semánticas se indican por separado.

## Acceptance y anomalías

Los once casos se verifican por tests de catálogo y por IPC en la aplicación DEBUG.

- Shodai entra por DR/AIR Exceptional: Self140=70+40+30, Ally70=40+30; FDR30 independiente.
- Madara CC70=45+25 con Fire/Earth/Thunder es High Self, con requisito visible. DR/AIR, FDR, HP/RID separados.
- Orochimaru DEF50 y EnemyATK−35 general son dos mecanismos, nunca85; FDR40 Very High y RID20 separado.
- Mitsuki real: general EnemyATK30, máximo40 vs Support; DR/AIR125 Very High y FDR35 mantienen sus fortalezas.
- Sakon: general EnemyATK0/CC0 desde las señales condicionadas; Fire50/Wind30 quedan en escenarios distintos.
  Su Tanking puede entrar por otras capas reales, sin convertir los matchups en universales.
- Utakata CC30 Water: SelfMinor, AlliesHigh. El mismo bruto recibe referencias distintas.
  Sus atoms reales producen DEF Self90 compatible/Ally50; no se impone la comparación hipotética DEF50 Self.
  Mayor DEF y ausencia de EnemyATK general hacen su vector incomparable con el de Orochimaru.
- Jugo HP140 separado, SelfFDR0, AllyFDR30 por role. TankingModerate; SelfCC60 High;
  no entra TankingHigh ni el ANDHigh por HP.
- Neji EnemyControlRate−30 universal certifica CC30: SelfMinor/AlliesHigh; ahora descubrible por Any/Allies.
  No se fuerza High Self para validar una intuición nominal.
- Jigen HP105 separado, CC80 compatible Very High; TankingModerate no sube por HP.
- Kamui CC80 Self; SupportAlly35 Very High, AssaulterAlly25 Moderate; nunca kit externo.
- Karin HP85=60+50−25 y AIR100=75+40−15 mantienen débitos; SelfTankingMinor/AllyHigh.

Hay199 filas fuente/métrica positivas bajo template calificadas None, con solapamiento entre entidades:
41 SelfDR defensivo,42 SelfDR ofensivo,55 SelfATK y61 AlliesATK. La UI las presenta como
Baseline/unbanded, no ausencia mecánica. No se promocionan automáticamente a Moderate.
El naming/política de baseline requiere revisión antes de una migración definitiva.

## Validación

- Rust workspace:965 passed,0failed,26ignored; logs `target/mechanical-workspace-tests.log`.
- Últimos cambios Rust: application lib17 +integration2 pasados; `target/mechanical-final-targeted.log`.
  Phase A conserva sus tests; se añaden tests sintéticos envelope para universal, role exhaustivo,
  Nature gap/Fire+Wind, stacking, gender/group, débitos/operaciones y rechazo de Nature no fija.
  Application cubre serialización, poblaciones Self/Allies, AND/coexistencia, capacidad/exclusión del emisor,
  Nature, ausencia de kit receptor, dominancia, role, Current, legacy y gear inalterados.
- Frontend completo:571 tests/35files; últimos componentes afectados:10 tests/3files.
  API registry lossless, rendering, lazy Why?, filtros, separación de modelos y gear.
- TypeScript, Clippy workspace/alltargets `-D warnings`, rustfmt, Prettier y diff-check pasan.
- Build Vite/TauriDEBUG pasa. Persiste el aviso de tamaño del bundle Vite (~972KB), no error.
- Smokes previos reales Guided Discovery/B1B2 y nuevo smoke Mechanical pasan en datos/WebView aislados.
  Verifican query/explicación,11 casos,22 poblaciones,24 conteos, role, cambio de modelo,
  ausencia de cambios DB/user-data y errores de WebView. No se utilizan datos personales para el smoke.

## Rendimiento y capturas

Mediciones DEBUG locales, no SLA de release. El índice se construye una vez; Why? no se precarga en cards.
Las referencias/MAX son reutilizables y las explicaciones comparten atoms originales sin perder provenance.
Smoke final: `target/desktop-smoke-INrZZx`, log `target/mechanical-desktop-final.log`,41.6s,1passed/0failed.
Índice frío3999ms; primera query IPC4159ms. Las24 queries calientes tardan0.44–8.07ms en backend
(media2.35ms); payload de consulta55,573–1,477,850 bytes según cantidad de cards/witnesses.
Estos tiempos backend no son latencia completa de render. Why? IPC incluye serialización/transporte,
no interacción humana ni layout final. El candidato recibido se agrupa por aplicabilidad;480 equivale
a80 receptores×6Natures,408 a68×6 tras capacidad. No son480 aliados distintos.

| Ninja | Why? IPC ms | Ally resolver ms | Candidatos/contextos Ally | Proyecciones Ally | Grupos entregados | Payload bytes |
|---|---:|---:|---:|---:|---:|---:|
| Shodai | 83.8 | 73.3 | 480 | 24 | 4 | 129832 |
| Madara | 70.7 | 15.6 | 480 | 12 | 4 | 129539 |
| Orochimaru | 53.3 | 16.5 | 480 | 12 | 2 | 89744 |
| Mitsuki | 85.8 | 27.3 | 480 | 12 | 4 | 141796 |
| Sakon | 134.4 | 48.6 | 480 | 12 | 6 | 199230 |
| Utakata | 123.4 | 53.4 | 480 | 24 | 8 | 181466 |
| Jugo | 44.6 | 23.5 | 408 | 12 | 2 | 79997 |
| Neji | 42.0 | 9.8 | 480 | 12 | 2 | 73862 |
| Jigen | 125.5 | 89.1 | 480 | 24 | 8 | 202251 |
| Kamui | 92.7 | 29.0 | 480 | 18 | 6 | 162328 |
| Karin | 71.8 | 16.7 | 408 | 12 | 4 | 126135 |

Los grupos entregados incluyen Self y Allies; las proyecciones cuentan contextos de Ally tras agrupación
previa. El JSON local `mechanical-discovery-observations.json` conserva cobertura/clases,11 witnesses,
24 conteos, tiempos y payload. Son artefactos de validación ignorados por Git.

Capturas del WebView real,1280×850, revisadas visualmente:

- [Mechanical controls / misma query AND](../../target/desktop-smoke-INrZZx/mechanical-impact-comparison.png).
- [Mechanical cards:9 resultados, capas/recipient/Nature](../../target/desktop-smoke-INrZZx/mechanical-impact-result-cards.png).
- [Current Profiles:2 legacy, Jugo por HP](../../target/desktop-smoke-INrZZx/current-profiles-result-cards.png).
- [Why? Shodai:floor140 y capas separadas](../../target/desktop-smoke-INrZZx/mechanical-discovery-shodai-why.png).

## Archivos cambiados

- Engine: `crates/engine/src/strategic/impact/{envelope.rs,mod.rs,project.rs}`;
  `crates/engine/tests/strategic_impact.rs`.
- Application: `crates/application/src/{mechanical_discovery.rs,lib.rs,strategic_discovery.rs,
  strategic_impact_evidence.rs}` y `crates/application/tests/mechanical_discovery.rs`.
  Los cambios en discovery legacy son acceso al snapshot/signals y almacenamiento de caché independiente,
  sin modificar su cálculo. El copy del bloque B1 distingue el modelo nuevo del histórico.
- Tauri: `src-tauri/src/{strategic.rs,lib.rs}`.
- Frontend: nuevos `DiscoveryEvaluation.tsx`, `MechanicalDiscovery.tsx`, `mechanicalApi.ts` y sus tests;
  integración `App.tsx`, CSS scoped, fixtures/asserts históricos en `GuidedDiscovery.test.tsx`,
  `MechanicalImpact.test.tsx`, `mechanicalImpactFixtures.ts`.
- Herramientas: `tools/desktop-smoke.mjs`, `tools/report-mechanical-impact.py`.
- Docs: `docs/46-mechanical-impact-discovery.md`, `docs/CURRENT-STATE.md`,
  `START-HERE-NEXT-SESSION.md`, este informe y poblaciones Markdown/JSON.

## Prueba manual exacta

Ejecutable:
`C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool\src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe`.
Es un DEBUG con frontend empaquetado; no requiere servidor Vite ni installer. No usar el antiguo installer
Release ni la ruta histórica B1/B2 para identificar esta entrega. Los artefactos DEBUG no se versionan.

1. Cierra la instancia anterior de Unlimited Ninja Tool y abre ese `.exe` (doble clic).
   Alternativa PowerShell desde cualquier directorio:
   `& 'C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool\src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe'`.
2. Guided Discovery → Ninjas → Evaluation Mechanical Impact. Espera la construcción inicial del índice.
   Max, RoleAll, OpponentGeneral; selecciona Tanking y Anti-Control, ImpactAny, High or better:
   deben ser9 resultados en el catálogo actual de81. Shodai/Neji están; Jugo no.
3. Why? Shodai: DR/AIR140, composite con provenance y FDR separado.
   Anti-Control/Self/High: Madara70 con Fire/Earth/Thunder. Anti-Control/Allies/High:
   Utakata30 Water y Neji30 certificados. Usa paginación para localizar nombres.
4. Tanking/Self/High: Orochimaru FDR40 y vector DEF50/EnemyATK35 sin suma; Mitsuki floor30/max40;
   Sakon muestra Fire/Wind en escenarios distintos. Jugo solo aparece con mínimo menor por su mitigación;
   HP140 permanece Survivability. En Why? puedes elegir otros witnesses y ver si cumplen la query completa.
5. Cambia a Current Profiles y replica Tanking+Anti-Control/High/Max/All/Formation-aware:
   Jugo/Utakata son los2 legacy. No se ha corregido ni borrado ese scorer.
   Cambia Role: solo reduce emisores; vuelveAll. Equipment/Accessories solo ofrecen Current Profiles.
   Current selecciona Awakening guardado; no importa Nature de Saved Builds.

## Límites y siguiente decisión

La build es de revisión. Offensive Control permanece legacy; Opponent compatible/specific matchup queda
pendiente. General solo certifica cobertura exacta según el universo declarado. Conditional/Event,
operaciones no certificadas y componentes flat/weaken/ignore no reciben bandas mecánicas nuevas.
No hay eHP, pesos arbitrarios, lifts por breadth, formación de cuatro, power ranks por role ni badges Library.
El primer índice DEBUG puede tardar varios segundos; el payload de una query amplia puede superar1MB.
La revisión manual debe decidir si acepta las bandas/política template y la presentación vectorial antes
de preparar el commit del milestone. No se inicia migración definitiva después de esta entrega.

## Corrección durante revisión manual — scroll

El usuario detectó que las cards y la paginación quedaban recortadas por la ventana y no eran
accesibles mediante scroll. Faltaba limitar el alto del wrapper al espacio disponible y darle
un contenedor con overflow vertical. `DiscoveryEvaluation`/CSS ahora usan un layout flex acotado,
selector Evaluation fijo y contenido Mechanical con scroll vertical, también enfocable por teclado.
Se conserva la paginación existente de8 resultados y no se cambia evaluación/query/scoring.
Current Profiles conserva sus paneles con scroll dentro del mismo espacio disponible.

DEBUG reconstruido en la misma ruta de revisión.19 tests frontend afectados, TypeScript/build,
Prettier y diff-check pasan. El smoke real se amplió con ventana1280×640,13 resultados
Damage/Self+Allies/High, rueda nativa en el margen del contenido, pager visible y transición
de8 cards a5 y vuelta; pasa junto a los casos/legacy/gear anteriores.
Los antiguos smokes solo usaban `scrollIntoView`, insuficiente para detectar overflow recortado;
el nuevo comprueba el scroll de usuario y espera a que termine el reposicionamiento con teclado.
Artefactos: `target/mechanical-scroll-smoke.log`, `target/desktop-smoke-Wr6wZh`.
[Segunda página con scroll en ventana corta](../../target/desktop-smoke-Wr6wZh/mechanical-scroll-page-two.png).
Binario actualizado2026-10-07 22:59:32 Europe/Madrid. Cerrar la instancia antigua y volver a abrir
`src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`. Sin commit final.
