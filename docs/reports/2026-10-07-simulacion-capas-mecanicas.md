# Simulación diagnóstica de capas mecánicas — 7 de octubre de 2026

**Estado: investigación aislada. No se han cambiado producto, scoring de producción, thresholds, UI ni tests de producto. No se ha hecho commit.**

La proyección por destinatario y los composites resuelven varias inconsistencias de lectura: HP deja de ser mitigación; AIR y reducción del DR enemigo se explican en una misma unidad; Anti-Control propio deja de confundirse con protección a aliados. Los resultados no demuestran una clasificación completa de valor de combate: ATK/DEF sigue siendo un vector con bandas de componentes como proxy, faltan coberturas y fórmulas, y las bandas actuales siguen midiendo posición relativa/exceso de plantilla.

## 1. Alcance, fuentes y reproducción

HEAD `087135d04df4f88c4847a0525dfd3695603e3852`. Paquete `unlimited-ninja-intake`, versión `2026.10.06-catalogue-fixes`. El índice de paquete declara revisión `0`: no es el número de revisión de la base SQLite. Se usa el mismo catálogo validado de la auditoría anterior: **81 Ninjas, MAX individual, Formation-aware/BASE**. Universo por role de origen: 13 Vanguard, 30 Assaulter y 38 Supporter. La comparación de bandas y axis pico de los 81 contra el JSON anterior pasa íntegramente.

Fuentes: [2026-10-06-auditoria-discovery-adicional.md](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/reports/2026-10-06-auditoria-discovery-adicional.md), su [2026-10-06-auditoria-discovery-adicional.json](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/reports/2026-10-06-auditoria-discovery-adicional.json), [42-strategic-signals-engine.md](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/42-strategic-signals-engine.md), [43-guided-discovery-ui.md](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/43-guided-discovery-ui.md), [ADR-044-strategic-signals-engine.md](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/adr/ADR-044-strategic-signals-engine.md), [ADR-045-guided-discovery-ui.md](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/docs/adr/ADR-045-guided-discovery-ui.md) y [análisis mecánico previo](C:/IA/STRATEGIC-PROFILES-ANALYSIS.md). Ese análisis contiene la transcripción de `Damage_formula_En.xlsx` y sus discrepancias abiertas con el motor. Esta segunda fase usa esa evidencia documentada; no pretende haber vuelto a verificar físicamente el libro Excel.

Se usan `load_catalogue`, `DiscoveryIndex`, `signals`, `evaluate`, `resolve_ninja`, `ninja_actor`, `target_candidates`, `control_rate_reduction`, `opponent_is_covered`, `CarrierSummary.with_nature`, `PopulationStats::new` y `normalize` reales. No se ha reimplementado el normalizador.

APIs y comportamiento: [profile.rs](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/profile.rs:598), [normalize.rs](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/normalize.rs:187), [carrier.rs](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/strategic/carrier.rs:62), [ninja_build.rs](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/ninja_build.rs:19), [lib.rs](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/lib.rs:351), [defensive.rs](C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/crates/engine/src/defensive.rs:17).

Runner y archivos intermedios, todos ignorados por Git: `target/mechanical-layer-audit-20261007/` contiene `Cargo.toml`, copia de `Cargo.lock`, `src/main.rs`, `prepare.py`, `analyze.py`, `report.py`, `raw.json`, `normalization-input.json`, `normalizations.json` y `analysis.json`. El ejecutable y las salidas de compilación están en `target/`. No son archivos de producto. El JSON final incluye los cuatro scripts, el manifiesto, hashes de entradas y comandos para reconstruirlos y repetir la simulación.

```powershell
$env:CARGO_TARGET_DIR = 'C:/Users/Alex/Documents/Codex/UnlimitedNinjaTool/target'
cargo run --offline --manifest-path target/mechanical-layer-audit-20261007/Cargo.toml
$env:PYTHONUTF8 = '1'
python target/mechanical-layer-audit-20261007/prepare.py
python target/mechanical-layer-audit-20261007/analyze.py
python target/mechanical-layer-audit-20261007/report.py
```

La copia del lockfile raíz es necesaria para repetir la resolución offline de dependencias ya presentes. No se instalaron dependencias ni se modificó el lockfile del producto.

## 2. Qué se ha simulado exactamente

Se conservan íntegros los atoms originales, su selector, disponibilidad, operación, canales, procedencia, signo y condiciones. El runner toma señales estáticas o dependientes de formación admitidas por BASE; conserva las inmunidades categóricas como información. EVENT, condiciones dinámicas, operaciones no certificadas y señales no cuantificables no reciben un número inventado. La ausencia de banda no equivale a ausencia de protección.

Para cada Ninja se enumeran seis Nature posibles, incluido None. Un destinatario real del catálogo debe cumplir todos los campos de `target_candidates`: role, gender, combat type, character ID, grupos, main flag y Nature. Se parte de los80 candidatos aliados distintos del origen y se retiran los incompatibles con la capacidad de role (por ejemplo, otro Vanguard si el origen ya ocupa ese puesto). Los adversarios recorren el catálogo y las seis Nature. Se agrupan contextos con exactamente el mismo conjunto de atoms aplicables: **523 celdas** distintas SELF/ALLIES × rival. Cada celda conserva una prueba y todas sus alternativas equivalentes.

No se suma la pasiva del aliado elegido. Su identidad y atributos sirven únicamente para comprobar el selector del Ninja de origen. No se incluyen equipo, Bloodlines, mejoras de cuenta ni el +10 CC Resistance universal externo de Supports. El +10 de Kakashi a Supports sí aparece porque es parte de su propio kit.

La mejor Nature es una hipótesis de discovery, no la Nature de una formación guardada. En una formación real se debe fijar la Nature real y resolver contra el rival real. Elegir una Nature no permite cambiar gender, role, identidad ni pertenencia a grupos. `include_self` tampoco anula los demás filtros. Un actor individual nunca se convierte en main character: el motor de formación actual modela cuatro Ninjas editables y el main como referencia informativa. Se conservan las señales exclusivas de main en el inventario, pero no se simula un quinto receptor ni se les atribuye cobertura ficticia.

### Proyecciones

| Lectura | Definición en este diagnóstico |
| --- | --- |
| SELF | Contribución del propio kit que alcanza al origen con una Nature concreta, más suppression contra un rival compatible. |
| ALLIES | Mejor contribución del kit a un aliado distinto, con identidad, role y Nature compatibles, más suppression contra el mismo rival. **Existencial**, no garantía de cobertura de todos los aliados. |
| TEAM_PAIR | SELF AND un aliado, con rival común. Ayuda a separar beneficio propio y ajeno. |
| TEAM | SELF AND tres aliados distintos, con una misma celda de rival y capacidades reales: como máximo 1 Vanguard, 2 Assaulters y 3 Supports, cuatro miembros en total. Banda del miembro peor cubierto. Para Tanking AND Anti-Control, ambos deben llegar a High en cada miembro en el mismo contexto. |
| ANY / current All | Resultado de producción sin filtro de lens. Se conserva como referencia; no se deriva un nuevo ANY para esconder incompatibilidades entre contextos. |

TEAM también es existencial: se encuentra una formación hipotética compatible, no se presume que la del usuario ya lo sea. No certifica que una misma Nature enemiga cubra a todos los enemigos de una formación rival heterogénea. La prueba guarda el rival compatible común y no simula una batalla completa.

Los máximos por métrica se publican por separado con su contexto. Para Tanking/Damage y para cada query AND se evalúa una celda coherente; no se unen máximos obtenidos con Nature o rivales incompatibles. La celda óptima de Tanking puede diferir de la de Anti-Control, y ese contraste permanece visible.

## 3. Capas, unidades, suelo y normalización

La referencia para daño **directo** es:

`(ATK − DEF) × (DR − AIR) × skill growth × (1 + (fury − 100)/400) × (1 + FDI − FDR) × crit`.

DR/AIR defensivo nominal = `AIR del receptor − cambio del DR enemigo`; ofensivo nominal = `DR del receptor − cambio del AIR enemigo`. Final Damage defensivo nominal = `FDR del receptor − cambio del FD enemigo`; ofensivo nominal = `FD del receptor − cambio del FDR enemigo`. Se suman únicamente acciones aditivas que coexisten en la celda. Se mantienen débitos propios: Karin, por ejemplo, conserva HP −25. Las magnitudes son puntos porcentuales del diferencial o incremento HP del kit, nunca porcentajes de reducción del daño final.

**Suelo y sensibilidad.** Según la referencia Excel documentada, DR y AIR tienen suelo cero; la rebaja enemiga de FDR tiene suelo cero. Un beneficio nominal `X AIR + Y DR suppression` aporta realmente `X + min(Y, DR_previo)` en el tramo sin otros cambios que activen el suelo; si DR previo ≥Y, conserva X+Y. En general la variación se expresa con `max(0, base + cambio)`, no con una base arbitraria. Para `FD +X / Enemy FDR −Y`, la contribución es `X + min(Y, FDR_previo)` bajo ese suelo. Si la fuente de supresión ya agotó el FDR rival, el resto se pierde. No se ha certificado un suelo del diferencial final `DR−AIR`, un cap de éxito CC ni toda la interacción con cambios negativos propios de FDR. No se trasladan automáticamente a todos los débitos propios las restricciones de una reducción causada por el rival.

Las poblaciones siguientes clasifican **capacidad nominal en el tramo aplicable**. No se inventan DR/FDR absolutos rivales para simular clipping, daño residual, daño cero, turnos sobrevividos ni probabilidad de CC. Los resultados requieren mostrar el scope y esta condición de tramo antes de interpretarlos como impacto efectivo de una batalla.

ATK/DEF se representa como vector: DEF físico y estratégico, Enemy ATK suppression, Weaken Enemy ATK, refuerzo ATK, Enemy DEF suppression, Ignore DEF y protección a bypass. **Nunca se calcula DEF50+EnemyATK35=85.** Para tener una comparación operativa incompleta, la banda de esta capa es el mejor componente cubierto usando sus poblaciones actuales. En JSON lleva `CURRENT_COMPONENT_BAND_PROXY`. Conserva la fragmentación por stat/scope actual y no demuestra una equivalencia mecánica completa ni permite ordenar dos vectores de manera total. DEF físico y estratégico no son dos capas independientes.

Una métrica futura defendible sería la variación del término `(A−D)` para valores absolutos explícitos del atacante y defensor, operaciones y reglas de Ignore/Resist conocidas. Como función paramétrica puede estudiarse sin una base universal; **no puede dar ahora una magnitud única por Ninja**. No se adopta.

### Poblaciones homogéneas de diagnóstico

Para cada proyección y métrica hay una observación por Ninja: su máximo compatible nominal. `n` cuenta contribuyentes positivos; universo =81. Los ceros no se introducen artificialmente en la mediana. Scope y disponibilidad permanecen en la evidencia del valor; no parten el benchmark de magnitud mecánica, aunque sí condicionan dónde existe ese valor. Una aura muy limitada puede tener el mismo número y banda que una universal; esto es una limitación explícita que deberá acompañarse de cobertura, no una afirmación de igual valor estratégico.

Se reutilizan exactamente los parámetros de producción: percentiles 35/60/80/93%, ratios 0.75/1/1.25/1.6, shrinkage n₀=3, rare≤3, template modal≥60% del universo, prevalencia universal≥80%, Tukey k=1.5 y Exceptional condicionado por percentile. High exige ratio estrictamente mayor que1. Con template, solo el exceso positivo sobre baseline participa en los percentiles; el ratio sigue referenciado a la mediana original. **No se han cambiado thresholds**, pero sí la definición y el contenido de estas poblaciones experimentales.

| Proyección | Magnitud | n positivos | Universo | Mediana | Template |
| --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 81 | 81 | 90 | MEDIAN 90 |
| SELF | dr_offensive | 81 | 81 | 100 | MEDIAN 100 |
| SELF | fd_defensive | 18 | 81 | 30 | ninguna |
| SELF | fd_offensive | 29 | 81 | 30 | ninguna |
| SELF | cc_resistance | 62 | 81 | 55 | ninguna |
| SELF | hp | 76 | 81 | 90 | MEDIAN 90 |
| ALLIES | dr_defensive | 46 | 81 | 35 | ninguna |
| ALLIES | dr_offensive | 52 | 81 | 30 | ninguna |
| ALLIES | fd_defensive | 21 | 81 | 30 | ninguna |
| ALLIES | fd_offensive | 28 | 81 | 30 | ninguna |
| ALLIES | cc_resistance | 32 | 81 | 25 | ninguna |
| ALLIES | hp | 71 | 81 | 35 | MEDIAN 35 |

