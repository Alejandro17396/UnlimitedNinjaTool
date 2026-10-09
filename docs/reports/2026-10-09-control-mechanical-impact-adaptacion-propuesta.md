# Control como cuarto perfil de Mechanical Impact — investigación y propuesta

Fecha: 2026-10-09. Estado: **propuesta pendiente de criterios mecánicos y aprobación**.
Esta iteración no implementa clasificación, no asigna bandas a Control y no hace commit.
El Hito A sigue cerrado en `5442c532700a3c3d359fc352236b6be895eec205`.
El Hito B anterior se conserva como base de capacidades y explicaciones, pendiente de adaptación.

## 1. Diagnóstico de la diferencia actual

Mechanical Impact y Current Profiles comparten el contenedor de navegación, pero son recorridos
de evaluación distintos. El código vigente de Mechanical Impact es `ninja-mechanical-discovery-v5`;
algunas descripciones históricas del documento 46 todavía mencionan v1–v4.

| Aspecto | Mechanical Impact vigente | Control del Hito B |
|---|---|---|
| Consulta | `MechanicalRequest` / `discover_mechanical_impact` | `DiscoveryRequest.control` / `discover_strategic_profiles` |
| Perfiles | Tanking, Damage, Anti-Control | Control declarativo optativo dentro de Current Profiles |
| Evaluación | Contextos coherentes, evaluaciones por perfil y bandas | Capacidades, compatibilidad y componentes separados |
| Clasificación | Minor, Moderate, High, Very High, Exceptional; también None/unbanded | Sin bandas propias de Control |
| Mínimo y Match | Mínimo común; presencia obligatoria; Todos o K-de-N | Filtros especializados de función/estado y orden por componente |
| Explicación | `MechanicalExplanation`, testigos, poblaciones y pruebas de cobertura | `ControlReport`, aplicaciones, apoyos, apertura y counters |

El botón Control de `DiscoveryEvaluation.tsx` ejecuta `setModel("CURRENT")` y selecciona el perfil
CONTROL en la sesión de GuidedDiscovery. Por eso aparecen pulsados **Current Profiles y Control**:
uno representa un evaluador y el otro un acceso a un perfil dentro de ese evaluador. Están expuestos
como si fueran alternativas del mismo nivel. La leyenda de bandas además se oculta en Control solo.

Esto explica la diferencia observada: el Hito B conserva información mecánica útil, pero no incorporó
Control a `MechanicalProfile`, `MechanicalRequest`, sus testigos ni su cumplimiento por bandas.
No se resuelve mostrando una etiqueta High sobre los contadores actuales ni cambiando solo el botón.

## 2. Arquitectura real de Mechanical Impact

### 2.1 Recorrido de datos y contexto

El comando Tauri obtiene el snapshot activo y su `DiscoveryIndex`, cacheado por identidad/revisión
del catálogo. `application::mechanical_discovery` construye un `MechanicalIndex` independiente del
scorer legacy, usando los mismos EntitySignals y resolución de etapas.

`source_rows` prepara `NinjaImpactProjector` por emisor y etapa. Evalúa Self y aliados reales
compatibles, variando las seis Nature por separado. Agrupa aliados con la misma aplicabilidad de
selectores; **actualmente no consulta el kit propio del receptor**. No construye una formación.
La compatibilidad de pareja verifica identidades distintas, actividad, equipo y capacidad por rol.

Para cada contexto de jugador calcula `general_envelope`: un mínimo nominal sobre clases exactas
de selectores enemigos. El máximo de matchup se conserva como explicación, no como contribución
general. No es una frecuencia del catálogo ni una probabilidad. Nature es una hipótesis controlable;
no se unen Fire y Wind para fabricar un contexto imposible.

La política numérica admite talentos simultáneos Static/Formation compatibles. Skills y estados
Conditional/Event quedan fuera de esa proyección. Operaciones, selectores, débitos, exclusiones,
restricciones y procedencia permanecen en la evidencia. Esto es crucial: **copiar su admisión de
talentos para Control eliminaría las aplicaciones de CC de las skills**. Control necesita un
evaluador declarativo específico de habilidades, integrado con los mismos testigos y requisitos.

### 2.2 Magnitudes existentes

| Perfil/capa | Componentes mecánicos |
|---|---|
| Tanking DR/AIR | AIR recibido y supresión de DR enemigo, con signo favorable |
| Damage DR/AIR | DR recibido y supresión de AIR enemigo |
| Tanking Final Damage | FDR recibido y supresión de FD enemigo |
| Damage Final Damage | FD recibido y supresión de FDR enemigo |
| Tanking Attack/Defense | DEF física/estratégica y supresión de ATK enemigo, vector separado |
| Damage Attack/Defense | ATK y supresión de DEF física/estratégica, vector separado |
| Anti-Control | CC Resistance recibida y reducción de Control Rate enemigo certificada como equivalente defensivo |

