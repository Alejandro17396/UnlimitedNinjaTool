# Hito B en el ejecutable habitual

2026-10-10. A petición del usuario, se actualiza la aplicación habitual después del cierre
`908999ca94cac47f0f0a3657844b8909249ffb6e`. El commit de cierre no sustituía el binario anterior.

`npm run tauri -- build --no-bundle`, con CARGO_TARGET_DIR=target, termina correctamente.
Ejecutable optimizado: `target/release/unlimited-ninja-desktop.exe`.
El acceso directo existente `Unlimited Ninja Tool.lnk` apunta a ese archivo y se conserva.
SHA-256: `cdcac813417ad11dd758a117f5040e753290cd284d437a5f4ce05733e91516db`.
La build conserva la presentación EN/ES pendiente del workspace sin añadirla a Git.

También se instala explícitamente el paquete `2026.10.08-cc-declarative` por el importador
conservador, con backup automático y detención ante conflictos. No se convierte la apertura
normal en una instalación automática. El perfil habitual de Explorer tenía cambios posteriores
al perfil redirigido de Codex; se verifican ambos contextos por separado.

El informe del lanzamiento mediante Explorer confirma la ruta física habitual
`C:/Users/Alex/AppData/Local/com.unlimitedninja.catalogue/catalogue.sqlite`: 185 definiciones,
81 ninjas, 89 habilidades, 51 con CC y 93 aplicaciones (72 RATE_BASED, 21 DIRECT).
Actualización real: 10 adiciones mecánicas, 55 actualizaciones, cero conflictos.
La base separada de builds y colecciones conserva exactamente su hash antes/después.
Shikamaru tiene sus dos efectos estructurados. No se recalibran las políticas CC.

Evidencia local excluida de Git: `scratchpad/control-normal-release/normal-release-verification.json`
y `explorer-broker-install-report.json`. Los accesos temporales de mantenimiento y binarios
quedan fuera de Git. El usuario puede abrir normalmente su acceso directo; si conserva una
ventana anterior, debe cerrarla y volver a abrirla. No necesita los CMD de revisión aislada.
