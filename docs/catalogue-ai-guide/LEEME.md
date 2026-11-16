# Crear contenido para Unlimited Ninja con una IA

## Guardar y usar esta guía

En Gestionar datos del juego → Actualizaciones, pulsa **Guardar guía para IA…** y elige una
carpeta de destino, por ejemplo el Escritorio. La aplicación crea allí `UnlimitedNinja-Guia-IA`
con esta guía y los archivos de apoyo. No necesitas seleccionar un ninja, equipo ni accesorios.
Las instrucciones se guardan en español con la interfaz en español, y en inglés con la interfaz
en inglés. Los identificadores JSON y el contenido del juego conservan sus valores originales.

Entrega esta carpeta completa a la IA, especialmente este documento, `content.schema.json`,
`vocabulario.json`, `registro.json` y el ejemplo del tipo de contenido que quieras crear.
No necesita el repositorio ni herramientas de desarrollo. El usuario aporta después el texto
del juego o capturas legibles. Los archivos de vocabulario y registro exportados desde la
aplicación reflejan el catálogo de esa instalación.

## Mensaje que puedes copiar a la IA

> Lee la guía, el esquema, el vocabulario, el registro y los ejemplos adjuntos. Quiero un JSON
> para importar una sola definición en Manage Game Data de Unlimited Ninja. Primero confirma
> que entiendes el contrato y pídeme el contenido del ninja, equipo o accesorios. Transcribe
> fielmente la información. Pregunta por cualquier cifra, etapa, objetivo o mecánica dudosa
> antes de producir el JSON final. No inventes estadísticas, fórmulas, estados ni efectos.
> Devuelve un archivo JSON válido, sin comentarios ni envoltorios Markdown, y enumera fuera
> del archivo las dudas y las mecánicas que has conservado como texto pero no estructurado.

## Qué se importa

Cada JSON contiene una definición completa: un Ninja (`ninja_definition`), un set de Equipment
(`equipment_set_definition`) o un set de Accessories (`accessory_set_definition`). Usa
`schema_version: "0.4"`. Import JSON crea un borrador: no guarda hasta validar, previsualizar
y aplicar. No admite un catálogo completo, listas de definiciones ni imágenes dentro del JSON.
Los paquetes `.uncatalogue` se importan desde la pestaña Actualizaciones, no desde Import JSON.

Los ejemplos son definiciones reales existentes, no plantillas vacías: sus valores sirven para
entender la estructura, nunca para rellenar datos desconocidos de otro personaje o set.
Si se intenta importar un ejemplo sin cambiar sus IDs, la aplicación detectará que ya existe.

## Identidad y referencias

- Contenido nuevo: `ninja:custom:<slug>`, `equipment_set:custom:<slug>` o
  `accessory_set:custom:<slug>`. Elige un slug estable sin espacios ni acentos.
- Piezas nuevas: `equipment_piece:custom:<set>_<pieza>` y
  `accessory_piece:custom:<set>_<pieza>`. Cada pieza necesita su propia identidad.
- Usa IDs de habilidades y efectos únicos y coherentes con esa definición. Actualiza las
  referencias internas al copiar ejemplos; no dejes IDs del personaje de ejemplo.
- Corregir una entrada existente: conserva sus IDs, incluidos los de piezas y habilidades.
  En Import JSON elige importar como edición y revisa el cambio antes de aplicarlo.
- No decidas si dos entradas son la misma por su nombre visible. La identidad es el ID.
- `stat_id`, `status_id` y conceptos equivalentes deben existir en `registro.json` y en el
  vocabulario exportado. No traduzcas identificadores ni valores enum.

## Cómo interpretar los datos

El esquema manda sobre los campos obligatorios, tipos y valores admitidos. Los ejemplos explican
la estructura, pero no cubren todas las mecánicas. Usa `vocabulario.json` para los slots, roles,
tipos de combate, naturalezas, triggers, objetivos, operaciones y demás opciones actuales.

Mantén los textos originales en los campos de presentación/evidencia del ejemplo correspondiente
(talento, skill, awakenings y bonuses). No sustituyas el texto completo por una lista de efectos.

