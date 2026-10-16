# Unlimited Ninja — Plan maestro de la versión Android

Fecha de creación: **2026-10-11, Europe/Madrid**. Versión del plan: **1**.

**Estado: planificación documentada; implementación Android no iniciada.** Las herramientas locales están instaladas. No se ha generado `src-tauri/gen/android`, compilado un APK ni probado esta aplicación en Android.

Este es el documento padre para organizar, implementar y retomar la versión Android por unidades pequeñas. Complementa [CURRENT-STATE.md](CURRENT-STATE.md), que sigue siendo el punto de entrada general del proyecto. Cada unidad tiene un identificador estable, dependencias y una entrega comprobable. Crear este plan no autoriza ejecutar todas sus fases: una sesión futura debe seguir el alcance que solicite el usuario.

## 1. Objetivo y límites

Ofrecer en Android las capacidades actuales de Unlimited Ninja con una interfaz cómoda para pantalla táctil, funcionamiento local y resultados equivalentes a Windows. Se añade una plataforma al **mismo repositorio**: React/TypeScript, dominio, motor y servicios Rust se comparten; Android incorpora su configuración nativa y los adaptadores necesarios.

Se conserva la separación entre `domain`, `engine` y `application`: `engine` depende de `domain`, y `application` de ambos; los repositorios se implementan en `persistence` y la composición/IPC en `src-tauri`. Las reglas del juego, las bandas mecánicas y los generadores siguen en Rust. Adaptar la presentación móvil no justifica duplicar ese motor ni cambiar sus resultados.

La entrega final comprende Biblioteca, Colecciones, Descubrimiento, constructores y configuraciones guardadas, generadores, gestión de datos, intercambio offline y un APK instalable/actualizable. Habrá entregas intermedias con alcance expresamente indicado; una beta de Biblioteca no equivale a la aplicación completa.

Quedan fuera de este plan: macOS/iOS, cuentas, servidor, sincronización entre dispositivos, funciones nuevas del juego, traducción masiva de contenido, publicación en Google Play y ejecución garantizada de búsquedas mientras Android suspende o termina el proceso. El catálogo se podrá compartir mediante el formato actual; ese intercambio no transporta builds, formaciones, Colecciones o preferencias personales.

No se fijan días de trabajo ni número de conversaciones. El avance se mide por unidades verificadas y evidencia, no por estimaciones de esfuerzo humano.

## 2. Punto de partida comprobado

### 2.1 Código y capacidades actuales

Referencia Git al redactar el plan: `2c049fe` (`docs(guides): preserve bilingual user guide sources and screenshots`). Es una referencia de partida, **no una afirmación de que el árbol de trabajo esté limpio**. Había cambios previos en documentos, `GuidedDiscovery.tsx`, su prueba, un informe y `scratchpad/`; no incorporarlos, revertirlos ni considerarlos trabajo Android automáticamente.

| Capa | Situación | Consecuencia para Android |
| --- | --- | --- |
| Interfaz | React 19, TypeScript, Vite, CSS; EN/ES | Compartir componentes/DTOs; adaptar navegación y composición de pantallas. |
| Núcleo | Rust; crates `domain`, `engine`, `application` | Reutilizar reglas y pruebas. Compilar las dependencias para los destinos Android. |
| Persistencia | `rusqlite` con SQLite incluido; catálogo y datos personales separados | Mantener ambos archivos, migraciones, transacciones y conservación al actualizar. |
| Shell | Tauri 2; `Cargo.lock` fija Tauri 2.11.6; dialog 2.7.0 | Respetar las versiones compatibles; no actualizar dependencias en bloque para arrancar Android. |
| Entrada Rust | `main.rs` llama a `run()` en `lib.rs`; biblioteca solo `rlib` | Falta configurar la biblioteca/punto de entrada móvil y generar el proyecto nativo. |
| Recursos | `resource_dir()`, `exists`, `canonicalize`, `std::fs::read` | Los recursos incluidos en un APK necesitan un adaptador de lectura o materialización local. |
| Selección de archivos | `set_parent`, `into_path`, selector de carpeta | Hay llamadas solo de escritorio y supuestos incompatibles con las URI Android. |
| Interfaz actual | Ventana mínima 900×600, barra lateral, columnas y ayudas flotantes | Los ajustes responsive existentes no acreditan una experiencia de teléfono. |
| Pruebas nativas | Scripts Windows/WebView2 y perfiles aislados | Reutilizar la regresión Windows; crear comprobaciones Android independientes. |

La pantalla activa de Descubrimiento es `DiscoveryEvaluation.tsx`, importada en `App.tsx` con el alias `GuidedDiscovery`: usa `MechanicalDiscovery` para Ninjas y `GearDiscovery` para Equipos/Accesorios. No sustituirla por el componente histórico `GuidedDiscovery.tsx` ni construir una segunda lógica de descubrimiento.

La distribución Windows completa documentada contiene **185 definiciones y 1.075 registros de recursos**, con un ZIP de aproximadamente **1,04 GB**. Son cifras de una distribución concreta, no constantes del producto. La configuración base solo incluye recursos del catálogo de referencia; el paquete completo lo genera `tools/package-windows-trial.ps1`. Añadir Android a Tauri no incluye automáticamente el catálogo completo.

### 2.2 Entorno local instalado

Verificado durante la preparación del 2026-10-11. Revalidar al retomar; estas rutas pertenecen a este ordenador y no deben escribirse en archivos compartidos de compilación.

| Herramienta | Instalación observada |
| --- | --- |
| Android Studio | 2026.2.1.8, instalación en `C:\Program Files\Android\Android Studio` |
| Java para compilaciones | Temurin **21.0.12.1+1 LTS**, `C:\Users\Alex\Android\temurin-21\jdk-21.0.12.1+1` |
| SDK | `C:\Users\Alex\Android\Sdk`; plataformas API 35/36 y Build-Tools 35.0.0/36.0.0 |
| Command-line Tools | 22.0, en `cmdline-tools/latest`; `sdkmanager` ejecutable |
| Platform-Tools | 37.0.1; `adb` ejecutable |
| NDK | 30.0.16248370; `clang` ejecutable |
| Emulador | 37.2.12; imagen API 36, Google APIs, x86_64 |
| Aceleración | WHPX comprobado como instalado y utilizable |
| Rust del proyecto | Toolchain 1.98.1; destinos `aarch64-linux-android`, `armv7-linux-androideabi`, `i686-linux-android`, `x86_64-linux-android` instalados |
| Variables de usuario | `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`; rutas Android añadidas al PATH |

