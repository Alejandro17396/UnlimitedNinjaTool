# Mechanical Impact: Aplicación y Potenciación de CC

> Actualización 2026-10-09: la estructura está aprobada. Los gates mecánicos de bandas de este
> borrador fueron rechazados y quedan sustituidos por la [propuesta estadística adaptativa](2026-10-09-cc-adaptativo-propuesta-simulacion.md).
> Conservar la investigación/datos como historia; no implementar sus umbrales fijos.

2026-10-09. Adaptación estructural implementada; **calibración pendiente de aprobación**. No se ha hecho commit. Este documento sustituye la propuesta de un único perfil Control; conserva el trabajo declarativo anterior del Hito B.

## Resultado de esta fase

Mechanical Impact dispone de cinco perfiles independientes: Tanking, Damage, Anti-Control, CC Application y CC Boost. Reutiliza la consulta, la selección múltiple, los mínimos, Match, Stage, Role, períodos, tarjetas, paginación, Biblioteca y Por qué. No hay un tercer evaluador principal llamado Control. Current Profiles continúa como recorrido legacy.

Aplicación de CC exige una habilidad propia real y tiene ámbito Self. Potenciación exige otro aplicador compatible y tiene ámbito Allies. Los buffs exclusivamente propios pertenecen a Aplicación; un buff aliado que incluya al emisor puede participar en ambas funciones, sin duplicarse dentro de ninguna. DIRECT nunca recibe una tasa 100 ni un aumento ficticio de Control Rate.

La interfaz nueva es una **vista de componentes y candidatos de diagnóstico**, no una clasificación definitiva. Los requisitos CC tienen `calibration_pending=true`, `band=NONE` y `meets_minimum=false`. La opción explícita `include_unclassified=true` permite examinarlos mientras la política está pendiente. Sin esa opción, un requisito CC no obtiene fraudulentamente una banda mínima. En una consulta mixta siguen vigentes los mínimos numéricos correspondientes, o el K-de-N solicitado; los requisitos pendientes se identifican por separado.

Cambiar High por Very High en un requisito CC todavía no certifica ni filtra su calidad. Esa limitación se muestra en la pantalla. **No debe utilizarse esta build para aprobar las bandas finales del Hito B.**

## Diagnóstico reproducible y cobertura real

Consultar [inventario completo y distribuciones extraídas de Rust](2026-10-09-mechanical-cc-diagnostico-catalogo.md). Contiene los 81 candidatos, las 93 aplicaciones nominales MAX, todas las fuentes de potenciación, sus parejas, restricciones, etapas y cobertura sobre otros aplicadores. El JSON conserva los componentes, procs, variantes, procedencia, incertidumbres, auras de apertura y builds alternativas.

El diagnóstico procede del paquete generado, del mismo `DiscoveryIndex`, del adaptador `mechanical_cc::context` y de las consultas reales `discover_mechanical` / `explain_mechanical`; no reconstruye expectativas de la auditoría. Cada fuente se examina por separado en BASE y MAX y en las seis naturalezas controlables.

| Medida | BASE | MAX |
|---|---:|---:|
| Ninjas | 81 | 81 |
| Aplicadores reales | 47 | 47 |
| Aplicaciones nominales | 93 | 93 |
| RATE_BASED / DIRECT / UNKNOWN | 72 / 21 / 0 | 72 / 21 / 0 |
| Grupos OR / identidades CC | 9 / 18 | 9 / 18 |
| Aplicadores RATE_BASED / exclusivamente DIRECT | 39 / 8 | 39 / 8 |
| Fuentes potenciales de CC Boost | 30 | 34 |
| Con puntos positivos disponibles en una pareja compatible antes de skill | 23 | 25 |
| Solo condicionadas o restringidas, sin aumento universal certificado | 7 | 9 |
| Cumplen nominalmente ambas funciones | 11 | 13 |

Las 51 entradas fuente con CC siguen representadas por 47 ninjas; no son cantidades intercambiables. Ni seis naturalezas, ni ramas OR ni habilidades diferentes multiplican una observación estadística por ninja.

