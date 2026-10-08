# Diagnóstico: Ninja Generator, CC 250 / Attack 50 / Weaken Enemy Attack 40

Informe histórico previo a los cambios. La solución autorizada se ha implementado;
ver [arquitectura, pruebas, rendimiento y revisión manual](2026-10-08-ninja-generator-progressive-search.md).

## Resultado confirmado

La configuración del usuario es válida. Danzo cumple los requisitos y queda fuera de la
búsqueda general porque el presupuesto global se agota antes de resolver sus contextos.
El resultado visible es parcial; no demuestra que Jigen sea el único ninja que cumple.
No se ha cambiado la lógica de producción, el catálogo ni los datos del usuario.

## Reproducción

Catálogo local Intake: 81 ninjas, 55 conjuntos de Equipment, 49 de Accessories;
512 candidatos Equipment y 448 Accessories. Los resultados coinciden exactamente con
las capturas proporcionadas por el usuario.

- Todos los ninjas, cualquier rol, sin selección manual; todos los equipos y accesorios.
- Despertar AW1 / AW2 / AW3; BASE excluido.
- Naturaleza FIRE / WATER / EARTH / WIND / THUNDER; NONE excluido.
- Sin ámbito de enemigo especificado.
- Equipment: 6 / 4+2 / 2+2+2.
- Accessories: ACTIVE_PAIRS / TOTAL_ACCESSORY / ANY_VALID.
- ALL: CC Resistance >= 250, Attack >= 50, Weaken Enemy Attack >= 40.
- Tipo de contribución: ADD_PERCENT_POINTS|ADDITIVE; orden predeterminado.

| Consulta | Contextos | Sin certificar | Familias encontradas | Builds certificadas |
| --- | ---: | ---: | --- | --- |
| Todos, límites actuales | 490 | 450 | Solo Jigen: 18 | Jigen: 30.061.878 |
| Solo Danzo, mismos filtros y límites | 5 | 0 | 18 | 30.061.878 |
| Solo Jigen, mismos filtros y límites | 5 | 0 | 18 | 30.061.878 |

La búsqueda general consume exactamente 20.000.000 transiciones, con 1.164.660
pasos de preparación y 1.608.470 estados. Danzo queda con NOT_CERTIFIED y valor null,
no con cero certificado. Su consulta individual consume 3.087.170 transiciones.

## Comprobación independiente con el constructor

La primera build recuperada usa Summoning completo BASE con Kunai, Yaksa FORCE,
Mekansm CHAKRA e Izanami AGILITY y POWER, todos BASE. Coincide con la combinación
descrita por el usuario, con los nombres normalizados del catálogo.

El evaluador canónico `evaluate_ninja_build` confirma, sin incidencias:

| Ninja y contexto | CC Resistance | Attack | Weaken Enemy Attack |
| --- | ---: | ---: | ---: |
| Jigen AW1 / WATER | 251 | 55 | 50 |
| Danzo AW1 / EARTH, mismo equipo y accesorios | 251 | 55 | 50 |

Ambos tienen tipo de combate TAIJUTSU. La exclusión de Danzo no se explica por
compatibilidad del arma, naturaleza no seleccionada, rol, filtros ni incumplimiento.
Esta reproducción utiliza las capturas y la consulta del usuario; no depende de
interpretar el vídeo adjunto.

## Causa en el código

En `crates/engine/src/ninja_generator/search.rs`, `Budget::new(limits)` se crea antes
del bucle de identidades. Todas consumen el mismo presupuesto. Las identidades se
recorren por ContentId mediante BTreeSet; Jigen se resuelve antes que Danzo.

Los dominios de equipo y accesorios se reutilizan por compatibilidad, pero la relación
de estados que cumple los tres requisitos se recorre nuevamente por contexto. Cada
par de vectores consume una transición. Al agotar el presupuesto, Budget conserva
`exhausted = true`: los siguientes contextos que requieren trabajo no se resuelven.
Se registran como NOT_CERTIFIED, con una incidencia de límite de trabajo.

En `frontend/src/NinjaGenerator.tsx`, la lista incluye únicamente identidades con
familias encontradas. Los candidatos desconocidos sin familias no se muestran.
Existe el aviso general que aparece en la captura, pero el encabezado de un único
ninja puede interpretarse como una respuesta exhaustiva.

## Alcance de una corrección futura

La corrección debe abordar el trabajo repetido y el reparto o continuación del
presupuesto, conservando el cálculo exacto. La interfaz debe hacer explícitos los
candidatos pendientes y que el resultado es parcial. Aumentar una constante por sí
solo no garantiza resolver otras consultas más complejas.

Como alternativa temporal verificada, seleccionar solo Danzo en la selección manual,
conservar todos los demás filtros y generar de nuevo devuelve sus builds.

## Propuesta concreta de corrección general

Esta sección describe el diseño recomendado; no está implementado ni se ha medido
todavía su rendimiento. Afecta a todos los candidatos, sin reglas especiales para
Danzo, Jigen ni ningún rol.

### 1. Reutilizar la resolución exacta entre contextos equivalentes

`Prepared` ya reutiliza dominios y distribuciones de Equipment y Accessories.
Falta reutilizar la relación que determina qué pares de estados satisfacen la
consulta: actualmente el bucle `ed × ad` se ejecuta nuevamente por contexto.

