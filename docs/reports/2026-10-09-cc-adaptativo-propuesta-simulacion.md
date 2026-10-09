# CC en Mechanical Impact — modelo adaptativo y simulación exploratoria

> CC Boost: las bandas separadas por disponibilidad de la revisión B v6 posterior fueron
> rechazadas. Consultar la [referencia común de 34 potenciadores](2026-10-09-cc-boost-referencia-comun-propuesta.md).
> Application B v6 se conserva sin modificaciones; los resultados v4 siguientes son históricos.

> Actualización: B — amplitud queda aprobado como punto de partida. Las comprobaciones y ajustes
> posteriores están en [B — comprobaciones focalizadas](2026-10-09-cc-B-comprobaciones-focalizadas.md).
> Este documento conserva los resultados v4 como referencia original; no se han integrado bandas.

2026-10-09. **Propuesta experimental; no aprobada ni integrada en la aplicación. Sin commit.**
La adaptación estructural de cinco perfiles está aprobada. Este documento sustituye los gates
mecánicos del borrador anterior: no hay un requisito permanente de dos/tres CC, una tasa 90/100
ni un aporte +30/+35 para obtener una banda.

Consultar el [inventario completo de puntuaciones y bandas experimentales](2026-10-09-cc-adaptativo-inventario-experimental.md).
Incluye BASE/MAX, tres escenarios, cada componente normalizado y su contribución ponderada,
los cambios de banda al evolucionar el catálogo y la sensibilidad de parámetros.

## Recomendación y alcance

Recomiendo **B — amplitud**, como punto de partida para la discusión: da más importancia a
intentos y cobertura que A, mantiene persistencia/tasa como bloque dominante y conserva una
iniciativa moderada. No es una fórmula demostrada óptima. Los datos permiten comprobar sus
consecuencias; no determinan por sí solos cuánto nos importa cada propiedad del juego.

Política ejecutada por la herramienta: `cc-adaptive-composite-experiment-v4-20261009`.
Solo se añadieron herramientas de análisis, sus pruebas y documentación. Rust, frontend,
contrato del Hito A, catálogo, interfaz estructural del Hito B y perfiles personales permanecen
intactos. La aplicación continúa mostrando CC sin bandas definitivas.

La puntuación de 0–100 es un **índice comparativo**, no una probabilidad, Control Rate, velocidad,
estadística final equipada ni predicción de combate. Tampoco se suma con Damage o Tanking.
Las cifras de dos decimales permiten reproducir el experimento; no representan precisión física.

## Fuente real y unidad de observación

Entrada: `target/mechanical-cc-calibration-validated-20261009/mechanical-cc-diagnostic.json`.
SHA-256: `333134cfd67bb30cad648df05c4009db9e9c94416cdc71701f0ded6b48b1ded1`.
Procede del paquete generado y de las consultas reales de Rust, no de las expectativas de una
auditoría. El paquete se lee adicionalmente solo para las fechas de publicación; el resultado
registra también el hash de esos metadatos.

BASE/MAX conservan 81 ninjas, 93 aplicaciones nominales, 72 RATE_BASED, 21 DIRECT, 18 estados
y nueve grupos OR. Hay 47 aplicadores; 39 pueden usar RATE_BASED y ocho son exclusivamente
DIRECT. Potenciación identifica 30 fuentes BASE y 34 MAX: 23/25 con puntos compatibles previos
a la habilidad, respectivamente. Las restantes son potenciales condicionados/restringidos.

Una observación por **ninja**, no por estado, rama OR, Nature o despertar. Cada valoración se
obtiene de un testigo real: habilidad + variante + etapa + Nature propia + contexto de objetivos.
Se puntúan sus alternativas coherentes y se conserva la de mayor puntuación en cada escenario.
Nunca se fabrican dos habilidades simultáneas ni se juntan máximos de distintas builds.

Para construir cada referencia de componente se toma una capacidad máxima documentada por
ninja para ese componente. Es una **envolvente estadística**, no el vector que se puntúa. Las
envolventes de diferentes ejes pueden venir de testigos distintos; no se suman. Esta decisión
evita contar seis builds como seis observaciones, pero favorece una referencia de capacidad
potencial. Debe aprobarse expresamente; una futura alternativa sería iterar representantes
coherentes por escenario, que introduce dependencia de selección y riesgo de circularidad.

