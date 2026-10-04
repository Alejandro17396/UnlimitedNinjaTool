# Importación inicial del Intake — 2026-10-03

## Estado de cierre del Intake — 2026-10-04

**El bloque Intake está cerrado.** Entra en un único commit, `feat(intake): close initial Intake import, package updates and display normalization` (resolver su hash con Git). No es un milestone: reúne la importación inicial autorizada, el paquete portable con su actualización conservadora y las correcciones posteriores (apertura habitual, fechas de lanzamiento, normalización de `display_text`). Los Ninjas no tienen `display_text`. Nada de esto se ha aplicado al perfil real del usuario desde la corrección de display: el paquete `2026.10.04-display-text` está preparado y se instala solo con la instalación explícita descrita más abajo.

**Qué contiene el commit**

| Área | Contenido |
| --- | --- |
| Dominio | `release_year`/`release_month` opcionales y validados en `NinjaDefinition`; `StatDisplayGroup` y `StatCatalogue.display_groups`. |
| Aplicación | `catalogue_update` (comparación por ID contra la última versión importada), validación de `display_groups`, `Release Year` en la ficha y año/mes en el listado IPC. |
| Persistencia | Migración de catálogo 002 (baselines de paquete), `persistence::package` (comprobación de SHA-256, media inmutable en `assets/`, plan/apply conservadores), CLI `check-package`/`plan-package`/`apply-package`. |
| Tauri | Instalación **explícita** con `--catalogue-package`/`--catalogue-report`, resolución del perfil en el propio contexto de ejecución, lectura de media con la carpeta instalada primero y los recursos incluidos como respaldo. |
| Frontend | Solo los tipos opcionales de `api.ts`; `BonusText` no cambia (muestra `display_text ?? source_text`; «Original source» es `source_text`). |
| Esquemas y datos de referencia | `release_year`/`release_month` en el esquema; `display_groups` en `data/reference/stats.json`; fechas de lanzamiento en los cuatro ninjas del seed; `display_text` de Senju y Yin-Yang en los ejemplos. |
| Intake (decisiones del repositorio) | `data/intake/`: `identity-map.json`, `conversion-overrides.json`, `stat-resolution-decisions.json`, `display-clause-decisions.json`, `display-label-confirmations.json`, `display-text-exceptions.json`, `display-text-curated-exceptions.json`. Los manifests fuente siguen fuera del repositorio y de solo lectura. |
| Paquete generado | `data/intake/package/` (JSON de contenido, evidencia, manifests, `report.json`, `integrity.json`, `display-normalization.json`). Los media (`assets/`, unos 937 MB) y los informes de instalación locales se excluyen de Git. |
| Herramientas | `intake_pipeline.py`, `display_text.py`, `verify_package_diff.py`, `apply_curated_display.py`, `install_intake_package.py` y sus pruebas Python. |

El paquete añade al registro de stats cinco identidades que el seed no tenía (`stat:s_block`, `stat:s_block_damage_resistance`, `stat:dodge_rate`, `stat:seal_resistance`, `stat:disable_resistance`) y el grupo de display `group:defense`. La evidencia completa de cada manifest se versiona en `evidence/` con una única redacción: el prefijo de usuario de las rutas de procedencia (`C:\Users\<usuario>\Downloads\x.png` pasa a `<local>\Downloads\x.png`); ningún campo lo lee y los manifests fuente no se tocan.

**Invariantes finales de la normalización**

- `source_text` nunca se modifica; «Original source» conserva el wording y las erratas originales.
- Los únicos cambios mecánicos que introduce la corrección de display son los seis `MODIFY_STAT stat:control_resistance` confirmados (Summoning FORCE/CHAKRA/AGILITY/POWER +30 y completo +10; Amenonuhoko AGILITY +32). `verify_package_diff.py` falla ante cualquier otro.
- `display_text` usa la terminología canónica solo con evidencia suficiente; el resto queda literal y consta en las excepciones.
- `Defense` es únicamente un grupo de display: las dos contribuciones internas, Static Summary, filtros y generadores no cambian.
- `S.Attack` (`stat:s_attack`) es distinto de Strategy Attack y de Attack. `Attack` genérico no se modifica.

