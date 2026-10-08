# Hito A: capacidades declarativas de Control

Estado: **implementado, integrado, validado y aprobado manualmente por el usuario; cierre definitivo autorizado**. El Hito B sigue pendiente de autorización. Véase [cierre y comprobaciones finales](2026-10-09-cc-hito-a-cierre.md).

Revisión manual preparada el 9 de octubre: [procedimiento seguro con perfil aislado y diagnóstico real de Rust](2026-10-09-cc-hito-a-revision-manual.md). El ejecutable de revisión se ha contrastado por IPC para los siete ninjas solicitados, BASE y MAX; no se actualiza el perfil personal.

## Cobertura

El paquete `data/intake/package`, versión `2026.10.08-cc-declarative`, incorpora la estructuración completa al flujo de Intake. El inventario generado y verificable es [cc-inventory.json](../../data/intake/package/cc-inventory.json).

| Comprobación | Resultado |
|---|---:|
| Ninjas | 81 |
| Entradas fuente de habilidades | 89 |
| Entradas con CC | 51 |
| Aplicaciones nominales | 93 |
| RATE_BASED / DIRECT / UNKNOWN auditadas | 72 / 21 / 0 |
| Grupos OR / alternativas | 9 / 18 |
| Identidades CC canónicas | 18 |
| Aplicaciones no limpiables / limpiables | 69 / 24 |
| Selectores por HP con desempate UNKNOWN | 6 |
| Proc independiente de la tasa de CC | 1: segundo Charm de Hotaru, 35% |

Las alternativas OR son aplicaciones nominales, no estados asegurados simultáneamente. Las 89 entradas corresponden a `skills`; el paquete también conserva un `normal_attack` legacy independiente, que no añade CC ni cambia este recuento.

## Contrato implementado

Se reutilizan `Effect` y `StatusApplication`. No hay una segunda lista operativa de aplicaciones en las habilidades. El inventario es un informe derivado, no una entrada del importador.

- `Effect.cc_attempt` identifica mecanismo, variante, etapa de origen, independencia de intentos, contexto de selección, pertenencia a una alternativa, propiedades dependientes de la fuente y evidencia.
- `Skill.cc_choice_groups` declara elecciones 50/50 por activación e independencia entre grupos. Cada alternativa referencia exactamente un efecto CC.
- `StatusDefinition.control_function` declara `TURN_LOSS`, `FORCE_NORMAL` o `SELF_ATTACK`. La limpieza se resuelve con el override de la aplicación antes de la definición del estado.
- `StatusApplication` sigue siendo la autoridad para identidad y duración. La duración del efecto debe coincidir. Un efecto con descriptor CC contiene exactamente una acción `APPLY_STATUS` de un estado CC registrado.
- `RATE_BASED.base_points` conserva valores superiores a 100. `DIRECT` no admite base numérica. `UNKNOWN` requiere una razón. `Effect.chance` sigue siendo el proc de activación, limitado a 0–100; no es la tasa base CC.
- `NORMAL` y `SPECIAL` requieren evidencia. Se utiliza `PUBLISHED_UNSPECIFIED` cuando la publicación no confirma la variante.
- Los selectores reutilizan el dominio existente: alcance, cantidad, rol, género, naturaleza y ranking por HP actual absoluto. El contexto de HP declara `AFTER_SKILL_DAMAGE` y desempate `UNKNOWN`.
- La exclusión de Hotaru referencia el **objetivo seleccionado** por el primer efecto, sin depender del éxito del primer intento.

Los campos nuevos son opcionales para paquetes anteriores. Una aplicación CC legacy sin descriptor se consulta como mecanismo `UNKNOWN`; no se convierte automáticamente en base 100 ni DIRECT. Se conservan sus campos originales. Si tenía `chance`, el DTO CC lo expone como `legacy_chance`, sin afirmar que sea un proc confirmado; el detalle anterior conserva su valor de presentación. Estos contratos son declarativos: ninguna tirada, turno, selección real de combatientes ni cálculo de probabilidad final se ejecuta.

Implementación: [dominio CC](../../crates/domain/src/cc.rs), [esquema](../../schemas/content.schema.json), [validación mecánica](../../crates/application/src/mechanics.rs).

## Casos representativos y correcciones aceptadas