## 1. Extracción de características de Aplicación

Sea `b(a)` el peso documentado de selección de una rama OR; vale 1 en un AND independiente.
Sea `p(a)` la probabilidad documentada de **realizar el intento**, no de aplicar el estado.
Usamos `m(a)=b(a)·p(a)`. Un OR 50/50 aporta en conjunto un intento; dos grupos independientes
aportan dos. No ejecutamos tiradas. No se multiplica otra vez el 35% de Hotaru por una falsa
tasa DIRECT de 100 ni por una segunda comprobación de proc.

| Componente | Definición del dato | Referencia/normalización |
|---|---|---|
| P — persistencia | Fracción ponderada de intentos principales cuyo estado es no limpiable | Propiedad categórica acotada: 0 limpiables, 1 todos no limpiables; mezclas AND/OR conservan su fracción. No se resta valor a una propiedad porque sea habitual |
| R — tasa | Media de las tasas nominales compatibles de los intentos principales RATE_BASED, ponderada por selección/proc | Población RATE_BASED homogénea; no sumatorio de porcentajes. DIRECT tiene R ausente |
| N — intentos | Suma de masas de intentos principales compatibles en una misma habilidad/variante y contexto de objetivos | Población de cantidades de intentos, con una observación por aplicador |
| C — cobertura | Distribución de alcance de esos intentos: un objetivo; conjunto múltiple/cualificado; todos sin restricciones | Categorías ordinales comparadas por rangos; no se supone un equipo de cinco ni se traduce ALL en cinco intentos |
| I — apertura | Bloque de rol, growth relativo y modificadores propios compatibles de Speed/Agility previos a actuar | Subcomponentes separados, normalizados en sus unidades; no fórmula de Speed |
| D — duración | Media de rondas documentadas, ponderada por masas de intento | Población de duraciones. Si es constante, se retira del presupuesto comparativo |
| X — complementos | Masa independiente de intentos complementarios, con modo, persistencia y alcance propios | Bloque pequeño y acotado; incluye DIRECT adicional y los intentos RATE_BASED no usados como capacidad principal; no se incluye otra vez en N/P/C |

La ruta principal usa RATE_BASED cuando existe en la habilidad evaluada; sus DIRECT independientes
se registran en X. Para exclusivamente DIRECT, los intentos principales son DIRECT y N incluye
sus procs. El número de enemigos seleccionados pertenece a cobertura: Charm sobre dos enemigos
es un intento con varios objetivos, no dos estados independientes sobre cada enemigo.

**Frontera de capacidades de la misma habilidad.** Puntuar únicamente la media de todos los
intentos puede generar una patología: añadir un CC limpiable diluye P y empeora controles no
limpiables ya existentes. Se evalúan por ello las subcapacidades formadas por grupos independientes
completos de la misma skill; un OR nunca se fragmenta ni se elige a voluntad su mejor rama.
La habilidad sigue intentando todos sus efectos reales: la selección es un foco de evaluación,
no una opción de combate. Los intentos fuera del foco quedan como complementos y en la evidencia
completa. La frontera garantiza que un añadido independiente no reduzca la capacidad anterior
con referencias fijas; las bandas sí pueden cambiar si cambia la población de comparación.

La tabla del inventario muestra N principal y las contribuciones X. El JSON conserva los
efectos evaluados, complementos y **todas** las aplicaciones originales de la habilidad.

Ejemplos de extracción: Shikamaru N=2, R=100; Anko N=2, R=95; Nezuko N=2, R=115 y X con un
DIRECT limitado en build compatible; Baryon N=2, no 3; Kurotsuchi N=2, no 4, P=0,5 porque uno de
sus grupos es no limpiable y el otro limpiable; Hotaru N=1,35 y R ausente; Orochimaru from Boruto
N=3, R=90 y un DIRECT adicional. La frontera puede elegir para Kurotsuchi su primer grupo
no limpiable, N=1/P=1, con el segundo grupo limpiable como complemento: los dos intentos
reales siguen siendo dos. N=1,35 es una esperanza de intentos publicados por uso, no
1,35 enemigos controlados ni una garantía de segundo Charm.

