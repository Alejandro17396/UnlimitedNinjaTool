# Lista revisable de hallazgos del catálogo de ninjas — 5 de octubre de 2026

Este MD desarrolla el [informe técnico inicial](2026-10-05-auditoria-catalogo-ninjas.md) para revisión ninja por ninja. **No se ha aplicado ninguna corrección al catálogo ni al código.**

Hashirama-Madara ya estaba identificado. Ahora se registra tu confirmación de que «avoid control by 25%» es CC Resistance. Es el ninja doble, una sola definición/ID, y abre la lista.

## Cómo revisar el fichero

- Cada ninja tiene un código Nxx y cada cláusula Nxx.Cyy. Puedes responder: «N01.C01: confirmo el CC y los otros bonos» o «N01.C02: el shield se modela así…». Los códigos de esta versión quedan fijos para siguientes revisiones.
- Cada hallazgo dentro de una cláusula tiene su propio número. Puedes confirmar o rechazar solo ese punto sin aceptar toda la ficha.
- Las casillas «Revisado por Alex» empiezan vacías. Los espacios de valoración y errores nuevos quedan para tus decisiones. Una casilla vacía no significa que los datos no se hayan inspeccionado.
- Las tablas muestran lo guardado para esa cláusula en esa sección, no el total de toda la build. BASE es el talento base; AW1, la sección de despertar. Las variantes llamadas Awakened también tienen su propio BASE.
- Los fallos de conversión se distinguen de exclusiones deliberadas y decisiones de modelo. Un candidato de normalización no se presenta como error certificado.
- No se incluyen buffs temporales de skills como errores solo por no sumarse estáticamente. Las cláusulas siguientes pertenecen al talento o sus despertares.

## Alcance

**46 ninjas con hallazgos o decisiones de revisión; 76 fichas de cláusula.** No significa que todos tengan un fallo confirmado del mismo tipo ni que los demás ninjas estén certificados como correctos.

La familia Chakra/naturaleza mantiene **35 ninjas y 55 efectos**: 54 con naturaleza y uno sin selector de naturaleza. Aquí se agrupan los efectos procedentes de una misma frase. Se detallan también los 14 ninjas cuyo talento BASE menciona resistencia a ignorar defensa sin estructurarla y los otros conflictos detectados; las listas se solapan.

Se leen las definiciones del paquete actual, contrastadas en la revisión inicial con las dos bases locales mediante solo lectura. Los porcentajes son los del original local, sin nueva verificación externa del juego. Esta es una lista de revisión, no una certificación completa de todos los kits.

## Índice

