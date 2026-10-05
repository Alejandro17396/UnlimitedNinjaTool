# Segunda tanda: reauditoría de los 50 fragmentos — 5 de octubre de 2026

**44/50 resueltos; 6 pendientes.** Los efectos con listas pendientes están estructurados, pero sus destinatarios no se amplían por suposición. El parser solo conserva un fragmento numérico indeterminado: `150% rate`.

Regeneración normal de **81 ninjas / 185 definiciones**. Perfiles reales e instancia abierta intactos. Las cifras de acciones abarcan habilidades y despertares; no equivalen a buffs simultáneos de una build.

## Clasificación de la tanda

| Clasificación | Fragmentos |
| --- | --- |
| pendiente de IDs/membresía | 5 |
| pendiente por texto insuficiente | 1 |
| resuelto automáticamente | 39 |
| resuelto mediante lista curada | 5 |

## Los 50, uno por uno

| Nº | Ninja | Fragmento original | Resultado | Acciones verificadas y alcance |
| --- | --- | --- | --- | --- |
| 1 | 1-Tail Gaara | and s.crit by 50%. | resuelto automáticamente | stat:s_crit +50% → SELF / ALL |
| 2 | 4-Tail Roshi | 30% rate penetration damage | resuelto automáticamente | stat:penetration_damage_resistance +30% → SELF / ALL |
| 3 | Armored Jiraiya | Decreases enemies' counter rate by 30% | resuelto automáticamente | stat:counter_rate -30% → ENEMY / ALL |
| 4 | Armored Jiraiya | Decreases female enemies' defenses and control resistance by 30%. | resuelto automáticamente | stat:physical_defense -30% → ENEMY / FEMALE / ALL; stat:strategy_defense -30% → ENEMY / FEMALE / ALL; stat:control_resistance -30% → ENEMY / FEMALE / ALL |
| 5 | Armored Jiraiya | Increases male allies' attack by 25%. | resuelto automáticamente | stat:attack +25% → ALLY / MALE / incluye SELF si cumple selector / ALL |
| 6 | Shizuka | Increases ally female ninjas' attack by 30%. | resuelto automáticamente | stat:attack +30% → ALLY / FEMALE / incluye SELF si cumple selector / ALL |
| 7 | Shizuka | Decreases enemy male ninjas' avoid injury and defenses by 40%. | resuelto automáticamente | stat:avoid_injury -40% → ENEMY / MALE / ALL; stat:physical_defense -40% → ENEMY / MALE / ALL; stat:strategy_defense -40% → ENEMY / MALE / ALL |
| 8 | Shizuka | Increases ally female ninjas' control rate by 10%. | resuelto automáticamente | stat:control_rate +10% → ALLY / FEMALE / incluye SELF si cumple selector / ALL |
| 9 | Uzumaki Naruko | Increases male allies' final damage by 40% | resuelto automáticamente | stat:final_damage +40% → ALLY / MALE / incluye SELF si cumple selector / ALL |
| 10 | Uzumaki Naruko | control rate by 30% | resuelto automáticamente | stat:control_rate +30% → ALLY / MALE / incluye SELF si cumple selector / ALL |
| 11 | Uzumaki Naruko | and attack by 30%. | resuelto automáticamente | stat:attack +30% → ALLY / MALE / incluye SELF si cumple selector / ALL |
| 12 | Uzumaki Naruko | Decreases male enemies' defenses by 30% | resuelto automáticamente | stat:physical_defense -30% → ENEMY / MALE / ALL; stat:strategy_defense -30% → ENEMY / MALE / ALL |
| 13 | Uzumaki Naruko | and final damage reduction by 30%. | resuelto automáticamente | stat:final_damage_reduction -30% → ENEMY / MALE / ALL |
| 14 | Uzumaki Naruko | Decreases female enemies' speed by 5% | resuelto automáticamente | stat:speed -5% → ENEMY / FEMALE / ALL |
| 15 | Uzumaki Naruko | but increases their defenses by 20%. | resuelto automáticamente | stat:physical_defense +20% → ENEMY / FEMALE / ALL; stat:strategy_defense +20% → ENEMY / FEMALE / ALL |
| 16 | Uchiha Mikoto | defenses | resuelto automáticamente | stat:ignore_defense +50% → SELF / ALL |
| 17 | Gekko Hayate | defenses | resuelto automáticamente | stat:ignore_defense +50% → SELF / ALL |
| 18 | Daiguren Toshiro | 10% enemy attack | resuelto automáticamente | stat:weaken_enemy_attack +10% → SELF / ALL |
| 19 | Daiguren Toshiro | 40% s.block | resuelto automáticamente | stat:s_block_resistance +40% → SELF / ALL |
| 20 | Hotaru | 10% enemy attack | resuelto automáticamente | stat:weaken_enemy_attack +10% → SELF / ALL |
| 21 | Christmas Mito | 10% enemy attack | resuelto automáticamente | stat:weaken_enemy_attack +10% → SELF / ALL |
| 22 | Reanimated Hidan | 30% penetration damage | resuelto automáticamente | stat:penetration_damage_resistance +30% → SELF / ALL |
| 23 | Urashiki Ōtsutsuki | 10% enemy attack | resuelto automáticamente | stat:weaken_enemy_attack +10% → SELF / ALL |
| 24 | Pain Animal Path | 10% enemy attack | resuelto automáticamente | stat:weaken_enemy_attack +10% → SELF / ALL |
| 25 | Pain Animal Path | 150% rate | pendiente por texto insuficiente | 150% rate no identifica la estadística; no se presume Reflect Resistance. |
| 26 | Hyakki Sasori | 10% enemy attack | resuelto automáticamente | stat:weaken_enemy_attack +10% → SELF / ALL |
| 27 | Hyakki Sasori | Increases block rate by 30% (can exceed cap). | resuelto automáticamente | stat:block_rate +30% → SELF / ALL |
| 28 | Kurotsuchi | Increases assaulters' and supporters' resistance to penetration damage with 30% rate. | resuelto automáticamente | stat:penetration_damage_resistance +30% → ALLY / SUPPORT / ASSAULTER / incluye SELF si cumple selector / ALL |
| 29 | Kurotsuchi | After being attacked, has a 50% chance to dispel self debuffs, immune to imprison. | resuelto automáticamente | mechanic:imprison → SELF / ALL |
| 30 | Reanimated Hanzo | and penetration damage by 30%. | resuelto automáticamente | stat:penetration_damage +30% → ALLY / incluye SELF si cumple selector / ALL |
| 31 | Snow Sakura | Increases male allies' damage rate by 30%. | resuelto automáticamente | stat:damage_rate +30% → ALLY / MALE / incluye SELF si cumple selector / ALL |
| 32 | Snow Sakura | immune to super dodge. | resuelto automáticamente | mechanic:super_dodge → SELF / ALL |
| 33 | Kawaki | Increases avoid injury by 30% and defenses by 40% for Baryon Naruto, Naruko, Daiguren Tōshirō, Yasaka Itachi, Snow Sakura, and Yugao Uzuki. | pendiente de IDs/membresía | stat:avoid_injury +30% → ALLY / group:ninja:kawaki_named_allies / incluye SELF si cumple selector / ALL; stat:physical_defense +40% → ALLY / group:ninja:kawaki_named_allies / incluye SELF si cumple selector / ALL; stat:strategy_defense +40% → ALLY / group:ninja:kawaki_named_allies / incluye SELF si cumple selector / ALL |
| 34 | Uzumaki Menma | After being attacked, has 30% chance to dispel 2 random allies' debuffs, immune to freeze. | resuelto automáticamente | mechanic:freeze → SELF / ALL |
| 35 | Uzumaki Kushina (Summer) | Increases Naruto allies' control resistance by 20%. | pendiente de IDs/membresía | stat:control_resistance +20% → ALLY / group:ninja:naruto / incluye SELF si cumple selector / ALL |
| 36 | Kyūbi Minato | and s. block resistance by 35%. | resuelto automáticamente | stat:s_block_resistance +35% → ALLY / incluye SELF si cumple selector / ALL |
| 37 | Kyūbi Minato | Increases ally Kushina's damage rate by 30% | pendiente de IDs/membresía | stat:damage_rate +30% → ALLY / group:ninja:kushina / incluye SELF si cumple selector / ALL |
| 38 | Kyūbi Minato | and ally Naruto's defenses by 40%. | pendiente de IDs/membresía | stat:physical_defense +40% → ALLY / group:ninja:naruto / incluye SELF si cumple selector / ALL; stat:strategy_defense +40% → ALLY / group:ninja:naruto / incluye SELF si cumple selector / ALL |
| 39 | 5-tail Han | Increases Jinchuriki allies' control resistance by 20% | resuelto mediante lista curada | stat:control_resistance +20% → ALLY / group:ninja:jinchuriki_legacy / incluye SELF si cumple selector / ALL |
| 40 | 5-tail Han | defenses by 40%. | resuelto mediante lista curada | stat:physical_defense +40% → ALLY / group:ninja:jinchuriki_legacy / incluye SELF si cumple selector / ALL; stat:strategy_defense +40% → ALLY / group:ninja:jinchuriki_legacy / incluye SELF si cumple selector / ALL |
| 41 | Indra&Ashura | Decreases ally (assaulter) Hashirama & Madara's avoid injury by 10% | resuelto mediante lista curada | stat:avoid_injury -10% → ALLY / ASSAULTER / group:ninja:hashirama_madara / incluye SELF si cumple selector / ALL |
| 42 | Indra&Ashura | and increases ally (vanguard) 7th Hokage & Final Sasuke's damage rate by 30%. | pendiente de IDs/membresía | stat:damage_rate +30% → ALLY / VANGUARD / group:ninja:seventh_hokage_final_sasuke / incluye SELF si cumple selector / ALL |
| 43 | Susano Itachi&Sasuke | penetration damage by 10% | resuelto automáticamente | stat:penetration_damage_resistance +10% → SELF / ALL |
| 44 | Kashin Koji | 12% enemy attack | resuelto automáticamente | stat:weaken_enemy_attack +12% → SELF / ALL |
| 45 | Legend Madara | and resistance to penetration by 20%. | resuelto automáticamente | stat:penetration_damage_resistance +20% → ALLY / incluye SELF si cumple selector / ALL |
| 46 | Awakened Mitsuki | 20% penetration damage | resuelto automáticamente | stat:penetration_damage_resistance +20% → SELF / ALL |
| 47 | Awakened Kawaki | Increases ally Awakened Mitsuki's control resistance by 10% | resuelto mediante lista curada | stat:control_resistance +10% → ALLY / group:ninja:awakened_mitsuki / incluye SELF si cumple selector / ALL |
| 48 | Awakened Kawaki | but decreases his damage rate by 20%. | resuelto mediante lista curada | stat:damage_rate -20% → ALLY / group:ninja:awakened_mitsuki / incluye SELF si cumple selector / ALL |
| 49 | Kakashi (Kamui) | 10% enemy attack | resuelto automáticamente | stat:weaken_enemy_attack +10% → SELF / ALL |
| 50 | Hinata (Soccer Star) | Increases self total damage received by 50%. | resuelto automáticamente | stat:final_damage_reduction -50% → SELF / ALL |