Esto preserva una limitación semántica central: SELF DR/AIR tiene señal en 81/81 y mediana90, por lo que 90 recibe None aunque aporte mucha AIR. SELF Damage DR/AIR tiene baseline100. None significa «no destaca sobre la plantilla de esta población», no «no mitiga/no hace daño». Cambiar de ejes a capas no elimina esa decisión del normalizador.

### Breadth conceptual

Se cuentan tres capas independientes fuertes usando High existente. Tres → `Generalist (3 layers)`; dos → `Dual-layer`; una Very High/Exceptional con segunda como máximo Moderate → `Specialist`; una High → `Single strong layer`. Son descriptores experimentales, sin nomenclatura definitiva. La banda total toma el pico de capa y **no recibe el lift automático** de cuatro ejes de producción: trasladar ese lift a tres capas requeriría una decisión nueva. HP y counters no crean una capa fuerte adicional. En empates se usan número de capas fuertes, bandas de capas, fuerza normalizada y orden determinista; el tie-break no es un peso estratégico calibrado.

## 4. Inventario real de Final Damage y protección de capas

No hay atoms estructurados de `Enemy Final Damage Increase Down` en este snapshot Ninja: el composite defensivo queda limitado a FDR propio/aura. No se inventa su contraparte. Sí hay tres fuentes permanentes de `Enemy FDR Down`, todas Formation por selector: Naruko −30 a hombres; Cyber Naruto −20 a enemigos Fire; Baryon Naruto −30 a Assaulters/Vanguards. No hay una supresión universal estructurada de FDR. `final_damage_received`/Corrosion no se convierte en Enemy FDR Down: la equivalencia y el suelo siguen abiertos en el análisis de referencia.

| Ninja | Proyección | FD propio kit | FDR suprimido | Composite | Band | Nature receptor | Rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Uzumaki Naruko | SELF | 0 | 30 | 30 | Moderate | sin Nature | MALE/Supporter/sin Nature |
| Uzumaki Naruko | ALLIES | 40 | 30 | 70 | Exceptional | sin Nature | MALE/Supporter/sin Nature |
| Cyber Naruto | SELF | 20 | 20 | 40 | Very High | sin Nature | FEMALE/Supporter/Fire |
| Cyber Naruto | ALLIES | 20 | 20 | 40 | Very High | sin Nature | FEMALE/Supporter/Fire |
| Baryon Naruto | SELF | 0 | 30 | 30 | Moderate | sin Nature | MALE/Vanguard/sin Nature |
| Baryon Naruto | ALLIES | 0 | 30 | 30 | Moderate | sin Nature | MALE/Vanguard/sin Nature |

Naruko llega a70 para un aliado masculino compatible:40FD+30FDR enemigo, pero solo30 para sí misma. Cyber Naruto:20FD+20FDR=40, Self/Allies Very High. Baryon:30 de supresión, sin FD adicional, Moderate. Estos valores nominales requieren suficiente FDR previo para que se aplique toda la reducción.

### Robustness sin puntos adicionales

| Counter estructurado | Asociación defendible | Tratamiento del diagnóstico |
| --- | --- | --- |
| Resistance to Ignore Defense | Protege el uso de DEF en ATK/DEF; el motor documenta neutralización punto por punto de Ignore DEF. | Presencia, valor, selector y cobertura contextual; no se añade a la banda. Mucha RID con poca DEF no convierte por sí sola en tanque. |
| Attack Reduction Resistance | Protege la contribución ofensiva basada en ATK. | Información de robustness de ATK, sin lift Tanking. Forma cuantitativa incompleta. |
| Pierce Resistance | Canal Pierce separado; no protege automáticamente FDR/AIR del daño directo. | Canal adicional con regla disputada Excel/motor; sin convertirla en mitigación directa. |
| Reflect Resistance | Daño reflejado, canal separado. | Información complementaria. 150 es plantilla común, no nueva capa de mitigación directa. |
| CC Immunity | Protege contra controles categóricos concretos. | Lista por control, alcance y disponibilidad; no se convierte en CC Resistance numérica universal. |
| Debuff Immunity | Puede proteger una capa si bloquea el debuff que la degrada. | Solo asociación específica si está estructurada; no inferir que cualquier inmunidad protege todas las capas. |
| Protection/Shield bypass, Anti-aid, Anti-sustain | Bypass ofensivo / canales auxiliares. | No son refuerzo defensivo propio ni puntos Tanking. |

No hay stat estructurado de «Resistance to Ignore Damage Reduction» que permita adjudicar esa protección a AIR/FDR. No se inventa a partir de texto. Shields, bloqueo, dodge, aid, curación, crit y otros mecanismos quedan como evidencia auxiliar, fuera de las tres capas principales; que esta simulación baje Tanking no certifica que esas protecciones no existan o valgan poco.

| Axis counter | Ninjas proveedores | Atoms Static/Formation |
| --- | --- | --- |
| ANTI_AID | 3 | 3 |
| ANTI_SUSTAIN | 3 | 3 |
| ATK_REDUCTION_RESIST | 10 | 10 |
| CC_IMMUNITY | 78 | 135 |
| DEBUFF_IMMUNITY | 74 | 118 |
| PIERCE_RES | 6 | 6 |
| PROTECTION_BYPASS | 37 | 65 |
| REFLECT_RES | 59 | 59 |
| RESIST_IGNORE_DEF | 21 | 23 |
| SHIELD_BYPASS | 2 | 2 |

## 5. Casos prioritarios de Tanking: actual vs capas

En los siguientes traces, las tres capas corresponden a una misma celda óptima de Tanking. Los máximos HP/CC separados pueden usar otra Nature y no se añaden a ese pico. El vector ATK/DEF conserva los valores originales por componente; el número de un counter no entra en la fórmula ni en la banda.

### Shodai Hokage · Assaulter

Actual `High → HP`; shape `DUAL`. Diagnóstico: SELF **Exceptional**, ALLIES **Exceptional**, TEAM **Exceptional**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | DR_AIR | 140 · Exceptional | Moderate (proxy) | 30 · Moderate | Specialist | sin Nature | sin Nature |
| ALLIES | DR_AIR | 70 · Exceptional | Moderate (proxy) | 30 · Moderate | Specialist | sin Nature | sin Nature |

Vector SELF: ENEMY_ATK_DOWN [Moderate]: 30 (stat:attack); WEAKEN_ENEMY_ATK [Moderate]: 10 (stat:weaken_enemy_attack).

Robustness/counters en esa celda SELF: sin counter numérico; inmunidades categóricas: mechanic:death_seed, mechanic:freeze, mechanic:weakened_state. No modifican la banda.

El caso 40 AIR +30 Enemy DR Down existe aquí: Allies70, mediana35, n46, p bruto96.74%, p shrunk93.88%, ratio2 → **Exceptional**. Self incluye además AIR propio70:140. Es Specialist DR/AIR, con FDR30 Moderate y ATK suppression30 Moderate. No se fuerza Very High para ajustarlo al ejemplo esperado. El beneficio es universal frente a categorías del catálogo, sujeto al suelo DR. Este resultado depende también del normalizador y no equivale a «daño recibido reducido un140%».

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 140 | 81 | 90 | 99.38% | 95.12% | 1.55556 | Exceptional | Very High | 1/81 | 1/30 |
| SELF | fd_defensive | 30 | 18 | 30 | 50.00% | 50.00% | 1 | Moderate | Moderate | 6–13/18 | 1–4/4 |
| SELF | hp | 100 | 76 | 90 | 75.66% | 45.95% | 1.11111 | Moderate | Moderate | 11–27/76 | 4–11/28 |
| ALLIES | dr_defensive | 70 | 46 | 35 | 96.74% | 93.88% | 2 | Exceptional | Very High | 1–3/46 | 1–2/12 |
| ALLIES | fd_defensive | 30 | 21 | 30 | 50.00% | 50.00% | 1 | Moderate | Moderate | 6–16/21 | 1–4/4 |
| ALLIES | hp | 40 | 71 | 35 | 74.65% | 40.91% | 1.14286 | Moderate | Moderate | 7–30/71 | 3–11/25 |

### Hashirama-Madara · Assaulter

Actual `Very High → DEF`; shape `SPECIALIST`. Diagnóstico: SELF **Very High**, ALLIES **High**, TEAM **High**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | ATK_DEF | 110 · Moderate | Very High (proxy) | 0 · None | Specialist | Fire | sin Nature |
| ALLIES | DR_AIR | 40 · High | Moderate (proxy) | 0 · None | Single strong layer | Fire | sin Nature |

Vector SELF: DEF [Very High]: 80 (stat:defense), 35 (stat:defense); ENEMY_ATK_DOWN [Moderate]: 30 (stat:attack).

Robustness/counters en esa celda SELF: REFLECT_RES 150; inmunidades categóricas: mechanic:s_super_dodge, mechanic:death_seed, mechanic:poisonous_wind, mechanic:weakened_state. No modifican la banda.

Es otro kit, no una variante equivalente de Shodai. SELF DR/AIR110 =70AIR propio+40aura compatible; Allies40. **No contiene Enemy DR Down30** ni FDR en estas señales. DEF propio80 es Very High en su población actual; aura DEF35 sigue separada en el vector. Carrier puede mostrar115 de DEF aditivo, pero aquí no se convierte en una suma con EnemyATK30 ni en una métrica mecánica absoluta. Tanking Self Very High deriva del proxy DEF, no del composite DR/AIR110 Moderate. HP175 queda aparte.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 110 | 81 | 90 | 80.86% | 58.54% | 1.22222 | Moderate | High | 14–18/81 | 4/30 |
| SELF | fd_defensive | 0 | 18 | 30 | — | — | — | None | None | — | — |
| SELF | hp | 175 | 76 | 90 | 98.03% | 91.89% | 1.94444 | Very High | Very High | 2/76 | 1/28 |
| ALLIES | dr_defensive | 40 | 46 | 35 | 66.30% | 65.31% | 1.14286 | High | High | 10–22/46 | 3–4/12 |
| ALLIES | fd_defensive | 0 | 21 | 30 | — | — | — | None | None | — | — |
| ALLIES | hp | 35 | 71 | 35 | 50.70% | — | — | None | None | 31–40/71 | 12–16/25 |

### Uchiha Madara (Moon's Eye) · Supporter

Actual `Exceptional → ENEMY_DR_DOWN`; shape `GENERALIST`. Diagnóstico: SELF **Very High**, ALLIES **Very High**, TEAM **Very High**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | FINAL_DAMAGE | 115 · High | High (proxy) | 40 · Very High | Generalist (3 layers) | Fire | sin Nature |
| ALLIES | FINAL_DAMAGE | 40 · High | High (proxy) | 40 · Very High | Generalist (3 layers) | sin Nature | sin Nature |

Vector SELF: ENEMY_ATK_DOWN [High]: 35 (stat:attack); DEF [Minor]: 20 (stat:defense).

Robustness/counters en esa celda SELF: RESIST_IGNORE_DEF 30; inmunidades categóricas: mechanic:death_seed, mechanic:charm, mechanic:imprison. No modifican la banda.

Self DR/AIR115 =75AIR+40EnemyDR; Allies40 =supresión. FDR40 Very High en ambos. ATK/DEF combina EnemyATK35 High y DEF20 a Fire/Earth/Lightning Minor, con RID30 universal como robustness. Tres capas High+: **Generalist**, banda Very High por pico FDR, frente a Exceptional actual por breadth de cuatro ejes que incluía HP. CC70 propio es High; aura a aliados25 Moderate. Puede ser fuerte en mitigación para sí y aliados y aun así no pasar Team Anti-Control High.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 115 | 81 | 90 | 87.65% | 71.95% | 1.27778 | High | High | 8–13/81 | 4–8/38 |
| SELF | fd_defensive | 40 | 18 | 30 | 88.89% | 83.33% | 1.33333 | Very High | High | 1–4/18 | 1–4/9 |
| SELF | hp | 100 | 76 | 90 | 75.66% | 45.95% | 1.11111 | Moderate | Moderate | 11–27/76 | 4–12/35 |
| ALLIES | dr_defensive | 40 | 46 | 35 | 66.30% | 65.31% | 1.14286 | High | Moderate | 10–22/46 | 6–13/25 |
| ALLIES | fd_defensive | 40 | 21 | 30 | 90.48% | 85.42% | 1.33333 | Very High | High | 1–4/21 | 1–4/9 |
| ALLIES | hp | 40 | 71 | 35 | 74.65% | 40.91% | 1.14286 | Moderate | Moderate | 7–30/71 | 2–11/33 |

### Orochimaru (Akatsuki) · Supporter

