# Fase A — Proyección estratégica por receptor/contexto

2026-10-07. Implementación sobre `087135d04df4f88c4847a0525dfd3695603e3852`, **aceptada por el
usuario, cerrada y committed**. Commit: `feat(strategy): add strategic impact projection`
(resolver el hash con Git). Especificación técnica: [docs/44](../44-strategic-impact-projection.md)
y [ADR-046](../adr/ADR-046-strategic-impact-projection.md).

## Resultado y arquitectura

La nueva capa `engine::strategic::impact` reutiliza SignalAtoms y expone resultados sin bandas.
Se prepara una vez por Ninja/stage; cada consulta evalúa un receptor Self o un Ally concreto y
un rival fijado/opcional. BestCompatible prueba seis Natures independientes del receptor.
Conserva provenance, selectors, restricciones de operación/floors/caps y exclusiones tipadas.

DR/AIR y Final Damage son composites nominales Direct; Anti-Control usa la equivalencia
defensiva ya certificada. HP se separa en Survivability. ATK/DEF permanece vector, robustness
permanece evidencia independiente. Self AND Allies devuelve parejas de resultados compatibles,
sin sumar señales ni generar una banda. No hay búsqueda de formaciones.

La API de aplicación comparte un `Arc<StrategicIndex>`, limita fuentes al catálogo activo,
filtra role conservando el scorer global y calcula posiciones secundarias crudas por role,
incluyendo ceros y empates. Guided Discovery no está conectado a esta API todavía.

## API pública

- `NinjaImpactProjector::new`, `project`, `project_with_coverage`, `entity`, `source_role`.
- `ImpactRequest`: `ImpactRecipient::SelfOnly` o `Ally { actor }`,
  `ImpactNaturePolicy::Fixed { nature }` o `BestCompatible`, rival opcional y tier.
- `StrategicImpactProjection`: contexts coherentes; `best_for(ImpactMetric)` entrega valor,
  Natures empatadas y witnesses; `self_and_allies` evalúa dos predicados sobre contexts completos.
- `ContextImpact`: mitigation, amplification, anti_control, survivability, attack_defense,
  robustness y excluded. Cada parte mantiene el SignalAtom original.
- `ImpactDiscoveryIndex::build`, `from_scorer`, `project`, `discover`, `legacy_ninja_query`.
  `NinjaRoleFilter`: All/Vanguard/Assaulter/Supporter. `RoleImpactPosition` entrega valor,
  rank_first/rank_last/total_candidates/raw_midrank_percentile, nunca otra banda.
- `StrategicIndex::counter_coverage`: aritmética preexistente expuesta sin cambiarla; la cobertura
  sigue siendo referencia de inventario del catálogo, no cobertura de una batalla concreta.

## Casos reales fijados en tests

Max, BASE; los valores son puntos nominales del kit en un contexto compatible, no porcentaje
de daño final evitado. El receptor aliado y el rival indicados en cada test son concretos.

