# Cierre de la entrega Ninja Mechanical Impact y próximos trabajos

2026-10-08. El usuario acepta la prueba manual y autoriza el commit de la entrega acumulada
posterior al checkpoint B1/B2 `8f611c9f7923f6659be0d882d091be8e106ff361`.
Commit de cierre: `feat(strategy): close Ninja mechanical impact discovery`.
Rama `feat/milestone-1-rust-core`. Este cierre sustituye los estados de revisión pendiente
de los informes anteriores; no declara terminada la migración estratégica de todos los kinds.

## Alcance aceptado

- Ninja discovery Mechanical Impact v4, coexistente con Current Profiles: Tanking, Damage y
  Anti-Control certificados; Self, Allies, Any y Self+Allies con witnesses coherentes.
- General opponent envelope: mínimos garantizados por cobertura exhaustiva de selectors y
  matchups separados, sin seleccionar automáticamente un rival favorable ni frecuencias de meta.
- Capas/poblaciones independientes por recipient; HP y robustness separados, sin eHP ni suma
  universal. ATK/DEF defensivo usa equilibrio y combinación ordinal: ausencia o distancia>2
  baja una banda; ambos Moderate+ garantizan High; ambos High+ garantizan Very High.
- Filtrado por role, rank escalar secundario cuando comparable, fecha de salida y benchmark
  Full catalogue/Selected period; no growth ni restricción silenciosa del pool de aliados.
- Match All o K-of-N: todas las funciones deben existir y al menos K alcanzar el mínimo en
  un contexto/pair coherente. Minimum Moderate/High/Very High, orden ordinal, sin pesos de stats.
- Cards y Why con Self/Ally explícito, requisitos, breakdown y provenance; disposición compacta,
  scroll independiente, paginación y leyenda de bandas con colores distintos.

Última validación funcional: Rust workspace **977 passed / 0 failed / 26 ignored**;
frontend **576 passed**; Clippy workspace/all-targets `-D warnings`, TypeScript, rustfmt,
Prettier y diff-check pasan. Build Tauri DEBUG empaquetada y smoke real Mechanical discovery
pasan; este último cubre los nuevos filtros ATK/DEF, Current Profiles intacto y navegación gear.
La primera ejecución frontend paralela tuvo timeouts ajenos al cambio; la suite completa
repetida con dos workers pasa, sin modificar esos tests.

Ejecutable aceptado: `src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`,
2026-10-08 04:21:21 Europe/Madrid. No se reconstruye por este cierre documental.
Los informes de poblaciones v1, cohortes v2, cumplimiento v3 y bandas v4 conservan su historial;
el informe v4 es la referencia de los últimos conteos y bandas defensivas.

## Han: decisión semántica de cierre

El usuario confirma que Han puede ser Tanking ATK/DEF High al aportar DEF40 Moderate y
supresión ATK30 Moderate al mismo receptor compatible. No se penaliza su banda por pertenencia
a un grupo especializado. La banda expresa intensidad compatible, no cobertura universal ni
calidad de una formación completa.

En Self, Han pertenece al grupo requerido y obtiene DEF40 sin necesitar otros compañeros.
En Allies, la DEF40 exige un destinatario del grupo certificado `jinchuriki_legacy`:
1-Tail Gaara, 4-Tail Roshi, Han, Utakata y Kyūbi Minato; el emisor se excluye como Ally.
No ampliar a Fuu, Naruto 6-tails o Baryon por lore: revisar evidencia/selectors si se cuestiona
esa metadata. El efecto particular de Jigen aporta AIR20 a Hashirama-Madara, no CC20;
el aura de CC25 por Nature es independiente.

## Backlog explícito — no iniciado en este cierre

### 1. Equipment/Accessories y navegación Kind/Evaluation

Actualmente ambos kinds siguen completamente en Current Profiles. Mechanical Impact está
implementado solo para Ninjas; no hay proyección mecánica gear. Cambiar Kind fuerza la vista
legacy, mantiene visible el botón Mechanical Impact deshabilitado y conserva el último modelo
y filtros Ninja. Solo al volver a Ninjas puede reactivarse/restaurarse Mechanical Impact.
La restauración está probada, pero el usuario vuelve a señalar que esta interacción es confusa;
queda **pendiente**, no resuelta ni aceptada como UX definitiva.

