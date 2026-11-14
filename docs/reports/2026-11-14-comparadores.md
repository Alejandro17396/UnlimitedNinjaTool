# Comparadores de ninjas, equipamiento y accesorios

## Qué cambia para el jugador

Las dos selecciones se conservan como capturas. Cada cabecera identifica la fuente, las piezas o el retrato, la etapa y la configuración. Las dos columnas mantienen su posición al consultar el resumen, las habilidades y el detalle. Comparar dos variantes del mismo nombre añade la etapa o el arma, y, si todavía coinciden, la posición.

El selector permite buscar por nombre y elegir con las flechas y Enter. Mantiene el orden alfabético de la biblioteca y el orden reciente de las configuraciones guardadas. Se usa una imagen representativa por opción visible y el mosaico de las piezas realmente equipadas en la cabecera. Se conservan la previsualización de piezas, la selección de armas y otras alternativas de slot. La selección individual envía la receta existente de una única pieza. Las configuraciones parciales, mixtas y de pares de accesorios entran por las mismas capturas que usa el Builder.

El resumen abre con los empates visibles. Se puede cambiar de receptor, filtrar diferencias, paginar y abrir el desglose de una fila. La pestaña de efectos conserva las reglas individuales, inmunidades, documentación, filtros y diferencias de ambos lados. El panel abreviado reserva espacio para las mecánicas registradas pendientes de evaluación. El lector de ninjas muestra las descripciones de talento, habilidad y ataque normal del catálogo, el archivo de textos de despertar y las reglas resueltas para la etapa capturada. El detalle técnico mantiene cambios, perfiles de aportación, Nature, escenarios, contribuciones recibidas, piezas y bonificaciones.

## Interpretación de las cifras

| Estado | Qué significa |
| --- | --- |
| Ventaja o desventaja | El motor proporciona una magnitud comparable y reconoce la dirección del cambio para ese destinatario. La interfaz exige una aportación aditiva comparable sin las restricciones de alcance, tope o selección que invalidarían esa lectura. |
| Empate | Ambas magnitudes conocidas coinciden en el mismo contexto comparable. |
| Diferencia cuantitativa | La magnitud tiene sentido en la fila. Se muestra el cambio firmado, con el nombre de la selección de referencia, aunque la dirección estratégica o la generalización a otros receptores sean inciertas. |
| Dependiente del contexto o sin comparación directa | Se conservan el escenario, la cobertura, las distribuciones y los factores. Las activaciones de combate mantienen sus condiciones propias. |
| Desconocido o no disponible | Se conserva el estado del motor. Si hay un subtotal conocido, se identifica como parcial. Una ausencia certificada sí puede representar cero. |

La respuesta de aplicación añade el campo opcional `stat_directions`. Consulta `engine::strategic::classify_stat` para los identificadores presentes en los resultados y para cada bando. Un eje sin clasificar carece de dirección. La aplicación sigue utilizando el delta calculado por el motor. Por ejemplo, una reducción del ataque enemigo puede favorecer al objeto que aplica esa reducción. Ni este campo ni su presentación cambian la evaluación, la resolución de despertares o el cálculo de los perfiles.

## Arcane frente a Amenonuhoko

Con los dos sets completos en BASE y con Kunai, el perfil del portador identifica Crit Rate como 20 % frente a 0 % y S.Attack como 35 % frente a 0 %. Son aportaciones en puntos porcentuales para el mismo receptor. Amenonuhoko figura como ausencia conocida en esas dos filas. El resumen atribuye a Arcane +20 pp y +35 pp respectivamente. La limitación anterior estaba en la lectura del prototipo.

El texto registrado de la bonificación de seis piezas describe un 50 % de probabilidad de aplicar Charm a un enemigo aleatorio durante dos rondas tras usar una habilidad. El catálogo conserva ese texto, la probabilidad, la duración y la identidad documental de Charm. El registro indica `application_mapping: NOT_REGISTERED` y `status_id: null`. En la respuesta de comparación el texto llega a React en la mecánica documental de la bonificación activa. Las acciones evaluables de Arcane que llegan en la lista de efectos son estáticas. El panel presenta el texto como **Documentado · sin evaluar** y el desglose de la bonificación conserva la evidencia completa.

La evidencia y el contenido normalizado de esta versión solo mencionan Charm en esa activación. Para añadir Silence hace falta identificar la fuente o variante que lo recoge. Registrar Charm como estado ejecutable requeriría acordar el mapeo, la política de aplicación y sus pruebas de motor. [Evidencia de Arcane](../../data/intake/package/evidence/equipment/equipment_set_arcane.json) · [Contenido normalizado](../../data/intake/package/content/equipment_set_arcane.json)

## Archivos principales

- Las capturas, las entradas externas, el intercambio, las revisiones y los inspectores técnicos se coordinan en [Comparison.tsx](../../frontend/src/Comparison.tsx).
- La selección, las aportaciones y el lector se implementan en [ComparisonPicker.tsx](../../frontend/src/ComparisonPicker.tsx), [ComparisonOverview.tsx](../../frontend/src/ComparisonOverview.tsx) y [ComparisonReader.tsx](../../frontend/src/ComparisonReader.tsx).
- La lectura de magnitudes y evidencia documental está en [comparisonPresentation.ts](../../frontend/src/comparisonPresentation.ts). El campo de dirección se entrega desde [la aplicación Rust](../../crates/application/src/comparison.rs).
- El aspecto compacto, las cadenas de idioma y la navegación por teclado reutilizan [comparison.css](../../frontend/src/comparison.css), [el diccionario de comparación](../../frontend/src/i18n/comparison.ts) y [SearchableCombobox.tsx](../../frontend/src/SearchableCombobox.tsx).

