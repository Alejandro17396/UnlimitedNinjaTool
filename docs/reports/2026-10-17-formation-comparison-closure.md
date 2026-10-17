# Formation Comparison V1: cierre provisional

El usuario ha probado la funcionalidad y el 17 de octubre de 2026 autoriza el commit y
la da por cerrada por ahora. Esta autorización sustituye la instrucción anterior de no
hacer commit. Los informes de implementación previos conservan su contexto histórico.

Se cierra Formation Comparison Talents only sobre el comparador común de Ninja,
Equipment y Accessories, que también estaba pendiente de commit. Incluye snapshots
inmutables Builder/Saved, catálogo común A/B, registro compartido, Package Nature baseline,
inspector lógico, Applied, selección explícita Members, Overview y Effects & Actions.

La pasada UX incorpora navegación de stat, tabs Nature, paginación, breakdown humano y
Ninja quick inspect. Las cinco bases nominales se mantienen certificadas; Control Offense
agrupa Control Rate y reducción de CC Resistance enemiga sin sumarlos. UNKNOWN numérico
conserva sus restricciones. La migración SQLite 006 preserva ProfileNinja.opponent.

Full Formation/gear, Generator, Main evaluable, combate, daño/stats finales, score,
ganador y CONTROL_OFFENSE compuesto siguen fuera del alcance.

## Validación ya completada

La última pasada registrada incluye 196 tests Rust relacionados pasados (2 ignorados
existentes), 712 frontend en 51 archivos y 6 smokes reales Tauri/WebView2/IPC/SQLite.
Clippy workspace/all-targets con warnings denegados, rustfmt, Prettier, typecheck/build
y Tauri debug son correctos. El cierre no modifica la implementación validada.
Además, la copia exacta del index, sin los cambios independientes de Discovery, pasa
typecheck/build frontend y 64 tests de comparación, Formation, inspección y Discovery
en 7 archivos. Se verifican por hash los archivos ajenos y las partes excluidas de los
dos documentos de estado antes de confirmar el commit.

Véanse [contrato y diseño](../50-formation-comparison-analysis.md),
[comparador común](../49-comparison.md), [UX](2026-10-16-formation-comparison-ux.md) y
[baseline, Control y resultados](2026-10-16-formation-package-baseline.md).

Los cambios independientes de Discovery, los documentos ajenos y scratchpad quedan
fuera de este commit y se conservan en el working tree. Los diagnósticos, temporales,
binarios, capturas y bases SQLite de pruebas bajo target tampoco se versionan.