HP se conserva como supervivencia; inmunidades y otros counters como robustez. No elevan las bandas
numéricas de estos perfiles. Los cambios absolutos de ATK/DEF siguen siendo evidencia y no se mezclan
con poblaciones de puntos porcentuales. No se calcula daño final ni éxito final de CC.

### 2.3 Referencias y normalización vigente

Existen **22 poblaciones**: once métricas por Self/Allies. Para cada métrica/lado, cada emisor aporta
su mejor `general_floor` MAX entre contextos controlables. Estos máximos independientes sirven para
la referencia; la consulta mixta posterior sigue exigiendo un testigo conjunto coherente.

Las filas incluyen ceros y débitos. La normalización de magnitud usa los contribuyentes positivos;
el universo completo se conserva para prevalencia/templates. Las medianas y cuantiles de todas las
filas también se reportan. Base y Current se comparan con la referencia MAX, no con poblaciones
reconstruidas de cada etapa consultada.

Los parámetros actuales de `normalize.rs` son los siguientes; **no son una propuesta para Control**:

| Parámetro vigente | Valor |
|---|---|
| Contribuyentes insuficientes para percentil | Hasta 3: RareCapability, sin banda |
| Template por moda | Valor compartido por al menos 60% del universo |
| Template por mediana | Prevalencia al menos 80%, cuando no domina una moda |
| Regularización del percentil | `q' = (n · q + 3 · 0,5) / (n + 3)`; n de valores comparados |
| Fronteras de percentil | 0,35 / 0,60 / 0,80 / 0,93 |
| Fronteras de ratio a mediana | 0,75 / 1,0 / 1,25 / 1,6; High exige superar 1,0 |
| Excepción de outlier | Tukey Q3 + 1,5 IQR; puede conservar Exceptional si el percentil llega a esa banda |

El percentil es ECDF de rango medio, incluyendo empates. Si existe template, se clasifica solo el
exceso sobre su baseline; el ratio usa el valor nominal sobre la mediana de referencia. La banda
normal es el mínimo entre la banda del percentil regularizado y la del ratio, salvo la excepción
de outlier indicada. Un valor positivo en baseline puede quedar **None/unbanded sin estar ausente**.

`FULL_CATALOGUE` mantiene la referencia completa. `SELECTED_PERIOD` reconstruye poblaciones MAX
de emisores del intervalo, conserva el conjunto completo de aliados y cachea hasta cuatro matrices.
Role no modifica referencias. Fechas desconocidas se excluyen solo cuando hay filtro temporal.

`ADJUSTED_25` es una calibración ya existente: 75% peso de contribución observada y 25% referencia
cero, exclusivamente para DEF física/estratégica y supresión de Enemy ATK. Cambia bandas defensivas,
no valores de kit, templates reales ni número de contribuyentes. No debe afectar a Control.

No hay fundamento para trasladar estos percentiles, templates o ratios a estados categóricos,
DIRECT, parejas OR o eficacia táctica. Incluso un aporte estándar útil podría quedar unbanded al
copiar una política de templates; esa sería una decisión de producto, no una necesidad técnica.

### 2.4 Agregación vigente por perfil

Cada componente recibe banda. DR/AIR, Final Damage y Anti-Control conservan su banda escalar.
Damage Attack/Defense utiliza la mayor banda de sus componentes, conservando vector y dominancia.
Tanking Attack/Defense tiene una regla ordinal propia ya aprobada: DEF es un mecanismo, aun con dos
canales; la supresión de ATK es otro. Parte de la mayor banda, la reduce un nivel cuando el otro
mecanismo falta o queda más de dos niveles por debajo; ambos Moderate+ aseguran High y ambos High+
aseguran Very High. Una contribución clasificada positiva no baja de Minor por esa penalización.

Sin Layer específico, la banda del perfil es la mejor capa válida. Breadth informa cuántas capas
son High+, sin promoción por amplitud ni suma de porcentajes. Este precedente demuestra que se puede
reutilizar la arquitectura con **políticas de clasificación distintas**, sin copiar Anti-Control.

### 2.5 Filtros y cumplimiento

