# Interfaz EN / ES — traducción ampliada y cierre autorizado

## Cierre del 2026-10-10

El usuario autoriza el commit y terminar por ahora. La entrega incluye la primera
capa EN/ES y la ampliación de interfaz: navegación, bibliotecas, fichas, filtros,
constructores, generadores y descubrimiento. Las estadísticas se traducen solo al
presentarlas; las consultas conservan sus identificadores originales. El perfil
TANKING se muestra como **Tanqueo** en ninjas, equipos y accesorios.

También se traducen las tarjetas de descubrimiento de ninjas, los controles y
explicaciones de Afinar y Por qué, y los mensajes conocidos de fuentes, ámbitos,
máximos y aportaciones. Cambiar el idioma conserva resultados, selección y valores
sin repetir consultas. El contenido original del juego y la ayuda de estados
siguen pendientes; no se amplía la traducción del Game Data Manager en esta fase.

Validación: 645 pruebas frontend, TypeScript y formato correctos; dos pruebas
nativas de WebView2 para EN/ES y los detalles de descubrimiento pasan sin consultas
adicionales ni cambios en el catálogo. Compilación release completada; el ejecutable
habitual está actualizado en `target/release/unlimited-ninja-desktop.exe`.

El informe original siguiente documenta la primera entrega y sus limitaciones
históricas; sus instrucciones de no hacer commit quedan sustituidas por este cierre.

## Pendientes actuales y punto de continuación

La implementación de interfaz está cerrada en el commit `32f4c1a`
(`feat(i18n): complete Spanish interface and discovery translations`). El usuario
solicita conservar este registro para retomar las traducciones cuando lo decida;
no se inicia ninguna de las fases pendientes.

| Área | Qué falta traducir | Prioridad y dificultad |
| --- | --- | --- |
| Contenido de ninjas | Descripciones originales de talentos, pasivas, habilidades, ataques normales y despertares; notas editoriales o de interpretación almacenadas en el catálogo. | Próxima fase principal. Más volumen de redacción y revisión que la interfaz; requiere guardar y vincular versiones españolas. |
| Equipamiento y accesorios | Descripciones originales de efectos, bonificaciones de parejas y conjuntos, restricciones y notas del catálogo. | Misma fase de contenido, después de acordar el sistema de traducciones. Trabajo de volumen y coherencia terminológica. |
| Estados y ayuda de estados | Descripciones y explicaciones originales de sus efectos, magnitudes, eliminación, inmunidades y notas de ayuda. | Incluido en el contenido del juego, aplazado expresamente. Revisar la traducción contra la descripción original sin inferir reglas nuevas. |
| Game Data Manager | Traducción adicional de su interfaz y de los textos que permanezcan en inglés. Ya existen recursos de la primera capa, pero no se amplía esta zona ahora. | Aplazado expresamente; no es la prioridad del usuario. |
| Mensajes residuales | Algún diagnóstico no cubierto por la presentación y pequeños ajustes de terminología o plurales que aparezcan al usar ES. | Correcciones puntuales cuando se localicen. No hay una nueva auditoría exhaustiva que certifique ausencia total de inglés. |

Los nombres propios de personajes y los títulos originales no tienen que traducirse
automáticamente. Decidir su tratamiento al iniciar la fase de contenido. Los IDs,
códigos del motor, datos de consultas y valores numéricos se conservan; no forman
parte de una lista de textos que deban sustituirse. Las citas originales y los
diagnósticos desconocidos siguen mostrando el texto disponible. Los formatos y
términos compartidos de `i18n/preserved.ts` tampoco equivalen a contenido pendiente.

Orden sugerido para retomar:

1. Inventariar los campos de contenido y acordar cómo guardar traducciones ligadas
   a cada entidad y a su texto original. Mantener inglés como respaldo si falta ES;
   no sobrescribir el texto canónico ni alterar mecánicas.
2. Traducir una ficha de ninja completa como muestra, validar sus descripciones en
   biblioteca, constructor, generador y descubrimiento, y comprobar el cambio EN/ES.
3. Ampliar a ninjas y a las bonificaciones de equipamiento y accesorios, con un
   glosario común y revisión de condiciones, destinatarios y magnitudes.
4. Traducir estados y su ayuda; abordar el Game Data Manager solo si el usuario
   decide incluirlo. Corregir los mensajes residuales que se identifiquen.

