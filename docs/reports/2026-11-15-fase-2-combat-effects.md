# Fase 2 · Combat effects de equipos y accesorios

El comparador reúne las reglas y la documentación de cada bonificación activa. Summary anticipa dos entradas por lado y da acceso a la lista completa en Effects & Actions. En ambas vistas se puede abrir la fuente inglesa y consultar los parámetros. La probabilidad de activación, la intensidad de un estado y el coeficiente de daño o curación tienen etiquetas distintas.

## Resultado sobre el catálogo

Cada observación corresponde a un set completo en una etapa disponible. Un set presente en BASE y R1 cuenta una vez en cada etapa. Una regla con dos modificaciones de defensa ocupa una fila con ambos resultados.

| Selección | Combinaciones | Filas anteriores | Mecánicas visibles | Con regla | Solo documentadas | Duplicaciones eliminadas |
|---|---:|---:|---:|---:|---:|---:|
| Accesorios | 61 | 26 | 121 | 26 | 95 | 0 |
| Equipos | 68 | 151 | 106 | 59 | 47 | 42 |
| **Total** | **129** | **177** | **227** | **85** | **142** | **42** |

En accesorios se recuperaron 95 entradas. De ellas, 91 pertenecen a 28 sets que aparecían vacíos en 32 combinaciones de set y etapa. Las otras cuatro completan Amegakure. En equipos se vinculó la fuente a su regla en 42 casos. Las tres filas restantes que salieron de Combat effects describen resistencias permanentes de Guren, Mekansm y Reanimated.

El inventario enumera las 142 entradas exclusivamente documentadas, con su set, etapa, umbral, acción, parámetros, fuente y campos pendientes. Los cuatro casos parciales figuran aparte de los totales con `config` igual a `pair` o `single`. [Inventario por set y etapa](2026-11-15-fase-2-combat-effects.json)

## Casos de revisión

| Selección | Resultado verificado |
|---|---|
| Iron Will R1 | Cuatro entradas documentadas. Las parejas de Force y Chakra aplican Bond y Strong al 10% de intensidad. La pareja de Agility da 20% de Final Damage Reduction. Las tres afectan a dos aliados aleatorios durante dos rondas. Las ocho piezas limpian los debuffs del portador tras usar la habilidad. |
| Izanami R1 | Cuatro reglas. Strong tiene 40% de probabilidad por aliado, 20% de intensidad y dos rondas de duración. |
| Tarrasque BASE | Dos piezas reducen Avoid Injury Rate en 30% a todos los enemigos. Cuatro aplican Upwind a un enemigo aleatorio. Cada regla enlaza su fuente. La aceleración de seis piezas figura como documentada, con 60% por destinatario, intensidad del 15% y dos rondas. |
| Arcane BASE | Charm de seis piezas figura como documentado y sin evaluar, con 50% de probabilidad, un enemigo aleatorio y dos rondas. |
| Accesorios Amegakure, Sand Burial y Sarutobi | Amegakure muestra cinco activaciones, incluida la curación que ya tenía regla. Sand Burial muestra los efectos al recibir ataques. Las dos variantes de Sarutobi muestran cuatro parejas cada una, con un umbral del 15% de HP perdido. |
| Accesorios Guren y Legendary | La modificación de defensa incluye Physical Defense y Strategy Defense en la misma entrada. Guren muestra +40% en ambas. Legendary BASE y R1 muestran −30% en ambas. |
| Defiance y Susanoo | Defiance conserva Position Interchange para el portador y la activación del 35% para un aliado aleatorio. En el equipo Susanoo se conservan Shatter Storm y la curación de los Supporters. En el accesorio Susanoo se muestran Strong para el aliado con mayor Damage Rate y el daño perforante con coeficiente del 55% de Strategy Attack. |

## Alcance de la verificación