### Selectores, restricciones y unión global

No todos los intentos nominales pueden alcanzar al mismo conjunto de enemigos. Se comprueban
las clases declaradas de rol/Nature/género, sin generar una formación ni simular ataques.
Un mismo enemigo no se considera simultáneamente Fire y Water. Los selectores de identidad/
grupo desconocidos permanecen condicionados, sin inventar pertenencia.

Si varias cláusulas ALL cubren en unión todas las clases, puede existir cobertura global de la
habilidad aunque ningún estado aislado diga ALL sin restricciones. El testigo global conserva
**el mínimo coherente de intentos, persistencia y tasa entre esas clases**, no el mejor de una
clase pegado a la cobertura de otra. También conserva un testigo local condicionado si interesa.
La unión no convierte todos los intentos en globales: uno ALL y otro aleatorio conservan
50% de masa global y 50% limitada, no dos controles globales. Las ramas excluidas por alcance
siguen perteneciendo al OR al comprobar la prueba global.
Un OR debe cubrir una clase en todas sus alternativas para probar esa cobertura; un proc solo
potencial no prueba cobertura garantizada de intentos. Género desconocido impide completar una
unión Male/Female como si hubiera sido confirmado.

Caso relevante: Pain Animal Path tiene cuatro cláusulas DIRECT por Nature que, juntas, cubren
las seis naturalezas. El testigo global tiene **un intento compatible por clase**, no cuatro
simultáneos sobre cada enemigo. Esto amplía la descripción analítica de la cobertura, sin
corregir ni modificar sus aplicaciones del Hito A. El inventario previo de aplicaciones
individuales limitadas no significaba ausencia de esta cobertura por unión.

Duración, condiciones de activación, variantes, HP actual/selección posterior al daño, desempates
UNKNOWN, funciones del estado y propiedades de la fuente permanecen en la evidencia. Freeze,
Seal, Charm, Blind, etc. no reciben una jerarquía universal. No limpiable no significa inmune a
prevención: las inmunidades/counters se explican, pero no se supone un rival concreto equipado.

## 2. Normalización numérica y categórica

Se reutiliza la filosofía y las operaciones básicas de `strategic/normalize.rs`: cuantiles
tipo 7, midrank ECDF, empates y contracción hacia la mediana para cohortes pequeñas. No se copia
la extracción de templates ni ADJUSTED_25. La ausencia de aplicación no entra como cero en la
población de tasas de los 39 aplicadores; se informa aparte. Un cero real dentro de un componente
—por ejemplo, cero persistencia en controles limpiables— sí es un dato significativo.

Para un valor numérico `x`, población `V` y tamaño `n`:

```text
q(x,V) = (nº menores + 0,5 · nº empatados) / n
qₛ = (n · q + 3 · 0,5) / (n + 3)
M = mediana(V); H = Q3(V) − Q1(V)
λ = H / (H + τ · |M|), con τ = 0,05 en la propuesta
q꜀ = 0,5 + λ · (qₛ − 0,5)
z = 0,7 · q꜀ + 0,3 · x / (x + M)
```

Todos los términos de `z` son adimensionales y acotados. El término de magnitud distingue una
mejora pequeña de una extrema sin dejar que una tasa 10000 domine ilimitadamente. El de rango
expresa posición relativa, conservando empates. La corrección de contraste reduce la influencia
del rango cuando la dispersión es diminuta respecto a la magnitud habitual.

Si M=0 se usa el rango contraído sin ratio. Si la población es constante, se usa 0,5 neutral.
Para cobertura ordinal se usa qₛ por categoría y se promedia **después de normalizar**, según
las masas de intentos; los códigos 0/1/2 son etiquetas ordenadas, no fracciones de enemigos.
La persistencia es una propiedad funcional categórica conocida, no un percentil de popularidad.

`τ=0,05`, la mezcla 70/30 y el pseudotamaño 3 son hipótesis de política. No son constantes del
juego ni una precisión de publicación conocida. Su sensibilidad se ha probado y requiere
aprobación. El 5% no es un umbral de tasa ni fija una banda de ningún ninja.

