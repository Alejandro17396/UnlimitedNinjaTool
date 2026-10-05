# Corrección y reauditoría del catálogo de ninjas — 5 de octubre de 2026

Resultado de la comparación semántica completa, conservando el catálogo anterior como referencia. Se han regenerado 185 definiciones por `tools/intake_pipeline.py`, incluidos los 81 ninjas. Las cifras de acciones incluyen talentos y despertares documentados; no son el número de buffs simultáneos de una build.

## Resultado verificado

- Chakra espurio: **55 → 0**, en 35 ninjas.
- Chakra real: **34 → 34**, con las mismas fuentes y acciones.
- Todos los `original_text` mantienen sus valores exactos. Ninguna cadena `source_text` se reescribe para corregir traducciones: la interpretación trabaja sobre una copia y las nuevas acciones vuelven a guardar la línea original.
- Los 181 archivos de evidencia de Intake y los hashes de manifests e índices siguen idénticos.
- Las 104 definiciones de Equipment/Accessories no han cambiado.
- 122 acciones numéricas no presentes antes con la misma fuente/stat/valor. El detalle siguiente diferencia recuperación, sustitución de identidades erróneas y restricciones de destinatario.
- Inmunidades categóricas estructuradas: 357 acciones; 337 nuevas. Ninguna se transforma en CC +100%.

- Pendientes documentados: 50 fragmentos de 30 ninjas, separados para decisión.

## Modificadores recuperados o normalizados

