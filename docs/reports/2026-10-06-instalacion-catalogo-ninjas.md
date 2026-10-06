# Instalación del catálogo corregido — 6 de octubre de 2026

**Aplicado al perfil real y aplicación reabierta.** Se instala el paquete ya validado en el commit
`7ae397f5e877d46322994d711e1b55565c1381d8`, sin regenerarlo ni cambiar su semántica.

- Paquete: `2026.10.05-ninja-semantics-2` (`unlimited-ninja-intake`).
- Base física: `C:\Users\Alex\AppData\Local\com.unlimitedninja.catalogue\catalogue.sqlite`.
- Revisión: **7 → 8**.
- Catálogo completo: **81 ninjas, 55 equipos y 49 accesorios**; 1.075 registros de assets.
- Se actualizan los **81 ninjas**. El plan registra 13 altas de vocabulario/relaciones,
  96 actualizaciones totales y **0 conflictos**.

## Compatibilidad con los milestones recientes

Se revisó HEAD `de23340` y el Game Data Manager: actualización conservadora por ID con baseline,
revisión monotónica, metadatos de archivado, copias de seguridad y cachés de Generators.
Se usó la CLI actual `persistence plan-package/apply-package` sobre el paquete completo;
no el driver de seis lotes de importación inicial ni `import`, que reemplaza el catálogo.

Windows redirige las rutas del contexto de Codex a otro catálogo. Se comprobó la ruta física
con las APIs de Windows y se usó el objeto de una ventana existente de Explorer para ejecutar
los helpers ocultos en el contexto nativo del perfil real. La copia redirigida no se actualizó.

El usuario cerró la aplicación y autorizó reabrirla. Tras instalar se abrió desde Explorer;
los handles del proceso `39312` confirmaron que abre las dos bases físicas reales.

## Comprobaciones realizadas

1. Compilación de la CLI actual y verificación de hashes/validación del paquete completo.
2. Copia consistente y de solo lectura del perfil real; ensayo sin conflictos.
3. Ensayo: revisión 7 → 8, estado local conservado y repetición byte a byte sin cambios.
4. Instalación real mediante el mismo plan, con el backup obligatorio previo.
5. Todas las tablas de contenido, assets, relaciones, baseline, estado y revisión del perfil
   actualizado coinciden con el ensayo validado; `PRAGMA integrity_check = ok`.
6. Los dos registros de estado local (archivado/modificación) se conservan exactamente.
7. Repetición real: cero altas, actualizaciones o conflictos; archivo idéntico byte a byte.
8. Tras reabrir, versión/revisión/recuentos correctos y hashes de ambas bases sin cambios.

No se repitió la suite completa de tests ni se desarrollaron nuevas reglas.
Los datos de usuario (incluidas preferencias, builds, formaciones y colecciones) no se modificaron.

## Copia de seguridad e integridad

Backup creado por el mecanismo normal de instalación, visible en las copias del Game Data Manager:

`C:\Users\Alex\AppData\Local\com.unlimitedninja.catalogue\catalogue-before-package-r7-20261006T153153-WEQcE7.sqlite`

- SHA-256 del catálogo instalado: `b27a0623c330b42d07c06bdcd4abfa93aa932c184b2c4b1ed7a38a2c8501a0d8`.
- SHA-256 de datos de usuario, antes/después/reinicio: `8774766ec9b67e331c5b346bba03a3fcc3916ae8671922cc8302f9ddd4240efc`.

Trazas y copias de ensayo: `target/catalogue-deploy-20261006/` (archivos locales ignorados por Git).

## Pendientes preservados

Los **44/50 fragmentos resueltos**, los **6 pendientes** y los hallazgos de **Miko Shion** y
**Hayate&Yugao** mantienen exactamente las decisiones del
[informe de segunda tanda](2026-10-05-segunda-tanda-ninjas.md).
No se infirieron nuevas membresías, género o semánticas. Los originales/source_text del paquete
validado permanecen intactos. Esta instalación no resuelve el TODO de distribución pública.