| Caso | Resultado registrado |
|---|---|
| Shikamaru | Wind Bound y Curse Fixation globales, base 90, dos intentos AND independientes; variante Special confirmada. |
| Baryon | Tres aplicaciones; un grupo OR 50/50 entre dos alternativas y la tercera aplicación independiente. |
| Hotaru | Dos Charm DIRECT a random 1 de toda la formación. Segundo intento condicionado por un solo proc 35%, excluye el primer seleccionado y puede ocurrir aunque el primero no entre. |
| Nezuko | Tres aplicaciones migradas desde las acciones previas, sin sumar copias. Buffs, datos de la habilidad y originales conservados. |
| Terumi Mei | Charm DIRECT random 1; Freeze OR Imprison globales, base 90 y dos rondas. El alcance del ataque principal no limita el CC. |
| Kurotsuchi | Dos grupos OR independientes: Imprison/Freeze y Petrification/Collapse. No se registra 25% como tasa final de aplicación. |
| Orochimaru from Boruto | Tres aplicaciones independientes según la corrección histórica documentada; el «or» original permanece intacto como evidencia. |
| Roshi, Hades y Kushina | Variantes confirmadas por documentación/estructura de Intake, sin deducir Normal/Special a partir de la potencia de una habilidad. |

Las habilidades se resuelven con el mecanismo existente de despertares. Los tres patches actuales de skill (Natsu, Jugo y Sakon) alteran mecánicas no CC; sus capacidades CC permanecen disponibles en las etapas correspondientes. El contrato conserva etapa de origen y la consulta conserva etapa evaluada. No se inventan nuevas variantes de despertar.

## Pipeline y trazabilidad

1. Intake conserva índices, manifiestos, medios, textos originales y `documented_mechanics_json`.
2. El adaptador [cc_semantics.py](../../tools/cc_semantics.py) reconcilia las cláusulas originales con `structured_extraction`, `normalized_notes` y mecánicas documentadas. Las representaciones repetidas proporcionan evidencia para una ocurrencia; no generan copias de esa aplicación.
3. Las respuestas del usuario se versionan en [cc-semantic-decisions.json](../../data/intake/cc-semantic-decisions.json). Contiene reglas generales y las dos excepciones por cláusula confirmadas (Hotaru y Terumi), no una tabla manual de las 93 aplicaciones ni excepciones de ranking por nombre.
4. Cada efecto conserva la cláusula en `source_text` y referencias a contenido, posiciones del texto, punteros de documentación y reglas confirmadas. Los IDs se derivan de identidad de ninja/skill, cláusula, variante y ocurrencia; no dependen de la ruta absoluta de la máquina.
5. Solo se sustituyen las acciones CC reconciliadas. Un efecto mixto mantiene sus acciones no CC. Si una identidad CC previa no tiene cláusula reconciliada, la generación falla en vez de borrarla. Documentación contradictoria en tasa/duración y OR solapados también fallan explícitamente.
6. Se generan inventario, copia de decisiones e integridad del paquete. La regeneración evita reescrituras de archivos idénticos. No hay edición semántica manual del JSON generado.

El adaptador cubre el lenguaje documentado de este catálogo. No es un parser universal de nuevas habilidades: una publicación nueva debe incorporarse y validarse con su evidencia. Una frase realmente ambigua mantiene `UNKNOWN`; no se transforma en DIRECT por defecto.

### Catálogo inicial y actualización

El catálogo inicial embebido y `data/catalogue.json` reutilizan la definición generada de Nezuko del paquete. Mantener una copia legacy diferente provocaba un conflicto conservador en su primera importación. No se ha relajado la política de protección de ediciones locales.

[cc-curated-seed-sources.json](../../data/intake/cc-curated-seed-sources.json) declara qué archivo original se usa para generar esa referencia. Intake y la sincronización de metadatos leen el original de `data/examples`; no leen su propio resultado. Se preservan los fixtures legacy y se evita un ciclo entre entrada y salida. Las pruebas verifican igualdad entre catálogo embebido y de disco, seis lotes sin conflictos, 93 aplicaciones después de importar y actualización idempotente desde una versión legacy registrada.

### Reproducir la generación

Desde la raíz del repositorio, con Python 3.11:

```powershell
C:\Python311\python.exe -B tools/cc_catalogue.py --check
C:\Python311\python.exe -B tools/intake_pipeline.py --intake C:\Users\Alex\Documents\UnlimitedNinjaIntake --output data/intake/package --version 2026.10.08-cc-declarative
C:\Python311\python.exe -B -m unittest discover -s tools -p test_*.py -v
```

