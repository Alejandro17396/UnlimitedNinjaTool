# Auditoría del catálogo de ninjas — 5 de octubre de 2026

Informe de análisis solicitado por el usuario. No se han corregido definiciones, scripts, interfaz ni bases de datos. Los únicos cambios de contenido de esta revisión son los informes.

Para revisar los hallazgos uno por uno y registrar decisiones, usar la [lista revisable por ninja y cláusula](2026-10-05-lista-revision-errores-ninjas.md). Incluye texto original, acciones guardadas, diagnósticos separados e identificadores estables. Hashirama-Madara abre esa lista y su lectura de `avoid control` como CC Resistance queda confirmada por el usuario en el seguimiento del 5 de octubre.

## Conclusión

Hay fallos reales de conversión en el catálogo. No son únicamente etiquetas confusas de la interfaz. Se mezclan cuatro situaciones diferentes: estadísticas inventadas, estadísticas omitidas, destinatarios incorrectos y mecánicas que el importador conserva como texto pero deliberadamente no convierte. Los efectos por naturaleza, en cambio, son compatibles con el cálculo estático: no necesitan un evento de combate cuando ya conocemos la naturaleza del destinatario.

El problema principal está en `Pipeline.static_line` de `tools/intake_pipeline.py`. Para los talentos importados vuelve a interpretar las líneas de texto con expresiones regulares, incluso cuando la evidencia de Intake ya identifica conceptos, porcentajes y naturalezas. La persistencia y el motor reciben los efectos resultantes; no recuperan estadísticas leyendo la descripción original.

Equipment y Accessories disponen de otra ruta de conversión de filas y decisiones de resolución. Las correcciones previas de «Decrease enemy CC Rate» en esos dominios no garantizan la misma normalización en ninjas. La coexistencia de cuatro definiciones curadas y definiciones convertidas también explica que ejemplos correctos convivan con otros defectuosos.

## Alcance y verificaciones

- Se han inspeccionado las 81 definiciones de ninja del paquete, sus talentos y operaciones de despertar, con búsquedas globales y revisión detallada de los casos citados. Cuatro definiciones proceden del catálogo curado previo; las demás usan la conversión de Intake. No se ha hecho una certificación manual de todas las cláusulas de todos los kits contra el juego.
- Se ha contrastado el paquete con las dos bases locales de catálogo, mediante SQLite en modo `ro` y `PRAGMA query_only=ON`: el perfil habitual y el perfil virtualizado de Codex. Ambas contienen 81 ninjas. Al normalizar campos opcionales vacíos, `null` y valores por defecto de serialización, sus documentos de ninja coinciden con los del paquete. El texto original también coincide.
- Las bases anuncian `2026.10.03-release-date`; el paquete preparado anuncia `2026.10.04-display-text`. Esa diferencia de versión no explica los errores de ninjas encontrados: sus definiciones son equivalentes bajo la comparación anterior. No se instaló ningún paquete.
- Se reprodujeron en memoria las salidas del parser para Summer Pain, Temari, Susano Itachi&Sasuke y Koji. No se llamó al constructor completo ni a `Pipeline.run`, que generan archivos y copian medios.
- Las seis pruebas existentes de `PermanentStats` pasan. También pasa la prueba Rust `nature_changes_a_result_only_through_effects_that_select_by_nature`. Esto confirma el comportamiento del selector en el motor, pero no certifica las definiciones importadas ni reproduce todos los casos en la interfaz abierta.
- No se consultaron fuentes externas nuevas. Los porcentajes indicados como «fuente» son los que conservan el paquete y su evidencia local. Las equivalencias de juego comunicadas por el usuario se distinguen de los hechos verificables en el código.

## Cómo se guarda y calcula hoy

La cadena es: manifest de Intake → extracción de secciones → conversión de cada línea permanente → JSON de definición → paquete e instalación conservadora → documento JSON en `catalogue_content` → resolución del despertar → evaluación estática → filas de interfaz.

Cada efecto convertido contiene `trigger`, `lifetime`, `target`, `conditions` y `actions`. Un efecto permanente ordinario tiene `ALWAYS`, `WHILE_SOURCE_ACTIVE`, selección `ALL`, condiciones vacías y acciones `MODIFY_STAT` con `ADD_PERCENT_POINTS`. El porcentaje es una contribución en puntos porcentuales, no un cálculo certificado del valor final del HUD.

