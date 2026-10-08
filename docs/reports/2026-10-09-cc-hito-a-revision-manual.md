# Hito A: revisión manual segura de mechanical-review

Estado: **revisión manual realizada satisfactoriamente por el usuario; cierre definitivo del Hito A autorizado**. Este informe conserva la evidencia del perfil revisado. El Hito B sigue sin autorización. Véase [cierre](2026-10-09-cc-hito-a-cierre.md).

Después de reconstruir el ejecutable con los ajustes de cierre, el acceso del perfil histórico puede rechazar su nuevo hash. Para probar esa compilación, usa **Revisar-CC-Hito-A.cmd** y prepara un perfil nuevo; no alteres el marcador del perfil histórico para eludir la comprobación.

## Abrir el entorno ya preparado

1. En el Explorador, abre esta carpeta del repositorio:

   ```text
   target\cc-manual-review\20261009-011109-16d8c49c13994f46aae4378f38dd499a
   ```

2. Haz doble clic en **open-review.cmd**. Abre el ejecutable de depuración `src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe` con ese perfil aislado. Reabrirlo no instala nuevamente el paquete ni sustituye tus pruebas dentro del perfil.
3. Puedes conservar abierta tu aplicación habitual. En la aplicación de revisión, selecciona un ninja y abre **Detalles técnicos / Desarrollo**. Comprueba que las rutas de catálogo y datos de usuario contienen `target\cc-manual-review\20261009-011109-16d8c49c13994f46aae4378f38dd499a`. Puede aparecer el prefijo físico de Windows `\\?\`; es normal.
4. Abre **Ninjas**, busca los nombres indicados abajo y revisa sus fichas. Al terminar, cierra únicamente la ventana de revisión. Sus datos permanecen en la carpeta temporal para poder continuar.

No abras el `.exe` directamente: un lanzamiento sin las variables de aislamiento utiliza el perfil habitual. El lanzador se encarga de ellas y no modifica variables de entorno del usuario ni del sistema.

El perfil contiene el paquete completo `unlimited-ninja-intake`, versión `2026.10.08-cc-declarative`: **81 ninjas**, además de Equipment y Accessories. No es el pequeño catálogo de primer inicio.

## Empezar otra revisión desde cero

Haz doble clic en **Revisar-CC-Hito-A.cmd**, en la raíz del repositorio. Espera a que termine la preparación y aparezca la ventana. Cada ejecución crea una carpeta nueva con fecha y GUID dentro de `target\cc-manual-review`; no reemplaza perfiles anteriores. La consola muestra la carpeta y el informe correspondiente.

Alternativa desde PowerShell en la raíz del repositorio:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools\cc-manual-review.ps1
```