El Intake externo es necesario para regenerar el paquete completo; el paquete ya generado y su evidencia bastan para cargarlo y ejecutar las pruebas de catálogo. `tools/fixtures/cc-audited-applications.json` es un oráculo de pruebas con las 93 expectativas auditadas: el importador no lo consume.

## Coherencia con la ayuda

Se incorporan Chaos, Silence, Petrochemical, Collapse, Expel, Paralysis, Stun, Petrification, Curse y Acupoint al catálogo mecánico. Se reutiliza la clasificación, limpieza y función documentadas en la ayuda existente; Charm/Chaos y Petrochemical/Petrification conservan identidades diferentes.

[cc-help-bindings.json](../../data/reference/cc-help-bindings.json) vincula las 18 identidades a sus entradas de ayuda. [cc_catalogue.py](../../tools/cc_catalogue.py) verifica coherencia y genera [cc-mechanics.json](../../frontend/src/status-help/cc-mechanics.json), que el frontend utiliza para las referencias tipadas. El catálogo mecánico es la autoridad para los campos de esta proyección; las descripciones originales de ayuda permanecen intactas. Un desacuerdo en clasificación, función o limpieza produce un error verificable.

Los tooltips de texto siguen reconociendo aliases en la prosa, sin requerir `effects`. Las referencias mecánicas utilizan ahora los IDs canónicos. El inventario de ayuda conserva sus 813 menciones aceptadas y actualiza únicamente las huellas de los archivos regenerados, verificando que las ubicaciones siguen resolviendo.

## Extracción y consultas

La señal `Status` del extractor expone función, limpieza resuelta, descriptor y grupo de elección. El DTO de consulta `AtomView.cc` incluye ID de entidad, unidad/habilidad estructurada, trigger, condiciones tipadas, identidad del estado, selector, duración, proc y scope, variante/etapa/procedencia, grupo y propiedades de fuente. El DTO de detalle de efectos expone `cc_attempt` y distingue base CC, aplicación directa y proc.

Se incorporan tipos TypeScript para esos contratos y la ayuda canónica. No se añade clasificación de CC Dealer, puntuación táctica, evaluación de velocidad ni nuevo ranking de Control. Las señales de aplicación siguen siendo capacidades de evento sin valor numérico puntuable; los talentos existentes conservan su extracción independiente. Se excluye `CcApplication` del recuento de presencia de unidades que alimenta las poblaciones numéricas: documentar una nueva habilidad CC no debe ampliar la referencia de otras métricas. La prueba de regresión compara puntuaciones, ejes, normalización y Carrier de las 185 entidades en Base/Max y Guaranteed/Potential con y sin esas capacidades.

Para revisar los datos en una instalación que conserva un catálogo anterior, incorporar el paquete completo mediante la entrada de mantenimiento existente: `--catalogue-package ABSOLUTE_DIRECTORY --catalogue-report ABSOLUTE_FILE`, usando `data/intake/package` como directorio y un informe fuera del paquete y del directorio de datos personales. Game Data conserva su flujo de revisión de definiciones y conflictos. Un arranque normal no instala el paquete automáticamente. No se ha modificado la base de datos personal ni se realiza una migración automática de perfiles de usuario.

## Validación

| Validación | Resultado final |
|---|---|
| Rust | **996 casos cubiertos y resueltos**, 28 ignorados existentes: batería de workspace y repeticiones de los módulos afectados por las correcciones. |
| CC, fixtures y consultas | 29 aprobadas; un benchmark existente ignorado. Incluye mecanismo legacy desconocido y conservación de `legacy_chance`. |
| Importación / actualización / SQLite | 16 aprobadas en la comprobación final de catálogo y paquetes. Los seis lotes dejan 93 aplicaciones; actualización legacy registrada y repetición sin cambios. |
| Comandos, arranque y reparación Tauri | 58 aprobadas tras integrar el seed generado. |
| Python | **97 aprobadas**, incluidas las 93 expectativas nominales y ausencia de ciclo de generación. |
| Frontend | **599 casos cubiertos**: 598 en la suite y el único timeout aprobado en repetición aislada, sin ampliar su límite. |
| Escritorio real | **4 aprobadas**: ayuda, Guided Discovery, B1/B2 y Mechanical Discovery; WebView2/Tauri/SQLite, paquete completo y perfiles temporales. |
| Compilación / calidad | TypeScript/Vite, DEBUG Tauri, Prettier, Rustfmt, Clippy de todos los targets con `-D warnings` y `git diff --check` aprobados. |