**Excepciones de `display_text` aceptadas (11, todas Accessories)**

Conservan el wording de origen porque llevan un matiz mecánico real (inmunidad, componente S.Block, beneficiario aliado). Aceptadas como excepciones justificadas; la instantánea revisada es `data/intake/display-text-exceptions.json`.

| Set | Bonus | Wording conservado |
| --- | --- | --- |
| Cursed | par AGILITY / par POWER | `Immune to S. Block +15%` / `+10%` |
| Kumogakure Physical | completo / par POWER | `Immune S.Block +30%` / `Immune S. Block +20%` |
| Kumogakure Strategy | completo / par POWER | `Immune S.Block +30%` / `Immune S. Block +20%` |
| Sunagakure | par AGILITY / CHAKRA / FORCE / POWER | `Immune Disable +60%` / `Immune Seal +60%` / `Immune to Disable +60%` / `Immune Seal +60%` |
| Devout | par AGILITY | `Increase ally CC Rate +20%` |

**Saltos de línea dudosos.** Seis saltos del bonus completo de Susano Accessories (dos bonuses, BASE y R1) no se unen: el manifest no registra el mecanismo que permitiría decidir si son wrapping o separadores. Se conservan tal cual; `source_text` siempre conserva todos los saltos.

**Otras limitaciones conocidas.** Tres cláusulas de CC con disparador o estado (Kirigakure, Reanimated, Sakura) siguen como mecánica condicional y no como CC Resistance estática. Los efectos de S.Block se conservan con la operación que ya tenían aunque el Intake los describa como reducción relativa; no se ha cambiado. Una mecánica de combate importada no está por ello calculada (véase «Conversión y límites de cálculo»).

**Fuera del Intake: aplicabilidad del `Attack` genérico.** Era trabajo posterior, no un pendiente de este bloque, y ya está **resuelta** por una corrección independiente posterior al cierre del Intake (`fix(filters): apply generic Attack to physical and strategy requirements`; véase [docs/32](32-generic-attack-applicability.md)). Este documento describe el estado del Intake tal como se cerró: la corrección no reabre el Intake ni toca sus datos.

**Validación de cierre** (árbol exacto del commit): `cargo fmt --check` y Clippy `-D warnings` limpios; `cargo test --workspace --no-fail-fast -j 1` con 549 pruebas correctas y 0 fallos (12 mediciones ignoradas como siempre); 54 pruebas Python de Intake/herramientas y los 5 casos de referencia; frontend 312 pruebas, Prettier, `tsc --noEmit` y build; ejecutable Tauri debug recompilado y 15 pruebas de escritorio con perfil aislado; `verify_package_diff.py` correcto contra el paquete anterior a la normalización; regeneración desde cero idéntica byte a byte (1453 ficheros) con `integrity.json` coherente; `catalogue_update` sobre copias de la base: instalación limpia 97 actualizadas, 0 conflictos, segunda ejecución 0 cambios, definición editada a mano en conflicto y conservada; base real con SHA-256 idéntico antes y después. Árbol limpio: un worktree desde `HEAD` con exactamente los 431 ficheros que entran en el commit (sin los media ignorados) pasa `npm ci`, build, fmt, Clippy, 549 pruebas Rust, 54 Python, 312 frontend, Prettier y `tsc`, y `verify_package_diff.py`; no depende de ningún fichero untracked omitido.

## Normalización de `display_text` (Equipment y Accessories) — 2026-10-04

