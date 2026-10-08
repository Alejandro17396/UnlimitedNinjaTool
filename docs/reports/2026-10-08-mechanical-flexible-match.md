# Mechanical Impact — cumplimiento flexible y ordenación

Último feedback manual: el usuario acepta el funcionamiento y solicita identificar el destinatario
en cada badge, incluso al hacer scroll fuera de la cabecera del witness. Corregido solo en presentación:
`Self Tanking`, `Ally Tanking`, `Self Anti-Control`, `Ally Anti-Control` (también Damage),
en cards y Why. No cambia engine, DTOs, requisitos, ranking, bandas ni conteos. Sin commit final.
Validación de esta corrección: 10 tests frontend, TypeScript, Prettier y diff-check pasan;
build DEBUG actualizada y smoke real Mechanical discovery pasan. El smoke comprueba las cuatro
etiquetas Self/Ally de Tanking/Anti-Control. Logs: `target/mechanical-recipient-label-tests.log`,
`target/mechanical-recipient-label-build.log`, `target/mechanical-recipient-label-smoke.log`.

Entrega de revisión del 2026-10-08, modelo `ninja-mechanical-discovery-v3`.
Sobre el checkpoint B1/B2 `8f611c9f7923f6659be0d882d091be8e106ff361`.
Sin commit final: pendiente de prueba manual del usuario.

## Contrato aprobado

La relajación modifica la intensidad exigida, nunca la presencia. Para cada contexto coherente:

1. Todos los requisitos seleccionados tienen una contribución general positiva.
2. Al menos K requisitos alcanzan la banda mínima solicitada.

`match_count: null` (default) significa Todos y sigue dinámicamente N. Un entero entre 1 y N
selecciona At least K; cero, valores superiores a N y perfiles duplicados se rechazan.
Self/Allies tienen N = perfiles seleccionados. Any usa N en un solo lado: Self OR un aliado,
nunca mezcla lados. Self + Allies tiene N = dos veces los perfiles y exige una pareja compatible;
ambos lados mantienen todos sus requisitos presentes, aunque algunos estén por debajo del mínimo.
Con tres perfiles, Self + Allies ofrece hasta seis requisitos; no enumera formaciones.

Presencia: Anti-Control general efectivo > 0; para Tanking/Damage, algún componente general positivo
de una capa válida del perfil. Si hay filtro de capa, debe pertenecer a esa capa. Un vector tiene
presencia cuando alguno de sus componentes válidos es positivo, sin sumar componentes.
Baseline/unbanded positivos cuentan como presentes; no alcanzan automáticamente una banda.
HP, robustez/counters, máximos de matchup y Conditional/Event excluidos no sustituyen una función ausente.
Las magnitudes y requisitos ya conservan operaciones, débitos, provenance y coherencia de rival.

## Selección y orden

Cada pareja/contexto se evalúa completa. Se elige el witness por la misma prioridad utilizada en las cards:

1. Número de requisitos que alcanzan el mínimo.
2. Cantidad de requisitos en Exceptional; después Very High, High, Moderate y Minor, lexicográficamente.
3. Desempates mecánicos previamente defendibles: capa escalar en el mismo lado o dominancia vectorial.
4. Orden estable por nombre/ID para empates restantes.

No hay suma de valores, pesos, suma de ranks de bandas, banda conjunta ni lift por breadth.
La ordenación expresa cumplimiento de la query, no potencia absoluta entre capas diferentes.
Ejemplo: con cuatro requisitos presentes y Moderate+, dos Very High y dos Moderate preceden
a un Very High y tres Moderate. Al buscar High+, el número de requisitos High+ tiene prioridad
sobre un único Exceptional.

## DTOs y UI

`MechanicalRequest.match_count` es opcional y conserva por defecto la búsqueda estricta.
El mínimo admite Moderate, High y Very High; no se retocan parámetros de normalización.
Cards y Why incluyen `MechanicalFulfillment` con minimum/required/total/present/met y cada
`RequirementResult` (side/profile/layer/band/present/meets_minimum).
UI Match muestra Todos (N), At least N−1 hasta At least 1, y explica la presencia obligatoria.
Si la selección reduce N por debajo del K guardado, vuelve a Todos; Todos siempre sigue N.
Para un único requisito el selector queda deshabilitado. No hay relajación automática por cero resultados.
Cards y Why muestran `3/4 at High+ · 4/4 contributions present` y qué requisitos quedan por debajo.

Contexto por role: `MechanicalRolePosition` ofrece rango/empates/denominador por emisor para métricas
escalares, dentro de la referencia MAX declarada. Se muestra Anti-Control cuando es comparable:
el valor del witness debe igualar el máximo del propio emisor en esa referencia y la etapa debe
ser su MAX. No se clasifica un witness conjunto menor con el rank de un máximo independiente.
No hay segunda banda por role ni rank escalar para todo el vector ATK/DEF.
Madara Self70 compatible muestra #1 / 38 Supports; su alternativa Self45 no hereda esa posición.
El role filter no cambia bandas, ranks o receptores posibles. Periodos cambian explícitamente
el denominador de la referencia, como en la entrega anterior.