## Pendientes concretos

- **#25 Pain Animal Path**: 150% rate no identifica la estadística; no se presume Reflect Resistance.
> Immune to 10% enemy attack, 55% control rate, 150% rate, chaos, charm, and death seed.

- **#33 Kawaki**: Yasaka Itachi no figura en los 81 ninjas; la lista conserva sus cinco miembros inequívocos.
> Increases avoid injury by 30% and defenses by 40% for Baryon Naruto, Naruko, Daiguren Tōshirō, Yasaka Itachi, Snow Sakura, and Yugao Uzuki.

- **#35 Uzumaki Kushina (Summer)**: Falta confirmar qué versiones de Naruto cuenta el juego.
> Increases Naruto allies' control resistance by 20%.

- **#37 Kyūbi Minato**: Falta confirmar qué versiones de Kushina cuenta el juego.
> Increases ally Kushina's damage rate by 30%, and ally Naruto's defenses by 40%.

- **#38 Kyūbi Minato**: Falta confirmar qué versiones de Naruto cuenta el juego.
> Increases ally Kushina's damage rate by 30%, and ally Naruto's defenses by 40%.

- **#42 Indra&Ashura**: Falta confirmar si 7th Hokage & Final Sasuke corresponde a 7th hokage & shadow.
> Decreases ally (assaulter) Hashirama & Madara's avoid injury by 10%, and increases ally (vanguard) 7th Hokage & Final Sasuke's damage rate by 30%.

## Registro de stats y fórmulas confirmadas

Nuevas identidades: `penetration_damage`, `penetration_damage_resistance`, `s_crit`, `s_crit_resistance`, `s_block_resistance`, `counter_rate`. `s_block` ya existía por Equipment: se incorpora al registro de origen conservando el ID y su etiqueta S.Block. `s_block_damage_resistance` sigue separada, pendiente de la decisión indicada para Miko Shion.

Se reutilizan `weaken_enemy_attack` (inmunidad defensiva propia frente a Enemy Attack), `aid_rate`, `ignore_defense` y `final_damage_reduction`. `Attack Reduction Resistance` permanece distinta; Sasuke Taka conserva +10 en esa stat.

- Enemy Attack contra el portador: `Attack × (1 − inmunidad/100)`. No altera el Attack almacenado del enemigo ni concede la protección a los demás aliados.
- Penetration/Pierce: daño inmediato basado en Attack efectivo; `Attack × coeficiente/100 × (1 − resistencia/100)`. 50% con resistencia 20% resulta 40%. Defensas ordinarias no participan; Attack Reduction sí afecta al Attack de referencia.
- DoT comparte la dependencia de Attack, pero se programa al inicio del turno afectado. Su identidad sigue separada.
- Crit efectivo: `max(0, Crit − Counter)`; cap ordinario 90 en ambos salvo permiso explícito de superar cap.
- Aid activado: 100 → 50, repartidos 25 al objetivo y 25 al aliado de mayor HP absoluto. Puede asistirse a sí mismo. No se inventa el desempate por HP: el motor devuelve el empate como caso sin regla confirmada.
- `Total Damage Received +50` de Hinata Soccer Star: penalización propia `Final Damage Reduction −50` puntos.

Estas fórmulas tienen primitivas y regresiones en el motor. El registro `combat_rules` y los perfiles de estados son consultables de forma estructurada. La aplicación conserva su motor estático: no se ha construido un simulador de turnos, RNG o combate completo. Eventos y habilidades quedan estructurados y excluidos de los totales permanentes.

## Acciones numéricas añadidas