El Intake copiaba `source_text` a `display_text` en todos los bonuses que generaba (421 de 467 bonuses del catálogo instalado, el 90 %), de modo que el hover mostraba el wording de origen (`Decrease enemy CC Rate`, `Final DMG`) aunque los `effects` ya usaran la stat canónica y Static Summary la sumara bien. Es una corrección del propio bloque Intake, no un milestone. Los Ninjas no tienen el problema: el modelo no tiene `display_text` (solo `original_text` literal con procedencia) y sus stats estructuradas salen con nombre canónico en Structured Effects.

**Regla.** `display_text` = `source_text` con sustitución localizada únicamente de las etiquetas cuya normalización respalda la evidencia, por el `display_name` del registro de stats (el mismo nombre que imprime Static Summary). `source_text` no se toca. Valores, signos, puntuación y toda cláusula no estática o no confirmada quedan literales. No se sintetiza prosa desde `effects`. Código: `tools/display_text.py`; adaptador en `tools/intake_pipeline.py`.

**Cuándo se sustituye una etiqueta:** la fila del manifest resuelve a los `stat_id` que ya usa el motor; no lleva calificadores estructurados; la cláusula se localiza una sola vez; y hay evidencia: estado propio confirmado, o, para filas sin estado propio, la misma etiqueta confirmada en otra fila con exactamente los mismos `stat_id`, un alias explícito del registro o una decisión de `data/intake/display-label-confirmations.json` (`Strat Def`, `Phys Def`, `Damager Rate`, `Reduce Final Damage Taken`, `Reduce CC Rate`, `Weaken ATK`, `S Attack Rate`, `Weekend enemies' ATK`), sin evidencia contradictoria; o una variante puramente tipográfica del nombre canónico. `S Attack Rate` se muestra `S.Attack`: es una stat propia, no Strategy Attack ni Attack. `Weekend enemies' ATK` (Kirigakure, bonus completo) es la errata histórica de la fuente de `Weaken enemies' ATK`: la fila ya está mapeada a `stat:weaken_enemy_attack` (`LOCAL_CONTEXTUAL_TYPO`); solo el display lo lee como `Weaken Enemy Attack`, sin alias global y con el `source_text` intacto.

**Calificadores que no impiden la sustitución.** Un campo que niega expresamente un matiz (`wording_after_attack_introduces_trigger: false`, Baryon `Bonus damage after attack`, revisión BQ07 resuelta: Final Damage, sin disparador) no cuenta como calificador; con valor `true` sí. Un paréntesis final que el manifest documenta con un campo propio (`(can break limit)` con `cap_policy: CAN_BREAK_LIMIT_EXPLICIT_SOURCE`, Kirigakure `S. Attack`) se conserva literal y solo se cambia la etiqueta (`S.Attack +20% (can break limit)`).

**Decisión sobre una cláusula con disparador (2026-10-04, posterior al cierre).** `data/intake/display-clause-decisions.json` recoge decisiones explícitas sobre una etiqueta dentro de una cláusula que la política deja literal por no ser una stat estática. Hoy hay una: Guard Accessories, par Agility, «After being attacked, increase all allies Success Rate of Immune Control +25% for 2 rounds» se muestra «…increase all allies CC Resistance +25% for 2 rounds» (es un estado temporal de CC Resistance, no CC-free State). Solo cambia la etiqueta en `display_text`; `source_text` y efectos quedan intactos y el informe la registra como cláusula `decided_clause` (nivel `user_decision`). Reanimated Accessories (`decrease enemies Immune Control Rate by 25%`) sigue sin tocar hasta confirmar su efecto en el juego.

**Defense genérico = grupo de display.** El registro (`data/reference/stats.json`, `display_groups`; tipo `StatDisplayGroup` en `domain`, validado al cargar) define `group:defense` = Physical Defense + Strategy Defense. Es solo presentación: las contribuciones siguen siendo dos `MODIFY_STAT`, Static Summary muestra dos filas y filtros y generadores no cambian. Una etiqueta conjunta explícita (`Defense`, `Strat/Phys Defense`, `Strategy/Physical DEF`, `Phy/Str. DEF`; lista en `display-label-confirmations.json`) cuyas stats son exactamente las del grupo se muestra `Defense +X%`. Nunca se usa para otra pareja de stats ni para otra etiqueta; cualquier otro multi-stat sigue literal (`MULTI_STAT_DISPLAY` apagado).

