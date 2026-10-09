# CC definitivo en Mechanical Impact — integración B v6 / B v8

2026-10-09: implementación realizada. **2026-10-10: revisión manual aceptada y Hito B cerrado; commit autorizado.** La corrección posterior del selector común sustituye los mínimos separados descritos en esta entrega histórica; ver [cierre](2026-10-10-control-hito-b-cierre.md). Hito A conserva su commit `5442c532700a3c3d359fc352236b6be895eec205`.

## Cambios realizados

Los cinco perfiles utilizan el mismo recorrido Mechanical Impact. `mechanical_cc_policy.rs` ejecuta en Rust las políticas aprobadas de Application B v6 y Boost B v8 unificado. Reutiliza el lector declarativo del Hito B y las 93 aplicaciones del Hito A. Tauri utiliza el DTO y el evaluador real de aplicación; no ejecuta Python ni contiene una segunda fórmula. Los contratos TypeScript exponen evaluaciones, referencias, contribuciones ponderadas y evidencia contextual.

CC Application conserva Self; CC Boost evalúa otro aliado RATE_BASED real y compatible. Los mínimos son independientes por perfil. Minor está disponible para CC, incluyendo Gekko, Tayuya y Soccer Star. Tanking/Damage/Anti-Control conservan sus mínimos anteriores. Match All/K-of-N y las consultas mixtas conservan requisitos independientes, sin sumar Scores entre perfiles. Layer solo modifica Tanking/Damage; Impact no cambia los ámbitos CC.

Boost utiliza una única población MAX de 34 fuentes. Su banda comparativa no certifica automáticamente un mínimo contextual. CONFIRMED exige un testigo RATE compatible; CONDITIONAL/UNKNOWN requieren la opción explícita de inclusión y no aumentan `fulfillment.met`; NO no demuestra compatibilidad. Roles enemigos Assaulter/Supporter son estructurales; Vanguard, naturaleza/género y activación de eventos conservan sus condiciones.

Los testigos y frontieras se mantienen por naturaleza de origen, habilidad, variante y etapa. Así un testigo conjunto no toma la magnitud de otra naturaleza. AND, OR y el segundo proc de Hotaru conservan su semántica; DIRECT no recibe una tasa ficticia ni un bonus de Control Rate. Los efectos propios y sobre otros aliados de Nezuko permanecen separados.

Por qué muestra Score/banda reales, componentes normalizados, pesos efectivos, magnitudes originales, MAX/población/política, testigo, foco principal/complementos, estados contextuales, condiciones y cercanía a fronteras. Los indicadores de apertura siguen separando rol, growth de Agility, Speed y Agility previos a actuar; no calculan Speed final ni predicen combate.

## Fidelidad matemática

Los pesos y parámetros son los aprobados, sin excepciones por nombre:

| Perfil | Componentes |
|---|---|
| Application B v6 | Persistencia 28 / tasa 24 / intentos 18 / cobertura 15 / iniciativa 10 / duración 2 / complementos 3 |
| Boost B v8 | Magnitud 65 / cobertura 25 / disponibilidad temporal 10 |
| Cobertura interna de Boost | Destinatarios reales compatibles 50 / amplitud lógica 25 / extensión 12,5 / existencia estructural 12,5 |

El fixture de equivalencia guarda las entradas Rust congeladas y los resultados matemáticos aprobados, con SHA-256 de procedencia. Los tests no se limitan a comparar una fórmula con otra: reconstruyen las características desde los descriptores Rust y consultan el paquete generado mediante `DiscoveryIndex`. MAX, BASE y CURRENT con builds exclusivamente en memoria se contrastan contra el mismo oráculo MAX, con tolerancia de `1e-8` para Score/componentes/rango y coincidencia exacta de banda. Las pruebas sintéticas añaden candidatos solamente a poblaciones temporales.

