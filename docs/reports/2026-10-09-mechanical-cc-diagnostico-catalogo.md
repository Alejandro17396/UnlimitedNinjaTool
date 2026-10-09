# Mechanical Impact CC — diagnóstico completo del motor

2026-10-09. Informe reproducible de componentes; **no asigna bandas**.

Entrada real: `target/mechanical-cc-calibration-validated-20261009/mechanical-cc-diagnostic.json`. SHA-256: `333134cfd67bb30cad648df05c4009db9e9c94416cdc71701f0ded6b48b1ded1`.
Modelo: `ninja-mechanical-discovery-v6-cc-calibration-pending`. Política: `cc-mechanical-components-v1-awaiting-calibration`. Calibración aprobada: `false`.

Origen: paquete `data/intake/package` → DiscoveryIndex → mechanical_cc::context y discover_mechanical. No se lee ni modifica el perfil personal. BASE/MAX son consultas separadas; las seis naturalezas son builds controlables, no seis ninjas ni seis aportes sumados.

## BASE: cobertura y distribuciones

81 ninjas; 47 aplicadores; 93 aplicaciones (72 RATE_BASED, 21 DIRECT, 0 UNKNOWN); 9 grupos OR; 18 estados.
30 potenciadores potenciales; 23 con beneficio positivo compatible antes de la skill en la pareja testigo; 7 únicamente condicionados/restringidos. 11 candidatos cumplen ambas funciones nominales.

Una observación por ninja, no por rama OR: máximo RATE_BASED nominal propio en una build compatible (descriptor, no puntuación):
- n=39; Q1=90; mediana=90; Q3=100; IQR=10; límite superior Tukey=115.
- Frecuencias: 80: 2; 90: 19; 95: 2; 100: 11; 110: 2; 115: 2; 180: 1.

Potenciación disponible: mayor mejora compatible de una aplicación RATE_BASED de otro aliado en el contexto testigo; no suma tasas de distintos CC:
- n=23; Q1=25; mediana=30; Q3=30; IQR=5; límite superior Tukey=37.5.
- Frecuencias positivas: 15: 1; 20: 1; 25: 5; 30: 16.
- 58 fuentes sin mejora positiva disponible en ese contexto, incluidas las condicionadas. Los ceros no entran en el cálculo de magnitud positiva, pero se conservan en la cobertura.

Los máximos siguientes se describen por skill; no se suman skills ni se confunden intentos con objetivos alcanzados:
- Máximo de intentos globales de una skill por aplicador: 0: 15; 1: 18; 2: 11; 3: 3.
- Máximo global no limpiable: 0: 21; 1: 19; 2: 6; 3: 1.

## MAX: cobertura y distribuciones

81 ninjas; 47 aplicadores; 93 aplicaciones (72 RATE_BASED, 21 DIRECT, 0 UNKNOWN); 9 grupos OR; 18 estados.
34 potenciadores potenciales; 25 con beneficio positivo compatible antes de la skill en la pareja testigo; 9 únicamente condicionados/restringidos. 13 candidatos cumplen ambas funciones nominales.

Una observación por ninja, no por rama OR: máximo RATE_BASED nominal propio en una build compatible (descriptor, no puntuación):
- n=39; Q1=90; mediana=90; Q3=100; IQR=10; límite superior Tukey=115.
- Frecuencias: 80: 2; 90: 19; 95: 2; 100: 10; 110: 3; 115: 2; 180: 1.

Potenciación disponible: mayor mejora compatible de una aplicación RATE_BASED de otro aliado en el contexto testigo; no suma tasas de distintos CC:
- n=25; Q1=25; mediana=30; Q3=30; IQR=5; límite superior Tukey=37.5.
- Frecuencias positivas: 10: 1; 15: 1; 20: 1; 25: 5; 30: 17.
- 56 fuentes sin mejora positiva disponible en ese contexto, incluidas las condicionadas. Los ceros no entran en el cálculo de magnitud positiva, pero se conservan en la cobertura.

Los máximos siguientes se describen por skill; no se suman skills ni se confunden intentos con objetivos alcanzados:
- Máximo de intentos globales de una skill por aplicador: 0: 15; 1: 18; 2: 11; 3: 3.
- Máximo global no limpiable: 0: 21; 1: 19; 2: 6; 3: 1.

## Referencias de apertura, separadas por magnitud y rol

Ficha y growth no dependen aquí de la etapa. Referencia descriptiva: aplicadores activos MAX; los percentiles son ECDF con medio peso para empates, sin convertirse en banda ni en Speed final.

