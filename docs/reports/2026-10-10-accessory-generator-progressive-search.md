# Búsqueda progresiva del generador de accesorios

Etapa inicial. La continuación añade equipos y navegación provisional en ambos:
[implementación posterior](2026-10-10-generators-progressive-pagination.md).

2026-10-10. Primera mejora de la opción 3 acordada: Accesorios genera por tandas,
muestra lo encontrado, continúa automáticamente y permite cancelar y reanudar
el mismo cálculo. Equipamiento conserva su comportamiento actual para una fase posterior.

La consulta amplia de todos los accesorios, bonificaciones de conjunto, Ataque ≥ 0,
completa con **3.484.629 combinaciones estructurales**. La respuesta parcial documentada
en `docs/31-milestone-9-2-status.md` era de 2.622.560 estructuras.
El nuevo conteo coincide con una comprobación independiente usando el motor anterior
sobre pools físicos separados por el conjunto de la pareja de Fuerza.

## Continuación y resultados

El motor recorre particiones disjuntas según el conjunto de la primera pareja, incluyendo
todas sus etapas en la misma partición. Cada estructura pertenece a una sola partición.
Un hilo cooperativo conserva la pila, las tablas y la instrucción pendiente al agotar una
tanda; continúa desde ahí cuando recibe operaciones. No vuelve a explorar las particiones
resueltas ni reinicia el cálculo al reanudar.

Solo publica las estructuras de particiones completamente examinadas. Sus testigos y
valores de ordenación ya están certificados, aunque la muestra sigue en orden de
descubrimiento. El orden global se calcula al final. La interfaz distingue búsqueda en
curso, cancelada, completa e incompleta, y muestra los bloques completados. Durante la
búsqueda se pueden inspeccionar los perfiles y variantes de la muestra; la navegación
global por páginas espera al orden definitivo.

La sesión fija el catálogo, la consulta, la ordenación y los candidatos originales.
Cancelar conserva el trabajo en memoria durante esa ejecución de la aplicación.
Reanudar usa la misma sesión, incluso tras cambiar de ventana. Una sesión sustituida,
invalidada por un cambio del catálogo o perdida al cerrar la aplicación exige generar
de nuevo: no se reconstruye silenciosamente como una continuación.

## Protección de recursos

La tanda normal concede 100.000 operaciones; el máximo admitido por petición es
2.000.000. Ese límite pausa y permite continuar, sin un techo acumulado de transiciones.
La preparación del solver y la primera página expandida se reutilizan entre tandas.

Las protecciones independientes del tamaño de tanda son 2.000.000 de estados por
partición, 8.000.000 de estructuras retenidas y 2.000.000 de vectores distintos de
ordenación. Son límites lógicos fijos, no una medición de los MB disponibles en el PC.
Si se alcanzan, la búsqueda termina como incompleta y conserva las estructuras
certificadas anteriores. Una respuesta vacía e incompleta nunca demuestra que no haya
soluciones. Un error de cálculo o precisión también conserva las particiones certificadas.

Los vectores de ordenación iguales se comparten para evitar almacenar dieciséis valores
por cada estructura. La expansión individual de perfiles y variantes conserva sus
protecciones anteriores y sus indicadores de conteo incompleto.

## Verificación

- `cargo test --workspace`: pasa, con los benchmarks y pruebas que requieren perfiles
  externos ignorados según su configuración. La prueba adicional de error de recursos
  en la capa de aplicación también pasa.
- `cargo clippy -p engine -p application --all-targets -- -D warnings`: pasa.
- Pruebas nuevas del motor: diferentes tamaños de tanda producen las mismas estructuras,
  perfiles, cantidades de variantes y orden; cancelación y reanudación conservan el trabajo;
  los límites de recursos no certifican respuestas incompletas como completas.
- Pruebas nuevas de aplicación: páginas finales idénticas a la sesión anterior, una sola
  construcción de sesión, sustitución e invalidación, validación previa y estados incompletos.
- Frontend: la revisión general pasa 648 de 650 pruebas; los dos fallos se resuelven en
  la repetición específica de 115 pruebas (un timeout bajo carga y un módulo cargado antes
  de actualizar el aviso de búsqueda incompleta). Todas esas pruebas específicas pasan.
- El benchmark optimizado del catálogo real completa en **12,502 s**, con 1.630 tandas,
  10.013.696 estados y 11.272.464 transiciones. Es tiempo del motor y de la capa de
  aplicación en esta máquina, no un plazo garantizado para la interfaz ni para otros PCs.
- La prueba real en Tauri y WebView2 pasa en debug con perfil aislado y en release con
  el catálogo existente: resultados parciales, cancelar, cambiar de ventana, reanudar,
  completar, siguiente/anterior, perfiles, variantes, conservación del catálogo y cero
  errores JavaScript. La prueba de release comprueba además los controles EN/ES.
  Evidencia: `target/accessory-progressive-ui-7ZCMOS/`.
- La revisión general de escritorio pasa 26 de 29 casos. El caso de colecciones pasa
  después de adaptar las llamadas al protocolo progresivo y comprobar que una continuación
  caducada se rechaza. Los otros dos fallos son previos y ajenos a Accesorios: al abrir una
  base corrupta o un directorio no disponible, la carga inicial de Status Help muestra
  `Status help could not be loaded. [object Object]` en lugar del error esperado.
  Esos componentes no se han modificado en esta mejora.

## Ejecutable habitual

`npm run tauri -- build --no-bundle` compila correctamente el ejecutable optimizado
`target/release/unlimited-ninja-desktop.exe`. El acceso directo existente
`Unlimited Ninja Tool.lnk` sigue apuntando a ese archivo. SHA-256:
`839279dc4093a18a96647d33f729cd1e1a60f6d56857cefbf777938ac3a46d20`.

La prueba puede repetirse con `npm run test:accessory-progressive` después de construir
el ejecutable debug. Para release se requieren `UNLIMITED_NINJA_TEST_EXE` y
`UNLIMITED_NINJA_RELEASE_DATA_DIR`: usa un catálogo existente y omite el importador.
Release ignora la variable de aislamiento exclusiva de debug; el test lo comprueba
antes de lanzar un ejecutable en `target/release`.
