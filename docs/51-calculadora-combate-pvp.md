# Hoja de ruta de la calculadora de combate PvP

Propuesta de diseño. La primera pregunta que debe responder es «¿qué ha pasado desde la apertura hasta que pega mi atacante principal, y a quién le quedan HP después de ese golpe?».

## Flujo de la pantalla

1. Cargar la formación propia y, para calcular impactos, una formación rival con al menos un objetivo. Cada miembro trae su naturaleza, despertares, equipo, accesorios y ficha PvP manual. Se puede estudiar una formación parcial. El Main queda reservado para una fase posterior.
2. Pulsar **Ver apertura**. Con las velocidades conocidas, ordenar a los actores de ambos bandos. Mostrar la acción prevista con la habilidad efectiva, sus requisitos y su despertar de habilidad. El rol de soporte por sí solo no decide la iniciativa. Un empate sin regla conocida o una velocidad ausente se señala donde afecta al orden.
3. Seleccionar **Ver hasta este golpe** sobre el atacante de interés. La vista principal muestra quién actúa, a quién golpea, daño y supervivencia. **Ver cálculo** abre las auras, estados, fuentes y reacciones que explican ese resultado por receptor. El motor conserva ese detalle aunque el panel esté cerrado.
4. En una acción con varias posibilidades, **Cambiar desenlace** permite escoger un objetivo elegible o una activación válida. Se conserva lo ocurrido hasta ese punto y se vuelven a evaluar sus consecuencias. Si cambia la elegibilidad de una decisión posterior, se solicita otra o se marca pendiente.
5. **Probar otro ninja** carga su build y su propia ficha PvP. La comparación comienza otra vez desde la apertura con el mismo rival y las decisiones que sigan siendo válidas. Mostrar por actor HP previo, daño directo, daño por asistencia, absorción de escudo cuando se conozca, HP restante y supervivencia. Si cambió el objetivo del golpe, identificar quién lo recibió en cada variante.

## Cómo tratar el azar

El resultado principal debe corresponder a una secuencia reproducible. En cada decisión incierta se pueden listar los desenlaces locales. Por ejemplo, Natsu despierto puede golpear a cualquiera de los cuatro enemigos vivos elegibles. Para comparar, fijar los sucesos anteriores y variar solo ese objetivo hasta el golpe que interesa. Dos caminos pueden dar el mismo daño inmediato y dejar estados distintos para después.

Propuesta de interacción: calcular automáticamente las consecuencias de la secuencia elegida y permitir fijar sus decisiones aleatorias. Para inspeccionar directamente un golpe se puede partir de una hipótesis explícita sobre los efectos vigentes en cada ninja. Conservar por separado los estados deducidos de la secuencia y los supuestos editables. Ofrecer la comparación solo hasta el golpe o las primeras rondas que interesan. Si cambiar el destinatario de Super Armor carece de consecuencias para ese golpe, resumir ambas variantes juntas en la vista, conservando sus estados para el siguiente golpe.

En una rama donde se activa el +50 % de velocidad a los Assaulters tras actuar Natsu, recalcular sus velocidades y revisar el próximo actor entre quienes aún puedan actuar. Comparar con la rama sin ese bono si el disparo es incierto. La velocidad rival determina si hay adelantamiento. Registrar el instante de activación y verificar cuándo el juego actualiza la iniciativa pendiente; conservar todas las acciones ya resueltas.

El usuario puede elegir la rama que vio en el juego o ensayar otra. Si aún no ha elegido, la vista puede mostrar resultados condicionales y señalar hasta dónde el desenlace es común. Para «supongamos que tres se limpiaron», identificar los tres receptores y la fuente que pudo limpiarlos. Una tirada global, varias tiradas independientes y una elección de dos aliados son mecanismos distintos. Solo ofrecer combinaciones que permita el efecto. Cuando el mecanismo siga sin documentar, registrar la selección como hipótesis. Calcular probabilidades conjuntas requiere conocer distribución, elegibilidad e independencia. Una selección aleatoria de objetivo no garantiza por sí sola equiprobabilidad.

## Reglas que necesita el motor

