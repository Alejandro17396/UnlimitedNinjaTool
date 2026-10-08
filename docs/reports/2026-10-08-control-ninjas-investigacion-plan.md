# Control de ninjas: propuesta técnica tras las aclaraciones

Actualización: 9 de octubre de 2026. **Propuesta aprobada; Hito A implementado, integrado, validado y aprobado manualmente. Cierre definitivo y commit autorizados. Hito B pendiente de autorización.**

La implementación, contrato efectivo, cobertura y resultados se describen en [Hito A: capacidades declarativas](2026-10-09-cc-hito-a-implementacion.md). Las 93 aplicaciones pasan a D (estructuradas); no quedan B/C nominales bloqueantes. Las secciones siguientes conservan la propuesta aprobada del 8 de octubre como referencia de diseño, incluidos sus recuentos anteriores a la implementación.

Este documento sustituye la propuesta inicial de este mismo archivo. Usa la [auditoría de 89 habilidades y 93 aplicaciones](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/reports/2026-10-08-auditoria-habilidades-cc.md>) como inventario histórico y las respuestas actuales del usuario como autoridad para cerrar sus dudas. No es otra auditoría general.

**Objetivo:** registrar capacidades declarativas de Control que Rust pueda consultar y que Guided Discovery pueda clasificar en la fase posterior. No ejecutar batallas, tiradas, turnos, Fury, daño, accesorios rivales ni desempates. La autorización posterior permite implementar y cerrar el Hito A completo, incluido su commit; la clasificación del Hito B sigue sin autorizarse.

## 1. Recuento vigente y decisiones cerradas

| Clasificación nominal | Auditoría anterior | Tras las aclaraciones |
|---|---:|---:|
| A: información suficiente para registrar capacidad | 58 | **93** |
| B: falta información para completar el registro nominal | 32 | **0** |
| C: duda esencial bloqueante | 3 | **0** |
| D: registro ya correcto según el contrato nuevo | 0 | **0: contrato aún no implementado** |

A significa información nominal suficiente, no una habilidad ejecutable en un simulador. Los empates UNKNOWN son metadatos no bloqueantes y no degradan a B una capacidad ya identificada. Las 3 acciones CC actuales de Nezuko todavía requieren la migración al contrato propuesto; no se suman otra vez.

Se conservan **81 ninjas, 89 entradas fuente de skill, 51 entradas con CC y 93 aplicaciones nominales**. Los OR cuentan sus alternativas, no estados asegurados por activación.

| Mecanismo / relación | Recuento vigente |
|---|---:|
| Aplicaciones con tasa base explícita | **72** |
| Aplicaciones directas | **21** |
| Mecanismo realmente UNKNOWN en estas 93 | **0** |
| Grupos OR | **9**, en 6 skills |
| Aplicaciones que pertenecen a un OR | **18** |
| Selección de intento adicional mediante proc | **1**: segundo Charm de Hotaru, 35% |
| Aplicaciones rankeadas por HP | **6**, con timing conocido y empate UNKNOWN |
| Identidades semánticas CC utilizadas | **18**; 8 ya registradas, 10 pendientes |
| Aplicaciones no limpiables / limpiables | **69 / 24** |

**Corrección importante del recuento de tasas:** las 20 sin porcentaje son directas por Q1. El segundo Charm de Hotaru también es directo: su 35% selecciona si se realiza el intento. Por tanto, no son 73 aplicaciones con tasa y 20 directas, sino **72 y 21**.

Las tasas >100 se conservan: Chaos de Naruko 110, Chaos de Christmas Mito 110 y Charm de Snow Sakura 150. No se recortan ni se confunden con una probabilidad de proc.

### Registro de decisiones de esta conversación

Estas decisiones deberán pasar a evidencia versionada al implementar; ahora quedan registradas aquí. Los identificadores U-CC-* son propuestas de trazabilidad, no IDs ya instalados.

Su fuente es la aclaración del usuario en esta conversación del 8 de octubre de 2026. Al registrarlas, conservar el texto confirmado y su vínculo a las cláusulas afectadas, sin presentarlas como información publicada por el juego.

| Decisión | Regla confirmada | Alcance |
|---|---|---|
| U-CC-01 / Q1 cerrada | Una cláusula afirmativa de aplicación sin tasa publicada corresponde a intento **DIRECT**. Se elige su target y se impone salvo inmunidad/protección aplicable. No equivale a base 100 ajustable por Control Rate/Resistance. | Los 20 casos Q1, salvo excepción explícita. No convertir frases realmente ambiguas en DIRECT. |
| U-CC-02 / Q2 cerrada | AND: intentos independientes por objetivo/estado. Cada par OR selecciona una rama 50/50 por activación; luego hay comprobación individual por objetivo. Los distintos pares OR de una skill son independientes. | Shizuka, Kimono Kurenai, Kurotsuchi y los restantes OR documentados. |
| U-CC-03 / Q3 cerrada | Hotaru: primero DIRECT a uno aleatorio de toda la formación; segundo DIRECT, habilitado por un único proc 35%, a otro aleatorio distinto del **seleccionado** primero. El segundo no depende del éxito del primero. | Normal Skill de Hotaru; excepción específica al significado de su 35 frente a una tasa base CC. |
| U-CC-04 / Q4 cerrada | Terumi: Charm DIRECT random 1; Freeze OR Imprison a ALL_ENEMIES, base 90, 2 rondas. El golpe principal a Vanguard no limita su CC. | Water Release: Water Dragon. |
| U-CC-05 / Q5 suficiente | Rank por HP actual absoluto; selección **después del daño de la habilidad**; desempate UNKNOWN. | Las 6 aplicaciones CC rankeadas del inventario. |
| U-CC-06 / táctica | Supporter tiene ventaja cualitativa de escalado en velocidad; Vanguard en HP y Assaulter en daño. No conocemos factores numéricos completos. | Indicador táctico y futura política; ninguna fórmula de stats se introduce. |
| U-CC-07 / protecciones | Inmunidad/protección puede proceder de talento, equipo, accesorio u otra fuente; no reseleccionar automáticamente un inmune. | RATE_BASED y DIRECT; la guía solo declara vulnerabilidad, no simula loadouts. |

