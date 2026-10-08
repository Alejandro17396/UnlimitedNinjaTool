# Auditoría de habilidades y aplicaciones de CC

Fecha: 8 de octubre de 2026. Alcance: catálogo local de 81 ninjas, sus 89 entradas de `skills` y evidencia de Intake. Investigación sin cambios de código, datos, catálogos, evaluador ni commits. Este documento es el único entregable creado para esta investigación.

## Actualización tras las respuestas del usuario

**Las preguntas Q1–Q4 están cerradas y Q5 está resuelta en lo necesario para Guided Discovery.** La propuesta técnica vigente está en [Control de ninjas: plan actualizado](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/reports/2026-10-08-control-ninjas-investigacion-plan.md>).

El recuento actual es **93 A, 0 B y 0 C** para registro nominal, con **72 aplicaciones RATE_BASED y 21 DIRECT**. No quedan dudas bloqueantes para estructurarlas. Los empates de HP siguen UNKNOWN y no impiden registrar capacidades. Nada ha sido implementado: siguen existiendo únicamente las 3 acciones CC previas de Nezuko y el contrato nuevo está pendiente.

Los 20 casos Q1 son DIRECT, no base 100. El segundo Charm de Hotaru también es DIRECT, habilitado por un único proc 35; se elige otro enemigo distinto del primero seleccionado, aunque el primer intento falle. Los pares OR son independientes entre sí; Terumi aplica su OR a todos; los 6 targets por HP se seleccionan después del daño de la habilidad. Supporter aporta una ventaja táctica cualitativa de velocidad, sin coeficiente conocido ni fórmula de velocidad final.

**El resto de este informe conserva la auditoría anterior a estas respuestas como fotografía histórica.** Sus tablas A/B/C, tasas con «?» y sección de preguntas no son el estado vigente; sirven para identificar la información que se reutilizó y por qué se preguntó. El plan enlazado sustituye sus propuestas de trabajo futuro cuando difieran. No construir un simulador ni resolver Fury/turnos/empates como requisito del registro CC.


## 1. Resultado y criterio de recuento

**La mayoría de las mecánicas ya está documentada. El hueco principal es la traducción de esa documentación a efectos del dominio, no la pérdida de las descripciones.** Las 67 entradas con `effects: []` tienen evidencia previa adicional al texto original: 29 cuentan con `normalized_notes` y 38 con `structured_extraction`. Son vías documentales, no acciones que Rust ejecute.

La auditoría identifica **51 entradas de skill con CC y 93 aplicaciones nominales**, de 18 identidades distintas. Una aplicación es una pareja habilidad–estado–selector; cada alternativa de un OR cuenta por separado. No son 93 lanzamientos simultáneos: Baryon, por ejemplo, tiene tres aplicaciones posibles, pero en cada activación intenta Wind Bound y una de Imprison/Seal.

| Medida | Resultado |
|---|---:|
| Ninjas | 81 |
| Entradas `skills` | 89 |
| Entradas con efectos | 22 |
| Entradas con efectos vacíos | 67 |
| Entradas con CC / sin CC | 51 / 38 |
| Vacías con CC / sin CC | 36 / 31 |
| No vacías con CC / sin CC | 15 / 7 |
| Entradas con otras mecánicas relevantes | 89 |
| Vacías con otras mecánicas relevantes | 67 |
| Entradas con `documented_mechanics_json` en la skill | 31 |
| De las vacías, con ese campo | 29 |
| Entradas con extracción previa / notas previas | 46 / 43 |
| Aplicaciones CC ya presentes como `APPLY_STATUS` | 3, todas en Nezuko |
| Aplicaciones nominales pendientes de crear | 90 |
| Aplicaciones uncleansable / cleansable | 69 / 24 |

Las categorías de documentación no son equivalentes a cobertura completa. Tener 8 filas en `documented_mechanics_json` no significa tener 8 efectos del dominio: una fila puede contener dos estados, una explicación, varios modificadores o una cláusula de fury.

### Clasificación de las 93 aplicaciones

Uso A/B/C/D respecto a la **fidelidad de su registro nominal de CC**, no a la capacidad de simular una batalla. A exige identidad, mecánica general, limpieza, tasa, selector, duración y relación local conocidas. Los detalles de ejecución comunes todavía no implementados se enumeran aparte.

| Clase | Aplicaciones | Significado |
|---|---:|---|
| **A. Estructurable con datos existentes** | **58** | Registro nominal fiable, después de resolver los límites de representación descritos abajo. Incluye 2 acciones existentes de Nezuko que deben corregir su agrupación/scope. |
| **B. Parcialmente estructurable** | **32** | 20 sin tasa base documentada y 12 alternativas de tres skills con correlación entre pares OR desconocida. Se puede conservar lo confirmado sin rellenar lo desconocido. |
| **C. Necesita aclaración antes del registro completo** | **3** | Segundo Charm de Hotaru y Freeze/Imprison de Terumi Mei: faltan relaciones o destinatarios esenciales. También se pueden conservar sus componentes conocidos. |
| **D. Ya estructurado íntegramente** | **0** | Ninguna aplicación satisface todos los metadatos de esta auditoría sin ajuste. Esto **no** significa que no existan acciones CC. |

En Nezuko ya hay Seal, Freeze y Poisonous Wind tipados. Seal y Freeze comparten un efecto con `chance: 90`, sin `chance_scope`; la evidencia confirma comprobaciones independientes por estado y objetivo. Poisonous Wind no declara tasa. Por eso sus tres acciones existentes se clasifican A/A/B y no D. Para una pregunta más estrecha —«¿Rust ya reconoce la identidad y duración de esos tres estados?»— la respuesta sí es D.

De las 51 entradas con CC, **31 tienen toda su parte nominal de CC en A** y **20 tienen al menos una aplicación B/C**. Entre las 67 vacías: **23 tienen toda su parte CC en A**, **13 tienen CC con algún B/C** y **31 no aplican CC**. Sus 65 aplicaciones CC se reparten en 42 A, 22 B y 1 C. El resto del inventario tiene 28 aplicaciones.

**58 no significa 58 efectos nuevos**: 56 son aplicaciones nuevas seguras y 2 ya están en Nezuko. De los 32 parciales, 31 son nuevos y uno es su Poisonous Wind. Las 3 C son nuevas.

### Qué significa «suficientemente documentado» para el resto

Las 89 entradas contienen al menos alguna mecánica concreta reutilizable —daño con coeficiente/selector, curación, fury, un estado o un modificador— y evidencia previa. No hay 67 skills que debamos documentar desde cero. Tampoco certifico que todas sus mecánicas estén completas: hay cuestiones de familias, empates, composición de variantes y orden de eventos que la evidencia conserva como pendientes.

Para evitar un total engañoso, los recuentos de completitud estricta anteriores son de **aplicaciones CC**. El inventario de las 89 entradas expone además sus otras mecánicas y sus residuos conocidos, sin convertir «documentación disponible» en «skill completamente simulable».

### Vacíos legítimos y mecanismos alternativos

- **67 vacíos explicados por el alcance actual del importador:** en el bloque general solo estructura automáticamente talentos/despertares de talento; las skills quedan en texto, salvo seeds y pases semánticos específicos.
- **0 skills realmente sin mecánicas** en esta muestra: todas describen acciones.
- **0 vacías con una representación alternativa completa que el motor ya consuma para ejecutar su skill.** Las notas/extracciones no cumplen esa función.
- Los talentos sí representan aportes e inmunidades del ninja, pero no sustituyen sus aplicaciones de CC en la skill.
- Hay **un `normal_attack` separado**, Sealed Cauldron de Jigen: 8 efectos tipados, ninguno CC; está fuera del denominador 89.
- 73 ninjas tienen una entrada de skill y 8 tienen dos. Roshi incluye Normal y Special dentro de **una sola entrada**; no se deben activar juntas. Natsu, Jugo y Sakon conservan además despertares de skill, fuera de las 89 entradas base.

## 2. Recorrido de la información: por qué funcionan los tooltips

### 2.1 Texto → presentación → tooltip

[PlayerDetail.tsx](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/frontend/src/PlayerDetail.tsx:117>) pasa `original.text` a `StatusText`. [StatusHelp.tsx](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/frontend/src/StatusHelp.tsx>) consulta [recognition.ts](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/frontend/src/status-help/recognition.ts>), que reconoce aliases mediante expresiones regulares con límites de palabra, prioriza frases largas y usa:

- [catalogue.json](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/frontend/src/status-help/catalogue.json>): nombres, aliases, explicación, limpieza, valores por defecto, iconos y procedencia.
- [source-bindings.json](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/frontend/src/status-help/source-bindings.json>): asociaciones para ocurrencias/textos concretos que serían ambiguos como aliases globales.
- [passive-stat-exclusions.json](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/frontend/src/status-help/passive-stat-exclusions.json>): exclusiones para evitar que una etiqueta de stat como CC Resistance se presente como estado aplicado.
- Referencias `StatusReference` recibidas de Rust para filas de efectos tipados, con identidad, magnitud y política de limpieza de esa aplicación.

La extracción de parámetros del tooltip busca magnitud adyacente y ciertas cualificaciones como inmunidad. **No extrae una aplicación de combate completa:** no decide destinatarios, duración, tasa base, ramas, condiciones de activación o correlaciones. Un tooltip en una frase de inmunidad explica el estado; no prueba que la skill lo aplique.

Además, no es un analizador exhaustivo de lenguaje: los aliases exactos `Freeze`, `Imprison`, `Blind` y `Charm` no cubren automáticamente `Freezes`, `Imprisons`, `Blinds` y `Charms`. Por eso revisé también los verbos de Chojuro, Hades, Kushina y Hotaru. Un recuento basado solo en spans del frontend perdería aplicaciones.

El catálogo incluye **104 definiciones de ayuda**, **20 de Crowd control**. Sus IDs no son todos IDs del dominio: Charm se presenta como `guide:charm`, mientras Rust tiene `status:charm`; Petrochemical tiene `help:petrochemical`. Son namespaces de presentación. No se pueden copiar sin un mapa explícito.

Esta independencia está documentada en [ADR-035](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/adr/ADR-035-contextual-status-help.md>): el glosario viene con el frontend, funciona aunque falten IDs del motor, y no instala ni modifica el catálogo de juego por abrir un tooltip. Por tanto, **ver Wind Bound en un tooltip no implica que exista un `APPLY_STATUS` de Wind Bound**.

### 2.2 Qué contiene cada representación

| Representación | Contenido real | Uso actual / límite |
|---|---|---|
| `original_text` | Texto literal, idioma y procedencia de la habilidad; puede incluir explicaciones de estados al final. | Presentación y evidencia. No ejecutable. No contar pies explicativos como aplicaciones nuevas. |
| `source_text` de una skill importada | Frecuentemente una nota genérica sobre el alcance de estructuración; en efectos, la cláusula fuente concreta. | No siempre es el original; hay que distinguir los dos niveles. |
| `documented_mechanics_json` | **String que contiene JSON**, conservado en las extensiones de Skill/Talent. Filas de extracción, targets, estados, probabilidades, fuente y revisión. | Rust lo preserva como dato adicional; no lo deserializa a `Effect` ni lo recorre para descubrir CC. |
| `effects` | `Effect` del dominio, con trigger, lifetime, target, conditions, chance y acciones. | Única vía ordinaria de extracción mecánica. No vacía no garantiza cubrir toda la skill. |
| `structured_extraction` en evidence | Filas documentales con `recognized_terms`, `CC_applications`, `normalized_mechanics`, targets y reglas confirmadas. | Material reutilizable por un futuro conversor. No equivale al esquema de dominio. |
| `normalized_notes` | Formato anterior: interpretaciones por término/cláusula, reglas K/C, campos normalizados y preguntas resueltas. | Contiene mecánicas confirmadas que el puente actual no traduce; puede contener anotaciones antiguas supersedidas. |
| `skill_variants`, `skill_structure`, `normal_skill_structure`, `raw_sections`/`kit_sections` | Organización Normal/Special, secciones y ausencias de documentación. | Permiten recuperar la versión sin inventar ataques normales no publicados. No son selectores de ejecución activos. |
| `skills[].awakenings` / `PATCH_SKILL` | Descripción de cambios de habilidad por despertar. | Se preserva, pero `resolve_ninja` no materializa esos cambios de skill como materializa grupos de talento. |

Existe también un traductor reutilizable, `dynamic_mechanic` en [intake_pipeline.py](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/tools/intake_pipeline.py:188>): ya construye acciones `APPLY_STATUS` y selectores para contratos explícitos de eventos AFTER_SKILL/AFTER_ATTACKED. Sin embargo, espera `status_id`, un target con selector explícito, `chance_percent`/`chance` y scope PER_TARGET/PER_ACTIVATION. Las filas CC de ninjas usan también `application_identity`, `base_application_chance_percent`, targets descriptivos y `PER_TARGET_PER_STATUS_INDEPENDENT`; no están conectadas a ese traductor como efectos de la skill. Se puede reutilizar su construcción y validación, pero no pasarle esas filas sin adaptar el contrato ni convertir base CC en proc genérico.