Las tablas de pendientes de la entrega original que aparecen más abajo son
históricas. Las estadísticas de filtros, los controles del generador de ninjas,
las tarjetas de descubrimiento, Afinar, Por qué y los mensajes conocidos de
fuentes, ámbitos, máximos y aportaciones ya están cubiertos por `32f4c1a`.

## Entrega original del 2026-10-08

Implementación autorizada por el usuario el 2026-10-08. Se traduce lo que ya estaba
centralizado en los recursos de presentación y los componentes compartidos. No se
completa cada pantalla. El siguiente paso es que el usuario pruebe la aplicación y
anote los textos pendientes. No hay commit de esta entrega ni cierre de la revisión.

## Punto de partida

- Repositorio: `C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool`.
- Rama: `feat/milestone-1-rust-core`.
- HEAD, que sigue siendo el último commit:
  `f1cfc2c9b47ad35743a43e791bd65521039d95ee`.
- Título: `feat(strategy): add selectable ATK/DEF reference calibration`.
- Fecha del commit: 2026-10-08 06:26:52 Europe/Madrid.
- El árbol estaba limpio antes de empezar esta implementación.

## Qué se ha implementado

La barra superior tiene botones **EN** y **ES**, con indicación del idioma activo.
La aplicación sigue arrancando en inglés cuando todavía no hay una preferencia.
El idioma elegido se guarda en el almacenamiento local del WebView, con la clave
`unlimited-ninja.ui-language`. Se restaura al volver a abrir la aplicación. No forma
parte del catálogo, de una configuración guardada ni de una petición al motor.

El cambio actualiza la presentación sin reiniciar React, cambiar de pantalla,
vaciar borradores, volver a buscar o recalcular resultados. Se conservan consultas,
filtros, piezas y etapas, criterios, resultados, pestañas, paginación y controles
de tablas. Las búsquedas en curso terminan normalmente y muestran su respuesta en
el idioma seleccionado.

Los avisos y errores que ya estaban en pantalla guardan una función de presentación
en lugar de una traducción congelada. Así cambia su prefijo de interfaz sin repetir
la operación ni traducir el diagnóstico recibido del backend. Los encabezados de
tablas y filtros que antes se construían una sola vez se resuelven al presentar.
El registro de aportaciones conserva sus valores ingleses de ordenación y traduce
solo su representación, para mantener el orden previo.

Se han añadido **1.418 recursos españoles**. Los **57 restantes** de las 1.475 claves
existentes se conservan expresamente en inglés o son formatos sin palabras que
traducir. La lista está en `frontend/src/i18n/preserved.ts`; una prueba verifica que
no haya claves sin clasificar, claves desconocidas ni parámetros `{nombre}` perdidos.
Si una futura clave todavía no tiene traducción española, se muestra el inglés.

| Grupo de recursos españoles | Claves | Alcance de presentación |
| --- | ---: | --- |
| General y controles compartidos | 301 | Navegación, biblioteca, tablas, medios, constructores, filtros, orden y máximos |
| Ninjas y configuraciones guardadas | 222 | Selectores, vistas de resultados, diálogos, acciones y avisos |
| Generadores | 148 | Candidatos, criterios, composición, búsqueda, páginas, perfiles y variantes |
| Filtros de bibliotecas | 54 | Búsqueda avanzada, explicaciones y filtros activos |
| Colecciones | 100 | Controles, edición y origen de candidatos |
| Formación | 103 | Constructor, miembros, resultados y documentos guardados |
| Descubrimiento con recursos existentes | 157 | Current Profiles y ayuda ya centralizada |
| Gestión de datos del juego | 333 | Auditoría, formularios, borradores, imágenes, validación y diálogos |

Los diccionarios ingleses existentes no se han editado. Los identificadores y valores
del motor tampoco. No se han cambiado Rust, contratos IPC, cálculos, SQL, paquetes
de catálogo, imágenes ni contenido del juego.

En español siguen apareciendo, por ejemplo, **Agility**, **Attack**, **CC Resistance**,
**Force**, **Chakra**, los nombres de piezas y ranuras, los nombres de Ninja, talentos
y habilidades, y sus descripciones originales. Un recurso como «Buscar máximo de
{stat}» traduce la instrucción y conserva el valor inglés de `{stat}`.

## Comprobaciones realizadas

- TypeScript sin errores y formato Prettier correcto; `git diff --check` correcto.
- Suite completa de frontend: **588 pruebas, 37 archivos, todas correctas**.
- Después se añadieron los casos de búsqueda en curso y tabla ordenada, y se verificó
  la versión final de los dos módulos afectados: **103 pruebas correctas**, incluidos
  ambos casos. En total se han cubierto **590 casos distintos**.