**Decisión estructural (cambia mecánicas).** `data/intake/stat-resolution-decisions.json`: `Decrease CC Rate` de Summoning Accessories (FORCE, CHAKRA, AGILITY, POWER +30, full +10) y Amenonuhoko Accessories (AGILITY +32) es la CC Resistance del portador. Se añade el `MODIFY_STAT stat:control_resistance` que faltaba (RC01 resuelto). `verify_package_diff.py` exige exactamente esas seis adiciones. Auditoría global: 104 cláusulas estáticas de ese tipo en Equipment y Accessories, 98 ya estructuradas, 6 corregidas; fuera quedan 3 con trigger o estado (`After being attacked, decrease all enemies' Control Rates…` de Kirigakure, y Reanimated y Sakura), que son otra mecánica. El test `test_every_static_wording_that_reduces_the_enemy_cc_rate…` lo fija.

**Saltos de línea.** Solo en `display_text`: se unen los saltos que son wrapping de una cláusula identificada: porque el propio manifest la identifica (12 bonuses, 22 saltos) o porque el bonus tiene exactamente un mecanismo no estático registrado y el texto fuera de las stats es un único bloque (20 bonuses, 41 saltos). Un salto que cierra frase, abre un paréntesis o empieza un disparador se conserva. Quedan 2 bonuses (Susano, bonus completo) con 6 saltos dudosos sin mecanismo registrado, y 4 separadores reales.

**Curados.** Senju Accessories y Yin-Yang Equipment no tenían `display_text`: `tools/apply_curated_display.py` lo escribió en `data/examples/accessories/senju.json` y `data/examples/equipment/yin_yang.json` (11 bonuses, `source_text` y mecánicas intactos), así semilla y paquete coinciden. Los demás curados (Guren, Izanami, Radiance, Iron Will) ya tenían texto escrito a mano y no tienen desviaciones.

**Resultado** (`data/intake/package/display-normalization.json`, paquete `2026.10.04-display-text`): 421 bonuses generados (250 Accessories, 171 Equipment), 325 modificados, 465 cláusulas normalizadas (324 etiquetas, 111 tipográficas, 29 Defense y 1 decisión de cláusula). 11 pendientes, todas Accessories y todas con un matiz mecánico real: Immune S.Block (Cursed 2, Kumogakure Physical 2, Kumogakure Strategy 2), Immune Disable/Seal (Sunagakure 4) e `Increase ally CC Rate` (Devout). `data/intake/display-text-exceptions.json` es la instantánea revisada.

**Verificación.** `python tools/verify_package_diff.py PAQUETE_ANTERIOR PAQUETE_NUEVO` y los tests `tools/test_display_text.py` y `crates/persistence/tests/display_text.rs` (invariante de nombres, Static Summary y hover de Summoning/Amenonuhoko, Defense, actualización conservadora).

### Trabajo posterior, fuera del Intake: aplicabilidad del Attack genérico (resuelto después)

`Attack +X%` es una stat genérica (`stat:attack`) que conceptualmente beneficia tanto a Physical Attack como a Strategy Attack (`ninjas/VOCABULARY.md:97`: «Attack afecta a ambos; los modificadores específicos solo a su stat»). Hoy los filtros y generadores comparan `stat_id` exacto (`semantic_filter.rs`, `equipment_generator.rs`, `accessory_generator.rs`, `ninja_filter.rs`), de modo que un requisito `Physical Attack >= X` o `Strategy Attack >= X` **no** cuenta un bonus de `Attack` genérico, y `Attack >= X` tampoco cuenta los específicos. Defense no tiene este problema porque ya está expandida mecánicamente a las dos defensas. Se corrigió después, como corrección independiente (*Generic Attack applicability*, [docs/32](32-generic-attack-applicability.md)): una regla única de dominio hace que `Attack` cuente para requisitos de Physical y Strategy Attack sin perder su identidad de stat genérica. Lo descrito arriba es el estado en el momento del cierre del Intake; nada de eso se cambió dentro de este bloque.