La evidencia empaquetada está en [evidence/ninjas](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas>). Consulté también la reconciliación aceptada de [Intake/VOCABULARY.md](<C:/Users/Alex/Documents/UnlimitedNinjaIntake/ninjas/VOCABULARY.md>) y sus reglas de 2020–2026. Es una fuente local **de investigación/importación**; el frontend y Rust no leen ese directorio externo durante la evaluación. No hace falta redocumentar manualmente su conocimiento.

### 2.3 Catálogo del dominio → extracción → evaluación

[stats.json](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/reference/stats.json>) tiene **46 estados**, **8 CC**: Poisonous Wind, Seal, Freeze, Blind, Imprison, Wind Bound, Curse Fixation y Charm.

En los cinco estados Seal/Freeze/Blind/Imprison/Wind Bound, la mecánica tipada actual es principalmente la clasificación CC y su política uncleansable; las restricciones de acción que explica la ayuda no están completas en ese registro. Curse Fixation añade Block Rate −20 mediante magnitud por defecto; Poisonous Wind conserva pérdida de 30% de HP actual al inicio del turno; Charm conserva su clasificación de comportamiento dependiente de fuente. Registrar una clasificación no ejecuta estos comportamientos.

[StatusApplication y StatusMechanic](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/domain/src/mechanics.rs:128>) separa la identidad de la aplicación. [ADR-020](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/adr/ADR-020-catalogue-mechanics-and-source-evidence.md>) documenta que las definiciones y la expansión de modificadores son declarativas.

[resolve_ninja](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/lib.rs:275>) resuelve grupos de talento por etapa y conserva skills/normal attack. [strategic/extract.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/extract.rs:517>):
1. Recibe acciones tipadas de talentos, skills y normal attack.
2. Produce `Signal::Status` para `APPLY_STATUS`, conservando identidad, duración y magnitud.
3. [classify_status](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/classify.rs:359>) usa la clasificación del registro para generar `CcApplication`.
4. Marca una skill vacía como `SkillTextOnly`. No interpreta su prosa ni sus strings documentales.
5. La señal de estado **no conserva hoy el override de limpieza de la aplicación**; habrá que transportar ese dato si una guía depende de él.

El evaluador estático mantiene los eventos de skill fuera de los totales (`SCENARIO_TRIGGER`). El proyector de impacto usa principalmente contribuciones simultáneas Static/Formation de talento, no resuelve lanzamientos de skills, selección aleatoria ni CC. [Mechanical Discovery](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/application/src/mechanical_discovery.rs>) ofrece perfiles Tanking, Damage y AntiControl; aún no incorpora el perfil Control solicitado.

Hay primitivas locales de protección/inmunidad en [combat_mechanics.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/combat_mechanics.rs>), pero no un ejecutor completo de CC con tasas, resistencias, limpieza, orden de turnos y RNG. **Estructurar CC habilitará su descubrimiento nominal; no debe anunciarse como probabilidad final ni simulación de victoria.**

## 3. Shikamaru: la información está, falta el puente

Entrada **S81**, [ninja de Shikamaru](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1459202198096580812.json>); evidencia [evidence de Shikamaru](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1459202198096580812.json>).

Texto de Shadow Fang:

> 90% rate to make all enemies enter curse fixation and wind bound for 2 rounds.

| Dato | Dónde está | Situación |
|---|---|---|
| Curse Fixation y Wind Bound | Original, extracción y `documented_mechanics_json` de la skill | Ya conocidos. |
| IDs `status:curse_fixation` y `status:wind_bound` | `normalized_mechanics`, registro de stats | Ya conocidos y válidos. |
| Base 90, antes de Control Rate/Resistance | Extracción y regla K05 | Ya confirmado; no es la probabilidad final. |
| Todos los enemigos | Texto y `target_selector: ALL_ENEMIES` | Ya confirmado. El golpe directo solo afecta a uno aleatorio. |
| 2 rondas | Texto y extracción | Ya confirmado. |
| Independencia por objetivo y estado | `roll_scope`/`chance_scope: PER_TARGET_PER_STATUS_INDEPENDENT`, K05 | Ya confirmado. Ambos se intentan; no son OR. |
| No limpiables | Registro y glosario | Ya conocido. |
| Wind Bound impide actuar; Curse Fixation además baja Block Rate 20 | Ayuda; reducción también en registro | No hay que preguntarlo otra vez. |
| Etapa/activación | Skill base, sin despertar de skill documentado | Skill base. No inventar una Normal Skill no publicada. |
| Self Control Rate +10 | Talento Shadow Tendrils, efecto `ALWAYS` ya estructurado | Disponible como stat, no sustituye las aplicaciones. |
| `effects` de Shadow Fang | Lista vacía | No genera señales de aplicación. |

Falta generar dos efectos de aplicación independientes a partir de esas filas, vinculados a la misma skill y con `PER_TARGET`, sin un único check compartido entre los dos estados. El registro nominal puede reutilizar los dos IDs actuales y duración 2. No falta tu descripción de la habilidad.

No agregaría una condición «el daño debe acertar» ni un selector «solo el enemigo golpeado»: ninguna está en la evidencia. Las condiciones no documentadas se mantienen fuera del registro; el orden fino de ejecución seguirá explícitamente pendiente de un futuro ejecutor.

## 4. Lo reutilizable y las correcciones al primer informe

### Reglas aceptadas que no requieren nuevas respuestas

| Fuente aceptada | Conocimiento reutilizable |
|---|---|
| K05, reconciliación 2020 | Tasas literales de CC son base antes de stats; comprobaciones independientes por objetivo y estado; mantener valores superiores a 100. |
| K06/K07 | Chaos limpiable y Charm no limpiable son identidades diferentes; Charm provoca autoataque y sus modificadores ofensivos dependen de la fuente. |
| K08–K14 y C2021-03/04/05 | Silence/Seal, Stun/Collapse, Petrochemical, Paralysis, Expel, Curse, Acupoint y Petrification tienen significado/remoción conocidos. Petrochemical ≠ Petrification; Expel CC ≠ dispel buffs. |
| K27 | Cada par OR elige una rama 50/50 **por activación**, compartida entre sus destinatarios. Después, CC independiente por objetivo/estado. La correlación entre distintos pares sigue UNKNOWN. |
| C2021-13 y extracción de Hashirama-Madara | Duración histórica omitida de buff/debuff aplicado: 2 rondas; prevalece una duración explícita. No convertir un pasivo intrínseco en efecto temporal. |
| C2023-R09 | Orochimaru from Boruto intenta **Wind Bound, Curse Fixation y Seal**, cada uno al 90, a todos, 2 rondas. Su «or» mal formado no crea una rama. |
| C2024-R2024-07 | Anko e Indra&Ashura aplican sus dos CC a **todos los enemigos**, aunque el golpe directo sea a uno aleatorio. |
| K02 | Mayor/menor HP significa HP actual absoluto, no porcentaje ni HP máximo. Empates exactos siguen UNKNOWN. |
| K26 | Normal y Special son variantes ligadas a Fury; no sumar ambas como una sola activación. Fury suficiente permite Special salvo Silence/Seal; la regla de consumo/reset no se inventa. |

Enlaces: [reglas 2020](<C:/Users/Alex/Documents/UnlimitedNinjaIntake/ninjas/batches/2020/reconciliation/confirmed-rules.json>), [reglas 2021](<C:/Users/Alex/Documents/UnlimitedNinjaIntake/ninjas/batches/2021/reconciliation/confirmed-rules.json>), [reglas 2023](<C:/Users/Alex/Documents/UnlimitedNinjaIntake/ninjas/batches/2023/reconciliation/confirmed-rules.json>), [reglas 2024](<C:/Users/Alex/Documents/UnlimitedNinjaIntake/ninjas/batches/2024/reconciliation/confirmed-rules.json>).

Corrijo estas conclusiones del informe inicial:
- **Naruko sí tiene 4 efectos**, que contienen modificadores de stats; sus tres aplicaciones CC todavía no están tipadas.
- Los OR de Baryon y la excepción de Orochimaru from Boruto ya estaban resueltos. No necesitan consulta nueva.
- En el catálogo hay **Charm a todos los enemigos** (Toshiro, 95) y a todos los assaulters (Warlord Sakura, 100). Esto no certifica su uso en el meta actual, pero impide asumir que Charm siempre es de objetivo único.
- El nombre canónico local es **Poisonous Wind**; no crear otra identidad por la transcripción oral «Wine».
- Anko/Indra no heredan el selector del golpe directo.
- «Uncleansable chaos effect» en el pie explicativo de Charm describe su comportamiento; **no es una segunda aplicación de Chaos**.

### Reutilización con revisión de procedencia

La evidencia contiene una extracción genérica que etiqueta como Chaos limpiable el pie explicativo «Uncleansable chaos effect» de Toshiro, Hotaru y Warlord Sakura. La jerarquía del documento y K07 resuelven el caso: el pie pertenece a Charm, no al estado Chaos. No hay que preguntarte ni crear efectos adicionales a partir de esas líneas.

También hay evidencia histórica de **Void** que habla de suprimir daño saliente de Special. La ayuda actual conserva una corrección posterior M10 (2026-10-04): protección contra daño **entrante** de skill. Esta actualización prevalece para la interpretación actual; no importar ciegamente la nota antigua. Soul Imprisonment está confirmado como buff de Control Rate/Resistance +15 y restricción de fury, **no** como Imprison CC. Ambos son ejemplos de por qué reutilizar evidencia requiere resolver versiones, no copiar cualquier `normalized_mechanics`.

La evidencia más reciente de Orochimaru Akatsuki aún tiene `application_identity: null` en su fila de Charm. El registro actual sí tiene `status:charm`: es un enlace pendiente/antiguo en la extracción, no falta de definición del estado.

## 5. Inventario de identidades y mecánicas CC

La identidad semántica es segura en las 93 aplicaciones. Para las 10 identidades que no están en `stats.statuses`, el ID `status:...` de la tabla es **propuesta de alta**, no un ID que el motor ya acepte. No se deben convertir `guide:*` directamente en estados sin registrar esa correspondencia.

| Estado | ID del dominio | ID de ayuda | ¿Limpiable? | Mecánica documentada | Aplicaciones |
|---|---|---|---|---|---:|
| Seal | `status:seal` | `status:seal` | No | Impide Special; obliga a Normal. | 11 |
| Freeze | `status:freeze` | `status:freeze` | No | Impide actuar/moverse en el turno. | 8 |
| Poisonous Wind | `status:poisonous_wind` | `status:poisonous_wind` | No | Impide actuar; pierde 30% de HP actual al inicio del turno, no daño basado en Attack. | 7 |
| Chaos | `status:chaos` **(propuesto; falta alta)** | `guide:chaos` | Sí | Autoataque; distinto de Charm. | 8 |
| Silence | `status:silence` **(propuesto; falta alta)** | `guide:silence` | Sí | Impide Special; obliga a Normal. | 1 |
| Blind | `status:blind` | `status:blind` | No | Impide actuar/moverse; no inventar una penalización numérica de precisión. | 7 |
| Wind Bound | `status:wind_bound` | `status:wind_bound` | No | Impide actuar/moverse en el turno. | 9 |
| Petrochemical | `status:petrochemical` **(propuesto; falta alta)** | `help:petrochemical` | Sí | Pierde el turno; distinto de Petrification. | 1 |
| Collapse | `status:collapse` **(propuesto; falta alta)** | `guide:collapse` | Sí | Pierde el turno. | 3 |
| Imprison | `status:imprison` | `status:imprison` | No | Impide actuar/moverse. | 11 |
| Expel / Dispel CC | `status:expel` **(propuesto; falta alta)** | `guide:expel-dispel` | Sí | Pierde el turno; no elimina buffs. | 2 |
| Paralysis | `status:paralysis` **(propuesto; falta alta)** | `guide:paralysis` | Sí | Pierde el turno; alias paralyze. | 2 |
| Stun | `status:stun` **(propuesto; falta alta)** | `guide:stun` | Sí | Pierde el turno. | 2 |
| Petrification | `status:petrification` **(propuesto; falta alta)** | `guide:disable-petrification` | Sí | Pierde el turno; Disable/Petrify son aliases. | 3 |
| Charm | `status:charm` | `guide:charm` | No | Autoataque; modificadores ofensivos específicos de la fuente. | 8 |
| Curse | `status:curse` **(propuesto; falta alta)** | `guide:curse` | Sí | Pierde el turno; distinto de Curse Fixation. | 1 |
| Acupoint | `status:acupoint` **(propuesto; falta alta)** | `guide:acupoint` | Sí | Pierde el turno; alias Acupuncture. | 1 |
| Curse Fixation | `status:curse_fixation` | `status:curse_fixation` | No | Impide actuar/moverse y Block Rate −20 por defecto. | 8 |