Añadir, dentro de la sesión, una caché de relaciones certificadas por dominio
compatible y vector completo de aportaciones estáticas del ninja a los requisitos.
La equivalencia incluye presencia/ausencia y tipo de contribución, además de valores.
Consulta, catálogo, pools, ámbitos y criterios quedan fijados por la sesión; cualquier
cambio genera otra sesión. El ámbito de enemigo se respeta en la evaluación canónica
de cada contexto. La compatibilidad de los dominios debe conservar todos los
selectores de actor utilizados por equipo/accesorios y las restricciones de arma.

No basta con compartir el número de CC Resistance ni con ser Assaulter. Se comparte
solo cuando todo lo que determina la aceptación coincide. Jigen y Danzo en los
contextos demostrados son un ejemplo de esa equivalencia para esta consulta.

La relación compartida contiene grupos aceptados y sus multiplicidades. Cada ninja,
despertar y naturaleza conserva sus propias familias, identidad, contexto, orden y
testigos recuperables. El ranking se calcula con sus propios datos cuando proceda.
Solo se memorizan resultados certificados; una interrupción no se almacena como
imposibilidad. Las comprobaciones de precisión del contexto siguen aplicándose.

### 2. Convertir el límite de trabajo en procesamiento por tandas

El límite de una tanda no debe ser el punto final de toda la consulta. Preparar una
cola de tareas sobre los dominios y relaciones distintos, reutilizar los índices y
procesar todos los contextos equivalentes con el resultado de su tarea.

Al acabar el presupuesto de una tanda, conservar el punto de continuación y seguir
en otra tanda sobre la misma consulta y snapshot. Exponer progreso y cancelación;
si se detiene la búsqueda, conservar una continuación explícita cuando sea viable.
El punto de continuación debe incluir los pares ya recorridos y los grupos parciales
para no recomputarlos ni publicar familias duplicadas. La publicación conserva las
protecciones de sesión/latest-wins ya existentes.

Mantener límites de memoria y comprobarlos aparte del trabajo realizado. Una
limitación de precisión, compatibilidad desconocida o memoria no se corrige con otra
tanda: debe conservar su motivo explícito. La caché mejora el coste; la continuación
evita que los candidatos al final de la lista se abandonen por el límite acumulado.

### 3. Mostrar la completitud de la búsqueda separada del resultado

Durante el procesamiento: por ejemplo, «1 ninja con builds encontradas; 450 de 490
contextos pendientes», con progreso. Al detenerse: «Búsqueda parcial» y el motivo,
con continuación si está disponible. Las identidades sin resolver deben poder
consultarse como pendientes, separadas de los ceros certificados.

La búsqueda es completa cuando todos sus contextos tienen una resolución certificada
de aceptación o imposibilidad, independientemente de si se han expandido todas las
familias/perfiles/builds o de si se ha podido aplicar el orden solicitado. Esto no
exige enumerar los millones de builds concretas: su conteo y recuperación siguen
usando la representación comprimida actual.

### Criterios de aceptación de la corrección

- La consulta completa reportada deja de abandonar candidatos al agotar una tanda.
- Danzo conserva sus 18 familias y 30.061.878 builds; el testigo EARTH mantiene
  251 / 55 / 50 y compatibilidad correcta.
- Las identidades/contextos con aportaciones equivalentes obtienen los mismos
  conjuntos válidos, sin mezclar los efectos que dependen de naturaleza, rol o rival.
- Buscar un candidato solo o dentro de la búsqueda general produce los mismos
  conjuntos y conteos una vez completada la búsqueda.
- Cambiar el orden de recorrido no cambia la respuesta final.
- Con presupuestos pequeños, varias tandas alcanzan el mismo resultado que una
  ejecución completa; no duplican familias ni pierden testigos.
- Un oráculo por enumeración canónica con pools pequeños verifica pertenencia y
  conteos; la reproducción con catálogo completo verifica el problema real.

La caché por sí sola debe medirse contra la consulta real: no se afirma que baste
para completarla dentro del límite actual. Aumentar el límite o asignar un límite
independiente a cada ninja puede aliviar este caso, pero no sustituye la reutilización
y la continuación para consultas más grandes.

## Evidencia y validación

Se añade una prueba optativa permanente en
`crates/engine/tests/ninja_generator_measurements.rs`,
`reported_cc250_attack50_weaken40`. Reproduce las tres consultas, registra estados,
recupera testigos y comprueba los valores con el evaluador canónico y la ausencia de
incidencias. No se añade una excepción para Danzo ni se modifica el solver.

```powershell
cargo test -p engine --test ninja_generator_measurements reported_cc250_attack50_weaken40 --release --offline -- --ignored --nocapture
```

Resultado: 1 prueba pasada. La ejecución del solver de las tres consultas y recuperación
terminó en 13,51 segundos, sin contar compilación. Formato de la prueba y diff check
verificados. Log local completo, excluido de Git: `target/ninja-cc250-audit.log`.
Las pruebas previas del mismo diagnóstico pasaron: 15 engine, 1 application y 44 frontend.

La consulta completa permanece sin corregir en esta entrega de diagnóstico.