La cifra preliminar de potenciadores era 29/33. La aclaración del usuario sobre Hinata permite ahora reconocer una fuente adicional **ya documentada en el paquete**: Soccer Star. No se añadió ni corrigió ninguna habilidad del catálogo.

### Magnitudes comparables

Una observación por cada uno de los 39 aplicadores RATE_BASED: su mayor tasa nominal propia en una build compatible. Esto es un descriptor de distribución, **no una puntuación del ninja**. MAX: 80×2, 90×19, 95×2, 100×10, 110×3, 115×2, 180×1. Q1=90; mediana=90; Q3=100; IQR=10; límite superior Tukey=115.

Los 25 potenciadores con mejora positiva MAX aportan 10×1, 15×1, 20×1, 25×5 y 30×17. Q1=25; mediana=30; Q3=30; IQR=5; límite superior Tukey=37,5. Las 56 fuentes restantes permanecen en la medida de cobertura/ausencia, pero no son ceros añadidos a la población de magnitudes positivas.

Los valores se cuentan una vez por fuente. En Potenciación se toma la mejora compatible de una aplicación, sin sumar Wind Bound+Curse Fixation ni las tasas base de las habilidades. En Aplicación no se convierten duración, cobertura, growth ni DIRECT en puntos de Control Rate.

El dato 180 de Snow Sakura no implica automáticamente una capacidad global extraordinaria: corresponde a Charm sobre un objetivo limitado, base 150 y mejora propia 30. Una cifra extrema no elimina ese selector.

Por habilidad, el mayor número de intentos globales de cada aplicador se distribuye así: 0×15, 1×18, 2×11, 3×3. Para globales no limpiables: 0×21, 1×19, 2×6, 3×1. Los dos máximos son descriptores separados; no se combinan máximos de habilidades diferentes para construir una habilidad inexistente.

### Cobertura de potenciación

El diagnóstico adicional consulta los receptores reales y sus naturalezas; no infiere la cobertura a partir de un único representante de rol. Por ejemplo, Nezuko puede favorecer a 38 otros aplicadores RATE_BASED, Hinata the Last a 39, Cyber Naruto a 28, Uchiha Mikoto a 28 y Shizuka MAX a 17. Son compañeros elegibles del catálogo bajo builds compatibles, **no una formación equipada ni un número de objetivos enemigos controlados**.

Una restricción a Nature aliada es una elección preparable por el jugador. Rol, género o identidad del compañero restringen la composición. Una Nature, rol o selector HIGHEST del enemigo requiere un contexto rival que no suponemos. No se aplicaron descuentos numéricos arbitrarios a ninguna de estas categorías.

Los conjuntos definitivamente disjuntos de objetivos no califican como compatibles: por ejemplo, un debuff solo a enemigos Fire no mejora un CC solo a enemigos Water. La Nature del aplicador aliado no es la Nature de esos enemigos. Los empates, selecciones aleatorias y cruces no confirmados siguen contextuales.

## Contrato e integración

Modelo: `ninja-mechanical-discovery-v6-cc-calibration-pending`.
Política ejecutada: `cc-mechanical-components-v1-awaiting-calibration`; **solo componentes, sin umbrales CC**.

`MechanicalProfile` incorpora `CC_APPLICATION` y `CC_BOOST`. `profile_minimums` permite sobrescribir el mínimo común por perfil, manteniendo los mínimos admitidos de Mechanical Impact: Moderate, High y Very High. Se rechazan perfiles duplicados, mínimos de perfiles no seleccionados y valores de Match imposibles.

Cada requisito conserva perfil, ámbito efectivo, mínimo solicitado, presencia, banda, cumplimiento y estado de calibración. Una búsqueda de ambos perfiles CC genera dos requisitos incluso con Impact Self+Allies. Los cinco perfiles con Self+Allies generan ocho: dos por cada perfil numérico y uno por cada perfil CC.

Los testigos CC conservan el informe declarativo previo, tasas nominales propias con contribuciones y procedencia, build del emisor, etapa del receptor, aplicaciones del compañero, puntos compatibles de potenciación y referencias separadas de Agility/growth. Las propiedades de los 18 estados proceden del catálogo mecánico del Hito A.