| Ninja | Evidencia fijada |
|---|---|
| Shodai Hokage | DR/AIR Self **140 = 70 propio +40 aura +30 Enemy DR**; Allies **70 =40+30**; FDR30. |
| Uchiha Madara (Moon's Eye) | CC Self **70 =45+25**, Fire/Earth/Thunder; DR/AIR115, FDR40, HP100 separado; RID30 robustness, Enemy ATK35 en vector. |
| Orochimaru (Akatsuki) | DEF física50 y Enemy ATK -35 separados, nunca85; FDR40, DR/AIR82=75+7; RID20 separado. |
| Jugo Sage | HP Self140, DR/AIR90, FDR Self0; FDR30 a Support aliado, HP aliado40. El bonus por role no se atribuye a Jugo. |
| Otsutsuki Jigen | HP Self105, CC80 con Earth, DR/AIR60, FDR0; RID30 independiente. Warrior Sakura también fija CC80 compatible. |
| Utakata | CC Self Fire0 / Water30; CC Ally Water30; BestCompatible declara Water. La aura exige Water, no una bonificación incondicional. |
| Hyūga Neji | Enemy Control Rate -30 se proyecta como CC defensiva30 a Self/Allies; su banda antigua None/población3 no lo oculta en esta API. |
| Sakon & Ukon | Con receptor Earth, rival Fire permite Enemy ATK -50 y CC0; rival Wind permite CC30 y no ese ATK. Rival no fijado: CC0 y restricción visible. |
| Kakashi (Kamui) | Self Fire CC80; Ally Support Fire35=25+10; Ally Assaulter Fire25; Ally Support Water10. No bonus externo añadido. |
| Karin Guyver | HP neto **85=60+50-25**; AIR **100=75+40-15**; FDR0 y FD ofensivo30. Los débitos conservan provenance. |
| Cyber Naruto | FD ofensivo40=20 propio+20 Enemy FDR contra Fire; rival desconocido deja20. No se inventa Enemy FD defensivo ausente en el catálogo. |

También se fijan 81 Ninjas ×6 Natures: las partes recibidas directamente de CC/HP/AIR coinciden
con los Carrier totals existentes; ejecutar la nueva proyección no cambia ningún EntityProfile viejo.
El test de la query histórica sigue devolviendo Jugo/Utakata. El filtro role conserva bandas y orden.
Además, la comparación de los **81 EntityProfile completos** exportados contra `current` en el JSON
reproducible original (`raw.json` de la segunda simulación) da **81 idénticos /0 diferentes**:
Carrier, perfiles, secundarios, utilities, exclusiones y request, no solo sus bandas finales.
Madara CC70 queda **#1 /38 Supports**; role filtering no cambia ese denominador/rank.
Un Ally fijado a Neji excluye a Neji como fuente: 80 comparables, 37 Supports.

## Tests y controles

Tests nuevos: **31 activos +1 medición opt-in**: 14 sintéticos de engine, 12 de catálogo real y
5 de aplicación. Invariantes: coexistencia y Natures excluyentes, selectors del receptor/rival,
role/gender/group/identidad/main/combat, Static/Formation, Conditional/Event fuera del total,
real/best compatible, composites con breakdown, CC certificada, HP, counters sin lift,
debitos/operaciones, deduplicación, incompatibilidad de rivales y conjunción Self/Allies.

Validación final:

- `cargo test --workspace --offline`: **947 passed /0 failed /25 ignored**, 89 suites incluidas
  doc-tests; los 31 tests nuevos activos pasan. La medición opt-in se ejecutó aparte en debug/release.
- `cargo clippy --workspace --all-targets --offline -- -D warnings`: limpio, exit0.
- `cargo fmt --all -- --check`: limpio; `git diff --check`: limpio. Revisión adicional de whitespace
  y conflict markers de los diez archivos nuevos de código/tests/documentación: limpia.
- 81 perfiles completos antiguos idénticos al JSON histórico; Carrier directo coincide en 486 contexts.
- De 1473 hashes de fuentes registrados en la simulación, 1469 siguen idénticos y solo cambian
  los cuatro archivos previstos: strategic/mod.rs, strategic/profile.rs, docs/42 y docs/43.
  Catálogo, assets, lockfile, defensive, normalización/query y ADR-044/045 siguen idénticos.
  Los cuatro informes diagnósticos MD/JSON conservan sus hashes; no se reescribieron.
- La validación anterior se obtuvo sobre la base indicada antes del commit. Frontend/IPC smokes no se
  reejecutan porque no hay cambios de UI/Tauri; los tests del crate desktop sí entran en el workspace.

Reproducción (desde raíz; sin alterar datos del catálogo):

```powershell
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo fmt --all -- --check
git diff --check
cargo test -p engine --test strategic_impact_catalogue measure_projection_cost --offline -- --ignored --nocapture
cargo test -p engine --test strategic_impact_catalogue measure_projection_cost --release --offline -- --ignored --nocapture
```

`IMPACT_EVIDENCE_OUTPUT` permite que el test opt-in escriba evidencia JSON (81 perfiles antiguos y
81 proyecciones Self ×6 Natures). Los logs/evidencia de esta ejecución quedan en el directorio
ignorado `target/impact-phase-a-20261007/`. Ningún dato de perfil instalado se escribe.

## Rendimiento

Debug: índice anterior **64,32 ms**; preparar 81 projectors **5,51 ms**; resolver 81 Self con seis
Natures y coverage **25,65 ms** por pasada (**0,317 ms/Ninja**); resolver 80 fuentes contra un
Ally Neji con seis Natures **18,43 ms** por pasada.

Release: índice anterior **14,61 ms**; preparar 81 projectors **3,48 ms**; 81 Self ×6 Natures
**8,30 ms** por pasada (**0,102 ms/Ninja**); 80 fuentes Allies ×6 Natures **6,92 ms** por pasada.
No se observa un problema de coste para el catálogo actual. No hay búsqueda combinatoria.
El benchmark separa creación del scorer anterior,
preparación de los 81 projectors y promedio de 20 pasadas Self y Allies con seis Natures,
provenance/exclusiones completas y coverage. Excluye carga/parseo/validación del paquete y
serialización del JSON opcional. El cálculo de rank secundario de aplicación es una pasada
adicional cuadrática pequeña; no se presenta como parte de este microbenchmark de engine.

## Archivos modificados/añadidos

- Engine: `crates/engine/src/strategic/mod.rs`, `profile.rs` (solo extrae la API pública de coverage,
  misma aritmética), nuevos `impact/mod.rs`, `impact/model.rs`, `impact/project.rs`.
- Aplicación: `crates/application/src/lib.rs`, nuevo `strategic_impact.rs`.
- Tests: `crates/engine/tests/strategic_impact.rs`, `strategic_impact_catalogue.rs`,
  `crates/application/tests/strategic_impact.rs`.
- Documentación: docs/44, ADR-046, este informe, referencias en docs/42 y docs/43, CURRENT-STATE
  y START-HERE-NEXT-SESSION.
- `.gitattributes`: reglas limitadas a los cuatro informes históricos para conservar bytes/hashes
  y permitir la línea vacía final preexistente de la primera auditoría, sin editar su contenido.
- Los cuatro informes MD/JSON de auditoría/simulación ya estaban sin seguimiento al inicio;
  se incluyen intactos como evidencia reproducible. No frontend, Tauri commands, Cargo
  dependencies/lockfile, catálogo ni storage.

## Cierre aceptado y evidencia versionada

El usuario acepta Fase A y autoriza únicamente su cierre/commit. La revisión de staged,
unstaged, untracked y del diff no encuentra cambios ajenos al milestone. Durante el cierre
solo se actualizan estados documentales, enlaces y atributos de la evidencia; no hay cambios funcionales ni se repiten
suites largas. Se conserva el estado validado anterior. Fase B no se inicia en este chat.

Se versionan estos cuatro archivos históricos, sin reescribirlos:

| Archivo en `docs/reports/` | Bytes |
|---|---:|
| [2026-10-06-auditoria-discovery-adicional.md](2026-10-06-auditoria-discovery-adicional.md) | 63 896 |
| [2026-10-06-auditoria-discovery-adicional.json](2026-10-06-auditoria-discovery-adicional.json) | 4 791 666 |
| [2026-10-07-simulacion-capas-mecanicas.md](2026-10-07-simulacion-capas-mecanicas.md) | 95 035 |
| [2026-10-07-simulacion-capas-mecanicas.json](2026-10-07-simulacion-capas-mecanicas.json) | 22 156 439 |

Ambos JSON son snapshots diagnósticos referenciados por docs/44, con datos/registries para
los 81 Ninjas; el segundo incorpora scripts/comandos de reproducción. Aunque el segundo
ocupa 22,16 MB en texto, comprime a aproximadamente 1,36 MB con zlib (el primero a 0,28 MB).
Su inclusión puntual es razonable para este repositorio y evita evidencia local implícita o
referencias sin versionar. `.gitattributes` evita la conversión CRLF/LF de estos snapshots;
la excepción de whitespace del primer MD conserva su línea vacía final histórica.
Los hashes históricos permanecen idénticos tanto en disco como en los blobs staged. Los logs y outputs
temporales de ejecución bajo `target/` siguen ignorados y no son dependencias de los tests.

## Desviaciones deliberadas respecto a la simulación

1. No se adopta ninguna banda/proxy/normalización diagnóstica: toda la capa es unbanded, y
   ATK/DEF tiene componentes sin magnitud escalar.
2. No hay TEAM_FORMATION_4 ni enumeración de formaciones/receptores/rivales. Allies es un receptor
   concreto; la mejor Nature solo varía ese receptor. Rival no especificado admite supresión universal.
3. Utakata no recibe una diferencia numérica artificial entre Self y Allies: su kit da30 a ambos
   si son Water. La mayor fortaleza relativa en Allies de la auditoría era una comparación con
   poblaciones distintas, no un mayor aporte bruto. Esta API expone ese contexto fielmente.
4. Floors/caps se conservan como restricciones de tramo nominal, sin inventar stats iniciales
   para ejecutar clipping. No se convierten puntos de kit en daño final evitado.
5. No se crea segunda banda dentro del role. Rank bruto incluye ceros y explicita comparables;
   no comparte el normalizador/template del scorer global.

## Limitaciones abiertas y recomendación de Fase B

Quedan abiertos fórmula/cap general de CC y Control ofensivo, valores absolutos para ATK/DEF y
Ignore/Resist completo, eHP/supervivencia, otras channels y timelines Conditional/Event. Selectors
no deterministas, metadata/stacking desconocidos y multiplicadores no certificados se excluyen.
La API acepta Actor contextual: el caller es responsable de datos reales y snapshot/stage coherentes;
`from_scorer` requiere el mismo snapshot, no es un protocolo de actualización incremental.

Para Fase B: acordar primero qué receptor aliado representará una query de discovery y cómo mostrar
una hipótesis de Nature/rival; después validar poblaciones mecánicas/bandas con esta evidencia,
separando Mitigation y Survivability. Self AND Allies debe aplicar dos umbrales a resultados
independientes con witnesses compatibles, sin producir una banda conjunta. Mantener un modo
comparativo con el scorer actual y sus regresiones antes de migrar Guided Discovery. Mostrar
rank/denominador por role y breakdown nominal; no renombrar puntos como daño evitado ni atribuir
coverage de inventario a una batalla. Phase B, badges y Team quedan fuera de este milestone.