- **Ficha PvP y aportes.** Guardar valores opcionales por build. Asociar las lecturas con la configuración usada y permitir valores de prueba locales. Clasificar cada aporte por estadística, origen, alcance y momento. Excluir de la suma adicional los bonos visibles que incorpora ya la ficha. Incluir las mecánicas ocultas de equipo o talento y las auras aplicables. Recalcular auras al perder a la fuente.
- **Iniciativa y acción.** Usar primero la velocidad de apertura. Para siguientes acciones documentar cómo afectan los cambios de velocidad al orden pendiente, quién ya actuó, cuándo cambia la ronda, qué furia se consume o recupera y qué habilidad está disponible. Si esos datos solo fijan parte de la secuencia, indicar el supuesto que permite continuar. El registro debe poder representar más adelante un actor impedido por CC y un efecto de bestia previo a la apertura.
- **Resolución por evento.** Conservar actor, objetivos, golpe y momento. Distinguir usar una habilidad, recibir un ataque, sufrir daño y terminar la acción. Según la secuencia confirmada por el jugador, primero se resuelve la habilidad atacante con sus intentos de aplicar efectos. Su limpieza o disipación se resuelve al final de la habilidad. Después se ejecutan las reacciones «después de ser atacado» de pasivas y accesorios de los receptores golpeados. Para golpes múltiples o de área, queda por precisar cuándo se evalúan muertes y escudos y el orden entre varias reacciones de esa misma fase.
- **Estados por receptor.** Registrar fuente, familia, intensidad, duración, momento de expiración, posibilidad de disipación y política al reaplicar. Verificar por familia si se acumula, sustituye, conserva el más fuerte o renueva duración. Una limpieza quita los efectos compatibles del receptor seleccionado. Una dispel de buffs actúa sobre beneficios elegibles. Las auras permanentes se resuelven por su fuente. Super Armor debe poder impedir la aplicación de debuffs aunque el control de turnos por CC se posponga. Cada intento debe explicar si se aplicó, bloqueó, limpió o expiró.
- **Daño y datos parciales.** Calcular cada componente físico o estratégico con su ataque, defensa, coeficiente, DR/AIR, furia y modificadores finales aplicables. Si se omite el ataque de un soporte, permitir avanzar con **0 de daño asumido**, manteniendo los efectos de uso y de recibir un ataque cuando su condición se cumpla. Una reacción que exige perder HP depende de que haya pérdida efectiva. Con datos completos, verificar el mínimo de 5 descrito para un golpe cuyo daño resulte cero y en qué etapa se aplica. Si el daño omitido puede alterar una muerte, la asistencia o el objetivo por HP, el resto del camino comparte el supuesto.
- **Mitigación y HP.** Determinar la tasa efectiva de asistencia después de auras, reducciones y estados de ambos bandos. En una activación, según la guía aportada, el objetivo recibe 25 % y el asistente otro 25 %. Usar HP actual para identificar al asistente elegible y acumular su daño directo si también fue objetivo. Verificar empates y el orden entre asistencia, escudos, barreras y mínimo de daño. Modelar cada escudo por su fórmula, alcance y consumo cuando estén documentados. El Excel trata Chojuro por separado y menciona bloodlines para DoTs. Eso no establece una fórmula común para Madara, Hashirama y Madara, Summer Pain ni todas las bloodlines.

### Casos de prioridad y acumulación confirmados por el jugador

| Situación | Resultado que debe reproducir el motor |
| --- | --- |
| Shikamaru y Natsu reducen defensas | El aura de Shikamaru (−35 % mientras viva), la reducción de su habilidad (−30 %, limpiable) y Armor Break de Natsu (−30 %, no limpiable) pueden coexistir. Al limpiar al receptor desaparece la reducción temporal de Shikamaru. Si después muere Shikamaru, desaparece también su aura. El desglose conserva la procedencia de cada término. Coexistencia por sí sola no fija la fórmula aritmética. Chaotic Storm solo contribuirá a una estadística si su definición confirma que la modifica. |
| Temari golpea en área al portador de Sakura | Su habilidad limpia los debuffs aliados que sean removibles. Después, si Sakura se activa, intenta aplicar nuevos debuffs. Para cada receptor se consulta Super Armor en ese instante. Si lo recibió con la habilidad, bloquea el nuevo intento. Los efectos que ya tenía se retiran según la limpieza y su removibilidad. |
| Una habilidad disipa buffs enemigos y golpea al portador de Sand Burial | Puede quitar un buff anterior del set. Si el golpe activa la reacción y el receptor admite buffs, se aplica el nuevo buff después de la disipación. |
| Un aliado con Will of Pain (Painful Will) o Weakened State recibe una habilidad que otorga buffs y limpia | Cada intento de buff se bloquea mientras esté activo el estado impeditivo. Una limpieza elegible al final puede retirarlo. Los intentos anteriores no se repiten. Una habilidad posterior ya puede aplicar buffs si se han retirado todos los impedimentos. |
| Madara Ojo de Luna recibe Weakened State | Evaluar por separado la inmunidad innata y la del equipo. La protección pertinente de Mekansm cubre la aplicación por skill, mientras que un intento por pasiva sigue siendo elegible. Registrar el origen de la aplicación incluso cuando ambos intentos producen el mismo estado. [Regla del equipo](../data/intake/2026-11-13-update/package/content/equipment_set_mekansm.json) |