Tsukuyomi y Shock aparecen en la ayuda, pero no encontré aplicaciones adicionales en estas 89 skills. «Unlimited Engraving Tsukuyomi» es el nombre de Hikari: su cláusula aplicativa dice Curse Fixation. Death Seed, Painful Will, Void, Soul Imprisonment, Upwind, Chaotic Storm y Dispirited no se suman al recuento CC por parecido léxico.

## 6. Límites de representación y límites del motor

| Tipo de problema | Hallazgo | Cambio necesario después de aprobar |
|---|---|---|
| **Información** | 20 aplicaciones sin tasa; correlación de 12 alternativas; Hotaru/Terumi; empates. | Resolver preguntas o preservar UNKNOWN. No introducir 100 por omisión. |
| **Representación** | Faltan 10 identidades CC en el registro. | Añadir definiciones con clasificación, limpieza, aliases y mecánica conocida, reutilizando evidencias. |
| **Representación** | `Effect.chance` es una probabilidad genérica; el schema impone 0–100. Hay CC a 110/150. | Separar tasa base de aplicación CC de la probabilidad de elegir rama/proc. Rust acepta un f64 >100, pero no basta: el JSON schema lo rechaza. No relajar todas las chances indiscriminadamente ni recortar el valor. |
| **Representación** | Ausencia de `chance` no distingue tasa desconocida de acción determinista. | Campo/estado explícito de tasa UNKNOWN y su procedencia. Los 20 casos B no deben entrar como aplicaciones garantizadas. |
| **Representación** | `chance_scope` solo admite PER_TARGET/PER_ACTIVATION. Varias acciones en un efecto no declaran independencia entre estados. | Una aplicación CC por efecto, o un modelo de intentos por acción. Shikamaru y Nezuko requieren independencia explícita; no un check único para dos estados. |
| **Representación** | No hay grupo tipado de elección exclusiva, con peso/scope y vínculos entre ramas. | Modelo de elección por activación, ramas y relaciones. Dos efectos con chance 45 no representan un OR 50/50 seguido de CC base 90. |
| **Representación** | `TargetSelector` soporta ALL/RANDOM/HIGHEST/LOWEST, cantidad y filtros; no referencia tipada al destinatario de una aplicación anterior. | Para «another enemy», exclusión/vínculo de selección y condición entre intentos cuando se aclare Hotaru. No borrar la relación como dos random independientes. |
| **Representación** | Filtros de género/naturaleza/rol ya existen. | Reutilizarlos para Naruko, Shizuka, Animal Path, Sakon, Roshi, Warlord, Mito y Sasuke; no inventar flags especiales por ninja. |
| **Representación** | `StatusApplication.duration_rounds` es obligatorio u32; `Lifetime::Unspecified` no vuelve opcional ese dato. | En este inventario la duración CC está resuelta: 2, salvo Urashiki Special 3. Si aparecen futuras duraciones desconocidas, hay que representarlas, no fabricar 2 globalmente. |
| **Representación** | `magnitude` es un escalar; no un conjunto de modificadores de Charm por fuente. | Conservar el paquete fuente: Toshiro FD/DR +220, Hotaru +160, Warlord +120; no convertirlo en fuerza universal de Charm. Composición vinculada a la vigencia del estado, no buff independiente incondicional. |
| **Representación** | Los tipos admiten extensiones y condiciones genéricas, pero eso no garantiza validación semántica ni lectura por el motor. | Contrato documentado y validado para tasa/ramas/incertidumbre. `StatusApplication` rechaza campos desconocidos; no adjuntarlos allí improvisadamente. |
| **Motor** | El importador no compila `normalized_notes`/`CC_applications`/`normalized_mechanics` a acciones CC. | Conversor de evidencia en importación, idempotente y basado en reglas confirmadas, con auditoría de cobertura. |
| **Motor** | Se conservan skills Normal/Special sin selector de variante operativo; Roshi combina las dos en texto. | Separar variantes al estructurar, preservando fuente; reutilizar K26 sin tratar todas las skills como ON_SKILL simultáneo. |
| **Motor** | Los despertares de skill no quedan materializados por `resolve_ninja`. | Resolver reemplazos/parches al evaluar la etapa o señalizar explícitamente que la variante aún no está resuelta. |
| **Motor** | El extractor omite el override de limpieza de `StatusApplication`. | Transportarlo y resolverlo frente al registro; conservar procedencia. |
| **Motor** | `CcApplication` existe como capacidad, sin scoring del dealer ni perfil Control. | Una fase posterior a esta auditoría: valorar la capacidad y sus soportes sobre datos tipados, sin parser de prosa en runtime. |
| **Motor** | No hay simulación de tasas finales, selección/eventos/turnos/limpieza completos. | Para inventario nominal no es necesario un simulador. Mantener límites visibles; no atribuir expectativa de éxito exacta a registros incompletos. |

Referencias: [Effect/TargetSelector/Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/domain/src/lib.rs>), [schema de contenido](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/schemas/content.schema.json>), [validación mecánica](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/application/src/mechanics.rs>), [importador](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/tools/intake_pipeline.py>), [pases semánticos](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/tools/ninja_semantics.py>), [proyector de impacto](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/impact/project.rs>).

### Riesgos concretos de duplicación o contradicción

1. **Ayuda y registro desacoplados.** La ayuda conoce más identidades y algunas mecánicas corregidas. Crear otra lista de significados para la guía duplicaría conocimiento. Conviene un mapa de IDs explícito y comprobaciones de coherencia, sin exigir que todo texto de presentación sea ejecutable.
2. **Charm: `guide:charm` vs `status:charm`.** Una referencia tipada con el segundo ID no encuentra por ID la definición que hoy usa el primero; puede caer en la ayuda genérica. Hay que alinear referencias, manteniendo compatibilidad.
3. **Información repetida en original/evidence/documented JSON.** Debe haber una sola acción generada por ocurrencia, con procedencia; no importar cada copia como un efecto distinto.
4. **Seeds ya tipados.** En Nezuko se actualizan/verifican las tres acciones existentes; no se suman tres duplicadas.
5. **Textos explicativos e inmunidades.** Un match de estado no es una aplicación: pies de Charm, títulos de skill y `Immune to` deben quedar fuera.
6. **Reglas supersedidas.** Primero resolver correcciones/fechas como Void; no dar prioridad automática a cualquier campo llamado «normalized».
7. **Regeneración.** [Semántica del catálogo](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/36-ninja-catalogue-semantics.md>) establece generar desde el pipeline. Un parche manual del JSON final se perdería y rompería la trazabilidad.
8. **FULL en datos heredados.** Esa marca no certifica que el motor ejecute una batalla; las acciones de Nezuko lo muestran. La futura guía debe distinguir registro nominal completo, extracción y cálculo.

## 7. Preguntas para el usuario

Estas preguntas no vuelven a pedir el significado de los estados ni reglas K05/K27 ya confirmadas. Son dudas nuevas que aparecen al intentar traducir la evidencia, o residuos explícitos. Las cifras A/B/C se han calculado **antes** de recibir tus respuestas.

### Q1 — Qué significa omitir la tasa base de CC

**Afecta a 20 aplicaciones de 17 entradas.** Ya conocemos estado, limpieza, objetivo nominal y duración. Las filas de extracción no traen `base_application_chance_percent` y no encontré una regla aceptada que diga «tasa omitida = 100». Los verbos afirmativos «enters», «makes», «seals» o «charms» no bastan para decidirlo.

| Ninja / habilidad (clave) | Texto original relevante | Estado(s) sin tasa |
|---|---|---|
| Kamado Nezuko — Bloodghost. Bloodburst (S01) | `Makes 1 random enemy enter poisonous wind state for 2 rounds.` | Poisonous Wind |
| Hotaru — Normal Skill (S26) | `Charms 1 random enemy for 2 rounds, and 35% chance to charm another enemy for 2 rounds.` | Charm |
| Christmas Mito — Normal Skill (S28) | `1 random enemy enters imprison for 2 rounds, and` | Imprison |
| Pain Animal Path — Normal Skill (S33) | `Earth chakra enemies enter seal and upwind state for 2 rounds, and dispels their buffs.`<br>`Fire chakra enemies are dealt 100% rate physical penetration damage, and enter 120% rate incinerate, wind bound, and decreased control resistance by 30% for 2 rounds.`<br>`Wind chakra enemies are dealt 100% rate strategy penetration damage, and enter freeze, weakened state, and decreased control rate by 30% for 2 rounds.`<br>`Thunder, water, and inactivated chakra enemies enter blind and decreased attack and defenses by 30% for 2 rounds.` | Seal, Wind Bound, Freeze, Blind |
| Uzumaki Boruto — SPECIAL_SKILL (S36) | `Highest hp enemy enters wind bound for 2 rounds.` | Wind Bound |
| Warrior Sakura — Sakura·Storm (S38) | `1 random enemy enters poisonous wind for 2 rounds.` | Poisonous Wind |
| Kashin Koji — Spiritual Communication: Fire of Flame Mountain (S39) | `1 random enemy enters poisonous wind for 2 rounds.` | Poisonous Wind |
| 6th Mizukage Chojuro — Hiramekarei Twinsword (S41) | `Freezes the highest hp enemy for 2 rounds.` | Freeze |
| Hades — Sword of Hell (S42) | `Imprisons the lowest hp enemy for 2 rounds.` | Imprison |
| Hades — Great Eclipse of the Sun (S43) | `Blinds the lowest hp enemy for 2 rounds.` | Blind |
| Uzumaki Kushina (Summer) — NORMAL_SKILL (S46) | `Seals 1 random enemy for 2 rounds.` | Seal |
| Utakata — Shabondama (S57) | `The enemy with the lowest hp enters poisonous wind for 2 rounds.` | Poisonous Wind |
| Terumi Mei — Water Release: Water Dragon (S58) | `Charms a random enemy for 2 rounds, and 90% rate to freeze or imprison enemies for 2 rounds.` | Charm |
| Uzumaki Menma — SPECIAL_SKILL (S62) | `1 random enemy enters poisonous wind for 2 rounds,` | Poisonous Wind |
| Orochimaru from Boruto — SPECIAL_SKILL (S65) | `Makes the lowest hp enemy enter poisonous wind for 2 rounds.` | Poisonous Wind |
| Orochimaru (Akatsuki) — Summoning: Manda (S88) | `Makes 1 random enemy enter charm state for 2 rounds.` | Charm |
| Sasuke (Taka) — Susanoo Arrow (S89) | `Enemy vanguard enters seal for 2 rounds.` | Seal |

**Detalle a responder:** cuando no aparece una tasa, ¿es base 100 sujeta a Control Rate/Resistance, aplicación garantizada salvo inmunidad/protección, o existe una tasa propia no publicada? ¿La misma regla vale para los 20 casos o hay excepciones?

**Consecuencias:** base 100 permite estructurarlos con esa tasa y procedencia de tu regla; una aplicación garantizada requiere otra modalidad, no `chance: 100` interpretada como base; tasas específicas necesitan valores por caso. Mientras tanto se conserva UNKNOWN. En Animal Path, 100 de Pierce y 120 de Incinerate son coeficientes de otras mecánicas: no se prestan a Wind Bound/Freeze/Blind. El 90 de la segunda cláusula de Terumi tampoco se asigna a su Charm.

### Q2 — Correlación entre dos pares OR de una misma skill

**Afecta a 12 alternativas**, en estas tres entradas:

| Ninja / habilidad | Texto original relevante | Ya sabemos |
|---|---|---|
| Shizuka — Deep Crimson Dance (S14) | `100% rate to blind or imprison and expel or paralyze enemy male ninjas for 2 rounds.` | Dos pares Blind/Imprison y Expel/Paralysis; 50/50 por par/activación; base 100; hombres; 2 rondas. |
| Kimono Kurenai — Magic Bondage Kill (S16) | `80% rate to collapse or stun enemies for 2 rounds.`<br>`90% rate to imprison or blind enemies for 2 rounds.` | Dos pares; 50/50 por par/activación; bases 80/90; 2 rondas. Seal 100 se registra por separado. |
| Kurotsuchi — Skill (S56) | `90% rate to imprison or freeze, and petrification or collapse enemies for 2 rounds.` | Dos pares Imprison/Freeze y Petrification/Collapse; 50/50; base 90; 2 rondas. |

**Detalle a responder:** ¿las elecciones de los dos pares son independientes, comparten un resultado que fija dos combinaciones, o tienen otra relación? Si no conoces la correlación, podemos mantenerla UNKNOWN.