Se mantienen K05/K27 y las correcciones ya aceptadas: Anko/Indra tienen CC global; Orochimaru from Boruto intenta sus tres estados pese al «or» erróneo; Charm ≠ Chaos; Petrochemical ≠ Petrification; pies explicativos, inmunidades y títulos no generan aplicaciones.

## 2. Contrato mínimo propuesto

### 2.1 Reutilizar Effect + APPLY_STATUS

Recomiendo **continuar con `Effect` y `StatusApplication`**, con una única acción CC por efecto. No crear una segunda lista de capacidades que replique las mismas aplicaciones en otra parte de la skill.

La ampliación mínima sería:

1. `Effect.cc_attempt: Option<CcAttempt>`: descriptor tipado de cómo se intenta el CC.
2. `Skill.cc_choice_groups: Vec<CcChoiceGroup>`: definición declarativa de sus grupos OR.
3. Una propiedad funcional tipada en `StatusDefinition`, `control_function`, separada de ejecutar el comportamiento.
4. Extender la señal de estado / DTO de consulta con esos datos y la política de limpieza resuelta.

Son nombres propuestos, sujetos a la convención del repositorio al implementar. Los campos adicionales son opcionales para cargar datos anteriores; las aplicaciones CC migradas deberán tener contrato explícito. `StatusApplication` conserva identidad, duración, magnitud y override de limpieza. El descriptor está en `Effect` para mantener independiente la probabilidad de activar un intento y no improvisar campos en el payload que hoy rechaza propiedades desconocidas.

**Invariante de importación/validación:** un efecto con `cc_attempt` tiene exactamente una acción `APPLY_STATUS` de un estado clasificado CC. Así no hay un check compartido accidental entre Seal y Freeze. Los otros efectos de una skill permanecen separados.

### 2.2 Campos del descriptor

| Campo / ubicación | Necesario para Guided Discovery | Interpretación |
|---|---|---|
| Ninja + skill + `effect_id` + action index | Sí | Identidad y procedencia actuales; ID estable por ocurrencia semántica. |
| `StatusApplication.status_id` | Sí | ID canónico, sin aliases de nombres en el evaluador. |
| `StatusDefinition.control_function` | Sí | `TURN_LOSS`, `FORCE_NORMAL` o `SELF_ATTACK`. Declaración funcional; no ejecutor. |
| Clasificación CC y limpieza | Sí | Registro común; override de aplicación → registro → UNKNOWN. |
| `CcAttempt.application` | Sí | Unión RATE_BASED / DIRECT / UNKNOWN, definida abajo. |
| `CcAttempt.attempt_scope` | Sí | `PER_TARGET_PER_STATUS_INDEPENDENT`; la exclusividad OR se declara aparte. No significa que el motor tire dados. |
| `Effect.target` | Sí | Reutiliza ALL/RANDOM/HIGHEST/LOWEST, cantidad, rol, género y naturaleza. |
| `CcAttempt.target_context` | En los casos que lo requieren | Timing AFTER_SKILL_DAMAGE, tie UNKNOWN y exclusión del target seleccionado por otro efecto. |
| `StatusApplication.duration_rounds` | Sí | 2 salvo Urashiki Special 3. No duplicar como otra duración divergente. |
| `Effect.lifetime` | Sí, ya existente | Debe ser coherente con la duración del estado. |
| `CcAttempt.variant` | Sí | NORMAL / SPECIAL / PUBLISHED_UNSPECIFIED cuando la fuente no especifica la variante. No inventar Normal. |
| Etapa de origen + etapa evaluada | Sí | El CC nace en BASE en estas 93; el `SignalAtom.stage` es la etapa seleccionada. Una futura modificación CC por despertar será un delta declarado. |
| `CcAttempt.choice` | Cuando hay OR | Referencia a grupo y alternativa de la propia skill; no un segundo `chance`. |
| `Effect.chance` + `chance_scope` | Solo para proc real | En el inventario CC: segundo intento Hotaru 35%, PER_ACTIVATION. No guardar aquí 90/110/150 de tasa base. |
| `Effect.conditions` | Cuando la fuente lo documenta | Condiciones existentes; no introducir «solo si hizo daño» ni «solo si entró el primer CC». |
| `CcAttempt.source_properties` | Si hay propiedades por fuente | FD/DR de Charm de Toshiro +220, Hotaru +160, Warlord +120; asociadas al estado, no buffs incondicionales nuevos. |
| `CcAttempt.evidence` | Sí | Referencias a cláusula, regla, revisión y conocimiento confirmado; no copiar todo el texto original dentro de cada campo. |
| Incertidumbres no bloqueantes | Sí | Por ejemplo `tie_policy: UNKNOWN`; conservarlas en el descriptor y DTO. |