Actual `Very High → ENEMY_ATK_DOWN`; shape `GENERALIST`. Diagnóstico: SELF **Very High**, ALLIES **Very High**, TEAM **Very High**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | FINAL_DAMAGE | 82 · None | High (proxy) | 40 · Very High | Dual-layer | sin Nature | sin Nature |
| ALLIES | FINAL_DAMAGE | 7 · Minor | High (proxy) | 40 · Very High | Dual-layer | sin Nature | sin Nature |

Vector SELF: ENEMY_ATK_DOWN [High]: 35 (stat:attack); DEF [High]: 50 (stat:defense).

Robustness/counters en esa celda SELF: RESIST_IGNORE_DEF 20; inmunidades categóricas: mechanic:charm, mechanic:death_seed, mechanic:weakened_state, mechanic:poisonous_wind. No modifican la banda.

ATK/DEF: DEF50 a todo el equipo y EnemyATK35, ambos High; dos stats en una sola capa. RID20 universal protege DEF, no añade puntos. DR/AIR:Self82=75AIR+7EnemyDR, Allies7. FDR40 Very High → primaria Final Damage; **Dual-layer** (ATK/DEF y FD), no generalista por cuatro stats. Enemy ControlRate25 universal → CC propia25 Minor / Allies25 Moderate. Conserva señales de bypass y reflect aparte.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 82 | 81 | 90 | 46.30% | — | — | None | None | 44/81 | 24/38 |
| SELF | fd_defensive | 40 | 18 | 30 | 88.89% | 83.33% | 1.33333 | Very High | High | 1–4/18 | 1–4/9 |
| SELF | hp | 100 | 76 | 90 | 75.66% | 45.95% | 1.11111 | Moderate | Moderate | 11–27/76 | 4–12/35 |
| ALLIES | dr_defensive | 7 | 46 | 35 | 1.09% | 4.08% | 0.2 | Minor | Minor | 46/46 | 25/25 |
| ALLIES | fd_defensive | 40 | 21 | 30 | 90.48% | 85.42% | 1.33333 | Very High | High | 1–4/21 | 1–4/9 |
| ALLIES | hp | 40 | 71 | 35 | 74.65% | 40.91% | 1.14286 | Moderate | Moderate | 7–30/71 | 2–11/33 |

### Kyūbi Minato · Supporter

Actual `Minor → HP`; shape `PEAK`. Diagnóstico: SELF **None**, ALLIES **None**, TEAM **None**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | — | 65 · None | None (proxy) | 0 · None | No distinguishing layer | Water | sin Nature |
| ALLIES | — | 0 · None | None (proxy) | 0 · None | No distinguishing layer | sin Nature | sin Nature |

Vector SELF: Sin componentes numéricos cubiertos.

Robustness/counters en esa celda SELF: REFLECT_RES 150; inmunidades categóricas: mechanic:super_dodge, mechanic:s_super_dodge, mechanic:disable, mechanic:death_seed. No modifican la banda.

Self AIR65 no supera template90: no capa de mitigación distintiva en esta lectura, Tanking None. Esto no niega sus65AIR. Sí emerge Damage DR/AIR135=75DR propio+60EnemyAIR; Allies60 por supresión universal → Very High. La aura DR30 exige `group:ninja:kushina`: los actores actuales del catálogo no llevan esa membership, incluido Kushina Summer, cuyo groups está vacío. Se conserva la señal, pero no se finge un receptor ni se la suma al máximo. Es una incertidumbre de cobertura/datos para revisar; no se corrige aquí. TEAM Damage Very High procede de la supresión, no de esa aura.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 65 | 81 | 90 | 20.37% | — | — | None | None | 62–68/81 | 30–34/38 |
| SELF | fd_defensive | 0 | 18 | 30 | — | — | — | None | None | — | — |
| SELF | hp | 90 | 76 | 90 | 42.11% | — | — | None | None | 35–54/76 | 15–25/35 |
| ALLIES | dr_defensive | 0 | 46 | 35 | — | — | — | None | None | — | — |
| ALLIES | fd_defensive | 0 | 21 | 30 | — | — | — | None | None | — | — |
| ALLIES | hp | 30 | 71 | 35 | 22.54% | — | — | None | None | 41–70/71 | 15–33/33 |

### Jugo Sage · Vanguard

Actual `High → HP`; shape `DUAL`. Diagnóstico: SELF **Moderate**, ALLIES **Moderate**, TEAM **Moderate**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | ATK_DEF | 90 · None | Moderate (proxy) | 0 · None | Peak below High | sin Nature | sin Nature |
| ALLIES | ATK_DEF | 30 · Minor | Moderate (proxy) | 30 · Moderate | Peak below High | sin Nature | sin Nature |

Vector SELF: ENEMY_ATK_DOWN [Moderate]: 30 (stat:attack).

Robustness/counters en esa celda SELF: REFLECT_RES 150; inmunidades categóricas: mechanic:seal, mechanic:death_seed, mechanic:super_dodge, mechanic:s_super_dodge, mechanic:weakened_state, mechanic:charm. No modifican la banda.

HP140 Self /40 Allies no levanta Tanking. Self DR90=60AIR+30TEAM AIR queda en template; FDR30 alcanza solo Assaulters/Supports, **no al Vanguard Jugo**. Allies FDR30 es Moderate en la población mecánica n21med30; era High en su población cualificada de origen. EnemyATK30 Moderate es la mejor otra capa. Self/Allies Tanking Moderate; CC60 Self High, Allies0. Jugo sale de la query diagnóstica por Tanking, sin invalidar su gran HP o una formación donde reciba mitigación externa.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 90 | 81 | 90 | 51.23% | — | — | None | None | 39–41/81 | 9/13 |
| SELF | fd_defensive | 0 | 18 | 30 | — | — | — | None | None | — | — |
| SELF | hp | 140 | 76 | 90 | 95.39% | 86.49% | 1.55556 | Very High | Moderate | 4/76 | 3/13 |
| ALLIES | dr_defensive | 30 | 46 | 35 | 29.35% | 30.61% | 0.857143 | Minor | Minor | 26–40/46 | 7–9/9 |
| ALLIES | fd_defensive | 30 | 21 | 30 | 50.00% | 50.00% | 1 | Moderate | Moderate | 6–16/21 | 1–5/8 |
| ALLIES | hp | 40 | 71 | 35 | 74.65% | 40.91% | 1.14286 | Moderate | None | 7–30/71 | 4–8/13 |

### Otsutsuki Jigen · Assaulter

Actual `Very High → HP`; shape `SPECIALIST`. Diagnóstico: SELF **Moderate**, ALLIES **Moderate**, TEAM **Moderate**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | ATK_DEF | 60 · None | Moderate (proxy) | 0 · None | Peak below High | Water | sin Nature |
| ALLIES | ATK_DEF | 20 · Minor | Moderate (proxy) | 0 · None | Peak below High | Water | sin Nature |

Vector SELF: ENEMY_ATK_DOWN [Moderate]: 30 (stat:attack).

Robustness/counters en esa celda SELF: RESIST_IGNORE_DEF 30, ATK_REDUCTION_RESIST 9, REFLECT_RES 150; inmunidades categóricas: mechanic:super_dodge, mechanic:s_super_dodge, mechanic:death_seed, mechanic:poisonous_wind, mechanic:weakened_state. No modifican la banda.

Tanking actual Very High tiene pico HP de aura45. Sin HP: ATK suppression30 Moderate; Self DR60 no destaca, aura AIR20 limitada a su grupo no alcanza al propio Jigen, FDR0. Self/Allies Tanking Moderate. HP105Self/45Allies y CC80=55+25 compatible siguen como fortalezas separadas. RID30 compatible y Attack Reduction Resistance9 propio no elevan Tanking.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 60 | 81 | 90 | 11.11% | — | — | None | None | 69–76/81 | 24–26/30 |
| SELF | fd_defensive | 0 | 18 | 30 | — | — | — | None | None | — | — |
| SELF | hp | 105 | 76 | 90 | 87.50% | 70.27% | 1.16667 | High | High | 10/76 | 3/28 |
| ALLIES | dr_defensive | 20 | 46 | 35 | 6.52% | 9.18% | 0.571429 | Minor | Minor | 42–45/46 | 11–12/12 |
| ALLIES | fd_defensive | 0 | 21 | 30 | — | — | — | None | None | — | — |
| ALLIES | hp | 45 | 71 | 35 | 92.25% | 78.79% | 1.28571 | High | High | 6/71 | 2/25 |

### Karin (Guyver) · Vanguard

Actual `Very High → HP`; shape `DUAL`. Diagnóstico: SELF **Minor**, ALLIES **High**, TEAM **Minor**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | DR_AIR | 100 · Minor | Minor (proxy) | 0 · None | Peak below High | Fire | sin Nature |
| ALLIES | DR_AIR | 40 · High | Minor (proxy) | 0 · None | Single strong layer | sin Nature | sin Nature |

Vector SELF: ENEMY_ATK_DOWN [Minor]: 20 (stat:attack).

Robustness/counters en esa celda SELF: REFLECT_RES 150; inmunidades categóricas: mechanic:super_dodge, mechanic:s_super_dodge, mechanic:death_seed, mechanic:weakened_state, mechanic:poisonous_wind. No modifican la banda.

Self HP85=60SELF+50TEAM−25SELF; la penalización no desaparece. Tanking Self Minor viene de DR/AIR100=75SELF−15SELF+40TEAM, frente a Allies40 High. FDR defensivo0; FD30 es ofensivo. El HP de equipo50 Very High no la convierte en tanque propio ni Team. El pico HP50 Very High de producción ocultaba la diferencia del destinatario y el débito.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 100 | 81 | 90 | 64.20% | 25.61% | 1.11111 | Minor | None | 27–32/81 | 6–7/13 |
| SELF | fd_defensive | 0 | 18 | 30 | — | — | — | None | None | — | — |
| SELF | hp | 85 | 76 | 90 | 28.29% | — | — | None | None | 55/76 | 9/13 |
| ALLIES | dr_defensive | 40 | 46 | 35 | 66.30% | 65.31% | 1.14286 | High | Moderate | 10–22/46 | 3–5/9 |
| ALLIES | fd_defensive | 0 | 21 | 30 | — | — | — | None | None | — | — |
| ALLIES | hp | 50 | 71 | 35 | 96.48% | 87.88% | 1.42857 | Very High | Moderate | 1–5/71 | 1–3/13 |

### Utakata · Supporter

Actual `High → DEF`; shape `DUAL`. Diagnóstico: SELF **High**, ALLIES **High**, TEAM **High**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | ATK_DEF | 105 · Moderate | High (proxy) | 0 · None | Single strong layer | Water | Fire |
| ALLIES | ATK_DEF | 40 · High | High (proxy) | 0 · None | Dual-layer | Water | Fire |

Vector SELF: DEF [High]: 40 (stat:defense), 50 (stat:defense).

Robustness/counters en esa celda SELF: RESIST_IGNORE_DEF 40; inmunidades categóricas: mechanic:super_dodge, mechanic:freeze, mechanic:wind_bound, mechanic:death_seed. No modifican la banda.

Vector DEF propio40 y aura Water50, ambos High en sus poblaciones; RID40 es propio. DR/AIR máximo105=65AIR+40EnemyDR contra rivales Fire/Lightning. Allies40 High contra esos rivales. Aura CC30 Water llega también a Utakata si se elige Water, pero Self30 globalMinor frente a Allies30 globalHigh. No tiene una señal CC SELF independiente. Es protección fuerte a aliados compatibles, con poca resistencia propia frente al benchmark Self.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 105 | 81 | 90 | 72.84% | 42.68% | 1.16667 | Moderate | Minor | 19–26/81 | 12–15/38 |
| SELF | fd_defensive | 0 | 18 | 30 | — | — | — | None | None | — | — |
| SELF | hp | 110 | 76 | 90 | 90.13% | 75.68% | 1.22222 | High | High | 7–9/76 | 3/35 |
| ALLIES | dr_defensive | 40 | 46 | 35 | 66.30% | 65.31% | 1.14286 | High | Moderate | 10–22/46 | 6–13/25 |
| ALLIES | fd_defensive | 0 | 21 | 30 | — | — | — | None | None | — | — |
| ALLIES | hp | 50 | 71 | 35 | 96.48% | 87.88% | 1.42857 | Very High | Very High | 1–5/71 | 1/33 |

### Hyūga Neji · Supporter

Actual `High → AIR`; shape `PEAK`. Diagnóstico: SELF **Moderate**, ALLIES **High**, TEAM **Moderate**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | ATK_DEF | 110 · Moderate | Moderate (proxy) | 0 · None | Peak below High | sin Nature | sin Nature |
| ALLIES | DR_AIR | 40 · High | Moderate (proxy) | 0 · None | Single strong layer | sin Nature | sin Nature |

