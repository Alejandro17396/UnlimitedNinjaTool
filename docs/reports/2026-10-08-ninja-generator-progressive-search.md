# Ninja Generator: búsqueda exacta por tandas

2026-10-08. **Aceptado y cerrado por validación manual del usuario.**
Commit de cierre: `fix(generator): complete exact ninja searches in resumable batches`
(consultar su hash con Git).
Se conservan los cambios anteriores de la interfaz EN / ES y los datos del catálogo.

## Causa corregida

El presupuesto global de preparación/estados/transiciones se compartía entre todos los
contextos. Al agotarse, los posteriores quedaban sin certificar. Encontrar familias de Jigen
no demostraba que los otros candidatos fueran imposibles. La consulta original dejaba
450 de 490 contextos sin certificar y mostraba únicamente Jigen.

La ruta del generador de ninjas en Tauri utiliza ahora una búsqueda progresiva. El límite
de una tanda pausa el trabajo, conservando su posición; no descarta candidatos ni vuelve
a iniciar sus cálculos. Las rutas de Equipment, Accessories y Maximum mantienen sus
contratos y límites existentes.

## Arquitectura y exactitud

- **Continuación cooperativa:** un worker por sesión conserva la pila de ejecución, los
  bucles, las tablas DP y las cachés. Recibe permisos de 100.000 operaciones por tanda.
  Este diseño sustituye los cursores serializados propuestos por una continuación en
  memoria: conserva los algoritmos exactos existentes sin duplicar su estado de control.
  No persiste una continuación después de cerrar la aplicación.
- **Reutilización dentro de la consulta congelada:** la preparación se distingue por
  compatibilidad de armas y por los selectores de rol, naturaleza, identidad, tipo de
  combate, género y grupos presentes en los efectos del catálogo. Las condiciones
  estáticas y las aportaciones siguen pasando por los evaluadores canónicos.
  Los ámbitos, requisitos, tipos de contribución, pools y dimensiones de ordenación
  permanecen fijos dentro de la sesión.
- **Relaciones equivalentes:** se reutiliza una relación Equipment/Accessory únicamente
  dentro de la misma preparación y con el mismo vector completo de aportaciones base,
  incluida la presencia o ausencia de cada dimensión. No basta con compartir CC o un
  umbral. Cada contexto reconstruye sus propias familias, identidad, conteos y ranking.
  Los índices compartidos mantienen las selecciones físicas para recuperar testigos.
- **Poda exacta:** los extremos de las distribuciones completas permiten demostrar
  imposibilidad. Nunca se usan máximos independientes para afirmar viabilidad conjunta.
  Se mantienen las reglas de signo, epsilon, presencia, ContributionKind y precisión.
- **Resultados incrementales:** se publican metadatos y solo las nuevas familias
  certificadas. El consumidor conserva los índices y páginas ya expandidos; al finalizar
  adopta el resultado completo conservando esos índices. No se replican todas las
  familias en cada mensaje ni se reinician DP o relaciones entre tandas.
- **Aplicación y Tauri:** `advance_ninja_search` libera el compute gate al terminar cada
  tanda. `cancel_ninja_search` señala el worker antes de esperar la respuesta del cálculo
  activo. La sesión mantiene su snapshot y pools; una sustitución o cambio de revisión
  invalida respuestas antiguas y termina el worker al liberar la sesión. Los comandos
  pesados se ejecutan fuera del hilo de interfaz.
- **Frontend:** continúa automáticamente mientras la búsqueda está en curso. Presenta
  progreso, pendientes, parciales, completos con/sin builds y contextos sin certificar.
  Cancelar conserva el progreso; Reanudar utiliza la misma sesión. Las respuestas de una
  búsqueda sustituida se ignoran. Los fallos de IPC no dejan una etiqueta falsa de
  ejecución. La ordenación se muestra pendiente hasta certificar su resultado.

## Certificación y estados

| Estado de contexto | Significado |
| --- | --- |
| `PENDING` | Todavía no procesado; conteo desconocido |
| `PARTIAL` | Cálculo en curso, conservado entre tandas; conteo desconocido |
| `IMPOSSIBLE*` | Completo, cero soluciones demostrado |
| `EXACT` / `UNIVERSAL` | Completo, familias y multiplicidades certificadas |
| `NOT_CERTIFIED` | Precisión, compatibilidad o recursos impiden certificarlo; no equivale a cero |

