# Hito B — Control en Guided Discovery

Fecha: 2026-10-09. Implementación funcional preparada para revisión manual del usuario.
**Sin commit ni cierre aprobado.** HEAD permanece en el Hito A:
`5442c532700a3c3d359fc352236b6be895eec205`.

## Resultado e integración

Control se incorpora al recorrido existente de Guided Discovery: acceso directo desde la selección
de evaluación, etapas Base/Current/Max, tarjetas, filtros, paginación, Por qué y navegación a Biblioteca.
El motor utiliza las aplicaciones estructuradas y señales del Hito A, sin extraer mecánicas del texto.
DiscoveryIndex conserva su caché, resolución de etapas y consultas anteriores.

La consulta nueva es optativa mediante `DiscoveryRequest.control`; las consultas legacy y los
perfiles Tanking, Damage, Anti-Control, Equipment y Accessories conservan sus evaluadores. Una
consulta mixta exige los perfiles anteriores por sus bandas y Control por su capacidad declarativa.
No se añade una banda numérica artificial para Control.

- **CC Dealer:** dispone de aplicaciones de CC enemigo; un aumento de Control Rate no basta.
- **CC Support:** aporta Control Rate o reduce resistencia enemiga. Los aumentos propios se
  presentan como habilitación propia y mantienen su selector, sin duplicar aplicaciones.
- **Compatibilidad:** se distingue elegibilidad, condiciones, potencial, incompatibilidad y
  aplicaciones exclusivamente DIRECT. Naturaleza, rol, género, exclusiones, eventos y etapas
  se conservan. Un debuff a un objetivo restringido no se convierte en reducción global.
- **Apertura:** rol, Agility/growth y modificadores de Speed se muestran por separado. Solo
  talentos/auras compatibles y disponibles antes de la habilidad se identifican como elegibles.
  Los buffs posteriores no mejoran la iniciativa inicial. Supporter es un indicador favorable;
  Assaulter y Vanguard siguen siendo candidatos.
- **Persistencia y prevención:** limpieza, inmunidad y resistencia específica permanecen distintas.
  Los counters documentados conservan fuente y etapa; no se presupone un rival ni equipo equipado.

El contexto de pareja representa una combinación potencial elegida por el usuario, sin añadirla a
su formación guardada ni atribuir buffs externos como ya activos. Una naturaleza no especificada
no se inventa. Current requiere una etapa guardada inequívoca; ausencia o ambigüedad no se resuelve
arbitrariamente.

## Decisiones de clasificación

El orden inicial es alfabético. Se ofrecen órdenes por **un componente explícito**: intentos globales
no limpiables, cobertura global o indicador de apertura por rol. Los empates se resuelven por
nombre/id de forma determinista. No existe puntuación combinada de tasa, Speed, limpieza y alcance.

Cada contador se refiere a intentos seleccionados por habilidad, no a éxitos ni enemigos controlados.
Un grupo OR aporta una selección; grupos distintos son independientes. Una propiedad se cuenta como
común al OR solamente si todas las ramas la cumplen. No se suman habilidades distintas como si se
ejecutasen simultáneamente. Procs y condiciones se presentan aparte.

Shikamaru y Anko mantienen dos intentos AND independientes. Baryon tiene Wind Bound más una selección
Imprison/Seal; Kurotsuchi tiene dos grupos OR. Hotaru tiene un intento DIRECT y hasta un segundo
condicionado a un único proc del 35% por uso. Nezuko y Terumi conservan DIRECT y RATE_BASED separados.
Daiguren Toshiro conserva Charm global de base 95 y su rol Assaulter; la capacidad mecánica no se
confunde con el indicador de apertura. Las reglas no dependen de nombres de ninjas.

## Cobertura obtenida mediante consultas reales

El diagnóstico lee el paquete generado y consulta DiscoveryIndex. La prueba de escritorio compara
sus respuestas con el IPC Rust de la aplicación real, incluyendo objetivos, aplicaciones y grupos.

| Dato | Base | Max |
|---|---:|---:|
| Ninjas evaluados | 81 | 81 |
| Candidatos con capacidad de Control | 65 | 67 |
| CC Dealers | 47 | 47 |
| Apoyos sin aplicación propia de CC | 18 | 20 |
| Aplicaciones nominales conservadas | 93 | 93 |
| RATE_BASED / DIRECT | 72 / 21 | 72 / 21 |
| Identidades CC / grupos OR | 18 / 9 | 18 / 9 |