Esto verifica **herramientas**, no la compatibilidad completa entre Gradle/AGP/NDK/Tauri, ni que arranque un dispositivo virtual. La matriz real se comprobará en AND-0.1/AND-0.2. Android Studio trae además su propio Java; para los primeros ensayos usar el Java 21 indicado, sin asumir que su Java más reciente sirve con cualquier Gradle.

No se ha creado un AVD, conectado un teléfono ni compilado esta aplicación. La instalación no es un hito funcional Android.

## 3. Cómo retomar y cómo registrar el avance

### 3.1 Primeros pasos de cada agente

1. Leer este documento, [CURRENT-STATE.md](CURRENT-STATE.md) y [07-development-workflow.md](07-development-workflow.md); después el último informe Android y los ADRs pertinentes.
2. Inspeccionar `git status`, la rama y el historial. Identificar cambios ajenos a la unidad; preservarlos. No cambiar de rama ni limpiar el árbol de forma que pierda trabajo existente.
3. Cruzar el tablero de §4 con el código, los informes y los commits. **La fecha del último commit por sí sola no identifica el siguiente hito Android.** Si hay contradicción, documentarla y resolverla antes de dar algo por terminado.
4. Elegir la primera unidad pendiente cuyas dependencias estén satisfechas, dentro de la instrucción del usuario. Si la anterior está implementada pero necesita revisión, explicar exactamente qué falta; no rehacerla ni declararla aceptada.
5. Confirmar el entorno necesario para esa unidad y fijar su alcance, casos de prueba y límites en un informe breve. Trabajar normalmente en una rama `codex/android-...`, conservando el mismo repositorio y núcleo.
6. Implementar la unidad, verificarla y dejar un punto de continuación concreto. No ampliar a una fase completa por estar el resto enumerado aquí.

Si una unidad resulta demasiado grande, dividirla **antes** de implementarla en IDs hijos, por ejemplo `AND-1.5a`/`AND-1.5b`, con entregas/dependencias propias. Mantener el ID padre y el historial. No renumerar lo ya entregado. Un descubrimiento técnico puede cambiar el orden; registrar la causa y actualizar el tablero.

### 3.2 Estados y cierre

- **PENDIENTE:** no iniciado.
- **EN CURSO:** hay trabajo iniciado; indicar el siguiente paso y las comprobaciones pendientes.
- **IMPLEMENTADO / REVISIÓN PENDIENTE:** código y comprobaciones técnicas terminados; la revisión requerida por el flujo del proyecto sigue pendiente.
- **CERRADO:** criterios cumplidos, evidencia guardada y aceptación registrada cuando corresponda. Un commit o una pantalla que arranca no bastan.
- **BLOQUEADO:** falta un requisito concreto; anotar cuál, qué trabajo se completó y cómo desbloquearlo. No implica que el resto del proyecto esté bloqueado.

Las tareas puramente técnicas se cierran con evidencia técnica; las entregas de experiencia móvil conservan la revisión manual prevista en el proyecto. Nunca atribuir al usuario una aceptación que no ha dado. La fase se cierra cuando se cierran todas sus unidades, no cuando se termina solo la más visible.

### 3.3 Informes y commits recuperables

Cada unidad deja un informe en `docs/reports/YYYY-MM-DD-android-AND-X.Y.md`, actualizado si requiere varias sesiones. Incluir:

```text
Unidad y estado:
Rama / referencia base:
Qué se entregó y qué queda fuera:
Decisiones y contratos afectados:
Validación: comandos, resultado, fecha, APK/build, dispositivo/API/ABI:
Revisión manual: casos, resultado y aceptación o pendiente:
Regresión Windows:
Límites / incidencias:
Commit(s) verificados:
Próxima unidad elegible y primer paso concreto:
```

Guardar resultados extensos, APKs y capturas de prueba en carpetas ignoradas, normalmente `target/android-validation/`; el informe enlaza la evidencia disponible. No publicar datos personales, bases del usuario o claves. Distinguir siempre navegador responsive, emulador y teléfono físico: ninguno acredita por sí solo los otros dos.

Usar commits coherentes y localizables, por ejemplo `feat(android): AND-1.1 adapt ninja library` o `fix(android): AND-0.3 read packaged media`. Una unidad puede tener varios commits; el informe identifica el que completa la implementación y, si es distinto, el cierre. No mezclar cambios desktop ajenos ni usar `git add .` sobre un árbol con trabajo previo.

El commit de un informe no puede contener su propio hash definitivo. Registrar referencias ya existentes y usar el ID/título para localizar el commit recién creado; completar el hash en una actualización posterior. No inventarlo para rellenar el tablero.

Al finalizar, actualizar este tablero y [CURRENT-STATE.md](CURRENT-STATE.md) con un resumen y enlace al informe. [START-HERE-NEXT-SESSION.md](../START-HERE-NEXT-SESSION.md) debe mantener el enlace a esta guía. La gestión de commits sigue las instrucciones del usuario; no simular un checkpoint Git cuando los cambios aún no están comprometidos.

## 4. Tablero maestro

Actualizar **estado, referencia y evidencia** en la misma entrega que cambia el avance. Todos los hitos funcionales están pendientes al crear este documento.

