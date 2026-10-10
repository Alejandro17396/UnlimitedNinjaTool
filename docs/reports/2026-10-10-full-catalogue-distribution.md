# Distribución Windows con el catálogo completo

El usuario aceptó la prueba de intercambio y pidió conservar intacto el ZIP de 11 definiciones,
creando un segundo ZIP con todo el catálogo para distribuir. El nuevo paquete se identifica por
`CATALOGO-COMPLETO`; el anterior sigue identificado por `Catalogue-Test`.

## Archivos

- Completo: `target/distribution/UnlimitedNinja-CATALOGO-COMPLETO-Windows-x64-20261010-200552-dcce74/UnlimitedNinja-CATALOGO-COMPLETO-Windows-x64-20261010-200552-dcce74.zip`.
- Prueba original conservada: `target/distribution/UnlimitedNinja-Windows-x64-Catalogue-Test-20261010-193753-27a0e7/UnlimitedNinja-Windows-x64-Catalogue-Test-20261010-193753-27a0e7.zip`.

ZIP completo: **1038937168 bytes**, aproximadamente 1,04 GB.
SHA-256: `cb26ea3aab7dcb1f870ab3130e75d8e35f079fed19a4602fbb5fe2f5e3f87800`.
La comprobación del ZIP original mantiene su SHA-256
`9f33cd20a0aab6e6742f4023064dbe652673be219e197e55ea26480dd6ec2603`.

## Contenido y primer arranque

El catálogo actual se lee en modo de sólo lectura y se valida. Incluye **81 ninjas, 55 sets de
equipo, 49 sets de accesorios: 185 definiciones**, registro de estados/estadísticas y **1075
registros de recursos**. Se comparten los datos e imágenes, excluyendo builds, colecciones,
preferencias, bases personales, backups y decisiones de archivo del autor.

La carpeta contiene el ejecutable optimizado, los recursos originales de referencia y un
catálogo completo en el formato de paquete con integridad ya existente. Las rutas son relativas
a la carpeta extraída. En un perfil nuevo, `bundled-catalogue.json` indica qué cargar: se comprueban
los hashes y se publican catálogo y baseline de actualización juntos desde una SQLite temporal.
El primer arranque puede tardar mientras verifica los recursos. Después se conserva la base
del perfil. Los recursos incluidos permanecen junto al ejecutable; las actualizaciones importadas
pueden añadir recursos en AppData.

Un perfil que ya existía se conserva incluso si el paquete incluido está dañado. Para actualizar
un perfil existente se utiliza la importación `.uncatalogue` con comparación y confirmación.
Sin `bundled-catalogue.json`, el ejecutable mantiene el catálogo inicial de 11 definiciones.
El ZIP de prueba conservado contiene su ejecutable original y no se ha modificado.

Se encontró y corrigió una copia repetida de destinos cuando varias identidades de recurso
comparten exactamente los mismos bytes. El nuevo ejecutable instala cada destino una vez.
La corrección no cambia el ZIP antiguo; éste puede fallar al importar imágenes compartidas
en un perfil que todavía no las tenga instaladas.

## Reproducción

```powershell
npm run tauri -- build --no-bundle
cargo build -p persistence --release --offline
./tools/package-windows-trial.ps1 -CatalogueDatabase <ruta-absoluta-a-catalogue.sqlite>
```

Sin `-CatalogueDatabase`, el script sigue generando la prueba de 11 definiciones. En ambos modos
crea un destino nuevo, añade instrucciones EN/ES y manifiesto con hashes, y evita incorporar bases
de datos o diagnósticos. WebView2 Runtime debe estar disponible en el ordenador de destino;
las instrucciones incluyen el enlace oficial de Microsoft.

## Verificación

- 61 pruebas de escritorio Rust correctas, incluyendo primer arranque, baseline, exclusión de
  decisiones de archivo, conservación de perfiles/datos personales y fallo de paquete dañado
  sin publicar un catálogo parcial.
- Siete pruebas de transferencia correctas, incluyendo imágenes iguales con distintas IDs,
  instalación única, re-importación sin cambios y paquete de distribución válido.
- Clippy con todos los targets y warnings como errores; Rustfmt y compilación optimizada: correctos.
- El exportador validó las 185 definiciones y los 1075 recursos antes de publicar el catálogo.
- ZIP extraído y verificación por hash de todos los archivos; ejecutable igual al release habitual,
  sin bases personales ni PDB. El ZIP original se mantiene byte por byte.
- WebView2 real con los recursos del ZIP extraído y un perfil vacío: las 185 definiciones y
  1075 recursos cargan automáticamente, auditoría sin errores, retrato decodificado, builds
  personales vacías, menú de actualizaciones disponible y bases sin cambios al reabrir.
  Para aislar el perfil se utiliza un binario debug de la misma implementación en la carpeta
  de verificación; ese binario no está en el ZIP. Evidencia: `target/bundled-catalogue-desktop-mJNnYV`.

El usuario da por finalizada la entrega y autoriza el commit de cierre. Las pruebas técnicas
están completadas; las pruebas adicionales en equipos de sus amigos quedan como feedback
de distribución. No se solicita publicación online. El ZIP original de prueba permanece intacto.