No se modificaron ponderaciones para resolver discrepancias. Las adaptaciones de producción son de representación: NONE con SMALL_POOL para el unbanded existente en cohortes pequeñas, etapa/naturaleza explícitas, procedencia compacta y transporte compartido. No cambian la matemática aprobada.

## Resultados y validación

| Perfil | Resultados | Minor | Moderate | High | Very High | Exceptional |
|---|---:|---:|---:|---:|---:|---:|
| TANKING | 35 | 0 | 10 | 13 | 11 | 1 |
| DAMAGE | 41 | 0 | 26 | 6 | 7 | 2 |
| ANTI_CONTROL | 38 | 0 | 21 | 7 | 10 | 0 |
| CC_APPLICATION | 47 | 15 | 14 | 11 | 5 | 2 |
| CC_BOOST | 34 | 9 | 9 | 16 | 0 | 0 |

Consultas reales Tauri/WebView2, Stage MAX, Role All, Self, Layer sin restricción: mínimo Moderate para perfiles numéricos y Minor para CC; Boost incluye condiciones explícitamente. Los ceros Minor numéricos significan «fuera del filtro», no ausencia en todo el catálogo. Evaluados: 81. Boost: 28 CONFIRMED / 6 CONDITIONAL; el filtro estricto devuelve 28. BASE tiene 30 potenciadores; MAX 34. Ningún CC mantiene calibración pendiente. Se corrigieron también el aviso general antiguo, el rótulo de candidatos de diagnóstico y el resumen de mínimos: cuando hay overrides indica mínimos respectivos por perfil, sin cambiar el contrato numérico anterior.

Full Catalogue/Selected Period se comprobó para enero 2010–diciembre 2024: Application filtra 42 fuentes con referencia completa 47 o seleccionada 42; Boost filtra 25 con referencia completa 34 o seleccionada 25. Las cuatro consultas mantienen la política MAX y el universo real de receptores.

Escritorio: paridad de los 47/34 candidatos, ocho ejemplos de aplicaciones/originales, ocho casos de Boost, nueve familias OR conservadas en Rust, separación DIRECT, campos de mínima por perfil, Layer y navegación EN/ES, ausencia de notice de calibración, cinco perfiles (tres candidatos con ocho requisitos presentes en el contexto de prueba), selectores condicionales y apertura del panel complejo de Nezuko.

La explicación Nezuko conserva 229 contextos y ocupa 3,365,299 bytes (~3,36 MB), frente a 6.000.747 anteriores. Apertura medida del panel: 6.15 s; consulta Why medida por IPC: 7.37 s. Primera consulta CC fría: 30.42 s en DEBUG. La consulta mixta amplia todavía puede superar 30 s en DEBUG: muestra carga sin bloquear los controles; la consulta conjunta Application/Boost final se midió en 30.04 s. No se presenta esta build como una optimización de ejecución release. Se reutilizan informes de apoyo independientes de la naturaleza del emisor y se descartan candidatos que demuestran ausencia del CC propio requerido; tests exigen igualdad exacta con consultas directas y mantienen 115 en Nezuko.

Catálogo aislado antes/después: `eee217679bbaf3bf1db3c4aafb5fdae13b0dcba026132ab3c1474b500f606bd4`. La verificación final ejecuta RPC exhaustivo y UI sobre el mismo ejecutable/perfil. Los pases previos también aprobaron 47/34 y EN/ES. `--ui-only`, disponible para repetir UI, solo admite el checkpoint si coinciden ejecutable y base.


La suite completa de workspace ejecutada durante la integración pasó con **1.028 pruebas Rust y 28 omitidas preexistentes**. Tras las correcciones locales: 27 tests finales de paridad/Mechanical CC/Mechanical Discovery y una prueba independiente del contexto conjunto Nezuko pasan. Tauri: 58 tests pasan; el contrato final además se ejercita mediante RPC en WebView2 real. Frontend final, incluidos los últimos rótulos EN/ES y mínimos: **618 pruebas / 41 archivos**; 20 pruebas focalizadas de filtros/Por qué y 15 tras el último resumen bilingüe pasan. Los últimos ajustes no modifican contratos ni evaluación. Los **50 tests Python** de los oráculos aprobaron las distribuciones, dominancia, sensibilidad, evolución, DIRECT/OR y estabilidad.