En el grupo inicial de atributos propios del talento BASE, «HP» junto a Force, Agility o
Chakra significa Power en cualquier posición de la lista. Conserva el inglés original.
Aplica el porcentaje explícito del grupo a cada atributo enumerado. Si falta la cifra,
guarda el grupo en `talent.unquantified_self_attributes` y omite las acciones numéricas
de ese grupo. Las cláusulas independientes de HP propio o aliado conservan su valor.
Si no conoces un campo opcional, omítelo cuando el esquema lo permita; no inventes un cero o
`null`. Para los campos obligatorios desconocidos, pregunta antes de generar el archivo final.

### Ninjas

Consulta `ejemplo-ninja.json`. Incluye los datos de identidad, rol, combate, atributos y crecimiento
que estén disponibles, talento, habilidades y awakenings. La fecha de lanzamiento es la del
personaje en el juego, no la fecha de una publicación o de creación del JSON.
El ataque normal y una habilidad llamada «Normal Skill» no son automáticamente el mismo concepto.
Las mejoras de awakening deben respetar cómo las representa el ejemplo: no sumes un valor total
como si fuera un incremento adicional. Pregunta si una cifra reemplaza la anterior o se añade.

### Equipment

Consulta `ejemplo-equipo.json`. Una definición reúne el set, todas las piezas disponibles,
sus stats, armas admitidas y bonuses por cantidad de piezas. No confundas el inventario de armas
alternativas con el número de slots de una build. Conserva etapas BASE/R1/R2 y sus valores
únicamente cuando estén documentados. No fabriques una etapa intermedia.

### Accessories

Consulta `ejemplo-accesorios.json`. Respeta los ocho slots, las familias de atributos,
los pares concretos y sus bonuses. El bonus completo puede estar ausente; el ejemplo/esquema
admite el `null` que expresa esa ausencia. No inventes un bonus de ocho piezas.
Las variantes de refinamiento deben conservar los valores propios de cada etapa.

### Efectos estructurados y límites

- Un porcentaje de contribución utiliza la operación y unidad del contrato; por ejemplo,
  `ADD_PERCENT_POINTS` con `20` representa 20 puntos porcentuales, no `0.20`.
- Distingue contribuciones Self, All allies y All enemies. Usa el objetivo exacto, sin asumir
  que «allies» incluye Self cuando el modelo lo separa.
- Un efecto permanente representable puede usar `ALWAYS` y soporte `FULL`. Un efecto condicionado
  a liberar skill, ser atacado, HP, probabilidad o duración no se convierte en permanente.
- `calculation_support` describe lo que el motor puede calcular, no lo que desearíamos calcular.
  No declares `FULL` para una mecánica que sólo está transcrita o no está soportada.
- No inventes fórmulas para convertir Force/Chakra/Agility/Power en valores finales del HUD.
- No declares sinónimos como equivalentes mecánicos sin evidencia: resistencia e inmunidad,
  Attack Reduction y Weaken Enemy Attack, o estados parecidos pueden ser conceptos diferentes.
- Conserva una mecánica no representable como texto y señala su límite fuera del JSON y en
  las notas editoriales compatibles con los ejemplos. No inventes nuevos tipos de acción.
- Si un estado necesario no existe, el usuario debe registrarlo primero en Statuses y volver
  a exportar la guía/vocabulario. No hay importación JSON individual de estados en esta versión.

## Importar y añadir imágenes

1. Guarda el resultado de la IA como `.json` en UTF-8.
2. Abre Manage Game Data, activa la edición y entra en Ninjas, Equipment o Accessories.
3. Pulsa Import JSON y selecciona el archivo (o pega el JSON).
4. Revisa la validación. Corrige los errores; revisa los avisos y las mecánicas no modeladas.
5. En Images elige el retrato, la ficha o imágenes de piezas que tengas. También se pueden
   añadir después editando la entrada. No pongas rutas de tu ordenador en el JSON.
6. Revisa Preview y aplica. Comprueba la entrada en la Library y sus efectos antes de compartirla.
7. En Actualizaciones, Exportar catálogo crea un paquete completo con datos e imágenes;
   otras personas lo importan, revisan la comparación y aplican las novedades compatibles.

## Antes de compartir

Verifica cifras, objetivos, etapas y texto original contra la fuente. Un JSON que cumple el
esquema todavía puede interpretar mal una descripción. Una entrada visible en la Library no
significa que todas sus mecánicas de combate se calculen. La aplicación toma un backup antes
de aplicar cambios; las builds y colecciones personales no forman parte del paquete de catálogo.