| Opción | Semántica real |
|---|---|
| Minimum | Un único `min_band` para todos los requisitos; API/UI aceptan Moderate, High y Very High como mínimos, aunque las bandas de resultado son cinco |
| Stage | MAX, primera etapa BASE, o despertar guardado CURRENT; Current omite ausente/ambiguo/no disponible, sin inventar Nature guardada |
| Layer | Selecciona capa de Tanking/Damage; sin selección toma la mejor válida |
| Impact Any | Consulta completa en Self **o** un aliado compatible; no divide perfiles entre lados |
| Impact Self / Allies | Contribución del emisor sobre sí mismo o sobre un receptor real distinto |
| Impact Self + Allies | Dos testigos coexistentes compatibles; todos los perfiles en ambos lados |
| Role | Filtra emisores; no cambia referencia ni universo de aliados |
| Match | Todos por defecto; K-de-N relaja intensidad, nunca presencia |
| Released since / Benchmark | Intervalo de emisores y elección de referencia, con las reglas anteriores |

Con P perfiles hay P requisitos; Self+Allies tiene 2P. `requirements` exige contribución general
positiva en **cada** requisito. `choices` exige presencia de todos y que al menos K alcancen el
mínimo. Una contribución positiva baseline cuenta como presente; un máximo de matchup o evidencia
condicional excluida no sustituye una función ausente.

**La consulta Damage Very High + Control High no cabe todavía en el contrato:** Minimum es común.
Se necesita un override por perfil, independiente de incorporar Control al enum.

### 2.6 Orden, explicaciones y experiencia

El orden prioritario es lexicográfico: número de requisitos que cumplen, cantidad Exceptional,
Very High, High, Moderate y Minor. No hay banda global, suma de ranks ni suma de magnitudes.
Una capa escalar explícita permite un desempate por su magnitud comparable dentro del lado;
los vectores comparables respetan dominancia con orden topológico estable. El resto desempata por
nombre/id. Selección de testigo usa cumplimiento, comparación defendible, Pareto y desempate estable.

`MechanicalExplanation` carga de forma diferida los testigos, sus envelopes, índices seleccionados
y alternativas válidas, normalizaciones, poblaciones resumidas, exclusiones y procedencia.
El transporte comparte los átomos mediante un registro `atoms`; TypeScript restaura referencias.
Ranks por rol solo se muestran en escalares MAX coincidentes con el máximo de referencia del emisor;
no se extrapolan a un testigo conjunto inferior ni a un vector completo.

La UI conserva controles, estados de carga/error, protección contra respuestas obsoletas, ocho cards
por página, selección, panel Por qué y navegación a Biblioteca. Mechanical permanece montado al
cambiar de evaluador/gear, conservando filtros. Estos componentes son reutilizables.

## 3. Layer: regla correcta y defecto confirmado

La regla solicitada queda fijada: **Layer solo se aplica a Tanking y Damage**.
Anti-Control y Control deben ignorarlo en banda, presencia, selección de testigo, desempates,
presentación y metadatos del requisito. No basta con ignorarlo en un filtro inicial.

`requirements` ya trata Anti-Control correctamente. Sin embargo, `comparable_context` usa
`q.layer.unwrap_or(primary_layer)` incluso para Anti-Control. Con ATTACK_DEFENSE busca una capa
inexistente y ejecuta `unwrap()`.

Se reprodujo en el DEBUG del Hito B mediante IPC Rust real, perfil aislado y catálogo sin cambios:

| Consulta Anti-Control / Self / Max / Moderate | Resultado |
|---|---|
| Layer sin selección | 38 resultados |
| DR_AIR | Los mismos 38 resultados, orden e identidades/bandas |
| FINAL_DAMAGE | Los mismos 38 resultados, orden e identidades/bandas |
| ATTACK_DEFENSE | Error de consulta; panic en `mechanical_discovery.rs:1317` |

Log: `target/control-manual-review/20261009-024955-b4fcc889c68e45448ebfcc9733d30169/diagnostic/layer-investigation-desktop.log`.
No se corrigió en esta iteración. No es una mecánica nueva de Control ni requiere cambiar el Hito A.

La adaptación debe centralizar una regla `effective_layer(profile, requested_layer)` o equivalente:
solo Tanking/Damage reciben la capa solicitada. Debe usarse en `requirements`, `comparable_context`,
`sort_cards`, `vector_dominates`, cards y Witness/Why. Las condiciones actuales del tipo
`profile != AntiControl` deben reemplazarse por una comprobación positiva de perfiles con capas.