### Apertura y correlación

I = 40% growth normalizado entre aplicadores del mismo rol + 20% indicador Supporter +
30% modificadores propios de Speed normalizados + 10% modificadores propios de Agility.
Si hay ≤3 pares del mismo rol, el growth relativo es neutral, con incertidumbre explícita.
Se conservan los valores y tamaños de referencia; la ventaja de rol no calcula Speed final.

Los modificadores son un ledger de puntos compatibles previos a skill, separados por stat,
sin convertir Agility en Speed. Auras propias que incluyen al emisor sí cuentan. No se añaden
buffs posteriores a la habilidad ni beneficios de ninjas externos no presentes en el contexto.
Normal/Special conserva su identidad, sin inventar una penalización de Fury o frecuencia.

En los testigos reales B, Spearman entre Agility de ficha y growth es ≈0,9993: **la Agility de
ficha se muestra, pero no recibe otra ponderación**. Growth/Speed tiene correlación ≈0,7067;
ambos quedan dentro de un único presupuesto I, no como dos ventajas con pesos principales.
Intentos/cobertura ≈0,2788; persistencia/intentos ≈0,0429 en la selección B de la frontera. No se declara independencia estadística:
se evita añadir además “número de intentos persistentes globales”, que duplicaría esos ejes.

## 3. Tres escenarios de ponderación

| Escenario App | P | R | N | C | I | D | X |
|---|---:|---:|---:|---:|---:|---:|---:|
| A — prioridades | 30% | 28% | 14% | 12% | 10% | 3% | 3% |
| B — amplitud, recomendado para revisar | 28% | 24% | 18% | 15% | 10% | 2% | 3% |
| C — apertura | 28% | 26% | 13% | 12% | 15% | 3% | 3% |

P/R siguen siendo el bloque dominante; B dedica 33% a N/C y C ensaya mayor importancia de
apertura. No son pesos estimados de victorias observadas: son la traducción explícita y
discutible de las prioridades de producto. No hay datos de combate para aprender esos pesos.

`S = 100 · Σ(wⱼ·zⱼ) / Σ(wⱼ aplicables)`. Una duración constante no añade información y se retira.
En DIRECT exclusivo R y X son ausentes, no cero ni base 100: sus pesos se redistribuyen entre
P/N/C/I/D. No se normaliza DIRECT contra una población ficticia de tasas.

Esta ruta permite evaluar DIRECT por sus mecánicas propias y compararlo en el mismo catálogo,
pero la redistribución es una **decisión normativa importante**: aumenta la importancia relativa
de persistencia y cobertura. No prueba equivalencia física entre mecanismos. Debemos aprobarla
y conservar modo/pesos efectivos en Why. Un DIRECT lento limitado y uno global con apertura
favorable no reciben la misma valoración.

X = `d/(d+mediana positiva de d) · (0,7·persistencia complementaria + 0,3·cobertura complementaria normalizada)`.
Ausencia de adicional da X=0. Es un beneficio complementario acotado en su presupuesto del 3%.
Cada complemento conserva RATE_BASED/DIRECT y su tasa real o ausencia; X no les inventa una
tasa común. No se suma en N principal ni convierte Poisonous Wind en una aplicación global a 115.

## 4. Bandas sobre la distribución de S

Las bandas se calculan sobre **los Scores resultantes por ninja**, no sobre el número bruto
de CC o puntos de Control Rate. La referencia contiene solo candidatos que tienen esa función.

```text
pₛ = (n · midrank(S, Scores) + 3·0,5) / (n+3)
κ = IQR(Scores) / (IQR(Scores) + ε · |mediana(Scores)|), ε=0,01
p꜀ = 0,5 + κ · (pₛ − 0,5)
Minor: p꜀ < 0,35
Moderate: 0,35 ≤ p꜀ < 0,60
High: 0,60 ≤ p꜀ < 0,80
Very High: 0,80 ≤ p꜀ < 0,93
Exceptional: p꜀ ≥ 0,93, con evidencia robusta y estable
```