Clippy workspace/all-targets con warnings denegados, Rustfmt, Prettier de los archivos afectados, TypeScript, Vite y build Tauri DEBUG se verifican en los logs de esta entrega. La advertencia habitual de tamaño de chunk de Vite no es un error de compilación.

Los primeros smokes confirmaron las bandas y detectaron repetición de evidencia en Why y una consulta mixta demasiado lenta para la expectativa inicial de 30 s. Se reutilizó el informe pareado sin cambiar resultados, se validó el contexto propio de Nezuko y se midió el comportamiento DEBUG. Una expectativa ES histórica de «calibración pendiente» se corrigió en la herramienta de prueba, no en la clasificación. Se añadió un registro opcional compartido para informes, evaluaciones, referencias, aplicaciones y counters idénticos. Un test Rust reconstruye el árbol y exige igualdad exacta; el lector frontend conserva la compatibilidad con respuestas legacy. No se truncaron receptores, estados ni explicaciones.

Los enlaces de DEBUG encontraron límites temporales de disco. Se eliminaron únicamente intermedios de la carpeta nueva y se comprimieron sin cambiar sus bytes las salidas de build/test generadas en esta tarea. No se borraron builds antiguas, cambios de código ni perfiles personales. Las compilaciones fallidas se repitieron tras recuperar espacio; no cuentan como validación aprobada.

## Revisión manual segura

Ejecutar [Revisar-Control-Hito-B.cmd](../../Revisar-Control-Hito-B.cmd). El lanzador llama a `cc-manual-review.ps1 -Milestone B -Adaptive`; crea una carpeta nueva en `target/control-manual-review` e instala allí el paquete. Cada hijo recibe rutas aisladas para catálogo, datos de usuario y WebView2. No cambia variables persistentes, AppData ni el catálogo personal. El ejecutable DEBUG está en `src-tauri/target/control-adaptive-review/debug/unlimited-ninja-desktop.exe`. Abrirlo directamente utiliza el perfil habitual; para esta revisión se utiliza el lanzador.

1. Guided Discovery → Mechanical Impact. Activar CC Application y desactivar Tanking. Revisar el mínimo propio Minor y las bandas. Abrir Por qué en Shikamaru, Baryon, Hotaru, Nezuko y Toshiro; observar AND/OR/procs/DIRECT y el desglose real.
2. Desactivar CC Application y activar solo CC Boost para ver todos los apoyos. Revisar Hinata the Last y los apoyos Minor. Activar «Incluir potenciadores CC condicionados» para Chojuro, Susano/Jigen y las dependencias del rival. Una banda comparativa no convierte esos requisitos en confirmados.
3. Combinar Damage Very High y Application High con Layer Attack/Defense, Stage Max y Match All. Layer evalúa Damage; las puntuaciones CC no cambian por ese selector. Comparar con K-of-N.
4. Revisar Full Catalogue/Selected Period, filtros de rol y EN/ES. Current requiere stages guardados consistentes en este perfil aislado; al principio no tiene builds personales.

Perfil final validado: `target/control-manual-review/20261009-223133-a36f8dd3f1eb42909935f5e26ce2c959`. Reabrir [open-review.cmd](../../target/control-manual-review/20261009-223133-a36f8dd3f1eb42909935f5e26ce2c959/open-review.cmd) usa exactamente esa base aislada y sus preferencias de WebView. También se puede crear otra base vacía con el lanzador principal.