Los receptores agrupados por selectores numéricos equivalentes se expanden en **ninjas reales**, porque sus habilidades CC son distintas. La proyección numérica sigue siendo la certificada para su clase de selectores; las pruebas de Por qué muestran la identidad del receptor real. No se utilizan las habilidades o buffs del receptor para aumentar las estadísticas numéricas de la fuente.

La consulta prueba todas las naturalezas pertinentes y elige un contexto coherente del mismo ninja/etapa. Un testigo Self y uno Allies deben compartir Nature propia cuando hay requisitos CC. No se suma su valor ni se forma una puntuación global entre perfiles.

### Layer e Impact

| Perfil | Impact efectivo | Layer |
|---|---|---|
| Tanking | El seleccionado | Sí |
| Damage | El seleccionado | Sí |
| Anti-Control | El seleccionado | Ignorado |
| CC Application | Self | Ignorado |
| CC Boost | Otro aliado compatible | Ignorado |

Layer sigue filtrando y ordenando Tanking/Damage en una búsqueda mixta. No afecta a filtros, selección del testigo ni comparaciones de Anti-Control o CC. Se corrigió el panic Anti-Control+Attack/Defense. Las tarjetas completas de Anti-Control son iguales, incluido el orden, con None, DR/AIR, Final Damage y Attack/Defense.

La UI deshabilita Layer cuando no aplica e Impact cuando únicamente hay perfiles CC; conserva ambas selecciones para recuperarlas al añadir un perfil numérico.

Una consulta Damage Very High + CC Application High, Allies, Attack/Defense, Max usa dos requisitos: Damage al aliado y aplicación propia. La intersección real del catálogo actual es vacía en esta configuración; no se alteraron umbrales para obtener resultados. Bajando el requisito de Damage a Moderate aparecen contextos reales compatibles, mientras CC sigue pendiente de calibración.

### Hinata: decisión cerrada

El usuario confirmó que la antigua referencia a +35 mezclaba dos variantes. Queda descartada.

- **Hinata the Last:** +30 Control Rate a aliados Water/Wind/Fire, con el selector real. No hay un +5 adicional atribuido.
- **Soccer Star:** −5 CC Resistance al enemigo con mayor resistencia. Potenciación ofensiva potencial para intentos RATE_BASED que puedan alcanzar ese enemigo; nunca reducción global ni +5 universal a aliados.
- **Soccer Star:** +5 CC Resistance al aliado con mayor resistencia pertenece a Anti-Control. No se incorpora a CC Boost ni se modifica el evaluador anterior.

La documentación normalizada de Soccer Star ya conserva el stat, operación, valor, selector MAX/CC_RESISTANCE, cláusula original y procedencia. Su reducción no tenía un `Effect`. Un lector limitado del adaptador de CC reutiliza ese registro confirmado como **evidencia documental restringida**, sin fabricar un efecto ni editar JSON generado. Solo admite modificadores normalizados inequívocos de reducción de CC Resistance, talento activo, sin condiciones/procs adicionales y con ese ranking documentado; no interpreta texto arbitrario ni nombres de ninja. Conserva el desempate UNKNOWN, evita repetir una cláusula ya extraída y no añade sus puntos a una tasa universal.

Esta es una lectura adicional para el perfil nuevo, no una migración de datos del Hito A ni una estructuración general de todos los talentos pendientes. Otras cláusulas documentadas que no cumplen ese contrato permanecen fuera del cálculo; no se adivinan sus mecánicas.

### Explicaciones y tamaño

Los grupos OR, AND, DIRECT, procs, alcances, duración, variantes y counters reutilizan `ControlSummary`. La compatibilidad propia y de otro aliado se separa; las condiciones controlables se explican en EN/ES. Los counters siguen siendo capacidades documentadas, no un rival equipado supuesto. No limpiable no significa irresistible.

La primera prueba real detectó una respuesta Por qué excesiva al repetir todos los receptores por las seis builds de la fuente. El panel CC fija ahora **la Nature del candidato elegida por la consulta** y lo dice expresamente; permite revisar los receptores y sus naturalezas bajo esa misma build. La consulta continúa probando todas las builds antes de elegirla, y el diagnóstico propio conserva las seis. Las consultas numéricas anteriores mantienen su explicación completa. La procedencia sigue compactándose sin pérdida mediante el registro de atoms.