El estado global es `RUNNING`, `CANCELLED`, `COMPLETE` o `INCOMPLETE`.
`COMPLETE` exige que todos los contextos estén resueltos. Encontrar alguna familia no
certifica el total del ninja: `found_families` y `found_concrete_builds` son cantidades ya
demostradas; los totales finales permanecen `PENDING` o `NOT_CERTIFIED` hasta resolver
todos sus contextos. El conteo de perfiles sigue teniendo su certificación independiente.

## Validación

- Suite completa Rust: **986 pruebas aprobadas**, 28 opt-in omitidas por defecto.
  Revalidación final de Ninja Generator, ordenación y sesiones: **43 pruebas aprobadas**,
  incluyendo tres casos añadidos después de la suite completa: **989 casos distintos**.
- Suite completa frontend: **595 pruebas aprobadas**. Revalidación final del generador
  incluye pérdida de respuesta al cancelar y motivos visibles sin familias navegables:
  **597 casos distintos**.
- Clippy de todo el workspace y todos los targets con `-D warnings`, TypeScript,
  formatos, build frontend y build DEBUG Tauri: ver cierre de validación al pie.
- Pools pequeños: enumeración exhaustiva y comparación de todas las soluciones con
  el evaluador canónico, ALL/ANY, negativos, ausencia/cero, epsilon, roles, armas,
  despertares, naturalezas, ámbitos y relevancia. Las variantes recuperadas conservan
  sus selecciones físicas y particiones mecánicas.
- Tandas de 5/7/11/13/19/23 operaciones frente a ejecución completa: mismos resultados,
  sin pérdidas, duplicados ni repetición de estados/candidatos. Cancelar y reanudar
  preserva trabajo y cantidades aún desconocidas.
- Se cambian los IDs para invertir el recorrido real, además de invertir los pools y
  órdenes de entrada: mismas soluciones y particiones tras normalizar la identidad.
- Selectores de género/grupo/naturaleza separan contextos que tienen la misma base pero
  reciben efectos distintos. La caché no une esas preparaciones.
- Ordenación por tandas coincide con el ranking canónico y con los builds recuperados.
  Los contadores de comparaciones de dominancia pueden variar por el orden interno de
  HashMap; los estados, candidatos, resultados y ranking son equivalentes.
- Límite de memoria deliberadamente pequeño: resultado sin certificar, nunca cero
  certificado. Error de precisión en un ninja posterior: conserva las familias previas.
- Sesiones: recuperación durante una búsqueda, finalización, cancelación/continuación,
  reemplazo e invalidación de catálogo; snapshot sin modificaciones. Las consultas
  inválidas siguen fallando antes de publicar sesión y conservan la sesión anterior.
- Catálogo real: **los 81 ninjas individuales coinciden con Todos** en todas sus familias
  y conteos, normalizando únicamente el ID local de familia. 490 contextos comprobados.
  Las familias conservan los mismos pools e índices de recuperación; no se enumeraron
  decenas de millones de variantes para esta comparación, que se valida exhaustivamente
  en los pools pequeños y mediante testigos canónicos en el catálogo real.
- Reproducción original: **490/490 contextos completos, cero sin certificar, 15 ninjas
  con soluciones**. Jigen y Danzo tienen cada uno **18 familias y 30.061.878 builds**.
  El equipo Summoning + Yaksa fuerza + Mekansm chakra + Izanami agilidad/power, con
  Jigen AW1 WATER o Danzo AW1 EARTH, evalúa **251 CC / 55 Attack / 50 Weaken** sin issues.
  Los conteos de los 81 ninjas coinciden también con el motor anterior al completar su
  recorrido en una copia aislada con límites ampliados únicamente para esta comparación.

## Rendimiento y memoria

Mediciones opt-in en release, mismo catálogo/equipo. La copia anterior procede de
`f1cfc2c` mediante `git archive`, bajo `target/ninja-baseline`; no altera el checkout.
Son mediciones locales de una ejecución, sensibles a actividad y calentamiento.

| Consulta | Tiempo del motor | Contextos completos | Transiciones | Pico de working set del proceso |
| --- | ---: | ---: | ---: | ---: |
| Anterior, límite habitual | 8,092 s | 40/490 | 20.000.000 | 195,0 MiB |
| Anterior, recorrido completo de referencia | 36,099 s | 490/490 | 224.468.810 | 286,2 MiB |
| Nueva progresiva, proceso aislado final | 13,976 s | 490/490 | 26.524.534 | 291,4 MiB |

