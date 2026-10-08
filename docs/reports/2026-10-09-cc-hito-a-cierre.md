# Cierre del Hito A: capacidades declarativas de Control

El usuario ha aprobado la revisión manual del ejecutable con el perfil aislado, incluyendo Hotaru, habilidades estructuradas e inmunidades consultables. Autoriza el cierre definitivo y el commit exclusivo de este hito. **El Hito B y la nueva clasificación de Control no se implementan.**

Mensaje de commit: `feat(cc): structure and validate declarative ninja control capabilities`. El hash se obtiene mediante `git log`; no se inserta una autorreferencia circular dentro del propio commit.

## Resultado entregado

- 81 ninjas y 89 habilidades fuente; 51 con CC y **93 aplicaciones nominales**.
- **72 RATE_BASED, 21 DIRECT, 0 UNKNOWN** auditadas; nueve grupos OR independientes; 18 identidades canónicas coherentes con la ayuda.
- Contrato declarativo reutilizando `Effect` y `StatusApplication`, trazabilidad documental, selectores, limpieza, función, variantes y etapas; condiciones e incertidumbres no bloqueantes conservadas.
- Intake reutiliza originales, notas y extracciones existentes, genera el catálogo y migra las aplicaciones anteriores sin duplicarlas. Las referencias del seed separan entradas originales de salidas generadas.
- Rust valida y extrae las capacidades y las ofrece en las consultas. No introduce simulación, cálculo de éxito final ni ranking de Control.
- Herramientas para revisar con perfil aislado, diagnóstico desde SQLite de solo lectura y consultas reales; no se actualiza ningún perfil personal.

## Dos ajustes finales, solo de presentación

El segundo Charm de Hotaru muestra:

```text
Direct application · 35% chance of additional attempt per skill use
Aplicación directa · 35% de probabilidad de un intento adicional por uso de la habilidad
```

La presentación se basa en un intento DIRECT, proc PER_ACTIVATION y referencia de exclusión del objetivo anterior, sin excepciones por nombre. No se modifican el 35%, las selecciones, el mecanismo, el contrato ni los datos. Los demás textos de probabilidad permanecen intactos.

La traducción de este texto concreto tiene un helper de presentación independiente. Puede usar la preferencia de idioma que ya ofrece el workspace, pero no obliga a incorporar el selector EN/ES, los diccionarios generales ni otras traducciones pendientes en este commit.

El generador del diagnóstico explica **NORMAL** y **SPECIAL** como variantes confirmadas. Solo explica la variante no publicada cuando el motor devuelve **PUBLISHED_UNSPECIFIED**. Los datos del motor no cambian.

## Validación final

| Comprobación de cierre | Resultado |
|---|---|
| Rust completo | **996 aprobadas, 0 fallos, 28 ignoradas existentes**, en 92 baterías de workspace. |
| Herramienta de diagnóstico | **4 aprobadas**, incluida la explicación específica de las variantes; total de cierre: 1.000 casos Rust aprobados. |
| Frontend completo del workspace | 601 pruebas aprobadas en 39 archivos; incluye las dos nuevas pruebas de presentación EN/ES. |
| Python / coherencia de ayuda | 97 aprobadas; las 18 identidades y propiedades mecánicas concuerdan con la ayuda. |
| Contenido exacto preparado para commit | Exportado a un directorio temporal: TypeScript y 16 pruebas de presentación/catálogo aprobadas; dominio, motor, aplicación y persistencia compilan con todos sus targets, sin los cambios EN/ES ajenos. |
| Escritorio final | Ejecutable DEBUG reconstruido; 14 consultas BASE/MAX y 18 filas CC de los siete ninjas coinciden con el diagnóstico real. Hotaru se comprueba visualmente en inglés y español. SQLite conserva su hash. |
| Diagnóstico final | Regenerado sin modificar SQLite: dos explicaciones NORMAL, cinco SPECIAL y once PUBLISHED_UNSPECIFIED, correspondientes a las variantes reales de las 18 aplicaciones consultadas. |
| TypeScript / Vite / Prettier | Aprobados. Se conserva únicamente el aviso conocido de tamaño de bundle de Vite. |
| Clippy / Rustfmt / diff | Todos los targets con `-D warnings`, `cargo fmt --all --check` y `git diff --cached --check`: aprobados. |

La regresión completa de Rust incluye los perfiles existentes, Tanking, Damage, Anti-Control, Equipment, Accessories, importaciones, seis lotes, actualizaciones legacy y protección de cambios locales. No quedan fallos pendientes.

El diagnóstico del perfil originalmente revisado también se ha regenerado en modo de solo lectura con la explicación correcta de variantes. La prueba final del ejecutable usa un perfil nuevo:
`target/cc-manual-review/20261009-014348-9f00935c237a40fd915356500ca6e9a8`.
Todos sus informes, respuestas, SQLite y capturas son artefactos locales excluidos del commit.

La comprobación de preservación contra el HEAD anterior confirma: 47 archivos de ninja modificados conservan originales y acciones no CC; 46 definiciones anteriores de estados conservan sus campos; Equipment, Accessories, seeds originales, evidencia y medios permanecen iguales. Los **1.455 archivos** del paquete son idénticos al paquete previamente validado y las **1.454 entradas de integridad** coinciden. Los ajustes finales no requieren regenerar datos.

## Alcance del commit y working tree

Se incluyen únicamente dominio, validación, extractor/consultas, pipeline, catálogos declarativos y sus salidas textuales, pruebas CC, herramientas de revisión y documentación del Hito A. En `PlayerDetail.tsx` se prepara solo el import y render del texto CC; en los documentos de continuidad solo el bloque del Hito A.

Se conservan sin incorporar los cambios anteriores de EN/ES: selector e infraestructura de idioma, diccionarios españoles, pantallas y componentes traducidos, pruebas de idioma, informe de traducción y modificaciones correspondientes de `tools/desktop-smoke.mjs`. También se mantienen los archivos locales de `scratchpad` fuera del commit.

No se incluyen ejecutables, perfiles temporales, SQLite, capturas, respuestas de diagnóstico generadas ni archivos de `target` o `src-tauri/target`. La revisión manual y sus artefactos permanecen disponibles localmente; las herramientas reproducibles sí se incluyen.

## Continuidad

El Hito A queda aprobado. No quedan dudas nominales bloqueantes para sus 93 aplicaciones. Se conservan los desempates HP UNKNOWN y no se inventan escalados de velocidad. Un perfil antiguo con modificaciones locales conserva su protección frente a actualizaciones; no se sobrescribe para instalar estos datos.

La siguiente fase se tratará por separado: clasificación de CC Dealers y apoyos, limpieza, counters, compatibilidad y viabilidad táctica. **No iniciar Hito B sin nueva autorización.**