| ID | Entrega | Dependencias | Estado | Referencia / evidencia |
| --- | --- | --- | --- | --- |
| AND-0.0 | Herramientas locales Android | Ninguna | PREPARACIÓN VERIFICADA | §2.2; instalación local, sin APK |
| AND-0.1 | Preflight y contratos de la primera versión | AND-0.0 | PENDIENTE | — |
| AND-0.2 | Proyecto nativo y primer arranque | AND-0.1 | PENDIENTE | — |
| AND-0.3 | Catálogo, imágenes y SQLite en Android | AND-0.2 | PENDIENTE | — |
| AND-0.4 | Navegación y componentes móviles comunes | AND-0.3 | PENDIENTE | — |
| AND-0.5 | Base verificable y procedimiento de prueba | AND-0.4 | PENDIENTE | — |
| AND-1.1 | Biblioteca de Ninjas | AND-0.5 | PENDIENTE | — |
| AND-1.2 | Biblioteca de Equipos | AND-1.1 | PENDIENTE | — |
| AND-1.3 | Biblioteca de Accesorios | AND-1.2 | PENDIENTE | — |
| AND-1.4 | Colecciones | AND-1.3 | PENDIENTE | — |
| AND-1.5 | Descubrimiento de Ninjas | AND-1.4 | PENDIENTE | — |
| AND-1.6 | Descubrimiento de Equipos y Accesorios | AND-1.5 | PENDIENTE | — |
| AND-2.1 | Constructor de Equipos y guardados | AND-1.6 | PENDIENTE | — |
| AND-2.2 | Constructor de Accesorios y guardados | AND-2.1 | PENDIENTE | — |
| AND-2.3 | Constructor de Ninja y Ninjas guardados | AND-2.2 | PENDIENTE | — |
| AND-2.4 | Constructor de Formación y guardados | AND-2.3 | PENDIENTE | — |
| AND-3.1 | Generador de Equipos | AND-2.4 | PENDIENTE | — |
| AND-3.2 | Generador de Accesorios | AND-3.1 | PENDIENTE | — |
| AND-3.3 | Generador de Ninjas y máximos | AND-3.2 | PENDIENTE | — |
| AND-3.4 | Rendimiento y ciclo de vida de búsquedas | AND-3.3 | PENDIENTE | — |
| AND-4.1 | Gestor de datos: lectura, auditoría y borradores | AND-3.4 | PENDIENTE | — |
| AND-4.2 | Edición, estados, imágenes, aplicación y backups | AND-4.1 | PENDIENTE | — |
| AND-4.3 | Importar/exportar `.uncatalogue` | AND-4.2 | PENDIENTE | — |
| AND-4.4 | Catálogo completo y tamaño de distribución | AND-4.3 | PENDIENTE | — |
| AND-4.5 | Guía para IA, evaluador y diagnóstico | AND-4.4 | PENDIENTE | — |
| AND-5.1 | Revisión transversal y actualización con datos | AND-4.5 | PENDIENTE | — |
| AND-5.2 | APK firmado y entrega reproducible | AND-5.1 | PENDIENTE | — |
| AND-5.3 | Prueba de usuario y cierre de la versión | AND-5.2 | PENDIENTE | — |

**Siguiente unidad, cuando se autorice empezar: AND-0.1.** No hay un hito Android de código ya completado que se pueda saltar.

Las dependencias definen el recorrido inicial. Se puede adelantar una unidad independiente si su informe y este tablero justifican el cambio; nunca usar ese adelanto para omitir un requisito de la entrega final.

## 5. Fase 0 — Base técnica y móvil

**Entrega de fase:** la aplicación real arranca con catálogo, imágenes y almacenamiento local; tiene navegación básica utilizable y un procedimiento de prueba repetible. Todavía no se declara completa ninguna pantalla de negocio.

### AND-0.1 — Preflight y contratos de la primera versión

- **Trabajo:** revalidar herramientas/versions y versiones Gradle/AGP/NDK de la plantilla de Tauri instalada. Inventariar llamadas solo de escritorio, rutas/URI, CSP, recursos, permisos y sesiones. Elegir ABIs de prueba/entrega; punto de partida propuesto: arm64 físico y x86_64 emulador. Definir API mínima/objetivo según Tauri, plugins y dispositivos; instalar cuatro destinos Rust no obliga a distribuir los cuatro.
- **Decisiones de salida:** contrato de Atrás/rotación/segundo plano/muerte del proceso; identidad estable del paquete Android; estrategia de catálogo y límites iniciales de memoria/almacenamiento. Registrar decisiones en informe o ADR si son arquitectónicas.
- **Aceptación:** matriz de herramientas y riesgos comprobada, recorrido de prueba acordado y siguiente compilación concreta documentada. Propuesta inicial de distribución: APK con catálogo de referencia y paquete completo offline aparte; no copiar automáticamente el ZIP Windows de 1 GB al APK. Ajustar si las mediciones justifican otra opción.

### AND-0.2 — Proyecto nativo y primer arranque

- **Trabajo:** generar Android mediante la CLI del proyecto, añadir los tipos de biblioteca y `mobile_entry_point` requeridos; conservar el ejecutable Windows. Crear configuración específica Android y adaptar/aislar comandos de escritorio incompatibles. Si un adaptador aún no está implementado, devolver una indisponibilidad explícita y no mostrar una acción rota como funcional.
- **Git:** la regla actual `/src-tauri/gen/` ignora también el futuro proyecto Android. Ajustarla selectivamente para conservar fuentes nativas, Gradle wrapper y configuración reproducible, manteniendo ignorados schemas generados, `build`, `.gradle`, SDK paths locales y secretos. Revisar qué genera la versión usada; no comprometer toda la carpeta por defecto. Comprobar también el acceso al servidor Vite durante `android dev` (`TAURI_DEV_HOST`/conectividad del dispositivo), sin trasladar esa exposición a release.
- **Aceptación:** build DEBUG Android desde Windows, instalación y arranque en AVD; invocación IPC real con respuesta del Rust del proyecto. Build Windows conserva su entrada. Registrar comandos exactos, ABI y herramientas, sin depender de rutas personales versionadas.

### AND-0.3 — Catálogo, imágenes y SQLite

