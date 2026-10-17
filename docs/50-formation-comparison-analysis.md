# Formation Comparison — análisis y propuesta

Fecha: 2026-10-16. Estado: propuesta; **no implementada**. Análisis del working tree actual, incluyendo el comparador todavía sin commit. No se han cambiado evaluadores, catálogo, persistencia ni UI para este estudio.

La ampliación encaja con la arquitectura existente, conservando **un paquete de contribuciones por perfil de cobertura, perfiles recibidos por miembro y un registro común de sus fuentes**. Ninguna de estas perspectivas convierte la formación en un único `Facts` que sume todos los receptores. Recomiendo una V1 **Talents only**, con Package, Applied Formation y selección explícita Member vs Member. Full formation puede utilizar el mismo recorrido después.

**Ampliación del análisis:** la sección 19 desarrolla las nuevas conclusiones sobre fórmula, ejes canónicos y Formation Package. Actualiza la propuesta inicial: mostrar únicamente las recepciones de los miembros actuales no responde a la pregunta completa. `Scope` (Talents only / Full) y `perspectiva` (Package / Applied / Members) son dimensiones independientes. Las limitaciones actuales del Builder descritas en las secciones 1–3 siguen vigentes; las nuevas proyecciones se proponen para comparación, sin afirmar que estén implementadas en Formation Builder.

## 1. Formation Builder hoy: modelo, composición y edición

### Modelo real

`ManualFormation` contiene exactamente cuatro posiciones opcionales y un contador `next_member_id`. Cada posición ocupada contiene `FormationMember { member_id, build: ManualNinjaBuild }`. La build se almacena **por valor**: perfil del Ninja, Equipment y Accessories. No es una referencia viva a Saved Ninja Build ni a Saved Loadout.

`FormationMemberId` identifica una instancia dentro de un documento. Cambiar Nature, awakening o piezas mantiene esa identidad; moverla también. Reemplazar la build completa crea una nueva instancia, salvo que la nueva build sea idéntica, en cuyo caso no hay cambio. El contador evita reutilizar identidades retiradas, incluso después de guardar/cargar.