En UI recomiendo **deshabilitar Layer** y explicar «Solo para Tanking/Damage» cuando no se seleccione
ninguno. Mantener su valor en el estado; reactivarlo al volver a seleccionar uno. Backend debe ignorar
una capa válida irrelevante aunque llegue en la petición. ANTI_CONTROL es un identificador interno
de evaluación, no una opción válida del filtro Layer; la validación existente lo rechaza.

## 4. Propuesta de integración visual

Un único acceso Mechanical Impact para Ninjas, con cuatro chips:
**Tanking · Damage · Control · Anti-Control** y la misma leyenda de cinco bandas.
Control dejaría de ser un tercer botón de Evaluation. Current Profiles puede permanecer como
comparación legacy, mutuamente excluyente con Mechanical Impact; ningún perfil pulsa otro evaluador.
Gear conserva su recorrido anterior. No se añade una pantalla principal nueva.

Minimum sigue como valor común rápido. Al combinar perfiles, un refinamiento «Mínimos por perfil»
permite excepciones visibles, por ejemplo Damage Very High / Control High. La tarjeta y Por qué
deben mostrar cada requisito con su banda, mínimo efectivo y cumple/no cumple.
No es necesario ampliar los mínimos disponibles a Minor/Exceptional para admitir ese ejemplo;
las cinco bandas de resultados se mantienen. Cualquier ampliación de opciones sería una decisión
adicional, sin alterar umbrales de clasificación.

Las funciones Dealer/Support se convierten en **filtro contextual de Control**, no evaluadores.
Aplicaciones, compatibilidad, variantes, counters y apertura pasan al panel Por qué, reutilizando
los componentes del Hito B. Detalles de estados y pareja potencial pueden vivir en filtros avanzados;
no necesitan ocupar permanentemente la barra principal.

En cards: badge Control con banda aprobada, etiqueta «Aplicador», «Apoyo» o ambas, y explicación
breve del criterio alcanzado. En Por qué: bandas de subcapacidades, condiciones del testigo,
aplicaciones AND/OR/procs, apoyo elegible/excluido y procedencia. La apertura y counters siguen
visibles separados, salvo que se apruebe explícitamente su participación en una banda.
La lista utiliza el orden de cumplimiento mecánico; los órdenes especializados del Hito B no
sustituyen ese orden principal ni generan un ranking combinado.

## 5. Información disponible y reutilización del Hito B

| Capacidad existente | Reutilización | Trabajo adicional para bandas |
|---|---|---|
| 93 aplicaciones / 72 RATE_BASED / 21 DIRECT / 18 estados / 9 grupos OR | Lectura de EntitySignals y estado canónico intacta | Política de clasificación por habilidad/variante |
| Dealer y apoyo nominal | `control_report`, sin parsear descripciones | Distinguir presencia nominal de contribución elegible para un requisito |
| Tasa, duración, alcance, función, limpieza | Descriptores y presentación existentes | Criterios de calidad aprobados; sin sumas de tasas |
| AND, alternativas OR y grupos independientes | Identidades y relaciones intactas | Regla de banda para ramas heterogéneas; no contar simultáneamente alternativas |
| Proc adicional, exclusión de objetivo, condiciones | Hotaru y demás descriptores intactos | Tratamiento de capacidad condicionada frente a básica |
| Control Rate propio/aura y resistencia enemiga reducida | Átomos, selectores, operaciones, etapas y compatibilidad | Certificar destinatario/aplicación y solapamiento antes de una agregación numérica |
| DIRECT sin mejora por Control Rate | Compatibilidad existente | Política propia de relevancia, sin convertir DIRECT en 100 |
| Speed, Agility/growth, rol | Apertura y evidencia separadas | Decidir si solo explican o afectan una clasificación táctica distinta |
| Inmunidades, limpieza, counters y procedencia | Evidencia contextual documentada | Sin frecuencia de meta ni penalización automática por counter conocido |
| EN/ES, detalles y diagnóstico real Rust | Componentes y herramientas existentes | Adaptar ubicación/DTO; preservar cambios ajenos de traducción |

El Hito B identifica Support por átomos favorables CcRate/EnemyCcResDown. Es una **identidad nominal**,
no una banda ni garantía de utilidad para todos. Aumentos propios, auras que incluyen/excluyen al emisor,
apoyos a determinadas natures y selecciones por ranking no son intercambiables. Otros mecanismos
compatibles necesitarán identidad y evidencia existentes; no se declararán apoyo solo por tener Speed.