- **Trabajo:** adaptar lectura de recursos empaquetados y catálogo de primer arranque. Elegir lector de assets o copiar recursos necesarios al espacio privado; centralizar esta diferencia en un adaptador. Usar SQLite y backups en almacenamiento privado, no en recursos de solo lectura. Revisar protocolo `catalogue-asset`, `convertFileSrc` y CSP para Android conservando el acceso por AssetId.
- **Datos:** mantener `catalogue.sqlite`/`user-data.sqlite` separados, migraciones, inicialización atómica, fallo claro ante paquete dañado y conservación de un perfil existente. Comprobar una raíz privada escribible para temporales/staging, incluida la llamada actual a `tempfile::tempdir()` de recepción de paquetes, y su limpieza/espacio disponible. No sembrar datos personales reales ni usar el perfil Windows del usuario como perfil de pruebas.
- **Aceptación:** primer arranque con catálogo de referencia, muestra real PNG/JPEG/GIF/WebP y ayuda de estado; escritura personal de prueba, cierre/reapertura y actualización de APK conservan los datos. Recursos faltantes/corruptos fallan de forma controlada; abrir la app no reemplaza un catálogo ya existente. Hay una forma documentada de aprovisionar fixtures completas en un perfil DEBUG aislado antes de AND-4.3.

### AND-0.4 — Navegación y componentes comunes

- **Trabajo:** adaptar `App`, navegación lateral, cabecera, diálogos, drawers, tablas, paginadores, fichas, filtros, ayudas y popovers. Proponer navegación móvil sin duplicar cada pantalla. Diseñar listas → detalle con regreso que conserve filtros, página y selección; acciones y razones de bloqueo accesibles por toque y foco, no dependientes de hover o del atributo `title`. Revisar teclado virtual, scroll, barras del sistema y áreas seguras.
- **Ciclo de vida:** Atrás cierra primero la capa superior y luego vuelve a la vista anterior; no aplica ni descarta una edición silenciosamente. Rotación y cambios de vista no pierden estado por remontaje accidental. Guardados explícitos sobreviven a reinicio; drafts y búsquedas temporales no se presentan como guardados. Si se propone recuperar drafts tras muerte del proceso, fijar un contrato separado en AND-0.1 antes de añadir persistencia automática.
- **Aceptación:** recorrido táctil lista/detalle/modal/Atrás, teclado abierto, retrato/paisaje y background/resume; sin controles esenciales inaccesibles ni desbordamiento horizontal global. Búsquedas no se reinician solo por abrir otra pantalla. EN/ES conserva el idioma elegido. Windows mantiene su navegación y acciones.

### AND-0.5 — Base verificable

- **Trabajo:** establecer perfil/dispositivo aislado, automatización o checklist de humo Android y fixtures estables; distinguir datos temporales del perfil personal. Incluir lanzamiento en frío, IPC, recursos, guardado/reapertura, errores y rotación. Documentar AVD reproducible y cómo ejecutar en arm64 físico cuando esté disponible.
- **Aceptación:** otro agente puede repetir el primer recorrido usando el informe, sin la conversación. Los casos Windows afectados pasan. La base admite una beta limitada de Biblioteca; si solo se probó emulador, el informe lo dice y deja la prueba física pendiente para el cierre final.

## 6. Fase 1 — Biblioteca, Colecciones y Descubrimiento

**Entrega de fase:** explorar contenido, filtrar, consultar sus detalles y ayudas, organizar candidatos y usar el Descubrimiento actual cómodamente en Android. Comprobar con fixtures representativas y con el catálogo completo aprovisionado para pruebas; la distribución completa al usuario se cierra en AND-4.4.

### AND-1.1 — Ninjas

- **Trabajo:** adaptar catálogo/lista y `EntityDetailView`, `PlayerDetail`, `NinjaDetails`, `LibraryFilterBar`/`libraryFilters`; búsqueda, rol/tipo, filtros avanzados, paginación, naturalezas/despertares, talento/habilidad/texto original e imágenes. Reutilizar la consulta Rust; no recalcular filtros en un nuevo motor móvil.
- **Aceptación:** misma consulta produce mismos IDs y valores que Windows con la misma revisión; seleccionar y volver conserva lista/filtros/página. Fichas largas, imágenes ampliadas y ayudas se leen/cierra por toque; filtros se pueden aplicar y quitar con teclado abierto. Carga, vacío, fallo y reintento son utilizables.

### AND-1.2 — Equipos

- **Trabajo:** adaptar lista, detalle de conjunto/pieza, etapas registradas, estadísticas, bonus y filtros semánticos/composición disponibles. Reusar el patrón móvil de Ninjas, respetando la estructura específica de Equipment.
- **Aceptación:** recorrer conjuntos y piezas sin tablas cortadas; se distinguen etapas disponibles y bonus 2/4/6 como actualmente. Filtros, explicación de coincidencia y texto de procedencia conservan la semántica de Windows. No inventar una etapa ausente para rellenar controles.

### AND-1.3 — Accesorios

- **Trabajo:** adaptar biblioteca, ocho piezas, familias/parejas, etapas, bonus de pareja y conjunto completo; detalles y filtros. Mantener diferencias respecto a Equipos en componentes y DTOs compartidos.
- **Aceptación:** detalles y ayudas utilizables por toque; mismos IDs, etapas, valores y coincidencias de la consulta Windows. Se distinguen aportaciones de piezas, parejas y conjunto sin compactaciones que oculten información necesaria.

### AND-1.4 — Colecciones

- **Trabajo:** adaptar `Collections`, `AddToCollection`, selector de colección y gestión de miembros: crear, renombrar, borrar, añadir/quitar y política de etapa. Preservar unicidad de nombres por dominio, referencias faltantes y acciones de conjuntos completos.
- **Aceptación:** CRUD y membresía sobreviven a reapertura; se conserva `ALL_REGISTERED_STAGES` frente a `EXACT_STAGE`, sin mezclar Ninjas/Equipos/Accesorios. Añadir una pieza incorpora su conjunto como actualmente. Las Colecciones no se convierten en inventario de piezas ni guardan builds. Ver [contrato](35-collections-generation-pools.md).

### AND-1.5 — Descubrimiento de Ninjas

