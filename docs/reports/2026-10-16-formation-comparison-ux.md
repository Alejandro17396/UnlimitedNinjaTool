# Formation Comparison: navegación y explicación de subtotales

Nota posterior: la semántica de subtotal descrita aquí corresponde a la primera pasada UX.
La decisión aprobada posterior de Nature baseline en §20 de docs/50 y el informe
2026-10-16-formation-package-baseline.md sustituyen esa política para la matriz principal.
Este informe se conserva como registro de aquella validación.

Esta pasada modifica presentación y navegación. No cambia Package, Applied, las bases
nominales, la evaluación de receptores ni el motor de diff. No incorpora Full Formation.

## Navegación

- Applied muestra una sola clave mecánica: selector buscable y Previous/Next. Conserva la
  selección válida; si desaparece por Only differences, elige la siguiente clave en el orden
  canónico, o la última disponible si estaba al final. Sin claves muestra un estado vacío.
- Orden: secuencia de `data/reference/stats.json`, reutilizada directamente, independiente
  del idioma, de Map/HashMap y del orden de evaluación. Force, Chakra, Agility, Power;
  Physical Attack, Strategy Attack, Physical Defense, Strategy Defense, Speed, HP; después
  las rates en el orden del catálogo. Damage/Avoid Offense y Defense se insertan después
  de Damage Rate; Final Damage Offense y Defense después de Final Damage Reduction;
  Control Defense después de CC Resistance. Stats nuevas no registradas van al final,
  ordenadas por ID. Claves distintas de una misma stat se desempatan con la serialización
  canónica de su contrato completo, y el selector las distingue por operación/receptor/
  stacking/cap y número de variante. Nunca se fusionan claves por tener el mismo nombre.
- Package tiene seis tabs Nature en orden Fire, Water, Earth, Wind, Thunder, None. Solo
  materializa el contenido de la Nature visible. Mantiene la Nature al cambiar controles.
- Overview conserva el resumen fuera de la colección paginada. Overview, Effects & Actions,
  las filas numéricas de Package y los términos cualificados usan páginas de ocho entradas.
  La navegación sigue el patrón de CatalogueLibrary: Previous, Page X of Y, Next.
- La paginación opera después de filtros/Only differences, reinicia al cambiar esos
  controles y limita siempre la página al rango válido. Cambiar las capturas/revisión
  reinicia las páginas; conserva la Nature y la stat si siguen siendo válidas. Cambiar solo
  el inspector no sustituye las capturas.

## Breakdown e inspección

Las tarjetas de contribución muestran proveedor (con portrait e inspección), magnitud,
stat/mecanismo raw, Own/Received from allies, Talent/Talent Awakening, Direct/Certified
equivalent y elegibilidad/condición. Los términos omitidos conservan magnitud conocida,
restricciones AND y los conjuntos OR de cada dimensión. Sources & breakdown no abre ni
monta el JSON; Technical details es un disclosure secundario cerrado y de carga diferida.

Quick inspect reutiliza DetailsPopover (hover de 250 ms, clic para fijar, Escape para cerrar,
panel interactuable con scroll interno), ProseSections extraído sin cambios de PlayerDetail,
`get_ninja` para los textos originales y `get_resolved_ninja` para identificar los grupos
activos/retirados en el awakening capturado. Muestra los textos registrados de la ficha,
incluidos awakenings y otras abilities que el read model publique. Los textos de otros
awakenings siguen etiquetados por su stage; no se reinterpretan operaciones ADD/REPLACE/
REMOVE en React. La carga se hace al abrir la inspección. La evaluación de Formation no
se solicita para consultar textos. La ficha completa sigue usando el mismo renderer.

## Qué contaba Applied coverage

Para la clave mecánica exacta seleccionada, contaba perfiles Applied que tienen un
`NumericFact` para esa clave, dividido entre todos los perfiles Applied modelados.
Ahora se presenta como **Recipients: X / Y members**. No cuenta candidatos pendientes,
no suma magnitudes y no exige un neto distinto de cero: dos contribuciones que se
compensan, o una contribución registrada de valor cero, siguen teniendo receptor.
Main no es un perfil y no entra en el denominador.

## Investigación de Known subtotal but incomplete