| Stat | Acciones nuevas | Ninjas |
| --- | --- | --- |
| stat:aid_rate | 5 | 1-Tail Gaara, 7th hokage & shadow, Boa Hancock, Mitsuki, Uzumaki Boruto |
| stat:attack | 4 | Armored Jiraiya, Mitsuki, Shizuka, Uzumaki Naruko |
| stat:avoid_injury | 4 | 1-Tail Gaara, Indra&Ashura, Kawaki, Shizuka |
| stat:block_rate | 1 | Hyakki Sasori |
| stat:control_rate | 2 | Shizuka, Uzumaki Naruko |
| stat:control_resistance | 4 | 5-tail Han, Armored Jiraiya, Awakened Kawaki, Uzumaki Kushina (Summer) |
| stat:counter_rate | 2 | Armored Jiraiya, Hyakki Sasori |
| stat:crit_rate | 1 | Uzumaki Naruko |
| stat:damage_rate | 6 | Awakened Kawaki, Indra&Ashura, Kyūbi Minato, Snow Sakura, Uzumaki Naruko |
| stat:final_damage | 1 | Uzumaki Naruko |
| stat:final_damage_reduction | 2 | Hinata (Soccer Star), Uzumaki Naruko |
| stat:healing_rate | 1 | Hyakki Sasori |
| stat:ignore_defense | 2 | Gekko Hayate, Uchiha Mikoto |
| stat:penetration_damage | 1 | Reanimated Hanzo |
| stat:penetration_damage_resistance | 6 | 4-Tail Roshi, Awakened Mitsuki, Kurotsuchi, Legend Madara, Reanimated Hidan, Susano Itachi&Sasuke |
| stat:physical_defense | 10 | 5-tail Han, 7th hokage & shadow, Armored Jiraiya, Boa Hancock, Kawaki, Kyūbi Minato, Shizuka, Uzumaki Naruko |
| stat:s_block | 1 | Sai (Errant Knight) |
| stat:s_block_resistance | 2 | Daiguren Toshiro, Kyūbi Minato |
| stat:s_crit | 3 | 1-Tail Gaara, Hiruko Sasori, Hokage Candidate Danzo |
| stat:speed | 1 | Uzumaki Naruko |
| stat:strategy_defense | 10 | 5-tail Han, 7th hokage & shadow, Armored Jiraiya, Boa Hancock, Kawaki, Kyūbi Minato, Shizuka, Uzumaki Naruko |
| stat:weaken_enemy_attack | 8 | Christmas Mito, Daiguren Toshiro, Hotaru, Hyakki Sasori, Kakashi (Kamui), Kashin Koji, Pain Animal Path, Urashiki Ōtsutsuki |

## Grupos curados y membresía exacta

El runtime recibe IDs de grupo y membresía estructurada del ninja. Los alias se usan únicamente en importación. Una lista vacía selecciona cero ninjas; nunca se interpreta como buff universal.

| Grupo | Estado | Miembros exactos | Pendiente |
| --- | --- | --- | --- |
| group:ninja:jinchuriki_legacy | CONFIRMED | 1-Tail Gaara — `ninja:source_1351924604968501370`<br>4-Tail Roshi — `ninja:source_1351930912606261249`<br>5-tail Han — `ninja:source_1351940010458218598`<br>Utakata — `ninja:source_1351946999146217552`<br>Kyūbi Minato — `ninja:source_1351949231635693700` |  |
| group:ninja:awakened_mitsuki | CONFIRMED | Awakened Mitsuki — `ninja:source_1373338905251938404` |  |
| group:ninja:hashirama_madara | CONFIRMED | Hashirama-Madara — `ninja:source_1351943486869344297` |  |
| group:ninja:naruto | PENDING_REVIEW | Ninguno | Which Naruto versions? |
| group:ninja:kushina | PENDING_REVIEW | Ninguno | Which Kushina versions? |
| group:ninja:seventh_hokage_final_sasuke | PENDING_REVIEW | Ninguno | Confirm whether 7th hokage & shadow is the referenced double ninja |
| group:ninja:kawaki_named_allies | PARTIAL | Baryon Naruto — `ninja:source_1351947392764743731`<br>Uzumaki Naruko — `ninja:source_1351933968085418096`<br>Daiguren Toshiro — `ninja:source_1351936227234025584`<br>Snow Sakura — `ninja:source_1351947548633333840`<br>Yugao Uzuki — `ninja:source_1351935068695826466` | Yasaka Itachi is absent from the 81-ninja catalogue |
| group:ninja:named_source_1351947392764743731 | CONFIRMED | Baryon Naruto — `ninja:source_1351947392764743731` |  |
| group:ninja:named_source_1351933968085418096 | CONFIRMED | Uzumaki Naruko — `ninja:source_1351933968085418096` |  |
| group:ninja:named_source_1351936227234025584 | CONFIRMED | Daiguren Toshiro — `ninja:source_1351936227234025584` |  |
| group:ninja:named_source_1351947548633333840 | CONFIRMED | Snow Sakura — `ninja:source_1351947548633333840` |  |
| group:ninja:named_source_1351935068695826466 | CONFIRMED | Yugao Uzuki — `ninja:source_1351935068695826466` |  |

Jinchuriki tiene únicamente los cinco IDs confirmados. Fuu y Naruto 6-tails no son miembros. Kawaki mantiene los cinco nombres presentes y deja Yasaka Itachi documentado sin inventar un ID. Las referencias exactas a Awakened Mitsuki y Hashirama-Madara usan listas, también cuando solo tienen un miembro.

## Género y destinatarios

Se registra género por ID en la fuente editorial de conversión y en las definiciones. 80 clasificaciones están explicitadas; Hayate&Yugao permanece sin clasificación. Son datos curados visibles en la tabla siguiente, no deducciones por nombre durante runtime. Builds y generadores usan el mismo Actor y selector. Los filtros avanzados ofrecen alcances MALE/FEMALE separados de ALL ALLIES. El contexto de oponente también admite género para equivalencias defensivas futuras.