Ejemplos registrados: Shikamaru tiene Wind Bound/Curse Fixation globales independientes y aumento
propio +10. Nezuko tiene Freeze/Seal RATE_BASED y Poisonous Wind DIRECT; su aura +25 incluye al emisor
pero solo Water/Wind/Thunder. La aura puede favorecer los RATE_BASED compatibles, nunca el DIRECT.
Hotaru conserva dos intentos posibles pero solo uno sin proc. Daiguren Toshiro conserva Charm global
95 y Assaulter; ese rol no borra su capacidad. Una supresión al enemigo con mayor resistencia conserva
selector/ranking/cantidad y no se convierte en general o global.

Se necesitan **dos subevaluaciones internas**: aplicación y apoyo. Así un gran Support sin CC propio
puede obtener una banda alta de apoyo sin una penalización automática por Dealer ausente. Un dealer
DIRECT sigue siendo Dealer aunque su aumento propio de Control Rate no le resulte útil.
Cómo reducir esas dos bandas al requisito Control todavía requiere aprobación: máximo con motivo
ganador, rama elegida por función, exigir ambas u otra regla explícita. No se implementa ninguna ahora.
Las dos subbandas no deben aumentar por sí mismas el número de requisitos de Match: Control sigue
siendo un perfil. Cualquier diferencia por lado/Impact debe fijarse explícitamente mediante D7.

### 5.1 Adaptaciones de contexto necesarias

La compresión actual de aliados se basa en selectores recibidos, sin conocer su kit. Para Control,
dos aliados alcanzados por la misma aura pueden ser distintos: RATE_BASED, exclusivamente DIRECT,
sin CC, o con estados/alcances diferentes. No se pueden reutilizar ciegamente las equivalencias.
Las consultas con Control deben añadir la firma relevante de capacidades y etapa del receptor
a su clave de contexto; las consultas sin Control conservan la equivalencia actual.

El reporte actual de compatibilidad global indica que existe algún RATE_BASED útil; no ofrece una
matriz completa aporte→aplicación ni prueba detallada de cobertura compartida para debuffs restringidos.
Los casos restringidos quedan potenciales. Para clasificarlos hace falta un adaptador de contexto
y pruebas de selector/estado/temporalidad; los átomos fuente ya contienen esa información.
Ranking, random y condiciones no demostradas permanecen condicionados, sin simular rivales.

Si se examina el kit de un dealer aliado, su etapa debe quedar explícita. Propuesta conservadora:
usar la política Stage de la consulta para ambos actores; Current exige etapa inequívoca para cada
receptor evaluado y no usa MAX como sustituto silencioso. Es una hipótesis de descubrimiento, nunca
una formación guardada. Nature y variante deben coexistir con las del testigo Damage/Tanking.

Las claves de agrupación de natures, pruebas de equivalencia y caché deberán incluir evidencia
Control cuando se seleccione. No mezclar variantes Normal/Special ni sumar skills distintas como
simultáneas; conservar PUBLISHED_UNSPECIFIED. Si no se demuestra coexistencia, mostrar alternativas.

## 6. Decisiones mecánicas pendientes de aprobación

Las etiquetas de cinco bandas pueden reutilizarse ya; su significado para Control no está decidido.
Estas preguntas son decisiones de clasificación, no carencias de documentación de las 93 aplicaciones.

| Decisión | Alternativas que deben concretarse | Consecuencia |
|---|---|---|
| D1. Referencia de bandas | Rúbrica absoluta mecánica, comparación relativa por componentes, o modelo híbrido explícito | Determina si altas de catálogo/Benchmark cambian bandas de Control |
| D2. Calidad del Dealer | Función, limpieza, cobertura, duración y tasas: criterios de cada banda y requisitos necesarios | Permite clasificar sin equivaler dos 90 a 180 ni copiar Anti-Control |
| D3. DIRECT frente a RATE_BASED | Cómo comparar capacidad directa y tasas explícitas conservando mecanismos distintos | DIRECT no adopta tasa 100 ni escala con Control Rate |
| D4. OR y procs | Banda de rama mínima, intervalo de capacidades, otra regla aprobada; aporte adicional condicionado | Impide clasificar Baryon/Kurotsuchi/Hotaru por aplicaciones nominales simultáneas |
| D5. Apoyo | Umbrales y relevancia de buff propio/aliado, cobertura, supresión enemiga y condiciones | Un Support sin skill CC puede destacar; selección restringida conserva límites |
| D6. Banda del perfil | Any de subcapacidades, rama elegida Dealer/Support, Both u otra reducción explícita | Decide qué satisface «Control High» y cómo se explica sin doble contar |
| D7. Impact y Control | Semántica de Self/Allies aplicada a Dealer y Support; número de requisitos | Evita transferir una skill al aliado o contar dos veces un Dealer propio |
| D8. Apertura y counters | Evidencia separada o intervención de una política táctica/counter versionada | Evita una fórmula de Speed desconocida y preferencias de meta universales |
| D9. Condiciones y desconocidos | Capacidad nominal, elegibilidad para mínimo, posibles límites de banda y estado sin clasificar | Evita certificar procs/variantes/selecciones desconocidas como garantizadas |