Se ensayaron las fronteras percentiles existentes de Mechanical Impact y se conservan como
recomendación inicial. **No** se conserva su guard de ratio estrictamente superior a la mediana
para High: aquí la mediana de un bloque homogéneo puede compartir rango alto por empates.
Tampoco se aplica sustracción de template al CC habitual: borraría capacidades reales que
precisamente queremos comparar. Estas diferencias permiten +30 High y +25 Moderate en el
catálogo actual, sin fijar ninguno de esos valores como regla permanente.

Para Exceptional se requiere S > Q3 + 1,5·IQR con IQR positivo. Además, se usa un control de
estabilidad: retirar sucesivamente cada bloque principal y recalcular los testigos/puntuaciones
comparables. Very High requiere que el peor rango restante siga ≥0,60; Exceptional ≥0,80.
Se usa el rango contraído por tamaño, sin amortiguación de contraste para este control. Si
el resto es idéntico en todo el pool, no hay evidencia de pérdida relativa por ese bloque y
esa retirada es neutral. No se exige un número fijo de estados o cobertura global.

El control es no compensatorio y estadístico: una característica extrema no debe ocultar que
las demás quedan claramente atrás. Puede ser conservador en capacidades especializadas; por
eso se registra el Score sin veto, el rango de retirada y la banda resultante por separado.
Ninguna regla usa nombres de ninja.

Con ≤3 candidatos se conserva Score/evidencia y queda Unbanded. Si todos empatan, Moderate
neutral, sin afirmar superioridad. Si la dispersión robusta es nula, no se certifica Exceptional.
No es necesario llenar cinco bandas; estos resultados no cambian las bandas numéricas actuales.

## 5. Resultados reales destacados, referencia MAX completa

Todas las cifras siguientes son de la simulación, **no del ejecutable**. A/B/C pueden seleccionar
distintos testigos; el inventario permite examinarlos sin combinar sus datos.

| Aplicador | A: Score / banda | B: Score / banda | C: Score / banda |
|---|---|---|---|
| Nezuko | 77,27 / Very High | 76,70 / Very High | 76,47 / Very High |
| Shikamaru | 73,70 / Very High | 73,59 / Very High | 73,49 / Very High |
| Anko | 71,59 / Very High | 71,78 / Very High | 71,49 / Very High |
| Orochimaru from Boruto | 70,71 / Very High | 71,97 / Very High | 70,45 / Very High |
| Indra & Ashura | 67,58 / Very High | 68,27 / Very High | 67,47 / Very High |
| Baryon Naruto | 66,93 / High | 67,61 / Very High | 66,49 / Very High |
| Terumi Mei | 62,66 / Moderate | 61,94 / High | 62,34 / Moderate |
| Toshiro | 62,65 / Moderate | 61,44 / Moderate | 60,88 / Moderate |
| Hotaru | 64,79 / High | 61,45 / Moderate | 61,96 / Moderate |
| Kurotsuchi | 61,93 / Moderate | 61,21 / Moderate | 61,64 / Moderate |
| Snow Sakura | 65,87 / High | 62,09 / High | 65,17 / High |
| Pain Animal Path | 68,30 / High | 65,80 / High | 64,94 / High |

Orochimaru no queda bloqueado por tasa 90 ni se convierte automáticamente en Exceptional por
tres intentos. Nezuko recibe el DIRECT complementario, sin contarlo como tercer CC global.
Baryon destaca más en B, pero su paso a Very High es sensible al control de estabilidad.

Kurotsuchi muestra por qué importa la frontera: el primer prototipo, con P=0,5 para el conjunto
completo, lo dejaba Minor y además penalizaba añadir efectos. La versión revisada evalúa su
grupo no limpiable íntegro y conserva el segundo como complemento: Moderate en los tres
escenarios. No se introdujo una excepción ni un gate para Kurotsuchi; la misma regla se aplica
a los 47 aplicadores y también cambia la valoración de otros kits mixtos.

Hotaru muestra el efecto de redistribuir el presupuesto DIRECT; no tiene R. Toshiro conserva
su aplicación global 95, pero aumentar I en C reduce su posición relativa. Snow Sakura no gana
una banda superior solo por 180: alcance limitado y estabilidad quedan visibles.