## Naturalezas de chakra

**Fuente y alcance.** Según el análisis de parches aportado por el jugador, las 1.125 filas de `TWuxingConfig` y los 15 niveles de `TWuxingUpgrade` coinciden en los parches locales de GamesLA del 23 y 30 de noviembre de 2026. Los valores siguientes proceden de ese informe. Las capturas conservan como evidencia independiente la ayuda inglesa, los paneles y la tabla de diferencias. El cálculo del servidor y la variación de HP o daño medida en combate quedan fuera de lo comprobado por el informe.

El Main desbloquea el sistema al nivel 90. El cliente guarda la EXP de cada naturaleza y, por separado, las naturalezas activadas y los puntos de cada ninja. Para la calculadora, la naturaleza equipada pertenece al miembro y los cinco niveles visibles (1–15) se configuran por bando. La ausencia de naturaleza y un nivel desconocido son datos distintos. [Ayuda del juego](evidencia/naturalezas-chakra/reglas.png)

| Naturaleza | Potencia al aliado de | Domina al enemigo de | La domina | Material |
| --- | --- | --- | --- | --- |
| Water (Agua) | Trueno | Fuego | Tierra | Water Fairy |
| Thunder (Trueno) | Fuego | Tierra | Viento | Thunder Fang |
| Fire (Fuego) | Tierra | Viento | Agua | Fireball |
| Earth (Tierra) | Viento | Agua | Trueno | Earth Spirit |
| Wind (Viento) | Agua | Trueno | Fuego | Dust |

### Apoyo entre aliados y progresión

Si la naturaleza proveedora tiene nivel L, una aplicación concede al **receptor** +(10 + L) % en cada uno de los campos HP y Max HP, y +L % en cada uno de Physical Attack y Strategy Attack. El nivel del receptor no cambia estos porcentajes. Por ejemplo, Water 12 potencia a Thunder con +22 % de HP, +22 % de Max HP y +12 % en ambos ataques. HP y Max HP son magnitudes distintas: evitar aplicar el 22 % dos veces a una misma cifra de vida. [Paneles de nivel 1](evidencia/naturalezas-chakra/cinco-naturalezas-nivel-1.png) · [Agua de nivel 12 y vista previa de 13](evidencia/naturalezas-chakra/agua-niveles-12-13.png)

| Nivel visible | HP y Max HP, cada uno | Ataques físico y estratégico, cada uno | EXP para subir | EXP acumulada al llegar |
| ---: | ---: | ---: | ---: | ---: |
| 1 | +11 % | +1 % | 800 | 0 |
| 2 | +12 % | +2 % | 1.300 | 800 |
| 3 | +13 % | +3 % | 1.900 | 2.100 |
| 4 | +14 % | +4 % | 2.600 | 4.000 |
| 5 | +15 % | +5 % | 3.300 | 6.600 |
| 6 | +16 % | +6 % | 4.000 | 9.900 |
| 7 | +17 % | +7 % | 4.700 | 13.900 |
| 8 | +18 % | +8 % | 5.400 | 18.600 |
| 9 | +19 % | +9 % | 6.100 | 24.000 |
| 10 | +20 % | +10 % | 8.000 | 30.100 |
| 11 | +21 % | +11 % | 11.000 | 38.100 |
| 12 | +22 % | +12 % | 15.000 | 49.100 |
| 13 | +23 % | +13 % | 20.000 | 64.100 |
| 14 | +24 % | +14 % | 30.000 | 84.100 |
| 15 | +25 % | +15 % | Máximo | 114.100 |

**Acumulación y ficha PvP.** El jugador confirma por prueba en GamesLA que el apoyo se aplica en batalla y se repite por cada proveedor. Cada proveedor multiplica los HP ya potenciados. Tres Trueno al 12 sobre Danzo dan un factor de 1,22³. Con 452.052.576 HP PvP y +150 % de pasivas, se estiman 2.052.146.915 HP frente a los 2.052.146.816 observados en el juego. El simulador aplica la misma progresión a ambos ataques (1,12³ en este caso), pendiente de una medición ofensiva independiente. La ficha PvP se toma antes del apoyo. Esta observación de combate resuelve la discrepancia con la ayuda inglesa.