- Compilación frontend de producción y compilación Tauri DEBUG completas. Vite
  muestra el aviso de tamaño del paquete JavaScript; no impide la compilación.
- **Cinco pruebas de escritorio real correctas**, con Windows WebView2, IPC real y
  perfiles SQLite aislados:
  1. EN / ES conserva consultas, tabla, configuración R1, resultados de generador,
     descripciones del juego y número de peticiones. La preferencia sobrevive a
     recargar y a cerrar y abrir el proceso. Sin errores de JavaScript ni cambios
     en los bytes del catálogo de prueba.
  2. Paginación y búsqueda de los tres catálogos: una página 2 con seis entradas
     conserva sus entradas al pasar a ES y volver a EN.
  3. Constructor manual de equipamiento: progresión mezclada y evaluaciones existentes.
  4. Máximo de una estadística: ámbito actual y apertura de la configuración testigo.
  5. Mechanical discovery: comportamiento del último commit y Current Profiles conservados.
- Se revisaron las capturas de biblioteca, constructor y generador en español,
  incluidas las dimensiones 1280 × 850 y 900 × 600. El selector sigue visible.
- Rust no se modificó: no se ha repetido su suite de 980 pruebas del checkpoint
  anterior. La compilación nativa y las regresiones reales anteriores sí se ejecutaron.

Evidencias locales de escritorio:

- `target/desktop-smoke-AcwK3f`: EN / ES, persistencia y capturas de revisión.
- `target/desktop-smoke-ndkpOX`: regresiones de máximos y constructor.
- `target/desktop-smoke-gEMgMO`: paginación EN / ES y regresión mecánica.

## Ejecutable para probar

Usar el mismo ejecutable de revisión establecido:

`C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool\src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe`

Recompilado el **2026-10-08 a las 06:55:34 Europe/Madrid**. Para comprobar la entrega,
cerrar una instancia anterior si estaba abierta y ejecutar este archivo actualizado.

1. En EN, comprobar que los textos anteriores siguen igual.
2. Pulsar ES en la esquina superior derecha. Navegar por bibliotecas, filtros,
   constructores, generadores, colecciones y gestión de datos.
3. Mantener una búsqueda, una configuración o resultados abiertos; alternar EN / ES
   y comprobar que permanecen. Revisar las etiquetas de filtros, criterios, orden,
   máximos, paginación, tablas, instrucciones y acciones.
4. Confirmar que los nombres, estadísticas y descripciones originales siguen en inglés.
5. Cerrar y volver a abrir: debe conservar el idioma elegido.

## Textos que quedan pendientes

Que una pantalla conserve algunas frases inglesas en ES es compatible con esta primera
capa. Conviene distinguir una estadística del juego que debe permanecer en inglés de
una instrucción de interfaz que todavía no estaba preparada para traducirse.

| Zona | Pendiente para otra pasada |
| --- | --- |
| Mechanical Impact | La mayor parte de instrucciones, bandas, controles y explicaciones de `MechanicalDiscovery.tsx` y `MechanicalImpact.tsx` está escrita directamente en los componentes. |
| Selector de evaluación | `DiscoveryEvaluation.tsx` conserva sus etiquetas y explicaciones directas de Mechanical Impact / Current Profiles. |
| Generador de Ninja | Parte de encabezados, instrucciones y controles en `NinjaGenerator.tsx` sigue directa en inglés; sus componentes compartidos sí traducen sus recursos. |
| Piezas concretas y vistas previas | Textos directos de `NinjaConcretePieces.tsx` y, por ejemplo, «Original source» de `ItemDetailsPopover.tsx`. |
| Presentación recibida de Rust | Etiquetas como Talent / Skill, etapas, origen y ámbito, motivos mecánicos y explicaciones que llegan como texto del backend. No se traducen mediante sustitución de palabras. |
| Notas y ayuda de estadísticas | Notas editoriales / de interpretación del catálogo y cuerpo de la ayuda de estados. Sus encabezados preparados pueden estar en español, pero el contenido almacenado sigue en inglés. |
| Ajustes de redacción | Revisar terminología y plurales según el uso real. Algunos selectores estrechos conservan el ancho existente y pueden abreviar visualmente las opciones largas. |

Para continuar, anotar **pantalla → acción → texto observado → texto deseado**, indicando
si aparece con ES o EN. No iniciar automáticamente la traducción de estas zonas ni
un cambio del motor. Esta entrega queda pendiente de la revisión del usuario.
