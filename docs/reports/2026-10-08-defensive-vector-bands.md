# ATK/DEF defensivo — equilibrio y combinación ordinal

Cierre 2026-10-08: prueba manual aceptada y commit autorizado. Ver
[cierre y backlog](2026-10-08-mechanical-discovery-closure.md); los estados de revisión pendiente
del texto original se conservan como historial de entrega.

Entrega de revisión autorizada por el usuario, 2026-10-08. Modelo
`ninja-mechanical-discovery-v4`; sin commit final. Sustituye únicamente la agregación de
bandas del vector ATK/DEF de Tanking. Los informes v1–v3 son históricos.

## Contrato

En un mismo witness se evalúan dos mecanismos: refuerzo DEF y supresión general de Enemy ATK.
DEF física y estratégica son canales del mismo mecanismo: se toma su mejor banda, nunca dos
promociones ni una suma. La política opera después de normalizar los componentes:

1. Partir de la banda mayor.
2. Bajar una banda si el otro mecanismo no tiene contribución general positiva, o si la
   distancia ordinal supera dos niveles (None=0, Minor=1, Moderate=2, High=3, Very High=4,
   Exceptional=5). Una contribución clasificada positiva no baja de Minor.
3. Ambos mecanismos Moderate+ garantizan al menos High.
4. Ambos mecanismos High+ garantizan al menos Very High.
5. Conservar la mejor banda obtenida por equilibrio o combinación. No hay promoción automática
   Minor+Minor ni Very High+Very High; Exceptional requiere que ya lo aporte un componente y
   que conserve apoyo suficiente.

No se mezclan magnitudes, destinatarios, Natures o rivales incompatibles. Supresión de matchup
no sustituye el general floor. Una contribución positiva baseline/unbanded conserva su estado,
no se trata como ausencia ni obtiene una promoción por combinación; ambos componentes None
siguen sin banda. No cambia la admisión de Conditional/Event.

La banda nueva participa en filtros, fulfillment K-of-N, elección del witness, capa primaria,
breadth y ordenación ordinal existentes. No hay nuevo escalar ni desempate por suma. La banda
superior expresa una clasificación del vector, no equivalencia de daño evitado.

Damage conserva su evaluación vectorial anterior; DR/AIR, Final Damage, Anti-Control, HP,
robustness, Current Profiles y Equipment/Accessories no se migran ni modifican aquí.
Poblaciones, percentiles, ratios, templates, metadata, stage y thresholds de componentes intactos.

## Catálogo real — MAX / Allies / General / Full catalogue