## Corrección de apertura habitual y fechas de lanzamiento

La revisión posterior del usuario detectó que el ejecutable abierto desde Explorer mostraba solo cuatro ninjas. Se reprodujo: las ejecuciones iniciadas por Codex accedían a su AppData virtualizado, mientras Explorer abría `%LOCALAPPDATA%\com.unlimitedninja.catalogue\catalogue.sqlite`. La verificación inicial no demostraba que el perfil habitual estuviera actualizado.

Se instaló conservadoramente el mismo paquete validado en el perfil habitual, con backup previo, sin conflictos y sin sustituir la base de builds. `data/intake/normal-launch-initial.json` registra esa operación. La aplicación admite ahora una instalación **explícita** con `--catalogue-package DIRECTORIO_ABSOLUTO --catalogue-report ARCHIVO_ABSOLUTO`; resuelve la base en su propio contexto de ejecución. Una apertura sin esos argumentos no instala paquetes. Se valida el paquete, se detiene ante conflictos y se registra el resultado y las huellas de la base de usuario. Es una entrada de mantenimiento, no un panel de administración.

Los 81 ninjas incluyen `release_year` y `release_month`, campos opcionales tipados y validados, tomados del índice de lanzamientos y contrastados con cada manifest. No son el año del mensaje de Discord, del lote ni de la importación. Hay 12 ninjas por año entre 2020 y 2025, y nueve en 2026. Las cuatro definiciones curadas también conservan estos metadatos en el seed. La ficha muestra `Release Year`; el listado IPC entrega año/mes para futuros filtros, sin introducir todavía un control de filtrado.

El paquete de esta revisión tiene versión `2026.10.03-release-date`. `normal-launch-release-date.json` registra 81 actualizaciones de metadatos, cero altas y cero conflictos, conservando los IDs. La base de builds mantuvo SHA-256 `cb77feacef2a8ab40401f79bbb7d95fb803d87ce7652510b01076730b1e5853c`. Se verificaron sin cambios los 184 índices/manifests del Intake.

El ejecutable habitual es `target/release/unlimited-ninja-desktop.exe`. `target/debug/unlimited-ninja-desktop.exe` utiliza el mismo perfil cuando también se abre desde Explorer. El acceso directo `Unlimited Ninja Tool.lnk`, en la raíz del repositorio, abre el ejecutable habitual sin argumentos de mantenimiento. El acceso local `Actualizar-catalogo.lnk` solo sirve para solicitar la instalación explícita del paquete preparado; no es necesario para el uso cotidiano. Ambos se excluyen de Git porque contienen rutas de esta instalación.

La suite Rust completa, las siete pruebas Python, Clippy y las comprobaciones de formato pasaron con esta revisión. Tras un fallo de memoria del compilador al lanzar la suite con paralelismo automático, se recompiló y ejecutó correctamente con `-j 1`.

Ambos ejecutables se recompilaron. La repetición desde Explorer con el ejecutable optimizado registró cero altas, actualizaciones y conflictos, con las bases de catálogo y usuario idénticas byte a byte (`normal-launch-repeat.json`). El perfil virtualizado de Codex también recibió las mismas 81 actualizaciones de fechas, sin conflictos.

La apertura cotidiana de `Unlimited Ninja Tool.lnk` desde Explorer, sin argumentos de instalación, se comprobó después de reiniciar: 81 resultados y retratos visibles. La ficha de Natsu muestra `Release Year: 2025` en Overview.

Trabajo autorizado por el usuario después de la auditoría, en seis tandas mixtas. No es el cierre de M9.1 ni inicia un panel de administración. El Intake se ha tratado exclusivamente como fuente de lectura; el bloque se cierra con un único commit (véase el estado de cierre al principio).