Vector SELF: ENEMY_ATK_DOWN [Moderate]: 30 (stat:attack).

Robustness/counters en esa celda SELF: sin counter numérico; inmunidades categóricas: mechanic:chaos, mechanic:charm, mechanic:death_seed, mechanic:seal. No modifican la banda.

Self DR110=70AIR+40TEAM AIR → Moderate; Allies40 → High. Enemy ControlRate−30 universal está certificado por el motor: cuenta como30CC defensiva en ambos. Self30 Minor, Allies30 High. En producción su población de tres contribuidores trataba esa reducción como Rare/None: el nuevo benchmark mecánico de Allies sí permite distinguir su protección al equipo.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 110 | 81 | 90 | 80.86% | 58.54% | 1.22222 | Moderate | Moderate | 14–18/81 | 9–11/38 |
| SELF | fd_defensive | 0 | 18 | 30 | — | — | — | None | None | — | — |
| SELF | hp | 95 | 76 | 90 | 59.87% | 13.51% | 1.05556 | Minor | Minor | 28–34/76 | 13–14/35 |
| ALLIES | dr_defensive | 40 | 46 | 35 | 66.30% | 65.31% | 1.14286 | High | Moderate | 10–22/46 | 6–13/25 |
| ALLIES | fd_defensive | 0 | 21 | 30 | — | — | — | None | None | — | — |
| ALLIES | hp | 35 | 71 | 35 | 50.70% | — | — | None | Minor | 31–40/71 | 12–14/33 |

### Sakon Ukon · Supporter

Actual `Exceptional → ENEMY_ATK_DOWN`; shape `GENERALIST`. Diagnóstico: SELF **Very High**, ALLIES **Exceptional**, TEAM **Very High**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | DR_AIR | 135 · Very High | Very High (proxy) | 30 · Moderate | Dual-layer | Earth | sin Nature |
| ALLIES | DR_AIR | 70 · Exceptional | Very High (proxy) | 30 · Moderate | Dual-layer | Earth | sin Nature |

Vector SELF: DEF [Very High]: 60 (stat:defense).

Robustness/counters en esa celda SELF: REFLECT_RES 150; inmunidades categóricas: mechanic:seal, mechanic:charm, mechanic:death_seed. No modifican la banda.

Self DR135=65AIR+40aura+30EnemyDR; Allies70 → Exceptional. DEF60 y FDR30 necesitan receptor Earth. EnemyATK−50 necesita rival Fire, y EnemyCCRate−30 rival Wind. **Fire y Wind no coexisten en un único rival**: la celda óptima Tanking dual puede usar Fire; la query Anti-Control usa Wind, y no añade a esa celda los50ATK suprimidos de Fire. Aun así DR/AIR queda fuerte y la query Allies entra. No se universaliza su protección CC30 contra rivales de otra Nature.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 135 | 81 | 90 | 97.53% | 91.46% | 1.5 | Very High | Very High | 2–3/81 | 1/38 |
| SELF | fd_defensive | 30 | 18 | 30 | 50.00% | 50.00% | 1 | Moderate | Moderate | 6–13/18 | 6–7/9 |
| SELF | hp | 90 | 76 | 90 | 42.11% | — | — | None | None | 35–54/76 | 15–25/35 |
| ALLIES | dr_defensive | 70 | 46 | 35 | 96.74% | 93.88% | 2 | Exceptional | Very High | 1–3/46 | 1/25 |
| ALLIES | fd_defensive | 30 | 21 | 30 | 50.00% | 50.00% | 1 | Moderate | Moderate | 6–16/21 | 6–7/9 |
| ALLIES | hp | 30 | 71 | 35 | 22.54% | — | — | None | None | 41–70/71 | 15–33/33 |

### Awakened Mitsuki · Supporter

Actual `Exceptional → ENEMY_DR_DOWN`; shape `GENERALIST`. Diagnóstico: SELF **Very High**, ALLIES **Very High**, TEAM **Very High**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | DR_AIR | 125 · Very High | High (proxy) | 35 · High | Generalist (3 layers) | Fire | sin Nature |
| ALLIES | DR_AIR | 50 · Very High | High (proxy) | 35 · High | Generalist (3 layers) | sin Nature | sin Nature |

Vector SELF: ENEMY_ATK_DOWN [High]: 40 (stat:attack).

Robustness/counters en esa celda SELF: RESIST_IGNORE_DEF 30, PIERCE_RES 20; inmunidades categóricas: mechanic:charm, mechanic:weakened_state, mechanic:death_seed. No modifican la banda.

Self DR125 y Allies50 Very High, FDR35 High y EnemyATK40 cualificado High forman tres capas fuertes. Generalist3layers con pico Very High. CC55Self Moderate global /Very High dentro de Supports y25Allies Moderate. La nueva forma preserva diversidad de capas, sin convertir HP40 de aura en una cuarta capa.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 125 | 81 | 90 | 92.59% | 81.71% | 1.38889 | Very High | Very High | 6–7/81 | 3/38 |
| SELF | fd_defensive | 35 | 18 | 30 | 75.00% | 71.43% | 1.16667 | High | Moderate | 5/18 | 5/9 |
| SELF | hp | 100 | 76 | 90 | 75.66% | 45.95% | 1.11111 | Moderate | Moderate | 11–27/76 | 4–12/35 |
| ALLIES | dr_defensive | 50 | 46 | 35 | 84.78% | 82.65% | 1.42857 | Very High | Very High | 6–9/46 | 3–5/25 |
| ALLIES | fd_defensive | 35 | 21 | 30 | 78.57% | 75.00% | 1.16667 | High | Moderate | 5/21 | 5/9 |
| ALLIES | hp | 40 | 71 | 35 | 74.65% | 40.91% | 1.14286 | Moderate | Moderate | 7–30/71 | 2–11/33 |

### Kakashi (Kamui) · Assaulter

Actual `Very High → ENEMY_DR_DOWN`; shape `SPECIALIST`. Diagnóstico: SELF **High**, ALLIES **High**, TEAM **High**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | DR_AIR | 115 · High | Moderate (proxy) | 30 · Moderate | Single strong layer | Fire | sin Nature |
| ALLIES | DR_AIR | 40 · High | Moderate (proxy) | 30 · Moderate | Single strong layer | sin Nature | sin Nature |

Vector SELF: ENEMY_ATK_DOWN [Moderate]: 30 (stat:attack); WEAKEN_ENEMY_ATK [Moderate]: 10 (stat:weaken_enemy_attack); DEF [Minor]: 30 (stat:defense).

Robustness/counters en esa celda SELF: RESIST_IGNORE_DEF 30, REFLECT_RES 150; inmunidades categóricas: mechanic:super_dodge, mechanic:s_super_dodge, mechanic:death_seed, mechanic:imprison, mechanic:weakened_state. No modifican la banda.

Self DR115 High y Allies40 High por EnemyDR suppression; FDR30 Moderate. SelfCC80=55+25 compatible, AlliesCC35=25Nature+10Support del propio kit. Una formación con Kakashi Assaulter y tres Supports Fire/Earth/Lightning recibe esos35, con Self80, y ambos perfiles High+ en un contexto común. Es la única prueba Team de cuatro miembros de esta query. El +10 no es la mejora general externa de Supports prohibida en esta simulación.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 115 | 81 | 90 | 87.65% | 71.95% | 1.27778 | High | High | 8–13/81 | 3/30 |
| SELF | fd_defensive | 30 | 18 | 30 | 50.00% | 50.00% | 1 | Moderate | Moderate | 6–13/18 | 1–4/4 |
| SELF | hp | 95 | 76 | 90 | 59.87% | 13.51% | 1.05556 | Minor | Minor | 28–34/76 | 12–14/28 |
| ALLIES | dr_defensive | 40 | 46 | 35 | 66.30% | 65.31% | 1.14286 | High | High | 10–22/46 | 3–4/12 |
| ALLIES | fd_defensive | 30 | 21 | 30 | 50.00% | 50.00% | 1 | Moderate | Moderate | 6–16/21 | 1–4/4 |
| ALLIES | hp | 35 | 71 | 35 | 50.70% | — | — | None | None | 31–40/71 | 12–16/25 |

### 6th Mizukage Chojuro · Assaulter

Actual `High → HP`; shape `PEAK`. Diagnóstico: SELF **Very High**, ALLIES **Exceptional**, TEAM **Very High**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | DR_AIR | 135 · Very High | Moderate (proxy) | 0 · None | Specialist | Water | Fire |
| ALLIES | DR_AIR | 70 · Exceptional | Moderate (proxy) | 0 · None | Specialist | Water | Fire |

Vector SELF: ENEMY_ATK_DOWN [Moderate]: 30 (stat:attack); DEF [Moderate]: 30 (stat:defense).

Robustness/counters en esa celda SELF: REFLECT_RES 150; inmunidades categóricas: mechanic:freeze, mechanic:death_seed, mechanic:weakened_state. No modifican la banda.

Otra subida relevante tras separar HP: Self DR135=65AIR+40Water aura+30EnemyDR a rivalesFire; Allies70. Self Very High /Allies Exceptional. Es un ejemplo de Nature propia y enemiga diferentes pero compatibles (Water receptor, Fire rival). El valor no se extrapola a rivales de otra Nature ni convierte su EnemyCCResistance−30 ofensivo en resistencia propia.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 135 | 81 | 90 | 97.53% | 91.46% | 1.5 | Very High | High | 2–3/81 | 2/30 |
| SELF | fd_defensive | 0 | 18 | 30 | — | — | — | None | None | — | — |
| SELF | hp | 100 | 76 | 90 | 75.66% | 45.95% | 1.11111 | Moderate | Moderate | 11–27/76 | 4–11/28 |
| ALLIES | dr_defensive | 70 | 46 | 35 | 96.74% | 93.88% | 2 | Exceptional | Very High | 1–3/46 | 1–2/12 |
| ALLIES | fd_defensive | 0 | 21 | 30 | — | — | — | None | None | — | — |
| ALLIES | hp | 40 | 71 | 35 | 74.65% | 40.91% | 1.14286 | Moderate | Moderate | 7–30/71 | 3–11/25 |

### Reanimated Hidan · Supporter

Actual `High → HP`; shape `PEAK`. Diagnóstico: SELF **High**, ALLIES **Very High**, TEAM **High**.

| Proyección | Principal | DR/AIR | ATK/DEF | Final Damage | Shape | Nature receptor | Nature rival testigo |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | DR_AIR | 115 · High | None (proxy) | 15 · Minor | Single strong layer | sin Nature | sin Nature |
| ALLIES | DR_AIR | 50 · Very High | None (proxy) | 15 · Minor | Specialist | sin Nature | sin Nature |

Vector SELF: Sin componentes numéricos cubiertos.

Robustness/counters en esa celda SELF: PIERCE_RES 30; inmunidades categóricas: mechanic:seal, mechanic:blind, mechanic:death_seed. No modifican la banda.

Self DR115=65AIR+50EnemyDR contra un Assaulter; Allies50 Very High. Su kit reduce DR25 a Vanguard,50 a Assaulter y30 a Support: son tres alternativas por role, no75/105 acumulables sobre un único adversario. Este es uno de los casos de pico HP actual que conserva mitigación High+ por otra vía. La evidencia contiene cada selector y el rival testigo.

| Proyección | Magnitud | Valor | n | Mediana | p bruto | p shrunk | Ratio | Global | Within-role | Posición global | Posición role |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SELF | dr_defensive | 115 | 81 | 90 | 87.65% | 71.95% | 1.27778 | High | High | 8–13/81 | 4–8/38 |
| SELF | fd_defensive | 15 | 18 | 30 | 2.78% | 9.52% | 0.5 | Minor | Minor | 18/18 | 9/9 |
| SELF | hp | 130 | 76 | 90 | 94.08% | 83.78% | 1.44444 | Very High | Very High | 5/76 | 1/35 |
| ALLIES | dr_defensive | 50 | 46 | 35 | 84.78% | 82.65% | 1.42857 | Very High | Very High | 6–9/46 | 3–5/25 |
| ALLIES | fd_defensive | 15 | 21 | 30 | 2.38% | 8.33% | 0.5 | Minor | Minor | 21/21 | 9/9 |
| ALLIES | hp | 40 | 71 | 35 | 74.65% | 40.91% | 1.14286 | Moderate | Moderate | 7–30/71 | 2–11/33 |

### Madara frente a Orochimaru: qué puede defenderse sin sumar porcentajes

