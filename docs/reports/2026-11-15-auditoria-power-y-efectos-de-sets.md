# Auditoría de Power, HP y «Combat effects»

15 de noviembre de 2026 · Catálogo instalado `unlimited-ninja-intake`, paquete `2026.11.13-november-additions`, revisión 11.

| Hallazgo | Alcance |
| --- | --- |
| El talento inicial aporta HP donde corresponde Power | 60 de 83 ninjas tienen una aportación numérica incorrecta. Otros 12 mencionan el atributo sin cuantificarlo. |
| El panel de accesorios queda vacío pese a haber una activación descrita | 28 de 51 sets. En un set más, Amegakure, la lista es parcial. |
| El panel de equipo muestra una regla y su fuente como dos entradas | 29 de 57 sets. En 32 sets hay alguna activación descrita que carece de regla condicional equivalente. Ambos grupos se solapan en 13 sets. |

## Ninjas

El criterio facilitado por el jugador se aplica al grupo de atributos propios con el que comienza el talento. Incluye las variantes donde HP aparece **en medio** de la enumeración. En «agility, hp, and force (60%)» los tres atributos son Agility, Power y Force. Los aumentos independientes de vida, las auras aliadas, los umbrales por vida perdida y la vida de reanimación tienen otro significado. El modelo del proyecto ya distingue Power de HP y deja abierta la fórmula de conversión. [Glosario](../02-mechanics-glossary.md) · [Contrato del cálculo estático](../05-static-calculation.md)

| Texto y datos del talento BASE | Ninjas | Resultado |
| --- | ---: | --- |
| HP agrupado con un 60 % explícito y guardado como `stat:hp` | 60 | Hay una acción propia `ALWAYS` de HP +60 % por ninja que corresponde a Power. |
| HP agrupado con un 60 % explícito y guardado como `stat:power` | 2 | Hidan-Kakuzu y Sesshomaru ya incorporan la interpretación confirmada en noviembre. |
| HP agrupado con magnitud omitida | 12 | La fuente identifica el atributo. El grupo carece de aportación numérica. El porcentaje que sigue corresponde a Speed u otra estadística con nombre. |
| El grupo inicial no emplea la etiqueta HP | 9 | Fuera de esta corrección. |

**Hashirama-Madara.** La comparación BASE sin equipo devuelve **HP propio +140 %** y Power ausente frente a Hidan-Kakuzu. El primer +60 % se sumó al +80 % de vida genuina que acompaña a las defensas. La lectura correcta es **Power +60 %, HP +80 %, defensa física +80 % y defensa estratégica +80 %**. En la comparación hay además una fila de HP aliado +35 % con su propio destinatario. [Ficha de Hashirama-Madara](../../data/intake/2026-11-13-update/package/content/ninja_source_1351943486869344297.json)

**Hidan-Kakuzu.** Su talento *Immortal Body* aporta **Power +60 %, HP +50 % y Block Rate +60 %**. La fuente inglesa sigue diciendo HP en el primer grupo. Es un ejemplo ya instalado de cómo conservar la transcripción y corregir el significado. La segunda alta que sigue ese criterio es Sesshomaru. [Actualización de noviembre](../../data/intake/2026-11-13-update/README.md)

**Kashin Koji.** El primer grupo de *Magic* menciona Agility, Force y HP sin cifra. Su registro documental deja la magnitud vacía. Más adelante sí figura «Increases self hp by 150%». En la comparación se obtienen **HP propio +150 %** y Power ausente en la fila numérica. El catálogo no permite deducir cuánto Power aporta. Jugo Sage tiene un caso análogo con HP propio +100 %. [Ficha de Kashin Koji](../../data/intake/2026-11-13-update/package/content/ninja_source_1351940546137948191.json)