SHA-256 DEBUG: `a06fb458f871c62ee8accdfc6375626adb13f861ac898a5fd45ef4c0b863de9b`. Diagnóstico de resultados reales: `diagnostic/cc-production-results.json`; verificación: `diagnostic/mechanical-cc-desktop-verification.json`; explicación original compacta: `diagnostic/nezuko-why-wire.json`; capturas EN/ES y Nezuko en `diagnostic`. El log de automatización final está en `scratchpad/control-b/cc-integration-desktop-delivery-complete.log`. Los pases anteriores siguen conservados en scratchpad.

```powershell
node tools/mechanical-cc-smoke.mjs target/control-manual-review/20261009-223133-a36f8dd3f1eb42909935f5e26ce2c959
# Repetición de UI solo con el checkpoint RPC del mismo ejecutable y base:
node tools/mechanical-cc-smoke.mjs target/control-manual-review/20261009-223133-a36f8dd3f1eb42909935f5e26ce2c959 --ui-only
```


## Límites conservados

No hay simulación de turnos, tiradas, daño, velocidad final ni probabilidad de éxito. La consulta general no aporta una formación rival conocida ni certifica que un evento de Jigen haya ocurrido; muestra la condición. No se modelan sets enemigos supuestos. Una semántica OR desconocida/heterogénea o una cohorte demasiado pequeña conserva incertidumbre/banda no certificada. La sensibilidad residual de los cinco +25 sigue aceptada, sin histéresis.

Las referencias se reconstruyen con un nuevo índice de catálogo. Full Catalogue y Selected Period seleccionan fuentes MAX según su contrato; los receptores reales de Boost conservan el universo del catálogo y su stage consultado. No se suma Agility a Speed ni se impone una jerarquía universal de funciones CC.

## Estado del workspace

Se preservaron los hashes de los datos del Hito A, Intake, esquemas, dominio y los archivos anteriores EN/ES ajenos. No hay cambios de catálogo ni edición de perfiles personales. HEAD sigue en Hito A y el index permanece vacío. El detalle de archivos de esta iteración está registrado aparte del diff previo; todos los ejecutables, SQLite, perfiles, capturas y logs permanecen bajo target/scratchpad y no están preparados para commit.

Archivos principales: módulo y adaptador CC, integración Mechanical Discovery/contratos TypeScript, tarjetas/Por qué/filtros CC, fixtures y tests de paridad, herramientas de diagnóstico/revisión y documentación de continuidad. **Esperar la prueba manual del usuario antes de hacer commit o cerrar Hito B.**

## Inventario de resultados reales MAX

Las siguientes tablas se generan del resultado Tauri, no del informe experimental. Sus 47/34 Scores y bandas coinciden con los oráculos aprobados dentro de `1e-8`.

### CC Application