El mensaje procedía de `engine::comparison::formation::package_diff`. No significa que
la suma visible esté mal: es una suma confirmada que puede no ser el total del perfil.
El campo `PackageProfile.complete` indica que se pudieron resolver las fuentes; no
significa que desaparecieron todas las restricciones de cada stat.

La consulta Nature reduce únicamente predicados fijados. No inventa Role, gender,
combat type, groups, identidad ni oponente. `query_package` separa términos compatibles
estáticos sin restricciones de los residuales:

| Residual / estado | Efecto sobre delta del subtotal estático |
| --- | --- |
| `QUALIFIED` con clave conocida: role, gender, combat type, groups, identity, Self, exclude-self, Main simbólico, oponente sin fijar | Bloquea solo la misma clave completa: stat/base, receptor, operación, stacking, cap y qualifiers. |
| `UNKNOWN` con clave conocida: metadata/stacking/acción no soportada o fuente no calculable | Bloquea solo esa clave completa. |
| `UNKNOWN` sin clave numérica, dirigido a aliados/Self | Guardia deliberadamente amplia: puede bloquear todas las claves aliadas. Ejemplo existente: APPLY_STATUS estático no evaluado. No hay un contrato que certifique qué stats puede modificar. |
| `UNKNOWN` sin clave numérica, dirigido a enemigos | No contamina automáticamente las stats aliadas. |
| `PENDING_SELECTION`: highest/lowest/random/quantity | Fuera del subtotal permanente. Por sí solo no bloquea el delta de ese subtotal. |
| `DYNAMIC_ACTIVATION`: evento, chance, HP threshold, timing/lifetime condicional | Fuera del subtotal permanente. Por sí solo no bloquea su delta. |
| Fuente ausente/no evaluable o perfil imposible | No se certifica un total/delta; se conserva la evidencia conocida. |

Un Nature incompatible elimina la fuente de esa consulta, no deja un residual que contamine
otras filas. Una supresión enemiga raw sin equivalencia certificada usa `ENEMY_POLICY`:
no se suma ni cancela contra buffs aliados. Las inmunidades soportadas permanecen separadas.

### Reproducciones verificadas

- Speed +468 universal y +40 Fire AND Support: Fire conserva +468 confirmado y el término
  +40 pendiente de Role. Incluso A=B conserva delta incompleto con la política existente.
  HP +165 y Final Damage Defense +25 en la misma formación conservan delta 0 certificado.
  Consultando Fire AND Support en ambos lados se confirma Speed +508 y delta 0.
- HP +165 universal y +40 Self, o +40 All allies excluding self: falta identidad del
  receptor lógico. Los +40 no se suman al baseline. Un perfil Nature incompatible elimina
  la rama Self y permite comparar el baseline que queda.
- Damage/Avoid Defense +127 directo y Enemy Damage Rate -35 restringido a enemigos Water:
  falta opponent Nature. El equivalente +35 queda cualificado; Damage/Avoid Defense no
  tiene delta completo, mientras Final Damage Defense +25 puede conservar delta 0.
- Speed +468 con +40 ranked y +50 activado por evento: quedan fuera del subtotal estático;
  comparar ese subtotal de +468 contra sí mismo sí conserva delta 0. La UI sigue mostrando
  los términos condicionales por separado.
- APPLY_STATUS estático sin clave: se reproduce y documenta la guardia amplia para aliados;
  la misma acción enemiga no contamina Speed/HP aliados. Es una política conservadora
  explícita, no una suma accidental. No se estrecha sin certificar el efecto numérico de
  esas acciones; esta pasada no añade un intérprete de statuses.

El smoke IPC también reproduce el estado con datos reales: A contiene Natsu Dragneel Fire
y Shodai Hokage Water; B contiene los mismos dos Ninjas Water, todos en BASE. Para la
consulta Fire, Speed muestra +234 en ambos lados y conserva en A +93 Self de Natsu;
HP muestra +70 con +60 Self pendiente en A; Damage/Avoid Defense muestra +90 con +75
Avoid Injury Self pendiente en A. B no tiene esas ramas Self compatibles con Fire.
Las magnitudes universales coinciden, pero no se certifica el delta de todo el perfil.
Son reproducciones independientes, no una atribución de los números del vídeo a ese roster.