**Naruto (6-tails mode)** y **Uchiha Madara (Moon's Eye)**, los dos primeros talentos de las capturas, están entre los 60. Sus auras de vida aliada +35 % y +40 %, respectivamente, pertenecen a cláusulas distintas. **Hinata (Soccer Star)** aporta un caso con los cuatro atributos escritos expresamente, Force, Chakra y Agility +60 % y Power +80 %. [Naruto](../../data/intake/2026-11-13-update/package/content/ninja_source_1503359563213050017.json) · [Uchiha Madara](../../data/intake/2026-11-13-update/package/content/ninja_source_1481677300767658074.json) · [Hinata](../../data/intake/2026-11-13-update/package/content/ninja_source_1514521991972126761.json)

**Origen y alcance de la corrección futura.** El importador histórico tiene una prueba que espera literalmente `stat:hp = 60` al leer «Force, Chakra and HP by 60%». Los datos alimentan el cálculo antes de llegar a la interfaz. Además, 29 de los 60 conservan «HP» en el grupo de conceptos normalizados de su ficha documental, y Kashin Koji lo conserva con magnitud nula. Corregir la importación, las acciones ya instaladas y esas interpretaciones derivadas evita que una regeneración recupere la lectura antigua. El inglés original sigue siendo la evidencia de lo que decía la fuente. [Prueba del importador](../../tools/test_intake_pipeline.py) · [Generación del paquete de noviembre](../../tools/build_november_catalogue_update.py)

### Inventario de talentos

- **60 con HP numérico mal asignado.** 4-Tail Roshi, 5-tail Han, 6th Mizukage Chojuro, 7-tail Fuu, Armored Jiraiya, Awakened Kawaki, Awakened Mitsuki, Baryon Naruto, Daiguren Toshiro, Hashirama-Madara, Hayate&Yugao, Hinata the Last, Hiruko Sasori, Hokage Candidate Danzo, Hotaru, Human Path Pain, Hyakki Sasori, Hyūga Neji, Indra&Ashura, Jiongu Kakuzu, Kakashi (Kamui), Kamado Nezuko, Karin (Guyver), Kawaki, Kurotsuchi, Kusanagi Kyo, Kyūbi Minato, Legend Madara, Might Gai (Gate of Death), Mitarashi Anko, Naruto (6-tails mode), Natsu Dragneel, Orochimaru (Akatsuki), Orochimaru from Boruto, Otsutsuki Jigen, Pain Animal Path, Reanimated Deidara, Reanimated Hanzo, Reanimated Hidan, Sai (Errant Knight), Sakon Ukon, Sasuke (Taka), Shikamaru Nara, Shizuka, Shodai Hokage, Snow Sakura, Summer Pain, Susano Itachi&Sasuke, Tsunade-Sakura (Summer), Uchiha Hikari, Uchiha Madara (Moon's Eye), Uchiha Mikoto, Uchiha Sarada, Utakata, Uzumaki Kushina (Summer), Uzumaki Menma, Warlord Sakura, Warrior Sakura, Xmas Temari, Ōtsutsuki Isshiki.
- **12 sin cifra para el grupo con HP.** 7th hokage & shadow, Boa Hancock, Hades, Jugo Sage, Kashin Koji, Kimono Kurenai, Mitsuki, Sage Dragon Kabuto, Terumi Mei, Uzumaki Boruto, Uzumaki Naruko, Yugao Uzuki.
- **2 ya mapeados a Power.** Hidan-Kakuzu y Sesshomaru.
- **9 sin esa etiqueta en el grupo.** 1-Tail Gaara, Christmas Mito, Cursed Tayuya, Cyber Naruto, Gekko Hayate, Hinata (Soccer Star), Miko Shion, Naraka Path Pain, Urashiki Ōtsutsuki.

## Accesorios

**Iron Will R1, ocho piezas.** El hover del colgante toma el texto de la pareja de Chakra. Esa bonificación conserva la frase original, un texto de presentación y una ficha documental con activación, objetivo, intensidad y duración. La lista de acciones de cálculo de esa pareja contiene sus estadísticas permanentes. El panel de combate lee otras claves del documento y devuelve cero filas. La prueba R1 contra Izanami reproduce exactamente la diferencia de las capturas. [Iron Will](../../data/intake/2026-11-13-update/package/content/accessory_set_iron_will.json) · [Vista de la pieza](../../frontend/src/ItemDetailsPopover.tsx) · [Lector documental del comparador](../../frontend/src/comparisonPresentation.ts)

| Bonificación de Iron Will | Activación documentada en BASE y R1 |
| --- | --- |
| Pareja de Fuerza | Tras usar la habilidad, Bond de intensidad 10 % a dos aliados aleatorios durante dos rondas. |
| Pareja de Chakra | Tras usar la habilidad, Strong de intensidad 10 % a dos aliados aleatorios durante dos rondas. El portador es elegible. |
| Pareja de Agilidad | Tras usar la habilidad, reducción de daño final del 20 % a dos aliados aleatorios durante dos rondas. |
| Ocho piezas | Tras usar la habilidad, limpia los debuffs del portador. |

**Izanami R1** tiene cuatro reglas `ON_SKILL` que sí llegan al panel. En Bond y Strong el **40 % es probabilidad por aliado elegible** y el **20 % es intensidad durante dos rondas**. Las otras reglas dan Position Interchange al portador y Chaotic Storm a los asaltantes enemigos. El resumen abreviado enseña dos filas y ofrece las otras dos. Incluso en la lista completa, la línea de Strong muestra la probabilidad y omite la intensidad que sí consta en los datos. [Izanami](../../data/intake/2026-11-13-update/package/content/accessory_set_izanami.json) · [Construcción de las filas](../../frontend/src/ComparisonOverview.tsx)

**Extensión.** De los 28 sets con falso vacío, **27** guardan sus activaciones en `documented_mechanics_json.mechanics`. **Susanoo** añade dos formatos distintos en BASE y R1. La pareja de Agilidad describe Strong al aliado con mayor Damage Rate en el texto de la bonificación. Las ocho piezas contienen un documento con daño, selector y disparador en la raíz para el golpe perforante del 55 % de Strategy Attack al enemigo con menos HP. El panel omite ambos. En **Amegakure** sí aparece la curación de la pareja de Chakra al recibir un ataque, y faltan las otras cuatro activaciones documentadas. [Susanoo](../../data/intake/2026-11-13-update/package/content/accessory_set_susano.json) · [Amegakure](../../data/intake/2026-11-13-update/package/content/accessory_set_amegakure.json)

El alcance equivale a **32 combinaciones de set y etapa con falso vacío**, una parcial y **95 bonificaciones concretas con una activación ausente** al incluir refinamientos. También hay omisiones dentro de reglas visibles. En Guren, al recibir un ataque, el resumen enseña defensa física +40 % y omite defensa estratégica +40 % para los aliados de Agua. En Legendary, tras usar la habilidad, ocurre lo mismo con las dos defensas −30 % de tres enemigos aleatorios en BASE y R1. La respuesta del motor entrega las dos filas de cada efecto. El panel selecciona la primera. [Guren](../../data/intake/2026-11-13-update/package/content/accessory_set_guren.json) · [Legendary](../../data/intake/2026-11-13-update/package/content/accessory_set_legendary.json) · [Panel](../../frontend/src/ComparisonOverview.tsx)

### Accesorios con activaciones ausentes

Cada fila indica qué bonificaciones quedan fuera y cuántas notas muestra el panel con las ocho piezas. Las dos variantes de Kumogakure y las dos de Sarutobi son identidades distintas en la biblioteca.

| Set | Etapas | Bonificaciones omitidas | Notas visibles por etapa |
| --- | --- | --- | ---: |
| [Amegakure](../../data/intake/2026-11-13-update/package/content/accessory_set_amegakure.json) | BASE | Fuerza, Agilidad, Power, 8 piezas | 1 |
| [Amenonuhoko](../../data/intake/2026-11-13-update/package/content/accessory_set_amenonuhoko.json) | BASE | Fuerza, Chakra, Agilidad, Power, 8 piezas | 0 |
| [Ashura](../../data/intake/2026-11-13-update/package/content/accessory_set_ashura.json) | BASE | Power, 8 piezas | 0 |
| [Baryon](../../data/intake/2026-11-13-update/package/content/accessory_set_baryon.json) | BASE | 8 piezas | 0 |
| [Black Feather](../../data/intake/2026-11-13-update/package/content/accessory_set_black_feather.json) | BASE | Agilidad | 0 |
| [Branded](../../data/intake/2026-11-13-update/package/content/accessory_set_branded.json) | BASE | Fuerza, Chakra, Agilidad, Power | 0 |
| [Butterfly](../../data/intake/2026-11-13-update/package/content/accessory_set_butterfly.json) | BASE | Fuerza, Chakra, Agilidad, Power | 0 |
| [Cursed](../../data/intake/2026-11-13-update/package/content/accessory_set_cursed.json) | BASE | Fuerza, Chakra, Agilidad | 0 |
| [Flamvell](../../data/intake/2026-11-13-update/package/content/accessory_set_flamvell.json) | BASE | 8 piezas | 0 |
| [Guard](../../data/intake/2026-11-13-update/package/content/accessory_set_guard.json) | BASE | Fuerza, Chakra, Agilidad, Power, 8 piezas | 0 |
| [Heroism](../../data/intake/2026-11-13-update/package/content/accessory_set_heroism.json) | BASE | Chakra, Agilidad, Power | 0 |
| [Infernity](../../data/intake/2026-11-13-update/package/content/accessory_set_infernity.json) | BASE | Chakra | 0 |
| [Iron Will](../../data/intake/2026-11-13-update/package/content/accessory_set_iron_will.json) | BASE, R1 | Fuerza, Chakra, Agilidad, 8 piezas | 0 |
| [Kirigakure](../../data/intake/2026-11-13-update/package/content/accessory_set_kirigakure.json) | BASE | Fuerza, Agilidad, Power | 0 |
| [Kumogakure · Physical](../../data/intake/2026-11-13-update/package/content/accessory_set_kumogakure_physical.json) | BASE | Fuerza, Chakra, Agilidad | 0 |
| [Kumogakure · Strategy](../../data/intake/2026-11-13-update/package/content/accessory_set_kumogakure_strategy.json) | BASE | Fuerza, Chakra, Agilidad | 0 |
| [Longen](../../data/intake/2026-11-13-update/package/content/accessory_set_longen.json) | BASE | Chakra | 0 |
| [Mekansm](../../data/intake/2026-11-13-update/package/content/accessory_set_mekansm.json) | BASE | 8 piezas | 0 |
| [Otsutsuki](../../data/intake/2026-11-13-update/package/content/accessory_set_otsutsuki.json) | BASE | Fuerza | 0 |
| [Reanimated](../../data/intake/2026-11-13-update/package/content/accessory_set_reanimated.json) | BASE | Fuerza, Chakra, Agilidad, Power, 8 piezas | 0 |
| [Sakura](../../data/intake/2026-11-13-update/package/content/accessory_set_sakura.json) | BASE | Fuerza, Chakra, Agilidad, Power, 8 piezas | 0 |
| [Sand Burial](../../data/intake/2026-11-13-update/package/content/accessory_set_sand_burial.json) | BASE, R1 | Fuerza, Chakra, Agilidad, Power | 0 |
| [Sarutobi · Attack](../../data/intake/2026-11-13-update/package/content/accessory_set_sarutobi_attack.json) | BASE | Fuerza, Chakra, Agilidad, Power | 0 |
| [Sarutobi · DEF](../../data/intake/2026-11-13-update/package/content/accessory_set_sarutobi_def.json) | BASE | Fuerza, Chakra, Agilidad, Power | 0 |
| [Summoning](../../data/intake/2026-11-13-update/package/content/accessory_set_summoning.json) | BASE | 8 piezas | 0 |
| [Susanoo](../../data/intake/2026-11-13-update/package/content/accessory_set_susano.json) | BASE, R1 | Agilidad, 8 piezas | 0 |
| [Truth-Seeking](../../data/intake/2026-11-13-update/package/content/accessory_set_truth_seeking.json) | BASE, R1 | 8 piezas | 0 |
| [Uchiha](../../data/intake/2026-11-13-update/package/content/accessory_set_uchiha.json) | BASE | Fuerza, Chakra, Agilidad, Power | 0 |
| [Uzumaki](../../data/intake/2026-11-13-update/package/content/accessory_set_uzumaki.json) | BASE | Fuerza, Chakra, Agilidad, Power | 0 |

Los otros cuatro sets con reglas visibles son Guren, Izanami, Legendary, Radiance. Los 18 sets sin activación independiente identificada en las bonificaciones archivadas son Arcane, Bloodfang, Crystalys, Defiance, Devout, Hyuga, Indora, Moonlit, Pain, Saint, Sange, Senju, Sunagakure, Sunfire, Tarrasque, Vylon, Warlord, Yaksa. En Bloodfang, Devout, Heroism, Otsutsuki y Saint el catálogo conserva cuatro parejas y carece de ficha de ocho piezas. La auditoría de esos cinco solo alcanza las bonificaciones disponibles.

## Equipos

**Tarrasque BASE, seis piezas.** Frente a Arcane el panel devuelve **cinco filas para tres mecánicas**. Las dos primeras son reglas con disparador `ON_SKILL`. Las tres siguientes son las frases fuente que el panel incorpora al recorrer las bonificaciones activas. El contador incluye ambas representaciones. La evaluación estática mantiene los efectos de habilidad fuera de los totales permanentes. [Tarrasque](../../data/intake/2026-11-13-update/package/content/equipment_set_tarrasque.json) · [Adaptador de equipos](../../crates/engine/src/comparison/adapters.rs) · [Panel](../../frontend/src/ComparisonOverview.tsx)

| Piezas | Mecánica tras la habilidad | Filas |
| ---: | --- | --- |
| 2 | Reduce Avoid Injury Rate en 30 puntos a todos los enemigos durante dos rondas. | Regla y fuente, 2. |
| 4 | Aplica Upwind a un enemigo aleatorio durante dos rondas. La regla guarda intensidad 30 % por el valor de referencia confirmado. | Regla y fuente, 2. El resumen de la regla omite la intensidad. |
| 6 | Cada asaltante aliado elegible tiene un 60 % de probabilidad de recibir Acceleration del 15 %, no disipable, durante dos rondas. | Solo fuente, 1. Consta el estado en la ficha documental. Falta la acción condicional en `effects`. |

**Arcane BASE.** Las seis piezas documentan un **50 % de probabilidad de aplicar Charm a un enemigo aleatorio durante dos rondas**. La identidad documental es `CHARM`, con `status_id: null` y `application_mapping: NOT_REGISTERED`. El panel ya lee ese documento y lo etiqueta «Documentado · sin evaluar». El informe del 14 de noviembre registra esa intervención en la presentación. [Arcane](../../data/intake/2026-11-13-update/package/content/equipment_set_arcane.json) · [Revisión anterior](2026-11-14-comparadores.md)

| Cobertura dentro de cada equipo | Sets |
| --- | ---: |
| Hay reglas condicionales y su descripción aparece repetida. Todas las activaciones identificadas tienen regla. | 16 |
| Hay repetición y además alguna activación solo documental, como Tarrasque. | 13 |
| Todas las activaciones identificadas son solo documentales, como Arcane. | 19 |
| Hay reglas condicionales sin esa repetición documental. | 4 |
| Las bonificaciones archivadas no describen una activación independiente. | 5 |
| **Total** | **57** |

En las 68 combinaciones de equipo y etapa hay **42 correspondencias entre regla y registro documental** y **47 registros de activación sin regla equivalente**. La interfaz etiqueta «Fuente registrada» salvo que lea exactamente `NOT_REGISTERED`. Por eso la aceleración de Tarrasque parece tener el mismo nivel de implementación que Upwind. También muestra documentos con disparador `ALWAYS` para resistencias permanentes de Guren, Mekansm y Reanimated. Esto explica que Mekansm tenga contenido en el panel aun sin un evento de combate en sus bonificaciones.

**Dos casos donde quitar frases repetidas a ciegas perdería información.** En Defiance, la misma frase de seis piezas describe Position Interchange para el portador y un 35 % para un aliado aleatorio. Solo el efecto propio tiene regla. En el equipo Susanoo, una misma frase de seis piezas describe Shatter Storm y curación. Son dos mecánicas. Al relacionar la fuente con las acciones importan set, etapa, umbral, disparador, objetivo y acción concreta. [Defiance](../../data/intake/2026-11-13-update/package/content/equipment_set_defiance.json) · [Susanoo](../../data/intake/2026-11-13-update/package/content/equipment_set_susanoo.json)

### Inventario de equipos por bonificación

Los números son umbrales de piezas. «Regla y fuente» indica que el panel cuenta ambas representaciones. «Solo fuente» identifica la acción que sigue pendiente de estructurar. «Solo regla» identifica las reglas visibles que no producen esa duplicación. Se excluyen de estas columnas los documentos de resistencias permanentes. Las etapas de una fila comparten el patrón indicado.

| Equipo | Etapas | Regla y fuente | Solo fuente | Solo regla |
| --- | --- | --- | --- | --- |
| [Amegakure](../../data/intake/2026-11-13-update/package/content/equipment_set_amegakure.json) | BASE | — | 4 (freeze), 6 (limpieza de debuffs) | — |
| [Amenonuhoko](../../data/intake/2026-11-13-update/package/content/equipment_set_amenonuhoko.json) | BASE | 2, 4, 6 | — | — |
| [Arcane](../../data/intake/2026-11-13-update/package/content/equipment_set_arcane.json) | BASE | — | 6 (Charm) | — |
| [Ashura](../../data/intake/2026-11-13-update/package/content/equipment_set_ashura.json) | BASE | 6 | — | — |
| [Baryon](../../data/intake/2026-11-13-update/package/content/equipment_set_baryon.json) | BASE | 6 | 4 (superarmor) | — |
| [Black Feather](../../data/intake/2026-11-13-update/package/content/equipment_set_black_feather.json) | BASE | — | 4 (curación), 6 (position interchange) | — |
| [Bloodfang](../../data/intake/2026-11-13-update/package/content/equipment_set_bloodfang.json) | BASE | — | 6 (limpieza de debuffs) | — |
| [Branded](../../data/intake/2026-11-13-update/package/content/equipment_set_branded.json) | BASE | 6 | — | — |
| [Butterfly](../../data/intake/2026-11-13-update/package/content/equipment_set_butterfly.json) | BASE | 4, 6 | — | — |
| [Corruptor](../../data/intake/2026-11-13-update/package/content/equipment_set_corruptor.json) | BASE | 4 | 6 (Stun) | — |
| [Crystalys](../../data/intake/2026-11-13-update/package/content/equipment_set_crystalys.json) | BASE, R2 | 6 | 4 (strong) | — |
| [Cursed](../../data/intake/2026-11-13-update/package/content/equipment_set_cursed.json) | BASE | 6 | — | — |
| [Darkmantle](../../data/intake/2026-11-13-update/package/content/equipment_set_darkmantle.json) | BASE | 4 | 6 (modificador por pérdida de HP, limpieza de debuffs) | — |
| [Deatbone](../../data/intake/2026-11-13-update/package/content/equipment_set_deatbone.json) | BASE | — | 6 (poison) | — |
| [Defiance](../../data/intake/2026-11-13-update/package/content/equipment_set_defiance.json) | BASE | 6 | 6 (position interchange) | — |
| [Devout](../../data/intake/2026-11-13-update/package/content/equipment_set_devout.json) | BASE | — | 4 (attack), 6 (Stun) | — |
| [Flamvell](../../data/intake/2026-11-13-update/package/content/equipment_set_flamvell.json) | BASE | 6 | — | — |
| [Guard](../../data/intake/2026-11-13-update/package/content/equipment_set_guard.json) | BASE | — | 6 (wind release) | — |
| [Guren](../../data/intake/2026-11-13-update/package/content/equipment_set_guren.json) | BASE | — | 6 (shatter storm) | — |
| [Hallowed](../../data/intake/2026-11-13-update/package/content/equipment_set_hallowed.json) | BASE | 4 | — | — |
| [Heroism](../../data/intake/2026-11-13-update/package/content/equipment_set_heroism.json) | BASE | 6 | — | — |
| [Hyuga](../../data/intake/2026-11-13-update/package/content/equipment_set_hyuga.json) | BASE | — | 6 (daño) | — |
| [Indora](../../data/intake/2026-11-13-update/package/content/equipment_set_indora.json) | BASE | — | 6 (poison) | — |
| [Infernity](../../data/intake/2026-11-13-update/package/content/equipment_set_infernity.json) | BASE | — | 4 (fury forbid), 6 (position interchange) | — |
| [Iron Will](../../data/intake/2026-11-13-update/package/content/equipment_set_iron_will.json) | BASE, R2 | — | — | 6 |
| [Izanami](../../data/intake/2026-11-13-update/package/content/equipment_set_izanami.json) | BASE, R1, R2 | — | — | 6 |
| [Kirigakure](../../data/intake/2026-11-13-update/package/content/equipment_set_kirigakure.json) | BASE | — | 6 (Petrification) | — |
| [Kumogakure](../../data/intake/2026-11-13-update/package/content/equipment_set_kumogakure.json) | BASE | — | — | — |
| [Legendary](../../data/intake/2026-11-13-update/package/content/equipment_set_legendary.json) | BASE, R2 | — | — | 4, 6 |
| [Longen](../../data/intake/2026-11-13-update/package/content/equipment_set_longen.json) | BASE | 6 | 4 (modificador) | — |
| [Mekansm](../../data/intake/2026-11-13-update/package/content/equipment_set_mekansm.json) | BASE | — | — | — |
| [Moonlit](../../data/intake/2026-11-13-update/package/content/equipment_set_moonlit.json) | BASE | 6 | — | — |
| [Oblivion](../../data/intake/2026-11-13-update/package/content/equipment_set_oblivion.json) | BASE | — | 6 (speed) | — |
| [Otsutsuki](../../data/intake/2026-11-13-update/package/content/equipment_set_otsutsuki.json) | BASE | — | — | — |
| [Pain](../../data/intake/2026-11-13-update/package/content/equipment_set_pain.json) | BASE | — | — | — |
| [Radiance](../../data/intake/2026-11-13-update/package/content/equipment_set_radiance.json) | BASE | — | 4 (s super dodge), 6 (superarmor) | — |
| [Reanimated](../../data/intake/2026-11-13-update/package/content/equipment_set_reanimated.json) | BASE | 6 | — | — |
| [Saint](../../data/intake/2026-11-13-update/package/content/equipment_set_saint.json) | BASE | 4, 6 ×2 | — | — |
| [Sakura](../../data/intake/2026-11-13-update/package/content/equipment_set_sakura.json) | BASE | 2, 4, 6 ×2 | 4 (incinerate) | — |
| [Sand Burial](../../data/intake/2026-11-13-update/package/content/equipment_set_sand_burial.json) | BASE | — | 6 (segundo golpe físico) | — |
| [Sange](../../data/intake/2026-11-13-update/package/content/equipment_set_sange.json) | BASE, R2 | — | 4 (chaotic storm), 6 (shatter storm) | — |
| [Sarutobi](../../data/intake/2026-11-13-update/package/content/equipment_set_sarutobi.json) | BASE | — | 6 (weaken enemy attack) | — |
| [Senju](../../data/intake/2026-11-13-update/package/content/equipment_set_senju.json) | BASE | — | 6 (daño tras bloqueo) | — |
| [Skyshatter](../../data/intake/2026-11-13-update/package/content/equipment_set_skyshatter.json) | BASE | 6 | — | — |
| [Stormrage](../../data/intake/2026-11-13-update/package/content/equipment_set_stormrage.json) | BASE | 6 | — | — |
| [Summoning](../../data/intake/2026-11-13-update/package/content/equipment_set_summoning.json) | BASE, R2 | 4 | 6 (wind release) | — |
| [Sunagakure](../../data/intake/2026-11-13-update/package/content/equipment_set_sunagakure.json) | BASE | 6 | 4 (limpieza de debuffs) | — |
| [Sunfire](../../data/intake/2026-11-13-update/package/content/equipment_set_sunfire.json) | BASE | — | 4 (segundo golpe físico), 6 (daño) | — |
| [Susanoo](../../data/intake/2026-11-13-update/package/content/equipment_set_susanoo.json) | BASE, R2 | 4 | 6 (shatter storm, curación) | — |
| [Tarrasque](../../data/intake/2026-11-13-update/package/content/equipment_set_tarrasque.json) | BASE | 2, 4 | 6 (acceleration) | — |
| [Truth-Seeking](../../data/intake/2026-11-13-update/package/content/equipment_set_truth_seeking.json) | BASE, R2 | 6 | — | — |
| [Uchiha](../../data/intake/2026-11-13-update/package/content/equipment_set_uchiha.json) | BASE | 6 | — | — |
| [Uzumaki](../../data/intake/2026-11-13-update/package/content/equipment_set_uzumaki.json) | BASE | 6 | — | — |
| [Vylon](../../data/intake/2026-11-13-update/package/content/equipment_set_vylon.json) | BASE | 4 | 6 (superarmor) | — |
| [Warlord](../../data/intake/2026-11-13-update/package/content/equipment_set_warlord.json) | BASE, R5 | — | — | — |
| [Yaksa](../../data/intake/2026-11-13-update/package/content/equipment_set_yaksa.json) | BASE | 4 | 6 (healing rate) | — |
| [Yin-Yang](../../data/intake/2026-11-13-update/package/content/equipment_set_yin_yang.json) | BASE, R2 | — | — | 4, 6 |

## Criterio para la siguiente intervención

1. **Talentos.** Corregir la acción del grupo inicial en los 60 casos, revisar las copias normalizadas y mantener las 12 magnitudes desconocidas. Hashirama-Madara, Hidan-Kakuzu y Kashin Koji cubren los tres resultados que hay que poder distinguir.
2. **Comparador estático.** Presentar una entrada por mecánica y vincularle su fuente. Las activaciones exclusivamente documentadas pueden mostrarse como tales. La intensidad, la probabilidad, el destinatario y las acciones múltiples necesitan campos visibles por separado. Para estados existe un precedente parcial que lee ambos formatos documentales y relaciona algunos registros con acciones. Las curaciones, limpiezas, daños y umbrales de HP requieren cobertura propia. [Lector de estados de la búsqueda de sets](../../crates/application/src/gear_discovery.rs)
3. **Catálogo.** Con la presentación ya coherente, las columnas «Solo fuente» y «Bonificaciones omitidas» permiten elegir qué reglas tipar a continuación. Senju tiene un efecto tras bloqueo, Sarutobi al perder HP y Sand Burial tiene accesorios que reaccionan al recibir ataques. Se pueden documentar y comparar sus condiciones sin calcular una batalla.

## Alcance y comprobación

Lectura transaccional de `catalogue_content` en el SQLite del perfil habitual, revisión 11. Para ninjas se contrastaron la primera cláusula del talento BASE, sus acciones propias, el valor y las cláusulas independientes. Para sets se recorrieron **204 bonificaciones de equipo y 300 de accesorios** con texto original, texto de presentación, documentación adicional y acciones. Se excluyeron las menciones que representan estadísticas permanentes, como «Bonus Damage after Attack» cuando el catálogo lo normaliza a Final Damage.

Se capturaron las **129 combinaciones de set completo y etapa registrada** por las rutas de biblioteca `capture` y `compare`, sobre una instantánea leída con `open_readonly`. Se eligió Kunai cuando estaba disponible y una pieza por slot. Las 129 devolvieron seis u ocho piezas y cero incidencias de carga. Para el censo se comparó cada selección consigo misma y se pasó el resultado por la función real que construye la lista completa de «Combat effects». Se reprodujeron además las dos parejas de las capturas y los cruces BASE de Hashirama-Madara y Kashin Koji con Hidan-Kakuzu.

Los recuentos describen el catálogo instalado y la salida de la lógica del panel. La revisión de las capturas aportadas cubre los ejemplos del jugador. No se hizo una verificación visual de las 129 combinaciones ni una comprobación independiente de cada efecto dentro del juego. Los recuentos de ninjas se limitan al inicio del talento BASE. Las habilidades activas y los despertares quedan fuera del censo.