Ambos suprimen35ATK enemigo universal. Oro refuerza DEF50 universal y Madara20 condicionado a Fire/Earth/Lightning; Oro tiene RID20 y Madara30 universales. Oro ofrece mayor refuerzo DEF, Madara más neutralización de Ignore DEF: no hay dominancia total independiente del rival. RID30 frente a IgnoreDEF50 deja20 de bypass; RID20 deja30, según la regla documentada punto por punto. Eso no determina cuánto daño se ahorra sin conocer DEF absoluta y el resto de capas.

Ambos alcanzan proxy ATK/DEF High. Madara además usa DR/AIR115 High y FDR40 Very High: tres capas. Oro usa DR/AIR82 por debajo de plantilla y FDR40 Very High: dos capas. Esta diferencia es mecánicamente legible, aunque la banda proxy ATK/DEF todavía arrastra las poblaciones independientes del scorer anterior.

## 6. Separación HP / Survivability y comparación con la primera auditoría

La auditoría anterior encontró22 Tanking High+ con pico HP y16 que perdían High al retirar únicamente HP. Esta simulación cambia además destinatario, poblaciones y composites: **no se atribuye todo el delta a eliminar HP**. De esos22, solo4 conservan SELF Tanking High+ y5 conservan ALLIES High+;18 pierden SELF High+. Jugo, Warrior Sakura, Orochimaru from Boruto y Karin conservaban High en la eliminación simple de HP, pero ahora bajan SELF al evaluar mitigación por capas/poblaciones; Shodai sube a Exceptional y Chojuro/Hidan tienen composites fuertes que antes no se sumaban.

HP se muestra como incremento neto del kit, no como HP absoluto, tiempo de supervivencia ni daño evitado. Sus bandas diagnósticas tienen benchmark propio de HP efectivo Self/Allies. No se calcula eHP=HP/daño ni se lo introduce como breadth auxiliar. Esa interacción necesita mitigación residual y canal/rival conocido.

| Ninja | Actual Tanking | Anterior sin HP | Capas SELF | Capas ALLIES | HP efectivo SELF | HP aportado ALLIES |
| --- | --- | --- | --- | --- | --- | --- |
| Otsutsuki Jigen | Very High | Moderate | Moderate | Moderate | 105 · High | 45 · High |
| Shodai Hokage | High | High | Exceptional | Exceptional | 100 · Moderate | 40 · Moderate |
| Jugo Sage | High | High | Moderate | Moderate | 140 · Very High | 40 · Moderate |
| Boa Hancock | High | None | None | None | 50 · None | 30 · None |
| 7th hokage & shadow | High | Moderate | Moderate | Moderate | 40 · None | 40 · Moderate |
| Reanimated Hidan | High | Minor | High | Very High | 130 · Very High | 40 · Moderate |
| Uzumaki Boruto | High | High | Very High | Very High | 40 · None | 40 · Moderate |
| Warrior Sakura | High | High | Moderate | Moderate | 160 · Very High | 50 · Very High |
| Warlord Sakura | High | Moderate | Moderate | Moderate | 110 · High | 50 · Very High |
| 6th Mizukage Chojuro | High | Moderate | Very High | Exceptional | 100 · Moderate | 40 · Moderate |
| Uzumaki Kushina (Summer) | High | None | None | None | 100 · Moderate | 40 · Moderate |
| Human Path Pain | High | Minor | Minor | Minor | 100 · Moderate | 40 · Moderate |
| Kusanagi Kyo | High | Moderate | Minor | Minor | 100 · Moderate | 40 · Moderate |
| Hayate&Yugao | High | Moderate | None | None | 100 · Moderate | 40 · Moderate |
| Orochimaru from Boruto | High | High | Moderate | Moderate | 100 · Moderate | 40 · Moderate |
| Indra&Ashura | High | Moderate | Moderate | Moderate | 100 · Moderate | 40 · Moderate |
| Mitarashi Anko | High | Moderate | Moderate | Moderate | 100 · Moderate | 40 · Moderate |
| Uchiha Sarada | High | Moderate | Moderate | Moderate | 100 · Moderate | 40 · Moderate |
| Karin (Guyver) | Very High | High | Minor | High | 85 · None | 50 · Very High |
| Shikamaru Nara | High | Moderate | Moderate | Moderate | 100 · Moderate | 40 · Moderate |
| Might Gai (Gate of Death) | High | Moderate | Minor | Minor | 100 · Moderate | 40 · Moderate |
| Sasuke (Taka) | High | Moderate | Moderate | Moderate | 100 · Moderate | 40 · Moderate |

## 7. Anti-Control: origen, efecto propio y referencia por role

Para el componente CC directo se comprueba el total aditivo Self de cada Nature contra `CarrierSummary.with_nature`; se obtiene el mismo mejor compatible que `CarrierSummary.best` para las auras cubiertas. Luego se añade únicamente Enemy Control Rate Down certificado por `control_rate_reduction` y por `opponent_is_covered` en el rival de la celda. No se transforma Enemy CC Resistance Down en defensa: sigue siendo Control ofensivo. No se asigna una cifra a inmunidades categóricas ni se afirma una probabilidad de CC residual.

La auditoría anterior tenía n57/med55 para Carrier directo. Aquí n62/med55 al añadir las equivalencias defensivas certificadas. Entre Supports eran15 con Carrier CC directo positivo; ahora son19/med25 tras incluir las supresiones. No confundir esos conjuntos con los **cuatro Supports con CC Resistance SELF explícita**.