Los dealers pueden ser también apoyos; las dos últimas categorías de candidatos no cuentan dos
veces a un mismo ninja. El Hito A conserva 89 entradas fuente, 51 con CC. No se modificaron sus
datos, catálogos, esquema, pipeline ni paquete generado.

## Validación

- Rust completo: `cargo test --workspace -j2 --no-fail-fast`: **1.009 pruebas aprobadas**,
  28 ignoradas existentes, ningún fallo.
- Tras el último ajuste del motor: `cargo test -p application --test control_discovery
  --test cc_capabilities --test strategic_discovery -j2`: **33 aprobadas**, incluida la
  prueba adicional de UNKNOWN legacy; 14 pruebas específicas de Control. Una ignorada existente.
- Frontend completo: `npm test -- --maxWorkers=2 --testTimeout=15000`: **609 aprobadas en 40 archivos**.
  Se amplió el timeout de ejecución porque una prueba existente de Accessory Generator excedía
  cinco segundos; no se modificaron sus aserciones ni la configuración del proyecto.
- Tras compactar el diseño: ControlDiscovery, GuidedDiscovery y MechanicalDiscovery:
  **33 aprobadas en tres archivos**, con el mismo timeout de ejecución.
- Python: **97 aprobadas**; compatibilidad y cobertura del pipeline existente.
- TypeScript/Vite y compilación Tauri DEBUG: correctos. Se conserva el aviso existente de tamaño
  del bundle; no impide compilar o ejecutar.
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `npm run format:check` y `git diff --check`: correctos.
- Escritorio Windows/WebView2 real: ocho casos de referencia, Base/Max contra diagnóstico Rust,
  combinación DIRECT sin mejora ficticia, cambio EN/ES y conservación del hash de SQLite:
  **aprobados**, incluido el ejecutable final con filtros compactos. Captura revisada visualmente.
- Regresión de escritorio: **cuatro recorridos aprobados** (EN/ES, ayuda de estados, Guided Discovery
  anterior y Mechanical Discovery con Current Profiles), usando perfiles nuevos independientes.

Evidencia local de pruebas: `scratchpad/control-b/`. Artefactos DEBUG, diagnósticos, SQLite y
capturas permanecen en `target/` y no están preparados para ningún commit.

## Revisión manual segura

Abrir `Revisar-Control-Hito-B.cmd` desde la raíz. Crea un perfil nuevo, instala el paquete validado
y aísla tanto SQLite como WebView2. El perfil habitual puede conservar su catálogo anterior.
No abrir directamente el EXE para esta revisión. El `open-review.cmd` del perfil permite reabrirlo
sin reinstalar ni sobrescribir; verifica el hash del ejecutable.

1. Guided Discovery → Control → Base o Max. Probar CC Dealers, CC Supports y ambas funciones.
2. Buscar Shikamaru, Anko, Baryon, Nezuko, Terumi, Kurotsuchi, Hotaru y Daiguren Toshiro; abrir Por qué.
3. Abrir «Combinación y filtros de estado»; seleccionar un dealer y una naturaleza cuando corresponda.
   Con Hotaru y Nezuko, comprobar que Control Rate no mejora los intentos DIRECT. Con Shikamaru,
   comparar la compatibilidad de auras por naturaleza y su aumento propio.
4. Comparar los órdenes por componentes, los filtros de estado y las secciones de apertura/counters.
   Comprobar también EN/ES, Biblioteca y los perfiles anteriores.

Ejecutable: `src-tauri/target/control-review/debug/unlimited-ninja-desktop.exe`.
Diagnóstico por perfil: `diagnostic/control/control-diagnostic.md` y JSON con respuestas reales.
Procedimiento y contrato completos: [documento 47](../47-control-guided-discovery.md).

## Límites y continuidad

No se calcula Speed final, probabilidad final de CC, orden de turnos, Fury ni combates. No se conocen
los escalados numéricos adicionales por rol. Un counter documentado es evidencia contextual, no
una protección equipada en un rival hipotético. Una limpieza genérica conserva la compatibilidad
sin confirmar. Los desconocidos legacy, variantes publicadas sin especificar y desempates HP
continúan explícitos; no bloquean la capacidad nominal.

Se conservaron los cambios EN/ES anteriores y los demás archivos ajenos: los 36 diffs previos no
compartidos permanecen idénticos. GuidedDiscovery y los dos documentos de continuidad conservan
sus cambios previos junto con las adiciones de este hito. No se modificó la base personal, no se
creó un commit y el índice de Git permanece vacío. Esperar la revisión manual antes de cerrar.