## Resultado

| Contenido | Intake activo | Catálogo resultante |
| --- | ---: | ---: |
| Ninjas | 81 | 81 |
| Equipment sets | 53 | 55 |
| Accessory sets | 47 | 49 |
| Total | 181 | 185 |

Hay siete coincidencias verificadas: Natsu, Nezuko, Shodai/First Hokage, Jigen, Yin-Yang Equipment, Radiance y Guren Accessories. Conservan sus IDs y las definiciones anteriores, que contienen más mecánicas estructuradas. También se conservan las cuatro definiciones anteriores ausentes del Intake: Izanami e Iron Will Equipment, Senju e Izanami Accessories. Resultado: **174 altas, sin duplicados ni conflictos de importación**.

Los índices principales son la única selección de entrada. No se importan pilotos, staging ni archivos históricos ajenos a esos índices. Los nueve ninjas de enero–septiembre de 2026 están incluidos. Las marcas administrativas antiguas de revisión o disponibilidad desconocida no excluyen contenido que el usuario ha confirmado.

| Tanda | Ninjas del Intake | Accessory sets | Equipment sets | Definiciones acumuladas |
| --- | ---: | ---: | ---: | ---: |
| 1 | 14 | 8 | 9 | 41 |
| 2 | 14 | 8 | 9 | 71 |
| 3 | 14 | 8 | 9 | 100 |
| 4 | 13 | 8 | 9 | 128 |
| 5 | 13 | 8 | 9 | 158 |
| 6 | 13 | 7 | 8 | 185 |

Las cantidades por tanda incluyen las coincidencias; no todas son altas. `data/intake/install-report.json` registra el resultado de cada transacción. `final-verification.json` registra la revisión final de notas y nombres de habilidades, y la repetición sin cambios. Se hicieron copias SQLite consistentes antes de cada escritura de catálogo. Las siete builds anteriores (cuatro Equipment, dos Accessories y una Ninja) conservaron la misma huella SHA-256 en `user-data.sqlite`.

## Conversión y límites de cálculo

`tools/intake_pipeline.py` lee los manifests, mantiene evidencia completa, transforma los campos al esquema actual y genera `data/intake/package/`. El registro `data/intake/identity-map.json` fija la correspondencia de las 181 identidades de origen con sus IDs del catálogo. El nombre visible no participa en la detección de duplicados. Kumogakure Physical/Strategy y Sarutobi Attack/DEF permanecen como sets distintos.

Se conservan stats de piezas, atributos y crecimientos de ninjas, etapas, bonuses, talento, habilidades, awakenings, textos y metadatos normalizados. La lectura de siete fichas antiguas en chino está documentada con valores y hashes en `conversion-overrides.json`. HP de la ficha se conserva en `base_attributes.power` conforme a la convención del modelo existente; no se inventa una fórmula de HP final.

Los modificadores permanentes con objetivo y valor representables se estructuran para los evaluadores y filtros actuales. La conversión distingue porcentajes diferentes en una misma línea, contribuciones propias y aliadas, disminuciones y excepciones explícitas al cap. Una transición explícita de awakening `83% → 86%` añade la diferencia de 3 puntos al valor anterior. Los textos originales siguen mostrando los valores completos.

Las mecánicas de combate no se simulan. Algunos efectos inequívocos de sets se conservan también como contratos de eventos (`calculation_support: NONE`); otros quedan como texto y evidencia normalizada. `documented_mechanics_json` conserva esa evidencia sin confundirla con acciones ejecutables. El validador actual inspecciona recursivamente objetos con etiquetas de acciones: por eso la evidencia ajena al contrato se conserva como JSON serializado, además del manifest completo en `evidence/`.

Los componentes de cláusulas que no pueden entrar en el cálculo estático aparecen en notas editoriales del ninja o bonus. Incluyen objetivos por género, familias/nombres concretos sin membresía representada, selectores de mayor/menor valor, porcentajes por roles distintos en una misma cláusula y conceptos de escudo/resistencia todavía sin equivalencia confirmada. El informe de cobertura identifica las cláusulas conservadas. **Que una entrada esté importada no significa que toda su mecánica esté calculada**.