Fuentes: [modelo de formación](../crates/domain/src/formation.rs#L1), [operaciones de composición](../crates/application/src/formation.rs#L326), [reemplazo](../crates/application/src/formation.rs#L381).

### Slots y reglas exactas

| Regla                                  | Comportamiento actual                                                                  |
| -------------------------------------- | -------------------------------------------------------------------------------------- |
| Miembros editables                     | Hasta 4; se conservan posiciones vacías y orden                                        |
| Support / Supporter                    | Máximo 3; el enum del dominio es `Support`                                             |
| Assaulter                              | Máximo 2                                                                               |
| Vanguard                               | Máximo 1                                                                               |
| Mínimos de rol                         | No existen; no se exige un Vanguard ni un reparto determinado                          |
| Duplicados                             | No se admite el mismo `character_id` dos veces, aunque cambie Nature, awakening o gear |
| Distintas definiciones de un personaje | Pueden coexistir si sus `character_id` son distintos                                   |
| Identidad de miembro                   | Debe ser única dentro del documento                                                    |
| Posición visual                        | No tiene significado mecánico; reordenar no cambia la evaluación                       |
| Vacía/parcial                          | Válida; completitud y errores son conceptos distintos                                  |

Los ejemplos de 3 Support + 1 Assaulter y 1 Support + 2 Assaulter + 1 Vanguard son ambos válidos. No son las únicas composiciones válidas. Rust valida el estado final, incluyendo una sustitución después de retirar al miembro anterior. React presenta las restricciones y las posibles sustituciones, sin decidirlas.

Fuentes: [capacidades](../crates/domain/src/formation.rs#L6), [validación canónica](../crates/engine/src/formation.rs#L73), [tests de composición](../crates/engine/tests/formation.rs#L280).

### Main

La tira muestra `Main | Member 1 | Member 2 | Member 3 | Member 4`, pero **Main es informativo y está bloqueado**. No tiene build, Nature ni Actor; no aporta ni recibe contribuciones. Tampoco se persiste como miembro. Todos los Actors editables tienen `is_main_character = false`.

Hay una particularidad deliberada: el evaluador conserva Main y los huecos como parte del **universo potencial** al juzgar selecciones de una cantidad limitada de aliados. No simula esos Actors. Por ello, «no se evalúa Main» no permite concluir «el universo de aliados son únicamente los miembros visibles».

Fuentes: [contrato del Main](../crates/domain/src/formation.rs#L3), [FormationStrip](../frontend/src/FormationStrip.tsx#L14), [construcción del Actor](../crates/engine/src/ninja_build.rs#L27), [TargetPolicy](../crates/engine/src/lib.rs#L237).

### Entrada de Ninjas, Nature y loadouts

- Add/Replace permite elegir desde catálogo o desde Saved Ninja Builds. Desde catálogo crea Nature `NONE`, awakening `BASE` y ambos loadouts vacíos. Desde Saved copia la build completa, sin enlazarla.
- Nature es `ProfileNinja.nature`: `NONE`, `FIRE`, `WATER`, `EARTH`, `WIND`, `THUNDER`. Es un valor explícito; `NONE` no significa «elige cualquier Nature compatible». La UI puede traducir Thunder a su terminología visible, sin crear otro valor de dominio.
- Se edita un miembro a la vez mediante el **mismo `NinjaBuildEditor`** del Ninja Builder. Incluye Nature, awakening, Equipment, Accessories y contexto opcional de oponente.
- Equipment tiene seis slots: Weapon, Armor, Headband, Cloak, Boots y Belt. Accessories tiene ocho: Headband, Necklace, Pendant, Amulet, Bangle, Bracelet, Gloves y Ring.
- Los pares canónicos son Force = Headband + Necklace, Chakra = Pendant + Amulet, Agility = Bangle + Bracelet y Power = Gloves + Ring. El bonus completo requiere ocho piezas; los evaluadores deciden set y stage efectivo, no el documento Formation.
- Los editores permiten selección manual y aplicar Saved Loadouts por copia. Cada selección conserva set, pieza y stage concreto; se mantienen alternativas de Weapon, mixed stages, thresholds 2/4/6, pares y bonus de ocho mediante los evaluadores existentes.
- Una formación puede estar incompleta en miembros y cada miembro puede tener gear vacío o parcial. Esto no genera por sí solo `NEEDS_ATTENTION`.
- Una referencia rota o un stage no disponible sí produce issues. Un arma incompatible se conserva y se señala; no se sustituye automáticamente y no bloquea guardar/cargar una formación reproducible.

Fuentes: [MemberSource y perfil inicial](../crates/application/src/formation.rs#L62), [ProfileNinja](../crates/domain/src/lib.rs#L538), [editor compartido](../frontend/src/NinjaBuildEditor.tsx#L62), [aplicación de loadouts](../frontend/src/NinjaBuildEditor.tsx#L129), [validación de referencias](../crates/application/src/formation.rs#L234).

Los slots y pares proceden de los [contratos de Accessories](../crates/domain/src/accessory_build.rs#L41); no deben redefinirse dentro de Compare.

### Documentos y persistencia

**Sí existen Saved Formations.** Hay Save, Save As, Load, Rename, Duplicate y Delete. Se guardan miembros, identidades, posiciones, Nature, awakening y selecciones de gear por valor en tablas de user data; nombres de Ninjas, roles, portraits y resultados se resuelven contra el catálogo actual. Un cambio posterior en una Saved Ninja Build o Saved Loadout no modifica una formación guardada.

Una formación guardada con referencias o composición ya inválidas se conserva con `NEEDS_ATTENTION`; Load la rechaza sin repararla ni sustituir selecciones. Se pueden duplicar documentos que necesitan atención. El borrador de sesión sobrevive a navegar entre vistas, pero no a reiniciar la aplicación si no se guarda.

Fuentes: [casos de uso Saved](../crates/application/src/saved_formations.rs#L1), [migración 003](../crates/persistence/migrations/user/003_saved_formations.sql#L1), [contador persistido](../crates/persistence/migrations/user/004_formation_member_counter.sql#L1), [sesión frontend](../frontend/src/formationSession.ts#L9).

**Limitación previa encontrada:** el borrador y el evaluador aceptan `ProfileNinja.opponent`, pero `insert_formation_members` no lo escribe en SQLite y `read_formation` reconstruye el perfil sin ese campo; al deserializar vuelve a `None`. Por tanto, el round-trip SQLite no conserva actualmente ese contexto opcional. Los tests de round-trip existentes usan perfiles sin oponente y no certifican este caso. No se ha corregido dentro de este análisis. Antes de prometer paridad borrador/Saved con contexto de oponente, hace falta una corrección separada de persistencia y su regresión; no basta con cambiar el comparador.

Fuentes: [escritura SQLite](../crates/persistence/src/user_data.rs#L566), [lectura SQLite](../crates/persistence/src/user_data.rs#L630), [test de round-trip existente](../crates/persistence/tests/user_data.rs#L982).

## 2. Contexto real que se resuelve y frontera actual

### Recorrido de evaluación

`application::formation::evaluate` valida y resuelve selecciones contra un `CatalogueSnapshot`. Rechaza composición inválida o Ninja desconocido. Si un loadout contiene referencias irreproducibles, informa del problema y omite **ese loadout completo**, sin repararlo; no debe confundirse con un loadout vacío conocido. Un awakening no disponible deja sin evaluar las aportaciones propias del Ninja, aunque el miembro sigue siendo receptor de sus aliados y de las fuentes reproducibles.

`engine::formation::evaluate_formation` construye todos los Actors conocidos, evalúa cada fuente una vez contra todos ellos y distribuye el ledger por receptor **antes de resumirlo**. Las fuentes son el Ninja resuelto para su awakening, su Equipment y sus Accessories. No evalúa cada Ninja aisladamente para luego sumar resultados.

Los miembros se crean con `active = true`, `alive = true` y equipo `player`. El Builder no proporciona controles de vida/actividad ni valores de HP actual; esta es una evaluación estática con esas premisas, no un estado real de combate.

Fuentes: [preparación y evaluación de aplicación](../crates/application/src/formation.rs#L604), [evaluación conjunta](../crates/engine/src/formation.rs#L265), [partición por receptor](../crates/engine/src/formation.rs#L463).

### Matriz de capacidades

| Selector o condición              | Qué sabe hoy Formation Builder                                | Resultado utilizable                                                                                                |
| --------------------------------- | ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Self                              | Actor fuente y receptor exactos                               | Resuelto, si el efecto es estático y compatible                                                                     |
| All allies                        | Equipo, miembros modelados e `include_self`                   | Resuelto para esos miembros; no incluye un resultado inventado para Main                                            |
| Nature en `target.natures`        | Nature concreta de cada perfil                                | Fire aplica a Fire; no a Water ni a `NONE`                                                                          |
| Class/rol                         | `Actor.role`, procedente del catálogo                         | Resuelve Vanguard/Assaulter/Support                                                                                 |
| Combat type                       | Taijutsu/Ninjutsu/Genjutsu, si está registrado                | Se filtra con el valor real; no equivale a rol                                                                      |
| Gender, identidad, grupos curados | Atributos del Actor disponibles en catálogo                   | Filtros combinados; género/tipo ausentes no se inventan y grupos solo si están registrados                          |
| Main-only                         | Ningún Actor Main                                             | Sin receptor modelado; no afirmar que Main no recibiría nada en el juego                                            |
| All allies con `quantity`         | Número limitado y universo potencial, no elección concreta    | Solo aplica si cubre todo el pool potencial: 5 incluyendo fuente, 4 excluyéndola; en otro caso `QUANTITY_SELECTION` |
| Highest/lowest HP, Attack, etc.   | Selector y candidatos estables, pero no valores/ranking final | `RANKING_SELECTOR`; no elige un miembro real                                                                        |
| Random                            | Candidatos, cantidad y regla                                  | Pendiente; no hay valor esperado ni receptor elegido                                                                |
| HP threshold, otras `conditions`  | Regla estructurada                                            | No se ejecutan; cualquier `conditions` no vacío bloquea la aplicación estática                                      |
| After Skill/Critical, eventos     | Trigger y acciones                                            | Pendiente; sin timeline ni simulación                                                                               |
| Chance, duración, timing          | Probabilidad, lifetime y timing registrados                   | Se conservan; chance inferior a 100, lifetime no permanente o timing no inmediato no se convierten en estáticos     |
| Enemies                           | No hay formación enemiga ni Actors enemigos                   | Efecto original conservado con contexto enemigo pendiente                                                           |
| Reducción de Control Rate enemiga | Equivalencia defensiva canónica acotada                       | Puede producir CC Resistance equivalente en receptores aliados; ver sección 13                                      |
| Normal Attack / Skills            | Definiciones y acciones                                       | Se registran como escenarios; no se ejecutan                                                                        |
| PATCH_SKILL                       | Patches resueltos/documentados                                | Warning pendiente, no una skill ficticia aplicada                                                                   |
| Stats finales y caps efectivos    | Ledger, catálogo de caps y relaciones conocidas/desconocidas  | No hay fórmula final, clamp ni total final de juego                                                                 |

Fuentes: [`target_candidates`](../crates/engine/src/lib.rs#L353), [`static_blocker` y aplicación](../crates/engine/src/lib.rs#L404), [quantity](../crates/engine/src/lib.rs#L238), [Skills/Normal Attack](../crates/engine/src/lib.rs#L699), [final stats pendientes](../crates/engine/src/lib.rs#L888), [tests de selectores](../crates/engine/tests/formation.rs#L502), [tests quantity/ranking](../crates/engine/tests/formation.rs#L661).

Dos precisiones importantes:

1. Lo anterior resuelve Nature/Class cuando están en el **selector canónico**. Una condición opaca que mencione Nature dentro de `conditions` no pasa a estar implementada solo porque conocemos la Nature. El comparador no debe crear un segundo evaluador de condiciones.
2. Incluso si solo hay un candidato visible, highest/lowest sigue bloqueado actualmente. Los Actors no llevan HP/Attack efectivos ni estado de combate, y la política no deduce rankings usando atributos base, contribuciones o posición visual.

`NO_TARGETS` significa «ninguno de los Actors modelados cumple este selector», no siempre «efecto desconocido» ni «nadie en el equipo real». Si el filtro requiere un atributo que falta en catálogo, hay información insuficiente; no debe venderse como una ausencia demostrada. La propuesta debe conservar la razón canónica y la disponibilidad de los atributos.

## 3. Estructuras y resultados existentes reutilizables

| Estructura                                 | Utilidad para comparación                                                   |
| ------------------------------------------ | --------------------------------------------------------------------------- |
| `ManualFormation` / `ManualNinjaBuild`     | Receta por valor, incluidos todos los miembros y selecciones                |
| `CatalogueSnapshot` / `CatalogueIdentity`  | Un mismo catálogo para evaluar A y B; invalidación por revisión             |
| `FormationInput` / `FormationMemberInput`  | Entrada conjunta con Actors reales y loadouts reproducibles                 |
| `FormationContribution`                    | Arista fuente → receptor, `ContributionSource` y `LedgerEntry` intactos     |
| `MemberEvaluation.received`                | Índices del ledger global que recibe ese miembro                            |
| `FormationSummaryRow` / `SummaryGroup`     | Subtotales compatibles por receptor; own/ally, origen y desglose por fuente |
| `FormationConditional`                     | Una ocurrencia pendiente por fuente, no una copia por receptor              |
| `own_conditional` / `ally_conditional`     | Referencias para mostrar pendientes propios y de aliados candidatos         |
| `FormationImmunity`                        | Fuente y receptor para inmunidades Ninja/Equipment/Accessory                |
| `NinjaEvaluation.resolved`                 | Talento efectivo, awakening groups, skills, normal attack y provenance      |
| Resultados Equipment/Accessory             | Loadouts, bonus activos, stages efectivos, pares y previews canónicos       |
| `EvaluationResult`                         | Applied/inactive/unresolved, ledger y evidencia de equivalencias defensivas |
| `FormationEvaluationDto`                   | Presentación existente por miembro, pending registry y issues               |
| `NinjaBuildView` / `viewOfFormationMember` | La UI ya distingue el resultado recibido de un miembro en formación         |

Fuentes: [contratos del engine](../crates/engine/src/formation.rs#L129), [DTOs de aplicación](../crates/application/src/formation.rs#L461), [read model frontend](../frontend/src/ninjaView.ts#L82).

El DTO actual es útil como presentación, pero **no como entrada numérica del diff**: sus valores están formateados y sus índices son locales a esa evaluación. El adaptador debe consumir el resultado tipado del engine y obtener magnitudes de `LedgerEntry`, no parsear strings ni recorrer JSON de Technical.

`ally_conditional` identifica candidatos por filtros estables. No certifica que reciban el efecto, ni calcula su activación. El registro global de pendientes incluye también efectos enemigos y acciones que no deben desaparecer al mostrar perfiles de miembros.

## 4. Problemas conceptuales que debe resolver la ampliación

### Aportado no significa recibido

Ninja comparison describe contribuciones del Ninja/build y perfiles simbólicos de sus destinatarios. Un miembro de formación puede recibir de **todas** las fuentes de la formación. No basta con tomar su `ManualNinjaBuild` y ejecutar `normalize_ninja`: eso pierde los aliados. Tampoco se puede pasar el ledger de una fuente de formación a ese adaptador, que normaliza su receptor a `SELF` y mezclaría varios miembros.

### La distribución no es un total escalar

Un vector de contribuciones por miembro conserva quién recibe +100 y quién +20. Una suma 120 pierde esa información. Ni un promedio ni una ordenación de mayor a menor debe convertirse en sustituto de identidad o en ganador. Los valores siguen siendo contribuciones, no atributos/combat stats finales.

### Identidades locales no son correspondencias A/B

`member_id = 1` de A y `member_id = 1` de B pueden referirse a Ninjas distintos. La posición 1 no es una posición mecánica. Incluso compartir un `character_id` no autoriza automáticamente un diff numérico individual. El modo global compara inventario/composición/distribuciones; el modo individual requiere elección explícita.

### Conocer los destinatarios no activa los eventos

Se puede saber que un efecto condicional sería elegible para dos miembros Fire sin saber si se activó. Hay que separar cobertura conocida, selección pendiente y activación dinámica. No etiquetar todas esas situaciones como `UNKNOWN`, pero tampoco sumarlas al perfil recibido estático.

### No reutilizar acumuladores demasiado amplios

`EvaluationResult.totals` agrupa por Actor/stat/operación, y `summarize_entries` conserva operación/stacking/cap pero no todos los qualifiers de acciones. Para el comparador hay que partir del ledger y recuperar metadata de acciones. Las sumas del Builder son útiles como control de paridad en sus límites, no como sustituto de `NumericComparisonKey`.

Fuentes: [normalización Ninja actual](../crates/engine/src/comparison/adapters.rs#L307), [Facts y receptor normalizado](../crates/engine/src/comparison.rs#L98), [summary canónico](../crates/engine/src/equipment_build.rs#L308), [totals del evaluador](../crates/engine/src/lib.rs#L103).

## 5. Arquitectura propuesta

Ampliar el sistema de comparación con un **adaptador contextual de Formation** y un resultado compuesto. No añadir una segunda implementación de reglas del juego ni obligar a una formación entera a ser un `NinjaBuildResult`.

```mermaid
flowchart TD
  S[Builder o Saved Formation] --> C[Captura por valor de ManualFormation]
  C --> R[Resolución A y B con un CatalogueSnapshot]
  R --> Q[Scope común: Talents only o Full formation]
  Q --> E[Evaluador canónico de Formation]
  E --> A[Adaptador contextual]
  A --> M[Perfiles recibidos por miembro]
  A --> P[Registro de efectos y procedencia]
  A --> D[Distribuciones y cobertura reales]
  R --> T[Talentos resueltos y acciones originales]
  T --> B[Proyección nominal certificada y políticas por cobertura]
  B --> K[Package por perfil de receptor]
  K --> F
  M --> X[Selección explícita de miembro A y B]
  X --> N[Diff numérico y semántico común]
  P --> F[Diff semántico común]
  D --> U[Vista Formation A y Formation B]
  F --> U
  N --> V[Vista Member vs Member]
```

Responsabilidades propuestas:

- **Domain:** conservar `ManualFormation`; no guardar resultados ni comparación en el modelo de juego.
- **Engine comparison:** adaptador de fuentes y contexto que consume los talentos/acciones resueltos y `FormationEvaluation`. Produce Package por perfil y Applied por receptor con el mismo registro de procedencia. Reutiliza `diff`/`semantic_diff`, la proyección nominal de `strategic::impact` y el targeting canónico; no duplica condiciones ni reglas de bonus. Ver la distinción entre evidencia estratégica y claves de comparación en la sección 19.
- **Application:** captura/clone, fuentes Builder/Saved, scope, resolución de referencias, preparación compartida con `application::formation`, metadatos/labels/assets y una evaluación de cada lado por revisión.
- **Tauri:** comandos de captura/evaluación sobre el mismo `Arc<CatalogueSnapshot>`, fuera del Generator gate; sin escrituras de usuario.
- **Frontend:** ampliar sesión/acciones A/B y usar una vista Formation compuesta. Compartir filas, badges, Details y semántica con Compare actual; representación de distribución específica de formación.

La familia Formation necesita un envelope propio —por ejemplo una nueva variante del resultado de comparación—. Añadir `FORMATION` a `Domain` por sí solo no resuelve el problema. Hoy `Facts.contribute` asigna `SELF` o `WEARER`; debe introducirse un punto de normalización de **receptor explícito** reutilizable. Para Member vs Member ambos perfiles se vinculan a un token común `SELECTED_MEMBER`; los IDs originales quedan en provenance. Para el modo global no se sustituye todo por ese token.

Scope no debe ser una preferencia visual que filtre cifras ya sumadas: determina qué fuentes entran en la evaluación. A y B se comparan bajo el **mismo scope**. Cambiarlo reevalúa copias de las mismas recetas capturadas, no recaptura el Builder.

La perspectiva selecciona qué lectura se hace de esas fuentes: Package consulta un receptor lógico definido por predicados; Applied consulta los miembros reales; Members compara dos receptores reales elegidos manualmente. Package no se reconstruye sumando el ledger recibido de Applied.

## 6. Snapshot y DTO propuestos

Los nombres siguientes son conceptuales, no contratos implementados. Conviene separar selección inmutable, evaluación derivada y petición de diff:

```text
FormationSelectionSnapshot
  version
  formation: ManualFormation                 // copia completa, incluidos huecos y contador
  origin: Builder | SavedFormation
  capturedName, capturedAt, capturedCatalogue
  savedId?: metadata                         // nunca una referencia viva para reevaluar

FormationComparisonRequest
  a?, b?: FormationSelectionSnapshot
  scope: TalentsOnly | FullFormation          // común a ambos lados
  selectedMembers?: { a: MemberId, b: MemberId }

EvaluatedFormationSnapshot
  selection
  evaluatedCatalogue, scope
  composition: roleCounts, natureCounts, occupied, capacity
  members: ResolvedMemberProfile[]
  effects: SourceEffectOccurrence[]           // una por fuente/ocurrencia
  distributions: StatDistribution[]
  package: PackageProfile                    // fuentes compatibles por perfil lógico; sección 19
  basisProjections: BasisProjection[]         // referencias a raw, no nuevas fuentes acumulables
  teamPolicies, enemyPolicies                 // referencias al registro, no copias sumables
  issues, availability, warnings
  modeledUniverse: editable members; Main excluded

ResolvedMemberProfile
  memberId, displayPosition, identity/portrait
  actualTraits: nature, role, gender?, combatType?, groups
  capturedBuild
  receivedFacts                              // numéricos compatibles + parts
  receivedImmunities
  eligiblePendingRefs                        // no contribuciones aplicadas
  sourceEffectRefs, loadoutFacts, bonusFacts
  completeness/availability                  // por fuentes y, cuando sea posible, por clave

SourceEffectOccurrence
  occurrenceRef, sourceMemberRef, ContributionSource
  structuredEffect                           // condiciones/acciones originales completas
  evaluationReasons
  appliedRecipientRefs
  eligibleCandidateRefs
  recipientResolution                        // resolved / selection pending / unmodeled
  activationResolution                       // static / event / conditional / unsupported
  comparisonBasis                            // direct / defensive equivalent, si corresponde

StatDistribution
  mechanicalKey                              // stat, operación, stacking, cap, qualifiers
  cells: { memberRef, knownValue?, parts, knowledge }[]
  appliedCoverage, candidateCoverage, completeness
  policyRefs
```

`FormationMemberSnapshot` debe ser una **vista derivada del snapshot padre evaluado**, identificada por miembro, catálogo y scope. No copiar solamente su build ni aceptar un resultado que siga conectado al Builder. Para caché basta con receta/scope/catalogue; cambiar la pareja de miembros no exige reevaluar toda la formación.

Dos dimensiones de estado evitan mezclar causas:

| Dimensión                         | Ejemplos                                                                                                           |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Conocimiento de magnitud estática | Completa/aplicada, ausencia conocida, subtotal conocido incompleto, desconocida, no disponible                     |
| Resolución de efecto/destinatario | Aplicado al miembro, no elegible, elegible pero selección pendiente, activación dinámica, destinatario no modelado |

Se pueden reutilizar `APPLIED / ABSENT / UNKNOWN / UNAVAILABLE` para las celdas comunes, añadiendo un indicador explícito de **subtotal/completitud** en el envelope. No hace falta convertir cada condición dinámica en una celda `UNKNOWN`. Si una fuente rota podría aportar una stat desconocida, el subtotal visible no permite declarar el total completo ni usar un cero implícito.

Los snapshots congelan **selecciones**, no una copia perpetua del catálogo. Como en Compare actual, una nueva revisión reevalúa A y B juntas, mantiene las recetas y comunica el cambio de revisión. Los resultados antiguos no se comparan con otros nuevos. Source Saved tiene que resolverse por el repositorio de formaciones y copiar sus valores, no reutilizar accidentalmente el `Saved` de Ninja por tener ambos un ID entero.

Para permitir inspeccionar una Saved Formation con problemas, capturar sus valores almacenados mediante lectura de repositorio y conservar los issues; no utilizar Load como sustituto de capture, pues Load rechaza esos documentos. Una composición inválida o un Ninja desconocido impide la evaluación canónica conjunta: se conserva la captura y se presenta como no disponible, sin evaluar silenciosamente una formación distinta con miembros eliminados. Una build parcial reproducible sigue siendo válida.

Fuentes del patrón existente: [SelectionSnapshot](../crates/application/src/comparison.rs#L74), [capture](../crates/application/src/comparison.rs#L300), [compare](../crates/application/src/comparison.rs#L814), [identidad de catálogo](../crates/application/src/catalogue.rs#L94).

## 7. Contribuciones por miembro y agregados válidos

El modelo útil es un grafo **fuente → receptor**, con una arista por contribución aplicada y referencias a la ocurrencia de efecto. Un buff a cuatro aliados tiene una ocurrencia semántica y cuatro recepciones. No son cuatro talentos ni cuatro bonus distintos.

Para cada miembro, construir un perfil recibido a partir de `received` y del ledger global. Conservar en cada `Part`:

- miembro fuente y miembro receptor;
- own/ally y origen Ninja/Equipment/Accessory;
- ability/awakening group o set/pieza/threshold/par/stage;
- efecto y acción original, qualifiers, cap/stacking y base directa/equivalente.

Sumar solo dentro de una clave mecánica aditiva compatible y un receptor concreto. Ejemplo: +20 a todos +15 al Assaulter Fire produce +35 recibido por ese miembro si los dos efectos están certificados como estáticos y compatibles; los demás reciben +20. Un selector highest Attack no autoriza ese +15 en ningún miembro hasta resolver la elección, aunque su magnitud se conozca.

El selector ya resuelto no debe impedir sumar dos recepciones equivalentes. Nature/rol y el selector original quedan en el desglose y en cobertura; las restricciones que **siguen** cualificando la magnitud, el contexto enemigo y metadata de acciones permanecen en la clave. No borrar todos los qualifiers indiscriminadamente para lograr más deltas.

### Agregación de una formación

| Agregado                                                                                 | Propuesta                                                                                  |
| ---------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Vector por miembro                                                                       | Principal; conserva identidad y distribución                                               |
| Número de receptores aplicados                                                           | Sí, con denominador explícito de miembros modelados y valor/clave concreta                 |
| Candidatos de un efecto pendiente                                                        | Sí, separado de receptores aplicados                                                       |
| Grupos de miembros con mismo valor y mecánica                                            | Sí, sin perder nombres ni desglose                                                         |
| Conteo de roles/Natures/bonus activos                                                    | Sí; hechos discretos                                                                       |
| Mínimo/máximo de contribución compatible entre miembros                                  | Posible agregado descriptivo secundario, solo con celdas completas; no stat final ni score |
| Promedio                                                                                 | Fuera de V1; oculta distribución y puede sugerir eficacia                                  |
| Suma entre miembros                                                                      | No como valor comparativo principal ni delta global de stat                                |
| Suma de multiplicadores, caps incompatibles o distintas operaciones                      | No                                                                                         |
| Un buff de equipo multiplicado por número de miembros para contarlo como magnitud propia | No                                                                                         |

«3/4 cubiertos» debe decir qué se cuenta: por ejemplo «3 de 4 miembros modelados reciben una contribución estática de CC Resistance en esta clave». No confundir ausencia de contribución con inmunidad, ausencia de stat del juego o falta absoluta de protección.

## 8. Composiciones diferentes: comparación sin correspondencias ficticias

En Overview se comparan recuentos e inventarios: 3 Support → 1 Support; 1 Assaulter → 2 Assaulter; 0 Vanguard → 1 Vanguard. También Ninjas presentes/ausentes, Natures y awakenings.

Es válido detectar que un mismo `character_id` está en ambos inventarios para describir un cambio de Nature/awakening; eso **no selecciona una pareja numérica**. Un cambio de orden no debe figurar como cambio mecánico. Los IDs locales y `next_member_id` tampoco son diferencias de stats.

En Applied Stats, A y B tienen listas independientes de miembros. No hay filas `Member 1 A | Member 1 B`. Pueden ordenarse por nombre o por el orden visual de cada captura, siempre identificando a cada Ninja. Los grupos por rol son filtros de distribución, no emparejamientos por rol. En Package sí existen filas A/B numéricas por **el mismo perfil de cobertura**, como Fire, cuando ese perfil determina una magnitud compatible; eso no empareja miembros.

Efectos idénticos de fuentes distintas pueden reconocerse como capacidad compartida con el diff semántico multiset; aun así, sus proveedores y receptores se muestran por lado. Un «mismo efecto» no significa «misma red de buffs». Los cambios de proveedores/cobertura son hechos separados. No crear una pareja `Modified` arbitraria cuando hay varias ocurrencias ambiguas.

## 9. Diseño de Formation vs Formation

La comparación general incluye Package, desarrollado en la sección 19, y Applied Formation. Para Applied se comparan tres planos relacionados:

1. **Composición y configuración:** miembros, roles, Natures, awakenings, completitud e issues.
2. **Recepción estática:** distribuciones por clave compatible y cobertura efectiva de miembros modelados.
3. **Políticas y acciones:** buffs/debuffs, inmunidades y efectos de equipo/enemigos, incluidos eventos y selecciones pendientes.

Ejemplo de Applied Stats:

```text
CC Resistance · additive percentage points

A                                   B
Ninja A  +25                         Ninja E  +40
Ninja B  +25                         Ninja F  +40
Ninja C  +25                         Ninja G    0 · no contribution
Ninja D    0 · no contribution        Ninja H    0 · no contribution

Applied coverage: 3/4                Applied coverage: 2/4
Details: sources and coverage rules for each member
```

No mostrar debajo «75 vs 80 → +5». Sí mostrar «cobertura aplicada 3/4 → 2/4» y listar las magnitudes/distribuciones. Un delta de recuentos es descriptivo, no ganador. En formaciones con distinto número de miembros deben verse ambos denominadores.

`team-wide` se representa como una política de fuente que puede tener recepciones reales en varios miembros, no como un quinto receptor virtual. `enemy-wide` conserva el efecto original y su cobertura declarada; sin Actors enemigos no se muestra como debuff aplicado a enemigos concretos. Las equivalencias certificadas pueden aparecer en los perfiles aliados, sin sumarse de nuevo como ventaja enemiga.

Changes será un resumen factual: cambios de composición, perfiles/distribuciones diferentes, capacidades añadidas/retiradas/modificadas, cobertura y pendientes. No debe contar cada arista de un mismo buff como un efecto nuevo. `Only differences` debe considerar también proveedores y cobertura: una regla compartida con receptores distintos tiene una diferencia relevante.

## 10. Diseño de Member vs Member en contexto

El usuario elige manualmente dos portraits/nombres, uno de A y otro de B. Puede elegir roles distintos. La UI mantiene visibles formación y scope de procedencia; el título debe decir **«Contribuciones recibidas en esta formación»**.

Recorrido:

1. Resolver/evaluar ambas formaciones con el mismo catálogo y scope.
2. Extraer el perfil recibido del miembro seleccionado de cada una.
3. Vincular ambos receptores a `SELECTED_MEMBER` para el diff común, preservando los IDs originales en el desglose.
4. Comparar claves compatibles con delta **B − A**, neutral y sin interpretación de bueno/malo.
5. Mostrar own vs recibidas de aliados en Details, inmunidades y pendientes elegibles por separado.

Se reutilizan `NumericFact`, `NumericDifference`, `SemanticDifference`, `Part`, reglas de compatibilidad y UI de filas/Details. El adaptador contextual debe evitar `self_nature_options` y las hipótesis configurables del Ninja base: cada lado tiene una sola Nature concreta en la receta.

Las magnitudes de efectos dinámicos o con receptor no decidido pueden compararse como reglas/magnitudes conocidas, pero no mezclarse con el total estático recibido. Por ejemplo: «Ninja X es candidato al buff del aliado con menor HP; recepción pendiente». La formación no certifica que X sea el seleccionado.

`Open in Formation Builder` abre una copia de la formación capturada y selecciona el miembro; no guarda. Si se ofrece `Open in Ninja Builder`, debe aclarar «solo la build propia; no incluye buffs recibidos de la formación». No exportar recepciones de aliados como stats estáticas de una Ninja Build.

Cambiar A/B o reemplazar una captura invalida/revalida la elección manual aunque el nuevo documento reutilice el mismo número de `member_id`. Swap intercambia también las selecciones explícitas; Clear las elimina.

## 11. Viabilidad de Talents only

**Viable sin un nuevo evaluador.** El evaluador estático ya aplica únicamente los efectos del talento resuelto; Normal Attack y Skills se registran como escenarios aparte.

Definición propuesta:

- Incluir talento base y grupos de talento efectivos para el awakening elegido, tras Add/Replace/Remove canónicos.
- Incluir sus efectos estáticos, pendientes, inmunidades y equivalencias defensivas certificadas.
- Evaluar contra todos los Actors reales: Nature, rol, género/tipo/grupos disponibles, `include_self` y contexto opcional ya capturado.
- Excluir contribuciones y semántica de Equipment/Accessories, además de Normal Attack y Skills de este scope. No denominar «talentos» al conjunto de todas las habilidades del Ninja.
- No incorporar atributos de catálogo/growth como contribuciones de talento ni como valores para ordenar HP/Attack.

Implementación futura mínima: evaluar una copia derivada de `ManualFormation` con loadouts **vacíos conocidos**, manteniendo perfiles e identidades. Con `Some(empty_loadout)` se distingue exclusión deliberada de `None`, que actualmente indica loadout irreproducible. Filtrar el registro de efectos por `NinjaAbility::Talent` y `TalentAwakening`; no filtrar solo por `origin = Ninja`, porque eso incluiría Skills/Normal Attack pendientes.

La receta capturada conserva los loadouts originales para un eventual cambio de scope; no se vacía el Builder ni el snapshot. Una referencia de gear roto queda como información de configuración excluida y no invalida las magnitudes de Talents only. Ninja desconocido, composición inválida o awakening irreproducible sí afectan al scope.

Conviene compartir la preparación tipada entre Application Formation y Comparison para no duplicar resolución de catálogo. No hace falta clonar/editar definiciones de Ninjas ni recalcular awakening en el comparador. Los `PATCH_SKILL` pendientes no se aplican; en Talents only se explican como una operación sobre habilidad fuera del scope si es relevante para el diagnóstico.

Límite deliberado: «red de cuatro Ninjas» significa hasta cuatro **miembros modelados**; Main continúa fuera. Talents only no mejora por sí mismo la resolución de quantity, ranked selectors o condiciones dinámicas.

Fuentes: [resolución de awakening](../crates/engine/src/lib.rs#L276), [aplicación de talento y eventos separados](../crates/engine/src/lib.rs#L699), [NinjaAbility y provenance](../crates/engine/src/ninja_build.rs#L46).

## 12. Viabilidad de Full formation

**También viable con el evaluador actual**, conservando la misma captura, adaptador y UI. Cambia la selección de fuentes, no la definición de comparación.

Full añade:

- Seis piezas de Equipment y ocho Accessories por miembro, con selecciones concretas y builds parciales.
- Stats propias de piezas, efectos e inmunidades de bonus, thresholds 2/4/6, pares y bonus de ocho.
- Auras de gear hacia otros miembros según los mismos Actors y selectores; no limitarse al propietario.
- Semántica de todas las habilidades del Ninja, con Skills/Normal Attack como escenarios, nunca ejecutadas.
- Loadouts/bonus por miembro y previews canónicos; nada de un set de seis piezas juntando piezas de varios miembros.

Ya existen regresiones para auras Equipment/Accessory, Nature en gear, el mismo set en dos fuentes sin colisiones e inmunidades de los tres orígenes. Full amplía sobre todo superficie de presentación, disponibilidad y provenance, no las reglas de juego.

Puntos a cerrar antes de esta fase:

1. Agregar disponibilidad de fuentes entrantes. Un aliado con gear roto puede dejar desconocidas contribuciones potenciales al miembro inspeccionado; no basta con mirar los issues de ese receptor.
2. Conservar metadata fina de acciones al normalizar, por encima de los summaries formateados.
3. Completar la recolección de evidencia defensiva de gear; ver sección 13.
4. Validar tamaño de respuesta y latencia con dos formaciones completas. Technical puede seguir bajo demanda; no incluir todo su JSON en cada refresh.

Fuentes: [auras de Equipment](../crates/engine/tests/formation.rs#L865), [auras de Accessories](../crates/engine/tests/formation.rs#L1051), [inmunidades por origen](../crates/engine/tests/formation.rs#L1188).

## 13. Reutilización del comparison engine actual y ajustes necesarios

| Elemento actual          | Reutilización / ajuste propuesto                                                                                                  |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------------- |
| Captura inmutable        | Mismo principio y copia antes del primer `await`; nueva receta/fuente Formation                                                   |
| Un CatalogueSnapshot A/B | Reutilizar el patrón; no ejecutar dos IPC independientes con revisiones distintas                                                 |
| `NumericComparisonKey`   | Conservar stat canónica, operación, stacking, cap y qualifiers; parametrizar receptor y contexto resuelto                         |
| `Facts.contribute`       | Reutilizar acumulación compatible mediante una entrada con receptor explícito; no pasar todos los miembros como SELF/WEARER       |
| `diff` y celdas          | Reutilizar en pareja explícita de miembros y hechos escalares válidos; nunca sobre un total del equipo                            |
| `semantic_diff`          | Reutilizar multiset, Added/Removed/Modified/Unchanged y changed fields; contextualizar source units y cobertura por lado          |
| Coverage                 | Mantener regla declarada y añadir conjunto real de miembros elegibles/aplicados; no enumerar Natures alternativas                 |
| Recipient distribution   | Usar ledger real como prioridad; mantener pendientes/candidatos donde la elección no se resuelve                                  |
| Proyecciones simbólicas  | Útiles para explicar magnitud y escenarios pendientes; no sustituir actores reales ni sumar escenarios como recepción garantizada |
| `self_nature_options`    | No utilizar como cálculo principal en Formation; la asignación ya está fijada                                                     |
| Effects/Actions          | Reutilizar semántica completa, acciones, triggers, duración, chance/scope y conditions; filtrar por scope                         |
| Inmunidades              | Usar `FormationEvaluation.immunities`, que ya une tres orígenes; mantenerlas separadas de CC Resistance                           |
| Loadout/Bonuses          | Reutilizar facts y previews por miembro, sin emparejar slots entre Ninjas distintos automáticamente                               |
| UI Changes/Stats/Details | Reutilizar piezas; añadir contenedor/distribución de Formation. No forzar una tabla A/B de Ninjas no relacionados                 |

### Equivalencias defensivas

La regla numérica certificada hoy en `defensive.rs` es reducción de Control Rate enemiga → contribución equivalente de CC Resistance aliada, bajo sus restricciones. Además existe `strategic::impact`, que ya proyecta Damage/Avoid y Final Damage ofensivos/defensivos como puntos nominales de capa; la sección 19 incorpora esta reutilización al diseño. No son conversiones arbitrarias entre todas las stats defensivas. Inmunidades siguen siendo otro concepto.

Para un efecto universal, el evaluador puede generar una entrada equivalente por Actor aliado incluso sin Actors enemigos. Para una reducción restringida, `apply_opponent_context` solo aporta el equivalente a receptores cuyo `ProfileNinja.opponent` cubre el selector enemigo. Conocer la Nature del aliado **no** revela la Nature del enemigo.

El adaptador de miembro debe marcar `comparisonBasis = defensive equivalent` sobre la **entrada existente**, no generar otra. El efecto enemigo original permanece en Effects/breakdown. Si el lado B aporta CC Resistance directamente, se pueden comparar las magnitudes recibidas compatibles conservando el tipo de evidencia y cualquier qualification aún necesaria. No sumar de nuevo el raw Control Rate como una segunda protección.

Hay dos detalles reales para Full:

- `FormationEvaluation.defensive_equivalences` reúne actualmente las de los resultados Ninja; los resultados gear también conservan su propio `evaluation.defensive_equivalences`, pero no se incorporan a ese registro raíz. Las contribuciones universales que ya generaron sí viajan en sus ledgers. El adaptador debe reunir esa evidencia desde los tres resultados para etiquetar correctamente sin duplicar números.
- El recorrido gear `grant_effects_in` no llama a `apply_opponent_context`. No debe prometerse que una reducción restringida de un bonus ya se resuelve con `profile.opponent` como ocurre para Ninja. Si se amplía ese comportamiento, sería una corrección/capacidad canónica separada con tests y paridad Builder; el comparador no debe aplicarla solo por su cuenta.

Fuentes: [regla defensiva](../crates/engine/src/defensive.rs#L1), [evaluación Ninja contextual](../crates/engine/src/ninja_build.rs#L166), [recorrido gear](../crates/engine/src/equipment_build.rs#L184), [recolección de formación](../crates/engine/src/formation.rs#L449), [proyección defensiva del comparador](../crates/engine/src/comparison/profiles.rs#L133).

### Semántica y disponibilidad

No reutilizar sin más `Facts.effect` para el total recibido: hoy también registra `profile_contributions` simbólicas. El nuevo adaptador necesita separar «registrar semántica» de «generar perfil emitido». Así no añade un efecto de aliado una vez al ledger recibido y otra a la proyección simbólica.

Los estados globales `evaluable`/`unknown_stats` actuales resultan demasiado gruesos para una formación. Introducir disponibilidad en el envelope por miembro/fuente/clave, manteniendo conservador el diff común. Puede enseñarse un subtotal conocido sin habilitar un delta de total completo. Si una fuente rota no permite saber qué stats podría aportar, hay que ser conservador también con los receptores potenciales, no inventar una ausencia por stat.

Fuentes: [Facts.effect](../crates/engine/src/comparison.rs#L136), [construcción de celdas](../crates/engine/src/comparison.rs#L275), [diff semántico](../crates/engine/src/comparison.rs#L404).

## 14. UX propuesta

### Entrada y cabeceras

Añadir Compare al documento de Formation Builder y a las filas de Saved Formations. Capturar el draft entero o el documento guardado entero, independientemente del miembro seleccionado o de la pestaña abierta. No capturar una respuesta de evaluación anterior que la UI todavía esté mostrando mientras calcula otra receta.

Mantener A referencia / B alternativa como indicadores secundarios; protagonismo para nombre de formación y hasta cuatro portraits con rol, Nature y awakening. Mostrar «3/4 miembros configurados» y scope. Main puede figurar como informativo con «no evaluado», sin un quinto perfil ni una casilla seleccionable. Completar los cuatro slots no equivale a «equipo completo evaluado» incluyendo Main.

Acciones: Replace A/B, Swap, Clear, Open in Formation Builder. El selector puede reutilizar `SearchableCombobox` para Saved Formations. Abrir en Builder sigue las protecciones existentes para no perder un documento con cambios sin guardar.

### Vistas

| Vista             | Contenido principal                                                                                                    |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Overview          | Composición lado a lado, miembros/Natures/awakenings, cambios factuales, cobertura y pendientes destacados             |
| Package / Synergy | Fuentes agregadas por perfil de cobertura, matriz Nature A/B y ejes nominales certificados; restricciones explícitas   |
| Applied Formation | Una tarjeta por stat/clave o eje: distribuciones A/B con portraits y nombres, cobertura real y pendientes aparte       |
| Members           | Dos selectores explícitos de miembro; después tabla común Stat / A / B / Delta B−A con procedencia y efectos recibidos |
| Effects & Actions | Registro compacto por fuente; filtros propios/equipo/enemigos, aplicado/pendiente y progressive disclosure             |
| Loadouts          | Solo Full: grupos por miembro con piezas, stage, hovers y bonus; sin correspondencias automáticas entre filas A/B      |

Overview cumple el papel de Changes como resumen factual; no hace falta una segunda pantalla de resumen duplicada. En Members se pueden mantener los bloques Changes, Stats, Effects & Actions y Loadout & Bonuses del comparador compartido, contextualizados al miembro.

En Applied, una celda de Nature resuelta puede explicar «aplica: Fire» o «no elegible: Water», sin el badge «configurable» del Ninja base. En Package, Fire/Water son perfiles lógicos de cobertura y no afirman que exista un miembro con esa asignación. Una condición de combate muestra «pendiente de activación»; un ranking, «receptor pendiente: aliado con menor HP». Details conserva el selector mecánico completo y las razones canónicas.

Para escenarios, agrupar bajo la misma stat: baseline estático y magnitud condicional candidata, nunca dos stats independientes. En V1 no enumerar combinaciones de rankings/azar de toda la formación. La magnitud conocida se muestra aunque el receptor siga pendiente.

`Only differences` activo por defecto: ocultar categorías vacías y reglas compartidas sin cambios de cobertura/proveedor/recepción. Las distribuciones diferentes no se ocultan porque ambas formaciones tengan una regla con igual nombre. Sin pareja manual no hay flechas ni delta entre dos miembros elegidos por el sistema. Sin colores verde/rojo para «mejor/peor», sin score ni ranking.

### Componentes que conviene reutilizar

- `Media` y lookup de assets actual para portraits e imágenes.
- `FormationStrip` como referencia visual; extraer o parametrizar solo su parte de lectura, sin incorporar controles de edición a Compare.
- `Tabs`, `Modal`, confirmaciones de documentos y `SearchableCombobox`.
- `PiecePreview.LoadoutPreview`, `DetailsPopover` y `PopoverProvider` para hovers con stage capturado.
- `EffectTable`, reasons/status help e i18n de efectos existentes.
- Filas numéricas, semánticas y Details de `Comparison.tsx`, con una extracción pequeña de las piezas hoy privadas cuando realmente se reutilicen.
- `viewOfFormationMember`/`NinjaBuildView` para presentación contextual compatible, no para rehacer cálculos en React.

Fuentes: [Compare y captura frontend](../frontend/src/Comparison.tsx#L88), [FormationStrip](../frontend/src/FormationStrip.tsx#L21), [hook de evaluación](../frontend/src/useFormationEvaluation.ts#L10), [previews canónicos](../frontend/src/PiecePreview.tsx#L189), [editor/documento](../frontend/src/FormationDocument.tsx#L57).

## 15. Casos límite e invariantes

1. **Identidad:** diff de la misma receta/scope/catálogo no produce cambios; IDs de captura y timestamps no son diferencias mecánicas.
2. **Orden:** reordenar miembros no cambia distribuciones ni capacidades. Presentar nuevo orden no implica redistribución de buffs.
3. **Swap:** invierte deltas válidos B−A, Added/Removed y la pareja manual elegida.
4. **Captura:** editar, sustituir, borrar o guardar después no modifica el snapshot; captura/compare no escriben ni guardan.
5. **Revision:** ambas capturas se recalculan con el mismo catálogo. Revisión nueva no sustituye piezas ni resetea awakening/Nature.
6. **Universo:** formación vacía o parcial válida, denominadores reales; ninguna contribución inventada para huecos/Main.
7. **Nature:** Fire aplicado, Water no aplicado y `NONE` concreto; no combinar asignaciones incompatibles entre stats.
8. **Selectores combinados:** Nature + rol + `include_self` mantiene intersección real; missing gender/combat type no se rellenan.
9. **Cantidad/ranking:** conservar política conservadora aun con un solo candidato visible. No resolver HP/Attack usando las contribuciones del comparador.
10. **Dinámica:** chance, eventos, HP thresholds, duración y condiciones permanecen fuera del subtotal estático.
11. **Fuentes múltiples:** acumular solo recepciones compatibles; desglose por fuente. No sumar mismo effect/ledger dos veces.
12. **Metadata mecánica:** flat/pp/reduce/multiplier, cap policies, stacking y qualifiers incompatibles permanecen separados; caps conocidos no se aplican como fórmula final.
13. **Equipo:** mismas piezas en dos Ninjas son dos fuentes; nunca activar bonus con piezas repartidas entre miembros. Alternativas Weapon no se acumulan.
14. **Errores:** loadout roto no equivale a vacío; awakening ausente no borra al miembro como receptor. Subtotal conocido no equivale a total completo.
15. **Efectos pendientes:** una ocurrencia por fuente, con referencias a candidatos; no multiplicar el número de efectos por receptores posibles.
16. **Inmunidades:** unir fuentes de los tres orígenes, mantener procedencia y conceptos separados de CC Resistance/equivalentes.
17. **Defensivo:** equivalente existente cuenta una vez; raw enemigo queda explicativo. Contexto de oponente insuficiente sigue pendiente/desconocido.
18. **Comparaciones de miembros:** ninguna selección implícita al cambiar capturas, ni persistencia accidental por coincidencia de IDs locales.
19. **Scopes:** gear roto excluido no invalida Talents only; en Full sí puede dejar perfiles incompletos. Nunca comparar un lado Full con otro Talents sin etiquetar una operación distinta fuera de V1.
20. **Saved:** archivar contenido no necesariamente rompe referencias —el snapshot conserva definiciones archivadas para resolver selecciones—; una referencia eliminada sí requiere atención. No reparar Saved automáticamente.
21. **SQLite/opponent:** no afirmar paridad Saved/borrador con ese contexto hasta cubrir el hueco de persistencia encontrado.
22. **Efectos idénticos:** misma semántica con otro proveedor puede mantener capacidad, pero cambiar distribución/fragilidad de fuente; mostrar el cambio de proveedor sin inventar una valoración de fragilidad ni un ganador.

## 16. Plan incremental de implementación y pruebas

El plan ampliado de la sección 19.14 añade Package como entregable principal y bases nominales compartidas antes de las recepciones. Los pasos siguientes conservan los trabajos de infraestructura y regresión necesarios, con ese orden actualizado.

### Paso 0 — cerrar contratos y límites

Definir Talents only como talento resuelto + awakening groups; documentar universo sin Main y frontera canónica. Registrar aparte la corrección de persistencia `opponent` si se exige conservarlo desde Saved. No cambiar composición ni resolución ranked/quantity para facilitar Compare.

### Paso 1 — captura y preparación compartida

Añadir receta/fuente Formation por valor, snapshot versionado y scope en la petición. Compartir resolución tipada entre Builder y Comparison, con un catálogo por par. Tests de copia antes de await, Saved por valor, revisión, snapshots inmutables, sin escrituras, identidad local y referencias rotas. Si se corrige SQLite, añadir round-trip con `opponent != None` para todos los caminos que correspondan.

### Paso 2 — adaptador común de fuentes y recepción Talents only

Construir el registro de talentos/acciones resueltos y consumir `FormationEvaluation` para perfiles por receptor. El primero conserva Package aunque no haya receptor actual; el segundo certifica la recepción directa. Probar paridad de cada ledger recibido con el evaluador canónico sin gear; Nature real, roles, `include_self`, inmunidades, awakening Add/Replace/Remove y equivalencia defensiva. Asegurar exclusión de Skills/Normal Attack y de gear tanto en números como en semántica.

### Paso 3 — Package, distribución y comparación global

Comparar primero Package por perfiles Nature y bases certificadas, con términos cualificados y deltas válidos sin multiplicar por receptores. Después composición, inventarios, registro semántico y distribuciones Applied sin parejas implícitas. Tests con composiciones distintas; ejemplo +100/+20 frente a +10/+80 recibidos sin total 120/90 como resultado principal; misma regla con coberturas/proveedores distintos; reordenación; dos documentos con los mismos IDs locales y distintos Ninjas; grupos de magnitud y denominadores parciales.

### Paso 4 — Member vs Member

Usar receptor explícito y diff común. Tests para propias + buffs recibidos de varios aliados, operaciones/caps/metadata incompatibles, perfiles incompletos y ausencias conocidas. Paridad sin doble suma; pareja de roles distintos; Swap invierte deltas; cambiar captura invalida selección aunque coincidan IDs; abrir build propia no materializa buffs de aliados.

### Paso 5 — UI e integraciones V1

Cabeceras visuales, Overview, Package, Applied Formation, Members y Effects. Compare desde Formation Builder y Saved, Replace/Swap/Clear/Open, Only differences y búsqueda accesible. Tests de resultados tardíos/epoch/revisión, source/stage correctos, ausencia de autoemparejamiento, Details, imágenes/hover y lenguaje de pendientes. IPC smoke con perfil aislado y DB inalterada.

### Paso 6 — Full formation sobre el mismo núcleo

Activar fuentes gear; no crear otro diff. Cubrir auras de set y pares, stages mixtos, bonus efectivos, alternativas Weapon, partial builds, same-set/multiple-source, inmunidades y evidencia defensiva gear. Medir ambos lados completos y no serializar Technical innecesariamente.

### Regresiones existentes que deben mantenerse

- `crates/engine/tests/formation.rs`: composición, Nature/selectores combinados, quantity, pendientes, awakening, auras, summary compatible e inmunidades.
- `crates/application/tests/formation.rs`: operaciones, Saved, referencias rotas y separación de procedencias.
- `crates/persistence/tests/user_data.rs`: round-trip, identidades, transacciones y tablas Saved Formation; ampliar contexto de oponente si se corrige.
- `crates/engine/tests/comparison.rs` y `comparison_profiles.rs`: compatibilidad, identity/Swap, coverage, escenarios, operaciones y equivalencias sin duplicidad.
- `crates/application/tests/comparison.rs`: paridad/captura/revisión/read-only y previews.
- `frontend/src/FormationBuilder.test.tsx`, `Comparison.test.tsx` y `ComparisonInteractions.test.tsx`: sesiones, captura, controles y hovers.

Al implementar, ejecutar tests con cada capa y después suites Rust/frontend completas, clippy con warnings denegados, rustfmt, formato frontend, TypeScript/build, Tauri debug y smoke/IPC aislado. Usar TEMP/TMP dentro del workspace si reaparece el problema conocido, repitiendo la suite completa afectada.

## 17. V1 recomendada y exclusiones

**V1 actualizada:** Formation vs Formation Talents only; captura Builder y Saved; **Package por cobertura con matriz Nature y ejes nominales certificados**, Applied Formation con distribución recibida y Member vs Member explícito. Composición, efectos/inmunidades/pendientes con procedencia, controles A/B y mismas garantías de snapshots/revisión. Main siempre identificado como no evaluado. La sección 19 concreta el orden y los límites de esta ampliación.

En pendientes V1 muestra magnitud, regla y candidatos conocidos; no enumera el producto de escenarios de todos los selectores. Esta frontera deja usar la feature sin simular una Formation.

Dejar para después:

- Full formation y su vista Loadouts, sobre los mismos contratos.
- Escenarios explícitos avanzados de selección y comparación de redes de candidatos, sin afirmar una selección canónica inexistente.
- Main editable/evaluable: requiere ampliar el modelo del Builder y del engine, no solo Compare.
- Formación enemiga, ranking por stats reales, HP actual, turnos, triggers o probabilidades ejecutadas.
- Comparaciones cruzadas Formation vs Ninja base/build o scopes distintos.
- Alineación automática de miembros, posiciones mecánicas, recomendaciones, score o ganador.
- Persistencia/exportación de documentos de comparación y más de dos lados.
- Formation Generator/optimizador y cualquier fórmula de stats finales.

Si se decide adelantar Full, los contratos permiten hacerlo, pero no elimina los puntos de disponibilidad/metadata/persistencia indicados. Talents only debe validar las dos lecturas complementarias, Package y recepción por miembro; Applied por sí sola ya no constituye la V1 funcional propuesta.

## 18. Implicaciones futuras para Formation Generator

El snapshot evaluado y el grafo recibido pueden servir como **resultado/verificador de candidatos**, reutilizando el evaluador y las mismas claves de contribución. El diff ayuda a explicar cambios; no define por sí mismo un objetivo de optimización.

Package permitiría requisitos sobre capacidad potencial por perfil («el paquete aporta al menos 40 a un receptor Fire con estos traits»), distintos de requisitos Applied («este miembro real recibe al menos 40»). El Generator tendría que declarar qué contrato exige. Una fila Fire del paquete no certifica cobertura real de toda la formación ni una asignación de Nature simultánea óptima para todos los miembros/stats.

Un requisito «mínimo 40 de CC Resistance para la formación» es ambiguo. Debe especificar uno de estos contratos, siempre sobre contribuciones compatibles:

- Cada miembro modelado recibe al menos 40.
- Al menos N miembros reciben al menos 40; informar N y universo.
- Un miembro objetivo explícito recibe al menos 40.
- Los miembros de un rol o Nature concreta reciben un mínimo, con política explícita si el grupo está vacío.
- Cobertura de una capacidad/inmunidad concreta, separada de un mínimo numérico.

No sustituirlo por suma de contribuciones de todos los miembros. Un mínimo de baseline estático tampoco puede cumplirse con un buff cuyo selector/activación esté pendiente. Los requisitos condicionales necesitarían un lenguaje de escenarios o una aceptación explícita de elegibilidad, sin convertirse en garantías.

El miembro objetivo puede ser un Ninja fijado por el usuario o una instancia protegida de una formación inicial. «El Vanguard» puede ser ambiguo si no hay ninguno; «el Assaulter» si hay dos. **Main no puede ser objetivo hoy**, al no existir como Actor. Habrá que ampliar primero el modelo real si se desea optimizar lo que recibe Main.

El Generator tendría que buscar también composición válida, unicidad de Ninja, Nature por miembro y awakening; Full añadiría loadouts por miembro. Nature debe ser una asignación **conjunta consistente para todos los efectos**, no una elección diferente por stat. Las fuentes se influyen entre sí, por lo que los máximos individuales o filtros de Ninja aislado no certifican los mínimos recibidos de una formación.

Quedan pendientes el espacio combinatorio, pools/colecciones, miembros bloqueados, budgets/inventario si se modelan, poda segura, paginación/cancelación y cómo ordenar resultados por criterios explícitos. Un futuro orden de búsqueda no debe aparecer como «formación X% mejor». Las proyecciones/rankings no resueltos y la ausencia de Main/enemigos siguen siendo límites del verificador, no problemas que resuelva el snapshot.

## 19. Ampliación: capas nominales y tres perspectivas de Formation Comparison

Esta sección actualiza el diseño a partir de la fórmula y las precisiones funcionales aportadas por el usuario. **Package es una perspectiva principal**, no un resumen opcional de Applied. El objetivo sigue siendo comparar contribuciones controlables; conocer una fórmula de daño no proporciona ATK/DEF finales, estado de combate ni todas las fuentes externas necesarias para calcular daño.

### 19.1. Evidencia y alcance matemático de la fórmula

Fórmula comunitaria facilitada:

```text
final damage dealt × crit multiplier =
  (your ATK - enemy DEF)
  × (your Damage Rate - enemy Avoid Injury Rate)
  × Skill Growth Rate
  × (1 + (your Fury - 100) / 400)
  × (1 + Final Damage Increase - Final Damage Reduction)
```

Se conserva su notación original. Para el análisis de capas se utiliza la estructura efectiva descrita por el usuario para `Damage_formula_En.xlsx`: diferencia ATK/DEF, Skill Growth, diferencial Damage/Avoid, Fury, diferencial Final Damage y Critical como multiplicador posterior. No se despeja ni ejecuta la ecuación para producir daño final. El archivo Excel no está incorporado al workspace ni se ha inspeccionado físicamente en esta ampliación; la transcripción del usuario y los contratos existentes son la evidencia utilizada. La documentación previa del proyecto también remite a esa hoja, sin afirmar una fórmula universal verificada del servidor.

Sean `D = DR_aliado - AIR_enemigo` y `F = 1 + FD_aliado - FDR_enemigo`. Añadir X puntos a DR o retirar X puntos a AIR desplaza D en la misma cantidad nominal; lo mismo sucede con FD y FDR sobre F. Desde defensa, aumentar AIR propio y reducir DR enemigo reducen el término ofensivo del rival en X puntos; se expresa esa protección con signo positivo. Esta es una equivalencia **de desplazamiento nominal en una capa**, no de mecanismo, daño final ni eficacia relativa.

40 pp se representan como 40 en la UI de contribuciones y como 0,40 si se escribe el coeficiente decimal de la fórmula; no son un multiplicador ×40 ni «40% menos daño final». No se suman puntos de Damage/Avoid y Final Damage entre sí, puesto que pertenecen a factores distintos.

La reutilización es mayor de la identificada en la primera propuesta: `engine::strategic::impact` ya tiene `ImpactMetric`, `ImpactPart`, `NominalRestriction`, perfiles de contexto y proyecciones firmadas para estas cuatro capas y Anti-Control defensivo. Su código y tests son una base canónica existente; no hace falta volver a deducir las reglas dentro de Compare. Los bands, percentiles, cohortes, scorers y máximos de Discovery no forman parte del comparador.

Fuentes: [proyección aceptada y capas](44-strategic-impact-projection.md), [ADR-046](adr/ADR-046-strategic-impact-projection.md#L16), [métricas y restricciones](../crates/engine/src/strategic/impact/model.rs#L51), [proyección de componentes](../crates/engine/src/strategic/impact/project.rs#L234), [regresión de Damage/Avoid y Final Damage](../crates/engine/tests/strategic_impact.rs#L227).

### 19.2. Ejes canónicos, orientación y stats de origen

Nombres propuestos para el contrato de comparación; se pueden mapear a los `ImpactMetric` existentes:

| Base propuesta         | Orientación                                     | Contribución directa                                  | Proyección del mecanismo enemigo                                 | Certificación actual                                        |
| ---------------------- | ----------------------------------------------- | ----------------------------------------------------- | ---------------------------------------------------------------- | ----------------------------------------------------------- |
| `DAMAGE_AVOID_OFFENSE` | Amplificación nominal del receptor al atacar    | `+stat:damage_rate`                                   | `-stat:avoid_injury` enemigo → puntos positivos                  | Fórmula aportada y `DrAirOffensive` existente               |
| `DAMAGE_AVOID_DEFENSE` | Protección nominal del receptor al recibir daño | `+stat:avoid_injury`                                  | `-stat:damage_rate` enemigo → puntos positivos                   | Fórmula aportada y `DrAirDefensive` existente               |
| `FINAL_DAMAGE_OFFENSE` | Amplificación en la capa Final Damage           | `+stat:final_damage`                                  | `-stat:final_damage_reduction` enemigo → puntos positivos        | Fórmula aportada y `FinalDamageOffensive` existente         |
| `FINAL_DAMAGE_DEFENSE` | Protección en la capa Final Damage              | `+stat:final_damage_reduction`                        | `-stat:final_damage` enemigo → puntos positivos                  | Fórmula aportada y `FinalDamageDefensive` existente         |
| `CONTROL_DEFENSE`      | Anti-Control nominal                            | `+stat:control_resistance`                            | Reducción certificada de `stat:control_rate` enemigo             | `defensive.rs`, `AntiControl` y Compare existentes          |
| `CONTROL_OFFENSE`      | Control ofensivo                                | Control Rate propio puede mostrarse como stat directa | Reducción de CC Resistance enemiga se conserva como raw separado | **No certificado como eje compuesto; no habilitarlo en V1** |

El espejo ofensivo de Control no está oculto en otra equivalencia: `classify_stat` reconoce Control Rate y Enemy CC Resistance reduction como capacidades, pero eso no certifica su suma ni una fórmula de éxito. `strategic::impact` excluye expresamente esa composición y su test lo exige. La fórmula de daño no aporta evidencia sobre éxito de CC. Puede reservarse el concepto de base ofensiva para futuro, pero no fabricar su valor numérico.

Las cuatro bases de daño se limitan al canal **Direct** que certifica el proyecto. No extenderlas a DoT, Pierce, Reflect, shields ni tipos especiales solo porque compartan una stat o tengan «damage» en el nombre. HP/Power, Fury y Skill Growth tampoco se convierten en puntos de estas capas ni en un score. Las partes de CC mantienen `CcSuccessFormulaUnresolved`.

Fuentes: [componentes y canales nominales](../crates/engine/src/strategic/impact/model.rs#L69), [clasificación estratégica distinta de equivalencia](../crates/engine/src/strategic/classify.rs#L219), [Control ofensivo excluido](../crates/engine/tests/strategic_impact.rs#L519), [stats y aliases](../data/reference/stats.json#L61).

### 19.3. Magnitud, signo, compatibilidad y límites de coverage

Para cada acción se conserva el raw completo y se obtiene, cuando la regla lo certifique, una proyección firmada:

```text
raw: Enemy Damage Rate, ADD_PERCENT_POINTS, -35
projection: DAMAGE_AVOID_DEFENSE, +35 pp nominal

raw: Enemy Damage Rate, REDUCE_PERCENT_POINTS, 35
projection: DAMAGE_AVOID_DEFENSE, +35 pp nominal
```

La conversión de operación se realiza por una regla explícita: `ADD_PERCENT_POINTS(v)` cambia la stat en v; `REDUCE_PERCENT_POINTS(v)` en −v. Las bases anteriores usan +cambio de stat aliada y −cambio de stat enemiga correspondiente. No aplicar valor absoluto ni truncar penalizaciones: reducir AIR aliado o aumentar DR enemigo produce un desplazamiento defensivo negativo. **La certificación CC es más estrecha**: su regla actual admite la reducción enemiga reconocida, no cualquier transformación simétrica inventada.

`SignalAtom.value` ya lleva `REDUCE_PERCENT_POINTS` negado. Si se reutiliza, no volver a negarlo. El raw original debe recuperarse desde la acción, pues el átomo es una lectura derivada. No convertir `ADD_FLAT`, `MULTIPLY_CURRENT`, stacking no soportado o metadata ambigua a pp. Operaciones raw distintas solo comparten operación de base si existe esta transformación certificada; las demás siguen separadas.

Una proyección exige:

- Mismo factor/canal, unidad y perspectiva; ninguna suma transversal de ejes.
- Fuentes y acciones evaluables, con stacking aditivo compatible. Conservar buckets de cap/stacking incompatibles, sin colapsarlos para obtener un total más atractivo.
- Activación estática certificada para un subtotal estático. Chance, condiciones, duración, timing, eventos y selectors ranked/random/quantity quedan fuera de ese subtotal, aunque su magnitud raw sea conocida.
- Cobertura del receptor y, para supresiones, del **oponente de ese receptor**. En ataque el oponente es quien recibe el ataque; en defensa es quien lo realiza. Nature del aliado y Nature enemiga son variables diferentes.
- Un único contexto coherente por consulta. No sumar una supresión contra enemigos Fire y otra contra enemigos Water como si ambas cubrieran simultáneamente al mismo rival.

Una supresión `All enemies` universal puede proyectarse sin construir enemigos ficticios, como ya hace Impact. Una restringida conserva su predicado enemigo y aparece como rama cualificada si falta contexto; no se declara universal. En Applied, el `ProfileNinja.opponent` solo cubre rol/Nature/gender conocidos. No inventar identidad, grupos o combat type enemigos ausentes para completar selectores más ricos. La equivalencia CC mantiene además las restricciones de `opponent_is_covered`, aunque otros proyectores sepan representar un selector más amplio.

`NominalRestriction` ya conserva floors cero y caps del catálogo. Una reducción nominal de DR enemigo −35 no garantiza retirar 35 efectivos si el valor previo disponible era menor. Mostrar **+35 pp nominales comparables** sigue siendo correcto; afirmar +35 efectivos o daño final evitado no lo sería. Estas restricciones no convierten una magnitud nominal conocida en `UNKNOWN`: se anotan junto al valor y su desglose. Las diferencias de políticas de cap/stacking que sí impidan agregación mantienen filas distintas. No calcular clamps usando un baseline inventado.

Fuentes: [signo y stacking en extracción](../crates/engine/src/strategic/extract.rs#L216), [filtros de contexto](../crates/engine/src/strategic/impact/project.rs#L234), [restricciones](../crates/engine/src/strategic/impact/project.rs#L455), [caps/floors sin clamp](../crates/engine/tests/strategic_impact.rs#L611), [operaciones y débitos](../crates/engine/tests/strategic_impact.rs#L431).

### 19.4. Raw y proyección: procedencia y ausencia de doble conteo

`comparisonBasis` no debe seguir mezclando dos preguntas. Separar:

- **Qué dimensión comparamos:** `basisId`, por ejemplo `DAMAGE_AVOID_DEFENSE`, versión de la regla, unidad/canal y mecánica compatible.
- **Por qué esta parte pertenece a ella:** `DIRECT` o `CERTIFIED_EQUIVALENT`, regla/evidencia, referencia a la contribución raw y transformación firmada.

Una contribución conserva stat, operación y magnitud originales, miembro fuente, target real del efecto, selector/coverage, efecto/acción completos y procedencia. En un debuff enemigo, el **target raw sigue siendo enemigo**; el beneficiario de la proyección es un receptor aliado lógico o concreto. Añadir ese beneficiario no reescribe el target del catálogo.

La identidad de contribución debe incluir miembro fuente dentro de la captura, origen/unidad concreta, effect occurrence y action index, y cuando proceda pieza/par/threshold/awakening group y `via_status`. Usar solamente `effect_id` o el nombre de la stat pierde fuentes legítimas. Dos Ninjas con una cláusula idéntica aportan dos partes; una cláusula recorrida como raw, átomo, ledger y equivalente sigue siendo **una sola parte** sobre la misma base y receptor.

Regla de presentación/agregación:

1. Effects & Actions muestra el efecto raw una vez y ofrece enlaces a sus proyecciones.
2. Stats/Package muestra la base canónica y su desglose direct/equivalent. Las stats sin proyección conservan sus claves raw.
3. Una vista raw opcional puede mostrar los valores originales, pero no añadirlos al valor de la base ni contarlos otra vez en Changes.
4. Para Applied CC, si el ledger ya contiene el equivalente certificado, enlazarlo a la acción original; no sumarle otra proyección calculada desde el mismo efecto.
5. Contar effects por ocurrencia de fuente, cambios de eje por base/perfil y recepciones por miembro; no presentar esos conteos como sumables entre sí.

El código actual de Compare evita duplicidad al reconciliar perfiles simbólicos y ledger por provenance. Impact también deduplica sus átomos. Ampliar esa idea a múltiples miembros exige source member explícito y action index; copiar literalmente `same_source` del caso individual sería insuficiente. No deduplicar dos acciones reales distintas solo porque tengan el mismo valor.

Fuentes: [reconciliación actual](../crates/engine/src/comparison/profiles.rs#L210), [provenance de SignalAtom](../crates/engine/src/strategic/model.rs#L458), [regresión de duplicados](../crates/engine/tests/strategic_impact.rs#L501).

### 19.5. Misma capa sin magnitud intercambiable

| Componentes                                                   | Tratamiento                                                                                                        |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Attack buff y reducción de Defense enemiga                    | Vectores separados; sus porcentajes actúan sobre bases distintas                                                   |
| Defense buff y reducción de Attack enemiga                    | Vectores separados; +30% DEF no equivale a −30% ATK enemigo                                                        |
| Attack propio y reducción de Attack enemiga                   | Distintos sujetos y perspectiva; no cancelar como una misma stat global                                            |
| Physical Attack / Strategy Attack y defensas correspondientes | Conservar stat/unidad y canal físico/estrategia; no sumar componentes como una Defense única                       |
| Ignore Defense / Resistance to Ignore Defense                 | Magnitudes propias de una submecánica; no convertir a puntos de Defense/Attack ni a una capa de protección escalar |
| Weaken Enemy Attack / Attack Reduction Resistance             | Mantener su identidad de modelo y restricciones; el nombre no autoriza equivalencias adicionales                   |
| `stat:final_damage_received`                                  | Stat distinta sin alias a `final_damage_reduction`; no incorporarla a las bases por parecido lingüístico           |
| CC Resistance / inmunidad a CC / resistencias específicas     | Conceptos distintos; no convertir una inmunidad categórica en puntos de Control                                    |

El proyecto ya mantiene `AttackDefenseVector` sin total/band y RID como capacidad asociada. La fórmula aportada respalda mantener esa frontera: conocer la estructura `(ATK - DEF)` no proporciona las transformaciones de sus porcentajes a valores absolutos. Una comparación raw compatible de Attack A/B sigue siendo útil; lo que se prohíbe es su conversión a Defense, Ignore o «protección total».

Fuentes: [vector sin total](../crates/engine/src/strategic/impact/model.rs#L139), [componentes admitidos](../crates/engine/src/strategic/impact/project.rs#L508), [regresión ATK/DEF separada](../crates/engine/tests/strategic_impact.rs#L471), [Final Damage Received independiente](../data/reference/stats.json#L211).

### 19.6. Formation Package: función de cobertura sobre una sola recepción

Modelar el paquete como una colección de **políticas de contribución de fuentes resueltas**, no como un ledger de receptores observados. Para una clave mecánica/base compatible k:

```text
Package[k](receiverProfile, opponentProfile) =
  suma de las partes de fuentes compatibles que cubren ESE perfil
```

`receiverProfile` representa un receptor lógico, no un quinto miembro insertado en la formación. Su identidad puede quedar sin fijar, pero entonces las restricciones Self/exclude-self no se convierten en verdaderas por defecto. `opponentProfile` también puede quedar como predicado pendiente. El paquete incluye reglas, coverage y magnitudes conocidas incluso si ningún miembro actual representa ese perfil.

El registro de fuentes se obtiene de talentos resueltos para el awakening capturado y acciones canónicas, incluidos los efectos estáticos sin destinatario actual. No construirlo desde `MemberEvaluation.received`, que pierde precisamente las coberturas no usadas. No clonar cada recepción como fuente. El modelo puede expresarse como suma dispersa de términos `magnitud × predicado`, sin materializar un producto de todos los traits.

Aplicación estática y eligibilidad permanecen separadas: un efecto Fire permanente ofrece su magnitud al perfil Fire; un efecto «si HP < 50%» conserva su magnitud/condición como capacidad condicional, sin entrar en el total estático del paquete. Un efecto highest HP es una oferta para «receptor seleccionado», no una contribución incondicional para cualquier Fire. Las condiciones de activación del emisor tampoco desaparecen al consultar cobertura del receptor.

**Talents only funciona aunque las capturas tengan gear completo.** Se conserva la receta original y se excluyen deliberadamente fuentes Equipment/Accessories de Package y Applied bajo ese scope. No hace falta retirar gear del Builder ni guardar antes. El flujo es exactamente: editar Formation Builder → capturar A → cambiar Ninja/Nature → capturar B → comparar las dos copias. Compare no añade controles para montar o modificar el roster.

### 19.7. Agregación por Nature y deltas de Package

Con fuentes compatibles, estáticas y de aliados cuyo selector permite al perfil consultado:

```text
Fuente 1: +30 CC Resistance → Fire / Earth / Thunder
Fuente 2: +40 CC Resistance → Fire / Water / Thunder
Fuente 3: +20 CC Resistance → All allies
```

| Perfil Nature     | Paquete A | Desglose sobre UN receptor                                |
| ----------------- | --------- | --------------------------------------------------------- |
| Fire              | +90 pp    | 30 + 40 + 20                                              |
| Earth             | +50 pp    | 30 + 20                                                   |
| Thunder           | +90 pp    | 30 + 40 + 20                                              |
| Water             | +60 pp    | 40 + 20                                                   |
| Wind              | +20 pp    | 20                                                        |
| NONE / sin Nature | +20 pp    | Solo la fuente universal; no interpreta NONE como comodín |

**No sumar las filas:** +90 Fire y +90 Thunder son consultas alternativas, no +180 que reciba un miembro. Dos miembros Fire no duplican +90 en una stat del paquete. Sí se suman las tres fuentes una vez sobre el mismo perfil Fire. Se mantienen simultáneas todas las stats de un perfil cuando se consulta una Nature; nunca elegir Fire para una stat y Water para otra y llamar al conjunto una build posible.

Si el paquete B aporta Fire +110, Earth +30 y Water +90 bajo los mismos perfiles/mecánicas, la tabla común muestra +20, −20 y +30 pp respectivamente, siempre **B − A**. Son deltas por perfil, sin necesidad de emparejar Ninjas entre formaciones.

Con una restricción adicional, por ejemplo `+40 → Fire AND Support`, la fila Fire no puede afirmar un total incondicional que lo incluya. Mostrará «base de cobertura +20; +40 adicional si Support», o una rama `Fire · Support` que sí tiene un total determinado. El baseline parcial no debe compararse contra un total completo de B como si fuera el total del perfil.

### 19.8. Traits, Self y cruces sin explosión combinatoria

Propuesta concreta para V1:

1. Mantener un registro simbólico de términos/predicados, con sets normalizados y referencias raw. No generar un Actor con género/rol ficticios para contestar una consulta parcialmente especificada.
2. Materializar la matriz de **cinco Natures + NONE**. Reducir solo el predicado Nature y los filtros ya fijados de la consulta; separar lo cubierto de las restricciones residuales.
3. Para cada fila mostrar el total determinado cuando exista, o una expresión compacta «base + adicionales cualificados». Roles, gender, combat type, grupos, identidad y oposición pendientes aparecen como badges/reglas expandibles. Conservar AND entre ejes y OR dentro de un conjunto; grupos no se tratan como categorías mutuamente excluyentes.
4. Al consultar un perfil más preciso, fijar sus traits y obtener un resultado coherente para A y B. Es un **filtro/inspector de Package**, no un editor de miembros, Nature real ni roster. Puede enlazar a un miembro como testigo de traits; sigue sin modificar su build.
5. Solo particionar por predicados efectivamente presentes y cuando se solicite ese detalle. Reutilizar relaciones demostrables y la guardia acotada de los perfiles existentes, sin lanzar el producto Nature × rol × gender × combat type × identidad × subsets de grupos. Si se supera el presupuesto, mantener términos sin expandir y explicar qué contexto falta; no truncar fuentes ni certificar un subtotal como completo.

La consulta inicial es lineal en fuentes por Nature. La complejidad combinatoria se evita mediante representación simbólica y evaluación bajo demanda, no asignando máximos independientes a traits. Los perfiles que mezclan atributos no acreditados para ninguna identidad se describen como **lógicos**, no como Ninjas existentes o rosters realizables. Cuando se fija una identidad, usar sus traits canónicos; no inventar, por ejemplo, género/grupos distintos para ella. Una consulta imposible se marca como tal sin producir un total garantizado.

**Self requiere una rama propia.** Cuatro efectos Self de cuatro Ninjas no suman sobre un receptor genérico Fire. Conservarlos en fichas de fuente/receiver identity. `All allies excluding self` mantiene la exclusión respecto a cada emisor: no afirmar su magnitud para el propio emisor y no simular que el perfil es automáticamente distinto de los cuatro. Si la identidad no está fijada, mostrar «excepto [fuente]» como restricción; al fijarla se resuelve la relación. El caso simple de la sección 19.7 presupone ausencia de estas exclusiones adicionales.

No se crean receptores Main ni se eligen ranked/random/quantity al calcular la matriz. Las reglas seleccionadas pueden enseñarse con magnitud conocida y etiqueta «si es elegido», separadas del subtotal permanente. Las condiciones opacas conservan su semántica y no se resuelven mediante un nuevo motor de Compare.

Fuentes: [separación selector/coverage actual](../crates/engine/src/comparison/profiles.rs#L103), [particiones simbólicas](../crates/engine/src/comparison/profiles.rs#L489), [guardia actual de ocho predicados](../crates/engine/src/comparison/profiles.rs#L725), [contextos Nature coherentes en Impact](44-strategic-impact-projection.md).

### 19.9. Package y Applied: misma oferta, preguntas distintas

| Aspecto                             | Formation Package                                                                                  | Applied Formation                                          |
| ----------------------------------- | -------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| Pregunta                            | Qué ofrecen las fuentes a un perfil de receptor                                                    | Qué recibe cada miembro con su configuración actual        |
| Nature                              | Eje configurable de consulta; Fire/Water/etc. son perfiles alternativos                            | Valor concreto capturado por miembro                       |
| Identidad del receptor              | Lógica o fijada explícitamente, con Self/exclusiones preservados                                   | Miembro real e identidad conocida                          |
| Receptor no presente                | Puede conservarse su oferta/cobertura                                                              | No aparece como miembro inventado                          |
| Número mostrado                     | Suma de fuentes compatibles sobre una recepción/perfil                                             | Suma de fuentes compatibles sobre ese miembro              |
| Agregación entre miembros           | Nunca                                                                                              | Tampoco como stat escalar de formación                     |
| Ranking/eventos                     | Magnitud y regla conservadas; no estáticos                                                         | Candidatos/activación pendientes; no recepción garantizada |
| Cambio solo de Nature de un miembro | La oferta transferible puede quedar igual; Self y reglas ligadas a identidad mantienen sus matices | Puede cambiar inmediatamente la distribución recibida      |

Las bases certificadas son las mismas en ambas perspectivas. Ejemplo sin otros qualifiers:

| Perfil de receptor  | A: Enemy Damage Rate −35 universal | B: AIR +40 Fire/Earth                           | Delta B−A en `DAMAGE_AVOID_DEFENSE` |
| ------------------- | ---------------------------------- | ----------------------------------------------- | ----------------------------------- |
| Fire / Earth        | +35 equivalent nominal             | +40 direct nominal                              | +5 pp                               |
| Water / Wind / NONE | +35 equivalent nominal             | 0, ausencia conocida de contribución compatible | −35 pp                              |

En Applied, todos los miembros reales de A quedan cubiertos por esa proyección universal; en B, Fire/Earth reciben +40 y Water no recibe esa fuente. La UI enseña esas distribuciones con sus nombres. El delta individual +5 o −35 procede de una consulta de perfil o de dos miembros **seleccionados manualmente**, no de emparejar automáticamente «el Fire de A» con «el Fire de B».

El ledger canónico actual de Formation no añade a AIR las supresiones de DR enemigo: esa base ya existe en Impact, pero aún no está integrada en Formation Compare. La ampliación debe producir un **perfil nominal aplicado de comparación** desde las fuentes certificadas y el contexto real, conservando aparte el ledger directo del Builder. No inyectar una stat AIR ficticia al raw ledger para aparentar paridad. Lo mismo se aplica a Final Damage; CC ya dispone de entradas derivadas que deben reconciliarse.

Un raw enemigo puede seguir sin Actors enemigos modelados mientras su proyección universal certificada sea nominalmente aplicable al aliado. No es una contradicción: su estado raw describe destinatarios enemigos no modelados; la base describe un desplazamiento aliado certificado. La cobertura restringida no se resuelve sin el contexto enemigo necesario.

### 19.10. Sustitución de un miembro y cambios de roster

Para A = 1/2/3/4 y B = 1/2/3/5, capturar ambas recetas completas. Overview identifica 4 retirado y 5 añadido por identidad de catálogo, sin asumir una alineación numérica por slot o rol. Las tres fuentes compartidas pueden reconocerse como compartidas sin enlazar automáticamente sus receptores.

Package recalcula la función de cobertura de **todas las fuentes de cada lado** y muestra:

- Stats/bases ganadas, perdidas o modificadas por perfil; Fire +20, Earth −20, etc., con subtotales y partes de fuentes.
- Coverage ampliada/restringida, incluyendo restricciones de rol/género/grupos, Self y oposición.
- Efectos, acciones e inmunidades añadidos/retirados/modificados, sin convertir capacidades categóricas en pp.
- Cambio de fuente aunque una magnitud final por perfil sea la misma. Puede mantenerse una capacidad y cambiar quién la ofrece.

No es suficiente calcular «paquete de 5 − paquete de 4» y asumir todo lo demás idéntico: las identidades candidatas, la elegibilidad de Self/exclude-self y las recepciones reales pueden cambiar. Los eventos o condiciones que el evaluador no resuelve continúan como reglas, sin inventar sinergias activadas. El diff total se calcula de nuevo; el desglose sirve para explicar qué parte proviene de la sustitución.

Cambiar únicamente Nature mantiene el roster y puede dejar inalterada la oferta general de auras. La UI debe poder decir «Package compartido; Applied cambió»; no inventar una mejora del paquete para justificar cada edición.

### 19.11. Member vs Member sigue siendo una tercera perspectiva

Mantener la selección explícita propuesta en la sección 10. Recibe el mismo scope, las dos formaciones capturadas y sus contextos reales. Compara perfiles **recibidos**, incluidos los ejes nominales certificados con fuente/evidencia visible; no compara los máximos de Package ni la oferta emitida por esos Ninjas.

Puede elegirse Vanguard A contra Assaulter B, con Natures distintas: la recepción de cada lado ya está resuelta o marcada pendiente. Los deltas compatibles son B−A. El desglose mantiene propias, aliados, y en Full gear de cualquier fuente aplicable. Las diferencias de mecanismo direct/equivalent no impiden comparar una base certificada, pero permanecen visibles. Si el enemigo/contexto difiere, se conserva como qualification, nunca se elimina para obtener un delta incondicional falso.

Seleccionar miembros no recalcula el roster ni cambia sus Natures. Si se desea probar otra asignación, se vuelve a Formation Builder, se edita y se captura otra alternativa. No se materializan buffs de aliados ni proyecciones enemigas como stats propias al abrir en Ninja Builder.

### 19.12. UX actualizada

Mantener cabeceras Formation A/B con nombres/portraits, scope común, Replace/Swap/Clear/Open y snapshots. Vistas recomendadas:

| Vista             | Presentación                                                                                                             |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------ |
| Overview          | Roster, roles/Natures/awakening y resumen factual de cambios de Package, Applied y capacidades                           |
| Package / Synergy | Matriz Nature: base/stat, perfil, A, B, delta; ejes nominales con direct/equivalent; restricciones y desglose progresivo |
| Applied Formation | Distribuciones por miembro con Nature/rol reales, cobertura aplicada y candidatos/condiciones pendientes                 |
| Members           | Selección manual A/B; tabla común de contribuciones recibidas y Details                                                  |
| Effects & Actions | Raw estructurado, providers, inmunidades, acciones y enlaces a bases/perfiles; filtros de scope y estado                 |

Package es la vista numérica principal para valorar una sustitución de roster; Applied explica qué parte de la oferta se utiliza actualmente. Overview no decide un ganador. En Full se incorpora Loadouts como vista adicional o bloque por miembro, reutilizando los previews existentes.

En Package, un valor «+75 = +40 AIR +35 Enemy DR suppression» se etiqueta **puntos nominales de la capa defensiva**, nunca «75% reducción de daño». Details identifica mecanismo, source, receptor/perfil, condición, cobertura enemiga, operación, cap/floor y regla de proyección. No utilizar bandas, estrellas de eficacia ni verde/rojo como juicio automático.

Las ramas cualificadas son compactas: «Fire · Support», «excepto el emisor», «contra enemigos Earth». Abrir una rama o fijar un filtro consulta el mismo contexto para A/B. No hace falta mostrar una matriz de todas las combinaciones ni añadir un segundo Builder. `Only differences` compara también restricciones, proveedores, proyecciones y cobertura; un mismo total con distinto mecanismo puede conservar una diferencia semántica.

### 19.13. Cambios concretos al snapshot y al adaptador

La **captura de selección no cambia**: `ManualFormation` completo por valor, metadata y revisión. Scope continúa siendo Talents only/Full. La perspectiva y las consultas de Package son estado de presentación/consulta, no modificaciones del roster capturado.

Ampliar el resultado derivado propuesto:

```text
EvaluatedFormationSnapshot
  selection, catalogue, scope, composition
  sourceRegistry: resolved raw effect/action occurrences
  packagePolicies: PackageTerm[]
  applied: ResolvedMemberProfile[]
  pending, issues, availability

PackageTerm
  contributionRef
  rawMechanicalKey, rawActionRef
  receiverPredicate, opponentPredicate
  sourceRecipientRelation                    // Self / Ally / include-self / exclusion
  activation, selection, support
  basisProjections[]

BasisProjection
  contributionRef, rawActionRef
  basisId, ruleId, ruleVersion
  mechanism: Direct | CertifiedEquivalent
  signedNominalPoints, unit, channel
  compatibleStackingAndCapBucket
  restrictions                              // floors/caps/CC unresolved, etc.

PackageQueryResult
  sharedProfileQuery                        // la misma para A/B
  determinedCells, residualQualifiedTerms
  sourceBreakdown, completeness
  differences                               // diff común cuando el perfil está determinado

ResolvedMemberProfile
  directReceivedLedger                      // paridad con Formation Builder
  appliedBasisFacts                         // nominales, fuente/contexto certificados
  immunities, eligiblePendingRefs, loadout/bonus facts
```

Evitar tres adaptadores independientes de Package/Applied/Members. Un adaptador Formation construye el registro común; los consumidores cambian el receptor lógico/concreto y la proyección consultada. Members es una selección sobre Applied, no otra evaluación del Ninja aislado.

La reutilización de `NinjaImpactProjector` es **parcial y sustancial**, no un reemplazo directo de `NumericComparisonKey`: su API actual trabaja con una fuente/beneficiario/contexto, selecciona unidades completas y agrega nominales según sus contratos. Para Formation hay que compartir/extraer el mapeo puro de acciones, signos y restricciones con Impact y hacer el agregado con las claves más estrictas de Compare. No copiar su match de stats ni usar sus totales/bands como si conservaran todas las fronteras de compatibilidad.

`SignalAtom` conserva mucha semántica, pero no sustituye a la acción raw: la operación/value ya pueden estar firmados y no expone stacking original como campo propio de `Signal::Stat`. Asociar atoms y acciones por provenance para mantener `NumericComparisonKey`, caps y metadata íntegros. Preservar también los hechos no numéricos del registro; no filtrar por `scorable()` ni por `Direction::Benefit`, que perdería penalizaciones y capacidades sin score.

`comparisonBasis` pasa a ser una referencia tipada a una regla/eje; no se renombra la stat raw a AIR/FDR para todos los casos. El helper de receptor explícito y el diff común continúan siendo reutilizables. Las proyecciones simbólicas existentes ayudan a representar residuals; no se ejecuta su expansión ilimitada ni se usan hipótesis Nature en Applied.

Fuentes: [contrato de impacto por fuente/contexto](../crates/engine/src/strategic/impact/project.rs#L12), [SignalAtom y scorable](../crates/engine/src/strategic/model.rs#L458), [claves y agregación de comparación](../crates/engine/src/comparison.rs#L36), [restricciones de unidades](../crates/engine/src/strategic/model.rs#L28).

### 19.14. V1 actualizada: Package forma parte del núcleo

Orden incremental recomendado, sin implementar ahora:

1. **Registro raw y contrato de bases compartido.** Certificar cinco bases compuestas existentes, signos y unidades; no Control ofensivo. Tests de direct/equivalent, débitos, restricciones y no doble conteo.
2. **Captura Formation Talents only.** Draft/Saved por valor, mismo catálogo A/B, perfiles/awakening resueltos, exclusión deliberada de gear. Mantener la limitación SQLite/opponent identificada: no prometer contexto guardado que el repositorio pierde; corregirlo separadamente antes de exigir ese round-trip.
3. **Package primero.** Matriz cinco Natures + NONE, suma de fuentes compatibles sobre un receptor, residuals cualificados, fuente/acción y diff B−A; ningún receptor multiplicador.
4. **Applied.** Ledger recibido canónico y bases nominales sobre miembros/contexto reales; cobertura Nature exacta, sin hipótesis de otras asignaciones.
5. **Members.** Dos elecciones manuales y reutilización del diff común sobre Applied.
6. **UX e integraciones.** Las cinco vistas, resumen factual de sustituciones, filtros/Details y flujo Builder → A → edición → B. Ninguna edición de roster dentro de Compare.
7. **Regresión completa y smoke.** Las suites previstas en la sección 16, incluyendo los tests de Impact y garantías read-only/inmutabilidad.

V1 incluye magnitudes conocidas de condiciones/selecciones como información semántica, pero no resolver sus escenarios ni fabricar un total estático. Los cruces ricos se consultan bajo demanda; no se promete una matriz exhaustiva ni el mejor reparto de Nature de una formación. No usar «guardar una formación» como requisito para experimentar.

### 19.15. Qué queda para Full formation y fases posteriores

Full cambia las fuentes admitidas, **no crea otras perspectivas o bases**. Package incluiría políticas de gear realmente activo; Applied, sus recepciones; Members, la selección explícita. Reutilizar la resolución canónica de loadouts para stages, pares y thresholds. No sumar los átomos de unidades hipotéticas 2/4/6 entre sí ni todas las variantes de un set: un bonus activo de una fuente cuenta una vez.

Mantener para esa fase las precauciones ya documentadas: loadouts irreproducibles y disponibilidad de auras entrantes; inmunidades de los tres orígenes; misma pieza/set en distintos miembros como fuentes diferentes; metadata defensiva gear y paridad de proyección contextual. `NinjaImpactProjector::for_full_set` no sustituye el evaluador de un loadout mixto/parcial ni materializa alternativas de Weapon.

Dejar fuera de V1: asignación automática de Natures, búsqueda combinatoria de traits/roster, resolución de ranking/azar/eventos, escenarios de combate, fórmula de daño ejecutada, stats finales, Main Actor, integración con enemigos reales, `CONTROL_OFFENSE` compuesto y cualquier conversión ATK/DEF/Ignore no certificada. El conocido `general_envelope` de Impact puede ayudar a agrupar contextos enemigos en futuro, pero no se requiere ejecutar sus expansiones ni minimizar/maximizar enemigos para mostrar Package. No sustituir perfiles por promedios o una estimación de rival típico.

### 19.16. Pruebas que certifican la nueva propuesta y verificación de esta ampliación

Al implementar, añadir como mínimo estas regresiones a las ya previstas:

- Matriz CC 30/40/20 → Fire 90, Earth 50, Thunder 90, Water 60, Wind 20 y NONE 20. Duplicar receptores reales no cambia esos valores Package.
- Dos Self buffs de fuentes distintas no se agregan sobre el mismo receptor; exclusiones de Self y traits combinados mantienen sus relaciones.
- Role/gender/combat type/groups residuales no se convierten en true, false ni total garantizado por rellenar defaults. Grupos compatibles pueden intersectar, no se fuerzan disjuntos.
- Consulta completa A/B con traits coherentes; perfiles imposibles y presupuesto excedido conservan información sin sumas parciales engañosas.
- DR/AIR y Final Damage, ofensivo/defensivo: direct +40 frente a equivalente +35, delta −5 al pasar del primero al segundo; signos `ADD_PERCENT_POINTS(-35)` / `REDUCE_PERCENT_POINTS(35)` equivalentes sin doble negación.
- Ejemplo A supresión universal 35 / B buff 40 Fire-Earth: +5 en perfiles Fire/Earth, −35 en Water cuando la ausencia sea conocida; mismas proyecciones nominales en Applied y pareja manual compatible.
- Dos fuentes diferentes sí acumulan; raw + átomo + ledger/equivalente de la misma acción no duplican. Mismo effect ID en miembros distintos no colisiona.
- Enemy Nature Fire y Water no se unen en una supresión garantizada sobre un mismo oponente. Nature aliada no satisface un filtro enemigo.
- Cambio 4 → 5 conserva fuentes compartidas, detecta restricciones/capacidades nuevas y mantiene deltas por cobertura sin parejas implícitas.
- Cambio solo de Nature puede modificar Applied y dejar Package transferible compartido. Ningún máximo por stat permite una configuración Nature imposible.
- Floors/caps quedan como evidencia nominal; operaciones/stacking/cap policies incompatibles no se mezclan. No se etiqueta +75 nominal como 75% de daño mitigado.
- Attack/Defense/Ignore/RID/Final Damage Received e inmunidades permanecen independientes; Control ofensivo compuesto sigue excluido.
- Dinámica/ranked/chance sigue fuera de subtotales estáticos; captura nunca cambia el Builder ni guarda; gear presente en receta no entra en Talents only.

En esta ampliación documental se ha revisado `strategic::impact`, su extracción/provenance, las restricciones y sus pruebas. Se ha ejecutado:

```powershell
$env:TEMP = Join-Path (Get-Location) 'target\rust-test-temp'
$env:TMP = $env:TEMP
cargo test -p engine --test strategic_impact
```

Resultado: **19 tests pasados, 0 fallos, 0 ignorados**. Incluyen Damage/Avoid y Final Damage firmados, exclusión de Control ofensivo, coherencia Nature/oponente, duplicados, caps/floors y vector ATK/DEF. Hubo un aviso de hard links del cache incremental del sandbox; la suite finalizó correctamente. Son tests existentes de la proyección, no implementación ni pruebas nuevas de Formation Comparison. Los resultados siguientes pertenecen a la validación base anterior y no se presentan como una nueva ejecución de esas suites.

## Verificación base del primer análisis

No se ha implementado Formation Comparison ni modificado tests. Se han leído dominio, engine, aplicación, persistencia, IPC, sesión/UI, documentación M11/ADR-036, comparador actual y regresiones.

Comprobaciones ejecutadas sobre el working tree actual:

```powershell
$env:TEMP = Join-Path (Get-Location) 'target\rust-test-temp'
$env:TMP = $env:TEMP
New-Item -ItemType Directory -Path $env:TEMP -Force | Out-Null
cargo test -p engine -p application --test formation --test comparison --test comparison_profiles
```

Resultado: **85 tests pasados**, 0 fallos, 0 ignorados: application comparison 15, application formation 23, engine comparison 5, engine comparison_profiles 19 y engine formation 23. Avisos de cache incremental/hard links del sandbox; se copian archivos y las suites terminan correctamente.

```powershell
$env:TEMP = Join-Path (Get-Location) 'target\frontend-test-temp'
$env:TMP = $env:TEMP
New-Item -ItemType Directory -Path $env:TEMP -Force | Out-Null
npm test -- frontend/src/FormationBuilder.test.tsx --maxWorkers=1
```

Resultado: **34 tests pasados** en un archivo, 0 fallos. El primer intento, sin TEMP/TMP local, falló antes de recoger tests por `EPERM rename` en el temporal del sandbox; se repitió el archivo/suite completo con el temporal del workspace y pasó.

Estas pruebas certifican las capacidades existentes usadas como base del análisis, no una feature Formation Comparison implementada. El hueco SQLite/opponent se identificó mediante inspección directa de escritura/lectura; no se afirma que esté cubierto por los tests actuales. No se han ejecutado build completo ni smoke nuevo para un cambio exclusivamente documental.


## 20. Aclaración aprobada: Nature baseline y Control Offense separado (2026-10-16)

Esta decisión posterior actualiza la semántica del delta de la matriz principal de Package.
No modifica las recepciones de Applied/Members ni las cinco bases certificadas de §19.

Para una Nature N y una clave compatible k, la **Nature baseline** es la suma de las
ocurrencias numéricas estáticas cuya elegibilidad queda determinada por N y por las
condiciones universales resueltas. No supone Role, gender, combat type, groups, identity,
Self, exclude-self ni un oponente concreto. No suma receptores ni filas Nature.

Los términos que requieren esos traits permanecen como ramas cualificadas fuera de esa
base. El delta principal es baseline(B,N,k) − baseline(A,N,k), aun cuando las ramas
adicionales sean distintas. Así, Speed 468/468 → 0 pp y HP 165/155 → −10 pp. Esto no
certifica el total de cualquier receptor Earth ni afirma que se cancelen sus residuals.
Un cambio de ramas/proveedores conserva la marca Modified aunque el delta de la base sea 0.

El adaptador distingue `NATURE_BASELINE` de `LOGICAL_PROFILE`. Inspect shared logical
profile resuelve la misma consulta más específica en A y B: Fire + Support incluye la
rama Fire AND Support. Las dimensiones aún sin fijar pueden impedir certificar el total
estático de ese perfil. No se añade una regla de cancelación de residuals.

UNKNOWN se conserva. Una acción numérica sin evaluar sobre la rama determinada impide
certificar su delta; una fuente no evaluable o una consulta inválida sigue siendo
Unknown/Unavailable. Un selector desconocido no se interpreta como universal. El DTO
explica `blocks_nature_baseline`, calculado por el adaptador, no inferido en React.
Una rama con un requisito de perfil conocido queda fuera de la base incluso si su acción
no está evaluada. Las acciones explícitamente no numéricas (status, cleanse, heal, etc.)
son efectos adicionales sin evaluación numérica, no UNKNOWN de todas las stats. La guardia
amplia de UNKNOWN sin clave se conserva para los totales de perfiles lógicos; no se elimina
la información ni se convierten esos efectos en cero. Ranked/chance/events/timing siguen
fuera de las contribuciones estáticas.

**Control Offense** se presenta como agrupación, no como sexta base nominal: Control Rate
recibido y reducción raw de CC Resistance enemiga se comparan por separado con el diff común.
Las reducciones enemigas usan magnitud con signo y conservan selectores distintos en claves
distintas; son políticas ofrecidas, no buffs aliados ni afirmaciones de que exista/aplique
un objetivo enemigo. Las acciones pendientes, dinámicas o no soportadas siguen cualificadas.
No hay suma entre ambos componentes ni `basis:CONTROL_OFFENSE`.

Discovery contiene una equivalencia nominal **contextual** para RATE_BASED compatible
(docs/48, mechanical_cc.rs / mechanical_cc_policy.rs), y la fórmula de read model
`nominal_points = base_points + own_points`. Los puntos de Boost requieren contribuciones
Applicable, opening, sin metadata desconocida, operaciones pp, identidad de status compatible
y deduplicación por occurrence/acción. La compatibilidad de objetivos y los estados de
feasibility se evalúan aparte; DIRECT no recibe base 100 ni boost ficticio. Esta política
comparativa versionada no certifica una fórmula general de éxito ni su cap/floor y no se
traslada a un eje agregado de Package. Cualquier propuesta posterior de composición exige
la decisión explícita del usuario con contexto, restricciones y pruebas.