No se ha demostrado un falso incomplete en términos numéricos de clave conocida: las
pruebas comprueban que Role de Speed no contamina HP/Final Damage y que diferencias de
receptor/operación/cap no se explican como la misma clave. La guardia de acciones UNKNOWN
sin clave es más conservadora; se hace visible en el breakdown y se deja intacta.

### Residuales iguales no se cancelan automáticamente

La función actual de diff recibe PackageProfile, no el registro completo de occurrences.
Su provenance conserva acción/target/proyección/emisor, pero no toda la condición,
trigger/lifetime y contexto del emisor. Igualar solo importe, effect_id o incluso el
QualifiedTerm no demuestra igualdad de la función condicional en ambos snapshots.
Por eso no se añade una regla de cancelación parcial. Una futura certificación necesitaría
la identidad semántica completa del occurrence, perfil y contexto, y pruebas específicas.

### Explicación visible

Cada lado afectado muestra el valor **confirmed** y **+ additional qualified contributions**,
o una explicación de fuentes no evaluadas. El delta dice **No full delta** y explica por
qué. Sources & breakdown incluye los residuales responsables de esa clave para A y B,
con sus restricciones y proveedor. La UI usa la guardia existente solo para explicar
el estado: no recalcula importes ni deltas.

Los residuales ranked/dinámicos atribuibles a esa misma clave también aparecen dentro de
su Sources & breakdown. El valor se etiqueta como subtotal confirmado con contribuciones
condicionales fuera del subtotal; cuando el motor permite un delta estático, se etiqueta
**Confirmed subtotal delta**, con ayuda que excluye explícitamente la selección ranked y
la activación dinámica. No se presenta ese delta como comparación del total condicionado.

Los importes 468/468, 165/155 y 127/157 observados por el usuario no se atribuyen a rosters
concretos: la reproducción exacta se descartó expresamente por faltar esas capturas.
El smoke IPC guarda diagnósticos de residuales del catálogo real en su directorio aislado
de `target/desktop-smoke-*` y verifica que Compare/inspect no modifican SQLite.

## Validación terminada

| Capa | Resultado |
| --- | --- |
| Rust workspace, `cargo test --workspace -j 2 -- --test-threads=2` | 1.155 pasados; 29 ignorados; 0 fallos. Incluye application, domain, engine, persistence, Tauri y doc-tests. |
| Formation Comparison engine | 24 pasados, incluidas cinco nuevas regresiones de incompletitud. |
| Frontend completo | 706 pasados en 51 archivos. |
| Regresión frontend tras los últimos cambios de presentación | 58 pasados en siete archivos: Formation, presentación, paginación, quick inspect, Comparison e interacciones y Guided Discovery. |
| Clippy workspace/all-targets con `-D warnings` | Correcto. |
| rustfmt y frontend format | Correctos. |
| Typecheck/Vite build y Tauri debug sin bundle | Correctos. |
| Smoke Windows/WebView2, IPC y SQLite reales | 6 de 6 correctos, incluida Formation y regresión de los comparadores existentes. |

El smoke verifica búsqueda parcial seguida de Next/Previous, una sola distribución Applied,
seis tabs Nature, breakdown sin JSON visible, tamaño acotado del quick inspect y recetas/
SQLite sin modificaciones. Detectó y permitió corregir un conflicto con `nav button` del
menú lateral: imponía ancho completo a los controles del navegador/paginación y dejaba
Next bajo el desplegable. El override queda acotado a Compare. También se descarta una
búsqueda sin seleccionar cuando Previous/Next cambia la stat; el comportamiento del
combobox en el resto de la aplicación conserva su configuración anterior.

Registro: `target/formation-ux-validation.json`. Capturas finales y diagnósticos:
`target/desktop-smoke-hjjuXT`. TEMP/TMP de tests se mantienen dentro del workspace;
se limitó Cargo a dos jobs. Permanecen los avisos de infraestructura de hardlink incremental
en Windows y el aviso de tamaño de bundle de Vite; no hay errores de código de Clippy.

HEAD continúa en `4bd3799`, sin commit ni staging. Se conservan los cambios previos del
working tree. Esta pasada no modifica lógica de engine/application/persistence.