## Verificación

- Compilación TypeScript y Vite y compilación de escritorio con protocolo Tauri de producción correctas. Vite conserva un aviso de tamaño del paquete JavaScript.
- Frontend completo, 719 pruebas aprobadas en 52 archivos. Después del ajuste de carga de imágenes se repitieron las seis suites afectadas, con 56 pruebas aprobadas. Se añadió una regresión que entrega en orden inverso los resultados de intercambiar dos veces las selecciones.
- Rust, suites completas de aplicación y motor con 1.012 pruebas aprobadas, cero fallos y 27 pruebas marcadas para omisión por el repositorio. Se repitió la suite de comparación de aplicación con la nueva regresión contra el paquete real de Arcane, con 17 de 17 pruebas aprobadas.
- Paridad sobre el catálogo de noviembre, 145 de 145 pares con el mismo SHA-256 antes y después para diferencias, etiquetas y revisión. Incluye ambos órdenes, comparaciones de un objeto consigo mismo, variantes, borradores y guardados de equipo y ninjas. Los accesorios se comprobaron mediante sus pruebas nativas de combinaciones y mediante Warlord R2 frente a BASE en Tauri.
- WebView2 con perfil SQLite aislado. Se recorrieron biblioteca, borrador, carga de una build mixta guardada, intercambio, sustitución por pieza individual, filas de Arcane, navegación por las páginas de estadísticas y detalle técnico, así como habilidades, talentos, ataque normal y despertares. Se inspeccionaron los tres dominios a 1342 × 910 y 900 × 600. Se verificaron el idioma español y la entrada al comparador en inglés. No se registraron errores JavaScript de página en este recorrido. La evaluación de usabilidad se limita a estos recorridos y a la inspección visual.
- Se ajustaron los recorridos automatizados de escritorio a los nombres de las posiciones, la entrada al detalle técnico, las miniaturas compactas y la paginación. Las cinco pruebas de escritorio de comparación, incluida formación, pasaron. Las pruebas que comprueban persistencia mantienen las comparaciones de los archivos SQLite originales.

La primera compilación masiva de pruebas Rust alcanzó el límite de memoria de paginación de Windows. La ejecución en serie terminó correctamente. Vitest necesitó acceso al directorio temporal de Windows para renombrar su caché. Las pruebas de escritorio usaron datos separados del perfil habitual.

## Comprobación posterior del lector de ninjas

Se reprodujo el caso Awakened Mitsuki frente a Susano Itachi&Sasuke, ambos en AW1, con el catálogo de noviembre, revisión 11. En la compilación de depuración anterior, abrir el lector pedía de nuevo las fichas completas y el desglose de los dos ninjas. Desplegar la habilidad mostraba también los talentos. Por separado, cada petición de miniatura volvía a leer y validar el catálogo entero.

El selector y el servidor de miniaturas usan ahora la copia validada que se renueva al cambiar el catálogo. El selector de piezas solicita las opciones de piezas sin preparar los índices de filtros del Builder. El lector recibe las descripciones de la misma revisión que la comparación y solicita el desglose al abrirlo. Claves de selección, etapa y revisión aíslan las consultas. Cada pestaña muestra sus propias acciones y «Despertar» conserva el acceso al conjunto completo. El control al pie del desglose devuelve el foco al botón que lo abrió.

| Acción | Depuración anterior | Depuración corregida | Ejecutable optimizado |
| --- | ---: | ---: | ---: |
| Abrir el selector y encontrar a Mitsuki | 1321 ms | 802 ms | 170 ms |
| Elegir a Mitsuki y seleccionar AW1 | 11 560 ms | 29 ms | 27 ms |
| Abrir Talentos y habilidades | 2198 ms | 37 ms | 39 ms |
| Volver al lector desde Resumen | 2187 ms | 28 ms | 25 ms |

Son tiempos de un recorrido automatizado por versión. Se comprobó en inglés y español el ejecutable de producción con el perfil habitual, el cierre con teclado, el desplazamiento con rueda, los dos lados y las cuatro secciones a 900 × 600, 1342 × 910 y 1553 × 1135. Las estadísticas, los efectos y las diferencias serializadas de esta pareja coincidieron entre versiones. El ejecutable verificado está publicado en el destino de `Unlimited Ninja Tool.lnk`.

Pasaron 17 pruebas Rust de comparación, 61 de escritorio y 77 pruebas seleccionadas de interfaz en la revisión final. En la suite general pasaron 720 de 721 con el límite habitual. El caso que recorre 13 variantes del generador de accesorios superó los cinco segundos también por separado. Sus aserciones pasaron al repetirlo con un margen de diagnóstico de 15 segundos. El proyecto conserva el límite original.

## Próxima intervención

Contrastar la posible mención de Silence con una captura identificable del juego. Si procede, registrar y probar el efecto ejecutable de Arcane en una intervención de reglas independiente. Para valorar la facilidad de uso con jugadores, medir cuánto tardan en localizar un empate, identificar quién gana una estadística o explicar por qué un efecto sigue pendiente de evaluación.