Para D7 hay una diferencia semántica importante: en el motor numérico **Impact es el beneficiario**,
pero en CC la skill pertenece al **aplicador** y apunta a enemigos. Dos opciones a aprobar:

1. Mapear Dealer a la capacidad propia/Self; Support se evalúa para el aplicador Self o un aliado
   real según Impact. En Allies un Dealer propio no se atribuye al receptor. Self+Allies puede exigir
   capacidad propia y apoyo real a otro dealer, si así se define el requisito Control.
2. Mantener Dealer como capacidad del emisor independiente de Impact y aplicar Impact solamente al
   apoyo. Es más flexible, pero requiere especificar qué significa Self+Allies para Control y evitar
   duplicar el mismo Dealer como dos requisitos.

La primera opción conserva más directamente la semántica por destinatario existente; la segunda
conserva la visibilidad del aplicador al buscar impacto aliado. Ninguna debe elegirse tácitamente.
Los demás perfiles conservan su contrato cualquiera que sea la decisión.

Recomendación provisional: guardar ambas subbandas y todos sus motivos, no fusionar Dealer/Support
mediante pesos; mantener apertura y counters como evidencia separada hasta acordar una política.
No se proponen valores, tiers por estado, umbrales ni promociones automáticas.

## 7. Contrato y cambios técnicos propuestos

### 7.1 Consulta y requisitos

Añadir CONTROL a `MechanicalProfile` y un mínimo opcional por perfil, conservando `min_band` como
fallback para peticiones anteriores. Por ejemplo, **contrato propuesto, todavía no implementado**:

```json
{
  "profiles": ["DAMAGE", "CONTROL"],
  "min_band": "HIGH",
  "profile_minimums": {"DAMAGE": "VERY_HIGH", "CONTROL": "HIGH"},
  "impact": "SELF_ONLY",
  "layer": "ATTACK_DEFENSE",
  "stage": "MAX",
  "match_count": null
}
```

Validar perfiles únicos, overrides solo para seleccionados y mínimos admitidos. Cada RequirementResult
necesita su mínimo efectivo además de present/band/meets_minimum. MechanicalFulfillment.minimum
puede conservar el fallback por compatibilidad, pero UI no debe afirmar un mínimo común cuando hay
overrides. Self+Allies usaría el mínimo de cada perfil en ambos lados, sujeto a la decisión D7.

En el ejemplo, Damage se clasifica por su vector Attack/Defense MAX y compara con Very High;
Control se clasifica por su política propia, **sin Layer**, y compara con High. Ambos deben cumplir
en un mismo contexto válido. Any permitiría Self o un aliado completo compatible, sin elegir el
máximo Damage Self y máximo Control Ally como si fueran un testigo conjunto.
Match Todos exige ambos; K-de-N seguiría relajando intensidad, conservando presencia y mostrando
el requisito que no cumple. No se añade puntuación global Damage+Control.

### 7.2 Evaluador y salida

Mantener `engine::strategic::control` como proyección declarativa de capacidades. Añadir una política
de evaluación Control versionada que reciba reporte, contexto y referencias aprobadas, y produzca
subevaluaciones Dealer/Support, presencia elegible, banda seleccionada y motivos/procedencia.
La política de bandas permanece separada de identidades y propiedades del catálogo.

`application::mechanical_discovery` integra ese resultado en sus testigos, elecciones, cumplimiento,
cards y explicación. Los perfiles numéricos siguen llamando a sus evaluadores actuales.
`ProfileAssessment` hoy exige primary_layer y layers: ampliar la salida para evidencia Control
sin inventar una capa seleccionable DR/AIR/ATK-DEF ni una métrica escalar falsa. Una opción contenida
es primary_layer opcional y detalle Control tipado opcional; valores antiguos mantienen su forma
y contenido. TypeScript debe tratar Control explícitamente, sin asumir `.layers.find(...)!`.

No incorporar CcApplication al sumador de `NominalImpact`, ni convertir skills/procs en talentos
Static para eludir sus exclusiones. Si se aprueba una magnitud homogénea de apoyo RATE_BASED,
reutilizar las pruebas de selectores/general_envelope y la aritmética firmada donde corresponda;
no transformar calidad de estados y DIRECT en puntos para poblar una mediana.