| Ninja | DEF | Supresión ATK general | Banda del vector |
|---|---:|---:|---|
| Pain Animal Path | 60 · Very High | 30 · Moderate | Very High |
| Orochimaru (Akatsuki) | 50 · High | 35 · High | Very High |
| Hades | 60 · Very High | 20 · Minor | High |
| Sakon Ukon | 60 · Very High | 0 | High |
| Hotaru | 50 · High | 30 · Moderate | High |
| Uchiha Hikari | 50 · High | 30 · Moderate | High |
| Uchiha Madara (Moon's Eye) | 20 · Minor | 35 · High | High |
| Utakata | 50 · High | 0 | Moderate |
| Xmas Temari | 40 · Moderate | 30 · Moderate | High |
| Hashirama-Madara | 35 · Minor | 30 · Moderate | Moderate |

Resultados de Tanking / Allies / ATK-DEF: Moderate+ **17**, High+ **12**, Very High+ **2**.
Very High incluye Animal Path y Orochimaru, sin excepciones por identidad. High excluye Utakata
e incluye Xmas Temari. Tests comprueban valores y bandas en el witness seleccionado, no máximos
independientes. Source atoms, débitos y provenance intactos.

Tanking + Anti-Control / Self + Allies / ATK-DEF, Max, General, Full catalogue, Role All:

| Minimum | All4 | K3 | K2 | K1 |
|---|---:|---:|---:|---:|
| Moderate | 5 | 11 | 21 | 28 |
| High | 0 | 2 | 10 | 20 |
| Very High | 0 | 0 | 4 | 11 |

Menos resultados Moderate+ es una consecuencia prevista de degradar mecanismos aislados;
no se han ajustado thresholds para conservar conteos. Todas las contribuciones seleccionadas
siguen siendo obligatorias en K-of-N.

## Verificación

- Pruebas sintéticas: ejemplos aprobados, simetría, monotonicidad/dominancia ordinal en todos
  los pares de bandas, ausencia frente a unbanded positivo, mínimo Minor, sin promoción de
  dos canales DEF, sin unión de contextos, sin uso de matchup-only y sin cambios a capas escalares
  o al vector Damage.
- Diez casos de catálogo y admisión real de queries Moderate/High/Very High pasan.
- Comparación exacta: las 22 poblaciones y NormalizationConfig coinciden con el JSON versionado
  previo; los 16 conteos de Damage/Anti-Control se conservan. Regresiones legacy, role, stage,
  fechas y gear incluidas en los tests existentes.
- Why muestra bandas individuales y la política ordinal; las cards conservan Self/Ally explícito.

Validación: 12 tests unitarios de Mechanical discovery y 6 tests de catálogo pasan;
frontend completo **576/576** pasa con dos workers. La primera ejecución paralela tuvo
cuatro fallos en suites ajenas al cambio (tres timeouts y una consulta posterior a timeout);
la repetición completa pasa sin cambios a esos tests. TypeScript, Prettier, rustfmt,
diff-check y Clippy workspace/all-targets `-D warnings` pasan. Build Tauri DEBUG empaquetada
completada y smoke real Mechanical discovery pasa (60.9s), incluyendo UI Orochimaru,
legacy intacto, gear navigation, scroll y K-of-N.

Rust workspace completo: **977 passed / 0 failed / 26 ignored**, incluidas las pruebas de Fase A.
Todos los checks requeridos completados antes de la nueva revisión manual; no hay commit final.

Ejecutable: `src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`,
2026-10-08 **04:21:21 Europe/Madrid**, 49,529,344 bytes. No necesita servidor Vite.
Captura: [Orochimaru Very High](../../target/desktop-smoke-I7u60D/mechanical-vector-orochimaru.png).
Logs locales: `target/mechanical-vector-unit.log`, `target/mechanical-vector-catalogue.log`,
`target/mechanical-vector-workspace.log`, `target/mechanical-vector-frontend-retry.log`,
`target/mechanical-vector-clippy.log`, `target/mechanical-vector-format.log`,
`target/mechanical-vector-build.log`, `target/mechanical-vector-smoke.log`.

Medición local DEBUG con workspace tests en ejecución: primera consulta IPC 5.22s,
índice 4.98s; queries calientes K-of-N All 3.97ms, K3 4.49ms, K2 10.62ms, K1 17.14ms.
No constituye un SLA ni una comparación controlada con builds anteriores.

## Prueba manual

Cerrar la instancia anterior y abrir
`src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`.
Elegir Ninjas / Mechanical Impact / Tanking solamente / Allies / MAX / ATK-DEF vector /
Role All / All time / Full catalogue / Match All.

1. Very High+: Animal Path y Orochimaru. Why de Orochimaru muestra DEF50 High y Enemy ATK35
   High, pero Ally Tanking Very High. Nunca una suma85.
2. High+: Sakon, Hades, Hotaru, Hikari, Madara y Xmas Temari pueden aparecer; Utakata no.
3. Moderate+: Utakata reaparece con Ally Tanking Moderate; Hashirama-Madara Allies conserva
   Moderate porque DEF35 es Minor en su población.
4. Cambiar a Self o Self+Allies: se evalúa cada contexto/pair con la misma política, conservando
   requirements, Nature y general opponent envelope. Comparar con Current Profiles, intacto.