## Propuesta de política de bandas para revisar

Identificador propuesto: **`cc-impact-bands-v1-draft-20261009`**. Estado: **DRAFT; NO IMPLEMENTADA NI APROBADA**. Estos ejemplos son consecuencias de una propuesta discutible, no resultados de la build. No se han escrito sus umbrales en el evaluador ni en el catálogo.

### Principios de referencia

Mantener dos bandas independientes. Determinar primero la mecánica del contexto y comparar después magnitudes homogéneas. Referencia principal MAX, con etapas evaluadas separadamente. Los filtros de fecha seleccionan candidatos; Full Catalogue y Selected Period deben identificar expresamente la población usada para cada comparación cuando se implemente la calibración.

Para población positiva ≤3, conservar evidencia y no certificar excepcionalidad estadística; no concluir que una mecánica es mala por ser rara. Si la dispersión es cero, no inventar outliers. Los ceros sirven para prevalencia, no para reducir artificialmente la mediana positiva. Los empates son legítimos. Recomiendo que los cohortes pequeños de una categoría no generen promociones estadísticas hasta que aprobemos su tratamiento; las capacidades declarativas siguen visibles.

No copiar ADJUSTED_25, las ratios de Tanking/Damage ni su regla High estrictamente por encima de la mediana. Aplicarlas ciegamente convertiría el +30 habitual en Moderate o dejaría sin High muchos apoyos equivalentes. Aquí propongo explícitamente que un beneficio estándar útil pueda ser High.

### CC Application: gates mecánicos, sin suma de porcentajes

Evaluar cada habilidad/variante activa por separado. Para una pareja OR se selecciona una sola rama; la persistencia garantizada de esa pareja requiere que todas sus ramas lo sean. En un gate numérico, usar el mínimo de tasas de las ramas pertinentes, no la suma ni solamente la mejor alternativa. Seleccionar una habilidad real como testigo principal y describir las adicionales, sin unir sus intentos.

| Banda propuesta | Criterio a aprobar | Ejemplo real orientativo |
|---|---|---|
| Minor | Aplicación limpiable con alcance limitado, o únicamente un intento extra condicionado sin intento principal confirmado | Naruko: controles limpiables y selectores restringidos; 110 no elimina esas limitaciones |
| Moderate | Aplicación no limpiable limitada, o control limpiable amplio, manteniendo duración y condiciones | Hotaru: Charm DIRECT sobre un enemigo y un posible segundo intento al 35%; Snow Sakura: Charm limitado aunque alcance 180 nominal |
| High | Al menos un intento global no limpiable confirmado por uso; la tasa/DIRECT permanece separada | Terumi Mei, Kurotsuchi, Baryon Naruto y Daiguren Toshiro |
| Very High | Al menos dos intentos efectivos globales no limpiables en la misma habilidad y mejora nominal homogénea superior al valor habitual; cada rama relevante debe cumplir el gate | Shikamaru 100/100; Anko 95/95; Nezuko 115/115 en Nature compatible, sin sumar Poisonous Wind DIRECT |
| Exceptional | Gate Very High más una singularidad estadística robusta en la magnitud relevante, con cobertura y disponibilidad confirmadas; nunca solo un porcentaje aislado | No hay ejemplo confirmado que deba forzarse con la regla propuesta |

El valor habitual RATE_BASED que motiva esta propuesta es mediana 90. Esto **no fija eternamente 90**: el benchmark deberá recalcularlo y el criterio de agregación necesita aprobación. Los 39 máximos del diagnóstico no bastan para promover un CC: al aplicar un gate hay que volver a las ramas y habilidad concretas del testigo. El umbral de outlier diagnóstico es estrictamente superior a 115; no convierte a Nezuko 115 en outlier ni a Snow Sakura 180 en control global.