La referencia a efecto usado para excluir un destinatario es declarativa. Puede validarse sin elegir un actor durante una batalla. Para Hotaru significa «distinto del primer **seleccionado**», incluso si el primer Charm fue bloqueado.

El momento de selección y el de aplicación deben distinguirse cuando la documentación lo requiera. En las seis aplicaciones por HP, la fase confirmada de **selección** es AFTER_SKILL_DAMAGE; esta marca no implica implementar una secuencia de daño ni trasladar esa regla a todos los CC.

### 2.3 Tres modalidades de aplicación

Propuesta de unión discriminada; ejemplos de sus tres formas:

```json
[
  {"type":"RATE_BASED","base_points":90},
  {"type":"DIRECT"},
  {"type":"UNKNOWN","reason":"Application mechanism not documented"}
]
```

- RATE_BASED conserva tasa base finita y no negativa, **sin techo 100**. La guía podrá relacionarla con Control Rate/Resistance compatible; no calcula éxito final.
- DIRECT no admite `base_points`. Control Rate y la reducción de Resistance no aumentan esta aplicación. Sí importan inmunidades/protecciones.
- UNKNOWN no se trata como directa, garantizada, base 100 ni ausencia de capacidad. Se muestra como información pendiente; hoy no hay ninguno en las 93.
- `Effect.chance` sigue siendo probabilidad ordinaria de proc 0–100. Así no se relaja el schema de todos los efectos para acomodar tasas CC >100.
- Una modalidad DIRECT con proc 35 conserva ambos conceptos: posibilidad de realizar el intento y mecanismo del intento.

**Compatibilidad de lectores:** un `APPLY_STATUS` CC de un pack antiguo sin descriptor se reconoce como capacidad heredada con modalidad UNKNOWN, no como DIRECT o RATE_BASED inferido de la omisión. Puede conservarse su `chance` legacy como evidencia sin reinterpretarlo hasta migrarlo. El paquete regenerado actual sí tendrá contrato completo.

### 2.4 AND y OR sin ejecutar combinaciones

Una aplicación = un efecto. Cuando no tiene elección OR se intenta junto con las otras cláusulas aplicativas de esa variante, con independencia de checks por estado/objetivo.

Un `CcChoiceGroup` contiene:

- ID local estable.
- Scope `PER_ACTIVATION`.
- Dos alternativas con peso 50 cada una.
- Referencias por ID desde los intentos afectados.
- Relación entre grupos `INDEPENDENT`, confirmada por U-CC-02.

No hace falta guardar ni ejecutar las cuatro combinaciones de Kurotsuchi: se derivan para explicar su capacidad a partir de dos grupos independientes. Son 25% **de selección**, no éxito final. La exclusividad impide contar Imprison y Freeze juntos dentro del mismo par; el otro par puede aportar Petrification o Collapse.

Hay **9 grupos**: Shizuka 2, Kurenai 2, Naruko 1, Kurotsuchi 2, Terumi 1 y Baryon 1. La excepción de Orochimaru from Boruto no tiene grupo OR.

### 2.5 Lo que queda expresamente fuera del contrato de este hito

No añadir actor states, cola de eventos, semillas RNG, ejecución de comprobaciones, probabilidad final, daño, Fury inicial/reset, desplazamiento de turnos, expiración/renovación de estados ni equipo enemigo. No exigir resolver empates para consultar capacidad.

AFTER_SKILL_DAMAGE es un hecho del selector de CC rankeado, no autorización para ejecutar ese daño. NORMAL/SPECIAL declara en qué habilidad está la capacidad, no un resolver de Fury. Duración y bloqueo de acción son propiedades consultables, no una implementación de turnos.

## 3. Ejemplos del contrato y consecuencias de evaluación

Los siguientes son ejemplos semánticos de campos propuestos, no JSON final ya aceptado por el schema.

### Shikamaru: dos intentos al 90

```json
{
  "target":{"side":"ENEMY","selection":"ALL"},
  "actions":[{"type":"APPLY_STATUS","status_id":"status:wind_bound","duration_rounds":2}],
  "cc_attempt":{
    "application":{"type":"RATE_BASED","base_points":90},
    "attempt_scope":"PER_TARGET_PER_STATUS_INDEPENDENT",
    "variant":"SPECIAL",
    "stage_origin":"BASE"
  }
}
```

Curse Fixation lleva otro efecto con la misma tasa/selector, sin grupo OR. El talento +10 propio ya tipado sigue siendo aporte al aplicador de ambas capacidades RATE_BASED. No se suma con 90 para publicar una probabilidad de éxito.

### Hotaru: proc 35 + aplicación directa