Para preparar sin abrir ninguna ventana:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools\cc-manual-review.ps1 -PrepareOnly
```

La preparación verifica el paquete, instala en una SQLite inexistente mediante el pipeline de paquetes y genera el diagnóstico antes de lanzar. Si algo falla, no abre la aplicación. La herramienta rechaza preparar una base existente. El acceso para reabrir solo acepta carpetas de revisión identificadas por su marcador y comprueba el hash del ejecutable; si cambia el binario, prepara otra revisión.

Se aíslan tanto `catalogue.sqlite` y `user-data.sqlite` como WebView2. Las preferencias de idioma, colecciones y builds que crees durante esta revisión pertenecen únicamente al perfil temporal. El procedimiento no consulta ni escribe tu catálogo personal y no instala el paquete sobre un perfil anterior.

Si la herramienta de diagnóstico falta después de limpiar `target`, compílala antes:

```powershell
cargo build -p persistence --example cc_review
```

La variable de aislamiento del catálogo está soportada por **debug builds**. Este procedimiento está preparado para el ejecutable `mechanical-review\debug` indicado; no debe trasladarse a un binario release que ignore esa variable.

## Informe generado desde Rust

Los siguientes archivos están disponibles dentro del perfil preparado:

- [Diagnóstico legible de los siete ninjas](../../target/cc-manual-review/20261009-011109-16d8c49c13994f46aae4378f38dd499a/diagnostic/cc-diagnostic.md).
- [Capacidades completas consultadas, BASE y MAX](../../target/cc-manual-review/20261009-011109-16d8c49c13994f46aae4378f38dd499a/diagnostic/cc-diagnostic.json).
- [Respuestas originales de DiscoveryIndex::explain](../../target/cc-manual-review/20261009-011109-16d8c49c13994f46aae4378f38dd499a/diagnostic/cc-query-responses.json).
- [Verificación del ejecutable por IPC real](../../target/cc-manual-review/20261009-011109-16d8c49c13994f46aae4378f38dd499a/diagnostic/desktop-verification.json).
- `diagnostic/installation.json`: resultado real de instalación del paquete.
- `diagnostic/*.png`: capturas de las siete tablas, con sus columnas de probabilidad y duración abiertas.
- `review-profile.json`: procedencia y hashes del ejecutable, herramienta y paquete.

El diagnóstico carga el paquete generado y valida sus checksums. Consulta una instantánea de la SQLite **en modo de solo lectura**, compara íntegramente su contenido con el paquete y obtiene las aplicaciones mediante `DiscoveryIndex::explain`. Solo admite diferencias de orden de las colecciones de identidades, que el instalador ordena; no omite valores ni reordena las secuencias internas de habilidades. También ejecuta el extractor sobre los 81 ninjas para contar la cobertura global real.

Las respuestas completas pueden proyectar una aplicación varias veces en distintas secciones. El informe elimina únicamente proyecciones idénticas con la misma entidad, efecto y acción. Los dos Charm de Hotaru conservan identidades distintas. Si dos proyecciones de la misma identidad discrepan, la generación falla.

La validación adicional lanza el **ejecutable mechanical-review** en ese perfil y consulta `explain_strategic_profile` por IPC. Las catorce consultas —siete ninjas por BASE y MAX— coinciden con el diagnóstico Rust. Sus rutas de datos se verifican mediante `get_runtime_paths`. La SQLite conserva su hash antes y después tanto del diagnóstico como de la revisión visual automatizada.

## Qué revisar visualmente

En cada ficha:

1. **Vista general**: descripción original, skill, talento, imágenes y tooltips de los estados.
2. **Efectos estructurados**: abre **Columnas** y activa **Probabilidad**, **Duración** y **Condición**. El resto de columnas útiles son efecto, objetivo, disparador y fuente. Usa 50 filas por página para ver también los efectos de habilidad tras los talentos.
3. La columna titulada **Probabilidad** muestra, para estos CC, `Base CC: ... points` o `Direct`. Tras el ajuste de cierre, Hotaru muestra `Direct application · 35% chance of additional attempt per skill use`, o `Aplicación directa · 35% de probabilidad de un intento adicional por uso de la habilidad` en español. Sigue siendo un único proc de 35% por uso, que habilita el segundo intento directo. El nombre de esa columna no convierte la tasa base en una probabilidad final de entrada.
4. Si aparece el selector **Variante**, compara BASE y AW1. Ese selector se refiere a la etapa de despertar; no permite inferir una variante Normal/Special que no esté publicada.
5. Pasa sobre el nombre del estado para revisar su explicación y limpieza. Los tooltips de la descripción por sí solos no prueban que exista una aplicación mecánica; para ello usa las filas de efectos y el diagnóstico.

Esta tabla resume lo **observado** en las consultas y contrastado con el ejecutable, sin contar las filas de modificadores o inmunidades del talento:

| Ninja | Filas CC BASE / MAX | Comprobación práctica |
|---|---:|---|
| Shikamaru Nara | 2 / 2 | Curse Fixation y Wind Bound; base 90, enemigos globales, dos rondas. |
| Baryon Naruto | 3 / 3 | Wind Bound, Imprison y Seal; base 90, globales, dos rondas. Las tres filas son capacidades nominales: la relación entre ellas se comprueba en el diagnóstico. |
| Kamado Nezuko | 3 / 3 | Seal y Freeze globales con base 90; Poisonous Wind DIRECT a un enemigo aleatorio; dos rondas, sin duplicación de las aplicaciones anteriores. |
| Hotaru | 2 / 2 | Dos intentos DIRECT de Charm, un enemigo aleatorio cada uno, dos rondas. Solo el segundo lleva un proc del 35%. |
| Terumi Mei | 3 / 3 | Charm DIRECT aleatorio; Freeze e Imprison con base 90 y objetivo global, aunque el ataque principal golpee al Vanguard. |
| Kurotsuchi | 4 / 4 | Imprison, Freeze, Petrification y Collapse; base 90, globales, dos rondas. Las cuatro filas no implican cuatro estados simultáneos. |
| Daiguren Toshiro | 1 / 1 | Charm global, base 95, dos rondas. Rol Assaulter registrado; no se añade valoración táctica ni ranking. |

MAX resuelve **AW1** en estos siete ninjas. La explicación conserva `stage_origin: BASE`; no son aplicaciones nuevas duplicadas por despertar.

## Qué necesita el diagnóstico

La tabla de efectos no presenta todo el contrato declarativo. Usa el informe para comprobar:

- **AND**: comprobaciones independientes por estado y objetivo; no se asegura que entren ambos estados.
- **Baryon**: Wind Bound independiente y pareja **Imprison OR Seal**.
- **Terumi**: pareja **Freeze OR Imprison**, con alcance global.
- **Kurotsuchi**: dos grupos OR independientes, **Imprison OR Freeze** y **Petrification OR Collapse**. Los pesos de cada alternativa están consultados, no inferidos a partir de las filas.
- **Hotaru**: segundo selector excluye el objetivo elegido por el primer intento, independientemente de que entrara; un único proc de 35% habilita el segundo intento. El JSON devuelve la referencia exacta `exclude_selected_by`.
- Variante Normal/Special confirmada o **PUBLISHED_UNSPECIFIED**: Baryon, Terumi, Kurotsuchi y Toshiro conservan esa última identidad. Shikamaru y Nezuko están registrados como SPECIAL; Hotaru como NORMAL.
- Modalidad canónica, propiedad funcional del estado, política de limpieza, origen de etapa, condiciones, propiedades asociadas al estado y fuentes con certeza documental o confirmación del usuario.
- Incertidumbres explícitas: se muestran los valores UNKNOWN si están presentes. Que un campo opcional esté ausente no permite inventar una mecánica ni un dato de simulación.

Las filas visuales de alternativas no prueban la exclusión mutua ni la independencia entre grupos. El 50% de elección OR tampoco es la probabilidad final de que entre el estado. La revisión no resuelve combates ni calcula velocidad final o counters de una formación concreta.

## Resultados de la preparación y validación

- Cobertura global consultada: **81 ninjas, 89 skills fuente, 51 skills con CC, 93 aplicaciones**; **72 RATE_BASED, 21 DIRECT, 0 UNKNOWN**; **9 grupos OR, 18 identidades CC**.
- Siete ninjas solicitados: **18 aplicaciones nominales**, consultadas en BASE y MAX y contrastadas con el ejecutable por IPC real.
- Revisión visual automatizada: las siete fichas y sus 18 filas CC, con tasas/DIRECT y efectos visibles; capturas guardadas. Esto facilita, pero no sustituye, tu revisión de las mecánicas.
- Tres pruebas de la herramienta: deduplicación sin perder intentos distintos, rechazo de proyecciones contradictorias y comparación que admite solo el orden de identidades. Todas pasan.
- Clippy de la herramienta con `-D warnings`, `cargo fmt --check` y comprobación de sintaxis de la herramienta de escritorio: pasan.
- Se comprueba el rechazo de reapertura de una carpeta ajena al área de revisión; no se lanza ninguna aplicación en ese caso.
- Se comprueba el rechazo de `--prepare` sobre una SQLite existente; su hash permanece idéntico. La reapertura del perfil preparado también pasa la comprobación sin reinstalar.
- El paquete y el código de producto no se han modificado para esta entrega. Solo se han añadido herramientas de revisión y documentación. No hay commit ni Hito B.

Para repetir la comprobación del ejecutable sobre este perfil, cierra primero su ventana de revisión y ejecuta:

```powershell
node tools/cc-review-smoke.mjs "C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool\target\cc-manual-review\20261009-011109-16d8c49c13994f46aae4378f38dd499a"
```

La comprobación utiliza su propio almacenamiento WebView2 temporal, lee el catálogo y cierra solo el proceso que ella misma ha iniciado. No cierres ni modifiques el perfil desde otra ventana durante esa comprobación.

Para regenerar únicamente el diagnóstico de un perfil intacto, sin reinstalar:

```powershell
.\target\debug\examples\cc_review.exe `
  "$PWD\data\intake\package" `
  "$PWD\target\cc-manual-review\20261009-011109-16d8c49c13994f46aae4378f38dd499a\catalogue.sqlite" `
  "$PWD\target\cc-manual-review\20261009-011109-16d8c49c13994f46aae4378f38dd499a\diagnostic"
```

Si editas mecánicas dentro del perfil de revisión, esa comparación puede rechazarlo porque ya difiere del paquete. Conserva el perfil para inspeccionar tus cambios y prepara otro limpio con el lanzador principal. No es necesario instalar nada en tu perfil personal para revisar el Hito A.