Poblaciones/referencias de Control solo se añadirían después de D1 y D5. Si su rúbrica es absoluta,
Benchmark no la renormaliza: la explicación distinguirá referencia numérica y política Control.
Si es relativa, deberá separar poblaciones homogéneas y subfunciones, preservar provenance y
declarar cuándo es imposible obtener percentil. No cambiar las 22 poblaciones existentes.

Incluir versión de política/contexto en cachés nuevos. Evitar adjuntar todos los counters repetidos
en cada card: resumen en lista y detalle diferido en Por qué. Reutilizar registro de átomos y
decodificación lossless, extendiendo tipos y pruebas de los descriptores CC.

### 7.3 Piezas reutilizables y puntos de modificación

| Pieza | Acción propuesta |
|---|---|
| Hito A: dominio, stats, Intake, paquete y descriptores | Mantener intactos; no se detectó defecto del contrato |
| `control_report`, aplicaciones y `control_counters` | Reutilizar; adaptar prueba contextual de apoyo cuando haga falta |
| `DiscoveryIndex`, señales por etapa, identidad/cache Tauri | Compartir; integrar en MechanicalIndex, sin índice paralelo nuevo |
| MechanicalRequest/RequirementResult/Fulfillment | Perfil Control, override de mínimos y requisitos según D7 |
| SourceRows/equivalencias/testigos | Añadir capacidades CC relevantes y contexto real de receptor |
| assessment/choices/selected/sort_cards | Incorporar política Control y neutralizar Layer fuera de Tanking/Damage |
| mechanicalApi DTO/registro de átomos | Extensión tipada compatible y explicación sin magnitud ficticia |
| MechanicalDiscovery/MechanicalWhy | Cuarto chip, bandas, mínimos por perfil y detalle avanzado reutilizado |
| DiscoveryEvaluation | Quitar Control como evaluador principal; selección exclusiva Mechanical/Current |
| ControlDiscovery EN/ES/componentes | Trasladar resumen/detalle/compatibilidad a Mechanical; conservar presentación reutilizable |
| GuidedDiscovery/Current Profiles/gear | Conservar recorrido legacy; decidir retirada del acceso especializado después de paridad, sin borrar motor o evidencia |
| Herramientas DEBUG/diagnóstico | Adaptar consultas a Mechanical cuando exista política aprobada; mantener aislamiento |

## 8. Plan incremental después de la aprobación

1. **Cerrar la política:** D1–D9, ejemplos por banda y casos de frontera. Definir presencia de
   Dealer/Support y su relación con Impact antes de traducirlas a código.
2. **Contrato y Layer:** overrides de mínimos compatibles y regla positiva de perfiles con capas.
   Reproducir/corregir el fallo Anti-Control/Attack-Defense. Primero conservar resultados antiguos.
3. **Contexto Control:** conectar capacidades al testigo; receptor RATE_BASED real y etapa explícita,
   agrupaciones/refinamientos de equivalencia, procedencia y variantes coherentes.
4. **Clasificación:** política independiente versionada con motivos; subbandas y reducción aprobada.
   Ningún peso, threshold o nombre de ninja implícito. Aplicar presencia/mínimos/Match existentes.
5. **UI unificada:** cuarto perfil, mínimos por perfil, Layer deshabilitado cuando no aplica, cards,
   Por qué y detalles CC existentes. Retirar la ambigüedad de navegación sin perder selección/carga.
6. **Paridad y revisión:** queries reales, regresión completa, nuevo DEBUG aislado y diagnóstico
   Mechanical actualizado. Esperar revisión manual; no cerrar ni hacer commit automáticamente.

### Validación que debe acompañar la adaptación

- Cobertura intacta: 81 ninjas, 89 entradas, 51 con CC, 93 aplicaciones, 72/21, 18 estados, 9 grupos.
- Shikamaru/Anko AND; Baryon una pareja OR; Kurotsuchi dos grupos independientes; Hotaru único 35%;
  Nezuko/Terumi DIRECT+RATE_BASED; Toshiro Assaulter admitido. Esperados de banda solo tras aprobación.
- Control Rate no mejora DIRECT; buff propio no alcanza aliado; inclusión/exclusión, nature, rol,
  género, ranking, alcance del debuff y despertar correctos. Support sin aplicación propia no
  obtiene penalización automática por ese hecho. UNKNOWN no se transforma en DIRECT ni RATE_BASED.
- Layer None/DR-AIR/Final/ATK-DEF deja idénticos banda, presencia, orden y explicación efectiva
  en Control/Anti-Control solos y combinados entre sí. En mezclas solo cambia Tanking/Damage.