| Ninja | Role | Anti actual | SELF efectivo /global | Posición global | Within-role | Posición role | ALLIES /global | TEAM AND |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Uchiha Madara (Moon's Eye) | Supporter | Moderate | 70 · High | 14–15/62 | Very High | 1/19 | 25 · Moderate | Moderate |
| Utakata | Supporter | High | 30 · Minor | 47–50/62 | High | 5–8/19 | 30 · High | Minor |
| Hyūga Neji | Supporter | None | 30 · Minor | 47–50/62 | High | 5–8/19 | 30 · High | Minor |
| Sakon Ukon | Supporter | None | 30 · Minor | 47–50/62 | High | 5–8/19 | 30 · High | Minor |
| Jugo Sage | Vanguard | High | 60 · High | 16–17/62 | None | 6–7/13 | 0 · None | None |
| Daiguren Toshiro | Assaulter | Very High | 75 · Very High | 11–13/62 | Minor | 8/30 | 0 · None | None |
| Terumi Mei | Supporter | Minor | 30 · Minor | 47–50/62 | High | 5–8/19 | 0 · None | None |
| Susano Itachi&Sasuke | Supporter | Moderate | 55 · Moderate | 18–38/62 | Very High | 2–3/19 | 25 · Moderate | Moderate |
| Awakened Mitsuki | Supporter | Moderate | 55 · Moderate | 18–38/62 | Very High | 2–3/19 | 25 · Moderate | Moderate |
| Hashirama-Madara | Assaulter | Moderate | 80 · Very High | 1–10/62 | Moderate | 1–7/30 | 25 · Moderate | Moderate |
| Otsutsuki Jigen | Assaulter | Moderate | 80 · Very High | 1–10/62 | Moderate | 1–7/30 | 25 · Moderate | Moderate |
| Warrior Sakura | Vanguard | Moderate | 80 · Very High | 1–10/62 | High | 1–3/13 | 25 · Moderate | Moderate |
| 7-tail Fuu | Assaulter | Moderate | 80 · Very High | 1–10/62 | Moderate | 1–7/30 | 25 · Moderate | Moderate |
| Hokage Candidate Danzo | Assaulter | Moderate | 80 · Very High | 1–10/62 | Moderate | 1–7/30 | 25 · Moderate | Moderate |
| Sai (Errant Knight) | Vanguard | Moderate | 80 · Very High | 1–10/62 | High | 1–3/13 | 25 · Moderate | Moderate |
| Awakened Kawaki | Assaulter | Moderate | 80 · Very High | 1–10/62 | Moderate | 1–7/30 | 35 · Very High | Moderate |
| Kakashi (Kamui) | Assaulter | Moderate | 80 · Very High | 1–10/62 | Moderate | 1–7/30 | 35 · Very High | Very High |

Madara:45SELF+25Fire/Earth/Lightning=70. Global n62med55, posición14–15/62, p bruto77.42%, p shrunk76.15%, ratio1.2727: **High**. Entre38 Supports,19 contribuyentes positivos: puesto1/19, med25, p bruto97.37%, p shrunk90.91%, ratio2.8: **Very High**, no Exceptional por shrinkage. Su Anti-Control de producción Moderate proviene de atoms separados; Carrier.best70 ya existe como dato, pero no alimenta las bandas actuales. Team sigue Moderate porque aura25 a aliados no destaca a High.

Utakata:0CC SELF explícita; aura Water30 alcanza al propio Ninja si elige Water. Su30Self es globalMinor y withinSupportsHigh, mientras30Allies es globalHigh. Neji:sin aura CC directa;30EnemyCCRateDown universal se proyecta defensivamente, con las mismas bandas30SelfMinor/30AlliesHigh. Sakon:30 solo contra enemigoWind, no contra Fire o toda formación rival. Jugo:60SelfHigh,0Allies. Daiguren:75SelfVeryHigh global,0Allies; sus75 no se descartan por compararlo con Supports ni se inflan con bonos externos.

Los cuatro Supports con CC SELF explícita: Terumi Mei30; Susano Itachi&Sasuke30; Awakened Mitsuki30; Madara45. Los máximos compatibles respectivos son30,55,55,70. Madara ocupa también el primer puesto entre esos cuatro; la población mecánica de19 Supports cubre además auras alcanzables y suppression.

| Role origen | Universo | SELF CC n /mediana | ALLIES CC n /mediana | Template SELF |
| --- | --- | --- | --- | --- |
| Supporter | 38 | 19 / 25 | 18 / 25 | ninguna |
| Assaulter | 30 | 30 / 55 | 8 / 25 | {'baseline': 55.0, 'kind': 'MEDIAN', 'share': 1.0} |
| Vanguard | 13 | 13 / 60 | 6 / 25 | {'baseline': 60.0, 'kind': 'MEDIAN', 'share': 1.0} |

### Resultado inesperado de within-role

El benchmark secundario conserva las reglas de template. Todos los Assaulters aportan CC Self:baseline55, solo9 excedentes positivos. Daiguren75 es posición8/30, ratio1.36, pero su exceso20 está por debajo de la concentración80 (exceso25):p del exceso16.67%, shrunk25% → Minor dentro del role. Jugo60 coincide con template Vanguard60 → None. Shodai70 pasa de High global a Minor dentro de Assaulters. **Within-role no es una garantía de uplift ni sinónimo de percentil puro de toda la distribución.** Antes de producción hay que decidir si una etiqueta «among role» debe mostrar este mismo scorer o solo posición/percentil claramente nombrados.

El JSON incluye las66 poblaciones completas:48 de Self/Allies × seis magnitudes × global/role y18 de Allies por role receptor. Role de origen y role receptor son contextos distintos; no se los mezcla. En especial Jugo solo da FDR a roles Assaulter/Supporter y Kakashi CC35 a Supports compatibles. Filtrar por role origen utiliza las bandas globales ya calculadas.

## 8. Query Tanking + Anti-Control High: actual y proyecciones

Referencia exacta: Ninja, Tanking AND Anti-Control, High or better, Awakening Max, Formation-aware, Point of view All. Producción sigue devolviendo **Jugo Sage y Utakata**, no Yugito. Sus perfiles actuales son TankingHigh/AntiHigh. No se ha alterado la query.

`All` usa un request sin lens: admite todos los atoms del tier y construye ejes, pico y breadth sobre ese conjunto. No toma el máximo entre tres perfiles lens ni calcula resistencia Carrier acumulada como score. Puede unir varias lentes para un lift y permitir que la aura de equipo cumpla Anti-Control aunque el Carrier propio tenga poca resistencia. La consulta AND puede satisfacerse con señales de destinatarios/contextos distintos. La copy «Everything it gives to itself, allies and against enemies» describe la procedencia, pero puede sugerir un beneficio propio/equipo completo que la implementación no garantiza. Formación-aware admite Static+Formation y conserva el selector; no encuentra ni valida por sí sola una formación compatible. Guaranteed solo Static; Potential añade Event/Conditional sin convertirlos en siempre activos. El detalle íntegro de selectores y availability actual está en la primera auditoría.

| Lectura | Resultados diagnósticos High AND High en contexto común |
| --- | --- |
| CURRENT_ANY | Jugo Sage, Utakata |
| SELF | Shodai Hokage, Uzumaki Boruto, Hashirama-Madara, Hokage Candidate Danzo, Uchiha Madara (Moon's Eye), Kakashi (Kamui), Hinata (Soccer Star) |
| ALLIES | Sakon Ukon, Utakata, Hyūga Neji, Kakashi (Kamui) |
| TEAM_PAIR | Kakashi (Kamui) |
| TEAM_FORMATION_4 | Kakashi (Kamui) |

| Ninja | ANY actual T/AC | SELF T/AC | ALLIES T/AC | TEAM AND mínimo |
| --- | --- | --- | --- | --- |
| Jugo Sage | High / High → entra | Moderate / High → no entra | Moderate / None → no entra | None → no entra |
| Utakata | High / High → entra | High / Minor → no entra | High / High → entra | Minor → no entra |
| Uchiha Madara (Moon's Eye) | Exceptional / Moderate → no entra | Very High / High → entra | Very High / Moderate → no entra | Moderate → no entra |
| Hyūga Neji | High / None → no entra | Moderate / Minor → no entra | High / High → entra | Minor → no entra |
| Sakon Ukon | Exceptional / None → no entra | Very High / Minor → no entra | Exceptional / High → entra | Minor → no entra |
| Kakashi (Kamui) | Very High / Moderate → no entra | High / Very High → entra | High / Very High → entra | High → entra |
| Shodai Hokage | High / Moderate → no entra | Exceptional / High → entra | Exceptional / Minor → no entra | Minor → no entra |
| Daiguren Toshiro | Moderate / Very High → no entra | Moderate / Very High → no entra | Minor / None → no entra | None → no entra |
| Awakened Mitsuki | Exceptional / Moderate → no entra | Very High / Moderate → no entra | Very High / Moderate → no entra | Moderate → no entra |
| Otsutsuki Jigen | Very High / Moderate → no entra | Moderate / Very High → no entra | Moderate / Moderate → no entra | Moderate → no entra |

En SELF salen Jugo (mitigación Moderate) y Utakata (CCMinor); Madara entra con TankingVeryHigh +CC70High. En ALLIES aparecen Neji y Sakon, y Utakata conserva entrada por su aura30. En TEAM, Madara y Shodai fallan por la CC de sus aliados; Neji/Utakata/Sakon fallan por CC propiaMinor. Kakashi cumple ambos para cada miembro.

La columna SELF/ALLIES de query usa su mejor celda conjunta, no el AND de dos máximos independientes. En Sakon puede diferir del mejor trace Tanking mostrado antes. El JSON guarda `query_traces` para los81 con contexto, bands, razones y atoms, incluso los que no entran; `TEAM` guarda una formación testigo completa por familia y para la query conjunta.

Prueba TEAM Kakashi: Kakashi (Kamui) (Fire), Kamado Nezuko (Supporter, Fire), Natsu Dragneel (Supporter, Fire), Naraka Path Pain (Supporter, Fire). La formación contiene cuatro identidades distintas y respeta las capacidades. Cada miembro alcanza ambos perfiles al menos High con el mismo rival cubierto.

### Filtro por role sin cambiar las bandas

La siguiente restricción se aplica después de evaluar: no reconstruye poblaciones ni usa within-role para entrar en la query.

| Modo | Vanguard | Assaulter | Supporter |
| --- | --- | --- | --- |
| CURRENT_ANY | Jugo Sage | ninguno | Utakata |
| SELF | Uzumaki Boruto, Hinata (Soccer Star) | Shodai Hokage, Hashirama-Madara, Hokage Candidate Danzo, Kakashi (Kamui) | Uchiha Madara (Moon's Eye) |
| ALLIES | ninguno | Kakashi (Kamui) | Sakon Ukon, Utakata, Hyūga Neji |
| TEAM_FORMATION_4 | ninguno | Kakashi (Kamui) | ninguno |

## 9. Control ofensivo y canales que siguen separados

Hinata the Last ControlRate30 y Chojuro EnemyCCResistance−30 siguen como señales distintas de producción. La primera población cualificada era n23med30 → Moderate; la segunda n7med15 → High. El valor30 no demuestra una diferencia mecánica30vs30; demuestra que se está comparando rareza/magnitud dentro de poblaciones de origen diferentes. **No se ha certificado la fórmula general de éxito CC**, así que esta fase no crea un composite ofensivo ni adopta la equivalencia definitivamente.

La equivalencia defensiva EnemyControlRateDown→CCResistance sí está certificada por el motor en contextos cubiertos; por eso se usa para Anti-Control, con el selector intacto. AIR+X y EnemyDR−X comparten el diferencial de daño directo en el tramo aplicable; ahí la nueva población resuelve la fragmentación de origen. Para Control ofensivo, el caso Hinata/Chojuro se mantiene como hipótesis que una fórmula futura debería resolver.

DoT y Pierce no usan indiscriminadamente las tres capas de esta fórmula. ATK suppression puede afectar otros canales según documentación propia, pero DR/AIR y FDR directos no se trasladan a DoT/Pierce. Crit, fury, skill growth, escudos posteriores y sustain no se transforman en equivalentes aditivos de estas tres capas. La simulación no resuelve el conflicto pendiente sobre Pierce Resistance.

## 10. Comparativa global: los 81 Ninjas

Los valores DR/AIR y FD de la tabla Tanking son de la celda coherente óptima Self; ATK/DEF lleva banda proxy. HP muestra su propio máximo compatible independiente. Las bandas None son relativas, no daño nulo. El JSON también incluye los81 vectores, atoms, poblaciones, counter coverage actual, todos los contextos y comparación ofensiva simétrica.

| Ninja | Role | Tanking actual | Capas Self /Allies /Team | Principal Self | DR/AIR | ATK/DEF | FD | HP /Survivability | Shape actual → diagnóstico |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kamado Nezuko | Supporter | Moderate | Moderate/High/Moderate | ATK_DEF | 110 · Moderate | Moderate (proxy) | 0 · None | 90 · None | PEAK → Peak below High |
| Natsu Dragneel | Supporter | Moderate | Moderate/Moderate/Moderate | ATK_DEF | 95 · Minor | Moderate (proxy) | 25 · Minor | 90 · None | PEAK → Peak below High |
| Otsutsuki Jigen | Assaulter | Very High | Moderate/Moderate/Moderate | ATK_DEF | 60 · None | Moderate (proxy) | 0 · None | 105 · High | SPECIALIST → Peak below High |
| Shodai Hokage | Assaulter | High | Exceptional/Exceptional/Exceptional | DR_AIR | 140 · Exceptional | Moderate (proxy) | 30 · Moderate | 100 · Moderate | DUAL → Specialist |
| Naraka Path Pain | Supporter | Minor | Very High/Very High/Very High | DR_AIR | 130 · Very High | None (proxy) | 0 · None | 30 · None | PEAK → Specialist |
| 1-Tail Gaara | Assaulter | None | None/None/None | — | 50 · None | None (proxy) | 0 · None | 0 · None | NONE → No distinguishing layer |
| Cursed Tayuya | Supporter | Minor | None/Minor/None | — | 85 · None | None (proxy) | 0 · None | 30 · None | PEAK → No distinguishing layer |
| 4-Tail Roshi | Assaulter | Moderate | Moderate/Moderate/Moderate | FINAL_DAMAGE | 70 · None | Minor (proxy) | 30 · Moderate | 90 · None | PEAK → Peak below High |
| Sage Dragon Kabuto | Supporter | High | High/High/High | ATK_DEF | 60 · None | High (proxy) | 0 · None | 0 · None | PEAK → Single strong layer |
| Jugo Sage | Vanguard | High | Moderate/Moderate/Moderate | ATK_DEF | 90 · None | Moderate (proxy) | 0 · None | 140 · Very High | DUAL → Peak below High |
| Boa Hancock | Vanguard | High | None/None/None | — | 50 · None | None (proxy) | 0 · None | 50 · None | PEAK → No distinguishing layer |
| Miko Shion | Supporter | Moderate | Minor/Minor/Minor | DR_AIR | 100 · Minor | None (proxy) | 0 · None | 30 · None | PEAK → Peak below High |
| Armored Jiraiya | Assaulter | None | None/None/None | — | 55 · None | None (proxy) | 0 · None | 60 · None | NONE → No distinguishing layer |
| Shizuka | Assaulter | Minor | None/None/None | — | 50 · None | None (proxy) | 0 · None | 80 · None | PEAK → No distinguishing layer |
| Mitsuki | Supporter | Minor | Minor/Minor/Minor | ATK_DEF | 90 · None | Minor (proxy) | 0 · None | 0 · None | PEAK → Peak below High |
| Kimono Kurenai | Supporter | High | High/High/High | DR_AIR | 115 · High | Moderate (proxy) | 0 · None | 50 · None | PEAK → Single strong layer |
| 7th hokage & shadow | Vanguard | High | Moderate/Moderate/Moderate | ATK_DEF | 60 · None | Moderate (proxy) | 0 · None | 40 · None | PEAK → Peak below High |
| Uzumaki Naruko | Supporter | Minor | None/None/None | — | 60 · None | None (proxy) | 0 · None | 30 · None | PEAK → No distinguishing layer |
| Uchiha Mikoto | Assaulter | Minor | None/None/None | — | 60 · None | None (proxy) | 0 · None | 90 · None | PEAK → No distinguishing layer |
| Yugao Uzuki | Supporter | None | None/None/None | — | 60 · None | None (proxy) | 0 · None | 0 · None | NONE → No distinguishing layer |
| Gekko Hayate | Assaulter | None | None/None/None | — | 50 · None | None (proxy) | 0 · None | 0 · None | NONE → No distinguishing layer |
| Sakon Ukon | Supporter | Exceptional | Very High/Exceptional/Very High | DR_AIR | 135 · Very High | Very High (proxy) | 30 · Moderate | 90 · None | GENERALIST → Dual-layer |
| Jiongu Kakuzu | Vanguard | Moderate | Minor/Moderate/Minor | ATK_DEF | 65 · None | Minor (proxy) | 0 · None | 110 · High | PEAK → Peak below High |
| Daiguren Toshiro | Assaulter | Moderate | Moderate/Minor/Minor | ATK_DEF | 90 · None | Moderate (proxy) | 0 · None | 90 · None | PEAK → Peak below High |
| Hotaru | Assaulter | High | Moderate/High/Moderate | ATK_DEF | 70 · None | Moderate (proxy) | 0 · None | 90 · None | PEAK → Peak below High |
| Christmas Mito | Supporter | Moderate | Moderate/Moderate/Moderate | ATK_DEF | 65 · None | Moderate (proxy) | 0 · None | 65 · None | PEAK → Peak below High |
| Reanimated Hidan | Supporter | High | High/Very High/High | DR_AIR | 115 · High | None (proxy) | 15 · Minor | 130 · Very High | PEAK → Single strong layer |
| Urashiki Ōtsutsuki | Assaulter | Moderate | Moderate/None/None | ATK_DEF | 60 · None | Moderate (proxy) | 0 · None | 30 · None | PEAK → Peak below High |
| Pain Animal Path | Vanguard | Very High | Very High/Very High/Very High | ATK_DEF | 105 · Moderate | Very High (proxy) | 25 · Minor | 90 · None | SPECIALIST → Specialist |
| Reanimated Hanzo | Vanguard | Minor | Minor/Minor/Minor | ATK_DEF | 95 · Minor | Minor (proxy) | 20 · Minor | 90 · None | PEAK → Peak below High |
| Uzumaki Boruto | Vanguard | High | Very High/Very High/Very High | DR_AIR | 130 · Very High | None (proxy) | 0 · None | 40 · None | DUAL → Specialist |
| 5-tail Han | Vanguard | High | Moderate/High/Moderate | ATK_DEF | 110 · Moderate | Moderate (proxy) | 0 · None | 95 · Minor | PEAK → Peak below High |
| Warrior Sakura | Vanguard | High | Moderate/Moderate/Moderate | ATK_DEF | 70 · None | Moderate (proxy) | 0 · None | 160 · Very High | DUAL → Peak below High |
| Kashin Koji | Vanguard | High | High/Moderate/Moderate | ATK_DEF | 85 · None | High (proxy) | 30 · Moderate | 190 · Exceptional | GENERALIST → Single strong layer |
| Warlord Sakura | Assaulter | High | Moderate/Moderate/Moderate | ATK_DEF | 95 · Minor | Moderate (proxy) | 30 · Moderate | 110 · High | PEAK → Peak below High |
| 6th Mizukage Chojuro | Assaulter | High | Very High/Exceptional/Very High | DR_AIR | 135 · Very High | Moderate (proxy) | 0 · None | 100 · Moderate | PEAK → Specialist |
| Hades | Assaulter | High | High/High/High | ATK_DEF | 65 · None | High (proxy) | 0 · None | 30 · None | PEAK → Single strong layer |
| Kawaki | Assaulter | Moderate | Moderate/Moderate/Moderate | ATK_DEF | 70 · None | Moderate (proxy) | 0 · None | 90 · None | PEAK → Peak below High |
| Cyber Naruto | Assaulter | Moderate | Minor/Minor/Minor | ATK_DEF | 65 · None | Minor (proxy) | 0 · None | 35 · None | PEAK → Peak below High |
| Uzumaki Kushina (Summer) | Assaulter | High | None/None/None | — | 70 · None | None (proxy) | 0 · None | 100 · Moderate | PEAK → No distinguishing layer |
| Hashirama-Madara | Assaulter | Very High | Very High/High/High | ATK_DEF | 110 · Moderate | Very High (proxy) | 0 · None | 175 · Very High | SPECIALIST → Specialist |
| Human Path Pain | Assaulter | High | Minor/Minor/Minor | ATK_DEF | 70 · None | Minor (proxy) | 0 · None | 100 · Moderate | PEAK → Peak below High |
| Reanimated Deidara | Assaulter | High | Minor/Moderate/Minor | DR_AIR | 100 · Minor | Minor (proxy) | 0 · None | 60 · None | PEAK → Peak below High |
| Kusanagi Kyo | Assaulter | High | Minor/Minor/Minor | ATK_DEF | 75 · None | Minor (proxy) | 0 · None | 100 · Moderate | PEAK → Peak below High |
| Hayate&Yugao | Assaulter | High | None/None/None | — | 75 · None | None (proxy) | 0 · None | 100 · Moderate | PEAK → No distinguishing layer |
| 7-tail Fuu | Assaulter | Moderate | Moderate/Moderate/Moderate | ATK_DEF | 75 · None | Moderate (proxy) | 0 · None | 60 · None | PEAK → Peak below High |
| Hyakki Sasori | Supporter | Moderate | Moderate/None/None | ATK_DEF | 60 · None | Moderate (proxy) | 0 · None | 60 · None | PEAK → Peak below High |
| Kurotsuchi | Supporter | High | Moderate/High/Moderate | DR_AIR | 110 · Moderate | Moderate (proxy) | 0 · None | 90 · None | PEAK → Peak below High |
| Utakata | Supporter | High | High/High/High | ATK_DEF | 105 · Moderate | High (proxy) | 0 · None | 110 · High | DUAL → Single strong layer |
| Terumi Mei | Supporter | Moderate | Moderate/Moderate/Moderate | ATK_DEF | 65 · None | Moderate (proxy) | 0 · None | 30 · None | PEAK → Peak below High |
| Baryon Naruto | Supporter | Moderate | Moderate/Moderate/Moderate | ATK_DEF | 100 · Minor | Moderate (proxy) | 0 · None | 60 · None | PEAK → Peak below High |
| Snow Sakura | Supporter | Minor | None/None/None | — | 65 · None | None (proxy) | 0 · None | 90 · None | PEAK → No distinguishing layer |
| Hyūga Neji | Supporter | High | Moderate/High/Moderate | ATK_DEF | 110 · Moderate | Moderate (proxy) | 0 · None | 95 · Minor | PEAK → Peak below High |
| Uzumaki Menma | Supporter | Very High | High/High/High | DR_AIR | 115 · High | Moderate (proxy) | 0 · None | 120 · Very High | SPECIALIST → Single strong layer |
| Summer Pain | Supporter | High | High/High/High | ATK_DEF | 100 · Minor | High (proxy) | 0 · None | 90 · None | PEAK → Single strong layer |
| Kyūbi Minato | Supporter | Minor | None/None/None | — | 65 · None | None (proxy) | 0 · None | 90 · None | PEAK → No distinguishing layer |
| Orochimaru from Boruto | Supporter | High | Moderate/Moderate/Moderate | DR_AIR | 105 · Moderate | Moderate (proxy) | 0 · None | 100 · Moderate | DUAL → Peak below High |
| Uchiha Hikari | Supporter | High | Very High/Very High/Very High | FINAL_DAMAGE | 80 · None | High (proxy) | 40 · Very High | 95 · Minor | GENERALIST → Dual-layer |
| Ōtsutsuki Isshiki | Supporter | None | None/None/None | — | 65 · None | None (proxy) | 0 · None | 60 · None | NONE → No distinguishing layer |
| Indra&Ashura | Supporter | High | Moderate/Moderate/Moderate | ATK_DEF | 95 · Minor | Moderate (proxy) | 0 · None | 100 · Moderate | PEAK → Peak below High |
| Hinata the Last | Supporter | Minor | None/None/None | — | 70 · None | None (proxy) | 0 · None | 90 · None | PEAK → No distinguishing layer |
| Susano Itachi&Sasuke | Supporter | Moderate | High/High/High | DR_AIR | 115 · High | Moderate (proxy) | 0 · None | 90 · None | PEAK → Single strong layer |
| Mitarashi Anko | Supporter | High | Moderate/Moderate/Moderate | ATK_DEF | 75 · None | Moderate (proxy) | 0 · None | 100 · Moderate | PEAK → Peak below High |
| Uchiha Sarada | Supporter | High | Moderate/Moderate/Moderate | ATK_DEF | 105 · Moderate | Moderate (proxy) | 30 · Moderate | 100 · Moderate | PEAK → Peak below High |
| Legend Madara | Supporter | Moderate | Moderate/Minor/Minor | DR_AIR | 105 · Moderate | None (proxy) | 0 · None | 90 · None | PEAK → Peak below High |
| Awakened Mitsuki | Supporter | Exceptional | Very High/Very High/Very High | DR_AIR | 125 · Very High | High (proxy) | 35 · High | 100 · Moderate | GENERALIST → Generalist (3 layers) |
| Hiruko Sasori | Assaulter | Moderate | Minor/Minor/Minor | ATK_DEF | 75 · None | Minor (proxy) | 0 · None | 90 · None | PEAK → Peak below High |
| Hokage Candidate Danzo | Assaulter | High | High/High/High | ATK_DEF | 95 · Minor | High (proxy) | 0 · None | 90 · None | PEAK → Single strong layer |
| Sai (Errant Knight) | Vanguard | High | Moderate/Moderate/Moderate | ATK_DEF | 105 · Moderate | Moderate (proxy) | 0 · None | 95 · Minor | PEAK → Peak below High |
| Karin (Guyver) | Vanguard | Very High | Minor/High/Minor | DR_AIR | 100 · Minor | Minor (proxy) | 0 · None | 85 · None | DUAL → Peak below High |
| Awakened Kawaki | Assaulter | Moderate | Moderate/Moderate/Moderate | ATK_DEF | 105 · Moderate | Moderate (proxy) | 0 · None | 95 · Minor | PEAK → Peak below High |
| Xmas Temari | Supporter | Exceptional | Very High/Very High/Very High | FINAL_DAMAGE | 75 · None | High (proxy) | 40 · Very High | 100 · Moderate | GENERALIST → Dual-layer |
| Shikamaru Nara | Supporter | High | Moderate/Moderate/Moderate | ATK_DEF | 75 · None | Moderate (proxy) | 0 · None | 100 · Moderate | PEAK → Peak below High |
| Might Gai (Gate of Death) | Assaulter | High | Minor/Minor/Minor | ATK_DEF | 75 · None | Minor (proxy) | 0 · None | 100 · Moderate | PEAK → Peak below High |
| Uchiha Madara (Moon's Eye) | Supporter | Exceptional | Very High/Very High/Very High | FINAL_DAMAGE | 115 · High | High (proxy) | 40 · Very High | 100 · Moderate | GENERALIST → Generalist (3 layers) |
| Kakashi (Kamui) | Assaulter | Very High | High/High/High | DR_AIR | 115 · High | Moderate (proxy) | 30 · Moderate | 95 · Minor | SPECIALIST → Single strong layer |
| Naruto (6-tails mode) | Assaulter | Moderate | Minor/Minor/Minor | ATK_DEF | 75 · None | Minor (proxy) | 0 · None | 95 · Minor | PEAK → Peak below High |
| Hinata (Soccer Star) | Vanguard | Very High | Very High/Very High/Very High | DR_AIR | 125 · Very High | Moderate (proxy) | -20 · None | 40 · None | DUAL → Specialist |
| Tsunade-Sakura (Summer) | Supporter | Moderate | Minor/Minor/Minor | DR_AIR | 95 · Minor | Minor (proxy) | 0 · None | 90 · None | PEAK → Peak below High |
| Orochimaru (Akatsuki) | Supporter | Very High | Very High/Very High/Very High | FINAL_DAMAGE | 82 · None | High (proxy) | 40 · Very High | 100 · Moderate | GENERALIST → Dual-layer |
| Sasuke (Taka) | Assaulter | High | Moderate/Moderate/Moderate | ATK_DEF | 105 · Moderate | Moderate (proxy) | 0 · None | 100 · Moderate | PEAK → Peak below High |

### Anti-Control global completo

`ALLIES` es la contribución al resto del equipo a un destinatario compatible; `TEAM` es Self AND tres aliados, no current All.

| Ninja | Role | Actual | Self efectivo /global | Allies /global | Within-role Self | Team AND |
| --- | --- | --- | --- | --- | --- | --- |
| Kamado Nezuko | Supporter | Moderate | 25 · Minor | 25 · Moderate | Minor | Minor |
| Natsu Dragneel | Supporter | Moderate | 25 · Minor | 25 · Moderate | Minor | Minor |
| Otsutsuki Jigen | Assaulter | Moderate | 80 · Very High | 25 · Moderate | Moderate | Moderate |
| Shodai Hokage | Assaulter | Moderate | 70 · High | 15 · Minor | Minor | Minor |
| Naraka Path Pain | Supporter | None | 0 · None | 0 · None | None | None |
| 1-Tail Gaara | Assaulter | Minor | 50 · Minor | 0 · None | None | None |
| Cursed Tayuya | Supporter | None | 0 · None | 0 · None | None | None |
| 4-Tail Roshi | Assaulter | Minor | 50 · Minor | 0 · None | None | None |
| Sage Dragon Kabuto | Supporter | None | 0 · None | 0 · None | None | None |
| Jugo Sage | Vanguard | High | 60 · High | 0 · None | None | None |
| Boa Hancock | Vanguard | Minor | 50 · Minor | 0 · None | None | None |
| Miko Shion | Supporter | None | 0 · None | 0 · None | None | None |
| Armored Jiraiya | Assaulter | Minor | 50 · Minor | 0 · None | None | None |
| Shizuka | Assaulter | Minor | 50 · Minor | 0 · None | None | None |
| Mitsuki | Supporter | None | 0 · None | 0 · None | None | None |
| Kimono Kurenai | Supporter | Moderate | 25 · Minor | 25 · Moderate | Minor | Minor |
| 7th hokage & shadow | Vanguard | Moderate | 55 · Moderate | 0 · None | None | None |
| Uzumaki Naruko | Supporter | None | 0 · None | 0 · None | None | None |
| Uchiha Mikoto | Assaulter | Minor | 50 · Minor | 0 · None | None | None |
| Yugao Uzuki | Supporter | None | 0 · None | 0 · None | None | None |
| Gekko Hayate | Assaulter | Minor | 50 · Minor | 0 · None | None | None |
| Sakon Ukon | Supporter | None | 30 · Minor | 30 · High | High | Minor |
| Jiongu Kakuzu | Vanguard | High | 60 · High | 0 · None | None | None |
| Daiguren Toshiro | Assaulter | Very High | 75 · Very High | 0 · None | Minor | None |
| Hotaru | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Christmas Mito | Supporter | Moderate | 40 · Minor | 40 · Exceptional | High | Minor |
| Reanimated Hidan | Supporter | Moderate | 25 · Minor | 25 · Moderate | Minor | Minor |
| Urashiki Ōtsutsuki | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Pain Animal Path | Vanguard | Moderate | 55 · Moderate | 0 · None | None | None |
| Reanimated Hanzo | Vanguard | Moderate | 55 · Moderate | 0 · None | None | None |
| Uzumaki Boruto | Vanguard | Moderate | 75 · Very High | 20 · Minor | Minor | Minor |
| 5-tail Han | Vanguard | Moderate | 75 · Very High | 20 · Minor | Minor | Minor |
| Warrior Sakura | Vanguard | Moderate | 80 · Very High | 25 · Moderate | High | Moderate |
| Kashin Koji | Vanguard | None | 25 · Minor | 25 · Moderate | None | Minor |
| Warlord Sakura | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| 6th Mizukage Chojuro | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Hades | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Kawaki | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Cyber Naruto | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Uzumaki Kushina (Summer) | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Hashirama-Madara | Assaulter | Moderate | 80 · Very High | 25 · Moderate | Moderate | Moderate |
| Human Path Pain | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Reanimated Deidara | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Kusanagi Kyo | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Hayate&Yugao | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| 7-tail Fuu | Assaulter | Moderate | 80 · Very High | 25 · Moderate | Moderate | Moderate |
| Hyakki Sasori | Supporter | None | 0 · None | 0 · None | None | None |
| Kurotsuchi | Supporter | None | 20 · Minor | 20 · Minor | Minor | Minor |
| Utakata | Supporter | High | 30 · Minor | 30 · High | High | Minor |
| Terumi Mei | Supporter | Minor | 30 · Minor | 0 · None | High | None |
| Baryon Naruto | Supporter | None | 0 · None | 0 · None | None | None |
| Snow Sakura | Supporter | None | 0 · None | 0 · None | None | None |
| Hyūga Neji | Supporter | None | 30 · Minor | 30 · High | High | Minor |
| Uzumaki Menma | Supporter | Moderate | 25 · Minor | 25 · Moderate | Minor | Minor |
| Summer Pain | Supporter | Moderate | 25 · Minor | 25 · Moderate | Minor | Minor |
| Kyūbi Minato | Supporter | None | 0 · None | 0 · None | None | None |
| Orochimaru from Boruto | Supporter | None | 0 · None | 0 · None | None | None |
| Uchiha Hikari | Supporter | Moderate | 25 · Minor | 25 · Moderate | Minor | Minor |
| Ōtsutsuki Isshiki | Supporter | None | 0 · None | 0 · None | None | None |
| Indra&Ashura | Supporter | None | 0 · None | 0 · None | None | None |
| Hinata the Last | Supporter | None | 0 · None | 0 · None | None | None |
| Susano Itachi&Sasuke | Supporter | Moderate | 55 · Moderate | 25 · Moderate | Very High | Moderate |
| Mitarashi Anko | Supporter | None | 0 · None | 0 · None | None | None |
| Uchiha Sarada | Supporter | Moderate | 25 · Minor | 25 · Moderate | Minor | Minor |
| Legend Madara | Supporter | None | 0 · None | 0 · None | None | None |
| Awakened Mitsuki | Supporter | Moderate | 55 · Moderate | 25 · Moderate | Very High | Moderate |
| Hiruko Sasori | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Hokage Candidate Danzo | Assaulter | Moderate | 80 · Very High | 25 · Moderate | Moderate | Moderate |
| Sai (Errant Knight) | Vanguard | Moderate | 80 · Very High | 25 · Moderate | High | Moderate |
| Karin (Guyver) | Vanguard | Moderate | 55 · Moderate | 0 · None | None | None |
| Awakened Kawaki | Assaulter | Moderate | 80 · Very High | 35 · Very High | Moderate | Moderate |
| Xmas Temari | Supporter | Moderate | 25 · Minor | 25 · Moderate | Minor | Minor |
| Shikamaru Nara | Supporter | None | 0 · None | 0 · None | None | None |
| Might Gai (Gate of Death) | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Uchiha Madara (Moon's Eye) | Supporter | Moderate | 70 · High | 25 · Moderate | Very High | Moderate |
| Kakashi (Kamui) | Assaulter | Moderate | 80 · Very High | 35 · Very High | Moderate | Very High |
| Naruto (6-tails mode) | Assaulter | Moderate | 55 · Moderate | 0 · None | None | None |
| Hinata (Soccer Star) | Vanguard | Moderate | 80 · Very High | 25 · Moderate | High | Moderate |
| Tsunade-Sakura (Summer) | Supporter | None | 0 · None | 0 · None | None | None |
| Orochimaru (Akatsuki) | Supporter | None | 25 · Minor | 25 · Moderate | Minor | Minor |
| Sasuke (Taka) | Assaulter | Moderate | 80 · Very High | 25 · Moderate | Moderate | Moderate |

### Damage simétrico: selección de contrastes

El JSON contiene la comparación completa de los81. Aquí se muestran ejemplos de subida, bajada y especialización por capa; no se interpreta Tanking como el opuesto automático de Damage.

| Ninja | Actual | Self /Allies /Team | Principal Self | DR/AIR Self | FD Self | Shape Self |
| --- | --- | --- | --- | --- | --- | --- |
| Shodai Hokage | None | None/None/None | — | 70 · None | 0 · None | No distinguishing layer |
| Hashirama-Madara | Very High | Moderate/High/Moderate | DR_AIR | 110 · Moderate | 0 · None | Peak below High |
| Uchiha Madara (Moon's Eye) | Moderate | Minor/Minor/Minor | ATK_DEF | 75 · None | 0 · None | Peak below High |
| Orochimaru (Akatsuki) | High | High/High/High | ATK_DEF | 75 · None | 25 · Minor | Single strong layer |
| Kyūbi Minato | Very High | Very High/Very High/Very High | DR_AIR | 135 · Very High | 0 · None | Specialist |
| Uzumaki Naruko | Very High | Moderate/Exceptional/Moderate | FINAL_DAMAGE | 60 · None | 30 · Moderate | Peak below High |
| Cyber Naruto | Moderate | Very High/Very High/Very High | FINAL_DAMAGE | 105 · Minor | 40 · Very High | Specialist |
| Baryon Naruto | Moderate | Moderate/Moderate/Moderate | FINAL_DAMAGE | 70 · None | 30 · Moderate | Peak below High |
| Sakon Ukon | Very High | Very High/Very High/Very High | ATK_DEF | 65 · None | 0 · None | Specialist |
| Kakashi (Kamui) | Moderate | Moderate/Moderate/Moderate | ATK_DEF | 105 · Minor | 0 · None | Peak below High |

| Tanking | Actual ANY | Capas SELF | Capas ALLIES | Capas TEAM |
| --- | --- | --- | --- | --- |
| None | 5 | 15 | 16 | 17 |
| Minor | 10 | 13 | 13 | 15 |
| Moderate | 20 | 29 | 23 | 26 |
| High | 34 | 11 | 16 | 11 |
| Very High | 8 | 12 | 10 | 11 |
| Exceptional | 4 | 1 | 3 | 1 |

## 11. Validación y límites de inferencia

Validado: HEAD exacto;81 IDs únicos; igualdad de config con la auditoría anterior; coincidencia de bandas y axis pico actuales en los81; sumas directas Carrier por Nature para CC/HP/AIR; query actual exacta;66 normalizaciones con APIs reales; TEAM de cuatro identidades, capacidad por role y rival común; sin cambios tracked unstaged/staged. No se ejecutaron ni modificaron tests de producto: se compiló y ejecutó únicamente el runner diagnóstico y sus assertions.

La mejora demostrada es **explicabilidad mecánica y consistencia de destinatario**, no precisión predictiva validada contra combates. Se conservan límites: magnitud nominal vs suelo real; máximo compatible vs cobertura universal; normalización por plantilla; ATK/DEF proxy; inmunidades categóricas no comparables numéricamente; main informativo; metadata de grupos incompleta; protecciones fuera de fórmula; Control ofensivo no certificado y CC Application aún parcial.

No hay tuning por nombre, baselines absolutos arbitrarios, bonuses externos ni modificación de la fórmula de producción. Ningún Ninja mencionado recibe un tratamiento especial en el runner. Los nombres solo seleccionan ejemplos del informe, después del cálculo de todo el catálogo.

## Prioridad de revisión

### A — Probable problema semántico del scoring

1. HP como pico Tanking y mezcla de supervivencia con mitigación; separar HP da una lectura defensiva más clara.
2. Magnitudes equivalentes DR/AIR y CC defensiva repartidas en poblaciones de origen; el composite nominal evita que rareza del stat origen parezca más mitigación.
3. Breadth de cuatro stats que puede contar HP y varios stats de una misma capa como independencia mecánica.
4. None por template y within-role con template: incluso tras agrupar capas, las palabras de banda no reflejan magnitud absoluta y pueden inducir a interpretaciones estratégicas erróneas.

### B — Contexto insuficiente

1. Carrier.best/Nature compatible sin integración actual en el profile; Madara70 y Assaulters80 quedan fragmentados.
2. All mezcla destinatarios; una unidad puede pasar AND por su aura a otros, no por suficiencia propia.
3. Role origen vs receptor, rival Fire/Wind, género y grupos; ejemplo Sakon no puede sumar Fire ATKdown y Wind CCdown contra el mismo enemigo.
4. Main no modelado como receptor y memberships ausentes como Kushina Summer; no cubrirlo mediante actores inventados.

### C — Presentación / UX

1. Definir Self/Allies/Team/Any, mostrar scope y testigo compatible; All actual no comunica el resultado de un Self AND Allies.
2. Formation-aware debe explicar que conserva condiciones y no valida una formación guardada ni asegura cobertura.
3. HP debe etiquetarse Survivability; usar una leyenda para None/template, nominal vs batalla y proxy ATK/DEF.
4. Filtro por role sin rebenchmark y referencia secundaria explícita; decidir si la secundaria es banda normalizada o percentil. Colores y leyendas deben corresponder a esa semántica.

### D — Funcionalidad futura

1. CC Application completo y Control ofensivo tras certificar fórmula.
2. Evaluación de formación real y rivales heterogéneos, clipping/floors, cobertura de aliados y build/account externos en su capa propia.
3. Referencia secundaria por role y Library badges solo cuando compartan la misma semántica del engine.
4. Métrica ATK/DEF paramétrica y supervivencia efectiva por canal, sin fabricar un total aditivo universal.

## A. Qué problemas del scorer actual resuelve el modelo por capas

Separa HP de daño evitado; conserva la suma mecánica DR/AIR y FD nominal cuando puede coexistir; distingue autorresistencia, protección a aliados y una conjunción de equipo real; reconoce diversidad de tres capas en Madara/Mitsuki y evita contar DEF+ATK suppression como dos capas. Neji deja de ser invisible al compararlo con la CC defensiva homogénea. Cada resultado tiene descomposición y contexto reproducibles.

## B. Qué problemas siguen abiertos

La normalización sigue siendo relativa y basada en template. Un máximo condicionado no mide cobertura o frecuencia de uso. Las bandas ATK/DEF son un proxy de componentes. El grado de protección frente a bypass no está integrado en un rival real. Inmunidades, shields, sustain y canales adicionales no se han reducido a una banda universal. TEAM aquí encuentra una formación compatible y un rival compatible; no certifica una formación concreta del usuario ni todo su conjunto de enemigos.

## C. Qué partes tienen suficiente base mecánica para implementar ya

Hay base para una capa de **proyección y evidencia**, inicialmente paralela al score: resolver destinatario y Nature real/best compatible, sumar contribuciones aditivas DR/AIR y FD con provenance, asociar CC defensiva certificada a receptores cubiertos, sacar HP a Survivability y etiquetar counters por capa/canal sin sumarlos. Mantener valores nominales más scope/floor es defendible. «Implementable» significa base para ese cálculo y trace, no aprobación de estas bandas experimentales para producción.

## D. Qué partes necesitan más conocimiento/fórmula antes de producción

Scoring global definitivo por capa; magnitud absoluta ATK/DEF e Ignore/Resist; cómo aplicar floors/caps en una query genérica sin inventar rival; ponderar cobertura de un máximo condicionado; sustituir lift de ejes por lift de capas; cuantificar inmunidades/robustness; fórmula ofensiva CC y aplicación CC; resolución de Pierce Resistance/Corrosion y main receiver. La referencia por role también necesita una decisión semántica: copiar el template actual puede mostrar Minor dentro de un role a alguien Very High global.

## E. Cambios de UI que se derivarían

Self debe indicar beneficio propio con Nature real o compatible; Allies, beneficio a terceros con condiciones; Team, conjunción y cobertura definida; Any, cualquier origen/destinatario compatible, sin prometer suficiencia propia. El filtro All/Vanguard/Assaulter/Supporter restringiría resultados manteniendo bandas globales. La referencia within-role sería secundaria y nombraría su método. Survivability/HP iría aparte de mitigation. El detalle mostraría capas, componentes, counters y condiciones, con leyenda None/template/proxy/nominal. No se ha cambiado UI ni copy.

## F. Recomendación final

El cambio mínimo coherente sería **añadir al engine una proyección tipada de impacto por receptor/contexto que reutilice los atoms**, no reescribir el scorer directamente. Esa salida daría DR/AIR y FD nominales con descomposición, vector ATK/DEF, CC defensiva certificada, HP separado y robustness sin puntos; distinguiría contexto real de best compatible y conservaría el score actual en paralelo. Sobre esa salida se validarían poblaciones y cobertura antes de conectar nuevas bandas a Guided Discovery. No adoptaría aún el proxy ATK/DEF, un lift por capas ni una banda within-role como decisión de producción. **Este cambio queda propuesto; no está implementado.**