El catálogo más grande también amplía el espacio de búsqueda de los generadores. Las consultas muy amplias pueden alcanzar los límites de trabajo que ya tiene el motor y mostrar resultados incompletos; se conserva esa indicación y no se presenta el resultado como una búsqueda completa cuando alcanza el límite.

Se mantiene `Attack` como el bucket existente `stat:attack`; el motor sigue sin calcular estadísticas finales ni propagar una fórmula de Attack físico/estratégico. Defense explícito se normaliza a sus dos componentes cuando corresponde. El texto oficial conserva Attack/Defense/Physical/Strategy. S.Block, su resistencia, Dodge y las resistencias a Seal/Disable conservan IDs distintos de conceptos parecidos; no se inventan caps o fórmulas que no están representados.

`Normal Skill` en las fuentes antiguas se conserva como la denominación de una habilidad. No demuestra que sea el ataque básico `Normal Attack`; no se inventa un disparador `ON_NORMAL_ATTACK` a partir de ese encabezado.

## Susano y bonuses ausentes

Susano Accessories contiene BASE y R1 con la interpretación confirmada por las dos imágenes del usuario. BASE: Force/Chakra/Agility 67500 y Power 675000; R1: 69000 y 690000. Force: Damage Rate 35 en ambas etapas, Final Damage 20/25. Chakra: Attack 30 y Damage Rate 25/30. Agility: Final Damage 35/40. Power: Attack 20 y Damage Rate 25/30, CC Resistance 20. Weaken enemy DEF del bonus completo: 40/60.

La transcripción de septiembre no crea otra versión: su imagen es idéntica al original BASE archivado, pero sus valores transcritos discrepan. La conversión usa las capturas de enero corroboradas por el usuario, y conserva todas las fuentes como evidencia. No se ha corregido ni renombrado nada en el Intake.

Saint, Bloodfang, Otsutsuki, Heroism y Devout no reciben un bonus inventado de ocho piezas. Equipment conserva su funcionamiento de bonuses de 2/4/6, independiente de Accessories. Una única imagen representativa por pieza se comparte entre etapas.

## Paquete y actualización conservadora

El paquete completo contiene 185 definiciones y 1075 assets registrados. Incluye JSON, imágenes originales seleccionadas, evidencia, informe, seis manifests acumulativos y SHA-256. Ocupa aproximadamente 937 MB, principalmente por animaciones originales. Los media generados se excluyen de Git; hay que regenerarlos o distribuir la carpeta completa para instalar el paquete.

`application::catalogue_update` compara por ID el valor instalado, el paquete entrante y la última versión importada de ese paquete. Si el usuario no ha cambiado una entrada, puede actualizarla; si la ha modificado, se conserva la edición y se registra el conflicto. Una eliminación local también se respeta. Las entradas ausentes del paquete permanecen. La unidad conservadora es la definición completa, no una mezcla automática de campos. Stats, statuses, assets y enlaces tienen su propia identidad y comparación.

La migración de catálogo 002 almacena la última versión recibida. No cambia las migraciones de usuario. Catálogo y baseline se escriben en una sola transacción después de validar la combinación resultante. Un paquete repetido idéntico no escribe el catálogo ni crea otra copia de seguridad. Las builds conservan las referencias anteriores a ninjas y piezas.

`persistence::package` comprueba los archivos necesarios y sus SHA-256 antes de instalar media inmutables en `assets/` junto a `catalogue.sqlite`. La aplicación busca allí primero y mantiene los recursos incluidos en el ejecutable como respaldo. Un archivo existente con bytes distintos se rechaza. Los checksums detectan corrupción; no autentican al autor de un paquete. Los media que hayan quedado copiados antes de un fallo no sustituyen el catálogo anterior.