- Damage Very High + Control High / Max / ATK-DEF exige los dos mínimos efectivos, testigo coherente,
  alternativas válidas y orden por cumplimiento; no mezcla Nature ni receptor entre perfiles.
- Match Todos/K-de-N y Self/Allies/Self+Allies según D7, sin duplicar presencia ni subfunciones.
- Tasas/Speed/Agility/duración no se suman entre magnitudes incompatibles. Skills posteriores no
  aportan apertura inicial. No limpiable no significa inmune a prevención ni éxito garantizado.
- Requests antiguos sin overrides/Control preservan candidatos, bandas, referencias y orden,
  salvo la corrección explícita del error Layer. Legacy/Equipment/Accessories y catálogos intactos.
- Serialización/decodificación/registry, cache por revisión/etapa/política, referencias por fechas,
  condiciones desconocidas, pequeños benchmarks y desempeño sin expansión duplicada de envelopes.
- UI EN/ES, carga, selección, paginación, navegación exclusiva y conservación del Layer al volver
  a Damage/Tanking; pruebas reales de escritorio con SQLite/WebView2 aislados.

## 9. Riesgos y alcance de esta iteración

Los principales riesgos de regresión son cambiar globalmente las equivalencias de receptores,
incorporar CC a poblaciones numéricas antiguas, reutilizar condiciones `!= AntiControl` para Layer,
copiar la exclusión de skills de la proyección numérica, clasificar máximos de contextos incompatibles,
y cambiar Match/counts sin definir Impact de Control. Los nuevos criterios deben quedar acotados al
perfil Control y preservarse los outputs sin él mediante pruebas de paridad.

El catálogo de counters no es una distribución del meta. No minimizar capacidad contra todos los
equipamientos e inmunidades posibles como si todos estuvieran activos: eso convertiría evidencia
contextual en una formación enemiga ficticia. Cualquier preferencia de meta exige política externa,
explícita y revisable, nunca una propiedad nueva del ninja ni una excepción por nombre.

Esta investigación leyó código, contratos, pruebas y diagnósticos reales; confirmó la ruta Layer
mediante cuatro consultas IPC del DEBUG existente. No recompiló ni implementó cambios del motor,
interfaz, datos o traducciones. El proceso de revisión usó solo el perfil aislado de `target`,
verificó que el hash del catálogo no cambiara y terminó únicamente su propio proceso hijo.
Único entregable de producción añadido: este Markdown. Todo el trabajo previo del Hito B y los
cambios ajenos EN/ES se conservan. Las pruebas completas enumeradas en el informe anterior son
históricas; esta iteración no afirma haberlas ejecutado de nuevo.

## Referencias del código inspeccionado

- [MechanicalRequest, referencias, evaluadores, requisitos y orden](../../crates/application/src/mechanical_discovery.rs):
  `source_rows`, `band_value`, `assessment`, `build_populations`, `requirements`, `choices`,
  `comparable_context`, `sort_cards`, `discover_mechanical`, `explain_mechanical`.
- [Normalización y bandas](../../crates/engine/src/strategic/normalize.rs):
  `BandThresholds`, `NormalizationConfig`, `PopulationStats`, `normalize`.
- [Proyección numérica](../../crates/engine/src/strategic/impact/project.rs) y
  [envolvente de rival general](../../crates/engine/src/strategic/impact/envelope.rs).
- [Capacidades de Control del Hito B](../../crates/engine/src/strategic/control.rs) y
  [integración actual en Current Profiles](../../crates/application/src/strategic_discovery.rs).
- [Navegación de evaluadores](../../frontend/src/DiscoveryEvaluation.tsx),
  [MechanicalDiscovery y Por qué](../../frontend/src/MechanicalDiscovery.tsx),
  [contrato TypeScript](../../frontend/src/mechanicalApi.ts) y
  [presentación Control reutilizable](../../frontend/src/ControlDiscovery.tsx).
- [Comandos Tauri y caché](../../src-tauri/src/strategic.rs),
  [pruebas mecánicas existentes](../../crates/application/tests/mechanical_discovery.rs) y
  [pruebas de capacidades CC](../../crates/application/tests/control_discovery.rs).
- [Arquitectura histórica Mechanical Impact](../46-mechanical-impact-discovery.md),
  [cumplimiento flexible](2026-10-08-mechanical-flexible-match.md),
  [regla del vector defensivo](2026-10-08-defensive-vector-bands.md) y
  [Hito B previo](2026-10-09-control-hito-b-implementacion.md).