| Descriptor | Primer Charm | Segundo Charm |
|---|---|---|
| Variante | Normal | Normal |
| Selector | RANDOM 1 de ALL_ENEMIES | RANDOM 1 de ALL_ENEMIES excluyendo al primer seleccionado |
| Mecanismo | DIRECT | DIRECT |
| Tasa base | No existe | No existe |
| Proc para habilitar intento | Ninguno | 35%, una vez por activación |
| Duración | 2 | 2 |
| Requiere éxito anterior | No | **No** |
| Reelección por inmunidad | No | No |
| Propiedades fuente | FD/DR +160 | FD/DR +160 |

El segundo `Effect.chance` es 35 con scope PER_ACTIVATION; `cc_attempt.application` es DIRECT. La relación excluye el ID del target seleccionado por el primer efecto. La guía muestra «uno directo y posibilidad de un segundo distinto»; no «dos asegurados», «35 base CC», «35×35» ni una expectativa de actores controlados.

Si solo queda un enemigo seleccionable, la exclusión deja sin destinatario al segundo intento. No hace falta simularlo ni inventar una nueva selección alternativa para la clasificación nominal.

### Terumi y los selectores por HP

Terumi conserva tres aplicaciones: Charm DIRECT a RANDOM 1; Freeze e Imprison RATE_BASED 90 a ALL_ENEMIES en un único grupo OR. La capacidad global se obtiene del selector CC; el ataque a Vanguard no interviene.

Boruto, Chojuro, ambas skills de Hades, Utakata y Orochimaru from Boruto guardan HIGHEST/LOWEST CURRENT_HP, cantidad 1, AFTER_SKILL_DAMAGE y UNKNOWN en desempate. La guía puede identificarlos como control dirigido por HP sin determinar qué actor concreto recibiría el estado.

## 4. Cambios concretos por capa

| Capa / archivos | Trabajo propuesto | Límite del cambio |
|---|---|---|
| [stats.json](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/reference/stats.json>) | Añadir Chaos, Silence, Petrochemical, Collapse, Expel, Paralysis, Stun, Petrification, Curse y Acupoint con IDs canónicos, clasificación CC, limpieza, aliases y función. Completar función nominal de los 8 CC actuales. | 18 estados coherentes; no implementación de sus comportamientos. |
| [mechanics.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/domain/src/mechanics.rs>) | `control_function: Option<CcFunction>` en StatusDefinition, enum de 3 funciones. Mantener StatusApplication y sus overrides. | Los 46 estados actuales siguen siendo cargables; las 10 altas elevan el registro a 56 si no hay otros cambios. |
| [domain/lib.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/domain/src/lib.rs>) | Añadir descriptor opcional CcAttempt a Effect y grupos OR a Skill; enums/structs tipados de modalidad, elección, target context, variante y evidencia. | No modelo genérico de ejecución. Campos nuevos opcionales para legacy; contrato completo obligatorio en CC regenerado. |
| [content.schema.json](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/schemas/content.schema.json>) y [validación mecánica](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/application/src/mechanics.rs>) | Schema de esos campos; union RATE_BASED/DIRECT/UNKNOWN; referencias y coherencia semántica en Rust. | `chance` genérico continúa 0–100; base CC separado sin techo 100; duración positiva como hoy. |
| [intake_pipeline.py](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/tools/intake_pipeline.py>), nuevo módulo propuesto `tools/cc_semantics.py` | Adaptador documental CC específico; resolver fuentes/decisiones y emitir efectos, grupos y procedencia. Reutilizar target builder, identidad y serialización actuales. | No parser heurístico de CC en runtime ni conversor de todo el combate. |
| Fuente editorial propuesta `data/intake/cc-semantic-decisions.json` | Versionar U-CC-01…07, excepciones y vínculos de ocurrencia que no estén expresados por los formatos viejos. | Contiene reglas/decisiones confirmadas, no una tabla de 93 skills transcritas a mano. Ningún cambio ahora. |
| `data/intake/package/content`, evidence, índices/integridad | Regenerar desde el flujo con contract nuevo y actualizar artefactos derivados. Corregir las 3 aplicaciones existentes de Nezuko. | No editar los JSON finales a mano; originales y assets intactos. |
| [strategic/model.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/model.rs>) y [extract.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/extract.rs>) | Ampliar `Signal::Status` con contrato CC resuelto, función/remoción y referencia a grupos; mantener selector, variante, etapa y fuentes en el DTO. | Una capacidad por aplicación; nada se añade a totales estáticos ni se interpreta como probabilidad final. |
| [classify.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/classify.rs>) | Clasificar los 18 estados como CcApplication usando registro y transportar función. | No excepciones por nombre de ninja ni scoring nuevo de Guided Discovery en este hito. |
| [presentation.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/application/src/presentation.rs>) y [status-help](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/frontend/src/status-help/recognition.ts>) | Presentar tasa base / directa / desconocida y resolver referencias canónicas a ayuda; conservar original técnico. | Ayuda y filas descriptivas, sin implementar perfil Control. |
| Metadatos/versión de pack e índice estratégico | Regenerar revisión/hash y invalidar índices/cache derivados conforme al mecanismo existente. Probar lectura legacy. | No instalar packs arbitrariamente ni migrar un catálogo personalizado sin el flujo existente. |
| Tests Python/Rust/frontend | Casos semánticos, cobertura y coherencia descritos en sección 8. | No pruebas de simulación ni reestructuración general de Tanking/Damage/AntiControl. |