Las naturalezas se guardan correctamente como una lista en `target.natures`. El destinatario aliado usa `side: ALLY` e `include_self: true`; el propio ninja solo recibe el efecto si también cumple la naturaleza y los demás selectores. Las naturalezas de esa lista son alternativas, no requisitos simultáneos. La naturaleza del ninja procede de su configuración de build, no de una deducción de su nombre o descripción.

Los originales se conservan en `original_text`; cada efecto suele conservar también su `source_text`. Algunas habilidades incluyen `documented_mechanics_json`, con extracción semántica adicional. Guardar esa evidencia no la convierte en acciones ejecutables: los totales se calculan a partir de `effects`.

Susano Itachi&Sasuke es una sola definición con un solo ID. Su condición de ninja doble no explica la omisión del +30% propio.

## Los casos citados

Valores referidos al talento BASE, sin equipo, accesorios ni incrementos de despertar.

| Ninja | Qué conserva la fuente local | Qué está estructurado ahora | Diagnóstico |
| --- | --- | --- | --- |
| Susano Itachi&Sasuke | +25% CC a todos los aliados; inmunidad propia al control enemigo del 30% | Solo el +25% aliado | Falta el +30% propio. Con la equivalencia indicada por el usuario, deberían existir dos contribuciones distintas y sumar +55% al propio ninja. El aura a otros aliados seguiría siendo +25%. |
| Summer Pain | Agua/fuego/trueno: +25% CC y +50% defensas | +25% Chakra ficticio y +25% CC con esas naturalezas | Sobran los 25 de Chakra y faltan +50% Physical Defense y +50% Strategy Defense. La fuente local dice 25 de CC, no 35. |
| Xmas Temari | Tierra/fuego/trueno: +40% defensas y +25% CC | +40% Chakra ficticio y +40% de ambas defensas | Falta el +25% CC; las defensas sí están. El Chakra falso es 40, no 25. |
| Uchiha Hikari | Agua/tierra/trueno: +25% CC, +50% defensas y +45% resistencia a ignorar defensa | +25% CC y +50% de ambas defensas, con el selector correcto | CC y defensas están representados. No hay Chakra ficticio en esta cláusula. Falta el +45%, por una exclusión deliberada del parser. La fuente local diferencia 25 de CC y 50 de defensas. |
| Uchiha Madara (Moon's Eye) | +45% CC propio; tierra/fuego/trueno: +25% CC y +20% defensas | +45% propio; aura con +25% CC y +25% Chakra ficticio | Falta +20% de ambas defensas. En una naturaleza admitida, las contribuciones de CC suman +70%; fuera de ella, +45%. |
| Awakened Mitsuki | +30% CC propio; agua/fuego/tierra: +25% CC | Ambos efectos de CC y un +25% Chakra ficticio en el aura | El CC suma +55% con naturaleza admitida y +30% fuera de ella. Tener el CC correcto no garantiza que el resto de la definición esté bien. |
| Hashirama-Madara | +55% CC propio; agua/fuego/tierra: `avoid control` +25%, Avoid Injury +40%, Attack +30% | +55% propio; en esa cláusula por naturaleza solo +25% Chakra | Faltan CC Resistance +25% (confirmado por el usuario en el seguimiento), Avoid Injury +40% y Attack +30%. `avoid control` no se reconoce aquí como CC. |
| Hokage Candidate Danzo | +55% CC propio; tierra/fuego/trueno: +25% CC y +30% Damage Rate | CC propio y aura de CC, con +25% Chakra ficticio | Falta el +30% Damage Rate del aura. También hay un conflicto de roles en su reducción de ataque enemigo. |
| Kakashi (Kamui) | +55% CC propio; tierra/fuego/trueno: +30% defensas y +25% CC; supports: +10% CC | +55% propio, +30% de ambas defensas, +30% Chakra ficticio y +10% para supports | Falta el +25% CC por naturaleza. El +55% propio puede ocultar el fallo al mirar únicamente la resistencia del personaje. |
| Sasuke (Taka) | +55% CC propio y +25% CC aliado sin restricción de naturaleza | Ambos efectos de CC | Para este aspecto, la representación BASE es coherente: contribuciones propias de +80%. Su resistencia a ignorar defensa comparte la limitación descrita más abajo. |
| Orochimaru (Akatsuki) | Reduce `control rate` enemigo un 25% | `stat:control_rate`, −25, dirigido a enemigos | El efecto existe, pero no es CC Resistance propia ni aliada en el modelo. En un Ninja Builder sin enemigos no contribuye a la resistencia del ninja. |
| Kashin Koji | Reduce `control rate` enemigo un 25% | Igual representación literal que Orochimaru | Mismo conflicto de normalización. Además, su +50% de resistencia al daño crítico se guarda erróneamente como +50% de daño crítico. |

No procede cambiar automáticamente los porcentajes de Summer Pain o Hikari a partir de la transcripción hablada: el texto conservado localmente indica los valores de la tabla. Si se revisa la fuente del juego en otra fase, cualquier discrepancia tendrá que quedar documentada.

## Qué significa «Conditional / Requires Context»

No es un campo de clasificación persistido en el ninja. Es una salida de la evaluación: reúne efectos inactivos o no resueltos con sus razones. La misma sección agrupa eventos de combate, probabilidades, selecciones aleatorias, destinos ausentes y selectores que el ninja actual no cumple.

`static_blocker` no rechaza un efecto por tener `target.natures`. El motor compara la naturaleza elegida con la lista. Si hay coincidencia, aplica la contribución; si no encuentra destinatarios, produce `NO_TARGETS`, que el builder individual puede presentar como `FORMATION_CONTEXT_REQUIRED` para un efecto aliado o enemigo.

Ejemplo de Hikari: con WATER, EARTH o THUNDER, el talento aporta +25% CC y +50% de cada defensa al propio ninja. Con FIRE, WIND o NONE, ese aura no le aporta esos valores. En Formation Builder, otro aliado que sí cumpla el selector puede recibirlos. Cambiar WATER por THUNDER no cambia el importe: ambas pertenecen a la misma lista.

Por tanto, no hay que convertir todas las filas de esa sección en bonos universales. Sí hay una oportunidad de presentación: distinguir «no aplica a este ninja por naturaleza», «faltan destinatarios» y «requiere un evento de combate». La etiqueta actual permite interpretar como dinámica una bonificación permanente cuyo único requisito es el destinatario.

## Causas de los fallos de conversión

### Chakra se detecta dentro del destinatario

El parser busca la primera etiqueta de stat en la primera cláusula para decidir qué prefijo copiar a las siguientes. En «water, fire, and thunder chakra allies…» encuentra `chakra` antes que `control resistance`. El prefijo heredado queda truncado antes de `chakra allies`, y ya no incluye correctamente al destinatario.

Luego busca etiquetas en el fragmento completo, sin separar destinatario y estadísticas. Así produce una acción Chakra con el primer porcentaje. Al reconstruir la cláusula posterior, puede perder `allies`, no identificar el lado y descartarla. Esto explica simultáneamente el Chakra inventado y la defensa o CC omitida.

En una reproducción en memoria, la frase real de Summer Pain devuelve Chakra +25 y CC +25, sin defensas. La misma frase de prueba sin el vocablo `chakra` en el destinatario devuelve CC +25 y ambas defensas +50. Temari reproduce el mismo mecanismo en el orden inverso. Estas frases de prueba no modifican el original ni constituyen una corrección aplicada.

Se localizaron **54 efectos con selector de naturaleza y una acción Chakra espuria, en 35 ninjas**, incluyendo despertares. Hay además **un efecto de Hyakki Sasori sin selector de naturaleza** que convierte `inactivated chakra enemies` en Chakra −20. Son 55 efectos detectados de esta familia, sobre los mismos 35 ninjas. Los errores incluyen reducciones a enemigos, no solo aumentos a aliados.

### La inmunidad acepta una sintaxis demasiado estrecha

La expresión regular solo reconoce un porcentaje delante de `control rate`: por ejemplo, `Immune to 30% control rate`. No reconoce `Immune to enemies' control rate by 30%` de Susano Itachi&Sasuke, ni `Immune to 50% enemy control rate` de Shizuka. En Susano no se genera ninguna acción para esa línea; en Shizuka se conserva la resistencia al reflect de la misma línea, pero se pierde el 50 de CC.

No es una regla especial para supports: es una diferencia de redacción. Tampoco conviene asumir por rol que todos los assaulters o vanguards tienen una misma inmunidad. Hay que extraer lo documentado en cada variante.

### Las etiquetas y destinatarios pueden contaminarse entre cláusulas

- Koji: el fragmento `crit damage resistance by 50%` coincide parcialmente con la stat `Crit Damage`. La resistencia se convierte en un aumento ofensivo. No hay una identidad de resistencia al daño crítico en el registro actual; hace falta resolver el concepto, no asignarlo a una stat cercana.
- Uzumaki Boruto: las defensas destinadas a WATER acaban con selector WATER/WIND; la reducción de daño destinada a FIRE acaba con FIRE/WIND. El prefijo copiado conserva WIND de la primera cláusula. No basta con eliminar Chakra para resolver todos los objetivos.
- Danzo: la reducción de ataque del 40% destinada a supports termina aplicada también a assaulters y vanguards. Estos ya reciben el −30% anterior; el modelo actual puede acumular −70% sobre ellos. Awakened Mitsuki presenta otra variante: la reducción del 40% a supports se pierde al quedar sin etiqueta de ataque explícita.
- Jiongu Kakuzu: la errata `Eerth` no se reconoce como EARTH, y el aura acaba seleccionando solo WIND. La corrección debe conservar el texto fuente y registrar la interpretación contextual de la errata.

### Hay exclusiones deliberadas, además de errores

`static_line` descarta fragmentos con `resistance to` y con `defense shield`. Una prueba existente exige expresamente no convertir `resistance to ignore defense`. Esto evita confundirla con Ignore Defense, pero deja sin acción una stat que sí existe en el registro.

En BASE, 16 ninjas mencionan literalmente `resistance to ignore defense` en su talento; solo dos, las definiciones curadas de Nezuko y Jigen, contienen esa stat estructurada. En los otros 14 casos no está representada. El +45% de Hikari pertenece a esta limitación. Los shields deben analizarse como su propia mecánica; no convertirlos en Defense ordinaria solo por compartir parte del nombre.

Algunas expresiones de CC (`avoid control`, `control immunity`, `immune control rate`, `immunity to CC`) tampoco se resuelven consistentemente. Entre los casos importados que requieren revisión están Hashirama-Madara, Utakata, Uzumaki Menma y Kimono Kurenai. Hay que distinguir el porcentaje de resistencia de los estados de inmunidad completa, así como cláusulas permanentes de efectos con muerte, duración o selección aleatoria.

## Orochimaru y Koji: decisión de modelo pendiente

Los dos tienen un efecto literal permanente de Control Rate −25 dirigido a enemigos. El motor no lo pierde: no tiene enemigos sobre los que aplicarlo al evaluar un ninja solo. Tampoco existe una conversión que lo presente como CC Resistance efectiva.

El usuario ha indicado que, para esos dos casos, el efecto equivale prácticamente a +25 de CC Resistance. Una futura normalización puede usar esa regla específica. Antes hay que fijar cómo se expresa el alcance: equivalencia propia, beneficio defensivo a aliados o métrica efectiva derivada. El texto literal apunta a los enemigos; no permite inferir por sí solo cuál de esas representaciones se quiere utilizar en filtros y formaciones.

No sería seguro establecer un alias global que convierta cualquier Control Rate negativo en CC Resistance propia. También existen reducciones de Control Rate por naturaleza o rol en Sakon Ukon, Christmas Mito y Kurotsuchi, y una reducción general en Hyūga Neji. Deben revisarse por separado. Reducir Control Resistance enemiga tampoco equivale a incrementar la propia.

La decisión debe conservar el original y la procedencia de la interpretación, y evitar contar dos veces el efecto literal y su equivalente. Esto es un conflicto semántico distinto del +30% propio que falta en Susano.

## Por qué la cobertura y las pruebas actuales no lo detectan

`permanent_stat_clauses_pending` marca principalmente líneas de aumento/reducción sin ningún efecto generado, o con exclusiones específicas. Si una línea produce al menos una acción, puede considerarse cubierta aunque le falten otras o contenga una stat falsa.

La cláusula por naturaleza de Summer Pain no aparece como pendiente pese a perder las defensas; lo mismo ocurre con el CC de Temari y Kamui. La línea de inmunidad de Susano tampoco entra en esa comprobación porque no empieza por Increase/Decrease. Hikari sí aparece pendiente por `resistance to`, lo que demuestra que conviven omisiones reconocidas y omisiones silenciosas.

Las seis pruebas del parser pasan porque no cubren estas redacciones. La prueba de naturaleza del motor usa una definición curada correcta; demuestra que el cálculo entiende el selector, no que la importación construya bien todos los selectores. Los checksums e integridad del paquete comprueban consistencia de archivos, no equivalencia semántica con la fuente.

## Prioridades propuestas para una fase posterior

1. Separar explícitamente destinatarios, naturalezas, roles, modificadores y porcentajes antes de emitir acciones. Consumir la extracción semántica documentada cuando sea suficiente y detectar discrepancias con el fallback textual.
2. Corregir la familia Chakra/naturaleza junto con los modificadores y objetivos que pierde. Limitarse a borrar Chakra dejaría bonos y alcances todavía incorrectos.
3. Recuperar las inmunidades propias omitidas, empezando por Susano Itachi&Sasuke y Shizuka, y resolver variantes de wording de CC sin confundirlas con estados.
4. Revisar resistencias y shields con identidades y reglas propias. Resolver el error ofensivo de Koji y el alcance de las cláusulas de roles/naturalezas.
5. Registrar las decisiones explícitas para Orochimaru y Koji. Mantener separadas la descripción literal, la normalización y cualquier contribución derivada.
6. Medir cobertura por cláusula y modificador: cada stat, valor y destinatario debería estar convertido, excluido con motivo o pendiente. «Se generó algún efecto» no basta.
7. Verificar la regeneración contra la evidencia y validar perfiles BASE/despertados con naturaleza admitida y no admitida, además de destinatarios en formación. Después preparar un diff de catálogo revisable e instalar por el mecanismo conservador existente, sin sobrescribir cambios locales.

No se ha ejecutado ninguna de estas propuestas. No hay cambios de gameplay, de datos instalados ni del importador en esta revisión.

## Referencias locales principales

- [Conversión y cobertura](../../tools/intake_pipeline.py), especialmente `static_line` y `ninja`.
- [Pruebas actuales del importador](../../tools/test_intake_pipeline.py), clase `PermanentStats`.
- [Selector y bloqueo de efectos estáticos](../../crates/engine/src/lib.rs), `target_candidates`, `static_blocker` y `apply_effect_with`.
- [Evaluación del Ninja Builder](../../crates/engine/src/ninja_build.rs), `evaluate_ninja_as`.
- [Razones presentadas en la interfaz](../../crates/application/src/ninja_build.rs), `reason` y `ComposedConditionalDto`.
- [Contrato del builder](../adr/ADR-028-ninja-builder.md) y [estado de importación](../29-intake-import-status.md).
- [Registro de estadísticas](../../data/reference/stats.json), [contenido del paquete](../../data/intake/package/catalogue.json) y [cobertura de importación](../../data/intake/package/report.json).
- Evidencia por ninja: `data/intake/package/evidence/ninjas/`; definiciones ejecutables: `data/intake/package/content/`.

## Anexo: alcance detectado de Chakra espurio

La tabla siguiente enumera únicamente esta familia de errores; no es una lista exhaustiva de todas las omisiones del catálogo. Las cifras son las acciones actualmente guardadas que deben revisarse, no bonificaciones válidas del juego. BASE y AW indican la sección donde se declararon; las operaciones de despertar todavía deben resolverse para determinar su efecto en cada build.

| Ninja | Efectos detectados | Valores de Chakra guardados, por sección |
| --- | ---: | --- |
| [5-tail Han](../../data/intake/package/content/ninja_source_1351940010458218598.json) | 3 | BASE: +25, +40, +30 |
| [6th Mizukage Chojuro](../../data/intake/package/content/ninja_source_1351941695708594207.json) | 2 | BASE: +40, -40 |
| [Awakened Kawaki](../../data/intake/package/content/ninja_source_1428447856230006797.json) | 1 | BASE: +25 |
| [Awakened Mitsuki](../../data/intake/package/content/ninja_source_1373338905251938404.json) | 1 | BASE: +25 |
| [Christmas Mito](../../data/intake/package/content/ninja_source_1351937620304728124.json) | 2 | BASE: -15; AW1: +25 |
| [Cyber Naruto](../../data/intake/package/content/ninja_source_1351942793500819516.json) | 3 | BASE: -30, -40, -20 |
| [Hashirama-Madara](../../data/intake/package/content/ninja_source_1351943486869344297.json) | 1 | BASE: +25 |
| [Hiruko Sasori](../../data/intake/package/content/ninja_source_1383018124906860677.json) | 1 | BASE: +30 |
| [Hokage Candidate Danzo](../../data/intake/package/content/ninja_source_1394654274012840076.json) | 1 | BASE: +25 |
| [Human Path Pain](../../data/intake/package/content/ninja_source_1351944401437462682.json) | 1 | BASE: +30 |
| [Hyakki Sasori](../../data/intake/package/content/ninja_source_1351946562183364729.json) | 4 | BASE: +30, -20, -30, -30 |
| [Jiongu Kakuzu](../../data/intake/package/content/ninja_source_1351935954864046214.json) | 3 | BASE: +35, +40, +35 |
| [Kakashi (Kamui)](../../data/intake/package/content/ninja_source_1494300025134518292.json) | 1 | BASE: +30 |
| [Kawaki](../../data/intake/package/content/ninja_source_1351942057715044382.json) | 1 | BASE: +30 |
| [Legend Madara](../../data/intake/package/content/ninja_source_1363867265832980490.json) | 1 | BASE: +30 |
| [Might Gai (Gate of Death)](../../data/intake/package/content/ninja_source_1469306520519970848.json) | 1 | BASE: +30 |
| [Naruto (6-tails mode)](../../data/intake/package/content/ninja_source_1503359563213050017.json) | 1 | BASE: +30 |
| [Pain Animal Path](../../data/intake/package/content/ninja_source_1351939089397710938.json) | 2 | BASE: +40, +60 |
| [Reanimated Deidara](../../data/intake/package/content/ninja_source_1351944766249500713.json) | 1 | BASE: +30 |
| [Reanimated Hanzo](../../data/intake/package/content/ninja_source_1351939429043798128.json) | 1 | BASE: +30 |
| [Reanimated Hidan](../../data/intake/package/content/ninja_source_1351937905966448660.json) | 1 | AW1: +25 |
| [Sai (Errant Knight)](../../data/intake/package/content/ninja_source_1407337625219764324.json) | 1 | BASE: +25 |
| [Sakon Ukon](../../data/intake/package/content/ninja_source_1351935529788379219.json) | 4 | BASE: +50, +60, -30, -50 |
| [Shikamaru Nara](../../data/intake/package/content/ninja_source_1459202198096580812.json) | 1 | BASE: +30 |
| [Summer Pain](../../data/intake/package/content/ninja_source_1351948300554735719.json) | 1 | BASE: +25 |
| [Terumi Mei](../../data/intake/package/content/ninja_source_1351947244949078026.json) | 1 | BASE: +40 |
| [Tsunade-Sakura (Summer)](../../data/intake/package/content/ninja_source_1526990927174832210.json) | 1 | BASE: +30 |
| [Uchiha Madara (Moon's Eye)](../../data/intake/package/content/ninja_source_1481677300767658074.json) | 1 | BASE: +25 |
| [Urashiki Ōtsutsuki](../../data/intake/package/content/ninja_source_1351938243528232992.json) | 1 | BASE: -5 |
| [Utakata](../../data/intake/package/content/ninja_source_1351946999146217552.json) | 2 | BASE: +50, -40 |
| [Uzumaki Boruto](../../data/intake/package/content/ninja_source_1351939668798734396.json) | 3 | BASE: +25, +40, +20 |
| [Uzumaki Kushina (Summer)](../../data/intake/package/content/ninja_source_1351943094152597567.json) | 2 | BASE: +10, +25 |
| [Uzumaki Menma](../../data/intake/package/content/ninja_source_1351948016864722954.json) | 1 | BASE: +25 |
| [Warrior Sakura](../../data/intake/package/content/ninja_source_1351940289958383636.json) | 2 | BASE: +25, +25 |
| [Xmas Temari](../../data/intake/package/content/ninja_source_1450502498853851228.json) | 1 | BASE: +40 |

Total: **35 ninjas y 55 efectos**, de los que **54 tienen selector de naturaleza**. El efecto adicional sin naturaleza es Chakra −20 de Hyakki Sasori sobre `inactivated chakra enemies`.