| Ninja | Score | Banda | Evidencia del testigo |
|---|---:|---|---|
| Kamado Nezuko | 76.70759693 | EXCEPTIONAL | CONFIRMED |
| Shikamaru Nara | 73.39764538 | EXCEPTIONAL | CONFIRMED |
| Orochimaru from Boruto | 72.00722446 | VERY_HIGH | CONFIRMED |
| Mitarashi Anko | 71.53435523 | VERY_HIGH | CONFIRMED |
| Kimono Kurenai | 70.22519878 | VERY_HIGH | CONFIRMED |
| Indra&Ashura | 68.30222446 | VERY_HIGH | CONFIRMED |
| Baryon Naruto | 67.61740303 | VERY_HIGH | CONFIRMED |
| Miko Shion | 64.87507010 | HIGH | CONFIRMED |
| Naraka Path Pain | 64.73770184 | HIGH | CONFIRMED |
| Pain Animal Path | 63.27062833 | HIGH | CONFIRMED |
| Orochimaru (Akatsuki) | 63.26966476 | HIGH | CONFIRMED |
| Uzumaki Menma | 62.77078718 | HIGH | CONFIRMED |
| Xmas Temari | 62.17466476 | HIGH | CONFIRMED |
| Uchiha Sarada | 62.10878352 | HIGH | CONFIRMED |
| Snow Sakura | 62.04496130 | HIGH | CONFIRMED |
| Terumi Mei | 61.94906970 | HIGH | CONFIRMED |
| Summer Pain | 61.67578718 | HIGH | CONFIRMED |
| Uchiha Hikari | 61.67578718 | HIGH | CONFIRMED |
| Daiguren Toshiro | 61.48370203 | MODERATE | CONFIRMED |
| Hyakki Sasori | 61.31740303 | MODERATE | CONFIRMED |
| Kurotsuchi | 61.18376842 | MODERATE | CONFIRMED |
| Uzumaki Kushina (Summer) | 61.01041936 | MODERATE | CONFIRMED |
| 6th Mizukage Chojuro | 60.03675513 | MODERATE | CONFIRMED |
| Sakon Ukon | 59.63696624 | MODERATE | CONFIRMED |
| Shizuka | 59.30268060 | MODERATE | CONFIRMED |
| Uchiha Mikoto | 59.22975513 | MODERATE | CONFIRMED |
| Hashirama-Madara | 59.21331914 | MODERATE | CONFIRMED |
| Hotaru | 59.11944650 | MODERATE | CONFIRMED |
| Warlord Sakura | 58.18838691 | MODERATE | CONFIRMED |
| 1-Tail Gaara | 58.10127341 | MODERATE | CONFIRMED |
| Sasuke (Taka) | 58.05551578 | MODERATE | CONFIRMED |
| Mitsuki | 57.44787665 | MODERATE | CONFIRMED |
| Christmas Mito | 57.13723630 | MINOR | CONFIRMED |
| Sage Dragon Kabuto | 57.05741820 | MINOR | CONFIRMED |
| Utakata | 56.58245391 | MINOR | CONFIRMED |
| Cursed Tayuya | 56.18338699 | MINOR | CONFIRMED |
| Hyūga Neji | 55.78468544 | MINOR | CONFIRMED |
| Warrior Sakura | 54.78528859 | MINOR | CONFIRMED |
| Uzumaki Boruto | 53.94230070 | MINOR | CONFIRMED |
| Urashiki Ōtsutsuki | 53.83560415 | MINOR | CONFIRMED |
| Hades | 53.40173467 | MINOR | CONFIRMED |
| Kashin Koji | 53.35384058 | MINOR | CONFIRMED |
| Reanimated Hidan | 42.61125205 | MINOR | CONFIRMED |
| Uzumaki Naruko | 33.13726267 | MINOR | CONFIRMED |
| Yugao Uzuki | 32.43243508 | MINOR | CONFIRMED |
| Armored Jiraiya | 30.94175513 | MINOR | CONFIRMED |
| 4-Tail Roshi | 28.94598553 | MINOR | CONFIRMED |

### CC Boost