DIRECT no pasa por gates de tasa numérica. La propuesta reconoce su persistencia/alcance nominales; actualmente los ocho exclusivamente DIRECT son limitados. Si aparece un DIRECT global o con mayor cobertura, debe poder destacar mediante gates mecánicos, con referencia propia cuando exista población suficiente. Necesitamos aprobar su vía de promoción antes de codificar una regla general: no convertirlo en 100 ni excluirlo por carecer de tasa.

La duración se conserva explícita: no propongo puntos inventados por ronda. Las aplicaciones con proc o condiciones importantes no elevan automáticamente el número de intentos principales. Debemos aprobar si duración/condiciones modifican algún gate o sirven como criterio secundario entre capacidades comparables.

### CC Boost: magnitud y disponibilidad compatibles

La propuesta estadística siguiente corresponde al componente disponible antes de la habilidad, para un receptor RATE_BASED real. Su cobertura y restricciones se muestran por separado; Nature aliada preparable no recibe un descuento. Un buff solo propio no entra en esta población.

| Banda propuesta | Criterio a aprobar | Ejemplo real MAX |
|---|---|---|
| Minor | Magnitud positiva inferior a Q1 | Shizuka 10; Cyber Naruto 15; Uchiha Mikoto 20, con sus restricciones reales |
| Moderate | Desde Q1 hasta antes de la mediana | Nezuko y otros aportes de 25 |
| High | Magnitud habitual, desde la mediana sin superar Q3 | Los 17 aportes de 30; Hinata the Last, por ejemplo |
| Very High | Superior a Q3, sin outlier robusto, con alcance/compatibilidad certificados | Ningún aporte disponible del catálogo actual supera 30 |
| Exceptional | Superior al límite robusto Q3+1,5·IQR, junto con cobertura y disponibilidad suficientes | Ningún aporte disponible supera 37,5; no inventar un ejemplo |

Con Q1=25, mediana=Q3=30 y límite 37,5, los cinco niveles están definidos pero no obligamos a llenar Very High o Exceptional. Hinata no es una excepción de 35.

Los nueve apoyos MAX únicamente restringidos/condicionados conservan su magnitud local y su selector, pero no se tratan como aportes universales cero ni como +30 permanente. **Decisión pendiente:** recomiendo mantener separada una banda de aporte disponible de una calificación potencial condicionada; esta última no debería certificar un mínimo sin las condiciones correspondientes. Si queremos una única banda pública por perfil, hay que aprobar cómo representar esa potencialidad sin mezclarla con un buff activo.

Por ejemplo, Soccer Star tiene una reducción local de 5 disponible por talento, pero depende de alcanzar al enemigo elegido; no pertenece a la distribución universal de +10/+30. Jigen conserva su reducción vinculada al ataque normal/estado y los roles enemigos. Ninguno obtiene una promoción gratuita por la magnitud local.

La cobertura de compañeros puede matizar la universalidad o desempatar contextos comparables. No propongo multiplicar puntos por el número de ninjas compatibles: 25×38 no es una potencia de 950. Los aportes de 30 equivalentes pueden empatar. Decidir qué restricciones compositivas impiden una promoción requiere aprobación, no un descuento arbitrario.

### Aptitud de apertura

Referencia descriptiva actual: 29 aplicadores Supporter, mediana de Agility 40000/growth 40; 14 Assaulter, 38000/38; 4 Vanguard, 38000/38. Se exponen ambas magnitudes y percentiles con empates, además de modificadores propios de Agility y Speed separados. El tamaño de la población se muestra; estos percentiles no son una probabilidad de actuar primero.

Supporter es indicador favorable, no una condición necesaria. Shikamaru growth 46 y Anko 45 destacan entre Supporters; Baryon 40 coincide con su mediana. Toshiro growth 35 está por debajo de la mediana de sus 14 pares Assaulter, pero conserva su Charm global base 95 y su candidatura.

Recomiendo **no convertir iniciativa en puntos sumables ni reducir una banda mecánica por ser Assaulter**. Primera política: explicar la apertura y utilizarla solo para comparar aplicadores mecánicamente comparables, conservando role/growth/Speed como componentes separados. Una promoción o requisito de apertura para Exceptional necesita aprobación explícita; no podemos deducirlo de una fórmula final desconocida. Los buffs después de la skill permanecen fuera de la iniciativa inicial.