**Interpretaciones y consecuencias:** con elecciones independientes hay cuatro combinaciones equiprobables; si están acopladas puede haber solo dos combinaciones u otros pesos. Cambia el cálculo de «al menos un CC útil» frente a inmunidades. La identidad, tasa individual y pesos de cada par ya se pueden registrar sin esa respuesta. No pregunto si el OR es por objetivo o activación: K27 ya lo resolvió. No hay segundo par CC en Baryon ni Naruko que requiera esta pregunta.

### Q3 — Relación y destinatarios de los dos Charm de Hotaru

**Ninja/habilidad:** Hotaru, Normal Skill (S26).

> Attacks 3 random enemies with 450% growth rate.
> Charms 1 random enemy for 2 rounds, and 35% chance to charm another enemy for 2 rounds.

**Ya sabemos:** Charm uncleansable; autoataque; FD y DR +160 propios de Hotaru; 2 rondas; K05 considera una tasa literal de CC como base; «another» señala otro destinatario. La tasa del primero pertenece a Q1.

**Detalles concretos:** ¿el primer destinatario se elige entre todos los enemigos o entre los tres golpeados? ¿el segundo se elige aleatoriamente entre los restantes de ese mismo grupo? ¿el segundo intento existe aunque el primero sea resistido/inmune, o depende del éxito del primero?

**Consecuencias:** un pool global y uno restringido al golpe tienen distinta cobertura. Intento adicional independiente conserva una exclusión de destinatario; dependencia del primer éxito requiere condición y cambia la probabilidad conjunta. No asumiré dos Charm simultáneos al mismo random ni ampliaré el pool automáticamente. La evidencia no confirma un proc previo separado de 35 más otro check CC: no duplicaré esa probabilidad.

### Q4 — Selector de Freeze/Imprison de Terumi Mei

**Ninja/habilidad:** Terumi Mei, Water Release: Water Dragon (S58).

> Attacks enemy vanguard with 700% growth rate.
> Charms a random enemy for 2 rounds, and 90% rate to freeze or imprison enemies for 2 rounds.

**Ya sabemos:** Charm va a uno aleatorio; la tasa de ese Charm está en Q1. Freeze/Imprison son uncleansable, base 90, 2 rondas, OR 50/50 por activación. El golpe principal afecta a la vanguardia, y hay otros golpes rankeados en la skill.

**Detalle concreto:** ¿Freeze/Imprison se intenta en todos los enemigos, solo en la vanguardia o en algún subconjunto ligado a los golpes/Charm?

**Consecuencias:** ALL_ENEMIES produce un dealer con cobertura global; VANGUARD o targets de otro efecto exige filtro/vínculo y reduce cobertura. No heredé automáticamente el target del golpe ni copié la aclaración específica de Anko/Indra a esta ninja.

### Q5 — Empates y momento de selección del objetivo por HP

**Afecta directamente a seis aplicaciones CC**: Boruto Wind Bound (S36), Chojuro Freeze (S41), Hades Imprison/Blind (S42/S43), Utakata Poisonous Wind (S57) y Orochimaru from Boruto Poisonous Wind (S65).

Textos originales:

- Boruto: `Highest hp enemy enters wind bound for 2 rounds.`
- Chojuro: `Freezes the highest hp enemy for 2 rounds.`
- Hades Normal: `Imprisons the lowest hp enemy for 2 rounds.`
- Hades Special: `Blinds the lowest hp enemy for 2 rounds.`
- Utakata: `The enemy with the lowest hp enters poisonous wind for 2 rounds.`
- Orochimaru: `Makes the lowest hp enemy enter poisonous wind for 2 rounds.`

**Ya sabemos:** uno con mayor/menor HP actual absoluto; 2 rondas; estados/remoción conocidos. K02 no confirma desempate. La selección de un segundo golpe rankeado sí está documentada en su evento, después de la primera porción; eso no prueba el momento de fijar estos targets CC.

**Detalle concreto:** si varios empatan, ¿prioriza posición, se elige uno aleatorio o hay otra regla? ¿cada CC rankeado vuelve a elegir cuando se aplica, después del daño previo, o fija el destinatario al inicio de la skill?

**Consecuencias:** el selector nominal HIGHEST/LOWEST ya se puede guardar; cambian el destinatario exacto y las probabilidades de cubrir un inmune. Esta respuesta no bloquea el registro parcial ni una guía que lo presente como «un objetivo rankeado». Si no es conocido, conservar UNKNOWN.

### Residuos del resto: visibilidad sin ampliar este cuestionario

La reconciliación 2026 mantiene cinco residuos: familias/Jinchuriki exhaustivos (R2023-03), empates Attack/Damage Rate (R2023-05), otros stats rankeados (R2023-11), HP (U2020-01) y orden DoT/Continuous Recovery (U2020-03). [Cierre aceptado de 2026](<C:/Users/Alex/Documents/UnlimitedNinjaIntake/ninjas/batches/2026/reconciliation/USER-CLARIFICATIONS.md>) conserva el orden DoT-first solo como provisional.

Solo Q5 reutiliza aquí un residuo que afecta al selector de CC. No te pido resolver familias de un buff, consumo/reset de Fury, coeficientes de daño, empates de buffs no CC o un simulador de DoT para completar las aplicaciones nominales. Esos límites aparecen en el inventario para detectar cobertura general.

Las tasas finales, immunities y el meta son otra capa. Ya has confirmado que subir Control Rate y bajar Resistance aporta puntos equivalentes, y que un random puede escoger un inmune y fallar; **no** inventaré reselección automática para garantizar un CC. No hacen falta accesorios/equipos ni tiers del meta para esta fase.

## 8. Plan recomendado después de resolver las dudas

1. **Cerrar o etiquetar Q1–Q4.** Q5 puede quedar pendiente sin bloquear el registro nominal. Actualizar la evidencia con respuestas, procedencia y alcance; no sustituir conocimiento confirmado por heurísticas.
2. **Acordar el contrato mínimo.** Identidad canónica, tipo de tasa y UNKNOWN, selector, duración, variante/etapa, evento, intentos independientes, grupos OR y relaciones. Mantener separadas base CC, peso de rama y proc.
3. **Registrar las 10 identidades conocidas que faltan.** Reutilizar definiciones/aliases/remoción y evidencia; alinear `guide:charm` con `status:charm` y otras correspondencias de presentación. Documentar mecánicas ya conocidas sin prometer ejecutarlas.
4. **Compilar evidencia en el pipeline.** Procesar tanto `normalized_notes` como `CC_applications` y `normalized_mechanics`. Resolver correcciones y pies explicativos antes de generar. Empezar con Shikamaru, Anko, Indra, Baryon y Nezuko; después los 51 registros con CC.
5. **Migrar sin duplicar.** 56 aplicaciones nuevas seguras y corregir las 2 nominales de Nezuko; conservar inicialmente 32 parciales y 3 pendientes como tales. Si el modelo aún no permite UNKNOWN, no volcar los B/C como efectos ejecutables incompletos.
6. **Tratar variantes/despertares.** Separar Roshi Normal/Special; mapear versiones Normal/Special ya documentadas. Materializar AW1 de Natsu/Jugo/Sakon según reglas previas, conservando que ninguno añade CC nuevo al inventario actual. No inventar Normal de Shikamaru ni de ninjas que no la publican.
7. **Ajustar extracción, validación y presentación.** Mantener tasa/remoción/relaciones y procedencia en señales; detectar estados desconocidos, ramas mal conectadas o doble importación. No cambiar los totales estáticos por registrar skills.
8. **Verificación de cobertura antes de clasificar.** Reconciliar exactamente 89 entradas, 51 con CC, 93 aplicaciones nominales; comprobar la excepción de Orochimaru y los OR, tasas 110/150, filtros de género/naturaleza, estados limpiables, Nezuko y clases UNKNOWN. Verificar invariancia de originales y ausencia de cambios de equipos/accesorios. Hacer pruebas semánticas de estos casos al implementar, no tests que solo repitan el parser.
9. **Solo entonces diseñar Control en Guided Discovery.** Distinguir dealer y soporte de Control Rate/Resistance reduction; una formación sin aplicaciones útiles no se convierte en CC por acumular puntos. Mantener valoración del meta separada de identidad/remoción/mecánica, para poder actualizar counters sin reescribir aplicaciones.

**Viabilidad:** puedo hacer la estructuración reutilizando la documentación existente. Las estructuras actuales son suficientes para identidad, duración, magnitud simple y la mayoría de filtros, pero **no para representar fielmente todo el inventario** sin ampliar/precisar tasas, OR, incertidumbre y relaciones. La guía no debería empezar a clasificarlos hasta resolver ese contrato y comprobar el inventario generado.

## 9. Inventario completo de las 89 entradas

Claves S01–S89 son identificadores de esta auditoría, ordenados por archivo y posición de skill; no reemplazan IDs del juego. Los enlaces de habilidad llevan al JSON de contenido y los de evidencia a su copia empaquetada.

- **O:** original literal, presente en las 89.
- **N(n):** n filas de notas normalizadas que coinciden con cláusulas de la skill. Puede incluir explicaciones y notas repetidas, no n acciones.
- **E(n):** n filas de extracción que coinciden con la skill/sección.
- **J(n):** n filas en el JSON documental de la skill. Es un subconjunto filtrado de evidencia, no efectos.
- **Otros:** familias de mecánicas que aparecen en el texto. Es un índice de cobertura, no un certificado de cálculo completo.
- **Pendientes Intake:** identificadores archivados; algunos conservados en snapshots ya fueron aclarados. No preguntar de nuevo sin consultar la regla aceptada vigente.