Distribución MAX: A = 15 Minor, 14 Moderate, 12 High, seis Very High; B = 15 Minor,
14 Moderate, 11 High, siete Very High; C = 15 Minor, 14 Moderate, 11 High, siete Very High.
No Exceptional real en ninguno de los tres escenarios.
Las distribuciones BASE completas y los cambios por despertar se incluyen en el inventario.

## 6. Potenciación adaptativa

Tres componentes: M, mejora compatible de una aplicación RATE_BASED; C, cobertura; A,
disponibilidad antes de la skill. M se normaliza en puntos homogéneos con la misma función z.
No se multiplica por el número de estados del receptor ni por el número de compañeros.

C combina en un solo presupuesto: 50% posición relativa del alcance enemigo del aporte
(universal/conjunto/objetivo) y 50% fracción de **otros aplicadores RATE_BASED elegibles**.
Una Nature aliada es preparable: se permite a cada compañero elegir su build, sin descontar
el número de naturalezas. Identidad/rol/género restringen el conjunto real de compañeros.
El denominador excluye al emisor si es RATE_BASED: Nezuko 38/38, no 38/39 como falsa pérdida.
Las restricciones del rival se conservan explícitas, no se tratan como decisiones del jugador.

| Escenario Boost | M | C | A |
|---|---:|---:|---:|
| A | 75% | 18% | 7% |
| B | 65% | 25% | 10% |
| C | 80% | 12% | 8% |

Se puntúa el beneficio confirmado antes de actuar cuando existe. En las nueve fuentes
restringidas/condicionadas se muestra un **Score potencial de su magnitud local documentada**,
sin añadirla a un beneficio universal disponible. Un efecto ON_NORMAL_ATTACK tiene A=0 para
apertura, sin inventar su uptime. Estas bandas potenciales no certificarían un mínimo
incondicional; esa distinción contextual debe mantenerse al implementar filtros.

En B, 16 apoyos disponibles de +30 empatan a 64,27 / High; los cinco disponibles de +25 empatan
a 50,27 / Moderate. Un +30 más restringido, como Naruko, queda Moderate: no es la regla +30=High.
Soccer Star registra −5 al enemigo con mayor resistencia, Score 25,55 / Minor **potencial**;
no se convierte en +5 universal. The Last conserva +30 compatible / High. Los +10 exclusivamente
propios de Shikamaru no convierten a Shikamaru en potenciador.

## 7. Evolución temporal y catálogo

La recomendación conserva referencias **MAX** para evaluar Base/Current/Max, igual que el
contrato actual. Base usa sus propios efectos contra la misma referencia, no una población
más débil para promocionarse. Current deberá usar contextos reales de builds guardadas y sus
etapas/receptores coherentes. Este diagnóstico solo contiene Base/Max: no se inventó un Current
ni se leyeron bases personales; etapas intermedias necesitan otra extracción real de Rust.

Full Catalogue: el filtro de fecha/rol selecciona candidatos, no cambia la referencia completa.
Selected Period: cambia los ninjas de referencia de cada componente/Score y los pares de rol.
Los receptores compatibles siguen perteneciendo al catálogo completo, como en la infraestructura
actual; el período no inventa que otros aliados dejen de existir. Fechas desconocidas no se
suponen recientes. El experimento implementa filtro por año; el contrato mensual completo
deberá reutilizar la selección existente al integrar, sin un segundo sistema de fechas.

Se ejecutó un período desde 2023 en ambos modos: 18 aplicadores y 22 potenciadores seleccionados.
En B, cambiar Full Catalogue por Selected Period cambia nueve bandas de Aplicación y cinco de
Boost: Anko, Indra & Ashura y Orochimaru from Boruto pasan de Very High a High frente a ese
período más competitivo; cinco aportes +25 pasan de Moderate a Minor. Full Catalogue conserva
exactamente los Scores y bandas del catálogo completo para los candidatos filtrados.
El JSON permite ver el cambio de referencias/bandas. También se probó BASE contra MAX. Si una
población queda vacía, la herramienta se niega a inventar una calibración; la interfaz futura
deberá mostrar evidencia sin banda y explicar la ausencia de referencia.

## 8. Experimentos sintéticos y patologías