### Identidades y coherencia con la ayuda

IDs propuestos de altas: `status:chaos`, `status:silence`, `status:petrochemical`, `status:collapse`, `status:expel`, `status:paralysis`, `status:stun`, `status:petrification`, `status:curse`, `status:acupoint`.

Reutilizar meanings/remoción de [catálogo de ayuda](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/frontend/src/status-help/catalogue.json>) y su evidencia. No repetir preguntas de definición. El registro mecánico es la autoridad de función/remoción; la ayuda conserva texto, aliases e iconos.

Propuesta contenida para enlazarlos:

- Un único mapa editorial de `status_id → help_id` para las correspondencias CC, incluyendo `status:charm → guide:charm`.
- El build/import genera la proyección de bindings que consume `recognition.ts`; la proyección no se edita a mano.
- La validación compara categoría y limpieza con el registro, y verifica la función declarativa contra la semántica aceptada de la ayuda. No hacer que Rust analice las descripciones inglesas.
- Typed references del frontend se resuelven por ID canónico y mapa, aunque las entradas de ayuda aún usen `guide:*`/`help:*`. No hace falta fusionar los dos catálogos físicos.
- Curse Fixation conserva Block Rate −20 y Poisonous Wind la pérdida de HP actual 30 ya registradas. Charm mantiene propiedades por fuente; no usar el pie «uncleansable chaos» como aplicación de Chaos.

El mapa enlaza identidades, no contiene otra definición del estado. La proyección de clasificación/limpieza se obtiene del registro para que no haya dos autoridades mecánicas. Las descripciones con correcciones históricas, como Void, se revisan por procedencia antes de reutilizar evidencia; Void y Weakness/Weakened no se convierten en CC.

## 5. Reutilización e idempotencia del flujo

### Fuentes y precedencia

1. Original y sección fuente identifican ocurrencia, habilidad/variante y cláusula.
2. Decisión específica vigente del usuario corrige semántica histórica: Hotaru 35 como proc, ALL de Terumi, la excepción OR de Orochimaru, etc.
3. Reglas generales aceptadas se aplican solo dentro de su alcance: Q1, K05, K27, duración histórica omitida, aliases y función.
4. `structured_extraction`, `normalized_notes`, `CC_applications` y `documented_mechanics_json` son adaptadores de formatos distintos a la **misma representación normalizada**.
5. Si dos registros de igual autoridad discrepan, generar issue trazable y UNKNOWN/pendiente; no escoger el primero arbitrariamente. Las copias no crean aplicaciones adicionales.

`documented_mechanics_json` sigue siendo evidencia disponible. No mantenerlo como un segundo contrato ejecutable: el importer materializa el descriptor tipado una vez y el extractor lee ese resultado.

### Normalización propuesta

`occurrence → identidad → modalidad → selector → duración → variante/etapa → relaciones → fuente → efecto`.

- Convertir aliases conocidos (Disable/Petrification, Acupuncture/Acupoint, paralyze/Paralysis). Distinguir verbos aplicativos de títulos, inmunidades y pies explicativos.
- Reutilizar filtros actuales de género/rol/naturaleza; roles del dominio usan SUPPORT, presentado como Supporter.
- Preservar cláusulas y documentos originales literalmente; guardar referencias a la regla que resuelve una omisión.
- El módulo CC no intenta estructurar daño, curación o estados ajenos a CC.
- No añadir registros por nombres de ninja. Las excepciones documentales se ligan a la ocurrencia/skill/cláusula y procedencia; la política de evaluación funciona con mecanismos y propiedades.

### Identidad estable y actualización de seeds

La clave semántica incluye ninja ID, skill ID, variante, cláusula/ocurrencia, estado canónico y alternativa si existe. No usar el índice global de orden S01/CC01 como identidad persistente.

Dos menciones del mismo estado en **cláusulas diferentes** pueden ser dos intentos legítimos: Hotaru es el caso de prueba. Un dedupe por ninja+estado eliminaría el segundo y sería erróneo. Las múltiples representaciones de la **misma ocurrencia** se fusionan.

Para Nezuko, detectar sus aplicaciones existentes por identidad/target/cláusula:
- separar Seal y Freeze en dos efectos con descriptor RATE_BASED 90;
- cambiar Poisonous Wind a descriptor DIRECT;
- conservar todos sus otros efectos y la descripción;
- no añadir tres aplicaciones encima de las heredadas.

Correr el pipeline dos veces sobre los mismos inputs debe producir las mismas firmas semánticas, IDs, referencias y bytes de contenido. Metadatos volátiles de auditoría, si el pipeline los tiene, se comparan por separado; no sirven para explicar duplicados en contenido.

Al regenerar, auditar hashes de originales/assets y firmas de todos los efectos **no CC**. Los cambios esperados se limitan a CC, referencias de ayuda, procedencia/versión y derivados necesarios.

## 6. Variantes y despertares: resolver capacidades, no habilidades completas