| Ninja | Score | Banda | Evidencia del testigo |
|---|---:|---|---|
| Hayate&Yugao | 64.30088843 | HIGH | CONFIRMED |
| Hinata the Last | 64.30088843 | HIGH | CONFIRMED |
| Hiruko Sasori | 64.30088843 | HIGH | CONFIRMED |
| Human Path Pain | 64.30088843 | HIGH | CONFIRMED |
| Karin (Guyver) | 64.30088843 | HIGH | CONFIRMED |
| Kawaki | 64.30088843 | HIGH | CONFIRMED |
| Kusanagi Kyo | 64.30088843 | HIGH | CONFIRMED |
| Kyūbi Minato | 64.30088843 | HIGH | CONFIRMED |
| Legend Madara | 64.30088843 | HIGH | CONFIRMED |
| Might Gai (Gate of Death) | 64.30088843 | HIGH | CONFIRMED |
| Naruto (6-tails mode) | 64.30088843 | HIGH | CONFIRMED |
| Pain Animal Path | 64.30088843 | HIGH | CONFIRMED |
| Reanimated Deidara | 64.30088843 | HIGH | CONFIRMED |
| Snow Sakura | 64.30088843 | HIGH | CONFIRMED |
| Tsunade-Sakura (Summer) | 64.30088843 | HIGH | CONFIRMED |
| Ōtsutsuki Isshiki | 64.30088843 | HIGH | CONFIRMED |
| Uzumaki Naruko | 62.15420122 | MODERATE | CONFIRMED |
| 6th Mizukage Chojuro | 60.50624557 | MODERATE | CONDITIONAL |
| Armored Jiraiya | 60.20152471 | MODERATE | CONDITIONAL |
| Otsutsuki Jigen | 52.56271163 | MODERATE | CONDITIONAL |
| 5-tail Han | 50.29240877 | MODERATE | CONFIRMED |
| Kamado Nezuko | 50.29240877 | MODERATE | CONFIRMED |
| Natsu Dragneel | 50.29240877 | MODERATE | CONFIRMED |
| Uzumaki Kushina (Summer) | 50.29240877 | MODERATE | CONFIRMED |
| Warrior Sakura | 50.29240877 | MODERATE | CONFIRMED |
| Uchiha Mikoto | 43.80120393 | MINOR | CONFIRMED |
| Hyakki Sasori | 41.09807335 | MINOR | CONDITIONAL |
| Gekko Hayate | 38.84221064 | MINOR | CONFIRMED |
| Cursed Tayuya | 38.83430186 | MINOR | CONFIRMED |
| Cyber Naruto | 38.77258222 | MINOR | CONFIRMED |
| Christmas Mito | 37.14288744 | MINOR | CONDITIONAL |
| Susano Itachi&Sasuke | 36.34186109 | MINOR | CONDITIONAL |
| Shizuka | 33.40253371 | MINOR | CONFIRMED |
| Hinata (Soccer Star) | 31.23121379 | MINOR | CONFIRMED |

## Archivos de esta iteración

- `Revisar-Control-Hito-B.cmd`
- `crates/application/examples/mechanical_cc_review.rs`
- `crates/application/src/mechanical_cc.rs`
- `crates/application/src/mechanical_cc_policy.rs`
- `crates/application/tests/cc_policy_parity.rs`
- `crates/application/tests/fixtures/cc-policy-oracle.json`
- `crates/application/tests/mechanical_cc.rs`
- `docs/48-mechanical-cc-components.md`
- `docs/reports/2026-10-09-cc-mechanical-impact-integracion-definitiva.md`
- `frontend/src/MechanicalCcEvidence.test.tsx`
- `frontend/src/MechanicalCcEvidence.tsx`
- `tools/generate-cc-policy-oracle.py`
- `tools/mechanical-cc-smoke.mjs`
- `START-HERE-NEXT-SESSION.md`
- `crates/application/src/lib.rs`
- `crates/application/src/mechanical_discovery.rs`
- `crates/application/tests/mechanical_discovery.rs`
- `docs/CURRENT-STATE.md`
- `frontend/src/MechanicalDiscovery.test.tsx`
- `frontend/src/DiscoveryEvaluation.tsx` (solo aviso vigente de integración; cambios anteriores conservados)
- `frontend/src/MechanicalDiscovery.tsx`
- `frontend/src/mechanicalApi.ts`
- `tools/cc-manual-review.ps1`

Inventario separado del workspace anterior mediante huellas iniciales; no equivale a una selección para commit. Logs finales: `cc-integration-filter-presence-final.log`, `cc-integration-nezuko-joint-final.log`, `cc-integration-rust-final.log`, `cc-integration-tauri-final.log`, `cc-integration-frontend-final-labels.log`, `cc-integration-python-oracles.log`, `cc-integration-clippy-delivery.log`, `cc-integration-build-hint-final.log`, `cc-integration-desktop-delivery-complete.log`, `cc-integration-hint-tests.log`, `cc-integration-format-final-complete.log`.