Todos los sintéticos son vectores de características en memoria, con IDs `synthetic:` y variante
TEST_ONLY, añadidos a una población temporal. No entran en Intake, SQLite ni catálogo. Las
aplicaciones reales se extraen del motor; las fixtures prueban el modelo estadístico posterior.
Los aplicadores sintéticos heredan el perfil de apertura de la fixture Shikamaru salvo el caso
lento declarado; no son una predicción de futuros ninjas ni reglas por nombre.

| Experimento, escenario A | Resultado experimental |
|---|---|
| Tres globales a 110 / cuatro a 120 | 77,31 / 79,53; ambos Very High; cambian tres bandas existentes, sin promoción automática por contar estados |
| Cohorte de seis tasas 110–150 | Q3 de tasa cambia 100→110; doce bandas existentes cambian; tasas habituales pierden posición relativa |
| DIRECT global, dos/tres intentos con buena apertura | 81,87 / 84,93, ambos Very High en este pool; no Exceptional forzado ni tasa artificial |
| DIRECT global único con mala apertura | 66,97 / High, inferior a los anteriores; DIRECT no tiene una banda fija |
| Tasa 10000, un intento limitado limpiable | 39,75 / Minor; no promoción por porcentaje aislado |
| Cien intentos limitados limpiables | 35,07 / Minor; no promoción por cantidad aislada |
| Tres apoyos universales +35/+40/+50 | 71,80 / 73,55 / 75,77, Very High; no Exceptional forzado |
| Cuarenta apoyos universales +40 empatados | La mediana de magnitud pasa 30→40; los +40 empatan en High; cambian 25 bandas anteriores |
| Reducción local 5000 | Score potencial 80,56, pero High por inestabilidad al retirar el bloque dominante; no se vuelve universal |
| Treinta candidatos idénticos | Empate total: Moderate, sin fabricar Very High/Exceptional |
| Tres candidatos | Unbanded, con Score y evidencia conservados |
| Tasas 90…90,0029, resto idéntico | Score 64,946…64,951; todos Moderate, sin amplificar diferencias diminutas |

El primer prototipo de percentiles casi puros produjo Scores 56,07…73,83 en ese último caso
y bandas Minor…Very High. Se rechazó esa conducta; la amortiguación de contraste de v2/v3
la corrige. v3 añade estabilidad de bandas superiores: el extremo local de 5000 deja de
obtener Very High únicamente por su magnitud. Los prototipos previos se conservan en target
como evidencia de exploración, no como resultados recomendados.
v4 añade la frontera que evita dilución al ampliar una skill y corrige la mezcla de cobertura
global/limitada. Ambas propiedades tienen pruebas específicas, sin modificar el catálogo.

La mediana de **Score** puede bajar al añadir capacidades superiores: los componentes se
renormalizan y los existentes pierden rango. No es una caída de sus mecánicas reales. Solo
se comparan Scores entre pools junto con la identidad de referencia; siempre se muestran
también las tasas, cantidades y beneficios originales. No hay una escala absoluta permanente.

## 9. Sensibilidad, riesgos y decisiones para aprobar

Se ensayaron nueve combinaciones de τ numérico 2,5%/5%/10% y ε Score 0,5%/1%/2%, con pesos B.
Cambian entre cero y seis bandas de Aplicación; las de Boost actual no cambian en esa rejilla.
Las identidades afectadas están en el JSON, no solo los totales. Bajar la frontera Moderate
de 0,35 a 0,20 cambia ocho bandas App y cuatro Boost. Endurecer a 0,35/0,65/0,85/0,95 cambia
seis App. Esta sensibilidad es material y debe revisarse; no se presenta la política como
una calibración definitiva estable por demostración matemática.

Riesgos relevantes:

- DIRECT requiere una decisión explícita sobre redistribución de pesos; no es una equivalencia
  con una tasa. Un futuro DIRECT global añadido a una habilidad RATE_BASED podría merecer
  ser la ruta principal; el presupuesto complementario X no resuelve por sí solo ese caso.
- Los nueve OR auditados son RATE_BASED. Una futura pareja RATE_BASED OR DIRECT no se interpreta
  automáticamente: la herramienta rechaza esa mezcla hasta definir su agregación, sin bonus
  ficticio de un DIRECT que fuera alternativo en vez de adicional.
