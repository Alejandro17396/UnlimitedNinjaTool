# Exportación e importación del catálogo y guía para IA

2026-10-10. Implementado, probado y aceptado para cierre por el usuario. Commit autorizado;
no se solicita publicación online.
Decisión: [ADR-047](../adr/ADR-047-offline-catalogue-exchange.md).

## Uso

Abre el ejecutable habitual `target/release/unlimited-ninja-desktop.exe`, entra en Gestionar datos
del juego / Manage Game Data y selecciona Actualizaciones / Updates.
El ejecutable optimizado se ha recompilado correctamente. Si la aplicación estaba abierta,
ciérrala y vuelve a abrirla desde el acceso habitual para cargar esta versión. Durante el build
se conservó el ejecutable anterior con nombre `unlimited-ninja-desktop.previous-*.exe` dentro
de `target/release`, sin interrumpir su proceso ni modificar sus datos.

- **Exportar catálogo…** abre Guardar como. Genera un archivo `.uncatalogue` con todo el catálogo
  efectivo y sus imágenes. No requiere activar la edición ni cambia el catálogo de origen.
- **Importar actualización…** abre el selector de archivos. Verifica los datos e imágenes y
  muestra los cambios separados por Ninjas, Equipment, Accessories, estados, estadísticas e
  imágenes/asociaciones. Las listas detalladas identifican las entradas.
- **Aplicar actualización** requiere activar la edición y confirmar. Conserva los conflictos
  locales y aplica el resto de cambios compatibles, tras validar el conjunto y tomar backup.
  Los datos personales no se modifican. Todas las vistas refrescan su catálogo.
- Si el paquete ya se aplicó, o no aporta cambios compatibles, Apply queda deshabilitado.
- **Save AI guide… / Guardar guía para IA…** permite elegir una carpeta de destino, sin
  seleccionar una entrada. Con la interfaz en inglés crea `UnlimitedNinja-AI-Guide`, con
  `README.md` en inglés y nombres de archivo en inglés. Con la interfaz en español crea
  `UnlimitedNinja-Guia-IA`, con `LEEME.md` en español y nombres de archivo en español. Si la
  carpeta ya existe, crea una nueva numerada. Ambas incluyen esquema, tres ejemplos reales,
  vocabulario y registro actuales. Los datos JSON no se traducen. Se puede adjuntar el contenido
  a una IA externa y después aportar texto/capturas del contenido que se quiere añadir.

La guía base está en [catalogue-ai-guide/README.md](../catalogue-ai-guide/README.md), con versión
española en [LEEME.md](../catalogue-ai-guide/LEEME.md). Sus ejemplos
son entradas existentes: para crear contenido nuevo hay que cambiar sus IDs y transcribir los
datos propios, siguiendo la guía. Las imágenes se añaden desde el gestor.

## Alcance y límites

Esta tanda exporta el catálogo completo, sin compresión. La comprobación en modo de sólo lectura
de un perfil existente exportó y volvió a leer **185 definiciones / 1075 assets**; el archivo midió
**975492920 bytes**. Las animaciones explican buena parte del tamaño.

No genera el ZIP de distribución de la aplicación, no consulta internet y todavía no exporta
una selección de entradas. No hace falta descomprimir los archivos `.uncatalogue`.
Una versión futura de paquete/contrato no admitida se rechaza; una mecánica nueva que requiera
código seguirá necesitando una versión de aplicación compatible.

La migración de catálogo 005 registra paquetes recibidos y las pruebas de versiones antiguas
se actualizaron conservando su intención. La base de datos de usuario y sus migraciones no cambian.
La conservación por identidad ahora también cubre combat_rules y display_groups.

Se corrigió la resolución de recursos para lanzadores con redirección de AppData: se toma la
carpeta física de la base abierta. No se mueve ni reemplaza el catálogo existente.

## Comprobaciones

- Suite completa de interfaz: **658 pruebas, 45 archivos, todas correctas**.
- Compilación optimizada habitual: `npm run tauri -- build --no-bundle`, correcta.
- Clippy/persistence y desktop con todos los targets: correcto.
- Suite completa de persistence y desktop: correcta; dos pruebas opt-in de copias de perfiles
  se omiten sin sus variables. Rustfmt y formato de los archivos nuevos: correctos.
- Intercambio de Windows/WebView2 entre dos perfiles aislados: autor crea un Ninja con retrato
  y un estado con icono, exporta, guarda guía y cancela un selector; destinatario compara sin
  escribir, conserva su Natsu editado, confirma, recibe y decodifica el icono, conserva la base
  de usuario byte por byte, repite sin cambios, rechaza un paquete dañado y vuelve a abrir.
  Interfaz EN/ES comprobada. Script: `tools/catalogue-exchange-desktop-smoke.mjs`.
- Rust: roundtrip, estabilidad de re-exportación, recursos inmutables, corrupción/truncado,
  exportación fallida sin sobrescritura, no-op, conflictos, revisión obsoleta, backup fallido,
  invalidación de snapshot y guía autocontenida. Un recibo impide volver a aplicar una versión
  anterior después de otra actualización.
- Exportación del catálogo real: base abierta en modo de sólo lectura; salida y extracción
  temporales. El test opt-in recibe `UNLIMITED_NINJA_TRANSFER_SOURCE_DATABASE` y resuelve la
  ruta física para el contexto de Windows. No instala paquetes en ese perfil.

Las pruebas nativas y sus capturas están en `target/catalogue-exchange-desktop-*`, excluidas de Git.
Se preservan los cambios anteriores del workspace; builds y diagnósticos generados no se añaden a Git.

## Ajuste de idioma de la guía

Tras la revisión del usuario, inglés pasa a ser la guía base y la exportación sigue el idioma
de la interfaz. Se aclara que el selector elige una carpeta de destino y no contenido del catálogo.
Verificación del ajuste: cinco pruebas de CatalogueUpdates, prueba Rust de guía autocontenida
para ambos idiomas y prueba nativa completa con exportación EN y ES correctas. Esta última
comprueba también que el vocabulario mantiene los mismos datos al cambiar el idioma.
Evidencia de Windows: `target/catalogue-exchange-desktop-qvoNPb`.