- **Trabajo:** adaptar el flujo activo `DiscoveryEvaluation` → `MechanicalDiscovery`, controles, mínimo común, perfiles, contextos, tarjetas, Refine/Why, evidencia de CC/ATK-DEF y apertura en Biblioteca. Leer las entregas recientes de Mechanical Impact y Control antes de tocar su presentación.
- **Aceptación:** mismo contexto/consulta/revisión ofrece mismas coincidencias, bandas, orden y evidencia que Windows. Se puede refinar, leer una explicación larga y volver sin perder la consulta. No recuperar evaluaciones históricas ni introducir mínimos por perfil, scores nuevos o CC overrides.

### AND-1.6 — Descubrimiento de Equipos y Accesorios

- **Trabajo:** adaptar `GearDiscovery` y la navegación unificada entre tipos, leyenda compartida, estados, filtros y detalles. Mantener la evaluación de conjuntos completos en la máxima etapa registrada de la entrega vigente.
- **Aceptación:** cambiar tipo y volver conserva las sesiones previstas; bandas/orden empatan con Windows para fixtures de control. Abrir en Biblioteca lleva a la entidad adecuada. Las columnas grandes pasan a un recorrido móvil sin ocultar evidencia ni rehacer la evaluación.

## 7. Fase 2 — Constructores y configuraciones personales

**Entrega de fase:** construir y guardar Equipos, Accesorios, Ninjas y Formaciones; recargar y editar configuraciones con la evaluación actual. No añadir estadísticas finales o simulación que Windows no calcula.

### AND-2.1 — Equipos y Saved Loadouts

- **Trabajo:** adaptar `EquipmentBuilder`/`EquipmentEditor`, biblioteca de selección, seis slots, etapas, selección/vaciado y desglose; acciones Saved Loadouts: crear, cargar, renombrar, actualizar, duplicar y borrar con sus confirmaciones actuales.
- **Aceptación:** completar seis piezas, cambiar una etapa, consultar bonus/desglose y guardar/reabrir; mismos DTOs de evaluación Windows para el mismo loadout. Cargar aplica una copia; referencias no disponibles conservan sus avisos. Atrás/teclado no producen sustitución o pérdida silenciosa.

### AND-2.2 — Accesorios y Saved Loadouts

- **Trabajo:** adaptar `AccessoryBuilder`/`AccessoryEditor`, ocho slots/familias/parejas, bonus y guardados sobre la base común de AND-2.1.
- **Aceptación:** mismo loadout/evaluación y estado de parejas que Windows; guardar/cargar/actualizar/duplicar/borrar verificados tras reapertura. No confundir un conjunto visualizado con una pareja mecánicamente activa ni omitir una pieza al compactar el diseño.

### AND-2.3 — Ninja y Saved Ninjas

- **Trabajo:** adaptar `NinjaBuilder`, selector, naturaleza/despertar, equipamiento/accesorios, guardados y compatibilidad; reutilizar los editores y Saved Loadouts como puente de copia. Mantener procedencia Ninja/Equipment/Accessory y avisos de efectos no evaluados.
- **Aceptación:** construir, guardar, reabrir y modificar un Ninja con todos sus componentes; naturaleza/despertar y evaluación equivalentes a Windows. Cambiar pestaña no reinicia el draft. Sustituirlo o cargar un guardado respeta la confirmación actual y no modifica el original por enlace.

### AND-2.4 — Formación y Saved Formations

- **Trabajo:** adaptar `FormationBuilder`, selector, añadir/sustituir/quitar/reordenar miembros e inspección; Nueva, Guardar, Guardar como, Cargar, renombrar, duplicar y borrar guardados. Preservar las confirmaciones de cambios pendientes y los flujos existentes de guardar un miembro antes de sustituirlo. Mostrar claramente fuentes y receptores de la evaluación conjunta.
- **Aceptación:** formación de hasta cuatro miembros según el contrato vigente, edición y reapertura correctas; Main mantiene su papel actual informativo. Guardados se cargan por copia, cambios pendientes quedan protegidos y respuestas tardías de otro documento/epoch no sustituyen el actual. Reordenar funciona sin depender exclusivamente de arrastrar y conserva identidades. Resultados/refusals/avisos equivalentes; no añadir posiciones mecánicas o simulación futura.

## 8. Fase 3 — Generadores y rendimiento

**Entrega de fase:** búsquedas exactas y progresivas actuales, con controles móviles, resultados consultables y paso a los constructores/guardados. El rendimiento se mide en dispositivo; no se deduce del PC ni del tamaño del código.

### AND-3.1 — Generador de Equipos

- **Trabajo:** adaptar criterios ALL/ANY, pools All/Colección, composición, scopes, orden, opciones, `StatMaximum`, progreso, cancelación/reanudación, páginas, perfiles/variantes y abrir/guardar resultado. Reusar `generatorSearch`, `CandidateSourceSelect` y la sesión Rust existente.
- **Aceptación:** fixture pequeña completa con IDs/totales/orden/variantes idénticos a Windows; otra acotada que ejercite progreso y cancelación. Máximo calculado sobre el universo/fuente/Colección correcto, sin convertir thresholds en restricciones nuevas; distinguir certificación de valores desconocidos. El pool queda congelado aunque la Colección cambie; una respuesta vieja no sustituye la búsqueda nueva. Abrir aplica la variante visible por copia y respeta el draft del constructor.

### AND-3.2 — Generador de Accesorios

- **Trabajo:** adaptar los controles específicos de fuente/relevancia, parejas, `StatMaximum`, combinaciones, perfiles y variantes; conservar resultados/cache y operaciones actuales.
- **Aceptación:** paridad con fixtures completas y parciales; máximo sobre el universo/fuente/Colección correcto, con certificación/no certificación explícita y la independencia actual respecto a thresholds. No exigir ocho piezas visibles a la vez para usar la pantalla. Perfil/variante seleccionado y guardado coinciden. Totales pendientes, exactos/incompletos y orden se expresan con la honestidad actual, sin convertir caps en «sin resultados».

### AND-3.3 — Generador de Ninjas y máximos