### Counter por atacante y objetivo

1. Identificar la naturaleza que domina el cruce elemental. Calcular la diferencia firmada como **nivel de la dominante menos nivel de la dominada**.
2. Con la magnitud de esa diferencia (0–14), consultar la fila correspondiente. A igualdad de nivel, la magnitud es 25 en los quince niveles visibles. Ambas filas contienen magnitudes positivas.
3. Sumar la magnitud al Damage Rate del atacante cuando su naturaleza domina, o restarla cuando la domina la naturaleza del objetivo. Resolver cada receptor por separado. En una pareja sin relación de counter, el ajuste por este concepto es cero. La variación de Damage Rate se incorpora a la fórmula del golpe. El porcentaje observado de daño final depende también de los otros términos.

| Diferencia absoluta de niveles | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dominante por encima o igual (puntos) | 25 | 27 | 29 | 31 | 33 | 36 | 39 | 42 | 45 | 50 | 51 | 52 | 53 | 54 | 55 |
| Dominante por debajo o igual (puntos) | 25 | 23 | 21 | 19 | 17 | 15 | 13 | 11 | 9 | 7 | 6 | 5 | 4 | 3 | 2 |

| Nivel de Water | Nivel de Fire | Water golpea a Fire | Fire golpea a Water |
| ---: | ---: | ---: | ---: |
| 1 | 1 | +25 | −25 |
| 12 | 12 | +25 | −25 |
| 15 | 15 | +25 | −25 |
| 15 | 1 | +55 | −55 |
| 1 | 15 | +2 | −2 |

**Discrepancia de fuentes.** Para Trueno 1 golpeando a Tierra 2, el parche configura +23 y la ayuda dice +24. Para Trueno 2 golpeando a Viento 1, el parche configura −23 y la ayuda dice −13. Usar los valores del parche como referencia de implementación y conservar los de la ayuda para contrastar una futura medición en combate. Las columnas 0–14 de la tabla representan diferencias de nivel. El +52 del panel de Agua 12 coincide con una diferencia favorable de 11 niveles y no describe todos sus enfrentamientos. [Tabla de diferencias](evidencia/naturalezas-chakra/tabla-diferencias.png) · [Ejemplos de la ayuda](evidencia/naturalezas-chakra/reglas.png)

## Caso de aceptación

Formación DPS con Shikamaru, Natsu, Sesshomaru y Naruto Six Tails frente a Madara Ojo de Luna, Orochimaru Akatsuki, Hashirama y Madara y Sesshomaru. Preparar fichas cuya velocidad ordene la secuencia que se quiere probar. Identificar cada actor por bando y miembro aunque haya un Sesshomaru en ambos lados.

| Momento | Comprobación |
| --- | --- |
| Apertura | Se aplican auras de fuentes vivas y efectos ocultos elegibles. En Shikamaru se distingue el aura de −35 % de defensas de la bajada de −30 % por dos rondas de su habilidad. Una limpieza del segundo efecto conserva el primero. |
| Shikamaru usa Shadow Fang | Un enemigo elegible recibe el golpe de 450 %. La bajada temporal de defensas afecta a todos los enemigos elegibles. Vanguard y Assaulters aliados reciben el intento de Pyroblast. Se registra cada receptor, incluso si se ha supuesto daño cero. |
| Madara actúa con Izanami completo | Resolver la disipación de su habilidad según la versión elegida y la removibilidad de cada buff. Al incorporar accesorios reactivos, Chaotic Storm se intenta aplicar tras usar la habilidad a los Assaulters enemigos. Su intensidad del 20 % se distingue de una probabilidad de activación. |
| Natsu actúa | La habilidad base golpea a todos al 330 %. El despertar de habilidad cambia el golpe a un enemigo aleatorio al 550 % y conserva los demás efectos descritos. El objetivo de Super Armor es una selección aliada aparte. Armor Break se dirige a tres enemigos aleatorios, reduce defensas un 30 % y el kit lo marca como no limpiable. Una limpieza posterior debe explicar por qué sigue presente. |
| Se dispara una reacción | Comparar golpear al portador de Sakura frente a golpear a otro. Si la habilidad ha dado Super Armor al atacante principal, comprobar que bloquea el intento posterior de Sakura. Si ha protegido a otro aliado, el atacante principal sigue expuesto según sus propias inmunidades. Para Madara, su talento al recibir un ataque documenta un 35 % de probabilidad de limpiar a dos aliados aleatorios. |
| Ataca el principal | Abrir cada objetivo y explicar qué reducciones permanecen, cuáles se limpiaron, quién asistió y cuánto HP queda. Cambiar el objetivo de Natsu o una limpieza y comprobar qué resultados posteriores cambian. Repetir con Danzo y Kakashi como builds alternativos. |