| Rol | Aplicadores | Agility de ficha: mediana | Growth: mediana | Growth: distribución |
|---|---:|---:|---:|---|
| ASSAULTER | 14 | 38000 | 38 | 30: 1; 31: 1; 35: 2; 38: 6; 39: 1; 40: 1; 42: 1; 43.5: 1 |
| SUPPORT | 29 | 40000 | 40 | 35: 1; 36: 2; 37: 2; 38: 5; 39: 1; 40: 5; 41: 2; 42: 3; 43: 1; 44: 3; 44.5: 2; 45: 1; 46: 1 |
| VANGUARD | 4 | 38000 | 38 | 28: 1; 35: 1; 41: 1; 42: 1 |

Supporter conserva su indicador favorable de escalado; Assaulter y Vanguard permanecen elegibles. Los modificadores propios de Speed/Agility y de apertura de la pareja se conservan con sus selectores, disponibilidad y condiciones en el JSON. No se suman con estas magnitudes.

## Inventario de los 81 candidatos

R/D = aplicaciones nominales RATE_BASED/DIRECT. G/NC/OR = máximos de intentos globales/no limpiables/grupos de una habilidad, sin sumar habilidades. Potenciación = puntos disponibles Base/Max; `cond.` significa candidato potencial sin magnitud disponible certificada. `—` significa ausencia de esa capacidad nominal, no banda Minor.

