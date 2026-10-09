# Mechanical Impact: corrección del mínimo original

2026-10-09: corrección limitada de interfaz/filtrado. 2026-10-10: revisión manual aceptada y cierre autorizado; ver [cierre del Hito B](2026-10-10-control-hito-b-cierre.md).

## Causa y solución

Activar CC añadía `profile_minimums[perfil] = MINOR`; ese override anulaba el mínimo visible Moderate/High/Very High. Se elimina «Minimums by profile», la asignación automática y el mapa en el estado de interfaz. Tanto discovery como Why reciben el mismo `min_band`, sin overrides. Cambiar de perfil mantiene ese mínimo visible.

Minor+ se incorpora al selector original para los cinco perfiles. Rust acepta Minor común también en consultas numéricas/mixtas; los otros mínimos y sus resultados no cambian. El campo de overrides explícitos se conserva solamente como compatibilidad del API anterior: la interfaz no lo genera.

`MechanicalBand` extrae el badge original y su etiqueta; Tanking/Damage/Anti-Control y CC utilizan exactamente las clases originales `gd-band-*`. No se modifica CSS, leyenda, Current Profiles ni las políticas B v6/B v8. Las tarjetas y Why leen la banda real. Impact mantiene los botones originales operativos; CC conserva sus ámbitos efectivos propios/otros aliados. Layer conserva su contrato previo. Match y el orden reutilizan Rust.

## Validación focalizada

- Frontend: 20 pruebas pasan (mínimo común, cambio de perfiles, requests sin overrides, Why y badges).
- Rust: una prueba del paquete real pasa, con 32/18/7 aplicadores para Moderate/High/Very High; los siete son 2 Exceptional + 5 Very High. Boost Very High = 0; Application Minor = 47; Tanking Self Very High = 12. Consultas mixtas demuestran requisitos comunes y testigos coherentes; K=1 conserva la semántica existente.
- Clippy de application/lib, formato limitado a archivos modificados, TypeScript/Vite y enlace DEBUG.
- No se repiten las auditorías matemáticas ni las suites masivas. Los hashes de políticas, adaptador, fixture de paridad, datos y archivos ajenos se comprueban contra el inicio de esta corrección.

Validación final WebView2 EN/ES completada el 2026-10-10: `ok=true`. Impact Any, MAX y Full Catalogue: Tanking Very High devuelve 12; Application 32/18/7/47; Boost Very High 0. Damage + Application Very High, Match All: 0 candidatos (ninguno). K=1: 16 candidatos, todos con ambas capacidades presentes. Tarjetas y Why tienen los mismos colores computados que la leyenda. El catálogo conserva su hash; el proceso anterior del usuario sigue abierto.

## Build y revisión segura

La compilación enlazó la nueva salida DEBUG. La promoción automática al ejecutable anterior falló porque el usuario lo tenía abierto. Se conserva su proceso y se copia la salida recién enlazada, byte a byte, a `src-tauri/target/control-common-minimum-review/debug/unlimited-ninja-desktop.exe`, con sus assets. No se presenta la promoción fallida como una build aprobada: la salida entregada se valida en WebView2 real.

SHA-256 del ejecutable entregado: `8eacedaa0c50d0806bdc847ef95199cf89fd32a01801b3ba1d51ee90ff285464`.

Ejecutar `Revisar-Control-Hito-B.cmd`: utiliza `-CommonMinimum` y prepara una base nueva aislada. No iniciar el exe directamente ni continuar la prueba en la ventana anterior. Perfil preparado: `target/control-manual-review/20261009-235246-fd5941154d064a0c8b3e65a78fd4f484`; su `open-review.cmd` reabre esta versión aislada sin regenerar datos. La base habitual y las modificaciones personales no se tocan.

1. En Mechanical Impact, seleccionar CC Application y quitar Tanking. Cambiar el selector original entre Moderate+, High+ y Very High+: 32, 18, 7.
2. Seleccionar solo CC Boost, Very High+: 0. Minor+ permite descubrir los apoyos menores, con condiciones explícitas cuando corresponda.
3. Seleccionar Damage y CC Application, Very High+, Match All. Solo testigos que cumplen ambos requisitos; K-of-N relaja cuántos llegan al mínimo, igual que antes.
4. Comparar badges y Why con la leyenda original; comprobar que cambiar de perfil no cambia el mínimo seleccionado.

Herramienta focalizada: `node tools/mechanical-minimum-smoke.mjs <perfil>`. Registra recuentos reales, intersección coherente, K=1, colores computados contra la leyenda, EN/ES y hash de la base. Los requests sin overrides se verifican con las pruebas frontend. El primer pase ya aprobó todos los flujos pero falló al intentar interceptar el IPC nativo; se retira esa instrumentación del script, sin cambios en la aplicación. Evidencia en `diagnostic/common-minimum-verification.json` del perfil; logs bajo `scratchpad/control-common-minimum`.

## Archivos de esta corrección

- `frontend/src/MechanicalDiscovery.tsx`: mínimo común, retirada del control separado y badges originales compartidos.
- `frontend/src/MechanicalCcEvidence.tsx`: banda real con el badge común.
- `frontend/src/MechanicalBand.tsx`: extracción del formato original sin CSS adicional.
- `crates/application/src/mechanical_discovery.rs`: admisión de Minor como mínimo común; ninguna fórmula modificada.
- Dos tests frontend y `crates/application/tests/mechanical_cc.rs`: regresiones focalizadas.
- `tools/mechanical-minimum-smoke.mjs`: revisión focalizada real.
- `tools/mechanical-cc-smoke.mjs`: sustituye únicamente aserciones obsoletas de interfaz del diagnóstico anterior.
- `tools/cc-manual-review.ps1` y `Revisar-Control-Hito-B.cmd`: nueva ruta de build/perfil.
- Este informe, contrato técnico y documentos de continuidad.

Working tree previo conservado; index vacío. No commit ni cierre definitivo del Hito B.