## Entregas

| Fase | Entrega utilizable | Comprobación de salida |
| --- | --- | --- |
| 1. Fichas y apertura | Guardar y cargar PvP en el Ninja Builder y en formaciones. Velocidad y orden entre los ninjas con datos. | Danzo con 61.393.136 y las cuatro auras indicadas da aproximadamente 352,40 millones. Una formación rival o una fuente caída modifica solo las contribuciones aplicables. |
| 2. Primer intercambio entre ninjas | Secuencia hasta el primer golpe principal, ataques normales o habilidades según las reglas conocidas, despertares, efectos de daño de los ninjas, limpiezas, objetivos y ramas locales. Equipo y accesorios siguen aportando los bonos estáticos pertinentes. | Reproducir la secuencia del caso con estadísticas parciales y completas. Explicar qué cambia al elegir otro objetivo, al limpiar a un receptor o al sustituir un miembro. |
| 3. Supervivencia y configuración de combate | Aplicar la progresión de apoyo aliado por cada proveedor activo sobre la ficha PvP. Resolver el counter por objetivo con la diferencia de niveles de ambos bandos. Añadir asistencia efectiva y reparto. Integrar primero las reacciones de Izanami, Sakura y Amegakure que afectan al caso. | Reproducir los valores del parche en ambos sentidos del golpe, incluida la igualdad a nivel 15 y las diferencias extremas. Comprobar la progresión del apoyo, comparar HP por receptor y verificar la asistencia a ambos lados del 100 %. |
| 4. Mitigaciones especiales y apertura ampliada | Escudos físicos y específicos por ninja, barreras de sangre y bloodlines, habilidades de bestia previas al combate. | Contrastar impactos observados con y sin protección y distinguir un bono de bestia disipable de un aura. |
| 5. Primeras rondas y participantes adicionales | Main con talento y habilidad elegibles, crítico y crítico especial, CC que impide actuar y continuidad durante las primeras rondas de interés. Las 20 rondas son el límite del juego. | Continuar hasta una aplicación posterior de Super Armor al atacante principal. Comprobar qué debuffs anteriores siguen presentes, cuáles se limpiaron y cuáles se bloquean a partir de entonces. Una baja o un turno perdido cambia la secuencia. |

Las fases indican orden de entrega. Un dato pendiente de naturaleza, escudo o prioridad que pueda cambiar la respuesta debe figurar junto al resultado afectado desde la primera versión que presente ese resultado como estimación.

### Primera entrega implementada

**Ficha PvP** en los constructores de ninja y formación guarda los valores manuales con la configuración correspondiente. Cualquier campo se puede dejar vacío. Un cambio de equipo, accesorios o despertar marca las lecturas para revisión. La migración 007 añade columnas opcionales a los ninjas y miembros de formación guardados. Las filas anteriores empiezan sin lecturas.

En el constructor de formaciones, seleccionar un retrato y abrir **Ficha PvP** para introducir la velocidad del juego. En esa misma fila, **Velocidad con pasivas** muestra el orden de apertura, con cuatro ninjas por página y una formación rival opcional. **Ver cálculo** muestra la lectura y las auras de talentos y despertares aplicables a ese receptor. Una lectura pendiente de revisión, una velocidad desconocida o un objetivo incierto deja el orden parcial. Las velocidades iguales se presentan como empate. El escenario corresponde a la apertura con los miembros presentes vivos.

**Guardar Ninja** permite actualizar una configuración individual o crear otra con **Guardar como nueva configuración…**. Cuando se carga un ninja guardado, su configuración queda seleccionada como destino durante la edición. Al abrir una formación guardada, cada miembro trae su propia copia y se puede elegir el destino por nombre e identificador.