Las capturas se obtienen mediante las funciones de biblioteca y comparación de la aplicación. El verificador comprueba ambos lados, las piezas equipadas y la trazabilidad de todas las entradas. La referencia anterior se contrastó por set y etapa con las 129 salidas conservadas en la auditoría. Las cuatro pruebas parciales usan una o dos piezas de Iron Will R1 y Tarrasque BASE. En ambos sets aparece una mecánica al alcanzar dos piezas y ninguna con una sola pieza.

En la aplicación de escritorio se recorrieron Summary y Effects & Actions para Iron Will frente a Izanami y Arcane frente a Tarrasque. Para las 129 selecciones se compararon las vistas numéricas de jugador, diferencias numéricas, perfiles, componentes y filas originales de reglas y bonificaciones entre la compilación de fase 1 y la de fase 2.

Pasaron 750 pruebas de interfaz en 55 archivos y 98 pruebas de Rust de comparación, presentación, equipos, accesorios y cláusulas estáticas. TypeScript y la compilación de producción finalizaron correctamente. Una prueba de Menma todavía sumaba los 60 puntos porcentuales iniciales de Power al HP. Se corrigió la expectativa de la prueba de acuerdo con el talento aprobado en la fase 1.

Desde la raíz del repositorio se puede reproducir el inventario en un directorio de salida existente.

```powershell
cargo run --offline -p application --example combat_effects_capture -- data/intake/2026-11-13-update/package tmp/combat-effects.jsonl
node tools/verify-set-combat-effects.mjs tmp/combat-effects.jsonl
```

## Archivos de implementación y pruebas

- Lectura de reglas, documentación y cláusulas originales, identificación de resultados y conciliación por bonificación activa. [combatEvidence.ts](../../frontend/src/combatEvidence.ts) · [setCombatEffects.ts](../../frontend/src/setCombatEffects.ts)
- Presentación en Summary y Effects & Actions y etiquetas en inglés y español. [ComparisonOverview.tsx](../../frontend/src/ComparisonOverview.tsx) · [comparison.ts](../../frontend/src/i18n/comparison.ts)
- Pruebas de equivalencia, acciones compuestas, trazabilidad y navegación entre ambas vistas. [setCombatEffects.test.tsx](../../frontend/src/setCombatEffects.test.tsx)
- Captura de las combinaciones y verificación del inventario en ambos lados del comparador. [combat_effects_capture.rs](../../crates/application/examples/combat_effects_capture.rs) · [verify-set-combat-effects.mjs](../../tools/verify-set-combat-effects.mjs)
- Expectativa de Power y HP de Menma en la prueba estática. [catalogue_static_clauses.rs](../../crates/engine/tests/catalogue_static_clauses.rs)

## Datos abiertos para una fase posterior

- **Sunfire.** La documentación conserva incertidumbre sobre la selección de enemigos y el reparto de la tirada. El comparador muestra las afinidades, los coeficientes y las probabilidades que sí constan.
- **Vylon.** La fuente permite mostrar Superarmor, su grupo y su probabilidad. La duración sigue sin determinar.
- **Accesorio Susanoo.** El ataque usa el HP absoluto actual para ordenar enemigos. El desempate y la conducta cuando no hay objetivo elegible siguen abiertos.
- **Uchiha y Reanimated.** En varias parejas se desconoce el número o la selección de destinatarios. El 50% de los efectos periódicos de Uchiha es un coeficiente de daño.
- **Uzumaki.** Las parejas de Agility y Power documentan un 110% de probabilidad para Silence y Chaos. Se conserva ese valor literal. Una interpretación del exceso sobre 100% requeriría confirmación.
- **Sarutobi DEF.** Las reducciones y su incremento por umbral están documentados. Queda identificar las estadísticas canónicas de los componentes defensivos que todavía se describen en prosa.
- **Bonificaciones de ocho piezas.** Bloodfang, Devout, Heroism, Otsutsuki y Saint carecen de ficha de ocho piezas en el archivo de accesorios. La cobertura se limita a las bonificaciones disponibles. [Auditoría de origen](2026-11-15-auditoria-power-y-efectos-de-sets.md)