- Cobertura ordinal no mide cuántos enemigos reales tiene un rol/Nature. Un conjunto cualificado
  y dos aleatorios comparten nivel intermedio, con sus diferencias conservadas en la evidencia.
- El presupuesto I y sus subpesos son preferencias, no la fórmula del juego. Una muestra pequeña
  de Vanguards y la correlación growth/Speed limitan la interpretación de iniciativa.
- P es fracción persistente del foco evaluado, no número de controles persistentes simultáneos:
  N/C aporta cantidad/alcance sin duplicarlos. La frontera/complementos necesita aprobación;
  evita dilución, pero favorece destacar la parte más útil de kits heterogéneos. Su coste es
  exponencial en grupos de skill; las skills actuales son pequeñas y una integración futura
  deberá cachear/eliminar subconjuntos dominados, sin aproximar resultados silenciosamente.
- Los pisos por clases son conservadores; contextos locales se muestran como potenciales,
  no como garantía contra una formación. Empates HP, inmunidades y accesorios no simulados
  no se rellenan con supuestos para fabricar un Score.
- La suma ponderada admite compensaciones; la estabilidad limita promociones superiores,
  pero puede rebajar especialistas útiles. No elimina la necesidad de inspeccionar componentes.
- Un Score común no convierte el apoyo condicionado en un buff activo. La integración debe
  conservar band/contexto/disponibilidad por separado y no certificar mínimos imposibles.

Para aprobar la política necesitamos acordar los pesos (B o ajustes), ruta DIRECT/X, normalizador
70/30 y priors de contraste, fronteras/estabilidad, referencias MAX y tratamiento de potenciales.
La recomendación técnica es integrar **solo tras esa revisión**, reutilizando MechanicalIndex,
PopulationStats/quantiles y los testigos existentes; almacenar política + pool + componentes +
contribuciones + intervalos/contexto en Why. No implementar gates por estado, ninja o valor fijo.

## 10. Reproducción y validación

Herramienta: `tools/analyse-mechanical-cc-adaptive.py`, solo biblioteca estándar Python.
Pruebas: `tools/test_mechanical_cc_adaptive.py`. Salida completa revisada:
`target/cc-adaptive-frontier-final-20261009/simulation.json`.
Una segunda ejecución en `target/cc-adaptive-frontier-reproduction-20261009` produjo un JSON
idéntico byte a byte: SHA-256
`9e6b45fe8d6a62b7f8254075b4e169012364a28120056a4a46f54204b8a18b71`.
Los directorios de salida deben ser nuevos bajo target; no se sobrescriben perfiles.

```powershell
python tools/analyse-mechanical-cc-adaptive.py target/mechanical-cc-calibration-validated-20261009/mechanical-cc-diagnostic.json target/cc-adaptive-rerun --inventory docs/reports/2026-10-09-cc-adaptativo-inventario-experimental.md
python tools/test_mechanical_cc_adaptive.py -v
```

Para el período, añadir `--released-since 2023 --benchmark FULL_CATALOGUE` o
`--benchmark SELECTED_PERIOD`, siempre con otra carpeta de salida. No se crea un catálogo.

Las 16 pruebas pasan: extracción real, tasas propias, AND/OR, DIRECT/proc35, variantes,
pisos globales, UNKNOWN conservado, escala/empates, monotonicidad con referencia fija,
cohortes planas/pequeñas, baja dispersión, Toshiro, Hinata y evolución con extremos sintéticos,
no dilución por un CC adicional, alcance mixto ALL/aleatorio y OR global/aleatorio.
Se verificó además reproducción determinista y preservación de los hashes de Rust/frontend,
diagnóstico original y diffs previos. No se necesita recompilar el ejecutable: no se cambió
el comportamiento de la aplicación ni se activó una política de bandas.
La auditoría de alcance está en `scratchpad/control-b/cc-adaptive-scope-final.json`; los cambios
tracked anteriores se conservaron exactamente salvo las notas de continuidad de START-HERE y
CURRENT-STATE. El índice Git está vacío y HEAD sigue en `5442c532700a3c3d359fc352236b6be895eec205`.