| Código | Ninja | Fichas |
| --- | --- | ---: |
| N01 | [Hashirama-Madara](#n01) | 2 |
| N02 | [5-tail Han](#n02) | 3 |
| N03 | [6th Mizukage Chojuro](#n03) | 2 |
| N04 | [7-tail Fuu](#n04) | 1 |
| N05 | [Awakened Kawaki](#n05) | 2 |
| N06 | [Awakened Mitsuki](#n06) | 3 |
| N07 | [Christmas Mito](#n07) | 2 |
| N08 | [Cyber Naruto](#n08) | 3 |
| N09 | [Hiruko Sasori](#n09) | 1 |
| N10 | [Hokage Candidate Danzo](#n10) | 3 |
| N11 | [Human Path Pain](#n11) | 1 |
| N12 | [Hyakki Sasori](#n12) | 2 |
| N13 | [Hyūga Neji](#n13) | 1 |
| N14 | [Jiongu Kakuzu](#n14) | 3 |
| N15 | [Kakashi (Kamui)](#n15) | 2 |
| N16 | [Kashin Koji](#n16) | 3 |
| N17 | [Kawaki](#n17) | 1 |
| N18 | [Kimono Kurenai](#n18) | 1 |
| N19 | [Kurotsuchi](#n19) | 1 |
| N20 | [Legend Madara](#n20) | 1 |
| N21 | [Might Gai (Gate of Death)](#n21) | 1 |
| N22 | [Naruto (6-tails mode)](#n22) | 1 |
| N23 | [Orochimaru (Akatsuki)](#n23) | 2 |
| N24 | [Pain Animal Path](#n24) | 2 |
| N25 | [Reanimated Deidara](#n25) | 1 |
| N26 | [Reanimated Hanzo](#n26) | 1 |
| N27 | [Reanimated Hidan](#n27) | 1 |
| N28 | [Sai (Errant Knight)](#n28) | 1 |
| N29 | [Sakon Ukon](#n29) | 4 |
| N30 | [Sasuke (Taka)](#n30) | 1 |
| N31 | [Shikamaru Nara](#n31) | 1 |
| N32 | [Shizuka](#n32) | 1 |
| N33 | [Summer Pain](#n33) | 2 |
| N34 | [Susano Itachi&Sasuke](#n34) | 2 |
| N35 | [Terumi Mei](#n35) | 1 |
| N36 | [Tsunade-Sakura (Summer)](#n36) | 1 |
| N37 | [Uchiha Hikari](#n37) | 1 |
| N38 | [Uchiha Madara (Moon's Eye)](#n38) | 2 |
| N39 | [Uchiha Sarada](#n39) | 1 |
| N40 | [Urashiki Ōtsutsuki](#n40) | 1 |
| N41 | [Utakata](#n41) | 2 |
| N42 | [Uzumaki Boruto](#n42) | 1 |
| N43 | [Uzumaki Kushina (Summer)](#n43) | 2 |
| N44 | [Uzumaki Menma](#n44) | 1 |
| N45 | [Warrior Sakura](#n45) | 2 |
| N46 | [Xmas Temari](#n46) | 2 |

<a id="n01"></a>
## N01 — Hashirama-Madara

Identidad: `ninja:source_1351943486869344297`. [Definición guardada](../../data/intake/package/content/ninja_source_1351943486869344297.json).

### N01.C01 — BASE

**Texto original:**

> Increases water, fire, and earth chakra allies' avoid control by 25%, avoid injury by 40%, and attack by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Agua, Tierra | Chakra (`stat:chakra`) | +25% |

**Hallazgos:**

- **N01.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N01.C01.2 — Modificadores omitidos:** Falta representar: Avoid Injury +40% y Attack +30% para Agua/Fuego/Tierra. Ninguna de esas dos estadísticas está en esta cláusula.
- **N01.C01.3 — CC confirmado por el usuario:** Falta CC Resistance +25% para aliados de Agua/Fuego/Tierra. El usuario confirma el 5 de octubre que «avoid control by 25%» es CC Resistance. El +55% propio sí está en otra línea y no cubre esta aura. En BASE y con naturaleza admitida, las contribuciones de talento al propio ninja deberían sumar +80% de CC; a otro aliado admitido, +25% de esta aura. Fuera de esas naturalezas, el propio conserva +55%.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N01.C02 — BASE

**Texto original:**

> Increases ally vanguard and assaulters' physical defense shield by 60%, and supporters' strategy defense shield by 60%.

**Qué está guardado:**

No hay efectos estructurados para esta línea.

**Hallazgos:**

- **N01.C02.1 — Shields no representados:** No se estructuran Physical Defense Shield +60% para vanguard/assaulters ni Strategy Defense Shield +60% para supports. Es una exclusión deliberada. Confirmar la mecánica del shield; no convertirlo automáticamente en Defense ordinaria.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n02"></a>
## N02 — 5-tail Han

Identidad: `ninja:source_1351940010458218598`. [Definición guardada](../../data/intake/package/content/ninja_source_1351940010458218598.json).

### N02.C01 — BASE

**Texto original:**

> Increases wind and thunder chakra allies' control rate by 25%, and avoid injury by 40%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Viento, Trueno | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Viento, Trueno | Control Rate (`stat:control_rate`) | +25% |

**Hallazgos:**

- **N02.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N02.C01.2 — Modificadores omitidos:** Falta representar: Avoid Injury +40% para Viento/Trueno. Control Rate +25% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N02.C02 — BASE

**Texto original:**

> Increases water and earth chakra allies' damage rate by 40%, and s.attack by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua, Tierra | Chakra (`stat:chakra`) | +40% |
| Aliados (incluye al propio si cumple); Agua, Tierra | Damage Rate (`stat:damage_rate`) | +40% |

**Hallazgos:**

- **N02.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +40% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N02.C02.2 — Modificadores omitidos:** Falta representar: S.Attack +30% para Agua/Tierra. Damage Rate +40% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N02.C03 — BASE

**Texto original:**

> Increases fire chakra allies' final damage reduction by 30%, crit rate by 30%, and crit damage by 40%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego | Final Damage Reduction (`stat:final_damage_reduction`) | +30% |

**Hallazgos:**

- **N02.C03.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N02.C03.2 — Modificadores omitidos:** Falta representar: Crit Rate +30% y Crit Damage +40% para Fuego. Final Damage Reduction +30% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n03"></a>
## N03 — 6th Mizukage Chojuro

Identidad: `ninja:source_1351941695708594207`. [Definición guardada](../../data/intake/package/content/ninja_source_1351941695708594207.json).

### N03.C01 — BASE

**Texto original:**

> Increases ally water chakra allies' heal rate by 40%, avoid injury rate by 40%, and attack by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua | Chakra (`stat:chakra`) | +40% |
| Aliados (incluye al propio si cumple); Agua | Avoid Injury Rate (`stat:avoid_injury`) | +40% |
| Aliados (incluye al propio si cumple); Agua | Attack (`stat:attack`) | +30% |

**Hallazgos:**

- **N03.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +40% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N03.C01.2 — Concepto no representado:** No hay acción Heal Rate +40%. Avoid Injury +40% y Attack +30% sí están en otros efectos de la misma línea. Confirmar cómo modelar Heal Rate; Chakra no representa este bono.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N03.C02 — BASE

**Texto original:**

> Decreases fire chakra enemies' avoid injury rate by 40%, and control resistance by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; Fuego | Chakra (`stat:chakra`) | -40% |
| Enemigos; Fuego | Avoid Injury Rate (`stat:avoid_injury`) | -40% |

**Hallazgos:**

- **N03.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -40% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N03.C02.2 — Modificadores omitidos:** Falta representar: CC Resistance −30% a enemigos de Fuego. Avoid Injury −40% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n04"></a>
## N04 — 7-tail Fuu

Identidad: `ninja:source_1351945792109412412`. [Definición guardada](../../data/intake/package/content/ninja_source_1351945792109412412.json).

### N04.C01 — BASE

**Texto original:**

> Increases all allies' speed by 118%, final damage by 25%, attack by 30%, and resistance to ignore defense by 35%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | Final Damage (`stat:final_damage`) | +25% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +30% |

**Hallazgos:**

- **N04.C01.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +35%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n05"></a>
## N05 — Awakened Kawaki

Identidad: `ninja:source_1428447856230006797`. [Definición guardada](../../data/intake/package/content/ninja_source_1428447856230006797.json).

### N05.C01 — BASE

**Texto original:**

> Increases thunder, fire, and earth chakra allies' control resistance by 25%, damage rate by 30%, and final damage by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | CC Resistance (`stat:control_resistance`) | +25% |

**Hallazgos:**

- **N05.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N05.C01.2 — Modificadores omitidos:** Falta representar: Damage Rate +30% y Final Damage +30% para Trueno/Fuego/Tierra. CC Resistance +25% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N05.C02 — BASE

**Texto original:**

> Increases all allies' speed by 118%, hp by 35%, attack by 30%, and resistance to ignore defense by 35%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +35% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +30% |

**Hallazgos:**

- **N05.C02.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +35%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n06"></a>
## N06 — Awakened Mitsuki

Identidad: `ninja:source_1373338905251938404`. [Definición guardada](../../data/intake/package/content/ninja_source_1373338905251938404.json).

### N06.C01 — BASE

**Texto original:**

> Increases water, fire, and earth chakra allies' control resistance by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Agua, Tierra | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Fuego, Agua, Tierra | CC Resistance (`stat:control_resistance`) | +25% |

**Hallazgos:**

- **N06.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N06.C02 — BASE

**Texto original:**

> Decreases enemy vanguard's and assaulters' attack by 30%, and supporters' by 40%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; roles: ASSAULTER, VANGUARD | Attack (`stat:attack`) | -30% |

**Hallazgos:**

- **N06.C02.1 — Modificadores omitidos:** Attack −30% contra vanguard/assaulters sí está; falta Attack −40% contra supports. La segunda cláusula omite «attack» por elipsis y el parser no lo hereda correctamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N06.C03 — BASE

**Texto original:**

> Increases all allies' speed by 118%, hp by 40%, attack by 25%, final damage reduction by 35%, and resistance to ignore defense by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +40% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +25% |
| Aliados (incluye al propio si cumple) | Final Damage Reduction (`stat:final_damage_reduction`) | +35% |

**Hallazgos:**

- **N06.C03.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +30%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n07"></a>
## N07 — Christmas Mito

Identidad: `ninja:source_1351937620304728124`. [Definición guardada](../../data/intake/package/content/ninja_source_1351937620304728124.json).

### N07.C01 — BASE

**Texto original:**

> Decreases enemies' attack by 30%, fire, earth, and wind chakra enemies' control resistance and control rate by 15%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos | Attack (`stat:attack`) | -30% |
| Enemigos; Fuego, Tierra, Viento | Chakra (`stat:chakra`) | -15% |
| Enemigos; Fuego, Tierra, Viento | CC Resistance (`stat:control_resistance`) | -15% |
| Enemigos; Fuego, Tierra, Viento | Control Rate (`stat:control_rate`) | -15% |

**Hallazgos:**

- **N07.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -15% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N07.C02 — AW1

**Texto original:**

> Increases thunder chakra allies' CC resistance by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Trueno | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Trueno | CC Resistance (`stat:control_resistance`) | +25% |

**Hallazgos:**

- **N07.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n08"></a>
## N08 — Cyber Naruto

Identidad: `ninja:source_1351942793500819516`. [Definición guardada](../../data/intake/package/content/ninja_source_1351942793500819516.json).

### N08.C01 — BASE

**Texto original:**

> Decreases thunder chakra enemies' avoid injury by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; Trueno | Chakra (`stat:chakra`) | -30% |
| Enemigos; Trueno | Avoid Injury Rate (`stat:avoid_injury`) | -30% |

**Hallazgos:**

- **N08.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N08.C02 — BASE

**Texto original:**

> Decreases water chakra enemies' defenses by 40%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; Agua | Chakra (`stat:chakra`) | -40% |
| Enemigos; Agua | Physical Defense (`stat:physical_defense`) | -40% |
| Enemigos; Agua | Strategy Defense (`stat:strategy_defense`) | -40% |

**Hallazgos:**

- **N08.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -40% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N08.C03 — BASE

**Texto original:**

> Decreases fire chakra enemies' final damage reduction by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; Fuego | Chakra (`stat:chakra`) | -20% |
| Enemigos; Fuego | Final Damage Reduction (`stat:final_damage_reduction`) | -20% |

**Hallazgos:**

- **N08.C03.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -20% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n09"></a>
## N09 — Hiruko Sasori

Identidad: `ninja:source_1383018124906860677`. [Definición guardada](../../data/intake/package/content/ninja_source_1383018124906860677.json).

### N09.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' control rate by 30%, ignore defense by 35%, and punch rate by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Control Rate (`stat:control_rate`) | +30% |

**Hallazgos:**

- **N09.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N09.C01.2 — Modificadores omitidos:** Falta representar: Ignore Defense +35% y Punch Rate +25% para Tierra/Fuego/Trueno. Control Rate +30% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n10"></a>
## N10 — Hokage Candidate Danzo

Identidad: `ninja:source_1394654274012840076`. [Definición guardada](../../data/intake/package/content/ninja_source_1394654274012840076.json).

### N10.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' control resistance by 25%, and damage rate by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | CC Resistance (`stat:control_resistance`) | +25% |

**Hallazgos:**

- **N10.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N10.C01.2 — Modificadores omitidos:** Falta representar: Damage Rate +30% para Tierra/Fuego/Trueno. CC Resistance +25% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N10.C02 — BASE

**Texto original:**

> Decreases enemy vanguard and assaulters' attack by 30%, and supporters' attack by 40%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; roles: ASSAULTER, VANGUARD | Attack (`stat:attack`) | -30% |
| Enemigos; roles: SUPPORT, ASSAULTER, VANGUARD | Attack (`stat:attack`) | -40% |

**Hallazgos:**

- **N10.C02.1 — Destinatarios incorrectos:** El −40% de Attack destinado a supports se guarda para SUPPORT/ASSAULTER/VANGUARD. Assaulters/vanguards ya tienen −30% de la misma línea, por lo que el cálculo puede acumularles −70%. Revisar el destino del −40% como SUPPORT solamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N10.C03 — BASE

**Texto original:**

> Increases all allies' speed by 118%, hp by 30%, resistance to ignore defense by 30%, and attack by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +30% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +30% |

**Hallazgos:**

- **N10.C03.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +30%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n11"></a>
## N11 — Human Path Pain

Identidad: `ninja:source_1351944401437462682`. [Definición guardada](../../data/intake/package/content/ninja_source_1351944401437462682.json).

### N11.C01 — BASE

**Texto original:**

> Increases water, wind, and fire chakra allies' control rate and final damage by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Agua, Viento | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Agua, Viento | Control Rate (`stat:control_rate`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Agua, Viento | Final Damage (`stat:final_damage`) | +30% |

**Hallazgos:**

- **N11.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n12"></a>
## N12 — Hyakki Sasori

Identidad: `ninja:source_1351946562183364729`. [Definición guardada](../../data/intake/package/content/ninja_source_1351946562183364729.json).

### N12.C01 — BASE

**Texto original:**

> Increases thunder chakra allies' attack by 30% and punch rate by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Trueno | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Trueno | Attack (`stat:attack`) | +30% |

**Hallazgos:**

- **N12.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N12.C01.2 — Modificadores omitidos:** Falta representar: Punch Rate +20% para Trueno. Attack +30% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N12.C02 — BASE

**Texto original:**

> Decreases inactivated chakra enemies' immunity to cc by 20%, earth chakra enemies' avoid injury by 30%, and fire chakra enemies' dot damage by 30% (poison, ignite, power loss, orochi poison, vein damage, bleed, split, unification, safeguard, burst, scorching flame, incinerate each by 30% growth rate).

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos | Chakra (`stat:chakra`) | -20% |
| Enemigos; Tierra | Chakra (`stat:chakra`) | -30% |
| Enemigos; Tierra | Avoid Injury Rate (`stat:avoid_injury`) | -30% |
| Enemigos; Fuego | Chakra (`stat:chakra`) | -30% |

**Hallazgos:**

- **N12.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -20%, -30%, -30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N12.C02.2 — Mecánicas no representadas:** No se estructura la reducción del 20% de «immunity to cc» del grupo inactivated ni el componente de daño DoT −30% para enemigos de Fuego. Avoid Injury −30% a Tierra sí está. Resolver por separado el grupo inactivated, la normalización de CC y la mecánica de DoT con sus tipos.
- **N12.C02.3 — Destinatario por resolver:** La acción Chakra −20% del primer fragmento tiene ENEMY sin ninguna naturaleza: alcanza a todos los enemigos del contexto, en lugar de representar explícitamente el grupo «inactivated chakra enemies».

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n13"></a>
## N13 — Hyūga Neji

Identidad: `ninja:source_1351947773494296671`. [Definición guardada](../../data/intake/package/content/ninja_source_1351947773494296671.json).

### N13.C01 — BASE

**Texto original:**

> Decreases enemies' control rate by 30% and attack by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos | Control Rate (`stat:control_rate`) | -30% |
| Enemigos | Attack (`stat:attack`) | -30% |

**Hallazgos:**

- **N13.C01.1 — Candidato, sin error certificado:** La reducción de Control Rate enemigo sí existe. Este ninja se incluyó como candidato para revisar futuras equivalencias defensivas. No hay confirmación del usuario para convertirlo a CC Resistance propia/aliada; no clasificar la representación literal como fallo por analogía con Koji/Orochimaru.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n14"></a>
## N14 — Jiongu Kakuzu

Identidad: `ninja:source_1351935954864046214`. [Definición guardada](../../data/intake/package/content/ninja_source_1351935954864046214.json).

### N14.C01 — BASE

**Texto original:**

> Increases Eerth and wind chakra allies' avoid injury by 35%, and hp by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Viento | Chakra (`stat:chakra`) | +35% |
| Aliados (incluye al propio si cumple); Viento | Avoid Injury Rate (`stat:avoid_injury`) | +35% |

**Hallazgos:**

- **N14.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +35% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N14.C01.2 — Modificadores omitidos:** Falta representar: HP +20% en esta aura. Avoid Injury +35% sí está.
- **N14.C01.3 — Destinatario incompleto:** El selector solo contiene WIND. La errata «Eerth» no se interpreta como EARTH. Confirmar Tierra/Viento y documentar esa lectura manteniendo el original.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N14.C02 — BASE

**Texto original:**

> Increases thunder and fire chakra allies' damage rate by 40%, and punch rate by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Trueno | Chakra (`stat:chakra`) | +40% |
| Aliados (incluye al propio si cumple); Fuego, Trueno | Damage Rate (`stat:damage_rate`) | +40% |

**Hallazgos:**

- **N14.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +40% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N14.C02.2 — Modificadores omitidos:** Falta representar: Punch Rate +20% para Fuego/Trueno. Damage Rate +40% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N14.C03 — BASE

**Texto original:**

> Increases water chakra allies' defenses by 35%, and attack by 35%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua | Chakra (`stat:chakra`) | +35% |
| Aliados (incluye al propio si cumple); Agua | Physical Defense (`stat:physical_defense`) | +35% |
| Aliados (incluye al propio si cumple); Agua | Strategy Defense (`stat:strategy_defense`) | +35% |

**Hallazgos:**

- **N14.C03.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +35% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N14.C03.2 — Modificadores omitidos:** Falta representar: Attack +35% para Agua. Ambas defensas +35% sí están.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n15"></a>
## N15 — Kakashi (Kamui)

Identidad: `ninja:source_1494300025134518292`. [Definición guardada](../../data/intake/package/content/ninja_source_1494300025134518292.json).

### N15.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' defenses by 30%, and control resistance by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Physical Defense (`stat:physical_defense`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Strategy Defense (`stat:strategy_defense`) | +30% |

**Hallazgos:**

- **N15.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N15.C01.2 — Modificadores omitidos:** Falta representar: CC Resistance +25% para Tierra/Fuego/Trueno. Ambas defensas +30% sí están. Su CC propio y su aura para supports son otros efectos.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N15.C02 — BASE

**Texto original:**

> Increases all allies' speed by 118%, hp by 35%, attack by 30%, final damage reduction by 30%, and resistance to ignore defense by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +35% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +30% |
| Aliados (incluye al propio si cumple) | Final Damage Reduction (`stat:final_damage_reduction`) | +30% |

**Hallazgos:**

- **N15.C02.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +30%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n16"></a>
## N16 — Kashin Koji

Identidad: `ninja:source_1351940546137948191`. [Definición guardada](../../data/intake/package/content/ninja_source_1351940546137948191.json).

### N16.C01 — BASE

**Texto original:**

> Increases self hp by 150%, and crit damage resistance by 50%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Propio ninja | HP (`stat:hp`) | +150% |
| Propio ninja | Crit Damage (`stat:crit_damage`) | +50% |

**Hallazgos:**

- **N16.C01.1 — Estadística incorrecta:** Se guarda Crit Damage propio +50% donde el texto dice resistencia al daño crítico +50%. HP propio +150% sí está. La resistencia necesita su propia identidad o representación; no debe aumentar el daño crítico ofensivo.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N16.C02 — BASE

**Texto original:**

> Decreases enemies' attack by 30%, and control rate by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos | Attack (`stat:attack`) | -30% |
| Enemigos | Control Rate (`stat:control_rate`) | -25% |

**Hallazgos:**

- **N16.C02.1 — Decisión de normalización:** Control Rate enemigo −25% sí está guardado literalmente. Sin enemigos en el builder individual no aumenta la CC Resistance propia. El usuario indica su equivalencia defensiva con +25% de CC Resistance en estos casos. Definir el alcance elegido y evitar contar simultáneamente la reducción literal y su equivalente. No es un efecto perdido por el parser.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N16.C03 — BASE

**Texto original:**

> Increases all allies' speed by 116%, attack by 30%, final damage reduction by 30%, and resistance to ignore defense by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +116% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +30% |
| Aliados (incluye al propio si cumple) | Final Damage Reduction (`stat:final_damage_reduction`) | +30% |

**Hallazgos:**

- **N16.C03.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +20%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n17"></a>
## N17 — Kawaki

Identidad: `ninja:source_1351942057715044382`. [Definición guardada](../../data/intake/package/content/ninja_source_1351942057715044382.json).

### N17.C01 — BASE

**Texto original:**

> Increases water chakra allies' control rate and s.attack by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Agua | Control Rate (`stat:control_rate`) | +30% |
| Aliados (incluye al propio si cumple); Agua | S.Attack (`stat:s_attack`) | +30% |

**Hallazgos:**

- **N17.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n18"></a>
## N18 — Kimono Kurenai

Identidad: `ninja:source_1351933290550136873`. [Definición guardada](../../data/intake/package/content/ninja_source_1351933290550136873.json).

### N18.C01 — BASE

**Texto original:**

> Increases all allies' immunity to CC by 25%, and decreases enemy assaulters' and supporters' punch rate by 30%.

**Qué está guardado:**

No hay efectos estructurados para esta línea.

**Hallazgos:**

- **N18.C01.1 — Cláusula sin acciones:** La línea completa no genera acciones: faltan la representación de «immunity to CC +25%» aliado y Punch Rate −30% contra assaulters/supports enemigos. Confirmar la primera normalización a CC Resistance; la segunda tiene stat, porcentaje y roles explícitos.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n19"></a>
## N19 — Kurotsuchi

Identidad: `ninja:source_1351946726608736328`. [Definición guardada](../../data/intake/package/content/ninja_source_1351946726608736328.json).

### N19.C01 — BASE

**Texto original:**

> Decreases enemy supporters' control rate by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; roles: SUPPORT | Control Rate (`stat:control_rate`) | -20% |

**Hallazgos:**

- **N19.C01.1 — Candidato, sin error certificado:** La reducción de Control Rate enemigo sí existe. Este ninja se incluyó como candidato para revisar futuras equivalencias defensivas. No hay confirmación del usuario para convertirlo a CC Resistance propia/aliada; no clasificar la representación literal como fallo por analogía con Koji/Orochimaru.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n20"></a>
## N20 — Legend Madara

Identidad: `ninja:source_1363867265832980490`. [Definición guardada](../../data/intake/package/content/ninja_source_1363867265832980490.json).

### N20.C01 — BASE

**Texto original:**

> Increases water, earth, and fire chakra allies' control rate and punch rate by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Agua, Tierra | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Agua, Tierra | Control Rate (`stat:control_rate`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Agua, Tierra | Punch Rate (`stat:punch_rate`) | +30% |

**Hallazgos:**

- **N20.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n21"></a>
## N21 — Might Gai (Gate of Death)

Identidad: `ninja:source_1469306520519970848`. [Definición guardada](../../data/intake/package/content/ninja_source_1469306520519970848.json).

### N21.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' control rate by 30%, and punch rate by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Control Rate (`stat:control_rate`) | +30% |

**Hallazgos:**

- **N21.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N21.C01.2 — Modificadores omitidos:** Falta representar: Punch Rate +25% para Tierra/Fuego/Trueno. Control Rate +30% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n22"></a>
## N22 — Naruto (6-tails mode)

Identidad: `ninja:source_1503359563213050017`. [Definición guardada](../../data/intake/package/content/ninja_source_1503359563213050017.json).

### N22.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' control rate by 30%, and punch rate by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Control Rate (`stat:control_rate`) | +30% |

**Hallazgos:**

- **N22.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N22.C01.2 — Modificadores omitidos:** Falta representar: Punch Rate +25% para Tierra/Fuego/Trueno. Control Rate +30% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n23"></a>
## N23 — Orochimaru (Akatsuki)

Identidad: `ninja:source_1535242673688944792`. [Definición guardada](../../data/intake/package/content/ninja_source_1535242673688944792.json).

### N23.C01 — BASE

**Texto original:**

> Decreases enemies' attack by 35%, control rate by 25%, punch rate by 45%, and damage rate by 7%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos | Attack (`stat:attack`) | -35% |
| Enemigos | Control Rate (`stat:control_rate`) | -25% |
| Enemigos | Punch Rate (`stat:punch_rate`) | -45% |
| Enemigos | Damage Rate (`stat:damage_rate`) | -7% |

**Hallazgos:**

- **N23.C01.1 — Decisión de normalización:** Control Rate enemigo −25% sí está guardado literalmente. Sin enemigos en el builder individual no aumenta la CC Resistance propia. El usuario indica su equivalencia defensiva con +25% de CC Resistance en estos casos. Definir el alcance elegido y evitar contar simultáneamente la reducción literal y su equivalente. No es un efecto perdido por el parser.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N23.C02 — BASE

**Texto original:**

> Increases all allies' speed by 118%, hp by 40%, final damage reduction by 40%, resistance to ignore defense by 20%, attack by 35%, and defenses by 50%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +40% |
| Aliados (incluye al propio si cumple) | Final Damage Reduction (`stat:final_damage_reduction`) | +40% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +35% |
| Aliados (incluye al propio si cumple) | Physical Defense (`stat:physical_defense`) | +50% |
| Aliados (incluye al propio si cumple) | Strategy Defense (`stat:strategy_defense`) | +50% |

**Hallazgos:**

- **N23.C02.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +20%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n24"></a>
## N24 — Pain Animal Path

Identidad: `ninja:source_1351939089397710938`. [Definición guardada](../../data/intake/package/content/ninja_source_1351939089397710938.json).

### N24.C01 — BASE

**Texto original:**

> Increases thunder chakra nature allies' s.attack by 40% (can exceed cap), control rate by 30%, and final damage by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Trueno | Chakra (`stat:chakra`) | +40% |
| Aliados (incluye al propio si cumple); Trueno | S.Attack (`stat:s_attack`) | +40% |
| Aliados (incluye al propio si cumple); Trueno | Control Rate (`stat:control_rate`) | +30% |

**Hallazgos:**

- **N24.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +40% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N24.C01.2 — Modificadores omitidos:** Falta representar: Final Damage +30% para Trueno. S.Attack +40% y Control Rate +30% sí están.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N24.C02 — BASE

**Texto original:**

> Increases water chakra allies' defenses by 60%, final damage reduction by 25%, and avoid injury by 40%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua | Chakra (`stat:chakra`) | +60% |
| Aliados (incluye al propio si cumple); Agua | Physical Defense (`stat:physical_defense`) | +60% |
| Aliados (incluye al propio si cumple); Agua | Strategy Defense (`stat:strategy_defense`) | +60% |

**Hallazgos:**

- **N24.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +60% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N24.C02.2 — Modificadores omitidos:** Falta representar: Final Damage Reduction +25% y Avoid Injury +40% para Agua. Ambas defensas +60% sí están.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n25"></a>
## N25 — Reanimated Deidara

Identidad: `ninja:source_1351944766249500713`. [Definición guardada](../../data/intake/package/content/ninja_source_1351944766249500713.json).

### N25.C01 — BASE

**Texto original:**

> Increases water, earth, and wind chakra allies' control rate by 30%, and crit rate by 20% (can exceed cap).

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua, Tierra, Viento | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Agua, Tierra, Viento | Control Rate (`stat:control_rate`) | +30% |

**Hallazgos:**

- **N25.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N25.C01.2 — Modificadores omitidos:** Falta representar: Crit Rate +20% (can exceed cap) para Agua/Tierra/Viento. Control Rate +30% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n26"></a>
## N26 — Reanimated Hanzo

Identidad: `ninja:source_1351939429043798128`. [Definición guardada](../../data/intake/package/content/ninja_source_1351939429043798128.json).

### N26.C01 — BASE

**Texto original:**

> Increases water and fire chakra allies' damage rate by 30%, attack by 30%, defenses by 30%, and final damage reduction by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Agua | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Agua | Damage Rate (`stat:damage_rate`) | +30% |

**Hallazgos:**

- **N26.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N26.C01.2 — Modificadores omitidos:** Falta representar: Attack +30%, ambas defensas +30% y Final Damage Reduction +20% para Agua/Fuego. Damage Rate +30% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n27"></a>
## N27 — Reanimated Hidan

Identidad: `ninja:source_1351937905966448660`. [Definición guardada](../../data/intake/package/content/ninja_source_1351937905966448660.json).

### N27.C01 — AW1

**Texto original:**

> Increases fire and earth chakra allies' CC resistance by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Fuego, Tierra | CC Resistance (`stat:control_resistance`) | +25% |

**Hallazgos:**

- **N27.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n28"></a>
## N28 — Sai (Errant Knight)

Identidad: `ninja:source_1407337625219764324`. [Definición guardada](../../data/intake/package/content/ninja_source_1407337625219764324.json).

### N28.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' control resistance by 25%, and resistance to ignore defense by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | CC Resistance (`stat:control_resistance`) | +25% |

**Hallazgos:**

- **N28.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N28.C01.2 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +30%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n29"></a>
## N29 — Sakon Ukon

Identidad: `ninja:source_1351935529788379219`. [Definición guardada](../../data/intake/package/content/ninja_source_1351935529788379219.json).

### N29.C01 — BASE

**Texto original:**

> Increases fire chakra allies' attack by 50%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego | Chakra (`stat:chakra`) | +50% |
| Aliados (incluye al propio si cumple); Fuego | Attack (`stat:attack`) | +50% |

**Hallazgos:**

- **N29.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +50% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N29.C02 — BASE

**Texto original:**

> Increases earth chakra allies' defenses by 60% and final damage reduction by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Tierra | Chakra (`stat:chakra`) | +60% |
| Aliados (incluye al propio si cumple); Tierra | Physical Defense (`stat:physical_defense`) | +60% |
| Aliados (incluye al propio si cumple); Tierra | Strategy Defense (`stat:strategy_defense`) | +60% |

**Hallazgos:**

- **N29.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +60% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N29.C02.2 — Modificadores omitidos:** Falta representar: Final Damage Reduction +30% para aliados de Tierra. Ambas defensas +60% sí están.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N29.C03 — BASE

**Texto original:**

> Decreases wind chakra enemies' control rate by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; Viento | Chakra (`stat:chakra`) | -30% |
| Enemigos; Viento | Control Rate (`stat:control_rate`) | -30% |

**Hallazgos:**

- **N29.C03.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N29.C04 — BASE

**Texto original:**

> Decreases fire chakra enemies' attack by 50%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; Fuego | Chakra (`stat:chakra`) | -50% |
| Enemigos; Fuego | Attack (`stat:attack`) | -50% |

**Hallazgos:**

- **N29.C04.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -50% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n30"></a>
## N30 — Sasuke (Taka)

Identidad: `ninja:source_1546481101789208637`. [Definición guardada](../../data/intake/package/content/ninja_source_1546481101789208637.json).

### N30.C01 — BASE

**Texto original:**

> Increases all allies' speed by 118%, hp by 40%, attack by 30%, final damage by 25%, control resistance by 25%, defenses by 30%, and resistance to ignore defense by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +40% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +30% |
| Aliados (incluye al propio si cumple) | Final Damage (`stat:final_damage`) | +25% |
| Aliados (incluye al propio si cumple) | CC Resistance (`stat:control_resistance`) | +25% |
| Aliados (incluye al propio si cumple) | Physical Defense (`stat:physical_defense`) | +30% |
| Aliados (incluye al propio si cumple) | Strategy Defense (`stat:strategy_defense`) | +30% |

**Hallazgos:**

- **N30.C01.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +20%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n31"></a>
## N31 — Shikamaru Nara

Identidad: `ninja:source_1459202198096580812`. [Definición guardada](../../data/intake/package/content/ninja_source_1459202198096580812.json).

### N31.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' final damage by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Final Damage (`stat:final_damage`) | +30% |

**Hallazgos:**

- **N31.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n32"></a>
## N32 — Shizuka

Identidad: `ninja:source_1351932709391437925`. [Definición guardada](../../data/intake/package/content/ninja_source_1351932709391437925.json).

### N32.C01 — BASE

**Texto original:**

> Immune to 50% enemy control rate, 150% reflect rate, blind, and chaos.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Propio ninja | Reflect Resistance (`stat:reflect_resistance`) | +150% |

**Hallazgos:**

- **N32.C01.1 — Inmunidad propia omitida:** Falta CC Resistance propia +50%. Reflect Resistance +150% sí está. «enemy» entre el porcentaje y «control rate» impide reconocer la inmunidad al control.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n33"></a>
## N33 — Summer Pain

Identidad: `ninja:source_1351948300554735719`. [Definición guardada](../../data/intake/package/content/ninja_source_1351948300554735719.json).

### N33.C01 — BASE

**Texto original:**

> Increases water, fire, and thunder chakra allies' control resistance by 25%, and defenses by 50%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Agua, Trueno | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Fuego, Agua, Trueno | CC Resistance (`stat:control_resistance`) | +25% |

**Hallazgos:**

- **N33.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N33.C01.2 — Modificadores omitidos:** Falta representar: Physical Defense +50% y Strategy Defense +50% para Agua/Fuego/Trueno. CC Resistance +25% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N33.C02 — BASE

**Texto original:**

> Increases all allies' speed by 116%, hp by 30%, avoid injury by 30%, and strategy defense shield by 50%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +116% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +30% |
| Aliados (incluye al propio si cumple) | Avoid Injury Rate (`stat:avoid_injury`) | +30% |

**Hallazgos:**

- **N33.C02.1 — Shields no representados:** Falta Strategy Defense Shield +50% para todos los aliados. Speed +116%, HP +30% y Avoid Injury +30% sí están. Es una exclusión deliberada y debe distinguirse de Strategy Defense ordinaria.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n34"></a>
## N34 — Susano Itachi&Sasuke

Identidad: `ninja:source_1351953128878112869`. [Definición guardada](../../data/intake/package/content/ninja_source_1351953128878112869.json).

### N34.C01 — BASE

**Texto original:**

> Immune to enemies' control rate by 30%, penetration damage by 10%, chaos, charm, seal, death seed, and weakened state.

**Qué está guardado:**

No hay efectos estructurados para esta línea.

**Hallazgos:**

- **N34.C01.1 — Inmunidad propia omitida:** Falta CC Resistance propia +30%. El parser entiende «30% control rate», pero no «control rate by 30%». El aura universal +25% sí está en otra línea. Con la equivalencia indicada por el usuario, corresponde +55% para sí mismo y +25% a los demás aliados. Es un solo ninja/ID.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N34.C02 — BASE

**Texto original:**

> Increases water, earth, and thunder allies' avoid injury by 40%, and resistance to ignore defense by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua, Tierra, Trueno | Avoid Injury Rate (`stat:avoid_injury`) | +40% |

**Hallazgos:**

- **N34.C02.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +20%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n35"></a>
## N35 — Terumi Mei

Identidad: `ninja:source_1351947244949078026`. [Definición guardada](../../data/intake/package/content/ninja_source_1351947244949078026.json).

### N35.C01 — BASE

**Texto original:**

> Increases water chakra allies' damage rate by 40%, final damage by 30%, and defenses by 40%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua | Chakra (`stat:chakra`) | +40% |
| Aliados (incluye al propio si cumple); Agua | Damage Rate (`stat:damage_rate`) | +40% |

**Hallazgos:**

- **N35.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +40% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N35.C01.2 — Modificadores omitidos:** Falta representar: Final Damage +30% y ambas defensas +40% para Agua. Damage Rate +40% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n36"></a>
## N36 — Tsunade-Sakura (Summer)

Identidad: `ninja:source_1526990927174832210`. [Definición guardada](../../data/intake/package/content/ninja_source_1526990927174832210.json).

### N36.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' control rate by 30%, and punch rate by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +30% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Control Rate (`stat:control_rate`) | +30% |

**Hallazgos:**

- **N36.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +30% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N36.C01.2 — Modificadores omitidos:** Falta representar: Punch Rate +30% para Tierra/Fuego/Trueno. Control Rate +30% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n37"></a>
## N37 — Uchiha Hikari

Identidad: `ninja:source_1351950795557568573`. [Definición guardada](../../data/intake/package/content/ninja_source_1351950795557568573.json).

### N37.C01 — BASE

**Texto original:**

> Increases thunder, water, and earth allies' control resistance by 25%, defenses by 50%, and resistance to ignore defense by 45%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua, Tierra, Trueno | CC Resistance (`stat:control_resistance`) | +25% |
| Aliados (incluye al propio si cumple); Agua, Tierra, Trueno | Physical Defense (`stat:physical_defense`) | +50% |
| Aliados (incluye al propio si cumple); Agua, Tierra, Trueno | Strategy Defense (`stat:strategy_defense`) | +50% |

**Hallazgos:**

- **N37.C01.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +45%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.
- **N37.C01.2 — Aspectos comprobados:** CC Resistance +25% y ambas defensas +50% sí están, con WATER/EARTH/THUNDER. No hay Chakra inventado. La omisión detectada es el +45%; estar en contexto pendiente con una naturaleza no admitida no añade otro error.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n38"></a>
## N38 — Uchiha Madara (Moon's Eye)

Identidad: `ninja:source_1481677300767658074`. [Definición guardada](../../data/intake/package/content/ninja_source_1481677300767658074.json).

### N38.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' control resistance by 25%, and defenses by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | CC Resistance (`stat:control_resistance`) | +25% |

**Hallazgos:**

- **N38.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N38.C01.2 — Modificadores omitidos:** Falta representar: Physical Defense +20% y Strategy Defense +20% para Tierra/Fuego/Trueno. CC Resistance +25% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N38.C02 — BASE

**Texto original:**

> Increases all allies' speed by 118%, hp by 40%, attack by 25%, final damage reduction by 40%, and resistance to ignore defense by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +40% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +25% |
| Aliados (incluye al propio si cumple) | Final Damage Reduction (`stat:final_damage_reduction`) | +40% |

**Hallazgos:**

- **N38.C02.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +30%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n39"></a>
## N39 — Uchiha Sarada

Identidad: `ninja:source_1351953526049472674`. [Definición guardada](../../data/intake/package/content/ninja_source_1351953526049472674.json).

### N39.C01 — BASE

**Texto original:**

> Increases all allies' speed by 118%, hp by 40%, attack by 30%, final damage reduction by 30%, and resistance to ignore defense by 40%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +40% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +30% |
| Aliados (incluye al propio si cumple) | Final Damage Reduction (`stat:final_damage_reduction`) | +30% |

**Hallazgos:**

- **N39.C01.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +40%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n40"></a>
## N40 — Urashiki Ōtsutsuki

Identidad: `ninja:source_1351938243528232992`. [Definición guardada](../../data/intake/package/content/ninja_source_1351938243528232992.json).

### N40.C01 — BASE

**Texto original:**

> Decreases unactivated and earth chakra enemies' speed by 5%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; Tierra | Chakra (`stat:chakra`) | -5% |
| Enemigos; Tierra | Speed (`stat:speed`) | -5% |

**Hallazgos:**

- **N40.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -5% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N40.C01.2 — Destinatario por resolver:** El texto incluye también «unactivated»; el selector solo contiene EARTH. Decidir si se refiere a Nature NONE u otro estado, sin inferirlo solo de la traducción.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n41"></a>
## N41 — Utakata

Identidad: `ninja:source_1351946999146217552`. [Definición guardada](../../data/intake/package/content/ninja_source_1351946999146217552.json).

### N41.C01 — BASE

**Texto original:**

> Increases water chakra allies' defenses by 50% and immune control rate by 30%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua | Chakra (`stat:chakra`) | +50% |
| Aliados (incluye al propio si cumple); Agua | Physical Defense (`stat:physical_defense`) | +50% |
| Aliados (incluye al propio si cumple); Agua | Strategy Defense (`stat:strategy_defense`) | +50% |

**Hallazgos:**

- **N41.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +50% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N41.C01.2 — CC por normalizar:** Falta representar «immune control rate by 30%». Candidato: CC Resistance +30% para Agua; confirmar este wording. Ambas defensas +50% sí están.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N41.C02 — BASE

**Texto original:**

> Decreases fire and thunder chakra enemies' damage rate by 40%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Enemigos; Fuego, Trueno | Chakra (`stat:chakra`) | -40% |
| Enemigos; Fuego, Trueno | Damage Rate (`stat:damage_rate`) | -40% |

**Hallazgos:**

- **N41.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra -40% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n42"></a>
## N42 — Uzumaki Boruto

Identidad: `ninja:source_1351939668798734396`. [Definición guardada](../../data/intake/package/content/ninja_source_1351939668798734396.json).

### N42.C01 — BASE

**Texto original:**

> Increases wind chakra allies' avoid injury by 25%, water chakra allies' defenses by 40%, and fire chakra allies' final damage reduction by 20%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Viento | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Viento | Avoid Injury Rate (`stat:avoid_injury`) | +25% |
| Aliados (incluye al propio si cumple); Agua, Viento | Chakra (`stat:chakra`) | +40% |
| Aliados (incluye al propio si cumple); Agua, Viento | Physical Defense (`stat:physical_defense`) | +40% |
| Aliados (incluye al propio si cumple); Agua, Viento | Strategy Defense (`stat:strategy_defense`) | +40% |
| Aliados (incluye al propio si cumple); Fuego, Viento | Chakra (`stat:chakra`) | +20% |
| Aliados (incluye al propio si cumple); Fuego, Viento | Final Damage Reduction (`stat:final_damage_reduction`) | +20% |

**Hallazgos:**

- **N42.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25%, +40%, +20% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N42.C01.2 — Destinatarios incorrectos:** Defensas +40% para WATER se guardan para WATER/WIND; Final Damage Reduction +20% para FIRE se guarda para FIRE/WIND. El prefijo arrastra WIND desde la primera cláusula. Viento recibe bonos que el texto no le asigna. Avoid Injury +25% sí corresponde a WIND.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n43"></a>
## N43 — Uzumaki Kushina (Summer)

Identidad: `ninja:source_1351943094152597567`. [Definición guardada](../../data/intake/package/content/ninja_source_1351943094152597567.json).

### N43.C01 — BASE

**Texto original:**

> Increases water and thunder chakra allies' control rate by 10%, and crit rate by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua, Trueno | Chakra (`stat:chakra`) | +10% |
| Aliados (incluye al propio si cumple); Agua, Trueno | Control Rate (`stat:control_rate`) | +10% |

**Hallazgos:**

- **N43.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +10% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N43.C01.2 — Modificadores omitidos:** Falta representar: Crit Rate +25% para Agua/Trueno. Control Rate +10% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N43.C02 — BASE

**Texto original:**

> Increases fire, earth, and wind chakra allies' control rate by 25%, and hit rate by 50%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Viento | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Viento | Control Rate (`stat:control_rate`) | +25% |

**Hallazgos:**

- **N43.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N43.C02.2 — Modificadores omitidos:** Falta representar: Hit Rate +50% para Fuego/Tierra/Viento. Control Rate +25% sí está.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n44"></a>
## N44 — Uzumaki Menma

Identidad: `ninja:source_1351948016864722954`. [Definición guardada](../../data/intake/package/content/ninja_source_1351948016864722954.json).

### N44.C01 — BASE

**Texto original:**

> Increases thunder, earth, and water chakra allies' control immunity by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua, Tierra, Trueno | Chakra (`stat:chakra`) | +25% |

**Hallazgos:**

- **N44.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N44.C01.2 — CC por normalizar:** Solo se genera Chakra +25%. Falta representar «control immunity by 25%». Candidato: CC Resistance +25% para Trueno/Tierra/Agua; confirmar que expresa un porcentaje de resistencia, no un estado de inmunidad completa.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n45"></a>
## N45 — Warrior Sakura

Identidad: `ninja:source_1351940289958383636`. [Definición guardada](../../data/intake/package/content/ninja_source_1351940289958383636.json).

### N45.C01 — BASE

**Texto original:**

> Increases thunder, water, and wind chakra allies' control rate by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Agua, Viento, Trueno | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Agua, Viento, Trueno | Control Rate (`stat:control_rate`) | +25% |

**Hallazgos:**

- **N45.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N45.C02 — BASE

**Texto original:**

> Increases earth, fire, and water chakra allies' control resistance by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Agua, Tierra | Chakra (`stat:chakra`) | +25% |
| Aliados (incluye al propio si cumple); Fuego, Agua, Tierra | CC Resistance (`stat:control_resistance`) | +25% |

**Hallazgos:**

- **N45.C02.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +25% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

<a id="n46"></a>
## N46 — Xmas Temari

Identidad: `ninja:source_1450502498853851228`. [Definición guardada](../../data/intake/package/content/ninja_source_1450502498853851228.json).

### N46.C01 — BASE

**Texto original:**

> Increases earth, fire, and thunder chakra allies' defenses by 40% and control resistance by 25%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Chakra (`stat:chakra`) | +40% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Physical Defense (`stat:physical_defense`) | +40% |
| Aliados (incluye al propio si cumple); Fuego, Tierra, Trueno | Strategy Defense (`stat:strategy_defense`) | +40% |

**Hallazgos:**

- **N46.C01.1 — Chakra añadido/restado por error:** Se guardan acciones de Chakra +40% a partir de «chakra allies/enemies». Aquí Chakra pertenece al destinatario por naturaleza, no es una estadística que el texto modifique. Estas acciones sobran; las otras estadísticas se revisan separadamente.
- **N46.C01.2 — Modificadores omitidos:** Falta representar: CC Resistance +25% para Tierra/Fuego/Trueno. Ambas defensas +40% sí están.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

### N46.C02 — BASE

**Texto original:**

> Increases all allies' speed by 118%, hp by 40%, final damage reduction by 40%, resistance to ignore defense by 30%, and attack by 35%.

**Qué está guardado:**

| Destinatario guardado | Acción / stat | Valor |
| --- | --- | ---: |
| Aliados (incluye al propio si cumple) | Speed (`stat:speed`) | +118% |
| Aliados (incluye al propio si cumple) | HP (`stat:hp`) | +40% |
| Aliados (incluye al propio si cumple) | Final Damage Reduction (`stat:final_damage_reduction`) | +40% |
| Aliados (incluye al propio si cumple) | Attack (`stat:attack`) | +35% |

**Hallazgos:**

- **N46.C02.1 — Exclusión deliberada del importador:** Falta Resistance to Ignore Defense +30%. La stat existe en el registro, pero el parser descarta «resistance to» para evitar confundirla con Ignore Defense. Revisar su incorporación con el mismo destinatario de su cláusula; no falta evidencia del porcentaje.

- [ ] Revisado por Alex

**Tu valoración / corrección:** Pendiente.

**Otros errores que encuentres en este ninja:** Pendiente.

## Comportamiento contextual que no se clasifica como error

Un aura permanente por naturaleza puede aparecer en «Conditional / Requires Context» cuando el ninja actual no coincide con el selector o faltan destinatarios. El motor ya aplica los efectos que sí coinciden. Cambiar entre dos naturalezas admitidas mantiene el importe. No convertir un aura selectiva en un bonus universal por aparecer en esa sección.

Hikari conserva CC +25% y ambas defensas +50% para Agua/Tierra/Trueno. Summer Pain conserva una fuente que dice CC +25%, no +35%. Se mantienen esos valores para revisión.

## Nuevos hallazgos y decisiones posteriores

Las confirmaciones pueden registrarse en las fichas manteniendo los códigos. Los errores nuevos se añadirán con códigos nuevos. No se modificarán datos hasta autorizar esa fase.

Fuentes de comprobación: las definiciones enlazadas, sus `original_text`/`source_text` y `effects`, la evidencia en `data/intake/package/evidence/ninjas/`, el registro `data/reference/stats.json` y la conversión `tools/intake_pipeline.py`.