| Género | IDs |
| --- | --- |
| MALE | Natsu Dragneel — `ninja:natsu_dragneel`<br>Otsutsuki Jigen — `ninja:otsutsuki_jigen`<br>Shodai Hokage — `ninja:shodai_hokage`<br>Naraka Path Pain — `ninja:source_1351924134757535806`<br>1-Tail Gaara — `ninja:source_1351924604968501370`<br>4-Tail Roshi — `ninja:source_1351930912606261249`<br>Sage Dragon Kabuto — `ninja:source_1351931160669720666`<br>Jugo Sage — `ninja:source_1351931641114656798`<br>Armored Jiraiya — `ninja:source_1351932391379439738`<br>Mitsuki — `ninja:source_1351932901050159244`<br>7th hokage & shadow — `ninja:source_1351933791827922944`<br>Gekko Hayate — `ninja:source_1351935266020917358`<br>Sakon Ukon — `ninja:source_1351935529788379219`<br>Jiongu Kakuzu — `ninja:source_1351935954864046214`<br>Daiguren Toshiro — `ninja:source_1351936227234025584`<br>Reanimated Hidan — `ninja:source_1351937905966448660`<br>Urashiki Ōtsutsuki — `ninja:source_1351938243528232992`<br>Pain Animal Path — `ninja:source_1351939089397710938`<br>Reanimated Hanzo — `ninja:source_1351939429043798128`<br>Uzumaki Boruto — `ninja:source_1351939668798734396`<br>5-tail Han — `ninja:source_1351940010458218598`<br>Kashin Koji — `ninja:source_1351940546137948191`<br>6th Mizukage Chojuro — `ninja:source_1351941695708594207`<br>Hades — `ninja:source_1351941918854090752`<br>Kawaki — `ninja:source_1351942057715044382`<br>Cyber Naruto — `ninja:source_1351942793500819516`<br>Hashirama-Madara — `ninja:source_1351943486869344297`<br>Human Path Pain — `ninja:source_1351944401437462682`<br>Reanimated Deidara — `ninja:source_1351944766249500713`<br>Kusanagi Kyo — `ninja:source_1351945358875557960`<br>Hyakki Sasori — `ninja:source_1351946562183364729`<br>Utakata — `ninja:source_1351946999146217552`<br>Baryon Naruto — `ninja:source_1351947392764743731`<br>Hyūga Neji — `ninja:source_1351947773494296671`<br>Uzumaki Menma — `ninja:source_1351948016864722954`<br>Summer Pain — `ninja:source_1351948300554735719`<br>Kyūbi Minato — `ninja:source_1351949231635693700`<br>Orochimaru from Boruto — `ninja:source_1351950523980316724`<br>Ōtsutsuki Isshiki — `ninja:source_1351951647026319371`<br>Indra&Ashura — `ninja:source_1351952318282731550`<br>Susano Itachi&Sasuke — `ninja:source_1351953128878112869`<br>Legend Madara — `ninja:source_1363867265832980490`<br>Awakened Mitsuki — `ninja:source_1373338905251938404`<br>Hiruko Sasori — `ninja:source_1383018124906860677`<br>Hokage Candidate Danzo — `ninja:source_1394654274012840076`<br>Sai (Errant Knight) — `ninja:source_1407337625219764324`<br>Awakened Kawaki — `ninja:source_1428447856230006797`<br>Shikamaru Nara — `ninja:source_1459202198096580812`<br>Might Gai (Gate of Death) — `ninja:source_1469306520519970848`<br>Uchiha Madara (Moon's Eye) — `ninja:source_1481677300767658074`<br>Kakashi (Kamui) — `ninja:source_1494300025134518292`<br>Naruto (6-tails mode) — `ninja:source_1503359563213050017`<br>Orochimaru (Akatsuki) — `ninja:source_1535242673688944792`<br>Sasuke (Taka) — `ninja:source_1546481101789208637` |
| FEMALE | Kamado Nezuko — `ninja:kamado_nezuko`<br>Cursed Tayuya — `ninja:source_1351925123506241647`<br>Boa Hancock — `ninja:source_1351931845633245286`<br>Miko Shion — `ninja:source_1351932159199547463`<br>Shizuka — `ninja:source_1351932709391437925`<br>Kimono Kurenai — `ninja:source_1351933290550136873`<br>Uzumaki Naruko — `ninja:source_1351933968085418096`<br>Uchiha Mikoto — `ninja:source_1351934881961082971`<br>Yugao Uzuki — `ninja:source_1351935068695826466`<br>Hotaru — `ninja:source_1351936885945012224`<br>Christmas Mito — `ninja:source_1351937620304728124`<br>Warrior Sakura — `ninja:source_1351940289958383636`<br>Warlord Sakura — `ninja:source_1351940933733715979`<br>Uzumaki Kushina (Summer) — `ninja:source_1351943094152597567`<br>7-tail Fuu — `ninja:source_1351945792109412412`<br>Kurotsuchi — `ninja:source_1351946726608736328`<br>Terumi Mei — `ninja:source_1351947244949078026`<br>Snow Sakura — `ninja:source_1351947548633333840`<br>Uchiha Hikari — `ninja:source_1351950795557568573`<br>Hinata the Last — `ninja:source_1351952803161047125`<br>Mitarashi Anko — `ninja:source_1351953362115100805`<br>Uchiha Sarada — `ninja:source_1351953526049472674`<br>Karin (Guyver) — `ninja:source_1416489052500136048`<br>Xmas Temari — `ninja:source_1450502498853851228`<br>Hinata (Soccer Star) — `ninja:source_1514521991972126761`<br>Tsunade-Sakura (Summer) — `ninja:source_1526990927174832210` |
| Sin clasificar | Hayate&Yugao — `ninja:source_1351945614606205018` |

| Ninja | Habilidad/etapa | Alcance | Acciones | Duración |
| --- | --- | --- | --- | --- |
| Armored Jiraiya | /skills/0/effects/0 | ENEMY / FEMALE / ALL | {"basis": "PRIMARY_ATTACK", "coefficient": 45.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | {"type": "INSTANT"} |
| Armored Jiraiya | /talent_awakenings/0/operations/0/effects/0 | ENEMY / FEMALE / ALL | stat:physical_defense -30%; stat:strategy_defense -30%; stat:control_resistance -30% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Armored Jiraiya | /talent_awakenings/0/operations/0/effects/1 | ALLY / MALE / incluye SELF si cumple selector / ALL | stat:attack +25% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Shizuka | /talent/effects/9 | ALLY / FEMALE / incluye SELF si cumple selector / ALL | stat:attack +30% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Shizuka | /talent/effects/10 | ENEMY / MALE / ALL | stat:avoid_injury -40%; stat:physical_defense -40%; stat:strategy_defense -40% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Shizuka | /talent_awakenings/0/operations/0/effects/0 | ALLY / FEMALE / incluye SELF si cumple selector / ALL | stat:control_rate +10% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Uzumaki Naruko | /talent/effects/5 | ALLY / MALE / incluye SELF si cumple selector / ALL | stat:final_damage +40% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Uzumaki Naruko | /talent/effects/6 | ALLY / MALE / incluye SELF si cumple selector / ALL | stat:control_rate +30% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Uzumaki Naruko | /talent/effects/7 | ALLY / MALE / incluye SELF si cumple selector / ALL | stat:attack +30% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Uzumaki Naruko | /talent/effects/8 | ENEMY / MALE / ALL | stat:physical_defense -30%; stat:strategy_defense -30% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Uzumaki Naruko | /talent/effects/9 | ENEMY / MALE / ALL | stat:final_damage_reduction -30% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Uzumaki Naruko | /talent/effects/10 | ENEMY / FEMALE / ALL | stat:speed -5% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Uzumaki Naruko | /talent/effects/11 | ENEMY / FEMALE / ALL | stat:physical_defense +20%; stat:strategy_defense +20% | {"type": "WHILE_SOURCE_ACTIVE"} |
| Uzumaki Naruko | /skills/0/effects/0 | ALLY / MALE / incluye SELF si cumple selector / ALL | stat:damage_rate +30% | {"duration_rounds": 2, "type": "TIMED"} |
| Uzumaki Naruko | /skills/0/effects/1 | ALLY / MALE / incluye SELF si cumple selector / ALL | stat:crit_rate +50% | {"duration_rounds": 2, "type": "TIMED"} |
| Uzumaki Naruko | /skills/0/effects/2 | ENEMY / MALE / ALL | stat:physical_defense -30%; stat:strategy_defense -30% | {"duration_rounds": 2, "type": "TIMED"} |
| Uzumaki Naruko | /skills/0/effects/3 | ENEMY / MALE / ALL | stat:damage_rate -40% | {"duration_rounds": 2, "type": "TIMED"} |
| Daiguren Toshiro | /skills/0/effects/0 | ENEMY / MALE / ALL | {"basis": "PRIMARY_ATTACK", "coefficient": 60.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | {"type": "INSTANT"} |
| Snow Sakura | /talent/effects/7 | ALLY / MALE / incluye SELF si cumple selector / ALL | stat:damage_rate +30% | {"type": "WHILE_SOURCE_ACTIVE"} |

## Eventos separados de inmunidades permanentes

| Ninja | Evento | Chance | Destinatario | Inmunidad permanente |
| --- | --- | --- | --- | --- |
| Kurotsuchi | ON_BEING_ATTACKED | 50.0 | SELF / ALL | Imprison |
| Uzumaki Menma | ON_BEING_ATTACKED | 30.0 | ALLY / incluye SELF si cumple selector / RANDOM / 2 | Freeze |

Ambas inmunidades permanecen SELF/ALWAYS, sin chance y sin conversión a CC +100. Menma limpia dos aliados aleatorios al activarse el evento. Inmunidad a Super Dodge/S-Super Dodge es bypass ofensivo; tener el estado defensivo permanece una aplicación de estado distinta. Snow Sakura recupera el bypass propio después de la coma del buff de Crit Damage aliado. El barrido recupera además el evento de Boruto: tras ser atacado, Aid Rate −90 a todos los aliados, con duración UNSPECIFIED porque la fuente no la indica. Shodai Hokage ya tenía estructurado su evento Aid Rate −100 y conserva su representación.

## Todos los casos estructurados de las familias confirmadas

### Penetration Damage/Resistance

| Ninja | Etapa | Acción | Destinatario | Trigger | Fuente original |
| --- | --- | --- | --- | --- | --- |
| Otsutsuki Jigen | /normal_attack/effects/1 | {"basis": "PRIMARY_ATTACK", "coefficient": 80, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / ALL | ON_NORMAL_ATTACK | Seed: consultar original_text de la sección |
| 4-Tail Roshi | /talent_awakenings/1/operations/0/effects/0 | stat:penetration_damage_resistance +30% | SELF / ALL | ALWAYS | Immune to 30% rate penetration damage. |
| Armored Jiraiya | /skills/0/effects/0 | {"basis": "PRIMARY_ATTACK", "coefficient": 45.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / FEMALE / ALL | ON_SKILL | Deals 45% penetration damage to enemy female ninjas. |
| Mitsuki | /talent_awakenings/0/operations/0/effects/0 | {"basis": "PRIMARY_ATTACK", "coefficient": 100.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / RANDOM / 1 | ON_DEATH | Upon death, deals 100% penetration damage to 1 random enemy. |
| 7th hokage & shadow | /skills/0/effects/0 | {"basis": "PRIMARY_ATTACK", "coefficient": 50.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / ALL | ON_SKILL | 70% chance to deal 50% penetration damage to enemies. |
| Uchiha Mikoto | /skills/0/effects/0 | {"basis": "PHYSICAL_ATTACK", "coefficient": 70.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / ALL | ON_SKILL | Deals 70% physical penetration damage. |
| Daiguren Toshiro | /skills/0/effects/0 | {"basis": "PRIMARY_ATTACK", "coefficient": 60.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / MALE / ALL | ON_SKILL | Deals 60% penetration damage to male enemies. |
| Reanimated Hidan | /talent/effects/13 | stat:penetration_damage_resistance +30% | SELF / ALL | ALWAYS | Immune to 30% penetration damage, seal, blind, and death seed. |
| Pain Animal Path | /skills/0/effects/0 | {"basis": "PHYSICAL_ATTACK", "coefficient": 100.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / FIRE / ALL | ON_SKILL | Fire chakra enemies are dealt 100% rate physical penetration damage, and enter 120% rate incinerate, wind bound, and decreased control resistance by 30% for 2 rounds. |
| Pain Animal Path | /skills/0/effects/1 | {"basis": "STRATEGY_ATTACK", "coefficient": 100.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / WIND / ALL | ON_SKILL | Wind chakra enemies are dealt 100% rate strategy penetration damage, and enter freeze, weakened state, and decreased control rate by 30% for 2 rounds. |
| Reanimated Hanzo | /talent/effects/7 | stat:penetration_damage +30% | ALLY / incluye SELF si cumple selector / ALL | ALWAYS | Increases all allies' speed by 112%, avoid injury by 30%, hp by 30%, and penetration damage by 30%. |
| 5-tail Han | /skills/0/effects/0 | {"basis": "PHYSICAL_ATTACK", "coefficient": 80.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / HIGHEST / 1 | ON_SKILL | Deals 80% physical penetration damage to the highest hp enemy. |
| 6th Mizukage Chojuro | /skills/0/effects/0 | {"basis": "PHYSICAL_ATTACK", "coefficient": 50.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / ALL | ON_SKILL | Deals 50% physical penetration damage. |
| Hades | /skills/0/effects/0 | {"basis": "PHYSICAL_ATTACK", "coefficient": 50.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / HIGHEST / 1 | ON_SKILL | Deals 50% physical penetration damage to the highest hp enemy. |
| Hashirama-Madara | /skills/0/effects/0 | {"basis": "PRIMARY_ATTACK", "coefficient": 40.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / ALL | ON_SKILL | Deals 40% penetration damage. |
| Reanimated Deidara | /skills/0/effects/0 | {"basis": "PRIMARY_ATTACK", "coefficient": 35.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / ALL | ON_SKILL | Deals 35% penetration damage. |
| Kurotsuchi | /talent/effects/4 | stat:penetration_damage_resistance +30% | ALLY / SUPPORT / ASSAULTER / incluye SELF si cumple selector / ALL | ALWAYS | Increases assaulters' and supporters' resistance to penetration damage with 30% rate. |
| Utakata | /skills/0/effects/0 | {"basis": "PRIMARY_ATTACK", "coefficient": 40.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / ALL | ON_SKILL | Deals penetration damage to enemies with 40% rate, and makes 2 random enemies enter upwind state for 2 rounds. |
| Terumi Mei | /skills/0/effects/0 | {"basis": "STRATEGY_ATTACK", "coefficient": 100.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / HIGHEST / 1 | ON_SKILL | Deals a second hit with a 350% rate to the lowest health enemy, deals 100% strategy attack penetration damage to the highest hp enemy. |
| Susano Itachi&Sasuke | /talent/effects/12 | stat:penetration_damage_resistance +10% | SELF / ALL | ALWAYS | Immune to enemies' control rate by 30%, penetration damage by 10%, chaos, charm, seal, death seed, and weakened state. |
| Legend Madara | /talent/effects/9 | stat:penetration_damage_resistance +20% | ALLY / incluye SELF si cumple selector / ALL | ALWAYS | Increases all allies' speed by 118%, hp by 30%, attack by 30%, damage rate by 35%, ignore defense by 35%, and resistance to penetration by 20%. |
| Awakened Mitsuki | /talent/effects/14 | stat:penetration_damage_resistance +20% | SELF / ALL | ALWAYS | Immune to 30% control rate, 20% penetration damage, fury reduction, charm, weakened state, and death seed. |
| Sasuke (Taka) | /skills/0/effects/0 | {"basis": "PRIMARY_ATTACK", "coefficient": 50.0, "damage_type": "PIERCE", "type": "DEAL_DAMAGE"} | ENEMY / ALL | ON_SKILL | Deals 50% penetration damage to all enemies. |

### Immune to X% enemy attack

| Ninja | Etapa | Acción | Destinatario | Trigger | Fuente original |
| --- | --- | --- | --- | --- | --- |
| Shodai Hokage | /talent/effects/4 | stat:weaken_enemy_attack +10% | SELF / ALL | ALWAYS | Seed: consultar original_text de la sección |
| Daiguren Toshiro | /talent/effects/8 | stat:weaken_enemy_attack +10% | SELF / ALL | ALWAYS | Immune to 10% enemy attack, 75% control rate, 150% reflect rate, charm, fury reduction, and death seed. |
| Hotaru | /talent/effects/13 | stat:weaken_enemy_attack +10% | SELF / ALL | ALWAYS | Immune to 10% enemy attack, 55% control rate, 150% reflect rate, chaos, charm, and death seed. |
| Christmas Mito | /talent/effects/10 | stat:weaken_enemy_attack +10% | SELF / ALL | ALWAYS | Immune to 10% enemy attack, 150% reflect rate, super dodge, chaos, charm, and death seed. |
| Urashiki Ōtsutsuki | /talent/effects/12 | stat:weaken_enemy_attack +10% | SELF / ALL | ALWAYS | Immune to 10% enemy attack, 55% control rate, 150% reflect rate, chaos, charm, and poisonous wind. |
| Pain Animal Path | /talent/effects/14 | stat:weaken_enemy_attack +10% | SELF / ALL | ALWAYS | Immune to 10% enemy attack, 55% control rate, 150% rate, chaos, charm, and death seed. |
| Kashin Koji | /talent_awakenings/0/operations/0/effects/0 | stat:weaken_enemy_attack +12% | SELF / ALL | ALWAYS | Immune to 12% enemy attack. |
| Hyakki Sasori | /talent/effects/10 | stat:weaken_enemy_attack +10% | SELF / ALL | ALWAYS | Immune to 10% enemy attack, 150% reflect rate, super dodge, disable, void, and poisonous wind. |
| Kakashi (Kamui) | /talent/effects/16 | stat:weaken_enemy_attack +10% | SELF / ALL | ALWAYS | Immune to 10% enemy attack, 55% control rate, 150% reflect rate, super dodge, s-super dodge, death seed, fury reduction, imprison, and weakened state. |

### S.Crit/S.Block

| Ninja | Etapa | Acción | Destinatario | Trigger | Fuente original |
| --- | --- | --- | --- | --- | --- |
| 1-Tail Gaara | /talent/effects/9 | stat:s_crit +50% | SELF / ALL | ALWAYS | Increases self attack by 10%, and s.crit by 50%. |
| Daiguren Toshiro | /talent_awakenings/0/operations/0/effects/0 | stat:s_block_resistance +40% | SELF / ALL | ALWAYS | Awaken Ice Dragon: Immune to 40% s.block. |
| Kyūbi Minato | /talent/effects/7 | stat:s_block_resistance +35% | ALLY / incluye SELF si cumple selector / ALL | ALWAYS | Increases all allies' speed by 116%, hp by 30%, attack by 30%, and s. block resistance by 35%. |
| Hiruko Sasori | /talent_awakenings/0/operations/0/effects/0 | stat:s_crit +25% | SELF / ALL | ALWAYS | Born with 25% s.crit. |
| Hokage Candidate Danzo | /talent_awakenings/0/operations/0/effects/0 | stat:s_crit +25% | SELF / ALL | ALWAYS | Born with 25% s.crit. |
| Sai (Errant Knight) | /talent_awakenings/0/operations/0/effects/0 | stat:s_block +50% | SELF / ALL | ALWAYS | Born with 50% s.block (not effective in PvE). |

### Counter Rate/Aid Rate

| Ninja | Etapa | Acción | Destinatario | Trigger | Fuente original |
| --- | --- | --- | --- | --- | --- |
| Shodai Hokage | /talent_awakenings/1/operations/0/effects/0 | stat:aid_rate -100% | ALLY / incluye SELF si cumple selector / ALL | ON_ATTACKED | Seed: consultar original_text de la sección |
| 1-Tail Gaara | /skills/0/effects/0 | stat:aid_rate -40% | ENEMY / ALL | ON_SKILL | Decreases enemies' aid rate by 40% and avoid injury by 30% for 2 rounds. |
| Boa Hancock | /skills/0/effects/0 | stat:aid_rate +30% | ALLY / incluye SELF si cumple selector / ALL | ON_SKILL | Increases all allies' defenses and aid rate by 30%. |
| Armored Jiraiya | /talent/effects/7 | stat:counter_rate -30% | ENEMY / ALL | ALWAYS | Decreases enemies' counter rate by 30%, and aid rate by 40%. |
| Armored Jiraiya | /talent/effects/8 | stat:aid_rate -40% | ENEMY / ALL | ALWAYS | Decreases enemies' counter rate by 30%, and aid rate by 40%. |
| Mitsuki | /skills/0/effects/1 | stat:aid_rate +40% | ALLY / incluye SELF si cumple selector / ALL | ON_SKILL | Increases all allies' attack by 30%, and aid rate by 40%. |
| 7th hokage & shadow | /skills/0/effects/1 | stat:aid_rate +30% | ALLY / incluye SELF si cumple selector / ALL | ON_SKILL | Increases all allies' aid rate and defenses by 30% for 2 rounds. |
| Uzumaki Boruto | /talent_awakenings/1/operations/0/effects/0 | stat:aid_rate -90% | ALLY / incluye SELF si cumple selector / ALL | ON_BEING_ATTACKED | When attacked, decreases all allies' aid rate by 90%. |
| Kashin Koji | /talent/effects/8 | stat:aid_rate +20% | ALLY / SUPPORT / ASSAULTER / incluye SELF si cumple selector / ALL | ALWAYS | Increases ally assaulters' and supporters' aid rate by 20%. |
| Reanimated Deidara | /talent/effects/10 | stat:aid_rate -35% | ENEMY / ALL | ALWAYS | Decreases enemies' aid rate by 35%, damage rate by 35%, and attack by 20%. |
| Hyakki Sasori | /skills/1/effects/0 | stat:counter_rate -40% | ENEMY / ALL | ON_SKILL | Decreases enemies' counter rate by 40% and healing rate by 50% for 3 rounds. |
| Hinata (Soccer Star) | /talent/effects/13 | stat:aid_rate -15% | ENEMY / ALL | ALWAYS | Decreases all enemies' aid rate by 15%. |
| Hinata (Soccer Star) | /talent_awakenings/0/operations/0/effects/4 | stat:aid_rate -15% | ENEMY / ALL | ALWAYS | Decreases all enemies' attack by 15%, aid rate by 15%, and defenses by 40%. |

## Estados, DoTs y shields

Se verifican las definiciones confirmadas de buffs/debuffs y sus políticas de limpieza. Los DoTs cleansable reciben también PRIMARY_ATTACK y BEFORE_AFFECTED_ACTION, como Incinerate ya tenía. Sticky Acid conserva bypass de reductores de DoT de bloodlines y de Defense Shields. Charm queda registrado como CC uncleansable, con componente Chaos dependiente de la fuente y sin inventar magnitud. Wind Escape/Shield reutiliza la inmunidad a Enemy Attack. Position Interchange/Amenotejikara/Shielding State conserva sus excepciones S.Crit, S.Block, Penetration, DoT y Poisonous Wind. Physical/Strategy Defense Shields conservan identidades y defensa de referencia separadas; los buffs suman puntos, no multiplican el porcentaje base.

## Hallazgos nuevos separados para decisión

- **Miko Shion**: Reducción explícita de daño recibido S.Crit/S.Block por rol. Falta confirmar si se unifica con Resistance o si conserva la identidad Damage Resistance ya existente para S.Block. No se fusiona silenciosamente.
> Reduces s.block damage received by vanguard/assaulters/supporters by 15/20/25%.

- **Miko Shion**: Reducción explícita de daño recibido S.Crit/S.Block por rol. Falta confirmar si se unifica con Resistance o si conserva la identidad Damage Resistance ya existente para S.Block. No se fusiona silenciosamente.
> Reduces s.crit damage received by vanguard/assaulters/supporters by 10/15/20%.

- **Hayate&Yugao**: Ninja doble con integrantes de géneros diferentes. Clasificación de juego no confirmada: gender ausente y no satisface MALE/FEMALE hasta decisión.

Duraciones omitidas por la fuente: las siguientes acciones están representadas con `UNSPECIFIED`, sin convertirlas en permanentes ni inventar rondas. No pertenecen a los seis pendientes de la tanda original.

| Ninja | Fuente | Acciones |
| --- | --- | --- |
| Boa Hancock | Increases all allies' defenses and aid rate by 30%. | stat:physical_defense +30%; stat:strategy_defense +30%; stat:aid_rate +30% |
| Mitsuki | Increases all allies' attack by 30%, and aid rate by 40%. | stat:attack +30% |
| Mitsuki | Increases all allies' attack by 30%, and aid rate by 40%. | stat:aid_rate +40% |
| Uzumaki Boruto | When attacked, decreases all allies' aid rate by 90%. | stat:aid_rate -90% |

Los fragmentos de Miko Shion no se corrigen por suposición. Las restantes gramáticas de skills/eventos ajenas a las familias de esta tanda conservan su cobertura anterior y los textos completos.

## Revisión del diff y validación

- Acciones añadidas: 97; numéricas: 77. Acciones previas eliminadas: **0**.
- 81 originales de ninjas, cadenas de evidencia source_text, atributos de tarjeta, manifests y archivos de evidencia sin modificaciones semánticas.
- Equipment y Accessories: sus 104 definiciones permanecen idénticas.
- El seed incorporado y la conversión de Intake leen la misma clasificación curada por ID; la importación conserva sus reglas de conflicto y no considera una edición local la discrepancia de metadatos del seed.
- Chakra espurio en esta tanda: 0 → 0; Chakra real: 34 → 34. Frente al catálogo inicial, se mantiene la corrección 55 → 0.
- Los efectos de naturaleza siguen restringidos. Conditional/Requires Context continúa siendo correcto cuando falta contexto.
- Los ID de efectos pueden cambiar al crecer la lista de acciones de una fuente; se revisa la semántica de acción/valor/selector, no solo un diff de orden o hash.
- Instalación y comprobaciones de paquete se realizan únicamente contra copias aisladas en target, sin tocar perfiles reales ni la instancia abierta.
- Parser y aceptación Python: 81 pruebas aprobadas; incluye los 49 fragmentos semánticamente inequívocos y el evento adicional de Boruto.
- Workspace Rust: 697 pruebas aprobadas, 0 fallos, 15 pruebas extensas omitidas según configuración.
- Regresiones del motor tras ajuste de lint: 12 aprobadas; evaluación de los 81 ninjas y contextos de naturaleza/despertar incluida.
- Clippy: cargo clippy --workspace --all-targets -- -D warnings aprobado.
- Frontend: 439 pruebas aprobadas en 23 archivos; 23 pruebas de reconocimiento y contexto repetidas sobre el paquete final.
- TypeScript y build: tipos aprobados; build Vite aprobado, con aviso existente de tamaño del bundle.
- Paquete completo: 185 definiciones y 1075 assets válidos; sin conflictos en importación aislada.
- Idempotencia: segunda importación del paquete final sin añadidos, cambios ni conflictos; base de datos idéntica byte a byte.
- Diff: 97 acciones añadidas (77 numéricas), ninguna acción previa eliminada; evidencia, 104 definiciones de gear y 34 Chakra reales conservados.
- Formato: cargo fmt y git diff --check aprobados.

## Índice completo de menciones en originales

Incluye las menciones de skills/eventos que conservan cobertura anterior. Una fila sin efecto no se presenta como simulación implementada. El título Truth-Seeking Pierce no aporta por sí solo un coeficiente de Penetration.

| Ninja | Sección | Fuente literal | Efectos estructurados |
| --- | --- | --- | --- |
| Otsutsuki Jigen | /normal_attack | Deals 80% penetration damage. | Texto retenido / cobertura anterior |
| Shodai Hokage | /talent | Immune to 10% enemy attack, 55% control rate, death seed, freeze, fury reduction, and weakened state. | Texto retenido / cobertura anterior |
| Shodai Hokage | /talent_awakenings/1 | When attacked, reduces all allies' aid rate by 100%. | Texto retenido / cobertura anterior |
| 1-Tail Gaara | /talent | Increases self attack by 10%, and s.crit by 50%. | effect:intake:ninja_source_1351924604968501370:79c3803908eb5a4a:1, effect:intake:ninja_source_1351924604968501370:275512c2c3326e66:1 |
| 1-Tail Gaara | /skills/0 | Decreases enemies' aid rate by 40% and avoid injury by 30% for 2 rounds. | effect:intake:ninja_source_1351924604968501370:e93f2ccf91fcdec8:1, effect:intake:ninja_source_1351924604968501370:281d6ba360e5aabe:1 |
| 4-Tail Roshi | /talent_awakenings/1 | Immune to 30% rate penetration damage. | effect:intake:ninja_source_1351930912606261249:864b2ab1a4904c06:1 |
| Boa Hancock | /skills/0 | Increases all allies' defenses and aid rate by 30%. | effect:intake:ninja_source_1351931845633245286:be14363242890ac3:1 |
| Miko Shion | /talent | Reduces s.block damage received by vanguard/assaulters/supporters by 15/20/25%. | Texto retenido / cobertura anterior |
| Miko Shion | /talent | Reduces s.crit damage received by vanguard/assaulters/supporters by 10/15/20%. | Texto retenido / cobertura anterior |
| Armored Jiraiya | /talent | Decreases enemies' counter rate by 30%, and aid rate by 40%. | effect:intake:ninja_source_1351932391379439738:c684fd7f5f83b6ed:1, effect:intake:ninja_source_1351932391379439738:6df9e8ca68be3939:1 |
| Armored Jiraiya | /skills/0 | Deals 45% penetration damage to enemy female ninjas. | effect:intake:ninja_source_1351932391379439738:e8e9741caf266d7b:1 |
| Mitsuki | /skills/0 | Increases all allies' attack by 30%, and aid rate by 40%. | effect:intake:ninja_source_1351932901050159244:dccf95facfb6fe33:1, effect:intake:ninja_source_1351932901050159244:e7c99a4a0d8f1fc2:1 |
| Mitsuki | /talent_awakenings/0 | Upon death, deals 100% penetration damage to 1 random enemy. | effect:intake:ninja_source_1351932901050159244:1858e7038d34dbc3:1 |
| 7th hokage & shadow | /skills/0 | 70% chance to deal 50% penetration damage to enemies. | effect:intake:ninja_source_1351933791827922944:e7f14b3df7d68677:1 |
| 7th hokage & shadow | /skills/0 | Increases all allies' aid rate and defenses by 30% for 2 rounds. | effect:intake:ninja_source_1351933791827922944:01f409b97969d5a9:1 |
| Uchiha Mikoto | /skills/0 | Deals 70% physical penetration damage. | effect:intake:ninja_source_1351934881961082971:e46aca95ee9ef3f4:1 |
| Daiguren Toshiro | /talent | Immune to 10% enemy attack, 75% control rate, 150% reflect rate, charm, fury reduction, and death seed. | effect:intake:ninja_source_1351936227234025584:178405e22d5609cb:1 |
| Daiguren Toshiro | /skills/0 | Deals 60% penetration damage to male enemies. | effect:intake:ninja_source_1351936227234025584:542d78b1b3255d66:1 |
| Daiguren Toshiro | /talent_awakenings/0 | Awaken Ice Dragon: Immune to 40% s.block. | effect:intake:ninja_source_1351936227234025584:26f93e6c7ce2f982:1 |
| Hotaru | /talent | Immune to 10% enemy attack, 55% control rate, 150% reflect rate, chaos, charm, and death seed. | effect:intake:ninja_source_1351936885945012224:4b61df93325adea9:1 |
| Christmas Mito | /talent | Immune to 10% enemy attack, 150% reflect rate, super dodge, chaos, charm, and death seed. | effect:intake:ninja_source_1351937620304728124:244a7f786caccaea:1 |
| Reanimated Hidan | /talent | Immune to 30% penetration damage, seal, blind, and death seed. | effect:intake:ninja_source_1351937905966448660:a8401fd80c097e21:1 |
| Urashiki Ōtsutsuki | /talent | Immune to 10% enemy attack, 55% control rate, 150% reflect rate, chaos, charm, and poisonous wind. | effect:intake:ninja_source_1351938243528232992:ecb67385b964eceb:1 |
| Pain Animal Path | /talent | Immune to 10% enemy attack, 55% control rate, 150% rate, chaos, charm, and death seed. | effect:intake:ninja_source_1351939089397710938:31edd8dba436308b:1 |
| Pain Animal Path | /skills/0 | Fire chakra enemies are dealt 100% rate physical penetration damage, and enter 120% rate incinerate, wind bound, and decreased control resistance by 30% for 2 rounds. | effect:intake:ninja_source_1351939089397710938:42d025b47f479032:1 |
| Pain Animal Path | /skills/0 | Wind chakra enemies are dealt 100% rate strategy penetration damage, and enter freeze, weakened state, and decreased control rate by 30% for 2 rounds. | effect:intake:ninja_source_1351939089397710938:57b27a8aef52fca3:1 |
| Reanimated Hanzo | /talent | Increases all allies' speed by 112%, avoid injury by 30%, hp by 30%, and penetration damage by 30%. | effect:intake:ninja_source_1351939429043798128:a08767e965f49619:1, effect:intake:ninja_source_1351939429043798128:ce08c10e39ba312e:1, effect:intake:ninja_source_1351939429043798128:1b3a21be80edb114:1, effect:intake:ninja_source_1351939429043798128:e3f64fb6d6408304:1 |
| Uzumaki Boruto | /talent_awakenings/1 | When attacked, decreases all allies' aid rate by 90%. | effect:intake:ninja_source_1351939668798734396:ef273aee8f8d8a74:1 |
| 5-tail Han | /skills/0 | Deals 80% physical penetration damage to the highest hp enemy. | effect:intake:ninja_source_1351940010458218598:3da23b43810dbc75:1 |
| Kashin Koji | /talent | Increases ally assaulters' and supporters' aid rate by 20%. | effect:intake:ninja_source_1351940546137948191:95e86bb98005577b:1 |
| Kashin Koji | /talent_awakenings/0 | Immune to 12% enemy attack. | effect:intake:ninja_source_1351940546137948191:da33151d7d1d9b3b:1 |
| 6th Mizukage Chojuro | /skills/0 | Deals 50% physical penetration damage. | effect:intake:ninja_source_1351941695708594207:e34e8fca370d81f3:1 |
| Hades | /skills/0 | Deals 50% physical penetration damage to the highest hp enemy. | effect:intake:ninja_source_1351941918854090752:b70be0113ecb9d49:1 |
| Hashirama-Madara | /skills/0 | Deals 40% penetration damage. | effect:intake:ninja_source_1351943486869344297:7f0d04f17bbab93d:1 |
| Reanimated Deidara | /talent | Decreases enemies' aid rate by 35%, damage rate by 35%, and attack by 20%. | effect:intake:ninja_source_1351944766249500713:89741e47989a5a2c:1, effect:intake:ninja_source_1351944766249500713:c58b3673139c6cf3:1, effect:intake:ninja_source_1351944766249500713:89adf18542bba907:1 |
| Reanimated Deidara | /skills/0 | Deals 35% penetration damage. | effect:intake:ninja_source_1351944766249500713:0e95a02fbc039866:1 |
| Hyakki Sasori | /talent | Immune to 10% enemy attack, 150% reflect rate, super dodge, disable, void, and poisonous wind. | effect:intake:ninja_source_1351946562183364729:aead23ab78b1a0ae:1 |
| Hyakki Sasori | /skills/1 | Decreases enemies' counter rate by 40% and healing rate by 50% for 3 rounds. | effect:intake:ninja_source_1351946562183364729:9e1c7f3783ba1b61:1, effect:intake:ninja_source_1351946562183364729:e6d2e1cac4d73e3c:1 |
| Kurotsuchi | /talent | Increases assaulters' and supporters' resistance to penetration damage with 30% rate. | effect:intake:ninja_source_1351946726608736328:b8f8d28b698136b8:1 |
| Utakata | /skills/0 | Deals penetration damage to enemies with 40% rate, and makes 2 random enemies enter upwind state for 2 rounds. | effect:intake:ninja_source_1351946999146217552:91487f22f40192c7:1 |
| Terumi Mei | /skills/0 | Deals a second hit with a 350% rate to the lowest health enemy, deals 100% strategy attack penetration damage to the highest hp enemy. | effect:intake:ninja_source_1351947244949078026:4871f6281bfa60a8:1 |
| Kyūbi Minato | /talent | Increases all allies' speed by 116%, hp by 30%, attack by 30%, and s. block resistance by 35%. | effect:intake:ninja_source_1351949231635693700:a9fda1675248d4ff:1, effect:intake:ninja_source_1351949231635693700:00cbaa3f45e500ec:1, effect:intake:ninja_source_1351949231635693700:f38ecec17ff491a0:1, effect:intake:ninja_source_1351949231635693700:1a2a451a238dfb57:1 |
| Susano Itachi&Sasuke | /talent | Immune to enemies' control rate by 30%, penetration damage by 10%, chaos, charm, seal, death seed, and weakened state. | effect:intake:ninja_source_1351953128878112869:e59d66228d889e74:1 |
| Legend Madara | /talent | Increases all allies' speed by 118%, hp by 30%, attack by 30%, damage rate by 35%, ignore defense by 35%, and resistance to penetration by 20%. | effect:intake:ninja_source_1363867265832980490:8b6b42ac217bc722:1, effect:intake:ninja_source_1363867265832980490:5c235356c620400a:1, effect:intake:ninja_source_1363867265832980490:af5c62f1a57deecd:1, effect:intake:ninja_source_1363867265832980490:f36275d4479164eb:1, effect:intake:ninja_source_1363867265832980490:432dff9db13e605e:1, effect:intake:ninja_source_1363867265832980490:690e36adc8526517:1 |
| Awakened Mitsuki | /talent | Immune to 30% control rate, 20% penetration damage, fury reduction, charm, weakened state, and death seed. | effect:intake:ninja_source_1373338905251938404:fe52d5cf48009bfb:1 |
| Hiruko Sasori | /talent_awakenings/0 | Born with 25% s.crit. | effect:intake:ninja_source_1383018124906860677:8dccf371bb183fdd:1 |
| Hokage Candidate Danzo | /talent_awakenings/0 | Born with 25% s.crit. | effect:intake:ninja_source_1394654274012840076:1a5cf968784f20de:1 |
| Sai (Errant Knight) | /talent_awakenings/0 | Born with 50% s.block (not effective in PvE). | effect:intake:ninja_source_1407337625219764324:b6dd973c35a98a68:1 |
| Uchiha Madara (Moon's Eye) | /skills/0 | Truth-Seeking Pierce | Texto retenido / cobertura anterior |
| Kakashi (Kamui) | /talent | Immune to 10% enemy attack, 55% control rate, 150% reflect rate, super dodge, s-super dodge, death seed, fury reduction, imprison, and weakened state. | effect:intake:ninja_source_1494300025134518292:5dfa001972d31d20:1 |
| Hinata (Soccer Star) | /talent | Increases self total damage received by 50%. | effect:intake:ninja_source_1514521991972126761:a9d24117a058e5d7:1 |
| Hinata (Soccer Star) | /talent | Decreases all enemies' aid rate by 15%. | effect:intake:ninja_source_1514521991972126761:72cf5de7ff6a9eb2:1 |
| Hinata (Soccer Star) | /talent_awakenings/0 | Decreases all enemies' attack by 15%, aid rate by 15%, and defenses by 40%. | effect:intake:ninja_source_1514521991972126761:b756deb17f5f32f1:1, effect:intake:ninja_source_1514521991972126761:559778edfecdf536:1, effect:intake:ninja_source_1514521991972126761:46ef388dd3290550:1 |
| Sasuke (Taka) | /talent | Immune to 10% enemy attack reduction, 55% control rate, 150% reflect rate, super dodge, s-super dodge, death seed, fury reduction, imprison, and weakened state. | effect:intake:ninja_source_1546481101789208637:f46612f887501e17:1 |
| Sasuke (Taka) | /skills/0 | Deals 50% penetration damage to all enemies. | effect:intake:ninja_source_1546481101789208637:eb028d404b113165:1 |
