# Equipos por tandas y navegación provisional en ambos generadores

2026-10-10. Continuación de la primera mejora de accesorios, autorizada por el usuario:
equipos también calcula por tandas y ambos permiten recorrer resultados mientras buscan.

## Comportamiento

Las páginas provisionales usan el orden de descubrimiento. Cada estructura publicada
está completamente examinada: incluye todas las etapas y posiciones que pertenecen a
ella. Las tandas siguientes añaden estructuras al final, sin mover las anteriores.
Una última página todavía incompleta puede crecer; la página visible se actualiza cuando
recibe nuevas entradas. Solo se pueden solicitar páginas que ya existen.

La navegación tiene su propio estado de carga, independiente del cálculo de fondo.
Recibir una tanda o cancelar conserva la página visible. Se puede navegar también con
la búsqueda cancelada y reanudar el mismo cálculo. Al completar, el orden definitivo
sustituye el provisional, se invalidan las páginas almacenadas y la vista vuelve a la
página 1 con un aviso. Se descartan respuestas tardías de páginas del orden anterior.

Los dos generadores comparten controlador y presentación de progreso, cancelación y
reanudación en EN/ES. Una continuación caducada exige generar de nuevo; Reintentar
en equipos usa la consulta y el pool congelado originales.

## Motor de equipos

Equipos conserva una partición por estructura canónica: conjuntos y número de piezas
de cada uno, con todas las etapas y asignaciones de ranuras dentro de ella. Las
selecciones de conjuntos se enumeran sin materializar todas las estructuras posibles.
Las composiciones normalizadas se recorren una sola vez, evitando duplicados.

El hilo cooperativo conserva la pila y las tablas entre tandas y al cancelar. Comparte
la compuerta de cálculo existente por tanda. La búsqueda mantiene los candidatos, el
catálogo, los criterios y la ordenación que tenía al empezar.

Se conservan las protecciones lógicas independientes de la tanda: 2.000.000 de estados
por partición, 8.000.000 de estructuras retenidas y 2.000.000 de vectores de ordenación.
Una protección alcanzada termina como INCOMPLETE y mantiene los resultados certificados;
la interfaz nunca presenta esa respuesta como una búsqueda completa. El tamaño habitual
de tanda sigue siendo 100.000 operaciones, con máximo de 2.000.000 por petición.

## Validación

- `cargo test --workspace`: suite completa y doc-tests pasados.
  `cargo clippy -p engine -p application --all-targets -- -D warnings`,
  `cargo fmt --all --check`, formato del frontend y compilación release también pasan.
- Comparación del motor de equipos con el solver anterior: estructuras, perfiles,
  representantes, cantidades de variantes, criterios ALL/ANY, consultas sin resultados,
  composiciones duplicadas y orden personalizado. Dos tamaños de tanda hacen el mismo
  trabajo y devuelven la misma respuesta final.
- Sesiones de ambos generadores: páginas provisionales estables, cancelar/reanudar,
  validación de consultas, sustitución y caducidad, límite de recursos y páginas finales.
- Frontend: navegación simultánea con tandas, crecimiento de la última página,
  navegación durante cancelación y rechazo de una página provisional tardía tras ordenar.
- Suite completa final del frontend: 653 pruebas pasadas en 44 archivos con
  `npm test -- --maxWorkers=2`. La ejecución anterior tuvo un timeout de 5 s en una
  prueba larga de variantes durante las compilaciones; la repetición completa pasa.
  Reintentar una continuación caducada de equipos vuelve a generar sobre el pool original.
- WebView2 con la versión release y catálogo existente, sin importación: ambos pasan
  por página 2 mientras buscan, mantienen su contenido al cancelar, navegan pausados,
  reanudan, completan y vuelven a página 1. Controles verificados en EN/ES, sin errores JS
  y con catálogo SQLite byte a byte idéntico. Accesorios: 3.484.629 estructuras con
  bonificaciones de conjunto y Ataque >= 0; equipos: 20.529 con Ataque >= 0 y
  composiciones estándar. Ambos flujos completos tardaron 48,6 s, incluyendo arranque,
  cancelación, navegación y capturas; no es una medida aislada del motor.
- Integración de escritorio con perfiles aislados: equipos y accesorios conservan sus
  perfiles, variantes, apertura en constructores y guardado; colecciones mantienen
  el universo congelado tras edición/borrado y rechazan continuaciones caducadas.

Evidencia de la prueba amplia inicial: `target/accessory-progressive-ui-kJM1nC`.
La repetición con el ejecutable `-es.exe` final también pasa, en 41,9 s:
`target/accessory-progressive-ui-R0HvLx`.
Prueba reproducible: `npm run test:generators-progressive`; en debug aísla el perfil.
Para release exige ejecutable y ruta de datos existentes explícitos y omite el importador.

## Entrega

Se han reconstruido el ejecutable release habitual y su copia `unlimited-ninja-desktop-es.exe`.
Ambos tienen SHA-256 `b68b0e62e9922a18759728722959ff0039bb654d7f9db34a4bf3cb345cbfd364`.
La copia anterior de ES se conserva en `target/release/unlimited-ninja-desktop-es-before-progressive.exe`.
El acceso directo existente sigue apuntando a `target/release/unlimited-ninja-desktop.exe`.
No se modifican los cambios previos de Guided Discovery ni los documentos generales
de estado. El error previo de carga de Status help queda fuera de esta mejora.