La instalación se verificó sobre el catálogo identificado durante la ejecución:

`%LOCALAPPDATA%\Packages\OpenAI.Codex_2p2nqsd0c76g0\LocalCache\Local\com.unlimitedninja.catalogue\catalogue.sqlite`

Windows puede redirigir las rutas según cómo se lance la aplicación. Para otra instalación, hay que leer el diagnóstico de esa instancia; no escoger una base por su nombre. El seed de referencia incorporado al ejecutable permanece en 0.6.0 (11 definiciones): una instalación nueva necesita aplicar el paquete. Este trabajo no implementa todavía un editor ni un importador gráfico.

## Reproducción

```powershell
C:\Python311\python.exe -B tools/intake_pipeline.py --intake <user-profile>\Documents\UnlimitedNinjaIntake --output data/intake/package --version 2026.10.04-display-text
cargo run -p persistence --offline -- check-package catalogue.json data/intake/package
cargo run -p persistence --offline -- plan-package RUTA_CATALOGO catalogue.json data/intake/package
```

Después de revisar el plan, `apply-package` con los mismos argumentos instala el paquete. **No usar el antiguo comando `import` como mecanismo de actualización**: reemplaza el catálogo completo. `tools/install_intake_package.py` automatiza las seis tandas de esta importación inicial; su control de recuentos corresponde al perfil auditado. Para actualizar catálogos con entradas propias, usar la API/CLI conservadora general, revisar conflictos y mantener esas entradas.

Para un paquete futuro, generar en una carpeta nueva, revisar identidades y cobertura y asignar una versión explícita. Si cambia una fuente de las siete coincidencias curadas, el convertidor exige revisar su mapeo; no descarta silenciosamente esas novedades. Si cambia la identidad de origen (por ejemplo un nuevo hilo para el mismo ninja), registrar la correspondencia confirmada antes de importar. Ni el nombre ni el hash de una imagen bastan para decidir identidad.

Las futuras actualizaciones distribuidas y el editor manual podrán utilizar esta misma validación y persistencia, pero su interfaz y distribución quedan para una fase autorizada posterior. No hay todavía firma de paquetes, resolución gráfica de conflictos ni control automático de regresión de versiones.

## Verificación

- Suite Rust completa del workspace: correcta; pruebas extendidas/mediciones conservan sus exclusiones habituales.
- Seis pruebas de importación y cinco de normalización de display (`crates/persistence/tests/packages.rs`, `display_text.rs`): seis tandas acumulativas, repetición, awakenings, conservación de ediciones y entradas locales, eliminación local, evidencia nullable, corrupción y ausencia de escrituras en la base de usuario.
- 54 pruebas Python: significado de porcentajes, objetivos, resistencias distintas de sus estadísticas ofensivas, cláusulas no representadas, normalización de `display_text` y higiene del paquete (sin rutas locales).
- Clippy con `-D warnings` y formato Rust: correctos.
- Frontend: 312 pruebas, Prettier, TypeScript y build correctos.
- Ejecutable Tauri debug recompilado y 15 pruebas de escritorio con perfil aislado correctas.
- Ejecutable optimizado de uso habitual también recompilado. Revisión nativa: recuentos 81/55/49, ficha y crecimientos de Gaara, ocho piezas de Baryon y Susano BASE/R1 con los mismos iconos y valores 67500/69000.
- Verificación inicial del ejecutable optimizado desde Codex: 81 ninjas y retratos visibles. La apertura desde Explorer quedó sin comprobar entonces porque expiró el permiso del conector. La revisión posterior reprodujo y corrigió la diferencia entre perfiles, como se describe al principio de este informe.
- Paquete: validación de contratos y hashes; instalación sin conflictos; repetición con base de catálogo idéntica byte a byte; base de usuario idéntica; 184 manifests/índices del Intake verificados sin cambios.

M9.1 y M9.2 se aceptaron y cerraron por separado con sus propios commits; esta importación no forma parte de ellos.