| Clave | Ninja / habilidad y variante | Efectos actuales | Evidencia adicional | CC / clase | Otras mecánicas descritas | Qué habría que hacer |
|---|---|---:|---|---|---|---|
| S01 | Kamado Nezuko — [Bloodghost. Bloodburst](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_kamado_nezuko.json>) (base publicada) | 11 | O+[E(10)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_kamado_nezuko.json>) | 3; A/B | daño; fury; limpieza/dispel; stats; Superarmor, Pyroblast, Position Interchange | Corregir independencia de Seal/Freeze; Poisonous Wind Q1; sin duplicar. Intake: R2023-05, R2023-11 |
| S02 | Natsu Dragneel — [Fire Dragon's Roar](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_natsu_dragneel.json>) (base publicada) | 9 | O+[E(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_natsu_dragneel.json>) | 0 | daño; fury; limpieza/dispel; Shatter Storm, Superarmor, Armor Break, Crit Resistance Reduction, Painful Will | Auditar cobertura restante (9 efectos ≠ skill completa); resolver AW1. |
| S03 | Otsutsuki Jigen — [Wedge·Mahakala](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_otsutsuki_jigen.json>) (base publicada) | 9 | O+[E(9)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_otsutsuki_jigen.json>) | 0 | daño; curación; fury; limpieza/dispel; Superarmor, Bond, Wind Escape, Corrosion | Auditar cobertura restante (9 efectos ≠ skill completa). |
| S04 | Shodai Hokage — [Wooden Style Wooden Dum](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_shodai_hokage.json>) (base publicada) | 10 | O+[E(14)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_shodai_hokage.json>) | 0 | daño; curación; fury; stats; Bond, Heal Forbid, Weakened, Pyroblast, Forbid Fury, Fury Shield | Auditar cobertura restante (10 efectos ≠ skill completa). |
| S05 | Naraka Path Pain — [King of Hell](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351924134757535806.json>) (base publicada) | 0 | O+[N(11)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351924134757535806.json>) | 3; A | daño; fury; reduce fury; limpieza/dispel; stats | Traducir CC conocido. Intake: U2020-01 |
| S06 | 1-Tail Gaara — [Sand Funeral](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351924604968501370.json>) (base publicada) | 2 | O+[N(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351924604968501370.json>) | 1; A | daño; 2º golpe; fury; stats | Añadir CC: los efectos actuales cubren otras acciones. Intake: U2020-01 |
| S07 | Cursed Tayuya — [Final Chapter 9: Chaotic Demon](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351925123506241647.json>) (base publicada) | 0 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351925123506241647.json>) | 1; A | daño; curación; fury; stats; Fury Shield | Traducir CC conocido. |
| S08 | 4-Tail Roshi — [Mountain of Flower](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351930912606261249.json>) (Normal + Special en una entrada) | 0 | O+[N(22)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351930912606261249.json>) | 1; A | daño; fury; limpieza/dispel; stats; DoT; Painful Will, CC-free | Traducir CC conocido; separar Normal/Special. Intake: U2020-01 |
| S09 | Sage Dragon Kabuto — [Senpo White Rage](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351931160669720666.json>) (base publicada) | 0 | O+[N(9)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351931160669720666.json>) | 2; A | daño; fury; limpieza/dispel; stats | Traducir CC conocido. |
| S10 | Jugo Sage — [Taren Fujizuho](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351931641114656798.json>) (base publicada) | 0 | O+[N(9)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351931641114656798.json>) | 0 | daño; fury; stats; DoT; Painful Will, Position Interchange, Super Dodge | Traducir otras acciones si se amplía cobertura; resolver AW1. |
| S11 | Boa Hancock — [Mero Mero no Mi](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351931845633245286.json>) (base publicada) | 1 | O+[N(4)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351931845633245286.json>) | 0 | daño; curación; fury; limpieza/dispel; stats | Auditar cobertura restante (1 efectos ≠ skill completa). |
| S12 | Miko Shion — [Seal of the Miko](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351932159199547463.json>) (base publicada) | 0 | O+[N(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351932159199547463.json>) | 1; A | daño; fury; limpieza/dispel; stats | Traducir CC conocido. |
| S13 | Armored Jiraiya — [Summoning: Toad Shop](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351932391379439738.json>) (base publicada) | 1 | O+[N(12)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351932391379439738.json>) | 1; A | daño; Pierce; fury; stats; DoT | Añadir CC: los efectos actuales cubren otras acciones. Intake: U2020-01 |
| S14 | Shizuka — [Deep Crimson Dance](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351932709391437925.json>) (base publicada) | 0 | O+[N(16)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351932709391437925.json>) | 4; B | daño; 2º golpe; fury; reduce fury; stats | Traducir parte conocida; Q2. Intake: U2020-03 |
| S15 | Mitsuki — [Sage Art: Great Snake](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351932901050159244.json>) (base publicada) | 2 | O+[N(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351932901050159244.json>) | 2; A | daño; fury; stats; Weakened | Añadir CC: los efectos actuales cubren otras acciones. |
| S16 | Kimono Kurenai — [Magic Bondage Kill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351933290550136873.json>) (base publicada) | 0 | O+[N(19)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351933290550136873.json>) | 5; A/B | daño; curación; fury; stats | Traducir parte conocida; Q2. |
| S17 | 7th hokage & shadow — [Majestic Attire: Susano](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351933791827922944.json>) (Special) | 2 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351933791827922944.json>) | 0 | daño; Pierce; curación; fury; limpieza/dispel; stats | Auditar cobertura restante (2 efectos ≠ skill completa). Intake: U2020-01 |
| S18 | 7th hokage & shadow — [Scorch Release: Halo Hurricane Jet Black Arrow Style Zero](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351933791827922944.json>) (Normal) | 0 | O+[N(4)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351933791827922944.json>) | 0 | daño; curación; fury; limpieza/dispel; stats; Heal Forbid, Fury Shield, Death Seed | Traducir otras acciones si se amplía cobertura. Intake: U2020-01 |
| S19 | Uzumaki Naruko — [Harem Technique](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351933968085418096.json>) (base publicada) | 4 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351933968085418096.json>) | 3; A | daño; fury; stats; Weakened | Añadir CC: los efectos actuales cubren otras acciones. |
| S20 | Uchiha Mikoto — [Magic Mirror](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351934881961082971.json>) (base publicada) | 1 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351934881961082971.json>) | 2; A | daño; Pierce; curación; fury; stats | Añadir CC: los efectos actuales cubren otras acciones. |
| S21 | Yugao Uzuki — [Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351935068695826466.json>) (base publicada) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351935068695826466.json>) | 1; A | daño; fury; limpieza/dispel; stats; Shatter Storm, Weakened | Traducir CC conocido. |
| S22 | Gekko Hayate — [Secret Sword: Moonlight](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351935266020917358.json>) (base publicada) | 0 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351935266020917358.json>) | 0 | daño; 2º golpe; fury; limpieza/dispel; DoT; Super Dodge, Upwind | Traducir otras acciones si se amplía cobertura. |
| S23 | Sakon Ukon — [Attack of the Twin Demons](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351935529788379219.json>) (base publicada) | 0 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351935529788379219.json>) | 1; A | daño; fury; stats; Shatter Storm | Traducir CC conocido; resolver AW1. |
| S24 | Jiongu Kakuzu — [Jiongu Kimen no Baku](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351935954864046214.json>) (base publicada) | 0 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351935954864046214.json>) | 0 | daño; fury; limpieza/dispel; stats; DoT; Weakened | Traducir otras acciones si se amplía cobertura. |
| S25 | Daiguren Toshiro — [Sennen Hyoro](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351936227234025584.json>) (base publicada) | 1 | O+[N(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351936227234025584.json>) | 1; A | daño; Pierce; fury; stats; CC-free | Añadir CC: los efectos actuales cubren otras acciones. |
| S26 | Hotaru — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351936885945012224.json>) (Normal) | 0 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351936885945012224.json>) | 2; B/C | daño; limpieza/dispel; stats; DoT | Traducir parte conocida; Q1, Q3. |
| S27 | Hotaru — [Special Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351936885945012224.json>) (Special) | 0 | O+[N(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351936885945012224.json>) | 0 | daño; curación; fury; stats; DoT; Painful Will | Traducir otras acciones si se amplía cobertura. |
| S28 | Christmas Mito — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351937620304728124.json>) (Normal) | 0 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351937620304728124.json>) | 2; A/B | daño; curación; limpieza/dispel; Upwind, CC-free | Traducir parte conocida; Q1. |
| S29 | Christmas Mito — [Special Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351937620304728124.json>) (Special) | 0 | O+[N(2)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351937620304728124.json>) | 0 | daño; limpieza/dispel; Shatter Storm | Traducir otras acciones si se amplía cobertura. |
| S30 | Reanimated Hidan — [Jujutsu: Shiji Hyketsu](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351937905966448660.json>) (base publicada) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351937905966448660.json>) | 2; A | daño; fury; stats; DoT; Painful Will | Traducir CC conocido. |
| S31 | Urashiki Ōtsutsuki — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351938243528232992.json>) (Normal) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351938243528232992.json>) | 1; A | daño; 2º golpe; limpieza/dispel; stats; Weakened | Traducir CC conocido. |
| S32 | Urashiki Ōtsutsuki — [Special Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351938243528232992.json>) (Special) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351938243528232992.json>) | 2; A | daño; stats | Traducir CC conocido. |
| S33 | Pain Animal Path — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351939089397710938.json>) (Normal) | 2 | O+[N(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351939089397710938.json>) | 4; B | daño; Pierce; curación; limpieza/dispel; DoT; Bond, Wind Escape, Weakened, Upwind | Añadir CC: los efectos actuales cubren otras acciones; Q1. |
| S34 | Pain Animal Path — [Special Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351939089397710938.json>) (Special) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351939089397710938.json>) | 0 | daño; limpieza/dispel; stats; Painful Will, Super Dodge | Traducir otras acciones si se amplía cobertura. |
| S35 | Reanimated Hanzo — [Sanshoyu Bifu](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351939429043798128.json>) (base publicada) | 0 | O+[N(3)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351939429043798128.json>) | 0 | daño; curación; fury; limpieza/dispel; DoT; Painful Will, Corrosion, Pyroblast | Traducir otras acciones si se amplía cobertura. |
| S36 | Uzumaki Boruto — [Ultra-Big Ball Rasengan](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351939668798734396.json>) (base publicada) | 0 | O+[E(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351939668798734396.json>) | 1; B | daño; fury; stats; Weakened, Super Dodge, CC-free | Traducir parte conocida; Q1, Q5. |
| S37 | 5-tail Han — [Five-Mountain Jump](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351940010458218598.json>) (base publicada) | 1 | O+[E(9)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351940010458218598.json>) | 0 | daño; Pierce; curación; fury; limpieza/dispel; Superarmor, Bond, Weakened | Auditar cobertura restante (1 efectos ≠ skill completa). Intake: R2023-03, R2023-11 |
| S38 | Warrior Sakura — [Sakura·Storm](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351940289958383636.json>) (base publicada) | 0 | O+[E(7)+J(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351940289958383636.json>) | 1; B | daño; 2º golpe; fury; Bond, Position Interchange, Super Dodge, Upwind | Traducir parte conocida; Q1. |
| S39 | Kashin Koji — [Spiritual Communication: Fire of Flame Mountain](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351940546137948191.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351940546137948191.json>) | 1; B | daño; fury; limpieza/dispel; stats; Superarmor, Position Interchange | Traducir parte conocida; Q1. |
| S40 | Warlord Sakura — [Sakura Illusion-Slash](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351940933733715979.json>) (base publicada) | 0 | O+[N(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351940933733715979.json>) | 2; A | daño; fury; limpieza/dispel; stats; Shatter Storm | Traducir CC conocido. |
| S41 | 6th Mizukage Chojuro — [Hiramekarei Twinsword](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351941695708594207.json>) (base publicada) | 1 | O+[N(14)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351941695708594207.json>) | 2; A/B | daño; Pierce; fury; stats; Position Interchange | Añadir CC: los efectos actuales cubren otras acciones; Q1, Q5. Intake: U2020-01, U2020-03 |
| S42 | Hades — [Sword of Hell](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351941918854090752.json>) (Normal) | 1 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351941918854090752.json>) | 1; B | daño; Pierce; curación; limpieza/dispel; Weakened, Upwind | Añadir CC: los efectos actuales cubren otras acciones; Q1, Q5. Intake: U2020-01, U2020-03 |
| S43 | Hades — [Great Eclipse of the Sun](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351941918854090752.json>) (Special) | 0 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351941918854090752.json>) | 1; B | daño; 2º golpe; fury; limpieza/dispel; Shatter Storm, Super Dodge | Traducir parte conocida; Q1, Q5. Intake: U2020-01, U2020-03 |
| S44 | Kawaki — [[Skill]](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351942057715044382.json>) (base publicada) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351942057715044382.json>) | 0 | daño; fury; Bond, Fury Shield, Position Interchange, Upwind | Traducir otras acciones si se amplía cobertura. |
| S45 | Cyber Naruto — [Heavy Magnetic · Anti-Spiral Jade](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351942793500819516.json>) (base publicada) | 0 | O+[E(10)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351942793500819516.json>) | 0 | daño; 2º golpe; curación; fury; limpieza/dispel; Superarmor, Weakened, Super Dodge, Upwind | Traducir otras acciones si se amplía cobertura. |
| S46 | Uzumaki Kushina (Summer) — [Love Pan](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351943094152597567.json>) (Normal) | 0 | O+[E(11)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351943094152597567.json>) | 1; B | daño; curación; fury; limpieza/dispel; Weakened, Forbid Fury, Upwind | Traducir parte conocida; Q1. Intake: R2023-03 |
| S47 | Uzumaki Kushina (Summer) — [Five Elements Refall](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351943094152597567.json>) (Special) | 0 | O+[E(12)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351943094152597567.json>) | 1; A | daño; curación; fury; limpieza/dispel; Superarmor, Painful Will, Wind Escape, Fury Shield | Traducir CC conocido. Intake: R2023-03 |
| S48 | Hashirama-Madara — [Immortal Technique: Susanoo Senju Fall](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351943486869344297.json>) (base publicada) | 1 | O+[E(12)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351943486869344297.json>) | 2; A | daño; Pierce; curación; fury; stats; Pyroblast, Position Interchange, Super Dodge, Heal Reduction | Añadir CC: los efectos actuales cubren otras acciones. Intake: R2023-03 |
| S49 | Human Path Pain — [Absorption Soul·Impale](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351944401437462682.json>) (base publicada) | 0 | O+[E(10)+J(9)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351944401437462682.json>) | 0 | daño; curación; fury; limpieza/dispel; stats; Superarmor, Bond, Wind Escape, Upwind | Traducir otras acciones si se amplía cobertura. |
| S50 | Reanimated Deidara — [C2 Dragon](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351944766249500713.json>) (base publicada) | 1 | O+[E(9)+J(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351944766249500713.json>) | 0 | daño; Pierce; curación; fury; limpieza/dispel; Shatter Storm, Super Dodge, Upwind | Auditar cobertura restante (1 efectos ≠ skill completa). |
| S51 | Kusanagi Kyo — [Orochanagi](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351945358875557960.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351945358875557960.json>) | 0 | daño; curación; fury; limpieza/dispel; Superarmor, Bond, Chaotic Storm | Traducir otras acciones si se amplía cobertura. |
| S52 | Hayate&Yugao — [Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351945614606205018.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351945614606205018.json>) | 0 | daño; curación; fury; limpieza/dispel; Shatter Storm, Upwind, Chaotic Storm | Traducir otras acciones si se amplía cobertura. |
| S53 | 7-tail Fuu — [Scale Powder Burst](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351945792109412412.json>) (base publicada) | 0 | O+[E(9)+J(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351945792109412412.json>) | 0 | daño; curación; fury; limpieza/dispel; Shatter Storm, Painful Will, Bond, Upwind | Traducir otras acciones si se amplía cobertura. |
| S54 | Hyakki Sasori — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351946562183364729.json>) (Normal) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351946562183364729.json>) | 1; A | daño; curación; limpieza/dispel; stats; Shatter Storm, Void, Soul Imprisonment | Traducir CC conocido; no contar Void/Soul Imprisonment como CC; usar corrección M10. Intake: U2020-03 |
| S55 | Hyakki Sasori — [Special Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351946562183364729.json>) (Special) | 2 | O+[N(4)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351946562183364729.json>) | 1; A | daño; limpieza/dispel; stats; DoT; Fury Shield | Añadir CC: los efectos actuales cubren otras acciones. Intake: U2020-03 |
| S56 | Kurotsuchi — [Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351946726608736328.json>) (base publicada) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351946726608736328.json>) | 4; B | daño; fury; limpieza/dispel; stats; Weakened | Traducir parte conocida; Q2. |
| S57 | Utakata — [Shabondama](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351946999146217552.json>) (base publicada) | 1 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351946999146217552.json>) | 1; B | daño; Pierce; fury; stats; DoT; Upwind | Añadir CC: los efectos actuales cubren otras acciones; Q1, Q5. Intake: U2020-01 |
| S58 | Terumi Mei — [Water Release: Water Dragon](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351947244949078026.json>) (base publicada) | 1 | O+[N(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351947244949078026.json>) | 3; B/C | daño; 2º golpe; Pierce; curación; fury; stats; Weakened | Añadir CC: los efectos actuales cubren otras acciones; Q1, Q4. Intake: U2020-01 |
| S59 | Baryon Naruto — [Ultra-Big Ball Rasengan](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351947392764743731.json>) (base publicada) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351947392764743731.json>) | 3; A | daño; curación; fury; limpieza/dispel; Weakened, Pyroblast | Traducir CC conocido. |
| S60 | Snow Sakura — [Cherry Blossom Array](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351947548633333840.json>) (base publicada) | 0 | O+[N(5)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351947548633333840.json>) | 1; A | daño; fury; limpieza/dispel; Shatter Storm, Corrosion, CC-free | Traducir CC conocido. |
| S61 | Hyūga Neji — [Dharma Power Sealing Technique](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351947773494296671.json>) (base publicada) | 0 | O+[E(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351947773494296671.json>) | 2; A | daño; fury; limpieza/dispel; Superarmor, Bond, Pyroblast | Traducir CC conocido. |
| S62 | Uzumaki Menma — [Great Spiralling Ring](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351948016864722954.json>) (base publicada) | 0 | O+[E(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351948016864722954.json>) | 2; A/B | daño; fury; stats; Shatter Storm, Bond | Traducir parte conocida; Q1. |
| S63 | Summer Pain — [Wild Water Wave](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351948300554735719.json>) (base publicada) | 0 | O+[E(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351948300554735719.json>) | 1; A | daño; curación; fury; limpieza/dispel; Corrosion, Heal Forbid, Weakened | Traducir CC conocido. |
| S64 | Kyūbi Minato — [Flying Thunder God Mutually Instantaneous Revolving Technique](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351949231635693700.json>) (base publicada) | 0 | O+[E(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351949231635693700.json>) | 0 | daño; fury; limpieza/dispel; Shatter Storm, Corrosion, Super Dodge, Upwind | Traducir otras acciones si se amplía cobertura. Intake: R2023-03 |
| S65 | Orochimaru from Boruto — [Naga's Curse](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351950523980316724.json>) (base publicada) | 0 | O+[E(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351950523980316724.json>) | 4; A/B | daño; fury; limpieza/dispel; Wind Escape, Pyroblast | Traducir parte conocida; Q1, Q5. |
| S66 | Uchiha Hikari — [Unlimited Engraving Tsukuyomi](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351950795557568573.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351950795557568573.json>) | 1; A | daño; fury; limpieza/dispel; Superarmor, Bond, Corrosion | Traducir CC conocido. |
| S67 | Ōtsutsuki Isshiki — [Big Box Sky](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351951647026319371.json>) (base publicada) | 0 | O+[E(11)+J(10)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351951647026319371.json>) | 0 | daño; fury; limpieza/dispel; Shatter Storm, Corrosion, Upwind | Traducir otras acciones si se amplía cobertura. |
| S68 | Indra&Ashura — [Sage Art: Susanoo Dashing Wind Slash](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351952318282731550.json>) (base publicada) | 0 | O+[E(7)+J(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351952318282731550.json>) | 2; A | daño; fury; limpieza/dispel; Corrosion, Pyroblast | Traducir CC conocido. |
| S69 | Hinata the Last — [Eight Trigrams Twin Lion Surging Shot](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351952803161047125.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351952803161047125.json>) | 0 | daño; fury; limpieza/dispel; Shatter Storm, Super Dodge, Chaotic Storm | Traducir otras acciones si se amplía cobertura. |
| S70 | Susano Itachi&Sasuke — [Susanoo: Sojin Rairin](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351953128878112869.json>) (base publicada) | 0 | O+[E(10)+J(9)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351953128878112869.json>) | 0 | daño; fury; limpieza/dispel; stats; Painful Will, Bond, Chaotic Storm | Traducir otras acciones si se amplía cobertura. |
| S71 | Mitarashi Anko — [Fierce Snake Ravage](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351953362115100805.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351953362115100805.json>) | 2; A | daño; fury; limpieza/dispel; stats; Pyroblast, Upwind | Traducir CC conocido. |
| S72 | Uchiha Sarada — [Thuderbolt](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351953526049472674.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351953526049472674.json>) | 1; A | daño; fury; limpieza/dispel; Superarmor, Corrosion, Chaotic Storm | Traducir CC conocido. |
| S73 | Legend Madara — [Susano Divine Dharma Realm](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1363867265832980490.json>) (base publicada) | 0 | O+[E(9)+J(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1363867265832980490.json>) | 0 | daño; fury; limpieza/dispel; Shatter Storm, Superarmor, Bond, Corrosion, Upwind | Traducir otras acciones si se amplía cobertura. Intake: R2023-11 |
| S74 | Awakened Mitsuki — [Great Serpent Biting Explosion](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1373338905251938404.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1373338905251938404.json>) | 0 | daño; fury; limpieza/dispel; stats; Painful Will, Wind Escape, Dispirited | Traducir otras acciones si se amplía cobertura. |
| S75 | Hiruko Sasori — [Prosthetic Arm Senbon](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1383018124906860677.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1383018124906860677.json>) | 0 | daño; curación; fury; limpieza/dispel; Superarmor, Wind Escape, Corrosion | Traducir otras acciones si se amplía cobertura. |
| S76 | Hokage Candidate Danzo — [Izanagi](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1394654274012840076.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1394654274012840076.json>) | 0 | daño; curación; fury; limpieza/dispel; Superarmor, Heal Forbid, Pyroblast | Traducir otras acciones si se amplía cobertura. |
| S77 | Sai (Errant Knight) — [Skill: Choshin Giga](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1407337625219764324.json>) (base publicada) | 0 | O+[E(7)+J(6)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1407337625219764324.json>) | 0 | daño; curación; fury; limpieza/dispel; Bond, Chaotic Storm | Traducir otras acciones si se amplía cobertura. |
| S78 | Karin (Guyver) — [Railgun](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1416489052500136048.json>) (base publicada) | 0 | O+[E(10)+J(9)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1416489052500136048.json>) | 0 | daño; 2º golpe; curación; fury; limpieza/dispel; Superarmor, Upwind, Dispirited, Acceleration | Traducir otras acciones si se amplía cobertura. Intake: U2020-01 |
| S79 | Awakened Kawaki — [Chakra Stick](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1428447856230006797.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1428447856230006797.json>) | 0 | daño; curación; fury; limpieza/dispel; Corrosion, Pyroblast, Chaotic Storm | Traducir otras acciones si se amplía cobertura. |
| S80 | Xmas Temari — [Ice Dragon Tornado](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1450502498853851228.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1450502498853851228.json>) | 1; A | daño; fury; limpieza/dispel; stats; Superarmor, Armor Break | Traducir CC conocido. Intake: U2020-01 |
| S81 | Shikamaru Nara — [Shadow Fang](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1459202198096580812.json>) (base publicada) | 0 | O+[E(9)+J(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1459202198096580812.json>) | 2; A | daño; fury; limpieza/dispel; stats; Crit Resistance Reduction, Pyroblast | Traducir CC conocido. |
| S82 | Might Gai (Gate of Death) — [Evening Elephant](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1469306520519970848.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1469306520519970848.json>) | 0 | daño; curación; fury; limpieza/dispel; Shatter Storm, Crit Resistance Reduction, Fury Shield | Traducir otras acciones si se amplía cobertura. |
| S83 | Uchiha Madara (Moon's Eye) — [Truth-Seeking Pierce](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1481677300767658074.json>) (base publicada) | 0 | O+[E(8)+J(7)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1481677300767658074.json>) | 0 | daño; fury; limpieza/dispel; stats; Shatter Storm, Superarmor, Dispirited | Traducir otras acciones si se amplía cobertura. |
| S84 | Kakashi (Kamui) — [Susanoo: Kamui Strike](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1494300025134518292.json>) (base publicada) | 0 | O+[E(9)+J(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1494300025134518292.json>) | 0 | daño; 2º golpe; curación; fury; limpieza/dispel; Armor Break, Corrosion, Super Defense | Traducir otras acciones si se amplía cobertura. |
| S85 | Naruto (6-tails mode) — [Tailed Beast Bomb](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1503359563213050017.json>) (base publicada) | 0 | O+[E(9)+J(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1503359563213050017.json>) | 0 | daño; curación; fury; limpieza/dispel; stats; Corrosion, Chaotic Storm, Strong | Traducir otras acciones si se amplía cobertura. Intake: U2020-01 |
| S86 | Hinata (Soccer Star) — [Skill: Eight Trigrams: Rift](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1514521991972126761.json>) (base publicada) | 0 | O+[E(9)+J(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1514521991972126761.json>) | 0 | daño; 2º golpe; curación; fury; limpieza/dispel; Corrosion, Pyroblast, Strong | Traducir otras acciones si se amplía cobertura. Intake: R2023-11 |
| S87 | Tsunade-Sakura (Summer) — [Byakugo: Beach Spike](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1526990927174832210.json>) (base publicada) | 0 | O+[E(11)+J(10)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1526990927174832210.json>) | 0 | daño; 2º golpe; curación; fury; limpieza/dispel; Shatter Storm, Superarmor, Crit Resistance Reduction, Heal Forbid, Fury Shield | Traducir otras acciones si se amplía cobertura. Intake: U2020-01 |
| S88 | Orochimaru (Akatsuki) — [Summoning: Manda](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1535242673688944792.json>) (base publicada) | 0 | O+[E(10)+J(9)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1535242673688944792.json>) | 2; A/B | daño; curación; fury; limpieza/dispel; stats; Armor Break, Heal Forbid, Pyroblast | Traducir parte conocida; Q1. Intake: U2020-01 |
| S89 | Sasuke (Taka) — [Susanoo Arrow](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1546481101789208637.json>) (base publicada) | 1 | O+[E(9)+J(8)](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1546481101789208637.json>) | 1; B | daño; Pierce; curación; fury; limpieza/dispel; Armor Break, Heal Reduction | Añadir CC: los efectos actuales cubren otras acciones; Q1. |

La columna «base publicada» no presume que exista una Normal Skill publicada aparte. En las skills sin CC, «traducir otras acciones» no forma parte de una implementación autorizada ahora: indica el trabajo pendiente de cobertura general. No es necesario estructurar todo el daño/fury para reconocer sus aplicaciones CC, pero sí mantenerlos separados de los nuevos efectos.

## 10. Inventario de las 93 aplicaciones de CC

Todas las aplicaciones están en la habilidad base publicada; ninguna procede de una cláusula nueva de despertar de skill. Sakon AW1 conserva el Seal base y añade otras acciones, no otro CC. Roshi aplica Petrochemical en su **Normal**, no en su Special. Los demás casos Normal/Special se identifican en la sección 9.

**Columnas y reglas comunes:**
- Tasa = base documentada antes de Control Rate/Resistance, nunca probabilidad final. «?» = no publicada.
- Selector: ALL = grupo enemigo completo de la cláusula sin filtro; roles/género/naturaleza restringen ese grupo. R1/R2 = uno/dos enemigos aleatorios; MAX/MIN HP = uno por HP actual absoluto. Para Terumi se mantiene «enemigos ?» por cambio de selector frente al golpe principal.
- La cláusula de CC tiene su selector propio. No heredar automáticamente el destinatario del daño. ALL se conserva de la descripción de grupo/interpretación aceptada; Anko/Indra/Orochimaru tienen además aclaración explícita y Shikamaru «all» literal.
- I = se intenta junto a los otros CC no alternativos; comprobaciones independientes por objetivo/estado según K05. «Junto» no afirma ejecución exactamente simultánea en el motor de turnos.
- OR1/OR2 = rama exclusiva 50/50 por activación del par correspondiente. Su tasa CC posterior es la de la columna, no 50% ni tasa×peso.
- ALL3 = excepción confirmada de Orochimaru: tres intentos, sin OR.
- Fuentes: O = texto de la sección 11; N/E/J = evidencia enlazada en sección 9; K05/K27/C* = reglas de sección 4.
- Certeza alta en A = fiel en el registro nominal, sin certificar desempates, orden fino, counters del meta ni probabilidad final. B/C indica lo que queda UNKNOWN, sin invalidar lo conocido.
- Limpieza y efecto mecánico de cada identidad son los de la sección 5. No repetirlos 93 veces evita divergencias entre filas.
- Extra Charm: solo Toshiro/Hotaru/Warlord publican aquí FD y DR +220/+160/+120. En los otros no se inventan coeficientes adicionales.

| App | Skill / versión | Identidad | Base | Selector enemigo | Rondas | Activación / relación | Clase y fuente |
|---|---|---|---:|---|---:|---|---|
| CC01 | S01 | `status:seal` | 90 | ALL | 2 | Skill/Special publicada; I; acción ya existente | **A**; O+E+K05 |
| CC02 | S01 | `status:freeze` | 90 | ALL | 2 | Skill/Special publicada; I; acción ya existente | **A**; O+E+K05 |
| CC03 | S01 | `status:poisonous_wind` | ? | RANDOM 1 | 2 | Skill/Special publicada; Q1; acción ya existente | **B**; O+E+K05 |
| CC04 | S05 | `status:chaos`* | 100 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC05 | S05 | `status:silence`* | 100 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC06 | S05 | `status:blind` | 100 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC07 | S06 | `status:wind_bound` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC08 | S07 | `status:seal` | 80 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC09 | S08 Normal (entrada combinada) | `status:petrochemical`* | 100 | ALL Supporter | 2 | Normal; variante Normal; K26 | **A**; O+N+K05 |
| CC10 | S09 | `status:chaos`* | 100 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC11 | S09 | `status:blind` | 80 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC12 | S12 | `status:wind_bound` | 100 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC13 | S13 | `status:collapse`* | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC14 | S14 | `status:blind` | 100 | ALL Male | 2 | Skill/Special publicada; OR1 Q2; K27 | **B**; O+N+K05 |
| CC15 | S14 | `status:imprison` | 100 | ALL Male | 2 | Skill/Special publicada; OR1 Q2; K27 | **B**; O+N+K05 |
| CC16 | S14 | `status:expel`* | 100 | ALL Male | 2 | Skill/Special publicada; OR2 Q2; K27 | **B**; O+N+K05 |
| CC17 | S14 | `status:paralysis`* | 100 | ALL Male | 2 | Skill/Special publicada; OR2 Q2; K27 | **B**; O+N+K05 |
| CC18 | S15 | `status:wind_bound` | 80 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC19 | S15 | `status:paralysis`* | 80 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC20 | S16 | `status:collapse`* | 80 | ALL | 2 | Skill/Special publicada; OR1 Q2; K27 | **B**; O+N+K05 |
| CC21 | S16 | `status:stun`* | 80 | ALL | 2 | Skill/Special publicada; OR1 Q2; K27 | **B**; O+N+K05 |
| CC22 | S16 | `status:imprison` | 90 | ALL | 2 | Skill/Special publicada; OR2 Q2; K27 | **B**; O+N+K05 |
| CC23 | S16 | `status:blind` | 90 | ALL | 2 | Skill/Special publicada; OR2 Q2; K27 | **B**; O+N+K05 |
| CC24 | S16 | `status:seal` | 100 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC25 | S19 | `status:petrification`* | 90 | ALL Female | 2 | Skill/Special publicada; OR1; K27 | **A**; O+N+K05 |
| CC26 | S19 | `status:stun`* | 90 | ALL Female | 2 | Skill/Special publicada; OR1; K27 | **A**; O+N+K05 |
| CC27 | S19 | `status:chaos`* | 110 | ALL Male | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC28 | S20 | `status:seal` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC29 | S20 | `status:chaos`* | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC30 | S21 | `status:expel`* | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC31 | S23 | `status:seal` | 100 | ALL Fire ∪ Wind | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC32 | S25 | `status:charm` | 95 | ALL | 2 | Skill/Special publicada; I +FD/DR220 | **A**; O+N+K05 |
| CC33 | S26 Normal | `status:charm` | ? | RANDOM 1 | 2 | Normal; Q1 Q3 +FD/DR160 | **B**; O+N+K05 |
| CC34 | S26 Normal | `status:charm` | 35 | otro enemigo; pool/dependencia ? | 2 | Normal; Q3 +FD/DR160 | **C**; O+N+K05 |
| CC35 | S28 Normal | `status:imprison` | ? | RANDOM 1 | 2 | Normal; Q1 | **B**; O+N+K05 |
| CC36 | S28 Normal | `status:chaos`* | 110 | Vanguard | 2 | Normal; I | **A**; O+N+K05 |
| CC37 | S30 | `status:chaos`* | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC38 | S30 | `status:petrification`* | 100 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC39 | S31 Normal | `status:poisonous_wind` | 95 | RANDOM 1 | 2 | Normal; I | **A**; O+N+K05 |
| CC40 | S32 Special | `status:curse`* | 100 | ALL | 3 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC41 | S32 Special | `status:acupoint`* | 100 | ALL | 3 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC42 | S33 Normal | `status:seal` | ? | ALL Earth | 2 | Normal; Q1 | **B**; O+N+K05 |
| CC43 | S33 Normal | `status:wind_bound` | ? | ALL Fire | 2 | Normal; Q1 | **B**; O+N+K05 |
| CC44 | S33 Normal | `status:freeze` | ? | ALL Wind | 2 | Normal; Q1 | **B**; O+N+K05 |
| CC45 | S33 Normal | `status:blind` | ? | ALL Thunder ∪ Water ∪ NONE | 2 | Normal; Q1 | **B**; O+N+K05 |
| CC46 | S36 | `status:wind_bound` | ? | HIGHEST CURRENT_HP 1 | 2 | Skill/Special publicada; Q1 Q5 | **B**; O+E+K05 |
| CC47 | S38 | `status:poisonous_wind` | ? | RANDOM 1 | 2 | Skill/Special publicada; Q1 | **B**; O+E+J+K05 |
| CC48 | S39 | `status:poisonous_wind` | ? | RANDOM 1 | 2 | Skill/Special publicada; Q1 | **B**; O+E+J+K05 |
| CC49 | S40 | `status:chaos`* | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC50 | S40 | `status:charm` | 100 | ALL Assaulter | 2 | Skill/Special publicada; I +FD/DR120 | **A**; O+N+K05 |
| CC51 | S41 | `status:freeze` | ? | HIGHEST CURRENT_HP 1 | 2 | Skill/Special publicada; Q1 Q5 | **B**; O+N+K05 |
| CC52 | S41 | `status:blind` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC53 | S42 Normal | `status:imprison` | ? | LOWEST CURRENT_HP 1 | 2 | Normal; Q1 Q5 | **B**; O+N+K05 |
| CC54 | S43 Special | `status:blind` | ? | LOWEST CURRENT_HP 1 | 2 | Skill/Special publicada; Q1 Q5 | **B**; O+N+K05 |
| CC55 | S46 Normal | `status:seal` | ? | RANDOM 1 | 2 | Normal; Q1 | **B**; O+E+K05 |
| CC56 | S47 Special | `status:charm` | 90 | RANDOM 2 | 2 | Skill/Special publicada; I | **A**; O+E+K05 |
| CC57 | S48 | `status:imprison` | 80 | ALL | 2 | Skill/Special publicada; DEFAULT2; C2021-13 | **A**; O+E+K05 |
| CC58 | S48 | `status:freeze` | 90 | RANDOM 1 | 2 | Skill/Special publicada; DEFAULT2; C2021-13 | **A**; O+E+K05 |
| CC59 | S54 Normal | `status:wind_bound` | 90 | ALL | 2 | Normal; I | **A**; O+N+K05 |
| CC60 | S55 Special | `status:imprison` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC61 | S56 | `status:imprison` | 90 | ALL | 2 | Skill/Special publicada; OR1 Q2; K27 | **B**; O+N+K05 |
| CC62 | S56 | `status:freeze` | 90 | ALL | 2 | Skill/Special publicada; OR1 Q2; K27 | **B**; O+N+K05 |
| CC63 | S56 | `status:petrification`* | 90 | ALL | 2 | Skill/Special publicada; OR2 Q2; K27 | **B**; O+N+K05 |
| CC64 | S56 | `status:collapse`* | 90 | ALL | 2 | Skill/Special publicada; OR2 Q2; K27 | **B**; O+N+K05 |
| CC65 | S57 | `status:poisonous_wind` | ? | LOWEST CURRENT_HP 1 | 2 | Skill/Special publicada; Q1 Q5 | **B**; O+N+K05 |
| CC66 | S58 | `status:charm` | ? | RANDOM 1 | 2 | Skill/Special publicada; Q1 | **B**; O+N+K05 |
| CC67 | S58 | `status:freeze` | 90 | enemigos; selector ? | 2 | Skill/Special publicada; OR1 Q4; K27 | **C**; O+N+K05 |
| CC68 | S58 | `status:imprison` | 90 | enemigos; selector ? | 2 | Skill/Special publicada; OR1 Q4; K27 | **C**; O+N+K05 |
| CC69 | S59 | `status:wind_bound` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC70 | S59 | `status:imprison` | 90 | ALL | 2 | Skill/Special publicada; OR1; K27 | **A**; O+N+K05 |
| CC71 | S59 | `status:seal` | 90 | ALL | 2 | Skill/Special publicada; OR1; K27 | **A**; O+N+K05 |
| CC72 | S60 | `status:charm` | 150 | RANDOM 1 | 2 | Skill/Special publicada; I | **A**; O+N+K05 |
| CC73 | S61 | `status:chaos`* | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+E+K05 |
| CC74 | S61 | `status:seal` | 90 | RANDOM 2 | 2 | Skill/Special publicada; I | **A**; O+E+K05 |
| CC75 | S62 | `status:imprison` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+E+K05 |
| CC76 | S62 | `status:poisonous_wind` | ? | RANDOM 1 | 2 | Skill/Special publicada; Q1 | **B**; O+E+K05 |
| CC77 | S63 | `status:freeze` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+E+K05 |
| CC78 | S65 | `status:wind_bound` | 90 | ALL | 2 | Skill/Special publicada; ALL3; C2023-R09 | **A**; O+E+K05 |
| CC79 | S65 | `status:curse_fixation` | 90 | ALL | 2 | Skill/Special publicada; ALL3; C2023-R09 | **A**; O+E+K05 |
| CC80 | S65 | `status:seal` | 90 | ALL | 2 | Skill/Special publicada; ALL3; C2023-R09 | **A**; O+E+K05 |
| CC81 | S65 | `status:poisonous_wind` | ? | LOWEST CURRENT_HP 1 | 2 | Skill/Special publicada; Q1 Q5 | **B**; O+E+K05 |
| CC82 | S66 | `status:curse_fixation` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+E+J+K05 |
| CC83 | S68 | `status:curse_fixation` | 90 | ALL | 2 | Skill/Special publicada; I; C2024-R2024-07 | **A**; O+E+J+K05 |
| CC84 | S68 | `status:freeze` | 90 | ALL | 2 | Skill/Special publicada; I; C2024-R2024-07 | **A**; O+E+J+K05 |
| CC85 | S71 | `status:curse_fixation` | 90 | ALL | 2 | Skill/Special publicada; I; C2024-R2024-07 | **A**; O+E+J+K05 |
| CC86 | S71 | `status:imprison` | 90 | ALL | 2 | Skill/Special publicada; I; C2024-R2024-07 | **A**; O+E+J+K05 |
| CC87 | S72 | `status:curse_fixation` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+E+J+K05 |
| CC88 | S80 | `status:curse_fixation` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+E+J+K05 |
| CC89 | S81 | `status:curse_fixation` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+E+J+K05 |
| CC90 | S81 | `status:wind_bound` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+E+J+K05 |
| CC91 | S88 | `status:charm` | ? | RANDOM 1 | 2 | Skill/Special publicada; Q1 | **B**; O+E+J+K05 |
| CC92 | S88 | `status:curse_fixation` | 90 | ALL | 2 | Skill/Special publicada; I | **A**; O+E+J+K05 |
| CC93 | S89 | `status:seal` | ? | Vanguard | 2 | Skill/Special publicada; Q1 | **B**; O+E+J+K05 |

\* ID propuesto para un estado conocido que todavía falta en el registro. No es un ID existente que se pueda usar hoy sin modificar el catálogo.

**Condiciones de activación:** los filtros de sexo/rol/naturaleza de la tabla pertenecen al destinatario. No encontré otro requisito específico de HP/Fury del aplicador en las cláusulas CC de estas skills, aparte de elegir Normal/Special conforme a K26. No se convierte esa ausencia de cláusula en una garantía contra inmunidades/protecciones. Ninguna fila presupone «aplicar solo si hizo daño» ni «reseleccionar si el random es inmune».

Para las 12 filas B con Q2, estados, tasas, duración y cada rama son ciertos; falta la relación **entre** pares. Para las 20 B con Q1, el propio intento y el destinatario/duración son ciertos pero su tasa es desconocida; seis además tienen Q5. En las tres C no se puede completar el selector/dependencia esencial sin Q3/Q4. Un futuro formato puede almacenar de forma documental esos componentes ciertos; eso no autoriza a evaluarlos como completos.

## 11. Fragmentos originales y procedencia por habilidad con CC

Esta sección permite revisar cada fila sin depender de un reconocimiento automático del frontend. Los fragmentos son cláusulas aplicativas literales del original; las definiciones de Charm del pie se registran como explicación de la fuente, no como aplicaciones separadas. Las tasas/duraciones por defecto solo se toman de reglas confirmadas, no se reescribe la fuente.

| Skill | Ninja / habilidad | Cláusula(s) original(es) CC | Evidencia |
|---|---|---|---|
| S01 | Kamado Nezuko — [Bloodghost. Bloodburst](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_kamado_nezuko.json>) | `90% rate to seal and freeze enemies for 2 rounds.`<br>`Makes 1 random enemy enter poisonous wind state for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_kamado_nezuko.json>) |
| S05 | Naraka Path Pain — [King of Hell](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351924134757535806.json>) | `100% rate to chaos, silence, and blind enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351924134757535806.json>) |
| S06 | 1-Tail Gaara — [Sand Funeral](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351924604968501370.json>) | `90% rate to wind bound enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351924604968501370.json>) |
| S07 | Cursed Tayuya — [Final Chapter 9: Chaotic Demon](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351925123506241647.json>) | `80% rate to seal enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351925123506241647.json>) |
| S08 | 4-Tail Roshi — [Mountain of Flower](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351930912606261249.json>) | `Applies Petrochemical state with 100% rate to enemy supporters for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351930912606261249.json>) |
| S09 | Sage Dragon Kabuto — [Senpo White Rage](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351931160669720666.json>) | `100% rate to chaos and 80% rate to blind enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351931160669720666.json>) |
| S12 | Miko Shion — [Seal of the Miko](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351932159199547463.json>) | `100% rate to wind bound enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351932159199547463.json>) |
| S13 | Armored Jiraiya — [Summoning: Toad Shop](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351932391379439738.json>) | `Applies enemies collapse with 90% rate and incinerate with 120% rate for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351932391379439738.json>) |
| S14 | Shizuka — [Deep Crimson Dance](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351932709391437925.json>) | `100% rate to blind or imprison and expel or paralyze enemy male ninjas for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351932709391437925.json>) |
| S15 | Mitsuki — [Sage Art: Great Snake](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351932901050159244.json>) | `80% rate to wind bound and paralyze enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351932901050159244.json>) |
| S16 | Kimono Kurenai — [Magic Bondage Kill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351933290550136873.json>) | `80% rate to collapse or stun enemies for 2 rounds.`<br>`90% rate to imprison or blind enemies for 2 rounds.`<br>`100% rate to seal enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351933290550136873.json>) |
| S19 | Uzumaki Naruko — [Harem Technique](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351933968085418096.json>) | `90% rate to disable or stun female enemies for 2 rounds.`<br>`110% rate to chaos male enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351933968085418096.json>) |
| S20 | Uchiha Mikoto — [Magic Mirror](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351934881961082971.json>) | `90% rate to seal and chaos enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351934881961082971.json>) |
| S21 | Yugao Uzuki — [Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351935068695826466.json>) | `90% rate to expel enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351935068695826466.json>) |
| S23 | Sakon Ukon — [Attack of the Twin Demons](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351935529788379219.json>) | `100% rate to seal fire and wind chakra enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351935529788379219.json>) |
| S25 | Daiguren Toshiro — [Sennen Hyoro](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351936227234025584.json>) | `95% rate to charm all enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351936227234025584.json>) |
| S26 | Hotaru — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351936885945012224.json>) | `Charms 1 random enemy for 2 rounds, and 35% chance to charm another enemy for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351936885945012224.json>) |
| S28 | Christmas Mito — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351937620304728124.json>) | `1 random enemy enters imprison for 2 rounds, and`<br>`110% chance to make enemy vanguard enter chaos for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351937620304728124.json>) |
| S30 | Reanimated Hidan — [Jujutsu: Shiji Hyketsu](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351937905966448660.json>) | `90% rate to chaos and 100% rate to disable enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351937905966448660.json>) |
| S31 | Urashiki Ōtsutsuki — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351938243528232992.json>) | `95% chance to make 1 random enemy enter poisonous wind for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351938243528232992.json>) |
| S32 | Urashiki Ōtsutsuki — [Special Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351938243528232992.json>) | `100% rate to curse and acupuncture enemies for 3 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351938243528232992.json>) |
| S33 | Pain Animal Path — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351939089397710938.json>) | `Earth chakra enemies enter seal and upwind state for 2 rounds, and dispels their buffs.`<br>`Fire chakra enemies are dealt 100% rate physical penetration damage, and enter 120% rate incinerate, wind bound, and decreased control resistance by 30% for 2 rounds.`<br>`Wind chakra enemies are dealt 100% rate strategy penetration damage, and enter freeze, weakened state, and decreased control rate by 30% for 2 rounds.`<br>`Thunder, water, and inactivated chakra enemies enter blind and decreased attack and defenses by 30% for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351939089397710938.json>) |
| S36 | Uzumaki Boruto — [Ultra-Big Ball Rasengan](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351939668798734396.json>) | `Highest hp enemy enters wind bound for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351939668798734396.json>) |
| S38 | Warrior Sakura — [Sakura·Storm](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351940289958383636.json>) | `1 random enemy enters poisonous wind for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351940289958383636.json>) |
| S39 | Kashin Koji — [Spiritual Communication: Fire of Flame Mountain](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351940546137948191.json>) | `1 random enemy enters poisonous wind for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351940546137948191.json>) |
| S40 | Warlord Sakura — [Sakura Illusion-Slash](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351940933733715979.json>) | `90% rate to chaos enemies for 2 rounds.`<br>`100% rate to charm enemy assaulters for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351940933733715979.json>) |
| S41 | 6th Mizukage Chojuro — [Hiramekarei Twinsword](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351941695708594207.json>) | `Freezes the highest hp enemy for 2 rounds.`<br>`90% rate to blind enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351941695708594207.json>) |
| S42 | Hades — [Sword of Hell](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351941918854090752.json>) | `Imprisons the lowest hp enemy for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351941918854090752.json>) |
| S43 | Hades — [Great Eclipse of the Sun](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351941918854090752.json>) | `Blinds the lowest hp enemy for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351941918854090752.json>) |
| S46 | Uzumaki Kushina (Summer) — [Love Pan](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351943094152597567.json>) | `Seals 1 random enemy for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351943094152597567.json>) |
| S47 | Uzumaki Kushina (Summer) — [Five Elements Refall](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351943094152597567.json>) | `90% rate to charm 2 random enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351943094152597567.json>) |
| S48 | Hashirama-Madara — [Immortal Technique: Susanoo Senju Fall](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351943486869344297.json>) | `80% rate to imprison enemies.`<br>`90% rate to freeze 1 random enemy.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351943486869344297.json>) |
| S54 | Hyakki Sasori — [Normal Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351946562183364729.json>) | `90% rate to wind bound enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351946562183364729.json>) |
| S55 | Hyakki Sasori — [Special Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351946562183364729.json>) | `90% rate to imprison enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351946562183364729.json>) |
| S56 | Kurotsuchi — [Skill](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351946726608736328.json>) | `90% rate to imprison or freeze, and petrification or collapse enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351946726608736328.json>) |
| S57 | Utakata — [Shabondama](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351946999146217552.json>) | `The enemy with the lowest hp enters poisonous wind for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351946999146217552.json>) |
| S58 | Terumi Mei — [Water Release: Water Dragon](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351947244949078026.json>) | `Charms a random enemy for 2 rounds, and 90% rate to freeze or imprison enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351947244949078026.json>) |
| S59 | Baryon Naruto — [Ultra-Big Ball Rasengan](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351947392764743731.json>) | `90% rate to wind bound enemies for 2 rounds, and 90% chance to imprison OR seal enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351947392764743731.json>) |
| S60 | Snow Sakura — [Cherry Blossom Array](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351947548633333840.json>) | `150% rate to charm 1 random enemy for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351947548633333840.json>) |
| S61 | Hyūga Neji — [Dharma Power Sealing Technique](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351947773494296671.json>) | `90% rate to chaos enemies for 2 rounds, and 90% rate to seal 2 random enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351947773494296671.json>) |
| S62 | Uzumaki Menma — [Great Spiralling Ring](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351948016864722954.json>) | `90% rate to imprison enemies for 2 rounds,`<br>`1 random enemy enters poisonous wind for 2 rounds,` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351948016864722954.json>) |
| S63 | Summer Pain — [Wild Water Wave](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351948300554735719.json>) | `90% rate to freeze enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351948300554735719.json>) |
| S65 | Orochimaru from Boruto — [Naga's Curse](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351950523980316724.json>) | `90% rate to wind bound, and curse fixation or seal enemies for 2 rounds.`<br>`Makes the lowest hp enemy enter poisonous wind for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351950523980316724.json>) |
| S66 | Uchiha Hikari — [Unlimited Engraving Tsukuyomi](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351950795557568573.json>) | `90% rate to curse fixation enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351950795557568573.json>) |
| S68 | Indra&Ashura — [Sage Art: Susanoo Dashing Wind Slash](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351952318282731550.json>) | `90% rate to curse fixation and freeze enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351952318282731550.json>) |
| S71 | Mitarashi Anko — [Fierce Snake Ravage](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351953362115100805.json>) | `90% rate to curse fixation and imprison enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351953362115100805.json>) |
| S72 | Uchiha Sarada — [Thuderbolt](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1351953526049472674.json>) | `90% rate to curse fixation enemies for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1351953526049472674.json>) |
| S80 | Xmas Temari — [Ice Dragon Tornado](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1450502498853851228.json>) | `90% rate to make all enemies enter curse fixation for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1450502498853851228.json>) |
| S81 | Shikamaru Nara — [Shadow Fang](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1459202198096580812.json>) | `90% rate to make all enemies enter curse fixation and wind bound for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1459202198096580812.json>) |
| S88 | Orochimaru (Akatsuki) — [Summoning: Manda](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1535242673688944792.json>) | `Makes 1 random enemy enter charm state for 2 rounds.`<br>`90% chance to make all enemies enter curse fixation state for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1535242673688944792.json>) |
| S89 | Sasuke (Taka) — [Susanoo Arrow](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/content/ninja_source_1546481101789208637.json>) | `Enemy vanguard enters seal for 2 rounds.` | [evidence](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/intake/package/evidence/ninjas/ninja_source_1546481101789208637.json>) |

## 12. Método y comprobaciones de esta investigación

- Censo de los 81 JSON `ninja_*.json` del paquete; recorrido de sus 89 `skills`, de `normal_attack`, despertares y fuentes. El denominador no cuenta las filas documentales como skills.
- Conteo de efectos reales y acciones `APPLY_STATUS`; revisión de las 22 no vacías para no confundir «hay efectos» con «hay CC».
- Cruce de texto, 43 skills con notas y 46 con extracción; revisión de alias, verbos, pies explicativos, selectores y correcciones aceptadas. Las 31 skills con J son un subconjunto y no otra población que sumar.
- Consulta de reglas/reconciliación local aceptada hasta 2026; exclusión de decisiones provisionales y de snapshots supersedidos. Las notas antiguas se usan con su procedencia.
- Inspección de reconocimiento/DTOs, tipos/schema/validación, importador, resolución por etapa, extracción estratégica y límites de impacto/evaluación.
- Reconciliación de las tablas: 89 entradas únicas, 51 con CC, 93 aplicaciones únicas; 58 A + 32 B + 3 C = 93; 69 uncleansable + 24 cleansable = 93; 36 + 31 = 67 vacías.
- No se han ejecutado regeneradores, instalación de catálogos, tests que escriban snapshots, commits ni cambios de lógica. El informe es una auditoría del estado del workspace observado, que ya tenía cambios ajenos a esta petición.

El siguiente paso es revisar las preguntas y el contrato de representación. Esta investigación no autoriza todavía ninguna implementación de Control en Guided Discovery.