La primera batería de workspace terminó con 994 aprobadas y un conflicto de Nezuko en la prueba de lotes. Se corrigió la integración del seed y se añadió una prueba de actualización legacy. Se reejecutaron aplicación y persistencia; la comparación de almacenamiento que usaba el fixture antiguo como si fuera el seed vigente necesitó actualizar su referencia. Ahora compara el resultado completo del seed vigente después de reabrir SQLite, y además mantiene paridad exacta de totales y ledger con el fixture legacy. Esa comprobación y los paquetes pasan en la repetición final (9 + 7); también pasan los 58 casos de Tauri y los cuatro smoke tests con el ejecutable final. No quedan fallos pendientes.

```powershell
cargo test --workspace -j 2 --no-fail-fast
cargo test -p application --test cc_capabilities --test strategic_discovery --test fixtures
cargo test -p application -p persistence -j 2 --no-fail-fast
cargo test -p persistence --test catalogue --test packages
cargo test -p unlimited-ninja-desktop -j 2 --no-fail-fast
cargo clippy --workspace --all-targets -j 2 -- -D warnings
cargo fmt --all --check
npm.cmd test -- --maxWorkers=2
npm.cmd run build
npm.cmd run format:check
```

La repetición aislada del único timeout de frontend se realizó con `--maxWorkers=1 frontend/src/NinjaBuilder.test.tsx -t 'applies a Saved Equipment Loadout to the Equipment draft only'`; pasó sin modificar el test ni ampliar sus cinco segundos. La compilación muestra el aviso conocido de tamaño del bundle de Vite, sin errores de TypeScript ni de construcción.

Ejecutable de revisión reconstruido: `src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`. Se utiliza este directorio alternativo porque la aplicación del usuario está abierta en `target/debug`. Los smoke tests emplean `UNLIMITED_NINJA_SMOKE_DEBUG_EXECUTABLE` con esa ruta y `--test-name-pattern='M10 status help|Guided Discovery queries|B1 B2 mechanical evidence|Mechanical discovery uses'` sobre `tools/desktop-smoke.mjs`.

Pruebas específicas: las 93 aplicaciones se contrastan con el inventario auditado en identidad, mecanismo, base, objetivo, duración y proc; se verifican los nueve OR, exclusión de Hotaru, variantes, selectores HP, migración sin duplicados, legacy y rechazo de contratos incoherentes. Rust carga el paquete real, extrae las capacidades, consulta DTOs y verifica las reglas del esquema/dominio.

Se ha comprobado regeneración completa idéntica byte a byte de los 1.455 archivos del paquete y las 1.454 entradas de integridad. Se ha comparado con la versión anterior el contenido de los 47 archivos de ninja modificados: originales y efectos no CC permanecen iguales. Las 46 definiciones anteriores de estados conservan sus campos, con la adición funcional de los ocho CC existentes. Las demás referencias estadísticas, evidencia, medios, seeds, Equipment y Accessories no han cambiado.

## Límites y siguiente fase

No quedan dudas nominales bloqueantes para estas 93 aplicaciones. Se conserva UNKNOWN para desempates de HP; no se dispone de una fórmula nueva de escalado de velocidad. Las inmunidades y protecciones de cualquier fuente son reglas declarativas, no una simulación de la formación enemiga.

Un perfil antiguo sin baseline de paquete, o con cambios locales, puede conservar un conflicto legítimo al recibir una definición diferente. Se mantiene su dato local y debe revisarse mediante el flujo habitual de Game Data; no se sobrescribe automáticamente ni se modifica la base personal para esta entrega. La actualización de un paquete anterior con baseline y el primer arranque con el seed nuevo están validados sin ese conflicto.

La evaluación futura de limpieza, counters, apoyo compatible y viabilidad táctica corresponde al Hito B, sujeto a nueva autorización. El catálogo anterior sigue siendo legible; solo el paquete nuevo contiene la cobertura declarativa completa. Los cambios previos de traducción EN/ES presentes en el workspace se conservan y no forman parte de este hito.