- **Trabajo:** adaptar selector de Ninjas/despertares/naturalezas, contextos, pools de tres dominios, criterios, Maximum/Stat Maximum donde existen, familias/perfiles/concretos, orden y apertura/guardado. No asumir que su sesión tiene exactamente el mismo contrato de expiración que los otros generadores.
- **Aceptación:** máximo y resultados concuerdan con Windows en el universo seleccionado; expiración/invalidación/cancelación visibles y recuperables. La búsqueda no añade candidatos excluidos por Colecciones. Abrir aplica una copia completa al Ninja Builder; la variante visible es la que se guarda.

### AND-3.4 — Coste real y ciclo de vida

- **Trabajo:** medir arranque, lectura de catálogo, carga de imágenes, Discovery, consulta pequeña/media/amplia, memoria máxima, latencia de cancelación y respuesta de otras pantallas; registrar dispositivo, revisión, APK/ABI y condiciones. Ensayar background/resume, rotación y muerte del proceso con búsqueda activa según AND-0.1.
- **Aceptación:** comprobar en arm64 físico antes de declarar aptos los generadores para teléfonos; ningún ANR/crash en los recorridos fijados y ninguna evaluación distinta por plataforma. Mantener el gate de cómputo y el trabajo fuera del lock del catálogo. Si hacen falta límites/caches distintos, justificarlos con medidas y comunicar incompletitud; no introducir heurísticas silenciosas ni prometer trabajo en segundo plano.

Si falta un teléfono físico, conservar pendiente esa validación y el cierre de rendimiento. Se puede adelantar la adaptación del gestor de datos con el mecanismo de §4, dejando el motivo registrado; la falta de dispositivo no obliga a detener documentación, UI o pruebas que sí sean verificables.

## 9. Fase 4 — Gestión de datos e intercambio offline

**Entrega de fase:** capacidad de mantenimiento local equivalente a la versión actual, con selección de documentos/imágenes Android, integridad, backups y actualización del catálogo. Adaptar operaciones externas después de comprobar almacenamiento y datos personales.

### AND-4.1 — Lectura, auditoría y borradores

- **Trabajo:** adaptar `GameDataManager`, `RecordedEntries`, auditoría/diagnósticos, detalles, navegación a Biblioteca, borrador manual/importación JSON pegado o desde archivo, validación, preview y diferencias/impacto. El flujo actual de archivo JSON usa `input type="file"`/`FileReader` en la WebView; comprobarlo en Android, sin asumir que utiliza el selector Rust de imágenes/paquetes. Hacer legibles formularios/tablas extensas sin trasladar detalles técnicos al recorrido normal de juego.
- **Aceptación:** elegir/cancelar un `.json` real, error de lectura, JSON válido/inválido, preservación de campos no editados y texto original, revisión obsoleta y preview equivalentes a Windows. Crear/validar/previsualizar un borrador no cambia el catálogo ni los datos personales. Back conserva o descarta mediante el comportamiento explícito acordado.

### AND-4.2 — Edición, estados, imágenes, aplicación y backups

- **Trabajo:** adaptar selector nativo de imágenes con URI/lectura por streams o copia controlada al staging privado; no usar `into_path()` como acceso universal. Añadir UI móvil para aplicar, archivar/restaurar, borrar contenido permitido, gestionar estados custom/originales/help y recuperar backups. Conservar límites de imagen, firma/hash, revisión esperada e invalidación de caches/sesiones.
- **Aceptación:** elegir/cancelar/descartar imagen, imagen inválida, aplicar/reabrir, edición obsoleta, operaciones permitidas/protegidas y backup/restore en perfil aislado. Reutilizar la validación actual de `StagingArea::stage_bytes` cuando corresponda. Estado e icono conservan identidad y reglas actuales. Doble toque no aplica dos veces; aplicar invalida respuestas/caches/sesiones de la revisión anterior sin borrar criterios o drafts personales. Fallo/interrupción no deja catálogo parcial ni afecta builds/Colecciones. No habilitar borrado de estados originales que está aplazado en Windows.

### AND-4.3 — Intercambio `.uncatalogue`

- **Trabajo:** usar selectores de documento de Android para importar/exportar; adaptar el transporte del formato existente a URI, streams y almacenamiento temporal limitado. Conservar formato, hashes, límites, nombres, comparación, conflictos locales, recibos, confirmación y backup. Preparar una copia privada validada para que el documento externo no cambie entre Preview y Apply. Generar el paquete de exportación íntegro antes de escribirlo al proveedor; documentar cómo se comunica/limpia un destino parcial si este no permite publicación atómica. No solicitar acceso general al almacenamiento para eludir el selector.
- **Aceptación:** exportar Windows → importar Android y viceversa; mismo contenido/AssetIds/media y reglas de conflicto. Ensayar cancelación, paquete dañado, repetido, destino no escribible, espacio insuficiente y archivo grande sin cargarlo entero en memoria. Perfil personal y documento de entrada permanecen íntegros ante fallo; no prometer recuperar un destino de exportación sobrescrito/parcial si el proveedor no lo permite. Temporales privados/cache se limpian tras cancelación/fallo y se recuperan o descartan con criterio tras reinicio. No afirmar que la exportación del catálogo respalda datos personales.

### AND-4.4 — Catálogo completo y distribución de recursos

- **Trabajo:** medir el peso real por tipo/recurso y materialización/caches; implementar la estrategia elegida en AND-0.1. Si se entrega paquete completo separado, documentar importación inicial y funcionamiento posterior offline. Si se empaquetan recursos, cubrir primer arranque/espacio/actualización. No descargar/copiar todo en cada apertura.
- **Aceptación:** catálogo completo actual disponible con sus imágenes y los flujos anteriores probados; recursos ausentes dan aviso comprensible. APK, paquete, espacio privado y memoria medidos/documentados. Si hay miniaturas o recodificación, preservar lectura de imágenes con datos del juego, identidad/hash y originales necesarios; no «optimizar» destruyendo evidencia. Actualizar la app conserva catálogo importado y datos personales.

### AND-4.5 — Guía para IA, evaluador y diagnóstico