**No es necesario implementar ahora `PATCH_SKILL` general ni resolver Fury.**

- Identificar Normal/Special con `skill_variants`, `skill_structure`, secciones y decisiones aceptadas, incluso en Hades y Kushina donde la etiqueta fuente era incompleta.
- Mantener las **89 entradas fuente**. En Roshi, el intento Petrochemical declara variante NORMAL y referencia a su subcláusula; no importar simultáneamente el bloque Special ni partir/transcribir todas sus acciones.
- Una skill sin Normal publicada no recibe una inventada. PUBLISHED_UNSPECIFIED es válido cuando falta etiquetar el tipo exacto, sin perder su capacidad documentada.
- El CC base de la muestra no cambia por los tres despertares de skill conocidos: Natsu modifica daño/target del daño; Jugo añade/reemplaza estados no CC; Sakon añade Incinerate/otro golpe. Esos parches no invalidan el Seal de Sakon.
- Al evaluar otra etapa de talento, reutilizar `resolve_ninja` para aportes como +10 propio de Shikamaru. Transportar los CC que permanecen vigentes y registrar su origen BASE una vez.
- Los avisos de ejecución de skill pendiente pueden seguir existiendo, pero no deben bloquear toda la lectura CC de un ninja cuando se ha confirmado que el parche no afecta al CC.

Para futuros despertares que **sí** cambien una capacidad, el adaptador de CC tendrá un delta declarativo ADD/REPLACE/REMOVE de aplicaciones/grupos y su etapa de origen, o una marca explícita de capacidad afectada UNKNOWN si la fuente no permite resolverlo. No hace falta escribir ese ejecutor genérico ahora: en este paquete no hay delta CC de skill que obligue a ello. La interfaz debe permitir añadirlo sin reinterpretar efectos por nombre.

La exposición por etapa no duplica el censo: 93 son aplicaciones de origen, no 93 multiplicadas por todas las etapas de talento.

## 7. Viabilidad táctica: velocidad y rol sin fórmula inventada

### Hallazgos concretos en los datos actuales

- `NinjaDefinition.role` ya distingue SUPPORT/ASSAULTER/VANGUARD.
- `base_attributes.agility` guarda valor y growth de ficha, pero no el escalado adicional por rol.
- Los talentos tienen modificadores tipados de `stat:speed` y `stat:agility`, con target, condiciones, etapa y fuentes.
- [stats.json: Agility → Speed](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/data/reference/stats.json:332>) marca esa relación con `formula_status: UNKNOWN`; no hay regla numérica de escalado por rol en `combat_rules`.
- [ninja_build.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/ninja_build.rs:7>) entrega un ledger de contribuciones, no stats finales.
- [classify.rs](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/classify.rs:282>) coloca Speed y Agility en el mismo eje estratégico Speed. **No reutilizar su suma de eje como velocidad final ni como un escalar táctico común.** Hay que conservar stat ID y unidades.

Ejemplos BASE de talento, sin equipo ni factores de posición añadidos:

| Ninja | Rol | Agility ficha / growth | Agility propia declarada | Speed Self | Speed aura que incluye Self |
|---|---|---:|---:|---:|---:|
| Shikamaru | Supporter | 46 000 / 46 | +60 puntos | +93 puntos | +118 puntos |
| Anko | Supporter | 45 000 / 45 | +60 puntos | +93 puntos | +118 puntos |
| Nezuko | Supporter | 43 000 / 43 | +60 puntos | +92 puntos | +116 puntos |
| Baryon | Supporter | 40 000 / 40 | +60 puntos | +92 puntos | +116 puntos |
| Indra&Ashura | Supporter | 44 000 / 44 | +60 puntos | +92 puntos | +116 puntos |
| Toshiro | Assaulter | 35 000 / 35 | +60 puntos | +86 puntos | +112 puntos |

Son datos comparables por componente declarado, **no velocidades finales**. No multiplicar Agility por growth ni añadir un factor Supporter supuesto. No asumir que una menor ficha demuestra un orden de actuación contra otra formación.

### Dos dimensiones independientes

Propuesta para la integración posterior:

**Capacidad mecánica:** estados reales, función, limpieza, duración, cobertura, modalidad, tasa si existe, AND/OR, propiedades fuente, soporte RATE_BASED compatible y vulnerabilidad a inmunidades/protecciones.

**Viabilidad de apertura:** descriptor táctico con:
- rol y ventaja cualitativa Supporter confirmada;
- aportes propios de Speed disponibles antes de actuar;
- auras propias que realmente incluyen al aplicador;
- Agility declarada por separado, incluyendo valor/growth como datos de ficha;
- requisitos de naturaleza/etapa/aliados, penalizaciones de velocidad y evidencia de contexto;
- información de Speed post-skill o reactiva separada: no usarla para afirmar iniciativa inicial;
- `final_speed: UNKNOWN`, `role_speed_factor: UNKNOWN` y ausencia de garantía de actuar primero.

Usar los átomos/targets del evaluador actual para saber qué aporte llega al aplicador. No sumar la velocidad que un ninja da **solo a otros** como velocidad propia; evitar contar Self de nuevo dentro de una aura. No añadir velocidad de apoyos externos no seleccionados.