| Stat | Acciones nuevas | Ninjas |
|---|---:|---|
| `stat:attack` | 8 | Awakened Mitsuki, Hashirama-Madara, Jiongu Kakuzu, Jugo Sage, Reanimated Hanzo, Sage Dragon Kabuto, Summer Pain |
| `stat:attack_reduction_resistance` | 1 | Sasuke (Taka) |
| `stat:avoid_injury` | 3 | 5-tail Han, Hashirama-Madara, Pain Animal Path |
| `stat:block_rate` | 1 | Urashiki Ōtsutsuki |
| `stat:control_resistance` | 10 | 6th Mizukage Chojuro, Hashirama-Madara, Hyakki Sasori, Kakashi (Kamui), Kimono Kurenai, Shizuka, Susano Itachi&Sasuke, Utakata, Uzumaki Menma, Xmas Temari |
| `stat:crit_damage` | 1 | 5-tail Han |
| `stat:crit_damage_resistance` | 1 | Kashin Koji |
| `stat:crit_rate` | 3 | 5-tail Han, Reanimated Deidara, Uzumaki Kushina (Summer) |
| `stat:damage_rate` | 9 | Awakened Kawaki, Hokage Candidate Danzo, Reanimated Hidan, Shizuka, Summer Pain, Yugao Uzuki |
| `stat:dot_damage` | 2 | 6th Mizukage Chojuro, Hyakki Sasori |
| `stat:final_damage` | 3 | Awakened Kawaki, Pain Animal Path, Terumi Mei |
| `stat:final_damage_reduction` | 4 | Baryon Naruto, Pain Animal Path, Reanimated Hanzo, Sakon Ukon |
| `stat:healing_rate` | 1 | 6th Mizukage Chojuro |
| `stat:hit_rate` | 1 | Uzumaki Kushina (Summer) |
| `stat:hp` | 14 | Boa Hancock, Hotaru, Jiongu Kakuzu, Orochimaru from Boruto, Urashiki Ōtsutsuki, Utakata, Warlord Sakura |
| `stat:ignore_defense` | 1 | Hiruko Sasori |
| `stat:physical_defense` | 10 | 6th Mizukage Chojuro, Hotaru, Reanimated Hanzo, Summer Pain, Terumi Mei, Uchiha Madara (Moon's Eye), Urashiki Ōtsutsuki, Utakata |
| `stat:physical_defense_shield` | 2 | 6th Mizukage Chojuro, Hashirama-Madara |
| `stat:punch_rate` | 7 | Hiruko Sasori, Hyakki Sasori, Jiongu Kakuzu, Kimono Kurenai, Might Gai (Gate of Death), Naruto (6-tails mode), Tsunade-Sakura (Summer) |
| `stat:reflect_resistance` | 3 | Awakened Kawaki, Hades, Jiongu Kakuzu |
| `stat:resistance_to_ignore_defense` | 21 | 7-tail Fuu, Awakened Kawaki, Awakened Mitsuki, Hinata (Soccer Star), Hokage Candidate Danzo, Kakashi (Kamui), Kashin Koji, Kurotsuchi, Kusanagi Kyo, Orochimaru (Akatsuki), Reanimated Hanzo, Sai (Errant Knight), Sasuke (Taka), Susano Itachi&Sasuke, Terumi Mei, Uchiha Hikari, Uchiha Madara (Moon's Eye), Uchiha Sarada, Utakata, Xmas Temari |
| `stat:s_attack` | 2 | 5-tail Han, Shikamaru Nara |
| `stat:strategy_attack` | 1 | Yugao Uzuki |
| `stat:strategy_defense` | 11 | 6th Mizukage Chojuro, Cursed Tayuya, Hotaru, Reanimated Hanzo, Summer Pain, Terumi Mei, Uchiha Madara (Moon's Eye), Urashiki Ōtsutsuki, Utakata |
| `stat:strategy_defense_shield` | 2 | Hashirama-Madara, Summer Pain |

### stat:resistance_to_ignore_defense

| Ninja | Destinatario | Valor | Tipos de DoT |
|---|---|---|---|
| Kamado Nezuko | ALLY / EARTH / THUNDER | +30 |  |
| Kamado Nezuko | ALLY / WATER | +30 |  |
| Otsutsuki Jigen | ALLY / EARTH / THUNDER / WATER | +30 |  |
| Reanimated Hanzo | SELF | +50 |  |
| Kashin Koji | ALLY | +20 |  |
| Kusanagi Kyo | ALLY / EARTH / FIRE / WATER | +40 |  |
| 7-tail Fuu | ALLY | +35 |  |
| Kurotsuchi | SELF | +40 |  |
| Utakata | SELF | +40 |  |
| Terumi Mei | SELF | +50 |  |
| Uchiha Hikari | ALLY / EARTH / THUNDER / WATER | +45 |  |
| Susano Itachi&Sasuke | ALLY / EARTH / THUNDER / WATER | +20 |  |
| Uchiha Sarada | ALLY | +40 |  |
| Uchiha Sarada | ALLY / MAIN | +40 |  |
| Awakened Mitsuki | ALLY | +30 |  |
| Hokage Candidate Danzo | ALLY | +30 |  |
| Sai (Errant Knight) | ALLY / EARTH / FIRE / THUNDER | +30 |  |
| Awakened Kawaki | ALLY | +35 |  |
| Xmas Temari | ALLY | +30 |  |
| Uchiha Madara (Moon's Eye) | ALLY | +30 |  |
| Kakashi (Kamui) | ALLY | +30 |  |
| Hinata (Soccer Star) | ALLY | +30 |  |
| Orochimaru (Akatsuki) | ALLY | +20 |  |
| Sasuke (Taka) | ALLY | +20 |  |

### stat:physical_defense_shield

| Ninja | Destinatario | Valor | Tipos de DoT |
|---|---|---|---|
| 6th Mizukage Chojuro | ALLY | +70 |  |
| Hashirama-Madara | ALLY / ASSAULTER / VANGUARD | +60 |  |

### stat:strategy_defense_shield

| Ninja | Destinatario | Valor | Tipos de DoT |
|---|---|---|---|
| Hashirama-Madara | ALLY / SUPPORT | +60 |  |
| Summer Pain | ALLY | +50 |  |

### stat:crit_damage_resistance

| Ninja | Destinatario | Valor | Tipos de DoT |
|---|---|---|---|
| Kashin Koji | SELF | +50 |  |

### stat:healing_rate

| Ninja | Destinatario | Valor | Tipos de DoT |
|---|---|---|---|
| Naraka Path Pain | ALLY | +30 |  |
| Sage Dragon Kabuto | ENEMY | -40 |  |
| Gekko Hayate | ENEMY | -40 |  |
| Hotaru | ALLY | +40 |  |
| 6th Mizukage Chojuro | ALLY / WATER | +40 |  |
| Terumi Mei | ENEMY | -40 |  |

### stat:dot_damage

| Ninja | Destinatario | Valor | Tipos de DoT |
|---|---|---|---|
| 6th Mizukage Chojuro | ALLY / VANGUARD | +30 | status:poison, status:ignite, status:power_loss, status:orochi_poison, status:vein_damage, status:bleed, status:split, status:unification, status:safeguard |
| Hyakki Sasori | ENEMY / FIRE | -30 | status:poison, status:ignite, status:power_loss, status:orochi_poison, status:vein_damage, status:bleed, status:split, status:unification, status:safeguard, status:burst, status:scorching_flame, status:incinerate |

Continuous Recovery conserva la identidad existente `stat:healing_rate`; Heal Rate es un alias. Los shields se suman en puntos porcentuales (200 + 30 = 230) y registran la defensa de referencia. No se ha inventado una fórmula de simulación del daño DoT.

## Nature NONE y otros destinatarios corregidos

| Ninja | Nueva acción | Destinatario | Destinatario anterior |
|---|---|---|---|
| Cursed Tayuya | stat:strategy_defense -30% | ENEMY / ASSAULTER | `[{"roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ENEMY"}]` |
| Sage Dragon Kabuto | stat:attack -30% | ENEMY / SUPPORT | `[{"roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ENEMY"}]` |
| Boa Hancock | stat:hp +30% | ALLY / ASSAULTER | `[{"include_self": true, "roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ALLY"}]` |
| Boa Hancock | stat:hp +30% | ALLY / SUPPORT | `[{"include_self": true, "roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ALLY"}]` |
| Shizuka | stat:damage_rate +40% | ALLY / ASSAULTER | `[{"include_self": true, "roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ALLY"}]` |
| Yugao Uzuki | stat:s_attack +35% | ALLY | `[{"include_self": true, "roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ALLY"}]` |
| Yugao Uzuki | stat:damage_rate +20% | ALLY / SUPPORT | `[{"include_self": true, "roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ALLY"}]` |
| Jiongu Kakuzu | stat:avoid_injury +35% | ALLY / EARTH / WIND | `[{"include_self": true, "natures": ["WIND"], "selection": "ALL", "side": "ALLY"}]` |
| Hotaru | stat:hp +40% | ALLY / SUPPORT | `[{"include_self": true, "roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ALLY"}]` |
| Hotaru | stat:physical_defense +50% | ALLY / SUPPORT | `[{"include_self": true, "roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ALLY"}]` |
| Hotaru | stat:strategy_defense +50% | ALLY / SUPPORT | `[{"include_self": true, "roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ALLY"}]` |
| Reanimated Hidan | stat:damage_rate -30% | ENEMY / SUPPORT | `[{"roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ENEMY"}]` |
| Urashiki Ōtsutsuki | stat:hp +20% | ALLY / SUPPORT | `[{"include_self": true, "roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ALLY"}]` |
| Urashiki Ōtsutsuki | stat:physical_defense -30% | ENEMY / SUPPORT | `[{"roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ENEMY"}]` |
| Urashiki Ōtsutsuki | stat:strategy_defense -30% | ENEMY / SUPPORT | `[{"roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ENEMY"}]` |
| Urashiki Ōtsutsuki | stat:speed -5% | ENEMY / EARTH / NONE | `[{"natures": ["EARTH"], "selection": "ALL", "side": "ENEMY"}]` |
| Uzumaki Boruto | stat:physical_defense +40% | ALLY / WATER | `[{"include_self": true, "natures": ["WATER", "WIND"], "selection": "ALL", "side": "ALLY"}]` |
| Uzumaki Boruto | stat:strategy_defense +40% | ALLY / WATER | `[{"include_self": true, "natures": ["WATER", "WIND"], "selection": "ALL", "side": "ALLY"}]` |
| Uzumaki Boruto | stat:final_damage_reduction +20% | ALLY / FIRE | `[{"include_self": true, "natures": ["FIRE", "WIND"], "selection": "ALL", "side": "ALLY"}]` |
| Hokage Candidate Danzo | stat:attack -40% | ENEMY / SUPPORT | `[{"roles": ["ASSAULTER", "SUPPORT", "VANGUARD"], "selection": "ALL", "side": "ENEMY"}]` |
| Urashiki Ōtsutsuki | stat:speed -5% | ENEMY / EARTH / NONE | inactivated/unactivated reconocido como Nature NONE |
| Hyakki Sasori | stat:control_resistance -20% | ENEMY / NONE | inactivated/unactivated reconocido como Nature NONE |

Las condiciones por naturaleza/rol siguen siendo condiciones. `Conditional / Requires Context` no implica por sí solo un error, y no se ha convertido ninguna lista de naturalezas en ALL ALLIES.

## Control Rate enemigo: efecto literal y equivalencia defensiva

| Ninja | Literal | Alcance enemigo | Equivalencia |
|---|---|---|---|
| Shodai Hokage | -30 | ENEMY / SUPPORT | CC Resistance +30, con el mismo alcance |
| Sakon Ukon | -30 | ENEMY / WIND | CC Resistance +30, con el mismo alcance |
| Christmas Mito | -15 | ENEMY / EARTH / FIRE / WIND | CC Resistance +15, con el mismo alcance |
| Kashin Koji | -25 | ENEMY | CC Resistance +25, con el mismo alcance |
| Kurotsuchi | -20 | ENEMY / SUPPORT | CC Resistance +20, con el mismo alcance |
| Hyūga Neji | -30 | ENEMY | CC Resistance +30, con el mismo alcance |
| Orochimaru (Akatsuki) | -25 | ENEMY | CC Resistance +25, con el mismo alcance |

La equivalencia se calcula en el motor a partir del literal, sin duplicarlo en el JSON. La reducción general suma una vez incluso sin actor enemigo. La restringida solo suma cuando el contexto del oponente cumple el selector; sin ese contexto permanece disponible como evidencia y como criterio restringido. Ninja Builder, Ninja Generator y Formation Builder usan la misma regla. El repositorio todavía no implementa Formation Generator; la regla queda en el motor compartido para esa incorporación.

## Variantes de CC normalizadas

`avoid control`, `control resistance`, `control immunity`, `immunity to CC`, `immune control rate`, `immune to X% control rate` y `immune to enemies' control rate by X%` se asignan a `stat:control_resistance`. El destinatario se obtiene de la construcción de la cláusula, antes de buscar las etiquetas de stats. La cláusula propia de inmunidad es SELF; una coordinación dentro de un aumento a aliados conserva sus naturalezas/roles.

## Nuevas inmunidades categóricas por ninja

| Ninja | Nuevas identidades estructuradas |
|---|---|
| 1-Tail Gaara | mechanic:death_seed, mechanic:fury_reduction, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:wind_bound |
| 4-Tail Roshi | mechanic:freeze, mechanic:imprison |
| 5-tail Han | mechanic:death_seed, mechanic:disable, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:super_dodge, mechanic:weakened_state |
| 6th Mizukage Chojuro | mechanic:death_seed, mechanic:freeze, mechanic:weakened_state |
| 7-tail Fuu | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| 7th hokage & shadow | mechanic:blind, mechanic:death_seed, mechanic:imprison |
| Armored Jiraiya | mechanic:death_seed, mechanic:fury_reduction, mechanic:s_super_dodge, mechanic:super_dodge |
| Awakened Kawaki | mechanic:death_seed, mechanic:freeze, mechanic:fury_reduction, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Awakened Mitsuki | mechanic:charm, mechanic:death_seed, mechanic:fury_reduction, mechanic:weakened_state |
| Baryon Naruto | mechanic:death_seed, mechanic:freeze, mechanic:poisonous_wind, mechanic:wind_bound |
| Boa Hancock | mechanic:death_seed, mechanic:fury_reduction, mechanic:imprison |
| Christmas Mito | mechanic:chaos, mechanic:charm, mechanic:death_seed, mechanic:super_dodge |
| Cursed Tayuya | mechanic:chaos, mechanic:charm, mechanic:seal, mechanic:wind_bound |
| Cyber Naruto | mechanic:blind, mechanic:death_seed, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Daiguren Toshiro | mechanic:charm, mechanic:death_seed, mechanic:fury_reduction |
| Gekko Hayate | mechanic:death_seed, mechanic:disable, mechanic:fury_reduction, mechanic:petrification |
| Hades | mechanic:charm, mechanic:death_seed, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Hashirama-Madara | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:weakened_state |
| Hayate&Yugao | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Hinata (Soccer Star) | mechanic:corrosion, mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:upwind, mechanic:weakened_state |
| Hinata the Last | mechanic:death_seed, mechanic:fury_reduction, mechanic:s_super_dodge, mechanic:super_dodge |
| Hiruko Sasori | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Hokage Candidate Danzo | mechanic:death_seed, mechanic:freeze, mechanic:fury_reduction, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Hotaru | mechanic:chaos, mechanic:charm, mechanic:death_seed |
| Human Path Pain | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Hyakki Sasori | mechanic:charm, mechanic:disable, mechanic:poisonous_wind, mechanic:super_dodge, mechanic:void |
| Hyūga Neji | mechanic:chaos, mechanic:charm, mechanic:death_seed, mechanic:seal |
| Indra&Ashura | mechanic:death_seed, mechanic:disable, mechanic:poisonous_wind, mechanic:weakened_state |
| Jiongu Kakuzu | mechanic:death_seed, mechanic:fury_reduction, mechanic:seal |
| Jugo Sage | mechanic:charm, mechanic:death_seed, mechanic:fury_reduction, mechanic:s_super_dodge, mechanic:seal, mechanic:super_dodge, mechanic:weakened_state |
| Kakashi (Kamui) | mechanic:death_seed, mechanic:fury_reduction, mechanic:imprison, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Karin (Guyver) | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Kashin Koji | mechanic:chaos, mechanic:charm, mechanic:corrosion, mechanic:death_seed, mechanic:weakened_state |
| Kawaki | mechanic:death_seed, mechanic:poisonous_wind, mechanic:weakened_state |
| Kimono Kurenai | mechanic:blind, mechanic:fury_reduction, mechanic:imprison |
| Kurotsuchi | mechanic:chaos, mechanic:charm, mechanic:death_seed |
| Kusanagi Kyo | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Kyūbi Minato | mechanic:death_seed, mechanic:disable, mechanic:fury_reduction, mechanic:s_super_dodge, mechanic:super_dodge |
| Legend Madara | mechanic:death_seed, mechanic:disable, mechanic:s_super_dodge, mechanic:super_dodge |
| Might Gai (Gate of Death) | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Miko Shion | mechanic:chaos, mechanic:death_seed, mechanic:wind_bound |
| Mitarashi Anko | mechanic:death_seed, mechanic:freeze, mechanic:poisonous_wind, mechanic:weakened_state |
| Mitsuki | mechanic:fury_reduction, mechanic:imprison, mechanic:wind_bound |
| Naraka Path Pain | mechanic:blind, mechanic:chaos, mechanic:death_seed |
| Naruto (6-tails mode) | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Orochimaru (Akatsuki) | mechanic:charm, mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:weakened_state |
| Orochimaru from Boruto | mechanic:death_seed, mechanic:poisonous_wind, mechanic:weakened_state, mechanic:wind_bound |
| Pain Animal Path | mechanic:blind, mechanic:chaos, mechanic:charm, mechanic:death_seed |
| Reanimated Deidara | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Reanimated Hanzo | mechanic:death_seed, mechanic:freeze, mechanic:imprison |
| Reanimated Hidan | mechanic:blind, mechanic:death_seed, mechanic:seal |
| Sage Dragon Kabuto | mechanic:blind, mechanic:death_seed, mechanic:imprison |
| Sai (Errant Knight) | mechanic:death_seed, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Sakon Ukon | mechanic:charm, mechanic:death_seed, mechanic:seal |
| Sasuke (Taka) | mechanic:death_seed, mechanic:fury_reduction, mechanic:imprison, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Shikamaru Nara | mechanic:death_seed, mechanic:freeze, mechanic:poisonous_wind, mechanic:weakened_state |
| Shizuka | mechanic:blind, mechanic:chaos |
| Snow Sakura | mechanic:death_seed, mechanic:freeze, mechanic:poisonous_wind |
| Summer Pain | mechanic:charm, mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:weakened_state |
| Susano Itachi&Sasuke | mechanic:chaos, mechanic:charm, mechanic:death_seed, mechanic:seal, mechanic:weakened_state |
| Terumi Mei | mechanic:chaos, mechanic:charm, mechanic:death_seed, mechanic:super_dodge |
| Tsunade-Sakura (Summer) | mechanic:death_seed, mechanic:fury_reduction, mechanic:s_super_dodge, mechanic:sticky_acid, mechanic:super_dodge |
| Uchiha Hikari | mechanic:chaos, mechanic:charm, mechanic:death_seed, mechanic:fury_reduction, mechanic:weakened_state |
| Uchiha Madara (Moon's Eye) | mechanic:charm, mechanic:death_seed, mechanic:fury_reduction, mechanic:imprison |
| Uchiha Mikoto | mechanic:blind, mechanic:charm, mechanic:fury_reduction |
| Uchiha Sarada | mechanic:charm, mechanic:death_seed, mechanic:fury_reduction, mechanic:weakened_state |
| Urashiki Ōtsutsuki | mechanic:chaos, mechanic:charm, mechanic:disable, mechanic:poisonous_wind |
| Utakata | mechanic:death_seed, mechanic:freeze, mechanic:super_dodge, mechanic:wind_bound |
| Uzumaki Boruto | mechanic:death_seed, mechanic:fury_reduction, mechanic:wind_bound |
| Uzumaki Kushina (Summer) | mechanic:chaos, mechanic:charm, mechanic:death_seed, mechanic:poisonous_wind, mechanic:super_dodge, mechanic:weakened_state |
| Uzumaki Menma | mechanic:chaos, mechanic:charm, mechanic:death_seed |
| Uzumaki Naruko | mechanic:chaos, mechanic:charm, mechanic:death_seed |
| Warlord Sakura | mechanic:chaos, mechanic:charm, mechanic:death_seed |
| Warrior Sakura | mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:s_super_dodge, mechanic:super_dodge, mechanic:weakened_state |
| Xmas Temari | mechanic:charm, mechanic:death_seed, mechanic:fury_reduction, mechanic:poisonous_wind, mechanic:weakened_state |
| Yugao Uzuki | mechanic:chaos, mechanic:death_seed, mechanic:freeze |
| Ōtsutsuki Isshiki | mechanic:death_seed, mechanic:disable, mechanic:fury_reduction, mechanic:s_super_dodge, mechanic:super_dodge |

Death Seal se cubre con una regresión sintética; no se ha añadido a un ninja cuyo original no lo enumere. Las identidades categóricas conservan también menciones como Super Dodge/S-Super Dodge cuando el original dice inmunidad: su interpretación ofensiva de bypass sigue separada de recibir el estado protector.

## Pendientes separados para decisión

Los siguientes fragmentos permanecen en la evidencia y en `report.json.semantic_issues`. No se ejecutan como un buff universal. Incluyen familias distintas o textos incompletos: resistencia a penetración, inmunidad porcentual a ataque enemigo, Counter Rate, S.Crit/S.Block Resistance, destinatarios por género/nombre/grupo, destinatario implícito no declarado, Total Damage Received y el ambiguo «control rate and defenses». Las habilidades/eventos de combate continúan documentados y no simulados.

| Ninja | Fragmento pendiente | Fuente completa |
|---|---|---|
| 1-Tail Gaara | and s.crit by 50%. | Increases self attack by 10%, and s.crit by 50%. |
| 4-Tail Roshi | 30% rate penetration damage | Immune to 30% rate penetration damage. |
| Armored Jiraiya | Decreases enemies' counter rate by 30% | Decreases enemies' counter rate by 30%, and aid rate by 40%. |
| Armored Jiraiya | Decreases female enemies' defenses and control resistance by 30%. | Decreases female enemies' defenses and control resistance by 30%. |
| Armored Jiraiya | Increases male allies' attack by 25%. | Increases male allies' attack by 25%. |
| Shizuka | Increases ally female ninjas' attack by 30%. | Increases ally female ninjas' attack by 30%. |
| Shizuka | Decreases enemy male ninjas' avoid injury and defenses by 40%. | Decreases enemy male ninjas' avoid injury and defenses by 40%. |
| Shizuka | Increases ally female ninjas' control rate by 10%. | Awaken Violent Whirlwind: Increases ally female ninjas' control rate by 10%. |
| Uzumaki Naruko | Increases male allies' final damage by 40% | Increases male allies' final damage by 40%, control rate by 30%, and attack by 30%. |
| Uzumaki Naruko | control rate by 30% | Increases male allies' final damage by 40%, control rate by 30%, and attack by 30%. |
| Uzumaki Naruko | and attack by 30%. | Increases male allies' final damage by 40%, control rate by 30%, and attack by 30%. |
| Uzumaki Naruko | Decreases male enemies' defenses by 30% | Decreases male enemies' defenses by 30%, and final damage reduction by 30%. |
| Uzumaki Naruko | and final damage reduction by 30%. | Decreases male enemies' defenses by 30%, and final damage reduction by 30%. |
| Uzumaki Naruko | Decreases female enemies' speed by 5% | Decreases female enemies' speed by 5%, but increases their defenses by 20%. |
| Uzumaki Naruko | but increases their defenses by 20%. | Decreases female enemies' speed by 5%, but increases their defenses by 20%. |
| Uchiha Mikoto | defenses | Immune to 50% control rate and defenses, 150% reflect rate, fury reduction, charm, and blind. |
| Gekko Hayate | defenses | Immune to 50% control rate and defenses, 150% reflect rate, disable, fury reduction, and death seed. |
| Daiguren Toshiro | 10% enemy attack | Immune to 10% enemy attack, 75% control rate, 150% reflect rate, charm, fury reduction, and death seed. |
| Daiguren Toshiro | 40% s.block | Awaken Ice Dragon: Immune to 40% s.block. |
| Hotaru | 10% enemy attack | Immune to 10% enemy attack, 55% control rate, 150% reflect rate, chaos, charm, and death seed. |
| Christmas Mito | 10% enemy attack | Immune to 10% enemy attack, 150% reflect rate, super dodge, chaos, charm, and death seed. |
| Reanimated Hidan | 30% penetration damage | Immune to 30% penetration damage, seal, blind, and death seed. |
| Urashiki Ōtsutsuki | 10% enemy attack | Immune to 10% enemy attack, 55% control rate, 150% reflect rate, chaos, charm, and poisonous wind. |
| Pain Animal Path | 10% enemy attack | Immune to 10% enemy attack, 55% control rate, 150% rate, chaos, charm, and death seed. |
| Pain Animal Path | 150% rate | Immune to 10% enemy attack, 55% control rate, 150% rate, chaos, charm, and death seed. |
| Hyakki Sasori | 10% enemy attack | Immune to 10% enemy attack, 150% reflect rate, super dodge, disable, void, and poisonous wind. |
| Hyakki Sasori | Increases block rate by 30% (can exceed cap). | Increases block rate by 30% (can exceed cap). Immune to charm. |
| Kurotsuchi | Increases assaulters' and supporters' resistance to penetration damage with 30% rate. | Increases assaulters' and supporters' resistance to penetration damage with 30% rate. |
| Kurotsuchi | After being attacked, has a 50% chance to dispel self debuffs, immune to imprison. | After being attacked, has a 50% chance to dispel self debuffs, immune to imprison. |
| Reanimated Hanzo | and penetration damage by 30%. | Increases all allies' speed by 112%, avoid injury by 30%, hp by 30%, and penetration damage by 30%. |
| Snow Sakura | Increases male allies' damage rate by 30%. | Increases male allies' damage rate by 30%. |
| Snow Sakura | immune to super dodge. | Increases all allies' crit damage by 30%, immune to super dodge. |
| Kawaki | Increases avoid injury by 30% and defenses by 40% for Baryon Naruto, Naruko, Daiguren Tōshirō, Yasaka Itachi, Snow Sakura, and Yugao Uzuki. | Increases avoid injury by 30% and defenses by 40% for Baryon Naruto, Naruko, Daiguren Tōshirō, Yasaka Itachi, Snow Sakura, and Yugao Uzuki. |
| Uzumaki Menma | After being attacked, has 30% chance to dispel 2 random allies' debuffs, immune to freeze. | After being attacked, has 30% chance to dispel 2 random allies' debuffs, immune to freeze. |
| Uzumaki Kushina (Summer) | Increases Naruto allies' control resistance by 20%. | Increases Naruto allies' control resistance by 20%. |
| Kyūbi Minato | and s. block resistance by 35%. | Increases all allies' speed by 116%, hp by 30%, attack by 30%, and s. block resistance by 35%. |
| Kyūbi Minato | Increases ally Kushina's damage rate by 30% | Increases ally Kushina's damage rate by 30%, and ally Naruto's defenses by 40%. |
| Kyūbi Minato | and ally Naruto's defenses by 40%. | Increases ally Kushina's damage rate by 30%, and ally Naruto's defenses by 40%. |
| 5-tail Han | Increases Jinchuriki allies' control resistance by 20% | Increases Jinchuriki allies' control resistance by 20% and defenses by 40%. |
| 5-tail Han | defenses by 40%. | Increases Jinchuriki allies' control resistance by 20% and defenses by 40%. |
| Indra&Ashura | Decreases ally (assaulter) Hashirama & Madara's avoid injury by 10% | Decreases ally (assaulter) Hashirama & Madara's avoid injury by 10%, and increases ally (vanguard) 7th Hokage & Final Sasuke's damage rate by 30%. |
| Indra&Ashura | and increases ally (vanguard) 7th Hokage & Final Sasuke's damage rate by 30%. | Decreases ally (assaulter) Hashirama & Madara's avoid injury by 10%, and increases ally (vanguard) 7th Hokage & Final Sasuke's damage rate by 30%. |
| Susano Itachi&Sasuke | penetration damage by 10% | Immune to enemies' control rate by 30%, penetration damage by 10%, chaos, charm, seal, death seed, and weakened state. |
| Kashin Koji | 12% enemy attack | Immune to 12% enemy attack. |
| Legend Madara | and resistance to penetration by 20%. | Increases all allies' speed by 118%, hp by 30%, attack by 30%, damage rate by 35%, ignore defense by 35%, and resistance to penetration by 20%. |
| Awakened Mitsuki | 20% penetration damage | Immune to 30% control rate, 20% penetration damage, fury reduction, charm, weakened state, and death seed. |
| Awakened Kawaki | Increases ally Awakened Mitsuki's control resistance by 10% | Increases ally Awakened Mitsuki's control resistance by 10%, but decreases his damage rate by 20%. |
| Awakened Kawaki | but decreases his damage rate by 20%. | Increases ally Awakened Mitsuki's control resistance by 10%, but decreases his damage rate by 20%. |
| Kakashi (Kamui) | 10% enemy attack | Immune to 10% enemy attack, 55% control rate, 150% reflect rate, super dodge, s-super dodge, death seed, fury reduction, imprison, and weakened state. |
| Hinata (Soccer Star) | Increases self total damage received by 50%. | Increases self total damage received by 50%. |

## Diff completo para revisión

El JSON adjunto contiene todas las acciones añadidas, retiradas y cambios de destinatario, con la fuente literal. Las retiradas incluyen Chakra falso, identidades erróneas sustituidas y acciones antiguas que habían universalizado destinatarios no representables o asignado porcentajes a atributos sin coeficiente propio. Los IDs de efectos derivados cambian al cambiar su semántica; los IDs de ninja y sus atributos de tarjeta se conservan.

## Pruebas y reproducción

```powershell
python -B -m unittest discover -s tools -p "test_*.py"
cargo test --workspace --no-fail-fast -j 1
npm test -- --configLoader runner
npx tsc -p frontend/tsconfig.json
npx vite build --config frontend/vite.config.ts --configLoader runner
python -B tools/intake_pipeline.py --intake C:/Users/Alex/Documents/UnlimitedNinjaIntake --output data/intake/package --version 2026.10.05-ninja-semantics
python -B tools/audit_ninja_semantics.py --before target/ninja-audit-before --after data/intake/package --output docs/reports/2026-10-05-correccion-semantica-ninjas
```

Las regresiones del motor incluyen todos los despertares disponibles de los 81 ninjas con las seis naturalezas, CC literal y derivada, enemigos reales, Nature NONE, formación por destinatario, generador, filtros e inmunidades, y suma de shields. Las regresiones de Python cubren las traducciones y construcciones gramaticales confirmadas.

## Validación de esta entrega

- Rust: 688 pruebas aprobadas, 15 pruebas ignoradas de medición ya existentes.
- Frontend: 438 pruebas aprobadas; las 46 pruebas relacionadas con el paquete final también pasan tras regenerar.
- Python: 70 pruebas aprobadas, incluidos ejemplos reales del catálogo y regresiones del parser.
- Clippy con `-D warnings`, rustfmt, TypeScript, Prettier y build de producción del frontend: correctos.
- Validación normal del paquete: 185 definiciones y 1075 assets. La regeneración repetida mantiene el mismo manifiesto de integridad byte por byte.
- Instalación mediante el API normal sobre una copia aislada del catálogo: sin conflictos, 81 ninjas y 185 definiciones. Repetirla no añade ni modifica nada y conserva exactamente los bytes de SQLite.
- No se han actualizado los perfiles de la aplicación ni reiniciado su instancia abierta. Esta entrega contiene las fuentes corregidas y el paquete regenerado.