### Ejemplos principales bajo el borrador, no bajo el ejecutable

| Ninja | Aplicación orientativa | Potenciación orientativa | Motivo y límite |
|---|---|---|---|
| Shikamaru | Very High | No cumple por +10 propio | Dos globales independientes no limpiables; 90+10 por estado; excelente growth relativo |
| Anko | Very High | No cumple por +5 propio | Dos globales independientes; 90+5; inmunidades a Imprison siguen contextuales |
| Nezuko | Very High | Moderate, 25 | Dos globales RATE_BASED a 115 en build compatible; DIRECT Poisonous Wind separado; 38 otros receptores posibles |
| Baryon | High | Ausente | Wind Bound y una rama Imprison OR Seal: dos intentos, no tres; tasa 90 sin mejora propia |
| Kurotsuchi | High | Ausente | Dos grupos OR independientes; solo uno garantiza estado global no limpiable en todas sus ramas |
| Terumi Mei | High | Ausente | Freeze OR Imprison global base 90; Charm DIRECT aleatorio aparte del objetivo del daño |
| Hotaru | Moderate | Ausente | Primer DIRECT y un único proc de segundo intento al 35%; no tasa 100 |
| Toshiro | High mecánico | Ausente | Charm global 95; Assaulter y apertura relativa más limitada, sin exclusión |
| Hinata the Last | Ausente | High, 30 | No se inventa un dealer; Nature aliada controlable y selector que incluye al propio ninja |
| Soccer Star | Ausente | Potencial restringido; banda por decidir | −5 al enemigo de mayor resistencia; +5 aliado no pertenece a CC Boost |

No fijar estas bandas por nombre. Cada fila debe ser consecuencia de reglas sobre el testigo y la población correspondiente. Las inmunidades o accesorios no presentes en el contexto no rebajan ninguna banda universalmente.

## Decisiones pendientes para completar las bandas

1. Aprobar o ajustar los gates de Aplicación: limitado/limpiable, global no limpiable, dos intentos efectivos y mejora respecto a la referencia; vía específica de DIRECT; duración y condiciones.
2. Aprobar que +30 habitual sea High en Potenciación y el esquema Q1/mediana/Q3/outlier, con poblaciones homogéneas y empates.
3. Resolver cómo una única banda pública de Potenciación trata los efectos exclusivamente condicionados o restringidos; qué requisitos contextuales certificarían su mínimo.
4. Determinar si apertura solo explica/desempata o puede promover/limitar bandas. No existe una importancia numérica predeterminada.
5. Aprobar excepcionalidad, grupos pequeños y requisitos de cobertura para promociones. No exigir que exista un Exceptional actualmente.

Hinata ya no es una duda pendiente. No hay otra decisión técnica bloqueante para la base estructural implementada; falta la política de producto indicada arriba.

## Validación y revisión

Las verificaciones posteriores a los últimos cambios y el procedimiento aislado se registran en la documentación técnica `docs/48-mechanical-cc-components.md`. El informe completo enlazado permite revisar primero los componentes y las distribuciones; después podremos implementar la política aprobada, comprobar bandas y realizar la revisión manual final.

Se conserva el Hito A: no hay diff de datos, esquema, Intake ni identidades. Los evaluadores numéricos conservan sus resultados, salvo la corrección autorizada del panic y del render de tarjetas antiguas mientras cambia Layer. Tampoco se ha incorporado el trabajo EN/ES ajeno en un commit.

## Reproducción

Desde la raíz, con una carpeta de salida nueva bajo `target`:

```powershell
cargo run -p application --example mechanical_cc_review -- target/mechanical-cc-new-diagnostic
python tools/report-mechanical-cc.py target/mechanical-cc-new-diagnostic/mechanical-cc-diagnostic.json docs/reports/2026-10-09-mechanical-cc-diagnostico-catalogo.md
```

El ejemplo rechaza sobrescribir una carpeta y escribir fuera del `target` del workspace. No importa datos al perfil personal. El generador Python solo convierte el diagnóstico real en Markdown y no asigna bandas.