### Política recomendada para la guía futura

- Mostrar ambos componentes; no una puntuación única que mezcle base CC, Speed, Agility y rol.
- Supporter genera un indicador **favorecido para apertura por rol**. Los otros roles permanecen elegibles; no reciben un bloqueo de «no dealer».
- Permitir una preferencia táctica Supporter como orden secundario **entre capacidades comparables**, sin convertirla en un factor de stat ni en una victoria mecánica automática sobre todo Assaulter.
- Ofrecer comparación de componentes declarados y, si se ordenan, hacerlo dentro de rol/contexto compatible y con unidades iguales. No ranking de velocidad final entre roles.
- Las preferencias del meta estarán versionadas con fecha, fuente, razón y propiedades afectadas; sin IDs/nombres de ninja como excepciones.
- Si se solicita una valoración entre mecánicas no comparables —p. ej. Charm global 95 y Wind Bound/Curse Fixation 90— mostrar el tradeoff de control/rol/counters. No fabricar una diferencia numérica de velocidad para resolverlo.

Así Toshiro conserva **Charm global RATE_BASED 95**, pero muestra rol Assaulter y una preferencia táctica de apertura menos favorable que Supporter según el criterio aportado. Es un aplicador real; eso no certifica que sea el dealer principal óptimo. Si en el futuro cambian factores o meta, se actualiza la política, no sus aplicaciones.

El escalado extra de HP de Vanguard y daño de Assaulter se conserva como conocimiento contextual. No se introduce ahora una fórmula para Tanking o Damage.

### Apoyos compatibles: efecto de la aclaración DIRECT

Un aporte +30 Control Rate o −30 Resistance solo es apoyo a las aplicaciones RATE_BASED que cubra por selector/condiciones. **No mejora por ese mecanismo una aplicación exclusivamente DIRECT.**

Un ninja puede ser dealer y apoyo, dealer con boost propio o apoyo sin dealer. Shikamaru +10 Self enlaza con sus dos RATE_BASED; Orochimaru Akatsuki combina Charm DIRECT con Curse Fixation RATE_BASED, y no hay que atribuir el boost de puntos a ambas modalidades sin distinguirlas.

La guía futura mantendrá la dependencia de un aplicador real. Acumular Control Rate en una formación sin CC aplicativo no valida una estrategia. Estos enlaces se basan en stats/targets actuales, no en nombres.

### Counters y protecciones de cualquier fuente

El descriptor registra que DIRECT y RATE_BASED son vulnerables a inmunidades/protecciones aplicables. No adjuntar una lista exhaustiva de equipos a cada skill.

El indexador estratégico ya conoce tipos Ninja/Equipment/Accessory y señales de inmunidad; su representación debe mantener origen y selector cuando se consulte un counter. No tratar «no encontré inmunidad en el talento» como «no existe protección en el juego».

La comprobación local [immune_to_status](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/combat_mechanics.rs:127>) recibe una lista externa de inmunidades; no impone que procedan de talentos. Puede reutilizarse para hechos categóricos documentados, sin simular su adquisición/vigencia. CC-free y otras protecciones amplias necesitan su clasificación propia, no solo coincidencia con una inmunidad individual.

El ejemplo Weakness/Weakened frente a Guren/Mechanism aportado por el usuario es una regla de **cobertura de fuentes**, no una autorización para corregir ahora esos equipos ni convertir Weakness en CC. Un dato de equipo no conectado se señaliza como cobertura pendiente; no se niega la mecánica porque todavía no esté estructurada.

## 8. Pruebas y criterios de aceptación de la implementación

Estas pruebas se ejecutarían al implementar; en esta entrega se verifican documentos y recuentos, no se regeneran datos.