Frente al recorrido anterior completo: **61,3% menos tiempo**, **88,2% menos
transiciones**, aproximadamente **1,8% más pico de memoria**. Una medición previa de la
nueva ruta dio 13,086 s; no se usa el recorrido antiguo incompleto como comparación de
velocidad de una búsqueda completa. Estos tiempos no son los de la compilación DEBUG
ni incluyen la presentación WebView2 de todos los mensajes.

- 308 tandas; 1.777.370 operaciones de preparación, 2.422.815 estados acumulados.
- Caché: 45 reutilizaciones, 53 relaciones calculadas; evita **20.388.060** comprobaciones
  de pares de vectores. La poda exacta evita otras **177.602.656** comprobaciones en
  392 contextos imposibles. Estos dos ahorros se contabilizan por separado.
- Pico lógico de estados retenidos: 1.258.073 unidades. Es una métrica del motor,
  distinta de bytes de memoria física del proceso, que incluyen catálogo, Rust y pruebas.

Logs reproducibles ignorados por Git: `target/ninja-workspace-tests.log`,
`ninja-final-targeted-tests.log`, `ninja-final-session-tests.log`, `ninja-frontend-tests.log`,
`ninja-final-frontend-test.log`, `ninja-all-individual.log`, `ninja-cc250-final.log`,
`ninja-cc250-baseline*.log`, `ninja-ui-smoke.log`, `ninja-clippy.log`.
Los tests permanentes están en `crates/engine/tests/ninja_generator*.rs`,
`crates/application/tests/ninja_generator.rs`, `frontend/src/NinjaGenerator.test.tsx`
y `tools/ninja-generator-ui-smoke.mjs`.

## Límites que permanecen y prueba manual

La precisión exacta existente (fracciones binarias de 1/64), la compatibilidad desconocida
y los límites independientes de ranking/refinamiento no se sustituyen por aproximaciones.
La ejecución progresiva tiene una protección de **2.000.000 unidades lógicas retenidas**;
no es un límite absoluto en bytes del proceso. Alcanzarla deja los contextos afectados
sin certificar, conserva los resultados demostrados y presenta una búsqueda incompleta.
La caché y una cancelación conservan memoria mientras vive la sesión; sustituirla libera
su worker. Reanudar requiere la misma sesión y revisión de catálogo en esta ejecución.

Ejecutable para revisión: `target/debug/unlimited-ninja-desktop.exe`.
Repetir los tres requisitos originales, AW1/AW2/AW3 y todas las naturalezas salvo NONE;
comprobar que termina con 490 contextos certificados y 15 ninjas. Probar Cancelar/Reanudar
y abrir familias/builds de Jigen y Danzo. La entrega incluye las modificaciones EN/ES ya
pendientes de revisión por separado. El usuario ha validado esta corrección y autorizado
su commit de cierre. No se inicia trabajo adicional del backlog.

## Cierre de validación

El smoke real Tauri/WebView2 ha pasado con la consulta original configurada desde el
formulario, Cancelar/Reanudar y una segunda consulta real por IPC que verifica las
cantidades exactas. 490/490 contextos, 63 contextos con builds y 427 sin builds;
15 identidades válidas, sesión conservada al reanudar. También pasa la navegación de
todos los niveles, páginas, inspector, 84 imágenes y previews; cero errores JavaScript
y el SQLite de catálogo permanece byte a byte igual. Evidencia visual y DTO:
`target/ninja-ui-TsiuKK/search-complete.png`, `search-cancelled.png`,
`progressive-result.json` y `app.log`.

La prueba real se ha repetido después de actualizar el ejecutable y vuelve a pasar.
El detalle adicional de motivos sin familias navegables pasa sus pruebas de aplicación
y frontend; se incorpora también al ejecutable entregado.
La revalidación final del frontend pasa 51/51 casos del generador. Clippy final,
`cargo fmt --all -- --check`, `npm run format:check` y TypeScript pasan.
La compilación Tauri incorpora el frontend actual; el bundle mantiene la advertencia
de tamaño existente de Vite, sin errores de compilación. Los logs quedan bajo `target/`.