## Resultados reales

MAX / All time / Full catalogue / Role All / General / Tanking + Anti-Control / ATK/DEF / Self + Allies:

| Minimum | Todos (4) | At least 3 | At least 2 | At least 1 |
|---|---:|---:|---:|---:|
| Moderate+ | 13 | 28 | 28 | 28 |
| High+ | 0 | 2 | 8 | 19 |
| Very High+ | 0 | 0 | 3 | 11 |

High+ / At least 3: Utakata y Madara Moon's Eye, ambos con cuatro funciones presentes.
Madara cumple Self Tanking High, Self CC70 High, Ally Tanking High; Ally CC25 Moderate queda visible.
No se eleva CC25 de banda. La búsqueda estricta mantiene los conteos anteriores.
Moderate+ / Todos empieza Awakened Kawaki, Hashirama-Madara, Kakashi Kamui, 7-tail Fuu:
los tres primeros tienen dos Very High; Fuu uno. Las bandas y el pool no se han ajustado para este orden.

Informe reproducible local: `cargo test -p application --test mechanical_discovery --offline`
genera `target/mechanical-flexible-validation.json` con las doce queries y sus cards/witnesses.
Las poblaciones estadísticas de v2 permanecen idénticas; los informes anteriores siguen siendo históricos.
Current Profiles, Equipment/Accessories, fórmulas, growth y Control ofensivo conservan su alcance anterior.

## Pruebas y entrega

Tests cubren K de 1 a N, defaults/serialization, positivos sin banda, ceros/matchup-only/HP excluidos,
coherencia de Nature y destinatario, capacidad de role, Any sin unión de lados, prioridad ordinal,
selección del witness, rangos empatados y omisión de rank para un witness menor.
Catálogo real: doce queries, cuatro aportaciones presentes, Madara 3/4, #1/38, role filter inmutable,
los once acceptance cases y regresiones de fecha, Current y gear.
Frontend: opciones dinámicas 1–6, reset de K imposible, Todos dinámico, Very High+, fulfillment y Why lazy.
El smoke DEBUG añade pruebas por IPC y UI de 0→2→8→19, rank Madara, nuevo orden y cambio de N.

Frontend completo: **576 tests / 35 archivos pasan**. TypeScript, Prettier, rustfmt y diff-check pasan.
Build Tauri DEBUG empaquetada completada; los tres smokes reales pasan (Guided Discovery, B1/B2,
Mechanical discovery incluyendo cumplimiento flexible). Los once acceptance cases se conservan.
Comparación exacta contra el informe previo: 22 poblaciones, parámetros y 24 conteos estrictos idénticos.
Rust workspace: **973 passed / 0 failed / 26 ignored**. Clippy workspace/all-targets con
`-D warnings` pasa. No checks pendientes antes de la revisión manual.

Mediciones locales DEBUG (`target/desktop-smoke-eDY6tt`): consultas de matching calientes
Todos 5.04ms, K3 3.77ms, K2 7.32ms, K1 16.05ms. No SLA.
Primera consulta IPC 4205ms, índice 4030ms; referencia del periodo 2025 se reconstruye en 1.64ms.
El matching reutiliza las proyecciones/contextos; no crea una búsqueda de formaciones.

Capturas de los perfiles de prueba:

- [Madara 3/4 con Why](../../target/desktop-smoke-eDY6tt/mechanical-match-three-madara.png).
- [Moderate+ y nuevo orden](../../target/desktop-smoke-eDY6tt/mechanical-match-moderate-order.png).

Logs locales: `target/mechanical-match-workspace.log`, `target/mechanical-match-clippy.log`,
`target/mechanical-match-frontend.log`, `target/mechanical-match-build.log`,
`target/mechanical-match-smokes.log`. Payloads/tiempos/orden se conservan en
`target/desktop-smoke-eDY6tt/mechanical-match-observations.json`.

Ejecutable actualizado:
`C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool\src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe`.
2026-10-08 02:00:29 Europe/Madrid; 49,527,296 bytes. Cerrar la instancia anterior antes de abrirlo.
Frontend empaquetado; no requiere servidor Vite. No se ha hecho commit final.

## Prueba manual

1. Mechanical Impact: Tanking + Anti-Control, ATK/DEF vector, Self + Allies, High+, Max, All time,
   Role All y Full catalogue. Todos (4) da cero.
2. Match At least 3: dos resultados. Abrir Why de Madara y comprobar 3/4 High+, cuatro presentes,
   Ally CC25 Moderate y Self CC70 con Nature Fire/Earth/Thunder. El rank Self70 es #1/38 Supports.
3. Match At least 2: ocho; At least 1: diecinueve. Todos los requisitos permanecen presentes.
4. Moderate+ y Todos: trece; comprobar el nuevo orden y paginación. Very High+ es más exigente,
   no una banda intermedia ni un cambio estadístico.
5. Añadir Damage: Match muestra seis requisitos. Reducir perfiles/Impact adapta las opciones.
   Visitar gear y volver conserva filtros; Current Profiles sigue disponible sin cambios de scoring.