| Prueba | Resultado exigido |
|---|---|
| Censo de origen | 81 ninjas, 89 entradas fuente, 51 con CC, 93 aplicaciones únicas, 72 RATE_BASED, 21 DIRECT, 0 UNKNOWN actual. |
| OR completos | 9 grupos / 18 alternativas. Pesos 50/50, scope por activación, grupos independientes; combinación imposible de ambas alternativas del mismo par. |
| Q1 | Los 20 antiguos sin tasa pasan a DIRECT, sin base 100. Un caso nuevo realmente ambiguo sigue UNKNOWN. |
| Tasas altas | Naruko/Mito 110 y Snow Sakura 150 sobreviven Python, schema, Rust y extracción sin clamp. `Effect.chance` ordinario >100 se rechaza. |
| Hotaru | 2 aplicaciones DIRECT, distintos targets seleccionados, pool global, un proc 35, segundo independiente del éxito del primero; no dos checks 35. |
| Terumi | Charm DIRECT random 1 y 2 alternativas globales base 90; ataque Vanguard no altera selector CC. |
| Shikamaru / Anko | Dos efectos independientes globales base 90, sin OR; self boost +10/+5 sigue en talento y vincula como aporte compatible. |
| Baryon | Wind Bound sin elección, Imprison/Seal en un par exclusivo; tres estados nominales, no tres simultáneos garantizados. |
| Orochimaru from Boruto | Tres RATE_BASED 90 sin OR + Poisonous Wind DIRECT rankeado; corrección aceptada prevalece sobre texto mal formado. |
| Nezuko | Exactamente 3 aplicaciones, split correcto de Seal/Freeze, Poisonous Wind DIRECT, sin duplicados ni pérdida de otros efectos. |
| Identidades | Las 18 existen, 10 altas limpiables coherentes con ayuda; Chaos/Charm, Curse/Curse Fixation, Petrochemical/Petrification y Expel/dispel no se colapsan. |
| Procedencia | Cada intento/grupo vinculado a skill/variante/cláusula/regla; pie de Charm, `Immune to` y título Tsukuyomi no importan aplicaciones. |
| HP | Las 6 conservan CURRENT_HP, cantidad 1, AFTER_SKILL_DAMAGE, UNKNOWN en empate y siguen disponibles para consulta. |
| Variantes/etapas | Roshi CC solo Normal; Hades/Kushina correctamente etiquetados; talento AW cambia aportes según etapa sin duplicar apps; parches no CC no ocultan Seal de Sakon. |
| Lectores legacy | Pack sin campos nuevos sigue cargando; CC legacy sin modalidad queda UNKNOWN explícito. Round-trip no pierde contrato ni override de limpieza. |
| Validación negativa | DIRECT con base, RATE_BASED sin base, grupos sin alternativa/referencias colgantes/ciclos de exclusión, proc fuera 0–100 y estado desconocido no se aceptan silenciosamente. |
| Idempotencia | Dos regeneraciones con inputs iguales dan mismas firmas/IDs/contenido; copias N/E/J fusionadas; Hotaru no deduplicado por estado. |
| Coherencia de ayuda | Todas las referencias tipadas CC resuelven ID, limpieza y función correctos mediante mapa/proyección; fallback desconocido sigue funcionando para estados no registrados. |
| Regresiones | Originales/assets y acciones no CC intactos; aportes estáticos y métricas vigentes Tanking/Damage/AntiControl no cambian por eventos CC nuevos. |
| Extracción | Modalidad, base, proc, OR, scope, variante, etapa, selección/timing, limpieza y procedencia llegan al DTO. Los eventos quedan fuera del total estático y siguen siendo consultables como capacidades. |
| Speed / rol | Agility y Speed no se suman como unidad única; aura excluyendo Self no aumenta el descriptor propio; buff reactivo no cuenta como apertura; Assaulter con CC sigue siendo aplicador. |
| Apoyo | Aportes a RATE_BASED respetan compatibilidad y selector; DIRECT-only no recibe utilidad ofensiva ficticia de CC Rate/Resistance reduction. |

Las pruebas de contenido verifican cláusulas concretas del juego y sus relaciones, no una copia del código del parser. Reutilizar [test_intake_pipeline.py](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/tools/test_intake_pipeline.py>), [test_ninja_catalogue.py](<C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/tools/test_ninja_catalogue.py>), las auditorías semánticas y tests de extracción/status-help, añadiendo los casos CC necesarios.

No hace falta un test de batalla ni una batería de benchmarks del generador para este hito. Los índices derivados se reconstruyen y se comprueba que las nuevas capacidades aparecen sin alterar aportes estáticos.

## 9. Plan de entrega contenido y dudas restantes

### Hito A — Estructuración declarativa, aún no autorizado

1. Incorporar decisiones/evidencia y fijar enums/campos mínimos.
2. Registrar 10 identidades y función de los 18 CC; añadir mapa/proyección de ayuda.
3. Adaptar importer CC, migrar seeds y regenerar 93 aplicaciones con procedencia.
4. Ajustar schema/validación/domain y extractor/DTO para transportarlas.
5. Cerrar pruebas semánticas, coherencia, idempotencia y regresiones.
6. Entregar inventario generado con todos los datos y los UNKNOWN no bloqueantes.

**Salida:** Rust puede consultar qué hace cada aplicador y cómo, en qué variante/etapa, y Guided Discovery tendrá datos utilizables. No se añade todavía su clasificación/ranking ni se ejecutan habilidades.

### Hito B — Control en Guided Discovery, autorización posterior separada

Definir lectura de aplicador/apoyo, función/remoción/cobertura/counters, modalidades compatibles y descriptor táctico de velocidad/rol. Añadir política revisable del meta y presentación de las dos dimensiones. Reutilizar talentos y la infraestructura de contexto, sin equivalencias falsas ni excepciones por nombres.

### Bloqueos reales

**No queda ninguna duda mecánica bloqueante para registrar estas 93 capacidades.**

Quedan:
- desempate por HP: UNKNOWN permitido;
- fórmula Agility → Speed y factores adicionales por rol: UNKNOWN; bloquean una velocidad final o un orden exacto de actuación, **no** el descriptor táctico cualitativo;
- detalles de combate/Fury/secuencia y cobertura exhaustiva de protecciones externas: fuera del hito; no bloquean CC nominal;
- preferencia exacta de orden/ranking táctico final: decisión de producto/política para Hito B, no requisito de estructuración.

Las decisiones de contrato descritas son propuestas implementables para revisar. No se ha iniciado Hito A ni Hito B. Las aclaraciones de este documento deben prevalecer sobre las preguntas y recuentos históricos de la auditoría.