| Ninja | Rol | R/D | G/NC/OR | Nominal propio máximo | Nature del testigo | Boost Base / Max |
|---|---|---:|---:|---:|---|---:|
| 1-Tail Gaara | ASSAULTER | 1/0 | 1/1/0 | 90 | NONE | — / — |
| 4-Tail Roshi | ASSAULTER | 1/0 | 0/0/0 | 100 | NONE | — / — |
| 5-tail Han | VANGUARD | 0/0 | 0/0/0 | — | — | 25 / 25 |
| 6th Mizukage Chojuro | ASSAULTER | 1/1 | 1/1/0 | 90 | NONE | cond. / cond. |
| 7-tail Fuu | ASSAULTER | 0/0 | 0/0/0 | — | — | — / — |
| 7th hokage & shadow | VANGUARD | 0/0 | 0/0/0 | — | — | — / — |
| Armored Jiraiya | ASSAULTER | 1/0 | 1/0/0 | 90 | NONE | — / cond. |
| Awakened Kawaki | ASSAULTER | 0/0 | 0/0/0 | — | — | — / — |
| Awakened Mitsuki | SUPPORT | 0/0 | 0/0/0 | — | — | — / — |
| Baryon Naruto | SUPPORT | 3/0 | 2/2/1 | 90 | NONE | — / — |
| Boa Hancock | VANGUARD | 0/0 | 0/0/0 | — | — | — / — |
| Christmas Mito | SUPPORT | 1/1 | 0/0/0 | 110 | NONE | cond. / cond. |
| Cursed Tayuya | SUPPORT | 1/0 | 1/1/0 | 80 | NONE | cond. / cond. |
| Cyber Naruto | ASSAULTER | 0/0 | 0/0/0 | — | — | 15 / 15 |
| Daiguren Toshiro | ASSAULTER | 1/0 | 1/1/0 | 95 | NONE | — / — |
| Gekko Hayate | ASSAULTER | 0/0 | 0/0/0 | — | — | cond. / cond. |
| Hades | ASSAULTER | 0/2 | 0/0/0 | — | — | — / — |
| Hashirama-Madara | ASSAULTER | 2/0 | 1/1/0 | 90 | NONE | — / — |
| Hayate&Yugao | ASSAULTER | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Hinata (Soccer Star) | VANGUARD | 0/0 | 0/0/0 | — | — | cond. / cond. |
| Hinata the Last | SUPPORT | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Hiruko Sasori | ASSAULTER | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Hokage Candidate Danzo | ASSAULTER | 0/0 | 0/0/0 | — | — | — / — |
| Hotaru | ASSAULTER | 0/2 | 0/0/0 | — | — | — / — |
| Human Path Pain | ASSAULTER | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Hyakki Sasori | SUPPORT | 2/0 | 1/1/0 | 90 | NONE | cond. / cond. |
| Hyūga Neji | SUPPORT | 2/0 | 1/0/0 | 90 | NONE | — / — |
| Indra&Ashura | SUPPORT | 2/0 | 2/2/0 | 90 | NONE | — / — |
| Jiongu Kakuzu | VANGUARD | 0/0 | 0/0/0 | — | — | — / — |
| Jugo Sage | VANGUARD | 0/0 | 0/0/0 | — | — | — / — |
| Kakashi (Kamui) | ASSAULTER | 0/0 | 0/0/0 | — | — | — / — |
| Kamado Nezuko | SUPPORT | 2/1 | 2/2/0 | 115 | WATER | 25 / 25 |
| Karin (Guyver) | VANGUARD | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Kashin Koji | VANGUARD | 0/1 | 0/0/0 | — | — | — / — |
| Kawaki | ASSAULTER | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Kimono Kurenai | SUPPORT | 5/0 | 3/2/2 | 100 | NONE | — / — |
| Kurotsuchi | SUPPORT | 4/0 | 2/1/2 | 90 | NONE | — / — |
| Kusanagi Kyo | ASSAULTER | 0/0 | 0/0/0 | — | — | — / 30 |
| Kyūbi Minato | SUPPORT | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Legend Madara | SUPPORT | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Might Gai (Gate of Death) | ASSAULTER | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Miko Shion | SUPPORT | 1/0 | 1/1/0 | 100 | NONE | — / — |
| Mitarashi Anko | SUPPORT | 2/0 | 2/2/0 | 95 | NONE | — / — |
| Mitsuki | SUPPORT | 2/0 | 2/1/0 | 80 | NONE | — / — |
| Naraka Path Pain | SUPPORT | 3/0 | 3/1/0 | 100 | NONE | — / — |
| Naruto (6-tails mode) | ASSAULTER | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Natsu Dragneel | SUPPORT | 0/0 | 0/0/0 | — | — | 25 / 25 |
| Orochimaru (Akatsuki) | SUPPORT | 1/1 | 1/1/0 | 90 | NONE | — / — |
| Orochimaru from Boruto | SUPPORT | 3/1 | 3/3/0 | 90 | NONE | — / — |
| Otsutsuki Jigen | ASSAULTER | 0/0 | 0/0/0 | — | — | cond. / cond. |
| Pain Animal Path | VANGUARD | 0/4 | 0/0/0 | — | — | 30 / 30 |
| Reanimated Deidara | ASSAULTER | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Reanimated Hanzo | VANGUARD | 0/0 | 0/0/0 | — | — | — / — |
| Reanimated Hidan | SUPPORT | 2/0 | 2/0/0 | 100 | NONE | — / — |
| Sage Dragon Kabuto | SUPPORT | 2/0 | 2/1/0 | 100 | NONE | — / — |
| Sai (Errant Knight) | VANGUARD | 0/0 | 0/0/0 | — | — | — / — |
| Sakon Ukon | SUPPORT | 1/0 | 0/0/0 | 100 | NONE | — / — |
| Sasuke (Taka) | ASSAULTER | 0/1 | 0/0/0 | — | — | — / — |
| Shikamaru Nara | SUPPORT | 2/0 | 2/2/0 | 100 | NONE | — / — |
| Shizuka | ASSAULTER | 4/0 | 0/0/2 | 110 | NONE | — / 10 |
| Shodai Hokage | ASSAULTER | 0/0 | 0/0/0 | — | — | — / — |
| Snow Sakura | SUPPORT | 1/0 | 0/0/0 | 180 | NONE | 30 / 30 |
| Summer Pain | SUPPORT | 1/0 | 1/1/0 | 90 | NONE | — / — |
| Susano Itachi&Sasuke | SUPPORT | 0/0 | 0/0/0 | — | — | — / cond. |
| Terumi Mei | SUPPORT | 2/1 | 1/1/1 | 90 | NONE | — / — |
| Tsunade-Sakura (Summer) | SUPPORT | 0/0 | 0/0/0 | — | — | 30 / 30 |
| Uchiha Hikari | SUPPORT | 1/0 | 1/1/0 | 90 | NONE | — / — |
| Uchiha Madara (Moon's Eye) | SUPPORT | 0/0 | 0/0/0 | — | — | — / — |
| Uchiha Mikoto | ASSAULTER | 2/0 | 2/1/0 | 90 | NONE | 20 / 20 |
| Uchiha Sarada | SUPPORT | 1/0 | 1/1/0 | 90 | NONE | — / — |
| Urashiki Ōtsutsuki | ASSAULTER | 3/0 | 2/0/0 | 100 | NONE | — / — |
| Utakata | SUPPORT | 0/1 | 0/0/0 | — | — | — / — |
| Uzumaki Boruto | VANGUARD | 0/1 | 0/0/0 | — | — | — / — |
| Uzumaki Kushina (Summer) | ASSAULTER | 1/1 | 0/0/0 | 115 | FIRE | 25 / 25 |
| Uzumaki Menma | SUPPORT | 1/1 | 1/1/0 | 90 | NONE | — / — |
| Uzumaki Naruko | SUPPORT | 3/0 | 0/0/1 | 110 | NONE | 30 / 30 |
| Warlord Sakura | ASSAULTER | 2/0 | 1/0/0 | 100 | NONE | — / — |
| Warrior Sakura | VANGUARD | 0/1 | 0/0/0 | — | — | 25 / 25 |
| Xmas Temari | SUPPORT | 1/0 | 1/1/0 | 90 | NONE | — / — |
| Yugao Uzuki | SUPPORT | 1/0 | 1/0/0 | 90 | NONE | — / — |
| Ōtsutsuki Isshiki | SUPPORT | 0/0 | 0/0/0 | — | — | 30 / 30 |

## Potenciadores MAX y contexto real elegido

La pareja es una hipótesis controlable de selección, no un miembro asumido de la formación. Las restricciones identitarias, de Nature aliada, de naturaleza enemiga y temporales permanecen separadas. No se interpreta un selector HIGHEST como global. Cobertura = otros aplicadores con al menos una build potencial compatible; disponibles = subconjunto con puntos positivos listos, sin enemigo supuesto. No son probabilidades ni tamaño de una formación.

| Fuente | Puntos antes de skill | Receptor | Nature | Stage receptor | Cobertura / disponibles | Evidencia pertinente |
|---|---:|---|---|---|---:|---|
| 5-tail Han | 25 | 1-Tail Gaara | WIND | AW2 | 39 / 39 | APPLICABLE: 25.0 stat:control_rate → ALL · natures=WIND,THUNDER; FORMATION |
| 6th Mizukage Chojuro | 0 | Kamado Nezuko | NONE | AW1 | 38 / 0 | POTENTIAL: -30.0 stat:control_resistance → ALL · natures=FIRE; FORMATION |
| Armored Jiraiya | 0 | Naraka Path Pain | NONE | AW2 | 37 / 0 | POTENTIAL: -30.0 stat:control_resistance → ALL · genders=FEMALE; FORMATION |
| Christmas Mito | 0 | Kamado Nezuko | NONE | AW1 | 38 / 0 | POTENTIAL: -15.0 stat:control_resistance → ALL · natures=FIRE,EARTH,WIND; FORMATION |
| Cursed Tayuya | 0 | Kamado Nezuko | NONE | AW1 | 36 / 0 | POTENTIAL: -15.0 stat:control_resistance → ALL · roles=ASSAULTER; FORMATION |
| Cyber Naruto | 15 | Kamado Nezuko | NONE | AW1 | 28 / 28 | APPLICABLE: 15.0 stat:control_rate → ALL · roles=SUPPORT; FORMATION |
| Gekko Hayate | 0 | Kamado Nezuko | NONE | AW1 | 37 / 0 | POTENTIAL: -15.0 stat:control_resistance → ALL · roles=ASSAULTER; FORMATION |
| Hayate&Yugao | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,WATER,EARTH; FORMATION |
| Hinata (Soccer Star) | 0 | Kamado Nezuko | NONE | AW1 | 39 / 0 | POTENTIAL, documentación normalizada: −5 stat:control_resistance → HIGHEST 1 por stat:control_resistance; desempate UNKNOWN; `talent.documented_mechanics_json/3/normalized_mechanics/0/modifiers/0` |
| Hinata the Last | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,WATER,WIND; FORMATION |
| Hiruko Sasori | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,EARTH,THUNDER; FORMATION |
| Human Path Pain | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,WATER,WIND; FORMATION |
| Hyakki Sasori | 0 | Kamado Nezuko | NONE | AW1 | 37 / 0 | POTENTIAL: -20.0 stat:control_resistance → ALL · natures=NONE; FORMATION |
| Kamado Nezuko | 25 | 1-Tail Gaara | WATER | AW2 | 38 / 38 | APPLICABLE: 25.0 stat:control_rate → ALL · natures=WATER,WIND,THUNDER; FORMATION |
| Karin (Guyver) | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,EARTH,THUNDER; FORMATION |
| Kawaki | 30 | Uzumaki Naruko | WATER | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=WATER; FORMATION |
| Kusanagi Kyo | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,WATER,EARTH; FORMATION |
| Kyūbi Minato | 30 | Kamado Nezuko | WATER | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=WATER,WIND; FORMATION |
| Legend Madara | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,WATER,EARTH; FORMATION |
| Might Gai (Gate of Death) | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,EARTH,THUNDER; FORMATION |
| Naruto (6-tails mode) | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,EARTH,THUNDER; FORMATION |
| Natsu Dragneel | 25 | 1-Tail Gaara | NONE | AW2 | 39 / 39 | APPLICABLE: 25.0 stat:control_rate → ALL; STATIC |
| Otsutsuki Jigen | 0 | Hashirama-Madara | NONE | AW1 | 37 / 0 | POTENTIAL: -30.0 stat:control_resistance → ALL · roles=ASSAULTER; EVENT |
| Pain Animal Path | 30 | Kamado Nezuko | THUNDER | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=THUNDER; FORMATION |
| Reanimated Deidara | 30 | Kamado Nezuko | WATER | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=WATER,EARTH,WIND; FORMATION |
| Shizuka | 10 | Kamado Nezuko | NONE | AW1 | 17 / 17 | APPLICABLE: 10.0 stat:control_rate → ALL · genders=FEMALE; FORMATION |
| Snow Sakura | 30 | Naraka Path Pain | NONE | AW2 | 38 / 38 | APPLICABLE: 30.0 stat:control_rate → ALL; STATIC |
| Susano Itachi&Sasuke | 0 | Kamado Nezuko | NONE | AW1 | 38 / 0 | POTENTIAL: -15.0 stat:control_resistance → ALL · roles=VANGUARD; FORMATION |
| Tsunade-Sakura (Summer) | 30 | Kamado Nezuko | FIRE | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=FIRE,EARTH,THUNDER; FORMATION |
| Uchiha Mikoto | 20 | Kamado Nezuko | NONE | AW1 | 28 / 28 | APPLICABLE: 20.0 stat:control_rate → ALL · roles=SUPPORT; FORMATION |
| Uzumaki Kushina (Summer) | 25 | Kamado Nezuko | FIRE | AW1 | 38 / 38 | APPLICABLE: 25.0 stat:control_rate → ALL · natures=FIRE,EARTH,WIND; FORMATION |
| Uzumaki Naruko | 30 | Naraka Path Pain | NONE | AW2 | 21 / 21 | APPLICABLE: 30.0 stat:control_rate → ALL · genders=MALE; FORMATION |
| Warrior Sakura | 25 | Kamado Nezuko | WATER | AW1 | 39 / 39 | APPLICABLE: 25.0 stat:control_rate → ALL · natures=WATER,WIND,THUNDER; FORMATION |
| Ōtsutsuki Isshiki | 30 | Kamado Nezuko | WATER | AW1 | 39 / 39 | APPLICABLE: 30.0 stat:control_rate → ALL · natures=WATER,WIND,THUNDER; FORMATION |

## Las 93 aplicaciones nominales MAX

Tabla extraída de los efectos consultados. La columna nominal usa una única Nature propia compatible por fuente. DIRECT carece de tasa numérica. AND implica comprobaciones independientes; OR se identifica por grupo y solo elige una rama por uso; distintos grupos son independientes. Las condiciones y fuentes completas, procs y propiedades de fuente están en la entrada JSON; no se reemplazan por la auditoría previa.

| Ninja / habilidad | CC | Limpieza | Modalidad / tasa nominal | Objetivos | Duración | Variante | AND / OR / proc |
|---|---|---|---|---|---:|---|---|
| 1-Tail Gaara / Sand Funeral | Wind Bound | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| 4-Tail Roshi / Mountain of Flower | Petrochemical | CLEANSABLE | RATE_BASED: 100+-0=100 | ALL · roles=SUPPORT | 2 | NORMAL | Independiente |
| 6th Mizukage Chojuro / Hiramekarei Twinsword | Freeze | UNCLEANSABLE | DIRECT | HIGHEST 1 por CURRENT_HP | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| 6th Mizukage Chojuro / Hiramekarei Twinsword | Blind | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Armored Jiraiya / Summoning: Toad Shop | Collapse | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Baryon Naruto / Ultra-Big Ball Rasengan | Wind Bound | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Baryon Naruto / Ultra-Big Ball Rasengan | Imprison | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:b019493483aba57aeac9:2` / b019493483aba57aeac9:imprison:1 |
| Baryon Naruto / Ultra-Big Ball Rasengan | Seal | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:b019493483aba57aeac9:2` / b019493483aba57aeac9:seal:1 |
| Christmas Mito / Normal Skill | Imprison | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | NORMAL | Independiente |
| Christmas Mito / Normal Skill | Chaos | CLEANSABLE | RATE_BASED: 110+-0=110 | ALL · roles=VANGUARD | 2 | NORMAL | Independiente |
| Cursed Tayuya / Final Chapter 9: Chaotic Demon | Seal | UNCLEANSABLE | RATE_BASED: 80+-0=80 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Daiguren Toshiro / Sennen Hyoro | Charm | UNCLEANSABLE | RATE_BASED: 95+-0=95 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Hades / Sword of Hell | Imprison | UNCLEANSABLE | DIRECT | LOWEST 1 por CURRENT_HP | 2 | NORMAL | Independiente |
| Hades / Great Eclipse of the Sun | Blind | UNCLEANSABLE | DIRECT | LOWEST 1 por CURRENT_HP | 2 | SPECIAL | Independiente |
| Hashirama-Madara / SPECIAL_SKILL | Imprison | UNCLEANSABLE | RATE_BASED: 80+-0=80 | ALL | 2 | SPECIAL | Independiente |
| Hashirama-Madara / SPECIAL_SKILL | Freeze | UNCLEANSABLE | RATE_BASED: 90+-0=90 | RANDOM 1 | 2 | SPECIAL | Independiente |
| Hotaru / Normal Skill | Charm | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | NORMAL | Independiente |
| Hotaru / Normal Skill | Charm | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | NORMAL | Independiente; proc 35% PER_ACTIVATION |
| Hyakki Sasori / Normal Skill | Wind Bound | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | NORMAL | Independiente |
| Hyakki Sasori / Special Skill | Imprison | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Hyūga Neji / SPECIAL_SKILL | Chaos | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Hyūga Neji / SPECIAL_SKILL | Seal | UNCLEANSABLE | RATE_BASED: 90+-0=90 | RANDOM 2 | 2 | SPECIAL | Independiente |
| Indra&Ashura / Sage Art: Susanoo Dashing Wind Slash | Curse Fixation | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Indra&Ashura / Sage Art: Susanoo Dashing Wind Slash | Freeze | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Kamado Nezuko / Bloodghost. Bloodburst | Seal | UNCLEANSABLE | RATE_BASED: 90+25=115 | ALL | 2 | SPECIAL | Independiente |
| Kamado Nezuko / Bloodghost. Bloodburst | Freeze | UNCLEANSABLE | RATE_BASED: 90+25=115 | ALL | 2 | SPECIAL | Independiente |
| Kamado Nezuko / Bloodghost. Bloodburst | Poisonous Wind | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | SPECIAL | Independiente |
| Kashin Koji / Spiritual Communication: Fire of Flame Mountain | Poisonous Wind | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | SPECIAL | Independiente |
| Kimono Kurenai / Magic Bondage Kill | Collapse | CLEANSABLE | RATE_BASED: 80+-0=80 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:0fc9b9349b3132652262:1` / 0fc9b9349b3132652262:collapse:1 |
| Kimono Kurenai / Magic Bondage Kill | Stun | CLEANSABLE | RATE_BASED: 80+-0=80 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:0fc9b9349b3132652262:1` / 0fc9b9349b3132652262:stun:1 |
| Kimono Kurenai / Magic Bondage Kill | Imprison | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:f1417d7090518442283c:1` / f1417d7090518442283c:imprison:1 |
| Kimono Kurenai / Magic Bondage Kill | Blind | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:f1417d7090518442283c:1` / f1417d7090518442283c:blind:1 |
| Kimono Kurenai / Magic Bondage Kill | Seal | UNCLEANSABLE | RATE_BASED: 100+-0=100 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Kurotsuchi / Skill | Imprison | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:572c90f435a8618af917:1` / 572c90f435a8618af917:imprison:1 |
| Kurotsuchi / Skill | Freeze | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:572c90f435a8618af917:1` / 572c90f435a8618af917:freeze:1 |
| Kurotsuchi / Skill | Petrification | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:572c90f435a8618af917:3` / 572c90f435a8618af917:petrification:1 |
| Kurotsuchi / Skill | Collapse | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:572c90f435a8618af917:3` / 572c90f435a8618af917:collapse:1 |
| Miko Shion / Seal of the Miko | Wind Bound | UNCLEANSABLE | RATE_BASED: 100+-0=100 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Mitarashi Anko / Fierce Snake Ravage | Curse Fixation | UNCLEANSABLE | RATE_BASED: 90+5=95 | ALL | 2 | SPECIAL | Independiente |
| Mitarashi Anko / Fierce Snake Ravage | Imprison | UNCLEANSABLE | RATE_BASED: 90+5=95 | ALL | 2 | SPECIAL | Independiente |
| Mitsuki / Sage Art: Great Snake | Wind Bound | UNCLEANSABLE | RATE_BASED: 80+-0=80 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Mitsuki / Sage Art: Great Snake | Paralysis | CLEANSABLE | RATE_BASED: 80+-0=80 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Naraka Path Pain / King of Hell | Chaos | CLEANSABLE | RATE_BASED: 100+-0=100 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Naraka Path Pain / King of Hell | Silence | CLEANSABLE | RATE_BASED: 100+-0=100 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Naraka Path Pain / King of Hell | Blind | UNCLEANSABLE | RATE_BASED: 100+-0=100 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Orochimaru (Akatsuki) / Summoning: Manda | Charm | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | SPECIAL | Independiente |
| Orochimaru (Akatsuki) / Summoning: Manda | Curse Fixation | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Orochimaru from Boruto / SPECIAL_SKILL | Wind Bound | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Orochimaru from Boruto / SPECIAL_SKILL | Curse Fixation | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Orochimaru from Boruto / SPECIAL_SKILL | Seal | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Orochimaru from Boruto / SPECIAL_SKILL | Poisonous Wind | UNCLEANSABLE | DIRECT | LOWEST 1 por CURRENT_HP | 2 | SPECIAL | Independiente |
| Pain Animal Path / Normal Skill | Seal | UNCLEANSABLE | DIRECT | ALL · natures=EARTH | 2 | NORMAL | Independiente |
| Pain Animal Path / Normal Skill | Wind Bound | UNCLEANSABLE | DIRECT | ALL · natures=FIRE | 2 | NORMAL | Independiente |
| Pain Animal Path / Normal Skill | Freeze | UNCLEANSABLE | DIRECT | ALL · natures=WIND | 2 | NORMAL | Independiente |
| Pain Animal Path / Normal Skill | Blind | UNCLEANSABLE | DIRECT | ALL · natures=WATER,THUNDER,NONE | 2 | NORMAL | Independiente |
| Reanimated Hidan / Jujutsu: Shiji Hyketsu | Chaos | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Reanimated Hidan / Jujutsu: Shiji Hyketsu | Petrification | CLEANSABLE | RATE_BASED: 100+-0=100 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Sage Dragon Kabuto / Senpo White Rage | Chaos | CLEANSABLE | RATE_BASED: 100+-0=100 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Sage Dragon Kabuto / Senpo White Rage | Blind | UNCLEANSABLE | RATE_BASED: 80+-0=80 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Sakon Ukon / Attack of the Twin Demons | Seal | UNCLEANSABLE | RATE_BASED: 100+-0=100 | ALL · natures=FIRE,WIND | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Sasuke (Taka) / Susanoo Arrow | Seal | UNCLEANSABLE | DIRECT | ALL · roles=VANGUARD | 2 | SPECIAL | Independiente |
| Shikamaru Nara / Shadow Fang | Curse Fixation | UNCLEANSABLE | RATE_BASED: 90+10=100 | ALL | 2 | SPECIAL | Independiente |
| Shikamaru Nara / Shadow Fang | Wind Bound | UNCLEANSABLE | RATE_BASED: 90+10=100 | ALL | 2 | SPECIAL | Independiente |
| Shizuka / Deep Crimson Dance | Blind | UNCLEANSABLE | RATE_BASED: 100+10=110 | ALL · genders=MALE | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:d6975839fdedead19975:1` / d6975839fdedead19975:blind:1 |
| Shizuka / Deep Crimson Dance | Imprison | UNCLEANSABLE | RATE_BASED: 100+10=110 | ALL · genders=MALE | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:d6975839fdedead19975:1` / d6975839fdedead19975:imprison:1 |
| Shizuka / Deep Crimson Dance | Expel | CLEANSABLE | RATE_BASED: 100+10=110 | ALL · genders=MALE | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:d6975839fdedead19975:3` / d6975839fdedead19975:expel:1 |
| Shizuka / Deep Crimson Dance | Paralysis | CLEANSABLE | RATE_BASED: 100+10=110 | ALL · genders=MALE | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:d6975839fdedead19975:3` / d6975839fdedead19975:paralysis:1 |
| Snow Sakura / Cherry Blossom Array | Charm | UNCLEANSABLE | RATE_BASED: 150+30=180 | RANDOM 1 | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Summer Pain / SPECIAL_SKILL | Freeze | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Terumi Mei / Water Release: Water Dragon | Charm | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Terumi Mei / Water Release: Water Dragon | Freeze | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:8c6a4c8ff65dc0748981:2` / 8c6a4c8ff65dc0748981:freeze:1 |
| Terumi Mei / Water Release: Water Dragon | Imprison | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:8c6a4c8ff65dc0748981:2` / 8c6a4c8ff65dc0748981:imprison:1 |
| Uchiha Hikari / Unlimited Engraving Tsukuyomi | Curse Fixation | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Uchiha Mikoto / Magic Mirror | Seal | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Uchiha Mikoto / Magic Mirror | Chaos | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Uchiha Sarada / Thuderbolt | Curse Fixation | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Urashiki Ōtsutsuki / Normal Skill | Poisonous Wind | UNCLEANSABLE | RATE_BASED: 95+-0=95 | RANDOM 1 | 2 | NORMAL | Independiente |
| Urashiki Ōtsutsuki / Special Skill | Curse | CLEANSABLE | RATE_BASED: 100+-0=100 | ALL | 3 | SPECIAL | Independiente |
| Urashiki Ōtsutsuki / Special Skill | Acupoint | CLEANSABLE | RATE_BASED: 100+-0=100 | ALL | 3 | SPECIAL | Independiente |
| Utakata / Shabondama | Poisonous Wind | UNCLEANSABLE | DIRECT | LOWEST 1 por CURRENT_HP | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Uzumaki Boruto / SPECIAL_SKILL | Wind Bound | UNCLEANSABLE | DIRECT | HIGHEST 1 por CURRENT_HP | 2 | SPECIAL | Independiente |
| Uzumaki Kushina (Summer) / NORMAL_SKILL | Seal | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | NORMAL | Independiente |
| Uzumaki Kushina (Summer) / SPECIAL_SKILL | Charm | UNCLEANSABLE | RATE_BASED: 90+25=115 | RANDOM 2 | 2 | SPECIAL | Independiente |
| Uzumaki Menma / SPECIAL_SKILL | Imprison | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Uzumaki Menma / SPECIAL_SKILL | Poisonous Wind | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | SPECIAL | Independiente |
| Uzumaki Naruko / Harem Technique | Petrification | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL · genders=FEMALE | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:3a035628bf66b8057b1c:1` / 3a035628bf66b8057b1c:petrification:1 |
| Uzumaki Naruko / Harem Technique | Stun | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL · genders=FEMALE | 2 | PUBLISHED_UNSPECIFIED | OR `cc-choice:3a035628bf66b8057b1c:1` / 3a035628bf66b8057b1c:stun:1 |
| Uzumaki Naruko / Harem Technique | Chaos | CLEANSABLE | RATE_BASED: 110+-0=110 | ALL · genders=MALE | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Warlord Sakura / Sakura Illusion-Slash | Chaos | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Warlord Sakura / Sakura Illusion-Slash | Charm | UNCLEANSABLE | RATE_BASED: 100+-0=100 | ALL · roles=ASSAULTER | 2 | PUBLISHED_UNSPECIFIED | Independiente |
| Warrior Sakura / Sakura·Storm | Poisonous Wind | UNCLEANSABLE | DIRECT | RANDOM 1 | 2 | SPECIAL | Independiente |
| Xmas Temari / Ice Dragon Tornado | Curse Fixation | UNCLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | SPECIAL | Independiente |
| Yugao Uzuki / Skill | Expel | CLEANSABLE | RATE_BASED: 90+-0=90 | ALL | 2 | PUBLISHED_UNSPECIFIED | Independiente |

## Incertidumbres conservadas

Los desempates HP UNKNOWN, variantes PUBLISHED_UNSPECIFIED y condiciones no resueltas permanecen en los descriptores del motor. No bloquean la existencia nominal de la capacidad. No se calcula probabilidad final, ni se presupone un set rival, una fórmula final de velocidad o una formación equipada. Las naturalezas controlables no se penalizan como naturaleza enemiga.

La clasificación y cualquier promoción de bandas se revisan en `2026-10-09-mechanical-cc-componentes-calibracion.md`; este informe no ejecuta esa propuesta.