- **Trabajo:** adaptar exportación EN/ES de la guía/schema/ejemplos; resolver la ausencia de selector de carpeta móvil, por ejemplo con un archivo comprimido compartible cuyos contenidos mantengan el contrato de la guía. Revisar la vista `Evaluator` y diagnósticos del `App` actual: disponibles/legibles o delimitados claramente si son exclusivamente de desarrollo.
- **Aceptación:** exportación cancelable y utilizable fuera de la app, nombres/idioma correctos, sin sobrescrituras inesperadas. Evaluador conserva alcance y resultados actuales. Inventario de navegación no deja ninguna función existente omitida silenciosamente. Una exclusión funcional requiere documentar y acordar el cambio de alcance.

## 10. Fase 5 — Calidad transversal y entrega

### AND-5.1 — Revisión completa y conservación al actualizar

- **Trabajo:** recorrer EN/ES, tamaño de letra ampliado, foco/lectura accesible, objetivos táctiles, retrato/paisaje, teclado, barras del sistema, offline, errores y navegación entre todas las fases. Revisar exceso de componentes montados/caches y tiempos de arranque. Repetir una actualización sobre perfil Android de prueba con catálogo editado, Colecciones, loadouts, Ninjas y Formaciones.
- **Aceptación:** matriz de §11 completada, sin pérdida de guardados ni sobrescritura del catálogo; bugs que impiden un recorrido esencial resueltos. Suites de núcleo y frontend y comprobaciones Windows afectadas pasan. Diferencias menores/limitaciones quedan explícitas, sin describir la versión como completa si hay funciones esenciales pendientes.

### AND-5.2 — APK firmado y entrega reproducible

- **Trabajo:** generar build release arm64 y formatos/ABIs acordados, con identificador y versionado estables; configurar firma de release fuera de Git. Documentar custodia de la clave, build reproducible, ruta del artefacto, SHA-256, instalación/actualización y catálogo inicial/completo. Automatización local o CI según el alcance autorizado.
- **Aceptación:** APK release firmado instalado en teléfono y actualizado encima de una versión previa firmada con la misma clave; conserva datos. No depende del servidor Vite, una ruta del PC o un perfil DEBUG. Claves/contraseñas/SDK local y datos personales no entran en commits ni distribución. Google Play/AAB no son requisito de esta entrega.

### AND-5.3 — Prueba de usuario y cierre

- **Trabajo:** entregar APK, instrucciones breves en español y checklist de usos; registrar revisión del usuario y correcciones derivadas. Los comentarios de otras personas los comparte el usuario; no contactar ni publicar por iniciativa del agente.
- **Aceptación:** instalación y recorridos esenciales aceptados con evidencia de build/dispositivo; lista de límites y mejoras posteriores separada de errores pendientes de cierre. Tablero, CURRENT-STATE, informes y commits coherentes. Solo entonces marcar la versión Android como entregada.

## 11. Criterios comunes y matriz de comprobación

### 11.1 Para toda unidad funcional

La tarea conserva contratos/semántica del núcleo, no duplica cálculos en React/Kotlin y mantiene EN/ES con fallback actual. Mismo catálogo/revisión y mismos inputs producen el mismo resultado mecánico. Los cambios de presentación pueden variar paginación o composición visible si se documentan, sin alterar candidatos, ranking ni magnitudes.

Android puede trabajar con almacenamiento interno normal para sus propias bases/staging, pero los documentos seleccionados y assets incluidos tienen un acceso distinto. Centralizar esa diferencia; no dispersar condicionales de plataforma por dominio/motor. No añadir permisos, plugins, cambios de schema o persistencia de drafts sin una necesidad de la unidad y un contrato documentado.

Una comprobación por mocks o un navegador a 390 px es evidencia de UI, no de SQLite, diálogos, IPC, lifecycle o rendimiento Android. Las comparaciones mecánicas deben usar fixtures/expected ya existentes o un resultado de referencia verificable, no limitarse a comparar dos ejecuciones del mismo código sin comprobar qué se esperaba.

### 11.2 Matriz mínima acumulativa

| Área | Casos que deben quedar cubiertos | Primer responsable |
| --- | --- | --- |
| Compilación | Windows; Android x86_64 DEBUG; arm64 y release antes de entrega | AND-0.2 / AND-5.2 |
| Arranque/recursos | Perfil limpio/existente, primera carga, errores, formatos de imagen, offline | AND-0.3 |
| Navegación | Atrás modal/detalle/vista, filtros/página, teclado, rotación, background/resume | AND-0.4 y cada pantalla |
| Biblioteca/Discovery | Lista/detalle/filtros; las tres entidades; paridad de bandas/evidencia | AND-1.x |
| Datos personales | CRUD/confirmaciones, reapertura y actualización, referencias faltantes | AND-1.4 / AND-2.x / AND-5.1 |
| Generadores | Consulta completa/parcial, orden/variantes, pool congelado, cancelación/expiración | AND-3.x |
| Rendimiento | Datos de dispositivo, memoria/latencia/ANR; catálogo pequeño y completo | AND-3.4 / AND-4.4 |
| Edición e intercambio | URI reales, cancelación, hashes/conflictos, stale revision, backup/restore | AND-4.x |
| Release | Instalación/actualización real, firma estable, sin Vite ni datos privados | AND-5.2 |
| Idioma/accesibilidad | EN/ES, texto largo/ampliado, foco, toque, scroll y cierre de ayudas | Transversal / AND-5.1 |

Base visual de prueba propuesta: anchos CSS equivalentes a 360, 390 y 430 px, una orientación horizontal y una ventana desktop habitual; ajustar a los dispositivos disponibles. Objetivos táctiles de referencia: 48 dp, y verificar cómo los representa la WebView. Evitar desbordamiento global; una tabla ancha puede desplazarse localmente si encabezados, contexto y acciones siguen accesibles.

El emulador sirve para repetir casos de plataforma; el cierre requiere también teléfono físico arm64, especialmente para memoria, consumo, selector de archivos y APK release. Si no hay uno disponible, registrar la limitación y seguir con las tareas verificables; no fingir la aceptación física.

### 11.3 Comandos y alcance de las pruebas

Antes de ejecutarlos, verificar scripts/versiones/rutas actuales. Las siguientes son referencias del proyecto; **no se han ejecutado para crear este plan**:

```powershell
git status --short
git log --all --oneline --grep="AND-"
rustup target list --installed --toolchain 1.98.1
npm run tauri -- android --help
npm run build
npm test
npm run format:check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

`npm run tauri -- android init`, `android dev` y `android build` pertenecen a la implementación, no a la mera lectura del plan. AND-0.2 deja los comandos exactos probados y configuración del dispositivo; AND-5.2, los de release/firma. No generar ahora un proyecto para «ver qué pasa».

Ejecutar pruebas dirigidas durante una unidad y completar las comprobaciones exigidas por el flujo antes de su cierre. Si cambia solo CSS/UI, no hace falta repetir pruebas costosas de mecánicas en cada edición; si cambia IPC/persistencia/motor, cubrir el contrato afectado y la regresión pertinente. Con cambios compartidos relevantes y antes de release, completar los gates del workspace. No escribir pruebas que solo repitan implementación ni lanzar suites idénticas sin motivo.

Los scripts Windows existentes dependen de WebView2, `.exe`, CDP y aislamiento DEBUG; no son pruebas Android. No lanzar el release Windows sobre el perfil real como prueba improvisada. Un restablecimiento de datos Android para ensayos debe limitarse al paquete/perfil de prueba previamente identificado, sin borrar el perfil personal del usuario.

## 12. Lecturas técnicas y funcionales

| Trabajo | Referencias locales prioritarias |
| --- | --- |
| Arquitectura/flujo | [06-application-architecture.md](06-application-architecture.md), [07-development-workflow.md](07-development-workflow.md), `Cargo.toml`, `src-tauri/src/lib.rs`, `src-tauri/tauri.conf.json` |
| Recursos/archivos | `src-tauri/src/media.rs`, `assets_staging.rs`, `catalogue_exchange.rs`, `game_data.rs`, `frontend/src/api.ts` |
| Biblioteca/estado de vistas | `frontend/src/App.tsx`, `EntityDetailView.tsx`, `libraryFilters.tsx`, `ItemDetailsPopover.tsx`, `StatusHelp.tsx`, `style.css` |
| Colecciones | [35-collections-generation-pools.md](35-collections-generation-pools.md), [38-library-collections-filters.md](38-library-collections-filters.md), [ADR-037](adr/ADR-037-collections-generation-pools.md) |
| Descubrimiento actual | `DiscoveryEvaluation.tsx`, `MechanicalDiscovery.tsx`, `GearDiscovery.tsx`, [46-mechanical-impact-discovery.md](46-mechanical-impact-discovery.md), [47-control-guided-discovery.md](47-control-guided-discovery.md), [conjuntos completos](reports/2026-10-10-guided-discovery-complete-sets.md), [cierre de Control](reports/2026-10-10-control-hito-b-cierre.md) |
| Builders/formaciones | [23-milestone-6-status.md](23-milestone-6-status.md), [34-formation-builder.md](34-formation-builder.md), componentes `*Builder`, `SavedLoadouts`, `SavedNinjaBuilds`, `SavedDialogs` |
| Generadores | [36-sort-results-and-ninja-maximum.md](36-sort-results-and-ninja-maximum.md), [ninja-generator.md](ninja-generator.md), `generatorSearch.tsx`, `src-tauri/src/generators.rs`, `crates/application/src/search_session.rs`, informes recientes enlazados en CURRENT-STATE |
| Gestión de datos | [39](39-game-data-manager-foundations.md), [40](40-game-data-manager-drafts.md), [41](41-game-data-manager-apply.md), informes de estados custom/originales/help del 2026-10-10 |
| Intercambio/distribución | [ADR-047](adr/ADR-047-offline-catalogue-exchange.md), [intercambio y guía](reports/2026-10-10-catalogue-exchange.md), [distribución completa](reports/2026-10-10-full-catalogue-distribution.md), `crates/persistence/src/catalogue_transfer.rs` |

Los documentos históricos describen su hito. Si una entrega posterior cambió el comportamiento, prevalecen código vigente, pruebas y cierre posterior; actualizar este plan si se descubre una discrepancia.

Fuentes oficiales consultadas el 2026-10-11; contrastarlas con las versiones efectivamente usadas:

- [Requisitos Android de Tauri](https://v2.tauri.app/start/prerequisites/): herramientas, variables y destinos de Rust.
- [Preparación de una aplicación existente para móvil](https://v2.tauri.app/start/migrate/from-tauri-1/#preparing-for-mobile): biblioteca y punto de entrada; el proyecto ya usa Tauri 2, no necesita una migración de Tauri 1.
- [Recursos incluidos](https://v2.tauri.app/develop/resources/) y [resolución de `resource_dir`](https://docs.rs/tauri-utils/latest/tauri_utils/platform/fn.resource_dir.html): los recursos Android incluidos se exponen como assets, no como rutas normales de disco.
- [Diálogos de Tauri](https://v2.tauri.app/plugin/dialog/): URI de documentos Android y ausencia de selector de carpeta en el plugin.
- [Firma Android](https://v2.tauri.app/distribute/sign/android/): configuración de la firma de release.

## 13. Registro inicial

| Fecha | Unidad | Cambio | Próximo paso |
| --- | --- | --- | --- |
| 2026-10-11 | AND-0.0 | Entorno local instalado y versiones/ejecutables/targets/WHPX comprobados; sin proyecto Android ni prueba de la app. | Revalidar en AND-0.1. |
| 2026-10-11 | PLAN | Guía maestra creada por petición del usuario; únicamente documentación. | Cuando el usuario pida empezar, abordar AND-0.1. |

Prompt sugerido para una sesión futura:

> Lee `docs/ANDROID-PLAN.md`, `docs/CURRENT-STATE.md`, el último informe Android y los commits identificados por AND-. Revisa el árbol de trabajo, confirma la última unidad realmente cerrada y trabaja en la siguiente unidad elegible. Conserva la versión Windows y los cambios previos. Actualiza la guía y el informe con resultados reales, pendientes y el próximo paso. No marques aceptación manual o pruebas en teléfono que no se hayan realizado.
