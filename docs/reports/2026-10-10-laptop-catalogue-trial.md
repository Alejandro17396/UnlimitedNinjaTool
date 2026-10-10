# ZIP de prueba para importar el catálogo en un portátil

El usuario quiere probar la aplicación actual en otro ordenador partiendo del catálogo reducido,
e importar después su `.uncatalogue` exportado. No hay dos aplicaciones distintas: el ejecutable
habitual contiene todas las funciones actuales y crea 11 definiciones si el perfil no tiene datos.
En el ordenador de desarrollo abre el catálogo ya persistido del usuario.

## Entrega

ZIP Windows x64 generado desde `target/release/unlimited-ninja-desktop.exe`:

`target/distribution/UnlimitedNinja-Windows-x64-Catalogue-Test-20261010-193753-27a0e7/UnlimitedNinja-Windows-x64-Catalogue-Test-20261010-193753-27a0e7.zip`

Tamaño: **70784809 bytes**, unos 71 MB. SHA-256:
`9f33cd20a0aab6e6742f4023064dbe652673be219e197e55ea26480dd6ec2603`.
Incluye una carpeta `UnlimitedNinja` con el ejecutable, 68 recursos declarados, instrucciones
EN/ES y un manifiesto con hashes. No incluye bases SQLite, datos personales, diagnósticos PDB
ni el catálogo completo exportado del usuario. No requiere el repositorio, Node ni Rust.

La interfaz necesita WebView2 Runtime en el equipo de destino. El ZIP no incluye el instalador;
las instrucciones enlazan a la [descarga oficial de Microsoft](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).

## Prueba del usuario

1. Copiar el ZIP y su archivo `.uncatalogue` al portátil Windows x64.
2. Extraer el ZIP entero; mantener `assets` junto al ejecutable y abrirlo desde esa carpeta.
3. En un perfil sin datos previos, comprobar 4 ninjas, 3 sets de equipo y 4 de accesorios.
4. Manage Game Data → Updates → Import update; seleccionar el `.uncatalogue` original.
5. Revisar la comparación, activar la edición, aplicar y confirmar.
6. Comprobar entradas e imágenes; cerrar y abrir para comprobar que persisten.
7. Opcionalmente exportar desde el portátil a otro archivo para compartirlo de vuelta.

El paso que incorpora contenido en el portátil es **importar**. Exportar guarda el catálogo
de esa instalación en otro fichero. Los datos importados persisten en AppData del usuario;
descomprimir o borrar el ZIP no reinicia un catálogo previamente existente. Este ZIP comprueba
el flujo manual. Posteriormente se preparó la [distribución con catálogo completo](2026-10-10-full-catalogue-distribution.md), conservando este ZIP intacto.

## Reproducción y comprobaciones

Tras compilar la aplicación actual con `npm run tauri -- build --no-bundle`, ejecutar:

```powershell
./tools/package-windows-trial.ps1
```

El script genera un destino nuevo, comprueba la arquitectura PE x64 y que los recursos declarados
coinciden con los registrados, copia únicamente lo necesario y produce ZIP, manifiesto y checksum.
El ZIP entregado se extrajo y se verificaron los 70 archivos del manifiesto byte por byte por hash;
el archivo 71 es el propio manifiesto. El ejecutable extraído coincide con el release habitual.

Para comprobar los recursos en perfiles limpios sin abrir ni modificar AppData del usuario,
la prueba WebView2 usa un binario debug de la misma implementación en una carpeta de verificación
con los recursos extraídos del ZIP. Ese binario de prueba no está en el ZIP. Comprueba las 11
definiciones iniciales, 68 recursos y auditoría sin errores, además del intercambio, imágenes,
conservación de ediciones/datos personales, repetición y reinicio. La prueba de primer arranque
del binario release en un portátil realmente limpio queda a cargo del usuario.
La prueba nativa terminó correctamente; evidencia en `target/catalogue-exchange-desktop-d8AlJf`.

El usuario confirmó que la prueba de importación funcionó en el portátil. El ZIP original
se conserva intacto; la corrección posterior y la distribución completa se documentan en
[la entrega completa](2026-10-10-full-catalogue-distribution.md). El usuario autorizó
el commit de cierre del conjunto; no se solicita publicación online.