- Diseñar y revisar una navegación que haga explícita la disponibilidad por Kind, sin aparentar
  que gear admite Mechanical Impact. Decidir presentación del selector y transición antes de editar.
- Mantener la interfaz compacta legacy que el usuario prefiere, junto con sus búsquedas, counts,
  bandas, tiers y filtros. Preservar selección/filtros Ninja al visitar gear.
- Definir una proyección y contratos específicos para Equipment y Accessories; no generalizar
  silenciosamente NinjaImpactProjector. Acordar qué entidad se evalúa: pieza/set/loadout/pair,
  stage, stacking, bonuses, receptor y contexto, y poblaciones mecánicas comparables.
- Migrar por pasos verificables, con coexistencia explícita y smokes por Kind. No retirar legacy
  hasta validación manual de la nueva ruta.

### 2. Control ofensivo

Definir/certificar la combinación Control Rate con Enemy CC Resistance Down, límites, condiciones,
unidades, availability y general opponent envelope antes de ofrecer Control mecánico. No inferir
su fórmula a partir de la equivalencia defensiva Anti-Control. Hasta entonces Control sigue
en Current Profiles. Trabajo previsto para un chat/milestone posterior.

### 3. Revisión mecánica de Damage

El usuario considera mejor el motor, pero pide revisar Damage en el futuro. ATK/DEF **ofensivo**
conserva el criterio anterior; la regla aprobada de equilibrio/promoción solo afecta a Tanking.
Cualquier extensión ofensiva necesita contrato y casos propios, no una migración automática.
Conservar los diferenciales certificados DR/AIR y Final Damage, sin doble bonus por composición.

### 4. Flexibilidad/cobertura de Allies y presentación de requisitos

Separar en el análisis futuro intensidad y libertad de elegir receptor: Nature asignable frente
a metadata fija (grupo, identidad, role, gender, combat type). Mostrar nombres legibles y enlazar
el requisito con su componente. Posible filtro/contexto de cobertura explícito; sin pesos arbitrarios
por número de receptores, sin falsa probabilidad de matchup y sin afirmar sinergia de formación.
No degradar ahora Han ni otros especialistas ni convertir Allies en whole-team coverage.

### 5. Normalización y copy pendientes

- Revisar el nombre None/baseline/unbanded y su explicación: contribución positiva habitual no
  equivale a ausencia. No transformar baseline automáticamente en Moderate.
- Si se solicita, hacer un diagnóstico separado de incluir parte de los ceros en referencias,
  distinguiendo mediana y ECDF. No implementado: se conservan contribuyentes positivos para
  magnitud/percentil y universo completo para cobertura/templates. No tuning por Ninja.
- Renombrar Contribution solo al migrar su contrato: Guaranteed/Formation-aware/Potential siguen
  legacy; Conditional/Event permanecen evidencia excluida del total mecánico simultáneo.
- Un modo Opponent compatible/specific matchup necesita política y UI explícitas; General no
  escoge máximos enemigos. Ningún selector enorme se añade aquí.

### 6. Fuera del milestone cerrado

Library strategic badges, eHP, atributos/growth como score, simulación de formación completa,
Formation Builder/Generator, eliminación definitiva del scorer legacy y nuevas reglas de meta.
Requieren autorización y alcance propios. No abrir automáticamente otro chat ni comenzar código
de estos pendientes: el usuario definirá el siguiente trabajo.

## Referencias

- [Contrato de discovery](../46-mechanical-impact-discovery.md).
- [Bandas ATK/DEF v4](2026-10-08-defensive-vector-bands.md).
- [Match/orden v3](2026-10-08-mechanical-flexible-match.md).
- [UX/cohortes](2026-10-08-mechanical-impact-ux-cohorts.md).
- [Poblaciones iniciales](2026-10-07-mechanical-impact-populations.md).
