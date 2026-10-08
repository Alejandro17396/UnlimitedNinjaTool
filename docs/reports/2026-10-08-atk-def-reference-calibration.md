# ATK/DEF reference: Current / Adjusted 25% — aceptado

2026-10-08. Cambio autorizado después del cierre Ninja Mechanical Impact v4
`9aebada76c549fc7cafa1354179c41b38611d92f`. El usuario confirma que la prueba manual
funciona y autoriza el commit independiente de esta calibración.
Commit de cierre: `feat(strategy): add selectable ATK/DEF reference calibration`.
No reabre la migración de Control ofensivo ni Equipment/Accessories.

## Contrato

Mechanical Impact v5 añade `atk_def_reference`: `CURRENT` (default, también si se
omite en una petición anterior) o `ADJUSTED_25`. El scope de búsqueda y Why devuelve
la política aplicada. El selector está dentro de Refine y sigue disponible con
Best valid layer, porque ATK/DEF puede ser la capa primaria de Tanking.

Current conserva la clasificación v4. Adjusted modifica exclusivamente las referencias
de DEF física, DEF estratégica y Enemy ATK general, separadas para Self y Allies.
No modifica magnitudes, selectors, requirements, provenance, condiciones de rival,
kit externo, HP, counters, thresholds, Control, Damage, DR/AIR, Final Damage ni Anti-Control.
Los cambios en Tanking sí afectan filtros, Match, orden y Why; no son un cambio de badges.

La política convive con Full catalogue y Selected period. Fecha filtra emisores;
Role sigue siendo filtro de salida, y el catálogo de receptores compatibles sigue completo.
Las referencias se almacenan en una caché acotada cuya clave incluye período y política.
La proyección de contextos se reutiliza; seleccionar Adjusted no vuelve a buscar receptores.

## Cálculo exacto

25% significa masa cero en la población final del componente, no 25% del catálogo de 81
ni añadir 25% al número positivo. `z = n × 0.25 / 0.75 = n/3`.
Se usa `F = 0.75 F_contributors + 0.25 δ0`. Con 21 positivos equivale a siete ceros;
con 45 a quince. No se redondea ni se inventan identidades.

Para reproducir el diagnóstico se conservan cuantiles type-7 sobre frecuencias racionales
mínimas: tres copias de cada valor positivo y n ceros. Las copias representan pesos.
El percentil positivo es `0.25 + 0.75 × mid_rank`; shrinkage conserva el número real de
contribuyentes (o excesos puntuados cuando hay template), nunca el tamaño replicado.
Templates, rareza, universo y prevalence se derivan del catálogo real y se conservan.
Los templates por período no se convierten en aportaciones universales puntuadas.
`PopulationStats.zero_reference_share` hace explícito el peso; values y n siguen siendo reales.
El cuantil ponderado admite otras convenciones: esta entrega reproduce la del diagnóstico aprobado.

La combinación ordinal v4 permanece: DEF física/estratégica son un solo mecanismo;
ambos mecanismos Moderate+ garantizan High, ambos High+ garantizan Very High;
ausencia o distancia mayor que dos niveles baja una banda. No se suman DEF y ATK.

## Resultados MAX / General / Full catalogue / ATK/DEF / Match All

| Referencia | Self Moderate+/High+/Very High+ | Allies Moderate+/High+/Very High+ | Self+Allies Moderate+/High+/Very High+ |
|---|---|---|---|
| Current | 19 / 13 / 3 | 17 / 12 / 2 | 16 / 11 / 2 |
| Adjusted 25% | 22 / 18 / 3 | 17 / 16 / 2 | 16 / 15 / 2 |

Allies Moderate → High: Hashirama-Madara, Hinata Soccer Star, Kakashi Kamui y Sasuke Taka.
Self Moderate → High: Chojuro, Hinata Soccer Star, Kakashi Kamui, Sasuke Taka y Menma.
Self Minor → Moderate: Roshi, Kurotsuchi y Boruto.
Hades/Madara/Sakon siguen High; Orochimaru y Animal Path siguen Very High;
Utakata Allies sigue Moderate. Ningún vector alcanza Exceptional con este 25%.
Las bandas de esta tabla son solo del vector; Shodai conserva su fortaleza DR/AIR.

## Validación y rendimiento

Fixture independiente versionada: `crates/application/tests/fixtures/atk-def-reference-queries.json`.
48 sets de queries exactos (24 Current y 24 Adjusted) reproducen el diagnóstico; cubren
Tanking y Tanking+Anti-Control, cuatro recipient modes y tres mínimos, con contextos/pairs coherentes.
Tests adicionales: DTO/default/rechazo de políticas desconocidas, ponderación exacta,
confianza real, rareza/template/empty, cohortes, role, Base/Current, Match parcial,
inmutabilidad de evidence y métricas/perfiles ajenos al ajuste, frontend y Why lazy.

Validación: Rust workspace **980 passed / 0 failed / 26 ignored**; los **577 tests frontend**
quedan validados entre la suite general (576 passed, un timeout) y el reintento aislado de
AccessoryGenerator (44 passed). El timeout fue en un test previo durante compilación concurrente;
no se cambió el test ni su límite de tiempo. Los tests nuevos frontend pasan también aislados.
TypeScript/Vite, Clippy workspace/all-targets `-D warnings`, rustfmt, Prettier y diff-check pasan.
Build Tauri DEBUG final generada y smoke real WebView2/IPC/SQLite pasa (58 segundos), incluyendo
Current12 → Adjusted16 → Current12, Kamui Ally High, Why y preservación de Current Profiles/gear.
Capturas/evidencia local: `target/desktop-smoke-h6OgJI/atk-def-reference-*.png/json`.

Medición de escritorio DEBUG (no SLA): consulta Adjusted 52,76 ms; construcción de referencia
4,54 ms; preparar Why de Kamui 2,29 ms; payload wire 163.594 bytes UTF-8. Se reutilizan sus
18 contextos agrupados y los 480 contextos lógicos de receptores/Nature; no se vuelve a
proyectar todo el catálogo al alternar el selector. Las cifras no incluyen render/frontend.
La serialización interna sin registro compartido de atoms es mayor (343.972 bytes);
el smoke mide la respuesta IPC compacta real. No se añaden recipients ni contexto de formación.

## Prueba manual

Abrir la build DEBUG en `src-tauri/target/mechanical-review/debug/unlimited-ninja-desktop.exe`.
Ninjas → Mechanical Impact → Tanking únicamente → Allies → High+ → Max →
ATK/DEF vector → Role All → All time → Full catalogue → Match All.
En Refine, ATK/DEF reference Current debe devolver 12; Adjusted debe devolver 16.
Kakashi Kamui y Hashirama-Madara Allies deben pasar a High. Abrir Why y comprobar
referencia, valores nominales y requisitos. Volver a Current debe restaurar los resultados.
Comparar también Self y Self+Allies y, si interesa, Selected period.

La elección de 25% es una calibración explícita experimental, no frecuencia real ni
probabilidad de rivales ni garantía de meta. El usuario acepta la entrega del selector;
ninguna otra capa recibe ceros artificiales y no se retira Current Profiles.