Caso comprobado con el catálogo de noviembre: Danzo, Madara Ojo de Luna, Orochimaru Akatsuki y Sesshomaru aportan 474 puntos de velocidad a Danzo. Con 61.393.136 de PvP, el resultado de apertura es 352.396.600,64. La prueba incluye una formación rival con una reducción de 53 puntos y miembros que comparten identificador local entre bandos. Los HP, las tasas y los ataques guardados quedan disponibles para el siguiente tramo.

### Primer golpe de la fase 2

**Combate PvP** permite cargar dos formaciones guardadas. **Probar en combate**, en el Constructor de formación, lleva una copia del borrador y abre la elección del rival. Al pulsar un retrato se abre la ficha de ese ninja en su lado del combate. Las flechas recorren su equipo por orden de apertura. **Ver golpe** fija el atacante para poder consultar las dos fichas mientras se ve el resultado. Cada componente físico o estratégico tiene su propio coeficiente y objetivos. Una habilidad de área muestra todos sus receptores. Para un blanco aleatorio se puede escoger el resultado que se quiere probar. El despertar de habilidad se puede seleccionar cuando el catálogo describe su cambio de componente. En **Supuestos del golpe** se puede ensayar también un golpe personalizado.

La estimación usa las celdas E1 y B13 de la hoja Dmg. Las auras de ataque y defensa se multiplican por fuente. Damage Rate y Avoid-Injury se ajustan en puntos y se restan antes de multiplicar. La furia inicial añade un factor de 1 por debajo de 100 y de 1 + (furia − 100) / 400 a partir de 100. Los bonos visibles de la ficha se toman una vez. Los modificadores ocultos incluyen daño final, reducción de daño final, debilitamiento de ataque e ignorar defensa. Para la estimación, cada resistencia compensa puntos de la reducción correspondiente hasta neutralizarla. Una capa de ataque, defensa o daño mitigada tiene suelo cero. Se usa el mínimo de 5 comunicado por el jugador para un golpe resuelto a cero. La interpretación de resistencias, suelos y redondeos queda pendiente de contraste en combate.

Cada ficha muestra los valores en batalla, las lecturas PvP y el equipo y los accesorios. Al pasar por una pieza aparece la misma vista de contribución y progreso de set que en el constructor. Bajo las piezas se pueden desplegar los bonos activos. Para estimar la vida de apertura se suman los puntos de las auras de HP, se aplica ese porcentaje sobre la ficha y después el factor de apoyo elemental acumulado. Se redondea una vez al HP entero. Cada formación guarda sus cinco niveles en **Niveles de chakra**. Una naturaleza sin configurar toma el nivel 1. En PvP cada bando admite cambios temporales y puede restaurar los niveles de su formación. El counter altera el Damage Rate para cada pareja atacante–defensor.

El aliado con menos HP actuales recibe automáticamente el bono de Avoid-Injury de Orochimaru. Si faltan lecturas o hay empate en el mínimo, se pueden comparar ambos resultados o elegir destinatario. El lápiz junto a HP restantes permite probar un objetivo ya herido. Los cambios se limitan al encuentro. Esta estimación aísla un componente directo de apertura. Encadenar acciones, activar asistencia, consumir escudos y aplicar críticos corresponde a fases posteriores.

**Equipar set completo** está disponible en las bibliotecas de equipo y accesorios, también al editar un miembro de formación. La búsqueda acota los sets disponibles. Se elige una etapa común a las piezas compatibles y, cuando hay varias armas válidas, el arma. Una sola acción sustituye las piezas en las ranuras indicadas y marca la ficha PvP para revisión.

## Referencias del proyecto

- [Diseño del motor de estados PvP y pruebas con sets mixtos](52-motor-de-estados-pvp.md).

- [Formaciones y miembros](34-formation-builder.md) y [ninjas guardados](adr/ADR-029-saved-ninja-builds.md).
- [Eventos y selectores en el evaluador estático](adr/ADR-009-static-vs-scenario-effects.md) y [duración y removibilidad](adr/ADR-004-lifetime-vs-removability.md).
- [Ficha de Shikamaru](../data/intake/package/evidence/ninjas/ninja_source_1459202198096580812.json), [habilidad base y despertada de Natsu](../data/intake/2026-11-13-update/package/content/ninja_natsu_dragneel.json) y [talento reactivo de Madara](../data/intake/package/evidence/ninjas/ninja_source_1481677300767658074.json).
- [Accesorios Izanami](../data/examples/accessories/izanami.json) e [inventario de efectos de sets, incluidos los que solo tienen descripción](reports/2026-11-15-fase-2-combat-effects.md).
